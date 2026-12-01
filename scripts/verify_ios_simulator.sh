#!/usr/bin/env bash
set -euo pipefail

baseline_archive=$1
baseline_version=$2
baseline_revision=$3
test -s "$baseline_archive"
(
    cd "$(dirname "$baseline_archive")"
    shasum -a 256 -c "$(basename "$baseline_archive").sha256"
)

test "$(uname -m)" = arm64
repository=$(git rev-parse --show-toplevel)
version=$(node -p 'require("./package.json").version')
identifier=$(node -p 'require("./apps/desktop/tauri.conf.json").identifier')
test -z "$(node -p 'require("./apps/desktop/tauri.conf.json").build.devUrl ?? ""')"
test -s apps/terminal/dist/index.html
test "$(npm run --silent tauri -- --version)" = 'tauri-cli 2.13.0'
runtime=com.apple.CoreSimulator.SimRuntime.iOS-18-5
xcrun simctl list runtimes --json |
    jq -e --arg runtime "$runtime" 'any(.runtimes[]; .identifier == $runtime and .isAvailable)' >/dev/null

export TAURI_APP_PATH="$repository/apps/desktop"
export TAURI_FRONTEND_PATH="$repository"
rustup target add aarch64-apple-ios-sim
cargo fetch --locked --manifest-path apps/desktop/Cargo.toml
npm run tauri -- ios init --ci --skip-targets-install
npm run tauri -- ios build --ci --debug --target aarch64-sim --no-sign -- --locked
git diff --exit-code -- apps/desktop/Cargo.lock

app=$(find apps/desktop/gen/apple -type d -name MarketWeft.app -print -prune)
test -d "$app"
info="$app/Info.plist"
test "$(plutil -extract CFBundleIdentifier raw -o - "$info")" = "$identifier"
test "$(plutil -extract CFBundleShortVersionString raw -o - "$info")" = "$version"
test "$(plutil -extract CFBundleSupportedPlatforms.0 raw -o - "$info")" = iPhoneSimulator
test "$(plutil -extract UIFileSharingEnabled raw -o - "$info")" = true
test "$(plutil -extract LSSupportsOpeningDocumentsInPlace raw -o - "$info")" = true
binary=$(plutil -extract CFBundleExecutable raw -o - "$info")
test "$(xcrun lipo -archs "$app/$binary")" = arm64
xcrun vtool -show-build "$app/$binary" | grep -E '^[[:space:]]*platform IOSSIMULATOR$'
python3 -B scripts/stage_native_application_notices.py "$app/MarketWeftNotices" aarch64-apple-ios-sim

work=$(mktemp -d)
phone=
tablet=
canary_pid=
stop_canary() {
    if [[ -n "$canary_pid" ]]; then
        kill "$canary_pid" 2>/dev/null || true
        wait "$canary_pid" 2>/dev/null || true
        canary_pid=
    fi
}
trap '
    stop_canary
    for device in "$phone" "$tablet"; do
        if [[ -n "$device" ]]; then
            xcrun simctl shutdown "$device" >/dev/null 2>&1 || true
            xcrun simctl delete "$device"
        fi
    done
    rm -rf -- "$work"
' EXIT
ditto -x -k "$baseline_archive" "$work/baseline"
baseline="$work/baseline/MarketWeft.app"
baseline_info="$baseline/Info.plist"
test "$(plutil -extract CFBundleIdentifier raw -o - "$baseline_info")" = "$identifier"
test "$(plutil -extract CFBundleShortVersionString raw -o - "$baseline_info")" = "$baseline_version"
test "$(plutil -extract CFBundleSupportedPlatforms.0 raw -o - "$baseline_info")" = iPhoneSimulator
test "$(plutil -extract CFBundleExecutable raw -o - "$baseline_info")" = "$binary"
test "$(cat "$baseline/MarketWeftNotices/source-revision.txt")" = "$baseline_revision"
test "$(xcrun lipo -archs "$baseline/$binary")" = arm64
xcrun vtool -show-build "$baseline/$binary" | grep -E '^[[:space:]]*platform IOSSIMULATOR$'
test "$baseline_version" != "$version"

mkdir -p reports
types=$(xcrun simctl list devicetypes --json)
phone_type=$(jq -er '.devicetypes[] | select(.name == "iPhone 16") | .identifier' <<<"$types")
tablet_type=$(jq -er '.devicetypes[] | select(.name == "iPad (A16)") | .identifier' <<<"$types")
phone=$(xcrun simctl create MarketWeft-iPhone "$phone_type" "$runtime")
tablet=$(xcrun simctl create MarketWeft-iPad "$tablet_type" "$runtime")
ditto apps/desktop/tests/ios-simulator "$work/tests"
xcodegen generate --spec "$work/tests/project.yml"
project="$work/tests/MarketWeftSimulatorTests.xcodeproj"
fixture_id=org.marketweft.fixture-files
mkdir "$work/canary"
printf 'MarketWeft simulator network canary\n' >"$work/canary/index.html"

start_canary() {
    local family=$1
    local port_file="$work/canary-$family.port"
    local log="$work/canary-$family.log"
    local deadline=$((SECONDS + 45))
    local content exit_status
    local stage='waiting for the bound port'
    python3 - "$work/canary" "$port_file" >"$log" 2>&1 <<'PYTHON' &
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import sys

root, port_file = sys.argv[1:]
handler = partial(SimpleHTTPRequestHandler, directory=root)
with ThreadingHTTPServer(("127.0.0.1", 0), handler) as server:
    path = Path(port_file)
    ready = path.with_suffix(".tmp")
    ready.write_bytes(f"{server.server_port}\n".encode("ascii"))
    ready.replace(path)
    server.serve_forever()
PYTHON
    canary_pid=$!
    while (( SECONDS < deadline )); do
        if ! kill -0 "$canary_pid" 2>/dev/null; then
            exit_status=0
            wait "$canary_pid" || exit_status=$?
            canary_pid=
            printf 'The %s simulator loopback canary exited before readiness (status %s).\n' \
                "$family" "$exit_status" >&2
            cat "$log" >&2
            return 1
        fi
        if [[ -s "$port_file" ]]; then
            stage='waiting for the expected HTTP response'
            IFS= read -r canary_port <"$port_file"
            if [[ "$canary_port" =~ ^[0-9]{1,5}$ ]] &&
                content=$(curl --noproxy 127.0.0.1 --silent --fail --connect-timeout 1 --max-time 2 \
                "http://127.0.0.1:$canary_port/") && [[ "$content" == 'MarketWeft simulator network canary' ]]; then
                printf '%s simulator canary is ready on port %s.\n' "$family" "$canary_port"
                return 0
            fi
        fi
        sleep 1
    done
    printf 'The %s simulator loopback canary timed out after 45 seconds (%s).\n' "$family" "$stage" >&2
    cat "$log" >&2
    return 1
}

run_test() {
    local destination=$1 result=$2 method=$3 port=${4:-}
    local summary
    TEST_RUNNER_MARKETWEFT_CANARY_PORT="$port" xcodebuild -project "$project" -scheme MarketWeftSimulatorTests \
        -destination "platform=iOS Simulator,id=$destination" -derivedDataPath "$work/build" \
        -resultBundlePath "$result" -parallel-testing-enabled NO -testLanguage en -testRegion US \
        "-only-testing:MarketWeftSimulatorTests/$method" test-without-building
    summary=$(xcrun xcresulttool get test-results summary --path "$result")
    if ! jq -e '.totalTestCount == 1 and .passedTests == 1' <<<"$summary" >/dev/null; then
        printf 'Unexpected XCTest result for %s.\n%s\n' "$method" "$summary" >&2
        return 1
    fi
}

reboot_for_upgrade() {
    local destination=$1
    local attempt
    xcrun simctl shutdown "$destination"
    for attempt in {1..30}; do
        if xcrun simctl list devices --json |
            jq -e --arg id "$destination" 'any(.devices[][]; .udid == $id and .state == "Shutdown")' >/dev/null; then
            xcrun simctl boot "$destination"
            xcrun simctl bootstatus "$destination" -b
            return
        fi
        sleep 1
    done
    printf 'Simulator %s did not shut down before the upgrade.\n' "$destination" >&2
    return 1
}

xcodebuild -project "$project" -scheme MarketWeftSimulatorTests \
    -destination "platform=iOS Simulator,id=$phone" -derivedDataPath "$work/build" \
    CODE_SIGNING_ALLOWED=NO build-for-testing
fixture="$work/build/Build/Products/Debug-iphonesimulator/MarketWeftFixtureFiles.app"
plutil -extract UIFileSharingEnabled raw -o - "$fixture/Info.plist" | grep -Fx true
plutil -extract LSSupportsOpeningDocumentsInPlace raw -o - "$fixture/Info.plist" | grep -Fx true

for family in iphone ipad; do
    if [[ "$family" == iphone ]]; then device="$phone"; else device="$tablet"; fi
    xcrun simctl boot "$device"
    xcrun simctl bootstatus "$device" -b
    result="$repository/reports/ios-simulator-$family"
    xcrun simctl install "$device" "$fixture"
    fixture_data=$(xcrun simctl get_app_container "$device" "$fixture_id" data)
    mkdir -p "$fixture_data/Documents"
    cp apps/desktop/tests/fixtures/native-verification.csv "$fixture_data/Documents/"

    xcrun simctl install "$device" "$baseline"
    installed=$(xcrun simctl get_app_container "$device" "$identifier" app)
    cmp "$baseline/$binary" "$installed/$binary"
    cmp "$baseline/MarketWeftNotices/source-revision.txt" "$installed/MarketWeftNotices/source-revision.txt"
    run_test "$device" "$result-upgrade-seed.xcresult" SimulatorUpgradeTests/testSeedsUpgradeWorkspace
    run_test "$device" "$result-baseline-reopen.xcresult" SimulatorUpgradeTests/testReopensUpgradeWorkspace
    reboot_for_upgrade "$device"
    original_data=$(xcrun simctl get_app_container "$device" "$identifier" data)
    printf '%s\n' 'MarketWeft simulator document before upgrade' >"$work/upgrade-document.txt"
    cp "$work/upgrade-document.txt" "$original_data/Documents/upgrade-document.txt"

    xcrun simctl install "$device" "$app"
    installed=$(xcrun simctl get_app_container "$device" "$identifier" app)
    cmp "$app/$binary" "$installed/$binary"
    cmp "$app/MarketWeftNotices/source-revision.txt" "$installed/MarketWeftNotices/source-revision.txt"
    upgraded_data=$(xcrun simctl get_app_container "$device" "$identifier" data)
    cmp "$work/upgrade-document.txt" "$upgraded_data/Documents/upgrade-document.txt"
    run_test "$device" "$result-upgrade-reopen.xcresult" SimulatorUpgradeTests/testReopensUpgradeWorkspace

    xcrun simctl uninstall "$device" "$identifier"
    xcrun simctl install "$device" "$app"
    installed=$(xcrun simctl get_app_container "$device" "$identifier" app)
    cmp "$app/$binary" "$installed/$binary"
    clean_data=$(xcrun simctl get_app_container "$device" "$identifier" data)
    test ! -e "$clean_data/Documents/upgrade-document.txt"
    run_test "$device" "$result-startup.xcresult" SimulatorStartupTests/testLoadsBundledTerminalAndExactQuote

    start_canary "$family"
    run_test "$device" "$result-import.xcresult" SimulatorImportTests/testImportsCSVFromFiles "$canary_port"
    stop_canary
    xcrun simctl launch --terminate-running-process "$device" "$identifier" | tee "$result-relaunch.txt"
    run_test "$device" "$result-recovery.xcresult" SimulatorImportTests/testRecoversCSVAfterLoopbackLoss "$canary_port"

    run_test "$device" "$result-export.xcresult" SimulatorWorkspaceBackupTests/testExportsWorkspaceToFiles
    app_data=$(xcrun simctl get_app_container "$device" "$identifier" data)
    backups=("$app_data/Documents/Downloads/"marketweft-workspace-*.marketweft.json)
    test "${#backups[@]}" = 1
    test -s "${backups[0]}"
    jq -e --rawfile csv apps/desktop/tests/fixtures/native-verification.csv '
        .format == "marketweft-workspace" and .manifest.seriesCount == 1 and
        .manifest.barCount == 2 and .manifest.preferences.selected == "LOCAL:IOSCSV" and
        .manifest.series[0].csv == $csv
    ' "${backups[0]}" >/dev/null
    preserved="$fixture_data/Documents/preserved-workspace.marketweft.json"
    cp "${backups[0]}" "$preserved"
    xcrun simctl uninstall "$device" "$identifier"
    xcrun simctl install "$device" "$app"
    fresh_data=$(xcrun simctl get_app_container "$device" "$identifier" data)
    test "$fresh_data" != "$app_data"
    test ! -e "$fresh_data/Documents/Downloads"
    installed=$(xcrun simctl get_app_container "$device" "$identifier" app)
    cmp "$app/$binary" "$installed/$binary"
    run_test "$device" "$result-restore.xcresult" SimulatorWorkspaceBackupTests/testRestoresWorkspaceIntoFreshInstall
    cp "$preserved" "$result-restored-workspace.marketweft.json"
    xcrun simctl shutdown "$device"
    printf 'Verified the exact MarketWeft bundle on the %s simulator.\n' "$family"
done

archive="MarketWeft-ios-simulator-$version-arm64.zip"
ditto -c -k --keepParent "$app" "reports/$archive"
(cd reports && shasum -a 256 "$archive" >"$archive.sha256")

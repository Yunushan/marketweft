#!/usr/bin/env bash
set -euo pipefail

machine=$1
baseline=$(realpath "$2")
candidate=$(realpath "$3")
result_prefix=${4%.xcresult}
work=$(mktemp -d)
mountpoint="$work/image"
mounted=false
cleanup() {
    if "$mounted"; then hdiutil detach "$mountpoint" -quiet || return 1; fi
    rm -rf -- "$work"
}
trap cleanup EXIT

for artifact in "$baseline" "$candidate"; do
    (cd "$(dirname "$artifact")" && shasum -a 256 -c "$(basename "$artifact").sha256")
done
mkdir -p "$work/Applications" "$mountpoint"
ditto -x -k "$baseline" "$work/Applications"
installed="$work/Applications/MarketWeft.app"
next="$work/Candidate.app"
hdiutil attach "$candidate" -readonly -nobrowse -mountpoint "$mountpoint"
mounted=true
ditto "$mountpoint/MarketWeft.app" "$next"
hdiutil detach "$mountpoint"
mounted=false

for bundle in "$installed" "$next"; do
    codesign --verify --deep --strict "$bundle"
    test "$(xcrun lipo -archs "$bundle/Contents/MacOS/marketweft-desktop")" = "$machine"
done
test "$(plutil -extract CFBundleShortVersionString raw -o - "$installed/Contents/Info.plist")" = 0.8.0
test "$(plutil -extract CFBundleShortVersionString raw -o - "$next/Contents/Info.plist")" = 0.9.0
test "$(cat "$next/Contents/Resources/source-revision.txt")" = "$(git rev-parse HEAD)"
printf '%s\n' 'preserve this file across app upgrades' > "$work/Applications/user-created.txt"
cat > "$work/native-verification.csv" <<'CSV'
time,open,high,low,close,volume
2025-06-02,25,28,24,27,500
2025-06-03,27,30,26,29,800
CSV

test_workspace() {
    local phase=$1
    local result="$result_prefix-$phase.xcresult"
    xcodebuild -project apps/desktop/tests/macos-file-picker/FilePicker.xcodeproj -scheme FilePicker \
        -destination "platform=macOS,arch=$machine" -derivedDataPath "$work/build" \
        -resultBundlePath "$result" -parallel-testing-enabled NO -testLanguage en -testRegion US \
        "MARKETWEFT_APPLICATION_PATH=$installed" "MARKETWEFT_WORKSPACE_PHASE=$phase" \
        "MARKETWEFT_CSV_PATH=$work/native-verification.csv" test
    xcrun xcresulttool get test-results summary --path "$result" |
        jq -e '.totalTestCount == 1 and .passedTests == 1' >/dev/null
}
test_workspace seed
mv "$installed" "$work/Previous.app"
mv "$next" "$installed"
test "$(cat "$work/Applications/user-created.txt")" = 'preserve this file across app upgrades'
test "$(cat "$installed/Contents/Resources/source-revision.txt")" = "$(git rev-parse HEAD)"
codesign --verify --deep --strict "$installed"
test_workspace reopen

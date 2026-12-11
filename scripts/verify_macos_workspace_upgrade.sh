#!/usr/bin/env bash
set -euo pipefail

case $# in
    4|5) ;;
    *) echo 'Usage: verify_macos_workspace_upgrade.sh ARCH BASELINE.zip CANDIDATE.dmg RESULT.xcresult [PUBLISHER_TEAM_ID]' >&2; exit 2 ;;
esac
publisher_requirement=
if [[ $# == 5 ]]; then
    if [[ ! $5 =~ ^[A-Z0-9]{10}$ ]]; then
        echo 'The publisher Team ID must contain ten uppercase letters or digits.' >&2
        exit 2
    fi
    # Apple TN3127 identifies these certificate extensions as Developer ID Application.
    publisher_requirement="anchor apple generic and certificate 1[field.1.2.840.113635.100.6.2.6] exists and certificate leaf[field.1.2.840.113635.100.6.1.13] exists and certificate leaf[subject.OU] = \"$5\""
fi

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
if [[ -n $publisher_requirement ]]; then
    csreq -r "=$publisher_requirement" -t >/dev/null
    if ! codesign --verify -R "=$publisher_requirement" "$candidate"; then
        echo 'The disk image must be signed by the expected Developer ID publisher.' >&2
        exit 1
    fi
    xcrun stapler validate "$candidate"
    spctl --assess --type open --context context:primary-signature --verbose "$candidate"
fi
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
if [[ -n $publisher_requirement ]]; then
    identifier=$(node -p 'require("./apps/desktop/tauri.conf.json").identifier')
    codesign --verify -R "=$publisher_requirement and identifier \"$identifier\"" "$next"
    spctl --assess --type execute --verbose "$next"
fi
version=$(node -p 'require("./package.json").version')
test "$(plutil -extract CFBundleShortVersionString raw -o - "$installed/Contents/Info.plist")" = 0.9.1
test "$(plutil -extract CFBundleShortVersionString raw -o - "$next/Contents/Info.plist")" = "$version"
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

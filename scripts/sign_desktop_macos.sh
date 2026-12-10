#!/usr/bin/env bash
set -euo pipefail

if [[ $# != 4 ]]; then
    echo 'Usage: sign_desktop_macos.sh APPLICATION.zip OUTPUT.dmg DEVELOPER_ID_IDENTITY NOTARY_KEYCHAIN_PROFILE' >&2
    exit 2
fi
archive=$(realpath "$1")
destination="$(realpath "$(dirname "$2")")/$(basename "$2")"
identity=$3
notary_profile=$4
if [[ ! -f $archive || $archive != *.zip || $destination != *.dmg || -e $destination || -e $destination.sha256 ]]; then
    echo 'Provide a build ZIP and a new DMG output path in an existing directory.' >&2
    exit 2
fi

(cd "$(dirname "$archive")" && shasum -a 256 -c "$(basename "$archive").sha256")
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
ditto -x -k "$archive" "$work/image"
bundle="$work/image/MarketWeft.app"
codesign --verify --deep --strict "$bundle"
test "$(cat "$bundle/Contents/Resources/source-revision.txt")" = "$(git rev-parse HEAD)"
codesign --force --sign "$identity" --options runtime --timestamp "$bundle"
codesign --verify --deep --strict "$bundle"
ln -s /Applications "$work/image/Applications"

disk="$work/$(basename "$destination")"
hdiutil create -srcfolder "$work/image" -volname MarketWeft -fs HFS+ -format UDZO "$disk"
codesign --sign "$identity" --timestamp "$disk"
codesign --verify "$disk"
if ! xcrun notarytool submit "$disk" --keychain-profile "$notary_profile" --wait --output-format json > "$work/notarization.json"; then
    cat "$work/notarization.json" >&2
    exit 1
fi
cat "$work/notarization.json"
jq -e '.status == "Accepted"' "$work/notarization.json" >/dev/null
xcrun stapler staple "$disk"
xcrun stapler validate "$disk"
(cd "$work" && shasum -a 256 "$(basename "$disk")" > "$(basename "$disk").sha256")
mv "$disk" "$destination"
mv "$disk.sha256" "$destination.sha256"

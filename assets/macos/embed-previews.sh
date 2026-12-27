#!/usr/bin/env bash
# Puts Finder's two extensions into an app bundle and seals it again (ADR 0532):
#   embed-previews.sh Encrust.app path/to/encrust-quicklook
# With no arguments it is the packager's hook: it runs before every format on every system, and
# has work only between the bundle and the disk image of a release, whose paths come by name.
set -euo pipefail

if [ $# = 0 ]; then
  [ "${CARGO_PACKAGER_FORMAT:-}" = dmg ] && [ -n "${ENCRUST_BUNDLE:-}" ] || exit 0
  set -- "$ENCRUST_BUNDLE" "$ENCRUST_QUICKLOOK"
fi

app=$1
binary=$2
here=$(cd "$(dirname "$0")" && pwd)

value() { plutil -extract "$1" raw -o - "$app/Contents/Info.plist"; }
id=$(value CFBundleIdentifier)
version=$(value CFBundleShortVersionString)
build=$(value CFBundleVersion)

for name in Thumbnail Preview; do
  extension="$app/Contents/PlugIns/Encrust$name.appex"
  rm -rf "$extension"
  mkdir -p "$extension/Contents/MacOS"
  cp "$binary" "$extension/Contents/MacOS/encrust-quicklook"
  plist="$extension/Contents/Info.plist"
  cp "$here/previews/$name.plist" "$plist"
  # The system loads an extension only under its app's own id.
  plutil -insert CFBundleIdentifier -string "$id.$(tr '[:upper:]' '[:lower:]' <<<"$name")" "$plist"
  plutil -insert CFBundleShortVersionString -string "$version" "$plist"
  plutil -insert CFBundleVersion -string "$build" "$plist"
  # Without the sandbox entitlement the system refuses to start an extension at all.
  codesign --force --sign - --entitlements "$here/previews/entitlements.plist" "$extension"
done

# Never `--deep`: it would sign the extensions again without their entitlements.
codesign --force --sign - "$app"
codesign --verify --deep --strict "$app"

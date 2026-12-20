#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
cargo build --release --locked "$@"
stage=$(mktemp -d)
app="$stage/Drawt.app/Contents"
mkdir -p "$app/MacOS" "$app/Resources" target/Drawt.iconset
cp target/release/drawt "$app/MacOS/drawt"
cp macos/Info.plist "$app/"
if [[ ! -f target/Drawt.icns || macos/icon.swift -nt target/Drawt.icns ]]; then
    xcrun swift macos/icon.swift target/Drawt.iconset
    iconutil -c icns target/Drawt.iconset -o target/Drawt.icns
fi
cp target/Drawt.icns "$app/Resources/"
# Sign outside iCloud Drive so the bundle receives no Finder metadata during signing.
codesign --force --sign - "$stage/Drawt.app"
codesign --verify --strict "$stage/Drawt.app"
ditto "$stage/Drawt.app" Drawt.app
codesign --verify Drawt.app

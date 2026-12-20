#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
dist=false
if [[ "${1:-}" == --dist ]]; then
    shift
    dist=true
    # Keep local Cargo and home paths out of the shared binary.
    export RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }--remap-path-prefix=$HOME/.cargo=cargo --remap-path-prefix=$HOME/.rustup=rustup --remap-path-prefix=$HOME=local"
fi
target_dir="${CARGO_TARGET_DIR:-target}"
cargo build --release --locked --target-dir "$target_dir" "$@"
stage=$(mktemp -d)
app="$stage/Drawt.app/Contents"
mkdir -p "$app/MacOS" "$app/Resources" "$target_dir/Drawt.iconset"
cp "$target_dir/release/drawt" "$app/MacOS/drawt"
cp macos/Info.plist "$app/"
if [[ ! -f "$target_dir/Drawt.icns" || macos/icon.swift -nt "$target_dir/Drawt.icns" ]]; then
    xcrun swift macos/icon.swift "$target_dir/Drawt.iconset"
    iconutil -c icns "$target_dir/Drawt.iconset" -o "$target_dir/Drawt.icns"
fi
cp "$target_dir/Drawt.icns" "$app/Resources/"
# Sign outside iCloud Drive so the bundle receives no Finder metadata during signing.
codesign --force --sign - "$stage/Drawt.app"
codesign --verify --strict "$stage/Drawt.app"
if [[ "$dist" == true ]]; then
    archive=Drawt-macOS-arm64.zip
    if [[ "$(lipo -archs "$app/MacOS/drawt")" != arm64 ]]; then
        echo "Paylaşım paketi için Apple Silicon (arm64) derlemesi gerekiyor." >&2
        exit 1
    fi
    ditto -c -k --norsrc --keepParent "$stage/Drawt.app" "$stage/$archive"
    ditto -x -k "$stage/$archive" "$stage/check"
    test -x "$stage/check/Drawt.app/Contents/MacOS/drawt"
    codesign --verify --strict "$stage/check/Drawt.app"
    mv "$stage/$archive" "./$archive"
    echo "Paylaşım paketi hazır: $archive"
else
    ditto "$stage/Drawt.app" Drawt.app
    codesign --verify Drawt.app
fi

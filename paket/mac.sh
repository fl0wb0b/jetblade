#!/bin/bash
# Baut Jetblade.app für Apple- und Intel-Macs und packt sie als zip.
# Aufruf: paket/mac.sh [Zielordner]
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
# Die beiden Bundle-Felder erhalten nur den numerischen Teil der Cargo-Version.
version=${version%%[-+]*}
ziel=${CARGO_TARGET_DIR:-target}
aus=${1:-$ziel/paket}
export MACOSX_DEPLOYMENT_TARGET=11.0
cargo build --release --locked --target aarch64-apple-darwin --target x86_64-apple-darwin
ordner="$aus/Jetblade-mac"
app="$ordner/Jetblade.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
lipo -create -output "$app/Contents/MacOS/jetblade" \
  "$ziel/aarch64-apple-darwin/release/jetblade" "$ziel/x86_64-apple-darwin/release/jetblade"
cp paket/symbol.icns "$app/Contents/Resources/symbol.icns"
sed "s/VERSION/$version/g" paket/Info.plist > "$app/Contents/Info.plist"
cp assets/sound/HERKUNFT.txt assets/fonts/OFL.txt "$app/Contents/Resources/"
cp assets/sound/HERKUNFT.txt assets/fonts/OFL.txt docs/release/DRITTANBIETER*.txt "$ordner/"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
ditto -c -k --keepParent "$ordner" "$aus/Jetblade-mac.zip"
echo "$aus/Jetblade-mac.zip"

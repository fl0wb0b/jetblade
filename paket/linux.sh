#!/bin/bash
# Baut Jetblade für Linux x64 und packt es als tar.gz.
# Aufruf: paket/linux.sh [Zielordner]
set -euo pipefail
cd "$(dirname "$0")/.."
ziel=${CARGO_TARGET_DIR:-target}
aus=${1:-$ziel/paket}
cargo build --release --locked
ordner="$aus/Jetblade-linux"
mkdir -p "$ordner"
cp "$ziel/release/jetblade" "$ordner/jetblade"
chmod 755 "$ordner/jetblade"
cp paket/symbol.svg assets/sound/HERKUNFT.txt assets/fonts/OFL.txt "$ordner/"
cp docs/release/DRITTANBIETER*.txt "$ordner/"
tar -czf "$aus/Jetblade-linux.tar.gz" -C "$aus" Jetblade-linux
echo "$aus/Jetblade-linux.tar.gz"

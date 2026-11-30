#!/usr/bin/env bash
# Costruisce zycon-vpnd per il target e lo mette dove Tauri cerca l'`externalBin`:
# src-tauri/binaries/zycon-vpnd-<target>[.exe]. Su macOS «universal» unisce i due con lipo.
set -euo pipefail
target="$1"
out=src-tauri/binaries
mkdir -p "$out"
if [ "$target" = "universal-apple-darwin" ]; then
    for t in aarch64-apple-darwin x86_64-apple-darwin; do
        cargo build --locked --release -p zycon-vpnd --target "$t"
    done
    lipo -create -output "$out/zycon-vpnd-$target" \
        target/aarch64-apple-darwin/release/zycon-vpnd target/x86_64-apple-darwin/release/zycon-vpnd
    lipo -info "$out/zycon-vpnd-$target"
else
    cargo build --locked --release -p zycon-vpnd --target "$target"
    ext=""
    case "$target" in *windows*) ext=".exe" ;; esac
    cp "target/$target/release/zycon-vpnd$ext" "$out/zycon-vpnd-$target$ext"
fi
ls -l "$out"

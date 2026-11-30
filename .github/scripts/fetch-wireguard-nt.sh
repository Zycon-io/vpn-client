#!/usr/bin/env bash
# DLL firmata di WireGuardNT per il servizio Windows: zip verificato con sha256.
set -euo pipefail
work="$(mktemp -d)"
curl -fsSL "$WIREGUARD_NT_URL" -o "$work/wireguard-nt.zip"
echo "$WIREGUARD_NT_SHA256  $work/wireguard-nt.zip" | sha256sum -c -
unzip -q "$work/wireguard-nt.zip" -d "$work"
dest=src-tauri/resources-windows/binaries
mkdir -p "$dest"
cp "$work/wireguard-nt/bin/amd64/wireguard.dll" "$dest/wireguard-amd64.dll"
ls -l "$dest"

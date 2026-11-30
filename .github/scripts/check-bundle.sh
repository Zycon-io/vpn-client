#!/usr/bin/env bash
# Il servizio è dove l'app lo cerca per «Installa servizio» (accanto all'eseguibile) e
# risponde con la stessa versione del binario costruito.
#   check-bundle.sh linux|macos <target/.../release/bundle> <zycon-vpnd costruito>
set -euo pipefail
os="$1"; dir="$2"; built="$3"
want="$("$built" --version)"
same() {
    got="$("$1" --version)"
    echo "$1 → $got"
    [ "$got" = "$want" ] || { echo "::error::$got invece di $want"; exit 1; }
}
if [ "$os" = linux ]; then
    deb="$(ls "$dir"/deb/*.deb)"
    dpkg-deb -c "$deb" | tee "$RUNNER_TEMP/deb.txt" | grep -E 'usr/(bin/zycon-vpnd|lib/systemd/system/zycon-vpnd.service|lib/sysusers.d/zycon-vpnd.conf)$'
    [ "$(grep -cE 'usr/(bin/zycon-vpnd|lib/systemd/system/zycon-vpnd.service|lib/sysusers.d/zycon-vpnd.conf)$' "$RUNNER_TEMP/deb.txt")" = 3 ]
    # Percorso assoluto: l'estrazione gira dentro un'altra cartella.
    appimage="$(realpath "$(ls "$dir"/appimage/*.AppImage)")"
    chmod +x "$appimage"
    out="$RUNNER_TEMP/appimage"; rm -rf "$out"; mkdir -p "$out"
    # L'estrazione non usa FUSE.
    (cd "$out" && "$appimage" --appimage-extract 'usr/bin/*' >/dev/null)
    ls -l "$out/squashfs-root/usr/bin"
    test -x "$out/squashfs-root/usr/bin/zycon-vpn"
    same "$out/squashfs-root/usr/bin/zycon-vpnd"
else
    app="$(ls -d "$dir"/macos/*.app)"
    test -x "$app/Contents/MacOS/zycon-vpn"
    lipo -info "$app/Contents/MacOS/zycon-vpnd"
    same "$app/Contents/MacOS/zycon-vpnd"
    plutil -lint "$app/Contents/Resources/io.zycon.vpnd.plist"
    # Firma ad-hoc (o Developer ID se configurata): Apple Silicon non esegue codice non firmato.
    codesign --verify --deep --verbose=2 "$app"
    codesign -dv "$app" 2>&1 | grep -E '^(Signature|TeamIdentifier|Identifier)'
    ls "$dir"/dmg/*.dmg
fi

#!/bin/sh
# Installa / disinstalla il LaunchDaemon di zycon-vpnd. Lo lancia l'app con la password
# d'amministratore (`osascript` → `do shell script … with administrator privileges`) o la CI con sudo.
#
#   install <zycon-vpnd> <io.zycon.vpnd.plist> <utente> <sha256>   file presi dall'app
#                                  (Contents/MacOS, Contents/Resources); sha256 dei due concatenati
#   uninstall [--purge]            --purge toglie anche chiavi, log e gruppo
#
# Idempotente: ripeterlo aggiorna il binario e ricarica il servizio.
# ZYCON_SETUP_ROOT (solo test) antepone una radice finta e salta chown; l'app non lo passa mai.
# Uscite: 2 uso, 3 file alterati, 4 utente non valido, 6 avvio fallito.
set -eu
umask 022
ROOT="${ZYCON_SETUP_ROOT:-}"
GROUP=zycon-vpn
LABEL=io.zycon.vpnd
BIN="$ROOT/Library/PrivilegedHelperTools/zycon-vpnd"
PLIST="$ROOT/Library/LaunchDaemons/$LABEL.plist"
STATE="$ROOT/Library/Application Support/zycon-vpnd"

die() { echo "zycon-vpnd-setup: $2" >&2; exit "$1"; }
[ -n "$ROOT" ] || [ "$(id -u)" = 0 ] || die 2 "serve root"
own() { [ -n "$ROOT" ] || chown root:wheel "$@"; }

stop_service() {
    launchctl bootout "system/$LABEL" 2>/dev/null || true
    n=0
    while launchctl print "system/$LABEL" >/dev/null 2>&1; do
        n=$((n + 1)); [ "$n" -lt 50 ] || break; sleep 0.2
    done
}

# Copia nella destinazione, verifica e solo allora sostituisce (atomico con mv).
place() {
    cp "$1" "$3.new" || die 3 "manca $1"
    chmod "$2" "$3.new"; own "$3.new"
    # Niente quarantena sul binario copiato: l'utente ha appena autorizzato l'installazione.
    xattr -d com.apple.quarantine "$3.new" 2>/dev/null || true
}

do_install() {
    case "$3" in root|"") die 4 "utente non valido: $3" ;; esac
    id -u "$3" >/dev/null 2>&1 || die 4 "utente inesistente: $3"
    mkdir -p "${BIN%/*}" "${PLIST%/*}"
    place "$1" 0755 "$BIN"
    place "$2" 0644 "$PLIST"
    got="$(cat "$BIN.new" "$PLIST.new" | shasum -a 256 | cut -d' ' -f1)"
    if [ "$got" != "$4" ]; then
        rm -f "$BIN.new" "$PLIST.new"
        die 3 "file alterati (sha256 $got)"
    fi
    grep -q "<string>/Library/PrivilegedHelperTools/zycon-vpnd</string>" "$PLIST.new" \
        || { rm -f "$BIN.new" "$PLIST.new"; die 3 "plist inatteso"; }
    if ! dseditgroup -o read "$GROUP" >/dev/null 2>&1; then
        dseditgroup -o create -r "Zycon VPN" "$GROUP"
    fi
    dseditgroup -o edit -a "$3" -t user "$GROUP"
    stop_service
    mv -f "$BIN.new" "$BIN"
    mv -f "$PLIST.new" "$PLIST"
    launchctl enable "system/$LABEL"
    # Subito dopo bootout launchd può rispondere «Input/output error»: si riprova un poco.
    n=0
    until launchctl bootstrap system "$PLIST"; do
        n=$((n + 1)); [ "$n" -lt 10 ] || die 6 "avvio non riuscito: vedi /var/log/zycon-vpnd.log"
        sleep 0.5
    done
}

do_uninstall() {
    stop_service
    rm -f "$PLIST" "$BIN"
    if [ "${1:-}" = "--purge" ]; then
        rm -rf "$STATE" "$ROOT/var/log/zycon-vpnd.log"
        dseditgroup -o delete "$GROUP" 2>/dev/null || true
    fi
}

cmd="${1:-}"
[ $# -eq 0 ] || shift
# Funzioni chiamate fuori da liste && / ||: lì dentro `set -e` non varrebbe.
case "$cmd" in
    install)
        [ $# -eq 4 ] || die 2 "uso: install <zycon-vpnd> <plist> <utente> <sha256>"
        do_install "$1" "$2" "$3" "$4" ;;
    uninstall) do_uninstall "${1:-}" ;;
    *) die 2 "uso: install <zycon-vpnd> <plist> <utente> <sha256> | uninstall [--purge]" ;;
esac

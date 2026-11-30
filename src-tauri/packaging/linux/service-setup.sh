#!/bin/sh
# Installa / disinstalla zycon-vpnd fuori dal .deb (AppImage). Lo lancia l'app con pkexec
# (`pkexec /bin/sh -c "<questo testo>" zycon-vpnd-setup ...`) o la CI con sudo.
#
#   install <cartella> <utente> <sha256>   cartella con zycon-vpnd, zycon-vpnd.service,
#                                          zycon-vpnd.sysusers; sha256 dei tre file concatenati
#   uninstall [--purge]                    --purge toglie anche chiavi e gruppo
#
# Idempotente: ripeterlo aggiorna il binario e riavvia il servizio. Se il servizio è del .deb
# (/usr/lib/systemd/system) installa solo gruppo e avvio, e non disinstalla.
# ZYCON_SETUP_ROOT (solo test) antepone una radice finta ai percorsi; pkexec azzera l'ambiente.
# Uscite: 2 uso, 3 file alterati, 4 utente non valido, 5 servizio del pacchetto, 6 avvio fallito.
set -eu
umask 022
ROOT="${ZYCON_SETUP_ROOT:-}"
GROUP=zycon-vpn
UNIT=zycon-vpnd.service
BIN="$ROOT/usr/local/bin/zycon-vpnd"
UNIT_FILE="$ROOT/usr/local/lib/systemd/system/$UNIT"
SYSUSERS="$ROOT/usr/local/lib/sysusers.d/zycon-vpnd.conf"
PKG_UNIT="$ROOT/usr/lib/systemd/system/$UNIT"
PKG_SYSUSERS="$ROOT/usr/lib/sysusers.d/zycon-vpnd.conf"

die() { echo "zycon-vpnd-setup: $2" >&2; exit "$1"; }
[ -n "$ROOT" ] || [ "$(id -u)" = 0 ] || die 2 "serve root"

create_group() {
    if command -v systemd-sysusers >/dev/null 2>&1; then
        systemd-sysusers "$1"
    elif ! getent group "$GROUP" >/dev/null; then
        groupadd --system "$GROUP"
    fi
}

install_files() {
    src="$1"; sum="$2"
    tmp="$ROOT/usr/local/lib/.zycon-vpnd-setup.$$"
    rm -rf "$tmp"; mkdir -p "$tmp"; chmod 0700 "$tmp"
    trap 'rm -rf "$tmp"' EXIT
    # Copia in una cartella di root e poi verifica: nessuno può cambiare i file dopo il controllo.
    for f in zycon-vpnd zycon-vpnd.service zycon-vpnd.sysusers; do
        cp "$src/$f" "$tmp/$f" || die 3 "manca $f"
    done
    got="$(cat "$tmp/zycon-vpnd" "$tmp/zycon-vpnd.service" "$tmp/zycon-vpnd.sysusers" | sha256sum | cut -d' ' -f1)"
    [ "$got" = "$sum" ] || die 3 "file alterati (sha256 $got)"
    sed 's#^ExecStart=/usr/bin/zycon-vpnd #ExecStart=/usr/local/bin/zycon-vpnd #' \
        "$tmp/zycon-vpnd.service" > "$tmp/unit"
    grep -q '^ExecStart=/usr/local/bin/zycon-vpnd ' "$tmp/unit" || die 3 "ExecStart inatteso nella unit"
    mkdir -p "${BIN%/*}" "${UNIT_FILE%/*}" "${SYSUSERS%/*}"
    # Sostituzione atomica: il servizio in esecuzione tiene il vecchio file finché non riparte.
    install -m 0755 "$tmp/zycon-vpnd" "$BIN.new"
    mv -f "$BIN.new" "$BIN"
    install -m 0644 "$tmp/unit" "$UNIT_FILE"
    install -m 0644 "$tmp/zycon-vpnd.sysusers" "$SYSUSERS"
}

do_install() {
    case "$2" in root|"") die 4 "utente non valido: $2" ;; esac
    getent passwd "$2" >/dev/null || die 4 "utente inesistente: $2"
    if [ -f "$PKG_UNIT" ]; then
        # Servizio del .deb: niente file nostri che lo coprano (/usr/local ha la precedenza).
        rm -f "$BIN" "$UNIT_FILE" "$SYSUSERS"
        create_group "$PKG_SYSUSERS"
    else
        install_files "$1" "$3"
        create_group "$SYSUSERS"
    fi
    usermod -aG "$GROUP" "$2"
    systemctl daemon-reload
    systemctl enable "$UNIT"
    systemctl restart "$UNIT" || die 6 "avvio non riuscito: journalctl -u $UNIT"
}

do_uninstall() {
    if [ -f "$PKG_UNIT" ]; then
        die 5 "servizio installato dal pacchetto: rimuovilo con il gestore pacchetti"
    fi
    systemctl disable --now "$UNIT" 2>/dev/null || true
    rm -f "$BIN" "$UNIT_FILE" "$SYSUSERS"
    systemctl daemon-reload
    if [ "${1:-}" = "--purge" ]; then
        rm -rf "$ROOT/var/lib/zycon-vpnd"
        groupdel "$GROUP" 2>/dev/null || true
    fi
}

cmd="${1:-}"
[ $# -eq 0 ] || shift
# Funzioni chiamate fuori da liste && / ||: lì dentro `set -e` non varrebbe.
case "$cmd" in
    install)
        [ $# -eq 3 ] || die 2 "uso: install <cartella> <utente> <sha256>"
        do_install "$1" "$2" "$3" ;;
    uninstall) do_uninstall "${1:-}" ;;
    *) die 2 "uso: install <cartella> <utente> <sha256> | uninstall [--purge]" ;;
esac

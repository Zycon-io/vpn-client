#!/bin/sh
# postinst del .deb: gruppo zycon-vpn, utente che installa nel gruppo, servizio attivo.
set -e
if command -v systemd-sysusers >/dev/null 2>&1; then
    systemd-sysusers /usr/lib/sysusers.d/zycon-vpnd.conf
elif ! getent group zycon-vpn >/dev/null; then
    groupadd --system zycon-vpn
fi
# Chi ha lanciato l'installazione (sudo, pkexec o il gestore pacchetti grafico) usa l'app.
INSTALLER="${SUDO_USER:-}"
if [ -z "$INSTALLER" ] && [ -n "${PKEXEC_UID:-}" ]; then
    INSTALLER="$(getent passwd "$PKEXEC_UID" | cut -d: -f1)"
fi
if [ -n "$INSTALLER" ] && [ "$INSTALLER" != "root" ]; then
    usermod -aG zycon-vpn "$INSTALLER" || true
fi
if [ -d /run/systemd/system ]; then
    systemctl daemon-reload
    systemctl enable zycon-vpnd.service
    systemctl restart zycon-vpnd.service || true
fi
exit 0

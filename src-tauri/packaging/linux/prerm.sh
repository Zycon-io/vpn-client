#!/bin/sh
# prerm del .deb: il servizio si ferma (abbassa il tunnel) prima di togliere i file.
set -e
if [ -d /run/systemd/system ]; then
    systemctl stop zycon-vpnd.service || true
    if [ "$1" = "remove" ] || [ "$1" = "purge" ]; then
        systemctl disable zycon-vpnd.service || true
    fi
fi
exit 0

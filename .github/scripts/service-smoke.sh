#!/usr/bin/env bash
# Prova vera, sul runner (sudo senza password), dello script che l'app esegue con pkexec / osascript:
# installa due volte (idempotenza), il servizio risponde a daemon.hello con la versione del binario,
# il socket ha i permessi giusti, poi disinstalla e verifica che non resti nulla.
#   service-smoke.sh linux <zycon-vpnd>
#   service-smoke.sh macos <zycon-vpnd>
set -euo pipefail
os="$1"; bin="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
user="$(id -un)"
want="$("$bin" --version | sed 's/^zycon-vpnd //')"
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
cat > "$tmp/hello.py" <<'EOF'
import json, socket, sys
s = socket.socket(socket.AF_UNIX)
s.settimeout(10)
s.connect(sys.argv[1])
s.sendall(b'{"id":1,"method":"daemon.hello","params":{"protocol":1}}\n')
buf = b""
while not buf.endswith(b"\n"):
    chunk = s.recv(65536)
    if not chunk:
        break
    buf += chunk
r = json.loads(buf)
assert r.get("ok"), r
print(r["result"]["version"])
EOF

wait_socket() {
    for _ in $(seq 1 50); do [ -S "$1" ] && return 0; sleep 0.4; done
    echo "::error::socket $1 assente"; return 1
}

check_version() {
    got="$1"
    echo "daemon.hello → $got (atteso $want)"
    [ "$got" = "$want" ] || { echo "::error::versione $got invece di $want"; exit 1; }
}

if [ "$os" = linux ]; then
    script=src-tauri/packaging/linux/service-setup.sh
    sock=/run/zycon-vpnd.sock
    cp "$bin" "$tmp/zycon-vpnd"
    cp daemon/packaging/linux/zycon-vpnd.service daemon/packaging/linux/zycon-vpnd.sysusers "$tmp/"
    sum="$(cat "$tmp/zycon-vpnd" "$tmp/zycon-vpnd.service" "$tmp/zycon-vpnd.sysusers" | sha256sum | cut -d' ' -f1)"
    for round in 1 2; do
        echo "== installazione $round"
        sudo sh "$script" install "$tmp" "$user" "$sum"
    done
    systemctl is-active zycon-vpnd.service
    systemctl show -p ExecStart zycon-vpnd.service | grep -q /usr/local/bin/zycon-vpnd
    wait_socket "$sock"
    [ "$(stat -c '%U:%G %a' "$sock")" = "root:zycon-vpn 660" ] || { stat "$sock"; exit 1; }
    # Come fa «Riapri l'app»: sg dà il gruppo nuovo senza un nuovo accesso.
    check_version "$(sg zycon-vpn -c "python3 '$tmp/hello.py' $sock")"
    echo "== file alterati: rifiutati"
    printf x >> "$tmp/zycon-vpnd"
    if sudo sh "$script" install "$tmp" "$user" "$sum"; then echo "::error::accettato"; exit 1; fi
    echo "== disinstallazione"
    sudo sh "$script" uninstall --purge
    if systemctl is-active --quiet zycon-vpnd.service; then echo "::error::ancora attivo"; exit 1; fi
    for f in /usr/local/bin/zycon-vpnd /usr/local/lib/systemd/system/zycon-vpnd.service \
             /usr/local/lib/sysusers.d/zycon-vpnd.conf "$sock"; do
        [ ! -e "$f" ] || { echo "::error::rimasto $f"; exit 1; }
    done
else
    script=src-tauri/packaging/macos/service-setup.sh
    sock=/var/run/zycon-vpnd.sock
    plist=daemon/packaging/macos/io.zycon.vpnd.plist
    plutil -lint "$plist"
    sum="$(cat "$bin" "$plist" | shasum -a 256 | cut -d' ' -f1)"
    for round in 1 2; do
        echo "== installazione $round"
        sudo sh "$script" install "$bin" "$plist" "$user" "$sum"
    done
    sudo launchctl print system/io.zycon.vpnd | head -20
    wait_socket "$sock"
    ls -l "$sock"
    [ "$(stat -f '%Su:%Sg %Lp' "$sock")" = "root:zycon-vpn 660" ] || exit 1
    dseditgroup -o checkmember -m "$user" zycon-vpn
    check_version "$(sudo python3 "$tmp/hello.py" "$sock")"
    # Da utente: sudo -u rilegge i gruppi; se la cache di opendirectoryd è in ritardo è solo un avviso.
    sudo -u "$user" python3 "$tmp/hello.py" "$sock" || echo "::warning::hello come $user non riuscito"
    echo "== disinstallazione"
    sudo sh "$script" uninstall --purge
    if sudo launchctl print system/io.zycon.vpnd >/dev/null 2>&1; then echo "::error::ancora caricato"; exit 1; fi
    for f in /Library/PrivilegedHelperTools/zycon-vpnd /Library/LaunchDaemons/io.zycon.vpnd.plist; do
        [ ! -e "$f" ] || { echo "::error::rimasto $f"; exit 1; }
    done
fi
echo "servizio: installazione, aggiornamento e disinstallazione riusciti"

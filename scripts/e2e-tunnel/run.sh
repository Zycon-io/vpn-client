#!/bin/sh
# Percorso completo vero, senza root: backend locale (DEBUG, manager locale di
# `frontend/services/vpn_locale`), zycon-vpnd vero in un user+net namespace,
# WireGuard del kernel come server, core Rust dell'app (`it_tunnel`).
#
# Richiede: un ambiente di prova del backend Zycon acceso (database e rete), docker, unshare/nsenter, ip, wg, wg-quick, cargo.
# Accende un secondo `web` (suo, porta 18001) con la stessa immagine e lo
# stesso database, con VPN_LOCALE_ENDPOINT/VPN_LOCALE_DIR; alla fine lo toglie,
# e cancella le connessioni `e2e-tunnel-*` create.
#
# uso: scripts/e2e-tunnel/run.sh   (variabili sotto; ZYCON_IT_USER e ZYCON_IT_PASSWORD obbligatorie)
set -eu
REPO=$(cd "$(dirname "$0")/../.." && pwd)
BACKEND_DIR=${BACKEND_DIR:?imposta BACKEND_DIR: sorgenti del backend Zycon}
FROM=${ZYCON_E2E_FROM:-zycon-mobile-e2e-web-1}
PORT=${ZYCON_E2E_PORT:-18001}
PROJECT=${ZYCON_IT_PROJECT:-1}
CPUS=${ZYCON_E2E_CPUS:-0-6}
NAME=zycon-vpn-e2e-tunnel-web
VPND=$REPO/target/debug/zycon-vpnd
WORK=$(mktemp -d "${TMPDIR:-/tmp}/zycon-e2e-tunnel.XXXXXX")
NSPID=""

manage() { docker exec "$NAME" python manage.py "$@" 2>/dev/null; }

cleanup() {
  touch "$WORK/stop"
  [ -n "$NSPID" ] && wait "$NSPID" 2>/dev/null || true
  # Connessioni di prova e, se il test si è fermato prima della revoca, la sua chiave.
  manage shell -c "from frontend.models.vpn import Connection as C, UserKey as K; print('tolte:', \
C.objects.filter(project_id=$PROJECT, identifier__startswith='e2e-tunnel-').delete(), \
K.objects.filter(user__username='${ZYCON_IT_USER:?imposta ZYCON_IT_USER}', description='E2E tunnel reale').delete())" || true
  docker rm -f "$NAME" >/dev/null 2>&1 || true
  if [ -n "${ZYCON_E2E_KEEP:-}" ]; then echo "log in $WORK"; else rm -rf "$WORK"; fi
}
trap cleanup EXIT INT TERM

mkdir -p "$WORK/dump" "$WORK/state"
docker inspect "$FROM" --format '{{range .Config.Env}}{{println .}}{{end}}' \
  | grep -E '^(DJANGO_|DATABASE_|DEPLOYMENT_ENV|BYPASS_2FA|EXEMPT_USERS)' >"$WORK/web.env"
NET=$(docker inspect "$FROM" --format '{{range $k, $v := .NetworkSettings.Networks}}{{$k}}{{end}}')
docker run -d --name "$NAME" --network "$NET" --cpuset-cpus "$CPUS" --env-file "$WORK/web.env" \
  -e VPN_LOCALE_ENDPOINT=10.250.0.2:51820 -e VPN_LOCALE_DIR=/wg-locale \
  -v "$BACKEND_DIR/JekyllVPN_UI:/code" -v "$WORK/dump:/wg-locale" -p "127.0.0.1:$PORT:80" \
  -w /code --entrypoint python "$(docker inspect "$FROM" --format '{{.Image}}')" \
  manage.py runserver 0.0.0.0:80 --noreload >/dev/null
rm -f "$WORK/web.env"
i=0
until curl -fsS "http://127.0.0.1:$PORT/api/vpn/auth/providers/" >/dev/null 2>&1; do
  i=$((i + 1)); [ $i -lt 120 ] || { docker logs --tail 40 "$NAME"; exit 1; }; sleep 1
done
UUID=$(manage shell -c "from frontend.models import Project; print(Project.objects.get(id=$PROJECT).uuid)" | tail -1)
echo "backend su :$PORT, progetto $PROJECT ($UUID)"

unshare --user --map-root-user --net -- sh "$REPO/scripts/e2e-tunnel/ns.sh" "$WORK" "$UUID" "$VPND" &
NSPID=$!
i=0
until [ -S "$WORK/vpnd.sock" ]; do
  i=$((i + 1)); [ $i -lt 100 ] || { cat "$WORK/vpnd.log"; exit 1; }; sleep 0.1
done

# DNS: systemd-resolved è dell'host e non conosce le interfacce di un altro
# namespace («Link N not known», o una richiesta polkit che scade dopo 25 s):
# la connessione di prova si usa senza DNS (in `tunnel.up` è facoltativo).
NODNS="from frontend.models import Connection as C; C.objects.filter(project_id=$PROJECT, \
identifier__startswith='e2e-tunnel-').update(vpn_client_dns='')"
SYNC="docker exec $NAME python manage.py shell -c \"$NODNS\" 2>/dev/null && \
docker exec $NAME python manage.py vpn_locale_server_conf \$ZYCON_IT_PROJECT_ID 2>/dev/null \
>$WORK/server.conf.tmp && mv $WORK/server.conf.tmp $WORK/server.conf && i=0 && \
until cmp -s $WORK/server.conf $WORK/applied.conf; do i=\$((i+1)); [ \$i -lt 50 ] || exit 1; sleep 0.2; done"
esito=0
ZYCON_IT_SERVER="http://localhost:$PORT" ZYCON_IT_USER=${ZYCON_IT_USER:?imposta ZYCON_IT_USER} \
ZYCON_IT_PASSWORD=${ZYCON_IT_PASSWORD:?imposta ZYCON_IT_PASSWORD} ZYCON_IT_PROJECT=$PROJECT \
ZYCON_IT_VPND="$WORK/vpnd.sock" ZYCON_IT_SERVER_SYNC="$SYNC" \
CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 \
  taskset -c "$CPUS" nice cargo test -j 6 --manifest-path "$REPO/Cargo.toml" -p zycon-vpn \
  it_tunnel -- --ignored --nocapture || esito=$?

echo "--- server WireGuard ---"; cat "$WORK/server.log" 2>/dev/null || true
echo "--- ping nel tunnel ---"; head -3 "$WORK/ping.log" 2>/dev/null || echo "nessun ping riuscito"
echo "--- zycon-vpnd (ultime righe) ---"; tail -15 "$WORK/vpnd.log"
exit $esito

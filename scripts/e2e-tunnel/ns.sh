#!/bin/sh
# Dentro `unshare --user --map-root-user --net` (lo lancia run.sh): qui gira il
# vero zycon-vpnd; in un secondo namespace, collegato da una coppia veth, un
# WireGuard del kernel fa da server del progetto. Il server applica il
# server.conf del backend quando cambia (come il manager con `wg syncconf`) e
# pubblica `wg show wg0 dump` nella cartella che il backend legge.
#
# uso: ns.sh CARTELLA UUID_PROGETTO VPND
set -eu
W=$1 UUID=$2 VPND=$3

ip link set lo up
unshare --net -- sleep 3600 &
SPID=$!
while [ "$(readlink /proc/$SPID/ns/net)" = "$(readlink /proc/self/ns/net)" ]; do sleep 0.1; done
S="nsenter --target $SPID --net --"

ip link add vc type veth peer name vs netns "$SPID"
ip addr add 10.250.0.1/24 dev vc
ip link set vc up
$S ip link set lo up
$S ip addr add 10.250.0.2/24 dev vs
$S ip link set vs up
$S ip link add wg0 type wireguard
$S ip link set wg0 up

RUST_LOG=debug "$VPND" run --endpoint "$W/vpnd.sock" --group root --state-dir "$W/state" \
  >"$W/vpnd.log" 2>&1 &
DPID=$!
trap 'kill $DPID $SPID 2>/dev/null || true; wait $DPID 2>/dev/null || true' EXIT

applica() {
  cp "$W/server.conf" "$W/wg0.conf"
  wg-quick strip "$W/wg0.conf" >"$W/wg0.stripped"
  $S wg syncconf wg0 "$W/wg0.stripped"
  $S ip addr replace "$(sed -n 's/^Address = //p' "$W/wg0.conf")" dev wg0
  for rete in $($S wg show wg0 allowed-ips | cut -f2- | tr ' ' '\n'); do
    [ "$rete" = "(none)" ] || $S ip route replace "$rete" dev wg0
  done
  cp "$W/server.conf" "$W/applied.conf"
  echo "$(date -u +%T) server.conf applicato: $($S wg show wg0 peers | wc -l) peer" >>"$W/server.log"
}

while [ ! -e "$W/stop" ]; do
  if [ -f "$W/server.conf" ] && ! cmp -s "$W/server.conf" "$W/applied.conf" 2>/dev/null; then
    applica
  fi
  $S wg show wg0 dump >"$W/dump/$UUID.tmp" && mv "$W/dump/$UUID.tmp" "$W/dump/$UUID.dump"
  # Traffico vero nel tunnel, quando il servizio l'ha alzato: ping all'indirizzo del server.
  for ifc in $(ip -o link show | sed -n 's/^[0-9]*: \(zycon[0-9]*\):.*/\1/p'); do
    srv=$(sed -n 's/^Address = \([0-9.]*\).*/\1/p' "$W/applied.conf" 2>/dev/null || true)
    if [ -n "$srv" ] && ping -c1 -W1 "$srv" >/dev/null 2>&1; then
      echo "$(date -u +%T) ping $srv via $ifc: ok" >>"$W/ping.log"
    fi
  done
  sleep 1
done

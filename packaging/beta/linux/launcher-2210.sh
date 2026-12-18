#!/usr/bin/env bash
set -euo pipefail
umask 077
pkg=$(cd -- "$(dirname -- "$0")" && pwd -P)
d="$pkg/.pcds-runtime-2210"
IFS= read -r state < "$d/state-path"
case "${1:-}" in
  where) printf '%s\n' "$state"; exit ;;
  run) ;;
  *) echo '2.210-Update: run startet die vorhandene Welt. Keine Ersteinrichtung nötig.'; exit 2 ;;
esac
[[ $EUID != 0 && -s "$state/world.json" && ! -L "$state/world.json" ]] || exit 1
[[ $(cat "$d/tables/buildid") == 4ebc5a11f68e91db && $(cat "$d/tables/tables-format") == 7 ]] || exit 1
[[ ! -L "$state/.run.lock" ]] || exit 1
exec 9>>"$state/.run.lock"
flock -n 9 || { echo 'PCDS: Diese Welt läuft bereits.' >&2; exit 75; }
[[ -s "$HOME/.steam/sdk64/steamclient.so" || -s "$pkg/steamclient.so" ]] || { echo "PCDS: steamclient.so fehlt." >&2; exit 1; }
cd -- "$pkg"
printf 'PCDS 2.210: Starte %s\n' "$state/world.json"
exec env -u PCDS_STEAM_TOKEN -u PCDS_RELEASES -u PCDS_GAME_DIR LD_LIBRARY_PATH="$pkg" \
  PCDS_HOME="$state" PCDS_STEAM=on PCDS_LISTEN=off PCDS_ADMIN=off PCDS_DEV=water-follow \
  "$d/pcds" serve "$d/tables" "$state/world.json"

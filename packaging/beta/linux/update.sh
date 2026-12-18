#!/usr/bin/env bash
# Update of the existing unprivileged 2.208 setup-wizard installation to 2.210.
set -euo pipefail
umask 077
die() { echo "PCDS 2.210: $*" >&2; exit 1; }
[[ $EUID != 0 ]] || die 'Als Servernutzer starten (bei Christoph: steam), nicht als root.'
[[ $# -ge 1 && $# -le 3 ]] || die 'Aufruf: bash update.sh stage|activate|rollback [Paketordner] [Spielordner bei stage]'
mode=$1
self=$(cd -- "$(dirname -- "$0")" && pwd -P)
pkg=$(cd -- "${2:-$HOME/pcds}" && pwd -P)
dest="$pkg/.pcds-runtime-2210"
launcher="$pkg/pcds-setup.sh"
backup="$pkg/pcds-setup.pre-2210.sh"
hash='@PCDS_BINARY_SHA@'
check_binary() { printf '%s  %s\n' "$hash" "$1" | sha256sum --status -c || die 'Falsche Prüfsumme der neuen Serverdatei.'; }
state_ok() {
  [[ ! -L "$1" && -O "$1" && -f "$1/.ready" && -s "$1/world.json" && ! -L "$1/world.json" ]] || return 1
  [[ $(cat "$1/data/2.208/buildid") == b716e2b8b4916a63 ]]
}
base_ok() {
  [[ -O "$pkg" && -f "$launcher" && -O "$launcher" && ! -L "$launcher" ]] || die 'Paketordner gehört nicht diesem Serverkonto oder der Assistent fehlt.'
}
safe_lock() {
  local l
  for l in "$state/.run.lock" "$state/world.json.lock"; do [[ ! -L "$l" ]] || die 'Lockdatei ist ein Link.'; done
  exec 9>>"$state/.run.lock"
  flock -n 9 || die 'Der Server läuft noch. Erst den bisherigen Dienst oder Terminalserver stoppen.'
  exec 8>>"$state/world.json.lock"
  flock -n 8 || die 'Der Spielstand wird noch von einem anderen Prozess verwendet.'
}
switch_launcher() {
  local swap
  swap=$(mktemp "$pkg/.launcher.XXXXXXXX")
  install -m 755 -- "$1" "$swap"
  mv -Tf -- "$swap" "$launcher"
}
base_ok
case "$mode" in
stage)
  [[ ! -e "$dest" && ! -L "$dest" ]] || die "Update ist bereits vorbereitet: $dest"
  state=''
  if [[ -n ${PCDS_STATE_DIR:-} ]]; then
    state=$PCDS_STATE_DIR
    state_ok "$state" || die 'PCDS_STATE_DIR ist kein passender 2.208-Spielstand.'
  else
    for d in "$HOME/.local/share/pcds-test-2208-b8ea0605" "$HOME/.local/share/pcds-preview-2208"; do
      if state_ok "$d"; then
        [[ -z "$state" ]] || die 'Zwei Installationen gefunden. PCDS_STATE_DIR eindeutig setzen.'
        state=$d
      fi
    done
    [[ -n "$state" ]] || die 'Keinen passenden Assistenten-Spielstand gefunden. PCDS_STATE_DIR setzen.'
  fi
  game=$(cd -- "${3:-$HOME/pcds-game}" && pwd -P)
  game_dll="$game/Planet Crafter_Data/Managed/Assembly-CSharp.dll"
  [[ -f "$game_dll" ]] || die "Spieldateien fehlen: $game"
  printf '%s  %s\n' '263af1548abacc60ae7888e5b319a73bef5d5e85c958c476346032bec8feb44d' "$game_dll" | sha256sum --status -c ||
    die 'Diese Spieldateien sind nicht der geprüfte 2.210-Build (27444506). Erst die Spielkopie aktualisieren.'
  [[ -s "$pkg/libsteam_api.so" ]] || die "libsteam_api.so fehlt im bestehenden Paketordner."
  check_binary "$self/pcds"
  tmp=$(mktemp -d "$pkg/.pcds-2210-stage.XXXXXXXX")
  trap 'rm -rf -- "$tmp"' EXIT
  install -m 755 "$self/pcds" "$tmp/pcds"
  install -m 755 "$self/launcher-2210.sh" "$tmp/launcher-2210.sh"
  printf '%s\n' "$state" > "$tmp/state-path"
  LD_LIBRARY_PATH="$pkg" "$tmp/pcds" read-game "$game" "$tmp/tables"
  [[ $(cat "$tmp/tables/buildid") == 4ebc5a11f68e91db ]] || die 'Andere Daten als 2.210 extrahiert.'
  python3 - "$tmp/tables" <<'PY'
import json,sys
from pathlib import Path
p=Path(sys.argv[1])
assert json.loads((p/'netdata.json').read_text())['gameVersion']=='2.210'
assert (p/'tables-format').read_text().strip()=='6'
for planet, n in [('Prime',1),('Skeo',1),('Toxicity',2),('Humble',1)]:
    rows=json.loads((p/'scenes'/f'{planet}.json').read_text())['waterVolumes']
    assert sum(r.get('ignoreForEnergyDetection') is True for r in rows)==n, planet
PY
  mv -Tn -- "$tmp" "$dest"
  [[ ! -e "$tmp" ]] || die 'Gleichzeitige Vorbereitung erkannt; bestehendes Update unangetastet.'
  echo '2.210 vorbereitet. Dienst, Spielstand und Startskript unverändert.'
  ;;
activate|rollback)
  [[ $# -le 2 ]] || die 'Bei activate/rollback keinen Spielordner angeben.'
  [[ -d "$dest" && ! -L "$dest" && -O "$dest" && -f "$dest/state-path" ]] || die 'Erst stage ausführen.'
  IFS= read -r state < "$dest/state-path"
  state_ok "$state" || die 'Erwarteter Spielstand oder 2.208-Rollbackdaten fehlen.'
  safe_lock
  if [[ "$mode" == activate ]]; then
    check_binary "$dest/pcds"
    [[ $(cat "$dest/tables/buildid") == 4ebc5a11f68e91db ]] || die 'Neue Tabellen fehlen.'
    if cmp -s "$launcher" "$dest/launcher-2210.sh"; then echo '2.210 ist schon aktiviert.'; exit 0; fi
    if [[ -e "$backup" || -L "$backup" ]]; then
      [[ -f "$backup" && ! -L "$backup" && -O "$backup" ]] && cmp -s "$launcher" "$backup" || die 'Startskript nach dem Backup verändert. Nichts überschrieben.'
    else
      cp -p -- "$launcher" "$backup"
    fi
    savecopy=$(mktemp "$state/world.pre-2210.XXXXXXXX.json")
    cp -- "$state/world.json" "$savecopy"
    cmp --silent "$state/world.json" "$savecopy"
    switch_launcher "$dest/launcher-2210.sh"
    printf '2.210 aktiviert. Weltsicherung: %s\nDienst jetzt wie bisher starten.\n' "$savecopy"
  else
    [[ -f "$backup" && ! -L "$backup" && -O "$backup" ]] || die 'Original-Startskript fehlt.'
    cmp -s "$launcher" "$dest/launcher-2210.sh" || die 'Unerwartetes aktives Startskript; kein Rollback ausgeführt.'
    switch_launcher "$backup"
    echo 'Originaler 2.208-Startweg wieder aktiv. Vor dem Start 2.208-Spielstand aus der Sicherung wiederherstellen, falls 2.210 schon gespeichert hat. Der aktuelle Spielstand wurde nicht überschrieben.'
  fi
  ;;
*) die 'Aufruf: bash update.sh stage|activate|rollback [Paketordner] [Spielordner bei stage]';;
esac

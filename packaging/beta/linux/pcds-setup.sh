#!/usr/bin/env bash
# First setup for the pinned Linux 2.210 preview package. Service setup is an explicit opt-in.
set -euo pipefail
umask 077
export LC_ALL=C
die() { printf 'PCDS: %s\n' "$*" >&2; exit 1; }
usage() {
  printf '%s\n' \
    'bash pcds-setup.sh       Ersteinrichtung mit Startauswahl' \
    'bash pcds-setup.sh run   Dieselbe Testwelt starten oder nach Stopp erneut laden' \
    'bash pcds-setup.sh service   Admin-Befehl für den Systemdienst anzeigen' \
    'bash pcds-setup.sh user-service   Optional: nur bei verfügbarem systemd-Benutzerbus' \
    'bash pcds-setup.sh dlc     DLC-Auswahl der gestoppten Welt ändern' \
    'bash pcds-setup.sh where   Datenverzeichnis anzeigen'
}
[[ $# -le 1 ]] || { usage; exit 2; }
mode=${1:-setup}
case "$mode" in
    --help|-h) usage; exit 0 ;;
    setup|run|service|user-service|dlc|where) ;;
    *) usage; exit 2 ;;
esac
pkg=$(cd -- "$(dirname -- "$0")" && pwd -P)
cd -- "$pkg"
state="$HOME/.local/share/pcds-preview-2210"
if [[ "$mode" == where ]]; then printf '%s\n' "$state"; exit 0; fi
[[ "$(id -u)" != 0 ]] || die 'Bitte unter deinem normalen Serverkonto starten, nicht als root.'
[[ -f ./pcds && -f ./prepare-steam-api.sh ]] || die 'Assistent und pcds müssen im selben Paketordner liegen.'
printf '%s\n' '@PCDS_BINARY_SHA@  pcds' |
    sha256sum --status -c || die 'pcds ist nicht die erwartete Serverdatei (@PCDS_BUILD_LABEL@). Bitte das komplette Paket in einen neuen Ordner entpacken.'
printf '%s\n' '@STEAM_HELPER_SHA@  prepare-steam-api.sh' |
    sha256sum --status -c || die 'prepare-steam-api.sh passt nicht zu diesem Serverpaket.'
[[ -x ./pcds ]] || chmod u+x ./pcds
steam_runtime() {
    [[ -s "$HOME/.steam/sdk64/steamclient.so" || -s "$pkg/steamclient.so" ]] ||
      die "Steam-Laufzeit fehlt: steamclient.so neben pcds oder unter \$HOME/.steam/sdk64/. Das ist eine andere Datei als libsteam_api.so."
}
run_world() {
    [[ -d "$state" && ! -L "$state" && -f "$state/.ready" && -s "$state/world.json" && -f "$state/data/2.210/netdata.json" ]] ||
      die 'Keine eingerichtete Testwelt. Zuerst bash pcds-setup.sh aufrufen.'
    [[ -f "$state/.water-surfaces-v4" && -f "$state/data/2.210/tables-format" && $(<"$state/data/2.210/tables-format") == 8 ]] ||
      die 'Diese Testwelt hat noch keine geprüften Wassertabellen. Spielstand sichern und mit dem passenden Vorschaupaket in einer getrennten Installation importieren.'
    steam_runtime
    command -v flock >/dev/null || die 'flock fehlt (Paket util-linux).'
    [[ ! -L "$state/.run.lock" ]] || die "Lockdatei ist ein Link."
    exec 9>>"$state/.run.lock"
    if ! flock -n 9; then
        printf '%s\n' 'PCDS: Diese Welt läuft schon. Beende zuerst den Terminalserver mit Strg+C oder stoppe den laufenden Dienst. Die Lockdatei nicht löschen.' >&2
        exit 75
    fi
    printf 'Starte dieselbe Welt: %s\n' "$state/world.json"
    printf 'Der Joincode erscheint im Log. Im Terminal speichert und beendet Strg+C den Server.\n'
    exec \
      env -u PCDS_STEAM_TOKEN LD_LIBRARY_PATH="$pkg" PCDS_DEV=water-follow PCDS_HOME="$state" PCDS_STEAM=on PCDS_LISTEN=off PCDS_ADMIN=off \
      "$pkg/pcds" serve "$state/data/2.210" "$state/world.json"
}
install_service() {
    [[ -d "$state" && ! -L "$state" && -f "$state/.ready" && -s "$state/world.json" ]] ||
      die 'Zuerst die Welt mit bash pcds-setup.sh einrichten.'
    command -v systemctl >/dev/null || die 'systemd fehlt. Nutze bash pcds-setup.sh run.'
    local runtime="/run/user/$(id -u)"
    if [[ -d "$runtime" && -O "$runtime" && -S "$runtime/bus" && -O "$runtime/bus" ]]; then
        export XDG_RUNTIME_DIR="$runtime" DBUS_SESSION_BUS_ADDRESS="unix:path=$runtime/bus"
    fi
    systemctl --user show-environment >/dev/null 2>&1 || die 'Kein systemd-Benutzerbus. Direkt als Servernutzer per SSH anmelden und service erneut aufrufen, oder mit run im Terminal starten. Keine erneute Einrichtung nötig.'
    [[ ! "$pkg" =~ [[:cntrl:]%] && "$pkg" != *'"'* && "$pkg" != *'\'* && "$pkg" != *'$'* ]] ||
      die 'Dieser Paketpfad ist für die Diensteinrichtung nicht eindeutig. Der Terminalstart funktioniert weiterhin.'
    local name=pcds-enhanced-test-2210.service dir="$HOME/.config/systemd/user" unit tmp
    unit="$dir/$name"
    [[ ! -e "$unit" && ! -L "$unit" ]] || die "Dienst existiert schon. Start: systemctl --user start $name"
    [[ "$(systemctl --user show -p LoadState --value "$name")" == not-found ]] ||
      die "Der Dienstname $name ist bereits belegt."
    command -v flock >/dev/null || die 'flock fehlt.'
    flock -n "$state/.run.lock" true || die 'Diese Welt läuft bereits. Erst mit Strg+C beenden.'
    mkdir -p -- "$dir"
    tmp=$(mktemp -- "$dir/.pcds-unit.XXXXXXXX")
    cat >"$tmp" <<UNIT
[Unit]
Description=PCDS Enhanced - The Planet Crafter 2.210

[Service]
Type=simple
ExecStart=/usr/bin/bash "$pkg/pcds-setup.sh" run
KillMode=mixed
TimeoutStopSec=90
Restart=on-failure
RestartPreventExitStatus=75
RestartSec=5

[Install]
WantedBy=default.target
UNIT
    if ! ln -- "$tmp" "$unit"; then rm -- "$tmp"; die 'Dienstdatei existiert bereits oder konnte nicht angelegt werden.'; fi
    rm -- "$tmp"
    systemctl --user daemon-reload
    systemctl --user enable --now "$name"
    printf 'Serverlog und Joincode: journalctl --user -u %s -f\n' "$name"
    printf 'Ohne Anmeldung nach Reboot: optional Linger für dein Serverkonto aktivieren.\n'
}
if [[ "$mode" == run ]]; then run_world; fi
show_admin_service() {
    [[ -d "$state" && ! -L "$state" && -f "$state/.ready" && -s "$state/world.json" ]] ||
      die 'Zuerst die Welt mit bash pcds-setup.sh einrichten.'
    printf '\nEin separates Admin-Konto führt pcds-install-service.sh aus seinem eigenen Ordner aus:\n'
    printf '  sudo bash ./pcds-install-service.sh %q %q\n' "$(id -un)" "$pkg"
    printf 'Der Spielserver läuft als %s. Kein sudo für dieses Konto, kein Benutzerbus nötig.\n' "$(id -un)"
    printf 'Der Installer aktiviert den Autostart. Ohne --start beendet oder startet er jetzt keinen Server.\n'
}
if [[ "$mode" == service ]]; then show_admin_service; exit; fi
if [[ "$mode" == user-service ]]; then install_service; exit; fi
choose_dlcs() {
    local default="$1" choice
    printf '\nWelche deiner DLCs soll der Server nutzen?\n'
    printf '  1) Humble   2) Toxicity   3) Magnetaris   A) Alle drei   0) Keine\n'
    while true; do
        read -r -p "Nummern kombinieren (z. B. 1 3) oder Auswahl [$default]: " choice || return 1
        [[ -n "$choice" ]] || choice=$default
        case "$choice" in
            0) dlcs=(); return 0 ;;
            a|A) dlcs=(Humble Toxicity Magnetaris); return 0 ;;
            unverändert) return 1 ;;
        esac
        if [[ "$choice" =~ ^[123]([[:space:],]*[123])*$ ]]; then
            dlcs=()
            if [[ "$choice" == *1* ]]; then dlcs+=(Humble); fi
            if [[ "$choice" == *2* ]]; then dlcs+=(Toxicity); fi
            if [[ "$choice" == *3* ]]; then dlcs+=(Magnetaris); fi
            return 0
        fi
        printf 'Bitte 1, 2, 3, A oder 0 wählen.\n'
    done
}
edit_dlcs() {
    [[ -d "$state" && ! -L "$state" && -f "$state/.ready" && -s "$state/world.json" ]] || die 'Keine eingerichtete Welt.'
    [[ ! -L "$state/.run.lock" ]] || die "Lockdatei ist ein Link."
    exec 9>>"$state/.run.lock"
    flock -n 9 || die 'Welt läuft noch. Erst den Dienst oder Terminalserver stoppen.'
    local dlcs=() game= verify
    choose_dlcs unverändert || return 0
    if [[ -r "$state/game-dir" ]]; then IFS= read -r game < "$state/game-dir" || true; fi
    game=${game:-"$HOME/pcds-game"}
    [[ -r "$game/Planet Crafter_Data/Managed/Assembly-CSharp.dll" ]] || die 'Gespeicherte Spielinstallation fehlt; Regeln wurden nicht geändert.'
    command -v python3 >/dev/null || die 'Python 3 wird nur zum Ändern bestehender Regeln benötigt.'
    [[ ! -L "$state/rules.json" ]] || die 'rules.json ist ein Link; keine Änderung.'
    verify=$(mktemp -d -- "$state/.dlc-check.XXXXXXXX")
    trap 'printf "DLC-Regeln nicht geändert. Prüfverzeichnis: %s\n" "$verify" >&2' EXIT
    ln -s -- "$state/data" "$verify/data"
    python3 - "$state/rules.json" "$verify/rules.json" "${dlcs[@]}" <<'PYDLC'
import json, sys
from pathlib import Path
old, new = map(Path, sys.argv[1:3])
data = json.loads(old.read_text()) if old.exists() else {}
data.setdefault("world", {})["dlcPlanets"] = sys.argv[3:]
new.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n")
PYDLC
    env -u PCDS_WORLD PCDS_HOME="$verify" PCDS_GAME_DIR="$game" "$pkg/pcds" backup restore "$state/world.json" --as wizard-check --yes
    mv -T -- "$verify/rules.json" "$state/rules.json"
    trap - EXIT
    rm -f -- "$verify/data" "$verify/game-dir" "$verify/worlds/wizard-check.json"
    rmdir -- "$verify/worlds" "$verify" 2>/dev/null || true
    printf 'DLC-Auswahl gespeichert; der Spielstand wurde nicht geändert. Jetzt wie gewohnt starten.\n'
}
if [[ "$mode" == dlc ]]; then edit_dlcs; exit; fi

if [[ -f "$state/.ready" && ! -L "$state" ]]; then
    [[ -f "$state/.water-surfaces-v4" && -f "$state/data/2.210/tables-format" && $(<"$state/data/2.210/tables-format") == 8 ]] ||
      die 'Vorhandene Testwelt hat ältere Tabellen. Nicht überschrieben. Für diese Vorschau eine Sicherungskopie in einem getrennten Serverkonto importieren.'
    printf 'Testwelt existiert bereits: %s\nZum Starten: bash pcds-setup.sh run\nFür einen Systemdienst: bash pcds-setup.sh service\n' "$state"
    exit 0
fi
[[ ! -e "$state" && ! -L "$state" ]] || die "Datenpfad existiert bereits: $state. Nichts wurde überschrieben. Wenn der Server schon eingerichtet ist: bash pcds-setup.sh run."
[[ -t 0 ]] || die 'Für die Ersteinrichtung bitte in einem interaktiven Terminal starten.'
printf 'PCDS Enhanced für The Planet Crafter 2.210 (Steam-Build 27444506)\n\n'
printf '1) Vorhandenen Spielordner verwenden\n2) Per SteamCMD mit meinem Steam-Account herunterladen\n'
read -r -p 'Auswahl [1]: ' option
case "${option:-1}" in
  1)
    read -er -p "Ordner mit Planet Crafter_Data [$HOME/pcds-game]: " game
    game=${game:-"$HOME/pcds-game"}
    if [[ "$game" == '~/'* ]]; then game="$HOME/${game:2}"; fi
    ;;
  2)
    steamcmd=$(command -v steamcmd || true)
    if [[ -z "$steamcmd" && -x /usr/games/steamcmd ]]; then steamcmd=/usr/games/steamcmd; fi
    [[ -n "$steamcmd" ]] || die 'SteamCMD fehlt. Installiere es über deine Distribution oder wähle Option 1.'
    game="$HOME/pcds-game"
    if [[ -e "$game" || -L "$game" ]]; then
        die "Downloadziel existiert schon ($game). Verwende Option 1; dieses Skript aktualisiert keine vorhandene Kopie."
    fi
    read -r -p 'Steam-Loginname (Passwort erst bei SteamCMD eingeben): ' login
    [[ "$login" =~ ^[A-Za-z0-9_][A-Za-z0-9_.@-]{0,62}$ && "${login,,}" != anonymous ]] ||
        die 'Bitte deinen Steam-Login verwenden, nicht anonymous.'
    printf 'SteamCMD lädt die aktuell angebotene Windows-Spielversion. Danach prüfe ich die Build-ID.\n'
    "$steamcmd" '+@sSteamCmdForcePlatformType' windows +force_install_dir "$game" +login "$login" +app_update 1284190 validate +quit ||
        die 'SteamCMD konnte das Spiel nicht installieren. Prüfe den Login und die Meldung direkt darüber.'
    unset login
    ;;
  *) die 'Bitte 1 oder 2 auswählen.' ;;
esac
[[ -d "$game" ]] || die "Spielordner nicht gefunden: $game"
game=$(cd -- "$game" && pwd -P)
[[ -r "$game/Planet Crafter_Data/Managed/Assembly-CSharp.dll" ]] ||
    die "Der Ordner muss Planet Crafter_Data enthalten: $game"
manifest=
for candidate in "$game/steamapps/appmanifest_1284190.acf" "$game/../../appmanifest_1284190.acf"; do
    if [[ -r "$candidate" ]]; then manifest=$candidate; break; fi
done
if [[ -n "$manifest" ]]; then
    build=$(awk -F '"' '$2=="buildid" {print $4; exit}' "$manifest")
    [[ "$build" == 27444506 ]] || die "Spiel-Build im Steam-Manifest: ${build:-unbekannt}. Erwartet: 27444506. Keine Testwelt angelegt."
    printf 'Steam-Build 27444506 bestätigt.\n'
else
    [[ "${option:-1}" != 2 ]] || die 'SteamCMD-Manifest nicht gefunden; Build-ID konnte nicht verifiziert werden.'
    printf 'Kein Steam-Manifest. Die Spielversion wird beim Auslesen geprüft; die genaue Steam-Build-ID bleibt unbestätigt.\n'
    read -r -p 'Nur mit einer passenden Kopie fortfahren [j/N]? ' approve
    [[ "$approve" == j || "$approve" == J ]] || exit 0
fi
pick_save() {
    local dir f prior duplicate reply path
    local -a candidates=()
    for dir in "$pkg" "$HOME/pcds" "$HOME/Downloads"; do
        [[ -d "$dir" ]] || continue
        dir=$(cd -- "$dir" && pwd -P)
        for f in "$dir"/*.json "$dir"/*.JSON; do
            [[ -f "$f" && ! -L "$f" && -s "$f" ]] || continue
            case "$f" in */BUILD-INFO.json|*/rules.json|*/access.json) continue;; esac
            duplicate=false
            for prior in "${candidates[@]}"; do
                if [[ "$prior" == "$f" ]]; then duplicate=true; break; fi
            done
            if ! "$duplicate"; then candidates+=("$f"); fi
            if [[ "${#candidates[@]}" -ge 12 ]]; then break 2; fi
        done
    done
    if [[ "${#candidates[@]}" -gt 0 ]]; then
        printf '\nGefundene JSON-Dateien:\n'
        local i
        for ((i=0;i<${#candidates[@]};i++)); do
            printf '  %2d) %s\n' "$((i+1))" "${candidates[i]}"
        done
    fi
    while true; do
        read -er -p 'Nummer oder Pfad zur JSON-Datei [Tab ergänzt, Enter bricht ab]: ' reply || return 1
        [[ -n "$reply" ]] || return 1
        if [[ "$reply" =~ ^[0-9]{1,2}$ ]]; then
            local idx=$((10#$reply))
            if ((idx>=1 && idx<=${#candidates[@]})); then
                save="${candidates[idx-1]}"
                return 0
            fi
            printf 'Diese Nummer ist nicht in der Liste.\n'
            continue
        fi
        path=$reply
        if [[ "$path" == '~/'* ]]; then path="$HOME/${path:2}"; fi
        [[ "$path" == /* ]] || path="$pkg/$path"
        if [[ ! -f "$path" && "$path" == *'\ '* ]]; then path="${path//\\ / }"; fi
        if [[ -f "$path" && -s "$path" && "${path,,}" == *.json ]]; then save=$path; return 0; fi
        printf 'Keine nichtleere JSON-Datei gefunden. Versuch es noch einmal.\n'
    done
}

printf '\n1) Neue Testwelt erstellen\n2) Vorhandenen Spielstand als Kopie übernehmen\n'
read -r -p 'Welt [1]: ' world_choice
[[ -n "$world_choice" ]] || world_choice=1
save=
case "$world_choice" in
  1) ;;
  2)
    pick_save || exit 0
    [[ ! -e "$save.snapshot" && ! -L "$save.snapshot" ]] ||
      die 'Neben dem Spielstand liegt eine Snapshot-Datei. Bitte zuerst einen regulären JSON-Export erzeugen.'
    ;;
  *) die 'Bitte 1 oder 2 auswählen.' ;;
esac
command -v python3 >/dev/null || die 'Python 3 fehlt für die Prüfung der Spieldaten.'
steam_runtime
bash ./prepare-steam-api.sh
mkdir -p -- "$(dirname -- "$state")"
staging=$(mktemp -d -- "$state.prep.XXXXXXXX")
trap 'printf "Einrichtung nicht abgeschlossen. Arbeitsordner: %s\n" "$staging" >&2' EXIT
mkdir -p -- "$staging/data"
printf 'Lese Spieldaten aus %s …\n' "$game"
"$pkg/pcds" read-game "$game" "$staging/data/2.210" 2>&1 | tee "$staging/read-game.log"
grep -Eq ': game tables for 2\.210[[:space:]]*$' "$staging/read-game.log" ||
    die 'Der Server hat keine Spieldaten für 2.210 bestätigt. Keine Testwelt angelegt.'
[[ "$(cat -- "$staging/data/2.210/buildid")" == 4ebc5a11f68e91db ]] ||
    die 'Die Spielinstallation stimmt nicht mit dem geprüften 2.210-Build überein.'
for spec in Planet-Prime:156 Planet-Humble:76 Planet-Toxicity:142 Planet-Selenea:11 Planet-Aqualis:52 Planet-Skeo:98 Planet-Magnetaris:145; do
    planet=${spec%:*}; count=${spec##*:}
    grep -Fxq "read-game: $planet: $count Water layer colliders" "$staging/read-game.log" ||
        die "Wasserflächen für $planet konnten nicht bestätigt werden. Keine Testwelt angelegt."
done
python3 "$pkg/check-tables.py" "$staging/data/2.210" || die 'Wassertabellen nicht bestätigt. Keine Testwelt angelegt.'
touch -- "$staging/.water-surfaces-v4"
if [[ -n "$save" ]]; then
    printf '\nBei einer Welt auf einem DLC-Planeten muss dieser ausgewählt sein.\n'
    dlcs=()
    choose_dlcs 0 || exit 0
    if (( ${#dlcs[@]} )); then
        printf '{"world":{"dlcPlanets":[' > "$staging/rules.json"
        sep=
        for planet in "${dlcs[@]}"; do
            printf '%s"%s"' "$sep" "$planet" >> "$staging/rules.json"
            sep=,
        done
        printf ']}}\n' >> "$staging/rules.json"
    fi
    PCDS_HOME="$staging" PCDS_GAME_DIR="$game" "$pkg/pcds" backup restore "$save" --as wizard-import --yes
    mv -T -- "$staging/worlds/wizard-import.json" "$staging/world.json"
else
    PCDS_HOME="$staging" "$pkg/pcds" new-save "$staging/world.json" "$staging/data/2.210"
fi
[[ -s "$staging/world.json" && -f "$staging/data/2.210/netdata.json" ]] || die 'Keine vollständige Testwelt erzeugt.'
printf '%s\n' "$game" > "$staging/game-dir"
touch -- "$staging/.ready"
mv -T -n -- "$staging" "$state"
[[ ! -d "$staging" ]] || die 'Eine andere Einrichtung hat den Zielordner zuerst angelegt.'
trap - EXIT
printf '\nTestwelt eingerichtet: %s\n\n' "$state/world.json"
printf 'Zum Starten und nach jedem Stopp: bash pcds-setup.sh run\n'
printf 'Im normalen Steam-Spiel den Joincode aus diesem Terminal eingeben, nicht aus einem anderen Server.\n'

printf '\n1) Im Terminal starten\n2) Als Systemdienst vorbereiten (Admin installiert)\n3) Später starten\n'
read -r -p 'Start [1]: ' start_choice || exit 0
[[ -n "$start_choice" ]] || start_choice=1
case "$start_choice" in
  1) run_world ;;
  2) show_admin_service ;;
  3) ;;
  *) printf 'Später starten: bash pcds-setup.sh run\n' ;;
esac

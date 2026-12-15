#!/bin/bash
# Admin-side systemd installation. The game and wizard never execute as root.
set -euo pipefail
export PATH=/usr/sbin:/usr/bin:/sbin:/bin LC_ALL=C
umask 077
die() { printf 'PCDS-Dienst: %s\n' "$*" >&2; exit 1; }
usage() {
  printf '%s\n' 'Als Admin: bash pcds-install-service.sh BENUTZER PAKETORDNER [--start]' \
    'Vorschau: bash pcds-install-service.sh BENUTZER PAKETORDNER --print' \
    'Ohne --start wird der Dienst für den Boot aktiviert, aber jetzt nicht gestartet.'
}
[[ "${1:-}" != --help && "${1:-}" != -h ]] || { usage; exit 0; }
[[ $# == 2 || $# == 3 ]] || { usage; exit 2; }
account=$1
[[ "$account" =~ ^[a-z_][a-z0-9_-]{0,30}$ && "$account" != root ]] || die 'Ein vorhandenes Nicht-Root-Serverkonto angeben.'
mode=${3:-install}
case "$mode" in install|--start|--print) ;; *) usage; exit 2;; esac
record=$(getent passwd "$account") || die "Konto nicht gefunden: $account"
[[ "$record" != *$'\n'* ]] || die 'Mehrdeutiger Kontoeintrag.'
IFS=: read -r user _ uid _ _ home _ <<< "$record"
[[ "$user" == "$account" && "$uid" =~ ^[0-9]+$ && "$uid" != 0 && "$home" == /* && "$home" != / ]] ||
    die 'Nicht-Root-Konto mit eigenem Home-Verzeichnis erforderlich.'
[[ "$2" == /* ]] || die 'Bitte den absoluten Paketordner angeben.'
pkg=$(realpath -e -- "$2") || die 'Paketordner nicht gefunden.'
for path in "$home" "$pkg"; do
    [[ "$path" == /* && ! "$path" =~ [[:cntrl:]%] && "$path" != *'"'* && "$path" != *'\'* && "$path" != *'$'* ]] ||
        die 'Der Pfad enthält ein Sonderzeichen, das in dieser Unit nicht unterstützt wird.'
done
name="pcds-enhanced-$account.service"
unit_contents() {
    cat <<UNIT
[Unit]
Description=PCDS Enhanced - The Planet Crafter 2.208 ($account)
Wants=network-online.target
After=network-online.target
StartLimitIntervalSec=120
StartLimitBurst=4

[Service]
Type=simple
User=$account
Environment="HOME=$home"
UMask=0077
NoNewPrivileges=true
ExecStart=/usr/bin/bash "$pkg/pcds-setup.sh" run
KillMode=mixed
TimeoutStopSec=90
Restart=on-failure
RestartPreventExitStatus=75
RestartSec=5

[Install]
WantedBy=multi-user.target
UNIT
}
if [[ "$mode" == --print ]]; then unit_contents; exit 0; fi
[[ "$EUID" == 0 ]] || die 'Nur die Dienstinstallation benötigt root. Bitte über ein separates Admin-Konto ausführen; dem Serverkonto kein sudo geben.'
# Refuse to run a privileged installer stored in a directory controlled by the server account.
# An administrator may use a private admin-owned copy (SUDO_UID) or a root-owned one.
guard=$(realpath -e -- "${BASH_SOURCE[0]}")
trust=${SUDO_UID:-0}
[[ "$trust" =~ ^[0-9]+$ && "$trust" != "$uid" ]] || die 'Das Serverkonto darf den Installer nicht mit sudo ausführen.'
admin_path_help() {
    printf '%s\n' 'PCDS-Dienst: Aus einem Ordner gestartet, den das Spielkonto ändern kann. Kopiere den geprüften Installer zuerst in dein eigenes Admin-Home.' >&2
    printf 'Als root, aus dem Ordner mit dem entpackten Skript:\n  install -m 700 ./pcds-install-service.sh /root/pcds-install-service.sh\n  /root/pcds-install-service.sh %q %q\n' "$account" "$pkg" >&2
    exit 1
}
while [[ "$guard" != / ]]; do
    read -r owner bits < <(stat -c '%u %a' -- "$guard")
    [[ ( "$owner" == 0 || "$owner" == "$trust" ) && "$bits" =~ ^[0-7]{3,4}$ ]] ||
        admin_path_help
    (( (8#$bits & 0022) == 0 )) || admin_path_help
    guard=$(dirname -- "$guard")
done
state="$home/.local/share/pcds-test-2208-b8ea0605"
[[ -f "$pkg/pcds-setup.sh" && -x "$pkg/pcds" && -f "$state/.ready" && -s "$state/world.json" ]] ||
    die "Die Welt zuerst als $account mit bash pcds-setup.sh einrichten. Der Admin-Installer installiert keine Spieldateien."
# Root checks the unit, but never executes or sources files owned by the game account.
[[ -d /run/systemd/system && -x /usr/bin/systemctl ]] ||
    die 'Kein systemd-Systemmanager erreichbar. Terminalbetrieb bleibt möglich.'
unit="/etc/systemd/system/$name"
[[ ! -e "$unit" && ! -L "$unit" ]] || die "Dienst existiert bereits: $name. Nichts wurde ersetzt."
load=$(/usr/bin/systemctl show "$name" -p LoadState --value) || die 'Aktive Systemd-Units konnten nicht geprüft werden.'
[[ "$load" == not-found ]] || die "Dienstname ist belegt: $name."
tmp=$(mktemp /etc/systemd/system/.pcds-unit.XXXXXXXX)
trap 'rm -f -- "$tmp"' EXIT
unit_contents > "$tmp"
chmod 0644 "$tmp"
ln -- "$tmp" "$unit" || die 'Dienstdatei konnte nicht ohne Überschreiben installiert werden.'
/usr/bin/systemctl daemon-reload || die "Unit abgelegt, aber systemd-Neuladen fehlgeschlagen: $unit"
/usr/bin/systemctl enable "$name" || die "Unit abgelegt, aber Boot-Aktivierung fehlgeschlagen: $unit"
if [[ "$mode" == --start ]]; then
    /usr/bin/systemctl start "$name"
    /usr/bin/systemctl is-active --quiet "$name" || die "Dienst nicht aktiv. Log: journalctl -u $name -n 40"
else
    printf 'Für den Boot aktiviert, noch nicht gestartet. Erst den bisherigen Terminalserver beenden.\n'
    printf 'Start (als Admin): systemctl start %s\n' "$name"
fi
printf 'Serverkonto: %s (kein sudo und kein Benutzerbus nötig)\n' "$account"
printf 'Joincode und Log (als Admin): journalctl -u %s -b -g "invite code" -n 1 --no-pager\n' "$name"

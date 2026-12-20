# PCDS Enhanced: Linux delta for elevator direction and Toxicity crop display

This optional update is for **Linux x86_64, The Planet Crafter 2.210 / Steam build 27444506**, with the **migrated Preview 4 travel update** and existing **format-5 tables**. It is not for fresh installs, Windows, other service layouts, or Preview 7's format-7 tables. The current supported service is `pcds-enhanced-steam.service`, running as `steam` from `/home/steam/pcds`.

- The 2.210 elevator reads its direction from the right field and preserves its resting position across reload.
- Returning to Toxicity sends the current crop growth to both players. Crop growth rates, inventory and algae behavior are unchanged.

The matching source archive is for reproducibility, not installation. This repository folder holds the two installer scripts; the administrator wrapper requires the separate, exact binary delta archive. Do not repack the archive: its SHA-256 must be `fcf5a2b2987ee2f30fef62ff459123592b9f5253f0cdd9188346d21c2d9d47d7`. No player saves, extracted game data, credentials, or Steam libraries are included. The installed Steam runtime stays in place. The archive is verified before extraction; installation requires approval from the server administrator by running the supplied command. Schedule a maintenance window and wait for players to leave before running the installer without --check. The installer does not check for connected players.

## Check and install (English)

Place the update archive and `install-admin.sh` in the same download directory, then run:

```bash
sudo bash install-admin.sh --check ./PCDS-Linux-2.210-Fahrstuhl-Toxicity.tar.gz
sudo bash install-admin.sh ./PCDS-Linux-2.210-Fahrstuhl-Toxicity.tar.gz
```

The check does not stop or start the service. Installation checks the exact original program and tables, prepares the archive for the `steam` account, and starts the service after the binary exchange, even if it was initially stopped. It stops before an update on an unknown installation. If the existing installation directory belongs to `steam` but is group or world writable, installation removes only those write bits on that one directory. Standalone `--check` reports this and leaves permissions unchanged. If the exact patch binary is already running, the updater does not restart it. The existing `world.json`, data tables, settings and service unit are not replaced.

## Prüfen und einspielen (Deutsch)

Archiv und `install-admin.sh` in denselben Downloadordner legen:

```bash
sudo bash install-admin.sh --check ./PCDS-Linux-2.210-Fahrstuhl-Toxicity.tar.gz
sudo bash install-admin.sh ./PCDS-Linux-2.210-Fahrstuhl-Toxicity.tar.gz
```

Der erste Aufruf ändert den Dienstzustand nicht. Den zweiten erst ausführen, wenn alle Spieler fertig sind. Der zweite prüft das Paket, bereitet es für `steam` vor, stoppt den Dienst, spielt die Binärdatei als `steam` ein und startet den Dienst anschließend auch dann, wenn er vorher nicht lief. Der Zielpfad ist `/home/steam/pcds/.pcds-runtime-2210/pcds`. Ist der Patch schon aktiv, gibt es keinen Neustart. Vorhandene Spielstände, Humble-Patches, Regeln und der Dienst selbst werden nicht ersetzt.

## Vérification et installation (Français)

Placez le script `install-admin.sh` et l’archive de mise à jour dans le même dossier. Lancez d’abord la commande `--check` indiquée plus haut : elle n’arrête pas le serveur. Lancez ensuite la commande sans `--check` pendant un créneau de maintenance, une fois tous les joueurs partis. Le service démarre ensuite, même si le serveur était arrêté. Seule l’installation migrée de Preview 4 avec les tables au format 5 est prise en charge. La sauvegarde et les tables ne sont pas remplacées.

## Verification scope

Native build and loader tested on Ubuntu 22.04.5 (glibc 2.35). The existing binary, replacement, idempotent install, and rollback were exercised on a disposable Linux fixture. The seven 2.210 gameplay checks with real format-5 data ran on the Windows format-5 control, not on the Linux production service. No live Steam join or world travel was required to validate the installer.

Source base: `af478765b634c674f1efdbeeae770a72ce53ed5e` with the elevator and Toxicity source delta. The package checks the migrated Preview 4 program hash `0fd98e0320aeab9ea25f233c3ab9dbd50d48deec048a72227eddc7faa8aec153` and verifies the replacement program hash `14589a8aa213303fa41d8fbe94829b5fe07fc58b54b027cfed6d2c986636937b`. Neither the archive on disk nor the original binary backup is removed by the administrator wrapper.

The administrator wrapper passed 16 checks, including validation failure before service downtime,
restart failure with recovery of the previous binary, a failed stop, and idempotent application.
These tests simulated systemd responses; archive extraction used the exact published-ready update
bytes as an unprivileged user. No real service was stopped or started during wrapper QA. Installer success verifies the running executable, not Steam connectivity or that the world is ready.

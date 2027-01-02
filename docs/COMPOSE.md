# PCDS Enhanced · Docker Compose · The Planet Crafter 2.210

[Deutsch](#deutsch) · [English](#english) · [Container reference](docker.md)

## English

Use a Linux x86-64 Docker host with Compose v2, Git and your own game files (Steam build 27444506). Compose builds Enhanced from source. The first build downloads base images and Rust dependencies. The release ZIPs are for native installations.

1. Clone the Beta 6 tag as shown below, or extract the matching source archive and open its top-level directory.
2. Create `.env` next to `compose.yaml`. Set the absolute host path to the folder containing `Planet Crafter.exe` and `Planet Crafter_Data`. Keep it outside the checkout. The game mount is read-only. On Unraid use the host paths and numeric owner of the appdata directory.
3. Use a dedicated `./data` directory. The entrypoint adjusts file ownership recursively. Keep this directory private because it holds tokens, saves and settings. To import a world, place **one copy** of a save in `data/worlds/` before starting. An empty installation creates a world.
4. Start the server. Allow time for table extraction. Connect via UDP 7777. Administration is bound to the host at 127.0.0.1:7782. Check the running version with `status`, since newer binaries in `data/bin` take precedence.

## Deutsch

Du brauchst einen Linux-x86-64-Host mit Docker, Compose v2, Git und eigenen Spieldateien (Steam-Build 27444506). Compose baut Enhanced aus dem Quellcode. Beim ersten Build werden Basis-Images und Rust-Abhängigkeiten geladen. Die Release-ZIPs sind für die direkte Installation gedacht.

1. Klone den Tag für Beta 6 wie unten gezeigt oder entpacke das passende Quellarchiv und öffne dessen Hauptordner.
2. Lege neben `compose.yaml` die Datei `.env` an. Gib den absoluten Pfad zum Ordner mit `Planet Crafter.exe` und `Planet Crafter_Data` an. Er liegt außerhalb des Projekts und wird schreibgeschützt eingebunden. Unter Unraid zählen die Pfade auf dem Host und die IDs des Eigentümers der Appdata-Dateien.
3. Nutze für `./data` ein eigenes Verzeichnis. Das Startskript passt dort die Dateieigentümer rekursiv an. Der Ordner enthält Zugangsdaten, Spielstände und Einstellungen. Lege bei Bedarf **eine Kopie** eines Spielstands in `data/worlds/`. Ohne Spielstand entsteht eine neue Welt.
4. Warte beim ersten Start auf das Einlesen der Spieltabellen. Spieler verbinden sich über UDP 7777. Die Verwaltung ist auf dem Host unter 127.0.0.1:7782 erreichbar. Prüfe mit `status`, welche Version läuft. Neuere Programme in `data/bin` haben Vorrang.

## Installation

```sh
git clone --branch v0.9.2-beta.6 https://github.com/t8ls/pcds-enhanced.git
cd pcds-enhanced
mkdir -p data/worlds
```

`.env` · Example / Beispiel · PUID = `id -u`, PGID = `id -g`

```dotenv
GAME_DIR="/mnt/user/games/The Planet Crafter"
PUID=1000
PGID=1000
```

Steam invite codes are enabled by default. For direct IP only, add `PCDS_STEAM=off` to `.env` **before the first start**. After setup edit `PCDS_STEAM` in `data/server.env` while stopped. Compose uses the same water-follow setting as the Windows and Linux launchers.

Steam-Einladungscodes sind standardmäßig aktiviert. Für reinen Direktzugriff per IP trage **vor dem ersten Start** `PCDS_STEAM=off` in `.env` ein. Später gilt der Eintrag in `data/server.env`. Ändere ihn bei gestopptem Container. Wie die Windows- und Linux-Launcher passt Compose schwimmende Maschinen an die Wasserhöhe an.

## Start

```sh
docker compose config --quiet
docker compose up -d --build
docker compose logs --tail 80 pcds
docker compose exec pcds pcds status
```

## Auto-crafter range · Reichweite

1–10× · Auto-crafter + Incubator T2 20 m × factor · Launch platform T2 15 m × factor.
The client circle stays unchanged. Der Kreis im Spiel bleibt unverändert.

```sh
docker compose exec pcds pcds rules set crafting.autoCrafterRange=2
```

Reset before rollback · Vor einem Wechsel auf eine ältere Version zurücksetzen

```sh
docker compose exec pcds pcds rules set crafting.autoCrafterRange=null
```

## Docker Desktop · PowerShell backup / Sicherung

Windows tar may fail on the Linux Steam symlink. From the project folder run this
instead, before updating. Keep the resulting archive private and outside the checkout.
The temporary helper reads the stopped server's data and compares it with the archive.

Windows tar kann am Linux-Symlink von Steam scheitern. Führe in diesem Fall vor
dem Update im Projektordner die folgenden Befehle aus. Der Hilfscontainer liest
die gestoppten Serverdaten und vergleicht sie mit dem Archiv. Bewahre die Sicherung
vertraulich außerhalb des Projekts auf.

```powershell
$image = docker compose images -q pcds | Select-Object -First 1
if (!$image) { throw 'Missing Compose image' }
docker compose stop
if ($LASTEXITCODE) { throw 'Stop failed' }
$backup = (New-Item -ItemType Directory -Path ("../pcds-backup-" + (Get-Date -Format yyyyMMdd-HHmmss))).FullName
docker run --rm --network none --read-only --entrypoint sh --mount "type=bind,src=$PWD/data,dst=/data,readonly" --mount "type=bind,src=$backup,dst=/backup" $image -c 'set -e; cd /; tar -cf /backup/data.tar data; tar --compare -f /backup/data.tar'
if ($LASTEXITCODE) { throw 'Backup verification failed' }
```

## Update

Stop the server and back up the entire data directory outside the checkout. Keep the same checkout and data path. Rebuild after updating the source. Players reconnect. This example upgrades a Git checkout to Beta 6. With a ZIP, extract into a fresh folder and copy the data folder and .env from the stopped installation before starting.

Server stoppen und den vollständigen Datenordner außerhalb des Projekts sichern. Behalte den bisherigen Projekt- und Datenpfad bei. Nach dem Neubau verbinden sich die Spieler erneut. Das Beispiel aktualisiert eine Git-Installation auf Beta 6. Bei einer ZIP-Installation entpacke den Quellcode in einen neuen Ordner und kopiere vor dem Start den Datenordner und die .env der gestoppten Installation hinein.

```sh
docker compose stop &&
  (umask 077 && tar -czf "../pcds-data-$(date +%Y%m%d-%H%M%S).tar.gz" data) &&
  git fetch --tags &&
  git switch --detach v0.9.2-beta.6 &&
  docker compose up -d --build
docker compose exec pcds pcds status
```

`docker compose pull` does not update this source build. Hot updates require a compatible `PCDS_RELEASES` feed.
Bei diesem lokalen Build aktualisiert `docker compose pull` den Server nicht. Für Hot-Updates braucht es eine kompatible Quelle in `PCDS_RELEASES`.

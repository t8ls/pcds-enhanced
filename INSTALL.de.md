# Linux-Preview installieren · The Planet Crafter 2.210

Für Docker Compose gibt es eine [eigene Installationsanleitung](docs/COMPOSE.md#deutsch). Die folgenden Schritte gelten für die direkte Installation auf Linux.

**0.9.2.6 Beta 6** · Für Magnetaris die Szenendaten neu einlesen. Ältere Tabellen im Format 8 können die zwölf Blitzgebiete noch nicht enthalten.

Vor dem Wechsel die Welt stoppen und sichern. Spieltabellen im Format 8 neu erzeugen lassen. Bei fehlenden Einträgen gelten jetzt `drones.nearestFirst=true` und `drones.keepCargo=true`. Gespeicherte `false` bleiben wirksam. Für das neue Verhalten beide Werte in der bestehenden `rules.json` auf `true` setzen.

[English](INSTALL.md) · [README](README.de.md) · [Feedback](https://github.com/t8ls/pcds-enhanced/issues/9)

Diese Anleitung gilt für Linux. Für Windows x64 gilt die [Windows-Kurzanleitung](packaging/windows/START-HERE.de.txt). Die lokale Entwicklungs-VM ist für keines der Pakete nötig.

**2.208 bereits eingerichtet?** Nutze den [Upgrade-Abschnitt](#bestehenden-dienst-von-2208-aktualisieren), statt die Serverdatei einzeln zu ersetzen.

## In drei Schritten spielen

1. **ZIP auf dem Linux-Server entpacken.** Nimm das Paket mit dem Assistenten und entpacke es als normaler Benutzer in einen neuen Ordner. Linux x86_64; glibc ab 2.35. Die Quellcode-Datei brauchst du nur zum Nachbauen. Das ältere öffentliche Preview-Archiv braucht noch glibc 2.39 und enthält den Assistenten nicht.
2. **Im entpackten Ordner `bash pcds-setup.sh` ausführen.** Wähle eine passende Spielinstallation oder den optionalen SteamCMD-Download, danach eine neue Welt oder die Kopie eines JSON-Spielstands. Zum Betatest reicht **im Terminal starten**. Es gibt ein Menü für die DLCs, die du besitzt.
3. **Im normalen Steam-Spiel beitreten.** Der Joincode erscheint im Linux-Terminal. Zum Speichern und Beenden **Strg+C** drücken und warten, bis der Prompt zurück ist. Danach dieselbe Welt mit `bash pcds-setup.sh run` starten. Ohne Game-Server-Login-Token gibt es dann einen neuen Code.

**Spiel auf dem Host:** Benötigt wird The Planet Crafter **2.210, Steam-Build 27444506**, nicht der Entwicklungszweig. Wähle den Ordner, der `Planet Crafter_Data` enthält (Tab vervollständigt Pfade). Für den Download braucht SteamCMD ein Konto mit dem Spiel. SteamCMD fragt Passwort und Steam Guard selbst interaktiv ab; beides gehört nicht in ein Skript. SteamCMD kann seine Sitzung lokal verwalten. Der Spiele-Download und das spätere anonyme Steam-Hosting sind getrennt. Das ZIP enthält keine Spieldateien.

**Wasserflächen:** Der Assistent liest und prüft Wasserflächen und Szenenverknüpfungen aller sieben Planeten im Format 8 aus deinen eigenen Spieldateien, bevor er die Testwelt anlegt. Bei einer frischen Installation von 0.9.2.6 Beta 6 brauchst du keinen separaten Algenpatch. Schlägt die Prüfung fehl, legt der Assistent keine Welt an und überschreibt keine.

**Spielstände:** Der Assistent kopiert die ausgewählte JSON und lässt das Original unverändert. Separate Regeln des bisherigen Servers werden nicht importiert. DLCs kannst du später bei gestoppter Welt mit `bash pcds-setup.sh dlc` ändern. Für einen ersten Test empfiehlt sich eine neue Welt. Ein erfolgreicher Import beweist keinen problemlosen Rückweg ins Originalspiel.


**Bestehende Linux-Installation für 2.210:** Der 2.208-Updater unten ist dafür nicht geeignet. Sichere die gestoppte Welt. Für einen Test mit dem vollständigen Paket für 0.9.2.6 Beta 6 importiere eine reguläre Spielstandkopie unter einem separaten, unprivilegierten Linux-Konto. Die Einrichtung legt die Daten in dessen Home ab. Dienst und Dateien der bisherigen Installation bleiben unangetastet. Nicht nur die Serverdatei ersetzen und keine Prüfmarke von Hand anlegen.

## Bestehenden Dienst von 2.208 aktualisieren

1. Sichere Spielstand und Einstellungen. Entpacke die neue ZIP separat. Bereite als Servernutzer die neuen Tabellen vor: `bash update.sh stage /home/steam/pcds /home/steam/pcds-game`. Der letzte Pfad muss die **2.210**-Spieldateien enthalten. Bei zwei gefundenen Welten den Datenordner wie in der Skriptmeldung angegeben auswählen.
2. Als Admin: `systemctl stop pcds-enhanced-steam.service`. Dann als Servernutzer im neuen Paketordner `bash update.sh activate /home/steam/pcds`. Der Assistent sichert die Welt und tauscht den Startweg; Datenpfad und Dienst bleiben gleich.
3. Als Admin: `systemctl reset-failed pcds-enhanced-steam.service && systemctl start pcds-enhanced-steam.service`. Den frischen Joincode im Journal prüfen.

`bash update.sh rollback /home/steam/pcds` bei gestopptem Dienst stellt den alten Startweg wieder her. Wenn 2.210 schon gespeichert hat, vor dem Start mit 2.208 zusätzlich den gesicherten 2.208-Spielstand wiederherstellen. Der Rollback überschreibt den aktuellen Save nicht.

## Optional: nach dem Boot automatisch starten

Der Terminalstart braucht kein sudo und keinen systemd-Benutzerbus. Schließt du die SSH-Konsole, kann der Vordergrundserver enden. Für Dauerbetrieb wähle im Assistenten **als Systemdienst vorbereiten**. Ein separates Admin-Konto installiert ihn einmal; der Spielserver läuft weiter als normaler Benutzer.

Beispiel für `steam` und `/home/steam/pcds`: **Als root** im Ordner mit dem geprüften ZIP-Inhalt:

```bash
install -m 700 ./pcds-install-service.sh /root/pcds-install-service.sh
/root/pcds-install-service.sh steam /home/steam/pcds
```

Nur der Installer kommt nach `/root`. So kann das Spielkonto das als root ausgeführte Skript nicht austauschen. Alternativ im geschützten Ordner eines separaten Admin-Kontos: `sudo bash ./pcds-install-service.sh steam /home/steam/pcds`. **Kein sudo für `steam`.** Kein Benutzerbus, Linger oder Update-Timer nötig.

Der Installer aktiviert den Bootstart, startet aber nicht sofort. Beende erst den Vordergrundserver mit **Strg+C**. Dann als Admin:

```bash
systemctl start pcds-enhanced-steam.service
journalctl -u pcds-enhanced-steam.service -b -g 'invite code' -n 1 --no-pager
```

Der zweite Befehl zeigt die letzte Joincode-Zeile. Direkt nach einem Neustart auf den neuen Eintrag warten. Wenn du nicht root bist, nutze für die Systemverwaltung und gegebenenfalls das Journal sudo beim **Admin-Konto**.

## Wenn etwas hakt

| Meldung | Was tun? |
| --- | --- |
| Abweichende Prüfsumme | Pack das vollständige neue ZIP separat aus. Die alte öffentliche Preview und der neue Assistent gehören nicht zusammen. |
| `read-game: No such file or directory` | Wähle den Ordner **auf dem Linux-Server**, der `Planet Crafter_Data` enthält. Ein Pfad vom Windows-PC funktioniert dort nicht. |
| `dlopen failed … steamclient.so` | Wenn danach `SteamAPI_Init(): Loaded … OK` und ein Joincode kommen, hat die zweite Suche funktioniert. Andernfalls braucht das Serverkonto die Linux-x64-Laufzeit `steamclient.so` neben `pcds` oder unter `~/.steam/sdk64/`. Das ist nicht die vom Pakethelfer eingerichtete `libsteam_api.so`. |
| Dienst beendet mit `status=75` | Dieselbe Welt läuft noch in einem anderen Prozess. Den alten Server sauber beenden und den Dienst erneut starten. Die Sperrdatei nicht löschen. |
| Kein systemd-Benutzerbus | Der Systemdienst oben braucht keinen Benutzerbus. Nutze den Admin-Schritt oder starte im Terminal. |
| `web/index.html` zeigt keinen Server | Das ist die Oberfläche der PCDS-Admin-API. Im Preview-Setup ist die API aus; die Datei allein kann den Server nicht verwalten. Die Admin-Schnittstelle dafür nicht öffentlich freigeben. |

Erfolg oder Fehler gern im [Feedback-Issue](https://github.com/t8ls/pcds-enhanced/issues/9) melden: Distribution, Paket-Build und den letzten erfolgreichen Schritt nennen. Keine Anmeldedaten, Joincodes oder Spielstände posten.

## Ältere öffentliche Vorschau

Falls du schon [v0.9.0-preview.1](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.1) nutzt, lass sie in ihrem eigenen Ordner. Sie braucht glibc ab 2.39 und wird manuell gestartet: Prüfsummen abgleichen, entpacken und `bash prepare-steam-api.sh` ausführen. `./pcds --help` zeigt `read-game`, `new-save` und `serve`. Ihr Serverprogramm passt nicht zum neuen Assistenten.

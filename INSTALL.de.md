# Linux-Preview installieren · The Planet Crafter 2.208

[English](INSTALL.md) · [README](README.de.md) · [Feedback](https://github.com/t8ls/pcds-enhanced/issues/9)

## In drei Schritten spielen

1. **ZIP auf dem Linux-Server entpacken.** Nimm das Paket mit dem Assistenten und entpacke es als normaler Benutzer in einen neuen Ordner. Linux x86_64; Programmstart unter Ubuntu 22.04 geprüft. Die Quellcode-Datei brauchst du nur zum Nachbauen. Das ältere öffentliche Preview-Archiv braucht noch glibc 2.39 und enthält den Assistenten nicht.
2. **Im entpackten Ordner `bash pcds-setup.sh` ausführen.** Wähle eine passende Spielinstallation oder den optionalen SteamCMD-Download, danach eine neue Welt oder die Kopie eines JSON-Spielstands. Zum Betatest reicht **im Terminal starten**. Es gibt ein Menü für die DLCs, die du besitzt.
3. **Im normalen Steam-Spiel beitreten.** Der Joincode erscheint im Linux-Terminal. Zum Speichern und Beenden **Strg+C** drücken und warten, bis der Prompt zurück ist. Danach dieselbe Welt mit `bash pcds-setup.sh run` starten. Ohne Game-Server-Login-Token gibt es dann einen neuen Code.

**Spiel auf dem Host:** Benötigt wird The Planet Crafter **2.208, Steam-Build 27285103**, nicht der Entwicklungszweig. Wähle den Ordner, der `Planet Crafter_Data` enthält (Tab vervollständigt Pfade). Für den Download braucht SteamCMD ein Konto mit dem Spiel. SteamCMD fragt Passwort und Steam Guard selbst interaktiv ab; beides gehört nicht in ein Skript. SteamCMD kann seine Sitzung lokal verwalten. Der Spiele-Download und das spätere anonyme Steam-Hosting sind getrennt. Das ZIP enthält keine Spieldateien.

**Wasserflächen:** Der Assistent liest und prüft die vier fehlenden Wasserflächen auf Prime, Skeo und Toxicity aus deinen eigenen Spieldateien, bevor er die Testwelt anlegt. Bei einer frischen Vorschau-2-Installation brauchst du keinen separaten Algenpatch. Schlägt die Prüfung fehl, legt der Assistent keine Welt an und überschreibt keine.

**Spielstände:** Der Assistent kopiert die ausgewählte JSON und lässt das Original unverändert. Separate Regeln des bisherigen Servers werden nicht importiert. DLCs kannst du später bei gestoppter Welt mit `bash pcds-setup.sh dlc` ändern. Für einen ersten Test empfiehlt sich eine neue Welt. Ein erfolgreicher Import beweist keinen problemlosen Rückweg ins Originalspiel.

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
| SteamCMD: `Missing configuration` oder `No subscription` | App-ID **1284190** ist nicht Steam-Build **27285103**. Der anonyme Download wurde für das Spiel abgelehnt. Verwende eine vorhandene Installation oder einen interaktiven Login für ein Konto mit dem Spiel. |
| `dlopen failed … steamclient.so` | Wenn danach `SteamAPI_Init(): Loaded … OK` und ein Joincode kommen, hat die zweite Suche funktioniert. Andernfalls braucht das Serverkonto die Linux-x64-Laufzeit `steamclient.so` neben `pcds` oder unter `~/.steam/sdk64/`. Das ist nicht die vom Pakethelfer eingerichtete `libsteam_api.so`. |
| Dienst beendet mit `status=75` | Dieselbe Welt läuft noch in einem anderen Prozess. Den alten Server sauber beenden und den Dienst erneut starten. Die Sperrdatei nicht löschen. |
| Kein systemd-Benutzerbus | Der Systemdienst oben braucht keinen Benutzerbus. Nutze den Admin-Schritt oder starte im Terminal. |
| `web/index.html` zeigt keinen Server | Das ist die Oberfläche der PCDS-Admin-API. Im Preview-Setup ist die API aus; die Datei allein kann den Server nicht verwalten. Die Admin-Schnittstelle dafür nicht öffentlich freigeben. |

Erfolg oder Fehler gern im [Feedback-Issue](https://github.com/t8ls/pcds-enhanced/issues/9) melden: Distribution, Paket-Build und den letzten erfolgreichen Schritt nennen. Keine Anmeldedaten, Joincodes oder Spielstände posten.

## Ältere öffentliche Vorschau

Falls du schon [v0.9.0-preview.1](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.1) nutzt, lass sie in ihrem eigenen Ordner. Sie braucht glibc ab 2.39 und wird manuell gestartet: Prüfsummen abgleichen, entpacken und `bash prepare-steam-api.sh` ausführen. `./pcds --help` zeigt `read-game`, `new-save` und `serve`. Ihr Serverprogramm passt nicht zum neuen Assistenten.

# PCDS Enhanced

[English](README.md) · **Deutsch** · [Français](README.fr.md) · [Linux-Vorschau 2](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.2) · [Testberichte und Fragen](https://github.com/t8ls/pcds-enhanced/issues/9)

Ein Community-Fork von [Planet Crafter Dedicated Server (PCDS)](https://github.com/perara/planet-crafter-dedicated-server) für eine gemeinsame Welt, die erreichbar bleibt, wenn der ursprüngliche Host das Spiel schließt. Die Beta zielt auf **The Planet Crafter 2.208** (Steam-Build **27285103**). Mitspieler nutzen den **unveränderten Steam-Client**.

## Warum es den Fork gibt

Wir wollten, dass Freunde in dieselbe Welt zurückkehren können, ohne auf den Spieler zu warten, der sie gestartet hat. Beim Spielen fiel schnell auf, worauf es ankommt: Algen sollen wachsen, Drohnen liefern, Rover landen und beide Spieler sollen dieselbe Welt sehen. Darauf konzentriert sich PCDS Enhanced. Der Betrieb des Servers soll dabei möglichst einfach bleiben.

## Was sich im Koop ändert

| Bereich | Was ihr im Spiel merkt |
| --- | --- |
| **Wasser und Ernte** | Korrigierte Wasseroberflächen auf Prime, Skeo und Toxicity helfen Algengeneratoren, tatsächlich erntbare Algen zu erzeugen, statt bei 100 % ohne Ernte zu stehen. |
| **Tiere und Fahrzeuge** | Eingesetzte Tiere erscheinen zügig am Tierheim. Bewegungsdaten gezüchteter Tiere werden an andere Spieler weitergeleitet. Neu eingesetzte Rover fallen zu Boden, ohne dass erst jemand einsteigen muss. |
| **Logistik und Inventar** | „Alles geben“ beachtet die Filter von Maschinen wie dem Gensequenzer. Unpassende Zutaten sollen nicht in einem unsichtbaren Inventar verschwinden. |
| **Bauen** | Wenn das Verbinden zweier Habitatmodule eine gebaute Tür oder ein Fenster entfernt, erstattet der Server das Material. |
| **Planetenregeln** | Serverkorrekturen für DLC-Reiseziele und Fortschritt sorgen dafür, dass Regeln einer Welt nicht versehentlich auf einer anderen greifen. |

Die Änderungen laufen auf dem Server. Rezepte, Planeten und der normale Spielfortschritt sollen sich weiterhin wie im Original anfühlen. Speicherintervall und Verhalten ohne Spieler gehören in die Servereinstellungen, nicht in Client-Patches.

## Bestehende Spielstände

Testet mit einer **Kopie** eures Vanilla-Spielstands und behaltet das Original als Sicherung. Nutzt einen separaten Datenordner für den Server. Das erfolgreiche Öffnen eines Spielstands zeigt noch nicht, dass er nach dem Weiterspielen auf dem Server wieder im Originalspiel funktioniert. Import und Rückweg werden separat geprüft.

## Die 2.208-Beta ausprobieren

Der Weg unter Linux: **Entpacken → `bash pcds-setup.sh` ausführen → über Steam beitreten.** In der [Anleitung](INSTALL.de.md) stehen Spielordner, SteamCMD, Save-Kopie und optionaler Systemdienst. [Linux-Vorschau 2 herunterladen](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.2) und in einen neuen Ordner entpacken.

Lust, in derselben Welt weiterzuspielen, auch wenn der ursprüngliche Host längst offline ist? Probiert die frühe Linux-Vorschau mit einer frischen Testwelt aus. Zum Mitspielen reicht der normale Steam-Client.

| Testbereich | Stand |
| --- | --- |
| **Linux x86_64** | Die [Linux-Vorschau 2](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.2) wurde unter **Ubuntu 22.04** gebaut und bringt den Einrichtungsassistenten mit. Die [alte Vorschau 1](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.1) braucht glibc ab 2.39. |
| **T2-Startplattform** | Baut Raketen auf der Rampe und startet sie automatisch. Mit Sauerstoffraketen, blockierter Rampe und Neustart getestet. |
| **Steam-Koop** | Das neue Paket hat eine importierte Welt als Systemdienst geladen und einen Steam-Joincode ausgegeben. Ein vollständiger Nachweis für Beitritt, Speichern, Neustart und Wiederbeitritt mit exakt diesem Build steht noch aus. Der Server braucht eine lokale Installation von The Planet Crafter **2.208** (Steam-Build **27285103**). |
| **Wasserstand live nachführen** | Optional. Der neue Assistent liest die vier fehlenden Wasserflächen auf Prime, Skeo und Toxicity aus deinen lokalen 2.208-Spieldateien. Extrahierte Tabellen und Servereinstellungen werden nicht mitgeliefert. |
| **Windows x64 nativ** | Portables ZIP in Arbeit; noch kein Download. |

Schreibt in [Testberichte und Fragen](https://github.com/t8ls/pcds-enhanced/issues/9), welche Linux-Distribution und welchen Paket-Build ihr nutzt und bis zu welchem Schritt ihr gekommen seid. Meldet gern auch, wenn alles klappt.

- [Installation und Testablauf](INSTALL.de.md)
- [Release-Checkliste](packaging/beta/RELEASE-CHECKLIST.md)
- [Original-PCDS-Dokumentation](README.upstream.md) zur Architektur und als Referenz. Ihr Installer gehört zum Originalprojekt und installiert nicht diesen Fork.

## Danksagung und Lizenz

Das Fundament stammt von **perara und den PCDS-Mitwirkenden**. Danke an **Miju Games** für The Planet Crafter und an alle, die Koop-Probleme nachgestellt und Fixes ausprobiert haben. Das ist ein inoffizielles Community-Projekt ohne Verbindung zu Miju Games oder Valve.

Siehe [Lizenz mit Steamworks-Ausnahme](LICENSE) und [Hinweise zu Drittkomponenten](THIRD_PARTY_LICENSES).

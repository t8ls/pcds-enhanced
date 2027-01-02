# Magnetaris · PCDS Enhanced 0.9.2.6 Beta 6

[English](../README.md) · [Deutsch](../README.de.md) · [Français](../README.fr.md)

Windows file version 0.9.2.6 · Server and release tag `0.9.2-beta.6`. If you installed the misnumbered build, use a fresh package directory and switch manually.

## Checking production

Activate each site with the items requested in the game. Existing activated sites keep their cells. Leave a free output slot and let the world run without pausing. These are game seconds at normal speed. Allow one full cycle after starting the server.

| Restored site | What to check |
| --- | --- |
| Aluminium extractor | Aluminium after 65 seconds |
| Ice extractor | Ice after 65 seconds |
| Food generator | Space food after 80 seconds |
| Rocket engine extractor | Rocket engine after 65 seconds |
| Magnetic stabilizer | Two fusion energy cells at the tested site raised stabilization by about 795 per second. Check the planetary value. |
| Drone station | Supply, demand, a drone and positive planetary power for flight |
| Launch platform | Select an orbital rocket. Put ingredients within 15 m of the crafting reference near the screen. Leave the launch point clear for automatic launch. |

For a plasma collector, check that its intake overlaps a plasma deposit with resources left. A water deposit cannot supply plasma. Lightning collectors need an active lightning zone. The magnetic tool should move a valid target while the beam is on. A stabilizer increases the planetary value. Equip personal lightning protection separately.

## Hinweise für bestehende Welten

Vor dem Wechsel speichern, den Server beenden und eine separate Sicherung anlegen. Unter Windows das vollständige Paket in einen neuen Ordner entpacken und im Launcher den bisherigen Datenordner wählen. Die Szenendaten werden für die Blitzgebiete neu eingelesen. Unter Linux die [Installationshinweise](../INSTALL.de.md) beachten.

Bereits aktivierte Anlagen behalten ihre Zellen. Bei normalem Tempo brauchen Aluminium, Eis und Raketenantriebe 65 Sekunden, Nahrung 80 Sekunden. Während einer Pause läuft die Produktion nicht weiter. Bei leeren Fächern zuerst die Aktivierung, die Spielzeit und die Abholung durch Drohnen prüfen. Die Drohnen benötigen für den Flug eine positive Strombilanz. Die Raketenplattform startet automatisch, sobald die Rakete fertig ist.

## Verification scope

Offline saves on both systems covered aluminium, ice and persistence across restart. Automated simulations covered food, rocket engines, drone delivery and automatic launch. Multiplayer visuals and newly activating every site in a live Steam session still need player verification.

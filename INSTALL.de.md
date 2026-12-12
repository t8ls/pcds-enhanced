# Installation

[English](INSTALL.md) · **Deutsch** · [Projekt-README](README.de.md)

## Linux x86_64: früher Testbuild für 2.208

**Voraussetzungen:** glibc ab 2.39 (zum Beispiel Ubuntu 24.04), Bash, curl, tar und coreutils. Für eine Spielwelt braucht der Host außerdem eine lokale Installation von The Planet Crafter **2.208, Steam-Build 27285103**. Für diesen Test im Vordergrund sind weder Root-Rechte noch Docker oder ein Systemdienst nötig.

1. **Herunterladen und prüfen.** Lade das Linux-Tarball und `SHA256SUMS` aus der [2.208-Vorschau](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.1) in denselben Ordner. Führe die Befehle in diesem Ordner aus und brich ab, wenn eine Prüfung fehlschlägt.

```bash
sha256sum --ignore-missing -c SHA256SUMS && tar -xzf pcds-enhanced-2208-linux-x86_64-preview-7742958.tar.gz
cd pcds-enhanced-2208-linux-x86_64-preview-7742958
bash ./prepare-steam-api.sh && ./pcds --version
```

   Das Hilfsskript legt die benötigte Steamworks-Bibliothek erst nach der Prüfsummenkontrolle neben das Programm. Für die Offline-Variante siehe `START-HERE.md` im Archiv.

2. **Frische Testwelt anlegen.** Setze `game` auf den Ordner deiner eigenen Spielinstallation. Brich ab, wenn die Extraktion fehlschlägt oder eine andere Spielversion meldet.

```bash
game="/path/to/The Planet Crafter"
testdir="$(mktemp -d "$PWD/pcds-test.XXXXXXXX")"
export PCDS_HOME="$testdir"
./pcds read-game "$game" "$testdir/tables" &&
  ./pcds new-save "$testdir/world.json" "$testdir/tables"
```

3. **Lokal starten.** Lass Steam und die Admin-Oberfläche beim ersten Lauf aus. Beende mit Strg+C, warte auf das Prozessende und starte mit demselben Befehl und Testordner neu, um das Laden zu prüfen.

```bash
PCDS_STEAM=off PCDS_LISTEN=127.0.0.1:7777 PCDS_ADMIN=off \
  ./pcds serve "$testdir/tables" "$testdir/world.json"
```

**Bestehende Spielstände sichern.** Nutze für den Test nicht die einzige Kopie deiner Welt oder den Steam-Speicherordner. Wenn sich ein Spielstand im Server öffnen lässt, ist der Rückweg ins Originalspiel noch nicht bestätigt.

### Was bei einer Rückmeldung hilft

Für einen separaten Steam-Test kannst du `PCDS_STEAM=on` setzen, wenn der Host bereits die Linux-Datei `steamclient.so` von Steam hat. Bitte getrennt melden: Welt gestartet, Einladungscode erhalten, mit unverändertem 2.208-Client beigetreten, und eine erkennbare Änderung nach Speichern, Neustart und Rejoin wiedergefunden. Dazu Distribution, glibc-Version und bei Fehlern die bereinigte Meldung. Keine Joincodes, Tokens, privaten Pfade oder Spielstände mitschicken.

## Windows x64

Das native portable ZIP ist in Vorbereitung. Dieses Linux-Archiv ist kein nativer Windows-Build. Die Windows-Schritte kommen hier rein, sobald der Start aus dem fertigen ZIP getestet ist.

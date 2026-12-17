# Passende Steamworks-DLL lokal bereitstellen

Normalerweise genügt „Ja“ im Launcher. Er lädt die gepinnte Datei nur bei
Zustimmung, prüft beide SHA-256-Werte und speichert nur die x64-DLL lokal.
Die folgenden Schritte sind der manuelle Weg ohne Download im Launcher.

Die im Serverquellstand per Cargo.lock gepinnte Crate ist
[steamworks-sys 0.13.0](https://crates.io/crates/steamworks-sys/0.13.0).
Wenn du diese Build-Abhängigkeit noch nicht lokal hast, kannst du sie bewusst
aus der für den Build verwendeten crates.io-Registry laden. Benötigt werden
keine Steam-Anmeldedaten. Diese Anleitung ist keine Lizenzfreigabe zur
Weitergabe von Valve-Dateien.

In einem neuen persönlichen Ordner in PowerShell ausführen:

~~~powershell
$archive = 'steamworks-sys-0.13.0.crate'
curl.exe --fail --location --output $archive https://static.crates.io/crates/steamworks-sys/steamworks-sys-0.13.0.crate
if ($LASTEXITCODE) { throw 'Download fehlgeschlagen' }
if ((Get-FileHash -LiteralPath $archive).Hash -ne 'AE139F051204A4AF015D4F0ED3A1F7A51020D03A44C7CF249168C543D88131E9') { throw 'Crate-Prüfsumme stimmt nicht' }
tar.exe -xf $archive --strip-components=5 steamworks-sys-0.13.0/lib/steam/redistributable_bin/win64/steam_api64.dll
if ($LASTEXITCODE) { throw 'Entpacken fehlgeschlagen' }
if ((Get-FileHash -LiteralPath 'steam_api64.dll').Hash -ne 'EB17909A76668CF9AE0B92A618A34A50F6C73D3A6787CB4DD8CE36A8B10BFB75') { throw 'DLL-Prüfsumme stimmt nicht' }
~~~

Im Launcher beim ersten Start diese lokale steam_api64.dll auswählen.

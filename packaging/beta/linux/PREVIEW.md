# Linux preview · The Planet Crafter 2.210

Stop and back up your world before upgrading. Extract fresh format 8 tables. Missing rules now default to `drones.nearestFirst=true` and `drones.keepCargo=true`. Explicit `false` values still apply. To opt in on an existing installation, set both keys to `true` in your existing `rules.json`.

This unofficial preview targets Steam App 1284190, game 2.210, Steam Build
27444506. Use the normal Steam client to join. This preview is intentionally not
marked stable. See BUILD-INFO.json for the exact source commit and binary SHA-256.
Run `pcds --version` to check for 0.9.2-beta.6.

To change auto-crafter range, stop the server. Find the data folder with
`bash pcds-setup.sh where`. In its `rules.json`, merge `{"crafting":{"autoCrafterRange":2}}`
with the existing settings. The factor is 1–10. At 2×, auto-crafters and Incubator T2 reach
40 m and launch platform T2 reaches 30 m. Remove this key and any empty crafting section
before switching back to Beta 3.

On Magnetaris, regenerate tables from the installed game to include lightning zones. Restored aluminium and ice facilities produce after 65 seconds of active simulation.

## What is in this preview

- Linux x86_64 setup assistant, with a new world or a copy of an exported save,
  optional authenticated SteamCMD download and an optional systemd service.
- Local extraction: setup reads
  the water surfaces and scene links for all seven planets from the local game install.
  Existing volume and energy behaviour is preserved. The launcher enables live water following.
- T2 rockets launch automatically after crafting. The 2.210 start message now identifies the spawned rocket; the visible ascent was confirmed with the stock client.

- Interplanetary travel on 2.210 uses the correct departure type. A stock Steam client traveled from Aqualis to Skeo, then rejoined Skeo after the test server restarted with the carried item intact.

No game files, extracted tables, credentials, saves or Steam runtime library
are bundled. The normal server account runs the wizard and the game server;
only installing the optional system service requires an administrator.

## Test carefully

Use a fresh world or a disposable copy. The older Preview 1 and earlier private
test packages are separate; keep their original installations untouched.
Boot-time service enablement does not prove a host reboot or save/rejoin. The T2 ascent was also observed in game. Report your
distro and exact package identifier in the GitHub feedback issue; never post a
join code or private save. Native Windows has a separate download in Releases.

## Stage without publishing

From the exact clean source checkout used to build the tested Linux binary:

```sh
python3 packaging/beta/linux/package-preview.py /path/to/pcds BINARY_SHA256 v0.9.2-beta.6 /path/to/new-stage
```

This stages an executable ZIP, a separate matching source archive and
SHA256SUMS. The recipe never publishes or downloads assets. Always validate
the exact assembled ZIP on a disposable account with an owned game install.

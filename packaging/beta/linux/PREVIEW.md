# Linux preview · The Planet Crafter 2.208

This unofficial preview targets Steam App 1284190, game 2.208, Steam Build
27285103. Use the normal Steam client to join. Preview 2 is intentionally not
marked stable. See BUILD-INFO.json for the exact source commit and binary SHA-256.
The in-game server executable still reports the upstream version 0.8.10.

## What is in this preview

- Linux x86_64 setup assistant, with a new world or a copy of an exported save,
  optional authenticated SteamCMD download and an optional systemd service.
- Algae generation on Prime, Skeo and Toxicity: during setup, the server reads
  the four known missing water-surface colliders from the local game install.
  Existing volume and energy behaviour is preserved. The separate live
  water-follow feature remains optional.
- T2 rockets launch automatically after crafting. Tests covered repeat launches
  across restart, obstructed pads and normal inventory autocrafting.

No game files, extracted tables, credentials, saves or Steam runtime library
are bundled. The normal server account runs the wizard and the game server;
only installing the optional system service requires an administrator.

## Test carefully

Use a fresh world or a disposable copy. The older Preview 1 and earlier private
test packages are separate; keep their original installations untouched.
Boot-time service enablement and issuing a Steam invite are not proof that a
particular stock-client save/rejoin or a host reboot succeeded. Report your
distro and exact package identifier in the GitHub feedback issue; never post a
join code or private save. Native Windows downloads are not available yet.

## Stage without publishing

From the exact clean source checkout used to build the tested Linux binary:

```sh
python3 packaging/beta/linux/package-preview.py /path/to/pcds BINARY_SHA256 v0.9.0-preview.2 /path/to/new-stage
```

This stages an executable ZIP, a separate matching source archive and
SHA256SUMS. The recipe never publishes or downloads assets. Always validate
the exact assembled ZIP on a disposable account with an owned game install.

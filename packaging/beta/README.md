# Planet Crafter Dedicated Server — 2.208 community beta

> Internal draft. Do not publish until the native packages, setup flow, and gate below have passed.

An unofficial [PCDS fork](https://github.com/perara/planet-crafter-dedicated-server) for The Planet Crafter **2.208** (Steam build **27285103**). The proposed beta tag is `v0.9.0-beta.1`; confirm it when the packages are built. Players use the unmodded Steam game. The host needs access to a matching copy of the game; the release does not include game files.

## Windows x64 — quick start

1. Download the Windows x64 ZIP from this repository's GitHub Release and unzip it into a folder you can write to.
2. Open **Launcher.exe**. If it doesn't find The Planet Crafter, point it to your Steam installation. The launcher checks the game build and prepares the server data locally.
3. Choose or create a world, click **Start**, then share the Steam invite code with your testers. Back up an existing save before trying the beta.

Target: native Windows, portable, no WSL, admin rights, or extra console window. The actual filenames, prerequisites and screenshots must match the verified build before this draft leaves QA.

## Linux x86_64 — quick start

One archive for native Linux, a Linux VM, or a supported WSL 2 distribution. No Docker or system service is required for the foreground path. Use the same game-files and version checks as on Windows. The commands and supported glibc floor will be filled in after testing the actual release payload. Publish Steam networking status per tested setup, rather than assuming Linux native and WSL behave identically.

## Reporting a beta issue

Please include:

- PCDS fork version and Steam game build.
- Where the server runs: Windows, native Linux, a Linux VM, or WSL 2.
- What failed: install/start, Steam invite, direct IP, saving/loading, or gameplay.
- Steps to reproduce, what you expected, and the exact error or what you saw. If a save is involved, try it on a copy first.

Keep full logs and `pcds doctor` output local. If an error line helps, paste just that line with invite codes, tokens, addresses, save names, usernames, and local paths removed. Don't attach raw saves or config bundles.

## Credits and licensing

Based on [Planet Crafter Dedicated Server by perara and its contributors](https://github.com/perara/planet-crafter-dedicated-server). Thanks to Miju Games for The Planet Crafter and to our beta testers for helping reproduce bugs and verify fixes. This is an unofficial community project, not affiliated with Miju Games or Valve.

Keep the upstream license and notices, provide matching corresponding source with the binary release, and label locally modified versions. Steamworks redistributables are handled separately under the applicable Valve terms.

## Maintainer release checks (remove from public quick start as appropriate)

- Native Windows x64: start on a clean Windows host, no WSL; pick a Steam library outside the system drive; load, join, save, stop and reload. Verify no console flashes and proper resize at different DPI.
- Linux x86_64: verify the chosen glibc floor, template extraction from owned game files, join, save/reload; test WSL separately if advertised.
- Verify extracted water-data fix and required QA test names against the actual resulting build. Keep game binaries, generated game data and user files out of the downloads.
- Ship two platform archives, checksums and the corresponding source. Do not list untested functionality as shipped.
- Release updates are manual for this beta: no updater may download stock PCDS. Exclude the upstream install script and verify that default launch and update controls do not replace the fork binary.

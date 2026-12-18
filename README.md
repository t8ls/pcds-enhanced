# PCDS Enhanced

**English** · [Deutsch](README.de.md) · [Français](README.fr.md) · [Windows Preview 7](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.7) · [Linux Preview 7](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.7) · [Test reports and questions](https://github.com/t8ls/pcds-enhanced/issues/9)

A community fork of [Planet Crafter Dedicated Server (PCDS)](https://github.com/perara/planet-crafter-dedicated-server) for running a shared world that stays available when the person who started it logs off. Our beta targets **The Planet Crafter 2.210** (Steam build **27444506**) and keeps players on the **unmodified Steam client**.

## Why this fork exists

We wanted friends to be able to drop back into the same world without waiting for one player to host the session. Once we played that way, we found the things that mattered most weren't new features. It was being able to trust that the algae would grow, the drones would deliver, the rover would land, and both players would see the same world. PCDS Enhanced focuses on those everyday co-op details and on making the server easier to run.

## What we've changed

| Area | What to look for in co-op |
| --- | --- |
| **Water and crops** | Corrected water-surface data on Prime, Skeo and Toxicity so an algae generator can produce harvestable algae instead of sitting at 100% with nothing to collect. |
| **Animals and vehicles** | Inserted animals appear promptly at shelters, movement updates for bred animals are forwarded to other players, and newly deployed rovers fall without needing a player to enter them first. |
| **Logistics and inventory** | Bulk transfers into filtered machines, including the genetic sequencer, respect item filters so rejected ingredients don't vanish into an inventory the player can't see. |
| **Building** | When joining habitat modules removes a paid door or window, the server refunds it rather than silently discarding it. |
| **Planet-specific rules** | Corrected server-side handling of DLC destinations and progression so a planet's rules don't accidentally get applied to a different world. |

These are server changes. The intent is to keep the planets, recipes, and normal progression recognizable. Host choices such as autosave and idle behavior belong in server settings, not in client patches.

## Existing worlds

Start with a **copy** of your vanilla save and keep the original as a backup. Use a separate server data folder; don't point the beta at the only copy of a world or share its writable save folder with the game. A save that opens in the beta isn't proof it can be moved back to vanilla after further play. We're still checking import and round-trip behavior and won't claim blanket save compatibility.

## Host a 2.210 beta server

Pick the package for the **machine that will host the server**. Players on either path use the normal Steam client with the matching game build.

| Path | Start here |
| --- | --- |
| **Windows x64, native portable ZIP** | [Windows Preview 7](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.7). Unpack into a writable folder and open `PCDS-Launcher.exe`. Select your local Steam game and a separate data folder, create a test world or import a JSON copy, then start and copy the invite code. No WSL, Docker or VM. |
| **Linux x86_64, native release** | [Linux Preview 7](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.7). Unpack on the Linux host and run `bash pcds-setup.sh`. Supports glibc 2.35+ and an optional system service. See the [Linux install and upgrade guide](INSTALL.md). |
| **Local development VM** | An optional workspace for developers and isolated tests, not an installation method and not included in either download. See [development and platform paths](docs/platforms-and-development.md). |

**Windows prerequisites:** Windows x64, .NET Framework 4.8, the Microsoft Visual C++ x64 runtime and your own Steam installation of the matching game. The ZIP contains no game files or Valve DLLs; the launcher explains how to obtain or select the compatible Steamworks loader locally. Windows Preview 7 is for foreground Steam co-op with localhost-only administration. It does not support third-party WASM plugins, Linux hot updates, or direct-IP joins. See the [Windows start guide](packaging/windows/START-HERE.de.txt) and [packaging notes](packaging/windows/README.md).

Start with a fresh test world before importing a copy. [Linux Preview 2](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.2) remains available for **TPC 2.208 / Steam build 27285103**.

In [test reports and questions](https://github.com/t8ls/pcds-enhanced/issues/9), include your platform, package version, Steam build and the first step that failed. Please remove invite codes and personal paths from logs. Success reports help too.

- [Release checklist](packaging/beta/RELEASE-CHECKLIST.md)
- [Original PCDS documentation](README.upstream.md) for architecture and reference. Its installer is for upstream PCDS, not this fork.

## Credits and license

Built on PCDS by **perara and its contributors**. Thanks to **Miju Games** for The Planet Crafter and to the players who helped reproduce and test multiplayer fixes. This is an unofficial community project, not affiliated with Miju Games or Valve.

See the [license and Steamworks exception](LICENSE) and [third-party notices](THIRD_PARTY_LICENSES).

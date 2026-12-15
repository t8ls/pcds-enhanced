# PCDS Enhanced

**English** · [Deutsch](README.de.md) · [Français](README.fr.md) · [Linux Preview 2](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.2) · [Test reports and questions](https://github.com/t8ls/pcds-enhanced/issues/9)

A community fork of [Planet Crafter Dedicated Server (PCDS)](https://github.com/perara/planet-crafter-dedicated-server) for running a shared world that stays available when the person who started it logs off. Our beta targets **The Planet Crafter 2.208** (Steam build **27285103**) and keeps players on the **unmodified Steam client**.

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

## Try the 2.208 beta

Want to try Linux? **Unpack → run `bash pcds-setup.sh` → join with Steam.** The [installation guide](INSTALL.md) covers an existing game folder, SteamCMD, save copies and an optional system service. [Download Linux Preview 2](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.2) and unpack it into a new directory.

Want to keep exploring the same world after the original host logs off? If you try Linux Preview 2, start with a fresh test world and tell us how far you get. Your players can use their normal Steam client.

| Test track | Status |
| --- | --- |
| **Linux x86_64** | [Preview 2](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.2) is built on **Ubuntu 22.04** and includes the setup assistant. The [old Preview 1](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.1) needs glibc 2.39+. |
| **T2 launch platform** | Crafts on the pad and launches automatically. Tested with oxygen rockets, a blocked pad and a server restart. |
| **Steam co-op** | The new package loaded an imported world as a system service and issued a Steam invite. A join/save/restart/rejoin on this exact build still needs a recorded end-to-end check. The host needs a local copy of The Planet Crafter **2.208** (Steam build **27285103**). |
| **Live water following** | Optional. The new installer reads the four missing water surfaces for Prime, Skeo and Toxicity from your local 2.208 game files; no extracted tables or server settings are bundled. |
| **Native Windows x64** | Portable ZIP in development; no download yet. |

In [test reports and questions](https://github.com/t8ls/pcds-enhanced/issues/9), include your distribution, the package build ID and the first step that failed. Success reports help too.

- [Installation and test steps](INSTALL.md)
- [Release checklist](packaging/beta/RELEASE-CHECKLIST.md)
- [Original PCDS documentation](README.upstream.md) for architecture and reference. Its installer is for upstream PCDS, not this fork.

## Credits and license

Built on PCDS by **perara and its contributors**. Thanks to **Miju Games** for The Planet Crafter and to the players who helped reproduce and test multiplayer fixes. This is an unofficial community project, not affiliated with Miju Games or Valve.

See the [license and Steamworks exception](LICENSE) and [third-party notices](THIRD_PARTY_LICENSES).

# Install the Linux preview · The Planet Crafter 2.208

[Deutsch](INSTALL.de.md) · [README](README.md) · [Test feedback](https://github.com/t8ls/pcds-enhanced/issues/9)

## Play in three steps

1. **Unpack the Linux ZIP on the host.** Use the package containing the setup assistant. Unpack it as your normal server user in a new directory. It is for Linux x86_64; executable startup was verified on Ubuntu 22.04. The matching source archive is for rebuilding. The older public preview still requires glibc 2.39 and does not have the setup assistant.
2. **Run `bash pcds-setup.sh` in the extracted directory.** Choose existing game files or optionally download them with SteamCMD. Then make a new world or take a copy of an exported JSON save. For a first test, pick **start in the terminal**. The DLC menu is for DLCs you own.
3. **Join with the normal Steam client.** The code is in the Linux terminal. To save and stop, press **Ctrl+C** and wait for the prompt. Run `bash pcds-setup.sh run` to open the same world again. An anonymous game server gets a fresh invite code at restart.

**Game files on the host:** Use The Planet Crafter **2.208, Steam Build 27285103**, not the development branch. Choose the directory containing `Planet Crafter_Data`; use Tab to complete paths. SteamCMD needs a game-owning account for downloads, and prompts interactively for the password and Steam Guard. Do not put credentials in the script. SteamCMD may manage its login session locally. Downloading the game and later hosting a Steam session anonymously are separate. The package does not include game files.

**Water surfaces:** Setup reads and checks the four missing surfaces on Prime, Skeo and Toxicity from your own game files before creating the test world. There is no separate algae patch for a fresh Preview 2 installation. If the check fails, setup does not create or replace a world.

**Saves:** The assistant validates and copies the selected JSON; the original is untouched. Separate server rules are not imported. To change DLC selection later, stop the world and run `bash pcds-setup.sh dlc`. Use a new world for a first test. Being able to import a save does not establish that it can be moved back to unmodified hosting.

## Optional: run as a system service

The terminal route needs no sudo or systemd user bus. Closing SSH can stop a foreground server. For unattended operation choose **prepare a system service** in the assistant. A separate administrator installs it once; the game process still runs as the normal server account.

For example, with `steam` and `/home/steam/pcds`, run this **as root** from the directory with the verified installer:

```bash
install -m 700 ./pcds-install-service.sh /root/pcds-install-service.sh
/root/pcds-install-service.sh steam /home/steam/pcds
```

Only the installer goes in the administrator's home, so the game account cannot replace a script being executed as root. If you have a separate sudo-capable administrator, you can instead put the installer in its own protected directory and run `sudo bash ./pcds-install-service.sh steam /home/steam/pcds` there. The server account does not get sudo. No user bus, lingering or auto-update timer is required.

The installer enables boot startup without starting immediately. Stop any foreground instance with **Ctrl+C** first; then, as an administrator:

```bash
systemctl start pcds-enhanced-steam.service
journalctl -u pcds-enhanced-steam.service -b -g 'invite code' -n 1 --no-pager
```

The second command shows the last invite log line. After a restart, wait for a fresh entry before using its code. Run system commands with sudo from the separate administrator account if needed.

## If you get stuck

| What you see | What to do |
| --- | --- |
| Package checksum mismatch | Unpack the matching full ZIP into a new folder. The older public preview and the new setup assistant are not interchangeable. |
| `read-game: No such file or directory` | Select the directory containing `Planet Crafter_Data` **on the Linux host**, not a Windows drive path. |
| SteamCMD: `Missing configuration` or `No subscription` | App ID **1284190** is not build **27285103**. The game files were not available to the anonymous downloader in testing. Use existing files or an interactive login on an account that owns the game. |
| `dlopen failed … steamclient.so` | If `SteamAPI_Init(): Loaded … OK` and an invite follow, the fallback worked. Otherwise the server user needs the Linux x64 Steam runtime `steamclient.so` next to `pcds` or under `~/.steam/sdk64/`. This is separate from the package helper's `libsteam_api.so`. |
| Service exits with status 75 | Another process is still using the same world. Stop it cleanly and retry; do not delete the lock file. |
| No systemd user bus | The system service above does not need one. Run in the terminal or use the separate admin setup. |
| Nothing happens when opening `web/index.html` | It is the interface for PCDS's admin API, which this setup leaves off. The HTML alone does not manage a server. Do not expose the admin endpoint publicly. |

Success reports are welcome in the [feedback issue](https://github.com/t8ls/pcds-enhanced/issues/9). Include your distro, package build and last successful step, not login details, invite codes or saves.

## Earlier public preview

If you already use [v0.9.0-preview.1](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.1), keep it in its own folder. It needs glibc 2.39+ and uses the manual path: verify its checksums, unpack, then run `bash prepare-steam-api.sh`. Its CLI lists `read-game`, `new-save` and `serve` in `./pcds --help`. Don’t combine its executable with the new setup assistant.

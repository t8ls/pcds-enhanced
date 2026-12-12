# Installation

**English** · [Deutsch](INSTALL.de.md) · [Project README](README.md)

## Linux x86_64: early 2.208 test build

**Requires:** glibc 2.39+ (Ubuntu 24.04 is one example), Bash, curl, tar and coreutils. To run a world, the host also needs a local copy of The Planet Crafter **2.208, Steam build 27285103**. No root, Docker or system service is needed for this foreground test.

1. **Download and check.** Save the Linux binary tarball and `SHA256SUMS` from the [2.208 preview](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.1) in the same folder. Run these commands in that folder, and stop if a check fails.

```bash
sha256sum --ignore-missing -c SHA256SUMS && tar -xzf pcds-enhanced-2208-linux-x86_64-preview-7742958.tar.gz
cd pcds-enhanced-2208-linux-x86_64-preview-7742958
bash ./prepare-steam-api.sh && ./pcds --version
```

   The helper installs the pinned Steamworks library next to the executable after checking its hash. The archive includes `START-HERE.md` for offline use.

2. **Create a disposable test world.** Set `game` to the folder containing your copy of the game. Stop if extraction fails or reports a different game version.

```bash
game="/path/to/The Planet Crafter"
testdir="$(mktemp -d "$PWD/pcds-test.XXXXXXXX")"
export PCDS_HOME="$testdir"
./pcds read-game "$game" "$testdir/tables" &&
  ./pcds new-save "$testdir/world.json" "$testdir/tables"
```

3. **Start locally.** Keep Steam and the admin interface off for the first run. Stop with Ctrl+C, wait for the process to exit and run the same command with the same test directory to check reload.

```bash
PCDS_STEAM=off PCDS_LISTEN=127.0.0.1:7777 PCDS_ADMIN=off \
  ./pcds serve "$testdir/tables" "$testdir/world.json"
```

**Keep existing saves separate.** Don't point this build at your only copy of a world or your Steam save directory. A successful load doesn't establish that a modified save can return to vanilla.

### What to report

For a separate Steam test, enable `PCDS_STEAM=on` if the host already has Steam's Linux `steamclient.so`. Report these separately: world start, invite code issued, stock 2.208 client joined, and a recognizable change survived save, restart and rejoin. Include distro, glibc version and a sanitized error. Don't share invite codes, tokens, private paths or raw saves.

## Windows x64

The native portable ZIP is in preparation. This Linux archive does not run natively on Windows; it is not the Windows release. The installation steps for Windows will be added after the packaged start is tested.

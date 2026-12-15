# Linux preview preparation · 2.208

This directory contains the installer scripts shipped with the Linux preview.
The game binary and the scripts are versioned separately: the executable still
reports upstream version 0.8.10. The executable was built from exact source
b8ea0605242a3e56b5679ff78172b5af01d9aee8. Do not mix it with the older preview.

## Verified

- Exact Linux x86_64 executable starts in Ubuntu 22.04 userspace.
- SteamCMD acquired App 1284190 on the gameserver with a licensed interactive
  login and produced Steam Build 27285103. Anonymous downloading did not work.
- The checked package imported a copy of a late-game save and started it both
  in the terminal and as a system-level systemd service under the normal server
  user. Steam issued an invite in both modes. Initial steamclient.so lookup
  warning followed by a successful Steam runtime load was not a startup error.
- Same-world lock refused a second instance, then the service started after
  the foreground process exited. The installer enables boot start, but does
  not start or replace an existing unit by default.
- Early preview 7742958 has separate successful evidence for Steam join.
  Do not attribute that evidence to this executable.

## Still open

Record a stock client joining the exact package, a recognizable change,
graceful stop, reboot or restart, and rejoin using the new invite with that
change intact. Keep this scoped to a disposable world. No verified Windows
download or promise of vanilla save round-trip. Boot enablement is verified;
a machine reboot was not observed.

Before publishing, keep the old preview tag unchanged. Supply the precise
game target, server source and package checksum separately from the release
label. Do not mark the preview as latest stable. Link directly to the new tag
once it is published. Only the server program and scripts ship; no Steam
runtime redistributables, original game files, extracted tables, saves or
credentials. Do not bundle the upstream updater or enable its release feed.

## Stage without publishing

From the repository root, run `python3 packaging/beta/linux/package-preview.py
/path/to/verified-jammy.zip /path/to/new-stage`. The input is the private
hash-pinned Ubuntu 22.04 build checkpoint, not a GitHub preview download. This
stages the launch ZIP, matching source tarball and SHA256SUMS as separate
files. The source tarball pins the exact binary source; the shell scripts
are also included as source in the ZIP and live in this directory.

# Platform paths and development

The server host and the players are separate. Both preview packages target The
Planet Crafter 2.210, Steam build 27444506. Players use their unmodified Steam game.
You do not need three installations.

| Path | Who it is for | What runs |
| --- | --- | --- |
| [Native Linux release](../INSTALL.md) | People hosting on Linux x86_64 | Linux executable, setup shell script, optional systemd service. Linux Preview 4 and its upgrade instructions are unchanged. |
| [Native Windows x64 portable ZIP](../packaging/windows/START-HERE.de.txt) | People hosting directly on Windows | WinForms launcher and native MSVC runtime, no WSL, Docker, Local Dev VM or Windows service. See the [build and package recipe](../packaging/windows/README.md). |
| Local development VM | Contributors testing changes in isolation | An optional disposable Linux guest for Linux service and packaging experiments. Not a release artifact or requirement; not used to run the Windows preview. |

## Development and validation

Use a disposable checkout and a separate writable state folder per test. Use a
fresh test world or a copy of your own game save. Files read from the Steam game,
extracted tables, save files, Steam DLLs, invite codes, Steam IDs, and logs with
local paths stay out of Git and release archives. See [contributing](../CONTRIBUTING.md)
and [testing](testing.md).

On a native Windows x64 host, build with the locked MSVC recipe. Validate the
exact distributable in a new writable directory, using paths with spaces and
privately supplied game and Steamworks files:

1. Extract tables from the matching local game installation.
2. Create or import a copy of a world, start it, save it, and stop it normally.
3. Reopen the same state and verify the saved world persists. Verify a Steam join
   and rejoin with the unmodified client for the exact packaged binaries.
4. Confirm the package and corresponding source checksums and inspect the package
   contents. Keep third-party plugins out of the Windows preview and the admin
   endpoint on loopback.

Linux changes still require the Linux setup/service and regression gates; a Windows
pass does not replace them. Development-VM instructions are not player setup instructions.

## Moving a save from Linux to Windows

Keep the original data intact. If Linux left a newer `<save>.snapshot` recovery
file, recover the world on compatible Linux, save, and stop it normally first.
Then import a copy of the regular JSON into a fresh Windows state folder. Never
rename or delete a snapshot to force the import. Do not copy the whole Linux
installation or its plugin directory into the Windows state folder.

# PCDS Enhanced · Windows launcher 0.9.2.6 Beta 6

The package includes the 0.9.2.6 Beta 6 server for Steam build 27444506 (2.210). Keep an independent backup of any world you value. Test with disposable copies before using the transfer tools. In a local test with two saved players, the game reset the host ID to zero. The server then reassigned the host role. Use disposable copies for round trips. Steam Cloud and live co-op remain unverified.

## Auto-crafter range

Stop the server, choose **Server settings → Auto-crafter range** (1–10) and apply.
The multiplier covers all worlds in the selected data folder on the next start.
At 2×, auto-crafters and Incubator T2 reach 40 m and launch platform T2 reaches 30 m.
The client circle keeps its original size. Apply 1× before going back to an older server
to remove `crafting.autoCrafterRange` from the saved rules.

## First start

Open PCDS-Launcher.exe in a writable directory. The public Windows ZIP uses %LOCALAPPDATA%\PCDS-Enhanced\2.210 by default. If you add portable.flag, the initial data folder is Data beside the launcher. Keep it separate from Steam and from local game saves. The launcher supports one active world per server. The game path and data folder must be reselected after exiting if you use other paths. The original Windows prerequisites still apply.

## Language packs

English, German, French, Spanish, Brazilian Portuguese, Polish, Russian, Italian, Turkish, Japanese, Korean, Simplified Chinese and Traditional Chinese.

English is the default. Changing the language updates the open window immediately, even while the server is running. The selected tab, world and unapplied edits stay in place. The choice is stored in language.txt next to the executable. Server output, native dialogs, OS exceptions, proper names and game data keep their original language.

The executable contains the 13 interface languages in the installed game version 2.210 (en, de, fr, ru, es, pt-BR, pl, it, tr, zh-CN, zh-TW, ja and ko). On startup it also reads UTF-8 JSON files from Languages beside the executable. Use a short language tag as filename. Copy Languages/en.json to Languages/sv.json, set name to Svenska, translate values and keep keys intact. Partial packs are supported.

~~~json
{"name":"Svenska","start":"Starta","stop":"Spara och stoppa"}
~~~

Open the language list to rescan files and refresh translations. Missing or blank keys fall back to English for a new language. A pack matching a built-in language overrides its supplied strings. Malformed files are skipped. Maximum file size is 512 KiB. Only use trusted translations since they include confirmation dialogs. To reset, remove language.txt while the launcher is closed.

## Worlds and checkpoints

1. Stop the server and close the game. Wait until Steam Cloud has finished. The launcher cannot verify cloud synchronization.
2. In Worlds select the target server world. Use on next start persists the startup choice. The manager acts on the selected world even when another startup world is configured.
3. Choose Advanced world manager. Manual checkpoints are kept in checkpoints beside each world. Automatic backups come from backups. Manual checkpoints and local-recovery copies are never pruned by the launcher.
4. Load as new world creates a branch and selects it for next start. Loading into the selected world creates a checkpoint of its old state first. Restoring a checkpoint does not change server rules, DLC selections or the startup world.
5. The local list reads regular JSON files in %USERPROFILE%\AppData\LocalLow\MijuGames\Planet Crafter, excluding Backup.json and Backup-* files. Use Import JSON copy for another folder. Select a file explicitly.

## Local play and return

Export a new local copy first. A generated Survival-PCDS file keeps the original internal world name. Check filename and date, especially with duplicate names. Launch the original game, play the exported copy, save, exit and wait for Steam Cloud. Reopen the same server world and select the exported file. Sync back only when the launcher recognizes the transfer, the server has not changed and the save seed matches.

A link in transfers records paths and the last shared SHA-256. A changed path requires a new import. If both sides have changed, import as a new world and compare. This is a whole-file transfer, with no merging of inventories or player identities. The automatic return of server-specific data to vanilla is unverified. A successful copy only proves file integrity and basic structural checks.

Only use Replace selected local save after reviewing both paths. This can replace an unrelated world. A recovery copy in local-recovery beside the selected server world is created and verified before replacement. Recover local backup as copy creates a new local file. If saving the link fails after a successful copy, check the destination and backup before retrying. Do not edit files concurrently. A .snapshot companion blocks transfers.

## Build and verification

Run build-launcher.ps1 with -OutDirectory pointing at a separate writable build directory. Test-Launcher.ps1 -Work <test-directory> compiles a separate test executable with simulated confirmation answers. Optional -Samples accepts regular game save paths for read-only inspection using temporary copies. Neither executable contains the game or Valve libraries.

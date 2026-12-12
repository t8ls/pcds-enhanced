# Release and build naming

Keep three identifiers separate: **our version**, **the tested game build**, and **the exact server build**.

| Identifier | Example | Where to show it |
| --- | --- | --- |
| PCDS Enhanced release version | `0.9.0-beta.1` | Git tag `v0.9.0-beta.1`, release title, package name and server version output |
| The Planet Crafter compatibility | `2.208`, Steam Build ID `27285103` (app `1284190`) | Annotated tag message, release title, package name and compatibility notes |
| PCDS Enhanced build reference | `g<short-commit>` and the full source commit | Package name, build manifest and test reports |

Examples for a future release, not a compatibility claim:

- **Title:** `PCDS Enhanced v0.9.0-beta.1 — The Planet Crafter 2.208 (Steam build 27285103)`.
- **Linux:** `pcds-enhanced-v0.9.0-beta.1-tpc2.208-steam27285103-g<short-commit>-linux-x86_64.tar.gz`.
- **Windows:** `pcds-enhanced-v0.9.0-beta.1-tpc2.208-steam27285103-g<short-commit>-windows-x64.zip`.

Use at least twelve Git hex digits for a new build name. Put the full commit, fork version, platform and explicitly tested game version / Steam Build ID pairs into `BUILD-INFO.json`. Ship matching source and archive checksums. Label a target as unverified until the exact package was tested. If more than one game build is verified, use the primary one in the filename and list the verified pairs in the manifest and notes.

- The Git tag identifies **our** release and must point to the source actually used to build the packages. Don't put the game's version in the Git tag or relabel an executable still reporting the upstream version.
- Give newly distributed package bytes a new fork version or prerelease increment; never move a distributed tag or reuse an asset filename for different bytes. A Steam update changes the compatibility target, not the meaning of our version.
- Use commit permalinks for docs-only edits. An exceptional internal checkpoint can use `checkpoint/YYYYMMDD-<short-commit>`, not a release-style tag.
- Ask testers for the package filename or server source commit, game Steam Build ID and platform. The filename identifies the intended build; SHA-256 identifies the exact download.
- Keep the published `v0.9.0-preview.1` tag fixed. The previous mixed-format docs-only tag was superseded by a clearly named checkpoint; it never had a download. For the early Linux binary, use the matching `7742958` source asset; the current preview tag points to a later docs snapshot. New releases must not repeat that mismatch.

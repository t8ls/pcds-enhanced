# Release preparation: Planet Crafter 2.208 / Steam 27285103

Source-and-documentation checkpoint, not a finished release.

- [ ] Apply [version and build naming](VERSIONING.md): matching executable, release tag, asset name, compatibility list and checksums.

- [x] Linux internal compile and archive smoke on source 7742958: checksum, version startup, and fail-closed update commands. The compiled executable needs GLIBC_2.39; bundled Steamworks library needs GLIBC_2.14. The environment is not the proposed minimum.
- [x] Cloud regression run on 7742958: 903 unit and 54 integration test entries reported passing; 37 ignored, 2 environment-specific exclusions. Tests that return early without owned-game data are not game acceptance.
- [ ] Build portable Linux archive in the chosen older userspace, inspect all shipped ELF GLIBC version requirements, then start exact unpacked archive on the proposed minimum host. Verify native, VM and WSL paths separately where advertised.
- [ ] Complete native MSVC Windows build (no WSL fallback), GUI launcher and clean-user portable ZIP startup. Verify non-default Steam library and fallback, no flash from the launcher or helpers, and resize/DPI.
- [ ] Verify save/reload and NTFS locked-save failure (no false success or damage to old bytes). Test last-player save-and-pause separately if exposed.
- [ ] Generate game data locally from a matching owned 2.208 installation. Verify the water fixes on Prime, Skeo and Toxicity. Do not distribute original game files, extracted tables, credentials, or saves.
- [ ] Separate direct-network smoke, Steam invite issuance with no host player login, and a real outside-network stock-client join/save/rejoin. Do not call direct-IP selftest a Steam join.
- [ ] Check that the exact packages do not ship the original installer or default to a stock release feed. Ship matching source and license notices and verify redistribution terms for the exact Steamworks runtime files.
- [ ] Confirm package contents, installed sizes, checksums, release notes, credits and publication destination before uploading anything.

Gameplay experiments are tracked separately in TODO-GAMEPLAY.md and do not belong in the release promises.

# Windows x64 preview packaging
The public preview is a native WinForms launcher and native MSVC server.
No Docker, WSL, VM, service, game files, player data or Valve DLLs are distributed.

## Build the launcher
From the release source tree on Windows with .NET Framework 4.8:
```powershell
powershell -NoProfile -File .\packaging\windows\build-launcher.ps1
```
The WinExe launcher's compilation command is recorded in that script.
Compiler/build identity can affect the hash; verify shipped bytes against BUILD-INFO.json.

## Build the server
Use Rust 1.100.1 for x86_64-pc-windows-msvc with the Visual Studio 2022
x64 native tools (MSVC 14.44.35207 used for the preview). Change to
`server` and use the exact locked dependency set (`cargo fetch --locked` if
not cached). The preview uses the optimized release profile, not a performance benchmark,
and dynamically links the separately available x64 Visual C++ runtime.
The release BUILD-INFO.json records the actual command, source commit,
path-remapping/Rust flags if any, and exact executable hashes.

From the **Visual Studio 2022 x64 Native Tools** prompt, with the pinned
Rust toolchain installed, the source also includes the same build recipe:

```powershell
powershell -NoProfile -File .\packaging\windows\build-runtime.ps1 -OutputDirectory ..\pcds-win-build -Offline
```

Remove `-Offline` if the lockfile dependencies are not yet cached. The recipe strips
debug symbols, does not generate release debug information, remaps absolute source,
Cargo/rustup and target paths, and passes `/Brepro` to the MSVC linker. After building,
scan the executable for personal paths before packaging and verify the resulting
SHA-256 independently. Do not distribute debug files, Steamworks files from
Cargo's output, or the entire Cargo target directory.

## Package
Run `package-win.ps1` with the exact source commit that contains these
files, verified launcher and runtime binaries, and the published
prerelease tag. It verifies both SHA-256 values, creates a Windows bundle
and a matching source archive (including this Launcher.cs, scripts and
Cargo.lock), and emits SHA256SUMS. The intended GitHub attachment is the
ZIP whose filename contains `windows-x64`, not GitHub's automatic source ZIP.

WASM plugins are not supported in this preview. No compatibility or
permission to redistribute Valve files is implied by the local extraction
instructions. License texts and third-party notices must remain in both
the source and binary distributions.

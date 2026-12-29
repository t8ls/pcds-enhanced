[CmdletBinding()]
param (
    [Parameter(Mandatory)] [string] $OutputDirectory,
    [switch] $Offline,
    [ValidateRange(1,256)] [int] $Jobs = 2
)
$ErrorActionPreference = 'Stop'
if ($env:VSCMD_ARG_TGT_ARCH -ne 'x64' -or -not (Get-Command link.exe -ErrorAction SilentlyContinue)) {
    throw 'Run this script in the Visual Studio 2022 x64 Native Tools prompt.'
}
$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../..')).Path
$checkTables = $env:PCDS_TEST_DATA -and $env:PCDS_TEST_DATA -ne 'none'
if ($checkTables) {
    $env:PCDS_TEST_DATA = (Resolve-Path -LiteralPath $env:PCDS_TEST_DATA -ErrorAction Stop).Path
}
$path = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory)
if (Test-Path -LiteralPath $path) { throw 'Choose a fresh output directory.' }
if ($path.StartsWith($root.TrimEnd('\') + '\', [StringComparison]::OrdinalIgnoreCase)) {
    throw 'Place the build output outside the source tree.'
}
New-Item -ItemType Directory -Path $path | Out-Null
$targetDir = Join-Path $path 'target'
$cargoHome = if($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
$rustupHome = if($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { Join-Path $env:USERPROFILE '.rustup' }
$cargoHome = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($cargoHome)
$rustupHome = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($rustupHome)

$env:RUSTUP_TOOLCHAIN = '1.100.1-x86_64-pc-windows-msvc'
$env:CARGO_TARGET_DIR = $targetDir
$env:CARGO_PROFILE_RELEASE_DEBUG = '0'
$env:CARGO_PROFILE_RELEASE_STRIP = 'symbols'
$env:CARGO_PROFILE_RELEASE_INCREMENTAL = 'false'
$env:RUSTFLAGS = $null
$remaps = [ordered]@{}
$remaps[$root] = '/pcds-source'
$remaps[$cargoHome] = '/cargo'
$remaps[$rustupHome] = '/rustup'
$remaps[$targetDir] = '/pcds-target'
$flags = foreach($item in $remaps.GetEnumerator()) {
    foreach($spelling in @($item.Key, $item.Key.Replace('\','/'))) { "--remap-path-prefix=$spelling=$($item.Value)" }
}
$env:CARGO_ENCODED_RUSTFLAGS = (@($flags) + @('-C', 'link-arg=/Brepro')) -join [char]31

$args = @('build','--locked','--release','--target','x86_64-pc-windows-msvc','-j',"$Jobs",'--bin','pcds')
if ($Offline) { $args += '--offline' }
Push-Location -LiteralPath (Join-Path $root 'server')
try {
    & rustc -Vv
    if ($LASTEXITCODE -ne 0) { throw 'Could not verify pinned Rust toolchain.' }
    & cargo @args
    if ($LASTEXITCODE -ne 0) { throw "Native build failed (exit $LASTEXITCODE)." }
    if ($checkTables) {
        $checkArgs = @('--target','x86_64-pc-windows-msvc','-j',"$Jobs")
        if ($Offline) { $checkArgs += '--offline' }
        & python (Join-Path $root 'scripts/check-game-regressions.py') @checkArgs
        if ($LASTEXITCODE -ne 0) { throw 'Snapshot or wreck regression check failed.' }
    } else {
        Write-Host 'Game regressions skipped (set PCDS_TEST_DATA to a local table export).'
    }
    $binary = Join-Path $targetDir 'x86_64-pc-windows-msvc/release/pcds.exe'
    Get-FileHash -Algorithm SHA256 -LiteralPath $binary
    Write-Host 'Do not package the build output directory: only the verified executable belongs in the ZIP.'
} finally {
    Pop-Location
}

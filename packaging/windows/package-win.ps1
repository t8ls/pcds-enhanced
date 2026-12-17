
param(
 [Parameter(Mandatory=$true)][string]$RuntimeExe,
 [Parameter(Mandatory=$true)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$RuntimeSha256,
 [Parameter(Mandatory=$true)][string]$LauncherExe,
 [Parameter(Mandatory=$true)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$LauncherSha256,
 [Parameter(Mandatory=$true)][string]$SourceRepo,
 [Parameter(Mandatory=$true)][ValidatePattern('^[0-9a-f]{40}$')][string]$SourceCommit,
 [Parameter(Mandatory=$true)][ValidatePattern('^[a-f0-9]{40}$')][string]$RuntimeSourceCommit,
 [Parameter(Mandatory=$true)][ValidatePattern('^v[0-9]+\.[0-9]+\.[0-9]+-[a-zA-Z0-9.-]+$')][string]$Tag,
 [Parameter(Mandatory=$true)][ValidateNotNullOrEmpty()][string]$RuntimeBuildRecipe,
 [Parameter(Mandatory=$true)][string]$OutputDirectory
)
$ErrorActionPreference='Stop'
function CheckHash($Path,$Hash) {
 if((Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash -ne $Hash){throw "SHA256 mismatch: $(Split-Path -Leaf $Path)"}
}
function CheckReleaseBinary($Path) {
 $buf=[IO.File]::ReadAllBytes($Path)
 foreach($encoding in ([Text.Encoding]::ASCII),([Text.Encoding]::Unicode)){
  if($encoding.GetString($buf) -match '(?i)[a-z]:[\\/](Users[\\/]|PlanetCrafterServer[\\/])'){
   throw "Private build path or marker in $(Split-Path -Leaf $Path). Rebuild and re-test without private paths."
  }
 }
}
CheckHash $RuntimeExe $RuntimeSha256
CheckHash $LauncherExe $LauncherSha256
CheckReleaseBinary $RuntimeExe
CheckReleaseBinary $LauncherExe
$head=git -C $SourceRepo rev-parse "$SourceCommit^{commit}"
if($LASTEXITCODE -or $head -ne $SourceCommit){throw 'Missing source commit.'}
git -C $SourceRepo merge-base --is-ancestor $RuntimeSourceCommit $SourceCommit
if($LASTEXITCODE){throw 'Runtime source is not in this published commit ancestry.'}
$tagged=git -C $SourceRepo rev-parse --verify "refs/tags/$Tag^{commit}"
if($LASTEXITCODE -or $tagged -ne $SourceCommit){throw 'The prerelease tag does not resolve to the matching source commit.'}
$sourceDifferences=git -C $SourceRepo diff --name-only $RuntimeSourceCommit $SourceCommit -- server .cargo ':(exclude)server/layers.txt'
if($LASTEXITCODE -or $sourceDifferences){throw 'Published server sources diverge from built runtime sources.'}
if(Test-Path -LiteralPath $OutputDirectory){throw 'Output directory must not exist.'}
$version=$Tag.Substring(1)
$base="pcds-enhanced-$version-windows-x64-tpc2.210-steam27444506"
$d=(New-Item -ItemType Directory -Path $OutputDirectory).FullName
$stage=(New-Item -ItemType Directory -Path (Join-Path $d 'package-staging')).FullName
Copy-Item -LiteralPath $RuntimeExe "$stage\pcds.exe"
Copy-Item -LiteralPath $LauncherExe "$stage\PCDS-Launcher.exe"
CheckHash "$stage\pcds.exe" $RuntimeSha256
CheckHash "$stage\PCDS-Launcher.exe" $LauncherSha256
$sourceArchive="$d\$base-source.zip"
git -C $SourceRepo archive --format=zip --prefix="$base-source/" --output="$sourceArchive" $SourceCommit
if($LASTEXITCODE){throw 'Source archive failed.'}
Add-Type -AssemblyName System.IO.Compression.FileSystem
$src=[IO.Compression.ZipFile]::OpenRead($sourceArchive)
try {
 foreach($name in 'LICENSE','THIRD_PARTY_LICENSES','START-HERE.de.txt','STEAMWORKS-LOKAL.de.md') {
  $member=if($name -in @('LICENSE','THIRD_PARTY_LICENSES')){$name}else{"packaging/windows/$name"}
  $entry=$src.GetEntry("$base-source/$member")
  if(!$entry){throw "Missing source member $member"}
  [IO.Compression.ZipFileExtensions]::ExtractToFile($entry,"$stage\$name")
 }
 foreach($name in 'Launcher.cs','build-launcher.ps1','README.md','package-win.ps1','..\..\server\Cargo.lock') {
  $member=if($name -like '*Cargo.lock'){'server/Cargo.lock'}else{"packaging/windows/$name"}
  if(!$src.GetEntry("$base-source/$member")){throw "Missing corresponding source: $member"}
 }
} finally {$src.Dispose()}
$meta=@{
  version=$version; channel='public prerelease'; game='2.210';steam_app=1284190;steam_build=27444506;
  source_commit=$SourceCommit; runtime_source_commit=$RuntimeSourceCommit;
  platform='x86_64-pc-windows-msvc'; rust_profile='release';runtime_build_recipe=$RuntimeBuildRecipe;
  runtime_sha256=$RuntimeSha256.ToLowerInvariant();launcher_sha256=$LauncherSha256.ToLowerInvariant();
  windows_prerequisites=@('.NET Framework 4.8','Microsoft Visual C++ x64 runtime','owned The Planet Crafter Steam game for exact build');
  wasm_plugins_supported=$false;
  bundled_proprietary_libraries=$false;
  steamworks_crate_url='https://static.crates.io/crates/steamworks-sys/steamworks-sys-0.13.0.crate';
  steamworks_crate_sha256='ae139f051204a4af015d4f0ed3a1f7a51020d03a44c7cf249168c543d88131e9';
  local_only_steam_api_sha256='eb17909a76668cf9ae0b92a618a34a50f6c73d3a6787cb4dd8ce36a8b10bfb75';
  matching_source_archive="$base-source.zip"
}
$meta | ConvertTo-Json | Set-Content -LiteralPath "$stage\BUILD-INFO.json" -Encoding utf8
Compress-Archive -Path "$stage\*" -DestinationPath "$d\$base.zip" -CompressionLevel Optimal
$bin=[IO.Compression.ZipFile]::OpenRead("$d\$base.zip")
try {
 $expected=@('BUILD-INFO.json','LICENSE','THIRD_PARTY_LICENSES','START-HERE.de.txt','STEAMWORKS-LOKAL.de.md','pcds.exe','PCDS-Launcher.exe')
 if(Compare-Object @($bin.Entries | ForEach-Object FullName | Sort-Object) @($expected | Sort-Object)){throw 'Unexpected Windows ZIP members.'}
 foreach($n in 'pcds.exe','PCDS-Launcher.exe'){
  $stream=$bin.GetEntry($n).Open();$sha=[Security.Cryptography.SHA256]::Create()
  try{$hash=[BitConverter]::ToString($sha.ComputeHash($stream)).Replace('-','')}
  finally{$sha.Dispose();$stream.Dispose()}
  if($hash -ne $(if($n -eq 'pcds.exe'){$RuntimeSha256}else{$LauncherSha256})){throw "Archived executable SHA mismatch ($n)."}
 }
} finally {$bin.Dispose()}
foreach($name in @("$base.zip","$base-source.zip")){
 $hash=(Get-FileHash -LiteralPath "$d\$name").Hash.ToLowerInvariant()
 "$hash  $name" | Add-Content -LiteralPath "$d\SHA256SUMS" -Encoding ascii
}
Get-ChildItem -LiteralPath $d -File | Select-Object Name,Length

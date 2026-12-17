
param([string]$OutDirectory=(Join-Path $PSScriptRoot 'out'))
$ErrorActionPreference='Stop'
$compiler=Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
if(!(Test-Path -LiteralPath $compiler)){throw 'Windows .NET Framework 4.8 x64 compiler not found.'}
New-Item -ItemType Directory -Force -Path $OutDirectory | Out-Null
$out=[IO.Path]::GetFullPath((Join-Path $OutDirectory 'PCDS-Launcher.exe'))
& $compiler /nologo /target:winexe /platform:x64 /optimize+ /r:System.Web.Extensions.dll "/out:$out" (Join-Path $PSScriptRoot 'Launcher.cs')
if($LASTEXITCODE){throw 'Launcher build failed.'}
Get-FileHash -LiteralPath $out -Algorithm SHA256

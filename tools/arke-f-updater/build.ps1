param([string]$Destination = 'Release')
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot\..\..").Path
$outDir = Join-Path $root $Destination
New-Item -ItemType Directory -Force $outDir | Out-Null
& "$env:windir\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:winexe /platform:x64 /optimize+ /codepage:65001 /reference:System.IO.Compression.dll "/win32icon:$root\crates\app\assets\brand\arke.ico" "/out:$outDir\Arke-F-Updater.exe" "$PSScriptRoot\Engine.cs" "$PSScriptRoot\Window.cs"
if ($LASTEXITCODE) { throw 'Updater build failed' }

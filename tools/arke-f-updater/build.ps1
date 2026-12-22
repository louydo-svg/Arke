$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot\..\..").Path
$patch = Join-Path $root ("target\updater-" + [guid]::NewGuid().ToString("N") + ".patch")
try {
    New-Item -ItemType Directory -Force "$root\target" | Out-Null
    git -C $root diff --binary --full-index --output=$patch 06c1ea9fddf591f1c44345c741b1f3002e8a59bf c8a00a209750e3af7148173b6e0f3622f39c62ce
    if ($LASTEXITCODE) { throw 'Cannot recreate the favorites patch' }
    if ((Get-FileHash $patch).Hash -ne '446DDE5C736E965241BA6E4F2E184A8EECFC398A2B88FC60D9EBB9454FF14AF6') {
        throw 'Review the patch and update its pinned hash before rebuilding.'
    }
    New-Item -ItemType Directory -Force "$root\Release" | Out-Null
    & "$env:windir\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:winexe /platform:x64 /optimize+ /codepage:65001 "/win32icon:$root\crates\app\assets\brand\arke.ico" "/resource:$patch,favorites.patch" "/out:$root\Release\Arke-F-Updater.exe" "$PSScriptRoot\Engine.cs" "$PSScriptRoot\Window.cs"
    if ($LASTEXITCODE) { throw 'Updater build failed' }
} finally {
    if (Test-Path -LiteralPath $patch) { Remove-Item -LiteralPath $patch }
}

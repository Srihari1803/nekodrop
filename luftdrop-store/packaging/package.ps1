# Build an unsigned Store-submission package. The Store signs it after certification.
param([string]$Version = '1.0.0.0')
$ErrorActionPreference = 'Stop'
if ($Version -notmatch '^\d+\.\d+\.\d+\.0$') { throw 'MSIX version must have four parts and end in .0.' }
$root = Split-Path -Parent $PSScriptRoot
$stage = Join-Path $root 'target\msix-stage'
$out = Join-Path $root 'target\store'
$binary = Join-Path $root 'target\release\luftdrop.exe'
if (!(Test-Path $binary)) { throw "Release executable missing: $binary" }
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force $stage, $out | Out-Null
Copy-Item $binary (Join-Path $stage 'luftdrop.exe')
Copy-Item (Join-Path (Split-Path -Parent $root) 'LICENSE') (Join-Path $stage 'LICENSE.txt')
Copy-Item (Join-Path $root 'README.md') (Join-Path $stage 'README.txt')
Copy-Item (Join-Path $root 'PRIVACY.md') (Join-Path $stage 'PRIVACY.txt')
Push-Location $root
try {
    python (Join-Path $PSScriptRoot 'notices.py') (Join-Path $stage 'ThirdParty')
    if ($LASTEXITCODE -ne 0) { throw 'Dependency notices generation failed' }
} finally { Pop-Location }
[xml]$manifest = Get-Content (Join-Path $PSScriptRoot 'AppxManifest.xml') -Raw
$manifest.Package.Identity.Version = $Version
$manifest.Save((Join-Path $stage 'AppxManifest.xml'))
python (Join-Path $PSScriptRoot 'make_icons.py') (Join-Path $stage 'Assets')
if ($LASTEXITCODE -ne 0) { throw 'Icon generator failed' }
$sdk = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
$makeappx = Get-ChildItem $sdk -Directory | Where-Object { $_.Name -match '^10\.\d+\.\d+\.\d+$' } |
    Sort-Object { [version]$_.Name } -Descending | ForEach-Object { Join-Path $_.FullName 'x64\makeappx.exe' } |
    Where-Object { Test-Path $_ } | Select-Object -First 1
if (!$makeappx) { throw 'Windows SDK MakeAppx.exe not found' }
$package = Join-Path $out "LuftDrop-$Version-x64.msix"
& $makeappx pack /d $stage /p $package /o
if ($LASTEXITCODE -ne 0) { throw "MakeAppx failed: $LASTEXITCODE" }
Get-FileHash $package -Algorithm SHA256 | Format-List

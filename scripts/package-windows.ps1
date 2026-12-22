<#
.SYNOPSIS
  Build RetroHub for Windows (x64) and package it as a portable zip.

.EXAMPLE
  .\scripts\package-windows.ps1          # -> dist\RetroHub-<version>-windows-x64.zip

  Needs Rust (MSVC toolchain) and the Visual Studio C++ build tools with a
  Windows SDK (for rc.exe and the HLSL shader compiler GPUI uses).
#>
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')

$version = (Select-String -Path Cargo.toml -Pattern '^version\s*=\s*"(.+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
$target = 'x86_64-pc-windows-msvc'

Write-Host "==> cargo build --release --target $target"
cargo build --release -p retro-app --target $target
if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }

$name = "RetroHub-$version-windows-x64"
$stage = Join-Path 'dist' $name
Remove-Item -Recurse -Force $stage -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path (Join-Path $stage 'scripts'), (Join-Path $stage 'docs') | Out-Null

Copy-Item "target\$target\release\retrohub.exe" (Join-Path $stage 'RetroHub.exe')
Copy-Item README.md $stage
Copy-Item LICENSE (Join-Path $stage 'LICENSE.txt')
Copy-Item docs\*.md (Join-Path $stage 'docs')
Copy-Item scripts\download-cores.ps1 (Join-Path $stage 'scripts')
@"
RetroHub $version for Windows (x64)

1. Run RetroHub.exe.
2. Get cores (right-click scripts\download-cores.ps1 > Run with PowerShell),
   or download *_libretro.dll files from
   https://buildbot.libretro.com/nightly/windows/x86_64/latest/
   into %APPDATA%\RetroHub\cores
3. Drop a game file onto the window, or put games in %APPDATA%\RetroHub\roms

See README.md for BIOS files, controls and controllers.
RetroHub is free software under the GNU GPL v3 or later (LICENSE.txt).
Source code: https://github.com/Dipendra-creator/retrohub
RetroHub ships no games, BIOS files or emulator cores. Cores you download
are separate programs under their own licenses.
"@ | Set-Content -Encoding UTF8 (Join-Path $stage 'READ ME FIRST.txt')

$zip = Join-Path 'dist' "$name.zip"
Remove-Item -Force $zip -ErrorAction SilentlyContinue
Compress-Archive -Path $stage -DestinationPath $zip
Write-Host "==> $zip"

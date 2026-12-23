<#
.SYNOPSIS
  Download libretro cores for Windows (x64) from the official libretro buildbot.

.EXAMPLE
  .\scripts\download-cores.ps1                    # recommended set -> default cores folder
  .\scripts\download-cores.ps1 -All               # every core RetroHub knows about
  .\scripts\download-cores.ps1 -Only fceumm,bsnes
  .\scripts\download-cores.ps1 -Dest D:\RetroHub\cores

  Cores go to %APPDATA%\RetroHub\cores (or $env:RETROHUB_HOME\cores) unless
  -Dest is given. PPSSPP assets are installed into the BIOS folder for the PSP
  core. If scripts are blocked, run:
    powershell -ExecutionPolicy Bypass -File .\scripts\download-cores.ps1
#>
param(
    [switch]$All,
    [string[]]$Only,
    [string]$Dest,
    [string]$Bios
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'   # Invoke-WebRequest is much faster without the progress bar

$root = if ($env:RETROHUB_HOME) { $env:RETROHUB_HOME } else { Join-Path $env:APPDATA 'RetroHub' }
if (-not $Dest) { $Dest = Join-Path $root 'cores' }
if (-not $Bios) { $Bios = Join-Path $root 'bios' }
$base = 'https://buildbot.libretro.com/nightly/windows/x86_64/latest'

# One primary + fallback core per console from the support table.
$recommended = @(
    'fceumm', 'nestopia',                     # NES
    'bsnes', 'mesen-s',                       # SNES
    'mupen64plus_next', 'parallel_n64',       # N64
    'gambatte', 'sameboy',                    # GB / GBC
    'mgba', 'vba_next',                       # GBA
    'mednafen_psx_hw', 'pcsx_rearmed',        # PlayStation
    'play',                                   # PlayStation 2 (no BIOS needed)
    'ppsspp',                                 # PSP
    'clownmdemu',                             # Genesis / Mega Drive / Sega CD
    'gearsystem',                             # Master System / Game Gear
    'mednafen_saturn',                        # Saturn
    'flycast',                                # Dreamcast
    'stella',                                 # Atari 2600
    'mame',                                   # Arcade / Neo Geo (large download)
    'mednafen_ngp',                           # Neo Geo Pocket
    'mednafen_pce',                           # PC Engine / TurboGrafx-16
    'vice_x64',                               # Commodore 64
    'dosbox_pure'                             # DOS
)
$extra = @(
    'pcsx2', 'swanstation', 'mednafen_psx', 'mesen', 'bsnes_hd_beta', 'gearboy',
    'melonds', 'desmume', 'dolphin', 'yabause',
    'stella2014', 'prosystem', 'handy', 'mednafen_lynx', 'mednafen_vb', 'mednafen_wswan',
    'neocd', 'mednafen_pce_fast', 'vice_x64sc', 'puae', 'bluemsx', 'gearcoleco', 'vecx',
    'virtualjaguar', 'fuse', '2048'
)

$cores = if ($Only) { $Only | ForEach-Object { $_ -split ',' } | Where-Object { $_ } }
         elseif ($All) { $recommended + $extra }
         else { $recommended }

New-Item -ItemType Directory -Force -Path $Dest, $Bios | Out-Null
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("retrohub-cores-" + [guid]::NewGuid())
New-Item -ItemType Directory -Force -Path $tmp | Out-Null

$ok = 0
$failed = @()
try {
    foreach ($core in $cores) {
        $file = "${core}_libretro.dll"
        Write-Host ("{0,-22} " -f $core) -NoNewline
        $zip = Join-Path $tmp "$file.zip"
        try {
            Invoke-WebRequest -Uri "$base/$file.zip" -OutFile $zip -UseBasicParsing
        } catch {
            Write-Host 'not available'; $failed += $core; continue
        }
        try {
            $out = Join-Path $tmp $core
            Expand-Archive -Path $zip -DestinationPath $out -Force
            Move-Item -Force -Path (Join-Path $out $file) -Destination (Join-Path $Dest $file)
            Write-Host 'ok'; $ok++
        } catch {
            Write-Host 'bad archive'; $failed += $core
        }
    }

    # PPSSPP needs its asset folder (fonts, UI atlas) in the system/BIOS folder.
    if ($cores -contains 'ppsspp') {
        Write-Host ("{0,-22} " -f 'PPSSPP assets') -NoNewline
        try {
            $zip = Join-Path $tmp 'PPSSPP.zip'
            Invoke-WebRequest -Uri 'https://buildbot.libretro.com/assets/system/PPSSPP.zip' -OutFile $zip -UseBasicParsing
            Expand-Archive -Path $zip -DestinationPath $Bios -Force
            Write-Host 'ok'
        } catch {
            Write-Host 'failed (PSP games may lack fonts)'
        }
    }
} finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}

Write-Host ''
Write-Host "$ok core(s) installed in: $Dest"
if ($failed.Count -gt 0) { Write-Host ("Not installed: " + ($failed -join ' ')) }
Write-Host 'Restart RetroHub (or use Settings > Cores > Rescan) to pick them up.'

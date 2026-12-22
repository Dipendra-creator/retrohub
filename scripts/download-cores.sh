#!/usr/bin/env bash
# Download libretro cores for macOS from the official libretro buildbot.
#
#   ./scripts/download-cores.sh                 # recommended set → default cores folder
#   ./scripts/download-cores.sh --all           # every core RetroHub knows about
#   ./scripts/download-cores.sh --only fceumm,bsnes
#   ./scripts/download-cores.sh --dest /path/to/cores --arch x86_64
#
# Cores go to ~/Library/Application Support/RetroHub/cores unless --dest is
# given. PPSSPP assets are installed into the BIOS folder for the PSP core.
set -euo pipefail

ARCH="$(uname -m)"
ROOT="${RETROHUB_HOME:-$HOME/Library/Application Support/RetroHub}"
DEST="$ROOT/cores"
BIOS="$ROOT/bios"
MODE="recommended"
ONLY=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --all) MODE="all" ;;
    --only) ONLY="$2"; shift ;;
    --dest) DEST="$2"; shift ;;
    --bios) BIOS="$2"; shift ;;
    --arch) ARCH="$2"; shift ;;
    -h|--help) sed -n '2,12p' "$0"; exit 0 ;;
    *) echo "unknown option: $1" >&2; exit 2 ;;
  esac
  shift
done

case "$ARCH" in
  arm64|aarch64) ARCH="arm64" ;;
  x86_64|amd64) ARCH="x86_64" ;;
  *) echo "unsupported architecture $ARCH" >&2; exit 2 ;;
esac

BASE="https://buildbot.libretro.com/nightly/apple/osx/${ARCH}/latest"

# One primary + fallback core per console from the support table.
RECOMMENDED=(
  fceumm nestopia                 # NES
  bsnes mesen-s                   # SNES
  parallel_n64 mupen64plus_next   # N64
  gambatte sameboy                # GB / GBC
  mgba vba_next                   # GBA
  mednafen_psx_hw pcsx_rearmed    # PlayStation
  play                            # PlayStation 2 (no BIOS needed)
  ppsspp                          # PSP
  clownmdemu                      # Genesis / Mega Drive / Sega CD
  gearsystem                      # Master System / Game Gear
  mednafen_saturn                 # Saturn
  flycast                         # Dreamcast
  stella                          # Atari 2600
  mame                            # Arcade / Neo Geo (large download)
  mednafen_ngp                    # Neo Geo Pocket
  mednafen_pce                    # PC Engine / TurboGrafx-16
  vice_x64                        # Commodore 64
  dosbox_pure                     # DOS
)
EXTRA=(
  pcsx2 swanstation mednafen_psx mesen bsnes_hd_beta gearboy
  melonds desmume dolphin yabause
  stella2014 prosystem handy mednafen_lynx mednafen_vb mednafen_wswan
  neocd mednafen_pce_fast vice_x64sc puae bluemsx gearcoleco vecx
  virtualjaguar fuse 2048
)

if [[ -n "$ONLY" ]]; then
  IFS=',' read -r -a CORES <<< "$ONLY"
elif [[ "$MODE" == "all" ]]; then
  CORES=("${RECOMMENDED[@]}" "${EXTRA[@]}")
else
  CORES=("${RECOMMENDED[@]}")
fi

mkdir -p "$DEST" "$BIOS"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

ok=0; failed=()
for core in "${CORES[@]}"; do
  file="${core}_libretro.dylib"
  printf '%-22s ' "$core"
  if curl -fsSL --retry 3 --connect-timeout 20 -o "$TMP/$file.zip" "$BASE/$file.zip"; then
    if unzip -o -q "$TMP/$file.zip" -d "$TMP/$core" && [[ -f "$TMP/$core/$file" ]]; then
      mv -f "$TMP/$core/$file" "$DEST/$file"
      xattr -d com.apple.quarantine "$DEST/$file" 2>/dev/null || true
      echo "ok"
      ok=$((ok + 1))
    else
      echo "bad archive"; failed+=("$core")
    fi
  else
    echo "not available for $ARCH"; failed+=("$core")
  fi
done

# PPSSPP needs its asset folder (fonts, UI atlas) in the system/BIOS folder.
if [[ " ${CORES[*]} " == *" ppsspp "* ]]; then
  printf '%-22s ' "PPSSPP assets"
  if curl -fsSL --retry 3 -o "$TMP/PPSSPP.zip" "https://buildbot.libretro.com/assets/system/PPSSPP.zip" \
     && unzip -o -q "$TMP/PPSSPP.zip" -d "$BIOS"; then
    echo "ok"
  else
    echo "failed (PSP games may lack fonts)"
  fi
fi

echo
echo "$ok core(s) installed in: $DEST"
if [[ ${#failed[@]} -gt 0 ]]; then
  echo "Not installed: ${failed[*]}"
fi
echo "Restart RetroHub (or use Settings → Cores → Rescan) to pick them up."

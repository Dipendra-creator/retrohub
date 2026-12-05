#!/usr/bin/env bash
# Download a small set of free, legally redistributable homebrew games so you
# can try RetroHub right away (no commercial ROMs).
#
#   ./scripts/download-homebrew.sh            # → ~/Library/Application Support/RetroHub/roms/<system>/
#   ./scripts/download-homebrew.sh /some/dir  # → /some/dir/<system>/
#
# Sources: the authors' GitHub releases, the retrobrews homebrew collections,
# and MAME's officially free ROM page.
set -euo pipefail

ROOT="${RETROHUB_HOME:-$HOME/Library/Application Support/RetroHub}"
DEST="${1:-$ROOT/roms}"
RB="https://raw.githubusercontent.com/retrobrews"

# system | file name | url | license / origin
GAMES=(
  "nes|Nova the Squirrel.nes|https://github.com/NovaSquirrel/NovaTheSquirrel/releases/download/v1.0.6a/nova.nes|GPL-3.0, NovaSquirrel"
  "snes|Super Boss Gaiden.sfc|$RB/snes-games/master/superbossgaiden.sfc|freeware, retrobrews"
  "gb|Libbet and the Magic Floor.gb|https://github.com/pinobatch/libbet/releases/download/v0.08/libbet.gb|zlib, Damian Yerrick"
  "gbc|uCity.gbc|https://github.com/AntonioND/ucity/releases/download/v1.3/ucity.gbc|GPL-3.0, Antonio Nino Diaz"
  "gba|Anguna.gba|$RB/gba-games/master/anguna.gba|freeware, Bite the Chili"
  "genesis|30 Years of Nintendont.bin|$RB/md-games/master/30yearsofnintendont.bin|freeware, Dr. Ludos"
  "genesis|Break An Egg.bin|$RB/md-games/master/breakanegg.bin|freeware, Dr. Ludos"
  "sms|Astro Force.sms|$RB/sms-games/master/astroforce.sms|freeware, retrobrews"
  "c64|Captain Cloudberry.d64|$RB/c64-games/master/captaincloudberry.d64|freeware, retrobrews"
  "n64|Sblobber64.z64|https://github.com/vrgl117-games/sblobber64/releases/download/n64brew-jam-1/sblobber64.z64|MIT, vrgl117"
  "psx|Tetrade/TETRADE_PSX.bin|https://github.com/Logan-Campbell/Tetrade/releases/download/v1.0/TETRADE_PSX.bin|MIT, Logan Campbell"
  "psx|Tetrade/TETRADE_PSX.cue|https://github.com/Logan-Campbell/Tetrade/releases/download/v1.0/TETRADE_PSX.cue|MIT, Logan Campbell"
  "arcade|gridlee.zip|https://www.mamedev.org/roms/gridlee/gridlee.zip|free for non-commercial use, mamedev.org"
)

ok=0
for g in "${GAMES[@]}"; do
  IFS='|' read -r sys name url lic <<< "$g"
  out="$DEST/$sys/$name"
  mkdir -p "$(dirname "$out")"
  printf '%-8s %-34s ' "$sys" "$name"
  if [[ -s "$out" ]]; then
    echo "already present"
    ok=$((ok + 1))
    continue
  fi
  if curl -fsSL --retry 3 --connect-timeout 20 -o "$out.part" "$url"; then
    mv "$out.part" "$out"
    echo "ok ($lic)"
    ok=$((ok + 1))
  else
    rm -f "$out.part"
    echo "failed"
  fi
done
echo
echo "$ok file(s) in $DEST. Open RetroHub and press 'Rescan'."

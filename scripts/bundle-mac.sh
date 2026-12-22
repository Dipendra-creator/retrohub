#!/usr/bin/env bash
# Build RetroHub.app — a universal (Apple Silicon + Intel) macOS bundle.
#
#   ./scripts/bundle-mac.sh            # universal release build → dist/RetroHub.app
#   ./scripts/bundle-mac.sh --native   # this Mac's architecture only (faster)
#   ./scripts/bundle-mac.sh --dmg      # also create dist/RetroHub.dmg
#
# The bundle is ad-hoc signed with the JIT / library-validation entitlements
# that dynarec cores need. For distribution, re-sign with your Developer ID:
#   codesign --force --deep --options runtime --timestamp \
#     --entitlements assets/macos/RetroHub.entitlements -s "Developer ID Application: …" dist/RetroHub.app
set -euo pipefail

cd "$(dirname "$0")/.."
ROOT="$(pwd)"
NATIVE=0
DMG=0
for arg in "$@"; do
  case "$arg" in
    --native) NATIVE=1 ;;
    --dmg) DMG=1 ;;
    -h|--help) sed -n '2,12p' "$0"; exit 0 ;;
    *) echo "unknown option: $arg" >&2; exit 2 ;;
  esac
done

VERSION="$(grep -m1 '^version' Cargo.toml | sed -E 's/.*"(.*)".*/\1/')"
DIST="$ROOT/dist"
APP="$DIST/RetroHub.app"
export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-11.0}"

if [[ $NATIVE == 1 ]]; then
  TARGETS=("$(rustc -vV | sed -n 's/^host: //p')")
else
  TARGETS=(aarch64-apple-darwin x86_64-apple-darwin)
  if command -v rustup >/dev/null; then
    rustup target add "${TARGETS[@]}" >/dev/null
  fi
fi

BINS=()
for t in "${TARGETS[@]}"; do
  echo "==> cargo build --release --target $t"
  cargo build --release -p retro-app --target "$t"
  BINS+=("$ROOT/target/$t/release/retrohub")
done

echo "==> assembling $APP"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
if [[ ${#BINS[@]} -gt 1 ]]; then
  lipo -create "${BINS[@]}" -output "$APP/Contents/MacOS/retrohub"
else
  cp "${BINS[0]}" "$APP/Contents/MacOS/retrohub"
fi
sed "s/__VERSION__/$VERSION/g" assets/macos/Info.plist > "$APP/Contents/Info.plist"
cp assets/macos/AppIcon.icns "$APP/Contents/Resources/AppIcon.icns"
# Helper scripts, so a bundle-only install can still fetch cores.
cp scripts/download-cores.sh scripts/download-homebrew.sh "$APP/Contents/Resources/"
cp LICENSE "$APP/Contents/Resources/LICENSE"
printf 'APPL????' > "$APP/Contents/PkgInfo"

echo "==> signing (ad-hoc)"
codesign --force --deep --sign - \
  --entitlements assets/macos/RetroHub.entitlements \
  "$APP"
codesign --verify --deep --strict "$APP"

echo "==> architectures: $(lipo -archs "$APP/Contents/MacOS/retrohub")"

if [[ $DMG == 1 ]]; then
  echo "==> creating dmg"
  STAGE="$(mktemp -d)"
  cp -R "$APP" "$STAGE/"
  ln -s /Applications "$STAGE/Applications"
  rm -f "$DIST/RetroHub.dmg"
  hdiutil create -volname RetroHub -srcfolder "$STAGE" -ov -format UDZO "$DIST/RetroHub.dmg" >/dev/null
  rm -rf "$STAGE"
  echo "    $DIST/RetroHub.dmg"
fi

echo
echo "Done: $APP"
echo "Run it with: open \"$APP\"   (or drag it into /Applications)"

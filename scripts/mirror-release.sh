#!/usr/bin/env bash
# Copy a release's zips from this repository to the releases-only repository
# that installed copies of RetroHub update from.
#
#   ./scripts/mirror-release.sh v0.3.0
#
# The releases repository holds only the zips (no source code), so the token
# built into the app can be limited to it. Uses your `gh` login.
set -euo pipefail

tag="${1:-}"
[[ "$tag" =~ ^v[0-9] ]] || { echo "usage: $0 <tag>   (e.g. v0.3.0)" >&2; exit 1; }
cd "$(dirname "$0")/.."
src="$(gh repo view --json nameWithOwner -q .nameWithOwner)"
dest="${RETROHUB_RELEASES_REPO:-Dipendra-creator/retrohub-releases}"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
echo "==> $src $tag -> $dest"
gh release download "$tag" --repo "$src" --dir "$tmp" --pattern 'RetroHub-*.zip'
gh release view "$tag" --repo "$src" --json body -q .body >"$tmp/notes.md"
printf '\n\n---\nDownloads mirrored from the RetroHub source repository.\n' >>"$tmp/notes.md"

if gh release view "$tag" --repo "$dest" >/dev/null 2>&1; then
  gh release upload "$tag" "$tmp"/RetroHub-*.zip --repo "$dest" --clobber
else
  gh release create "$tag" "$tmp"/RetroHub-*.zip --repo "$dest" --title "RetroHub $tag" \
    --notes-file "$tmp/notes.md" --latest
fi

# Same bytes on both sides (GitHub records each asset's SHA-256).
digests() { gh release view "$tag" --repo "$1" --json assets -q '.assets[] | "\(.name) \(.digest)"' | sort; }
if [[ "$(digests "$src")" != "$(digests "$dest")" ]]; then
  echo "The mirrored files don't match the originals." >&2
  exit 1
fi
digests "$dest" | sed 's/^/    /'
echo "==> done: https://github.com/$dest/releases/tag/$tag"

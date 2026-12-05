#!/usr/bin/env bash
# Publish a new RetroHub version.
#
#   ./scripts/release.sh 0.2.1             # bump, commit, tag v0.2.1 and push
#   ./scripts/release.sh 0.2.1 --no-push   # bump, commit and tag only
#
# Pushing the tag makes CI build macOS and Windows and publish a GitHub
# release with both zips; installed copies of RetroHub then offer the update.
set -euo pipefail

version="${1:-}"
if [[ ! "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]]; then
  echo "usage: $0 <version> [--no-push]   (e.g. 0.2.1)" >&2
  exit 1
fi
cd "$(dirname "$0")/.."

if ! git diff --quiet || ! git diff --cached --quiet; then
  echo "Commit or stash your changes first." >&2
  exit 1
fi
if git rev-parse -q --verify "refs/tags/v$version" >/dev/null; then
  echo "Tag v$version already exists." >&2
  exit 1
fi

current="$(grep -m1 '^version' Cargo.toml | sed -E 's/.*"(.*)".*/\1/')"
echo "==> $current -> $version"
# The first `version = "…"` in Cargo.toml is the workspace version.
perl -0pi -e 's/^version = "[^"]*"/version = "'"$version"'"/m' Cargo.toml
cargo update --workspace --offline --quiet

git commit -q -am "Release v$version"
git tag -a "v$version" -m "RetroHub $version"
echo "==> tagged v$version"

if [[ "${2:-}" != "--no-push" ]]; then
  git push --atomic origin HEAD "v$version"
  echo "==> pushed; CI publishes the release when the builds finish"
fi

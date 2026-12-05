#!/usr/bin/env bash
# Publish a new RetroHub version.
#
#   ./scripts/release.sh 0.3.1             # bump, commit, tag, push, wait for CI
#   ./scripts/release.sh 0.3.1 --no-wait   # stop after pushing
#   ./scripts/release.sh 0.3.1 --no-push   # bump, commit and tag only
#
# CI builds the tag for macOS and Windows and publishes a GitHub release in
# this (public) repository, where installed copies find the update.
set -euo pipefail

version="${1:-}"
mode="${2:-}"
if [[ ! "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]]; then
  echo "usage: $0 <version> [--no-wait|--no-push]   (e.g. 0.3.1)" >&2
  exit 1
fi
cd "$(dirname "$0")/.."
tag="v$version"

if ! git diff --quiet || ! git diff --cached --quiet; then
  echo "Commit or stash your changes first." >&2
  exit 1
fi
if git rev-parse -q --verify "refs/tags/$tag" >/dev/null; then
  echo "Tag $tag already exists." >&2
  exit 1
fi
current="$(grep -m1 '^version' Cargo.toml | sed -E 's/.*"(.*)".*/\1/')"
echo "==> $current -> $version"
# The first `version = "…"` in Cargo.toml is the workspace version.
perl -0pi -e 's/^version = "[^"]*"/version = "'"$version"'"/m' Cargo.toml
cargo update --workspace --offline --quiet

git commit -q -am "Release $tag"
git tag -a "$tag" -m "RetroHub $version"
echo "==> tagged $tag"
[[ "$mode" == "--no-push" ]] && exit 0

# Push through the GitHub CLI's login.
git -c credential.helper= -c 'credential.helper=!gh auth git-credential' push --atomic origin HEAD "$tag"
echo "==> pushed; CI is building $tag"
[[ "$mode" == "--no-wait" ]] && exit 0

run=""
for _ in $(seq 1 30); do
  run="$(gh run list --workflow build.yml --branch "$tag" --limit 1 --json databaseId -q '.[0].databaseId')"
  [[ -n "$run" ]] && break
  sleep 10
done
[[ -n "$run" ]] || { echo "CI run for $tag not found." >&2; exit 1; }
gh run watch "$run" --exit-status --interval 30 >/dev/null
echo "==> CI published $tag: $(gh release view "$tag" --json url -q .url)"

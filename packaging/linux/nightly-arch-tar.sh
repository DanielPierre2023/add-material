#!/usr/bin/env bash
# Stage the ADD Material Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
mkdir "$stage/bin/.add-material-nightly"
mv "$stage/bin/add-material" "$stage/bin/.add-material-nightly/add-material"
cp "$here/nightly-arch-launch.sh" "$stage/bin/add-material"
chmod 755 "$stage/bin/add-material"
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"

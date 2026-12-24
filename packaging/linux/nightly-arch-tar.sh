#!/usr/bin/env bash
# Stage the Rasmly Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
mkdir "$stage/bin/.rasmly-nightly"
# The GUI goes into the hidden folder; `bin/rasmly` below is the launcher that starts it.
mv "$stage/bin/rasmly-bin" "$stage/bin/.rasmly-nightly/rasmly-bin"
cp "$here/nightly-launch.sh" "$stage/bin/rasmly"
chmod 755 "$stage/bin/rasmly"
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"

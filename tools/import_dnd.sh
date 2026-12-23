#!/usr/bin/env bash
# Copy the committed D&D files (dnd-minis, dnd-maps) from a checkout of the Personal repository into dnd/,
# then rebuild dnd/catalog.sqlite.   tools/import_dnd.sh [PATH_TO_PERSONAL] [REVISION]
# dnd/dnd-minis and dnd/dnd-maps are replaced: change those files in Personal, not here.
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
src="$(cd "${1:-$here/../Personal}" && pwd)"
rev="${2:-HEAD}"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
git -C "$src" archive "$rev" dnd-minis dnd-maps | tar -x -C "$tmp"
rm -rf "$here/dnd/dnd-minis" "$here/dnd/dnd-maps"
mv "$tmp/dnd-minis" "$tmp/dnd-maps" "$here/dnd/"
git -C "$src" rev-parse "$rev" > "$here/dnd/SOURCE_COMMIT"
"${PYTHON:-python3}" "$here/dnd/build_index.py"

#!/usr/bin/env bash
# Build dnd/catalog.sqlite from a revision of the Personal repository: the index, the Python sources, map files,
# fonts and preview pictures, all in that one file.   tools/import_dnd.sh [PATH_TO_PERSONAL] [REVISION]
# Nothing else is copied into this repository: change the D&D sources in Personal, then run this again.
# Pillow with WebP is needed to shrink the previews (PYTHON selects the interpreter).
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
src="$(cd "${1:-$here/../Personal}" && pwd)"
rev="${2:-HEAD}"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
git -C "$src" archive "$rev" dnd-minis dnd-maps | tar -x -C "$tmp"
"${PYTHON:-python3}" "$here/dnd/build_index.py" --src "$tmp" --commit "$(git -C "$src" rev-parse "$rev")" "${@:3}"

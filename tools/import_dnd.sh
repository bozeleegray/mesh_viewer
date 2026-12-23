#!/usr/bin/env bash
# Rebuild dnd/catalog.sqlite from dnd-minis/ and dnd-maps/ as committed in this repository: the index, the Python
# sources, map files, fonts and preview pictures, all in that one file.   tools/import_dnd.sh [REVISION] [--check]
# Commit changes to the sources first: files that are not in REVISION (default HEAD) are left out.
# Pillow with WebP is needed to shrink the previews (PYTHON selects the interpreter).
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
rev=HEAD
if [[ $# -gt 0 && "$1" != -* ]]; then rev="$1"; shift; fi
commit="$(git -C "$here" rev-parse --verify "$rev^{commit}")"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
git -C "$here" archive "$commit" dnd-minis dnd-maps | tar -x -C "$tmp"
"${PYTHON:-python3}" "$here/dnd/build_index.py" --src "$tmp" --commit "$commit" "$@"

#!/usr/bin/env bash
# Write the catalog entry (name, numbers, tags) of every figure, hero kit, building and map into its source file, where
# "File > Import D&D files" of the viewer reads it.   tools/embed_tags.sh [--check]
# Run it after adding an item or changing its tags, and commit the result. --check changes nothing and exits with an
# error if a file is out of date. Format: dnd-minis/src/embedded.py.
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
"${PYTHON:-python3}" "$here/dnd/build_index.py" --src "$here" --embed "$@"

"""Nuppeppo, Medium, 25 mm base: the wandering lump of flesh of Japanese folklore, a featureless-looking
blob of sagging, folded skin the size of a child that waddles through temple graveyards and deserted
streets at night and smells of rotting meat. It does no harm beyond the stink. Shown waddling past a
weathered gorinto (a five-part stone grave pagoda) in a temple graveyard, its stubby arms out, its little
face half lost in the rolls of flesh, and a cloud of stink lines and a pair of flies above its head.

Built directly as one signed-distance field in the 25 mm frame: a pear-shaped body of soft lumpy flesh
with sagging rolls (tilted tori blended into the body), a drooping belly fold, a brow fold over two small
sunken eyes, a snub nose and a downturned mouth, stubby arms with mitten hands, stubby legs with toes;
the gorinto is a cube, a sphere, a pyramid, a half-moon and a jewel stacked on a footing stone.

Base (cobblestone): a temple graveyard path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Nuppeppo", "diam": 25.0, "size": "M", "height": 13.0, "color": (214, 176, 160)}
TAGS = {"category": "monster", "race": "nuppeppo", "creature_type": "aberration", "role": "wanderer",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["lump of flesh", "sagging folds", "tiny face", "stench", "stubby limbs"],
        "pose": "waddling with stubby arms out"}
INFO = {}


def build():
    return rustmodel.build("nuppeppo", INFO)  # dnd-models/src/models/nuppeppo.rs


def measure_height(m):
    """Top of the flies over the stink lines above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nuppeppo.py",
#  "items": [
#   {"id": "detail:nuppeppo", "name": "Nuppeppo", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 13.0, "preview": "dnd-minis/previews/detail/nuppeppo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["temple", "tomb", "urban"],
#     "features": ["lump of flesh", "sagging folds", "stench", "stubby limbs", "tiny face"],
#     "origin": ["japanese"],
#     "pose": ["waddling with stubby arms out"],
#     "race": ["nuppeppo"],
#     "role": ["wanderer"]}}
#  ]}
# ///

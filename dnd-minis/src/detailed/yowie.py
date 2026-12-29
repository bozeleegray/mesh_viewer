"""Yowie, Large, 50 mm base: the hairy man like an ape of Australian folklore, with roots in Aboriginal oral
history, 2.1 to 3.6 m high, with a broad flat nose and huge feet; some stories call it shy, others violent. This
one is shy: it hides behind a sapling a third as wide as itself and holds up two leafy twigs, while its
footprints lead straight to it.

- Heavy body on the posing kit with long arms and a coat of fur locks; bare face with a low brow, a broad flat
  nose, eyes turned aside and a short beard.
- Three huge footprints are pressed into the ground, with the mud they pushed out.

Base: bush soil with a gum sapling, grass and stones.

FDM: thicker tips, cords and hair; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Yowie", "diam": 50.0, "size": "L", "height": 38.0, "color": (112, 78, 52)}
TAGS = {"category": "monster",
        "race": "yowie",
        "creature_type": "giant",
        "role": "shy forest giant",
        "weapons": ["fists"],
        "gear": ["leafy twigs"],
        "armor": "none",
        "features": ["shaggy fur", "flat nose", "huge feet", "footprints", "gum sapling"],
        "pose": "hiding behind a sapling, a twig in each hand"}
INFO = {}


def build():
    return rustmodel.build("yowie", INFO)  # dnd-models/src/models/yowie.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yowie.py",
#  "items": [
#   {"id": "detail:yowie", "name": "Yowie", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 38.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "environment": ["forest", "hills", "mountain"],
#     "features": ["flat nose", "footprints", "gum sapling", "huge feet", "shaggy fur"],
#     "gear": ["leafy twigs"],
#     "origin": ["australian"],
#     "pose": ["hiding behind a sapling, a twig in each hand"],
#     "race": ["yowie"],
#     "role": ["shy forest giant"],
#     "weapons": ["fists"]}}
#  ]}
# ///

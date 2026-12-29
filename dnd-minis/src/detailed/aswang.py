"""Aswang, Medium, 25 mm base: the shape-shifting vampire of Philippine folklore, a beautiful woman by day who at
night lets a long, tubular tongue down from the roof of a house into the sleeper's room. She crouches on the
ridge of a thatched roof on all fours, her hair hanging down beside her face, and lowers her tongue through a
hole in the thatch.

- Body on the posing kit (`kits::pose`), head and hair of `kits::faces::woman`, her hands with claws on the
  thatch; a wrapped skirt and a breast cloth.
- Beside her sits a cat without a tail: in the tales such an animal is an aswang in disguise.

Base: the ridge of a nipa roof with rows of thatch, bamboo and the hole.

FDM: thicker tips, cords and teeth; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Aswang", "diam": 25.0, "size": "M", "height": 20.1, "color": (120, 72, 84)}
TAGS = {"category": "monster",
        "race": "aswang",
        "creature_type": "monstrosity",
        "role": "shape-shifting vampire",
        "weapons": ["tongue", "claws"],
        "gear": ["wrapped skirt", "breast cloth"],
        "armor": "none",
        "features": ["proboscis tongue", "long hair", "claws", "thatched roof", "tailless cat"],
        "pose": "crouching on all fours on the ridge of a roof, tongue let down through the thatch"}
INFO = {}


def build():
    return rustmodel.build("aswang", INFO)  # dnd-models/src/models/aswang.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/aswang.py",
#  "items": [
#   {"id": "detail:aswang", "name": "Aswang", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.1, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest", "swamp", "urban"],
#     "features": ["claws", "long hair", "proboscis tongue", "tailless cat", "thatched roof"],
#     "gear": ["breast cloth", "wrapped skirt"],
#     "origin": ["philippine"],
#     "pose": ["crouching on all fours on the ridge of a roof, tongue let down through the thatch"],
#     "race": ["aswang"],
#     "role": ["shape-shifting vampire"],
#     "weapons": ["claws", "tongue"]}}
#  ]}
# ///

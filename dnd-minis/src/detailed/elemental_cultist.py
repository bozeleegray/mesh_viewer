"""Elemental Cultist (#1052), Medium, 25 mm base: all four at once.

All four elements at once: the head of the flail is a ball of fire, the left hand draws a column of water out of the ground,
stone breaks through behind, a whirlwind stands beside it. A frog has moved into the quarter of the base that is water and
finds nothing wrong with the end of civilization. Mail hauberk, tabard, a mask in four parts.

Size, hit points 135, armor class 16 and challenge 8 from the Monster Manual (2024), as listed on aidedd.org; no such stat
block in SRD 5.1 or 5.2. Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Elemental Cultist", "diam": 25.0, "size": "M", "height": 29.8, "color": (96, 112, 120)}
TAGS = {"category": "monster",
        "race": "human",
        "creature_type": "humanoid",
        "role": "servant of the elements",
        "weapons": ["burning flail"],
        "gear": ["tabard", "mask"],
        "armor": "chain mail",
        "features": ["fire", "column of water", "boulders", "whirlwind", "frog", "four-part mask"],
        "pose": "swinging a burning flail, drawing a column of water out of the ground"}
INFO = {}


def build():
    return rustmodel.build("elemental_cultist", INFO)  # dnd-models/src/models/elemental_cultist.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/elemental_cultist.py",
#  "items": [
#   {"id": "detail:elemental_cultist", "name": "Elemental Cultist", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.8, "hp": 135, "armor_class": 16, "challenge": 8.0, "stat_block": "Elemental Cultist (Monster Manual 2024)", "engraved": "HP 135",
#    "tags": {
#     "armor": ["chain mail"],
#     "creature_type": ["humanoid"],
#     "damage": ["acid", "cold", "fire", "lightning", "thunder"],
#     "environment": ["caves", "coast", "desert", "mountain", "ruins", "temple"],
#     "features": ["boulders", "column of water", "fire", "four-part mask", "frog", "whirlwind"],
#     "gear": ["mask", "tabard"],
#     "pose": ["swinging a burning flail, drawing a column of water out of the ground"],
#     "race": ["human"],
#     "role": ["servant of the elements"],
#     "weapons": ["burning flail"]}}
#  ]}
# ///

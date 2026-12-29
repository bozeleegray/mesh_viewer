"""Cyclops Oracle (#1053), Huge, on the 50 mm Large base: it is a one.

One eye that sees what was and what will be, and a die to prove it: the twenty-sided stone on the outstretched palm shows a
one on every side. The petitioner has seen it too. Hat, pack and stick lie where they fell, and the footprints lead away,
farther apart each time. A robe that leaves the right shoulder bare, a diadem with the rays of the sun, a long beard,
bracers, sandals, a tall staff with an eye in a sun. The die stands for Portent, one of the oracle's reactions.

Size, hit points 207, armor class 16 and challenge 10 from the Monster Manual (2024), as listed on aidedd.org; no such stat
block in SRD 5.1 or 5.2. Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Cyclops Oracle", "diam": 50.0, "size": "L", "height": 41.6, "color": (160, 146, 120)}
TAGS = {"category": "monster",
        "race": "cyclops",
        "creature_type": "giant",
        "role": "oracle",
        "weapons": ["staff"],
        "gear": ["robe", "diadem", "bracers", "arm rings", "sandals"],
        "armor": "none",
        "features": ["one eye", "twenty-sided die", "beard", "rays of light", "footprints", "hat", "pack"],
        "pose": "leaning on a staff, holding out a die that shows a one"}
INFO = {}


def build():
    return rustmodel.build("cyclops_oracle", INFO)  # dnd-models/src/models/cyclops_oracle.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cyclops_oracle.py",
#  "items": [
#   {"id": "detail:cyclops_oracle", "name": "Cyclops Oracle", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 41.6, "hp": 207, "armor_class": 16, "challenge": 10.0, "stat_block": "Cyclops Oracle (Monster Manual 2024)", "engraved": "HP 207",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "damage": ["radiant"],
#     "environment": ["coast", "desert", "grassland", "hills", "mountain", "underdark"],
#     "features": ["beard", "footprints", "hat", "one eye", "pack", "rays of light", "twenty-sided die"],
#     "gear": ["arm rings", "bracers", "diadem", "robe", "sandals"],
#     "pose": ["leaning on a staff, holding out a die that shows a one"],
#     "race": ["cyclops"],
#     "role": ["oracle"],
#     "weapons": ["staff"]}}
#  ]}
# ///

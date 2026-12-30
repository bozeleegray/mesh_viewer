"""Larva (#1063), Medium, 25 mm base: it was somebody once.

It was somebody once. A fat, ringed maggot with the face of the person it was rears up before a cracked hand mirror. A
crown has slid down over one ear; in the mirror it still sees the face that the crown fitted. Base: ash with cinders
and the trail of the tail.

Size, hit points 9, armor class 9 and challenge 0 from the Monster Manual (2024), as listed on aidedd.org; no such
stat block in SRD 5.1 or 5.2. Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Larva", "diam": 25.0, "size": "M", "height": 22.3, "color": (196, 168, 148)}
TAGS = {"category": "monster",
        "race": "larva",
        "creature_type": "fiend",
        "role": "lost soul",
        "weapons": ["bite"],
        "gear": ["crown", "hand mirror"],
        "armor": "none",
        "features": ["maggot body", "human face", "rings", "cracked mirror"],
        "pose": "rearing up, looking into a mirror"}
INFO = {}


def build():
    return rustmodel.build("larva", INFO)  # dnd-models/src/models/larva.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/larva.py",
#  "items": [
#   {"id": "detail:larva", "name": "Larva", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.3, "hp": 9, "armor_class": 9, "challenge": 0.0, "stat_block": "Larva (Monster Manual 2024)", "engraved": "HP 9",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["necrotic"],
#     "environment": ["abyss", "nine-hells"],
#     "features": ["cracked mirror", "human face", "maggot body", "rings"],
#     "gear": ["crown", "hand mirror"],
#     "pose": ["rearing up, looking into a mirror"],
#     "race": ["larva"],
#     "role": ["lost soul"],
#     "weapons": ["bite"]}}
#  ]}
# ///

"""Salamander Fire Snake (#1076), Medium, 25 mm base: the warmest place in the hall.

Somebody's sword has been stuck in the lava for years. The young salamander has wound itself up the blade and
strikes at whoever comes to pull the sword out. Scales along the whole body, spines and licks of flame down the
back, a burning mane. Base: plates of lava with fire in the seams.

Size, hit points 27, armor class 14 and challenge 1 from the Monster Manual (2024), as listed on aidedd.org; no such
stat block in SRD 5.1 or 5.2. Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Salamander Fire Snake", "diam": 25.0, "size": "M", "height": 22.1, "color": (206, 92, 40)}
TAGS = {"category": "monster",
        "race": "salamander",
        "creature_type": "elemental",
        "role": "skirmisher",
        "weapons": ["bite"],
        "gear": ["sword stuck in rock"],
        "armor": "none",
        "features": ["serpent tail", "scales", "flames", "spines", "mane", "fangs"],
        "pose": "wound round a sword, striking forward"}
INFO = {}


def build():
    return rustmodel.build("salamander_fire_snake", INFO)  # dnd-models/src/models/salamander_fire_snake.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/salamander_fire_snake.py",
#  "items": [
#   {"id": "detail:salamander_fire_snake", "name": "Salamander Fire Snake", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.1, "hp": 27, "armor_class": 14, "challenge": 1.0, "stat_block": "Salamander Fire Snake (Monster Manual 2024)", "engraved": "HP 27",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["fire", "piercing"],
#     "environment": ["caves", "plane-of-fire", "underdark"],
#     "features": ["fangs", "flames", "mane", "scales", "serpent tail", "spines"],
#     "gear": ["sword stuck in rock"],
#     "immunity": ["fire"],
#     "pose": ["wound round a sword, striking forward"],
#     "race": ["salamander"],
#     "role": ["skirmisher"],
#     "vulnerability": ["cold"],
#     "weapons": ["bite"]}}
#  ]}
# ///

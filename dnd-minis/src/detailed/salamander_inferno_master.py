"""Salamander Inferno Master (#1076), Large, 50 mm base: the lord of the forge on a throne of its own coils.

The trident burns, and a second fire gathers over the open claw. A collar of flame-shaped plates, horned pauldrons,
a girdle where the scales begin, horns and a burning mane, spines and flames along the coiled tail. At the foot of
the throne lie the arms of those who came before: they are for sale. Base: plates of lava.

Size, hit points 256, armor class 18 and challenge 15 from the Monster Manual (2024), as listed on aidedd.org; no
such stat block in SRD 5.1 or 5.2. Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Salamander Inferno Master", "diam": 50.0, "size": "L", "height": 44.2, "color": (188, 64, 32)}
TAGS = {"category": "monster",
        "race": "salamander",
        "creature_type": "elemental",
        "role": "leader",
        "weapons": ["trident"],
        "gear": ["collar", "pauldrons", "bracers", "girdle", "swords", "shield", "helmet"],
        "armor": "mixed",
        "features": ["serpent tail", "scales", "flames", "spines", "mane", "horns", "claws", "fireball"],
        "pose": "risen on its coils, flaming trident planted, a fireball over one claw"}
INFO = {}


def build():
    return rustmodel.build("salamander_inferno_master", INFO)  # dnd-models/src/models/salamander_inferno_master.rs


def measure_height(m):
    """Crown of the head above the base top, without the horns and the mane."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/salamander_inferno_master.py",
#  "items": [
#   {"id": "detail:salamander_inferno_master", "name": "Salamander Inferno Master", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.2, "hp": 256, "armor_class": 18, "challenge": 15.0, "stat_block": "Salamander Inferno Master (Monster Manual 2024)", "engraved": "HP 256",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["elemental"],
#     "damage": ["fire", "piercing"],
#     "environment": ["caves", "plane-of-fire", "underdark"],
#     "features": ["claws", "fireball", "flames", "horns", "mane", "scales", "serpent tail", "spines"],
#     "gear": ["bracers", "collar", "girdle", "helmet", "pauldrons", "shield", "swords"],
#     "immunity": ["fire"],
#     "pose": ["risen on its coils, flaming trident planted, a fireball over one claw"],
#     "race": ["salamander"],
#     "role": ["leader"],
#     "vulnerability": ["cold"],
#     "weapons": ["trident"]}}
#  ]}
# ///

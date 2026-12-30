"""Manes Vaporspawn (#1066), Medium, 25 mm base: a crack a finger wide is enough.

It pours through the wall as vapor and puts itself together on this side, not with every part where it belongs: the head hangs
upside down, one arm has an elbow too many, a foot has gone ahead. The first to breathe the vapor was a mouse.

The Manes' head, hands and dead skin on a twisted trunk with a neck too long for it; wisps that curl along the wall, down the back
of it and over the ground. A broken wall of cut stone with the crack through it, fallen stones. Base: mist.

Size, hit points 19, armor class 13 and challenge 1 from the Monster Manual (2024), as listed on aidedd.org; no such stat block in
SRD 5.1 or 5.2. The crack is its Contortionist trait, the mouse on its back the victim of the Sickening Vapors.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Manes Vaporspawn", "diam": 25.0, "size": "M", "height": 26.0, "color": (132, 140, 136)}
TAGS = {"category": "monster",
        "race": "demon",
        "creature_type": "fiend",
        "role": "brute",
        "weapons": ["claws"],
        "gear": [],
        "armor": "none",
        "features": ["contorted", "extra elbow", "ragged teeth", "upside-down head", "vapor", "fainted mouse"],
        "pose": "pouring out of a crack in a wall, head upside down"}
INFO = {}


def build():
    return rustmodel.build("manes_vaporspawn", INFO)  # dnd-models/src/models/manes_vaporspawn.rs


def measure_height(m):
    """Top of the figure above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/manes_vaporspawn.py",
#  "items": [
#   {"id": "detail:manes_vaporspawn", "name": "Manes Vaporspawn", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "hp": 19, "armor_class": 13, "challenge": 1.0, "stat_block": "Manes Vaporspawn (Monster Manual 2024)", "engraved": "HP 19",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["necrotic", "slashing"],
#     "environment": ["abyss"],
#     "features": ["contorted", "extra elbow", "fainted mouse", "ragged teeth", "upside-down head", "vapor"],
#     "immunity": ["poison"],
#     "pose": ["pouring out of a crack in a wall, head upside down"],
#     "race": ["demon"],
#     "resistance": ["cold", "fire", "lightning"],
#     "role": ["brute"],
#     "weapons": ["claws"]}}
#  ]}
# ///

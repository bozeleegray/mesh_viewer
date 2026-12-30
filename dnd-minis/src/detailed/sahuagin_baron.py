"""Sahuagin Baron (#1075), Large, 50 mm base: the sea collects its rent.

The baron has come up on the beach with the tide and sets a foot on the first cask of the toll. A breastplate with a
shell, pauldrons with the spines of an urchin, a skirt of great scales, a crown of coral, and a cape of net in which
the last catch still hangs. The open claw waits for the rest. Base: wet sand, surf, casks, a purse with coins.

Size, hit points 76, armor class 16 and challenge 5 from the Monster Manual (2024), as listed on aidedd.org; no such
stat block in SRD 5.1 or 5.2. Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Sahuagin Baron", "diam": 50.0, "size": "L", "height": 46.7, "color": (60, 108, 124)}
TAGS = {"category": "monster",
        "race": "sahuagin",
        "creature_type": "fiend",
        "role": "leader",
        "weapons": ["trident"],
        "gear": ["coral crown", "net cape", "casks", "coins"],
        "armor": "plate",
        "features": ["shark head", "teeth", "fins", "tail", "webbed feet", "claws"],
        "pose": "one foot on a cask, trident planted, one claw held open"}
INFO = {}


def build():
    return rustmodel.build("sahuagin_baron", INFO)  # dnd-models/src/models/sahuagin_baron.rs


def measure_height(m):
    """Crown of the head above the base top, without the coral."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sahuagin_baron.py",
#  "items": [
#   {"id": "detail:sahuagin_baron", "name": "Sahuagin Baron", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 46.7, "hp": 76, "armor_class": 16, "challenge": 5.0, "stat_block": "Sahuagin Baron (Monster Manual 2024)", "engraved": "HP 76",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing"],
#     "environment": ["coast", "water"],
#     "features": ["claws", "fins", "shark head", "tail", "teeth", "webbed feet"],
#     "gear": ["casks", "coins", "coral crown", "net cape"],
#     "pose": ["one foot on a cask, trident planted, one claw held open"],
#     "race": ["sahuagin"],
#     "resistance": ["acid", "cold"],
#     "role": ["leader"],
#     "weapons": ["trident"]}}
#  ]}
# ///

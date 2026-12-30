"""Riding Horse (#1087), Large, 50 mm base: the rider has been missing for a mile.

The horse carries the hat home in its teeth, one boot is still in the stirrup, and the branch it had been tied to comes along
on the rein.

Saddle, girth, bridle, a mane that lifts in the wind; a dirt road with two ruts, stones and grass, a signpost with a wren on
it.

Hit points 13, armor class 10 and challenge 1/4 from SRD 5.1 (armor class 11 in SRD 5.2).
An animal without gear in the stat block; the scene is an
original design.
Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Riding Horse", "diam": 50.0, "size": "L", "height": 26.5, "color": (134, 90, 58)}
TAGS = {"category": "monster",
        "race": "riding horse",
        "creature_type": "beast",
        "role": "mount",
        "weapons": ["hooves"],
        "gear": ["saddle", "bridle", "stirrups", "hat", "boot", "signpost"],
        "armor": "none",
        "features": ["mane", "tail", "wren", "boot in the stirrup", "branch on the rein"],
        "pose": "walking home, a hat in its teeth"}
INFO = {}


def build():
    return rustmodel.build("riding_horse", INFO)  # dnd-models/src/models/riding_horse.rs


def measure_height(m):
    """Top of the head between the ears above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/riding_horse.py",
#  "items": [
#   {"id": "detail:riding_horse", "name": "Riding Horse", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 26.5, "hp": 13, "armor_class": 10, "challenge": 0.25, "stat_block": "Riding Horse (SRD 5.1)", "engraved": "HP 13",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland", "hills", "urban"],
#     "features": ["boot in the stirrup", "branch on the rein", "mane", "tail", "wren"],
#     "gear": ["boot", "bridle", "hat", "saddle", "signpost", "stirrups"],
#     "pose": ["walking home, a hat in its teeth"],
#     "race": ["riding horse"],
#     "role": ["mount"],
#     "weapons": ["hooves"]}}
#  ]}
# ///

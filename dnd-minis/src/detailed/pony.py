"""Pony (#1087), Medium, 25 mm base: the birthday guest of honor.

It wears the paper hat with dignity, has bows in its mane, and has begun with the cake because nobody else had.

A cake with candles and icing on a tree stump, a bite missing on the pony's side, a present with a bow, tufts of grass,
crumbs.

Hit points 11, armor class 10 and challenge 1/8 from SRD 5.1 and 5.2. An animal without gear in the stat block; the scene is an
original design.
Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Pony", "diam": 25.0, "size": "M", "height": 17.1, "color": (168, 132, 92)}
TAGS = {"category": "monster",
        "race": "pony",
        "creature_type": "beast",
        "role": "guest of honor",
        "weapons": ["hooves"],
        "gear": ["paper hat", "birthday cake", "present", "bows"],
        "armor": "none",
        "features": ["thick mane", "long tail", "tree stump"],
        "pose": "head lowered over a birthday cake on a tree stump"}
INFO = {}


def build():
    return rustmodel.build("pony", INFO)  # dnd-models/src/models/pony.rs


def measure_height(m):
    """Top of the head between the ears above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/pony.py",
#  "items": [
#   {"id": "detail:pony", "name": "Pony", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.1, "hp": 11, "armor_class": 10, "challenge": 0.125, "stat_block": "Pony (SRD 5.1)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland", "hills", "urban"],
#     "features": ["long tail", "thick mane", "tree stump"],
#     "gear": ["birthday cake", "bows", "paper hat", "present"],
#     "pose": ["head lowered over a birthday cake on a tree stump"],
#     "race": ["pony"],
#     "role": ["guest of honor"],
#     "weapons": ["hooves"]}}
#  ]}
# ///

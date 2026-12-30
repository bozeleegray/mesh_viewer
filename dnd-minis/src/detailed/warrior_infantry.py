"""Warrior Infantry (#1084), Medium, 25 mm base: the order was to hold the hill, and nobody said which.

The recruit holds a molehill, in a helmet made for someone larger, and salutes. The mole has come up to object.

A kettle hat that rests on the ears and a strap far too long, a shirt of mail, a round shield on the back, a planted spear
with a small flag, a short sword still in its sheath; grass, crumbs of fresh earth, the mole with both paws raised.

Hit points 9, armor class 13 and challenge 1/8 from SRD 5.2. The spear and the chain shirt are the gear in the stat block; the
scene is an original design.
Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Warrior Infantry", "diam": 25.0, "size": "M", "height": 31.6, "color": (120, 124, 112)}
TAGS = {"category": "npc",
        "race": "human",
        "creature_type": "humanoid",
        "role": "recruit",
        "weapons": ["spear"],
        "gear": ["kettle hat", "chain shirt", "round shield", "short sword", "flag", "boots"],
        "armor": "mail",
        "features": ["mole", "molehill", "salute"],
        "pose": "saluting on top of a molehill, spear and flag planted"}
INFO = {}


def build():
    return rustmodel.build("warrior_infantry", INFO)  # dnd-models/src/models/warrior_infantry.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/warrior_infantry.py",
#  "items": [
#   {"id": "detail:warrior_infantry", "name": "Warrior Infantry", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.6, "hp": 9, "armor_class": 13, "challenge": 0.125, "stat_block": "Warrior Infantry (SRD 5.2)", "engraved": "HP 9",
#    "tags": {
#     "armor": ["mail"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["grassland", "hills", "urban"],
#     "features": ["mole", "molehill", "salute"],
#     "gear": ["boots", "chain shirt", "flag", "kettle hat", "round shield", "short sword"],
#     "pose": ["saluting on top of a molehill, spear and flag planted"],
#     "race": ["human"],
#     "role": ["recruit"],
#     "weapons": ["spear"]}}
#  ]}
# ///

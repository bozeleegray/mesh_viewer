"""Tough (#1081), Medium, 25 mm base: the protection money is due.

One hand is held out for it, the mace lies ready on the shoulder, and the stool of the last one who asked for another week is in
pieces. A kitten looks out of the vest. Nobody mentions the kitten.

Shaved head, a nose broken twice, a torn ear and a ring in the other, rolled sleeves, bandaged wrists, an open vest over a belly, a
purse, a heavy crossbow on the back; tavern boards with the coins that were not enough.

Hit points 32, armor class 12 and challenge 1/2 from SRD 5.2. Mace and heavy crossbow are the gear in the stat block; the scene is
an original design.
Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Tough", "diam": 25.0, "size": "M", "height": 29.8, "color": (122, 92, 70)}
TAGS = {"category": "npc",
        "race": "human",
        "creature_type": "humanoid",
        "role": "thug",
        "weapons": ["mace", "heavy crossbow"],
        "gear": ["vest", "belt", "purse", "boots", "earring"],
        "armor": "none",
        "features": ["kitten in the vest", "broken nose", "scar", "belly", "bald", "broken stool", "coins"],
        "pose": "mace on the shoulder, open palm held out for money"}
INFO = {}


def build():
    return rustmodel.build("tough", INFO)  # dnd-models/src/models/tough.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tough.py",
#  "items": [
#   {"id": "detail:tough", "name": "Tough", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 29.8, "hp": 32, "armor_class": 12, "challenge": 0.5, "stat_block": "Tough (SRD 5.2)", "engraved": "HP 32",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["urban"],
#     "features": ["bald", "belly", "broken nose", "broken stool", "coins", "kitten in the vest", "scar"],
#     "gear": ["belt", "boots", "earring", "purse", "vest"],
#     "pose": ["mace on the shoulder, open palm held out for money"],
#     "race": ["human"],
#     "role": ["thug"],
#     "weapons": ["heavy crossbow", "mace"]}}
#  ]}
# ///

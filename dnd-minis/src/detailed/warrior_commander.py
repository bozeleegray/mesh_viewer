"""Warrior Commander (#1084), Medium, 25 mm base: the battle is planned on a drumhead, with chessmen, because the wooden
soldiers were lost in the last one.

The knight goes round the flank. The enemy has a pawn and, by the look of it, an acorn.

Full plate with a star of an order, a short cape with a longbow across it, a trimmed beard; the drum with cords, hoops and
leather ears, the map with its river, a greatsword standing in the ground.

Size, hit points 161, armor class 18 and challenge 10 from the Monster Manual (2024), as listed on aidedd.org; no such stat
block in SRD 5.1 or 5.2. Greatsword, longbow and plate are the gear of the stat block; the scene is an original design.
Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Warrior Commander", "diam": 25.0, "size": "M", "height": 28.2, "color": (98, 104, 132)}
TAGS = {"category": "npc",
        "race": "human",
        "creature_type": "humanoid",
        "role": "commander",
        "weapons": ["greatsword", "longbow"],
        "gear": ["plate armor", "cape", "drum", "map", "chessmen", "star of an order"],
        "armor": "plate",
        "features": ["beard", "acorn", "drum used as a table"],
        "pose": "bent over a map on a drumhead, moving a chess knight, the other hand on the pommel of a greatsword"}
INFO = {}


def build():
    return rustmodel.build("warrior_commander", INFO)  # dnd-models/src/models/warrior_commander.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/warrior_commander.py",
#  "items": [
#   {"id": "detail:warrior_commander", "name": "Warrior Commander", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 28.2, "hp": 161, "armor_class": 18, "challenge": 10.0, "stat_block": "Warrior Commander (Monster Manual 2024)", "engraved": "HP 161",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["grassland", "hills", "urban"],
#     "features": ["acorn", "beard", "drum used as a table"],
#     "gear": ["cape", "chessmen", "drum", "map", "plate armor", "star of an order"],
#     "pose": ["bent over a map on a drumhead, moving a chess knight, the other hand on the pommel of a greatsword"],
#     "race": ["human"],
#     "role": ["commander"],
#     "weapons": ["greatsword", "longbow"]}}
#  ]}
# ///

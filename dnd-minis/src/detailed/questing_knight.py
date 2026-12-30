"""Questing Knight (#1061), Medium, 25 mm base: the end of the quest.

It took so long that the beard has reached the belt, but here is the grail at last. A frog lives in it, and does not look as if it meant
to move. Behind the knight the phantom steed has put its head out of the mist and is eating the map.

Old face in a helmet with the visor up, a beard down the breastplate; full plate, a satchel with a pilgrim's shell, a longbow on the back,
a greatsword over the right shoulder. Base: mist.

Size, hit points 202, armor class 18 and challenge 12 from the Monster Manual (2024), as listed on aidedd.org; no such stat block in SRD
5.1 or 5.2. Greatsword, Longbow and Plate Armor are the gear of the stat block, Phantom Steed is one of its spells, and the recovery of an
artifact one of the quests in its description.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Questing Knight", "diam": 25.0, "size": "M", "height": 30.2, "color": (176, 180, 188)}
TAGS = {"category": "npc",
        "race": "human",
        "creature_type": "humanoid",
        "role": "knight errant",
        "weapons": ["greatsword", "longbow"],
        "gear": ["grail", "satchel", "map"],
        "armor": "plate",
        "features": ["long beard", "raised visor", "frog in the grail", "phantom steed"],
        "pose": "greatsword over the shoulder, looking into a chalice held up in the other hand"}
INFO = {}


def build():
    return rustmodel.build("questing_knight", INFO)  # dnd-models/src/models/questing_knight.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/questing_knight.py",
#  "items": [
#   {"id": "detail:questing_knight", "name": "Questing Knight", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 30.2, "hp": 202, "armor_class": 18, "challenge": 12.0, "stat_block": "Questing Knight (Monster Manual 2024)", "engraved": "HP 202",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "radiant", "slashing"],
#     "environment": ["any"],
#     "features": ["frog in the grail", "long beard", "phantom steed", "raised visor"],
#     "gear": ["grail", "map", "satchel"],
#     "pose": ["greatsword over the shoulder, looking into a chalice held up in the other hand"],
#     "race": ["human"],
#     "role": ["knight errant"],
#     "weapons": ["greatsword", "longbow"]}}
#  ]}
# ///

"""Spy Master (#1080), Medium, 25 mm base: every pigeon in the city reports to someone.

High over the street, one boot on a chimney, the spy master takes the evening's message from the last pigeon home. The rapier drips
on the tiles, and a smoke bomb behind the coat is already burning: the way out is part of the plan.

Wide hat low over a face nobody can describe afterwards, collar turned up to the jaw, a long coat open in front, high boots, two
sealed letters in the belt, a hand crossbow across the small of the back.

Hit points 137, armor class 19 and challenge 10 from the Monster Manual (2024), as listed on aidedd.org; no such stat block in SRD
5.1 or 5.2. Rapier, hand crossbow and smoke bomb are in the stat block; the scene is an original design.
Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Spy Master", "diam": 25.0, "size": "M", "height": 29.1, "color": (70, 78, 92)}
TAGS = {"category": "npc",
        "race": "human",
        "creature_type": "humanoid",
        "role": "spy",
        "weapons": ["rapier", "hand crossbow"],
        "gear": ["wide hat", "long coat", "boots", "letters", "smoke bomb", "gauntlets"],
        "armor": "none",
        "features": ["carrier pigeon with a letter", "tiled roof", "chimney", "smoke", "poison dripping from the blade"],
        "pose": "one foot on a chimney, a pigeon on the raised fist, rapier pointing down"}
INFO = {}


def build():
    return rustmodel.build("spy_master", INFO)  # dnd-models/src/models/spy_master.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/spy_master.py",
#  "items": [
#   {"id": "detail:spy_master", "name": "Spy Master", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 29.1, "hp": 137, "armor_class": 19, "challenge": 10.0, "stat_block": "Spy Master (Monster Manual 2024)", "engraved": "HP 137",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "poison"],
#     "environment": ["urban"],
#     "features": ["carrier pigeon with a letter", "chimney", "poison dripping from the blade", "smoke", "tiled roof"],
#     "gear": ["boots", "gauntlets", "letters", "long coat", "smoke bomb", "wide hat"],
#     "pose": ["one foot on a chimney, a pigeon on the raised fist, rapier pointing down"],
#     "race": ["human"],
#     "role": ["spy"],
#     "weapons": ["hand crossbow", "rapier"]}}
#  ]}
# ///

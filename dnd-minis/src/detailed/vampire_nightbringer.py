"""Vampire Nightbringer (#1083), Medium, 25 mm base: the lamplighter's worst evening.

It rises out of its own shadow and pinches out the street lamp between its claws. From the hips down it is a twist of darkness;
where its cloak ends, the bats begin.

Open jaws with fangs, long hair in the night wind, ribs that show through the coat, torn sleeves, long claws, a high collar, a lamp
whose flame bends away; a pool of shadow runs out over the cobbles.

Hit points 142, armor class 16 and challenge 8 from the Monster Manual (2024), as listed on aidedd.org; no such stat block in SRD
5.1 or 5.2. It hovers and fights with bite and shadow in the stat block; the scene is an original design.
Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Vampire Nightbringer", "diam": 25.0, "size": "M", "height": 30.8, "color": (52, 46, 74)}
TAGS = {"category": "monster",
        "race": "vampire",
        "creature_type": "undead",
        "role": "stalker",
        "weapons": ["claws", "fangs"],
        "gear": ["cloak", "high collar"],
        "armor": "none",
        "features": ["body of smoke", "bats", "street lamp", "pool of shadow", "long hair", "fangs"],
        "pose": "hovering, one hand closing over a lamp, the other set of claws spread"}
INFO = {}


def build():
    return rustmodel.build("vampire_nightbringer", INFO)  # dnd-models/src/models/vampire_nightbringer.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/vampire_nightbringer.py",
#  "items": [
#   {"id": "detail:vampire_nightbringer", "name": "Vampire Nightbringer", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.8, "hp": 142, "armor_class": 16, "challenge": 8.0, "stat_block": "Vampire Nightbringer (Monster Manual 2024)", "engraved": "HP 142",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["cold", "necrotic", "piercing", "slashing"],
#     "environment": ["shadowfell", "underdark", "urban"],
#     "features": ["bats", "body of smoke", "fangs", "long hair", "pool of shadow", "street lamp"],
#     "gear": ["cloak", "high collar"],
#     "immunity": ["cold", "necrotic"],
#     "pose": ["hovering, one hand closing over a lamp, the other set of claws spread"],
#     "race": ["vampire"],
#     "role": ["stalker"],
#     "weapons": ["claws", "fangs"]}}
#  ]}
# ///

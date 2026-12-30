"""Adult Copper Dragon (#1037), Huge, 50 mm base: a copper dragon standing on all fours on a hilltop, the neck in an
S, wings raised, the right forefoot flat on a weathered block of stone with spirals cut into it. Long segmented
horns sweep straight back off a heavy brow.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young Copper Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`). Huge figures use the 50 mm base, as the Purple Worm
and the Tarrasque do; the dragon fills it to the rim and grows upward.

Base: rocky hilltop with a jester's lute and belled cap, the coins thrown to him, a cairn, boulders with threads
of copper in them and tufts of grass.

Engraved HP 184 (SRD 5.2 Adult Copper Dragon).

Conventions: millimeters, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Adult Copper Dragon", "diam": 50.0, "size": "L", "height": 33.0, "color": (176, 96, 60)}
TAGS = {"category": "monster",
        "race": "adult copper dragon",
        "creature_type": "dragon",
        "role": "dragon",
        "weapons": [],
        "gear": ["carved stone", "lute", "jester's cap", "cairn", "boulders", "coins"],
        "armor": "none",
        "features": ["segmented horns", "heavy brow", "open mouth", "scales", "wings", "claws", "tail", "spines", "spirals", "grass"],
        "pose": "standing, one forefoot on a carved stone"}
INFO = {}


def build():
    return rustmodel.build("adult_copper_dragon", INFO)  # dnd-models/src/models/adult_copper_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/adult_copper_dragon.py",
#  "items": [
#   {"id": "detail:adult_copper_dragon", "name": "Adult Copper Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "hp": 184, "armor_class": 18, "challenge": 14.0, "stat_block": "Adult Copper Dragon (SRD 5.1)", "engraved": "HP 184",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["acid", "bludgeoning", "piercing", "slashing"],
#     "environment": ["hills"],
#     "features": ["claws", "grass", "heavy brow", "open mouth", "scales", "segmented horns", "spines", "spirals", "tail", "wings"],
#     "gear": ["boulders", "cairn", "carved stone", "coins", "jester's cap", "lute"],
#     "immunity": ["acid"],
#     "pose": ["standing, one forefoot on a carved stone"],
#     "race": ["adult copper dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

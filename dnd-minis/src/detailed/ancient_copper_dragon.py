"""Ancient Copper Dragon, Gargantuan, 50 mm base: a copper dragon crouching on a crag with all four feet at its
rim, the head thrust forward, the tail wound round the rock down to the ground, a hole in each wing. Long
segmented horns sweep straight back off a heavy brow ridge.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young Copper Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`). Gargantuan figures use the 50 mm base, as the
Purple Worm and the Tarrasque do; the dragon fills it to the rim and grows upward.

Base: the crag in tilted strata with two veins of copper nuggets; six stacked bars, a heap of coins with a
goblet, a pickaxe on a boulder, a miner's lantern and tufts of grass.

Engraved HP 367 (SRD 5.2 Ancient Copper Dragon).

Conventions: millimeters, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ancient Copper Dragon", "diam": 50.0, "size": "L", "height": 48.0, "color": (176, 96, 60)}
TAGS = {"category": "monster",
        "race": "ancient copper dragon",
        "creature_type": "dragon",
        "role": "dragon",
        "weapons": [],
        "gear": ["copper bars", "coins", "goblet", "pickaxe", "lantern"],
        "armor": "none",
        "features": ["segmented horns", "heavy brow", "open mouth", "scales", "wings", "claws", "tail",
                     "spines", "torn wings", "copper nuggets", "crag"],
        "pose": "perched on a crag"}
INFO = {}


def build():
    return rustmodel.build("ancient_copper_dragon", INFO)  # dnd-models/src/models/ancient_copper_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ancient_copper_dragon.py",
#  "items": [
#   {"id": "detail:ancient_copper_dragon", "name": "Ancient Copper Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 48.0, "hp": 367, "armor_class": 21, "challenge": 21.0, "stat_block": "Ancient Copper Dragon (SRD 5.2)", "engraved": "HP 367",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["acid", "psychic", "slashing"],
#     "environment": ["hills"],
#     "features": ["claws", "copper nuggets", "crag", "heavy brow", "open mouth", "scales", "segmented horns", "spines", "tail", "torn wings", "wings"],
#     "gear": ["coins", "copper bars", "goblet", "lantern", "pickaxe"],
#     "immunity": ["acid"],
#     "pose": ["perched on a crag"],
#     "race": ["ancient copper dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

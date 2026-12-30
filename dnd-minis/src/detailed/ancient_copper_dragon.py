"""Ancient Copper Dragon (#1037), Gargantuan, 50 mm base: a copper dragon crouching on a crag with all four feet at
its rim, the head thrust forward, the tail wound round the rock down to the ground. Long segmented horns sweep
straight back off a heavy brow.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young Copper Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`). Gargantuan figures use the 50 mm base, as the Purple Worm
and the Tarrasque do; the dragon fills it to the rim and grows upward.

Base: the crag in tilted beds of rock with veins and nuggets of copper; at its foot the timbered adit of a mine
with rails and a cart full of ore, a heap of copper coins with ingots, a miner's lantern, a pickaxe in a boulder
and scree.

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
        "gear": ["crag", "mine adit", "mine cart", "pickaxe", "coins", "ingots", "lantern"],
        "armor": "none",
        "features": ["segmented horns", "heavy brow", "open mouth", "scales", "wings", "claws", "tail", "spines", "copper veins", "rails", "grass"],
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
#     "features": ["claws", "copper veins", "grass", "heavy brow", "open mouth", "rails", "scales", "segmented horns", "spines", "tail", "wings"],
#     "gear": ["coins", "crag", "ingots", "lantern", "mine adit", "mine cart", "pickaxe"],
#     "immunity": ["acid"],
#     "pose": ["perched on a crag"],
#     "race": ["ancient copper dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

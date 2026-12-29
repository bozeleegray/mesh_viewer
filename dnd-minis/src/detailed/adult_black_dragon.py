"""Adult Black Dragon, Huge, 50 mm base: a black dragon standing on all fours in its swamp, the neck in an S, wings
raised, the right forefoot on the toppled, half-sunk head of a stone king, which its acid has begun to melt.
Forward-curving ringed horns frame a gaunt, skull-like face with deep-sunk eye sockets.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young Black Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`). Huge figures use the 50 mm base, as the Purple Worm
and the Tarrasque do; the dragon fills it to the rim and grows upward.

Base: swamp ground with a fallen, fluted column drum, bulrushes, skulls, an empty great helm and rings where
drops have fallen.

Engraved HP 195 (SRD 5.2 Adult Black Dragon).

Conventions: millimeters, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Adult Black Dragon", "diam": 50.0, "size": "L", "height": 33.0, "color": (40, 40, 44)}
TAGS = {"category": "monster",
        "race": "adult black dragon",
        "creature_type": "dragon",
        "role": "dragon",
        "weapons": [],
        "gear": ["stone head", "column drum", "great helm", "skulls"],
        "armor": "none",
        "features": ["forward-curving horns", "skull-like face", "open mouth", "scales", "wings", "claws", "tail", "spines", "melting stone", "bulrushes"],
        "pose": "standing, one forefoot on a stone head"}
INFO = {}


def build():
    return rustmodel.build("adult_black_dragon", INFO)  # dnd-models/src/models/adult_black_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/adult_black_dragon.py",
#  "items": [
#   {"id": "detail:adult_black_dragon", "name": "Adult Black Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "hp": 195, "armor_class": 19, "challenge": 14.0, "stat_block": "Adult Black Dragon (SRD 5.1)", "engraved": "HP 195",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["acid", "bludgeoning", "piercing", "slashing"],
#     "environment": ["swamp"],
#     "features": ["bulrushes", "claws", "forward-curving horns", "melting stone", "open mouth", "scales", "skull-like face", "spines", "tail", "wings"],
#     "gear": ["column drum", "great helm", "skulls", "stone head"],
#     "immunity": ["acid"],
#     "pose": ["standing, one forefoot on a stone head"],
#     "race": ["adult black dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

"""Ancient Red Dragon, Gargantuan, 50 mm base: a red dragon perched on a plug of cooled lava with all four feet at
its rim, the head thrust forward, the tail wound round the plug down to the ground, holes in its wings, two
broken lances in its shoulder and an arrow in its neck. Two long, ringed horns sweep back over rows of small
brow and cheek horns, with a crest of spikes along the skull.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young Red Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`); much of the scenery is in `kits::dragon_lairs`.
Gargantuan figures use the 50 mm base, as the Purple Worm and the Tarrasque do; the dragon fills it to the rim
and grows upward.

Base: the plug in ropes and lobes with fresh lava running down it; two heaps of coins with a sword, two goblets,
a crown and a shield, skulls, and two smoking vents.

Engraved HP 507 (SRD 5.2 Ancient Red Dragon).

Conventions: millimeters, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ancient Red Dragon", "diam": 50.0, "size": "L", "height": 48.0, "color": (150, 52, 40)}
TAGS = {"category": "monster",
        "race": "ancient red dragon",
        "creature_type": "dragon",
        "role": "dragon",
        "weapons": [],
        "gear": ["lava plug", "coins", "crown", "goblets", "sword", "shield", "skulls"],
        "armor": "none",
        "features": ["horn crown", "cheek horns", "head spikes", "open mouth", "scales", "wings", "claws", "tail", "spines", "torn wings", "broken lances", "lava streams", "vents"],
        "pose": "perched on a lava plug"}
INFO = {}


def build():
    return rustmodel.build("ancient_red_dragon", INFO)  # dnd-models/src/models/ancient_red_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ancient_red_dragon.py",
#  "items": [
#   {"id": "detail:ancient_red_dragon", "name": "Ancient Red Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 48.0, "hp": 507, "armor_class": 22, "challenge": 24.0, "stat_block": "Ancient Red Dragon (SRD 5.2)", "engraved": "HP 507",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["fire", "slashing"],
#     "environment": ["hills", "mountain"],
#     "features": ["broken lances", "cheek horns", "claws", "head spikes", "horn crown", "lava streams", "open mouth", "scales", "spines", "tail", "torn wings", "vents", "wings"],
#     "gear": ["coins", "crown", "goblets", "lava plug", "shield", "skulls", "sword"],
#     "immunity": ["fire"],
#     "pose": ["perched on a lava plug"],
#     "race": ["ancient red dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

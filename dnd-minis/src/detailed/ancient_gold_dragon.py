"""Ancient Gold Dragon, Gargantuan, 50 mm base: a gold dragon crouching on the stump of a temple column with all
four feet at its rim, the head thrust forward, the tail wound round the column down to the ground. Swept-back
horns, whiskers at the snout and jaw, soft frills behind the cheeks.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young Gold Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`). Gargantuan figures use the 50 mm base, as the
Purple Worm and the Tarrasque do; the dragon fills it to the rim and grows upward.

Base: the fluted column on its plinth, three heaps of coins and pearls with a goblet and a crown on them, a
strongbox and tufts of grass.

Engraved HP 546 (SRD 5.2 Ancient Gold Dragon).

Conventions: millimeters, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ancient Gold Dragon", "diam": 50.0, "size": "L", "height": 48.0, "color": (212, 170, 70)}
TAGS = {"category": "monster",
        "race": "ancient gold dragon",
        "creature_type": "dragon",
        "role": "dragon",
        "weapons": [],
        "gear": ["column", "coins", "pearls", "crown", "goblet", "strongbox"],
        "armor": "none",
        "features": ["swept-back horns", "whiskers", "soft frills", "open mouth", "scales", "wings", "claws",
                     "tail", "spines"],
        "pose": "perched on a broken column"}
INFO = {}


def build():
    return rustmodel.build("ancient_gold_dragon", INFO)  # dnd-models/src/models/ancient_gold_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ancient_gold_dragon.py",
#  "items": [
#   {"id": "detail:ancient_gold_dragon", "name": "Ancient Gold Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 48.0, "hp": 546, "armor_class": 22, "challenge": 24.0, "stat_block": "Ancient Gold Dragon (SRD 5.1)", "engraved": "HP 546",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["bludgeoning", "fire", "piercing", "slashing"],
#     "environment": ["forest", "grassland"],
#     "features": ["claws", "open mouth", "scales", "soft frills", "spines", "swept-back horns", "tail", "whiskers", "wings"],
#     "gear": ["coins", "column", "crown", "goblet", "pearls", "strongbox"],
#     "immunity": ["fire"],
#     "pose": ["perched on a broken column"],
#     "race": ["ancient gold dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

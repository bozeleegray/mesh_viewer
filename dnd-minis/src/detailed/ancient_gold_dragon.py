"""Ancient Gold Dragon (#1038), Gargantuan, 50 mm base: a gold dragon crouching on a small round temple with all four
feet at its rim, the head thrust forward, the tail wound round the columns down to the ground. Whiskers trail from
snout and jaw, swept ringed horns and soft frills frame the head.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young Gold Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`). Gargantuan figures use the 50 mm base, as the Purple Worm
and the Tarrasque do; the dragon fills it to the rim and grows upward.

Base: the temple with twelve engaged, fluted columns, a stepped foot, a niche with a burning lamp and steps up to
it; a fire bowl on three legs, two heaps of coins with sword, crown, goblet, pearls and jewel, a vase and a fallen
piece of the cornice.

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
        "gear": ["temple", "fire bowl", "coins", "sword", "crown", "vase", "oil lamp", "goblet"],
        "armor": "none",
        "features": ["whiskers", "swept horns", "frills", "open mouth", "scales", "wings", "claws", "tail", "spines", "fluted columns", "flames", "grass"],
        "pose": "perched on a round temple"}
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
#     "features": ["claws", "flames", "fluted columns", "frills", "grass", "open mouth", "scales", "spines", "swept horns", "tail", "whiskers", "wings"],
#     "gear": ["coins", "crown", "fire bowl", "goblet", "oil lamp", "sword", "temple", "vase"],
#     "immunity": ["fire"],
#     "pose": ["perched on a round temple"],
#     "race": ["ancient gold dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

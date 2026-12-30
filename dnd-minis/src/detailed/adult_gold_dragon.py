"""Adult Gold Dragon (#1038), Huge, 50 mm base: a gold dragon standing on all fours in a meadow, the neck in an S,
wings raised, the right forefoot flat on the lid of an iron-banded chest. Whiskers trail from snout and jaw, swept
ringed horns and soft frills frame the head.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young Gold Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`). Huge figures use the 50 mm base, as the Purple Worm
and the Tarrasque do; the dragon fills it to the rim and grows upward.

Base: meadow with two heaps of coins, a crown, a goblet, a string of pearls, a stack of three books, a sheaf of
wheat, flowers and grass.

Engraved HP 243 (SRD 5.2 Adult Gold Dragon).

Conventions: millimeters, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Adult Gold Dragon", "diam": 50.0, "size": "L", "height": 33.0, "color": (212, 170, 70)}
TAGS = {"category": "monster",
        "race": "adult gold dragon",
        "creature_type": "dragon",
        "role": "dragon",
        "weapons": [],
        "gear": ["chest", "coins", "crown", "goblet", "pearls", "books", "sheaf of wheat"],
        "armor": "none",
        "features": ["whiskers", "swept horns", "frills", "open mouth", "scales", "wings", "claws", "tail", "spines", "flowers", "grass"],
        "pose": "standing, one forefoot on a chest"}
INFO = {}


def build():
    return rustmodel.build("adult_gold_dragon", INFO)  # dnd-models/src/models/adult_gold_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/adult_gold_dragon.py",
#  "items": [
#   {"id": "detail:adult_gold_dragon", "name": "Adult Gold Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "hp": 243, "armor_class": 19, "challenge": 17.0, "stat_block": "Adult Gold Dragon (SRD 5.2)", "engraved": "HP 243",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["fire", "force", "slashing"],
#     "environment": ["forest", "grassland"],
#     "features": ["claws", "flowers", "frills", "grass", "open mouth", "scales", "spines", "swept horns", "tail", "whiskers", "wings"],
#     "gear": ["books", "chest", "coins", "crown", "goblet", "pearls", "sheaf of wheat"],
#     "immunity": ["fire"],
#     "pose": ["standing, one forefoot on a chest"],
#     "race": ["adult gold dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

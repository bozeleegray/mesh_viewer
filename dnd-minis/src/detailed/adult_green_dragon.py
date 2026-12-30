"""Adult Green Dragon (#1039), Huge, 50 mm base: a green dragon standing on all fours in the forest, the neck in an
S, wings raised, the right forefoot flat on a tree stump that still holds the woodcutter's axe. Horns sweep back
from the head.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young Green Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`). Huge figures use the 50 mm base, as the Purple Worm
and the Tarrasque do; the dragon fills it to the rim and grows upward.

Base: forest floor with the stump, its growth rings, roots and shelf fungus, the woodcutter's empty boots, a skull
under a root, broad-leaved plants, toadstools, fallen leaves and stones.

Engraved HP 207 (SRD 5.2 Adult Green Dragon).

Conventions: millimeters, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Adult Green Dragon", "diam": 50.0, "size": "L", "height": 33.0, "color": (96, 122, 86)}
TAGS = {"category": "monster",
        "race": "adult green dragon",
        "creature_type": "dragon",
        "role": "dragon",
        "weapons": [],
        "gear": ["tree stump", "axe", "empty boots", "skull", "fallen leaves"],
        "armor": "none",
        "features": ["horns", "open mouth", "scales", "wings", "claws", "tail", "spines", "toadstools", "shelf fungus", "broad leaves"],
        "pose": "standing, one forefoot on a tree stump"}
INFO = {}


def build():
    return rustmodel.build("adult_green_dragon", INFO)  # dnd-models/src/models/adult_green_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/adult_green_dragon.py",
#  "items": [
#   {"id": "detail:adult_green_dragon", "name": "Adult Green Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "hp": 207, "armor_class": 19, "challenge": 15.0, "stat_block": "Adult Green Dragon (SRD 5.1)", "engraved": "HP 207",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["bludgeoning", "piercing", "poison", "slashing"],
#     "environment": ["forest"],
#     "features": ["broad leaves", "claws", "horns", "open mouth", "scales", "shelf fungus", "spines", "tail", "toadstools", "wings"],
#     "gear": ["axe", "empty boots", "fallen leaves", "skull", "tree stump"],
#     "immunity": ["poison"],
#     "pose": ["standing, one forefoot on a tree stump"],
#     "race": ["adult green dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

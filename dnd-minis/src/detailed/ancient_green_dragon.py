"""Ancient Green Dragon (#1039), Gargantuan, 50 mm base: a green dragon crouching on the broken trunk of a giant tree
with all four feet at its rim, the head thrust forward, the tail wound round the trunk down to the ground, holes
in its wings and three elven arrows in its shoulder. Horns sweep back from the head.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young Green Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`). Gargantuan figures use the 50 mm base, as the Purple Worm
and the Tarrasque do; the dragon fills it to the rim and grows upward.

Base: the trunk in deep bark with roots, lianas and shelf fungus, a hollow full of skulls at its front; a leaf-
shaped shield, a crested helm, a quiver with arrows, a ring of toadstools, broad-leaved plants and stones.

Engraved HP 402 (SRD 5.2 Ancient Green Dragon).

Conventions: millimeters, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ancient Green Dragon", "diam": 50.0, "size": "L", "height": 48.0, "color": (96, 122, 86)}
TAGS = {"category": "monster",
        "race": "ancient green dragon",
        "creature_type": "dragon",
        "role": "dragon",
        "weapons": [],
        "gear": ["tree trunk", "skulls", "leaf-shaped shield", "helm", "quiver"],
        "armor": "none",
        "features": ["horns", "open mouth", "scales", "wings", "claws", "tail", "spines", "torn wings", "arrows", "toadstools", "shelf fungus", "lianas", "broad leaves"],
        "pose": "perched on a broken tree trunk"}
INFO = {}


def build():
    return rustmodel.build("ancient_green_dragon", INFO)  # dnd-models/src/models/ancient_green_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ancient_green_dragon.py",
#  "items": [
#   {"id": "detail:ancient_green_dragon", "name": "Ancient Green Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 48.0, "hp": 402, "armor_class": 21, "challenge": 22.0, "stat_block": "Ancient Green Dragon (SRD 5.2)", "engraved": "HP 402",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["poison", "slashing"],
#     "environment": ["forest"],
#     "features": ["arrows", "broad leaves", "claws", "horns", "lianas", "open mouth", "scales", "shelf fungus", "spines", "tail", "toadstools", "torn wings", "wings"],
#     "gear": ["helm", "leaf-shaped shield", "quiver", "skulls", "tree trunk"],
#     "immunity": ["poison"],
#     "pose": ["perched on a broken tree trunk"],
#     "race": ["ancient green dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

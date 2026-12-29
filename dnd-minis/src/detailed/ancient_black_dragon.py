"""Ancient Black Dragon, Gargantuan, 50 mm base: a black dragon crouching on the stump of a watchtower with all
four feet at its rim, the head thrust forward, the tail wound round the tower down to the ground, holes in its
wings and two broken spears in its shoulder. Forward-curving ringed horns frame a gaunt, skull-like face with
deep-sunk eye sockets.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young Black Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`). Gargantuan figures use the 50 mm base, as the
Purple Worm and the Tarrasque do; the dragon fills it to the rim and grows upward.

Base: the tower in courses of stone with arrow slits, creepers and cords of melted stone; fallen blocks, skulls,
a breastplate with a hole eaten through it, a sword and a seething pool.

Engraved HP 367 (SRD 5.2 Ancient Black Dragon).

Conventions: millimeters, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ancient Black Dragon", "diam": 50.0, "size": "L", "height": 48.0, "color": (40, 40, 44)}
TAGS = {"category": "monster",
        "race": "ancient black dragon",
        "creature_type": "dragon",
        "role": "dragon",
        "weapons": [],
        "gear": ["tower", "skulls", "breastplate", "sword"],
        "armor": "none",
        "features": ["forward-curving horns", "skull-like face", "open mouth", "scales", "wings", "claws", "tail", "spines", "torn wings", "broken spears", "creepers"],
        "pose": "perched on a broken tower"}
INFO = {}


def build():
    return rustmodel.build("ancient_black_dragon", INFO)  # dnd-models/src/models/ancient_black_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ancient_black_dragon.py",
#  "items": [
#   {"id": "detail:ancient_black_dragon", "name": "Ancient Black Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 48.0, "hp": 367, "armor_class": 22, "challenge": 21.0, "stat_block": "Ancient Black Dragon (SRD 5.1)", "engraved": "HP 367",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["acid", "bludgeoning", "piercing", "slashing"],
#     "environment": ["swamp"],
#     "features": ["broken spears", "claws", "creepers", "forward-curving horns", "open mouth", "scales", "skull-like face", "spines", "tail", "torn wings", "wings"],
#     "gear": ["breastplate", "skulls", "sword", "tower"],
#     "immunity": ["acid"],
#     "pose": ["perched on a broken tower"],
#     "race": ["ancient black dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

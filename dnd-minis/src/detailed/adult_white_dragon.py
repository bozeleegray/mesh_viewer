"""Adult White Dragon, Huge, 50 mm base: a white dragon standing on all fours in the snow, the neck in an S, wings
raised, jaws open, the right forefoot on a block of ice in which it keeps a frozen warrior. A frill webbed
between spines runs down the back of the head, over small swept horns and a blunt, beaked snout.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young White Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`); the scenery uses `kits::dragon_peaks`. Huge figures
use the 50 mm base, as the Purple Worm and the Tarrasque do; the dragon fills it to the rim and grows upward.

Base: drifted snow and clusters of ice crystals; the warrior's skull, fingers and sword stick out of the block,
which has icicles; the skull, tusks, ribs and a bone of a mammoth; a round shield and a cask.

Engraved HP 200 (SRD 5.2 Adult White Dragon).

Conventions: millimeters, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Adult White Dragon", "diam": 50.0, "size": "L", "height": 33.0, "color": (220, 226, 232)}
TAGS = {"category": "monster",
        "race": "adult white dragon",
        "creature_type": "dragon",
        "role": "dragon",
        "weapons": [],
        "gear": ["ice block", "skull", "sword", "mammoth skeleton", "shield", "ice crystals", "cask"],
        "armor": "none",
        "features": ["crest frill", "beaked snout", "open mouth", "scales", "wings", "claws", "tail", "spines", "snow", "icicles"],
        "pose": "standing, one forefoot on a block of ice"}
INFO = {}


def build():
    return rustmodel.build("adult_white_dragon", INFO)  # dnd-models/src/models/adult_white_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/adult_white_dragon.py",
#  "items": [
#   {"id": "detail:adult_white_dragon", "name": "Adult White Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "hp": 200, "armor_class": 18, "challenge": 13.0, "stat_block": "Adult White Dragon (SRD 5.1)", "engraved": "HP 200",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["bludgeoning", "cold", "piercing", "slashing"],
#     "environment": ["arctic"],
#     "features": ["beaked snout", "claws", "crest frill", "icicles", "open mouth", "scales", "snow", "spines", "tail", "wings"],
#     "gear": ["cask", "ice block", "ice crystals", "mammoth skeleton", "shield", "skull", "sword"],
#     "immunity": ["cold"],
#     "pose": ["standing, one forefoot on a block of ice"],
#     "race": ["adult white dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

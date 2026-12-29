"""Adult White Dragon, Huge, 50 mm base: a white dragon standing on all fours on the ice, the neck in an S, wings
raised, the right forefoot on a block of ice in which a warrior is frozen, face and sword hand standing out of
it. A crest frill webbed between spines sweeps back from the brow over small swept horns and a blunt, beaked
snout.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young White Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`); much of the scenery is in `kits::dragon_lairs`.
Huge figures use the 50 mm base, as the Purple Worm and the Tarrasque do; the dragon fills it to the rim and
grows upward.

Base: snow with a sled that still carries its cask, a shield, a spear shaft, two skulls and a bone, and two
clusters of ice spikes.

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
        "gear": ["ice block", "frozen warrior", "sled", "cask", "shield", "skulls"],
        "armor": "none",
        "features": ["crest frill", "beaked snout", "open mouth", "scales", "wings", "claws", "tail", "spines", "ice spikes", "snow"],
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
#     "features": ["beaked snout", "claws", "crest frill", "ice spikes", "open mouth", "scales", "snow", "spines", "tail", "wings"],
#     "gear": ["cask", "frozen warrior", "ice block", "shield", "skulls", "sled"],
#     "immunity": ["cold"],
#     "pose": ["standing, one forefoot on a block of ice"],
#     "race": ["adult white dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

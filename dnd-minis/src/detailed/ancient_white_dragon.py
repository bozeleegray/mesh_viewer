"""Ancient White Dragon, Gargantuan, 50 mm base: a white dragon perched on a tower of glacier ice with all four
feet at its rim, the head thrust forward, the tail wound round the ice down to the ground, holes in its wings,
two broken harpoons in its shoulder and an arrow in its neck. A crest frill webbed between spines sweeps back
from the brow over small swept horns and a blunt, beaked snout.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young White Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`); much of the scenery is in `kits::dragon_lairs`.
Gargantuan figures use the 50 mm base, as the Purple Worm and the Tarrasque do; the dragon fills it to the rim
and grows upward.

Base: the ice in storeys of flat faces with icicles under the rim; snow with the skull, tusks and ribs of a
mammoth, a sword, a shield, two skulls and clusters of ice spikes.

Engraved HP 333 (SRD 5.2 Ancient White Dragon).

Conventions: millimeters, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ancient White Dragon", "diam": 50.0, "size": "L", "height": 48.0, "color": (220, 226, 232)}
TAGS = {"category": "monster",
        "race": "ancient white dragon",
        "creature_type": "dragon",
        "role": "dragon",
        "weapons": [],
        "gear": ["ice tower", "mammoth skull", "tusks", "ribs", "sword", "shield", "skulls"],
        "armor": "none",
        "features": ["crest frill", "beaked snout", "open mouth", "scales", "wings", "claws", "tail", "spines", "torn wings", "broken harpoons", "icicles", "ice spikes"],
        "pose": "perched on a tower of ice"}
INFO = {}


def build():
    return rustmodel.build("ancient_white_dragon", INFO)  # dnd-models/src/models/ancient_white_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ancient_white_dragon.py",
#  "items": [
#   {"id": "detail:ancient_white_dragon", "name": "Ancient White Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 48.0, "hp": 333, "armor_class": 20, "challenge": 20.0, "stat_block": "Ancient White Dragon (SRD 5.1)", "engraved": "HP 333",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["bludgeoning", "cold", "piercing", "slashing"],
#     "environment": ["arctic"],
#     "features": ["beaked snout", "broken harpoons", "claws", "crest frill", "ice spikes", "icicles", "open mouth", "scales", "spines", "tail", "torn wings", "wings"],
#     "gear": ["ice tower", "mammoth skull", "ribs", "shield", "skulls", "sword", "tusks"],
#     "immunity": ["cold"],
#     "pose": ["perched on a tower of ice"],
#     "race": ["ancient white dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

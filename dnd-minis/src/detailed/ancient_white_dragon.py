"""Ancient White Dragon, Gargantuan, 50 mm base: a white dragon perched on a pillar of glacier ice with all four
feet at its rim, the head thrust forward with jaws open, the tail wound round the ice, holes in its wings, three
harpoons in its hide. A frill webbed between spines runs down the back of the head, over small swept horns and a
blunt, beaked snout.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young White Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`); the scenery uses `kits::dragon_peaks`. Gargantuan
figures use the 50 mm base, as the Purple Worm and the Tarrasque do; the dragon fills it to the rim and grows
upward.

Base: floes with clusters of ice crystals; the bow of a longship with a scrolled stem and a shield on its side is
frozen into the foot of the pillar; icicles under the rim; three skulls set out in the ice and a sword standing in
it.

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
        "gear": ["glacier", "longship bow", "shield", "skulls", "harpoons", "ice crystals", "sword"],
        "armor": "none",
        "features": ["crest frill", "beaked snout", "open mouth", "scales", "wings", "claws", "tail", "spines", "torn wings", "icicles", "ice floes"],
        "pose": "perched on a pillar of ice"}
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
#     "features": ["beaked snout", "claws", "crest frill", "ice floes", "icicles", "open mouth", "scales", "spines", "tail", "torn wings", "wings"],
#     "gear": ["glacier", "harpoons", "ice crystals", "longship bow", "shield", "skulls", "sword"],
#     "immunity": ["cold"],
#     "pose": ["perched on a pillar of ice"],
#     "race": ["ancient white dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

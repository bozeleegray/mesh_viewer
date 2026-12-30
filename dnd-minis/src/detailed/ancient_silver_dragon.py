"""Ancient Silver Dragon, Gargantuan, 50 mm base: a silver dragon perched on a mountain crag above the clouds with
all four feet at its rim, the head bent down, the tail wound round the rock, holes in its wings, two broken
lances in the right shoulder. A smooth frill webbed between rays sweeps back from the brow, with a second frill
under the chin.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young Silver Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`); the scenery uses `kits::dragon_peaks`. Gargantuan
figures use the 50 mm base, as the Purple Worm and the Tarrasque do; the dragon fills it to the rim and grows
upward.

Base: banks of cloud between lower peaks with firs, the head of a statue in a laurel wreath looking out of them;
before the crag a sword driven into a rock with a wreath on its hilt, and a shield leaning on it.

Engraved HP 468 (SRD 5.2 Ancient Silver Dragon).

Conventions: millimeters, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ancient Silver Dragon", "diam": 50.0, "size": "L", "height": 48.0, "color": (190, 196, 204)}
TAGS = {"category": "monster",
        "race": "ancient silver dragon",
        "creature_type": "dragon",
        "role": "dragon",
        "weapons": [],
        "gear": ["crag", "firs", "sword", "wreath", "shield", "lances", "statue head"],
        "armor": "none",
        "features": ["head frill", "chin frill", "open mouth", "scales", "wings", "claws", "tail", "spines", "torn wings", "clouds"],
        "pose": "perched on a crag"}
INFO = {}


def build():
    return rustmodel.build("ancient_silver_dragon", INFO)  # dnd-models/src/models/ancient_silver_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ancient_silver_dragon.py",
#  "items": [
#   {"id": "detail:ancient_silver_dragon", "name": "Ancient Silver Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 48.0, "hp": 468, "armor_class": 22, "challenge": 23.0, "stat_block": "Ancient Silver Dragon (SRD 5.2)", "engraved": "HP 468",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["cold", "slashing"],
#     "environment": ["mountain", "urban"],
#     "features": ["chin frill", "claws", "clouds", "head frill", "open mouth", "scales", "spines", "tail", "torn wings", "wings"],
#     "gear": ["crag", "firs", "lances", "shield", "statue head", "sword", "wreath"],
#     "immunity": ["cold"],
#     "pose": ["perched on a crag"],
#     "race": ["ancient silver dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

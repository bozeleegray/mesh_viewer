"""Ancient Bronze Dragon, Gargantuan, 50 mm base: a bronze dragon perched on a sea stack of basalt columns with all
four feet at its rim, the head thrust forward, the tail wound round the stack down to the water, holes in its
wings, an old harpoon with a length of its line in the shoulder. Ringed horns sweep back over ridged frills
fanned between horn and jaw, with tendrils under the chin.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young Bronze Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`); the scenery uses `kits::dragon_lairs`. Gargantuan
figures use the 50 mm base, as the Purple Worm and the Tarrasque do; the dragon fills it to the rim and grows
upward.

Base: the six-sided columns, lower ones standing before them; swell and surf with a ship's wheel, a bell,
boulders with barnacles, and starfish on the rock.

Engraved HP 444 (SRD 5.2 Ancient Bronze Dragon).

Conventions: millimeters, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ancient Bronze Dragon", "diam": 50.0, "size": "L", "height": 48.0, "color": (150, 108, 52)}
TAGS = {"category": "monster",
        "race": "ancient bronze dragon",
        "creature_type": "dragon",
        "role": "dragon",
        "weapons": [],
        "gear": ["basalt columns", "ship's wheel", "bell", "harpoon", "starfish"],
        "armor": "none",
        "features": ["ridged frill", "jaw tendrils", "open mouth", "scales", "wings", "claws", "tail", "spines", "torn wings", "surf"],
        "pose": "perched on a sea stack"}
INFO = {}


def build():
    return rustmodel.build("ancient_bronze_dragon", INFO)  # dnd-models/src/models/ancient_bronze_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ancient_bronze_dragon.py",
#  "items": [
#   {"id": "detail:ancient_bronze_dragon", "name": "Ancient Bronze Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 48.0, "hp": 444, "armor_class": 22, "challenge": 22.0, "stat_block": "Ancient Bronze Dragon (SRD 5.1)", "engraved": "HP 444",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["bludgeoning", "lightning", "piercing", "slashing"],
#     "environment": ["coast", "desert"],
#     "features": ["claws", "jaw tendrils", "open mouth", "ridged frill", "scales", "spines", "surf", "tail", "torn wings", "wings"],
#     "gear": ["basalt columns", "bell", "harpoon", "ship's wheel", "starfish"],
#     "immunity": ["lightning"],
#     "pose": ["perched on a sea stack"],
#     "race": ["ancient bronze dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

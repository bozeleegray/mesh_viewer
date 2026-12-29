"""Adult Bronze Dragon, Huge, 50 mm base: a bronze dragon standing on all fours on a beach among the remains of a
ship, the neck in an S, wings raised, the right forefoot on the capstan. Ringed horns sweep back over ridged
frills fanned between horn and jaw, with tendrils under the chin.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young Bronze Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`); the scenery uses `kits::dragon_lairs`. Huge figures
use the 50 mm base, as the Purple Worm and the Tarrasque do; the dragon fills it to the rim and grows upward.

Base: wet sand with a piece of deck under the capstan, the hawser running to the anchor, three ribs of the hull
with two strakes, a cask, starfish, barnacles and a line of surf.

Engraved HP 212 (SRD 5.2 Adult Bronze Dragon).

Conventions: millimeters, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Adult Bronze Dragon", "diam": 50.0, "size": "L", "height": 33.0, "color": (150, 108, 52)}
TAGS = {"category": "monster",
        "race": "adult bronze dragon",
        "creature_type": "dragon",
        "role": "dragon",
        "weapons": [],
        "gear": ["capstan", "anchor", "hull ribs", "cask", "starfish"],
        "armor": "none",
        "features": ["ridged frill", "jaw tendrils", "open mouth", "scales", "wings", "claws", "tail", "spines", "surf"],
        "pose": "standing, one forefoot on a capstan"}
INFO = {}


def build():
    return rustmodel.build("adult_bronze_dragon", INFO)  # dnd-models/src/models/adult_bronze_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/adult_bronze_dragon.py",
#  "items": [
#   {"id": "detail:adult_bronze_dragon", "name": "Adult Bronze Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "hp": 212, "armor_class": 19, "challenge": 15.0, "stat_block": "Adult Bronze Dragon (SRD 5.1)", "engraved": "HP 212",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["bludgeoning", "lightning", "piercing", "slashing"],
#     "environment": ["coast", "desert"],
#     "features": ["claws", "jaw tendrils", "open mouth", "ridged frill", "scales", "spines", "surf", "tail", "wings"],
#     "gear": ["anchor", "capstan", "cask", "hull ribs", "starfish"],
#     "immunity": ["lightning"],
#     "pose": ["standing, one forefoot on a capstan"],
#     "race": ["adult bronze dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

"""Adult Silver Dragon, Huge, 50 mm base: a silver dragon standing on all fours in the snow of a mountain pass, the
neck in an S, wings raised, the head bent down, the right forefoot on a wayside shrine. A smooth frill webbed
between rays sweeps back from the brow, with a second frill under the chin.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young Silver Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`); the scenery uses `kits::dragon_peaks`. Huge figures
use the 50 mm base, as the Purple Worm and the Tarrasque do; the dragon fills it to the rim and grows upward.

Base: drifted snow with firs and capped rocks; the shrine has a bell in its niche and two candles; a traveler's
pack with a bedroll, lantern, cup, staff and ice axe, and the footprints that lead to them.

Engraved HP 216 (SRD 5.2 Adult Silver Dragon).

Conventions: millimeters, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Adult Silver Dragon", "diam": 50.0, "size": "L", "height": 33.0, "color": (190, 196, 204)}
TAGS = {"category": "monster",
        "race": "adult silver dragon",
        "creature_type": "dragon",
        "role": "dragon",
        "weapons": [],
        "gear": ["shrine", "bell", "candles", "backpack", "lantern", "staff", "firs", "ice axe"],
        "armor": "none",
        "features": ["head frill", "chin frill", "open mouth", "scales", "wings", "claws", "tail", "spines", "snow", "footprints"],
        "pose": "standing, one forefoot on a shrine"}
INFO = {}


def build():
    return rustmodel.build("adult_silver_dragon", INFO)  # dnd-models/src/models/adult_silver_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/adult_silver_dragon.py",
#  "items": [
#   {"id": "detail:adult_silver_dragon", "name": "Adult Silver Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "hp": 216, "armor_class": 19, "challenge": 16.0, "stat_block": "Adult Silver Dragon (SRD 5.2)", "engraved": "HP 216",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["cold", "slashing"],
#     "environment": ["mountain", "urban"],
#     "features": ["chin frill", "claws", "footprints", "head frill", "open mouth", "scales", "snow", "spines", "tail", "wings"],
#     "gear": ["backpack", "bell", "candles", "firs", "ice axe", "lantern", "shrine", "staff"],
#     "immunity": ["cold"],
#     "pose": ["standing, one forefoot on a shrine"],
#     "race": ["adult silver dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

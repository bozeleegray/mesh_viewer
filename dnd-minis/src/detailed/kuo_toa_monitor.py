"""Kuo-toa Monitor (#1062), Medium, 25 mm base: the crab does it for the fish.

The trainer of beasts at work. The bone whip, a backbone on a handle, sparks overhead and comes down behind the back
to lie round the base; what really persuades the crab to sit up is the fish in the other hand. Base: wet rock with
barnacles, a starfish and the bones of earlier lessons.

Size, hit points 65, armor class 13 and challenge 3 from the Monster Manual (2024), as listed on aidedd.org; no such
stat block in SRD 5.1 or 5.2. Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Kuo-toa Monitor", "diam": 25.0, "size": "M", "height": 20.7, "color": (78, 112, 138)}
TAGS = {"category": "monster",
        "race": "kuo-toa",
        "creature_type": "aberration",
        "role": "beast trainer",
        "weapons": ["bone whip"],
        "gear": ["fish", "harness", "shell belt"],
        "armor": "none",
        "features": ["fish head", "scales", "fins", "webbed hands", "webbed feet", "lightning", "crab"],
        "pose": "swinging a bone whip overhead, holding a fish over a begging crab"}
INFO = {}


def build():
    return rustmodel.build("kuo_toa_monitor", INFO)  # dnd-models/src/models/kuo_toa_monitor.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kuo_toa_monitor.py",
#  "items": [
#   {"id": "detail:kuo_toa_monitor", "name": "Kuo-toa Monitor", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.7, "hp": 65, "armor_class": 13, "challenge": 3.0, "stat_block": "Kuo-toa Monitor (Monster Manual 2024)", "engraved": "HP 65",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["lightning", "slashing"],
#     "environment": ["caves", "coast", "underdark", "water"],
#     "features": ["crab", "fins", "fish head", "lightning", "scales", "webbed feet", "webbed hands"],
#     "gear": ["fish", "harness", "shell belt"],
#     "pose": ["swinging a bone whip overhead, holding a fish over a begging crab"],
#     "race": ["kuo-toa"],
#     "role": ["beast trainer"],
#     "weapons": ["bone whip"]}}
#  ]}
# ///

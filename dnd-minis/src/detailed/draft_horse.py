"""Draft Horse (#1087), Large, 50 mm base: a ton of horse waits with one hoof in the air.

A duck is crossing the furrow with her children, and the last of them has stopped underneath to look up.

Collar and chains, a plaited mane with bows, heavy feathered feet; plowed soil.

Hit points 15, armor class 10 and challenge 1/4 from SRD 5.2. An animal without gear in the stat block; the scene is an
original design.
Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Draft Horse", "diam": 50.0, "size": "L", "height": 28.5, "color": (92, 80, 74)}
TAGS = {"category": "monster",
        "race": "draft horse",
        "creature_type": "beast",
        "role": "work animal",
        "weapons": ["hooves"],
        "gear": ["horse collar", "trace chains", "bridle"],
        "armor": "none",
        "features": ["feathered feet", "plaited mane", "ducklings", "duck"],
        "pose": "standing with one forefoot raised over a family of ducks"}
INFO = {}


def build():
    return rustmodel.build("draft_horse", INFO)  # dnd-models/src/models/draft_horse.rs


def measure_height(m):
    """Top of the head between the ears above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/draft_horse.py",
#  "items": [
#   {"id": "detail:draft_horse", "name": "Draft Horse", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 28.5, "hp": 15, "armor_class": 10, "challenge": 0.25, "stat_block": "Draft Horse (SRD 5.2)", "engraved": "HP 15",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland", "hills", "urban"],
#     "features": ["duck", "ducklings", "feathered feet", "plaited mane"],
#     "gear": ["bridle", "horse collar", "trace chains"],
#     "pose": ["standing with one forefoot raised over a family of ducks"],
#     "race": ["draft horse"],
#     "role": ["work animal"],
#     "weapons": ["hooves"]}}
#  ]}
# ///

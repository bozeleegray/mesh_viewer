"""Hunter Shark (#1093), Large beast on a 50 mm base: gone fishing. The shark sits on the end of a jetty in a straw hat, its tail in the
water, and angles for adventurers. The bait is a tankard of ale.

- Shark: one form along a bent backbone, seated upright; gill slits, rough back over a smooth belly, a bitten back fin, two rows of teeth
  in a contented grin, heavy lids. It holds the rod in its folded breast fins, the butt in its lap.
- Hat: drooping straw brim with a frayed edge, a dented crown, a band with two fishing flies.
- Tackle: bent rod with a reel, the line down to a foaming tankard, a barbed hook under it.
- Swimmer: an adventurer in a plumed helmet, mouth open, one hand already on the handle of the tankard.
- Jetty: planks on beams and piles with barnacles; a bucket with the last catch, boots up; the shield and helmet of an earlier one; a gull
  on a pile; a mooring rope. In the water a small fish claps its fins: for once it is not the one on the hook.

Statistics: name, size and hit points (HP 45) from the SRD 5.1 (Wizards of the Coast, CC-BY-4.0); the SRD 5.2 gives the same. The sculpt
is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Hunter Shark", "diam": 50.0, "size": "L", "height": 39.9, "color": (112, 132, 148)}
TAGS = {"category": "monster", "race": "shark", "creature_type": "beast", "role": "predator", "armor": "none",
        "weapons": ["bite"], "gear": ["fishing rod", "straw hat", "tankard", "bucket"],
        "features": ["teeth", "fins", "gill slits", "jetty", "adventurer", "gull", "small fish", "boots"],
        "pose": "sitting on the end of a jetty, fishing for adventurers with a tankard of ale"}
INFO = {}


def build():
    return rustmodel.build("hunter_shark", INFO)  # dnd-models/src/models/hunter_shark.rs


def measure_height(m):
    """Crown of the head under the hat above the base top (hat excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hunter_shark.py",
#  "items": [
#   {"id": "detail:hunter_shark", "name": "Hunter Shark", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 39.9, "hp": 45, "armor_class": 12, "challenge": 2.0, "stat_block": "Hunter Shark (SRD 5.1)", "engraved": "HP 45",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["coast", "water"],
#     "features": ["adventurer", "boots", "fins", "gill slits", "gull", "jetty", "small fish", "teeth"],
#     "gear": ["bucket", "fishing rod", "straw hat", "tankard"],
#     "pose": ["sitting on the end of a jetty, fishing for adventurers with a tankard of ale"],
#     "race": ["shark"],
#     "role": ["predator"],
#     "weapons": ["bite"]}}
#  ]}
# ///

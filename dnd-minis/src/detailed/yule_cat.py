"""Yule Cat (#2735), Large, 50 mm base: the Jólakötturinn of Icelandic folklore, a giant black cat that prowls through the snow at
Christmas and eats whoever has not been given new clothes.

- Halfling: on a stump, teeth clenched. One new sock is on, the other hangs half finished from the needles, the foot for it is bare.
- Cat: the ball of wool has rolled in front of it. Chest down, rump up, tail hooked, pupils wide, one paw on the yarn.
- Mouse: safe in a new knitted cap and scarf.
- Base: snow with drifts, a snowy fir, and the empty, worn-out boots of somebody who had nothing new.

FDM: thicker yarn, needles, whiskers, fingers and claws, fewer tufts, curls, stitches and turns of wool.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up; the cat looks to the left front (-X, -Y), the halfling sits at the left (-X) and looks to the front.
"""
from detailkit import rustmodel

META = {"name": "Yule Cat", "diam": 50.0, "size": "L", "height": 34.4, "color": (52, 48, 54)}
TAGS = {"category": "monster", "race": "yule cat", "creature_type": "monstrosity", "role": "brute", "armor": "none",
        "weapons": ["bite", "claws"], "gear": ["ball of wool", "knitting needles", "half-finished sock", "worn boots"],
        "features": ["giant cat", "shaggy fur", "wide pupils", "raised tail", "knitting halfling", "mouse in a cap and scarf", "snow", "fir tree"],
        "pose": "crouching to pounce on a ball of wool"}
INFO = {}


def build():
    return rustmodel.build("yule_cat", INFO)  # dnd-models/src/models/yule_cat.rs


def measure_height(m):
    """Top of the hooked tail above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yule_cat.py",
#  "items": [
#   {"id": "detail:yule_cat", "name": "Yule Cat", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.4, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["arctic", "forest", "hills", "mountain", "urban"],
#     "features": ["fir tree", "giant cat", "knitting halfling", "mouse in a cap and scarf", "raised tail", "shaggy fur", "snow", "wide pupils"],
#     "gear": ["ball of wool", "half-finished sock", "knitting needles", "worn boots"],
#     "origin": ["norse"],
#     "pose": ["crouching to pounce on a ball of wool"],
#     "race": ["yule cat"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///

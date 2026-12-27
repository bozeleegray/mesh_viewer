"""Okiku, Medium, 25 mm base: the plate-counting ghost of the Bancho Sarayashiki ghost story, a servant girl thrown
down a well after being falsely blamed for losing one of her master's ten precious plates, who rises from the well
each night counting "one... two..." up to nine, then shrieks at the missing tenth. She rises from the well mouth
waist-up, pale and drooping, long wet hair hanging over her face, one hand holding a stack of plates, the other
lifting a single plate to count it, nine plates scattered and stacked on the well curb.

Built directly as one signed-distance field in the 25 mm frame: a round stone well curb of staggered blocks under
capstones, a well frame with a pulley, rope and hanging bucket, a wooden lid pushed aside, a bucket; Okiku rising
from the shaft: a soaked kimono with an obi and long sleeves, loose wet strands of hair parted over a pale chin,
thin hands, a stack of rimmed plates on one forearm and one plate held up; plates on the curb, one cracked (detail
pass, #98).

Base (flagstone): a samurai mansion garden.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Okiku", "diam": 25.0, "size": "M", "height": 15.0, "color": (205, 205, 200)}
TAGS = {"category": "monster", "race": "okiku", "creature_type": "undead", "role": "ghost",
        "weapons": [], "gear": ["plates"], "armor": "none",
        "features": ["ghost", "well", "counting plates", "long wet hair"],
        "pose": "rising from a well counting plates"}
INFO = {}


def build():
    return rustmodel.build("okiku", INFO)  # dnd-models/src/models/okiku.rs


def measure_height(m):
    """Top of her head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/okiku.py",
#  "items": [
#   {"id": "detail:okiku", "name": "Okiku", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["counting plates", "ghost", "long wet hair", "well"],
#     "gear": ["plates"],
#     "origin": ["japanese"],
#     "pose": ["rising from a well counting plates"],
#     "race": ["okiku"],
#     "role": ["ghost"]}}
#  ]}
# ///

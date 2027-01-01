"""Dzunukwa (#2583), Large, 50 mm base: the "Basket Ogress" of Kwakwakaʼwakw and Nuu-chah-nulth stories, black, with
bedraggled hair and pursed lips, who carries children off in the basket on her back. She sees badly and is slow of
wit. She feels her way through the forest with one hand out; behind her head a child climbs out of the basket. Her
face is an original one and does not copy a mask, as masks of her belong to ceremonies.

Huge body under long fur, sunken half-shut eyes, strands of hair, woven basket on two straps, the child with one leg
over the rim. Base: forest soil with a stump, a young fir, a root and grass.

FDM: fewer tufts, strands and bands of the basket, thicker fingers.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used
as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Dzunukwa", "diam": 50.0, "size": "L", "height": 44.5, "color": (52, 46, 44)}
TAGS = {"category": "monster",
        "race": "dzunukwa",
        "creature_type": "giant",
        "role": "brute",
        "weapons": ["fists"],
        "gear": ["basket"],
        "armor": "none",
        "features": ["black fur", "bedraggled hair", "pursed lips", "basket with a child", "feeling her way"],
        "pose": "feeling her way with one hand, a basket on her back"}
INFO = {}


def build():
    return rustmodel.build("dzunukwa", INFO)  # dnd-models/src/models/dzunukwa.rs


def measure_height(m):
    """Top of the figure above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dzunukwa.py",
#  "items": [
#   {"id": "detail:dzunukwa", "name": "Dzunukwa", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.5, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "environment": ["coast", "forest"],
#     "features": ["basket with a child", "bedraggled hair", "black fur", "feeling her way", "pursed lips"],
#     "gear": ["basket"],
#     "origin": ["native american"],
#     "pose": ["feeling her way with one hand, a basket on her back"],
#     "race": ["dzunukwa"],
#     "role": ["brute"],
#     "weapons": ["fists"]}}
#  ]}
# ///

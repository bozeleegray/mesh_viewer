"""Tió de Nadal (#2791), Large, 50 mm base: the Christmas log of Catalan folklore, with a painted face, a red cap and two front legs. It is
fed from early December and kept warm under a blanket. At Christmas the children beat it with sticks and sing until it drops sweets and
small presents; a salt herring means that it is empty. Here a goblin has come back alone for a second helping and hit too hard.

- Log: raised on two front legs, ridged bark, the stub of a branch. On the cut end a face with shut eyes, a peg for a nose, round cheeks and
  a wide smile; a barretina whose end hangs down on its left; a checked blanket with folds and a fringe over the rear half.
- Heap behind it: parcels with ribbons and bows, walnuts, hazelnuts, nougat with almonds and wrapped sweets, some of them rolled away.
- Goblin: stuck in the heap to its chest, wide-eyed, one hand on the heap, the stick still raised in the other, the herring on its head.
- Base: forest floor with stones and grass, in front a bowl with bread and a mandarin, peel beside it.

FDM: thicker blanket, fringe, ribbons, lids and fingers, fewer sweets and tassels, wider grooves.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y and -X; the heap and the goblin are at +X.
"""
from detailkit import rustmodel

META = {"name": "Tió de Nadal", "diam": 50.0, "size": "L", "height": 27.3, "color": (150, 104, 66)}
TAGS = {"category": "monster", "race": "tio de nadal", "creature_type": "plant", "role": "bringer of presents", "armor": "none",
        "weapons": ["none"], "gear": ["barretina", "blanket", "parcels", "sweets", "bowl"],
        "features": ["living log", "painted face", "two front legs", "goblin stuck in presents", "herring on a goblin's head", "christmas"],
        "pose": "standing with its eyes shut, relieved, a goblin stuck in the heap of presents behind it"}
INFO = {}


def build():
    return rustmodel.build("tio_de_nadal", INFO)  # dnd-models/src/models/tio_de_nadal.rs


def measure_height(m):
    """Upper end of the goblin's stick above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tio_de_nadal.py",
#  "items": [
#   {"id": "detail:tio_de_nadal", "name": "Tió de Nadal", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 27.3, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "environment": ["forest", "hills", "urban"],
#     "features": ["christmas", "goblin stuck in presents", "herring on a goblin's head", "living log", "painted face", "two front legs"],
#     "gear": ["barretina", "blanket", "bowl", "parcels", "sweets"],
#     "origin": ["catalan"],
#     "pose": ["standing with its eyes shut, relieved, a goblin stuck in the heap of presents behind it"],
#     "race": ["tio de nadal"],
#     "role": ["bringer of presents"]}}
#  ]}
# ///

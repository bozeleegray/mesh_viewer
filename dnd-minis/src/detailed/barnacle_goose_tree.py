"""Barnacle Goose Tree (#2736), Large, 50 mm base: medieval Ireland knew that barnacle geese grow in shells on driftwood and on trees by
the sea. Churchmen therefore ate them in Lent, as they were not born of flesh; Gerald of Wales complained about it around 1188.

- Monk: stout, tonsured, napkin tucked in, a big fork in one hand and a plate in the other. He leans back and says "oh".
- His dinner stands on the plate, bill open in front of his nose. A second goose pulls the cord off his waist.
- Tree: leaning driftwood with furrowed bark, roots, a knot hole, barnacles and leaves. Seven shells hang on it by their stalks, as goose
  barnacles do: from three a head looks at the monk, from two only the feet stick out, two are not ripe.
- A goose swims off with half a shell on its head. At the top the first goose of the year spreads its wings.
- Base: beach with foam, rocks, grass, weed and a shell that fell unripe; ripples round the swimming goose.

FDM: thicker bills, tines, feathers and leaves, fewer barnacles and locks of hair, wider grooves.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, the scene faces -Y; the monk stands in front at -X, the tree behind him at +X.
"""
from detailkit import rustmodel

META = {"name": "Barnacle Goose Tree", "diam": 50.0, "size": "L", "height": 44.1, "color": (132, 118, 100)}
TAGS = {"category": "monster", "race": "barnacle goose tree", "creature_type": "plant", "role": "ripe fruit", "armor": "none",
        "weapons": ["bills"], "gear": ["plate", "fork", "napkin"],
        "features": ["geese in shells", "goose barnacles", "driftwood", "spread wings", "monk", "tonsure", "leaves", "barnacles", "beach"],
        "pose": "its geese defend themselves against a monk who came to pick his fasting-day dinner"}
INFO = {}


def build():
    return rustmodel.build("barnacle_goose_tree", INFO)  # dnd-models/src/models/barnacle_goose_tree.rs


def measure_height(m):
    """Highest feather of the goose at the top above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/barnacle_goose_tree.py",
#  "items": [
#   {"id": "detail:barnacle_goose_tree", "name": "Barnacle Goose Tree", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.1, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "environment": ["coast", "water"],
#     "features": ["barnacles", "beach", "driftwood", "geese in shells", "goose barnacles", "leaves", "monk", "spread wings", "tonsure"],
#     "gear": ["fork", "napkin", "plate"],
#     "origin": ["britannic", "irish"],
#     "pose": ["its geese defend themselves against a monk who came to pick his fasting-day dinner"],
#     "race": ["barnacle goose tree"],
#     "role": ["ripe fruit"],
#     "weapons": ["bills"]}}
#  ]}
# ///

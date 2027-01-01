"""Kushtaka (#2583), Medium, 25 mm base: the shape-shifting "land otter man" of Tlingit stories. It calls with the
voice of a crying child or of a woman, and whoever follows is killed or becomes a Kushtaka; other stories let it save
the lost from freezing. It stands on a wet rock of the shore, one hand at its mouth to carry the call, and beckons
with the other.

Upright body with a coat of fur, otter's head with whiskers, heavy tail, human hands with webs, broad webbed feet.
Base: water with shore rocks and kelp.

FDM: fewer whiskers, fingers and tufts, thicker tips.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used
as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Kushtaka", "diam": 25.0, "size": "M", "height": 30.3, "color": (104, 78, 58)}
TAGS = {"category": "monster",
        "race": "kushtaka",
        "creature_type": "fey",
        "role": "trickster",
        "weapons": ["bite"],
        "gear": [],
        "armor": "none",
        "features": ["half otter, half man", "wet fur", "otter tail", "webbed hands", "shore rocks"],
        "pose": "calling with a hand at its mouth, beckoning"}
INFO = {}


def build():
    return rustmodel.build("kushtaka", INFO)  # dnd-models/src/models/kushtaka.rs


def measure_height(m):
    """Top of the figure above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kushtaka.py",
#  "items": [
#   {"id": "detail:kushtaka", "name": "Kushtaka", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.3, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["coast", "forest", "water"],
#     "features": ["half otter, half man", "otter tail", "shore rocks", "webbed hands", "wet fur"],
#     "origin": ["native american"],
#     "pose": ["calling with a hand at its mouth, beckoning"],
#     "race": ["kushtaka"],
#     "role": ["trickster"],
#     "weapons": ["bite"]}}
#  ]}
# ///

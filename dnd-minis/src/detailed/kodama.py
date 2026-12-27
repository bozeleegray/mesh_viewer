"""Kodama, Medium, 25 mm base: the tree spirits of Japanese folklore that live in old trees, especially
great cedars; to cut down a tree where a kodama lives brings a curse, and their answering calls are the
echoes heard in mountain forests. Shown as a little group of three pale, soft-bodied spirits with round
heads and hollow eyes and mouths, gathered on the stump of a felled cedar whose roots spread over the
forest floor: one sits on the cut top, swinging its legs over the edge, one stands on a root at the front
with its head tilted (the rattle of a kodama's head is part of the legend), and a small one peeks round
the side of the stump.

Built directly as one signed-distance field in the 25 mm frame: the stump has fluted bark ridges, flared
buttress roots, growth rings and an axe-cut lip on its top; each kodama is a soft pear-shaped body with
stub arms and legs, a large round head and three pits for eyes and mouth. Moss pads, a shelf fungus,
small mushrooms and a sprig of cedar foliage dress the base.

Base (earth): forest floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Kodama", "diam": 25.0, "size": "M", "height": 14.0, "color": (222, 224, 210)}
TAGS = {"category": "monster", "race": "kodama", "creature_type": "fey", "role": "tree spirit",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["group of three", "hollow eyes", "round heads", "cedar stump", "tilted head"],
        "pose": "one sitting on a cedar stump, one standing with head tilted, one peeking"}
INFO = {}


def build():
    return rustmodel.build("kodama", INFO)  # dnd-models/src/models/kodama.rs


def measure_height(m):
    """Top of the tallest kodama's head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kodama.py",
#  "items": [
#   {"id": "detail:kodama", "name": "Kodama", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 14.0, "preview": "dnd-minis/previews/detail/kodama.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest"],
#     "features": ["cedar stump", "group of three", "hollow eyes", "round heads", "tilted head"],
#     "origin": ["japanese"],
#     "pose": ["one sitting on a cedar stump, one standing with head tilted, one peeking"],
#     "race": ["kodama"],
#     "role": ["tree spirit"]}}
#  ]}
# ///

"""Mimi, Medium, 25 mm base: one of the fairy-like beings of Arnhem Land in Aboriginal folklore of northern
Australia, so thin and long that a strong wind could break it, so that it lives in the crevices of the rocks.
The Mimi made the first rock paintings and taught people to paint, to hunt and to cook kangaroo. It holds on to
the edge of its crevice with one hand and paints a kangaroo with the other.

- Limbs as thin as can be printed, a long body, a narrow head turned to its work, hair on end; a bag on its
  back.
- On the rock: a leaping kangaroo with its bones showing, and two hand prints, in low relief.

Base: a rock face with a crevice and layered sides; stones with ocher and a bark dish with a second brush.

FDM: thicker tips, cords and hair; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Mimi", "diam": 25.0, "size": "M", "height": 31.4, "color": (150, 84, 52)}
TAGS = {"category": "monster",
        "race": "mimi",
        "creature_type": "fey",
        "role": "rock painter",
        "weapons": [],
        "gear": ["brush", "bag", "bark dish", "ocher"],
        "armor": "none",
        "features": ["extremely thin limbs", "rock painting", "kangaroo", "hand prints", "crevice"],
        "pose": "standing with crossed legs, one hand in the rock, painting with the other"}
INFO = {}


def build():
    return rustmodel.build("mimi", INFO)  # dnd-models/src/models/mimi.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mimi.py",
#  "items": [
#   {"id": "detail:mimi", "name": "Mimi", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.4, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["caves", "hills", "mountain"],
#     "features": ["crevice", "extremely thin limbs", "hand prints", "kangaroo", "rock painting"],
#     "gear": ["bag", "bark dish", "brush", "ocher"],
#     "origin": ["australian"],
#     "pose": ["standing with crossed legs, one hand in the rock, painting with the other"],
#     "race": ["mimi"],
#     "role": ["rock painter"]}}
#  ]}
# ///

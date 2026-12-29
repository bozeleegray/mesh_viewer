"""Whowie, Large, 50 mm base: the terror of the Riverina in Aboriginal folklore of Australia, as David Unaipon told
of it: a goanna seven meters long with the head of a huge frog and six powerful legs, which lived in a cave on
the Murray until the people lit fires at its mouth and smoked it for seven days. It comes out at last, coughing,
one eye squeezed shut, tears running over its lips.

- Low, beaded body in a curve round the base with a crest, six bent legs with five claws each and a long tail;
  frog's head with open jaws, blown-up throat and hanging tongue.
- One of the fires burns before it; the smoke drifts into its face.

Base: trodden soil with the fire in a ring of stones, a bundle of brushwood, rocks and grass.

FDM: thicker tips, cords and hair; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Whowie", "diam": 50.0, "size": "L", "height": 18.0, "color": (120, 112, 66)}
TAGS = {"category": "monster",
        "race": "whowie",
        "creature_type": "monstrosity",
        "role": "cave-dwelling devourer",
        "weapons": ["bite", "claws"],
        "gear": [],
        "armor": "none",
        "features": ["frog's head", "six legs", "long tail", "tears", "campfire", "smoke", "brushwood"],
        "pose": "on six legs, coughing at a fire"}
INFO = {}


def build():
    return rustmodel.build("whowie", INFO)  # dnd-models/src/models/whowie.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/whowie.py",
#  "items": [
#   {"id": "detail:whowie", "name": "Whowie", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 18.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["caves", "grassland", "water"],
#     "features": ["brushwood", "campfire", "frog's head", "long tail", "six legs", "smoke", "tears"],
#     "origin": ["australian"],
#     "pose": ["on six legs, coughing at a fire"],
#     "race": ["whowie"],
#     "role": ["cave-dwelling devourer"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///

"""Splintercat, Medium, 25 mm base: the cat of American folklore, from the lumber camps, that smashes trees with its
hard forehead in stormy nights, looking for raccoons and honey. It has found the raccoon: the tree is in splinters,
some of them are in the cat, and the tenant leans out of its hole and complains with a raised fist.

- Sitting, dazed cat with a coat of fur, one paw at the bump on its forehead, a crossed plaster, three splinters,
  its eyes at odds and its tongue out.
- Raccoon with a masked face in the window of the trunk.

Base: the trunk, snapped at 17 mm, with a crack from the blow, and scattered wood.

FDM: thicker splinters and tips, fewer locks.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Splintercat", "diam": 25.0, "size": "M", "height": 12.0, "color": (120, 110, 100)}
TAGS = {"category": "monster",
        "race": "splintercat",
        "creature_type": "monstrosity",
        "role": "tree breaker",
        "weapons": ["headbutt", "claws", "bite"],
        "gear": [],
        "armor": "none",
        "features": ["fur", "bump", "plaster", "splinters", "raccoon", "broken tree"],
        "pose": "sitting dazed before the tree it has rammed"}
INFO = {}


def build():
    return rustmodel.build("splintercat", INFO)  # dnd-models/src/models/splintercat.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/splintercat.py",
#  "items": [
#   {"id": "detail:splintercat", "name": "Splintercat", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 12.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest", "mountain"],
#     "features": ["broken tree", "bump", "fur", "plaster", "raccoon", "splinters"],
#     "origin": ["american"],
#     "pose": ["sitting dazed before the tree it has rammed"],
#     "race": ["splintercat"],
#     "role": ["tree breaker"],
#     "weapons": ["bite", "claws", "headbutt"]}}
#  ]}
# ///

"""Fur-bearing trout, Small, 25 mm base: the trout of American and Icelandic folklore with a thick coat of fur, grown
against the cold of the water or, in another tale, from hair tonic that was spilled into the Arkansas River. It
stands on its tail in the shallows and combs itself, a bottle of the tonic in the other fin.

- Upright fish with a coat of long locks, a ruff behind the gills, a mustache and freshly parted hair.
- Pectoral fins used as arms, with a comb and a corked bottle.

Base: shallow water with rings, stones, reeds and an empty bottle.

FDM: fewer locks and teeth of the comb, no rays in the tail fin.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Fur-bearing trout", "diam": 25.0, "size": "S", "height": 16.9, "color": (136, 120, 96)}
TAGS = {"category": "monster",
        "race": "fur-bearing trout",
        "creature_type": "monstrosity",
        "role": "curiosity",
        "weapons": [],
        "gear": ["comb", "bottle of hair tonic"],
        "armor": "none",
        "features": ["fur", "mustache", "fins", "shallow water"],
        "pose": "standing on its tail, combing its hair"}
INFO = {}


def build():
    return rustmodel.build("fur_bearing_trout", INFO)  # dnd-models/src/models/fur_bearing_trout.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fur_bearing_trout.py",
#  "items": [
#   {"id": "detail:fur_bearing_trout", "name": "Fur-bearing trout", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 16.9, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["mountain", "water"],
#     "features": ["fins", "fur", "mustache", "shallow water"],
#     "gear": ["bottle of hair tonic", "comb"],
#     "origin": ["american"],
#     "pose": ["standing on its tail, combing its hair"],
#     "race": ["fur-bearing trout"],
#     "role": ["curiosity"]}}
#  ]}
# ///

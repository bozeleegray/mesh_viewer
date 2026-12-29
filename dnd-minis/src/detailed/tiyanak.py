"""Tiyanak, Small, 25 mm base: the vampire of Philippine folklore that lies in the jungle in the shape of a baby
and cries until a traveler picks it up; then it takes its true form and attacks. It has just dropped the act:
fangs and claws are out, one leg is shorter than the other, but it has kept the bonnet, the diaper and the
rattle.

- Oversized head with a wide open mouth and fangs under a frilled bonnet; short limbs with claws.
- The rattle is made of a bone and a small skull; the slippers of the last traveler stand side by side next to
  the leaf.

Base: jungle ground with a large leaf as a cradle, ferns, and the slippers and bundle of the traveler.

FDM: thicker tips, cords and teeth; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Tiyanak", "diam": 25.0, "size": "S", "height": 13.5, "color": (176, 120, 104)}
TAGS = {"category": "monster",
        "race": "tiyanak",
        "creature_type": "undead",
        "role": "infant-shaped vampire",
        "weapons": ["fangs", "claws"],
        "gear": ["bonnet", "diaper", "rattle"],
        "armor": "none",
        "features": ["baby shape", "fangs", "uneven legs", "bone rattle", "leaf cradle", "slippers"],
        "pose": "sitting up on a leaf with the claws raised"}
INFO = {}


def build():
    return rustmodel.build("tiyanak", INFO)  # dnd-models/src/models/tiyanak.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tiyanak.py",
#  "items": [
#   {"id": "detail:tiyanak", "name": "Tiyanak", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 13.5, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["forest", "jungle"],
#     "features": ["baby shape", "bone rattle", "fangs", "leaf cradle", "slippers", "uneven legs"],
#     "gear": ["bonnet", "diaper", "rattle"],
#     "origin": ["philippine"],
#     "pose": ["sitting up on a leaf with the claws raised"],
#     "race": ["tiyanak"],
#     "role": ["infant-shaped vampire"],
#     "weapons": ["claws", "fangs"]}}
#  ]}
# ///

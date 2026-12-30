"""Rainbow Serpent, Large, 50 mm base: the ancestral being of many Aboriginal peoples of Australia, called Ngalyod or
Almudj among other names, which lives in deep, permanent waterholes and rules over the water. A rainbow is the serpent
on its way from one waterhole to the next, and that is the pose: its body is the arch.

- The body rises from the first waterhole, arches over and dives to the second, then rounds the front; seven raised
  bands run along it. The head, that of a python, rises calm under the arch with the tongue out.
- The tip of the tail comes out of the first waterhole again.

Base: dry ground with two waterholes ringed with stones, lily pads, reeds and rocks.

A sacred being in living tradition: shown with respect, as a power of water rather than a monster to be killed.

FDM: thicker bands, tongue and reeds; the finest scales left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Rainbow Serpent", "diam": 50.0, "size": "L", "height": 32.4, "color": (176, 84, 60)}
TAGS = {"category": "monster",
        "race": "rainbow serpent",
        "creature_type": "celestial",
        "role": "guardian of the waterholes",
        "weapons": [],
        "gear": [],
        "armor": "none",
        "features": ["arched body", "rainbow bands", "python's head", "forked tongue", "waterholes", "lily pads", "reeds"],
        "pose": "arching like a rainbow from one waterhole to the next"}
INFO = {}


def build():
    return rustmodel.build("rainbow_serpent", INFO)  # dnd-models/src/models/rainbow_serpent.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/rainbow_serpent.py",
#  "items": [
#   {"id": "detail:rainbow_serpent", "name": "Rainbow Serpent", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.4, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["desert", "grassland", "water"],
#     "features": ["arched body", "forked tongue", "lily pads", "python's head", "rainbow bands", "reeds", "waterholes"],
#     "origin": ["australian"],
#     "pose": ["arching like a rainbow from one waterhole to the next"],
#     "race": ["rainbow serpent"],
#     "role": ["guardian of the waterholes"]}}
#  ]}
# ///

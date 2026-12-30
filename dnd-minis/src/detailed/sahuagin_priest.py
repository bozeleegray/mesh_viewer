"""Sahuagin Priest (#1075), Medium, 25 mm base: the sermon has teeth.

Over the raised claw the priest opens a pair of spectral jaws, larger than its own; the staff in the other one
carries the bones of real ones. A skirt of kelp and scallops, a necklace of teeth, fins and a shark's tail. A crab
has moved into the offering bowl. Base: rock with a starfish and barnacles.

Size, hit points 38, armor class 12 and challenge 2 from the Monster Manual (2024), as listed on aidedd.org; no such
stat block in SRD 5.1 or 5.2. Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Sahuagin Priest", "diam": 25.0, "size": "M", "height": 27.3, "color": (74, 128, 132)}
TAGS = {"category": "monster",
        "race": "sahuagin",
        "creature_type": "fiend",
        "role": "priest",
        "weapons": ["staff"],
        "gear": ["shark jaw", "kelp skirt", "scallop shells", "tooth necklace", "offering bowl"],
        "armor": "none",
        "features": ["shark head", "teeth", "fins", "tail", "webbed feet", "claws", "spectral jaws"],
        "pose": "staff planted, spectral jaws conjured over one raised claw"}
INFO = {}


def build():
    return rustmodel.build("sahuagin_priest", INFO)  # dnd-models/src/models/sahuagin_priest.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sahuagin_priest.py",
#  "items": [
#   {"id": "detail:sahuagin_priest", "name": "Sahuagin Priest", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.3, "hp": 38, "armor_class": 12, "challenge": 2.0, "stat_block": "Sahuagin Priest (Monster Manual 2024)", "engraved": "HP 38",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["force"],
#     "environment": ["coast", "water"],
#     "features": ["claws", "fins", "shark head", "spectral jaws", "tail", "teeth", "webbed feet"],
#     "gear": ["kelp skirt", "offering bowl", "scallop shells", "shark jaw", "tooth necklace"],
#     "pose": ["staff planted, spectral jaws conjured over one raised claw"],
#     "race": ["sahuagin"],
#     "resistance": ["acid", "cold"],
#     "role": ["priest"],
#     "weapons": ["staff"]}}
#  ]}
# ///

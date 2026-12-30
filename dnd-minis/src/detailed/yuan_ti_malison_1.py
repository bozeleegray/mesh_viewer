"""Yuan-ti Malison (Type 1) (#1085), Medium, 25 mm base: the body of a priest, the head of a cobra.

It offers the cup of welcome, filled by itself a moment ago. The mouse that tastes everything first has done its duty.

A spread hood with ribs and eye marks, a robe with a stole of rings, a collar of gold plates, wide sleeves; poison that runs
over the edge of the cup, boils over the other palm and drips; on the temple floor the mouse on its back and the cup before
this one.

Size, hit points 66, armor class 12 and challenge 3 from the Monster Manual (2024), as listed on aidedd.org; no such stat
block in SRD 5.1 or 5.2. Human body and serpent's head as in the book; the scene is an original design.
Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Yuan-ti Malison (Type 1)", "diam": 25.0, "size": "M", "height": 29.1, "color": (92, 124, 84)}
TAGS = {"category": "monster",
        "race": "yuan-ti",
        "creature_type": "monstrosity",
        "role": "priest",
        "weapons": ["bite", "poison ray"],
        "gear": ["robe", "stole", "collar of plates", "goblet"],
        "armor": "none",
        "features": ["cobra head", "hood", "forked tongue", "poison", "mouse"],
        "pose": "offering a goblet, a ball of poison over the other hand"}
INFO = {}


def build():
    return rustmodel.build("yuan_ti_malison_1", INFO)  # dnd-models/src/models/yuan_ti_malison_1.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yuan_ti_malison_1.py",
#  "items": [
#   {"id": "detail:yuan_ti_malison_1", "name": "Yuan-ti Malison (Type 1)", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.1, "hp": 66, "armor_class": 12, "challenge": 3.0, "stat_block": "Yuan-ti Malison (Type 1) (Monster Manual 2024)", "engraved": "HP 66",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "poison"],
#     "environment": ["desert", "jungle", "ruins", "temple"],
#     "features": ["cobra head", "forked tongue", "hood", "mouse", "poison"],
#     "gear": ["collar of plates", "goblet", "robe", "stole"],
#     "immunity": ["poison"],
#     "pose": ["offering a goblet, a ball of poison over the other hand"],
#     "race": ["yuan-ti"],
#     "role": ["priest"],
#     "weapons": ["bite", "poison ray"]}}
#  ]}
# ///

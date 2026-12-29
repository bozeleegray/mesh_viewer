"""Berberoka, Large, 50 mm base: the water ogre of Philippine folklore (Apayao, Abra and Ilocos Norte), which sucks
a pond dry until the stranded fish draw people in, then lets the water go and drowns them; it is afraid of
crabs. It sits on the bank with the whole pond in its belly and cheeks, both hands on its face, while a crab has
it by the toe.

- Body on the posing kit with an enormous belly, scales on the upper arms and shins, a skirt of pond weed and a
  necklace of teeth.
- Head with bursting cheeks, bulging eyes turned to the crab, tusks, pointed ears, weedy hair and a lily pad;
  water runs from the corners of its mouth.

Base: the emptied pond with the lines of the falling water, stranded fish, lily pads, bulrushes and stones.

FDM: thicker tips, cords and teeth; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Berberoka", "diam": 50.0, "size": "L", "height": 31.1, "color": (88, 124, 104)}
TAGS = {"category": "monster",
        "race": "berberoka",
        "creature_type": "giant",
        "role": "pond-draining water ogre",
        "weapons": ["flood", "fists"],
        "gear": ["weed skirt", "tooth necklace"],
        "armor": "none",
        "features": ["bloated belly", "bulging cheeks", "tusks", "scales", "crab", "stranded fish", "lily pads", "bulrushes"],
        "pose": "seated on the bank of an empty pond, hands on the cheeks, a crab on the toe"}
INFO = {}


def build():
    return rustmodel.build("berberoka", INFO)  # dnd-models/src/models/berberoka.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/berberoka.py",
#  "items": [
#   {"id": "detail:berberoka", "name": "Berberoka", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 31.1, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "environment": ["forest", "swamp", "water"],
#     "features": ["bloated belly", "bulging cheeks", "bulrushes", "crab", "lily pads", "scales", "stranded fish", "tusks"],
#     "gear": ["tooth necklace", "weed skirt"],
#     "origin": ["philippine"],
#     "pose": ["seated on the bank of an empty pond, hands on the cheeks, a crab on the toe"],
#     "race": ["berberoka"],
#     "role": ["pond-draining water ogre"],
#     "weapons": ["fists", "flood"]}}
#  ]}
# ///

"""Adnoartina, Large, 50 mm base: the lizard that guards Uluru, an ancestral being of Aboriginal tradition in Australia,
held in special honor by the Dieri (Diyari). In the story it fought the dog Marindi, whose blood reddened the rocks. It
is shown on watch, not in the fight.

- A gecko, as one source has it: broad head held high, large eyes without lids, beaded hide with rows of larger
  scales, toes with wide pads; the thick tail hangs over the rock behind and curls round its foot.

Base: a ribbed dome of rock, red soil with the tracks of the dog along its foot, fallen stones and hummocks of grass.

A sacred being in living tradition: shown with respect, as a guardian rather than a monster to be killed.

FDM: fewer and larger scales, four toes; the finest beads left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Adnoartina", "diam": 50.0, "size": "L", "height": 22.4, "color": (168, 88, 52)}
TAGS = {"category": "monster",
        "race": "adnoartina",
        "creature_type": "celestial",
        "role": "guardian of the rock",
        "weapons": ["bite"],
        "gear": [],
        "armor": "none",
        "features": ["gecko", "toe pads", "beaded hide", "thick tail", "ribbed rock", "dog tracks"],
        "pose": "on watch on a dome of rock, head high"}
INFO = {}


def build():
    return rustmodel.build("adnoartina", INFO)  # dnd-models/src/models/adnoartina.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/adnoartina.py",
#  "items": [
#   {"id": "detail:adnoartina", "name": "Adnoartina", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 22.4, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["desert", "hills", "mountain"],
#     "features": ["beaded hide", "dog tracks", "gecko", "ribbed rock", "thick tail", "toe pads"],
#     "origin": ["australian"],
#     "pose": ["on watch on a dome of rock, head high"],
#     "race": ["adnoartina"],
#     "role": ["guardian of the rock"],
#     "weapons": ["bite"]}}
#  ]}
# ///

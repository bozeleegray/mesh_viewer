"""Yuan-ti Malison (Type 2) (#1085), Medium, 25 mm base: a person with two serpents for arms, and the arms do not agree.

Both want the mouse. The mouse has found the one place where neither can strike: the head of their owner.

Scaled arms that begin at a gold ring on each shoulder and end in open jaws, straight black hair under a gold band, eyes
turned up, a vest of scales, a plated skirt, a buckle in the shape of a serpent that bites its tail; a dish of eggs and a shed
skin on the temple floor.

Size, hit points 66, armor class 12 and challenge 3 from the Monster Manual (2024), as listed on aidedd.org; no such stat
block in SRD 5.1 or 5.2. Human head and body with serpents for arms as in the book; the scene is an original design.
Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Yuan-ti Malison (Type 2)", "diam": 25.0, "size": "M", "height": 28.9, "color": (104, 120, 76)}
TAGS = {"category": "monster",
        "race": "yuan-ti",
        "creature_type": "monstrosity",
        "role": "guard",
        "weapons": ["bite"],
        "gear": ["vest of scales", "plated skirt", "headband", "boots"],
        "armor": "none",
        "features": ["serpents for arms", "fangs", "mouse", "eggs", "shed skin"],
        "pose": "standing still while both serpent arms strike at a mouse on its head"}
INFO = {}


def build():
    return rustmodel.build("yuan_ti_malison_2", INFO)  # dnd-models/src/models/yuan_ti_malison_2.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yuan_ti_malison_2.py",
#  "items": [
#   {"id": "detail:yuan_ti_malison_2", "name": "Yuan-ti Malison (Type 2)", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 28.9, "hp": 66, "armor_class": 12, "challenge": 3.0, "stat_block": "Yuan-ti Malison (Type 2) (Monster Manual 2024)", "engraved": "HP 66",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "poison"],
#     "environment": ["desert", "jungle", "ruins", "temple"],
#     "features": ["eggs", "fangs", "mouse", "serpents for arms", "shed skin"],
#     "gear": ["boots", "headband", "plated skirt", "vest of scales"],
#     "immunity": ["poison"],
#     "pose": ["standing still while both serpent arms strike at a mouse on its head"],
#     "race": ["yuan-ti"],
#     "role": ["guard"],
#     "weapons": ["bite"]}}
#  ]}
# ///

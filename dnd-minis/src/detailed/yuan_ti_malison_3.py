"""Yuan-ti Malison (Type 3) (#1085), Medium, 25 mm base: a person to the waist, a serpent below it.

It has wound itself round a column with the last hero of the province and now gives the speech with the skull. The applause is
a cloud of poison.

Two and a half coils up a fluted column, a breastplate held in them, a helmet and a sword at its foot; crossed straps,
bracers, a circlet with a serpent, hair to the shoulders.

Size, hit points 66, armor class 12 and challenge 3 from the Monster Manual (2024), as listed on aidedd.org; no such stat
block in SRD 5.1 or 5.2. Human upper body and serpent's lower body as in the book; the scene is an original design.
Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Yuan-ti Malison (Type 3)", "diam": 25.0, "size": "M", "height": 31.9, "color": (84, 112, 96)}
TAGS = {"category": "monster",
        "race": "yuan-ti",
        "creature_type": "monstrosity",
        "role": "orator",
        "weapons": ["constrict", "poison burst"],
        "gear": ["circlet", "crossed straps", "girdle", "bracers"],
        "armor": "none",
        "features": ["serpent tail", "scales", "long hair", "skull", "broken column", "poison"],
        "pose": "wound round a column, a skull on one palm, a cloud of poison over the other"}
INFO = {}


def build():
    return rustmodel.build("yuan_ti_malison_3", INFO)  # dnd-models/src/models/yuan_ti_malison_3.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yuan_ti_malison_3.py",
#  "items": [
#   {"id": "detail:yuan_ti_malison_3", "name": "Yuan-ti Malison (Type 3)", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.9, "hp": 66, "armor_class": 12, "challenge": 3.0, "stat_block": "Yuan-ti Malison (Type 3) (Monster Manual 2024)", "engraved": "HP 66",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["bludgeoning", "poison"],
#     "environment": ["desert", "jungle", "ruins", "temple"],
#     "features": ["broken column", "long hair", "poison", "scales", "serpent tail", "skull"],
#     "gear": ["bracers", "circlet", "crossed straps", "girdle"],
#     "immunity": ["poison"],
#     "pose": ["wound round a column, a skull on one palm, a cloud of poison over the other"],
#     "race": ["yuan-ti"],
#     "role": ["orator"],
#     "weapons": ["constrict", "poison burst"]}}
#  ]}
# ///

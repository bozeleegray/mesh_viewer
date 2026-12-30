"""Yuan-ti Abomination (#1085), Large, 50 mm base: for eleven years it sat at court behind the gold mask of a kindly minister.

Now it holds the mask by the stick and lets the court see. The pillar of the state is the one in its coils.

A cobra's head with open jaws and rings in the edge of the hood, belly plates, scaled arms, a collar with pendants, pauldrons,
bracers and a girdle; a mask with rays and ribbons; a fluted pillar that cracks, fallen stone, a crown that rolled away.

Size, hit points 127, armor class 15 and challenge 7 from the Monster Manual (2024), as listed on aidedd.org; no such stat
block in SRD 5.1 or 5.2. Serpent's head and body with arms as in the book; the scene is an original design.
Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Yuan-ti Abomination", "diam": 50.0, "size": "L", "height": 46.4, "color": (76, 108, 72)}
TAGS = {"category": "monster",
        "race": "yuan-ti",
        "creature_type": "monstrosity",
        "role": "leader",
        "weapons": ["bite", "constrict", "poison spray", "claws"],
        "gear": ["gold mask", "collar", "pauldrons", "bracers", "girdle"],
        "armor": "none",
        "features": ["cobra head", "hood", "serpent tail", "scales", "fangs", "cracked pillar", "crown"],
        "pose": "risen on its coils round a pillar, a gold mask held aside on its stick, one claw raised"}
INFO = {}


def build():
    return rustmodel.build("yuan_ti_abomination", INFO)  # dnd-models/src/models/yuan_ti_abomination.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yuan_ti_abomination.py",
#  "items": [
#   {"id": "detail:yuan_ti_abomination", "name": "Yuan-ti Abomination", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 46.4, "hp": 127, "armor_class": 15, "challenge": 7.0, "stat_block": "Yuan-ti Abomination (Monster Manual 2024)", "engraved": "HP 127",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["bludgeoning", "piercing", "poison"],
#     "environment": ["desert", "jungle", "ruins", "temple"],
#     "features": ["cobra head", "cracked pillar", "crown", "fangs", "hood", "scales", "serpent tail"],
#     "gear": ["bracers", "collar", "girdle", "gold mask", "pauldrons"],
#     "immunity": ["poison"],
#     "pose": ["risen on its coils round a pillar, a gold mask held aside on its stick, one claw raised"],
#     "race": ["yuan-ti"],
#     "role": ["leader"],
#     "weapons": ["bite", "claws", "constrict", "poison spray"]}}
#  ]}
# ///

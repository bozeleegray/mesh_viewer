"""Catoblepas (#2573), Large, 50 mm base: the bull of Greek and Roman legend (Aelian, Pliny) whose look kills and whose head is too
heavy to carry. It lies in a wheelbarrow, and a goblin in a blindfold does the carrying.

- Beast: humped and shaggy, bristles down the back, a mane that parts over a long limp neck, cloven hooves under fringes of hair, a
  tail with a knobbed club. Head on a pillow: buffalo horns, boar's tusks, drooping ears, heavy lids and bags under the eyes, a half-eaten
  daisy in the mouth.
- Goblin: between the handles, one foot far back, teeth gritted, sweat on its cheek, long ears straight out.
- A crow lies on its back beside the wheel, legs in the air. It did not read the sign with the crossed-out eye.
- Base: marsh with reed mace, grass, toadstools and stones.

FDM: fewer locks of hair, thicker tips, spokes, ears, stalks and bird's legs.

Creature of legend (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Catoblepas", "diam": 50.0, "size": "L", "height": 22.5, "color": (112, 92, 74)}
TAGS = {"category": "monster", "race": "catoblepas", "creature_type": "monstrosity", "role": "grazer with a deadly look", "armor": "none",
        "weapons": ["deadly gaze", "tail club", "tusks"], "gear": ["wheelbarrow", "pillow", "warning sign"],
        "features": ["heavy head", "long neck", "mane", "horns", "tusks", "hump", "hooves", "tail club", "blindfolded goblin", "dead crow",
                     "reed mace"],
        "pose": "standing with its head in a wheelbarrow that a blindfolded goblin tries to push"}
INFO = {}


def build():
    return rustmodel.build("catoblepas", INFO)  # dnd-models/src/models/catoblepas.rs


def measure_height(m):
    """Top of the hump above the base top, without the bristles."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/catoblepas.py",
#  "items": [
#   {"id": "detail:catoblepas", "name": "Catoblepas", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 22.5, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["grassland", "swamp"],
#     "features": ["blindfolded goblin", "dead crow", "heavy head", "hooves", "horns", "hump", "long neck", "mane", "reed mace", "tail club", "tusks"],
#     "gear": ["pillow", "warning sign", "wheelbarrow"],
#     "origin": ["greek", "roman"],
#     "pose": ["standing with its head in a wheelbarrow that a blindfolded goblin tries to push"],
#     "race": ["catoblepas"],
#     "role": ["grazer with a deadly look"],
#     "weapons": ["deadly gaze", "tail club", "tusks"]}}
#  ]}
# ///

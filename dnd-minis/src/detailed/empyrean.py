"""Empyrean (#1054), Huge, 50 mm base: heir to a god, and to the paperwork.

He leans on his sacred hammer in the temple of his parent and reads a petition. It is long: it falls from his hand to the floor and runs
on to the priest, who is still writing.

Curls under a wreath, rays of light on a ring behind the head, bare breast, a skirt to the shins with a belt and a sun, a cloth in folds
over the left shoulder, arm rings, sandals. The priest kneels with quill, inkwell and four more rolls on his back. Base: paving, a drum of
a fallen column, cracks where the hammer was set down.

Size, hit points 346, armor class 22 and challenge 23 from the Monster Manual (2024), as listed on aidedd.org; no such stat block in SRD
5.1 or 5.2. The hammer stands for its Sacred Weapon, the rays for its Divine Ray. It stands on the 50 mm Large base, like the other Huge
figures here.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Empyrean", "diam": 50.0, "size": "L", "height": 45.0, "color": (214, 186, 140)}
TAGS = {"category": "monster",
        "race": "empyrean",
        "creature_type": "celestial",
        "role": "heir of a god",
        "weapons": ["warhammer"],
        "gear": ["petition", "wreath", "arm rings", "sandals", "brooch"],
        "armor": "none",
        "features": ["halo", "curls", "priest", "fallen column"],
        "pose": "leaning on a hammer, reading a petition that runs to the floor"}
INFO = {}


def build():
    return rustmodel.build("empyrean", INFO)  # dnd-models/src/models/empyrean.rs


def measure_height(m):
    """Top of the figure above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/empyrean.py",
#  "items": [
#   {"id": "detail:empyrean", "name": "Empyrean", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 45.0, "hp": 346, "armor_class": 22, "challenge": 23.0, "stat_block": "Empyrean (Monster Manual 2024)", "engraved": "HP 346",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "damage": ["force", "necrotic", "radiant"],
#     "environment": ["astral-plane", "temple"],
#     "features": ["curls", "fallen column", "halo", "priest"],
#     "gear": ["arm rings", "brooch", "petition", "sandals", "wreath"],
#     "immunity": ["necrotic", "radiant"],
#     "pose": ["leaning on a hammer, reading a petition that runs to the floor"],
#     "race": ["empyrean"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["heir of a god"],
#     "weapons": ["warhammer"]}}
#  ]}
# ///

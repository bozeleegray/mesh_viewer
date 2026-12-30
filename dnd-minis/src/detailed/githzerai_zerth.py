"""Githzerai Zerth (#1057), Medium, 25 mm base: order in Limbo.

He stands on one foot on two balanced stones in a raked garden, the other knee drawn up, and strikes with an open palm; the blow of his
mind runs ahead of it in a coil. A frog at the edge of the garden practices the same stance.

Shaved head with a single braid, gaunt face, pointed ears; shirt crossed on the breast, wrapped forearms, wide trousers tied at the shin,
a sash that blows to the side. Base: gravel raked in rings.

Size, hit points 84, armor class 17 and challenge 6 from the Monster Manual (2024), as listed on aidedd.org; no such stat block in SRD 5.1
or 5.2. The palm is his Psi Strike.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Githzerai Zerth", "diam": 25.0, "size": "M", "height": 33.0, "color": (158, 150, 108)}
TAGS = {"category": "monster",
        "race": "githzerai",
        "creature_type": "aberration",
        "role": "monk",
        "weapons": ["unarmed"],
        "gear": ["sash", "arm wraps"],
        "armor": "none",
        "features": ["pointed ears", "flat nose", "gaunt", "braid", "shaved head", "balanced stones", "frog"],
        "pose": "on one foot on balanced stones, striking with an open palm"}
INFO = {}


def build():
    return rustmodel.build("githzerai_zerth", INFO)  # dnd-models/src/models/githzerai_zerth.rs


def measure_height(m):
    """Top of the figure above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/githzerai_zerth.py",
#  "items": [
#   {"id": "detail:githzerai_zerth", "name": "Githzerai Zerth", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 33.0, "hp": 84, "armor_class": 17, "challenge": 6.0, "stat_block": "Githzerai Zerth (Monster Manual 2024)", "engraved": "HP 84",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["bludgeoning", "psychic"],
#     "environment": ["astral-plane"],
#     "features": ["balanced stones", "braid", "flat nose", "frog", "gaunt", "pointed ears", "shaved head"],
#     "gear": ["arm wraps", "sash"],
#     "pose": ["on one foot on balanced stones, striking with an open palm"],
#     "race": ["githzerai"],
#     "role": ["monk"],
#     "weapons": ["unarmed"]}}
#  ]}
# ///

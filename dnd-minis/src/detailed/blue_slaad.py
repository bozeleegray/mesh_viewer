"""Blue Slaad (#1078), Large, 50 mm base. Blue slaadi are muscular brutes with blades growing from the backs of their
claws. This one knows it, and flexes. Two shields and a kettle helmet have stayed on the blades after earlier admirers
came too close; it takes them for medals.

An upright toad with a broad chest, thick arms and a hard belly, a closed mouth with fangs that do not fit in, two
long blades from the back of each hand. Base: plates of the ground of Limbo, a boulder for a pedestal, two drifting
rocks, a sword bent into a loop, a broken spear.

Size, hit points 133, armor class 15 and challenge 7 from the Monster Manual (2024), as listed on aidedd.org; the
blades are its Mutating Claws.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Blue Slaad", "diam": 50.0, "size": "L", "height": 37.4, "color": (64, 98, 158)}
TAGS = {"category": "monster",
        "race": "slaad",
        "creature_type": "aberration",
        "role": "brute",
        "weapons": [],
        "gear": ["round shields", "kettle helmet", "bent sword", "broken spear"],
        "armor": "none",
        "features": ["toad", "muscular", "hand blades", "fangs", "warts", "drifting rocks"],
        "pose": "flexing both arms"}
INFO = {}


def build():
    return rustmodel.build("blue_slaad", INFO)  # dnd-models/src/models/blue_slaad.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/blue_slaad.py",
#  "items": [
#   {"id": "detail:blue_slaad", "name": "Blue Slaad", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 37.4, "hp": 133, "armor_class": 15, "challenge": 7.0, "stat_block": "Blue Slaad (Monster Manual 2024)", "engraved": "HP 133",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["poison", "slashing"],
#     "environment": ["astral-plane"],
#     "features": ["drifting rocks", "fangs", "hand blades", "muscular", "toad", "warts"],
#     "gear": ["bent sword", "broken spear", "kettle helmet", "round shields"],
#     "pose": ["flexing both arms"],
#     "race": ["slaad"],
#     "resistance": ["acid", "cold", "fire", "lightning", "thunder"],
#     "role": ["brute"]}}
#  ]}
# ///

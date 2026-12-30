"""Red Slaad (#1078), Large, 50 mm base. Red slaadi croak-sing in Limbo while they take islands apart and put them
together. This one has reached the slow movement: a claw on the heart, the other flung out, the vocal sac larger than
the head. The audience is a bard who hides behind a rock with both hands over their ears.

An upright toad with a paunch, a humped back with warts, raised eyes with level pupils, rows of teeth, long claws,
hooks on the forearms. Base: plates of matter that has just been put together, three drifting rocks on trails of it,
the rock with the bard, a lute.

Size, hit points 93, armor class 14 and challenge 5 from the Monster Manual (2024), as listed on aidedd.org; the claws
are its Injecting Claws.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Red Slaad", "diam": 50.0, "size": "L", "height": 33.8, "color": (168, 58, 48)}
TAGS = {"category": "monster",
        "race": "slaad",
        "creature_type": "aberration",
        "role": "brute",
        "weapons": [],
        "gear": ["lute"],
        "armor": "none",
        "features": ["toad", "vocal sac", "wide mouth", "teeth", "warts", "claws", "drifting rocks", "hiding bard"],
        "pose": "singing, one arm flung out"}
INFO = {}


def build():
    return rustmodel.build("red_slaad", INFO)  # dnd-models/src/models/red_slaad.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/red_slaad.py",
#  "items": [
#   {"id": "detail:red_slaad", "name": "Red Slaad", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.8, "hp": 93, "armor_class": 14, "challenge": 5.0, "stat_block": "Red Slaad (Monster Manual 2024)", "engraved": "HP 93",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["piercing"],
#     "environment": ["astral-plane"],
#     "features": ["claws", "drifting rocks", "hiding bard", "teeth", "toad", "vocal sac", "warts", "wide mouth"],
#     "gear": ["lute"],
#     "pose": ["singing, one arm flung out"],
#     "race": ["slaad"],
#     "resistance": ["acid", "cold", "fire", "lightning", "thunder"],
#     "role": ["brute"]}}
#  ]}
# ///

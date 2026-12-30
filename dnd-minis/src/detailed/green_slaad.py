"""Green Slaad (#1078), Large, 50 mm base. The clever one, with spectacles. Its Chaos Staff leaves a creature charmed,
frightened, poisoned or incapacitated, and which of the four is up to a four-sided die. The die sits in the head of
the staff; three more roll about in its palm.

An upright toad with a paunch and a slight stoop, spectacles on the snout, a belt with a dice bag, an apron of torn
cloth; the staff has a vine of force round it and three claws at its head. Base: plates of the ground of Limbo, three
dice that have rolled off, two drifting rocks.

Size, hit points 144, armor class 16 and challenge 8 from the Monster Manual (2024), as listed on aidedd.org; the
staff is its Chaos Staff.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Green Slaad", "diam": 50.0, "size": "L", "height": 34.6, "color": (84, 134, 72)}
TAGS = {"category": "monster",
        "race": "slaad",
        "creature_type": "aberration",
        "role": "mage",
        "weapons": ["staff"],
        "gear": ["spectacles", "four-sided dice", "dice bag", "torn apron"],
        "armor": "none",
        "features": ["toad", "wide mouth", "teeth", "warts", "claws", "drifting rocks"],
        "pose": "leaning on a staff, palm raised"}
INFO = {}


def build():
    return rustmodel.build("green_slaad", INFO)  # dnd-models/src/models/green_slaad.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/green_slaad.py",
#  "items": [
#   {"id": "detail:green_slaad", "name": "Green Slaad", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.6, "hp": 144, "armor_class": 16, "challenge": 8.0, "stat_block": "Green Slaad (Monster Manual 2024)", "engraved": "HP 144",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["force"],
#     "environment": ["astral-plane"],
#     "features": ["claws", "drifting rocks", "teeth", "toad", "warts", "wide mouth"],
#     "gear": ["dice bag", "four-sided dice", "spectacles", "torn apron"],
#     "pose": ["leaning on a staff, palm raised"],
#     "race": ["slaad"],
#     "resistance": ["acid", "cold", "fire", "lightning", "thunder"],
#     "role": ["mage"],
#     "weapons": ["staff"]}}
#  ]}
# ///

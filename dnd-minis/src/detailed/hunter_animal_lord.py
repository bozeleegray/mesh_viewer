"""Hunter Animal Lord (#1044), Medium, 25 mm base: the cat among the lords of the beasts, held up by a butterfly.

A panther's head, claws and tail on a man who crouches on a rock, one arm drawn back to strike. A butterfly has settled on a
claw of the other hand, and the lord of all hunters does not dare to move. The mouse beside his foot looks at the butterfly too.

Rays of light on a ring behind the head, a torc with six fangs, arm rings, a loincloth on a cord, tufts of fur on the neck, forearms
and shanks. Base: the rock, two smaller stones, tall grass.

Size, hit points 323, armor class 19 and challenge 20 from the Monster Manual (2024), as listed on aidedd.org and Roll20; no such
stat block in SRD 5.1 or 5.2. The cat is one of the forms that the book lists for the hunter (as read on Roll20).

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Hunter Animal Lord", "diam": 25.0, "size": "M", "height": 27.0, "color": (58, 56, 64)}
TAGS = {"category": "monster",
        "race": "animal lord",
        "creature_type": "celestial",
        "role": "lord of the hunters",
        "weapons": ["claws"],
        "gear": ["loincloth", "torc", "fangs", "arm rings"],
        "armor": "none",
        "features": ["panther head", "open mouth", "fangs", "claws", "tail", "rays of light", "butterfly", "mouse", "bare chest"],
        "pose": "crouching on a rock, one arm drawn back, a butterfly on a claw of the other hand"}
INFO = {}


def build():
    return rustmodel.build("hunter_animal_lord", INFO)  # dnd-models/src/models/hunter_animal_lord.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hunter_animal_lord.py",
#  "items": [
#   {"id": "detail:hunter_animal_lord", "name": "Hunter Animal Lord", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.0, "hp": 323, "armor_class": 19, "challenge": 20.0, "stat_block": "Hunter Animal Lord (Monster Manual 2024)", "engraved": "HP 323",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "damage": ["force", "radiant", "slashing"],
#     "environment": ["astral-plane", "feywild", "forest", "jungle"],
#     "features": ["bare chest", "butterfly", "claws", "fangs", "mouse", "open mouth", "panther head", "rays of light", "tail"],
#     "gear": ["arm rings", "fangs", "loincloth", "torc"],
#     "pose": ["crouching on a rock, one arm drawn back, a butterfly on a claw of the other hand"],
#     "race": ["animal lord"],
#     "resistance": ["cold", "fire", "necrotic", "psychic", "radiant"],
#     "role": ["lord of the hunters"],
#     "weapons": ["claws"]}}
#  ]}
# ///

"""Sage Animal Lord (#1044), Medium, 25 mm base: the owl among the lords of the beasts, at his lectern hour.

An owl in a robe with a mantle of feathers and folded wings lectures from an open book, a finger raised. His pupils are four
mice, who sit in the front row and trust that the lesson is not about them.

Round head with ear tufts, a mask of narrow feathers about each eye, spectacles and a hooked beak, rays of light on a ring behind it;
wide sleeves, a stole with stars, talons under the hem. Meadow base with grass.

Size, hit points 323, armor class 19 and challenge 20 from the Monster Manual (2024), as listed on aidedd.org and Roll20; no such
stat block in SRD 5.1 or 5.2. The owl is one of the forms that the book lists for the sage (as read on Roll20).

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Sage Animal Lord", "diam": 25.0, "size": "M", "height": 30.0, "color": (140, 118, 90)}
TAGS = {"category": "monster",
        "race": "animal lord",
        "creature_type": "celestial",
        "role": "lord of the sages",
        "weapons": ["talons"],
        "gear": ["robe", "stole", "spectacles", "book"],
        "armor": "none",
        "features": ["owl head", "ear tufts", "beak", "folded wings", "rays of light", "talons", "mice"],
        "pose": "lecturing from an open book, a finger raised"}
INFO = {}


def build():
    return rustmodel.build("sage_animal_lord", INFO)  # dnd-models/src/models/sage_animal_lord.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sage_animal_lord.py",
#  "items": [
#   {"id": "detail:sage_animal_lord", "name": "Sage Animal Lord", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.0, "hp": 323, "armor_class": 19, "challenge": 20.0, "stat_block": "Sage Animal Lord (Monster Manual 2024)", "engraved": "HP 323",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "damage": ["force", "psychic", "radiant", "slashing"],
#     "environment": ["astral-plane", "feywild", "forest", "grassland"],
#     "features": ["beak", "ear tufts", "folded wings", "mice", "owl head", "rays of light", "talons"],
#     "gear": ["book", "robe", "spectacles", "stole"],
#     "pose": ["lecturing from an open book, a finger raised"],
#     "race": ["animal lord"],
#     "resistance": ["cold", "fire", "necrotic", "psychic", "radiant"],
#     "role": ["lord of the sages"],
#     "weapons": ["talons"]}}
#  ]}
# ///

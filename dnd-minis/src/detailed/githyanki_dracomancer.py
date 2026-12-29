"""Githyanki Dracomancer (#1056), Medium, 25 mm base: a lesson in breathing fire.

He hovers on a twist of flames and calls up a dragon's head of fire, one hand under its jaw, the other showing it where to aim. The red
wyrmling at his feet does its best to keep up and has produced a smoke ring.

Gaunt face with clenched teeth, serrated ears, a crown of five horns, long hair that rises with the heat; a mantle of dragon scales with a
clasp like an eye, a tall collar, wide sleeves, a robe with a stole. Base: cracked, scorched stone.

Size, hit points 255, armor class 18 and challenge 16 from the Monster Manual (2024), as listed on aidedd.org; no such stat block in SRD
5.1 or 5.2. He hovers in the stat block, too; the head of fire is his Conjured Dragon's Breath, the wyrmling stands for the pact with the
red dragons.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Githyanki Dracomancer", "diam": 25.0, "size": "M", "height": 33.0, "color": (176, 84, 58)}
TAGS = {"category": "monster",
        "race": "githyanki",
        "creature_type": "aberration",
        "role": "dragon mage",
        "weapons": ["none"],
        "gear": ["dragon scale mantle", "horned crown", "stole"],
        "armor": "none",
        "features": ["serrated pointed ears", "flat nose", "gaunt", "conjured dragon head", "red dragon wyrmling", "smoke ring", "flames"],
        "pose": "hovering on flames, conjuring a dragon's head"}
INFO = {}


def build():
    return rustmodel.build("githyanki_dracomancer", INFO)  # dnd-models/src/models/githyanki_dracomancer.rs


def measure_height(m):
    """Top of the figure above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/githyanki_dracomancer.py",
#  "items": [
#   {"id": "detail:githyanki_dracomancer", "name": "Githyanki Dracomancer", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 33.0, "hp": 255, "armor_class": 18, "challenge": 16.0, "stat_block": "Githyanki Dracomancer (Monster Manual 2024)", "engraved": "HP 255",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["fire", "force", "slashing"],
#     "environment": ["astral-plane"],
#     "features": ["conjured dragon head", "flames", "flat nose", "gaunt", "red dragon wyrmling", "serrated pointed ears", "smoke ring"],
#     "gear": ["dragon scale mantle", "horned crown", "stole"],
#     "pose": ["hovering on flames, conjuring a dragon's head"],
#     "race": ["githyanki"],
#     "role": ["dragon mage"]}}
#  ]}
# ///

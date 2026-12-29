"""Githzerai Psion (#1057), Medium, 25 mm base: tea time in Limbo.

She floats cross-legged over her cushion on a twist of force, two fingers at her temple. The teapot has come round on a ribbon of the same
force and pours by itself into the cup on her palm; a stone and a book are still on their way. Her slippers wait below.

Shaved head with a floating braid, a circlet with a jewel, gaunt face, pointed ears; robe with wide sleeves, beads, bare feet. Base: six-
sided tiles and a cushion with tassels.

Size, hit points 169, armor class 18 and challenge 12 from the Monster Manual (2024), as listed on aidedd.org; no such stat block in SRD
5.1 or 5.2. She hovers in the stat block, too; the invisible hand that pours is her Mage Hand.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Githzerai Psion", "diam": 25.0, "size": "M", "height": 27.5, "color": (150, 132, 170)}
TAGS = {"category": "monster",
        "race": "githzerai",
        "creature_type": "aberration",
        "role": "psion",
        "weapons": ["none"],
        "gear": ["teapot", "cup", "book", "beads", "circlet", "cushion", "slippers"],
        "armor": "none",
        "features": ["pointed ears", "flat nose", "gaunt", "braid", "shaved head", "levitation"],
        "pose": "floating cross-legged, a teapot pouring by itself into the cup in her hand"}
INFO = {}


def build():
    return rustmodel.build("githzerai_psion", INFO)  # dnd-models/src/models/githzerai_psion.rs


def measure_height(m):
    """Top of the figure above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/githzerai_psion.py",
#  "items": [
#   {"id": "detail:githzerai_psion", "name": "Githzerai Psion", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.5, "hp": 169, "armor_class": 18, "challenge": 12.0, "stat_block": "Githzerai Psion (Monster Manual 2024)", "engraved": "HP 169",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["psychic"],
#     "environment": ["astral-plane"],
#     "features": ["braid", "flat nose", "gaunt", "levitation", "pointed ears", "shaved head"],
#     "gear": ["beads", "book", "circlet", "cup", "cushion", "slippers", "teapot"],
#     "pose": ["floating cross-legged, a teapot pouring by itself into the cup in her hand"],
#     "race": ["githzerai"],
#     "role": ["psion"]}}
#  ]}
# ///

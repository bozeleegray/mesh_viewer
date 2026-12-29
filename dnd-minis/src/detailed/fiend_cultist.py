"""Fiend Cultist (#1052), Medium, 25 mm base: the small print.

The pact, clause by clause. The contract reaches from the cultist's hand to the ground; the imp who brought it points out
with a quill where to sign and would rather not talk about the small print. The pact axe over the shoulder burns already.
Horns, a breastplate with flames, a sigil circle on the base.

Size, hit points 127, armor class 16 and challenge 8 from the Monster Manual (2024), as listed on aidedd.org; no such stat
block in SRD 5.1 or 5.2. Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Fiend Cultist", "diam": 25.0, "size": "M", "height": 29.7, "color": (134, 48, 40)}
TAGS = {"category": "monster",
        "race": "human",
        "creature_type": "humanoid",
        "role": "servant of a fiend",
        "weapons": ["burning axe"],
        "gear": ["contract", "robe"],
        "armor": "breastplate",
        "features": ["horns", "fire", "imp", "quill", "sigil circle"],
        "pose": "a burning axe over one shoulder, reading a contract that reaches the ground"}
INFO = {}


def build():
    return rustmodel.build("fiend_cultist", INFO)  # dnd-models/src/models/fiend_cultist.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fiend_cultist.py",
#  "items": [
#   {"id": "detail:fiend_cultist", "name": "Fiend Cultist", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.7, "hp": 127, "armor_class": 16, "challenge": 8.0, "stat_block": "Fiend Cultist (Monster Manual 2024)", "engraved": "HP 127",
#    "tags": {
#     "armor": ["breastplate"],
#     "creature_type": ["humanoid"],
#     "damage": ["fire", "slashing"],
#     "environment": ["abyss", "nine-hells", "ruins", "temple", "urban"],
#     "features": ["fire", "horns", "imp", "quill", "sigil circle"],
#     "gear": ["contract", "robe"],
#     "pose": ["a burning axe over one shoulder, reading a contract that reaches the ground"],
#     "race": ["human"],
#     "role": ["servant of a fiend"],
#     "weapons": ["burning axe"]}}
#  ]}
# ///

"""Haunting Revenant (#1074), Gargantuan, 50 mm base: the house would be so pleased if you came in.

It has torn itself off its foundations. The door gapes with broken boards for teeth, the carpet lolls down the
steps, the windows glare under nailed-up brows. One arm of posts and floorboards leans on the ground, the other has
picked up a chair. The smoke of the chimney has a face. The last guests have left their boots on the mat, and the
letter box is full.

Size, hit points 203, armor class 20 and challenge 10 from the Monster Manual (2024), as listed on aidedd.org and
Roll20; no such stat block in SRD 5.1 or 5.2. Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Haunting Revenant", "diam": 50.0, "size": "G", "height": 38.5, "color": (120, 112, 120)}
TAGS = {"category": "monster",
        "race": "revenant",
        "creature_type": "undead",
        "role": "brute",
        "weapons": ["thrown chair"],
        "gear": ["doormat", "boots", "letter box"],
        "armor": "none",
        "features": ["haunted house", "door mouth", "window eyes", "timber arms", "ghost", "smoke"],
        "pose": "leaning forward on one timber arm, a chair raised in the other"}
INFO = {}


def build():
    return rustmodel.build("haunting_revenant", INFO)  # dnd-models/src/models/haunting_revenant.rs


def measure_height(m):
    """Ridge of the roof above the base top, without the chimney and the ghost."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/haunting_revenant.py",
#  "items": [
#   {"id": "detail:haunting_revenant", "name": "Haunting Revenant", "kind": "monster", "size": "G", "base_mm": 50.0, "height_mm": 38.5, "hp": 203, "armor_class": 20, "challenge": 10.0, "stat_block": "Haunting Revenant (Monster Manual 2024)", "engraved": "HP 203",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["bludgeoning"],
#     "environment": ["ruins", "shadowfell", "urban"],
#     "features": ["door mouth", "ghost", "haunted house", "smoke", "timber arms", "window eyes"],
#     "gear": ["boots", "doormat", "letter box"],
#     "immunity": ["poison"],
#     "pose": ["leaning forward on one timber arm, a chair raised in the other"],
#     "race": ["revenant"],
#     "resistance": ["necrotic", "psychic"],
#     "role": ["brute"],
#     "weapons": ["thrown chair"]}}
#  ]}
# ///

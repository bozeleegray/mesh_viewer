"""Mage Apprentice (#1065), Medium, 25 mm base: the first Mage Hand works, but it does not obey.

It has risen from the open book, taken the apprentice's hat by the tip, and holds it just out of reach. Standing on tiptoe on a
thick tome does not help.

Tousled hair, gritted teeth, a robe too large for him with a patch sewn on and a component pouch at the belt; the right sleeve has
slid down to the elbow. The arm of the hand is two strands of force wound round each other; the pointed hat has stars. Base: floor
boards with a tome, a spilled inkwell, a quill and crumpled sheets.

Size, hit points 49, armor class 15 and challenge 2 from the Monster Manual (2024), as listed on aidedd.org; no such stat block in
SRD 5.1 or 5.2. The hand of force is his Mage Hand.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Mage Apprentice", "diam": 25.0, "size": "M", "height": 31.0, "color": (96, 108, 160)}
TAGS = {"category": "monster",
        "race": "human",
        "creature_type": "humanoid",
        "role": "wizard",
        "weapons": [],
        "gear": ["component pouch", "hat", "spellbook"],
        "armor": "none",
        "features": ["robe", "mage hand", "on tiptoe", "stolen hat", "tousled hair"],
        "pose": "on tiptoe on a book, reaching for the hat that a hand of force holds up"}
INFO = {}


def build():
    return rustmodel.build("mage_apprentice", INFO)  # dnd-models/src/models/mage_apprentice.rs


def measure_height(m):
    """Top of the figure above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mage_apprentice.py",
#  "items": [
#   {"id": "detail:mage_apprentice", "name": "Mage Apprentice", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "hp": 49, "armor_class": 15, "challenge": 2.0, "stat_block": "Mage Apprentice (Monster Manual 2024)", "engraved": "HP 49",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["force"],
#     "environment": ["ruins", "urban"],
#     "features": ["mage hand", "on tiptoe", "robe", "stolen hat", "tousled hair"],
#     "gear": ["component pouch", "hat", "spellbook"],
#     "pose": ["on tiptoe on a book, reaching for the hat that a hand of force holds up"],
#     "race": ["human"],
#     "role": ["wizard"]}}
#  ]}
# ///

"""Lorekeeper (#1764), elf, Medium NPC, 25 mm base: a very old elf follows a line with his forefinger down a scroll so
long, and read so slowly, that its lower end has taken root and sprouts leaves.

- Pose: bent over the scroll, the roll in the left hand, the right forefinger on the line.
- Clothes: layered robe with wide sleeves, a reading lens on a cord, satchel, hair to his knees.
- Base: shelves grown from roots with books and scrolls, an owl on top that tilts its head to read along, a pile of
  books, the sprouting end of the scroll.

NPC of the Library Tree (`village:forest_library_tree`). The SRD has no lorekeeper; the base carries the Commoner
stand-in named in the issue (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Lorekeeper", "diam": 25.0, "size": "M", "height": 21.7, "color": (112, 104, 84)}
TAGS = {"category": "npc", "race": "elf", "creature_type": "humanoid", "role": "lorekeeper", "armor": "none",
        "weapons": [],
        "gear": ["long scroll", "reading lens", "satchel", "books"],
        "features": ["owl reading along", "root shelves", "sprouting scroll", "knee-length hair"],
        "pose": "reading a long scroll, a finger on the line"}
INFO = {}


def build():
    return rustmodel.build("lorekeeper", INFO)  # dnd-models/src/models/lorekeeper.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lorekeeper.py",
#  "items": [
#   {"id": "detail:lorekeeper", "name": "Lorekeeper", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 21.7, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest"],
#     "features": ["knee-length hair", "owl reading along", "root shelves", "sprouting scroll"],
#     "gear": ["books", "long scroll", "reading lens", "satchel"],
#     "pose": ["reading a long scroll, a finger on the line"],
#     "race": ["elf"],
#     "role": ["lorekeeper"]}}
#  ]}
# ///

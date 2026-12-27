"""Red Dragon Wyrmling, Medium, 25 mm base: a baby red dragon rearing on a boulder, a crown of swept-back horns and small brow and cheek horns framing its open jaws.

Built with the Wyrmling kit: the Young Dragon's body, wings, legs, tail,
scales, spines and boulder, with the red dragon's horns, frills and crests (`kits::dragon_heads` in `dnd-models`). It is built in the 50 mm frame, grown outward so every
part stays printable, and halved onto the 25 mm base, which makes it a chubbier, softer-featured baby
dragon rearing on its boulder with its jaws open and wings half spread.

Engraved HP 75 (SRD 5.1 Red Dragon Wyrmling).

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Red Dragon Wyrmling", "diam": 25.0, "size": "M", "height": 18.0, "color": (158, 56, 44)}
TAGS = {"category": "monster", "race": "red dragon wyrmling", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["horn crown", "cheek horns", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "rearing"}
INFO = {}


def build():
    return rustmodel.build("red_dragon_wyrmling", INFO)  # dnd-models/src/models/red_dragon_wyrmling.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/red_dragon_wyrmling.py",
#  "items": [
#   {"id": "detail:red_dragon_wyrmling", "name": "Red Dragon Wyrmling", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/red_dragon_wyrmling.jpg", "hp": 75, "armor_class": 17, "challenge": 4.0, "stat_block": "Red Dragon Wyrmling (SRD 5.1)", "engraved": "HP 75",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["fire", "piercing"],
#     "environment": ["mountain"],
#     "features": ["cheek horns", "claws", "horn crown", "open mouth", "scales", "spines", "tail", "wings"],
#     "gear": ["boulder"],
#     "immunity": ["fire"],
#     "pose": ["rearing"],
#     "race": ["red dragon wyrmling"],
#     "role": ["dragon"]}}
#  ]}
# ///

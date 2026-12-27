"""Black Dragon Wyrmling, Medium, 25 mm base: with forward-curving horns framing a gaunt, skull-like face.

Built with the Wyrmling kit: the Young Dragon's body, wings, legs, tail,
scales, spines and boulder, with the black dragon's horns, frills and crests (`kits::dragon_heads` in `dnd-models`). It is built in the 50 mm frame, grown outward so every
part stays printable, and halved onto the 25 mm base, which makes it a chubbier, softer-featured baby
dragon rearing on its boulder with its jaws open and wings half spread.

Engraved HP 33 (SRD 5.1 Black Dragon Wyrmling).

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Black Dragon Wyrmling", "diam": 25.0, "size": "M", "height": 18.0, "color": (44, 44, 48)}
TAGS = {"category": "monster", "race": "black dragon wyrmling", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["forward-curving horns", "skull-like face", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "rearing"}
INFO = {}


def build():
    return rustmodel.build("black_dragon_wyrmling", INFO)  # dnd-models/src/models/black_dragon_wyrmling.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/black_dragon_wyrmling.py",
#  "items": [
#   {"id": "detail:black_dragon_wyrmling", "name": "Black Dragon Wyrmling", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/black_dragon_wyrmling.jpg", "hp": 33, "armor_class": 17, "challenge": 2.0, "stat_block": "Black Dragon Wyrmling (SRD 5.1)", "engraved": "HP 33",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["acid", "piercing"],
#     "environment": ["swamp"],
#     "features": ["claws", "forward-curving horns", "open mouth", "scales", "skull-like face", "spines", "tail", "wings"],
#     "gear": ["boulder"],
#     "immunity": ["acid"],
#     "pose": ["rearing"],
#     "race": ["black dragon wyrmling"],
#     "role": ["dragon"]}}
#  ]}
# ///

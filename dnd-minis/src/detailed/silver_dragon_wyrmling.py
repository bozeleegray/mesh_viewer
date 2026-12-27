"""Silver Dragon Wyrmling, Medium, 25 mm base: with a smooth sweeping head frill webbed back from the brow, short horns and a chin frill.

Built with the Wyrmling kit: the Young Dragon's body, wings, legs, tail,
scales, spines and boulder, with the silver dragon's horns, frills and crests (`kits::dragon_heads` in `dnd-models`). It is built in the 50 mm frame, grown outward so every
part stays printable, and halved onto the 25 mm base, which makes it a chubbier, softer-featured baby
dragon rearing on its boulder with its jaws open and wings half spread.

Engraved HP 45 (SRD 5.1 Silver Dragon Wyrmling).

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Silver Dragon Wyrmling", "diam": 25.0, "size": "M", "height": 18.0, "color": (192, 198, 206)}
TAGS = {"category": "monster", "race": "silver dragon wyrmling", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["head frill", "chin frill", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "rearing"}
INFO = {}


def build():
    return rustmodel.build("silver_dragon_wyrmling", INFO)  # dnd-models/src/models/silver_dragon_wyrmling.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/silver_dragon_wyrmling.py",
#  "items": [
#   {"id": "detail:silver_dragon_wyrmling", "name": "Silver Dragon Wyrmling", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/silver_dragon_wyrmling.jpg", "hp": 45, "armor_class": 17, "challenge": 2.0, "stat_block": "Silver Dragon Wyrmling (SRD 5.1)", "engraved": "HP 45",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["cold", "piercing"],
#     "environment": ["feywild", "mountain"],
#     "features": ["chin frill", "claws", "head frill", "open mouth", "scales", "spines", "tail", "wings"],
#     "gear": ["boulder"],
#     "immunity": ["cold"],
#     "pose": ["rearing"],
#     "race": ["silver dragon wyrmling"],
#     "role": ["dragon"]}}
#  ]}
# ///

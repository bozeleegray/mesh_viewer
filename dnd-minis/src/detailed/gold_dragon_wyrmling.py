"""Gold Dragon Wyrmling, Medium, 25 mm base: with whisker tendrils trailing from snout and jaw, swept ringed horns and soft jaw frills.

Built with the Wyrmling kit: the Young Dragon's body, wings, legs, tail,
scales, spines and boulder, with the gold dragon's horns, frills and crests (`kits::dragon_heads` in `dnd-models`). It is built in the 50 mm frame, grown outward so every
part stays printable, and halved onto the 25 mm base, which makes it a chubbier, softer-featured baby
dragon rearing on its boulder with its jaws open and wings half spread.

Engraved HP 60 (SRD 5.1 Gold Dragon Wyrmling).

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Gold Dragon Wyrmling", "diam": 25.0, "size": "M", "height": 18.0, "color": (214, 174, 74)}
TAGS = {"category": "monster", "race": "gold dragon wyrmling", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["whiskers", "swept horns", "frills", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "rearing"}
INFO = {}


def build():
    return rustmodel.build("gold_dragon_wyrmling", INFO)  # dnd-models/src/models/gold_dragon_wyrmling.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gold_dragon_wyrmling.py",
#  "items": [
#   {"id": "detail:gold_dragon_wyrmling", "name": "Gold Dragon Wyrmling", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/gold_dragon_wyrmling.jpg", "hp": 60, "armor_class": 17, "challenge": 3.0, "stat_block": "Gold Dragon Wyrmling (SRD 5.1)", "engraved": "HP 60",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["fire", "piercing"],
#     "environment": ["astral-plane", "grassland", "ruins", "water"],
#     "features": ["claws", "frills", "open mouth", "scales", "spines", "swept horns", "tail", "whiskers", "wings"],
#     "gear": ["boulder"],
#     "immunity": ["fire"],
#     "pose": ["rearing"],
#     "race": ["gold dragon wyrmling"],
#     "role": ["dragon"]}}
#  ]}
# ///

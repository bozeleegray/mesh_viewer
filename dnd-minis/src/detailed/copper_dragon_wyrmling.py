"""Copper Dragon Wyrmling, Medium, 25 mm base: with long segmented horns sweeping straight back off a heavy brow ridge.

Built with the Wyrmling kit: the Young Dragon's body, wings, legs, tail,
scales, spines and boulder, with the copper dragon's horns, frills and crests (`kits::dragon_heads` in `dnd-models`). It is built in the 50 mm frame, grown outward so every
part stays printable, and halved onto the 25 mm base, which makes it a chubbier, softer-featured baby
dragon rearing on its boulder with its jaws open and wings half spread.

Engraved HP 22 (SRD 5.1 Copper Dragon Wyrmling).

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Copper Dragon Wyrmling", "diam": 25.0, "size": "M", "height": 18.0, "color": (180, 100, 64)}
TAGS = {"category": "monster", "race": "copper dragon wyrmling", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["segmented horns", "heavy brow", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "rearing"}
INFO = {}


def build():
    return rustmodel.build("copper_dragon_wyrmling", INFO)  # dnd-models/src/models/copper_dragon_wyrmling.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/copper_dragon_wyrmling.py",
#  "items": [
#   {"id": "detail:copper_dragon_wyrmling", "name": "Copper Dragon Wyrmling", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/copper_dragon_wyrmling.jpg", "hp": 22, "armor_class": 16, "challenge": 1.0, "stat_block": "Copper Dragon Wyrmling (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["acid", "piercing"],
#     "environment": ["hills", "mountain"],
#     "features": ["claws", "heavy brow", "open mouth", "scales", "segmented horns", "spines", "tail", "wings"],
#     "gear": ["boulder"],
#     "immunity": ["acid"],
#     "pose": ["rearing"],
#     "race": ["copper dragon wyrmling"],
#     "role": ["dragon"]}}
#  ]}
# ///

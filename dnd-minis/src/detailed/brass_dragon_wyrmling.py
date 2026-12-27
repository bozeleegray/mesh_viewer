"""Brass Dragon Wyrmling, Medium, 25 mm base: with a blade-like head plate of swept fins flaring back from the brow and a chin ridge.

Built with the Wyrmling kit: the Young Dragon's body, wings, legs, tail,
scales, spines and boulder, with the brass dragon's horns, frills and crests (`kits::dragon_heads` in `dnd-models`). It is built in the 50 mm frame, grown outward so every
part stays printable, and halved onto the 25 mm base, which makes it a chubbier, softer-featured baby
dragon rearing on its boulder with its jaws open and wings half spread.

Engraved HP 16 (SRD 5.1 Brass Dragon Wyrmling).

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Brass Dragon Wyrmling", "diam": 25.0, "size": "M", "height": 18.0, "color": (200, 156, 76)}
TAGS = {"category": "monster", "race": "brass dragon wyrmling", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["head plate", "chin ridge", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "rearing"}
INFO = {}


def build():
    return rustmodel.build("brass_dragon_wyrmling", INFO)  # dnd-models/src/models/brass_dragon_wyrmling.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/brass_dragon_wyrmling.py",
#  "items": [
#   {"id": "detail:brass_dragon_wyrmling", "name": "Brass Dragon Wyrmling", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/brass_dragon_wyrmling.jpg", "hp": 16, "armor_class": 16, "challenge": 1.0, "stat_block": "Brass Dragon Wyrmling (SRD 5.1)", "engraved": "HP 16",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["fire", "piercing"],
#     "environment": ["desert"],
#     "features": ["chin ridge", "claws", "head plate", "open mouth", "scales", "spines", "tail", "wings"],
#     "gear": ["boulder"],
#     "immunity": ["fire"],
#     "pose": ["rearing"],
#     "race": ["brass dragon wyrmling"],
#     "role": ["dragon"]}}
#  ]}
# ///

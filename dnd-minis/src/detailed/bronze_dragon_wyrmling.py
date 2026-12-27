"""Bronze Dragon Wyrmling, Medium, 25 mm base: with swept ringed horns, a ridged frill fanned between horn and jaw and tendrils on the jaw.

Built with the Wyrmling kit: the Young Dragon's body, wings, legs, tail,
scales, spines and boulder, with the bronze dragon's horns, frills and crests (`kits::dragon_heads` in `dnd-models`). It is built in the 50 mm frame, grown outward so every
part stays printable, and halved onto the 25 mm base, which makes it a chubbier, softer-featured baby
dragon rearing on its boulder with its jaws open and wings half spread.

Engraved HP 32 (SRD 5.1 Bronze Dragon Wyrmling).

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Bronze Dragon Wyrmling", "diam": 25.0, "size": "M", "height": 18.0, "color": (154, 112, 56)}
TAGS = {"category": "monster", "race": "bronze dragon wyrmling", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["swept horns", "ridged frill", "jaw tendrils", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "rearing"}
INFO = {}


def build():
    return rustmodel.build("bronze_dragon_wyrmling", INFO)  # dnd-models/src/models/bronze_dragon_wyrmling.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bronze_dragon_wyrmling.py",
#  "items": [
#   {"id": "detail:bronze_dragon_wyrmling", "name": "Bronze Dragon Wyrmling", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/bronze_dragon_wyrmling.jpg", "hp": 32, "armor_class": 17, "challenge": 2.0, "stat_block": "Bronze Dragon Wyrmling (SRD 5.1)", "engraved": "HP 32",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["lightning", "piercing"],
#     "environment": ["water"],
#     "features": ["claws", "jaw tendrils", "open mouth", "ridged frill", "scales", "spines", "swept horns", "tail", "wings"],
#     "gear": ["boulder"],
#     "immunity": ["lightning"],
#     "pose": ["rearing"],
#     "race": ["bronze dragon wyrmling"],
#     "role": ["dragon"]}}
#  ]}
# ///

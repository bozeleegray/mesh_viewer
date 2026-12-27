"""White Dragon Wyrmling, Medium, 25 mm base: with a crest frill webbed between spines sweeping back from the brow and a blunt, beaked snout.

Built with the Wyrmling kit: the Young Dragon's body, wings, legs, tail,
scales, spines and boulder, with the white dragon's horns, frills and crests (`kits::dragon_heads` in `dnd-models`). It is built in the 50 mm frame, grown outward so every
part stays printable, and halved onto the 25 mm base, which makes it a chubbier, softer-featured baby
dragon rearing on its boulder with its jaws open and wings half spread.

Engraved HP 32 (SRD 5.1 White Dragon Wyrmling).

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "White Dragon Wyrmling", "diam": 25.0, "size": "M", "height": 18.0, "color": (224, 228, 234)}
TAGS = {"category": "monster", "race": "white dragon wyrmling", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["crest frill", "beaked snout", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "rearing"}
INFO = {}


def build():
    return rustmodel.build("white_dragon_wyrmling", INFO)  # dnd-models/src/models/white_dragon_wyrmling.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/white_dragon_wyrmling.py",
#  "items": [
#   {"id": "detail:white_dragon_wyrmling", "name": "White Dragon Wyrmling", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/white_dragon_wyrmling.jpg", "hp": 32, "armor_class": 16, "challenge": 2.0, "stat_block": "White Dragon Wyrmling (SRD 5.1)", "engraved": "HP 32",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["cold", "piercing"],
#     "environment": ["arctic", "mountain"],
#     "features": ["beaked snout", "claws", "crest frill", "open mouth", "scales", "spines", "tail", "wings"],
#     "gear": ["boulder"],
#     "immunity": ["cold"],
#     "pose": ["rearing"],
#     "race": ["white dragon wyrmling"],
#     "role": ["dragon"]}}
#  ]}
# ///

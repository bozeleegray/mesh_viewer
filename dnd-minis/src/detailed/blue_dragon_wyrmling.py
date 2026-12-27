"""Blue Dragon Wyrmling, Medium, 25 mm base: a baby blue dragon rearing on a boulder, a single great horn rising off its snout, short brow horns and frilled ears over its open jaws.

Built with the Wyrmling kit: the Young Dragon's body, wings, legs, tail,
scales, spines and boulder, with the blue dragon's horns, frills and crests (`kits::dragon_heads` in `dnd-models`). It is built in the 50 mm frame, grown outward so every
part stays printable, and halved onto the 25 mm base, which makes it a chubbier, softer-featured baby
dragon rearing on its boulder with its jaws open and wings half spread.

Engraved HP 52 (SRD 5.1 Blue Dragon Wyrmling).

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Blue Dragon Wyrmling", "diam": 25.0, "size": "M", "height": 18.0, "color": (64, 100, 164)}
TAGS = {"category": "monster", "race": "blue dragon wyrmling", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["snout horn", "frilled ears", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "rearing"}
INFO = {}


def build():
    return rustmodel.build("blue_dragon_wyrmling", INFO)  # dnd-models/src/models/blue_dragon_wyrmling.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/blue_dragon_wyrmling.py",
#  "items": [
#   {"id": "detail:blue_dragon_wyrmling", "name": "Blue Dragon Wyrmling", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/blue_dragon_wyrmling.jpg", "hp": 52, "armor_class": 17, "challenge": 3.0, "stat_block": "Blue Dragon Wyrmling (SRD 5.1)", "engraved": "HP 52",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["lightning", "piercing"],
#     "environment": ["desert"],
#     "features": ["claws", "frilled ears", "open mouth", "scales", "snout horn", "spines", "tail", "wings"],
#     "gear": ["boulder"],
#     "immunity": ["lightning"],
#     "pose": ["rearing"],
#     "race": ["blue dragon wyrmling"],
#     "role": ["dragon"]}}
#  ]}
# ///

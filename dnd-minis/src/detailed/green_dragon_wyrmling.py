"""Green Dragon Wyrmling, Medium, 25 mm base: a baby green dragon rearing on a boulder, swept ringed horns, cheek horns, fan frills behind the jaw and a crest of spikes over its open jaws.

Built with the Wyrmling kit: the Young Dragon's body, wings, legs, tail,
scales, spines and boulder, with the Young Green Dragon's own horns, cheek horns, frills and crest. It is built in the 50 mm frame, grown outward so every
part stays printable, and halved onto the 25 mm base, which makes it a chubbier, softer-featured baby
dragon rearing on its boulder with its jaws open and wings half spread.

Engraved HP 38 (SRD 5.1 Green Dragon Wyrmling).

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Green Dragon Wyrmling", "diam": 25.0, "size": "M", "height": 18.0, "color": (96, 128, 86)}
TAGS = {"category": "monster", "race": "green dragon wyrmling", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["horns", "frills", "crest", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "rearing"}
INFO = {}


def build():
    return rustmodel.build("green_dragon_wyrmling", INFO)  # dnd-models/src/models/green_dragon_wyrmling.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/green_dragon_wyrmling.py",
#  "items": [
#   {"id": "detail:green_dragon_wyrmling", "name": "Green Dragon Wyrmling", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/green_dragon_wyrmling.jpg", "hp": 38, "armor_class": 17, "challenge": 2.0, "stat_block": "Green Dragon Wyrmling (SRD 5.1)", "engraved": "HP 38",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["piercing", "poison"],
#     "environment": ["forest", "jungle"],
#     "features": ["claws", "crest", "frills", "horns", "open mouth", "scales", "spines", "tail", "wings"],
#     "gear": ["boulder"],
#     "immunity": ["poison"],
#     "pose": ["rearing"],
#     "race": ["green dragon wyrmling"],
#     "role": ["dragon"]}}
#  ]}
# ///

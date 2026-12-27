"""Baboon (#1086), Small, 25 mm base: a male baboon up on a rock with a traveler's coin purse in his fist, showing his
canines to whoever wants it back.

Dog-like muzzle, brow ridge, cape of long hair over the shoulders, sitting pads, crooked tail with a tuft. Base: split
boulder, dry grass, spilled coins.

Stat block: Baboon, SRD 5.1 and 5.2 (HP 3).
"""
from detailkit import rustmodel

META = {"name": "Baboon", "diam": 25.0, "size": "S", "height": 13.0, "color": (138, 122, 98)}
TAGS = {"category": "monster", "race": "baboon", "creature_type": "beast", "role": "thief", "armor": "none",
        "weapons": ["bite"], "gear": ["stolen coin purse"],
        "features": ["long canines", "cape of hair", "tufted tail", "spilled coins"],
        "pose": "threat display on a rock, a stolen purse in one hand"}


def build():
    return rustmodel.build("baboon")  # dnd-models/src/models/baboon.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/baboon.py",
#  "items": [
#   {"id": "detail:baboon", "name": "Baboon", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 13.0, "preview": "dnd-minis/previews/detail/baboon.jpg", "hp": 3, "armor_class": 12, "challenge": 0.0, "stat_block": "Baboon (SRD 5.1)", "engraved": "HP 3",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["forest", "grassland", "hills", "jungle"],
#     "features": ["cape of hair", "long canines", "spilled coins", "tufted tail"],
#     "gear": ["stolen coin purse"],
#     "pose": ["threat display on a rock, a stolen purse in one hand"],
#     "race": ["baboon"],
#     "role": ["thief"],
#     "weapons": ["bite"]}}
#  ]}
# ///

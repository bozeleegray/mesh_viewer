"""Githyanki Knight (#1056), Medium, 25 mm base: end of the line.

In plate armor, the silver sword drawn back over her head, she has picked up a silver cord in the mist of the Astral Plane and follows it
with her fingers. It runs between her feet, round a rock, and into the back of a dreaming wizard in a nightcap, who hopes that the rock is
large enough.

Gaunt face, serrated ears, a topknot in a ring; breastplate with a keel, pauldrons with three points, tassets, pointed sabatons, an empty
scabbard. The sword has a toothed back, a guard like two wings and runes in the fuller. Base: mist.

Size, hit points 117, armor class 18 and challenge 8 from the Monster Manual (2024), as listed on aidedd.org; no such stat block in SRD
5.1 or 5.2. Plate armor and Silver Sword are in the stat block, and so is the cutting of the cord.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Githyanki Knight", "diam": 25.0, "size": "M", "height": 29.5, "color": (168, 174, 186)}
TAGS = {"category": "monster",
        "race": "githyanki",
        "creature_type": "aberration",
        "role": "knight",
        "weapons": ["silver greatsword"],
        "gear": ["silver cord", "scabbard"],
        "armor": "plate",
        "features": ["serrated pointed ears", "flat nose", "gaunt", "topknot", "wizard in a nightcap"],
        "pose": "sword drawn back over the head, following a silver cord with the other hand"}
INFO = {}


def build():
    return rustmodel.build("githyanki_knight", INFO)  # dnd-models/src/models/githyanki_knight.rs


def measure_height(m):
    """Top of the figure above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/githyanki_knight.py",
#  "items": [
#   {"id": "detail:githyanki_knight", "name": "Githyanki Knight", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.5, "hp": 117, "armor_class": 18, "challenge": 8.0, "stat_block": "Githyanki Knight (Monster Manual 2024)", "engraved": "HP 117",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["aberration"],
#     "damage": ["psychic", "slashing"],
#     "environment": ["astral-plane"],
#     "features": ["flat nose", "gaunt", "serrated pointed ears", "topknot", "wizard in a nightcap"],
#     "gear": ["scabbard", "silver cord"],
#     "pose": ["sword drawn back over the head, following a silver cord with the other hand"],
#     "race": ["githyanki"],
#     "role": ["knight"],
#     "weapons": ["silver greatsword"]}}
#  ]}
# ///

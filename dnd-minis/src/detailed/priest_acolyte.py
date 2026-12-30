"""Priest Acolyte (#1072), Medium, 25 mm base: the first procession.

The novice swings the censer much too hard, eyes on it and not on the way, the hymnal clutched to the breast. Smoke
curls away over the shoulder. A bowl of hair, a robe with a rope belt, a small sun on a cord. The candle that stood
in the way lies on the paving in pieces.

Size, hit points 11, armor class 13 and challenge 1/4: Priest Acolyte of SRD 5.2. Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Priest Acolyte", "diam": 25.0, "size": "M", "height": 29.9, "color": (196, 186, 160)}
TAGS = {"category": "monster",
        "race": "human",
        "creature_type": "humanoid",
        "role": "priest",
        "weapons": ["censer"],
        "gear": ["robe", "rope belt", "hymnal", "sun pendant", "candle"],
        "armor": "none",
        "features": ["bowl haircut", "smoke"],
        "pose": "swinging a censer, a hymnal hugged to the breast"}
INFO = {}


def build():
    return rustmodel.build("priest_acolyte", INFO)  # dnd-models/src/models/priest_acolyte.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/priest_acolyte.py",
#  "items": [
#   {"id": "detail:priest_acolyte", "name": "Priest Acolyte", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.9, "hp": 11, "armor_class": 13, "challenge": 0.25, "stat_block": "Priest Acolyte (SRD 5.2)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning", "radiant"],
#     "environment": ["temple", "urban"],
#     "features": ["bowl haircut", "smoke"],
#     "gear": ["candle", "hymnal", "robe", "rope belt", "sun pendant"],
#     "pose": ["swinging a censer, a hymnal hugged to the breast"],
#     "race": ["human"],
#     "role": ["priest"],
#     "weapons": ["censer"]}}
#  ]}
# ///

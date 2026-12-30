"""Kuo-toa Archpriest (#1062), Medium, 25 mm base: the miter is alive.

The miter is alive. An octopus sits on the head of the archpriest, interprets the omens and points the way with one
arm; the archpriest follows with a raised hand. The omens are three fish on a stone, head to head. A cape with rows of
scallops, a great shell on the breast, a scepter whose crab claws hold a shell with an eye of pearl that spits
lightning. Base: wet rock with candles.

Size, hit points 105, armor class 13 and challenge 6 from the Monster Manual (2024), as listed on aidedd.org; no such
stat block in SRD 5.1 or 5.2. Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Kuo-toa Archpriest", "diam": 25.0, "size": "M", "height": 20.8, "color": (104, 120, 152)}
TAGS = {"category": "monster",
        "race": "kuo-toa",
        "creature_type": "aberration",
        "role": "priest",
        "weapons": ["scepter"],
        "gear": ["cape", "scallop shells", "candles", "harness", "shell belt"],
        "armor": "none",
        "features": ["fish head", "scales", "fins", "webbed hands", "webbed feet", "octopus", "lightning"],
        "pose": "scepter planted, one hand raised in blessing, an octopus for a miter"}
INFO = {}


def build():
    return rustmodel.build("kuo_toa_archpriest", INFO)  # dnd-models/src/models/kuo_toa_archpriest.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kuo_toa_archpriest.py",
#  "items": [
#   {"id": "detail:kuo_toa_archpriest", "name": "Kuo-toa Archpriest", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.8, "hp": 105, "armor_class": 13, "challenge": 6.0, "stat_block": "Kuo-toa Archpriest (Monster Manual 2024)", "engraved": "HP 105",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["lightning"],
#     "environment": ["caves", "coast", "underdark", "water"],
#     "features": ["fins", "fish head", "lightning", "octopus", "scales", "webbed feet", "webbed hands"],
#     "gear": ["candles", "cape", "harness", "scallop shells", "shell belt"],
#     "pose": ["scepter planted, one hand raised in blessing, an octopus for a miter"],
#     "race": ["kuo-toa"],
#     "role": ["priest"],
#     "weapons": ["scepter"]}}
#  ]}
# ///

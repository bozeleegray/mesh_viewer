"""Lizardfolk Geomancer (#1064), Medium, 25 mm base: the snail takes the view as its due.

At a sign of its open hand the bedrock rises out of the swamp, stone upon stone, with splinters round the foot. So
does the snail that sat on it, which takes the view as its due. A staff of root wood whose split end holds a crystal
and which still grows leaves, a mantle of leaves in two rows, loincloth on a rope belt. Base: swamp earth with
mushrooms.

Size, hit points 33, armor class 13 and challenge 2 from the Monster Manual (2024), as listed on aidedd.org; no such
stat block in SRD 5.1 or 5.2. Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Lizardfolk Geomancer", "diam": 25.0, "size": "M", "height": 29.2, "color": (104, 128, 92)}
TAGS = {"category": "monster",
        "race": "lizardfolk",
        "creature_type": "elemental",
        "role": "geomancer",
        "weapons": ["staff"],
        "gear": ["crystal", "leaf mantle", "rope belt"],
        "armor": "none",
        "features": ["loincloth", "scales", "claws", "tail", "crest", "stone pillar", "snail", "mushrooms"],
        "pose": "staff planted, raising a pillar of stone with an open hand"}
INFO = {}


def build():
    return rustmodel.build("lizardfolk_geomancer", INFO)  # dnd-models/src/models/lizardfolk_geomancer.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lizardfolk_geomancer.py",
#  "items": [
#   {"id": "detail:lizardfolk_geomancer", "name": "Lizardfolk Geomancer", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.2, "hp": 33, "armor_class": 13, "challenge": 2.0, "stat_block": "Lizardfolk Geomancer (Monster Manual 2024)", "engraved": "HP 33",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest", "swamp"],
#     "features": ["claws", "crest", "loincloth", "mushrooms", "scales", "snail", "stone pillar", "tail"],
#     "gear": ["crystal", "leaf mantle", "rope belt"],
#     "pose": ["staff planted, raising a pillar of stone with an open hand"],
#     "race": ["lizardfolk"],
#     "role": ["geomancer"],
#     "weapons": ["staff"]}}
#  ]}
# ///

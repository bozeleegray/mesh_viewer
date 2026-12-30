"""Manes (#1066), Small, 25 mm base: manes attack whatever looks weaker than they are.

This one has found a mouse. The mouse has a darning needle and has not run away, and that was not part of the plan: one claw is
still raised, the other hand is no longer sure.

A bloated, hunched body with ribs and spine showing, a swollen head with sunken eyes of two sizes, ragged teeth, torn ears and a
few strands of hair, long clawed hands, a rag round the hips, sores. Base: cracked waste with bones.

Size, hit points 9, armor class 9 and challenge 1/8 from the Monster Manual (2024), as listed on aidedd.org; no such stat block in
SRD 5.1 or 5.2. The raised claw is its Claw.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Manes", "diam": 25.0, "size": "S", "height": 20.0, "color": (150, 148, 128)}
TAGS = {"category": "monster",
        "race": "demon",
        "creature_type": "fiend",
        "role": "brute",
        "weapons": ["claws"],
        "gear": ["rag"],
        "armor": "none",
        "features": ["bloated", "ragged teeth", "sores", "sunken eyes", "mouse with a needle"],
        "pose": "hunched, one claw raised over a mouse that stands its ground"}
INFO = {}


def build():
    return rustmodel.build("manes", INFO)  # dnd-models/src/models/manes.rs


def measure_height(m):
    """Top of the figure above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/manes.py",
#  "items": [
#   {"id": "detail:manes", "name": "Manes", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 20.0, "hp": 9, "armor_class": 9, "challenge": 0.125, "stat_block": "Manes (Monster Manual 2024)", "engraved": "HP 9",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["slashing"],
#     "environment": ["abyss"],
#     "features": ["bloated", "mouse with a needle", "ragged teeth", "sores", "sunken eyes"],
#     "gear": ["rag"],
#     "immunity": ["poison"],
#     "pose": ["hunched, one claw raised over a mouse that stands its ground"],
#     "race": ["demon"],
#     "resistance": ["cold", "fire", "lightning"],
#     "role": ["brute"],
#     "weapons": ["claws"]}}
#  ]}
# ///

"""Pixie (#1071), Tiny, 25 mm base: the cat was hunting her. Now it sleeps, and she asks for quiet.

- Pose: barefoot on a toadstool, a finger at her lips; the last of the dust runs from her right hand onto the cat.
- Dress: two rows of petals, a bodice of leaves, a wreath of seven flowers; butterfly wings, pointed ears.
- Base: soil with the toadstool, two small ones, grass, the cat asleep in a curl. The spell is Sleep.

Statistics: Pixie from the Monster Manual (2024), as listed on aidedd.org (AC 15, HP 9, CR 1/4); no such stat block in
SRD 5.1 or 5.2. The height is the intended one: the figure has not been built yet. The scene is an original design.
Conventions: millimeters, Z up above the base top, it faces -Y, x > 0 is its left.
"""
from detailkit import rustmodel

META = {"name": "Pixie", "diam": 25.0, "size": "T", "height": 26.0, "color": (150, 176, 96)}
TAGS = {"category": "monster", "race": "pixie", "creature_type": "fey", "role": "spellcaster",
        "weapons": [],
        "gear": ["dress of petals", "wreath of flowers"],
        "armor": "none",
        "features": ["butterfly wings", "pointed ears", "faerie dust", "finger at the lips", "toadstool", "sleeping cat"],
        "pose": "on a toadstool, a finger at the lips, dust running from the other hand"}
INFO = {}


def build():
    return rustmodel.build("pixie", INFO)  # dnd-models/src/models/pixie.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/pixie.py",
#  "items": [
#   {"id": "detail:pixie", "name": "Pixie", "kind": "monster", "size": "T", "base_mm": 25.0, "height_mm": 26.0, "hp": 9, "armor_class": 15, "challenge": 0.25, "stat_block": "Pixie (Monster Manual 2024)", "engraved": "HP 9",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "damage": ["radiant"],
#     "environment": ["feywild", "forest"],
#     "features": ["butterfly wings", "faerie dust", "finger at the lips", "pointed ears", "sleeping cat", "toadstool"],
#     "gear": ["dress of petals", "wreath of flowers"],
#     "pose": ["on a toadstool, a finger at the lips, dust running from the other hand"],
#     "race": ["pixie"],
#     "role": ["spellcaster"]}}
#  ]}
# ///

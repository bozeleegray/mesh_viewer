"""Slaad Tadpole (#1078), Tiny, 25 mm base. Ravenous and an hour old. It has eaten its way through a knight's rations and
has gone on to the helmet; two bites are gone from the brim, and it is not going to share.

A head with a wide mouth full of teeth on a fat body with warts, four short legs, a finned tail in an S, a splinter of
the brim between the teeth. Base: plates of the ground of Limbo, the kettle helmet on its crown, two gnawed bones.

Size, hit points 7, armor class 12 and challenge 1/8 from the Monster Manual (2024), as listed on aidedd.org; its only
attack is the Bite.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Slaad Tadpole", "diam": 25.0, "size": "S", "height": 12.5, "color": (120, 92, 96)}
TAGS = {"category": "monster",
        "race": "slaad",
        "creature_type": "aberration",
        "role": "brute",
        "weapons": [],
        "gear": ["kettle helmet", "bones"],
        "armor": "none",
        "features": ["tadpole", "wide mouth", "teeth", "finned tail", "warts", "bite marks"],
        "pose": "crouching over a helmet, mouth open"}
INFO = {}


def build():
    return rustmodel.build("slaad_tadpole", INFO)  # dnd-models/src/models/slaad_tadpole.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/slaad_tadpole.py",
#  "items": [
#   {"id": "detail:slaad_tadpole", "name": "Slaad Tadpole", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 12.5, "hp": 7, "armor_class": 12, "challenge": 0.125, "stat_block": "Slaad Tadpole (Monster Manual 2024)", "engraved": "HP 7",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["piercing"],
#     "environment": ["astral-plane"],
#     "features": ["bite marks", "finned tail", "tadpole", "teeth", "warts", "wide mouth"],
#     "gear": ["bones", "kettle helmet"],
#     "pose": ["crouching over a helmet, mouth open"],
#     "race": ["slaad"],
#     "resistance": ["acid", "cold", "fire", "lightning", "thunder"],
#     "role": ["brute"]}}
#  ]}
# ///

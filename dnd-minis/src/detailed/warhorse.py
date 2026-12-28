"""Warhorse (#1087), Large, 50 mm base: a saddled warhorse standing square on four legs, its head carried high and alert,
the mane falling down both sides of the crest and the tail hanging to the hocks.

Saddle with pommel and cantle, a girth, stirrup leathers with D-ring stirrups, and a bridle with browband, noseband,
bit and cheek straps. Base: packed earth with a few tufts of grass.

Engraved HP 19 (SRD 5.1 Warhorse, AC 11, CR 1/2).

Conventions: millimeters, Z up, the warhorse faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Warhorse", "diam": 50.0, "size": "L", "height": 21.0, "color": (116, 84, 58)}
TAGS = {"category": "monster", "race": "warhorse", "creature_type": "beast", "role": "mount", "armor": "none",
        "weapons": ["hooves"], "gear": ["saddle", "bridle", "girth", "stirrups"],
        "features": ["flowing mane", "hanging tail", "saddle", "bridle", "stirrups"],
        "pose": "standing square on four legs, head carried high and alert, saddled and bridled"}
INFO = {}


def build():
    return rustmodel.build("warhorse", INFO)  # dnd-models/src/models/warhorse.rs


def measure_height(m):
    """Ear tips above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/warhorse.py",
#  "items": [
#   {"id": "detail:warhorse", "name": "Warhorse", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 21.0, "hp": 19, "armor_class": 11, "challenge": 0.5, "stat_block": "Warhorse (SRD 5.1)", "engraved": "HP 19",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland", "hills"],
#     "features": ["bridle", "flowing mane", "hanging tail", "saddle", "stirrups"],
#     "gear": ["bridle", "girth", "saddle", "stirrups"],
#     "pose": ["standing square on four legs, head carried high and alert, saddled and bridled"],
#     "race": ["warhorse"],
#     "role": ["mount"],
#     "weapons": ["hooves"]}}
#  ]}
# ///

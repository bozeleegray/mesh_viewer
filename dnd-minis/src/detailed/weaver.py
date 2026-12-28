"""Weaver (#1712), Medium NPC, 25 mm base: an old weaver holds the finished cloth up by its corners and has just found the
hole in it. The thread that is missing there runs down over the pattern to the kitten at her feet.

- Pose: both fists at chin height on the upper edge of the cloth, her eyes over the spectacles on the hole; the lower edge
  of the cloth lies against her skirt.
- Clothes: long skirt, apron with a pocket of yarn on each hip, fringed shawl with a point at the back, shears on a
  ribbon. Hair in a bun with the shuttle stuck through it.
- Base: flagstones; upright loom with a web begun on it and clay weights on the warp, basket of yarn, kitten wound up in
  the thread.

Townsfolk NPC of the Weaver's Cottage (`village:rustic_weaver`); the SRD has no weaver, so the base carries the Commoner
stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Weaver", "diam": 25.0, "size": "M", "height": 22.0, "color": (150, 116, 128)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "weaver", "armor": "none",
        "weapons": [],
        "gear": ["cloth", "shuttle", "shears", "yarn balls", "upright loom", "yarn basket"],
        "features": ["spectacles", "hair bun", "fringed shawl", "hole in the cloth", "kitten tangled in thread"],
        "pose": "holding a finished cloth up by its corners and finding a hole in it"}
INFO = {}


def build():
    return rustmodel.build("weaver", INFO)  # dnd-models/src/models/weaver.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/weaver.py",
#  "items": [
#   {"id": "detail:weaver", "name": "Weaver", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["fringed shawl", "hair bun", "hole in the cloth", "kitten tangled in thread", "spectacles"],
#     "gear": ["cloth", "shears", "shuttle", "upright loom", "yarn balls", "yarn basket"],
#     "pose": ["holding a finished cloth up by its corners and finding a hole in it"],
#     "race": ["human"],
#     "role": ["weaver"]}}
#  ]}
# ///

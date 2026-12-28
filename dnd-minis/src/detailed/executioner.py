"""Executioner (#1733), Medium NPC, 25 mm base: the headsman waiting on his scaffold, both fists on the axe.

A big man, feet planted wide, stands square to the crowd and looks down at the block through the holes of his hood.
The great bearded axe rests head down on the boards between him and them. A raven on the block caws up at him.

Body: an elliptical torso profile with a gut (`Torso`) under modelled chest, back and shoulders. Hood: the draped head and
the cowl over the shoulders are one surface (`Cowl` is a solid of revolution with a rippled, ragged hem). Wide studded belt,
long split leather apron (`Apron`, a curved sheet hung from the belt), bracers, whetstone in a loop, coin purse.

Base: scaffold boards with nails and grain, the notched block with axe cuts, a wicker basket of straw, a post with a shackle
on a chain, a coiled noose.

Townsfolk NPC; the SRD has no executioner, so the base carries the Veteran stand-in (HP 58).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Executioner", "diam": 25.0, "size": "M", "height": 26.6, "color": (120, 98, 92)}
TAGS = {"category": "npc", "creature_type": "humanoid", "race": "human", "role": "executioner", "armor": "leather",
        "weapons": ["greataxe"], "gear": ["whetstone", "purse", "noose", "shackle"],
        "features": ["executioner's hood", "bare arms", "studded belt", "leather apron", "scaffold", "headsman's block",
                     "wicker basket", "raven"],
        "pose": "waiting on the scaffold, both hands on the axe, its head down between his boots"}
INFO = {}


def build():
    return rustmodel.build("executioner", INFO)  # dnd-models/src/models/executioner.rs


def measure_height(m):
    """Top of the hood above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/executioner.py",
#  "items": [
#   {"id": "detail:executioner", "name": "Executioner", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 26.6, "preview": "dnd-minis/previews/detail/executioner.jpg", "hp": 58, "armor_class": 17, "challenge": 3.0, "stat_block": "Veteran (SRD 5.1)", "engraved": "HP 58 (Veteran)",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["urban"],
#     "features": ["bare arms", "executioner's hood", "headsman's block", "leather apron", "raven", "scaffold", "studded belt", "wicker basket"],
#     "gear": ["noose", "purse", "shackle", "whetstone"],
#     "pose": ["waiting on the scaffold, both hands on the axe, its head down between his boots"],
#     "race": ["human"],
#     "role": ["executioner"],
#     "weapons": ["greataxe"]}}
#  ]}
# ///

"""Shopkeeper (#1719), Small gnome on a 25 mm base, a new NPC: stretching from a step stool for the last jar on the top shelf.

He is up on the toes of one boot on the stool, the other foot flat. His left hand is closed round the stool's rail and
his right hand round the jar. Round spectacles, a waistcoat with a cinch and buckle, sleeve garters, a feather duster
standing out of the breast pocket. Base: plank floor, the stocked shelf behind him, the step stool, a nailed crate and
a coiled rope.

Engraved HP 4 (Commoner), the townsfolk stand-in: SRD 5.1 has no shopkeeper.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Shopkeeper", "diam": 25.0, "size": "S", "height": 16.0, "color": (168, 128, 96)}
TAGS = {"category": "npc", "race": "gnome", "creature_type": "humanoid", "role": "shopkeeper", "armor": "none",
        "weapons": ["none"], "gear": ["jar", "step stool", "feather duster", "rope", "crate"],
        "features": ["round spectacles", "cinch and buckle", "sleeve garters", "pointed ears", "feather duster",
                     "wild eyebrows", "stocked shelf"],
        "pose": "on the toes of one boot on a step stool, stretching up to the top shelf for a jar"}


def build():
    return rustmodel.build("shopkeeper")  # dnd-models/src/models/shopkeeper.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shopkeeper.py",
#  "items": [
#   {"id": "detail:shopkeeper", "name": "Shopkeeper", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 16.0, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["cinch and buckle", "feather duster", "pointed ears", "round spectacles", "sleeve garters", "stocked shelf", "wild eyebrows"],
#     "gear": ["crate", "feather duster", "jar", "rope", "step stool"],
#     "pose": ["on the toes of one boot on a step stool, stretching up to the top shelf for a jar"],
#     "race": ["gnome"],
#     "role": ["shopkeeper"]}}
#  ]}
# ///

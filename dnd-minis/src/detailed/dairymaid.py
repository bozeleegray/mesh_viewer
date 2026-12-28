"""Dairymaid (#1721), Medium human on a 25 mm base, a new NPC: two full pails on a yoke, both hands on the ropes, and the
left one swings forward and slops over.

The cat that has been following her for this is already at the puddle, eyes shut and tail up; she looks down at it with one
eyebrow raised. White cap with a frill, blouse with the sleeves tied above the elbow, laced bodice, apron, long skirt, wooden
clogs. Base: trodden grass with daisies, the puddle of milk, a three-legged milking stool. She belongs to the Farmhouse of
the rustic town.

Engraved HP 4 (Commoner), the townsfolk stand-in: SRD 5.1 has no dairymaid.

Conventions: millimeters, Z up, she faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Dairymaid", "diam": 25.0, "size": "M", "height": 31.2, "color": (196, 178, 160)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "dairymaid", "armor": "none",
        "weapons": ["none"],
        "gear": ["shoulder yoke", "milk pails", "milking stool"],
        "features": ["white cap", "laced bodice", "apron", "wooden clogs",
                     "cat", "spilled milk", "daisies"],
        "pose": "walking under a yoke with two pails"}


def build():
    return rustmodel.build("dairymaid")  # dnd-models/src/models/dairymaid.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dairymaid.py",
#  "items": [
#   {"id": "detail:dairymaid", "name": "Dairymaid", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.2, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["apron", "cat", "daisies", "laced bodice", "spilled milk", "white cap", "wooden clogs"],
#     "gear": ["milk pails", "milking stool", "shoulder yoke"],
#     "pose": ["walking under a yoke with two pails"],
#     "race": ["human"],
#     "role": ["dairymaid"]}}
#  ]}
# ///

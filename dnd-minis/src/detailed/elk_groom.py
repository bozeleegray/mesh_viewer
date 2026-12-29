"""Elk Groom (#1761), elf, Medium NPC, 25 mm base: he leans over the elk calf's back to brush its neck and holds an
apple ready as a bribe; the calf has planted all four hooves and eats its lead instead.

- Pose: bent over the calf from behind it, the brush on its neck, the apple in the other hand out of its sight.
- Clothes: vest with a leaf buckle, shirt with rolled sleeves, rolled leggings, soft boots.
- Base: the calf in its halter, a bundle of hay, straw and leaves on turf.

NPC of the Elk Stables (`village:forest_elk_stables`). The SRD has no elk groom; the base carries the Commoner
stand-in named in the issue (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Elk Groom", "diam": 25.0, "size": "M", "height": 20.6, "color": (134, 98, 62)}
TAGS = {"category": "npc", "race": "elf", "creature_type": "humanoid", "role": "groom", "armor": "none",
        "weapons": [],
        "gear": ["brush", "apple", "halter", "hay bundle"],
        "features": ["elk calf", "leaf buckle"],
        "pose": "brushing an elk calf over its back, an apple in the other hand"}
INFO = {}


def build():
    return rustmodel.build("elk_groom", INFO)  # dnd-models/src/models/elk_groom.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/elk_groom.py",
#  "items": [
#   {"id": "detail:elk_groom", "name": "Elk Groom", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 20.6, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest"],
#     "features": ["elk calf", "leaf buckle"],
#     "gear": ["apple", "brush", "halter", "hay bundle"],
#     "pose": ["brushing an elk calf over its back, an apple in the other hand"],
#     "race": ["elf"],
#     "role": ["groom"]}}
#  ]}
# ///

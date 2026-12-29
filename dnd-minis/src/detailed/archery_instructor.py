"""Archery Instructor (#1762), elf, Medium NPC, 25 mm base: she points with an arrow at what is wrong: her own shot
has split the arrow in the middle of the target, and the pupil's has nailed her glove to the ground.

- Pose: at ease, the longbow lowered in the left hand, the arrow in the right as a pointer.
- Clothes: eye patch and scar, gray plait, short cape, jerkin, bracers, quiver.
- Base: straw target on its stand with the split arrow, the glove with an arrow through it, turf and fallen leaves.

NPC of the Archery Lodge (`village:forest_archery_lodge`). The SRD has no archery instructor; the base carries the
Scout stand-in named in the issue (HP 16).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Archery Instructor", "diam": 25.0, "size": "M", "height": 21.9, "color": (120, 92, 60)}
TAGS = {"category": "npc", "race": "elf", "creature_type": "humanoid", "role": "archery instructor", "armor": "leather",
        "weapons": ["longbow", "arrow"],
        "gear": ["quiver", "archery target", "glove"],
        "features": ["eye patch", "scar", "gray plait", "split arrow"],
        "pose": "pointing with an arrow, the longbow lowered"}
INFO = {}


def build():
    return rustmodel.build("archery_instructor", INFO)  # dnd-models/src/models/archery_instructor.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/archery_instructor.py",
#  "items": [
#   {"id": "detail:archery_instructor", "name": "Archery Instructor", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 21.9, "hp": 16, "armor_class": 13, "challenge": 0.5, "stat_block": "Scout (SRD 5.1)", "engraved": "HP 16 (Scout)",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["forest"],
#     "features": ["eye patch", "gray plait", "scar", "split arrow"],
#     "gear": ["archery target", "glove", "quiver"],
#     "pose": ["pointing with an arrow, the longbow lowered"],
#     "race": ["elf"],
#     "role": ["archery instructor"],
#     "weapons": ["arrow", "longbow"]}}
#  ]}
# ///

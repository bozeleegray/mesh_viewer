"""Treetop Sentinel (#1769), wood elf, Medium NPC, 25 mm base: he hangs out from the trunk by one arm and sounds the
bird call for "strangers" through his cupped hand; the wren on the nest behind him answers, because it was meant for
her.

- Pose: on a bough, leaning away from the trunk; the right arm is round it, the left hand is cupped at his mouth, and
  his eyes are on the path.
- Clothes: hood with slits for the ears, mantle with a hem of leaves, jerkin, soft boots; shortbow across the back, a
  coil of rope and a whistle at the belt.
- Base: trunk in furrowed bark with ivy and bracket fungi, the nest with three eggs on top, fallen leaves on turf.

NPC of the Ranger Lookout (`village:forest_ranger_lookout`). The SRD has no treetop sentinel; the base carries the
Scout stand-in named in the issue (HP 16).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Treetop Sentinel", "diam": 25.0, "size": "M", "height": 25.2, "color": (86, 122, 70)}
TAGS = {"category": "npc", "race": "elf", "creature_type": "humanoid", "role": "sentinel", "armor": "leather",
        "weapons": ["shortbow"],
        "gear": ["rope coil", "whistle"],
        "features": ["wren on a nest", "tree trunk", "ivy", "leaf-hemmed mantle", "hood", "wood elf"],
        "pose": "leaning out from a tree trunk, one hand cupped at the mouth"}
INFO = {}


def build():
    return rustmodel.build("treetop_sentinel", INFO)  # dnd-models/src/models/treetop_sentinel.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/treetop_sentinel.py",
#  "items": [
#   {"id": "detail:treetop_sentinel", "name": "Treetop Sentinel", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 25.2, "hp": 16, "armor_class": 13, "challenge": 0.5, "stat_block": "Scout (SRD 5.1)", "engraved": "HP 16 (Scout)",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["forest"],
#     "features": ["hood", "ivy", "leaf-hemmed mantle", "tree trunk", "wood elf", "wren on a nest"],
#     "gear": ["rope coil", "whistle"],
#     "pose": ["leaning out from a tree trunk, one hand cupped at the mouth"],
#     "race": ["elf"],
#     "role": ["sentinel"],
#     "weapons": ["shortbow"]}}
#  ]}
# ///

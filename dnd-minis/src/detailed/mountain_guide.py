"""Mountain Guide (#1780), human, Medium NPC, 25 mm base: one foot on the rock, the ice axe planted, a hand on the next hold, she
calls back that this is the only way up. A young ibex stands on the ledge behind her back; it came without a rope.

- Pose: left foot on the rock step, left palm on a block that has come loose and tips, right hand on the ice axe; the head is
  turned over the right shoulder, the mouth open.
- Clothes: short coat with fur cuffs, boots with iron points, knitted cap with goggles pushed up on it, a braid down the back.
- Gear: long ice axe, a coil of rope over the shoulder, pitons at the belt.
- Base: scree and a steep rock of three heights, a driven piton with the rope from her belt, falling crumbs, a marker cairn.

Townsfolk NPC of the Cliff Stair and Landing (`village:mtn_cliff_stair`); the SRD has no mountain guide, so the base carries the
Scout stand-in (HP 16).

Conventions: millimeters, Z up, the base faces -Y; the figure has its own axes, turned on the base (`scene`, `trunk`).
"""
from detailkit import rustmodel

META = {"name": "Mountain Guide", "diam": 25.0, "size": "M", "height": 25.2, "color": (96, 118, 138)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "mountain guide", "armor": "none",
        "weapons": [], "gear": ["ice axe", "coiled rope", "pitons", "spiked boots", "goggles", "knitted cap", "short coat"],
        "features": ["young ibex", "loose hold", "marker cairn", "rock ledge", "braid", "open mouth"],
        "pose": "one foot on the rock, a hand on the next hold, looking back"}
INFO = {}


def build():
    return rustmodel.build("mountain_guide", INFO)  # dnd-models/src/models/mountain_guide.rs


def measure_height(m):
    """Top of the headgear above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mountain_guide.py",
#  "items": [
#   {"id": "detail:mountain_guide", "name": "Mountain Guide", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 25.2, "hp": 16, "armor_class": 13, "challenge": 0.5, "stat_block": "Scout (SRD 5.1)", "engraved": "HP 16 (Scout)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["mountain"],
#     "features": ["braid", "loose hold", "marker cairn", "open mouth", "rock ledge", "young ibex"],
#     "gear": ["coiled rope", "goggles", "ice axe", "knitted cap", "pitons", "short coat", "spiked boots"],
#     "pose": ["one foot on the rock, a hand on the next hold, looking back"],
#     "race": ["human"],
#     "role": ["mountain guide"]}}
#  ]}
# ///

"""Blowgun Hunter (#1830), wood elf, Medium NPC, 25 mm base: cheeks full, the blowgun at her lips, she does not move a muscle. So a
tree frog has settled on the muzzle, and the snake that is after the frog takes the way over her foot.

- Pose: weight on the right leg behind, leaning back a little, both hands close to the mouth; the blowgun points across the base.
- Clothes: cape woven of leaves, short skirt of leaves, a laced top, sandals; circlet of vine with two feathers, plait, claw
  necklace. Body paint in relief: bands and points on arms and legs, stripes on the cheeks.
- Gear: blowgun with bindings and a feather; quiver of bark with tufted darts at the left hip, stoppered poison gourd at the right.
- Base: stump of a forest giant with buttress roots, moss, a creeper and a snail; two plants with broad leaves; the snake with
  its head raised.

She belongs to the Jungle Watch Platform (`village:jungle_watch_platform`). Engraved HP 16 (Scout), the stand-in named in the
issue: SRD 5.1 has no blowgun hunter.

Conventions: millimeters, Z up, the base faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Blowgun Hunter", "diam": 25.0, "size": "M", "height": 22.3, "color": (92, 124, 70)}
TAGS = {"category": "npc", "race": "wood elf", "creature_type": "humanoid", "role": "hunter", "armor": "none",
        "weapons": ["blowgun"], "gear": ["dart quiver", "poison gourd", "claw necklace"],
        "features": ["leaf cape", "body paint", "pointed ears", "plait", "snake", "tree frog", "buttress roots"],
        "pose": "standing still, the blowgun at her lips"}
INFO = {}


def build():
    return rustmodel.build("blowgun_hunter", INFO)  # dnd-models/src/models/blowgun_hunter.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/blowgun_hunter.py",
#  "items": [
#   {"id": "detail:blowgun_hunter", "name": "Blowgun Hunter", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 22.3, "hp": 16, "armor_class": 13, "challenge": 0.5, "stat_block": "Scout (SRD 5.1)", "engraved": "HP 16 (Scout)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["jungle", "urban"],
#     "features": ["body paint", "buttress roots", "leaf cape", "plait", "pointed ears", "snake", "tree frog"],
#     "gear": ["claw necklace", "dart quiver", "poison gourd"],
#     "pose": ["standing still, the blowgun at her lips"],
#     "race": ["wood elf"],
#     "role": ["hunter"],
#     "weapons": ["blowgun"]}}
#  ]}
# ///

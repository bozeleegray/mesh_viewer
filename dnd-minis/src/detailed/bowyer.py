"""Bowyer (#1697), half-elf, Medium NPC, 25 mm base: one eye shut, he sights along a new bow that lies in the notch of the
tillering post. It would be dead straight if a wren had not sat down on the end of it.

- Pose: the end of the bow against his cheek, the left hand under it, the drawknife hanging from the right.
- Clothes: tunic, narrow apron with a coiled bowstring at the belt, leather guard laced on the left forearm, boots; hair tied
  back, pointed ears, a pencil behind the left one, a bundle of arrows at the right hip.
- Base: earth; tillering post with a plumb stone, shaving horse with a clamped stave, curled shavings, a basket of
  feathers.

Townsfolk NPC of the Bowyer and Fletcher (`village:forest_bowyer`); the SRD has no bowyer, so the base carries the Commoner stand-in
(HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Bowyer", "diam": 25.0, "size": "M", "height": 19.0, "color": (142, 112, 74)}
TAGS = {"category": "npc", "race": "half-elf", "creature_type": "humanoid", "role": "bowyer", "armor": "none",
        "weapons": [],
        "gear": ["unstrung bow", "drawknife", "bundle of arrows", "bowstring", "apron", "leather sleeve guard",
                 "tillering post", "shaving horse", "feather basket"],
        "features": ["one eye shut", "tied-back hair", "pencil behind the ear", "wren on the end of the bow",
                 "curled shavings"],
        "pose": "sighting along a new bow, the drawknife lowered"}
INFO = {}


def build():
    return rustmodel.build("bowyer", INFO)  # dnd-models/src/models/bowyer.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bowyer.py",
#  "items": [
#   {"id": "detail:bowyer", "name": "Bowyer", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest"],
#     "features": ["curled shavings", "one eye shut", "pencil behind the ear", "tied-back hair", "wren on the end of the bow"],
#     "gear": ["apron", "bowstring", "bundle of arrows", "drawknife", "feather basket", "leather sleeve guard", "shaving horse", "tillering post", "unstrung bow"],
#     "pose": ["sighting along a new bow, the drawknife lowered"],
#     "race": ["half-elf"],
#     "role": ["bowyer"]}}
#  ]}
# ///

"""Dressmaker (#1731), tiefling, Medium NPC, 25 mm base: on his knees at the hem of a gown on its stand, pins between his
lips, one hand pinning while his tail holds the tape against the skirt. A mouse in the button box has found a button.

- Pose: kneeling in profile, bent over the work; the right hand sets a pin at the open edge of the overskirt, the left pulls out
  a fold; the tail comes round the front along the floor and lifts the end of the tape.
- Clothes: fitted waistcoat with a cinch strap, rolled sleeves, cravat, a pincushion on the left wrist, breeches; pointed beard,
  hair tied at the nape; a spool on one horn, a hank of thread over the other.
- Gown: pleated underskirt, overskirt with swags and bows on the finished side and pins on the other, laced bodice.
- Base: floorboards, three rolls of cloth, shears, the button box with the mouse.

Townsfolk NPC of the Row-House Terrace (`village:capital_row_houses`); the SRD has no dressmaker, so the base carries the
Commoner stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Dressmaker", "diam": 25.0, "size": "M", "height": 18.2, "color": (150, 84, 96)}
TAGS = {"category": "npc", "race": "tiefling", "creature_type": "humanoid", "role": "dressmaker", "armor": "none",
        "weapons": [], "gear": ["pins", "tape measure", "shears", "pincushion", "dress form", "rolls of cloth", "button box"],
        "features": ["horns hung with thread", "tail holding the tape", "pins between the lips", "half-pinned gown", "mouse with a button"],
        "pose": "kneeling at the hem of a gown on its stand, pinning it while his tail holds the tape"}
INFO = {}


def build():
    return rustmodel.build("dressmaker", INFO)  # dnd-models/src/models/dressmaker.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dressmaker.py",
#  "items": [
#   {"id": "detail:dressmaker", "name": "Dressmaker", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 18.2, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["half-pinned gown", "horns hung with thread", "mouse with a button", "pins between the lips", "tail holding the tape"],
#     "gear": ["button box", "dress form", "pincushion", "pins", "rolls of cloth", "shears", "tape measure"],
#     "pose": ["kneeling at the hem of a gown on its stand, pinning it while his tail holds the tape"],
#     "race": ["tiefling"],
#     "role": ["dressmaker"]}}
#  ]}
# ///

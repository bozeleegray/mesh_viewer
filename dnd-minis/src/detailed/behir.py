"""Behir, Huge in the SRD, on the 50 mm Large base like the other Huge figures: a twelve-legged serpentine
lightning-breather wound up a natural stone column, its head thrust out over the floor it has just scorched.

Built here:
- Body: one swept tube from the neck down round the column and out along the floor to the tail tip. Its relief is
  laid out in body coordinates (arc length, angle round the body): staggered keeled scales over the back and
  flanks, broad shingled scutes on the belly, and a crest of backswept spines.
- Six pairs of legs: the first pair claws at the air, four pairs grip the column above and below the body, the last
  pair stands on the floor.
- Head: long and crocodilian, with interlocking teeth, brow ridges, cheek spikes and two long swept horns.
- Cave floor: the column with flowstone ribs, stalagmites, veins of fulgurite fused into the rock by its breath, and
  the helmet, sword and shield of whoever stood there.

Statistics: name, size and hit points (HP 168) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Behir", "diam": 50.0, "size": "L", "height": 34.0, "color": (74, 104, 150)}
TAGS = {"category": "monster", "race": "behir", "creature_type": "monstrosity", "role": "lightning-breathing ambusher",
        "weapons": ["bite", "claws", "lightning breath"], "gear": ["helmet", "sword", "shield"], "armor": "scale",
        "features": ["twelve legs", "serpent body", "crocodilian head", "swept horns", "back spines", "stone column",
                     "fulgurite"],
        "pose": "wound up a stone column, head thrust out with jaws open"}
INFO = {}


def build():
    return rustmodel.build("behir", INFO)  # dnd-models/src/models/behir.rs


def measure_height(m):
    """Crown of the skull above the base top (horns excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/behir.py",
#  "items": [
#   {"id": "detail:behir", "name": "Behir", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/behir.jpg", "hp": 168, "armor_class": 17, "challenge": 11.0, "stat_block": "Behir (SRD 5.1)", "engraved": "HP 168",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["monstrosity"],
#     "damage": ["acid", "bludgeoning", "lightning", "piercing", "slashing"],
#     "environment": ["caves", "underdark"],
#     "features": ["back spines", "crocodilian head", "fulgurite", "serpent body", "stone column", "swept horns", "twelve legs"],
#     "gear": ["helmet", "shield", "sword"],
#     "immunity": ["lightning"],
#     "pose": ["wound up a stone column, head thrust out with jaws open"],
#     "race": ["behir"],
#     "role": ["lightning-breathing ambusher"],
#     "weapons": ["bite", "claws", "lightning breath"]}}
#  ]}
# ///

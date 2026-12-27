"""Hippopotamus (#1088), Large, 50 mm base: a river bull that has just gone through a fishing canoe and is telling
the rest of the crew, jaws thrown wide, whose stretch of water this is.

- Body: a barrel slung so low that the belly nearly skims the water, on four short pillar legs, each with four nailed
  toes. Thick smooth hide with rolls at the neck and throat, sagging creases on the flanks, bends of the legs and
  rump, and battle scars from other bulls. The tail is a short flat paddle.
- Head: thrown back, the upper jaw lifted and the lower dropped. Broad whiskered muzzle with slit nostrils on top, eyes
  on raised knobs, small round ears. Inside: ridged palate, tongue, cheek teeth, two forward-pointing lower incisors
  and the long curved lower canines. Folds of cheek stretch between the jaws at the corner of the mouth.
- Ground: river shallows with rings round every leg, a dugout canoe broken across the left forefoot, a paddle,
  lily pads with a flower, and a mud bank with bulrushes. A terrapin is still basking on its back.

Statistics: name, size and hit points (HP 82) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design from the living animal's anatomy: no published artwork or miniature was used as a reference.

FDM: surfaces grow by 0.1 mm, rushes, ears and tooth tips are thicker, the canoe rim is rounded, and the hide grain is left off.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Hippopotamus", "diam": 50.0, "size": "L", "height": 24.0, "color": (138, 116, 122)}
TAGS = {"category": "monster", "race": "hippopotamus", "creature_type": "beast", "role": "territorial bull",
        "weapons": ["bite", "tusks", "trample"], "gear": [], "armor": "none",
        "features": ["gaping jaws", "tusks", "barrel body", "thick hide", "scars", "terrapin on its back",
                     "broken canoe", "bulrushes", "lily pads", "water"],
        "pose": "charging through the shallows with its jaws wide open, one forefoot through a canoe"}
INFO = {}


def build():
    return rustmodel.build("hippopotamus", INFO)  # dnd-models/src/models/hippopotamus.rs


def measure_height(m):
    """Top of the skull between the ears, above the base top (the lifted muzzle is higher)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hippopotamus.py",
#  "items": [
#   {"id": "detail:hippopotamus", "name": "Hippopotamus", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 24.0, "hp": 82, "armor_class": 14, "challenge": 4.0, "stat_block": "Hippopotamus (SRD 5.2)", "engraved": "HP 82",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["grassland", "swamp", "water"],
#     "features": ["barrel body", "broken canoe", "bulrushes", "gaping jaws", "lily pads", "scars", "terrapin on its back", "thick hide", "tusks", "water"],
#     "pose": ["charging through the shallows with its jaws wide open, one forefoot through a canoe"],
#     "race": ["hippopotamus"],
#     "role": ["territorial bull"],
#     "weapons": ["bite", "trample", "tusks"]}}
#  ]}
# ///

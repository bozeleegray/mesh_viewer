"""Tyrannosaurus Rex (#1091), Huge in the SRD, on the 50 mm Large base like the other Huge figures: an old hunter
striding over the bones of an earlier meal, one foot coming down on the frill of a horned skull, head swung to its left
with the jaws open.

- Body: deep, narrow chest and heavy hips balanced over two long, muscled legs; the tail sweeps round to its left and
  stays inside the base. Short arms with two claws each.
- Head: broad behind and narrow in front, so that both eyes look forward under horned brows; a rough ridge along the
  snout, nostrils, uneven teeth in both jaws, a tongue, and skin stretched across the corners of the mouth. Three old
  scars cross the left side of the snout.
- Skin: a mosaic of small scales with scattered larger ones, folds at the neck and hips, cross bands on the belly, and
  a mane of coarse bristles from the nape to the root of the tail.
- Ground: the horned skull (one horn snapped, holes through the frill), ribs standing out of the earth, ferns, stones.

Statistics: name, size and hit points (HP 136) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork, film or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Tyrannosaurus Rex", "diam": 50.0, "size": "L", "height": 30.0, "color": (142, 112, 84)}
TAGS = {"category": "monster", "race": "tyrannosaurus rex", "creature_type": "beast", "role": "apex predator",
        "weapons": ["bite", "tail"], "gear": [], "armor": "none",
        "features": ["huge jaws", "tiny two-clawed arms", "horned brows", "scarred snout", "bristle mane", "scaly hide",
                     "tail", "horned skull", "rib bones", "ferns"],
        "pose": "striding, one foot on a horned skull, head turned to its left with open jaws"}
INFO = {}


def build():
    return rustmodel.build("tyrannosaurus_rex", INFO)  # dnd-models/src/models/tyrannosaurus_rex.rs


def measure_height(m):
    """Top of the skull above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tyrannosaurus_rex.py",
#  "items": [
#   {"id": "detail:tyrannosaurus_rex", "name": "Tyrannosaurus Rex", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "hp": 136, "armor_class": 13, "challenge": 8.0, "stat_block": "Tyrannosaurus Rex (SRD 5.1)", "engraved": "HP 136",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["grassland", "jungle"],
#     "features": ["bristle mane", "ferns", "horned brows", "horned skull", "huge jaws", "rib bones", "scaly hide", "scarred snout", "tail", "tiny two-clawed arms"],
#     "pose": ["striding, one foot on a horned skull, head turned to its left with open jaws"],
#     "race": ["tyrannosaurus rex"],
#     "role": ["apex predator"],
#     "weapons": ["bite", "tail"]}}
#  ]}
# ///

"""Young Red Dragon, Large, 50 mm base: a red dragon rearing on a boulder, a crown of swept-back horns and rows of small brow and cheek horns framing its roaring jaws, a crest of spikes along its skull.

Body, wings, legs, tail, scale texture, dorsal spines, tail spade and boulder all come from the Young
Green Dragon (`kits::true_dragon`): the dragon rears up with its forefeet on the boulder, neck raised in
an S-curve, jaws open and wings half spread. The head is the shared dragon skull with the red
dragon's own horns, frills and crests (`kits::dragon_heads` in `dnd-models`), swapped in for the build.

Engraved HP 178 (SRD 5.1 Young Red Dragon).

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Young Red Dragon", "diam": 50.0, "size": "L", "height": 36.0, "color": (150, 52, 40)}
TAGS = {"category": "monster", "race": "young red dragon", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["horn crown", "cheek horns", "head spikes", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "rearing"}
INFO = {}


def build():
    return rustmodel.build("young_red_dragon", INFO)  # dnd-models/src/models/young_red_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/young_red_dragon.py",
#  "items": [
#   {"id": "detail:young_red_dragon", "name": "Young Red Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/young_red_dragon.jpg", "hp": 178, "armor_class": 18, "challenge": 10.0, "stat_block": "Young Red Dragon (SRD 5.1)", "engraved": "HP 178",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["fire", "piercing", "slashing"],
#     "environment": ["hills", "mountain"],
#     "features": ["cheek horns", "claws", "head spikes", "horn crown", "open mouth", "scales", "spines", "tail", "wings"],
#     "gear": ["boulder"],
#     "immunity": ["fire"],
#     "origin": ["britannic"],
#     "pose": ["rearing"],
#     "race": ["young red dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

"""Young Copper Dragon, Large, 50 mm base: a copper dragon rearing on a boulder, long segmented horns sweeping straight back off a heavy brow ridge over roaring jaws.

Body, wings, legs, tail, scale texture, dorsal spines, tail spade and boulder all come from the Young
Green Dragon (`kits::true_dragon`): the dragon rears up with its forefeet on the boulder, neck raised in
an S-curve, jaws open and wings half spread. The head is the shared dragon skull with the copper
dragon's own horns, frills and crests (`kits::dragon_heads` in `dnd-models`), swapped in for the build.

Engraved HP 119 (SRD 5.1 Young Copper Dragon).

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Young Copper Dragon", "diam": 50.0, "size": "L", "height": 36.0, "color": (176, 96, 60)}
TAGS = {"category": "monster", "race": "young copper dragon", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["segmented horns", "heavy brow", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "rearing"}
INFO = {}


def build():
    return rustmodel.build("young_copper_dragon", INFO)  # dnd-models/src/models/young_copper_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/young_copper_dragon.py",
#  "items": [
#   {"id": "detail:young_copper_dragon", "name": "Young Copper Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/young_copper_dragon.jpg", "hp": 119, "armor_class": 17, "challenge": 7.0, "stat_block": "Young Copper Dragon (SRD 5.1)", "engraved": "HP 119",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["acid", "piercing", "slashing"],
#     "environment": ["hills"],
#     "features": ["claws", "heavy brow", "open mouth", "scales", "segmented horns", "spines", "tail", "wings"],
#     "gear": ["boulder"],
#     "immunity": ["acid"],
#     "pose": ["rearing"],
#     "race": ["young copper dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

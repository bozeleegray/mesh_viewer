"""Young White Dragon, Large, 50 mm base: a white dragon rearing on a boulder, a smooth crest frill webbed between spines sweeping back from its brow, small swept horns and a blunt, beaked snout over roaring jaws.

Body, wings, legs, tail, scale texture, dorsal spines, tail spade and boulder all come from the Young
Green Dragon (`kits::true_dragon`): the dragon rears up with its forefeet on the boulder, neck raised in
an S-curve, jaws open and wings half spread. The head is the shared dragon skull with the white
dragon's own horns, frills and crests (`kits::dragon_heads` in `dnd-models`), swapped in for the build.

Engraved HP 133 (SRD 5.1 Young White Dragon).

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Young White Dragon", "diam": 50.0, "size": "L", "height": 36.0, "color": (220, 226, 232)}
TAGS = {"category": "monster", "race": "young white dragon", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["crest frill", "beaked snout", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "rearing"}
INFO = {}


def build():
    return rustmodel.build("young_white_dragon", INFO)  # dnd-models/src/models/young_white_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/young_white_dragon.py",
#  "items": [
#   {"id": "detail:young_white_dragon", "name": "Young White Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/young_white_dragon.jpg", "hp": 133, "armor_class": 17, "challenge": 6.0, "stat_block": "Young White Dragon (SRD 5.1)", "engraved": "HP 133",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["cold", "piercing", "slashing"],
#     "environment": ["arctic"],
#     "features": ["beaked snout", "claws", "crest frill", "open mouth", "scales", "spines", "tail", "wings"],
#     "gear": ["boulder"],
#     "immunity": ["cold"],
#     "pose": ["rearing"],
#     "race": ["young white dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

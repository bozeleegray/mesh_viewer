"""Hawk (#1090), Tiny beast on a 25 mm base: the falconer. It has trained a mouse.

- Hawk: upright on a stump, chin up, lids half shut, sure of its mouse. A hat drawn out to a point over the bill, one of its own feathers
  in it; a strap across the barred breast and a game bag with cheese on the right hip. The right wing is folded; the left one is held
  out like an arm and ends in a falconer's gauntlet with a flared cuff and a tassel.
- Mouse on the glove: under a falcon's hood with a plume, a crumb in its paws, jesses over the fist, a bell on one of them.
- Second mouse: hooded as well, waits its turn on a block perch.
- Lure: a wedge of cheese with two feathers tied on, so that it flies, and its line.
- Base: the stump with bark, roots and year rings, earth, grass.

The mice are shown well over life size so that they print.

Statistics: name, size and hit points (HP 1) from the SRD 5.1 and 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an original
design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Hawk", "diam": 25.0, "size": "S", "height": 21.2, "color": (150, 104, 62)}
TAGS = {"category": "monster", "race": "hawk", "creature_type": "beast", "role": "falconer", "armor": "none",
        "weapons": ["talons"], "gear": ["falconer's gauntlet", "feathered hat", "game bag", "lure", "block perch"],
        "features": ["feathered wings", "hooked beak", "talons", "hooded mice", "cheese"],
        "pose": "standing on a stump with a hooded mouse on its gloved wing, a falconer with its falcon"}
INFO = {}


def build():
    return rustmodel.build("hawk", INFO)  # dnd-models/src/models/hawk.rs


def measure_height(m):
    """Crown of the hat above the base top (its feather excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hawk.py",
#  "items": [
#   {"id": "detail:hawk", "name": "Hawk", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 21.2, "hp": 1, "armor_class": 13, "challenge": 0.0, "stat_block": "Hawk (SRD 5.1)", "engraved": "HP 1",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["slashing"],
#     "environment": ["arctic", "coast", "desert", "forest", "grassland", "hills", "mountain", "urban"],
#     "features": ["cheese", "feathered wings", "hooded mice", "hooked beak", "talons"],
#     "gear": ["block perch", "falconer's gauntlet", "feathered hat", "game bag", "lure"],
#     "pose": ["standing on a stump with a hooded mouse on its gloved wing, a falconer with its falcon"],
#     "race": ["hawk"],
#     "role": ["falconer"],
#     "weapons": ["talons"]}}
#  ]}
# ///

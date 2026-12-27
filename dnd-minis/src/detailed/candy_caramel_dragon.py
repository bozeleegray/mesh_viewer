"""Caramel Dragon, Large, 50 mm base: the oldest hunger in the candy realm, a dragon of slow, golden caramel that never
quite sets. It rears over a cluster of chocolate-dipped nuts with its wings half spread and its hide running off it in
ropes. Candy corn stands in a crest from its skull to its tail, and its horns are twisted barley sugar.

Trunk, legs, wings and skull use the frame of the Young Green Dragon (`young_dragon.py`). Built here with the
confectionery kit (`candy.py`, #481): the smooth, sagging hide in place of scales, drips from jaw, wings and belly,
the candy corn crest, the twisted horns, the nut cluster.

Base: piped frosting under pooled caramel, with nuts and sprinkles. Original design. Stand-in stat block: Young Copper
Dragon.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Caramel Dragon", "diam": 50.0, "size": "L", "height": 36.0, "color": (196, 128, 58)}
TAGS = {"category": "monster", "race": "caramel dragon", "creature_type": "dragon", "role": "boss",
        "weapons": ["bite", "claws", "caramel breath"], "gear": ["nut cluster"], "armor": "none",
        "features": ["dripping hide", "candy corn crest", "barley-sugar horns", "wings", "open jaws"], "pose": "rearing over a nut cluster"}
INFO = {}


def build():
    return rustmodel.build("candy_caramel_dragon", INFO)  # dnd-models/src/models/candy_caramel_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_caramel_dragon.py",
#  "items": [
#   {"id": "detail:candy_caramel_dragon", "name": "Caramel Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/candy_caramel_dragon.jpg", "hp": 119, "armor_class": 17, "challenge": 7.0, "stat_block": "Young Copper Dragon (SRD 5.1)", "engraved": "HP 119 (Young Copper Dragon)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["acid", "piercing", "slashing"],
#     "environment": ["feywild", "mountain"],
#     "features": ["barley-sugar horns", "candy corn crest", "dripping hide", "open jaws", "wings"],
#     "gear": ["nut cluster"],
#     "immunity": ["acid"],
#     "pose": ["rearing over a nut cluster"],
#     "race": ["caramel dragon"],
#     "role": ["boss"],
#     "theme": ["candy"],
#     "weapons": ["bite", "caramel breath", "claws"]}}
#  ]}
# ///

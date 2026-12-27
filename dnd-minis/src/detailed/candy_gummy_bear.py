"""Gummy Bear, Large, 50 mm base: a brown bear's worth of cherry gelatin, set in no mold anyone remembers making. It
rears up to roar with its forepaws spread. Everything it has swallowed is still in there: a sword stands out of its
back, a shield is stuck fast in its belly and a skeletal hand is reaching out of its flank.

Built from the confectionery kit (`candy.py`, #481): rounded, glossy masses that sag into one another, with a soft
mold seam up the sides, stubby claws and drips under the arms.

Base: piped frosting, a slumped puddle of gelatin, sugar cubes and sprinkles. Original design. Stand-in stat block:
Brown Bear.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Gummy Bear", "diam": 50.0, "size": "L", "height": 33.0, "color": (178, 58, 62)}
TAGS = {"category": "monster", "race": "gummy bear", "creature_type": "ooze", "role": "brute", "weapons": ["bite", "claws"],
        "gear": ["swallowed sword", "swallowed shield", "skeletal hand"], "armor": "none",
        "features": ["gelatin body", "drips", "round ears", "open jaws"], "pose": "rearing up to roar"}


def build():
    return rustmodel.build("candy_gummy_bear")  # dnd-models/src/models/candy_gummy_bear.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_gummy_bear.py",
#  "items": [
#   {"id": "detail:candy_gummy_bear", "name": "Gummy Bear", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/candy_gummy_bear.jpg", "hp": 34, "armor_class": 11, "challenge": 1.0, "stat_block": "Brown Bear (SRD 5.1)", "engraved": "HP 34 (Brown Bear)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["ooze"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["feywild", "forest"],
#     "features": ["drips", "gelatin body", "open jaws", "round ears"],
#     "gear": ["skeletal hand", "swallowed shield", "swallowed sword"],
#     "pose": ["rearing up to roar"],
#     "race": ["gummy bear"],
#     "role": ["brute"],
#     "theme": ["candy"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///

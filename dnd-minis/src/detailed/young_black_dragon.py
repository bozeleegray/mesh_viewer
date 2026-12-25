"""Young Black Dragon, Large, 50 mm base: a black dragon rearing on a boulder, forward-curving ringed horns framing a gaunt, skull-like face with deep-sunk eye sockets and roaring jaws.

Body, wings, legs, tail, scale texture, dorsal spines, tail spade and boulder all come from the Young
Green Dragon (`young_dragon.build`): the dragon rears up with its forefeet on the boulder, neck raised in
an S-curve, jaws open and wings half spread. The head is the shared dragon skull with the black
dragon's own horns, frills and crests (`dragon_heads.make_head("black")`), swapped in for the build.

Engraved HP 127 (SRD 5.1 Young Black Dragon).

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
import detailed.young_dragon as yd
from detailed.dragon_heads import make_head

META = {"name": "Young Black Dragon", "diam": 50.0, "size": "L", "height": 36.0, "color": (40, 40, 44)}
TAGS = {"category": "monster", "race": "young black dragon", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["forward-curving horns", "skull-like face", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "rearing"}


def build(seed=7403):
    old = yd.head_ops
    yd.head_ops = make_head("black")
    try:
        return yd.build(seed)
    finally:
        yd.head_ops = old


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return yd.HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/young_black_dragon.py",
#  "items": [
#   {"id": "detail:young_black_dragon", "name": "Young Black Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/young_black_dragon.jpg", "hp": 127, "armor_class": 18, "challenge": 7.0, "stat_block": "Young Black Dragon (SRD 5.1)", "engraved": "HP 127",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["acid", "piercing", "slashing"],
#     "environment": ["swamp"],
#     "features": ["claws", "forward-curving horns", "open mouth", "scales", "skull-like face", "spines", "tail", "wings"],
#     "gear": ["boulder"],
#     "immunity": ["acid"],
#     "pose": ["rearing"],
#     "race": ["young black dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

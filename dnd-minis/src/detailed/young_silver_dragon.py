"""Young Silver Dragon, Large, 50 mm base: a silver dragon rearing on a boulder, a smooth sweeping head frill webbed back from its brow, short horns, a chin frill and a smooth crest.

Body, wings, legs, tail, scale texture, dorsal spines, tail spade and boulder all come from the Young
Green Dragon (`young_dragon.build`): the dragon rears up with its forefeet on the boulder, neck raised in
an S-curve, jaws open and wings half spread. The head is the shared dragon skull with the silver
dragon's own horns, frills and crests (`dragon_heads.make_head("silver")`), swapped in for the build.

Engraved HP 168 (SRD 5.1 Young Silver Dragon).

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
import detailed.young_dragon as yd
from detailed.dragon_heads import make_head

META = {"name": "Young Silver Dragon", "diam": 50.0, "size": "L", "height": 36.0, "color": (190, 196, 204)}
TAGS = {"category": "monster", "race": "young silver dragon", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["head frill", "chin frill", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "rearing"}


def build(seed=7409):
    old = yd.head_ops
    yd.head_ops = make_head("silver")
    try:
        return yd.build(seed)
    finally:
        yd.head_ops = old


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return yd.HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/young_silver_dragon.py",
#  "items": [
#   {"id": "detail:young_silver_dragon", "name": "Young Silver Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/young_silver_dragon.jpg", "hp": 168, "armor_class": 18, "challenge": 9.0, "stat_block": "Young Silver Dragon (SRD 5.1)", "engraved": "HP 168",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["cold", "piercing", "slashing"],
#     "environment": ["mountain", "urban"],
#     "features": ["chin frill", "claws", "head frill", "open mouth", "scales", "spines", "tail", "wings"],
#     "gear": ["boulder"],
#     "immunity": ["cold"],
#     "pose": ["rearing"],
#     "race": ["young silver dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

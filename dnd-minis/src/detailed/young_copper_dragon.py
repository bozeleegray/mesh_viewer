"""Young Copper Dragon, Large, 50 mm base: a copper dragon rearing on a boulder, long segmented horns sweeping straight back off a heavy brow ridge over roaring jaws.

Body, wings, legs, tail, scale texture, dorsal spines, tail spade and boulder all come from the Young
Green Dragon (`young_dragon.build`): the dragon rears up with its forefeet on the boulder, neck raised in
an S-curve, jaws open and wings half spread. The head is the shared dragon skull with the copper
dragon's own horns, frills and crests (`dragon_heads.make_head("copper")`), swapped in for the build.

Engraved HP 119 (SRD 5.1 Young Copper Dragon).

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
import detailed.young_dragon as yd
from detailed.dragon_heads import make_head

META = {"name": "Young Copper Dragon", "diam": 50.0, "size": "L", "height": 36.0, "color": (176, 96, 60)}
TAGS = {"category": "monster", "race": "young copper dragon", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["segmented horns", "heavy brow", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "rearing"}


def build(seed=7407):
    old = yd.head_ops
    yd.head_ops = make_head("copper")
    try:
        return yd.build(seed)
    finally:
        yd.head_ops = old


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return yd.HEAD_TOP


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

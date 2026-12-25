"""Young Blue Dragon, Large, 50 mm base: a blue dragon rearing on a boulder, a single great horn rising off its snout, short ringed brow horns and webbed, frilled ears framing its roaring jaws.

Body, wings, legs, tail, scale texture, dorsal spines, tail spade and boulder all come from the Young
Green Dragon (`young_dragon.build`): the dragon rears up with its forefeet on the boulder, neck raised in
an S-curve, jaws open and wings half spread. The head is the shared dragon skull with the blue
dragon's own horns, frills and crests (`dragon_heads.make_head("blue")`), swapped in for the build.

Engraved HP 152 (SRD 5.1 Young Blue Dragon).

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
import detailed.young_dragon as yd
from detailed.dragon_heads import make_head

META = {"name": "Young Blue Dragon", "diam": 50.0, "size": "L", "height": 36.0, "color": (60, 96, 160)}
TAGS = {"category": "monster", "race": "young blue dragon", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["snout horn", "frilled ears", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "rearing"}


def build(seed=7402):
    old = yd.head_ops
    yd.head_ops = make_head("blue")
    try:
        return yd.build(seed)
    finally:
        yd.head_ops = old


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return yd.HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/young_blue_dragon.py",
#  "items": [
#   {"id": "detail:young_blue_dragon", "name": "Young Blue Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/young_blue_dragon.jpg", "hp": 152, "armor_class": 18, "challenge": 9.0, "stat_block": "Young Blue Dragon (SRD 5.1)", "engraved": "HP 152",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["lightning", "piercing", "slashing"],
#     "environment": ["coast", "desert"],
#     "features": ["claws", "frilled ears", "open mouth", "scales", "snout horn", "spines", "tail", "wings"],
#     "gear": ["boulder"],
#     "immunity": ["lightning"],
#     "pose": ["rearing"],
#     "race": ["young blue dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

"""Young Brass Dragon, Large, 50 mm base: a brass dragon rearing on a boulder, a broad, blade-like head plate flaring back from its brow, swept horns beneath it and a ridge of fins along its chin, jaws open.

Body, wings, legs, tail, scale texture, dorsal spines, tail spade and boulder all come from the Young
Green Dragon (`young_dragon.build`): the dragon rears up with its forefeet on the boulder, neck raised in
an S-curve, jaws open and wings half spread. The head is the shared dragon skull with the brass
dragon's own horns, frills and crests (`dragon_heads.make_head("brass")`), swapped in for the build.

Engraved HP 110 (SRD 5.1 Young Brass Dragon).

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
import detailed.young_dragon as yd
from detailed.dragon_heads import make_head

META = {"name": "Young Brass Dragon", "diam": 50.0, "size": "L", "height": 36.0, "color": (196, 150, 70)}
TAGS = {"category": "monster", "race": "young brass dragon", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["head plate", "chin ridge", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "rearing"}


def build(seed=7405):
    old = yd.head_ops
    yd.head_ops = make_head("brass")
    try:
        return yd.build(seed)
    finally:
        yd.head_ops = old


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return yd.HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/young_brass_dragon.py",
#  "items": [
#   {"id": "detail:young_brass_dragon", "name": "Young Brass Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/young_brass_dragon.jpg", "hp": 110, "armor_class": 17, "challenge": 6.0, "stat_block": "Young Brass Dragon (SRD 5.1)", "engraved": "HP 110",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["fire", "piercing", "slashing"],
#     "environment": ["any"],
#     "features": ["chin ridge", "claws", "head plate", "open mouth", "scales", "spines", "tail", "wings"],
#     "gear": ["boulder"],
#     "immunity": ["fire"],
#     "pose": ["rearing"],
#     "race": ["young brass dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

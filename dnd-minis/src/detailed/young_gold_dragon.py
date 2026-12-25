"""Young Gold Dragon, Large, 50 mm base: a gold dragon rearing on a boulder, long whisker tendrils trailing from its snout and jaw, swept ringed horns and soft frills behind the jaw.

Body, wings, legs, tail, scale texture, dorsal spines, tail spade and boulder all come from the Young
Green Dragon (`young_dragon.build`): the dragon rears up with its forefeet on the boulder, neck raised in
an S-curve, jaws open and wings half spread. The head is the shared dragon skull with the gold
dragon's own horns, frills and crests (`dragon_heads.make_head("gold")`), swapped in for the build.

Engraved HP 178 (SRD 5.1 Young Gold Dragon).

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
import detailed.young_dragon as yd
from detailed.dragon_heads import make_head

META = {"name": "Young Gold Dragon", "diam": 50.0, "size": "L", "height": 36.0, "color": (212, 170, 70)}
TAGS = {"category": "monster", "race": "young gold dragon", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["whiskers", "swept horns", "frills", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "rearing"}


def build(seed=7408):
    old = yd.head_ops
    yd.head_ops = make_head("gold")
    try:
        return yd.build(seed)
    finally:
        yd.head_ops = old


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return yd.HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/young_gold_dragon.py",
#  "items": [
#   {"id": "detail:young_gold_dragon", "name": "Young Gold Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/young_gold_dragon.jpg", "hp": 178, "armor_class": 18, "challenge": 10.0, "stat_block": "Young Gold Dragon (SRD 5.1)", "engraved": "HP 178",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["fire", "piercing", "slashing"],
#     "environment": ["forest", "grassland"],
#     "features": ["claws", "frills", "open mouth", "scales", "spines", "swept horns", "tail", "whiskers", "wings"],
#     "gear": ["boulder"],
#     "immunity": ["fire"],
#     "pose": ["rearing"],
#     "race": ["young gold dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

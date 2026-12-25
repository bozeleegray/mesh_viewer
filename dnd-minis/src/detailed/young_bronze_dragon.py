"""Young Bronze Dragon, Large, 50 mm base: a bronze dragon rearing on a boulder, swept ringed horns with a ridged frill fanned between horn and jaw, and tendrils trailing from its jaw.

Body, wings, legs, tail, scale texture, dorsal spines, tail spade and boulder all come from the Young
Green Dragon (`young_dragon.build`): the dragon rears up with its forefeet on the boulder, neck raised in
an S-curve, jaws open and wings half spread. The head is the shared dragon skull with the bronze
dragon's own horns, frills and crests (`dragon_heads.make_head("bronze")`), swapped in for the build.

Engraved HP 142 (SRD 5.1 Young Bronze Dragon).

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
import detailed.young_dragon as yd
from detailed.dragon_heads import make_head

META = {"name": "Young Bronze Dragon", "diam": 50.0, "size": "L", "height": 36.0, "color": (150, 108, 52)}
TAGS = {"category": "monster", "race": "young bronze dragon", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["swept horns", "ridged frill", "jaw tendrils", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "rearing"}


def build(seed=7406):
    old = yd.head_ops
    yd.head_ops = make_head("bronze")
    try:
        return yd.build(seed)
    finally:
        yd.head_ops = old


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return yd.HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/young_bronze_dragon.py",
#  "items": [
#   {"id": "detail:young_bronze_dragon", "name": "Young Bronze Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/young_bronze_dragon.jpg", "hp": 142, "armor_class": 18, "challenge": 8.0, "stat_block": "Young Bronze Dragon (SRD 5.1)", "engraved": "HP 142",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["lightning", "piercing", "slashing"],
#     "environment": ["coast", "desert"],
#     "features": ["claws", "jaw tendrils", "open mouth", "ridged frill", "scales", "spines", "swept horns", "tail", "wings"],
#     "gear": ["boulder"],
#     "immunity": ["lightning"],
#     "pose": ["rearing"],
#     "race": ["young bronze dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///

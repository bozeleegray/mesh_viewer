"""Salamander, Large, 50 mm base: a fire-serpent of the elemental plane, its long scaled tail coiled
round the base and rearing up into a muscular humanoid torso, lunging with a barbed spear held in both
hands, flames streaming off its spine and the frill behind its head.

Tail: a tapering tube laid along a spiral on the ground (a full wrap round the figure, the tip curling
in front), rising behind into the hips; overlapping scales crossed by raised chevron bands
(`spirit_naga._scales`), a row of dorsal spines along the top with flames licking off every other one,
ventral belly plates across the rising part, and a girdle of overlapping scale plates with a front boss
where the hips meet the tail. Torso on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`) scaled
to Large, with fiery scales, pectorals, abdominal blocks, deltoids, spines raking back off the shoulders
and a ridge of spines down the back. Hands: knuckled, clawed (`ghoul._hand` curled round the haft). Head:
a reptilian wedge snout, a heavy brow, eyes with slit pupils (resin), a deep open jaw with three big fangs
a side above and below, and a crown frill of swept-back spines each wreathed in a large flame
(`flameskull.lick`).

Spear: a long thick haft, raised steeply clear of the snout, with a binding, barbs and a broad
flame-shaped blade with a mid-rib and curling edges.

Base (rocky): volcanic rock with winding lava rivulets, cinders and embers.

Engraved HP 90 (SRD 5.1 Salamander).

Conventions: millimetres, Z up, the salamander faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Salamander", "diam": 50.0, "size": "L", "height": 50.0, "color": (186, 92, 52)}
TAGS = {"category": "monster", "race": "salamander", "creature_type": "elemental", "role": "skirmisher",
        "weapons": ["spear", "tail"], "gear": ["spear"], "armor": "none",
        "features": ["serpent tail", "flames", "spines", "frill", "fangs", "claws"],
        "pose": "lunging with a spear, tail coiled"}
INFO = {}


def build():
    return rustmodel.build("salamander", INFO)  # dnd-models/src/models/salamander.rs


def measure_height(m):
    """Crown of the head above the base top (frill and flames excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/salamander.py",
#  "items": [
#   {"id": "detail:salamander", "name": "Salamander", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "hp": 90, "armor_class": 15, "challenge": 5.0, "stat_block": "Salamander (SRD 5.1)", "engraved": "HP 90",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["bludgeoning", "fire", "piercing"],
#     "environment": ["caves", "plane-of-fire", "underdark"],
#     "features": ["claws", "fangs", "flames", "frill", "serpent tail", "spines"],
#     "gear": ["spear"],
#     "immunity": ["fire"],
#     "origin": ["germanic"],
#     "pose": ["lunging with a spear, tail coiled"],
#     "race": ["salamander"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["skirmisher"],
#     "vulnerability": ["cold"],
#     "weapons": ["spear", "tail"]}}
#  ]}
# ///

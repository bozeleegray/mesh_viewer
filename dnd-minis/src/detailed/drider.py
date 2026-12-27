"""Drider, Large, 50 mm base: a cursed elf fused at the waist to the body of a giant spider, rearing up on
its eight legs over a web-strung cavern floor. The upper body is lean and armoured, a curved blade drawn
back in the right hand, a ball of shadow-fire raised in the left.
Long hair streams back from a narrow, sharp-featured face with pointed ears.

Spider body: a domed cephalothorax with an eye cluster at the front edge under the waist, a narrow
pedicel and a large ovoid abdomen carrying the giant spider's dorsal relief (`giant_spider._abdomen_relief`:
a raised heart mark, sigilla dimples and chevron ridges, deepened here) under a pile of combed hair
(`_abdomen_hair`), with spinnerets. Eight legs posed by forward kinematics (`giant_spider._limb_points`,
the tips solved onto the floor) built with the giant spider's leg kit (`_limb_ops`): seamless podomeres
pinched into hinge joints, carrying combed setae, with raked macrosetae rows (`_spines`). Upper body on
the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`, no legs) at 1.5x scale so the elf
torso dominates, its hips flaring smoothly down into the front of the cephalothorax; a studded leather
jerkin, bracers, a fist on the scimitar (`bandit_captain.scimitar_ops`), and the left hand raised with an
orb of shadow-fire balanced on its fingertips, flame tongues curling off it. Face: sharp elf features:
angled brows, high cheekbones, a narrow pointed chin and long ears swept back; hair with a centre
parting, swept down either side and streaming back in 13 locks.

Base (rocky): a cavern floor with an orb-and-sheet web slung between two rocks (radial and spiral
threads round a raised hub, matted silk filling its inner panels), guy lines between the other rocks
and a wrapped victim cocoon.

Engraved HP 123 (SRD 5.1 Drider).

Conventions: millimetres, Z up, the drider faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Drider", "diam": 50.0, "size": "L", "height": 50.0, "color": (70, 64, 80)}
TAGS = {"category": "monster", "race": "drider", "creature_type": "monstrosity", "role": "skirmisher",
        "weapons": ["scimitar", "bite"], "gear": ["scimitar"], "armor": "leather",
        "features": ["spider body", "eight legs", "pointed ears", "long hair", "webs"], "pose": "rearing, blade drawn back"}
INFO = {}


def build():
    return rustmodel.build("drider", INFO)  # dnd-models/src/models/drider.rs


def measure_height(m):
    """Crown of the head above the base top (blade and hair excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/drider.py",
#  "items": [
#   {"id": "detail:drider", "name": "Drider", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/drider.jpg", "hp": 123, "armor_class": 19, "challenge": 6.0, "stat_block": "Drider (SRD 5.1)", "engraved": "HP 123",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "poison", "slashing"],
#     "environment": ["feywild", "ruins", "underdark"],
#     "features": ["eight legs", "long hair", "pointed ears", "spider body", "webs"],
#     "gear": ["scimitar"],
#     "pose": ["rearing, blade drawn back"],
#     "race": ["drider"],
#     "role": ["skirmisher"],
#     "weapons": ["bite", "scimitar"]}}
#  ]}
# ///

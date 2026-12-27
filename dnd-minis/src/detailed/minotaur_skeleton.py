"""Minotaur Skeleton, Large, 50 mm base: the towering bones of a minotaur risen from a labyrinth floor,
a huge notched double-bit greataxe gripped two-handed in a ready stance with its head raised out to the right,
its great horned bull skull lowered to charge, tattered hide and a rusted chain hanging from its pelvis.

Skeleton on the undead kit, given a minotaur's frame (built in the 25 mm frame, like the Skeleton Warrior,
and scaled x1.75 onto the 50 mm base, like the Androsphinx): a massive barrel ribcage and broad shoulders
(`undead.ribcage_ops` at s 1.62), a heavy pelvis, an anatomical spine and a bull's neck of thick cervical
vertebrae with tall spinous processes. The Skeleton Warrior's long bones are inflated (`thick`) to massive
proportions. The legs end in digitigrade hind feet (`hoof_ops`): a raised hock, a fused cannon bone, a
fetlock, pasterns and cloven, hoof-like toe bones. Finger bones grip the haft (`undead.bone_grip_ops`).
Skull: a long bull skull with a broad, flat brow, deep eye sockets, zygomatic arches, a hinged jaw with its
condyle and ramus, a long snout with nasal openings, two rows of grinding teeth, and two great horns rising
from bosses ringed with growth rings, sweeping out, forward and up, one with a broken tip. Greataxe: a long
haft with a socket block, a top spike, bindings and two broad, bearded crescent bits notched along the edge.
Hide: strips that hug the hips, then hang and flare, with torn edges and rotted holes.

Base (flagstone): a labyrinth floor with a stepped, broken wall of staggered masonry courses round a solid
core (the joints never cut through it), fallen blocks and rubble, scattered bones and a horn shard.

Engraved HP 67 (SRD 5.1 Minotaur Skeleton).

Conventions: millimetres, Z up, the skeleton faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Minotaur Skeleton", "diam": 50.0, "size": "L", "height": 50.0, "color": (214, 204, 182)}
TAGS = {"category": "monster", "race": "minotaur skeleton", "creature_type": "undead", "role": "brute",
        "weapons": ["greataxe", "gore"], "gear": ["greataxe", "chain"], "armor": "none",
        "features": ["bull skull", "horns", "bones", "notched axe"], "pose": "wide stance, axe across body"}


INFO = {}


def build():
    return rustmodel.build("minotaur_skeleton", INFO)  # dnd-models/src/models/minotaur_skeleton.rs


def measure_height(m):
    """Top of the skull above the base top (horns and axe excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/minotaur_skeleton.py",
#  "items": [
#   {"id": "detail:minotaur_skeleton", "name": "Minotaur Skeleton", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "hp": 67, "armor_class": 12, "challenge": 2.0, "stat_block": "Minotaur Skeleton (SRD 5.1)", "engraved": "HP 67",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["underdark"],
#     "features": ["bones", "bull skull", "horns", "notched axe"],
#     "gear": ["chain", "greataxe"],
#     "immunity": ["poison"],
#     "origin": ["greek", "roman"],
#     "pose": ["wide stance, axe across body"],
#     "race": ["minotaur skeleton"],
#     "role": ["brute"],
#     "vulnerability": ["bludgeoning"],
#     "weapons": ["gore", "greataxe"]}}
#  ]}
# ///

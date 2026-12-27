"""Bone Devil (Osyluth), Large, 50 mm base: a towering, emaciated devil, dried hide stretched over its
skeleton, stalking forward over a field of bones, tattered membrane wings half-raised behind it and a
great scorpion tail arched high over its skull, the stinger poised to strike. The left claw reaches out,
the right is drawn back to rake.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), drawn thin: ribs standing
out of the chest and flanks (`surface_ring` arcs), a sunken belly, a ridge of vertebrae down the back,
knobbed joints, bony upper arms and thighs (a shaft crest, condyle knobs at the joint, corded sinew),
sinew on the forearms and shins, bony hands with long hooked talons (`ghoul._hand`) and clawed, splayed
feet. Head, enlarged 1.2x: a skull-like face with deep orbits under a brow, pin-point eyes far back in
them, a heavy jutting jaw with its angles showing and lower teeth thrust forward, a lipless mouth full of
teeth, a ridged crown and backswept horns. Wings: bony arms and three finger bones with knuckled joints
and hooked claws at the tips, deeply ragged trailing edges and rents of varied size in the membranes
(`membrane_ops`). Tail: a segmented, tapering scorpion tail rising from the base of the spine in crisp,
overlapping plates (`mummy.Band` slabs), each with a dorsal spur, arching high and reaching forward
over the skull, a bulbous venom gland and the sting poised forward.

Base (rocky): a field of bones on cracked stone: four smaller, varied skulls (one with its jaw, two
decayed, some half-buried), long bones, ribs, and scattered vertebrae, five still in a short run.

Engraved HP 142 (SRD 5.1 Bone Devil).

Conventions: millimetres, Z up, the devil faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailed.canine import _n
from detailkit import rustmodel
from detailkit.sdf import Cone

META = {"name": "Bone Devil", "diam": 50.0, "size": "L", "height": 50.0, "color": (196, 184, 160)}
TAGS = {"category": "monster", "race": "bone devil", "creature_type": "fiend", "role": "enforcer",
        "weapons": ["claws", "sting"], "gear": [], "armor": "none",
        "features": ["skeletal", "ribs", "membrane wings", "scorpion tail", "horns", "skull face"],
        "pose": "stalking, tail arched to strike"}
INFO = {}


def _cubic(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


def _tube(ops, pts, r0, r1, k=0.15, rmin=0.3):
    n = len(pts) - 1
    for i in range(n):
        ops.append(("add", Cone(pts[i], pts[i + 1], max(r0 + (r1 - r0) * i / n, rmin), max(r0 + (r1 - r0) * (i + 1) / n, rmin)), k))


def _frame_z(z):
    """Rotation whose third column is z (for ellipsoids aligned to a direction)."""
    z = _n(z)
    x = _n(np.cross((0.3, 0.1, 1.0) if abs(z[2]) < 0.9 else (1.0, 0, 0), z))
    return np.stack([x, np.cross(z, x), z], 1)


def build():
    return rustmodel.build("bone_devil", INFO)  # dnd-models/src/models/bone_devil.rs


def measure_height(m):
    """Crown of the skull above the base top (horns, wings and tail excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bone_devil.py",
#  "items": [
#   {"id": "detail:bone_devil", "name": "Bone Devil", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/bone_devil.jpg", "hp": 142, "armor_class": 19, "challenge": 9.0, "stat_block": "Bone Devil (SRD 5.1)", "engraved": "HP 142",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing", "poison", "slashing"],
#     "environment": ["nine-hells"],
#     "features": ["horns", "membrane wings", "ribs", "scorpion tail", "skeletal", "skull face"],
#     "immunity": ["fire", "poison"],
#     "pose": ["stalking, tail arched to strike"],
#     "race": ["bone devil"],
#     "resistance": ["bludgeoning", "cold", "piercing", "slashing"],
#     "role": ["enforcer"],
#     "weapons": ["claws", "sting"]}}
#  ]}
# ///

"""Vrock, Large, 50 mm base: a vulture-headed demon landing on a heap of bones, great ragged feathered
wings raised, the long bare neck craned forward, the hooked beak open in a screech, the clawed hands and
taloned feet raking out.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`) scaled to Large: gaunt and
sinewy, hunched, feathered on the back and thighs (`bodyfur.LockFur`) and bare and warty elsewhere. Head: the
Griffon's raptor head (`griffon.eagle_head_ops`) on a long, bare, S-curved neck ringed with wrinkles, rising out of
a shaggy collar of overlapping feather blades. Wings: re-jointed from the Griffon's to spread wide with the broad
side to the front, the primaries ragged and torn (`_ragged_wing_ops`). Hands: long clawed hands (`ghoul._hand`);
feet: the Griffon's talons (`griffon.talon_ops`), scaled up and curled round the bones.

Base (rocky): a heap of bones and skulls piled under its feet, strays and a broken spear.

Engraved HP 104 (SRD 5.1 Vrock).

Conventions: millimetres, Z up, the vrock faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import rustmodel
from detailkit.sdf import Prim

META = {"name": "Vrock", "diam": 50.0, "size": "L", "height": 50.0, "color": (110, 96, 84)}
TAGS = {"category": "monster", "race": "vrock", "creature_type": "fiend", "role": "skirmisher",
        "weapons": ["beak", "talons", "claws"], "gear": ["bones", "broken spear"], "armor": "none",
        "features": ["vulture head", "feathered wings", "long neck", "talons", "feather ruff"], "pose": "landing, wings raised"}
INFO = {}


def _scaled(ops, c, k):
    """Scale ops built around the origin by k and move them to c."""
    out = []
    for op, p, kk in ops:
        out.append((op, _Scaled(p, k, c), kk * k))
    return out


class _Scaled(Prim):
    def __init__(self, p, k, c):
        self.p, self.k, self.c = p, float(k), np.asarray(c, float)
        self.pad = getattr(p, 'pad', 0.0) * self.k

    def bbox(self):
        lo, hi = self.p.bbox()
        return self.c + np.asarray(lo) * self.k, self.c + np.asarray(hi) * self.k

    def __call__(self, X, Y, Z):
        return self.p((X - self.c[0]) / self.k, (Y - self.c[1]) / self.k, (Z - self.c[2]) / self.k) * self.k


def build():
    return rustmodel.build("vrock", INFO)  # dnd-models/src/models/vrock.rs


def measure_height(m):
    """Top of the head above the base top (wings excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/vrock.py",
#  "items": [
#   {"id": "detail:vrock", "name": "Vrock", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "hp": 104, "armor_class": 15, "challenge": 6.0, "stat_block": "Vrock (SRD 5.1)", "engraved": "HP 104",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["abyss"],
#     "features": ["feather ruff", "feathered wings", "long neck", "talons", "vulture head"],
#     "gear": ["bones", "broken spear"],
#     "immunity": ["poison"],
#     "pose": ["landing, wings raised"],
#     "race": ["vrock"],
#     "resistance": ["bludgeoning", "cold", "fire", "lightning", "piercing", "slashing"],
#     "role": ["skirmisher"],
#     "weapons": ["beak", "claws", "talons"]}}
#  ]}
# ///

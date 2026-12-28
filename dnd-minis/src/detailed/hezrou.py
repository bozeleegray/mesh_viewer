"""Hezrou, Large, 50 mm base: the toad demon of the Abyss, whose stench drops a man before its claws do.

Detail pass, sculpted from scratch:
- Pose: squatting toad-fashion in its bog, knees up and out, one webbed hand planted in the mud, the other raised to
  strike. Its tongue has shot out and wound twice round a dwarf, whom it is hauling in.
- Head: a broad, flat toad's head with the jaws wide open on rows of crooked fangs, a ribbed palate, bulging eyes with
  slit pupils under horned brows, pitted poison glands behind them, and a blown-out throat sac.
- Body: hanging belly with rolls of skin, a humped back with a crest of plates and rows of curved spines, long shanks,
  webbed hands and feet, and warts of all sizes, the large ones pitted.
- Dwarf: leaning back against the pull, one heel ploughing the mud and the other boot kicking, holding his nose with one
  hand and swinging a warhammer with the other; mail shirt, forked beard with rings, eyes screwed shut.
- Base: a bog with a pool where its spawn hatch (strings of eggs and fanged tadpoles), dead reeds, the dwarf's
  dropped shield and a crow that the stench has killed.
In FDM there are fewer warts and teeth, the webs and spines are thicker and the finest relief is left out.

Engraved HP 136 (SRD 5.1 Hezrou).

Conventions: millimetres, Z up, the hezrou faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import numpy as np

from detailed.yokai_kit import A
from detailkit import rustmodel
from detailkit.sdf import Prim

META = {"name": "Hezrou", "diam": 50.0, "size": "L", "height": 35.0, "color": (96, 110, 70)}
TAGS = {"category": "monster", "race": "hezrou", "creature_type": "fiend", "role": "brute",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["toad head", "gaping jaws", "long tongue", "spines", "warts", "webbed claws", "captured dwarf", "spawning pool"],
        "pose": "squatting, tongue wound round a struggling dwarf, claw raised"}
INFO = {}


class Tri(Prim):
    """Triangular plate a, b, c of half thickness r with round edges (skin between toes, frills)."""

    def __init__(self, a, b, c, r):
        self.v, self.r = [A(a), A(b), A(c)], float(r)

    def bbox(self):
        return np.min(self.v, 0) - self.r, np.max(self.v, 0) + self.r

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X, Y, Z], -1)
        a, b, c = self.v
        n = np.cross(b - a, a - c)
        e2, inside = None, np.zeros(X.shape)
        for p, q in ((a, b), (b, c), (c, a)):
            e, w = q - p, P - p
            t = np.clip((w @ e) / (e @ e), 0, 1)
            d2 = ((w - t[..., None] * e) ** 2).sum(-1)
            e2 = d2 if e2 is None else np.minimum(e2, d2)
            inside += np.sign(w @ np.cross(e, n))
        pl = ((P - a) @ n) ** 2 / (n @ n)
        return np.sqrt(np.where(inside < 2, e2, pl)) - self.r


def _loc(L, X, Y, Z):
    q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
    return [(L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2]) / L.s for i in range(3)]


def build():
    return rustmodel.build("hezrou", INFO)  # dnd-models/src/models/hezrou.rs


def measure_height(m):
    """Top of the eyes and brows above the base top (raised claw excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hezrou.py",
#  "items": [
#   {"id": "detail:hezrou", "name": "Hezrou", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 35.0, "hp": 136, "armor_class": 16, "challenge": 8.0, "stat_block": "Hezrou (SRD 5.1)", "engraved": "HP 136",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["abyss"],
#     "features": ["captured dwarf", "gaping jaws", "long tongue", "spawning pool", "spines", "toad head", "warts", "webbed claws"],
#     "immunity": ["poison"],
#     "pose": ["squatting, tongue wound round a struggling dwarf, claw raised"],
#     "race": ["hezrou"],
#     "resistance": ["bludgeoning", "cold", "fire", "lightning", "piercing", "slashing"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///

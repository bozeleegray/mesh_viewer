"""Chain Devil (Kyton), Medium, 25 mm base: a gaunt devil swathed head to foot in barbed chains,
striding forward through a dungeon with two long hooked chains lashing out from its fists, more chains
writhing round it as if alive.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), lean and bare,
gaunt between the wraps: ribs round the flanks, a sternum, collarbones, vertebrae down the back, sinews
along the limbs. Chains: interlocked oval links (`Link`, a stadium-shaped ring of round wire, each turned
at right angles to the last) laid along paths: spiralling round the arms, legs and torso, crossing the
chest and the back, a band over the crown, one round the back of the skull and a strap over the top,
leaving the face open. Two long lashes swing from the fists and strike the floor, each ending in a
crisp barbed hook (an eye, a shank with a spur, a tapering curve to a point, a back-set barb); a chain
coils on the floor from the left ankle. Small curved barbs are set into the bindings. Face: deep sockets
with bright eyes under a heavy, gaunt brow, hollow cheeks, and a wide grimace with the lips drawn back
off upper and lower teeth and taut tendons at its corners.

Base (flagstone): a dungeon floor with a big iron ring on a staple leaded into a floor stone, a length
of loose chain and an open manacle.

Engraved HP 85 (SRD 5.1 Chain Devil).

Conventions: millimetres, Z up, the devil faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailed.canine import _n
from detailkit import config, rustmodel
from detailkit.sdf import Prim

META = {"name": "Chain Devil", "diam": 25.0, "size": "M", "height": 25.0, "color": (110, 96, 96)}
TAGS = {"category": "monster", "race": "chain devil", "creature_type": "fiend", "role": "tormentor",
        "weapons": ["chains", "hooks"], "gear": ["chains", "hooks", "iron ring", "manacle"], "armor": "none",
        "features": ["chain-wrapped", "barbed hooks", "lashing chains", "grimace"], "pose": "striding, chains lashing"}
INFO = {}


class Link(Prim):
    """Oval chain link: a stadium-shaped ring (straight sides 2*hl long, round ends of centreline radius r)
    of round wire, its long axis along `ax`, lying in the plane with normal `nrm`."""

    def __init__(self, c, ax, nrm, r, hl, wire):
        self.c = np.asarray(c, float)
        self.x = _n(ax)
        self.z = _n(np.asarray(nrm, float) - self.x * (np.asarray(nrm, float) @ self.x))
        self.y = np.cross(self.z, self.x)
        self.r, self.hl, self.w = float(r), float(hl), float(wire)

    def bbox(self):
        e = self.hl + self.r + self.w + 0.1
        return self.c - e, self.c + e

    def __call__(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        lx = dx * self.x[0] + dy * self.x[1] + dz * self.x[2]
        ly = dx * self.y[0] + dy * self.y[1] + dz * self.y[2]
        lz = dx * self.z[0] + dy * self.z[1] + dz * self.z[2]
        qx = np.maximum(np.abs(lx) - self.hl, 0.0)
        din = np.sqrt(qx * qx + ly * ly) - self.r
        return np.sqrt(din * din + lz * lz) - self.w


def chain(f, pts, size=1.0, k=0.03):
    """Lay interlocked oval links along a polyline, each turned at right angles to the last."""
    wire = config.r_feature(0.2)
    r = (wire + config.fdm_pick(0.22, 0.26)) * size
    hl = config.fdm_pick(0.42, 0.5) * size
    pitch = 2.0 * (hl + r - wire) * 0.92
    P = np.asarray(pts, float)
    seg = np.linalg.norm(np.diff(P, axis=0), axis=1)
    L = np.r_[0, np.cumsum(seg)]
    n = max(2, int(L[-1] / pitch))
    prev = None
    for i in range(n + 1):
        u = L[-1] * i / n
        j = min(np.searchsorted(L, u, side="right") - 1, len(P) - 2)
        t = (u - L[j]) / max(seg[j], 1e-9)
        c = P[j] + (P[j + 1] - P[j]) * t
        tg = _n(P[j + 1] - P[j])
        side = _n(np.cross(tg, (0, 0, 1))) if abs(tg[2]) < 0.95 else np.array([1.0, 0, 0])
        if i % 2:
            side = np.cross(tg, side)
        f.add(Link(c, tg, side, r, hl, wire), k=k)
        prev = c
    return prev


def build():
    return rustmodel.build("chain_devil", INFO)  # dnd-models/src/models/chain_devil.rs


def measure_height(m):
    """Crown of the head above the base top (lashes excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/chain_devil.py",
#  "items": [
#   {"id": "detail:chain_devil", "name": "Chain Devil", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "hp": 85, "armor_class": 16, "challenge": 8.0, "stat_block": "Chain Devil (SRD 5.1)", "engraved": "HP 85",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["slashing"],
#     "environment": ["nine-hells"],
#     "features": ["barbed hooks", "chain-wrapped", "grimace", "lashing chains"],
#     "gear": ["chains", "hooks", "iron ring", "manacle"],
#     "immunity": ["fire", "poison"],
#     "pose": ["striding, chains lashing"],
#     "race": ["chain devil"],
#     "resistance": ["bludgeoning", "cold", "piercing", "slashing"],
#     "role": ["tormentor"],
#     "weapons": ["chains", "hooks"]}}
#  ]}
# ///

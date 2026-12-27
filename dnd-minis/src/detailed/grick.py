"""Grick, Medium, 25 mm base: a stone-skinned cave worm rearing out of its coil over the gear of its last
victim, four thorned tentacles spread like a grasping claw round a gaping, hooked beak.

Detail pass:
- Body: one seamless rubbery tube (`Worm`). The tail tip lies at the front right; the coil runs round the right
  flank, across the back and down the left, turns in to the middle and rises in a cocked S. Annuli waver round
  the body with breathing spacing, fading on a flattened crawling sole; stony plates sit sunk in the skin in a
  double row down the back, with smaller ones on the flanks.
- Head: a rolled collar fold, an eyeless head under lapped stony plates (grooved on resin), thick lips round a
  round mouth, and a two-part hooked beak gaping out of it.
- Tentacles: four, set in an X, each one tapering tube with a muscular swelling that curls out, forward and in;
  hooked thorns raked back down the inner face, three spines on the back and a barbed hook tip.
- Base (rocky): a stalagmite inside the coil, a dropped shortsword, a dented open helm, two bones and pebbles.

Engraved HP 27 (SRD 5.1 Grick).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

from scipy.spatial import cKDTree
import numpy as np

from detailkit import config, rustmodel
from detailkit.sdf import Func, Local, Noise3, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube

META = {"name": "Grick", "diam": 25.0, "size": "M", "height": 18.0, "color": (110, 112, 96)}
TAGS = {"category": "monster", "race": "grick", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["tentacles", "beak"], "gear": ["shortsword", "helm"], "armor": "none",
        "features": ["worm body", "tentacles", "beak", "segments", "stony plates", "stalagmite", "bones"],
        "pose": "reared out of its coil, tentacles spread to strike"}
INFO = {}


class Worm(Func):
    """Seamless tube along a dense centreline. The nearest centreline point is found by power distance
    (d^2 - r^2, as a fourth KD-tree coordinate), so touching coils of different thickness meet cleanly."""

    def __init__(self, Q, r, dorsal, spacing, seed, relief=1.0, reach=1.0):
        self.Q, self.r, self.dorsal, self.relief, self.reach = Q, r, dorsal, relief, reach
        self.rmax = float(r.max())
        self.tree = cKDTree(np.c_[Q, np.sqrt(np.maximum(self.rmax ** 2 - r ** 2, 0.0))])
        ds = np.r_[0.0, np.linalg.norm(np.diff(Q, axis=0), axis=1)]
        self.phase = np.cumsum(ds / spacing)
        self.warp, self.skin = Noise3(1.7, seed), crust_fn(seed + 1, amp=0.1, crack=0.07, cell=0.8)
        super().__init__(self._d, (Q - r[:, None]).min(0) - 0.3, (Q + r[:, None]).max(0) + 0.3)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        dist, i = self.tree.query(np.c_[P, np.zeros(len(P))], distance_upper_bound=self.rmax + self.reach, workers=-1)
        out = np.full(len(P), self.reach, np.float64)
        ok = np.isfinite(dist)
        P, i = P[ok], i[ok]
        v = P - self.Q[i]
        rad = np.linalg.norm(v, axis=1) + 1e-9
        d = rad - self.r[i]
        near = np.abs(d) < 0.6
        p, j = P[near], i[near]
        cosv = np.einsum("ij,ij->i", v[near], self.dorsal[j]) / rad[near]
        ph = self.phase[j] + 0.2 * self.warp(p[:, 0], p[:, 1], p[:, 2])
        x = np.abs(2.0 * (ph % 1.0) - 1.0)  # 0 in the middle of an annulus, 1 in the groove
        groove = np.clip((x - 0.45) / 0.55, 0, 1) ** 2
        sole = 1.0 - 0.75 * np.clip((-cosv - 0.45) / 0.4, 0, 1)
        size = np.clip(self.r[j] / 1.9, 0.4, 1.0)
        d[near] += self.relief * size * (0.32 * groove * sole - 0.08) + 0.7 * self.skin(p[:, 0], p[:, 1], p[:, 2])
        out[ok] = d
        return out.reshape(X.shape)


def sword_ops(p, q):
    """Shortsword lying from pommel p to tip q."""
    p, q = np.asarray(p, float), np.asarray(q, float)
    rf = config.r_feature
    y = _n(q - p)
    x = _n(np.cross(y, (0, 0, 1.0)))
    L = Local(p, np.stack([x, y, np.cross(x, y)], 1))
    n = float(np.linalg.norm(q - p))
    ops = [("add", L.sphere((0, 0, 0), 0.52), 0.0), ("add", L.cone((0, 0.3, 0), (0, 2.0, 0), rf(0.33)), 0.03)]
    ops += [("add", Torus(L.p((0, y0, 0)), y, 0.27, 0.13), 0.02) for y0 in (0.65, 1.05, 1.45, 1.85)]  # wrap
    ops.append(("add", L.box((0, 2.2, 0), (1.35, 0.32, 0.38), 0.12), 0.03))

    slope = config.fdm_pick(1.1, 0.7)

    def blade(X, Y, Z):
        v = [X - p[0], Y - p[1], Z - p[2]]
        a, b, c = (sum(L.R[k, i] * v[k] for k in range(3)) for i in range(3))
        w = np.minimum(config.fdm_pick(0.72, 0.95), (n - b) * 0.55)
        edge = (np.abs(a) + slope * np.abs(c) - w) * 0.67
        return np.maximum(np.maximum(edge, np.abs(c) - config.fdm_pick(0.45, 0.6)), 2.2 - b)
    m = np.minimum(L.p((0, 2, 0)), q) - 1.0
    ops.append(("add", Func(blade, m, np.maximum(L.p((0, 2, 0)), q) + 1.0), 0.02))
    if not config.FDM:
        ops.append(("sub", L.cone((0, 2.9, 0.5), (0, n - 2.0, 0.5), 0.14), 0.04))  # fuller
    return ops


def helm_ops(c, yaw, pitch, roll):
    """Dented open helm lying on its side: bowl, rim band, crest, nasal and rivets. It faces local -Y."""
    L = Local(c, rot_matrix(pitch, roll, yaw))
    rf = config.r_feature
    ops = [("add", L.ell((0, 0, 0.3), (1.65, 1.85, 1.95)), 0.0),
           ("sub", L.box((0, 0, -2.3), (3, 3, 1.6)), 0.05),
           ("add", Torus(L.p((0, 0, -0.55)), L.R[:, 2], 1.55, 0.36), 0.05),
           ("sub", L.ell((0, -0.1, -0.75), config.fdm_pick((1.1, 1.3, 1.45), (0.7, 0.85, 0.7))), 0.05),  # hollow, shallow on FDM
           ("add", Tube([L.p((0, -1.75, 0.2)), L.p((0, -1.35, 1.7)), L.p((0, 0, 2.3)), L.p((0, 1.4, 1.7)), L.p((0, 1.8, 0.2))],
                        [rf(0.3)] * 5), 0.08),  # crest
           ("add", L.cone((0, -1.75, -0.2), (0, -1.75, -1.75), 0.42, rf(0.34)), 0.08)]  # nasal
    ops.append(("sub", L.sphere((1.95, -0.7, 1.45), 0.75), 0.15))  # dent
    for j in range(8):
        a = 2 * math.pi * (j + 0.5) / 8
        ops.append(("add", L.sphere((1.86 * math.cos(a), 1.86 * math.sin(a), -0.5), 0.2), 0.03))
    return ops


def build():
    return rustmodel.build("grick", INFO)  # dnd-models/src/models/grick.rs


def measure_height(m):
    """Top of the head plates above the base top (tentacles excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/grick.py",
#  "items": [
#   {"id": "detail:grick", "name": "Grick", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/grick.jpg", "hp": 27, "armor_class": 14, "challenge": 2.0, "stat_block": "Grick (SRD 5.1)", "engraved": "HP 27",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["caves", "forest", "mountain", "plane-of-earth", "ruins", "sewer", "tomb", "underdark"],
#     "features": ["beak", "bones", "segments", "stalagmite", "stony plates", "tentacles", "worm body"],
#     "gear": ["helm", "shortsword"],
#     "pose": ["reared out of its coil, tentacles spread to strike"],
#     "race": ["grick"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["ambusher"],
#     "weapons": ["beak", "tentacles"]}}
#  ]}
# ///

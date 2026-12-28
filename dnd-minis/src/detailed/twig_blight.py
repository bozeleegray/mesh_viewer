"""Twig Blight, Small, 25 mm base: a hateful little tree-man tearing its roots out of the forest floor, one twig claw
raised to strike and the other reaching out.

Detail pass:
- Build: one gnarled trunk with a pinched waist and single branches for limbs, with knotted joints. It was a bundle of
  strands, all of one thickness, in which nothing stood out.
- Bark (`Bark`): furrows that follow each limb and twist round it, with cross cracks and knots.
- Face: slanted hollow eyes under heavy brows, and a split maw full of splinters, with a beard of rootlets.
- Crown: forking branches with snapped side twigs; shelf fungi and a creeper on the body.
- Hands and feet: long, jointed twig fingers; roots that fork and dive into the soil.
- Base: earth heaped up round the roots, toadstools, fallen leaves, a broken stump and stones.

Engraved with the name and hit points. Conventions: millimetres, Z up, faces -Y, x > 0 is its left side.
"""
from scipy.spatial import cKDTree
import numpy as np

from detailed.undead import spline
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Func, Noise3

META = {"name": "Twig Blight", "diam": 25.0, "size": "S", "height": 23.7, "color": (138, 112, 82)}
TAGS = {"category": "monster", "race": "twig blight", "creature_type": "plant", "role": "ambusher",
        "weapons": ["claws"], "gear": ["toadstools", "leaves", "tree stump"], "armor": "none",
        "features": ["claws", "twigs", "bark", "root feet"], "pose": "lunging, one claw raised"}
INFO = {}


def build():
    return rustmodel.build("twig_blight", INFO)  # dnd-models/src/models/twig_blight.rs


# used by other figures
def _n(v):
    v = np.asarray(v, float)
    return v / (np.linalg.norm(v) + 1e-12)


class Bark(Func):
    """A branch through pts with radii rs, its bark furrowed along the branch: `n` ridges round it that twist by
    `twist` radians a millimetre, wander, and are broken by cross cracks. knots: (place 0..1, angle, size)."""

    def __init__(self, pts, rs, seed, n=7, twist=0.12, amp=0.2, knots=()):
        P = np.array(spline([np.asarray(p, float) for p in pts], 12))
        s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
        self.s = np.linspace(0, s[-1], max(8, int(s[-1] / 0.12)))
        self.P = np.stack([np.interp(self.s, s, P[:, i]) for i in range(3)], 1)
        k = np.linspace(0, 1, len(P))
        self.r = np.interp(self.s, s, np.interp(k, np.linspace(0, 1, len(rs)), rs))
        ker = np.hanning(9)
        self.r = np.convolve(np.pad(self.r, 4, mode="edge"), ker / ker.sum(), mode="valid")
        T = np.gradient(self.P, axis=0)
        self.T = T / np.linalg.norm(T, axis=1, keepdims=True)
        U = [_n(np.cross(self.T[0], (0.31, 0.95, 0.02)))]
        for t in self.T[1:]:
            U.append(_n(U[-1] - t * (U[-1] @ t)))
        self.U = np.array(U)
        self.S = np.cross(self.T, self.U)
        self.tree = cKDTree(self.P)
        self.n, self.tw, self.amp = n, twist, amp * config.fdm_pick(1.0, 0.8)
        self.nz, self.n2 = Noise3(1.3, seed), Noise3(0.55, seed + 1)
        self.knots = knots
        m = self.r.max() + amp + 0.45
        super().__init__(self._d, self.P.min(0) - m, self.P.max(0) + m)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        Q = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        dist, j = self.tree.query(Q)
        d = dist - self.r[j]
        m = np.abs(d) < 1.0
        if m.any():
            q, i = Q[m], j[m]
            v = q - self.P[i]
            phi = np.arctan2(np.einsum("ij,ij->i", v, self.S[i]), np.einsum("ij,ij->i", v, self.U[i]))
            s, r = self.s[i], self.r[i]
            a, b = self.nz(*q.T), self.n2(*q.T)
            th = 0.5 * self.n * (phi + self.tw * s) + 1.1 * a
            fur = 1 - np.abs(np.sin(th))  # 1 in a furrow
            # cross cracks, staggered from ridge to ridge
            cr = np.clip(1 - np.abs(np.sin(1.5 * s + 2.4 * np.floor(th / np.pi) + 1.2 * b)) / 0.16, 0, 1)
            am = self.amp * np.clip(r / 0.9, 0.35, 1.25)
            x = d[m] + am * (fur ** 1.6 * 1.15 - 0.3) + 0.35 * am * cr * (1 - fur) + 0.10 * am * b
            for t, ang, size in self.knots:  # a raised ring round a sunken heart
                dp = (phi - ang + np.pi) % (2 * np.pi) - np.pi
                e = np.sqrt(((s - t * self.s[-1]) * 0.8) ** 2 + (dp * r) ** 2) / size
                x -= 0.34 * size * np.exp(-((e - 0.85) / 0.33) ** 2) - 0.35 * size * np.exp(-(e / 0.42) ** 2)
            d[m] = x
        return d.reshape(X.shape) * 0.8


def measure_height(m):
    return INFO["fig_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/twig_blight.py",
#  "items": [
#   {"id": "detail:twig_blight", "name": "Twig Blight", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 23.7, "preview": "dnd-minis/previews/detail/twig_blight.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "environment": ["forest"],
#     "features": ["bark", "claws", "root feet", "twigs"],
#     "gear": ["leaves", "toadstools", "tree stump"],
#     "pose": ["lunging, one claw raised"],
#     "race": ["twig blight"],
#     "role": ["ambusher"],
#     "weapons": ["claws"]}}
#  ]}
# ///

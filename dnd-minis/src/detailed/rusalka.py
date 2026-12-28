"""Rusalka, Medium, 25 mm base: the drowned water spirit of Slavic folklore, risen to the knees from a forest pool,
beckoning with one hand while the other draws a comb through hair that runs down into the water and spreads on it.

Detail pass:
- Figure: sculpted whole in a leaning S-curve, with her own face: hollow eyes under heavy lids, thin nose, parted lips.
- Shift: a wet linen rubakha, gathered at an embroidered neckband and tied with a knotted sash; pulled folds over the
  hips open into a skirt floating on the pool. The long, wide sleeves of the rusalka hang from both forearms.
- Hair: a combed cap with a centre parting, then separate wet locks over the back and shoulders that fan out over
  the water; one thick lock is drawn forward through a comb.
- Wreath: water lilies, buds and leaves (the wreath of Rusalka week).
- Base: a pool with ripples round her inside a mossy, stony bank; notched lily pads with veins and turned-up rims, layered
  lilies, cattails with blades, a frog, and the hand and floating hat of the last man who followed her in.
In FDM the locks are fewer and thicker, the fingers are fuller, and the comb, petals and cattails are heavier.

Folklore spirit (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from scipy.interpolate import PchipInterpolator
from scipy.spatial import cKDTree
from detailed.canine import _n
from detailed.gray_ooze import _curve
from detailed.undead import RoundCone
from detailkit import config, rustmodel
from detailkit.sdf import FAR, Cone, Ellipsoid, Func, Prim, rot_matrix, smax

META = {"name": "Rusalka", "diam": 25.0, "size": "M", "height": 22.0, "color": (150, 166, 160)}
TAGS = {"category": "monster", "race": "rusalka", "creature_type": "undead", "role": "lure",
        "weapons": ["drowning grasp"], "gear": ["shift", "flower wreath", "comb"], "armor": "none",
        "features": ["long hair", "pale", "wet", "rising from water"], "pose": "rising from a pool, beckoning, combing her hair"}
INFO = {}


def _pc(*kv):
    return PchipInterpolator(*zip(*kv))


class Lock(Prim):
    """Smooth tapering tube. Each segment is evaluated only near itself, so a long lock of hair that crosses the
    whole figure stays cheap; farther than `near` from the tube the distance is FAR."""
    near = 1.3

    def __init__(self, pts, rs, n=6):
        Q = _curve(pts, n)
        r = np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs)
        self.segs = [RoundCone(Q[i], Q[i + 1], r[i], r[i + 1]) for i in range(len(Q) - 1)]
        lo, hi = zip(*[c.bbox() for c in self.segs])
        self.lo, self.hi = np.min(lo, 0), np.max(hi, 0)

    def bbox(self):
        return self.lo, self.hi

    def __call__(self, X, Y, Z):
        ax = [X[:, 0, 0], Y[0, :, 0], Z[0, 0, :]]
        d = np.full([len(q) for q in ax], FAR, np.float32)
        for c in self.segs:
            lo, hi = c.bbox()
            i = [slice(*np.searchsorted(q, (a - self.near, b + self.near))) for q, a, b in zip(ax, lo, hi)]
            if all(w.stop > w.start for w in i):
                d[tuple(i)] = np.minimum(d[tuple(i)], c(X[i[0]], Y[:, i[1]], Z[:, :, i[2]]))
        return d


def _limb(pts, rs, n=6):
    return Lock(pts, rs, n)


def _sleeve(pts, drop, seed):
    """Wide wet sleeve hanging from the line pts (shoulder side first) by drop[i] below it; open at the wrist end."""
    P = np.asarray(pts, float)
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P[:, :2], axis=0), axis=1))]
    ss = np.linspace(0, 1, 700)
    Q = PchipInterpolator(L / L[-1], P)(ss)
    D = PchipInterpolator(L / L[-1], drop)(ss)
    tree = cKDTree(Q[:, :2])
    T = np.gradient(Q[:, :2], axis=0)
    T /= np.linalg.norm(T, axis=1, keepdims=True)
    fd = config.FDM

    def fn(X, Y, Z):
        XX, YY = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
        _, i = tree.query(np.stack([XX.ravel(), YY.ravel()], 1))
        q, t = Q[i], T[i]
        dx, dy = XX.ravel() - q[:, 0], YY.ravel() - q[:, 1]
        sh = XX.shape
        side = (-dx * t[:, 1] + dy * t[:, 0]).reshape(sh)
        end = np.abs(dx * t[:, 0] + dy * t[:, 1]).reshape(sh)
        s, top, dr = ss[i].reshape(sh), q[:, 2].reshape(sh), D[i].reshape(sh)
        v = np.clip((top - Z) / dr, 0, 1.2)
        wave = 0.42 * np.clip(v, 0, 1) * np.sin(9 * s + 1.6 * v + seed)
        half = 0.62 + 0.42 * np.sin(np.pi * np.clip(v, 0, 1) ** 0.8) * (0.35 + 0.65 * s)
        half = half + (0.05 if fd else 0.13) * np.cos(26 * s + 3 * v + seed) * np.clip(3 * v, 0, 1)
        low = top - dr - 0.22 * np.sin(17 * s + seed)
        hz = np.abs(side - wave) - half
        d = np.sqrt(np.maximum(hz + 0.5, 0) ** 2 + end ** 2) + np.minimum(hz + 0.5, 0) - 0.5
        return smax(smax(d * 0.75, Z - top, 0.5), low - Z, 0.5)
    lo, hi = P.min(0) - 1.9, P.max(0) + 1.9
    return Func(fn, (lo[0], lo[1], P[:, 2].min() - max(drop) - 0.4), (hi[0], hi[1], hi[2]))


def _hair_cap(L):
    def loc(X, Y, Z):
        X, Y, Z = X - L.c[0], Y - L.c[1], Z - L.c[2]
        return [L.R[0, i] * X + L.R[1, i] * Y + L.R[2, i] * Z for i in range(3)]

    def fn(X, Y, Z):
        x, y, z = loc(X, Y, Z)
        px, py, pz = x / 1.92, (y - 0.42) / 2.1, (z - 0.42) / 1.95
        n = np.sqrt(px * px + py * py + pz * pz) + 1e-6
        d = (n - 1) * 1.95
        th = np.arctan2(py + 0.15 * np.abs(px), pz + 0.75)  # strands leave the parting and run down and back
        d = d - config.fdm_pick(0.10, 0.08) * np.sin(config.fdm_pick(24, 15) * th + 1.2 * np.abs(px)) * np.clip(np.abs(px) * 4, 0, 1)
        part = config.fdm_pick(0.17, 0.2) * np.exp(-(x / 0.16) ** 2) * np.clip((z - 0.4) * 2, 0, 1)
        d = d + part
        # the face: hair opens from the parting in two swags down to the cheeks
        open_ = 1.62 - 0.82 * np.abs(x) ** 1.25
        face = smax(z - open_, (y + 0.62 + 0.25 * np.clip(-z, 0, 2)), 0.25)
        return smax(d * 0.8, -face * 0.7, 0.2)
    e = 2.6
    return Func(fn, L.c - e, L.c + e)


def _head_ops(L):
    pick = config.fdm_pick
    ops = [("add", L.ell((0, 0.3, 0.45), (1.5, 1.8, 1.6)), 0.0),
           ("add", L.ell((0, -0.45, -0.55), (1.2, 1.2, 1.5)), 0.4),
           ("add", L.sphere((0, -1.12, -1.78), 0.42), 0.5)]
    for s in (-1, 1):
        ops += [("add", L.ell((s * 0.78, -1.1, -0.45), (0.4, 0.38, 0.3)), 0.3),  # cheekbone
                ("sub", L.ell((s * 0.88, -1.28, -1.15), (0.3, 0.3, 0.42)), 0.4),  # sunken cheek
                ("sub", L.ell((s * 0.56, -1.72, 0.05), (0.44, 0.42, 0.33)), 0.14)]
    ops += [("add", L.cone((0, -1.5, 0.25), (0, -1.86, -0.52), 0.17, 0.23), 0.14),
            ("add", L.ell((0, -1.7, -0.62), (0.34, 0.24, 0.15)), 0.1)]
    for s in (-1, 1):
        ops += [("add", L.sphere((s * 0.56, -1.22, 0.03), 0.34), 0.0),
                ("add", L.ell((s * 0.57, -1.4, 0.3), (0.42, 0.24, 0.15), rot_matrix(0, s * 8, 0)), 0.06),  # upper lid
                ("add", L.ell((s * 0.57, -1.32, -0.27), (0.36, 0.2, 0.14)), 0.1),
                ("sub", L.sphere((s * 0.54, -1.66, 0.02), pick(0.15, 0.17)), 0.02),  # pupil
                ("add", L.ell((s * 0.6, -1.5, 0.6), (0.46, 0.2, 0.16), rot_matrix(0, -s * 12, 0)), 0.12)]  # brow, raised at the inner end
    ops += [("add", L.ell((0, -1.5, -1.03), (0.42, 0.2, 0.12)), 0.08),
            ("add", L.ell((0, -1.46, -1.36), (0.36, 0.22, 0.14)), 0.08),
            ("sub", L.ell((0, -1.72, -1.19), (0.34, 0.3, pick(0.075, 0.09))), 0.04)]
    return ops


def _hand(wr, d, palm, curls, spread=0.12, s=1.0, thumb=1):
    """Slender hand: from the wrist along d, palm facing palm; curls = total bend (degrees) of each finger, index first.
    thumb: +1 if the thumb lies on the side cross(palm, d)."""
    d = _n(d)
    pn = _n(np.asarray(palm, float) - d * float(np.dot(palm, d)))
    sd = np.cross(pn, d) * thumb
    r = config.fdm_pick(0.33, 0.56) * s
    M = np.stack([sd, pn, d], 1)
    c = wr + d * 0.95 * s
    ops = [("add", Cone(wr - d * 0.6, wr + d * 0.3, 0.5 * s, 0.47 * s), 0.2),
           ("add", Ellipsoid(c, (0.92 * s, config.fdm_pick(0.46, 0.62) * s, 1.05 * s), M), 0.2)]
    ln = (0.85, 0.95, 0.88, 0.7)
    for i in range(4):
        o = (0.68 - 0.46 * i) * s
        p = c + sd * o + d * (0.72 - 0.06 * abs(i - 1)) * s
        f = _n(d + sd * spread * (1.5 - i))
        pts = [p]
        for k in range(3):
            b = math.radians(curls[i]) * (0.2, 0.55, 1.0)[k]
            pts.append(pts[-1] + (f * math.cos(b) + pn * math.sin(b)) * ln[i] * (1.0, 0.72, 0.55)[k] * s)
        ops.append(("add", _limb(pts, [r * 1.05, r, r * 0.95, r * 0.88], 3), 0.05))
    p = wr + d * 0.55 * s + sd * 0.55 * s
    ops.append(("add", _limb([p, p + (sd * 0.55 + d * 0.5 + pn * 0.25) * s, p + (sd * 0.72 + d * 1.25 + pn * 0.45) * s], [r * 1.25, r * 1.1, r * 0.92], 3), 0.1))
    return ops


def build():
    return rustmodel.build("rusalka", INFO)  # dnd-models/src/models/rusalka.rs


def measure_height(m):
    """Top of the wreath above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/rusalka.py",
#  "items": [
#   {"id": "detail:rusalka", "name": "Rusalka", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["forest", "water"],
#     "features": ["long hair", "pale", "rising from water", "wet"],
#     "gear": ["comb", "flower wreath", "shift"],
#     "origin": ["slavic"],
#     "pose": ["rising from a pool, beckoning, combing her hair"],
#     "race": ["rusalka"],
#     "role": ["lure"],
#     "weapons": ["drowning grasp"]}}
#  ]}
# ///

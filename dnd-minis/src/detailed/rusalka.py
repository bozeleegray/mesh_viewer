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

from detailed.canine import _n
from detailed.gray_ooze import _curve
from detailed.undead import RoundCone
from detailkit import config, rustmodel
from detailkit.sdf import FAR, Cone, Ellipsoid, Prim

META = {"name": "Rusalka", "diam": 25.0, "size": "M", "height": 22.0, "color": (150, 166, 160)}
TAGS = {"category": "monster", "race": "rusalka", "creature_type": "undead", "role": "lure",
        "weapons": ["drowning grasp"], "gear": ["shift", "flower wreath", "comb"], "armor": "none",
        "features": ["long hair", "pale", "wet", "rising from water"], "pose": "rising from a pool, beckoning, combing her hair"}
INFO = {}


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

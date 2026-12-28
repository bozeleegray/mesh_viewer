"""Galeb Duhr, Medium, 25 mm base: a boulder that wakes up. It has slept on its hillside long enough for moss to cap
it and a wind-bent pine to root in its crown; now it has got to its feet, beckons with one great open hand, and rests
the other on a small boulder at its side that is just opening its eyes at the call.

Body: one squat, faceted boulder (`Facet`: smooth intersection of random planes round an ellipsoid) that is all face:
a broken slab brow, pebble eyes in deep sockets, a wedge of a nose, a wide cracked mouth with block teeth and a beard
of hanging moss. Stubby legs and heavy arms are stacks of separate faceted stones with clefts at the joints. Cracks
run over the back and sides, and moss is grown on the faces that look up (`_moss`).

Base (rocky): the waking boulder, the bed the sleeper tore itself out of, loose stones, toadstools and grass.

No SRD stat block, so the base is engraved with the name only. Size and the boulder-animating ability are from the
stat block summary at https://www.aidedd.org/monster/galeb-duhr. The sculpt is an original design.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import rustmodel
from detailkit.sdf import Cone, Ellipsoid, Prim, smax
from detailed.elemental import _n

META = {"name": "Galeb Duhr", "diam": 25.0, "size": "M", "height": 17.7, "color": (146, 140, 124)}
TAGS = {"category": "monster", "race": "galeb duhr", "creature_type": "elemental", "role": "stone guardian",
        "weapons": ["fists"], "gear": [], "armor": "none",
        "features": ["boulder body", "moss beard", "pine sapling", "waking boulder"], "pose": "beckoning, hand on a waking boulder"}
INFO = {}


class Facet(Prim):
    """A faceted stone: the smooth intersection of n random planes set round an ellipsoid."""

    def __init__(self, c, radii, R=None, seed=1, n=22, k=0.35, noise=None):
        rng = np.random.default_rng(seed)
        self.c, self.rad = np.asarray(c, float), np.asarray(radii, float)
        self.R = np.eye(3) if R is None else np.asarray(R, float)
        i = np.arange(n) + 0.5  # spread the planes evenly, then shake them
        z = 1 - 2 * i / n
        a = math.pi * (1 + 5 ** 0.5) * i + rng.uniform(0, 6.28)
        q = np.stack([np.sqrt(1 - z * z) * np.cos(a), np.sqrt(1 - z * z) * np.sin(a), z], 1) + rng.normal(0, 0.22, (n, 3))
        self.nl = q / np.linalg.norm(q, axis=1, keepdims=True)
        self.off = np.linalg.norm(self.nl * self.rad, axis=1) * rng.uniform(0.80, 0.95, n)
        self.nw = self.nl @ self.R.T
        self.k, self.noise = 0.45 * k, noise
        self.ell = Ellipsoid(c, self.rad * 1.04, self.R)

    def bbox(self):
        lo, hi = self.ell.bbox()
        return lo - 0.3, hi + 0.3

    def __call__(self, X, Y, Z):
        d = self.ell(X, Y, Z)
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        for n, o in zip(self.nw, self.off):
            d = smax(d, n[0] * dx + n[1] * dy + n[2] * dz - o, self.k)
        return d if self.noise is None else d + self.noise(X, Y, Z)


def _crack(f, center, dirs, r, k=0.08):
    """A crack cut along the surface, through the points seen from center in the directions dirs."""
    P = []
    for a, b in zip(dirs[:-1], dirs[1:]):
        for t in np.linspace(0, 1, 7, endpoint=False):
            q = f.surface_point(center, _n(np.asarray(a, float) * (1 - t) + np.asarray(b, float) * t), t_max=14.0)
            if q is not None:
                P.append(q)
    for i in range(len(P) - 1):
        if np.linalg.norm(P[i + 1] - P[i]) < 2.0:
            s = math.sin(math.pi * (i + 0.6) / len(P)) ** 0.5
            f.sub(Cone(P[i], P[i + 1], r * s), k=k)


def build():
    return rustmodel.build("galeb_duhr", INFO)  # dnd-models/src/models/galeb_duhr.rs


def measure_height(m):
    """Top of the boulder (without the pine) above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/galeb_duhr.py",
#  "items": [
#   {"id": "detail:galeb_duhr", "name": "Galeb Duhr", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.7, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "environment": ["hills", "mountain", "plane-of-earth"],
#     "features": ["boulder body", "moss beard", "pine sapling", "waking boulder"],
#     "pose": ["beckoning, hand on a waking boulder"],
#     "race": ["galeb duhr"],
#     "role": ["stone guardian"],
#     "weapons": ["fists"]}}
#  ]}
# ///

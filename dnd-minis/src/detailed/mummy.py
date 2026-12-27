"""Mummy, Medium, 25 mm base: a withered, linen-wrapped corpse lurching out of its tomb, the left foot
stepping forward and the right dragging on its toes, the right arm reaching out with clawed fingers
bursting through the wraps and the left arm hanging, a long loose bandage trailing from the wrist to
the floor. The head is bound tight with crossing turns; one eye glares from a torn gap and the
wrappings over the mouth have rotted away from a gaping, lipless jaw.

Wrapping: every limb and the trunk are a gaunt core covered by overlapping bands of linen, each band a
short elliptic cylinder (`Band`) tilted a few degrees off the limb axis, alternately left and right,
so neighbouring turns overlap at an angle and their edges step and cross like real wrapping; frayed,
loose ends hang from the waist, the knee and the back of the skull. Burial goods: a broad bead collar
(three rows) over the shoulders with a scarab pectoral on the breast.

Detail pass: the bandage from the left wrist is a membrane sheet with soft folds and a twist, a
larger floor loop and a frayed end of three tails; turns of uneven width, diagonal crossing turns over
the chest, belly and thighs, the shoulder caps wrapped; torn gaps in the wrapping showing ribs and
dried sinew (resin); the bead collar standing proud of the wraps; a thick rolled rim on the canopic
jar's deep mouth. FDM: wider turns, thicker loose strips and head turns, and no gaps or broken lid
edge, so the FDM build passes.

Base (flagstone): the tomb floor with a toppled canopic jar (jackal-head lid rolled beside it), the
cracked corner of a sarcophagus lid and drifted sand.

Engraved HP 58 (SRD 5.1 Mummy).

Conventions: millimetres, Z up, the mummy faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailed.canine import _n
from detailkit import config, rustmodel
from detailkit.sdf import Box, Prim, frame

META = {"name": "Mummy", "diam": 25.0, "size": "M", "height": 30.0, "color": (188, 172, 140)}
TAGS = {"category": "monster", "race": "mummy", "creature_type": "undead", "role": "tomb guardian",
        "weapons": ["claws"], "gear": ["bead collar", "scarab amulet", "canopic jar"], "armor": "none",
        "features": ["bandages", "glowing eye", "exposed jaw", "claws", "trailing wraps"],
        "pose": "lurching forward, reaching"}
INFO = {}


class Band(Prim):
    """Elliptic cylinder slab: centre c, axis n (unit), half height hh, radii (a, b) along u, v (the
    frame of n with u toward `side`), with a small edge rounding."""

    def __init__(self, c, n, a, b, hh, side=None, rr=0.06):
        self.c, self.n = np.asarray(c, float), _n(n)
        s = np.asarray(side if side is not None else frame(self.n)[0], float)
        self.u = _n(s - self.n * (s @ self.n))
        self.v = np.cross(self.n, self.u)
        self.a, self.b, self.hh, self.rr = float(a), float(b), float(hh), rr

    def bbox(self):
        e = max(self.a, self.b, self.hh) + 0.2
        return self.c - e, self.c + e

    def __call__(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        pu = dx * self.u[0] + dy * self.u[1] + dz * self.u[2]
        pv = dx * self.v[0] + dy * self.v[1] + dz * self.v[2]
        pw = dx * self.n[0] + dy * self.n[1] + dz * self.n[2]
        de = (np.sqrt((pu / self.a) ** 2 + (pv / self.b) ** 2) - 1.0) * min(self.a, self.b)
        dh = np.abs(pw) - self.hh
        rr = self.rr
        q0, q1 = de + rr, dh + rr
        return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - rr


def tilt(n, deg, about):
    """Rotate unit vector n by deg degrees about the axis `about`."""
    k = _n(about)
    a = math.radians(deg)
    return n * math.cos(a) + np.cross(k, n) * math.sin(a) + k * (k @ n) * (1 - math.cos(a))


def wrap_ops(path, radii, rng, side=(1, 0, 0), w=0.8, step=0.62, lift=0.2, tilt_deg=13.0, t0=0.0, t1=1.0):
    """Overlapping linen bands along a polyline `path` with cross-section radii [(a, b)] per point."""
    P = [np.asarray(p, float) for p in path]
    seg = [float(np.linalg.norm(b - a)) for a, b in zip(P[:-1], P[1:])]
    L = sum(seg)
    cum = np.concatenate([[0], np.cumsum(seg)])
    ops = []
    n_b = max(2, int(L * (t1 - t0) / step))
    for i in range(n_b + 1):
        s = L * (t0 + (t1 - t0) * i / n_b)
        j = min(int(np.searchsorted(cum, s, side="right") - 1), len(seg) - 1)
        u = (s - cum[j]) / max(seg[j], 1e-6)
        c = P[j] + (P[j + 1] - P[j]) * u
        ax = _n(P[j + 1] - P[j])
        a = radii[j][0] + (radii[j + 1][0] - radii[j][0]) * u + lift
        b = radii[j][1] + (radii[j + 1][1] - radii[j][1]) * u + lift
        about = _n(np.cross(ax, rng.normal(0, 1, 3)))
        n = tilt(ax, (tilt_deg if i % 2 else -tilt_deg) + rng.uniform(-4, 4), about)
        ops.append(("add", Band(c, n, a, b, w / 2 * rng.uniform(0.75, 1.3) * config.fdm_pick(1.0, 1.35), side=side), 0.04))  # turns of uneven width
    return ops


def strip_ops(pts, width, thick, normal_hint=(0, -1, 0), k=0.06):
    """A loose strip of linen along a polyline: thin boxes, slightly overlapping."""
    ops = []
    P = [np.asarray(p, float) for p in pts]
    for a, b in zip(P[:-1], P[1:]):
        d = b - a
        L = float(np.linalg.norm(d))
        t = _n(d)
        nh = np.asarray(normal_hint, float)
        nn = _n(nh - t * (nh @ t))
        sd = np.cross(t, nn)
        R = np.stack([sd, nn, t], 1)
        ops.append(("add", Box((a + b) / 2, (width / 2, thick / 2, L / 2 + 0.12), 0.05, R), k))
    return ops


def curve(p0, p1, p2, n=8):
    p0, p1, p2 = (np.asarray(p, float) for p in (p0, p1, p2))
    return [(1 - t) ** 2 * p0 + 2 * (1 - t) * t * p1 + t * t * p2 for t in np.linspace(0, 1, n)]


def lerp3(a, b, t):
    return np.asarray(a, float) + (np.asarray(b, float) - np.asarray(a, float)) * t


def build():
    return rustmodel.build("mummy", INFO)  # dnd-models/src/models/mummy.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mummy.py",
#  "items": [
#   {"id": "detail:mummy", "name": "Mummy", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/mummy.jpg", "hp": 58, "armor_class": 11, "challenge": 3.0, "stat_block": "Mummy (SRD 5.1)", "engraved": "HP 58",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["bludgeoning", "necrotic"],
#     "environment": ["desert", "ruins", "shadowfell", "temple", "tomb"],
#     "features": ["bandages", "claws", "exposed jaw", "glowing eye", "trailing wraps"],
#     "gear": ["bead collar", "canopic jar", "scarab amulet"],
#     "immunity": ["necrotic", "poison"],
#     "origin": ["egyptian"],
#     "pose": ["lurching forward, reaching"],
#     "race": ["mummy"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["tomb guardian"],
#     "vulnerability": ["fire"],
#     "weapons": ["claws"]}}
#  ]}
# ///

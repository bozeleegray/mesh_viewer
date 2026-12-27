"""Roc, Gargantuan, shown on the 50 mm Large base: the giant bird of prey of Arabian and Persian folklore, so large
that it carries off elephants to feed its young. It has just landed on a crag with a seized elephant under its left
foot, wings still thrown high, and screams over the kill. Its single great egg lies beside it in a nest of whole tree
trunks. The elephant and the trunks give the scale.

Bird: a deep-chested raptor leaning forward over its prey, a heavy hooked beak open on a tongue, brow ridges, a crest
of long lances swept back from the crown, and pointed hackles down the neck. The body is shingled with separate
contour feathers laid along the surface (`_plumage`). Every flight feather is modelled (`Feather`: a curved vane with
a shaft ridge and, on resin, slanting barbs): primaries with parted tips, secondaries, and two rows of coverts on
both faces of the wing. Feathered thighs, scaled shanks, knuckled toes that follow the ground, long hooked talons,
and a fan tail braced on the rock.

Base (rocky): the split crag, the elephant on its side with trunk and tusks, the egg and the nest of trunks.

Engraved HP 248 (SRD 5.2 Roc). The design is original; the elephant and the egg are from the voyages of Sindbad.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
import math
import numpy as np

from detailkit import config, rustmodel
from detailkit.sdf import Cone, Prim, Sphere, rot_matrix, smax
from detailed.canine import _n, _tip
from detailed.undead import Tube, spline

META = {"name": "Roc", "diam": 50.0, "size": "L", "height": 34.0, "color": (150, 112, 74)}
TAGS = {"category": "monster", "race": "roc", "creature_type": "monstrosity", "role": "apex predator",
        "weapons": ["talons", "beak"], "gear": [], "armor": "none",
        "features": ["giant bird of prey", "feathered wings", "crest", "seized elephant", "giant egg", "nest of tree trunks"],
        "pose": "landed on a crag over a seized elephant, wings raised, screaming"}
INFO = {}


class Feather(Prim):
    """A vane from the quill p along d (length L, half width w, thickness 2 t), facing n. `bend` curves it along n and
    `sweep` sideways, both as a fraction of the length reached at the tip; `point` 0 is a round tip, 1 a lance."""

    def __init__(self, p, d, n, L, w, t, bend=0.0, sweep=0.0, point=0.0, barbs=0.0):
        self.p, self.f = np.asarray(p, float), _n(np.asarray(d, float))
        self.nn = _n(np.asarray(n, float) - self.f * float(np.dot(n, self.f)))
        self.s = np.cross(self.f, self.nn)
        self.L, self.w, self.t, self.bend, self.sweep, self.point, self.barbs = L, w, t, bend, sweep, point, barbs

    def bbox(self):
        u = np.linspace(0, 1, 9)[:, None]
        q = self.p + self.f * u * self.L + (self.nn * self.bend + self.s * self.sweep) * u * u * self.L
        e = self.w + self.t + 0.25
        return q.min(0) - e, q.max(0) + e

    def __call__(self, X, Y, Z):
        x, y, z = X - self.p[0], Y - self.p[1], Z - self.p[2]
        a, b, c = (x * v[0] + y * v[1] + z * v[2] for v in (self.f, self.s, self.nn))
        u = np.clip(a / self.L, 0, 1)
        b = np.abs(b - self.sweep * u * u * self.L)
        c = np.abs(c - self.bend * u * u * self.L)
        m = 0.72 - 0.4 * self.point  # where the vane starts to narrow
        tip = np.sqrt(np.clip(1 - (np.clip(u - m, 0, 1) / (1 - m)) ** 2, 0, 1))
        hw = self.w * (0.55 + 0.45 * np.clip(u / 0.4, 0, 1)) * tip ** (1 + 0.8 * self.point)
        edge = np.maximum((b - hw) * 0.8, np.maximum(-a, a - self.L))
        th = self.t + 0.14 * np.exp(-(b / 0.24) ** 2)
        if self.barbs:
            th = th - self.barbs * (0.5 + 0.5 * np.sin(2 * math.pi * (a - 0.9 * b) / 0.62)) * np.clip((b - 0.2) / 0.2, 0, 1)
        return smax(edge, c - th, 0.12)


def _normal(f, q):
    e = f.h * 1.5
    return _n([float(f.sample([q + e * v])[0] - f.sample([q - e * v])[0]) for v in np.eye(3)])


def _ground(f, x, y, zmax):
    """Height of the topmost surface in the column at (x, y), below zmax."""
    i, j = (int(round((v - f.lo[k]) / f.h)) for k, v in ((0, x), (1, y)))
    top = int((zmax - f.lo[2]) / f.h)
    w = np.nonzero(f.d[i, j, :top] < 0)[0]
    return f.lo[2] + f.h * w[-1] if len(w) else f.lo[2] + 0.7


def _plumage(f, axis, rows, seed, t_max=8.5):
    """Shingles along a body axis. rows: (u along the axis, count, length, half width, point, lift)."""
    rng = np.random.default_rng(seed)
    A = np.asarray(axis, float)
    out, t = [], config.fdm_pick(0.3, 0.42)
    for r, (u, n, L, w, point, lift) in enumerate(rows):
        x = u * (len(A) - 1)
        i = min(int(x), len(A) - 2)
        c, ax = A[i] + (A[i + 1] - A[i]) * (x - i), _n(A[i + 1] - A[i])  # the axis runs head to tail
        e1 = _n(np.cross(ax, (1.0, 0, 0)))
        e2 = np.cross(ax, e1)
        for k in range(n):
            a = 2 * math.pi * (k + 0.5 * (r % 2) + rng.uniform(-0.12, 0.12)) / n
            q = f.surface_point(c, e1 * math.cos(a) + e2 * math.sin(a), t_max=t_max)
            if q is None:
                continue
            nr = _normal(f, q)
            d = _n(ax - nr * float(ax @ nr))
            j = rng.uniform(0.9, 1.12)
            out.append(Feather(q - nr * 0.05 - d * L * 0.2, d + nr * lift, nr, L * j, w, t, bend=-0.02, point=point))
    for p in out:
        f.add(p, k=0.1)


def _foot(f, ankle, yaw, reach, zmax):
    """Four knuckled toes from the ankle that follow the ground below them, each with a long hooked talon."""
    fp = config.fdm_pick
    ops = [("add", Sphere(ankle, 1.25), 0.4)]
    for deg, L in ((-38, 0.92), (0, 1.0), (38, 0.92), (180, 0.7)):
        d = rot_matrix(0, 0, yaw + deg) @ np.array([0, -1.0, 0])
        P = [np.array(ankle, float)]
        for q, up in ((0.45, 0.95), (0.8, 0.8), (1.0, 0.55)):
            p = ankle + d * reach * L * q
            g = max(_ground(f, p[0], p[1], zmax), ankle[2] - 3.4)
            P.append(np.array([p[0], p[1], min(g + up, ankle[2] + 0.2)]))
        for i, r in enumerate((0.85, 0.75, 0.7)):
            ops += [("add", Cone(P[i], P[i + 1], r, r * 0.88), 0.2), ("add", Sphere(P[i + 1] + [0, 0, 0.1], r * 1.08), 0.15)]
        e = P[-1]
        tal = spline([e - d * 0.2, e + d * 0.95 + [0, 0, 0.45], e + d * 1.8 - [0, 0, 0.15], e + d * 2.1 - [0, 0, 1.15]], 6)
        ops.append(("add", Tube(tal, np.linspace(0.62, _tip(fp(0.3, 0.45)), len(tal))), 0.06))
    return ops


def build():
    return rustmodel.build("roc", INFO)  # dnd-models/src/models/roc.rs


def measure_height(m):
    """Top of the skull, without the crest, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/roc.py",
#  "items": [
#   {"id": "detail:roc", "name": "Roc", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/roc.jpg", "hp": 248, "armor_class": 15, "challenge": 11.0, "stat_block": "Roc (SRD 5.1)", "engraved": "HP 248",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "coast", "desert", "grassland", "hills", "mountain", "water"],
#     "features": ["crest", "feathered wings", "giant bird of prey", "giant egg", "nest of tree trunks", "seized elephant"],
#     "pose": ["landed on a crag over a seized elephant, wings raised, screaming"],
#     "race": ["roc"],
#     "role": ["apex predator"],
#     "weapons": ["beak", "talons"]}}
#  ]}
# ///

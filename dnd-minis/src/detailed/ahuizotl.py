"""Ahuizotl, Medium, 25 mm base: the water-dog of Aztec lake lore, crouched at the lip of a spring with its jaws open
and the human hand at the end of its tail raised to snatch. It drags people under; the last one is still reaching up.

Body: lofted sections (`Loft`) with separate muscles, the chest low between raised shoulders and the haunches high. The coat
is wet: flat pointed locks (`_lock`) laid along the body, clumped into spines down the back. All five hands, its own
fore- and hind-hands, the big one on the tail and the drowned man's, come from one builder (`_hand`): jointed fingers
with knuckles and nails on a shaped palm.

Base: one height field (`_Shore`): a rocky bank falling into the spring, feathered out at the rim. On it a carved
block with the goggled face of Tlaloc, the rain god the creature serves; in the water the drowned man's arm, and a leaping
fish and a frog, which it uses as bait for fishermen (Florentine Codex, book 11).

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailed.canine import _n
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Ellipsoid, Prim

META = {"name": "Ahuizotl", "diam": 25.0, "size": "M", "height": 9.0, "color": (104, 120, 138)}
TAGS = {"category": "monster", "race": "ahuizotl", "creature_type": "monstrosity", "role": "lurker",
        "weapons": ["tail hand", "bite"], "gear": [], "armor": "none",
        "features": ["tail hand", "wet spiked fur", "pricked ears", "monkey hands", "lake edge", "drowned victim",
                     "tlaloc stone", "fish", "frog"],
        "pose": "crouched at the water's edge, jaws open, tail hand raised to snatch"}
INFO = {}


def build():
    return rustmodel.build("ahuizotl", INFO)  # dnd-models/src/models/ahuizotl.rs


# used by other Python models

def _curve(pts, n):
    """Catmull-Rom curve through the rows of pts (any number of columns), n samples."""
    p = np.asarray(pts, float)
    p = np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]])
    out = []
    for u in np.linspace(0, len(p) - 3 - 1e-9, n):
        i = int(u)
        t = u - i
        a, b, c, d = p[i:i + 4]
        out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3))
    return np.array(out)


class Loft(Prim):
    """Tube round a centreline with an egg-shaped section. rows: (x, y, z, half width, height above the line,
    depth below the line). blade: a flat section with round edges, half width = half thickness;
    strand: depth of the lengthwise strands on it, as a fraction of the thickness. `up` fixes which way 'above' points. The ends are closed by round caps."""

    def __init__(self, rows, up, n=14, cap=0.6, blade=False, strand=0.0):
        r = _curve(rows, n)
        self.c, self.r = r[:, :3], np.maximum(r[:, 3:], 0.05)
        T = np.gradient(self.c, axis=0)
        self.T = T / np.linalg.norm(T, axis=1)[:, None]
        if up is None:  # carry a frame along the line (round tubes)
            u, U = np.array([0.31, 0.2, 0.9]), []
            for t in self.T:
                u = _n(u - (u @ t) * t)
                U.append(u)
            U = np.array(U)
        else:
            U = np.broadcast_to(np.asarray(up, float), self.c.shape)
        U = U - np.sum(U * self.T, 1)[:, None] * self.T
        self.U = U / np.linalg.norm(U, axis=1)[:, None]
        self.S = np.cross(self.T, self.U)
        self.cap, self.blade, self.strand = cap, blade, strand

    def bbox(self):
        m = self.r.max(1)[:, None]
        return (self.c - m).min(0), (self.c + m).max(0)

    def at(self, t):
        """Interpolated (centre, tangent, up, side, radii) at t in 0..1."""
        q = np.clip(t, 0, 1) * (len(self.c) - 1)
        i = min(int(q), len(self.c) - 2)
        w = q - i
        return [A[i] * (1 - w) + A[i + 1] * w for A in (self.c, self.T, self.U, self.S, self.r)]

    def surf(self, t, ang, sx=1, out=0.0):
        """Surface point at t, `ang` degrees round from the top on the side whose x has the sign sx."""
        c, _T, U, S, r = self.at(t)
        a = math.radians(ang)
        if S[0] * sx < 0:
            S = -S
        v = r[1] if ang <= 90 else r[2]
        nrm = _n(S * math.sin(a) / r[0] + U * math.cos(a) / v)
        return c + S * math.sin(a) * r[0] + U * math.cos(a) * v + nrm * out

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        best = np.full(X.shape, 1e9, np.float32)
        P = [A.astype(np.float32) for A in (X, Y, Z)]
        T_ = np.zeros(X.shape, np.float32)
        for i in range(len(self.c) - 1):
            a, ba = self.c[i], self.c[i + 1] - self.c[i]
            t = np.clip(sum((P[k] - a[k]) * ba[k] for k in range(3)) / float(ba @ ba + 1e-12), 0, 1)
            d2 = sum((P[k] - a[k] - ba[k] * t) ** 2 for k in range(3))
            m = d2 < best
            best[m] = d2[m]
            T_[m] = i + t[m]
        i = np.minimum(T_.astype(int), len(self.c) - 2)
        w = T_ - i
        lerp = lambda A, k: (A[:, k].astype(np.float32)[i] * (1 - w) + A[:, k].astype(np.float32)[i + 1] * w)  # noqa: E731
        d = [P[k] - lerp(self.c, k) for k in range(3)]
        u = sum(d[k] * lerp(self.U, k) for k in range(3))
        s = sum(d[k] * lerp(self.S, k) for k in range(3))
        q = sum(d[k] * lerp(self.T, k) for k in range(3))
        ra = lerp(self.r, 0)
        rb = np.where(u > 0, lerp(self.r, 1), lerp(self.r, 2))
        if self.blade:
            th = ra * (1 + 0.4 * np.clip(1 - (u / rb) ** 2, 0, 1) + self.strand * np.cos(u * 2 * math.pi / 0.72) * np.clip(rb - 0.4, 0, 0.4) / 0.4)
            return np.sqrt(np.maximum(np.abs(u) - np.maximum(rb - ra, 0), 0) ** 2 + s ** 2 + q ** 2) - th
        rc = np.maximum(self.cap * np.minimum(ra, rb), 0.05)
        k0 = np.sqrt((s / ra) ** 2 + (u / rb) ** 2 + (q / rc) ** 2)
        k1 = np.sqrt((s / ra ** 2) ** 2 + (u / rb ** 2) ** 2 + (q / rc ** 2) ** 2) + 1e-6
        # on the axis k0 (k0 - 1) / k1 tends to 0: use the smaller radius there
        return np.where(k0 < 0.25, -0.75 * np.minimum(ra, rb), k0 * (k0 - 1.0) / k1)


def _cord(pts, rs):
    """One smooth round tube through pts (no beads at the joints)."""
    return Loft([(*p, a, a, a) for p, a in zip(pts, rs)], None, n=2 * len(pts), cap=1.0)


def _ell(a, b, ra, rb, k0=0.5):
    """Muscle belly between two points: an ellipsoid along a-b, ra wide and rb deep."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    w = _n(b - a)
    s = _n(np.array([1.0, 0, 0]) - w[0] * w)
    return Ellipsoid((a + b) / 2, (ra, rb, np.linalg.norm(b - a) * k0), np.stack([s, np.cross(w, s), w], 1))


def _lock(p0, d0, L, w, side, bend, t=0.34, n=11, wob=0.1):
    """A lock of hair: a flat blade from p0 leaving along d0 and falling toward `bend`, L long, w its half width
    near the root. `side` is the direction it is broad in."""
    p0, d0, bend, side = np.asarray(p0, float), _n(d0), _n(bend), _n(side)
    t = max(t, config.fdm_pick(0.32, 0.5))
    tip = config.fdm_pick(0.29, 0.48)
    rows = []
    for u in np.linspace(0, 1, 8):
        p = p0 + L * (d0 * (u - 0.45 * u * u) + bend * 0.6 * u * u) + side * L * wob * math.sin(2 * math.pi * u * 0.95)
        prof = (0.75 + 0.75 * u) if u < 0.35 else (1 - ((u - 0.35) / 0.65) ** 1.5)
        hw = max(tip, w * prof)
        rows.append((*p, max(tip, t * (1 - 0.45 * u * u)), hw, hw))
    return Loft(rows, side, n=n, blade=True, strand=config.fdm_pick(0.17, 0.0))


def measure_height(m):
    """Crown of the head above the base top (ears and tail hand excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ahuizotl.py",
#  "items": [
#   {"id": "detail:ahuizotl", "name": "Ahuizotl", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 9.0, "preview": "dnd-minis/previews/detail/ahuizotl.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["water"],
#     "features": ["drowned victim", "fish", "frog", "lake edge", "monkey hands", "pricked ears", "tail hand", "tlaloc stone", "wet spiked fur"],
#     "origin": ["latin american"],
#     "pose": ["crouched at the water's edge, jaws open, tail hand raised to snatch"],
#     "race": ["ahuizotl"],
#     "region": ["aztec"],
#     "role": ["lurker"],
#     "weapons": ["bite", "tail hand"]}}
#  ]}
# ///

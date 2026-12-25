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
from scipy.ndimage import label

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Prim, Sphere, rot_matrix, smax
from detailed.canine import _n, _smoothstep

META = {"name": "Ahuizotl", "diam": 25.0, "size": "M", "height": 9.0, "color": (104, 120, 138)}
TAGS = {"category": "monster", "race": "ahuizotl", "creature_type": "monstrosity", "role": "lurker",
        "weapons": ["tail hand", "bite"], "gear": [], "armor": "none",
        "features": ["tail hand", "wet spiked fur", "pricked ears", "monkey hands", "lake edge", "drowned victim",
                     "tlaloc stone", "fish", "frog"],
        "pose": "crouched at the water's edge, jaws open, tail hand raised to snatch"}
HEAD_TOP = None
WATER = 0.6  # spring level above the base top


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



def _hand(f, wrist, fwd, back, s, thumb, curl, splay=1.0, rmin=0.3, nails=True):
    """A hand from the wrist along fwd, its back toward `back`. thumb: +1 or -1, the side (fwd x back) it is on. curl: bend
    in degrees at the three joints. Returns the finger tips."""
    fwd = _n(fwd)
    back = _n(np.asarray(back, float) - fwd * (np.asarray(back, float) @ fwd))
    side = np.cross(fwd, back) * thumb
    M = np.stack([side, fwd, back], 1)
    P = lambda a, b, c: wrist + s * (M @ np.array([a, b, c], float))  # noqa: E731
    r0 = max(0.46 * s, rmin)
    f.add(Loft([(*P(0, -0.5, 0), 0.72 * s, 0.6 * s, 0.6 * s), (*P(0, 0.6, 0.05), 1.0 * s, 0.6 * s, 0.6 * s), (*P(0, 1.9, 0.12), 1.55 * s, 0.6 * s, 0.6 * s),
                (*P(0, 2.7, 0.05), 1.6 * s, 0.52 * s, 0.55 * s)], back, n=10), k=0.3 * s)
    f.add(Ellipsoid(P(0.95, 0.95, -0.4), (0.6 * s, 1.05 * s, 0.5 * s), M), k=0.3 * s)  # ball of the thumb
    f.add(Ellipsoid(P(-0.95, 1.2, -0.38), (0.5 * s, 1.1 * s, 0.42 * s), M), k=0.3 * s)  # heel of the hand
    tips = []
    fingers = [(1.2, 2.75, 14, (1.5, 1.15, 0.95), 0), (0.42, 3.0, 4, (1.7, 1.3, 1.0), 0), (-0.4, 2.9, -7, (1.55, 1.2, 0.95), 4), (-1.18, 2.55, -19, (1.2, 0.95, 0.85), 8)]
    for i, (x, y, sp, ln, ex) in enumerate(fingers + [(1.15, 0.9, 52, (1.35, 1.15, 0.95), -8)]):
        th = i == 4
        p = P(x, y, 0.1 if not th else -0.15)
        a = math.radians(sp * splay if not th else sp)
        d = _n(M @ np.array([math.sin(a), math.cos(a), -0.35 if th else 0.0]))
        up = _n(back - d * (back @ d))
        if th:
            up = _n(up * 0.6 + _n(np.cross(d, up)) * (0.8 if np.cross(d, up) @ side > 0 else -0.8))
        q, pts = 0.0, [p]
        for c, l in zip(curl, ln):
            q += math.radians((c if not th else 0.5 * c) + ex)
            w = d * math.cos(q) - up * math.sin(q)
            pts.append(pts[-1] + w * l * s)
        nr = up * math.cos(q) + d * math.sin(q)
        r = r0 * (1.1 if th else 1.0)
        for j in range(3):
            f.add(Cone(pts[j], pts[j + 1], r * (1 - 0.07 * j), r * (0.93 - 0.07 * j)), k=0.12 * s)
        if not th:
            f.add(Cone(P(x * 0.55, 0.9, 0.42), pts[0] + up * 0.1 * s, 0.2 * s, 0.3 * s), k=0.22 * s)  # tendon
        for j, b in ((0, 1.06), (1, 0.98), (2, 0.9)):  # knuckles
            f.add(Sphere(pts[j] + up * 0.05 * s, r * b), k=0.3 * s)
        if nails and s > 0.75:
            v = _n(pts[3] - pts[2])
            c = pts[3] - v * 0.1 * s + nr * r * 0.8
            R = np.stack([np.cross(v, nr), v, nr], 1)
            f.sub(Ellipsoid(c - v * 0.05 * s, (0.4 * s, 0.56 * s, 0.24 * s), R), k=0.05)
            f.add(Ellipsoid(c + v * 0.12 * s - nr * 0.08 * s, (0.27 * s, 0.55 * s, 0.2 * s), R), k=0.03)
        tips.append(pts[3])
    return tips


class _Shore:
    """Rocky bank and spring as a height field above the base top. pads: (x, y, radius) discs kept level."""

    def __init__(self, R_top, seed, pads):
        self.R, self.pads = R_top - 0.2, pads
        self.n1, self.n2, self.n3 = Noise2(3.4, seed), Noise2(1.1, seed + 1), Noise2(0.5, seed + 2)
        self.rings = ((8.0, -4.9, 1.5), (8.2, 1.6, 1.1), (-6.9, -7.0, 1.6))

    def bank(self, x, y):
        """1 at the water line, less on the bank."""
        dx, dy = x + 2.0, y - 2.6
        return np.sqrt((dx / np.where(dx > 0, 7.0, 15.0)) ** 2 + (dy / np.where(dy > 0, 14.0, 8.7)) ** 2) + 0.05 * self.n1(1.6 * x, 1.6 * y)

    def top(self, x, y):
        q = self.bank(x, y)
        h = 2.15 + 0.35 * self.n1(x, y)
        ledge = 0.5
        h = 0.45 * h + 0.55 * ledge * (np.floor(h / ledge) + _smoothstep(0.55, 1.0, h / ledge % 1.0))  # worn strata
        h = h + 0.1 * self.n2(x, y) + 0.06 * self.n3(x, y) - 0.14 * np.exp(-(self.n1(2 * x + 9, 2 * y) / 0.1) ** 2)
        for px, py, pr in self.pads:
            w = _smoothstep(pr + 0.7, pr, np.hypot(x - px, y - py))
            h = h * (1 - w) + 2.15 * w
        h = 0.7 + (h - 0.7) * _smoothstep(self.R + 0.3, self.R - 2.6, np.hypot(x, y))  # bank worn down toward the rim
        wat = WATER + 0.13 * self.n1(0.9 * x + 5, 2.2 * y)
        for cx, cy, r0 in self.rings:
            s = np.hypot(x - cx, y - cy)
            wat = wat + 0.15 * np.cos(2 * np.pi * (s - r0) / 1.05) * np.exp(-((s - r0) / 1.7) ** 2)
        wat = wat + 0.22 * np.exp(-((q - 1.09) / 0.03) ** 2)  # lapping line along the shore
        w = _smoothstep(1.05, 0.93, q)
        h = h * w + wat * (1 - w)
        r = np.hypot(x, y)
        w = _smoothstep(self.R + 0.05, self.R - 1.5, r) ** 0.8
        return h * w - 0.15 * (1 - w)

    def at(self, x, y):
        return float(self.top(np.array([float(x)]), np.array([float(y)]))[0])


def _rock(c, rad, seed, n=15):
    """A broken stone: the convex shape cut by n random planes."""
    g = np.random.default_rng(seed)
    N = g.normal(size=(n, 3))
    N /= np.linalg.norm(N, axis=1)[:, None]
    D = g.uniform(0.72, 0.98, n)
    c, rad = np.asarray(c, float), np.asarray(rad, float)

    def fn(X, Y, Z):
        d = [(X - c[0]) / rad[0], (Y - c[1]) / rad[1], (Z - c[2]) / rad[2]]
        q = np.sqrt(d[0] ** 2 + d[1] ** 2 + d[2] ** 2) - 1.0
        for v, e in zip(N, D):
            q = smax(q, v[0] * d[0] + v[1] * d[1] + v[2] * d[2] - e, 0.1)
        return q * rad.min()
    return Func(fn, c - rad, c + rad)


def _head(f, L):
    """Head in the frame L (x its left, -y the muzzle): short and broad like an otter's, jaws wide open."""
    P, up = L.p, L.R[:, 2]
    row = lambda y, z, w, a, b: (*P((0, y, z)), w * L.s, a * L.s, b * L.s)  # noqa: E731
    f.add(Loft([row(1.3, -0.25, 1.1, 1.0, 1.2), row(0, 0, 1.62, 1.2, 1.25), row(-1.2, 0.02, 1.45, 1.02, 0.8), row(-2.2, -0.1, 1.02, 0.72, 0.52),
                row(-3.2, -0.12, 0.95, 0.66, 0.48), row(-3.85, -0.16, 0.72, 0.52, 0.4)], up, n=20), k=0.5)
    jaw = [row(0.1, -1.1, 1.25, 0.5, 0.7), row(-1.0, -1.75, 1.0, 0.3, 0.55), row(-2.1, -2.35, 0.82, 0.27, 0.45), row(-2.95, -2.7, 0.62, 0.27, 0.42)]
    f.add(Loft(jaw, up, n=16), k=0.25)
    for sx in (-1, 1):
        f.add(L.ell((sx * 1.15, -0.35, -0.75), (0.6, 0.95, 1.0)), k=0.4)  # jaw muscle
        f.add(L.ell((sx * 0.5, -3.35, -0.26), (0.55, 0.72, 0.5)), k=0.2)  # whisker pad
    # mouth: hollow between the jaws, lips, gums and teeth
    f.sub(Loft([row(-0.75, -0.95, 0.72, 0.3, 0.35), row(-1.9, -1.25, 0.75, 0.5, 0.55), row(-3.2, -1.5, 0.75, 0.75, 0.75), row(-4.6, -1.75, 0.8, 0.9, 0.9)], up, n=14), k=0.12)
    t0, t1 = config.fdm_pick((0.25, 0.35), (0.42, 0.5))  # tooth tip and root
    f.add(Loft([row(-0.9, -1.55, 0.45, 0.25, 0.35), row(-2.0, -1.95, 0.5, 0.26, 0.4), row(-3.0, -2.25, 0.46, 0.26, 0.3), row(-3.75, -2.75, 0.42, 0.3, 0.3)], up, n=12), k=0.08)  # tongue
    for sx in (-1, 1):
        f.add(L.cone((sx * 0.55, -3.55, -0.45), (sx * 0.58, -3.6, -1.55), t1 + 0.03, t0), k=0.06)  # fangs
        f.add(L.cone((sx * 0.52, -2.85, -2.35), (sx * 0.58, -3.1, -1.5), t1, t0), k=0.06)
        for j in range(3):
            y = -2.75 + config.fdm_pick(0.6, 0.72) * j
            f.add(L.cone((sx * (0.76 + 0.06 * j), y, -0.45), (sx * (0.74 + 0.06 * j), y - 0.05, -0.98 + 0.06 * j), t1 - 0.02, t0), k=0.05)
            f.add(L.cone((sx * (0.66 + 0.09 * j), y + 0.45, -2.1 + 0.32 * j), (sx * (0.68 + 0.09 * j), y + 0.35, -1.6 + 0.3 * j), t1 - 0.02, t0), k=0.05)
        # snarl creases up the muzzle
        for j in range(2):
            f.sub(_cord([P((sx * 0.3, -2.5 + 0.55 * j, 0.68 + 0.1 * j)), P((sx * 0.72, -2.65 + 0.55 * j, 0.42 + 0.1 * j)), P((sx * 1.0, -2.45 + 0.5 * j, -0.05))], [0.09, 0.13, 0.08]), k=0.12)
        # eye under a heavy brow
        e = np.array([sx * 0.88, -1.5, 0.62])
        f.sub(L.ell(e + (sx * 0.1, -0.1, 0), (0.52, 0.58, 0.45)), k=0.2)
        f.add(L.sphere(e, 0.49), k=0.0)
        a = _n(np.array([sx * 0.62, -0.8, 0.25]))
        f.sub(L.sphere(e + a * 0.56, 0.19), k=0.05)
        f.add(_cord([P(e + q) for q in ((-sx * 0.42, -0.42, 0.12), (-sx * 0.05, -0.38, 0.42), (sx * 0.42, 0.0, 0.42), (sx * 0.5, 0.45, 0.1))], [0.17, 0.24, 0.24, 0.16]), k=0.1)
        f.add(_cord([P(e + q) for q in ((-sx * 0.38, -0.36, -0.28), (sx * 0.1, -0.3, -0.5), (sx * 0.5, 0.05, -0.36))], [0.13, 0.17, 0.13]), k=0.1)
        # small pointed ears, laid half back
        b, tip = np.array([sx * 1.1, 0.35, 0.75]), np.array([sx * 1.95, 1.2, 2.45])
        ax, op = _n(tip - b), _n(np.array([sx * 0.5, -1.0, 0.25]))
        op = _n(op - ax * (op @ ax))
        wd, ln = np.cross(ax, op), np.linalg.norm(tip - b)
        th = config.fdm_pick(0.35, 0.54)
        f.add(Loft([(*P(b + ax * ln * t), th * L.s, w * L.s, w * L.s) for t, w in ((-0.05, 0.7), (0.3, 0.85), (0.6, 0.62), (1.0, max(th, 0.3)))], L.R @ wd, n=12, blade=True), k=0.15)
        f.sub(Loft([(*P(b + ax * ln * t + op * (th + 0.27)), 0.26, w, w) for t, w in ((0.12, 0.42), (0.4, 0.45), (0.8, 0.27))], L.R @ wd, n=8, blade=True), k=0.1)
        # wet coat on the crown and cheeks, clumped into a ruff behind the jaw
        for q, d, l, w in (((0.35, -0.75, 1.02), (0.1, 1, 0.3), 1.5, 0.4), ((0.55, 0.2, 1.0), (0.2, 1, 0.3), 1.6, 0.42), ((1.45, -0.55, 0.05), (0.3, 1, -0.1), 1.5, 0.4),
                           ((1.5, 0.1, -0.35), (0.35, 1, -0.3), 1.6, 0.42), ((1.55, -0.5, -0.65), (0.3, 1, -0.5), 1.5, 0.4), ((1.35, -0.2, -1.2), (0.25, 1, -0.7), 1.5, 0.42),
                           ((1.05, -0.9, -1.75), (0.2, 1, -0.6), 1.3, 0.36), ((0.4, -0.6, -2.0), (0.1, 1, -0.5), 1.4, 0.4)):
            q, d = P((sx * q[0], q[1], q[2])), L.R @ _n((sx * d[0], d[1], d[2]))
            o = _n(q - P((0, -0.2, -0.3)))
            f.add(_lock(q - o * 0.1, d, l, w, np.cross(d, o), d - 0.15 * o, t=0.25, n=7, wob=0.05 * sx), k=0.1)
    f.add(L.ell((0, -4.0, 0.14), (0.5, 0.36, 0.34)), k=0.06)  # nose
    for sx in (-1, 1):
        f.sub(L.sphere((sx * 0.26, -4.32, 0.1), 0.14), k=0.05)
    f.sub(L.cone((0, -4.45, -0.1), (0, -4.2, -0.55), 0.1), k=0.05)


def _tlaloc(f, V, x, y, z, turn):
    """A carved block leaning on the bank: the goggles, curled lip and long teeth of the rain god."""
    M = rot_matrix(7, 5, turn)
    L = Local(V(x, y, z), M)
    n1, n2 = Noise3(1.6, 71), Noise3(0.5, 72)
    b = Box(L.c, (2.3, 1.35, 2.75), 0.3, M)

    def fn(X, Y, Z):
        d = [X - L.c[0], Y - L.c[1], Z - L.c[2]]
        u, v, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        q = np.maximum(b(X, Y, Z), (u * 0.75 + w - 3.35 + 0.35 * n1(X, Y, Z)) * 0.75)  # one corner broken off
        q = q + 0.07 * n1(X, Y, Z) + 0.04 * n2(X, Y, Z)
        return q
    f.add(Func(fn, L.c - 3.9, L.c + 3.9), k=0.15)
    for sx, sz in ((-1, 1), (1, -1)):  # back: a pair of interlocked step-frets
        path = ((1.7, -1.9), (1.7, 1.5), (0.55, 1.5), (0.55, 0.1), (1.1, 0.1), (1.1, 0.75))
        path = [L.p((sx * (u - 0.05), 1.4, sz * w - 0.15)) for u, w in path]
        for p, q in zip(path[:-1], path[1:]):
            f.sub(Cone(p, q, 0.24), k=0.04)
    y0 = -1.35
    rg = config.fdm_pick(0.23, 0.34)
    for sx in (-1, 1):
        c = np.array([sx * 0.98, y0, 0.95])
        f.add(_cord([L.p(c + (0.68 * math.cos(q), 0, 0.68 * math.sin(q))) for q in np.linspace(0, 2 * math.pi, 15)], [rg] * 15), k=0.08)
        f.add(L.sphere(c + (0, 0.1, 0), 0.32), k=0.05)
        f.add(_cord([L.p((sx * q[0], y0, q[1])) for q in ((0.0, -0.2), (0.8, -0.25), (1.5, -0.45), (1.75, -0.95), (1.4, -1.2), (1.15, -0.9))], [rg * 1.1] * 5 + [rg]), k=0.1)
        for a, l in ((0.32, 1.35), (0.85, 0.95)):
            f.add(L.cone((sx * a, y0, -0.5), (sx * a, y0, -0.5 - l), 0.27, 0.2), k=0.05)
    f.add(L.cone((0, y0 - 0.05, 0.75), (0, y0 - 0.1, 0.0), 0.24, 0.34), k=0.1)
    f.add(L.box((0, y0 + 0.05, 2.05), (1.75, 0.22, 0.24), 0.1), k=0.08)


def _fish(f, V, x, y):
    """A fish leaping clear, joined to the water by its splash."""
    C = [V(x + 0.2, y + 1.3, 0.9), V(x, y + 0.7, 2.6), V(x - 0.1, y - 0.5, 4.0), V(x - 0.2, y - 2.0, 4.5), V(x - 0.25, y - 3.1, 4.1)]
    B = Loft([(*C[0], 0.5, 0.52, 0.52), (*C[1], 0.55, 0.75, 0.75), (*C[2], 0.72, 1.0, 1.05), (*C[3], 0.68, 0.85, 0.9), (*C[4], 0.48, 0.48, 0.48)], (0, 0.75, 0.66), n=20)
    f.add(B, k=0.1)
    for sx in (-1, 1):
        f.add(Sphere(B.surf(0.86, 62, sx, -0.1), 0.24), k=0.03)
        f.sub(_cord([B.surf(0.72 - 0.05 * math.sin(math.radians(a)), a, sx, 0.02) for a in (35, 65, 95, 125, 150)], [0.09, 0.13, 0.14, 0.13, 0.09]), k=0.05)  # gill
        for t in (0.25, 0.36, 0.47, 0.58):
            for a in (45, 80, 115):
                f.sub(_cord([B.surf(t - 0.025, a - 16, sx, 0.04), B.surf(t + 0.03, a, sx, 0.04), B.surf(t - 0.025, a + 16, sx, 0.04)], [0.08, 0.12, 0.08]), k=0.04)
        o = B.surf(0.66, 120, sx, -0.15)
        f.add(_lock(o, (sx * 0.8, 0.8, -0.35), 1.5, 0.5, (0, 0.4, 1.0), (sx * 0.4, 1.0, -0.4), t=0.28, n=7, wob=0), k=0.08)
    o = B.surf(0.55, 0, 1, -0.2)
    f.add(_lock(o, (0, 0.6, 1.0), 1.5, 0.75, (0, 1.0, -0.7), (0, 1.0, 0.3), t=0.28, n=7, wob=0), k=0.1)  # back fin
    for sg, r in ((-1, 1.5), (1, 1.5)):  # tail fin just leaving the water
        f.add(_lock(C[0] + (0, -0.1, 0.4), (sg * 0.55, 0.4, -0.6), r + 0.3, 0.55, (0.6, 0, sg * 0.5), (sg * 0.7, 0.4, -0.7), t=0.3, n=7, wob=0), k=0.12)
    for i in range(7):  # splash
        a = 2 * math.pi * i / 7 + 0.3
        d = np.array([math.cos(a), math.sin(a), 0])
        f.add(_lock(C[0] + d * 0.55 - (0, 0, 0.5), d * 0.45 + (0, 0, 1.0), 1.5 + 0.4 * (i % 2), 0.42, (-d[1], d[0], 0), d * 1.2 + (0, 0, 0.1), t=0.3, n=7, wob=0), k=0.15)


def _frog(f, L):
    """A frog squatting in the frame L, facing -y."""
    r = config.fdm_pick(0.32, 0.5)
    f.add(L.ell((0, 0.2, 0.75), (0.95, 1.25, 0.72), rot_matrix(-24, 0, 0)), k=0.1)
    f.add(L.ell((0, -0.95, 1.2), (0.85, 0.75, 0.5), rot_matrix(-6, 0, 0)), k=0.25)
    f.sub(_cord([L.p(q) for q in ((-0.86, -0.75, 1.08), (-0.6, -1.4, 1.08), (0, -1.72, 1.1), (0.6, -1.4, 1.08), (0.86, -0.75, 1.08))], [0.1] * 5), k=0.05)
    for sx in (-1, 1):
        f.add(L.sphere((sx * 0.52, -0.95, 1.62), 0.32), k=0.1)
        f.add(L.ell((sx * 0.95, 0.75, 0.5), (0.45, 0.85, 0.5), rot_matrix(25, 0, sx * 12)), k=0.1)
        f.add(L.cone((sx * 1.15, 1.0, 0.25), (sx * 1.35, -0.3, 0.2), r, r), k=0.08)
        f.add(L.cone((sx * 0.75, -0.6, 0.85), (sx * 1.0, -1.1, 0.2), r, r), k=0.08)
        for d in config.fdm_pick((-0.45, 0, 0.45), (0,)):
            f.add(L.cone((sx * 1.0, -1.1, 0.18), (sx * 1.0 + d, -1.6, 0.12), r, r), k=0.05)


def _drip(f, p, l=0.9):
    """A drop of water hanging from p."""
    f.add(Cone(p, p - np.array([0, 0, l]), 0.29, 0.29), k=0.1)
    f.add(Sphere(p - np.array([0, 0, l]), 0.36), k=0.12)


def build(seed=2131):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R, -R, H - 0.6), (R, R, H + 20.5), config.vox(config.fdm_pick(0.078, 0.082)))
    land = _Shore(R_top, seed, [(2.9, 3.4, 1.4), (-2.6, 4.0, 1.4)])
    f.add(Func(lambda X, Y, Z: (Z - H - land.top(X, Y)) * 0.75, (-R_top, -R_top, H - 0.6), (R_top, R_top, H + 3.6)), k=0.0)
    f.add(_rock(V(2.6, -4.9, 1.0), (2.3, 1.9, 1.35), 5), k=0.12)  # what its fore-hands grip
    f.add(_rock(V(-2.2, -5.6, 1.0), (2.3, 1.9, 1.35), 8), k=0.12)
    for x, y, z, r, s in ((5.1, 0.4, 0.9, 1.5, 1), (4.7, 4.8, 1.2, 1.4, 2), (-6.4, -3.2, 1.3, 1.5, 3), (0.2, -7.0, 0.5, 0.9, 4), (4.9, -2.4, 0.6, 0.9, 6), (2.8, 9.0, 0.9, 1.3, 9), (-9.3, -1.6, 0.9, 1.1, 11)):
        f.add(_rock(V(x, y, z), (r, r * 0.85, r * 0.75), s), k=0.1)

    # ---- trunk: haunches high, chest sunk between the shoulders, neck stretched out over the water
    barrel = Loft([(*V(0.5, 6.9, 6.6), 1.0, 1.0, 1.1), (*V(0.5, 5.3, 7.0), 2.0, 1.8, 2.2), (*V(0.25, 2.8, 6.8), 1.9, 1.7, 2.2), (*V(0, 0.4, 6.1), 2.05, 1.7, 2.3),
                   (*V(0, -2.0, 5.6), 1.95, 1.7, 2.2), (*V(0, -3.6, 5.6), 1.4, 1.4, 1.7)], (0, 0, 1.0), n=26)
    f.add(barrel, k=0.0)
    neck = Loft([(*V(0, -1.6, 5.9), 1.5, 1.5, 1.8), (*V(0.1, -3.6, 6.3), 1.45, 1.4, 1.65), (*V(0.35, -5.4, 7.2), 1.4, 1.25, 1.35)], (0, 0.2, 1.0), n=16)
    f.add(neck, k=0.8)
    legs = {}
    for sx in (-1, 1):
        hip, kn = V(sx * 1.6 + 0.4, 4.7, 7.0), V(sx * 3.2 + 0.3, 1.8 + 0.4 * sx, 4.9)
        hk = V(sx * 2.8 + 0.2, 5.7 + 0.3 * sx, 3.5)
        an = V(sx * 2.9 + 0.2, 4.3 - 0.5 * sx, 2.65)
        f.add(_ell(hip + (0, 0.5, 0.4), kn, 1.45, 1.85, 0.62), k=0.6)
        f.add(Sphere(kn, 0.95), k=0.4)
        f.add(Cone(kn, hk, 0.95, 0.55), k=0.35)
        f.add(_ell(kn + (0, 0.5, 0), hk, 0.8, 1.05, 0.5), k=0.35)
        f.add(Sphere(hk, 0.62), k=0.2)
        f.add(Cone(hk, an, 0.55, 0.5), k=0.2)
        _hand(f, an, (sx * 0.2, -1.0, -0.12), (0, 0, 1.0), 0.6, sx * -1, (4, 14, 26), splay=1.6, rmin=config.fdm_pick(0.33, 0.47), nails=False)
        sh, el = V(sx * 1.75, -2.5, 6.3), V(sx * 3.3, -0.9, 4.6)
        wr = V(sx * 2.7, -4.0 - (0.5 if sx < 0 else 0), 2.75)
        f.add(_ell(V(sx * 1.0, -0.8, 7.5), sh + (0, 0, -0.4), 0.75, 1.3, 0.62), k=0.4)  # raised shoulder blade
        f.add(_ell(sh, el, 1.05, 1.25, 0.75), k=0.45)
        f.add(Sphere(el, 0.72), k=0.3)
        f.add(Cone(el, wr, 0.8, 0.52), k=0.3)
        f.add(_ell(el, el + (wr - el) * 0.65, 0.78, 0.95, 0.6), k=0.3)
        _hand(f, wr, (sx * 0.05, -1.0, -0.22), (0, -0.15, 1.0), 0.68, sx * -1, (6, 38, 38), splay=1.5, rmin=config.fdm_pick(0.33, 0.47), nails=False)
        legs[sx] = (hip, kn, hk, sh, el, wr)
    # ---- tail and its hand
    tl = Loft([(*V(0.5, 6.0, 7.3), 1.15, 1.15, 1.15), (*V(0.6, 7.6, 8.3), 1.0, 1.0, 1.0), (*V(0.4, 8.7, 10.7), 0.9, 0.9, 0.9), (*V(-0.3, 8.5, 13.8), 0.82, 0.82, 0.82),
               (*V(-0.9, 6.6, 16.4), 0.75, 0.75, 0.75), (*V(-0.7, 3.4, 17.2), 0.7, 0.7, 0.7), (*V(0.0, 1.0, 16.7), 0.72, 0.68, 0.68)], (1.0, 0, 0), n=34)
    f.add(tl, k=0.5)
    wr = V(0.15, 0.6, 16.55)
    tips = _hand(f, wr, (0.2, -1.0, -0.12), (0.0, -0.25, 1.0), 0.98, 1, (4, 40, 40), splay=1.45, rmin=config.fdm_pick(0.4, 0.53))

    # ---- wet coat: rows of pointed locks lying back along the body
    down = np.array([0, 0, -1.0])
    sleek = Field(f.lo, f.lo, f.h)  # the body before the coat
    sleek.n, sleek.d = f.n, f.d.copy()

    def coat(lf, rows, angs, L, w, lift, fall, back=-1.0, k=0.1):
        for i, t in enumerate(rows):
            for a in angs:
                for sx in (-1, 1):
                    a1 = a + (0.5 * (angs[1] - angs[0]) if i % 2 else 0) + rng.uniform(-4, 4)
                    c, T, U, S, r = lf.at(t)
                    p = lf.surf(t, min(a1, 170), sx, -0.16)
                    o = _n(p - c)
                    d = _n(back * T + o * lift + down * fall * 0.5 * math.sin(math.radians(a1)))
                    f.add(_lock(p, d, L * rng.uniform(0.8, 1.2), w * rng.uniform(0.85, 1.15), np.cross(d, o), _n(back * T + down * fall - o * 0.12), t=0.26, n=7, wob=0.06 * (1 if i % 2 else -1)), k=k)
    coat(barrel, np.linspace(0.93, 0.12, 13), np.arange(24, 160, 23), 1.9, 0.5, 0.18, 0.45)
    coat(neck, np.linspace(0.92, 0.2, 6), np.arange(24, 170, 27), 1.8, 0.48, 0.3, 0.5)
    for sx in (-1, 1):
        hip, kn, hk, sh, el, wr_ = legs[sx]
        for a, b, r0, r1, n, L in ((hip + (0, 0.5, 0.4), kn, 1.5, 0.95, 6, 1.7), (kn, hk, 0.9, 0.6, 5, 1.3), (sh, el, 1.15, 0.75, 4, 1.4), (el, wr_, 0.75, 0.5, 5, 1.2)):
            w = _n(b - a)
            u = _n(np.cross(w, (0, 0, 1.0)))
            v = np.cross(u, w)
            for i in range(n):
                t = (i + 0.4) / n
                for j in range(9):
                    q = 2 * math.pi * (j + 0.5 * (i % 2)) / 9
                    o = u * math.cos(q) + v * math.sin(q)
                    if o[0] * sx < -0.35:  # inside of the leg stays sleek
                        continue
                    r = r0 + (r1 - r0) * t
                    c = a + (b - a) * t
                    p = sleek.surface_point(c, o, 2.6)
                    p = c + o * r if p is None else p
                    d = _n(w + o * 0.2 + down * 0.15)
                    f.add(_lock(p - o * 0.12, d, L * rng.uniform(0.8, 1.2), 0.42, np.cross(d, o), _n(w + down * 0.5 - 0.1 * o), t=0.25, n=6, wob=0.05), k=0.1)
    for i, t in enumerate(np.linspace(0.06, 0.86, 21)):  # tail
        c, T, U, S, r = tl.at(t)
        for j in range(6):
            q = 2 * math.pi * (j + 0.5 * (i % 2)) / 6
            o = U * math.cos(q) + S * math.sin(q)
            d = _n(T + o * 0.28)
            f.add(_lock(c + o * (r[0] - 0.12), d, 1.6 * rng.uniform(0.85, 1.2), 0.42, np.cross(d, o), _n(T + down * 0.25 + o * 0.05), t=0.27, n=6, wob=0.05), k=0.1)
    # spines: the wet clumps standing along the back and up the tail root
    for lf, ts, L0 in ((neck, np.linspace(0.85, 0.25, 4), 2.0), (barrel, np.linspace(0.78, 0.12, 9), 2.5), (tl, np.linspace(0.12, 0.4, 5), 1.7)):
        for i, t in enumerate(ts):
            c, T, U, S, r = lf.at(t)
            bk = T if lf is tl else -T
            O = np.array([0, 1.0, 0.2]) if lf is tl else U
            O = _n(O - T * (O @ T))
            for off in ((0,) if i % 2 else (-0.75, 0.75)):
                S1 = np.cross(T, O)
                o = _n(O + S1 * off * 0.7)
                f.add(_lock(c + o * (r[1] - 0.3), _n(bk * 0.65 + o), L0 * rng.uniform(0.85, 1.15), 0.62, bk, _n(bk * 1.1 + o * 0.35), t=0.36, n=8, wob=0.0), k=0.18)

    # ---- the shore's company
    _tlaloc(f, V, -6.2, 6.0, land.at(-6.2, 6.0) + 2.2, 24)
    ax, ay = 8.0, -4.9  # the drowned man's arm
    w0, w1 = V(ax + 0.6, ay - 0.5, -0.3), V(ax - 0.1, ay + 0.1, 3.9)
    f.add(Cone(w0, w1, 0.95, 0.66), k=0.35)
    f.add(_ell(w0 + (0, 0, 0.4), w0 + (w1 - w0) * 0.75, 0.98, 1.02, 0.6), k=0.3)
    M = _n(w1 - w0)
    for t in (0.74, 0.86):  # bead bracelet
        c, u = w0 + (w1 - w0) * t, _n(np.cross(M, (0, 1.0, 0)))
        v = np.cross(M, u)
        for j in range(9):
            q = 2 * math.pi * j / 9
            f.add(Sphere(c + (u * math.cos(q) + v * math.sin(q)) * 0.76, 0.29), k=0.04)
    _hand(f, w1, (-0.28, 0.12, 1.0), (0.75, -0.65, 0), 0.72, -1, (-6, 26, 30), splay=1.7, rmin=config.fdm_pick(0.31, 0.45), nails=False)
    _fish(f, V, 8.0, 2.2)
    f.add(_rock(V(-6.9, -7.0, 0.7), (1.7, 1.5, 0.75), 21), k=0.12)
    _frog(f, Local(V(-6.9, -6.9, 1.25), rot_matrix(0, 0, 25), 0.95))
    # reeds
    for x, y, h, lean in ((6.1, 7.1, 8.6, 0.2), (7.3, 6.1, 6.6, 0.3), (5.1, 8.1, 7.2, 0.0)):
        a, b = V(x, y, 0.2), V(x + lean, y + 0.4, h)
        f.add(Cone(a, b, config.fdm_pick(0.45, 0.58), config.fdm_pick(0.45, 0.55)), k=0.1)
        d = _n(b - a)
        f.add(Cone(b - d * 2.2, b - d * 0.5, 0.72, 0.66), k=0.05)
    for i in range(9):
        q = 2.4 * i
        o = np.array([math.cos(q), math.sin(q), 0])
        p = V(6.2, 7.0, 0.4) + o * (0.5 + 0.1 * i)
        o = o - np.array([0.65, 0.7, 0]) * max(0.0, 1.05 * (0.65 * o[0] + 0.7 * o[1]))  # lean in from the rim
        f.add(_lock(p, o * 0.25 + (0, 0, 1.0), rng.uniform(4.0, 6.2), 0.42, (-o[1], o[0], 0), o * 0.9 + (0, 0, 0.6), t=config.fdm_pick(0.35, 0.56), n=9, wob=0.02), k=0.08)

    HL = Local(V(0.55, -6.5, 7.35), rot_matrix(0, 0, 14) @ rot_matrix(8, 0, 0) @ rot_matrix(0, 5, 0), 1.02)
    _head(f, HL)
    if not config.FDM:
        _drip(f, HL.p((0.1, -3.0, -3.0)), 0.7)
        _drip(f, tips[1] + (0, 0, -0.2), 0.8)
        _drip(f, tips[3] + (0, 0, -0.2), 0.6)

    f.d -= config.fdm_pick(0.0, 0.085)
    X, Y, Zg = f.grid()
    over = (f.d < 0) & (np.hypot(X, Y) > R - 0.25) & (Zg > H + 1.0)
    if over.any():
        print("ahuizotl: cut off at the base radius:", int(over.sum()), "voxels")
    f.d = np.maximum(f.d, np.maximum((H - 0.55) - Zg, np.where(Zg < H + 1.0, np.hypot(X, Y) - (R_top - 0.2), -9.0))).astype(np.float32)
    f.d = np.maximum(f.d, np.hypot(X, Y) - (R - 0.25)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    air, _ = label(np.pad(f.d >= 0, 1, constant_values=True))  # fill pockets of air sealed in under the locks
    f.d[(air[1:-1, 1:-1, 1:-1] != air[0, 0, 0]) & (f.d >= 0)] = -0.5 * f.h
    HEAD_TOP = float(HL.p((0, -0.2, 1.2))[2] - H)
    m = f.to_manifold()
    parts = sorted(m.decompose(), key=lambda p: -p.volume())
    if len(parts) > 1:
        print("ahuizotl: loose parts", [(round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in parts[1:]])
        m = parts[0]
    return bevel_base(D) + m.simplify(0.006)  # merge the flat facets; keeps within the Medium triangle range


def measure_height(m):
    """Crown of the head above the base top (ears and tail hand excluded)."""
    return HEAD_TOP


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

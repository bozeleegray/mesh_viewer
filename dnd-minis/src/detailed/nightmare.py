"""Nightmare, Large, 50 mm base: a gaunt fiend-horse launching into a charge off its hind legs, screaming, its
mane, tail and fetlocks streaming fire, over ground that splits and burns where its hooves strike.

A nightmare is a pegasus whose wings were torn off: two ragged stumps with the snapped bone showing stand
behind the withers, and charred flight feathers lie on the ground.

Body: lofted sections (`Loft`: a centreline with an egg-shaped cross-section) for the barrel, neck, head and
jaw, with separate muscles over the shoulder, forearm, haunch and gaskin. The ribs, the knuckled spine and the
hip bones are laid on the loft's own surface. The legs run joint by joint, with tendons behind the cannons.
Head: open jaws with incisors, fangs and cheek teeth, flared nostrils, a cheek ridge, laid-back ears and
burning eyes in sunken sockets.

Fire: every tongue is a flat, S-curved blade (`_tongue`) which swells near its root and tapers to a point. The
mane is three overlapping rows along the crest, the tail a rising plume, and each fetlock has a swept ring.
A burst of flame out of the main fissure rises to the folded forehoof.

Base: cooled crust plates with lava channels between them, tilted slabs, hoofprints and three burnt feathers.

Engraved HP 68 (SRD 5.1 Nightmare).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import label

from detailkit import config
from detailkit.bases import _voronoi_height, base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Prim, Sphere, rot_matrix
from detailed.canine import _n

META = {"name": "Nightmare", "diam": 50.0, "size": "L", "height": 38.0, "color": (112, 90, 88)}
TAGS = {"category": "monster", "race": "nightmare", "creature_type": "fiend", "role": "mount",
        "weapons": ["hooves", "fire"], "gear": [], "armor": "none",
        "features": ["fiery mane", "fiery tail", "burning hooves", "ember eyes", "fangs", "torn wing stumps", "horse"],
        "pose": "launching into a charge, screaming"}
HEAD_TOP = None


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
    depth below the line). blade: a flat section with round edges, half width = half thickness. `up` fixes which way 'above' points. The ends are closed by round caps."""

    def __init__(self, rows, up, n=14, cap=0.6, blade=False):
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
        self.cap, self.blade = cap, blade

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
            th = ra * (1 + 0.4 * np.clip(1 - (u / rb) ** 2, 0, 1))
            return np.sqrt(np.maximum(np.abs(u) - np.maximum(rb - ra, 0), 0) ** 2 + s ** 2 + q ** 2) - th
        rc = np.maximum(self.cap * np.minimum(ra, rb), 0.05)
        k0 = np.sqrt((s / ra) ** 2 + (u / rb) ** 2 + (q / rc) ** 2)
        k1 = np.sqrt((s / ra ** 2) ** 2 + (u / rb ** 2) ** 2 + (q / rc ** 2) ** 2) + 1e-6
        # on the axis k0 (k0 - 1) / k1 tends to 0: use the smaller radius there
        return np.where(k0 < 0.25, -0.75 * np.minimum(ra, rb), k0 * (k0 - 1.0) / k1)


def _tongue(p0, d0, L, w, side, bend, t=0.38, n=12, wob=0.12):
    """One tongue of flame: a flat blade from p0 leaving along d0 and curling toward `bend`, L long, w its
    half width near the root. `side` is the direction it is broad in."""
    p0, d0, bend, side = np.asarray(p0, float), _n(d0), _n(bend), _n(side)
    t = max(t, config.fdm_pick(0.34, 0.52))
    tip = config.fdm_pick(0.26, 0.56)
    rows = []
    for u in np.linspace(0, 1, 8):
        p = p0 + L * (d0 * (u - 0.45 * u * u) + bend * 0.6 * u * u) + side * L * wob * math.sin(2 * math.pi * u * 0.95)
        prof = (0.7 + 0.86 * u) if u < 0.35 else (1 - ((u - 0.35) / 0.65) ** 1.7)
        hw = max(tip, w * prof)
        th = max(tip, t * (1 - 0.35 * u))
        rows.append((*p, th, hw, hw))
    return Loft(rows, side, n=n, blade=True)


def _cord(pts, rs):
    """One smooth round tube through pts (no beads at the joints)."""
    return Loft([(*p, a, a, a) for p, a in zip(pts, rs)], None, n=2 * len(pts), cap=1.0)


def _ell(a, b, ra, rb, k0=0.5):
    """Muscle belly between two points: an ellipsoid along a-b, ra wide and rb deep."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    w = _n(b - a)
    s = _n(np.array([1.0, 0, 0]) - w[0] * w)
    return Ellipsoid((a + b) / 2, (ra, rb, np.linalg.norm(b - a) * k0), np.stack([s, np.cross(w, s), w], 1))


def _hoof(f, fet, toe, r=1.25, flat=False):
    """Pastern and hoof from the fetlock to the middle of the sole at `toe`. Returns the hoof axis."""
    ax = _n(toe - fet)
    f.add(Cone(fet, fet + (toe - fet) * 0.62, 0.92, 0.95), k=0.3)
    c = fet + (toe - fet) * 0.55
    n = np.array([0, 0, 1.0]) if flat else -ax  # normal of the flat sole
    L = float(np.linalg.norm(toe - c))

    def horn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        t = sum(d[i] * ax[i] for i in range(3))
        q = np.sqrt(np.maximum(sum(v * v for v in d) - t * t, 0))
        ring = 0.05 * np.sin(np.clip(t, 0, L) * 2 * math.pi / 0.62)
        sole = -((X - toe[0]) * n[0] + (Y - toe[1]) * n[1] + (Z - toe[2]) * n[2])
        frog = config.fdm_pick(0.45, 0.2) * np.clip(1 - q / (0.62 * r), 0, 1)  # hollow under the foot
        return np.maximum(np.maximum((q - r * (0.86 + 0.4 * t / L)) * 0.93 + ring, sole + frog), -t - 0.2)
    m = r * 1.6
    f.add(Func(horn, np.minimum(c, toe) - m, np.maximum(c, toe) + m), k=0.08)
    f.add(Ellipsoid(c + ax * 0.05, (r * 0.98,) * 3), k=0.12)  # coronet
    return ax


def _head(f, L):
    """Head in the frame L (x its left, -y toward the muzzle, z the forehead side)."""
    P = L.p
    up = L.R[:, 2]
    row = lambda y, z, w, a, b: (*P((0, y, z)), w * L.s, a * L.s, b * L.s)  # noqa: E731
    f.add(Loft([row(0.9, -0.5, 1.2, 1.3, 1.5), row(-1.0, 0, 1.7, 1.45, 1.6), row(-2.8, 0, 1.72, 1.35, 1.6),
                row(-5.0, 0, 1.28, 1.1, 1.15), row(-7.4, -0.1, 1.02, 0.92, 0.92), row(-9.0, -0.2, 1.06, 0.95, 0.9),
                row(-10.1, -0.4, 0.85, 0.7, 0.7)], up, n=16), k=0.8)
    # lower jaw, swung open about the hinge below the ear
    J = Local(P((0, -1.4, -1.3)), L.R @ rot_matrix(27, 0, 0), L.s)
    fat = config.fdm_pick(0.0, 0.2)
    jr = lambda y, z, w, a, b: (*J.p((0, y, z)), w * L.s + fat, a * L.s + fat, b * L.s + fat)  # noqa: E731
    f.add(Loft([jr(0.4, -0.3, 1.25, 1.0, 1.2), jr(-1.5, -0.55, 1.2, 0.85, 1.15), jr(-3.6, -0.35, 0.85, 0.55, 0.75),
                jr(-6.0, -0.2, 0.7, 0.48, 0.55), jr(-7.7, 0.0, 0.82, 0.5, 0.6)], J.R[:, 2], n=12), k=0.3)
    for sx in (-1, 1):
        f.add(L.ell((sx * 1.15, -1.3, -1.25), (0.72, 1.75, 1.6)), k=0.5)  # round cheek (masseter)
        f.add(L.cone((sx * 1.62, -2.3, -0.35), (sx * 1.08, -5.6, -0.42), 0.36, 0.26), k=0.25)  # facial crest
        f.sub(L.ell((sx * 1.55, -4.9, 0.42), (0.35, 1.5, 0.36)), k=0.3)  # hollow face above it
        f.sub(L.ell((sx * 1.2, -0.3, 1.35), (0.45, 0.75, 0.5)), k=0.3)  # sunken temple
        # sunken socket, burning eye, hard slanting brow
        f.sub(L.ell((sx * 1.8, -2.6, 0.55), (0.6, 0.95, 0.66)), k=0.12)
        f.add(L.sphere((sx * 1.36, -2.6, 0.55), 0.58), k=0.0)
        f.add(L.cone((sx * 1.32, -1.6, 1.12), (sx * 1.18, -3.7, 0.78), 0.42, 0.24), k=0.25)
        # flared nostril: a raised rim round a deep comma
        f.add(L.ell((sx * 0.85, -9.35, 0.12), (0.45, 0.85, 0.62)), k=0.3)
        f.sub(L.ell((sx * 1.3, -9.45, 0.15), (config.fdm_pick(0.6, 0.42), 0.44, 0.34), rot_matrix(-25, 0, 0)), k=0.08)
        # ears laid flat back
        a, b = np.array([sx * 0.95, 0.2, 1.2]), np.array([sx * 1.85, 3.1, 2.1])
        e = Local(P(a), L.R @ np.stack([_n(np.cross(b - a, (sx * 0.7, 0, 0.7))), _n(b - a), _n(np.cross(_n(np.cross(b - a, (sx * 0.7, 0, 0.7))), b - a))], 1), L.s)
        f.add(e.ell((0, 1.0, 0), (0.78, 1.45, 0.5)), k=0.2)
        f.add(e.cone((0, 1.3, 0), (0, 3.3, 0), 0.6, config.fdm_pick(0.26, 0.5)), k=0.2)
        # teeth: fangs top and bottom, cheek teeth in the corner of the mouth
        tr = config.fdm_pick(0.3, 0.5)
        f.add(L.cone((sx * 0.62, -8.5, -0.75), (sx * 0.68, -8.55, -2.2), 0.42, tr * 0.8), k=0.06)
        f.add(J.cone((sx * 0.58, -7.1, 0.3), (sx * 0.66, -7.2, 1.6), 0.4, tr * 0.8), k=0.06)
        if not config.FDM:
            for i in range(4):
                y = -4.4 - 0.72 * i
                f.add(L.cone((sx * 0.62, y, -0.75), (sx * 0.72, y, -1.42), 0.32, 0.27), k=0.03)
                f.add(J.cone((sx * 0.5, y + 1.1, 0.05), (sx * 0.52, y + 1.1, 0.5), 0.32, 0.27), k=0.03)
        if sx == 1:
            for x in (-0.3, 0.3):
                f.add(L.cone((x, -9.6, -0.75), (x, -9.7, -1.5), 0.32, 0.27), k=0.03)  # incisors
                f.add(J.cone((x, -8.0, 0.2), (x, -8.05, 0.95), 0.34, 0.3), k=0.03)
    f.add(Loft([jr(-1.5, 0.35, 0.5, 0.4, 0.5), jr(-4.0, 0.5, 0.5, 0.36, 0.4), jr(-6.2, 0.95, 0.42, 0.32, 0.36)],
               J.R[:, 2], n=6), k=0.1)  # tongue
    f.add(L.cone((0, -1.2, 1.35), (0, -6.8, 0.72), 0.36, 0.28), k=0.35)  # nasal ridge


def _feather(c, ang, L, w, H, tilt=0.0):
    """Charred flight feather lying at c on the ground, pointing along `ang` degrees."""
    a = math.radians(ang)
    ca, sa = math.cos(a), math.sin(a)

    def fn(X, Y, Z):
        dx, dy = X - c[0], Y - c[1]
        u = (dx * ca + dy * sa) / L  # 0 quill .. 1 tip
        v = -dx * sa + dy * ca - 0.10 * L * np.sin(np.pi * np.clip(u, 0, 1))
        t = np.clip((u - 0.18) / 0.82, 0, 1)
        hw = w * np.sqrt(np.clip(4 * t * (1 - t) ** 0.7, 0, 1.2)) * (1 - 0.3 * (np.abs(u - 0.62 - 0.04 * np.sign(v)) < 0.03) * (not config.FDM))
        z0 = H + config.fdm_pick(0.75, 0.55) + tilt * u * L
        barb = config.fdm_pick(0.09, 0.05) * np.sin((u * L - np.abs(v) * 0.9) * 2 * np.pi / 0.75) - config.fdm_pick(0.22, 0.1) * np.abs(v)
        vane = np.maximum(np.maximum(np.abs(v) - hw, Z - z0 - barb * (np.abs(v) > 0.25)), 0.0 - (Z - (H - 0.2)))
        shaft = np.maximum(np.sqrt(v ** 2 + (Z - z0) ** 2) - (config.fdm_pick(0.36, 0.55) - 0.12 * np.clip(u, 0, 1)), np.abs(u - 0.5) * L - 0.5 * L)
        return np.minimum(vane * 0.7, shaft)
    e = L + 1
    return Func(fn, (c[0] - e, c[1] - e, H - 0.3), (c[0] + e, c[1] + e, H + 1.6 + abs(tilt) * L))


def _ground(f, H, R_top, seed, prints, fissure):
    n1, n2 = Noise2(2.2, seed), Noise2(0.7, seed + 1)
    fx = np.array(fissure, float)

    def fn(X, Y, Z):
        x, y = X[:, :, :1], Y[:, :, :1]
        wx, wy = x + 0.8 * n1(x, y), y + 0.8 * n1(y + 9, x)
        crust = _voronoi_height(wx, wy, 7.2, seed + 3, joint=1.5, relief=1.0)
        d = np.full(x.shape, 1e9)
        for a, b in zip(fx[:-1], fx[1:]):  # main fissure: a jagged open crack with a raised lip
            ba = b[:2] - a[:2]
            t = np.clip(((x - a[0]) * ba[0] + (y - a[1]) * ba[1]) / (ba @ ba), 0, 1)
            d = np.minimum(d, np.hypot(x - a[0] - ba[0] * t, y - a[1] - ba[1] * t) - (a[2] + (b[2] - a[2]) * t))
        d = d + 0.35 * n1(y, x)
        crust = crust + 0.7 * np.exp(-(np.clip(d, 0, 9) / 1.1) ** 2)
        lava = 0.1 + 0.09 * np.sin(2.6 * wx + 1.3 * np.sin(1.7 * wy))
        k = np.clip(d / 0.7, 0, 1)
        hf = np.maximum(crust * k + 0.07 * n2(x, y) * (crust > 0.4), lava)
        for (px, py) in prints:  # hoofprints: horseshoe rims round a sunk sole
            q = np.hypot(x - px, y - py)
            hf = hf * np.clip((q - 0.6) / 1.4, 0.25, 1) + 0.45 * np.exp(-((q - 1.9) / 0.4) ** 2)
        for px, py in ((3.1, 6.6), (-3.1, 12.1)):  # the planted hooves stand on level crust
            w = np.clip((2.9 - np.hypot(x - px, y - py)) / 0.9, 0, 1)
            hf = hf * (1 - w) + 1.0 * w
        r = np.hypot(x, y)
        top = H - 0.15 + (hf + 0.15) * np.clip((R_top - 0.2 - r) / 1.0, 0, 1)
        return np.maximum((Z - top) * 0.75, r - (R_top - 0.2))
    f.add(Func(fn, (-R_top, -R_top, H - 0.6), (R_top, R_top, H + 2.4)), k=0.0)


def build(seed=1501):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.135, 0.14))
    rng = np.random.default_rng(seed)
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top, -24.6, H - 0.6), (R_top, 24.6, H + 48.0), h)

    # ---- barrel, pitched up into the leap; neck, arched and turned a little to its left
    dors = _n((0, 0.33, 1.0))
    barrel = Loft([(*V(0, 14.6, 18.6), 2.2, 2.3, 2.6), (*V(0, 11.6, 19.2), 3.7, 3.5, 3.6), (*V(0, 7.4, 19.6), 3.5, 3.0, 2.9),
                   (*V(0, 3.0, 20.6), 3.5, 2.9, 3.4), (*V(0, -1.6, 21.6), 3.8, 3.5, 4.5), (*V(0, -5.6, 22.4), 3.5, 4.4, 5.2),
                   (*V(0, -9.0, 22.6), 2.6, 3.4, 3.9)], dors, n=20)
    f.add(barrel, k=0.0)
    neck = Loft([(*V(0, -5.2, 24.0), 2.6, 3.8, 4.4), (*V(0.1, -8.6, 27.6), 2.1, 3.1, 3.7), (*V(0.6, -11.2, 31.6), 1.7, 2.6, 2.7),
                 (*V(1.2, -13.0, 35.0), 1.5, 2.2, 2.0), (*V(1.6, -14.6, 36.6), 1.4, 1.7, 1.6)], _n((0, 1.0, 0.9)), n=16)
    f.add(neck, k=1.6)
    # ---- legs. Joints: (x, y, z) above the ground
    q = lambda sx, *a: [V(sx * x, y, z) for x, y, z in a]  # noqa: E731
    hind = {1: q(1, (2.7, 11.6, 19.0), (3.7, 5.2, 14.4), (3.1, 11.6, 8.6), (3.0, 8.5, 3.6), (3.1, 6.8, 0.95)),
            -1: q(-1, (2.7, 11.8, 18.8), (3.7, 7.0, 13.2), (3.1, 15.2, 9.0), (3.0, 14.0, 3.6), (3.1, 12.3, 0.95))}
    fore = {1: q(1, (2.7, -9.2, 20.4), (3.0, -6.8, 17.2), (3.0, -15.0, 18.4), (2.9, -18.6, 13.8), (2.9, -20.9, 11.9)),
            -1: q(-1, (2.7, -9.2, 20.2), (3.0, -6.6, 16.8), (3.0, -13.8, 13.2), (2.9, -10.4, 8.6), (2.9, -7.7, 7.6))}
    fire = []  # fetlock, hoof axis, planted?
    for sx in (-1, 1):
        hip, st, ho, fe, to = hind[sx]
        f.add(_ell(hip + np.array([0, 1.6, 2.2]), st + np.array([0, 0.6, 0.6]), 2.1, 3.2, 0.62), k=0.9)  # thigh
        f.add(_ell(hip + np.array([0, 3.0, 0.6]), ho + (st - ho) * 0.55 + np.array([0, 1.2, 0]), 1.5, 1.7, 0.6), k=0.7)  # hamstring
        f.add(Sphere(st, 1.45), k=0.7)  # stifle
        f.add(Cone(st, ho, 1.5, 0.95), k=0.5)
        f.add(_ell(st + (ho - st) * 0.05 + np.array([sx * 0.25, 0.3, 0.2]), st + (ho - st) * 0.62, 1.3, 1.6, 0.6), k=0.5)  # gaskin
        f.add(Cone(ho + (st - ho) * 0.55 + np.array([0, 1.7, 0.6]), ho + np.array([0, 0.95, 0.75]), 0.5, 0.55), k=0.3)  # Achilles tendon
        f.add(Ellipsoid(ho, (0.95, 1.15, 1.2)), k=0.25)
        f.add(Sphere(ho + np.array([0, 0.95, 0.65]), 0.62), k=0.2)  # point of the hock
        f.add(Cone(ho, fe, 0.86, 0.76), k=0.3)
        bk = np.array([0, 0.62, -0.05])
        f.add(Cone(ho + bk, fe + bk * 0.8, 0.45, 0.45), k=0.12)  # flexor tendon
        f.add(Sphere(fe, 1.02), k=0.25)
        ax = _hoof(f, fe, to, 1.3, flat=True)
        fire.append((fe, ax, True))
        sh, el, kn, fe, to = fore[sx]
        f.add(_ell(barrel.surf(0.80, 28, sx, -0.9), sh, 1.15, 2.1, 0.58), k=0.7)  # shoulder blade
        f.add(_ell(sh + np.array([0, -0.4, 0.6]), el, 1.55, 1.9, 0.75), k=0.6)  # upper arm
        f.add(Ellipsoid(V(sx * 1.25, -9.7, 20.4), (1.5, 1.35, 3.0), rot_matrix(18, 0, 0)), k=0.9)  # breast
        f.add(Sphere(el + np.array([0, 0.5, 0.3]), 0.95), k=0.5)
        f.add(Cone(el, kn, 1.25, 0.88), k=0.5)
        f.add(_ell(el, el + (kn - el) * 0.62, 1.35, 1.6, 0.6), k=0.5)
        f.add(Ellipsoid(kn, (1.05, 1.1, 1.15)), k=0.25)
        f.add(Cone(kn, fe, 0.86, 0.76), k=0.25)
        w = _n(fe - kn)
        bk = _n(np.cross((1.0, 0, 0), w)) * (0.6 if np.cross((1.0, 0, 0), w)[1] > 0 else -0.6)
        f.add(Cone(kn + bk, fe + bk * 0.8, 0.45, 0.45), k=0.12)
        f.add(Sphere(fe, 1.02), k=0.25)
        fire.append((fe, _hoof(f, fe, to, 1.3), False))
    # ---- starved hide: ribs, hip bones, spine, neck tendons and a jugular vein
    for sx in (-1, 1):
        for j in range(7):
            t0 = 0.40 + 0.054 * j
            pts = [barrel.surf(t0 - 0.05 * math.sin(math.radians(a)) - 0.0005 * (a - 30), a, sx, 0.0) for a in range(32, 150, 13)]
            f.add(_cord(pts, [0.2 + 0.34 * math.sin(math.pi * (i + 1) / (len(pts) + 1)) for i in range(len(pts))]), k=0.3)
            if j < 6:  # hollow between this rib and the next
                pts = [barrel.surf(t0 + 0.027 - 0.05 * math.sin(math.radians(a)) - 0.0005 * (a - 30), a, sx, 0.12) for a in range(45, 135, 13)]
                f.sub(_cord(pts, [0.12 + 0.28 * math.sin(math.pi * (i + 1) / (len(pts) + 1)) for i in range(len(pts))]), k=0.3)
        p = barrel.surf(0.27, 48, sx, -0.2)
        f.add(_ell(p + np.array([0, -1.3, 0.4]), p + np.array([0, 1.7, -0.5]), 0.75, 0.9), k=0.5)  # hip bone
        f.sub(Ellipsoid(barrel.surf(0.385, 92, sx, 0.8), (1.1, 1.3, 1.7)), k=0.9)  # hollow flank
        pts = [neck.surf(t, 118 - 25 * t, sx, 0.02) for t in np.linspace(0.12, 0.88, 8)]
        f.add(_cord(pts, [0.45] * 8), k=0.5)  # neck muscle edge
        pts = [neck.surf(t, 150 - 10 * t, sx, 0.0) for t in np.linspace(0.2, 0.85, 7)]
        f.add(_cord(pts, [0.3] * 7), k=0.2)
        sh, el = fore[sx][0], fore[sx][1]
        a = barrel.surf(0.76, 40, sx, 0.1)
        X1 = lambda q, x: np.array([sx * x, q[1], q[2]])  # noqa: E731
        f.sub(_cord([a, X1(a * 0.5 + el * 0.5 + np.array([0, 1.0, 0]), 4.75), X1(el + np.array([0, 1.6, 1.6]), 4.5)], [0.35, 0.5, 0.35]), k=0.5)
        f.sub(_cord([X1(a + np.array([0, -2.4, -2.0]), 4.3), X1(sh + np.array([0, 1.6, 0.6]), 4.75), X1(el + np.array([0, -1.6, 1.7]), 4.75)], [0.3, 0.45, 0.3]), k=0.45)
    for t in np.linspace(0.12, 0.78, 13):
        f.add(Ellipsoid(barrel.surf(t, 0, 1, -0.2), (0.45, 0.6, 0.62)), k=0.35)  # knuckled spine
    # ---- torn wing stumps: a ragged collar of flesh round a snapped bone
    for sx in (-1, 1):
        c = barrel.surf(0.655, 38, sx, 0.0)
        o = _n(np.array([sx * 0.95, 0.5, 0.75]))
        e1 = _n(np.cross(o, (0, 1.0, 0)))
        e2 = np.cross(o, e1)
        f.add(Cone(c - o * 0.8, c + o * 1.3, 1.9, 1.25), k=0.8)
        for i in range(6):  # torn edge of the hide round the bone
            a = 2 * math.pi * (i + 0.3) / 6
            e = e1 * math.cos(a) + e2 * math.sin(a)
            f.add(_tongue(c + e * 1.05 + o * 0.5, o + e * 0.15, rng.uniform(1.5, 2.3), 0.85, np.cross(o, e), o + e * 0.5, wob=0.0), k=0.3)
        f.add(Cone(c, c + o * 3.0, 0.72, 0.62), k=0.1)
        f.add(Cone(c + o * 2.7 + e1 * 0.25, c + o * 4.3 + e1 * 0.4, 0.46, config.fdm_pick(0.28, 0.5)), k=0.05)  # splintered bone
    # ---- head
    hd = V(1.8, -15.4, 37.0)
    HL = Local(hd, rot_matrix(0, 0, 16) @ rot_matrix(47, 0, 0), 1.0)
    _head(f, HL)
    # hide grain
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.4
    P = [np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg)]
    f.d[band] += (0.035 * Noise3(0.6, seed)(*P) + 0.03 * Noise3(1.7, seed + 5)(*P)).astype(np.float32)

    # ---- fire
    back = np.array([0, 1.0, 0.25])
    for row, (x, n, sp) in enumerate(((0.0, 11, 0.0), (-0.75, 9, -0.42), (0.75, 9, 0.42))):
        for i, t in enumerate(np.linspace(0.05 if row else 0.0, 1.0, n)):
            c, T, U, S, r = neck.at(t)
            o = c + U * (r[1] - 0.35 - 0.35 * (row > 0)) + np.array([x, 0, 0])
            L = (8.6 if row == 0 else 6.6) * (0.75 + 0.45 * math.sin(math.pi * min(1, t + 0.12))) * rng.uniform(0.85, 1.15)
            d = _n(U * 0.9 + back * 0.8 + np.array([sp + rng.uniform(-0.1, 0.1), 0, 0]))
            b = _n(np.array([sp * 0.7, 0.55, 0.9 + rng.uniform(-0.25, 0.35)]))
            f.add(_tongue(o, d, L, rng.uniform(1.15, 1.5), T, b, wob=rng.uniform(0.07, 0.13) * (1 if i % 2 else -1)), k=0.22)
    for x, L in ((-0.6, 3.6), (0.1, 4.8), (0.7, 3.8)):  # forelock
        f.add(_tongue(HL.p((x, -0.3, 1.1)), HL.R @ np.array([x * 0.3, 0.25, 1.0]), L, 0.75, HL.R @ np.array([1.0, 0, 0]), (x * 0.3, 1.0, 0.5)), k=0.2)
    for sx in (-1, 1):  # fire trailing from the eyes
        f.add(_tongue(HL.p((sx * 1.62, -1.35, 0.95)), HL.R @ np.array([sx * 0.55, 0.9, 0.35]), 3.0, 0.45, HL.R @ np.array([0, 0.2, 1.0]),
                      (sx * 0.3, 0.8, 0.8)), k=0.1)
    # tail: a plume rising off the dock
    dock = V(0, 15.6, 20.2)
    tl = Loft([(*dock, 1.0, 1.0, 1.0), (*V(0.1, 18.0, 22.2), 0.95, 1.2, 1.2), (*V(0.4, 19.4, 25.6), 0.8, 1.3, 1.3), (*V(0.6, 19.6, 29.4), 0.6, 0.9, 0.9)],
              (0, 1.0, -0.3), n=10)
    f.add(Cone(V(0, 13.6, 20.4), dock, 1.4, 1.1), k=0.7)
    f.add(tl, k=0.4)
    for i in range(20):
        t = (i // 2) / 9.0
        c, T, U, S, r = tl.at(0.12 + 0.88 * t)
        sg = 1 if i % 2 else -1  # behind / in front of the plume's spine
        o = c + U * sg * r[1] * 0.45 + S * rng.uniform(-0.6, 0.6)
        sp = rng.uniform(-0.3, 0.3)
        d = _n(T + U * sg * (0.55 - 0.35 * t) + np.array([sp, 0, 0]))
        L = (5.0 + 4.2 * t) * rng.uniform(0.85, 1.15) * (1.0 if sg > 0 else 0.85)
        f.add(_tongue(o, d, L, rng.uniform(1.15, 1.55), U, (sp, -0.15 + 0.1 * sg, 1.0), wob=0.1 * (1 if i % 4 < 2 else -1)), k=0.22)
    # fetlocks: swept rings of flame
    for fe, ax, planted in fire:
        s1 = np.array([1.0, 0, 0])
        for i in range(7):
            a = 2 * math.pi * (i + 0.25) / 7
            e = s1 * math.cos(a) + _n(np.cross(ax, s1)) * math.sin(a)
            aft = e[1] > 0.2
            L = rng.uniform(4.0, 5.2) if aft else rng.uniform(2.2, 3.0)
            d = _n(e * 0.9 + np.array([0, 0.55, 0.45 if planted else 0.25]))
            f.add(_tongue(fe + ax * 0.75 + e * 0.75, d, L, 0.95, np.cross(d, e), (e[0] * 0.3, 0.55, 1.0), wob=0.09), k=0.15)
    # ---- ground, and the burst of fire from the fissure up to the folded forehoof
    fis = [(9.5, -19.0, 0.4), (4.0, -15.0, 1.0), (-1.5, -11.8, 1.5), (-4.5, -7.0, 1.6), (-9.0, -3.0, 1.0), (-13.5, 1.5, 0.7), (-20.0, 3.0, 0.3)]
    _ground(f, H, R_top, seed, [(12.0, -7.5), (7.6, 17.5)], fis)
    for i, (x, y, L, lean) in enumerate(((-2.9, -8.6, 9.6, 0.05), (-4.2, -7.0, 8.2, 0.15), (-1.7, -10.6, 8.0, -0.05), (-3.3, -9.9, 6.6, -0.1), (-5.6, -5.6, 6.2, 0.2),
                                          (0.3, -12.4, 6.4, -0.1), (-6.9, -4.6, 4.6, 0.1), (2.2, -13.8, 4.6, 0.0), (-8.6, -3.2, 3.6, 0.1), (4.2, -15.0, 3.2, 0.0),
                                          (-11.4, -0.6, 2.8, 0.1), (-2.4, -7.2, 6.0, 0.3))):
        tw = rng.uniform(-0.6, 0.6)
        f.add(_tongue(V(x, y, 0.0), (0.12 * (1 if i % 2 else -1), lean, 1.0), L, 1.05 + 0.09 * L, (math.cos(tw - 0.7), math.sin(tw - 0.7), 0),
                      (0.0, 0.35, 1.0), t=0.45, wob=0.1 * (1 if i % 2 else -1)), k=0.3)
    for c, a, L, w, tl_ in (((15.5, -4.0), 68, 9.5, 1.9, 0.03), ((10.6, -13.8), 150, 8.0, 1.6, 0.02), ((-13.0, 9.5), 118, 9.5, 1.9, 0.03)):
        f.add(_feather(c, a, L, w, H + config.fdm_pick(0.75, 0.6), config.fdm_pick(tl_, 0.0)), k=0.05)
    for _ in range(20):  # clinker
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(9, 22)
        s = rng.uniform(0.45, 1.0)
        f.add(Box(V(r * math.cos(a), r * math.sin(a), 0.75), (s, s * 0.75, s * 0.65), 0.12, rot_matrix(*rng.uniform(0, 90, 3))), k=0.08)
        f.add(Box(V(r * math.cos(a) + 0.5 * s, r * math.sin(a) - 0.3 * s, 0.7), (s * 0.7, s * 0.8, s * 0.6), 0.12, rot_matrix(*rng.uniform(0, 90, 3))), k=0.08)
    Xg, Yg, Zg = f.grid()
    f.d = np.maximum(f.d, np.maximum((H - 0.55) - Zg, np.where(Zg < H + 1.5, np.hypot(Xg, Yg) - (R_top - 0.2), -9.0))).astype(np.float32)
    f.d = np.maximum(f.d, np.hypot(Xg, Yg) - (R - 0.25)).astype(np.float32)
    # fill the air pockets left where flames and muscles overlap: air not joined to the outside
    air, _ = label(np.pad(f.d >= 0, 1, constant_values=True))
    f.d[(air[1:-1, 1:-1, 1:-1] != air[0, 0, 0]) & (f.d >= 0)] = -0.5 * h
    global HEAD_TOP
    HEAD_TOP = float(HL.p((0, -1.0, 1.45))[2] - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("nightmare: loose parts", [(round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in sorted(parts, key=lambda p: -p.volume())[1:]])
        m = max(parts, key=lambda p: p.volume())
    return bevel_base(D) + m


def measure_height(m):
    """Top of the skull above the base top (mane flames excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nightmare.py",
#  "items": [
#   {"id": "detail:nightmare", "name": "Nightmare", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 38.0, "preview": "dnd-minis/previews/detail/nightmare.jpg", "hp": 68, "armor_class": 13, "challenge": 3.0, "stat_block": "Nightmare (SRD 5.1)", "engraved": "HP 68",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["bludgeoning", "fire"],
#     "environment": ["abyss", "nine-hells", "shadowfell"],
#     "features": ["burning hooves", "ember eyes", "fangs", "fiery mane", "fiery tail", "horse", "torn wing stumps"],
#     "immunity": ["fire"],
#     "pose": ["launching into a charge, screaming"],
#     "race": ["nightmare"],
#     "role": ["mount"],
#     "weapons": ["fire", "hooves"]}}
#  ]}
# ///

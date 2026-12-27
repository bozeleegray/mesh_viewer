"""Animated Broom, Small (on a 25 mm base): a besom that was told to fetch water and never told to stop.

Detail pass, sculpted from scratch after Goethe's ballad "Der Zauberlehrling" (1797), in which the broom is given a head
and two legs and carries water until the house is flooded, and the apprentice, who has forgotten the word, splits it with
an axe and gets two brooms:
- Broom: striding down the cellar steps on two legs, into which its twigs have parted; a crooked ash handle with grain,
  knots and a scowl of knotholes in its burl; two arms of twisted twigs heave a stave bucket over and empty it.
- Hatchet: still stuck in the back of the handle, for all the good it did.
- The chip it struck off: a second, knee-high broom, already on its way down with a cup of water.
- Apprentice: a gnome up to his chest in the flood, one hand up against the water, looking for the word in the book.

Base: two worn stone steps running down into the flood, rings of ripples and a splash where the water lands, a mouse
in a floating bowl and a bobbing flask.

Sources: Small construct (animated object), habitat urban, as listed for the 2024 Monster Manual by aidedd.org.
The sculpt is original. No stat block in SRD 5.1 or SRD 5.2, so the base carries the name only.

Conventions: millimetres, z = 0 at the base top, the broom walks toward -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.loft import Loft, curve
from detailed.rusalka import _limb
from detailed.yokai_kit import A, axes, finish, merge, new_field, rod

META = {"name": "Animated Broom", "diam": 25.0, "size": "S", "height": 29.1, "color": (176, 146, 108)}
TAGS = {"category": "monster", "race": "animated broom", "creature_type": "construct", "role": "guardian",
        "weapons": ["broomstick"], "gear": ["bucket", "hatchet", "spellbook"], "armor": "none",
        "features": ["animated object", "twigs", "twig arms", "knothole face", "flood", "gnome apprentice", "second broom",
                     "mouse"],
        "pose": "striding down cellar steps, emptying a bucket over the sorcerer's apprentice"}
HEAD_TOP = None

WATER = 1.15
STEP1, STEP2 = 2.7, 5.0            # tops of the two steps
HIP = A(0.3, 3.9, 13.6)            # where the twigs are bound to the handle
FALL = A(-2.9, -8.0, WATER)        # where the water lands
GNOME = A(4.6, -5.2, WATER)


# ------------------------------------------------------------------ cellar
def _steps(g, seed):
    n1, n2 = Noise3(2.6, seed), Noise3(0.7, seed + 1)
    pick = config.fdm_pick

    def stone(y0, top, joints):
        def fn(X, Y, Z):
            wear = 0.28 * np.exp(-((X + 0.3) / 4.0) ** 2) * np.clip(1.6 - 0.4 * (Y - y0), 0, 1)  # hollowed by feet
            lump = 0.16 * n1(X, Y, Z) + pick(0.07, 0.03) * n2(X, Y, Z)
            d = smax(Z - top + wear + lump, y0 + 0.12 * n1(X, 3.0, Z) - Y + lump, 0.45)
            for x in joints:
                q = np.abs(X - x - 0.25 * n1(3.0, Y, Z))
                d = d + 0.3 * np.clip(1 - q / pick(0.2, 0.3), 0, 1)
            return d * 0.8
        return Func(fn, (-12.6, y0 - 0.6, -0.7), (12.6, 12.6, top + 0.8))
    g.add(stone(0.9, STEP1, (-5.6, 4.3)))
    g.add(stone(6.0, STEP2, (-3.1, 6.2)))


def _flood(g, seed):
    n1 = Noise3(3.2, seed + 5)

    def fn(X, Y, Z):
        h = np.full(np.broadcast_shapes(X.shape, Y.shape), WATER)
        for c, a, p, s in ((FALL, 0.26, 1.55, 6.5), (GNOME, 0.12, 1.2, 4.0)):
            r = np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2)
            h = h + a * np.cos(2 * math.pi * r / p) * np.exp(-r / s)
        h = h + 0.13 * n1(X, Y, 0.0)
        r = np.sqrt(X * X + Y * Y)
        h = h - 0.75 * np.clip((r - 10.7) / 1.3, 0, 1) ** 2
        return (Z - h) * 0.8
    g.add(Func(fn, (-12.6, -12.6, -0.7), (12.6, 12.6, WATER + 0.7)))
    # water running off the steps
    for x, w in ((-4.2, 0.9), (1.9, 1.1), (7.6, 0.8)):
        g.add(Loft([(x, 3.6, STEP1 - 0.12, w * 0.7, 0.22, 0.4), (x + 0.2, 1.7, STEP1 - 0.1, w, 0.26, 0.4), (x + 0.1, 0.75, STEP1 - 0.7, w, 0.3, 0.4),
                    (x, 0.45, 1.4, w * 1.2, 0.35, 0.4), (x, -0.2, WATER - 0.1, w * 1.5, 0.25, 0.4)], (0, -0.5, 1), n=16, strand=0.12), k=0.3)


def _splash(g, rng):
    """Crown thrown up where the water lands."""
    pick = config.fdm_pick
    m = pick(11, 7)
    g.add(Ellipsoid(FALL, (2.0, 1.9, 0.65)), k=0.5)
    for j in range(m):
        a = 2 * math.pi * (j + rng.uniform(-0.2, 0.2)) / m
        o = A(math.cos(a), math.sin(a), 0)
        ln = rng.uniform(1.2, 2.3)
        p = FALL + o * 1.5 - A(0, 0, 0.2)
        if np.hypot(*(p + o * 1.5)[:2]) > 11.4:
            ln = 1.0
        q = p + o * 0.45 * ln + A(0, 0, ln)
        t = q + o * 0.35 + A(0, 0, 0.15)
        g.add(_limb([p, p + o * 0.15 * ln + A(0, 0, 0.55 * ln), q], [0.75, 0.48, pick(0.32, 0.56)], 5), k=0.35)
        g.add(Sphere(t, pick(0.42, 0.6)), k=0.12)


# ------------------------------------------------------------------ the broom
def _handle_curve(pts, rad, n=160):
    C = curve(np.hstack([np.asarray(pts, float), np.asarray(rad, float)[:, None]]), n)
    return C[:, :3], C[:, 3]


class Wood(Func):
    """Pole round a curve with lengthwise grain; knots = [(t, angle, size)], round which the grain parts."""

    def __init__(self, C, r, seed, grain=0.1, lines=9, knots=()):
        T = np.gradient(C, axis=0)
        T /= np.linalg.norm(T, axis=1)[:, None]
        u = A(0, -1.0, 0)
        U = []
        for t in T:
            u = _n(u - t * float(u @ t))
            U.append(u)
        U = np.array(U)
        V = np.cross(T, U)
        s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(C, axis=0), axis=1))]
        tree = cKDTree(C)
        self.C, self.r, self.U, self.V, self.T = C, r, U, V, T
        nz = np.random.default_rng(seed).uniform(0, 6.28, 6)

        def fn(X, Y, Z):
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
            _, i = tree.query(P)
            q = P - C[i]
            a = np.arctan2((q * V[i]).sum(1), (q * U[i]).sum(1))
            t = (q * T[i]).sum(1)
            si = s[i] + np.clip(t, -0.2, 0.2)
            w = a + 0.18 * np.sin(0.8 * si + nz[0]) + 0.1 * np.sin(1.9 * si + nz[1])
            bump = np.zeros(len(P))
            for kt, ka, ks in knots:
                da = (a - ka + math.pi) % (2 * math.pi) - math.pi
                dx, dy = da * r[i], si - kt * s[-1]
                e = np.exp(-(dx * dx + 0.6 * dy * dy) / ks ** 2)
                w = w + 0.4 * np.tanh(3 * da) * e
                bump += 0.45 * ks * e
            g = np.abs(np.sin(0.5 * lines * w + 0.35 * np.sin(1.1 * si + nz[2])))
            deep = 0.55 + 0.45 * np.sin(0.9 * si + 3 * a + nz[3])
            d = np.linalg.norm(q, axis=1) - r[i] - bump + grain * (1 - g) ** 2 * (0.6 + deep)
            return (d * 0.85).reshape(X.shape)
        m = float(r.max()) + 1.2
        super().__init__(fn, C.min(0) - m, C.max(0) + m)

    def at(self, t):
        i = int(round(t * (len(self.C) - 1)))
        return self.C[i], self.U[i], self.V[i], self.T[i], self.r[i]


def _brush(f, rng, pts, rs, n, r_tw, floor, toe, s=1.0, core=0.72):
    """A leg: a bundle of twigs along a curve, spreading at the foot. rs: bundle radius along it; toe: drift of the tips."""
    m = 13
    C = curve(pts, m)
    R = np.interp(np.linspace(0, 1, m), np.linspace(0, 1, len(rs)), rs)
    f.add(_limb([C[i] for i in range(0, m - 1, 2)], [max(R[i] * core, 0.3) for i in range(0, m - 1, 2)], 4), k=0.1)
    T = np.gradient(C, axis=0)
    F = [axes(t, (0, 1.0, 0.0)) for t in T]
    for j in range(n):
        rim = j < 0.72 * n
        q = rng.uniform(0.92, 1.02) if rim else math.sqrt(rng.uniform(0.05, 0.75))
        a = 2 * math.pi * (j + rng.uniform(-0.25, 0.25)) / (0.72 * n) if rim else rng.uniform(0, 6.28)
        tw = rng.uniform(-0.25, 0.25)
        P = []
        end = rng.uniform(0.9, 1.0)
        for i in range(0, m, 2):
            t = i / (m - 1)
            i2 = t * end * (m - 1)
            k = min(int(i2), m - 2)
            w = i2 - k
            c, r = C[k] * (1 - w) + C[k + 1] * w, R[k] * (1 - w) + R[k + 1] * w
            M = F[k]
            aa = a + tw * t
            P.append(c + (M[:, 0] * math.cos(aa) + M[:, 1] * math.sin(aa)) * r * q)
        o = _n(P[-1] - C[-1] + 1e-6)
        P[-1] = P[-1] + o * A(1, 1, 0) * rng.uniform(0.0, 0.7) * s + A(toe[0], toe[1], 0) * rng.uniform(0.3, 1.0)
        P[-1][2] = max(P[-1][2], floor + 0.1)
        r0 = r_tw * rng.uniform(0.92, 1.2)
        f.add(_limb(P, [r0, r0, r0, r0 * 0.95, config.fdm_pick(0.31 if s >= 1 else 0.3, 0.52)], 3), k=0.03)


def _broom(f, rng, seed):
    pick = config.fdm_pick
    # ---- legs: the twigs have parted in two
    tw, n = pick(0.36, 0.56), pick(50, 22)
    _brush(f, rng, [HIP + A(-0.3, 0, 0.6), HIP + A(-0.95, -0.35, -2.0), A(-2.3, 1.9, 8.0), A(-3.0, 1.9, 5.4), A(-3.3, 2.5, STEP1 + 0.1)],
           [1.15, 1.35, 1.4, 1.65, 2.5], n, tw, STEP1, (0.0, -1.2))
    _brush(f, rng, [HIP + A(0.3, 0, 0.6), HIP + A(0.95, 0.35, -2.0), A(2.7, 5.6, 9.6), A(3.4, 7.3, 7.2), A(3.7, 8.1, STEP2 + 0.1)],
           [1.15, 1.35, 1.35, 1.55, 2.2], n, tw, STEP2, (0.0, -0.8))
    f.add(Ellipsoid(HIP + A(0, 0, -1.4), (2.0, 1.5, 2.0)), k=0.3)
    for sx, z, ln in ((-1, -3.0, 2.0), (1, -2.4, 1.9), (1, -5.0, 1.5), (-1, -5.4, 1.6)):  # snapped twigs
        p = HIP + A(sx * (1.3 - 0.1 * z), 0.2, z)
        q = p + A(sx * ln * 0.6, -0.3, -ln * 0.3)
        f.add(rod([p, q, q + A(sx * 0.2, -0.2, -ln * 0.55)], [0.34, 0.33, 0.31], 3), k=0.08)
    # ---- binding: a rope wound four times round the hips, its ends hanging
    for i, z in enumerate((1.05, 0.4, -0.25, -0.9)):
        r = 1.62 + 0.09 * i
        pts = [HIP + A(r * 1.12 * math.cos(t), r * math.sin(t), z + 0.12 * math.sin(t + i)) for t in np.linspace(0, 2 * math.pi, 40)]
        f.add(_limb(pts, [pick(0.4, 0.5)] * 2, 1), k=0.03)
        if not config.FDM:
            for j in range(0, 39):  # lay of the rope
                e = pts[j] - HIP - A(0, 0, z)
                o = _n(A(e[0], e[1], 0))
                tn = A(-o[1], o[0], 0)
                c = pts[j] + o * 0.42
                f.sub(Cone(c - A(0, 0, 0.3) - tn * 0.13, c + A(0, 0, 0.3) + tn * 0.13, 0.09), k=0.04)
    f.add(Cone(HIP + A(0, 0, 0.2), HIP + A(0, 0, 1.3), 1.55, 1.25), k=0.1)
    kn = HIP + A(0.6, -1.95, -0.1)
    f.add(Ellipsoid(kn, (0.85, 0.6, 0.7), rot_matrix(0, 25, 0)), k=0.08)
    for dx, ln in ((-0.5, 2.6), (0.75, 3.4)):
        f.add(rod([kn, kn + A(dx, -0.45, -0.9), kn + A(dx * 1.5, -0.3, -ln), kn + A(dx * 1.9, -0.5, -ln - 0.7)], [0.38, 0.37, 0.36, 0.42], 5), k=0.06)
    # ---- handle
    C, r = _handle_curve([HIP + A(0, 0, -1.0), HIP + A(0.1, 0.5, 2.2), A(0.0, 5.0, 19.0), A(0.75, 5.3, 22.0), A(0.45, 4.6, 24.6), A(-0.1, 3.7, 26.6), A(-0.3, 3.0, 28.0)],
                         [1.1, 1.05, 1.2, 1.15, 1.45, 1.85, 1.3])
    w = Wood(C, r, seed, grain=pick(0.13, 0.07), lines=pick(11, 7), knots=((0.3, 2.2, 0.6), (0.53, -1.2, 0.7)))
    f.add(w, k=0.12)
    c, u, v, t, rr = w.at(0.53)  # cut-off branch
    d = _n(-v * math.sin(1.2) + u * math.cos(1.2) + t * 0.6)
    f.add(_limb([c, c + d * 1.6, c + d * 2.3], [0.75, 0.6, 0.55], 4), k=0.25)
    # ---- the face: two knotholes and a split in the burl
    F = Local(C[-26], np.stack([_n(np.cross(A(0, -1.0, 0), w.T[-26])) * -1, -_n(w.U[-26]), w.T[-26]], 1))
    F.R[:, 0] = np.cross(F.R[:, 1], F.R[:, 2])
    for s in (-1, 1):
        o = _n(F.R @ A(s * 0.42, -1.0, 0.0))
        e = F.c + F.R @ A(0, 0, 0.1) + o * 1.62
        f.add(Torus(e, o, 0.66, pick(0.24, 0.32)), k=0.15)
        f.sub(Sphere(e + o * 0.3, 0.62), k=0.06)
        f.add(Sphere(e - o * 0.22, 0.3), k=0.02)
        f.add(_limb([F.p((s * 0.12, -2.0, 0.62)), F.p((s * 0.85, -1.85, 1.05)), F.p((s * 1.6, -1.05, 1.35))], [pick(0.31, 0.5), pick(0.36, 0.55), pick(0.31, 0.5)], 5), k=0.15)  # brow
    f.add(_limb([F.p((0, -1.6, 0.1)), F.p((0.05, -2.2, -0.35)), F.p((0.12, -2.6, -0.45))], [0.36, 0.36, pick(0.32, 0.5)], 5), k=0.15)  # stub of a nose
    f.sub(_limb([F.p((-1.05, -1.15, -1.45)), F.p((-0.4, -1.55, -1.1)), F.p((0.4, -1.55, -1.1)), F.p((1.05, -1.15, -1.55))], [0.16, 0.34, 0.32, 0.16], 5), k=0.05)
    # hanging loop at the top
    e = C[-1]
    f.add(rod([e + A(-0.5, 0.2, 0.0), e + A(-1.5, 0.9, -0.2), e + A(-1.7, 1.9, -1.6), e + A(-0.6, 2.2, -2.2), e + A(0.5, 1.7, -1.3), e + A(0.5, 0.5, 0.0)], [0.36] * 3, 7), k=0.08)
    # split ends of the bark round the top
    for a in (0.6, 2.2, 3.9, 5.3):
        o = A(math.cos(a), math.sin(a), 0)
        f.add(Cone(e + o * 0.7 - A(0, 0, 0.2), e + o * 0.8 + A(0, 0, 0.8), 0.45, pick(0.32, 0.5)), k=0.12)
    return w


BK = Local(A(-0.9, -4.3, 21.4), axes(_n(A(-0.22, -0.82, -0.52)), (0, 0, 1.0)))


def _bucket(f):
    """Stave bucket, bottom up, held at the sides. Local z runs to the mouth."""
    pick = config.fdm_pick
    L = BK
    wall = pick(0.7, 1.0)

    def fn(X, Y, Z):
        q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
        x, y, z = (L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2] for i in range(3))
        a, r = np.arctan2(y, x), np.sqrt(x * x + y * y)
        R = 2.35 + 0.16 * z
        k = 11
        j = np.abs(((a * k / (2 * math.pi)) % 1.0) - 0.5) * 2 * (math.pi * R / k)  # distance from the middle of a stave
        joint = pick(0.26, 0.2) * np.exp(-((math.pi * R / k - j) / 0.17) ** 2)
        d = smax(r - R + joint, np.abs(z) - 2.4 - 0.12 * np.cos(3 * a + 1), 0.22)
        d = smax(d, -np.maximum(r - (R - wall), pick(-1.3, -0.6) - z), 0.18)
        return smax(d, -np.maximum(r - (R - pick(0.7, 1.0)), z + pick(2.05, 2.15)), 0.18) * 0.9  # recessed bottom
    f.add(Func(fn, L.c - 4.0, L.c + 4.0), k=0.0)
    for z in (-1.45, 1.35):  # hoops with their rivets
        R = 2.35 + 0.16 * z

        def hoop(X, Y, Z, z0=z, R=R):
            q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
            x, y, zz = (L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2] for i in range(3))
            r = np.sqrt(x * x + y * y)
            return smax(np.abs(r - R - 0.02) - pick(0.3, 0.36), np.abs(zz - z0) - pick(0.42, 0.48), 0.16) * 0.95
        f.add(Func(hoop, L.c - 4.0, L.c + 4.0), k=0.03)
        for a in (0.5, 2.4, 4.0, 5.4):
            f.add(Sphere(L.p(((R + 0.3) * math.cos(a), (R + 0.3) * math.sin(a), z)), pick(0.24, 0.34)), k=0.03)


def _pour(f, rng):
    """The water, sliding over the lower lip and falling."""
    pick = config.fdm_pick
    L = BK
    dn = _n(A(0, 0, -1.0) + L.R[:, 2] * L.R[2, 2])
    lip = L.p((0, 0, 2.35)) + dn * 2.1
    ax = L.R[:, 2]
    n1 = Noise3(1.0, 77)
    run = Loft([(*(lip - ax * 3.2 - dn * 0.3), 1.0, 0.5, 0.6), (*(lip - ax * 1.4 - dn * 0.45), 1.7, 0.5, 0.7), (*(lip - dn * 0.35), 1.65, 0.5, 0.7),
                (*(lip + ax * 0.9 + A(0, 0, -0.35)), 1.4, 0.55, 0.6), (*(lip + A(-0.6, -1.9, -2.6)), 1.05, 0.6, 0.6), (-2.2, -7.5, 10.5, 0.85, 0.6, 0.6),
                (-2.7, -7.9, 5.5, 0.95, 0.65, 0.65), (*(FALL + A(0, 0, 0.9)), 1.35, 0.9, 0.9), (*(FALL - A(0, 0, 0.4)), 1.9, 1.2, 1.2)], (0, -0.8, 0.6), n=48)

    def streak(X, Y, Z):  # the water draws out into cords as it falls
        q = np.clip((17.5 - Z) / 3.0, 0, 1)
        return q * pick(0.42, 0.25) * (np.abs(n1(1.35 * X + 0.1 * Z, 1.35 * Y, 0.16 * Z)) - 0.2)
    f.add(Displace(run, streak, 0.45), k=0.12)
    # ropes of water that have come away from the sheet
    for s, o, w in ((-1, 0.0, 1.0), (1, 0.5, 0.8)):
        P = [lip + ax * 0.5 + A(s * 1.3, 0, 0), lip + A(s * 1.35 - 0.6, -2.0, -3.0), A(-2.0 + s * 1.65 * w, -7.7 + o, 11.6), A(-2.45 + s * 1.7 * w, -7.9 + o, 8.4), A(-2.65 + s * 0.9, -8.0, 5.0),
             A(-2.7 + s * 0.6, -8.0, 3.0)]
        f.add(rod(P, [0.55, 0.4, 0.34, 0.42, 0.5, 0.4], 7), k=0.2)
        c = P[3] + A(0, 0, 0.4)
        f.add(Ellipsoid(c, (0.52, 0.52, 0.85)), k=0.25)  # a drop gathering on it
    P = [A(-1.6, -7.0, 14.0), A(-2.3, -8.3, 10.5), A(-3.1, -8.7, 7.0), A(-2.6, -8.7, 3.6), A(-2.8, -8.4, 1.4)]  # one wound across the front
    f.add(rod(P, [0.35, 0.45, 0.5, 0.45, 0.6], 7), k=0.3)


def _arm(f, pts, hand, s):
    """Three twigs twisted round each other, ending in twig fingers."""
    pick = config.fdm_pick
    m = 34
    C = curve(pts, m)
    T = np.gradient(C, axis=0)
    u = _n(np.cross(T[0], (0.2, 0.3, 1.0)))
    U = []
    for t in T:
        t = _n(t)
        u = _n(u - t * float(u @ t))
        U.append((u, np.cross(t, u)))
    f.add(_limb(list(C[::3]) + [C[-1]], [0.5, 0.45], 2), k=0.05)
    for k in range(3):
        P = [C[i] + (U[i][0] * math.cos(2.1 * k + 0.36 * i) + U[i][1] * math.sin(2.1 * k + 0.36 * i)) * np.interp(i, (0, m), (0.62, 0.42)) for i in range(m)]
        f.add(_limb(P, [pick(0.5, 0.55), pick(0.36, 0.5)], 1), k=0.04)
    i = 13  # elbow: a twig sticking out
    p = C[i]
    d = _n(A(s, 0.7, -0.3))
    f.add(rod([p, p + d * 1.2, p + d * 1.7 + A(0, 0.3, 0.7)], [0.4, 0.34, 0.31], 4), k=0.1)
    f.add(Sphere(C[-1], 0.62), k=0.15)
    for P in hand:
        f.add(rod([C[-1], *P], [0.4, 0.37, 0.35, 0.33], 5), k=0.05)


def _arms(f, w):
    L = BK
    for s, b in ((-1, -1), (1, 1)):
        sh = w.C[60] + A(s * 0.5, -0.3, 0.2)
        x = L.R[:, 0] * (1 if (L.R[:, 0] @ A(1, 0, 0)) > 0 else -1) * s
        up, ax = _n(np.cross(L.R[:, 2], L.R[:, 0])), L.R[:, 2]
        up = up if up[2] > 0 else -up
        wr = L.c + x * 2.95 - ax * 1.0 - up * 0.4
        el = A(s * 5.0, 2.4, 17.2 if s < 0 else 18.6)
        at = lambda a, z, r=2.72, x=x: L.c + (x * math.cos(a) + up * math.sin(a)) * (r + 0.16 * z) + ax * z  # noqa: E731
        hand = [[at(0.35 + 0.3 * j, 0.1 + 0.55 * (j - 1)), at(0.85 + 0.25 * j, 0.45 + 0.7 * (j - 1)), at(1.25 + 0.2 * j, 0.5 + 0.8 * (j - 1), 2.55)] for j in range(3)]
        hand.append([at(-0.35, -0.6), at(-0.75, -0.2), at(-1.1, 0.1, 2.55)])
        _arm(f, [sh, sh + A(s * 1.9, -0.2, -0.3), el, el * 0.4 + wr * 0.6 + A(s * 0.5, 0, -0.5), wr], hand, s)


def _hatchet(f, w):
    """Stuck in the back of the handle, its haft sticking out."""
    pick = config.fdm_pick
    c, _u, _v, t, r = w.at(0.44)
    d = _n(A(0.75, 0.62, 0.12))       # from the wood out through the head
    hf = _n(A(0.35, -0.5, 0.85) - d * float(A(0.35, -0.5, 0.85) @ d))  # haft, up and out
    n = np.cross(d, hf)
    L = Local(c + d * (r - 0.35), np.stack([n, hf, d], 1))  # local z from the edge to the poll

    def head(X, Y, Z):
        q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
        x, y, z = (L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2] for i in range(3))
        half = np.interp(z, (0, 1.6, 2.6, 3.4), (1.5, 0.95, 0.75, 0.75))
        thick = np.interp(z, (0, 1.6, 2.4, 3.4), (pick(0.32, 0.5), 0.5, 0.72, 0.7))
        yc = np.interp(z, (0, 1.6), (-0.35, 0.0))
        return smax(smax(np.abs(x) - thick, np.abs(y - yc) - half, 0.1), np.maximum(-z - 0.3, z - 3.4), 0.12) * 0.85
    f.add(Func(head, L.c - 4.2, L.c + 4.2), k=0.02)
    f.add(_limb([L.p((0, -1.15, 2.5)), L.p((0, 1.5, 2.5)), L.p((0, 3.6, 2.75)), L.p((0, 5.3, 2.5))], [0.52, 0.48, 0.5, 0.62], 6), k=0.05)
    for s in (-1, 1):  # chips standing up round the cut
        p = c + d * (r - 0.1) + hf * s * 1.35
        f.add(Cone(p, p + d * 0.8 + hf * s * 0.35, 0.42, pick(0.31, 0.5)), k=0.1)


# ------------------------------------------------------------------ the second broom
def _chip(f, rng, seed):
    """The piece the hatchet struck off, on its way down the steps with a cup of its own."""
    pick = config.fdm_pick
    o = A(-8.2, 4.1, STEP1)
    hip = o + A(0.1, 0.3, 3.5)
    n, tw = pick(17, 9), pick(0.31, 0.5)
    _brush(f, rng, [hip + A(-0.1, 0, 0.3), hip + A(-0.4, -0.5, -1.1), o + A(-0.9, -1.3, 0.1)], [0.55, 0.65, 1.0], n, tw, STEP1, (0, -0.4), 0.5)
    _brush(f, rng, [hip + A(0.1, 0, 0.3), hip + A(0.5, 0.5, -1.1), o + A(1.0, 1.0, 0.1)], [0.55, 0.65, 0.95], n, tw, STEP1, (0, -0.3), 0.5)
    for z in (0.5, 0.0):
        f.add(Torus(hip + A(0, 0, z), (0, 0.05, 1.0), 0.78, pick(0.32, 0.42)), k=0.04)
    C, r = _handle_curve([hip - A(0, 0, 0.4), hip + A(0.1, 0.35, 1.8), hip + A(-0.1, 0.2, 3.6), hip + A(0.0, -0.3, 5.0)], [0.75, 0.72, 0.78, 0.95], 60)
    f.add(Wood(C, r, seed + 9, grain=pick(0.08, 0.04), lines=7), k=0.06)
    e = C[-1]
    f.add(Cone(e + A(0.45, 0.2, 0), e + A(0.75, 0.4, 1.5), 0.55, pick(0.31, 0.5)), k=0.12)  # splintered top
    f.add(Cone(e + A(-0.4, 0.1, 0), e + A(-0.55, 0.3, 0.95), 0.5, pick(0.31, 0.5)), k=0.12)
    for s in (-1, 1):  # eyes: round and surprised
        q = e + A(s * 0.42, -0.84, 0.0)
        f.add(Torus(q, (s * 0.35, -1, 0.1), 0.34, pick(0.17, 0.24)), k=0.08)
        f.sub(Sphere(q + A(s * 0.05, -0.15, 0), 0.27), k=0.04)
    f.sub(Ellipsoid(e + A(0, -1.0, -0.85), (0.24, 0.35, 0.3)), k=0.04)
    cup = Local(hip + A(-0.1, -2.5, 2.6), rot_matrix(14, 0, 0))
    f.add(cup.cone((0, 0, -0.6), (0, 0, 0.6), 0.8, 0.98), k=0.0)
    f.sub(cup.box((0, 0, 2.05), (2, 2, 1.0)), k=0.03)
    f.sub(cup.cone((0, 0, 0.75), (0, 0, 1.6), pick(0.6, 0.45)), k=0.05)
    f.add(Torus(cup.p((0, 0, 0.75)), cup.R[:, 2], 0.78, pick(0.28, 0.36)), k=0.05)
    for s in (-1, 1):
        a = hip + A(s * 0.5, 0.1, 2.3)
        f.add(rod([a, a + A(s * 1.0, -0.7, -0.5), cup.p((s * 0.95, 0.2, 0.1)), cup.p((s * 0.5, -0.9, 0.0))], [0.36, 0.34, 0.34], 5), k=0.08)


# ------------------------------------------------------------------ the apprentice
def _gnome(f, seed):
    pick = config.fdm_pick
    G = Local(GNOME, rot_matrix(0, 0, -8))
    p = G.p
    n1 = Noise3(1.1, seed + 21)
    # wet robe, belling out where it floats
    fold = lambda X, Y, Z: 0.2 * np.sin(7 * np.arctan2(Y - GNOME[1], X - GNOME[0]) + 0.6 * Z) + 0.08 * n1(X, Y, Z)  # noqa: E731
    f.add(Displace(G.ell((0, 0.2, 2.0), (1.8, 1.5, 2.7)), fold, 0.3), k=0.2)
    f.add(Displace(G.ell((0, 0.1, 0.0), (3.0, 2.6, 0.75)), fold, 0.3), k=0.6)
    f.add(G.ell((0, 0.2, 3.7), (2.1, 1.35, 1.0)), k=0.5)
    f.add(_limb([p((-1.5, -0.6, 4.3)), p((0, -1.35, 3.8)), p((1.5, -0.6, 4.3)), p((0.9, 1.0, 4.6)), p((-0.9, 1.0, 4.6)), p((-1.5, -0.6, 4.3))], [0.42] * 2, 6), k=0.12)  # collar
    f.add(Torus(p((0, 0.2, 1.75)), _n(G.R @ A(0.1, 0.05, 1.0)), 1.68, pick(0.32, 0.5)), k=0.1)  # cord round his middle
    # ---- head thrown back, shouting
    H = Local(p((0, -0.35, 6.2)), G.R @ rot_matrix(-9, 5, 0), 1.12)
    lm = lambda q, r, n=5: _limb([H.p(x) for x in q], [max(x * H.s, pick(0.0, 0.52)) for x in r], n)  # noqa: E731
    f.add(H.ell((0, 0.1, 0.35), (1.65, 1.6, 1.5)), k=0.25)
    f.add(H.ell((0, -0.45, -0.75), (1.2, 1.1, 0.95)), k=0.35)
    f.sub(H.ell((0, -1.6, -0.78), (0.58, 0.75, 0.5)), k=0.1)
    f.add(H.ell((0, -1.05, -1.05), (0.36, 0.4, 0.18)), k=0.05)  # tongue
    f.add(lm([(-0.58, -1.3, -0.72), (-0.3, -1.52, -1.24), (0.3, -1.52, -1.24), (0.58, -1.3, -0.72)], [0.2, 0.24, 0.24, 0.2]), k=0.08)
    for s in (-1, 1):
        f.sub(H.ell((s * 0.66, -1.42, 0.4), (0.5, 0.4, 0.5)), k=0.1)
        f.add(H.sphere((s * 0.66, -1.12, 0.4), 0.52), k=0.03)
        f.sub(H.sphere((s * 0.6, -1.7, 0.42), 0.2), k=0.03)  # pupil
        f.add(lm([(s * 0.2, -1.62, 1.08), (s * 0.75, -1.5, 1.22), (s * 1.3, -1.0, 0.85)], [0.2, 0.26, 0.2]), k=0.08)  # brows up
        f.add(H.ell((s * 1.0, -1.05, -0.3), (0.5, 0.5, 0.45)), k=0.2)  # cheek
        E = Local(H.p((s * 1.5, 0.1, 0.2)), H.R @ rot_matrix(0, s * -22, s * 22))
        f.add(FlatCone(E.c, E.p((s * 2.1, 0.3, 0.35)), 0.72, pick(0.36, 0.55), pick(0.82, 1.2), side=E.R[:, 2], rr=0.25), k=0.15)
        f.sub(_limb([E.p((s * 0.3, -0.42, 0.0)), E.p((s * 1.3, -0.3, 0.2))], [0.26, 0.12], 3), k=0.06)
        for q in (((s * 1.35, -0.75, 1.0), (s * 1.62, -0.85, 0.0), (s * 1.5, -0.95, -1.1)), ((s * 1.45, 0.6, 0.8), (s * 1.75, 0.8, -0.5), (s * 1.6, 0.9, -1.9)), ((s * 0.6, 1.4, 0.6), (s * 0.7, 1.75, -0.8), (s * 0.75, 1.75, -2.0))):
            f.add(lm(q, [0.36, 0.38, 0.28], 5), k=0.1)  # dripping hair
    f.add(H.ell((0, -1.85, -0.05), (0.42, 0.52, 0.42)), k=0.12)  # nose
    # ---- soaked hat, its point fallen over
    B = Local(H.p((0, 0.25, 1.15)), H.R @ rot_matrix(-10, 0, 0), H.s)

    def brim(X, Y, Z):
        q = (X - B.c[0], Y - B.c[1], Z - B.c[2])
        x, y, z = (B.R[0, i] * q[0] + B.R[1, i] * q[1] + B.R[2, i] * q[2] for i in range(3))
        r, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        k = np.clip((r - 1.5) / 1.4, 0, 1.2)
        mid = -0.42 * k ** 2 + 0.24 * k * np.sin(4 * a + 0.6)
        return smax(np.abs(z - mid) - pick(0.41, 0.68), r - 2.75 - 0.12 * np.sin(5 * a), 0.25) * 0.75
    f.add(Func(brim, B.c - 3.6, B.c + 3.6), k=0.05)
    cone = [B.p(q) for q in ((0, 0, 0), (0, 0.15, 1.1), (0.15, 0.6, 2.4), (0.6, 1.5, 3.1), (1.2, 2.5, 2.7), (1.5, 3.0, 1.7))]
    f.add(Displace(_limb(cone, [1.75, 1.6, 1.15, 0.8, 0.55, pick(0.4, 0.55)], 6), lambda X, Y, Z: 0.14 * np.sin(4.2 * Z + 1.5 * X) * np.abs(n1(X, Y, Z)), 0.2), k=0.2)
    f.add(Torus(B.p((0, 0.05, 0.62)), _n(B.R @ A(0, 0.12, 1.0)), 1.74 * H.s, pick(0.26, 0.36)), k=0.06)
    f.add(Box(B.p((0, -1.75, 0.6)), (0.55, 0.3, 0.5), 0.08, B.R), k=0.03)
    if not config.FDM:
        f.sub(Box(B.p((0, -2.1, 0.6)), (0.27, 0.2, 0.24), 0.05, B.R), k=0.02)
    # ---- his right arm, up against the water
    for sh, el, wr, r1 in ((p((-1.7, 0.1, 3.8)), p((-3.3, -0.7, 3.5)), p((-3.6, -1.2, 5.9)), 0.95), (p((1.7, 0.1, 3.8)), p((3.2, -0.6, 2.4)), p((3.4, -2.5, 3.3)), 0.95)):
        f.add(_limb([sh, sh * 0.5 + el * 0.5, el], [1.0, 0.95, 0.85], 5), k=0.3)
        cf = el * 0.35 + wr * 0.65
        f.add(_limb([el, cf], [0.85, 1.05], 5), k=0.15)  # sleeve
        d = _n(wr - el)
        f.add(Torus(cf + d * 0.25, d, 0.78, pick(0.34, 0.42)), k=0.1)
        f.add(_limb([cf, wr], [0.55, 0.48], 3), k=0.05)
        t = cf + A(0, 0.4, -0.7)
        f.add(_limb([cf, t, t + A(0, 0.2, -1.0)], [0.7, 0.55, pick(0.34, 0.5)], 4), k=0.2)  # wet cuff hanging
    wr = p((-3.6, -1.2, 5.9))  # open hand
    hd = _n(G.R @ A(-0.12, -0.15, 1.0))
    sd = _n(G.R @ A(0.9, -0.45, 0.05))
    pn = np.cross(hd, sd)
    f.add(Ellipsoid(wr + hd * 0.65, (0.82, 0.8, 0.45), np.stack([sd, hd, pn], 1)), k=0.15)
    for i in range(4):
        q = (i - 1.5)
        b = wr + hd * 1.05 + sd * q * 0.42
        e = _n(hd + sd * q * 0.32)
        f.add(rod([b, b + e * 0.8, b + e * (1.55 - 0.12 * abs(q))], [0.33, 0.32, 0.31], 3), k=0.04)
    b = wr + hd * 0.4 + sd * 0.6
    f.add(rod([b, b + sd * 0.7 + hd * 0.35, b + sd * 0.9 + hd * 0.9], [0.36, 0.34, 0.31], 3), k=0.06)
    # ---- the book, held out open on the other hand
    K = Local(p((3.4, -3.3, 3.95)), G.R @ rot_matrix(48, 0, 6))
    th = pick(0.46, 0.75)
    for s in (-1, 1):
        R = rot_matrix(0, s * -14, 0)
        c = R @ A(s * 1.35, 0, 0)
        f.add(K.box(c + A(0, 0, -0.35), (1.42, 1.85, pick(0.3, 0.5)), 0.08, R), k=0.03)  # cover

        def leaf(X, Y, Z, s=s, M=K.R @ R, c=K.p(c)):
            q = (X - c[0], Y - c[1], Z - c[2])
            x, y, z = (M[0, i] * q[0] + M[1, i] * q[1] + M[2, i] * q[2] for i in range(3))
            top = 0.18 + 0.3 * np.sin(np.clip((x * s + 1.35) / 2.7, 0, 1) * math.pi) ** 0.7
            row = np.abs(((y + 1.3) / 0.62) % 1.0 - 0.5) * 0.62  # lines of writing
            ink = pick(0.13, 0.0) * np.clip(1 - row / 0.13, 0, 1) * (np.abs(x) < 0.95) * (np.abs(y) < 1.4)
            return np.maximum(np.maximum(z - top + ink, -z - th), np.maximum(np.abs(x) - 1.3, np.abs(y) - 1.68)) * 0.85
        f.add(Func(leaf, K.p(c) - 2.6, K.p(c) + 2.6), k=0.02)
    hnd = p((3.4, -2.6, 3.0))
    f.add(Ellipsoid(hnd + K.R @ A(0, -0.2, -0.1), (1.0, 0.95, 0.5), K.R), k=0.15)
    b = K.p((0.2, -1.95, -0.3))
    f.add(rod([hnd, K.p((0.1, -1.2, -0.8)), b, K.p((0.1, -1.7, 0.4)), K.p((0.05, -1.1, 0.5))], [0.42, 0.4, 0.36, 0.34, 0.33], 5), k=0.05)  # thumb over the edge


# ------------------------------------------------------------------ flotsam
def _mouse(g):
    pick = config.fdm_pick
    L = Local(A(-8.2, -2.7, WATER + 0.65), rot_matrix(-7, 8, 0))
    g.add(L.ell((0, 0, 0.1), (2.15, 2.15, 1.25)), k=0.0)
    g.sub(L.box((0, 0, 1.75), (3, 3, 1.2)), k=0.04)
    g.sub(L.ell((0, 0, 0.75), (pick(1.5, 1.4), pick(1.5, 1.4), pick(0.75, 0.55))), k=0.06)
    g.add(Torus(L.p((0, 0, 0.55)), L.R[:, 2], 1.9, pick(0.33, 0.52)), k=0.06)
    M = Local(L.p((0.1, 0.35, 0.9)), rot_matrix(0, 0, 28), 1.15)
    g.add(M.ell((0, 0.2, 0.2), (0.8, 0.85, 1.0)), k=0.08)
    g.add(M.ell((0, -0.25, 1.3), (0.58, 0.68, 0.55)), k=0.15)
    g.add(M.cone((0, -0.6, 1.25), (0, -1.15, 1.15), 0.4, 0.27), k=0.12)
    g.add(M.sphere((0, -1.32, 1.18), 0.18), k=0.03)
    for s in (-1, 1):
        g.add(M.ell((s * 0.58, 0.0, 1.85), (0.5, pick(0.31, 0.52), 0.52), rot_matrix(0, 0, s * 15)), k=0.05)
        if not config.FDM:
            g.sub(M.ell((s * 0.58, -0.36, 1.88), (0.27, 0.16, 0.3)), k=0.03)
        g.sub(M.sphere((s * 0.34, -0.83, 1.45), 0.12), k=0.02)
        g.add(rod([M.p((s * 0.5, -0.3, 0.7)), M.p((s * 0.75, -0.9, 0.55)), M.p((s * 0.95, -1.35, 0.2))], [0.3, 0.3, 0.3], 4), k=0.05)  # paws on the rim
    g.add(rod([M.p((0, 0.9, -0.2)), M.p((0.6, 1.5, 0.3)), M.p((1.2, 1.5, 0.2)), M.p((1.8, 1.1, -0.7))], [0.36, 0.32, 0.31], 6), k=0.06)


def _flask(g):
    pick = config.fdm_pick
    L = Local(A(9.0, -1.5, WATER + 0.35), rot_matrix(0, -24, 0) @ rot_matrix(18, 0, 0))
    g.add(L.sphere((0, 0, 0), 1.2), k=0.05)
    g.add(L.cone((0, 0, 0.9), (0, 0, 2.2), 0.5, 0.48), k=0.25)
    g.add(Torus(L.p((0, 0, 2.15)), L.R[:, 2], 0.45, pick(0.24, 0.34)), k=0.05)
    g.add(L.cone((0, 0, 2.2), (0, 0, 2.75), 0.42, 0.46), k=0.02)


def build(seed=1097):
    global HEAD_TOP
    rng = np.random.default_rng(seed)
    f, g = new_field(META["diam"], 31.5), new_field(META["diam"], 9.0)
    _steps(g, seed)
    _flood(g, seed)
    _splash(g, rng)
    _mouse(g)
    _flask(g)
    w = _broom(f, rng, seed)
    _hatchet(f, w)
    _bucket(f)
    _pour(f, rng)
    _arms(f, w)
    _chip(f, rng, seed)
    _gnome(f, seed)
    # the steps and the flood stop at the bevel instead of overhanging it
    X, Y, Z = g.grid()
    R_top = base_dims(META["diam"])[2]
    g.d = smax(g.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2 - 0.05 * np.clip(Z, 0, 6)), 0.25).astype(np.float32)
    merge(f, g)
    HEAD_TOP = float(w.C[-1][2] + 1.1)
    parts = finish(f, META["diam"]).decompose()  # simplifying can pinch off a sliver of a few microns
    return max(parts, key=lambda q: q.volume())


def measure_height(m):
    """Top of the handle above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/animated_broom.py",
#  "items": [
#   {"id": "detail:animated_broom", "name": "Animated Broom", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 29.1, "preview": "dnd-minis/previews/detail/animated_broom.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "environment": ["urban"],
#     "features": ["animated object", "flood", "gnome apprentice", "knothole face", "mouse", "second broom", "twig arms", "twigs"],
#     "gear": ["bucket", "hatchet", "spellbook"],
#     "pose": ["striding down cellar steps, emptying a bucket over the sorcerer's apprentice"],
#     "race": ["animated broom"],
#     "role": ["guardian"],
#     "weapons": ["broomstick"]}}
#  ]}
# ///

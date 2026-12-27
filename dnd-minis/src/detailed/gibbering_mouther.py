"""Gibbering Mouther, Medium, 25 mm base: rearing over a friar sunk to the ribs in the floor, licking his tonsure.

Detail pass, sculpted from scratch:
- Body: a wave of slumped flesh that leans over its prey, hanging in rolls with creases between them, veined, warted and pored.
- Great mouth: a wide, wet gape near the top with human teeth above and below, a second row of fangs behind them, and a long
  grooved tongue that lolls out and laps right across the friar's bald crown.
- Other mouths: grinning, screaming, pursed and drooling, each with puckered lips, gums and teeth of its own.
- Eyes: big and small, lidded, the pupils drilled; those in front stare at the friar, the rest wherever they like.
- Pseudopods: one rears up at the friar's ear and babbles into it, one gnaws his prayer book, one drags behind.
- The friar: both hands clamped over his ears, elbows out, eyes screwed shut, howling; habit, cowl, cross on a cord.
- At the back a sandalled foot sticks out of a mouth: the last of the brother who went first.

Base: flagstones that the mouther's presence has turned to dough. At the rim they still lie square; toward it they stretch,
swirl and ripple, and blisters rise in them. A candlestick is going under.

Engraved HP 67 (SRD 5.1 Gibbering Mouther).

Conventions: millimetres, z = 0 at the base top, the great mouth faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix, smax, smin
from detailed.canine import _n
from detailed.folk import Torus
from detailed.rusalka import _hand, _limb
from detailed.yokai_kit import A, axes, finish, lay, merge, on

META = {"name": "Gibbering Mouther", "diam": 25.0, "size": "M", "height": 21.0, "color": (170, 122, 116)}
TAGS = {"category": "monster", "race": "gibbering mouther", "creature_type": "aberration", "role": "horror",
        "weapons": ["bites", "blinding spittle"], "gear": ["prayer book", "candlestick", "holy symbol"], "armor": "none",
        "features": ["mouths", "eyes", "teeth", "long tongue", "pseudopods", "doughy ground", "friar victim"],
        "pose": "rearing over a friar sunk in the floor, licking his bald crown"}
HEAD_TOP = None
VOX = 0.09

FRIAR = A(-2.9, -7.0, 0.0)
HEAD = FRIAR + A(0.1, -0.35, 9.5)
AXIS = ((0, 1.6, 3.4), (4, 1.4, 3.6), (8, 1.0, 3.7), (12, 0.8, 2.9), (15.5, 0.6, 1.5), (18, 0.6, 0.6))   # z, x, y


def _mid(z):
    zs, xs, ys = zip(*AXIS)
    return A(np.interp(z, zs, xs), np.interp(z, zs, ys), z)


def _dir(az, el=0.0):
    """Direction by azimuth (0 = front, positive toward x > 0) and elevation, degrees."""
    a, e = math.radians(az), math.radians(el)
    return A(math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e))


class Flesh(Field):
    """Field in which every part is evaluated `reach` past its surface, so that later soft blends find it (#99)."""

    def __init__(self, diam, top, reach):
        R = base_dims(diam)[0]
        super().__init__((-R, -R, -0.7), (R, R, top), config.vox(VOX))
        self.reach = reach

    def apply(self, prim, op="add", k=0.0, reach=0.0):
        super().apply(prim, op, k, max(reach, self.reach))


# ------------------------------------------------------------------ the floor
def _floor(g, seed):
    n1, n2, n3 = Noise3(2.6, seed), Noise3(0.7, seed + 1), Noise3(3.2, seed + 2)
    pick = config.fdm_pick
    jw = pick(0.26, 0.38)

    def fn(X, Y, Z):
        X, Y = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
        R = np.sqrt(X * X + Y * Y)
        soft = np.clip((11.6 - R) / 5.0, 0, 1)                    # 0: still stone, 1: dough
        dx, dy = X - FRIAR[0], Y - FRIAR[1]
        r = np.sqrt(dx * dx + dy * dy) + 1e-6
        tw = 0.95 * np.exp(-r / 3.6) * np.clip((11.8 - R) / 2.5, 0, 1)   # the joints are dragged round him
        c, s = np.cos(tw), np.sin(tw)
        x, y = FRIAR[0] + c * dx - s * dy, FRIAR[1] + s * dx + c * dy
        x, y = x + (0.1 + 0.75 * soft) * n3(X, Y, 0.0), y + (0.1 + 0.75 * soft) * n3(X, Y, 9.0)
        x, y = 0.96 * x + 0.28 * y, -0.28 * x + 0.96 * y
        row = np.floor((y + 0.6) / 4.2)
        v = ((y + 0.6) / 4.2 - row - 0.5) * 4.2
        u = (((x + 2.4 * (row % 2)) / 5.0) % 1 - 0.5) * 5.0
        e = np.minimum(2.1 - np.abs(v), 2.5 - np.abs(u))
        j = np.clip(1 - e / (jw + 0.35 * soft), 0, 1) ** 1.3
        h = 0.6 - 0.36 * j + 0.07 * n1(X, Y, 0.0) + pick(0.05, 0.0) * (1 - soft) * n2(X, Y, 0.0)
        fall = np.exp(-np.clip(r - 2.6, 0, 9) / 2.6)
        h = h + pick(0.3, 0.34) * fall * np.cos(2 * math.pi * (r - 2.7) / 1.5) - 0.35 * np.exp(-((r - 2.9) / 0.8) ** 2)
        return (Z - h * np.clip((11.45 - R) / 0.8, 0, 1)) * 0.75
    g.add(Func(fn, (-12.5, -12.5, -0.7), (12.5, 12.5, 1.9)))


def _blisters(g, rng):
    pick = config.fdm_pick
    for x, y, r in ((-6.9, -8.0, 0.95), (3.2, -10.3, 0.6), (-0.9, -10.6, 0.5), (-8.5, -6.7, 0.6), (-9.6, 3.2, 0.9), (-10.1, 1.4, 0.55), (-8.6, 5.6, 0.6),
                    (9.9, 2.6, 0.8), (10.3, 0.9, 0.5), (-5.4, -9.9, 0.55), (7.6, 7.6, 0.7), (0.2, -10.9, 0.45), (-10.6, -1.0, 0.5)):
        p = lay(g, x, y, -0.1)
        g.add(Ellipsoid(p, (r, r, r * 0.85)), k=0.3)
        if r > 0.75:                                                       # burst
            q = p + A(0.1, -0.2, r * 0.9)
            g.sub(Sphere(q, r * 0.6), k=0.08)
            g.add(Torus(q - A(0, 0, 0.12), _n(A(0.1, -0.2, 1)), r * 0.6, pick(0.2, 0.3)), k=0.1)


# ------------------------------------------------------------------ the mass
def _soft(pts, rs, n):
    t = _limb(pts, rs, n)
    t.near = 2.6                                                                 # a wide margin, for the blends over it
    return t


def _mass(f, seed):
    pick = config.fdm_pick
    lobes = [((1.5, 3.4, 1.8), (8.4, 7.4, 3.6), 0), ((-3.6, 5.0, 4.6), (4.6, 4.6, 4.0), 0), ((5.6, 3.6, 4.6), (4.6, 5.0, 3.6), 0),
             ((1.2, 4.6, 7.4), (6.2, 5.6, 4.2), 0), ((-1.6, 2.6, 10.4), (4.6, 4.7, 3.2), 0), ((3.6, 3.0, 10.8), (4.2, 4.8, 3.2), 0),
             ((0.8, 0.9, 14.2), (5.5, 4.9, 3.9), -14), ((0.2, 1.2, 17.2), (3.9, 3.7, 2.9), -10), ((3.2, 2.2, 17.0), (2.4, 2.5, 2.3), 0)]
    for i, (c, r, rx) in enumerate(lobes):
        f.add(Ellipsoid(c, r, rot_matrix(rx, 0, 0)), k=0.0 if i == 0 else 0.75)
    # rolls of slack flesh hanging one over the other
    for z, a0, a1, r, sag in ((3.4, 20, 120, 1.5, 0.9), (4.4, -150, -62, 1.4, 0.9), (6.6, 35, 170, 1.35, 1.1), (7.4, -175, -50, 1.3, 1.0), (9.7, 48, 150, 1.2, 0.9),
                              (10.4, -140, -48, 1.15, 0.9), (12.4, 70, 185, 1.1, 0.7), (13.0, 190, 285, 1.05, 0.7), (2.2, 130, 215, 1.4, 0.5)):
        P = []
        for t in np.linspace(0, 1, 8):
            q = on(f, _mid(z), _dir(a0 + (a1 - a0) * t), -0.55, 12)
            P.append(q - A(0, 0, sag * math.sin(math.pi * t)))
        f.add(_soft(P, [0.5, r, r * 1.08, r, 0.5], 4), k=0.3)
    # pseudopods
    for pts, rs in PODS:
        f.add(_soft(pts, rs, 7), k=0.9)

    n0, n1, n2 = Noise3(3.0, seed + 3), Noise3(1.3, seed + 4), Noise3(2.2, seed + 5)
    idx = np.argwhere(np.abs(f.d) < 1.5)
    P = f.lo + idx * f.h
    out = np.zeros(len(P))
    for s in range(0, len(P), 400000):
        x, y, z = P[s:s + 400000].T
        wx = x + 0.8 * n2(x, y, z)
        a = 0.3 * n0(x, y, 0.8 * z)
        fold = np.exp(-(n1(0.55 * wx, 0.55 * y, 1.25 * z + 0.6 * n2(y, z, x)) / 0.2) ** 2)                # soft wrinkles, mostly level
        out[s:s + 400000] = a - pick(0.3, 0.24) * fold
    f.d[tuple(idx.T)] -= out.astype(np.float32)


EAR_POD = [A(6.2, 0.6, 2.2), A(7.0, -4.2, 2.8), A(6.2, -7.2, 5.2), A(4.7, -7.8, 7.6), A(3.1, -7.8, 8.9)]
BOOK_POD = [A(6.0, 1.0, 1.6), A(8.6, -2.2, 1.7), A(8.4, -5.0, 1.9), A(7.6, -6.7, 2.0)]
LEFT_POD = [A(-4.0, 3.0, 2.2), A(-7.6, 0.8, 2.0), A(-9.0, -2.0, 2.6), A(-8.6, -3.7, 3.9)]
PODS = ((EAR_POD, [2.6, 1.9, 1.5, 1.3, 1.45]), (BOOK_POD, [2.6, 1.9, 1.6, 1.6]), (LEFT_POD, [2.8, 2.0, 1.5, 1.5]))


# ------------------------------------------------------------------ mouths and eyes
def _loc(L, X, Y, Z):
    q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
    return [L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2] for i in range(3)]


def _mouth(f, rng, p, n, w, h, roll=0.0, teeth="human", lip=0.42, depth=None, tongue=False, smile=0.0, swell=0.3, tooth=1.0, spit=0):
    """Mouth at p facing n, half width w, half height h; smile > 0 lifts the corners. Lips follow the surface."""
    pick = config.fdm_pick
    n = _n(n)
    up = _n(A(0, 0, 1.0) - n * n[2]) if abs(n[2]) < 0.95 else _n(A(0, 1.0, 0) - n * n[1])
    U = np.cross(up, n)
    c, s = math.cos(math.radians(roll)), math.sin(math.radians(roll))
    U, V = c * U + s * up, c * up - s * U
    L = Local(p, np.stack([U, V, n], 1))
    depth = depth or 0.8 * min(w, 2.4 * h) + 0.5
    lip = max(lip, pick(0.3, 0.5))
    N = 28
    T = np.linspace(0, 2 * math.pi, N + 1)

    def rim(t, k=1.0):
        x, y = k * math.cos(t), k * math.sin(t)
        return A(w * x, h * y * (1 - 0.18 * x * x) + smile * h * (x * x - 0.4), 0)
    zr = []
    for t in T[:-1]:
        q = L.p(rim(t, 1.06))
        s0 = f.surface_point(q - n * 1.6, n, 3.4)
        zr.append(0.0 if s0 is None else float(np.clip((s0 - p) @ n, -0.7, 0.9)))
    zr = np.array(zr)
    zr = (np.roll(zr, 1) + zr + np.roll(zr, -1)) / 3
    zat = lambda t: float(np.interp(t % (2 * math.pi), T, np.append(zr, zr[0])))  # noqa: E731
    at = lambda t, k, dz=0.0: L.p(rim(t, k) + A(0, 0, zat(t) + dz))  # noqa: E731
    f.add(_limb([at(t, 1.12, -0.25 * lip) for t in T], [lip * 1.5, lip * 1.7, lip * 1.5], 3), k=swell + 0.25)   # muzzle

    def hole(X, Y, Z):
        x, y, z = _loc(L, X, Y, Z)
        k = 1 - 0.5 * np.clip(-(z + 0.4) / depth, 0, 1) ** 1.5
        yy = y - smile * h * ((x / w) ** 2 - 0.4)
        q = np.sqrt((x / (w * k)) ** 2 + (yy / (h * k * (1 - 0.18 * np.clip(x / w, -1, 1) ** 2))) ** 2)
        return smax((q - 1) * min(w, h) * 0.8, -depth - z, 0.3) * 0.85
    b = max(w, h) + depth + 1.2
    f.sub(Func(hole, L.c - b, L.c + b), k=0.12)
    f.add(_limb([at(t, 1.05) for t in T], [lip * (1 + 0.14 * math.sin(7 * t + w)) for t in np.linspace(0, 2 * math.pi, 57)], 4), k=0.1)
    if lip >= 0.4 and not config.FDM:                                              # puckers
        m = int(2 * math.pi * math.hypot(w, h) / max(1.05, 1.9 * lip))
        for j in range(m):
            t = 2 * math.pi * (j + rng.uniform(-0.25, 0.25)) / m
            o = _n(L.R @ rim(t))
            q = at(t, 1.05)
            f.sub(_limb([q + (o * math.cos(e) + n * math.sin(e)) * lip * 1.18 for e in (0.35, 0.9, 1.45, 2.0, 2.5)], [0.12, 0.3 * lip + 0.04, 0.12], 2), k=0.35 * lip)
    if teeth:
        for sg in (-1, 1):
            ts = np.linspace(math.radians(18), math.radians(162), 13) * sg
            f.add(_limb([at(t, 0.93, -0.55 * lip - 0.15) for t in ts], [pick(0.26, 0.4)] * 2, 2), k=0.12)      # gum
            tw = (0.62 if teeth == "human" else 0.72) * tooth * pick(1.0, 1.35)
            arc = np.cumsum([0] + [np.linalg.norm(at(ts[i + 1], 0.86) - at(ts[i], 0.86)) for i in range(12)])
            m = max(2, int(arc[-1] / tw))
            for j in range(m):
                t = float(np.interp((j + 0.5) / m * arc[-1], arc, ts))
                if rng.uniform() < 0.07:
                    continue                                                       # a gap
                q = at(t, 0.87, -0.3 * lip - 0.1)
                d = _n(-L.R @ rim(t) * 0.35 - L.R[:, 1] * sg * h * 0.9 + n * 0.12 + L.R[:, 0] * rng.normal(0, 0.1) * h)
                ln = min(h * 0.62, (0.95 if teeth == "human" else 1.25) * tooth) * rng.uniform(0.85, 1.15)
                sd = _n(np.cross(d, n))
                if teeth == "human":
                    M = np.stack([sd, np.cross(d, sd), d], 1)
                    f.add(Box(q + d * ln * 0.4, (tw * 0.41, max(pick(0.27, 0.5), 0.24 * tooth), ln * 0.62), 0.14 * min(1.0, tooth), M), k=0.03)
                else:
                    f.add(_limb([q - d * 0.2, q + d * ln * 0.5, q + d * ln], [tw * 0.42, tw * 0.34, pick(0.2, 0.5)], 3), k=0.05)
    if tongue:
        f.add(L.ell((0.1 * w, -0.5 * h, -0.5 * depth), (0.6 * w, 0.42 * h, 0.75 * depth)), k=0.1)
        f.sub(L.cone((0.1 * w, -0.02 * h, -0.8 * depth), (0.1 * w, -0.1 * h, 0.1), pick(0.14, 0.2)), k=0.12)
    for j in range(spit):                                                          # strings of drool from the lower lip
        t = math.radians((-62, -118, -95)[j])
        q = at(t, 1.12, 0.35 * lip)
        ln = (2.0, 1.3, 1.7)[j]
        s0 = f.surface_point(q + n * 0.15 - A(0, 0, ln) - n * 1.5, n, 3.5)
        e = q - A(0, 0, ln) if s0 is None else s0
        f.add(_limb([q, q * 0.5 + e * 0.5 + n * 0.1, e], [pick(0.27, 0.42), pick(0.24, 0.42), pick(0.3, 0.45)], 4), k=0.12)
        f.add(Sphere(e, pick(0.4, 0.55)), k=0.1)
    return L


def _eye(f, p, n, r, look=None, wide=0.7, roll=0.0):
    """Lidded eye on the surface at p: ball, iris ring, drilled pupil, two thick lids with a crease above."""
    pick = config.fdm_pick
    n = _n(n)
    M = axes(n, (0.05, 0.1, 1.0)) @ rot_matrix(0, 0, roll)
    b = p + n * r * 0.12
    f.add(Sphere(p - n * r * 0.35, r * 1.35), k=0.4)
    f.sub(Sphere(b, r * 1.08), k=0.05)
    f.add(Sphere(b, r), k=0.0)
    d = n if look is None else _n(n * 0.9 + _n(look - b) * 0.8)
    if n @ d < 0.72:
        d = _n(n + d * 0.6)
    w = max(0.3 * r, pick(0.27, 0.42))
    for s in (-1, 1):
        q = []
        for a in np.linspace(-0.12, math.pi + 0.12, 9):
            el = wide * (1.0 if s > 0 else 0.85) * max(0.0, math.sin(a))
            o = _n(M[:, 0] * math.cos(a) * 1.0 + M[:, 1] * s * el + n * (0.12 + 0.62 * max(0.0, math.sin(a))))
            q.append(b + o * r * 1.06)
        f.add(_limb(q, [w * 0.8, w * (1.25 if s > 0 else 1.0), w * 0.8], 2), k=0.1)
    if r > 0.75 and not config.FDM:                                                # iris
        f.sub(Torus(b + d * r * 0.86, d, r * 0.5, 0.11), k=0.04)
    f.sub(_limb([b + d * r * 0.55, b + d * r * 1.15], [max(0.24 * r, pick(0.17, 0.26))] * 2, 2), k=0.04)


def _features(f, rng):
    """Roots first, all on the bare flesh, then the mouths, then the eyes."""
    grad = lambda q: _n(A(*[float(f.sample([q + e])[0] - f.sample([q - e])[0]) for e in np.eye(3) * 0.7]))  # noqa: E731
    great = on(f, A(0.7, 1.0, 14.3), _dir(-4, -4))
    mouths = [  # z, azimuth, elevation, w, h, options
        (10.2, 38, -6, 1.75, 0.95, dict(teeth="human", smile=0.45, roll=-8, spit=1)),
        (7.6, 82, -5, 1.7, 1.35, dict(teeth="fang", roll=12, tongue=True)),
        (13.2, 98, 5, 1.7, 0.75, dict(teeth="human", roll=-18, smile=-0.4)),
        (10.6, -72, 0, 1.75, 1.35, dict(teeth="human", roll=10, tongue=True, spit=2)),
        (5.6, -92, 0, 1.6, 0.8, dict(teeth="fang", roll=-14, smile=0.5)),
        (14.6, -100, 8, 1.25, 0.95, dict(teeth="fang", roll=20)),
        (12.6, 176, 5, 2.3, 1.45, dict(teeth="human", roll=-9, tongue=True, spit=3)),
        (4.4, 138, 0, 1.8, 1.0, dict(teeth="human", roll=14, smile=0.4)),
        (8.4, 132, 0, 1.2, 1.0, dict(teeth="fang", roll=0)),
        (4.6, -152, 0, 1.9, 0.9, dict(teeth="human", roll=-10, smile=0.4)),
        (8.0, -160, 0, 1.9, 1.7, dict(teeth="human", roll=0, lip=0.5)),            # the one with the foot in it
        (18.0, 40, 48, 1.15, 0.8, dict(teeth="human", roll=15)),
    ]
    eyes = [  # z, azimuth, elevation, radius
        (16.4, -22, 24, 1.45), (16.6, 22, 26, 1.15), (17.2, 0, 50, 0.85), (15.2, -56, 12, 1.0), (15.4, 58, 10, 1.25), (11.0, 66, 4, 0.95), (11.2, 8, -14, 0.8),
        (9.4, 14, -10, 1.0), (7.6, 48, 0, 1.15), (12.8, -44, -6, 0.75), (8.0, -50, 0, 0.95), (7.8, -106, 0, 1.2), (12.4, -112, 0, 1.0), (17.2, -120, 25, 1.0),
        (17.0, 150, 25, 1.25), (15.2, 134, 5, 0.85), (10.6, 158, 0, 0.9), (9.6, -168, 0, 1.15), (15.4, -160, 12, 0.9), (11.0, 118, 0, 0.8), (6.6, 160, 0, 0.8),
        (6.0, 110, 0, 0.95), (4.4, -122, 0, 0.8), (18.4, -60, 55, 0.7), (18.6, 180, 60, 0.75), (13.8, 78, -14, 0.6), (9.0, 100, 0, 0.7), (3.4, 170, 0, 0.7),
    ]
    taken = [(great, 5.0)]
    mr, er = [], []
    for z, az, el, w, h, kw in mouths:
        p = on(f, _mid(z), _dir(az, el), 0, 14)
        mr.append((p, _n(grad(p) + 0.6 * _dir(az, el)), w, h, kw))
        taken.append((p, max(w, h) + 0.5))
    for z, az, el, r in eyes:
        p = on(f, _mid(z), _dir(az, el), 0, 14)
        if any(np.linalg.norm(p - q) < 0.93 * (d + r * 1.25) for q, d in taken[1:]) or np.linalg.norm((p - great) / A(5.6, 5, 4.6)) < 0.85 + 0.12 * r:
            continue
        er.append((p, grad(p), r))
        taken.append((p, r * 1.3))
    small = 0
    for _ in range(900):                                                             # small ones crowd into the gaps
        z, az = rng.uniform(2.6, 18.5), rng.uniform(-180, 180)
        el = rng.uniform(-5, 10) + (45 if z > 17 else 0)
        p, r = on(f, _mid(z), _dir(az, el), 0, 14), rng.uniform(0.42, 0.68) * config.fdm_pick(1.0, 1.25)
        if p[2] < 1.6 or np.linalg.norm((p - great) / A(5.8, 5, 4.8)) < 1 or any(np.linalg.norm(p - q) < d + r * 1.35 for q, d in taken):
            continue
        if np.linalg.norm((p - FRIAR)[:2]) < 3.6 and p[2] < 10:
            continue
        er.append((p, grad(p), r))
        taken.append((p, r * 1.3))
        small += 1
        if small > config.fdm_pick(24, 14):
            break
    L = _great_mouth(f, rng, great)
    foot = None
    for i, (p, n, w, h, kw) in enumerate(mr):
        M = _mouth(f, rng, p, n, w, h, **kw)
        if i == 10:
            foot = M
    for p, n, r in er:
        front = p[1] < 1.0
        _eye(f, p, n, r, HEAD if front else p + n * 4 + rng.normal(0, 2.4, 3), rng.uniform(0.62, 0.95), rng.uniform(-25, 25))
    _foot(f, foot)
    return L, taken


def _great_mouth(f, rng, p):
    L = _mouth(f, rng, p, A(-0.07, -1.0, -0.12), 4.0, 2.75, roll=-5, teeth="human", lip=0.72, depth=4.2, swell=0.5, tooth=1.55, smile=0.1)
    pick = config.fdm_pick
    for sg in (-1, 1):                                                                # the second row
        for j in range(pick(7, 5)):
            a = math.radians(np.interp(j, (0, pick(6, 4)), (28, 152))) * sg
            if sg < 0 and abs(math.cos(a)) < 0.45:
                continue                                                               # the tongue lies here
            q = L.p((3.35 * math.cos(a), 2.25 * math.sin(a), -1.7))
            d = _n(L.R @ A(-0.35 * math.cos(a), -math.sin(a), 0.25))
            f.add(_limb([q - d * 0.5, q + d * 0.6, q + d * 1.4], [pick(0.5, 0.6), pick(0.4, 0.55), pick(0.22, 0.5)], 3), k=0.08)
    return L


def _pod_mouths(f, rng):
    pick = config.fdm_pick
    d = _n(_n(HEAD + A(1.6, 0, 0) - EAR_POD[-1]) + A(0, -0.75, 0.1))
    _mouth(f, rng, EAR_POD[-1] + d * 1.25, d, 1.15, 1.2, roll=0, teeth="human", lip=0.36, depth=1.5, tooth=0.8, swell=0.2)
    for z, r, o in ((-2, 0.75, A(0.35, -0.8, 0.6)), (-3, 0.6, A(0.6, -0.8, -0.1))):
        q = EAR_POD[z] + _n(o) * 1.3
        _eye(f, q, _n(o), r * pick(1.0, 1.1), HEAD)
    d = _n(A(0.1, -1.0, 0.35))
    _mouth(f, rng, LEFT_POD[-1] + d * 1.2, d, 1.25, 0.95, roll=8, teeth="fang", lip=0.36, depth=1.4, tooth=0.8, tongue=True, swell=0.2)
    _eye(f, LEFT_POD[-2] + A(-0.3, -0.75, 1.0) * 1.2, A(-0.3, -0.7, 0.9), 0.65, HEAD)
    # the book, chewed from one corner
    c = A(6.5, -8.9, 1.75)
    B = Local(c, rot_matrix(0, -14, -28) @ rot_matrix(-12, 0, 0))
    _mouth(f, rng, BOOK_POD[-1] + _n(A(-0.35, -0.9, 0.12)) * 1.2, A(-0.35, -0.9, 0.12), 1.7, 1.05, teeth="fang", lip=0.42, depth=1.7, tooth=0.85, swell=0.2)
    f.add(B.box((0, 0, 0), (1.6, 2.1, 0.68), 0.12), k=0.03)
    for s in (-1, 1):
        f.add(B.box((-0.05, 0, s * 0.68), (1.78, 2.25, pick(0.2, 0.3)), 0.08), k=0.02)
    f.add(B.box((1.65, 0, 0), (0.2, 2.25, 0.8), 0.15), k=0.05)
    if not config.FDM:
        for z in (-0.3, 0.0, 0.3):
            f.sub(B.cone((-1.65, -2.1, z), (-1.65, 2.1, z), 0.09), k=0.03)
            f.sub(B.cone((-1.6, -2.15, z), (1.4, -2.15, z), 0.09), k=0.03)
    f.add(B.box((0, -0.35, 0.92), (0.2, 1.05, 0.14), 0.05), k=0.04)                      # cross on the cover
    f.add(B.box((0, -0.1, 0.92), (0.75, 0.2, 0.14), 0.05), k=0.04)
    for t in (-0.55, 0.05, 0.6):                                                      # upper teeth sunk in it
        q = BOOK_POD[-1] + A(-0.45, -1.6, 0.95) + A(0.9, -0.35, 0) * t * 1.3
        f.add(_limb([q + A(0, 0.35, 0.35), q, q + A(-0.1, -0.25, -0.75)], [pick(0.36, 0.55), pick(0.32, 0.52), pick(0.24, 0.5)], 3), k=0.05)


def _foot(f, L):
    """A sandalled foot and shin, sole up to the viewer's right, going down."""
    pick = config.fdm_pick
    a, an = L.p((-0.1, 0.1, -1.6)), L.p((0.1, 0.35, 1.55))
    hem = L.p((0.0, 0.15, 0.3))
    f.add(_limb([a, L.p((0, 0.2, 0.9)), an], [1.05, 0.92, 0.72], 4), k=0.1)
    f.add(_limb([a, hem, L.p((0, 0.2, 0.75))], [1.25, 1.2, 1.25], 4), k=0.06)                   # habit
    F = _n(L.R @ A(0.35, 0.92, 0.3))
    out = _n(an - a)
    out = _n(out - F * (out @ F))                                                    # away from the shin: the sole
    S = np.cross(F, out)
    f.add(_limb([an - F * 0.45, an + F * 0.7, an + F * 2.1], [0.82, 0.78, 0.72], 4), k=0.2)
    M = np.stack([S, F, out], 1)
    f.add(Ellipsoid(an + F * 0.95 + out * 0.62, (1.0, 2.1, pick(0.34, 0.5)), M), k=0.05)      # sandal sole
    for j in range(5):
        q = an + F * (2.55 - 0.12 * j) + S * (0.72 - 0.36 * j)
        f.add(_limb([q - F * 0.5, q + F * 0.32], [pick(0.27, 0.42) if j else 0.4] * 2, 2), k=0.05)
    for t in (0.3, 1.5):
        f.add(Torus(an + F * t + out * 0.05, F, 0.82, pick(0.24, 0.36)), k=0.05)


def _tongue(f, L):
    """Out over the lower lip and right across the friar's crown."""
    pick = config.fdm_pick
    T = HEAD + A(0, 0.1, 1.95)
    P = [L.p((0.2, -0.9, -2.8)), L.p((-0.7, -1.1, -0.6)), L.p((-1.1, -1.5, 1.1)), T + A(2.1, 0.5, 0.75), T + A(0.7, -0.2, 0.4), T + A(-1.0, -0.4, -0.05), T + A(-2.35, -0.3, -0.75), T + A(-3.35, -0.3, -0.6), T + A(-3.9, -0.3, 0.3)]
    W = [A(1, 0, 0), A(1, 0, 0), A(1, 0.1, 0), A(0.5, 0.85, 0), A(0.1, 1, 0), A(0, 1, 0.05), A(0, 1, 0), A(0, 1, 0), A(0, 1, 0)]
    wd = (1.5, 1.4, 1.25, 1.2, 1.2, 1.15, 1.0, 0.75, 0.35)
    r = (1.0, 0.9, 0.8, 0.72, 0.68, 0.66, 0.62, 0.6, pick(0.5, 0.6))
    for s in (-1, 1):                                                                 # two fat edges, a groove between
        f.add(_limb([p + _n(A(w)) * s * q * 0.55 for p, w, q in zip(P, W, wd)], [x * (0.85 + 0.15 * q) for x, q in zip(r, wd)], 6), k=0.12)
    f.add(_limb([p - A(0, 0, 0.12) for p in P], [x * 0.85 for x in r], 6), k=0.2)
    for s, j in ((1, 3), (-1, 5), (1, 6)):                                             # spittle running off it
        q = P[j] + _n(A(W[j])) * s * wd[j] * 0.9 + A(0, 0, -0.2)
        if s < 0:
            f.add(_limb([q, q + A(0, -0.15, -0.9)], [pick(0.3, 0.45), pick(0.34, 0.5)], 3), k=0.15)


def _skin(f, rng, seed, taken):
    """Warts, veins; pores on resin."""
    pick = config.fdm_pick
    n = 0
    for _ in range(1500):
        z, az = rng.uniform(1.8, 18.8), rng.uniform(-180, 180)
        p = on(f, _mid(z), _dir(az, rng.uniform(-5, 10) + (40 if z > 17 else 0)), 0, 14)
        r = rng.uniform(0.2, 0.42) * pick(1.0, 1.3)
        if p[2] < 1.2 or any(np.linalg.norm(p - q) < d + r for q, d in taken):
            continue
        if np.linalg.norm((p - FRIAR)[:2]) < 3.8 and p[2] < 12.5:
            continue
        f.add(Ellipsoid(p, (r, r, r)), k=0.12)
        taken.append((p, r + 0.35))
        n += 1
        if n > pick(110, 50):
            break


# ------------------------------------------------------------------ the friar
def _friar(f, seed):
    pick = config.fdm_pick
    D = Local(FRIAR, rot_matrix(-3, 2, 6))
    lm = lambda q, r, n=5, k=0.1: f.add(_limb([D.p(x) for x in q], [max(x, pick(0.0, 0.46)) for x in r], n), k=k)  # noqa: E731
    f.add(_limb([D.p((0, 0.2, -0.5)), D.p((0, 0.15, 2.4)), D.p((0, 0.1, 4.9))], [2.35, 2.2, 1.9], 6), k=0.0)
    f.add(D.ell((0, 0.15, 5.3), (2.95, 1.65, 1.45)), k=0.6)
    # folds of the habit, pulled up by the arms
    for x, y, tx, ty in ((-1.5, -1.8, -2.5, -0.9), (-0.7, -2.15, -1.7, -1.3), (0.8, -2.15, 1.8, -1.25), (1.7, -1.7, 2.6, -0.8), (-2.2, -0.8, -3.0, -0.2), (2.3, -0.7, 3.1, -0.1), (0.1, -2.3, 0.3, -1.7)):
        lm([(x, y, -0.1), (x * 0.95, y * 0.98, 2.4), (tx, ty, 5.6)], [0.42, 0.34, 0.24], 5, 0.25)
    # arms: elbows out and up, the wide sleeves fallen to them
    G = Local(HEAD, D.R @ rot_matrix(9, 5, 4))
    for s in (-1, 1):
        sh, el = D.p((s * 2.35, 0.1, 5.6)), D.p((s * 4.35, -0.75, 6.3))
        wr = G.p((s * 2.65, -0.45, -1.75))
        f.add(_limb([sh, sh * 0.5 + el * 0.5, el], [1.35, 1.25, 1.1], 5), k=0.35)
        d = _n(wr - el)
        m = el + d * 1.25
        f.add(_limb([el, el + d * 0.6, m], [1.12, 1.18, 1.3], 4), k=0.15)
        f.add(Torus(m, d, 0.98, pick(0.32, 0.42)), k=0.06)                              # cuff
        if not config.FDM:
            f.sub(_limb([m + d * 0.55, m + d * 1.4], [0.85, 0.9], 2), k=0.1)
        f.add(_limb([el + d * 0.4, wr], [0.72, pick(0.56, 0.62)], 4), k=0.06)
        for t in (-0.4, 0.25):                                                           # creases of the hanging sleeve
            q = sh * (0.45 - t * 0.5) + el * (0.55 + t * 0.5)
            f.add(_limb([q + A(0, -0.6, 0.9), q + A(0, -1.15, 0.0), q + A(0, -0.6, -0.95)], [0.2, 0.32, 0.24], 4), k=0.2)
        up = _n(G.R @ A(-s * 0.1, 0.3, 1.0))
        f.apply_ops(_hand(wr, up, G.R @ A(-s, 0.05, 0), (16, 14, 14, 18), spread=0.1, s=0.98, thumb=1 if s > 0 else -1))
    # cowl: a thick roll round the neck, the hood hanging behind
    f.add(_limb([D.p((0, 0, 6.0)), HEAD - A(0, 0, 1.2)], [1.15, 1.05], 3), k=0.2)
    for z, R, r in ((6.45, 1.55, 0.55), (5.95, 1.95, 0.5)):
        P = [D.p((R * math.sin(a), 0.25 - R * 0.95 * math.cos(a), z - 0.45 * max(0, math.cos(a)))) for a in np.linspace(0, 2 * math.pi, 17)]
        f.add(_limb(P, [r, r * 1.1, r], 3), k=0.12)
    f.add(D.ell((0, 2.0, 5.2), (1.4, 0.9, 1.5)), k=0.25)
    # cross on a cord
    for s in (-1, 1):
        q = [on(f, D.p((x, 0.2, z)), D.R @ A(0, -1, 0), 0.08, 5) for x, z in ((s * 1.35, 5.7), (s * 0.85, 4.5), (0.0, 3.6))]
        f.add(_limb(q, [pick(0.2, 0.36)] * 2, 5), k=0.05)
    q = on(f, D.p((0, 0.2, 2.6)), D.R @ A(0, -1, 0), 0.12, 5)
    f.add(Box(q, (0.24, 0.3, 1.0), 0.08, D.R), k=0.05)
    f.add(Box(q + A(0, 0, 0.28), (0.68, 0.3, 0.24), 0.08, D.R), k=0.05)
    _friar_head(f, G)


def _friar_head(f, G):
    pick = config.fdm_pick
    lm = lambda q, r, n=5, k=0.1: f.add(_limb([G.p(x) for x in q], [max(x, pick(0.0, 0.42)) for x in r], n), k=k)  # noqa: E731
    f.add(G.ell((0, 0.2, 0.35), (1.8, 1.95, 1.8)), k=0.15)
    f.add(G.ell((0, -0.55, -0.75), (1.42, 1.25, 1.3)), k=0.35)
    f.add(G.ell((0, -0.95, -1.75), (0.95, 0.85, 0.6)), k=0.3)                               # dropped jaw
    f.add(G.ell((0, -0.5, -2.05), (1.15, 0.9, 0.5)), k=0.25)                               # second chin
    for s in (-1, 1):
        f.sub(G.ell((s * 0.72, -1.78, 0.22), (0.52, 0.4, 0.3)), k=0.15)
        lm([(s * 0.3, -1.6, 0.1), (s * 0.75, -1.66, 0.24), (s * 1.2, -1.36, 0.14)], [0.2, 0.32, 0.2], 4, 0.05)        # lids squeezed shut
        if not config.FDM:
            f.sub(_limb([G.p((s * 0.32, -1.95, 0.02)), G.p((s * 0.75, -1.98, 0.14)), G.p((s * 1.25, -1.6, 0.02))], [0.07, 0.1, 0.07], 4), k=0.04)
            for z in (0.32, -0.12):                                                        # crow's feet
                f.sub(_limb([G.p((s * 1.25, -1.5, 0.1)), G.p((s * 1.62, -1.12, z))], [0.09, 0.05], 2), k=0.05)
        lm([(s * 0.22, -1.8, 0.95), (s * 0.8, -1.78, 0.78), (s * 1.45, -1.2, 0.4)], [0.28, 0.32, 0.2], 4, 0.07)          # brows
        f.add(G.ell((s * 0.98, -1.38, -0.5), (0.62, 0.55, 0.5)), k=0.15)                       # cheeks
        lm([(s * 0.42, -1.95, -0.35), (s * 0.98, -1.72, -0.95), (s * 0.95, -1.5, -1.6)], [0.12, 0.17, 0.1], 4, 0.15)
    f.add(G.ell((0, -1.8, 0.12), (0.3, 0.45, 0.62)), k=0.12)
    f.add(G.ell((0, -2.08, -0.28), (0.5, 0.48, 0.38)), k=0.12)
    f.sub(G.ell((0, -1.85, -1.22), (0.64, 0.95, 0.66)), k=0.08)                             # the howl
    f.add(_limb([G.p((0.68 * math.cos(a), -1.72 + 0.12 * math.cos(2 * a), -1.22 + 0.7 * math.sin(a))) for a in np.linspace(0, 2 * math.pi, 13)], [pick(0.19, 0.3)] * 2, 2), k=0.06)
    f.add(G.box((0, -1.62, -0.78), (0.42, 0.2, 0.17), 0.06), k=0.04)                          # upper teeth
    f.add(G.ell((0, -1.35, -1.68), (0.4, 0.6, 0.24)), k=0.06)                                # tongue
    if not config.FDM:
        for z in (1.0, 1.3):
            f.sub(_limb([G.p((-0.8, -1.72 + 0.2 * (z - 1), z)), G.p((0, -1.88 + 0.2 * (z - 1), z + 0.1)), G.p((0.8, -1.72 + 0.2 * (z - 1), z))], [0.06, 0.1, 0.06], 4), k=0.06)
    # the fringe round the tonsure, in locks
    for ring, (z0, z1, r) in enumerate(((1.15, 0.0, 0.38), (0.55, -0.75, 0.4))):
        m = pick(19, 13)
        for j in range(m):
            a = math.radians(-118 + 236 * (j + 0.5 * (ring % 2)) / (m - 1))
            c, s = math.cos(a), math.sin(a)                                             # a = 0: the back of the head
            e = 0.25 * math.sin(5 * j)
            lm([(1.42 * s, 0.2 + 1.55 * c, z0 + 0.12), (1.84 * s, 0.2 + 1.98 * c, 0.5 * (z0 + z1) + 0.15), (1.9 * math.sin(a + 0.1 * e), 0.2 + 2.02 * math.cos(a + 0.1 * e), z1 + e)],
               [r * 0.8, r, r * 0.6], 4, 0.06)


def _candlestick(g):
    pick = config.fdm_pick
    L = Local(A(1.0, -9.7, 0.3), axes(_n(A(0.3, -0.05, 0.9))))
    g.add(L.cone((0, 0, -0.5), (0, 0, 2.2), pick(0.42, 0.55)), k=0.1)
    g.add(L.sphere((0, 0, 0.9), 0.68), k=0.1)
    g.add(L.ell((0, 0, 2.2), (1.15, 1.15, pick(0.3, 0.5))), k=0.08)
    g.add(L.cone((0, 0, 2.3), (0, 0, 4.1), 0.58, 0.54), k=0.08)
    for a, z in ((0.4, 2.9), (2.5, 3.3), (4.3, 2.8)):                                   # wax
        g.add(L.cone((0.55 * math.cos(a), 0.55 * math.sin(a), 4.0), (0.6 * math.cos(a), 0.6 * math.sin(a), z), 0.2, 0.28), k=0.08)
    g.add(L.cone((0, 0, 4.4), (0.15, 0, 5.0), pick(0.27, 0.42)), k=0.08)


def build(seed=2067):
    global HEAD_TOP
    rng = np.random.default_rng(seed)
    D = META["diam"]
    f, g = Flesh(D, 24.5, 1.1), Flesh(D, 7.5, 0.4)
    _floor(g, seed)
    _blisters(g, rng)
    _candlestick(g)
    _mass(f, seed)
    L, taken = _features(f, rng)
    _skin(f, rng, seed, taken)
    _pod_mouths(f, rng)
    h = Flesh(D, 15.0, 0.4)
    _friar(h, seed)
    merge(f, h, 0.06)
    _tongue(f, L)
    top = on(f, _mid(15), (0, 0, 1.0), 0, 14)
    HEAD_TOP = float(top[2])
    X, Y, Z = g.grid()
    R_top = base_dims(D)[2]
    g.d = smax(g.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.15 + 0.1 * np.clip(Z, 0, 6)), 0.2).astype(np.float32)
    s = (slice(None), slice(None), slice(0, g.d.shape[2]))
    f.d[s] = smin(f.d[s], g.d, 0.3)                                                    # everything sinks into the dough
    return finish(f, D, 0.011)


def measure_height(m):
    """Top of the mass above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gibbering_mouther.py",
#  "items": [
#   {"id": "detail:gibbering_mouther", "name": "Gibbering Mouther", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 12.0, "preview": "dnd-minis/previews/detail/gibbering_mouther.jpg", "hp": 67, "armor_class": 9, "challenge": 2.0, "stat_block": "Gibbering Mouther (SRD 5.1)", "engraved": "HP 67",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["piercing"],
#     "environment": ["astral-plane", "caves", "laboratory", "sewer", "underdark"],
#     "features": ["eye stalks", "eyes", "mouths", "pseudopods", "slime puddle", "teeth", "tongues"],
#     "gear": ["dropped dagger"],
#     "pose": ["slumped mass crawling forward"],
#     "race": ["gibbering mouther"],
#     "role": ["horror"],
#     "weapons": ["bites", "blinding spittle"]}}
#  ]}
# ///

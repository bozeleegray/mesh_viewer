"""Giant Ape (#1086), Huge, on the 50 mm Large base: an old silverback that rules a drowned jungle temple. It has torn a
column off its stump and swings it overhead, roaring, while the other fist comes down on the stone face of the temple's god.

- Body: a gorilla's build: short bowed legs, a deep barrel chest with bare pectorals, a sloping back, shoulders wider than
  the hips are high, arms longer than the legs.
- Head: high sagittal crest, one heavy brow ridge over deep-set eyes, flat flared nostrils, jaws wide open with long canines,
  a tongue and a ridged palate.
- Coat: overlapping locks that follow the body and the limbs, long fringes on the forearms and elbows; face, chest, hands
  and feet are bare.
- Weapon: a fluted column with its capital, the broken end jagged, held in one fist.
- Ground: temple paving, the stump of the column, the toppled stone face split by the blow, broken blocks and ferns.

SRD 5.2: Huge beast, HP 168, CR 7. The sculpt is an original design: no artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, OpList, Sphere, frame, rot_matrix
from detailed.bugbear import StrandFur
from detailed.canine import _n, fur_pass
from detailed.undead import Tube, spline

META = {"name": "Giant Ape", "diam": 50.0, "size": "L", "height": 36.0, "color": (104, 98, 100)}
TAGS = {"category": "monster", "race": "ape", "creature_type": "beast", "role": "jungle temple silverback",
        "weapons": ["fist", "stone column"], "gear": [], "armor": "none",
        "features": ["gorilla build", "sagittal crest", "roaring jaws", "canines", "shaggy coat", "bare chest",
                     "torn-off column", "column stump", "toppled stone face", "broken blocks", "ferns"],
        "pose": "roaring, swinging a torn-off column overhead, the other fist splitting a stone face"}
HEAD_TOP = None
UP = np.array([0, 0, 1.0])


def fist(o, wrist, a, b, s, fp):
    """Clenched hand. a: wrist to knuckles, b: back of the hand; the fingers fold towards -b. Returns the grip axis point."""
    a = _n(a)
    b = _n(np.asarray(b, float) - a * (np.asarray(b, float) @ a))
    c = np.cross(a, b)
    M = np.stack([c, a, b], 1)
    P = lambda x, y, z: wrist + M @ (np.array([x, y, z]) * s)  # noqa: E731
    o.add(Ellipsoid(P(0, 1.7, 0), np.array([2.6, 2.4, 1.45]) * s, M), 0.8)
    for i in range(4):
        x = (i - 1.5) * 1.35
        ln = (0.92, 1.05, 1.0, 0.85)[i]
        kn = P(x, 3.3 + 0.35 * ln, 0.35)
        j1 = P(x * 0.98, 4.6 * ln, -1.5)
        j2 = P(x * 0.95, 3.2, -3.3)
        j3 = P(x * 0.9, 1.7, -2.9)
        o.add(Tube([kn, j1, j2, j3], np.array([0.95, 0.88, 0.8, 0.72]) * s), 0.22)
        o.add(Sphere(kn, 1.02 * s), 0.3)
        o.add(Sphere(j1, 0.95 * s), 0.2)
    return P(0, 2.9, -1.7), M


def thumb(o, wrist, M, s, sx):
    P = lambda x, y, z: wrist + M @ (np.array([x, y, z]) * s)  # noqa: E731
    o.add(Tube([P(sx * 2.0, 0.6, -0.5), P(sx * 3.1, 1.9, -1.9), P(sx * 2.5, 2.9, -3.5), P(sx * 1.2, 3.0, -4.3)],
               np.array([1.1, 0.95, 0.85, 0.75]) * s), 0.35)


def foot(o, an, yaw, s):
    """Grasping foot: broad sole, four toes and a big toe set off to the inside. yaw 0 points to -Y."""
    M = rot_matrix(0, 0, yaw)
    inn = -np.sign(an[0])
    P = lambda x, y, z: np.array([an[0], an[1], 0]) + UP * an[2] + M @ (np.array([x, y, z]) * s)  # noqa: E731
    o.add(Ellipsoid(P(0, 1.3, -0.9), np.array([1.9, 2.0, 1.6]) * s, M), 0.8)
    o.add(Ellipsoid(P(0, -2.0, -1.2), np.array([2.4, 3.0, 1.25]) * s, M), 0.9)
    for i in range(4):
        x = -inn * (-0.9 + 1.15 * i)
        o.add(Tube([P(x, -3.6, -1.0), P(x * 1.1, -5.3 + 0.35 * i, -0.75), P(x * 1.15, -6.3 + 0.45 * i, -1.7)],
                   np.array([0.85, 0.82, 0.7]) * s), 0.25)
    o.add(Tube([P(inn * 1.5, -0.7, -1.1), P(inn * 3.2, -2.4, -0.9), P(inn * 3.7, -4.2, -1.6)], np.array([1.15, 1.0, 0.85]) * s), 0.4)


def lock(o, p, d, ln, r, rng, fp, sag=0.5):
    """Hanging lock of hair from p along d, bending down."""
    d = _n(d)
    q = [p - d * 0.5, p + d * ln * 0.45, p + d * ln * 0.75 - UP * sag * ln * 0.35 + rng.normal(0, 0.12, 3)]
    sp = spline(q, 4)
    o.add(Tube(sp, np.linspace(r, fp(0.36, 0.55), len(sp))), 0.35)


def column(o, a, b, r, seed, fp, stub=False):
    """Fluted shaft from a to b with rough broken end(s)."""
    ax = _n(b - a)
    u, v, _ = frame(ax)
    ln = float(np.linalg.norm(b - a))
    nz = Noise3(1.5, seed)
    nf = 12

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = (X - a[0], Y - a[1], Z - a[2])
        x, y, w = (sum(e[i] * d[i] for i in range(3)) for e in (u, v, ax))
        ang = np.arctan2(y, x)
        rr = np.hypot(x, y)
        n = nz(X, Y, Z)
        side = rr - r + 0.32 * np.abs(np.cos(ang * nf / 2)) ** 3 + 0.12 * np.maximum(n, 0)
        jag = 1.3 * np.sin(2 * ang + seed) * (rr / r) + 0.9 * n
        return np.maximum(side, np.maximum(-w + (0.0 if stub else jag), w - ln + (jag if stub else 0.0))) * 0.8

    e = r + 2.5
    o.add(Func(fn, np.minimum(a, b) - e, np.maximum(a, b) + e), 0.0)
    return u, v, ax


def fern(o, x, y, z, ln, rng, fp, n=6):
    a0 = rng.uniform(0, 6.28)
    for i in range(n):
        a = a0 + 2 * math.pi * i / n + rng.uniform(-0.2, 0.2)
        d = np.array([math.cos(a), math.sin(a), 0.0])
        L = ln * rng.uniform(0.8, 1.1)
        sp = spline([np.array([x, y, z - 0.3]), np.array([x, y, z]) + d * L * 0.4 + UP * L * 0.55,
                     np.array([x, y, z]) + d * L * 0.95 + UP * L * 0.35], 6)
        s = np.cross(d, UP)
        o.add(Tube(sp, [fp(0.5, 0.65)] * len(sp)), 0.12)
        for j in range(3, len(sp)):
            w = 1.35 * math.sin(math.pi * (0.25 + 0.65 * j / len(sp)))
            for sd in (-1, 1):
                o.add(Cone(sp[j], sp[j] + s * sd * w + d * 0.35 - UP * 0.15, fp(0.42, 0.6), fp(0.34, 0.55)), 0.12)


def god_face(o, c, M, s, fp):
    """Toppled stone face: a block with a carved mask, lying back."""
    L = Local(c, M, s)
    nz = Noise3(1.2, 77)
    o.add(Displace(L.box((0, 0, 0), (4.6, 3.0, 5.2), 0.9), lambda X, Y, Z: 0.12 * nz(X, Y, Z), 0.15), 0.1)
    f = -3.0  # front plane
    for sx in (-1, 1):
        o.add(L.box((sx * 1.9, f - 0.1, 2.35), (1.5, 0.75, 0.42), 0.3, rot_matrix(0, -sx * 14, 0)), 0.15)
        o.sub(L.ell((sx * 1.9, f - 0.2, 1.1), (1.25, 0.9, 0.75)), 0.1)
        o.add(L.sphere((sx * 1.9, f + 0.45, 1.1), 0.78), 0.05)
        o.add(L.box((sx * 4.5, f + 1.6, 0.4), (0.75, 1.1, 2.2), 0.35), 0.1)  # ear ornaments
        o.sub(L.sphere((sx * 5.2, f + 1.6, -0.6), 0.45), 0.05)
    o.add(L.cone((0, f, 2.2), (0, f - 0.55, -0.4), 0.6, 1.0), 0.15)
    o.sub(L.box((0, f - 0.3, -2.4), (2.6, 1.0, 1.0), 0.5), 0.08)
    for i in range(4):
        o.add(L.box(((i - 1.5) * 1.15, f + 0.35, -2.0), (0.5, 0.6, 0.62), 0.12), 0.04)
    for x in (-3.2, -1.6, 0, 1.6, 3.2):  # headdress
        o.add(L.box((x, f + 1.2, 5.5), (0.66, 1.6, 0.9 + 0.35 * (3.2 - abs(x)) / 1.6), 0.25), 0.08)
    # cracks running from the blow at the top
    for pts in (((0.8, 0, 6), (0.4, 0, 3.4), (1.3, 0, 1.8), (0.5, 0, -0.6), (1.2, 0, -5.4)), ((0.4, 0, 3.4), (-1.6, 0, 3.2), (-3.0, 0, 0.6), (-4.8, 0, 0.0))):
        o.sub(Tube([L.p((x, f - 0.1, z)) for x, _, z in pts], [0.42, 0.4, 0.36, 0.32, 0.28][:len(pts)]), 0.05)


def head(o, c, M, s, fp):
    """Roaring gorilla head; local frame: -y forward, z up. Returns (Local, quiet capsules)."""
    L = Local(c, M, s)
    J = rot_matrix(44, 0, 0)  # jaw drop
    hj = np.array([0, 0.5, -1.9])
    j = lambda x, y, z: hj + J @ (np.array([x, y, z]) - hj)  # noqa: E731
    o.add(L.ell((0, 0.6, 0.6), (3.5, 3.9, 3.5)), 1.0)
    o.add(L.cone((0, 0.2, 2.8), (0, 3.0, 3.7), 1.9, 2.1), 1.2)  # crest
    for sx in (-1, 1):
        o.add(L.ell((sx * 2.7, 0.3, 0.0), (1.4, 2.4, 2.6)), 0.8)  # chewing muscle
        o.add(L.ell((sx * 2.2, -2.3, -0.4), (1.3, 1.3, 1.0)), 0.5)  # cheekbone
    # upper jaw
    o.add(L.ell((0, -3.0, -1.0), (2.65, 2.5, 1.55)), 0.7)
    o.add(L.ell((0, -4.0, -1.35), (2.2, 1.7, 1.1)), 0.5)
    # lower jaw
    o.add(Tube([L.p((-2.6, 0.6, -2.2)), L.p(j(-2.2, -2.2, -3.1)), L.p(j(-1.4, -4.4, -3.2)), L.p(j(0, -5.0, -3.2)), L.p(j(1.4, -4.4, -3.2)),
                L.p(j(2.2, -2.2, -3.1)), L.p((2.6, 0.6, -2.2))], np.array([1.3, 1.15, 1.05, 1.1, 1.05, 1.15, 1.3]) * s), 0.6)
    o.add(L.ell(j(0, -2.6, -3.6), (2.2, 2.6, 0.95), J), 0.6)  # floor of the mouth
    for sx in (-1, 1):  # stretched cheeks close the corners of the mouth
        o.add(Tube([L.p((sx * 2.35, -1.9, -1.4)), L.p((sx * 2.45, -1.5, -2.6)), L.p(j(sx * 2.2, -2.0, -2.8))], np.array([1.0, 0.9, 1.0]) * s), 0.6)
    # mouth cavity
    mid = rot_matrix(22, 0, 0)
    o.sub(L.ell((0, -3.6, -3.0), (1.75, 3.3, 1.45), mid), 0.3)
    # brow, eyes
    o.add(Tube([L.p(p) for p in ((-3.1, -1.5, 0.9), (-1.9, -3.1, 1.55), (-0.7, -3.45, 1.35), (0.7, -3.45, 1.35), (1.9, -3.1, 1.55), (3.1, -1.5, 0.9))],
               np.array([0.8, 1.05, 0.9, 0.9, 1.05, 0.8]) * s), 0.45)
    for sx in (-1, 1):
        o.sub(L.ell((sx * 1.45, -3.35, 0.35), (0.85, 0.8, 0.55)), 0.2)
        o.add(L.sphere((sx * 1.42, -2.75, 0.33), 0.66), 0.05)
        o.sub(L.sphere((sx * 1.36, -3.45, 0.3), 0.2), 0.03)
        o.add(Tube([L.p((sx * x, y, z)) for x, y, z in ((0.7, -3.3, -0.2), (1.45, -3.5, -0.42), (2.2, -3.0, -0.2))], np.array([0.3, 0.38, 0.3]) * s), 0.15)
        # ear
        o.add(L.ell((sx * 3.9, 0.9, 0.9), (0.55, 1.0, 1.15), rot_matrix(0, 0, sx * 25)), 0.25)
        o.sub(L.ell((sx * 4.5, 0.6, 0.95), (0.4, 0.5, 0.65)), 0.12)
    # nose: two broad flared wings
    for sx in (-1, 1):
        o.add(Tube([L.p((sx * x, y, z)) for x, y, z in ((0.25, -4.3, 0.3), (1.15, -4.75, 0.1), (1.6, -4.85, -0.6), (0.9, -5.3, -1.05))],
                   np.array([0.55, 0.62, 0.62, 0.45]) * s), 0.25)
        o.sub(L.ell((sx * 0.72, -5.45, -0.55), (0.48, 0.9, 0.38), rot_matrix(0, sx * 20, 0)), 0.12)
        for k in range(3):  # snarl wrinkles
            o.sub(Tube([L.p((sx * x, y, z)) for x, y, z in ((1.9 + 0.3 * k, -4.6 + 0.4 * k, -0.6 + 0.1 * k), (2.15 + 0.32 * k, -4.4 + 0.45 * k, -1.7))], [0.16 * s] * 2), 0.12)
    # lips
    o.add(Tube([L.p(p) for p in ((-2.5, -2.4, -2.3), (-2.1, -4.3, -2.0), (-1.1, -5.45, -1.75), (0, -5.75, -1.65), (1.1, -5.45, -1.75), (2.1, -4.3, -2.0), (2.5, -2.4, -2.3))],
               np.array([0.35, 0.42, 0.5, 0.55, 0.5, 0.42, 0.35]) * s), 0.6)
    # teeth
    r = fp(0.4, 0.46)
    for i in range(6):
        x = (i - 2.5) * 0.52
        y = -5.35 + 0.22 * x * x
        if abs(x) < 1.2:
            o.add(L.cone((x, y, -1.8), (x, y - 0.05, -2.65), r, r * 0.8), 0.05)
            q = j(x, y + 0.15, -2.4)
            o.add(L.cone(q, q + J @ np.array([0, 0, 0.75]), r, r * 0.8), 0.05)
    for sx in (-1, 1):
        o.add(Tube([L.p((sx * 1.75, -4.55, -1.8)), L.p((sx * 1.82, -4.85, -2.6)), L.p((sx * 1.78, -4.75, -3.35))], np.array([0.62, 0.52, fp(0.3, 0.42)]) * s), 0.06)
        q = j(sx * 1.3, -4.95, -2.5)
        o.add(Tube([L.p(q), L.p(q + J @ np.array([0, -0.1, 0.8])), L.p(q + J @ np.array([0, 0.05, 1.45]))], np.array([0.6, 0.5, fp(0.3, 0.42)]) * s), 0.06)
        for k in range(3):
            q = j(sx * 1.75, -3.7 + 0.85 * k, -2.5)
            o.add(L.sphere(q, 0.5), 0.06)
            o.add(L.sphere((sx * 1.85, -3.5 + 0.85 * k, -2.0), 0.5), 0.06)
    tg = [j(0, -0.8, -2.9), j(0, -2.4, -2.45), j(0, -3.7, -2.55)]
    o.add(Tube([L.p(p) for p in tg], np.array([0.9, 0.95, 0.7]) * s), 0.2)
    q = [(L.p((0, -2.0, -0.2)), L.p((0, -4.6, -1.0)), 3.1 * s), (L.p(j(0, -2.0, -3.2)), L.p(j(0, -4.8, -3.2)), 2.4 * s)]
    q += [(L.p((sx * 0.5, -2.9, 1.3)), L.p((sx * 3.0, -1.7, 0.9)), 1.5 * s) for sx in (-1, 1)]
    q += [(L.p((sx * 3.9, 0.7, 0.9)), L.p((sx * 4.3, 0.7, 0.9)), 1.2 * s) for sx in (-1, 1)]
    return L, q


def build(seed=1086):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp = config.fdm_pick
    rng = np.random.default_rng(seed)
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    W = R_top + 0.5
    f = Field((-W, -W, H - 0.7), (W, W, H + 56.0), config.vox(0.2))
    o = OpList()

    # ---- trunk
    o.add(Ellipsoid(V(0, 6.5, 12.5), (7.0, 6.2, 6.0), rot_matrix(20, 0, 0)), 0)
    o.add(Ellipsoid(V(0, 3.2, 17.0), (7.8, 6.8, 7.6), rot_matrix(25, 0, 0)), 2.0)
    o.add(Ellipsoid(V(0, 0.4, 22.6), (9.2, 6.6, 7.0), rot_matrix(25, 0, 0)), 2.5)
    o.add(Cone(V(-6.0, 1.6, 27.0), V(6.5, 1.0, 26.2), 4.4), 2.0)  # yoke of the shoulders
    o.add(Cone(V(0, 1.8, 27.0), V(0, -3.2, 30.0), 5.0, 4.2), 2.0)  # neck
    for sx in (-1, 1):
        o.add(Ellipsoid(V(sx * 4.0, -4.6, 23.0), (4.4, 2.3, 3.4), rot_matrix(18, 0, -sx * 16)), 0.6)  # pectorals
        for k in range(3):
            o.add(Ellipsoid(V(sx * 2.0, -4.2 + 0.75 * k, 18.6 - 2.7 * k), (2.0, 1.4, 1.4)), 0.7)  # belly muscles
        o.add(Ellipsoid(V(sx * 6.8, 3.8, 21.0), (3.0, 4.2, 6.6), rot_matrix(20, 0, 0)), 1.5)  # broad back muscle

    # ---- legs
    kn = {-1: V(-10.2, -0.4, 9.6), 1: V(9.6, 1.2, 9.2)}
    an = {-1: V(-9.6, 1.8, 2.8), 1: V(9.4, 4.0, 2.8)}
    for sx in (-1, 1):
        hip = V(sx * 4.6, 6.2, 11.8)
        o.add(Tube([hip, (hip + kn[sx]) / 2 + UP * 0.8, kn[sx]], [5.0, 4.7, 3.3]), 1.8)
        o.add(Tube([kn[sx], (kn[sx] + an[sx]) / 2 + np.array([0, 0.9, 0.3]), an[sx]], [3.2, 3.1, 2.2]), 1.0)
        foot(o, an[sx], (-14, 20)[sx > 0], 1.12)

    # ---- arms: joints
    sh = {-1: V(-9.6, 0.8, 27.4), 1: V(10.0, 0.0, 25.6)}
    el = {-1: V(-17.2, 2.0, 32.0), 1: V(15.6, -1.5, 16.6)}
    wr = {-1: V(-13.6, -1.8, 41.0), 1: V(12.2, -10.0, 13.2)}
    for sx in (-1, 1):
        a, b, c = sh[sx], el[sx], wr[sx]
        d1, d2 = _n(b - a), _n(c - b)
        o.add(Ellipsoid(a + d1 * 0.8, (5.2, 4.7, 4.7), np.stack(frame(d1)[::-1], 1)), 1.6)  # deltoid
        o.add(Tube([a, (a + b) / 2, b], [4.1, 3.7, 3.0]), 1.2)
        bend = _n(c - b - d1 * ((c - b) @ d1))
        o.add(Ellipsoid(a + (b - a) * 0.56 + bend * 1.3, (4.0, 2.5, 2.5), np.stack(frame(d1)[::-1], 1)), 0.9)  # biceps
        o.add(Ellipsoid(a + (b - a) * 0.5 - bend * 1.4, (4.4, 2.4, 2.4), np.stack(frame(d1)[::-1], 1)), 0.9)  # triceps
        o.add(Tube([b, b + (c - b) * 0.35, c], [3.0, 3.6, 2.25]), 1.0)

    # ---- head
    hc = V(0.6, -6.6, 31.0)
    Mh = rot_matrix(-10, 0, 10)
    hs = 1.12
    HL, quiet = head(o, hc, Mh, hs, fp)

    # ---- hands
    gdir = _n(np.array([1.0, -0.12, 0.2]))  # axis of the column in the fist
    ha = _n(np.array([0.12, -0.25, 1.0]))
    ha = _n(ha - gdir * (ha @ gdir))
    hb = np.cross(gdir, ha)
    if hb[1] > 0:
        hb = -hb  # back of the hand to the rear, palm to the front
    hb = -hb
    ho = OpList()
    grip, Mr = fist(ho, wr[-1] + ha * 0.4, ha, hb, 1.25, fp)
    thumb(ho, wr[-1] + ha * 0.4, Mr, 1.25, 1 if (Mr[:, 0] @ gdir) > 0 else -1)
    fl = OpList()
    _, Ml = fist(fl, wr[1], np.array([-0.08, -0.35, -1.0]), np.array([0.15, -1.0, 0.3]), 1.3, fp)
    thumb(fl, wr[1], Ml, 1.3, 1 if Ml[0, 0] < 0 else -1)

    # ---- hair: fringes
    for sx in (-1, 1):
        a, b, c = sh[sx], el[sx], wr[sx]
        for p0, p1, n, r0, L0 in ((a, b, 9, 3.4, 2.6), (b, c, 15, 3.0, 3.4)):
            ax = _n(p1 - p0)
            for i in range(n):
                t = (i + 0.5) / n
                t = 0.12 + 0.7 * t
                p = p0 + (p1 - p0) * t
                side = np.cross(ax, UP)
                side = _n(side) if np.linalg.norm(side) > 0.2 else np.array([1.0, 0, 0])
                down = _n(-UP + ax * (ax @ UP) + 1e-6)
                an_ = rng.uniform(-1.0, 1.0)
                d = _n(down * math.cos(an_) + side * math.sin(an_))
                lock(o, p + d * r0 * 0.75, d * 0.5 - ax * 0.3 * np.sign(ax[2]) - UP * 0.8, L0 * rng.uniform(0.8, 1.25), rng.uniform(0.75, 1.05), rng, fp)
        for i in range(6):  # tuft behind the elbow
            d = _n(b - (a + c) / 2) + rng.normal(0, 0.3, 3)
            lock(o, b + _n(d) * 2.1, d - UP * 0.6, rng.uniform(2.8, 3.8), 0.95, rng, fp)
    for row, (z, n, k) in enumerate(((9.6, 15, 0.9), (11.6, 14, 1.0), (14.0, 12, 1.03))):  # ragged skirt round the hips
        for i in range(n):
            a = math.radians(-25 + 230 * (i + rng.uniform(0.2, 0.8)) / n)
            p = V(6.9 * k * math.cos(a), 6.3 + 5.6 * k * math.sin(a), z + rng.uniform(-0.6, 0.6))
            tw = rng.uniform(-0.45, 0.45)
            lock(o, p, np.array([math.cos(a + tw) * 0.35, math.sin(a + tw) * 0.35, -1.0]), rng.uniform(1.8, 3.6), rng.uniform(1.0, 1.45), rng, fp, 0.3)
    for sx in (-1, 1):  # ruff under the ears
        for k in range(4):
            p = HL.p((sx * (3.4 - 0.2 * k), 0.4 + 0.5 * k, -1.2 - 0.6 * k))
            lock(o, p, np.array([sx * 0.7, 0.5, -1.0]), rng.uniform(2.2, 3.2), 0.9, rng, fp)
    f.apply_ops(o.ops)

    # ---- coat
    def reg(caps, flow, w=1.5, ln=4.2, amp=0.8, sd=0):
        return StrandFur([(np.asarray(p, float), np.asarray(q, float), r) for p, q, r in caps], _n(np.asarray(flow, float)), w * fp(1, 1.3), ln, amp * fp(1, 0.75), seed + sd, strand=0.42)
    regs = [reg([(V(0, 4, 26), V(0, 9, 17), 9.5)], (0, 0.55, -1), sd=1), reg([(V(0, 8, 15), V(0, 8, 9), 8.5)], (0, 0.15, -1), sd=2),
            reg([(HL.p((0, -0.5, 3.4)), HL.p((0, 3.5, 3.0)), 4.4)], Mh @ np.array([0, 1, 0.1]), 1.1, 2.8, 0.5, 3)]
    for sx in (-1, 1):
        for i, (p, q, r) in enumerate(((sh[sx], el[sx], 5.4), (el[sx], wr[sx], 4.4), (V(sx * 5, 6, 12), kn[sx], 5.4), (kn[sx], an[sx], 3.6))):
            fl_ = _n(q - p) if not (sx < 0 and i == 1) else _n(p - q) * 1.0  # hair hangs down the raised forearm
            regs.append(reg([(p, q, r)], fl_, sd=10 * i + sx + 5))
        quiet.append((V(sx * 3.8, -5.6, 23.4), V(sx * 3.4, -5.8, 22.6), 3.4))
        quiet.append((an[sx] - UP * 1.2, an[sx] + np.array([0, -7.0, -1.2]), 3.4))
        quiet.append((wr[sx], wr[sx] + _n(wr[sx] - el[sx]) * 3, 2.4))
    quiet.append((V(0, -5.5, 19), V(0, -3.6, 14), 2.6))
    fur_pass(f, regs, reg([], (0, 0.2, -1), sd=99), quiet=quiet, band=1.3)

    # ---- hands, column
    o = OpList()
    o.ops += fl.ops
    ca, cb = grip - gdir * 7.5, grip + gdir * 20.5
    cr = 2.75
    column(o, ca, cb, cr, 5, fp)
    u, v, _ = frame(gdir)
    Mc = np.stack([u, v, gdir], 1)
    for t, r_, hh in ((17.2, cr + 0.55, 0.45), (18.8, cr + 0.9, 0.8)):  # capital
        a = cb - gdir * (20.5 - t)
        o.add(Func(lambda X, Y, Z, a=a, r_=r_, hh=hh: _disc(X, Y, Z, a, gdir, r_, hh), a - 5, a + 5), 0.15)
    o.add(Box(cb + gdir * 0.2, (4.1, 4.1, 1.25), 0.35, Mc), 0.1)
    for i in range(8):  # carved leaves on the capital
        t = 2 * math.pi * i / 8
        d = u * math.cos(t) + v * math.sin(t)
        o.add(Tube([cb - gdir * 3.0 + d * 2.9, cb - gdir * 1.9 + d * 3.6, cb - gdir * 1.2 + d * 4.0], [0.6, 0.75, 0.6]), 0.15)
    o.ops += ho.ops
    f.apply_ops(o.ops)

    # ---- ground
    o = OpList()
    fc = V(12.2, -13.2, 3.2)
    god_face(o, fc, rot_matrix(-38, 6, 16) , 0.98, fp)
    nz = Noise3(1.4, seed + 4)
    rough = lambda X, Y, Z: 0.14 * nz(X, Y, Z)  # noqa: E731
    st = V(-14.0, 13.0, 0)  # stump of the column on its plinth
    o.add(Displace(Box(st + UP * 0.5, (4.6, 4.6, 1.3), 0.3, rot_matrix(0, 0, 20)), rough, 0.15), 0.1)
    column(o, st + UP * 1.0, st + UP * 7.0, 2.9, 8, fp, stub=True)
    o.add(Func(lambda X, Y, Z: _disc(X, Y, Z, st + UP * 2.2, UP, 3.7, 0.6), st - 5, st + 8), 0.1)
    for x, y, z, e, rr in ((4.0, 17.5, 0.9, (3.2, 2.2, 1.7), (8, -10, 25)), (15.6, 11.5, 0.6, (2.6, 2.0, 1.5), (-12, 8, -30)), (-15.5, -9.5, 0.6, (2.7, 1.9, 1.5), (10, 12, 40)),
                           (-6.0, -18.5, 0.3, (1.8, 1.4, 1.0), (14, 5, -20)), (0.5, -15.0, 0.2, (1.2, 1.0, 0.8), (20, 25, 10)), (20.0, 1.0, 0.3, (1.5, 1.6, 1.0), (5, 20, 15)),
                           (9.0, 18.5, 0.2, (1.4, 1.2, 0.9), (25, 0, 50)), (3.0, -20.0, 0.1, (0.9, 0.8, 0.7), (30, 20, 50))):
        o.add(Displace(Box(V(x, y, z), e, 0.25, rot_matrix(*rr)), rough, 0.15), 0.1)
    # creeper round the stump
    t = np.linspace(0, 1, 26)
    o.add(Tube([st + np.array([3.05 * math.cos(7.5 * k + 3.2), 3.05 * math.sin(7.5 * k + 3.2), 2.2 + 4.0 * k]) for k in t], [fp(0.45, 0.6)] * 26), 0.15)
    for k in t[1::3]:
        a = 7.5 * k + 3.2
        p = st + np.array([3.4 * math.cos(a), 3.4 * math.sin(a), 2.2 + 4.0 * k])
        o.add(Ellipsoid(p, (0.75, 0.75, 0.6)), 0.15)
    for x, y, ln in ((-19.0, 3.5, 4.2), (17.5, 6.0, 3.8), (-1.5, 20.5, 3.6), (-11.0, -16.5, 3.6)):
        fern(o, x, y, H, ln, rng, fp)
    f.apply_ops(o.ops)

    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2), f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    print("voids filled", f.fill_voids())
    HEAD_TOP = float(HL.p((0, 2.0, 5.6))[2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    parts = sorted((base + f.to_manifold()).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only crumbs may be dropped
        if q.volume() > 0.05:
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3 at {q.bounding_box()}")
    return parts[0]


def _disc(X, Y, Z, c, ax, r, h):
    """Round slab with softened edges, centre c, half height h."""
    d = (X - c[0], Y - c[1], Z - c[2])
    w = d[0] * ax[0] + d[1] * ax[1] + d[2] * ax[2]
    rr = np.sqrt(np.maximum(d[0] ** 2 + d[1] ** 2 + d[2] ** 2 - w ** 2, 0))
    a, b = rr - (r - 0.25), np.abs(w) - (h - 0.25)
    return np.hypot(np.maximum(a, 0), np.maximum(b, 0)) + np.minimum(np.maximum(a, b), 0) - 0.25


def measure_height(m):
    """Top of the crest above the base top (the raised column is higher)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_ape.py",
#  "items": [
#   {"id": "detail:giant_ape", "name": "Giant Ape", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/giant_ape.jpg", "hp": 168, "armor_class": 12, "challenge": 7.0, "stat_block": "Giant Ape (SRD 5.2)", "engraved": "HP 168",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["jungle", "ruins"],
#     "features": ["bare chest", "broken blocks", "canines", "column stump", "ferns", "gorilla build", "roaring jaws", "sagittal crest", "shaggy coat", "toppled stone face", "torn-off column"],
#     "pose": ["roaring, swinging a torn-off column overhead, the other fist splitting a stone face"],
#     "race": ["ape"],
#     "role": ["jungle temple silverback"],
#     "weapons": ["fist", "stone column"]}}
#  ]}
# ///

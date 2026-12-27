"""Magmin, Small, 25 mm base: a fire imp of living magma that has found the powder store.

Detail pass, sculpted from scratch. SRD 5.1: a Small elemental that sets fire to whatever it touches (Touch), can burst
into flame (Ignited Illumination) and explodes when it dies (Death Burst), so it has nothing to fear from a bang:
- Magmin: rides a keg of black powder like a pony, one leg kicked out, a fistful of fire flung up in its left hand and one
  burning fingertip of the right on the fuse. Plates of cooled crust with molten seams between them, a pot belly, a
  furnace of a mouth, ember eyes, a mane of flames.
- Keg: staves, riveted hoops, a skull and crossbones on the head, chocks under it, a leak of powder from a sprung stave.
- Goblin sapper: down on its knees and elbows in front, goggles pushed up, eyes screwed shut, both hands clamped on its ears.

Base: flagstones, a pile of round bombs, a crate of more in straw, and the footprints that the magmin melted into the stone
on its way in.

Engraved HP 9 (SRD 5.1 Magmin).

Conventions: millimetres, z = 0 at the base top, the magmin faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import gaussian_filter
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.yokai_kit import A, axes, finish, ground, merge, new_field, rod

META = {"name": "Magmin", "diam": 25.0, "size": "S", "height": 19.7, "color": (186, 104, 72)}
TAGS = {"category": "monster", "race": "magmin", "creature_type": "elemental", "role": "arsonist",
        "weapons": ["ignited touch"], "gear": ["powder keg", "bombs"], "armor": "none",
        "features": ["magma body", "flame mane", "cracked crust", "grin", "lit fuse", "goblin sapper", "melted footprints"],
        "pose": "riding a powder keg, lighting its fuse"}
HEAD_TOP = None

KEG = Local(A(0.1, 2.3, 4.35), rot_matrix(0, 0, -10))   # local y along the keg, its head at -y
HALF, R_END, R_MID = 4.7, 2.95, 3.55
FUSE = A(-1.75, -4.1, 11.3)                             # burning end of the fuse


def _local(L, X, Y, Z):
    q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
    return [(L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2]) / L.s for i in range(3)]


_N1 = Noise3(1.0, 501)


def _LICK(X, Y, Z, w):
    """Lengthwise ribs in a flame, deeper on a thick one."""
    n = _N1(1.5 * X, 1.5 * Y - 0.35 * Z, 0.3 * Z)
    return config.fdm_pick(0.27, 0.0) * np.clip(w - 0.6, 0, 0.5) * (1 - 2.6 * np.minimum(np.abs(n), 0.5))


def _flame(f, p, d, ln, w, bend=(0, 0, 1.0), ph=0.0, k=0.25, fork=0.0, sway=0.11):
    """A tongue of flame: swells from its root, sways and thins to a point that licks toward `bend`."""
    d, b = _n(d), _n(bend)
    s = _n(np.cross(d, (0.3, 1.0, 0.25)))
    s = s * math.cos(ph) + np.cross(d, s) * math.sin(ph)
    P = [A(p) + d * ln * (t - 0.4 * t * t) + b * ln * 0.55 * t * t + s * ln * sway * math.sin(5.6 * t) * (0.5 + 0.8 * t) for t in np.linspace(0, 1, 7)]
    tip = config.fdm_pick(0.33, 0.57)
    f.add(Displace(_limb(P, [max(w * q, tip) for q in (0.88, 1.02, 0.98, 0.84, 0.62, 0.38, 0.1)], 5), lambda X, Y, Z: _LICK(X, Y, Z, w), 0.25), k=k)
    if fork:
        q = P[3]
        e = _n(P[4] - P[2]) + s * fork
        Q = [q, q + e * ln * 0.16 + b * ln * 0.02, q + e * ln * 0.25 + b * ln * 0.12, q + e * ln * 0.27 + b * ln * 0.24]
        f.add(_limb(Q, [max(w * v, tip) for v in (0.6, 0.5, 0.32, 0.1)], 5), k=0.12)
    return P


# ------------------------------------------------------------------ the keg
def _keg(f):
    pick = config.fdm_pick
    L = KEG
    k = pick(15, 11)

    def rad(y):
        return R_MID - (R_MID - R_END) * (y / HALF) ** 2
    grain = Noise3(1.0, 31)

    def fn(X, Y, Z):
        x, y, z = _local(L, X, Y, Z)
        a, r = np.arctan2(z, x), np.sqrt(x * x + z * z)
        R = rad(np.clip(y, -HALF, HALF))
        w = 2 * math.pi * R / k
        j = np.abs(((a * k / (2 * math.pi)) % 1.0) - 0.5) * w
        joint = pick(0.24, 0.2) * np.exp(-((w / 2 - j) / pick(0.15, 0.24)) ** 2)
        if config.FDM:
            joint = joint * np.clip((HALF - 0.7 - np.abs(y)) / 0.3, 0, 1)  # whole rim
        g = pick(0.05, 0.0) * grain(3.2 * a * 1.4, 0.35 * y, 3.0 * r)
        d = smax(r - R + joint + g, np.abs(y) - HALF, 0.15)
        head = smax(r - (R - pick(0.65, 1.25)), HALF - pick(0.55, 0.45) - np.abs(y), 0.12)  # sunk heads
        plank = pick(0.12, 0.0) * np.exp(-((((x + 0.75) % 1.5) - 0.75) / 0.09) ** 2) * (r < R - 0.7)
        return np.maximum(d, -head) * 0.9 + plank
    f.add(Func(fn, L.c - 6.2, L.c + 6.2), k=0.0)
    for y0 in (-3.95, -1.9, 1.9, 3.95):
        R = rad(y0)

        def hoop(X, Y, Z, y0=y0):
            x, y, z = _local(L, X, Y, Z)
            r = np.sqrt(x * x + z * z)
            return smax(np.abs(r - rad(y)) - pick(0.27, 0.34), np.abs(y - y0) - pick(0.42, 0.5), 0.12) * 0.95
        f.add(Func(hoop, L.c - 6.2, L.c + 6.2), k=0.02)
        for a in (0.35, 0.62, 2.6, 3.9, 5.2):
            f.add(Sphere(L.p(((R + 0.25) * math.cos(a), y0, (R + 0.25) * math.sin(a))), pick(0.24, 0.34)), k=0.03)
    # skull and crossbones on the head
    y = -HALF + pick(0.5, 0.42)
    e = lambda x, z, rx, rz, d=0.42, dy=0.0: L.ell((x, y + dy, z), (rx, d, rz))  # noqa: E731
    for s in (-1, 1):
        a, b = A(s * 1.55, y, -1.65), A(-s * 1.55, y, 0.15)
        f.add(L.cone(a, b, pick(0.27, 0.34)), k=0.03)
        for q, dx, dz in ((a, s * 0.2, 0.26), (a, -s * 0.12, -0.24), (b, -s * 0.2, -0.24), (b, s * 0.1, 0.26)):
            f.add(L.sphere(q + A(dx, 0, dz), pick(0.33, 0.4)), k=0.04)
    f.add(e(0, 0.65, 1.2, 1.1, 0.62), k=0.03)
    f.add(e(0, -0.35, 0.72, 0.6, 0.56), k=0.12)
    for s in (-1, 1):
        f.sub(e(s * 0.5, 0.52, 0.34, 0.38, 0.5, -0.6), k=0.05)
        f.sub(L.cone((s * 0.17, y - 0.62, -0.5), (s * 0.17, y - 0.62, -0.95), pick(0.1, 0.12)), k=0.03)
    f.sub(L.cone((0, y - 0.66, -0.02), (0, y - 0.62, -0.18), 0.17), k=0.03)
    # chocks
    for y0 in (-2.9, 2.9):
        for s in (-1, 1):
            c = L.p((s * 2.55, y0, 0))
            c[2] = 0.75
            f.add(Displace(Box(c, (1.35, 0.62, 0.95), 0.1, L.R @ rot_matrix(0, s * -24, 0)), lambda X, Y, Z: 0.05 * grain(0.6 * X, 2 * Y, 3 * Z), 0.06), k=0.04)
    # bung, fuse and its fire
    b = L.p((0.0, -3.0, rad(-3.0)))
    f.add(Cone(b - A(0, 0, 0.3), b + A(0, 0, 0.45), 0.85, 0.7), k=0.05)
    pts = [b + A(0, 0, 0.3), b + A(0.35, -0.3, 1.3), b + A(0.9, -1.1, 1.9), b + A(0.5, -2.1, 2.3), b + A(-0.7, -2.0, 2.7), FUSE + A(0.35, 0.35, -0.5), FUSE]
    f.add(rod(pts, [0.42] * 7, 6), k=0.06)
    f.add(Sphere(FUSE, 0.55), k=0.05)
    _flame(f, FUSE, A(0.35, -0.5, 1.0), 2.6, 0.6, (0, 0.2, 1.0), 0.4, 0.08)
    for o in (A(1.0, -0.4, -0.25), A(0.2, -1.0, -0.5), A(-0.75, -0.75, 0.15), A(0.85, 0.35, 0.5))[:pick(4, 2)]:  # sparks
        o = _n(o)
        f.add(Cone(FUSE + o * 0.3, FUSE + o * 1.15, 0.36, pick(0.3, 0.5)), k=0.05)


def _powder(g, seed):
    """Black powder run out of the sprung stave, a grainy heap with a trail to the bombs."""
    n = Noise3(0.42, seed + 3)
    grit = lambda X, Y, Z: config.fdm_pick(0.17, 0.08) * n(X, Y, Z)  # noqa: E731
    g.add(Displace(Cone(A(-1.9, -3.5, -0.5), A(-1.9, -3.4, 0.85), 2.1, 0.35), grit, 0.2), k=0.4)
    P = [A(-1.9, -4.0, 0.1), A(-1.2, -6.2, 0.1), A(-2.4, -8.0, 0.1), A(-4.2, -8.0, 0.1), A(-5.6, -6.4, 0.1)]
    g.add(Displace(_limb(P, [1.0, 0.75, 0.6, 0.65, 0.8], 6), grit, 0.2), k=0.3)


# ------------------------------------------------------------------ the magmin
def _hand(f, wr, d, side, spread, s=1.0, curl=0.0, r=0.42):
    """Three thick fingers and a thumb from the wrist along d; `side` points to the thumb."""
    d = _n(d)
    side = _n(side - d * float(side @ d))
    pn = np.cross(d, side)
    f.add(Ellipsoid(wr + d * 0.65 * s, A(0.95, 0.95, 0.62) * s, np.stack([side, d, pn], 1)), k=0.25)
    tips = []
    r = max(r * s, config.fdm_pick(0.31, 0.66))
    for i in (-1, 0, 1):
        b = wr + d * 1.15 * s + side * i * 0.62 * s
        e = _n(d + side * i * spread)
        m = b + e * 0.95 * s
        t = m + _n(e + pn * curl) * 0.95 * s
        f.add(_limb([b, m, t], [r * 1.1, r * 1.08, r * 0.8], 5), k=0.08)
        tips.append(t)
    b = wr + d * 0.4 * s + side * 0.7 * s
    f.add(_limb([b, b + (side * 0.75 + d * 0.3) * s, b + (side * 0.95 + d * 1.05 + pn * curl * 0.5) * s], [r * 1.15, r * 1.05, r * 0.8], 5), k=0.12)
    return tips


HD = Local(A(-0.25, 1.0, 16.9), rot_matrix(6, 7, -9))


def _plates(m, seed):
    """Crust: every plate a cell of a random 3-D Voronoi pattern, slightly domed, with a molten seam round it."""
    pick = config.fdm_pick
    rng = np.random.default_rng(seed)
    lo, hi = A(-8, -7, 3), A(8, 8, 22)
    s = pick(1.75, 2.2)
    G = np.stack(np.meshgrid(*[np.arange(lo[i], hi[i], s) for i in range(3)], indexing="ij"), -1).reshape(-1, 3)
    C = G + rng.uniform(-0.42, 0.42, G.shape) * s
    X, Y, Z = m.grid()
    band = np.abs(m.d) < 1.0
    P = np.stack([np.broadcast_to(q, m.d.shape)[band] for q in (X, Y, Z)], 1)
    # take the pattern at the nearest surface point, so the seams cut straight in and leave no flakes
    N = np.stack([q[band] for q in np.gradient(gaussian_filter(np.clip(m.d, -3, 3), 2.0), m.h)], 1)
    P = P - N * (m.d[band] / np.maximum((N ** 2).sum(1), 0.3))[:, None]
    n1 = Noise3(0.9, seed + 2)
    W = P + 0.22 * np.stack([n1(P[:, 0] + o, P[:, 1], P[:, 2]) for o in (0, 11, 23)], 1)
    d, i = cKDTree(C).query(W, k=2, workers=-1)
    gap = 0.5 * (d[:, 1] ** 2 - d[:, 0] ** 2) / np.linalg.norm(C[i[:, 0]] - C[i[:, 1]], axis=1)  # distance to the seam
    lift = rng.uniform(-0.09, 0.07, len(C))[i[:, 0]]
    q = np.clip(gap / pick(0.34, 0.42), 0, 1)
    fade = 1 - np.clip((HD.p((0, 0, 0))[2] - 1.9 - P[:, 2]) / -1.2, 0, 1) * np.clip((0.5 - P[:, 1]) / 1.0, 0, 1) * 0.8  # calmer round the face
    seam = pick(0.4, 0.3) * (1 - np.sqrt(np.maximum(1 - (1 - q) ** 2, 0))) * 1.25
    m.d[band] += (fade * (seam - 0.14 - lift) + 0.04 * n1(3 * P[:, 0], 3 * P[:, 1], 3 * P[:, 2])).astype(np.float32)
    m.d = gaussian_filter(np.clip(m.d, -3, 3), 0.7)
    m.d[m.d >= 2.9] = 1e3


def _magmin(f, m, rng, seed):
    global HEAD_TOP
    pick = config.fdm_pick
    # ---- body: a pot belly sat down on the keg
    m.add(Ellipsoid(A(0, 2.7, 9.6), (2.9, 2.5, 1.9)), k=0)
    m.add(Ellipsoid(A(0.05, 1.7, 10.7), (2.95, 2.85, 2.5)), k=0.8)
    m.add(Ellipsoid(A(0, 2.4, 13.0), (2.75, 2.0, 1.75)), k=1.0)
    for s in (-1, 1):
        m.add(Ellipsoid(A(s * 2.2, 2.2, 13.6), (1.35, 1.25, 1.2)), k=0.4)
    # legs
    legs = ((-1, A(-1.7, 1.9, 9.2), A(-4.55, -0.2, 9.1), A(-4.75, 0.5, 5.7), A(-0.25, -1.0, -0.12)),
            (1, A(1.7, 1.9, 9.3), A(4.7, -0.6, 10.2), A(6.3, -3.5, 8.6), A(0.35, -0.35, 1.0)))
    toes = []
    for s, hip, kn, an, toe in legs:
        m.add(_limb([hip, (hip + kn) / 2 + A(0, 0, 0.2), kn], [1.75, 1.6, 1.2], 6), k=0.5)
        m.add(_limb([kn, kn * 0.5 + an * 0.5, an], [1.2, 1.2, 0.95], 6), k=0.25)
        toe = _n(toe)
        sole = _n(an - kn)
        sd = _n(np.cross(toe, sole))
        c = an + toe * 0.7 + sole * 0.35
        m.add(Ellipsoid(c, (1.15, 1.6, 0.8), np.stack([sd, toe, np.cross(sd, toe)], 1)), k=0.35)
        toes.append((c, toe, sd))
    # arms
    la = [A(2.5, 2.2, 13.8), A(5.0, 2.1, 14.3), A(5.9, 1.2, 17.0)]
    ra = [A(-2.5, 2.0, 13.6), A(-5.0, 0.0, 12.9), A(-3.9, -2.4, 12.8)]
    for P in (la, ra):
        m.add(_limb([P[0], (P[0] + P[1]) / 2, P[1]], [1.2, 1.1, 0.98], 6), k=0.4)
        m.add(_limb([P[1], P[1] * 0.45 + P[2] * 0.55, P[2]], [0.98, 1.1, 0.78], 6), k=0.2)
    # head
    H = HD
    m.add(H.ell((0, 0.2, 0.5), (2.85, 2.6, 2.3)), k=0.35)
    m.add(H.ell((0, -0.35, -1.0), (2.75, 2.25, 1.6)), k=0.5)
    _plates(m, seed)
    for c, toe, sd in toes:
        for i in (-1, 0, 1):
            p = c + toe * 1.0 + sd * i * 0.78
            m.add(Cone(p, p + _n(toe + sd * i * 0.35) * 0.95, 0.6, pick(0.45, 0.52)), k=0.12)
    # ---- hands, smooth and hot
    _hand(m, la[2], la[2] - la[1], A(-1.0, -0.5, 0), 0.55, 1.05, 0.25)
    wr = ra[2]
    d = _n(FUSE - wr + A(0, 0.2, 0.1))
    m.add(Ellipsoid(wr + d * 0.5, (0.85, 0.85, 0.8)), k=0.25)
    tip = FUSE + A(-0.35, 0.2, 0.35)
    m.add(_limb([wr + d * 0.7, wr * 0.45 + tip * 0.55 + A(0, 0, 0.3), tip], [0.52, 0.46, pick(0.38, 0.5)], 5), k=0.08)  # pointing finger
    for i, o in enumerate((A(-0.45, -0.45, -0.35), A(-0.55, 0.1, -0.7))):  # the others curled
        b = wr + d * 0.9 + o
        m.add(_limb([b, b + d * 0.5 + A(0, 0, -0.35), b + d * 0.05 + A(0.2, 0.1, -0.7)], [0.46, 0.45, pick(0.38, 0.5)], 5), k=0.06)
    b = wr + d * 0.5 + A(0.35, 0.45, -0.35)
    m.add(_limb([b, b + d * 0.6 + A(0.1, 0.1, -0.35)], [0.48, 0.42], 3), k=0.08)
    # ---- the face
    m.add(H.ell((0, -2.0, 1.15), (2.0, 0.7, 0.55)), k=0.3)
    for s in (-1, 1):
        m.add(H.ell((s * 1.75, -1.55, -0.35), (0.85, 0.75, 0.65)), k=0.3)  # bunched cheek
        m.sub(H.ell((s * 1.08, -2.65, 0.68), (0.98, 1.0, 0.84), rot_matrix(0, s * 18, 0)), k=0.1)
        m.add(H.sphere((s * 1.05, -1.98, 0.6), 0.68), k=0.03)  # ember of an eye
        m.sub(H.sphere((s * 0.9, -2.72, 0.55), 0.24), k=0.03)
        a = [H.p(q) for q in ((s * 0.32, -2.5, 1.2), (s * 1.0, -2.45, 1.78), (s * 1.8, -1.95, 2.2), (s * 2.4, -1.45, 2.8))]
        m.add(_limb(a, [0.36, 0.42, 0.42, pick(0.32, 0.52)], 5), k=0.12)  # brow, licking up like a flame
        m.sub(H.sphere((s * 0.22, -2.75, 0.1), 0.16), k=0.05)  # nostril slits
    mouth = [H.p(q) for q in ((-2.05, -1.65, -0.2), (-1.35, -2.25, -0.95), (0, -2.55, -1.3), (1.35, -2.25, -0.95), (2.05, -1.65, -0.2))]
    m.sub(_limb(mouth, pick([0.2, 0.62, 0.85, 0.62, 0.2], [0.2, 0.55, 0.7, 0.55, 0.2]), 6), k=0.08)
    lip = lambda q, dz, r: _limb([H.p(A(x) + A(0, 0.05, z)) for x, z in zip(q, dz)], r, 6)  # noqa: E731
    arc = ((-2.1, -1.6, -0.15), (-1.35, -2.15, -0.95), (0, -2.45, -1.3), (1.35, -2.15, -0.95), (2.1, -1.6, -0.15))
    m.add(lip(arc, (0.1, -0.7, -0.98, -0.7, 0.1), pick([0.25, 0.32, 0.36, 0.32, 0.25], [0.45, 0.56, 0.62, 0.56, 0.45])), k=pick(0.08, 0.2))
    for i, x in enumerate((-1.35, -0.72, -0.05, 0.62, 1.28)):  # teeth of slag, uneven
        y, z = -2.3 + 0.2 * x * x, -1.25 + 0.2 * x * x
        if config.FDM and i in (1, 3):  # room for the mouth to stay open
            continue
        up = i % 2 == 0
        a, b = (x, y, z + 0.8), (x + 0.05, y - 0.02, z + 0.12)
        c, e = (x, y, z - 0.85), (x, y, z - 0.18)
        p, q = (a, b) if up else (c, e)
        m.add(H.cone(p, q, pick(0.55, 0.68), pick(0.32, 0.58)), k=0.03)
    # ---- mane of flames, blown back
    root = H.p((0, 0.3, 1.8))
    m.add(H.ell((0, 0.7, 1.7), (2.2, 2.1, 1.3)), k=0.3)
    F = []
    for ring, (n, r, z, ln, w) in enumerate(((4, 0.75, 2.4, 6.6, 1.35), (8, 1.85, 1.8, 4.7, 1.12), (pick(8, 6), 2.45, 0.7, 3.2, 0.9))):
        for i in range(n):
            a = 2 * math.pi * (i + 0.5 * (ring % 2)) / n + rng.uniform(-0.15, 0.15) - math.pi / 2
            if ring == 2 and math.sin(a) < 0.1:
                continue
            p = H.p((r * math.cos(a), 0.5 + r * 0.85 * math.sin(a), z))
            out = H.R @ A(math.cos(a), math.sin(a) + 0.35, 0)
            q = 1.0 - 0.28 * max(-math.sin(a), 0)
            F.append((p, out * (0.35 + 0.25 * ring) + A(0, 0, 1.0 - 0.2 * ring), ln * q * rng.uniform(0.85, 1.15), w, rng.uniform(0, 6.28), i == 1 and ring < 2))
    for p, d, ln, w, ph, fk in F:
        _flame(m, p, d, ln, w, (0.12, 0.55, 1.0), ph, 0.2, 0.6 if fk else 0.0)
    HEAD_TOP = float(H.p((0, 0.2, 2.8))[2])
    # fire in the raised hand, and licks from the shoulders, elbow, knee and back
    pm = la[2] + _n(la[2] - la[1]) * 1.6
    m.add(Ellipsoid(pm + A(0, 0, 0.9), (1.25, 1.25, 1.4)), k=0.25)
    for i in range(5):  # a ball of fire: one tall tongue with the others wrapped round it
        a = 2 * math.pi * i / 5 + 0.3
        o = A(math.cos(a), math.sin(a), 0)
        _flame(m, pm + o * 0.7 + A(0, 0, 0.9), o * 0.35 + A(0, 0, 1.0), (3.0, 2.3, 3.2, 2.5, 2.8)[i], 0.72, A(0, 0.4, 1.0) - o * 0.5, a, 0.15)
    _flame(m, pm + A(0, 0, 1.4), A(0, 0, 1.0), 4.6, 1.0, (0, 0.5, 1.0), 0.5, 0.2)
    for p, d, ln, w in ((A(2.6, 2.9, 14.4), A(0.4, 0.6, 1.0), 2.3, 0.6), (A(-2.7, 2.7, 14.3), A(-0.4, 0.6, 1.0), 2.6, 0.62), (A(-5.4, 0.3, 13.2), A(-0.8, 0.4, 0.8), 2.1, 0.55),
                        (A(5.0, -0.3, 10.9), A(0.4, 0.5, 1.0), 2.2, 0.58), (A(0.5, 4.2, 13.2), A(0.1, 1.0, 0.6), 2.6, 0.7), (A(-0.9, 4.7, 11.0), A(-0.2, 1.0, 0.4), 2.3, 0.65), (A(1.1, 4.8, 9.8), A(0.2, 1.0, 0.3), 1.9, 0.6)):
        _flame(m, p, d, ln, w, (0, 0.4, 1.0), 1.0, 0.25)
    # ---- drips of melt down the sides of the keg
    for x, y, ln in ((-2.4, 2.4, 2.6), (2.5, 1.6, 2.9), (-2.4, 0.9, 1.5)):
        s = 1 if x > 0 else -1
        a0 = math.acos(min(abs(x) / 3.6, 1))
        P = [KEG.p((s * (R_MID + 0.12) * math.cos(a0 - t * ln / R_MID), y - 0.2, (R_MID + 0.12) * math.sin(a0 - t * ln / R_MID))) for t in np.linspace(0, 1, 5)]
        m.add(_limb(P, [0.75, 0.55, 0.42, 0.42, 0.56], 5), k=0.4)
    f.d = np.minimum(f.d, m.d)


# ------------------------------------------------------------------ the goblin
def _goblin(f, seed):
    """A sapper down on knees and elbows with its back to the keg."""
    pick = config.fdm_pick
    G = Local(A(4.7, -6.2, 0.15), rot_matrix(0, 0, 14))
    p = G.p
    n1 = Noise3(0.9, seed + 40)
    lm = lambda q, r, n=5: _limb([p(x) for x in q], r, n)  # noqa: E731
    fold = lambda X, Y, Z: pick(0.12, 0.06) * n1(X, Y, Z)  # noqa: E731
    f.add(Displace(lm([(0, 2.6, 2.7), (0, 1.3, 3.2), (0, -0.2, 2.8)], [1.65, 1.6, 1.35], 6), fold, 0.15), k=0.15)  # humped back
    for s in (-1, 1):
        f.add(Displace(lm([(s * 1.0, 2.7, 2.3), (s * 1.85, 1.2, 1.1), (s * 1.75, 0.9, 0.85)], [1.2, 1.0, 0.9]), fold, 0.15), k=0.2)
        f.add(lm([(s * 1.75, 0.9, 0.8), (s * 1.6, 2.4, 0.6), (s * 1.5, 3.3, 0.7)], [0.85, 0.7, 0.62]), k=0.12)  # shin along the ground
        f.add(G.ell((s * 1.5, 3.6, 0.75), (0.6, 0.6, 0.85)), k=0.12)  # boot
        f.add(Torus(p((s * 1.52, 3.0, 0.68)), G.R @ A(0, 1.0, 0), 0.68, pick(0.22, 0.32)), k=0.05)
    f.add(Torus(p((0, 1.95, 2.95)), G.R @ A(0, 1.0, -0.35), 1.68, pick(0.34, 0.45)), k=0.05)  # belt
    for s in (-1, 1):  # braces, buttoned to the belt
        f.add(lm([(s * 1.0, -0.6, 3.75), (s * 0.55, 0.4, 4.55), (-s * 0.2, 1.3, 4.75), (-s * 0.75, 2.1, 4.35)], [pick(0.3, 0.42)] * 2, 6), k=0.05)
    f.add(G.box((-1.35, 1.7, 3.95), (0.62, 0.5, 0.5), 0.15, rot_matrix(0, -35, 0)), k=0.05)  # pouch
    f.add(G.box((-1.4, 1.7, 4.25), (0.68, 0.56, 0.22), 0.1, rot_matrix(0, -35, 0)), k=0.03)
    f.add(lm([(0.7, 2.4, 4.3), (1.0, 1.3, 4.75), (1.3, 0.2, 4.6)], [0.36, 0.36, 0.36], 4), k=0.05)  # mallet across its back
    f.add(G.box((1.32, 0.1, 4.55), (0.55, 0.62, 0.95), 0.12, rot_matrix(0, 20, 0)), k=0.04)
    # head, up just far enough to show the face
    H = Local(p((0, -1.8, 2.95)), G.R @ rot_matrix(-15, 0, 0), 1.06)
    f.add(H.ell((0, 0.1, 0.35), (1.75, 1.6, 1.45)), k=0.2)
    f.add(H.ell((0, -0.5, -0.7), (1.3, 1.15, 0.85)), k=0.3)
    f.add(_limb([H.p((0, -1.35, 0.4)), H.p((0, -2.0, 0.1)), H.p((0, -2.25, -0.12))], [0.3, 0.38, pick(0.4, 0.5)], 5), k=0.12)  # nose
    f.sub(H.ell((0, -1.75, -0.86), (1.08, 0.62, 0.52)), k=0.06)
    f.add(H.box((0, -1.3, -0.86), (0.92, 0.25, 0.4), 0.08), k=0.03)  # gritted teeth
    if not config.FDM:
        f.sub(H.cone((-0.95, -1.6, -0.86), (0.95, -1.6, -0.86), 0.12), k=0.02)
        for x in (-0.56, -0.18, 0.18, 0.56):
            f.sub(H.cone((x, -1.6, -0.45), (x, -1.6, -1.25), 0.11), k=0.02)
    for s in (-1, 1):
        f.add(H.ell((s * 0.75, -1.25, 0.3), (0.55, 0.45, 0.45)), k=0.08)  # eye screwed shut
        f.sub(_limb([H.p((s * 0.3, -1.72, 0.12)), H.p((s * 0.75, -1.78, 0.3)), H.p((s * 1.25, -1.45, 0.2))], [0.12, 0.14, 0.1], 4), k=0.04)
        f.add(_limb([H.p((s * 0.36, -1.5, 1.02)), H.p((s * 0.85, -1.5, 0.92)), H.p((s * 1.42, -1.1, 0.6))], [0.24, 0.27, pick(0.24, 0.4)], 5), k=0.08)  # brow
        f.add(H.ell((s * 1.0, -1.15, -0.35), (0.5, 0.45, 0.42)), k=0.12)
        # goggles on the forehead
        c = H.p((s * 0.72, -0.95, 1.5))
        o = _n(H.R @ A(s * 0.25, -1.0, 0.85))
        f.add(Cone(c - o * 0.3, c + o * 0.2, 0.62), k=0.04)
        f.add(Torus(c + o * 0.62, o, pick(0.5, 0.42), pick(0.24, 0.5)), k=0.03)
        f.add(_limb([H.p((s * 1.2, -0.75, 1.35)), H.p((s * 1.72, 0.1, 0.95)), H.p((s * 1.2, 1.3, 0.8)), H.p((0, 1.72, 0.7))], [0.3, 0.33, 0.33, 0.33], 5), k=0.05)
        # long ear, bent down under the hand
        E = H.p((s * 1.5, 0.0, 0.3))
        f.add(FlatCone(E, H.p((s * 4.0, 0.75, 0.95)), 0.85, pick(0.36, 0.62), pick(0.74, 1.25), side=H.R @ A(0.0, 0.35, 1.0), rr=0.25), k=0.15)
        # arm: elbow on the ground, hand clamped on the ear
        el = (s * 2.55, -1.9, 0.75)
        hp = (s * 2.15, -2.0, 2.85)
        f.add(Displace(lm([(s * 1.2, 0.1, 2.9), (s * 2.2, -0.7, 1.7), el], [0.95, 0.85, 0.75]), fold, 0.15), k=0.2)
        f.add(lm([el, hp], [0.72, 0.52], 4), k=0.12)
        f.add(Torus(p(A(el) * 0.35 + A(hp) * 0.65), _n(p(hp) - p(el)), 0.55, pick(0.25, 0.34)), k=0.05)
        f.add(G.ell((s * 2.05, -2.0, 3.25), (0.5, 0.75, 0.72)), k=0.12)
        for j in range(3):
            y = -2.45 + 0.52 * j
            f.add(lm([(s * 2.15, y, 3.5), (s * 2.05, y + 0.12, 4.1), (s * 1.65, y + 0.25, 4.4)], [pick(0.32, 0.52)] * 3, 4), k=pick(0.04, 0.12))


# ------------------------------------------------------------------ the floor
def _bomb(g, c, r, d, lit=1.0):
    pick = config.fdm_pick
    d = _n(d)
    g.add(Sphere(c, r), k=0.04)
    g.add(Cone(c + d * r * 0.85, c + d * (r + 0.22), 0.52), k=0.03)
    g.add(rod([c + d * r, c + d * (r + 0.75), c + d * (r + 1.1) + A(0.35, 0.1, 0.0) * lit, c + d * (r + 1.0) + A(0.95, 0.2, 0.0) * lit], [pick(0.33, 0.57)] * 4, 4), k=0.04)
    if not config.FDM:
        g.add(Torus(c, np.cross(d, (0.2, 0.5, 0.8)), r - 0.03, 0.14), k=0.05)  # casting seam


def _floor(g, rng, seed):
    pick = config.fdm_pick
    g.add(ground(base_dims(META["diam"])[2], "flagstone", seed, 0.12, pick(1.3, 1.0)))
    _powder(g, seed)
    r = 1.3
    for x, y in ((-8.0, -4.9), (-6.0, -6.9), (-5.4, -4.2)):
        _bomb(g, A(x, y, r), r, A(-0.3, -0.8, 0.45) if y < -6 else (A(-0.9, -0.1, 0.4) if x < -7 else A(0.3, 0.5, 0.8)))
    _bomb(g, A(-6.5, -5.35, 3.2), r, A(0.1, -0.35, 1.0))
    # crate of bombs in straw
    L = Local(A(-7.6, 3.0, 1.75), rot_matrix(0, 0, 24))
    w, d, h = 1.95, 2.4, 1.75
    n2 = Noise3(0.8, seed + 8)

    def crate(X, Y, Z):
        x, y, z = _local(L, X, Y, Z)
        q = np.maximum(np.maximum(np.abs(x) - w, np.abs(y) - d), np.abs(z) - h)
        gap = np.abs(((z + h) % 1.17) - 0.02)
        q = q + pick(0.2, 0.12) * np.exp(-(np.minimum(gap, 1.17 - gap) / 0.13) ** 2) + 0.05 * n2(X, Y, 4 * Z)
        inner = np.maximum(np.maximum(np.abs(x) - w + pick(0.65, 1.1), np.abs(y) - d + pick(0.65, 1.1)), h - 1.0 - z)
        return smax(q, -inner, 0.08) * 0.9
    g.add(Func(crate, L.c - 3.6, L.c + 3.6), k=0.03)
    for sx in (-1, 1):
        for sy in (-1, 1):
            g.add(L.box((sx * w, sy * d, 0), (0.42, 0.42, h + 0.08), 0.08), k=0.02)
    _bomb(g, L.p((-0.2, 0.75, 1.55)), 1.1, A(-0.3, 0.2, 1.0), 0.6)
    _bomb(g, L.p((0.2, -1.15, 1.35)), 1.05, A(0.5, -0.4, 0.8), 0.6)
    for i in range(pick(14, 6)):  # straw
        a = rng.uniform(0, 6.28)
        c = L.p((rng.uniform(-1.2, 1.2), rng.uniform(-1.8, 1.8), 0.95))
        o = A(math.cos(a), math.sin(a), rng.uniform(0.0, 0.5))
        g.add(rod([c - o * 0.9, c + o * 0.6 + A(0, 0, 0.35), c + o * 1.6 + A(0, 0, -0.1)], [0.31, 0.31, 0.31], 4), k=0.05)
    # footprints melted into the stone
    for i, (x, y, yaw) in enumerate(((7.9, 6.6, 60), (5.9, 4.9, 48), (8.3, 2.9, 40))):
        M = Local(A(x, y, 0.45), rot_matrix(0, 0, yaw))
        g.add(M.ell((0, 0, -0.15), (1.35, 1.75, 0.6)), k=0.5)
        for j in (-1, 0, 1):
            g.add(M.ell((j * 0.85, -1.7 + 0.2 * abs(j), -0.15), (0.65, 0.75, 0.55)), k=0.3)
        g.sub(M.ell((0, 0.1, 0.45), (0.85, 1.25, 0.6)), k=0.15)
        for j in (-1, 0, 1) if not config.FDM else ():
            g.sub(M.sphere((j * 0.85, -1.75 + 0.2 * abs(j), 0.32), 0.34), k=0.12)


def build(seed=1009):
    rng = np.random.default_rng(seed)
    g = new_field(META["diam"], 7.0, config.fdm_pick(0.085, 0.088))
    f = new_field(META["diam"], 28.5, config.fdm_pick(0.085, 0.088))
    m = new_field(META["diam"], 28.5, config.fdm_pick(0.085, 0.088))
    _keg(f)
    _magmin(f, m, rng, seed)
    del m
    _goblin(f, seed)
    _floor(g, rng, seed)
    merge(f, g)
    return finish(f, META["diam"])


def measure_height(m):
    """Crown of the head above the base top (flames excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/magmin.py",
#  "items": [
#   {"id": "detail:magmin", "name": "Magmin", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.7, "preview": "dnd-minis/previews/detail/magmin.jpg", "hp": 9, "armor_class": 14, "challenge": 0.5, "stat_block": "Magmin (SRD 5.1)", "engraved": "HP 9",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["fire"],
#     "environment": ["caves", "desert", "laboratory", "mountain", "plane-of-fire"],
#     "features": ["cracked crust", "flame mane", "goblin sapper", "grin", "lit fuse", "magma body", "melted footprints"],
#     "gear": ["bombs", "powder keg"],
#     "immunity": ["fire"],
#     "pose": ["riding a powder keg, lighting its fuse"],
#     "race": ["magmin"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["arsonist"],
#     "weapons": ["ignited touch"]}}
#  ]}
# ///

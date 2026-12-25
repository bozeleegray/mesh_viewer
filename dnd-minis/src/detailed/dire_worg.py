"""Dire Worg, Huge, on the 50 mm Large base like the other Huge figures: the giant forebear of the worgs, up on a crag
over a wrecked war wagon, head swung round and jaws open at whoever comes next.

Kept distinct from the Worg (a harnessed goblin mount, stalking) and the Dire Wolf: half as large again, bare of any
harness, reared up with both forepaws on the rock, narrow-eyed under a heavy scowl, with a mane like a lion's.

Body: the Black Shuck's lofted kit (`loft.Loft`, `muscle`, `lock`; `black_shuck._head`, `_paw`) in a new pose, with
heavier shoulders, a short thick neck, and lids and brows built over the saucer eyes until only a slit is left. The face
is meshed on a finer grid than the rest and set into it. Three old claw scars cross the left haunch.
Coat: flat, S-curved locks: a deep mane from the skull to behind the shoulders, bristling hackles down the spine,
breeches, belly fringe and a brush held out behind.

Base: a split crag (`thunderbird._shard`), a wagon wheel broken against it, a snapped axle, a spear driven into the
ground, a dented helmet and the skull of the last owner.

No SRD stat block, so the base carries the name only. The size (Huge) is as listed on aidedd.org for
the 2024 rules; it was not checked against the book.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold
from scipy.ndimage import label, map_coordinates

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smax
from detailed.black_shuck import _head, _paw
from detailed.canine import _n, _smoothstep
from detailed.loft import Loft, cord, lock, muscle, no_specks
from detailed.parts import bone_ops, skull_ops
from detailed.thunderbird import _shard

META = {"name": "Dire Worg", "diam": 50.0, "size": "L", "height": 36.0, "color": (118, 104, 92)}
TAGS = {"category": "monster", "race": "worg", "creature_type": "fey", "role": "pack lord",
        "weapons": ["bite", "claws"], "gear": [], "armor": "none",
        "features": ["heavy mane", "raised hackles", "narrow eyes", "bared fangs", "scars", "crag", "broken wagon wheel",
                     "spear", "helmet", "skull"],
        "pose": "forepaws up on a crag, head turned, jaws open"}
HEAD_TOP = None
# x, y, radius, height, lean x, lean y
CRAG = ((5.2, -12.4, 4.6, 7.4, -4, 5), (-5.0, -13.2, 4.8, 10.0, -5, -6), (0.4, -9.8, 4.4, 5.6, 4, 0), (-10.6, -10.4, 2.9, 5.0, 0, -12),
        (0.6, -17.6, 3.1, 3.6, -8, 3), (10.8, -12.6, 2.2, 3.2, -4, 12), (-7.6, -4.8, 2.4, 2.6, 8, -6))


def _ground(f, H, R_top, seed, level):
    """Trampled earth with stones, level under the hind paws."""
    n1, n2, n3 = Noise2(5.0, seed), Noise2(1.5, seed + 1), Noise2(0.6, seed + 2)
    R = R_top - 0.25

    def fn(X, Y, Z):
        h = 0.75 + 0.3 * n1(X, Y) + 0.18 * n2(X, Y) + 0.09 * n3(X, Y)
        for px, py, pr in level:
            w = _smoothstep(pr + 1.0, pr, np.hypot(X - px, Y - py))
            h = h * (1 - w) + 0.7 * w
        w = _smoothstep(R + 0.1, R - 1.6, np.hypot(X, Y)) ** 0.6
        return (Z - H - (h * w - 0.15 * (1 - w))) * 0.8
    f.add(Func(fn, (-R_top, -R_top, H - 0.6), (R_top, R_top, H + 2.6)), k=0.1)


def _wheel(f, c, M, R=5.4):
    """Spoked wagon wheel, an iron tire round its felloes, with a bite out of the rim and two spokes gone. M: columns
    across, along, axle."""
    fp = config.fdm_pick
    n = Noise3(1.1, 77)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = [X - c[0], Y - c[1], Z - c[2]]
        x, y, z = (sum(M[i, j] * d[i] for i in range(3)) for j in range(3))
        r, th = np.hypot(x, y), np.arctan2(y, x)
        rim = smax(np.abs(r - R + 0.62) - 0.62, np.abs(z) - fp(0.62, 0.8), 0.12)
        joint = np.abs(np.mod(th * 6 / (2 * math.pi) + 0.25, 1.0) - 0.5) * 2 * math.pi * r / 6      # felloe joints
        rim = rim + 0.16 * np.exp(-(joint / 0.16) ** 2) * (r < R - 0.3)
        rim = np.minimum(rim, smax(np.abs(r - R) - 0.22, np.abs(z) - fp(0.78, 0.95), 0.1))              # tire
        q = th * 10 / (2 * math.pi)
        i = np.round(q)
        a = np.abs(q - i) * 2 * math.pi / 10 * r
        gone = np.isin(np.mod(i, 10), (1, 2))
        end = np.where(gone, 2.6 + 0.8 * np.sin(z * 7 + i), R - 0.6)
        spoke = smax(np.hypot(a, z) - fp(0.44, 0.58), r - end, 0.1)
        hub = smax(r - 1.25 + 0.12 * np.cos(z * 5.0), np.abs(z) - 1.25, 0.2)
        d = np.minimum(np.minimum(rim, spoke), hub)
        bite = np.maximum(np.abs(th - 1.15) * r - 1.9 - 0.45 * np.sin(3.2 * r + 1.4 * z), 3.4 - r)               # smashed part of the rim
        return np.maximum(np.maximum(d, -bite), -(r - 0.42)) * 0.8 + 0.04 * n(X, Y, Z)
    f.add(Func(fn, c - R - 1.2, c + R + 1.2), k=0.06)


def _helmet(f, c, M):
    """Open-faced helmet with a nasal, a riveted brow band and a dent."""
    L = Local(c, M)
    f.add(L.ell((0, 0, 0), (2.0, 2.25, 2.3)), k=0.05)
    f.sub(L.box((0, 0, -3.0), (4, 4, 2.0)), k=0.03)
    f.add(L.cone((0, 0, 2.0), (0, 0, 2.9), 0.5, config.fdm_pick(0.25, 0.42)), k=0.12)
    f.sub(L.ell((0, -0.4, -1.2), (1.35, 1.75, 1.5)), k=0.08)
    f.add(cord([L.p((2.05 * math.sin(a), 2.3 * -math.cos(a), -0.55)) for a in np.linspace(-2.6, 2.6, 15)], [0.36] * 15), k=0.05)
    f.add(L.box((0, -2.2, -1.1), (0.36, 0.34, 1.0), 0.12), k=0.06)
    for a in np.linspace(-2.2, 2.2, 7):
        f.add(L.sphere((2.35 * math.sin(a), -2.6 * math.cos(a), -0.55), 0.28), k=0.04)
    f.sub(L.sphere((1.9, -0.6, 1.9), 0.9), k=0.25)


def _scowl(f, L):
    """Lids and brows over the Shuck's saucer eyes: a slit each side, slanting up and out."""
    P = L.p
    for sx in (-1, 1):
        e = np.array([sx * 1.42, -2.75, 0.78])
        a = _n(np.array([sx * 0.62, -1.0, 0.18]))
        out = _n(np.array([sx * 1.0, 0.62, 0.42]) - a * (np.array([sx * 1.0, 0.62, 0.42]) @ a))      # along the slit
        up = np.cross(a, out) * sx
        up = up if up[2] > 0 else -up
        M = np.stack([out, a, up], 1)
        f.add(L.ell(e + up * 0.86 + a * 0.32, (1.3, 0.85, 0.62), M), k=0.16)       # upper lid under the brow
        f.add(L.ell(e - up * 0.8 + a * 0.05, (1.15, 0.75, 0.42), M), k=0.25)
        f.add(cord([P(e + up * h + a * d + out * q) for q, h, d in ((-1.35, 0.5, 0.6), (-0.5, 0.64, 0.8), (0.4, 0.72, 0.5), (1.2, 0.66, -0.2))],
                   [0.5, 0.52, 0.44, 0.3]), k=0.28)                                     # brow drawn down to the nose
    for x in (-0.36, 0.36):
        f.sub(cord([P((x * 0.8, -4.1, 1.35)), P((x, -3.3, 1.65)), P((x * 1.5, -2.3, 2.1))], [0.12, 0.2, 0.12]), k=0.14)


def build(seed=2025):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.185, 0.19))
    rng = np.random.default_rng(seed)
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top - 0.5, -24.9, H - 0.6), (R_top + 0.5, 24.9, H + 42.0), h)

    # ---- barrel climbing from the croup to the withers, and a short, thick neck
    up = _n(np.array([0, 0.42, 1.0]))
    barrel = Loft([(*V(0, 15.4, 16.2), 2.2, 2.2, 2.6), (*V(0, 12.6, 18.0), 4.0, 3.2, 3.8), (*V(0, 8.4, 19.6), 4.0, 2.9, 3.8),
                   (*V(0, 3.8, 21.4), 4.7, 3.6, 5.2), (*V(0, -0.8, 23.6), 5.7, 4.8, 6.7), (*V(0, -4.8, 25.8), 5.3, 5.3, 6.6),
                   (*V(0, -8.0, 27.4), 3.8, 4.0, 5.0)], up, n=36)
    f.add(barrel, k=0.0)
    neck = Loft([(*V(0, -3.4, 27.6), 4.4, 4.2, 5.4), (*V(0.4, -7.0, 30.0), 4.1, 3.8, 4.7), (*V(1.2, -9.8, 31.4), 3.6, 3.2, 3.9),
                 (*V(2.2, -11.8, 31.8), 3.0, 2.6, 3.1)], up, n=26)
    f.add(neck, k=1.8)

    # ---- rock first, so that the paws are blended onto it
    for i, (x, y, r, hh, lx, ly) in enumerate(CRAG):
        f.add(_shard((x, y), H, r, hh, (lx, ly), seed + 13 * i, sides=5 + i % 3, slope=0.06 if i < 2 else 0.25), k=0.1)
    top = lambda x, y, z=9.0: float(f.surface_point(V(x, y, z * 0.45), (0, 0, 1), t_max=14)[2] - H)  # noqa: E731

    q = lambda sx, *a: [V(sx * x, y, z) for x, y, z in a]  # noqa: E731
    fl, fr = np.array([5.3, -13.0]), np.array([-5.1, -14.2])
    zl, zr = top(*fl) - 0.1, top(*fr) - 0.1
    fore = {1: q(1, (3.7, -7.4, 23.0), (5.4, -4.6, 18.6), (5.4, -10.4, zl + 5.2), (fl[0], fl[1], zl)),
            -1: q(-1, (3.7, -8.0, 23.4), (5.5, -5.4, 19.4), (5.3, -11.8, zr + 4.8), (-fr[0], fr[1], zr))}
    hind = {1: q(1, (3.3, 11.4, 17.4), (5.3, 6.0, 12.6), (5.1, 13.4, 7.8), (5.4, 11.2, 0.6)),
            -1: q(-1, (3.3, 12.2, 17.4), (5.3, 9.2, 11.4), (5.1, 17.4, 8.0), (5.4, 16.6, 0.6))}
    S = 1.22
    for sx in (-1, 1):
        sh, el, wr, pa = fore[sx]
        o = lambda x, y, z: np.array([sx * x, y, z]) * S  # noqa: B023,E731
        f.add(muscle(barrel.surf(0.80, 24, sx, -0.9), sh + o(0.5, 0, -0.6), 1.75 * S, 2.9 * S, 0.62), k=0.9)      # shoulder blade
        f.add(muscle(sh + o(0, -1.0, 0.6), el, 1.75 * S, 2.3 * S, 0.75), k=0.7)
        f.add(muscle(barrel.surf(0.66, 82, sx, -0.6), el + o(0, 0.8, 0.3), 1.3 * S, 1.9 * S, 0.6), k=0.7)
        f.add(Sphere(el + o(0, 0.7, 0.2), 1.1 * S), k=0.5)
        f.add(Cone(el, wr, 1.55 * S, 1.12 * S), k=0.6)
        f.add(muscle(el, el + (wr - el) * 0.75, 1.65 * S, 1.9 * S, 0.55), k=0.5)
        f.add(Ellipsoid(wr, np.array([1.2, 1.2, 1.25]) * S), k=0.3)
        f.add(cord([wr + (el - wr) * 0.5 + o(0, -1.1, 0), wr + o(0, -0.95, 0.4), (wr + pa) / 2 + o(0, -0.7, 0.8)], [0.32 * S] * 3), k=0.3)
        _paw(f, wr, pa, sx * 7, 1.05 * S)
        hp, st, ho, pa = hind[sx]
        f.add(muscle(hp + o(0, 1.0, 1.4), st + o(0, 0.5, 0.2), 2.35 * S, 3.5 * S, 0.62), k=1.0)
        f.add(muscle(hp + o(0, 2.2, 0), st + (ho - st) * 0.45 + o(0, 0.9, 0.5), 1.6 * S, 1.8 * S, 0.6), k=0.8)
        f.add(Sphere(st, 1.5 * S), k=0.7)
        f.add(muscle(barrel.surf(0.40, 112, sx, -1.0), st + o(-0.8, 0.2, 0.5), 0.9 * S, 1.5 * S, 0.6), k=1.1)
        f.add(Cone(st, ho, 1.55 * S, 0.95 * S), k=0.5)
        f.add(muscle(st + o(0.2, 0.3, 0.1), st + (ho - st) * 0.65, 1.4 * S, 1.7 * S, 0.6), k=0.5)
        f.add(Cone(ho + (st - ho) * 0.5 + o(0, 1.4, 0.9), ho + o(0, 0.85, 0.6), 0.5 * S, 0.55 * S), k=0.3)
        f.add(Ellipsoid(ho, np.array([1.0, 1.2, 1.25]) * S), k=0.3)
        w = pa + o(0, 0.6, 2.1)
        f.add(Cone(ho, w, 1.02 * S, 1.05 * S), k=0.3)
        _paw(f, w, pa, sx * 5, S)
    for i in range(3):      # three old scars down the left haunch
        a = hind[1][0] + np.array([0, 2.4 - 1.5 * i, 3.4])
        pts = []
        for t in np.linspace(0, 1, 6):
            o = np.array([0.5, a[1] - 2.2 * t, a[2] - 5.6 * t])
            hit = f.surface_point(o, (1.0, 0, 0), t_max=14)
            if hit is not None:
                pts.append(hit)
        if len(pts) > 2:
            f.sub(cord(pts, [0.2] + [config.fdm_pick(0.36, 0.42)] * (len(pts) - 2) + [0.2]), k=0.15)

    X, Y, Zg = f.grid()     # short coat: fine streaks running back and down, on the animal only
    band = (np.abs(f.d) < 0.5) & np.broadcast_to((Zg > H + 11.0) | (Y > 2.0) & (Zg > H + 2.5), f.d.shape)
    Q = [np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg)]
    al, ac = 0.8 * Q[1] - 0.6 * Q[2], 0.6 * Q[1] + 0.8 * Q[2]
    f.d[band] += (config.fdm_pick(0.14, 0.08) * Noise3(0.7, seed)(Q[0], 0.22 * al, ac) + 0.05 * Noise3(1.9, seed + 5)(*Q)).astype(np.float32)

    # ---- the coat
    def tuft(o, nrm, flow, L, w, lift=0.45, k=0.18, t=0.42, droop=0.35):
        nrm = _n(nrm)
        for _ in range(3):  # root it on the surface
            o = o - nrm * float(np.clip(f.sample([o])[0], -0.25, 1.0))
        flow = _n(flow - nrm * (flow @ nrm))
        d = _n(flow + nrm * lift + rng.uniform(-0.1, 0.1, 3))
        b = _n(flow - nrm * 0.12 + np.array([0, 0, -droop]) + rng.uniform(-0.12, 0.12, 3))
        f.add(lock(o - nrm * 0.25, d, L * rng.uniform(0.85, 1.15), w * rng.uniform(0.85, 1.15), np.cross(d, nrm), b, t=t, n=9,
                   wob=rng.uniform(0.04, 0.1) * rng.choice((-1, 1))), k=k)

    def on(lf, t, ang, sx):
        a = lf.surf(t, ang, sx)
        return a, _n(lf.surf(t, ang, sx, 0.5) - a), lf.at(t)[1]
    down = np.array([0, 0, -1.0])
    for i, t in enumerate(np.linspace(0.10, 0.93, 8)):      # mane: rings of long locks, longest under the throat
        for sx in (-1, 1):
            for j in range(9):
                ang = 10 + (j + 0.5 * (i % 2)) * 160 / 9
                o, nr, T = on(neck, t, ang, sx)
                a = math.radians(ang)
                tuft(o, nr, -T + down * (0.35 + 0.6 * math.sin(a)), 4.9 + 1.7 * (ang > 115), 1.2, 0.55)
    for t, a0, a1, n in ((0.88, 45, 175, 7), (0.79, 30, 175, 9), (0.70, 22, 70, 4), (0.70, 125, 176, 3)):       # shoulders and brisket
        for sx in (-1, 1):
            for ang in np.linspace(a0, a1, n):
                o, nr, T = on(barrel, t, ang, sx)
                tuft(o + nr * 0.4 * (ang < 110), nr, -T + down * 0.7, 4.3, 1.15, 0.45)
    for t in np.linspace(0.30, 0.66, 9):        # belly fringe
        for sx in (-1, 1):
            o, nr, T = on(barrel, t + 0.012 * sx, 158, sx)
            tuft(o, nr, -T * 0.8 + down * 0.6, 3.5, 0.95, 0.5, droop=0.8)
    for row, (off, n) in enumerate(((0, 17), (15, 16), (-15, 16))):     # hackles
        for t in np.linspace(0.10, 0.93, n) + 0.02 * (row % 2):
            o, nr, T = on(barrel, min(t, 0.96), abs(off), 1 if off >= 0 else -1)
            tuft(o, nr, -T, float(2.8 + 2.8 * _smoothstep(0.25, 0.75, t)) * (1.0 if row == 0 else 0.85), 0.95, 1.1, droop=-0.1)
    for i, t in enumerate(np.linspace(0.05, 0.56, 10)):     # loins, rump and flanks
        for sx in (-1, 1):
            for ang in np.arange(32 + 9 * (i % 2), 62 if t > 0.36 else 100, 19):
                o, nr, T = on(barrel, t, ang, sx)
                tuft(o, nr, -T + down * 0.5, 2.5, 0.88, 0.16, t=0.36)
    for sx in (-1, 1):      # breeches, hocks, elbows
        hp, st, ho, _pa = hind[sx]
        for i in range(5):
            for j in range(3):
                o = hp + (ho - hp) * (0.12 + 0.13 * i) + np.array([sx * (1.9 - 0.75 * j), 1.9 + 0.35 * j - 0.1 * i, 0.4]) * S
                tuft(o, np.array([sx * (0.9 - 0.4 * j), 0.8, 0.0]), np.array([0, 0.55, -1.0]), 3.7 - 0.25 * i, 1.0, 0.4)
        if sx < 0:      # the scarred haunch keeps its short coat
            for i in range(5):
                for j in range(4):
                    o = hp + (st - hp) * (-0.1 + 0.24 * i) + np.array([sx * 1.95, 2.0 - 1.35 * j - 0.6 * (i % 2), 1.4 - 0.3 * j]) * S
                    tuft(o, np.array([sx * 1.0, -0.1 * j, 0.15]), np.array([0, 0.75, -0.8]), 3.2, 1.0, 0.3)
        for i in range(3):
            tuft(ho + (st - ho) * (0.05 + 0.2 * i) + np.array([0, 0.8, 0.5]) * S, np.array([sx * 0.2, 1.0, 0.1]), down, 2.3, 0.75, 0.45)
        sh, el, wr, _pa = fore[sx]
        for i in range(5):
            o = el + (wr - el) * (0.17 * i - 0.05) + np.array([sx * 0.2 * (i % 2), 1.2, 0.1]) * S
            tuft(o, np.array([sx * 0.15, 1.0, -0.1]), np.array([0, 0.4, -1.0]), 3.3 - 0.3 * i, 0.88, 0.5)
        for i in range(3):
            for j in range(3):
                o = sh + (el - sh) * (0.1 + 0.3 * i) + np.array([sx * 1.75, 1.2 - 1.2 * j, 0.3]) * S
                tuft(o, np.array([sx * 1.0, 0.0, 0.1]), np.array([0, 0.6, -1.0]), 3.4, 1.0, 0.3)
    # ---- brush: held out behind and curling to its left
    tl = Loft([(*V(0, 15.0, 17.0), 1.6, 1.6, 1.6), (*V(0.4, 17.6, 17.4), 1.55, 1.55, 1.55), (*V(1.9, 19.2, 15.8), 1.6, 1.6, 1.6),
               (*V(4.4, 19.6, 13.4), 1.45, 1.45, 1.45), (*V(7.6, 18.6, 12.2), 1.1, 1.1, 1.1), (*V(10.2, 16.6, 12.8), 0.7, 0.7, 0.7)], None, n=20)
    f.add(tl, k=0.8)
    for i in range(44):
        t = 0.05 + 0.93 * i / 43
        c, T, U, S_, r = tl.at(t)
        a = 2.4 * i
        e = U * math.cos(a) + S_ * math.sin(a)
        d = _n(T + e * 0.5)
        f.add(lock(c + e * r[0] * 0.55, d, (3.7 + 1.4 * math.sin(math.pi * t)) * rng.uniform(0.9, 1.1), 1.05, np.cross(d, e),
                   _n(T + e * 0.1 + down * 0.15), n=9, t=0.42, wob=0.07 * (1 if i % 2 else -1)), k=0.18)

    # ---- ground and wreckage (the helmet first: hollowing it must not dig up the ground)
    _helmet(f, V(12.6, 14.6, 1.7), rot_matrix(24, 0, 0) @ rot_matrix(0, -28, 35))
    _ground(f, H, R_top, seed, [(*hind[sx][3][:2], 2.6) for sx in (-1, 1)])
    ax = _n(np.array([0.80, -0.12, 0.58]))      # the wheel leans on the crag to the left of the beast
    al_ = _n(np.cross((0, 0, 1.0), ax))
    _wheel(f, V(14.6, -7.6, 4.3), np.stack([al_, np.cross(ax, al_), ax], 1))
    for a, b, r in ((V(12.0, 4.6, 1.0), V(18.6, 9.4, 1.5), 0.85), (V(-17.6, 8.6, 0.9), V(-12.4, 15.6, 1.2), 0.7)):        # axle and shaft, snapped
        d = _n(b - a)
        f.add(Cone(a, b, r, r * 0.95), k=0.1)
        s = _n(np.cross(d, (0, 0, 1.0)))
        for j, (u, w, L) in enumerate(((0.45, 0.1, 1.7), (-0.4, 0.3, 1.1), (0.05, -0.35, 2.2))):
            o = b + s * u * r + np.array([0, 0, w * r])
            f.add(Cone(o - d * 0.5, o + d * L, 0.42 * r + 0.12, config.fdm_pick(0.2, 0.42)), k=0.08)
        f.add(cord([a + d * 1.4 + (s * math.cos(t) + np.cross(d, s) * math.sin(t)) * (r + 0.05) for t in np.linspace(0, 2 * math.pi, 13)], [0.28] * 13), k=0.05)
    a, b = V(-15.4, -1.6, 0.2), V(-17.6, 1.4, 14.6)      # a spear driven into the ground, its shaft split
    d = _n(b - a)
    f.add(Cone(a, b, config.r_haft(0.52), config.r_haft(0.46)), k=0.12)
    for u in (0.0, 2.1, 4.2):
        o = b + np.array([math.cos(u), math.sin(u), 0]) * 0.16
        f.add(Cone(o - d * 0.6, o + d * (0.9 + 0.35 * u) + np.array([math.cos(u), math.sin(u), 0]) * 0.25, 0.3, config.fdm_pick(0.18, 0.42)), k=0.06)
    for j in range(2):      # its pennon, tied on and torn
        s = _n(np.array([0.5, 1.0, 0]))
        o = b - d * (1.6 + 1.0 * j)
        f.add(lock(o, s, 4.6 - 1.2 * j, 0.95, d, _n(s * 0.6 - np.array([0, 0, 0.9])), t=0.42, n=9, wob=0.12), k=0.08)
    f.add(cord([b - d * 1.6 + (np.cross(d, (1.0, 0, 0)) * math.cos(t) + np.array([1.0, 0, 0]) * math.sin(t)) * 0.55 for t in np.linspace(0, 2 * math.pi, 11)], [0.3] * 11), k=0.05)
    f.apply_ops(skull_ops(V(-10.0, 3.0, 1.9), yaw=-38.0, pitch=-6.0, roll=10.0, scale=0.85, decay_seed=5))
    f.apply_ops(bone_ops(V(-12.6, -1.0, 0.95), V(-8.0, -0.4, 1.0), r=0.5, knob=0.8))
    f.apply_ops(bone_ops(V(-3.4, 20.0, 0.95), V(1.6, 21.6, 0.9), r=0.45, knob=0.75))
    for x, y, s in ((17.4, 2.0, 1.3), (-19.6, -6.0, 1.2), (-6.0, 21.0, 1.0), (15.0, -14.6, 1.1), (-13.8, -16.0, 1.2), (8.0, 19.4, 1.1), (-19.6, 4.6, 0.9), (0.6, 6.0, 1.0)):
        f.add(Box(V(x, y, 0.75), (1.35 * s, 0.95 * s, 0.75 * s), 0.18, rot_matrix(rng.uniform(-22, 22), rng.uniform(-22, 22), rng.uniform(0, 180))), k=0.12)

    # ---- the face, on this grid and once more on a finer one
    HL = Local(V(2.7, -12.2, 32.2), rot_matrix(0, 0, 27) @ rot_matrix(6, 0, 0) @ rot_matrix(0, 6, 0), 1.36)

    def face(g):
        st = np.random.default_rng(seed + 9)
        _head(g, HL)
        _scowl(g, HL)
        for sx in (-1, 1):  # cheek tufts
            for j in range(6):
                o = HL.p((sx * (2.35 - 0.1 * j), 0.6, 1.1 - 0.75 * j))
                g.add(lock(o, HL.R @ np.array([sx * 0.65, 0.9, -0.25 - 0.1 * j]), 4.4 * st.uniform(0.9, 1.1), 1.05, HL.R @ np.array([0, 0.3, 1.0]),
                           HL.R @ np.array([sx * 0.15, 1.0, -0.5]), n=9, t=0.42), k=0.16)
        for x in (-1.0, -0.35, 0.35, 1.0):
            g.add(lock(HL.p((x, -0.3, 1.9)), HL.R @ np.array([0.1 * x, 0.8, 0.8]), 4.6, 0.95, HL.R @ np.array([1.0, 0, 0]), HL.R @ np.array([0.1 * x, 1.0, -0.05]), n=9, t=0.42), k=0.16)

    lo, hi = np.array([-3.0, -10.2, -8.4]), np.array([3.0, -0.6, 3.0])  # the box (head frame) taken from the fine grid
    cor = np.array([HL.p((x, y, z)) for x in (lo[0], hi[0]) for y in (lo[1], hi[1]) for z in (lo[2], hi[2])])
    g = Field(cor.min(0) - 0.4, cor.max(0) + 0.4, config.vox(0.11))
    axs = [np.clip((a - f.lo[k]) / f.h, 0, f.n[k] - 1) for k, a in enumerate(g.axes())]
    g.d = map_coordinates(np.minimum(f.d, 5.0), np.stack(np.meshgrid(*axs, indexing="ij")).astype(np.float32), order=1).astype(np.float32)
    face(f)
    face(g)

    grow = config.fdm_pick(0.025, 0.055)      # brings the tips of the locks and teeth over the minimum feature
    f.d -= grow
    g.d -= grow
    Xg, Yg, Zg = f.grid()
    f.d = np.maximum(f.d, np.maximum((H - 0.55) - Zg, np.where(Zg < H + 1.5, np.hypot(Xg, Yg) - (R_top - 0.2), -9.0))).astype(np.float32)
    f.d = np.maximum(f.d, np.hypot(Xg, Yg) - (R - 0.25)).astype(np.float32)
    for q in (f, g):  # fill the air pockets left where locks and muscles overlap: air not joined to the outside
        air, _ = label(np.pad(q.d >= 0, 1, constant_values=q is f))
        rim = np.unique(np.r_[air[1].ravel(), air[-2].ravel(), air[:, 1].ravel(), air[:, -2].ravel(), air[:, :, 1].ravel(), air[:, :, -2].ravel(), air[0, 0, 0]])
        q.d[~np.isin(air[1:-1, 1:-1, 1:-1], rim) & (q.d >= 0)] = -0.5 * q.h
    HEAD_TOP = float(HL.p((0, -0.2, 2.15))[2] - H)
    box = lambda e: Manifold.cube([float(v) for v in (hi - lo) * HL.s + 2 * e], True).transform(np.column_stack([HL.R, HL.p((lo + hi) / 2)]))  # noqa: E731
    m = no_specks((f.to_manifold() - box(-0.03)) + (g.to_manifold() ^ box(0.0)))
    parts = m.decompose()
    if len(parts) > 1:
        print("dire_worg: loose parts", [(round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in sorted(parts, key=lambda p: -p.volume())[1:]])
        m = max(parts, key=lambda p: p.volume())
    return bevel_base(D) + m


def measure_height(m):
    """Top of the skull above the base top (ears and hackles excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dire_worg.py",
#  "items": [
#   {"id": "detail:dire_worg", "name": "Dire Worg", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/dire_worg.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["feywild", "forest", "grassland", "hills"],
#     "features": ["bared fangs", "broken wagon wheel", "crag", "heavy mane", "helmet", "narrow eyes", "raised hackles", "scars", "skull", "spear"],
#     "pose": ["forepaws up on a crag, head turned, jaws open"],
#     "race": ["worg"],
#     "role": ["pack lord"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///

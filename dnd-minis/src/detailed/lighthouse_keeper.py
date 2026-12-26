"""Lighthouse Keeper (#1693), Medium NPC, 25 mm base: an old woman on the lamp gallery, leaning into the gale and
calling out to a ship.

- Pose: feet braced wide, weight thrown toward the wind (which comes from her right, -X). Storm lantern held high in the
  right hand and swinging downwind, the left hand cupped beside the open mouth.
- Dress: a long storm coat, belted, pressed to the windward leg and blown out to the lee side with its hem lifted
  (`_skirt`, one folded shell), a scarf with a streaming end, a ribbed knitted cap with a bobble, white hair whipping
  out from under it, sea boots.
- Gear: storm lantern, a spyglass through the belt, an oil can at her feet.
- Base: ring-laid gallery stones, a section of iron railing with a gull hunched on it head to wind, a coil of rope.

No Lighthouse Keeper in the SRD: hit points of the Commoner, the townsfolk stand-in.
Conventions: millimetres, Z up above the base top, she faces -Y, x > 0 is her left (lee) side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n, _smoothstep
from detailed.loft import Loft, cord, lock, no_specks

META = {"name": "Lighthouse Keeper", "diam": 25.0, "size": "M", "height": 25.6, "color": (150, 164, 176)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "townsfolk",
        "weapons": ["none"], "gear": ["storm lantern", "spyglass", "oil can", "rope"], "armor": "none",
        "features": ["old woman", "wind-blown storm coat", "knitted cap", "scarf", "iron railing", "gull"],
        "pose": "leaning into the gale, lantern held high, calling with a cupped hand"}
INFO = {}
WAIST = 11.6


def V(*p):
    return np.array(p, float)


def _cyl(K, z0, z1, r0, r1=None, rnd=0.12):
    """Upright (tapered) cylinder in the local frame K, sizes in local units."""
    r1 = r0 if r1 is None else r1
    s, R, c = K.s, K.R, K.c
    m = max(r0, r1) * s + abs(z1 - z0) * s
    mid = K.p((0, 0, (z0 + z1) / 2))

    def fn(X, Y, Z):
        x, y, z = X - c[0], Y - c[1], Z - c[2]
        q = [(R[0, i] * x + R[1, i] * y + R[2, i] * z) / s for i in range(3)]
        t = np.clip((q[2] - z0) / (z1 - z0), 0, 1)
        a = np.hypot(q[0], q[1]) - (r0 + (r1 - r0) * t) + rnd
        b = np.abs(q[2] - (z0 + z1) / 2) - abs(z1 - z0) / 2 + rnd
        return (np.hypot(np.maximum(a, 0), np.maximum(b, 0)) + np.minimum(np.maximum(a, b), 0) - rnd) * s
    return Func(fn, mid - m, mid + m)


def _ring(K, z, R, r, twist=0, amp=0.0, sq=1.0):
    """Ring round the local z axis; twist > 0 lays that many turns of three-strand rope on it."""
    s, M, c = K.s, K.R, K.c
    m = (R + r + amp) * s * max(1, sq)

    def fn(X, Y, Z):
        x, y, w = X - c[0], Y - c[1], Z - c[2]
        q = [(M[0, i] * x + M[1, i] * y + M[2, i] * w) / s for i in range(3)]
        a, b = np.hypot(q[0], q[1] / sq) - R, q[2] - z
        d = np.hypot(a, b) - r
        if twist:
            d = (d - amp * np.cos(3 * np.arctan2(b, a) + twist * np.arctan2(q[1], q[0]))) * 0.85
        return d * s
    p = K.p((0, 0, z))
    return Func(fn, p - m, p + m)


def _rope(f, pts, r=0.52, lay=2.2):
    """Loose three-strand rope through pts."""
    c = Loft([(*p, r, r, r) for p in pts], None, n=40)
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(c.c, axis=0), axis=1))]
    f.add(cord(pts, [r * 0.7] * len(pts)), k=0.05)
    for j in range(3):
        a = 2 * math.pi * (L / lay + j / 3)
        q = c.c + (c.U * np.cos(a)[:, None] + c.S * np.sin(a)[:, None]) * r * 0.5
        for u, v in zip(q, q[1:]):
            f.add(Cone(u, v, r * 0.56), k=0.02)


def _hand(f, wr, c, fwd, palm, s, curls, spread, thumb, tcurl):
    """Four fingers and a thumb round the palm centre c. curls: bend at each finger joint in degrees."""
    fwd = _n(fwd)
    pn = _n(palm - fwd * float(palm @ fwd))
    sd = np.cross(pn, fwd)
    f.add(Cone(wr, c, 1.15 * s, 1.3 * s), k=0.4)
    f.add(Ellipsoid(c, V(1.95, 0.95, 1.7) * s, np.stack([sd, pn, fwd], 1)), k=0.35)

    def digit(p, d, seg, r, cu):
        a = 0.0
        for i, (L, b) in enumerate(zip(seg, cu)):
            a += math.radians(b)
            q = p + (d * math.cos(a) + pn * math.sin(a)) * L * s
            f.add(Cone(p, q, r * s, r * s * 0.94), k=0.2 if i == 0 else 0.06)
            p = q
    for i in range(4):
        u = i - 1.5
        L = (1.35, 1.2, 1.0) if i in (1, 2) else (1.15, 1.0, 0.85)
        digit(c + sd * u * 0.98 * s + fwd * 1.1 * s, _n(fwd + sd * spread * u), L, 0.66, curls)
    digit(c + sd * thumb * 1.4 * s - fwd * 0.4 * s, _n(fwd * 0.7 + sd * thumb), (1.4, 1.2), 0.7, tcurl)


def _skirt(f):
    """Coat below the belt: a shell of radius r(angle, height), blown out and lifted to the lee side, open in front."""
    fp = config.fdm_pick
    th = fp(1.3, 1.95)
    vent = math.radians(-104)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        u = np.clip((WAIST + 0.4 - Z) / 8.6, 0, 1.15)
        cx, cy = 0.35 + 0.5 * u, 0.35 + 0.3 * u
        x, y = X - cx, Y - cy
        q, a = np.hypot(x, y), np.arctan2(y, x)
        w = np.clip(np.cos(a - 0.22), 0, 1) ** 1.6                              # lee side
        r = 1 / np.sqrt((np.cos(a) / 3.65) ** 2 + (np.sin(a) / 2.95) ** 2)
        r = r + u * 1.1 + 6.0 * w * u ** 1.25
        r = r + 2.9 * _smoothstep(0.0, 0.62, u) * np.clip(np.cos(a + math.radians(150)), 0, 1) ** 2.5   # pressed over the forward knee
        fold = np.cos(9 * a + 1.6 * np.sin(2 * a) + 1.4 * u) + 0.45 * np.cos(15 * a - 2.0 * u + 1.0)
        r = r + fp(0.46, 0.3) * fold * np.clip(u * 1.5, 0, 1) * (1 + 0.6 * w)
        out = (q - r) * 0.72
        inner = np.minimum(-(q - (r - th / 0.72)) * 0.72, (u - fp(0.3, 0.85)) * 6)      # keep a solid yoke under the belt
        d = np.maximum(out, inner)
        hem = 2.9 + 3.9 * w ** 1.2 + 0.35 * np.cos(5 * a + 0.8)
        d = smax(d, (hem - Z) * 0.8, fp(0.35, 1.3))
        g = np.abs((a - vent - 0.25 * u + math.pi) % (2 * math.pi) - math.pi) * q
        d = smax(d, (2.2 * np.clip(u - 0.22, 0, 1) - g) * 0.8 + np.where(u < 0.22, -1.0, 0) + np.where(y > 0, -3.0, 0), 0.3)
        return np.maximum(d, Z - WAIST - 0.4)
    f.add(Func(fn, (-7.5, -7, 1.8), (12.4, 9, WAIST + 0.5)), k=fp(0.45, 0.9))


def _head(f, K):
    fp = config.fdm_pick
    E, C = K.ell, K.cone
    f.add(E((0, 0.25, 0.5), (1.95, 2.2, 2.35)), k=0.5)
    f.add(E((0, -0.75, -1.35), (1.4, 1.35, 1.7)), k=0.5)                                  # jaw, dropped in the shout
    f.add(E((0, -1.65, -2.55), (0.7, 0.55, 0.5)), k=0.3)                                 # chin
    for x in (-1, 1):
        f.add(E((x * 1.1, -1.4, -0.3), (0.62, 0.6, 0.5)), k=0.25)                        # cheekbones
        f.sub(E((x * 1.3, -1.6, -1.35), (0.35, 0.55, 0.65)), k=0.3)                      # hollow cheeks
        f.sub(E((x * 0.82, -2.1, 0.42), (0.55, 0.45, 0.36)), k=0.12)                     # sockets
        f.add(K.sphere((x * 0.8, -1.72, 0.4), 0.42), k=0.02)
        f.add(cord([K.p(p) for p in ((x * 0.3, -2.1, 0.75), (x * 0.85, -2.12, 0.98), (x * 1.45, -1.62, 0.7))], V(0.2, 0.25, 0.2) * K.s), k=0.12)   # brows
        f.add(cord([K.p(p) for p in ((x * 0.45, -1.98, 0.1), (x * 0.85, -1.95, -0.02), (x * 1.25, -1.62, 0.12))], V(0.11, 0.13, 0.11) * K.s), k=0.08)  # lids
        f.sub(cord([K.p(p) for p in ((x * 0.5, -2.3, -0.35), (x * 0.92, -2.05, -0.95), (x * 0.95, -1.95, -1.6))], V(0.08, 0.12, 0.08) * K.s), k=0.08)  # folds of the cheeks
        f.add(E((x * 1.98, 0.2, 0.0), (0.32, 0.5, 0.75)), k=0.12)                         # ears
    f.add(C((0, -2.0, 0.65), (0, -2.75, -0.35), 0.26, 0.42), k=0.15)                      # nose
    f.add(E((0, -2.3, -0.45), (0.58, 0.42, 0.26)), k=0.12)
    f.add(E((0, -1.95, -1.42), (0.95, 0.55, 0.95)), k=0.15)                                # lips
    f.sub(E((0, -2.5, -1.45), (0.62, 1.25, 0.64)), k=0.06)                                 # open mouth
    f.add(K.box((0, -2.0, -1.0), (0.4, 0.2, fp(0.14, 0.2)), 0.05), k=0.03)                # upper teeth


def _cap(f, K):
    """Knitted cap: ribbed crown, rolled brim, bobble tugged to the lee side."""
    M = Local(K.p((0, 0.3, 1.1)), K.R @ rot_matrix(-10, 5, 0), K.s)

    def knit(rad, zlo, rib, n):
        def fn(X, Y, Z):
            x, y, z = X - M.c[0], Y - M.c[1], Z - M.c[2]
            q = [(M.R[0, i] * x + M.R[1, i] * y + M.R[2, i] * z) / M.s for i in range(3)]
            a = np.arctan2(q[1], q[0])
            k = np.sqrt((q[0] / rad[0]) ** 2 + (q[1] / rad[1]) ** 2 + (np.maximum(q[2], 0) / rad[2]) ** 2)
            pole = np.clip(np.hypot(q[0], q[1]) / 1.2, 0, 1)
            return np.maximum((k - 1) * min(rad) - rib * pole * np.cos(n * a), zlo - q[2]) * M.s * 0.85
        m = max(rad) * M.s + 0.4
        return Func(fn, M.c - m, M.c + m)
    n = config.fdm_pick(18, 14)
    f.add(knit((2.25, 2.5, 2.35), 0.0, 0.1, n), k=0.06)
    f.add(_ring(M, 0.12, 2.12, 0.56, sq=1.1), k=0.05)
    for i in range(n):                                                                  # ribs of the brim
        a = 2 * math.pi * i / n
        d = V(math.cos(a), math.sin(a) * 1.1, 0)
        f.add(M.cone(d * 2.6 + V(0, 0, -0.22), d * 2.6 + V(0, 0, 0.46), 0.2), k=0.08)
    b = M.p((0.55, 0.25, 2.75))
    f.add(Sphere(b, 0.9), k=0.12)
    rng = np.random.default_rng(3)
    for _ in range(26):
        f.add(Sphere(b + _n(rng.normal(size=3)) * 0.78, 0.27), k=0.06)
    INFO["top"] = float(M.p((0, 0, 2.35))[2])


def _lantern(f, bar, tilt):
    """Storm lantern swinging from the grip `bar` (centre of the handle)."""
    fp = config.fdm_pick
    K = Local(bar, rot_matrix(6, -tilt, 0), 1.0)
    r = fp(0.36, 0.52)
    f.add(K.cone((-1.5, 0, 0), (1.5, 0, 0), max(r, 0.42)), k=0.04)
    for x in (-1, 1):
        f.add(K.cone((x * 1.5, 0, 0), (x * 1.15, 0, -2.4), r), k=0.1)
    f.add(_cyl(K, -2.1, -1.5, 0.75, 0.6), k=0.08)
    f.add(_cyl(K, -3.0, -2.0, 1.95, 0.75), k=0.05)
    f.add(_cyl(K, -3.3, -2.9, 2.0), k=0.05)
    f.add(_cyl(K, -6.4, -3.2, 1.22), k=0.0)                                            # glass
    f.add(K.ell((0, 0, -4.8), (1.42, 1.42, 1.3)), k=0.15)
    for i in range(6):
        a = math.pi * (i + 0.5) / 3
        d = V(math.cos(a), math.sin(a), 0) * 1.62
        f.add(K.cone(d + V(0, 0, -3.1), d + V(0, 0, -6.4), fp(0.3, 0.5)), k=0.05)
    f.add(_ring(K, -4.8, 1.62, fp(0.26, 0.46)), k=0.05)
    f.add(_cyl(K, -7.4, -6.3, 1.95), k=0.08)
    f.add(_cyl(K, -7.8, -7.2, 2.1, 2.1), k=0.05)
    f.add(K.cone((0, -1.8, -6.85), (0, -2.35, -6.85), 0.42), k=0.05)                       # wick knob


def _gull(f, c, s):
    """Gull hunched on the rail, head to the wind (-X)."""
    fp = config.fdm_pick
    K = Local(c, rot_matrix(0, 0, -90) @ rot_matrix(-10, 0, 0), s)          # local -Y looks along -X
    f.add(K.ell((0, 0.1, 1.5), (1.15, 1.9, 1.1)), k=0.2)
    f.add(K.ell((0, -1.35, 1.85), (0.85, 0.9, 0.85)), k=0.4)
    f.add(K.ell((0, -1.85, 2.6), (0.75, 0.85, 0.72)), k=0.3)
    f.add(K.cone((0, -2.45, 2.5), (0, -3.35, 2.32), 0.36, fp(0.26, 0.42)), k=0.08)
    for x in (-1, 1):
        f.add(K.sphere((x * 0.6, -2.15, 2.8), 0.17), k=0.02)
        W = rot_matrix(12, 0, x * 8)
        f.add(K.ell((x * 1.05, 0.55, 1.75), (0.38, 1.95, 0.85), W), k=0.08)            # folded wings
        f.add(K.cone((x * 0.75, 1.6, 1.7), (x * 0.3, 3.2, 1.55), 0.45, fp(0.3, 0.45)), k=0.1)
        for j in range(2):
            f.sub(K.cone((x * 1.45, 0.1 + 0.3 * j, 1.75 - 0.42 * j), (x * 1.15, 2.1, 1.75 - 0.25 * j), fp(0.1, 0.06)), k=0.08)
        f.add(K.cone((x * 0.45, 0, 0.75), (x * 0.45, -0.1, -0.2), fp(0.36, 0.5)), k=0.1)
    f.add(K.box((0, 2.3, 1.35), (0.55, 1.0, 0.3), 0.15), k=0.15)


def _stones(f, R_top, seed):
    """Gallery paving: two rings of dressed stone round the lamp-room side of the base."""
    n1, n2 = Noise2(0.9, seed), Noise2(3.0, seed + 1)
    rng = np.random.default_rng(seed)
    off = rng.uniform(-0.12, 0.12, 64)

    def fn(X, Y, Z):
        X, Y = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
        x, y = X, Y - 24.0                                                          # rings centred on the tower behind her
        q, a = np.hypot(x, y), np.arctan2(x, -y)
        w = 4.7
        ring = np.floor(q / w)
        t = q - ring * w
        dr = np.minimum(t, w - t)
        step = 6.2 / np.maximum((ring + 0.5) * w, 1)
        b = a / step + 0.5 * (ring % 2)
        fb = b - np.floor(b)
        da = np.minimum(fb, 1 - fb) * step * q
        e = np.clip((np.minimum(dr, da) - 0.16) / 0.4, 0, 1)
        e = e * e * (3 - 2 * e)
        idx = ((ring * 7 + np.floor(b)) % 64).astype(int)
        h = 0.12 + (0.42 + off[idx]) * e + (0.05 * n1(X, Y) + 0.06 * n2(X, Y)) * e
        fade = np.clip((R_top - 0.2 - np.hypot(X, Y)) / 0.8, 0, 1)
        return (Z - (h * fade - 0.12)) * 0.8
    f.add(Func(fn, (-R_top, -R_top, -0.6), (R_top, R_top, 1.4)), k=0.0)


def _railing(f):
    fp = config.fdm_pick
    R = 10.3
    P = lambda a, z: V(R * math.cos(math.radians(a)), R * math.sin(math.radians(a)), z)  # noqa: E731
    posts = (58, 86, 114, 142, 170)
    for i, a in enumerate(posts):
        big = i % 2 == 0
        f.add(Cone(P(a, 0), P(a, 8.0), 0.62 if big else 0.5), k=0.05)
        K = Local(P(a, 0), np.eye(3))
        f.add(_cyl(K, 0.2, 1.0 if big else 0.8, 1.0 if big else 0.8, 0.7), k=0.08)
        if big:
            f.add(Sphere(P(a, 8.9), 0.85), k=0.12)
            f.add(_cyl(K, 4.1, 4.9, 0.85), k=0.08)
    arc = np.linspace(58, 170, 15)
    f.add(cord([P(a, 8.0) for a in arc], [0.66] * 15), k=0.08)
    f.add(cord([P(a, 4.5) for a in arc], [fp(0.42, 0.52)] * 15), k=0.08)
    return P


def build(seed=1693):
    INFO.clear()
    fp = config.fdm_pick
    R_b, H, R_top = base_dims(META["diam"])
    f = Field((-R_b, -R_b, -0.6), (R_b, R_b, 31.0), config.vox(0.095))
    # ---- legs, boots
    for hp, kn, an, yaw in ((V(-1.0, 0.4, 10.6), V(-3.1, -1.7, 6.2), V(-3.7, -0.9, 1.9), -24), (V(1.7, 0.6, 10.4), V(3.5, 0.0, 6.0), V(4.8, 0.9, 1.9), 26)):
        f.add(Cone(hp, kn, 1.9, 1.6), k=0.3)
        f.add(Cone(kn, an, 1.55, 1.2), k=0.3)
        ax = _n(an - kn)
        f.add(Cone(kn + ax * 1.0, an, 1.75, 1.3), k=0.1)
        for t, r in ((0.95, 1.95), (2.7, 1.5)):                                                   # boot top, crease
            u = _n(np.cross(ax, (0, 1, 0)))
            f.add(_ring(Local(kn + ax * t, np.stack([u, np.cross(ax, u), ax], 1)), 0, r - 0.3, 0.4 if t < 1 else 0.25), k=0.15)
        S = Local(V(an[0], an[1], 0.45), rot_matrix(0, 0, yaw))
        f.add(S.ell((0, -1.4, 0.85), (1.25, 2.2, 1.0)), k=0.4)
        f.add(S.ell((0, 0.35, 0.8), (1.15, 1.2, 1.1)), k=0.4)
        f.add(S.box((0, -1.0, 0.1), (1.25, 2.6, 0.32), 0.3), k=0.05)
        f.add(S.box((0, 0.7, 0.2), (1.15, 0.85, 0.5), 0.2), k=0.05)
    f.add(Ellipsoid(V(0.35, 0.5, 9.3), (3.1, 2.5, 2.4)), k=0.5)                                  # seat of the trousers
    # ---- coat
    _skirt(f)
    up = V(0, -1, 0)
    body = Loft([(0.35, 0.35, 10.9, 3.6, 2.9, 2.9), (0.1, 0.25, 12.6, 3.45, 2.8, 2.7), (-0.5, 0.0, 15.2, 3.85, 3.1, 2.8), (-0.9, -0.2, 17.0, 3.6, 2.7, 2.6), (-1.15, -0.4, 18.6, 1.9, 1.7, 1.8)], up, n=22)
    f.add(body, k=0.2)
    arm = {-1: (V(-4.2, 0.0, 16.9), V(-8.2, 0.6, 18.9), V(-7.9, -2.9, 23.3)), 1: (V(2.5, -0.3, 16.6), V(5.9, -2.9, 16.2), V(3.0, -4.6, 18.0))}
    for x, (sh, el, wr) in arm.items():
        ax = _n(wr - el)
        f.add(Sphere(sh, 2.0), k=0.8)
        f.add(Cone(sh, el, 1.95, 1.5), k=0.5)
        f.add(Cone(el, wr - ax * 0.7, 1.5, 1.3), k=0.25)
        u = _n(np.cross(ax, (0.2, 0.3, 1)))
        C = Local(wr - ax * 0.9, np.stack([u, np.cross(ax, u), ax], 1))
        f.add(_cyl(C, -1.0, 0.55, 1.6, 1.8, 0.2), k=0.06)                                       # turned-back cuff
        side = _n(np.cross(ax, _n(sh - el)))
        inn = _n(_n(sh - el) + ax)
        for j in (-1, 0, 1):                                                                    # creases in the elbow
            m = el - inn * 0.2 + (ax - _n(sh - el)) * 0.7 * j
            p = [f.surface_point(m, _n(inn + side * e), t_max=3.5) for e in (-0.8, -0.4, 0, 0.4, 0.8)]
            if all(o is not None for o in p):
                f.sub(cord(p, [0.08, 0.2, 0.27, 0.2, 0.08]), k=0.2)
    X, Y, Z = f.grid()                                                                          # cloth, and a storm flap over the shoulders
    n3 = Noise3(1.5, seed + 9)
    near = (np.abs(f.d) < 0.9) & (Z > WAIST + 0.6)
    P = [np.broadcast_to(A, f.d.shape)[near] for A in (X, Y, Z)]
    f.d[near] += (fp(0.17, 0.12) * n3(P[0] * 0.5 + P[2] * 0.35, P[1] * 0.6, P[2] * 1.1 - P[0] * 0.55)).astype(np.float32)
    edge = 14.7 - 0.08 * P[0] + 0.25 * np.cos(1.7 * P[0])
    flap = _smoothstep(edge - 0.12, edge + 0.12, P[2]) * (1 - _smoothstep(4.3, 4.9, np.abs(P[0] + 0.7)))
    f.d[near] -= (0.34 * flap * _smoothstep(-1.6, -1.3, P[1])).astype(np.float32)
    # front lap, toggles
    sf = lambda x, z: f.surface_point(V(x, 0, z), V(0, -1, 0), t_max=6)  # noqa: E731
    line = [sf(0.95 - 0.25 * (z - 12), z) for z in (12.2, 13.4, 14.6, 15.8, 16.8)]
    if all(p is not None for p in line):
        f.sub(cord(line, [fp(0.13, 0.12)] * 5), k=0.1)
    for z in (13.2, 14.9, 16.5):
        p = sf(-0.05 - 0.25 * (z - 12), z)
        if p is not None:
            f.add(Cone(p + V(-0.75, 0, -0.08), p + V(0.75, 0, 0.08), 0.36), k=0.05)
    # belt with a buckle; spyglass through it
    Bt = Local(V(0.28, 0.3, WAIST), rot_matrix(0, -5, 0))

    def belt(X, Y, Z):
        q = np.hypot((X - Bt.c[0]) / 3.95, (Y - Bt.c[1]) / 3.22)
        z = Z - WAIST + 0.09 * X
        return np.maximum((q - 1) * 3.2, np.abs(z) - 0.62) * 0.9
    f.add(Func(belt, (-4.2, -3.6, WAIST - 1.3), (4.8, 4.0, WAIST + 1.3)), k=0.05)
    q = sf(0.2, WAIST)
    f.add(Box(q, (0.95, 0.3, 0.85), 0.1), k=0.03)
    f.sub(Box(q + V(0, -0.35, 0), (0.55, 0.25, 0.45), 0.05), k=0.03)
    s0 = V(-3.2, -2.75, WAIST + 2.6)
    S = Local(s0, rot_matrix(6, 14, 0), 1.0)
    for z0, z1, r in ((-5.4, -2.2, 1.0), (-2.3, 0.0, 0.8), (-0.1, 1.5, 0.62)):
        f.add(_cyl(S, z0, z1, r), k=0.04)
        f.add(_cyl(S, z1 - 0.45, z1, r + 0.2), k=0.03)
    f.add(_cyl(S, -5.6, -4.9, 1.2), k=0.04)
    # ---- scarf with a streaming end
    N = Local(V(-1.2, -0.5, 18.75), rot_matrix(14, -8, 0))
    f.add(_ring(N, -0.25, 1.65, 0.85, sq=1.05), k=0.1)
    f.add(_ring(Local(N.c, N.R @ rot_matrix(5, 7, 0)), 0.55, 1.55, 0.68, sq=1.05), k=0.08)
    w = fp(0.46, 0.62)
    sc = [(0.2, 1.2, 18.6, w, 1.0, 1.0), (2.6, 2.6, 19.2, w, 1.15, 1.15), (5.0, 2.7, 18.7, w, 1.25, 1.25), (7.2, 3.8, 19.5, w, 1.3, 1.3), (9.2, 3.6, 19.2, w, 1.35, 1.35)]
    tail = Loft(sc, V(0, 0.25, 1), n=22, blade=True)
    f.add(tail, k=0.1)
    for t in (0.62, 0.7, 0.86, 0.94):                                                          # woven stripes
        c, T, U, Sd, rr = tail.at(t)
        for e in (-1, 1):
            f.sub(Cone(c + Sd * e * (rr[0] * 1.4 + 0.02) - U * 1.0, c + Sd * e * (rr[0] * 1.4 + 0.02) + U * 1.0, 0.13), k=0.06)
    c, T, U, _s, _r = tail.at(1.0)
    for j in range(5):                                                                          # fringe
        o = c + U * (j - 2) * 0.62 - T * 0.2
        f.add(Cone(o, o + T * 0.95, fp(0.38, 0.52), fp(0.33, 0.5)), k=0.05)
    # ---- head
    f.add(Cone(V(-1.15, -0.4, 18.0), V(-1.5, -0.8, 20.6), 1.35, 1.3), k=0.2)
    K = Local(V(-1.7, -1.15, 22.0), rot_matrix(0, 0, -20) @ rot_matrix(4, -6, 0), 1.05)
    _head(f, K)
    rng = np.random.default_rng(seed)
    for row, (z, L) in enumerate(((-0.9, 3.3), (-0.2, 4.0), (0.5, 4.6))):                          # hair, blown to the lee
        for a in np.arange(-22, 106, 21) + 7 * row:
            t = math.radians(a)
            p = K.p((1.7 * math.cos(t), 0.3 + 1.95 * math.sin(t), z))
            d = _n(V(1.0, 0.25 + 0.55 * math.sin(t), -0.2 + rng.uniform(-0.12, 0.12)))
            f.add(lock(p, d, L * rng.uniform(0.75, 1.1), 0.8, V(0, 0.55, 1), V(1.0, 0.1, rng.uniform(-0.15, 0.3)), t=0.36, wob=rng.uniform(0.05, 0.1)), k=0.12)
    f.add(lock(K.p((-1.7, 0.4, 0.3)), V(0.15, 0.7, -0.7), 2.4, 0.6, V(0, 0.7, 0.5), V(1, 0.4, -0.2), t=0.42), k=0.12)  # windward side, flat to the head
    _cap(f, K)
    # ---- hands
    sh, el, wr = arm[-1]
    fw, pn = _n(V(0.05, -0.55, 0.83)), _n(V(0.05, -0.83, -0.55))
    c = wr + V(0.05, -0.45, 1.0)
    bar = c + fw * 0.8 + pn * 1.08
    _lantern(f, bar, 16)
    _hand(f, wr - _n(wr - el) * 0.5, c, fw, pn, 0.68, (25, 75, 75), 0.02, 1, (45, 40))
    sh, el, wr = arm[1]
    c = K.p((2.85, -2.35, -2.15))
    _hand(f, wr - _n(wr - el) * 0.5, c, K.R @ _n(V(-0.05, -0.45, 1.0)), K.R @ V(-0.9, -0.3, 0.0), 0.66, (6, 16, 16), 0.05, -1, (30, 20))
    # ---- base
    g = Field(f.lo, f.lo + (f.n - 1) * f.h, f.h)
    _stones(g, R_top, seed)
    P = _railing(g)
    _gull(g, P(128, 8.55), fp(1.0, 1.12))
    Q = Local(V(6.9, -6.4, 0.35), np.eye(3))
    for i, (r, z, ox, oy) in enumerate(((2.35, 0.45, 0, 0), (2.2, 1.35, 0.15, -0.1), (2.3, 2.2, -0.12, 0.1), (1.25, 0.45, 0, 0))):
        g.add(_ring(Local(Q.c + V(ox, oy, 0), rot_matrix(2 * i, -3 * i, 0)), z, r, 0.5, twist=(21, 20, 22, 12)[i], amp=fp(0.12, 0.1)), k=0.06)
    _rope(g, [V(4.7, -5.6, 0.85), V(3.2, -6.0, 0.75), V(2.0, -7.4, 0.75), V(0.4, -7.7, 0.75), V(-0.8, -8.8, 0.75)])
    O = Local(V(-6.9, -6.0, 0.3), rot_matrix(0, 0, -35), 1.0)                                      # oil can
    g.add(_cyl(O, 0, 2.3, 1.75), k=0.05)
    g.add(_ring(O, 0.25, 1.65, 0.28), k=0.05)
    g.add(_ring(O, 2.2, 1.6, 0.28), k=0.05)
    g.add(_cyl(O, 2.2, 3.4, 1.6, 0.55), k=0.05)
    g.add(_cyl(O, 3.3, 4.0, 0.62), k=0.05)
    r = fp(0.38, 0.52)
    g.add(cord([O.p(p) for p in ((1.3, 0, 1.1), (2.3, 0, 1.9), (2.9, 0, 3.4), (3.6, 0, 3.9))], [0.5, 0.46, r, r]), k=0.12)
    g.add(cord([O.p(p) for p in ((-1.4, 0, 0.8), (-2.5, 0, 1.2), (-2.5, 0, 2.7), (-1.0, 0, 3.1))], [r] * 4), k=0.1)
    f.d = np.minimum(f.d, g.d)
    # ---- keep to the base
    X, Y, Z = f.grid()
    f.d -= fp(0.02, 0.08)
    rad = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - Z)
    f.d = np.maximum(f.d, np.where(Z < 0.4, rad - (R_top - 0.15), rad - (R_b - 0.15))).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    INFO["voids"] = f.fill_voids()
    m = bevel_base(META["diam"]) + f.to_manifold().translate((0, 0, H))
    parts = sorted(m.decompose(), key=lambda q: -q.volume())
    INFO["dropped"] = [(round(q.volume(), 3), [round(c, 1) for c in q.bounding_box()]) for q in parts[1:]]
    print(INFO)
    if parts[1:] and parts[1].volume() > 0.1 and config.QUALITY == "print":
        raise RuntimeError("detached piece")
    return no_specks(parts[0].simplify(config.vox(0.004)))


def measure_height(m):
    """Crown of the cap above the base top (bobble and lantern hand excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lighthouse_keeper.py",
#  "items": [
#   {"id": "detail:lighthouse_keeper", "name": "Lighthouse Keeper", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 25.6, "preview": "dnd-minis/previews/detail/lighthouse_keeper.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["coast"],
#     "features": ["gull", "iron railing", "knitted cap", "old woman", "scarf", "wind-blown storm coat"],
#     "gear": ["oil can", "rope", "spyglass", "storm lantern"],
#     "pose": ["leaning into the gale, lantern held high, calling with a cupped hand"],
#     "race": ["human"],
#     "role": ["townsfolk"]}}
#  ]}
# ///

"""Beacon Keeper (#1776), Medium NPC, 25 mm base: a mountain watchman lighting the signal fire.

- Pose: a lunge at the fire basket, torch thrust down among the logs in the right hand, the left forearm thrown up over
  the brow against the heat, head turned to the flames.
- Dress: a heavy fur cloak of overlapping locks (`_cloak`), open in front, over a belted tunic; fur cap, boots; a full
  beard with frost hanging from it in points.
- Gear: torch, a signal horn on the belt, an oil jar.
- Base: an iron fire basket on a tripod with the first flames climbing, split logs, a snowed-up parapet with merlons.

No Beacon Keeper in the SRD: hit points of the Guard, the stand-in named in the issue.
Conventions: millimetres, Z up above the base top, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smax, smin
from detailed.canine import _n, _smoothstep
from detailed.loft import Loft, cord, lock, no_specks

META = {"name": "Beacon Keeper", "diam": 25.0, "size": "M", "height": 25.5, "color": (176, 158, 136)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "guard",
        "weapons": ["torch"], "gear": ["torch", "signal horn", "oil jar"], "armor": "hide",
        "features": ["fur cloak", "fur cap", "frosted beard", "fire basket", "flames", "split logs", "snowy parapet"],
        "pose": "lunging to light the beacon, forearm raised against the heat"}
INFO = {}
WAIST = 11.6
FIRE = np.array([-6.2, -6.0])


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


def _head(f, K):
    """Weathered face, eyes narrowed at the fire; the beard and cap go on afterwards."""
    E, C = K.ell, K.cone
    f.add(E((0, 0.25, 0.5), (2.0, 2.25, 2.35)), k=0.5)
    f.add(E((0, -0.65, -1.3), (1.55, 1.4, 1.4)), k=0.5)
    for x in (-1, 1):
        f.add(E((x * 1.15, -1.4, -0.3), (0.65, 0.6, 0.5)), k=0.25)
        f.sub(E((x * 0.84, -2.15, 0.4), (0.56, 0.45, 0.33)), k=0.12)
        f.add(K.sphere((x * 0.8, -1.75, 0.38), 0.42), k=0.02)
        f.add(cord([K.p(p) for p in ((x * 0.28, -2.2, 0.68), (x * 0.85, -2.25, 0.95), (x * 1.5, -1.7, 0.82))], V(0.28, 0.34, 0.24) * K.s), k=0.1)
        f.add(cord([K.p(p) for p in ((x * 0.45, -2.0, 0.1), (x * 0.85, -1.98, 0.0), (x * 1.25, -1.65, 0.14))], V(0.12, 0.15, 0.12) * K.s), k=0.08)
        f.add(E((x * 2.02, 0.2, 0.0), (0.32, 0.5, 0.75)), k=0.12)
    f.add(C((0, -2.05, 0.65), (0, -2.75, -0.3), 0.3, 0.46), k=0.15)
    f.add(E((0, -2.3, -0.42), (0.66, 0.45, 0.3)), k=0.12)


def _beard(f, K, rng):
    fp = config.fdm_pick
    for row, (z, y, L, w, n) in enumerate(((-2.3, -1.0, 2.7, 0.62, 7), (-1.7, -1.5, 2.4, 0.6, 7), (-1.0, -1.75, 1.8, 0.5, 6))):
        for u in np.linspace(-1, 1, n):
            a = u * (1.35 if row < 2 else 1.5)
            p = K.p((1.6 * math.sin(a), 0.5 + (y - 0.5) * math.cos(a), z + 0.75 * u * u))
            d = K.R @ _n(V(0.35 * math.sin(a), -0.55 * math.cos(a), -1.0))
            f.add(lock(p, d, L * (1 - 0.3 * u * u) * rng.uniform(0.85, 1.1), w, K.R @ V(math.cos(a), math.sin(a), 0), V(0.25, 0.05, -1), t=0.36, wob=rng.uniform(0.04, 0.1)), k=0.12)
    for x in (-1, 1):                                                                   # moustache
        f.add(lock(K.p((x * 0.2, -2.3, -0.85)), K.R @ _n(V(x * 0.9, -0.2, -0.35)), 2.0, 0.46, K.R @ V(0.3 * x, 0, 1), K.R @ V(x * 0.4, 0.3, -1), t=0.4, wob=0.05), k=0.1)
    f.add(K.ell((0, -2.05, -1.42), (0.5, 0.35, 0.2)), k=0.06)
    r = fp(0.33, 0.5)
    for x, L in ((-1.0, 1.0), (-0.35, 1.5), (0.35, 1.25), (0.95, 0.9)):                 # ice in the beard
        p = K.p((x, -2.05 + 0.25 * abs(x), -3.4 + 0.4 * abs(x)))
        f.add(Cone(p, p + V(0, 0, -L), r + 0.12, r), k=0.12)


def _cap(f, K, rng):
    """Leather crown with four seams and a thick fur band."""
    M = Local(K.p((0, 0.35, 1.25)), K.R @ rot_matrix(-9, 0, 0), K.s)
    f.add(M.ell((0, 0, 0.1), (2.3, 2.5, 2.15)), k=0.05)
    for i in range(4):
        a = math.pi * (i + 0.5) / 2
        f.sub(cord([M.p((2.3 * math.sin(b) * math.cos(a), 2.5 * math.sin(b) * math.sin(a), 0.1 + 2.15 * math.cos(b))) for b in np.linspace(0.15, 1.3, 6)], [0.12] * 6), k=0.1)
    f.add(M.sphere((0, 0, 2.2), 0.42), k=0.1)
    f.add(_ring(M, 0.15, 2.2, 0.62, sq=1.08), k=0.05)
    for j, z in enumerate((0.5, 0.05)):
        for i in range(16):
            a = 2 * math.pi * (i + 0.5 * j) / 16
            d = V(math.cos(a), 1.08 * math.sin(a), 0)
            f.add(lock(M.p(d * 2.55 + V(0, 0, z + 0.25)), M.R @ _n(d * 0.6 + V(0, 0, -0.5)), 1.15, 0.44, M.R @ V(-d[1], d[0], 0), M.R @ _n(V(-0.4 * d[1], 0.4 * d[0], -1)), t=0.34, wob=0.05), k=0.1)
    INFO["top"] = float(M.p((0, 0, 2.25))[2])


# ---- the cloak: radius and centre by height
CZ = (2.0, 6.0, 11.0, 14.5, 16.6, 18.2, 19.4)
CX = (3.0, 2.9, 2.6, 2.1, 1.9, 1.7, 1.6)
CY = (2.6, 2.6, 2.5, 1.9, 1.6, 1.3, 1.1)
CR = (5.9, 5.4, 4.9, 4.9, 4.5, 3.2, 2.2)
OPEN = math.radians(-112)


def _cloak_r(a, z):
    fold = np.cos(8 * a + 1.3 * np.sin(2 * a)) * np.clip((15 - z) / 9, 0, 1)
    return np.interp(z, CZ, CR) * (1 + 0.06 * np.cos(2 * a)) + 0.4 * fold


def _cloak(f, rng):
    fp = config.fdm_pick
    th = fp(1.25, 1.7)

    def half(z):                                                                        # half angle of the front opening
        return np.interp(z, (2, 12, 17, 18.4, 19.4), (1.12, 1.02, 0.95, 0.35, 0.2))

    def shell(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X - np.interp(Z, CZ, CX), Y - np.interp(Z, CZ, CY)
        q, a = np.hypot(x, y), np.arctan2(y, x)
        r = _cloak_r(a, Z)
        d = np.maximum((q - r) * 0.8, np.minimum((r - th - q) * 0.8, (16.8 - Z) * 0.8))
        da = np.abs((a - OPEN + math.pi) % (2 * math.pi) - math.pi)
        d = smax(d, (half(Z) - da) * np.maximum(q, 0.5) * 0.9, 0.35)
        return smax(smax(d, (2.3 + 0.3 * np.cos(5 * a) - Z), 0.3), Z - 19.3, 0.3)
    f.add(Func(shell, (-5, -6, 1.6), (10.5, 10, 19.6)), k=0.15)
    rows = np.r_[np.linspace(4.2, 15.8, 8), 17.1, 18.3]
    for i, z in enumerate(rows):                                                        # pelt, laid from the hem upwards
        r0 = float(np.interp(z, CZ, CR))
        w = 0.82 if z < 17 else 0.7
        n = int(2 * (math.pi - float(half(z))) * r0 / (1.62 * w))
        for j in range(n + 1):
            a = OPEN + float(half(z)) + 0.1 + (2 * math.pi - 2 * float(half(z)) - 0.2) * (j + 0.5 * (i % 2)) / (n + 0.5)
            r = float(_cloak_r(a, z))
            d = V(math.cos(a), math.sin(a), 0)
            p = V(np.interp(z, CZ, CX), np.interp(z, CZ, CY), z) + d * (r - 0.15)
            out = 0.38 if z < 16.5 else 0.75
            f.add(lock(p, _n(d * out + V(0, 0, -1) + rng.uniform(-0.12, 0.12, 3)), rng.uniform(2.5, 3.1), w, V(-d[1], d[0], 0), _n(V(0, 0, -1) + d * 0.02 + rng.uniform(-0.12, 0.12, 3)),
                       t=0.38, wob=rng.uniform(0.04, 0.1) * rng.choice((-1, 1))), k=0.14)


def _flame(f, p, h, r, lean, ph, tip):
    """One tongue of fire: a flat, twisting S-curve drawn out to a point, with a smaller tongue licking off its side."""
    def tongue(p, h, r, lean, ph):
        rows = []
        for t in np.linspace(0, 1, 9):
            w = 0.55 * r * math.sin(4.4 * t + ph) * t ** 0.8
            q = p + V(lean[0] * t * t + w * math.cos(ph), lean[1] * t * t + w * math.sin(ph), h * t)
            b = 1.35 * r * (0.8 + 0.8 * t if t < 0.25 else math.cos((t - 0.25) / 0.75 * math.pi / 2) ** 0.9)
            rows.append((*q, max(tip, 0.7 * b), max(tip, 1.15 * b), max(tip, 1.15 * b)))
        f.add(Loft(rows, V(math.cos(ph), math.sin(ph), 0), n=20, cap=1.0), k=0.3)
        return rows
    m = tongue(p, h, r, lean, ph)
    if h > 3.3:
        q = V(*m[3][:3])
        tongue(q - V(math.cos(ph), math.sin(ph), 0) * 0.7 * r - V(0, 0, 0.8), h * 0.42, r * 0.6, (lean[0] * 0.4 - 0.9 * math.cos(ph), lean[1] * 0.4 - 0.9 * math.sin(ph)), ph + 2.6)


def _basket(f, rng):
    """Iron fire basket on a tripod: bars, hoops, logs, and flames climbing on the torch side."""
    fp = config.fdm_pick
    K = Local(V(*FIRE, 0), np.eye(3))
    r = fp(0.42, 0.54)
    f.add(_cyl(K, 0.2, 6.2, 0.75), k=0.1)
    f.add(_cyl(K, 2.6, 3.4, 1.1), k=0.08)
    for i in range(3):
        a = math.radians(40 + 120 * i)
        d = V(math.cos(a), math.sin(a), 0)
        f.add(cord([K.p(d * 0.5 + V(0, 0, 3.0)), K.p(d * 1.6 + V(0, 0, 2.2)), K.p(d * 2.5 + V(0, 0, 0.5))], [0.55, 0.52, 0.6]), k=0.1)
    f.add(_cyl(K, 5.8, 6.7, 1.3, 1.9), k=0.1)
    f.add(_ring(K, 8.6, 2.55, r), k=0.05)
    f.add(_ring(K, 10.6, 2.95, fp(0.5, 0.58)), k=0.05)
    for i in range(9):
        a = 2 * math.pi * i / 9 + 0.2
        d = V(math.cos(a), math.sin(a), 0)
        f.add(cord([K.p(d * 1.75 + V(0, 0, 6.3)), K.p(d * 2.5 + V(0, 0, 8.4)), K.p(d * 2.95 + V(0, 0, 10.6)), K.p(d * 3.15 + V(0, 0, 11.5))], [r, r, r, r * 1.1]), k=0.08)
    f.add(_cyl(K, 6.3, 9.4, 1.5, 2.1), k=0.1)                                           # embers
    for a, t, z in ((10, 24, 9.0), (75, -20, 9.4), (130, 28, 9.9), (45, -26, 10.3)):
        R = rot_matrix(0, 0, a) @ rot_matrix(0, 90 + t, 0)
        _log(f, K.p((0, 0, z)), R, 2.5, 0.78)
    for x, y, h, q, ph in ((0.3, 0.4, 6.8, 1.15, 0.4), (-1.1, 0.4, 5.2, 0.95, 2.0), (1.2, -0.5, 4.8, 0.9, 3.3), (-0.2, -1.2, 5.4, 1.0, 5.0), (0.6, 1.5, 4.3, 0.85, 1.2), (-1.5, -0.9, 3.6, 0.75, 4.1), (1.8, 0.8, 3.2, 0.7, 0.0)):
        _flame(f, K.p((x, y, 10.0)), h, q, (-0.7 + 0.25 * x, -0.3 + 0.2 * y), ph, fp(0.3, 0.48))


def _log(f, c, R, half, r):
    """Split log along the local z axis: round bark side, flat split face, rings on the ends."""
    L = Local(c, R)

    def fn(X, Y, Z):
        x, y, z = X - c[0], Y - c[1], Z - c[2]
        q = [R[0, i] * x + R[1, i] * y + R[2, i] * z for i in range(3)]
        a, rr = np.arctan2(q[1], q[0]), np.hypot(q[0], q[1])
        d = rr - r - 0.05 * np.cos(9 * a + 0.8 * q[2])
        d = smax(d, -0.35 * r - q[0], 0.12)
        cap = np.abs(q[2]) - half + 0.05 * np.cos(rr * 14)
        return smax(d, cap, 0.12) * 0.9
    m = half + r + 0.2
    f.add(Func(fn, L.c - m, L.c + m), k=0.05)


def _parapet(f, rng, n3):
    """Curved wall of squared blocks behind him, three merlons, snow on every ledge."""
    R, w = 10.45, 1.2
    for c, (z, h, step, off) in enumerate(((1.1, 1.15, 26, 0), (3.2, 1.05, 26, 13))):
        for a in np.arange(18 + off, 172 - off + 1, step):
            if c and not 25 < a < 165:
                continue
            q = math.radians(a)
            f.add(Box(V(R * math.cos(q), R * math.sin(q), z), V(w + rng.uniform(-0.1, 0.1), R * math.radians(step) / 2 - 0.1, h), 0.28, rot_matrix(0, 0, a) @ rot_matrix(*rng.uniform(-2, 2, 2), 0)), k=0.03)
    for a in np.linspace(8, 178, 60):                                                   # mortar core
        q = math.radians(a)
        f.add(Box(V(R * math.cos(q), R * math.sin(q), 1.6), V(w - 0.35, 0.5, 2.3 if 22 < a < 166 else 0.6), 0.1, rot_matrix(0, 0, a)), k=0.02)
    for a in (34, 93, 152):
        q = math.radians(a)
        c = V(R * math.cos(q), R * math.sin(q), 5.4)
        M = Local(c, rot_matrix(0, 0, a))
        f.add(M.box((0, 0, 0), (w, 2.0, 1.4), 0.28), k=0.03)
        f.add(M.ell((0, 0, 1.45), (1.25, 2.05, 0.75)), k=0.3)
        f.add(M.ell((-0.8, 0.7, 1.1), (0.75, 0.9, 0.75)), k=0.3)
    for a in np.arange(30, 162, 5.5):                                                   # snow in the embrasures and at the foot of the wall
        if min(abs(a - b) for b in (34, 93, 152)) > 10:
            q = math.radians(a)
            f.add(Ellipsoid(V(R * math.cos(q), R * math.sin(q), 4.2), (1.25, 1.25, 0.55 + 0.2 * rng.random())), k=0.4)
    for a in np.arange(12, 176, 9):
        q = math.radians(a)
        s = rng.uniform(1.1, 1.8)
        f.add(Ellipsoid(V(9.0 * math.cos(q), 9.0 * math.sin(q), 0.3), (s, s, 0.7 * s)), k=0.6)


def _floor(f, R_top, seed):
    """Flagstones with wind-packed snow lying over part of them."""
    n1, n2, n3 = Noise2(0.9, seed), Noise2(3.4, seed + 1), Noise2(1.3, seed + 2)
    rng = np.random.default_rng(seed)
    off = rng.uniform(-0.12, 0.12, 64)

    def fn(X, Y, Z):
        X, Y = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
        x, y = 0.94 * X + 0.34 * Y, -0.34 * X + 0.94 * Y
        row = np.floor(y / 4.2)
        b = x / 5.4 + 0.5 * (row % 2) + 0.13 * row
        fx, fy = b - np.floor(b), y / 4.2 - row
        e = np.clip((np.minimum(np.minimum(fx, 1 - fx) * 5.4, np.minimum(fy, 1 - fy) * 4.2) - 0.16) / 0.4, 0, 1)
        e = e * e * (3 - 2 * e)
        idx = ((row * 11 + np.floor(b)) % 64).astype(int)
        h = 0.12 + (0.42 + off[idx] + 0.05 * n1(X, Y)) * e
        hot = np.exp(-(((X - FIRE[0]) ** 2 + (Y - FIRE[1]) ** 2) / 22))                 # melted clear round the basket
        snow = 0.42 + 0.75 * n2(X, Y) + 0.1 * n3(X, Y) - 1.3 * hot
        h = -smin(-h, -snow, 0.15)
        fade = np.clip((R_top - 0.2 - np.hypot(X, Y)) / 0.8, 0, 1)
        return (Z - (h * fade - 0.12)) * 0.8
    f.add(Func(fn, (-R_top, -R_top, -0.6), (R_top, R_top, 1.8)), k=0.0)


def build(seed=1776):
    INFO.clear()
    fp = config.fdm_pick
    rng = np.random.default_rng(seed)
    R_b, H, R_top = base_dims(META["diam"])
    f = Field((-R_b, -R_b, -0.6), (R_b, R_b, 29.5), config.vox(0.092))
    # ---- legs, boots with fur tops
    for hp, kn, an, yaw in ((V(1.4, 1.8, 10.6), V(-0.7, -2.2, 6.9), V(-0.9, -1.7, 1.9), -26), (V(4.0, 2.6, 10.4), V(4.9, 2.6, 6.0), V(5.4, 4.6, 1.9), 22)):
        f.add(Cone(hp, kn, 2.0, 1.6), k=0.3)
        ax = _n(an - kn)
        f.add(Cone(kn, an, 1.6, 1.25), k=0.3)
        f.add(Cone(kn + ax * 1.4, an, 1.7, 1.3), k=0.1)
        u = _n(np.cross(ax, (0, 1, 0)))
        B = np.stack([u, np.cross(ax, u), ax], 1)
        for i in range(11):                                                             # fur turned over the boot tops
            a = 2 * math.pi * i / 11
            d = B @ V(math.cos(a), math.sin(a), 0)
            f.add(lock(kn + ax * 1.1 + d * 1.5, _n(d * 0.6 + ax), 1.6, 0.52, np.cross(ax, d), ax, t=0.36, wob=0.05), k=0.1)
        f.add(_ring(Local(kn + ax * 3.1, B), 0, 1.35, 0.26), k=0.1)
        S = Local(V(an[0], an[1], 0.45), rot_matrix(0, 0, yaw))
        f.add(S.ell((0, -1.4, 0.85), (1.25, 2.2, 1.0)), k=0.4)
        f.add(S.ell((0, 0.35, 0.8), (1.15, 1.2, 1.1)), k=0.4)
        f.add(S.box((0, -1.0, 0.1), (1.25, 2.6, 0.32), 0.3), k=0.05)
        f.add(S.box((0, 0.7, 0.2), (1.15, 0.85, 0.5), 0.2), k=0.05)
    # ---- tunic
    f.add(Loft([(2.7, 1.8, 7.4, 4.0, 3.5, 3.0), (2.7, 2.0, 9.6, 3.7, 3.1, 2.8), (2.6, 2.1, WAIST, 3.3, 2.7, 2.6)], V(0, -1, 0), n=14, cap=0.12), k=0.2)
    f.add(Loft([(2.6, 2.1, WAIST - 0.6, 3.3, 2.7, 2.6), (2.3, 1.8, 13.5, 3.5, 2.8, 2.7), (1.9, 1.4, 15.6, 3.8, 3.0, 2.8), (1.6, 1.0, 17.2, 3.4, 2.5, 2.5), (1.4, 0.6, 18.8, 1.8, 1.6, 1.7)], V(0, -1, 0), n=22), k=0.2)
    X, Y, Z = f.grid()
    near = (np.abs(f.d) < 0.9) & (Z > 7.0)
    P = [np.broadcast_to(A, f.d.shape)[near] for A in (X, Y, Z)]
    a = np.arctan2(P[1] - 1.9, P[0] - 2.7)
    f.d[near] -= (fp(0.24, 0.18) * np.cos(11 * a) * np.clip((WAIST - P[2]) / 3, 0, 1) + fp(0.15, 0.1) * Noise3(1.5, seed)(P[0] * 0.5, P[1] * 0.6, P[2]) * (P[2] > WAIST)).astype(np.float32)
    c = V(2.6, 2.1, WAIST)

    def belt(X, Y, Z):
        return np.maximum((np.hypot((X - c[0]) / 3.62, (Y - c[1]) / 3.02) - 1) * 3.0, np.abs(Z - WAIST) - 0.62) * 0.9
    f.add(Func(belt, c - (4, 3.4, 0.8), c + (4, 3.4, 0.8)), k=0.05)
    sf = lambda x, z: f.surface_point(V(x, 1.5, z), V(-0.15, -1, 0), t_max=7)  # noqa: E731
    q = sf(1.9, WAIST)
    f.add(Box(q, (0.95, 0.3, 0.85), 0.1), k=0.03)
    f.sub(Box(q + V(0, -0.35, 0), (0.55, 0.25, 0.45), 0.05), k=0.03)
    pts = [f.surface_point(V(2.0, 1.5, z), V(x, -1, 0), t_max=7) for x, z in ((0.75, 17.0), (0.42, 15.8), (0.05, 14.6), (-0.4, 13.4), (-0.95, 12.3))]
    if all(p is not None for p in pts):                                                 # strap from the left shoulder
        w = fp(0.36, 0.5)
        f.add(Loft([(*p, 0.75, w, w) for p in pts], V(0, -1, 0), n=16), k=0.05)
        for p in pts[1:4]:
            f.add(Sphere(p + V(0, -w, 0), 0.3), k=0.04)
    _cloak(f, rng)
    # ---- signal horn on the left of the belt
    hn = [V(5.4, -2.5, 12.0), V(5.0, -2.8, 10.6), V(4.1, -2.5, 9.4), V(2.9, -2.4, 8.7), V(1.8, -2.2, 8.7)]
    f.add(cord(hn, [1.25, 1.05, 0.82, 0.62, fp(0.45, 0.52)]), k=0.05)
    ax = _n(hn[0] - hn[1])
    M = Local(hn[0] + ax * 0.6, np.stack([_n(np.cross(ax, (0, 1, 0))), np.cross(ax, _n(np.cross(ax, (0, 1, 0)))), ax], 1))
    f.add(_cyl(M, -0.9, 0.7, 1.25, 1.55), k=0.05)
    f.sub(_cyl(M, 0.1, 1.2, 0.6, 1.1), k=0.05)
    f.add(_ring(M, -0.7, 1.2, 0.3), k=0.04)
    f.add(Sphere(hn[3], 0.85), k=0.05)
    f.add(cord([hn[3], V(3.0, -1.7, 10.2), V(3.2, -1.1, WAIST)], [fp(0.36, 0.52)] * 3), k=0.1)
    # ---- arms
    K = Local(V(1.0, -0.35, 21.9), rot_matrix(0, 0, -26) @ rot_matrix(3, 5, 0), 1.05)
    hl = K.p((0.8, -3.3, 3.1))
    tor = _n(V(FIRE[0] + 0.3, FIRE[1] + 0.4, 12.0) - V(-3.3, -3.4, 15.2))
    grip = V(-3.3, -3.4, 15.2)
    fw = V(0.2, -1.0, 0.2)
    fw = _n(fw - tor * float(fw @ tor))
    pn = np.cross(tor, fw)
    pn = pn if pn[0] > 0 else -pn
    hr = grip - fw * 0.55 - pn * 1.05
    arm = ((V(-1.4, 0.7, 16.7), V(-4.1, 0.9, 13.3), hr - fw * 1.3 - V(0, 0, 0.1)), (V(4.2, 0.6, 17.0), V(6.3, -1.7, 20.9), hl + V(1.7, 0.35, -0.8)))
    for sh, el, wr in arm:
        ax = _n(wr - el)
        f.add(Sphere(sh, 2.0), k=0.6)
        f.add(Cone(sh, el, 1.9, 1.5), k=0.4)
        f.add(Cone(el, wr - ax * 0.5, 1.5, 1.25), k=0.25)
        side, inn = _n(np.cross(ax, _n(sh - el))), _n(_n(sh - el) + ax)
        for j in (-1, 0, 1):                                                            # creases in the elbow
            m = el - inn * 0.2 + (ax - _n(sh - el)) * 0.7 * j
            p = [f.surface_point(m, _n(inn + side * e), t_max=3.0) for e in (-0.8, -0.4, 0, 0.4, 0.8)]
            if all(o is not None for o in p):
                f.sub(cord(p, [0.08, 0.2, 0.27, 0.2, 0.08]), k=0.2)
        u = _n(np.cross(ax, (0.2, 0.3, 1)))
        B = np.stack([u, np.cross(ax, u), ax], 1)
        C, n3 = Local(wr - ax * 0.95, B), Noise3(0.55, seed + 3)                         # fur cuffs
        g = _ring(C, 0, 1.12, 0.72)
        f.add(Func(lambda X, Y, Z, g=g: g(X, Y, Z) + 0.26 * n3(*np.broadcast_arrays(X, Y, Z)), *g.bbox()), k=0.08)
    # ---- torch
    b, t = grip - tor * 2.3, grip + tor * 4.4
    f.add(Cone(b, t, 0.52, 0.6), k=0.05)
    f.add(Sphere(b, 0.7), k=0.08)
    u = _n(np.cross(tor, (0, 0, 1)))
    M = Local(t, np.stack([u, np.cross(tor, u), tor], 1))
    f.add(_cyl(M, -2.0, 0.6, 0.85, 1.15), k=0.08)
    for z in (-1.8, -1.0, -0.2):
        f.add(_ring(M, z, 0.85 + 0.12 * (z + 2), 0.26), k=0.05)
    for i in range(3):
        a = 2.1 * i
        _flame(f, t + V(0.6 * math.cos(a), 0.6 * math.sin(a), 0.1), 3.4 - 0.5 * i, 0.8, (-0.9, -0.2), 1.7 * i, fp(0.3, 0.48))
    # ---- head
    f.add(Cone(V(1.4, 0.6, 18.0), V(1.1, 0.0, 20.8), 1.6, 1.45), k=0.3)
    _head(f, K)
    for a in np.linspace(-0.35, math.pi + 0.35, 11):                                    # hair at the neck
        d = K.R @ V(math.cos(a), math.sin(a), 0)
        f.add(lock(K.p((1.8 * math.cos(a), 0.35 + 1.95 * math.sin(a), 0.5)), _n(d * 0.25 + V(0, 0, -1)), 3.0, 0.62, np.cross(V(0, 0, 1), d), _n(d * 0.4 + V(0, 0, -1)), t=0.4, wob=0.08), k=0.12)
    _beard(f, K, rng)
    _cap(f, K, rng)
    _hand(f, arm[0][2], hr, fw, pn, 0.68, (25, 75, 75), 0.02, 1 if float(np.cross(pn, fw) @ tor) > 0 else -1, (45, 40))
    _hand(f, arm[1][2], hl, _n(V(-1.0, -0.25, 0.3)), V(-0.25, -0.8, -0.35), 0.68, (4, 12, 14), 0.1, -1, (15, 15))
    # ---- base
    g = Field(f.lo, f.lo + (f.n - 1) * f.h, f.h)
    _floor(g, R_top, seed)
    _parapet(g, rng, None)
    _basket(g, rng)
    for x, y, z, a, r in ((6.6, -5.6, 1.1, 32, 1.05), (8.1, -3.5, 1.1, 38, 1.0), (7.3, -4.5, 2.5, 26, 1.0), (4.6, -7.6, 0.95, 60, 0.9)):
        _log(g, V(x, y, z), rot_matrix(0, 0, a) @ rot_matrix(0, 90, 0) @ rot_matrix(0, 0, 40 * x), 2.4, r)
    J = Local(V(0.3, -8.3, 0.35), rot_matrix(0, 0, 20))                                  # oil jar
    g.add(J.ell((0, 0, 1.6), (1.65, 1.65, 1.7)), k=0.05)
    g.add(_cyl(J, 0, 0.6, 1.05), k=0.15)
    g.add(_cyl(J, 2.8, 4.0, 0.75), k=0.15)
    g.add(_ring(J, 3.9, 0.72, 0.32), k=0.05)
    g.add(_cyl(J, 3.8, 4.7, 0.55), k=0.05)
    for x in (-1, 1):
        g.add(cord([J.p(p) for p in ((x * 0.7, 0, 3.5), (x * 1.6, 0, 3.4), (x * 1.55, 0, 2.2))], [fp(0.34, 0.5)] * 3), k=0.1)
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
    """Crown of the cap above the base top (the raised hand and the flames excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/beacon_keeper.py",
#  "items": [
#   {"id": "detail:beacon_keeper", "name": "Beacon Keeper", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 25.5, "preview": "dnd-minis/previews/detail/beacon_keeper.jpg", "hp": 11, "armor_class": 16, "challenge": 0.125, "stat_block": "Guard (SRD 5.1)", "engraved": "HP 11 (Guard)",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["mountain"],
#     "features": ["fire basket", "flames", "frosted beard", "fur cap", "fur cloak", "snowy parapet", "split logs"],
#     "gear": ["oil jar", "signal horn", "torch"],
#     "pose": ["lunging to light the beacon, forearm raised against the heat"],
#     "race": ["human"],
#     "role": ["guard"],
#     "weapons": ["torch"]}}
#  ]}
# ///

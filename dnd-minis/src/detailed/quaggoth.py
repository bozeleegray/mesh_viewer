"""Quaggoth (#1073), Medium, 25 mm base: a shaggy pale brute of the Underdark, half climbed down from a rock spire.

- Pose: hanging from the spire by its left hand, the left foot on a ledge and the right on the cave floor, leaning out
  over its prey with the jaws open and the long claws of the right hand spread to rake.
- Body: long arms, short bent legs, a deep chest; face, chest, hands and feet are bare. Coat of overlapping locks
  (`loft.lock`): a mantle over the shoulders, fringes on the arms, breeches, and a ruff round the head.
- Head: between bear and ape. Short broad muzzle, heavy brow, small round ears, four fangs, tongue.
- An escaped thrall: a broken shackle with three links of chain on the right wrist.
- Base: split cave rock, claw marks raked down the spire, a cluster of toadstools, a skull.

Kept distinct from the Yeti and the Abominable Yeti: Medium, no horns, climbing, on Underdark rock.
No SRD stat block, so the base carries the name only. Size Medium was not checked against the 2025 book.

Conventions: millimetres, Z up above the base top, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix
from detailed.abominable_yeti import _ice
from detailed.canine import _n, _smoothstep
from detailed.loft import Loft, cord, lock, muscle, no_specks

META = {"name": "Quaggoth", "diam": 25.0, "size": "M", "height": 27.5, "color": (206, 204, 198)}
TAGS = {"category": "monster", "race": "quaggoth", "creature_type": "monstrosity", "role": "brute",
        "weapons": ["claws"], "gear": ["broken shackle", "chain"], "armor": "none",
        "features": ["shaggy fur", "fangs", "long claws", "rock spire", "toadstools", "skull"],
        "pose": "climbing down a rock spire, one clawed hand spread to rake"}
INFO = {}
DOWN = np.array([0, 0, -1.0])


def V(*p):
    return np.array(p, float)


def _claw(f, e, t, bend, r, L):
    """Hooked claw from e along t, curling toward `bend`."""
    f.add(cord([e - t * 0.2, e + t * 0.45 * L, e + _n(t + bend * 0.45) * L], [r, r * 0.85, config.fdm_pick(0.2, 0.46)]), k=0.06)


def _hand(f, wr, c, fwd, palm, s, curl, spread, thumb, claw):
    """Four thick fingers and a thumb round the palm centre c. curl: bend of the finger joints in degrees."""
    fwd = _n(fwd)
    pn = _n(palm - fwd * float(palm @ fwd))
    sd = np.cross(pn, fwd)
    f.add(Cone(wr, c, 1.25 * s, 1.35 * s), k=0.5)
    f.add(Ellipsoid(c, V(1.95, 1.0, 1.7) * s, np.stack([sd, pn, fwd], 1)), k=0.5)

    def finger(o, d, seg, r, cu):
        p, a = o, 0.0
        for i, (L, b) in enumerate(zip(seg, cu)):
            a += math.radians(b)
            q = p + (d * math.cos(a) + pn * math.sin(a)) * L * s
            f.add(Cone(p, q, r * s, r * s * 0.94), k=0.25 if i == 0 else 0.1)
            f.add(Sphere(q - pn * 0.1 * s, r * s * 1.06), k=0.08)
            p = q
        _claw(f, p, d * math.cos(a) + pn * math.sin(a), pn, max(0.52 * s, 0.4), claw)
    for i in range(4):
        u = i - 1.5
        finger(c + sd * u * 0.98 * s + fwd * 1.1 * s, _n(fwd + sd * spread * u), (1.75, 1.35) if i in (1, 2) else (1.5, 1.2), 0.7, curl)
    finger(c + sd * thumb * 1.5 * s - fwd * 0.3 * s, _n(fwd * 0.6 + sd * thumb), (1.3, 1.1), 0.72, (curl[0] * 0.6, curl[1] * 0.7))


def _foot(f, an, c, yaw, s):
    a = math.radians(yaw)
    F, S, up = V(math.sin(a), -math.cos(a), 0), V(math.cos(a), math.sin(a), 0), V(0, 0, 1)
    f.add(Cone(an, c + up * 1.2 * s - F * 1.3 * s, 1.6 * s, 1.35 * s), k=0.5)
    f.add(Cone(an - up * 0.4 * s, c + up * 0.9 * s + F * 1.4 * s, 1.5 * s, 1.0 * s), k=0.5)
    f.add(Ellipsoid(c + up * 0.6 * s + F * 0.6 * s, V(2.0, 2.8, 0.9) * s, rot_matrix(0, 0, yaw)), k=0.4)
    for i in range(4):
        u = i - 1.5
        d = _n(F + S * 0.18 * u)
        q = c + S * u * 0.98 * s + F * (2.8 - 0.18 * u * u) * s + up * 0.72 * s
        f.add(Ellipsoid(q, V(0.66, 0.95, 0.7) * s, rot_matrix(0, 0, yaw)), k=0.15)
        _claw(f, q + d * 0.6 * s, d, DOWN, 0.42, 1.5 * s)


def _head(f, K):
    fp, s = config.fdm_pick, K.s
    E, C = K.ell, K.cone
    f.add(E((0, 0.5, 0.5), (2.8, 3.0, 2.6)), k=0.8)
    f.add(E((0, -2.2, -0.35), (2.0, 2.3, 1.35), rot_matrix(-6, 0, 0)), k=0.6)          # muzzle
    f.add(E((0, -1.4, -3.0), (1.6, 2.5, 0.85), rot_matrix(26, 0, 0)), k=0.5)            # dropped jaw
    f.sub(E((0, -3.0, -1.95), (1.3, 2.6, 0.85), rot_matrix(12, 0, 0)), k=0.15)          # gape
    f.add(E((0, -1.9, -2.55), (0.75, 1.7, 0.4), rot_matrix(24, 0, 0)), k=0.12)          # tongue
    f.add(E((0, -4.25, 0.25), (1.05, 0.6, 0.68)), k=0.15)                                # nose
    for x in (-1, 1):
        f.sub(E((x * 0.42, -4.75, 0.15), (0.24, 0.35, 0.2)), k=0.05)
        f.sub(E((x * 1.3, -2.3, 1.1), (0.7, 0.75, 0.5)), k=0.15)
        f.add(K.sphere((x * 1.28, -1.95, 1.05), 0.52), k=0.03)
        f.sub(K.sphere((x * 1.36, -2.5, 1.02), 0.16), k=0.02)
        f.add(cord([K.p(q) for q in ((x * 0.3, -2.7, 1.2), (x * 1.2, -2.6, 1.8), (x * 2.2, -1.5, 1.95), (x * 2.7, -0.4, 1.5))], V(0.5, 0.62, 0.58, 0.4) * s), k=0.25)
        f.add(E((x * 1.8, -1.5, -0.1), (0.85, 1.0, 0.65)), k=0.35)
        f.add(E((x * 2.6, 0.7, 2.5), (1.15, 0.7, 1.2), rot_matrix(0, x * 25, 0)), k=0.25)    # round ears
        f.sub(E((x * 2.7, 0.05, 2.6), (0.65, 0.5, 0.7), rot_matrix(0, x * 25, 0)), k=0.12)
        for j in range(3):                                                               # snarl creases
            f.sub(cord([K.p((x * (0.7 + 0.22 * j), -3.7 + 0.5 * j, 0.95)), K.p((x * (1.35 + 0.2 * j), -3.5 + 0.55 * j, 0.0))], [0.1, 0.13]), k=0.06)
        f.add(C((x * 1.0, -3.65, -1.0), (x * 0.98, -3.85, -2.3), 0.48, fp(0.26, 0.46)), k=0.08)
        f.add(C((x * 1.0, -3.2, -3.5), (x * 1.08, -3.55, -2.3), 0.48, fp(0.26, 0.46)), k=0.08)
        f.add(C((x * 0.38, -4.0, -1.1), (x * 0.38, -4.1, -1.65), fp(0.36, 0.46), fp(0.29, 0.45)), k=0.05)
        f.add(C((x * 0.36, -3.5, -3.75), (x * 0.36, -3.65, -3.2), fp(0.36, 0.46), fp(0.29, 0.45)), k=0.05)
        for j in range(2):
            f.add(C((x * 1.2, -2.7 + 0.8 * j, -1.1), (x * 1.18, -2.7 + 0.8 * j, -1.7), fp(0.36, 0.46), fp(0.29, 0.45)), k=0.05)


def _rock(f, seed):
    """The spire, with its ledge, split floor plates and rubble."""
    for c, r, q, n in (((4.2, 4.2, 1.6), 5.6, (1.05, 0.95, 0.9), 15), ((5.0, 4.8, 9.0), 4.6, (1.0, 0.95, 1.25), 14), ((5.9, 5.0, 17.0), 3.8, (1.0, 0.95, 1.5), 13),
                       ((6.9, 5.2, 25.0), 3.1, (1.0, 0.95, 1.45), 13), ((7.0, 5.2, 29.6), 2.5, (1.05, 1.0, 1.35), 12),
                       ((6.0, -2.6, 1.7), 4.2, (1.0, 1.0, 0.95), 13), ((-7.6, 6.0, 0.6), 2.4, (1.1, 0.9, 0.9), 12), ((-4.4, 8.6, 0.4), 1.7, (1, 1, 1), 11)):
        seed += 1
        f.add(_ice(V(*c), r, seed, q, n), k=0.35)
    crack = Noise3(2.6, seed + 40)
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.6
    P = [np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Z)]
    f.d[band] += (0.10 * Noise3(0.9, seed + 41)(*P) + config.fdm_pick(0.34, 0.2) * np.exp(-(crack(P[0], P[1], 0.6 * P[2]) / 0.11) ** 2)).astype(np.float32)


def _floor(f, R_top, seed):
    n1, n2 = Noise2(3.4, seed), Noise2(1.0, seed + 1)

    def fn(X, Y, Z):
        X, Y = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
        h = 0.55 + 0.35 * n1(X, Y) + 0.1 * n2(X, Y) - 0.35 * np.clip(1 - np.abs(n1(X + 20, Y)) / 0.09, 0, 1)
        w = np.clip((R_top - 0.2 - np.hypot(X, Y)) / 0.9, 0, 1)
        return (Z - (h * w - 0.12)) * 0.8
    f.add(Func(fn, (-R_top, -R_top, -0.6), (R_top, R_top, 1.8)), k=0.3)


def _toadstool(f, x, y, h, r):
    top = V(x * 1.03, y * 1.03, h)
    f.add(Cone(V(x, y, 0), top, 0.3 * r + 0.3, 0.2 * r + 0.3), k=0.3)

    def cap(X, Y, Z):
        q = np.hypot(X - top[0], Y - top[1])
        return np.maximum((np.sqrt(q ** 2 + ((Z - top[2]) / 0.75) ** 2) - r) * 0.8, top[2] - 0.35 * (1 - q / r) - Z)
    f.add(Func(cap, top - r - 0.2, top + r + 0.2), k=0.15)


def _skull(f, c, R, s):
    K = Local(c, R, s)
    f.add(K.ell((0, 0, 0), (1.8, 2.2, 1.8)), k=0.15)
    f.add(K.box((0, -1.6, -1.1), (1.1, 0.8, 0.9), 0.35), k=0.35)
    for x in (-1, 1):
        f.sub(K.sphere((x * 0.78, -2.05, -0.1), 0.58), k=0.08)
    f.sub(K.ell((0, -2.4, -0.95), (0.3, 0.45, 0.4)), k=0.05)


def _torus(f, c, n, R, r, k=0.04, squash=1.0, u=None):
    """Ring round the axis n; squash stretches it along u (chain links)."""
    n = _n(n)
    u = _n(np.cross(n, (0.3, 0.9, 0.2))) if u is None else _n(u - n * float(u @ n))
    v = np.cross(n, u)
    p = [c + (u * math.cos(a) * squash + v * math.sin(a)) * R for a in np.linspace(0, 2 * math.pi, 17)]
    for a, b in zip(p, p[1:]):
        f.add(Cone(a, b, r), k=k)


def build(seed=1073):
    INFO.clear()
    fp = config.fdm_pick
    R_b, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    h = config.vox(0.112)
    lo, hi = (-R_b, -R_b, -0.6), (R_b, R_b, 36.0)
    # ---- the beast, on its own field so that the fur is never rooted on the rock
    f = Field(lo, hi, h)
    up = _n(V(0, 0.8, 0.6))
    body = Loft([(-0.6, 1.8, 10.2, 2.6, 2.2, 2.2), (-0.8, 1.2, 12.6, 3.9, 3.0, 3.0), (-1.2, 0.2, 16.0, 4.1, 3.1, 3.4), (-1.5, -1.2, 19.6, 5.2, 3.7, 4.0),
                 (-1.8, -2.8, 22.4, 5.0, 3.4, 3.6), (-2.0, -4.2, 23.8, 3.2, 2.5, 2.7)], up, n=26)
    f.add(body)
    K = Local(V(-2.6, -6.4, 24.6), rot_matrix(0, 0, -14) @ rot_matrix(8, 0, 0) @ rot_matrix(0, -7, 0), 0.92)
    f.add(Cone(V(-1.9, -3.2, 22.8), K.p((0, 1.0, 0.2)), 3.2, 2.5), k=1.0)
    arm = {1: (V(3.2, -1.8, 22.0), V(8.0, -2.0, 23.4), V(7.0, 0.0, 27.0)), -1: (V(-5.6, -1.4, 21.4), V(-8.6, 0.8, 16.4), V(-6.6, -3.6, 13.2))}
    leg = {1: (V(1.9, 1.4, 11.8), V(5.4, -3.6, 12.2), V(5.6, 0.0, 8.0), V(5.8, -2.2, 5.6), 12), -1: (V(-3.0, 1.6, 11.6), V(-5.6, -2.2, 7.6), V(-4.6, 1.6, 3.6), V(-4.8, -0.6, 0.6), -16)}
    for x in (-1, 1):
        sh, el, wr = arm[x]
        f.add(Sphere(sh, 2.75), k=1.0)
        f.add(Cone(sh, el, 2.2, 1.65), k=0.7)
        f.add(muscle(sh + (el - sh) * 0.1, sh + (el - sh) * 0.95, 1.75, 1.95, 0.6), k=0.5)
        f.add(Cone(el, wr, 1.85, 1.2), k=0.5)
        f.add(muscle(el, el + (wr - el) * 0.75, 1.95, 2.05, 0.55), k=0.5)
        hp, kn, an, so, yaw = leg[x]
        f.add(Sphere(hp, 2.75), k=0.9)
        f.add(Cone(hp, kn, 2.6, 1.9), k=0.7)
        f.add(Cone(kn, an, 1.9, 1.25), k=0.5)
        f.add(Ellipsoid(kn + (an - kn) * 0.35 + [0, 0.5, 0], (1.75, 1.75, 2.0)), k=0.5)
        _foot(f, an, so, yaw, 0.82)
        c, _t, _u, _s, _r = body.at(0.72)
        f.add(Ellipsoid(c + V(x * 2.1, -3.2, -0.6), (2.3, 1.5, 1.9), rot_matrix(-25, 0, x * 14)), k=0.6)          # pectorals
    for i in range(3):                                                                                              # belly creases
        pts = [f.surface_point(V(-1.0 + x, 0.4, 16.8 - 1.5 * i), V(0, -1, -0.1), t_max=9) for x in (-1.8, -0.9, 0, 0.9, 1.8)]
        if all(p is not None for p in pts):
            f.sub(cord(pts, [0.1, 0.2, 0.24, 0.2, 0.1]), k=0.2)
    # ---- coat
    bare = Field(lo, hi, h)
    bare.d = f.d.copy()

    def tuft(o, d, flow, L, w, lift=0.24, droop=0.4, t_max=6.0, zmin=2.2):
        q = bare.surface_point(o, d, t_max=t_max)
        if q is None or q[2] < zmin:
            return
        nr = _n([float(bare.sample([q + 0.3 * e])[0] - bare.sample([q - 0.3 * e])[0]) for e in np.eye(3)])
        fl = np.asarray(flow, float)
        fl = fl - nr * float(fl @ nr)
        if np.linalg.norm(fl) < 0.15:
            return
        fl = _n(fl)
        d0 = _n(fl + nr * lift + rng.uniform(-0.1, 0.1, 3))
        b = _n(fl - nr * 0.12 + DOWN * droop + rng.uniform(-0.12, 0.12, 3))
        f.add(lock(q - nr * 0.25, d0, L * rng.uniform(0.85, 1.15), w * rng.uniform(0.85, 1.15), np.cross(d0, nr), b, t=0.36, n=9,
                   wob=rng.uniform(0.04, 0.1) * rng.choice((-1, 1))), k=0.14)
        INFO["locks"] = INFO.get("locks", 0) + 1

    def limb(a, b, rows, n, L, w, flow, skip=None, droop=0.5):
        ax = _n(b - a)
        e1 = _n(np.cross(ax, (0.3, 1.0, 0.2)))
        e2 = np.cross(ax, e1)
        for i, u in enumerate(rows):
            for j in range(n):
                g = 2 * math.pi * (j + 0.5 * (i % 2)) / n + rng.uniform(-0.15, 0.15)
                d = e1 * math.cos(g) + e2 * math.sin(g)
                if skip is None or not skip(d):
                    tuft(a + (b - a) * u, d, flow, L, w, droop=droop, t_max=3.8)
    for x in (-1, 1):       # legs first: the coat of the trunk falls over them
        hp, kn, an, _so, _y = leg[x]
        limb(kn, an, (0.75, 0.5, 0.25, 0.0), 10, 2.3, 0.72, DOWN + _n(an - kn) * 0.6)
        limb(hp, kn, (0.95, 0.7, 0.45, 0.2), 10, 2.7, 0.78, DOWN + _n(kn - hp) * 0.4, skip=lambda d, x=x: d[0] * x < -0.6)
        for a, u in ((-60, 0.5), (-20, 0.7), (20, 0.7), (60, 0.5), (-40, 0.1), (0, 0.25), (40, 0.1), (-20, -0.35), (20, -0.35)):   # kneecap
            tuft(kn, _n(V(math.sin(math.radians(a)) + 0.25 * x, -math.cos(math.radians(a)), u)), DOWN + V(0, -0.2, 0), 2.4, 0.72, 0.2, 0.6)
        sh, el, wr = arm[x]
        fl = _n(wr - el) if x < 0 else DOWN + V(0, 0.2, 0)
        limb(el, wr, (0.8, 0.6, 0.4, 0.2, 0.02) if x > 0 else (0.42, 0.25, 0.08, -0.05), 9, 2.6, 0.72, fl + DOWN * 0.4)
        limb(sh, el, (0.9, 0.68, 0.46, 0.24, 0.0), 10, 2.9, 0.78, _n(el - sh) * 0.7 + DOWN * 0.8, droop=0.8)
    for i, t in enumerate(np.linspace(0.05, 0.97, 13)):
        c, T, U, S, _r = body.at(t)
        for a in np.arange(-126, 127, 18) + 9 * (i % 2):
            g = math.radians(a)
            tuft(c, U * math.cos(g) + S * math.sin(g), -T + DOWN * 0.45, 2.8 + 1.5 * _smoothstep(0.45, 0.85, t), 0.82, 0.38, t_max=8.0)
    # ---- head and ruff
    _head(f, K)
    INFO["top"] = float(K.p((0, 0.5, 3.1))[2])
    bare.d = f.d.copy()
    for x in (-1, 1):
        for i in range(8):
            u = i / 7
            tuft(K.p((x * (1.6 - 0.6 * u), 0.8, 1.4 - 3.8 * u)), K.R @ _n([x, -0.1, -0.4 * u]), K.R @ V(x * 0.3, 0.8, -0.8), 2.9, 0.78, 0.45, t_max=4.0)
    for x in (-0.9, 0, 0.9):
        f.add(lock(K.p((x, -2.2 + 0.3 * abs(x), -3.8)), K.R @ V(0.15 * x, -0.1, -1.0), 2.3 - 0.4 * abs(x), 0.6, K.R @ V(1, 0, 0), DOWN, n=8), k=0.14)
    for x, y in ((0, -1.2), (-1, -0.6), (1, -0.6), (-0.5, 0.4), (0.5, 0.4), (0, 1.5), (-1.4, 1.2), (1.4, 1.2)):
        tuft(K.p((x * 0.6, y * 0.5 + 0.3, 0.6)), K.R @ _n([x, y, 3.0]), K.R @ V(0.25 * x, 1.0, 0), 2.9, 0.72, 0.5, droop=0.15, t_max=4.0)
    # ---- hands
    sh, el, wr = arm[-1]
    fw = _n(V(0.4, -0.8, -0.05))
    _hand(f, wr, wr + _n(wr - el) * 0.8 + fw * 1.3, fw, V(0.45, 0.0, -1.0), 0.88, (-8, 34), 0.34, 1, 2.3)
    # ---- the rock, then the gripping hand laid on it
    g = Field(lo, hi, h)
    _rock(g, seed)
    _floor(g, R_top, seed + 7)
    wrL = arm[1][2]
    pal = g.surface_point(V(7.0, 5.3, 28.6), V(0, -1, 0), t_max=8)
    for j in range(4):                                                    # claw marks down the spire
        p = [g.surface_point(V(6.0, 5.0, z), _n(V(1.0, -0.75 + 0.36 * j - 0.02 * (z - 18), 0)), t_max=10) for z in np.linspace(21.0 - 0.5 * j, 13.5 + 0.5 * j, 12)]
        if all(q is not None for q in p):
            g.sub(cord(p, np.interp(np.linspace(0, 1, 12), (0, 0.2, 0.6, 1), (0.15, 0.42, 0.42, 0.12)) * fp(1.0, 0.8)), k=fp(0.06, 0.2))
    f.d = np.minimum(f.d, g.d)
    c = pal + V(0, -0.5, 0)
    f.add(Cone(wrL, c, 1.15, 1.2), k=0.5)
    f.add(Ellipsoid(c, (1.75, 0.95, 1.6)), k=0.4)
    for i, a in enumerate((-46, -16, 14, 44, 100)):                      # fingers follow the stone
        d = V(math.sin(math.radians(a)), 0, math.cos(math.radians(a)))
        p = [c + d * 1.0]
        for t in ((1.9, 3.1, 4.2) if i < 4 else (1.7, 2.5, 3.3)):
            o = c + d * t
            q = g.surface_point(V(7.0, 5.4, min(o[2], 32.0)), _n(V(o[0] - 7.0, -3.4, 0)), t_max=8)
            p.append(q + _n(V(q[0] - 7.0, q[1] - 5.4, 0)) * 0.42)
            p[-1][2] = o[2]
        f.add(Cone(p[0], p[1], 0.66, 0.64), k=0.25)
        f.add(Cone(p[1], p[2], 0.64, 0.58), k=0.1)
        f.add(Sphere(p[1], 0.7), k=0.1)
        f.add(cord([p[2], (p[2] + p[3]) / 2 + V(0, -0.25, 0), p[3] + V(0, 0.1, 0)], [0.46, 0.42, fp(0.2, 0.46)]), k=0.06)
    # ---- shackle and chain on the right wrist
    sh, el, wr = arm[-1]
    ax = _n(wr - el)
    sc = wr - ax * 1.0
    f.add(Cone(sc - ax * 0.35, sc + ax * 0.35, 1.95), k=0.05)
    for e in (-0.75, 0.75):
        _torus(f, sc + ax * e, ax, 1.9, fp(0.32, 0.5))
    p = sc + DOWN * 2.6 + V(-0.6, 0, 0)
    r = fp(0.32, 0.5)
    for i in range(3):
        _torus(f, p + DOWN * (i * 1.75), V(1, 0.3, 0) if i % 2 else V(-0.3, 1, 0), fp(0.72, 0.8), r, squash=1.45, u=DOWN, k=0.05)
    # ---- dressing
    for x, y, z, r in ((-7.6, -6.6, 3.3, 1.7), (-9.4, -4.6, 2.2, 1.2), (-5.7, -8.6, 1.9, 1.05)):
        _toadstool(f, x, y, z, r)
    _skull(f, V(1.0, -8.6, 1.55), rot_matrix(0, 0, 18) @ rot_matrix(-10, 14, 0), 0.86)
    for _ in range(16):
        a, q, s = rng.uniform(0, 2 * math.pi), rng.uniform(6, 10.4), rng.uniform(0.35, 0.75)
        f.add(Box(V(q * math.cos(a), q * math.sin(a), 0.5), V(s * 1.2, s, s * 0.8), 0.15, rot_matrix(*rng.uniform(-40, 40, 2), rng.uniform(0, 180))), k=0.1)
    # ---- keep to the base
    X, Y, Z = f.grid()
    f.d -= fp(0.04, 0.1)
    f.d = np.maximum(f.d, -0.55 - Z).astype(np.float32)
    rad = np.sqrt(X ** 2 + Y ** 2)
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
    """Top of the skull above the base top (the spire and the raised hand excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/quaggoth.py",
#  "items": [
#   {"id": "detail:quaggoth", "name": "Quaggoth", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.5, "preview": "dnd-minis/previews/detail/quaggoth.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["caves", "underdark"],
#     "features": ["fangs", "long claws", "rock spire", "shaggy fur", "skull", "toadstools"],
#     "gear": ["broken shackle", "chain"],
#     "pose": ["climbing down a rock spire, one clawed hand spread to rake"],
#     "race": ["quaggoth"],
#     "role": ["brute"],
#     "weapons": ["claws"]}}
#  ]}
# ///

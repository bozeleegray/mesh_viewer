"""Archelon (#1091), Huge, on the 50 mm Large base: a giant sea turtle gliding low over a reef with an ammonite cracking in its beak.

The left flipper sweeps down onto a coral head and the right one is lifted for the next stroke, so the body banks. The shell is not
plated: the ribs stand out as struts under a sunken, leathery skin, with a knobbed keel down the middle and a scalloped rim. The
skull is long and narrow, with a hooked beak like a bird of prey's.

Name, size and hit points: SRD 5.2 (CC-BY-4.0). The build follows published descriptions of the fossil animal: a hooked beak, no hard
shell (as in the living leatherback) and a diet that probably held crustaceans and molluscs. Original sculpt.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, frame, rot_matrix, smax, smin
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import Union
from detailed.octopus import finish, local
from detailed.plesiosaurus import Flipper
from detailed.undead import Tube, spline

META = {"name": "Archelon", "diam": 50.0, "size": "L", "height": 22.0, "color": (112, 134, 128)}
TAGS = {"category": "monster", "race": "archelon", "creature_type": "beast", "role": "animal", "weapons": [], "gear": [], "armor": "none",
        "features": ["hooked beak", "leathery shell", "flippers", "ammonite", "coral reef", "barnacles", "kelp"],
        "pose": "gliding over a reef in a banked turn, an ammonite cracking in its beak"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
TOP = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


def D(x, y, z):
    return np.array([x, y, z], float)


BODY = Local(V(0.3, 4.0, 14.8), rot_matrix(-9, 11, 6))
HEAD = Local(V(-0.6, -14.0, 18.6), rot_matrix(1, 4, -14), 1.12)
L0, W0 = 13.8, 11.3  # half length and half width of the shell


# ------------------------------------------------------------------ shell and body
def shell_coords(X, Y, Z):
    x, y, z = local(BODY, *np.broadcast_arrays(X, Y, Z))
    w = W0 * (1 - 0.24 * np.clip(y / L0, -1, 1.1) - 0.1 * np.clip(y / L0, 0, 1.1) ** 2)
    return x, y, z, np.sqrt((x / w) ** 2 + (y / L0) ** 2 + 1e-9)


def shell(X, Y, Z):
    x, y, z, q = shell_coords(X, Y, Z)
    up = z > 0
    hz = np.where(up, 5.6, 3.1)
    d = (np.sqrt(q ** 2 + (z / hz) ** 2) - 1) * np.where(up, 5.2, 3.0)
    ax = np.abs(x)
    s = (y + 0.02 * ax ** 2 * np.sign(y + 0.5)) / 2.75
    e = np.abs(s - np.round(s)) * 2.75  # distance to the nearest rib
    rib = np.clip(1 - e / 0.75, 0, 1) ** 1.5
    pan = np.clip((ax - 1.9) / 1.2, 0, 1) * np.clip((0.86 - q) / 0.1, 0, 1)
    sunk = pan * (0.62 * (1 - rib) + 0.12 * np.sin(5.5 * ax + 2 * s) * (1 - rib) * config.fdm_pick(1, 0.4))
    keel = np.clip(1 - ax / 1.5, 0, 1) ** 1.2 * (0.62 + 0.38 * np.cos(2 * math.pi * y / 2.75)) * np.clip((0.93 - q) / 0.15, 0, 1)
    a = np.arctan2(x / W0, -y / L0)
    rim = np.exp(-((q - 0.95) / 0.07) ** 2) * (0.5 + 0.2 * np.cos(22 * a))
    return 0.85 * (d + np.where(up, 1, 0) * np.clip(z / 0.8, 0, 1) * (sunk - 0.85 * keel - rim))


def under(X, Y, Z):
    """Plastron: two pairs of star-shaped plates showing under the skin of the belly."""
    x, y, z, q = shell_coords(X, Y, Z)
    d = 1e3
    for py in (-3.6, 3.4):
        u, v = np.abs(x) - 4.0, y - py
        r, a = np.hypot(u, v), np.arctan2(v, u)
        d = np.minimum(d, r - 3.0 - 0.75 * np.cos(9 * a))
    return np.where(z < -0.6, -0.4 * np.clip(-d / 0.5, 0, 1), 0)


def flippers():
    b = BODY
    F = Flipper
    return [F(b.p((7.0, -7.2, 0.0)), V(20.6, -6.4, 5.6), (0.1, 1, 0), (0.35, 0.1, 1), 4.3, 2.0, 4.6),
            F(b.p((-7.0, -7.2, 0.2)), V(-21.0, -5.0, 20.4), (0.0, 1, 0), (0.35, 0.2, 1), 4.3, 2.6, 4.6),
            F(b.p((5.4, 9.4, -0.8)), V(13.4, 16.6, 10.0), (-0.7, 1, 0), (0.1, -0.2, 1), 2.5, 0.8, 1.2),
            F(b.p((-5.4, 9.4, -0.6)), V(-13.2, 15.4, 16.2), (0.7, 1, 0), (0.0, 0.2, 1), 2.5, 0.9, 1.2)]


def turtle(f):
    b = BODY
    f.add(Func(lambda X, Y, Z: shell(X, Y, Z) + under(X, Y, Z), b.c - 15.8, b.c + 15.8))
    for sx in (-1, 1):  # shoulders and hips under loose skin
        f.add(b.ell((sx * 6.0, -8.0, -0.6), (3.4, 3.2, 2.3)), k=1.0)
        f.add(b.ell((sx * 4.6, 9.4, -0.9), (2.7, 2.8, 1.9)), k=0.9)
    f.add(Tube(spline([b.p((0, 11.8, -0.4)), b.p((0.4, 14.2, -1.0)), b.p((1.3, 16.2, -1.2))], 5), np.linspace(1.7, 0.6, 11)), k=0.6)
    for F in flippers():
        f.add(F, k=1.1)
    neck = spline([b.p((0, -7.5, -0.4)), b.p((0, -11.2, 0.2)), HEAD.p((0, 2.4, -0.5)), HEAD.p((0, 0.4, -0.2))], 6)
    f.add(Tube(neck, np.linspace(3.7, 2.5, len(neck))), k=0.9)
    for i, r in ((8, 3.2), (10, 3.05), (12, 2.9), (14, 2.75)):  # skin folds of the neck
        d = _n(neck[i + 1] - neck[i - 1])
        f.add(Torus(neck[i], _n(d + D(0.1 * (-1) ** i, 0, 0.12)), r - 0.12, 0.42), k=0.35)
    f.add(Torus(b.p((0, -10.4, 0.1)), _n(b.R @ D(0, 1, 0.1)), 3.9, 0.75), k=0.5)


def head(f):
    L = HEAD
    rf = config.r_feature
    up = Local(L.p((0, 0, 0)), L.R @ rot_matrix(-9, 0, 0), L.s)
    lo = Local(L.p((0, 0.3, -1.0)), L.R @ rot_matrix(25, 0, 0), L.s)
    f.add(Union([up.ell((0, 0.4, 0.3), (2.35, 3.0, 2.0)), up.ell((0, -2.2, 0.35), (1.6, 2.6, 1.5)), up.cone((0, -3.6, 0.2), (0, -5.0, -0.05), 1.05, 0.72)], 0.8), k=0.5)
    # beak sheath: cutting edge along each side, hook in front
    f.add(Tube(spline([up.p((0, -4.2, 0.55)), up.p((0, -5.4, 0.1)), up.p((0, -5.95, -1.0)), up.p((0, -5.7, -2.2))], 5), np.linspace(0.82, rf(0.36), 16) * 1.1), k=0.25)
    for sx in (-1, 1):
        f.add(Tube(spline([up.p((sx * 1.75, -0.6, -0.95)), up.p((sx * 1.35, -2.8, -1.05)), up.p((sx * 0.7, -4.6, -0.95)), up.p((0, -5.6, -1.1))], 5), [0.5] * 16), k=0.2)
    f.add(Union([lo.ell((0, -0.6, -0.5), (1.85, 2.4, 0.95)), lo.cone((0, -2.0, -0.45), (0, -4.0, -0.3), 1.15, 0.75), lo.cone((0, -4.0, -0.3), (0, -4.7, 0.35), 0.72, 0.5)], 0.5), k=0.3)
    f.add(lo.ell((0, -2.2, 0.35), (0.75, 1.6, 0.45)), k=0.15)  # tongue
    for sx in (-1, 1):
        f.add(L.ell((sx * 1.7, 0.9, -0.7), (0.9, 1.5, 1.4)), k=0.5)  # jaw muscle
        c = np.array([sx * 1.62, -1.75, 0.75])
        n = _n(up.R @ D(sx * 1, -0.35, 0.2))
        f.sub(up.sphere(c + [sx * 0.35, -0.1, 0.05], 0.88), k=0.25)
        f.add(up.sphere(c, 0.74), k=0.03)
        u, v, w = frame(n)
        for s, r in ((1, 0.32), (-1, 0.27)):  # heavy lids
            q = [up.p(c) + n * (0.5 + 0.2 * math.cos(a)) + u * 0.95 * math.sin(a) + v * s * 0.7 * math.cos(a) for a in np.linspace(-1.5, 1.5, 9)]
            f.add(Tube(q, [config.fdm_pick(r, 0.5)] * 9), k=0.12)
        if not config.FDM:
            f.sub(Ellipsoid(up.p(c) + n * 0.86, (0.24, 0.3, 0.2), np.stack((u, v, w), 1)), k=0.05)
        f.sub(up.sphere((sx * 0.4, -4.9, 0.95), 0.24), k=0.08)  # nostril
    if not config.FDM:  # scales on the crown and cheeks
        rng = np.random.default_rng(6)
        P = []
        for _ in range(500):
            a, y = rng.uniform(-1.9, 1.9), rng.uniform(-2.3, 2.6)
            p = np.array([math.sin(a), 0, math.cos(a)])
            q = f.surface_point(up.p((0, y, 0.1)), up.R @ p, t_max=3.5)
            if q is None or any(np.linalg.norm(q - o) < 0.92 for o in P) or min(np.linalg.norm(q - up.p((s * 1.62, -1.75, 0.75))) for s in (-1, 1)) < 1.35:
                continue
            P.append(q)
            nn = _n(up.R @ p)
            f.add(Ellipsoid(q - nn * 0.12, (0.47, 0.47, 0.3), np.stack(frame(nn), 1)), k=0.04)
    ammonite(f, L)


def ammonite(f, L):
    """Ribbed coil gripped edge-on, its rim broken where the hook has gone through, the owner's arms groping out."""
    c = L.p((0.35, -4.5, -3.3))
    n = _n(L.R @ D(0.75, -0.62, 0.12))
    u = _n(np.cross(UP, n))
    v = np.cross(n, u)
    turns, R = 2.35, 3.0
    T = np.linspace(0, 2 * math.pi * turns, 80)
    g = np.exp((T - T[-1]) * 0.16)
    a0 = 4.2 - T[-1]
    P = [c + (u * math.cos(t + a0) + v * math.sin(t + a0)) * R * k for t, k in zip(T, g)]
    rr = np.maximum(1.28 * g, 0.4)
    f.add(Tube(P, rr), k=0.05)
    for s in (-1, 1):
        f.add(Ellipsoid(c, (1.4, 1.4, 0.7), np.stack((u, v, n), 1)), k=0.2)
    i, step = 79, 0
    while i > 26:  # ribs across the whorls
        d = _n(P[min(i + 1, 79)] - P[i - 1])
        f.add(Torus(P[i], d, rr[i] - 0.05, config.fdm_pick(0.2, 0.3)), k=0.07)
        i -= 3 if i > 45 else 4
    m, d = P[-1], _n(P[-1] - P[-3])
    f.sub(Sphere(m + d * 0.75, 0.95), k=0.1)
    f.add(Sphere(m + d * 0.2, 0.9), k=0.1)
    o = _n(m - c)
    for j in range(config.fdm_pick(6, 4)):  # arms
        a = 2 * math.pi * j / config.fdm_pick(6, 4) + 0.4
        s = (n * math.cos(a) + o * math.sin(a))
        q = [m + d * 0.4 + s * 0.45, m + d * 1.7 + s * 0.85, m + d * 2.7 + s * 1.7, m + d * 2.9 + s * 2.6 + UP * 0.5]
        f.add(Tube(spline(q, 5), np.linspace(config.fdm_pick(0.44, 0.58), config.fdm_pick(0.32, 0.5), 16)), k=0.12)


# ------------------------------------------------------------------ skin
def skin(f):
    """Leathery wrinkles on everything but the shell, and old bites out of its rim."""
    if config.FDM:
        return
    n1, n2 = Noise3(1.1, 5), Noise3(0.55, 9)
    X, Y, Z = f.grid()
    d = f.d
    m = (np.abs(d) < 0.7) & np.broadcast_to(Z > H + 5.0, d.shape)
    i, j, k = np.nonzero(m)
    x, y, z = X[i, 0, 0], Y[0, j, 0], Z[0, 0, k]
    _x, _y, _z, q = shell_coords(x, y, z)
    w = np.clip((q - 1.0) / 0.12, 0, 1)
    w = w * np.clip((np.linalg.norm(np.stack([x, y, z]) - HEAD.p((0, -4, -2))[:, None], axis=0) - 5.0) / 2, 0, 1)
    cr = 1 - np.abs(n1(x, y, z)) * 3.2
    d[i, j, k] += (w * (0.16 * np.clip(cr, 0, 1) ** 2 + 0.05 * n2(x, y, z)) + (1 - np.clip((q - 1) / 0.1, 0, 1)) * 0.045 * n2(x, y, z)).astype(np.float32)


def barnacle(f, q, n, r):
    f.add(Cone(q - n * 0.2, q + n * r * 0.85, r, r * 0.62), k=0.08)
    f.sub(Sphere(q + n * r * 1.5, r * 0.55), k=0.05)


def dress_shell(f):
    b = BODY
    rng = np.random.default_rng(31)
    for x, y, r in ((5.6, 3.6, 1.15), (4.0, 5.2, 0.9), (6.2, 5.6, 0.8), (5.3, 1.7, 0.75), (-6.4, -4.6, 1.0), (-5.0, -5.9, 0.8), (-7.2, -2.7, 0.75), (2.9, 7.6, 0.75)):
        q = f.surface_point(b.p((x, y, 0)), b.R @ D(x * 0.02, 0, 1), t_max=8)
        if q is not None:
            barnacle(f, q, _n(b.R @ D(x * 0.09, y * 0.04, 1)), r)
    # bite of a mosasaur: a row of tooth scores over the right side
    for i in range(4):
        P = [f.surface_point(b.p((-2.8 - 1.4 * i, 4.4 + 0.2 * i + t, 0)), b.R @ UP, t_max=8) for t in np.linspace(-1.5 + 0.2 * i, 2.0 - 0.2 * i, 6)]
        P = [p for p in P if p is not None]
        f.sub(Tube(P, np.interp(np.linspace(0, 1, len(P)), [0, 0.5, 1], [0.1, 0.36, 0.1])), k=0.12)


# ------------------------------------------------------------------ reef
def coral_branch(f, p, d, ln, r, depth, rng):
    e = p + d * ln
    f.add(Cone(p, e, r, r * 0.86), k=0.25)
    if depth == 0:
        f.add(Sphere(e, r * 1.05), k=0.1)
        return
    s = _n(np.cross(d, rng.normal(size=3)))
    for q in (-1, 1):
        coral_branch(f, e, _n(d + s * q * 0.62 + UP * 0.25), ln * 0.8, max(r * 0.84, config.fdm_pick(0.45, 0.58)), depth - 1, rng)


def brain(f, c, r, seed, squash=0.8):
    """Brain coral: a dome covered with winding valleys."""
    n = Noise3(1.7, seed)
    g = config.fdm_pick(0.3, 0.2)
    f.add(Displace(Ellipsoid(c, (r, r, r * squash)), lambda X, Y, Z: g * np.clip(1 - np.abs(np.sin(7.5 * n(X, Y, Z))) * 1.6, 0, 1), 0.35), k=0.3)


def reef(f, R_top):
    n1, n2, n3 = Noise2(6, 3), Noise2(2.2, 4), Noise3(2.0, 8)
    k3 = Noise3(0.8, 2)

    def sand(X, Y, Z):
        x, y = np.broadcast_arrays(X, Y, Z)[0][..., :1], np.broadcast_arrays(X, Y, Z)[1][..., :1]
        r = np.hypot(x, y)
        top = 0.55 + 0.35 * n1(x, y) + 0.13 * np.sin(2.6 * (y + 0.5 * x) + 2.2 * n2(x, y))
        top = top - 0.8 * np.clip((r - R_top + 1.4) / 1.3, 0, 1) ** 2
        return np.maximum(0.75 * (Z - H - top), r - R_top - 1)
    f.add(Func(sand, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 1.8)))

    def rock(X, Y, Z):
        d = 1e3
        for c, r in (((0.5, 6.0, 0.6), (8.6, 7.2, 4.6)), ((1.6, 5.2, 5.0), (5.0, 4.6, 5.2)), ((0.4, 4.6, 9.0), (3.7, 3.6, 4.0)), ((-5.6, 9.2, 1.5), (4.2, 3.6, 3.4)), ((7.2, 1.4, 0.8), (3.8, 3.2, 2.6))):
            d = smin(d, Ellipsoid(V(*c), r)(X, Y, Z), 0.8)
        ledge = 0.35 * np.abs(((Z - H + 0.8 * n3(X, Y, Z)) / 1.9) % 1 - 0.5)
        return 0.8 * (d + 0.75 * n3(X, Y, Z) + 0.18 * k3(X, Y, Z) + ledge)
    f.add(Func(rock, V(-11, -4, -0.7), V(12, 14, 13.5)), k=0.4)
    # coral head that takes the tip of the left flipper
    brain(f, V(18.0, -5.4, 1.2), 3.9, 5, 0.95)
    brain(f, V(14.2, -8.6, 0.6), 2.4, 6)
    brain(f, V(-9.0, 1.4, 0.8), 2.9, 7)
    rng = np.random.default_rng(12)
    for p, d, ln, r, n in ((V(-14.5, 8.0, 0.2), (-0.1, 0, 1), 3.0, 1.0, 3), (V(10.5, 13.5, 0.2), (0.15, 0.1, 1), 2.4, 0.9, 2), (V(-15.6, -8.0, 0.2), (-0.1, -0.1, 1), 2.2, 0.85, 2)):
        coral_branch(f, p, _n(D(*d)), ln, max(r, config.fdm_pick(0.6, 0.8)), n, rng)
    # tube sponges
    for x, y, h, r, lx in ((6.0, -4.6, 4.6, 1.15, 0.2), (8.0, -5.6, 3.2, 1.0, 0.5), (4.6, -6.4, 2.6, 0.9, -0.3), (-3.0, 15.6, 3.6, 1.1, -0.1), (-0.8, 17.0, 2.5, 0.95, 0.2)):
        a, e = V(x, y, 0), V(x + lx, y, h)
        f.add(Tube([a, (a + e) / 2, e], [r * 0.85, r * 0.95, r * 1.1]), k=0.35)
        o = 1.1 * r - config.fdm_pick(0.68, 1.0)  # the wall stays printable
        if o > 0.2:
            f.sub(Cone(e + UP * r * 1.2, e + UP * (r - 0.5), o), k=0.08)
        if not config.FDM:
            for i in range(4):
                f.add(Torus(a + (e - a) * (0.25 + 0.2 * i), _n(e - a), r * 0.88, 0.22), k=0.15)
    # kelp behind, swept by the wash of the stroke
    w = config.fdm_pick(0.42, 0.6)
    for x, y, h, s in ((-18.0, 8.6, 12.5, 1), (-17.0, 11.6, 9.0, -1), (17.6, 9.0, 11.0, 1), (18.6, 5.8, 7.5, -1)):
        P = np.array(spline([V(x, y, 0), V(x + 0.5 * s, y, h * 0.3), V(x * 0.96 - 0.6 * s, y + 0.8, h * 0.65), V(x * 0.94 + 0.8 * s, y + 1.9, h)], 7))
        o = _n(D(y, -x, 0))
        u = np.linspace(0, 1, len(P))
        for e in (-0.8, 0.0, 0.8):
            f.add(Tube(P + np.outer(e * np.sin(math.pi * np.clip(u * 0.85 + 0.1, 0, 1)) * (1 + 0.3 * np.sin(14 * u)), o), np.full(len(P), w if e else w * 1.2)), k=0.22)
    # what is left of earlier meals: a cracked ammonite and a scallop
    c = V(3.4, -16.4, 1.0)
    T = np.linspace(0, 4.4 * math.pi, 60)
    g = np.exp((T - T[-1]) * 0.15)
    P = [c + D(math.cos(t), math.sin(t), 0.12 * math.cos(t)) * 2.7 * k for t, k in zip(T, g)]
    r = np.maximum(1.1 * g, 0.4)
    f.add(Tube(P, r), k=0.06)
    for i in range(20, 60, 3):
        f.add(Torus(P[i], _n(P[min(i + 1, 59)] - P[i - 1]), r[i] - 0.05, config.fdm_pick(0.2, 0.3)), k=0.07)
    f.sub(Sphere(P[-1], 0.75), k=0.1)
    f.sub(Union([Sphere(c + D(-2.6, 1.2, 1.1), 1.0), Sphere(c + D(-3.3, 0.2, 1.0), 0.8)], 0.1), k=0.05)
    for x, y, a in ((-6.6, -14.2, 0.4), (10.2, -14.6, 2.0)):
        q = V(x, y, 0.65)
        f.add(Ellipsoid(q, (1.7, 1.7, 1.0)), k=0.1)
        for t in np.linspace(-1, 1, config.fdm_pick(7, 5)):
            o = D(math.cos(a + t), math.sin(a + t), 0)
            f.add(Tube([q - D(math.cos(a), math.sin(a), 0) * 1.3 + UP * 0.6, q + o * 0.7 + UP * 0.85, q + o * 1.9 + UP * 0.05], [config.fdm_pick(0.32, 0.42)] * 3), k=0.08)


def build(seed=1091):
    global TOP
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 26.5), config.vox(0.165))
    turtle(f)
    head(f)
    skin(f)
    dress_shell(f)
    top = np.nonzero((f.d < 0).any((0, 1)))[0].max()
    TOP = float(f.lo[2] + top * f.h - H)
    reef(f, R_top)
    return finish(f, META["diam"])


def measure_height(m):
    """Highest point of the animal above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/archelon.py",
#  "items": [
#   {"id": "detail:archelon", "name": "Archelon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/archelon.jpg", "hp": 90, "armor_class": 17, "challenge": 4.0, "stat_block": "Archelon (SRD 5.2)", "engraved": "HP 90",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["coast", "water"],
#     "features": ["ammonite", "barnacles", "coral reef", "flippers", "hooked beak", "kelp", "leathery shell"],
#     "pose": ["gliding over a reef in a banked turn, an ammonite cracking in its beak"],
#     "race": ["archelon"],
#     "role": ["animal"]}}
#  ]}
# ///

"""Ice Fisher (#1701), Medium NPC, 25 mm base: an ice fisher braced against a fish far too big for her short rod.

She has shot up off her stool, which has gone over behind her, and hauls back with both boots dug in. The rod is bent
double toward the hole, where the fish has just broken the surface through a crown of splashing water and split ice.
One mitten is still on; the other was pulled off for the bite and swings from its cord.

Clothes: a fur-trimmed parka (`Swept` from the Ferryman) with a deep hood and ruff, fur boots, slit goggles pushed up.

Townsfolk NPC; the SRD has no ice fisher, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Sphere, frame, rot_matrix
from detailed.bandit_kit import grip_ops
from detailed.canine import _n
from detailed.ferryman import D, H, UP, Swept, V
from detailed.folk import Torus
from detailed.human import Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.octopus import finish
from detailed.undead import Tube, spline

META = {"name": "Ice Fisher", "diam": 25.0, "size": "M", "height": 23.6, "color": (126, 146, 160)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "ice fisher", "armor": "none",
        "weapons": ["fish knife"], "gear": ["fishing rod", "ice auger", "stool", "frozen fish"],
        "features": ["parka", "fur ruff", "mittens on a cord", "snow goggles", "hooked fish", "ice hole"],
        "pose": "hauling back on a bent rod as a big fish breaks through the ice hole"}
HOLE, HOLE_R = np.array([0.7, -7.2]), 3.0
CROWN = None
HS = 0.98
HEAD_C, HEAD_R = V(-0.3, 2.5, 20.4), rot_matrix(6, 7, 8)

PARKA = Swept([(6.6, 4.2, 3.7, 0.2, 1.0), (9.0, 3.8, 3.3, 0.1, 1.5), (11.2, 3.1, 2.65, 0.0, 2.4), (13.5, 3.05, 2.5, -0.15, 3.3),
               (15.6, 3.15, 2.35, -0.3, 3.9), (17.2, 2.6, 1.95, -0.35, 3.95), (18.6, 1.6, 1.5, -0.35, 3.7)],
              lambda th: 7.3 + 0.35 * np.cos(2 * th + 0.4) - 0.5 * np.cos(th),
              lambda th, z: np.clip((11.5 - z) / 5, 0, 1) * (0.26 * np.cos(7 * th + 0.8 * np.sin(2 * th)) + 0.12 * np.cos(4 * th)))


def fur(f, pts, out, r, L, seed, down=0.5, step=0.75):
    """Fur trim: a soft roll through pts with tufts pointing along out[i], drooping by `down`."""
    fd = config.FDM
    r = max(r, config.fdm_pick(0.45, 0.62))
    L = L * config.fdm_pick(1.0, 0.7)
    f.add(Tube(pts, [r] * len(pts)), k=0.12)
    rng = np.random.default_rng(seed)
    P, O = np.array(pts), np.array(out)
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    n = max(3, int(s[-1] / config.fdm_pick(step * 1.1, step * 1.45)))
    for row in range(1 if fd else 2):
        for i in range(n):
            t = (i + 0.5 * row + rng.uniform(-0.15, 0.15)) / n * s[-1]
            q = np.array([np.interp(t, s, P[:, k]) for k in range(3)])
            o = _n([np.interp(t, s, O[:, k]) for k in range(3)])
            tan = _n(P[min(np.searchsorted(s, t), len(P) - 1)] - P[max(np.searchsorted(s, t) - 1, 0)] + 1e-6)
            d = _n(o * (0.75 if row == 0 else 0.4) - UP * down * (1.2 if row == 0 else 1.9) + tan * rng.uniform(-0.3, 0.3))
            a = q + o * r * 0.3
            m = a + d * (r + L * 0.45)
            e = m + _n(d - UP * 0.35 + tan * rng.uniform(-0.3, 0.3)) * L * rng.uniform(0.3, 0.55)
            f.add(Tube([a, m, e], config.fdm_pick([0.52, 0.5, 0.3], [0.7, 0.68, 0.56])), k=config.fdm_pick(0.14, 0.3))


def fluff(f, c, axis, R, r, seed):
    """Fur cuff: a thick roll whose surface breaks into short overlapping clumps along the axis."""
    u, v, w = frame(axis)
    rng = np.random.default_rng(seed)
    f.add(Torus(c, w, R, r), k=0.12)
    n = config.fdm_pick(13, 8)
    for row in (0, 1):
        for i in range(n):
            a = 2 * math.pi * (i + 0.5 * row) / n
            o = math.cos(a) * u + math.sin(a) * v
            q = c + o * (R + r * 0.62) + w * (0.42 * row - 0.1) * r * 2
            f.add(Cone(q - w * r * 0.7, q + w * r * rng.uniform(0.3, 0.75) + o * 0.08, config.fdm_pick(0.36, 0.52), config.fdm_pick(0.26, 0.5)), k=0.08)


def ring(c, axis, r, n=20, squash=1.0):
    """Closed circle of points round axis and their outward directions."""
    u, v, _ = frame(axis)
    A = np.linspace(0, 2 * math.pi, n + 1)
    O = [math.cos(a) * u + math.sin(a) * v * squash for a in A]
    return [np.asarray(c) + o * r for o in O], O


# ------------------------------------------------------------------ rod and fish
BUTT, FORE = V(-2.3, -1.6, 11.6), V(0.0, -4.3, 14.6)
ROD = spline([V(-3.9, 0.3, 9.6), BUTT, FORE, V(1.3, -6.6, 17.6), V(1.9, -8.9, 18.9), V(1.8, -10.5, 17.6), V(1.4, -10.9, 15.3)], 7)
MOUTH = V(1.0, -8.5, 6.4)


def fish_ops(L, bend=0.0, gape=False, tail=True):
    """Fish of length 8 along y of L (snout at y = -3.6, back up +z); bend curves the tail sideways."""
    fd = config.FDM
    rows = np.array([(-3.0, 0.55, 0.62), (-2.0, 0.85, 1.12), (-0.8, 0.98, 1.4), (0.6, 0.85, 1.2), (1.9, 0.55, 0.75), (2.8, 0.36, 0.45)])
    cx = lambda y: bend * max(y + 0.5, 0) ** 2 * 0.1  # noqa: E731
    at = lambda y: (np.interp(y, rows[:, 0], rows[:, 1]), np.interp(y, rows[:, 0], rows[:, 2]))  # noqa: E731
    side = lambda s, y, z, o=1.0: L.p((cx(y) + s * at(y)[0] * o * math.sqrt(max(0.03, 1 - (z / at(y)[1]) ** 2)), y, z))  # noqa: E731
    ops = [("add", L.ell((cx(y), y, 0), (at(y)[0], 0.95, at(y)[1])), 0.4) for y in np.linspace(-2.9, 2.8, 11)]
    tk = config.fdm_pick(0.34, 0.5) / L.s
    if tail:
        for z in (-1.15, -0.6, 0, 0.6, 1.15):
            ops.append(("add", L.cone((cx(2.7), 2.7, z * 0.2), (cx(4.1), 4.1 - 0.35 * (1.15 - abs(z)), z), tk), 0.12))
    for i in range(5):  # low dorsal fin
        y = -1.2 + 0.5 * i
        ops.append(("add", L.cone((cx(y), y, at(y)[1] - 0.2), (cx(y), y + 0.55, at(y)[1] + 0.5 - 0.07 * i), tk), 0.12))
    for s in (-1, 1):
        ops.append(("add", Sphere(side(s, -2.35, 0.38, 0.88), max(0.36 * L.s, config.fdm_pick(0, 0.42))), 0.04))
        if not fd:
            ops.append(("sub", Sphere(side(s, -2.4, 0.4, 1.32), 0.15 * L.s), 0.03))
        g = [side(s, -1.45 + 0.4 * (1 - z * z), z, 1.03) for z in np.linspace(-0.85, 0.85, 7)]
        ops.append(("sub", Tube(g, [config.fdm_pick(0.14, 0.18)] * 7), 0.05))
        if gape:
            ops.append(("add", Tube([side(s, -1.0, -0.4, 0.9), side(s, -0.3, -0.55, 1.3), side(s, 0.35, -0.75, 1.55)], [0.42, 0.4, 0.34] if not fd else [0.55] * 3), 0.1))
        for i in range(0 if fd else 6):  # rows of scales
            for j in range(4):
                y, z = -0.6 + 0.5 * i + 0.25 * (j % 2), 0.72 - 0.42 * j
                if abs(z) < 0.85 * at(y)[1]:
                    ops.append(("sub", Tube([side(s, y - 0.16 * abs(q), z + 0.17 * q, 1.03) for q in (-1, 0, 1)], [0.08 * L.s] * 3), 0.03))
    if gape:  # jaws wide open round the line
        ops.append(("add", L.ell((0, -2.95, 0.6), (0.8, 0.95, 0.55), rot_matrix(-14, 0, 0)), 0.25))
        ops.append(("add", L.ell((0, -2.95, -0.62), (0.76, 1.1, 0.52), rot_matrix(16, 0, 0)), 0.25))
        ops.append(("sub", Union([L.cone((-2, -4.3, -0.03), (2, -4.3, -0.03), 0.62), L.cone((-2, -3.5, -0.03), (2, -3.5, -0.03), 0.4), L.cone((-2, -2.8, -0.03), (2, -2.8, -0.03), 0.2)], 0.3), 0.1))
    else:
        for s in (-1, 1):
            ops.append(("sub", L.cone((s * 0.75, -2.95, -0.3), (0, -3.75, -0.12), config.fdm_pick(0.12, 0.17)), 0.03))
    return ops


def rod(f):
    n = len(ROD)
    f.add(Tube(ROD, np.linspace(config.fdm_pick(0.55, 0.66), config.fdm_pick(0.42, 0.55), n)), k=0.05)
    f.add(Sphere(ROD[0], 0.8), k=0.1)
    for i in (24, 30, 36, n - 1):  # line guides
        t = _n(ROD[min(i + 1, n - 1)] - ROD[i - 1])
        f.add(Torus(ROD[i], t, config.fdm_pick(0.5, 0.52), config.fdm_pick(0.24, 0.32)), k=0.05)
    # reel: a wooden drum under the rod between the hands, wound with line
    c = (BUTT + FORE) / 2 + D(0.75, -0.75, -0.95)
    a = _n(D(1, 0.6, -0.1))
    for s, r in ((-0.75, 1.15), (0.75, 1.15)):
        f.add(Disc(c + a * (s - 0.28), c + a * (s + 0.28), r), k=0.04)
    f.add(Cone(c - a * 0.5, c + a * 0.5, 0.75), k=0.04)
    f.add(Cone(c + a * 0.9, c + a * 1.5 + D(0, 0, 0.0), 0.36, 0.36), k=0.05)
    f.add(Cone(c + a * 1.35, c + a * 1.4 - UP * 0.8, config.fdm_pick(0.34, 0.5)), k=0.05)
    f.add(Cone((BUTT + FORE) / 2, c, 0.45), k=0.1)
    # taut line
    e = MOUTH + _n(D(-0.35, 0.9, -2.3)) * 1.6
    f.add(Cone(ROD[-1], e, config.r_haft(0.4)), k=0.06)


def catch(f):
    """The fish coming up through the hole, mouth open, with the splash round it."""
    ax = _n(D(-0.35, 0.9, -2.3))  # from snout to tail
    back = _n(D(0.25, 1.0, 0.3))
    back = _n(back - ax * (back @ ax))
    L = Local(MOUTH + ax * 4.6, np.stack([np.cross(ax, back), ax, back], 1), 1.38)
    f.apply_ops(fish_ops(L, gape=True, tail=False))
    rng = np.random.default_rng(5)
    n = config.fdm_pick(11, 7)
    for i in range(n):  # splash: curling tongues of water, some with a drop at the end
        a = 2 * math.pi * (i + rng.uniform(-0.2, 0.2)) / n
        o = D(math.cos(a), math.sin(a), 0)
        b = V(*HOLE, 0.2) + o * 2.35
        h = rng.uniform(1.6, 3.1) * (0.75 if o[1] > 0.4 else 1.0)
        P = spline([b - UP * 0.4, b + o * 0.1 + UP * h * 0.55, b + o * 0.75 + UP * h, b + o * 1.25 + UP * h * 0.93], 5)
        f.add(Tube(P, np.interp(np.linspace(0, 1, 16), [0, 0.5, 1], config.fdm_pick([0.75, 0.5, 0.3], [0.85, 0.62, 0.52]))), k=0.3)
        f.add(Sphere(P[-1], rng.uniform(0.38, 0.5) + config.fdm_pick(0, 0.12)), k=0.1)


# ------------------------------------------------------------------ woman
def legs(f):
    for sx, ank, fwd, kd in ((1, V(3.6, -1.7, 1.2), D(0.35, -1, 0), D(0.35, -1, 0.1)), (-1, V(-3.4, 1.2, 1.2), D(-0.55, -1, 0), D(-0.7, -1, 0.1))):
        hip = V(1.5 * sx, 1.2, 9.4)
        K, A = two_bone(hip, ank, 4.9, 4.7, kd)
        s = _n(A - K)
        F = _n(fwd)
        f.add(Union([Cone(hip, K, 1.75, 1.3), Cone(K, A, 1.25, 1.0)], 0.3), k=0.3)
        top = K + s * 1.7
        f.add(Union([Cone(top, A, 1.35, 1.15), Ellipsoid(A - F * 0.15 - UP * 0.2, (1.2, 1.25, 1.15)), Cone(A + F * 0.8 - UP * 0.25, A + F * 2.3 - UP * 0.45, 1.1, 0.95)], 0.4), k=0.12)
        side = np.cross(F, UP)
        f.add(Union([Box(A + F * 1.0 - UP * 1.05, (1.2, 2.5, 0.3), 0.28, np.stack([side, F, UP], 1))], 0.1), k=0.05)
        P, O = ring(top, -s, 1.35)
        fur(f, P, O, 0.55, 0.95, 11 + sx, down=0.7)
        for t in (0.42, 0.72):  # thong round the boot, crossed
            c = top + (A - top) * t
            for q in (-0.35, 0.35):
                f.add(Torus(c, _n(s + side * q), 1.27, config.fdm_pick(0.24, 0.36)), k=0.05)
        if not config.FDM:  # seam over the toe
            f.sub(Tube([A + F * 2.9 - UP * 0.1 + side * x + F * (0.25 - 0.5 * abs(x)) for x in (-0.7, 0, 0.7)], [0.1] * 3), k=0.05)


def parka(f):
    f.add(PARKA, k=0.1)
    A = np.radians(np.linspace(0, 360, 37))
    P, O = [], []
    for a in A:
        z = float(PARKA.hem(a)) + 0.35
        d = D(math.sin(a), -math.cos(a), 0)
        q = f.surface_point(PARKA.axis(z), d, t_max=5.2)
        rx, ry = float(PARKA.f[0](z)), float(PARKA.f[1](z))
        q = PARKA.axis(z) + d * (1 / math.hypot(d[0] / rx, d[1] / ry)) if q is None else q
        P.append(q)
        O.append(d)
    fur(f, P, O, 0.6, 1.1, 3, down=0.8)
    # belt
    for z in (11.6,):
        B = [PARKA.on(f, a, z, 4.5)[0] for a in np.linspace(0, 360, 41)]
        for dz in (-0.3, 0.3):
            f.add(Tube([b + UP * dz for b in B], [config.fdm_pick(0.42, 0.5)] * 41), k=0.2)
    q, n = PARKA.on(f, 0, 11.6)
    M = np.stack(frame(n), 1)
    f.add(Box(q, (0.95, 0.95, 0.35), 0.15, M), k=0.04)
    if not config.FDM:
        f.sub(Box(q + n * 0.3, (0.5, 0.5, 0.3), 0.1, M), k=0.03)
    # woven band of triangles round the skirt of the parka and toggles down the front (resin)
    if not config.FDM:
        for i in range(26):
            a0 = i * 360 / 26
            pts = [PARKA.on(f, a, z, 5.2)[0] for a, z in ((a0, 9.0), (a0 + 6.9, 10.0), (a0 + 13.8, 9.0))]
            f.sub(Tube(pts, [0.13] * 3), k=0.04)
    for z in (13.4, 15.2):
        q, n = PARKA.on(f, 2, z)
        f.add(Cone(q - D(0.75, 0, 0) + n * 0.15, q + D(0.75, 0, 0) + n * 0.15, config.fdm_pick(0.36, 0.5)), k=0.05)
    # fish knife in a sheath on her right hip
    q, n = PARKA.on(f, -72, 11.4)
    t = _n(np.cross(n, UP))
    e = q + n * 0.45
    f.add(Cone(e + UP * 0.1, e - UP * 3.1 + t * 0.6, 0.72, 0.42), k=0.08)
    f.add(Torus(e, UP, 0.62, config.fdm_pick(0.25, 0.32)), k=0.05)
    f.add(Cone(e + UP * 0.3, e + UP * 2.0 - t * 0.35, 0.46, 0.52), k=0.05)
    f.add(Sphere(e + UP * 2.1 - t * 0.35, 0.6), k=0.08)


def arms(f):
    PD1, PD2 = _n(ROD[10] - ROD[4]), _n(ROD[17] - ROD[11])
    up1 = _n(np.cross(PD1, D(0, 0, 1)) * -0.4 + D(0, 0.6, 0.35))
    for sx, S, G, pd in ((-1, V(-3.0, 3.5, 16.4), BUTT, PD1), (1, V(2.4, 3.4, 16.4), FORE, PD2)):
        v = D(sx * 0.8, 0.75, 0.1) if sx < 0 else D(0.85, 0.55, 0.15)
        v = _n(v - pd * (v @ pd))
        W0 = G + v * 1.35
        E, W = two_bone(S, W0, 4.5, 4.3, (sx * 1.0, 0.75, -0.75))
        d = _n(W - E)
        f.add(Union([Sphere(S, 1.75), Cone(S, E, 1.6, 1.4), Sphere(E, 1.45), Cone(E, W - d * 0.6, 1.4, 1.2)], 0.35), k=0.45)
        for t in (0.35, 0.7):
            f.sub(Torus(S + (E - S) * t, _n(_n(E - S) + d * 0.35), 1.72, 0.24), k=0.22)
        fluff(f, W - d * 0.75, d, 0.95, 0.62, 21 + sx)
        if sx < 0:  # mitten closed round the rod
            f.add(Union([Cone(W - d * 0.4, G + v * 0.75, 0.95, 1.05), Ellipsoid(G + v * 0.35, (1.15, 1.2, 1.35), np.stack(frame(pd, v), 1)), Ellipsoid(G - v * 0.5, (0.95, 0.85, 1.25), np.stack(frame(pd, v), 1))], 0.4), k=0.12)
            u = np.cross(pd, v)
            f.add(Tube([G + v * 0.7 + pd * 0.9, G + u * 1.0 + pd * 1.35, G - v * 0.5 + pd * 1.35 + u * 0.4], [0.62, 0.58, 0.55]), k=0.12)
            f.add(Tube([G - u * 1.0 + pd * 1.35, G + pd * 1.5, G - v * 0.4 + pd * 1.4], [0.5, 0.55, 0.5]), k=0.12)
        else:
            f.add(Cone(W - d * 0.6, G + v * 0.9, 0.72, 0.62), k=0.12)
            f.apply_ops(grip_ops(G, pd, v, 0.56, s=1.08))
            # the pulled-off mitten swings from the cuff on its cord
            a = W - d * 0.9 + D(1.0, 0.1, -0.5)
            c = a + D(0.95, 0.5, -2.9)
            f.add(Tube(spline([a, a + D(0.5, 0.1, -0.7), c + UP * 1.0], 5), [config.fdm_pick(0.36, 0.54)] * 11), k=0.08)
            R = rot_matrix(8, -14, 25)
            f.add(Union([Ellipsoid(c - UP * 1.2, (1.0, 0.62, 1.5), R), Cone(c + UP * 0.5, c - UP * 0.3, 0.72, 0.8), Cone(c + R @ D(-0.7, 0, -0.6), c + R @ D(-1.45, 0, -1.5), 0.5, 0.46)], 0.25), k=0.08)
            fluff(f, c + UP * 0.3, -UP, 0.62, 0.5, 4)


def head(f):
    global CROWN
    fd = config.FDM
    L = Local(HEAD_C, HEAD_R, HS)
    f.add(Cone(V(-0.3, 3.6, 17.6), L.p((0, 0.2, -1.4)), 1.35, 1.1), k=0.3)
    # hood: a deep shell, cut open in front
    f.add(Union([L.ell((0, 0.75, 0.35), (2.75, 2.75, 2.95)), L.cone((0, 1.0, -0.9), (0, 1.0, -2.6), 2.35, 2.0), L.ell((0, 2.9, 1.7), (1.0, 1.1, 1.0))], 0.6), k=0.35)
    f.sub(Union([L.ell((0, -1.7, -0.1), (1.95, 2.3, 2.3)), L.cone((0, -3.4, -0.1), (0, -1.0, -0.1), 2.0, 1.9)], 0.3), k=0.15)
    f.add(L.ell((0, -0.1, 0.3), (1.85, 2.0, 2.1)), k=0.1)
    f.add(L.ell((0, -0.75, -0.75), (1.5, 1.35, 1.4)), k=0.5)
    f.add(L.ell((0, -1.55, -1.75), (0.6, 0.5, 0.45)), k=0.4)  # small chin
    for sx in (-1, 1):
        f.sub(L.ell((sx * 0.72, -2.2, 0.02), (0.5, 0.36, 0.42)), k=0.2)  # sockets
        f.add(L.ell((sx * 0.95, -1.55, -0.72), (0.62, 0.55, 0.5)), k=0.25)  # cheeks pushed up by the grin
        f.add(L.ell((sx * 0.7, -1.78, 0.02), (0.42, 0.32, 0.42)), k=0.03)  # wide open eyes
        if not fd:
            f.sub(L.sphere((sx * 0.66, -2.17, 0.0), 0.17), k=0.02)
            f.add(Tube([L.p((sx * (0.7 + 0.47 * math.sin(a)), -1.95 + 0.12 * abs(math.sin(a)) * 1.5, 0.03 + 0.44 * math.cos(a))) for a in np.radians(np.linspace(-80, 80, 9))], [0.12] * 9), k=0.03)
        f.add(Tube([L.p((sx * 0.28, -2.02, 0.72)), L.p((sx * 0.75, -1.98, 0.95)), L.p((sx * 1.25, -1.62, 0.72))], [config.fdm_pick(0.17, 0.32)] * 3), k=0.08)
    f.add(L.cone((0, -1.95, 0.0), (0, -2.28, -0.5), 0.2, 0.3), k=0.14)
    f.add(L.sphere((0, -2.33, -0.55), 0.3), k=0.08)
    # shouting for joy: open mouth with the upper teeth
    f.add(L.ell((0, -1.7, -1.25), (0.85, 0.42, 0.6)), k=0.25)
    f.sub(Union([L.ell((0, -2.2, -1.25), (0.66, 0.6, 0.2)), L.ell((0, -2.2, -1.42), (0.45, 0.6, 0.36))], 0.15), k=0.06)
    if not fd:
        f.add(L.box((0, -1.82, -1.12), (0.46, 0.12, 0.11), 0.05), k=0.03)
        f.add(L.ell((0, -1.75, -1.62), (0.3, 0.2, 0.13)), k=0.04)
    # fringe and two locks blown out of the hood
    rr = config.fdm_pick((0.4, 0.28), (0.6, 0.5))
    for x0, x1, z1 in config.fdm_pick(((-0.9, -1.5, 0.35), (0.6, 1.45, 0.3)), ((-0.9, -1.4, 0.4),)):
        f.add(Tube(spline([L.p((x0 * 0.3, -1.7, 1.75)), L.p((x0, -1.95, 1.3)), L.p((x1, -1.65, z1))], 5), np.linspace(*rr, 11)), k=0.12)
    for sx in (-1, 1):  # braids over the collar
        P = spline([L.p((sx * 1.55, -1.1, -1.0)), L.p((sx * 1.6, -1.65, -2.4)), L.p((sx * 1.5, -1.75, -3.7)), L.p((sx * 1.7, -1.6, -5.0))], 5)
        for i in range(1, 15):
            o = 0.17 * (-1) ** i
            f.add(Sphere(P[i] + D(o, 0, 0), config.fdm_pick(0.44, 0.6) - 0.008 * i), k=0.06)
        f.add(Torus(P[-2], _n(P[-1] - P[-3]), 0.36, config.fdm_pick(0.26, 0.32)), k=0.04)
        f.add(Cone(P[-1], P[-1] - UP * 0.75, 0.42, config.fdm_pick(0.22, 0.5)), k=0.06)
    # slit goggles pushed up on the brow of the hood
    G = lambda a, z, r=2.45: L.p((r * math.sin(a), 0.1 - (r + 0.05) * math.cos(a), z - 0.35 * math.cos(a) * 0))  # noqa: E731
    A = np.linspace(-0.95, 0.95, 13)
    zg = 1.62
    for dz in (-0.26, 0.0, 0.26):
        f.add(Tube([G(a, zg + dz, 2.12) for a in A], [config.fdm_pick(0.36, 0.45)] * 13), k=0.1)
    for sx in (-1, 1):
        f.sub(Tube([G(sx * a, zg, 2.5) for a in (0.2, 0.42, 0.64)], [config.fdm_pick(0.15, 0.2)] * 3), k=0.03)
    # ruff
    n = config.fdm_pick(30, 17)
    rng = np.random.default_rng(9)
    C = lambda a, r, y: L.p((r * 1.0 * math.sin(a), y, -0.1 + r * 1.14 * math.cos(a)))  # noqa: E731
    AA = np.linspace(0, 2 * math.pi, 41)
    f.add(Tube([C(a, 2.35, -1.0) for a in AA], [config.fdm_pick(0.7, 0.75)] * 41), k=0.15)
    for row, (r0, y0, r1, y1) in enumerate(((2.35, -1.35, 3.15, -1.45), (2.5, -1.0, 3.4, -0.75), (2.5, -0.7, 3.2, -0.05))[:config.fdm_pick(3, 2)]):
        for i in range(n):
            a = 2 * math.pi * (i + 0.5 * row) / n + rng.uniform(-0.05, 0.05)
            b = a + rng.uniform(-0.09, 0.09)
            if fd and row == 0 and math.cos(a) < -0.45:  # keep the chin clear
                continue
            r2 = r1 + rng.uniform(-0.2, 0.2) - 0.35 * max(0, -math.cos(a)) ** 2
            f.add(Tube([C(a, r0, y0), C(a, (r0 + r2) / 2, (y0 + y1) / 2 - 0.15), C(b, r2, y1)], config.fdm_pick([0.5, 0.46, 0.27], [0.68, 0.64, 0.54])), k=0.1)
    CROWN = float(L.p((0, 0, 3.3))[2] - H)


# ------------------------------------------------------------------ gear and ice
def auger(f):
    """Ice auger left standing in the ice: a screw, a shaft with a crank, a knob on top."""
    a = V(-8.0, -3.9, 0)
    ax = _n(D(-0.03, 0.05, 1))
    p = lambda z, o=(0, 0, 0): a + ax * z + D(*o)  # noqa: E731
    r = config.fdm_pick(0.5, 0.62)
    f.add(Cone(p(-0.4), p(8.6), r), k=0.05)
    n = 60
    Q = [p(0.1 + 4.6 * i / n, (1.0 * math.cos(i * 0.42), 1.0 * math.sin(i * 0.42), 0)) for i in range(n + 1)]
    f.add(Tube(Q, [config.fdm_pick(0.34, 0.42)] * (n + 1)), k=0.05)
    f.add(Tube([q * 0.45 + p(0.1 + 4.6 * i / n) * 0.55 for i, q in enumerate(Q)], [config.fdm_pick(0.34, 0.45)] * (n + 1)), k=0.08)
    f.add(Disc(p(4.9), p(5.7), 0.85), k=0.05)
    u = _n(D(-0.35, 1.0, 0))
    b = p(8.6)
    P = [b, b + u * 2.1, b + u * 2.1 + ax * 3.1, b + ax * 3.1]
    f.add(Tube(P + [b + ax * 4.9], [r] * 5), k=0.08)
    f.add(Cone(b + u * 2.1 + ax * 0.9, b + u * 2.1 + ax * 2.2, 0.82), k=0.05)
    f.add(Ellipsoid(b + ax * 5.3, (1.15, 1.15, 0.8)), k=0.08)


def stool(f):
    """Three-legged stool knocked over behind her."""
    L = Local(V(4.6, 7.9, 3.0), rot_matrix(0, 0, 14) @ rot_matrix(0, 84, 0) @ rot_matrix(0, 0, 63))
    f.add(Disc(L.p((0, 0, -0.5)), L.p((0, 0, 0.5)), 2.5, ease=0.25), k=0.05)
    if not config.FDM:
        for r in (0.8, 1.5, 2.1):
            f.sub(Torus(L.p((0.2, 0, 0.58)), L.R[:, 2], r, 0.13), k=0.04)
    for i in range(3):
        t = 2 * math.pi * i / 3
        o = D(math.cos(t), math.sin(t), 0)
        f.add(L.cone(o * 1.5, o * 2.2 - D(0, 0, 4.9), 0.6, 0.55), k=0.1)


def snow_and_ice(f, R_top):
    n1, n2, n3 = Noise2(4.5, 71), Noise2(1.3, 72), Noise2(5.5, 77)
    rng = np.random.default_rng(12)
    cracks = []
    for a in (0.35, 1.5, 2.55, 3.6, 5.5):  # jagged cracks running out from the hole
        p, pts = HOLE + 2.6 * np.array([math.cos(a), math.sin(a)]), []
        pts.append(p)
        for _ in range(9):
            a += rng.uniform(-0.45, 0.45)
            p = p + 2.0 * np.array([math.cos(a), math.sin(a)])
            pts.append(p)
        cracks += list(zip(pts[:-1], pts[1:]))
        q = pts[3]
        b = a + 0.9
        cracks.append((q, q + 3.2 * np.array([math.cos(b), math.sin(b)])))

    def top(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[..., :1], Y[..., :1]
        r = np.hypot(x, y)
        t = 0.95 + 0.05 * n2(x, y)
        drift = np.clip(n3(x, y) * 1.4 + 0.35 * (y > -99) + 0.06 * y - 0.25, 0, 1)
        t = t + 0.75 * drift * drift * (3 - 2 * drift) + 0.08 * n1(x, y)
        for a, b in cracks:
            ab = b - a
            s = np.clip(((x - a[0]) * ab[0] + (y - a[1]) * ab[1]) / (ab @ ab), 0, 1)
            e = np.hypot(x - a[0] - s * ab[0], y - a[1] - s * ab[1])
            t = t - config.fdm_pick(0.4, 0.35) * np.clip(1 - e / config.fdm_pick(0.28, 0.4), 0, 1)
        dh = np.hypot(x - HOLE[0], y - HOLE[1])
        ang = np.arctan2(y - HOLE[1], x - HOLE[0])
        edge = HOLE_R + 0.22 * np.sin(5 * ang) + 0.14 * np.sin(9 * ang + 1)
        water = 0.18 + 0.12 * np.cos(dh * 3.4)
        w = np.clip((edge - dh) / 0.3, 0, 1)
        t = t * (1 - w) + water * w
        e = np.clip((R_top - 0.2 - r) / 2.4, 0, 1)
        t = np.where(dh < HOLE_R + 0.6, np.minimum(t, 0.95), t) * (0.3 + 0.7 * e * (2 - e))
        return np.maximum(0.7 * (Z - H - t), r - R_top - 1)
    f.add(Func(top, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 2.6)))
    for a, tilt, s in ((0.1, 24, 1.1), (1.05, 18, 0.9), (2.1, 22, 1.0), (3.05, 26, 1.15), (4.2, 20, 0.85), (5.4, 24, 1.0)):  # slabs heaved up round the hole
        c = V(*HOLE, 1.05) + D(math.cos(a), math.sin(a), 0) * 3.35
        R = rot_matrix(0, 0, math.degrees(a)) @ rot_matrix(rng.uniform(-8, 8), -tilt, rng.uniform(-25, 25))
        f.add(Box(c, (0.75 * s, 1.15 * s, 0.42), 0.1, R), k=0.05)
    # the morning's catch, frozen stiff in a stack
    for c, rz, rx, b in ((V(8.7, -1.2, 1.6), 8, 0, 0.5), (V(6.9, 2.6, 1.75), 52, 0, -0.6), (V(8.2, 1.2, 2.85), -20, 8, 0.7)):
        R = rot_matrix(rx, 0, rz) @ rot_matrix(0, 78, 0)
        f.apply_ops(fish_ops(Local(c, R, 0.92), bend=b))


def build(seed=1701):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 26.0), config.vox(0.125))
    snow_and_ice(f, R_top)
    catch(f)
    stool(f)
    auger(f)
    legs(f)
    parka(f)
    arms(f)
    head(f)
    rod(f)
    f.d -= config.fdm_pick(0.0, 0.03)
    return finish(f, META["diam"])


def measure_height(m):
    """Top of the hood above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ice_fisher.py",
#  "items": [
#   {"id": "detail:ice_fisher", "name": "Ice Fisher", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.6, "preview": "dnd-minis/previews/detail/ice_fisher.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["arctic"],
#     "features": ["fur ruff", "hooked fish", "ice hole", "mittens on a cord", "parka", "snow goggles"],
#     "gear": ["fishing rod", "frozen fish", "ice auger", "stool"],
#     "pose": ["hauling back on a bent rod as a big fish breaks through the ice hole"],
#     "race": ["human"],
#     "role": ["ice fisher"],
#     "weapons": ["fish knife"]}}
#  ]}
# ///

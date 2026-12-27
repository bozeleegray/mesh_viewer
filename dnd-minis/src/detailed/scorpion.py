"""Scorpion (#1094), Tiny beast on a 25 mm base: the reason to shake out your boots in the morning.

An ordinary scorpion climbs out of a traveler's boot left standing in the camp overnight. Its front half leans over the rim with
both pincers open; the tail rises out of the shaft behind it and arches over its back. The boot has been walked half to
death: slumped shaft, tongue lolling, lace trailing in the sand, and a hole worn through at the toe.

The animal is shown well over life size next to the boot so that its segments print.

Engraved HP 1 (SRD 5.1 and 5.2 Scorpion).

Conventions: millimetres, Z up, the scorpion faces -Y, x > 0 is its left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, frame, rot_matrix, smax, smin
from detailed.canine import _n
from detailed.ferryman import D, H, UP, V
from detailed.folk import Torus
from detailed.human import Union
from detailed.lighthouse_keeper import Disc
from detailed.octopus import finish
from detailed.undead import Tube, spline

META = {"name": "Scorpion", "diam": 25.0, "size": "S", "height": 25.1, "color": (158, 122, 78)}
TAGS = {"category": "monster", "race": "scorpion", "creature_type": "beast", "role": "vermin", "armor": "none",
        "weapons": ["pincers", "sting"], "gear": ["old boot", "dagger", "coins"],
        "features": ["pincers", "stinger", "segmented tail", "eight legs", "boot"],
        "pose": "climbing out of a boot, pincers open, tail arched over its back"}
CROWN = None
SHAFT = [(2.5, 2.9, 3.3, 0.0, 3.6), (5.5, 2.95, 3.2, 0.1, 3.9), (8.0, 3.25, 3.4, 0.25, 4.1), (10.5, 3.6, 3.75, 0.1, 4.0), (12.4, 3.85, 4.1, 0.0, 3.8)]


def shaft_at(z):
    r = np.array(SHAFT)
    return [np.interp(z, r[:, 0], r[:, i]) for i in range(1, 5)]


# ------------------------------------------------------------------ boot
def sole(X, Y, grow=0.0):
    """Outline of the sole seen from above."""
    heel = np.hypot(X, Y - 4.6) - 2.75
    ball = np.hypot((X + 0.35) * 1.0, (Y + 5.6) * 0.86) - 3.35
    t = np.clip((4.6 - Y) / 10.2, 0, 1)
    waist = np.abs(X + 0.35 * t) - (2.2 + 0.5 * t)
    mid = np.maximum(waist, np.abs(Y + 0.5) - 5.0)
    return smin(smin(heel, ball, 1.6), mid, 1.0) - grow


def boot(f):
    fd = config.FDM
    n3 = Noise3(2.6, 41)

    def solid(X, Y, Z):
        z = Z - H
        rx, ry, cx, cy = shaft_at(z)
        rim = 12.4 + 0.5 * np.sin(np.arctan2(X, -Y) * 2 + 0.6) + 0.35 * np.sin(np.arctan2(X, -Y) * 3)
        q = np.sqrt(((X - cx) / rx) ** 2 + ((Y - cy) / ry) ** 2)
        sh = (q - 1) * np.minimum(rx, ry)
        # slump folds round the ankle
        sh = sh + (0.32 * np.sin(z * 2.5 + 0.7 * np.sin(np.arctan2(X, -Y) + 0.5)) * np.clip((9.5 - z) / 2.5, 0, 1) * np.clip((z - 3.6) / 1.5, 0, 1))
        sh = np.maximum(sh * 0.85, np.maximum(z - rim, 1.4 - z))
        # vamp: rises from the toe to the ankle
        top = 1.5 + 3.7 * np.sqrt(np.clip(1 - ((np.clip(-Y - 4.6, 0, 9)) / 4.6) ** 2, 0, 1)) + 2.6 * np.clip((1.0 - np.abs(Y + 0.2) / 5.2), 0, 1) * (Y > -5.4)
        side = sole(X, Y, -0.35)
        h = np.clip((z - 1.2) / np.maximum(top - 1.2, 0.2), 0, 1.6)
        vamp = np.maximum(smax(side + 2.6 * h ** 3.2, (z - top) * 0.6, 0.8), 1.2 - z)
        d = smin(sh, vamp, 1.0)
        return d + 0.09 * n3(X, Y, Z)
    lo, hi = V(-5.5, -10.6, 1.0), V(5.5, 8.6, 14.2)
    f.add(Func(solid, lo, hi), k=0.0)
    # welt, sole and stacked heel
    f.add(Func(lambda X, Y, Z: smax(sole(X, Y, 0.25), np.abs(Z - H - 1.25) - 0.45, 0.15) * 0.9, V(-5, -10.4, 0.6), V(5, 8.4, 2.0)), k=0.05)
    f.add(Func(lambda X, Y, Z: smax(smax(sole(X, Y, 0.0), 1.6 - Y, 0.2), np.abs(Z - H - 0.3) - 0.8, 0.12) * 0.9, V(-4, 1.0, -0.7), V(4, 8.0, 1.3)), k=0.03)
    f.add(Func(lambda X, Y, Z: smax(smax(sole(X, Y, -0.2), Y + 1.6, 0.2), np.abs(Z - H - 0.2) - 0.8, 0.12) * 0.9, V(-5, -10.2, -0.7), V(5, 0, 1.3)), k=0.03)
    if not fd:  # welt stitches
        for a in np.radians(np.arange(0, 360, 9)):
            d = D(math.sin(a), -math.cos(a) * 1.0, 0)
            o = V(-0.2, -5.4, 1.6) if math.cos(a) > 0 else V(0, 3.6, 1.6)
            ts = np.linspace(0, 6, 200)
            v = [float(sole(np.array(o[0] + d[0] * t), np.array(o[1] + d[1] * t), 0.0)) for t in ts]
            t = ts[int(np.argmax(np.array(v) > 0))]
            c = o + d * t
            f.sub(Cone(c - d * 0.12, c + d * 0.2, 0.1), k=0.03)
    # opening: the shaft is hollow down to the ankle, leaving a wall
    w = config.fdm_pick(0.95, 1.2)

    def hollow(X, Y, Z):
        z = Z - H
        rx, ry, cx, cy = shaft_at(z)
        q = np.sqrt(((X - cx) / (rx - w)) ** 2 + ((Y - cy) / (ry - w)) ** 2)
        return smax((q - 1) * np.minimum(rx, ry) * 0.85, 8.6 - z, 0.8)
    f.sub(Func(hollow, V(-4, -1, 8.0), V(4, 8.5, 14.5)), k=0.15)
    # rolled top edge
    A = np.linspace(0, 2 * math.pi, 49)
    for z0, r in ((12.3, 0.62), (10.9, 0.3)):
        P = []
        for a in A:
            z = z0 + 0.5 * math.sin(2 * a + 0.6) + 0.35 * math.sin(3 * a)
            rx, ry, cx, cy = shaft_at(z)
            k = 1 / math.hypot(math.sin(a) / rx, math.cos(a) / ry) - (0.45 if r > 0.5 else 0.02)
            P.append(V(cx + math.sin(a) * k, cy - math.cos(a) * k, z))
        f.add(Tube(P, [config.fdm_pick(r, max(r, 0.45))] * 49), k=0.08)
    # pull strap at the back
    f.add(Tube(spline([V(-0.2, 7.6, 10.6), V(-0.2, 8.6, 12.2), V(-0.1, 8.3, 13.7), V(0, 7.2, 12.6)], 6), [0.55] * 19), k=0.1)
    f.add(Tube(spline([V(0.5, 7.6, 10.6), V(0.5, 8.6, 12.2), V(0.5, 8.3, 13.7), V(0.5, 7.2, 12.6)], 6), [0.55] * 19), k=0.1)
    # toe worn open: a hole with a curling edge
    q = f.surface_point(V(0.9, -6.5, 2.4), D(0.35, -1.0, 0.75), t_max=6)
    n = _n(D(0.35, -0.8, 0.8))
    M = np.stack(frame(n), 1)
    f.sub(Ellipsoid(q, (1.35, 0.9, 0.9), M), k=0.1)
    P = [q + M @ D(1.4 * math.cos(a) * (1 + 0.1 * math.sin(3 * a)), 0.98 * math.sin(a), 0.0) for a in np.linspace(0, 2 * math.pi, 25)]
    f.add(Tube(P, [config.fdm_pick(0.3, 0.42)] * 25), k=0.1)
    # stitched toe cap and counter seams
    for y, zz in ((-5.0, 9), (-4.55, 9)):
        P = []
        for a in np.radians(np.linspace(-78, 78, 23)):
            p = f.surface_point(V(-0.2, y + 0.9 * (1 - math.cos(a)), 1.8), D(math.sin(a), 0.0, math.cos(a)), t_max=5.5)
            if p is not None:
                P.append(p)
        if len(P) > 3:
            f.sub(Tube(P, [config.fdm_pick(0.12, 0.16)] * len(P)), k=0.05)
    laces(f)


def laces(f):
    """Eyelets and a lace zigzagging up the instep, its ends hanging loose and trailing over the ground."""
    r = config.fdm_pick(0.36, 0.52)
    rows = [(V(0, -2.6, 2.2), D(0.62, -0.25, 1.0)), (V(0, -0.2, 3.0), D(0.6, -0.5, 1.0)), (V(0, 2.6, 7.4), D(0.75, -1.4, 0.15))]
    L, Rr = [], []
    for o, d in rows:
        for sx, out in ((1, L), (-1, Rr)):
            n = _n(d * D(sx, 1, 1))
            p = f.surface_point(o, n, t_max=9)
            out.append(p)
            f.add(Torus(p, n, 0.42, config.fdm_pick(0.24, 0.32)), k=0.05)
    for i in range(len(rows)):
        q = min(i + 1, len(rows) - 1)
        o, d = (rows[i][0] + rows[q][0]) / 2, (rows[i][1] + rows[q][1]) / 2 * D(0, 1, 1)
        m = f.surface_point(o, d, t_max=9) + _n(d) * 0.15
        for a, b in ((L[i], Rr[q]), (Rr[i], L[q])):
            f.add(Tube(spline([a, m, b], 5), [r] * 11), k=0.05)
    P = spline([L[-1], L[-1] + D(1.2, -0.2, -1.2), V(4.3, -1.6, 3.0), V(5.2, -3.4, 0.8), V(7.4, -5.2, 0.45), V(8.6, -3.4, 0.45), V(7.2, -1.7, 0.45), V(6.7, 0.3, 0.45), V(8.9, 1.2, 0.45), V(10.2, -0.3, 0.45)], 6)
    f.add(Tube(P, [r * 1.08] * len(P)), k=0.06)
    f.add(Cone(P[-1], P[-1] + D(0.5, -0.9, 0), r * 1.25), k=0.04)
    P = spline([Rr[-1], Rr[-1] + D(-1.1, -0.2, -1.2), V(-3.6, -0.6, 3.9), V(-3.7, -1.4, 2.4)], 6)
    f.add(Tube(P, [r * 1.08] * len(P)), k=0.06)


# ------------------------------------------------------------------ scorpion
PRO = Local(V(0, -2.0, 15.2), rot_matrix(16, 0, 4))


def scorpion(f):
    global CROWN
    fd = config.FDM
    # mesosoma: overlapping plates curving up out of the boot and over the rim
    C = spline([V(0, 5.4, 12.0), V(0, 3.6, 14.0), V(0, 1.6, 15.0), PRO.p((0, 1.2, 0))], 8)
    n = 7
    W = [1.7, 2.1, 2.45, 2.65, 2.75, 2.7, 2.55]
    for i in range(n):
        j = 1 + i * (len(C) - 4) // (n - 1)
        t = _n(C[j + 1] - C[j - 1])
        u = D(1, 0, 0)
        v = np.cross(t, u)
        v = v if v[2] > 0 else -v
        M = np.stack([u, v, t], 1)
        f.add(Ellipsoid(C[j], (W[i], 1.25, 1.0), M), k=0.12)
        f.add(Ellipsoid(C[j] - v * 0.45, (W[i] * 0.85, 1.1, 1.1), M), k=0.25)
        for sx in (-1, 0, 1):  # keels
            a = C[j] + v * (1.2 - 0.18 * abs(sx)) + u * sx * W[i] * 0.42
            f.add(Cone(a - t * 0.45, a + t * 0.4, config.fdm_pick(0.17, 0.26)), k=0.08)
    # prosoma
    f.add(PRO.ell((0, -0.4, 0), (2.35, 2.35, 1.2)), k=0.2)
    f.add(PRO.ell((0, -1.6, -0.1), (1.85, 1.5, 1.05)), k=0.4)
    f.sub(PRO.cone((0, -3.6, 0.6), (0, -2.75, 0.5), 0.35, 0.2), k=0.15)  # notched front edge
    f.sub(PRO.cone((0, -0.4, 1.35), (0, 1.6, 1.3), config.fdm_pick(0.13, 0.18)), k=0.12)
    f.add(PRO.ell((0, -1.1, 1.05), (0.55, 0.6, 0.38)), k=0.15)
    e = config.fdm_pick(0.27, 0.42)
    for sx in (-1, 1):
        f.add(PRO.sphere((sx * 0.38, -1.25, 1.3), e), k=0.03)
        if not fd:
            for i in range(3):
                f.add(PRO.sphere((sx * (1.2 + 0.18 * i), -2.45 + 0.3 * i, 0.45), 0.17), k=0.03)
        # chelicerae
        f.add(PRO.ell((sx * 0.6, -3.0, -0.35), (0.55, 0.85, 0.5)), k=0.12)
        f.add(PRO.cone((sx * 0.75, -3.6, -0.3), (sx * 0.4, -4.25, -0.5), config.fdm_pick(0.3, 0.5), config.fdm_pick(0.18, 0.46)), k=0.06)
    legs(f)
    for sx in (-1, 1):
        palp(f, sx)
    # metasoma: five keeled segments rising from the shaft and over the back, then the sting
    P = [V(0, 5.6, 12.0), V(0.1, 7.4, 13.8), V(0.3, 8.3, 16.5), V(0.5, 8.1, 19.5), V(0.7, 6.3, 22.3), V(0.7, 3.0, 23.9)]
    for i in range(5):
        a, b = P[i], P[i + 1]
        t = _n(b - a)
        v = _n(np.cross(t, D(1, 0, 0)))
        M = np.stack([np.cross(v, t), v, t], 1)
        ln = np.linalg.norm(b - a)
        r = 1.32 - 0.07 * i
        m = (a + b) / 2
        f.add(Union([Ellipsoid(m + t * 0.1, (r, r * 0.95, ln * 0.56), M), Cone(m, b - t * 0.55, r * 0.82, r * 0.9)], 0.3), k=0.08)
        for ang in (35, 145, 215, 325):  # keels
            o = M @ D(math.cos(math.radians(ang)), math.sin(math.radians(ang)), 0)
            f.add(Cone(m - t * ln * 0.3 + o * r * 0.86, m + t * ln * 0.34 + o * r * 0.98, config.fdm_pick(0.2, 0.32)), k=0.1)
        f.sub(Torus(b, t, r * 1.02, 0.24), k=0.12)
        f.add(Sphere(b, r * 0.62), k=0.1)
    b = P[-1]
    c = b + D(0.0, -1.7, -0.1)
    f.add(Ellipsoid(c, (1.35, 1.7, 1.3), rot_matrix(12, 0, 0)), k=0.12)
    S = spline([c + D(0, -1.0, 0.1), c + D(0, -2.3, 0.0), c + D(0, -3.2, -0.9), c + D(0, -3.3, -2.1)], 6)
    f.add(Tube(S, np.linspace(0.75, config.fdm_pick(0.2, 0.46), len(S))), k=0.15)
    f.add(Cone(c + D(0, -1.0, -0.9), c + D(0, -1.7, -1.45), 0.4, config.fdm_pick(0.24, 0.46)), k=0.08)
    CROWN = float(c[2] + 1.3 - H)


def limb(f, pts, rs, k=0.06):
    """Jointed limb: each segment swells to its far end and meets the next at a narrow joint."""
    for i in range(len(pts) - 1):
        a, b = np.asarray(pts[i]), np.asarray(pts[i + 1])
        t = _n(b - a)
        r = rs[i]
        f.add(Union([Cone(a, a + (b - a) * 0.6, r * 0.78, r * 1.08), Cone(a + (b - a) * 0.6, b - t * 0.12, r * 1.08, r * 0.95)], 0.1), k=k)


def legs(f):
    r0 = config.fdm_pick(0.5, 0.62)
    foot = {  # (start on the prosoma, knee, shin, foot)
        0: ((1.6, -1.4, -0.5), V(4.4, -2.9, 16.9), V(4.7, -3.2, 13.6), V(2.3, -0.2, 10.6)),
        1: ((1.8, -0.4, -0.5), V(5.7, -1.3, 17.2), V(6.7, -1.2, 13.6), V(4.35, -0.2, 10.4)),
        2: ((1.9, 0.6, -0.5), V(5.7, 1.5, 17.3), V(7.0, 2.2, 14.0), V(4.45, 2.6, 11.1)),
        3: ((1.9, 1.5, -0.5), V(5.0, 4.6, 17.0), V(6.6, 5.6, 14.3), V(4.1, 5.6, 11.4))}
    for sx in (-1, 1):
        for i, (s, k, m, e) in foot.items():
            fl = D(sx, 1, 1)
            wob = D(0, 0.35 * (i % 2) * sx, 0.3 * sx * (1 if i % 2 else -1))
            k, m = (np.array([0, 0, H]) + (q - [0, 0, H]) * fl for q in (k + wob, m))
            e = np.array([0, 0, H]) + (e - [0, 0, H]) * fl
            a = PRO.p((s[0] * sx, s[1], s[2]))
            ax = V(shaft_at(e[2] - H)[2], shaft_at(e[2] - H)[3], e[2] - H)
            q = f.surface_point(ax, e - ax, t_max=9)
            e = q if q is not None else e
            limb(f, [a, a + (k - a) * 0.3 + UP * 0.2, k, m, e], [r0 * 1.25, r0 * 1.2, r0 * 1.05, r0 * 0.9])
            d = _n(e - m)
            f.add(Sphere(e, r0 * 0.95), k=0.1)
            if not config.FDM:  # spurs
                f.add(Cone(m + d * 0.4, m + d * 1.0 + D(sx * 0.35, 0, 0), 0.3, 0.12), k=0.05)


def palp(f, sx):
    """Pedipalp: arm segments and an open pincer with toothed fingers."""
    fd = config.FDM
    a = PRO.p((sx * 1.5, -2.2, -0.1))
    if sx > 0:
        pts, d, up = [a, V(4.4, -4.6, 17.2), V(6.6, -3.5, 19.0)], _n(D(-0.1, -0.72, 0.62)), D(-0.85, 0, 0.4)
    else:
        pts, d, up = [a, V(-4.4, -4.6, 15.4), V(-7.0, -4.4, 16.2)], _n(D(0.22, -0.95, 0.1)), D(0.6, 0, 0.8)
    limb(f, pts, [0.85, 0.95])
    for p in pts[1:]:
        f.add(Sphere(p, 0.78), k=0.08)
    v = _n(up - d * (up @ d))
    M = np.stack([np.cross(v, d), v, d], 1)
    L = Local(pts[-1], M, 0.8)
    f.add(Union([L.cone((0, 0, 0.2), (0, 0, 1.2), 0.7, 1.05), L.ell((0, -0.05, 2.1), (1.25, 1.6, 1.75))], 0.4), k=0.12)
    for x in (-0.6, 0.0, 0.6):  # keels on the hand
        f.add(Tube([L.p((x + s * 0.0, 1.45 - 0.55 * abs(x) - 0.55 * (q - 2.1) ** 2 * 0.5, q)) for s in (0,) for q in (1.0, 2.1, 3.0)], [config.fdm_pick(0.16, 0.26)] * 3), k=0.1)
    r1 = config.fdm_pick(0.3, 0.55)
    g = config.fdm_pick(0.0, 0.3)  # FDM: thicker fingers, opened wider
    for s, o in ((1, g), (-1, 0.35 + g)):  # fixed and movable finger
        Q = [L.p(q) for q in spline([(0, s * 0.95, 2.9), (0, s * (1.45 + o), 4.2), (0, s * (1.2 + o), 5.7), (0, s * (0.45 + o), 6.9)], 6)]
        f.add(Tube(Q, np.linspace(0.72, r1, len(Q))), k=0.12)
        if not fd:
            for i in range(5, 17, 2):  # teeth
                q = Q[i]
                f.add(Cone(q, q - M[:, 1] * s * (0.72 - 0.018 * i), 0.24, 0.15), k=0.05)
    f.add(L.sphere((0, -1.15, 3.0), 0.62), k=0.08)


# ------------------------------------------------------------------ camp ground
def ground(f, R_top):
    n1, n2, n3 = Noise2(3.6, 15), Noise2(1.1, 16), Noise2(0.45, 17)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[..., :1], Y[..., :1]
        r = np.hypot(x, y)
        s = x * 0.45 + y + 0.9 * n1(x, y)
        t = 0.36 + 0.13 * np.sin(s * 3.3) + 0.12 * n1(x, y) + 0.04 * n2(x, y) + config.fdm_pick(0.03, 0.0) * n3(x, y)
        t = t + 0.35 * np.exp(-np.clip(sole(x, y), 0, 9) / 0.7)  # sand heaped against the boot
        t = t * np.clip((R_top - 0.2 - r) / 1.4, 0, 1)
        return np.maximum(0.75 * (Z - H - t), r - R_top - 1)
    f.add(Func(fn, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 1.6)))
    rng = np.random.default_rng(8)
    for x, y, r in ((-8.6, 5.2, 1.35), (-9.6, 2.8, 0.85), (-6.8, 7.3, 0.9), (5.4, -9.0, 0.8), (-6.5, -8.0, 0.7), (6.6, 7.9, 0.75), (0.8, 10.3, 0.8)):
        f.add(Ellipsoid(V(x, y, 0.35 + r * 0.2), (r * 1.15, r * 0.9, r * 0.75), rot_matrix(rng.uniform(-20, 20), rng.uniform(-20, 20), rng.uniform(0, 180))), k=0.1)
    # coins spilled from the toe
    for x, y, z, tx in ((3.9, -9.4, 0.72, 6), (-3.6, -10.0, 0.7, -8), (-4.9, -8.9, 0.85, 24)):
        L = Local(V(x, y, z), rot_matrix(tx, -tx * 0.6, 0))
        f.add(Disc(L.p((0, 0, -0.35)), L.p((0, 0, 0.3)), 1.05, ease=0.12), k=0.04)
        if not config.FDM:
            f.sub(Torus(L.p((0, 0, 0.36)), L.R[:, 2], 0.72, 0.1), k=0.03)
    # knife dropped on the sand
    A, B = V(-7.4, -4.6, 0.75), V(-9.0, 1.4, 0.75)
    t = _n(B - A)
    s = np.cross(t, UP)
    k = config.fdm_pick(0.0, 0.15)
    for w in (-0.35, 0, 0.35):
        f.add(Cone(A + s * w + t * 1.0, A - t * 1.4 + s * w * 0.3, 0.42 + k, 0.36 + k), k=0.05)
        f.add(Cone(A + s * w + t * 1.0, A + s * w + t * 2.4, 0.42 + k), k=0.05)
    f.add(Cone(A + t * 2.6 - s * 1.3, A + t * 2.6 + s * 1.3, 0.5), k=0.05)
    f.add(Cone(A + t * 2.8, A + t * 5.0, 0.52, 0.58), k=0.05)
    for i in range(0 if config.FDM else 5):
        f.add(Torus(A + t * (3.2 + 0.42 * i), t, 0.48, 0.2), k=0.05)
    f.add(Sphere(A + t * 5.3, 0.75), k=0.06)


def build(seed=1094):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 26.5), config.vox(0.12))
    ground(f, R_top)
    boot(f)
    scorpion(f)
    f.d -= config.fdm_pick(0.0, 0.03)
    return finish(f, META["diam"])


def measure_height(m):
    """Top of the tail above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/scorpion.py",
#  "items": [
#   {"id": "detail:scorpion", "name": "Scorpion", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 25.1, "preview": "dnd-minis/previews/detail/scorpion.jpg", "hp": 1, "armor_class": 11, "challenge": 0.0, "stat_block": "Scorpion (SRD 5.1)", "engraved": "HP 1",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["desert", "grassland"],
#     "features": ["boot", "eight legs", "pincers", "segmented tail", "stinger"],
#     "gear": ["coins", "dagger", "old boot"],
#     "pose": ["climbing out of a boot, pincers open, tail arched over its back"],
#     "race": ["scorpion"],
#     "role": ["vermin"],
#     "weapons": ["pincers", "sting"]}}
#  ]}
# ///

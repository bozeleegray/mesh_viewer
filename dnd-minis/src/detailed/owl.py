"""Owl (#1090), Tiny, 25 mm base: a wizard's horned owl that has just landed on a stack of spell books with the mail.

- Pose: standing on one foot on the books, one wing thrown up for balance, the other folded; the raised foot holds a sealed
  scroll out to the reader; the head is turned and tilted.
- Head: ear tufts, V-shaped brow, two facial discs with radial feathers behind big ringed eyes, hooked bill.
- Plumage: overlapping rows on breast and back, coverts and flight feathers on both wings, feathered legs, short tail.
- Base: floorboards, three books with raised bands, corner irons and a bookmark, a candle that has run, an inkpot with a
  quill, a loose page, and a mouse keeping very still.

SRD stat block: Owl, HP 1 (5.1 and 5.2). Conventions: millimetres, Z up above the base top, it faces -Y, x > 0 is its left.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Sphere, rot_matrix, smax
from detailed.beacon_keeper import _cyl, _ring
from detailed.canine import _n
from detailed.figkit import V, basis, feather, finish, ground
from detailed.loft import Loft, cord, lock

META = {"name": "Owl", "diam": 25.0, "size": "S", "height": 18.5, "color": (164, 132, 98)}
TAGS = {"category": "monster", "race": "owl", "creature_type": "beast", "role": "familiar",
        "weapons": ["talons"], "gear": ["scroll", "spell books", "candle", "inkpot", "quill"], "armor": "none",
        "features": ["feathered wings", "ear tufts", "facial discs", "big eyes", "hooked beak", "talons", "mouse", "wax seal"],
        "pose": "landing on a stack of spell books on one foot, one wing raised, a sealed scroll held out in the other foot"}
INFO = {}
B0 = 0.3                                                       # floorboards
# books, bottom to top: centre x, y, turn, half width, half depth, height
BOOKS = ((0.2, 0.9, 9, 5.6, 4.3, 2.3), (-0.2, 0.7, -17, 4.8, 3.7, 1.9), (0.5, 0.5, 5, 4.1, 3.2, 1.6))
TOP = B0 + sum(b[5] for b in BOOKS)
C0, C1 = V(0.2, 2.0, TOP + 1.5), V(0, -0.2, TOP + 8.0)          # tail end and neck of the body


def _local(L, X, Y, Z):
    d = [a - c for a, c in zip(np.broadcast_arrays(X, Y, Z), L.c)]
    return [sum(L.R[j, i] * d[j] for j in range(3)) for i in range(3)]


def _books(g):
    fp = config.fdm_pick
    z = B0
    for n, (x, y, a, w, d, h) in enumerate(BOOKS):
        L = Local(V(x, y, z), rot_matrix(0, 0, a))
        c = fp(0.6, 0.76)                                     # board thickness

        def book(X, Y, Z, L=L, w=w, d=d, h=h, c=c):
            u, v, q = _local(L, X, Y, Z)
            sheets = 0.0 if config.FDM else 0.07 * np.cos(2 * np.pi * q / 0.4)
            pages = np.maximum(np.maximum(np.abs(u) - w + 0.36 + sheets, np.abs(v) - d + 0.36 + sheets), np.abs(q - h / 2) - h / 2 + 0.1)
            board = smax(np.maximum(np.abs(u) - w, np.abs(v) - d), np.abs(np.abs(q - h / 2) - h / 2 + c / 2) - c / 2, 0.12)
            spine = np.maximum(np.hypot((u + w - 0.5) / 1.0, (q - h / 2) * 1.6 / h) - 0.8, np.abs(v) - d)
            return np.minimum(np.minimum(pages, board), spine) * 0.85
        g.add(Func(book, L.c - V(8, 8, 0.2), L.c + V(8, 8, h + 0.2)), k=0.0)
        for t in (-0.66, -0.22, 0.22, 0.66):                   # raised bands on the spine
            A = np.linspace(-1.25, 1.25, 7)
            g.add(cord([L.p((-w + 0.5 - 0.8 * math.cos(q), t * d, h / 2 + h / 2 * math.sin(q))) for q in A], [fp(0.24, 0.36)] * 7), k=0.05)
        for su in (-1, 1):                                     # corner irons
            for sv in (-1, 1):
                if su > 0 or n == 0:
                    g.add(L.box((su * (w - 0.55), sv * (d - 0.55), h - c / 2), (0.75, 0.75, c / 2 + 0.16), 0.12), k=0.03)
        if n == 0:                                             # clasps on the fore-edge
            for v in (-2.0, 2.0):
                g.add(L.box((w - 0.1, v, h / 2), (fp(0.4, 0.55), 0.6, h / 2 + 0.05), 0.15), k=0.04)
        z += h
    L = Local(V(BOOKS[1][0], BOOKS[1][1], B0 + BOOKS[0][5]), rot_matrix(0, 0, BOOKS[1][2]))
    b = [L.p(p) for p in ((1.0, -3.0, 0.95), (1.1, -4.2, 0.9), (1.3, -5.2, -0.4), (1.1, -5.4, -1.9))]
    for o in (-0.35, 0, 0.35):                                 # ribbon bookmark
        g.add(cord([p + L.R[:, 0] * o for p in b], [fp(0.32, 0.46)] * 4), k=0.06)


def _body(f, rng):
    f.add(Loft([(*C0, 1.5, 1.3, 1.3), (0.1, 1.2, TOP + 3.0, 2.8, 2.3, 2.5), (0, 0.6, TOP + 5.0, 3.2, 2.6, 2.9), (0, 0.1, TOP + 7.0, 2.7, 2.3, 2.5), (*C1, 2.2, 2.0, 2.0)], V(0, 1, 0.2), n=22), k=0.2)
    for i in range(5):                                         # tail
        a = (i - 2) / 2
        f.add(feather(V(0.7 * a, 2.2, TOP + 3.4), V(1.7 * a, 4.6 - 0.3 * a * a, TOP - 1.9 + 0.4 * a * a), 0.72, V(1, 0, 0), config.fdm_pick(0.4, 0.55), 0.2, V(0, 1, 0.3)), k=0.06)
    ax = _n(C1 - C0)
    B = basis(ax, (0, 1, 0))
    for r in range(9):                                         # rows of feathers, bottom to neck
        o = C0 + (C1 - C0) * (0.08 + 0.92 * r / 8)
        n = 13
        for j in range(n):
            a = 2 * math.pi * (j + 0.5 * (r % 2)) / n
            d = B @ V(math.sin(a), math.cos(a), 0)
            p = f.surface_point(o, d, t_max=4.0)
            if p is None:
                continue
            f.add(lock(p - d * 0.2, _n(-ax + d * 0.35), rng.uniform(1.6, 1.95), 0.72, np.cross(ax, d), _n(-ax - d * 0.1), t=0.34, wob=0.02), k=0.09)


def _raised_wing(f, rng):
    """Its left wing, swung up and out."""
    fp = config.fdm_pick
    S, E, W, T = V(2.0, 0.5, TOP + 6.6), V(5.2, 2.4, TOP + 7.0), V(7.4, 1.0, TOP + 11.6), V(8.0, 0.4, TOP + 13.8)
    th = fp(0.4, 0.56)
    for i in range(13):                                        # primaries from the hand, secondaries from the forearm
        t = i / 12
        r = T + (W - T) * (t / 0.35) if t < 0.35 else W + (E - W) * ((t - 0.35) / 0.65)
        a = math.radians(64 - 112 * t)                         # fan from upward to downward
        d = _n(V(math.cos(a), 0.16, math.sin(a)))
        L = 5.6 + 1.6 * math.sin(math.pi * min(1, 0.25 + 0.6 * t)) - 1.4 * t
        e = r + d * L
        q = math.hypot(e[0], e[1])
        if q > 11.5:                                           # the tips curl back instead of leaving the base
            e = V(e[0] * 11.5 / q, e[1] * 11.5 / q + 0.6, e[2] - 0.35 * (q - 11.5))
        o = V(0, 0.32 * (i % 2), 0)
        f.add(feather(r + o, e + o, 0.82, V(-d[2], 0, d[0]), th, 0.5, V(0, 1, 0), tip=0.5), k=0.03)
        f.add(Cone(r + (e - r) * 0.3 + o - V(0, 0.36, 0), r + (e - r) * 0.92 + o - V(0, 0.3, 0), fp(0.2, 0.26), fp(0.15, 0.22)), k=0.08)
    for i in range(4):                                         # tertials close the gap to the body
        t = i / 4
        r = S + (E - S) * (0.3 + 0.7 * t)
        d = _n(V(0.18 + 0.4 * t, 0.12, -1))
        f.add(feather(r, r + d * (4.6 - 0.3 * i), 0.85, V(1, 0, 0), th, 0.25, V(0, 1, 0)), k=0.08)
    f.add(cord([S, (S + E) / 2 + V(0, 0, 0.2), E, (E + W) / 2 + V(-0.2, 0, 0), W, T], [1.5, 1.3, 1.1, 1.0, 0.9, 0.6]), k=0.35)
    path = [S, E, W, T]
    for row, (off, L, w, lift) in enumerate(((0.9, 2.9, 0.8, 0.7), (0.2, 2.1, 0.7, 0.95), (-0.4, 1.4, 0.6, 1.0))):
        for side in (1, -1):
            for j, n in enumerate((3, 5, 3)):
                for i in range(n):
                    t = (i + 0.5 * (row % 2)) / n
                    p = path[j] + (path[j + 1] - path[j]) * t
                    a = math.radians((-80, -40, 15)[j] + (30, 50, 35)[j] * t)
                    d = _n(V(math.cos(a), 0.1 * side, math.sin(a)))
                    nr = V(0, side, 0)
                    f.add(lock(p + nr * lift * (0.75, 0.75, 0.55)[j] + d * off, _n(d + nr * 0.12), L * rng.uniform(0.9, 1.1), w, V(-d[2], 0, d[0]), _n(d - nr * 0.1), t=0.34, wob=0.02), k=0.09)


def _folded_wing(f, rng):
    """Its right wing, folded along the flank."""
    fp = config.fdm_pick
    S, T = V(-2.7, -0.2, TOP + 7.0), V(-2.3, 3.0, TOP + 1.3)
    f.add(Loft([(*S, 0.8, 1.0, 1.0), (-3.3, 0.5, TOP + 5.4, 0.8, 1.8, 1.7), (-3.2, 1.6, TOP + 3.4, 0.65, 1.5, 1.4), (*T, 0.5, 0.7, 0.7)], V(0, 1, 0.5), n=16), k=0.2)
    out = _n(V(-1, 0.1, 0.1))
    for i in range(5):                                         # long flight feathers, stacked toward the tail
        t = i / 4
        a = V(-3.55 + 0.1 * t, 0.0 + 1.5 * t, TOP + 4.4 + 0.9 * t)
        e = V(-2.75 + 0.55 * t, 3.4 + 1.0 * t, TOP - 0.7 + 1.0 * t)
        f.add(feather(a, e, 0.66, V(0.1, 0.8, 0.6), fp(0.4, 0.55), 0.35, out), k=0.04)
    for row in range(4):                                       # coverts
        for i in range(4):
            y = -1.2 + 0.95 * i + 0.4 * (row % 2) + 0.35 * row
            z = TOP + 7.3 - 1.15 * row - 0.25 * i
            p = f.surface_point(V(-0.6, y * 0.6, z), V(-1, 0.3 * (y - 0.6), 0), t_max=5)
            if p is not None:
                f.add(lock(p + V(0.15, 0, 0), _n(V(-0.25, 0.45, -1)), rng.uniform(1.7, 2.0), 0.66, V(0, 1, 0.4), _n(V(0.1, 0.5, -1)), t=0.34, wob=0.02), k=0.09)


def _foot(f, a, d, up, L=1.5, curl=1.0):
    """Four toes with talons from the ankle a: d forward, up = away from what it stands on or holds."""
    s = np.cross(d, up)
    fp = config.fdm_pick
    for ang, q in ((-30, 0.95), (0, 1.1), (30, 0.95), (180, 0.75)):
        t = math.radians(ang)
        e = _n(d * math.cos(t) + s * math.sin(t))
        m, b = a + e * L * q * 0.55 + up * 0.12, a + e * L * q - up * 0.15 * curl
        f.add(cord([a, m, b], [0.6, 0.55, 0.48]), k=0.1)
        f.add(cord([b, b + e * 0.45 - up * 0.1, b + e * 0.8 - up * 0.75 * curl], [0.42, 0.36, fp(0.25, 0.44)]), k=0.05)


def _legs(f, rng):
    sc = V(-1.6, -4.6, TOP + 2.9)                              # middle of the scroll
    for h, a in ((V(1.3, 0.4, TOP + 2.9), V(1.4, -0.7, TOP + 0.55)), (V(-1.2, -0.2, TOP + 3.0), sc + V(0.1, 0.75, 0.75))):
        f.add(Cone(h, a + (h - a) * 0.25, 1.55, 0.72), k=0.45)
        f.add(Cone(h, a, 0.75, 0.6), k=0.2)
        ax = _n(a - h)
        M = basis(ax, (0, 1, 0.3))
        for r in range(3):                                     # feathered trousers
            for i in range(7):
                q = 2 * math.pi * (i + 0.5 * (r % 2)) / 7
                d = M @ V(math.cos(q), math.sin(q), 0)
                p = h + (a - h) * (0.15 + 0.22 * r)
                f.add(lock(p + d * (1.3 - 0.25 * r), _n(d * 0.3 + ax), 1.35, 0.55, np.cross(ax, d), _n(ax - d * 0.15), t=0.34, wob=0.03), k=0.1)
    _foot(f, V(1.4, -0.7, TOP + 0.5), V(0.1, -1, 0), V(0, 0, 1))
    # scroll with rolled ends, a cord and a wax seal, in the raised foot
    fp = config.fdm_pick
    ax = _n(V(1, -0.12, 0.16))
    S = Local(sc, basis(ax, (0, 0, 1)))                        # local z along the scroll
    r = fp(0.78, 0.9)
    f.add(_cyl(S, -2.5, 2.5, r), k=0.05)
    f.add(S.box((-0.35, 0.72 * r, 0), (0.75, 0.2, 2.42), 0.1, rot_matrix(0, 0, 18)), k=0.06)   # loose edge of the sheet
    for s in (-1, 1):
        e = S.p((0, 0, s * 2.5))
        f.sub(_ring(Local(e, S.R), 0, r * 0.62, 0.11), k=0.03)
    f.add(_ring(Local(S.p((0, 0, 0.95)), S.R), 0, r, fp(0.24, 0.36)), k=0.04)
    c = S.p((0.35, -0.75 * r, 0.95)) + V(0, -0.25, 0)
    D = Local(c, basis(V(0.1, -1, -0.25)))
    f.add(_cyl(D, -0.3, 0.28, fp(0.75, 0.85)), k=0.06)
    if not config.FDM:
        f.sub(_ring(D, 0.3, 0.42, 0.1), k=0.03)
    for s in (-1, 1):
        f.add(cord([c, c + V(0.35 * s, 0.05, -0.8), c + V(0.55 * s, 0.1, -1.6)], [fp(0.3, 0.46)] * 3), k=0.05)
    _foot(f, sc + V(-0.45, 0.35, 0.95), _n(V(-0.05, -1, 0.05)), V(0, 0.1, 1), L=0.95, curl=1.9)


def _head(f, rng):
    fp = config.fdm_pick
    K = Local(V(-0.2, -0.7, TOP + 10.0), rot_matrix(0, 0, -20) @ rot_matrix(0, -9, 0) @ rot_matrix(5, 0, 0))
    f.add(K.ell((0, 0.2, 0), (2.85, 2.45, 2.45)), k=0.6)
    f.add(K.ell((0, -0.9, -0.2), (2.35, 1.7, 2.0)), k=0.3)
    # feathers over the crown and the back of the head
    for r, (el, n) in enumerate(((-28, 13), (-2, 12), (24, 10), (50, 7))):
        for i in range(n):
            a = 2 * math.pi * (i + 0.5 * (r % 2)) / n
            e = math.radians(el)
            d = V(math.sin(a) * math.cos(e), math.cos(a) * math.cos(e), math.sin(e))
            if d[1] < -0.45:
                continue
            p = K.p((d[0] * 2.75, 0.2 + d[1] * 2.35, d[2] * 2.35))
            dn = K.R @ _n(V(0, 0.25, -1) - d * float(np.dot(V(0, 0.25, -1), d)))
            f.add(lock(p, _n(dn + K.R @ d * 0.3), rng.uniform(1.4, 1.7), 0.66, np.cross(dn, K.R @ d), dn, t=0.34, wob=0.02), k=0.09)
    for x in (-1, 1):
        n = _n(V(x * 0.34, -1, 0.02))
        D = Local(K.p((x * 1.18, -2.2, 0.05)), K.R @ basis(n, (0, 0, 1)))
        f.add(D.ell((0, 0, -0.2), (1.5, 1.7, 0.6)), k=0.12)     # facial disc: a shallow dish with a feathered rim
        f.sub(D.ell((0, 0, 0.62), (1.25, 1.42, 0.5)), k=0.12)
        m = fp(18, 12)
        for i in range(m):
            a = 2 * math.pi * i / m
            c, s = math.cos(a), math.sin(a)
            if x * c * (1 if D.R[0, 0] * x > 0 else -1) < -0.55 and s < 0.2:
                continue                                        # the bill sits here
            f.add(D.ell((1.38 * c, 1.56 * s, 0.12), (0.36, fp(0.22, 0.3), 0.3), rot_matrix(0, 0, math.degrees(a))), k=0.06)
            if not config.FDM:
                f.sub(D.cone((0.85 * c, 0.95 * s, 0.24), (1.2 * c, 1.36 * s, 0.32), 0.07), k=0.04)
        f.add(D.sphere((0, 0, -0.05), 0.82), k=0.03)            # eye: ball, ring of the iris, pupil
        f.sub(_ring(Local(D.p((0, 0, 0.6)), D.R), 0, fp(0.46, 0.44), fp(0.1, 0.13)), k=0.02)
        # brow running up into the ear tuft
        f.add(cord([K.p(q) for q in ((x * 0.2, -2.85, 0.35), (x * 0.9, -2.75, 1.15), (x * 1.75, -1.95, 1.8))], [0.4, 0.42, 0.45]), k=0.1)
        for q, L, w in ((0.0, 2.7, 0.62), (0.45, 2.2, 0.55), (-0.4, 2.1, 0.55)):
            f.add(lock(K.p((x * (1.7 + 0.25 * q), -1.4 + q, 1.55)), K.R @ _n(V(x * 0.75, 0.15, 1)), L, w, K.R @ V(0.3, 1, 0), K.R @ _n(V(x * 0.35, 0.4, 1)), t=0.42, wob=0.03), k=0.12)
    # bill
    f.add(Loft([(*K.p((0, -2.4, 0.35)), 0.42, 0.4, 0.4), (*K.p((0, -3.05, -0.15)), 0.5, 0.48, 0.5), (*K.p((0, -3.3, -0.85)), 0.38, 0.36, 0.4), (*K.p((0, -3.1, -1.5)), fp(0.27, 0.42), fp(0.27, 0.42), fp(0.27, 0.42))], K.R @ V(0, -1, 0.4), n=14, cap=1.0), k=0.06)
    for x in (-0.45, 0, 0.45):                                  # bristles under the bill
        f.add(lock(K.p((x, -2.35, -1.05)), K.R @ V(x * 0.6, -0.25, -1), 1.3, 0.42, K.R @ V(1, 0, 0), K.R @ V(x * 0.4, 0.2, -1), t=0.34, wob=0.02), k=0.08)
    INFO["top"] = float(K.p((0, 0.2, 2.45))[2])


def _mouse(g, L):
    fp = config.fdm_pick
    g.add(L.ell((0, 0.6, 0.85), (0.95, 1.35, 0.95)), k=0.05)
    g.add(L.ell((0, -0.55, 1.3), (0.66, 0.85, 0.66), rot_matrix(-18, 0, 0)), k=0.25)
    g.add(L.cone((0, -0.9, 1.35), (0, -1.6, 1.5), 0.45, fp(0.24, 0.4)), k=0.12)
    g.add(L.sphere((0, -1.68, 1.54), fp(0.24, 0.38)), k=0.03)
    for x in (-1, 1):
        g.add(L.ell((x * 0.62, -0.15, 1.95), (0.55, fp(0.27, 0.4), 0.58), rot_matrix(-14, 0, -x * 12)), k=0.05)
        if not config.FDM:
            g.sub(L.ell((x * 0.64, -0.4, 1.98), (0.32, 0.14, 0.34)), k=0.04)
        g.add(L.sphere((x * 0.42, -1.0, 1.56), fp(0.2, 0.26)), k=0.02)
        g.add(L.cone((x * 0.5, -0.5, 0.8), (x * 0.35, -1.0, 0.45), fp(0.27, 0.4)), k=0.08)
        g.add(L.ell((x * 0.75, 0.7, 0.3), (0.42, 0.75, 0.35)), k=0.1)
    g.add(cord([L.p(q) for q in ((0, 1.8, 0.5), (0.5, 2.7, 0.3), (1.6, 3.0, 0.25), (2.4, 2.3, 0.25))], [fp(0.34, 0.5), fp(0.32, 0.48), fp(0.3, 0.46), fp(0.28, 0.45)]), k=0.06)


def _base(g, R_top, rng):
    fp = config.fdm_pick

    def boards(X, Y):
        w = 3.1
        n = np.floor(X / w + 0.5)
        e = (0.5 - np.abs(X / w + 0.5 - np.floor(X / w + 0.5) - 0.5)) * w
        butt = np.abs((Y + 5.3 * n + 7.0) % 13.0 - 6.5)
        grain = 0.0 if config.FDM else 0.05 * np.sin(7 * X + 0.9 * np.sin(0.6 * Y + 2.0 * n) + 1.7 * n)
        return B0 + 0.04 * np.sin(5.0 * n) + grain - 0.3 * np.clip(1 - np.minimum(e, butt) / 0.22, 0, 1)
    ground(g, R_top, boards)
    _books(g)
    # candle, burnt low, in a dish
    c = V(-8.2, 4.2, B0)
    L = Local(c, np.eye(3))
    g.add(_cyl(L, -0.2, 0.55, 2.1), k=0.03)
    g.add(_ring(Local(c + V(0, 0, 0.55), np.eye(3)), 0, 1.95, 0.32), k=0.04)
    g.add(_cyl(L, 0, 5.2, 1.15), k=0.1)
    for i, h in enumerate((2.6, 3.7, 1.8, 3.1, 2.2, 3.9, 2.9)):  # runs of wax
        a = 2 * math.pi * i / 7
        q = V(math.cos(a), math.sin(a), 0)
        g.add(cord([c + q * 1.05 + V(0, 0, 5.05), c + q * 1.25 + V(0, 0, 5.1 - h * 0.6), c + q * 1.32 + V(0, 0, 5.0 - h)], [0.3, 0.32, 0.42]), k=0.12)
    g.sub(Ellipsoid(c + V(0, 0, 5.35), (0.8, 0.8, 0.4)), k=0.1)
    g.add(cord([c + V(0, 0, 4.9), c + V(0, 0, 5.8), c + V(0.1, 0, 6.6), c + V(-0.05, 0, 7.5)], [fp(0.35, 0.5), 0.62, 0.52, fp(0.27, 0.45)]), k=0.05)
    # inkpot with a quill
    c = V(7.4, -5.6, B0)
    L = Local(c, rot_matrix(0, 0, 20))
    g.add(L.box((0, 0, 0.85), (1.35, 1.35, 0.95), 0.3), k=0.03)
    g.add(_cyl(L, 1.7, 2.35, 0.8), k=0.08)
    g.add(_ring(Local(L.p((0, 0, 2.35)), L.R), 0, 0.72, fp(0.26, 0.36)), k=0.03)
    q0, q1 = c + V(0, 0, 1.9), c + V(1.0, -1.3, 7.6)
    g.add(cord([q0, q0 + (q1 - q0) * 0.4 + V(0.15, 0, 0)], [fp(0.33, 0.5)] * 2), k=0.05)
    g.add(feather(q0 + (q1 - q0) * 0.28, q1, 0.8, V(1, 0.7, 0), fp(0.34, 0.52), 0.45, V(-0.6, 0.8, 0), tip=0.35), k=0.05)
    # loose page with writing, under the inkpot
    P = Local(V(3.9, -8.2, B0 + 0.12), rot_matrix(2, 0, -14))

    def page(X, Y, Z):
        u, v, q = _local(P, X, Y, Z)
        curl = 0.5 * np.clip((-u - 1.2) / 1.2, 0, 1.3) ** 2
        ink = 0.0 if config.FDM else 0.1 * (np.cos(2 * np.pi * v / 0.62) > 0.55) * (np.abs(u) < 1.8) * (np.abs(v) < 1.5)
        return np.maximum(np.maximum(np.abs(u) - 2.4, np.abs(v) - 1.95), np.maximum(q - curl - 0.22 + ink, -q - 0.6)) * 0.8
    g.add(Func(page, P.c - V(3.4, 3.4, 0.9), P.c + V(3.4, 3.4, 1.6)), k=0.0)
    _mouse(g, Local(V(-6.2, -6.6, B0 - 0.05), rot_matrix(0, 0, 38), fp(1.0, 1.12)))


def build(seed=1090):
    INFO.clear()
    rng = np.random.default_rng(seed)
    R_b, _H, R_top = base_dims(META["diam"])
    f = Field((-R_b, -R_b, -0.6), (R_b, R_b, TOP + 21.0), config.vox(0.09))
    _body(f, rng)
    _folded_wing(f, rng)
    _raised_wing(f, rng)
    _legs(f, rng)
    _head(f, rng)
    f.d -= config.fdm_pick(0.035, 0.03)                         # plumage a hair fuller, for the wall-thickness limit
    g = Field(f.lo, f.lo + (f.n - 1) * f.h, f.h)
    _base(g, R_top, rng)
    f.d = np.minimum(f.d, g.d)
    return finish(f, META["diam"], INFO)


def measure_height(m):
    """Crown of the head above the base top (ear tufts and wing excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/owl.py",
#  "items": [
#   {"id": "detail:owl", "name": "Owl", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.5, "preview": "dnd-minis/previews/detail/owl.jpg", "hp": 1, "armor_class": 11, "challenge": 0.0, "stat_block": "Owl (SRD 5.1)", "engraved": "HP 1",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["slashing"],
#     "environment": ["arctic", "forest", "jungle"],
#     "features": ["big eyes", "ear tufts", "facial discs", "feathered wings", "hooked beak", "mouse", "talons", "wax seal"],
#     "gear": ["candle", "inkpot", "quill", "scroll", "spell books"],
#     "pose": ["landing on a stack of spell books on one foot, one wing raised, a sealed scroll held out in the other foot"],
#     "race": ["owl"],
#     "role": ["familiar"],
#     "weapons": ["talons"]}}
#  ]}
# ///

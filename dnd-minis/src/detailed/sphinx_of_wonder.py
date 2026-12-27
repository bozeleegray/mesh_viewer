"""Sphinx of Wonder (#1079), Tiny celestial on a 25 mm base: a kitten-sized sphinx that has found something that turns.

She sits on a stack of a wizard's books, head cocked, and sets one paw on the rings of an armillary sphere to see what the
sky will do. Large ears, large eyes, a beaded collar with a drop, a circlet with a star, wings half raised in excitement;
the tail hangs down behind the books and curls up into a tuft. Her last riddle lies unanswered on a scroll in front.

Engraved HP 24 (SRD 5.2 Sphinx of Wonder).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, heightfield
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Sphere, frame, rot_matrix, smax
from detailed.canine import FlatCone, _n
from detailed.ferryman import D, H, UP, V
from detailed.figkit import feather
from detailed.folk import Torus, fur_region_pass
from detailed.human import Union
from detailed.lighthouse_keeper import Disc
from detailed.octopus import finish, local
from detailed.undead import Tube, spline

META = {"name": "Sphinx of Wonder", "diam": 25.0, "size": "S", "height": 20.6, "color": (176, 146, 92)}
TAGS = {"category": "monster", "race": "sphinx of wonder", "creature_type": "celestial", "role": "guardian of lore",
        "armor": "none", "weapons": ["claws"], "gear": ["books", "armillary sphere", "scroll", "candle", "beaded collar", "circlet"],
        "features": ["feathered wings", "large ears", "tufted tail", "star circlet"],
        "pose": "sitting on a stack of books, head cocked, one paw on an armillary sphere, wings half raised"}
CROWN = None
Z0 = 6.35  # top of the stack
GLOBE = V(-6.3, -5.7, 10.4)
GR = 2.75
HD = Local(V(-0.25, -1.9, Z0 + 10.0), rot_matrix(4, 11, -20), 1.32)


# ------------------------------------------------------------------ books, globe, floor
def book(f, c, yaw, w, d, t, seed):
    """Closed book lying flat, spine toward -x of its own frame: boards, page block, raised bands."""
    L = Local(c, rot_matrix(0, 0, yaw))
    fd = config.FDM
    bt = config.fdm_pick(0.34, 0.5)

    def pages(X, Y, Z):
        x, y, z = local(L, *np.broadcast_arrays(X, Y, Z))
        g = 0.0 if fd else 0.05 * np.sin(z * 17.0 + 0.7 * np.sin(x * 0.9 + y * 0.7))
        return smax(np.maximum(np.abs(x + 0.1) - w / 2 + 0.55, np.abs(y) - d / 2 + 0.5), np.abs(z) - t / 2 + 0.2, 0.1) + g
    f.add(Func(pages, L.p((0, 0, 0)) - (w + d) / 2, L.p((0, 0, 0)) + (w + d) / 2), k=0.0)
    for s in (-1, 1):
        f.add(L.box((0, 0, s * (t / 2 - bt)), (w / 2, d / 2, bt), 0.14), k=0.04)
        if s > 0:
            for x in (-1, 1):  # corner pieces
                for y in (-1, 1):
                    f.add(L.box((x * (w / 2 - 0.65), y * (d / 2 - 0.65), t / 2 - bt + 0.12), (0.75, 0.75, bt + 0.02), 0.12), k=0.04)

    def spine(X, Y, Z):
        x, y, z = local(L, *np.broadcast_arrays(X, Y, Z))
        band = config.fdm_pick(0.2, 0.16) * np.clip(1 - np.abs((y / d * 4 + 0.5) % 1 - 0.5) * d / 4 / 0.32, 0, 1)
        q = np.sqrt(((x + w / 2 - 0.35) / 0.95) ** 2 + (z / (t / 2)) ** 2) - 1
        return smax(q * 0.7 - band, np.maximum(np.abs(y) - d / 2, x + w / 2 - 0.6), 0.1)
    f.add(Func(spine, L.p((0, 0, 0)) - (w + d) / 2 - 1, L.p((0, 0, 0)) + (w + d) / 2 + 1), k=0.05)
    # clasp on the fore edge
    f.add(L.box((w / 2 - 0.05, d * 0.18, 0), (0.42, 0.62, t / 2 - 0.05), 0.15), k=0.04)


def armillary(f):
    """Armillary sphere: a turned stand, a meridian, horizon, equator and tilted ecliptic round a small world."""
    c, r = GLOBE, config.fdm_pick(0.42, 0.56)
    b = V(c[0], c[1], 0)
    for z0, z1, ra, rb in ((-0.3, 0.95, 2.3, 2.1), (0.95, 1.5, 1.7, 1.3), (1.5, 2.6, 0.85, 0.62), (3.0, 3.7, 0.95, 0.95), (3.7, 6.6, 0.6, 0.6), (5.6, 6.3, 0.9, 1.0)):
        f.add(Disc(b + UP * z0, b + UP * z1, ra, rb), k=0.06)
    f.add(Sphere(b + UP * 2.8, 0.95), k=0.08)
    pole = _n(D(0.42, 0.12, 1.0))
    f.add(Cone(b + UP * 6.4, c - UP * GR, 0.62), k=0.1)
    u = _n(np.cross(pole, D(0.3, 1, 0)))
    f.add(Torus(c, u, GR, r * 1.1), k=0.05)  # meridian
    f.add(Torus(c, np.cross(pole, u), GR, r), k=0.05)
    f.add(Torus(c, pole, GR, r), k=0.05)  # equator
    f.add(Torus(c, _n(pole + 0.55 * u), GR * 0.97, r), k=0.05)  # ecliptic
    f.add(Cone(c - pole * GR, c + pole * GR, r), k=0.05)
    f.add(Sphere(c, 1.12), k=0.08)
    for s in (-1, 1):
        f.add(Sphere(c + pole * s * (GR + 0.15), r * 1.5), k=0.06)
    if not config.FDM:  # degree marks on the equator
        e1, e2, _ = frame(pole)
        for i in range(20):
            a = 2 * math.pi * i / 20
            o = math.cos(a) * e1 + math.sin(a) * e2
            f.sub(Cone(c + o * (GR + 0.42) - pole * 0.25, c + o * (GR + 0.42) + pole * 0.25, 0.09), k=0.03)


def scroll(f):
    """The riddle: a scroll half unrolled on the floor, with a line of glyphs."""
    L = Local(V(4.6, -7.6, 0.6), rot_matrix(0, 0, 24))
    t = config.fdm_pick(0.34, 0.5)

    def sheet(X, Y, Z):
        x, y, z = local(L, *np.broadcast_arrays(X, Y, Z))
        m = 0.12 + 0.1 * np.sin(x * 1.3 + 0.5) + 0.05 * x * 0.2
        edge = np.abs(y) - 1.75 + 0.1 * np.sin(4 * x) * np.sin(1.7 * x)
        d = smax((np.abs(z - m) - t) * 0.9, np.maximum(edge, np.abs(x) - 3.2), 0.1)
        for gx, k in ((-1.7, 0), (-0.6, 1), (0.5, 2), (1.6, 3)):  # eye, crook, star, wave
            p, q = x - gx, y
            if k == 0:
                g = np.minimum(np.abs(np.hypot(p, q * 1.7) - 0.5), np.hypot(p, q) - 0.05)
            elif k == 1:
                g = np.minimum(np.maximum(np.abs(p + 0.25), np.abs(q + 0.2) - 0.7), np.abs(np.hypot(p, q - 0.5) - 0.27))
            elif k == 2:
                g = np.minimum(np.minimum(np.abs(p), np.abs(q)), np.abs(p - q) * 0.7) + np.clip(np.hypot(p, q) - 0.6, 0, 9)
            else:
                g = np.abs(p - 0.25 * np.sin(q * 6)) + np.clip(np.abs(q) - 0.75, 0, 9)
            d = np.maximum(d, -np.maximum(g - config.fdm_pick(0.1, 0.15), m + t - 0.16 - z))
        return d
    f.add(Func(sheet, L.c - 4.2, L.c + 4.2), k=0.0)
    for x, r in ((-3.1, 0.72), (3.0, 0.95)):
        f.add(Disc(L.p((x, -1.85, r - 0.35)), L.p((x, 1.85, r - 0.35)), r, ease=0.12), k=0.06)
        for s in (-1, 1):
            f.add(L.cone((x, s * 1.8, r - 0.35), (x, s * 2.35, r - 0.35), config.fdm_pick(0.4, 0.55)), k=0.05)


def candle(f):
    c = V(8.2, 0.4, 0)
    f.add(Disc(c - UP * 0.3, c + UP * 0.95, 1.75, 1.55), k=0.05)
    f.add(Torus(c + UP * 0.95, UP, 1.45, config.fdm_pick(0.32, 0.45)), k=0.05)
    f.add(Torus(c + D(1.75, 0.4, 0.95), D(0.2, 1, 0), 0.6, config.fdm_pick(0.34, 0.5)), k=0.05)
    f.add(Disc(c + UP * 0.8, c + UP * 4.7, 0.98, 0.9, ease=0.3), k=0.08)
    rng = np.random.default_rng(3)
    for i in range(config.fdm_pick(7, 4)):  # runs of wax
        a = 2 * math.pi * (i + rng.uniform(-0.2, 0.2)) / config.fdm_pick(7, 4)
        o = D(math.cos(a), math.sin(a), 0) * 0.88
        z = rng.uniform(1.2, 3.4)
        f.add(Cone(c + o + UP * 4.5, c + o * 1.05 + UP * z, config.fdm_pick(0.25, 0.42), config.fdm_pick(0.36, 0.5)), k=0.1)
    f.add(Tube([c + UP * 4.5, c + UP * 5.3, c + UP * 6.1 + D(0.05, 0, 0), c + UP * 7.1 + D(0.25, 0, 0)], [0.45, 0.72, 0.55, config.fdm_pick(0.2, 0.46)]), k=0.08)


def floor(f, R_top):
    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[..., :1], Y[..., :1]
        t = heightfield("flagstone", x, y, 24) * np.clip((R_top - 0.2 - np.hypot(x, y)) / 0.9, 0, 1)
        return np.maximum(0.7 * (Z - H - t), np.hypot(x, y) - R_top - 1)
    f.add(Func(fn, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 1.2)))


# ------------------------------------------------------------------ sphinx
def paw(f, c, fwd, up=UP, s=1.0):
    """Round kitten paw with four toes."""
    fw = _n(fwd)
    up = _n(np.asarray(up) - fw * (np.asarray(up) @ fw))
    L = Local(c, np.stack([np.cross(fw, up), fw, up], 1), s)
    f.add(L.ell((0, 0.1, 0), (0.88, 1.05, 0.68)), k=0.2)
    for i in range(4):
        x = (-0.62, -0.22, 0.22, 0.62)[i]
        f.add(L.ell((x, 0.85 - 0.25 * abs(x), -0.08), (0.31, 0.5, 0.44)), k=0.06)
    if not config.FDM:
        for x in (-0.42, 0.0, 0.42):
            f.sub(L.cone((x, 1.45, -0.2), (x, 0.75, 0.42), 0.07), k=0.05)


PAW = GLOBE + _n(D(0.62, 0.3, 0.72)) * (GR + 0.95)


def body(f):
    z = lambda x, y, h: V(x, y, Z0 + h)  # noqa: E731
    f.add(Union([Ellipsoid(z(0, 2.1, 2.25), (2.55, 2.6, 2.4)), Ellipsoid(z(0, 0.6, 4.4), (2.0, 2.0, 2.5), rot_matrix(24, 0, 0)),
                 Ellipsoid(z(0, -0.55, 5.9), (2.0, 1.85, 2.2)), Cone(z(0, -0.5, 7.0), z(-0.1, -1.2, 8.9), 1.55, 1.4)], 0.9), k=0.05)
    for sx in (-1, 1):
        f.add(Ellipsoid(z(sx * 2.15, 1.2, 1.9), (1.15, 2.2, 1.85), rot_matrix(-14, 0, 0)), k=0.35)  # thigh
        f.add(Ellipsoid(z(sx * 2.35, -0.4, 0.55), (0.8, 1.7, 0.62)), k=0.3)
        paw(f, z(sx * 2.45, -1.7, 0.58), D(sx * 0.15, -1, 0), s=0.95)
    f.add(Union([Cone(z(1.25, -1.0, 5.2), z(1.35, -1.6, 3.0), 1.15, 0.85), Cone(z(1.35, -1.6, 3.0), z(1.05, -2.2, 0.9), 0.85, 0.72)], 0.3), k=0.4)
    paw(f, z(1.05, -2.55, 0.6), D(-0.05, -1, 0))
    # the curious paw
    el = z(-2.55, -2.3, 4.6)
    f.add(Union([Cone(z(-1.35, -1.1, 5.4), el, 1.15, 0.9), Cone(el, PAW + D(0.25, 0.4, 0.15), 0.88, 0.72)], 0.3), k=0.4)
    # tail down behind the books and up into a tuft
    P = spline([z(0, 4.0, 1.2), z(0.4, 5.7, 0.7), V(1.3, 6.6, 4.4), V(3.2, 7.4, 2.2), V(5.9, 7.2, 1.9), V(7.7, 5.9, 3.6), V(7.9, 5.0, 6.0)], 8)
    f.add(Tube(P, np.linspace(0.82, 0.58, len(P))), k=0.3)
    f.add(Ellipsoid(P[-1] + UP * 0.7, (0.8, 0.8, 1.3)), k=0.35)
    fur_region_pass(f, [(z(0, 2.4, 2.0), z(0, -0.5, 7.5), 3.6), (P[-1], P[-1] + UP * 1.6, 1.6)], (0.05, 0.35, -1), 33, cell=0.5, stretch=3.5, amp=config.fdm_pick(0.15, 0.1), quiet=[(z(0, -3, 0.4), z(0, -2, 0.4), 3.0)])
    n = config.fdm_pick(6, 4)
    for i in range(n):  # tuft: locks twisting together into one curved point, like a flame
        q = []
        for t, rad, h in ((0, 0.45, 0.0), (0.3, 0.85, 1.0), (0.65, 0.6, 2.2), (1.0, 0.1, 3.7)):
            a = 2 * math.pi * i / n + 1.1 * t
            q.append(P[-1] + D(math.cos(a) * rad - 0.9 * t * t, math.sin(a) * rad, h))
        f.add(Tube(spline(q, 5), np.linspace(0.6, config.fdm_pick(0.32, 0.5), 16)), k=0.12)
    # chest ruff: locks falling from the collar
    rng = np.random.default_rng(7)
    for row, (h, L, m) in enumerate(((5.9, 1.9, 7), (6.7, 1.7, 6))):
        for i in range(m if not config.FDM else m - 3):
            a = (i / ((m if not config.FDM else m - 3) - 1) - 0.5) * 1.9
            d = D(math.sin(a), -math.cos(a), 0)
            q = f.surface_point(z(0, -0.5, h), d, t_max=4)
            if q is None:
                continue
            q = q - d * 0.25
            f.add(Tube(spline([q, q + d * 0.4 - UP * L * 0.5, q + d * 0.12 - UP * L * rng.uniform(0.9, 1.1)], 4), np.linspace(0.58, config.fdm_pick(0.22, 0.5), 9)), k=0.12)


def head(f):
    global CROWN
    L, fd = HD, config.FDM
    f.add(Union([L.ell((0, 0.05, 0.1), (1.85, 1.75, 1.6)), L.ell((0, -0.55, -0.45), (1.5, 1.35, 1.05))], 0.5), k=0.3)
    for sx in (-1, 1):  # cheek ruffs
        for i, (y, h, ln) in enumerate(((-0.55, -0.35, 1.25), (-0.15, -0.8, 1.3), (-0.6, -1.0, 1.0))[:config.fdm_pick(3, 2)]):
            a = L.p((sx * 1.2, y, h))
            b = L.p((sx * (1.25 + ln), y + 0.45, h - 0.55))
            f.add(Tube(spline([a, (a + b) / 2 + UP * 0.1, b], 4), np.linspace(0.75, config.fdm_pick(0.22, 0.5), 9)), k=0.15)
    f.add(L.ell((0, -1.35, -0.62), (0.72, 0.72, 0.5)), k=0.3)  # muzzle
    for sx in (-1, 1):
        f.add(L.ell((sx * 0.34, -1.8, -0.68), (0.4, 0.36, 0.33)), k=0.1)
        # eye: a large almond ball with a slit
        f.sub(L.ell((sx * 0.82, -1.72, 0.2), (0.6, 0.4, 0.55), rot_matrix(0, sx * 14, 0)), k=0.12)
        f.add(L.ell((sx * 0.8, -1.3, 0.2), (0.52, 0.36, 0.48), rot_matrix(0, sx * 14, 0)), k=0.03)
        q = L.p((sx * 0.8, -0.9, 0.2))
        p = f.surface_point(q, L.R @ D(sx * 0.18, -1, 0.0), t_max=2.5)
        if p is not None:
            w = L.R @ D(0, 0, 1)
            f.sub(Cone(p - w * 0.28, p + w * 0.28, config.fdm_pick(0.15, 0.2)), k=0.03)
        if not fd:
            f.add(Tube([L.p((sx * (0.8 - 0.6 * math.cos(a)), -1.5 + 0.22 * abs(math.cos(a)) * (1 if math.cos(a) < 0 else -0.6), 0.2 + 0.52 * math.sin(a) + 0.12 * -math.cos(a))) for a in np.radians(np.linspace(10, 170, 9))], [0.17] * 9), k=0.06)
        # ear: a broad flat blade, hollowed in front
        b, t = L.p((sx * 1.05, 0.05, 1.05)), L.p((sx * 2.05, 0.1, 3.45))
        n = _n(L.R @ D(sx * 0.35, -1, 0.1))
        side = np.cross(n, _n(t - b))
        f.add(FlatCone(b, t, 1.2, config.fdm_pick(0.3, 0.52), config.fdm_pick(0.85, 1.15), side, rr=0.3), k=0.2)
        c = b + (t - b) * 0.12 + n * 0.62
        f.sub(Union([Cone(c, b + (t - b) * 0.72 + n * 0.55, 0.62, 0.22), Cone(c + side * 0.28, b + (t - b) * 0.5 + n * 0.6 + side * 0.12, 0.42, 0.25)], 0.2), k=0.08)
        if not fd:
            for i in range(2):
                f.add(Cone(b + n * 0.2 - side * sx * (0.35 - 0.3 * i), b + (t - b) * 0.42 + n * 0.32 - side * sx * (0.2 - 0.25 * i), 0.26, 0.14), k=0.05)
    f.add(L.ell((0, -2.05, -0.38), (0.3, 0.22, 0.2)), k=0.05)  # nose
    f.add(L.cone((0, -1.45, 0.25), (0, -1.9, -0.25), 0.36, 0.28), k=0.2)
    if not fd:
        f.sub(Tube([L.p((-0.5, -2.05, -0.88)), L.p((-0.22, -2.2, -0.96)), L.p((0, -2.2, -0.78)), L.p((0.22, -2.2, -0.96)), L.p((0.5, -2.05, -0.88))], [0.09] * 5), k=0.04)
        f.sub(L.cone((0, -2.25, -0.55), (0, -2.22, -0.8), 0.07), k=0.03)
    f.add(L.ell((0, -1.62, -1.1), (0.42, 0.36, 0.26)), k=0.12)  # chin
    # circlet with a star over the brow
    A = np.linspace(-1.3, 1.3, 15)
    P = []
    for a in A:
        p = f.surface_point(L.p((0, 0.2, 0.5)), L.R @ D(math.sin(a), -math.cos(a), 0.55 + 0.1 * math.cos(a)), t_max=3.2)
        if p is not None and np.linalg.norm(p - L.p((0, 0, 0.6))) < 2.7:
            P.append(p)
    f.add(Tube(P, [config.fdm_pick(0.3, 0.45)] * len(P)), k=0.05)
    o = L.p((0, 0.2, 0.5))
    d = _n(L.R @ D(0, -1, 0.68))
    p = f.surface_point(o, d, t_max=3.5)
    u, v, w = frame(d, L.R[:, 2])
    f.add(Sphere(p, 0.55), k=0.05)
    if fd:  # a plain round gem: rays would print as a cross
        f.add(Sphere(p + w * 0.05, 0.8), k=0.05)
    for i in range(config.fdm_pick(8, 0)):
        a = 2 * math.pi * i / 8 + math.pi / 2
        r = 1.15 if i % 2 == 0 else 0.8
        f.add(Cone(p + w * 0.05, p + w * 0.05 + (math.cos(a) * u + math.sin(a) * v) * r, 0.42, 0.2), k=0.04)
    CROWN = float(L.p((2.05, 0.1, 3.7))[2] - H)


def collar(f):
    """Broad collar: rows of beads round the neck and a drop on the chest."""
    c = V(-0.05, -0.85, Z0 + 7.45)
    n = _n(D(0, -0.38, 1))
    u, v, _ = frame(n)
    fd = config.FDM
    for j, (dz, r) in enumerate(((0.45, 0.4), (-0.2, 0.42), (-0.9, 0.46))):
        P = []
        for a in np.linspace(0, 2 * math.pi, 41)[:-1]:
            p = f.surface_point(c + n * dz, math.cos(a) * u + math.sin(a) * v, t_max=3.4)
            P.append(p if p is not None else c + n * dz + (math.cos(a) * u + math.sin(a) * v) * 1.9)
        P.append(P[0])
        f.add(Tube(P, [config.fdm_pick(r * 0.8, 0.5)] * len(P)), k=0.06)
        if not fd:
            for p in P[::2] if j != 1 else P[1::2]:
                f.add(Sphere(p + (p - c) / np.linalg.norm(p - c) * 0.12, r * 0.95), k=0.03)
    p = f.surface_point(c - n * 1.5, D(0.0, -1, 0.0), t_max=4)
    f.add(Union([Sphere(p - UP * 0.35, 0.72), Cone(p - UP * 0.2, p + UP * 0.8, 0.6, 0.35)], 0.15), k=0.05)
    f.add(Torus(p - UP * 0.35 + D(0, -0.25, 0), D(0, 1, 0), 0.72, config.fdm_pick(0.25, 0.32)), k=0.04)


def wing(f, sx):
    """Half-raised wing: long primaries fanned from the wrist, secondaries along the forearm, two rows of coverts."""
    fd = config.FDM
    m = D(sx, 1, 1)
    p = lambda x, y, z: V(x, y, Z0 + z) * m  # noqa: E731
    S, E, W = p(1.3, 0.7, 6.4), p(3.3, 2.6, 7.6), p(4.6, 3.1, 10.6)
    T = p(5.6, 3.6, 12.6)
    N = _n(np.cross(T - S, D(sx, 0.35, -0.4)))  # wing plane; made to face forward
    N = N if N[1] < 0 else -N
    f.add(Union([Cone(S, E, 1.25, 0.9), Cone(E, W, 0.9, 0.75), Cone(W, T, 0.75, 0.55)], 0.4), k=0.4)
    th = config.fdm_pick(0.33, 0.5)
    arm = lambda t: E + (W - E) * (t / 0.55) if t < 0.55 else W + (T - W) * ((t - 0.55) / 0.45)  # noqa: E731
    n = config.fdm_pick(12, 8)
    for i in range(n):  # flight feathers: the innermost point down and out, the outermost up
        t = i / (n - 1)
        a = math.radians(-58 + 128 * t ** 0.9)
        d = _n(D(sx * math.cos(a) * 0.93, 0.32 * math.cos(a) + 0.1, math.sin(a)))
        ln = 4.0 + 3.0 * math.sin(math.pi * min(1, 0.18 + 0.62 * t))
        b = arm(t) - d * 0.3
        w = config.fdm_pick(0.92, 1.25)
        side = np.cross(N, d)
        off = N * (0.09 if i % 2 else -0.09) * config.fdm_pick(1.6, 1)
        f.add(feather(b + off, b + d * ln + off, w, side, th, sag=0.25, nrm=N, tip=0.42), k=0.03)
        if not fd:
            q = [b + off + d * ln * s + N * (0.25 * 4 * s * (1 - s)) for s in (0.1, 0.35, 0.6, 0.85)]
            for g in (1, -1):
                f.add(Tube([x + N * g * th * 1.25 for x in q], [0.17, 0.16, 0.14, 0.1]), k=0.06)
    for row, (ln, m2, o) in enumerate(((2.9, config.fdm_pick(10, 6), 0.45), (1.75, config.fdm_pick(9, 5), 0.72))):  # coverts, both faces
        for i in range(m2):
            t = (i + 0.4 * row) / (m2 - 0.4)
            a = math.radians(-55 + 122 * t ** 0.9)
            d = _n(D(sx * math.cos(a) * 0.93, 0.32 * math.cos(a) + 0.1, math.sin(a)))
            b = arm(min(t, 1)) - d * 0.25
            for g in (1, -1):
                f.add(feather(b + N * g * o, b + d * ln + N * g * (o - 0.22), config.fdm_pick(0.72, 0.95), np.cross(N, d), config.fdm_pick(0.34, 0.45), tip=0.5), k=0.06)


def build(seed=1079):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 27.0), config.vox(0.125))
    floor(f, R_top)
    book(f, V(0.3, 1.0, 1.35), 7, 10.2, 8.6, 2.5, 1)
    book(f, V(0.0, 0.9, 3.55), -13, 9.2, 7.9, 2.1, 2)
    book(f, V(0.1, 0.7, 5.45), 4, 8.2, 7.6, 1.9, 3)
    armillary(f)
    scroll(f)
    candle(f)
    body(f)
    for sx in (-1, 1):
        wing(f, sx)
    head(f)
    collar(f)
    paw(f, PAW, _n(D(-0.75, -0.6, -0.1)), up=_n(PAW - GLOBE), s=0.95)
    f.d -= config.fdm_pick(0.0, 0.03)
    return finish(f, META["diam"])


def measure_height(m):
    """Tip of the ear above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sphinx_of_wonder.py",
#  "items": [
#   {"id": "detail:sphinx_of_wonder", "name": "Sphinx of Wonder", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 20.6, "preview": "dnd-minis/previews/detail/sphinx_of_wonder.jpg", "hp": 24, "armor_class": 13, "challenge": 1.0, "stat_block": "Sphinx of Wonder (SRD 5.2)", "engraved": "HP 24",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "damage": ["radiant", "slashing"],
#     "environment": ["desert", "laboratory", "ruins"],
#     "features": ["feathered wings", "large ears", "star circlet", "tufted tail"],
#     "gear": ["armillary sphere", "beaded collar", "books", "candle", "circlet", "scroll"],
#     "pose": ["sitting on a stack of books, head cocked, one paw on an armillary sphere, wings half raised"],
#     "race": ["sphinx of wonder"],
#     "resistance": ["necrotic", "psychic", "radiant"],
#     "role": ["guardian of lore"],
#     "weapons": ["claws"]}}
#  ]}
# ///

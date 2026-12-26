"""Goblin Minion (#1059), Small, 25 mm base: the least of the warband, wearing a saucepan and very sure of itself.

- Pose: left foot planted on a dead knight's great helm, right leg trailing, dagger raised for an overhand stab, a pot lid
  thrust out in front, screaming.
- Head: big for the body, one ragged and one whole long ear, hooked nose, gaping mouth with crooked teeth and a tongue. The
  dented saucepan has slipped to one side; its handle sticks out behind.
- Dress: a hide jerkin cut from someone else's coat, rope belt, loincloth, ankle wraps, a finger-bone necklace.
- Base: churned mud with the great helm, the knight's sword driven into it, a snapped arrow and toadstools.

SRD 5.2 stat block: Goblin Minion, HP 7. Conventions: millimetres, Z up above the base top, it faces -Y, x > 0 is its left.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix
from detailed.beacon_keeper import _cyl, _ring
from detailed.canine import _n
from detailed.figkit import V, basis, finish, grip, ground
from detailed.loft import Loft, cord, muscle

META = {"name": "Goblin Minion", "diam": 25.0, "size": "S", "height": 19.0, "color": (122, 138, 92)}
TAGS = {"category": "monster", "race": "goblin", "creature_type": "humanoid", "role": "minion",
        "weapons": ["dagger"], "gear": ["pot lid shield", "saucepan helmet", "rope belt", "pouch"], "armor": "hide",
        "features": ["pointed ears", "hooked nose", "open mouth", "crooked teeth", "bone necklace", "great helm", "knight's sword", "toadstools"],
        "pose": "one foot on a fallen knight's helm, dagger raised, screaming"}
INFO = {}


def _ear(f, K, x, torn):
    """Long ear: a cupped leaf with a rolled rim."""
    fp = config.fdm_pick
    b, m, t = K.p((x * 2.0, 0.4, 0.1)), K.p((x * 4.2, 1.1, 0.9)), K.p((x * 6.6, 2.3, 1.7 if not torn else 0.7))
    up = K.R @ V(0, 0.15, 1)
    th = fp(0.42, 0.52)
    leaf = [(*b, th * 1.3, 0.9, 0.9), (*(b * 0.6 + m * 0.4), th * 1.1, 1.3, 1.35), (*m, th, 1.05, 1.1), (*(m * 0.45 + t * 0.55), th, 0.7, 0.65), (*t, th * 0.85, fp(0.3, 0.5), fp(0.3, 0.5))]
    f.add(Loft(leaf, up, n=16, blade=True), k=0.2)
    fw = K.R @ _n(V(x * 0.25, -1, 0.1))
    f.sub(Loft([(*(np.array(r[:3]) + fw * (fp(0.62, 0.8) + 0.1 * (i == 0))), 0.42, r[4] * 0.55, r[5] * 0.5) for i, r in enumerate(leaf[:-1])], up, n=12), k=0.12)
    if torn:
        for q, r in fp(((0.5, 0.5), (0.78, 0.36)), ((0.5, 0.5),)):
            p = b + (t - b) * q
            f.sub(Sphere(p + up * (1.35 - 0.9 * q + 0.15), r), k=0.08)


def _head(f, K):
    fp = config.fdm_pick
    E, C = K.ell, K.cone
    f.add(E((0, 0.3, 0.6), (2.45, 2.5, 2.2)), k=0.3)
    f.add(E((0, -0.9, -0.4), (2.0, 1.6, 1.1)), k=0.4)
    f.add(E((0, -0.75, -2.15), (1.55, 1.5, 0.75), rot_matrix(16, 0, 0)), k=0.35)          # dropped jaw
    f.add(E((0, -2.0, -2.6), (0.75, 0.6, 0.5)), k=0.25)
    for x in (-1, 1):
        f.add(C((x * 1.6, 0.1, -0.6), (x * 1.25, -0.6, -2.0), 0.75, 0.6), k=0.3)
        f.add(E((x * 1.5, -1.35, -0.25), (0.75, 0.65, 0.5)), k=0.2)
    f.sub(E((0, -1.9, -1.45), (1.2, 1.5, 0.68)), k=0.12)                                 # mouth
    f.add(E((0, -1.3, -1.95), (0.65, 1.3, 0.3), rot_matrix(8, 0, 0)), k=0.1)              # tongue
    lip = [K.p((1.35 * math.cos(a), -1.35 - 1.05 * abs(math.sin(a)) ** 0.8, -1.4 + 0.78 * math.sin(a))) for a in np.linspace(0, 2 * math.pi, 15)]
    f.add(cord(lip, [0.24 * K.s] * len(lip)), k=0.1)
    r = fp(0.26, 0.44)
    for x, z0, z1 in (((-0.75, -0.85, -1.4), (0.1, -0.72, -1.12), (0.8, -0.8, -1.5)) if not config.FDM else ((-0.75, -0.8, -1.35), (0.75, -0.8, -1.35))):
        f.add(C((x, -2.1, z0), (x * 1.05, -2.2, z1), r * 1.2, r * 0.75), k=0.04)
    for x, z1 in (((-0.6, -1.4), (0.05, -1.75), (0.65, -1.25)) if not config.FDM else ((-0.55, -1.45),)):
        f.add(C((x, -2.15, -2.1), (x * 1.1, -2.35, z1), r * 1.2, r * 0.75), k=0.04)
    for x in (-1, 1):                                                                   # eyes under an angry brow
        f.sub(E((x * 0.95, -2.2, 0.35), (0.7, 0.55, 0.5)), k=0.15)
        f.add(K.sphere((x * 0.92, -1.75, 0.35), 0.58), k=0.02)
        if not config.FDM:
            f.sub(K.sphere((x * 0.86, -2.36, 0.32), 0.15), k=0.03)
        f.add(cord([K.p(p) for p in ((x * 0.25, -2.35, 0.55), (x * 0.95, -2.35, 0.95), (x * 1.75, -1.65, 1.2))], V(0.36, 0.38, 0.26) * K.s), k=0.1)
        f.add(cord([K.p(p) for p in ((x * 0.45, -2.15, -0.05), (x * 1.0, -2.15, -0.2), (x * 1.5, -1.75, 0.05))], V(0.15, 0.2, 0.15) * K.s), k=0.08)
    f.add(Loft([(*K.p((0, -2.0, 0.6)), 0.42, 0.4, 0.4), (*K.p((0, -2.85, 0.25)), 0.45, 0.42, 0.42), (*K.p((0, -3.6, -0.35)), 0.46, 0.44, 0.44), (*K.p((0.05, -3.75, -1.0)), fp(0.28, 0.45), fp(0.28, 0.45), fp(0.28, 0.45))], K.R @ V(0, 0, 1), n=12, cap=1.0), k=0.15)
    for x in (-1, 1):
        f.add(E((x * 0.45, -2.6, -0.25), (0.34, 0.45, 0.3)), k=0.1)
    f.add(K.sphere((0.42, -3.0, 0.35), 0.24), k=0.06)                                     # wart
    _ear(f, K, 1, False)
    _ear(f, K, -1, True)


def _pan(f, K):
    """Saucepan worn upside down: rim, rivets, a dent and the handle out behind."""
    fp = config.fdm_pick
    M = Local(K.p((0.1, 0.35, 1.25)), K.R @ rot_matrix(-9, 13, 0), K.s)
    f.add(_cyl(M, 0, 2.9, 2.85, 2.6, rnd=0.35), k=0.03)
    f.add(_ring(M, 0.1, 2.85, 0.36), k=0.05)
    f.sub(M.ell((1.5, -2.3, 2.2), (0.9, 0.75, 0.8)), k=0.3)
    f.sub(M.ell((-0.6, 0.2, 3.25), (1.1, 1.0, 0.5)), k=0.3)
    f.add(Loft([(*M.p((0.7, 2.4, 1.1)), 0.7, 0.4, 0.4), (*M.p((1.1, 4.2, 1.5)), 0.5, 0.4, 0.4), (*M.p((1.5, 6.4, 2.3)), 0.72, 0.42, 0.42)], M.R @ V(0, 0, 1), n=12), k=0.08)
    if not config.FDM:
        f.sub(Cone(M.p((1.42, 5.9, 0.8)), M.p((1.42, 5.9, 3.6)), 0.3), k=0.03)
    for x in (0.2, 1.2):
        f.add(M.sphere((x, 2.75, 1.15), 0.3), k=0.04)
    INFO["top"] = float(M.p((0, 0, 2.9))[2])


def _foot(f, an, yaw, z):
    """Bare foot with four clawed toes, sole at height z."""
    S = Local(V(an[0], an[1], z), rot_matrix(0, 0, yaw))
    f.add(S.ell((0, 0.35, 0.5), (0.65, 0.8, 0.6)), k=0.3)
    f.add(S.ell((0, -0.9, 0.5), (0.95, 1.3, 0.5)), k=0.35)
    n = config.fdm_pick(4, 3)
    for i in range(n):
        u = (i - (n - 1) / 2) / ((n - 1) / 2)
        a, r = S.p((0.68 * u, -1.6, 0.5)), config.fdm_pick(0.34, 0.5)
        b = S.p((1.05 * u, -2.55 + 0.25 * abs(u), 0.42))
        f.add(cord([a, (a + b) / 2 + V(0, 0, 0.2), b], [r, r * 1.08, r]), k=0.1)
        f.add(Cone(b, S.p((1.15 * u, -3.1 + 0.25 * abs(u), 0.2)), r * 0.75, config.fdm_pick(0.2, 0.42)), k=0.04)


def _helm(f, K):
    """Great helm lying in the mud: flat top, brow band, cross over the face, eye slits and breaths."""
    fp = config.fdm_pick
    f.add(_cyl(K, -0.8, 4.0, 2.75, 2.45, rnd=0.3), k=0.03)
    f.add(_ring(K, 2.7, 2.55, 0.32), k=0.05)
    f.add(K.box((0, -2.62, 1.6), (0.42, 0.3, 2.3), 0.12), k=0.05)
    for x in (-1, 1):
        a = x * 0.5
        f.sub(K.box((2.6 * math.sin(a), -2.6 * math.cos(a), 2.05), (0.72, 0.5, 0.2), 0.08, rot_matrix(0, 0, math.degrees(a))), k=0.03)
        for i in range(3):
            for j in range(2):
                q = x * (0.38 + 0.27 * i)
                if not config.FDM:
                    f.sub(K.sphere((2.72 * math.sin(q), -2.72 * math.cos(q), 0.45 + 0.6 * j), 0.17), k=0.02)
    for i in range(10):
        q = 2 * math.pi * i / 10 + 0.3
        f.add(K.sphere((2.55 * math.cos(q), 2.55 * math.sin(q), 3.35), fp(0.24, 0.34)), k=0.03)


def _lid(f, c, nrm):
    """Pot lid carried by its strap: turned rings, a knob and a bite out of the edge."""
    M = Local(c, basis(nrm))
    f.add(_cyl(M, -0.35, 0.35, 3.3, rnd=0.2), k=0.03)
    f.add(M.ell((0, 0, 0.2), (2.7, 2.7, 0.75)), k=0.1)
    f.add(_ring(M, 0.05, 3.25, 0.45), k=0.05)
    f.add(_ring(M, 0.62, 1.7, 0.24), k=0.08)
    f.add(M.cone((0, 0, 0.6), (0, 0, 1.4), 0.5, 0.5), k=0.12)
    f.add(M.ell((0, 0, 1.7), (0.95, 0.95, 0.5)), k=0.06)
    f.sub(M.sphere((2.9, 2.2, 0.0), 0.85), k=0.1)
    for a, b in (((-2.3, 0.4), (-1.0, 1.7)), ((-0.8, -2.5), (0.9, -2.0))):                 # sword cuts
        if not config.FDM:
            f.sub(Cone(M.p((*a, 0.85)), M.p((*b, 0.95)), 0.2), k=0.05)


def _dagger(f, g, d, up):
    fp = config.fdm_pick
    f.add(Cone(g - d * 1.7, g + d * 1.7, 0.46), k=0.04)
    f.add(Sphere(g - d * 2.0, 0.72), k=0.05)
    e = g + d * 1.9
    M = Local(e, basis(d, up))
    f.add(cord([M.p((0, -1.6, 0.35)), M.p((0, 0, 0)), M.p((0, 1.6, 0.35))], [0.42, 0.52, 0.42]), k=0.05)
    f.add(Loft([(*M.p((0, 0, 0)), 0.42, 0.85, 0.85), (*M.p((0, 0, 1.6)), 0.42, 0.95, 0.9), (*M.p((0, 0, 3.4)), 0.4, 0.8, 0.75), (*M.p((0, 0.1, 5.4)), fp(0.32, 0.45), fp(0.3, 0.45), fp(0.3, 0.45))], M.R[:, 1], n=14, cap=1.0), k=0.03)
    f.add(M.cone((0, 0, 0.2), (0, 0.05, 4.2), fp(0.46, 0.55), 0.36), k=0.06)
    f.sub(M.sphere((0, 1.05, 2.5), 0.34), k=0.04)


def build(seed=1059):
    INFO.clear()
    fp = config.fdm_pick
    R_b, _H, R_top = base_dims(META["diam"])
    f = Field((-R_b, -R_b, -0.6), (R_b, R_b, 25.0), config.vox(0.088))
    # ---- legs
    hz = 4.0
    for hp, kn, an, yaw, z, sx in ((V(1.3, 0.2, 7.4), V(3.4, -4.2, 8.4), V(2.7, -3.6, 5.2), 6, hz - 0.05, 1), (V(-1.3, 1.0, 7.2), V(-3.4, 0.4, 4.7), V(-4.4, 3.6, 1.6), -38, 0.3, -1)):
        f.add(Loft([(*hp, 1.35, 1.35, 1.35), (*(hp * 0.55 + kn * 0.45), 1.2, 1.25, 1.25), (*kn, 0.88, 0.88, 0.88)], None, n=12, cap=1.0), k=0.35)
        ax = _n(an - kn)
        bk = _n(_n(hp - kn) - ax * float(_n(hp - kn) @ ax))
        f.add(Cone(kn, an, 0.85, 0.6), k=0.15)
        f.add(muscle(kn + ax * 0.2 + bk * 0.35, kn + ax * 2.4 + bk * 0.2, 0.75, 0.8, k0=0.6), k=0.3)
        f.add(Sphere(kn - bk * 0.45, 0.62), k=0.2)
        for j in range(3):                                                              # ankle wraps
            f.add(_ring(Local(an - ax * (0.35 + 0.55 * j), basis(ax + V(0.12 * (-1) ** j, 0.1, 0))), 0, 0.68 + 0.05 * j, fp(0.27, 0.34)), k=0.05)
        _foot(f, an, yaw, z)
    # ---- trunk: pot belly, ribs, hunched back
    f.add(Loft([(0, 0.8, 6.2, 1.7, 1.4, 1.4), (0, 0.4, 7.8, 2.0, 1.9, 1.6), (0, -0.1, 9.6, 1.95, 1.7, 1.6), (0, -0.5, 11.4, 2.3, 1.6, 1.9), (0, -0.9, 12.9, 1.6, 1.2, 1.5)], V(0, -1, 0), n=20), k=0.2)
    for i in range(5):                                                                  # backbone
        f.add(Sphere(V(0, 2.05 - 0.28 * i, 7.8 + 1.0 * i), 0.36), k=0.15)
    jz = 10.2                                                                           # hide jerkin over the chest, ragged hem
    ns = Noise3(1.1, seed)

    def jerkin(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        cy = np.interp(Z, (8, 9.6, 11.4, 12.9), (0.4, -0.1, -0.5, -0.8))
        w = np.interp(Z, (8, 9.6, 11.4, 12.3, 13.2), (2.35, 2.4, 2.75, 2.5, 1.7))
        a = np.arctan2(Y - cy, X)
        q = (np.hypot(X / w, (Y - cy) / (w * 0.84)) - 1) * w * 0.84 - 0.1 * ns(X, Y, Z)
        hem = 9.0 + 0.45 * np.sin(5 * a) + 0.3 * np.sin(9 * a + 1)
        gap = 0.42 - np.abs(X + 0.12 * (Z - jz)) - np.clip(Y + 1.0, 0, 9)                 # open down the front
        return np.maximum(np.maximum(q, hem - Z), np.maximum(gap, Z - 13.0)) * 0.85
    f.add(Func(jerkin, (-3.1, -3.4, 8.0), (3.1, 2.6, 13.2)), k=0.06)
    for i in range(3):                                                                  # lacing across the opening
        z = 10.0 + 0.95 * i
        p, q = f.surface_point(V(-0.75, -0.3, z), V(0, -1, 0), t_max=5), f.surface_point(V(0.75, -0.3, z + 0.4), V(0, -1, 0), t_max=5)
        if p is not None and q is not None:
            f.add(cord([p, (p + q) / 2 + V(0, -0.1, 0), q], [fp(0.25, 0.42)] * 3), k=0.05)
    # ---- rope belt, loincloth, pouch
    B = Local(V(0, 0.5, 7.6), rot_matrix(-6, 0, 0))
    f.add(_ring(B, 0, 2.2, 0.5, twist=10, amp=fp(0.1, 0.0)), k=0.06)
    f.add(B.sphere((0.9, -2.1, 0), 0.62), k=0.1)
    f.add(cord([B.p((0.9, -2.2, -0.2)), B.p((1.15, -2.35, -1.5)), B.p((1.0, -2.2, -2.4))], [0.42, 0.42, 0.5]), k=0.08)
    for s, L in ((-1, 3.7), (1, 3.4)):
        y = 0.5 + s * 1.75
        w = fp(0.0, 0.12)
        rows = [(0, y, 7.6, 0.55 + w, 1.35, 1.35), (0, y + s * 0.45, 7.6 - L * 0.5, 0.5 + w, 1.45, 1.45), (0.25, y + s * 0.4, 7.6 - L, 0.42 + w, 1.0, 1.25)]
        f.add(Loft(rows, V(1, 0, 0), n=12, blade=True), k=0.1)
        for x in fp((-0.6, 0.5), ()):
            f.sub(Cone(V(x, y + s * 0.75, 6.8), V(x * 1.3, y + s * 1.05, 7.6 - L), 0.16, 0.24), k=0.12)
    f.add(Ellipsoid(V(-2.35, 0.2, 6.4), (0.9, 1.0, 1.15)), k=0.1)
    f.add(Ellipsoid(V(-2.45, 0.2, 7.05), (0.95, 1.1, 0.5)), k=0.04)
    # ---- arms
    gd, dd = V(-5.6, -1.7, 17.9), _n(V(0.12, -0.78, 0.62))
    lc, ln = V(6.0, -5.2, 11.9), _n(V(0.42, -0.9, 0.08))
    gl = lc - ln * 1.55
    w1 = grip(f, gd, dd, V(-0.35, 0.6, -0.75), 0.46, 0.6, thumb=1, turn=1, nails=0.4)
    w2 = grip(f, gl, _n(np.cross(ln, (0, 0, 1))), -ln, 0.4, 0.6, thumb=1, turn=1, nails=0.0)
    f.add(cord([gl + _n(np.cross(ln, (0, 0, 1))) * s * 1.9 + ln * (1.3 if abs(s) == 1 else 0.0) for s in (-1, -0.6, 0, 0.6, 1)], [0.45] * 5), k=0.1)
    f.add(Cone(gl, lc, 0.75), k=0.1)
    for sh, el, wr in ((V(-2.1, -0.6, 12.2), V(-5.0, 0.9, 13.6), w1), (V(2.1, -0.6, 12.0), V(4.7, 0.2, 9.9), w2)):
        ax = _n(wr - el)
        f.add(Sphere(sh, 1.15), k=0.45)
        f.add(Cone(sh, el, 0.95, 0.75), k=0.25)
        f.add(muscle(sh * 0.75 + el * 0.25 + V(0, -0.15, 0.1), sh * 0.2 + el * 0.8, 0.9, 0.9, k0=0.55), k=0.25)
        f.add(Cone(el, wr, 0.75, 0.6), k=0.12)
        f.add(muscle(el + ax * 0.1, el + ax * 2.4, 0.88, 0.85, k0=0.6), k=0.25)
        f.add(Sphere(el - _n(_n(sh - el) + ax) * 0.4, 0.5), k=0.15)
    f.add(_ring(Local(w1 - _n(w1 - V(-5.0, 0.9, 13.6)) * 1.0, basis(w1 - V(-5.0, 0.9, 13.6))), 0, 0.7, 0.34), k=0.05)
    _dagger(f, gd, dd, V(0.2, 0.2, 1))
    _lid(f, lc, ln)
    # ---- head
    K = Local(V(0.15, -2.2, 15.6), rot_matrix(0, 0, 8) @ rot_matrix(-4, 5, 0), 1.0)
    f.add(Cone(V(0, -0.7, 12.4), K.p((0, 0.7, -0.9)), 1.15, 1.2), k=0.4)
    for i in range(7):                                                                  # finger-bone necklace
        a = math.radians(-62 + 124 * i / 6)
        p = f.surface_point(V(0, -0.8, 12.5 - 0.7 * math.cos(a)), V(math.sin(a), -math.cos(a), -0.15), t_max=4)
        if p is not None and not config.FDM:
            f.add(Cone(p, p + V(0.1 * math.sin(a), -0.25, -0.8), 0.3, 0.32), k=0.05)
    _head(f, K)
    _pan(f, K)
    # ---- base
    g = Field(f.lo, f.lo + (f.n - 1) * f.h, f.h)
    n1, n2 = Noise2(2.6, seed), Noise2(0.8, seed + 1)
    ground(g, R_top, lambda X, Y: 0.4 + 0.32 * n1(X, Y) + 0.12 * n2(X, Y))
    H = Local(V(2.7, -4.7, 0.2), rot_matrix(0, 0, 14))
    _helm(g, H)
    g.add(Ellipsoid(V(4.6, -3.0, 0.1), (3.0, 2.4, 0.9)), k=0.5)
    # sword standing in the mud behind
    s0, sd = V(-7.6, -4.6, 0.0), _n(V(-0.12, 0.1, 1))
    S = Local(s0, basis(sd, (0.8, 0.5, 0)))
    g.add(Loft([(*S.p((0, 0, -0.5)), 0.42, 1.0, 1.0), (*S.p((0, 0, 4.4)), 0.46, 1.1, 1.1)], S.R[:, 1], n=8, cap=0.3), k=0.05)
    g.add(S.box((0, 0, 4.9), (0.6, 2.6, 0.5), 0.2), k=0.05)
    g.add(S.cone((0, 0, 5.2), (0, 0, 8.0), 0.52, 0.5), k=0.05)
    if not config.FDM:
        for i in range(4):
            g.add(_ring(S, 5.7 + 0.55 * i, 0.5, 0.18), k=0.05)
    g.add(S.ell((0, 0, 8.5), (0.6, 0.9, 0.85)), k=0.06)
    g.add(Ellipsoid(V(-7.6, -4.6, 0.1), (2.0, 1.8, 0.8)), k=0.5)
    for x, y, h, r in ((5.6, 6.2, 3.0, 1.55), (7.5, 4.6, 2.0, 1.15), (4.0, 8.2, 1.7, 1.0), (-8.6, 4.6, 1.8, 1.1)):  # toadstools
        t = V(x + 0.3, y, h)
        g.add(Cone(V(x, y, -0.2), t, 0.62, 0.5), k=0.15)
        g.add(Func(lambda X, Y, Z, t=t, r=r: np.maximum(Ellipsoid(t, (r, r, r * 0.85))(X, Y, Z), t[2] - 0.15 - Z), t - V(r, r, 0.2), t + V(r, r, r)), k=0.08)
        for a in (0.4, 2.3, 4.4):
            q = t + V(0.62 * r * math.cos(a), 0.62 * r * math.sin(a), 0.62 * r)
            g.add(Sphere(q, fp(0.25, 0.34) * r / 1.2), k=0.05)
    g.add(Cone(V(-1.6, -9.3, 0.55), V(-6.0, -8.3, 0.75), 0.45), k=0.08)                   # snapped arrow
    for s in (-1, 1):
        g.add(Box(V(-5.4, -8.45, 0.9 + 0.35 * s), (1.0, fp(0.3, 0.45), 0.55), 0.12, rot_matrix(s * 35, 0, -13)), k=0.05)
    for x, y, r in ((0.2, 9.4, 0.9), (-3.6, 8.2, 0.6), (9.6, -1.6, 0.8), (-10.0, 0.8, 0.65), (7.6, -7.4, 0.7)):
        g.add(Ellipsoid(V(x, y, 0.35), (r, r * 0.8, r * 0.7)), k=0.15)
    f.d = np.minimum(f.d, g.d)
    return finish(f, META["diam"], INFO)


def measure_height(m):
    """Top of the saucepan above the base top (dagger excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/goblin_minion.py",
#  "items": [
#   {"id": "detail:goblin_minion", "name": "Goblin Minion", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/goblin_minion.jpg", "hp": 7, "armor_class": 12, "challenge": 0.125, "stat_block": "Goblin Minion (SRD 5.2)", "engraved": "HP 7",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["arctic", "caves", "desert", "feywild", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "sewer", "swamp", "underdark", "urban"],
#     "features": ["bone necklace", "crooked teeth", "great helm", "hooked nose", "knight's sword", "open mouth", "pointed ears", "toadstools"],
#     "gear": ["pot lid shield", "pouch", "rope belt", "saucepan helmet"],
#     "pose": ["one foot on a fallen knight's helm, dagger raised, screaming"],
#     "race": ["goblin"],
#     "role": ["minion"],
#     "weapons": ["dagger"]}}
#  ]}
# ///

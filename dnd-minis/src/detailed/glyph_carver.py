"""Glyph Carver (#1829), Medium NPC, 25 mm base: cheeks full, he blows the dust out of a finished sign, into the face of a lizard.

He kneels on one knee before an upright slab of glyph blocks, hammer stone resting on his thigh, chisel idle over the raised
knee. The dust curls along the stone and up to the iguana sunning itself on top. One block, low on the slab, is still blank.

The body is posed in the frame B (he faces -y in it, turned to the slab), the torso in T, which leans forward from the hips; the
slab, its glyphs, the dust and the iguana are in S, whose -y is the carved face. The signs are invented, not real writing: each is
a list of strokes and dots in a unit square (`GLYPHS`), cut into its block by `glyph`.

Townsfolk NPC; the SRD has no glyph carver, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.ndimage import gaussian_filter

from detailkit import config
from detailkit.bases import base_dims, bevel_base, heightfield
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise3, Sphere, frame, rot_matrix, smax
from detailed.bandit_kit import arm_ops, grip_ops, head_ops, leg_ops
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.undead import Tube, spline

META = {"name": "Glyph Carver", "diam": 25.0, "size": "M", "height": 18.6, "color": (168, 150, 118)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "stone carver", "armor": "none",
        "gear": ["stone chisel", "hammer stone", "paint pot", "brush", "ear spools"],
        "features": ["puffed cheeks", "topknot", "short cape", "loincloth", "glyph slab", "stone dust", "iguana", "broken tablet"],
        "pose": "kneeling, chisel resting, blowing the dust out of a finished sign and into an iguana's face"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
A3 = lambda *a: np.array(a, float)


def V(x, y, z):
    return np.array([x, y, H + z], float)


B = Local(V(3.6, 1.7, 0), rot_matrix(0, 0, -60))
T = Local(B.p((0, 2.6, 5.6)), B.R @ rot_matrix(18, 0, 0))
HEAD_C, HS = B.p((0, -1.5, 15.7)), 1.12
HEAD_R = rot_matrix(0, 0, -76) @ rot_matrix(12, 0, 0)
S = Local(V(-6.2, 1.9, 0), rot_matrix(0, 0, 50))
SW, ST, SH = 3.75, 1.3, 16.2  # slab: half width, half thickness, height

# joints in B; +1 is the near (left) side: that knee is on the ground, the other is up
J = {"s": 1.0, ("sh", 1): T.p((2.7, 0, 6.3)), ("sh", -1): T.p((-2.7, 0, 6.3)),
     ("hip", 1): B.p((1.3, 2.6, 5.4)), ("knee", 1): B.p((2.0, -1.7, 1.45)), ("ankle", 1): B.p((1.9, 4.1, 1.2)), ("toe", 1): B.R @ A3(0, -1, -0.3),
     ("hip", -1): B.p((-1.3, 2.6, 5.4)), ("knee", -1): B.p((-2.2, -2.9, 7.5)), ("ankle", -1): B.p((-2.2, -2.7, 1.4)), ("toe", -1): B.R @ A3(0, -1, 1)}
STONE = B.p((2.35, -1.0, 5.55))
CHISEL = B.p((-1.9, -4.9, 9.3))
CHISEL_AX = _n(B.R @ A3(0.25, -0.25, 1.0))


# ------------------------------------------------------------------ body
def legs(f):
    fp = config.fdm_pick
    f.apply_ops([("add", T.ell((0, 0, 0), (2.3, 1.8, 1.7)), 0)] + leg_ops(J, 1, 0.94) + leg_ops(J, -1, 0.94))
    for g in (-1, 1):  # buttocks
        f.add(B.ell((g * 1.0, 3.4, 5.0), (1.3, 1.35, 1.4)), k=0.4)
    # near foot, sole up behind him
    f.add(Union([B.ell((1.9, 4.3, 1.15), (0.8, 0.85, 0.85)), B.cone((1.9, 4.3, 1.1), (1.95, 5.9, 0.85), 0.68, 0.78), B.ell((1.95, 6.0, 0.85), (0.95, 0.75, 0.6))], 0.3), k=0.25)
    # far foot flat
    f.add(Union([B.ell((-2.2, -2.3, 0.85), (0.75, 0.85, 0.8)), B.cone((-2.2, -2.9, 1.1), (-2.3, -4.6, 0.75), 0.75, 0.55), B.ell((-2.3, -4.5, 0.7), (0.95, 0.85, 0.55))], 0.3), k=0.25)
    for i, x in enumerate(fp((-0.75, -0.36, 0.0, 0.34, 0.68), (-0.6, 0.0, 0.6))):
        r = fp((0.24, 0.26, 0.27, 0.28, 0.36), (0.42, 0.44, 0.5))[i]
        f.add(B.cone((-2.3 + x, -5.1, 0.62), (-2.3 + x, -5.45 + 0.1 * abs(i - 3), 0.55), r), k=0.05)
        f.add(B.cone((1.95 - x, 6.5, 0.7), (1.95 - x, 6.85 - 0.1 * abs(i - 3), 0.62), r), k=0.05)


def torso(f):
    f.apply_ops([("add", T.ell((0, 0.15, 2.0), (1.85, 1.45, 2.0)), 0.6),
                 ("add", T.ell((0, 0.05, 4.7), (2.4, 1.65, 2.5)), 0.7),
                 ("add", T.cone((-2.2, 0.1, 6.3), (2.2, 0.1, 6.3), 1.0), 0.6),
                 ("add", T.ell((-1.05, -1.2, 5.3), (1.15, 0.6, 0.85)), 0.3),
                 ("add", T.ell((1.05, -1.2, 5.3), (1.15, 0.6, 0.85)), 0.3),
                 ("add", Cone(T.p((0, 0.1, 6.8)), HEAD_C + HEAD_R @ A3(0, 0.5, -1.0), 1.2, 1.1), 0.5)])
    if not config.FDM:
        f.sub(Tube([T.p((0, -1.75, z)) for z in (1.0, 2.5, 4.0)], [0.14] * 3), k=0.15)
        for z in (1.5, 2.6):
            f.sub(Tube([T.p((x, -1.55 + 0.2 * x * x, z)) for x in np.linspace(-0.9, 0.9, 7)], [0.13] * 7), k=0.15)
        f.sub(T.sphere((0, -1.4, 0.95), 0.2), k=0.06)


def loincloth(f):
    fp = config.fdm_pick
    f.add(T.ell((0, 0.05, -0.2), (2.5, 2.05, 1.45)), k=0.2)
    f.add(B.ell((0, 3.1, 5.1), (2.65, 2.05, 1.7)), k=0.15)  # cloth drawn round the seat
    aa = np.linspace(0, 2 * math.pi, 41)
    for z, r in ((1.15, 0.42), (0.55, 0.42)):
        P = []
        for a in aa:
            q = f.surface_point(T.p((0, 0.1, z)), T.R @ A3(math.sin(a), -math.cos(a), 0), t_max=3.2)
            P.append(q if q is not None else P[-1])
        f.add(Tube(P, [fp(r, r + 0.08)] * len(P)), k=0.06)
    # front and back flaps with a cut border and tassels
    for a, b, w in (((0.35, 0.35, 5.9), (0.35, -1.7, 0.95), 1.0), ((0, 4.25, 6.7), (0, 5.2, 1.5), 1.5)):
        a, b = A3(*a), A3(*b)
        u, v, n = frame(b - a, up=(0, -1, 0))  # u across, v outward, n down the flap
        ln = float(np.linalg.norm(b - a))
        L = Local(B.p(a), B.R @ np.stack([u, v, n], 1))
        f.add(L.box((0, 0, ln / 2), (w, fp(0.36, 0.52), ln / 2), 0.25), k=0.1)
        s = 1 if v[1] * (1 if a[1] > 2 else -1) > 0 else -1
        y = s * fp(0.36, 0.52)
        gr = fp(0.13, 0.2)
        for z in (ln - 0.5, ln - 1.9):
            f.sub(L.cone((-w, y, z), (w, y, z), gr), k=0.03)
        zz = [L.p((x, y, ln - 1.2 + 0.4 * (-1) ** i)) for i, x in enumerate(np.linspace(-w, w, fp(7, 5)))]
        f.sub(Tube(zz, [gr] * len(zz)), k=0.03)
        for x in np.linspace(-w + 0.3, w - 0.3, fp(4, 2)):
            f.add(L.cone((x, 0, ln - 0.1), (x, 0, ln + 0.45), fp(0.33, 0.5)), k=0.05)


def arms(f):
    fp = config.fdm_pick
    # near hand on the hammer stone, resting on the thigh
    ax, out = _n(B.R @ A3(-0.75, -0.75, -0.25)), _n(B.R @ A3(0.35, 0.15, 1.0))
    E, W = two_bone(J[("sh", 1)], STONE + out * 1.0 + B.R @ A3(0.2, 0.95, 0.1), 4.2, 4.3, B.R @ A3(1.0, 0.9, -0.2))
    J[("elbow", 1)], J[("wrist", 1)] = E, W
    f.apply_ops(arm_ops(J, 1, 1.0, True))
    f.add(Ellipsoid(STONE, (1.0, 1.0, 2.55), np.stack(frame(ax), 1)), k=0.04)
    f.add(Cone(W, STONE + out * 1.2, 0.5, 0.5), k=0.2)
    f.apply_ops(grip_ops(STONE, ax, out, 0.78, s=1.12))
    # far hand with the chisel, wrist over the raised knee
    out = _n(B.R @ A3(-0.45, 0.35, 0.75))
    E, W = two_bone(J[("sh", -1)], CHISEL + out * 0.8 + B.R @ A3(0, 0.8, 0.0), 4.2, 4.2, B.R @ A3(-1.0, 0.5, -0.3))
    J[("elbow", -1)], J[("wrist", -1)] = E, W
    f.apply_ops(arm_ops(J, -1, 1.0, True))
    f.add(Cone(W, CHISEL + out * 0.85, 0.5, 0.5), k=0.2)
    a, b = CHISEL - CHISEL_AX * 3.1, CHISEL + CHISEL_AX * 2.1
    f.add(Cone(a + CHISEL_AX * 0.9, b, fp(0.46, 0.56), fp(0.52, 0.6)), k=0.05)
    M = np.stack(frame(CHISEL_AX, up=B.R @ A3(1, 0, 0)), 1)
    f.add(Union([Box(a + CHISEL_AX * 0.9, (0.36, 0.62, 0.9), 0.2, M), Ellipsoid(b, (0.72, 0.72, 0.45), M)], 0.1), k=0.08)
    f.apply_ops(grip_ops(CHISEL, CHISEL_AX, out, 0.46, s=1.12))
    for g in (-1, 1):  # wristlets of beads
        E, W = J[("elbow", g)], J[("wrist", g)]
        d = _n(W - E)
        for t in (0.72, 0.84):
            f.add(Torus(E + (W - E) * t, d, 0.55, fp(0.32, 0.42)), k=0.05)


class Cape(Func):
    """Short cape: the shoulders grown by the cloth, cut by a plane that drops from the throat to the small of the back."""

    def __init__(self):
        el = {g: J[("sh", g)] + (J[("elbow", g)] - J[("sh", g)]) * 0.42 for g in (-1, 1)}
        self.u = Union([T.ell((0, 0.2, 4.4), (2.4, 1.75, 2.9)), T.cone((-2.2, 0.15, 6.3), (2.2, 0.15, 6.3), 1.05), T.cone((0, 0.2, 6.6), (0, 0.0, 7.9), 1.25, 1.1)]
                       + [Cone(J[("sh", g)], el[g], 1.15, 1.2) for g in (-1, 1)], 0.8)
        lo, hi = self.u.bbox()
        super().__init__(self._d, lo - 0.8, hi + 0.8)

    def loc(self, X, Y, Z):
        d = [A - c for A, c in zip((X, Y, Z), T.c)]
        return [sum(T.R[i, k] * d[i] for i in range(3)) for k in range(3)]

    def hem(self, x, y, z):
        """> 0 on the cloth (mm above the hem)."""
        th = np.arctan2(x, y + 0.3)
        return (z - 2.5 + 1.15 * y + 0.16 * np.abs(np.sin(7 * th))) * 0.72

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = self.loc(X, Y, Z)
        e = self.hem(x, y, z)
        th = np.arctan2(x, y + 0.3)
        g = config.fdm_pick(0.18, 0.26)
        fold = 0.14 * np.sin(11 * th) * np.clip((7.0 - z) / 2.5, 0, 1) * np.clip((e - 1.3) / 0.5, 0, 1)
        band = 0.24 * np.exp(-((e - 0.85) / g) ** 2)
        return smax(self.u(X, Y, Z) - 0.42 + fold + band, np.maximum(-e, z - 7.7), 0.15) * 0.9


def cape(f):
    fp = config.fdm_pick
    f.add(Cape(), k=0.05)
    # knot at the throat with two ends, and a collar roll
    q = f.surface_point(T.p((0, 0, 6.2)), T.R @ A3(0, -1, 0), t_max=4)
    f.add(Ellipsoid(q, A3(0.75, 0.6, 0.55), T.R), k=0.1)
    for g in (-1, 1):
        f.add(Tube([q, q + T.R @ A3(g * 0.5, -0.25, -0.8), q + T.R @ A3(g * 0.8, -0.05, -1.7)], [fp(0.36, 0.5), fp(0.42, 0.52), fp(0.46, 0.56)]), k=0.08)
    P = [T.p((1.5 * math.sin(a), 0.1 - 1.5 * math.cos(a), 7.35 + 0.1 * math.cos(a) * -4)) for a in np.linspace(0, 2 * math.pi, 25)]
    f.add(Tube(P, [fp(0.4, 0.5)] * 25), k=0.12)


# ------------------------------------------------------------------ head
def head(f):
    fp = config.fdm_pick
    L = Local(HEAD_C, HEAD_R, HS)
    body, det, _ = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="none", jaw=0.95, ears=True)
    f.apply_ops(body)
    f.apply_ops(det)
    f.add(L.cone((0, -2.05, 0.75), (0, -2.55, -0.55), 0.24, 0.3), k=0.15)  # high-bridged nose
    # cheeks blown up, lips pushed out into a ring
    f.add(L.ell((0, -1.85, -1.5), (0.75, 0.6, 0.55)), k=0.2)
    for g in (-1, 1):
        f.add(L.ell((g * 1.12, -1.4, -1.2), (0.8, 0.88, 0.82)), k=0.12)
        f.add(L.ell((g * 0.62, -2.02, 0.5), (0.55, 0.26, 0.17), rot_matrix(0, g * -14, 0)), k=0.08)  # brows up
    m = L.p((0, -2.6, -1.42))
    f.add(L.cone((0, -2.0, -1.42), (0, -2.6, -1.42), 0.5, 0.38), k=0.1)
    f.add(Torus(m, HEAD_R @ A3(0, 1, 0), 0.3, fp(0.23, 0.36)), k=0.05)
    if not config.FDM:
        f.sub(L.cone((0, -3.0, -1.42), (0, -2.35, -1.42), 0.17), k=0.04)
    # hair drawn up from the brow to a bound topknot
    f.add(L.ell((0, 0.45, 0.62), (1.98, 2.2, 1.98)), k=0.08)
    f.add(L.ell((0, 0.95, -0.35), (1.72, 1.75, 1.55)), k=0.12)  # drawn up from the nape as well
    top = A3(0, 0.95, 2.6)
    f.add(L.cone((0, 0.7, 1.9), top, 1.05, 0.72), k=0.35)
    for i in range(fp(22, 12)):
        a = 2 * math.pi * i / fp(22, 12)
        P = []
        for t in np.linspace(0.02, 1, 9):
            back = max(0.0, -math.cos(a))
            c = A3(0, 0.45 + 0.25 * t, 0.5 + 1.2 * t - 0.9 * back * (1 - t))
            p = f.surface_point(L.p(c), HEAD_R @ _n(A3(math.sin(a), -math.cos(a), 0.12 - 0.75 * back * (1 - t) + 1.3 * t)), t_max=3.2)
            if p is not None:
                P.append(p)
        if len(P) > 2:
            f.sub(Tube(P, [fp(0.12, 0.18)] * len(P)), k=0.05)
    band = []
    for a in np.linspace(0, 2 * math.pi, 41):  # headband
        p = f.surface_point(L.p((0, 0.4, 0.95)), HEAD_R @ A3(math.sin(a), -math.cos(a), 0.1 * math.cos(a)), t_max=3.4)
        band.append(p - HEAD_R @ A3(math.sin(a), -math.cos(a), 0) * 0.16 if p is not None else band[-1])
    f.add(Tube(band, [fp(0.31, 0.44)] * 41), k=0.05)
    for y in (0.0, 0.45):  # its tails, tied behind
        q = L.p((0.2, 2.45, 0.65))
        f.add(Tube([q, q + HEAD_R @ A3(0.5 - 2 * y, 0.35, -0.9), q + HEAD_R @ A3(0.75 - 3 * y, 0.05, -2.0)], [0.42, fp(0.38, 0.5), fp(0.42, 0.52)]), k=0.08)
    for dz in (0.0, 0.42):
        f.add(Torus(L.p(top + A3(0, 0, dz)), HEAD_R @ A3(0, 0.1, 1), 0.72, fp(0.3, 0.42)), k=0.05)
    for i in range(fp(7, 4)):  # the ends of the hair fall open like a palm
        a = 2 * math.pi * i / fp(7, 4) + 0.4
        d = A3(math.sin(a), math.cos(a) + 0.25, 0)
        Q = spline([L.p(top + A3(0, 0, 0.3)), L.p(top + d * 0.45 + A3(0, 0, 1.25)), L.p(top + d * 1.15 + A3(0, 0, 1.6)), L.p(top + d * 1.7 + A3(0, 0, 0.95))], 4)
        f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.5, 1], [0.55, fp(0.5, 0.6), fp(0.33, 0.5)])), k=0.08)
    # ear spools
    for g in (-1, 1):
        c = A3(g * 1.75, 0.2, -1.15)
        f.add(Disc(L.p(c), L.p(c + A3(g * 0.62, 0, 0)), 0.72, 0.82), k=0.06)
        f.sub(L.sphere(c + A3(g * 0.85, 0, 0), 0.4), k=0.05)


# ------------------------------------------------------------------ slab
def ring(x, y, r, a0=0, a1=360, n=14):
    return [(x + r * math.cos(math.radians(a)), y + r * math.sin(math.radians(a))) for a in np.linspace(a0, a1, n)]


def spiral(x, y, r, turns, a0=0):
    return [(x + r * (1 - 0.85 * t) * math.cos(a0 + turns * 2 * math.pi * t), y + r * (1 - 0.85 * t) * math.sin(a0 + turns * 2 * math.pi * t)) for t in np.linspace(0, 1, 26)]


# invented signs: (strokes, dots) in a unit square, x to the right and y up; None is the block still to be cut
GLYPHS = [
    ([ring(0.1, 0.25, 0.36), [(-0.95, 0.1), (-0.5, -0.1), (-0.85, -0.3)], [(-0.8, -0.55), (0.1, -0.5), (0.5, -0.25)], [(0.65, 0.8), (0.6, 0.1), (0.75, -0.8)]], [(0.1, 0.25)]),  # face in profile
    ([[(-0.8, -0.65), (0.8, -0.65)], [(-0.8, -0.1), (0.8, -0.1)]], [(-0.6, 0.5), (0.0, 0.5), (0.6, 0.5)]),  # bars and dots
    ([spiral(0, 0, 0.85, 2.0, 0.6)], []),  # wind
    ([ring(0, 0, 0.36), [(0, 0.5), (0, 0.9)], [(0, -0.5), (0, -0.9)], [(0.5, 0), (0.9, 0)], [(-0.5, 0), (-0.9, 0)]], [(0.65, 0.65), (-0.65, 0.65), (0.65, -0.65), (-0.65, -0.65)]),  # sun
    ([[(-0.9, -0.7), (-0.35, -0.7), (-0.35, -0.2), (0.15, -0.2), (0.15, 0.3), (0.65, 0.3), (0.65, 0.8)]], [(-0.5, 0.45), (0.6, -0.5)]),  # steps
    ([[(-0.85, 0.65), (-0.3, 0.75), (0.1, 0.35), (-0.1, -0.1), (0.2, -0.5), (0.8, -0.45)], [(-0.85, 0.15), (-0.5, 0.3)]], [(0.65, 0.4), (-0.55, -0.45)]),  # snake
    ([[(-0.8, -0.8), (0.8, 0.8)], [(-0.8, 0.8), (0.8, -0.8)]], [(0, 0.65), (0, -0.65), (0.65, 0), (-0.65, 0)]),  # crossed bands
    ([ring(-0.42, 0.35, 0.3), ring(0.42, 0.35, 0.3), [(-0.8, -0.35), (-0.4, -0.7), (0, -0.35), (0.4, -0.7), (0.8, -0.35)]], []),  # jaguar
    ([ring(0, -0.1, 0.72, 200, 340), ring(0, 0.35, 0.72, 200, 340), [(0, 0.8), (0, 0.3)]], [(0.65, 0.65), (-0.65, 0.65)]),  # water
    None]
COLS, ROWS = (-1.5, 1.5), (13.55, 11.0, 8.45, 5.9, 3.35)
BW, BH = 1.3, 1.1
BLOWN = (0, 1)  # column, row of the sign he is blowing at
FACE = -ST


def glyph(f, x, z, g):
    fp = config.fdm_pick
    r = fp(0.19, 0.25)
    y = FACE - 0.02
    P = lambda u, v: S.p((x + u * BW * 0.74, y, z + v * BH * 0.72))
    strokes, dots = g
    for s in strokes:
        f.sub(Tube([P(*q) for q in s], [r] * len(s)), k=0.03)
    for u, v in dots:
        f.sub(Sphere(P(u, v), fp(0.27, 0.32)), k=0.03)


def slab(f):
    fp = config.fdm_pick
    n = Noise3(1.1, 7)
    # face flat; sides and back roughly dressed, crown stepped at the corners
    box = Union([S.box((0, 0, SH / 2 - 0.3), (SW, ST, SH / 2 + 0.3), 0.3), S.box((0, 0, 1.0), (SW + 0.35, ST + 0.35, 1.0), 0.3)], 0.1)

    def rough(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        ly = (X - S.c[0]) * S.R[0, 1] + (Y - S.c[1]) * S.R[1, 1]
        w = np.clip((ly + ST - 0.5) / 0.5, 0, 1)
        pecks = 0.13 * np.abs(np.sin(2.1 * Z + 1.3 * n(X, Y, Z)))
        return (box(X, Y, Z) + w * (0.16 * n(X, Y, Z) + pecks)) * 0.85
    lo, hi = box.bbox()
    f.add(Func(rough, lo - 0.3, hi + 0.3), k=0.1)
    for g in (-1, 1):
        f.sub(S.box((g * SW, 0, SH), (0.75, 3, 0.6)), k=0.05)
    f.sub(S.box((0, FACE, 8.45), (SW - 0.6, 0.42, 6.55), 0.1), k=0.05)  # sunk field
    blocks = [(c, r) for r in range(5) for c in range(2)]
    for (c, r), g in zip(blocks, GLYPHS):
        x, z = COLS[c], ROWS[r]
        f.add(S.box((x, FACE + 0.45, z), (BW, 0.45, BH), 0.32), k=0.04)
        if g:
            glyph(f, x, z, g)
        else:  # still to be cut: a drawn frame and the first stroke
            q = [S.p((x + u * 0.85, FACE, z + v * 0.7)) for u, v in ((-1, -1), (1, -1), (1, 1), (-1, 1), (-1, -1))]
            f.sub(Tube(q, [fp(0.13, 0.22)] * 5), k=0.03)
    # vine up the back
    Q = spline([S.p(p) for p in ((3.0, ST + 0.6, 0.2), (2.0, ST + 0.05, 3.0), (2.6, ST + 0.05, 6.0), (0.9, ST + 0.05, 8.5), (1.4, ST + 0.05, 11.5), (-0.6, ST + 0.05, 13.0))], 6)
    f.add(Tube(Q, np.linspace(fp(0.5, 0.6), fp(0.33, 0.5), len(Q))), k=0.08)
    for i in range(3, len(Q), 3):
        g = 1 if (i // 3) % 2 else -1
        d = S.R @ _n(A3(g, 0.12, 0.45))
        w = S.R @ A3(0, 1, 0)
        M = np.stack([np.cross(w, d), w, d], 1)
        c = Q[i] + d * 0.95 + w * 0.12
        f.add(Ellipsoid(c, (0.68, fp(0.38, 0.52), 1.05), M), k=0.06)
        if not config.FDM:
            f.sub(Cone(c - d * 0.8 + w * 0.42, c + d * 0.8 + w * 0.42, 0.13), k=0.04)


def dust(f):
    """The breath lands on the sign and rolls away over the stone in curls, up toward the iguana."""
    fp = config.fdm_pick
    x0, z0 = COLS[BLOWN[0]], ROWS[BLOWN[1]]
    y = FACE + 0.05
    puffs = [(-1.3, 0.75, 0.75), (-1.75, -0.35, 0.65), (-1.95, 1.4, 0.8), (-1.75, 2.3, 0.7), (-0.9, 2.3, 0.45)]
    f.add(Union([S.ell((x0 + u, y, z0 + v), (r, 0.55, r)) for u, v, r in puffs], 0.3), k=0.12)
    # scrolls, the way breath and speech are drawn on the slabs themselves
    for u, v, ln, r in fp(((-1.65, -0.35, 1.2, 0.72), (-1.85, 1.2, 1.5, 0.84), (-1.4, 2.55, 1.2, 0.68)), ((-1.75, -0.1, 1.5, 1.0), (-1.6, 2.1, 1.6, 1.05))):
        a = np.linspace(0, fp(1.45, 1.15) * 2 * math.pi, 26)
        t = a / a[-1]
        rr = r * (1 - 0.72 * t)
        P = [S.p((x0 + u + q * math.cos(1.57 + b), y - 0.5 - 0.12 * w, z0 + v + q * math.sin(1.57 + b))) for b, q, w in zip(a, rr, t)]
        P = [S.p((x0 + u + ln, y - 0.2, z0 + v - 0.35)), S.p((x0 + u + ln * 0.55, y - 0.4, z0 + v + r * 0.55))] + P
        P = spline(P, 2)
        f.add(Tube(P, np.interp(np.linspace(0, 1, len(P)), [0, 0.3, 1], [fp(0.25, 0.45), fp(0.33, 0.45), fp(0.27, 0.42)])), k=0.05)


def iguana(f):
    """Stretched along the top of the slab, head hung over the edge, eyes shut against the dust."""
    fp = config.fdm_pick
    t = SH
    Q = spline([S.p(p) for p in ((2.6, 1.75, t - 5.6), (3.1, 1.75, t - 3.6), (2.5, 1.7, t - 1.4), (1.9, 1.0, t + 0.35), (0.9, 0.3, t + 0.75), (-0.5, 0.1, t + 0.85), (-1.7, -0.4, t + 0.75), (-2.3, -1.2, t + 0.5))], 6)
    u = np.linspace(0, 1, len(Q))
    f.add(Tube(Q, np.interp(u, [0, 0.35, 0.5, 0.7, 0.88, 1], [fp(0.33, 0.5), 0.55, 0.85, 1.02, 0.8, 0.66])), k=0.1)
    d = _n(A3(-0.35, -1.0, -0.38))
    M = S.R @ np.stack(frame(d), 1)  # u across, v up, w along the snout
    h = Local(S.p((-2.4, -1.6, t + 0.35)), M)
    f.add(Union([h.ell((0, 0, 0), (0.78, 0.66, 0.85)), h.ell((0, -0.1, 0.8), (0.56, 0.45, 0.72))], 0.2), k=0.12)
    f.add(h.ell((0, -0.65, 0.05), (fp(0.33, 0.5), 0.75, 0.6)), k=0.1)  # dewlap
    if not config.FDM:
        f.sub(Tube([h.p((x, -0.2, 1.5 - 1.6 * abs(x) ** 1.5)) for x in np.linspace(-0.75, 0.75, 13)], [0.11] * 13), k=0.03)
    for g in (-1, 1):
        f.add(h.sphere((g * 0.5, 0.32, 0.28), fp(0.34, 0.42)), k=0.05)
        if not config.FDM:
            f.sub(Tube([h.p((g * 0.86, 0.3 + s * 0.16, 0.28 + 0.26 * c)) for c, s in ((-1, 0.6), (0, -0.4), (1, 0.6))], [0.1] * 3), k=0.03)
            f.sub(h.sphere((g * 0.2, 0.12, 1.45), 0.1), k=0.03)
    for i in range(len(Q) // 3, len(Q) - 1, fp(2, 4)):  # crest
        w = float(np.interp(u[i], [0, 0.35, 0.5, 0.7, 0.88, 1], [0.33, 0.55, 0.85, 1.02, 0.8, 0.66]))
        tan = _n(Q[i + 1] - Q[i - 1])
        nrm = _n(UP + S.R @ A3(0, 0.5, 0) * (1 if u[i] < 0.55 else 0.0) - tan * (UP @ tan))
        f.add(Cone(Q[i] + nrm * (w - 0.15), Q[i] + nrm * (w + fp(0.5, 0.4)), fp(0.36, 0.5), fp(0.24, 0.42)), k=0.05)
    for (x, y), (kx, ky), (px, py, pz) in (((-1.2, -0.7), (-0.6, -1.55), (-0.9, -1.45, t - 0.75)), ((-1.2, 0.5), (-1.5, 1.4), (-1.8, 1.45, t - 0.75)),
                                           ((1.1, -0.4), (1.7, -1.45), (1.3, -1.45, t - 0.8)), ((1.2, 0.9), (0.6, 1.7), (0.4, 1.5, t - 0.9))):
        a, k, p = S.p((x, y, t + 0.6)), S.p((kx, ky, t + 0.45)), S.p((px, py, pz))
        f.add(Tube([a, k, p], [0.5, fp(0.42, 0.52), fp(0.36, 0.5)]), k=0.08)
        for q in fp((-0.4, 0, 0.4), (0,)):
            f.add(Cone(p, p + S.R @ A3(q, 0.1 * np.sign(-py), -0.6), fp(0.3, 0.46)), k=0.04)


# ------------------------------------------------------------------ base
def floor(f):
    def d(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        h = np.repeat(heightfield("flagstone", X[:, :, :1], Y[:, :, :1], 11), Z.shape[2], 2)
        fade = np.clip((11.45 - np.hypot(X, Y)) / 0.8, 0, 1)
        return (Z - H - ((h + 0.12) * fade - 0.12)) * 0.75
    f.add(Func(d, V(-12.5, -12.5, -0.6), V(12.5, 12.5, 1.0)), k=0)


def chips(f):
    rng = np.random.default_rng(5)
    fp = config.fdm_pick
    for i in range(fp(26, 14)):
        x, y = rng.uniform(-3.4, 3.6), -ST - 0.7 - 2.6 * rng.beta(1.2, 2.2)
        p = S.p((x, y, 0.35))
        if np.hypot(p[0], p[1]) > 10.6:
            continue
        r = rng.uniform(fp(0.35, 0.5), 0.75)
        f.add(Box(p, (r, r * rng.uniform(0.6, 1), max(fp(0.3, 0.45), r * 0.6)), 0.1, rot_matrix(*rng.uniform(-35, 35, 2), rng.uniform(0, 180))), k=0.05)
    f.add(S.ell((-0.8, -ST - 0.6, 0.2), (2.6, 1.0, 0.75)), k=0.4)  # drift of dust at the foot


def paint(f):
    fp = config.fdm_pick
    c = V(0.6, -7.6, 0.1)
    for a in (90, 210, 330):  # tripod pot with a painted band
        e = A3(math.cos(math.radians(a)), math.sin(math.radians(a)), 0)
        f.add(Cone(c + e * 1.35 + UP * 0.35, c + e * 1.2 + UP * 1.2, fp(0.45, 0.55), 0.65), k=0.1)
    f.add(Ellipsoid(c + UP * 1.9, (2.0, 2.0, 1.25)), k=0.1)
    f.add(Disc(c + UP * 2.5, c + UP * 3.3, 1.45, 1.75, 0.1), k=0.1)
    f.add(Torus(c + UP * 3.25, UP, 1.62, fp(0.3, 0.42)), k=0.05)
    f.sub(Disc(c + UP * 2.9, c + UP * 4.0, 1.25, 1.35), k=0.05)
    P = [c + UP * (1.95 + 0.28 * (-1) ** i) + A3(math.sin(a), math.cos(a), 0) * 1.99 for i, a in enumerate(np.linspace(0, 2 * math.pi, 17))]
    f.sub(Tube(P, [fp(0.15, 0.22)] * 17), k=0.04)
    a, b = c + A3(0.3, 0.2, 2.7), c + A3(2.0, 1.1, 5.9)
    f.add(Cone(a, b, fp(0.36, 0.5), fp(0.3, 0.48)), k=0.06)
    d = _n(b - a)
    f.add(Tube([b - d * 0.1, b + d * 0.6, b + d * 1.6], [fp(0.42, 0.55), fp(0.52, 0.62), fp(0.27, 0.42)]), k=0.05)
    f.add(Torus(b, d, 0.36, fp(0.24, 0.36)), k=0.04)
    for x, y, r in ((-2.6, -0.9, 0.55), (-2.4, 0.3, 0.4), (-3.1, -0.1, 0.35)):  # spilled drops
        f.add(Ellipsoid(c + A3(x, y, 0.2), (r, r, 0.38)), k=0.1)


def tablet(f):
    """The one that went wrong: a small tablet snapped across its sign."""
    fp = config.fdm_pick
    for g, c, R in ((-1, V(6.0, -6.7, 0.75), rot_matrix(9, 4, 28)), (1, V(8.7, -5.0, 0.7), rot_matrix(-6, -7, 44))):
        L = Local(c, R)
        f.add(L.box((0, 0, 0), (1.35, 1.55, 0.5), 0.12), k=0.05)
        e = -g  # broken edge faces the other half
        for i, y in enumerate((-1.2, -0.4, 0.4, 1.2)):
            f.add(L.box((e * 1.25, y, -0.05), (0.2 + 0.25 * (i % 2), 0.4, 0.42), 0.08, rot_matrix(0, 0, 14 * (-1) ** i)), k=0.05)
        arc = [L.p((e * (1.45 - 0.95 * math.cos(a)), 0.95 * math.sin(a), 0.5)) for a in np.linspace(-1.35, 1.35, 11)]
        f.sub(Tube(arc, [fp(0.2, 0.27)] * 11), k=0.03)
        f.sub(L.sphere((e * 0.95, 0.1 * g, 0.55), fp(0.28, 0.34)), k=0.03)


def build():
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 23.0), config.vox(config.fdm_pick(0.115, 0.142)))
    floor(f)
    slab(f)
    chips(f)
    dust(f)
    iguana(f)
    legs(f)
    torso(f)
    loincloth(f)
    arms(f)
    cape(f)
    head(f)
    paint(f)
    tablet(f)
    if config.FDM:  # round off the thinnest edges and thicken everything a little
        f.d = gaussian_filter(np.clip(f.d, -1.0, 1.0), 0.6) - 0.05
    X, Y, Z = f.grid()
    r = np.sqrt(X ** 2 + Y ** 2)
    rim = r - np.where(Z < H + 1.0, R_top - 0.1, R - 0.1)
    f.d = np.maximum(np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)), rim).astype(np.float32)
    f.fill_voids()
    out = bevel_base(META["diam"]) + f.to_manifold()
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Crown of the head, without the topknot, above the base top."""
    return float((HEAD_C + HEAD_R @ A3(0, 0.3, 2.6) * HS)[2] - H)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/glyph_carver.py",
#  "items": [
#   {"id": "detail:glyph_carver", "name": "Glyph Carver", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 18.6, "preview": "dnd-minis/previews/detail/glyph_carver.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["jungle", "urban"],
#     "features": ["broken tablet", "glyph slab", "iguana", "loincloth", "puffed cheeks", "short cape", "stone dust", "topknot"],
#     "gear": ["brush", "ear spools", "hammer stone", "paint pot", "stone chisel"],
#     "pose": ["kneeling, chisel resting, blowing the dust out of a finished sign and into an iguana's face"],
#     "race": ["human"],
#     "role": ["stone carver"]}}
#  ]}
# ///

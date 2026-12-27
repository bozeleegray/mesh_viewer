"""Plesiosaurus (#1091), Large, 50 mm base: a long-necked sea reptile bursting up under a fishing skiff.

Detail pass, sculpted from scratch:
- Pose: it breaches almost upright, both fore flippers flung wide, the neck looped high over the wreck and the head
  driving down with its jaws agape. The fisherman, thrown back on the thwart, rams his oar down its throat.
- Animal: a broad barrel with ribs under the hide and rows of belly folds, wing-shaped flippers with the finger bones
  showing, a tapering neck with creases gathered in its bends, a flat skull with splayed interlocking fangs, a palate and
  a tongue, a rhomboid tail fin. A whaler's harpoon stands in its back, trailing its line, among barnacles and old scars.
- Skiff: clinker planking with ribs, thwart, rail and stem; the planks end in splinters where the animal came through.
- Sea: a crown of water thrown up round the body, water pouring off the flippers (these ropes also carry them), and the
  wreckage: the stern board, a keg, and the net with its corks and catch.
In FDM the fangs, water and planking are thicker and fewer, and the net is coarser.

Statistics: name, size and hit points (HP 68) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Local, Noise2, Noise3, OpList, Sphere, rot_matrix, smax
from detailed.bandit_kit import grip_ops, head_ops
from detailed.canine import _n
from detailed.folk import Torus, bare_foot_ops
from detailed.human import two_bone
from detailed.rusalka import _limb
from detailed.tengu import _folded
from detailed.undead import tube_chunks
from detailed.yokai_kit import A, finish, new_field, rod
from detailed.young_dragon import catmull

META = {"name": "Plesiosaurus", "diam": 50.0, "size": "L", "height": 36.5, "color": (92, 122, 132)}
TAGS = {"category": "monster", "race": "plesiosaurus", "creature_type": "beast", "role": "sea hunter",
        "weapons": ["bite"], "gear": [], "armor": "none",
        "features": ["marine reptile", "long neck", "flippers", "needle teeth", "tail", "waves", "broken boat", "fisherman",
                     "harpoon", "fishing net", "barnacles"],
        "pose": "breaching through a fishing skiff, neck looped overhead, biting at the fisherman's oar"}
HEAD_TOP = None
FIN = np.zeros(3)  # root of the tail fin


def basis(w, v):
    """Columns side, up, forward: w forward, v roughly up."""
    w = _n(w)
    v = _n(A(v) - w * float(np.dot(A(v), w)))
    return np.stack([np.cross(v, w), v, w], 1)


# the animal
BODY = Local((6.4, 8.6, 6.6), basis((-0.14, -0.52, 0.84), (0.05, 0.85, 0.5)))  # x its left, y its back, z toward the neck
NECK = catmull([BODY.p((0, 0.4, 3.0)), BODY.p((0, 0.2, 8.0)), (4.4, 0.6, 18.0), (5.9, -0.6, 23.0), (6.3, -1.8, 28.0), (4.3, -3.8, 32.6),
                (0.6, -6.2, 34.2), (-2.6, -8.2, 32.0)], 10)
NECK_R = np.interp(np.linspace(0, 1, len(NECK)), np.linspace(0, 1, 8), (5.0, 4.5, 3.5, 2.85, 2.5, 2.25, 2.0, 1.9))
HEAD = Local((-3.0, -8.5, 31.4), basis((-0.50, -0.18, -0.84), (-0.84, -0.12, 0.5)), 1.25)
GAPE = 54.0
# the man and his boat
FACE = 67.0
B = Local((-10.2, -10.0, 2.7), rot_matrix(0, 0, 180 - 23) @ rot_matrix(0, -13, 0) @ rot_matrix(6, 0, 0))  # x to the bow, z up
MAN = Local(B.p((3.0, 0.1, 4.6)), rot_matrix(0, 0, FACE), 0.88)  # origin between the hips, facing -y
OAR0, OAR1 = A(-13.0, -12.2, 7.2), HEAD.p((0.0, -0.35, 2.4))


def oar(t):
    return OAR0 + (OAR1 - OAR0) * t


# ------------------------------------------------------------------ the animal
def body_ops():
    o = OpList()
    b = BODY
    o.add(b.ell((0, 0, 0), (7.3, 5.3, 9.6)))
    o.add(b.ell((0, 0.2, 5.2), (6.4, 4.5, 4.6)), 2.0)  # shoulder girdle
    o.add(b.ell((0, -1.9, 4.0), (4.6, 3.4, 5.4)), 2.0)  # breast
    o.add(b.ell((0, 0.2, -6.5), (5.2, 4.0, 5.0)), 2.0)
    for c in tube_chunks(NECK, list(NECK_R), 12, exact=True):
        o.add(c, 1.2)
    # throat sinews
    for s in (-1, 1):
        P = [NECK[i] + _side(i) * s * NECK_R[i] * 0.62 + _belly(i) * NECK_R[i] * 0.55 for i in range(18, len(NECK) - 4, 8)]
        o.add(_limb(P, [0.75] * len(P), 5), 0.6)
    # tail, curling up out of the sea behind
    T = catmull([b.p((0, 0, -8)), (7.6, 18.2, 1.8), (3.0, 20.4, 3.2), (-2.4, 19.8, 6.2), (-6.2, 17.6, 10.6)], 8)
    for c in tube_chunks(T, list(np.linspace(3.7, 0.8, len(T))), 12, exact=True):
        o.add(c, 1.0)
    e = _n(T[-1] - T[-6])
    M = basis(e, (0.7, 0.2, 0.6))
    FIN[:] = T[-3]
    for s, k in ((1, 3.3), (-1, 2.5)):  # upper and lower lobe of the fin
        d = _n(M[:, 1] * s * 0.85 - e * 0.5)
        o.add(Ellipsoid(T[-3] + d * k * 0.62, (config.fdm_pick(0.5, 0.66), 1.6, k), basis(d, e)), 0.5)
    return o.ops


def _belly(i):
    """Inside of the neck's sweep: away from its back."""
    t = _n(NECK[min(i + 1, len(NECK) - 1)] - NECK[i - 1])
    k = i / (len(NECK) - 1)
    up = BODY.R[:, 1] * (1 - k) + HEAD.R[:, 1] * k
    return -_n(up - t * float(up @ t))


def _side(i):
    t = _n(NECK[min(i + 1, len(NECK) - 1)] - NECK[i - 1])
    return np.cross(t, _belly(i))


class Flipper(Func):
    """Swept wing from root to tip: a thick leading edge, a thin trailing one, five rows of finger bones."""

    def __init__(self, root, tip, chord, normal, w, droop=1.6, sweep=2.6):
        self.o = A(root)
        self.ln = float(np.linalg.norm(A(tip) - self.o))
        e = (A(tip) - self.o) / self.ln
        n = _n(A(normal) - e * float(A(normal) @ e))
        c = np.cross(n, e)
        if c @ A(chord) < 0:
            c = -c
        self.M, self.w, self.droop, self.sweep = (e, c, n), w, droop, sweep
        q = w * 1.5 + sweep + droop + 1.2
        super().__init__(self.fn, np.minimum(self.o, tip) - q, np.maximum(self.o, tip) + q)

    def p(self, t, y, z=0.0):
        """Point at t along the length and y (-1 leading .. 1 trailing) across."""
        e, c, n = self.M
        return self.o + e * t * self.ln + c * (y * self.half(t) + self.sweep * t ** 2) + n * (z - self.droop * t ** 2)

    def half(self, t):
        return self.w * (0.6 + 1.9 * t * (1 - t)) * np.sqrt(np.clip(1 - t ** 4, 0.02, 1))

    def fn(self, X, Y, Z):
        d = (X - self.o[0], Y - self.o[1], Z - self.o[2])
        x, y, z = (d[0] * k[0] + d[1] * k[1] + d[2] * k[2] for k in self.M)
        t = np.clip(x / self.ln, 0, 1)
        half = self.half(t)
        y = y - self.sweep * t ** 2
        z = z + self.droop * t ** 2
        u = np.clip(y / half, -1.3, 1.3)
        a = np.abs(u)
        edge = config.fdm_pick(0.36, 0.52)
        foil = np.clip(1 - a ** 2.2, 0, 1) * (0.62 - 0.3 * u) * (1.55 - 0.75 * t) + 1.5 * (1 - t) ** 3 * np.clip(1 - a ** 2, 0, 1)
        k = np.clip((t - 0.2) / 0.15, 0, 1) * np.clip((0.96 - t) / 0.12, 0, 1) * (a < 1)
        row = np.clip(np.cos((u + 0.05) * math.pi * 2.5), 0, 1) ** 1.5
        joint = 0.55 + 0.45 * np.abs(np.cos(x * 1.55 + 0.8 * np.round(u * 2.5)))
        bones = 0.4 * k * row * joint
        ragged = 0.2 * np.sin(2.9 * x) * np.sin(1.3 * x + 1) * np.clip(u * 2, 0, 1)
        plan = np.maximum(np.abs(y) - half + ragged, np.maximum(x - self.ln, -x - 1.5))
        return smax(np.abs(z) - edge - foil - bones, plan, 0.4) * 0.68


def flippers():
    b = BODY
    return [Flipper(b.p((4.6, 0.3, 4.4)), (21.6, 1.4, 20.0), (0.3, 1, -0.4), (-0.5, 0.35, 0.8), 3.5, 2.2, 2.4),
            Flipper(b.p((-4.6, 0.6, 4.6)), (-13.6, 11.0, 20.4), (0.0, 1, -0.7), (0.55, 0.3, 0.8), 3.5, 2.2, 2.4),
            Flipper(b.p((4.4, 0.4, -5.6)), (21.4, 9.2, 5.6), (0.2, 1, 0), (-0.2, 0.0, 1), 2.7, 1.2, 1.6),
            Flipper(b.p((-4.4, 0.4, -5.6)), (-11.4, 14.6, 5.0), (0.2, 1, 0), (0.2, 0.0, 1), 2.7, 1.2, 1.2)]


def head_parts():
    """Flat skull in the frame HEAD (x side, y up, z forward), the jaws driven wide apart."""
    pick = config.fdm_pick
    L = HEAD
    up = Local(L.p((0, 0.1, 0.4)), L.R @ rot_matrix(-GAPE * 0.42, 0, 0), L.s)
    lo = Local(L.p((0, -0.35, 0.4)), L.R @ rot_matrix(GAPE * 0.58, 0, 0), L.s)
    o, h = OpList(), OpList()
    o.add(L.ell((0, 0.15, -0.1), (1.95, 1.5, 2.0)), 0.8)
    o.add(up.ell((0, 0.45, 1.5), (1.9, 1.0, 2.0)), 0.5)
    o.add(up.ell((0, 0.4, 3.9), (1.35, 0.78, 2.6)), 0.5)
    o.add(up.ell((0, 0.32, 5.9), (0.95, 0.66, 1.1)), 0.4)
    o.add(lo.ell((0, -0.35, 1.8), (1.65, 0.75, 2.6)), 0.4)
    o.add(lo.ell((0, -0.32, 4.2), (1.1, 0.6, 1.9)), 0.4)
    o.add(lo.ell((0, -0.3, 5.5), (0.85, 0.58, 0.8)), 0.3)
    for s in (-1, 1):
        o.add(_limb([up.p((s * 1.55, 0.2, 0.4)), L.p((s * 1.75, -0.25, 0.5)), lo.p((s * 1.45, -0.2, 0.9))], [0.75, 0.8, 0.7], 5), 0.4)  # jaw muscle
        h.add(_limb([up.p((s * 1.15, 1.0, 0.1)), up.p((s * 1.35, 1.12, 1.6)), up.p((s * 0.85, 0.95, 3.1)), up.p((s * 0.45, 0.85, 4.6))], [0.35, 0.5, 0.36, 0.28], 6), 0.25)  # brow
        e = A(s * 1.42, 0.62, 2.05)
        h.sub(up.ell(e + (s * 0.35, 0.02, 0.05), (0.6, 0.5, 0.72)), 0.12)
        h.add(up.sphere(e + (s * 0.02, 0, 0), 0.56), 0.0)
        if not config.FDM:
            h.add(up.ell(e + (s * 0.12, -0.42, 0.0), (0.42, 0.24, 0.62)), 0.12)  # lower lid
            h.sub(up.ell(e + (s * 0.6, 0.02, 0.05), (0.16, 0.36, 0.12)), 0.03)  # slit pupil
        h.sub(up.ell((s * 0.5, 1.12, 5.0), (0.2, 0.28, 0.4)), 0.1)  # nostril
        h.sub(up.ell((s * 0.8, 1.75, -0.2), (0.45, 0.5, 1.0)), 0.4)  # temple
        # lips
        h.add(_limb([up.p((s * 1.5, -0.1, 1.4)), up.p((s * 1.32, -0.08, 3.4)), up.p((s * 1.0, -0.05, 5.4)), up.p((s * 0.45, -0.02, 6.6))], [0.3, 0.36, 0.36, 0.34], 6), 0.12)
        h.add(_limb([lo.p((s * 1.4, 0.0, 1.5)), lo.p((s * 1.1, 0.05, 3.5)), lo.p((s * 0.85, 0.05, 5.2)), lo.p((s * 0.4, 0.05, 6.0))], [0.3, 0.34, 0.34, 0.32], 6), 0.12)
    # throat
    h.sub(L.cone((0, -0.15, 1.1), (0, -0.35, 4.6), 0.55, 1.0), 0.2)
    h.sub(up.ell((0, -0.3, 3.6), (0.78, pick(0.34, 0.22), 2.2)), 0.12)
    h.sub(lo.ell((0, 0.3, 3.2), (0.78, pick(0.36, 0.22), 2.0)), 0.12)
    h.add(_limb([lo.p((0, -0.1, 1.2)), lo.p((0, 0.15, 2.8)), lo.p((0, 0.3, 4.4))], [0.5, 0.52, 0.36 if not config.FDM else 0.45], 5), 0.1)  # tongue
    r0, r1 = pick(0.48, 0.78), pick(0.2, 0.44)  # fangs, splayed; the two rows alternate
    for s in (-1, 1):
        for i in range(pick(7, 4)):
            z = 2.2 + pick(0.66, 1.15) * i
            x = s * (1.42 - 0.03 * z - 0.55 * max(z - 5.0, 0) ** 1.2 * 0.45)
            ln = (0.6, 0.85, 0.7, 1.1, 0.8, 1.3, 1.0)[i] * pick(1.0, 0.85)
            h.add(up.cone((x, 0.0, z), (x * 1.16, -ln - 0.1, z - 0.12), r0, r1), 0.06)
            z = 2.1 + pick(0.6, 1.05) * i
            x = s * (1.28 - 0.06 * z - 0.4 * max(z - 4.6, 0) ** 1.2 * 0.5)
            h.add(lo.cone((x, 0.0, z), (x * 1.16, ln * 0.92 + 0.1, z - 0.12), r0, r1), 0.06)
    return o.ops, h.ops


def skin(f, seed, F):
    """Pebbled hide, creases gathered in the bends of the neck, ribs, belly folds, old scars."""
    near = np.nonzero(np.abs(f.d) < 0.8)
    ax = f.axes()
    P = np.stack([ax[k][near[k]] for k in range(3)], 1)
    rng = np.random.default_rng(seed)
    q = (P - BODY.c) @ BODY.R
    fine = np.linspace(0, len(NECK) - 1, 900)
    C = np.stack([np.interp(fine, np.arange(len(NECK)), NECK[:, k]) for k in range(3)], 1)
    S = np.r_[0, np.cumsum(np.linalg.norm(np.diff(C, axis=0), axis=1))]
    dist, i = cKDTree(C).query(P, workers=-1)
    s, r = S[i], np.interp(fine, np.arange(len(NECK)), NECK_R)[i]
    on_neck = np.clip((r + 1.1 - dist) / 0.5, 0, 1) * np.clip((s - 7.0) / 3, 0, 1)
    # curvature: + on the inside of a bend
    T = np.gradient(C, axis=0)
    T /= np.linalg.norm(T, axis=1, keepdims=True)
    K = np.gradient(T, axis=0) / np.gradient(S)[:, None]
    inner = np.clip(np.einsum("ij,ij->i", P - C[i], K[i]) * 2.6, -1, 1)
    n = Noise3(2.6, seed + 3)(*P.T)
    # pebbles
    a = config.fdm_pick(0.8, 1.35)
    g = [np.arange(f.lo[k] - a, f.lo[k] + f.h * f.n[k] + a, a) for k in range(3)]
    c = np.stack(np.meshgrid(*g, indexing="ij"), -1).reshape(-1, 3)
    c = c[cKDTree(P[::7]).query(c, distance_upper_bound=2 * a, workers=-1)[0] < 2 * a]
    d = cKDTree(c + rng.uniform(-0.38, 0.38, c.shape) * a).query(P, k=2, workers=-1)[0]
    gap = np.clip((d[:, 1] - d[:, 0]) / (0.45 * a), 0, 1)
    back = np.clip((q[:, 1] + 2.0) / 3.0, 0.25, 1)  # stronger on the back
    paddle = np.max([np.clip((1.2 - g_.fn(*P.T)) / 0.5, 0, 1) * np.clip(((P - g_.o) @ g_.M[0] / g_.ln - 0.12) / 0.15, 0, 1) for g_ in F], 0)
    paddle = np.maximum(paddle, np.clip((4.2 - np.linalg.norm(P - FIN, axis=1)) / 1.2, 0, 1))
    disp = (0.115 * gap * (2 - gap) - 0.06) * np.where(on_neck > 0.5, 0.75, back) * (1 - 0.8 * paddle)
    # creases of the neck
    crease = np.abs(np.sin(s * math.pi / 1.45 + 0.9 * n)) ** 0.55
    disp += on_neck * (0.10 + 0.20 * np.clip(inner, 0, 1)) * (crease - 0.75)
    # ribs on the flanks, belly folds in front
    trunk = np.clip((8.6 - np.abs(q[:, 2])) / 2, 0, 1) * (np.linalg.norm(q / (8.6, 6.6, 10.8), axis=1) < 1)
    flank = np.clip((np.abs(q[:, 0]) - 2.6) / 1.4, 0, 1) * np.clip((q[:, 1] + 2.4) / 1.5, 0, 1)
    disp += 0.32 * trunk * flank * (np.abs(np.sin((q[:, 2] - 0.45 * q[:, 1] + 0.3 * n) * math.pi / 1.75)) ** 0.8 - 0.6)
    front = np.clip((-q[:, 1] - 2.4) / 1.2, 0, 1) * trunk
    disp += 0.26 * front * (np.abs(np.sin((q[:, 2] + 0.09 * q[:, 0] ** 2) * math.pi / 1.35)) ** 0.6 - 0.75)
    disp -= 0.2 * front * np.exp(-(q[:, 0] / 0.3) ** 2)  # midline
    # scars: raked lines across the neck and the left breast
    for c0, d0, e0 in ((NECK[34], _side(34), _belly(34)), (NECK[46], _side(46), _belly(46)), (BODY.p((3.4, -4.0, 5.0)), BODY.R[:, 0] * -0.6 + BODY.R[:, 2], -BODY.R[:, 1])):
        d0 = _n(d0 + 0.5 * np.cross(d0, e0))
        up = np.cross(_n(e0), d0)
        w = P - c0
        for j in (-1, 0, 1):
            across = w @ up - 0.8 * j - 0.1 * np.sin(w @ d0)
            disp -= 0.24 * np.exp(-(across / 0.2) ** 2) * np.clip((2.6 - np.abs(w @ d0)) / 1.2, 0, 1) * (w @ e0 > 0) * (np.linalg.norm(w, axis=1) < 5)
    k = (P - HEAD.c) @ HEAD.R / HEAD.s
    disp *= 1 - 0.7 * np.clip((k[:, 2] - 0.3) / 1.2, 0, 1) * (np.linalg.norm(k, axis=1) < 9)
    f.d[near] -= disp.astype(np.float32)


def harpoon(f):
    """Whaler's iron deep in the back, its line trailing into the sea; barnacles round it."""
    pick = config.fdm_pick
    b = BODY
    p = f.surface_point(b.p((-1.6, 0, 1.0)), b.R @ A(-0.15, 1, 0.1), 9)
    d = _n(A(-0.1, 0.72, 0.8))
    f.add(Torus(p, _n(b.R @ A(-0.2, 1, 0.1)), 0.85, pick(0.34, 0.45)), k=0.25)  # healed lip of the wound
    f.add(Cone(p - d * 1.5, p + d * 3.2, pick(0.42, 0.56)), k=0.1)
    f.add(Cone(p + d * 3.0, p + d * 8.0, 0.66, 0.6), k=0.05)
    for t in (3.0, 3.5, 4.0):
        f.add(Torus(p + d * t, d, 0.66, pick(0.26, 0.36)), k=0.05)
    # splintered end
    for a in range(3):
        o = A(math.cos(2.1 * a), 0.2 * math.sin(a), math.sin(2.1 * a)) * 0.3
        f.add(Cone(p + d * 7.6 + o, p + d * (8.6 + 0.45 * a) + o * 1.3, 0.4, pick(0.28, 0.5)), k=0.05)
    r = pick(0.36, 0.55)
    q = p + d * 3.5
    P = [q + A(0.5, 0.3, 0)]
    for x, z in ((-0.6, 1.0), (-1.2, -1.5), (-1.4, -4.5), (-1.8, -7.5)):  # down the back
        s = f.surface_point(b.p((x, 0, z)), b.R @ A(0, 1, 0), 9)
        P.append((s if s is not None else P[-1] + A(0, 0.5, -2.5)) + b.R @ A(0, 0.2, 0))
    P.append(A(P[-1][0] - 0.6, P[-1][1] + 1.6, 1.4))
    f.add(_limb(P, [r] * len(P), 8), k=0.06)
    rng = np.random.default_rng(12)
    for i in range(pick(26, 12)):
        x, z = (rng.normal(3.0, 1.1), rng.normal(1.2, 1.4)) if i % 2 else (rng.normal(-3.8, 0.9), rng.normal(-1.5, 1.5))
        v = b.R @ A(x * 0.12, 1, 0)
        s = f.surface_point(b.p((x, 0, z)), v, 8)
        if s is None:
            continue
        v = _n(v)
        k = rng.uniform(0.55, 0.95) if not config.FDM else 0.95
        f.add(Cone(s - v * 0.2, s + v * 0.55 * k, 0.8 * k, 0.5 * k), k=0.06)
        f.sub(Sphere(s + v * 1.15 * k, 0.4 * k), k=0.04)


# ------------------------------------------------------------------ skiff
WID, DEP = 5.0, 4.6


def _hull_w(x):
    return WID * np.clip(1 - np.clip(x / 11.3, 0, 1) ** 2.3, 0.02, 1)


def _sheer(x):
    return 4.9 + 0.022 * np.clip(x, 0, 12) ** 2


def _keel(x):
    return 0.012 * np.clip(x, 0, 12) ** 2.3


def skiff_ops(seed):
    pick = config.fdm_pick
    n = pick(5, 4)  # strakes a side
    rng = np.random.default_rng(seed)
    jag = rng.uniform(-2.2, 1.6, 2 * n)

    def loc(X, Y, Z):
        d = (X - B.c[0], Y - B.c[1], Z - B.c[2])
        return [B.R[0, i] * d[0] + B.R[1, i] * d[1] + B.R[2, i] * d[2] for i in range(3)]

    def shell(X, Y, Z):
        x, y, z = loc(X, Y, Z)
        w, g = _hull_w(x), _sheer(x)
        dep = g - _keel(x)
        a = np.arctan2(y / w, (g - z) / dep)  # 0 at the keel, +-pi/2 at the rail
        r = np.sqrt((y / w) ** 2 + ((g - z) / dep) ** 2)
        s = np.clip(np.abs(a) / (math.pi / 2) * n, 0, n - 1e-3)
        lap = pick(0.34, 0.36) * (1 - (s - np.floor(s))) - 0.12  # each strake laps over the one below
        ribs = 0.3 * np.clip(np.cos(x * 2 * math.pi / 2.7) * 3 - 1.8, 0, 1)
        d = (r - 1) * np.minimum(w, dep) * 0.8
        t = pick(0.46, 0.74)
        wall = np.maximum(d - t - lap, -d - t - ribs)
        i = (np.floor(s) + n * (y > 0)).astype(int)
        end = -7.0 + jag[i] + 0.8 * np.abs(((s % 1) * 2.0) % 1 - 0.5) * 2 + 0.25 * np.sin(9 * s)
        wall = np.maximum(wall, np.maximum(_keel(x) - 0.75 - z, np.abs(y) - w - 0.95))
        return smax(smax(wall * 0.85, (z - g), 0.1), np.maximum(end - x, x - 11.2) * 0.8, 0.1)
    lo, hi = B.p((1.5, 0, 3.5)) - 13, B.p((1.5, 0, 3.5)) + 13
    o = [("add", Func(shell, lo, hi), 0.0)]
    for s in (-1, 1):  # rails
        xs = np.linspace(-6.6 + 1.4 * (s > 0), 10.9, 12)
        o.append(("add", _limb([B.p((x, s * (_hull_w(x) + 0.12), _sheer(x))) for x in xs], [0.55] * 12, 3), 0.08))
    o.append(("add", _limb([B.p((x, 0, _keel(x) - 0.45)) for x in (-6.5, -2.0, 2.0, 6.0, 8.8)], [0.6] * 5, 5), 0.1))  # keel
    o.append(("add", _limb([B.p((8.6, 0, _keel(8.6) - 0.1)), B.p((10.6, 0, 2.9)), B.p((11.4, 0, 5.4)), B.p((11.7, 0, 9.0))], [0.6, 0.62, 0.66, 0.72], 6), 0.12))  # stem
    o.append(("add", B.box((3.2, 0, 3.7), (1.15, 4.6, 0.42), 0.12), 0.05))  # thwart
    o.append(("add", B.box((8.6, 0, 5.4), (1.7, 1.55, 0.4), 0.12), 0.1))  # foredeck
    o.append(("add", Torus(B.p((8.6, 0, 6.1)), B.R @ A(0, 1, 0), 0.7, pick(0.3, 0.46)), 0.06))  # mooring ring
    # painter: a line made fast to the ring, over the bow and into the sea
    r = pick(0.33, 0.55)
    o.append(("add", _limb([B.p(v) for v in ((8.6, 0.6, 6.2), (9.7, 1.3, 6.1), (10.3, 2.2, 5.0), (9.3, 3.2, 2.2), (8.0, 4.1, -0.6), (6.6, 4.8, -2.6))], [r] * 6, 6), 0.06))
    # bottom boards: hide the bilge and carry the man's heels
    for y in (-1.5, 0.0, 1.5):
        o.append(("add", B.box((-0.6 + 0.4 * y, y, 1.15), (5.6, 0.66, 0.5), 0.1), 0.04))
    # sprung planks at the break
    for y, z, dy, dz, ln in ((-4.6, 3.4, -0.35, 0.25, 4.4), (4.4, 2.2, 0.45, 0.1, 4.0), (1.4, 0.7, 0.15, 0.55, 3.6)):
        d = _n(B.R @ A(-1, dy, dz))
        p = B.p((-5.0, y, z))
        M = basis(d, B.R[:, 2])
        o.append(("add", Box(p + d * ln / 2, (pick(0.42, 0.68), 0.8, ln / 2), 0.1, M), 0.05))
        for j in (-1, 0, 1):
            q = p + d * (ln - 0.3) + M[:, 1] * 0.5 * j
            o.append(("add", Cone(q, q + d * (0.9 + 0.5 * (j == 0)), pick(0.38, 0.6), pick(0.25, 0.54)), 0.04))
    return o


# ------------------------------------------------------------------ fisherman
def man(f):
    """Thrown back on the thwart, heels braced, both hands on the oar."""
    pick = config.fdm_pick
    L, s = MAN, MAN.s
    neck = L.p((0, 2.5, 7.9))
    chest = L.p((0, 1.9, 5.3))
    f.add(_limb([L.p((0, 0.2, 0.9)), L.p((0, 1.0, 3.0)), chest, L.p((0, 2.4, 7.0))], [2.2 * s, 2.1 * s, 2.35 * s, 1.6 * s], 6), k=0.2)
    sh = {k: L.p((k * 2.55, 2.0, 6.6)) for k in (-1, 1)}
    f.add(_limb([sh[-1], L.p((0, 2.3, 7.0)), sh[1]], [1.35 * s, 1.5 * s, 1.35 * s], 5), k=0.5)
    # smock skirt over the lap
    f.add(L.ell((0, -0.3, 0.7), (2.7, 2.3, 1.5)), k=0.5)
    for i in range(pick(7, 4)):  # drag folds across the smock
        a = -1.1 + 2.2 * i / (pick(7, 4) - 1)
        P = [f.surface_point(L.p((0, 0.9 + 0.23 * z, z)), L.R @ A(math.sin(a + 0.09 * z), -math.cos(a + 0.09 * z), 0), 5) for z in (0.8, 2.4, 4.2, 5.6)]
        if all(p is not None for p in P):
            f.sub(_limb(P, [0.1, 0.24, 0.24, 0.08], 5), k=0.18)
    ring = [f.surface_point(L.p((0, 0.7, 2.0)), L.R @ A(math.cos(a), math.sin(a), 0.1), 5) for a in np.linspace(0, 2 * math.pi, 17)]
    f.add(_limb(ring, [pick(0.34, 0.46)] * 17, 3), k=0.08)  # rope belt
    # legs: breeches to the knee, bare feet braced on the boards
    for k, kn, an in ((-1, (-2.0, -3.9, 3.0), (-2.3, -6.6, -0.7)), (1, (2.4, -3.3, 4.2), (2.3, -5.6, -0.4))):
        hip, kn, an = L.p((k * 1.25, -0.2, 0.5)), L.p(kn), L.p(an)
        f.add(_folded([hip, (hip + kn) / 2, kn, kn * 0.72 + an * 0.28], [1.7 * s, 1.6 * s, 1.35 * s, 1.45 * s], [0.1, 0.16, 0.12, 0.2], 7, 0.3, k, 8, 0.25), k=0.4)
        f.add(_limb([kn, kn * 0.55 + an * 0.45, an], [1.0 * s, 1.02 * s, 0.68 * s], 6), k=0.12)
        body, det = bare_foot_ops(an, L.R @ A(0.12 * k, -1, 0), an[2] - 1.15, 0.9)
        f.apply_ops(body + ([] if config.FDM else det))
    # arms
    for k, t, pole in ((-1, 0.40, (0, 0.2, -1)), (1, 0.16, (0.9, 0.3, -0.5))):
        c = oar(t)
        d = _n(OAR1 - OAR0)
        el, wr = two_bone(sh[k], c, 4.5 * s, 4.7 * s, L.R @ A(k * 0.5 + pole[0], pole[1], pole[2]))
        out = _n(el - c)
        f.add(_folded([sh[k], (sh[k] + el) / 2, el, el * 0.7 + wr * 0.3], [1.35 * s, 1.3 * s, 1.15 * s, 1.2 * s], [0.08, 0.14, 0.12, 0.16], 7, 0.5, k, 8, 0.25), k=0.35)
        w = c + out * 1.1
        f.add(_limb([el, el * 0.6 + w * 0.4, w], [0.9 * s, 0.98 * s, 0.68 * s], 5), k=0.12)
        f.apply_ops(grip_ops(c, d, out, 0.55, 0.98, 1))
    # head: thrown back, yelling
    H = Local(L.p((0, 2.0, 10.0)), L.R @ rot_matrix(-24, 0, 6), 0.9)
    f.add(Cone(neck - A(0, 0, 0.6), H.p((0, 0.4, -1.0)), 1.2 * s, 1.15 * s), k=0.3)
    body, det, _ = head_ops({"hs": H.s, "head": H.c, "Rh": H.R}, hair="none", jaw=1.0, age=1.0)
    f.apply_ops(body + det)
    f.add(H.ell((0, -1.35, -2.35), (1.1, 0.95, 0.75)), k=0.25)
    f.sub(H.ell((0, -2.35, -1.75), (pick(0.62, 0.58), 0.8, pick(0.72, 0.6))), k=0.08)
    for k in (-1, 1):
        f.add(rod([H.p((k * 0.3, -2.22, 0.95)), H.p((k * 0.8, -2.1, 0.95)), H.p((k * 1.3, -1.65, 0.5))], [0.25, 0.28, 0.22], 4), k=0.08)
    rng = np.random.default_rng(5)
    for row, n in ((0, 11), (1, 9)):  # beard
        for i in range(n):
            a = math.radians(-105 + 210 * (i + 0.5 * row) / (n - 0.5))
            if abs(a) < (0.55 if row else 0.35) and row:
                continue
            p = A(1.35 * math.sin(a), -0.4 - 1.35 * math.cos(a), -1.5 - 1.2 * math.cos(a) ** 2 + 0.45 * row)
            e = p + A(0.5 * math.sin(a), -0.35 * math.cos(a) + 0.35, -1.3 * rng.uniform(0.8, 1.2))
            f.add(rod([H.p(p), H.p((p + e) / 2 + A(0, -0.15, 0)), H.p(e)], [0.44, 0.42, 0.26], 4), k=pick(0.08, 0.3))
    for i in range(pick(13, 8)):  # hair under the cap
        a = math.radians(-125 + 250 * i / (pick(13, 8) - 1)) + math.pi
        p = A(1.7 * math.sin(a), 0.35 - 1.95 * math.cos(a), 0.5)
        if p[1] < -0.9:
            continue
        e = p + A(0.45 * math.sin(a), 0.5, -1.7 - 0.3 * (i % 2))
        f.add(rod([H.p(p), H.p((p + e) / 2 + A(0.25 * math.sin(a), 0.2, 0)), H.p(e)], [0.48, 0.46, 0.3], 5), k=0.12)
    # knitted cap with a turned-up brim
    f.add(H.ell((0, 0.45, 1.2), (2.05, 2.3, 1.95), rot_matrix(-16, 0, 0)), k=0.05)
    f.add(H.ell((0.1, 1.5, 2.3), (1.3, 1.5, 1.0), rot_matrix(-30, 0, 0)), k=0.6)
    for k in (0.0, 0.62):
        P = [H.p((1.98 * math.sin(a), 0.3 - 2.2 * math.cos(a), 0.92 + k + 0.62 * math.cos(a) * 0.55)) for a in np.linspace(0, 2 * math.pi, 17)]
        f.add(_limb(P, [pick(0.4, 0.48)] * 17, 3), k=0.05)
    if not config.FDM:
        for i in range(26):  # ribbing of the turn-up
            a = 2 * math.pi * i / 26
            q = A(2.42 * math.sin(a), 0.3 - 2.64 * math.cos(a), 0.92 + 0.34 * math.cos(a))
            f.sub(Cone(H.p(q - A(0, 0, 0.3)), H.p(q + A(0, 0, 0.95)), 0.11), k=0.05)
    # the oar
    d = _n(OAR1 - OAR0)
    f.add(Cone(OAR0 - d * 2.2, oar(0.78), 0.55, 0.55), k=0.05)
    f.add(Cone(OAR0 - d * 2.4, OAR0 - d * 1.2, 0.78), k=0.05)
    M = np.stack([_n(np.cross(d, HEAD.R[:, 1])), np.cross(d, _n(np.cross(d, HEAD.R[:, 1]))), d], 1)  # flat between the jaws
    c, ln = (oar(0.72) + OAR1) / 2, np.linalg.norm(OAR1 - oar(0.72)) / 2
    f.add(Ellipsoid(c + d * 0.6, (1.45, pick(0.42, 0.7), ln + 0.8), M), k=0.3)
    f.add(Cone(oar(0.7), OAR1, 0.55, 0.42), k=0.15)
    if not config.FDM:  # splitting under the teeth
        for x in (-0.6, 0.5):
            f.sub(Cone(c + M[:, 0] * x - M[:, 1] * 0.45 - d * 0.5, c + M[:, 0] * x * 0.8 - M[:, 1] * 0.45 + d * 2.0, 0.12), k=0.04)


# ------------------------------------------------------------------ sea
WL, WR = A(7.4, 10.4), A(8.4, 7.9)  # the body at the waterline: centre and half axes


def _net_c(X, Y):
    """Distance-like coordinate of the net's outline: < 1 inside."""
    x, y = X - 6.4, Y + 14.6
    a = np.arctan2(y, x)
    return np.hypot(x / 8.4, y / 5.0) / (1 + 0.1 * np.sin(3 * a + 1) + 0.06 * np.sin(5 * a))


def sea_top(seed):
    n1, n2, n3 = Noise2(6.0, seed), Noise2(1.6, seed + 1), Noise2(3.0, seed + 2)
    R = base_dims(META["diam"])[2]

    def top(X, Y):
        q = np.hypot((X - WL[0]) / WR[0], (Y - WL[1]) / WR[1])
        a = np.arctan2(Y - WL[1], X - WL[0])
        s = (q - 1) * 8.1
        z = 1.9 + 0.7 * np.sin(0.5 * Y - 0.25 * X + 1.4 * n1(X, Y)) + 0.13 * n2(X, Y)
        # crests: sharpened ripples running out from the breach
        w = np.sqrt(np.sin(s * 0.62 + 0.8 * n1(X, Y) + 0.4 * np.sin(4 * a)) ** 2 + 0.012)
        z = z + 1.7 * np.clip(1 - w, 0, 1) ** 1.5 * np.exp(-np.clip(s, 0, None) / 14)
        z = z + (1.8 + 0.5 * np.sin(7 * a) + 0.3 * np.sin(17 * a + 1)) * np.exp(-(s / 1.6) ** 2)  # the thrown-up lip
        z = z + 0.35 * np.abs(n3(1.6 * X, 1.6 * Y)) * np.exp(-((s - 1) / 3.0) ** 2)
        bx, by = B.p((4, 0, 0))[:2]
        z = z + 1.3 * np.exp(-(((X - bx) / 6) ** 2 + ((Y - by) / 5) ** 2))  # swell under the bow
        c = _net_c(X, Y)
        z = z + 0.7 * np.clip((1.05 - c) / 0.25, 0, 1) * (0.9 + 0.5 * n3(X, Y))
        return z * np.clip((R - np.hypot(X, Y)) / 1.4, 0.2, 1) ** 0.5
    return top


def sea_ops(top, seed):
    pick = config.fdm_pick
    R = base_dims(META["diam"])[2]
    p, w = pick(1.55, 2.7), pick(0.17, 0.38)

    def fn(X, Y, Z):
        h = top(X, Y)
        c = _net_c(X, Y)
        u, v = (X + 0.35 * np.sin(0.8 * Y), Y + 0.35 * np.sin(0.7 * X))
        d = np.minimum(np.abs(((u + v) / 1.414) % p - p / 2), np.abs(((u - v) / 1.414) % p - p / 2))
        h = h + pick(0.3, 0.42) * np.clip((w + 0.16 - d) / 0.16, 0, 1) * (c < 1)
        return (Z - h) * 0.6
    o = [("add", Func(fn, (-R, -R, -0.7), (R, R, 7.5)), 0.0)]
    at = lambda x, y: A(x, y, float(np.squeeze(top(A([x]), A([y])))))  # noqa: E731
    # head rope and corks round the edge of the net
    E = []
    for t in np.linspace(0, 2 * math.pi, 41):
        r = 1 + 0.1 * math.sin(3 * t + 1) + 0.06 * math.sin(5 * t)
        E.append((6.4 + 8.4 * r * math.cos(t) * 0.98, -14.6 + 5.0 * r * math.sin(t) * 0.98))
    E = [e if math.hypot(*e) < R - 1.0 else tuple(A(e) * (R - 1.0) / math.hypot(*e)) for e in E]
    P = [at(*e) + A(0, 0, 0.15) for e in E]
    o.append(("add", _limb(P, [pick(0.33, 0.5)] * 41, 3), 0.08))
    for i in range(1, 41, pick(4, 6)):
        d = _n(P[min(i + 1, 40)] - P[i - 1])
        o.append(("add", Cone(P[i] - d * 0.55 + A(0, 0, 0.3), P[i] + d * 0.55 + A(0, 0, 0.3), 0.72), 0.05))
    # the catch
    for x, y, yaw, s, tilt in ((4.0, -16.0, 20, 1.0, 14), (8.6, -13.2, 130, 0.95, 22), (10.4, -16.6, -35, 1.05, 10), (3.2, -12.4, 200, 0.85, 18)):
        o += fish_ops(Local(at(x, y) + A(0, 0, 0.75 * s), rot_matrix(0, 0, yaw) @ rot_matrix(0, -tilt, 0) @ rot_matrix(62, 0, 0), s))
    return o


def fish_ops(L):
    """Herring along x (head at +x), its back toward +z."""
    pick = config.fdm_pick
    t = pick(0.36, 0.56)
    o = [("add", _limb([L.p((-2.3, 0, 0.1)), L.p((-0.8, 0, 0)), L.p((0.9, 0, 0)), L.p((2.2, 0, -0.05))], [0.42 * L.s, 0.8 * L.s, 0.88 * L.s, 0.5 * L.s], 6), 0.05),
         ("add", L.ell((0.1, 0, 0), (2.0, 0.72, 1.08)), 0.15)]
    for s in (-1, 1):
        o.append(("add", L.cone((-2.2, 0, 0), (-3.4, 0, s * 1.05), 0.42, t), 0.12))
    o.append(("add", L.ell((-0.1, 0, 1.1), (0.85, t, 0.55), rot_matrix(0, 15, 0)), 0.08))
    for s in (-1, 1):
        o.append(("sub", L.sphere((1.85, s * 0.68, 0.18), 0.22), 0.04))
        if not config.FDM:
            o.append(("sub", _limb([L.p((1.25, s * 0.85, 0.75)), L.p((1.02, s * 0.95, 0)), L.p((1.25, s * 0.85, -0.7))], [0.1] * 3, 4), 0.05))
    return o


def crown_ops(top, seed):
    """The sheet of water thrown up round the breach: a flaring wall torn into points, drops breaking off them."""
    pick = config.fdm_pick
    rng = np.random.default_rng(seed)
    n = pick(17, 11)
    at = np.sort((np.arange(n) + rng.uniform(-0.28, 0.28, n)) * 2 * math.pi / n)
    hs = rng.uniform(3.6, 6.4, n) * np.where(np.arange(n) % 3 == 0, 1.25, 0.85)
    wd = 2 * math.pi / n * rng.uniform(0.5, 0.75, n)
    z0 = 1.8

    def height(a):
        h = 1.7 + 0.35 * np.sin(5 * a + 1)
        for a0, hh, w in zip(at, hs, wd):
            u = np.abs((a - a0 + math.pi) % (2 * math.pi) - math.pi) / w
            h = np.maximum(h, hh * np.clip(1 - u, 0, 1) ** 1.35 + 1.0)
        return h

    def flare(q):
        return 0.075 * np.clip(q, 0, 9) ** 1.75

    def fn(X, Y, Z):
        x, y = X - WL[0], Y - WL[1]
        a = np.arctan2(y / WR[1], x / WR[0])
        s = (np.hypot(x / WR[0], y / WR[1]) - 1) * 8.1
        q = Z - z0
        t = np.interp(q, (0, 2, 5, 9), (1.0, 0.72, pick(0.42, 0.6), pick(0.36, 0.56)))
        t = t + pick(0.13, 0.08) * np.sin(23 * a + 0.5 * q)  # streaks running up the sheet
        return smax((np.abs(s - flare(q)) - t) * 0.8, (q - height(a)) * 0.55, 0.3)
    m = 5.0
    o = [("add", Func(fn, (WL[0] - WR[0] - m, WL[1] - WR[1] - m, -0.5), (WL[0] + WR[0] + m, WL[1] + WR[1] + m, 11.5)), 0.5)]
    tip = pick(0.33, 0.56)
    for a, h in zip(at, hs):  # threads drawn out of the points
        q = h * 0.86
        e = lambda s, z: A(WL[0] + WR[0] * (1 + s / 8.1) * math.cos(a), WL[1] + WR[1] * (1 + s / 8.1) * math.sin(a), z0 + z)  # noqa: E731
        ln = rng.uniform(0.9, 1.9)
        P = [e(flare(q - 1), q - 1), e(flare(q + 0.6), q + 0.6), e(flare(q + 0.6) + 0.5 * ln, q + 0.6 + 0.75 * ln)]
        if math.hypot(*P[-1][:2]) > 22.6:
            continue
        o.append(("add", _limb(P, [0.6, 0.46 if not config.FDM else 0.6, tip], 5), 0.3))
        o.append(("add", Sphere(P[-1], tip * rng.uniform(1.2, 1.55)), 0.15))
    for i in range(pick(60, 20)):  # foam beads
        a = rng.uniform(0, 2 * math.pi)
        q = rng.uniform(1.2, 1.55)
        x, y = WL[0] + WR[0] * q * math.cos(a), WL[1] + WR[1] * q * math.sin(a)
        if math.hypot(x, y) < 22.5 and _net_c(x, y) > 1.1:
            o.append(("add", Sphere((x, y, float(np.squeeze(top(A([x]), A([y])))) + 0.1), rng.uniform(0.36, 0.72)), 0.12))
    return o


def pour(f, F, top, spots):
    """Water running off a flipper in ropes, down to the sea."""
    pick = config.fdm_pick
    for t, y in spots:
        p = F.p(t, y)
        x0, y0 = p[0], p[1]
        r = math.hypot(x0, y0)
        g = A(x0, y0) * min(1, 22.4 / r)
        z = float(np.squeeze(top(A([g[0]]), A([g[1]]))))
        P = [p + A(0, 0, 0.1)]
        for k in np.linspace(0.12, 1, 7):
            w = 0.28 * math.sin(6 * k + 9 * t)
            P.append(A(x0 + (g[0] - x0) * k + w, y0 + (g[1] - y0) * k + 0.6 * w, p[2] + (z - 0.3 - p[2]) * k))
        o = pick(0.46, 0.62)
        f.add(_limb(P, [0.62, o * 1.2, o, o * 1.15, o * 0.95, o * 1.15, o * 1.2, 1.1], 5), k=0.3)
        c = A(g[0], g[1], z + 0.15)  # rings where it lands
        f.add(Ellipsoid(c, (1.5, 1.5, 0.8)), k=0.4)
        if math.hypot(g[0], g[1]) < 21.4:
            f.add(Torus(c, (0, 0, 1.0), 1.75, pick(0.34, 0.5)), k=0.25)


def wreck_ops(top):
    """The stern board, broken off with a yard of planking, and a keg."""
    pick = config.fdm_pick
    o = []
    z = float(np.squeeze(top(A([17.6]), A([-6.6]))))
    K = Local((17.6, -6.8, z + 1.5), rot_matrix(0, 0, 38) @ rot_matrix(74, 0, 0), 1.0)

    def keg(X, Y, Z):
        d = (X - K.c[0], Y - K.c[1], Z - K.c[2])
        x, y, q = (K.R[0, i] * d[0] + K.R[1, i] * d[1] + K.R[2, i] * d[2] for i in range(3))
        r = np.hypot(x, y)
        a = np.arctan2(y, x)
        stave = pick(0.16, 0.0) * np.clip(1 - np.abs(((a / (2 * math.pi) * 14) % 1) - 0.5) / 0.09, 0, 1)
        side = r - (2.45 - 0.045 * q * q) + stave
        ends = np.abs(q) - np.where(r < 1.6, 2.75, 3.2)  # heads sunk below the chimes
        return np.maximum(side, ends) * 0.85
    o.append(("add", Func(keg, K.c - 4.6, K.c + 4.6), 0.05))
    for q, r in ((-2.6, 2.2), (-1.2, 2.42), (1.2, 2.42), (2.6, 2.2)):
        o.append(("add", Torus(K.p((0, 0, q)), K.R[:, 2], r, pick(0.28, 0.4)), 0.04))
    # stern board, riding upright on the swell
    x, y = -2.6, -19.2
    z = float(np.squeeze(top(A([x]), A([y]))))
    S = Local((x, y, z + 1.2), rot_matrix(0, 0, -14) @ rot_matrix(-24, 9, 0), 1.0)
    t = pick(0.5, 0.78)
    for i, (w, x0) in enumerate(((2.7, 0.0), (3.5, 0.0), (4.0, 0.0))):
        o.append(("add", S.box((x0, 0.12 * i, -1.6 + 1.5 * i), (w, t, 0.8), 0.12), 0.03))
    o.append(("add", S.box((0, 0, 2.5), (4.3, t + 0.25, 0.4), 0.15), 0.05))
    o.append(("sub", S.sphere((0, 0, 2.95), 0.85), 0.06))  # sculling notch
    for s in (-1, 1):
        o.append(("add", S.cone((s * 2.2, 0.8, -2.0), (s * 3.2, 0.8, 2.0), 0.5), 0.05))
        o.append(("add", S.box((s * 3.7, 1.7, 1.2), (t * 0.9, 1.6, 0.8), 0.1, rot_matrix(0, s * 14, s * 8)), 0.05))
    return o


def build(seed=2091):
    global HEAD_TOP
    f = new_field(META["diam"], 41.0, config.fdm_pick(0.142, 0.15))
    ops = body_ops()
    F = flippers()
    ops += [("add", q, 1.1) for q in F]
    soft, hard = head_parts()
    f.apply_ops(ops + soft)
    HEAD_TOP = float(f.axes()[2][np.nonzero((f.d < 0).any((0, 1)))[0][-1]])  # before the skin's relief
    skin(f, seed, F)
    f.apply_ops(hard)
    harpoon(f)
    top = sea_top(seed)
    for q, spots in ((F[0], ((0.92, 0.6), (0.6, 0.93))), (F[1], ((0.92, 0.6), (0.6, 0.93)))):
        pour(f, q, top, spots)
    f.apply_ops(skiff_ops(seed))
    man(f)
    g = new_field(META["diam"], 12.0, config.fdm_pick(0.142, 0.15))
    g.apply_ops(sea_ops(top, seed) + crown_ops(top, seed) + wreck_ops(top))
    s = (slice(None), slice(None), slice(0, g.d.shape[2]))
    f.d[s] = -smax(-f.d[s], -g.d, 0.2)
    return finish(f, META["diam"])


def measure_height(m):
    """Top of the neck's arch above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/plesiosaurus.py",
#  "items": [
#   {"id": "detail:plesiosaurus", "name": "Plesiosaurus", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.5, "preview": "dnd-minis/previews/detail/plesiosaurus.jpg", "hp": 68, "armor_class": 13, "challenge": 2.0, "stat_block": "Plesiosaurus (SRD 5.1)", "engraved": "HP 68",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["coast", "water"],
#     "features": ["barnacles", "broken boat", "fisherman", "fishing net", "flippers", "harpoon", "long neck", "marine reptile", "needle teeth", "tail", "waves"],
#     "pose": ["breaching through a fishing skiff, neck looped overhead, biting at the fisherman's oar"],
#     "race": ["plesiosaurus"],
#     "role": ["sea hunter"],
#     "weapons": ["bite"]}}
#  ]}
# ///

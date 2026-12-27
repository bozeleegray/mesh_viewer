"""Jaguar Warrior (#1827), Medium NPC, 25 mm base: a temple gate guard in a full jaguar suit, his face looking out through its jaws.

He lunges with his left foot up on a fallen gate stone, the feather-fringed shield thrust forward and the obsidian-edged
club drawn back over the right shoulder. The suit is one skin (torso profile in a leaning frame, legs, sleeves, hood)
that takes the rosettes before anything is worn over it; the hood's jaws are then cut open and the face set inside.

Base: flagstones, the gate stone carved with a fanged mask, broad leaves, a snapped arrow.

Townsfolk NPC; the SRD has no jaguar warrior, so the base carries the Tribal Warrior stand-in (HP 11).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise3, Sphere, field_from_ops, frame, rot_matrix, smax
from detailed.bandit_kit import grip_ops, head_ops
from detailed.biped import grad, strap
from detailed.canine import _n
from detailed.cultist import fold_path
from detailed.folk import Torus
from detailed.human import Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.undead import Tube, spline

META = {"name": "Jaguar Warrior", "diam": 25.0, "size": "M", "height": 25.5, "color": (150, 118, 70)}
TAGS = {"category": "npc", "creature_type": "humanoid", "race": "human", "role": "jaguar warrior", "armor": "hide",
        "weapons": ["obsidian-edged club"], "gear": ["feather-fringed shield", "snapped arrow"],
        "features": ["jaguar suit", "jaguar-head helm", "feather crest", "loincloth", "wrist bands", "carved stone", "leaves"],
        "pose": "lunging from a carved stone, shield forward, club drawn back"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
CROWN = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


T = Local(V(-0.6, 1.5, 10.4), rot_matrix(17, 3, -16))  # torso frame: origin between the hips
HEAD_R = rot_matrix(4, -3, -3)
HEAD_C = T.p((0.0, -1.0, 12.3))
HS = 1.04
L_H = Local(HEAD_C, HEAD_R, HS)
STONE = Local(V(3.6, -4.7, 1.0), rot_matrix(-3, 2, 14))  # the fallen gate stone
STONE_E = (3.9, 2.9, 1.55)

# rows: z, half-width x, half-depth y, centre y
TORSO = np.array([(-2.2, 2.4, 2.1, 0.1), (-0.4, 2.8, 2.3, 0.1), (1.8, 2.5, 2.0, 0.0), (4.0, 2.8, 2.1, -0.05), (6.0, 3.35, 2.35, -0.1),
                  (7.5, 3.3, 2.05, 0.05), (8.7, 2.3, 1.7, 0.1), (9.6, 1.7, 1.6, 0.0)])


class Torso(Func):
    def __init__(self):
        self.f = [PchipInterpolator(TORSO[:, 0], TORSO[:, i]) for i in range(1, 4)]
        super().__init__(self._d, T.p((0, 0, 3.7)) - 7.4, T.p((0, 0, 3.7)) + 7.4)

    def _d(self, X, Y, Z):
        d = [A - c for A, c in zip((X, Y, Z), T.c)]
        x, y, z0 = (T.R[0, i] * d[0] + T.R[1, i] * d[1] + T.R[2, i] * d[2] for i in range(3))
        z = np.clip(z0, TORSO[0, 0], TORSO[-1, 0])
        rx, ry, cy = (p(z) for p in self.f)
        yy = y - cy
        th, r = np.arctan2(x, -yy), np.sqrt(x * x + yy * yy)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        return smax(0.85 * (r - rc), np.maximum(TORSO[0, 0] - z0, z0 - TORSO[-1, 0]), 0.2)


def on_torso(f, deg, z):
    a = math.radians(deg)
    q = f.surface_point(T.p((0, 0, z)), T.R @ np.array([math.sin(a), -math.cos(a), 0]), t_max=4.6)
    return q, (None if q is None else grad(f, q))


# ------------------------------------------------------------------ limbs
STEP = STONE.p((0.1, 0.0, STONE_E[2]))  # where the front sole rests
LEG = {}
for _s, _hip, _ank, _R, _pole in ((1, (1.45, -0.1, -0.3), STEP + np.array([0.1, 1.1, 1.62]), rot_matrix(-3, 2, 6), (0.35, -1, 0.2)),
                                  (-1, (-1.45, 0.1, -0.3), V(-4.5, 6.5, 2.75), rot_matrix(24, 0, -30), (-0.55, -1, 0.0))):
    _h = T.p(_hip)
    _k, _a = two_bone(_h, _ank, 5.5, 5.2, _pole)
    LEG[_s] = (_h, _k, _a, _R)

C_DIR = _n((-0.3, 0.34, 0.9))  # the club, from the fist to its tip
SH_N = _n((0.42, -0.88, 0.12))  # the shield's face
SH_C = V(6.5, -6.0, 15.2)
SH_R = 3.75
SH_M = np.stack([_n(np.cross(UP, SH_N)), _n(np.cross(SH_N, np.cross(UP, SH_N))), SH_N], 1)  # x across, y up, z out
SH = Local(SH_C, SH_M @ rot_matrix(0, 0, -12))
FIST = {-1: V(-7.4, 2.6, 20.6), 1: SH_C - SH_N * 1.75}
ARM = {}
for _s, _pole in ((-1, (-1.0, -0.1, -0.75)), (1, (0.9, 0.5, -0.9))):
    _S = T.p((_s * 3.35, 0.0, 7.5))
    ARM[_s] = (_S, *two_bone(_S, FIST[_s], 4.9, 5.0, _pole))


def limb(f, a, b, c, ra, rb, rc, belly_a, belly_b):
    """Two muscled segments under the pelt: a to b to c, with bellies as (offset along, offset toward the flexor side, radius)."""
    u, w = _n(b - a), _n(c - b)
    fl = _n(_n(a - b) + _n(c - b))  # inside of the joint
    parts = [Cone(a, b, ra, rb), Sphere(b - fl * 0.15, rb * 1.04), Cone(b, c, rb, rc)]
    for (t, o, r), p, d in ((belly_a, a, u), (belly_b, b, w)):
        parts.append(Ellipsoid(p + d * t + fl * o, (r, r, r * 1.55), np.stack(frame(d), 1)))
    f.add(Union(parts, 0.35), k=0.55)
    # the pelt creases across the bend
    s = _n(np.cross(fl, w))
    for p, ax, t0, rr in ((b, w, 0.7, 0.34), (b, u, -0.7, 0.34), (b, u, -1.6, 0.26), (b, w, 1.5, 0.24)):
        m = _n(fl - ax * (fl @ ax))
        aa = np.linspace(-1.2, 1.2, 9)
        fold_path(f, [p + ax * t0] * 9, [m * math.cos(t) + s * math.sin(t) for t in aa], rr, rr * 0.6, 0.2, t_max=3.0)


def suit(f):
    f.add(Torso(), k=0.0)
    for sx in (-1, 1):  # chest, belly line and shoulder blades read through the pelt
        f.add(Ellipsoid(T.p((sx * 1.4, -1.75, 6.4)), (1.45, 0.8, 1.05), T.R), k=0.3)
        f.add(Ellipsoid(T.p((sx * 1.6, 1.7, 6.4)), (1.2, 0.6, 1.5), T.R), k=0.4)
        h, k, a, _ = LEG[sx]
        f.add(Ellipsoid(T.p((sx * 1.3, 1.3, -0.7)), (1.6, 1.5, 1.7), T.R), k=0.5)
        limb(f, h, k, a + _n(k - a) * 0.5, 2.05, 1.35, 0.95, (2.0, -0.25, 1.85), (1.5, 0.45, 1.4))
        S, E, W = ARM[sx]
        f.add(Ellipsoid(S, (1.75, 1.7, 1.75)), k=0.5)
        limb(f, S, E, W - _n(W - E) * 1.35, 1.35, 1.02, 0.85, (2.4, 0.25, 1.25), (1.3, 0.1, 1.2))
    f.sub(Cone(T.p((0, -2.65, 7.2)), T.p((0, -2.25, 2.0)), 0.25), k=0.3)
    f.sub(Cone(T.p((0, 2.5, 7.4)), T.p((0, 2.25, 2.4)), 0.25), k=0.35)
    f.add(Cone(T.p((0, 0, 8.4)), L_H.p((0, 0.4, -0.9)), 2.05, 2.0), k=0.6)  # the pelt runs unbroken from shoulders to hood


def hood(f):
    """The jaguar's head as a helm: skull, brows, muzzle, ears. Its mouth is opened later, in open_jaws."""
    L = L_H
    f.add(Union([L.ell((0, 0.35, 0.75), (2.65, 2.75, 2.75)), L.ell((0, 0.5, -1.2), (2.4, 2.35, 1.9)),
                 L.ell((0, -1.5, 2.55), (1.75, 1.6, 1.05)), L.ell((0, -2.7, 2.1), (1.4, 1.75, 0.88))], 0.55), k=0.5)
    for sx in (-1, 1):
        f.add(L.ell((sx * 0.68, -3.5, 1.78), (0.82, 0.88, 0.66)), k=0.15)  # whisker pads
        f.add(L.ell((sx * 1.3, -1.45, 3.05), (0.75, 0.85, 0.45), rot_matrix(12, sx * 22, sx * 15)), k=0.25)  # brow
        f.add(L.ell((sx * 2.35, -0.95, -0.2), (0.6, 0.95, 1.9), rot_matrix(6, 0, 0)), k=0.35)  # cheek, the hinge of the jaws
        # ear: a rounded cup
        E = Local(L.p((sx * 1.85, 0.55, 3.15)), HEAD_R @ rot_matrix(0, sx * 32, -sx * 18), HS)
        f.add(E.ell((0, 0, 0.35), (0.98, 0.58, 1.1)), k=0.15)
        f.sub(E.ell((0, -0.62, 0.55), (0.55, 0.4, 0.66)), k=0.12)


def rosettes(f, seed):
    """Broken rings with a dot in the middle, sunk into the pelt; plain spots on the lower limbs, head and in FDM."""
    rng = np.random.default_rng(seed)
    idx = np.argwhere(np.abs(f.d) < f.h * 0.6)
    pts = f.lo + f.h * idx[rng.permutation(len(idx))]
    limb_pts = [(LEG[s][1], LEG[s][2]) for s in (-1, 1)] + [(ARM[s][1], ARM[s][2]) for s in (-1, 1)]

    def small(p):
        if np.linalg.norm(p - HEAD_C) < 4.3 * HS:
            return True
        for a, b in limb_pts:
            t = np.clip((p - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1)
            if t > 0.12 and np.linalg.norm(p - a - (b - a) * t) < 2.0:
                return True
        return False
    fd = config.FDM
    kept, sp = np.zeros((0, 3)), []
    for p in pts[:40000]:
        s = small(p)
        gap = (config.fdm_pick(1.0, 1.5) if s else config.fdm_pick(1.5, 1.7))
        if len(kept):
            dd = np.linalg.norm(kept - p, axis=1)
            if np.any(dd < (gap + np.array([q[2] for q in sp])) / 2):
                continue
        kept = np.vstack([kept, p])
        sp.append((p, s, gap))
    for p, s, _ in sp:
        n = grad(f, p)
        u, v, _w = frame(n)
        if s or fd:
            r = config.fdm_pick(0.3, 0.42)
            f.sub(Ellipsoid(p + n * 0.06, (r, r * rng.uniform(0.75, 1.0), 0.24), np.stack([u, v, n], 1)), k=0.05)
            continue
        m, a0 = int(rng.integers(3, 5)), rng.uniform(0, 6.28)
        R = rng.uniform(0.48, 0.58)
        for i in range(m):
            aa = a0 + 2 * math.pi * i / m + np.linspace(0.32, 2 * math.pi / m - 0.32, 4)
            f.sub(Tube([p + n * 0.05 + R * (u * math.cos(a) + v * math.sin(a)) for a in aa], [0.19] * 4), k=0.05)
        if rng.random() < 0.6:
            f.sub(Sphere(p + n * 0.06, 0.17), k=0.04)


def open_jaws(f):
    """Cut the mouth open round the face, then lips, fangs, lower jaw, nose and eyes."""
    global CROWN
    L, rf, fd = L_H, config.r_feature, config.FDM
    f.sub(L.ell((0, -2.6, -0.95), (2.1, 2.7, 2.2)), k=0.15)
    body, det, _ = head_ops({"hs": HS * 0.98, "head": L.p((0, -0.35, -0.6)), "Rh": HEAD_R}, hair="none", jaw=1.05, ears=False)
    f.apply_ops([(o, p, max(k, 0.0)) for o, p, k in body[1:] + det])
    F = Local(L.p((0, -0.35, -0.6)), HEAD_R, HS * 0.98)
    # war cry
    f.add(F.ell((0, -1.8, -1.6), (0.85, 0.6, 0.7)), k=0.2)
    f.sub(F.ell((0, -2.45, -1.55), (0.6, 0.6, 0.42)), k=0.06)
    if not fd:
        f.add(F.ell((0, -2.12, -1.25), (0.5, 0.16, 0.13)), k=0.02)  # upper teeth
    for sx in (-1, 1):
        f.add(Tube([F.p((sx * 0.22, -2.3, 0.38)), F.p((sx * 0.72, -2.2, 0.66)), F.p((sx * 1.25, -1.8, 0.62))], [rf(0.3), rf(0.28), rf(0.2)]), k=0.08)
        if not fd:
            f.sub(F.sphere((sx * 0.62, -2.24, -0.03), 0.12), k=0.03)
            for dz in (-0.75, -1.1):  # war paint, two bars on each cheek
                f.sub(Cone(F.p((sx * 0.85, -2.12, dz)), F.p((sx * 1.5, -1.5, dz + 0.1)), 0.1), k=0.04)
        f.add(F.ell((sx * 1.62, -0.7, -0.9), (0.34, 0.34, 0.34)), k=0.05)  # ear spool
    # rolled lip round the opening
    lip = [L.p((2.12 * math.sin(a), -1.2 - 1.0 * max(0, math.cos(a)) ** 1.5 - 1.0 * max(0, -math.cos(a)) ** 1.5, -0.88 + 2.18 * math.cos(a))) for a in np.linspace(0, 2 * math.pi, 41)]
    f.add(Tube(lip, [config.fdm_pick(0.36, 0.5)] * 41), k=0.12)
    # upper jaw: roof edge and teeth, the canines framing the brow
    for sx in (-1, 1):
        f.add(L.cone((sx * 0.98, -3.35, 1.5), (sx * 1.1, -3.3, 0.35), config.fdm_pick(0.42, 0.55), config.fdm_pick(0.28, 0.46)), k=0.05)
        for i, (x, y) in enumerate(((1.35, -2.55), (1.55, -1.85))):
            if not fd:
                f.add(L.cone((sx * x, y, 1.45), (sx * x, y + 0.05, 0.75), 0.36, 0.28), k=0.05)
    for x in (-0.45, 0, 0.45) if not fd else ():
        f.add(L.cone((x, -3.95 + abs(x) * 0.3, 1.4), (x, -3.92 + abs(x) * 0.3, 0.98), 0.29, 0.27), k=0.05)
    # lower jaw under the chin
    J = spline([L.p(q) for q in ((-2.2, -0.6, -1.7), (-1.9, -1.9, -3.0), (-1.05, -3.1, -3.5), (0, -3.5, -3.55), (1.05, -3.1, -3.5), (1.9, -1.9, -3.0), (2.2, -0.6, -1.7))], 6)
    f.add(Tube(J, np.interp(np.linspace(-1, 1, len(J)), [-1, 0, 1], [0.7, 0.62, 0.7])), k=0.2)
    f.add(L.ell((0, -1.7, -3.45), (1.7, 1.75, 0.6)), k=0.25)
    for sx in (-1, 1):
        f.add(L.cone((sx * 1.0, -3.1, -3.25), (sx * 1.15, -3.3, -2.1), config.fdm_pick(0.4, 0.55), config.fdm_pick(0.28, 0.46)), k=0.05)
        if not fd:
            f.add(L.cone((sx * 1.65, -2.2, -2.8), (sx * 1.72, -2.25, -2.2), 0.36, 0.28), k=0.05)
    for x in (-0.4, 0, 0.4) if not fd else ():
        f.add(L.cone((x, -3.45, -3.2), (x, -3.52, -2.8), 0.29, 0.27), k=0.05)
    # nose, muzzle folds, eyes
    f.add(L.ell((0, -4.28, 2.35), (0.62, 0.42, 0.42)), k=0.1)
    f.sub(Cone(L.p((0, -4.7, 2.15)), L.p((0, -4.5, 1.35)), 0.12), k=0.06)
    for sx in (-1, 1):
        f.sub(L.sphere((sx * 0.3, -4.66, 2.3), 0.15), k=0.05)
        f.add(L.sphere((sx * 1.02, -2.5, 3.02), config.fdm_pick(0.52, 0.56)), k=0.04)
        if not fd:
            f.sub(L.ell((sx * 1.1, -3.0, 3.1), (0.12, 0.17, 0.27)), k=0.03)
            f.add(Tube([L.p((sx * x, y, z)) for x, y, z in ((0.45, -2.85, 3.1), (0.95, -2.6, 3.52), (1.65, -2.1, 3.35))], [0.25, 0.32, 0.25]), k=0.08)
            for i in range(3):  # snarl
                f.sub(Cone(L.p((sx * (0.62 + 0.1 * i), -3.2 + 0.42 * i, 2.75 + 0.06 * i)), L.p((sx * (1.35 + 0.05 * i), -3.05 + 0.42 * i, 2.05)), 0.11), k=0.07)
            for i, (y, z) in enumerate(((-3.95, 1.85), (-3.6, 1.65), (-3.55, 2.0), (-3.2, 1.8))):
                q = f.surface_point(L.p((0, y, z)), HEAD_R @ np.array([sx, -0.15, 0]), t_max=2.2)
                if q is not None:
                    f.sub(Sphere(q, 0.12), k=0.03)
    CROWN = float(L.p((0, 0.35, 3.5))[2] - H)


class Feather(Func):
    """Flat feather along a curve: barbs combed off a raised quill. pts from root to tip, side the width direction."""

    def __init__(self, pts, side, half, t, barbs=True, w=(0.5, 0.85, 1.0, 0.8, 0.4)):
        self.Q = np.array(spline(pts, 5))
        s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(self.Q, axis=0), axis=1))]
        self.s, self.L = s, s[-1]
        self.side, self.t, self.b = _n(side), t, barbs
        self.W = PchipInterpolator([0, 0.3, 0.7, 0.9, 1.0], np.array(w) * half)
        super().__init__(self._d, self.Q.min(0) - half - 0.2, self.Q.max(0) + half + 0.2)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X, Y, Z], -1)
        best = np.full(X.shape, 1e3)
        for i in range(len(self.Q) - 1):
            a, b = self.Q[i], self.Q[i + 1]
            ln = np.linalg.norm(b - a)
            d = (b - a) / ln
            e = _n(self.side - d * (self.side @ d))
            n = np.cross(d, e)
            r = P - a
            t0 = r @ d
            t = np.clip(t0, 0, ln)
            x, y = r @ e, r @ n
            s = self.s[i] + t
            w = self.W(s / self.L)
            th = self.t * (1.0 - 0.3 * np.clip(np.abs(x) / w, 0, 1)) + (0.14 * np.exp(-(x / 0.2) ** 2) if self.b else 0.0)
            if self.b:
                th = th - 0.07 * (0.5 + 0.5 * np.cos((s + 0.8 * np.abs(x)) * 2 * math.pi / 0.62)) * np.clip(np.abs(x) / 0.25 - 0.6, 0, 1)
            q = smax(np.abs(y) - th, (np.abs(x) - w) * 0.9, 0.2)
            best = np.minimum(best, np.maximum(q, np.abs(t0 - t) - 0.12) if 0 < i < len(self.Q) - 2 else np.sqrt(np.maximum(q, 0) ** 2 + (t0 - t) ** 2) + np.minimum(q, 0))
        return best


def crest(f):
    """A fan of plumes rising from the back of the helm and sweeping behind it."""
    L = L_H
    n = config.fdm_pick(7, 5)
    for layer, (m, ln, w) in enumerate(((n, 5.6, config.fdm_pick(0.86, 1.15)), (n - 1, 3.4, config.fdm_pick(0.8, 1.1)))):
        for i in range(m):
            a = math.radians(108) * (i / (m - 1) - 0.5) * (1 if layer == 0 else 0.85)
            d = np.array([math.sin(a), 0, math.cos(a)])
            r0 = np.array([0, 2.05 - 0.55 * layer, 1.6]) + d * 0.7
            pts = [L.p(r0), L.p(r0 + d * ln * 0.45 + np.array([0, 0.35, 0])), L.p(r0 + d * ln * 0.8 + np.array([0, 1.0, 0])), L.p(r0 + d * ln + np.array([0, 1.9, -0.15]))]
            f.add(Feather(pts, HEAD_R @ np.array([math.cos(a), 0, -math.sin(a)]), w, config.fdm_pick(0.48, 0.64), not config.FDM), k=0.06)
    f.add(L.ell((0, 1.9, 1.75), (1.75, 1.0, 1.45)), k=0.25)
    for a in np.linspace(-1.25, 1.25, config.fdm_pick(9, 6)):  # beaded band where the quills are bound
        f.add(L.sphere((1.95 * math.sin(a), 0.75 + 0.15 * math.cos(a), 1.35 + 2.15 * math.cos(a)), config.fdm_pick(0.34, 0.5)), k=0.06)


# ------------------------------------------------------------------ what he wears over the suit
def feet(f):
    for sx, (hip, knee, ankle, R) in LEG.items():
        L = Local(ankle, R)  # sole at z = -1.62, toes along -y
        sh = _n(ankle - knee)
        f.add(Union([Cone(ankle - sh * 0.9, L.p((0, 0.1, -0.7)), 0.85, 0.82), L.ell((0, -1.0, -0.8), (0.95, 1.7, 0.68)), L.ell((0, 0.45, -0.95), (0.8, 0.8, 0.65))], 0.35), k=0.12)
        toes = ((-0.72, 0.42), (-0.24, 0.32), (0.13, 0.3), (0.47, 0.29), (0.8, 0.28)) if not config.FDM else ((-0.6, 0.52), (0.1, 0.5), (0.72, 0.5))
        for i, (x, r) in enumerate(toes):
            x *= sx  # big toe on the inside
            y = -2.75 + 0.75 * (i / (len(toes) - 1)) ** 1.5
            f.add(L.cone((x * 0.85, -1.7, -1.0), (x, y, -1.18), r, r * 0.95), k=0.06)
        e = config.fdm_pick(0.38, 0.5)
        f.add(Union([Disc(L.p((0, y, -1.62 - e)), L.p((0, y, -1.62 + e)), q, None, 0.1) for y, q in ((-2.3, 1.08), (-1.7, 1.15), (-1.1, 1.08), (-0.4, 0.98), (0.35, 0.98))], 0.12), k=0.04)
        # sandal: heel guard, instep thong, ankle tie
        f.add(L.box((0, 0.95, -0.95), (0.78, 0.42, 1.0), 0.25), k=0.15)
        for y0, z0 in ((-1.55, -0.42), (-0.6, 0.0)):
            f.add(Tube([L.p((1.08 * math.sin(a), y0 + 0.35 * math.cos(a), -1.25 + (z0 + 1.35) * max(0, math.cos(a)) ** 0.6)) for a in np.linspace(-1.57, 1.57, 11)], [config.fdm_pick(0.22, 0.32)] * 11), k=0.05)
        # hind paw of the pelt over the ankle: a furred cuff, claws hanging in front
        top = ankle - sh * 0.75
        f.add(Disc(top - sh * 0.7, top + sh * 0.35, 1.25, 1.42, 0.35), k=0.12)
        u, v, _w = frame(sh)
        fwd = _n(R @ np.array([0, -1.0, 0]) - sh * ((R @ np.array([0, -1.0, 0])) @ sh))
        sd = np.cross(sh, fwd)
        for a in ((-0.95, -0.32, 0.32, 0.95) if not config.FDM else (-0.75, 0.0, 0.75)):
            o = fwd * math.cos(a) + sd * math.sin(a)
            f.add(Ellipsoid(top + sh * 0.3 + o * 1.25, (0.45, 0.45, 0.5)), k=0.12)
            f.add(Cone(top + sh * 0.5 + o * 1.5, top + sh * 1.15 + o * 1.62, config.fdm_pick(0.33, 0.5), config.fdm_pick(0.27, 0.46)), k=0.04)


def belt(f):
    """Loincloth: a broad wrapped band, a knot, and long embroidered ends in front and behind."""
    fd = config.FDM
    pts = [on_torso(f, a, 0.9 + 0.15 * math.cos(math.radians(a))) for a in np.linspace(0, 360, 31)]
    rad = np.array([4.0 if q is None else np.linalg.norm(q - T.p((0, 0, 0.9))) for q, _ in pts][:-1])
    rad = np.minimum(rad, np.median(rad) * 1.3)
    for _ in range(4):  # an even band, bridging the hollows between hip and belly
        rad = 0.25 * np.roll(rad, 1) + 0.5 * rad + 0.25 * np.roll(rad, -1)
    pts = []
    for a, q in zip(np.linspace(0, 2 * math.pi, 31), np.r_[rad, rad[0]]):
        d = T.R @ np.array([math.sin(a), -math.cos(a), 0])
        pts.append((T.p((0, 0, 0.9 + 0.15 * math.cos(a))) + d * (q + 0.05), d))
    strap(f, pts, 1.7, config.fdm_pick(0.5, 0.6), k=0.06)
    if not fd:
        for dz in (-0.42, 0.42):
            f.sub(Tube([q + n * 0.4 + T.R[:, 2] * dz for q, n in pts], [0.12] * len(pts)), k=0.05)
    # Lower ends hang plumb from the belt, swung by the lunge
    for front in (True, False):
        q, n = on_torso(f, 0 if front else 180, 0.6)
        out = _n(np.array([n[0], n[1], 0]))
        sd = np.cross(UP, out)
        sw = 0.9 if front else -0.5
        P = [q - n * 0.35 + UP * 0.2, q + out * 0.75 - UP * 1.6 + sd * sw * 0.3, q + out * (1.0 if front else 1.2) - UP * 3.6 + sd * sw * 0.8, q + out * (0.75 if front else 1.7) - UP * 5.4 + sd * sw * 1.6]
        P = np.array(spline(P, 6))
        t = config.fdm_pick(0.42, 0.62)
        f.add(Feather([P[0], P[6], P[12], P[-1]], sd, 1.5, t, False, w=(0.55, 0.72, 0.9, 1.0, 1.0)), k=0.1)
        on = np.cross(_n(P[-1] - P[-4]), sd)
        on = _n(on if on @ out > 0 else -on)
        if not fd:  # stepped border and fringe
            for z, ww in ((-5, 1.2), (-3, 1.3)):
                f.sub(Cone(P[z] + on * (t + 0.05) - sd * ww, P[z] + on * (t + 0.05) + sd * ww, 0.13), k=0.05)
            c = (P[-5] + P[-3]) / 2
            for x in (-0.8, 0, 0.8):
                f.sub(Sphere(c + on * (t + 0.05) + sd * x, 0.2), k=0.04)
        for x in np.linspace(-1.2, 1.2, config.fdm_pick(6, 3)):
            d = _n(P[-1] - P[-3])
            f.add(Cone(P[-1] + sd * x - d * 0.2, P[-1] + sd * x * 1.08 + d * 0.65, config.fdm_pick(0.3, 0.52), config.fdm_pick(0.3, 0.5)), k=0.06)
        if front:  # knot
            f.add(Ellipsoid(q + n * 0.45 + T.R[:, 2] * 0.3, (0.95, 0.8, 0.7), T.R), k=0.12)
            for g in (-1, 1):
                f.add(Ellipsoid(q + n * 0.5 + T.R[:, 2] * 0.35 + T.R[:, 0] * g * 1.05, (0.8, 0.55, 0.5), T.R @ rot_matrix(0, g * 20, 0)), k=0.1)


def collar(f):
    """Rows of jade beads and a round pectoral on the chest."""
    fd = config.FDM
    for j, (z0, dip, r) in enumerate(((8.1, 1.5, 0.36), (7.55, 1.7, 0.36)) if not fd else ((7.8, 1.6, 0.52),)):
        for a in np.arange(-84, 85, config.fdm_pick(12, 20)):
            q, n = on_torso(f, a, z0 - dip * math.cos(math.radians(a)) ** 2)
            if q is not None:
                f.add(Sphere(q + n * 0.1, r), k=0.06)
    q, n = on_torso(f, 0, 4.9)
    f.add(Disc(q - n * 0.5, q + n * 0.42, 1.15, 1.05, 0.15), k=0.06)
    if not fd:
        f.sub(Torus(q + n * 0.45, n, 0.72, 0.13), k=0.04)
    f.sub(Sphere(q + n * 0.62, config.fdm_pick(0.35, 0.4)), k=0.05)


def tail(f):
    q = T.p((0.2, 2.3, 0.0))
    P = spline([T.p((0.1, 1.6, 0.0)), q + V(0.4, 1.3, -1.0 - H), q + V(1.8, 2.6, -3.4 - H), q + V(3.8, 2.9, -4.6 - H), q + V(5.6, 1.7, -3.6 - H), q + V(6.2, 0.7, -1.4 - H), q + V(5.6, 0.5, 0.4 - H)], 7)
    R = np.interp(np.linspace(0, 1, len(P)), [0, 0.15, 0.9, 1], [0.95, 0.72, 0.72, 0.6])
    f.add(Tube(P, R), k=0.4)
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    for sv in np.arange(4.0, s[-1] - 0.3, 1.25):  # dark rings
        i = int(np.searchsorted(s, sv))
        f.sub(Torus(P[i], _n(P[i] - P[i - 1]), R[i] + 0.12, 0.2), k=0.08)
    f.add(Sphere(P[-1], 0.78), k=0.2)


# ------------------------------------------------------------------ club and shield
def club(f):
    fd = config.FDM
    c = FIST[-1]
    r = config.r_haft(0.55)
    e = _n(np.array([0.85, -0.5, 0]) - C_DIR * (np.array([0.85, -0.5, 0]) @ C_DIR))
    K = Local(c, np.stack([e, np.cross(C_DIR, e), C_DIR], 1))  # x toward the edge, z along the club
    f.add(K.cone((0, 0, -2.4), (0, 0, 3.0), r), k=0.03)
    f.add(K.ell((0, 0, -2.6), (0.85, 0.85, 0.65)), k=0.1)
    for z in (-1.75, 1.75, 2.25) if not fd else (2.0,):
        f.add(Torus(K.p((0, 0, z)), C_DIR, r + 0.02, 0.2), k=0.05)
    z0, z1 = 2.7, 11.6
    w = PchipInterpolator([0, 0.18, 0.8, 1.0], [0.7, 1.2, 1.45, 1.3])
    t = config.fdm_pick(0.52, 0.66)

    def paddle(X, Y, Z):
        q = [A - o for A, o in zip((X, Y, Z), K.c)]
        x, y, z = (K.R[0, i] * q[0] + K.R[1, i] * q[1] + K.R[2, i] * q[2] for i in range(3))
        ww = w(np.clip((z - z0) / (z1 - z0), 0, 1))
        d = smax(np.abs(y) - t, np.abs(x) - ww, 0.2)
        # carved panel down the middle of both flats
        pan = np.maximum(np.maximum(np.abs(x) - ww + 0.42, np.abs(z - 7.3) - 3.5), (t - 0.17) - np.abs(y))
        d = smax(d, -pan, 0.06) if not fd else d
        return smax(d, np.maximum(z0 - z, z - z1), 0.35)
    f.add(Func(paddle, K.p((0, 0, 7.1)) - 5.6, K.p((0, 0, 7.1)) + 5.6), k=0.1)
    n = config.fdm_pick(5, 4)
    for i in range(n):  # obsidian blades set along both edges
        z = z0 + 1.55 + (i + 0.5) * (z1 - z0 - 1.6) / n
        hh = (z1 - z0 - 1.6) / n / 2 - config.fdm_pick(0.1, 0.14)
        ww = float(w((z - z0) / (z1 - z0)))
        for g in (-1, 1):
            tip = config.fdm_pick(0.29, 0.46)

            def blade(X, Y, Z, z=z, hh=hh, ww=ww, g=g, tip=tip):
                q = [A - o for A, o in zip((X, Y, Z), K.c)]
                x, y, zz = (K.R[0, j] * q[0] + K.R[1, j] * q[1] + K.R[2, j] * q[2] for j in range(3))
                u = x * g - ww + 0.3  # 0 inside the paddle, grows outward
                th = config.fdm_pick(0.46, 0.55) + (tip - config.fdm_pick(0.46, 0.55)) * np.clip(u / 1.2, 0, 1)
                return np.maximum(np.maximum(np.abs(y) - th, np.abs(zz - z) - hh + 0.12 * np.clip(u, 0, 2)), np.maximum(-u, u - 1.2)) * 0.9
            m = K.p((g * (ww + 0.3), 0, z))
            f.add(Func(blade, m - 1.5, m + 1.5), k=0.04)
    if not fd:  # stepped key carved in the panel
        for g in (-1, 1):
            for i in range(4):
                z = 4.7 + 1.75 * i
                f.add(K.box((0, g * (t - 0.12), z), (0.55, 0.16, 0.22), 0.05), k=0.03)
                f.add(K.box((0.38 * (1 if i % 2 else -1), g * (t - 0.12), z + 0.6), (0.2, 0.16, 0.45), 0.05), k=0.03)


def shield(f):
    fd = config.FDM
    S = SH
    t = config.fdm_pick(0.5, 0.65)
    # feathers hang from the lower rim (plumb), short ones all round
    n = config.fdm_pick(9, 7)
    for i in range(n):
        a = math.radians(-90 + 118 * (i / (n - 1) - 0.5))
        r0 = np.array([math.cos(a), math.sin(a), 0]) * (SH_R - 0.7)
        c = 1 - abs(i / (n - 1) - 0.5) * 0.7
        P = [S.p(r0 + (0, 0, 0.05)), S.p(r0 + np.array([math.cos(a) * 0.9, -1.6 * c, 0.1])), S.p(r0 + np.array([math.cos(a) * 1.3, -3.1 * c, 0.05])), S.p(r0 + np.array([math.cos(a) * 1.4, -4.1 * c, -0.35]))]
        f.add(Feather(P, S.R[:, 0], config.fdm_pick(0.62, 0.8), config.fdm_pick(0.48, 0.62), not fd), k=0.05)
    f.add(Disc(S.p((0, 0, -t)), S.p((0, 0, t)), SH_R, None, 0.15), k=0.04)
    f.add(Torus(S.p((0, 0, 0.12)), SH_N, SH_R - 0.15, config.fdm_pick(0.52, 0.62)), k=0.06)
    if not fd:
        for a in np.arange(0, 360, 15):  # lashing round the rim
            q = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0]) * (SH_R - 0.15)
            f.sub(Torus(S.p(q + (0, 0, 0.12)), S.R @ np.array([-q[1], q[0], 0]), 0.62, 0.13), k=0.05)
    # raised field: a stepped fret, twice, turned about the centre
    z, e, k = t, config.fdm_pick(0.24, 0.3), 0.03
    b = config.fdm_pick(0.25, 0.42)
    for g in (1, -1):
        if fd:
            boxes = ((0, 0.62, 2.1, b), (1.7, 1.45, b, 0.95), (0.55, 2.15, 1.25, b))
        else:
            boxes = ((0, 0.42, 2.7, b), (2.1, 1.3, b, 1.05), (1.05, 2.3, 1.25, b), (0.05, 1.75, b, 0.75), (0.6, 1.2, 0.75, b), (-1.05, 0.85, 0.45, 0.35), (-1.9, 0.85, 0.5, 0.35), (-1.9, 1.35, 0.5, 0.3), (-2.05, 0.8, 0.4, 0.4))
        for x, y, w, h in boxes:
            f.add(S.box((g * x, g * y, z), (w, h, e), 0.06), k=k)
    # grip behind: a bar held in the fist, and a pad joining the forearm to the board
    f.add(S.cone((0, -1.9, -1.75), (0, 1.9, -1.75), config.r_haft(0.45)), k=0.05)
    for g in (-1, 1):
        f.add(S.cone((0, g * 1.9, -1.75), (0, g * 2.2, -0.2), config.r_haft(0.48), 0.65), k=0.1)
    # an arrow has already struck: broken off short in the board
    A, d = S.p((-1.6, -2.0, 0.2)), _n(SH_N + 0.35 * S.R[:, 1] - 0.25 * S.R[:, 0])
    f.add(Cone(A, A + d * 2.6, config.r_haft(0.45)), k=0.05)


def hands(f):
    for sx in (-1, 1):
        S, E, W = ARM[sx]
        d = _n(W - E)
        ax = C_DIR if sx < 0 else SH.R[:, 1]
        r = config.r_haft(0.55 if sx < 0 else 0.45)
        f.add(Cone(W - d * 1.6, W - d * 0.35, 0.68, 0.7), k=0.1)
        # wrist band of beads between two cords, forepaw claws of the pelt below it
        for t in (2.15, 1.15) if not config.FDM else (1.6,):
            f.add(Disc(W - d * (t + config.fdm_pick(0.22, 0.6)), W - d * (t - config.fdm_pick(0.22, 0.6)), config.fdm_pick(1.02, 1.2), None, 0.12), k=0.05)
        u, v, _w = frame(d)
        n = config.fdm_pick(9, 0)
        for i in range(n):
            a = 2 * math.pi * i / n
            f.add(Sphere(W - d * 1.65 + (u * math.cos(a) + v * math.sin(a)) * 0.82, 0.36), k=0.05)
        f.apply_ops(grip_ops(FIST[sx], ax, _n(E - FIST[sx]) if sx > 0 else _n(_n(E - FIST[sx]) + 0.7 * np.array([-0.4, 0.8, 0])), r, s=1.15))


# ------------------------------------------------------------------ base dressing
def gate_stone_ops():
    """The fallen block: the front face carries a fanged mask, a step fret runs round the top edge."""
    S, (ex, ey, ez), fd = STONE, STONE_E, config.FDM
    ops = [("add", S.box((0, 0, 0), STONE_E, 0.3), 0.0),
           ("sub", S.ell((-4.1, -2.2, 1.6), (0.9, 1.3, 1.1), rot_matrix(20, 30, 0)), 0.3),
           ("sub", S.ell((4.1, 2.4, 1.2), (0.8, 1.5, 1.2), rot_matrix(0, 40, 20)), 0.3)]
    y = -ey
    for g in (-1, 1):  # goggle eyes, brow scrolls
        ops += [("add", Torus(S.p((g * 1.55, y, 0.62)), S.R[:, 1], 0.55, 0.32), 0.05), ("add", S.sphere((g * 1.55, y + 0.02, 0.62), config.fdm_pick(0.26, 0.42)), 0.04),
                ("add", S.box((g * 2.95, y, 0.1), (0.42, 0.3, 1.05), 0.12), 0.05)]
        ops.append(("add", S.cone((g * 1.25, y - 0.1, -0.35), (g * 1.2, y - 0.25, -1.25), config.fdm_pick(0.36, 0.5), config.fdm_pick(0.28, 0.46)), 0.05))  # fangs
    ops += [("add", S.ell((0, y, 0.35), (0.5, 0.5, 0.5)), 0.08), ("add", S.box((0, y, -0.2), (2.1, 0.32, 0.2), 0.1), 0.06), ("sub", S.box((0, y, -0.85), (0.85, 0.25, 0.32), 0.1), 0.06)]
    for x in (-0.42, 0.42):
        ops.append(("add", S.cone((x, y - 0.08, -0.4), (x, y - 0.1, -0.85), config.fdm_pick(0.27, 0.42), config.fdm_pick(0.2, 0.4)), 0.04))
    for yy in (-1.6, 0.0, 1.6):  # side panels
        ops.append(("sub", S.box((ex, yy, 0.1), (0.15, 0.6, 0.8), 0.05), 0.05))
        ops.append(("add", S.box((ex - 0.05, yy, 0.0), (0.17, 0.34, 0.45), 0.05), 0.08))
    ops.append(("sub", Tube([S.p(p) for p in ((-3.0, -0.6, 1.6), (-2.3, 0.4, 1.62), (-1.9, 1.3, 1.6), (-1.1, 1.8, 1.6))], [0.15, 0.2, 0.2, 0.15]), 0.05))  # crack
    rng = np.random.default_rng(3)
    for _ in range(9):  # chips broken off it
        a, r = rng.uniform(2.6, 3.9), rng.uniform(6.5, 9.5)
        s = rng.uniform(0.6, 0.95)
        ops.append(("add", Local(V(r * math.cos(a), r * math.sin(a), 0.35), rot_matrix(*rng.uniform(-35, 35, 3))).box((0, 0, 0), (s, s * 0.85, s * 0.75), 0.28), 0.05))
    return ops


class Leaf(Func):
    """Broad drooping leaf, notched along its edge, with a sunk midrib and veins."""

    def __init__(self, root, az, ln, w, rise):
        self.c, self.a, self.ln, self.w, self.rise = np.asarray(root, float), math.radians(az), ln, w, rise
        self.k = rise * math.pi * 0.78 / ln * math.cos(math.pi * 0.82)  # slope at the tip
        self.t = config.fdm_pick(0.52, 0.7)
        super().__init__(self._d, self.c - (ln + 0.5, ln + 0.5, 2.0), self.c + (ln + 0.5, ln + 0.5, rise + 1.5))

    def _d(self, X, Y, Z):
        dx, dy, z = X - self.c[0], Y - self.c[1], Z - self.c[2]
        x, y = dx * math.cos(self.a) + dy * math.sin(self.a), -dx * math.sin(self.a) + dy * math.cos(self.a)
        s = np.clip(x / self.ln, 0, 1)
        w = self.w * (np.sin(math.pi * (0.06 + 0.88 * s) ** 0.75) ** 0.8 * 0.86 + 0.18) * (1 - config.fdm_pick(0.12, 0.06) * (0.5 + 0.5 * np.cos(2 * math.pi * (x - 0.5 * np.abs(y)) / 1.5)))
        ph = math.pi * (0.04 + 0.78 * s)
        mid = self.rise * np.sin(ph) - 0.22 * np.abs(y) + 0.2
        t = self.t * np.sqrt(1.05 + (self.rise * math.pi * 0.78 / self.ln * np.cos(ph)) ** 2)  # as thick on the steep parts
        groove = 0.0 if config.FDM else 0.13 * np.exp(-(y / 0.16) ** 2) + 0.07 * np.clip(np.cos(2 * math.pi * (x - 0.7 * np.abs(y)) / 0.95), 0, 1) ** 3
        q = np.maximum(z - mid - t + groove, mid - t - z)
        return 0.7 * smax(smax(q, np.abs(y) - w, 0.15), np.maximum(-x, ((x - self.ln) + self.k * (z - self.rise * math.sin(math.pi * 0.82) - 0.2)) / math.hypot(1, self.k)), 0.25)


def foliage_ops():
    ops = []
    for (x, y), leaves in (((6.6, 6.2), ((15, 3.6, 1.35, 1.7), (100, 3.4, 1.3, 2.2), (170, 4.4, 1.4, 3.0), (-60, 4.2, 1.35, 2.4))),
                           ((-8.6, -1.0), ((200, 2.6, 1.15, 1.5), (-70, 4.2, 1.3, 2.3), (95, 4.0, 1.25, 2.0), (-15, 3.6, 1.2, 1.4)))):
        c = V(x, y, 0.1)
        ops.append(("add", Ellipsoid(c + UP * 0.2, (1.1, 1.1, 0.8)), 0.1))
        for az, ln, w, rise in leaves:
            rise *= 0.8
            ops.append(("add", Leaf(c + UP * 0.15, az, ln, w, rise), 0.08))
            d = np.array([math.cos(math.radians(az)), math.sin(math.radians(az)), 0])
            for s in (0.25, 0.5):  # stalk under the leaf, so it is not a free plate
                z = rise * math.sin(math.pi * (0.04 + 0.78 * s))
                ops.append(("add", Cone(c + d * ln * s * 0.6, c + d * ln * s + UP * z, 0.6, 0.55), 0.15))
    return ops


def arrow_ops():
    """Snapped arrow: the fletched half stands in the paving, cracked through."""
    r = config.r_haft(0.45)
    a = V(-4.2, -8.2, -0.2)
    d = _n((0.28, 0.12, 1.0))
    b = a + d * 3.3
    e = _n((0.95, -0.1, 0.45))
    c = b + e * 4.2
    ops = [("add", Cone(a, b, r), 0.05), ("add", Cone(b, c, r), 0.1), ("add", Cone(b, b + d * 0.8, r * 0.9, config.r_feature(0.3)), 0.05), ("add", Sphere(b, r * 1.25), 0.1)]
    # prop: the fallen half rests on a shard of stone
    A = Local(c - e * 1.5, np.stack(frame(e), 1))
    t = config.fdm_pick(0.3, 0.52)
    for k in range(3):
        q = 2 * math.pi * k / 3 + 0.5
        ops.append(("add", A.box((0.55 * math.cos(q), 0.55 * math.sin(q), 0), (0.65, t, 1.35), 0.12, rot_matrix(0, 0, math.degrees(q))), 0.06))
    return ops


def trim(g, R, R_top):
    X, Y, Z = g.grid()
    rim = np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 0.8, R_top - 0.1, R - 0.1)
    g.d = np.maximum(np.maximum(g.d, (H - 0.6) - np.broadcast_to(Z, g.d.shape)), rim).astype(np.float32)
    g.fill_voids()
    return g.to_manifold()


def build(seed=1827):
    R, _, R_top = base_dims(META["diam"])
    h = config.vox(0.122)
    f = Field(V(-R, -R, -0.7), V(R, R, 35.0), h)
    suit(f)
    hood(f)
    band = np.abs(f.d) < 0.35  # nap of the fur
    if not config.FDM:
        X, Y, Z = (np.broadcast_to(A, f.d.shape)[band] for A in f.grid())
        f.d[band] += (0.05 * Noise3(0.42, seed)(X, Y, Z * 0.45)).astype(np.float32)
    rosettes(f, seed)
    tail(f)
    open_jaws(f)
    crest(f)
    feet(f)
    collar(f)
    belt(f)
    club(f)
    shield(f)
    hands(f)
    m = trim(f, R, R_top)
    ground = trim(field_from_ops(gate_stone_ops() + foliage_ops() + arrow_ops(), h, pad=0.6), R, R_top)
    base, _ = textured_base(META["diam"], "flagstone", seed=seed)
    out = base + ground + m
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the jaguar's skull above the base top, without the plumes."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/jaguar_warrior.py",
#  "items": [
#   {"id": "detail:jaguar_warrior", "name": "Jaguar Warrior", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 25.5, "preview": "dnd-minis/previews/detail/jaguar_warrior.jpg", "hp": 11, "armor_class": 12, "challenge": 0.125, "stat_block": "Tribal Warrior (SRD 5.1)", "engraved": "HP 11 (Tribal Warrior)",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["jungle", "urban"],
#     "features": ["carved stone", "feather crest", "jaguar suit", "jaguar-head helm", "leaves", "loincloth", "wrist bands"],
#     "gear": ["feather-fringed shield", "snapped arrow"],
#     "pose": ["lunging from a carved stone, shield forward, club drawn back"],
#     "race": ["human"],
#     "role": ["jaguar warrior"],
#     "weapons": ["obsidian-edged club"]}}
#  ]}
# ///

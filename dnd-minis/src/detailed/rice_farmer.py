"""Rice Farmer (#1814), Medium NPC, 25 mm base: an old woman straightening a sore back in the paddy, and the frog on her hat.

She stands shin-deep between the rows, belly pushed forward, one fist in the small of her back and a bundle of seedlings in the
other hand. A frog has climbed onto her hat and leans over the brim to look her in the face.

Clothes: a short work robe (`Robe`, an elliptical profile swept up a centre line that bends backwards), sash, a straw rain
cape in two tiers (`Cape`, short enough to leave the fist in view), kerchief and a conical hat (`hat`).

Base: flooded paddy with rows of seedlings and ripples; at the back the mud ridge, with her sandals and the seedling basket.

Townsfolk NPC; the SRD has no rice farmer, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise2, Sphere, field_from_ops, frame, rot_matrix, smax
from detailed.bandit_kit import grip_ops, head_ops
from detailed.biped import grad, rope_ops
from detailed.canine import _n
from detailed.cultist import fold_path
from detailed.folk import Torus, basket_ops
from detailed.human import Union, two_bone
from detailed.undead import Tube, spline

META = {"name": "Rice Farmer", "diam": 25.0, "size": "M", "height": 25.0, "color": (150, 160, 96)}
TAGS = {"category": "npc", "creature_type": "humanoid", "race": "human", "role": "rice farmer", "armor": "none",
        "weapons": ["sickle"], "gear": ["rice seedlings", "seedling basket", "straw sandals"],
        "features": ["conical hat", "straw rain cape", "kerchief", "frog", "rice paddy", "mud ridge", "wrinkles"],
        "pose": "straightening a sore back, fist behind her, seedlings in the other hand, a frog on her hat"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
WATER = 0.55  # water level above the base top
CROWN = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


HS = 1.05
HEAD_C, HEAD_R = V(-0.35, 0.65, 19.8), rot_matrix(-17, -6, 14)
HAT = Local(V(0, 0, 0), np.eye(3))  # set in hat()
FIST_BACK = V(-1.5, 2.45, 11.3)
FIST_RICE = V(5.7, -3.7, 13.0)
RICE_AX = _n((0.22, -0.18, 1.0))
# rows: z, half-width x, half-depth y, centre x, centre y
ROBE = np.array([(3.9, 3.75, 3.0, 0.0, 0.2), (6.5, 3.4, 2.9, 0.0, -0.4), (9.2, 3.1, 2.7, -0.05, -1.1), (11.0, 2.65, 2.2, -0.1, -1.0), (12.5, 2.65, 2.1, -0.2, -0.3),
                 (14.4, 2.8, 2.05, -0.3, 0.75), (15.8, 2.5, 1.75, -0.4, 1.3), (16.9, 1.5, 1.4, -0.42, 1.35), (17.8, 1.05, 1.1, -0.42, 1.15)])


def to_local(L, X, Y, Z):
    d = [A - c for A, c in zip((X, Y, Z), L.c)]
    return tuple(sum(L.R[i, k] * d[i] for i in range(3)) for k in range(3))


# ------------------------------------------------------------------ legs and robe
SHINS = ((-2.15, 0.9), (2.0, -0.9))


def legs(f):
    for (x, y), hip, knee in zip(SHINS, (V(-1.4, -0.4, 7.4), V(1.4, -0.7, 7.4)), (V(-1.95, -0.9, 5.0), V(1.85, -2.1, 5.0))):
        ankle = V(x, y, 0.4)
        sh = _n(ankle - knee)
        f.add(Union([Cone(hip, knee, 1.75, 1.2), Sphere(knee, 1.22), Cone(knee, ankle, 1.05, 0.74),
                     Ellipsoid(knee + sh * 1.7 + np.array([0, 0.45, 0]), (1.05, 1.05, 1.6), np.stack(frame(sh), 1))], 0.4), k=0.3)
        if not config.FDM:
            f.add(Ellipsoid(knee + np.array([0, -0.95, 0.05]), (0.62, 0.35, 0.6)), k=0.25)
        for t in config.fdm_pick((2.3, 2.95, 3.6), (2.5, 3.5)):  # cloth wrapped round the shin
            f.add(Torus(knee + sh * t + np.array([0, 0.14, 0]), _n(sh + np.array([0.18, 0, 0]) * (1 if t < 3 else -1)), 0.98 - 0.1 * (t - 2), config.fdm_pick(0.32, 0.42)), k=0.12)


class Robe(Func):
    def __init__(self):
        self.f = [PchipInterpolator(ROBE[:, 0], ROBE[:, i]) for i in range(1, 5)]
        super().__init__(self._d, V(-4.9, -4.9, 2.6), V(4.9, 4.9, 18.2))

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = np.clip(Z - H, ROBE[0, 0], ROBE[-1, 0])
        rx, ry, cx, cy = (p(z) for p in self.f)
        x, y = X - cx, Y - cy
        th, r = np.arctan2(x, -y), np.sqrt(x * x + y * y)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        near = np.clip((r - 0.8) / 0.6, 0, 1)
        low = np.clip((10.2 - z) / 3.5, 0, 1)
        rc = rc + near * low * (0.26 * np.cos(8 * th + 0.8 * np.sin(2 * th)) + 0.1 * np.cos(3 * th + 1))
        hem = 4.0 + 0.9 * np.exp(-((th - 0.5) / 0.5) ** 2) + 0.12 * np.sin(5 * th)
        rc = rc + 0.13 * np.clip(1 - np.abs(z - hem - 0.35) / 0.3, 0, 1) * near
        lap = np.where(z < 10.2, 0.32 - 0.03 * (10.2 - z), 9)  # front edge of the lapped skirt
        rc = rc + near * 0.2 * np.clip((lap - th) / 0.1, 0, 1) * np.clip((th + 0.9) / 0.9, 0, 1) * (z < 10.2)
        return smax(0.82 * (r - rc), np.maximum(0.8 * (hem + H - Z), Z - H - ROBE[-1, 0]), 0.25)


ROBE_C = [PchipInterpolator(ROBE[:, 0], ROBE[:, i]) for i in (3, 4)]


def on_robe(f, deg, z, dz=0.0):
    a = math.radians(deg)
    q = f.surface_point(V(ROBE_C[0](z), ROBE_C[1](z), z), np.array([math.sin(a), -math.cos(a), dz]), t_max=4.4)
    return q, (None if q is None else grad(f, q))


def clothes(f):
    f.add(Robe(), k=0.1)
    f.add(Ellipsoid(V(0.0, -1.8, 9.3), (2.1, 1.9, 1.5)), k=0.6)  # belly pushed forward
    for a0, z0, a1, z1, r in ((-70, 12.3, -15, 13.3, 0.3), (70, 12.2, 20, 13.6, 0.3), (-30, 9.9, 15, 8.2, 0.26), (120, 9.6, 165, 8.4, 0.28), (-110, 9.7, -160, 8.0, 0.28)):
        tt = np.linspace(0, 1, 11)
        aa = np.radians(a0 + (a1 - a0) * tt)
        zz = z0 + (z1 - z0) * tt
        fold_path(f, [V(ROBE_C[0](z), ROBE_C[1](z), z) for z in zz], [np.array([math.sin(a), -math.cos(a), 0]) for a in aa], r, r * 0.5, 0.2, t_max=4.4)
    # crossed collar, her left side over the right
    for sg, a1 in ((-1, 20), (1, -26)):
        P = []
        for z, a in zip(np.linspace(17.0, 11.6, 10), np.linspace(sg * 62, a1, 10)):
            q, n = on_robe(f, a, z)
            if q is not None:
                P.append(q - n * 0.12)
        Q = spline(P, 4)
        f.add(Tube(Q, [config.fdm_pick(0.5, 0.62)] * len(Q)), k=0.05)
    # sash of three turns, knotted at the front, ends hanging
    for z in config.fdm_pick((10.35, 10.95, 11.5), (10.4, 11.4)):
        P = [on_robe(f, a, z)[0] for a in np.linspace(0, 360, 49)]
        f.add(Tube(P, [config.fdm_pick(0.42, 0.58)] * len(P)), k=0.06)
    q, n = on_robe(f, 24, 10.9)
    f.add(Ellipsoid(q + n * 0.15, (0.85, 0.7, 0.75)), k=0.08)
    for s, ln in ((-1, 2.7), (1, 3.3)):
        e, m = on_robe(f, 24 + s * 9, 10.9 - ln)
        mid, _ = on_robe(f, 24 + s * 7, 10.9 - ln * 0.5)
        if e is not None and mid is not None:
            f.add(Tube(spline([q + n * 0.3, mid + n * 0.12, e + m * 0.05], 5), np.linspace(0.42, 0.55, 11) + config.fdm_pick(0, 0.1)), k=0.07)


def sickle(f):
    """Sickle pushed through the back of the sash on her left: handle up, blade hanging behind her."""
    q, n = on_robe(f, 140, 9.7)
    u = _n(np.cross(UP, n))
    up = _n(-UP + n * (UP @ n) + u * 0.12)
    L = Local(q + n * 0.25, np.stack([_n(np.cross(n, up)), n, up], 1))
    f.add(L.cone((0, 0.1, -2.9), (0, 0, 1.0), 0.5, 0.45), k=0.06)
    f.add(L.sphere((0, 0.1, -3.0), 0.58), k=0.08)
    f.add(Torus(L.p((0, 0, 0.85)), L.R[:, 2], 0.42, 0.24), k=0.04)
    R0, half = 1.75, config.fdm_pick(0.34, 0.56)

    def blade(X, Y, Z):
        x, y, z = to_local(L, X, Y, Z)
        x, z = x - R0 + 0.1, z - 1.3
        a, r = np.arctan2(z, -x), np.hypot(x, z)
        t = np.clip(a / 2.5, 0, 1)
        w = config.fdm_pick(0.62, 0.72) * (1 - 0.55 * t ** 2)
        return smax(smax(np.abs(r - R0) - w, np.abs(y - 0.3) - half, 0.12), np.maximum(-a - 0.25, a - 2.5) * 1.6, 0.1) * 0.85
    f.add(Func(blade, L.c - 5.6, L.c + 5.6), k=0.04)


# ------------------------------------------------------------------ arms
def arms(f):
    for sx, S, hand, l1, l2, pole, ax in ((-1, V(-2.9, 1.2, 15.6), FIST_BACK, 4.0, 3.9, (-1.0, 0.55, 0.0), _n((0.45, 0.1, 1.0))),
                                          (1, V(2.2, 1.05, 15.6), FIST_RICE, 4.1, 4.2, (0.7, 0.8, -1.0), RICE_AX)):
        E, W = two_bone(S, hand, l1, l2, pole)
        d, b = _n(W - E), _n(E - S)
        w = hand - d * 1.15
        inn = _n(_n(S - E) + d)
        f.add(Union([Sphere(S, 1.4), Cone(S, S + (E - S) * 0.9, 1.35, 1.45)], 0.3), k=0.4)
        f.add(Union([Cone(S + (E - S) * 0.6, E, 0.95, 0.88), Cone(E, w, 0.9, 0.58), Ellipsoid(E + d * 1.2, (0.98, 0.95, 1.4), np.stack(frame(d), 1))], 0.25), k=0.12)
        f.add(Cone(w, hand - d * 0.3, 0.6, 0.66), k=0.15)
        f.add(Torus(S + (E - S) * 0.93, b, 1.2, config.fdm_pick(0.38, 0.5)), k=0.1)  # sleeve hem
        u = _n(np.cross(b, inn))
        for t0, r in ((1.7, 0.3), (2.6, 0.28)):
            for s0 in (-1, 1):
                aa = np.linspace(-0.2, 1.3, 9)
                fold_path(f, [S + b * (t0 + 0.5 * a) for a in aa], [inn * math.cos(a) + u * s0 * math.sin(a) for a in aa], r, r * 0.5, 0.2, t_max=2.6)
        f.apply_ops(grip_ops(hand, ax, _n(w - hand), 0.5 if sx < 0 else 0.72, s=1.12))
        f.add(Cone(hand - ax * 0.8, hand + ax * 0.8, 0.55), k=0.1)


# ------------------------------------------------------------------ straw cape
class Cape(Func):
    """One tier of straw hung from the shoulders, open at the front. Hollow underneath: the underside climbs toward the body."""

    def __init__(self, zt, zb, r0, r1, gap, seed):
        self.zt, self.zb, self.gap = zt, zb, gap
        self.R = PchipInterpolator([0, 0.25, 0.6, 1.0], [r0, r0 + 0.5 * (r1 - r0), r0 + 0.85 * (r1 - r0), r1])
        self.n = config.fdm_pick(34, 19)
        rng = np.random.default_rng(seed)
        k = self.n + 1
        self.hem, self.dep = rng.uniform(-0.6, 0.6, k), rng.uniform(-0.12, 0.14, k)
        super().__init__(self._d, V(-0.4 - r1 - 1.5, 1.25 - r1 - 1.5, zb - 1.3), V(-0.4 + r1 + 1.5, 1.25 + r1 + 1.5, zt + 0.3))

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = Z - H
        x, y = (X + 0.4) / 1.1, Y - 1.25
        a, r = np.arctan2(x, -y), np.hypot(x, y)
        drop = np.clip((self.zt - z) / (self.zt - self.zb), 0, 1)
        R = self.R(drop)
        u = (a / (2 * math.pi) + 0.5) * self.n + 0.3 * np.sin(1.4 * z + 3 * a) * drop
        i = np.clip(np.floor(u).astype(int), 0, self.n)
        s = np.abs(np.sin(math.pi * u))
        d = 0.7 * (r - R - config.fdm_pick(0.34, 0.38) * (s ** 0.7 - 0.6) * (0.35 + 0.65 * drop) - self.dep[i] * drop)
        inner = np.maximum(R - config.fdm_pick(0.95, 1.2) - r, 0)
        hem = self.zb + self.hem[i] * config.fdm_pick(0.9, 0.5) + 0.4 * (1 - s) + 1.1 * inner - z
        front = (self.gap * (0.55 + 0.6 * drop) - np.abs(a)) * np.maximum(r, 0.6)
        return smax(smax(d, np.maximum(0.65 * hem, z - self.zt), 0.12), 0.9 * front, 0.2)


def cape(f):
    f.add(Cape(16.7, 13.0, 1.7, 4.75, 0.72, 4), k=0.05)
    f.add(Cape(17.3, 14.9, 1.55, 4.3, 0.62, 9), k=0.03)
    # plaited straw collar tied at the throat
    r = config.fdm_pick(0.44, 0.6)
    P = [V(-0.42 + 1.75 * math.sin(a), 1.3 - 1.65 * math.cos(a), 17.05 - 0.75 * math.cos(a) ** 3 * (math.cos(a) > 0)) for a in np.linspace(0, 2 * math.pi, 33)]
    f.add(Tube(P, [r] * len(P)), k=0.06)
    if not config.FDM:
        f.apply_ops(rope_ops(P, r))
    k = P[0]
    f.add(Sphere(k + np.array([0, -0.15, 0]), 0.62), k=0.08)
    for s in (-1, 1):
        q, n = on_robe(f, s * 13 + 2, 14.3)
        if q is not None:
            f.add(Tube(spline([k + np.array([0, -0.2, 0]), k + np.array([s * 0.45, -0.35, -0.8]), q + n * 0.1], 5), [r * 0.9] * 11), k=0.06)


# ------------------------------------------------------------------ head
def head(f):
    fd, rf = config.FDM, config.r_feature
    L = Local(HEAD_C, HEAD_R, HS)
    f.add(Cone(V(-0.42, 1.2, 17.0), L.p((0, 0.4, -1.2)), 1.15, 1.1), k=0.3)
    body, det, _ = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="none", jaw=0.95, age=1.0, ears=False)
    f.apply_ops(body + det)
    f.add(L.ell((0, -1.75, 0.75), (1.25, 0.5, 0.6)), k=0.25)  # smooth brow over the scowl of the stock head
    f.sub(L.ell((0, -2.35, -1.5), (0.42, 0.55, 0.36)), k=0.08)  # a long "oof"
    f.add(L.ell((0, -2.12, -1.95), (0.5, 0.26, 0.2)), k=0.1)
    for sx in (-1, 1):  # apple cheeks, brows raised in the middle
        f.add(L.ell((sx * 1.02, -1.62, -0.72), (0.66, 0.56, 0.55)), k=0.25)
        f.add(L.ell((sx * 1.0, -0.95, -1.6), (0.6, 0.8, 0.6)), k=0.3)
        if not fd:
            for i in range(3):  # crow's feet
                f.sub(L.cone((sx * 1.36, -1.7, 0.08), (sx * 1.75, -1.2, 0.36 - 0.32 * i), 0.1, 0.07), k=0.05)
            Q = spline([L.p((sx * 0.42, -2.5, -0.85)), L.p((sx * 0.75, -2.3, -1.2)), L.p((sx * 0.78, -2.05, -1.8))], 4)
            f.sub(Tube(Q, [0.12] * len(Q)), k=0.08)
            f.sub(L.cone((sx * 0.1, -2.28, 1.02 ), (sx * 0.8, -2.1, 0.98), 0.09), k=0.06)
        Q = spline([L.p((sx * 0.24, -2.24, 0.78)), L.p((sx * 0.75, -2.16, 0.66)), L.p((sx * 1.3, -1.78, 0.3))], 4)
        f.add(Tube(Q, np.linspace(rf(0.22), rf(0.17), len(Q))), k=0.08)
    # kerchief: over the skull and cheeks, knotted under the chin
    K = Union([L.ell((0, 0.35, 0.55), (2.25, 2.4, 2.15)), L.ell((0, 0.35, -1.0), (2.0, 1.95, 1.7))], 0.4)
    cut = L.ell((0, -2.6, -0.45), (1.55, 1.9, 1.95))

    def scarf(X, Y, Z):
        return smax(K(X, Y, Z), -cut(X, Y, Z), 0.2)
    f.add(Func(scarf, *K.bbox()), k=0.05)
    P = []
    for t in np.linspace(-0.1 * math.pi, 1.1 * math.pi, 25):  # rolled edge
        q = f.surface_point(L.p((1.68 * math.cos(t), 0.4, -0.45 - 0.0 + 2.0 * math.sin(t))), L.R @ np.array([0, -1.0, 0]), t_max=3.8)
        if q is not None:
            P.append(q)
    f.add(Tube(P, [rf(0.33)] * len(P)), k=0.12)
    for sx in (-1, 1):
        Q = spline([L.p((sx * 1.72, -0.75, -1.0)), L.p((sx * 1.3, -1.35, -2.0)), L.p((0, -1.75, -2.75))], 5)
        f.add(Tube(Q, np.linspace(0.42, 0.48, len(Q))), k=0.12)
        f.add(L.ell((sx * 0.75, -1.95, -3.0), (0.78, config.fdm_pick(0.36, 0.52), 0.42), rot_matrix(0, sx * 28, 0)), k=0.08)
    f.add(L.sphere((0, -1.95, -2.75), 0.45), k=0.06)


# ------------------------------------------------------------------ hat and frog
HR, HH = 4.75, 3.3


def hat(f):
    """Conical hat of split bamboo: hoops and radial staves over a hollow shell, pushed back on the head."""
    global CROWN, HAT
    HAT = K = Local(HEAD_C + HEAD_R @ np.array([0, 0.5, 0.95]) * HS, HEAD_R @ rot_matrix(-9, 2, 0), 1.0)
    t = config.fdm_pick(0.36, 0.55)

    def fn(X, Y, Z):
        x, y, z = to_local(K, X, Y, Z)
        r, a = np.hypot(x, y), np.arctan2(y, x)
        zc = HH * (1 - np.sqrt(r * r + 0.12) / HR) - 0.25 * np.sin(math.pi * np.clip(r / HR, 0, 1))
        relief = 0.0
        if not config.FDM:
            relief = 0.1 * np.cos(28 * a) * np.clip((r - 1.7) / 1.2, 0, 1) + 0.06 * np.cos(14 * a) * np.clip((r - 0.5) / 0.6, 0, 1) * np.clip((2.6 - r) / 1.0, 0, 1)
        up = (z - zc) * 0.8
        return smax(np.maximum(up - t - relief, -up - t), r - HR, 0.2) * 0.9
    f.add(Func(fn, K.c - 5.6, K.c + 5.6), k=0.08)
    f.add(K.cone((0, 0, 0.6), (0, 0, HH - 0.7), 1.9, 0.7), k=0.1)  # padding ring and peak, solid
    f.add(Torus(K.c + K.R[:, 2] * (HH * (1 - (HR - 0.15) / HR)), K.R[:, 2], HR - 0.2, config.fdm_pick(0.42, 0.56)), k=0.06)
    for r in config.fdm_pick((1.35, 2.45, 3.55), (2.6,)):
        zc = HH * (1 - r / HR) - 0.25 * math.sin(math.pi * r / HR)
        f.add(Torus(K.p((0, 0, zc + t * 1.1)), K.R[:, 2], r, config.fdm_pick(0.22, 0.4)), k=0.08)
    top = K.p((0, 0, HH + 0.05))
    f.add(Sphere(top, 0.52), k=0.15)
    CROWN = float(top[2] + 0.52 - H)


def frog_ops(L):
    """Frog in a crouch, looking along -y and down. L: frame with the belly at z = 0."""
    e = config.fdm_pick(0.0, 0.14)
    ops = [("add", L.ell((0, 0.45, 0.8), (0.98, 1.35, 0.78), rot_matrix(-14, 0, 0)), 0.1), ("add", L.ell((0, -0.75, 1.0), (0.98, 0.95, 0.62), rot_matrix(10, 0, 0)), 0.25)]
    if not config.FDM:
        Q = [L.p((0.98 * math.sin(a), -0.72 - 0.97 * math.cos(a), 0.86 + 0.1 * abs(math.sin(a)))) for a in np.linspace(-1.35, 1.35, 13)]
        ops.append(("sub", Tube(Q, [0.12] * 13), 0.05))  # wide mouth
    for s in (-1, 1):
        ops += [("add", L.sphere((s * 0.62, -0.62, 1.55), 0.43), 0.06),
                ("add", L.cone((s * 0.75, 1.15, 0.7), (s * 1.35, 0.05, 0.75), 0.6, 0.48), 0.12), ("add", L.cone((s * 1.35, 0.05, 0.75), (s * 1.3, 1.2, 0.2), 0.42, 0.34 + e), 0.06),
                ("add", L.cone((s * 1.3, 1.2, 0.15), (s * 1.75, 0.35, 0.05), 0.34 + e, 0.32 + e), 0.06),
                ("add", L.cone((s * 0.75, -0.55, 0.65), (s * 1.12, -0.7, 0.1), 0.38 + e, 0.32 + e), 0.1)]
        if not config.FDM:
            ops.append(("sub", L.cone((s * 0.92, -0.95, 1.6), (s * 1.0, -0.5, 1.62), 0.1), 0.03))
            for o in (-0.42, 0.0, 0.42):
                ops.append(("add", L.cone((s * 1.12, -0.7, 0.08), (s * 1.12 + o, -1.3 + 0.35 * abs(o), 0.02), 0.27, 0.3), 0.05))
            ops += [("add", L.sphere((s * 0.35, 0.5 + 0.3 * s, 1.5), 0.2), 0.08), ("add", L.sphere((s * 0.55, 1.1 - 0.2 * s, 1.15), 0.2), 0.08)]  # warts
    return ops


def hat_frog(f):
    a = math.radians(12)  # a little to her left of the middle of the brim
    out = HAT.R @ np.array([math.sin(a), -math.cos(a), 0])
    slope = _n(out * HR - HAT.R[:, 2] * HH)
    nrm = _n(HAT.R[:, 2] * HR + out * HH)
    r = 3.75
    q = HAT.c + out * r + HAT.R[:, 2] * (HH * (1 - r / HR) - 0.1) + nrm * config.fdm_pick(0.35, 0.5)
    f.apply_ops(frog_ops(Local(q, np.stack([np.cross(-slope, nrm), -slope, nrm], 1), 1.12)))


# ------------------------------------------------------------------ rice
class Leaf(Func):
    """Flat leaf along the points P: an elliptical section, half-width w and half-thickness t at each point."""

    def __init__(self, P, w, t, side):
        self.P, self.w, self.t, self.side = np.asarray(P), w, t, side
        m = float(np.max(w))
        super().__init__(self._d, self.P.min(0) - m, self.P.max(0) + m)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        best = np.full(X.shape, 99.0)
        for a, b, wa, wb in zip(self.P[:-1], self.P[1:], self.w[:-1], self.w[1:]):
            ab = b - a
            u = np.clip(((X - a[0]) * ab[0] + (Y - a[1]) * ab[1] + (Z - a[2]) * ab[2]) / (ab @ ab), 0, 1)
            q = X - a[0] - ab[0] * u, Y - a[1] - ab[1] * u, Z - a[2] - ab[2] * u
            lat = sum(c * k for c, k in zip(q, self.side))
            r2 = sum(c * c for c in q) - lat ** 2
            best = np.minimum(best, np.sqrt(np.maximum(r2, 0) + (lat * self.t / (wa + (wb - wa) * u)) ** 2) - self.t)
        return best


def blade_ops(p, d, ln, bend, r0):
    """One rice leaf from p along d, its tip falling over in the direction bend."""
    d, bend = _n(d), np.asarray(bend, float)
    P = spline([p, p + d * ln * 0.55 + bend * 0.03 * ln, p + d * ln * 0.88 + bend * 0.14 * ln, p + d * ln * 1.05 + bend * 0.27 * ln], 4)
    t = config.fdm_pick(0.32, 0.55)
    w = np.interp(np.linspace(0, 1, len(P)), [0, 0.4, 0.75, 1], [r0, r0 * 1.6, r0 * 1.3, t])
    side = np.cross(d, bend + 1e-3 * np.array([1.0, 0.3, 0]))
    return ("add", Leaf(P, w, t, _n(side)), 0.05)


def tuft_ops(x, y, h, seed, n=None, z=None):
    rng = np.random.default_rng(seed)
    n = n or config.fdm_pick(5, 3)
    z = WATER if z is None else z
    ops = [("add", Cone(V(x, y, z - 0.7), V(x, y, z + 0.35), 0.6, 0.45), 0.1)]
    a0 = rng.uniform(0, 6.28)
    for i in range(n):
        a = a0 + 2 * math.pi * i / n + rng.uniform(-0.3, 0.3)
        o = np.array([math.cos(a), math.sin(a), 0])
        ops.append(blade_ops(V(x, y, z) + o * 0.2, UP + o * rng.uniform(0.18, 0.42), h * rng.uniform(0.85, 1.15), o, config.fdm_pick(0.34, 0.54)))
    return ops


def seedlings(f):
    """The bundle in her hand: leaves fanned above the fist, a straw tie, wet roots below."""
    ax, c = RICE_AX, FIST_RICE
    u, v, _ = frame(ax)
    f.add(Tube([c - ax * 1.6, c, c + ax * 1.7], [0.95, 0.72, 0.95]), k=0.08)
    rng = np.random.default_rng(1814)
    n = config.fdm_pick(17, 8)
    ops = []
    for i in range(n):
        a, q = 2.4 * i, math.sqrt((i + 0.5) / n)
        o = u * math.cos(a) + v * math.sin(a)
        ops.append(blade_ops(c + ax * 1.1 + o * q * 0.6, ax + o * q * 0.36, rng.uniform(4.6, 5.8) - 0.9 * q, _n(o + np.array([0.2, 0, 0])) * q, config.fdm_pick(0.36, 0.56)))
    m = config.fdm_pick(9, 5)
    for i in range(m):  # roots
        a, q = 2.4 * i + 1, math.sqrt((i + 0.5) / m)
        o = u * math.cos(a) + v * math.sin(a)
        p = c - ax * 1.3 + o * q * 0.6
        ops.append(("add", Tube(spline([p, p - ax * 0.9 + o * q * 0.35, p - ax * rng.uniform(1.4, 2.1) - UP * 0.2 + o * q * 0.3], 4), np.linspace(config.fdm_pick(0.4, 0.55), config.r_feature(0.3), 9)), 0.1))
    f.apply_ops(ops)
    f.add(Torus(c + ax * 1.5, ax, 0.88, config.fdm_pick(0.28, 0.42)), k=0.05)


# ------------------------------------------------------------------ base
ROWS = [(-7.0, -6.0), (-4.0, -6.9), (-0.8, -7.4), (2.5, -7.7), (5.6, -6.7), (-8.6, -2.4), (-5.4, -3.0), (5.4, -3.2), (8.6, -2.6), (-8.7, 1.3), (-5.7, 1.0), (5.8, 0.8), (8.9, 1.0)]


def ridge_z(x, y):
    """Height of the mud ridge above the base top (negative far from it)."""
    s = y - 6.9 - 0.10 * x - 0.35 * np.sin(0.5 * x + 1)
    return 2.3 / (1 + np.exp(-(s + 1.2) / 0.42)) - 0.25


def ground(R_top):
    n1, n2, n3 = Noise2(2.8, 14), Noise2(0.95, 15), Noise2(3.5, 16)
    rings = [(x, y, 1.0) for x, y in SHINS] + [(x, y, 0.35) for x, y in ROWS]

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[..., :1], Y[..., :1]
        r = np.hypot(x, y)
        h = 0.05 * n3(x, y)
        for cx, cy, s in rings:
            q = np.hypot(x - cx, y - cy)
            h = h + 0.15 * s * np.cos(2 * math.pi * (q - 1.2 * s) / 1.25) * np.exp(-q / (2.4 * s + 0.4))
        water = WATER + h
        mud = ridge_z(x, y) - 2.4 * np.clip((r - R_top + 2.0) / 2.0, 0, 1) ** 2 + 0.16 * n1(x, y) + config.fdm_pick(0.14, 0.07) * n2(x, y)
        top = H - smax(-water, -mud, 0.12)
        top = np.where(mud > water, H + mud, H + water)
        top = top - 0.6 * np.clip((r - R_top + 0.9) / 0.9, 0, 1) ** 2
        return np.maximum(0.6 * (Z - top), r - R_top - 1)
    return [("add", Func(fn, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 3.0)), 0.0)]


def sandal_ops(x, y, yaw):
    z = float(ridge_z(x, y)) + 0.1
    L = Local(V(x, y, z), rot_matrix(0, 0, yaw), 1.25)
    t = config.fdm_pick(0.36, 0.62)
    ops = [("add", Union([L.ell((0, -0.75, 0), (0.92, 1.15, t)), L.ell((0, 0.75, 0), (0.8, 1.05, t))], 0.4), 0.05)]
    ops.append(("add", L.box((0, 0, -0.4), (0.6, 1.4, 0.45), 0.1), 0.1))
    if not config.FDM:
        for yy in np.arange(-1.5, 1.6, 0.42):
            ops.append(("sub", L.cone((-1.2, yy, t + 0.06), (1.2, yy, t + 0.06), 0.13), 0.05))
    for s in (-1, 1):
        ops.append(("add", Tube(spline([L.p((0, -1.1, t - 0.05)), L.p((s * 0.4, -0.6, t + 0.35)), L.p((s * 0.78, 0.35, t - 0.1))], 5), [config.fdm_pick(0.3, 0.5)] * 11), 0.06))
    return ops


def dressing():
    ops = []
    for i, (x, y) in enumerate(ROWS):
        ops += tuft_ops(x, y, 3.0, 100 + i)
    ops += sandal_ops(2.3, 8.3, 160) + sandal_ops(5.0, 7.9, 178)
    bx, by = -3.4, 7.7
    z = float(ridge_z(bx, by))
    ops += basket_ops(V(bx, by, z - 0.25), UP, (1, 0, 0), 2.15, 1.7, 2.5, t=config.fdm_pick(0.55, 0.65), handle=False, seed=3)[0]
    ops.append(("add", Cone(V(bx, by, z), V(bx, by, z + 1.6), 1.6, 1.7), 0.05))
    for i, (dx, dy) in enumerate(((-0.85, 0.2), (0.75, 0.5), (0.1, -0.8))):
        ops += tuft_ops(bx + dx, by + dy, 2.9, 200 + i, n=config.fdm_pick(6, 3), z=z + 1.9)
    for i, (x, y) in enumerate(((-0.3, 9.6), (7.3, 6.4), (-7.1, 6.4))):  # grass on the ridge
        ops += tuft_ops(x, y, 1.7, 300 + i, n=config.fdm_pick(6, 4), z=float(ridge_z(x, y)))
    return ops


# ------------------------------------------------------------------ build
def build(seed=1814):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 25.5), config.vox(0.115))
    legs(f)
    clothes(f)
    arms(f)
    sickle(f)
    cape(f)
    head(f)
    hat(f)
    hat_frog(f)
    seedlings(f)
    X, Y, Z = f.grid()
    f.d = np.maximum(np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)), np.sqrt(X ** 2 + Y ** 2) - R + 0.1).astype(np.float32)
    f.fill_voids()
    m = f.to_manifold()
    g = field_from_ops(ground(R_top) + dressing(), config.vox(0.115), pad=0.6)
    X, Y, Z = g.grid()
    rim = np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 1.0, R_top - 0.1, R - 0.1)
    g.d = np.maximum(np.maximum(g.d, (H - 0.6) - np.broadcast_to(Z, g.d.shape)), rim).astype(np.float32)
    g.fill_voids()
    out = bevel_base(META["diam"]) + (g.to_manifold() + m).simplify(config.vox(0.004))
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the hat above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/rice_farmer.py",
#  "items": [
#   {"id": "detail:rice_farmer", "name": "Rice Farmer", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/rice_farmer.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["conical hat", "frog", "kerchief", "mud ridge", "rice paddy", "straw rain cape", "wrinkles"],
#     "gear": ["rice seedlings", "seedling basket", "straw sandals"],
#     "pose": ["straightening a sore back, fist behind her, seedlings in the other hand, a frog on her hat"],
#     "race": ["human"],
#     "role": ["rice farmer"],
#     "weapons": ["sickle"]}}
#  ]}
# ///

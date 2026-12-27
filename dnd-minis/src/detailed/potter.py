"""Potter (#1696), Medium NPC, 25 mm base: a potter raising a tall jar on her kick wheel, one bare foot keeping the flywheel turning.

She sits on a low stool, bent over the wheel, brows raised in concentration, both hands round the wet jar, clay to the elbows.
Sleeves tied back, headscarf knotted at the nape, apron slung between her knees. A cat has moved into the best of the drying jars.

Wheel: wheel head and flywheel on one shaft. Sponge and wire cutter lie ready on the clay block. Base: earth floor with a row of
drying jars on a board, a broken pot, trimmings.

Townsfolk NPC; the SRD has no potter, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, frame, rot_matrix, smax
from detailed.bandit_kit import head_ops
from detailed.biped import grad
from detailed.canine import _n
from detailed.folk import Torus, bare_foot_ops
from detailed.human import Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.octopus import finish
from detailed.undead import Tube, spline

META = {"name": "Potter", "diam": 25.0, "size": "M", "height": 22.3, "color": (172, 122, 92)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "potter", "armor": "none",
        "weapons": ["none"], "gear": ["clay jar", "wire cutter", "sponge", "kick wheel", "stool"],
        "features": ["headscarf", "apron", "bare feet", "clay-covered arms", "drying jars", "broken pot", "cat"],
        "pose": "seated at a kick wheel raising a tall jar with both hands, one foot on the flywheel"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
CROWN = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


def D(x, y, z):
    return np.array([x, y, z], float)


WX, WY = 0.0, -5.0  # axis of the wheel
HEAD_Z = 7.6  # top of the wheel head
HS = 0.98
HEAD_C, HEAD_R = V(-0.3, -0.5, 19.7), rot_matrix(17, -6, -7)
JAR = [(0.0, 1.75), (0.5, 1.95), (2.0, 2.45), (3.8, 2.6), (5.4, 2.25), (6.6, 1.65), (7.5, 1.45), (8.3, 1.75)]  # height over the wheel head, radius


class Turned(Func):
    """Pot turned on a vertical axis through c: rows (z, r), throwing rings of depth `ring`, hollow from the mouth down to `deep`."""

    def __init__(self, c, rows, wall=0.8, deep=2.0, ring=0.08, pitch=1.1, tilt=None):
        r = np.array(rows, float)
        self.L = Local(c, np.eye(3) if tilt is None else tilt)
        self.r, self.wall, self.deep, self.ring, self.pitch = r, wall, deep, ring, pitch
        self.t = np.linspace(r[0, 0], r[-1, 0], 80)
        from scipy.interpolate import PchipInterpolator
        self.v = PchipInterpolator(r[:, 0], r[:, 1])(self.t)
        m = max(r[-1, 0], r[:, 1].max()) + 0.6
        super().__init__(self._d, np.asarray(c) - m, np.asarray(c) + m)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = [A - c for A, c in zip((X, Y, Z), self.L.c)]
        x, y, z = (sum(self.L.R[i, k] * d[i] for i in range(3)) for k in range(3))
        r, top = np.hypot(x, y), self.r[-1, 0]
        rc = np.interp(z, self.t, self.v)
        out = smax(0.85 * (r - rc - self.ring * np.sin(2 * math.pi * (z / self.pitch + np.arctan2(y, x) / (2 * math.pi)))), np.maximum(-z, z - top), 0.2)
        inn = np.maximum(0.85 * (r - rc + self.wall), top - self.deep - z)
        return smax(out, -inn, 0.12)


# ------------------------------------------------------------------ wheel
def wheel(f):
    e = config.fdm_pick(0, 0.12)
    f.add(Disc(V(WX, WY, 1.15), V(WX, WY, 2.45), 5.0), k=0.03)  # flywheel
    f.add(Torus(V(WX, WY, 1.8), UP, 4.95, 0.3), k=0.1)
    f.add(Disc(V(WX, WY, 0.0), V(WX, WY, 1.3), 1.5, 1.0), k=0.3)
    f.add(Disc(V(WX, WY, 2.3), V(WX, WY, 3.1), 1.5, 1.1), k=0.2)
    f.add(Disc(V(WX, WY, 2.4), V(WX, WY, HEAD_Z - 0.4), 0.72 + e), k=0.15)
    f.add(Disc(V(WX, WY, HEAD_Z - 1.6), V(WX, WY, HEAD_Z - 0.6), 0.9, 1.9), k=0.15)
    f.add(Disc(V(WX, WY, HEAD_Z - 0.85), V(WX, WY, HEAD_Z), 3.5), k=0.03)
    if not config.FDM:  # boards of the flywheel, held by a batten and nails
        for x in (-3.0, -1.0, 1.0, 3.0):
            f.sub(Cone(V(WX + x, WY - 5, 2.5), V(WX + x, WY + 5, 2.5), 0.13), k=0.03)
    for a in np.arange(4) * math.pi / 2 + 0.5:
        o = D(math.cos(a), math.sin(a), 0)
        f.add(Cone(V(WX, WY, 2.45) + o * 1.2, V(WX, WY, 2.45) + o * 4.5, 0.42 + e), k=0.1)
        f.add(Sphere(V(WX, WY, 2.7) + o * 3.9, 0.36 + e), k=0.05)
    n = Noise3(0.9, 4)  # slip on the wheel head
    f.add(Displace(Disc(V(WX, WY, HEAD_Z - 0.1), V(WX, WY, HEAD_Z + 0.3), 2.8, 2.3), lambda X, Y, Z: 0.3 * n(X, Y, Z), 0.3), k=0.1)
    for a, ln in ((-1.9, 1.7), (-0.9, 1.1), (0.4, 1.9), (3.6, 1.3)):
        o = D(math.cos(a), math.sin(a), 0)
        q = V(WX, WY, HEAD_Z)
        f.add(Tube([q + o * 2.5 + UP * 0.1, q + o * 3.45, q + o * 3.6 - UP * 0.6, q + o * 3.6 - UP * ln], [0.5, 0.45, 0.4, 0.5 + e]), k=0.12)


def jar(f):
    f.add(Turned(V(WX, WY, HEAD_Z), JAR, wall=0.75 + config.fdm_pick(0, 0.2), deep=2.2, ring=0.055, pitch=0.95), k=0.05)
    f.add(Torus(V(WX, WY, HEAD_Z + 8.25), UP, 1.5, config.fdm_pick(0.36, 0.5)), k=0.08)


# ------------------------------------------------------------------ potter
HIP = {1: V(1.5, 4.4, 7.6), -1: V(-1.5, 4.4, 7.6)}
ANK = {1: V(6.2, -0.6, 1.25), -1: V(-3.7, -2.9, 3.4)}  # left on the floor, right on the flywheel
KNEE = {}


def legs(f):
    fr = []
    for sx in (1, -1):
        K, A = two_bone(HIP[sx], ANK[sx], 6.3, 7.4, (sx * 1.1, -0.45, 1.0))
        KNEE[sx] = K
        s, t = _n(A - K), _n(K - HIP[sx])
        cuff = K + s * 4.0
        f.add(Union([Cone(HIP[sx], K, 1.75, 1.42), Sphere(K, 1.4), Cone(K, cuff, 1.35, 1.35)], 0.4), k=0.4)
        for u, r in ((0.45, 1.55), (0.75, 1.45)):  # folds of the trousers
            f.sub(Torus(HIP[sx] + (K - HIP[sx]) * u, _n(t + D(0.2, 0.1, 0.35)), r + 0.12, 0.2), k=0.25)
        for u in (1.2, 2.5):
            f.sub(Torus(K + s * u, _n(s + D(0.25 * sx, 0.3, 0)), 1.5, 0.2), k=0.25)
        f.add(Torus(cuff, s, 1.02, 0.5), k=0.12)
        f.add(Union([Cone(cuff, A, 0.92, 0.58), Ellipsoid(cuff + D(0, 0.25, 0), (0.95, 0.95, 1.3))], 0.3), k=0.1)
        body, det = bare_foot_ops(A, (0.25 * sx, -1) if sx > 0 else (-0.1, -1), float(A[2] - 1.0), s=0.92)
        f.apply_ops(body)
        fr += det
    return fr


def torso(f):
    T = Union([Ellipsoid(V(0, 4.5, 8.6), (3.0, 2.35, 2.0)), Ellipsoid(V(0, 3.9, 11.2), (2.35, 1.85, 2.4), rot_matrix(18, 0, 0)),
               Ellipsoid(V(0, 2.6, 14.2), (2.7, 1.95, 2.6), rot_matrix(24, 0, 0)), Ellipsoid(V(0, 1.9, 16.2), (2.75, 1.45, 1.25), rot_matrix(20, 0, 0))], 1.0)
    f.add(T, k=0.5)
    for sx in (-1, 1):
        f.add(Ellipsoid(V(sx * 1.15, 1.35, 14.0), (1.15, 0.85, 1.15)), k=0.7)
    f.add(Union([Ellipsoid(V(0, 3.7, 10.9), (2.55, 2.1, 1.5), rot_matrix(12, 0, 0)), Ellipsoid(V(0, 3.0, 12.6), (2.55, 1.95, 1.7), rot_matrix(22, 0, 0))], 0.6), k=0.6)  # tunic bloused over the belt
    for x, z0, z1, lean in ((-1.5, 15.0, 10.6, 0.5), (-0.5, 14.0, 10.2, 0.1), (0.6, 14.4, 10.2, -0.2), (1.6, 15.2, 10.6, -0.5)):  # folds down the back
        P = [f.surface_point(V(x + lean * t, 2.6, z0 + (z1 - z0) * t), D(0, 1, 0), t_max=5) for t in np.linspace(0, 1, 6)]
        f.sub(Tube([p for p in P if p is not None], [0.24] * 6), k=0.35)
    for sx in (-1, 1):  # folds from the armpits to the belt
        for t, z1 in ((0.95, 11.2), (1.45, 11.6), (2.0, 11.4)):
            P = [f.surface_point(V(0, 3.0 - 0.18 * (z - 11), z), D(sx * math.sin(t), -math.cos(t), 0), t_max=5) for z in np.linspace(14.2, z1, 5)]
            f.sub(Tube([p for p in P if p is not None], [0.22] * 5), k=0.3)
    c = V(0, 1.15, 17.2)  # rolled collar
    f.add(Union([Torus(c, _n(D(0, -0.42, 1)), 1.42, 0.42)]), k=0.2)
    # skirt of the tunic over the hips and the stool
    n = config.fdm_pick(0.22, 0.14)

    def skirt(X, Y, Z):
        x, y = X, Y - 4.7
        th = np.arctan2(x, y)
        r = np.hypot(x / 1.08, y)
        z = Z - H
        rc = 2.55 + 0.17 * np.clip(9.6 - z, 0, 9) + n * np.cos(9 * th + np.sin(3 * th)) * np.clip((9.5 - z) / 2, 0, 1)
        return smax(0.85 * (r - rc), np.maximum(5.4 + 0.3 * np.sin(4 * th + 1) - z, z - 10.0), 0.25)
    f.add(Func(skirt, V(-4.6, 0.9, 4.8), V(4.6, 9, 10.1)), k=0.35)


def apron(f):
    """Apron: a cloth slung from thigh to thigh, its bib over the chest."""
    a, b = KNEE[-1], KNEE[1]
    P = []
    for u in np.linspace(0, 1, 6):
        l, r = HIP[-1] + (a - HIP[-1]) * u * 0.92, HIP[1] + (b - HIP[1]) * u * 0.92
        l, r = l + UP * 1.35, r + UP * 1.35
        sag = 0.5 + 1.2 * u
        P.append([l + (r - l) * t - UP * sag * 4 * t * (1 - t) for t in np.linspace(0, 1, 9)])
    P = np.array(P)
    w = config.fdm_pick(0.45, 0.58)
    for i in range(5):
        for s in (0, 0.25, 0.5, 0.75):
            Q = P[i] * (1 - s) + P[i + 1] * s
            f.add(Tube(Q, [w] * 9), k=0.3)
    f.add(Tube(P[5], [w * 1.1] * 9), k=0.15)
    l = P[5]  # hem hanging down between the knees
    for k in range(9):
        q = l[k]
        f.add(Tube([q, q + D(0, -0.1, -1.2), q + D(0, 0.25, -2.0 - 0.4 * math.sin(2.4 * k))], [w * 1.05, w * 1.15, w]), k=0.35)
    # bib: a raised panel on the chest, straps over the shoulders
    X, Y, Z = f.grid()
    e = smax(np.abs(X) - (1.95 - 0.09 * (Z - H - 10)), np.maximum(np.maximum(np.abs(Y - 0.3) - 2.1, H + 10.0 - Z), Z - H - 15.3), 0.15)
    f.d = np.minimum(f.d, smax(f.d - config.fdm_pick(0.32, 0.4), np.maximum(e, -f.d - 1.5), 0.1)).astype(np.float32)
    for sx in (-1, 1):
        P = [f.surface_point(V(sx * 1.3, 2.3, 14.8), D(0, -math.cos(t), math.sin(t)), t_max=4.5) for t in np.linspace(0.0, math.pi, 13)]
        P += [f.surface_point(V(sx * (1.3 - 0.2 * i), 2.6 + 0.25 * i, 14.2 - 0.7 * i), D(0, 1, 0), t_max=4.5) for i in range(6)]
        P = [p for p in P if p is not None]
        f.add(Tube(P, [config.fdm_pick(0.36, 0.5)] * len(P)), k=0.12)
    for sx in (-1, 1):  # apron strings, bow at the back
        S = [f.surface_point(V(0, 3.9, 10.6), D(math.sin(t) * sx, -math.cos(t), 0), t_max=5) for t in np.linspace(0.0, math.pi, 13)]
        f.add(Tube(S, [config.fdm_pick(0.36, 0.5)] * 13), k=0.08)
    q = f.surface_point(V(0, 3.9, 10.6), D(0, 1, 0), t_max=6)
    f.add(Sphere(q, 0.55), k=0.05)
    for sx in (-1, 1):
        f.add(Tube(spline([q, q + D(sx * 1.2, 0.5, 0.6), q + D(sx * 1.6, 0.4, -0.3), q + D(sx * 0.3, 0.2, -0.1)], 4), [config.fdm_pick(0.35, 0.5)] * 13), k=0.05)
        f.add(Tube(spline([q, q + D(sx * 0.5, 0.45, -1.2), q + D(sx * 0.8, 0.7, -2.6)], 5), [config.fdm_pick(0.38, 0.52)] * 11), k=0.08)


def hand(f, c, fwd, inn, s, sx):
    """Flat hand laid on the clay: palm at c, fingers along fwd bending round the pot whose axis lies along inn."""
    fw = _n(fwd)
    n = _n(np.asarray(inn, float) - fw * (np.asarray(inn, float) @ fw))
    sd = np.cross(n, fw)
    if sd[2] < 0:
        sd = -sd
    f.add(Ellipsoid(c, (0.88 * s, 0.42 * s, 0.95 * s), np.stack([sd, n, fw], 1)), k=0.2)
    rf, nf = config.fdm_pick(0.3, 0.54), config.fdm_pick(4, 3)
    for i in range(nf):
        x = (i / (nf - 1) - 0.5) * config.fdm_pick(1.5, 1.7) * s
        ln = s * (1 - 0.13 * abs(i - (nf - 1) / 2 - 0.2))
        a = c + sd * x + fw * 0.7 * s
        b = a + _n(fw + sd * x * 0.12 + n * 0.22) * 0.8 * ln
        d = b + _n(fw + n * 0.75) * 0.62 * ln
        e = d + _n(fw * 0.6 + n * 1.0) * 0.45 * ln
        f.add(Tube([a, b, d, e], [rf * 1.12, rf * 1.05, rf, rf * 0.95]), k=0.05)
    t0 = c + sd * 0.7 * s - fw * 0.15
    f.add(Tube([t0, t0 + sd * 0.65 * s + fw * 0.45 + n * 0.1, t0 + sd * 0.75 * s + fw * 1.05 + n * 0.45], [0.4, 0.35, rf]), k=0.1)


def arms(f):
    n = Noise3(0.7, 12)
    for sx, S, _h, z in ((1, V(3.0, 1.9, 16.1), 0.0, 11.9), (-1, V(-3.0, 1.9, 16.1), 0.0, 13.6)):
        r = np.interp(z - HEAD_Z, [q[0] for q in JAR], [q[1] for q in JAR])
        a = math.radians(20)  # angle of the palm on the jar, from the side toward her
        o = D(sx * math.cos(a), math.sin(a), 0)
        palm = V(WX, WY, z) + o * (r + 0.42)
        fwd = _n(D(sx * 0.3, -1, 0.12))
        wrist = palm + _n(o * 0.5 - fwd) * 1.4
        E, W = two_bone(S, wrist, 4.6, 5.0, (sx * 1.0, 0.25, -0.75))
        d, u = _n(W - E), _n(E - S)
        m = S + u * 3.3
        f.add(Union([Sphere(S, 1.42), Cone(S, m, 1.38, 1.28)], 0.3), k=0.55)  # sleeve, tied back above the elbow
        f.add(Union([Ellipsoid(m + u * 0.1 - UP * 0.45, (1.25, 1.2, 0.95))], 0), k=0.35)
        f.add(Torus(m + u * 0.75, u, 0.95, 0.42), k=0.1)
        for t in (0.35, 0.78):
            f.sub(Torus(S + u * 3.3 * t, _n(u + d * 0.7), 1.5, 0.2), k=0.3)
        f.add(Union([Cone(m, E, 0.92, 0.82), Sphere(E, 0.84), Ellipsoid(E + d * 1.5, (0.88, 0.88, 1.6), np.stack(frame(d), 1)), Cone(E, W, 0.8, 0.56)], 0.3), k=0.12)
        f.add(Displace(Cone(E + d * 0.9, W, 0.84, 0.66), lambda X, Y, Z: 0.35 * n(X, Y, Z), 0.36), k=0.08)  # wet clay
        f.add(Cone(W, palm, 0.58, 0.55), k=0.2)
        hand(f, palm, fwd, -o, 1.0, sx)


def head(f):
    global CROWN
    L = Local(HEAD_C, HEAD_R, HS)
    f.add(Cone(V(0, 1.6, 16.6), L.p((0, 0.5, -1.2)), 1.05, 0.88), k=0.35)
    body, det, _P = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="none", jaw=0.84, age=0.0, ears=False)
    f.apply_ops(body)
    for sx in (-1, 1):
        f.add(L.ell((sx * 1.05, -1.65, -0.75), (0.5, 0.45, 0.5)), k=0.25)
    f.apply_ops(det)
    f.add(L.ell((0, -2.12, 0.45), (0.8, 0.28, 0.3)), k=0.25)  # smooth brow
    for sx in (-1, 1):  # raised brows
        f.add(Tube([L.p((sx * 0.32, -2.3, 0.66)), L.p((sx * 0.8, -2.12, 0.78)), L.p((sx * 1.35, -1.68, 0.45))], [config.fdm_pick(0.18, 0.34)] * 3), k=0.08)
        # hair at the temples
        f.add(Tube(spline([L.p((sx * 0.5, -1.95, 1.25)), L.p((sx * 1.45, -1.25, 0.8)), L.p((sx * 1.82, -0.5, 0.0)), L.p((sx * 1.75, 0.2, -0.8))], 5), np.linspace(0.42, config.fdm_pick(0.42, 0.55), 16)), k=0.15)
    # headscarf: cloth over the skull, rolled band, knot and tails at the nape
    f.add(Union([L.ell((0, 0.55, 0.55), (2.15, 2.4, 2.12)), L.ell((0, 1.7, -0.2), (1.6, 1.4, 1.6))], 0.5), k=0.05)
    A = np.linspace(0, 2 * math.pi, 41)
    band = [L.p((2.12 * math.sin(a), 0.42 - 2.3 * math.cos(a), 0.42 + 0.95 * math.cos(a))) for a in A]
    f.add(Tube(band, [config.fdm_pick(0.36, 0.46)] * 41), k=0.1)
    for t in (-0.9, -0.45, 0.0, 0.45, 0.9):  # folds running back to the knot
        Q = [f.surface_point(L.p((0, 0.6, 0.4)), L.R @ D(math.sin(t) * math.cos(b), -math.sin(b), math.cos(t) * math.cos(b) + 0.15), t_max=4) for b in np.linspace(0.45, -0.95, 7)]
        f.sub(Tube([q for q in Q if q is not None], [0.17] * 7), k=0.18)
    k = L.p((0, 2.95, -0.75))
    f.add(Sphere(k, 0.72), k=0.12)
    for sx, ln in ((-1, 3.4), (1, 2.7)):
        P = spline([k, k + D(sx * 0.7, 0.9, -0.7), k + D(sx * 1.0, 0.9, -ln * 0.6), k + D(sx * 1.3, 0.6, -ln)], 5)
        f.add(Tube(P, np.interp(np.linspace(0, 1, 16), [0, 0.6, 1], [0.45, 0.62, config.fdm_pick(0.4, 0.52)])), k=0.1)
    CROWN = float(L.p((0, 0.4, 2.68))[2] - H)


# ------------------------------------------------------------------ workshop
def cat(f, c):
    """Cat looking out of a jar, chin and paws on the rim."""
    L = Local(c, rot_matrix(-4, 0, 14), 1.22)
    f.add(L.ell((0, 0, 0), (1.15, 1.0, 0.95)), k=0.08)
    f.add(L.ell((0, -0.85, -0.3), (0.55, 0.45, 0.4)), k=0.15)
    f.add(L.cone((0, 0.3, -0.4), (0, 0.6, -1.8), 0.95), k=0.2)
    for sx in (-1, 1):
        f.add(L.cone((sx * 0.68, 0.1, 0.6), (sx * 0.82, 0.12, 1.05), 0.44, config.fdm_pick(0.27, 0.42)), k=0.1)
        if not config.FDM:
            f.sub(L.ell((sx * 0.76, -0.28, 0.85), (0.17, 0.18, 0.26)), k=0.05)
            f.sub(L.cone((sx * 0.25, -1.0, 0.16), (sx * 0.72, -0.8, 0.3), 0.1), k=0.03)  # eyes shut to slits
            f.add(L.sphere((0, -1.28, -0.16), 0.16), k=0.05)
        f.add(L.cone((sx * 0.72, -0.8, -0.95), (sx * 0.75, -1.5, -1.15), 0.42), k=0.1)


def stool(f):
    f.add(Disc(V(0, 5.0, 4.9), V(0, 5.0, 6.1), 3.1), k=0.05)
    r = config.fdm_pick(0.55, 0.65)
    for a in (0.7, 2.3, 3.9, 5.5):
        o = D(math.cos(a), math.sin(a), 0)
        f.add(Cone(V(0, 5.0, 5.2) + o * 2.2, V(0, 5.0, 0.1) + o * 3.1, r), k=0.08)
    for a, b in ((0.7, 2.3), (3.9, 5.5)):
        f.add(Cone(V(0, 5.0, 2.4) + D(math.cos(a), math.sin(a), 0) * 2.7, V(0, 5.0, 2.4) + D(math.cos(b), math.sin(b), 0) * 2.7, r * 0.85), k=0.06)


def shop(f, R_top):
    n1, n2, n3 = Noise2(3.6, 14), Noise2(1.2, 3), Noise2(0.5, 9)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[..., :1], Y[..., :1]
        r = np.hypot(x, y)
        top = 0.25 + 0.12 * n1(x, y) + 0.08 * n2(x, y) + 0.05 * n3(x, y)
        top = top - 0.5 * np.clip((r - R_top + 1.0) / 0.9, 0, 1) ** 2
        return np.maximum(0.7 * (Z - H - top), r - R_top - 1)
    f.add(Func(fn, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 1.2)))
    w = config.fdm_pick(0.75, 0.95)
    # drying board on her right with the jars
    P = Local(V(-7.9, 3.6, 0.65), rot_matrix(0, 0, -25))
    f.add(P.box((0, 0.1, 0), (1.75, 4.6, 0.42), 0.1), k=0.03)
    big = [(0, 1.0), (0.3, 1.15), (1.6, 1.75), (2.9, 1.7), (3.8, 1.25), (4.6, 1.45)]
    q = P.p((0, -2.6, 0.35))
    f.add(Turned(q, big, wall=w * 0.8, deep=1.8, ring=config.fdm_pick(0.05, 0)), k=0.04)
    f.add(Torus(q + UP * 4.5, UP, 1.35, config.fdm_pick(0.3, 0.45)), k=0.06)
    cat(f, q + UP * 6.0 + D(0.05, -0.2, 0))
    q = P.p((0, 0.7, 0.35))
    f.add(Turned(q, [(0, 0.85), (1.2, 1.5), (2.2, 1.25), (3.0, 0.75), (3.7, 1.0)], wall=config.fdm_pick(0.68, 0.8), deep=config.fdm_pick(0.6, 0.35), ring=config.fdm_pick(0.05, 0)), k=0.04)
    for a in (-0.4, 2.7):  # handles
        o = P.R @ D(math.cos(a), math.sin(a), 0)
        f.add(Tube(spline([q + o * 0.8 + UP * 3.1, q + o * 1.9 + UP * 2.9, q + o * 1.35 + UP * 1.6], 5), [config.fdm_pick(0.33, 0.5)] * 11), k=0.06)
    q = P.p((0, 3.2, 0.35))
    f.add(Turned(q, [(0, 0.8), (0.5, 1.2), (1.4, 1.5), (2.0, 1.5)], wall=config.fdm_pick(0.72, 1.1), deep=config.fdm_pick(1.1, 0.6), ring=config.fdm_pick(0.05, 0)), k=0.04)
    # block of clay with the sponge and the wire cutter
    c = V(8.1, 4.6, 0.1)
    n4 = Noise3(1.5, 30)
    f.add(Displace(Union([Ellipsoid(c + UP * 1.1, (2.3, 2.6, 1.9)), Ellipsoid(c + D(-0.5, 1.0, 2.2), (1.4, 1.5, 1.1))], 0.5), lambda X, Y, Z: 0.3 * n4(X, Y, Z), 0.3), k=0.15)
    f.sub(Local(c + D(0.2, -2.6, 2.4), rot_matrix(38, 0, 8)).box((0, 0, 0), (3.2, 1.3, 1.6), 0.05), k=0.05)  # slice cut off with the wire
    p = c + D(0.9, 0.5, 2.75)
    f.add(Displace(Ellipsoid(p, (0.95, 0.8, 0.6)), lambda X, Y, Z: config.fdm_pick(0.12, 0) * np.sin(8 * X) * np.sin(8 * Y + 1) * np.sin(8 * Z), 0.15), k=0.05)
    r = config.fdm_pick(0.32, 0.5)
    a, b = V(7.2, 0.6, 0.55), V(9.6, -0.6, 0.55)
    f.add(Cone(a - D(0.4, 0.7, 0), a + D(0.4, 0.7, 0), 0.45), k=0.05)
    f.add(Cone(b - D(0.1, 0.8, 0), b + D(0.1, 0.8, 0), 0.45), k=0.05)
    f.add(Tube(spline([a, a + D(0.8, -1.2, -0.05), a + D(1.7, 0.6, -0.05), b], 6), [r] * 19), k=0.08)
    # broken pot
    q = V(6.7, -6.7, 0.9)
    f.add(Turned(q - UP * 0.7, [(0, 1.0), (0.8, 1.55), (1.8, 1.7)], wall=config.fdm_pick(0.75, 1.1), deep=1.1, ring=0, tilt=rot_matrix(14, 10, 0)), k=0.05)
    f.sub(Union([Sphere(q + D(1.1, -1.3, 1.2), 0.9), Sphere(q + D(0.2, -1.75, 1.3), 0.6)], 0.05), k=0.04)
    for x, y, a in ((8.9, -4.3, 20), (4.2, -9.7, 75), (9.3, -5.7, 140)):
        S = Local(V(x, y, 0.45), rot_matrix(14, 8, a))
        f.add(S.box((0, 0, 0), (1.0, 0.62, config.fdm_pick(0.35, 0.5)), 0.12), k=0.05)
    for x, y, a in ((-6.6, -7.6, 0.5), (-8.9, -3.4, 2.2)):  # curled trimmings
        t = np.linspace(0, 4.6, 14)
        f.add(Tube([V(x, y, 0.45) + D(math.cos(u + a), math.sin(u + a), 0) * (0.5 + 0.17 * u) for u in t], [config.fdm_pick(0.36, 0.52)] * 14), k=0.08)


def build(seed=1696):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 26.0), config.vox(0.115))
    shop(f, R_top)
    stool(f)
    wheel(f)
    jar(f)
    torso(f)
    toes = legs(f)
    apron(f)
    f.apply_ops(toes)
    arms(f)
    head(f)
    return finish(f, META["diam"])


def measure_height(m):
    """Top of the headscarf above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/potter.py",
#  "items": [
#   {"id": "detail:potter", "name": "Potter", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 22.3, "preview": "dnd-minis/previews/detail/potter.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["desert", "urban"],
#     "features": ["apron", "bare feet", "broken pot", "cat", "clay-covered arms", "drying jars", "headscarf"],
#     "gear": ["clay jar", "kick wheel", "sponge", "stool", "wire cutter"],
#     "pose": ["seated at a kick wheel raising a tall jar with both hands, one foot on the flywheel"],
#     "race": ["human"],
#     "role": ["potter"]}}
#  ]}
# ///

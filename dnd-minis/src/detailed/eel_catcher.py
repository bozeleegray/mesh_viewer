"""Eel Catcher (#1795), Medium NPC, 25 mm base: a swamp villager losing the fight with his catch.

His left boot has come down on the bucket and rolled it over; he topples backward on a bent right leg, left arm flung
out for balance. A big eel has wound itself round his right arm: its tail lies across his shoulders behind the neck, the
body coils down the sleeve, and he has it by the throat, but the head arches back over his fist and gapes at his face.

Torso: an elliptical profile in a frame leaning back (`Torso`), once for the shirt and once, grown, for the bib of the
waders. Eels: `eel_ops` sweeps a body along a spline with a dorsal fin on a given side and a head with gaping jaws.

Base: rippled shallow water, a wattle fence of woven withies between stakes (the eel pen), a frog on one stake, an eel
going over the top, a wicker eel trap leaning on the fence, two more eels leaving the bucket with the spill, reedmace.

Townsfolk NPC; the SRD has no eel catcher, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, field_from_ops, frame, rot_matrix, smax
from detailed.bandit_kit import grip_ops, head_ops, open_hand_ops
from detailed.biped import grad, rope_ops, strap
from detailed.canine import _n
from detailed.cultist import fold_path
from detailed.folk import Torus
from detailed.human import Diff, Union, two_bone
from detailed.lighthouse_keeper import Disc, turned
from detailed.undead import Tube, spline

META = {"name": "Eel Catcher", "diam": 25.0, "size": "M", "height": 27.1, "color": (104, 116, 88)}
TAGS = {"category": "npc", "creature_type": "humanoid", "race": "human", "role": "eel catcher", "armor": "none",
        "gear": ["bucket", "eel trap", "knife"],
        "features": ["eels", "waders", "slouch hat", "beard", "slime", "wattle fence", "frog", "shallow water"],
        "pose": "slipping on a bucket, an eel wound round one arm"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
WATER = 0.45  # water level above the base top
CROWN = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


T = Local(V(0.0, 1.3, 11.3), rot_matrix(-13, 5, -6))  # torso frame: origin between the hips
HEAD_R = rot_matrix(-5, 7, -13)  # turned to the eel, chin tucked in
HEAD_C = T.p((-0.1, -0.7, 12.35))
HS = 1.05

# rows: z, half-width x, half-depth y, centre y
TORSO = np.array([(-2.2, 2.3, 2.0, 0.1), (-0.4, 2.8, 2.3, 0.1), (1.8, 2.65, 2.2, -0.05), (4.0, 2.7, 2.15, -0.05), (6.0, 3.0, 2.15, 0.0),
                  (7.5, 2.95, 1.9, 0.1), (8.7, 1.95, 1.5, 0.15), (9.6, 1.3, 1.25, 0.1)])


class Torso(Func):
    """Torso in the frame T. grow offsets it; top(th) cuts it off above (the bib); folds: depth of the cloth folds."""

    def __init__(self, grow=0.0, top=None, folds=0.12, ph=0.0):
        self.g, self.top, self.k, self.ph = grow, top, folds, ph
        self.f = [PchipInterpolator(TORSO[:, 0], TORSO[:, i]) for i in range(1, 4)]
        super().__init__(self._d, T.p((0, 0, 3.7)) - 7.4, T.p((0, 0, 3.7)) + 7.4)

    def _d(self, X, Y, Z):
        d = [A - c for A, c in zip((X, Y, Z), T.c)]
        x, y, z0 = (T.R[0, i] * d[0] + T.R[1, i] * d[1] + T.R[2, i] * d[2] for i in range(3))
        z = np.clip(z0, TORSO[0, 0], TORSO[-1, 0])
        rx, ry, cy = (p(z) for p in self.f)
        y = y - cy
        th, r = np.arctan2(x, -y), np.sqrt(x * x + y * y)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        a = th + 0.16 * z + self.ph  # folds run round the body as he twists
        rc = rc + self.k * (np.sin(5 * a) + 0.55 * np.sin(8 * a - 0.5 * z)) * np.clip((8.5 - z) / 2, 0, 1)
        # sagging creases at the small of the back and the belt
        rc = rc + self.k * 0.9 * np.sin(2.9 * z + 1.3 * np.sin(2 * th + 0.5)) * np.exp(-((z - 1.8) / 1.7) ** 2)
        hi = z0 - TORSO[-1, 0]
        if self.top is not None:
            zt = self.top(th)
            rc = rc + config.fdm_pick(0.16, 0.12) * np.clip((z0 - zt + 0.75) / 0.1, 0, 1)  # hemmed edge
            hi = z0 - zt
        return smax(0.85 * (r - rc - self.g), np.maximum(TORSO[0, 0] - z0, hi), 0.2)


def bib_top(th):
    """Upper edge of the waders: high across the chest, low under the arms, middling at the back."""
    c = np.cos(th)
    return 3.7 + 2.7 * np.clip((c - 0.25) / 0.45, 0, 1) ** 1.5 + 0.9 * np.clip(-c, 0, 1)


# ------------------------------------------------------------------ legs
HIPS = {-1: T.p((-1.45, 0, -0.3)), 1: T.p((1.45, -0.2, -0.3))}
BUCKET = Local(V(3.6, -7.3, 2.35 + WATER), np.stack(frame(_n((-0.97, 0.22, -0.1))), 1))  # z along the axis, toward the mouth
BUCKET_L = 4.7
LEGS = {-1: (T.p((-1.45, 0, -0.3)), V(-2.9, -1.0, 7.2), V(-2.5, 2.4, 2.9), rot_matrix(0, 0, -22)),
        1: (T.p((1.45, -0.2, -0.3)), V(3.1, -3.5, 10.6), V(3.4, -5.8, 6.7), rot_matrix(-17, -6, 12))}


def legs(f):
    """Baggy oiled-canvas waders ending in heavy boots: the right foot in the water, the left on the bucket."""
    for sx, (hip, knee, ankle, R) in LEGS.items():
        L = Local(ankle, R)  # boot frame: ankle at the origin, sole at z = -2.1, toe along -y
        th, sh = _n(knee - hip), _n(ankle - knee)
        fr = _n(_n(hip - knee) + _n(ankle - knee)) * -1  # front of the knee
        f.add(Union([Cone(hip, knee, 2.15, 1.62), Ellipsoid(knee, (1.62,) * 3), Cone(knee, ankle - sh * 0.4, 1.6, 1.42),
                     Ellipsoid(knee + sh * 1.9 - fr * 0.45, (1.45, 1.45, 1.8), np.stack(frame(sh), 1)),
                     Ellipsoid(hip + th * 1.8 - fr * 0.4, (1.95, 1.95, 2.4), np.stack(frame(th), 1))], 0.6), k=0.7)
        f.add(Union([Cone(L.p((0, 0.05, -0.9)), ankle - sh * 1.3, 1.2, 1.36), L.ell((0, -1.15, -1.15), (1.12, 1.9, 0.95)),
                     L.ell((0, -2.3, -1.25), (1.1, 1.15, 0.8)), L.ell((0, 0.45, -1.2), (1.0, 1.05, 0.95))], 0.4), k=0.12)
        f.add(L.box((0, -1.0, -1.88), (1.16, 2.3, config.fdm_pick(0.26, 0.45)), 0.24), k=0.05)  # sole
        f.add(L.box((0, 0.78, -2.0), (1.0, 0.7, 0.42), 0.18), k=0.05)  # heel
        f.add(Torus(ankle - sh * 1.35, sh, 1.4, config.fdm_pick(0.3, 0.42)), k=0.08)  # bonded seam of boot and leg
        # creases: crossing behind and in front of the knee, sagging above the boot
        u = _n(np.cross(fr, sh))
        for c, ax, t0, sg, rr in ((knee, sh, 0.7, -1, 0.42), (knee, sh, 1.7, -1, 0.36), (knee, th, -0.9, -1, 0.42), (knee, th, -2.0, -1, 0.34),
                                  (knee, th, -1.3, 1, 0.3), (knee, sh, 1.3, 1, 0.3), (ankle, sh, -2.1, 1, 0.34), (ankle, sh, -2.8, -1, 0.34)):
            m = _n(fr * sg - ax * ((fr * sg) @ ax))
            aa = np.linspace(-1.35, 1.35, 11)
            fold_path(f, [c + ax * (t0 + 0.3 * a * a * (1 if t0 > 0 else -1)) for a in aa], [m * math.cos(a) + u * math.sin(a) for a in aa],
                      rr, rr * 0.6, 0.22, t_max=3.2)
    # patch sewn on the raised knee
    hip, knee, ankle, _ = LEGS[1]
    q = f.surface_point(knee, (0.15, -0.8, 0.6), t_max=3)
    n = grad(f, q)
    if not config.FDM:
        t = _n(np.cross(n, UP))
        P = Local(q, np.stack([t, n, np.cross(t, n)], 1))
        f.add(P.box((0, -0.05, 0), (0.85, 0.24, 0.75), 0.1), k=0.05)
        for i in range(12):
            a = i * math.pi / 6
            f.add(P.ell((max(-0.8, min(0.8, 1.1 * math.cos(a))), 0.17, max(-0.7, min(0.7, 1.0 * math.sin(a)))), (0.12, 0.12, 0.12)), k=0.03)


# ------------------------------------------------------------------ torso and clothes
def on_torso(f, deg, z):
    a = math.radians(deg)
    q = f.surface_point(T.p((0, 0, z)), T.R @ np.array([math.sin(a), -math.cos(a), 0]), t_max=4.5)
    return q, grad(f, q)


def clothes(f):
    f.add(Torso(0.0, folds=0.14), k=0.4)
    f.add(Torso(config.fdm_pick(0.34, 0.42), top=bib_top, folds=0.13, ph=0.7), k=0.1)
    # braces: over each shoulder from the bib to the back
    for sx in (-1, 1):
        rays = [(T.p((sx * 1.5, 0, z)), T.R @ _n(np.array(d, float))) for z, d in
                ((5.4, (0.1 * sx, -1, 0)), (6.3, (0.1 * sx, -1, 0)), (7.1, (0.1 * sx, -1, 0.2)), (7.4, (0.1 * sx, -0.7, 0.7)), (7.4, (0.1 * sx, 0, 1)),
                 (7.3, (0.0, 0.7, 0.7)), (6.8, (-0.1 * sx, 1, 0.1)), (5.6, (-0.3 * sx, 1, 0)), (4.3, (-0.45 * sx, 1, 0)))]
        pts = []
        for o, d in rays:
            q = f.surface_point(o, d, t_max=4)
            if q is not None:
                pts.append((q, grad(f, q)))
        strap(f, pts, 0.95, config.fdm_pick(0.34, 0.5), k=0.08)
        q, n = pts[0]
        f.add(Ellipsoid(q + n * 0.22, (0.52, 0.52, 0.3), np.stack(frame(n), 1)), k=0.04)  # button
        if not config.FDM:
            f.sub(Sphere(q + n * 0.62, 0.2), k=0.05)
    # rope belt with a knot, a sheathed knife on the left hip
    pts = [on_torso(f, a, 0.9 + 0.12 * math.sin(math.radians(a))) for a in np.linspace(0, 360, 37)]
    ring = [q + n * 0.1 for q, n in pts]
    r = config.fdm_pick(0.4, 0.52)
    f.add(Tube(ring, [r] * len(ring)), k=0.05)
    if not config.FDM:
        f.apply_ops(rope_ops(ring, r))
    q, n = on_torso(f, 12, 0.9)
    f.add(Sphere(q + n * 0.15, 0.68), k=0.1)
    for dx, l in ((-0.5, 1.9), (0.45, 1.5)):
        e = q + T.R @ np.array([dx, -0.25, -l])
        f.add(Tube(spline([q + n * 0.2, (q + e) / 2 + n * 0.35, e + n * 0.1], 4), [r * 0.95] * 9), k=0.06)
    q, n = on_torso(f, 82, 0.5)
    K = Local(q + n * 0.35, np.stack(frame(_n(T.R @ np.array([0.05, 0.4, -1.0])), up=n), 1))
    f.add(K.box((0, 0, 1.2), (0.62, 0.42, 1.7), 0.3), k=0.08)
    f.add(K.cone((0, 0, -0.8), (0, 0, -2.4), 0.42, 0.5), k=0.05)
    f.add(K.box((0, 0, -0.65), (0.7, 0.45, 0.25), 0.15), k=0.05)
    # breast pocket on the bib
    q, n = on_torso(f, -4, 4.1)
    P = Local(q, np.stack([_n(np.cross(n, T.R[:, 2])), n, _n(T.R[:, 2] - n * (n @ T.R[:, 2]))], 1))
    f.add(P.box((0, -0.05, 0), (1.15, config.fdm_pick(0.24, 0.35), 0.95), 0.15), k=0.05)
    f.add(P.box((0, 0.0, 0.75), (1.25, config.fdm_pick(0.36, 0.5), 0.32), 0.15), k=0.05)
    # open shirt collar
    for sx in (-1, 1):
        Q = spline([T.p((sx * 0.2, -1.8, 7.3)), T.p((sx * 1.2, -1.3, 8.6)), T.p((sx * 1.6, 0.3, 9.2)), T.p((0, 1.5, 9.4))], 5)
        f.add(Tube(Q, np.linspace(config.fdm_pick(0.3, 0.42), 0.4, len(Q))), k=0.2)


# ------------------------------------------------------------------ arms
ARMS = {}
FIST = V(-8.9, -1.9, 21.0)


def sleeve_creases(f, a, j, b):
    """Creases gathered on the inside of the elbow j."""
    d0, d1 = _n(a - j), _n(b - j)
    inn, u = _n(d0 + d1), _n(np.cross(d1, d0 + d1))
    for ax, t, r in ((d1, 0.6, 0.28), (d1, 1.4, 0.24), (d0, 0.6, 0.3), (d0, 1.5, 0.28), (d0, 2.5, 0.24)):
        m = _n(inn - ax * (inn @ ax))
        aa = np.linspace(-1.5, 1.5, 11)
        fold_path(f, [j + ax * (t + 0.25 * q * q) for q in aa], [m * math.cos(q) + u * math.sin(q) for q in aa], r, r * 0.7, 0.2, t_max=2.6)


def arms(f):
    for sx, hand, pole in ((-1, FIST, (-0.35, 0.3, -1.0)), (1, V(10.0, 1.7, 22.3), (0.25, 0.5, -1.0))):
        S = T.p((sx * 3.15, 0.1, 7.6))
        E, W = two_bone(S, hand, 5.0, 4.8, pole)
        d = _n(W - E)
        W = W - d * 1.15
        ARMS[sx] = (S, E, W, hand)
        f.add(Union([Cone(S, E, 1.55, 1.15), Sphere(E, 1.15), Cone(E, E + d * 1.5, 1.15, 1.12)], 0.4), k=0.55)
        f.add(Union([Cone(E, W, 0.98, 0.62), Ellipsoid(E + d * 1.5, (0.98, 0.98, 1.5), np.stack(frame(d), 1))], 0.3), k=0.1)
        f.add(Cone(W, hand - d * 0.35, 0.62, 0.66), k=0.15)
        sleeve_creases(f, S, E, W)
        f.add(Disc(E + d * 0.9, E + d * 1.8, 1.32, 1.4, 0.3), k=0.05)  # rolled-up sleeve
        if not config.FDM:
            f.sub(Torus(E + d * 1.35, d, 1.42, 0.1), k=0.06)
    # the empty hand, fingers spread
    S, E, W, hand = ARMS[1]
    fwd = _n(_n(hand - W) + np.array([0.25, -0.1, 0.35]))
    f.apply_ops(open_hand_ops(hand, fwd, (0.1, -1.0, 0.1), s=config.fdm_pick(1.36, 1.25), curl=0.25, spread=config.fdm_pick(0.7, 0.45)))


def drips(f):
    """Eel slime: runs along the undersides of both arms, hanging in strings, and clots on the bib."""
    rng = np.random.default_rng(1795)
    tip = config.fdm_pick(0.33, 0.5)
    for sx in (-1, 1):
        S, E, W, hand = ARMS[sx]
        for a, b, ts in ((S, E, (0.45, 0.72)), (E, W, (0.12, 0.5, 0.88))):
            for t in ts:
                c = a + (b - a) * t
                q = f.surface_point(c, -UP, t_max=3.4)
                if q is None:
                    continue
                ln = rng.uniform(0.7, 1.7)
                f.add(Union([Ellipsoid(q + UP * 0.12, (0.85, 0.6, 0.35)), Cone(q, q - UP * ln, tip + 0.12, tip), Sphere(q - UP * ln, tip + 0.1)], 0.25), k=0.25)
    for deg, z, ln in ((-38, 5.0, 1.8), (28, 5.4, 1.4), (-62, 3.2, 1.6)):
        q, n = on_torso(f, deg, z)
        e, m = on_torso(f, deg + 3, z - ln)
        f.add(Union([Ellipsoid(q, (0.6, 0.6, 0.4), np.stack(frame(n), 1)), Cone(q, e, 0.34, 0.26), Sphere(e + m * 0.05, 0.42)], 0.25), k=0.12)


# ------------------------------------------------------------------ head
def head(f):
    global CROWN
    L = Local(HEAD_C, HEAD_R, HS)
    rf = config.r_feature
    f.add(Cone(T.p((0, 0.1, 8.8)), L.p((0, 0.4, -1.2)), 1.4, 1.3), k=0.35)
    body, det, _ = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="none", jaw=1.0, age=1.0)
    f.apply_ops(body + det)
    # yelling: jaw dropped, a big open mouth
    f.add(Union([L.ell((0, -1.7, -2.6), (0.8, 0.6, 0.55)), L.ell((0, -1.25, -2.2), (1.2, 0.95, 0.75))], 0.3), k=0.25)
    f.add(L.ell((0, -2.05, -1.8), (0.84, 0.36, 0.95)), k=0.2)
    f.sub(L.ell((0, -2.5, -1.8), (config.fdm_pick(0.68, 0.6), 0.85, config.fdm_pick(0.78, 0.62))), k=0.08)
    f.add(L.ell((0, -2.72, -0.74), (0.34, 0.32, 0.3)), k=0.12)  # bulbous nose
    for sx in (-1, 1):  # staring eyes, brows shot up
        f.add(L.ell((sx * 0.66, -1.96, 0.02), (0.4, 0.3, 0.38)), k=0.03)
        if not config.FDM:
            f.add(Torus(L.p((sx * 0.68, -2.0, 0.02)), L.R @ _n((sx * 0.25, -1, 0.05)), 0.42 * HS, 0.1), k=0.05)
            f.sub(L.sphere((sx * 0.62, -2.3, 0.02), 0.13), k=0.03)  # pupil
        Q = spline([L.p((sx * 0.3, -2.22, 1.08)), L.p((sx * 0.78, -2.15, 0.98)), L.p((sx * 1.32, -1.72, 0.45))], 4)
        f.add(Tube(Q, np.linspace(rf(0.28), rf(0.2), len(Q))), k=0.07)
    if not config.FDM:
        f.add(L.ell((0, -1.8, -2.4), (0.36, 0.4, 0.14)), k=0.05)  # tongue
        f.add(L.box((0, -2.12, -1.27), (0.42, 0.12, 0.13), 0.05), k=0.03)  # teeth
    # scruffy beard: short pointed clumps along the jaw and chin, a moustache round the mouth
    rng = np.random.default_rng(7)
    for row, (y, z, n, ln) in enumerate(((0.0, 0.0, 13, 1.0), (0.12, 0.42, 12, 0.85))):
        for i in range(n):
            a = math.radians(-100 + 200 * (i + 0.5 * row) / (n - 1))
            if abs(a) < 0.4 + 0.35 * row:
                continue  # leave the mouth clear; the goatee below it follows
            p = np.array([1.36 * math.sin(a), -0.35 - 1.55 * math.cos(a) + y, -1.45 - 1.05 * math.cos(a) ** 2 + z + 0.35 * abs(math.sin(a))])
            e = p + np.array([0.42 * math.sin(a), -0.42 * math.cos(a), -ln * rng.uniform(0.8, 1.2)])
            f.add(Tube(spline([L.p(p), L.p((p + e) / 2 + np.array([0.12 * math.sin(a), -0.12, 0])), L.p(e)], 3), np.linspace(0.44, rf(0.2), 7)), k=config.fdm_pick(0.08, 0.3))
    for x in (-0.55, 0.0, 0.55):  # goatee on the dropped chin
        f.add(Tube(spline([L.p((x, -1.95, -2.75)), L.p((x * 1.05, -2.3, -3.15)), L.p((x * 0.8, -2.3, -3.85 + 0.6 * abs(x)))], 3), np.linspace(0.46, rf(0.22), 7)),
              k=config.fdm_pick(0.08, 0.3))
    for sx in (-1, 1):
        Q = spline([L.p((sx * 0.12, -2.42, -1.02)), L.p((sx * 0.75, -2.2, -1.12)), L.p((sx * 1.2, -1.75, -1.75))], 4)
        f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.5, 1], [0.24, 0.3, rf(0.2)])), k=0.08)
    for i, a in enumerate(np.radians((-128, -106, -86, -70, 70, 86, 106, 128, 150, 172, 194, 216))):  # hair under the hat
        d = np.array([math.sin(a), -math.cos(a), 0])
        p = np.array([0, 0.3, 0.9]) + d * np.array([1.8, 2.1, 0])
        e = p + d * (0.35 + 0.25 * (i % 2)) + np.array([0, 0.1, -1.9 - 0.4 * (i % 3 == 0)])
        f.add(Tube(spline([L.p(p), L.p((p + e) / 2 + d * 0.25), L.p(e)], 4), np.interp(np.linspace(0, 1, 9), [0, 0.5, 1], [0.5, 0.46, rf(0.2)])), k=config.fdm_pick(0.1, 0.35))
    # slouch hat, knocked to the back of the head: wavy brim, band, dented crown
    K = Local(L.p((0, 0.55, 1.15)), HEAD_R @ rot_matrix(-24, 5, 0), HS)
    t = config.fdm_pick(0.38, 0.58)

    def brim(X, Y, Z):
        d = [A - c for A, c in zip((X, Y, Z), K.c)]
        x, y, z = ((K.R[0, i] * d[0] + K.R[1, i] * d[1] + K.R[2, i] * d[2]) / HS for i in range(3))
        a, r = np.arctan2(x, -y), np.sqrt((x / 0.95) ** 2 + (y / 1.05) ** 2)
        q = np.clip((r - 1.9) / 2.2, 0, 1.3)
        zc = q ** 1.5 * (0.35 * np.cos(2 * a) + 0.42 * np.sin(3 * a + 0.8) - 0.25) + 0.05
        rim = 4.1 + 0.18 * np.sin(5 * a) + 0.1 * np.sin(9 * a + 1)
        edge = config.fdm_pick(0.1, 0.0) * np.clip((r - rim + 0.5) / 0.1, 0, 1)
        return smax((np.abs(z - zc) - t - edge) * 0.8, r - rim, 0.2) * HS
    f.add(Func(brim, K.c - 5.0, K.c + 5.0), k=0.08)
    f.add(Union([K.cone((0, 0, 0.1), (0, 0.1, 1.3), 1.98, 1.75), K.ell((0, 0.1, 1.5), (1.78, 1.95, 1.35))], 0.3), k=0.15)
    f.sub(K.ell((0.1, -0.1, 3.15), (0.55, 1.5, 0.75)), k=0.5)  # pinched crown
    f.sub(K.ell((1.75, -1.1, 2.3), (0.6, 0.8, 0.7)), k=0.45)
    f.add(Torus(K.p((0, 0, 0.62)), K.R[:, 2], 2.0 * HS, config.fdm_pick(0.3, 0.4)), k=0.14)  # band
    CROWN = float(K.p((0, 0.1, 2.8))[2] - H)


# ------------------------------------------------------------------ eels
def eel_ops(pts, dors, radii, s=1.0, gape=0.0, n=8, tail_fin=True):
    """An eel along the control points pts, tail first, snout last; dors: direction of the back at each control point;
    radii: body radius at each. The dorsal fin runs from the tail to a third of the length behind the head."""
    Q = np.array(spline(pts, n))
    u = np.linspace(0, 1, len(Q))
    uc = np.linspace(0, 1, len(pts))
    rs = PchipInterpolator(uc, radii)(u)
    D = np.stack([np.interp(u, uc, np.array(dors, float)[:, i]) for i in range(3)], 1)
    Tn = np.gradient(Q, axis=0)
    Tn /= np.linalg.norm(Tn, axis=1)[:, None]
    D = D - np.sum(D * Tn, 1)[:, None] * Tn
    D /= np.linalg.norm(D, axis=1)[:, None] + 1e-9
    ops = [("add", Tube(Q, rs), 0.05)]
    m = int(len(Q) * 0.72)
    fr = config.fdm_pick(0.31, 0.46)
    if tail_fin:
        ops.append(("add", Tube(Q[:m] + D[:m] * (rs[:m] * 0.98)[:, None], [fr] * m), config.fdm_pick(0.2, 0.3)))
    # head: x to its left, y back, z along the snout
    z, y = Tn[-1], D[-1]
    L = Local(Q[-1], np.stack([np.cross(y, z), y, z], 1), s)
    g = math.radians(gape)
    up = Local(L.p((0, 0, 0.1)), L.R @ rot_matrix(-math.degrees(g) * 0.45, 0, 0), s)
    lo = Local(L.p((0, -0.2, 0.1)), L.R @ rot_matrix(math.degrees(g) * 0.55, 0, 0), s)
    ops += [("add", L.ell((0, 0.0, -0.4), (1.02, 1.0, 1.5)), 0.3),
            ("add", Union([up.cone((0, 0.2, 0.3), (0, 0.22, 2.15), 0.72, 0.46), up.ell((0, 0.2, 2.1), (0.56, 0.4, 0.55))], 0.2), 0.25),
            ("add", Union([lo.cone((0, -0.22, 0.2), (0, -0.2, 1.75), 0.58, 0.42), lo.ell((0, -0.2, 1.75), (0.5, 0.38, 0.5))], 0.2), 0.2)]
    if gape:
        ops.append(("sub", L.ell((0, -0.1, 1.55), (0.42, 0.3, 1.15)), 0.12))
        if not config.FDM:
            for k in range(4):
                for sx in (-1, 1):
                    ops.append(("add", up.cone((sx * 0.33, -0.12, 0.95 + 0.36 * k), (sx * 0.32, -0.38, 1.0 + 0.36 * k), 0.13, 0.07), 0.03))
    else:
        for sx in (-1, 1):
            ops.append(("sub", Tube([L.p((sx * 0.78, -0.05, 0.5)), L.p((sx * 0.66, -0.05, 1.3)), L.p((sx * 0.3, -0.05, 2.5))], [0.09] * 3), 0.05))
    for sx in (-1, 1):
        ops += [("add", up.sphere((sx * 0.52, 0.52, 1.15), config.fdm_pick(0.28, 0.34)), 0.05),
                ("add", up.sphere((sx * 0.25, 0.42, 2.5), 0.12), 0.05)]
        # pectoral fin, swept back
        root = L.p((sx * 0.85, -0.2, -1.5))
        ops.append(("add", Ellipsoid(root + s * (L.R @ np.array([sx * 0.22, 0, -0.55])), np.array([config.fdm_pick(0.24, 0.45), 0.55, 0.95]) * s,
                                     L.R @ rot_matrix(0, sx * 160, 0)), config.fdm_pick(0.1, 0.35)))
        if not config.FDM:
            ops.append(("sub", Tube([L.p((sx * 0.75, 0.45, -1.0)), L.p((sx * 1.02, 0.0, -1.05)), L.p((sx * 0.8, -0.55, -0.95))], [0.14] * 3), 0.1))
    return ops


def big_eel(f):
    """Tail across the shoulders, coils down the right arm, throat in his fist, head arched back at his face."""
    S, E, W, hand = ARMS[-1]
    pts, dor, rad = [], [], []

    def put(p, d, r):
        pts.append(np.asarray(p, float)), dor.append(_n(d)), rad.append(r)
    b, up = T.R @ np.array([0, 1.0, 0]), T.R[:, 2]
    r0 = config.r_haft(0.4)
    put(T.p((6.0, 3.4, 10.0)), up, r0)
    put(T.p((4.7, 3.3, 8.6)), up + b, 0.58)
    put(T.p((2.9, 2.6, 8.0)), up + b, 0.75)
    put(T.p((0.9, 2.3, 8.7)), up + b, 0.88)
    put(T.p((-1.3, 2.0, 9.2)), up + b, 0.96)
    # helix round the arm: centre line bent at the elbow, frame carried along it
    C = np.array(spline([S, S + (E - S) * 0.6, E + _n(_n(S - E) + _n(W - E)) * 0.15, E + (W - E) * 0.45, W], 12))
    seg = np.r_[0, np.cumsum(np.linalg.norm(np.diff(C, axis=0), axis=1))]
    Tn = _n(C[1] - C[0])
    a = _n(np.cross(Tn, np.cross(up + 0.2 * b, Tn)))
    frames = []
    for i in range(len(C)):
        Tn = _n(C[min(i + 1, len(C) - 1)] - C[max(i - 1, 0)])
        a = _n(a - Tn * (a @ Tn))
        frames.append((a, np.cross(Tn, a)))
    turns, n = 2.3, 21
    for q in np.linspace(0.10, 0.93, n):
        l = q * seg[-1]
        i = int(np.clip(np.searchsorted(seg, l), 1, len(C) - 1))
        c = np.array([np.interp(l, seg, C[:, k]) for k in range(3)])
        ang = 2 * math.pi * turns * (q - 0.10) / 0.83 + 0.25
        d = frames[i][0] * math.cos(ang) + frames[i][1] * math.sin(ang)
        ra = np.interp(l / seg[-1], [0, 0.5, 0.62, 1], [1.5, 1.15, 1.15, 0.7])
        put(c + d * (ra + 0.62), d, 1.0)
    ax = _n((0.12, -0.35, 1.0))
    out = np.array([-1.0, -0.4, 0.0])
    put(hand - ax * 1.5, out, 0.98)
    put(hand, out, 0.95)
    put(hand + ax * 1.7, out, 0.98)
    face = HEAD_C + HEAD_R @ np.array([0, -2.0, 0.2])
    put(hand + V(0.6, -1.3, 3.9 - H), out + UP * 0.6, 1.02)
    put(hand + V(2.3, -0.9, 5.2 - H), UP + out * 0.3, 1.0)
    h0 = hand + V(3.7, 0.15, 5.0 - H)
    put(h0, UP + _n(face - h0) * 0.6, 0.98)
    f.apply_ops(eel_ops(pts, dor, rad, s=1.08, gape=52, n=6))
    f.apply_ops(grip_ops(hand, ax, _n(_n(W - hand) * 0.8 + np.array([-0.3, -0.5, 0])), 0.95, s=1.1))


# ------------------------------------------------------------------ base dressing
FR = 9.7


def P(deg, z, r=FR):
    return V(r * math.cos(math.radians(deg)), r * math.sin(math.radians(deg)), z)


SPILL = BUCKET.p((0, 0, BUCKET_L / 2))
FLOW = _n(BUCKET.R[:, 2] * np.array([1, 1, 0]))


def water_ops(R_top, seed):
    """Shallow water: a light chop with rings spreading from the boot, the bucket, the stakes' feet and the eels."""
    n1 = Noise2(2.6, seed)
    src = ((-2.7, 1.6, 0.17, 1.55), (SPILL[0] - 2.2, SPILL[1] - 0.4, 0.17, 1.45), (-7.4, -2.6, 0.12, 1.3), (6.8, 1.8, 0.12, 1.4))

    def fn(X, Y, Z):
        r = np.sqrt(X * X + Y * Y)
        h = 0.06 * n1(X, Y)
        for x, y, a, w in src:
            q = np.sqrt((X - x) ** 2 + (Y - y) ** 2)
            h = h + a * np.cos(2 * math.pi * q / w) * np.exp(-q / 3.6)
        u, v = (X - SPILL[0]) * FLOW[0] + (Y - SPILL[1]) * FLOW[1], (X - SPILL[0]) * FLOW[1] - (Y - SPILL[1]) * FLOW[0]
        wd = 1.5 + 0.38 * np.clip(u, 0, 9)  # the spill fans out in streaks
        h = h + 0.6 * np.exp(-(v / wd) ** 4) * np.clip((u + 0.8) / 0.8, 0, 1) * np.exp(-np.clip(u, 0, 20) / 3.2) * (1 + 0.4 * np.cos(7.5 * v / wd))
        top = H + WATER + h - 0.65 * np.clip((r - R_top + 1.1) / 0.9, 0, 1) ** 2
        return np.maximum(0.7 * (Z - top), r - R_top - 1)
    return [("add", Func(fn, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 1.3)), 0.0)]


STAKES = ((22, 6.6), (43, 8.0), (64, 7.0), (85, 8.7), (106, 7.4), (127, 8.3), (148, 6.9))


def fence_ops(seed):
    """Eel pen: cleft stakes with withies woven in and out between them, ends sticking out."""
    rng = np.random.default_rng(seed)
    ops = []
    for i, (a, h) in enumerate(STAKES):
        lean = rng.uniform(-0.35, 0.35, 2)
        b, t = P(a, -0.2), P(a, h) + np.array([lean[0], lean[1], 0])
        ops.append(("add", Cone(b, t - UP * 0.7, 0.82, 0.7), 0.08))
        ops.append(("add", Cone(t - UP * 0.9, t + UP * 0.35, 0.66, config.fdm_pick(0.3, 0.5)), 0.1) if i != 3 else
                   ("add", Disc(t - UP * 1.2, t, 0.74, 0.78, 0.1), 0.08))  # the sawn one is the frog's seat
        if not config.FDM:
            for k in range(3):  # splits in the bark
                w = rng.uniform(0, 2 * math.pi)
                d = np.array([math.cos(w), math.sin(w), 0])
                z0 = rng.uniform(0.5, h * 0.55)
                ops.append(("sub", Cone(b + (t - b) * z0 / h + d * 0.78, b + (t - b) * min(0.9, z0 / h + 0.35) + d * 0.74, 0.1), 0.05))
    rw = config.fdm_pick(0.47, 0.6)
    for j in range(5):
        z = 0.85 + 0.92 * j
        aa = np.linspace(STAKES[0][0] - 9 + 3 * (j % 2), STAKES[-1][0] + 8 - 4 * (j % 3), 90)
        q = (aa - STAKES[0][0]) / 21.0
        pts = [P(a, z + 0.12 * math.sin(1.3 * a / 10 + j) + (0.25 * (j - 2) * (0.1 if j < 4 else 0.8) * math.sin(a / 14)), FR + 0.86 * math.cos(math.pi * (x + j))) for a, x in zip(aa, q)]
        ops.append(("add", Tube(pts, np.linspace(rw + 0.06, rw - config.fdm_pick(0.05, 0.0), len(pts))), config.fdm_pick(0.05, 0.12)))
    return ops


def frog_ops(c, yaw):
    """A small frog squatting on the sawn stake, watching."""
    L = Local(c, rot_matrix(0, 0, yaw), 1.0)
    t = config.fdm_pick(0.3, 0.5)
    ops = [("add", L.ell((0, 0.2, 0.75), (0.85, 1.15, 0.7), rot_matrix(-32, 0, 0)), 0.1), ("add", L.ell((0, -0.65, 1.25), (0.78, 0.72, 0.48)), 0.2)]
    for s in (-1, 1):
        ops += [("add", L.sphere((s * 0.45, -0.6, 1.66), config.fdm_pick(0.3, 0.36)), 0.06), ("add", L.ell((s * 0.85, 0.55, 0.45), (0.42, 0.85, 0.48)), 0.1),
                ("add", L.cone((s * 0.9, 0.0, 0.15), (s * 1.05, -0.5, 0.1), t), 0.08), ("add", L.cone((s * 0.5, -0.6, 0.8), (s * 0.62, -0.85, 0.1), t), 0.08)]
    if not config.FDM:
        ops.append(("sub", Tube([L.p((0.78 * math.sin(a), -0.65 - 0.74 * math.cos(a), 1.2)) for a in np.linspace(-1.3, 1.3, 9)], [0.08] * 9), 0.04))
    return ops


def bucket_ops():
    """Coopered bucket on its side: staves, two hoops, ears and a rope handle, water pouring from the mouth."""
    L, hl = BUCKET, BUCKET_L / 2
    w = config.fdm_pick(0.6, 1.2)

    def wall(X, Y, Z):
        d = [A - c for A, c in zip((X, Y, Z), L.c)]
        x, y, z = (L.R[0, i] * d[0] + L.R[1, i] * d[1] + L.R[2, i] * d[2] for i in range(3))
        r, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        ro = 2.12 + 0.09 * z
        s = np.abs((a * 13 / (2 * math.pi)) % 1.0 - 0.5)  # 0.5 at a joint
        ro = ro - config.fdm_pick(0.16, 0.0) * np.clip((s - 0.43) / 0.06, 0, 1)
        body = smax(r - ro, np.abs(z) - hl, 0.12)
        return smax(body, -np.maximum(r - (2.12 + 0.09 * z - w), -hl + 0.8 - z), 0.1) * 0.9
    ops = [("add", Func(wall, L.c - 3.6, L.c + 3.6), 0.0)]
    for z in (-1.45, 1.3):
        ops.append(("add", Diff(Disc(L.p((0, 0, z - 0.36)), L.p((0, 0, z + 0.36)), 2.32 + 0.09 * z, None, 0.1), Disc(L.p((0, 0, z - 1)), L.p((0, 0, z + 1)), 1.9 + 0.09 * z)), 0.04))
    # rope handle, fallen forward on the water
    r = config.fdm_pick(0.4, 0.55)
    e = L.p((0, 0, hl - 0.4))
    side = _n(np.cross(L.R[:, 2], UP))
    side = side if side[1] < 0 else -side
    a0, b0 = e + side * 2.25 + UP * 0.3, e + side * 1.2 - UP * 1.7
    H1 = spline([a0, a0 + side * 0.75 - UP * 0.9, V(*(a0 + side * 0.9 - L.R[:, 2] * 1.0)[:2], WATER + 0.3), V(*(b0 + side * 1.0 - L.R[:, 2] * 1.7)[:2], WATER + 0.15), V(*(b0 - L.R[:, 2] * 1.4)[:2], WATER)], 6)
    ops += [("add", Tube(H1, [r] * len(H1)), 0.06), ("add", Sphere(a0, 0.62), 0.08)]
    # the spill: a tongue of water sliding over the lip and fanning out
    d = _n(L.R[:, 2] * np.array([1, 1, 0]))
    s = np.cross(UP, d)
    for k, (o, ln) in enumerate(((-1.0, 1.8), (-0.35, 2.3), (0.35, 2.4), (1.0, 1.9))):
        p0 = L.p((0, 0, 0.2)) - UP * 1.15 + s * o
        Q = spline([p0, SPILL - UP * 1.25 + s * o * 1.05, SPILL + d * 1.2 - UP * 1.9 + s * o * 1.35, V(*(SPILL + d * ln + s * o * 1.5)[:2], WATER - 0.35)], 5)
        ops.append(("add", Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.5, 1], [0.75, 0.65, 0.6])), 0.5))
    for k, (o, r1) in enumerate(((3.2, 0.42), (4.6, 0.5), (4.0, 0.4))):  # splashes
        q = SPILL + d * o + s * (k - 1) * 1.9
        ops.append(("add", Ellipsoid(V(q[0], q[1], WATER + 0.1), (r1 + 0.1, r1 + 0.1, r1 + 0.15)), 0.2))
    return ops, d, s


def trap_ops():
    """Wicker eel trap leaning on the fence: a bottle of woven osiers with a flared mouth and an inner funnel."""
    a, b = V(-8.6, 1.4, 0.5), V(-7.9, 5.6, 8.9)
    ax = _n(b - a)
    Ln = float(np.linalg.norm(b - a))
    F = np.stack(frame(ax), 1)
    prof = PchipInterpolator([0, 0.6, 2.8, 5.4, 7.3, 8.6, Ln], [1.0, 1.55, 1.85, 1.6, 1.15, 1.5, 1.95])

    def fn(X, Y, Z):
        d = [A - c for A, c in zip((X, Y, Z), a)]
        x, y, z = (F[0, i] * d[0] + F[1, i] * d[1] + F[2, i] * d[2] for i in range(3))
        r, t = np.sqrt(x * x + y * y), np.arctan2(y, x)
        zz = np.clip(z, 0, Ln)
        w = np.abs(np.cos(math.pi * zz / 0.62)) ** 0.7 - 0.5  # weavers, passing over alternate ribs
        row = np.floor(zz / 0.62 + 0.5)
        over = np.cos(8 * t + math.pi * row)
        g = config.fdm_pick(0.17, 0.0) * (w + 0.75 * over) + config.fdm_pick(0.0, 0.12) * np.cos(math.pi * 2 * zz / 1.7)
        body = smax((r - prof(zz) - g) * 0.72, np.maximum(-z, z - Ln), 0.15)
        funnel = r - np.clip(config.fdm_pick(1.25, 0.95) - 0.45 * (Ln - z), 0.2, 2)  # entrance
        return smax(body, -np.maximum(funnel, Ln - config.fdm_pick(2.0, 0.9) - z) * 0.8, 0.12)
    lo, hi = np.minimum(a, b) - 2.6, np.maximum(a, b) + 2.6
    ops = [("add", Func(fn, lo, hi), 0.0)]
    for z, r in ((0.6, 1.6), (7.3, 1.25), (Ln - 0.15, 1.95)):  # bindings
        ops.append(("add", Torus(a + ax * z, ax, r, config.fdm_pick(0.34, 0.48)), 0.05))
    return ops


def reed_ops():
    """Reedmace behind his left side: stems, brown heads and folded leaves."""
    ops = []
    r = config.r_haft(0.45)
    for (x, y), (dx, dy), h in (((9.3, -0.6), (0.7, -0.2), 11.5), ((10.0, 1.0), (0.2, 0.4), 9.4), ((8.6, 0.7), (-0.2, 0.6), 7.6)):
        Q = np.array(spline([V(x, y, -0.2), V(x + dx * 0.3, y + dy * 0.3, h * 0.55), V(x + dx, y + dy, h)], 6))
        ops.append(("add", Tube(Q, [r + 0.08] * len(Q)), 0.08))
        d = _n(Q[-1] - Q[-3])
        ops.append(("add", Cone(Q[-1] - d * 2.4, Q[-1] - d * 0.6, 0.78, 0.74), 0.06))
        ops.append(("add", Cone(Q[-1] - d * 0.4, Q[-1] + d * 0.5, r, config.r_feature(0.3)), 0.06))
    for (x, y), (dx, dy), h in (((9.0, -0.9), (0.9, -1.7), 5.4), ((10.2, 0.2), (0.9, -0.6), 6.4), ((9.4, 1.4), (0.9, 1.3), 5.2)):
        Q = spline([V(x, y, -0.2), V(x + dx * 0.25, y + dy * 0.25, h * 0.6), V(x + dx * 0.7, y + dy * 0.7, h), V(x + dx, y + dy, h - 0.9)], 5)
        ops.append(("add", Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.6, 1], [0.62, 0.55, config.r_feature(0.35)])), 0.1))
    return ops


def loose_eels(d, s):
    """Two eels leaving with the spill, one going over the fence."""
    ops = []
    w = WATER
    g = lambda q, z: V(q[0], q[1], z)  # noqa: E731
    m = SPILL
    A = [m - d * 1.6 - UP * 0.5, m + d * 0.2 - UP * 0.35, g(m + d * 1.7 + s * 0.2, w + 0.95), g(m + d * 3.0 - s * 0.6, w + 0.35), g(m + d * 4.4 - s * 0.5, w + 0.6),
         g(m + d * 5.6 + s * 0.3, w + 0.45), g(m + d * 6.7 - s * 0.2, w + 0.85)]
    ops += eel_ops(A, [UP] * len(A), [0.62, 0.7, 0.76, 0.76, 0.74, 0.72, 0.68], s=0.76)
    B = [V(-1.4, -9.8, w + 0.2), V(-2.9, -9.3, w + 0.5), V(-4.4, -9.2, w - 0.1), V(-6.3, -8.1, w + 0.55), V(-7.7, -6.4, w + 0.1), V(-8.6, -4.7, w + 0.35), V(-8.6, -3.2, w + 0.8)]
    ops += eel_ops(B, [UP] * len(B), [0.45, 0.6, 0.7, 0.75, 0.74, 0.72, 0.68], s=0.76)
    a = 53
    ra = lambda r, z, da=0.0: P(a + da, z, r)  # noqa: E731
    C = [ra(6.0, w - 0.1, -26), ra(6.9, w + 0.45, -14), ra(7.7, 1.3, -3), ra(8.35, 3.4, 1), ra(9.0, 5.35, 1), ra(9.9, 5.95, 0), ra(10.75, 4.9, -1), ra(11.05, 3.4, -2)]
    out = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
    ops += eel_ops(C, [UP, UP, UP - out, -out + UP * 0.3, UP - out * 0.6, UP, out + UP * 0.2, out], [0.45, 0.6, 0.72, 0.78, 0.8, 0.78, 0.74, 0.7], s=0.76)
    return ops


def build(seed=1795):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 29.5), config.vox(0.124))
    legs(f)
    clothes(f)
    arms(f)
    drips(f)
    head(f)
    big_eel(f)
    X, Y, Z = f.grid()  # wet cloth and skin: a faint irregularity below the neck
    band = np.abs(f.d) < 0.35
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Z))
    w = np.clip(H + 18.5 - Zb, 0, 1) * (Xb > -4.5)
    f.d[band] += (config.fdm_pick(0.045, 0.02) * w * Noise3(0.9, seed)(Xb, Yb, Zb)).astype(np.float32)
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.fill_voids()
    m = f.to_manifold()
    bops, d, s = bucket_ops()
    gops = water_ops(R_top, seed) + fence_ops(seed) + trap_ops() + reed_ops() + bops + loose_eels(d, s) + frog_ops(P(STAKES[3][0], STAKES[3][1] - 0.1), -12)
    ground = field_from_ops(gops, config.vox(0.124), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    rim = np.sqrt(Xg ** 2 + Yg ** 2) - np.where(Zg < H + 1.0, R_top - 0.1, R - 0.1)
    ground.d = np.maximum(ground.d, rim).astype(np.float32)
    ground.fill_voids()
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    out = base + ground.to_manifold() + m
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the hat above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/eel_catcher.py",
#  "items": [
#   {"id": "detail:eel_catcher", "name": "Eel Catcher", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 27.1, "preview": "dnd-minis/previews/detail/eel_catcher.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["swamp"],
#     "features": ["beard", "eels", "frog", "shallow water", "slime", "slouch hat", "waders", "wattle fence"],
#     "gear": ["bucket", "eel trap", "knife"],
#     "pose": ["slipping on a bucket, an eel wound round one arm"],
#     "race": ["human"],
#     "role": ["eel catcher"]}}
#  ]}
# ///

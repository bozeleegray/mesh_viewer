"""Leech Collector (#1799), Medium NPC, 25 mm base: a gaunt man on one leg in a bog pool, picking the catch off his other shin.

He uses himself as bait. The left leg is pulled up across him, bare and hung with leeches; bent over it with the tip of his tongue
out, he has one by the tail in his tweezers, stretched long and not letting go. The other hand holds the jar ready under the knee.
A leech he has not noticed is climbing his hat.

Collector: `Coat` is one distance function in the torso frame, a short tail coat hanging open over the thighs. `leech` is a
tapering tube with ring grooves and a sucker at each end. Base: `Bog` is one height field, a muddy bank round still water with
ripple rings about the leg.

Townsfolk NPC; the SRD has no leech collector, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.ndimage import gaussian_filter

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Sphere, frame, rot_matrix, smax
from detailed.bandit_kit import ear_ops, grip_ops, head_ops
from detailed.biped import grad, strap
from detailed.canine import _n
from detailed.cultist import fold_path
from detailed.folk import Torus
from detailed.human import Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.undead import Tube, spline

META = {"name": "Leech Collector", "diam": 25.0, "size": "M", "height": 29.0, "color": (96, 112, 92)}
TAGS = {"category": "npc", "creature_type": "humanoid", "race": "human", "role": "leech collector", "armor": "none",
        "weapons": [], "gear": ["tweezers", "leech jar", "satchel"],
        "features": ["tall hat", "tail coat", "rolled trousers", "bare feet", "leeches", "long hair", "bog pool", "water lilies", "reeds",
                     "frog", "heron track"],
        "pose": "on one leg in the water, pulling a leech off the raised shin"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
CROWN = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


T = Local(V(-0.2, 2.3, 12.0), rot_matrix(19, -3, 8))  # torso frame: origin between the hips, bent over the raised leg
HEAD_R = rot_matrix(27, 5, 10)
HEAD_C = T.p((0.1, -1.2, 11.9))
HS = 1.03
KNEE, ANKLE = V(5.0, -2.0, 12.5), V(0.7, -5.0, 10.4)  # raised leg, the shin across the front
TWEEZ = V(-1.3, -7.0, 16.0)  # right fist
TIP = V(1.2, -6.9, 13.9)  # tweezer tips
JAR = V(7.0, -6.2, 9.6)  # middle of the jar
JOUT = _n(np.array([0.62, 0.72, 0.25]))  # the palm lies on this side of the jar
JHAND = JAR + JOUT * 1.75

# rows: z, half-width x, half-depth y, centre y
COAT = np.array([(-5.6, 3.9, 3.0, 0.9), (-3.0, 3.35, 2.6, 0.6), (-1.0, 2.75, 2.15, 0.3), (0.6, 2.35, 1.85, 0.1), (2.2, 2.4, 1.85, 0.05), (4.4, 2.75, 2.05, 0.1),
                 (6.4, 2.95, 2.05, 0.25), (7.6, 2.75, 1.8, 0.35), (8.6, 1.9, 1.5, 0.25), (9.4, 1.4, 1.35, 0.1)])


def world_to(L, X, Y, Z):
    d = [A - c for A, c in zip((X, Y, Z), L.c)]
    return [L.R[0, i] * d[0] + L.R[1, i] * d[1] + L.R[2, i] * d[2] for i in range(3)]


class Coat(Func):
    """Short tail coat: the skirts only behind the hips, split up the back, with a frayed hem."""

    def __init__(self):
        self.f = [PchipInterpolator(COAT[:, 0], COAT[:, i]) for i in range(1, 4)]
        super().__init__(self._d, T.p((0, 0, 1.6)) - 9.6, T.p((0, 0, 1.6)) + 9.6)

    def _d(self, X, Y, Z):
        x, y, z0 = world_to(T, X, Y, Z)
        z = np.clip(z0, COAT[0, 0], COAT[-1, 0])
        rx, ry, cy = (p(z) for p in self.f)
        yy = y - cy
        th, r = np.arctan2(x, -yy), np.sqrt(x * x + yy * yy)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        low = np.clip((-0.4 - z0) / 4.5, 0, 1)
        rc = rc + low * 0.4 * np.sin(8 * th + 0.7)
        hem = COAT[0, 0] + 0.35 * np.sin(7 * th) + 0.25 * np.sin(17 * th + 1)
        d = smax(0.75 * (r - rc), np.maximum(hem - z0, z0 - COAT[-1, 0]), 0.25)
        d = smax(d, -np.maximum(y - 0.9 - 0.35 * np.clip(-z0, 0, 6), z0 + 0.1) * 0.85, 0.3)  # nothing in front below the waist
        vent = 0.1 + 0.2 * np.clip(-0.8 - z0, 0, 9)
        return smax(d, -np.maximum(np.maximum(np.abs(x + 0.2) - vent, 1.5 - y), z0 + 0.8) * 0.8, 0.3)


def on_coat(f, deg, z, t_max=5.0):
    a = math.radians(deg)
    q = f.surface_point(T.p((0, 0.1, z)), T.R @ np.array([math.sin(a), -math.cos(a), 0]), t_max=t_max)
    return q, (None if q is None else grad(f, q))


def on_front(f, x, z):
    q = f.surface_point(T.p((x, 0.0, z)), -T.R[:, 1], t_max=5)
    return q, (None if q is None else grad(f, q))


def leech(f, Q, r=0.5, n_per=6):
    """A leech along the points Q, head first: thickest behind the middle, ringed, a sucker at each end."""
    r = config.fdm_pick(r, max(r * 1.1, 0.56))
    P = spline(Q, n_per)
    s = np.linspace(0, 1, len(P))
    rs = r * np.interp(s, [0, 0.12, 0.6, 0.9, 1], [0.72, 0.66, 1.0, 0.8, 0.75])
    f.add(Tube(P, np.maximum(rs, config.r_feature(0.3))), k=0.05)
    f.add(Sphere(P[0], r * 0.95), k=0.08)
    f.add(Sphere(P[-1], r * 0.9), k=0.05)
    if not config.FDM:
        L = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(np.array(P), axis=0), axis=1))])
        for t in np.arange(0.5, L[-1] - 0.3, 0.42):
            i = min(int(np.searchsorted(L, t)), len(P) - 1)
            f.sub(Torus(P[i], _n(P[i] - P[i - 1]), rs[i] + 0.07, 0.11), k=0.03)


# ------------------------------------------------------------------ legs
def foot(f, ankle, fwd, up, s=1.0):
    """Long bony bare foot from the ankle along fwd, instep toward up."""
    fw = _n(fwd)
    up = _n(np.asarray(up, float) - fw * (np.asarray(up, float) @ fw))
    L = Local(ankle, np.stack([np.cross(fw, up) * -1, -fw, up], 1), s)
    if np.linalg.det(L.R) < 0:
        L.R[:, 0] *= -1
    f.add(Union([L.ell((0, 0.55, -0.75), (0.78, 0.85, 0.75)), L.cone((0, -0.1, -0.5), (0, -2.0, -1.0), 0.72, 0.58), L.ell((0, -2.1, -1.1), (1.0, 0.8, 0.5))], 0.35), k=0.2)
    for i, x in enumerate((-0.72, -0.3, 0.06, 0.4, 0.72)):
        r = config.fdm_pick((0.36, 0.29, 0.28, 0.27, 0.27), (0.5,) * 5)[i]
        f.add(L.cone((x, -2.5, -1.12), (x * 1.12, -3.3 + 0.12 * i, -1.22), r, r), k=0.07)
        if not config.FDM:
            f.add(L.cone((x * 0.4, -0.7, -0.05), (x, -2.3, -0.72), 0.14), k=0.1)
    for g in (-1, 1):
        f.add(L.sphere((g * 0.66, 0.05, 0.05), 0.36), k=0.12)


def legs(f):
    LEG = {-1: (T.p((-1.3, 0.1, -0.2)), V(-1.7, 0.3, 7.0), V(-1.3, 1.5, 1.5)), 1: (T.p((1.3, -0.1, -0.1)), KNEE, ANKLE)}
    f.add(Union([Ellipsoid(T.p((0, 0.2, 0.2)), (2.2, 1.8, 1.6), T.R), Ellipsoid(T.p((0, 0.6, -0.8)), (2.0, 1.6, 1.5), T.R)], 0.4), k=0.2)
    for sx, (hip, knee, ankle) in LEG.items():
        th, sh = _n(knee - hip), _n(ankle - knee)
        fr = -_n(_n(hip - knee) + _n(ankle - knee)) if sx > 0 else np.array([0.1, -1.0, 0.1])
        fr = _n(fr - sh * (fr @ sh))
        ln, lt = float(np.linalg.norm(ankle - knee)), float(np.linalg.norm(knee - hip))
        # trousers, rolled up above the knee in three thick turns
        end = hip + th * (lt - 0.75)
        f.add(Union([Cone(hip, end, 1.8, 1.42)], 0), k=0.45)
        u = _n(np.cross(fr, th))
        w = _n(np.cross(th, u))
        for t0, sg, rr in ((-1.9, 1, 0.36), (-2.7, -1, 0.34), (-3.4, 1, 0.3)):
            aa = np.linspace(-1.4, 1.4, 11)
            fold_path(f, [knee + th * (t0 + 0.25 * a * a) for a in aa], [w * sg * math.cos(a) + u * math.sin(a) for a in aa], rr, rr * 0.6, 0.2, t_max=3)
        for t, R_, r in ((0.35, 1.32, 0.42), (-0.25, 1.4, 0.45), (-0.85, 1.42, 0.4)):
            f.add(Torus(end + th * t, _n(th + 0.07 * u * (1 if t > 0 else -1)), R_, r), k=0.05)
        # bony knee, thin shin with the calf slung behind it
        cal = -fr
        f.add(Union([Cone(end, knee, 1.1, 1.0), Sphere(knee, 1.08), Cone(knee, ankle, 0.92, 0.68),
                     Ellipsoid(knee + sh * ln * 0.36 + cal * 0.42, (0.92, 0.95, 1.5), np.stack(frame(sh), 1))], 0.35), k=0.1)
        f.add(Ellipsoid(knee + _n(fr + th * 0.5) * 0.72, (0.62, 0.62, 0.55), np.stack(frame(_n(fr + th * 0.5)), 1)), k=0.15)
        f.add(Cone(knee + sh * 1.0 + fr * 0.55, ankle - sh * 0.6 + fr * 0.35, 0.36, 0.34), k=0.2)  # shin bone
        if sx < 0:
            foot(f, ankle, (-0.25, -1, 0), UP, 1.1)
        else:
            foot(f, ankle, _n(sh * 0.45 + np.array([-0.45, -0.75, -0.35])), _n(fr + UP * 0.5), 1.05)
    # ---- the catch: leeches hanging from the raised shin, two on the standing leg
    sh = _n(ANKLE - KNEE)
    for t, side, L_, sw in ((0.2, -0.5, 2.3, 0.3), (0.42, 0.35, 3.0, -0.4), (0.63, -0.6, 2.2, 0.35), (0.84, 0.3, 2.6, 0.3)):
        c = KNEE + (ANKLE - KNEE) * t
        d = _n(np.array([0, side - 0.55, -0.9]))
        q = f.surface_point(c, d, t_max=2.5)
        n = grad(f, q)
        leech(f, [q - n * 0.1, q + n * 0.45 - UP * 0.4, q + n * 0.5 - UP * L_ * 0.55 + sh * sw, q + n * 0.25 - UP * L_ + sh * sw * 1.7], 0.52)
    for z, a, dz in ((4.6, -0.5, -1.7), (3.2, 0.7, 1.5)):
        c = V(-1.45, 1.0, z)
        Q = []
        for t in np.linspace(0, 1, 5):
            b = a + 1.1 * t * (1 if a < 0 else -1)
            q = f.surface_point(c + UP * dz * t, np.array([math.sin(b), -math.cos(b), 0]), t_max=2.2)
            if q is not None:
                Q.append(q + grad(f, q) * 0.2)
        leech(f, Q, 0.46, 3)


# ------------------------------------------------------------------ coat
def coat(f):
    fp = config.fdm_pick
    f.add(Coat(), k=0.15)
    # waistcoat showing between lapels; row of buttons
    for g in (-1, 1):
        Q = [on_front(f, g * x, z) for x, z in ((0.75, 8.2), (1.35, 7.0), (1.5, 5.4), (1.35, 3.6), (1.5, 1.8), (1.9, 0.3))]
        Q = [(q, n) for q, n in Q if q is not None]
        f.add(Tube(spline([q + n * 0.02 for q, n in Q], 5), [fp(0.33, 0.45)] * (5 * (len(Q) - 1) + 1)), k=0.1)
        q, n = on_front(f, g * 1.75, 6.9)  # lapel notch
        if q is not None:
            f.add(Ellipsoid(q, (0.75, 0.32, 0.95), T.R @ rot_matrix(0, g * 25, g * 25)), k=0.08)
    for z in (5.6, 4.3, 3.0, 1.7):
        q, n = on_front(f, 0.0, z)
        f.add(Sphere(q + n * 0.05, fp(0.3, 0.42)), k=0.04)
    if not config.FDM:
        Q = [on_front(f, 0.32, z)[0] for z in np.linspace(7.2, 0.6, 12)]
        f.sub(Tube([q for q in Q if q is not None], [0.12] * sum(q is not None for q in Q)), k=0.05)
    # neckerchief
    f.add(Torus(T.p((0, -0.05, 9.0)), _n(T.R @ np.array([0, -0.25, 1])), 1.4, 0.5), k=0.1)
    q, n = on_front(f, 0.0, 8.3)
    f.add(Sphere(q + n * 0.1, 0.5), k=0.08)
    for g in (-1, 1):
        f.add(Tube([q + n * 0.1, q + n * 0.25 + T.R @ np.array([g * 0.55, 0, -1.5])], [fp(0.34, 0.48), fp(0.42, 0.52)]), k=0.08)
    # back: seam, two buttons, a stitched patch
    for deg in (163, 197):
        q, n = on_coat(f, deg, 0.0)
        f.add(Sphere(q + n * 0.05, 0.38), k=0.04)
    q, n = on_coat(f, 200, 4.9)
    M = np.stack(frame(n), 1)
    f.add(Box(q - n * 0.1, (0.95, 1.05, 0.33), 0.12, M @ rot_matrix(0, 0, 12)), k=0.04)
    if not config.FDM:
        S = M @ rot_matrix(0, 0, 12)
        for a in np.linspace(0, 2 * math.pi, 14, endpoint=False):
            o = np.array([math.cos(a), math.sin(a)]) / max(abs(math.cos(a)), abs(math.sin(a)))
            p = q + S @ np.array([o[0] * 0.95, o[1] * 1.05, 0.12])
            f.sub(Cone(p - S @ np.array([o[0], o[1], 0]) * 0.2, p + S @ np.array([o[0], o[1], 0]) * 0.18, 0.1), k=0.03)
        Q = [on_coat(f, 180, z)[0] for z in np.linspace(8.0, -0.4, 14)]
        f.sub(Tube(Q, [0.11] * 14), k=0.05)
    # satchel on its strap: left shoulder to right hip
    line = [(-88, 0.4), (-68, 1.3), (-45, 2.6), (-20, 4.3), (5, 5.8), (26, 7.0), (45, 7.8), (90, 8.2), (135, 7.8), (160, 6.6), (185, 5.0), (210, 3.3), (235, 1.8), (258, 0.8)]
    P = [on_coat(f, a, z) for a, z in line]
    strap(f, [(q + n * 0.1, n) for q, n in P if q is not None], 0.85, fp(0.4, 0.55), k=0.05)
    q, n = on_coat(f, -98, -1.1)
    n = _n(n * np.array([1, 1, 0]))
    w = np.cross(UP, n)
    S = Local(q + n * 0.75, np.stack([w, n, UP], 1))
    f.add(S.box((0, 0, 0), (1.75, 0.95, 1.55), 0.45), k=0.08)
    f.add(S.box((0, 0.75, 0.45), (1.65, 0.42, 0.95), 0.3), k=0.05)
    f.add(S.box((0, 1.15, -0.4), (0.42, 0.25, 0.42), 0.1), k=0.04)
    for x in (-0.75, 0.55):  # stoppered phials in the satchel
        f.add(S.cone((x, 0.0, 1.2), (x, 0.0, 2.2), 0.52, 0.48), k=0.06)
        f.add(S.cone((x, 0.0, 2.3), (x, 0.0, 2.8), 0.36, 0.42), k=0.05)


# ------------------------------------------------------------------ arms
def arms(f):
    fp = config.fdm_pick
    for sx, hand, pole in ((-1, TWEEZ, (-1.0, 0.0, 0.1)), (1, JHAND, (1.0, 0.5, 0.2))):
        S = T.p((sx * 2.75, 0.3, 7.2))
        E, W = two_bone(S, hand, 4.7, 4.9, pole)
        d, b = _n(hand - E), _n(E - S)
        W = hand - d * 1.1
        inn = _n(_n(S - E) + d)
        f.add(Union([Ellipsoid(S + b * 0.3, (1.3, 1.3, 1.6), np.stack(frame(b), 1)), Cone(S, E, 1.22, 1.0), Sphere(E - inn * 0.12, 1.0),
                     Cone(E, W - d * 0.9, 1.0, 1.02)], 0.3), k=0.4)
        u = _n(np.cross(inn, b))
        for c, ax, t0, sg, rr in ((E, b, -0.7, 1, 0.34), (E, d, 0.6, 1, 0.34), (E, b, -1.6, 1, 0.28), (E, b, -2.5, -1, 0.26), (E, b, -1.2, -1, 0.28)):
            m = _n(inn * sg - ax * ((inn * sg) @ ax))
            aa = np.linspace(-1.5, 1.5, 11)
            fold_path(f, [c + ax * (t0 + 0.18 * a * a) for a in aa], [m * math.cos(a) + u * math.sin(a) for a in aa], rr, rr * 0.6, 0.18, t_max=2.4)
        f.add(Disc(W - d * 1.5, W - d * 0.4, 1.25, 1.2, 0.2), k=0.06)  # worn cuff
        f.sub(Sphere(W - d * 0.2, 0.85), k=0.1)
        f.add(Cone(W - d * 1.0, hand - d * 0.3, 0.62, 0.62), k=0.1)
        if sx < 0:
            ax = _n(TIP - hand)
            f.apply_ops(grip_ops(hand, ax, _n(W - hand + UP * 0.2), 0.42, s=1.12))
        else:
            f.apply_ops(grip_ops(JAR, UP, JOUT, 1.42, s=config.fdm_pick(1.12, 0.92), a1=118.0, nails=False))
    # tweezers: two long springy arms joined at the back, closed on the leech
    ax = _n(TIP - TWEEZ)
    sd = _n(np.cross(ax, UP))
    a = TWEEZ - ax * 1.9
    f.add(Sphere(a, fp(0.45, 0.6)), k=0.05)
    for g in (-1, 1):
        o = fp(0.42, 0.45)
        f.add(Tube(spline([a, TWEEZ - ax * 0.5 + sd * g * o, TWEEZ + ax * 1.4 + sd * g * o, TIP + sd * g * 0.12], 5), [fp(0.33, 0.5)] * 16), k=0.05)


def prize(f):
    """The leech that will not let go: stretched from the shin to the tweezers."""
    c = KNEE + (ANKLE - KNEE) * 0.55
    d = _n(TIP - c)
    q = f.surface_point(c, d, t_max=2.5)
    leech(f, [q - d * 0.1, q + (TIP - q) * 0.35 - UP * 0.1, q + (TIP - q) * 0.7, TIP, TIP + d * 0.9 - UP * 0.35 + np.array([-0.2, 0, 0])], 0.55)
    f.add(Sphere(q, 0.72), k=0.35)  # the skin pulled up with it


def jar_body(f, c, R, r=1.5, h=1.9, lid=False):
    J = Local(c, R)
    f.add(Disc(J.p((0, 0, -h)), J.p((0, 0, h * 0.55)), r, r, 0.35), k=0.04)
    f.add(Disc(J.p((0, 0, h * 0.4)), J.p((0, 0, h * 0.95)), r * 0.88, r * 0.72, 0.15), k=0.12)
    f.add(Torus(J.p((0, 0, h * 0.98)), J.R[:, 2], r * 0.74, config.fdm_pick(0.32, 0.42)), k=0.05)
    if not config.FDM:
        for z in (-h * 0.72, h * 0.3):
            f.add(Torus(J.p((0, 0, z)), J.R[:, 2], r - 0.03, 0.15), k=0.04)
    if lid:  # cloth tied over the mouth
        f.add(J.ell((0, 0, h * 1.02), (r * 0.95, r * 0.95, 0.5)), k=0.06)
        n_ = config.fdm_pick(11, 7)
        for i in range(n_):
            a = 2 * math.pi * i / n_
            o = np.array([math.cos(a), math.sin(a), 0])
            f.add(J.cone(o * r * 0.8 + [0, 0, h * 0.95], o * r * 1.0 + [0, 0, h * 0.5], config.fdm_pick(0.32, 0.48)), k=0.08)
        f.add(Torus(J.p((0, 0, h * 0.8)), J.R[:, 2], r * 0.9, config.fdm_pick(0.24, 0.4)), k=0.04)
    else:
        f.sub(Disc(J.p((0, 0, h * 0.35)), J.p((0, 0, h * 1.4)), r * 0.36, r * 0.42, 0.1), k=0.06)
    return J


def jar(f):
    J = jar_body(f, JAR, rot_matrix(6, -8, 0))
    leech(f, [J.p((-0.5, -0.4, 0.9)), J.p((-0.75, -0.75, 2.1)), J.p((-1.45, -1.05, 1.6)), J.p((-1.5, -1.0, 0.2))], 0.45, 5)


# ------------------------------------------------------------------ head
def head(f):
    global CROWN
    L = Local(HEAD_C, HEAD_R, HS)
    fp, rf = config.fdm_pick, config.r_feature
    f.add(Cone(T.p((0, 0.1, 8.4)), L.p((0, 0.4, -1.2)), 1.15, 1.1), k=0.3)
    f.add(L.sphere((0, -0.75, -2.75), 0.45), k=0.25)  # Adam's apple
    body, det, P = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="none", jaw=0.85, age=1.0, ears=False)
    for sx in (-1, 1):
        det.append(("sub", L.ell((sx * 1.42, -1.35, -1.25), (0.38, 0.6, 0.6)), 0.3))  # hollow cheeks
    f.apply_ops(body + det)
    f.add(L.cone((0, -2.3, -0.1), (0, -3.15, -0.85), 0.3, 0.4), k=0.12)  # a long nose
    f.add(L.ell((0, -2.05, -2.15), (0.5, 0.45, 0.45)), k=0.2)
    f.add(L.ell((0.36, -2.45, -1.5), (0.27, 0.42, 0.2) if not config.FDM else (0.42, 0.5, 0.4), rot_matrix(18, 0, 20)), k=0.05)  # tip of the tongue
    for sx in (-1, 1):
        Q = spline([L.p((sx * 0.18, -2.3, 0.35)), L.p((sx * 0.75, -2.3, 0.62 + 0.15 * (sx > 0))), L.p((sx * 1.45, -1.75, 0.35))], 4)
        f.add(Tube(Q, np.linspace(rf(0.28), rf(0.3), len(Q))), k=0.07)
        if not config.FDM:
            f.sub(L.sphere((sx * 0.6, -2.29, -0.08), 0.13), k=0.03)
        f.apply_ops(ear_ops(P, HEAD_R, HS, sx))
    if not config.FDM:  # stubble
        rng = np.random.default_rng(5)
        for _ in range(60):
            a = rng.uniform(-1.2, 1.2)
            q = f.surface_point(L.p((0, -0.6, rng.uniform(-2.2, -1.3))), HEAD_R @ np.array([math.sin(a), -math.cos(a), -0.25]), t_max=2.5)
            if q is not None and (HEAD_R.T @ (q - L.c))[2] < -1.7 * HS:
                f.sub(Sphere(q + grad(f, q) * 0.03, 0.1), k=0.02)
    # lank hair from under the hat
    f.add(L.ell((0, 0.5, 0.2), (1.9, 2.1, 2.1)), k=0.08)
    n_ = fp(17, 10)
    for i, a in enumerate(np.linspace(math.radians(68), math.radians(292), n_)):
        o = np.array([math.sin(a), -math.cos(a), 0])
        o2 = o * np.array([1.9, 2.15, 1])
        l_ = 3.2 + 0.7 * math.sin(2.3 * i)
        A = L.p(o2 * 0.95 + [0, 0.35, 0.9])
        B = L.p(o2 * 1.04 + [0, 0.35, -0.8])
        C = B + (-UP * l_ * 0.55 + HEAD_R @ o * 0.1)
        D = C + (-UP * l_ * 0.35 + HEAD_R @ o * 0.25)
        Q = spline([A, B, C, D], 4)
        f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.5, 1], [0.45, fp(0.42, 0.55), fp(0.3, 0.48)])), k=fp(0.07, 0.2))
    # tall hat: dented, the brim sagging, set back on the head
    K = Local(L.p((0, 0.35, 1.0)), HEAD_R @ rot_matrix(-20, -5, 0), HS)

    def brim(X, Y, Z):
        x, y, z = world_to(K, X, Y, Z)
        r, th = np.sqrt(x * x + y * y), np.arctan2(x, -y)
        z = z - 0.045 * (r - 1.8) ** 2 * np.sign(r - 1.8) * (1.0 - 2.0 * np.cos(th) ** 2) * 1.6
        q0, q1 = r - (3.6 + 0.12 * np.sin(3 * th)), np.abs(z) - config.fdm_pick(0.36, 0.55)
        return smax(q0, q1, 0.25) * 0.9
    c = K.p((0, 0, 0))
    f.add(Func(brim, c - 4.4, c + 4.4), k=0.06)
    f.add(Disc(K.p((0, 0, -0.1)), K.p((0.1, 0.1, 2.6)), 2.35 * HS, 2.05 * HS, 0.15), k=0.12)
    f.add(Disc(K.p((0.1, 0.1, 2.3)), K.p((0.45, 0.25, 5.3)), 2.05 * HS, 2.35 * HS, 0.25), k=0.35)
    f.sub(K.ell((-2.4, -0.9, 3.5), (0.75, 1.3, 1.0)), k=0.4)  # dent
    f.sub(K.ell((0.45, 0.25, 5.65), (1.7, 1.7, 0.45)), k=0.2)
    f.add(Disc(K.p((0, 0, 0.35)), K.p((0.03, 0.03, 1.25)), 2.42 * HS, 2.32 * HS, 0.12), k=0.04)  # band
    if not config.FDM:
        for a in np.linspace(0.3, 1.2, 4):  # torn crown, stitched up
            p = K.p((0.3 + 2.25 * math.sin(a), 0.2 - 2.25 * math.cos(a), 4.1))
            f.sub(Cone(p + K.R[:, 2] * 0.4, p - K.R[:, 2] * 0.4, 0.12), k=0.03)
        f.sub(Tube([K.p((0.3 + 2.3 * math.sin(a), 0.2 - 2.3 * math.cos(a), 4.1)) for a in np.linspace(0.1, 1.4, 12)], [0.13] * 12), k=0.03)
    # feather in the band, and the leech climbing the crown
    p = K.p((2.35, 0.3, 0.8))
    Q = spline([p, K.p((2.95, 0.7, 2.2)), K.p((3.0, 1.4, 3.9)), K.p((2.8, 2.3, 5.0))], 5)
    f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.4, 0.85, 1], [fp(0.32, 0.5), 0.55, fp(0.45, 0.55), fp(0.3, 0.48)])), k=0.08)
    Q = []
    for a, z in ((-0.9, 1.7), (-0.45, 2.2), (-0.2, 3.2), (-0.45, 4.2), (-0.15, 4.9)):
        q = f.surface_point(K.p((0.2, 0.1, z)), K.R @ np.array([math.sin(a), -math.cos(a), 0]), t_max=3.5)
        Q.append(q + grad(f, q) * 0.22)
    leech(f, Q[::-1], 0.5, 5)
    CROWN = float(K.p((0.45, -1.8, 5.3))[2] - H)


# ------------------------------------------------------------------ base
def pool(X, Y):
    """Signed distance-like value: below 0 in the pool."""
    a = np.arctan2(Y + 1.6, X + 0.2)
    r = np.sqrt((X + 0.2) ** 2 + (Y + 1.6) ** 2)
    return r - (8.3 + 0.7 * np.sin(2 * a + 0.6) + 0.45 * np.sin(5 * a + 2))


WATER = 0.4
LEG = (-1.3, 1.5)  # where the standing leg enters the water


class Bog(Func):
    def __init__(self, R):
        self.n1, self.n2 = Noise2(3.0, 17), Noise2(0.8, 18)
        super().__init__(self._d, V(-R, -R, -0.6), V(R, R, 2.6))

    def height(self, X, Y):
        p = pool(X, Y)
        bank = WATER + 0.35 + np.clip(p, 0, 3) * 0.32 + 0.25 * self.n1(X, Y) * np.clip(p, 0, 1) + 0.09 * self.n2(X, Y)
        r = np.sqrt((X - LEG[0]) ** 2 + (Y - LEG[1]) ** 2)
        w = WATER + 0.13 * np.cos(2 * math.pi * (r - 1.4) / 1.5) * np.exp(-np.clip(r - 1.4, 0, 9) / 3.2)
        t = np.clip(p / 0.6 + 0.5, 0, 1)
        t = t * t * (3 - 2 * t)
        edge = np.clip((11.45 - np.sqrt(X * X + Y * Y)) / 1.5, 0, 1)  # the bog runs out into the bevel
        return (w * (1 - t) + bank * t) * np.sqrt(edge * (2 - edge)) - 0.1

    def _d(self, X, Y, Z):
        return (Z - H - self.height(X, Y)) * 0.85


def lily(f, x, y, r, a, z=WATER, flower=False, frog=False):
    """Floating pad with a notch, its rim a little raised."""
    c = V(x, y, z + 0.1)
    t = config.fdm_pick(0.3, 0.42)

    def fn(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        q = np.sqrt(dx * dx + dy * dy)
        th = np.arctan2(dy, dx) - math.radians(a)
        th = np.abs((th + math.pi) % (2 * math.pi) - math.pi)
        rib = 0.07 * np.cos(9 * th) * np.clip(q / r, 0, 1) if not config.FDM else 0
        d = smax(q - r, np.abs(dz - 0.22 * (q / r) ** 4 + rib) - t, 0.15)
        return smax(d, -np.maximum(q * np.sin(np.clip(th, 0, 1.5)) - 0.32 * q, -q * np.cos(th)), 0.08) * 0.9
    f.add(Func(fn, c - (r, r, 0.9), c + (r, r, 0.9)), k=0.04)
    if flower:
        p = c + UP * 0.2
        for m, el, l_, w in ((8, 18, 1.35, 0.42), (6, 52, 1.15, 0.38)):
            m = config.fdm_pick(m, 6 if el < 30 else 4)
            for i in range(m):
                b = 2 * math.pi * i / m + el
                d = np.array([math.cos(b) * math.cos(math.radians(el)), math.sin(b) * math.cos(math.radians(el)), math.sin(math.radians(el))])
                f.add(Union([Cone(p + d * 0.2, p + d * l_ * 0.6, 0.32, w), Cone(p + d * l_ * 0.6, p + d * l_ + UP * 0.15, w, config.fdm_pick(0.31, 0.42))], 0.0), k=0.05)
        f.add(Sphere(p + UP * 0.45, 0.45), k=0.05)


def frog(f, x, y, a):
    L = Local(V(x, y, WATER + 0.35), rot_matrix(0, 0, a), 0.8)
    f.add(Union([L.ell((0, 0.4, 0.75), (1.0, 1.45, 0.8), rot_matrix(-24, 0, 0)), L.ell((0, -0.85, 1.25), (0.9, 0.85, 0.6))], 0.3), k=0.05)
    f.sub(Tube([L.p((0.95 * math.sin(b), -0.85 - 0.9 * math.cos(b), 1.12)) for b in np.linspace(-1.4, 1.4, 11)], [0.12] * 11), k=0.04)
    for g in (-1, 1):
        f.add(L.sphere((g * 0.55, -0.75, 1.78), 0.4), k=0.06)
        f.add(L.ell((g * 1.05, 0.95, 0.55), (0.5, 1.1, 0.6), rot_matrix(0, 0, g * 25)), k=0.1)
        f.add(L.cone((g * 1.35, 0.3, 0.2), (g * 1.5, -0.6, 0.1), 0.36, 0.42), k=0.08)
        f.add(Tube([L.p((g * 0.75, -0.6, 0.8)), L.p((g * 1.1, -0.75, 0.4)), L.p((g * 0.95, -1.35, 0.1))], [0.4, 0.36, 0.42]), k=0.08)


def base_props(f):
    fp = config.fdm_pick
    R_top = base_dims(META["diam"])[2]
    bog = Bog(12.5)
    f.add(bog, k=0.0)
    hz = lambda x, y: float(bog.height(np.array(x, float), np.array(y, float)))
    # ring of water drawn up the leg
    f.add(Torus(V(LEG[0], LEG[1], WATER + 0.05), UP, 1.0, 0.35), k=0.15)
    lily(f, -5.4, -4.6, 2.0, 200)
    frog(f, -5.4, -4.6, 25)
    lily(f, 2.2, -8.2, 1.7, 80, flower=True)
    lily(f, -2.0, -8.6, 1.3, 330)
    lily(f, 5.2, 0.6, 1.5, 20)
    # a leech swimming up to the free meal
    leech(f, [V(-3.4 - 0.5 * i, -0.4 - 0.75 * i, WATER + 0.12) + np.array([0.5, -0.3, 0]) * (1 if i % 2 else -1) * 0.8 for i in range(4)], 0.45, 5)
    # second jar on the bank, half pushed into the mud, full
    J = V(6.6, 6.6, hz(6.6, 6.6) + 1.45)
    jar_body(f, J, rot_matrix(-6, 8, 0), 1.55, 1.9, lid=True)
    # reeds and cattails on the far bank
    rng = np.random.default_rng(12)
    for x, y, h, cat in ((-7.6, 6.4, 11.5, 1), (-6.5, 7.6, 9.3, 1), (-8.6, 4.9, 7.6, 0), (-5.3, 8.6, 7.4, 0), (-7.9, 7.2, 5.6, 0), (-9.4, 3.6, 5.2, 0)):
        z0 = hz(x, y)
        l_ = np.array([rng.uniform(-0.5, 0.3), rng.uniform(-0.2, 0.5), 0])
        while np.hypot(*(np.array([x, y]) + l_[:2] * 1.2)) > 11.4:
            l_ *= 0.7
        Q = spline([V(x, y, z0 - 0.4), V(x, y, z0) + l_ * 0.3 + UP * h * 0.5, V(x, y, z0) + l_ * 1.2 + UP * h], 6)
        f.add(Tube(Q, np.linspace(0.62, fp(0.42, 0.56) if cat else fp(0.34, 0.52), len(Q))), k=0.15)
        if cat:
            d = _n(Q[-1] - Q[-3])
            f.add(Cone(Q[-1] - d * 2.7, Q[-1] - d * 1.1, 0.86, 0.82), k=0.05)
    for x, y, d_, l_ in ((-7.2, 7.0, (0.9, 0.2), 6.0), (-7.0, 6.2, (-0.3, -1.0), 5.2), (-5.8, 8.0, (1.0, -0.1), 5.0), (-8.6, 4.2, (0.3, -1.0), 4.6)):
        z0 = hz(x, y)
        d3 = np.array([d_[0], d_[1], 0])
        Q = spline([V(x, y, z0 - 0.3), V(x, y, z0 + l_ * 0.62) + d3 * 0.7, V(x, y, z0 + l_ * 0.85) + d3 * 1.7, V(x, y, z0 + l_ * 0.62) + d3 * 2.7], 6)
        f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.5, 1], [0.6, fp(0.5, 0.6), fp(0.33, 0.52)])), k=0.12)
    # heron's track across the mud, front left
    for x, y, a in ((8.2, 2.6, 150), (9.3, -0.6, 168)):
        for b, l_ in ((-32, 1.15), (0, 1.35), (32, 1.15), (180, 0.7)):
            d = np.array([math.sin(math.radians(a + b)), math.cos(math.radians(a + b)), 0])
            p = V(x, y, 0)
            Q = [p + d * t for t in np.linspace(0, l_, 5)]
            Q = [np.array([q[0], q[1], H + hz(q[0], q[1]) + 0.05]) for q in Q]
            f.sub(Tube(Q, np.linspace(0.3, 0.2, 5)), k=0.08)
    for _ in range(9):  # pebbles on the bank
        a, r = rng.uniform(-0.3, 2.6), rng.uniform(9, 10.6)
        x, y = r * math.cos(a), r * math.sin(a)
        if float(pool(np.array(x), np.array(y))) > 0.8:
            f.add(Ellipsoid(V(x, y, hz(x, y) + 0.05), (0.55, 0.42, 0.35), rot_matrix(0, 0, 90 * a)), k=0.1)


def build():
    R, _, R_top = base_dims(META["diam"])
    h = config.vox(config.fdm_pick(0.135, 0.142))
    lo = V(-R, -R, -0.7)
    f = Field(lo, V(R, R, 34.0), h)
    legs(f)
    coat(f)
    arms(f)
    head(f)
    prize(f)
    jar(f)
    b = Field(lo, V(R, R, 14.5), h)
    base_props(b)
    out = bevel_base(META["diam"])  # the bog covers the whole top
    for g in (b, f):
        if config.FDM:  # round off the thinnest edges and thicken everything a little
            g.d = gaussian_filter(np.clip(g.d, -1.0, 1.0), 0.6) - 0.05
        X, Y, Z = g.grid()
        r = np.sqrt(X ** 2 + Y ** 2)
        rim = r - np.where(Z < H + 1.0, R_top - 0.1, R - 0.1)
        g.d = np.maximum(np.maximum(g.d, (H - 0.6) - np.broadcast_to(Z, g.d.shape)), rim).astype(np.float32)
        g.fill_voids()
        out = out + g.to_manifold()
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Front rim of the hat's crown above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/leech_collector.py",
#  "items": [
#   {"id": "detail:leech_collector", "name": "Leech Collector", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 29.0, "preview": "dnd-minis/previews/detail/leech_collector.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["swamp"],
#     "features": ["bare feet", "bog pool", "frog", "heron track", "leeches", "long hair", "reeds", "rolled trousers", "tail coat", "tall hat", "water lilies"],
#     "gear": ["leech jar", "satchel", "tweezers"],
#     "pose": ["on one leg in the water, pulling a leech off the raised shin"],
#     "race": ["human"],
#     "role": ["leech collector"]}}
#  ]}
# ///

"""Tenjoname, Medium, 25 mm base: the ceiling licker of Japanese folklore (Toriyama Sekien), a tall, gaunt yokai that comes
to cold, empty old houses at night and licks the ceilings, leaving the dark stains found on old boards.

Second detail pass, sculpted from scratch:
- Pose: he has climbed the furniture to get at the wood. On tiptoe on a chest of drawers, the other foot braced flat
  against the corner post, one hand pressed to the beam and the other clawing the air for balance, his back arched
  and his head thrown back.
- Tongue: as broad as his face, grooved and studded, rolling out of the mouth and slapped up the front of the beam, in the
  middle of a wet smear that runs down in drips.
- Body: starved: ribs, spine, hollow belly, knobbed knees and elbows, long fingers and toes. A kilt of shredded strips.
- Head: bulging eyes rolled up at the wood, flared nose, wide lips, big ears, a mane of heavy locks falling behind him.
- Setting: the corner of a deserted house: post, beam and broken ceiling boards on battens, a plank floor with a hole
  rotted in it, a drawer left open with a cloth hanging out, a wrecked paper lamp, a pool of drool, and a rat looking up.
In FDM the fingers, locks and strips are thicker and fewer, and the wood grain, cobweb, tongue studs and the tear in the lamp are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, the viewer is at -Y, x > 0 is to the viewer's right. The figure is built with z = 0 at the
base top and faces F, half-way between the viewer and the post.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Local, Noise2, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.rusalka import _hand, _limb
from detailed.tengu import Sheet
from detailed.yokai_kit import A, arm, cloth, finish, lay, merge, new_field, on, rod

META = {"name": "Tenjoname", "diam": 25.0, "size": "M", "height": 22.2, "color": (150, 128, 112)}
TAGS = {"category": "monster", "race": "tenjoname", "creature_type": "fey", "role": "house yokai",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["tall gaunt body", "enormous tongue", "wild hair", "kilt of shredded strips"],
        "pose": "climbed onto a chest of drawers, head thrown back, licking a ceiling beam"}
HEAD_TOP = None

F = _n(A(0.75, -0.66, 0))  # the way he faces
L = _n(A(0.66, 0.75, 0))   # his left
POST = A(7.0, 3.2)
BEAM_Z = (23.7, 26.1)
BEAM_Y = (2.35, 4.05)
CHEST_TOP = 4.3
TANSU = Local((-3.5, -0.5, 0), rot_matrix(0, 0, 9), 1.0)

PEL = A(-2.3, 0.8, 13.2)
CH = Local((-3.0, 0.8, 17.0), rot_matrix(-20, 0, 48), 1.0)  # local -y is his front
HEAD = Local((-2.75, 0.5, 21.0), rot_matrix(-50, 4, 44), 1.12)
SH_L, EL_L, WR_L = CH.p((1.95, 0.2, 1.7)), A(2.4, 1.2, 19.4), A(5.3, 1.55, 22.5)
SH_R, EL_R, WR_R = CH.p((-1.95, 0.2, 1.7)), A(-7.1, -1.8, 17.4), A(-7.7, -3.3, 20.4)


# ------------------------------------------------------------------ figure
def _foot(f, an, toe, up, s=1.0, curl=0.0):
    """Long bare foot from the ankle along toe, its back toward up; the toes bend down by curl (toe lengths)."""
    pick = config.fdm_pick
    toe, up = _n(toe), _n(up)
    sd = np.cross(toe, up)
    M = np.stack([sd, toe, up], 1)
    c = A(an) - up * 0.75 * s
    f.add(Ellipsoid(c - toe * 0.35 * s, A(0.72, 0.85, 0.65) * s, M), k=0.3)
    f.add(Ellipsoid(c + toe * 1.2 * s + up * 0.12 * s, A(0.72, 1.6, 0.55) * s, M), k=0.4)
    f.add(Ellipsoid(c + toe * 2.35 * s - up * 0.05, A(1.0, 0.65, 0.5) * s, M), k=0.3)
    for i, x in enumerate(pick((-0.78, -0.36, 0.0, 0.36, 0.74), (-0.75, 0.0, 0.75))):
        p = c + toe * (2.6 - 0.12 * abs(x)) * s + sd * x * s - up * 0.1 * s
        q = p + (toe * 0.6 + sd * 0.25 * x) * s + up * 0.12 * s
        e = p + (toe * 1.15 + sd * 0.35 * x) * s - up * curl * s
        f.add(_limb([p, q, e], [pick(0.33, 0.52), pick(0.33, 0.52), pick(0.29, 0.5)], 4), k=0.08)
    if not config.FDM:
        for x in (-0.4, 0.0, 0.4):  # tendons
            f.add(_limb([c + toe * 0.3 * s + up * 0.55 * s + sd * x * 0.5, c + toe * 2.3 * s + up * 0.36 * s + sd * x * 1.4], [0.16, 0.14], 3), k=0.12)
    for q in (-1, 1):
        f.add(Sphere(A(an) + sd * q * 0.5 * s, 0.32 * s), k=0.15)


def _leg(f, hip, kn, an):
    back = _n(np.cross(np.cross(kn - hip, an - kn), an - hip))
    back = back if np.dot(back, (hip + an) / 2 - kn) > 0 else -back
    f.add(_limb([hip, (hip + kn) / 2 - back * 0.1, kn], [1.25, 1.02, 0.72], 7), k=0.4)
    f.add(Ellipsoid(kn - back * 0.2, (0.8, 0.8, 0.9)), k=0.3)
    f.add(_limb([kn, kn * 0.62 + an * 0.38 + back * 0.32, an], [0.72, 0.84, 0.52], 7), k=0.2)
    d = _n(an - kn)
    f.add(_limb([kn - back * 0.5 + d * 0.7, an - back * 0.3 - d * 0.5], [0.33, 0.28], 3), k=0.18)  # shin
    f.add(_limb([hip * 0.6 + kn * 0.4 - back * 0.7, kn - back * 0.55 - d * 0.3], [0.32, 0.26], 3), k=0.2)  # thigh cord


def _body(f):
    pick = config.fdm_pick
    C = CH
    _leg(f, PEL - L * 0.95 - A(0, 0, 0.3), A(-1.9, -1.75, 9.2), A(-4.1, 0.1, 6.0))
    _foot(f, A(-4.1, 0.1, 6.0), F * 0.9 + A(0, 0, -0.3), F * 0.3 + A(0, 0, 0.9), 1.0, -0.1)
    _leg(f, PEL + L * 0.95 - A(0, 0, 0.3), A(2.0, -0.9, 13.4), A(4.75, 2.0, 9.6))
    _foot(f, A(4.75, 2.15, 9.5), A(0.1, 0.05, 1.0), A(-1.0, -0.42, 0.1), 1.0, 0.25)
    f.add(Ellipsoid(PEL, (1.65, 1.5, 1.25)), k=0.4)
    for s in (-1, 1):
        f.add(_limb([PEL + L * s * 0.4 + F * 1.0 + A(0, 0, 0.3), PEL + L * s * 1.45 + F * 0.4 + A(0, 0, 0.9), PEL + L * s * 1.2 - F * 0.6 + A(0, 0, 0.9)], [0.35, 0.42, 0.35], 5), k=0.2)  # hip bones
    f.add(_limb([PEL, A(-2.25, 0.35, 14.9), C.p((0, 0.1, -0.7)), C.p((0, 0.1, 1.6))], [1.2, 1.0, 1.45, 1.2], 8), k=0.35)
    f.add(C.ell((0, 0, 0.35), (1.95, 1.4, 1.95)), k=0.4)
    f.add(_limb([SH_L, C.p((0, 0.35, 1.7)), SH_R], [0.88, 0.95, 0.88], 6), k=0.35)
    neck = HEAD.p((0, 0.8, -0.8))
    f.add(_limb([C.p((0, 0.2, 1.8)), neck], [0.85, 0.78], 4), k=0.3)
    f.add(_limb([C.p((0, -0.55, 2.0)), C.p((0, -0.9, 2.7)), HEAD.p((0, -0.2, -1.5))], [0.3, 0.42, 0.35], 5), k=0.15)  # gullet
    for s in (-1, 1):
        f.add(_limb([C.p((s * 0.3, -1.05, 1.75)), HEAD.p((s * 1.0, 0.4, -0.9))], [0.3, 0.3], 3), k=0.12)
        f.add(_limb([C.p((s * 0.2, -1.2, 1.7)), C.p((s * 1.1, -1.0, 1.95)), C.p((s * 1.9, -0.2, 1.85))], [0.32] * 3, 5), k=0.12)  # collarbones
        f.add(_limb([C.p((s * 0.7, 1.25, 1.6)), C.p((s * 1.15, 1.2, 0.2))], [0.45, 0.3], 4), k=0.2)  # shoulder blades
    for i in range(pick(6, 4)):  # ribs, slanting down to the front
        z = 1.2 - pick(0.52, 0.8) * i
        for s in (-1, 1):
            w = 0.12 + 0.1 * max(0, i - 2)
            P = [on(f, C.p((0, 0, z)), C.R @ A(s * a, -b, e)) for a, b, e in ((w, 1, -0.12), (0.7, 0.75, 0.0), (1.0, 0.0, 0.2), (0.6, -0.8, 0.35))]
            f.add(_limb(P, [pick(0.23, 0.5), pick(0.27, 0.52), pick(0.25, 0.5), 0.2], 7), k=0.1)
    f.sub(_limb([C.p((0, -1.55, 1.2)), C.p((0, -1.6, -0.6))], [0.12, 0.16], 3), k=0.12)
    f.sub(Ellipsoid(A(-2.25, 0.35, 15.0) + F * 1.35, (0.75, 0.75, 0.9)), k=0.4)  # hollow belly
    for i in range(9):  # spine
        z = 14.0 + 0.58 * i
        c = A(np.interp(z, (13.2, 14.9, 17), (-2.3, -2.25, -3.0)), np.interp(z, (13.2, 14.9, 17), (0.8, 0.35, 0.8)), z)
        f.add(Sphere(on(f, c, -F, -0.05, 4.0), 0.34), k=0.12)


def _kilt(f):
    """Rope and shredded strips that swing back from the raised thigh."""
    pick = config.fdm_pick
    n = pick(14, 9)
    for i in range(n):
        a = 2 * math.pi * i / n + 0.2
        o = F * math.cos(a) + L * math.sin(a)
        b = PEL + o * 1.45 + A(0, 0, 0.55)
        front = max(0.0, math.cos(a))
        ln = 3.6 + 0.9 * math.sin(3.1 * i)
        p = b + o * 0.75 + A(0, 0, -0.35 * ln)
        e = b + o * (1.0 + 0.35 * math.sin(2.3 * i)) + A(-0.55, 0.35, 0) * (1.0 - 0.5 * front) + A(0, 0, -ln)
        t = np.cross(o, (0, 0, 1.0)) * pick(0.36, 0.45)
        f.add(cloth([b - t, b + t], [e - t * 0.8, e + t * 0.7], 0.12, 1, pick(0.31, 0.52), 1.0, i, 0.45, o, 6.0), k=0.04)
    for dz in (0.35, 0.85):
        f.add(rod([PEL + (F * math.cos(t) + L * math.sin(t)) * 1.42 + A(0, 0, dz + 0.1 * math.sin(3 * t)) for t in np.linspace(0, 2 * math.pi, 13)], [0.34, 0.34], 4), k=0.05)
    k = PEL + F * 1.75 - L * 0.7 + A(0, 0, 0.55)
    f.add(Sphere(k, 0.62), k=0.08)
    for q in (-0.5, 0.4):
        f.add(rod([k, k + F * 0.6 + L * q + A(0, 0, -0.8), k + F * 0.55 + L * q * 1.8 + A(0, 0, -2.0)], [0.34, 0.32], 5), k=0.06)


MOUTH = (0, -1.5, -0.75)


def _head(f):
    H, pick = HEAD, config.fdm_pick
    ops = []
    ad = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    cut = lambda p, k: ops.append(("sub", p, k))  # noqa: E731
    ad(H.ell((0, 0.35, 0.65), (1.45, 1.75, 1.45)), 0.2)
    ad(H.ell((0, -0.4, -0.45), (1.25, 1.2, 1.25)), 0.4)
    ad(_limb([H.p((-1.1, 0.1, -0.7)), H.p((-1.0, -0.9, -1.55)), H.p((0, -1.45, -1.95)), H.p((1.0, -0.9, -1.55)), H.p((1.1, 0.1, -0.7))], [0.42, 0.42, 0.5, 0.42, 0.42], 6), 0.25)  # jaw
    cut(H.ell((0, -1.5, -0.82), (0.95, 0.95, 0.55)), 0.1)
    for z, y, r in ((-0.3, -1.72, 0.3), (-1.4, -1.68, 0.32)):  # lips
        ad(_limb([H.p((-1.12, -0.85, -0.82)), H.p((-0.6, y + 0.15, z - 0.06)), H.p((0, y, z)), H.p((0.6, y + 0.15, z - 0.06)), H.p((1.12, -0.85, -0.82))], [0.2, r, r, r, 0.2], 8), 0.1)
    for x in pick((-0.72, 0.72), ()):  # upper fangs at the corners
        ad(H.cone((x, -1.42, -0.42), (x * 1.02, -1.5, -0.95), 0.2, 0.13), 0.04)
    for s in (-1, 1):
        ad(_limb([H.p((s * 0.1, -1.4, 1.0)), H.p((s * 0.65, -1.45, 1.3)), H.p((s * 1.25, -0.75, 1.0))], [0.28, 0.33, 0.2], 6), 0.12)  # brows
        cut(H.ell((s * 0.66, -1.42, 0.55), (0.5, 0.4, 0.42)), 0.15)
        ad(H.sphere((s * 0.66, -1.2, 0.56), 0.52), 0.03)  # eyes
        cut(H.sphere((s * 0.62, -1.78, 0.74), pick(0.17, 0.22)), 0.03)  # pupils, rolled up
        ad(_limb([H.p((s * 0.15, -1.45, 0.32)), H.p((s * 0.66, -1.62, 0.1)), H.p((s * 1.2, -1.05, 0.35))], [0.16, 0.2, 0.15], 6), 0.07)  # bags
        ad(_limb([H.p((s * 0.75, -1.3, -0.12)), H.p((s * 1.25, -0.7, 0.0)), H.p((s * 1.4, 0.1, 0.1))], [0.3, 0.32, 0.2], 5), 0.15)  # cheekbones
        cut(H.ell((s * 1.35, -0.55, -0.75), (0.25, 0.5, 0.42)), 0.2)
        ad(H.ell((s * 1.6, 0.35, 0.1), (pick(0.36, 0.52), 0.6, 0.9), rot_matrix(20, 0, s * 30)), 0.12)  # ears
        ad(H.sphere((s * 0.33, -1.82, -0.05), pick(0.26, 0.34)), 0.1)  # nostrils
        if not config.FDM:
            cut(H.ell((s * 1.98, 0.12, 0.15), (0.16, 0.26, 0.45), rot_matrix(20, 0, s * 30)), 0.08)
            cut(H.sphere((s * 0.3, -2.02, -0.2), 0.11), 0.03)
    ad(_limb([H.p((0, -1.45, 0.75)), H.p((0, -1.85, 0.3)), H.p((0, -2.12, 0.02))], [0.22, 0.27, pick(0.38, 0.42)], 5), 0.12)
    if not config.FDM:
        for z in (1.5, 1.8):
            y = -1.75 * math.sqrt(max(1 - ((z - 0.65) / 1.45) ** 2, 0)) + 0.35
            cut(_limb([H.p((-0.7, y + 0.15, z - 0.06)), H.p((0, y, z + 0.05)), H.p((0.7, y + 0.15, z - 0.06))], [0.05, 0.08, 0.05], 5), 0.05)
    f.apply_ops(ops)


def _hair(f, seed):
    """Mane of heavy locks, falling behind the tipped head and flicking up at the ends."""
    pick = config.fdm_pick
    rng = np.random.default_rng(seed)
    n = pick(34, 17)
    for i in range(n):
        t = (i + 0.5) / n
        a = i * 2.39996
        q = math.sqrt(t)
        d = _n(A(math.cos(a) * q, 0.95 - 1.05 * q * q * 0.75, 0.55 + math.sin(a) * q))  # head frame: crown to nape
        if d[1] < 0.05 and abs(d[0]) > 0.75:
            continue
        p = HEAD.p(A(0, 0.35, 0.65) + d * A(1.35, 1.65, 1.35))
        w = HEAD.R @ d
        ln = rng.uniform(2.6, 4.6)
        back = -F * 0.9 + A(-0.15, 0, 0)
        g = A(0, 0, -1.0)
        p1 = p + w * 0.75 + back * 0.3
        p2 = p1 + (w * 0.35 + back * 0.55 + g * 0.45) * ln * 0.45
        p3 = p2 + (back * 0.55 + w * 0.2 + g * 0.6) * ln * 0.4 + rng.normal(0, 0.18, 3)
        p4 = p3 + (back * 0.8 + A(0, 0, 0.35)) * ln * 0.22 + rng.normal(0, 0.12, 3)
        for P in (p2, p3, p4):  # clear of the beam
            P[1] = min(P[1], BEAM_Y[0] + 0.3) if P[2] > BEAM_Z[0] - 1 else P[1]
        f.add(_limb([p - w * 0.3, p1, p2, p3, p4], [pick(0.5, 0.62), pick(0.52, 0.66), pick(0.46, 0.62), pick(0.42, 0.6), pick(0.33, 0.58)], 10), k=0.07)


def _tongue(f):
    pick = config.fdm_pick
    m = HEAD.p((0, -0.5, -0.85))
    fd = HEAD.R @ A(0, -1, 0)
    P = A([m, m + fd * 1.5 - HEAD.R @ A(0, 0, 0.1), m + fd * 2.6 + F * 0.35, A(0.75, -0.35, 23.55), A(1.35, 1.0, 23.5), A(1.45, 1.95, 24.4), A(1.15, 2.05, 25.4), A(0.6, 2.05, 26.3)])
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    s /= s[-1]
    c = PchipInterpolator(s, P)
    dc = c.derivative()
    s0, s1 = HEAD.R @ A(1.0, 0, 0), A(1.0, 0, 0.3)
    W = PchipInterpolator((0, 0.2, 0.45, 0.7, 0.88, 1.0), (0.65, 0.72, 1.05, 1.55, 1.35, 0.2))

    def frame(u):
        T = dc(u)
        T = T / np.linalg.norm(T, axis=-1, keepdims=True)
        q = np.clip(u * 1.3, 0, 1)[..., None]
        S = s0 * (1 - q) + s1 * q
        S = S - T * (S * T).sum(-1, keepdims=True)
        S = S / np.linalg.norm(S, axis=-1, keepdims=True)
        return S, np.cross(S, T)

    def fn(u, v):
        S, N = frame(u)
        x = 2 * v - 1
        x = np.sign(x) * np.abs(x) ** 0.8
        g = -0.3 * np.sin(math.pi * np.clip(u, 0, 1)) * x * x  # trough
        r = c(u) + S * (W(u) * x)[..., None] + N * (g + 0.07 * np.sin(24 * u))[..., None]
        return r[..., 0], r[..., 1], r[..., 2]
    half = pick(0.46, 0.6)
    f.add(Sheet(fn, half, 11.0), k=0.12)

    def pt(u, x, h):
        return A(*[float(np.asarray(e)) for e in fn(np.float64(u), np.float64(0.5 + 0.5 * x))]) + frame(np.float64(u))[1] * h
    for sg in (-1, 1):  # both faces: groove down the middle, studs beside it
        f.sub(_limb([pt(u, 0, sg * (half + 0.02)) for u in np.linspace(0.3, 0.93, 9)], [pick(0.13, 0.18), pick(0.17, 0.2), 0.1], 6), k=0.12)
        if not config.FDM:
            for i, u in enumerate(np.linspace(0.34, 0.9, 13)):
                for x in (-0.5, 0.5) if i % 2 else (-0.72, -0.25, 0.25, 0.72):
                    f.add(Sphere(pt(u, np.sign(x) * abs(x) ** 1.25, sg * (half - 0.0)), 0.14), k=0.06)


def _arms(f):
    arm(f, SH_L, EL_L, WR_L, 0.86)
    arm(f, SH_R, EL_R, WR_R, 0.86)
    f.apply_ops(_hand(WR_L, (0.22, -0.05, 1.0), (0, 1.0, 0.1), (75, 80, 85, 80), 0.22, 1.2, -1))  # against the beam
    f.apply_ops(_hand(WR_R, (-0.12, -0.2, 1.0), (0.75, -0.6, 0.0), (62, 42, 40, 58), 0.45, 1.35, 1))  # clawing the air


# ------------------------------------------------------------------ house
def _grain(seed, axis=0, amp=0.07):
    """Relief of weathered wood: long grain along the axis."""
    nz = Noise2(0.42, seed)
    a = 0.0 if config.FDM else amp

    def fn(X, Y, Z):
        q = [X, Y, Z]
        t = q.pop(axis)
        return a * nz(q[0] * 1.0 + q[1] * 1.3 + 0.12 * np.sin(0.8 * t), t * 0.09) if a else 0.0
    return fn


def _timber(c, e, seed, axis=0, r=0.12, R=None, ends=(0, 0)):
    """Squared timber; ends: depth of the splintering at its low and high end."""
    c, e = A(c), A(e)
    b = Box(c, e, r, R)
    M = np.eye(3) if R is None else np.asarray(R, float)
    g = _grain(seed, axis)
    nz = Noise2(config.fdm_pick(0.55, 1.1), seed + 9)

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        q = [M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3)]
        v = b(X, Y, Z) + g(*q)
        o = [q[i] for i in range(3) if i != axis]
        for s, k in zip((-1, 1), ends):
            if k:
                v = np.maximum(v, (s * q[axis] - e[axis] + k * (0.5 + 0.5 * nz(o[0] + 7, 0.25 * o[1] + 3))) * 0.6)
        return v
    lo, hi = b.bbox()
    return Func(fn, lo - 0.1, hi + 0.1)


def _floor(R, seed):
    """Floor boards with gaps, nail heads and grain; one has rotted through."""
    nz = Noise2(0.5, seed)
    wv = Noise2(3.0, seed + 1)
    pick = config.fdm_pick
    rng = np.random.default_rng(seed)
    lift = rng.uniform(-0.1, 0.12, 12)

    def fn(X, Y, Z):
        X2, Y2 = X[:, :, :1] + 0.0 * Y[:, :, :1], Y[:, :, :1] + 0.0 * X[:, :, :1]
        a = math.radians(9)
        x, y = X2 * math.cos(a) + Y2 * math.sin(a), Y2 * math.cos(a) - X2 * math.sin(a)
        i = np.floor(y / 2.9 + 0.35)
        t = np.abs((y / 2.9 + 0.35) - i - 0.5) * 2.9
        h = 0.35 + lift[(i.astype(int) + 5) % 12] + 0.05 * wv(x, y)
        if not config.FDM:
            h = h + 0.07 * nz(x * 0.09, y + 0.15 * np.sin(0.7 * x + 2 * i))
        h = h - pick(0.45, 0.4) * np.clip(1.35 - np.abs(1.45 - t) / 0.12, 0, 1)
        xe = x - np.where(i.astype(int) % 2 == 0, 3.6, -5.2)  # butt joints
        h = h - 0.35 * np.clip(1.4 - np.abs(xe) / 0.12, 0, 1)
        k = np.hypot((x - 7.2) / 1.9, (y + 4.4) / 1.3) + 0.25 * nz(x * 0.8, y * 0.8)  # rotted hole
        h = np.where(k < 1, -0.5, h)
        q = np.clip((R - 0.2 - np.sqrt(X2 ** 2 + Y2 ** 2)) / 0.7, 0, 1)
        return (Z - h * q) * 0.6
    return Func(fn, (-R, -R, -0.7), (R, R, 1.2))


def _house(g, seed):
    pick = config.fdm_pick
    x0, x1 = -7.2, 9.0
    zc, hz = sum(BEAM_Z) / 2, (BEAM_Z[1] - BEAM_Z[0]) / 2
    yc, hy = sum(BEAM_Y) / 2, (BEAM_Y[1] - BEAM_Y[0]) / 2
    g.add(_timber((POST[0], POST[1], 12.0), (0.85, 0.85, 12.4), seed, 2), k=0.03)
    g.add(_timber((POST[0], POST[1], 0.75), (1.25, 1.2, 0.55), seed + 1, 0), k=0.05)  # sill block
    g.add(_timber(((x0 + x1) / 2, yc, zc), ((x1 - x0) / 2, hy, hz), seed + 2, 0, ends=(1.5, 0)), k=0.03)
    # brace from the post to the beam, on the far side
    a, b = A(POST[0] - 0.4, POST[1] + 0.35, 19.4), A(POST[0] - 4.4, POST[1] + 0.35, 24.1)
    d = _n(b - a)
    g.add(_timber((a + b) / 2, (np.linalg.norm(b - a) / 2, pick(0.5, 0.62), pick(0.5, 0.62)), seed + 3, 0, R=np.stack([d, A(0, 1, 0), np.cross(d, (0, 1.0, 0))], 1)), k=0.04)
    for p in ((POST[0], POST[1] - 0.95, 22.0), (POST[0], POST[1] - 0.95, 25.1)):  # pegs
        g.add(Cone(p, A(p) + A(0, 0.4, 0), 0.34, 0.34), k=0.03)
    # ceiling boards across the beam, snapped off at different lengths, with a batten under them
    zb = BEAM_Z[1] + 0.3
    t = pick(0.43, 0.62)
    for i, (x, ya, yb) in enumerate(((-4.7, 2.0, 7.0), (-2.2, 1.2, 9.2), (0.3, 2.3, 9.9), (2.8, 1.0, 8.2), (5.3, 1.9, 9.6), (7.7, 1.4, 6.9))):
        tilt = (0, 0, -2, 1, 0, 3)[i]
        g.add(_timber((x, (ya + yb) / 2, zb + t - 0.1 + 0.05 * (i % 2)), (1.19, (yb - ya) / 2, t), seed + 10 + i, 1, 0.08, rot_matrix(0, 0, tilt * 0.5), ends=(0.7, 1.2)), k=0.0)
    g.add(_timber((1.0, 6.2, zb - 0.35), (6.6, pick(0.45, 0.65), pick(0.45, 0.65)), seed + 4, 0, 0.06), k=0.03)
    if not config.FDM:
        c = A(POST[0] - 0.75, BEAM_Y[0] + 0.5, BEAM_Z[0] + 0.1)  # cobweb between post and beam
        for a in np.linspace(0, math.pi / 2, 5):
            g.add(rod([c, c + 2.5 * A(-math.cos(a), 0, -math.sin(a))], [0.31, 0.31], 3), k=0.03)
        for r in (1.2, 2.1):
            g.add(rod([c + r * (1 - 0.09 * abs(math.sin(4 * a))) * A(-math.cos(a), 0, -math.sin(a)) for a in np.linspace(0, math.pi / 2, 9)], [0.31, 0.31], 4), k=0.05)
    # wet smear up the beam and the drips under it
    y = BEAM_Y[0]
    for x, z, a, b in ((1.3, 24.9, 2.4, 1.15), (-0.6, 25.1, 1.6, 0.8), (3.2, 25.2, 1.0, 0.7), (-2.6, 24.8, 0.9, 0.6)):
        g.add(Ellipsoid((x, y + 0.05, z), (a, pick(0.2, 0.3), b), rot_matrix(0, -14, 0)), k=0.15)
    for x, ln in ((-1.2, 0.9), (3.4, 0.9), (-2.7, 0.55), (-0.3, 0.4)):
        p = A(x, y + 0.25, BEAM_Z[0] + 0.5)
        g.add(rod([p + A(0, 0.1, 0.7), p + A(0, -0.12, -0.3), p + A(0, 0, -0.5 - ln * 0.7)], [0.33, 0.33, 0.31], 4), k=0.12)
        g.add(Sphere(p + A(0, 0, -0.5 - ln), pick(0.42, 0.58)), k=0.12)


def _tansu(g, seed):
    """Low chest of drawers, one drawer pulled out with a cloth over its edge."""
    pick, T = config.fdm_pick, TANSU
    hx, hy, h = 3.6, 2.1, CHEST_TOP
    g.add(_timber(T.p((0, 0, h / 2)), (hx - 0.15, hy - 0.15, h / 2), seed, 0, 0.1, T.R), k=0.03)
    g.add(_timber(T.p((0, 0, h - pick(0.38, 0.56))), (hx + 0.15, hy + 0.15, pick(0.4, 0.58)), seed + 1, 0, 0.12, T.R), k=0.03)
    g.add(T.box((0, 0, 0.5), (hx, hy, 0.45), 0.1), k=0.03)
    yf = -hy + 0.15
    fronts = ((-1.8, 1.6, 2.95, 0.62), (1.75, 1.6, 2.95, 0.62), (0, 3.35, 1.55, 0.6))
    for i, (x, w, z, q) in enumerate(fronts):
        out = 1.3 if i == 1 else 0.14
        g.add(T.box((x, yf - out / 2, z), (w, out / 2 + 0.2, q), 0.07), k=0.0)
        if i == 1:
            g.sub(T.box((x, yf - out / 2 + 0.12, z + pick(0.5, 0.85)), (w - pick(0.45, 0.62), out / 2 - pick(0.22, 0.2), 0.55), 0.05), k=0.02)
        for px in ((-1.7, 1.7) if i == 2 else (0,)):  # iron pulls
            c = T.p((x + px, yf - out - 0.05, z - 0.05))
            g.add(Cone(c, c + T.R @ A(0, 0.2, 0), pick(0.42, 0.56), pick(0.42, 0.56)), k=0.02)
            if not config.FDM:
                g.add(Torus(c + T.R @ A(0, -0.08, -0.12), T.R @ A(0, 1, 0), 0.34, 0.2), k=0.02)
    if not config.FDM:  # iron corner straps
        for sx in (-1, 1):
            for z in (h - 0.45, 0.6):
                g.add(T.box((sx * (hx - 0.35), -hy - 0.02, z), (0.55, 0.2, 0.36), 0.06), k=0.02)
    a = T.p((1.1, yf - 1.35, 3.65))
    g.add(cloth([a + A(0, 0.55, -0.2), a + A(0.8, 0.6, -0.15), a + A(1.5, 0.75, -0.2)], [a + A(-0.3, -0.45, -2.6), a + A(0.6, -0.55, -3.0), a + A(1.5, -0.25, -2.2)], 0.2, 2, pick(0.36, 0.6), 1.0, 2, 0.5, (0.1, -1, 0.35), 5.0), k=0.08)


def _lamp(g, seed):
    """Paper floor lamp on its side: frame, torn paper, spilt dish."""
    pick = config.fdm_pick
    p = lay(g, -4.6, -7.4, 0)
    K = Local((p[0], p[1], p[2] + 1.15), rot_matrix(0, 88, -28), 1.0)  # local z lies along the floor
    r = pick(0.36, 0.55)
    w, h = 1.15, 1.9
    for sx in (-1, 1):
        for sy in (-1, 1):
            g.add(K.box((sx * w, sy * w, 0), (r, r, h + 0.35), 0.06), k=0.03)
    for z in (-h, 0.1, h):
        for s in (-1, 1):
            g.add(K.box((s * w, 0, z), (r, w, r), 0.06), k=0.03)
            g.add(K.box((0, s * w, z), (w, r, r), 0.06), k=0.03)
    g.add(K.box((0, 0, 0), (w - pick(0.08, 0.2), w - pick(0.1, 0.2), h), 0.05), k=0.0)  # paper
    if not config.FDM:  # torn hole
        g.sub(Func(lambda X, Y, Z: np.sqrt((X - K.p((-w, 0, 0.9))[0]) ** 2 + (Y - K.p((-w, 0, 0.9))[1]) ** 2 + ((Z - K.p((-w, 0, 0.9))[2]) * 1.1) ** 2) - 0.75 - 0.15 * np.sin(5 * np.arctan2(Y - K.p((-w, 0, 0.9))[1], X - K.p((-w, 0, 0.9))[0])),
                   K.p((-w, 0, 0.9)) - 1.1, K.p((-w, 0, 0.9)) + 1.1), k=0.03)
    q = lay(g, -0.9, -9.2, 0.25)
    g.add(Cone(q - A(0, 0, 0.3), q + A(0, 0, 0.15), pick(0.7, 0.85), pick(1.0, 1.1)), k=0.05)
    g.sub(Ellipsoid(q + A(0, 0, 0.95), (pick(0.72, 0.6), pick(0.72, 0.6), pick(0.6, 0.65))), k=0.08)


def _rat(g):
    """Sitting up on its haunches, looking at the tongue."""
    pick = config.fdm_pick
    p = lay(g, 7.4, -0.9, 0)
    K = Local(p, rot_matrix(0, 0, -62), 1.08)  # local -y: the way it looks
    f = g
    f.add(K.ell((0, 0.35, 0.8), (0.9, 1.05, 0.95)), k=0.1)
    f.add(K.ell((0, -0.1, 1.7), (0.68, 0.7, 1.0), rot_matrix(12, 0, 0)), k=0.3)
    f.add(_limb([K.p((0, -0.2, 2.6)), K.p((0, -0.8, 3.0)), K.p((0, -1.35, 3.3))], [0.64, pick(0.5, 0.62), pick(0.34, 0.58)], 5), k=0.2)
    for s in (-1, 1):
        f.add(K.ell((s * 0.5, 0.05, 3.1), (pick(0.4, 0.58), pick(0.33, 0.56), pick(0.42, 0.58))), k=pick(0.05, 0.2))
        f.add(K.ell((s * 0.6, -0.25, 0.45), (0.42, 0.9, 0.45)), k=0.1)
        f.add(_limb([K.p((s * 0.5, -0.45, 1.9)), K.p((s * 0.42, -1.0, 1.65)), K.p((s * 0.25, -1.2, 1.9))], [pick(0.36, 0.6), pick(0.35, 0.6), pick(0.33, 0.58)], 4), k=0.1)
        if not config.FDM:
            f.sub(K.sphere((s * 0.52, -0.3, 3.18), 0.2), k=0.05)
            f.add(K.sphere((s * 0.36, -0.88, 3.28), 0.14), k=0.02)
    f.add(rod([K.p((0, 1.1, 0.4)), K.p((0.7, 2.0, 0.3)), K.p((1.6, 1.9, 0.3)), K.p((2.1, 1.0, 0.25))], [0.45, pick(0.38, 0.6), pick(0.34, 0.58)], 6), k=0.1)


def _litter(g, seed):
    pick = config.fdm_pick
    # pool of drool under the tongue
    for x, y, a, b in ((2.8, -4.6, 1.7, 1.25), (4.2, -5.7, 1.0, 0.75), (1.4, -6.1, 0.75, 0.55)):
        g.add(Ellipsoid((x, y, 0.4), (a, b, 0.36)), k=0.2)
    c = lay(g, 2.8, -4.6, 0)
    g.add(Torus(c, (0, 0, 1), 0.72, 0.16), k=0.06)
    g.add(Sphere(c + A(0, 0, 0.1), 0.24), k=0.08)
    # broken ceiling board, propped on the back of the chest
    a, b = A(-8.4, 3.7, 0.5), A(-1.6, 2.2, 3.9)
    d = _n(b - a)
    g.add(_timber((a + b) / 2, (np.linalg.norm(b - a) / 2, 1.1, pick(0.43, 0.6)), seed, 0, 0.08, np.stack([d, _n(np.cross((0, 0, 1.0), d)), np.cross(d, _n(np.cross((0, 0, 1.0), d)))], 1), (1.8, 1.2)), k=0.04)
    for x, y, t, ln in ((-9.6, -3.6, 65, 1.3), (3.4, -9.0, 20, 1.7), (2.0, 7.6, 15, 1.8), (6.2, 7.0, 70, 1.3), (-2.6, 8.4, -50, 1.5)):  # splinters
        p = lay(g, x, y, 0.0)
        g.add(_timber(p, (ln, pick(0.45, 0.6), pick(0.4, 0.6)), seed + int(t), 0, 0.06, rot_matrix(2, 3, t), (0.5, 0.6)), k=0.04)


def build(seed=6565):
    global HEAD_TOP
    R_top = base_dims(META["diam"])[2]
    f = new_field(META["diam"], 28.2)
    g = new_field(META["diam"], 28.2)
    g.add(_floor(R_top, seed))
    _house(g, seed + 20)
    _tansu(g, seed + 40)
    _litter(g, seed + 60)
    _lamp(g, seed)
    _rat(g)
    _kilt(f)
    _body(f)
    _head(f)
    _hair(f, seed)
    _arms(f)
    _tongue(f)
    merge(f, g, 0.05)
    m = finish(f, META["diam"])
    HEAD_TOP = float(HEAD.p((0, 0.35, 2.1))[2])
    return m


def measure_height(m):
    """Crown of the head above the base top (he stands on the chest; the ceiling is higher)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tenjoname.py",
#  "items": [
#   {"id": "detail:tenjoname", "name": "Tenjoname", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.2, "preview": "dnd-minis/previews/detail/tenjoname.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["enormous tongue", "kilt of shredded strips", "tall gaunt body", "wild hair"],
#     "origin": ["japanese"],
#     "pose": ["climbed onto a chest of drawers, head thrown back, licking a ceiling beam"],
#     "race": ["tenjoname"],
#     "role": ["house yokai"]}}
#  ]}
# ///

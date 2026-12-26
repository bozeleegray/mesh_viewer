"""Town Crier (#1720), Medium NPC, 25 mm base: a stout crier in full voice on his mounting block, the news unrolled to the ground.

He leans back behind his belly, mouth wide open, the right arm swinging a handbell up over the pigeon that had settled on his
notice post. The left fist holds a proclamation by its roller, written side to the crowd; it hangs past the block and curls up on
the cobbles. In front of him the town dog howls along with the bell.

Crier: `Coat` is one distance function in the torso frame, from the collar to the pleated skirts, cut away over the breeches.
`Tricorn` is a rounded triangle with its three flaps turned up round the crown. `Sheet` is a strip of paper swept along a side
view curve.

Townsfolk NPC; the SRD has no town crier, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.ndimage import gaussian_filter

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Sphere, frame, rot_matrix, smax
from detailed.bandit_kit import grip_ops, head_ops
from detailed.biped import grad, strap
from detailed.canine import _n
from detailed.cultist import fold_path
from detailed.folk import Torus
from detailed.human import Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.thunderbird import _feather
from detailed.undead import Tube, spline

META = {"name": "Town Crier", "diam": 25.0, "size": "M", "height": 29.0, "color": (150, 74, 62)}
TAGS = {"category": "npc", "creature_type": "humanoid", "race": "human", "role": "town crier", "armor": "none",
        "weapons": ["staff of office"], "gear": ["handbell", "proclamation", "scroll satchel", "baldric"],
        "features": ["tricorn hat", "open mouth", "wig", "long buttoned coat", "belly", "howling dog", "pigeon", "notice post",
                     "cobbles"],
        "pose": "on a mounting block, shouting, handbell swung high and a proclamation unrolled to the ground"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
CROWN = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


BLOCK = 1.7  # top of the mounting block
T = Local(V(0.3, 1.5, 11.0), rot_matrix(-7, 3, 6))  # torso frame: origin between the hips, leaning back
HEAD_R = rot_matrix(-13, -4, -8)
HEAD_C = T.p((0, -0.75, 12.2))
HS = 1.06
BELL_HAND = V(-7.5, -1.7, 25.2)
BELL_D = _n(np.array([-0.16, -0.42, 0.9]))
ROLL = V(5.3, -4.7, 17.0)  # left fist, on the roller of the proclamation
SN = _n(np.array([0.42, -0.9, 0]))  # the way the written side faces
SW = np.array([-SN[1], SN[0], 0])  # along the roller

# rows: z, half-width x, half-depth y, centre y
COAT = np.array([(-6.2, 4.9, 4.3, 0.9), (-4.0, 4.35, 3.8, 0.5), (-1.8, 3.95, 3.5, -0.2), (0.2, 3.95, 3.8, -0.8), (2.2, 4.05, 4.0, -1.15),
                 (4.0, 3.85, 3.6, -0.9), (6.0, 3.55, 2.8, -0.25), (7.5, 3.2, 2.2, 0.05), (8.7, 2.2, 1.8, 0.1), (9.6, 1.6, 1.55, 0.1)])


def world_to(L, X, Y, Z):
    d = [A - c for A, c in zip((X, Y, Z), L.c)]
    return [L.R[0, i] * d[0] + L.R[1, i] * d[1] + L.R[2, i] * d[2] for i in range(3)]


class Coat(Func):
    """Long coat buttoned over the belly, the pleated skirts cut away in front and slit behind."""

    def __init__(self):
        self.f = [PchipInterpolator(COAT[:, 0], COAT[:, i]) for i in range(1, 4)]
        super().__init__(self._d, T.p((0, 0, 1.6)) - 10.0, T.p((0, 0, 1.6)) + 10.0)

    def _d(self, X, Y, Z):
        x, y, z0 = world_to(T, X, Y, Z)
        z = np.clip(z0, COAT[0, 0], COAT[-1, 0])
        rx, ry, cy = (p(z) for p in self.f)
        yy = y - cy
        th, r = np.arctan2(x, -yy), np.sqrt(x * x + yy * yy)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        low = np.clip((-0.6 - z0) / 5.0, 0, 1)
        side = 0.5 - 0.5 * np.cos(2 * th)  # deepest pleats at the hips
        rc = rc + low * (0.25 + 0.55 * side) * (np.abs(np.sin(7 * th + 0.5)) * 1.3 - 0.75)
        d = smax(0.75 * (r - rc), np.maximum(COAT[0, 0] + 0.25 * np.sin(5 * th) - z0, z0 - COAT[-1, 0]), 0.25)
        slit = 0.3 + 0.52 * np.clip(-0.6 - z0, 0, 9)  # half-width of the opening below the belly
        d = smax(d, -np.maximum(np.maximum(np.abs(x) - slit, y - 0.2), z0 + 0.6) * 0.8, 0.35)
        vent = 0.12 + 0.16 * np.clip(-1.0 - z0, 0, 9)
        return smax(d, -np.maximum(np.maximum(np.abs(x) - vent, 2.6 - y), z0 + 1.0) * 0.8, 0.3)


def on_coat(f, deg, z, t_max=6.5):
    a = math.radians(deg)
    q = f.surface_point(T.p((0, -0.1, z)), T.R @ np.array([math.sin(a), -math.cos(a), 0]), t_max=t_max)
    return q, (None if q is None else grad(f, q))


def on_coat_at(f, x, z):
    """Surface point of the coat's front straight ahead of (x, z) in the torso frame."""
    q = f.surface_point(T.p((x, -0.5, z)), -T.R[:, 1], t_max=6)
    return q, (None if q is None else grad(f, q))


# ------------------------------------------------------------------ legs
LEGS = {-1: (T.p((-1.7, 0.2, -0.2)), V(-2.7, -0.7, 7.1), V(-2.6, 1.9, BLOCK + 1.95), rot_matrix(0, 0, -20)),
        1: (T.p((1.7, 0.0, -0.2)), V(2.5, -1.9, 7.2), V(2.6, -1.0, BLOCK + 1.95), rot_matrix(0, 0, 24))}


def legs(f):
    """Knee breeches, stockings with a garter bow, buckled shoes."""
    for sx, (hip, knee, ankle, R) in LEGS.items():
        L = Local(ankle, R)  # sole at z = -1.95, toe along -y
        th, sh = _n(knee - hip), _n(ankle - knee)
        fr = -_n(_n(hip - knee) + _n(ankle - knee) + np.array([0, 0.3, 0]))
        ln = float(np.linalg.norm(ankle - knee))
        u = _n(np.cross(fr, sh))
        f.add(Union([Cone(hip, knee, 2.05, 1.5), Ellipsoid(knee, (1.45,) * 3), Cone(knee, knee + sh * 0.9, 1.45, 1.35)], 0.5), k=0.4)
        for c, ax, t0, sg, rr in ((knee, th, -0.9, -1, 0.4), (knee, th, -1.9, -1, 0.34), (knee, th, -1.3, 1, 0.34), (knee, sh, 0.25, 1, 0.3)):
            m = _n(fr * sg - ax * ((fr * sg) @ ax))
            aa = np.linspace(-1.35, 1.35, 11)
            fold_path(f, [c + ax * (t0 + 0.25 * a * a) for a in aa], [m * math.cos(a) + u * math.sin(a) for a in aa], rr, rr * 0.6, 0.2, t_max=3.2)
        # stocking with a full calf
        f.add(Union([Cone(knee + sh * 0.6, L.p((0, 0, -0.3)), 1.15, 0.85), Ellipsoid(knee + sh * ln * 0.45 - fr * 0.32, (1.2, 1.2, 1.7), np.stack(frame(sh), 1))], 0.4), k=0.08)
        g = knee + sh * 1.0
        f.add(Disc(g - sh * 0.32, g + sh * 0.32, 1.52, 1.45, 0.2), k=0.06)
        s = _n(u * (1 if u[0] * sx > 0 else -1) + fr * 0.5)
        b = g + s * 1.55
        f.add(Sphere(b, 0.42), k=0.05)
        for e in (1, -1):  # garter ribbon
            f.add(Tube([b, b + sh * 0.95 + np.cross(s, sh) * 0.55 * e], [config.r_feature(0.34), config.r_feature(0.38)]), k=0.08)
        # shoe: heel, low vamp, tongue and buckle
        f.add(Union([L.ell((0, 0.25, -0.95), (0.95, 1.05, 0.85)), L.ell((0, -1.1, -1.1), (1.02, 1.6, 0.78)), L.ell((0, -2.1, -1.2), (0.98, 1.05, 0.62))], 0.35), k=0.08)
        f.add(L.box((0, 0.55, -1.7), (0.85, 0.7, 0.35), 0.15), k=0.05)
        e = config.fdm_pick(0.22, 0.4)
        f.add(Union([Disc(L.p((0, y, -1.95)), L.p((0, y, -1.95 + 2 * e)), q, None, 0.1) for y, q in ((-2.15, 1.08), (-1.5, 1.14), (-0.9, 1.05), (-0.2, 0.95))], 0.15), k=0.05)
        B = L.p((0, -0.95, -0.36))
        f.add(Box(B, (0.72, 0.6, 0.32), 0.12, L.R @ rot_matrix(22, 0, 0)), k=0.05)
        if not config.FDM:
            f.sub(Box(B + L.R @ np.array([0, -0.12, 0.33]), (0.4, 0.3, 0.16), 0.05, L.R @ rot_matrix(22, 0, 0)), k=0.03)


# ------------------------------------------------------------------ coat
def coat(f):
    f.add(Coat(), k=0.2)
    fp = config.fdm_pick
    # lapels and facings: a raised band each side of the buttoned front, edged with braid down to the hem
    for sx in (-1, 1):
        Q = [on_coat_at(f, sx * x, z) for x, z in ((1.0, 7.9), (1.75, 6.6), (1.9, 5.0), (1.7, 3.4), (1.45, 1.8), (1.1, 0.4))]
        Q = [q for q in Q if q[0] is not None]
        f.add(Tube(spline([q + n * 0.02 for q, n in Q], 5), [fp(0.3, 0.42)] * (5 * (len(Q) - 1) + 1)), k=0.08)
        for x, z in ((1.3, 6.6), (1.4, 5.2), (1.25, 3.8), (1.05, 2.4), (0.85, 1.0)):
            q, n = on_coat_at(f, sx * x, z)
            f.add(Ellipsoid(q + n * 0.08, (0.44, 0.44, 0.3), np.stack(frame(n), 1)), k=0.04)
        # frogging between the buttons
        if not config.FDM:
            for z in (6.6, 5.2, 3.8, 2.4, 1.0):
                R_ = [on_coat_at(f, sx * x, z - 0.12 * (1 - x)) for x in (0.1, 0.35, 0.6, 0.85)]
                f.add(Tube([q + n * 0.02 for q, n in R_], [0.2] * 4), k=0.05)
    if not config.FDM:  # the edge where the coat closes
        Q = [on_coat_at(f, 0.0, z)[0] for z in np.linspace(7.6, -0.2, 16)]
        f.sub(Tube(Q, [0.13] * 16), k=0.05)
    # braid round the hem
    for a0, a1 in ((50, 171), (189, 310)):
        Q = [on_coat(f, a, -5.45, 7.5) for a in np.linspace(a0, a1, 26)]
        Q = [q + n * 0.02 for q, n in Q if q is not None]
        f.add(Tube(Q, [fp(0.3, 0.42)] * len(Q)), k=0.08)
    # pocket flaps with buttons
    for deg in (68, 292):
        q, n = on_coat(f, deg, -1.6)
        w = _n(np.cross(T.R[:, 2], n))
        M = np.stack([w, n, np.cross(w, n)], 1)
        f.add(Box(q - n * 0.1, (1.25, 0.42, 0.62), 0.2, M), k=0.05)
        for g in (-0.75, 0.0, 0.75) if not config.FDM else ():
            f.add(Sphere(q + n * 0.3 + w * g - T.R[:, 2] * 0.2, 0.27), k=0.03)
    # two buttons over the back vent, centre-back seam
    for deg in (165, 195):
        q, n = on_coat(f, deg, -0.2)
        f.add(Sphere(q + n * 0.08, 0.42), k=0.04)
    # belt line at the back
    Q = [on_coat(f, a, 0.55) for a in np.linspace(118, 242, 16)]
    f.add(Tube([q for q, n in Q], [fp(0.3, 0.42)] * 16), k=0.08)
    # lace jabot under the chin
    for i, (z, w) in enumerate(((8.7, 0.95), (7.8, 1.15), (6.9, 1.0))):
        q, n = on_coat_at(f, 0, z)
        J = Local(q, T.R)
        f.add(Union([J.ell((g * w * 0.62, -0.15 - 0.12 * (g == 0), -0.12 * abs(g)), (w * 0.5, 0.5, 0.72)) for g in (-1, 0, 1)], 0.1), k=0.06)


def baldric(f):
    """Broad sash from the right shoulder to the left hip, a satchel of rolled news on it; staff of office on the back."""
    front = [(-32, 7.6), (-18, 6.4), (0, 5.0), (20, 3.5), (42, 2.1), (64, 0.9), (84, 0.2)]
    back = [(100, 0.3), (122, 1.4), (145, 3.0), (168, 4.7), (190, 6.2), (208, 7.4), (235, 8.0), (270, 8.3), (300, 8.1), (328, 7.6)]
    P = [on_coat(f, a, z) for a, z in front + back]
    P = [(q + n * 0.12, n) for q, n in P if q is not None]
    strap(f, P, 1.15, config.fdm_pick(0.42, 0.55), k=0.05)
    q, n = on_coat(f, 20, 3.5)  # town badge
    f.add(Ellipsoid(q + n * 0.12, (0.85, 0.85, 0.42), np.stack(frame(n), 1)), k=0.05)
    if not config.FDM:
        f.add(Torus(q + n * 0.42, n, 0.62, 0.14), k=0.03)
        f.add(Sphere(q + n * 0.5, 0.26), k=0.04)
    # satchel at the left hip
    q, n = on_coat(f, 98, -1.3)
    w = _n(np.cross(UP, n))
    M = np.stack([w, n, UP], 1)
    S = Local(q + n * 0.75, M)
    for x, y, r, l_ in ((-0.95, 0.0, 0.6, 2.7), (0.35, 0.15, 0.62, 3.3), (1.25, -0.1, 0.52, 2.4)):
        a, b = S.p((x, y, 0.5)), S.p((x * 1.12, y, l_))
        f.add(Disc(a, b, r, r, 0.1), k=0.05)
        if not config.FDM:  # rolled edge
            f.sub(Torus(b, _n(b - a), r * 0.5, 0.1), k=0.03)
            f.add(Torus(a + (b - a) * 0.72, _n(b - a), r + 0.02, 0.14), k=0.03)
    f.add(S.box((0, 0, 0), (1.95, 0.9, 1.5), 0.45), k=0.08)
    f.add(S.box((0, 0.75, 0.35), (1.8, 0.4, 0.95), 0.3), k=0.05)
    f.add(S.sphere((0, 1.15, -0.35), 0.36), k=0.04)


def staff(f):
    """Staff of office, slung behind: crown over an orb."""
    a, b = T.p((-4.0, 4.4, -5.2)), T.p((4.1, 3.0, 11.0))
    d = _n(b - a)
    r = config.r_haft(0.55)
    f.add(Tube([a, b], [r, r]), k=0.1)
    f.add(Disc(a - d * 0.2, a + d * 0.9, r + 0.22, r + 0.15, 0.1), k=0.05)
    for t in (0.93, 0.8):
        f.add(Torus(a + (b - a) * t, d, r, config.fdm_pick(0.28, 0.42)), k=0.05)
    f.add(Sphere(b + d * 0.7, 1.05), k=0.1)
    c = b + d * 1.6
    u, v, _ = frame(d)
    f.add(Disc(c - d * 0.25, c + d * 0.5, 0.85, 1.0, 0.1), k=0.05)
    m = config.fdm_pick(6, 4)
    for i in range(m):
        o = u * math.cos(2 * math.pi * i / m) + v * math.sin(2 * math.pi * i / m)
        # arches closing over the cap
        f.add(Tube(spline([c + d * 0.2 + o * 0.85, c + d * 1.1 + o * 1.12, c + d * 1.8 + o * 0.65, c + d * 1.95], 4), [config.fdm_pick(0.34, 0.46)] * 13), k=0.06)
    f.add(Ellipsoid(c + d * 0.9, (0.85, 0.85, 1.0), np.stack([u, v, d], 1)), k=0.1)
    f.add(Sphere(c + d * 2.35, 0.48), k=0.06)
    for t in (0.3, 0.42, 0.55, 0.68):  # lies on the coat
        p = a + (b - a) * t
        f.add(Cone(p, p - T.R[:, 1] * 1.7, 0.5, 0.8), k=0.2)


# ------------------------------------------------------------------ arms
def arms(f):
    for sx, hand, pole in ((-1, BELL_HAND, (-0.9, 0.7, -0.4)), (1, ROLL - SN * 0.1, (0.9, 0.5, -0.5))):
        S = T.p((sx * 3.35, 0.15, 7.2))
        E, W = two_bone(S, hand, 4.8, 5.0, pole)
        d, b = _n(hand - E), _n(E - S)
        W = hand - d * 1.2
        inn = _n(_n(S - E) + d)
        f.add(Union([Ellipsoid(S + b * 0.35, (1.65, 1.65, 1.9), np.stack(frame(b), 1)), Cone(S, E, 1.55, 1.25), Sphere(E - inn * 0.1, 1.22),
                     Cone(E, W, 1.25, 1.05)], 0.35), k=0.45)
        u = _n(np.cross(inn, b))
        for c, ax, t0, sg, rr in ((E, b, -0.8, 1, 0.4), (E, d, 0.7, 1, 0.4), (E, b, -1.8, 1, 0.32), (E, b, -2.8, -1, 0.28), (E, b, -1.4, -1, 0.3)):
            m = _n(inn * sg - ax * ((inn * sg) @ ax))
            aa = np.linspace(-1.5, 1.5, 11)
            fold_path(f, [c + ax * (t0 + 0.18 * a * a) for a in aa], [m * math.cos(a) + u * math.sin(a) for a in aa], rr, rr * 0.6, 0.2, t_max=2.6)
        # turned-back cuff with braid and buttons, lace at the wrist
        c0 = hand - d * 3.3
        f.add(Disc(c0, hand - d * 1.55, 1.85, 1.6, 0.2), k=0.05)
        f.add(Torus(c0 + d * 0.15, d, 1.72, config.fdm_pick(0.28, 0.42)), k=0.05)
        o0 = _n(-inn - d * (-inn @ d))
        o1 = np.cross(d, o0)
        for a in (-0.65, 0, 0.65):
            o = o0 * math.cos(a) + o1 * math.sin(a)
            f.add(Sphere(c0 + d * 0.95 + o * 1.74, config.fdm_pick(0.3, 0.42)), k=0.04)
        n_ = config.fdm_pick(11, 7)
        f.add(Union([Ellipsoid(hand - d * 1.3 + (o0 * math.cos(a) + o1 * math.sin(a)) * 1.0, (0.45, 0.45, 0.55), np.stack(frame(d), 1))
                     for a in np.linspace(0, 2 * math.pi, n_, endpoint=False)], 0.1), k=0.06)
        f.add(Cone(W, hand - d * 0.4, 0.8, 0.75), k=0.1)
        if sx < 0:
            f.apply_ops(grip_ops(hand, BELL_D, _n(-d + np.array([-0.3, 0.3, 0])), 0.55, s=1.25))
        else:
            f.apply_ops(grip_ops(hand + SN * 0.1, SW, _n(W - hand + UP * 0.8), 0.6, s=1.25, thumb_end=-1, a1=165.0, nails=False))
        # epaulette: a braided pad with a button
        n = _n(T.R[:, 2] + T.R[:, 0] * sx * 0.25)
        q = f.surface_point(S - b * 0.2, n, t_max=3)
        if q is not None:
            M = np.stack([_n(np.cross(T.R[:, 1], n)), np.cross(n, _n(np.cross(T.R[:, 1], n))), n], 1)
            f.add(Ellipsoid(q - n * 0.05, (1.5, 1.05, 0.42), M), k=0.06)
            f.add(Tube([q + M @ np.array([1.4 * math.cos(a), 0.98 * math.sin(a), 0.02]) for a in np.linspace(0, 2 * math.pi, 25)], [config.fdm_pick(0.26, 0.42)] * 25), k=0.06)
            f.add(Sphere(q + n * 0.35, 0.34), k=0.04)


def bell(f):
    d = BELL_D
    p = BELL_HAND
    f.add(Tube([p - d * 1.9, p - d * 1.2, p + d * 1.6], [0.72, 0.5, 0.55]), k=0.08)
    f.add(Disc(p + d * 1.5, p + d * 2.05, 0.75, 0.95, 0.1), k=0.08)
    t = config.fdm_pick(0.42, 0.62)
    prof = PchipInterpolator([1.8, 2.3, 3.1, 4.3, 5.2, 5.7], [0.7, 1.35, 1.6, 1.8, 2.2, 2.55])
    u, v, _ = frame(d)

    def fn(X, Y, Z):
        dx, dy, dz = X - p[0], Y - p[1], Z - p[2]
        h = dx * d[0] + dy * d[1] + dz * d[2]
        r = np.sqrt(np.maximum(dx * dx + dy * dy + dz * dz - h * h, 0))
        rr = prof(np.clip(h, 1.8, 5.7))
        body = smax((r - rr) * 0.8, np.maximum(1.8 - h, h - 5.7), 0.15)
        inner = smax((r - rr + 2 * t) * 0.8, 3.0 - h, 0.3)
        return smax(body, -inner, 0.12)
    c = p + d * 3.8
    f.add(Func(fn, c - 3.4, c + 3.4), k=0.06)
    f.add(Torus(p + d * 5.35, d, 2.32, config.fdm_pick(0.24, 0.32)), k=0.05)
    if not config.FDM:
        for h in (3.2, 3.5):
            f.add(Torus(p + d * h, d, float(prof(h)) - 0.02, 0.13), k=0.04)
    # clapper, thrown against the lip
    e = p + d * 5.3 + u * 1.05
    f.add(Cone(p + d * 2.7, e, config.r_haft(0.42)), k=0.1)
    f.add(Sphere(e, 0.72), k=0.05)


# ------------------------------------------------------------------ proclamation
W2 = 2.45  # half-width of the sheet
PATH = [(0.55, 17.1), (0.8, 15.5), (1.05, 12.5), (0.75, 9.0), (0.55, 6.0), (0.8, 3.2), (1.3, 1.5), (2.3, 0.6), (3.4, 0.75), (3.85, 1.6), (3.3, 2.3),
        (2.65, 1.95)]


class Sheet(Func):
    def __init__(self, path, half, t):
        self.P = np.array(spline([np.array(q) for q in path], 5))
        self.half, self.t = half, t
        o = np.array([ROLL[0], ROLL[1], H])
        c = [o + SN * s + UP * z + SW * w for s, z in self.P for w in (-half, half)]
        super().__init__(self._d, np.min(c, 0) - t, np.max(c, 0) + t)

    def _d(self, X, Y, Z):
        s = (X - ROLL[0]) * SN[0] + (Y - ROLL[1]) * SN[1]
        w = (X - ROLL[0]) * SW[0] + (Y - ROLL[1]) * SW[1]
        s = s + 0.12 * np.sin(1.3 * w + 0.5 * (Z - H))  # the paper ripples a little
        z = Z - H
        d = None
        for a, b in zip(self.P[:-1], self.P[1:]):
            e = b - a
            q = np.clip(((s - a[0]) * e[0] + (z - a[1]) * e[1]) / (e @ e), 0, 1)
            v = (s - a[0] - q * e[0]) ** 2 + (z - a[1] - q * e[1]) ** 2
            d = v if d is None else np.minimum(d, v)
        return smax(np.sqrt(d) - self.t, np.abs(w) - self.half, 0.15) * 0.95


def scroll(f, seed=4):
    t = config.fdm_pick(0.42, 0.62)
    sh = Sheet(PATH, W2, t)
    f.add(sh, k=0.05)
    # roller with turned knobs
    c = ROLL
    f.add(Disc(c - SW * W2, c + SW * W2, 0.72, 0.72, 0.1), k=0.05)
    for g in (-1, 1):
        f.add(Disc(c + SW * g * (W2 - 0.1), c + SW * g * (W2 + 0.35), 0.95, 0.95, 0.1), k=0.05)
        f.add(Sphere(c + SW * g * (W2 + 0.75), 0.62), k=0.08)
    o = np.array([ROLL[0], ROLL[1], H])
    rng = np.random.default_rng(seed)

    def face(w, z):
        return f.surface_point(o + SN * float(np.interp(z, [p[1] for p in PATH[:7]][::-1], [p[0] for p in PATH[:7]][::-1])) + UP * z + SW * w, SN, t_max=1.6)
    # headline: a heavy ornamental bar and capital, then lines of writing
    if not config.FDM:
        for z, w0, w1, r in ((14.2, -1.5, 1.5, 0.3), (13.4, -1.0, 1.0, 0.2)):
            Q = [face(w, z) for w in np.linspace(w0, w1, 7)]
            f.sub(Tube([q + SN * 0.1 for q in Q], [r] * 7), k=0.04)
        for z in np.arange(12.3, 5.4, -0.62):
            w = -1.9
            while w < 1.75:
                l_ = rng.uniform(0.3, 1.0)
                e = min(w + l_, 1.9)
                a, b = face(w, z), face(e, z)
                if a is not None and b is not None:
                    f.sub(Cone(a + SN * 0.06, b + SN * 0.06, 0.16), k=0.03)
                w = e + 0.36
    # seal on ribbons
    q = face(0.9, 3.9)
    f.add(Ellipsoid(q + SN * 0.1, (0.95, 0.95, 0.5), np.stack(frame(SN), 1)), k=0.05)
    if not config.FDM:
        f.sub(Torus(q + SN * 0.6, SN, 0.5, 0.13), k=0.04)
    for g in (-0.45, 0.45):
        a = face(0.9 + g * 1.5, 2.5)
        f.add(Tube([q + SW * g * 0.6, a], [config.r_feature(0.33), config.r_feature(0.36)]), k=0.06)


# ------------------------------------------------------------------ head
class Tricorn(Func):
    """Hat brim in the frame L: a rounded triangle, point to the front, its flaps turned up all round."""

    def __init__(self, L):
        self.L = L
        c = L.p((0, 0, 1.0))
        super().__init__(self._d, c - 6.2, c + 6.2)

    def _d(self, X, Y, Z):
        x, y, z = world_to(self.L, X, Y, Z)
        x, y, z = x / self.L.s, y / self.L.s, z / self.L.s
        th, r = np.arctan2(x, -y), np.sqrt(x * x + y * y)
        ph = np.mod(th, 2 * math.pi / 3) - math.pi / 3  # 0 in the middle of a flap
        zc = np.clip(z, 0, 2.5)
        P = -smax(-2.75 / np.cos(ph), np.full_like(ph, -4.35), 0.5) + 0.2 * zc
        top = 2.2 - 0.75 * (np.abs(ph) / (math.pi / 3)) ** 2
        t = config.fdm_pick(0.72, 1.05)
        d = smax((r - P) * 0.8, np.maximum(-0.1 - z, z - top), 0.22)
        return smax(d, -smax((r - P + t) * 0.8, 0.55 - z, 0.25), 0.15) * self.L.s

    def edge(self, th):
        ph = th % (2 * math.pi / 3) - math.pi / 3
        top = 2.2 - 0.75 * (abs(ph) / (math.pi / 3)) ** 2
        P = -float(smax(np.array(-2.75 / math.cos(ph)), np.array(-4.35), 0.5)) + 0.2 * top
        r = P - config.fdm_pick(0.36, 0.52)
        return self.L.p((r * math.sin(th), -r * math.cos(th), top - 0.08))


def head(f):
    global CROWN
    L = Local(HEAD_C, HEAD_R, HS)
    fp, rf = config.fdm_pick, config.r_feature
    f.add(Cone(T.p((0, 0.1, 8.4)), L.p((0, 0.3, -1.2)), 1.6, 1.5), k=0.4)
    body, det, _ = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="none", jaw=1.12, age=1.0, ears=False)
    # full cheeks, dropped jaw and double chin
    body += [("add", L.ell((0, -1.35, -2.5), (0.95, 0.85, 0.6)), 0.4), ("add", L.ell((0, -0.6, -2.45), (1.45, 1.2, 0.75)), 0.4)]
    for sx in (-1, 1):
        body.append(("add", L.ell((sx * 1.15, -1.45, -1.05), (0.72, 0.72, 0.85)), 0.3))
    f.apply_ops(body + det)
    f.add(L.ell((0, -2.72, -0.72), (0.4, 0.36, 0.34)), k=0.12)
    # the shout
    lip = [L.p((0.9 * math.sin(a), -2.02 - 0.12 * math.cos(a), -1.88 + 0.92 * math.cos(a))) for a in np.linspace(0, 2 * math.pi, 21)]
    f.add(Tube(lip, [fp(0.27, 0.42)] * 21), k=0.12)
    f.sub(L.ell((0, -2.1, -1.88), (0.76, 1.15, 0.8)), k=0.06)
    f.add(L.ell((0, -1.45, -2.45), (0.5, 0.7, 0.28)), k=0.05)  # tongue
    if not config.FDM:
        f.add(L.box((0, -1.95, -1.2), (0.5, 0.16, 0.16), 0.05), k=0.03)  # upper teeth
    for sx in (-1, 1):
        Q = spline([L.p((sx * 0.22, -2.28, 0.45)), L.p((sx * 0.75, -2.25, 0.78)), L.p((sx * 1.4, -1.78, 0.5))], 4)
        f.add(Tube(Q, np.linspace(rf(0.26), rf(0.3), len(Q))), k=0.07)
        if not config.FDM:
            f.sub(L.sphere((sx * 0.62, -2.3, 0.02), 0.13), k=0.03)
        # wig: rows of side curls, each a horizontal roll with a hollow end
        for z, y, r in ((0.35, 0.05, 0.62), (-0.75, 0.15, 0.66), (-1.9, 0.35, 0.6)):
            a, b = L.p((sx * 1.95, y - 0.85, z)), L.p((sx * 1.9, y + 1.35, z))
            f.add(Disc(a, b, r * HS, r * HS, 0.2), k=0.06)
            if not config.FDM:
                f.sub(Sphere(a, 0.3), k=0.06)
                e = _n(b - a)
                for t in (0.55, 1.1, 1.65):
                    f.sub(Torus(a + e * t, _n(e + UP * 0.25), r * HS + 0.07, 0.13), k=0.04)
    f.add(L.ell((0, 0.55, 0.1), (2.05, 2.15, 2.15)), k=0.1)
    f.add(L.ell((0, 1.6, -1.0), (1.6, 1.0, 1.5)), k=0.2)
    # queue with a bow
    Q = spline([L.p((0, 2.3, -1.3)), L.p((0, 3.0, -2.3)), L.p((0.1, 2.9, -3.7)), L.p((0.25, 3.1, -5.0))], 5)
    f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.3, 0.7, 1], [0.75, 0.62, 0.72, 0.42])), k=0.1)
    for g in (-1, 1):
        f.add(FlatBow(L.p((0, 3.05, -1.95)), L.R[:, 0] * g, L.R[:, 1]), k=0.06)
    f.add(L.sphere((0, 3.25, -1.95), 0.45), k=0.05)
    # tricorn, pushed back a little
    K = Local(L.p((0, 0.25, 1.05)), HEAD_R @ rot_matrix(-6, 3, 0), HS)
    hat = Tricorn(K)
    f.add(K.ell((0, 0, 0.6), (2.2, 2.3, 2.35)), k=0.1)
    f.add(hat, k=0.05)
    f.add(Tube([hat.edge(a) for a in np.linspace(0, 2 * math.pi, 73)], [fp(0.38, 0.55)] * 73), k=0.05)  # braid on the edge
    # cockade and plume on the left flap
    c = K.p((2.75 * math.sin(1.05) + 0.4, -2.75 * math.cos(1.05) - 0.25, 1.15))
    n = _n(K.R @ np.array([math.sin(1.05), -math.cos(1.05), 0.1]))
    f.add(Ellipsoid(c, (0.95, 0.95, 0.5), np.stack(frame(n), 1)), k=0.05)
    f.add(Sphere(c + n * 0.45, 0.4), k=0.04)
    if not config.FDM:
        u, v, _ = frame(n)
        for a in np.linspace(0, 2 * math.pi, 10, endpoint=False):
            o = u * math.cos(a) + v * math.sin(a)
            f.sub(Cone(c + n * 0.5 + o * 0.5, c + n * 0.4 + o * 1.1, 0.12), k=0.03)
    CROWN = float(K.p((0, 0, 2.95))[2] - H)


def FlatBow(c, side, back):
    return Union([Cone(c + back * 0.15, c + side * 0.95 + UP * 0.35 + back * 0.2, 0.35, 0.5), Cone(c + back * 0.15, c + side * 0.9 - UP * 0.45 + back * 0.2, 0.35, 0.45),
                  Cone(c + back * 0.2, c + side * 0.5 - UP * 1.7 + back * 0.35, 0.33, 0.38)], 0.08)


# ------------------------------------------------------------------ base
def block(f):
    """Two-stone mounting block with worn, chipped edges and an iron ring."""
    R = rot_matrix(0, 0, 6)
    B = Local(V(0.1, 0.9, 0), R)
    f.add(B.box((0, 0, BLOCK / 2 - 0.4), (5.1, 4.6, BLOCK / 2 + 0.4), 0.35), k=0.05)
    f.sub(Tube([B.p((-0.9, y, BLOCK + 0.05)) for y in (-5, 5)], [0.2, 0.2]), k=0.08)
    f.sub(Tube([B.p((-0.9, -4.62, z)) for z in (-0.2, BLOCK)], [0.2, 0.2]), k=0.08)
    rng = np.random.default_rng(3)
    for _ in range(16):  # chips along the edges
        a = rng.uniform(-1, 1)
        x, y = ((a * 5, rng.choice((-4.7, 4.7))) if rng.random() < 0.55 else (rng.choice((-5.2, 5.2)), a * 4.5))
        f.sub(Ellipsoid(B.p((x, y, BLOCK + 0.05)), rng.uniform(0.3, 0.75, 3), rot_matrix(*rng.uniform(0, 90, 3))), k=0.08)
    c = B.p((-2.6, -4.65, 1.1))
    f.add(Sphere(c, 0.45), k=0.06)


POST = np.array([-7.7, 5.9])


def post(f):
    """Notice post: squared timber, little gabled cap, nailed papers curling at the corners."""
    R = rot_matrix(0, 0, -28)
    P = Local(V(*POST, 0), R)
    f.add(P.box((0, 0, 6.6), (1.0, 1.0, 7.0), 0.18), k=0.1)
    f.add(P.box((0, -0.35, 9.3), (2.7, 0.75, 2.5), 0.15), k=0.05)  # board
    if not config.FDM:
        for z in (8.1, 9.7):
            f.sub(Cone(P.p((-2.7, -1.12, z)), P.p((2.7, -1.12, z)), 0.13), k=0.04)
            f.sub(Cone(P.p((-2.7, 0.42, z)), P.p((2.7, 0.42, z)), 0.13), k=0.04)
        for x in (-0.4, 0.35):
            f.sub(Tube([P.p((x + 0.15 * math.sin(z), -1.02, z)) for z in np.linspace(0.3, 6.4, 14)], [0.13] * 14), k=0.04)
            f.sub(Tube([P.p((x + 0.15 * math.sin(z + 1), 1.02, z)) for z in np.linspace(0.3, 13, 24)], [0.13] * 24), k=0.04)
    f.add(P.box((0, -0.1, 13.4), (1.5, 1.45, 0.4), 0.15), k=0.05)
    for i, (x, z, w, h, a) in enumerate(((-1.2, 9.7, 1.0, 1.4, 6), (1.15, 9.9, 1.05, 1.1, -7), (0.9, 7.8, 0.95, 0.95, 5))):
        Q = Local(P.p((x, -1.15 - 0.04 * i, z)), R @ rot_matrix(0, a, 0))
        f.add(Q.box((0, 0, 0), (w, 0.28, h), 0.08), k=0.03)
        f.add(Q.cone((-w * 0.6, -0.12, -h), (w * 0.9, -0.3, -h * 0.98), 0.24, 0.36), k=0.1)  # curled lower edge
        f.add(Q.sphere((0, -0.3, h - 0.35), 0.27), k=0.03)
        if not config.FDM:
            for j in range(4):
                zz = h - 0.85 - 0.36 * j
                if zz > -h + 0.4:
                    f.sub(Q.cone((-w * 0.7, -0.33, zz), (w * (0.7 - 0.35 * (j % 2)), -0.33, zz), 0.11), k=0.02)
    pigeon(f, Local(P.p((0, -0.1, 13.75)), rot_matrix(0, 0, 38)))


def pigeon(f, L):
    """Startled off its perch: crouched, neck stretched at the bell, wings half up."""
    fp = config.fdm_pick
    f.add(Union([L.ell((0, 0.2, 1.75), (1.15, 1.75, 1.15), rot_matrix(-22, 0, 0)), L.cone((0, -0.8, 2.3), (0, -1.55, 3.6), 0.85, 0.62),
                 L.cone((0, 1.2, 1.4), (0, 2.3, 1.1), 0.8, 0.5)], 0.4), k=0.0)
    f.add(L.ell((0, -1.75, 3.95), (0.68, 0.78, 0.68)), k=0.12)
    f.add(L.cone((0, -2.3, 3.95), (0, -2.95, 3.75), 0.34, fp(0.26, 0.45)), k=0.08)
    for g in (-1, 1):
        f.add(L.sphere((g * 0.52, -2.05, 4.08), 0.24), k=0.02)
        f.add(L.cone((g * 0.5, 0.0, 1.0), (g * 0.55, -0.1, -0.1), 0.5, 0.45), k=0.1)
        for a in (-35, 0, 35):
            q = rot_matrix(0, 0, a) @ np.array([0, -0.85, 0])
            f.add(L.cone((g * 0.55, -0.1, 0.05), (g * 0.55 + q[0], -0.1 + q[1], 0.0), fp(0.3, 0.42)), k=0.06)
        # wing: arm, then primaries fanned back and up
        S, E = np.array([g * 0.85, -0.5, 2.3]), np.array([g * 2.1, -0.3, 3.7])
        f.add(Tube([L.p(S), L.p(E)], [0.75, 0.5]), k=0.2)
        N = L.R @ _n(np.array([g * 0.85, -0.25, -0.35]))
        n_ = fp(9, 6)
        for i in range(n_):
            t = i / (n_ - 1)
            p = S + (E - S) * min(t * 1.4, 1.0)
            d = _n(np.array([g * (0.12 + 0.35 * t), 1.0 - 0.75 * t, 0.05 + 0.95 * t]))
            f.add(_feather(L.p(p), L.R @ d, N, 2.7 + 0.8 * t, 0.55, fp(0.36, 0.62), barbs=fp(0.06, 0), point=5), k=0.05)
        for i in range(5):
            t = i / 4
            f.add(_feather(L.p(S + (E - S) * t) + N * 0.25, L.R @ _n(np.array([g * 0.2, 1.0 - 0.6 * t, 0.1 + 0.8 * t])), N, 1.5, 0.45, fp(0.3, 0.5)), k=0.05)
    for j in (-2, 2, -1, 1, 0):
        a = math.radians(14 * j)
        f.add(_feather(L.p((0.15 * j, 1.9, 1.25)), L.R @ np.array([math.sin(a), math.cos(a), -0.12]), L.R[:, 2], 2.3, 0.5, fp(0.36, 0.6), point=7), k=0.05)


def dog(f):
    """A little hound, sitting, muzzle to the sky."""
    L = Local(V(-5.6, -6.6, 0.1), rot_matrix(0, 0, 14), 0.95)
    fp = config.fdm_pick
    f.add(Union([L.ell((0, 1.5, 1.45), (1.55, 1.55, 1.5)), L.cone((0, 1.1, 1.9), (0, -0.35, 4.0), 1.4, 1.2)], 0.5), k=0.1)
    for g in (-1, 1):
        f.add(L.ell((g * 1.25, 0.95, 1.2), (0.72, 1.35, 1.2), rot_matrix(12, 0, 0)), k=0.12)  # haunch
        f.add(L.ell((g * 1.45, -0.5, 0.3), (0.52, 1.0, 0.42)), k=0.12)  # hind foot
        f.add(Union([L.cone((g * 0.72, -0.7, 3.4), (g * 0.68, -1.1, 1.8), 0.72, 0.52), L.cone((g * 0.68, -1.1, 1.8), (g * 0.68, -1.15, 0.4), 0.52, 0.5),
                     L.ell((g * 0.68, -1.45, 0.28), (0.52, 0.72, 0.38))], 0.2), k=0.12)
        if not config.FDM:
            for x in (-0.17, 0.17):
                f.sub(L.cone((g * 0.68 + x, -2.2, 0.35), (g * 0.68 + x, -1.75, 0.55), 0.09), k=0.03)
                f.sub(L.cone((g * 1.45 + x, -1.5, 0.35), (g * 1.45 + x, -1.1, 0.6), 0.09), k=0.03)
    f.add(L.cone((0, -0.4, 4.1), (0, -0.55, 5.4), 1.05, 0.88), k=0.3)
    f.add(Torus(L.p((0, -0.5, 4.75)), L.R @ _n(np.array([0, -0.15, 1])), 0.93, fp(0.3, 0.42)), k=0.05)
    f.add(L.sphere((0, -1.5, 4.45), 0.4), k=0.05)
    K = Local(L.p((0, -0.6, 6.15)), L.R @ rot_matrix(-58, 0, 0), 0.95)  # head: muzzle along its -y
    f.add(Union([K.ell((0, 0, 0), (1.08, 1.2, 1.0)), K.cone((0, -0.8, -0.05), (0, -2.35, 0.0), 0.68, 0.52)], 0.35), k=0.15)
    f.add(K.cone((0, -0.6, -0.65), (0, -1.75, -1.35), 0.5, fp(0.34, 0.48)), k=0.1)
    f.sub(K.cone((0, -1.2, -0.62), (0, -2.5, -0.95), 0.18, 0.32), k=0.06)
    f.add(K.sphere((0, -2.75, 0.2), 0.36), k=0.04)
    for g in (-1, 1):
        f.add(K.ell((g * 1.08, 0.45, -0.25), (0.35, 0.65, 1.15), rot_matrix(48, 0, 0)), k=0.08)  # ears fall back
        if not config.FDM:  # eyes shut
            f.sub(Tube([K.p((g * 0.35, -0.98, 0.62)), K.p((g * 0.62, -0.88, 0.62)), K.p((g * 0.8, -0.62, 0.55))], [0.11] * 3), k=0.03)
    Q = spline([L.p((0, 2.7, 0.7)), L.p((0.9, 3.5, 0.45)), L.p((2.1, 3.3, 0.45))], 5)
    f.add(Tube(Q, np.linspace(0.55, fp(0.38, 0.5), 11)), k=0.12)


def litter(f):
    """A trampled broadsheet and loose cobbles at the back."""
    Q = Local(V(6.6, 6.6, 0.42), rot_matrix(3, -4, 35))
    f.add(Q.box((0, 0, -0.15), (1.9, 1.4, 0.4), 0.1), k=0.05)
    f.add(Q.cone((-1.9, 1.3, 0.35), (1.5, 1.35, 0.3), 0.36, 0.42), k=0.1)
    if not config.FDM:
        for j in range(4):
            f.sub(Q.cone((-1.5, 0.6 - 0.45 * j, 0.3), (1.4 - 0.5 * (j % 2), 0.6 - 0.45 * j, 0.3), 0.12), k=0.03)


def build(seed=1720):
    R, _, R_top = base_dims(META["diam"])
    h = config.vox(config.fdm_pick(0.137, 0.142))
    lo = V(-R, -R, -0.7)
    f = Field(lo, V(R, R, 34.0), h)
    legs(f)
    coat(f)
    baldric(f)
    staff(f)
    arms(f)
    head(f)
    bell(f)
    s = Field(V(0, -R, -0.7), V(R, 0, 20.0), h)
    scroll(s)
    b = Field(lo, V(R, R, 21.5), h)
    block(b)
    post(b)
    dog(b)
    litter(b)
    base, _ = textured_base(META["diam"], "cobblestone", seed=seed)
    out = base
    for g in (b, s, f):
        if config.FDM:  # round off the thinnest edges and thicken everything a little
            g.d = gaussian_filter(np.clip(g.d, -1.0, 1.0), 0.6) - 0.05
        X, Y, Z = g.grid()
        rim = np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 1.0, R_top - 0.1, R - 0.1)
        g.d = np.maximum(np.maximum(g.d, (H - 0.6) - np.broadcast_to(Z, g.d.shape)), rim).astype(np.float32)
        g.fill_voids()
        out = out + g.to_manifold()
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the hat above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/town_crier.py",
#  "items": [
#   {"id": "detail:town_crier", "name": "Town Crier", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 29.0, "preview": "dnd-minis/previews/detail/town_crier.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["belly", "cobbles", "howling dog", "long buttoned coat", "notice post", "open mouth", "pigeon", "tricorn hat", "wig"],
#     "gear": ["baldric", "handbell", "proclamation", "scroll satchel"],
#     "pose": ["on a mounting block, shouting, handbell swung high and a proclamation unrolled to the ground"],
#     "race": ["human"],
#     "role": ["town crier"],
#     "weapons": ["staff of office"]}}
#  ]}
# ///

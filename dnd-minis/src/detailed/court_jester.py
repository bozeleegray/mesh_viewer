"""Court Jester (#1725), Small NPC, 25 mm base: a halfling woman balanced on one toe on a striped ball, the other leg
kicked out, arms wide, a marotte with the king's face thrust at the audience.

She stands on her right toe with the hips over the ball; the trunk leans to her right against the kicked left leg.
Right hand: the marotte, a stick with a small crowned, bearded head. Left hand: palm up under a juggling ball.

Costume (`Tunic`): an elliptical profile swept up a leaning centre line, lozenge checks in relief, a dagged skirt; a
dagged collar with a bell on every point (`collar`), puffed sleeves, one stocking hooped and one lozenged,
curl-toed shoes with bells, and a cap whose three horns swing with the kick.

Base (playhouse stage): planks with nail heads, the ball, the king's crown lying on its side, scattered playing cards,
a dropped juggling ball.

Townsfolk NPC; the SRD has no jester, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Local, Noise2, Sphere, field_from_ops, rot_matrix, smax
from detailed.bandit_kit import grip_ops, head_ops, open_hand_ops
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import Union, two_bone
from detailed.undead import Tube, spline

META = {"name": "Court Jester", "diam": 25.0, "size": "S", "height": 28.2, "color": (150, 74, 84)}
TAGS = {"category": "npc", "race": "halfling", "creature_type": "humanoid", "role": "court jester",
        "weapons": ["none"], "gear": ["marotte", "juggling balls", "playing cards"], "armor": "none",
        "features": ["pointed ears", "cap and bells", "motley", "dagged collar", "curl-toed shoes", "striped ball", "fallen crown"],
        "pose": "balanced on one toe on a ball, arms wide"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
FLOOR = 0.4  # plank tops above the base top
CROWN = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


BALL_C, BALL_R = V(-0.6, 0.4, 3.3), 3.2
HEAD_C = V(-1.25, -0.75, 23.0)
HEAD_R = rot_matrix(-4, -9, 10)
HS = 1.06
# rows: z, half-width x, half-depth y, centre x, centre y
TUNIC = np.array([(12.6, 3.25, 2.95, 0.25, 0.35), (14.2, 2.75, 2.4, 0.15, 0.3), (15.9, 2.0, 1.75, -0.05, 0.25), (17.7, 2.4, 2.05, -0.35, 0.05),
                  (19.2, 2.5, 1.95, -0.65, 0.0), (20.3, 1.8, 1.55, -0.85, -0.1), (21.3, 1.0, 1.0, -0.95, -0.25)])


def axis_at(z):
    return V(np.interp(z, TUNIC[:, 0], TUNIC[:, 3]), np.interp(z, TUNIC[:, 0], TUNIC[:, 4]), z)


def lozenge(p, q):
    """Harlequin check: +1 on alternate lozenges, -1 between; p and q count lozenges across and along."""
    return np.clip(5 * np.sin(math.pi * (p + q)) * np.sin(math.pi * (p - q)), -1, 1)


def tri(t):
    """Triangle wave, 0 at whole numbers and 1 half way."""
    return 1 - 2 * np.abs(t - np.floor(t) - 0.5)


class Tunic(Func):
    def __init__(self):
        self.f = [PchipInterpolator(TUNIC[:, 0], TUNIC[:, i]) for i in range(1, 5)]
        super().__init__(self._d, V(-4.4, -4.2, 11.0), V(5.0, 4.6, 21.8))

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = np.clip(Z - H, TUNIC[0, 0], TUNIC[-1, 0])
        rx, ry, cx, cy = (p(z) for p in self.f)
        x, y = X - cx, Y - cy
        th, r = np.arctan2(x, -y), np.sqrt(x * x + y * y)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        low = np.clip((15.6 - z) / 2.8, 0, 1)
        rc = rc + 0.3 * low * np.cos(9 * th)  # one fluted fold to each point of the hem
        rc = rc + 0.11 * lozenge(th * 7 / (2 * math.pi), (z - 15.9) / 2.5) * np.clip((r - 0.8) / 0.4, 0, 1)
        zb = 13.9 - config.fdm_pick(1.5, 1.0) * np.minimum(tri(th * 9 / (2 * math.pi) + 0.5), 0.8)
        zb = zb + 0.6 * np.exp(-((th - 1.5) / 0.6) ** 2)  # lifted by the kicking thigh
        return smax(0.85 * (r - rc), np.maximum(0.6 * (zb + H - Z), Z - H - TUNIC[-1, 0]), 0.3)


def bell_ops(c, d, r=0.6):
    """Round bell hanging along d: a waist band and, on resin, a slot with a round hole at each end."""
    c, d = np.asarray(c, float), _n(d)
    r = max(r, config.fdm_pick(0.0, 0.62))
    ops = [("add", Sphere(c, r), config.fdm_pick(0.06, 0.2))]
    if not config.FDM or r > 0.65:
        ops.append(("add", Torus(c, d, r * 0.96, config.fdm_pick(0.13, 0.17)), 0.04))
    if not config.FDM and r > 0.52:
        side = _n(np.cross(d, (0.31, -0.9, 0.2)))
        tip = c + d * r
        ops += [("sub", Cone(tip - side * r * 0.6 - d * 0.2 * r, tip + side * r * 0.6 - d * 0.2 * r, 0.1), 0.03)]
    return ops


# ------------------------------------------------------------------ legs
def shoe_ops(ankle, toe, up):
    """Soft shoe from the ankle to the ball of the foot at `toe`, its point curling over toward `up`, with a bell."""
    d, up = _n(toe - ankle), _n(up)
    heel = ankle - up * 0.35 - d * 0.55
    ops = [("add", Union([Cone(ankle, toe, 0.95, 0.85), Cone(heel, toe, 0.75, 0.8)], 0.4), 0.15)]
    fwd = _n(np.cross(np.cross(up, d), up)) if abs(up @ d) < 0.99 else d
    Q = spline([toe, toe + fwd * 1.25 + up * 0.1, toe + fwd * 2.0 + up * 0.85, toe + fwd * 1.75 + up * 1.75, toe + fwd * 1.05 + up * 1.85], 6)
    ops.append(("add", Tube(Q, np.linspace(0.78, config.fdm_pick(0.34, 0.54), len(Q))), 0.2))
    return ops + bell_ops(Q[-1] - fwd * 0.45 - up * 0.1, -fwd, 0.55)


def legs(f):
    # standing leg: up on the toe, hooped stocking
    hip, knee, ankle, toe = V(-0.75, 0.3, 14.0), V(-1.05, -0.95, 10.9), V(-0.75, 0.85, 8.3), V(-0.6, -0.05, 6.95)
    hoop = lambda X, Y, Z: -0.1 * np.clip(3 * np.sin((Z - H) * 2 * math.pi / 1.35), -1, 1)  # noqa: E731
    leg = Union([Cone(hip, knee, 1.55, 1.12), Cone(knee, ankle, 1.05, 0.82), Ellipsoid(knee * 0.6 + ankle * 0.4 + V(0, 0.45, -H), (1.05, 1.0, 1.45))], 0.4)
    f.add(Displace(leg, hoop, 0.1), k=0.1)
    f.apply_ops(shoe_ops(ankle, toe, (0.0, -0.35, 1.0)))
    f.add(Cone(toe, toe - UP * 0.75, 0.85, 1.0), k=0.25)  # the toe pressed into the ball
    f.add(Torus(ankle + UP * 0.45, _n(knee - ankle), 0.9, config.fdm_pick(0.28, 0.36)), k=0.05)
    # kicking leg: thrown out to her left, lozenged stocking
    hip, knee, ankle = V(1.2, 0.3, 14.0), V(4.4, -1.5, 13.6), V(7.4, -2.7, 14.3)
    ax = _n(ankle - hip)
    u = _n(np.cross(ax, UP))
    v = np.cross(u, ax)

    def check(X, Y, Z):
        d = (X - hip[0], Y - hip[1], Z - hip[2])
        s, a, b = (sum(d[i] * w[i] for i in range(3)) for w in (ax, u, v))
        return -0.1 * lozenge(np.arctan2(a, b) * 4 / (2 * math.pi), s / 2.1)
    leg = Union([Cone(hip, knee, 1.6, 1.15), Cone(knee, ankle, 1.08, 0.8), Ellipsoid(knee * 0.6 + ankle * 0.4 - UP * 0.3, (1.5, 1.0, 1.0), rot_matrix(0, -13, -22))], 0.4)
    f.add(Displace(leg, check, 0.1), k=0.1)
    f.apply_ops(shoe_ops(ankle + ax * 0.2, ankle + _n((0.62, -0.45, 0.72)) * 1.9, (-0.62, 0.15, 0.75)))
    f.add(Torus(ankle - ax * 0.45, _n(ankle - knee), 0.86, config.fdm_pick(0.28, 0.36)), k=0.05)


# ------------------------------------------------------------------ trunk and arms
ARMS = {}


def arms(f):
    for sx, S, hand, pole in ((-1, V(-2.75, -0.1, 19.4), V(-7.0, -3.8, 19.3), (-0.3, 0.6, -0.8)),
                              (1, V(1.45, 0.0, 19.4), V(7.1, 0.0, 21.6), (0.1, 0.5, -0.9))):
        E, W = two_bone(S, hand, 3.3, 3.5, pole)
        d, e = _n(W - E), _n(E - S)
        W = W - d * 0.85
        ARMS[sx] = (S, E, W, hand)
        f.add(Union([Cone(S, E, 1.2, 0.95), Cone(E, W, 0.95, 0.72)], 0.3), k=0.35)
        f.add(Cone(W - d * 0.2, hand - d * 0.2, 0.6, 0.6), k=0.12)
        # puffed upper sleeve: a ribbed ball of cloth, gathered above the elbow
        c = S + e * 1.35
        u = _n(np.cross(e, UP))
        w = np.cross(u, e)

        def puff(X, Y, Z, c=c, e=e, u=u, w=w):
            dx = (X - c[0], Y - c[1], Z - c[2])
            s, a, b = (sum(dx[i] * k[i] for i in range(3)) for k in (e, u, w))
            r = np.sqrt(a * a + b * b)
            rib = 0.13 * np.cos(9 * np.arctan2(a, b)) * np.clip(r / 0.8, 0, 1)
            return (np.sqrt((s / 1.6) ** 2 + (r / 1.7) ** 2) - 1) * 1.6 - rib
        f.add(Func(puff, c - 2.0, c + 2.0), k=0.12)
        # turned-back cuff: a flare opening toward the hand
        cu = _n(np.cross(d, (0.2, 1, 0.1)))
        cv = np.cross(d, cu)
        o0 = W - d * 1.15

        def cuff(X, Y, Z, o0=o0, d=d, cu=cu, cv=cv):
            dx = (X - o0[0], Y - o0[1], Z - o0[2])
            s, a, b = (sum(dx[i] * k[i] for i in range(3)) for k in (d, cu, cv))
            r = np.sqrt(a * a + b * b)
            end = 0.85
            return smax((r - 0.88 - 0.35 * np.clip(s, 0, 1.2)) * 0.85, np.maximum(-s, s - end) * 0.9, 0.2)
        f.add(Func(cuff, o0 - 1.9, o0 + 1.9), k=0.05)
        f.add(Torus(W - d * 1.1, d, 0.84, config.fdm_pick(0.27, 0.36)), k=0.05)


def collar(f):
    """Dagged collar lying over the shoulders: eight points, each tipped with a bell."""
    c = V(-0.9, -0.15, 0)
    t = config.fdm_pick(0.41, 0.72)
    n = 8
    drop = lambda r: 21.35 - 0.5 * r - 0.04 * r * r  # noqa: E731
    rim = lambda th: config.fdm_pick(2.35, 2.75) + config.fdm_pick(1.75, 1.15) * tri(th * n / (2 * math.pi) + 0.5)  # noqa: E731

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X - c[0], (Y - c[1]) * 1.12
        r, th = np.hypot(x, y), np.arctan2(x, -y)
        ridge = 0.12 * tri(th * n / (2 * math.pi) + 0.5)
        return smax((np.abs(Z - H - drop(r) - ridge) - t) * 0.85, (r - rim(th)) * 0.62, 0.2)
    f.add(Func(fn, V(-5.4, -4.4, 18.0), V(3.6, 4.2, 22.2)), k=0.05)
    for i in range(n):
        th = 2 * math.pi * i / n
        r = 3.75
        p = V(c[0] + r * math.sin(th), c[1] - r * math.cos(th) / 1.12, drop(r) - 0.45)
        f.apply_ops(bell_ops(p, (0.35 * math.sin(th), -0.35 * math.cos(th), -1), 0.5))
    f.add(Torus(V(-0.98, -0.3, 21.15), _n(HEAD_C - axis_at(19)), 1.2, config.fdm_pick(0.36, 0.45)), k=0.08)


def belt(f):
    """Sash with a knot and three juggling balls hanging in a net at her front left."""
    z = 15.85
    aa = np.linspace(0, 2 * math.pi, 49)
    c = axis_at(z)
    Q = [c + np.array([2.12 * math.sin(a), -1.87 * math.cos(a), 0.12 * math.sin(a)]) for a in aa]
    for dz in (-0.22, 0.22):
        f.add(Tube([q + UP * dz for q in Q], [0.36] * len(Q)), k=0.08)
    b = c + np.array([1.05, -1.9, -0.1])
    f.add(Sphere(b, 0.55), k=0.1)
    R = 0.78
    for q in (np.array([0.1, -0.75, -1.0]), np.array([1.2, -0.35, -1.35]), np.array([0.5, -0.8, -2.3])):
        p = b + q
        f.add(Sphere(p, R), k=0.06)
        ax = _n(q + np.array([0.6, -0.3, 0.2]))
        if not config.FDM:
            f.add(Torus(p, ax, R, 0.1), k=0.03)
            f.add(Torus(p, _n(np.cross(ax, (0.3, 1, 0.2))), R, 0.1), k=0.03)
        f.add(Cone(b, p, 0.36, 0.45), k=0.1)


# ------------------------------------------------------------------ head
def head(f):
    global CROWN
    L = Local(HEAD_C, HEAD_R, HS)
    J = {"hs": HS, "head": HEAD_C, "Rh": HEAD_R}
    rf = config.r_feature
    f.add(Cone(axis_at(20.4), L.p((0, 0.35, -1.2)), 1.05, 1.0), k=0.3)
    body, det, _P = head_ops(J, hair="none", jaw=0.86, ears=False)
    det = [o for o in det if o[1].bbox()[1][2] > L.p((0, 0, -0.75))[2]]  # her own mouth replaces the kit's closed lips
    f.apply_ops(body)
    for sx in (-1, 1):  # round halfling cheeks, pushed up by the grin
        f.add(L.ell((sx * 0.98, -1.5, -0.85), (0.68, 0.62, 0.6)), k=0.3)
        f.add(L.ell((sx * 0.85, -1.1, -1.5), (0.75, 0.8, 0.7)), k=0.3)
    f.apply_ops(det)
    f.add(L.sphere((0, -2.62, -0.7), 0.36), k=0.12)
    # open grin: a crescent under a row of teeth
    f.add(L.ell((0, -1.95, -1.5), (0.95, 0.42, 0.55)), k=0.2)
    lips = [L.p((x, -2.3 + 0.42 * x * x, -1.6 + 0.4 * x * x)) for x in np.linspace(-0.95, 0.95, 13)]
    w = [1 - (i / 6 - 1) ** 2 for i in range(13)]
    f.add(Tube(lips, [0.2 + 0.22 * q for q in w]), k=0.12)
    f.sub(Tube([q - L.R[:, 1] * 0.32 for q in lips], [0.13 + config.fdm_pick(0.23, 0.22) * q for q in w]), k=0.04)
    if not config.FDM:  # upper teeth
        f.add(Tube([L.p((x, -2.3 + 0.42 * x * x, -1.42 + 0.4 * x * x)) for x in np.linspace(-0.55, 0.55, 7)], [0.13] * 7), k=0.02)
    for sx in (-1, 1):
        Q = spline([L.p((sx * 0.3, -2.24, 0.68)), L.p((sx * 0.72, -2.12, 0.88)), L.p((sx * 1.2, -1.75, 0.5))], 4)  # arched brows
        f.add(Tube(Q, np.linspace(config.fdm_pick(0.2, 0.3), config.fdm_pick(0.13, 0.26), len(Q))), k=config.fdm_pick(0.08, 0.2))
        # leaf-pointed ears standing out through the curls
        t = config.fdm_pick(0.32, 0.52)
        f.add(L.cone((sx * 1.7, 0.0, -0.55), (sx * 2.45, 0.45, 0.25), 0.55, t), k=0.15)
        f.add(L.cone((sx * 2.45, 0.45, 0.25), (sx * 2.85, 0.65, 0.75), t, rf(0.24)), k=0.08)
        if not config.FDM:
            f.sub(L.cone((sx * 1.95, -0.5, -0.45), (sx * 2.45, 0.05, 0.2), 0.2, 0.1), k=0.06)
    # curls round the nape and in front of the ears
    rng = np.random.default_rng(1725)
    f.add(L.ell((0, 0.9, -0.5), (1.75, 1.5, 1.6)), k=0.2)
    f.add(L.ell((0, 0.45, 0.65), (2.0, 2.1, 1.75)), k=0.15)  # hair filling the cap
    for a in np.linspace(-150, 150, 13):
        t = math.radians(a)
        for z in (0.0, -0.85, -1.6):
            if abs(a) > 100 and z < -0.5 or 60 < abs(a) < 102 and z > -1.2:
                continue
            p = np.array([1.78 * math.sin(t), 0.45 + 1.95 * math.cos(t), z + rng.uniform(-0.15, 0.15)]) * np.array([1, 1, 1])
            r = 0.58 + rng.uniform(-0.06, 0.08)
            f.add(L.sphere(p, r), k=0.08)
            if not config.FDM:  # a coil groove on each curl
                n = _n(L.R @ np.array([math.sin(t), math.cos(t), rng.uniform(-0.3, 0.5)]))
                f.sub(Torus(L.p(p) + n * r * 0.95, n, 0.27, 0.09), k=0.05)
    # cap: a crown, a rolled band and three horns
    K = Local(L.p((0, 0.3, 1.15)), HEAD_R @ rot_matrix(-13, 0, 0), HS)
    parts = [K.ell((0, 0, 0), (2.05, 2.3, 1.5))]
    horns = [([(1.0, 0, 0.7), (2.3, -0.1, 2.0), (3.7, 0.0, 2.2), (4.7, 0.2, 1.0)], 1),
             ([(-1.0, 0, 0.7), (-2.2, 0.0, 2.3), (-3.3, 0.1, 3.4), (-4.6, 0.3, 3.0)], -1),
             ([(0, 0.4, 0.9), (0.15, 0.9, 2.7), (0.35, 2.3, 3.7), (0.5, 3.9, 2.9)], 0)]
    tubes, bells = [], []
    for pts, _s in horns:
        Q = spline([K.p(p) for p in pts], 7)
        s = np.linspace(0, 1, len(Q))
        tubes.append((Q, 1.35 + (config.fdm_pick(0.42, 0.55) - 1.35) * s ** 0.9))
        d = _n(Q[-1] - Q[-3])
        bells.append((Q[-1] + d * 0.7, d))
    lo = Local(K.c, K.R)
    crown = Union(parts + [Tube(Q, r) for Q, r in tubes], 0.35)

    def cap(X, Y, Z):
        dz = sum(K.R[i, 2] * (A - K.c[i]) for i, A in enumerate((X, Y, Z)))
        return smax(crown(X, Y, Z), 0.0 - dz, 0.08)
    b0, b1 = crown.bbox()
    f.add(Func(cap, b0, b1), k=0.05)
    for i, (Q, r) in enumerate(tubes):  # raised hoops: the horns are striped like the ball
        for j in range(8, len(Q) - 3, 4):
            f.add(Torus(Q[j], _n(Q[j + 1] - Q[j - 1]), r[j] - 0.06, config.fdm_pick(0.17, 0.2)), k=0.06)
    aa = np.linspace(0, 2 * math.pi, 73)
    f.add(Tube([lo.p((2.12 * HS * math.sin(a), -2.36 * HS * math.cos(a), 0.0)) for a in aa], [config.fdm_pick(0.46, 0.56)] * 73), k=0.05)
    for c, d in bells:
        f.apply_ops(bell_ops(c, d, 0.72))
    CROWN = max(float(Q[:, 2].max()) for Q in (np.array(t[0]) for t in tubes)) - H + 0.9


# ------------------------------------------------------------------ hands and props
def marotte(f):
    S, E, W, hand = ARMS[-1]
    a = _n((-0.22, -0.52, 0.83))
    r = config.r_haft(0.45)
    f.add(Cone(hand - a * 2.6, hand + a * 3.2, r), k=0.04)
    f.add(Sphere(hand - a * 2.9, 0.75), k=0.08)
    f.apply_ops(grip_ops(hand, a, _n(W - hand), r, s=0.95))
    # the king: a scowling, bearded head in a crown, on a dagged ruff
    c = hand + a * 4.5
    face = _n(np.array([0.15, -1.0, 0.0]))
    z = _n(a * 0.5 + UP * 0.6)
    z = _n(z - face * (z @ face))
    L = Local(c, np.stack([np.cross(-face, z), -face, z], 1), 1.3)
    f.add(Cone(hand + a * 2.4, L.p((0, 0, -0.7)), 0.55, 0.8), k=0.1)
    for i in range(7):
        t = 2 * math.pi * (i + 0.5) / 7
        f.add(L.cone((0, 0, -1.25), (1.3 * math.sin(t), -1.3 * math.cos(t), -1.6), 0.42, config.fdm_pick(0.26, 0.42)), k=0.15)
    f.add(L.ell((0, 0, 0), (0.98, 1.0, 1.15)), k=0.06)
    f.add(L.ell((0, -0.72, -0.8), (0.72, 0.42, 0.62)), k=0.1)  # beard, coming to a point
    f.add(L.cone((0, -0.95, -1.0), (0, -1.15, -1.75), 0.36, config.fdm_pick(0.23, 0.4)), k=0.15)
    f.add(L.cone((0, -0.95, 0.25), (0, -1.22, -0.12), 0.15, 0.24), k=0.06)  # nose
    for sx in (-1, 1):
        f.add(L.ell((sx * 0.88, 0.15, -0.35), (0.3, 0.55, 0.7)), k=0.1)  # side hair
        f.add(L.cone((sx * 0.1, -1.12, -0.42), (sx * 0.72, -0.98, -0.62), 0.2, 0.12), k=0.04)  # moustache
        f.add(L.cone((sx * 0.16, -0.97, 0.27), (sx * 0.68, -0.78, 0.42), 0.13, 0.13), k=0.03)  # frown
        if not config.FDM:
            f.sub(L.ell((sx * 0.42, -0.97, 0.08), (0.24, 0.16, 0.14)), k=0.05)
            f.add(L.sphere((sx * 0.41, -0.82, 0.07), 0.15), k=0.02)
    f.add(L.ell((0, 0, 0.75), (1.05, 1.05, 0.5)), k=0.05)
    for z0 in (0.62, 0.98):
        f.add(Torus(L.p((0, 0, z0)), L.R[:, 2], 1.36, config.fdm_pick(0.24, 0.32)), k=0.06)
    n = 5
    for i in range(n):
        t = 2 * math.pi * i / n
        o = np.array([math.sin(t), -math.cos(t), 0])
        f.add(L.cone(o * 1.0 + (0, 0, 0.8), o * 1.15 + (0, 0, 1.6), 0.42, config.fdm_pick(0.2, 0.36)), k=0.06)
        f.add(L.sphere(o * 1.17 + (0, 0, 1.75), config.fdm_pick(0.27, 0.42)), k=0.04)


def ball_hand(f):
    S, E, W, hand = ARMS[1]
    fwd, palm = _n((0.85, -0.35, 0.25)), _n((-0.25, 0.0, 1.0))
    f.apply_ops(open_hand_ops(hand, fwd, palm, s=config.fdm_pick(1.28, 1.18), curl=0.55, spread=0.25))
    if config.FDM:  # closes the gaps between the fingers
        M = np.stack([np.cross(palm, fwd), palm, fwd], 1)
        f.add(Ellipsoid(hand + fwd * 1.5 + palm * 0.3, (1.15, 0.62, 1.2), M), k=0.25)
    c = hand + palm * 1.35 + fwd * 0.85
    f.apply_ops(juggling_ball(c, 1.15, (0.5, -0.5, 0.7)))


def juggling_ball(c, r, ax):
    """Leather ball sewn from panels: two crossing seams."""
    ax = _n(ax)
    ops = [("add", Sphere(c, r), 0.05)]
    if not config.FDM:
        for n in (ax, _n(np.cross(ax, (1, 0.3, 0.2)))):
            ops.append(("sub", Torus(c, n, r, 0.1), 0.05))
    return ops


# ------------------------------------------------------------------ stage
def striped_ball():
    """The ball: twelve gores, alternate ones raised, round a tilted axis with a button at each pole."""
    R = rot_matrix(28, 38, 0)
    ax = R[:, 2]

    def fn(X, Y, Z):
        d = [A - c for A, c in zip((X, Y, Z), BALL_C)]
        x, y = (sum(R[i, k] * d[i] for i in range(3)) for k in (0, 1))
        r = np.sqrt(d[0] ** 2 + d[1] ** 2 + d[2] ** 2)
        rho = np.sqrt(x * x + y * y)
        w = np.clip(np.sin(6 * np.arctan2(y, x)) * rho * 1.2, -1, 1)
        return (r - BALL_R - 0.11 * w) * 0.95
    ops = [("add", Func(fn, BALL_C - BALL_R - 0.2, BALL_C + BALL_R + 0.2), 0.0)]
    for s in (-1, 1):
        p = BALL_C + ax * s * BALL_R
        ops.append(("add", Ellipsoid(p, (0.75, 0.75, 0.28), R), 0.05))
    return ops


def planks(R_top, seed):
    """Stage boards running front to back, with butt joints, grain and nail heads."""
    n1, n2 = Noise2(0.55, seed), Noise2(3.0, seed + 1)
    w = 3.5
    lev = np.random.default_rng(seed).uniform(-0.08, 0.08, 40)
    joints = {-3: -2.0, -2: 5.0, -1: -6.5, 0: 6.2, 1: -5.6, 2: 3.8, 3: -1.0}

    def fn(X, Y, Z):
        X, Y = np.broadcast_arrays(X, Y, Z)[:2]
        k = np.floor(X / w + 0.5).astype(int)
        e = w / 2 - np.abs(X - k * w)
        jy = np.vectorize(lambda q: joints.get(q, 30.0))(np.arange(-6, 7))[k + 6]
        e = np.minimum(e, np.abs(Y - jy))
        s = np.clip(e / 0.35, 0, 1)
        grain = config.fdm_pick(0.05, 0.0) * n1(X + 0.25 * n2(X, Y), Y * 0.12 + 7 * k)
        nail = 0.12 * np.clip((0.42 - np.hypot(np.abs(X - k * w) - 0.95, np.abs(Y - jy) - 0.8)) / 0.12, 0, 1)
        top = H + FLOOR - 0.42 * (1 - s) ** 2 + (lev[k + 10] + grain) * s + nail
        r = np.hypot(X, Y)
        top = top - 0.55 * np.clip((r - R_top + 1.0) / 0.9, 0, 1) ** 2
        return np.maximum(0.75 * (Z - top), r - R_top - 1)
    return [("add", Func(fn, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 1.0)), 0.0)]


def crown_ops(c):
    """The king's crown lying on its side: a jewelled band and six points with pearls."""
    L = Local(c, rot_matrix(0, 0, 32) @ rot_matrix(68, 0, 0))
    r0, t = 2.0, config.fdm_pick(0.36, 0.56)
    n = 6

    def fn(X, Y, Z):
        d = [A - q for A, q in zip((X, Y, Z), L.c)]
        x, y, z = (sum(L.R[i, k] * d[i] for i in range(3)) for k in range(3))
        r, th = np.sqrt(x * x + y * y), np.arctan2(y, x)
        top = 0.55 + 1.75 * tri(th * n / (2 * math.pi) + 0.5)
        return smax(np.abs(r - r0 - 0.12 * z) - t, np.maximum((z - top) * 0.6, -1.0 - z), 0.12) * 0.95
    ops = [("add", Func(fn, L.c - 3.6, L.c + 3.6), 0.04)]
    for z in (-0.85, 0.35):
        ops.append(("add", Torus(L.p((0, 0, z)), L.R[:, 2], r0 + 0.3 + 0.12 * z, 0.22), 0.05))
    for i in range(n):
        a = 2 * math.pi * i / n
        o = np.array([math.cos(a), math.sin(a), 0])
        ops.append(("add", L.sphere(o * (r0 + 0.27) + (0, 0, 2.3), config.fdm_pick(0.46, 0.62)), 0.08))
        b = np.array([math.cos(a), math.sin(a), 0]) * (r0 + 0.32) + (0, 0, -0.25)
        ops.append(("add", L.sphere(b, 0.34), 0.03))
    return ops


def card_ops(c, yaw, tilt=(0, 0), pip="diamond"):
    """Playing card, a little curled, with one large pip (resin) in relief."""
    t = config.fdm_pick(0.31, 0.52)
    L = Local(c, rot_matrix(0, 0, yaw) @ rot_matrix(tilt[0], tilt[1], 0))
    ops = [("add", L.box((0, 0, 0), (1.15, 1.6, t), 0.15), 0.03)]
    z = t
    if pip == "diamond":
        ops.append(("add", L.box((0, 0, z), (0.42, 0.42, 0.14), 0.04, rot_matrix(0, 0, 45)), 0.02))
    elif pip == "heart":
        for s in (-1, 1):
            ops += [("add", L.cone((s * 0.27, 0.22, z - 0.12), (0, -0.5, z - 0.12), 0.33, 0.2), 0.02)]
    else:
        for x, y in ((-0.3, -0.1), (0.3, -0.1), (0, 0.38)):
            ops.append(("add", L.ell((x, y, z), (0.31, 0.31, 0.15)), 0.02))
        ops.append(("add", L.cone((0, 0, z - 0.06), (0, -0.62, z - 0.06), 0.18, 0.22), 0.02))
    return ops


def build(seed=1725):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 30.5), config.vox(0.112))
    f.apply_ops(striped_ball())
    legs(f)
    f.add(Tunic(), k=0.08)
    belt(f)
    arms(f)
    collar(f)
    head(f)
    marotte(f)
    ball_hand(f)
    _X, _Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.fill_voids()
    m = f.to_manifold()
    z = FLOOR + 0.18
    gops = planks(R_top, seed) + crown_ops(V(6.6, -5.0, 2.35)) + juggling_ball(V(6.6, 5.6, 1.4), 1.15, (0.4, -0.6, 0.6))
    gops += card_ops(V(-1.2, -7.6, z), 24, (2, -3), "heart") + card_ops(V(-3.4, -6.7, z + 0.22), -38, (4, 6), "club")
    gops += card_ops(V(-8.3, 0.4, z), 65, (0, 0), "diamond") + card_ops(V(-3.5, 7.4, z), -20, (0, 0), "heart")
    gops += [("add", Cone(V(-0.6, 0.4, 0), V(-0.6, 0.4, 0.75), 1.9, 1.5), 0.1)]
    ground = field_from_ops(gops, config.vox(0.112), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    rim = np.sqrt(Xg ** 2 + Yg ** 2) - np.where(Zg < H + 1.2, R_top - 0.2, R - 0.1)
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
    """Top of the cap's highest horn above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/court_jester.py",
#  "items": [
#   {"id": "detail:court_jester", "name": "Court Jester", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 28.2, "preview": "dnd-minis/previews/detail/court_jester.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["cap and bells", "curl-toed shoes", "dagged collar", "fallen crown", "motley", "pointed ears", "striped ball"],
#     "gear": ["juggling balls", "marotte", "playing cards"],
#     "pose": ["balanced on one toe on a ball, arms wide"],
#     "race": ["halfling"],
#     "role": ["court jester"]}}
#  ]}
# ///

"""Camp Cook (#1850), Medium NPC, 25 mm base: a half-orc defending his pot with a ladle.

He bellows down at a dog that has come begging: the ladle is up and dripping behind his head, the left arm is hooked round
the cauldron and his bare belly is pressed against it. Head and shoulders turn from the pot toward the dog.

Clothes: a sleeveless vest with a shaggy trim, open over the belly (`Body`, elliptical rows swept up a leaning centre line,
with the vest as a raised layer), a knotted sash with a cleaver and a salt pouch, an apron, baggy trousers, boots, bandanna.

Base: the pot on three hearthstones over a fire, a ram's skull and gnawed bones, the dog, a chopping block with a joint of
mutton and an onion, trodden steppe grass.

Townsfolk NPC; the SRD has no camp cook, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise2, OpList, Sphere, field_from_ops, frame, rot_matrix, smax, smin
from detailed.bandit_kit import arm_ops, grip_ops, head_ops, open_hand_ops
from detailed.biped import boot_ops, grad
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.undead import Tube, spline

META = {"name": "Camp Cook", "diam": 25.0, "size": "M", "height": 22.0, "color": (150, 128, 84)}
TAGS = {"category": "npc", "race": "half-orc", "creature_type": "humanoid", "role": "cook",
        "weapons": ["cleaver"], "gear": ["ladle", "cleaver", "salt pouch", "cauldron", "chopping block"], "armor": "none",
        "features": ["bandanna", "tusks", "huge belly", "begging dog", "cooking fire", "ram skull", "mutton bones"],
        "pose": "bellowing at a begging dog, ladle raised, one arm round the pot"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
A3 = lambda *a: np.array(a, float)


def V(x, y, z):
    return np.array([x, y, H + z], float)


HEAD_C, HS = V(-0.25, -0.35, 18.7), 1.12
HEAD_R = rot_matrix(12, -5, -24)
POT, POT_R = V(4.9, -3.7, 5.7), 3.5
RIM = 3.25  # rim above the pot centre
LADLE_HAND = V(-6.9, -0.6, 18.4)
LD = _n((-0.1, 0.28, 1.0))
POT_HAND = V(8.35, -4.9, 8.4)
DOG = V(-5.6, -6.3, 0.2)
# rows: z, half-width x, half-depth y, centre x, centre y
ROWS = np.array([(5.4, 2.7, 2.3, -1.0, 2.3), (6.4, 3.3, 2.8, -1.0, 2.2), (7.6, 3.75, 3.35, -1.0, 1.95), (9.5, 4.2, 4.25, -0.9, 1.35), (11.3, 4.0, 3.9, -0.6, 1.3),
                 (13.0, 3.65, 3.0, -0.35, 1.4), (14.8, 3.3, 2.3, -0.05, 1.35), (16.0, 2.2, 1.7, 0.0, 1.1), (16.8, 1.2, 1.2, 0.0, 0.9)])
RX, RY, CX, CY = (PchipInterpolator(ROWS[:, 0], ROWS[:, i]) for i in range(1, 5))
SH = {-1: V(-3.6, 1.2, 15.0), 1: V(3.5, 0.75, 14.6)}


def to_local(L, X, Y, Z):
    d = [A - c for A, c in zip((X, Y, Z), L.c)]
    return tuple(sum(L.R[i, k] * d[i] for i in range(3)) for k in range(3))


# ------------------------------------------------------------------ body and clothes
def vest_edge(z):
    """Half-angle of the open front of the vest at height z: tight on the shoulders, pushed wide by the belly."""
    return np.interp(z, [7.8, 10.0, 12.5, 15.0, 16.4], [1.12, 1.02, 0.72, 0.42, 0.3])


VEST_LOW = 8.3


class Body(Func):
    def __init__(self):
        super().__init__(self._d, V(-6.2, -4.2, 5.0), V(4.8, 7.0, 17.2))

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = np.clip(Z - H, ROWS[0, 0], ROWS[-1, 0])
        rx, ry = RX(z), RY(z)
        x, y = X - CX(z), Y - CY(z)
        th, r = np.arctan2(x, -y), np.sqrt(x * x + y * y)
        rc = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        near = np.clip((r - 0.8) / 0.6, 0, 1)
        a = np.abs(th)
        # vest: a raised layer with drape folds fanning from the shoulders
        on = np.clip((a - vest_edge(z)) * 3.2 / 0.35, 0, 1) * np.clip((z - VEST_LOW) / 0.3, 0, 1) * np.clip((16.3 - z) / 0.6, 0, 1)
        rc = rc + near * on * (0.42 + 0.13 * np.cos(9 * th + 0.35 * z) * np.clip((14.5 - z) / 4, 0, 1))
        # chest muscles and the crease over the belly on the bare front
        bare = near * np.clip(1.1 - a / 0.8, 0, 1)
        rc = rc - bare * 0.32 * np.exp(-((z - 12.7 + 0.9 * np.cos(2.6 * th)) / 0.3) ** 2)
        rc = rc - bare * 0.2 * np.exp(-(th / 0.07) ** 2) * np.clip((z - 12.6) / 0.6, 0, 1)
        return smax(0.82 * (r - rc), np.maximum(ROWS[0, 0] + H - Z, Z - H - ROWS[-1, 0]), 0.5)


def on_body(f, th, z):
    n = np.array([math.sin(th), -math.cos(th), 0])
    q = f.surface_point(V(float(CX(z)), float(CY(z)), z), n, t_max=6.0)
    return q, grad(f, q)


def on_row(th, z):
    """Point and normal on the outside of the sash, whatever trim hangs over it."""
    n = np.array([math.sin(th), -math.cos(th), 0])
    a, b = float(RX(z)), float(RY(z))
    rc = 1.0 / math.sqrt((n[0] / a) ** 2 + (n[1] / b) ** 2) + 0.45
    return V(float(CX(z)), float(CY(z)), z) + n * rc, _n((n[0] / a ** 2, n[1] / b ** 2, 0))


def legs(f):
    for sx, hip, knee, ankle, fwd in ((-1, V(-2.6, 2.2, 6.6), V(-3.9, 0.6, 4.5), V(-4.1, 1.3, 1.75), (-0.55, -1.0)),
                                      (1, V(0.7, 2.6, 6.6), V(1.6, 1.8, 4.5), V(1.6, 3.2, 1.75), (0.3, -1.0))):
        f.add(Union([Cone(hip, knee, 2.0, 1.65), Cone(knee, ankle + UP * 1.1, 1.65, 1.35)], 0.5), k=0.5)
        d = _n(ankle + UP * 1.1 - knee)
        for t, r in ((0.35, 1.62), (0.75, 1.5)):  # trouser folds above the boot
            c = knee + (ankle + UP * 1.1 - knee) * t
            f.sub(Torus(c, _n(d + A3(0.25 * sx, 0.3, 0)), r + 0.12, config.fdm_pick(0.2, 0.16)), k=0.2)
        body, det = boot_ops(ankle, fwd, s=1.02, ground=H + 0.15)
        f.apply_ops(body)
        f.apply_ops(det)
        fw = _n((fwd[0], fwd[1], 0))
        tip = A3(*(ankle[:2] + fw[:2] * 3.0), H + 0.9)  # turned-up steppe toe
        f.add(Tube([tip - fw * 0.5, tip + fw * 0.25 + UP * 0.15, tip + fw * 0.45 + UP * 0.75], [0.7, 0.55, config.fdm_pick(0.4, 0.52)]), k=0.25)


def tufts(o, P, N, size, seed, k=0.06):
    """Shaggy locks along a line of points P with outward normals N, combed down."""
    rng = np.random.default_rng(seed)
    for i, (q, n) in enumerate(zip(P, N)):
        d = _n(n * 0.55 - UP * 0.7 + rng.normal(size=3) * 0.25)
        r = config.fdm_pick(0.42, 0.6) * size
        o.add(Tube([q - n * 0.1, q + n * 0.28 * size + d * 0.3 * size, q + n * 0.2 * size + d * 1.0 * size], [r, r, config.fdm_pick(0.32, 0.56) * size]), k=k)


def clothes(f):
    f.add(Body(), k=0.5)
    fat = config.fdm_pick(0.0, 0.1)
    # navel, and hair on the chest
    q, n = on_body(f, 0.0, 9.0)
    f.sub(Ellipsoid(q + n * 0.12, (0.38, 0.38, 0.55), np.stack(frame(n), 1)), k=0.22)
    if not config.FDM:
        for th, z in ((-0.22, 14.0), (0.0, 13.7), (0.2, 14.0), (-0.1, 14.5), (0.12, 14.5), (0.0, 13.0)):
            q, n = on_body(f, th, z)
            f.add(Tube([q, q + n * 0.12 - UP * 0.3 + A3(-th * 0.6, 0, 0), q - UP * 0.65 + A3(-th, 0, 0)], [0.2, 0.2, 0.12]), k=0.06)
    # apron hanging from the sash between the legs, blown toward the pot
    t = config.fdm_pick(0.38, 0.55)

    def apron(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = Z - H
        u = np.clip((7.6 - z) / 5.2, 0, 1)
        x = X + 1.0 - 0.5 * u
        w = 2.3 + 0.5 * u
        ys = -1.35 - 0.35 * np.sin(math.pi * u) + 0.07 * x * x + 0.28 * u * np.cos(2.7 * x + 0.6)
        bot = 2.45 + 0.25 * np.sin(1.7 * x)
        return smax(smax((np.abs(Y - ys) - t) * 0.85, np.abs(x) - w, 0.25), np.maximum(bot - z, z - 7.9), 0.25)
    f.add(Func(apron, V(-5.0, -3.2, 2.0), V(3.0, 0.8, 8.0)), k=0.15)
    # sash slung under the belly
    ths = np.linspace(0, 2 * math.pi, 57)
    ring = [on_body(f, th, 7.35 + 0.35 * (1 - math.cos(th)) * 0.5) for th in ths]
    for dz, r in ((-0.5, 0.42), (0.0, 0.5), (0.5, 0.42)):
        f.add(Tube([q + UP * (dz + 0.13 * math.sin(3 * th + 4 * dz)) for (q, _), th in zip(ring, ths)], [r + fat] * len(ring)), k=0.08)
    q, n = on_body(f, 0.42, 7.3)
    f.add(Ellipsoid(q + n * 0.3, (0.85, 0.7, 0.75)), k=0.12)  # knot
    for a, ln in ((-0.45, 2.7), (0.35, 2.2)):
        p = q + n * 0.45
        T = spline([p, p + A3(a * 0.8, -0.35, -0.9), p + A3(a * 1.3, -0.1, -ln)], 5)
        for o in (-0.22, 0.22):
            f.add(Tube([c + A3(o, 0, 0) for c in T], np.linspace(0.36, config.fdm_pick(0.42, 0.5), len(T))), k=0.1)
    # shaggy trim: down both front edges, round the hem and the armholes
    rec = OpList()
    step = config.fdm_pick(0.62, 0.95)
    for sg in (-1, 1):
        pts = [on_body(f, sg * (float(vest_edge(z)) + 0.05), z) for z in np.arange(VEST_LOW + 0.2, 15.4, step)]
        tufts(rec, [p[0] for p in pts], [_n(p[1] - A3(sg * 0.5, 0, 0)) for p in pts], 0.95, 5 + sg)
    n_h = config.fdm_pick(30, 19)
    pts = [on_body(f, th, VEST_LOW + 0.35) for th in np.linspace(1.15, 2 * math.pi - 1.15, n_h)]
    tufts(rec, [p[0] for p in pts], [p[1] for p in pts], 1.05, 9)
    f.apply_ops(rec.ops)


def cleaver(f):
    """Cleaver through the sash on his right hip, handle up."""
    q, n = on_row(-1.22, 7.4)
    d = _n(UP * 1.0 + A3(0.0, 0.42, 0))
    n = _n(n - d * (n @ d) + A3(0, -0.1, 0))
    L = Local(q + n * 0.75, np.stack([np.cross(n, d) * 1.0, n, d], 1))
    t = config.fdm_pick(0.34, 0.62)
    f.add(L.box((0.35, 0, -2.0), (1.35, t, 1.75), 0.14), k=0.06)
    if not config.FDM:
        f.sub(L.cone((1.0, -1, -3.0), (1.0, 1.5, -3.0), 0.34), k=0.04)  # hanging hole
        f.sub(L.box((-0.75, t + 0.12, -2.0), (0.3, 0.22, 1.9), 0.05, rot_matrix(0, 0, 14)), k=0.04)  # ground edge
    f.add(L.cone((0.2, 0, -0.3), (0.0, 0, 3.1), 0.5, 0.56), k=0.08)
    f.add(L.sphere((0, 0, 3.2), 0.68), k=0.1)
    for z in (0.9, 1.9):
        f.add(L.sphere((0.08, 0.45, z), config.fdm_pick(0.25, 0.32)), k=0.04)


def pouch(f):
    """Salt pouch at the back of the sash, drawn shut."""
    q, n = on_row(-2.35, 7.2)
    c = q + n * 0.75 - UP * 1.2
    f.add(Union([Ellipsoid(c, (1.2, 1.1, 1.25)), Cone(c + UP * 0.7, c + UP * 1.5, 0.7, 0.55)], 0.3), k=0.1)
    f.add(Torus(c + UP * 1.2, UP, 0.58, config.fdm_pick(0.24, 0.34)), k=0.05)
    for i in range(5):  # gathers
        a = 2 * math.pi * i / 5 + 0.3
        e = A3(math.cos(a), math.sin(a), 0)
        f.sub(Cone(c + e * 0.75 + UP * 0.95, c + e * 1.25 + UP * 0.1, config.fdm_pick(0.14, 0.12), 0.05), k=0.1)
        f.add(Sphere(c + e * 0.5 + UP * 1.75, 0.42), k=0.1)


# ------------------------------------------------------------------ arms and ladle
def arms(f):
    J = {"s": 1.22}
    v = _n(A3(-0.6, 0.35, 0.1) - LD * (A3(-0.6, 0.35, 0.1) @ LD))
    tgt = {-1: LADLE_HAND + v * 0.7 - LD * 0.4, 1: POT_HAND}
    for sx, l1, l2, pole in ((-1, 4.0, 4.0, (-0.8, -0.1, -1.0)), (1, 4.7, 4.9, (1.0, 0.7, 0.0))):
        E, W = two_bone(SH[sx], tgt[sx], l1, l2, pole)
        d = _n(W - E)
        J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)] = SH[sx], E, W - d * 0.9
        f.add(Sphere(SH[sx] + A3(-sx * 0.5, 0, 0.1), 1.65), k=0.7)
        f.apply_ops(arm_ops(J, sx, sleeve=1.0, bare_forearm=True))
        # fur round the armhole
        e = _n(E - SH[sx])
        u, w, _ = frame(e)
        m = config.fdm_pick(15, 10)
        rec = OpList()
        P, N = [], []
        for a in np.linspace(0, 2 * math.pi, m, endpoint=False):
            r = u * math.cos(a) + w * math.sin(a)
            q = f.surface_point(SH[sx] + e * 0.35, r, t_max=2.6)
            if q is not None:
                P.append(q)
                N.append(_n(r + e * 0.5))
        tufts(rec, P, N, 0.95, 20 + sx)
        f.apply_ops(rec.ops)
        # leather bracer with two straps
        a, b = E + (W - E) * 0.46, E + (W - E) * 0.74
        f.add(Cone(a, b, 1.05, 0.88), k=0.05)
        for q, r in ((a, 1.02), (b, 0.86)):
            f.add(Torus(q, d, r, config.fdm_pick(0.24, 0.32)), k=0.05)
        if sx > 0:  # palm on the side of the pot, fingers forward
            inward = _n(POT + UP * 1.8 - POT_HAND)
            f.apply_ops(open_hand_ops(W + d * 0.35, _n(d + A3(-0.55, -0.5, 0.15)), inward, s=config.fdm_pick(1.6, 1.45), curl=0.5, spread=0.25))
    f.apply_ops(grip_ops(LADLE_HAND, LD, v, config.fdm_pick(0.5, 0.55), s=1.28))


def ladle(f):
    r = config.fdm_pick(0.48, 0.58)
    p = lambda t: LADLE_HAND + LD * t
    f.add(Cone(p(-2.7), p(4.6), r), k=0.04)
    f.add(Torus(p(-3.1), _n(np.cross(LD, UP) + A3(0.2, 0, 0)), 0.62, config.fdm_pick(0.32, 0.45)), k=0.08)  # hanging loop
    # bowl: a cup, opening up and toward the dog
    c = p(5.0) + A3(0.9, -1.0, 0.75)
    ax = _n(A3(-0.12, -0.22, 1))
    f.add(Tube(spline([p(4.3), p(5.2), c + A3(0.55, 1.15, 0.35)], 4), [r] * 9), k=0.1)
    R, t = 1.85, config.fdm_pick(0.4, 0.55)

    def bowl(X, Y, Z):
        x, y, z = X - c[0], Y - c[1], Z - c[2]
        h = x * ax[0] + y * ax[1] + z * ax[2]
        rr = np.sqrt(x * x + y * y + z * z)
        return smax(np.maximum(rr - R, -(rr - R + 2 * t) * 1.0), h - 0.45, 0.12)
    f.add(Func(bowl, c - R - 0.2, c + R + 0.2), k=0.05)
    f.add(Ellipsoid(c + ax * 0.0, (R - 0.3, R - 0.3, 0.45), np.stack(frame(ax), 1)), k=0.08)  # stew
    f.add(Sphere(c + ax * 0.4 + A3(-0.45, 0.2, 0), 0.6), k=0.06)
    f.add(Sphere(c + ax * 0.35 + A3(0.6, -0.35, 0), 0.5), k=0.06)
    e = _n(A3(-0.8, -0.6, 0))  # stew slopping over the lip
    q = c + ax * 0.45 + e * (R - 0.35)
    f.add(Tube(spline([q - e * 0.6, q + e * 0.35, q + e * 0.45 - UP * 0.9, q + e * 0.1 - UP * 2.0, q - UP * 2.7], 4), np.interp(np.linspace(0, 1, 17), [0, 0.5, 0.8, 1], [0.6, config.fdm_pick(0.5, 0.6), config.fdm_pick(0.36, 0.56), 0.6])), k=0.12)


# ------------------------------------------------------------------ head
def head(f):
    L = Local(HEAD_C, HEAD_R, HS)
    rf = config.r_feature
    f.add(Cone(V(0.0, 0.95, 15.6), L.p((0, 0.4, -1.3)), 1.75, 1.6), k=0.6)
    body, det, _ = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="none", jaw=1.45, ears=False)
    f.apply_ops(body)
    for sx in (-1, 1):  # jowls
        f.add(L.ell((sx * 1.15, -1.05, -1.9), (0.72, 0.85, 0.85)), k=0.35)
    f.add(L.ell((0, -1.8, -2.75), (1.2, 0.85, 0.65)), k=0.35)  # dropped, jutting jaw
    f.apply_ops([o for o in det if not (o[1].bbox()[1][2] < L.p((0, -2.2, -1.2))[2])])
    f.add(L.ell((0, -2.35, -0.72), (0.72, 0.5, 0.42)), k=0.15)  # broad flat nose
    for sx in (-1, 1):
        f.add(L.sphere((sx * 0.52, -2.35, -0.8), 0.34), k=0.1)
        if not config.FDM:
            f.sub(L.sphere((sx * 0.27, -2.75, -0.98), 0.15), k=0.05)
        # brows knitted low over the eyes
        Q = [L.p((sx * 0.3, -2.3, 0.42)), L.p((sx * 0.85, -2.2, 0.72)), L.p((sx * 1.4, -1.65, 0.85))]
        f.add(Tube(Q, [config.fdm_pick(0.3, 0.55), config.fdm_pick(0.33, 0.58), config.fdm_pick(0.3, 0.55)]), k=0.08)
        f.sub(L.ell((sx * 0.72, -2.2, 0.08), (0.52, 0.36, 0.32), rot_matrix(0, -sx * 14, 0)), k=0.08)  # glaring eye
        f.add(L.sphere((sx * 0.7, -1.82, 0.04), 0.4), k=0.03)
        if not config.FDM:
            f.sub(L.sphere((sx * 0.62 - 0.05, -2.24, 0.0), 0.13), k=0.03)
        # ears: long, pointed, one torn, one with a ring
        tip = (sx * 3.25, 1.0, 0.55)
        f.add(L.cone((sx * 1.6, 0.25, -0.45), tip, 0.72, rf(0.3)), k=0.2)
        if not config.FDM:
            f.sub(L.cone((sx * 1.95, -0.4, -0.35), (sx * 2.75, 0.3, 0.2), 0.3, 0.14), k=0.12)
    f.add(Torus(L.p((2.05, 0.35, -1.45)), HEAD_R @ A3(0.3, 1, 0), config.fdm_pick(0.5, 0.6), config.fdm_pick(0.3, 0.54)), k=0.05)
    # bellowing mouth
    f.sub(L.ell((0, -2.45, -1.95), (1.0, 1.35, config.fdm_pick(0.78, 0.6)), rot_matrix(0, 3, 0)), k=0.12)
    if not config.FDM:
        f.add(Tube([L.p((x, -2.0 + 0.42 * x * x, -1.32)) for x in np.linspace(-0.7, 0.7, 9)], [0.24] * 9), k=0.04)  # upper teeth
        f.add(L.ell((0, -1.55, -2.5), (0.52, 0.8, 0.3)), k=0.08)  # tongue
    f.add(Tube([L.p((x, -2.5 + 0.42 * x * x, -2.72 + 0.16 * x * x)) for x in np.linspace(-1.0, 1.0, 9)], [config.fdm_pick(0.3, 0.6)] * 9), k=0.12)  # lower lip
    for sx in (-1, 1):  # tusks
        Q = [L.p((sx * 0.85, -2.15, -2.6)), L.p((sx * 1.08, -2.4, -2.0)), L.p((sx * 1.15, -2.4, -1.25))]
        f.add(Tube(Q, [config.fdm_pick(0.38, 0.5), config.fdm_pick(0.36, 0.52), config.fdm_pick(0.2, 0.5)]), k=0.05)
    # goatee plaited into a short tail
    for i in range(config.fdm_pick(3, 2)):
        f.add(L.sphere((0.12 * (-1) ** i, -2.25 - 0.08 * i, -3.45 - 0.5 * i), config.fdm_pick(0.5, 0.62) - 0.06 * i), k=config.fdm_pick(0.08, 0.2))

    # bandanna: a cloth shell above a tilted band, with creases running to the knot
    nb = _n(A3(0, 0.34, 1))

    def cloth(X, Y, Z):
        x, y, z = (q / HS for q in to_local(L, *np.broadcast_arrays(X, Y, Z)))
        a, b, c = 2.0, 2.4, 2.32
        yy, zz = y - 0.3, z - 0.22
        k = np.sqrt((x / a) ** 2 + (yy / b) ** 2 + (zz / c) ** 2)
        d = (k - 1) * 2.1
        fold = np.sin(9.0 * np.arctan2(x, 3.4 - y)) * np.clip((y + 1.2) / 2.0, 0, 1)
        return smax((d - 0.08 * fold) * HS * 0.9, (0.72 - (nb[1] * y + nb[2] * z)) * HS, 0.1)
    f.add(Func(cloth, HEAD_C - 3.2, HEAD_C + 3.2), k=0.05)
    B = []
    for a in np.linspace(0, 2 * math.pi, 41):
        x, y = 2.0 * math.sin(a), 0.3 - 2.36 * math.cos(a)
        B.append(L.p((x, y, (0.78 - nb[1] * y) / nb[2])))
    for dz in (-0.17, 0.2):
        f.add(Tube([b + HEAD_R[:, 2] * dz for b in B], [config.fdm_pick(0.31, 0.4)] * len(B)), k=0.06)
    K = L.p((0.1, 2.75, -0.1))
    f.add(L.ell((0.1, 2.75, -0.1), (0.72, 0.6, 0.55)), k=0.12)
    for s, end in ((-1, A3(-1.7, 2.6, -1.0)), (1, A3(1.2, 2.5, -1.9))):  # tails flying as he whips round
        T = spline([K, K + end * 0.45 + UP * 0.55, K + end], 6)
        w = np.linspace(0.3, 0.95, len(T))
        for o in (-1, -0.33, 0.33, 1):
            f.add(Tube([c + UP * 0.9 * o * wi * 0.75 for c, wi in zip(T, w)], [config.fdm_pick(0.34, 0.5)] * len(T)), k=0.12)


# ------------------------------------------------------------------ pot
def pot(f):
    c = POT
    z0 = -POT_R
    prof = PchipInterpolator([z0, z0 + 0.35, -2.2, -0.6, 1.0, 2.2, RIM - 0.45, RIM], [0.9, 1.7, 2.95, 3.5, 3.4, 2.9, 2.75, 3.05])
    inner = config.fdm_pick(0.6, 1.0)

    def shell(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = Z - c[2]
        r = np.hypot(X - c[0], Y - c[1])
        d = smax((r - prof(np.clip(z, z0, RIM))) * 0.8, np.maximum(z - RIM, z0 - z), 0.2)
        return smax(d, -np.maximum(r - (2.85 - inner), RIM - config.fdm_pick(0.85, 0.5) - z), 0.12)  # filled with stew to below the rim
    f.add(Func(shell, c + A3(-3.6, -3.6, z0), c + A3(3.6, 3.6, RIM)), k=0.08)
    f.add(Torus(c + UP * (RIM - 0.05), UP, 2.9, config.fdm_pick(0.36, 0.45)), k=0.06)
    f.add(Torus(c + UP * 1.05, UP, 3.33, config.fdm_pick(0.24, 0.32)), k=0.1)  # casting ridge
    # ring handle on the front
    for a in (-2.0,):
        e = A3(math.cos(a), math.sin(a), 0)
        q = c + e * 3.15 + UP * 1.75
        f.add(Cone(q - e * 0.3, q + e * 0.35, 0.5), k=0.1)
        f.add(Torus(q + e * 0.45 - UP * 0.85, e, 0.85, config.fdm_pick(0.3, 0.5)), k=0.06)
    # stew: ripples, bubbles, lumps and a shank bone
    top = c + UP * (RIM - config.fdm_pick(0.8, 0.5))
    rng = np.random.default_rng(1850)
    for i in range(config.fdm_pick(17, 9)):
        r, a = 2.0 * math.sqrt((i + 0.5) / 17), 2.4 * i
        b = rng.uniform(0.35, 0.62) + config.fdm_pick(0, 0.25)
        f.add(Sphere(top + A3(r * math.cos(a), r * math.sin(a), 0.0), b), k=0.08)
    bone(f, top + A3(-0.9, -0.6, -0.4), top + A3(-1.7, -1.0, 2.5), 0.5, 0.05)
    for a, ln, w in ((-1.3, 2.5, 0.62), (-1.02, 1.3, 0.5), (-2.75, 1.7, 0.6), (-0.6, 1.8, 0.5)):  # boiled over: flat runs widening from the rim
        e = A3(math.cos(a), math.sin(a), 0)
        f.add(Ellipsoid(c + e * 2.95 + UP * (RIM + 0.05), (0.62, w * 1.7, 0.5), np.stack([e, np.cross(UP, e), UP], 1)), k=0.15)
        Q = [c + e * (float(prof(z)) + 0.02) + UP * z for z in np.linspace(RIM - 0.3, RIM - 0.4 - ln, 7)]
        f.add(Tube(Q, w * np.array([1.0, 0.85, 0.72, 0.66, 0.68, 0.78, 0.86])), k=0.3)


def bone(f, a, b, r, k=0.05):
    """Long bone: shaft with two knuckles at each end."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    u, v, w = frame(b - a)
    f.add(Tube([a, (a + b) / 2, b], [r, r * 0.82 if not config.FDM else r, r]), k=k)
    for q, s in ((a, -1), (b, 1)):
        for e in (-1, 1):
            f.add(Sphere(q + v * e * r * 0.85 + w * s * r * 0.25, r * 1.18), k=0.1)


# ------------------------------------------------------------------ base dressing
def ground_ops(R_top):
    n1, n2 = Noise2(2.6, 31), Noise2(0.75, 32)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[..., :1], Y[..., :1]
        r = np.hypot(x, y)
        top = 0.22 + 0.13 * n1(x, y) + 0.07 * n2(x, y)
        ash = np.hypot(x - POT[0], y - POT[1])
        top = top - 0.2 * np.clip((4.6 - ash) / 1.0, 0, 1) + 0.2 * np.exp(-((ash - 4.7) / 0.5) ** 2)
        top = top - 0.5 * np.clip((r - R_top + 1.0) / 0.9, 0, 1) ** 2
        return np.maximum(0.7 * (Z - H - top), r - R_top - 1)
    ops = OpList()
    ops.add(Func(fn, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 1.0)))
    rng = np.random.default_rng(7)
    for x, y in ((-9.6, 2.6), (-8.4, 5.6), (-5.6, 8.6), (-1.4, 9.9), (2.2, 9.6), (9.8, 2.6), (-10.3, -1.4), (-2.2, 6.9), (10.3, 0.2)):  # grass
        for i in range(config.fdm_pick(6, 4)):
            a = 2 * math.pi * i / config.fdm_pick(6, 4) + rng.uniform(-0.4, 0.4)
            e = A3(math.cos(a), math.sin(a), 0)
            h = rng.uniform(1.3, 2.4)
            q = V(x, y, 0) + e * 0.3
            ops.add(Tube([q, q + e * 0.3 + UP * h * 0.6, q + e * 0.85 + UP * h], [config.fdm_pick(0.48, 0.6), config.fdm_pick(0.44, 0.58), config.fdm_pick(0.36, 0.55)]), 0.08)
    for x, y, s in ((-1.6, -4.3, 0.45), (-8.8, -3.4, 0.6), (3.7, 1.0, 0.5), (-6.4, 4.4, 0.65), (-0.8, 5.2, 0.45), (9.3, -5.9 + 4.2, 0.5)):
        ops.add(Ellipsoid(V(x, y, 0.25), (s * 1.2, s, s * 0.8), rot_matrix(0, 0, 40 * x)), 0.08)
    return ops.ops


def hearth_ops():
    ops = OpList()
    c = V(POT[0], POT[1], 0)
    for i, a in enumerate((0.35, 2.5, 4.35)):  # three stones under the pot
        e = A3(math.cos(a), math.sin(a), 0)
        L = Local(c + e * 2.75 + UP * 1.4, rot_matrix(6 * i - 6, 5, math.degrees(a) + 12 * i))
        n3 = Noise2(1.1, 40 + i)
        q = L.box((0, 0, 0), (1.15, 1.35, 1.85), 0.55)
        ops.add(q, 0.05)
        ops.add(L.ell((0.35, 0.2, 0.1), (1.2, 1.3, 1.5)), 0.25)
        if not config.FDM:
            ops.sub(L.cone((1.6, -0.9, 0.9), (1.45, 0.9, -0.5), 0.14), 0.1)
    for a, ln in ((-0.85, 5.0), (1.45, 4.0), (3.5, 4.7), (-2.75 + 1.2, 4.9)):  # logs pushed in from outside
        e = A3(math.cos(a), math.sin(a), 0)
        p, q = c + e * 0.3 + UP * 1.0, c + e * ln + UP * 0.75
        ops.add(Cone(p, q, 0.62, 0.72), 0.05)
        if not config.FDM:
            ops.sub(Torus(q + e * 0.68, e, 0.32, 0.1), 0.05)
    rng = np.random.default_rng(12)
    for i in range(config.fdm_pick(13, 9)):  # flames licking up the pot
        a = 2 * math.pi * (i + rng.uniform(-0.2, 0.2)) / config.fdm_pick(13, 9)
        e = A3(math.cos(a), math.sin(a), 0)
        s = A3(-e[1], e[0], 0)
        r, h = rng.uniform(1.4, 2.1), rng.uniform(2.9, 4.0)
        q = c + e * r + UP * 0.5
        ops.add(Tube(spline([q, q + e * 0.35 + UP * h * 0.4 + s * 0.35, q + e * 0.75 + UP * h * 0.75 - s * 0.2, q + e * 1.3 + UP * h + s * 0.2], 3),
                     np.interp(np.linspace(0, 1, 10), [0, 0.35, 1], [0.7, 0.75, config.fdm_pick(0.28, 0.5)])), 0.12)
    for i in range(10):  # embers
        a, r = 2.4 * i, rng.uniform(1.0, 3.6)
        ops.add(Sphere(c + A3(r * math.cos(a), r * math.sin(a), 0.25), rng.uniform(0.35, 0.6)), 0.06)
    return ops.ops


def skull_ops():
    """Ram's skull, picked clean, with curled horns; two gnawed bones."""
    ops = OpList()
    L = Local(V(-0.2, -9.0, 1.2), rot_matrix(-4, 4, 18), 0.92)
    ops.add(L.ell((0, 0.6, 0.35), (1.15, 1.25, 1.0)))
    ops.add(L.cone((0, 0, 0.1), (0, -2.0, -0.5), 0.92, 0.55), 0.3)
    for sx in (-1, 1):
        ops.sub(L.ell((sx * 0.78, -0.35, 0.45), (0.42, 0.45, 0.42)), 0.08)
        if not config.FDM:
            ops.sub(L.cone((sx * 0.18, -2.35, -0.1), (sx * 0.22, -1.7, 0.2), 0.16), 0.05)
        P = []
        for t in np.linspace(0, 1, 15):
            a = 0.6 + 5.0 * t
            r = 1.25 - 0.45 * t
            P.append(L.p((sx * (0.75 + 1.15 * t), 1.0 + r * math.sin(a) * 0.9 - 0.4, 0.35 + r * math.cos(a) * 0.9)))
        rr = np.linspace(0.62, config.fdm_pick(0.34, 0.5), 15)
        ops.add(Tube(P, rr), 0.08)
        if not config.FDM:
            for p, r, q in zip(P[1:-1:2], rr[1:-1:2], P[2::2]):
                ops.add(Torus(p, _n(q - p), r * 0.92, 0.17), 0.05)
    bone(ops, V(-9.4, -4.6, 0.6), V(-10.1, -1.6 - 0.6, 0.6), 0.45)
    bone(ops, V(2.6, -9.9, 0.65), V(4.9, -9.6, 0.65), 0.48)
    return ops.ops


def dog_ops():
    """Scruffy camp dog sitting up, nose toward the ladle, one paw lifted."""
    ops = OpList()
    L = Local(DOG, rot_matrix(0, 0, 14), 1.06)  # local +x is forward
    lt = config.fdm_pick(0.44, 0.55)
    ops.add(L.ell((-1.3, 0, 1.35), (1.45, 1.35, 1.3)))
    ops.add(L.cone((-1.0, 0, 1.8), (0.55, 0, 3.3), 1.3, 1.2), 0.5)
    ops.add(L.ell((0.75, 0, 3.1), (0.95, 1.05, 1.25)), 0.4)
    ops.add(L.cone((0.6, 0, 3.9), (1.05, 0, 5.2), 0.95, 0.75), 0.4)
    for s in (-1, 1):
        ops.add(L.ell((-0.75, s * 1.05, 1.15), (1.25, 0.62, 1.05), rot_matrix(0, -20, 0)), 0.2)  # thigh
        ops.add(L.cone((-1.3, s * 1.2, 0.4), (0.65, s * 1.3, 0.38), 0.42, 0.45), 0.15)
        ops.add(L.ell((0.8, s * 1.3, 0.36), (0.6, 0.48, 0.4)), 0.12)
    ops.add(Tube([L.p(p) for p in ((0.75, 0.6, 2.8), (1.05, 0.6, 1.5), (1.15, 0.6, 0.4))], [0.62, lt, lt]), 0.2)
    ops.add(L.ell((1.4, 0.6, 0.35), (0.62, 0.48, 0.4)), 0.12)
    ops.add(Tube([L.p(p) for p in ((0.8, -0.65, 2.8), (1.75, -0.7, 2.35), (2.2, -0.7, 2.95))], [0.62, config.fdm_pick(lt, 0.6), config.fdm_pick(lt, 0.6)]), 0.2)  # lifted paw
    ops.add(L.ell((2.35, -0.7, 3.15), (0.48, 0.48, 0.5)), 0.12)
    ops.add(Tube([L.p(p) for p in ((-2.3, 0, 0.9), (-3.1, 0.3, 0.85), (-3.6, 0.7, 1.7), (-3.4, 0.9, 2.7))], [0.6, 0.62, 0.68, lt]), 0.2)  # tail
    # head thrown back
    M = Local(L.p((1.2, 0, 5.6)), L.R @ rot_matrix(0, -26, -22), 1.28)
    ops.add(M.ell((0, 0, 0), (1.12, 1.0, 0.98)), 0.25)
    ops.add(M.cone((0.5, 0, -0.12), (1.75, 0, -0.1), 0.72, 0.52), 0.2)
    ops.add(M.cone((0.3, 0, -0.6), (1.35, 0, -1.05), 0.5, 0.36), 0.12)  # open jaw
    ops.add(M.sphere((2.15, 0, 0.2), 0.34), 0.06)
    ops.add(Tube([M.p(p) for p in ((0.8, 0, -0.65), (1.65, -0.1, -0.85), (1.95, -0.25, -1.45))], [0.4, 0.42, 0.46]), 0.06)  # tongue
    for s in (-1, 1):
        ops.sub(M.sphere((0.88, s * 0.52, 0.38), 0.27), 0.08)
        ops.add(M.sphere((0.76, s * 0.5, 0.36), 0.26), 0.02)
        ops.add(M.cone((0.65, s * 0.45, 0.78), (0.95, s * 0.75, 0.62), config.fdm_pick(0.22, 0.36)), 0.1)  # pleading brow
        ear = [(-0.25, s * 0.7, 0.65), (-0.5, s * 1.25, 0.6), (-0.65, s * 1.4, -0.15), (-0.5, s * 1.35, -0.85)]
        ops.add(Tube([M.p(p) for p in ear], [config.fdm_pick(0.42, 0.5), config.fdm_pick(0.46, 0.52), 0.52, config.fdm_pick(0.36, 0.46)]), 0.15)
    # scruff
    rng = np.random.default_rng(3)
    n = config.fdm_pick(46, 20)
    for i in range(n):
        t, a = rng.uniform(0, 1), rng.uniform(-2.3, 2.3)
        spine = A3(*[np.interp(t, [0, 0.45, 0.75, 1], c) for c in ((-1.6, -0.2, 0.55, 0.85), (0, 0, 0, 0), (1.7, 2.6, 3.5, 4.9))])
        rad = np.interp(t, [0, 0.45, 0.75, 1], [1.2, 1.22, 1.08, 0.82])
        back = A3(-0.75, 0, 0.65)
        o = back * math.cos(a) + A3(0, 1, 0) * math.sin(a)
        q = spine + o * rad * 0.92
        d = A3(-0.35, 0, -0.95) + rng.normal(size=3) * 0.2
        ops.add(Tube([L.p(q), L.p(q + o * 0.22 + d * 0.35), L.p(q + o * 0.18 + d * 0.95)], [config.fdm_pick(0.34, 0.5), config.fdm_pick(0.32, 0.5), config.fdm_pick(0.17, 0.42)]), 0.07)
    ops.add(Torus(L.p((0.85, 0, 4.55)), L.R @ _n((0.35, 0, 1)), 0.92, config.fdm_pick(0.3, 0.36)), 0.06)  # rope collar
    return ops.ops


def block_ops():
    """Chopping block behind him: a joint of mutton, an onion and knife scars."""
    ops = OpList()
    c = V(6.6, 5.6, 0)
    R, h = 2.75, 3.3

    def log(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = X - c[0], Y - c[1], Z - c[2]
        th, r = np.arctan2(y, x), np.hypot(x, y)
        bark = config.fdm_pick(0.13, 0.05) * np.sin(17 * th + 1.2 * np.sin(1.5 * z)) + 0.1 * np.sin(3 * th)
        flare = 0.45 * np.clip(1 - z / 1.4, 0, 1) ** 2
        rings = 0.07 * np.cos(2 * math.pi * r / 0.8) * np.clip((R - 0.5 - r) / 0.3, 0, 1) * config.fdm_pick(1, 0)
        return smax((r - R - bark - flare) * 0.8, np.maximum(z - h - rings, -0.4 - z), 0.15)
    ops.add(Func(log, c + A3(-3.5, -3.5, -0.4), c + A3(3.5, 3.5, h + 0.15)))
    for a, b in (((-1.8, -1.2), (-0.2, -1.9)), ((-2.0, 0.2), (-1.0, -1.2))):
        ops.sub(Cone(c + A3(*a, h + 0.05), c + A3(*b, h + 0.05), config.fdm_pick(0.15, 0.12)), 0.03)
    t = c + UP * h
    ops.add(Union([Ellipsoid(t + A3(0.75, 0.5, 1.0), (1.55, 1.2, 1.15), rot_matrix(0, 12, 25)), Cone(t + A3(-0.2, 0.0, 0.95), t + A3(-1.5, -0.6, 0.85), 0.85, 0.5)], 0.4), 0.06)  # leg of mutton
    ops.sub(Torus(t + A3(1.95, 1.05, 0.9), _n((0.9, 0.42, -0.1)), 0.62, 0.13), 0.08)  # cut face: fat round the lean
    bone(ops, t + A3(-1.3, -0.5, 0.85), t + A3(-2.7, -1.15, 0.8), config.fdm_pick(0.4, 0.58))
    q = t + A3(0.7, -1.55, 0.65)  # onion
    ops.add(Ellipsoid(q, (0.8, 0.8, 0.72)), 0.05)
    ops.add(Tube([q + UP * 0.5, q + A3(0.05, 0, 1.0), q + A3(0.25, -0.1, 1.45)], [config.fdm_pick(0.42, 0.6), config.fdm_pick(0.32, 0.58), config.fdm_pick(0.3, 0.55)]), 0.15)
    return ops.ops


def build(seed=1850):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 28.5), config.vox(config.fdm_pick(0.115, 0.12)))
    legs(f)
    clothes(f)
    cleaver(f)
    pouch(f)
    arms(f)
    head(f)
    ladle(f)
    pot(f)
    X, Y, Z = f.grid()
    f.d = np.maximum(np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)), np.sqrt(X ** 2 + Y ** 2) - R + 0.1).astype(np.float32)
    f.fill_voids()
    m = f.to_manifold()
    g = field_from_ops(ground_ops(R_top) + hearth_ops() + skull_ops() + dog_ops() + block_ops(), config.vox(config.fdm_pick(0.115, 0.12)), pad=0.63)
    X, Y, Z = g.grid()
    rim = np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 1.0, R_top - 0.1, R - 0.1)
    g.d = np.maximum(np.maximum(g.d, (H - 0.6) - np.broadcast_to(Z, g.d.shape)), rim).astype(np.float32)
    g.fill_voids()
    out = bevel_base(META["diam"]) + g.to_manifold() + m
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the bandanna above the base top."""
    return float((HEAD_C + HEAD_R @ A3(0, 0.3, 2.54) * HS)[2] - H)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/camp_cook.py",
#  "items": [
#   {"id": "detail:camp_cook", "name": "Camp Cook", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/camp_cook.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland"],
#     "features": ["bandanna", "begging dog", "cooking fire", "huge belly", "mutton bones", "ram skull", "tusks"],
#     "gear": ["cauldron", "chopping block", "cleaver", "ladle", "salt pouch"],
#     "pose": ["bellowing at a begging dog, ladle raised, one arm round the pot"],
#     "race": ["half-orc"],
#     "role": ["cook"],
#     "weapons": ["cleaver"]}}
#  ]}
# ///

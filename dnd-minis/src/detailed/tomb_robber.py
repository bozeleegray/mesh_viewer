"""Tomb Robber (#1756), Small NPC, 25 mm base: a goblin woman on tiptoe at an altar plinth, lifting a cat idol off its
plate with her left hand while the right lowers a bag of sand into its place, tongue between her teeth.

She is modelled facing -Y with the plinth dead ahead, and the finished figure is turned `TURN` degrees about the middle
of the base, so that the front view shows her, the idol and the bag side by side.

Head: a long-nosed goblin face with wide eyes, brows raised, under an oversized pith cap tipped back off the brow, with a
band, seams, a stitched patch and a dart from an earlier trap still stuck in it. A braid hangs down her back.

Clothes: loose shirt with rolled sleeves, an open leather vest, baggy breeches tied at the knee, cloth wraps round the shins.
Gear: rope wound round the body from the right shoulder to the left hip, tool belt with buckle, pouch and grapnel,
a pry bar pushed through the belt behind.

Base (temple floor): worn flagstones under drifted sand, a carved plinth with a relief on each side, a raised
pressure plate just short of her toes, a half-buried skull, a lit torch stood in a broken jar.

Townsfolk NPC; the SRD has no tomb robber, so the base carries the Bandit stand-in (HP 11).

Conventions: millimetres, Z up, x > 0 is her left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, field_from_ops, rot_matrix, smax
from detailed.biped import grad, rope_ops, strap
from detailed.canine import _n
from detailed.cultist import fold_path
from detailed.folk import Torus
from detailed.goblin_scimitar import foot_ops, grip_hand_ops
from detailed.human import Diff, Union, two_bone
from detailed.undead import Tube, skull_ops, spline

META = {"name": "Tomb Robber", "diam": 25.0, "size": "S", "height": 19.7, "color": (150, 122, 84)}
TAGS = {"category": "npc", "race": "goblin", "creature_type": "humanoid", "role": "tomb robber",
        "weapons": ["pry bar"], "gear": ["cat idol", "sandbag", "rope", "grapnel", "torch", "belt", "pouch"], "armor": "leather",
        "features": ["goblin woman", "pith cap", "pointed ears", "braid", "tongue out", "carved plinth", "pressure plate", "skull"],
        "pose": "on tiptoe, swapping an idol for a bag of sand"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
TURN = 35.0
FLOOR = 0.4  # flagstone tops above the base top
CROWN = None
fp = config.fdm_pick
rf = config.r_feature


def V(x, y, z):
    return np.array([x, y, H + z], float)


PLINTH = V(0, -5.3, FLOOR)
TOP = 7.75  # plinth top above FLOOR
PELVIS = V(0, 3.5, 8.0)
T = Local(PELVIS, rot_matrix(27, 0, 0))
HEAD = Local(V(0.1, -0.5, 15.2), rot_matrix(3, 0, 6), 1.08)
BAG_HAND = V(-1.15, -5.0, FLOOR + TOP + 3.1)
IDOL_HAND = V(3.55, -4.3, FLOOR + TOP + 2.7)


# ------------------------------------------------------------------ body and clothes
def trunk():
    return Union([T.ell((0, 0.15, 0.0), (1.85, 1.5, 1.25)), T.ell((0, -0.15, 1.5), (1.6, 1.4, 1.3)),
                  T.ell((0, -0.05, 3.0), (1.9, 1.5, 1.6)), T.ell((0, 0.35, 3.9), (1.85, 1.25, 1.0))], 0.6)


def on_trunk(f, z, deg, t_max=4.0):
    """Surface point and normal at torso height z, deg from the front toward her left."""
    a = math.radians(deg)
    q = f.surface_point(T.p((0, 0.1, z)), T.R @ np.array([math.sin(a), -math.cos(a), 0]), t_max=t_max)
    return q, grad(f, q)


def surf(q, n):
    """Local frame on a surface: y outward, z along the trunk."""
    n = _n(n)
    t = _n(np.cross(T.R[:, 2], n))
    return Local(q, np.stack([-t, n, np.cross(-t, n)], 1))


def legs(f):
    """Baggy breeches tied below the knee, bare shins with cloth wraps, long feet up on the toes."""
    for hip, ankle, side, pole, fwd in ((T.p((-0.85, 0.2, -0.75)), V(-1.5, 2.3, 2.6), -1, (-0.45, -1, 0.1), (-0.12, -1)),
                                        (T.p((0.85, 0.2, -0.75)), V(1.75, 6.3, 2.7), 1, (0.5, -1, 0.1), (0.3, -1))):
        K, A = two_bone(hip, ankle, 3.6, 3.6, pole)
        d = _n(A - K)
        f.add(Union([Cone(hip, K, 1.4, 1.1), Cone(K, K + d * 0.7, 1.1, 1.0), Cone((hip + K) / 2 + UP * -0.25, K, 1.3, 1.05)], 0.5), k=0.35)
        tie = K + d * 0.95
        f.add(Torus(tie, d, 0.72, fp(0.26, 0.36)), k=0.12)
        b = _n(np.cross(d, UP))
        out = _n(np.cross(b, d))
        for i in range(fp(8, 0)):  # gathers above the tie
            a = i * math.pi / 4
            r = b * math.cos(a) + out * math.sin(a)
            f.sub(Cone(tie - d * 0.2 + r * 1.02, tie - d * 1.35 + r * 1.3, 0.16, 0.08), k=0.16)
        for s0, tilt in ((0.3, 0.3), (0.62, -0.25)):  # drag folds behind the knee and on the thigh
            c = hip + (K - hip) * s0
            aa = np.linspace(-1.4, 1.4, 11)
            u = _n(K - hip)
            m = _n(np.cross(u, (1, 0, 0)))
            w = np.cross(u, m)
            fold_path(f, [c + u * tilt * a for a in aa], [m * math.cos(a) + w * math.sin(a) for a in aa], 0.3, 0.2, 0.2, t_max=2.2)
        calf = K + d * 1.7 - out * 0.12
        f.add(Union([Cone(K + d * 0.6, calf, 0.62, 0.74), Cone(calf, A, 0.74, fp(0.5, 0.58))], 0.3), k=0.08)
        for i, t in enumerate(np.linspace(0.62, 0.95, 4)):
            c = K + (A - K) * t
            f.add(Torus(c, _n(d + b * (0.28 if i % 2 else -0.2)), 0.56 - 0.12 * (t - 0.6), fp(0.2, 0.3)), k=0.07)
        body, det = foot_ops(A, fwd, H + FLOOR, side, heel_lift=1.35, s=1.12, shin=-d)
        f.apply_ops(body + det)
        if config.FDM:
            q = _n((*fwd, 0))
            f.add(Cone(A - UP * 0.2, np.array([*(A[:2] + q[:2] * 1.8), H + FLOOR + 0.5]), 0.6, 0.66), k=0.3)


def dress(f):
    """Shirt collar, open vest, rope, belt and tools. Laid on the trunk before the arms are added."""
    body = trunk()
    g = fp(0.34, 0.56)

    def vest(X, Y, Z):
        d = body(X, Y, Z)
        dx, dy, dz = X - T.c[0], Y - T.c[1], Z - T.c[2]
        x, y, z = (T.R[0, i] * dx + T.R[1, i] * dy + T.R[2, i] * dz for i in range(3))
        hem = 0.75 + 0.12 * np.sin(5 * x + 1)
        gap = np.where(y < 0, 0.5 + 0.14 * np.maximum(z - 1.0, 0) - np.abs(x), -9.0)  # open down the front
        return smax(smax(d - g, hem - z, 0.12), gap * 0.9, 0.12)
    lo, hi = body.bbox()
    f.add(Func(vest, lo - 0.6, hi + 0.6), k=0.03)
    if not config.FDM:  # stitching along the front edges
        for sx in (-1, 1):
            for z in np.arange(1.1, 3.9, 0.42):
                q, n = on_trunk(f, z, sx * (36 + 3 * z))
                f.sub(surf(q, n).ell((0, 0, 0), (0.2, 0.12, 0.07)), k=0.03)
    # belt and buckle
    ring = [on_trunk(f, 0.35 - 0.12 * math.cos(math.radians(a)), a) for a in range(0, 360, 15)]
    strap(f, ring, 0.72, fp(0.45, 0.55), k=0.04, closed=True)
    q, n = on_trunk(f, 0.3, 0)
    L = surf(q, n)
    buckle = L.box((0, 0.05, 0), (0.85, 0.3, 0.7), 0.12)
    f.add(buckle if config.FDM else Diff(buckle, L.box((0, 0.4, 0), (0.42, 0.24, 0.3), 0.06), 0.03), k=0.03)
    # rope wound round the body: right shoulder to left hip
    r = fp(0.33, 0.54)
    nrm = _n((-0.72, 0, 0.62)) * -1
    e1, e2 = _n(np.cross(nrm, (0, 1.0, 0))), np.array([0, 1.0, 0])
    for j in range(2):
        c = np.array([0.05, 0.1, 2.75]) + nrm * (j - (2 - 1) / 2) * r * 2.05
        P = []
        for a in np.linspace(0, 2 * math.pi, 49):
            q = f.surface_point(T.p(c), T.R @ (e1 * math.cos(a) + e2 * math.sin(a)), t_max=5.0)
            P.append(q)
        P = np.array(P[:-1])
        P = sum(np.roll(P, s, 0) for s in (-2, -1, 0, 1, 2)) / 5  # taut: bridges the hollows
        cen = P.mean(0)
        P = np.array([p + _n(p - cen) * r * 0.6 for p in P] + [P[0] + _n(P[0] - cen) * r * 0.6])
        rope = [("add", Tube(P, [r * fp(0.86, 1.0)] * len(P)), 0.03)]
        if not config.FDM:
            rope += rope_ops(P, r)
        f.apply_ops(rope)


def tools(f):
    """Pouch on the right hip, grapnel on the left, pry bar through the belt behind."""
    q, n = on_trunk(f, -0.15, -72)
    L = surf(q + _n(n) * 0.35, n)
    f.add(L.box((0, 0, -0.45), (0.85, 0.65, 0.85), 0.35), k=0.05)
    f.add(L.box((0, 0.2, 0.0), (0.95, 0.62, 0.42), 0.22), k=0.03)
    f.add(L.ell((0, 0.85, -0.3), (0.26, 0.22, 0.26)), k=0.03)
    # grapnel: shank, ring and three flukes, hung at the left hip
    q, n = on_trunk(f, 0.1, 82)
    n = _n(n * np.array([1, 1, 0]))
    G = Local(q + n * 0.55 - UP * 0.3, np.stack([np.cross(n, UP), n, UP], 1))
    r = fp(0.34, 0.55)
    f.add(G.cone((0, 0, 0.6), (0, 0, -1.9), r), k=0.05)
    f.add(Torus(G.p((0, 0.1, 0.75)), G.R[:, 0], 0.55, fp(0.33, 0.54)), k=0.05)
    for a in (90, 205, 335):
        t = math.radians(a)
        d = np.array([math.cos(t), math.sin(t), 0])
        Q = spline([G.p((0, 0, -1.6)), G.p(d * 0.6 + (0, 0, -2.2)), G.p(d * 1.35 + (0, 0, -1.8)), G.p(d * 1.55 + (0, 0, -0.95))], 5)
        f.add(Tube(Q, np.linspace(r, fp(0.34, 0.56), len(Q))), k=0.05)
    # pry bar: a slightly flattened bar, a hooked claw above, a chisel end below
    r = fp(0.42, 0.56)
    a, b = T.p((2.5, 1.75, -1.7)), T.p((-2.2, 2.05, 2.6))
    u = _n(b - a)
    o = _n(np.cross(np.cross(u, T.R[:, 1]), u))
    Q = spline([a, (a + b) / 2, b, b + u * 0.75 + o * 0.25, b + u * 0.95 + o * 0.95, b + u * 0.45 + o * 1.55], 5)
    f.add(Tube(Q, [r] * len(Q)), k=0.04)
    f.add(Box(a - u * 0.35, (0.62, fp(0.34, 0.54), 0.8), 0.2, np.stack([np.cross(o, u), o, u], 1)), k=0.1)
    e = b + u * 0.45 + o * 1.55
    f.add(Cone(e, e - u * 0.3 + o * 0.2, fp(0.46, 0.6)), k=0.08)
    m = T.p((0.35, 1.75, 0.35))
    f.add(Box(m, (0.55, 0.75, 0.5), 0.25, T.R), k=0.12)  # belt loop


ARMS = {}


def arms(f):
    """Loose sleeves rolled above the elbow, sinewy forearms, bracers of cloth."""
    for sx, hand, pole in ((-1, BAG_HAND, (-0.9, 0.3, -0.35)), (1, IDOL_HAND, (0.95, 0.35, -0.5))):
        S = T.p((sx * 1.75, 0.1, 3.95))
        wrist = hand + (np.array([-0.35, 0.95, 0.25]) if sx < 0 else np.array([0.1, 0.95, -0.25]))
        E, W = two_bone(S, wrist, 3.6, 3.7, pole)
        ARMS[sx] = (S, E, W, hand)
        u, d = _n(E - S), _n(W - E)
        cuff = S + u * 2.75
        f.add(Union([Cone(S, cuff, 1.12, 0.92), Cone(S + u * 1.3 - UP * 0.2, cuff - UP * 0.15, 0.98, 0.95)], 0.4), k=0.4)
        f.add(Torus(cuff, u, 0.72, fp(0.34, 0.4)), k=0.06)  # rolled cuff
        inn = _n(np.cross(u, (0.3, 0.2, 1)))
        w = np.cross(u, inn)
        for t in (0.9, 1.7):
            aa = np.linspace(-2.2, 1.6, 13)
            fold_path(f, [S + u * (t + 0.18 * math.sin(2 * a)) for a in aa], [inn * math.cos(a) + w * math.sin(a) for a in aa], 0.27, 0.18, 0.16, t_max=2.2)
        mid = E + d * 1.1
        f.add(Union([Cone(cuff - u * 0.3, E, 0.62, 0.6), Cone(E, mid, 0.6, 0.72), Cone(mid, W, 0.72, fp(0.5, 0.6))], 0.2), k=0.05)
        f.add(Ellipsoid(E - _n(d - u) * 0.35, (0.36, 0.36, 0.36)), k=0.15)
        for i in range(3):
            f.add(Torus(E + d * (2.15 + 0.42 * i), _n(d + UP * (0.25 if i % 2 else -0.2)), 0.5, fp(0.2, 0.28)), k=0.08)


# ------------------------------------------------------------------ hands and what they hold
def bag(f):
    """Sandbag lowered onto the plate, held by its tied neck."""
    S, E, W, hand = ARMS[-1]
    c = np.array([hand[0], hand[1], H + FLOOR + TOP + 1.42])
    f.add(Union([Ellipsoid(c, (1.62, 1.55, 1.25)), Ellipsoid(c - UP * 0.45, (1.78, 1.68, 0.95)), Ellipsoid(c + (0.5, -0.3, 0.1), (1.2, 1.2, 1.0)),
                 Cone(c + UP * 0.6, hand - UP * 0.35, 1.05, 0.5)], 0.45), k=0.02)
    for i in range(10):  # gathers running down from the neck
        a = 2 * math.pi * (i + 0.3) / 10
        d = np.array([math.cos(a), math.sin(a), 0])
        aa = np.linspace(0.95, 0.1 + 0.25 * (i % 2), 7)
        fold_path(f, [c + UP * 1.35 * t for t in aa], [d + UP * 0.25 * t for t in aa], 0.2, 0.1, 0.12, t_max=2.4)
    for i in range(0 if config.FDM else 8):  # stitched side seam
        a = math.radians(-110 + 9 * math.sin(i))
        z = -0.8 + 0.22 * i
        q = f.surface_point(c + UP * z, np.array([math.cos(a), math.sin(a), 0]), t_max=2.6)
        if q is not None:
            f.add(Ellipsoid(q, (0.26, 0.13, 0.09)), k=0.03)
    f.add(Torus(hand - UP * 0.85, UP, 0.58, fp(0.24, 0.34)), k=0.05)  # cord
    for i in range(6):  # ruffled mouth of the bag above the fist
        a = 2 * math.pi * i / 6
        d = np.array([math.cos(a), math.sin(a), 0])
        f.add(Cone(hand + UP * 0.5, hand + UP * (1.3 + 0.12 * (i % 2)) + d * 0.72, 0.45, fp(0.36, 0.52)), k=0.12)
    f.sub(Ellipsoid(hand + UP * 1.7, (0.5, 0.5, fp(0.5, 0.3))), k=0.12)
    f.apply_ops(grip_hand_ops(hand, UP, _n((W - hand) * np.array([1, 1, 0.2])), fp(0.52, 0.5), a1=220.0))
    f.add(Cone(W, hand + _n(W - hand) * 0.7, fp(0.5, 0.6), 0.6), k=0.2)


def idol(f):
    """Cat idol on a round foot, resting on her palm with the fingers curled up round it."""
    S, E, W, hand = ARMS[1]
    fwd = _n((hand - W) * np.array([1, 1, 0]))
    sd = np.cross(UP, fwd)  # toward her left
    f.add(Ellipsoid(hand + UP * -0.05, (0.95, 1.05, 0.5), np.stack([np.cross(fwd, UP), fwd, UP], 1)), k=0.2)
    f.add(Cone(W, hand - UP * 0.05 - fwd * 0.4, fp(0.52, 0.6), 0.6), k=0.25)
    c = hand + UP * 0.35
    L = Local(c, rot_matrix(0, 0, 14), fp(1.12, 1.25))
    for z0, z1, r in ((0.0, 0.42, 1.12), (0.36, 0.72, 0.98)):
        f.add(Func(lambda X, Y, Z, z0=z0, z1=z1, r=r: smax(np.hypot(X - c[0], Y - c[1]) - r * 1.12, np.maximum(c[2] + z0 * 1.12 - Z, Z - c[2] - z1 * 1.12), 0.08),
                   c - 1.5 + UP * 1.0, c + 1.5), k=0.03)
    # seated cat: haunches, upright chest, straight forelegs, long neck, big ears, tail round the foot
    f.apply_ops([("add", L.ell((0, 0.28, 1.25), (0.86, 0.82, 0.8)), 0.04), ("add", L.cone((0, 0.12, 1.5), (0, -0.12, 2.55), 0.7, 0.52), 0.3),
                 ("add", L.cone((0, -0.12, 2.5), (0, -0.14, 3.1), 0.42, 0.42), 0.2), ("add", L.ell((0, -0.2, 3.52), (0.74, 0.7, 0.62)), 0.12),
                 ("add", L.ell((0, -0.82, 3.34), (0.34, 0.3, 0.24)), 0.12)])
    for sx in (-1, 1):
        f.apply_ops([("add", L.cone((sx * 0.33, -0.42, 2.2), (sx * 0.33, -0.6, 0.85), fp(0.34, 0.46), fp(0.32, 0.46)), 0.08),
                     ("add", L.ell((sx * 0.33, -0.75, 0.82), (0.29, 0.34, 0.2)), 0.05),
                     ("add", L.ell((sx * 0.66, 0.2, 1.2), (0.36, 0.7, 0.62)), 0.08),
                     ("add", L.cone((sx * 0.38, -0.12, 3.8), (sx * 0.58, -0.08, fp(4.28, 4.25)), 0.48, fp(0.26, 0.38)), 0.08)])
        if not config.FDM:
            f.sub(L.ell((sx * 0.5, -0.5, 4.1), (0.15, 0.17, 0.22)), k=0.05)
            f.sub(L.ell((sx * 0.32, -0.85, 3.6), (0.17, 0.14, 0.09)), k=0.03)
    f.add(Torus(L.p((0, -0.13, 2.72)), L.R @ _n((0, -0.15, 1)), 0.52, fp(0.2, 0.26)), k=0.04)  # collar
    f.add(L.ell((0, -0.68, 2.45), (0.24, 0.2, 0.28)), k=0.05)  # pendant
    Q = spline([L.p(q) for q in ((0.2, 1.0, 0.95), (0.85, 0.6, 0.9), (1.0, -0.1, 0.88), (0.7, -0.6, 0.86))], 5)
    f.add(Tube(Q, [fp(0.3, 0.44)] * len(Q)), k=0.05)
    angs, r = fp(((-42, 1.0), (-12, 1.08), (18, 1.06), (47, 0.92)), ((-42, 1.0), (4, 1.08), (48, 0.98))), fp(0.34, 0.56)
    for a, ln in angs + ((128, 0.92),):  # fingers, then the thumb on the inner side
        t = math.radians(a)
        d = fwd * math.cos(t) + sd * math.sin(t)
        Q = spline([hand + d * 0.45, hand + d * 1.35 + UP * 0.02, hand + d * 1.66 + UP * 0.62 * ln, hand + d * 1.42 + UP * 1.35 * ln], 5)
        rr = np.interp(np.linspace(0, 1, len(Q)), [0, 0.34, 0.5, 0.67, 1], [r * 1.1, r * 1.15, r, r * 1.08, r * fp(0.92, 1.0)])
        f.add(Tube(Q, rr), k=0.07)


# ------------------------------------------------------------------ head
def ear_ops(L, sx):
    """Long ear swept out under the brim: a cupped leaf with a rolled rim, a notch in the left one, a ring in the right."""
    a, tip = np.array([sx * 1.75, 0.25, -0.1]), np.array([sx * 5.5, 1.75, 0.15])
    e = _n(tip - a)
    n = _n(np.array([0, -1.0, 0.25]) - e * (np.array([0, -1.0, 0.25]) @ e))
    s = np.cross(n, e)
    s = s if s[2] > 0 else -s
    ln = float(np.linalg.norm(tip - a))
    t = fp(0.5, 0.62)
    W = lambda u, v=0.0, w=0.0: a + e * u * ln + s * v + n * w  # noqa: E731
    hw = lambda u: np.interp(u, [0, 0.25, 0.5, 0.8, 1], [0.7, 1.12, 0.92, 0.42, 0.12])  # noqa: E731
    M = np.stack([e, s, n], 1)
    leaf = [L.ell(W(0.3), (1.5, 1.0, t), M), L.ell(W(0.5), (1.45, 0.72, t), M), L.cone(W(0.55), W(1), 0.5, fp(0.34, 0.56))]
    for v in (-1, 1):
        Q = [L.p(W(u, v * hw(u) * 0.92, 0.12)) for u in np.linspace(0.02, 1, 14)]
        leaf.append(Tube(Q, np.linspace(fp(0.36, 0.58), fp(0.34, 0.56), 14)))
    cuts = [L.ell(W(0.36, 0, 0.62), (1.35, 0.58, fp(0.42, 0.2)), M)]
    if sx > 0 and not config.FDM:
        cuts.append(L.sphere(W(0.6, -hw(0.6) - 0.1), 0.42))
    ops = [("add", L.ell(a, (0.8, 0.7, 0.75)), 0.3), ("add", Diff(Union(leaf, 0.12), Union(cuts, 0), 0.1), 0.2)]
    if not config.FDM:
        ops.append(("add", L.cone(W(0.12, 0.1, 0.1), W(0.55, 0.12, 0.12), 0.22, 0.15), 0.1))
    if sx < 0:
        ops.append(("add", Torus(L.p(W(0.42, -hw(0.42) - 0.28, 0.1)), L.R @ e, 0.56, fp(0.33, 0.54)), 0.03))
    return ops


def head(f):
    global CROWN
    L = HEAD
    f.add(Cone(T.p((0, -0.1, 4.5)), L.p((0, 0.5, -1.2)), 0.95, 0.9), k=0.35)  # neck
    ops = [("add", L.ell((0, 0.4, 0.4), (2.0, 2.05, 1.75)), 0.1), ("add", L.ell((0, -0.75, -0.75), (1.35, 1.25, 0.95)), 0.5),
           ("add", L.ell((0, -1.35, -1.5), (0.62, 0.6, 0.42)), 0.4), ("add", L.ell((0, -0.45, 1.25), (1.75, 1.45, 1.2)), 0.4)]
    for sx in (-1, 1):
        ops += [("add", L.ell((sx * 1.15, -1.1, -0.5), (0.62, 0.6, 0.45)), 0.3),
                ("sub", L.ell((sx * 0.86, -2.05, 0.15), (0.72, 0.42, 0.66)), 0.2),
                ("add", L.ell((sx * 0.86, -1.48, 0.15), (0.66, 0.56, 0.64)), 0.03)]
        ops += ear_ops(L, sx)
    f.apply_ops(ops)
    for sx in (-1, 1):
        if not config.FDM:
            f.sub(L.ell((sx * 0.78, -2.06, 0.02), (0.2, 0.2, 0.23)), k=0.03)  # pupils, looking down at the plate
        for zm, zi, zo, r in ((0.78, 0.3, 0.42, 0.18), (-0.5, -0.1, 0.0, 0.17)):  # lids
            Q = spline([L.p((sx * 0.28, -1.8, zi)), L.p((sx * 0.86, -1.86, zm)), L.p((sx * 1.5, -1.3, zo))], 5)
            f.add(Tube(Q, [fp(r, r + 0.14)] * len(Q)), k=0.06)
        Q = spline([L.p((sx * 0.35, -1.85, 1.15)), L.p((sx * 0.85, -1.72, 1.36)), L.p((sx * 1.5, -1.22, 1.1))], 5)
        f.add(Tube(Q, np.linspace(fp(0.26, 0.36), fp(0.18, 0.3), len(Q))), k=0.08)  # brows, raised
    # long nose with a bump, drooping at the tip
    Q = spline([L.p((0, -1.6, 0.4)), L.p((0, -2.25, -0.05)), L.p((0, -2.95, -0.3)), L.p((0.03, -3.35, -0.72))], 6)
    f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.35, 0.7, 1], [0.28, 0.4, fp(0.44, 0.62), fp(0.34, 0.6)])), k=0.12)
    for sx in (-1, 1):
        f.add(L.ell((sx * 0.36, -2.3, -0.42), (0.27, 0.36, 0.24)), k=0.12)
        if not config.FDM:
            f.sub(L.ell((sx * 0.34, -2.5, -0.62), (0.1, 0.13, 0.09)), k=0.03)
    f.add(L.sphere((-0.3, -2.85, -0.05), 0.17), k=0.05)  # wart
    # mouth pressed shut in concentration, crooked, with the tongue out at the left corner and two lower fangs
    M = lambda x, dy=0.0, dz=0.0: L.p((x, -1.98 + 0.42 * x * x + dy, -1.2 + 0.16 * x + dz))  # noqa: E731
    xs = np.linspace(-1.0, 1.05, 9)
    f.sub(Tube([M(x) for x in xs], [fp(0.15, 0.12)] * 9), k=0.05)
    f.add(Tube([M(x, 0.05, -0.26) for x in xs[1:-1]], [fp(0.19, 0.24)] * 7), k=0.1)
    f.add(Tube([M(x, 0.08, 0.22) for x in xs[1:-1]], [fp(0.16, 0.22)] * 7), k=0.12)
    Q = spline([M(0.62, 0.25), M(0.68, -0.15, 0.0), M(0.76, -0.42, -0.24), M(0.82, -0.42, -0.58)], 5)
    f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.6, 1], [0.26, fp(0.34, 0.5), fp(0.34, 0.58)])), k=0.04)
    for x, h in ((-0.62, 0.55),) if not config.FDM else ():
        f.add(Cone(M(x, -0.06, -0.22), M(x, -0.16, h - 0.2), 0.19, 0.14), k=0.03)
    # hair: a fringe of locks from under the cap, the braid down her back
    rng = np.random.default_rng(1756)
    for a in list(np.linspace(-112, -62, 4)) + list(np.linspace(62, 112, 4)) + list(np.linspace(140, 220, 6)):
        t = math.radians(a)
        d = np.array([math.sin(t), -math.cos(t), 0])
        back = abs(((a + 180) % 360) - 180) > 120
        ln = (1.7 if back else 1.1) + rng.uniform(-0.2, 0.3)
        if 75 < abs(a) < 115:
            continue  # the ears
        p = np.array([0, 0.4, 0.8]) + d * np.array([1.85, 1.9, 0])
        Q = spline([L.p(p), L.p(p + d * 0.3 - UP * ln * 0.6), L.p(p + d * 0.15 - UP * ln * 1.25)], 4)
        f.add(Tube(Q, np.linspace(0.46, fp(0.34, 0.56), len(Q))), k=fp(0.1, 0.3))
    B = np.array(spline([L.p((0.2, 1.9, -0.3)), L.p((0.35, 2.9, -1.3)), L.p((0.75, 3.7, -2.7)), L.p((1.3, 4.5, -3.7)), L.p((1.9, 5.5, -4.0))], 8))
    n = len(B)
    f.add(Tube(B, np.linspace(0.62, 0.48, n)), k=0.25)
    for i, j in enumerate(range(2, n - 4, 3)):
        w = _n(B[j + 1] - B[j - 1])
        s = _n(np.cross(w, (0, 0.5, 1)))
        o = np.cross(s, w)
        for v in (-1, 1):
            ax = _n(w + s * -v * 0.75)
            f.add(Ellipsoid(B[j] + s * v * 0.3 + w * 0.2 * v, np.array([0.42, 0.5, 0.72]) * (1 - 0.012 * j) * fp(1, 1.1), np.stack([_n(np.cross(o, ax)), o, ax], 1)), k=0.05)
    f.add(Torus(B[-5], _n(B[-1] - B[-5]), 0.42, fp(0.24, 0.3)), k=0.04)
    w = _n(B[-1] - B[-4])
    for v in (-0.4, 0.0, 0.4):
        f.add(Cone(B[-4], B[-1] + w * 0.7 + np.array([v, 0, -0.1 - v * 0.3]), 0.42, fp(0.34, 0.56)), k=0.12)
    cap(f, L)


def cap(f, L):
    """Oversized pith cap, tipped back."""
    global CROWN
    K = Local(L.p((0, 0.75, 1.5)), L.R @ rot_matrix(-24, 4, 0), 1.08)
    t = fp(0.4, 0.6)

    def loc(X, Y, Z):
        dx, dy, dz = X - K.c[0], Y - K.c[1], Z - K.c[2]
        return ((K.R[0, i] * dx + K.R[1, i] * dy + K.R[2, i] * dz) / K.s for i in range(3))

    def dome(X, Y, Z):
        x, y, z = loc(X, Y, Z)
        rho = np.sqrt((x / 2.35) ** 2 + (y / 2.6) ** 2 + (np.maximum(z, 0) / 2.45) ** 2)
        a = np.arctan2(x, -y)
        seam = fp(0.1, 0.0) * np.clip(1 - np.abs(np.sin(3 * a)) * np.hypot(x, y) / 3 / 0.13, 0, 1)
        return smax((rho - 1) * 2.35 - seam, -0.35 - z, 0.1) * 0.8

    def brim(X, Y, Z):
        x, y, z = loc(X, Y, Z)
        a = np.arctan2(x, -y)
        r = np.hypot(x, y)
        inner = 1 / np.sqrt((np.sin(a) / 2.25) ** 2 + (np.cos(a) / 2.5) ** 2)
        w = 1.0 + 0.35 * np.cos(2 * a) - 0.12 * np.cos(a)  # longer before and behind
        u = np.clip((r - inner) / w, -1, 1.3)
        zc = 0.05 - 0.5 * np.maximum(u, 0) ** 1.5 * (0.7 + 0.3 * np.cos(2 * a)) + 0.08 * np.sin(5 * a + 1) * np.maximum(u, 0)
        side = smax(r - inner - w, np.abs(z - zc) - t - 0.05 * np.clip((u - 0.78) / 0.05, 0, 1), 0.25)
        return side * 0.82
    f.add(Func(brim, K.c - 4.8, K.c + 4.8), k=0.05)
    f.add(Func(dome, K.c - 3.1, K.c + 3.1), k=0.08)
    aa = np.linspace(0, 2 * math.pi, 61)
    for z, r in ((0.55, 0.26), (0.9, 0.24)) if not config.FDM else ((0.72, 0.42),):  # puggaree: a wound band
        q = math.sqrt(1 - (z / 2.45) ** 2)
        f.add(Tube([K.p((2.37 * q * math.sin(a), -2.62 * q * math.cos(a), z + 0.1 * math.sin(a))) for a in aa], [r * 1.08] * 61), k=0.06)
    f.add(K.ell((0, 0, 2.5), (0.5, 0.5, 0.32)), k=0.08)
    CROWN = float(K.p((0, 0, 2.82))[2] - H)
    # stitched patch on the right front, dart in the left side
    d = _n((-0.75, -0.75, 0.75))
    q = f.surface_point(K.c, K.R @ d, t_max=4)
    n = grad(f, q)
    M = np.stack([_n(np.cross(UP, n)), np.cross(n, _n(np.cross(UP, n))), n], 1)
    if not config.FDM:
        f.add(Box(q, (0.72, 0.62, 0.14), 0.1, M @ rot_matrix(0, 0, 14)), k=0.03)
        for i in range(8):
            a = i * math.pi / 4 + 0.2
            f.add(Ellipsoid(q + M @ np.array([0.72 * math.cos(a), 0.62 * math.sin(a), 0.1]), (0.13, 0.13, 0.13)), k=0.02)
    q = f.surface_point(K.c, K.R @ _n((0.7, 0.15, 0.8)), t_max=4)
    u = _n((0.8, 0.25, 0.75))
    f.add(Cone(q - u * 0.5, q + u * 2.6, fp(0.33, 0.52)), k=0.05)
    s1 = _n(np.cross(u, (0, 1, 0)))
    s2 = np.cross(u, s1)
    for v in (s1, -s1, s2, -s2):
        f.add(Union([Cone(q + u * 1.7, q + u * 1.75 + v * 0.55, fp(0.34, 0.56)), Cone(q + u * 2.75, q + u * 2.85 + v * 0.6, fp(0.34, 0.56)),
                     Cone(q + u * 1.75 + v * 0.55, q + u * 2.85 + v * 0.6, fp(0.34, 0.56)), Cone(q + u * 1.7 + v * 0.3, q + u * 2.8 + v * 0.3, fp(0.34, 0.56))], 0.05), k=0.04)


# ------------------------------------------------------------------ base dressing
def floor_ops(R_top, seed):
    """Square temple flagstones, worn and uneven, with sand drifted over them."""
    n1, n2, n3 = Noise2(3.4, seed), Noise2(0.8, seed + 1), Noise2(4.6, seed + 2)
    rng = np.random.default_rng(seed)
    lev = rng.uniform(-0.1, 0.1, (16, 16))

    def fn(X, Y, Z):
        row = np.floor((Y + 1.0) / 3.9)
        x = X / 4.6 + 0.5 * (row % 2) + 0.2
        col = np.floor(x)
        gap = np.minimum(np.minimum(x - col, col + 1 - x) * 4.6, np.minimum((Y + 1.0) / 3.9 - row, row + 1 - (Y + 1.0) / 3.9) * 3.9)
        e = np.clip(gap / 0.4, 0, 1)
        stone = FLOOR - 0.42 * (1 - e) ** 2 + (lev[row.astype(int) % 16, col.astype(int) % 16] + 0.05 * n1(X, Y) + fp(0.05, 0.0) * n2(X, Y)) * e
        # drifts: against the plinth, over the skull, in the jar's lee
        drift = -0.35 + 0.35 * n3(X, Y)
        for cx, cy, h, w in ((7.0, -3.2, 1.0, 2.6), (3.2, -7.6, 0.8, 1.9), (-6.6, 3.8, 0.75, 2.2), (4.0, 6.8, 0.5, 2.4)):
            drift = drift + h * np.exp(-((X - cx) ** 2 + (Y - cy) ** 2) / w ** 2)
        sand = FLOOR + drift + fp(0.06, 0.0) * np.sin(4.2 * (X * 0.8 + Y * 0.6) + 2.0 * n1(X, Y))
        top = np.maximum(stone, sand)
        r = np.sqrt(X * X + Y * Y)
        top = H + top - 0.7 * np.clip((r - R_top + 1.3) / 1.1, 0, 1) ** 2
        return np.maximum(0.7 * (Z - top), r - R_top - 1)
    return [("add", Func(fn, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 2.0)), 0.0)]


def plinth_ops():
    """Stepped altar plinth: battered shaft with a recessed panel and relief on each side, cavetto cornice, a slab with
    the raised plate the idol stood on."""
    P = Local(PLINTH, np.eye(3))
    zs = np.array([0, 0.95, 0.96, 1.6, 1.61, 5.9, 6.3, 6.75, 6.76, TOP - 0.2, TOP - 0.19, TOP])
    ws = np.array([3.2, 3.2, 2.85, 2.85, 2.5, 2.3, 2.45, 2.95, 3.0, 3.0, 1.0, 1.0])
    n = Noise3(1.1, 77)

    def shaft(X, Y, Z):
        x, y, z = np.abs(X - P.c[0]), np.abs(Y - P.c[1]), Z - P.c[2]
        w = np.interp(z, zs[:10], ws[:10])
        d = smax(x - w, y - w, 0.18)
        return smax(d * 0.75, np.maximum(-0.6 - z, z - TOP + 0.22), 0.12) + fp(0.035, 0.0) * n(X, Y, Z)
    ops = [("add", Func(shaft, P.p((-3.4, -3.4, -0.7)), P.p((3.4, 3.4, TOP + 0.2))), 0.0)]
    ops.append(("add", P.box((0, 0, TOP - 0.3), (1.95, 1.95, 0.42), 0.12), 0.03))  # plate
    ops.append(("sub", P.sphere((3.15, -3.15, TOP), 0.75), 0.12))  # chipped corners
    ops.append(("sub", P.sphere((-3.4, -3.2, 1.0), 0.7), 0.12))
    r = fp(0.2, 0.3)
    for k, yaw in enumerate((0, -90, 90)):  # front, her right, her left
        Q = Local(P.c, rot_matrix(0, 0, yaw))
        S = lambda x, z, o=0.0: Q.p((x, -(2.5 - 0.2 * (z - 1.6) / 4.3) + 0.24 - o, z))  # noqa: E731
        ops.append(("sub", Q.box((0, -2.55, 3.75), (1.75, 0.36, 1.85), 0.1), 0.05))
        if k == 0:  # an ankh between two reeds
            lp = [S(0.55 * math.sin(a), 4.75 + 0.68 * math.cos(a)) for a in np.linspace(0, 2 * math.pi, 21)]
            lines = [lp, [S(0, 4.1), S(0, 2.2)], [S(-0.8, 3.75), S(0.8, 3.75)]] + [[S(s * 1.3, 2.2), S(s * 1.3, 5.2)] for s in (-1, 1)]
        elif k == 1:  # the watching eye
            lid = [S(x, 4.2 + 0.75 * math.cos(x * 1.2)) for x in np.linspace(-1.3, 1.3, 13)]
            low = [S(x, 4.45 - 0.68 * math.cos(x * 1.2)) for x in np.linspace(-1.3, 1.3, 13)]
            lines = [lid, low, [S(-0.2, 3.7), S(-0.25, 2.2)], [S(0.2, 3.7), S(0.75, 2.5), S(1.2, 2.35), S(1.25, 2.85)], [S(-1.2, 5.3), S(0, 5.35), S(1.2, 5.25)]]
            ops.append(("add", Ellipsoid(S(0, 4.33), (0.42, 0.42, 0.42)), 0.03))
        else:  # sun disc over water
            lines = [[S(x, z + 0.2 * math.sin(4.2 * x)) for x in np.linspace(-1.35, 1.35, 19)] for z in (2.3, 3.0)]
            lines += [[S(0.95 * math.cos(a), 4.35 + 0.95 * math.sin(a)), S(1.3 * math.cos(a), 4.35 + 1.3 * math.sin(a))] for a in np.radians((0, 45, 90, 135, 180))] if not config.FDM else []
            ops.append(("add", Ellipsoid(S(0, 4.35), (0.42, 0.72, 0.72)), 0.03))
        for ln in lines:
            ops.append(("add", Tube(ln, [r * 1.15] * len(ln)), 0.05))
    return ops


def plate_ops():
    """Pressure plate: a slab proud of the floor in a clean joint, carved with a skull sign."""
    c = V(-5.35, -3.35, FLOOR)
    L = Local(c, np.eye(3))
    ops = [("sub", L.box((0, 0, 0.4), (1.95, 1.95, 0.75), 0.05), 0.05), ("add", L.box((0, 0, -0.2), (1.62, 1.62, 0.72), 0.14), 0.0),
           ("sub", L.box((0, 0, 0.6), (1.28, 1.28, 0.2), 0.05), 0.05)]
    ops += [("add", L.ell((0, 0.25, 0.36), (1.0, 0.82, 0.38)), 0.05), ("add", L.box((0, -0.65, 0.36), (0.52, 0.45, 0.32), 0.12), 0.12)]
    for sx in (-1, 1):
        ops.append(("sub", L.ell((sx * 0.42, 0.1, 0.75), (0.27, 0.3, 0.36)), 0.04))
    return ops


def torch_ops():
    """Lit torch stood in a broken jar."""
    c = V(-6.5, 3.3, FLOOR)
    L = Local(c, rot_matrix(0, 0, 0))
    zz = np.array([0.0, 0.5, 1.3, 2.2, 2.7, 3.0])
    rr = np.array([0.95, 1.35, 1.65, 1.35, 1.0, 1.1])

    def jar(X, Y, Z):
        x, y, z = X - c[0], Y - c[1], Z - c[2]
        r = np.hypot(x, y)
        a = np.arctan2(y, x)
        top = 2.75 - 0.75 * np.clip(np.cos(a + 1.2), 0, 1) + 0.16 * np.sin(4 * a)
        band = fp(0.08, 0.0) * np.clip(1 - ((z - 1.35) / 0.3) ** 2, 0, 1)
        return smax((r - np.interp(z, zz, rr) - band) * 0.8, np.maximum(-0.6 - z, z - top), 0.1)
    ops = [("add", Func(jar, c - (2.1, 2.1, 0.7), c + (2.1, 2.1, 3.3)), 0.0)]
    ops.append(("sub", L.ell((0, 0, 3.0), (0.95, 0.95, 0.7)), 0.08))
    a, b = L.p((0, 0, 0.5)), L.p((-0.35, 0.3, 6.0))
    u = _n(b - a)
    ops.append(("add", Cone(a, b, fp(0.48, 0.56), fp(0.52, 0.6)), 0.05))
    for i in range(4):
        ops.append(("add", Torus(b + u * (0.0 + 0.42 * i), _n(u + np.array([0.2 * (-1) ** i, 0.1, 0])), 0.55, 0.32), 0.08))
    ops.append(("add", Cone(b, b + u * 1.4, 0.75, 0.8), 0.1))
    t = b + u * 1.2
    hz = np.array([-0.3, 0.0, 0.7, 1.5, 2.6, 3.7, 4.7, 5.3])
    hr = np.array([0.6, 0.85, 1.3, 1.42, 1.12, 0.74, fp(0.4, 0.55), fp(0.3, 0.52)])

    def flame(X, Y, Z):
        z = np.clip(Z - t[2], hz[0], hz[-1])
        x, y = X - t[0] - 0.34 * np.sin(1.25 * z) * np.clip(z / 2, 0, 1), Y - t[1] - 0.22 * np.sin(1.1 * z + 1.5) * np.clip(z / 2, 0, 1)
        r0 = np.interp(z, hz, hr)
        w = np.cos(1.5 * (np.arctan2(y, x) - 0.75 * z))  # three tongues winding up the flame, with sharp valleys
        d = np.hypot(np.hypot(x, y), Z - t[2] - z) - r0 * (1 - fp(0.42, 0.28) * np.clip((r0 - 0.4) / 0.6, 0, 1) * (1 - np.abs(w)) ** 1.5)
        return 0.62 * d
    ops.append(("add", Func(flame, t - (2.2, 2.2, 0.9), t + (2.2, 2.2, 6.0)), 0.1))
    return ops


def skull_part():
    """Skull sunk to the cheekbones in the sand, tilted, looking up at the plinth."""
    R = rot_matrix(0, 0, -20) @ rot_matrix(-22, 12, 0)
    return skull_ops(V(7.7, -3.0, 1.6), R, s=fp(0.84, 0.9), jaw_open=0.0, teeth=not config.FDM)[0]


def build(seed=1756):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 22.5), config.vox(0.11))
    f.add(trunk())
    dress(f)
    legs(f)
    tools(f)
    arms(f)
    f.add(Torus(T.p((0, -0.1, 4.75)), T.R @ _n((0, -0.25, 1)), 1.05, fp(0.42, 0.56)), k=0.12)  # neckerchief
    q = T.p((0.1, -1.35, 4.3))
    f.add(Cone(q, q + (0.35, -0.35, -0.75), fp(0.4, 0.6), fp(0.34, 0.62)), k=0.1)
    f.add(Cone(q, q + (-0.4, -0.3, -0.65), fp(0.4, 0.6), fp(0.34, 0.62)), k=0.1)
    head(f)
    bag(f)
    idol(f)
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.fill_voids()
    m = f.to_manifold()
    gops = floor_ops(R_top, seed) + plate_ops() + plinth_ops() + torch_ops() + skull_part()
    ground = field_from_ops(gops, config.vox(0.11), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    rim = np.sqrt(Xg ** 2 + Yg ** 2) - np.where(Zg < H + 1.2, R_top - 0.2, R - 0.1)
    ground.d = np.maximum(ground.d, rim).astype(np.float32)
    ground.fill_voids()
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    out = base + (ground.to_manifold() + m).rotate((0, 0, TURN))
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the cap above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tomb_robber.py",
#  "items": [
#   {"id": "detail:tomb_robber", "name": "Tomb Robber", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 19.7, "preview": "dnd-minis/previews/detail/tomb_robber.jpg", "hp": 11, "armor_class": 12, "challenge": 0.125, "stat_block": "Bandit (SRD 5.1)", "engraved": "HP 11 (Bandit)",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["desert", "temple", "urban"],
#     "features": ["braid", "carved plinth", "goblin woman", "pith cap", "pointed ears", "pressure plate", "skull", "tongue out"],
#     "gear": ["belt", "cat idol", "grapnel", "pouch", "rope", "sandbag", "torch"],
#     "pose": ["on tiptoe, swapping an idol for a bag of sand"],
#     "race": ["goblin"],
#     "role": ["tomb robber"],
#     "weapons": ["pry bar"]}}
#  ]}
# ///

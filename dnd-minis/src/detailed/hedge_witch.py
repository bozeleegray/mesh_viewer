"""Hedge Witch (#1797), Medium NPC, 25 mm base: a hedge witch about to add one ingredient too many.

She leans over her pot and dangles a newt by the tail while the brew already climbs out to meet it. The other hand keeps the ladle
going, and that elbow clamps the spell book to her side. Grinning face, hooked nose with a wart, a crooked patched hat, and a tangle
of hair with twigs caught in it.

Clothes: `Swept` (see ferryman.py) three times: a patched dress and two shawls, the lower one running to a point at the back, both
fringed. Base: marsh ground with the pot on its fire, a one-eyed toad looking on from a stone, jars of eyes and roots, mushrooms.

Townsfolk NPC; the SRD has no hedge witch, so the base carries the Druid stand-in (HP 27).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise2, Sphere, frame, rot_matrix, smax
from detailed.bandit_kit import grip_ops, head_ops
from detailed.biped import grad
from detailed.canine import _n
from detailed.ferryman import Swept, frog_ops, patch
from detailed.folk import Torus, mushroom_ops
from detailed.human import Union, two_bone
from detailed.lighthouse_keeper import Disc
from detailed.octopus import finish, local
from detailed.undead import Tube, spline

META = {"name": "Hedge Witch", "diam": 25.0, "size": "M", "height": 29.0, "color": (118, 104, 134)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "hedge witch", "armor": "none",
        "weapons": ["none"], "gear": ["newt", "spell book", "ladle", "cauldron", "jars"],
        "features": ["crooked hat", "shawls", "tangled hair", "twigs", "hooked nose", "one-eyed toad", "bubbles", "mushrooms"],
        "pose": "leaning over a boiling cauldron, dangling a newt over it by the tail, ladle in the other hand, book under the elbow"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
CROWN = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


def D(x, y, z):
    return np.array([x, y, z], float)


POT = V(0.2, -5.7, 4.0)  # centre of the belly
RIM = 7.3
HS = 1.02
HEAD_C, HEAD_R = V(0.15, -0.7, 21.2), rot_matrix(15, -7, -9)
HAND_N = V(-2.3, -6.0, 16.8)
LAD_A, LAD_B = V(1.2, -6.4, 6.2), V(5.2, -1.6, 16.6)
LD = _n(LAD_B - LAD_A)
HAND_L = LAD_A + LD * 7.6

ROWS = [(0.2, 4.7, 4.2, 0.1, 4.8), (4.0, 3.95, 3.5, 0.1, 4.8), (8.5, 3.1, 2.75, 0.1, 4.55), (10.8, 2.65, 2.2, 0.1, 4.1), (14.0, 2.9, 2.2, 0.05, 3.05),
        (16.5, 2.95, 1.9, 0.0, 1.95), (18.2, 1.8, 1.5, 0.05, 1.1), (19.4, 1.05, 1.05, 0.1, 0.4)]
DRESS = Swept(ROWS, lambda th: 0.55 + 0.25 * np.sin(5 * th + 1) + 0.18 * np.sin(11 * th),
              lambda th, z: np.clip((10.5 - z) / 7, 0, 1) * (0.34 * np.cos(10 * th + 0.9 * np.sin(2 * th)) + 0.14 * np.cos(4 * th + 1)))


def grown(g0, g1, z0, z1=18.9):
    """The rows of the dress between z0 and z1, widened by g0 at the bottom and g1 at the top."""
    from scipy.interpolate import PchipInterpolator
    r = np.array(ROWS)
    zz = np.linspace(z0, z1, 7)
    c = [PchipInterpolator(r[:, 0], r[:, i])(zz) for i in range(1, 5)]
    g = np.linspace(g0, g1, 7)
    return list(zip(zz, c[0] + g, c[1] + g, c[2], c[3]))


def knit(a, n, p):
    """Open knit: a lattice of small hollows."""
    if config.FDM:
        return lambda th, z: 0.0
    return lambda th, z: -a * np.clip(np.cos(n * th + p * z) * np.cos(n * th - p * z), 0, 1) ** 2


K1, K2 = knit(0.2, 16, 2.6), knit(0.22, 13, 2.2)
hem1 = lambda th: 12.6 - 5.4 * ((1 - np.cos(th)) / 2) ** 1.6 + 0.2 * np.sin(6 * th)
hem2 = lambda th: 16.2 - 2.6 * ((1 - np.cos(th)) / 2) ** 0.8 - 1.2 * np.exp(-(th / 0.5) ** 2) + 0.15 * np.sin(5 * th + 1)
SHAWL1 = Swept(grown(1.0, 0.45, 6.4), hem1, lambda th, z: K1(th, z) + 0.2 * np.cos(6 * th + 0.4 * z) * np.clip((17 - z) / 6, 0, 1))
SHAWL2 = Swept(grown(1.75, 0.95, 12.6), hem2, lambda th, z: K2(th, z) + 0.16 * np.cos(5 * th - 0.5 * z) * np.clip((18 - z) / 3, 0, 1))


# ------------------------------------------------------------------ witch
def fringe(f, G, hem, n, seed, ln=1.5):
    rng = np.random.default_rng(seed)
    r0, r1 = config.fdm_pick((0.36, 0.33), (0.56, 0.52))
    for i in range(n):
        a = 2 * math.pi * (i + 0.5) / n - math.pi
        z = float(hem(a)) + 0.35
        q = f.surface_point(G.axis(z), D(math.sin(a), -math.cos(a), 0), t_max=6.5)
        o = D(math.sin(a), -math.cos(a), 0)
        s = D(o[1], -o[0], 0) * rng.uniform(-0.25, 0.25)
        if q is None:  # an arm is in the way
            continue
        q = q - o * 0.2
        e = f.surface_point(G.axis(z - ln), o, t_max=6.5)
        e = q - UP * ln if e is None or np.linalg.norm(e - q) > ln * 1.5 else e + o * 0.12
        f.add(Tube([q, (q + e) / 2 + o * 0.12 + s, e + s * 1.5], [r0, r0, r1]), k=0.07)
        if not config.FDM:
            f.add(Sphere(q - UP * 0.25, 0.42), k=0.08)


def clothes(f):
    f.add(DRESS)
    for sx in (-1, 1):  # clogs under the hem
        f.add(Union([Ellipsoid(V(sx * 1.6 + 0.1, 0.55, 0.85), (0.95, 1.5, 0.75)), Cone(V(sx * 1.65 + 0.1, -0.4, 0.85), V(sx * 1.7 + 0.1, -1.05, 1.35), 0.55, config.fdm_pick(0.36, 0.52))], 0.4), k=0.12)
    # apron, tied high
    f.add(Func(lambda X, Y, Z: smax(DRESS.fn(X, Y, Z) - config.fdm_pick(0.3, 0.42), np.maximum(np.abs(X - 0.1) - 1.9 - 0.06 * (H + 10 - Z), np.maximum(Y - 3.6, H + 2.3 + 0.25 * np.sin(2.4 * X) - Z)), 0.1),
               V(-4, -1.5, 1.5), V(4, 4, 12)), k=0.03)
    patch(f, DRESS, -14, 5.6, 0.95, 1.05, 14)
    patch(f, DRESS, 118, 5.0, 1.2, 1.1, -12)
    patch(f, DRESS, -125, 4.2, 1.1, 1.3, 10)
    f.add(SHAWL1, k=0.03)
    fringe(f, SHAWL1, hem1, config.fdm_pick(34, 18), 3)


def shawl_top(f):
    f.add(SHAWL2, k=0.12)
    fringe(f, SHAWL2, hem2, config.fdm_pick(30, 16), 9, 1.25)
    N = [SHAWL2.on(f, a, 18.4, 4)[0] for a in np.linspace(0, 360, 25)]
    f.add(Tube(N, [0.55] * 25), k=0.15)
    q, _ = SHAWL2.on(f, 6, 17.4, 5)  # knot
    f.add(Sphere(q, 0.72), k=0.12)
    for x, ln in ((-0.8, 1.9), (0.7, 2.3)):
        e = q + D(x, -0.25, -ln)
        f.add(Tube([q, q + D(x * 0.7, -0.35, -ln * 0.5), e], [0.5, 0.62, 0.68]), k=0.08)


def arms(f):
    v = _n(D(-0.4, 0.55, 0.9))  # hand above the tail, seen from the front
    o = _n(np.cross(LD, _n(D(-0.6, 1, 0.3))))
    o = _n(D(0.75, 0.55, 0.1) - LD * (D(0.75, 0.55, 0.1) @ LD))
    axis = _n(D(0.12, -0.1, 1))
    b = _n(D(-0.65, 0.7, 0.3) - axis * (D(-0.65, 0.7, 0.3) @ axis))
    for sx, S, hand, l1, l2, pole in ((-1, V(-2.75, 1.5, 16.7), HAND_N + b * 0.8, 4.4, 4.7, (-1.0, 0.2, -0.75)), (1, V(2.8, 1.6, 16.6), HAND_L + o * 0.8, 4.3, 4.5, (1.0, 0.5, -0.5))):
        E, W = two_bone(S, hand, l1, l2, pole)
        d = _n(W - E)
        f.add(Union([Sphere(S, 1.4), Cone(S, E, 1.3, 1.1), Sphere(E, 1.12)], 0.3), k=0.35)
        c = E + d * 2.0
        dn = _n(-UP + d * (UP @ d))
        f.add(Union([Cone(E, c, 1.1, 1.3), Cone(E + dn * 0.1, c + dn * 0.7, 1.0, 0.95)], 0.4), k=0.2)
        f.sub(Union([Cone(c + d * 2.0, c + d * 1.05, 0.92, 0.78), Cone(c + d * 2.0 + dn * 0.8, c + d * 1.05 + dn * 0.5, 0.5, 0.4)], 0.4), k=0.12)
        for t in (0.55, 0.85):
            f.sub(Torus(S + (E - S) * t, _n(_n(E - S) + d * 0.35), 1.36, 0.2), k=0.2)
        f.add(Cone(E, W, 0.72, 0.56), k=0.12)
        f.add(Cone(W, hand, 0.56, 0.52), k=0.12)
        if not config.FDM:
            f.add(Torus(W - d * 0.35, _n(d + D(0.1, 0.1, 0.2)), 0.62, 0.3), k=0.05)  # bracelet
    f.apply_ops(grip_ops(HAND_N, axis, b, 0.5, s=1.0, thumb_end=1))
    f.apply_ops(grip_ops(HAND_L, LD, o, 0.48, s=1.0))


def book(f):
    B = Local(V(4.45, 2.2, 12.6), rot_matrix(28, -7, 6))
    t = config.fdm_pick(0.62, 0.92) / 2
    for s in (-1, 1):
        f.add(B.box((s * (0.95 - t), 0, 0), (t, 2.0, 2.55), 0.1), k=0.03)
    f.add(B.box((0, 0.1, 0), (0.85, 1.75, 2.3), 0.05), k=0.02)
    f.add(B.box((0, 1.9, 0), (0.95, 0.34, 2.55), 0.3), k=0.05)
    if not config.FDM:
        for i in range(5):  # page edges
            for sz in (-1, 1):
                f.sub(B.cone((-0.24 + 0.16 * (i - 0.5), -1.5, sz * 2.36), (-0.24 + 0.16 * (i - 0.5), 1.5, sz * 2.36), 0.05), k=0.02)
        for z in (-1.5, 0, 1.5):
            f.add(B.box((0, 2.15, z), (0.9, 0.2, 0.2), 0.1), k=0.05)
    for sy in (-1, 1):  # corner pieces and the clasp
        for sz in (-1, 1):
            f.add(B.sphere((0.9, sy * 1.6, sz * 2.15), config.fdm_pick(0.36, 0.5)), k=0.06)
    f.add(B.box((0.1, -1.95, -0.2), (0.95, 0.32, 0.45), 0.15), k=0.04)
    f.add(B.sphere((0.95, 0, 0), 0.6), k=0.1)
    # ribbon marker
    a = B.p((0.1, -0.6, -2.3))
    f.add(Tube(spline([a, a + D(0.1, -0.2, -1.0), a + D(0.4, 0.1, -2.1)], 5), [config.fdm_pick(0.36, 0.52)] * 11), k=0.06)


def head(f):
    global CROWN
    L = Local(HEAD_C, HEAD_R, HS)
    rf = config.r_feature
    f.add(Cone(V(0.1, 0.6, 18.4), L.p((0, 0.35, -1.2)), 1.0, 0.95), k=0.3)
    body, det, _P = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="none", jaw=0.85, age=1.0, ears=False)
    f.apply_ops(body)
    f.add(L.cone((0, -1.8, -2.0), (0, -2.35, -2.35), 0.45, 0.34), k=0.2)  # pointed chin
    for sx in (-1, 1):
        f.sub(L.ell((sx * 1.35, -1.35, -1.3), (0.38, 0.45, 0.5)), k=0.3)
        f.add(L.ell((sx * 1.05, -1.75, -0.6), (0.48, 0.42, 0.42)), k=0.2)  # apple cheeks, lifted by the grin
    f.apply_ops(det)
    # hooked nose and its wart
    f.add(Tube(spline([L.p((0, -2.1, 0.3)), L.p((0, -2.75, 0.05)), L.p((0, -3.25, -0.6)), L.p((0, -3.15, -1.15))], 5), np.linspace(0.36, 0.38, 16) * HS), k=0.12)
    f.add(L.sphere((0.3, -2.95, -0.2), rf(0.27)), k=0.04)
    # wide open grin
    f.sub(Tube(spline([L.p((-1.05, -1.9, -1.1)), L.p((-0.5, -2.35, -1.6)), L.p((0.5, -2.35, -1.6)), L.p((1.05, -1.9, -1.1))], 5), np.interp(np.linspace(0, 1, 16), [0, 0.5, 1], [0.14, 0.42, 0.14])), k=0.08)
    if not config.FDM:
        for x, z in ((-0.42, -1.36), (0.3, -1.32), (0.05, -1.86)):  # what is left of her teeth
            f.add(L.box((x, -2.1, z), (0.2, 0.32, 0.27), 0.08), k=0.03)
    for sx in (-1, 1):  # brows, arched high
        f.add(Tube([L.p((sx * 0.3, -2.3, 0.5)), L.p((sx * 0.85, -2.1, 0.95)), L.p((sx * 1.4, -1.6, 0.6))], [config.fdm_pick(0.26, 0.38)] * 3), k=0.08)
    # hair: a mat close to the head and tangled locks
    f.add(L.ell((0, 0.6, 0.1), (1.95, 2.1, 1.9)), k=0.15)
    rng = np.random.default_rng(77)
    tips = []
    n = config.fdm_pick(30, 16)
    for i in range(n):
        a = math.radians(-107 + 214 * i / (n - 1)) + math.pi  # from one temple round the back to the other
        q = np.array([math.sin(a), -math.cos(a) * 1.05 + 0.25, 0])
        a0 = L.p(q * 1.75 + np.array([0, 0, rng.uniform(-0.1, 0.9)]))
        o = L.R @ _n(q * [1, 1, 0])
        ln = rng.uniform(3.0, 5.0) * (0.8 if abs(math.sin(a)) > 0.8 else 1.0)
        P = [a0]
        for j in range(1, 5):
            t = j / 4
            P.append(a0 + o * (0.5 + 1.25 * t * rng.uniform(0.5, 1.3)) - UP * ln * t + np.cross(o, UP) * rng.uniform(-0.6, 0.6))
        Q = spline(P, 5)
        f.add(Tube(Q, np.linspace(config.fdm_pick(0.56, 0.75), config.fdm_pick(0.38, 0.54), len(Q))), k=0.1)
        tips.append((np.array(Q[9]), o))
    r = config.fdm_pick(0.33, 0.54)  # twigs and a leaf
    for i, tw in config.fdm_pick(((3, 0.5), (8, -0.4), (n - 5, 0.6), (n - 9, -0.5), (n // 2, 0.3)), ((3, 0.4), (n - 4, 0.4))):
        p, o = tips[i]
        s = np.cross(o, UP)
        a, b = p - s * 1.0 - o * 0.3, p + s * 0.7 + o * 1.5 + UP * (0.9 + tw)
        f.add(Tube([a, p + o * 0.3, b], [r] * 3), k=0.05)
        m = (p + o * 0.3 + b) / 2
        f.add(Cone(m, m + o * 0.8 - UP * 0.35 + s * 0.4, r), k=0.05)
    # hat
    G = Local(L.p((0, 0.25, 1.15)), HEAD_R @ rot_matrix(-30, -7, 0))
    t = config.fdm_pick(0.42, 0.62)

    def brim(X, Y, Z):
        x, y, z = local(G, *np.broadcast_arrays(X, Y, Z))
        r, a = np.hypot(x, y), np.arctan2(y, x)
        w = np.clip((r - 1.8) / 2.6, 0, 1.2)
        mid = w * (-0.6 * np.cos(2 * a + 0.4) + 0.25 * np.cos(5 * a) - 0.3)
        edge = 4.35 + 0.25 * np.sin(3 * a + 1) - 0.9 * np.clip(1.3 - np.abs(np.angle(np.exp(1j * (a - 0.5)))) / 0.13, 0, 1)
        return smax(0.85 * (np.abs(z - mid) - t), r - edge, 0.2)
    f.add(Func(brim, G.c - 5.4, G.c + 5.4), k=0.0)
    P = spline([G.p(q) for q in ((0, 0, -0.2), (0.1, 0.0, 1.6), (-0.3, 0.35, 3.4), (0.35, 0.9, 5.1), (1.7, 1.25, 6.2), (3.1, 1.1, 6.0), (3.9, 0.8, 5.0))], 7)
    u = np.linspace(0, 1, len(P))
    rad = np.interp(u, [0, 0.17, 0.34, 0.5, 0.68, 0.85, 1], [2.2, 1.95, 1.55, 1.15, 0.85, 0.65, 0.5])
    f.add(Tube(P, rad), k=0.3)
    for i, tl, ph in ((13, 0.4, 1.0), (19, -0.4, 0.2), (24, 0.35, 2.0), (30, -0.35, 1.2)):  # creases where it buckles
        d = _n(P[i + 1] - P[i - 1])
        s = np.stack(frame(d), 1) @ D(math.cos(ph), math.sin(ph), 0)
        f.sub(Torus(P[i], _n(d + s * tl), rad[i] + 0.12, 0.24), k=0.22)
    f.add(Sphere(P[-1] - UP * 0.35, 0.68), k=0.05)  # little bell on the point
    if not config.FDM:
        f.sub(Cone(P[-1] - UP * 1.1 - D(0.4, 0, 0), P[-1] - UP * 1.1 + D(0.4, 0, 0), 0.12), k=0.03)
    CROWN = float(max(p[2] + r_ for p, r_ in zip(P, rad)) - H)
    for dz in (0.55, 0.95):  # band with a buckle, a mushroom and a feather stuck in it
        f.add(Torus(G.p((0.04, 0, dz)), G.R[:, 2], 2.12, config.fdm_pick(0.32, 0.42)), k=0.05)
    q = G.p((-0.35, -2.2, 0.75))
    f.add(Local(q, G.R).box((0, 0, 0), (0.62, 0.42, 0.6), 0.15), k=0.04)
    if not config.FDM:
        f.sub(Local(q, G.R).box((0, -0.45, 0), (0.32, 0.2, 0.3), 0.05), k=0.03)
    a = G.p((-2.1, -0.4, 0.8))
    f.apply_ops(mushroom_ops(a, _n(G.R @ D(-0.75, -0.25, 1)), s=config.fdm_pick(0.85, 1.05)))
    p = G.p((-0.25, -1.35, 3.0))  # patch on the hat
    n_ = _n(G.R @ D(-0.15, -1, 0.35))
    if not config.FDM:
        for x, y, ang in ((-0.35, 0.3, 0.3), (0.3, 0.3, -0.3), (0.0, -0.35, 0.1)):
            uu, vv, _w = frame(n_)
            c = f.surface_point(p - n_ + uu * x + vv * y, n_, t_max=3)
            if c is not None:
                f.add(Cone(c - vv * 0.32, c + vv * 0.32 + uu * ang * 0.4, 0.15), k=0.06)


# ------------------------------------------------------------------ newt, pot and brew
def newt(f):
    ax = _n(D(0.12, -0.1, 1))
    P = spline([HAND_N + ax * 2.4 + D(0.7, 0, -0.1), HAND_N + ax * 1.6, HAND_N, HAND_N - ax * 1.4, V(-1.1, -6.0, 14.3), V(-0.35, -6.0, 12.7), V(-0.3, -6.1, 11.2), V(-0.75, -6.6, 10.1)], 6)
    u = np.linspace(0, 1, len(P))
    f.add(Tube(P, np.interp(u, [0, 0.2, 0.45, 0.58, 0.72, 0.85, 0.92, 1], [config.fdm_pick(0.34, 0.52), 0.46, 0.52, 0.85, 1.0, 0.72, 0.62, 0.6])), k=0.06)
    d = _n(P[-1] - P[-4])
    side = _n(np.cross(d, D(0, -1, 0.3)))
    K = Local(P[-1] + d * 0.35, np.stack([side, -d, np.cross(side, -d)], 1))
    f.add(K.ell((0, 0, 0), (0.92, 1.1, 0.62)), k=0.15)
    for sx in (-1, 1):
        for z in (0.35,):
            f.add(K.sphere((sx * 0.55, 0.05, z), config.fdm_pick(0.36, 0.45)), k=0.05)
            f.add(K.sphere((sx * 0.55, 0.05, -z), config.fdm_pick(0.36, 0.45)), k=0.05)
    r = config.fdm_pick(0.34, 0.52)
    for i, reach, up in ((26, 1.6, -0.5), (35, 1.7, 0.6)):  # legs thrown out, toes spread
        c = P[i]
        for sx in (-1, 1):
            k = c + D(sx * 1.35, -0.25, 0.35 * up)
            e = c + D(sx * (reach + 0.35), -0.55, up * 1.5)
            f.add(Tube([c, k, e], [r * 1.15, r * 1.05, r]), k=0.12)
            for t in config.fdm_pick((-0.45, 0, 0.45), (0,)):
                q = e + D(sx * 0.45, -0.1, math.copysign(0.35, up)) + D(-t * 0.5 * sx, 0, t * 0.9)
                f.add(Cone(e, q, config.fdm_pick(0.29, 0.5)), k=0.04)
    if not config.FDM:  # crest along the back
        for i in range(17, 38, 2):
            f.add(Sphere(P[i] + D(0, 0.75 if i > 22 else 0.5, 0.1), 0.27), k=0.12)


def pot(f):
    c = POT
    wall = config.fdm_pick(0.75, 1.15)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        r, z = np.hypot(X - c[0], Y - c[1]), Z - c[2]
        ball = (np.sqrt((r / 3.6) ** 2 + (z / 3.15) ** 2) - 1) * 3.15
        neck = np.maximum(r - 2.95, np.maximum(1.5 - z, z - RIM + 4.0))
        out = smax(-smax(-ball, -neck, 0.5), z - RIM + 4.0, 0.1)
        inn = np.maximum(r - 2.95 + wall, 2.55 - z)
        return smax(out, -inn, 0.1)
    f.add(Func(fn, c - 4.2, c + 4.2), k=0.0)
    f.add(Torus(V(POT[0], POT[1], RIM), UP, 3.0, config.fdm_pick(0.42, 0.55)), k=0.12)
    f.add(Torus(V(POT[0], POT[1], 5.0), UP, 3.5, config.fdm_pick(0.24, 0.36)), k=0.1)
    for a in (0.4, 2.5, 4.6):  # feet
        o = D(math.cos(a), math.sin(a), 0)
        f.add(Tube([c + o * 2.4 - UP * 1.6, c + o * 3.0 - UP * 2.9, c + o * 3.35 - UP * 3.8], [0.85, 0.6, 0.72]), k=0.15)
    for sx in (-1, 1):  # ring handles
        q = c + D(sx * 3.55, -0.2, 1.0)
        f.add(Sphere(q, 0.6), k=0.1)
        f.add(Torus(q + D(sx * 0.42, 0, -0.75), _n(D(1, 0.25 * sx, 0.35 * sx)), 0.8, config.fdm_pick(0.34, 0.5)), k=0.05)
    # brew
    rng = np.random.default_rng(1797)
    kb = config.fdm_pick(0.05, 0.14)
    for i in range(30):
        a, r = 2.39996 * i, 2.5 * math.sqrt((i + 0.5) / 30)
        f.add(Sphere(V(c[0] + r * math.cos(a), c[1] + r * math.sin(a), RIM - 0.25 + 0.5 * (1 - r / 2.5)), rng.uniform(0.45, 0.85)), k=kb)
    # the brew climbs toward the newt
    top = V(-0.75, -6.75, 9.4)
    P = spline([V(-0.3, -6.0, 7.2), V(0.1, -6.3, 8.4), top], 5)
    f.add(Tube(P, np.linspace(1.15, 0.6, len(P))), k=0.3)
    for i in range(16):
        q = P[int(rng.integers(0, len(P)))]
        n = _n(rng.normal(size=3) * [1, 1, 0.4])
        f.add(Sphere(q + n * 0.62, rng.uniform(0.34, 0.6) + config.fdm_pick(0, 0.1)), k=kb)
    # and runs over the rim
    for a, ln in ((-1.9, 2.8), (-1.45, 1.7), (-0.35, 2.3), (3.4, 2.0)):
        o = D(math.cos(a), math.sin(a), 0)
        b = V(c[0], c[1], RIM)
        Q = [b + o * 2.4 + UP * 0.1, b + o * 3.1 + UP * 0.42, b + o * 3.5 - UP * 0.4, b + o * (3.45 + 0.08 * ln) - UP * ln * 0.75, b + o * 3.72 - UP * ln]
        f.add(Tube(spline(Q, 4), np.interp(np.linspace(0, 1, 17), [0, 0.7, 1], [0.6, 0.45, 0.62])), k=0.1)
    f.add(Tube([LAD_A - LD * 0.5, LAD_A + LD * 5, LAD_B], [config.r_haft(0.48)] * 3), k=0.04)  # ladle
    s = _n(np.cross(LD, D(1, 0, 0)))
    f.add(Tube(spline([LAD_B, LAD_B + LD * 0.8 - s * 0.3, LAD_B + LD * 0.9 - s * 1.2, LAD_B + LD * 0.1 - s * 1.5], 5), [config.r_haft(0.48)] * 16), k=0.05)
    # fire
    for a in (0.0, 1.35, 3.3, 4.0, 5.4):
        o = D(math.cos(a), math.sin(a), 0)
        b = V(c[0], c[1], 0.75)
        f.add(Disc(b + o * 0.6, b + o * 4.1 + UP * 0.1, 0.62, 0.72), k=0.05)
        if not config.FDM:
            f.sub(Torus(b + o * 4.1 + UP * 0.1, o, 0.38, 0.09), k=0.03)
    for i in range(9):
        a = 0.35 + 2 * math.pi * i / 9
        o = D(math.cos(a), math.sin(a), 0)
        b = V(c[0], c[1], 0.5) + o * (2.5 + 0.4 * (i % 2))
        w = np.cross(o, UP) * 0.35 * (-1) ** i
        f.add(Tube(spline([b, b + UP * 0.9 + w, b + UP * 1.7 + o * 0.2, b + UP * 2.5 + o * 0.35 - w], 4), np.linspace(0.72, config.fdm_pick(0.36, 0.52), 13)), k=0.1)


# ------------------------------------------------------------------ ground
def jar(f, x, y, r, h, seed, eyes=0):
    c = V(x, y, 0.2)
    e = config.fdm_pick(0.0, 0.1)
    f.add(Disc(c, c + UP * h, r, r, 0.3), k=0.03)
    f.add(Disc(c + UP * (h - 0.1), c + UP * (h + 0.5), r * 0.72), k=0.15)
    f.add(Torus(c + UP * (h + 0.45), UP, r * 0.72, 0.26 + e), k=0.05)
    f.add(Disc(c + UP * (h + 0.4), c + UP * (h + 1.25), r * 0.55, r * 0.64), k=0.04)
    rng = np.random.default_rng(seed)
    if eyes:  # eyeballs pressed against the glass
        for i in range(eyes):
            a = 2.4 * i + 3.6
            o = D(math.cos(a), math.sin(a), 0)
            q = c + o * (r - 0.12) + UP * (0.65 + (h - 1.3) * ((i * 0.618) % 1))
            f.add(Sphere(q, 0.52), k=0.05)
            if not config.FDM:
                f.sub(Sphere(q + o * 0.55, 0.2), k=0.03)
    else:  # a cloth label tied on, a root inside
        for i in range(3):
            a = rng.uniform(0, 6.28)
            o = D(math.cos(a), math.sin(a), 0)
            f.add(Tube(spline([c + o * r + UP * 0.5, c + o * (r + 0.05) + UP * h * 0.45 + np.cross(o, UP) * 0.3, c + o * r + UP * (h - 0.5) - np.cross(o, UP) * 0.2], 4), [0.36] * 9), k=0.08)
        f.add(Torus(c + UP * (h - 0.05), UP, r * 0.95, 0.27 + e), k=0.06)


def ground(f, R_top):
    n1, n2, n3 = Noise2(3.4, 41), Noise2(1.2, 8), Noise2(0.55, 5)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[..., :1], Y[..., :1]
        r = np.hypot(x, y)
        top = 0.35 + 0.22 * n1(x, y) + 0.1 * n2(x, y) + 0.04 * n3(x, y)
        p = np.hypot((x + 8.2) / 1.25, (y - 3.4) / 1.7)  # puddle
        w = np.clip((1.7 - p) / 0.4, 0, 1)
        top = top * (1 - w) + w * (0.0 + 0.09 * np.cos(4.5 * p)) + 0.18 * np.exp(-((p - 1.9) / 0.25) ** 2)
        e = np.hypot(x - POT[0], y - POT[1])
        top = top + 0.25 * np.exp(-((e - 4.4) / 0.5) ** 2)  # raked ash round the fire
        top = top - 0.55 * np.clip((r - R_top + 1.0) / 0.9, 0, 1) ** 2
        return np.maximum(0.7 * (Z - H - top), r - R_top - 1)
    f.add(Func(fn, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 1.6)))
    # stone with the one-eyed toad
    f.add(Union([Ellipsoid(V(-7.7, -3.4, 0.4), (2.5, 2.2, 1.0)), Ellipsoid(V(-8.4, -2.3, 0.3), (1.6, 1.6, 0.8))], 0.4), k=0.15)
    f.apply_ops(frog_ops(Local(V(-7.6, -3.5, 1.2), rot_matrix(0, 0, 38), 1.12), eyes=1, warts=config.fdm_pick(26, 0), puff=0.12))
    jar(f, 7.4, -4.4, 1.35, 2.9, 2, eyes=9)
    jar(f, 8.9, -1.3, 1.25, 2.1, 5)
    jar(f, 7.0, 0.4, 1.05, 3.4, 7)
    for x, y, h, tx in ((6.9, 7.2, 1.0, 0.5), (8.3, 6.0, 0.75, 0.8), (7.9, 7.6, 0.6, 0.2)):
        f.apply_ops(mushroom_ops(V(x, y, 0.2), _n(D(tx * 0.3, 0.15, 1)), s=1.25 * h + 0.35))
    r = config.fdm_pick(0.36, 0.54)  # marsh grass
    rng = np.random.default_rng(23)
    for x, y in ((-6.2, 7.8), (-9.2, 6.0), (9.9, 3.2), (-10.4, -0.6), (5.2, -9.2)):
        for i in range(config.fdm_pick(6, 3)):
            a = rng.uniform(0, 6.28)
            o = D(math.cos(a), math.sin(a), 0)
            h = rng.uniform(1.8, 3.4)
            b = V(x, y, 0.1) + o * 0.45
            e = b + o * rng.uniform(0.3, 0.9) + UP * h
            f.add(Tube([b, (b + e) / 2 + UP * 0.25 - o * 0.1, e], [r * 1.15, r * 1.05, r * 0.95]), k=0.12)


def build(seed=1797):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 32.0), config.vox(0.125))
    ground(f, R_top)
    clothes(f)
    arms(f)
    shawl_top(f)
    book(f)
    head(f)
    pot(f)
    newt(f)
    return finish(f, META["diam"])


def measure_height(m):
    """Top of the hat above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hedge_witch.py",
#  "items": [
#   {"id": "detail:hedge_witch", "name": "Hedge Witch", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 29.0, "preview": "dnd-minis/previews/detail/hedge_witch.jpg", "hp": 27, "armor_class": 11, "challenge": 2.0, "stat_block": "Druid (SRD 5.1)", "engraved": "HP 27 (Druid)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["swamp"],
#     "features": ["bubbles", "crooked hat", "hooked nose", "mushrooms", "one-eyed toad", "shawls", "tangled hair", "twigs"],
#     "gear": ["cauldron", "jars", "ladle", "newt", "spell book"],
#     "pose": ["leaning over a boiling cauldron, dangling a newt over it by the tail, ladle in the other hand, book under the elbow"],
#     "race": ["human"],
#     "role": ["hedge witch"]}}
#  ]}
# ///

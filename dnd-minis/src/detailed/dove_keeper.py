"""Dove Keeper (#1751), Medium NPC, 25 mm base: an old man of the desert town letting a message dove go.

Both hands are opened upward and his face follows the bird: it has just left his right hand, wings up, a message tube on its leg.
Moulted feathers are stuck in his turban. Behind him stands a piece of the dovecote wall with nest holes; one dove sits on top,
another looks out of its hole at the seed on the ground.

Clothes: two `Swept` garments from ferryman.py, a long robe and a patched coat that is open in front. Doves: `dove` (folded wings)
and `wing` (a spread wing, feathers fanned in the plane of the wing).

Townsfolk NPC; the SRD has no dove keeper, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Sphere, frame, rot_matrix, smax
from detailed.bandit_kit import head_ops, open_hand_ops
from detailed.canine import _n
from detailed.ferryman import D, Swept, V, patch, ragged
from detailed.folk import Torus, bare_foot_ops
from detailed.human import Union, two_bone
from detailed.octopus import finish, local
from detailed.undead import Tube, spline

META = {"name": "Dove Keeper", "diam": 25.0, "size": "M", "height": 28.0, "color": (186, 158, 118)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "dove keeper", "armor": "none",
        "weapons": [], "gear": ["message tubes", "seed pouch", "turban"],
        "features": ["long beard", "patched robe", "feathers in the turban", "doves", "mud-brick nest wall", "scattered seed"],
        "pose": "face raised, both hands opened upward, a message dove just leaving the right one"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
SAND = 0.4
X0, Y0 = -1.6, 0.6  # where he stands
HS = 1.0
HEAD_C, HEAD_R = V(X0 - 0.1, Y0 - 0.9, 24.6), rot_matrix(-15, 0, -24)
CROWN = None

ROBE = Swept([(1.0, 4.1, 3.7, X0, Y0 + 0.2), (5.0, 3.6, 3.15, X0, Y0 + 0.2), (10.0, 3.0, 2.5, X0, Y0 + 0.15), (13.5, 2.6, 2.1, X0, Y0),
              (17.5, 2.85, 2.05, X0, Y0 - 0.1), (20.2, 2.75, 1.75, X0, Y0 - 0.1), (21.6, 1.7, 1.4, X0, Y0 - 0.2), (22.8, 1.05, 1.05, X0, Y0 - 0.4)],
             ragged(1.5, 5, 0.35, 7),
             lambda th, z: np.clip((12.5 - z) / 8, 0, 1) * (0.34 * np.cos(9 * th + 0.8 * np.sin(2 * th)) + 0.15 * np.cos(4 * th + 1)))
COAT = Swept([(4.2, 4.6, 4.2, X0, Y0 + 0.45), (8.0, 4.1, 3.6, X0, Y0 + 0.4), (13.0, 3.45, 2.8, X0, Y0 + 0.25), (17.5, 3.4, 2.5, X0, Y0),
              (20.2, 3.15, 2.1, X0, Y0 - 0.05), (21.6, 2.0, 1.65, X0, Y0 - 0.15), (22.5, 1.4, 1.35, X0, Y0 - 0.3)],
             ragged(4.9, 12, 0.45, 8, ((2.6, 0.18, 1.3), (-2.0, 0.16, 1.0))),
             lambda th, z: np.clip((19 - z) / 12, 0, 1) * (0.36 * np.cos(8 * th + 0.7 * np.sin(3 * th) + 0.5) + 0.14 * np.cos(3 * th)),
             slit=lambda z: 0.42 + 0.35 * np.clip((21.5 - z) / 14, 0, 1), sink=1.7)

# hands: palm centre, direction of the fingers, direction the palm faces
HANDS = {-1: (V(-5.9, -4.3, 23.6), _n((-0.35, -0.85, 0.42)), (0.1, 0.35, 1)), 1: (V(4.9, -5.3, 20.6), _n((0.45, -0.85, 0.35)), (-0.15, 0.3, 1))}


# ------------------------------------------------------------------ doves
def dove(f, L, turn=0.0, legs=True, tail=True):
    """Dove in the frame L (faces -y, stands on z = 0), about 5 mm long at scale 1; `turn` turns the head."""
    fd = config.FDM
    B = Union([L.ell((0, 0.1, 1.75), (1.12, 1.75, 1.08), rot_matrix(-20, 0, 0)), L.ell((0, -0.85, 2.05), (0.98, 0.95, 1.05)),
               L.cone((0, -1.0, 2.4), (0, -1.25, 3.45), 0.78, 0.58)], 0.45 * L.s)
    f.add(B, k=0.05)
    N = Local(L.p((0, -1.3, 3.6)), L.R @ rot_matrix(0, 0, turn), L.s)
    f.add(N.sphere((0, 0, 0), 0.72), k=0.15)
    f.add(N.cone((0, -0.5, -0.05), (0, config.fdm_pick(-1.2, -0.9), -0.25), config.fdm_pick(0.34, 0.56), config.fdm_pick(0.24, 0.5)), k=0.08)
    if not fd:
        for sx in (-1, 1):
            f.sub(N.sphere((sx * 0.72, -0.2, 0.1), 0.24), k=0.02)
            f.add(N.sphere((sx * 0.62, -0.2, 0.1), 0.16), k=0.0)
    if tail:
        for x in (-0.38, 0.0, 0.38):
            f.add(Box(L.p((x * 1.35, 2.25, 0.95 + 0.1 * (x == 0))), np.array((0.42, 1.35, config.fdm_pick(0.33, 0.56))) * L.s, 0.25 * L.s, L.R @ rot_matrix(-22, 0, -22 * x)), k=0.08)
    for sx in (-1, 1) if tail else ():  # folded wings, tips crossed over the tail
        R = rot_matrix(-20, 0, 0) @ rot_matrix(0, 0, sx * 14)
        f.add(L.ell((sx * 0.85, 0.45, 1.85), (0.5, 1.75, 0.85), R), k=0.06)
        if not fd:
            for i in range(3):  # feather edges
                f.sub(Tube([L.p((sx * (1.38 - 0.06 * i), -0.35 + 0.5 * i, 2.35 - 0.3 * i)), L.p((sx * (1.3 - 0.1 * i), 0.55 + 0.4 * i, 1.75 - 0.22 * i)),
                            L.p((sx * 0.9, 1.6 + 0.2 * i, 1.35 - 0.1 * i))], [0.13] * 3), k=0.05)
    if legs:
        for sx in (-1, 1):
            r = config.fdm_pick(0.34, 0.52)
            f.add(L.cone((sx * 0.5, -0.2, 1.1), (sx * 0.55, -0.35, 0.1), r / L.s), k=0.12)
            f.add(L.cone((sx * 0.55, -0.35, 0.12), (sx * 0.62, -0.95, 0.1), r / L.s), k=0.08)


def wing(f, L, sx):
    """Spread wing: the arm, and feathers fanned in the plane of the arm and the direction backward."""
    s = L.s
    t = config.fdm_pick(0.34, 0.56)
    a = _n(L.R @ D(sx * 0.62, -0.18, 0.76))
    b = L.R @ D(0, 1, 0)
    b = _n(b - a * (a @ b))
    n = _n(np.cross(a, b))
    S = L.p((sx * 0.6, -0.55, 2.35))
    W = S + a * 2.6 * s - b * 0.25 * s
    k = config.fdm_pick(1, 0)
    fe = [(S + (W - S) * u, ph, ln) for u, ph, ln in ((0.12, 96, 2.5), (0.42, 90, 2.7), (0.72, 82, 2.9))]
    fe += [(W, ph, ln) for ph, ln in ((70, 3.2), (54, 3.6), (38, 4.0), (22, 4.3), (6, 4.2))]
    for i, (p, ph, ln) in enumerate(fe):
        q = math.radians(ph)
        d = a * math.cos(q) + b * math.sin(q)
        off = n * 0.1 * (i % 2) * k
        w = config.fdm_pick(0.56, 0.68) * s
        f.add(Box(p + d * ln * s / 2 + off, (w, ln * s / 2, t), 0.28, np.stack([np.cross(d, n), d, n], 1)), k=0.04)
        if k:  # shaft
            for sd in (-1, 1):
                f.sub(Tube([p + d * ln * s * 0.45 + n * sd * (t + 0.03) + off, p + d * ln * s * 0.9 + n * sd * (t + 0.03) + off], [0.09, 0.09]), k=0.03)
    r = config.fdm_pick(0.62, 0.72) * s
    f.add(Tube(spline([L.p((sx * 0.3, -0.35, 2.0)), S, S + (W - S) * 0.5 - b * 0.12, W, W + a * 1.5 * s + b * 0.2 * s], 4), np.linspace(r * 1.25, r * 0.65, 17)), k=0.12)


def flying_dove(f):
    """The dove that has just left: climbing, tail spread, still touching the fingers with its feet and tail."""
    P, d, _ = HANDS[-1]
    tip = P + d * 1.35 + UP * 0.25
    L = Local(tip + D(0.15, -0.25, 0.2), rot_matrix(0, 0, 14) @ rot_matrix(-36, 0, 0), 1.0)
    dove(f, L, turn=-14, legs=False, tail=False)
    for a in config.fdm_pick((-34, -17, 0, 17, 34), (-26, 0, 26)):  # fanned tail
        R = L.R @ rot_matrix(-6, 0, 0) @ rot_matrix(0, 0, a)
        f.add(Box(L.p((0, 1.0, 1.3)) + R @ D(0, 1.55, 0), (config.fdm_pick(0.5, 0.75), 1.6, config.fdm_pick(0.34, 0.56)), 0.28, R), k=0.05)
    for sx in (-1, 1):
        wing(f, L, sx)
        r = config.fdm_pick(0.42, 0.58)
        foot = P + d * (1.15 if sx < 0 else 0.7) + _n(np.cross(d, UP)) * -sx * 0.42 + UP * 0.12
        f.add(Tube([L.p((sx * 0.5, 0.1, 1.2)), foot], [r * 1.2, r]), k=0.15)
        if sx > 0:  # message tube on the leg
            c = (L.p((0.5, 0.1, 0.95)) + foot) / 2 + L.R @ D(0.3, -0.35, 0)
            f.add(Cone(c - UP * 0.5, c + UP * 0.45, config.fdm_pick(0.55, 0.72)), k=0.04)


# ------------------------------------------------------------------ man
def arms(f):
    for sx, (P, d, pn) in HANDS.items():
        S = V(X0 + sx * 2.55, Y0 - 0.1, 19.9)
        E, W = two_bone(S, P - d * 0.9, 4.2, 4.5, (sx * 0.8, 0.25, -1.1))
        u = _n(W - E)
        f.add(Union([Sphere(S, 1.5), Cone(S, E, 1.4, 1.2)], 0.3), k=0.5)
        # wide sleeve fallen back to the elbow, open at the cuff
        c = E + u * 1.7
        dn = _n(-UP + u * (UP @ u))
        f.add(Union([Sphere(E, 1.25), Cone(E, c, 1.2, 1.5), Cone(E + dn * 0.4, c + dn * 1.5, 1.05, 1.0)], 0.4), k=0.25)
        f.sub(Union([Cone(c + u * 2.1, c + u * 1.2, 1.0, 0.85), Cone(c + u * 2.2 + dn * 1.4, c + u * 1.15 + dn * 1.1, 0.5, 0.4)], 0.4), k=0.12)
        f.add(Cone(E, W, 0.85, 0.6), k=0.12)
        f.add(Cone(W, P, 0.6, 0.55), k=0.15)
        for t, r in ((0.35, 0.2), (0.62, 0.2), (0.86, 0.18)):  # folds
            f.sub(Torus(S + (E - S) * t, _n(_n(E - S) + u * 0.35), 1.45, r), k=0.2)
        f.apply_ops(open_hand_ops(P, d, pn, s=config.fdm_pick(1.5, 1.45), curl=0.28, spread=0.25))


def cylinder_case(f, a, b, r):
    """Message tube with a cap at each end."""
    d = _n(b - a)
    f.add(Cone(a, b, r), k=0.05)
    for p in (a + d * 0.1, b - d * 0.1):
        f.add(Torus(p, d, r * 0.8, config.fdm_pick(0.34, 0.5)), k=0.04)


def clothes(f):
    fd = config.FDM
    f.add(COAT, k=0.06)
    N = [COAT.on(f, a, 21.4)[0] for a in np.linspace(24, 336, 22)]
    f.add(Tube(spline(N, 3), [0.55] * 64), k=0.15)
    for sx in (-1, 1):  # hemmed front edges of the coat
        E = [COAT.on(f, sx * math.degrees(float(COAT.slit(z))) * 0.94, z)[0] for z in np.linspace(20.6, 5.8, 12)]
        f.add(Tube(E, [config.fdm_pick(0.36, 0.52)] * 12), k=0.12)
    # sash, its ends hanging in front
    for z, r in ((13.9, 0.62), (13.0, 0.62)):
        P = [ROBE.on(f, a, z + 0.25 * math.sin(a / 14), 5)[0] for a in np.linspace(-46, 46, 15)]
        f.add(Tube(P, [r] * 15), k=0.08)
    q, n = ROBE.on(f, 14, 13.4, 5)
    f.add(Sphere(q + n * 0.1, 0.85), k=0.1)
    for dx, ln in ((-0.5, 4.6), (0.6, 3.4)):
        P = [q] + [ROBE.on(f, 14 + dx * 9 * t, 13.4 - ln * t, 5)[0] for t in (0.35, 0.7, 1.0)]
        f.add(Tube(spline(P, 4), np.linspace(0.5, 0.75, 13)), k=0.1)
    # seed pouch at his left hip, open and full
    q, n = COAT.on(f, 58, 12.2)
    c = q + n * 0.9
    f.add(Union([Ellipsoid(c - UP * 0.4, (1.45, 1.3, 1.5)), Cone(c + UP * 0.6, c + UP * 1.35, 1.05, 1.2)], 0.4), k=0.12)
    f.add(Torus(c + UP * 1.4, UP, 1.1, config.fdm_pick(0.34, 0.5)), k=0.05)
    f.add(Tube(spline([c + n * 0.2 + UP * 1.3, q + UP * 2.6 + n * 0.2, ROBE.on(f, 40, 14.0, 5)[0]], 4), [config.fdm_pick(0.4, 0.55)] * 9), k=0.08)
    f.sub(Ellipsoid(c + UP * 1.75, (0.95, 0.95, 0.5)), k=0.1)
    rng = np.random.default_rng(3)
    for _ in range(config.fdm_pick(12, 0)):
        a, r = rng.uniform(0, 6.28), 0.85 * math.sqrt(rng.uniform())
        f.add(Sphere(c + D(r * math.cos(a), r * math.sin(a), 1.4 + 0.3 * (1 - r)), 0.33), k=0.0)
    # message tubes in a holder at his right hip
    q, n = COAT.on(f, -52, 12.0)
    t = _n(np.cross(UP, n))
    for i, (u, z0, z1) in enumerate(config.fdm_pick(((-1.45, -3.6, 1.7), (0.0, -4.3, 2.6), (1.45, -3.7, 1.4)), ((-0.95, -3.7, 1.5), (0.95, -4.1, 2.3)))):
        b = q + n * 0.55 + t * u
        cylinder_case(f, b + UP * z0 + t * u * 0.25, b + UP * z1 + t * u * 0.1, config.fdm_pick(0.6, 0.68))
    for z in (-0.7,):
        f.add(Tube(spline([q - n * 0.2 - t * 2.5 + UP * z, q + n * 0.95 - t * 1.75 + UP * z, q + n * 1.15 + UP * z, q + n * 0.95 + t * 1.75 + UP * z, q - n * 0.2 + t * 2.5 + UP * z], 4),
                   [config.fdm_pick(0.34, 0.5)] * 17), k=0.05)
    for a, z, w, h, r in ((165, 15.2, 1.3, 1.2, 10), (212, 9.6, 1.25, 1.5, -14)):
        patch(f, COAT, a, z, w, h, r)
    patch(f, ROBE, -8, 5.2, 1.05, 1.15, 9)
    if not fd:
        f.sub(Tube([ROBE.on(f, 0, z, 5)[0] for z in (20.8, 19.5, 18.0)], [0.12] * 3), k=0.05)  # neck opening of the robe


def feather(f, p, d, n, ln, w):
    """Moulted feather stuck in at p, pointing along d, its flat side toward n."""
    d = _n(d)
    n = _n(n - d * (n @ d))
    R = np.stack([np.cross(d, n), d, n], 1)
    t = config.fdm_pick(0.34, 0.56)
    F = Local(p, R)

    def vane(X, Y, Z):
        x, y, z = local(F, *np.broadcast_arrays(X, Y, Z))
        u = np.clip((y / ln - 0.12) / 0.88, 0, 1)
        e = w * 1.55 * np.clip(np.sin(math.pi * u ** 0.75), 0, 1) ** 0.7
        z = z - 0.05 * y * y / ln  # curved a little
        if not config.FDM:
            e = e - 0.35 * np.clip(1 - np.abs(y - 0.55 * ln - 0.5 * np.abs(x)) / 0.16, 0, 1) * (x > 0)  # split in the vane
        return smax(smax(0.75 * (np.abs(x) - e), np.abs(z) - t, 0.2), np.abs(y - 0.56 * ln) - 0.46 * ln, 0.1)
    c = p + d * ln * 0.55
    f.add(Func(vane, c - ln * 0.75, c + ln * 0.75), k=0.05)
    f.add(Tube([p - d * 0.5, p + d * ln * 0.88], [t + 0.16, t + 0.04]), k=0.06)


def head(f):
    global CROWN
    fd = config.FDM
    L = Local(HEAD_C, HEAD_R, HS)
    f.add(Cone(V(X0, Y0 - 0.2, 21.4), L.p((0, 0.35, -1.2)), 1.05, 0.95), k=0.3)
    body, det, _P = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="none", jaw=0.9, age=1.0)
    f.apply_ops(body)
    for sx in (-1, 1):
        f.sub(L.ell((sx * 1.28, -1.5, -1.05), (0.36, 0.45, 0.5)), k=0.35)
    f.apply_ops(det)
    f.add(L.cone((0, -2.3, 0.1), (0, -2.85, -0.6), 0.28, 0.4), k=0.1)
    for sx in (-1, 1):  # bushy brows
        f.add(Tube([L.p((sx * 0.25, -2.3, 0.5)), L.p((sx * 0.8, -2.2, 0.72)), L.p((sx * 1.4, -1.75, 0.45))], [config.fdm_pick(0.27, 0.42)] * 3), k=0.1)
    # long beard: broad locks from cheek to cheek, falling over the chest and drawn to a point
    r0, r1 = config.fdm_pick((0.62, 0.34), (0.75, 0.55))
    f.add(Union([L.ell((0, -1.45, -2.0), (1.15, 0.75, 0.8)), Cone(L.p((0, -1.5, -2.2)), V(X0 - 0.15, Y0 - 2.6, 17.6), 0.85, 0.5)], 0.4), k=0.2)
    for i, x in enumerate(np.linspace(-1, 1, config.fdm_pick(8, 5))):
        a = L.p((1.45 * x, -1.95 + 1.0 * x * x, -1.35 - 0.55 * (1 - x * x)))
        z = 14.6 + 3.4 * abs(x) ** 1.3 + 0.35 * (i % 2)
        m = V(X0 - 0.1 + 1.35 * x, Y0 - 3.05 + 0.6 * x * x, 19.4)
        e = V(X0 - 0.2 + 0.75 * x, Y0 - 2.95 + 0.25 * abs(x), z)
        P = spline([a, m + (a - m) * 0.45 + D(0.15 * (-1) ** i, -0.25, 0), m + (e - m) * 0.45 + D(-0.18 * (-1) ** i, 0, 0), e], 6)
        f.add(Tube(P, np.linspace(r0, r1, len(P))), k=0.02)
    for sx in (-1, 1):  # moustache
        f.add(Tube(spline([L.p((sx * 0.1, -2.45, -1.15)), L.p((sx * 0.75, -2.4, -1.4)), L.p((sx * 1.35, -2.0, -1.35)), L.p((sx * 1.95, -1.6, -0.95))], 5), np.linspace(0.42, config.fdm_pick(0.3, 0.5), 16)), k=0.08)
    # turban: bands wound crosswise round a core
    f.add(L.ell((0, 0.3, 1.75), (2.35, 2.55, 1.55)), k=0.1)
    A = np.linspace(0, 2 * math.pi, 37)
    for z, rx, ry, tx, ty in ((0.95, 2.05, 2.35, -6, 5), (1.45, 2.2, 2.45, 8, -14), (1.65, 2.15, 2.4, 6, 15), (2.25, 1.85, 2.1, -4, -10), (2.6, 1.45, 1.7, 8, 9), (3.05, 0.85, 1.05, 0, -6)):
        T = Local(L.p((0, 0.3, z)), HEAD_R @ rot_matrix(tx, ty, 0), HS)
        f.add(Tube([T.p((rx * math.cos(a), ry * math.sin(a), 0)) for a in A], [config.fdm_pick(0.6, 0.66)] * 37), k=0.05)
    f.add(L.ell((0, 0.3, 3.2), (0.8, 0.9, 0.65)), k=0.1)
    CROWN = float(L.p((0, 0.3, 3.85))[2] - H)
    P = [L.p((0.9, 2.5, 1.0)), L.p((1.2, 3.3, -0.6)), V(X0 + 1.5, Y0 + 2.6, 19.8), V(X0 + 1.7, Y0 + 3.1, 17.0)]  # loose end down the back
    for dx in (-0.4, 0.4):
        f.add(Tube(spline([p + D(dx, 0, 0) for p in P], 5), np.linspace(0.6, 0.75, 16)), k=0.15)
    # feathers behind his left ear
    out = HEAD_R @ D(1, 0, 0)
    for y, d, ln, w in config.fdm_pick(((-0.6, (0.35, 0.25, 1), 4.6, 0.62), (0.4, (0.6, 0.55, 0.9), 5.0, 0.68), (1.3, (0.65, 0.95, 0.6), 4.2, 0.6)), ((-0.4, (0.4, 0.2, 1), 4.4, 0.75), (1.0, (0.7, 0.8, 0.7), 4.6, 0.75))):
        feather(f, L.p((2.25, y, 1.6)), HEAD_R @ D(*d), out + D(0, -0.6, 0), ln, w)


# ------------------------------------------------------------------ ground and nest wall
WL = Local(V(5.4, 5.0, SAND - 0.4), rot_matrix(0, 0, 12))  # nest wall: local x along it, -y its front
WX, WY = 4.2, 1.8
HOLES = ((-1.75, 5.2), (1.75, 5.2), (0.0, 1.7))


def ground(f, R_top):
    n1, n2 = Noise2(5.0, 11), Noise2(1.1, 4)

    def sand(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[..., :1], Y[..., :1]
        r = np.hypot(x, y)
        top = SAND + 0.12 * n1(x, y) + 0.05 * n2(x, y) + 0.12 * np.sin(2.6 * (0.5 * x + y) + 1.6 * n1(x, y)) - 0.5 * np.clip((r - R_top + 1.0) / 0.9, 0, 1) ** 2
        return np.maximum(0.7 * (Z - H - top), r - R_top - 1)
    f.add(Func(sand, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 1.4)))
    n3 = Noise2(1.3, 8)
    bh, bw = 1.75, 3.3
    gr = config.fdm_pick(0.2, 0.14)

    def wall(X, Y, Z):
        x, y, z = local(WL, *np.broadcast_arrays(X, Y, Z))
        row = np.floor(z / bh)
        ez = np.abs(z / bh - row - 0.5) * bh
        joint = np.abs((x / bw + 0.5 * (row % 2)) % 1 - 0.5) * bw
        jy = np.abs((y / bw + 0.25 + 0.5 * (row % 2)) % 1 - 0.5) * bw
        face = np.where(np.abs(y) - WY > np.abs(x) - WX, joint, jy)
        g = gr * np.maximum(np.clip(1 - (bh / 2 - ez) / 0.22, 0, 1), np.clip(1 - (bw / 2 - face) / 0.22, 0, 1))
        wear = 0.0 if config.FDM else 0.1 * n3(x + 0.7 * y, z)
        side = smax(np.abs(x) - WX, np.abs(y) - WY, 0.5) + g + wear
        d = smax(side, z - 10.5, 0.35)
        step = np.maximum(2.2 - x, 8.75 - z)  # broken corner, one brick lower
        return 0.8 * smax(d, -step, 0.3)
    f.add(Func(wall, WL.c - D(6.2, 5.2, 1), WL.c + D(6.2, 5.2, 11.5)), k=0.08)
    for hx, hz in HOLES:  # nest holes with pointed heads, a clay lip below
        def hole(X, Y, Z, hx=hx, hz=hz):
            x, y, z = local(WL, *np.broadcast_arrays(X, Y, Z))
            u = np.abs(x - hx)
            return smax(smax(u - 1.08, 0.72 * (u + z - hz - 2.9), 0.15), np.maximum(hz - z, y + WY - 1.7), 0.1)
        c = WL.p((hx, -WY, hz + 1.4))
        f.sub(Func(hole, c - 2.6, c + 2.6), k=0.12)
        f.add(WL.cone((hx - 1.15, -WY - 0.12, hz - 0.18), (hx + 1.15, -WY - 0.12, hz - 0.18), config.fdm_pick(0.45, 0.55)), k=0.12)
    dove(f, Local(WL.p((-1.7, -0.2, 10.35)), WL.R @ rot_matrix(0, 0, 30), 0.98), turn=-28)
    dove(f, Local(WL.p((1.75, -WY - 0.1, 5.0)), WL.R @ rot_matrix(8, 0, 0), 0.8), turn=24, legs=False, tail=False)
    # fallen brick and scattered seed
    f.add(Box(V(9.3, -2.2, SAND + 0.35), (1.0, 1.5, 0.75), 0.25, rot_matrix(8, 6, 35)), k=0.08)
    rng = np.random.default_rng(21)
    r = config.fdm_pick(0.34, 0.55)
    for _ in range(config.fdm_pick(34, 14)):
        a, q = rng.uniform(0, 6.28), 3.0 * math.sqrt(rng.uniform())
        x, y = 4.6 + 1.3 * q * math.cos(a), -5.4 + q * math.sin(a)
        if math.hypot(x, y) > R_top - 1.2:
            continue
        b = rng.uniform(0, 3.14)
        f.add(Cone(V(x, y, SAND + 0.12), V(x + 0.32 * math.cos(b), y + 0.32 * math.sin(b), SAND + 0.12), r), k=0.04)


def build(seed=1751):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 36.0), config.vox(0.125))
    ground(f, R_top)
    toes = []
    for sx, x, y, d in ((1, X0 + 1.7, Y0 - 1.9, (0.35, -1)), (-1, X0 - 1.6, Y0 - 2.3, (-0.3, -1))):
        A = V(x, y, SAND + 1.0)
        f.add(Cone(A, A + D(0, 1.4, 2.5), 0.7, 0.9), k=0.2)
        body, det = bare_foot_ops(A, d, H + SAND - 0.05, s=0.95)
        f.apply_ops(body)
        toes += det
    f.add(ROBE, k=0.05)
    arms(f)
    clothes(f)
    f.apply_ops(toes)
    head(f)
    flying_dove(f)
    return finish(f, META["diam"])


def measure_height(m):
    """Top of the turban above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dove_keeper.py",
#  "items": [
#   {"id": "detail:dove_keeper", "name": "Dove Keeper", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/dove_keeper.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["desert", "urban"],
#     "features": ["doves", "feathers in the turban", "long beard", "mud-brick nest wall", "patched robe", "scattered seed"],
#     "gear": ["message tubes", "seed pouch", "turban"],
#     "pose": ["face raised, both hands opened upward, a message dove just leaving the right one"],
#     "race": ["human"],
#     "role": ["dove keeper"]}}
#  ]}
# ///

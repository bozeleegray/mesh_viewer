"""Gas Spore Fungus, Large, 50 mm base: a drifting puffball that passes for a beholder until it is too close.

Body: a bloated, lopsided gas bag, sagging toward its roots, crusted with flat veil patches that thin out down the
sides and with crater-like vents. The likeness is all fungus: the "central eye" is a bulging growth with ring-shaped
zones and a star-shaped split for a pupil, its "lids" are bracket fungi, and the "mouth" is a ragged tear across
gills. The ten "eyestalks" are toadstools, each cap with a pit and a button where the eye would be.

Support: a rope of twisted mycelium grows out of the ribs of a dead adventurer, the spore's last victim, and holds
the bag up. Tendrils hang round it, some rooted in the floor.

Base (rocky): the skeleton on its back with one knee up, its sword, three young gas spores budding from
the skull, the hip and the floor, toadstools and stalagmites.

No SRD stat block, so the base is engraved with the name only. The pose and scene are original.

Conventions: millimetres, Z up, the spore faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, Sphere, frame, rot_matrix, smin
from detailed.canine import _n
from detailed.folk import Torus, mushroom_ops
from detailed.undead import Tube, arm_ops, leg_ops, pelvis_ops, rf, ribcage_ops, skull_ops, spline

META = {"name": "Gas Spore Fungus", "diam": 50.0, "size": "L", "height": 53.6, "color": (150, 128, 150)}
TAGS = {"category": "monster", "race": "gas spore", "creature_type": "plant", "role": "beholder mimic",
        "weapons": ["tendrils"], "gear": ["skeleton", "sword"], "armor": "none",
        "features": ["false eye", "gill mouth", "toadstool eyestalks", "gas bag", "mycelium", "young gas spores"],
        "pose": "drifting, rooted in the ribs of a dead adventurer"}
UP = np.array([0, 0, 1.0])
R0 = 11.6
# azimuth (0 = front, + = its left), elevation on the bag, length, sideways bend, cap radius
STALKS = ((-28, 50, 10.5, -0.5, 2.1), (24, 56, 12.5, 0.45, 2.3), (-66, 42, 11.0, 0.4, 2.2), (62, 38, 10.5, -0.5, 2.2),
          (-104, 58, 13.0, -0.4, 2.4), (100, 60, 12.0, 0.5, 2.1), (-142, 38, 10.5, 0.5, 2.3), (142, 42, 11.5, -0.4, 2.4),
          (180, 62, 12.0, 0.4, 2.0), (10, 84, 11.5, -0.3, 2.5))


def _dir(az, el):
    a, e = math.radians(az), math.radians(el)
    return np.array([math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e)])


def build(seed=1055):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    V = lambda p: np.asarray(p, float) + (0, 0, H)  # noqa: E731
    fdm = config.FDM
    rng = np.random.default_rng(seed)
    f = Field((-R_b, -R_b, H - 0.7), (R_b, R_b, H + 56.0), config.vox(0.178))
    n_big, n_mid, n_fine = Noise3(6.0, seed), Noise3(1.7, seed + 1), Noise3(0.55, seed + 2)
    C = V((0, 0.6, 26.0))

    # ---- the gas bag: a lumpy sphere drawn out into a root at the bottom
    def bag(X, Y, Z):
        x, y, z = X - C[0], Y - C[1], Z - C[2]
        r = np.sqrt(x * x + y * y + z * z) + 1e-6
        ang = np.arctan2(x, y)
        low = np.clip(-z / r - 0.25, 0, 1)
        R = R0 * (1 + 0.035 * z / r) + 0.6 * n_big(X, Y, Z) + 0.1 * n_mid(X, Y, Z) + 0.035 * n_fine(X, Y, Z)
        R = R + low * 0.45 * np.sin(17 * ang + 1.2 * n_mid(X, Y, Z))  # stretched folds toward the root
        neck = np.sqrt((x - 0.05 * z) ** 2 + (y - 0.6) ** 2) - (1.9 + 0.055 * np.clip(z + 21, 0, 15) ** 1.6)
        neck = np.maximum(neck, np.maximum(z + 6, -15.5 - z))
        return smin(r - R, neck * 0.85, 3.0) * 0.92
    f.add(Func(bag, C - (13.5, 13.5, 16.5), C + (13.5, 13.5, 13.5)))

    def on_bag(d):
        return f.surface_point(C, d, 16.0)

    eye_d = _dir(0, 6)
    mouth_d = _dir(0, -32)

    # ---- veil patches, large and close together on the crown
    stalk_d = [_dir(a, e) for a, e, *_ in STALKS]
    n = 330
    for i in range(n):
        z = 1 - 2 * (i + 0.5) / n
        a = 2.39996 * i + rng.uniform(-0.2, 0.2)
        d = np.array([math.sqrt(1 - z * z) * math.sin(a), -math.sqrt(1 - z * z) * math.cos(a), z])
        if z < -0.45 or rng.uniform() > 0.3 + 0.75 * (z + 0.45) or d @ eye_d > 0.84 or d @ mouth_d > 0.86:
            continue
        if max(d @ s for s in stalk_d) > 0.985:
            continue
        p = on_bag(d)
        u, v, w = frame(d, rng.normal(size=3))
        s = rng.uniform(0.55, 0.95) * (0.75 + 0.45 * max(z, 0))
        f.add(Displace(Ellipsoid(p - d * 0.05, (s * rng.uniform(1.0, 1.5), s, 0.5), np.stack([u, v, w], 1)),
                       lambda X, Y, Z: 0.12 * n_fine(X, Y, Z), 0.12), 0.1)

    # ---- vents: raised craters
    for az, el, s in ((-58, 8, 1.25), (66, 2, 1.0), (118, 22, 1.45), (-128, 10, 1.1), (166, -4, 1.3), (-40, -30, 0.8), (-168, 32, 1.0)):
        d = _dir(az, el)
        p = on_bag(d)
        f.add(Cone(p - d * 0.8, p + d * 0.55 * s, 1.9 * s, 0.72 * s + 0.65), 0.6)
        f.sub(Cone(p + d * 1.8 * s, p - d * 0.9 * s, 0.72 * s, 0.3 * s), 0.12)

    # ---- the false eye
    e = on_bag(eye_d)
    E = Local(e, rot_matrix(-6, 0, 0))
    f.add(E.ell((0, 1.2, 0), (5.0, 3.0, 4.7)), 1.0)
    f.add(Displace(E.sphere((0, 1.0, 0), 3.9), lambda X, Y, Z: 0.05 * n_mid(X, Y, Z), 0.06), 0.2)
    for r, w in ((2.95, 0.24), (2.05, 0.2)):  # growth zones
        y = 1.0 - math.sqrt(3.9 ** 2 - r * r)
        f.sub(Displace(Torus(E.p((0, y, 0)), E.R @ np.array([0, -1.0, 0]), r, w), lambda X, Y, Z: 0.08 * n_mid(X, Y, Z), 0.08), 0.08)
    f.sub(E.ell((0, -3.0, 0), (0.95, 1.1, 1.1)), 0.15)  # star-shaped split, like an earthstar
    for i in range(7):
        a = 2 * math.pi * (i + 0.3 * rng.uniform()) / 7
        L = rng.uniform(1.35, 1.75)
        f.sub(Cone(E.p((0.5 * math.cos(a), -2.75, 0.5 * math.sin(a))), E.p((L * math.cos(a), -2.6, L * math.sin(a))), 0.42, 0.16), 0.08)
    f.add(E.sphere((0, -1.9, 0), 0.55), 0.1)

    # bracket fungi for lids: overlapping shelves with growth rings on top
    def bracket(p, out, w, L, t, tilt=0.0, up=UP):
        out = _n(out)
        nn = _n(up - out * (up @ out))
        out, nn = _n(out + nn * tilt), _n(nn - out * tilt)
        M = np.stack([np.cross(out, nn), out, nn], 1)
        shelf = Ellipsoid(p, (w, L, t), M)
        f.add(Displace(shelf, lambda X, Y, Z: 0.12 * n_mid(X, Y, Z), 0.14), 0.3)
        for q in (0.62, 0.84):
            P = [p + M @ np.array([w * q * math.sin(a), L * q * math.cos(a), t * math.sqrt(1 - q * q) + 0.04]) for a in np.linspace(-1.4, 1.4, 15)]
            f.sub(Tube(P, np.full(15, 0.17)), 0.06)
    for a, w, L in ((-52, 2.4, 2.3), (52, 2.4, 2.3), (-27, 2.8, 2.9), (27, 2.8, 2.9), (0, 3.2, 3.4)):
        s, c = math.sin(math.radians(a)), math.cos(math.radians(a))
        bracket(E.p((4.0 * s, -0.7 + 1.2 * s * s, 3.95 * c)), E.R @ np.array([0.45 * s, -1.0, -0.12]), w, L, 0.85, 0.0, _n(np.array([0.8 * s, 0, 1.0])))
    for a, w in ((-38, 2.3), (38, 2.3), (0, 2.7)):
        s, c = math.sin(math.radians(a)), math.cos(math.radians(a))
        bracket(E.p((4.2 * s, 0.1 + 0.8 * s * s, -4.1 * c)), E.R @ np.array([0.4 * s, -1.0, 0.1]), w, 2.1, 0.7, 0.0, _n(np.array([-0.8 * s, 0, 1.0])))

    # ---- the false mouth: a tear across the gills
    az = np.linspace(-46, 46, 25)
    line = [on_bag(_dir(a, -37 + 13 * (a / 46) ** 2)) for a in az]
    prof = 0.45 + 1.35 * np.cos(np.radians(az * 1.85)).clip(0) ** 0.7
    for g in (-1, 1):  # ragged lips
        P = [p + UP * g * (w + 0.25) + _n(p - C) * 0.05 for p, w in zip(line, prof)]
        rs = 0.78 + 0.14 * np.sin(np.arange(25) * 1.9 + g)
        f.add(Displace(Tube(P, rs), lambda X, Y, Z: 0.12 * n_fine(X, Y, Z), 0.12), 0.35)
    f.sub(Tube([p + _n(p - C) * 0.35 for p in line], prof), 0.12)
    m = 12 if fdm else 14
    for i in range(m):  # gills, set back in the tear
        a = -39 + 78 * i / (m - 1)
        k = np.interp(a, az, np.arange(25))
        p = np.array([np.interp(k, np.arange(25), np.array(line)[:, j]) for j in range(3)])
        w = np.interp(a, az, prof)
        d = _n((p - C) * (1, 1, 0))
        side = np.cross(UP, d)
        f.add(Ellipsoid(p - d * 1.05, (config.fdm_pick(0.46, 0.62), 1.35, w + 0.7), np.stack([side, d, UP], 1)), 0.08)

    # ---- bracket fungi climbing the back and the left flank
    for az_, el, w in ((104, -8, 3.0), (112, -22, 2.4), (92, -26, 1.9), (-150, -14, 3.2), (-138, -26, 2.5), (-164, -28, 2.1), (150, 22, 2.4), (-96, 14, 2.3)):
        d = _dir(az_, el)
        bracket(on_bag(d) - d * 0.3, d * (1, 1, 0), w, w * 0.8, 0.8, 0.12)

    # ---- toadstool "eyestalks"
    for i, (a, el, L, bend, cr) in enumerate(STALKS):
        d = stalk_d[i]
        p = on_bag(d) - d * 0.8
        side = _n(np.cross(UP, d) if el < 80 else np.array([1.0, 0, 0]))
        out = _n(d * (1, 1, 0) + 1e-6)
        q = [p, p + d * L * 0.3, p + d * L * 0.58 + side * bend * 2.4 + UP * 0.6, p + d * L * 0.8 + side * bend * 2.0 + UP * 2.0,
             p + d * L * 0.95 + side * bend * 0.6 + UP * 2.8]
        P = spline(q, 7)
        t = np.linspace(0, 1, len(P))
        f.add(Displace(Tube(P, 0.78 + 0.75 * (1 - t) ** 2.2 + 0.06 * np.sin(19 * t + i)), lambda X, Y, Z: 0.05 * n_fine(X, Y, Z), 0.05), 0.7)
        k = int(0.7 * len(P))  # ring on the stem
        f.add(Cone(P[k], P[k] - _n(P[k + 1] - P[k]) * 0.7, 0.95, 1.35), 0.08)
        w = _n(P[-1] - P[-3]) * 0.5 + (_n(out + 0.25 * UP) * 0.9 if el < 80 else np.array([-0.2, -0.9, 0.5]))
        w = _n(w)  # the caps turn outward, like eyes
        u, v, w = frame(w)
        M = np.stack([u, v, w], 1)
        top = P[-1]
        f.add(Displace(Ellipsoid(top + w * 0.3, (cr * 1.18, cr * 1.18, cr * 0.72), M), lambda X, Y, Z: 0.12 * n_mid(X, Y, Z), 0.12), 0.12)
        f.sub(Torus(top - w * cr * 0.62, w, cr * 0.75, 0.55), 0.15)  # undercut below the rim
        f.add(Tube([P[-5], P[-3], P[-1], top + w * 0.3], [0.8, 0.85, 0.95, 1.0]), 0.3)
        f.sub(Ellipsoid(top + w * (0.3 + cr * 0.82), (cr * 0.52, cr * 0.46, cr * 0.42), M), 0.12)
        f.add(Sphere(top + w * (0.3 + cr * 0.32), cr * 0.3), 0.06)
        for j in range(7):  # patches round the pit
            b = 2 * math.pi * (j + 0.35 * rng.uniform()) / 7
            r = 0.78
            f.add(Ellipsoid(top + w * (0.3 + cr * 0.72 * math.sqrt(1 - r * r)) + (u * math.cos(b) + v * math.sin(b)) * cr * 1.18 * r - w * 0.12, (0.62, 0.62, 0.4), M), 0.1)

    # ---- the dead adventurer, on his back, head to -x
    Rl = np.array([[0, 0, -1.0], [1.0, 0, 0], [0, -1.0, 0]])  # chest up, head toward -x
    rc = V((-1.6, 2.0, 2.0))
    ops, info = ribcage_ops(rc, Rl, 1.3, r=0.42, droop=0.3)
    f.apply_ops(ops)
    f.add(Tube([V((-7.0, 2.0, 0.6)), V((-1, 2, 0.1)), V((6.5, 2, 0.6))], [0.75, 0.9, 0.75]), 0.1)
    ops, hip = pelvis_ops(V((6.6, 2.2, 1.3)), Rl @ rot_matrix(0, 0, 6), 1.3)
    f.apply_ops(ops)
    sk = V((-10.4, 1.0, 2.0))
    ops, _ = skull_ops(sk, rot_matrix(0, 0, -20) @ Rl @ rot_matrix(0, 0, -62), 1.15, jaw_open=24)
    f.apply_ops(ops)
    h = hip["hips"]
    f.apply_ops(leg_ops(h[1], V((12.4, 6.2, 6.6)), V((16.6, 7.4, 0.8)), (0, 1, 0), (0, 0, 1), 0.68))
    f.apply_ops(leg_ops(h[-1], V((13.0, -3.0, 1.1)), V((19.4, -6.4, 0.7)), (0, -1, 0), (0, 0, 1), 0.68))
    for A, d in ((V((16.6, 7.4, 0.6)), (0.9, 0.25, 0)), (V((19.4, -6.4, 0.5)), (0.25, -0.9, 0))):
        d = _n(d)
        s = np.cross(UP, d)
        f.add(Ellipsoid(A - d * 0.4, (1.0, 0.8, 0.7)), 0.2)
        for j in range(-2, 3):
            f.add(Cone(A + s * j * 0.25, A + d * (2.6 - 0.2 * abs(j)) + s * j * 0.6 - UP * 0.2, 0.5, rf(0.36)), 0.05)
    S = info["shoulders"]
    hands = (V((-9.5, -9.6, 0.7)), V((-10.6, 12.2, 0.7)))
    f.apply_ops(arm_ops(S[-1], V((-3.6, -6.2, 0.9)), hands[0], np.array([0, -1.0, 0]), 0.58))
    f.apply_ops(arm_ops(S[1], V((-3.4, 10.0, 0.9)), hands[1], np.array([0, 1.0, 0]), 0.58))
    for W, d in zip(hands, ((-0.8, -0.55, 0), (-0.9, 0.35, 0))):
        d = _n(d)
        s = np.cross(UP, d)
        f.add(Ellipsoid(W + d * 0.4, (0.9, 0.9, 0.55)), 0.15)
        for j in range(4):
            g = (j - 1.5) * 0.42
            a = W + d * 0.8 + s * g
            f.add(Tube([a, a + d * 1.1 + s * g * 0.5 + UP * 0.25, a + d * 2.1 + s * g * 0.9 - UP * 0.3], [rf(0.34)] * 3), 0.04)

    # ---- the rope of mycelium, out of the ribs and into the bag
    root, top = V((-0.8, 2.0, 0.4)), C + np.array([-0.6, 1.2, -12.0])
    N = 30
    ax = [root + (top - root) * t + np.array([1.0, 0.3, 0]) * math.sin(math.pi * t) for t in np.linspace(0, 1, N)]
    wr = 1.0 + 1.1 * (2 * np.linspace(0, 1, N) - 1) ** 2
    f.add(Tube(ax, 0.55 + wr), 0.5)
    for j in range(6):
        P = [c + np.array([math.cos(b), math.sin(b), 0]) * (r + 0.35) for c, r, b in zip(ax, wr, j * math.pi / 3 + np.linspace(0, 3.4 + 0.3 * j, N))]
        f.add(Displace(Tube(P, np.full(N, 0.72 + 0.12 * (j % 3))), lambda X, Y, Z: 0.08 * n_fine(X, Y, Z), 0.08), 0.18)
    for j in range(13):  # roots spreading through the bones and over the floor
        b = 2 * math.pi * j / 13 + rng.uniform(-0.15, 0.15)
        L = rng.uniform(6.0, 10.5)
        d, s = np.array([math.cos(b), math.sin(b), 0]), np.array([-math.sin(b), math.cos(b), 0])
        w = rng.uniform(-1.4, 1.4)
        P = spline([root + d * 0.6 + UP * 5.0, root + d * 2.4 + UP * 3.9, root + d * 4.1 + s * w * 0.6 + UP * 1.4, root + d * (4.1 + 0.5 * L * 0.6) + s * w - UP * 0.2,
                    root + d * (4.1 + L * 0.6) - s * w * 0.4 - UP * 0.3], 6)
        f.add(Tube(P, np.linspace(0.95, rf(0.42), len(P))), 0.25)

    # ---- hanging tendrils: (azimuth, start elevation, floor point or None, length)
    for j, (a, el, foot) in enumerate(((-38, -58, (-8.2, -14.0)), (30, -60, (8.4, -12.6)), (88, -56, (16.8, 1.6)), (-92, -54, (-17.5, 4.4)),
                                       (142, -56, (8.4, 15.6)), (-150, -58, (-7.4, 17.4)), (-6, -64, None), (60, -62, None), (-66, -62, None), (178, -60, None))):
        d = _dir(a, el)
        p = on_bag(d) - d * 0.7
        o = _n(d * (1, 1, 0))
        s = np.cross(UP, o)
        if foot is not None:
            q = V((*foot, 0.2))
            P = spline([p, p + d * 2.2, (p * 0.6 + q * 0.4) + s * 1.3 + o * 0.6, (p * 0.25 + q * 0.75) - s * 1.0, q, q + o * 1.6 + s * 0.8 - UP * 0.2], 7)
            r1 = 0.55
            f.add(Cone(q - UP * 0.4, q + UP * 0.9, 1.4, 0.6), 0.5)
        else:
            L = (7.5, 9.0, 8.0, 9.5)[j - 6]
            P = spline([p, p + d * 2.0, p + d * 2.0 - UP * L * 0.45 + s * 0.9, p + d * 1.6 - UP * L * 0.8 - s * 0.6, p + d * 2.6 - UP * L + o * 0.8,
                        p + d * 3.0 - UP * (L - 1.5) + o * 1.9, p + d * 2.6 - UP * (L - 2.2) + o * 1.2], 6)
            r1 = 0.5
        t = np.linspace(0, 1, len(P))
        f.add(Tube(P, r1 + 0.6 * (1 - t) ** 1.6 + 0.08 * np.sin(24 * t + j) * (1 - t)), 0.6)

    # ---- young gas spores budding from the skull, the hip and the floor
    def young(c, r, az_, root_):
        d = _dir(az_, 12)
        f.add(Tube(spline([root_, (np.asarray(root_) + c) / 2 + d * 0.3, c], 5), np.linspace(0.85, 0.6, 11)), 0.3)
        f.add(Displace(Sphere(c, r), lambda X, Y, Z: 0.1 * n_mid(X, Y, Z), 0.1), 0.3)
        f.add(Sphere(c + d * r * 0.6, r * 0.62), 0.15)
        f.sub(Sphere(c + d * r * 1.32, r * 0.3), 0.06)
        f.add(Torus(c + d * r * 0.72, d, r * 0.62, max(0.3, r * 0.13)), 0.12)
        for a in (-70, 0, 70, 180):
            k = _dir(az_ + a, 58)
            tip = c + k * r * 1.75
            f.add(Cone(c + k * r * 0.8, tip, 0.5, rf(0.4)), 0.2)
            f.add(Sphere(tip, max(0.65, r * 0.27)), 0.08)
    young(sk + (-1.2, 1.4, 4.4), 1.9, -25, sk + (0.0, 0.6, 1.0))
    young(V((7.6, -2.2, 6.0)), 2.2, 20, V((6.6, 1.2, 1.4)))
    young(V((13.6, 14.0, 2.6)), 1.7, 150, V((13.4, 13.6, 0.0)))

    # ---- sword on the floor by the right hand
    G = Local(V((-4.5, -15.5, 0.5)), rot_matrix(0, 0, 14))
    f.add(G.box((3.2, 0, 0), (6.6, 0.95, 0.5), 0.2), 0)
    f.add(G.cone((9.4, 0, 0), (11.2, 0, -0.1), 0.85, 0.4), 0.2)
    f.sub(G.box((2.6, 0, 0.62), (5.2, 0.28, 0.3), 0.05), 0.04)
    f.add(G.cone((-3.4, -2.3, 0.1), (-3.4, 2.3, 0.1), 0.62, 0.62), 0.1)
    f.add(G.cone((-3.4, 0, 0.1), (-6.6, 0, 0.1), 0.6, 0.6), 0.1)
    f.add(G.sphere((-7.0, 0, 0.1), 0.95), 0.1)

    # ---- stalagmites and toadstools
    for x, y, h_, r in ((-17.6, 11.6, 6.0, 2.3), (-15.0, 14.6, 3.6, 1.7), (2.6, 20.2, 4.8, 2.0), (18.6, -11.6, 3.4, 1.6), (-20.2, -4.6, 3.8, 1.7)):
        f.add(Displace(Cone(V((x, y, -0.3)), V((x + 0.3, y, h_)), r, 0.5), lambda X, Y, Z: 0.3 * n_mid(X, Y, Z * 0.4) + 0.04 * np.sin(4.2 * Z + 3 * n_big(X, Y, Z)), 0.34), 0.4)
        for b in (0.6, 2.6, 4.5):
            f.add(Cone(V((x + r * math.cos(b), y + r * math.sin(b), -0.3)), V((x + 0.55 * r * math.cos(b), y + 0.55 * r * math.sin(b), h_ * rng.uniform(0.3, 0.55))), 0.9, 0.45), 0.3)
    for x, y, s in ((12.8, -14.6, 2.0), (14.8, -16.0, 1.4), (10.8, -17.0, 1.3), (-16.2, -11.6, 1.7), (-14.4, -13.8, 1.3), (18.6, 9.6, 1.6), (-2.6, 17.6, 1.7), (-0.6, 15.6, 1.2)):
        f.apply_ops(mushroom_ops(V((x, y, -0.2)), (rng.uniform(-0.2, 0.2), rng.uniform(-0.2, 0.2), 1), s, cap=1.0, stem=1.35))

    if fdm:
        f.d -= 0.1
    # ---- trim to the base
    X, Y, Zg = f.grid()
    rad = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, (H - 0.6) - Zg).astype(np.float32)
    k = int(np.ceil((H + 0.4 - f.lo[2]) / f.h))
    f.d[:, :, :k] = np.maximum(f.d[:, :, :k], rad - (R_top - 0.15))
    f.d = np.maximum(f.d, rad - (R_b - 0.05)).astype(np.float32)
    f.fill_voids()
    base, _ = textured_base(D, "rocky", seed=seed)
    parts = (base + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gas_spore_fungus.py",
#  "items": [
#   {"id": "detail:gas_spore_fungus", "name": "Gas Spore Fungus", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 53.6, "preview": "dnd-minis/previews/detail/gas_spore_fungus.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "environment": ["caves", "underdark"],
#     "features": ["false eye", "gas bag", "gill mouth", "mycelium", "toadstool eyestalks", "young gas spores"],
#     "gear": ["skeleton", "sword"],
#     "pose": ["drifting, rooted in the ribs of a dead adventurer"],
#     "race": ["gas spore"],
#     "role": ["beholder mimic"],
#     "theme": ["mushroom"],
#     "weapons": ["tendrils"]}}
#  ]}
# ///

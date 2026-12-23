"""Inugami, Medium, 25 mm base: the dog god of Japanese folklore (Shikoku, Kyushu), a vengeful dog spirit made by a
cruel sorcery and kept by an inugami-mochi family in a jar, to be sent out to possess and curse their enemies. The
spirit bursts out of its broken, rope-bound earthenware jar in a household shrine room, a gaunt, snarling hound
with its body trailing away into a wisp of spirit-mist, paper ofuda talismans torn and fluttering round it.

Built directly as one signed-distance field in the 25 mm frame: a fat earthenware jar on a low stand, its lid
knocked off, cracked open with shards, bound with a rope and hung with torn ofuda talismans; a lean, ribbed
spectral hound rising out of it on a curling wisp, forelegs clawing forward, a snarling muzzle with bared fangs,
pricked ears, a ruff; a toppled offering tray and spilt rice balls.

Base (flagstone): a shrine-room floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Inugami", "diam": 25.0, "size": "M", "height": 18.0, "color": (190, 180, 160)}
TAGS = {"category": "monster", "race": "inugami", "creature_type": "undead", "role": "familiar spirit",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["spectral hound", "broken jar", "ofuda talismans", "spirit wisp"],
        "pose": "bursting out of a jar, forelegs clawing forward"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=3939):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 19.0), config.vox(0.075))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- low stand and the fat earthenware jar
    jc = np.array([1.0, 3.5])
    f.add(Box(np.array([jc[0], jc[1], G + 0.4]), (3.6, 3.6, 0.6), 0.2), k=0.05)  # stand
    S = G + 1.0
    J = np.array([jc[0], jc[1], S + 2.6])
    f.add(Ellipsoid(J, (3.0, 3.0, 2.8)), k=0.1)  # body
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - J[0]) ** 2 + (Y - J[1]) ** 2) - 1.9, np.maximum(Z - (J[2] + 3.4), (J[2] + 1.8) - Z)),
               J + np.array([-2.1, -2.1, 1.6]), J + np.array([2.1, 2.1, 3.6])), k=0.3)  # neck
    f.sub(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - J[0]) ** 2 + (Y - J[1]) ** 2) - 1.3, (J[2] + 1.0) - Z),
               J + np.array([-1.5, -1.5, 0.8]), J + np.array([1.5, 1.5, 4.0])), k=0.1)  # mouth hollow
    f.add(Torus(J + np.array([0, 0, 3.4]), (0, 0, 1), 1.75, fp(0.35, 0.47)), k=0.1)  # lip
    rng = np.random.default_rng(seed)
    hcn = J + np.array([0.2, -2.7, 1.7])  # centre of the burst-out hole
    for k_ in range(6):  # jagged hole: overlapping rotated blocks of different sizes
        off = np.array([rng.uniform(-0.6, 0.6), 0, rng.uniform(-0.5, 0.5)])
        f.sub(Box(hcn + off, (rng.uniform(0.7, 1.2), 1.2, rng.uniform(0.6, 1.0)), 0.04, rot_matrix(0, rng.uniform(-50, 50), rng.uniform(-15, 15))), k=0.02)
    for k_ in range(7):  # cracks running out from the hole
        a = k_ * 2 * math.pi / 7 + 0.3
        dr = np.array([math.cos(a), 0, math.sin(a)])
        p0 = hcn + dr * 1.1
        Q = [p0, p0 + dr * 0.7 + np.array([0.15 * rng.normal(), 0.25, 0.15 * rng.normal()]), p0 + dr * 1.4 + np.array([0.2 * rng.normal(), 0.75, 0.2 * rng.normal()])]
        f.sub(Tube(Q, [fp(0.08, 0.14)] * 3), k=0.02)
    # spirit-mist bursting out of the hole with shards of pottery caught in it
    BP = spline([hcn + np.array([0, 0.6, 0]), hcn + np.array([0.2, -0.9, -0.2]), hcn + np.array([0.6, -2.0, -0.9]), hcn + np.array([1.2, -2.8, -2.0])], 3)
    f.add(Displace(Tube(BP, np.linspace(0.95, fp(0.4, 0.5), len(BP)).tolist()), lambda X, Y, Z: 0.12 * nz(X * 2.5, Y * 2.5, Z * 2.5), 0.15), k=0.3)
    for (t, o, rot) in ((3, (0.55, 0, 0.3), (20, 40, 10)), (5, (-0.5, -0.2, 0.2), (-30, 10, 60)), (7, (0.35, -0.1, -0.45), (50, -20, -30)), (9, (-0.3, 0, 0.35), (10, 70, 20))):
        f.add(Box(BP[t] + np.array(o), (0.55, fp(0.14, 0.46), 0.4), 0.05, rot_matrix(*rot)), k=0.04)  # flying shards
    for (dx, dy, yaw) in ((-6.2, -3.5, 30), (-4.8, -6.5, 70), (5.5, -5.0, -20), (2.0, -6.5, 45)):  # shards on the floor
        f.add(Box(np.array([dx, dy, G + 0.3]), (0.9, 0.6, fp(0.35, 0.46)), 0.1, rot_matrix(0, 10, yaw)), k=0.05)
    # the knocked-off lid: domed, with a knob, a chipped and cracked rim
    lc = np.array([6.0, 2.8, G + 0.1])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - lc[0]) ** 2 + (Y - lc[1]) ** 2 + ((Z - lc[2]) * 3.0) ** 2) - 1.8, lc[2] - 0.3 - Z),
               lc - np.array([2, 2, 0.5]), lc + np.array([2, 2, 1.0])), k=0.05)  # dome
    f.add(Torus(lc + np.array([0, 0, 0.05]), (0, 0, 1), 1.75, fp(0.22, 0.4)), k=0.06)  # rim
    f.add(Tube([lc + np.array([0, 0, 0.5]), lc + np.array([0, 0, 0.9])], [fp(0.25, 0.46)] * 2), k=0.08)  # knob stem
    f.add(Sphere(lc + np.array([0, 0, 1.05]), 0.42), k=0.05)  # knob
    f.sub(Box(lc + np.array([1.75, -0.6, 0.15]), (0.45, 0.5, 0.5), 0.05, rot_matrix(0, 0, -20)), k=0.03)  # chip
    f.sub(Tube([lc + np.array([1.4, -0.4, 0.35]), lc + np.array([0.7, -0.1, 0.6]), lc + np.array([0.3, 0.3, 0.6])], [fp(0.07, 0.12)] * 3), k=0.02)  # crack
    # ofuda talismans pasted flat on the jar, hanging from the rope with torn, curling ends
    for (a, L, torn) in ((-128, 2.0, 1), (-52, 1.9, -1), (-162, 1.6, 1), (-18, 1.7, -1), (-90, 0.0, 1)):
        r = math.radians(a)
        prev = None
        for dz in np.linspace(0.75, 0.75 - L, 4):
            q = 1.0 - (dz / 2.8) ** 2
            rr = 3.0 * math.sqrt(max(q, 0.05))
            p = J + np.array([rr * math.cos(r), rr * math.sin(r), dz])
            n = _n(np.array([(p[0] - J[0]) / 9.0, (p[1] - J[1]) / 9.0, (p[2] - J[2]) / 7.84]))
            if prev is not None:
                m = (p + prev) / 2
                t = _n(prev - p)
                u = _n(np.cross(t, n))
                Rs = np.column_stack([u, n, t])
                f.add(Box(m + n * 0.03, (0.5, fp(0.17, 0.4), np.linalg.norm(p - prev) / 2 + 0.05), 0.04, Rs), k=0.04)
            prev = (p, n)[0]
            pn = n
        if L > 0:
            CQ = spline([prev, prev + pn * 0.3 + np.array([0, 0, -0.25]), prev + pn * 0.65 + np.array([0, 0, 0.05]), prev + pn * 0.45 + np.array([0, 0, 0.3])], 2)
            f.add(Tube(CQ, [fp(0.2, 0.46)] * len(CQ)), k=0.05)  # torn end curling away
    # ---- the spectral hound bursting out on a wisp of spirit-mist
    W = spline([J + np.array([0, 0, 1.5]), J + np.array([0.3, -0.5, 4.0]), J + np.array([-0.4, -1.6, 6.0]), J + np.array([0, -3.0, 7.2])], 4)
    f.add(Displace(Tube(W, np.linspace(1.4, 1.7, len(W)).tolist()), lambda X, Y, Z: 0.15 * nz(X * 2, Y * 2, Z * 2), 0.2), k=0.6)  # wisp tail
    bc = J + np.array([0, -3.6, 7.4])
    f.add(Ellipsoid(bc, (1.7, 2.4, 1.6), rot_matrix(-25, 0, 0)), k=0.6)  # lean chest
    for z in (-0.4, 0.1, 0.6):  # ribs
        f.add(Tube([bc + np.array([-1.4, 0.4, z - 0.3]), bc + np.array([0, -0.2, z - 1.4]), bc + np.array([1.4, 0.4, z - 0.3])], [fp(0.2, 0.45), fp(0.22, 0.47), fp(0.2, 0.45)]), k=0.15)
    # haunches swelling out of the mist, then dissolving into wispy tendrils
    hq = W[len(W) // 2]
    for sx in (-1, 1):
        f.add(Ellipsoid(hq + np.array([sx * 1.1, 0.4, 0.2]), (1.0, 1.4, 1.3), rot_matrix(-30, 0, 0)), k=0.5)  # haunch
        for k_ in range(3):
            a0 = sx * (0.6 + 0.7 * k_)
            p0 = hq + np.array([sx * 1.3, 0.6, -0.5 - 0.3 * k_])
            TQ = [p0 + np.array([0.6 * math.sin(a0 + 1.3 * t) * sx, 0.5 * math.cos(a0 + 1.3 * t), -1.0 * t]) * (1 + 0.15 * t) for t in np.linspace(0, 3.0, 9)]
            TQ = [q + (J + np.array([0, 0, 3.0]) - p0) * (t / 3.0) ** 2 * 0.6 for q, t in zip(TQ, np.linspace(0, 3.0, 9))]
            f.add(Tube(TQ, np.linspace(fp(0.42, 0.52), fp(0.27, 0.46), len(TQ)).tolist()), k=0.15)
    for j in range(9):  # ruff
        a = math.radians(-100 + 25 * j)
        p = bc + np.array([1.5 * math.sin(a), -1.4, 1.0 + 0.6 * math.cos(a)])
        f.add(Cone(p, p + np.array([0.5 * math.sin(a), 0.6, 0.15 + 0.25 * math.cos(a)]), 0.5, rf(0.3)), k=0.2)
    for j in range(7):  # hackles raised along the neck and spine
        p = bc + np.array([0.3 * ((-1) ** j), -1.6 + 0.65 * j, 1.55 - 0.1 * j])
        f.add(Cone(p, p + np.array([0.2 * ((-1) ** j), 0.55, 0.85 - 0.05 * j]), fp(0.36, 0.48), rf(0.18)), k=0.12)
    # forelegs clawing forward
    for sx in (-1, 1):
        sh = bc + np.array([sx * 1.2, -1.4, -0.6])
        el = sh + np.array([sx * 0.4, -1.4, -0.2 + (0.8 if sx > 0 else -0.6)])
        pw = el + np.array([0, -1.6, -1.2 if sx < 0 else 0.2])
        f.add(Tube([sh, el, pw], [0.75, fp(0.5, 0.55), fp(0.42, 0.5)]), k=0.25)
        for k_ in range(4):
            d = _n(np.array([0.25 * (k_ - 1.5), -1.0, -0.7]))
            f.add(Cone(pw, pw + d * 0.9, fp(0.2, 0.3), rf(0.15)), k=0.04)
    # head, enlarged, snarling with a wide gape
    sH = 1.3
    hc = bc + np.array([0, -2.9, 1.8])
    f.add(Tube([bc + np.array([0, -1.2, 0.8]), hc], [1.2, 1.15]), k=0.4)
    f.add(Ellipsoid(hc, (1.1 * sH, 1.2 * sH, 1.05 * sH)), k=0.3)
    mz = hc + np.array([0, -1.9, -0.15]) * sH
    f.add(Cone(hc + np.array([0, -0.6, 0]) * sH, mz, 0.85 * sH, 0.5 * sH), k=0.25)  # muzzle
    f.add(Sphere(mz + np.array([0, -0.15, 0.2]) * sH, 0.32 * sH), k=0.05)  # nose
    f.add(Cone(hc + np.array([0, -0.5, -0.75]) * sH, mz + np.array([0, 0.2, -1.35]) * sH, 0.5 * sH, 0.3 * sH), k=0.15)  # lower jaw, dropped wide
    f.sub(Func(lambda X, Y, Z: np.maximum(np.maximum(np.abs(X - mz[0]) - 0.6 * sH, (Y - (mz[1] + 1.4 * sH))),
                                          np.maximum((Z - (mz[2] - 0.12 * sH)) - 0.55 * (Y - mz[1]) * 0, -((Z - (mz[2] - 0.12 * sH)) + 0.55 * (mz[1] + 1.4 * sH - Y)))),
               mz - np.array([1.2, 0.6, 2.0]), mz + np.array([1.2, 2.2, 0.6])), k=0.05)  # wedge-shaped gape between the jaws
    for sx in (-1, 1):
        f.add(Cone(mz + np.array([sx * 0.32, 0.2, -0.1]) * sH, mz + np.array([sx * 0.32, 0.2, -0.75]) * sH, fp(0.2, 0.3) * sH, rf(0.12)), k=0.02)  # upper fangs
        f.add(Cone(mz + np.array([sx * 0.3, 0.35, -1.15]) * sH, mz + np.array([sx * 0.3, 0.35, -0.65]) * sH, fp(0.18, 0.28) * sH, rf(0.12)), k=0.02)  # lower fangs
        for t in (0.55, 0.85):  # rows of teeth
            f.add(Sphere(mz + np.array([sx * 0.42, t, -0.2]) * sH, fp(0.13, 0.22) * sH), k=0.02)
        f.add(Cone(hc + np.array([sx * 0.7, 0.3, 0.6]) * sH, hc + np.array([sx * 1.15, 0.75, 1.9]) * sH, 0.5 * sH, rf(0.2)), k=0.12)  # pricked ears, laid back
        f.add(Ellipsoid(hc + np.array([sx * 0.55, -0.85, 0.35]) * sH, (0.3 * sH, 0.2 * sH, fp(0.15, 0.2) * sH), rot_matrix(0, sx * 25, 0)), k=0.04)  # slanted eyes
        f.add(Tube([hc + np.array([sx * 0.2, -0.75, 0.62]) * sH, hc + np.array([sx * 0.75, -0.7, 0.55]) * sH], [fp(0.14, 0.4)] * 2), k=0.05)  # scowling brow
        for t in range(3):  # snarl wrinkles on the muzzle
            f.add(Tube([hc + np.array([sx * 0.25, -0.95 - 0.3 * t, 0.68 - 0.12 * t]) * sH, hc + np.array([sx * 0.72, -1.05 - 0.3 * t, 0.3 - 0.12 * t]) * sH],
                       [fp(0.15, 0.42)] * 2), k=0.05)
    HEAD_TOP = float(hc[2] + 1.9 * sH + 0.3 - H)
    # ---- toppled offering tray and spilt rice balls
    tr = np.array([-6.0, 3.5, G])
    f.add(Box(tr + np.array([0, 0, 0.6]), (1.6, 1.6, fp(0.25, 0.46)), 0.1, rot_matrix(30, 0, 20)), k=0.05)
    for (dx, dy) in ((0.5, -2.2), (-1.2, -1.8), (1.6, -1.0)):
        f.add(Ellipsoid(tr + np.array([dx, dy, 0.45]), (0.55, 0.45, 0.55)), k=0.05)
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the hound's ears above the base top."""
    return HEAD_TOP

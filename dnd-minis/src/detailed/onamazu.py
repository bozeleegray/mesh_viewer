"""Onamazu, Medium, 25 mm base: the giant earthquake catfish of Japanese folklore, which lives in the mud beneath the
islands and causes earthquakes when it thrashes, held down by the god of Kashima with the great keystone
(kaname-ishi). It heaves up out of cracked, broken ground, its huge flat head and gaping whiskered mouth rearing,
its body arching through the earth, while the rope-bound kaname-ishi keystone presses down on its back and a
toppled stone lantern and broken roof tiles lie in the fissures.

Built directly as one signed-distance field in the 25 mm frame: cracked ground slabs heaved up at angles around a
fissure; the catfish's broad, flat head with tiny eyes, a wide gaping mouth with lips, two long barbels and four
chin barbels; an arching smooth body with a dorsal fin breaking out of the ground and a tail fin flicking out
further on; the kaname-ishi: a rounded stone bound with a shimenawa rope and paper streamers, pressing on its back;
a toppled stone lantern and roof tiles.

Base (rocky): cracked earth.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Onamazu", "diam": 25.0, "size": "M", "height": 13.0, "color": (80, 85, 70)}
TAGS = {"category": "monster", "race": "onamazu", "creature_type": "monstrosity", "role": "earthquake bringer",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["giant catfish", "barbels", "keystone", "cracked earth"],
        "pose": "heaving out of cracked ground, pinned by the keystone"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=6969):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 15.0), config.vox(0.07))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- cracked ground slabs heaved up around the fissure
    for (x, y, a, tx, ty, sx_, sy_) in ((-6.5, -3.0, 20, 15, -8, 3.0, 2.6), (6.0, -4.5, -30, -12, 10, 2.8, 2.4), (-5.5, 5.5, 60, 10, 12, 2.6, 2.2),
                                        (6.0, 5.0, -50, -14, -10, 2.5, 2.4), (0.5, -8.5, 5, 0, 14, 2.6, 1.6)):
        f.add(Displace(Box(np.array([x, y, G + 0.4]), (sx_, sy_, 0.8), 0.2, rot_matrix(tx, ty, a)), lambda X, Y, Z: 0.12 * nz(X * 2, Y * 2, Z * 2), 0.15), k=0.05)
    # ---- the arching body breaking out of the ground
    body = spline([np.array([4.5, 6.5, G - 0.5]), np.array([2.5, 3.5, G + 3.2]), np.array([0.0, 0.5, G + 4.6]), np.array([-0.5, -2.2, G + 4.6]),
                   np.array([0.0, -4.0, G + 3.8])], 4)
    n = len(body)
    BRr = [1.3 + 0.45 * math.sin(math.pi * i / (n - 1)) for i in range(n)]
    f.add(Tube(body, BRr), k=0.4)
    rngs = np.random.default_rng(seed)
    for i in range(2, n - 2):  # mottled spots over the slimy skin
        d = _n(body[i + 1] - body[i - 1])
        u1 = _n(np.cross(d, (0, 0, 1)))
        u2 = np.cross(u1, d)
        for k_ in range(2):
            a = rngs.uniform(-1.6, 1.6)
            dr = u2 * math.cos(a) + u1 * math.sin(a)
            q = body[i] + d * rngs.uniform(-0.3, 0.3) + dr * BRr[i]
            sz = rngs.uniform(0.3, 0.55)
            f.add(Ellipsoid(q, (sz, sz * 0.8, fp(0.1, 0.16)), np.column_stack([np.cross(d, dr), d, dr])), k=0.1)
    for i in range(3, int(n * 0.72)):  # a continuous, soft-rayed dorsal fin along the arch
        d = _n(body[i + 1] - body[i - 1])
        up = _n(np.array([0, 0, 1.0]) - d * d[2])
        sd = _n(np.cross(d, up))
        t = (i - 3) / (int(n * 0.72) - 4)
        hgt = 0.35 + 1.0 * math.sin(math.pi * min(t * 1.3, 1.0))
        seg = np.linalg.norm(body[i + 1] - body[i - 1]) / 2
        Rf = np.column_stack([sd, d, up])
        f.add(Box(body[i] + up * (BRr[i] + hgt / 2 - 0.15), (fp(0.27, 0.46), seg * 0.75, hgt / 2 + 0.15), 0.12, Rf), k=0.12)
        if not config.FDM and i % 2 == 0:
            for sg in (-1, 1):
                f.sub(Tube([body[i] + up * (BRr[i] + 0.1) + sd * sg * 0.3, body[i] + up * (BRr[i] + hgt * 0.9) + sd * sg * 0.3 - d * 0.25], [0.06, 0.06]), k=0.02)  # rays
    # tail fin flicking out of the ground further back
    tb = np.array([-6.5, 1.5, G + 0.2])
    f.add(Tube(spline([tb + np.array([0.8, 0.6, -0.8]), tb + np.array([0, 0, 1.2]), tb + np.array([-0.4, -0.3, 2.6])], 2), [1.0, 0.85, 0.6, fp(0.45, 0.5), fp(0.4, 0.5)]), k=0.3)
    f.add(Ellipsoid(tb + np.array([-0.6, -0.4, 3.4]), (fp(0.35, 0.55), 1.3, 1.1), rot_matrix(0, 0, 35)), k=0.15)  # tail fin
    # ---- the broad, flat head with a gaping mouth and barbels
    hc = body[-1] + np.array([0, -1.6, 0.0])
    f.add(Ellipsoid(hc, (3.0, 2.5, 1.5)), k=0.4)
    mo = hc + np.array([0, -2.2, -0.2])
    f.sub(Ellipsoid(mo + np.array([0, fp(0.0, -0.45), fp(0.0, -0.1)]), (fp(2.0, 1.7), fp(0.9, 0.6), fp(0.6, 0.4))), k=0.1)  # gaping mouth
    f.add(Ellipsoid(mo + np.array([0, -0.15, 0.55]), (2.1, fp(0.7, 0.8), fp(0.35, 0.62))), k=0.15)  # upper lip
    for s in (-1, 1):
        e = hc + np.array([s * 1.8, -1.2, 0.85])
        f.add(Sphere(e, 0.33), k=0.05)  # tiny eyes
        f.sub(Sphere(e + np.array([s * 0.1, -0.25, 0.05]), fp(0.14, 0.16)), k=0.02)
        b0 = mo + np.array([s * 1.8, 0.2, 0.3])  # long whisker barbels sweeping out and curling, clear of the ground
        B = spline([b0, b0 + np.array([s * 1.6, -1.0, 0.6]), b0 + np.array([s * 3.0, -1.4, -0.3]), b0 + np.array([s * 3.5, -0.8, -1.3]),
                    b0 + np.array([s * 3.0, -0.3, -1.0])], 3)
        f.add(Tube(B, np.linspace(fp(0.45, 0.56), fp(0.3, 0.5), len(B)).tolist()), k=0.08)
        for k_ in (0.6, 1.2):  # short chin barbels curling under the jaw
            c0 = mo + np.array([s * k_, 0.2, -0.5])
            CQ = spline([c0, c0 + np.array([s * 0.15, -0.45, -0.55]), c0 + np.array([s * 0.3, -0.25, -0.95]), c0 + np.array([s * 0.35, 0.1, -0.75])], 2)
            f.add(Tube(CQ, np.linspace(fp(0.33, 0.52), fp(0.28, 0.5), len(CQ)).tolist()), k=0.06)
    HEAD_TOP = float(max(p[2] for p in body) + 2.6 + 2.35 + 4.2 - H)
    # ---- the kaname-ishi keystone bound with a shimenawa, pressing on its back
    ks = body[n // 2] + np.array([0, 0, 2.6])
    f.add(Ellipsoid(ks + np.array([0, 0, 0.6]), (1.8, 1.6, 1.85)), k=0.4)  # smooth, rounded boulder
    for k_ in range(5):  # a carved inscription down its face
        f.sub(Box(ks + np.array([-0.25, -1.55, 1.7 - 0.38 * k_]), (fp(0.18, 0.22), 0.25, fp(0.1, 0.14)), 0.03), k=0.02)
        f.sub(Box(ks + np.array([0.3, -1.55, 1.55 - 0.38 * k_]), (fp(0.14, 0.2), 0.25, fp(0.08, 0.12)), 0.03), k=0.02)
    for st in range(2):  # shimenawa: two strands of straw rope twisted round its waist
        RQ = [ks + np.array([1.85 * math.cos(a), 1.65 * math.sin(a), 0.55 + 0.18 * math.sin(6 * a + st * math.pi)]) for a in np.linspace(0, 2 * math.pi, 41)]
        f.add(Tube(RQ, [fp(0.28, 0.5)] * len(RQ)), k=0.08)
    for a in (-120, -60):  # zigzag shide streamers
        r = math.radians(a)
        out = np.array([math.cos(r), math.sin(r), 0])
        p = ks + np.array([1.95 * math.cos(r), 1.75 * math.sin(r), 0.1])
        for j in range(3):
            q = p + out * 0.2 + np.array([0, 0, -0.65 * j]) + np.array([-math.sin(r), math.cos(r), 0]) * (0.25 if j % 2 else -0.25)
            f.add(Box(q, (0.42, fp(0.3, 0.46), 0.3), 0.05, rot_matrix(0, 0, a + 90)), k=0.03)
    # the tiny Kashima god astride the stone, sword raised to pin the namazu down
    kg = ks + np.array([0.0, 0.2, 2.35])
    f.add(Cone(kg, kg + np.array([0, 0, 1.4]), 0.75, 0.42), k=0.15)  # robed body
    f.add(Ellipsoid(kg + np.array([0, 0.1, 0.2]), (1.0, 0.75, 0.35)), k=0.15)  # robe spread on the stone
    f.add(Sphere(kg + np.array([0, -0.05, 1.75]), 0.42), k=0.1)  # head
    f.add(Cone(kg + np.array([0, 0.05, 2.05]), kg + np.array([0, 0.2, 2.6]), fp(0.3, 0.45), rf(0.2)), k=0.05)  # eboshi cap
    for sg in (-1, 1):
        f.add(Tube([kg + np.array([sg * 0.45, 0, 1.2]), kg + np.array([sg * 0.75, -0.3, 1.8]), kg + np.array([sg * 0.25, -0.35, 2.35])], [fp(0.25, 0.5)] * 3), k=0.08)  # arms raised
    f.add(Tube([kg + np.array([0, -0.35, 2.3]), kg + np.array([0, -0.35, 4.2])], [fp(0.27, 0.52), fp(0.27, 0.5)]), k=0.04)  # sword raised high
    f.add(Box(kg + np.array([0, -0.35, 2.55]), (0.4, fp(0.2, 0.4), fp(0.12, 0.3)), 0.03), k=0.02)  # tsuba
    # ---- toppled stone lantern and roof tiles in the fissures
    tl = np.array([6.5, -1.0, G + 0.8])
    f.add(Tube([tl + np.array([-1.6, 0.6, 0]), tl + np.array([0.6, -0.4, 0.2])], [0.55, 0.55]), k=0.05)
    f.add(Box(tl + np.array([1.1, -0.6, 0.3]), (0.8, 0.8, 0.7), 0.1, rot_matrix(0, 70, -25)), k=fp(0.05, 0.2))
    for (x, y, a) in ((-2.5, -9.0, 20), (3.5, 8.6, -30), (-8.6, -0.5, 70)):
        f.add(Box(np.array([x, y, G + 0.35]), (0.8, 0.6, fp(0.3, 0.46)), 0.1, rot_matrix(12, 0, a)), k=0.03)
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
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the keystone above the base top."""
    return HEAD_TOP

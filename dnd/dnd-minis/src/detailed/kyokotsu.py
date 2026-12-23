"""Kyokotsu, Medium, 25 mm base: the crazy bones of Japanese folklore (Toriyama Sekien), a skeletal ghost with
wild white hair and a tattered white burial robe that rises out of an old well, where its bones were thrown, to
curse with a terrible grudge. It hauls itself up out of the stone well-curb under the well's wooden frame and
pulley, bony hands gripping the rim, skull grinning, its hair and robe streaming, the well bucket dangling on its
rope beside it.

Built directly as one signed-distance field in the 25 mm frame: a round stone well-curb of fitted blocks with a
rim, a wooden frame of two posts and a crossbeam with a pulley wheel, a rope and a hanging bucket; the ghost
rising from the shaft: a ribcage with spine and collarbones under a ragged white robe with hanging sleeves, bony
arms with skeletal fingers clutching the rim, a skull with deep sockets, a nasal hole and grinning teeth, a
hitai-kakushi headband, and long, wild white hair streaming back.

Base (rocky): an overgrown yard.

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

META = {"name": "Kyokotsu", "diam": 25.0, "size": "M", "height": 18.0, "color": (200, 195, 180)}
TAGS = {"category": "monster", "race": "kyokotsu", "creature_type": "undead", "role": "skeletal ghost",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["skeleton", "wild white hair", "burial robe", "old well"],
        "pose": "hauling itself out of a well, hands on the rim"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=4545):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 19.0), config.vox(0.075))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    wc = np.array([0.0, 1.5])
    RW, TW = 4.6, G + 3.6  # well outer radius and rim top
    # ---- stone well-curb: a ring of fitted blocks with a rim
    def curb(X, Y, Z):
        r = np.sqrt((X - wc[0]) ** 2 + (Y - wc[1]) ** 2)
        return np.maximum(np.maximum(r - RW, (RW - 1.3) - r), np.maximum(Z - TW, (G - 0.5) - Z))

    f.add(Func(curb, (wc[0] - RW - 0.2, wc[1] - RW - 0.2, G - 0.6), (wc[0] + RW + 0.2, wc[1] + RW + 0.2, TW + 0.1)), k=0.05)
    for z in (G + 1.2, G + 2.4):  # block courses
        f.sub(Torus(np.array([wc[0], wc[1], z]), (0, 0, 1), RW + 0.05, 0.12 if rf(0.12) == 0.12 else 0.18), k=0.02)
    for j in range(12):
        a = j * 2 * math.pi / 12 + (0.26 if j % 2 else 0)
        p = np.array([wc[0] + (RW + 0.05) * math.cos(a), wc[1] + (RW + 0.05) * math.sin(a), G + 1.8])
        f.sub(Box(p, (0.18, 0.18, 1.9), 0.02, rot_matrix(0, 0, math.degrees(a))), k=0.02)  # vertical joints
    f.add(Torus(np.array([wc[0], wc[1], TW]), (0, 0, 1), RW - 0.65, 0.55), k=0.1)  # rim
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - wc[0]) ** 2 + (Y - wc[1]) ** 2) - (RW - 1.2), np.maximum(Z - (G + 1.6), (G - 0.5) - Z)),
               (wc[0] - RW, wc[1] - RW, G - 0.6), (wc[0] + RW, wc[1] + RW, G + 1.7)), k=0.05)  # the shaft's dark water plug
    # ---- wooden frame, pulley, rope and bucket
    for sx in (-1, 1):
        f.add(Box(np.array([wc[0] + sx * (RW + 0.1), wc[1] + 1.0, G + 7.0]), (0.4, 0.4, 7.2), 0.05), k=0.03)
    beam = np.array([wc[0], wc[1] + 1.0, G + 13.8])
    f.add(Box(beam, (RW + 1.0, 0.45, 0.4), 0.05), k=0.03)
    pw = beam + np.array([1.2, 0, -1.0])
    f.add(Torus(pw, (0, 1, 0), 0.7, 0.25), k=0.03)  # pulley wheel
    f.add(Tube([pw + np.array([0, -0.4, 0]), pw + np.array([0, 0.4, 0])], [0.25, 0.25]), k=0.02)
    f.add(Tube([beam + np.array([1.2, 0, -0.3]), pw], [0.28, 0.28]), k=0.02)
    bk = pw + np.array([0.7, 0, -6.6])
    f.add(Tube([pw + np.array([0.7, 0, 0]), bk + np.array([0, 0, 1.0])], [0.25 if rf(0.25) == 0.25 else 0.3] * 2), k=0.02)  # rope
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - bk[0]) ** 2 + (Y - bk[1]) ** 2) - (0.85 + 0.1 * (Z - bk[2])), np.abs(Z - bk[2]) - 0.8),
               bk - 1.3, bk + 1.3), k=0.03)  # bucket
    f.add(Torus(bk + np.array([0, 0, 0.3]), (0, 0, 1), 0.92, 0.15 if rf(0.15) == 0.15 else 0.18), k=0.02)
    # ---- the skeletal ghost rising from the shaft
    sp = np.array([wc[0] - 0.3, wc[1] - 0.6, G + 1.0])
    S = spline([sp, sp + np.array([0, -0.4, 3.0]), sp + np.array([0, -1.2, 6.0]), sp + np.array([0, -1.8, 8.0])], 4)
    f.add(Tube(S, [1.4, 1.4, 1.35, 1.3, 1.25, 1.2, 1.1, 1.0, 0.9, 0.8, 0.7, 0.6, 0.5]), k=0.4)  # robe column out of the shaft
    rc = sp + np.array([0, -1.3, 6.4])
    f.add(Ellipsoid(rc, (1.5, 1.1, 1.6), rot_matrix(20, 0, 0)), k=0.3)  # ribcage
    for j in range(5):  # ribs
        z = 0.9 - 0.45 * j
        w = 1.35 - 0.06 * j
        f.add(Tube(spline([rc + np.array([-w, 0.1, z]), rc + np.array([-w * 0.7, -1.0, z - 0.2]), rc + np.array([0, -1.2, z - 0.35]),
                           rc + np.array([w * 0.7, -1.0, z - 0.2]), rc + np.array([w, 0.1, z])], 2), [0.2 if rf(0.2) == 0.2 else 0.3] * 9), k=0.05)
    f.add(Box(rc + np.array([0, -1.25, 0.1]), (0.18, 0.12, 0.9), 0.05), k=0.04) if rf(0.18) == 0.18 else f.add(Box(rc + np.array([0, -1.25, 0.1]), (0.3, 0.3, 0.9), 0.05), k=0.04)  # sternum
    for sx in (-1, 1):  # collarbones
        f.add(Tube([rc + np.array([0, -1.0, 1.35]), rc + np.array([sx * 1.4, -0.4, 1.55])], [0.22, 0.22]), k=0.05)
    # ragged robe draped from the shoulders
    for j in range(11):
        a = math.radians(-160 + 320 * j / 10)
        d = np.array([math.sin(a), math.cos(a), 0])
        if abs(a) > math.radians(130):
            continue
        p = rc + d * 1.35 + np.array([0, 0.2, 1.2])
        f.add(Cone(p, p + d * 0.5 + np.array([0, 0.3, -3.2 - 0.6 * (j % 3)]), 0.6, rf(0.3)), k=0.2)
    # bony arms with skeletal fingers clutching the rim
    for sx in (-1, 1):
        sh = rc + np.array([sx * 1.5, -0.3, 1.3])
        hd = np.array([wc[0] + sx * 2.6, wc[1] - 2.9, TW + 0.55])
        el = (sh + hd) / 2 + np.array([sx * 0.9, -0.2, 0.9])
        f.add(Tube([sh, el], [0.3, 0.28]), k=0.08)
        f.add(Tube([el, hd], [0.26, 0.24]), k=0.08)
        f.add(Sphere(el, 0.36), k=0.05)
        f.add(Ellipsoid(sh + np.array([0, 0.2, -0.5]), (0.6, 0.6, 0.9)), k=0.2)  # tattered sleeve
        f.add(Sphere(hd, 0.36), k=0.05)
        for k_ in range(4):
            a = math.radians(-35 + 23 * k_)
            d = np.array([math.sin(a) * 0.6 + sx * 0.1, -math.cos(a), 0])
            F = spline([hd, hd + d * 0.7 + np.array([0, 0, 0.1]), hd + d * 1.0 + np.array([0, 0, -0.5])], 2)
            f.add(Tube(F, [0.2 if rf(0.2) == 0.2 else 0.24] * 5), k=0.03)  # finger bones over the rim
    # skull with headband and wild white hair
    hc = rc + np.array([0, -0.9, 2.7])
    f.add(Tube([rc + np.array([0, -0.4, 1.4]), hc + np.array([0, 0.3, -0.8])], [0.35, 0.35]), k=0.1)  # neck vertebrae
    f.add(Ellipsoid(hc, (1.05, 1.2, 1.15)), k=0.2)
    f.add(Ellipsoid(hc + np.array([0, -0.75, -0.85]), (0.7, 0.55, 0.4)), k=0.15)  # jaw
    for sx in (-1, 1):
        f.sub(Sphere(hc + np.array([sx * 0.42, -1.0, 0.0]), 0.36), k=0.06)  # deep sockets
    f.sub(Cone(hc + np.array([0, -1.15, -0.25]), hc + np.array([0, -1.05, -0.65]), 0.18 if rf(0.18) == 0.18 else 0.2, 0.12), k=0.03)  # nasal hole
    for j in range(6):  # grinning teeth
        x = -0.45 + 0.18 * j
        f.add(Box(hc + np.array([x, -1.15, -0.85]), (0.08 if rf(0.08) == 0.08 else 0.15, 0.12 if rf(0.12) == 0.12 else 0.15, 0.17), 0.03), k=0.01)
    f.add(Func(lambda X, Y, Z: np.maximum(np.maximum(np.abs(Y - (hc[1] - 1.05)) - 0.3, np.abs(X - hc[0]) + 0.8 * (Z - (hc[2] + 0.5)) - 0.5), (hc[2] + 0.3) - Z),
               hc - 1.5, hc + 1.5), k=0.06)  # hitai-kakushi
    for j in range(13):
        a = math.radians(-150 + 300 * j / 12)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = hc + d * 0.85 + np.array([0, 0.1, 0.65])
        L = 3.0 + 0.8 * ((j * 5) % 4) / 3
        Q = spline([p, p + d * 1.0 + np.array([0, 0.8, 0.6]), p + d * 1.6 + np.array([0, L, 0.3]), p + d * 1.8 + np.array([0.3 * ((-1) ** j), L + 0.8, -0.8])], 2)
        f.add(Tube(Q, np.linspace(0.42, 0.35, len(Q)).tolist()), k=0.12)
    HEAD_TOP = float(beam[2] + 0.4 - H)
    # ---- weeds round the well
    for j in range(9):
        a = j * 2 * math.pi / 9 + 0.4
        b = np.array([wc[0] + (RW + 0.8) * math.cos(a), wc[1] + (RW + 0.8) * math.sin(a), G - 0.2])
        if math.hypot(b[0], b[1]) > R_top - 0.8:
            continue
        f.add(Cone(b, b + np.array([0.4 * math.cos(a), 0.4 * math.sin(a), 1.8 + 0.5 * (j % 3)]), 0.38, rf(0.25)), k=0.06)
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
    """Top of the well frame above the base top."""
    return HEAD_TOP

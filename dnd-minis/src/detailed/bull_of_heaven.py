"""Bull of Heaven (Gugalanna), Large, 50 mm base: the bull of Mesopotamian myth that the goddess Ishtar
sends down against Uruk in the Epic of Gilgamesh, a bull of abnormally large size and ferocity. Its
first breath blows a hole in the ground so large that a hundred men fall into it. It stands over the
pit its snorting has just torn open, head lowered and horns forward.

Body from the Gorgon (`gorgon.py`: a deep-chested, humped bull swept along a spline, four legs on
cloven hooves, the Minotaur's bull head with heavy horns sweeping out and curving forward, flared
nostrils and ringed horn bases, a heavy tufted tail), without the Gorgon's iron plates, shaffron and
greaves. Built here:
- Hide: a short, rough coat (noise) with heavy wrinkles across the dewlap and the base of the neck.
- Breath: two short snorting blasts of puffs from the nostrils, driving down toward the pit.

Base (rocky): the pit blown into the ground in front of it, a crater with a broken rim of heaped
rubble, dust thrown up inside it and cracks running out across the ground.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.giant_lizard import catmull, frame_at
from detailed.gorgon import CTRL, profile
from detailed.minotaur import bull_head_ops, hoof_ops, oval_horn_ops

META = {"name": "Bull of Heaven", "diam": 50.0, "size": "L", "height": 26.0, "color": (96, 70, 56)}
TAGS = {"category": "monster", "race": "bull of heaven", "creature_type": "celestial", "role": "brute",
        "weapons": ["gore", "hooves", "breath"], "gear": [], "armor": "none",
        "features": ["horns", "hump", "cloven hooves", "tail tuft", "breath", "pit"], "pose": "head lowered over a pit, snorting"}
HEAD_TOP = None
PIT = (np.array([3.0, -19.6]), (5.2, 3.6, 2.5))  # centre (x, y) and radii of the pit


def build(seed=2626):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pts, u = catmull([(x, y, H + z) for x, y, z in CTRL], n=220)
    tang = np.gradient(pts, axis=0)
    ops, det = [], []
    for i in range(0, len(pts), 2):
        w, hh = profile(u[i])
        Rm = frame_at(tang[i])
        ops.append(("add", Ellipsoid(pts[i] - Rm[:, 2] * 0.6 * hh, (w, np.linalg.norm(tang[i]) * 1.8 + 0.3, hh), Rm), 1.0))
    ops.append(("add", Ellipsoid((0, -4.0, Z(22.5)), (5.0, 5.0, 3.6)), 1.6))  # the hump
    ops.append(("add", Ellipsoid((0, -8.0, Z(12.0)), (3.4, 3.6, 4.0)), 1.4))  # dewlap and brisket
    legs = {("f", 1): ((3.4, -6.2, Z(14.0)), (3.8, -7.6, Z(8.0)), (3.9, -8.6, Z(4.6))),
            ("f", -1): ((-3.4, -6.2, Z(14.0)), (-3.6, -5.0, Z(8.0)), (-3.7, -4.0, Z(4.6))),
            ("h", 1): ((3.6, 7.2, Z(15.0)), (3.8, 5.4, Z(9.0)), (3.9, 8.0, Z(4.6))),
            ("h", -1): ((-3.6, 7.2, Z(15.0)), (-3.8, 6.2, Z(9.0)), (-3.9, 9.6, Z(4.6)))}
    for (fh, sx), (a, b, c) in legs.items():
        a, b, c = (np.asarray(p, float) for p in (a, b, c))
        ops += [("add", Cone(a, b, 3.0, 2.0), 1.2), ("add", Cone(b, c, 2.0, 1.6), 0.6)]
        ax = _n(b - a)
        ops.append(("add", Ellipsoid(a + (b - a) * 0.3 + np.array([sx * 0.5, 0, 0]), (2.9, 2.6, 3.6),
                                     rot_matrix(math.degrees(math.atan2(ax[1], -ax[2])), 0, 0)), 1.0))
        ops.append(("add", Sphere(b + np.array([0, -0.35 if fh == "f" else 0.45, 0]), 2.15), 0.4))
        ops.append(("add", Sphere(c + np.array([0, 0, 0.9]), 1.85), 0.4))
        ho, hd = hoof_ops(c, (0.0, -1.0, 0.0), H + 0.1, s=1.0)
        ops += ho
        det += hd
    # ---- head, lowered over the pit
    hc = np.array([0.6, -15.0, Z(14.0)])
    hR = rot_matrix(38, 0, 0) @ rot_matrix(0, 0, -12)
    hs_ = 1.5
    hb, hdd, hinfo = bull_head_ops(hc, hR, s=hs_, jaw_open=10.0)
    hdd = hdd[:-54]  # the kit's horns are replaced by heavier ones, as on the Gorgon
    sq = lambda q: np.array([q[0], q[1] if q[1] > -1.5 else -1.5 + (q[1] + 1.5) * 0.68, q[2]])  # noqa: E731
    P = lambda q: hc + hR @ (hs_ * sq(np.asarray(q, float)))  # noqa: E731
    horns, nostrils = [], []
    for sx in (-1, 1):
        h0, h1, h2 = P((sx * 1.6, -0.4, 1.9)), P((sx * 5.6, -0.2, 2.8)), P((sx * 4.6, -6.2, 4.4))
        hdd += oval_horn_ops(h0, h1, h2, 1.75 * hs_, hR @ np.array([0, 0, 1.0]), flat=0.75)
        horns.append((h0, h1, h2))
        hdd.append(("add", Ellipsoid(P((sx * 1.45, -5.1, -0.75)), np.array((0.8, 0.85, 0.78)) * hs_, hR), 0.3))
        hdd.append(("sub", Ellipsoid(P((sx * 1.05, -5.6, -1.0)), np.array((0.36, 0.5, 0.42)) * hs_, hR), 0.12))
        nostrils.append(P((sx * 1.05, -5.9, -1.1)))
    ops += hb
    det += hdd
    ops.append(("add", Cone(pts[0] + np.array([0, 0, -2.0]), hc + hR @ np.array([0, 2.0, 0]) * 1.5, 3.4, 2.8), 1.4))  # neck
    t0 = np.array([0.0, 11.0, Z(19.0)])
    tail = [t0, np.array([0.5, 13.0, Z(15.0)]), np.array([1.2, 13.4, Z(9.0)]), np.array([1.6, 12.8, Z(5.5)])]
    tr = [1.5, 1.15, 0.9, 0.75]
    for i_, (a, b) in enumerate(zip(tail[:-1], tail[1:])):
        ops.append(("add", Cone(a, b, tr[i_], tr[i_ + 1]), 0.5))
    # ---- breath: short snorting blasts from the nostrils, driving down toward the pit
    pc = np.array([PIT[0][0], PIT[0][1], H - 0.6])
    for j, n0 in enumerate(nostrils):
        d = _n(pc + np.array([(j - 0.5) * 3.0, 0.0, 0.0]) - n0)
        for t in (0.0, 0.9, 1.9):
            ops.append(("add", Sphere(n0 + d * (0.4 + t) + rng.normal(0, 0.12, 3), 0.55 + 0.32 * t), 0.45))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(34.0)), config.vox(0.13))
    f.apply_ops(ops)
    for op, p, k in det:
        f.apply(p, op, k)
    X, Y, Zg = f.grid()
    n1, n2 = Noise3(0.6, seed), Noise3(2.0, seed + 1)
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + 0.022 * n1(Xb, Yb, Zb * 0.5) + 0.03 * n2(Xb, Yb, Zb)).astype(np.float32)  # rough coat
    for j in range(5):  # wrinkles across the dewlap
        z = Z(9.6 + 1.0 * j)
        f.sub(Torus((0, -8.4 - 0.3 * j, z), (0, 0.35, 1.0), 3.0 - 0.15 * j, 0.16), k=0.08)
    for i in range(9):  # tail tuft
        a = 2 * math.pi * i / 9
        d = _n(np.array([math.cos(a) * 0.5, math.sin(a) * 0.5, -1.0]))
        f.add(Cone(tail[-1] + d * 0.3, tail[-1] + d * rng.uniform(2.0, 3.0), rf(0.55), _tip(0.12)), k=0.25)
    for h0, h1, h2 in horns:  # horn rings
        for t in (0.1, 0.2, 0.3, 0.4):
            c = (1 - t) ** 2 * h0 + 2 * (1 - t) * t * h1 + t * t * h2
            tg = _n(2 * (1 - t) * (h1 - h0) + 2 * t * (h2 - h1))
            f.sub(Torus(c, tg, 1.75 * 1.5 * (1 - t) ** 1.15 * 0.9 + 0.08, 0.18), k=0.05)
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    HEAD_TOP = float(pts[:, 2].max() + 3.0 - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    # ---- the pit: a crater with a rubble rim and cracks
    (cx, cy), (ax_, ay_, az_) = PIT
    g = []
    for j in range(16):
        a = 2 * math.pi * j / 16 + rng.uniform(-0.1, 0.1)
        q = np.array([cx + math.cos(a) * (ax_ + 0.6), cy + math.sin(a) * (ay_ + 0.6), H + 0.2])
        if math.hypot(q[0], q[1]) > R_top - 1.6:
            continue
        r = rng.uniform(0.6, 1.2)
        g.append(("add", Ellipsoid(q, (r, r * 0.8, r * 0.6), rot_matrix(0, 0, rng.uniform(0, 180))), 0.3))
    for j in range(7):  # dust thrown up out of the pit
        a = 2 * math.pi * j / 7 + 0.3
        q = np.array([cx + math.cos(a) * ax_ * 0.55, cy + math.sin(a) * ay_ * 0.55, H - 1.6])
        g.append(("add", Sphere(q, 1.0), 0.4))
        g.append(("add", Sphere(q + np.array([math.cos(a) * 0.6, math.sin(a) * 0.4, 1.4]), 0.8), 0.5))
    ground = field_from_ops(g, config.vox(0.11), pad=0.6)
    ground.d = np.maximum(ground.d, (H - 2.3) - np.broadcast_to(ground.grid()[2], ground.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    pit = Manifold.sphere(1.0, 64).scale((ax_, ay_, az_)).translate((cx, cy, H + 0.3))
    for j in range(5):  # cracks running out from the pit
        a = math.radians(40 + 50 * j)
        L = rng.uniform(5.0, 8.0)
        c = np.array([cx + math.cos(a) * (ax_ + L / 2), cy + math.sin(a) * (ay_ + L / 2), H + 0.2])
        if math.hypot(c[0], c[1]) + L / 2 > R_top - 1.0:
            continue
        crack = Manifold.cube((L, 0.35, 1.2), True).rotate((0, 0, math.degrees(a))).translate(tuple(c))
        pit = pit + crack
    return (base - pit) + ground.to_manifold() + m


def measure_height(m):
    """Top of the hump above the base top."""
    return HEAD_TOP

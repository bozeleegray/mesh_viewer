"""Satori, Medium, 25 mm base: the mind-reading mountain ape of Japanese folklore, a shaggy, man-sized ape-like yokai
of the deep mountains of Hida and Mino that reads the thoughts of woodcutters and speaks them aloud before they can,
mocking their fear, until a log splits by chance and a flying chip strikes it and it flees, unnerved by what it
could not foresee. It squats by a woodcutter's campfire on a mountain slope, leaning forward with a knowing grin,
one long finger tapping its temple, a hatchet and a split log by the fire.

Built directly as one signed-distance field in the 25 mm frame: a squatting ape-like body with shaggy fur clumps, long
arms (one tapping its temple, one resting a knuckle on the ground), bent legs with long feet; a head with a heavy
brow, large wise eyes, a flat nose, a wide knowing grin and long hair falling from the crown; a campfire of logs with
flames, a chopping stump with a hatchet, split logs and flying chips, mountain rocks.

Base (rocky): a mountain slope.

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

META = {"name": "Satori", "diam": 25.0, "size": "M", "height": 14.0, "color": (110, 95, 80)}
TAGS = {"category": "monster", "race": "satori", "creature_type": "fey", "role": "mind reader",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["shaggy ape", "knowing grin", "reads thoughts"],
        "pose": "squatting by a campfire, tapping its temple"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=7171):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 16.0), config.vox(0.07))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- mountain rocks behind
    for (x, y, sx_, sy_, sz_) in ((-5.5, 6.0, 3.2, 2.4, 2.6), (4.5, 7.0, 3.0, 2.2, 2.0)):
        f.add(Displace(Ellipsoid(np.array([x, y, G]), (sx_, sy_, sz_)), lambda X, Y, Z: 0.3 * nz(X * 1.2, Y * 1.2, Z * 1.2), 0.35), k=0.3)
    # ---- campfire
    fc = np.array([3.5, -5.5, G])
    for j in range(5):
        a = j * 2 * math.pi / 5
        b = fc + np.array([1.6 * math.cos(a), 1.6 * math.sin(a), 0.3])
        f.add(Tube([b, fc + np.array([0.3 * math.cos(a), 0.3 * math.sin(a), 1.6])], [0.42, 0.36]), k=0.08)
    for j in range(5):
        a = j * 2 * math.pi / 5 + 0.6
        b = fc + np.array([0.6 * math.cos(a), 0.6 * math.sin(a), 0.8])
        f.add(Tube(spline([b, b + np.array([0.2 * math.cos(a), 0.2 * math.sin(a), 1.0]), b + np.array([0.1, 0.0, 2.2 + 0.4 * (j % 2)])], 2), [0.5, 0.45, 0.38, 0.3, rf(0.22)]), k=0.2)
    for j in range(8):  # ring stones
        a = j * 2 * math.pi / 8
        f.add(Ellipsoid(fc + np.array([2.3 * math.cos(a), 2.3 * math.sin(a), 0.2]), (0.6, 0.5, 0.4)), k=0.1)
    # ---- chopping stump, hatchet, split logs and flying chips
    st = np.array([-5.5, -4.0, G])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - st[0]) ** 2 + (Y - st[1]) ** 2) - 1.5, np.maximum(Z - (st[2] + 1.8), (st[2] - 0.5) - Z)),
               st - np.array([1.7, 1.7, 0.6]), st + np.array([1.7, 1.7, 1.9])), k=0.05)
    f.add(Tube([st + np.array([0.3, 0.2, 1.8]), st + np.array([1.6, -1.0, 3.2])], [0.3, 0.3]), k=0.03)  # hatchet haft
    f.add(Box(st + np.array([0.15, 0.35, 1.9]), (0.25, 0.7, 0.45), 0.05, rot_matrix(0, 0, 40)), k=0.03)  # blade bitten into the stump
    for (dx, dy, a) in ((-0.6, -2.4, 20), (1.6, -2.0, -40)):  # split log halves
        f.add(Func(lambda X, Y, Z, dx=dx, dy=dy, a=a: (lambda u, v, w: np.maximum(np.maximum(np.sqrt(v ** 2 + w ** 2) - 0.75, -w), np.abs(u) - 1.3))(
            (X - st[0] - dx) * math.cos(math.radians(a)) + (Y - st[1] - dy) * math.sin(math.radians(a)),
            -(X - st[0] - dx) * math.sin(math.radians(a)) + (Y - st[1] - dy) * math.cos(math.radians(a)),
            Z - (st[2] - 0.05)), st + np.array([dx - 2, dy - 2, -0.6]), st + np.array([dx + 2, dy + 2, 1.0])), k=0.05)
    # ---- the satori, squatting
    c = np.array([-0.5, 0.5])
    bc = np.array([c[0], c[1], G + 4.2])
    f.add(Displace(Ellipsoid(bc, (2.0, 1.7, 2.3), rot_matrix(20, 0, 0)), lambda X, Y, Z: 0.18 * nz(X * 2.5, Y * 2.5, Z * 2.5), 0.22), k=0.6)
    for j in range(22):  # shaggy fur clumps
        a = rng.uniform(0, 2 * math.pi)
        z = rng.uniform(-1.4, 1.8)
        d = np.array([math.cos(a), math.sin(a), 0])
        p = bc + d * 1.8 + np.array([0, 0, z])
        f.add(Cone(p, p + d * 0.5 + np.array([0, 0.2, -0.9]), 0.5, rf(0.28)), k=0.15)
    for sx in (-1, 1):  # bent legs, long feet
        hp = bc + np.array([sx * 1.1, 0.4, -1.6])
        kn = hp + np.array([sx * 0.9, -1.9, 0.8])
        ft = np.array([hp[0] + sx * 0.6, hp[1] - 1.1, G + 0.35])
        f.add(Tube([hp, kn, ft + np.array([0, 0, 0.4])], [1.0, 0.7, 0.5]), k=0.3)
        f.add(Ellipsoid(ft + np.array([0, -0.6, 0]), (0.6, 1.3, 0.35)), k=0.15)
    # long arms: right taps its temple, left rests a knuckle on the ground
    hc = bc + np.array([0, -1.2, 3.0])
    sh_r = bc + np.array([-1.7, -0.4, 1.5])
    el_r = sh_r + np.array([-1.3, -1.2, -0.4])
    hd_r = hc + np.array([-1.15, -0.2, 0.5])
    f.add(Tube([sh_r, el_r, hd_r], [0.75, 0.55, 0.45]), k=0.3)
    f.add(Sphere(hd_r, 0.42), k=0.1)
    f.add(Tube([hd_r, hd_r + np.array([0.35, -0.2, 0.45])], [0.25 if rf(0.25) == 0.25 else 0.28] * 2), k=0.03)  # tapping finger
    sh_l = bc + np.array([1.7, -0.4, 1.5])
    el_l = sh_l + np.array([1.0, -0.8, -2.0])
    hd_l = np.array([sh_l[0] + 1.3, sh_l[1] - 1.8, G + 0.5])
    f.add(Tube([sh_l, el_l, hd_l], [0.75, 0.55, 0.5]), k=0.3)
    f.add(Sphere(hd_l, 0.55), k=0.1)
    # ---- the head: heavy brow, wise eyes, flat nose, knowing grin, long hair
    f.add(Tube([bc + np.array([0, -0.5, 1.8]), hc + np.array([0, 0.4, -0.7])], [0.9, 0.8]), k=0.4)
    f.add(Ellipsoid(hc, (1.3, 1.25, 1.35)), k=0.3)
    f.add(Ellipsoid(hc + np.array([0, -1.0, 0.5]), (1.15, 0.45, 0.3)), k=0.15)  # heavy brow
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.45, -1.05, 0.15])
        f.add(Sphere(e, 0.3), k=0.03)  # large wise eyes
        f.sub(Sphere(e + np.array([0, -0.22, 0]), 0.15 if rf(0.15) == 0.15 else 0.17), k=0.02)
        f.add(Ellipsoid(hc + np.array([sx * 1.3, 0.0, 0.1]), (0.25, 0.4, 0.5)), k=0.1)  # ears
    f.add(Ellipsoid(hc + np.array([0, -1.25, -0.25]), (0.35, 0.2, 0.25)), k=0.08)  # flat nose
    f.add(Ellipsoid(hc + np.array([0, -0.95, -0.7]), (0.85, 0.5, 0.45)), k=0.2)  # muzzle
    gr = [hc + np.array([0.7 * math.sin(t), -1.4 + 0.25 * (1 - math.cos(t)), -0.72 + 0.25 * abs(math.sin(t))]) for t in np.linspace(-1.2, 1.2, 7)]
    f.sub(Tube(gr, [0.12 if rf(0.12) == 0.12 else 0.15] * 7), k=0.02)  # knowing grin
    for j in range(13):  # long hair falling from the crown down the back
        a = math.radians(-150 + 300 * j / 12)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = hc + d * 0.9 + np.array([0, 0.1, 0.8])
        if abs(a) > math.radians(120):
            continue
        Q = spline([p, p + d * 0.6 + np.array([0, 0.3, -0.6]), p + d * 0.9 + np.array([0, 0.7, -2.8])], 2)
        f.add(Tube(Q, [0.45, 0.42, 0.4, 0.36, 0.32]), k=0.15)
    HEAD_TOP = float(hc[2] + 2.2 - H)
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
    """Top of its head above the base top."""
    return HEAD_TOP

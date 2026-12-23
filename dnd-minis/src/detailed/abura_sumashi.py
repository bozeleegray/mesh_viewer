"""Abura-sumashi, Small, 25 mm base: the oil-presser of Japanese folklore (Kumamoto), a squat little yokai
with a head like a potato or a lumpy stone, wrapped in a straw raincoat, said to be the ghost of a thief who
stole lamp oil from shrines. It appears on the Kusazumi mountain pass when someone mentions it. It stands on
the stony pass in its long straw mino, a lumpy head with a sly grin poking out of the top, a stolen jar of
lamp oil clutched in its stubby hands, a weathered stone pass marker beside it.

Built directly as one signed-distance field in the 25 mm frame: a bell-shaped straw raincoat (a flared cone
with layered tiers of straw, vertical strand grooves and a ragged hem), a collar of straw over the shoulders,
a lumpy potato head (noise-displaced, with knobs) with small deep eyes, a broad flat nose and a sly grin,
stubby hands holding a glazed oil jar with a spout and a cord, stubby toes under the hem; a stone pass
marker with a carved panel.

Base (rocky): a mountain pass.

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

META = {"name": "Abura-sumashi", "diam": 25.0, "size": "S", "height": 13.0, "color": (160, 140, 96)}
TAGS = {"category": "monster", "race": "abura-sumashi", "creature_type": "fey", "role": "thief",
        "weapons": [], "gear": ["straw raincoat", "oil jar"], "armor": "none",
        "features": ["potato head", "straw cape", "sly grin"],
        "pose": "standing on a mountain pass clutching a jar of lamp oil"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


class _Mino(Func):
    """Straw raincoat: a flared bell from the shoulders to the hem with tiers of straw, strand grooves and a
    ragged hem."""

    def __init__(self, c, z_top, z_bot, r_top, r_bot, tiers, nz):
        c = np.asarray(c, float)

        def fn(X, Y, Z):
            x, y = X - c[0], Y - c[1]
            r = np.sqrt(x * x + y * y)
            th = np.arctan2(y, x)
            t = np.clip((z_top - Z) / (z_top - z_bot), 0.0, 1.0)
            tier = (t * tiers) % 1.0
            rad = r_top + (r_bot - r_top) * t ** 0.8 + 0.3 * np.sin(np.pi * tier) ** 2 * tier ** 0.5  # each tier flares out over the next
            rad = rad + 0.08 * np.abs(np.sin(th * 38 + 2.0 * nz(X, Y, Z)))  # strand grooves
            hem = z_bot + 0.3 * nz(X * 1.5, Y * 1.5, Z * 0.0)
            return np.maximum(np.maximum((r - rad) * 0.8, hem - Z), Z - z_top)
        m = r_bot + 0.8
        super().__init__(fn, np.array([c[0] - m, c[1] - m, z_bot - 0.7]), np.array([c[0] + m, c[1] + m, z_top + 0.2]))


def build(seed=3131):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 15.0), config.vox(0.07))
    nz = Noise3(0.6, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.3
    # ---- stubby toes under the hem
    for sx in (-1, 1):
        for j in range(3):
            f.add(Ellipsoid(np.array([sx * 1.3 + (j - 1) * 0.45, -2.6, G + 0.35]), (0.3, 0.5, 0.32)), k=0.1)
        f.add(Ellipsoid(np.array([sx * 1.3, -1.8, G + 0.45]), (0.9, 1.0, 0.5)), k=0.2)  # foot
        f.add(Cone(np.array([sx * 1.2, -1.4, G + 0.6]), np.array([sx * 1.0, -0.6, G + 2.8]), 0.75, 0.85), k=0.3)  # stubby leg
    # ---- straw raincoat
    f.add(_Mino((0, 0), G + 8.0, G + 1.3, 2.2, 4.2, 4, nz), k=0.2)
    f.add(Ellipsoid(np.array([0, 0, G + 3.0]), (3.0, 2.6, 2.2)), k=0.5)  # body filling the bell
    for j in range(24):  # straw collar fringe over the shoulders
        a = j * 2 * math.pi / 24
        d = np.array([math.cos(a), math.sin(a), 0])
        p0 = np.array([0, 0, G + 8.4]) + d * 1.4
        f.add(Cone(p0, p0 + d * 1.3 + np.array([0, 0, -1.5]), 0.32, rf(0.28)), k=0.1)
    # ---- lumpy potato head with a sly grin
    hc = np.array([0.0, -0.3, G + 10.2])
    f.add(Displace(Ellipsoid(hc, (2.1, 1.9, 2.3), rot_matrix(0, 8, 10)), lambda X, Y, Z: 0.22 * nz(X, Y, Z), 0.25), k=0.4)
    for j in range(6):  # knobs and eyes of the potato
        p = hc + np.array([rng.uniform(-1.6, 1.6), rng.uniform(-0.6, 1.6), rng.uniform(0.3, 2.0)])
        f.add(Sphere(p, rng.uniform(0.3, 0.45)), k=0.15)
        f.sub(Sphere(p + np.array([0, 0, 0.35]), 0.16 if rf(0.16) == 0.16 else 0.2), k=0.04)
    HEAD_TOP = float(hc[2] + 2.5 - H)
    fy = hc[1] - 1.85
    for sx in (-1, 1):
        e = np.array([hc[0] + sx * 0.75, fy + 0.3, hc[2] + 0.55])
        f.add(Ellipsoid(e + np.array([0, 0, 0.35]), (0.6, 0.3, 0.22)), k=0.1)  # heavy brow lump
        f.sub(Sphere(e, 0.32), k=0.06)  # small deep eye
        f.add(Sphere(e + np.array([0, 0.12, 0]), 0.2 if rf(0.2) == 0.2 else rf(0.2)), k=0.02)
    f.add(Ellipsoid(np.array([hc[0], fy - 0.05, hc[2] - 0.2]), (0.8, 0.55, 0.5)), k=0.2)  # broad flat nose
    for sx in (-1, 1):
        f.sub(Sphere(np.array([hc[0] + sx * 0.32, fy - 0.45, hc[2] - 0.4]), 0.17 if rf(0.17) == 0.17 else 0.2), k=0.03)
    grin = [np.array([hc[0] + x, fy + 0.2 + 0.08 * abs(x), hc[2] - 1.15 + 0.35 * (x / 1.2) ** 2 + 0.12 * x]) for x in (-1.2, -0.6, 0.0, 0.6, 1.2)]
    f.sub(Tube(grin, [0.16, 0.24, 0.26, 0.24, 0.16]), k=0.05)  # lopsided sly grin
    # ---- stubby hands clutching the oil jar
    jc = np.array([0.0, -3.1, G + 5.2])
    for sx in (-1, 1):
        sl = np.array([sx * 2.0, -1.0, G + 7.0])
        hd = jc + np.array([sx * 1.15, 0.15, 0.25])
        f.add(Tube(spline([sl, (sl + hd) / 2 + np.array([sx * 0.3, -0.3, 0.2]), hd], 3), [0.75, 0.7, 0.65, 0.62, 0.6, 0.58, 0.55]), k=0.3)  # straw-sleeved arm
        f.add(Ellipsoid(hd, (0.55, 0.6, 0.5)), k=0.15)  # stubby hand
    f.add(Ellipsoid(jc, (1.15, 1.05, 1.3)), k=0.1)  # jar body
    f.add(Cone(jc + np.array([0, 0, 1.0]), jc + np.array([0, 0, 1.7]), 0.6, 0.48), k=0.15)  # neck
    f.add(Torus(jc + np.array([0, 0, 1.7]), (0, 0, 1.0), 0.48, 0.16), k=0.05)  # lip
    f.add(Cone(jc + np.array([0.1, -0.7, 0.6]), jc + np.array([0.15, -1.6, 1.0]), 0.32, rf(0.24)), k=0.12)  # spout
    f.add(Torus(jc + np.array([0, 0, 1.25]), (0, 0, 1.0), 0.66, 0.13), k=0.04)  # cord round the neck
    f.add(Torus(jc + np.array([0, 0, -0.2]), (0, 0, 1.0), 1.12, 0.1), k=0.03)  # glaze line
    # ---- weathered stone pass marker
    mc = np.array([5.6, 3.6, G])
    f.add(Displace(Box(mc + np.array([0, 0, 3.2]), np.array([1.2, 0.9, 3.3]), 0.35, rot_matrix(0, 4, -20)), lambda X, Y, Z: 0.12 * nz(X * 2, Y * 2, Z * 2), 0.14), k=0.3)
    f.add(Cone(mc + np.array([0, 0, 6.4]), mc + np.array([0, 0, 7.4]), 1.0, 0.3), k=0.3)  # rounded top
    f.sub(Box(mc + np.array([-0.3, -0.8, 3.6]), np.array([0.55, 0.2, 2.2]), 0.1, rot_matrix(0, 4, -20)), k=0.05)  # carved panel
    f.add(Displace(Ellipsoid(mc + np.array([0, 0, 0.3]), (2.2, 1.9, 0.6)), lambda X, Y, Z: 0.12 * nz(X * 2, Y * 2, Z * 2), 0.14), k=0.4)  # footing stones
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
    """Top of the potato head above the base top."""
    return HEAD_TOP

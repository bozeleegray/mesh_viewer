"""Futakuchi-onna, Medium, 25 mm base: the two-mouthed woman of Japanese folklore, a wife who seems to eat
almost nothing but has a second, ravenous mouth hidden under the hair at the back of her skull; her hair
moves like serpents to feed it. She stands demurely in a kimono with her hands folded and her eyes lowered,
while behind her the hair has parted over a gaping, toothed mouth at the back of her head and three locks
reach back like tentacles to a low tray of rice balls, one lock lifting a rice ball up to the mouth.

Built directly as one signed-distance field in the 25 mm frame: a kimono (Dress) with a wide obi and a bow,
long sleeves with hands folded in front, a slim neck and a small oval head with a quiet face (closed eyes,
small nose and mouth), hair gathered in a bun with a comb and pins, a sheet of long hair down the back;
the back mouth (lips, two rows of teeth, a tongue) and three hair tentacles; a low table with a tray of
rice balls and a dropped pair of chopsticks.

Base (flagstone): the stone floor of a kitchen.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Futakuchi-onna", "diam": 25.0, "size": "M", "height": 17.0, "color": (120, 60, 70)}
TAGS = {"category": "monster", "race": "futakuchi-onna", "creature_type": "monstrosity", "role": "devourer",
        "weapons": [], "gear": ["kimono", "rice balls"], "armor": "none",
        "features": ["second mouth at the back of the head", "hair tentacles", "demure face"],
        "pose": "standing with hands folded while her hair feeds the mouth behind"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=8807):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 19.5), config.vox(0.07))
    nz = Noise3(0.6, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    cx, cy = 0.0, -1.6
    # ---- kimono, obi and bow
    f.add(Dress((cx, cy), 2.0, 1.75, G + 9.0, G + 0.0, flare=0.13, folds=(0.16, 14), hem_amp=0.1, bead=0.3, seed=seed), k=0.2)
    f.add(Ellipsoid(np.array([cx, cy, G + 10.6]), (2.05, 1.6, 2.3)), k=0.6)  # chest
    f.add(Cone(np.array([cx, cy, G + 8.6]), np.array([cx, cy, G + 10.0]), 2.2, 2.1), k=0.2)  # wide obi
    f.add(Torus(np.array([cx, cy, G + 10.05]), (0, 0, 1.0), 2.05, 0.18), k=0.05)  # obi cord
    bw = np.array([cx, cy + 2.1, G + 9.4])
    for sx in (-1, 1):
        f.add(Ellipsoid(bw + np.array([sx * 1.1, 0.2, 0.25]), (1.15, 0.45, 0.7), rot_matrix(0, sx * 15, 0)), k=0.12)  # bow wings
    f.add(Box(bw + np.array([0, 0.25, -1.0]), np.array([0.7, 0.2, 1.0]), 0.15), k=0.1)  # bow tail
    f.add(Sphere(bw + np.array([0, 0.3, 0.2]), 0.5), k=0.08)
    for sx in (-1, 1):  # crossed collar, left over right
        f.add(Tube([np.array([cx + sx * 0.95, cy - 0.6, G + 12.6]), np.array([cx - sx * 0.35, cy - 1.6, G + 10.2])], [0.24, 0.24]), k=0.1)
    # ---- long sleeves with hands folded in front
    for sx in (-1, 1):
        sh = np.array([cx + sx * 1.9, cy + 0.1, G + 11.9])
        el = np.array([cx + sx * 2.3, cy - 0.4, G + 9.9])
        wr = np.array([cx + sx * 0.45, cy - 2.1, G + 9.6])
        f.add(Tube([sh, el, wr], [0.75, 0.72, 0.6]), k=0.35)
        f.add(Displace(Ellipsoid(el + np.array([sx * 0.1, -0.6, -1.3]), (0.7, 1.3, 1.6), rot_matrix(10, 0, sx * 20)),
                       lambda X, Y, Z: 0.05 * nz(X, Y, Z), 0.06), k=0.3)  # hanging sleeve
    f.add(Ellipsoid(np.array([cx, cy - 2.35, G + 9.7]), (0.75, 0.4, 0.42)), k=0.15)  # folded hands
    # ---- neck and head: a quiet face in front
    hc = np.array([cx, cy - 0.1, G + 14.4])
    f.add(Cone(np.array([cx, cy, G + 12.4]), hc + np.array([0, 0.2, -1.2]), 0.55, 0.52), k=0.25)  # slim neck
    f.add(Ellipsoid(hc, (1.45, 1.55, 1.8)), k=0.2)
    f.add(Ellipsoid(hc + np.array([0, -0.5, -0.9]), (1.1, 1.05, 0.9)), k=0.4)  # chin
    fy = hc[1] - 1.5
    for sx in (-1, 1):
        f.add(Ellipsoid(np.array([cx + sx * 0.55, fy + 0.12, hc[2] + 0.15]), (0.42, 0.14, 0.12), rot_matrix(0, sx * -8, 0)), k=0.06)  # closed lids
        f.add(Ellipsoid(np.array([cx + sx * 0.55, fy + 0.2, hc[2] + 0.62]), (0.4, 0.12, 0.1), rot_matrix(0, sx * 10, 0)), k=0.06)  # brows
    f.add(Cone(np.array([cx, fy + 0.1, hc[2]]), np.array([cx, fy - 0.15, hc[2] - 0.5]), 0.16, 0.24), k=0.1)  # small nose
    f.add(Ellipsoid(np.array([cx, fy + 0.25, hc[2] - 0.95]), (0.32, 0.14, 0.12)), k=0.05)  # small closed mouth
    # hair: crown, side wings, a bun with a comb and two pins
    hair = lambda X, Y, Z: 0.05 * nz(X * 3, Y * 3, Z * 3)
    f.add(Displace(Ellipsoid(hc + np.array([0, 0.35, 0.45]), (1.6, 1.55, 1.6)), hair, 0.06), k=0.15)
    for sx in (-1, 1):
        f.add(Displace(Ellipsoid(hc + np.array([sx * 1.35, 0.1, 0.2]), (0.55, 1.2, 1.2)), hair, 0.06), k=0.3)
    bun = hc + np.array([0, 0.6, 2.0])
    f.add(Displace(Ellipsoid(bun, (1.5, 1.0, 0.85)), hair, 0.06), k=0.3)
    f.add(Box(bun + np.array([0, -0.85, 0.15]), np.array([1.0, 0.18, 0.4]), 0.12, rot_matrix(-15, 0, 0)), k=0.05)  # comb
    for sx in (-1, 1):
        f.add(Cone(bun + np.array([sx * 0.6, 0.2, 0.1]), bun + np.array([sx * 2.0, 0.6, 0.6]), rf(0.22), rf(0.2)), k=0.04)  # pins
        f.add(Sphere(bun + np.array([sx * 2.05, 0.62, 0.62]), 0.3), k=0.03)
    HEAD_TOP = float(bun[2] + 0.9 - H)
    # long hair down the back, parted over the back mouth
    f.add(Displace(Box(np.array([cx, cy + 1.75, G + 10.7]), np.array([1.3, 0.35, 2.4]), 0.3, rot_matrix(-6, 0, 0)), hair, 0.06), k=0.3)
    # ---- the mouth at the back of the skull
    bm = hc + np.array([0, 1.5, -0.25])
    f.sub(Ellipsoid(bm, (1.25, 1.0, 0.9)), k=0.12)
    for row, dz in ((1, 0.42), (-1, -0.42)):
        for x in np.linspace(-0.85, 0.85, 5):
            f.add(Cone(bm + np.array([x, 0.25, dz]), bm + np.array([x, 0.35, dz - row * 0.45]), 0.17, rf(0.14)), k=0.03)  # fangs
    for sx in (-1, 1):
        f.add(Ellipsoid(bm + np.array([0, 0.62, sx * 0.9]), (1.35, 0.38, 0.3)), k=0.08)  # lips
    f.add(Ellipsoid(bm + np.array([0, 0.2, -0.3]), (0.55, 0.5, 0.2)), k=0.06)  # tongue
    # ---- three hair tentacles reaching back to the rice
    tray = np.array([0.4, 6.0, G + 2.5])
    tips = [tray + np.array([-1.6, 0.2, 0.7]), tray + np.array([1.5, -0.3, 0.7]), bm + np.array([1.7, 1.3, -0.4])]
    roots = [hc + np.array([-1.3, 1.0, 0.6]), hc + np.array([1.3, 1.0, 0.5]), hc + np.array([1.4, 0.6, -0.6])]
    for j, (r0, t0) in enumerate(zip(roots, tips)):
        mid = (r0 + t0) / 2 + (np.array([(j - 0.5) * 3.0, 1.2, 2.6]) if j < 2 else np.array([1.0, 0.6, -0.6]))
        Q = spline([r0, mid, t0 + np.array([0, 0, 1.0]), t0], 4)
        n = len(Q)
        f.add(Displace(Tube(Q, [0.62 - 0.22 * i / (n - 1) for i in range(n)]), hair, 0.06), k=0.2)
        for i in range(2, n - 2, 3):  # hair strand grooves
            d = _n(Q[i + 1] - Q[i - 1])
            f.sub(Torus(Q[i], d, 0.55 - 0.2 * i / (n - 1), 0.07), k=0.02)
        f.add(Sphere(t0, 0.5), k=0.15)  # curled tip
    # the rice ball being lifted to the back mouth
    rb = tips[2] + np.array([-0.55, -0.1, 0.2])
    f.add(Ellipsoid(rb, (0.7, 0.6, 0.65)), k=0.1)
    f.add(Box(rb + np.array([0, 0.05, -0.35]), np.array([0.6, 0.62, 0.24]), 0.08), k=0.05)  # nori wrap
    # ---- low table with a tray of rice balls and dropped chopsticks
    f.add(Box(tray + np.array([0, 0, -0.4]), np.array([3.4, 2.0, 0.28]), 0.12), k=0.1)  # table top
    for sx in (-1, 1):
        for sy in (-1, 1):
            f.add(Box(tray + np.array([sx * 2.9, sy * 1.5, -1.6]), np.array([0.3, 0.3, 1.0]), 0.08), k=0.05)  # legs
    f.add(Box(tray + np.array([0, 0, -0.02]), np.array([2.6, 1.5, 0.14]), 0.08), k=0.05)  # tray
    f.add(Box(tray + np.array([0, 0, 0.2]), np.array([2.6, 1.5, 0.12]), 0.06), k=0.0)
    f.sub(Box(tray + np.array([0, 0, 0.32]), np.array([2.3, 1.2, 0.2]), 0.05), k=0.02)  # tray rim
    for (x, y) in ((-0.9, -0.4), (0.2, 0.4), (1.0, -0.5), (-0.4, 0.7)):
        c = tray + np.array([x, y, 0.62])
        f.add(Cone(c + np.array([0, 0, -0.35]), c + np.array([0, 0, 0.4]), 0.62, 0.32), k=0.15)  # rice balls
    for j, (x, y, a) in enumerate(((-3.2, 2.4, 20), (-3.0, 2.0, 32))):
        f.add(Box(np.array([x, y, G + 0.3]), np.array([2.0, 0.2, 0.2]), 0.08, rot_matrix(0, 0, a)), k=0.05)  # chopsticks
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
    """Top of the hair bun above the base top."""
    return HEAD_TOP

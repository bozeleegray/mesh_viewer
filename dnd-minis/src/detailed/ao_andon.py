"""Ao-andon, Medium, 25 mm base: the blue lantern spirit of Japanese folklore. At the end of a night of
telling a hundred ghost stories (hyakumonogatari), with a candle put out after each and the last lamp
shaded in blue paper, Ao-andon appears: a woman in a white kimono with long, wild black hair, horns, blackened
teeth and long nails, glowing blue. She stands beside the blue-papered andon lamp on the tatami, one
clawed hand reaching toward the viewer, her hair streaming, the burnt-out candles of the evening on a tray at
her feet.

Built directly as one signed-distance field in the 25 mm frame: a white kimono (Dress) with a dark obi, a
sleeved reaching arm with long nails and a hand on the lamp, a gaunt face with sunken eyes, a gaping mouth
with blackened teeth and two horns, long wild hair in locks down her back and blowing to one side; a
standing andon (four legs, a frame, paper panels with a lattice, a lamp dish and wick inside, a handle);
a tray of snuffed candles; tatami mats with their woven grain and borders.

Base (flagstone): tatami floor laid over the base top.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Ao-andon", "diam": 25.0, "size": "M", "height": 18.0, "color": (170, 196, 214)}
TAGS = {"category": "monster", "race": "ao-andon", "creature_type": "undead", "role": "haunt",
        "weapons": [], "gear": ["andon lamp", "candles"], "armor": "none",
        "features": ["horns", "blackened teeth", "long nails", "wild hair", "white kimono"],
        "pose": "standing by an andon lamp, one clawed hand reaching out"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=1001):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 19.5), config.vox(0.075))
    nz = Noise3(0.6, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.15
    # ---- tatami floor: two mats with woven grain and cloth borders
    TT = G + 0.6
    for (cx, w) in ((-6.0, 6.0), (6.0, 6.0)):
        f.add(Box(np.array([cx, 0.0, (TT + H - 0.5) / 2]), np.array([w + 0.05, 12.0, (TT - H + 0.5) / 2]), 0.05), k=0.0)
        for sx in (-1, 1):
            f.add(Box(np.array([cx + sx * (w - 0.45), 0.0, TT]), np.array([0.4, 12.0, 0.12]), 0.05), k=0.02)  # cloth border
    f.sub(Box(np.array([0, 0, TT + 0.05]), np.array([0.3, 12.0, 0.25]), 0.0), k=0.03)  # seam between the mats
    for y in np.arange(-12.0, 12.0, 0.8):
        f.sub(Box(np.array([0, y, TT + 0.02]), np.array([12.0, 0.07, 0.07]), 0.0), k=0.0)  # woven grain
    # ---- the andon lamp to her left
    ac = np.array([4.6, 2.4])
    for sx in (-1, 1):
        for sy in (-1, 1):
            f.add(Box(np.array([ac[0] + sx * 1.9, ac[1] + sy * 1.9, TT + 4.6]), np.array([0.3, 0.3, 4.6]), 0.08), k=0.05)  # legs/posts
    for z in (TT + 1.2, TT + 4.0, TT + 9.2):
        for sy in (-1, 1):
            f.add(Box(np.array([ac[0], ac[1] + sy * 1.9, z]), np.array([2.2, 0.28, 0.28]), 0.06), k=0.03)
        for sx in (-1, 1):
            f.add(Box(np.array([ac[0] + sx * 1.9, ac[1], z]), np.array([0.28, 2.2, 0.28]), 0.06), k=0.03)
    f.add(Box(np.array([ac[0], ac[1], TT + 1.2]), np.array([1.7, 1.7, 0.32]), 0.05), k=0.03)  # shelf
    f.add(Box(np.array([ac[0], ac[1], TT + 6.6]), np.array([1.85, 1.85, 2.6]), 0.05), k=0.03)  # paper box
    for sx in (-1, 1):
        for z in (TT + 5.3, TT + 6.6, TT + 7.9):  # lattice on the paper
            f.add(Box(np.array([ac[0], ac[1] + sx * 1.9, z]), np.array([1.7, 0.3, 0.28]), 0.05), k=0.03)
            f.add(Box(np.array([ac[0] + sx * 1.9, ac[1], z]), np.array([0.3, 1.7, 0.28]), 0.05), k=0.03)
    f.add(Tube(spline([np.array([ac[0] - 1.9, ac[1], TT + 9.4]), np.array([ac[0], ac[1], TT + 11.0]), np.array([ac[0] + 1.9, ac[1], TT + 9.4])], 4),
               [0.3] * 9), k=0.05)  # handle
    # ---- white kimono and dark obi
    bx, by = -1.4, -0.8
    f.add(Dress((bx, by), 1.9, 1.65, TT + 8.4, TT + 0.0, flare=0.16, folds=(0.2, 12), hem_amp=0.2, bead=0.3, ragged=0.15, seed=seed), k=0.2)
    f.add(Ellipsoid(np.array([bx, by, TT + 9.8]), (1.9, 1.5, 2.1)), k=0.6)
    f.add(Cone(np.array([bx, by, TT + 7.9]), np.array([bx, by, TT + 9.2]), 2.05, 1.95), k=0.2)  # obi
    for sx in (-1, 1):
        f.add(Tube([np.array([bx + sx * 0.9, by - 0.6, TT + 11.6]), np.array([bx - sx * 0.3, by - 1.5, TT + 9.3])], [0.24, 0.24]), k=0.1)  # collar
    # right arm reaching toward the viewer, long nails
    sh = np.array([bx - 1.8, by, TT + 11.0])
    el = np.array([bx - 2.6, by - 1.6, TT + 9.8])
    hd = np.array([bx - 2.4, by - 4.4, TT + 10.6])
    f.add(Tube([sh, el, hd], [0.7, 0.62, 0.4]), k=0.3)
    f.add(Displace(Ellipsoid(el + np.array([-0.1, -0.3, -1.2]), (0.7, 1.3, 1.5), rot_matrix(25, 0, 0)), lambda X, Y, Z: 0.05 * nz(X, Y, Z), 0.06), k=0.3)  # hanging sleeve
    f.add(Ellipsoid(hd, (0.5, 0.4, 0.55)), k=0.12)  # hand
    for j, a in enumerate((-30, -10, 10, 30)):
        r = math.radians(a)
        d = np.array([math.sin(r) * 0.6, -1.0, 0.2 + 0.25 * math.cos(r)])
        tip = hd + _n(d) * 1.9 + np.array([0, 0, -0.4])
        f.add(Tube(spline([hd + _n(d) * 0.35, hd + _n(d) * 1.2, tip], 2), [0.2, 0.19, 0.18, 0.17, rf(0.16)]), k=0.04)  # long nails
    # left arm resting on the lamp
    sh2 = np.array([bx + 1.8, by, TT + 11.0])
    hd2 = np.array([ac[0] - 2.1, ac[1] - 1.3, TT + 9.5])
    f.add(Tube([sh2, (sh2 + hd2) / 2 + np.array([0.3, -0.4, -0.8]), hd2], [0.7, 0.6, 0.42]), k=0.3)
    f.add(Ellipsoid(hd2, (0.45, 0.55, 0.35)), k=0.12)
    # ---- gaunt horned head, wild hair
    hc = np.array([bx, by - 0.1, TT + 13.6])
    f.add(Cone(np.array([bx, by, TT + 11.4]), hc + np.array([0, 0.2, -1.2]), 0.5, 0.5), k=0.25)
    f.add(Ellipsoid(hc, (1.35, 1.45, 1.75)), k=0.2)
    fy = hc[1] - 1.4
    for sx in (-1, 1):
        e = np.array([hc[0] + sx * 0.5, fy + 0.25, hc[2] + 0.25])
        f.sub(Ellipsoid(e, (0.38, 0.3, 0.26)), k=0.08)  # sunken eye
        f.add(Sphere(e + np.array([0, 0.12, 0]), 0.2 if rf(0.2) == 0.2 else rf(0.2)), k=0.02)
        f.add(Ellipsoid(e + np.array([sx * 0.1, 0.05, 0.4]), (0.42, 0.14, 0.12), rot_matrix(0, -sx * 20, 0)), k=0.05)  # scowling brow
        f.add(Ellipsoid(np.array([hc[0] + sx * 0.75, fy + 0.45, hc[2] - 0.45]), (0.35, 0.3, 0.4)), k=0.15)  # gaunt cheekbone
        hp = [hc + np.array([sx * 0.55, -0.2, 1.4]), hc + np.array([sx * 0.95, -0.25, 2.5]), hc + np.array([sx * 0.8, 0.15, 3.3])]
        f.add(Tube(spline(hp, 3), [0.38, 0.33, 0.28, 0.24, 0.22, rf(0.2), rf(0.18)]), k=0.12)  # horn
    mc = np.array([hc[0], fy + 0.25, hc[2] - 0.85])
    f.sub(Ellipsoid(mc, (0.5, 0.4, 0.38)), k=0.06)  # gaping mouth
    for x in (-0.25, 0.0, 0.25):
        f.add(Box(mc + np.array([x, 0.2, 0.22]), np.array([0.11, 0.15, 0.15]) * 1.6, 0.03), k=0.02)  # blackened teeth
    HEAD_TOP = float(hc[2] + 3.5 - H)
    hair = lambda X, Y, Z: 0.05 * nz(X * 3, Y * 3, Z * 3)
    f.add(Displace(Ellipsoid(hc + np.array([0, 0.35, 0.35]), (1.5, 1.5, 1.7)), hair, 0.06), k=0.15)
    for j in range(13):  # long wild locks down the back, blowing to her right
        a = math.radians(-100 + 200 * j / 12 + 90)
        d = np.array([math.cos(a), math.sin(a), 0])
        if d[1] < -0.5:
            continue
        p0 = hc + np.array([d[0] * 1.1, 0.2 + d[1] * 1.1, 0.9])
        p1 = hc + np.array([d[0] * 1.6 - 0.3, 0.6 + d[1] * 1.6, -1.2])
        p2 = np.array([bx + d[0] * 2.2 - 1.6, by + 1.2 + d[1] * 1.8, TT + 8.0]) + rng.uniform(-0.3, 0.3, 3) * np.array([1, 1, 0])
        p3 = np.array([bx + d[0] * 2.4 - 3.2, by + 1.8 + d[1] * 1.8, TT + 4.2 + rng.uniform(-0.6, 0.6)])
        f.add(Tube(spline([p0, p1, p2, p3], 4), [0.42, 0.42, 0.42, 0.42, 0.4, 0.4, 0.38, 0.36, 0.34, 0.32, rf(0.3), rf(0.29), rf(0.28)]), k=0.15)
    # ---- tray of snuffed candles at her feet
    tc = np.array([-5.6, -6.0, TT + 0.25])
    f.add(Box(tc, np.array([2.0, 1.4, 0.2]), 0.1), k=0.05)
    f.add(Box(tc + np.array([0, 0, 0.25]), np.array([2.0, 1.4, 0.1]), 0.05), k=0.0)
    for (x, y, h) in ((-1.2, -0.6, 1.0), (-0.3, 0.5, 0.6), (0.6, -0.4, 1.4), (1.3, 0.5, 0.4), (-1.1, 0.6, 0.8)):
        c = tc + np.array([x, y, 0.3])
        f.add(Cone(c, c + np.array([0, 0, h]), 0.32, 0.3), k=0.05)  # candle stub
        f.add(Ellipsoid(c + np.array([0.15, 0, 0.1]), (0.5, 0.4, 0.12)), k=0.05)  # wax pool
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
    """Top of the horns above the base top."""
    return HEAD_TOP

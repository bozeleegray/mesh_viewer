"""Bake-kani, Medium, 25 mm base: the monster crab of Japanese (Yamanashi) folklore, which appears at a ruined
mountain temple in the guise of a monk and poses a riddle to the travelling priests who stay the night, killing any
who cannot answer, until one sees through it ("a crab, with two big legs and eight small, walking sideways with
eyes that look to the heavens") and strikes it with his tokko. It looms over the temple veranda, a huge armoured
crab rearing up with claws raised, eye stalks lifted, a tattered monk's kesa still draped over its shell, the
priest's dropped vajra and a candle on the boards.

Built directly as one signed-distance field in the 25 mm frame: a broad, bumpy carapace with spines along its front
edge, two great pincer claws raised with toothed fingers, eight jointed walking legs splayed on the boards, eye
stalks with round eyes, mouthparts; a torn kesa draped over the shell; veranda planks, a candle stand and a tokko.

Base (flagstone): a ruined temple veranda.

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

META = {"name": "Bake-kani", "diam": 25.0, "size": "M", "height": 13.0, "color": (150, 60, 40)}
TAGS = {"category": "monster", "race": "bake_kani", "creature_type": "monstrosity", "role": "riddling monster",
        "weapons": [], "gear": ["kesa"], "armor": "none",
        "features": ["giant crab", "carapace", "raised pincers", "eye stalks", "monk's kesa"],
        "pose": "rearing over a veranda with claws raised"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=7777):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 15.0), config.vox(0.07))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- veranda planks
    f.add(Box(np.array([0, 0, G - 0.1]), (12.5, 12.5, 0.6), 0.05), k=0.05)
    for x in np.arange(-11, 12, 2.2):
        f.sub(Box(np.array([x, 0, G + 0.5]), (0.1 if rf(0.1) == 0.1 else 0.15, 12.5, 0.12), 0.02), k=0.01)
    T = G + 0.5
    # ---- carapace, reared up toward the viewer
    cc = np.array([0.0, 1.0, T + 4.2])
    rot = rot_matrix(-25, 0, 0)
    f.add(Displace(Ellipsoid(cc, (4.2, 3.2, 1.6), rot), lambda X, Y, Z: 0.15 * nz(X * 2, Y * 2, Z * 2), 0.2), k=0.3)
    for j in range(7):  # spines along the front edge
        a = math.radians(-60 + 20 * j)
        p = cc + np.array([4.0 * math.sin(a), -2.6 * math.cos(a), -1.1 * math.cos(a) + 0.4])
        f.add(Cone(p, p + np.array([0.4 * math.sin(a), -0.6, 0.2]), 0.35, rf(0.2)), k=0.06)
    for (x, y) in ((-1.5, 0.5), (1.5, 0.5), (0, 1.8), (-2.4, 1.8), (2.4, 1.8)):
        f.add(Sphere(cc + np.array([x, y, 1.2 + 0.4 * (y < 1)]), 0.45), k=0.2)  # bumps on the shell
    # ---- the torn kesa draped over the shell
    for j in range(5):
        x = -2.0 + 1.0 * j
        p0 = cc + np.array([x, 1.8, 1.5])
        f.add(Tube(spline([p0, p0 + np.array([0, 1.0, -0.4]), p0 + np.array([0.2, 1.8, -2.4 + 0.3 * (j % 2)])], 2), [0.55, 0.55, 0.5, 0.45, rf(0.35)]), k=0.25)
    f.add(Tube([cc + np.array([-2.6, 1.6, 1.4]), cc + np.array([2.6, 1.6, 1.4])], [0.35, 0.35]), k=0.1)  # patchwork seam band
    # ---- eight jointed walking legs splayed on the boards
    for sx in (-1, 1):
        for k_ in range(4):
            a = math.radians(-20 + 32 * k_)
            hip = cc + np.array([sx * 3.4 * math.cos(a), 1.2 * math.sin(a) + 0.4, -1.2])
            kn = hip + np.array([sx * 2.0 * math.cos(a), 1.5 * math.sin(a), 1.2])
            tip = np.array([kn[0] + sx * 1.2 * math.cos(a), kn[1] + 1.0 * math.sin(a), T + 0.1])
            f.add(Tube([hip, kn, tip], [0.55, 0.45, 0.32]), k=0.12)
            f.add(Sphere(kn, 0.5), k=0.08)
    # ---- the two great pincer claws raised
    for sx in (-1, 1):
        sh = cc + np.array([sx * 3.0, -2.0, -0.4])
        el = sh + np.array([sx * 1.6, -1.4, 1.6])
        wr = el + np.array([-sx * 0.4, -1.0, 2.2])
        f.add(Tube([sh, el, wr], [0.8, 0.7, 0.65]), k=0.2)
        f.add(Sphere(el, 0.75), k=0.1)
        pc = wr + np.array([0, -0.4, 1.0])
        f.add(Ellipsoid(pc, (0.95, 1.0, 1.4)), k=0.2)  # claw palm
        fixed = spline([pc + np.array([0, -0.2, 1.0]), pc + np.array([-sx * 0.2, -0.5, 2.2]), pc + np.array([-sx * 0.6, -0.4, 2.9])], 2)
        f.add(Tube(fixed, [0.6, 0.5, 0.4, 0.32, rf(0.25)]), k=0.1)
        mov = spline([pc + np.array([sx * 0.6, -0.3, 0.8]), pc + np.array([sx * 1.1, -0.6, 1.9]), pc + np.array([sx * 0.8, -0.5, 2.7])], 2)
        f.add(Tube(mov, [0.5, 0.42, 0.36, 0.3, rf(0.25)]), k=0.1)
        for t in (1, 2):  # teeth
            f.add(Cone(fixed[t], fixed[t] + np.array([sx * 0.4, 0, 0]), 0.22 if rf(0.22) == 0.22 else 0.26, rf(0.15)), k=0.02)
    # ---- eye stalks and mouthparts at the front
    fr = cc + np.array([0, -2.8, 0.9])
    for sx in (-1, 1):
        b = fr + np.array([sx * 0.8, 0, 0])
        e = b + np.array([sx * 0.3, -0.3, 1.6])
        f.add(Tube([b, e], [0.35, 0.3]), k=0.05)
        f.add(Sphere(e, 0.45), k=0.04)
    f.add(Ellipsoid(fr + np.array([0, -0.1, -1.0]), (1.0, 0.5, 0.7)), k=0.2)  # mouthparts
    for j in range(4):
        f.add(Box(fr + np.array([-0.45 + 0.3 * j, -0.5, -1.0]), (0.12 if rf(0.12) == 0.12 else 0.15, 0.12 if rf(0.12) == 0.12 else 0.15, 0.5), 0.04), k=0.02)
    HEAD_TOP = float(cc[2] + 7.4 - H)
    # ---- candle stand and the priest's dropped tokko
    cs = np.array([6.5, -5.0, T])
    f.add(Cone(cs, cs + np.array([0, 0, 0.5]), 0.9, 0.6), k=0.05)
    f.add(Tube([cs + np.array([0, 0, 0.4]), cs + np.array([0, 0, 2.6])], [0.3, 0.3]), k=0.03)
    f.add(Tube([cs + np.array([0, 0, 2.6]), cs + np.array([0, 0, 3.8])], [0.42, 0.42]), k=0.03)  # candle
    tk = np.array([-5.5, -6.0, T + 0.35])
    f.add(Tube([tk + np.array([-0.6, 0, 0]), tk + np.array([0.6, 0, 0])], [0.35, 0.35]), k=0.03)
    for sx in (-1, 1):
        f.add(Cone(tk + np.array([sx * 0.6, 0, 0]), tk + np.array([sx * 1.4, 0, 0]), 0.42, rf(0.2)), k=0.03)  # vajra prongs
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 1.0)).astype(np.float32)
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
    """Top of the raised claws above the base top."""
    return HEAD_TOP

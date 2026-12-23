"""Oboroguruma, Medium, 25 mm base: the hazy-moon ox-cart of Japanese folklore, the resentment of a noblewoman
who lost her place in a crowded festival cart-jam, returned as a phantom ox-cart (gissha) that creaks through
Kyoto's streets on misty, moonlit nights with a huge, grotesque, glaring face filling the front of its cab where
the blinds should be. It rolls on its great spoked wheels out of a bank of mist, with no ox between its shafts.

Built directly as one signed-distance field in the 25 mm frame: a lacquered gissha cab with panelled sides, a
curved, overhanging roof with upturned eaves and a ridge, a rear blind; two great spoked wheels with hubs and
rims; long shafts with a crossbar resting on a stand; and in the front opening an enormous face: a furrowed
brow, glaring eyes, a broad nose, puffed cheeks, a snarling mouth with teeth and blackened (ohaguro) brows, its
long hair streaming back over the roof; a bank of mist billowing under and behind the cart.

Base (cobblestone): a Kyoto street.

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

META = {"name": "Oboroguruma", "diam": 25.0, "size": "M", "height": 16.0, "color": (60, 45, 40)}
TAGS = {"category": "monster", "race": "oboroguruma", "creature_type": "undead", "role": "phantom cart",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["ox-cart", "giant face", "spoked wheels", "mist"],
        "pose": "rolling out of the mist, face glaring from the cab"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=2929):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 17.0), config.vox(0.075))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    WR = 4.6  # wheel radius
    ax_z = G + WR - 0.15
    ax_y = 1.5
    # ---- cab (gissha box)
    cx0, cx1 = -3.2, 3.2
    cy0, cy1 = -2.6, 5.4
    cz0, cz1 = ax_z - 0.8, ax_z + 6.2
    cc = np.array([(cx0 + cx1) / 2, (cy0 + cy1) / 2, (cz0 + cz1) / 2])
    f.add(Box(cc, ((cx1 - cx0) / 2, (cy1 - cy0) / 2, (cz1 - cz0) / 2), 0.2), k=0.1)
    f.sub(Box(np.array([cc[0], cy0 + 0.6, cc[2] + 0.4]), ((cx1 - cx0) / 2 - 0.7, 1.4, (cz1 - cz0) / 2 - 0.9), 0.2), k=0.1)  # front opening
    for sx in (-1, 1):  # panelled sides: raised frame strips
        x = cx0 if sx < 0 else cx1
        for y in np.linspace(cy0 + 0.3, cy1 - 0.3, 4):
            f.add(Box(np.array([x + sx * 0.1, y, cc[2]]), (0.3, 0.3, (cz1 - cz0) / 2), 0.08), k=0.05)
        f.add(Box(np.array([x + sx * 0.1, cc[1], cz0 + 2.2]), (0.3, (cy1 - cy0) / 2, 0.3), 0.08), k=0.05)
        f.add(Box(np.array([x + sx * 0.1, cc[1], cz1 - 0.4]), (0.3, (cy1 - cy0) / 2, 0.3), 0.08), k=0.05)
    # curved overhanging roof with upturned eaves
    ry0, ry1 = cy0 - 1.6, cy1 + 1.2
    rz = cz1 + 0.1

    def roof(X, Y, Z):
        u = np.clip(np.abs(X) / 4.4, 0, 1.2)
        top = rz + 1.6 * (1 - u * u) + 0.0
        top = top + 0.5 * np.clip(np.abs(Y - (ry0 + ry1) / 2) - (ry1 - ry0) / 2 + 1.5, 0, None)  # eaves sweep up at the ends
        d1 = np.maximum(Z - (top + 0.45), (top - 0.45) - Z)
        d2 = np.maximum(np.abs(X) - 4.4, np.maximum(Y - ry1, ry0 - Y))
        return np.maximum(d1 * 0.7, d2)

    f.add(Func(roof, (-5, ry0 - 0.5, rz - 1), (5, ry1 + 0.5, rz + 3.5)), k=0.15)
    f.add(Box(np.array([0, (ry0 + ry1) / 2, rz + 1.95]), (0.4, (ry1 - ry0) / 2 + 0.2, 0.3), 0.1), k=0.1)  # ridge
    # rear blind (sudare) with slats
    for z in np.arange(cz0 + 0.8, cz1 - 0.4, 0.75):
        f.add(Box(np.array([0, cy1 + 0.15, z]), (cx1 - 0.6, 0.3, 0.3), 0.1), k=0.05)
    # ---- the great face in the front opening
    fc = np.array([0, cy0 - 0.2, cc[2] + 0.5])
    f.add(Ellipsoid(fc + np.array([0, 0.9, 0]), (2.9, 1.6, 3.1)), k=0.3)
    f.add(Ellipsoid(fc + np.array([0, -0.4, 1.3]), (2.5, 0.7, 0.55)), k=0.3)  # furrowed brow
    for z in (1.85, 2.3):
        f.add(Tube([fc + np.array([-1.5, -0.25, z]), fc + np.array([0, -0.45, z + 0.15]), fc + np.array([1.5, -0.25, z])], [0.22, 0.25, 0.22]), k=0.15)
    for sx in (-1, 1):
        e = fc + np.array([sx * 1.1, -0.55, 0.6])
        f.sub(Sphere(e, 0.55), k=0.08)
        f.add(Sphere(e + np.array([0, 0.05, 0]), 0.48), k=0.04)  # glaring eyeballs
        f.sub(Sphere(e + np.array([sx * -0.1, -0.45, 0.0]), 0.2 if rf(0.2) == 0.2 else 0.22), k=0.02)  # pupils
        f.add(Ellipsoid(fc + np.array([sx * 1.55, -0.3, -0.6]), (0.75, 0.55, 0.65)), k=0.25)  # puffed cheeks
        f.add(Ellipsoid(fc + np.array([sx * 0.95, -0.8, 1.25]), (0.5, 0.3, 0.22), rot_matrix(0, sx * 15, 0)), k=0.08)  # ohaguro brow dots
    f.add(Cone(fc + np.array([0, -0.6, 0.6]), fc + np.array([0, -1.3, -0.3]), 0.45, 0.6), k=0.2)  # broad nose
    for sx in (-1, 1):
        f.add(Sphere(fc + np.array([sx * 0.45, -1.2, -0.45]), 0.38), k=0.15)  # nostrils flare
    mo = fc + np.array([0, -0.6, -1.55])
    f.sub(Ellipsoid(mo, (1.5, 0.6, 0.5)), k=0.1)  # snarling mouth
    for j in range(6):
        x = -1.0 + 0.4 * j
        f.add(Cone(mo + np.array([x, -0.35, 0.42]), mo + np.array([x, -0.35, 0.05]), 0.2 if rf(0.2) == 0.2 else 0.22, rf(0.12)), k=0.02)
        f.add(Cone(mo + np.array([x + 0.2, -0.35, -0.42]), mo + np.array([x + 0.2, -0.35, -0.1]), 0.2 if rf(0.2) == 0.2 else 0.22, rf(0.12)), k=0.02)
    f.add(Ellipsoid(fc + np.array([0, -0.3, -2.4]), (1.3, 0.6, 0.55)), k=0.2)  # heavy chin
    # long hair streaming back over the roof
    for j in range(7):
        x = -2.4 + 0.8 * j
        p = np.array([x, cy0 - 0.4, rz + 0.4])
        Q = spline([p + np.array([0, 0.6, -1.0]), p + np.array([0.2 * (j - 3), 1.5, 1.2]), p + np.array([0.35 * (j - 3), 4.5, 1.6]), p + np.array([0.5 * (j - 3), 7.5, 1.1])], 2)
        f.add(Tube(Q, np.linspace(0.6, 0.45, len(Q)).tolist()), k=0.2)
    # ---- great spoked wheels
    for sx in (-1, 1):
        wc = np.array([sx * 3.9, ax_y, ax_z])
        f.add(Torus(wc, (1, 0, 0), WR - 0.4, 0.45), k=0.05)  # rim
        f.add(Tube([wc + np.array([-sx * 0.6, 0, 0]), wc + np.array([sx * 0.7, 0, 0])], [0.95, 0.75]), k=0.1)  # hub
        for j in range(12):
            a = j * 2 * math.pi / 12
            d = np.array([0, math.cos(a), math.sin(a)])
            f.add(Tube([wc + d * 0.7, wc + d * (WR - 0.6)], [0.33, 0.31]), k=0.05)  # spokes
    f.add(Tube([np.array([-4.3, ax_y, ax_z]), np.array([4.3, ax_y, ax_z])], [0.42, 0.42]), k=0.05)  # axle
    # ---- shafts reaching forward to a stand, no ox between them
    for sx in (-1, 1):
        s0 = np.array([sx * 2.2, cy1 - 0.5, cz0 + 0.1])
        s1 = np.array([sx * 2.0, -10.2, G + 2.1])
        f.add(Tube(spline([s0, np.array([sx * 2.2, cy0 - 1.0, cz0 - 0.2]), s1], 3), [0.45, 0.45, 0.45, 0.45, 0.42, 0.42, 0.42]), k=0.05)
    f.add(Tube([np.array([-2.6, -9.6, G + 2.25]), np.array([2.6, -9.6, G + 2.25])], [0.45, 0.45]), k=0.05)  # yoke bar
    for sx in (-1, 1):  # shaft stand (shiji)
        f.add(Tube([np.array([sx * 1.4, -9.4, G - 0.3]), np.array([sx * 1.6, -9.4, G + 2.0])], [0.42, 0.42]), k=0.05)
    # ---- billowing mist under and behind the cart
    for (x, y, z, s) in ((0, 4.5, 0.8, 2.6), (3.5, 7.5, 1.0, 2.2), (-3.5, 7.0, 1.2, 2.3), (0, 8.5, 2.6, 2.0), (-5.5, 3.0, 0.6, 1.6),
                         (5.5, 2.5, 0.6, 1.6), (0, 0.5, 0.6, 1.8)):
        f.add(Displace(Ellipsoid(np.array([x, y, G + z]), (s * 1.3, s, s * 0.8)), lambda X, Y, Z: 0.25 * nz(X * 1.2, Y * 1.2, Z * 1.2), 0.3), k=0.6)
    HEAD_TOP = float(rz + 2.3 - H)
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
    base, _ = textured_base(META["diam"], "cobblestone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the roof ridge above the base top."""
    return HEAD_TOP

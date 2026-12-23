"""Shuten-doji, Medium, 25 mm base: the sake-drinking oni king of Mount Oe in Japanese legend, the most feared of the
oni, who with his band raided the capital until Minamoto no Raiko's band, disguised as mountain monks, plied him with
poisoned sake and beheaded him. He sits cross-legged on a bear-fur rug in his mountain fortress, a huge, red-faced
oni lord with long wild hair and five horns, wearing a rich robe open at the chest, lifting a huge sake dish in one
hand, a great iron kanabo club leaning beside him and a sake cask at his side.

Built directly as one signed-distance field in the 25 mm frame: a seated, burly oni in a wide-sleeved robe over a
muscular chest, a sash, crossed legs; a large head with a heavy brow, bulging eyes, a broad nose, a grinning mouth
with tusks, five horns and a mane of long wild hair; a huge flat sake dish (sakazuki) raised in his right hand; an
iron-studded kanabo club leaning on his left; a bear-fur rug; a sake cask (taru) with hoops and a ladle.

Base (rocky): a mountain fortress floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Shuten-doji", "diam": 25.0, "size": "M", "height": 17.0, "color": (170, 60, 50)}
TAGS = {"category": "monster", "race": "shuten_doji", "creature_type": "fiend", "role": "oni king",
        "weapons": ["kanabo"], "gear": ["sake dish", "sake cask"], "armor": "none",
        "features": ["oni king", "five horns", "red face", "robe", "sake"],
        "pose": "seated cross-legged, raising a sake dish"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=9595):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 18.0), config.vox(0.072))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- bear-fur rug
    f.add(Displace(Ellipsoid(np.array([0, 0.5, G + 0.1]), (7.0, 6.0, 1.0)), lambda X, Y, Z: 0.15 * nz(X * 3, Y * 3, Z * 3), 0.2), k=0.2)
    for (x, y) in ((-6.0, -3.5), (6.0, -3.5), (-5.5, 5.0), (5.5, 5.0)):
        f.add(Ellipsoid(np.array([x, y, G + 0.2]), (1.2, 0.9, 0.4)), k=0.3)  # paws
    T = G + 0.6
    # ---- seated oni: crossed legs, robe, burly torso
    f.add(Ellipsoid(np.array([0, -0.3, T + 1.3]), (4.2, 3.0, 1.5)), k=0.6)  # crossed legs under the robe
    for sx in (-1, 1):
        f.add(Ellipsoid(np.array([sx * 2.2, -1.8, T + 0.9]), (1.8, 1.5, 0.95), rot_matrix(0, 0, sx * 30)), k=0.4)  # knees
        f.add(Ellipsoid(np.array([-sx * 1.1, -2.4, T + 0.6]), (1.0, 0.6, 0.5), rot_matrix(0, 0, sx * 70)), k=0.2)  # bare feet
    tc = np.array([0, 0.6, T + 5.2])
    f.add(Ellipsoid(tc, (2.8, 2.0, 3.0)), k=0.8)  # burly torso
    for sx in (-1, 1):
        f.add(Ellipsoid(tc + np.array([sx * 0.9, -1.7, 0.9]), (0.9, 0.45, 0.75)), k=0.3)  # bare chest muscles
        f.add(Tube([tc + np.array([sx * 1.6, -1.3, 2.5]), tc + np.array([sx * 0.7, -2.0, 0.3]), tc + np.array([sx * 1.0, -1.9, -1.6])], [0.4, 0.4, 0.4]), k=0.15)  # robe edges open at the chest
    f.add(Torus(np.array([0, 0.6, T + 2.8]), (0, 0, 1), 2.6, 0.5), k=0.3)  # sash
    # arms in wide sleeves: right raises a huge sake dish, left rests on the kanabo
    sh_r = tc + np.array([-2.7, 0, 1.9])
    el_r = sh_r + np.array([-1.2, -1.6, -1.0])
    hd_r = el_r + np.array([0.4, -1.0, 2.0])
    f.add(Tube([sh_r, el_r], [1.2, 1.1]), k=0.4)
    f.add(Ellipsoid(el_r + np.array([-0.2, 0.4, -0.9]), (1.1, 1.4, 1.6)), k=0.4)  # sleeve
    f.add(Tube([el_r, hd_r], [0.85, 0.7]), k=0.3)
    f.add(Sphere(hd_r, 0.75), k=0.15)
    sd = hd_r + np.array([0.1, -0.3, 0.9])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - sd[0]) ** 2 + (Y - sd[1]) ** 2) - (2.0 - 0.6 * np.clip((sd[2] + 0.5 - Z) / 0.6, 0, 1)), np.abs(Z - sd[2] - 0.2) - 0.35),
               sd - np.array([2.2, 2.2, 0.6]), sd + np.array([2.2, 2.2, 0.8])), k=0.05)  # sakazuki dish
    f.add(Torus(sd + np.array([0, 0, 0.55]), (0, 0, 1), 1.75, 0.3), k=0.05)  # raised rim of the dish
    sh_l = tc + np.array([2.7, 0, 1.9])
    el_l = sh_l + np.array([1.2, -1.2, -1.6])
    hd_l = el_l + np.array([0.6, -0.8, 0.6])
    f.add(Tube([sh_l, el_l], [1.2, 1.1]), k=0.4)
    f.add(Ellipsoid(el_l + np.array([0.2, 0.4, -0.9]), (1.1, 1.4, 1.6)), k=0.4)
    f.add(Tube([el_l, hd_l], [0.85, 0.7]), k=0.3)
    f.add(Sphere(hd_l, 0.75), k=0.15)
    kb0 = np.array([hd_l[0] + 0.6, hd_l[1] - 0.6, T - 0.2])
    kb1 = hd_l + np.array([0.3, 0.6, 4.6])
    f.add(Tube([kb0, hd_l + np.array([0.1, -0.1, 0.4]), kb1], [0.45, 0.65, 0.95]), k=0.05)  # kanabo
    for t in np.linspace(0.35, 0.95, 6):
        q = hd_l + np.array([0.1, -0.1, 0.4]) + (kb1 - hd_l - np.array([0.1, -0.1, 0.4])) * t
        for j in range(4):
            a = j * math.pi / 2 + t * 3
            d = np.array([math.cos(a), math.sin(a), 0])
            f.add(Cone(q + d * 0.7, q + d * 1.15, 0.28, rf(0.15)), k=0.02)  # iron studs
    # ---- the head: heavy brow, bulging eyes, tusks, five horns, wild mane
    hc = tc + np.array([0, -0.6, 4.0])
    f.add(Tube([tc + np.array([0, -0.2, 2.6]), hc + np.array([0, 0.4, -1.0])], [1.3, 1.2]), k=0.5)
    f.add(Ellipsoid(hc, (1.7, 1.6, 1.8)), k=0.4)
    f.add(Ellipsoid(hc + np.array([0, -1.3, 0.75]), (1.5, 0.5, 0.4)), k=0.2)  # heavy brow
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.65, -1.45, 0.3])
        f.add(Sphere(e, 0.4), k=0.04)
        f.sub(Sphere(e + np.array([0, -0.33, 0]), 0.18), k=0.02)
        f.add(Cone(hc + np.array([sx * 0.7, -1.3, -1.1]), hc + np.array([sx * 0.8, -1.5, -0.2]), 0.3, rf(0.15)), k=0.03)  # upward tusks
    f.add(Cone(hc + np.array([0, -1.6, 0.3]), hc + np.array([0, -2.1, -0.2]), 0.45, 0.55), k=0.15)  # broad nose
    f.sub(Ellipsoid(hc + np.array([0, -1.45, -0.85]), (1.0, 0.4, 0.3)), k=0.05)  # grin
    for (x, y, ln) in ((0, 0, 1.8), (-0.9, 0.2, 1.4), (0.9, 0.2, 1.4), (-1.5, 0.4, 1.1), (1.5, 0.4, 1.1)):  # five horns
        b = hc + np.array([x, y - 0.3, 1.4 - 0.2 * abs(x)])
        f.add(Cone(b, b + np.array([x * 0.4, -0.2, ln]), 0.42, rf(0.18)), k=0.08)
    for j in range(18):  # long wild mane
        a = math.radians(-125 + 250 * j / 17)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = hc + d * 1.5 + np.array([0, 0.2, 0.8])
        L = 3.5 + 0.8 * ((j * 7) % 3) / 2
        f.add(Tube(spline([p, p + d * 0.9 + np.array([0, 0.4, -1.0]), p + d * 1.5 + np.array([0, 0.8, -L])], 2), [0.55, 0.5, 0.45, 0.4, rf(0.32)]), k=0.2)
    HEAD_TOP = float(hc[2] + 3.4 - H)
    # ---- sake cask with hoops and a ladle
    ck = np.array([-6.0, 3.5, T])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - ck[0]) ** 2 + (Y - ck[1]) ** 2) - (1.7 + 0.15 * np.sin(np.clip((Z - ck[2]) / 3.6, 0, 1) * math.pi)), np.maximum(Z - (ck[2] + 3.6), (ck[2] - 0.6) - Z)),
               ck - np.array([2.0, 2.0, 0.7]), ck + np.array([2.0, 2.0, 3.7])), k=0.05)
    for z in (0.7, 2.9):
        f.add(Torus(ck + np.array([0, 0, z]), (0, 0, 1), 1.85, 0.3), k=0.02)
    f.add(Tube([ck + np.array([0.3, 0, 3.6]), ck + np.array([1.6, -1.2, 5.0])], [0.3, 0.3]), k=0.03)  # ladle handle
    f.add(Cone(ck + np.array([0.0, 0.2, 3.5]), ck + np.array([0.0, 0.2, 4.1]), 0.55, 0.6), k=0.03)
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
    """Top of his horns above the base top."""
    return HEAD_TOP

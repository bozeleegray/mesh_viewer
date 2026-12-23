"""Onyudo, Large, 50 mm base: the great priest of Japanese folklore, a gigantic shaven-headed monk who
appears on mountain roads at night, growing taller the longer one looks up at him; looking down at his feet
makes him shrink away. He towers over a tiny frightened traveller on the road, rising out of a bank of
mist, his robe and stole hanging in heavy folds, a ringed priest's staff (shakujo) in one hand and the other
reaching down, his heavy-browed face leaning over to look at the traveller.

Built directly as one signed-distance field in the 50 mm frame: a mist bank at the giant's feet (merged
lobes), a tall robe (Dress) with a kesa stole draped over one shoulder and its ring, huge sleeves, a reaching
hand with thick fingers, a staff with a ringed finial, a big bald head with a heavy brow, deep eyes, broad
nose, a downturned mouth and long earlobes; a tiny traveller (straw hat, cape, walking stick) cowering on
the road.

Base (rocky): a mountain road.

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

META = {"name": "Onyudo", "diam": 50.0, "size": "L", "height": 40.0, "color": (130, 120, 110)}
TAGS = {"category": "monster", "race": "onyudo", "creature_type": "giant", "role": "omen",
        "weapons": ["shakujo staff"], "gear": ["kesa stole"], "armor": "none",
        "features": ["giant monk", "bald head", "mist", "tiny traveller"],
        "pose": "towering over a traveller, leaning down, staff in hand"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=9393):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 41.0), config.vox(0.13))
    nz = Noise3(1.5, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.3
    cx, cy = 0.0, 5.0
    # ---- mist bank at the giant's feet
    for j in range(11):
        a = j * 2 * math.pi / 11
        c = np.array([cx + 7.5 * math.cos(a), cy + 6.0 * math.sin(a), G + rng.uniform(1.2, 3.0)])
        f.add(Displace(Sphere(c, rng.uniform(3.0, 4.2)), lambda X, Y, Z: 0.35 * nz(X, Y, Z), 0.4), k=1.2)
    # ---- the towering robe
    f.add(Dress((cx, cy), 4.6, 4.0, G + 24.0, G + 2.0, flare=0.16, folds=(0.45, 14), hem_amp=0.4, bead=0.5, seed=seed), k=0.4)
    ch = np.array([cx, cy - 0.6, G + 26.5])
    f.add(Ellipsoid(ch, (5.0, 3.8, 4.0)), k=1.2)  # massive chest and shoulders
    # kesa stole draped over the left shoulder, diagonally across the chest, with its ring
    st = spline([np.array([cx + 4.0, cy - 0.5, G + 29.5]), np.array([cx + 1.0, cy - 4.0, G + 26.5]), np.array([cx - 3.0, cy - 3.6, G + 20.0]),
                 np.array([cx - 4.6, cy - 2.0, G + 15.0])], 4)
    for i in range(len(st) - 1):
        d = _n(st[i + 1] - st[i])
        side = _n(np.cross(d, np.array([0, -1.0, 0.2])))
        f.add(_FlatEllipse((st[i] + st[i + 1]) / 2 + np.array([0, -0.2, 0]), side, d, _n(np.cross(side, d)), 1.8, np.linalg.norm(st[i + 1] - st[i]) * 0.7 + 0.4, 0.45), k=0.3)
    f.add(Torus(st[3] + np.array([0, -0.7, 0]), (0, 1.0, 0.2), 0.8, 0.28), k=0.1)  # kesa ring
    for k_ in range(4):  # patchwork seams of the kesa
        p = st[2 + 3 * k_] if 2 + 3 * k_ < len(st) else st[-2]
        f.sub(Box(p + np.array([0, -0.75, 0]), np.array([1.7, 0.1, 0.1]), 0.0, rot_matrix(0, 35, 0)), k=0.02)
    # right arm holding the staff; left arm reaching down toward the traveller
    tr = np.array([2.5, -9.5, G - 0.3])  # where the traveller cowers
    sh = ch + np.array([-4.6, 0.4, 1.0])
    el = sh + np.array([-2.4, -2.2, -6.0])
    hd = el + np.array([0.2, -2.6, 1.2])
    f.add(Tube([sh, el, hd], [2.0, 1.6, 1.2]), k=0.8)
    f.add(Displace(Ellipsoid(el + np.array([-0.4, 0.8, -2.4]), (2.2, 2.4, 3.6), rot_matrix(-10, 0, 0)), lambda X, Y, Z: 0.15 * nz(X, Y, Z), 0.18), k=0.8)  # great sleeve
    f.add(Ellipsoid(hd, (1.0, 1.1, 1.0)), k=0.3)  # fist round the staff
    sb = np.array([hd[0] - 0.2, hd[1] - 0.5, G + 0.5])
    stop = np.array([hd[0] - 0.4, hd[1] - 0.8, G + 34.0])
    f.add(Cone(sb, stop, 0.55, 0.5), k=0.2)  # staff
    fin = stop + np.array([0, 0, 1.6])
    f.add(Torus(fin, (0, 1.0, 0), 1.5, 0.3), k=0.1)  # ringed finial
    f.add(Cone(stop, fin + np.array([0, 0, 1.8]), 0.45, rf(0.3)), k=0.1)
    for a in (-60, -20, 20, 60):
        r = math.radians(a)
        f.add(Torus(fin + np.array([1.5 * math.sin(r) * 1.05, 0, -1.5 * math.cos(r) * 0.7]), (1.0, 0, 0), 0.5, 0.18), k=0.04)  # jingle rings
    sh2 = ch + np.array([4.6, 0.4, 1.0])
    el2 = sh2 + np.array([2.6, -3.4, -4.8])
    hd2 = tr + np.array([1.8, 0.8, 8.5])
    f.add(Tube([sh2, el2, hd2], [2.0, 1.6, 1.1]), k=0.8)
    f.add(Displace(Ellipsoid(el2 + np.array([0.6, 1.0, -2.2]), (2.2, 2.4, 3.4), rot_matrix(-15, 0, 0)), lambda X, Y, Z: 0.15 * nz(X, Y, Z), 0.18), k=0.8)
    f.add(Ellipsoid(hd2, (1.1, 1.0, 0.7)), k=0.3)  # open hand, palm down
    for j in range(4):
        a = math.radians(-30 + 20 * j)
        d = np.array([math.sin(a) * 0.5, -math.cos(a), -0.5])
        f.add(Tube([hd2 + _n(d) * 0.8, hd2 + _n(d) * 1.9, hd2 + _n(d) * 2.6 + np.array([0, 0, -0.5])], [0.42, 0.38, 0.34]), k=0.08)  # thick fingers
    f.add(Tube([hd2 + np.array([-0.9, 0.1, -0.1]), hd2 + np.array([-1.8, -0.6, -0.5])], [0.45, 0.4]), k=0.08)  # thumb
    # ---- the head leaning over
    hc = ch + np.array([0, -3.2, 5.4])
    f.add(Cone(ch + np.array([0, -1.0, 2.6]), hc + np.array([0, 1.0, -2.2]), 2.0, 1.9), k=0.6)  # neck
    f.add(Ellipsoid(hc, (3.3, 3.4, 3.7), rot_matrix(-15, 0, 0)), k=0.4)  # big bald head
    f.add(Ellipsoid(hc + np.array([0, -1.0, -2.0]), (2.6, 2.4, 2.0)), k=0.8)  # jaw
    fy = hc[1] - 3.1
    f.add(Ellipsoid(np.array([hc[0], fy + 0.6, hc[2] + 1.3]), (3.0, 1.0, 0.75), rot_matrix(-15, 0, 0)), k=0.6)  # heavy brow
    for sx in (-1, 1):
        e = np.array([hc[0] + sx * 1.25, fy + 0.6, hc[2] + 0.45])
        f.sub(Ellipsoid(e, (0.85, 0.6, 0.5)), k=0.2)
        f.add(Sphere(e + np.array([0, 0.25, -0.1]), 0.5), k=0.05)  # deep eye looking down
        f.add(Ellipsoid(hc + np.array([sx * 3.2, 0.3, -0.6]), (0.6, 1.0, 1.9)), k=0.3)  # long earlobe
    f.add(Cone(np.array([hc[0], fy + 0.3, hc[2] + 0.5]), np.array([hc[0], fy - 0.6, hc[2] - 0.9]), 0.6, 0.95), k=0.4)  # broad nose
    mouth = [np.array([hc[0] + x, fy + 0.8, hc[2] - 2.0 - 0.35 * (1 - abs(x) / 1.4)]) for x in (-1.4, -0.7, 0, 0.7, 1.4)]
    f.sub(Tube(mouth, [0.18, 0.24, 0.26, 0.24, 0.18]), k=0.05)  # downturned mouth
    HEAD_TOP = float(max(hc[2] + 3.7, fin[2] + 1.8) - H)
    # ---- the tiny traveller cowering on the road
    f.add(Ellipsoid(tr + np.array([0, 0, 1.0]), (0.9, 0.8, 1.2)), k=0.3)  # crouched body in a straw cape
    for j in range(10):
        a = j * 2 * math.pi / 10
        f.add(Cone(tr + np.array([0.6 * math.cos(a), 0.6 * math.sin(a), 2.0]), tr + np.array([1.1 * math.cos(a), 1.1 * math.sin(a), 0.4]), 0.25, rf(0.22)), k=0.08)  # cape straws
    f.add(Sphere(tr + np.array([0, -0.2, 2.4]), 0.55), k=0.2)  # head
    f.add(Cone(tr + np.array([0, -0.2, 2.75]), tr + np.array([0, -0.2, 3.5]), 1.3, 0.2), k=0.1)  # straw hat
    f.add(Cone(tr + np.array([0.8, -0.5, 1.4]), tr + np.array([2.6, -2.0, 0.3]), rf(0.25), rf(0.25)), k=0.05)  # dropped walking stick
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
    """Top of the staff finial or the head, whichever is higher, above the base top."""
    return HEAD_TOP

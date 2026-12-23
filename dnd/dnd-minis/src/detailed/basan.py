"""Basan, Medium, 25 mm base: the fire-breathing rooster of Japanese folklore (Iyo, Shikoku), a great
chicken-like bird with a crimson crest that lives in bamboo groves, comes out at night beating its wings with a
"basa-basa" sound and breathes a ghostly fire that burns nothing. It stands in a bamboo grove with its wings
flared and its neck stretched forward, crowing out a ribbon of cold flame, its huge crest and wattles flaring,
its long sickle tail feathers sweeping behind.

Built directly as one signed-distance field in the 25 mm frame: a heavy rooster body with layered hackle
feathers on the neck, wings half-opened with fanned flight feathers, long arching sickle tail feathers, strong
scaled legs with spurs and splayed toes, a head with a tall serrated crest, hanging wattles, a hooked beak
open, and a ribbon of flame tongues pouring from it; a few bamboo culms with nodes and leaf sprays.

Base (earth): a bamboo grove floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Basan", "diam": 25.0, "size": "M", "height": 18.0, "color": (170, 80, 50)}
TAGS = {"category": "monster", "race": "basan", "creature_type": "monstrosity", "role": "fire breather",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["giant rooster", "ghost fire breath", "crest and wattles", "sickle tail"],
        "pose": "wings flared, neck stretched, breathing a ribbon of flame"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _feather(f, root, d, side, L, W, k=0.08):
    """A flat, pointed feather blade from root along d, width along side."""
    nrm = _n(np.cross(d, side))
    f.add(_FlatEllipse(root + d * L * 0.5, d, side, nrm, L * 0.5, max(W, 0.42), 0.37), k=k)


def build(seed=1919):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.0), config.vox(0.075))
    nz = Noise3(0.6, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- bamboo culms with nodes and leaf sprays
    for (x, y, h, lean) in ((-7.6, 4.2, 18.5, -0.15), (-5.4, 6.8, 17.0, 0.05), (7.4, 5.0, 18.0, 0.12)):
        b = np.array([x, y, G - 0.4])
        t = b + np.array([lean * h, 0, h])
        f.add(Cone(b, t, 0.75, 0.62), k=0.1)
        for z in np.arange(2.5, h - 0.5, 2.6):
            p = b + (t - b) * (z / h)
            f.add(Torus(p, _n(t - b), 0.72, 0.17), k=0.04)  # nodes
        tip = t
        for j in range(5):  # leaf spray
            a = j * 2 * math.pi / 5 + rng.uniform(-0.3, 0.3)
            d = _n(np.array([math.cos(a), math.sin(a), -0.35]))
            side = _n(np.cross(d, np.array([0, 0, 1.0])))
            f.add(Cone(tip - np.array([0, 0, 0.4]), tip - np.array([0, 0, 0.4]) + d * 2.2, 0.45, 0.3), k=0.1)
    # ---- strong scaled legs with spurs and splayed toes
    bc = np.array([0.3, 0.8, G + 6.6])
    for sx in (-1, 1):
        th = bc + np.array([sx * 1.3, 0.3, -1.6])
        hk = np.array([sx * 1.4, 0.4, G + 2.6])
        ft = np.array([sx * 1.5, -0.2, G + 0.35])
        f.add(Ellipsoid(th, (1.0, 1.2, 1.4)), k=0.4)  # feathered thigh
        f.add(Tube([th, hk, ft], [0.65, 0.42, 0.38]), k=0.25)
        for z in np.linspace(0.2, 0.85, 5):
            f.add(Torus(hk + (ft - hk) * z, _n(ft - hk), 0.38, 0.1 if rf(0.1) == 0.1 else 0.14), k=0.02)  # leg scales
        f.add(Cone(hk + (ft - hk) * 0.5, hk + (ft - hk) * 0.5 + np.array([sx * 0.2, 0.9, 0.2]), 0.25, rf(0.2)), k=0.04)  # spur
        for a in (-35, 0, 35):
            r = math.radians(a)
            d = np.array([math.sin(r), -math.cos(r), 0])
            f.add(Tube(spline([ft, ft + d * 1.2, ft + d * 1.8 + np.array([0, 0, -0.25])], 2), [0.34, 0.33, 0.32, 0.32, 0.32]), k=0.06)
        f.add(Cone(ft, ft + np.array([0, 1.0, -0.15]), 0.28, rf(0.2)), k=0.04)  # hind toe
    # ---- heavy body, hackle feathers, neck stretched forward
    f.add(Displace(Ellipsoid(bc, (2.4, 3.2, 2.4), rot_matrix(-20, 0, 0)), lambda X, Y, Z: 0.05 * nz(X * 3, Y * 3, Z * 3), 0.06), k=0.5)
    nk = spline([bc + np.array([0, -1.8, 1.4]), bc + np.array([0, -3.2, 3.4]), bc + np.array([0, -4.8, 4.4])], 4)
    f.add(Tube(nk, [1.6, 1.45, 1.3, 1.2, 1.1, 1.0, 0.95, 0.9, 0.9]), k=0.5)
    for i in range(1, len(nk) - 2):  # layered hackle feathers cascading back over the shoulders
        p = nk[i]
        for j in range(6):
            a = math.radians(-150 + 60 * j)
            out = np.array([math.cos(a), 0.3, math.sin(a) * 0.7 + 0.3])
            d = _n(np.array([0, 1.0, -0.6]) + out * 0.4)
            f.add(Cone(p + _n(out) * 0.8, p + _n(out) * 0.8 + d * 1.5, 0.45, 0.3), k=0.1)
    hc = nk[-1] + np.array([0, -0.6, 0.6])
    f.add(Ellipsoid(hc, (0.95, 1.2, 1.0)), k=0.3)
    for j in range(5):  # tall serrated crest
        p = hc + np.array([0, -0.4 + 0.45 * j, 0.8])
        f.add(Cone(p, p + np.array([0, 0.2 * (j - 2), 1.4 - 0.15 * abs(j - 2)]), 0.42, rf(0.25)), k=0.12)
    for sx in (-1, 1):  # hanging wattles
        f.add(Ellipsoid(hc + np.array([sx * 0.35, -0.8, -1.0]), (0.35, 0.3, 0.65)), k=0.12)
        e = hc + np.array([sx * 0.75, -0.3, 0.25])
        f.add(Sphere(e, 0.26), k=0.03)
        f.sub(Sphere(e + np.array([sx * 0.15, -0.1, 0]), 0.15 if rf(0.15) == 0.15 else 0.17), k=0.02)
    f.add(Cone(hc + np.array([0, -0.9, 0.15]), hc + np.array([0, -2.0, -0.15]), 0.4, rf(0.22)), k=0.1)  # upper beak
    f.add(Cone(hc + np.array([0, -0.9, -0.3]), hc + np.array([0, -1.7, -0.75]), 0.3, rf(0.2)), k=0.08)  # lower beak, open
    HEAD_TOP = float(max(hc[2] + 2.3, G + 18.0) - H)
    # ---- the ribbon of ghostly flame pouring from the beak
    fl = spline([hc + np.array([0, -1.6, -0.3]), hc + np.array([0.5, -3.4, -0.9]), hc + np.array([-0.4, -4.4, -2.2]),
                 hc + np.array([0.6, -5.6, -4.2]), np.array([0.8, -7.4, G + 0.6])], 4)
    nf = len(fl)
    f.add(Tube(fl, [0.45 + 0.55 * math.sin(math.pi * i / (nf - 1)) for i in range(nf)]), k=0.2)  # flame ribbon (also a support)
    for i in range(2, nf - 1, 2):  # flame tongues licking off it
        d = _n(fl[i + 1] - fl[i - 1])
        for s in (-1, 1):
            out = _n(np.cross(d, np.array([0, 0, 1.0])) * s + np.array([0, 0, 0.8]))
            f.add(Tube(spline([fl[i], fl[i] + out * 0.9 + d * 0.3, fl[i] + out * 1.6 + d * 0.8], 2), [0.42, 0.36, 0.32, rf(0.28), rf(0.26)]), k=0.15)
    # ---- wings half-opened, fanned flight feathers
    for sx in (-1, 1):
        sh = bc + np.array([sx * 2.0, -0.8, 1.2])
        wr = sh + np.array([sx * 2.6, 0.8, 1.6])
        f.add(Tube([sh, wr], [0.9, 0.55]), k=0.4)
        f.add(_FlatEllipse((sh + wr) / 2 + np.array([0, 0.8, -0.6]), _n(wr - sh), np.array([0, 0.4, -1.0]), _n(np.cross(_n(wr - sh), np.array([0, 0.4, -1.0]))), 1.8, 1.4, 0.35), k=0.25)  # coverts
        for j in range(6):
            a = math.radians(-10 + 20 * j)
            d = _n(np.array([sx * math.cos(a) * 0.8, 0.5, -math.sin(a) - 0.3]))
            _feather(f, wr - _n(wr - sh) * 0.45 * j, d, _n(np.cross(d, np.array([0, 1.0, 0]))), 3.0 - 0.25 * j, 0.45)
    # ---- long arching sickle tail feathers
    tr = bc + np.array([0, 2.8, 1.0])
    for j in range(5):
        a = (j - 2) * 0.35
        Q = spline([tr, tr + np.array([math.sin(a) * 1.0, 1.6, 2.8]), tr + np.array([math.sin(a) * 1.8, 3.6, 2.4 - 0.4 * abs(j - 2)]),
                    tr + np.array([math.sin(a) * 2.2, 4.6, 0.2 - 0.4 * abs(j - 2)])], 3)
        f.add(Tube(Q, [0.55 - 0.025 * i for i in range(len(Q))]), k=0.12)  # sickle feather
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
    base, _ = textured_base(META["diam"], "earth", seed=seed)
    return base + m


def measure_height(m):
    """Top of the bamboo culms above the base top."""
    return HEAD_TOP

"""Anzû, Large, 50 mm base: the storm bird of Mesopotamian myth, a massive eagle with the head of a lion,
who stole the Tablet of Destinies from Enlil. It perches on a mountain crag with its great wings raised
and spread, roaring, one taloned foot clamped on the stolen tablet.

Built in the 25 mm frame and scaled x1.85 onto the 50 mm base, on the Thunderbird's first layout
(before its detail pass: crag of stacked boulders, deep-chested eagle body with a scale-feather texture,
raised wings from the Gynosphinx's kit, a broad fan tail braced on the stone, gripping talons). Changes:
- Head: the Panther's feline head (`panther.head_ops`: rounded cranium, short muzzle, whisker pads,
  nose leather, almond eyes under heavy brows) with the jaws open in a roar, framed by a ruff of mane
  locks that runs down into the neck feathers.
- Tablet: a clay tablet with rows of incised lines, lying on the crag under the left foot.
- No lightning; the wings are raised clear.

Base (rocky): the crag.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, rot_matrix
from detailed import panther
from detailed.canine import _n
from detailed.gynosphinx import feather_wing_ops
from detailed.magma_mephit import crust_fn
from detailed.mummy import Band
from detailed.undead import Tube

SCALE = 1.85
META = {"name": "Anzû", "diam": 50.0, "size": "L", "height": 34.0, "color": (96, 82, 64)}
TAGS = {"category": "monster", "race": "anzu", "creature_type": "monstrosity", "role": "storm bird",
        "weapons": ["bite", "talons"], "gear": ["tablet of destinies"], "armor": "none",
        "features": ["lion head", "eagle body", "wings", "mane", "talons", "fan tail"], "pose": "perched on a crag, wings raised, roaring"}
HEAD_TOP = None


def build(seed=1919):
    global HEAD_TOP
    _, H, R_top = base_dims(25.0)
    _, H50, R_top50 = base_dims(50.0)
    rf = config.r_feature
    lim = R_top50 / SCALE
    f = Field((-lim, -lim, H - 0.5), (lim, lim, H + 20.0), config.vox(0.06))
    CR = H + 4.6
    cn = crust_fn(seed, amp=0.15, crack=0.06, cell=0.7)
    for (x, y, z, r) in ((0.0, 0.6, 2.2, 3.6), (-2.2, 2.0, 1.2, 2.6), (2.6, 1.4, 1.0, 2.4), (0.4, -1.6, 3.4, 2.2), (-0.6, 2.6, 3.6, 1.8)):
        f.add(Displace(Ellipsoid(np.array([x, y, H + z]), (r, r * 0.85, r * 0.75)), cn, 0.2), k=0.4)
    # ---- body
    bc = np.array([0.0, 0.8, CR + 3.0])
    f.add(Ellipsoid(bc, (1.9, 2.0, 2.6), rot_matrix(-12, 0, 0)), k=0.0)
    f.add(Ellipsoid(bc + np.array([0, -1.0, 1.0]), (1.5, 1.2, 1.6)), k=0.6)  # deep chest
    # ---- lion head, roaring, with a ruff of mane
    hc = bc + np.array([0, -1.5, 3.4])
    hR = rot_matrix(6, 0, 0)
    hb, hd, _ears, info = panther.head_ops(hc, hR, s=0.85, jaw_open=34.0)
    f.apply_ops(hb)
    f.add(Cone(bc + np.array([0, -0.6, 1.6]), hc + np.array([0, 0.5, -0.4]), 1.35, 1.0), k=0.5)  # neck
    for op, p, k in hd + _ears:
        f.apply(p, op, k)
    for j in range(14):  # mane ruff round the face
        a = math.radians(-170 + 340 * j / 13)
        q = hc + hR @ np.array([math.cos(a) * 1.35, 0.5, math.sin(a) * 1.25])
        d = _n(hR @ np.array([math.cos(a) * 0.6, 1.0, math.sin(a) * 0.5 - 0.2]))
        f.add(Cone(q, q + d * 1.3, 0.42, rf(0.12)), k=0.2)
    # ---- scale-feather texture on the breast and belly
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.2
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    v = Zb * 3.4
    row = np.floor(v)
    u = Xb * 3.4 + 0.5 * (row % 2)
    sd = np.clip(np.sqrt((u - np.floor(u) - 0.5) ** 2 + (v - row - 0.3) ** 2), 0, 0.6)
    near = (np.abs(Xb) < 2.2) & (Zb > CR + 0.8) & (Zb < hc[2] - 1.2)
    f.d[band] = (f.d[band] + np.where(near, 0.06 * sd ** 2 * 2.5, 0.0)).astype(np.float32)
    # ---- talons gripping the crag, the left on the tablet
    tab = np.array([1.1, -1.4, CR + 0.15])
    Mt = rot_matrix(-8, 6, 18)
    f.add(Box(tab, np.array([1.05, 0.75, 0.22]), 0.12, Mt), k=0.05)
    if not config.FDM:
        for i in range(4):  # incised lines of the tablet
            f.sub(Box(tab + Mt @ np.array([0.0, -0.5 + 0.33 * i, 0.22]), np.array([0.8, 0.03, 0.06]), 0.0, Mt), k=0.02)
    for sx in (-1, 1):
        k0 = bc + np.array([sx * 0.8, -0.2, -2.0])
        ft = np.array([sx * 0.9, -0.6, CR + 0.3]) + (np.array([0.1, -0.5, 0.35]) if sx > 0 else 0)
        f.add(Cone(k0, ft, 0.42, 0.34), k=0.15)
        for a in (-30, 0, 30, 180):
            d = rot_matrix(0, 0, a) @ np.array([0, -1.0, 0])
            f.add(Tube([ft, ft + d * 0.7 + np.array([0, 0, -0.2]), ft + d * 0.9 + np.array([0, 0, -0.75])], [0.26, 0.22, 0.17]), k=0.04)
    # ---- wings raised high (thickened)
    for sx in (-1, 1):
        sh = bc + np.array([sx * 1.4, 0.2, 1.4])
        for op, p, k in feather_wing_ops(sx, sh):
            f.apply(Displace(p, lambda X, Y, Z: np.full(np.broadcast(X, Y, Z).shape, -0.12, np.float32), 0.14) if op == "add" else p, op, k)
    # ---- broad fan tail braced on the crag
    t0 = bc + np.array([0, 1.8, -1.4])
    for j in range(7):
        a = math.radians(-36 + 12 * j)
        d = _n(np.array([math.sin(a), math.cos(a), -0.9]))
        f.add(Band(t0 + d * 1.6, _n(np.cross(d, (1.0, 0, 0)) + np.array([0, 0, 0.3])), 1.7, 0.45, 0.16, side=d), k=0.05)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (lim - 0.2)).astype(np.float32)
    HEAD_TOP = float((hc[2] + 1.1 - H) * SCALE)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    m = m.translate((0, 0, -H)).scale((SCALE, SCALE, SCALE)).translate((0, 0, H50))
    base, _ = textured_base(50.0, "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP

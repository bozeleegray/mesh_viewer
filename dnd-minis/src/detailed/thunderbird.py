"""Thunderbird, Large, 50 mm base: the colossal storm-eagle of North American and Pacific Northwest
legend, whose wingbeats are thunder and whose eyes flash lightning. It perches on a jagged mountain crag
with its vast wings raised high and spread. Forked lightning bolts crackle from the wing-tips down to
the rocks, its hooked beak is open in a cry, and its broad fan tail is braced against the stone.

Built in the 25 mm frame and scaled x1.85 onto the 50 mm base (as the Cerberus and Black Shuck are):
- Body: a deep-chested eagle body with a scale-feather texture, a heavy hooked beak, a brow ridge
  over fierce eyes, and a short crest of swept-back feathers.
- Wings: two great feathered wings (`gynosphinx.feather_wing_ops`, thickened) raised high.
- Tail: a broad fan of feathers braced down against the crag.
- Talons: heavy hooked talons gripping the rock.
- Lightning: forked, zigzag bolts from each wing-tip to the ground, which also brace the wings.

Base (rocky): the jagged crag of stacked boulders it perches on.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.canine import _n
from detailed.gynosphinx import feather_wing_ops
from detailed.magma_mephit import crust_fn
from detailed.mummy import Band
from detailed.undead import Tube

SCALE = 1.85
META = {"name": "Thunderbird", "diam": 50.0, "size": "L", "height": 34.0, "color": (90, 76, 64)}
TAGS = {"category": "monster", "race": "thunderbird", "creature_type": "elemental", "role": "storm",
        "weapons": ["talons", "beak", "lightning"], "gear": [], "armor": "none",
        "features": ["giant eagle", "feathered wings", "lightning", "crag"], "pose": "perched on a crag, wings raised"}
HEAD_TOP = None


def build(seed=1907):
    global HEAD_TOP
    _, H, R_top = base_dims(25.0)
    R50, H50, R_top50 = base_dims(50.0)
    h = config.vox(0.06)
    rng = np.random.default_rng(seed)
    Z = lambda z: H + z  # noqa: E731
    lim = R_top50 / SCALE
    f = Field((-lim, -lim, H - 0.5), (lim, lim, Z(20.0)), h)
    CR = Z(4.6)  # crag top under the talons
    # ---- crag of stacked boulders (in the figure field so the talons and bolts fuse to it)
    cn = crust_fn(seed, amp=0.15, crack=0.06, cell=0.7)
    for (x, y, z, r) in ((0.0, 0.6, 2.2, 3.6), (-2.2, 2.0, 1.2, 2.6), (2.6, 1.4, 1.0, 2.4), (0.4, -1.6, 3.4, 2.2), (-0.6, 2.6, 3.6, 1.8)):
        f.add(Displace(Ellipsoid(np.array([x, y, H + z]), (r, r * 0.85, r * 0.75)), cn, 0.2), k=0.4)
    # ---- body
    bc = np.array([0.0, 0.8, CR + 3.0])
    f.add(Ellipsoid(bc, (1.9, 2.0, 2.6), rot_matrix(-12, 0, 0)), k=0.0)
    f.add(Ellipsoid(bc + np.array([0, -1.0, 1.0]), (1.5, 1.2, 1.6)), k=0.6)  # deep chest
    hc = bc + np.array([0, -1.6, 3.2])
    f.add(Ellipsoid(hc, (1.0, 1.25, 1.0)), k=0.6)
    f.add(Cone(hc + np.array([0, -0.9, 0.0]), hc + np.array([0, -1.9, -0.3]), 0.55, 0.36), k=0.2)  # beak
    f.add(Cone(hc + np.array([0, -1.9, -0.3]), hc + np.array([0, -2.15, -0.95]), 0.36, 0.18), k=0.1)  # hook
    f.add(Cone(hc + np.array([0, -0.9, -0.55]), hc + np.array([0, -1.7, -0.9]), 0.34, 0.2), k=0.1)  # lower mandible, open
    f.sub(Cone(hc + np.array([0, -0.9, -0.35]), hc + np.array([0, -1.9, -0.6]), 0.14, 0.1), k=0.05)
    for sx in (-1, 1):
        f.add(Sphere(hc + np.array([sx * 0.62, -0.7, 0.3]), 0.22), k=0.03)  # fierce eyes
        f.add(Ellipsoid(hc + np.array([sx * 0.55, -0.75, 0.55]), (0.36, 0.42, 0.14)), k=0.08)  # brow ridge
        for j in range(3):
            b = hc + np.array([sx * (0.2 + 0.25 * j), 0.8, 0.7 - 0.2 * j])
            f.add(Cone(b, b + np.array([sx * 0.3, 1.4, 0.3]), 0.24, 0.16), k=0.06)  # crest feathers
    # scale-feather texture
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.2
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    v = Zb * 3.4
    row = np.floor(v)
    u = Xb * 3.4 + 0.5 * (row % 2)
    sd = np.clip(np.sqrt((u - np.floor(u) - 0.5) ** 2 + (v - row - 0.3) ** 2), 0, 0.6)
    near = (np.abs(Xb) < 2.2) & (Zb > CR + 0.8)
    f.d[band] = (f.d[band] + np.where(near, 0.06 * sd ** 2 * 2.5, 0.0)).astype(np.float32)
    # talons gripping the crag
    for sx in (-1, 1):
        k0 = bc + np.array([sx * 0.8, -0.2, -2.0])
        ft = np.array([sx * 0.9, -0.6, CR + 0.3])
        f.add(Cone(k0, ft, 0.42, 0.34), k=0.15)
        for a in (-30, 0, 30, 180):
            d = rot_matrix(0, 0, a) @ np.array([0, -1.0, 0])
            f.add(Tube([ft, ft + d * 0.7 + np.array([0, 0, -0.2]), ft + d * 0.9 + np.array([0, 0, -0.75])], [0.26, 0.22, 0.17]), k=0.04)
    # wings raised high (thickened)
    tips = []
    for sx in (-1, 1):
        sh = bc + np.array([sx * 1.4, 0.2, 1.4])
        for op, p, k in feather_wing_ops(sx, sh):
            f.apply(Displace(p, lambda X, Y, Z: np.full(np.broadcast(X, Y, Z).shape, -0.12, np.float32), 0.14) if op == "add" else p, op, k)
        tips.append(sh + np.array([sx * 6.9, 0.2, 4.6]))
    # broad fan tail braced on the crag
    t0 = bc + np.array([0, 1.8, -1.4])
    for j in range(7):
        a = math.radians(-36 + 12 * j)
        d = _n(np.array([math.sin(a), math.cos(a), -0.9]))
        f.add(Band(t0 + d * 1.6, _n(np.cross(d, (1.0, 0, 0)) + np.array([0, 0, 0.3])), 1.7, 0.45, 0.16, side=d), k=0.05)
    # forked lightning from each wing-tip to the rocks
    for tip in tips:
        p = tip.copy()
        end = np.array([tip[0] * 0.85, tip[1] - 1.6, H + 0.4])
        f.add(Displace(Ellipsoid(end + np.array([0, 0, -0.2]), (1.3, 1.1, 0.9)), cn, 0.15), k=0.3)  # struck rock
        pts = [p]
        for i in range(1, 9):
            t = i / 9
            q = p + (end - p) * t + np.array([((-1) ** i) * 1.5, ((-1) ** (i // 2)) * 0.8, 0])
            pts.append(q)
        pts.append(end)
        f.add(Tube(pts, [0.34 - 0.012 * i for i in range(len(pts))]), k=0.02)
        br = pts[4]
        f.add(Tube([br, br + np.array([-np.sign(tip[0]) * 1.4, 0.6, -1.0]), br + np.array([-np.sign(tip[0]) * 1.8, 0.8, -2.4])], [0.2, 0.18, 0.16]), k=0.02)  # fork
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (lim - 0.2)).astype(np.float32)
    HEAD_TOP = float((hc[2] + 1.0 - H) * SCALE)
    f.d = np.nan_to_num(f.d, nan=1.0).astype(np.float32)
    f.d[f.d == 0] = 1e-4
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

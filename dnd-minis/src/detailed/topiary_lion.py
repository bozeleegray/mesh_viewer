"""Topiary Lion, Large, 50 mm base: a garden hedge clipped into the shape of a lion and woken by some
old enchantment. It stalks off its flagstone path with its head lowered into a clipped mane and its
jaws open, one forepaw lifted. Its whole body is a dense mass of leaf clumps, and a pair of dropped
gardener's shears lies on the flagstones beside it.

Built on the Lion (`lion.py`: the Panther body scaled 1.9x, heavy layered mane, long tail, snarling
head). The sleek coat noise is swapped for a deep, lumpy leaf-clump texture of two layered noise
octaves (resin adds fine leaf crinkle), so the whole lion reads as clipped hedge. The rocky ledge is
replaced by a flagstone garden path, plus a stone urn of trailing ivy, the dropped shears, and a
scatter of clipped twigs.

Construct (animated plant; no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed import lion
from detailed.folk import Torus
from detailed.undead import Tube

META = {"name": "Topiary Lion", "diam": 50.0, "size": "L", "height": 22.0, "color": (78, 112, 60)}
TAGS = {"category": "monster", "race": "topiary lion", "creature_type": "plant", "role": "guardian",
        "weapons": ["bite", "claws"], "gear": ["shears", "urn"], "armor": "none",
        "features": ["leafy hedge body", "clipped mane", "garden"], "pose": "stalking, paw raised"}


class _Leafy:
    """Stands in for lion.Noise3: the first (fine coat) noise becomes deep leaf clumps."""

    def __init__(self, freq, seed):
        self.coat = freq == 1.6             # the lion's coat; its mane noises (1.3, 0.8, 2.2) stay plain
        self.n = Noise3(freq, seed)
        if self.coat:
            self.big = Noise3(0.32, seed + 11)
            self.mid = Noise3(0.7, seed + 12)

    def __call__(self, X, Y, Z):
        if not self.coat:
            return self.n(X, Y, Z)
        amp = config.fdm_pick(0.035, 0.05)
        clumps = 0.17 * self.big(X, Y, Z) + 0.08 * self.mid(X, Y, Z) - 0.03 * np.abs(self.n(X, Y, Z))
        return clumps / amp


def build(seed=4747):
    tb = lion.textured_base
    rf = config.r_feature

    def garden_base(D, kind, seed=0):
        from detailkit.bases import base_dims
        R, H, R_top = base_dims(D)
        ops = []
        # stone urn of trailing ivy
        uc = np.array([-16.0, 11.0, H])
        ops.append(("add", Box(uc + np.array([0, 0, 0.6]), np.array([2.0, 2.0, 0.6]), 0.2), 0.1))  # plinth
        ops.append(("add", Cone(uc + np.array([0, 0, 1.2]), uc + np.array([0, 0, 2.6]), 0.9, 0.7), 0.3))  # stem
        ops.append(("add", Ellipsoid(uc + np.array([0, 0, 4.2]), (2.6, 2.6, 1.9)), 0.4))  # bowl
        ops.append(("sub", Ellipsoid(uc + np.array([0, 0, 5.6]), (2.1, 2.1, 1.2)), 0.2))
        ops.append(("add", Torus(uc + np.array([0, 0, 5.6]), (0, 0, 1.0), 2.4, 0.4), 0.1))  # lip
        nz = Noise3(0.5, seed + 3)
        ops.append(("add", Displace(Ellipsoid(uc + np.array([0, 0, 5.4]), (2.1, 2.1, 1.0)), lambda X, Y, Z: 0.25 * nz(X, Y, Z), 0.3), 0.2))  # ivy mound
        for j in range(5):  # trailing ivy
            a = 2 * math.pi * j / 5 + 0.3
            p0 = uc + np.array([math.cos(a) * 2.3, math.sin(a) * 2.3, 5.4])
            pts = [p0, p0 + np.array([math.cos(a) * 0.8, math.sin(a) * 0.8, -1.4]), p0 + np.array([math.cos(a) * 0.9, math.sin(a) * 0.9, -3.4])]
            ops.append(("add", Tube(pts, [rf(0.35)] * 3), 0.05))
            for t in (0.4, 0.8):
                q = pts[0] + (pts[2] - pts[0]) * t + np.array([math.cos(a) * 0.4, math.sin(a) * 0.4, 0])
                ops.append(("add", Ellipsoid(q, (0.45, 0.45, 0.3)), 0.05))  # leaves
        # dropped shears: two blades crossed at a pivot, with looped handles
        sc = np.array([12.0, -13.0, H + 0.4])
        for sg in (-1, 1):
            M = rot_matrix(0, 0, 30 + sg * 14)
            ops.append(("add", Box(sc + M @ np.array([0, -2.6, 0]), np.array([0.45, 2.6, 0.3]), 0.1, M), 0.05))  # blade
            ops.append(("add", Cone(sc, sc + M @ np.array([0, 2.6, 0]), 0.35, 0.3), 0.05))  # handle
            ops.append(("add", Torus(sc + M @ np.array([0, 3.3, 0]), (0, 0, 1.0), 0.75, 0.3), 0.05))  # loop
        ops.append(("add", Sphere(sc + np.array([0, 0, 0.2]), 0.45), 0.05))  # pivot
        # clipped twigs and leaf clumps scattered
        rng = np.random.default_rng(seed)
        for _ in range(10):
            a, r = rng.uniform(0, 2 * math.pi), rng.uniform(10, 20)
            p = np.array([math.cos(a) * r, math.sin(a) * r, H + 0.2])
            if math.hypot(p[0] + 16, p[1] - 11) < 4 or math.hypot(p[0] - 12, p[1] + 13) < 5:
                continue
            d = np.array([math.cos(a + 1.3), math.sin(a + 1.3), 0])
            ops.append(("add", Cone(p - d * 0.9, p + d * 0.9, rf(0.26), rf(0.22)), 0.05))
            ops.append(("add", Ellipsoid(p + d * 0.9, (0.5, 0.45, 0.3)), 0.05))
        gf = field_from_ops(ops, config.vox(0.11), pad=0.6)
        gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
        Xg, Yg, _ = gf.grid()
        gf.d = np.maximum(gf.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
        b, info = tb(D, "flagstone", seed=seed)
        return b + gf.to_manifold(), info

    orig = (lion.Noise3, lion.textured_base, dict(lion.META))
    try:
        lion.Noise3 = _Leafy
        lion.textured_base = garden_base
        lion.META.update(META)
        m = lion.build(seed)
    finally:
        lion.Noise3, lion.textured_base = orig[:2]
        lion.META.clear()
        lion.META.update(orig[2])
    return m


def measure_height(m):
    """Top of the shoulders above the base top."""
    return lion.TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/topiary_lion.py",
#  "items": [
#   {"id": "detail:topiary_lion", "name": "Topiary Lion", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/topiary_lion.jpg", "hp_note": "Construct", "engraved": "Construct",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "environment": ["urban"],
#     "features": ["clipped mane", "garden", "leafy hedge body"],
#     "gear": ["shears", "urn"],
#     "pose": ["stalking, paw raised"],
#     "race": ["topiary lion"],
#     "role": ["guardian"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///

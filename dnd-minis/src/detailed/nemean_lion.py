"""Nemean Lion, Large, 50 mm base: the invulnerable lion of Greek myth whose golden hide no weapon could
pierce, slain by Heracles in its two-mouthed cave. It stalks out of its cave mouth among the bent and
broken weapons of the heroes who failed. Its head is lowered into a heavy mane and its jaws are open,
with one forepaw raised.

Built on the Lion (`lion.py`: the Panther body scaled 1.9x, heavy layered mane, long tufted tail and a
stalking pose with a forepaw raised). The sleek coat noise is swapped for an armoured hide of
overlapping, rounded, plate-like scales (offset rows carved into the coat, larger over the back and
flanks) so it reads as the impenetrable pelt. The rocky ledge base is swapped for:
- a cave mouth (a rough arch of piled boulders) behind it;
- broken and bent weapons scattered round its paws: a spear snapped in two, a sword bent double, a
  shattered round shield and arrows with blunted tips.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed import lion
from detailed.folk import Torus
from detailed.magma_mephit import crust_fn

META = {"name": "Nemean Lion", "diam": 50.0, "size": "L", "height": 22.0, "color": (196, 160, 70)}
TAGS = {"category": "monster", "race": "nemean lion", "creature_type": "monstrosity", "role": "predator",
        "weapons": ["bite", "claws"], "gear": ["broken weapons"], "armor": "none",
        "features": ["armoured hide", "mane", "snarl", "cave", "broken weapons"], "pose": "stalking, paw raised"}


class _Plated:
    """Stands in for lion.Noise3: the coat noise becomes overlapping plate scales."""

    def __init__(self, freq, seed):
        self.coat = freq == 1.6             # the lion's coat; its mane noises (1.3, 0.8, 2.2) stay plain
        self.n = Noise3(freq, seed)

    def __call__(self, X, Y, Z):
        v = self.n(X, Y, Z)
        if not self.coat:
            return v
        amp = config.fdm_pick(0.035, 0.05)
        sc = 1.0 / 0.75
        vv = Z * sc
        row = np.floor(vv)
        u = (Y + np.abs(X) * 0.4) * sc + 0.5 * (row % 2)
        fu, fv = u - np.floor(u) - 0.5, vv - row - 0.25
        sd = np.clip(np.sqrt(fu ** 2 + (fv * 1.2) ** 2), 0, 0.6)
        return v + (0.09 * sd ** 2 * 2.5) / amp


def build(seed=1212):
    tb = lion.textured_base
    rf = config.r_feature

    def cave_base(D, kind, seed=0):
        from detailkit.bases import base_dims
        R, H, R_top = base_dims(D)
        rng = np.random.default_rng(seed + 2)
        cn = crust_fn(seed, amp=0.35, crack=0.12, cell=1.6)
        ops = []
        for t in np.linspace(0, math.pi, 11):  # arch of piled boulders behind
            c = np.array([math.cos(t) * 15.0, 15.5 - abs(math.cos(t)) * 2.0, H + math.sin(t) * 15.0])
            r = 3.4 + rng.uniform(-0.4, 0.6)
            ops.append(("add", Displace(Ellipsoid(c, (r, r * 0.9, r * 0.85)), cn, 0.4), 0.8))
        for sx in (-1, 1):
            ops.append(("add", Displace(Ellipsoid(np.array([sx * 16.0, 13.0, H + 2.0]), (4.4, 4.0, 4.0)), cn, 0.4), 0.8))  # feet of the arch
        # snapped spear
        a = np.array([-13.0, -8.0, H + 0.45])
        ops.append(("add", Cone(a, a + np.array([6.0, -2.0, 0]), 0.36, 0.34), 0.03))
        ops.append(("add", Cone(a + np.array([7.0, -1.0, 0]), a + np.array([11.0, 1.0, 0.6]), 0.34, 0.32), 0.03))
        tip = a + np.array([11.0, 1.0, 0.6])
        ops.append(("add", Cone(tip, tip + np.array([1.4, 0.7, 0.6]), 0.6, rf(0.3)), 0.03))  # bent leaf head
        # sword bent double
        sb = np.array([10.0, -14.0, H + 0.35])
        ops.append(("add", Box(sb + np.array([2.0, 0, 0]), np.array([2.0, 0.45, 0.22]), 0.08), 0.03))
        ops.append(("add", Box(sb + np.array([2.6, 1.2, 0.5]), np.array([1.8, 0.45, 0.22]), 0.08, rot_matrix(0, 10, 20)), 0.08))
        ops.append(("add", Box(sb + np.array([-0.2, 0, 0.2]), np.array([0.25, 1.2, 0.3]), 0.05), 0.03))  # guard
        ops.append(("add", Cone(sb + np.array([-0.3, 0, 0.2]), sb + np.array([-2.0, 0, 0.2]), 0.35, 0.35), 0.03))  # grip
        ops.append(("add", Sphere(sb + np.array([-2.2, 0, 0.2]), 0.55), 0.03))
        # shattered round shield
        sh = np.array([-16.0, 2.0, H + 0.6])
        ops.append(("add", Ellipsoid(sh, (3.2, 3.2, 0.6)), 0.0))
        ops.append(("sub", Box(sh + np.array([2.0, 1.6, 0]), np.array([1.6, 1.0, 1.0]), 0.0, rot_matrix(0, 0, 35)), 0.05))  # broken out
        ops.append(("add", Torus(sh + np.array([0, 0, 0.35]), (0, 0, 1.0), 2.9, 0.3), 0.05))
        ops.append(("add", Sphere(sh + np.array([0, 0, 0.5]), 0.8), 0.1))  # boss
        for j in range(5):  # blunted arrows
            p = np.array([rng.uniform(-6, 8), rng.uniform(-18, -12), H + 0.3])
            d = np.array([math.cos(j * 1.3), math.sin(j * 1.3), 0])
            ops.append(("add", Cone(p, p + d * 3.0, rf(0.24), rf(0.24)), 0.02))
            ops.append(("add", Sphere(p + d * 3.1, 0.35), 0.02))
        gf = field_from_ops(ops, config.vox(0.11), pad=0.6)
        gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
        Xg, Yg, _ = gf.grid()
        gf.d = np.maximum(gf.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
        b, info = tb(D, "rocky", seed=seed)
        return b + gf.to_manifold(), info

    orig = (lion.Noise3, lion.textured_base, dict(lion.META))
    try:
        lion.Noise3 = _Plated
        lion.textured_base = cave_base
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

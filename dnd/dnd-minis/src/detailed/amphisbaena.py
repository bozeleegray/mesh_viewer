"""Amphisbaena, Medium, 25 mm base: the two-headed serpent of Greek myth, with a head at each end of
its body, coiled over a sun-baked ruin and rearing both ends at once, one head striking forward with
fangs bared and the other raised to the side and hissing.

Body: one tube along a spline (`undead.Tube`) of even girth, thinning only into both necks, with belly
scutes as raised bands and a dorsal row of diamond scales (flattened discs). Heads: the Giant Snake's
viper head (`giant_snake.head_ops`: a spade-shaped skull with brow plates, eyes, canthal ridges, hinged
jaws and erect fangs), one at each end, one gaping wide and one half open.

Base (rocky): a desert ruin: a fallen column drum, a broken step and sand ripples.

Mythological creature (no SRD statistics).

Conventions: millimetres, Z up, the forward head faces -Y, x > 0 is the left side seen from the front.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.giant_snake import head_ops
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube, spline

META = {"name": "Amphisbaena", "diam": 25.0, "size": "M", "height": 12.0, "color": (150, 132, 88)}
TAGS = {"category": "monster", "race": "amphisbaena", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bites", "venom"], "gear": [], "armor": "none",
        "features": ["two heads", "serpent body", "fangs", "scales"], "pose": "coiled, both heads rearing"}
HEAD_TOP = None


def build(seed=331):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.075)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    stone = crust_fn(seed, amp=0.14, crack=0.06, cell=1.3)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 15.0), h)
    # the fallen column drum it coils over
    dc = np.array([0.6, 1.8, H + 1.9])
    dd = _n(np.array([1.0, 0.3, 0.0]))
    f.add(Displace(Cone(dc - dd * 3.2, dc + dd * 3.2, 1.9, 1.9), stone, 0.2), k=0.0)
    for t in (-2.6, 2.6):
        f.add(Torus(dc + dd * t, dd, 1.95, rf(0.36)), k=0.05)  # carved bands
    # body: neck A (forward head) -> coil over the drum -> neck B (side head)
    ctrl = [np.array([-0.6, -5.8, H + 7.8]), np.array([-0.8, -3.6, H + 4.2]), np.array([-2.6, -1.4, H + 1.0]),
            np.array([-5.4, 2.0, H + 1.0]), np.array([-2.2, 5.6, H + 3.2]), np.array([3.0, 4.2, H + 4.4]),
            np.array([5.8, 0.4, H + 1.0]), np.array([4.6, -3.4, H + 1.0]), np.array([6.4, -5.4, H + 4.6]),
            np.array([7.6, -4.8, H + 8.0])]
    Q = spline(ctrl, 8)
    n = len(Q)
    rr = [0.75 + 0.55 * math.sin(math.pi * min(1.0, i / (n - 1) * 1.0)) ** 0.5 for i in range(n)]
    f.add(Tube(Q, rr), k=0.0)
    for i in range(3, n - 3, 2):
        d = _n(Q[i + 1] - Q[i - 1])
        up = _n(np.array([0, 0, 1.0]) - d * d[2]) if abs(d[2]) < 0.9 else _n(np.array([0, 1.0, 0]) - d * d[1])
        f.add(Torus(Q[i] - up * rr[i] * 0.3, d, rr[i] * 0.88, rf(0.22)), k=0.05)  # belly scutes
        q = Q[i] + up * rr[i] * 0.97
        f.add(_FlatEllipse(q, d, np.cross(up, d), up, rr[i] * 0.55, rr[i] * 0.4, config.fdm_pick(0.18, 0.26)), k=0.03)  # dorsal diamonds
    # heads at both ends
    for end, nb, gape, look in ((Q[0], Q[3], 70.0, np.array([0.0, -1.0, -0.2])), (Q[-1], Q[-4], 40.0, np.array([0.8, -0.4, 0.1]))):
        fwd = _n(look)
        up = _n(np.array([0, 0, 1.0]) - fwd * fwd[2])
        side = np.cross(up, fwd)
        c = end + _n(end - nb) * 0.3
        hb, hd, _info = head_ops(c, fwd, up, side, gape)
        for op, p, k in hb:
            f.apply(p, op, k)
        for op, p, k in hd:
            f.apply(p, op, k)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(max(Q[0][2], Q[-1][2]) + 1.0 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # broken step, sand ripples
    gops = []
    sp = np.array([-6.6, 6.4, H + 0.7])
    gops.append(("add", Displace(Box(sp, np.array([2.6, 1.4, 0.7]), 0.2, rot_matrix(0, 0, 30)), stone, 0.2), 0.1))
    gops.append(("sub", Box(sp + np.array([2.0, 0.8, 0.4]), np.array([1.2, 1.2, 1.0]), 0.0, rot_matrix(0, 0, 70)), 0.05))
    for j in range(4):
        gops.append(("add", Ellipsoid((-1.0, -9.0 + 2.4 * j, H - 0.12), (7.0, 0.5, 0.28), rot_matrix(0, 0, -12)), 0.3))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the higher head above the base top."""
    return HEAD_TOP

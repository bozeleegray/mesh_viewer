"""Swarm of Bats, Medium, 25 mm base: a shrieking spiral of bats boiling up round a cave stalagmite,
wings beating at every angle as the swarm wheels upward.

The stalagmite (a tapering, ridged column of dripstone) is the support: the bats circle it in a rising
helix, banked so each one's inner wing tip grips or brushes the stone or a neighbour, which keeps the
swarm one printable piece. Each bat: a furry body and head with two pointed ears and a snub snout, and a
pair of wings, each an arm bone to the wrist with a thumb claw and three finger bones fanning back, and
a membrane of triangle slabs (`membrane.Slab`) between them, its trailing edge scalloped between the
finger tips, at its own beat angle (some up, some down).

Base (rocky): the stalagmite foot, a guano mound, a small skull and pebbles.

Engraved HP 22 (SRD 5.1 Swarm of Bats).

Conventions: millimetres, Z up, x > 0 is the left side seen from the front (-Y).
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.magma_mephit import crust_fn
from detailed.membrane import Slab
from detailed.parts import skull_ops

META = {"name": "Swarm of Bats", "diam": 25.0, "size": "M", "height": 22.0, "color": (92, 84, 80)}
TAGS = {"category": "monster", "race": "bat", "creature_type": "swarm", "role": "swarm",
        "weapons": ["bites"], "gear": [], "armor": "none",
        "features": ["swarm", "wings", "stalagmite"], "pose": "spiralling upward"}
TOP = None


def _bat(ops, c, fwd, up, span, beat, rf):
    """One bat at c heading along fwd; `beat` (deg) lifts (+) or drops (-) both wings. Wing: an arm bone
    to the wrist, three finger bones fanning back from it, and a membrane of triangle slabs between them
    with the trailing edge scalloped in between the finger tips."""
    fwd = _n(fwd)
    up = _n(up - fwd * (up @ fwd))
    sd = np.cross(fwd, up)
    M = np.stack([sd, fwd, up], 1)
    ops.append(("add", Ellipsoid(c, (0.9, 1.4, 0.85), M), 0.0))  # body
    hc = c + fwd * 1.5 + up * 0.15
    ops.append(("add", Sphere(hc, 0.78), 0.15))  # head
    ops.append(("add", Cone(hc, hc + fwd * 0.8 - up * 0.05, 0.45, rf(0.26)), 0.08))  # snout
    t = config.fdm_pick(0.6, 0.8)
    for sx in (-1, 1):
        ops.append(("add", Cone(hc + sd * sx * 0.35 + up * 0.35, hc + sd * sx * 0.7 + up * 1.4 - fwd * 0.1, 0.38, rf(0.24)), 0.06))  # ears
        b = math.radians(beat)
        wd = _n(sd * sx * math.cos(b) + up * math.sin(b))  # wing direction
        sh = c + sd * sx * 0.55 + fwd * 0.45 + up * 0.2
        wr = sh + wd * span * 0.45 + fwd * 0.5
        tips = [wr + wd * span * 0.55 + fwd * 0.2, wr + wd * span * 0.4 - fwd * 1.3, wr + wd * span * 0.12 - fwd * 2.1]
        hip = c - fwd * 1.2 + sd * sx * 0.45
        ops.append(("add", Cone(sh, wr, rf(0.32), rf(0.28)), 0.06))  # arm bone
        ops.append(("add", Cone(wr, wr + fwd * 0.55 + wd * 0.2, rf(0.26), rf(0.2)), 0.03))  # thumb claw
        for tp in tips:
            ops.append(("add", Cone(wr, tp, rf(0.28), rf(0.22)), 0.04))  # finger bones
        edge = [tips[0]]
        for p0, p1 in zip(tips + [hip], tips[1:] + [hip]):
            if p1 is hip and p0 is hip:
                break
            mid = (p0 + p1) / 2
            edge += [mid + (wr - mid) * 0.3, p1]
        ops.append(("add", Slab(sh, wr, tips[0], t), 0.05))
        for p0, p1 in zip(edge[:-1], edge[1:]):
            ops.append(("add", Slab(wr if p1 is not hip else sh, p0, p1, t), 0.05))
        ops.append(("add", Slab(sh, wr, hip, t), 0.05))


def build(seed=3121):
    global TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.075)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    rock = crust_fn(seed, amp=0.2, crack=0.06, cell=1.0)
    ops = []
    # stalagmite: a tapering, ridged dripstone column, a little bent
    pts = [np.array([0.3 * math.sin(t * 2.0), 0.3 * math.cos(t * 1.4), H + 19.0 * t]) for t in np.linspace(0, 1, 12)]
    for i in range(11):
        r0 = 2.6 - 1.9 * (i / 11) ** 0.8
        r1 = 2.6 - 1.9 * ((i + 1) / 11) ** 0.8
        ops.append(("add", Displace(Cone(pts[i], pts[i + 1], r0, r1), rock, 0.25), 0.3))
    ops.append(("add", Displace(Ellipsoid((0, 0, H + 0.4), (4.4, 4.0, 1.4)), rock, 0.25), 1.0))  # foot
    # the swarm: a rising helix of banked bats
    n = 6
    for j in range(n):
        t = j / (n - 1)
        a = 2 * math.pi * 1.35 * t + 0.4
        z = H + 5.5 + 12.0 * t
        rad = 4.2 + 0.4 * math.sin(j * 1.7)
        radial = np.array([math.cos(a), math.sin(a), 0.0])
        tang = np.array([-math.sin(a), math.cos(a), 0.0])
        c = np.array([0, 0, 0]) + radial * rad + np.array([0, 0, z])
        fwd = tang + np.array([0, 0, 0.2]) + radial * rng.uniform(-0.2, 0.2)
        up = np.array([0, 0, 1.0]) - radial * 0.3  # banked into the turn: one wing toward the stone
        span = rng.uniform(4.8, 5.4)
        beat = rng.uniform(28, 48)
        _bat(ops, c, fwd, up, span, beat, rf)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 24.0), h)
    f.apply_ops(ops)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("swarm pieces:", len(parts), sorted(round(p.volume(), 1) for p in parts)[-6:])
        m_fig = max(parts, key=lambda q: q.volume())
    TOP = float(m_fig.bounding_box()[5] - H)
    gops = [("add", Displace(Ellipsoid((-6.4, 5.2, H + 0.3), (2.4, 2.0, 0.9)), rock, 0.2), 0.3)]  # guano mound
    gops += skull_ops(np.array([6.6, -6.0, H + 0.9]), yaw=40.0, pitch=-10.0, scale=0.6)
    for c, r in (((-7.6, -4.8), 0.7), ((7.8, 4.6), 0.6), ((-2.4, -9.6), 0.5), ((3.0, 9.0), 0.55)):
        gops.append(("add", Displace(Ellipsoid((c[0], c[1], H + 0.15), (r * 1.2, r, r * 0.7)), rock, 0.1), 0.15))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the swarm above the base top."""
    return TOP

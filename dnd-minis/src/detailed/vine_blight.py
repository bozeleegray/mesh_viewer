"""Vine Blight, Medium, 25 mm base: a hunched, shambling mass of knotted creepers dragging itself over
the tumbled stones of an overgrown ruin, two long whip-vines lashing forward from its shoulders like
arms, a hollow, leaf-fringed hood of vines with two glinting seed-eyes for a face.

Body: a slumped, stooped core (overlapping noise-displaced ellipsoids) wound all over with creepers.
Each creeper is a tapering tube spiralling round the core at its own phase and pitch, so the mass reads
as tangled growth rather than one lump. Arms: two long whip-vines from the shoulders, each a bundle of
three twisted strands that taper to a curling tip, with tendrils and leaves along it. Head: a hood of
looping vines with a dark hollow inside, two seed-eyes and a fringe of leaves. Legs: a skirt of trailing
root-vines that splay over the ground. Leaves: small pointed ovals scattered over the mass.

Base (rocky): tumbled ruin stones and a broken column drum, with creepers snaking across them.

Engraved HP 26 (SRD 5.1 Vine Blight).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.magma_mephit import crust_fn

META = {"name": "Vine Blight", "diam": 25.0, "size": "M", "height": 22.0, "color": (86, 108, 62)}
TAGS = {"category": "monster", "race": "vine blight", "creature_type": "plant", "role": "ambusher",
        "weapons": ["constricting vines"], "gear": [], "armor": "none",
        "features": ["vines", "leaves", "whip arms", "hollow hood", "seed eyes"], "pose": "shambling, vines lashing"}
HEAD_TOP = None


def _bez(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


def _tube(ops, pts, r0, r1, k=0.12):
    n = len(pts) - 1
    for i in range(n):
        ops.append(("add", Cone(pts[i], pts[i + 1], r0 + (r1 - r0) * i / n, r0 + (r1 - r0) * (i + 1) / n), k))


def _leaf(ops, c, nrm, ax, size):
    nrm, ax = _n(nrm), _n(ax)
    sd = _n(np.cross(nrm, ax))
    ax = np.cross(sd, nrm)
    M = np.stack([sd, ax, nrm], 1)
    t = config.fdm_pick(0.36, 0.5)
    ops.append(("add", Ellipsoid(c + ax * size * 0.8, np.array([size * 0.55, size, t]), M), 0.06))
    ops.append(("add", Cone(c, c + ax * size * 1.8, t * 0.9, config.r_feature(0.2)), 0.04))  # midrib and tip


def build(seed=1597):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.09)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    lumpy = crust_fn(seed, amp=0.2, crack=0.0, cell=1.2)
    # ---- stooped core: hips low, a hunched back, the hood thrust forward
    spine = [np.array([0.0, 1.6, H + 4.0]), np.array([0.0, 1.2, H + 9.0]), np.array([0.0, -0.4, H + 13.6]),
             np.array([0.0, -2.6, H + 16.6])]
    radii = [3.4, 3.6, 3.2, 2.6]
    ops = []
    for c, r in zip(spine, radii):
        ops.append(("add", Displace(Ellipsoid(c, (r * 1.05, r * 0.95, r * 1.0)), lumpy, 0.3), 1.4))
    hood = np.array([0.0, -4.4, H + 18.4])
    ops.append(("add", Displace(Ellipsoid(hood, (2.4, 2.3, 2.3)), lumpy, 0.3), 1.0))
    # ---- creepers spiralling round the core
    for j in range(16):
        ph = rng.uniform(0, 2 * math.pi)
        pitch = rng.uniform(1.6, 2.6) * (1 if j % 2 else -1)
        z0, z1 = rng.uniform(0.0, 0.3), rng.uniform(0.7, 1.0)
        pts = []
        for i in range(22):
            t = z0 + (z1 - z0) * i / 21
            seg = min(int(t * 3), 2)
            u = t * 3 - seg
            c = spine[seg] + (spine[seg + 1] - spine[seg]) * u
            r = (radii[seg] + (radii[seg + 1] - radii[seg]) * u) * 1.12
            a = ph + pitch * t * 2 * math.pi
            pts.append(c + np.array([math.cos(a) * r, math.sin(a) * r * 0.92, 0.0]))
        _tube(ops, pts, 0.62, 0.46, k=0.1)
    # ---- skirt of trailing root-vines splaying over the ground
    for j in range(11):
        a = 2 * math.pi * j / 11 + rng.uniform(-0.2, 0.2)
        d = np.array([math.cos(a), math.sin(a), 0.0])
        c4 = [spine[0] + d * 2.6 + np.array([0, 0, -1.0]), spine[0] + d * 4.0 + np.array([0, 0, -2.6]),
              np.array([0, 0, H + 0.4]) + spine[0] * np.array([1, 1, 0]) + d * rng.uniform(6.0, 8.0),
              np.array([0, 0, H + 0.3]) + spine[0] * np.array([1, 1, 0]) + d * rng.uniform(8.0, 10.0) + np.array([-d[1], d[0], 0]) * 1.2]
        _tube(ops, [_bez(c4, t) for t in np.linspace(0, 1, 9)], 0.8, 0.42, k=0.2)
    # ---- whip-vine arms lashing forward from the shoulders
    det = []
    for sx in (-1, 1):
        sh = spine[2] + np.array([sx * 2.8, -0.6, 0.6])
        c4 = [sh, sh + np.array([sx * 3.0, -2.0, 1.4]), sh + np.array([sx * 3.6, -6.4, -0.4]),
              sh + np.array([sx * (1.6 if sx > 0 else 2.6), -8.8, -3.6 if sx > 0 else 2.0])]
        path = [_bez(c4, t) for t in np.linspace(0, 1, 16)]
        tng = [_n(path[min(i + 1, 15)] - path[max(i - 1, 0)]) for i in range(16)]
        for k_ in range(3):  # three twisted strands
            ph = 2 * math.pi * k_ / 3
            pts = []
            for i, (p, tt) in enumerate(zip(path, tng)):
                nrm = _n(np.cross(tt, (0, 0, 1.0)))
                bn = np.cross(tt, nrm)
                a = ph + i * 0.7
                rr = 0.55 * (1 - i / 18)
                pts.append(p + (nrm * math.cos(a) + bn * math.sin(a)) * rr)
            _tube(ops, pts, 0.6, 0.4, k=0.1)
        tip = path[-1]
        tc = [tip, tip + tng[-1] * 1.2, tip + tng[-1] * 1.4 + np.array([0, 0, 1.2]), tip + tng[-1] * 0.4 + np.array([sx * 0.4, 0, 1.4])]
        _tube(ops, [_bez(tc, t) for t in np.linspace(0, 1, 7)], 0.42, 0.38, k=0.08)  # curling tip
        for i in (4, 8, 12):  # leaves and tendrils along the whip
            p, tt = path[i], tng[i]
            nrm = _n(np.cross(tt, (0, 0, 1.0)))
            _leaf(det, p + nrm * 0.6 * (1 if i % 8 else -1), np.array([0, 0, 1.0]) + nrm * 0.3, nrm * (1 if i % 8 else -1) + tt * 0.5, 0.9)
    # ---- hood: looping vines round a dark hollow, seed eyes, a leaf fringe
    for j in range(7):
        a = math.pi * (0.1 + 0.8 * j / 6)
        c4 = [hood + np.array([2.2 * math.cos(a), 0.6, 1.4 * math.sin(a) - 0.4]),
              hood + np.array([2.6 * math.cos(a), -1.6, 2.2 * math.sin(a)]),
              hood + np.array([2.0 * math.cos(a), -2.8, 1.8 * math.sin(a) - 0.6]),
              hood + np.array([1.4 * math.cos(a), -2.4, 0.9 * math.sin(a) - 1.6])]
        _tube(ops, [_bez(c4, t) for t in np.linspace(0, 1, 8)], 0.55, 0.45, k=0.15)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 24.0), h)
    f.apply_ops(ops)
    f.sub(Ellipsoid(hood + np.array([0, -2.1, -0.4]), (1.6, 1.4, 1.5)), k=0.3)  # the dark hollow
    for sx in (-1, 1):
        f.add(Sphere(hood + np.array([sx * 0.6, -1.0, 0.35]), rf(0.36)), k=0.05)  # seed eyes, deep in the hollow
    for op, q, k in det:
        f.apply(q, op, k)
    lops = []
    for _ in range(18):  # leaves scattered over the mass
        a = rng.uniform(0, 2 * math.pi)
        z = rng.uniform(H + 5.0, H + 19.0)
        o = np.array([0.0, -1.0, z])
        d = np.array([math.cos(a), math.sin(a), rng.uniform(-0.2, 0.3)])
        tp = f.surface_point(o, d, t_max=7.0)
        if tp is None:
            continue
        _leaf(lops, tp - d * 0.1, d + np.array([0, 0, 0.5]), np.array([0, 0, -1.0]) + d * 0.6, rng.uniform(0.8, 1.1))
    for op, q, k in lops:
        f.apply(q, op, k)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hood + np.array([0, 0.5, 0]), (0, 0, 1), t_max=5.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(hood[2] + 2.3 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- tumbled ruin stones, a broken column drum, creepers across them
    rock = crust_fn(seed + 4, amp=0.15, crack=0.06, cell=1.4)
    gops = []
    for c, e, a in (((-7.4, 5.4), (2.0, 1.4, 1.0), 25), ((7.6, 6.4), (1.6, 1.2, 0.9), -30), ((-6.0, -8.4), (1.4, 1.0, 0.7), 60)):
        gops.append(("add", Displace(Box(np.array([c[0], c[1], H + e[2] * 0.8]), np.array(e), 0.3, rot_matrix(0, 6, a)), rock, 0.3), 0.2))
    dc = np.array([7.4, -6.6, H + 1.0])
    gops.append(("add", Displace(Cone(dc - np.array([1.6, -0.6, 0]), dc + np.array([1.6, -0.6, 0]), 1.6, 1.6), rock, 0.3), 0.2))  # column drum
    for c in ((-9.5, 1.0), (2.0, 9.6), (9.6, 1.4)):
        q0 = np.array([c[0], c[1], H + 0.3])
        q1 = q0 * np.array([0.55, 0.55, 1.0])
        gops.append(("add", Cone(q0, q1, 0.42, 0.4), 0.15))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the hood above the base top (whip-vines excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/vine_blight.py",
#  "items": [
#   {"id": "detail:vine_blight", "name": "Vine Blight", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/vine_blight.jpg", "hp": 26, "armor_class": 12, "challenge": 0.5, "stat_block": "Vine Blight (Monster Manual 2014)", "engraved": "HP 26",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest", "ruins"],
#     "features": ["hollow hood", "leaves", "seed eyes", "vines", "whip arms"],
#     "pose": ["shambling, vines lashing"],
#     "race": ["vine blight"],
#     "role": ["ambusher"],
#     "weapons": ["constricting vines"]}}
#  ]}
# ///

"""Gray Ooze, Medium, 25 mm base: a low, slick sheet of stone-gray slime oozing up out of a split in the
cobbles, so like wet rock that only its movement gives it away, rearing one thick pseudopod to strike.
A corroded breastplate and a rust-eaten sword lie half dissolved in the slick, pitted through.

Body: a flat, broad slick (a wide, low ellipsoid with lobed edges) welling up from the crack into a
heaped mound, its top crusted and mottled like wet stone (a cracked crust texture), and a heavy
pseudopod curling up and over to strike, swelling into a club-like tip. Surface: a few slow blisters, a
burst crater and dribbles running back into the crack.

Victims: a breastplate pitted through with corrosion holes, and a sword with its blade eaten into a ragged
edge and its hilt sunk in the ooze.

Base (cobblestone): cobbles split by a crack the ooze wells out of, with corroded, pitted cobbles around it.

Engraved HP 22 (SRD 5.1 Gray Ooze).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.magma_mephit import crust_fn
from detailed.vine_blight import _bez, _tube

META = {"name": "Gray Ooze", "diam": 25.0, "size": "M", "height": 12.0, "color": (128, 130, 132)}
TAGS = {"category": "monster", "race": "gray ooze", "creature_type": "ooze", "role": "lurker",
        "weapons": ["pseudopod", "acid"], "gear": ["corroded breastplate", "corroded sword"], "armor": "none",
        "features": ["amoeboid", "stone camouflage", "pseudopod", "blisters"], "pose": "welling from a crack, pseudopod rearing"}
TOP = None


def build(seed=2203):
    global TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.085)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    stone = crust_fn(seed, amp=0.22, crack=0.07, cell=1.1)
    ops = []
    # ---- the slick and its mound, welling from the crack
    ops.append(("add", Displace(Ellipsoid((0.5, 1.0, H + 0.3), (9.2, 8.0, 1.0)), stone, 0.3), 0.0))
    for i in range(8):
        a = 2 * math.pi * i / 8 + rng.uniform(-0.3, 0.3)
        rr = rng.uniform(6.5, 8.4)
        ops.append(("add", Ellipsoid((rr * math.cos(a), rr * math.sin(a) + 0.6, H + 0.15), (2.4, 1.8, 0.6), rot_matrix(0, 0, math.degrees(a))), 0.8))
    ops.append(("add", Displace(Ellipsoid((0.0, 2.0, H + 2.4), (6.2, 5.6, 3.2)), stone, 0.3), 1.6))
    ops.append(("add", Displace(Ellipsoid((-1.0, 2.6, H + 4.6), (3.6, 3.4, 2.6)), stone, 0.3), 1.4))
    # ---- pseudopod rearing up and curling over to strike, swelling to a club tip
    c4 = [np.array([-1.0, 1.0, H + 5.0]), np.array([-1.6, -0.6, H + 11.0]), np.array([-1.0, -5.0, H + 13.0]),
          np.array([-0.6, -7.4, H + 9.4])]
    path = [_bez(c4, t) for t in np.linspace(0, 1, 14)]
    for i in range(13):
        r0 = 2.0 - 1.0 * i / 13
        r1 = 2.0 - 1.0 * (i + 1) / 13
        ops.append(("add", Displace(Cone(path[i], path[i + 1], r0, r1), stone, 0.2), 0.35))
    ops.append(("add", Displace(Ellipsoid(path[-1] + _n(path[-1] - path[-2]) * 0.4, (1.6, 1.6, 1.9)), stone, 0.2), 0.6))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 17.0), h)
    f.apply_ops(ops)
    # ---- surface: blisters, a burst crater, dribbles
    for _ in range(6):
        a = rng.uniform(0, 2 * math.pi)
        d = _n(np.array([math.cos(a), math.sin(a), rng.uniform(0.2, 0.9)]))
        tp = f.surface_point(np.array([0, 2.0, H + 2.0]), d, t_max=9.0)
        if tp is not None:
            f.add(Sphere(tp - d * 0.25, rng.uniform(0.6, 0.85)), k=0.3)
    cp = f.surface_point(np.array([1.5, 2.0, H + 2.0]), _n(np.array([0.6, -0.3, 0.75])), t_max=9.0)
    if cp is not None:
        nn = _n(np.array([0.6, -0.3, 0.75]))
        f.add(Torus(cp, nn, 0.85, rf(0.32)), k=0.15)
        f.sub(Sphere(cp + nn * 0.1, 0.65), k=0.15)
    # ---- victims: pitted breastplate, eaten sword
    bp = np.array([5.6, -5.0, H + 1.5])
    Rb = rot_matrix(-60, 0, -30)
    f.add(Ellipsoid(bp, (2.4, 1.2, 2.7), Rb), k=0.25)
    f.sub(Ellipsoid(bp + Rb @ np.array([0, 0.55, 0]), (2.0, 1.0, 2.3), Rb), k=0.15)  # hollow back of the plate
    f.add(Cone(bp + Rb @ np.array([0, -1.15, 2.0]), bp + Rb @ np.array([0, -1.15, -2.0]), rf(0.36), rf(0.36)), k=0.12)  # ridge
    for _ in range(4):  # corrosion holes
        q = bp + Rb @ np.array([rng.uniform(-1.4, 1.4), -1.1, rng.uniform(-1.6, 1.6)])
        f.sub(Sphere(q, rng.uniform(0.35, 0.5)), k=0.08)
    sb = np.array([-7.4, -2.0, H + 0.45])
    sd = _n(np.array([0.5, -1.0, 0.0]))
    sx_ = np.array([-sd[1], sd[0], 0])
    M = np.stack([sx_, sd, np.array([0, 0, 1.0])], 1)
    f.add(Box(sb + sd * 3.0, np.array([0.75, 3.0, 0.32]), 0.12, M), k=0.05)  # blade
    for j in range(5):  # eaten edge
        f.sub(Sphere(sb + sd * (1.0 + 1.0 * j) + sx_ * (0.8 if j % 2 else -0.85), 0.42), k=0.05)
    f.add(Box(sb - sd * 0.2, np.array([2.0, 0.32, 0.36]), 0.12, M), k=0.05)  # cross-guard
    f.add(Cone(sb - sd * 0.3, sb - sd * 2.4, 0.42, 0.42), k=0.05)  # grip sinking into the slick
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    tp = f.surface_point(np.array([-1.0, 2.6, H + 3.0]), (0, 0, 1), t_max=6.0)
    TOP = float(tp[2] - H) if tp is not None else 7.2
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- split cobbles: a crack rim and pitted stones
    gops = []
    for j in range(5):
        a = math.radians(200 + 30 * j)
        q = np.array([0.0, 2.0, H]) + np.array([math.cos(a), math.sin(a), 0]) * 9.6
        gops.append(("add", Displace(Box(q + np.array([0, 0, 0.35]), np.array([1.1, 0.9, 0.5]), 0.3, rot_matrix(rng.uniform(-8, 8), rng.uniform(-8, 8), math.degrees(a))), stone, 0.2), 0.1))  # heaved cobbles
    ground = field_from_ops(gops, config.vox(0.085), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "cobblestone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the mound above the base top (pseudopod excluded)."""
    return TOP

"""Shrieker, Medium, 25 mm base: a giant cave fungus, a squat, swollen stalk crowned by a broad,
lumpy cap. Its pale stem is split by a ragged vertical mouth-slit that gapes as it shrieks, sound
rings rippling out across the cave floor. It is ringed by a cluster of lesser toadstools and puffballs.

Stalk: a bulbous, slightly leaning stem with a swollen foot, vertical fibres and a veil-ring skirt under
the cap. Cap: a broad, warty dome with an inrolled rim, gill ridges radiating underneath and a scatter of
raised warts. Mouth: a tall ragged slit cut into the stem with lips of rolled flesh and a dark throat.
Sound: three low concentric ripple rings round its foot.

Base (rocky): a cave floor with a cluster of small toadstools, three puffballs, spore dust and pebbles.

Engraved HP 13 (SRD 5.1 Shrieker).

Conventions: millimetres, Z up, its mouth faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.magma_mephit import crust_fn

META = {"name": "Shrieker", "diam": 25.0, "size": "M", "height": 17.0, "color": (196, 170, 150)}
TAGS = {"category": "monster", "race": "shrieker", "creature_type": "plant", "role": "alarm",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["fungus", "mushroom cap", "mouth slit", "toadstools"], "pose": "shrieking"}
HEAD_TOP = None


def build(seed=1703):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.092)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    lumpy = crust_fn(seed, amp=0.18, crack=0.0, cell=1.1)
    ops = []
    foot = np.array([0.0, 0.6, H])
    top = np.array([0.4, 0.2, H + 11.0])
    ops.append(("add", Displace(Ellipsoid(foot + np.array([0, 0, 1.8]), (4.2, 4.0, 2.6)), lumpy, 0.3), 0.0))  # swollen foot
    ops.append(("add", Displace(Cone(foot + np.array([0, 0, 2.0]), top, 3.5, 2.6), lumpy, 0.3), 1.4))  # stalk
    ops.append(("add", Displace(Ellipsoid(foot + (top - foot) * 0.55, (3.7, 3.4, 3.2)), lumpy, 0.3), 1.4))  # bulge
    cap = top + np.array([0, 0, 1.8])
    ops.append(("add", Displace(Ellipsoid(cap + np.array([0, 0, 0.6]), (7.8, 7.4, 4.6)), lumpy, 0.3), 1.0))  # broad domed cap
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 18.0), h)
    f.apply_ops(ops)
    f.sub(Ellipsoid(cap - np.array([0, 0, 3.4]), (7.0, 6.6, 2.0)), k=0.6)  # hollow under the cap
    f.add(Cone(top - np.array([0, 0, 3.0]), cap, 2.75, 2.5), k=0.6)  # the stalk carries on up into the cap
    f.add(Torus(cap - np.array([0, 0, 1.6]), np.array([0, 0, 1.0]), 7.3, 0.9), k=0.5)  # inrolled rim
    for j in range(20):  # gill ridges underneath
        a = 2 * math.pi * j / 20
        d = np.array([math.cos(a), math.sin(a), 0])
        f.add(Cone(top + np.array([0, 0, 0.6]) + d * 2.6, cap - np.array([0, 0, 1.4]) + d * 6.8, 0.42, 0.36), k=0.1)
    f.add(Torus(top - np.array([0, 0, 0.8]), np.array([0, 0, 1.0]), 3.0, 0.6), k=0.3)  # veil ring
    for j in range(16):  # vertical fibres on the stalk
        a = 2 * math.pi * j / 16
        o = foot + (top - foot) * 0.5
        d = np.array([math.cos(a), math.sin(a), 0])
        tp = f.surface_point(o, d, t_max=6.0)
        if tp is not None:
            f.add(Cone(tp - np.array([0, 0, 3.0]) - np.array([tp[0], tp[1] - 0.6, 0]) * 0.06, tp + np.array([0, 0, 3.0]) - np.array([tp[0], tp[1] - 0.6, 0]) * 0.06, 0.4, 0.4), k=0.5)
    # ragged mouth slit in the stem, with rolled lips and a dark throat
    mc = foot + (top - foot) * 0.48 + np.array([0, -3.2, 0])
    f.sub(Ellipsoid(mc, (1.0, 1.6, 3.4)), k=0.3)
    for sx in (-1, 1):
        for j in range(5):
            z = -2.6 + 1.3 * j
            q = mc + np.array([sx * (0.95 + 0.15 * math.sin(j * 1.7)), -0.2, z])
            f.add(Sphere(q, 0.55), k=0.25)  # rolled lip lumps
    for _ in range(14):  # warts on the cap
        a = rng.uniform(0, 2 * math.pi)
        r = rng.uniform(0, 6.0)
        o = cap + np.array([r * math.cos(a), r * math.sin(a), 6.0])
        tp = f.surface_point(o, (0, 0, -1.0), t_max=9.0)
        if tp is not None:
            f.add(Sphere(tp, rng.uniform(0.45, 0.8)), k=0.15)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(cap + np.array([0, 0, 6.0]), (0, 0, -1.0), t_max=9.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(cap[2] + 3.6 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- cave floor: sound ripples, lesser toadstools, puffballs, spore dust, pebbles
    gops = []
    for j in range(3):
        r = 6.4 + 1.6 * j
        n = 24
        for i in range(n):
            if (i + 3 * j) % 6 == 0:
                continue  # broken ripple rings
            a0, a1 = 2 * math.pi * i / n, 2 * math.pi * (i + 1) / n
            gops.append(("add", Cone((r * math.cos(a0), 0.6 + r * math.sin(a0), H + 0.1), (r * math.cos(a1), 0.6 + r * math.sin(a1), H + 0.1), 0.36, 0.36), 0.05))
    for c, hh, rc in (((-8.4, 5.6), 3.2, 1.6), ((-9.6, 3.0), 2.0, 1.1), ((8.6, 6.0), 2.6, 1.4), ((7.0, 8.4), 1.6, 0.9), ((-6.6, 8.6), 1.4, 0.8)):
        q = np.array([c[0], c[1], H])
        gops.append(("add", Cone(q, q + np.array([0, 0, hh]), rc * 0.45, rc * 0.35), 0.1))  # stem
        gops.append(("add", Ellipsoid(q + np.array([0, 0, hh]), (rc, rc, rc * 0.5)), 0.15))  # cap
    for c, r in (((8.4, -6.2), 1.1), ((9.6, -4.2), 0.8), ((-8.8, -6.0), 0.9)):
        gops.append(("add", Displace(Sphere((c[0], c[1], H + r * 0.6), r), lumpy, 0.2), 0.2))  # puffballs
    ground = field_from_ops(gops, config.vox(0.092), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the cap above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)

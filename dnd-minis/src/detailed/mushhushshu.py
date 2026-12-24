"""Mušḫuššu, Large, 50 mm base: the scaly dragon of Mesopotamian myth, beast of Marduk, which strides
along the walls of the Ishtar Gate of Babylon: a scaly animal with lion-like forelimbs, hind legs
like the talons of an eagle, a long neck and tail, two horns on its head, a snake-like tongue and a
crest. It strides forward, the left foreleg leading, the neck raised and the forked tongue out.

Head, scale texture, claws and crest spines from the Young Dragon (`young_dragon.py`), body built as
the Lindworm's (`lindworm.py`). Built here:
- Body: one seamless tube from the skull down the raised neck, along a level back and out into a long
  tail that sweeps round behind it and lifts at the tip.
- Forelegs: a lion's, heavy at the shoulder and forearm, on broad round paws (`canine.paw_ops`).
- Hind legs: an eagle's, the thigh forward, the scaly shank back from the hock, on the Griffon's
  hooked talons (`griffon.talon_ops`, scaled up).
- Head: the dragon head with its horns, jaws parted, and a long forked tongue.
- Crest: the row of spines from the back of the head down the neck and back to the tail.

Base (cobblestone): the paved processional way, with a fallen glazed brick bearing a rosette.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed import young_dragon as yd
from detailed.canine import _n, paw_ops
from detailed.griffon import talon_ops
from detailed.myth_kit import Xf
from detailed.undead import tube_chunks

META = {"name": "Mušḫuššu", "diam": 50.0, "size": "L", "height": 28.0, "color": (70, 98, 140)}
TAGS = {"category": "monster", "race": "mushhushshu", "creature_type": "dragon", "role": "guardian",
        "weapons": ["bite", "claws", "talons"], "gear": ["glazed brick"], "armor": "scale",
        "features": ["horns", "forked tongue", "crest", "lion forelegs", "eagle hind legs", "long neck", "long tail"],
        "pose": "striding, neck raised"}
HEAD_TOP = None


def build(seed=6767):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rf = config.r_feature
    t_fin = config.fdm_pick(0.7, 1.1)
    ctrl = [(0, -12.0, 22.0), (0, -10.0, 19.5), (0, -8.2, 16.0), (0, -5.8, 12.8), (0, -2.0, 11.2), (0, 3.0, 10.8),
            (0, 8.0, 10.6), (0, 12.0, 10.0), (0.5, 15.0, 8.0), (2.2, 17.5, 5.0), (5.8, 19.0, 2.6), (10.0, 18.0, 2.0),
            (13.2, 14.6, 2.4), (14.0, 10.8, 3.6), (13.0, 8.0, 5.6)]
    P = yd.catmull([(x, y, H + z) for x, y, z in ctrl], 8)
    s = yd.arclen(P)
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    L = s[-1]
    r = np.interp(s, [0, 4, 9, 13, 18, 26, 32, 42, 56, L], [1.7, 1.9, 2.4, 3.1, 3.4, 3.2, 2.6, 1.7, 1.0, 0.45])
    r = np.maximum(r, config.r_haft(0.5))
    dors = []
    for p, t in zip(P, T):
        hint = _n(np.array([0, 0.3, 1.0]))
        dors.append(_n(hint - t * (hint @ t)))
    dors = np.asarray(dors)
    ops = [("add", tb, 0.1) for tb in tube_chunks(P, list(r), 20, exact=True)]
    hc, hR = np.array([0.0, -14.0, H + 24.4]), rot_matrix(14, 0, 0)
    hb, det, info = yd.head_ops(hc, hR, jaw_open=26.0)
    ops += hb
    ops.append(("add", Cone(P[0], hc + hR @ np.array([0, 1.4, -0.4]), r[0], 1.75), 0.7))
    # ---- lion forelegs, the left leading
    for sx, py in ((-1, -2.4), (1, -6.4)):
        sh, el = np.array([sx * 2.7, -1.4, H + 10.6]), np.array([sx * 3.4, -2.2 + (py + 2.4) * 0.3, H + 6.2])
        wr, paw = np.array([sx * 3.3, py + 0.6, H + 2.6]), np.array([sx * 3.3, py, H + 1.1])
        ops += [("add", Ellipsoid(sh + np.array([0, 0, -0.6]), (1.9, 2.4, 2.9), rot_matrix(-15, sx * 10, 0)), 1.0),  # shoulder
                ("add", yd.limb_tube([sh, el, wr, paw], [2.0, 1.55, 1.05, 1.0], n_per=8), 0.5),
                ("add", Ellipsoid((el + wr) / 2 + np.array([0, -0.3, 0.3]), (1.3, 1.4, 1.9)), 0.6)]  # forearm muscle
        pb, pd = paw_ops(np.array([paw[0], paw[1] - 0.5, H - 0.05]), (0, -1.0, 0), (0, 0, 1.0), s=2.0, front=True, side=sx)
        ops += pb
        det += pd
    # ---- eagle hind legs, the right leading
    for sx, fy in ((-1, 9.0), (1, 11.6)):
        hip, kn = np.array([sx * 2.6, 9.0, H + 10.0]), np.array([sx * 3.5, 6.8, H + 6.6])
        hk, foot = np.array([sx * 3.3, fy + 1.4, H + 4.0]), np.array([sx * 3.2, fy, H + 2.1])
        ops += [("add", Ellipsoid(hip + np.array([0, -0.6, -1.4]), (2.1, 2.8, 3.0), rot_matrix(25, 0, 0)), 0.9),  # thigh
                ("add", yd.limb_tube([hip, kn, hk, foot], [2.2, 1.5, 0.85, 0.75], n_per=8), 0.4)]
        ops += [(op, Xf(p, np.eye(3), foot, 2.0), k * 2.0) for op, p, k in talon_ops(np.zeros(3), (sx * 0.15, -1.0, 0), False)]
    f = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 31.5), config.vox(config.fdm_pick(0.12, 0.13)))
    f.apply_ops(ops)
    yd.scale_pass(f, P, r, s, T, dors, [(info["mouth0"], info["mouth1"], 0.9)], seed=seed)
    for op, p, k in det + yd.dorsal_spines(P, r, s, T, dors, t_fin):
        f.apply(p, op, k)
    yd.eye_details(f, info)
    # ---- forked tongue out of the parted jaws
    m0, m1 = np.asarray(info["mouth0"]), np.asarray(info["mouth1"])
    d = _n(m1 - m0)
    t0 = m0 + (m1 - m0) * 0.45
    t1 = m1 + d * 2.2 + np.array([0, 0, -0.6])
    f.add(Cone(t0, t1, rf(0.34), rf(0.26)), k=0.08)
    for sx in (-1, 1):
        f.add(Cone(t1, t1 + d * 1.3 + np.array([sx * 0.55, 0, -0.25]), rf(0.24), rf(0.14)), k=0.04)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point(info["top"], (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    # ---- a fallen glazed brick with a rosette
    c = np.array([-12.0, 9.0, H + 1.1])
    M = rot_matrix(0, 0, 35)
    g = [("add", Box(c, np.array([3.6, 2.0, 1.1]), 0.15, M), 0.0)]
    top_c = c + np.array([0, 0, 1.1])
    g.append(("add", Sphere(top_c, 0.55), 0.1))
    for j in range(8):
        a = 2 * math.pi * j / 8
        g.append(("add", Ellipsoid(top_c + M @ np.array([math.cos(a) * 1.0, math.sin(a) * 1.0, 0]), (0.42, 0.42, 0.22)), 0.05))
    for (x, y, rr) in [(-16.0, -6.0, 1.0), (15.0, -10.0, 0.8), (-4.0, 18.0, 0.7)]:
        g.append(("add", Ellipsoid((x, y, H), (rr, rr * 0.8, rr * 0.55)), 0.2))
    ground = field_from_ops(g, config.vox(0.11), pad=0.6)
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(ground.grid()[2], ground.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "cobblestone", seed=seed)
    return base + ground.to_manifold() + m


def measure_height(m):
    """Crown of the skull above the base top (horns excluded)."""
    return HEAD_TOP

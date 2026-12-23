"""Pegasus, Large, 50 mm base: a white winged horse on a windswept mountain crag, its great feathered
wings raised high and half spread as if about to take off, its right foreleg lifted and its head held
high. Its mane and tail stream back in the wind, and drifting cloud wreathes the rocks around its hooves.

Body on the Horse kit (`horse.horse_ops`) with the right foreleg raised. Wings: the Griffon's feathered
wing (`griffon.feather_wing_ops`, with arm bones, coverts, secondaries and a fan of primaries), scaled
up (`vrock._scaled`) and rooted over the withers. Mane: wavy locks swept back along the crest. Tail: a
long flowing switch of strands.

Base (rocky): a crag of tilted, fractured slabs with low banks of cloud drifting across it.

Engraved HP 59 (SRD 5.1 Pegasus).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Noise3, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.griffon import feather_wing_ops
from detailed.horse import horse_ops
from detailed.magma_mephit import crust_fn
from detailed.vrock import _scaled

META = {"name": "Pegasus", "diam": 50.0, "size": "L", "height": 34.0, "color": (236, 234, 228)}
TAGS = {"category": "monster", "race": "pegasus", "creature_type": "celestial", "role": "mount",
        "weapons": ["hooves"], "gear": [], "armor": "none",
        "features": ["feathered wings", "flowing mane", "horse"], "pose": "wings raised, foreleg lifted, about to take off"}
HEAD_TOP = None


def _bez(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


def build(seed=1543):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.12)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    s = 1.25
    y0 = 3.0
    ops, info = horse_ops(H, raise_fore=-1, head_pitch=58.0, neck_up=1.1, s=s, y0=y0)
    # ---- wings over the withers, raised and half spread
    wing_ops = []
    for sx in (-1, 1):
        root = info["withers"] + np.array([sx * 1.6, 1.6, -0.6])
        w = feather_wing_ops(sx, np.zeros(3))
        wing_ops += _scaled(w, root, 2.0)
        ops.append(("add", Ellipsoid(root, np.array([1.6, 2.2, 1.2])), 0.8))  # wing root muscle
    f = field_from_ops(ops + wing_ops, h, pad=6.0)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    n1 = Noise3(0.5, seed)
    f.d[band] = (f.d[band] + 0.02 * n1(Xb, Yb, Zb)).astype(np.float32)
    for op, p, k in wing_ops:  # feathers again over the noise, crisp
        f.apply(p, op, k)
    # ---- mane swept back by the wind, forelock
    crest = info["crest"]
    up = info["head_R"][:, 2]
    fwd = _n(info["muzzle"] - info["poll"])
    for i, c in enumerate(crest[1:]):
        t = i / (len(crest) - 2)
        for sx in (-0.5, 0.5):
            a = c + np.array([sx, 0.2, 0.4])
            ctrl = [a, a + np.array([sx * 0.8, 1.2, 0.6]), a + np.array([sx * 1.4, 2.4, -0.2]),
                    a + np.array([sx * 1.6 + rng.uniform(-0.3, 0.3), 3.4 + 0.8 * t, -1.2 - 0.6 * t])]
            lp = [_bez(ctrl, u) for u in np.linspace(0, 1, 6)]
            for j in range(5):
                r0 = 0.75 - 0.08 * j
                f.add(Cone(lp[j], lp[j + 1], max(r0, rf(0.36)), max(r0 - 0.08, rf(0.34))), k=0.2)
    fl = info["poll"] + up * 1.0 * s
    f.add(Cone(fl, fl + fwd * 1.6 - up * 0.4 + np.array([0.5, 0, 0]), 0.65, rf(0.36)), k=0.2)  # forelock
    # ---- tail streaming back
    tr = info["tail_root"]
    for j in range(7):
        a = (j - 3) * 0.3
        ctrl = [tr, tr + np.array([a * 0.3, 2.0, 0.4]) * s, tr + np.array([a, 3.2, -1.6]) * s,
                tr + np.array([a * 1.6, 3.0 + rng.uniform(-0.3, 0.3), -5.6 + rng.uniform(-0.8, 0.8)]) * s]
        lp = [_bez(ctrl, u) for u in np.linspace(0, 1, 8)]
        for i in range(7):
            r0 = 0.85 - 0.07 * i
            f.add(Cone(lp[i], lp[i + 1], max(r0, rf(0.36)), max(r0 - 0.07, rf(0.34))), k=0.25)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(info["poll"][2] + 1.6 * s - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- crag: tilted slabs and drifting cloud
    rock = crust_fn(seed + 5, amp=0.25, crack=0.1, cell=1.6)
    cloud = crust_fn(seed + 6, amp=0.2, crack=0.0, cell=0.9)
    from detailkit.sdf import Displace
    gops = []
    for c, e, rr in (((-14.0, 8.0, 0.6), (5.0, 3.6, 2.6), (8, -12, 30)), ((15.0, -9.0, 0.4), (4.2, 3.0, 2.0), (-10, 8, -20)),
                     ((-12.0, -14.0, 0.2), (3.2, 2.4, 1.4), (6, 4, 60)), ((10.0, 15.0, 0.3), (3.6, 2.6, 1.7), (-6, -8, 10))):
        gops.append(("add", Displace(Ellipsoid(np.array([c[0], c[1], H + c[2]]), np.array(e), rot_matrix(*rr)), rock, 0.3), 0.3))
        gops.append(("sub", Box(np.array([c[0], c[1], H + c[2] + e[2] * 0.95]), np.array([e[0] * 1.2, e[1] * 1.2, e[2] * 0.4]), 0.0,
                                rot_matrix(rr[0] * 0.5, rr[1] * 0.5, rr[2])), 0.3))  # flat-topped, fractured slab
    for cc in ((-15.0, -4.0), (-8.0, -2.0), (12.0, 3.0), (17.0, 6.0), (-1.0, 18.0)):  # low drifting cloud banks
        c = np.array([cc[0], cc[1], H + 0.4])
        for _ in range(4):
            q = c + np.array([rng.uniform(-1.8, 1.8), rng.uniform(-1.2, 1.2), rng.uniform(0.0, 0.8)])
            gops.append(("add", Displace(Ellipsoid(q, (rng.uniform(1.6, 2.2), rng.uniform(1.3, 1.8), rng.uniform(0.9, 1.3))), cloud, 0.25), 0.6))
    ground = field_from_ops(gops, config.vox(0.12), pad=0.8)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the poll above the base top (wings excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)

"""Kelpie, Large, 50 mm base: the shape-shifting water-horse of Scottish folklore wading out of a dark loch
onto the shingle, a sleek black horse with a dripping mane and tail of tangled water-weed, river weed and
shells clinging to its hide, its right foreleg raised and its head tossed down, water streaming off it.

Body on the Horse kit (`horse.horse_ops`, as for the Nightmare), sleek rather than gaunt. The Nightmare's
fire is replaced by water-weed: a mane of long, wet, tangled strands hanging from the crest, a forelock, a
long tail of weed ropes trailing into the water, drips (teardrop beads) hanging from the mane and belly,
and clinging shells and weed fronds on the flanks.

Base (rocky): the loch edge: a flat, rippled water surface over the rear half of the base with ripple
rings round the hind legs, shingle and reeds on the shore.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.flameskull import lick
from detailed.horse import horse_ops

META = {"name": "Kelpie", "diam": 50.0, "size": "L", "height": 30.0, "color": (46, 56, 58)}
TAGS = {"category": "monster", "race": "kelpie", "creature_type": "fey", "role": "lure",
        "weapons": ["bite", "hooves"], "gear": [], "armor": "none",
        "features": ["weed mane", "weed tail", "drips", "shells"], "pose": "wading out of water, foreleg raised"}
HEAD_TOP = None


def build(seed=1802):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.118)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    s = 1.3
    y0 = 1.6
    ops, info = horse_ops(H, raise_fore=-1, head_pitch=64.0, neck_up=1.0, s=s, y0=y0)
    f = field_from_ops(ops, h, pad=6.0)
    # hide: fine noise
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    n1 = Noise3(0.5, seed)
    f.d[band] = (f.d[band] + 0.03 * n1(Xb, Yb, Zb)).astype(np.float32)
    # ember eyes
    for e in info["eyes"]:
        f.add(Sphere(e + (e - info["poll"]) * 0.02, rf(0.48)), k=0.06)
    # ---- water-weed: a mane of long wet strands, a forelock, a long weed tail, drips, shells
    fops = []
    from detailed.undead import Tube
    crest = info["crest"]
    for i, c in enumerate(crest):
        for sx in (-0.5, 0.5):
            ln = rng.uniform(4.0, 6.5)
            w = 3.4 * s * (1 if sx > 0 else -1)
            pts = [c + np.array([sx, 0, 0.3]), c + np.array([w * 0.75, 0.3, -ln * 0.35]), c + np.array([w * 1.05, 0.6, -ln])]
            fops.append(("add", Tube(pts, [0.6, 0.5, rf(0.36)]), 0.25))
            fops.append(("add", Sphere(pts[-1] + np.array([0, 0, -0.5]), rf(0.55)), 0.15))  # drip
    poll = info["poll"]
    fops.append(("add", Tube([poll + np.array([0, -0.3, 0.6]), poll + np.array([0.3, -1.4, -0.6]), poll + np.array([0.4, -1.8, -2.4])], [0.6, 0.5, rf(0.36)]), 0.2))  # forelock
    tr = info["tail_root"]
    for j in range(4):
        sp = (j - 1.5) * 0.7
        pts = [tr, tr + np.array([sp, 2.4, -0.4]) * s, tr + np.array([sp * 1.4, 3.8, -3.6]) * s, tr + np.array([sp * 1.8, 4.6, -7.6]) * s, np.array([tr[0] + sp * 2.4, tr[1] + 7.0 * s, H + 1.6])]
        fops.append(("add", Tube(pts, [0.9, 0.75, 0.6, 0.5, 0.42]), 0.3))  # weed tail ropes trailing into the water
    for _ in range(10):  # clinging shells and weed fronds on the flanks
        sx = rng.choice([-1, 1])
        q = np.array([sx * 4.6 * s, y0 + rng.uniform(-6, 6) * s, H + rng.uniform(12.5, 17.0) * s])
        tp = f.surface_point(np.array([0, q[1], q[2]]), (sx, 0, 0), t_max=12.0)
        if tp is None:
            continue
        if rng.random() < 0.5:
            fops.append(("add", Ellipsoid(tp, (0.9, 0.9, 0.5), rot_matrix(0, sx * 70, 0)), 0.1))  # shell
        else:
            fops.append(("add", Tube([tp, tp + np.array([sx * 0.4, 0.3, -1.2]), tp + np.array([sx * 0.6, 0.6, -2.4])], [0.45, 0.4, rf(0.3)]), 0.1))  # frond
    for op, p, k in fops:
        f.apply(p, op, k)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(info["poll"] + np.array([0, 1.5, 0]), (0, 0, 1), t_max=10.0)
    HEAD_TOP = float(info["poll"][2] + 1.5 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- loch edge: water over the rear half with ripple rings, shingle and reeds on the shore
    from detailed.folk import Torus
    from detailkit.sdf import Box, Displace
    wn = Noise3(0.6, seed + 9)
    gops = [("add", Displace(Box(np.array([0, 13.0, H + 0.6]), np.array([26.0, 13.0, 1.0]), 0.6, rot_matrix(0, 0, -8)), lambda X, Y, Z: 0.12 * wn(X, Y, Z), 0.15), 0.8)]
    for key in (("hind", -1), ("hind", 1)):
        hc = info["hooves"].get(key)
        if hc is None:
            continue
        for r in (2.2, 3.4):
            gops.append(("add", Torus(np.array([hc[0], hc[1], H + 1.7]), (0, 0, 1.0), r, rf(0.3)), 0.1))
    for _ in range(26):
        a_ = rng.uniform(math.pi, 2 * math.pi)
        rr = rng.uniform(6, 21)
        c = (rr * math.cos(a_), rr * math.sin(a_))
        r = rng.uniform(0.5, 1.1)
        gops.append(("add", Ellipsoid((c[0], c[1], H + 0.15), (r * 1.3, r, r * 0.6)), 0.2))
    for j in range(9):
        b = np.array([-19.0 + rng.uniform(-1, 1), -4.0 + j * 1.0, H])
        gops.append(("add", Cone(b, b + np.array([rng.uniform(-0.6, 0.6), 0, rng.uniform(6.0, 9.0)]), 0.4, rf(0.25)), 0.05))
    ground = field_from_ops(gops, config.vox(0.112), pad=0.8)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the poll above the base top (mane flames excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)

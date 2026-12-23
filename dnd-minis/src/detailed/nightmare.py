"""Nightmare, Large, 50 mm base: a gaunt black fiend-horse pawing at scorched, cracked ground, its right
foreleg raised and its head tossed down and forward, nostrils flaring. Its mane and tail are streaming
sheets of fire, flames lick up from all four hooves, and its eyes are lit embers.

Body on the Horse kit (`horse.horse_ops`): the barrel, chest, hindquarters, arched neck, long head and
slim legs, with the right foreleg raised pawing. It is gaunt: the ribs show along the barrel, the hip
bones stand out and the spine ridges along the back. Fire: the Flameskull's licking flames
(`flameskull.lick`). The mane is a row of tall, swept-back licks along the crest. The tail is a long
swishing tail with licks streaming off it. Each hoof has a ring of short licks.

Base (rocky): scorched, cracked earth with glowing fissures (raised rims), burnt hoof prints and a
charred stump.

Engraved HP 68 (SRD 5.1 Nightmare).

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

META = {"name": "Nightmare", "diam": 50.0, "size": "L", "height": 30.0, "color": (52, 46, 48)}
TAGS = {"category": "monster", "race": "nightmare", "creature_type": "fiend", "role": "mount",
        "weapons": ["hooves", "fire"], "gear": [], "armor": "none",
        "features": ["fiery mane", "fiery tail", "burning hooves", "ember eyes", "horse"], "pose": "pawing, head tossed"}
HEAD_TOP = None


def build(seed=1501):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.112)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    s = 1.3
    y0 = 1.6
    ops, info = horse_ops(H, raise_fore=-1, head_pitch=64.0, neck_up=1.0, s=s, y0=y0)
    # gaunt: ribs, hip bones, spine ridge
    for j in range(5):
        y = y0 + (-2.6 + 1.6 * j) * s
        for sx in (-1, 1):
            a = np.array([sx * 3.9 * s, y, H + 16.8 * s])
            b = np.array([sx * 3.75 * s, y + 0.9 * s, H + 12.8 * s])
            ops.append(("add", Cone(a, b, 0.5, 0.4), 0.7))  # ribs under the hide
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(np.array([sx * 3.3 * s, y0 + 4.8 * s, H + 18.4 * s]), np.array([0.8, 1.2, 0.6]) * s), 0.8))  # hip bones
    for j in range(8):
        y = y0 + (-4.0 + 1.7 * j) * s
        ops.append(("add", Sphere(np.array([0, y, H + (19.1 + 0.12 * j) * s]), 0.55 * s), 0.6))  # spine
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
    # ---- fire: mane along the crest, swept back
    fops = []
    crest = info["crest"]
    for i, c in enumerate(crest):
        t = i / (len(crest) - 1)
        back = _n(np.array([0, 1.0, 0.35 + 0.35 * t]))
        for sx in (-0.4, 0.4):
            lick(fops, c + np.array([sx, 0, -0.3]), back + np.array([sx * 0.5, 0, 0]), rng.uniform(4.0, 5.5) * (1.1 - 0.3 * t),
                 rf(0.95), rng, curl=(sx, 1.0, 0.3), fork=i % 2 == 0, n=8)
    lick(fops, info["poll"] + np.array([0, 0.3, 0.6]), (0, -0.3, 1.0), 3.2, rf(0.8), rng, curl=(0, 1.0, 0.6), fork=False, n=7)  # forelock
    # ---- tail: a long plume flowing back and down
    tr = info["tail_root"]
    ctrl = [tr, tr + np.array([0, 2.6, 0.6]) * s, tr + np.array([0.4, 3.6, -2.6]) * s, tr + np.array([0.8, 3.6, -6.4]) * s]
    tpts = [((1 - t) ** 3 * ctrl[0] + 3 * (1 - t) ** 2 * t * ctrl[1] + 3 * (1 - t) * t * t * ctrl[2] + t ** 3 * ctrl[3])
            for t in np.linspace(0, 1, 10)]
    for i in range(9):  # the flowing tail itself
        fops.append(("add", Cone(tpts[i], tpts[i + 1], (1.0 - 0.06 * i) * s, (1.0 - 0.06 * (i + 1)) * s), 0.3))
    for i in range(1, 10):  # flames streaming off it
        d = _n(np.array([rng.uniform(-0.3, 0.3), 0.35, 1.0]))
        lick(fops, tpts[i], d, rng.uniform(2.6, 3.8), rf(0.8), rng, curl=(0, 0.5, 1.0), fork=i % 3 == 0, n=7)
    # ---- burning hooves
    for key, hc in info["hooves"].items():
        raised = key == ("fore", -1)
        n_ = 6
        for j in range(n_):
            a = 2 * math.pi * j / n_
            o = hc + np.array([math.cos(a) * 1.1 * s, math.sin(a) * 1.1 * s, 0.6 * s])
            d = (math.cos(a) * 0.35, math.sin(a) * 0.35, 1.0) if not raised else (math.cos(a) * 0.4, 0.6 + math.sin(a) * 0.3, 0.7)
            lick(fops, o, d, rng.uniform(1.8, 2.6), rf(0.55), rng, curl=(0, 1.0, 0.5), fork=False, n=6)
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
    # ---- scorched ground: glowing fissure rims, burnt hoof prints, a charred stump
    gops = []
    for _ in range(6):
        a0 = rng.uniform(0, 2 * math.pi)
        p = np.array([rng.uniform(-14, 14), rng.uniform(-14, 14), H])
        for k_ in range(4):
            a0 += rng.uniform(-0.6, 0.6)
            q = p + np.array([math.cos(a0), math.sin(a0), 0]) * rng.uniform(2.0, 3.5)
            gops.append(("add", Cone(p + np.array([0, 0, 0.05]), q + np.array([0, 0, 0.05]), 0.45, 0.4), 0.2))
            p = q
    for c in ((-6.0, -18.0), (-2.0, -15.5), (6.0, 18.0)):
        gops.append(("sub", Ellipsoid((c[0], c[1], H + 0.15), (1.2, 1.4, 0.4)), 0.1))
    sc = np.array([-15.0, 10.0, H])
    gops.append(("add", Cone(sc, sc + np.array([0.3, 0.2, 4.5]), 2.0, 1.4), 0.4))  # charred stump
    gops.append(("sub", Ellipsoid(sc + np.array([0.4, 0.2, 5.0]), (1.6, 1.4, 1.0)), 0.3))
    for j in range(3):
        a = 2 * math.pi * j / 3 + 0.4
        gops.append(("add", Cone(sc + np.array([math.cos(a) * 1.4, math.sin(a) * 1.4, 0.4]),
                                 sc + np.array([math.cos(a) * 3.4, math.sin(a) * 3.4, -0.2]), 0.7, 0.4), 0.3))  # roots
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

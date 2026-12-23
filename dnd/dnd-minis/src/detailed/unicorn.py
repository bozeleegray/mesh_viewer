"""Unicorn, Large, 50 mm base: a proud white unicorn stepping through a woodland glade, its left foreleg
raised and its head held high, the long spiral horn pointing forward. It has a flowing mane, a goat-like
tuft of beard, a lion's tasselled tail and cloven hooves.

Body on the Horse kit (`horse.horse_ops`) with the left foreleg raised and the neck carried high. Horn:
a long tapering spiral (a cone wrapped by a raised helical ridge). Mane: long, wavy locks falling to one
side of the crest, and a forelock. Beard: a small pointed tuft under the chin. Tail: a slim tail ending
in a lion's tassel. Hooves: the kit's hooves, each with a cleft.

Base (earth): a woodland glade with flowers, toadstools, a mossy log and stones.

Engraved HP 67 (SRD 5.1 Unicorn).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.horse import horse_ops

META = {"name": "Unicorn", "diam": 50.0, "size": "L", "height": 34.0, "color": (232, 230, 222)}
TAGS = {"category": "monster", "race": "unicorn", "creature_type": "celestial", "role": "guardian",
        "weapons": ["horn", "hooves"], "gear": [], "armor": "none",
        "features": ["spiral horn", "flowing mane", "goat beard", "lion tail", "cloven hooves", "horse"],
        "pose": "stepping, foreleg raised, head high"}
HEAD_TOP = None


def _bez(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


def build(seed=1531):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.112)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    s = 1.3
    y0 = 3.5
    ops, info = horse_ops(H, raise_fore=1, head_pitch=62.0, neck_up=1.0, s=s, y0=y0)
    hR, poll, muz = info["head_R"], info["poll"], info["muzzle"]
    fwd = _n(muz - poll)
    up = hR[:, 2]
    # ---- spiral horn from the forehead
    hb = poll + (muz - poll) * 0.18 + up * 1.5 * s
    hd = _n(up * 0.8 - fwd * 0.6)
    L = 8.0
    ops.append(("add", Cone(hb, hb + hd * L, 0.75, rf(0.24)), 0.25))
    sd = _n(np.cross(hd, (1.0, 0, 0)))
    sd2 = np.cross(hd, sd)
    pts = []
    for i in range(41):
        t = i / 40
        a = t * 2 * math.pi * 4.5
        r = 0.75 * (1 - t) + 0.24 * t
        pts.append(hb + hd * L * t * 0.92 + (sd * math.cos(a) + sd2 * math.sin(a)) * r * 0.95)
    for i in range(40):
        ops.append(("add", Cone(pts[i], pts[i + 1], rf(0.26), rf(0.26)), 0.08))  # helical ridge
    # ---- goat beard under the chin
    ch = poll + (muz - poll) * 0.55 - up * 1.9 * s
    ops.append(("add", Cone(ch, ch - up * 1.8 + fwd * 0.3, 0.55, rf(0.3)), 0.25))
    f = field_from_ops(ops, h, pad=6.0)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    n1 = Noise3(0.5, seed)
    f.d[band] = (f.d[band] + 0.02 * n1(Xb, Yb, Zb)).astype(np.float32)
    # ---- flowing mane: wavy locks falling to its right side of the crest, and a forelock
    crest = info["crest"]
    for i, c in enumerate(crest[1:]):
        t = i / (len(crest) - 2)
        a = c + np.array([0, 0.2, 0.5])
        ctrl = [a, a + np.array([-1.2, 0.8, 0.4]), a + np.array([-2.0, 1.4, -1.6]),
                a + np.array([-2.2 + rng.uniform(-0.3, 0.3), 1.8, -3.4 - 1.2 * (1 - t)])]
        lp = [_bez(ctrl, u) for u in np.linspace(0, 1, 7)]
        for j in range(6):
            r0 = 0.85 - 0.08 * j
            f.add(Cone(lp[j], lp[j + 1], max(r0, rf(0.36)), max(r0 - 0.08, rf(0.34))), k=0.2)
    fl = poll + up * 1.0 * s
    f.add(Cone(fl, fl + fwd * 2.2 - up * 0.6 + np.array([-0.6, 0, 0]), 0.7, rf(0.36)), k=0.2)  # forelock
    # ---- slim tail ending in a lion's tassel
    tr = info["tail_root"]
    ctrl = [tr, tr + np.array([0, 2.0, 0.2]) * s, tr + np.array([0.4, 2.6, -3.0]) * s, tr + np.array([0.6, 2.2, -7.4]) * s]
    tp = [_bez(ctrl, u) for u in np.linspace(0, 1, 10)]
    for i in range(9):
        f.add(Cone(tp[i], tp[i + 1], 0.6 * s, 0.5 * s), k=0.25)
    for j in range(8):
        a = 2 * math.pi * j / 8
        d = _n(np.array([math.cos(a) * 0.4, math.sin(a) * 0.4, -1.0]))
        f.add(Cone(tp[8], tp[8] + d * 2.6, 0.55, rf(0.34)), k=0.2)  # tassel
    # ---- cloven hooves
    for key, hc in info["hooves"].items():
        if key == ("fore", 1):
            continue
        f.sub(Box(hc + np.array([0, -1.0, 0.6]) * s, np.array([0.1, 0.6, 0.6]) * s, 0.0), k=0.03)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(poll[2] + 1.6 * s - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- woodland glade: flowers, toadstools, a mossy log, stones
    gops = []
    for _ in range(9):  # flowers: a stem and a five-petal head
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(8.0, 21.0)
        c = np.array([r * math.cos(a), r * math.sin(a), H])
        tip = c + np.array([rng.normal() * 0.3, rng.normal() * 0.3, rng.uniform(1.6, 2.6)])
        gops.append(("add", Cone(c, tip, 0.36, 0.34), 0.1))
        for k_ in range(5):
            b = 2 * math.pi * k_ / 5
            gops.append(("add", Ellipsoid(tip + np.array([math.cos(b) * 0.55, math.sin(b) * 0.55, 0.1]), (0.5, 0.5, 0.36)), 0.08))
    for c in ((-15.0, 8.0), (-13.4, 10.0), (16.0, -6.0)):  # toadstools
        q = np.array([c[0], c[1], H])
        gops.append(("add", Cone(q, q + np.array([0, 0, 2.0]), 0.6, 0.5), 0.1))
        gops.append(("add", Ellipsoid(q + np.array([0, 0, 2.2]), (1.5, 1.5, 0.8)), 0.15))
    gops.append(("add", Cone((8.0, 17.0, H + 0.8), (18.0, 8.0, H + 0.8), 1.6, 1.4), 0.4))  # mossy log
    gops.append(("add", Ellipsoid((13.0, 12.5, H + 2.1), (3.0, 2.2, 0.6), rot_matrix(0, 0, -42)), 0.5))  # moss on it
    for c, r in (((-18.0, -6.0), 1.3), ((5.0, -20.0), 1.0), ((-6.0, 19.0), 1.1)):
        gops.append(("add", Ellipsoid((c[0], c[1], H + 0.3), (r * 1.3, r, r * 0.8)), 0.2))
    ground = field_from_ops(gops, config.vox(0.112), pad=0.8)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the poll above the base top (horn excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)

"""Puca, Large, 50 mm base: the shapeshifting spirit of Irish folklore, most often seen as a sleek black
horse with a long wild mane and glowing eyes, which carries unwary riders on a terrifying night ride. At
Samhain it spoils the last of the blackberries. It rears on a hilltop beside a standing stone, one hoof
pawing, head tossed, with a pair of curling goat horns showing its true nature.

Body on the Horse kit (`horse.horse_ops`, as for the Nightmare and the Kelpie), sleek. Additions:
- Mane and tail: a long, wild, wind-tossed mane of thick strands along the crest, a forelock over the
  eyes, and a long, flowing tail.
- Horns: a pair of ridged goat horns curling back and out from the poll.
- Eyes: large, round and glowing.

Base (earth): a grassy hilltop with a standing stone carved with an ogham-like notch line, a bramble of
blackberries, and grass tufts.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.horse import horse_ops
from detailed.parts import bezier_tube_ops
from detailed.undead import Tube

META = {"name": "Puca", "diam": 50.0, "size": "L", "height": 30.0, "color": (40, 38, 42)}
TAGS = {"category": "monster", "race": "puca", "creature_type": "fey", "role": "trickster",
        "weapons": ["hooves", "horns"], "gear": [], "armor": "none",
        "features": ["black horse", "goat horns", "wild mane", "glowing eyes", "standing stone"],
        "pose": "pawing, head tossed"}
HEAD_TOP = None


def build(seed=1031):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.112)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    s = 1.3
    y0 = 1.6
    ops, info = horse_ops(H, raise_fore=1, head_pitch=50.0, neck_up=1.15, s=s, y0=y0)
    f = field_from_ops(ops, h, pad=6.0)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + 0.03 * Noise3(0.5, seed)(Xb, Yb, Zb)).astype(np.float32)
    poll, hR = info["poll"], info["head_R"]
    for e in info["eyes"]:
        f.add(Sphere(e + (e - poll) * 0.03, rf(0.62)), k=0.06)  # big glowing eyes
    # goat horns curling back and out
    up_h, fwd_h = hR @ np.array([0, 0, 1.0]), hR @ np.array([0, -1.0, 0])
    for sx in (-1, 1):
        sd = hR @ np.array([sx * 1.0, 0, 0])
        h0 = poll + sd * 0.8 * s + up_h * 0.2
        pts = [h0, h0 + (up_h * 1.6 - fwd_h * 1.6 + sd * 0.6) * s, h0 + (up_h * 1.2 - fwd_h * 3.4 + sd * 1.8) * s,
               h0 + (-up_h * 0.4 - fwd_h * 3.6 + sd * 2.6) * s]
        f.add(Tube(pts, [0.75, 0.62, 0.48, rf(0.3)]), k=0.12)
        for t in np.linspace(0.12, 0.8, 6):
            q = pts[0] + (pts[2] - pts[0]) * t
            f.add(Torus(q, _n(pts[2] - pts[0]), 0.7 - 0.3 * t, rf(0.14)), k=0.02)  # horn ridges
    # wild wind-tossed mane, forelock, long tail
    fops = []
    nz = Noise3(0.4, seed + 3)
    crest = info["crest"]
    for i, c in enumerate(crest):
        for sx in (-0.5, 0.5):
            ln = rng.uniform(4.0, 6.0)
            d = _n(np.array([sx * 0.8 + 0.6, 1.0, 0.6 - 0.2 * i / len(crest)]))
            p1 = c + d * ln * 0.5 + np.array([0.6, 0, 0.4])
            p2 = c + d * ln + np.array([1.4, 0.6, -0.4])
            fops += bezier_tube_ops(c, p1, p2, rf(0.75), rf(0.4), n=7, k=0.15)
    fops += bezier_tube_ops(poll + np.array([0, -0.2, 0.6]), poll + fwd_h * 1.2 + up_h * 0.6, poll + fwd_h * 2.2 - up_h * 0.6, rf(0.6), rf(0.35), n=6, k=0.1)  # forelock
    tr = info["tail_root"]
    tc = [tr, tr + np.array([1.2, 2.8, 0.4]) * s, tr + np.array([2.6, 4.2, -2.4]) * s, tr + np.array([3.0, 4.4, -6.6]) * s]
    tp = [((1 - t) ** 3 * tc[0] + 3 * (1 - t) ** 2 * t * tc[1] + 3 * (1 - t) * t * t * tc[2] + t ** 3 * tc[3]) for t in np.linspace(0, 1, 10)]
    fops.append(("add", Displace(Tube(tp, [0.9 + 0.3 * math.sin(math.pi * i / 9) for i in range(10)]), lambda X, Y, Z: 0.15 * nz(X, Y, Z), 0.18), 0.3))
    for op, p, k in fops:
        f.apply(p, op, k)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(poll[2] + 1.5 - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    # ---- standing stone, blackberry bramble, grass tufts
    gops = []
    st = np.array([-15.0, 9.0, H])
    M = rot_matrix(-6, 4, 25)
    gops.append(("add", Box(st + M @ np.array([0, 0, 6.0]), np.array([1.8, 1.2, 6.0]), 0.6, M), 0.1))
    for zz in np.linspace(2.0, 10.0, 7):  # ogham-like notches up one edge
        gops.append(("sub", Box(st + M @ np.array([1.8, 0, zz]), np.array([0.5, 1.4, 0.14]), 0.0, M), 0.02))
    bc = np.array([14.0, -9.0, H])
    for j in range(7):  # bramble canes with berries
        a = 2 * math.pi * j / 7
        p0 = bc + np.array([math.cos(a) * 0.6, math.sin(a) * 0.6, 0])
        p2 = bc + np.array([math.cos(a) * 3.2, math.sin(a) * 3.2, 0.6])
        gops += bezier_tube_ops(p0, p0 + np.array([0, 0, 3.0]), p2, rf(0.35), rf(0.3), n=6, k=0.05)
        for t in (0.55, 0.9):
            p1 = p0 + np.array([0, 0, 3.0])
            q = (1 - t) ** 2 * p0 + 2 * (1 - t) * t * p1 + t * t * p2 + np.array([0, 0, 0.35])
            gops.append(("add", Sphere(q, 0.5), 0.03))  # blackberries
            gops.append(("add", Ellipsoid(q + np.array([0.6, 0, 0.1]), (0.6, 0.35, 0.18)), 0.03))  # leaf
    for cx, cy in ((8.0, 14.0), (-14.0, -8.0), (2.0, -16.0)):
        for _ in range(8):
            a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 1.0)
            p0 = np.array([cx + r * math.cos(a), cy + r * math.sin(a), H - 0.2])
            d = np.array([math.cos(a) * 0.4, math.sin(a) * 0.4, 1.0])
            gops += bezier_tube_ops(p0, p0 + np.array([0, 0, 1.2]), p0 + d * 2.2, rf(0.32), rf(0.24), n=4, k=0.05)
    gf = field_from_ops(gops, config.vox(0.11), pad=0.8)
    Xg, Yg, Zg2 = gf.grid()
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(Zg2, gf.d.shape)).astype(np.float32)
    gf.d = np.maximum(gf.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + gf.to_manifold() + m


def measure_height(m):
    """Top of the poll above the base top."""
    return HEAD_TOP

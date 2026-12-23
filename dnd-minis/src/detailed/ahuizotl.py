"""Ahuizotl, Medium, 25 mm base: the water-dog of Aztec lake lore, said to lurk at the edge of springs and
the lake of Tenochtitlan and drag the unwary under with the human hand at the end of its tail. A sleek,
dog-sized, otter-like beast crouches on a lakeside rock, its wet fur clumped into spikes along the
spine, its pointed ears pricked and its little monkey-like fore-hands gripping the stone. Its long tail
arcs up over its back like a scorpion's and ends in an open, grasping human hand reaching forward.

Built directly as one signed-distance field in the 25 mm frame: a low body ellipsoid with a noise fur
texture and a ridge of wet-fur spikes, a short neck, an otter-like head with pricked ears and whiskers,
four short legs (hand-like fore-paws with spread fingers), a tapering tail spline ending in a palm,
four fingers and a thumb, a lake edge with ripple rings behind it and shore rocks.

Base (rocky): the swapped-in 25 mm ground.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Ahuizotl", "diam": 25.0, "size": "M", "height": 15.0, "color": (40, 44, 52)}
TAGS = {"category": "monster", "race": "ahuizotl", "creature_type": "monstrosity", "role": "lurker",
        "weapons": ["tail hand", "bite"], "gear": [], "armor": "none",
        "features": ["tail hand", "wet spiked fur", "pricked ears", "monkey hands", "lake edge"],
        "pose": "crouched on a shore rock, tail hand reaching over its back"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _hand(f, wrist, fwd, up, s=1.0, spread=1.0, curl=0.35):
    """Small human hand: palm plate along fwd with its back toward up, four fingers and a thumb."""
    fwd, up = _n(fwd), _n(up)
    side = _n(np.cross(fwd, up))
    pc = wrist + fwd * 0.9 * s
    f.add(_FlatEllipse(pc, side, fwd, up, 0.95 * s, 1.05 * s, max(0.4, 0.42 * s)), k=0.25 * s)
    for j, o in enumerate((-0.66, -0.22, 0.22, 0.66)):
        base = pc + fwd * 0.85 * s + side * o * s
        d = _n(fwd + side * o * 0.35 * spread)
        ln = (1.15, 1.35, 1.3, 1.05)[j] * s
        mid = base + d * ln * 0.55
        tip = mid + _n(d - up * curl) * ln * 0.5
        f.add(Tube([base, mid, tip], [max(0.36, 0.36 * s), max(0.35, 0.34 * s), max(0.34, 0.31 * s)]), k=0.1 * s)
    tb = pc - fwd * 0.3 * s + side * 0.9 * s
    td = _n(fwd * 0.6 + side * 0.8)
    f.add(Tube([tb, tb + td * 0.6 * s, tb + td * 1.1 * s + fwd * 0.3 * s], [max(0.38, 0.38 * s), max(0.36, 0.35 * s), max(0.34, 0.31 * s)]), k=0.1 * s)


def build(seed=2131):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 17.0), config.vox(0.07))
    nz = Noise3(0.45, seed)
    fine = Noise3(0.18, seed + 1)
    fur = lambda X, Y, Z: 0.2 * nz(X, Y, Z) + 0.08 * fine(X, Y, Z)
    W = H + 0.7  # lake surface behind
    f.add(_FlatEllipse(np.array([0.0, 6.5, H + 0.3]), np.array([1.0, 0, 0]), np.array([0, 1.0, 0]),
                       np.array([0, 0, 1.0]), 10.5, 5.5, 0.4), k=0.4)
    for (x, y, rr) in ((-4.5, 7.5, 2.0), (-4.5, 7.5, 3.4), (5.5, 8.0, 1.6)):
        f.add(Torus(np.array([x, y, W]), np.array([0, 0, 1.0]), rr, 0.2), k=0.1)
    cn = lambda X, Y, Z: 0.22 * nz(X, Y, Z)
    # the shore rock it crouches on, plus a few stones
    f.add(Displace(Ellipsoid(np.array([0.0, -0.5, H + 0.9]), (5.2, 6.5, 1.9)), cn, 0.3), k=0.6)
    for (x, y, a, b, c) in ((-7.0, -5.0, 2.2, 1.8, 1.1), (7.2, -3.5, 1.9, 1.6, 1.0), (6.0, 3.5, 1.4, 1.2, 0.8)):
        f.add(Displace(Ellipsoid(np.array([x, y, H + 0.3]), (a, b, c)), cn, 0.3), k=0.4)
    G = H + 2.6  # rock top
    # body: low, otter-like, crouched with the haunches up
    f.add(Displace(Ellipsoid(np.array([0.0, 0.8, G + 2.6]), (2.4, 4.6, 2.2), rot_matrix(6, 0, 0)), fur, 0.45), k=0.4)
    f.add(Displace(Ellipsoid(np.array([0.0, 3.6, G + 2.4]), (2.5, 2.4, 2.3)), fur, 0.45), k=0.8)  # haunches
    f.add(Displace(Ellipsoid(np.array([0.0, -2.2, G + 2.6]), (2.2, 2.2, 2.1)), fur, 0.45), k=0.8)  # chest
    # wet fur clumped into spikes along the spine
    for i in range(9):
        t = i / 8
        p = np.array([0.0, -2.8 + 6.6 * t, G + 4.4 + 0.5 * math.sin(math.pi * t)])
        for sx in (-1, 0, 1):
            if sx != 0 and i % 2:
                continue
            q = p + np.array([sx * 0.9, 0, -0.25 * abs(sx)])
            f.add(Cone(q, q + np.array([sx * 0.6, 0.9, 1.1 - 0.3 * abs(sx)]), 0.45, 0.34), k=0.2)
    # neck and head, raised and alert
    hc = np.array([0.0, -5.2, G + 5.6])
    f.add(Displace(Cone(np.array([0.0, -2.8, G + 3.4]), hc + np.array([0, 0.8, -0.5]), 1.7, 1.3), fur, 0.4), k=0.6)
    f.add(Displace(Ellipsoid(hc, (1.5, 1.6, 1.35)), fur, 0.3), k=0.4)
    f.add(Cone(hc + np.array([0, -0.9, -0.3]), hc + np.array([0, -2.9, -0.6]), 1.05, 0.7), k=0.35)  # muzzle
    f.add(Sphere(hc + np.array([0, -3.0, -0.45]), 0.5), k=0.15)  # nose
    f.sub(Ellipsoid(hc + np.array([0, -2.3, -1.15]), (0.75, 1.0, 0.22)), k=0.08)  # mouth line
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.95, -1.05, 0.45])
        f.add(Sphere(e, 0.38), k=0.08)  # eye
        ea = hc + np.array([sx * 0.95, 0.4, 1.0])
        f.add(Cone(ea, ea + np.array([sx * 0.45, 0.3, 1.35]), 0.6, 0.34), k=0.15)  # pricked ear
        for j in range(3):
            w0 = hc + np.array([sx * 0.7, -2.4, -0.4 - 0.15 * j])
            f.add(Cone(w0, w0 + np.array([sx * 1.0, -0.2, -0.3 + 0.3 * j]), 0.36, 0.34), k=0.05)  # whisker
    HEAD_TOP = float(hc[2] + 2.4 - H)
    # fore-legs: short, ending in little hands gripping the rock edge
    for sx in (-1, 1):
        sh = np.array([sx * 1.6, -2.6, G + 2.3])
        el = np.array([sx * 2.2, -3.8, G + 1.0])
        wr = np.array([sx * 2.1, -4.8, G + 0.35])
        f.add(Displace(Tube([sh, el, wr], [1.0, 0.75, 0.55]), fur, 0.3), k=0.4)
        _hand(f, wr, _n((sx * 0.15, -1.0, -0.25)), (0, 0, 1.0), s=0.8, curl=0.7)
    # hind legs: folded, haunch-up, paws flat
    for sx in (-1, 1):
        hp = np.array([sx * 1.9, 3.6, G + 2.4])
        kn = np.array([sx * 2.5, 1.9, G + 1.2])
        ak = np.array([sx * 2.4, 4.2, G + 0.55])
        f.add(Displace(Tube([hp, kn, ak], [1.3, 0.85, 0.55]), fur, 0.3), k=0.5)
        pc = ak + np.array([0, -1.0, -0.15])
        f.add(_FlatEllipse(pc, np.array([1.0, 0, 0]), np.array([0, 1.0, 0]), np.array([0, 0, 1.0]), 0.75, 1.2, 0.35), k=0.3)
        for o in (-0.45, 0.0, 0.45):
            t0 = pc + np.array([o, -1.0, 0])
            f.add(Cone(t0, t0 + np.array([o * 0.3, -0.6, -0.2]), 0.34, 0.33), k=0.05)
    # tail: up from the rump, over the back like a scorpion, ending in a reaching human hand
    ctrl = [np.array([0.0, 5.6, G + 3.0]), np.array([0.0, 8.2, G + 5.5]), np.array([0.0, 7.6, G + 9.6]),
            np.array([0.0, 4.4, G + 12.0]), np.array([0.0, 0.6, G + 11.6])]
    Q = spline(ctrl, 6)
    n = len(Q)
    rs = [1.0 - 0.55 * (i / (n - 1)) for i in range(n)]
    f.add(Displace(Tube(Q, rs), fur, 0.25), k=0.4)
    wr = Q[-1]
    d = _n(Q[-1] - Q[-3])
    f.add(Sphere(wr, 0.5), k=0.2)  # wrist
    _hand(f, wr, _n(d + np.array([0, -0.2, -0.35])), _n((0, 0.3, 1.0)), s=1.1, spread=1.6, curl=0.3)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Crown of the head (ear tips) above the base top."""
    return HEAD_TOP

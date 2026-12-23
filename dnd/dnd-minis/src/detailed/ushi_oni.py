"""Ushi-oni, Large, 50 mm base: the ox demon of western Japanese folklore, a monster with the horned head of
an ox on the body of a huge spider that haunts rocky coasts and river mouths, poisons with its breath and
devours fishermen. It crouches on the shore rocks at the water's edge, forelegs raised to strike, its ox head
low and lowing, horns swept forward, a fang-filled maw under its muzzle, a ruff of coarse hair round its
neck, and a ridged, bristly spider abdomen behind. A fisherman's broken oar and a fish basket lie on the
rocks.

Built directly as one signed-distance field in the 50 mm frame: a cephalothorax and a big striped
abdomen with bristle tufts and spinnerets; eight jointed legs (the front pair raised), each with a hairy
femur, knobbed joints and a hooked claw; an ox head with a broad muzzle, nostrils, heavy brow, small
fierce eyes, ears, curving ridged horns, chelicera-like fangs under the jaw; a ruff of hair locks.

Base (rocky): wet shore rocks.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Ushi-oni", "diam": 50.0, "size": "L", "height": 24.0, "color": (92, 74, 64)}
TAGS = {"category": "monster", "race": "ushi-oni", "creature_type": "monstrosity", "role": "brute",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["ox head", "spider body", "eight legs", "horns", "fangs", "hair ruff"],
        "pose": "crouched on shore rocks, forelegs raised"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=5521):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 27.0), config.vox(0.118))
    nz = Noise3(0.8, seed)
    fine = Noise3(0.3, seed + 1)
    rng = np.random.default_rng(seed)
    G = H + 0.3
    hide = lambda X, Y, Z: 0.15 * nz(X, Y, Z) + 0.06 * fine(X, Y, Z)
    rock = lambda X, Y, Z: 0.35 * nz(X * 0.6, Y * 0.6, Z * 0.6) + 0.1 * fine(X, Y, Z)
    # ---- shore rocks
    for (x, y, a, b, c, rz) in ((-2.0, 2.0, 9.0, 7.0, 3.0, 10), (9.0, -6.0, 5.0, 4.0, 2.2, -30), (-12.0, -6.0, 4.5, 3.5, 1.8, 40),
                                (12.0, 9.0, 4.0, 3.0, 2.0, 15)):
        f.add(Displace(Ellipsoid(np.array([x, y, G]), (a, b, c), rot_matrix(0, 0, rz)), rock, 0.45), k=1.0)
    # ---- cephalothorax and abdomen
    th = np.array([0.0, -1.5, G + 8.5])
    f.add(Displace(Ellipsoid(th, (5.0, 5.5, 3.4), rot_matrix(12, 0, 0)), hide, 0.22), k=0.8)
    ab = np.array([0.0, 8.8, G + 10.0])
    Ra = rot_matrix(-22, 0, 0)
    f.add(Displace(Ellipsoid(ab, (7.0, 8.0, 6.2), Ra), hide, 0.22), k=1.2)
    f.add(Cone(th + np.array([0, 4.0, 0.3]), ab - Ra @ np.array([0, 6.5, 0]), 2.6, 2.6), k=1.0)  # pedicel
    for j in range(5):  # raised transverse bands on the abdomen
        t = -0.55 + 0.3 * j
        c = ab + Ra @ np.array([0, 8.0 * t, 0])
        rr = math.sqrt(max(1 - t * t, 0.05))
        f.add(Ellipsoid(c + Ra @ np.array([0, 0, 0.2]), (7.15 * rr, 0.55, 6.3 * rr), Ra), k=0.35)
    for j in range(14):  # bristle tufts along the back
        t = rng.uniform(-0.6, 0.7)
        s = rng.uniform(-0.6, 0.6)
        p = ab + Ra @ np.array([7.0 * s * math.sqrt(1 - t * t), 8.0 * t, 6.2 * math.sqrt(max(1 - t * t - s * s, 0.05)) * 0.98])
        d = _n(p - ab + np.array([0, 2.0, 1.0]))
        f.add(Cone(p - d * 0.2, p + d * rng.uniform(1.4, 2.2), 0.42, rf(0.32)), k=0.15)
    sp = ab + Ra @ np.array([0, 8.0, -1.2])
    for sx in (-1, 0, 1):  # spinnerets
        f.add(Cone(sp + np.array([sx * 0.9, -0.6, 0.0]), sp + np.array([sx * 1.2, 0.9, -0.3]), 0.6, 0.4), k=0.3)
    # ---- eight legs: knee high, foot planted; the front pair raised to strike
    legs = [(-1, 0, (-13.5, -15.5, 12.0)), (1, 0, (13.0, -16.0, 13.0)),
            (-1, 1, (-19.0, -6.0, 0.0)), (1, 1, (19.5, -5.0, 0.0)),
            (-1, 2, (-19.0, 6.0, 0.0)), (1, 2, (18.5, 8.0, 0.0)),
            (-1, 3, (-14.0, 17.0, 0.0)), (1, 3, (13.5, 18.0, 0.0))]
    for sx, i, foot in legs:
        root = th + np.array([sx * 3.8, -3.0 + 2.2 * i, -0.4])
        ft = np.array(foot, float) + np.array([0, 0, G])
        if foot[2] == 0.0:
            ft[2] = G + 0.5
        mid = (root + ft) / 2
        knee = np.array([mid[0] * 1.08 + sx * 1.5, mid[1], max(root[2], ft[2]) + 7.0 - 1.0 * i])
        if i == 0:
            knee = root + np.array([sx * 4.0, -4.5, 7.5])
        ank = ft + (knee - ft) * 0.35 + np.array([0, 0, 1.2])
        f.add(Displace(Tube(spline([root, knee], 3), [1.5, 1.45, 1.4, 1.35, 1.3, 1.25, 1.2]), hide, 0.2), k=0.6)  # femur
        f.add(Sphere(knee, 1.35), k=0.3)
        f.add(Tube(spline([knee, ank], 3), [1.05, 1.0, 0.95, 0.92, 0.88, 0.85, 0.82]), k=0.3)  # tibia
        f.add(Sphere(ank, 0.95), k=0.2)
        f.add(Tube([ank, ft], [0.75, 0.55]), k=0.2)  # tarsus
        d = _n(ft - ank)
        claw = ft + d * 0.4 + _n(np.array([ft[0], ft[1], 0])) * 0.9 + np.array([0, 0, -0.5 if i else 0.4])
        f.add(Cone(ft, claw, 0.55, rf(0.32)), k=0.1)  # hooked claw
        for t in np.linspace(0.15, 0.85, 5):  # hairs along the femur
            p = root + (knee - root) * t
            out = _n(np.array([sx, -0.3, 0.6]))
            f.add(Cone(p + out * 1.1, p + out * 2.0 + np.array([0, 0.4, 0]), 0.36, rf(0.3)), k=0.1)
    # ---- the ox head, low and forward
    hc = th + np.array([0, -8.2, 3.2])
    Rh = rot_matrix(-18, 0, 0)
    SC = 1.3
    P = lambda v: hc + Rh @ (np.asarray(v, float) * SC)
    f.add(Displace(Ellipsoid(P((0, 0, 0.4)), (4.42, 4.29, 4.03), Rh), hide, 0.2), k=0.6)  # skull
    f.add(Displace(Ellipsoid(P((0, -3.4, -0.9)), (3.51, 3.38, 2.73), Rh), hide, 0.2), k=1.0)  # muzzle
    f.add(Ellipsoid(P((0, -5.2, -1.0)), (3.12, 1.30, 2.34), Rh), k=0.6)  # nose pad
    for sx in (-1, 1):
        f.sub(Ellipsoid(P((sx * 0.95, -6.1, -0.8)), (0.62, 0.78, 0.85), Rh @ rot_matrix(0, sx * 15, 0)), k=0.15)  # nostrils
    f.add(Torus(P((0, -6.05, -1.4)), Rh @ np.array([0, 1.0, 0]), 0.98, rf(0.4)), k=0.1)  # nose ring
    f.add(Ellipsoid(P((0, -0.9, 2.3)), (4.16, 1.69, 1.23), Rh), k=0.6)  # heavy brow
    for sx in (-1, 1):
        e = P((sx * 2.2, -2.2, 1.35))
        f.sub(Ellipsoid(e, (0.98, 0.78, 0.65), Rh), k=0.12)
        f.add(Sphere(e + Rh @ np.array([sx * 0.05, 0.26, 0]), 0.66), k=0.04)  # small fierce eye
        f.add(Ellipsoid(P((sx * 3.7, 0.6, 1.4)), (1.82, 0.72, 1.04), Rh @ rot_matrix(0, sx * 25, sx * 25)), k=0.3)  # ear
        hp = [P((sx * 2.4, 0.2, 2.8)), P((sx * 5.0, -0.2, 3.6)), P((sx * 6.3, -2.4, 5.8)), P((sx * 5.1, -5.0, 7.0))]
        Q = spline(hp, 4)
        n = len(Q)
        f.add(Tube(Q, [1.5 - 1.05 * (i / (n - 1)) for i in range(n)]), k=0.4)  # horn sweeping forward
        for i in range(1, n // 2):
            f.add(Torus(Q[i], _n(Q[i + 1] - Q[i - 1]), 1.5 - 1.05 * (i / (n - 1)), 0.16), k=0.05)  # horn ridges
    mc = P((0, -4.0, -2.6))
    f.sub(Ellipsoid(mc, (2.99, 2.34, 0.85), Rh), k=0.2)  # gaping maw
    for sx in (-1, 1):  # chelicera fangs under the jaw
        a = P((sx * 1.3, -3.2, -2.9))
        f.add(Ellipsoid(a, (0.91, 1.17, 1.04), Rh), k=0.2)
        f.add(Tube(spline([a, a + Rh @ np.array([sx * 0.26, -0.8, -1.8]), a + Rh @ np.array([-sx * 0.4, -1.7, -2.7])], 3),
                   [0.8, 0.72, 0.62, 0.55, 0.48, 0.42, rf(0.34)]), k=0.12)
    for j in range(16):  # ruff of coarse hair round the neck
        a = j * 2 * math.pi / 16
        d = np.array([math.cos(a), 0.15, math.sin(a)])
        if d[2] < -0.5:
            continue
        p0 = P((3.2 * d[0], 2.2, 3.0 * d[2]))
        p1 = p0 + np.array([d[0] * 1.8, 3.0, d[2] * 1.3 - 0.8])
        f.add(Tube(spline([p0, (p0 + p1) / 2 + np.array([0, 0, 0.4]), p1], 3), [0.75, 0.72, 0.68, 0.6, 0.52, 0.45, rf(0.35)]), k=0.25)
    HEAD_TOP = float(max(P((5.1, -5.0, 7.0))[2] + 1.0, ab[2] + 7.0) + 1.0 - H)
    # ---- a broken oar and a fish basket on the rocks
    f.add(Box(np.array([-6.0, -16.5, G + 0.25]), np.array([3.8, 0.45, 0.35]), 0.15, rot_matrix(0, 4, 18)), k=0.2)  # oar shaft
    f.add(Box(np.array([-10.3, -18.0, G + 0.2]), np.array([1.6, 0.9, 0.32]), 0.15, rot_matrix(0, 4, 18)), k=0.2)  # blade
    bc = np.array([8.0, -16.0, G + 1.6])
    f.add(Cone(bc - np.array([0, 0, 1.2]), bc + np.array([0, 0, 0.8]), 1.3, 1.7), k=0.15)
    f.sub(Cone(bc - np.array([0, 0, 0.4]), bc + np.array([0, 0, 1.6]), 0.9, 1.25), k=0.1)
    for z in (-0.6, 0.0, 0.6):
        f.add(Torus(bc + np.array([0, 0, z]), (0, 0, 1.0), 1.45 + 0.2 * z, 0.13), k=0.03)  # weave bands
    f.add(Ellipsoid(bc + np.array([0.2, -0.3, 1.0]), (0.5, 1.6, 0.45), rot_matrix(0, 30, 20)), k=0.1)  # a fish's tail over the rim
    # ---- clip to the base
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
    """Top of the horns or the abdomen, whichever is higher, above the base top."""
    return HEAD_TOP

"""Kijimuna, Medium, 25 mm base: the banyan-tree sprite of Okinawan folklore, a mischievous child-sized spirit
with a wild mane of red hair, living in old gajumaru (banyan) trees. It loves fishing and eats only the left eye of
each fish, befriends people and brings them luck, but hates octopus and chickens. It stands on a knot of banyan
roots below its tree's curtain of hanging aerial roots, holding up a fish it has just caught in one hand and a
little fishing rod in the other, grinning.

Built directly as one signed-distance field in the 25 mm frame: a banyan with a squat, braided trunk of fused
stems, a canopy limb and a curtain of aerial roots that reach the ground and take root; the Kijimuna is a skinny
child with long arms, a round belly, knobbly knees, bare feet, a huge shaggy mane of hair, a big-eyed grinning
face and a short grass skirt; it holds a fish by the tail and a bent rod with its line.

Base (rocky): a coral-stone shore with banyan roots.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.undead import Tube, spline

META = {"name": "Kijimuna", "diam": 25.0, "size": "M", "height": 20.0, "color": (150, 70, 40)}
TAGS = {"category": "monster", "race": "kijimuna", "creature_type": "fey", "role": "tree sprite",
        "weapons": [], "gear": ["fishing rod", "fish"], "armor": "none",
        "features": ["wild red hair", "child-sized", "banyan tree", "aerial roots"],
        "pose": "standing on banyan roots holding up a fish and a rod"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=2323):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.0), config.vox(0.08))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- the banyan: braided trunk of fused stems
    tb = np.array([2.5, 5.0, G - 0.3])
    for j in range(5):
        a0 = j * 2 * math.pi / 5
        P = [tb + np.array([1.6 * math.cos(a0 + 0.5 * z / 4), 1.2 * math.sin(a0 + 0.5 * z / 4), 4.0 * z]) for z in range(5)]
        f.add(Tube(spline(P, 3), [1.35 - 0.03 * i for i in range(13)]), k=0.6)
    # roots flaring over the ground
    for a in (-160, -120, -70, -20, 30, 90, 150):
        r = math.radians(a)
        d = np.array([math.cos(r), math.sin(r), 0])
        b = tb + np.array([0, 0, 2.2]) + d * 2.0
        f.add(Tube(spline([b, b + d * 2.4 + np.array([0, 0, -1.6]), b + d * 4.0 + np.array([0, 0, -2.3])], 3), [1.0, 0.85, 0.7, 0.6, 0.55, 0.5, 0.5]), k=0.4)
    # canopy limbs
    top = tb + np.array([0, 0, 14.5])
    limbs = []
    for (dx, dy, dz) in ((-8.0, -1.5, 2.6), (6.0, -2.0, 3.2), (-1.0, 3.0, 3.6)):
        e = top + np.array([dx, dy, dz])
        P = spline([top, top + np.array([dx * 0.45, dy * 0.45, dz * 0.9]), e], 3)
        f.add(Tube(P, [1.4, 1.2, 1.0, 0.9, 0.8, 0.75, 0.7]), k=0.4)
        limbs.append(P)
    # leaf clumps
    for P in limbs:
        for p in P[2::2]:
            f.add(Displace(Ellipsoid(p + np.array([0, 0, 0.9]), (1.6, 1.4, 1.1)), lambda X, Y, Z: 0.12 * nz(X * 3, Y * 3, Z * 3), 0.15), k=0.4)
    # curtain of aerial roots hanging from the left limb down to the ground
    L0 = limbs[0]
    for i, p in enumerate(L0[2:-1]):
        q = np.array([p[0] + rng.uniform(-0.3, 0.3), p[1] + rng.uniform(-0.3, 0.3), G - 0.2])
        if math.hypot(q[0], q[1]) > R_top - 1.0:
            continue
        f.add(Tube(spline([p, (p + q) / 2 + np.array([0.2, 0, 0]), q], 2), [0.42, 0.4, 0.4, 0.42, 0.55]), k=0.15)
    for p in limbs[1][3:-1:2]:
        q = np.array([p[0], p[1], G - 0.2])
        if math.hypot(q[0], q[1]) < R_top - 1.0:
            f.add(Tube(spline([p, (p + q) / 2, q], 2), [0.42, 0.4, 0.4, 0.42, 0.55]), k=0.15)
    # ---- the Kijimuna: a skinny child with a huge red mane
    root = np.array([-1.5, -2.5, G])
    f.add(Ellipsoid(root + np.array([0, 0.5, 0.5]), (2.2, 1.8, 0.9)), k=0.5)  # knot of roots it stands on
    hip = root + np.array([0, 0, 5.3])
    for sx in (-1, 1):
        ft = root + np.array([sx * 0.9, -0.2, 1.05])
        kn = hip + np.array([sx * 1.0, -0.5, -2.2])
        f.add(Tube([hip + np.array([sx * 0.5, 0, 0]), kn, ft], [0.55, 0.4, 0.38]), k=0.2)
        f.add(Sphere(kn, 0.48), k=0.15)  # knobbly knee
        f.add(Ellipsoid(ft + np.array([sx * 0.1, -0.5, -0.15]), (0.45, 0.85, 0.32)), k=0.15)  # bare foot
    f.add(Ellipsoid(hip + np.array([0, -0.2, 1.1]), (1.25, 1.1, 1.5)), k=0.5)  # round belly
    ch = hip + np.array([0, 0.1, 2.6])
    f.add(Ellipsoid(ch, (1.2, 0.85, 1.1)), k=0.5)
    for j in range(14):  # short grass skirt
        a = j * 2 * math.pi / 14
        p = hip + np.array([1.2 * math.cos(a), 1.05 * math.sin(a), 0.3])
        f.add(Cone(p, p + np.array([0.6 * math.cos(a), 0.5 * math.sin(a), -1.6]), 0.36, rf(0.25)), k=0.1)
    # long arms: right holds up a fish, left a little bent rod
    for sx in (-1, 1):
        sh = ch + np.array([sx * 1.15, 0, 0.6])
        if sx < 0:
            el = sh + np.array([-1.2, -0.6, 0.6])
            hd = el + np.array([0.0, -0.6, 2.2])
        else:
            el = sh + np.array([0.9, -0.8, -1.4])
            hd = el + np.array([0.3, -1.4, 0.4])
        f.add(Tube([sh, el, hd], [0.45, 0.36, 0.35]), k=0.2)
        f.add(Sphere(hd, 0.45), k=0.12)
        if sx < 0:
            fh = hd + np.array([0, 0, 0.3])  # fish held up by the tail
            f.add(Cone(fh, fh + np.array([-0.2, -0.2, -0.3]), 0.25, rf(0.25)), k=0.05)
            for t, w in ((0.6, 0.35), (1.4, 0.55), (2.2, 0.6), (2.9, 0.45)):
                f.add(Ellipsoid(fh + np.array([-0.2 * t / 3, -0.2, -0.3 - t]), (w * 0.55, w, 0.55)), k=0.25)
            f.add(Cone(fh + np.array([-0.2, -0.2, -0.1]), fh + np.array([-0.2, -0.2, 0.8]), 0.55, rf(0.3)), k=0.08)  # tail fin
            f.sub(Sphere(fh + np.array([-0.3, -0.75, -3.0]), 0.15 if rf(0.15) == 0.15 else 0.18), k=0.02)  # the eye
        else:
            rt = hd + np.array([1.6, -1.6, 3.6])
            f.add(Tube(spline([hd + np.array([-0.3, 0.3, -0.6]), hd + (rt - hd) * 0.55 + np.array([0, 0, 0.3]), rt], 2), [0.32, 0.3, 0.3, 0.3, 0.3]), k=0.08)  # bent rod
            f.add(Tube([rt, np.array([rt[0] + 0.3, rt[1] - 0.2, G - 0.2])], [0.3, 0.32]), k=0.05)  # taut line down to the water's edge
    # head with an enormous shaggy red mane
    hc = ch + np.array([0, -0.2, 2.4])
    f.add(Tube([ch + np.array([0, 0, 0.8]), hc], [0.6, 0.6]), k=0.3)
    f.add(Ellipsoid(hc, (1.25, 1.2, 1.25)), k=0.3)
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.45, -1.0, 0.2])
        f.add(Sphere(e, 0.33), k=0.04)  # big eyes
        f.sub(Sphere(e + np.array([0, -0.25, 0]), 0.16 if rf(0.16) == 0.16 else 0.18), k=0.02)
    f.add(Sphere(hc + np.array([0, -1.2, -0.15]), 0.22), k=0.08)  # nose
    f.sub(Ellipsoid(hc + np.array([0, -1.15, -0.6]), (0.55, 0.3, 0.12 if rf(0.12) == 0.12 else 0.2)), k=0.05)  # grin
    mane = 0
    n_h = 60
    for j in range(n_h):  # Fibonacci-spread shaggy locks, leaving the face clear
        zc = 1 - 2 * (j + 0.5) / n_h
        a = j * math.pi * (3 - math.sqrt(5))
        rr = math.sqrt(1 - zc * zc)
        d = np.array([rr * math.cos(a), rr * math.sin(a), zc])
        if zc < -0.35 or (d[1] < -0.35 and zc < 0.55):
            continue
        p = hc + d * 0.95
        out = _n(d + np.array([0, 0.15, -0.35]))
        L = 1.5 + 0.4 * ((j * 7) % 3) / 2
        f.add(Tube(spline([p, p + out * L * 0.5 + np.array([0, 0, 0.2]), p + out * L], 2), [0.6, 0.55, 0.48, 0.4, rf(0.32)]), k=0.25)
    HEAD_TOP = float(top[2] + 5.2 - H)
    # ---- coral stones on the shore
    for (x, y, s) in ((7.5, -4.5, 1.1), (-7.5, -4.0, 0.9), (4.0, -8.6, 0.85)):
        f.add(Displace(Ellipsoid(np.array([x, y, G + 0.1]), (s * 1.2, s, s * 0.7)), lambda X, Y, Z: 0.12 * nz(X * 5, Y * 5, Z * 5), 0.15), k=0.2)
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
    """Top of the banyan canopy above the base top."""
    return HEAD_TOP

"""Sagari, Medium, 25 mm base: the hanging horse head of Japanese (Kyushu) folklore, the spirit of a horse that died
by the roadside, which hangs as a bare horse's head from the branches of an enoki tree, neighing and swinging down
at travellers who pass beneath at night, bringing fever to any who see it. A gnarled roadside hackberry leans over a
country path, and from a low branch the horse's head dangles by a tangle of its own mane, mouth open in a scream,
its eyes rolling; a toppled straw sandal and a broken rope halter lie on the path below.

Built directly as one signed-distance field in the 25 mm frame: a twisted enoki trunk with bark ridges, exposed
roots and two spreading limbs with leaf clusters; the horse's head hanging upside-down-ish from a limb on a twisted
rope of mane: a long skull with flared nostrils, a gaping mouth with teeth, a rolling eye, laid-back ears and a
ragged neck stump trailing tendrils of mane; a waraji sandal, a rope halter and a jizo-like roadside stone marker.

Base (earth): a country path.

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

META = {"name": "Sagari", "diam": 25.0, "size": "M", "height": 19.0, "color": (110, 90, 70)}
TAGS = {"category": "monster", "race": "sagari", "creature_type": "undead", "role": "roadside spirit",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["hanging horse head", "enoki tree", "screaming"],
        "pose": "dangling from a tree branch by its mane"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=5353):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.0), config.vox(0.08))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- gnarled enoki trunk leaning over the path
    tb = np.array([6.0, 5.5, G - 0.4])
    T = spline([tb, tb + np.array([-0.6, -0.4, 5.0]), tb + np.array([-1.8, -1.2, 10.0]), tb + np.array([-2.4, -1.6, 14.0])], 4)
    f.add(Displace(Tube(T, np.linspace(2.1, 1.3, len(T)).tolist()), lambda X, Y, Z: 0.18 * nz(X * 2.5, Y * 2.5, Z * 0.7), 0.22), k=0.3)
    for a in (-160, -100, -40, 20, 80, 140):  # exposed roots
        r = math.radians(a)
        d = np.array([math.cos(r), math.sin(r), 0])
        b = tb + np.array([0, 0, 1.6]) + d * 1.6
        f.add(Tube(spline([b, b + d * 1.8 + np.array([0, 0, -1.2]), b + d * 3.0 + np.array([0, 0, -1.8])], 2), [0.85, 0.7, 0.55, 0.5, 0.45]), k=0.3)
    # two spreading limbs: the long one reaches out over the path
    top = T[-1]
    L1 = spline([T[-4], T[-4] + np.array([-3.0, -2.5, 1.5]), T[-4] + np.array([-7.0, -5.0, 1.8]), T[-4] + np.array([-9.5, -6.2, 0.8])], 4)
    f.add(Tube(L1, np.linspace(1.1, 0.5, len(L1)).tolist()), k=0.3)
    L2 = spline([top, top + np.array([1.0, 1.2, 2.0]), top + np.array([2.2, 1.4, 3.6])], 3)
    f.add(Tube(L2, np.linspace(1.0, 0.6, len(L2)).tolist()), k=0.3)
    for P in (L1, L2):
        for p in P[3::3]:
            f.add(Displace(Ellipsoid(p + np.array([0, 0, 0.9]), (1.5, 1.3, 0.9)), lambda X, Y, Z: 0.12 * nz(X * 3, Y * 3, Z * 3), 0.15), k=0.4)
    # ---- the horse head dangling from the long limb by a rope of mane
    hang = L1[int(len(L1) * 0.62)]
    hc = hang + np.array([0.2, -0.3, -6.2])
    R_ = spline([hang, hang + np.array([0.3, 0.0, -1.4]), hang + np.array([-0.2, -0.2, -2.8]), hc + np.array([0, 0.9, 1.6])], 3)
    f.add(Tube(R_, [0.45] * len(R_)), k=0.1)  # twisted mane rope
    for i in range(1, len(R_) - 1, 2):
        f.add(Torus(R_[i], _n(R_[i + 1] - R_[i - 1]), 0.42, 0.14 if rf(0.14) == 0.14 else 0.18), k=0.02)  # twists
    # long skull angled nose-down, facing the viewer
    ax = _n(np.array([0.1, -0.8, -0.6]))
    up = _n(np.cross(np.cross(ax, np.array([0, 0, 1.0])), ax))
    side = _n(np.cross(ax, up))
    rot = np.stack([side, ax, up], 1)
    f.add(Ellipsoid(hc, (1.15, 1.6, 1.25), rot), k=0.3)  # cranium / jowls
    mz = hc + ax * 2.6
    f.add(Tube([hc + ax * 0.6, mz], [1.0, 0.7]), k=0.5)  # long face
    f.add(Ellipsoid(mz + ax * 0.2 + up * 0.05, (0.8, 0.6, 0.7), rot), k=0.25)  # muzzle
    for s in (-1, 1):
        f.sub(Ellipsoid(mz + ax * 0.6 + side * s * 0.35 + up * 0.2, (0.18, 0.2, 0.25), rot), k=0.03)  # flared nostrils
        e = hc + side * s * 0.95 + ax * 0.3 + up * 0.4
        f.add(Sphere(e, 0.32), k=0.04)  # rolling eyes
        f.sub(Sphere(e + side * s * 0.15 + up * 0.18, 0.13 if rf(0.13) == 0.13 else 0.15), k=0.02)
        f.add(Cone(hc - ax * 0.6 + side * s * 0.6 + up * 1.0, hc - ax * 1.8 + side * s * 0.9 + up * 1.2, 0.38, rf(0.2)), k=0.1)  # laid-back ears
    f.sub(Box(mz - up * 0.55 + ax * 0.05, (0.55, 1.0, 0.18), 0.05, rot), k=0.04)  # gaping mouth
    for j in range(4):
        x = -0.3 + 0.2 * j
        f.add(Box(mz - up * 0.32 + ax * (0.6 - 0.02 * j) + side * x, (0.08 if rf(0.08) == 0.08 else 0.15, 0.12 if rf(0.12) == 0.12 else 0.15, 0.13), 0.03, rot), k=0.01)  # teeth
    f.add(Ellipsoid(mz - up * 0.85 - ax * 0.4, (0.55, 1.0, 0.3), rot), k=0.15)  # dropped lower jaw
    # ragged neck stump trailing tendrils of mane
    nk = hc - ax * 1.3
    for j in range(7):
        a = j * 2 * math.pi / 7
        d = side * math.cos(a) + up * math.sin(a)
        p = nk + d * 0.7
        f.add(Tube(spline([p, p - ax * 0.6 + d * 0.3 + np.array([0, 0, -0.4]), p - ax * 0.8 + d * 0.4 + np.array([0, 0, -1.6 - 0.3 * (j % 3)])], 2),
                   [0.4, 0.38, 0.35, 0.32, rf(0.28)]), k=0.12)
    for j in range(5):  # forelock and mane hanging off the poll
        p = hc - ax * 0.9 + up * 1.0 + side * (j - 2) * 0.3
        f.add(Tube(spline([p, p + up * 0.3 + ax * 0.6, p + ax * 1.2 + np.array([0, 0, -0.8])], 2), [0.36, 0.34, 0.32, 0.3, rf(0.28)]), k=0.1)
    HEAD_TOP = float(max(p[2] for p in L2) + 1.4 - H)
    # ---- the path below: a waraji sandal, a broken halter, a stone marker
    f.add(Box(np.array([-3.0, -6.0, G + 0.25]), (0.7, 1.4, 0.25), 0.15, rot_matrix(0, 0, 25)), k=0.05)  # sandal
    f.add(Torus(np.array([-3.0, -6.0, G + 0.55]), (0.4, 0, 1), 0.5, 0.15 if rf(0.15) == 0.15 else 0.18), k=0.02)
    f.add(Tube(spline([np.array([1.0, -8.0, G + 0.3]), np.array([2.4, -7.0, G + 0.3]), np.array([3.0, -8.4, G + 0.3]), np.array([4.6, -7.6, G + 0.3])], 2), [0.32] * 9), k=0.03)  # halter rope
    sm = np.array([-7.2, 3.5, G])
    f.add(Box(sm + np.array([0, 0, 2.0]), (0.8, 0.6, 2.2), 0.3), k=0.1)  # roadside stone marker
    f.add(Cone(sm + np.array([0, 0, 4.0]), sm + np.array([0, 0, 4.9]), 0.95, 0.35), k=0.1)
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
    base, _ = textured_base(META["diam"], "earth", seed=seed)
    return base + m


def measure_height(m):
    """Top of the tree's canopy above the base top."""
    return HEAD_TOP

"""Tsurube-otoshi, Medium, 25 mm base: the well-bucket drop of Japanese folklore, a huge disembodied head
that lurks in the crown of a tall roadside tree and drops down on a rope of its own hair, like a bucket
falling into a well, onto travellers passing beneath, to snatch them up or eat them. Shown hanging from a
crooked pine branch by its long, twisted hair, swinging down toward the road with a wild-eyed grin full of
teeth. A traveller's straw hat lies dropped on the roots below.

Built directly as one signed-distance field in the 25 mm frame: a gnarled pine trunk with plated bark,
buttress roots and a crooked branch with needle tufts; a big head (brow, wild eyes, bulbous nose, wide
grinning mouth with teeth, ears, jowls) on a rope of hair locks twisted round each other and the branch;
a few loose locks flying.

Base (earth): a forest road under the tree.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Tsurube-otoshi", "diam": 25.0, "size": "M", "height": 21.0, "color": (150, 120, 96)}
TAGS = {"category": "monster", "race": "tsurube-otoshi", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["giant head", "hangs by its hair", "grinning teeth", "lurks in trees"],
        "pose": "dropping from a pine branch on a rope of hair"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=6619):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 24.5), config.vox(0.07))
    nz = Noise3(0.5, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    bark = lambda X, Y, Z: 0.13 * nz(X * 1.4, Y * 1.4, Z * 0.5) + 0.05 * nz(X * 4, Y * 4, Z * 4)
    # ---- crooked pine trunk with buttress roots
    tc = np.array([5.6, 5.0])
    trunk = spline([np.array([tc[0], tc[1], G - 0.5]), np.array([tc[0] - 0.3, tc[1] + 0.2, G + 7.0]),
                    np.array([tc[0] + 0.4, tc[1] - 0.3, G + 14.0]), np.array([tc[0] - 0.2, tc[1] + 0.3, G + 20.6])], 5)
    nT = len(trunk)
    f.add(Displace(Tube(trunk, [2.1 - 0.9 * i / (nT - 1) for i in range(nT)]), bark, 0.18), k=0.3)
    for a in (-150, -80, -10, 60, 140):
        r = math.radians(a + rng.uniform(-10, 10))
        d = np.array([math.cos(r), math.sin(r), 0])
        p0 = np.array([tc[0], tc[1], G + 2.4]) + d * 1.4
        L = rng.uniform(3.0, 4.6)
        Q = spline([p0, p0 + d * L * 0.5 + np.array([0, 0, -1.7]), p0 + d * L + np.array([0, 0, -2.5])], 3)
        f.add(Displace(Tube(Q, [1.0, 0.85, 0.7, 0.55, 0.45, 0.4, 0.36]), bark, 0.15), k=0.7)
    # crooked branch reaching out over the road
    br = spline([np.array([tc[0] - 0.3, tc[1], G + 16.5]), np.array([2.0, 3.2, G + 18.3]), np.array([-1.5, 0.6, G + 18.0]),
                 np.array([-4.6, -1.0, G + 19.2])], 4)
    nB = len(br)
    f.add(Displace(Tube(br, [1.05 - 0.55 * i / (nB - 1) for i in range(nB)]), bark, 0.12), k=0.4)
    for (p, s) in ((br[-1], 1.0), (br[nB // 2], 0.8), (trunk[-1], 1.1)):  # needle tufts
        for j in range(9):
            a = j * 2 * math.pi / 9 + rng.uniform(-0.2, 0.2)
            d = _n(np.array([math.cos(a), math.sin(a), rng.uniform(0.1, 0.6)]))
            f.add(Cone(p, p + d * rng.uniform(1.6, 2.3) * s, rf(0.32), rf(0.27)), k=0.08)
    # ---- the head on its rope of hair
    hook = br[int(nB * 0.62)]
    hc = np.array([-1.6, -1.6, G + 8.6])
    Rh = rot_matrix(-8, 0, 10)
    HS = 3.2
    f.add(Ellipsoid(hc, np.array([1.0, 0.92, 1.12]) * HS, Rh), k=0.3)  # cranium
    f.add(Ellipsoid(hc + Rh @ np.array([0, -0.7, -1.9]), np.array([0.92, 0.75, 0.62]) * HS, Rh), k=0.8)  # jowls and jaw
    F = lambda x, y, z: hc + Rh @ np.array([x, y, z])
    fy = -0.92 * HS
    f.add(Ellipsoid(F(0, fy + 0.35, 1.25), (2.7, 0.75, 0.55), Rh @ rot_matrix(-10, 0, 0)), k=0.3)  # brow
    for sx in (-1, 1):
        e = F(sx * 1.2, fy + 0.35, 0.45)
        f.sub(Ellipsoid(e, (0.85, 0.6, 0.62), Rh), k=0.12)  # socket
        f.add(Sphere(e + Rh @ np.array([0, 0.25, 0]), 0.62), k=0.04)  # bulging eye
        f.sub(Sphere(e + Rh @ np.array([-sx * 0.1, -0.33, -0.08]), 0.22 if rf(0.22) == 0.22 else rf(0.22)), k=0.03)  # pupil
        f.add(Ellipsoid(F(sx * 3.05, -0.1, 0.0), (0.42, 0.85, 1.15), Rh), k=0.25)  # ear
        f.add(Ellipsoid(F(sx * 1.75, fy + 0.55, -0.85), (0.95, 0.6, 0.75), Rh), k=0.4)  # cheek
    f.add(Ellipsoid(F(0, fy - 0.2, -0.35), (0.75, 0.7, 0.8), Rh), k=0.3)  # bulbous nose
    for sx in (-1, 1):
        f.sub(Sphere(F(sx * 0.32, fy - 0.55, -0.85), 0.22), k=0.04)  # nostrils
    # wide grin with teeth
    mc = F(0, fy + 0.35, -1.85)
    f.sub(Ellipsoid(mc, (2.2, 1.0, 0.75), Rh), k=0.12)
    for row, dz in ((1, 0.42), (-1, -0.42)):
        for x in np.linspace(-1.6, 1.6, 6):
            zc = dz + row * 0.12 * (x / 1.7) ** 2  # the grin curves up at the corners
            f.add(Box(mc + Rh @ np.array([x, 0.3 - 0.25 * abs(x) / 1.7, zc - 0.06 * row]), np.array([0.28, 0.3, 0.3]), 0.08, Rh), k=0.04)
    for sx in (-1, 1):
        f.add(Ellipsoid(mc + Rh @ np.array([sx * 2.15, 0.15, 0.25]), (0.45, 0.4, 0.35), Rh), k=0.15)  # grin corners
    # rope of hair: locks from the crown twisted together up to the branch, wrapped round it
    crown = F(0, 0.3, 0.98 * HS)
    for j in range(6):
        a0 = j * math.pi / 3
        pts = []
        for t in np.linspace(0, 1, 9):
            c = crown + (hook - crown) * t
            rr = (0.95 - 0.55 * t) * (1.0 if t < 0.92 else 1.6)
            a = a0 + t * 2.6 * math.pi
            pts.append(c + np.array([rr * math.cos(a), rr * math.sin(a), 0]) + np.array([0, 0, -0.3 * (1 - t) ** 2]))
        f.add(Tube(spline(pts, 3), [0.42] * 25), k=0.12)
    f.add(Torus(hook, _n(br[int(nB * 0.62) + 1] - br[int(nB * 0.62) - 1]), 0.95, 0.4), k=0.15)  # wrap round the branch
    for j in range(10):  # wild locks spilling from the crown over the head
        a = j * 2 * math.pi / 10 + rng.uniform(-0.2, 0.2)
        d = np.array([math.cos(a), math.sin(a), 0])
        if d[1] < -0.6:
            continue  # keep the face clear
        p0 = crown + d * 0.9 + np.array([0, 0, -0.3])
        p1 = hc + Rh @ (d * HS * 1.02 + np.array([0, 0, 0.8]))
        p2 = hc + Rh @ (d * HS * 1.1 + np.array([0, 0, -1.4])) + d * rng.uniform(0.2, 0.8)
        f.add(Tube(spline([p0, p1, p2], 4), [0.5, 0.5, 0.48, 0.45, 0.42, 0.4, 0.38, 0.36, rf(0.32), rf(0.3)]), k=0.18)
    HEAD_TOP = float(max(p[2] for p in trunk) + 2.8 - H)
    # ---- the traveller's dropped straw hat
    kc = np.array([-4.2, -7.4, G + 0.35])
    kn = _n(np.array([0.25, -0.2, 1.0]))
    ku = _n(np.cross(kn, np.array([0, 1.0, 0])))
    kv = _n(np.cross(kn, ku))
    f.add(_FlatEllipse(kc, ku, kv, kn, 2.8, 2.8, 0.32), k=0.1)
    f.add(Cone(kc, kc + kn * 1.4, 1.6, 0.3), k=0.2)
    for r in (1.0, 1.8, 2.5):
        f.add(Torus(kc + kn * 0.3, kn, r, 0.12), k=0.03)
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
    """Top of the pine's crown tuft above the base top."""
    return HEAD_TOP

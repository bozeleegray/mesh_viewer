"""Ubume, Medium, 25 mm base: the birthing ghost of Japanese folklore, the spirit of a woman who died in childbirth,
who waits at river crossings at night, holding out her swaddled baby and begging passers-by to hold it for a moment;
the child grows heavier and heavier in the arms of whoever takes it. She stands at the edge of a stream
by a little plank bridge, stooped, in a white burial kimono with its skirt trailing in rippling shallows, long hair hanging
loose, holding the swaddled infant out toward the viewer.

Built directly as one signed-distance field in the 25 mm frame: a stooped ghost woman in a white kimono with the
left-over-right burial fold, a hitai-kakushi triangular headband, a trailing ragged skirt dissolving into the
water, long straight hair falling forward over her shoulders and down her back, a gaunt sorrowful face, thin arms
holding out the swaddled baby with its tiny face; ripple rings and stones, a plank footbridge on posts, reeds,
and a stone jizo marker.

Base (rocky): a riverbank.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Ubume", "diam": 25.0, "size": "M", "height": 17.0, "color": (215, 215, 205)}
TAGS = {"category": "monster", "race": "ubume", "creature_type": "undead", "role": "ghost",
        "weapons": [], "gear": ["swaddled infant"], "armor": "none",
        "features": ["burial kimono", "triangular headband", "long loose hair", "river crossing"],
        "pose": "standing in a stream holding out her baby"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=3737):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 18.0), config.vox(0.075))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- stream: a water slab across the base with ripples and stones
    W = G + 0.1

    def water(X, Y, Z):
        band = np.abs(Y - 0.3 * X - 0.5) - 5.5
        return np.maximum(np.maximum(Z - W - 0.08 * np.sin(X * 2.2 + Y * 0.8), (G - 0.6) - Z), band)

    for (x, y, s) in ((6.5, -2.0, 0.9), (-7.0, -1.5, 0.8), (3.5, 4.0, 0.7)):
        f.add(Displace(Ellipsoid(np.array([x, y, W]), (s * 1.3, s, s * 0.8)), lambda X, Y, Z: 0.1 * nz(X * 4, Y * 4, Z * 4), 0.12), k=0.15)
    # ---- the plank bridge on posts, at the side
    for (x, y) in ((6.2, -6.5), (8.4, -6.5), (8.4, 4.5), (6.2, 4.5)):
        f.add(Tube([np.array([x, y, G - 0.4]), np.array([x, y, G + 3.0])], [0.45, 0.45]), k=0.05)
    f.add(Box(np.array([7.3, -1.0, G + 3.2]), (1.6, 6.0, 0.35), 0.08), k=0.03)  # deck
    for j in range(9):  # plank seams
        f.sub(Box(np.array([7.3, -6.0 + 1.25 * j, G + 3.55]), (1.7, 0.08 if rf(0.08) == 0.08 else 0.15, 0.12), 0.02), k=0.01)
    # reeds on the far bank
    for j in range(6):
        b = np.array([-7.5 + 1.0 * j, 6.5 - 0.3 * j, G - 0.2])
        f.add(Cone(b, b + np.array([0.3 * ((-1) ** j), 0.4, 4.0 + 0.6 * (j % 3)]), 0.38, rf(0.25)), k=0.08)
    # stone jizo marker on the near bank
    jz = np.array([-6.8, -6.5, G])
    f.add(Ellipsoid(jz + np.array([0, 0, 1.2]), (0.95, 0.8, 2.0)), k=0.2)
    f.add(Sphere(jz + np.array([0, -0.1, 3.4]), 0.75), k=0.2)
    f.add(Ellipsoid(jz + np.array([0, -0.5, 2.6]), (0.85, 0.4, 0.45)), k=0.1)  # red bib
    # ---- the ghost woman, stooped, in a white burial kimono trailing into the water
    c = np.array([-0.6, 0.6])
    f.add(Dress((c[0], c[1], G), 1.45, 1.25, G + 7.0, G + 0.2, flare=0.22, folds=(0.25, 11), hem_amp=0.3, bead=0.25,
                ragged=0.4, seed=seed), k=0.3)
    tc = np.array([c[0], c[1] - 0.3, G + 8.4])
    f.add(Ellipsoid(tc, (1.45, 1.15, 1.8), rot_matrix(18, 0, 0)), k=0.6)  # stooped torso
    f.add(Torus(np.array([c[0], c[1] - 0.05, G + 6.9]), np.array([0, 0.2, 1.0]), 1.45, 0.35), k=0.2)  # thin obi
    # left-over-right burial collar
    f.add(Tube([tc + np.array([-0.7, -0.7, 1.4]), tc + np.array([0.25, -1.15, 0.2]), tc + np.array([0.5, -1.15, -1.2])], [0.22, 0.22, 0.22]), k=0.1)
    f.add(Tube([tc + np.array([0.7, -0.7, 1.4]), tc + np.array([-0.1, -1.05, 0.5])], [0.22, 0.22]), k=0.1)
    # gaunt head bowed forward, triangular headband
    hc = tc + np.array([0, -1.25, 2.4])
    f.add(Tube([tc + np.array([0, -0.4, 1.4]), hc + np.array([0, 0.3, -0.5])], [0.6, 0.55]), k=0.3)
    f.add(Ellipsoid(hc, (1.0, 1.1, 1.25), rot_matrix(15, 0, 0)), k=0.3)
    f.add(Func(lambda X, Y, Z: np.maximum(np.maximum(np.abs(Y - (hc[1] - 0.95)) - 0.3, np.abs(X - hc[0]) + 0.8 * (Z - (hc[2] + 0.45)) - 0.5), (hc[2] + 0.25) - Z),
               hc - 1.5, hc + 1.5), k=0.08)  # hitai-kakushi
    for sx in (-1, 1):
        f.sub(Ellipsoid(hc + np.array([sx * 0.38, -1.0, 0.05]), (0.25, 0.2, 0.14 if rf(0.14) == 0.14 else 0.18)), k=0.05)  # downcast eyes
    f.add(Cone(hc + np.array([0, -1.05, 0.0]), hc + np.array([0, -1.25, -0.35]), 0.2, rf(0.2)), k=0.08)  # nose
    # long straight hair falling forward over the shoulders and down the back
    for j in range(13):
        a = math.radians(-170 + 340 * j / 12)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = hc + d * 0.85 + np.array([0, 0.1, 0.55])
        front = abs(a) > math.radians(110)
        if front:
            continue
        drop = 4.2 if not front else 3.6
        Q = spline([p, p + d * 0.6 + np.array([0, 0.1 if not front else -0.2, -1.4]), p + d * 0.8 + np.array([0, 0.25 if not front else -0.7, -drop])], 2)
        f.add(Tube(Q, [0.42, 0.42, 0.4, 0.38, 0.36]), k=0.2)
    # thin arms holding out the swaddled baby
    bb = tc + np.array([0, -3.4, -0.2])
    for sx in (-1, 1):
        sh = tc + np.array([sx * 1.3, -0.2, 1.0])
        el = sh + np.array([sx * 0.5, -1.2, -1.3])
        hd = bb + np.array([sx * 0.9, 0.3, -0.4])
        f.add(Tube([sh, el], [0.6, 0.55]), k=0.25)
        f.add(Ellipsoid(el + np.array([0, 0.25, -0.6]), (0.55, 0.7, 0.9)), k=0.25)  # hanging sleeve
        f.add(Tube([el, hd], [0.36, 0.3]), k=0.12)
        f.add(Sphere(hd, 0.33), k=0.08)
    f.add(Ellipsoid(bb, (1.15, 0.8, 0.85), rot_matrix(0, 15, 0)), k=0.15)  # swaddle
    for t in (-0.4, 0.2):
        f.add(Torus(bb + np.array([t, 0, 0]), (1, 0, 0.25), 0.8, 0.12 if rf(0.12) == 0.12 else 0.16), k=0.03)  # wrapping folds
    bh = bb + np.array([-1.0, -0.15, 0.35])
    f.add(Sphere(bh, 0.55), k=0.15)  # baby's head
    f.add(Torus(bh + np.array([0.1, 0, 0]), (1, 0, 0), 0.5, 0.15 if rf(0.15) == 0.15 else 0.2), k=0.05)  # hood rim
    f.sub(Sphere(bh + np.array([-0.15, -0.5, 0.05]), 0.12 if rf(0.12) == 0.12 else 0.15), k=0.02)  # tiny mouth
    HEAD_TOP = float(hc[2] + 1.5 - H)
    # ---- ripples round her skirt
    for (r, z) in ((2.3, W), (3.0, W - 0.05)):
        f.add(Torus(np.array([c[0], c[1], z]), (0, 0, 1), r, 0.3), k=0.1)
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
    """Top of her head above the base top."""
    return HEAD_TOP

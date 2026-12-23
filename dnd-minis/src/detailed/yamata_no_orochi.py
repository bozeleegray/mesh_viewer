"""Yamata no Orochi, Large, 50 mm base: the eight-headed, eight-tailed great serpent of the Kojiki, whose body spanned
eight valleys and eight hills, with moss and cypress growing on its back and a belly bloody and inflamed, slain by the
storm god Susanoo after he set out eight vats of strong sake and cut it apart while it slept drunk. Its great coiled
body heaves on a rocky hillside, eight necks rising and weaving, each ending in a horned, fanged dragon-serpent head,
some dipping into the eight sake vats ringing it, moss and little cypress trees on its back.

Built directly as one signed-distance field in the 50 mm frame: a massive coiled body with dorsal ridge plates and
moss and little cypress trees growing on it, belly scutes; eight necks rising in different arcs to eight heads, each
with a long snout, brow ridges with backswept horns, slit eyes, an open fanged jaw and a forked tongue; tails
trailing; eight wooden sake vats (some with heads drinking from them) round the base.

Base (rocky): a hillside.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Yamata no Orochi", "diam": 50.0, "size": "L", "height": 30.0, "color": (90, 100, 70)}
TAGS = {"category": "monster", "race": "yamata_no_orochi", "creature_type": "dragon", "role": "great serpent",
        "weapons": [], "gear": ["sake vats"], "armor": "none",
        "features": ["eight heads", "eight tails", "scales", "moss and trees on its back", "sake vats"],
        "pose": "coiled on a hillside, eight heads weaving and drinking"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _head(f, p, fwd, s, rf):
    """A horned, fanged serpent-dragon head at p looking along fwd."""
    fwd = _n(fwd)
    side = _n(np.cross(fwd, np.array([0, 0, 1.0])))
    up = _n(np.cross(side, fwd))
    rot = np.stack([side, fwd, up], 1)
    f.add(Ellipsoid(p, (1.3 * s, 1.6 * s, 1.0 * s), rot), k=0.3)  # skull
    f.add(Ellipsoid(p + fwd * 1.8 * s + up * 0.1 * s, (0.8 * s, 1.4 * s, 0.55 * s), rot), k=0.3)  # upper snout
    f.add(Ellipsoid(p + fwd * 1.5 * s - up * 0.75 * s, (0.7 * s, 1.3 * s, 0.35 * s), rot_matrix(0, 0, 0) @ rot), k=0.2)  # open lower jaw
    for sx in (-1, 1):
        f.add(Ellipsoid(p + side * sx * 0.75 * s + fwd * 0.5 * s + up * 0.6 * s, (0.35 * s, 0.8 * s, 0.3 * s), rot), k=0.1)  # brow ridge
        f.sub(Ellipsoid(p + side * sx * 0.95 * s + fwd * 0.6 * s + up * 0.35 * s, (0.12, 0.3 * s, 0.15), rot), k=0.02)  # slit eye
        hb = p + side * sx * 0.6 * s + up * 0.7 * s - fwd * 0.4 * s
        f.add(Tube(spline([hb, hb - fwd * 1.0 * s + up * 0.6 * s + side * sx * 0.3 * s, hb - fwd * 2.0 * s + up * 0.5 * s + side * sx * 0.4 * s], 2),
                   [0.45 * s, 0.38 * s, 0.32 * s, 0.28, rf(0.22)]), k=0.05)  # backswept horn
        f.add(Cone(p + fwd * 2.6 * s + side * sx * 0.45 * s - up * 0.2 * s, p + fwd * 2.6 * s + side * sx * 0.45 * s - up * 0.8 * s, 0.25, rf(0.15)), k=0.02)  # fangs
    tg = p + fwd * 2.0 * s - up * 0.45 * s
    f.add(Tube([tg, tg + fwd * 1.6 * s - up * 0.3 * s], [0.28, 0.26]), k=0.03)  # forked tongue
    for sx in (-1, 1):
        f.add(Cone(tg + fwd * 1.6 * s - up * 0.3 * s, tg + fwd * 2.1 * s - up * 0.35 * s + side * sx * 0.35 * s, 0.26, rf(0.15)), k=0.02)


def build(seed=9797):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 32.0), config.vox(0.12))
    nz = Noise3(0.6, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- hillside rocks
    f.add(Displace(Ellipsoid(np.array([0, 4.0, G - 0.5]), (16.0, 13.0, 3.5)), lambda X, Y, Z: 0.5 * nz(X * 0.6, Y * 0.6, Z * 0.6), 0.6), k=0.5)
    T = G + 2.6
    # ---- the massive coiled body
    coil = []
    for i in range(30):
        t = i / 29
        a = 2 * math.pi * 1.25 * t + 0.5
        r = 10.5 - 5.0 * t
        coil.append(np.array([r * math.cos(a), 4.0 + r * math.sin(a) * 0.8, T + 1.5 + 2.5 * t]))
    body = spline(coil, 2)
    nb = len(body)
    f.add(Displace(Tube(body, [3.0 + 0.6 * math.sin(math.pi * i / (nb - 1)) for i in range(nb)]), lambda X, Y, Z: 0.15 * nz(X * 1.5, Y * 1.5, Z * 1.5), 0.2), k=0.6)
    for i in range(2, nb - 2, 3):  # dorsal ridge plates
        d = _n(body[i + 1] - body[i - 1])
        r = 3.0 + 0.6 * math.sin(math.pi * i / (nb - 1))
        f.add(Cone(body[i] + np.array([0, 0, r * 0.8]), body[i] + np.array([0, 0, r + 1.0]) - d * 0.4, 0.8, rf(0.3)), k=0.15)
    for j in range(7):  # moss and little cypress trees on its back
        i = int(nb * (0.1 + 0.12 * j))
        p = body[i] + np.array([0, 0, 3.0])
        f.add(Displace(Ellipsoid(p, (1.4, 1.2, 0.5)), lambda X, Y, Z: 0.15 * nz(X * 4, Y * 4, Z * 4), 0.18), k=0.3)
        if j % 2 == 0:
            f.add(Tube([p, p + np.array([0, 0, 2.2])], [0.35, 0.3]), k=0.05)
            for (z, r) in ((1.2, 1.0), (2.0, 0.75), (2.7, 0.45)):
                f.add(Cone(p + np.array([0, 0, z - 0.3]), p + np.array([0, 0, z + 0.7]), r, 0.25), k=0.1)
    # ---- eight tails trailing out from the outer coil
    t0 = body[0]
    for k_ in range(8):
        a = math.radians(-160 + 40 * k_)
        d = np.array([math.cos(a), math.sin(a) * 0.6 + 0.4, 0])
        P = spline([t0 + d * 1.0, t0 + d * 4.0 + np.array([0, 0, -1.0]), t0 + d * 6.5 + np.array([0.6 * math.sin(k_), 0, -2.0])], 2)
        ok = [q for q in P if math.hypot(q[0], q[1]) < R_top - 1.5]
        if len(ok) >= 3:
            f.add(Tube(ok, np.linspace(1.2, 0.5, len(ok)).tolist()), k=0.3)
    # ---- eight necks rising from the inner coil to eight heads
    root = body[-1]
    heads = [(-10, -9, 15, -0.2), (-5, -12, 21, 0.0), (0, -13, 25, 0.1), (5, -12, 20, 0.0), (10, -9, 16, -0.3),
             (-13, -1, 18, 0.2), (13, 0, 19, 0.2), (0, -5, 27, 0.3)]
    vats = []
    for (hx, hy, hz, tilt) in heads:
        hp = np.array([hx * 0.9, hy * 0.9 + 3.0, G + hz * 0.9])
        mid = (root + hp) / 2 + np.array([hx * 0.15, 2.0, 3.0])
        N = spline([root + np.array([hx * 0.08, -1.0, 1.0]), mid, hp], 3)
        f.add(Tube(N, np.linspace(1.9, 1.15, len(N)).tolist()), k=0.5)
        fwd = _n(np.array([hx * 0.05, -1.0, tilt - 0.4 if hz < 18 else tilt]))
        _head(f, hp, fwd, 1.2, rf)
        if hz < 18:
            vats.append(hp + fwd * 3.2)
    # ---- the sake vats round the base, some with heads drinking
    for j in range(8):
        a = math.radians(-160 + 45 * j)
        vc = np.array([18.5 * math.cos(a), 18.5 * math.sin(a) * 0.9 + 1.0, G])
        if math.hypot(vc[0], vc[1]) > R_top - 3.0:
            vc = vc * ((R_top - 3.0) / math.hypot(vc[0], vc[1]))
            vc[2] = G
        f.add(Func(lambda X, Y, Z, vc=vc: np.maximum(np.maximum(np.sqrt((X - vc[0]) ** 2 + (Y - vc[1]) ** 2) - 2.0, -(np.sqrt((X - vc[0]) ** 2 + (Y - vc[1]) ** 2) - 1.2) * (Z > vc[2] + 3.0) - 10 * (Z <= vc[2] + 3.0)),
                                                np.maximum(Z - (vc[2] + 3.6), (vc[2] - 0.5) - Z)),
                   vc - np.array([2.2, 2.2, 0.6]), vc + np.array([2.2, 2.2, 3.7])), k=0.05)
        for z in (0.8, 2.8):
            f.add(Torus(vc + np.array([0, 0, z]), (0, 0, 1), 2.05, 0.3), k=0.02)
    HEAD_TOP = float(G + 27 * 0.9 + 2.5 - H)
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
    """Top of the tallest head above the base top."""
    return HEAD_TOP

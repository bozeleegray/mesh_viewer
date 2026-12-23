"""Kudan, Medium, 25 mm base: the human-faced calf of Japanese folklore, born to an ordinary cow, which speaks in a
human voice to deliver a prophecy of disaster, war or plague, always true, and then dies within days. It stands on
wobbly new-born legs in the straw of a cowshed beside the manger, its calf's body still damp and gangly, but with
the solemn, bearded face of an old man, lips parted as it speaks its prophecy; a lantern hangs on the post and a
milk pail has been knocked over.

Built directly as one signed-distance field in the 25 mm frame: a gangly calf with a deep chest, a bony spine and
hips, knobbly knees, long thin legs splayed for balance, cloven hooves, a short tail with a tuft and floppy ears;
an old man's face on the calf's head: a furrowed brow, deep-set eyes, a long nose, a mouth open in speech and a
straggling beard; a wooden manger, a post with a hanging lantern, straw heaps, and a toppled milk pail.

Base (earth): a straw-strewn cowshed floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Kudan", "diam": 25.0, "size": "M", "height": 15.0, "color": (150, 110, 80)}
TAGS = {"category": "monster", "race": "kudan", "creature_type": "monstrosity", "role": "prophet",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["calf body", "human face", "prophecy"],
        "pose": "standing on wobbly legs in a cowshed, speaking"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=5555):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 16.0), config.vox(0.07))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- straw heaps on the floor
    for (x, y, s) in ((-6.0, 5.0, 2.4), (6.5, 4.0, 2.0), (-6.5, -5.0, 1.6), (3.0, 7.5, 1.6)):
        f.add(Displace(Ellipsoid(np.array([x, y, G]), (s * 1.2, s, s * 0.45)), lambda X, Y, Z: 0.12 * nz(X * 3, Y * 3, Z * 3), 0.15), k=0.4)
    for j in range(22):  # loose straws
        p = np.array([rng.uniform(-8, 8), rng.uniform(-8, 8), G + 0.25])
        if math.hypot(p[0], p[1]) > R_top - 1.5:
            continue
        a = rng.uniform(0, math.pi)
        d = np.array([math.cos(a), math.sin(a), 0])
        f.add(Tube([p - d * 0.9, p + d * 0.9], [0.3, 0.3]), k=0.05)
    # ---- wooden manger and a post with a hanging lantern
    mg = np.array([0.0, 7.6, G])
    for sx in (-1, 1):
        f.add(Box(mg + np.array([sx * 3.6, 0, 1.4]), (0.35, 0.35, 1.5), 0.05), k=0.03)  # legs
    f.add(Func(lambda X, Y, Z: np.maximum(np.maximum(np.abs(X - mg[0]) - 3.9, np.abs(Y - mg[1]) - 1.2 + 0.4 * np.clip((mg[2] + 3.6 - Z) / 1.2, 0, 1)),
                                          np.maximum(Z - (mg[2] + 3.6), (mg[2] + 2.4) - Z)),
               mg + np.array([-4.2, -1.5, 2.2]), mg + np.array([4.2, 1.5, 3.8])), k=0.05)  # trough
    f.add(Displace(Ellipsoid(mg + np.array([0, 0, 3.5]), (3.3, 0.8, 0.45)), lambda X, Y, Z: 0.1 * nz(X * 4, Y * 4, Z * 4), 0.12), k=0.1)  # hay in it
    ps = np.array([7.0, 2.0, G])
    f.add(Box(ps + np.array([0, 0, 6.5]), (0.5, 0.5, 6.7), 0.08), k=0.03)  # post
    hk = ps + np.array([-0.5, 0, 11.0])
    f.add(Tube(spline([hk, hk + np.array([-0.8, 0, 0.3]), hk + np.array([-1.2, 0, -0.3])], 2), [0.25 if rf(0.25) == 0.25 else 0.3] * 5), k=0.02)  # hook
    lt = hk + np.array([-1.2, 0, -1.6])
    f.add(Box(lt, (0.6, 0.6, 0.85), 0.15), k=0.03)  # lantern
    f.add(Cone(lt + np.array([0, 0, 0.8]), lt + np.array([0, 0, 1.3]), 0.75, 0.25), k=0.03)
    # ---- toppled milk pail
    mp = np.array([-4.8, -1.0, G + 0.9])
    pa = _n(np.array([1.0, -0.4, 0.15]))
    f.add(Func(lambda X, Y, Z: (lambda a, r: np.maximum(r - (0.9 + 0.1 * a), np.abs(a) - 0.9))(
        (X - mp[0]) * pa[0] + (Y - mp[1]) * pa[1] + (Z - mp[2]) * pa[2],
        np.sqrt(np.maximum((X - mp[0]) ** 2 + (Y - mp[1]) ** 2 + (Z - mp[2]) ** 2 - ((X - mp[0]) * pa[0] + (Y - mp[1]) * pa[1] + (Z - mp[2]) * pa[2]) ** 2, 0))),
        mp - 1.5, mp + 1.5), k=0.05)
    f.sub(Sphere(mp + pa * 1.1, 0.75), k=0.03)
    for t in (-0.5, 0.4):
        f.add(Torus(mp + pa * t, pa, 0.95 + 0.1 * t, 0.15 if rf(0.15) == 0.15 else 0.18), k=0.02)
    f.add(Displace(Ellipsoid(mp + pa * 2.2 + np.array([0, 0, -0.9]), (1.4, 1.0, 0.4)), lambda X, Y, Z: 0.05 * nz(X * 5, Y * 5, Z), 0.06), k=0.1)  # spilt milk
    # ---- the calf
    bc = np.array([0.0, 0.5, G + 6.2])
    f.add(Ellipsoid(bc, (1.7, 3.0, 1.6)), k=0.6)  # body
    f.add(Ellipsoid(bc + np.array([0, -1.7, 0.2]), (1.6, 1.4, 1.75)), k=0.6)  # deep chest
    for i in range(7):  # bony spine
        f.add(Sphere(bc + np.array([0, -1.8 + 0.6 * i, 1.55 - 0.05 * abs(i - 3)]), 0.38), k=0.15)
    for sx in (-1, 1):
        f.add(Sphere(bc + np.array([sx * 1.1, 2.2, 0.8]), 0.55), k=0.2)  # hip bones
    # long thin legs splayed for balance, knobbly knees, cloven hooves
    for (fy, sx, splay) in ((-1.8, -1, 0.6), (-1.8, 1, 0.9), (2.2, -1, 0.8), (2.2, 1, 0.5)):
        top = bc + np.array([sx * 0.9, fy, -0.8])
        kn = np.array([top[0] + sx * splay * 0.5, top[1] + (0.2 if fy > 0 else -0.2), G + 2.6])
        hf = np.array([top[0] + sx * splay, top[1] + (0.4 if fy > 0 else -0.3), G + 0.4])
        f.add(Tube([top, kn, hf], [0.75, 0.42, 0.38]), k=0.25)
        f.add(Sphere(kn, 0.5), k=0.12)  # knobbly knee
        for s in (-1, 1):
            f.add(Ellipsoid(hf + np.array([s * 0.22, -0.2, -0.1]), (0.24, 0.42, 0.3)), k=0.05)  # cloven hoof
    # short tail with a tuft
    tb = bc + np.array([0, 3.0, 0.8])
    f.add(Tube(spline([tb, tb + np.array([0.2, 0.6, -1.2]), tb + np.array([0.3, 0.7, -2.8])], 2), [0.32] * 5), k=0.1)
    f.add(Cone(tb + np.array([0.3, 0.7, -2.6]), tb + np.array([0.35, 0.75, -3.6]), 0.45, rf(0.25)), k=0.08)
    # ---- the head with an old man's face
    nk = bc + np.array([0, -2.6, 1.0])
    hc = nk + np.array([0, -1.6, 1.3])
    f.add(Tube([nk, hc + np.array([0, 0.5, -0.4])], [1.1, 0.85]), k=0.5)
    f.add(Ellipsoid(hc, (1.15, 1.2, 1.25)), k=0.3)  # skull
    fc = hc + np.array([0, -0.9, -0.15])
    f.add(Ellipsoid(fc, (0.95, 0.6, 1.05)), k=0.3)  # face plane
    for z in (0.62, 0.85):  # furrowed brow
        f.add(Tube([fc + np.array([-0.7, -0.45, z]), fc + np.array([0, -0.6, z + 0.05]), fc + np.array([0.7, -0.45, z])], [0.15 if rf(0.15) == 0.15 else 0.18] * 3), k=0.06)
    for sx in (-1, 1):
        e = fc + np.array([sx * 0.38, -0.55, 0.3])
        f.sub(Sphere(e, 0.22), k=0.05)
        f.add(Sphere(e + np.array([0, 0.05, 0]), 0.16 if rf(0.16) == 0.16 else 0.18), k=0.02)  # deep-set eyes
        f.add(Ellipsoid(hc + np.array([sx * 1.4, 0.0, 0.2]), (0.85, 0.35, 0.3), rot_matrix(0, sx * -30, sx * 20)), k=0.12)  # floppy calf ears
    f.add(Cone(fc + np.array([0, -0.6, 0.3]), fc + np.array([0, -0.85, -0.25]), 0.22, rf(0.25)), k=0.08)  # long nose
    f.sub(Ellipsoid(fc + np.array([0, -0.62, -0.55]), (0.3, 0.2, 0.15 if rf(0.15) == 0.15 else 0.2)), k=0.04)  # mouth, speaking
    for j in range(5):  # straggling beard
        x = -0.4 + 0.2 * j
        f.add(Cone(fc + np.array([x, -0.4, -0.8]), fc + np.array([x * 1.2, -0.55, -1.9 + 0.15 * abs(j - 2)]), 0.3, rf(0.22)), k=0.08)
    HEAD_TOP = float(ps[2] + 13.2 - H)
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
    """Top of the lantern post above the base top."""
    return HEAD_TOP

"""Rock Candy Elemental, Large, 50 mm base: sugar crystals grown over a skeleton of swizzle sticks until they stood up
and walked. It drops its weight behind one enormous crystal fist; the other arm is drawn back, and the sticks it grew
on still jut from its shoulders.

Built from the confectionery kit (`candy.py`, #481): several hundred six-sided crystals, each growing outward from the
mass beneath it, large on the fists and shoulders and fine at the joints.

Base: piped frosting broken through by crystal clusters. Original design. Stand-in stat block: Earth Elemental.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed import candy as cd
from detailed.canine import _n

META = {"name": "Rock Candy Elemental", "diam": 50.0, "size": "L", "height": 33.0, "color": (120, 170, 204)}
TAGS = {"category": "monster", "race": "rock candy elemental", "creature_type": "elemental", "role": "brute",
        "weapons": ["crystal fists"], "gear": ["swizzle sticks"], "armor": "none", "features": ["sugar crystals", "oversized fists", "sticks"],
        "pose": "stepping into a punch"}


def build(seed=4821):
    D = META["diam"]
    _, H, R_top = base_dims(D)
    Z = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    rng = np.random.default_rng(seed)
    # (center, radii, crystal radius, crystal length, how many)
    mass = [(Z(0, 1.6, 13.6), (4.4, 3.8, 3.6), 1.15, 2.6, 34), (Z(0, 0.8, 20.0), (7.0, 5.0, 5.2), 1.55, 3.8, 62),
            (Z(-7.6, -0.4, 22.4), (3.8, 3.6, 3.5), 1.45, 3.9, 34), (Z(7.8, 1.6, 22.6), (3.8, 3.6, 3.5), 1.45, 3.9, 34),
            (Z(-10.4, -4.6, 17.0), (2.5, 2.7, 2.9), 1.0, 2.3, 24), (Z(-9.0, -11.0, 13.6), (4.4, 4.4, 4.3), 1.7, 3.9, 46),
            (Z(12.4, 4.0, 16.6), (2.5, 2.5, 3.1), 1.0, 2.3, 24), (Z(14.0, 0.2, 10.8), (4.2, 4.2, 4.3), 1.65, 3.7, 44),
            (Z(-4.6, -3.2, 9.0), (2.8, 2.9, 3.7), 1.1, 2.3, 26), (Z(-5.0, -6.0, 3.4), (3.4, 4.0, 3.0), 1.35, 2.8, 30),
            (Z(4.4, 4.6, 8.6), (2.8, 2.9, 3.7), 1.1, 2.3, 26), (Z(5.2, 7.4, 3.2), (3.4, 4.0, 3.0), 1.35, 2.8, 30)]
    ops = [("add", Ellipsoid(c, r), 0.6) for c, r, _, _, _ in mass]
    J = [m[0] for m in mass]
    for a, b, r in ((0, 1, 3.4), (1, 2, 2.8), (1, 3, 2.8), (2, 4, 2.2), (4, 5, 2.2), (3, 6, 2.2), (6, 7, 2.2), (0, 8, 2.5), (8, 9, 2.2), (0, 10, 2.5), (10, 11, 2.2)):
        ops.append(("add", Cone(J[a], J[b], r), 0.4))
    gold = math.pi * (3 - math.sqrt(5))
    face = Z(0, -5.6, 28.0)
    for c, r, cr, cl, cnt in mass:
        r = np.array(r)
        for i in range(cnt):
            z = 1 - 2 * (i + 0.5) / cnt
            a = i * gold + rng.uniform(-0.25, 0.25)
            u = _n(cd.V(math.sqrt(1 - z * z) * math.cos(a), math.sqrt(1 - z * z) * math.sin(a), z))
            p = c + u * r * 0.72
            if any(np.sum(((p + u * cr - c2) / (np.array(r2) * 0.9)) ** 2) < 1 for c2, r2, *_ in mass if c2 is not c) or p[2] < H + 0.2:
                continue
            if np.linalg.norm(p + u * 2 - face) < 6.4:
                continue
            d = _n(u + rng.normal(0, 0.2, 3))
            k = rng.uniform(0.75, 1.2)
            ops.append(("add", cd.Crystal(p, d, cr * rng.uniform(0.78, 1.15), 0.3 * r.mean() + cl * k, 0.3, rng.uniform(0, 1)), 0.0))
    # head: a cluster with a heavy brow over two deep eyes and a cracked jaw
    hd = Z(0, -4.6, 28.2)
    ops += [("add", Ellipsoid(hd, (3.3, 3.2, 3.3)), 0.4), ("add", Cone(Z(0, 0, 22.0), hd, 3.4, 2.8), 0.4)]
    for q, d, r, L in (((0, 0.4, 1.0), (0, 0.15, 1.0), 1.9, 5.6), ((-1.7, 0.4, 0.8), (-0.5, 0.2, 1.0), 1.5, 4.8), ((1.8, 0.4, 0.8), (0.55, 0.2, 1.0), 1.5, 4.4),
                       ((-2.2, 0.8, -0.2), (-1.0, 0.2, 0.35), 1.3, 3.4), ((2.2, 0.8, -0.2), (1.0, 0.2, 0.35), 1.3, 3.4), ((-1.0, 1.4, 0.8), (-0.3, 0.9, 0.8), 1.4, 4.0), ((1.1, 1.4, 0.8), (0.35, 0.9, 0.8), 1.4, 4.0),
                       ((-3.0, -1.7, 0.95), (1.0, -0.35, -0.2), 0.95, 3.4), ((3.0, -1.7, 0.95), (-1.0, -0.35, -0.2), 0.95, 3.4),
                       ((0, -1.0, -1.4), (0, -1.0, -0.6), 1.35, 3.0), ((-1.5, -0.8, -1.2), (-0.35, -1.0, -0.4), 1.05, 2.7), ((1.5, -0.8, -1.2), (0.35, -1.0, -0.4), 1.05, 2.7)):
        ops.append(("add", cd.Crystal(hd + cd.V(*q), d, r, L, 0.32, 0.2), 0.0))
    for sx in (-1, 1):
        ops += [("sub", Ellipsoid(hd + cd.V(sx * 1.35, -3.3, 0.0), (0.95, 1.3, 0.72)), 0.08), ("add", Sphere(hd + cd.V(sx * 1.3, -2.6, -0.05), 0.55), 0.04)]
    # swizzle sticks
    for a, d, L in ((Z(-3.4, 2.6, 21.0), (-0.42, 0.5, 1.0), 13.4), (Z(3.8, 2.8, 20.6), (0.5, 0.62, 0.9), 12.4), (Z(0.6, 3.6, 17.6), (0.1, 1.0, 0.55), 11.6)):
        d = _n(d)
        ops += [("add", Cone(a, a + d * L, 0.72), 0.1), ("add", Sphere(a + d * L, 1.35), 0.1), ("add", cd.Ring(a + d * (L - 1.6), d, 0.75, 0.42), 0.06)]
    f = cd.figure_field(ops, H, 0.157)
    X, Y, _Z = f.grid()
    f.d = np.maximum(f.d, np.where(_Z < H + 5, np.sqrt(X * X + Y * Y) - (D / 2 - 0.2), -9)).astype(np.float32)
    ground = [cd.frosting(H, R_top, seed, height=0.7)]
    spots = [(-15.6, 8.4, 1.0), (15.4, -12.4, 0.85), (-17.4, -8.6, 0.7), (-3.6, 17.4, 0.75), (17.6, 10.8, 0.65)]
    for x, y, k in spots:
        ground.append(("add", Ellipsoid(Z(x, y, 0.4), (2.9 * k, 2.9 * k, 1.5)), 0.4))
        for i in range(9):
            a, t = i * gold, 0.25 + 0.075 * i
            d = _n(cd.V(math.cos(a) * t, math.sin(a) * t, 1.0))
            ground.append(("add", cd.Crystal(Z(x, y, 0.2) + d * [1, 1, 0] * 2.2 * k, d, rng.uniform(0.85, 1.2) * k, (6.4 - 0.42 * i) * k, 0.3, i), 0.0))
    ground += cd.sprinkle_ops(H, R_top, 46, seed, [(x, y, 4.6 * k) for x, y, k in spots] + [(-5, -6, 6), (5.2, 7.4, 6)], 0.7)
    return cd.assemble(D, seed, [f], ground, 0.145)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_rock_candy_elemental.py",
#  "items": [
#   {"id": "detail:candy_rock_candy_elemental", "name": "Rock Candy Elemental", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/candy_rock_candy_elemental.jpg", "hp": 126, "armor_class": 17, "challenge": 5.0, "stat_block": "Earth Elemental (SRD 5.1)", "engraved": "HP 126 (Earth Elemental)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["bludgeoning"],
#     "environment": ["caves", "feywild", "mountain"],
#     "features": ["oversized fists", "sticks", "sugar crystals"],
#     "gear": ["swizzle sticks"],
#     "immunity": ["poison"],
#     "pose": ["stepping into a punch"],
#     "race": ["rock candy elemental"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["brute"],
#     "theme": ["candy"],
#     "vulnerability": ["thunder"],
#     "weapons": ["crystal fists"]}}
#  ]}
# ///

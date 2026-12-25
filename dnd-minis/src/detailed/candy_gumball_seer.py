"""Gumball Seer, Medium, 25 mm base: a coin-worked oracle who has stood at the crossroads longer than the road has. Its
head is a glass globe of gumballs, two of which are watching you. Put a copper in the slot and it will read the one
that rolls out, held up here between finger and thumb.

Built from the confectionery kit (`candy.py`, #481): a caged globe packed with gumballs, a brass collar and finial, a
coin plate with a turning key and a chute, jointed brass arms, a fringed shawl over a pleated robe.

Base: piped frosting with gumballs and coins. Original design. Stand-in stat block: Priest.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Sphere, smax
from detailed import candy as cd
from detailed.canine import _basis, _n
from detailed.folk import Dress
from detailed.undead import Tube
from detailed.young_dragon import catmull

META = {"name": "Gumball Seer", "diam": 25.0, "size": "M", "height": 29.0, "color": (196, 92, 84)}
TAGS = {"category": "npc", "race": "automaton", "creature_type": "construct", "role": "oracle",
        "weapons": [], "gear": ["coin slot", "shawl", "cane", "gumballs"], "armor": "none",
        "features": ["glass globe head", "gumball eyes", "brass arms"], "pose": "holding up a gumball to read it"}


def build(seed=4824):
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rf = config.r_feature
    Z = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    # robe and body
    dr = Dress((0, 0.4, 0), 3.5, 3.1, H + 12.6, H + 0.5, flare=0.27, folds=(0.3, 14), hem_amp=0.15, bead=0.36, seed=seed)
    ops = [("add", dr, 0.0), ("add", Cone(Z(0, 0.4, 12.2), Z(0, 0.4, 15.8), 3.55, 3.4), 0.5)]
    c = Z(0, 0.2, 23.0)
    ops += [("add", Cone(Z(0, 0.3, 16.6), Z(0, 0.3, 17.8), 2.9, 3.3), 0.2), ("add", cd.Ring(Z(0, 0.3, 18.4), (0, 0, 1.0), 3.35, 0.7), 0.12), ("add", cd.Ring(Z(0, 0.3, 17.0), (0, 0, 1.0), 3.0, 0.42), 0.08)]
    # the globe: gumballs on a sphere, brass hoops, cap
    ops.append(("add", Sphere(c, 4.5), 0.0))
    gold = math.pi * (3 - math.sqrt(5))
    eyes = [_n((sx * 0.4, -1.0, 0.12)) for sx in (-1, 1)]
    for i in range(74):
        z = 1 - 2 * (i + 0.5) / 74
        u = cd.V(math.sqrt(1 - z * z) * math.cos(i * gold), math.sqrt(1 - z * z) * math.sin(i * gold), z)
        if z > 0.86 or z < -0.86 or max(u @ e for e in eyes) > 0.93:
            continue
        ops.append(("add", Sphere(c + u * 4.5, 1.02), 0.03))
    for sx, e in zip((-1, 1), eyes):
        M = _basis(e, cd.UP)
        ops += [("add", Sphere(c + e * 4.4, 1.6), 0.03), ("sub", Ellipsoid(c + e * 6.05, (0.62, 0.62, 0.4), M), 0.06),
                ("add", Tube([c + e * 5.0 + M[:, 0] * 1.75 * math.cos(t) + M[:, 1] * 1.75 * math.sin(t) for t in np.linspace(0.15, math.pi - 0.15, 9)], [0.46] * 9), 0.08)]  # brass brow
    for k in range(4):  # hoops of the cage
        t = math.radians(45 + 90 * k)
        o = cd.V(math.cos(t), math.sin(t), 0)
        ops.append(("add", Tube([c + (o * math.cos(a) + cd.UP * math.sin(a)) * 5.65 for a in np.linspace(-1.1, 1.25, 15)], [rf(0.42)] * 15), 0.05))
    ops += [("add", Ellipsoid(Z(0, 0.2, 27.9), (3.1, 3.1, 1.1)), 0.05), ("add", cd.Ring(Z(0, 0.2, 27.6), (0, 0, 1.0), 2.95, 0.46), 0.06), ("add", Sphere(Z(0, 0.2, 29.5), 0.95), 0.2), ("add", Cone(Z(0, 0.2, 29.8), Z(0, 0.2, 31.6), 0.55, 0.3), 0.15)]
    # coin plate, turning key, chute with a gumball in it
    ops += [("add", Box(Z(0, -2.9, 13.3), (2.0, 1.1, 2.3), 0.35), 0.08), ("add", cd.Marshmallow(Z(0, -4.0, 14.0), (0, 1.0, 0), 1.35, config.fdm_pick(0.42, 0.58), 0.18), 0.05), ("sub", Box(Z(1.1, -4.0, 15.1), (0.16, 0.5, 0.5), 0.03), 0.03),
            ("add", Cone(Z(-0.95, -4.65, 13.7), Z(0.95, -4.65, 14.3), 0.46), 0.08), ("add", Sphere(Z(0, -4.6, 14.0), 0.55), 0.08),
            ("add", Box(Z(0, -4.4, 10.3), (1.45, 1.2, 1.15), 0.3), 0.15), ("sub", Ellipsoid(Z(0, -5.7, 10.6), (0.95, 1.1, 0.8)), 0.1), ("add", Sphere(Z(0, -5.25, 10.15), 0.72), 0.05)]
    # shawl: a mantle over the shoulders, open in front, with a knotted fringe

    def mantle(X, Y, Z_):
        x, y, z = X, Y - 0.5, Z_ - H
        q, a = np.sqrt(x * x + y * y), np.arctan2(x, -y)
        r = 3.3 + 0.66 * np.clip(16.9 - z, 0, 6) + 0.16 * np.sin(10 * a)
        lo = 12.2 - 1.5 * np.abs(np.sin(a / 2)) ** 2
        d = smax(np.maximum(np.abs(q - r) - config.fdm_pick(0.48, 0.74), z - 16.9), lo - z, 0.3)
        return 0.85 * smax(d, (0.62 - np.abs(a)) * q, 0.3)
    ops.append(("add", Func(mantle, (-8, -7.5, H + 10), (8, 8.5, H + 17.6)), 0.15))
    for a in np.linspace(0.72, 2 * math.pi - 0.72, 24):
        z = 12.2 - 1.5 * math.sin(a / 2) ** 2
        r = 3.3 + 0.66 * (16.9 - z)
        p = Z(r * math.sin(a), 0.5 - r * math.cos(a), z + 0.2)
        ops += [("add", Cone(p, p - cd.UP * 1.5, 0.46, 0.4), 0.06), ("add", Sphere(p - cd.UP * 0.1, 0.55), 0.06)]
    # arms: brass rods with ball joints
    aL = [Z(4.4, -0.2, 15.4), Z(8.2, -2.0, 13.8), Z(7.4, -5.0, 19.2)]
    aR = [Z(-4.4, -0.2, 15.4), Z(-8.0, -0.6, 11.6), Z(-7.4, -4.8, 12.6)]
    for q in (aL, aR):
        for a, b in zip(q[:-1], q[1:]):
            d = _n(b - a)
            ops += [("add", Cone(a, b, 0.72), 0.05), ("add", Cone(a + d * 1.6, b - d * 1.4, 0.95), 0.05)]
        ops += [("add", Sphere(q[0], 1.5), 0.1), ("add", Sphere(q[1], 1.15), 0.05), ("add", Sphere(q[2], 1.05), 0.05)]
    w = aL[2]
    ball = w + cd.V(-0.3, -0.7, 3.4)
    ops.append(("add", Sphere(ball, 1.55), 0.05))
    for a in np.radians((20, 95, 170, 245, 320)):
        o = cd.V(math.cos(a), math.sin(a), 0)
        ops.append(("add", Tube([w + o * 0.5, w + o * 1.7 + cd.UP * 1.3, ball + o * 1.45 - cd.UP * 0.3], [0.46, 0.43, 0.38]), 0.08))
    # cane under the right hand
    h = aR[2]
    top = h + cd.V(0, 0, 0.4)
    ops += cd.cane_ops([Z(h[0], h[1], 0.4), Z(h[0], h[1], 6), top, top + cd.V(0, 0.4, 1.9), top + cd.V(0.2, 2.0, 2.8), top + cd.V(0.3, 3.5, 2.0)], 0.78)
    for i in range(3):
        q = h + cd.V(0, -0.5, 0.65 - 0.65 * i)
        ops.append(("add", Tube([q + cd.V(-1.05, 0.5, 0), q + cd.V(-0.4, -0.7, 0), q + cd.V(0.85, -0.4, 0)], [0.42] * 3), 0.05))
    f = cd.figure_field(cd.stout(ops), H, 0.120)
    ground = [cd.frosting(H, R_top, seed)]
    balls = [(-6.8, 5.2, 1.3), (-4.6, 7.8, 1.3), (-7.6, 7.0 - 5.4, 1.1), (8.2, -4.0, 1.3), (6.6, 6.4, 1.2)]
    ground += [("add", Sphere((x, y, H + 0.5 + 0.8 * r), r), 0.08) for x, y, r in balls]
    coins = [(2.4, -9.0), (4.4, -7.9), (-1.2, -9.6)]
    ground += [("add", cd.Marshmallow((x, y, H + 0.95), (0.12, 0.1 * i, 1.0), 1.05, config.fdm_pick(0.34, 0.56), 0.12), 0.04) for i, (x, y) in enumerate(coins)]
    ground += cd.sprinkle_ops(H, R_top, 18, seed, [(0, 0.4, 7.4), (h[0], h[1], 1.6)] + [(x, y, r + 1) for x, y, r in balls] + [(x, y, 2.0) for x, y in coins])
    return cd.assemble(D, seed, [f], ground, 0.123)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_gumball_seer.py",
#  "items": [
#   {"id": "detail:candy_gumball_seer", "name": "Gumball Seer", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 29.0, "preview": "dnd-minis/previews/detail/candy_gumball_seer.jpg", "hp": 27, "armor_class": 13, "challenge": 2.0, "stat_block": "Priest (SRD 5.1)", "engraved": "HP 27 (Priest)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "damage": ["bludgeoning"],
#     "environment": ["feywild", "grassland"],
#     "features": ["brass arms", "glass globe head", "gumball eyes"],
#     "gear": ["cane", "coin slot", "gumballs", "shawl"],
#     "pose": ["holding up a gumball to read it"],
#     "race": ["automaton"],
#     "role": ["oracle"],
#     "theme": ["candy"]}}
#  ]}
# ///

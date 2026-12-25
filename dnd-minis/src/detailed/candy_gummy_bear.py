"""Gummy Bear, Large, 50 mm base: a brown bear's worth of cherry gelatin, set in no mold anyone remembers making. It
rears up to roar with its forepaws spread. Everything it has swallowed is still in there: a sword stands out of its
back, a shield is stuck fast in its belly and a skeletal hand is reaching out of its flank.

Built from the confectionery kit (`candy.py`, #481): rounded, glossy masses that sag into one another, with a soft
mold seam up the sides, stubby claws and drips under the arms.

Base: piped frosting, a slumped puddle of gelatin, sugar cubes and sprinkles. Original design. Stand-in stat block:
Brown Bear.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere, rot_matrix
from detailed import candy as cd
from detailed.canine import _basis, _n, _tip
from detailed.human import Blade
from detailed.undead import Tube
from detailed.young_dragon import limb_tube

META = {"name": "Gummy Bear", "diam": 50.0, "size": "L", "height": 33.0, "color": (178, 58, 62)}
TAGS = {"category": "monster", "race": "gummy bear", "creature_type": "ooze", "role": "brute", "weapons": ["bite", "claws"],
        "gear": ["swallowed sword", "swallowed shield", "skeletal hand"], "armor": "none",
        "features": ["gelatin body", "drips", "round ears", "open jaws"], "pose": "rearing up to roar"}


def build(seed=4817):
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rf = config.r_feature
    Z = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    ops = [("add", Ellipsoid(Z(0, 2.6, 9.4), (9.0, 7.8, 8.0)), 0.0), ("add", Ellipsoid(Z(0, 1.4, 17.6), (7.6, 6.6, 7.2)), 3.0),
           ("add", Ellipsoid(Z(0, -1.6, 10.6), (6.4, 5.4, 6.4)), 2.0), ("add", Sphere(Z(0, 10.2, 6.0), 2.2), 0.9)]
    for sx in (-1, 1):
        ops += [("add", limb_tube([Z(sx * 5.4, 1.5, 6.6), Z(sx * 8.0, -2.4, 4.6), Z(sx * 8.2, -5.2, 2.6)], [5.0, 4.2, 3.2]), 1.4),
                ("add", Ellipsoid(Z(sx * 8.4, -7.2, 2.4), (3.4, 4.6, 2.5), rot_matrix(0, 0, sx * 10)), 1.2)]
        arm = [Z(sx * 5.6, 0.6, 20.0), Z(sx * 11.6, -1.6, 20.4 + sx * 1.0), Z(sx * 14.0, -7.4, 23.6 + sx * 1.6)]
        ops += [("add", limb_tube(arm, [4.0, 3.2, 2.9], n_per=8), 1.6), ("add", Ellipsoid(arm[2] + cd.V(0, -0.6, 0.4), (3.0, 2.5, 3.0)), 0.9)]
        for j, a in enumerate((-0.75, -0.25, 0.25, 0.75)):  # paw claws
            p = arm[2] + cd.V(a * 2.9, -1.9, 1.9 - 1.1 * abs(a))
            ops += [("add", Sphere(p, 1.0), 0.5), ("add", Tube([p, p + cd.V(a * 0.5, -1.7, 0.7), p + cd.V(a * 0.6, -2.9, -0.4)], [0.75, 0.6, _tip(0.18)]), 0.15)]
            q = Z(sx * 8.4 + a * 3.4 + sx * 0.7, -10.9 + 0.9 * abs(a), 1.7)
            ops += [("add", Sphere(q, 1.05), 0.5), ("add", Cone(q, q + cd.V(a * 0.3, -1.7, -0.45), 0.7, _tip(0.2)), 0.12)]
        ops.append(("sub", Ellipsoid(arm[2] + cd.V(0, -3.6, -0.7), (1.3, 0.7, 1.0)), 0.5))  # palm hollow
        for t, L in ((0.35, 3.4), (0.62, 2.2)):  # drips under the arms
            b = arm[0] + (arm[1] - arm[0]) * (0.4 + t) + cd.V(0, 0, -2.4)
            ops += [("add", Cone(b, b - cd.UP * L, 1.15, 0.5), 0.9), ("add", Sphere(b - cd.UP * L, 0.75), 0.4)]
    # head
    R = rot_matrix(-14, 0, 8)
    hc = Z(0.2, -2.6, 27.4)
    P = lambda *q: hc + R @ np.array(q, float)  # noqa: E731
    E = lambda q, e, M=None: Ellipsoid(P(*q), e, R if M is None else R @ M)  # noqa: E731
    ops += [("add", E((0, 0.4, 0.4), (5.3, 4.9, 4.8)), 1.8), ("add", E((0, -4.6, -0.3), (2.7, 3.0, 1.75)), 1.0), ("add", E((0, -7.1, 0.75), (1.25, 0.85, 0.85)), 0.25),
            ("add", E((0, -3.4, -3.9), (2.35, 3.0, 1.2), rot_matrix(24, 0, 0)), 0.8), ("sub", E((0, -5.2, -2.2), (1.9, 3.4, 1.15), rot_matrix(12, 0, 0)), 0.35),
            ("add", E((0, -4.2, -3.05), (1.0, 2.2, 0.5), rot_matrix(24, 0, 0)), 0.2)]
    for sx in (-1, 1):
        ops += [("add", Sphere(P(sx * 4.0, 1.0, 4.0), 2.1), 0.7), ("sub", Ellipsoid(P(sx * 4.15, -0.75, 4.25), (1.2, 0.8, 1.2), R), 0.35),
                ("add", E((sx * 1.95, -3.75, 1.75), (0.95, 0.75, 1.0)), 0.12), ("sub", Sphere(P(sx * 1.95, -4.65, 1.85), 0.42), 0.1),
                ("add", Tube([P(sx * 0.9, -4.0, 2.4), P(sx * 2.0, -3.9, 3.2), P(sx * 3.2, -3.0, 3.2)], [0.55, 0.7, 0.5]), 0.35),
                ("sub", Sphere(P(sx * 0.5, -7.85, 0.75), 0.28), 0.08)]
        for x, L in ((1.35, 1.9), (0.6, 1.0)):
            ops += [("add", Cone(P(sx * x, -6.5, -1.35), P(sx * x, -6.7, -1.35 - L), 0.5, _tip(0.15)), 0.12),
                    ("add", Cone(P(sx * x, -5.7, -4.3), P(sx * x, -6.2, -4.3 + 0.8 * L), 0.5, _tip(0.15)), 0.12)]
    # what it swallowed: shield, sword, hand
    sc, sn = Z(-2.4, -6.9, 11.4), _n((-0.35, -1.0, 0.12))
    B = _basis(sn, cd.UP)
    ops += [("add", cd.Marshmallow(sc, sn, 3.9, 0.75, 0.3), 0.25), ("add", cd.Ring(sc + sn * 0.7, sn, 3.55, 0.45), 0.08), ("add", Sphere(sc + sn * 0.5, 1.2), 0.1)]
    for a in range(8):
        d = B[:, 0] * math.cos(a * math.pi / 4) + B[:, 1] * math.sin(a * math.pi / 4)
        ops.append(("add", Cone(sc + sn * 0.75 + d * 1.2, sc + sn * 0.75 + d * 3.4, 0.33), 0.05))
    sw, sd = Z(3.4, 5.6, 21.0), _n((0.42, 0.5, 0.85))
    side = _n(np.cross(sd, (0.3, 1.0, 0.0)))
    ops += [("add", Blade([sw, sw + sd * 6.2], [1.05, 1.05], 0.9, np.cross(side, sd)), 0.35), ("add", Cone(sw + sd * 6.2 - side * 2.1, sw + sd * 6.2 + side * 2.1, 0.55), 0.1),
            ("add", Cone(sw + sd * 6.2, sw + sd * 9.2, 0.5), 0.08), ("add", Sphere(sw + sd * 9.6, 0.85), 0.1)]
    ha, hd = Z(8.4, 1.8, 12.4), _n((1.0, -0.25, 0.45))
    ops += [("add", Cone(ha - hd, ha + hd * 2.4 + cd.V(0, 0.4, 0), rf(0.42)), 0.3), ("add", Cone(ha - hd, ha + hd * 2.4 - cd.V(0, 0.4, 0), rf(0.42)), 0.3),
            ("add", Ellipsoid(ha + hd * 3.0, (0.8, 0.95, 0.6)), 0.1)]
    for a in np.linspace(-0.75, 0.75, 4):
        d = _n(hd + cd.V(0, a, 0.1))
        q = ha + hd * 3.1 + cd.V(0, a * 0.8, 0)
        ops.append(("add", Tube([q, q + d * 1.4, q + d * 2.3 + cd.V(-0.1, 0, -0.7)], [0.4, 0.38, 0.33]), 0.06))
    f = cd.figure_field(ops, H, 0.14)
    ground = [cd.frosting(H, R_top, seed, height=0.7)]
    ground += [("add", Ellipsoid(Z(x, y, 0.6), (a, b, 0.85)), 0.5) for x, y, a, b in ((0, -3, 12.5, 10.5), (-10.5, 4.0, 5.0, 4.6), (6.0, 9.0, 7.0, 5.0), (1.0, -13.4, 3.2, 2.4))]
    for x, y, z, a, e in ((-16.0, -9.0, 1.9, 20, 1.9), (-17.4, -4.6, 1.7, 50, 1.6), (-16.2, -7.0, 5.0, 35, 1.6), (15.6, 11.0, 1.9, 10, 1.9)):
        ground.append(("add", cd.sugar(Box(Z(x, y, z), (e, e, e), 0.25, rot_matrix(0, 0, a)), seed), 0.05))
    ground += cd.sprinkle_ops(H, R_top, 60, seed, [(0, -2, 13), (-16.4, -7, 5), (15.6, 11, 3.2), (6, 9, 7), (-10.5, 4, 5)], 0.7)
    return cd.assemble(D, seed, [f], ground, 0.12)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_gummy_bear.py",
#  "items": [
#   {"id": "detail:candy_gummy_bear", "name": "Gummy Bear", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/candy_gummy_bear.jpg", "hp": 34, "armor_class": 11, "challenge": 1.0, "stat_block": "Brown Bear (SRD 5.1)", "engraved": "HP 34 (Brown Bear)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["ooze"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["feywild", "forest"],
#     "features": ["drips", "gelatin body", "open jaws", "round ears"],
#     "gear": ["skeletal hand", "swallowed shield", "swallowed sword"],
#     "pose": ["rearing up to roar"],
#     "race": ["gummy bear"],
#     "role": ["brute"],
#     "theme": ["candy"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///

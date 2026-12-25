"""Toasted Marshmallow Golem, Large, 50 mm base: campfire leftovers stacked into the shape of a giant and told to
guard the pantry. Its skin is blistered and split where it stood too near the fire. It carries a tree-branch skewer
with a burning marshmallow on the end and wears slabs of chocolate and graham cracker for armor.

Built from the confectionery kit (`candy.py`, #481): soft cylinders pressed together, a crackled toasted crust, melted
strings, segmented chocolate and docked crackers.

Base: piped frosting with a small campfire, crumbs and sprinkles. Original design. Stand-in stat block: Clay Golem.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Noise3, Sphere, rot_matrix
from detailed import candy as cd
from detailed.canine import _basis, _n
from detailed.undead import Tube
from detailed.young_dragon import catmull

META = {"name": "Toasted Marshmallow Golem", "diam": 50.0, "size": "L", "height": 34.0, "color": (222, 200, 168)}
TAGS = {"category": "monster", "race": "marshmallow golem", "creature_type": "construct", "role": "guardian",
        "weapons": ["burning skewer", "slam"], "gear": ["skewer", "campfire"], "armor": "plate",
        "features": ["stacked marshmallows", "toasted crust", "melted strings", "chocolate and cracker plates"], "pose": "striding, burning skewer raised"}


def slab_ops(c, M, w, h, t, nx, nz, dots=False):
    """Chocolate bar (raised pillows) or docked cracker (dots) as an armor plate; M: columns width, normal, height."""
    c = np.asarray(c, float)
    ops = [("add", Box(c, (w, t, h), 0.3, M), 0.1)]
    for i in range(nx):
        for j in range(nz):
            x, z = (2 * (i + 0.5) / nx - 1) * w * 0.97, (2 * (j + 0.5) / nz - 1) * h * 0.97
            p = c + M[:, 0] * x + M[:, 2] * z + M[:, 1] * t
            if dots:
                ops.append(("sub", Sphere(p + M[:, 1] * 0.1, 0.36), 0.05))
            else:
                ops.append(("add", Box(p, (0.8 * w / nx, 0.45, 0.8 * h / nz), 0.35, M), 0.04))
    return ops


def build(seed=4822):
    D = META["diam"]
    _, H, R_top = base_dims(D)
    Z = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    n1, n2 = Noise3(2.2, seed), Noise3(0.8, seed + 1)

    def crust(X, Y, Z_):  # blistered patches parted by cracks
        a = n1(X, Y, Z_)
        toast = np.clip((a + 0.25) / 0.3, 0, 1)
        return toast * (0.12 * n2(X, Y, Z_) + 0.16 * np.clip(1 - np.abs(n1(X + 9, Y, Z_ + 5)) / 0.12, 0, 1)) + 0.06 * a
    mallows = [(Z(0, 1.2, 12.6), (0.05, 0.02, 1.0), 6.6, 3.6), (Z(0, 0.8, 19.0), (-0.06, -0.05, 1.0), 7.4, 3.9), (Z(0.2, -1.6, 27.2), (0.04, -0.14, 1.0), 4.9, 3.9),
               (Z(-4.4, -2.6, 7.6), (0.12, 0.35, 1.0), 3.6, 3.1), (Z(-5.0, -5.0, 2.7), (0, 0.1, 1.0), 4.1, 2.8),
               (Z(4.4, 3.4, 7.6), (-0.12, -0.3, 1.0), 3.6, 3.1), (Z(5.0, 5.2, 2.7), (0, 0, 1.0), 4.1, 2.8),
               (Z(-9.4, 0.2, 21.0), (1.0, 0.1, 0.25), 3.5, 3.0), (Z(-13.0, -3.6, 21.4), (0.5, 1.0, -0.1), 3.1, 3.0), (Z(-13.6, -8.4, 23.4), (0.1, 1.0, -0.45), 3.3, 2.4),
               (Z(9.2, 0.2, 20.4), (1.0, -0.1, -0.3), 3.5, 3.0), (Z(12.6, -2.4, 15.8), (0.45, -0.5, -1.0), 3.1, 3.0), (Z(13.4, -6.4, 11.4), (0.1, -0.7, -0.8), 3.4, 2.5)]
    ops = [("add", Displace(cd.Marshmallow(c, ax, r, h), crust, 0.45), 0.42) for c, ax, r, h in mallows]
    # face: sagging eyes, a melted mouth with strings across it
    R = rot_matrix(8, 0, 0)
    P = lambda *q: mallows[2][0] + R @ np.array(q, float)  # noqa: E731
    for sx in (-1, 1):
        ops += [("sub", Ellipsoid(P(sx * 1.9, -4.7, 1.0), (1.0, 1.3, 0.8), rot_matrix(0, sx * 24, 0)), 0.3), ("add", Sphere(P(sx * 1.85, -4.0, 0.9), 0.62), 0.05),
                ("add", Tube([P(sx * 0.6, -4.75, 1.25), P(sx * 1.9, -4.75, 2.1), P(sx * 3.3, -3.7, 2.1)], [0.62, 0.75, 0.55]), 0.3)]
    ops.append(("sub", Ellipsoid(P(0, -4.6, -1.7), (2.6, 1.7, 1.15)), 0.35))
    for x in (-1.4, 0.1, 1.5):
        ops.append(("add", Tube([P(x, -4.55, -0.4), P(x + 0.15, -4.45, -1.7), P(x - 0.1, -4.4, -3.0)], [0.75, 0.42, 0.8]), 0.25))
    for x, y, z, L in ((-9.6, -1.8, 18.2, 3.0), (-12.6, -5.6, 18.8, 4.0), (9.8, -2.4, 17.4, 2.4), (3.6, -5.6, 9.6, 2.2), (-2.0, -5.4, 9.8, 3.0)):  # drips
        ops += [("add", Cone(Z(x, y, z), Z(x, y, z - L), 1.2, 0.5), 0.7), ("add", Sphere(Z(x, y, z - L), 0.8), 0.3)]
    for sx, c in ((-1, mallows[9][0]), (1, mallows[12][0])):  # blunt fingers
        d = _n((0.05, -0.75, 0.3)) if sx < 0 else _n((-0.1, -0.8, -0.6))
        for a in (-1.5, 0.0, 1.5):
            q = c + d * 1.8 + (cd.UP if sx < 0 else cd.V(1, 0, 0)) * a
            ops.append(("add", Tube([q, q + d * 2.2, q + d * 2.7 + cd.V(-sx * (sx < 0) * 1.8, 0, -1.2 * (sx > 0))], [1.05, 1.0, 0.85]), 0.25))
    # armor: chocolate breastplate, cracker shoulder and knee
    y = rot_matrix(-3, 0, 0)
    M = np.stack([y[:, 0], -y[:, 1], y[:, 2]], 1)
    ops += slab_ops(Z(0, -6.7, 18.6), M, 4.6, 3.7, 0.7, 4, 3)
    for sx, c in ((-1, Z(-9.6, -0.2, 25.0)), (1, Z(9.6, 0.0, 24.2))):
        nr = _n((sx * 0.42, -0.1, 1.0))
        B = _basis(nr, (0, 1, 0))
        ops += slab_ops(c, np.stack([B[:, 0], B[:, 2], B[:, 1]], 1), 4.0, 4.0, 0.62, 4, 4, dots=True)
    k = Z(-4.8, -6.4, 7.6)
    ops += slab_ops(k, M, 2.5, 2.7, 0.6, 3, 3, dots=True)
    ops.append(("add", cd.Ring(Z(0, 1.0, 15.7), (0, 0, 1.0), 6.9, 0.72), 0.15))  # licorice belt
    # skewer: a peeled branch with a burning marshmallow
    h0, d = mallows[9][0] + cd.V(-0.3, -2.4, 0), _n((-0.06, -0.22, 1.0))
    a, b = h0 - d * 15.5, h0 + d * 10.5
    ops += [("add", Tube(catmull([a, h0 - d * 6 + cd.V(0.3, 0.2, 0), h0 + d * 2, b], 7), np.linspace(0.8, 0.95, 22)[::-1]), 0.1),
            ("add", Cone(h0 - d * 7.5, h0 - d * 9.0 + cd.V(-1.8, -0.8, 1.6), 0.6, 0.4), 0.15), ("add", Cone(b, b + d * 6.4, 0.7, 0.16), 0.05)]
    ops.append(("add", Displace(cd.Marshmallow(b + d * 1.6, d, 2.5, 2.3), crust, 0.45), 0.1))
    rng = np.random.default_rng(seed)
    for i in range(11):  # flames
        t = i * 2.4
        o = cd.V(math.cos(t), math.sin(t), 0)
        p = b + d * rng.uniform(0.2, 2.6) + o * 2.0
        L = rng.uniform(3.6, 5.6)
        ops.append(("add", Tube(catmull([p, p + o * 0.9 + cd.UP * 0.35 * L, p + o * 0.2 + cd.UP * 0.7 * L, p - o * 0.3 + cd.UP * L], 4), np.linspace(1.05, 0.3, 13)), 0.35))
    f = cd.figure_field(ops, H, 0.138)
    X, Y, _Z = f.grid()
    # campfire
    ground = [cd.frosting(H, R_top, seed, height=0.7)]
    fx, fy = 13.6, -13.2
    for a_ in np.arange(8) * math.pi / 4:
        ground.append(("add", Displace(Sphere(Z(fx + 3.7 * math.cos(a_), fy + 3.7 * math.sin(a_), 0.9), 1.15), lambda X, Y, Z_: 0.2 * n2(X, Y, Z_), 0.25), 0.1))
    for a_ in (0.3, 1.35, 2.4):
        o = cd.V(math.cos(a_), math.sin(a_), 0) * 2.9
        ground.append(("add", Cone(Z(fx, fy, 1.5) - o, Z(fx, fy, 2.0) + o, 0.8), 0.1))
    for i in range(7):
        o = cd.V(math.cos(i * 2.2), math.sin(i * 2.2), 0)
        p, L = Z(fx, fy, 1.8) + o * 1.1, 3.4 + 0.9 * (i % 3)
        ground.append(("add", Tube(catmull([p, p + o * 0.6 + cd.UP * 0.4 * L, p + cd.UP * L], 5), np.linspace(1.0, 0.3, 11)), 0.35))
    B = rot_matrix(16, 10, 30)
    ground += slab_ops(Z(-16.4, 9.4, 1.7), np.stack([B[:, 0], B[:, 2], B[:, 1]], 1), 2.9, 2.9, 0.62, 3, 3, dots=True)
    ground += cd.sprinkle_ops(H, R_top, 56, seed, [(-5, -5, 5.5), (5, 5.2, 5.5), (fx, fy, 5.8), (-16.4, 9.4, 4.6), (-13.8, -8.6, 2.4)], 0.7)
    return cd.assemble(D, seed, [f], ground, 0.127)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_marshmallow_golem.py",
#  "items": [
#   {"id": "detail:candy_marshmallow_golem", "name": "Toasted Marshmallow Golem", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/candy_marshmallow_golem.jpg", "hp": 133, "armor_class": 14, "challenge": 9.0, "stat_block": "Clay Golem (SRD 5.1)", "engraved": "HP 133 (Clay Golem)",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "damage": ["bludgeoning"],
#     "environment": ["feywild", "hills"],
#     "features": ["chocolate and cracker plates", "melted strings", "stacked marshmallows", "toasted crust"],
#     "gear": ["campfire", "skewer"],
#     "immunity": ["acid", "bludgeoning", "piercing", "poison", "psychic", "slashing"],
#     "pose": ["striding, burning skewer raised"],
#     "race": ["marshmallow golem"],
#     "role": ["guardian"],
#     "theme": ["candy"],
#     "weapons": ["burning skewer", "slam"]}}
#  ]}
# ///

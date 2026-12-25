"""Jawbreaker Beetle, Large, 50 mm base: a horned beetle under a wing case of boiled sugar, laid down coat upon coat
for a hundred years. A lucky hammer blow has knocked a crater in the shell, and the layers show in it like the rings
of a tree; it did not get through.

Built from the confectionery kit (`candy.py`, #481): a speckled domed shell with stepped layers cut into it, jointed
legs with hooked feet, crushing jaws and a rhinoceros horn.

Base: piped frosting with shards of broken shell and sprinkles. Original design. Stand-in stat block: Ankheg.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Noise3, Sphere, rot_matrix, smax
from detailed import candy as cd
from detailed.canine import _n, _tip
from detailed.undead import Tube
from detailed.young_dragon import catmull, limb_tube

META = {"name": "Jawbreaker Beetle", "diam": 50.0, "size": "L", "height": 22.0, "color": (112, 156, 188)}
TAGS = {"category": "monster", "race": "jawbreaker beetle", "creature_type": "beast", "role": "armored brute",
        "weapons": ["mandibles", "horn"], "gear": ["shell shards"], "armor": "none",
        "features": ["layered sugar shell", "crater", "horn", "six legs"], "pose": "advancing, jaws open"}


def build(seed=4818):
    D = META["diam"]
    _, H, R_top = base_dims(D)
    Z = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    c, rad, tilt = Z(0, 5.0, 9.4), np.array([10.6, 12.4, 10.0]), rot_matrix(6, 0, 0)
    dome = Ellipsoid(c, rad, tilt)
    hit = c + tilt @ (rad * _n((0.62, -0.42, 0.66)))
    n = Noise3(1.5, seed)
    layers = [(5.2, 0.8), (4.0, 1.7), (2.9, 2.6), (1.8, 3.5)]  # crater radius and depth of each coat

    def shell(X, Y, Z_):
        d = dome(X, Y, Z_)
        q = np.sqrt((X - hit[0]) ** 2 + (Y - hit[1]) ** 2 + (Z_ - hit[2]) ** 2) + 0.55 * n(X, Y, Z_)
        out = d
        for r, dep in layers:
            out = smax(out, -np.maximum(q - r, -(d + dep)), 0.12)
        seam = np.sqrt(X * X + (d * 0.9) ** 2) - 0.36  # the split between the wing cases
        out = smax(out, -np.where(Y > -2.5, seam, 9.0), 0.25)
        return smax(out, (H + 5.6 - 0.1 * (Y - 5)) - Z_, 1.2)
    ops = [("add", Func(shell, c - rad - 0.6, c + rad + 0.6), 0.0)]
    rng = np.random.default_rng(seed)
    pts = []
    for _ in range(2000):  # raised speckles on the outer coat
        v = _n(rng.normal(size=3))
        p = c + tilt @ (rad * v)
        if v[2] < -0.1 or np.linalg.norm(p - hit) < 6.2 or abs(p[0]) < 1.0 or any(np.linalg.norm(p - q) < 1.9 for q in pts):
            continue
        pts.append(p)
        e = rng.uniform(0.35, 0.75)
        ops.append(("add", Ellipsoid(p, (e, e * rng.uniform(0.8, 1.3), e)), 0.15))
        if len(pts) > 170:
            break
    # belly, thorax and head
    ops += [("add", Ellipsoid(Z(0, 4.6, 5.6), (8.8, 10.8, 3.6)), 0.4), ("add", Ellipsoid(Z(0, -7.6, 8.2), (7.4, 4.4, 5.4)), 0.3),
            ("add", Ellipsoid(Z(0, -12.4, 6.6), (4.4, 3.7, 3.4)), 0.35), ("sub", cd.Ring(Z(0, -9.6, 8.0), (0, 1.0, 0.1), 6.6, 0.3), 0.15)]
    for sx in (-1, 1):
        ops += [("add", Cone(Z(sx * 4.6, -9.6, 11.0), Z(sx * 5.8, -12.6, 13.4), 1.2, 0.25), 0.5),
                ("add", Sphere(Z(sx * 3.4, -13.8, 7.8), 1.15), 0.08), ("add", cd.Ring(Z(sx * 3.3, -13.6, 7.8), (sx * 0.7, -0.6, 0.3), 1.15, 0.36), 0.1)]
        jaw = catmull([Z(sx * 2.2, -14.6, 5.4), Z(sx * 4.8, -17.0, 5.0), Z(sx * 4.6, -20.2, 4.8), Z(sx * 1.4, -22.2, 4.9)], 7)
        ops.append(("add", Tube(jaw, np.interp(np.linspace(0, 1, len(jaw)), (0, 0.4, 1), (1.5, 1.35, 0.3)), exact=True), 0.3))
        for u, L in ((9, 1.7), (13, 1.5), (16, 1.1)):
            ops.append(("add", Cone(jaw[u], jaw[u] + cd.V(-sx * L, -0.35, 0), 0.7, _tip(0.18)), 0.15))
        an = catmull([Z(sx * 2.4, -14.8, 9.0), Z(sx * 5.6, -17.4, 11.6), Z(sx * 9.4, -17.8, 11.0)], 6)
        ops += [("add", Tube(an, [0.52] * len(an)), 0.15)]
        ops += [("add", Cone(an[-1] + cd.V(sx * 0.2, -0.2 * j, 0.1), an[-1] + cd.V(sx * 2.0, -1.5 + 1.1 * j, 0.6 - 0.5 * j), 0.5, 0.42), 0.08) for j in range(3)]
        # legs
        for (hy, kx, ky, kz, fx, fy) in ((-7.4, 11.8, -11.4, 9.4, 14.6, -15.2), (1.0, 14.6, 0.0, 9.0, 18.0, -1.6), (9.0, 12.6, 12.4, 8.8, 14.6, 15.4)):
            hip, kn, an_ = Z(sx * 6.6, hy, 5.0), Z(sx * kx, ky, kz), Z(sx * fx, fy, 1.7)
            ops += [("add", limb_tube([hip, kn], [1.8, 1.35], n_per=6, swell=((0.45, 0.35),)), 0.4), ("add", Sphere(kn, 1.5), 0.15),
                    ("add", Tube([kn, an_], [1.2, 0.72], exact=True), 0.1), ("add", Sphere(an_, 0.95), 0.1)]
            d = _n(cd.V(sx * 0.75, (fy - hy) * 0.06 - 0.35, 0))
            for a in (-0.5, 0.5):
                e = _n(d + cd.V(-d[1] * a, d[0] * a, 0))
                ops.append(("add", Tube([an_, an_ + e * 1.8 + cd.UP * 0.1, an_ + e * 2.9 - cd.UP * 0.9], [0.72, 0.6, 0.3]), 0.12))
            for u in (0.3, 0.55, 0.8):  # spurs
                q = kn + (an_ - kn) * u
                ops.append(("add", Cone(q, q + _n(cd.V(sx * 0.9, 0, 0.7)) * 1.7, 0.55, _tip(0.18)), 0.12))
    horn = catmull([Z(0, -13.6, 9.0), Z(0, -16.6, 12.4), Z(0, -17.6, 16.6), Z(0, -15.6, 20.2)], 8)
    ops.append(("add", Tube(horn, np.linspace(1.75, 0.3, len(horn)), exact=True), 0.7))
    f = cd.figure_field(ops, H, 0.136)
    ground = [cd.frosting(H, R_top, seed, height=0.7)]
    for x, y, a, e in ((15.8, 7.4, 20, 1.9), (9.4, -19.4, 70, 1.5), (-9.8, -19.2, 40, 1.7), (-19.6, 6.6, 100, 1.6)):
        for j in range(3):  # splinters of shell, the coats still showing
            ground.append(("add", Box(Z(x, y, 0.9 + 0.62 * j), (e * (1.25 - 0.22 * j), e * (0.9 - 0.15 * j), 0.42), 0.12, rot_matrix(9, 8, a + 9 * j)), 0.04))
    ground += cd.sprinkle_ops(H, R_top, 70, seed, [(0, 4, 9.5), (15.8, 7.4, 3), (9.4, -19.4, 3), (-9.8, -19.2, 3), (-19.6, 6.6, 3)]
                              + [(sx * x, y, 3.0) for sx in (-1, 1) for x, y in ((14.6, -15.2), (18.0, -1.6), (14.6, 15.4))], 0.7)
    return cd.assemble(D, seed, [f], ground, 0.125)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_jawbreaker_beetle.py",
#  "items": [
#   {"id": "detail:candy_jawbreaker_beetle", "name": "Jawbreaker Beetle", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/candy_jawbreaker_beetle.jpg", "hp": 39, "armor_class": 14, "challenge": 2.0, "stat_block": "Ankheg (SRD 5.1)", "engraved": "HP 39 (Ankheg)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["acid", "slashing"],
#     "environment": ["caves", "feywild", "hills"],
#     "features": ["crater", "horn", "layered sugar shell", "six legs"],
#     "gear": ["shell shards"],
#     "pose": ["advancing, jaws open"],
#     "race": ["jawbreaker beetle"],
#     "role": ["armored brute"],
#     "theme": ["candy"],
#     "weapons": ["horn", "mandibles"]}}
#  ]}
# ///

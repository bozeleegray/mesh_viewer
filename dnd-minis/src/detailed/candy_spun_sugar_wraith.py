"""Spun-Sugar Wraith, Medium, 25 mm base: what is left when a fairground closes in the wrong season. A hooded specter
of cotton candy boils up out of its paper cone, with nothing in the hood but two burnt-sugar embers, one ragged
hand stretched out to pull the warmth from the living.

Built from the confectionery kit (`candy.py`, #481): billows of floss with fibers drawn along the flow, long wisps, a
rolled paper cone standing in a mound of frosting.

Base: piped frosting with sprinkles. Original design. Stand-in stat block: Wraith.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Ellipsoid, Func, Noise3, Sphere, rot_matrix, smax
from detailed import candy as cd
from detailed.canine import _n, _tip
from detailed.undead import Tube
from detailed.young_dragon import catmull, limb_tube

META = {"name": "Spun-Sugar Wraith", "diam": 25.0, "size": "M", "height": 31.0, "color": (206, 158, 200)}
TAGS = {"category": "monster", "race": "spun-sugar wraith", "creature_type": "undead", "role": "life drainer",
        "weapons": ["draining touch"], "gear": ["paper cone"], "armor": "none",
        "features": ["cotton candy body", "empty hood", "ember eyes", "wisps", "clawed hands"], "pose": "boiling out of its cone, one hand outstretched"}


def build(seed=4820):
    D = META["diam"]
    _, H, R_top = base_dims(D)
    Z = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    # floss: trunk swaying up from the cone, shoulders, hood
    ops = [("add", Ellipsoid(Z(0, 1.4, 10.2), (4.3, 4.0, 3.0)), 0.0), ("add", Ellipsoid(Z(0.9, 1.2, 13.6), (3.6, 3.2, 3.6)), 1.4),
           ("add", Ellipsoid(Z(0.4, 0.8, 18.4), (4.3, 3.3, 4.0)), 1.6), ("add", Ellipsoid(Z(0, 0.6, 21.4), (5.4, 3.0, 2.3)), 1.4),
           ("add", Ellipsoid(Z(-0.2, -0.9, 25.6), (3.5, 3.7, 4.2), rot_matrix(14, 0, 0)), 1.3), ("add", Cone(Z(-0.2, 1.4, 28.0), Z(0.8, 5.0, 29.6), 2.0, 0.5), 1.2)]
    rng = np.random.default_rng(seed)
    for z, rad, cnt in ((9.4, 3.7, 9), (12.4, 3.0, 7), (16.0, 3.2, 8), (19.4, 4.0, 9), (22.0, 4.4, 7)):  # billows
        for i in range(cnt):
            a = 2 * math.pi * (i + rng.uniform(-0.3, 0.3)) / cnt
            if z > 21 and math.sin(a) < -0.2:
                continue
            e = rng.uniform(1.25, 1.9)
            ops.append(("add", Sphere(Z(0.4 + rad * math.cos(a), 1.1 + 0.82 * rad * math.sin(a), z + rng.uniform(-0.8, 0.8)), e), 0.5))
    # arms with wide trailing sleeves
    arms = {-1: [Z(-4.2, 0.4, 21.0), Z(-7.2, 0.6, 17.2), Z(-5.8, -4.2, 19.6)], 1: [Z(4.2, 0.4, 21.0), Z(8.2, 0.8, 20.4), Z(7.8, -1.6, 25.0)]}
    for sx, q in arms.items():
        ops += [("add", limb_tube(q, [2.1, 1.7, 1.5], n_per=8), 0.8)]
        for u, L in ((0.45, 4.6), (0.7, 5.6), (0.92, 4.2)):
            p = q[1] + (q[2] - q[1]) * u if u > 0.5 else q[0] + (q[1] - q[0]) * 2 * u
            ops.append(("add", Tube(catmull([p, p + cd.V(sx * 0.4, 0.7, -0.5 * L), p + cd.V(sx * 0.1, 1.9, -L)], 5), np.linspace(1.25, 0.42, 11)), 0.6))
    f = cd.figure_field(cd.stout(ops), H, 0.106, pad=4.0, ground=True)
    # fibers: fine ridges winding up the body, broken by noise
    n1, n2 = Noise3(1.6, seed), Noise3(0.6, seed + 1)
    idx = np.nonzero(np.abs(f.d) < 0.9)
    X = f.lo + f.h * np.stack(idx, 1)
    a = np.arctan2(X[:, 1] - 1.0, X[:, 0] - 0.3)
    w = n1(X[:, 0], X[:, 1], X[:, 2] * 0.6)
    fib = np.abs(np.sin(5.0 * a + 1.15 * (X[:, 2] - H) + 2.4 * w))
    f.d[idx] = (f.d[idx] + 0.30 * (0.5 - np.sqrt(fib)) + 0.13 * n2(X[:, 0], X[:, 1], X[:, 2]) + 0.3 * w).astype(np.float32)
    # hood opening with two embers, then crisp parts
    hc = Z(-0.2, -1.1, 25.3)
    R = rot_matrix(14, 0, 0)
    P = lambda *q: hc + R @ np.array(q, float)  # noqa: E731
    late = [("sub", Ellipsoid(P(0, -3.0, -0.3), (2.15, 2.8, 2.9), R), 0.35), ("add", Ellipsoid(P(0, -0.6, -0.4), (1.7, 1.1, 2.3), R), 0.3)]
    rim = [P(2.35 * math.cos(t), -2.6 - 0.35 * math.sin(t), -0.3 + 3.1 * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 25)]
    fl = config.fdm_pick(1.0, 0.86)  # thicker fingertips stay inside the base
    late.append(("add", Tube(rim, [0.62 + 0.12 * math.sin(3 * t) for t in np.linspace(0, 2 * math.pi, 25)]), 0.35))
    for sx in (-1, 1):
        late.append(("add", Ellipsoid(P(sx * 0.75, -1.75, 0.35), (0.5, 0.5, 0.34), R @ rot_matrix(0, sx * 22, 0)), 0.05))
        hd = arms[sx][2]
        fw = _n((0.12, -1.0, 0.1)) if sx < 0 else _n((0.1, -0.5, 1.0))
        sd = _n(np.cross(fw, (0.0, 0.3, 1.0)))
        up = np.cross(sd, fw)
        late.append(("add", Ellipsoid(hd + fw * 1.3, (0.95, 0.95, 0.95)), 0.4))
        for j, t in enumerate((-0.8, -0.25, 0.3, 0.85)):
            d = _n(fw + sd * t * 0.75)
            k0 = hd + fw * 1.5 + sd * t * 0.8
            late.append(("add", Tube([k0, k0 + d * 1.7 + up * 0.45, k0 + d * 3.0 * fl - up * 0.1, k0 + d * 3.8 * fl - up * 1.0], [0.5, 0.42, 0.36, _tip(0.15)]), 0.12))
        t0 = hd + fw * 1.0 - sd * sx * 0.6
        late.append(("add", Tube([t0, t0 + up * 1.0 + fw * 0.8, t0 + up * 1.1 + fw * 2.0], [0.48, 0.4, _tip(0.2)]), 0.12))
    for q, r0 in (([Z(0.6, 4.4, 29.4), Z(1.6, 6.2, 30.0), Z(2.0, 7.4, 28.6), Z(1.2, 7.4, 27.6)], 0.95), ([Z(-3.4, 2.6, 13.0), Z(-6.2, 4.4, 13.4), Z(-7.2, 4.0, 15.4), Z(-6.0, 3.6, 16.2)], 1.0),
                  ([Z(3.8, 3.2, 14.0), Z(6.6, 4.6, 13.0), Z(8.0, 3.8, 14.6), Z(7.0, 3.2, 15.8)], 1.0)):  # curling wisps
        c = catmull(q, 6)
        late.append(("add", Tube(c, np.linspace(r0, 0.42, len(c))), 0.4))
    # paper cone: rolled, with the free edge of the paper as a spiral step

    def cone(X, Y, Z_):
        x, y, z = X, Y - 1.4, Z_ - H
        q, a_ = np.sqrt(x * x + y * y), np.arctan2(y, x)
        ph = ((a_ - 0.42 * z) / (2 * math.pi)) % 1.0
        d = (q - (1.35 + 0.265 * np.clip(z, 0, 12) + 0.32 * ph)) * 0.9
        return smax(d, z - 9.6 - 0.25 * np.sin(3 * a_), 0.3)
    late.append(("add", Func(cone, (-5, -3.6, H - 0.8), (5, 6.4, H + 10.2)), 0.08))
    f.apply_ops(cd.stout(late))
    ground = [cd.frosting(H, R_top, seed), ("add", Ellipsoid(Z(0, 1.4, 0.4), (4.8, 4.6, 2.3)), 0.6)]
    ground += [("add", Tube([Z(4.0 * math.cos(t) * (1 - t / 26), 1.4 + 3.9 * math.sin(t) * (1 - t / 26), 1.0 + 0.09 * t) for t in np.linspace(0, 12.5, 60)], [0.75] * 60), 0.2)]
    ground += cd.sprinkle_ops(H, R_top, 26, seed, [(0, 1.4, 5.6)])
    return cd.assemble(D, seed, [f], ground, 0.106)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_spun_sugar_wraith.py",
#  "items": [
#   {"id": "detail:candy_spun_sugar_wraith", "name": "Spun-Sugar Wraith", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/candy_spun_sugar_wraith.jpg", "hp": 67, "armor_class": 13, "challenge": 5.0, "stat_block": "Wraith (SRD 5.1)", "engraved": "HP 67 (Wraith)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["necrotic"],
#     "environment": ["feywild", "ruins"],
#     "features": ["clawed hands", "cotton candy body", "ember eyes", "empty hood", "wisps"],
#     "gear": ["paper cone"],
#     "immunity": ["necrotic", "poison"],
#     "pose": ["boiling out of its cone, one hand outstretched"],
#     "race": ["spun-sugar wraith"],
#     "resistance": ["acid", "bludgeoning", "cold", "fire", "lightning", "piercing", "slashing", "thunder"],
#     "role": ["life drainer"],
#     "theme": ["candy"],
#     "weapons": ["draining touch"]}}
#  ]}
# ///

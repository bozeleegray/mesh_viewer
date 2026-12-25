"""Cupcake Mimic, Medium, 25 mm base: the only cupcake on the plate that nobody baked. The paper case has split into a
ring of fangs, a long tongue unrolls across the frosting toward the next guest, two sticky arms drag it forward, and
the cherry on top has opened to show an eye.

Built from the confectionery kit (`candy.py`, #481): a pleated paper case, a piped swirl of frosting tilted back as
the upper jaw, sprinkles, a wafer stick.

Base: piped frosting with sprinkles. Original design. Stand-in stat block: Mimic.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Ellipsoid, Func, Sphere, rot_matrix, smax
from detailed import candy as cd
from detailed.canine import _n, _tip
from detailed.undead import Tube, tube_chunks
from detailed.young_dragon import catmull, limb_tube

META = {"name": "Cupcake Mimic", "diam": 25.0, "size": "M", "height": 21.0, "color": (214, 132, 160)}
TAGS = {"category": "monster", "race": "cupcake mimic", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bite", "sticky pseudopods"], "gear": ["wafer stick"], "armor": "none",
        "features": ["paper case", "piped frosting", "fangs", "long tongue", "cherry eye"], "pose": "lunging, jaws open"}


def build(seed=4815):
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rf = config.r_feature
    G = H + 0.4
    cy, zr = 1.6, 7.0  # axis and rim height of the case

    def case(X, Y, Z):
        q, a = np.sqrt(X * X + (Y - cy) ** 2), np.arctan2(Y - cy, X)
        z = Z - G
        r = 5.6 + 1.9 * np.clip(z / zr, 0, 1.1) + 0.3 * np.sin(26 * a)
        rim = zr + 0.35 * np.sin(26 * a) + 0.3 * np.sin(3 * a)
        d = smax(0.85 * (q - r), z - rim, 0.25)
        return np.maximum(smax(d, -np.maximum(q - r + 1.2, 3.4 - z), 0.3), -z - 0.6)
    ops = [("add", Func(case, (-8.4, cy - 8.4, G - 0.6), (8.4, cy + 8.4, G + zr + 0.8)), 0.0),
           ("add", Ellipsoid((0, cy, G + 3.6), (5.9, 5.9, 2.0)), 0.3)]  # gullet
    # upper jaw: a swirl of frosting, hinged at the back
    Rj = rot_matrix(-24, 0, 0)
    hinge = np.array([0, cy + 6.2, G + zr + 0.2])
    P = lambda x, y, z: hinge + Rj @ (np.array([x, y - 6.2, z], float))  # noqa: E731
    ops.append(("add", Ellipsoid(P(0, 0, 1.4), (7.4, 7.4, 1.9), Rj), 0.2))
    ops.append(("sub", Ellipsoid(P(0, -0.6, -0.5), (6.0, 6.2, 1.2), Rj), 0.3))
    t = np.linspace(0, 1, 150)
    ang = 2 * math.pi * 3.6 * t
    rad = 6.0 * (1 - t) ** 0.85
    sw = np.array([P(r * math.cos(a), r * math.sin(a), 2.1 + 7.4 * u) for r, a, u in zip(rad, ang, t)])
    ops += [("add", tb, 0.1) for tb in tube_chunks(sw, np.interp(t, (0, 0.6, 1), (1.75, 1.6, 0.9)), 14, exact=True)]
    ops.append(("add", Cone(P(0, 0, 1.5), P(0, 0, 8.0), 5.2, 1.0), 0.3))
    rng = np.random.default_rng(seed)
    for _ in range(26):  # sprinkles on the frosting
        i = rng.integers(4, 120)
        o = _n(sw[i] - P(0, 0, 2.1 + 7.4 * t[i] - 1.4))
        q = sw[i] + o * np.interp(t[i], (0, 0.6, 1), (1.75, 1.6, 0.9))
        d = _n(np.cross(o, rng.normal(size=3))) * 0.55
        ops.append(("add", Cone(q - d, q + d, rf(0.33)), 0.04))
    # cherry eye with its stem
    ch = P(0, -0.5, 10.6)
    look = _n((0.1, -1.0, 0.12))
    ops += [("add", Sphere(ch, 2.05), 0.15), ("add", cd.Ring(ch + look * 1.35, look, 1.4, 0.34), 0.1), ("add", Sphere(ch + look * 0.75, 1.5), 0.04),
            ("sub", Ellipsoid(ch + look * 2.3, (0.24, 0.5, 0.95)), 0.05),
            ("add", Tube(catmull([ch + cd.UP * 1.7, ch + cd.V(0.4, 0.6, 3.6), ch + cd.V(1.7, 1.2, 5.2)], 5), [rf(0.46)] * 11), 0.12)]
    # fangs in both jaws
    for a in np.radians(np.linspace(-172, -8, 13)):
        L = 2.5 if abs(math.degrees(a) + 90) in range(24, 34) else 1.7
        x, y = 7.0 * math.cos(a), 7.0 * math.sin(a)
        ops.append(("add", Cone((x, cy + y, G + zr - 0.4), (x * 0.93, cy + y * 0.97, G + zr + L * 0.9), 0.66, _tip(0.14)), 0.08))
    for a in np.radians(np.linspace(-165, -15, 12)):
        L = 3.0 if abs(math.degrees(a) + 90) > 18 and abs(math.degrees(a) + 90) < 36 else 1.9
        x, y = 6.7 * math.cos(a), 6.7 * math.sin(a)
        ops.append(("add", Cone(P(x, y, 0.4), P(x * 0.95, y * 0.98, -L), 0.7, _tip(0.14)), 0.1))
    # tongue over the rim and across the base
    tg = catmull([(0.6, 2.0, G + 5.2), (0.3, -2.6, G + 7.0), (0.0, -5.9, G + 7.9), (-0.3, -8.2, G + 5.6), (-0.8, -8.6, G + 2.6),
                  (-2.6, -8.9, G + 1.0), (-5.4, -7.6, G + 0.9), (-7.0, -5.6, G + 1.6), (-8.4, -5.4, G + 2.9)], 7)
    r = np.linspace(1.7, 0.75, len(tg))
    ops += [("add", tb, 0.1) for tb in tube_chunks(tg, r, 14, exact=True)]
    side = np.gradient(tg, axis=0)
    for sg in (-1, 1):  # widen it into a strap
        off = np.array([_n(np.cross(v, (0.25, -1.0, 0.45))) for v in side]) * (0.75 * r)[:, None] * sg
        ops += [("add", tb, 0.25) for tb in tube_chunks(tg + off, 0.78 * r, 14, exact=True)]
    # sticky arms
    for sx, el, hd in ((1, (9.6, -1.8, G + 6.6), (8.0, -6.0, G + 1.1)), (-1, (-9.8, 0.6, G + 6.0), (-9.4, -1.6, G + 1.0))):
        hd = np.array(hd)
        ops.append(("add", limb_tube([(sx * 6.0, 1.0, G + 5.0), el, hd + cd.UP * 1.2, hd], [1.5, 0.95, 0.85, 1.1], n_per=9), 0.5))
        for a in (-0.9, -0.3, 0.3, 0.9):
            d = _n((a + 0.1 * sx, -1.0, 0.0))
            ops.append(("add", Tube([hd, hd + d * 1.1 + cd.UP * 0.35, hd + d * 1.9 - cd.UP * 0.35], [0.6, 0.48, 0.42]), 0.15))
    # wafer stick in the frosting
    w0, wd = P(3.0, 2.2, 5.0), _n(Rj @ np.array([0.5, 0.25, 1.0]))
    ops.append(("add", cd.TwistTube([w0, w0 + wd * 3.2, w0 + wd * 6.4], 0.95, n=2, amp=0.14, pitch=1.8), 0.05))
    ops.append(("sub", Cone(w0 + wd * config.fdm_pick(5.6, 7.0), w0 + wd * 7.5, 0.42), 0.03))  # its wall is too thin for FDM
    f = cd.figure_field(cd.stout(ops), H, 0.116)
    ground = [cd.frosting(H, R_top, seed, height=0.5)] + cd.sprinkle_ops(H, R_top, 16, seed, [(0, cy, 7.2), (-3, -8.6, 2.4), (-7, -5.8, 2.2)], 0.5)
    return cd.assemble(D, seed, [f], ground, 0.109)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_cupcake_mimic.py",
#  "items": [
#   {"id": "detail:candy_cupcake_mimic", "name": "Cupcake Mimic", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/candy_cupcake_mimic.jpg", "hp": 58, "armor_class": 12, "challenge": 2.0, "stat_block": "Mimic (SRD 5.1)", "engraved": "HP 58 (Mimic)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["acid", "bludgeoning", "piercing"],
#     "environment": ["feywild", "urban"],
#     "features": ["cherry eye", "fangs", "long tongue", "paper case", "piped frosting"],
#     "gear": ["wafer stick"],
#     "immunity": ["acid"],
#     "pose": ["lunging, jaws open"],
#     "race": ["cupcake mimic"],
#     "role": ["ambusher"],
#     "theme": ["candy"],
#     "weapons": ["bite", "sticky pseudopods"]}}
#  ]}
# ///

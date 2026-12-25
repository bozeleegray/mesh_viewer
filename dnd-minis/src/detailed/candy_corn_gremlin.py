"""Candy Corn Gremlin, Small, 25 mm base: a knee-high pest of the candy realm, a living kernel of candy corn with a
grin too wide for it, all elbows and long fingers. It comes bounding over a spill of its own kind, brandishing a
two-tined pastry fork.

Built from the confectionery kit (`candy.py`, #481): a body in three stepped sugar bands, stringy limbs, long pointed
ears, hooked claws and a jagged open grin.

Base: piped frosting with loose candy corn and sprinkles. Original design. Stand-in stat block: Goblin.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Ellipsoid, Func, Sphere, rot_matrix
from detailed import candy as cd
from detailed.canine import FlatCone, _n, _tip
from detailed.undead import Tube
from detailed.young_dragon import limb_tube

META = {"name": "Candy Corn Gremlin", "diam": 25.0, "size": "S", "height": 18.5, "color": (226, 148, 62)}
TAGS = {"category": "monster", "race": "candy corn gremlin", "creature_type": "fey", "role": "minion",
        "weapons": ["pastry fork", "claws"], "gear": ["candy corn"], "armor": "none",
        "features": ["candy corn body", "wide grin", "long ears", "sharp teeth"], "pose": "leaping forward, fork raised"}
TOP = 18.6


def build(seed=4813):
    D = META["diam"]
    _, H, R_top = base_dims(D)
    Rb = rot_matrix(10, -6, 8)
    c = np.array([0.0, 0.6, H + 5.6])
    P = lambda *q: c + Rb @ np.array(q, float)  # noqa: E731
    E = lambda q, r, M=None: Ellipsoid(P(*q), r, Rb if M is None else Rb @ M)  # noqa: E731
    ops = [("add", E((0, 0, 1.2), (4.7, 3.8, 2.9)), 0.0), ("add", E((0, 0, 4.0), (4.1, 3.4, 3.4)), 1.2),
           ("add", E((0, 0, 7.4), (3.0, 2.6, 3.2)), 1.4), ("add", E((0, 0, 10.6), (1.9, 1.75, 2.7)), 1.2),
           ("add", E((0, 0.1, 12.6), (1.05, 1.0, 1.5)), 0.8)]
    for z in (5.35, 9.3):  # grooves between the three colors
        ops.append(("sub", Func(lambda X, Y, Z, z=z: np.abs((X - c[0]) * Rb[0, 2] + (Y - c[1]) * Rb[1, 2] + (Z - c[2]) * Rb[2, 2] - z) - 0.14,
                                c - 7, c + np.array([7, 7, 14.0])), 0.12))
        ops.append(("add", E((0, 0, z), (3.55, 3.0, 1.2) if z < 7 else (2.15, 1.95, 1.2)), 0.05))
    # the grin, across the two lower bands
    lip = [(x, -3.75 + 0.075 * x * x, 2.7 + 0.13 * x * x) for x in np.linspace(-3.3, 3.3, 9)]
    for a, b in zip(lip[:-1], lip[1:]):
        ops.append(("sub", Cone(P(*a), P(*b), 1.02 - 0.2 * abs(a[0]) / 3.3, 1.02 - 0.2 * abs(b[0]) / 3.3), 0.1))
    for i, x in enumerate(np.linspace(-2.75, 2.75, 8)):
        y, z = -3.2 + 0.085 * x * x, 2.7 + 0.13 * x * x
        ops += [("add", Cone(P(x, y, z + 1.25), P(x + 0.1, y - 0.15, z - 0.05), 0.58, _tip(0.24)), 0.04),
                ("add", Cone(P(x + 0.35, y + 0.1, z - 1.2), P(x + 0.35, y - 0.1, z + 0.0), 0.55, _tip(0.24)), 0.04)]
    for sx in (-1, 1):  # eyes, brows, ears
        ops += [("add", Sphere(P(sx * 1.45, -2.5, 6.9), 1.12), 0.06), ("sub", Sphere(P(sx * 1.3, -3.72, 6.85), 0.42), 0.05),
                ("add", Tube([P(sx * 0.35, -3.15, 7.25), P(sx * 1.4, -3.35, 8.05), P(sx * 2.7, -2.4, 8.7)], [0.5, 0.5, 0.36]), 0.1),
                ("add", FlatCone(P(sx * 2.7, 0.2, 7.2), P(sx * 7.6, 1.8, 10.2), 1.35, 0.3, 0.9, side=Rb @ np.array([-sx * 0.5, 0, 0.85]), rr=0.3), 0.3),
                ("sub", FlatCone(P(sx * 3.6, -0.35, 7.7), P(sx * 6.4, 0.65, 9.4), 0.65, 0.2, 0.55, side=Rb @ np.array([-sx * 0.5, 0, 0.85]), rr=0.15), 0.1)]
    ops.append(("add", Cone(P(0, -3.0, 5.6), P(0, -4.6, 5.2), 0.55, 0.4), 0.15))
    # legs: the right one planted ahead, the left one kicking off behind
    legs = {-1: [P(-2.4, -0.4, 0.4), (-4.6, -4.0, H + 4.6), (-3.6, -2.8, H + 1.9), (-3.8, -5.4, H + 0.95)],
            1: [P(2.4, 0.6, 0.2), (4.9, 1.8, H + 3.6), (3.6, 5.2, H + 2.6), (4.0, 4.6, H + 0.9)]}
    for sx, pts in legs.items():
        pts = [np.asarray(q, float) for q in pts]
        ops.append(("add", limb_tube(pts, [1.15, 0.85, 0.62, 0.75], n_per=8, swell=((0.34, 0.15),)), 0.35))
        fw = _n(np.array([sx * 0.15, -1.0, 0.0]))
        for a in (-0.55, 0, 0.55):
            d = _n(fw + np.array([a, 0, 0]))
            t = pts[-1] + d * 1.9
            t[2] = H + 0.95
            ops += [("add", Cone(pts[-1], t, 0.55, 0.42), 0.15), ("add", Cone(t, t + d * 0.9 - cd.UP * 0.3, 0.38, _tip(0.12)), 0.05)]
    # arms: fork overhead in the right hand, the left clawing forward
    hr, hl = np.array([-7.4, -1.6, H + 14.0]), np.array([7.0, -5.0, H + 9.6])
    ops += [("add", limb_tube([P(-3.6, -0.3, 4.4), (-7.6, 0.6, H + 9.6), hr], [0.95, 0.68, 0.62], n_per=10, swell=((0.5, 0.12),)), 0.3),
            ("add", limb_tube([P(3.6, -0.4, 4.2), (7.2, -0.6, H + 8.2), hl], [0.95, 0.68, 0.62], n_per=10, swell=((0.5, 0.12),)), 0.3),
            ("add", Sphere(hr, 1.05), 0.2), ("add", Ellipsoid(hl, (0.95, 0.75, 0.95)), 0.2)]
    for a in np.linspace(-0.8, 0.8, 4):
        d1, d2 = _n((a, -1.0, 0.55)), _n((a * 0.7, -1.0, -0.5))
        ops += [("add", Tube([hl, hl + d1 * 1.6, hl + d1 * 1.6 + d2 * 1.2], [0.48, 0.44, 0.4]), 0.08),
                ("add", Cone(hl + d1 * 1.6 + d2 * 1.1, hl + d1 * 1.6 + d2 * 2.1 - cd.UP * 0.2, 0.4, _tip(0.2)), 0.04)]
    fd = _n((0.5, -0.45, 0.75))
    sd = _n(np.cross(fd, (0.2, 1.0, 0.1)))
    ops.append(("add", Cone(hr - fd * 4.8, hr + fd * 3.6, config.r_haft(0.5)), 0.08))
    for i in range(4):
        q = hr + fd * (-0.6 + 0.42 * i) - sd * 0.1
        ops.append(("add", Cone(q + np.array([-0.55, -0.55, 0]), q + np.array([0.5, -0.65, 0]), 0.33), 0.06))
    y0 = hr + fd * 3.6
    for sg in (-1, 1):
        ops.append(("add", Tube([y0, y0 + sd * sg * 0.95 + fd * 0.5, y0 + sd * sg * 1.0 + fd * 3.4], [0.5, 0.48, 0.2]), 0.06))
    f = cd.figure_field(cd.stout(ops), H, 0.085)
    ground = [cd.frosting(H, R_top, seed)]
    spots = [(-7.0, 2.6, 0.4), (-5.2, 5.8, 2.2), (0.2, 7.8, 4.0), (7.8, -1.4, 5.4), (4.6, -7.6, 1.0), (-0.6, -8.4, 3.0)]
    for x, y, a in spots:
        ground += cd.corn_ops((x, y, H + 1.2), (np.cos(a), np.sin(a), 0.1), 2.9, 1.05)
    ground += cd.sprinkle_ops(H, R_top, 16, seed, [(x, y, 2.4) for x, y, _ in spots] + [(-3.8, -6, 2.6), (4, 4, 2.4)])
    return cd.assemble(D, seed, [f], ground, 0.09)


def measure_height(m):
    """Tip of the kernel above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_corn_gremlin.py",
#  "items": [
#   {"id": "detail:candy_corn_gremlin", "name": "Candy Corn Gremlin", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.5, "preview": "dnd-minis/previews/detail/candy_corn_gremlin.jpg", "hp": 7, "armor_class": 15, "challenge": 0.25, "stat_block": "Goblin (SRD 5.1)", "engraved": "HP 7 (Goblin)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["feywild", "forest", "grassland"],
#     "features": ["candy corn body", "long ears", "sharp teeth", "wide grin"],
#     "gear": ["candy corn"],
#     "pose": ["leaping forward, fork raised"],
#     "race": ["candy corn gremlin"],
#     "role": ["minion"],
#     "theme": ["candy"],
#     "weapons": ["claws", "pastry fork"]}}
#  ]}
# ///

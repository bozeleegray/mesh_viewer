"""Licorice Serpent, Large, 50 mm base: a constrictor of twisted black licorice, six strands wound as tight as cable.
It rises out of its own coils to strike, jaws wide, a forked red-lace tongue between its fangs. The tail has come
unraveled into loose strands, and layered licorice sweets lie in the loops of its body.

Built from the confectionery kit (`candy.py`, #481): one seamless tube with the strands cut into it, a smooth viper's
head, layered sweets.

Base: piped frosting with sprinkles. Original design. Stand-in stat block: Constrictor Snake.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere, rot_matrix
from detailed import candy as cd
from detailed.canine import _n, _tip
from detailed.undead import Tube, tube_chunks
from detailed.young_dragon import catmull

META = {"name": "Licorice Serpent", "diam": 50.0, "size": "L", "height": 27.0, "color": (74, 62, 78)}
TAGS = {"category": "monster", "race": "licorice serpent", "creature_type": "beast", "role": "constrictor",
        "weapons": ["bite", "constriction"], "gear": ["layered sweets"], "armor": "none",
        "features": ["twisted strands", "fangs", "forked tongue", "unraveled tail"], "pose": "rearing out of its coils to strike"}


def sweet_ops(c, e, Rz, layers=3):
    """Layered licorice sweet: a cube of sugar paste with dark seams."""
    M = rot_matrix(0, 0, Rz)
    c = np.asarray(c, float)
    ops = [("add", Box(c, (e, e, 0.95 * e), 0.35, M), 0.05)]
    for z in np.linspace(-0.95 * e, 0.95 * e, layers + 1)[1:-1]:
        for ax in (0, 1):
            for sg in (-1, 1):
                p, q = M[:, ax] * sg * e, M[:, 1 - ax] * e
                ops.append(("sub", Cone(c + p - q + cd.UP * z, c + p + q + cd.UP * z, 0.22), 0.04))
    return ops


def build(seed=4816):
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rf = config.r_feature
    ctrl = [(0, -10.6, 23.6), (0, -7.6, 24.2), (0.2, -4.0, 22.4), (0.4, -2.0, 18.4), (0.2, -2.4, 13.6), (-1.2, -5.0, 9.6),
            (-5.6, -9.4, 6.9), (-12.0, -8.6, 4.3), (-15.6, -1.0, 3.6), (-12.8, 8.6, 3.5), (-3.4, 14.2, 3.4), (7.6, 12.6, 3.3),
            (14.8, 4.8, 3.2), (15.4, -5.4, 3.0), (9.0, -14.0, 2.7), (-1.6, -17.0, 2.4), (-11.6, -16.0, 1.9), (-18.4, -10.0, 1.5)]
    P = catmull([(x, y, H + z) for x, y, z in ctrl], 14)
    s = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    u = np.arange(0, s[-1], 0.35)
    P = np.stack([np.interp(u, s, P[:, i]) for i in range(3)], 1)
    L = u[-1]
    r = np.interp(u, [0, 5, 12, 22, 40, 80, 110, L], [2.0, 2.15, 2.5, 2.9, 3.2, 2.9, 2.2, 1.3])
    ops = [("add", tb, 0.1) for tb in tube_chunks(P, r, 24, exact=True)]
    f = cd.figure_field(ops, H, 0.136, pad=8.0)
    cd.twist_pass(f, P, u, r, n=6, amp=0.75, pitch=17.0, fade=(1.0, 5.0))
    # head: a smooth wedge, jaws open
    hc = P[0] + cd.V(0, -0.4, 0.2)
    R = rot_matrix(6, 0, 0)
    Q = lambda *q: hc + R @ np.array(q, float)  # noqa: E731
    E = lambda q, e, M=None: Ellipsoid(Q(*q), e, R if M is None else R @ M)  # noqa: E731
    Rj = rot_matrix(38, 0, 0)
    J = lambda x, y, z: Q(*(np.array([0, 0.6, -0.8]) + Rj @ np.array([x, y, z], float)))  # noqa: E731
    head = [("add", E((0, -0.4, 0.5), (3.1, 3.2, 1.9)), 0.8), ("add", E((0, -3.9, 0.45), (2.3, 3.2, 1.25), rot_matrix(6, 0, 0)), 0.9),
            ("sub", E((0, -4.6, -1.5), (2.2, 4.4, 1.0), rot_matrix(14, 0, 0)), 0.25),
            ("add", Ellipsoid(J(0, -3.3, -0.6), (2.1, 3.7, 0.75), R @ Rj), 0.45),
            ("sub", Ellipsoid(J(0, -3.6, 0.35), (1.45, 2.9, 0.6), R @ Rj), 0.2)]
    for sx in (-1, 1):
        head += [("add", E((sx * 1.95, -0.3, -0.1), (1.35, 2.2, 1.35)), 0.6),  # venom glands
                 ("add", Tube([Q(sx * 0.8, -4.0, 1.75), Q(sx * 1.75, -2.4, 2.2), Q(sx * 2.4, -0.6, 1.9)], [0.35, 0.5, 0.35]), 0.25),
                 ("add", E((sx * 1.95, -2.3, 1.25), (0.62, 0.95, 0.68)), 0.05), ("sub", E((sx * 2.55, -2.45, 1.3), (0.24, 0.16, 0.55)), 0.04),
                 ("sub", Sphere(Q(sx * 0.65, -6.95, 0.75), 0.26), 0.06),
                 ("add", Tube([Q(sx * 1.05, -5.7, -0.1), Q(sx * 1.1, -6.0, -1.5), Q(sx * 1.05, -5.6, -3.0)], [0.58, 0.44, _tip(0.13)]), 0.1),
                 ("add", Tube([J(sx * 0.95, -6.1, -0.3), J(sx * 0.95, -6.2, 0.9)], [0.46, _tip(0.13)]), 0.08)]
        a = J(0, -4.0, 0.4)
        head.append(("add", Tube([J(0, -1.0, 0.0), a, a + cd.V(sx * 0.25, -2.6, 0.5), a + cd.V(sx * 1.5, -4.6, 1.4)], [0.6, 0.52, 0.44, 0.34]), 0.08))
    # the tail comes apart into strands
    e, t = P[-4], _n(P[-1] - P[-6])
    sd = _n(np.cross(t, cd.UP))
    for k, (a, b, w) in enumerate(((-1.0, 0.0, 0.0), (0.9, 0.3, 0.2), (0.1, 1.5, 1.4), (-0.4, 0.6, 3.0), (0.4, -0.1, 0.4))):
        q = [e, e + t * 1.6 + sd * a * 0.6 + cd.UP * 0.2 * b, e + t * (3.0 - 0.3 * k) + sd * a * 1.9 + cd.UP * b, e + t * (3.7 - 0.5 * k) + sd * a * 3.4 + cd.UP * (w + 0.1)]
        q = catmull(q, 6)
        q[:, 2] = np.maximum(q[:, 2], H + 0.9)
        rad = np.sqrt(q[:, 0] ** 2 + q[:, 1] ** 2)
        q[:, :2] *= np.minimum(1.0, 23.2 / rad)[:, None]
        head.append(("add", Tube(q, np.linspace(0.75, 0.46, len(q))), 0.12))
    f.apply_ops(head)
    ground = [cd.frosting(H, R_top, seed, height=0.7), cd.gumdrop((5.4, 5.6, H), 2.4, seed=4), cd.gumdrop((-18.2, 11.0, H), 2.0, seed=5)]
    ground += sweet_ops((-4.6, 3.8, H + 2.5), 2.3, 25) + sweet_ops((-1.6, 6.6, H + 2.1), 1.9, 60) + sweet_ops((-4.0, 3.6, H + 6.2), 1.9, 48)
    ground += sweet_ops((18.6, -12.2, H + 2.0), 1.8, 15) + cd.wrapped_ops((7.4, -4.4, H + 1.9), (0.8, 0.5, 0.05), 1.7)
    ground += cd.sprinkle_ops(H, R_top, 60, seed, [(-3, 5, 5.5), (5.4, 5.6, 3), (18.6, -12.2, 3.4), (7.4, -4.4, 4)], 0.7)
    return cd.assemble(D, seed, [f], ground, 0.126)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_licorice_serpent.py",
#  "items": [
#   {"id": "detail:candy_licorice_serpent", "name": "Licorice Serpent", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 27.0, "preview": "dnd-minis/previews/detail/candy_licorice_serpent.jpg", "hp": 13, "armor_class": 12, "challenge": 0.25, "stat_block": "Constrictor Snake (SRD 5.1)", "engraved": "HP 13 (Constrictor Snake)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["feywild", "forest", "swamp"],
#     "features": ["fangs", "forked tongue", "twisted strands", "unraveled tail"],
#     "gear": ["layered sweets"],
#     "pose": ["rearing out of its coils to strike"],
#     "race": ["licorice serpent"],
#     "role": ["constrictor"],
#     "theme": ["candy"],
#     "weapons": ["bite", "constriction"]}}
#  ]}
# ///

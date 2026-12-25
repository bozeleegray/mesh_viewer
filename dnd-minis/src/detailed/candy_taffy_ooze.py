"""Taffy Ooze, Large, 50 mm base: a vat of saltwater taffy that kept on pulling itself. It heaves up a twisted trunk
that folds over at the top into a slack, stringing maw, and throws out ropes of itself to stick to anything that
moves. A helmet, a wheel and a wrapped sweet are already on their way in.

Built from the confectionery kit (`candy.py`, #481): pulled strands wound round a leaning trunk, sagging folds at the
foot, strings across the mouth.

Base: piped frosting under a spreading skirt of taffy, sprinkles. Original design. Stand-in stat block: Ochre Jelly.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Displace, Ellipsoid, Noise3, Sphere, rot_matrix
from detailed import candy as cd
from detailed.canine import _basis, _n
from detailed.undead import Tube, tube_chunks
from detailed.young_dragon import catmull

META = {"name": "Taffy Ooze", "diam": 50.0, "size": "L", "height": 29.0, "color": (150, 196, 178)}
TAGS = {"category": "monster", "race": "taffy ooze", "creature_type": "ooze", "role": "engulfer", "weapons": ["sticky pseudopods"],
        "gear": ["helmet", "cart wheel", "wrapped sweet"], "armor": "none", "features": ["pulled strands", "stringing maw", "ropes"],
        "pose": "rearing up and folding over its prey"}


def build(seed=4819):
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rf = config.r_feature
    Z = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    P = catmull([Z(0.6, 5.6, 1.0), Z(0.2, 5.4, 6.0), Z(-0.8, 5.0, 12.0), Z(-0.6, 3.6, 18.0), Z(0.2, 0.0, 22.8), Z(0.6, -4.6, 23.6)], 12)
    s = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    r = np.interp(s, (0, 5, 11, 18, 24, s[-1]), (9.4, 7.6, 5.9, 5.3, 5.6, 5.4))
    ops = [("add", tb, 0.1) for tb in tube_chunks(P, r, 20, exact=True)]
    f = cd.figure_field(ops, H, 0.145, pad=16.0)
    cd.twist_pass(f, P, s, r, n=9, amp=1.5, pitch=46.0, band=2.2)
    n = Noise3(3.4, seed)
    more = []
    # folds slumping round the foot
    for z, R0, rr, a0 in ((1.6, 12.6, 2.3, 0.0), (3.9, 10.2, 2.1, 1.7), (6.2, 8.0, 1.8, 3.0)):
        q = [Z(0.4 + (R0 + 1.5 * math.sin(3 * a + a0)) * math.cos(a), 3.4 + (0.93 * R0 + 1.3 * math.cos(2 * a + a0)) * math.sin(a),
               z + 0.7 * math.sin(2 * a + a0)) for a in np.linspace(0, 2 * math.pi, 49)]
        more += [("add", tb, 0.45) for tb in tube_chunks(q, [rr * (1 + 0.22 * math.sin(5 * t + a0)) for t in np.linspace(0, 2 * math.pi, 49)], 12, exact=True)]
    # the maw: the end of the trunk folded open, strings of taffy across it
    m0 = P[-1]
    md = _n((0.05, -1.0, -0.28))
    B = _basis(md, cd.UP)
    more += [("add", Ellipsoid(m0 + md * 0.6, (6.6, 6.2, 3.8), B), 1.5), ("sub", Ellipsoid(m0 + md * 4.0, (4.6, 4.1, 5.8), B), 0.8)]
    lip = [m0 + md * (2.4 + 0.6 * math.sin(3 * a)) + B[:, 0] * 5.5 * math.cos(a) + B[:, 1] * 5.0 * math.sin(a) for a in np.linspace(0, 2 * math.pi, 41)]
    more += [("add", tb, 0.4) for tb in tube_chunks(lip, [1.25 + 0.3 * math.sin(4 * a) for a in np.linspace(0, 2 * math.pi, 41)], 10, exact=True)]
    for x, sag in ((-3.6, 0.4), (-1.9, -0.7), (-0.2, 0.5), (1.6, -0.5), (3.4, 0.6)):
        h = 5.0 * math.sqrt(max(0.1, 1 - (x / 5.5) ** 2))
        a, b = m0 + md * 2.6 + B[:, 0] * x + B[:, 1] * h, m0 + md * 2.4 + B[:, 0] * (x + sag) - B[:, 1] * h
        mid = (a + b) / 2 + md * 0.5
        more.append(("add", Tube(catmull([a, mid, b], 6), np.interp(np.linspace(0, 1, 13), (0, 0.5, 1), (1.05, 0.46, 1.15))), 0.4))
    for x, L in ((-4.2, 3.4), (-1.0, 6.4), (2.6, 4.4), (4.8, 2.4)):  # drips from the lower lip
        a = m0 + md * 2.4 + B[:, 0] * x - B[:, 1] * 5.2 * math.sqrt(1 - (x / 6.2) ** 2)
        more += [("add", Cone(a, a - cd.UP * L, 1.25, 0.5), 0.7), ("add", Sphere(a - cd.UP * L, 0.85), 0.4)]
    # ropes: reaching to the figure's right and left, sticking to the ground
    ropes = [([Z(-4.4, 2.4, 13.4), Z(-11.0, -2.4, 17.6), Z(-15.6, -8.6, 13.4), Z(-16.2, -11.6, 6.6), Z(-15.4, -13.2, 1.0)], (2.6, 1.7, 1.35, 1.3, 2.3)),
             ([Z(4.4, 3.0, 12.2), Z(11.4, 0.0, 14.6), Z(16.4, -4.6, 11.6), Z(18.0, -7.0, 14.4), Z(17.2, -9.0, 17.2)], (2.6, 1.8, 1.5, 1.35, 1.7)),
             ([Z(5.6, 9.6, 9.0), Z(12.4, 12.4, 10.0), Z(16.4, 11.6, 5.0), Z(17.4, 11.0, 0.8)], (2.4, 1.6, 1.3, 2.2)),
             ([Z(-5.6, 8.4, 9.4), Z(-12.6, 11.0, 12.0), Z(-16.8, 10.4, 7.6), Z(-17.0, 10.0, 0.8)], (2.4, 1.5, 1.2, 2.2))]
    for q, rr in ropes:
        more.append(("add", cd.TwistTube(q, rr, n=4, amp=0.3, pitch=11.0), 0.9))
    for a in np.linspace(0, 2 * math.pi, 5, endpoint=False):  # the free end splays into fingers
        e = Z(17.2, -9.0, 17.2)
        d = _n(cd.V(math.cos(a) * 0.8, -0.5, 0.45 + math.sin(a) * 0.8))
        more.append(("add", Tube([e, e + d * 2.4, e + d * 4.0 - cd.UP * 0.7], [1.0, 0.62, 0.5]), 0.4))
    f.apply_ops(more)
    # what it has caught
    hc, Mh = Z(-9.8, -7.4, 4.2), rot_matrix(-28, 26, 20)
    HP = lambda *q: hc + Mh @ np.array(q, float)  # noqa: E731
    junk = [("add", Ellipsoid(hc, (3.1, 3.4, 3.6), Mh), 0.35), ("add", cd.Ring(HP(0, 0, 0.1), Mh[:, 2], 3.25, 0.5), 0.08),
            ("add", Tube([HP(0, -3.4, 0.4), HP(0, -2.5, 2.6), HP(0, 0, 3.8), HP(0, 2.5, 2.6)], [0.42] * 4), 0.1),
            ("add", Cone(HP(0, -3.4, 0.2), HP(0, -3.5, -2.4), 0.5), 0.1)]
    wc, wn = Z(9.6, -8.6, 5.4), _n((0.5, -0.8, 0.42))
    W = _basis(wn, cd.UP)
    junk += [("add", cd.Ring(wc, wn, 4.4, 0.75), 0.3), ("add", Cone(wc - wn * 0.9, wc + wn * 0.9, 1.0), 0.05)]
    junk += [("add", Cone(wc, wc + (W[:, 0] * math.cos(a) + W[:, 1] * math.sin(a)) * 4.4, 0.52), 0.08) for a in np.arange(8) * math.pi / 4 + 0.2]
    junk += [("add", Tube(catmull([Z(6.0, -3.0, 5.0), Z(8.4, -6.4, 8.2), Z(9.6, -10.6, 7.6), Z(8.0, -12.0, 3.0)], 6), np.linspace(1.9, 1.0, 19)), 0.4)]
    f.apply_ops(junk)
    skirt = Displace(Ellipsoid(Z(0, 0.6, 0.4), (17.6, 16.6, 2.3)), lambda X, Y, Z_: 1.5 * n(X, Y, 0 * Z_), 1.6)
    ground = [cd.frosting(H, R_top, seed, height=0.7), ("add", skirt, 0.4)]
    ground += cd.wrapped_ops(Z(-0.4, -14.6, 2.6), (0.9, -0.3, 0.25), 1.9)
    ground += cd.sprinkle_ops(H, R_top, 50, seed, [(0, 0.6, 16.4)], 0.7)
    return cd.assemble(D, seed, [f], ground, 0.125)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_taffy_ooze.py",
#  "items": [
#   {"id": "detail:candy_taffy_ooze", "name": "Taffy Ooze", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 29.0, "preview": "dnd-minis/previews/detail/candy_taffy_ooze.jpg", "hp": 45, "armor_class": 8, "challenge": 2.0, "stat_block": "Ochre Jelly (SRD 5.1)", "engraved": "HP 45 (Ochre Jelly)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["ooze"],
#     "damage": ["acid", "bludgeoning"],
#     "environment": ["feywild", "swamp"],
#     "features": ["pulled strands", "ropes", "stringing maw"],
#     "gear": ["cart wheel", "helmet", "wrapped sweet"],
#     "immunity": ["lightning", "slashing"],
#     "pose": ["rearing up and folding over its prey"],
#     "race": ["taffy ooze"],
#     "resistance": ["acid"],
#     "role": ["engulfer"],
#     "theme": ["candy"],
#     "weapons": ["sticky pseudopods"]}}
#  ]}
# ///

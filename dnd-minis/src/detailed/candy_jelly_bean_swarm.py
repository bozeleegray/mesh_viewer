"""Jelly Bean Swarm, Medium, 25 mm base: a stampede of jelly beans on stubby legs, each no longer than a thumb, that
buries whatever it catches. They pour over one another in a heap; one has got hold of a spoon, and a boot sticks out
of the pile where the last traveler was.

Built from the confectionery kit (`candy.py`, #481): bent beans with round eyes, gnashing mouths and four legs each.

Base: piped frosting with sprinkles. Original design. Stand-in stat block: Swarm of Rats.

Conventions: millimetres, Z up, the swarm faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Ellipsoid, Sphere, rot_matrix
from detailed import candy as cd
from detailed.canine import _basis, _n, _tip
from detailed.undead import Tube

META = {"name": "Jelly Bean Swarm", "diam": 25.0, "size": "M", "height": 13.0, "color": (196, 84, 120)}
TAGS = {"category": "monster", "race": "jelly bean", "creature_type": "construct", "role": "swarm", "weapons": ["bites"],
        "gear": ["spoon", "boot"], "armor": "none", "features": ["many bodies", "stubby legs", "round eyes"],
        "pose": "stampeding over one another"}


def bean_ops(c, fwd, up, s, mouth, legs=True):
    """One bean: bent body, eyes, mouth (0: shut, 1: open with teeth), four legs."""
    M = _basis(up, -np.asarray(fwd, float))  # x: its left, y: backward, z: up
    P = lambda *q: np.asarray(c, float) + M @ (np.array(q, float) * s)  # noqa: E731
    k = 0.04
    pts = [P(0, y, 0.95 * math.cos(y * 0.75) - 0.72) for y in np.linspace(-1.35, 1.35, 7)]
    ops = [("add", Tube(pts, [1.2 * s, 1.28 * s, 1.24 * s, 1.18 * s, 1.24 * s, 1.26 * s, 1.16 * s], exact=True), 0.05)]
    if legs:
        for sx in (-1, 1):
            for y in (-0.95, 1.05):
                ops += [("add", Cone(P(sx * 0.75, y, -0.6), P(sx * 1.05, y - 0.15, -1.75), config.r_feature(0.36 * s)), 0.1),
                        ("add", Ellipsoid(P(sx * 1.08, y - 0.35, -1.8), np.array([0.42, 0.6, 0.32]) * s, M), 0.08)]
    for sx in (-1, 1):
        ops += [("add", Sphere(P(sx * 0.52, -2.0, 0.72), 0.62 * s), k), ("sub", Sphere(P(sx * 0.48, -2.62, 0.74), 0.25 * s), 0.03)]
    if mouth:
        ops.append(("sub", Ellipsoid(P(0, -2.55, -0.32), np.array([0.78, 0.6, 0.5]) * s, M), 0.05))
        for x in (-0.45, 0, 0.45):
            ops.append(("add", Cone(P(x, -2.25, 0.2), P(x, -2.42, -0.35), 0.24 * s, _tip(0.1 * s)), 0.03))
    else:
        for a in np.linspace(-0.6, 0.6, 5):
            ops.append(("sub", Sphere(P(a, -2.42 + 0.35 * a * a, -0.3 + 0.35 * a * a), 0.15 * s), 0.03))
    return ops


def build(seed=4814):
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    G = H + 0.5
    ops = [("add", Ellipsoid((0, 1.2, G), (6.2, 5.6, 6.0)), 0.0)]
    n = 0
    for ring, (rad, z, cnt) in enumerate(((7.7, 1.75, 12), (5.9, 4.2, 10), (3.7, 6.7, 7), (0.6, 8.9, 1))):
        for i in range(cnt):
            a = 2 * math.pi * (i + 0.5 * (ring % 2) + rng.uniform(-0.12, 0.12)) / cnt - math.pi / 2
            if ring == 0 and abs(math.degrees(a) - 48) < 20:
                continue
            c = np.array([rad * math.cos(a), rad * math.sin(a) + 0.7, G + z + rng.uniform(-0.25, 0.25)])
            out = np.array([math.cos(a), math.sin(a), 0])
            fw = _n(np.array([0, -1.0, 0]) * 1.0 + out * (0.55 if ring < 3 else 0.0) + rng.normal(0, 0.22, 3) * [1, 1, 0.4]
                    + cd.UP * (0.35 if ring in (1, 2) and math.sin(a) < 0 else 0.0))
            up = _n(cd.UP + out * (0.0 if ring in (0, 3) else 0.55))
            ops += bean_ops(c, fw, up, rng.uniform(0.9, 1.05), n % 3 != 1, legs=True)
            n += 1
    # the last traveler's boot, sole up
    M = rot_matrix(0, 32, 40)
    b = np.array([5.9, 4.9, G + 1.6])
    P = lambda *q: b + M @ np.array(q, float)  # noqa: E731
    ops += [("add", Cone(P(0, 0, -0.5), P(0, 0, 4.6), 1.45, 1.2), 0.1), ("add", Ellipsoid(P(0, -1.3, 5.6), (1.2, 2.5, 1.1), M), 0.4),
            ("add", Ellipsoid(P(0, -1.2, 6.45), (1.35, 2.7, 0.42), M), 0.05), ("add", cd.Ring(P(0, 0, 1.2), M[:, 2], 1.42, 0.38), 0.08)]
    # the spoon, carried over the crest
    s0, d = np.array([-2.4, -2.2, G + 9.4]), _n((-0.55, -0.35, 0.72))
    e = s0 + d * 6.4
    B = _basis(d, (0.4, -0.9, 0.1))
    ops += [("add", Cone(s0 - d * 2.6, e, config.r_haft(0.5)), 0.1), ("add", Ellipsoid(e + d * 1.5, (1.5, 0.75, 2.0), B), 0.15),
            ("sub", Ellipsoid(e + d * 1.5 + B[:, 1] * 0.85, (1.05, 0.75, 1.5), B), 0.08)]
    f = cd.figure_field(ops, H, 0.106)
    X, Y, _Z = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X * X + Y * Y) - (D / 2 - 0.1)).astype(np.float32)
    ground = [cd.frosting(H, R_top, seed)] + cd.sprinkle_ops(H, R_top, 14, seed, [(0, 0.5, 8.6)])
    return cd.assemble(D, seed, [f], ground, 0.112)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_jelly_bean_swarm.py",
#  "items": [
#   {"id": "detail:candy_jelly_bean_swarm", "name": "Jelly Bean Swarm", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 13.0, "preview": "dnd-minis/previews/detail/candy_jelly_bean_swarm.jpg", "hp": 24, "armor_class": 10, "challenge": 0.25, "stat_block": "Swarm of Rats (SRD 5.1)", "engraved": "HP 24 (Swarm of Rats)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "damage": ["piercing"],
#     "environment": ["feywild", "urban"],
#     "features": ["many bodies", "round eyes", "stubby legs"],
#     "gear": ["boot", "spoon"],
#     "pose": ["stampeding over one another"],
#     "race": ["jelly bean"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["swarm"],
#     "theme": ["candy"],
#     "weapons": ["bites"]}}
#  ]}
# ///

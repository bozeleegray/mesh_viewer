"""Gingerbread Guard, Medium, 25 mm base: a foot soldier of the candy realm, baked, iced and sent straight to the
wall. It strides forward behind a round peppermint shield with a sharpened candy-cane bill in its fist, half a walnut
shell for a helmet, and a bite already missing from its side.

Built from the confectionery kit (`candy.py`, #481): a flat biscuit with rounded edges and a crumb texture, its legs
bent out of the sheet into a stride, piped icing round the outline, icing cuffs, gumdrop buttons.

Base: piped frosting with sprinkles and a gumdrop. Original design. Stand-in stat block: Guard.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Displace, Ellipsoid, Noise3, Sphere, rot_matrix
from detailed import candy as cd
from detailed.folk import Torus

META = {"name": "Gingerbread Guard", "diam": 25.0, "size": "M", "height": 28.0, "color": (168, 112, 66)}
TAGS = {"category": "monster", "race": "gingerbread folk", "creature_type": "construct", "role": "guard",
        "weapons": ["candy-cane bill"], "gear": ["peppermint shield", "walnut helmet"], "armor": "none",
        "features": ["biscuit body", "piped icing", "gumdrop buttons", "bite mark"], "pose": "striding behind its shield"}
TOP = 25.4


def strokes(arm_r, arm_l, head=(0.0, 20.6)):
    """Outline of a gingerbread figure, feet at z = 0; arms: elbow and hand points."""
    out = [((0, 9.6), (0, 14.4), 4.0, 3.5), ((0, 14.0), head, 2.0, 2.0), (head, (head[0], head[1] + 0.1), 4.4, 4.4)]
    for sx in (-1, 1):
        out.append(((sx * 1.9, 9.0), (sx * 3.1, 2.2), 2.35, 2.2))
    for sx, (e, h) in ((-1, arm_r), (1, arm_l)):
        out += [((sx * 2.2, 15.2), e, 1.9, 1.75), (e, h, 1.75, 1.85)]
    return out


def stride(a):
    """Bend the legs out of the sheet: the right one forward, the left one back."""
    return lambda x, z: a * np.tanh(x / 1.5) * np.clip((9.5 - z) / 9.5, 0, 1) ** 1.2


def face_ops(ck, head, brow=1):
    """Candy eyes, icing brows, smile."""
    hx, hz = head
    ops = []
    for sx in (-1, 1):
        p = ck.pt(hx + sx * 1.45, hz + 0.3, 0.1)
        ops += [("add", Sphere(p, 0.72), 0.04), ("sub", Sphere(p + ck.R @ np.array([0, -0.75, 0.1]), 0.3), 0.05)]
        if brow:
            ops.append(("add", ck.pipe([(hx + sx * 0.7, hz + 1.15), (hx + sx * 1.5, hz + 1.6), (hx + sx * 2.3, hz + 1.75)], 0.32), 0.04))
    ops.append(("add", ck.pipe(cd.arc((hx, hz + 0.1), 2.4, 215, 325), 0.34), 0.04))
    return ops


def trim_ops(ck, buttons=((0, 14.6), (0, 11.9), (0, 9.2)), cuffs=()):
    ops = [("add", ck.icing(1.0, 0.36), 0.05), ("add", ck.icing(1.0, 0.36, face=1), 0.05)]
    for i, (x, z) in enumerate(buttons):
        d = ck.R @ np.array([0, -1.0, 0])
        p = ck.pt(x, z, -0.2)
        ops.append(("add", cd.sugar(Cone(p, p + d * 0.75, 0.95, 0.62), i, 0.06), 0.05))
    for a, b in cuffs:
        for face in (-1, 1):
            ops.append(("add", ck.pipe(cd.zigzag(a, b, 0.4, 4), 0.32, face), 0.04))
    return ops


def mitt(c, r=1.25):
    """Icing wrapped over a haft: the biscuit hand grips it."""
    return ("add", Ellipsoid(c, (r, r, 1.15 * r)), 0.35)


def build(seed=4811):
    D = META["diam"]
    _, H, R_top = base_dims(D)
    g = H + 0.35
    R = rot_matrix(0, 0, 10)
    head = (0.35, 20.6)
    ck = cd.Cookie((0, 1.0, g), R, strokes(((-5.6, 12.6), (-7.4, 14.6)), ((5.0, 13.2), (6.2, 13.0)), head), warp=stride(2.3),
                   bites=[((5.2, 9.2), 1.25), ((4.4, 7.5), 1.0)], seed=seed)
    ops = [("add", ck, 0.0)] + face_ops(ck, head)
    ops += trim_ops(ck, cuffs=[((-4.7, 1.8), (-1.6, 2.6)), ((1.6, 2.6), (4.7, 1.8))])
    # walnut half as a helmet
    hc = ck.pt(head[0], head[1] + 3.5, -1.5)
    n = Noise3(1.1, seed)
    wal = Displace(Ellipsoid(hc, (4.1, 3.4, 3.0), R), lambda X, Y, Z: 0.24 * np.abs(n(X, Y, Z * 0.5)) - 0.1, 0.3)
    ops += [("add", wal, 0.1), ("add", Torus(hc + R @ np.array([0, 0, 0.0]), R[:, 2], 3.5, 0.45), 0.12)]
    ops += [("add", Cone(hc + R @ np.array([0, y, 2.85 - 0.115 * y * y]), hc + R @ np.array([0, y + 0.9, 2.85 - 0.115 * (y + 0.9) ** 2]), 0.42), 0.1)
            for y in np.arange(-2.7, 2.4, 0.9)]
    # candy-cane bill
    hand = ck.pt(-7.4, 14.6, 0.7)
    x, y = hand[0], hand[1]
    top = g + 27.0
    hook = [cd.V(x, y, g + 0.1), cd.V(x, y, g + 9), cd.V(x, y, g + 18), cd.V(x, y, top - 2.5), cd.V(x + 0.7, y - 0.3, top - 0.4),
            cd.V(x + 2.4, y - 0.8, top + 0.2), cd.V(x + 3.7, y - 1.2, top - 1.2), cd.V(x + 3.9, y - 1.3, top - 2.8)]
    ops += cd.cane_ops(hook, 0.85)
    ops += [("add", Cone(hook[3] + cd.V(0, 0, 0.8), hook[3] + cd.V(-0.2, 0, 5.2), 0.85, 0.16), 0.1), mitt(hand)]
    # peppermint shield on the left arm
    sc = ck.pt(6.0, 12.4, 1.5)
    nr = R @ np.array([0.18, -1.0, 0.08])
    ops += [("add", cd.Mint(sc, nr, 4.5, 1.3, relief=0.3), 0.1), ("add", Ellipsoid(sc + nr * 0.7, (1.0, 1.0, 1.0)), 0.08)]
    f = cd.figure_field(ops, H, 0.101)
    foot = [(float(p[0]), float(p[1]), 3.2) for p in (ck.pt(-3.1, 1, 0), ck.pt(3.1, 1, 0))]
    ground = [cd.frosting(H, R_top, seed), cd.gumdrop((-6.6, 5.6, H + 0.2), 1.7, seed=1), cd.gumdrop((-8.6, 2.6, H + 0.2), 1.1, seed=2)]
    ground += cd.sprinkle_ops(H, R_top, 26, seed, foot + [(-6.6, 5.6, 2.4), (-8.6, 2.6, 1.9)])
    return cd.assemble(D, seed, [f], ground, 0.101)


def measure_height(m):
    """Top of the biscuit head above the base top (helmet excluded)."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_gingerbread_guard.py",
#  "items": [
#   {"id": "detail:candy_gingerbread_guard", "name": "Gingerbread Guard", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/candy_gingerbread_guard.jpg", "hp": 11, "armor_class": 16, "challenge": 0.125, "stat_block": "Guard (SRD 5.1)", "engraved": "HP 11 (Guard)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "damage": ["piercing"],
#     "environment": ["feywild", "urban"],
#     "features": ["biscuit body", "bite mark", "gumdrop buttons", "piped icing"],
#     "gear": ["peppermint shield", "walnut helmet"],
#     "pose": ["striding behind its shield"],
#     "race": ["gingerbread folk"],
#     "role": ["guard"],
#     "theme": ["candy"],
#     "weapons": ["candy-cane bill"]}}
#  ]}
# ///

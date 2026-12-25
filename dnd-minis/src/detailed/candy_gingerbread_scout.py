"""Gingerbread Scout, Medium, 25 mm base: an archer of the candy realm's gingerbread folk, leaning into the draw of a
licorice bow with a pretzel-stick arrow on the string. A rolled waffle cone on its back holds the spare arrows, a
strip of fruit leather is tied round its head, and one candy eye has been lost and iced over with a cross.

Built from the confectionery kit (`candy.py`, #481) and the biscuit parts of the Gingerbread Guard.

Base: piped frosting with sprinkles and a peppermint. Original design. Stand-in stat block: Scout.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side; it shoots toward its left front.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Func, Sphere, rot_matrix, smax
from detailed import candy as cd
from detailed.candy_gingerbread_guard import mitt, stride, strokes, trim_ops
from detailed.canine import _basis, _n
from detailed.folk import Torus
from detailed.undead import Tube

META = {"name": "Gingerbread Scout", "diam": 25.0, "size": "M", "height": 26.0, "color": (176, 118, 70)}
TAGS = {"category": "monster", "race": "gingerbread folk", "creature_type": "construct", "role": "archer",
        "weapons": ["licorice bow"], "gear": ["waffle-cone quiver", "pretzel arrows", "headband"], "armor": "none",
        "features": ["biscuit body", "piped icing", "gumdrop buttons", "missing eye"], "pose": "drawing its bow"}
TOP = 25.4


def waffle_cone(a, d, L, r0, r1, wall=0.75):
    """Open waffle cone from its closed point a along d, radii r0 to r1, with a pressed diamond grid."""
    a, M = np.asarray(a, float), _basis(d, (0, 0, 1) if abs(_n(d)[2]) < 0.9 else (0, 1, 0))

    def fn(X, Y, Z):
        dx, dy, dz = X - a[0], Y - a[1], Z - a[2]
        x, y, z = (M[0, i] * dx + M[1, i] * dy + M[2, i] * dz for i in range(3))
        q, th = np.sqrt(x * x + y * y), np.arctan2(y, x)
        rc = r0 + (r1 - r0) * np.clip(z / L, 0, 1)
        grid = np.maximum(np.cos(6 * th + 2.6 * z), np.cos(6 * th - 2.6 * z))
        out = q - rc - 0.14 * np.clip(3 * (grid - 0.75), 0, 1)
        d_ = smax(np.maximum(out, z - L), -z, 0.3)
        return 0.9 * np.maximum(d_, -np.maximum(q - rc + wall, 0.6 * L - z))
    e = a + _n(d) * L
    m = max(r0, r1) + 0.3
    return Func(fn, np.minimum(a, e) - m, np.maximum(a, e) + m)


def build(seed=4812):
    D = META["diam"]
    _, H, R_top = base_dims(D)
    g = H + 0.35
    R = rot_matrix(0, -4, 24)
    head = (0.5, 20.6)
    ck = cd.Cookie((0, 1.2, g), R, strokes(((-6.0, 16.6), (-2.6, 17.2)), ((5.6, 16.2), (8.4, 16.6)), head), warp=stride(2.0), seed=seed)
    ops = [("add", ck, 0.0)]
    hx, hz = head
    p = ck.pt(hx + 1.45, hz + 0.6, 0.1)
    ops += [("add", Sphere(p, 0.72), 0.04), ("sub", Sphere(p + R @ np.array([0, -0.75, 0.1]), 0.3), 0.05)]
    for a in (-1, 1):  # the iced-over eye
        ops.append(("add", ck.pipe([(hx - 2.1, hz + 0.6 - 0.65 * a), (hx - 0.8, hz + 0.6 + 0.65 * a)], 0.34), 0.04))
    ops.append(("add", ck.pipe([(hx - 1.4, hz - 1.4), (hx - 0.4, hz - 1.8), (hx + 0.8, hz - 1.6), (hx + 1.6, hz - 1.0)], 0.34), 0.04))
    ops += trim_ops(ck, buttons=((0, 12.9), (0, 10.2)), cuffs=[((-4.7, 1.8), (-1.6, 2.6)), ((1.6, 2.6), (4.7, 1.8))])
    # fruit-leather headband with a knot and two tails
    q = [ck.pt(x, z, 0.1, f) for x, z, f in ((-4.1, hz + 2.0, -1), (0.5, hz + 2.5, -1), (4.0, hz + 2.0, -1))]
    b = [ck.pt(x, z, 0.1, 1) for x, z in ((4.0, hz + 2.0), (0.5, hz + 2.5), (-4.1, hz + 2.0))]
    ring = q + b + [q[0]]
    for dz in (-0.3, 0.3):
        ops.append(("add", Tube([v + cd.V(0, 0, dz) for v in ring], [0.42] * 7), 0.08))
    kn = ck.pt(-4.2, hz + 2.0, -1.4)
    ops.append(("add", Sphere(kn, 0.85), 0.1))
    for e, w in ((cd.V(-2.2, 1.6, -1.6), cd.V(-3.2, 2.8, -4.2)), (cd.V(-2.6, 0.9, -0.8), cd.V(-4.4, 1.6, -2.4))):
        ops.append(("add", Tube([kn, kn + e, kn + w], [0.5, 0.48, 0.42]), 0.1))
    # licorice bow: held out at the left hand, the string drawn back to the right one
    bow, draw = ck.pt(8.4, 16.8, 0.8), ck.pt(-2.4, 17.2, 0.8)
    aim = _n(bow - draw)
    lean = _n(cd.UP + np.cross(aim, cd.UP) * 0.18)
    lean = _n(lean - aim * (lean @ aim))
    limb = [bow + lean * u * 8.2 - aim * (3.6 * u * u) for u in np.linspace(-1, 1, 9)]
    ops += [("add", cd.TwistTube(limb, [0.55, 0.65, 0.75, 0.85, 0.9, 0.85, 0.75, 0.65, 0.55], n=4, pitch=4.0), 0.05)]
    ops += [("add", Tube([limb[0], draw, limb[-1]], [config.r_feature(0.33)] * 3), 0.05)]
    ops += [("add", Cone(draw - aim * 0.4, bow + aim * 1.6, config.r_haft(0.47)), 0.05),
            ("add", Cone(bow + aim * 1.4, bow + aim * 2.9, 0.75, 0.14), 0.05), mitt(bow, 1.2), mitt(draw, 1.15)]
    # waffle-cone quiver on the back
    qa, qd = ck.pt(2.6, 9.6, 0.9, 1), _n(R @ np.array([-0.42, 0.1, 1.0]))
    ops.append(("add", waffle_cone(qa, qd, 8.0, 0.8, 2.1, config.fdm_pick(0.75, 1.15)), 0.15))
    for i, (u, w) in enumerate(((0.8, 0.2), (-0.7, 0.5), (0.0, -0.8), (0.1, 0.9))):
        s0 = qa + qd * 4.4 + R @ np.array([u, w, 0]) * 0.8
        e = s0 + qd * (5.6 + 0.5 * i)
        ops += [("add", Cone(s0, e, config.r_haft(0.45)), 0.05), ("add", Cone(e - qd * 0.9, e, 0.7, 0.5), 0.05)]
    f = cd.figure_field(cd.stout(ops), H, 0.098)
    foot = [(float(v[0]), float(v[1]), 3.2) for v in (ck.pt(-3.1, 1, 0), ck.pt(3.1, 1, 0))]
    ground = [cd.frosting(H, R_top, seed), ("add", cd.Mint((-6.2, 4.6, H + 0.9), (0.2, -0.1, 1.0), 2.2, 1.2, n=6, relief=0.24), 0.05)]
    ground += cd.sprinkle_ops(H, R_top, 26, seed, foot + [(-6.2, 4.6, 3.1)])
    return cd.assemble(D, seed, [f], ground, 0.098)


def measure_height(m):
    """Top of the biscuit head above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_gingerbread_scout.py",
#  "items": [
#   {"id": "detail:candy_gingerbread_scout", "name": "Gingerbread Scout", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/candy_gingerbread_scout.jpg", "hp": 16, "armor_class": 13, "challenge": 0.5, "stat_block": "Scout (SRD 5.1)", "engraved": "HP 16 (Scout)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "damage": ["piercing"],
#     "environment": ["feywild", "forest"],
#     "features": ["biscuit body", "gumdrop buttons", "missing eye", "piped icing"],
#     "gear": ["headband", "pretzel arrows", "waffle-cone quiver"],
#     "pose": ["drawing its bow"],
#     "race": ["gingerbread folk"],
#     "role": ["archer"],
#     "theme": ["candy"],
#     "weapons": ["licorice bow"]}}
#  ]}
# ///

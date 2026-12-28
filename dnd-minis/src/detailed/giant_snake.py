"""Giant Poisonous Snake, Medium, 25 mm base: a rattlesnake piled up in two coils on desert sand, its neck drawn back
in an S and its jaws wide open to strike, the rattle raised beside it.

Detail pass:
- Pose: two stacked coils instead of one flat loop round an empty middle, with a taller, cocked neck.
- Skin: larger, overlapping keeled scales with raised diamond blotches down the back, and broad belly plates
  (`_snake_body` measures every voxel in the frame of the spine, so the rows never drift).
- Head: brow horns, heavy cheeks, scaled crown and lips, fangs out and a forked tongue.
- Rattle: seven interlocking rings.
- Base: rippled sand pushed up round the coils, a prickly pear in fruit, layered rocks and a traveller's boot.

`head_ops` is also used by the Amphisbaena.

Engraved with the name and hit points. Conventions: millimetres, Z up, faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailed.imp import _Limb
from detailed.kobold import catmull
from detailed.undead import Tube, spline
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Cone, Ellipsoid, Func, Sphere, rot_matrix

META = {"name": "Giant Poisonous Snake", "diam": 25.0, "size": "M", "height": 17.7, "color": (128, 118, 70)}
TAGS = {"category": "monster", "race": "giant poisonous snake", "creature_type": "beast", "role": "ambusher",
        "weapons": ["bite"], "gear": ["prickly pear", "boot", "rocks"], "armor": "none",
        "features": ["open mouth", "fangs", "forked tongue", "rattle", "scales"], "pose": "coiled"}
INFO = {}


def build():
    return rustmodel.build("giant_snake", INFO)  # dnd-models/src/models/giant_snake.rs


# used by other figures
def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _ss(a, b, x):
    t = np.clip((x - a) / (b - a), 0.0, 1.0)
    return t * t * (3 - 2 * t)


def head_ops(c, fwd, up, side, gape):
    """Viper head at hinge point c. Returns (body ops, detail ops, info)."""
    rf = config.r_feature
    body, det = [], []
    ga = math.radians(gape * 0.42)           # upper jaw rotation (the skull tilts up a little)
    gb = math.radians(gape * 0.58)           # lower jaw rotation

    def rot(axis, ang, v):
        axis = _n(axis)
        return (v * math.cos(ang) + np.cross(axis, v) * math.sin(ang) + axis * np.dot(axis, v) * (1 - math.cos(ang)))
    uf, uu = rot(side, -ga, fwd), rot(side, -ga, up)     # upper jaw frame (pitched up)
    lf, lu = rot(side, gb, fwd), rot(side, gb, up)       # lower jaw frame (pitched down)
    Ru = np.stack([side, uu, uf], 1)
    Rl = np.stack([side, lu, lf], 1)
    U = lambda q: c + Ru @ np.asarray(q, float)          # (side, up, fwd) in the upper-jaw frame
    Lw = lambda q: c + Rl @ np.asarray(q, float)

    # upper head: one lofted section from the occiput to the snout tip, so the venom-gland cheeks, the
    # temples and the tapering snout are a single smooth spade (wide, flat-topped, broadest behind the eyes)
    # rather than a cranium with two ball cheeks stuck on
    a_h, b_h = U((0, 0.2, -1.0)), U((0, 0.18, 3.55))
    body.append(("add", _Limb(a_h, b_h, uu, [(0.0, 1.05, 0.62, -0.08), (0.16, 1.62, 0.74, -0.12),
                                               (0.32, 1.52, 0.68, -0.06), (0.55, 1.12, 0.56, 0.0),
                                               (0.8, 0.78, 0.46, 0.02), (1.0, 0.5, 0.36, 0.0)]), 0.0))
    body.append(("sub", Ellipsoid(U((0, 1.05, 1.0)), (0.75, 0.32, 1.9), Ru), 0.35))       # flat crown between the brows
    # palate: flatten the underside of the upper jaw
    body.append(("sub", Ellipsoid(U((0, -1.1, 2.0)), (0.85, 0.75, 2.2), Ru), 0.2))
    # lower jaw: two slender rami meeting at a narrow chin, with a thin skin floor
    for sx in (-1, 1):
        body.append(("add", _Limb(Lw((sx * 1.22, -0.25, -0.35)), Lw((sx * 0.16, -0.34, 3.0)), lu,
                                  [(0.0, 0.42, 0.36, 0.0), (0.5, 0.33, 0.3, 0.0), (1.0, 0.27, 0.27, 0.0)]), 0.15))
    body.append(("add", Ellipsoid(Lw((0, -0.34, 3.0)), (0.36, 0.27, 0.3), Rl), 0.15))    # chin
    body.append(("add", Ellipsoid(Lw((0, -0.5, 1.2)), (0.82, 0.2, 1.45), Rl), 0.25))     # floor of the mouth
    body.append(("add", Ellipsoid(Lw((0, -0.2, -0.6)), (1.25, 0.66, 1.0), Rl), 0.5))     # throat behind the hinge
    # jaw hinge (quadrate) bulge joining both jaws at the back of the head
    for sx in (-1, 1):
        body.append(("add", Ellipsoid(c + side * sx * 1.3 - fwd * 0.3, (0.42, 0.5, 0.55), np.stack([side, up, fwd], 1)), 0.4))
    # mouth cavity: keep the inside of the jaws open at the corners
    body.append(("sub", Ellipsoid(c + fwd * 0.9 + up * (-0.15), (0.7, 0.45, 0.9), np.stack([side, up, fwd], 1)), 0.25))

    # fangs: hinged forward from the front of the upper jaw, curving back into the mouth
    fangs = []
    for sx in (-1, 1):
        root = U((sx * 0.42, -0.36, 2.85))
        # erected for the strike: swung forward to stand nearly square to the palate, curving gently back
        # (about a quarter of the head length; a long fang reads as a tusk at this scale)
        pts = catmull([root, root - uu * 0.45 + uf * 0.14, root - uu * 0.85 + uf * 0.06, root - uu * 1.1 - uf * 0.1], 4)
        r0f = config.fdm_pick(0.36, 0.52)
        rs = r0f + (config.fdm_pick(0.13, 0.5) - r0f) * np.linspace(0, 1, len(pts)) ** 1.6   # needle tip on resin
        for i in range(len(pts) - 1):
            det.append(("add", Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), 0.12 if i == 0 else 0.03))
        det.append(("add", Ellipsoid(root + uu * 0.1, (0.36, 0.24, 0.4), Ru), 0.12))    # fang sheath
        fangs.append(pts)
    # forked tongue sheath and glottis on the floor of the mouth
    det.append(("add", Ellipsoid(Lw((0, -0.15, 1.9)), (0.32, 0.22, 0.95), Rl), 0.15))
    det.append(("add", Ellipsoid(Lw((0, -0.12, 0.6)), (0.28, 0.25, 0.35), Rl), 0.12))

    # supraocular plates, eyes, slit pupils, heat pits, nostrils
    for sx in (-1, 1):
        det.append(("add", Ellipsoid(U((sx * 0.8, 0.7, 1.25)), (0.46, 0.2, 0.72), Ru @ rot_matrix(0, 0, -sx * 12)), 0.15))
        eye = U((sx * 1.02, 0.42, 1.28))
        if not config.FDM:
            det.append(("sub", Sphere(eye, 0.44), 0.08))
        det.append(("add", Sphere(eye, config.fdm_pick(0.44, 0.46)), 0.05))
        if not config.FDM:
            n_out = _n(eye - U((0, 0.3, 1.28)))
            p = eye + n_out * 0.38
            det.append(("sub", Cone(p + uu * 0.24, p - uu * 0.24, 0.055), 0.02))       # vertical slit pupil
            det.append(("sub", Sphere(U((sx * 0.86, 0.18, 2.35)), 0.2), 0.05))          # heat pit (loreal)
            det.append(("sub", Sphere(U((sx * 0.5, 0.42, 3.45)), 0.13), 0.04))          # nostril
        # canthal ridge from the brow to the snout tip
        det.append(("add", Cone(U((sx * 0.7, 0.58, 1.9)), U((sx * 0.4, 0.42, 3.4)), config.fdm_pick(0.14, 0.45), config.fdm_pick(0.12, 0.42)), 0.12))
    info = {"fangs": fangs, "Ru": Ru, "Rl": Rl, "U": U, "L": Lw, "uu": uu, "uf": uf, "lu": lu, "lf": lf}
    return body, det, info


def _limb(pts, rs, n=5):
    Q = np.array(spline([np.asarray(p, float) for p in pts], n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


class _Scaled(Func):
    """A primitive enlarged by g about the point c."""

    def __init__(self, prim, c, g):
        lo, hi = prim.bbox()
        super().__init__(lambda X, Y, Z: prim(c[0] + (X - c[0]) / g, c[1] + (Y - c[1]) / g, c[2] + (Z - c[2]) / g) * g,
                         c + (lo - c) * g, c + (hi - c) * g)


def measure_height(m):
    return INFO["fig_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_snake.py",
#  "items": [
#   {"id": "detail:giant_snake", "name": "Giant Poisonous Snake", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.7, "preview": "dnd-minis/previews/detail/giant_snake.jpg", "hp": 11, "armor_class": 14, "challenge": 0.25, "stat_block": "Giant Poisonous Snake (SRD 5.1)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["caves", "desert", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "sewer", "swamp", "tomb", "underdark", "urban", "water"],
#     "features": ["fangs", "forked tongue", "open mouth", "rattle", "scales"],
#     "gear": ["boot", "prickly pear", "rocks"],
#     "pose": ["coiled"],
#     "race": ["giant poisonous snake"],
#     "role": ["ambusher"],
#     "weapons": ["bite"]}}
#  ]}
# ///

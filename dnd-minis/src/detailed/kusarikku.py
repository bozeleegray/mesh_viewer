"""Kusarikku (bull-man), Medium, 25 mm base: the bull-man of Mesopotamian myth, a protective spirit
with the arms, torso and head of a man and the ears, horns and hindquarters of a bull. He walks
upright on his bull legs, a lance planted in his right hand, the left fist at his side.

Body on the human kit through `myth_kit.figure_build`: a bare, broad-chested torso and arms over a
bull's lower body. Built here:
- Legs: heavy furred haunches and thighs, the knee forward, the shank running back to a high hock,
  then a cannon bone down to the Minotaur's cloven hoof (`minotaur.hoof_ops`, scaled down).
- Tail: a bull's tail hanging from the rump to the hocks, ending in a tuft.
- Head: the human kit's face (`human.head_ops`) with a long, squared beard in rows of tight ringlets
  and a curled moustache (as the Girtablilu's), long hair falling to the shoulders, a bull's ears
  standing out sideways and two horns curving out and up (`minotaur.oval_horn_ops`).
- Gear: a broad, studded belt where the man meets the bull, arm bands and wristlets, and a lance with
  a leaf-shaped head.

Base (flagstone): a paved floor with a fallen glazed brick.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Noise3, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import fist_ops, head_ops
from detailed.minotaur import hoof_ops, oval_horn_ops
from detailed.myth_kit import figure_build
from detailed.undead import Tube

META = {"name": "Kusarikku", "diam": 25.0, "size": "M", "height": 28.0, "color": (150, 112, 80)}
TAGS = {"category": "monster", "race": "kusarikku", "creature_type": "celestial", "role": "guardian",
        "weapons": ["lance"], "gear": ["belt", "arm bands"], "armor": "none",
        "features": ["bull horns", "bull ears", "bull legs", "hooves", "tail", "beard"], "pose": "walking upright, lance planted"}
HEAD_TOP = None
FETLOCK = {}


def pose(Z):
    return {"scale": 0.98, "pelvis": (0.0, 0.2, Z(13.6)), "pelvis_rot": (0, 0, 0), "chest_rot": (-2, 0, 0),
            "head_rot": (2, 0, 0), "span_mul": 1.05, "head_scale": 0.95, "arm_mul": 1.0, "leg_mul": 0.82,
            "ankle": {-1: (-1.8, 2.6, Z(4.6)), 1: (1.8, 0.4, Z(4.4))},
            "toe": {-1: (-0.05, -1.0, 0.0), 1: (0.05, -1.0, 0.0)},
            "knee_pole": {-1: (0.0, -1.0, 0.0), 1: (0.0, -1.0, 0.0)},
            "hand": {-1: (-5.0, -2.2, Z(15.6)), 1: (4.5, 0.2, Z(12.6))},
            "elbow_pole": {-1: (-1.0, 0.8, -0.4), 1: (0.8, 0.8, 0.0)}}


def bull_feet(J, ground):
    """Cannon bone from the hock down to the fetlock, cloven hoof under it."""
    body, det = [], []
    for sx in (-1, 1):
        hk = J[("ankle", sx)]
        fl = np.array([hk[0], hk[1] - 1.5, ground + 1.15])
        FETLOCK[sx] = fl
        body += [("add", Cone(hk, fl, 0.62, 0.5), 0.3), ("add", Sphere(hk, 0.7), 0.3)]
        hb, hd = hoof_ops(fl, (0, -1.0, 0), ground, s=0.42)
        body += hb
        det += hd
    return body, det


def body_extra(J):
    ops = []
    pel, Rp = J["pelvis"], J["Rp"]
    for sx in (-1, 1):
        hp, kn = J[("hip", sx)], J[("knee", sx)]
        ops.append(("add", Ellipsoid(hp + (kn - hp) * 0.35 + np.array([sx * 0.2, 0.3, 0]), (1.9, 2.1, 2.9),
                                     rot_matrix(0, 0, 0)), 0.8))  # heavy haunch
    ops.append(("add", Ellipsoid(pel + Rp @ np.array([0, 1.4, -0.3]), (2.9, 2.0, 2.0)), 0.8))  # bull rump
    tail = [pel + np.array([0, 2.9, 0.2]), pel + np.array([0, 3.6, -2.5]), pel + np.array([0.3, 3.5, -6.0]),
            pel + np.array([0.6, 3.2, -8.0])]
    ops.append(("add", Tube(tail, [max(r, config.fdm_pick(0.0, 0.56)) for r in (0.45, 0.36, 0.3, 0.28)]), 0.2))
    ops.append(("add", Ellipsoid(tail[-1] + np.array([0.05, 0, -0.9]), (0.55, 0.55, 1.1)), 0.2))  # tuft
    return ops


def head(J):
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=1.0)
    hs, Rh = J["hs"], J["Rh"]
    rf = config.r_feature
    up_h = Rh @ np.array([0, 0, 1.0])
    for sx in (-1, 1):
        hd.append(("add", Ellipsoid(P((sx * 2.3, 0.3, 0.6)), np.array([0.95, 0.45, 0.42]) * hs, Rh @ rot_matrix(0, sx * 15, 0)), 0.2))  # bull ear
        hd += oval_horn_ops(P((sx * 1.6, -0.2, 1.6)), P((sx * 3.6, -0.4, 1.9)), P((sx * 3.4, -0.8, 4.0)), 0.55 * hs, up_h)
    for sx in (-1, 1):  # moustache
        hd.append(("add", Tube([P((0, -2.45, -1.0)), P((sx * 0.7, -2.4, -1.1)), P((sx * 1.1, -2.2, -0.85))], [rf(0.24)] * 3), 0.05))
    hb.append(("add", Ellipsoid(P((0, 0.4, 0.2)), np.array([2.05, 2.3, 2.15]) * hs, Rh), 0.2))  # hair cap
    hb.append(("add", Box(P((0, 1.6, -2.4)), np.array([2.0, 0.9, 1.6]) * hs, 0.6, Rh), 0.5))  # hair falling to the shoulders
    return hb, hd, P, P((0, 0.2, 2.35))


def beard_gear(f, J, P):
    s, Rh, hs = J["s"], J["Rh"], J["hs"]
    rf = config.r_feature
    fwd_h, up_h, sd_h = Rh @ np.array([0, -1.0, 0]), Rh @ np.array([0, 0, 1.0]), Rh @ np.array([1.0, 0, 0])
    bc = P((0, -1.6, -2.7))
    f.add(Box(bc, np.array([1.25, 0.55, 1.6]) * hs, 0.35, Rh), k=0.35)  # squared beard
    for r_ in range(4):
        for c_ in range(5):
            f.add(Sphere(bc + fwd_h * 0.62 * hs + sd_h * (c_ - 2) * 0.5 * hs + up_h * (1.1 - r_ * 0.72) * hs, rf(0.3)), k=0.04)
    for r_ in range(3):  # curl rows on the hair at the back
        for c_ in range(5):
            f.add(Sphere(P(((c_ - 2) * 0.75, 2.45, -1.4 - r_ * 0.9)), rf(0.32)), k=0.05)
    pel = J["pelvis"]
    f.add(Torus(pel + np.array([0, 0, 1.4]), (0, 0, 1.0), 2.95 * s, rf(0.6)), k=0.25)  # belt
    for j in range(16):
        a = 2 * math.pi * j / 16
        f.add(Sphere(pel + np.array([0, 0, 1.4]) + np.array([math.cos(a), math.sin(a), 0]) * (2.95 * s + 0.5), rf(0.3)), k=0.03)
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        f.add(Torus(sh + (el - sh) * 0.5, _n(el - sh), 1.0 * s, rf(0.28)), k=0.05)
        f.add(Torus(wr - (wr - el) * 0.15, _n(wr - el), 0.72 * s, rf(0.32)), k=0.05)
    # ---- lance in the right hand, fist at the left side
    hr = J[("hand", -1)]
    rh = config.r_haft(0.3)
    fb, fd = fist_ops(hr, (0, 0, 1.0), (-1.0, 0.3, 0.0), s=s, rh=rh)
    for op, q, k in fb + fd:
        f.apply(q, op, k)
    H = base_dims(25.0)[1]
    foot, top = np.array([hr[0], hr[1], H + 0.2]), np.array([hr[0], hr[1], hr[2] + 13.0])
    f.add(Cone(foot, top, rh, rh), k=0.05)
    f.add(Torus(top - np.array([0, 0, 0.2]), (0, 0, 1.0), rh + 0.1, rf(0.18)), k=0.03)  # socket ring
    t = config.fdm_pick(0.45, 0.8)
    f.add(Ellipsoid(top + np.array([0, 0, 1.6]), (t / 2 + 0.05, 0.75, 1.8)), k=0.1)  # leaf-shaped head
    f.add(Cone(top + np.array([0, 0, 3.0]), top + np.array([0, 0, 3.9]), rf(0.3), rf(0.12)), k=0.05)
    hl = J[("hand", 1)]
    fb, fd = fist_ops(hl, (0, -1.0, 0.0), (1.0, 0.0, 0.0), s=s)
    for op, q, k in fb + fd:
        f.apply(q, op, k)


def brick(H, rng):
    c = np.array([-6.8, -5.4, H + 0.55])
    M = rot_matrix(0, 0, 25)
    ops = [("add", Box(c, np.array([1.9, 1.0, 0.55]), 0.1, M), 0.0)]
    ops.append(("sub", Box(c + M @ np.array([1.6, 0.6, 0.5]), np.array([0.7, 0.7, 0.4]), 0.05, M @ rot_matrix(20, 0, 30)), 0.05))  # chipped corner
    for (x, y, r) in [(7.0, -6.6, 0.55), (-7.6, 5.6, 0.5)]:
        ops.append(("add", Ellipsoid((x, y, H), (r, r * 0.8, r * 0.55)), 0.2))
    return ops


def build(seed=4848):
    global HEAD_TOP
    H = base_dims(25.0)[1]
    n1 = Noise3(0.7, seed)
    n2 = Noise3(1.8, seed + 1)

    def coat(X, Y, Z):  # a coarse hair coat on the bull half, smooth skin above the belt
        w = np.clip((H + 12.0 - Z) / 2.0, 0.0, 1.0)
        return 0.035 * n2(X, Y, Z) + w * 0.07 * n1(X * 1.5, Y * 1.5, Z * 0.5)
    m, HEAD_TOP, _ = figure_build(pose(lambda z: H + z), head, seed, feet=bull_feet, extras=[beard_gear], ground_ops=brick,
                                  skin_fn=coat, body_extra=body_extra, leg_trouser=1.08)
    return m


def measure_height(m):
    """Top of the head above the base top (horns excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kusarikku.py",
#  "items": [
#   {"id": "detail:kusarikku", "name": "Kusarikku", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/kusarikku.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["temple", "urban"],
#     "features": ["beard", "bull ears", "bull horns", "bull legs", "hooves", "tail"],
#     "gear": ["arm bands", "belt"],
#     "origin": ["mesopotamian"],
#     "pose": ["walking upright, lance planted"],
#     "race": ["kusarikku"],
#     "role": ["guardian"],
#     "weapons": ["lance"]}}
#  ]}
# ///

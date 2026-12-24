"""Lamashtu, Medium, 25 mm base: the demoness of Mesopotamian myth who preys on mothers and infants,
with the head of a lion, the ears and teeth of a donkey, a hairy body, long fingers and nails and the
feet of a bird of prey. She stands with both clawed hands raised, a serpent gripped in each, and a
piglet at her feet, as on the plaques that were hung against her.

Body on the human kit through `myth_kit.figure_build`, lean, covered in long, shaggy hair (noise
stretched along the body into streaks). Built here:
- Head: the Panther's feline head (`panther.head_ops`, scaled up: rounded cranium, short muzzle with
  whisker pads, nose leather, almond eyes under heavy brows, open jaws) with its cat ears replaced by
  two long donkey ears with hollowed fronts, laid back and out, and a ruff of hair round the face.
- Hands: raised to either side, each fist gripping a writhing serpent by the middle, the snake's head
  rearing above the hand, its tail hanging below; long hooked nails.
- Wings: one pair of feathered wings (`myth_kit.wing_ops`) half raised behind the shoulders.
- Feet: eagle talons (`myth_kit.talon_feet`).

Base (earth): a piglet standing beside her left foot, and pebbles.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Ellipsoid, Noise3, Sphere, rot_matrix
from detailed import panther
from detailed.canine import FlatCone, _n
from detailed.human import fist_ops
from detailed.myth_kit import figure_build, talon_feet, wing_ops
from detailed.undead import Tube

META = {"name": "Lamashtu", "diam": 25.0, "size": "M", "height": 30.0, "color": (150, 120, 90)}
TAGS = {"category": "monster", "race": "lamashtu", "creature_type": "fiend", "role": "demoness",
        "weapons": ["claws", "bite"], "gear": ["serpents"], "armor": "none",
        "features": ["lion head", "donkey ears", "hairy body", "talons", "wings", "piglet"],
        "pose": "standing, a serpent raised in each hand"}
HEAD_TOP = None


def pose(Z):
    return {"scale": 0.92, "pelvis": (0.0, 0.3, Z(15.1)), "pelvis_rot": (0, 0, 0), "chest_rot": (-3, 0, 0),
            "head_rot": (6, 0, 0), "span_mul": 0.95, "head_scale": 0.95, "arm_mul": 1.05, "leg_mul": 0.95,
            "ankle": {-1: (-1.7, 0.6, Z(2.9)), 1: (1.7, -0.4, Z(2.9))},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "knee_pole": {-1: (-0.1, -1.0, 0.0), 1: (0.1, -1.0, 0.0)},
            "hand": {-1: (-4.9, -1.2, Z(26.8)), 1: (4.9, -1.2, Z(26.8))},
            "elbow_pole": {-1: (-1.0, 0.3, -0.8), 1: (1.0, 0.3, -0.8)}}


def head(J):
    C, Rh, hs = J["head"], J["Rh"], J["hs"]
    s = 1.3 * hs
    body, det, _ears, info = panther.head_ops(C + Rh @ np.array([0, -0.3, -0.2]), Rh, s=s, jaw_open=24.0)
    P = lambda q: C + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    rf = config.r_feature
    body.append(("add", Cone(P((0, 0.6, -1.2)), J["neck"], 1.35 * hs, 1.7 * J["s"]), 0.6))  # throat
    for sx in (-1, 1):
        b0, tip = P((sx * 1.1, 0.8, 1.2)), P((sx * 2.5, 1.8, 4.6))
        opening = Rh @ _n(np.array([sx * 0.2, -1.0, 0.5]))
        side = np.cross(opening, tip - b0)
        t = config.fdm_pick(0.7, 1.05)
        det.append(("add", FlatCone(b0, tip, 0.85, rf(0.25), t, side=side, rr=0.3 * t), 0.25))  # long donkey ear
        cut = opening * (t * 0.5 + 0.1)
        det.append(("sub", FlatCone(b0 + (tip - b0) * 0.15 + cut, b0 + (tip - b0) * 0.8 + cut, 0.55, 0.12, 0.6, side=side), 0.12))
    for j in range(11):  # ruff of hair round the face
        a = math.radians(-150 + 30 * j)
        q = P((math.cos(a) * 1.9, 0.6, math.sin(a) * 1.8 - 0.2))
        det.append(("add", Cone(q, q + Rh @ np.array([math.cos(a) * 0.5, 0.7, math.sin(a) * 0.4 - 0.4]), 0.5, rf(0.2)), 0.2))
    return body, det, P, P((0, 0.3, 1.9))


def body_extra(J):
    Rc, ch = J["Rc"], J["chest"]
    ops = []
    for sx in (-1, 1):
        ops += wing_ops(sx, ch + Rc @ np.array([sx * 1.2, 1.9, 1.2]), rot_matrix(0, 0, -sx * 40) @ rot_matrix(0, sx * 18, 0), s=0.78, grow=0.22)
    return ops


def serpents(f, J, P):
    s = J["s"]
    rf = config.r_feature
    for sx in (-1, 1):
        h = J[("hand", sx)]
        fb, fd = fist_ops(h, (0, 0, 1.0), (sx * 1.0, 0.2, 0.0), s=s, rh=config.r_haft(0.36))
        for op, q, k in fb + fd:
            f.apply(q, op, k)
        for i in range(4):  # long nails over the fingers
            q = h + np.array([-sx * 0.75, -0.55, (-0.68 + 0.45 * i) * s])
            f.add(Cone(q, q + np.array([-sx * 0.3, 0.35, -0.15]), rf(0.16), rf(0.08)), k=0.03)
        pts = [h + np.array([sx * 0.6, -0.9, 3.0]), h + np.array([sx * 0.2, -0.4, 1.8]), h + np.array([0, 0, 0.6]), h,
               h + np.array([0, 0, -1.2]), h + np.array([sx * 0.6, -0.4, -2.4]), h + np.array([sx * 0.1, -0.6, -3.6]),
               h + np.array([sx * 0.5, -0.3, -4.8])]
        f.add(Tube(pts, [0.42, 0.42, 0.42, 0.42, 0.4, 0.34, rf(0.26), rf(0.18)]), k=0.08)
        hd = pts[0] + np.array([sx * 0.15, -0.55, 0.05])
        f.add(Ellipsoid(hd, (0.5, 0.75, 0.38), rot_matrix(0, 0, -sx * 15)), k=0.12)  # snake head
        for e in (-1, 1):
            f.add(Sphere(hd + np.array([e * 0.38, -0.2, 0.15]), rf(0.14)), k=0.02)
        f.add(Cone(hd + np.array([0, -0.7, -0.05]), hd + np.array([0, -1.3, -0.1]), rf(0.12), rf(0.1)), k=0.02)  # tongue


def piglet_ops(H, rng):
    c = np.array([6.6, -4.8, H + 1.6])
    Rz = rot_matrix(0, 0, -30)
    L = lambda q: c + Rz @ np.asarray(q, float)  # noqa: E731
    rf = config.r_feature
    ops = [("add", Ellipsoid(c, (1.25, 2.0, 1.15), Rz), 0.0),
           ("add", Ellipsoid(L((0, -2.0, 0.35)), (0.85, 0.9, 0.8), Rz), 0.4),  # head
           ("add", Cone(L((0, -2.6, 0.2)), L((0, -3.3, 0.1)), 0.5, 0.45), 0.15)]  # snout
    for sx in (-1, 1):
        ops.append(("add", Cone(L((sx * 0.45, -2.0, 0.9)), L((sx * 0.7, -2.4, 1.6)), 0.3, rf(0.16)), 0.1))  # ear
        for y in (-1.2, 1.2):
            ops.append(("add", Cone(L((sx * 0.6, y, -0.3)), L((sx * 0.6, y, -1.6)), 0.38, 0.3), 0.2))  # leg
    ops.append(("add", Tube([L((0, 2.0, 0.3)), L((0.3, 2.5, 0.6)), L((0, 2.6, 1.0))], [rf(0.2)] * 3), 0.05))  # curly tail
    for (x, y, r) in [(-7.6, -4.2, 0.7), (-6.0, 6.8, 0.8), (4.0, 8.2, 0.6)]:
        ops.append(("add", Ellipsoid((x, y, H), (r, r * 0.8, r * 0.55)), 0.2))
    return ops


def build(seed=5252):
    global HEAD_TOP
    H = base_dims(25.0)[1]
    n1 = Noise3(0.55, seed)
    hair = lambda X, Y, Z: 0.07 * n1(X * 1.6, Y * 1.6, Z * 0.45)  # noqa: E731
    m, HEAD_TOP, _ = figure_build(pose(lambda z: H + z), head, seed, feet=lambda J, g: talon_feet(J, g, s=1.45),
                                  extras=[serpents], ground_ops=piglet_ops, base_style="earth", skin_fn=hair,
                                  body_extra=body_extra)
    return m


def measure_height(m):
    """Top of the skull above the base top (ears excluded)."""
    return HEAD_TOP

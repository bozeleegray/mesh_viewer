"""Humbaba (Huwawa), Large, 50 mm base: the giant guardian of the Cedar Forest in Mesopotamian myth,
whom Gilgamesh and Enkidu go to fight in the Epic of Gilgamesh: an anthropomorphic giant with a
fearsome, strange face, the face drawn as if made of the coiled intestines of a sheep, with a bulbous
nose and large eyes. He stands his ground among the cedars, feet planted wide, arms spread, teeth bared.

Body on the human kit through `myth_kit.figure_build` scaled to Large (x1.75): broad and heavy, bare
above a fringed kilt under a studded belt, with arm bands and wristlets. Built here:
- Face: the human kit's face (`human.head_ops`) given a bulbous nose, large round eyes under a heavy
  brow and a wide mouth drawn back over square teeth; the whole face, brow and cheeks covered in
  coiled, looping grooves like intestines: a spiral on the forehead, one on each cheek and one on
  the chin, and a ring of loops round the face.
- Hands: open and spread, fingers hooked.
- Hair: a heavy mass of curls at the back of the head.

Base (earth): the forest floor of the Cedar Forest, with a young cedar standing in tiers of flat,
spreading foliage, a sawn cedar stump and fallen cones.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Ellipsoid, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import head_ops, open_hand_ops
from detailed.myth_kit import bare_feet, figure_build

META = {"name": "Humbaba", "diam": 50.0, "size": "L", "height": 50.0, "color": (150, 122, 96)}
TAGS = {"category": "monster", "race": "humbaba", "creature_type": "giant", "role": "guardian of the forest",
        "weapons": ["claws", "bite"], "gear": ["kilt", "belt", "arm bands"], "armor": "none",
        "features": ["coiled face", "bulbous nose", "large eyes", "teeth", "giant"], "pose": "feet planted wide, arms spread"}
HEAD_TOP = None
S = 1.75


def pose(Z):
    return {"scale": S, "pelvis": (0.0, 0.6, Z(24.2)), "pelvis_rot": (0, 0, 0), "chest_rot": (6, 0, 0),
            "head_rot": (-4, 0, 0), "span_mul": 1.12, "head_scale": 1.1, "arm_mul": 1.05, "leg_mul": 0.92,
            "ankle": {-1: (-5.2, 2.6, Z(2.3)), 1: (5.2, -1.6, Z(2.3))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "knee_pole": {-1: (-0.4, -1.0, 0.0), 1: (0.4, -1.0, 0.0)},
            "hand": {-1: (-14.0, -4.2, Z(31.0)), 1: (14.0, -4.2, Z(31.0))},
            "elbow_pole": {-1: (-0.4, 0.6, -1.0), 1: (0.4, 0.6, -1.0)}}


def head(J):
    hb, hd, P = head_ops(J, ears=True, hair=None, jaw=1.15)
    hs = J["hs"]
    hd += [("add", Sphere(P((0, -2.7, -0.75)), 0.62 * hs), 0.25),  # bulbous nose
           ("add", Ellipsoid(P((0, -2.0, -1.45)), np.array([1.3, 0.5, 0.42]) * hs, J["Rh"]), 0.15)]  # thick lips
    for sx in (-1, 1):
        hd += [("add", Sphere(P((sx * 0.68, -2.05, 0.05)), 0.4 * hs), 0.05),  # large round eyes
               ("add", Ellipsoid(P((sx * 0.7, -2.15, 0.55)), np.array([0.62, 0.3, 0.22]) * hs, J["Rh"]), 0.12)]  # brow
    hd.append(("sub", Ellipsoid(P((0, -2.35, -1.5)), np.array([0.95, 0.4, 0.2]) * hs, J["Rh"]), 0.06))  # mouth drawn back
    for i in range(6):  # square teeth
        x = -0.62 + 0.25 * i
        hd.append(("add", Ellipsoid(P((x, -2.3, -1.42)), np.array([0.11, 0.09, 0.15]) * hs, J["Rh"]), 0.02))
    hb.append(("add", Ellipsoid(P((0, 0.9, -0.1)), np.array([2.1, 1.8, 2.2]) * hs, J["Rh"]), 0.4))  # hair mass at the back
    return hb, hd, P, P((0, 0.2, 2.35))


def coils(f, J, P):
    """Intestine-like coiled grooves over the face, then curls in the hair and the gear."""
    Rh, hs, s = J["Rh"], J["hs"], J["s"]
    fwd = Rh @ np.array([0, -1.0, 0])
    rf = config.r_feature

    def on_face(x, z):
        return f.surface_point(P((x * 0.6, 0.0, z * 0.6)), _n(Rh @ np.array([x * 0.35, -1.0, z * 0.2])), t_max=5.0 * hs)

    def groove(pts2):
        pts = [on_face(x, z) for x, z in pts2]
        pts = [p - fwd * 0.02 for p in pts if p is not None]
        for a, b in zip(pts[:-1], pts[1:]):
            if np.linalg.norm(b - a) < 0.9 * hs:
                f.sub(Cone(a, b, 0.15 * hs), k=0.05)
    for cx, cz, turns, r0 in ((0.0, 1.15, 1.6, 0.14), (-1.15, -0.55, 1.3, 0.12), (1.15, -0.55, 1.3, 0.12), (0.0, -2.05, 0.9, 0.1)):
        ts = np.linspace(0, turns * 2 * math.pi, int(turns * 16))
        groove([(cx + (r0 + 0.1 * t) * math.cos(t), cz + (r0 + 0.1 * t) * math.sin(t) * 0.8) for t in ts])
    ring = []
    for t in np.linspace(0, 2 * math.pi, 60):  # looping ring round the face
        rr = 1.55 + 0.18 * math.sin(7 * t)
        ring.append((rr * math.cos(t), -0.35 + rr * 1.05 * math.sin(t)))
    groove(ring)
    for r_ in range(3):  # curls in the hair at the back
        for c_ in range(5):
            f.add(Sphere(P(((c_ - 2) * 0.8, 2.3, 0.8 - r_ * 1.0)), 0.36 * hs), k=0.08)
    # ---- open, hooked hands
    for sx in (-1, 1):
        h = J[("hand", sx)]
        fw = _n(h - J[("elbow", sx)])
        for op, q, k in open_hand_ops(h, fw, (0, -1.0, 0.2), s=s, spread=1.5):
            f.apply(q, op, k)
    # ---- belt, fringed kilt, arm bands
    pel = J["pelvis"]
    f.add(Torus(pel + np.array([0, 0, 1.3 * s]), (0, 0, 1.0), 2.95 * s, 0.55 * s), k=0.3)
    for j in range(18):
        a = 2 * math.pi * j / 18
        d = np.array([math.cos(a), math.sin(a), 0])
        f.add(Sphere(pel + np.array([0, 0, 1.3 * s]) + d * (2.95 * s + 0.5 * s), rf(0.3 * s)), k=0.05)
        f.add(Cone(pel + np.array([0, 0, 0.9 * s]) + d * 2.9 * s, pel + np.array([0, 0, -2.6 * s]) + d * 3.7 * s, 0.6 * s, 0.45 * s), k=0.4)
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        f.add(Torus(sh + (el - sh) * 0.5, _n(el - sh), 1.05 * s, rf(0.3 * s)), k=0.08)
        f.add(Torus(wr - (wr - el) * 0.15, _n(wr - el), 0.75 * s, rf(0.34 * s)), k=0.08)


def cedars(H, rng):
    ops = []
    c = np.array([-15.0, 11.0, H])  # young cedar: trunk and tiers of flat foliage
    ops.append(("add", Cone(c, c + np.array([0, 0, 24.0]), 1.4, 0.45), 0.3))
    for i, (z, r) in enumerate(((6.0, 6.2), (11.0, 5.0), (15.5, 3.8), (19.5, 2.6), (23.0, 1.4))):
        q = c + np.array([0.4 * (i % 2), 0.3, z])
        ops.append(("add", Ellipsoid(q, (r, r * 0.8, 0.9)), 0.4))
        ops.append(("add", Ellipsoid(q + np.array([0, 0, -0.5]), (r * 0.9, r * 0.7, 0.6)), 0.3))
        if i < 3:
            for a in range(5):
                ang = 2 * math.pi * a / 5 + i
                ops.append(("add", Ellipsoid(q + np.array([math.cos(ang) * r * 0.8, math.sin(ang) * r * 0.65, 0.3]), (1.2, 1.2, 0.5)), 0.3))
    st = np.array([13.0, 12.0, H])  # sawn stump
    ops.append(("add", Cone(st, st + np.array([0, 0, 3.2]), 3.0, 2.6), 0.2))
    ops.append(("sub", Torus(st + np.array([0, 0, 3.2]), (0, 0, 1.0), 1.4, 0.08), 0.03))
    for a in range(4):
        ang = 2 * math.pi * a / 4 + 0.4
        ops.append(("add", Cone(st + np.array([math.cos(ang) * 2.4, math.sin(ang) * 2.4, 0.8]),
                                st + np.array([math.cos(ang) * 4.6, math.sin(ang) * 4.6, -0.2]), 0.9, 0.4), 0.3))  # roots
    for (x, y) in ((6.0, -14.0), (-8.0, -12.0), (16.0, -4.0)):  # fallen cones
        ops.append(("add", Ellipsoid((x, y, H + 0.6), (0.7, 1.1, 0.7), rot_matrix(0, 80, x * 20)), 0.1))
    return ops


def build(seed=3131):
    global HEAD_TOP
    H = base_dims(50.0)[1]
    m, HEAD_TOP, _ = figure_build(pose(lambda z: H + z), head, seed, D=50.0, feet=lambda J, g: bare_feet(J, g, s=S * 0.95),
                                  extras=[coils], ground_ops=cedars, base_style="earth", skin=(0.06, 2.4), z_top=60.0, h=0.13,
                                  arm_sleeve=1.0, leg_trouser=1.0)
    return m


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP

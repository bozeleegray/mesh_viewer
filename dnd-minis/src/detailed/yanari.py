"""Yanari, Medium, 25 mm base: the house-rattlers of Japanese folklore (Toriyama Sekien), swarms of tiny oni that
cause the unexplained creaks, bangs and shaking of old houses at night by pounding and shaking the walls, posts and
floorboards. A corner of an old house, a post and two plastered walls on a raised floor, is swarmed by a gang of
tiny horned imps: one hammering the post with a mallet, one shaking a shutter, two hanging off the beam, one tugging
at the floorboards, one riding a rattling teakettle.

Built directly as one signed-distance field in the 25 mm frame: a raised plank floor, a corner post and a crossbeam,
two plaster wall panels with half-timber framing, a wooden shutter hanging askew; six small oni, each with a
pot-belly, a loincloth, stubby horns, big eyes and a fanged grin, in different poses; a mallet, a teakettle on a
hearth hook, scattered nails.

Base (flagstone): an old house corner.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, they face -Y, x > 0 is the left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Yanari", "diam": 25.0, "size": "M", "height": 17.0, "color": (150, 70, 60)}
TAGS = {"category": "monster", "race": "yanari", "creature_type": "fiend", "role": "house rattler swarm",
        "weapons": ["mallet"], "gear": [], "armor": "none",
        "features": ["swarm of tiny oni", "house corner", "horns"],
        "pose": "swarming over a house corner, shaking it"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _imp(f, p, yaw, rf, arms=((0.8, -0.2, 0.5), (-0.8, -0.2, 0.5)), legs=True, s=1.0):
    """A small oni standing/hanging at p (feet), facing yaw (deg); arms are end offsets (local) for the hands."""
    a = math.radians(yaw)
    rot = np.array([[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1.0]])
    L = lambda v: rot @ np.array(v) * s
    bc = p + L((0, 0, 1.6))
    f.add(Ellipsoid(bc, (0.75 * s, 0.65 * s, 0.85 * s)), k=0.2)  # pot-belly
    f.add(Box(bc + L((0, -0.3, -0.7)), (0.6 * s, 0.4 * s, 0.3 * s), 0.1), k=0.05)  # loincloth
    if legs:
        for sx in (-1, 1):
            f.add(Tube([bc + L((sx * 0.35, 0, -0.6)), p + L((sx * 0.4, 0, 0.3))], [0.32, 0.3]), k=0.1)
            f.add(Ellipsoid(p + L((sx * 0.4, -0.2, 0.2)), (0.32, 0.45, 0.22)), k=0.05)
    hc = bc + L((0, -0.1, 1.25))
    f.add(Sphere(hc, 0.7 * s), k=0.15)
    for sx in (-1, 1):
        f.add(Cone(hc + L((sx * 0.38, -0.1, 0.5)), hc + L((sx * 0.75, -0.15, 0.85)), 0.26, rf(0.12)), k=0.03)  # stubby horns
        f.add(Sphere(hc + L((sx * 0.28, -0.6, 0.12)), 0.2), k=0.02)  # big eyes
    f.sub(Ellipsoid(hc + L((0, -0.62, -0.28)), (0.35 * s, 0.2 * s, 0.12 if rf(0.12) == 0.12 else 0.15)), k=0.02)  # grin
    for sx in (-1, 1):
        f.add(Cone(hc + L((sx * 0.22, -0.65, -0.2)), hc + L((sx * 0.22, -0.66, -0.45)), 0.13 if rf(0.13) == 0.13 else 0.16, rf(0.1)), k=0.01)  # fangs
    hands = []
    for (dx, dy, dz) in arms:
        sx = 1 if dx > 0 else -1
        sh = bc + L((sx * 0.6, 0, 0.45))
        hd = sh + L((dx, dy, dz))
        f.add(Tube([sh, hd], [0.3, 0.28]), k=0.08)
        f.add(Sphere(hd, 0.3), k=0.05)
        hands.append(hd)
    return hc, hands


def build(seed=8989):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 18.0), config.vox(0.06))
    G = H + 0.2
    # ---- raised plank floor
    f.add(Box(np.array([0, 0, G + 0.3]), (12.5, 12.5, 0.8), 0.05), k=0.03)
    for x in np.arange(-11, 12, 2.0):
        f.sub(Box(np.array([x, 0, G + 1.1]), (0.1 if rf(0.1) == 0.1 else 0.15, 12.5, 0.12), 0.02), k=0.01)
    F = G + 1.1
    # ---- corner post, crossbeams and two plaster walls with half-timber framing (corner at the back right)
    cp = np.array([5.0, 5.0])
    f.add(Box(np.array([cp[0], cp[1], F + 7.0]), (0.7, 0.7, 7.0), 0.08), k=0.03)
    f.add(Box(np.array([cp[0] - 6.0, cp[1], F + 13.5]), (6.5, 0.6, 0.55), 0.05), k=0.03)  # beam along X
    f.add(Box(np.array([cp[0], cp[1] - 6.0, F + 13.5]), (0.6, 6.5, 0.55), 0.05), k=0.03)  # beam along Y
    f.add(Box(np.array([cp[0] - 6.0, cp[1] + 0.3, F + 6.8]), (6.5, 0.4, 6.8), 0.05), k=0.03)  # back wall
    f.add(Box(np.array([cp[0] + 0.3, cp[1] - 6.0, F + 6.8]), (0.4, 6.5, 6.8), 0.05), k=0.03)  # side wall
    for x in (-3.5, -8.0):
        f.add(Box(np.array([x, cp[1] - 0.15, F + 6.8]), (0.35, 0.25, 6.8), 0.05), k=0.02)  # timber studs
    f.add(Box(np.array([cp[0] - 6.0, cp[1] - 0.15, F + 4.5]), (6.5, 0.25, 0.3), 0.05), k=0.02)  # rail
    # shutter hanging askew on the side wall
    f.add(Box(np.array([cp[0] - 0.4, cp[1] - 5.5, F + 7.5]), (0.3, 2.0, 2.4), 0.08, rot_matrix(0, 0, 12)), k=0.03)
    for z in (-1.2, 0.0, 1.2):
        f.add(Box(np.array([cp[0] - 0.75, cp[1] - 5.4, F + 7.5 + z]), (0.15 if rf(0.15) == 0.15 else 0.25, 1.9, 0.18 if rf(0.18) == 0.18 else 0.25), 0.03, rot_matrix(0, 0, 12)), k=0.01)
    # ---- the yanari swarm
    _, hs = _imp(f, np.array([2.0, 2.5, F]), 30, rf, arms=((0.6, 0.6, 1.4), (-0.6, 0.6, 1.4)))  # hammering the post
    mh = (hs[0] + hs[1]) / 2
    f.add(Tube([mh, mh + np.array([1.3, 1.0, 1.0])], [0.28, 0.28]), k=0.03)  # mallet handle
    f.add(Tube([mh + np.array([1.0, 0.6, 1.8]), mh + np.array([1.8, 1.4, 0.4])], [0.65, 0.65]), k=0.03)  # mallet head
    _imp(f, np.array([3.2, -3.5, F]), 70, rf, arms=((0.9, 0.5, 1.0), (-0.3, 0.9, 1.3)))  # shaking the shutter
    _imp(f, np.array([-3.0, -3.0, F]), -10, rf, arms=((0.6, -0.5, -1.0), (-0.6, -0.5, -1.0)))  # tugging at the floorboards
    f.add(Box(np.array([-3.0, -4.8, F + 0.3]), (1.0, 0.5, 0.25), 0.05, rot_matrix(20, 0, 0)), k=0.02)  # prised-up board
    for (x, s) in ((-2.0, 1), (-6.5, -1)):  # two hanging off the beam by their arms
        hp = np.array([x, cp[1] - 0.6, F + 13.0])
        f.add(Ellipsoid(hp + np.array([0, -0.4, -2.6]), (0.75, 0.65, 0.85)), k=0.2)
        hc = hp + np.array([0, -0.5, -1.4])
        f.add(Sphere(hc, 0.7), k=0.15)
        for sx in (-1, 1):
            f.add(Tube([hp + np.array([sx * 0.5, -0.4, -2.2]), hp + np.array([sx * 0.6, 0.0, 0.0])], [0.3, 0.28]), k=0.08)  # arms up to the beam
            f.add(Cone(hc + np.array([sx * 0.38, -0.1, 0.5]), hc + np.array([sx * 0.75, -0.15, 0.85]), 0.26, rf(0.12)), k=0.03)
            f.add(Sphere(hc + np.array([sx * 0.28, -0.6, 0.12]), 0.2), k=0.02)
            f.add(Tube([hp + np.array([sx * 0.35, -0.4, -3.2]), hp + np.array([sx * 0.4 + s * 0.4, -0.7, -4.3])], [0.32, 0.3]), k=0.1)  # kicking legs
        f.sub(Ellipsoid(hc + np.array([0, -0.62, -0.28]), (0.35, 0.2, 0.15)), k=0.02)
    # one riding a rattling teakettle on a hearth hook
    tk = np.array([-6.5, -2.0, F + 0.85])
    f.add(Ellipsoid(tk, (1.3, 1.3, 1.0)), k=0.05)  # kettle
    f.add(Cone(tk + np.array([1.0, -0.4, 0.2]), tk + np.array([1.9, -0.8, 0.8]), 0.35, rf(0.25)), k=0.03)  # spout
    f.add(Torus(tk + np.array([0, 0, 1.0]), (0, 1, 0), 0.9, 0.18 if rf(0.18) == 0.18 else 0.22), k=0.02)  # bail handle
    _imp(f, tk + np.array([0, 0, 0.9]), 10, rf, arms=((0.7, 0.0, 0.8), (-0.7, -0.2, 0.9)), legs=True, s=0.9)
    HEAD_TOP = float(F + 14.1 - H)
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the beams above the base top."""
    return HEAD_TOP

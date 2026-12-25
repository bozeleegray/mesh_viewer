"""Werebear (hybrid form), Medium, 25 mm base: a towering, shaggy man-bear rearing up on a mossy forest
floor, both clawed paws raised and spread, its jaws open in a roar, a woodsman's rope belt still cinched
round its gut and a broken axe-haft stuck in the ground at its feet.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), heavy and broad: a deep
chest, a big shoulder hump, a pot belly, thick shaggy arms and legs. Paws: broad padded hands with five
long hooked claws each. Feet: wide plantigrade bear feet with toe pads and claws. Head: a broad, round
bear skull with a short heavy muzzle, a wet nose, small round ears, a heavy brow and an open roaring jaw
with fangs. Coat: shaggy fur tufts down the back, shoulders and forearms, with coarse noise over all.
Clothes: a rope belt.

Base (forest): moss, pine cones, a fallen log and a broken axe haft.

Engraved HP 135 (SRD 5.1 Werebear).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import arm_ops, leg_ops, solve_pose, torso_ops

META = {"name": "Werebear", "diam": 25.0, "size": "M", "height": 26.0, "color": (110, 84, 62)}
TAGS = {"category": "monster", "race": "werebear", "creature_type": "humanoid", "role": "brute",
        "weapons": ["claws", "bite"], "gear": ["rope belt"], "armor": "none",
        "features": ["bear head", "claws", "shaggy fur", "lycanthrope"], "pose": "rearing, roaring, claws raised"}
HEAD_TOP = None


def _basis(d, up=(0, 0, 1.0)):
    z = _n(d)
    x = np.cross(up, z)
    if np.linalg.norm(x) < 1e-6:
        x = np.cross((1.0, 0, 0), z)
    x = _n(x)
    return np.stack([x, np.cross(z, x), z], 1)


def _paw(c, fwd, palm, s, rf):
    """Broad padded paw with five long hooked claws."""
    f = _n(fwd)
    pn = _n(np.asarray(palm, float) - f * (np.asarray(palm, float) @ f))
    sd = np.cross(pn, f)
    M = np.stack([sd, pn, f], 1)
    ops = [("add", Ellipsoid(c + f * 0.4 * s, np.array([1.25, 0.7, 1.1]) * s, M), 0.3)]
    for i in range(5):
        x = (-1.0 + 0.5 * i) * s
        a = c + sd * x + f * (1.2 - 0.12 * abs(i - 2)) * s
        ops.append(("add", Sphere(a, 0.42 * s), 0.15))  # finger pad
        t1 = a + f * 0.7 * s + sd * x * 0.25
        t2 = t1 + f * 0.45 * s + pn * 0.55 * s
        ops.append(("add", Cone(a, t1, 0.34, 0.3), 0.08))
        ops.append(("add", Cone(t1, t2, 0.3, rf(0.24)), 0.05))  # hooked claw
    return ops


def _bear_head(hc, R, s, rf):
    """Round bear skull, short heavy muzzle, roaring open jaw. Returns (body ops, detail ops, nose, crown)."""
    P = lambda q: hc + R @ (np.asarray(q, float) * s)  # noqa: E731
    E = lambda q, r, k, M=R: ("add", Ellipsoid(P(q), np.asarray(r, float) * s, M), k)  # noqa: E731
    jawR = R @ rot_matrix(28, 0, 0)
    body = [E((0, 0.2, 0.2), (2.1, 2.0, 1.85), 0.0),  # skull
            E((0, -0.6, -0.6), (1.9, 1.6, 1.5), 0.6),  # cheeks / jowls
            E((0, -2.2, -0.15), (1.05, 1.4, 0.8), 0.5),  # upper muzzle
            E((0, -2.0, -1.25), (0.85, 1.3, 0.42), 0.3, jawR),  # lower jaw, dropped
            E((0, -0.2, 1.3), (1.7, 1.2, 0.7), 0.5)]  # heavy brow
    det = []
    det.append(("sub", Ellipsoid(P((0, -2.3, -0.75)), np.array([0.7, 1.1, 0.3]) * s, R @ rot_matrix(14, 0, 0)), 0.2))  # mouth gape
    det.append(("add", Ellipsoid(P((0, -3.45, 0.0)), np.array([0.55, 0.38, 0.38]) * s, R), 0.12))  # nose
    for sx in (-1, 1):
        det.append(("sub", Sphere(P((sx * 0.22, -3.75, 0.0)), 0.13 * s), 0.04))  # nostrils
        det.append(("add", Cone(P((sx * 0.6, -3.0, -0.55)), P((sx * 0.62, -3.05, -1.1)), 0.24, rf(0.22)), 0.05))  # upper fang
        det.append(("add", Cone(P((sx * 0.55, -3.0, -1.35)), P((sx * 0.6, -3.05, -0.95)), 0.22, rf(0.2)), 0.05))  # lower fang
        det.append(("add", Ellipsoid(P((sx * 1.45, 0.6, 1.75)), np.array([0.55, 0.4, 0.55]) * s, R), 0.2))  # round ear
        det.append(("sub", Ellipsoid(P((sx * 1.45, 0.3, 1.8)), np.array([0.3, 0.2, 0.32]) * s, R), 0.1))  # ear hollow
        det.append(("sub", Sphere(P((sx * 0.85, -1.3, 0.75)), 0.25 * s), 0.08))  # eye socket
        det.append(("add", Sphere(P((sx * 0.85, -1.25, 0.72)), 0.2 * s), 0.04))  # small eye
    return body, det, P((0, -3.45, 0.0)), P((0, 0.2, 2.0))


def build(seed=1088):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.085)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.0, "pelvis": (0.0, 1.2, Z(11.8)), "pelvis_rot": (-4, 0, 0), "chest_rot": (-8, 0, 0),
            "head_rot": (-10, 0, 0), "span_mul": 1.15, "head_scale": 1.0, "leg_mul": 0.9,
            "ankle": {-1: (-2.9, -0.8, Z(1.8)), 1: (2.9, 2.6, Z(1.8))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "knee_pole": {-1: (-0.3, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "hand": {-1: (-7.6, -2.6, Z(22.8)), 1: (7.4, -2.2, Z(22.2))},
            "elbow_pole": {-1: (-1.0, 0.3, -0.5), 1: (1.0, 0.3, -0.5)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=1.2, chest_mul=1.35)
    ops += [("add", Ellipsoid(Pc((0, 1.3, 2.0)), np.array([3.4, 2.2, 2.3]) * s, Rc), 0.9),  # shoulder hump
            ("add", Ellipsoid(Pc((0, -1.1, -2.2)), np.array([3.0, 2.4, 2.4]) * s, Rc), 0.9)]  # pot belly
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.35, bare_forearm=False)
        ops += leg_ops(J, sx, trouser=1.3)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        sd = np.cross(tf, (0, 0, 1))
        fc = np.array([an[0], an[1], Z(0.6)]) + tf * 0.8
        Mf = np.stack([sd, tf, np.array([0, 0, 1.0])], 1)
        ops.append(("add", Cone(an, fc, 1.05, 0.95), 0.3))
        ops.append(("add", Ellipsoid(fc + tf * 0.5, (1.25, 1.7, 0.65), Mf), 0.3))  # broad bear foot
        for i in range(5):
            x = -0.9 + 0.45 * i
            tp = fc + tf * (1.9 - 0.15 * abs(i - 2)) + sd * x
            ops.append(("add", Sphere(tp + np.array([0, 0, -0.05]), 0.36), 0.1))  # toe pad
            det.append(("add", Cone(tp + tf * 0.2, tp + tf * 0.75 + np.array([0, 0, -0.35]), 0.26, rf(0.22)), 0.04))  # claw
        wr = J[("wrist", sx)]
        fwd = _n(J[("hand", sx)] - J[("elbow", sx)] + np.array([0, 0, 2.0]))
        ops += _paw(wr + fwd * 0.3, fwd, np.array([0, -1.0, 0.2]), s * 1.3, rf)
    # ---- roaring bear head
    hR = J["Rh"] @ rot_matrix(-6.0, 0.0, 0.0)
    hc = J["head"] + J["Rh"] @ np.array([0, -0.2, 0.0])
    hb, hd, nose, crown = _bear_head(hc, hR, s * 1.0, rf)
    ops += hb
    ops.append(("add", Cone(J["neck"] if "neck" in J else J["chest"] + Rc @ np.array([0, 0, 2.5]), hc, 1.9, 1.7), 0.8))  # thick neck
    det += hd
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(31.0)), h)
    f.apply_ops(ops)
    # ---- shaggy coat
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    n1, n2 = Noise3(0.8, seed), Noise3(0.32, seed + 1)
    f.d[band] = (f.d[band] + 0.07 * n1(Xb, Yb, Zb) - 0.05 * np.abs(n2(Xb, Yb, Zb))).astype(np.float32)
    for op, p, k in det:
        f.apply(p, op, k)
    # ---- shaggy fur tufts: back of the head, shoulders, spine and forearms
    tufts = []
    for j in range(12):
        t = j / 11
        o = hc + (J["pelvis"] - hc) * t
        tufts.append((o, Rc @ _n(np.array([rng.uniform(-0.6, 0.6), 1.0, 0.2 - 0.6 * t]))))
    for sx in (-1, 1):
        for t in (0.3, 0.55, 0.8):
            o = J[("elbow", sx)] + (J[("wrist", sx)] - J[("elbow", sx)]) * t
            tufts.append((o, _n(np.array([sx * 1.0, 0.6, -0.3]))))
        tufts.append((J[("sh", sx)], _n(np.array([sx * 1.0, 0.3, 0.4]))))
    for o, d in tufts:
        tp = f.surface_point(o, d, t_max=8.0)
        if tp is None:
            continue
        for _ in range(2):
            dd = _n(d + rng.normal(size=3) * 0.25 + np.array([0, 0, -0.5]))
            f.add(Cone(tp - dd * 0.3, tp + dd * rng.uniform(0.6, 0.95), 0.55, rf(0.38)), k=0.25)
    # ---- torn shirt rags and a rope belt
    pel = J["pelvis"]
    up = Rp @ np.array([0, 0, 1.0])
    f.add(Torus(pel + up * 0.8, up, 3.2 * s, rf(0.38)), k=0.15)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(crown[2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- forest floor: moss, pine cones, a fallen log, a broken axe haft
    gops = [("add", Cone((-9.5, 5.5, Z(0.4)), (-2.0, 10.0, Z(0.4)), 1.1, 0.95), 0.3)]  # fallen log
    gops.append(("add", Cone((-2.2, 9.9, Z(0.4)), (-1.2, 9.4, Z(1.6)), 0.4, 0.34), 0.15))  # snapped branch
    for _ in range(6):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(6.5, 10.5)
        c = np.array([r * math.cos(a), r * math.sin(a), Z(0.35)])
        if c[1] > 4.0 and c[0] < -1.0:
            continue
        M = rot_matrix(0, 80, rng.uniform(0, 180))
        gops.append(("add", Ellipsoid(c, (0.5, 0.5, 0.8), M), 0.05))  # pine cone
        for k_ in range(3):
            gops.append(("add", Ellipsoid(c + M @ np.array([0, 0, -0.5 + 0.5 * k_]), (0.6, 0.6, 0.2), M), 0.05))
    for _ in range(5):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(3.0, 10.0)
        gops.append(("add", Ellipsoid((r * math.cos(a), r * math.sin(a), Z(0.0)), (1.4, 1.1, 0.45)), 0.4))  # moss mound
    hb_ = np.array([6.5, -6.5, Z(0.0)])
    gops.append(("add", Cone(hb_, hb_ + np.array([1.2, 0.8, 4.2]), 0.42, 0.4), 0.1))  # axe haft stuck in the ground
    gops.append(("add", Box(hb_ + np.array([1.2, 0.8, 3.8]), np.array([0.3, 1.2, 0.7]), 0.12, rot_matrix(0, 15, 35)), 0.05))  # axe head
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (raised paws excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/werebear.py",
#  "items": [
#   {"id": "detail:werebear", "name": "Werebear", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/werebear.jpg", "hp": 135, "armor_class": 11, "challenge": 5.0, "stat_block": "Werebear (SRD 5.1)", "engraved": "HP 135",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "feywild", "forest", "hills", "mountain", "shadowfell", "urban"],
#     "features": ["bear head", "claws", "lycanthrope", "shaggy fur"],
#     "gear": ["rope belt"],
#     "immunity": ["bludgeoning", "piercing", "slashing"],
#     "pose": ["rearing, roaring, claws raised"],
#     "race": ["werebear"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///

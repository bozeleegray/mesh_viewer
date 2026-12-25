"""Poltergeist (#1151), Medium, 25 mm base: a noisy spirit that is mostly the air it has stirred up.

A twisting column of force rises from a swirl on a plank floor and swells into a hunched chest and a
howling face with hollow eyes and a gaping mouth, its hair streaming back. One arm is raised to hurl, the
other claws forward. Ribbons of the whirlwind carry what it has snatched from the room: a tumbling chair,
an open book, a candlestick, a plate, a bottle and a carving knife. Every object is rooted in the column,
a ribbon or a hand, so the figure prints as one piece.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.canine import FlatCone, _n, _tip

META = {"name": "Poltergeist", "diam": 25.0, "size": "M", "height": 36.0, "color": (150, 166, 178)}
TAGS = {"category": "monster", "race": "ghost", "creature_type": "undead", "role": "spirit", "weapons": ["knife"],
        "gear": ["chair", "book", "candlestick", "plate", "bottle"], "armor": "none",
        "features": ["ethereal", "claws", "hair"], "pose": "hovering"}
HEAD_TOP = None


def spine(u):
    """Centre line of the column, u from 0 (floor) to 1 (chest), heights above the base top."""
    return np.array([1.5 * math.sin(u * 5.2), 0.9 * math.cos(u * 4.0) - 0.3 - 0.7 * u, 0.3 + 22.0 * u])


def core_r(u):
    return 1.15 + 1.5 * u ** 1.6 + 2.0 * (1 - u) ** 5


def chain(pts, radii, k=0.3):
    return [("add", Cone(pts[i], pts[i + 1], radii[i], radii[i + 1]), k) for i in range(len(pts) - 1)]


def ribbon(pts, w0, w1, t, k=0.25, normal_up=True):
    """Flat band of moving air through pts, its width running from w0 to w1."""
    ops = []
    n = len(pts) - 1
    for i in range(n):
        a, b = pts[i], pts[i + 1]
        d = _n(b - a)
        side = np.array([0, 0, 1.0]) if normal_up and abs(d[2]) < 0.85 else np.cross(d, (0, 1.0, 0))
        wa, wb = w0 + (w1 - w0) * i / n, w0 + (w1 - w0) * (i + 1) / n
        ops.append(("add", FlatCone(a, b, wa, wb, t, side=side, rr=0.35 * t), k))
    return ops


def column_ops(H):
    Z = np.array([0, 0, H])
    us = np.linspace(0, 1, 26)
    ops = chain([spine(u) + Z for u in us], [core_r(u) for u in us], 0.4)
    t = config.fdm_pick(0.9, 1.35)
    for j in range(3):  # ribbons winding up round the core
        pts = []
        for u in np.linspace(0.02, 0.98, 40):
            a = 2 * math.pi * (j / 3 + 1.5 * u)
            r = core_r(u) + 0.45 + 0.35 * math.sin(math.pi * u)
            pts.append(spine(u) + Z + np.array([r * math.cos(a), r * math.sin(a), 0]))
        ops += ribbon(pts, 0.85, 0.7, t)
    for j in range(4):  # the swirl on the floor
        pts = []
        for u in np.linspace(0, 1, 16):
            a = math.pi / 2 * j + 2.4 * u
            r = 1.5 + 6.6 * u
            pts.append(np.array([r * math.cos(a), r * math.sin(a), H + 0.45 - 0.2 * u]))
        ops += chain(pts, list(np.linspace(0.85, config.r_feature(0.32), 16)), 0.5)
    return ops


def torso_ops(H):
    Z = lambda x, y, z: np.array([x, y, H + z])
    c = spine(1.0)
    ops = [("add", Cone(c + [0, 0, H - 1.0], Z(0, -1.3, 24.6), 2.4, 2.9), 1.2),
           ("add", Ellipsoid(Z(0, -1.1, 25.2), (3.5, 2.4, 2.5), rot_matrix(-12, 0, 0)), 1.0),
           ("add", Cone(Z(0, -1.6, 26.6), Z(0, -2.3, 28.4), 1.3, 1.2), 0.8)]
    for j in range(-2, 3):  # ragged wisps trailing down the back
        x = 1.35 * j
        pts = [Z(x * 0.7, 0.4, 26.0), Z(x * 1.1, 2.3, 23.6 + 0.3 * abs(j)), Z(x * 1.2, 3.0, 20.4 + 0.9 * abs(j)),
               Z(x * 1.5, 4.6, 19.0 + 1.2 * abs(j))]
        ops += ribbon(pts, 0.95, config.r_feature(0.28), config.fdm_pick(0.85, 1.3), 0.4)
    return ops


def head_parts(H):
    """(additive ops, carving ops) for the howling head."""
    c = np.array([0.0, -2.7, H + 30.6])
    R = rot_matrix(-8, 0, 0)
    P = lambda x, y, z: c + R @ np.array([x, y, z])
    add = [("add", Ellipsoid(c, (2.35, 2.5, 2.75), R), 0.7),
           ("add", Ellipsoid(P(0, -0.9, -2.1), (1.55, 1.45, 1.7), R), 0.8),  # dropped jaw
           ("add", Cone(P(0, -2.25, 0.4), P(0, -2.75, -0.45), 0.32, config.r_feature(0.38)), 0.3)]  # nose
    for sx in (-1, 1):
        add.append(("add", Cone(P(sx * 0.2, -2.3, 0.75), P(sx * 1.8, -1.8, 1.35), 0.48, 0.34), 0.35))  # brow
        add.append(("add", Cone(P(sx * 1.75, -1.6, -0.35), P(sx * 0.95, -2.1, -0.9), 0.42, 0.3), 0.4))  # cheekbone
    carve = [("sub", Ellipsoid(P(sx * 0.95, -2.35, 0.1), (0.68, 0.95, 0.55), R @ rot_matrix(0, sx * -18, 0)), 0.15)
             for sx in (-1, 1)]
    carve.append(("sub", Ellipsoid(P(0, -2.35, -1.85), (0.85, 1.5, 1.2), R), 0.2))  # gaping mouth
    late = [("add", Sphere(P(sx * 0.95, -1.75, 0.08), config.r_feature(0.3)), 0.05) for sx in (-1, 1)]  # eyes
    for j, (x, z, dx, dz) in enumerate(((-1.7, 1.2, -2.6, 0.4), (-1.0, 2.1, -1.4, 2.2), (0.0, 2.4, 0.2, 2.9),
                                        (1.0, 2.1, 1.6, 1.8), (1.7, 1.2, 2.8, -0.2), (-1.8, -0.2, -2.0, -1.4),
                                        (1.8, -0.2, 1.9, -1.0))):  # hair blown back and up
        a = P(x * 0.85, 0.2, z * 0.85)
        b = a + np.array([dx * 0.6, 2.2, dz * 0.6 + 0.3])
        e = a + np.array([dx, 4.3, dz + (0.9 if j % 2 else -0.2)])
        add += chain([a, b, e], [0.85, 0.6, config.r_feature(0.25)], 0.35)
    return add, carve + late


def arm_ops(H, sx, pts, reach):
    """Arm through shoulder, elbow, wrist; a splayed clawed hand opening toward `reach`."""
    sh, el, wr = (np.array([p[0], p[1], p[2] + H]) for p in pts)
    rf = config.r_feature
    ops = chain([sh, el, wr], [1.3, 0.9, 0.65], 0.5)
    d = _n(np.asarray(reach, float))
    s = _n(np.cross(d, (0, 0, 1.0)))
    palm = wr + d * 0.8
    ops.append(("add", Ellipsoid(palm, (0.95, 0.95, 0.95)), 0.3))
    for j, x in enumerate((-1.05, -0.35, 0.35, 1.05)):
        k1 = palm + d * 1.15 + s * x
        k2 = k1 + d * 0.95 + s * x * 0.45 + np.array([0, 0, -0.45])
        ops += chain([palm, k1, k2], [rf(0.42), rf(0.36), rf(0.3)], 0.12)
        ops.append(("add", Cone(k2, k2 + d * 0.3 + np.array([0, 0, -0.8]), rf(0.28), _tip(0.1)), 0.05))
    th = palm - s * sx * 1.2 + d * 0.6 + np.array([0, 0, -0.5])
    ops += chain([palm, th, th + d * 0.9], [rf(0.45), rf(0.36), _tip(0.12)], 0.12)
    # torn sleeve of mist streaming from the forearm
    a = el * 0.55 + wr * 0.45
    ops += ribbon([el, a + [sx * 0.2, 0.6, -1.8], a + [sx * 0.6, 1.8, -3.6]], 0.95, rf(0.28),
                  config.fdm_pick(0.85, 1.3), 0.4)
    return ops


# ------------------------------------------------------------------ snatched objects
def chair_ops(c, R):
    """A tumbling ladder-back chair, about 4.4 x 4.4 x 9 mm."""
    P = lambda x, y, z: c + R @ np.array([x, y, z])
    r = config.fdm_pick(0.5, 0.65)
    ops = [("add", Box(c, (2.3, 2.2, 0.55), 0.2, R), 0.05)]
    for x in (-1.8, 1.8):
        for y in (-1.7, 1.7):
            ops.append(("add", Cone(P(x, y, 0), P(x * 1.1, y * 1.1, -4.1), r, r), 0.1))
        ops.append(("add", Cone(P(x, 1.7, 0), P(x, 2.1, 4.8), r + 0.05, r), 0.1))
        ops.append(("add", Sphere(P(x, 2.1, 4.95), r * 1.35), 0.05))
        ops.append(("add", Cone(P(x * 1.06, -1.82, -2.6), P(x * 1.06, 1.82, -2.6), r * 0.85), 0.05))
    for z, y in ((2.4, 1.9), (4.1, 2.04)):
        ops.append(("add", Box(P(0, y, z), (1.9, 0.42, 0.55), 0.15, R), 0.05))
    return ops


def book_ops(c, R):
    """An open book, pages fluttering."""
    ops = []
    for sx in (-1, 1):
        Rs = R @ rot_matrix(0, -sx * 24, 0)
        mid = c + Rs @ np.array([sx * 1.45, 0, 0])
        ops.append(("add", Box(mid, (1.55, 2.05, 0.42), 0.15, Rs), 0.05))
        ops.append(("add", Box(mid + Rs @ np.array([-sx * 0.12, 0, 0.55]), (1.3, 1.78, 0.34), 0.2, Rs), 0.05))
        for y in (-0.9, -0.2, 0.5):
            ops.append(("sub", Box(mid + Rs @ np.array([0, y, 0.95]), (0.9, 0.13, 0.17), 0.05, Rs), 0.0))
    ops.append(("add", Cone(c + R @ np.array([0, -2.0, -0.1]), c + R @ np.array([0, 2.0, -0.1]), 0.55), 0.1))
    return ops


def candlestick_ops(c, R):
    P = lambda z: c + R @ np.array([0, 0, z])
    ops = [("add", Ellipsoid(P(-2.2), (1.35, 1.35, 0.5), R), 0.05)]
    ops += chain([P(-2.2), P(0.6)], [0.55, 0.5], 0.2)
    ops += [("add", Sphere(P(-0.9), 0.8), 0.15), ("add", Ellipsoid(P(0.75), (1.0, 1.0, 0.35), R), 0.1),
            ("add", Cone(P(0.7), P(2.9), 0.62, 0.55), 0.05),
            ("add", Cone(P(3.25), P(4.3), config.r_feature(0.45), _tip(0.1)), 0.25),  # flame
            ("add", Cone(P(2.9), P(3.3), config.r_feature(0.3), config.r_feature(0.35)), 0.15)]
    return ops


def plate_ops(c, R):
    n = R @ np.array([0, 0, 1.0])
    return [("add", Ellipsoid(c, (2.3, 2.3, config.fdm_pick(0.6, 0.85)), R), 0.05),
            ("sub", Ellipsoid(c + n * 0.75, (1.55, 1.55, 0.45), R), 0.1)]


def bottle_ops(c, R):
    P = lambda z: c + R @ np.array([0, 0, z])
    return [("add", Cone(P(-1.7), P(0.5), 1.05, 1.0), 0.05), ("add", Cone(P(0.5), P(1.7), 1.0, 0.45), 0.2),
            ("add", Cone(P(1.5), P(3.0), 0.48, 0.45), 0.15), ("add", Sphere(P(3.0), 0.6), 0.05)]


def knife_ops(grip, tip):
    d = _n(tip - grip)
    s = _n(np.cross(d, (0, 1.0, 0)))
    g = grip + d * 1.9
    return [("add", Cone(grip, g, 0.55, 0.5), 0.05),
            ("add", Cone(g - s * 0.8, g + s * 0.8, config.r_feature(0.35)), 0.05),
            ("add", FlatCone(g, tip, 0.8, config.r_feature(0.15), config.fdm_pick(0.7, 1.2), side=s), 0.05)]


def objects(H):
    """(solid ops) for everything it flings, each carried by a ribbon from the column."""
    Z = lambda x, y, z: np.array([x, y, H + z])
    A = lambda u: spine(u) + np.array([0, 0, H])
    t = config.fdm_pick(0.8, 1.3)
    ops = []
    carry = lambda pts, w0=2.0, w1=0.6: ribbon(pts, w0, w1, t, 0.3)
    ops += carry([A(0.25), Z(3.6, -1.6, 7.0), Z(5.8, -1.6, 9.3)], 2.2, 0.8)
    ops += carry([A(0.08), Z(4.4, 0.6, 3.4), Z(6.4, -0.6, 6.0)], 1.1, 0.5)
    ops += chair_ops(Z(6.3, -1.5, 9.8), rot_matrix(14, 32, -28))
    ops += carry([A(0.5), Z(-3.6, -2.4, 12.2), Z(-5.8, -3.6, 14.3)], 2.0, 1.0)
    ops += book_ops(Z(-6.0, -3.8, 15.0), rot_matrix(64, -14, -24))
    ops += carry([A(0.7), Z(3.6, 3.0, 17.0), Z(6.0, 3.2, 19.0)])
    ops += plate_ops(Z(6.4, 3.2, 19.6), rot_matrix(55, 30, 35))
    ops += carry([A(0.32), Z(-3.4, 3.4, 8.6), Z(-5.4, 3.8, 10.0)])
    ops += bottle_ops(Z(-5.8, 4.0, 10.4), rot_matrix(-25, -48, 0))
    ops += carry([A(0.55), Z(0.2, 4.2, 12.6), Z(1.6, 6.0, 14.4)], 1.6, 0.6)
    ops += knife_ops(Z(1.3, 5.6, 13.9), Z(4.6, 8.0, 18.2))
    # the candlestick swung up in the raised hand, about to be hurled
    ops += candlestick_ops(Z(6.0, -3.2, 33.3), rot_matrix(-6, 24, 0))
    return ops


def floor_field(H):
    """Plank floorboards: seams, staggered end joints, nail heads and a little grain."""
    R, _, R_top = base_dims(META["diam"])
    rp = R_top - 0.15
    f = Field((-rp - 0.3, -rp - 0.3, H - 0.6), (rp + 0.3, rp + 0.3, H + 0.8), config.vox(0.14))
    X, Y, Z = f.grid()
    w = 3.4
    i = np.floor((X + 1.7) / w)
    edge = np.abs((X + 1.7) / w - i - 0.5) * w  # distance from the plank centre
    joint_y = np.mod(Y + 5.7 * i + 3.0, 13.0)
    seam = (edge > w / 2 - 0.22) | (joint_y < 0.4)
    grain = 0.05 * Noise3(0.5, 7)(X * 2.5, Y * 0.3, Z * 0)
    top = H + 0.18 + grain - np.where(seam, 0.4, 0.0)
    for dy in (1.1, 11.9):
        nail = np.hypot(edge - 0.0, joint_y - dy) < 0.42
        top = np.where(nail, H + 0.42, top)
    f.d = np.maximum(np.maximum(Z - top, (H - 0.5) - Z), np.hypot(X, Y) - rp).astype(np.float32)
    return f.to_manifold()


def build(seed=1151):
    D = META["diam"]
    _, H, _ = base_dims(D)
    body = column_ops(H) + torso_ops(H)
    head_add, head_fine = head_parts(H)
    arms = arm_ops(H, 1, ((2.7, -1.2, 26.2), (5.9, -0.8, 28.6), (5.8, -2.4, 32.4)), (0.1, -0.85, 0.5))
    arms += arm_ops(H, -1, ((-2.7, -1.2, 25.8), (-5.6, -2.6, 23.0), (-5.0, -5.8, 23.6)), (0.1, -1.0, 0.1))
    stuff = objects(H)
    ops = body + head_add + arms + head_fine + stuff
    los, his = zip(*[p.bbox() for op, p, _k in ops if op == "add"])
    lo, hi = np.min(los, 0) - 1.0, np.max(his, 0) + 1.0
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, config.vox(config.fdm_pick(0.11, 0.115)))
    f.apply_ops(body + head_add + arms)
    # streaks of rushing air over the spirit, before the face and the objects are cut in
    idx = np.nonzero(np.abs(f.d) < 0.5)
    X = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    swirl = np.arctan2(X[:, 1], X[:, 0]) * 2.0 - 0.55 * X[:, 2]
    calm = np.clip((np.linalg.norm(X - np.array([0, -4.5, H + 30.2]), axis=1) - 2.2) / 1.5, 0, 1)
    f.d[idx] = (f.d[idx] + calm * 0.07 * np.sin(3.0 * swirl + 1.5 * Noise3(2.0, seed)(X[:, 0], X[:, 1], X[:, 2]))).astype(np.float32)
    for op, p, k in head_fine:
        f.apply(p, op, k)
    f.apply_ops(stuff)
    if config.FDM:  # grow the surface so fingers, hair tips and rims reach the 1.0 mm minimum
        f.d = f.d - np.float32(0.14)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m = f.to_manifold()
    global HEAD_TOP
    HEAD_TOP = 33.3
    return bevel_base(D) + floor_field(H) + m


def measure_height(m):
    """Crown of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/poltergeist.py",
#  "items": [
#   {"id": "detail:poltergeist", "name": "Poltergeist", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/poltergeist.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["ruins", "tomb", "urban"],
#     "features": ["claws", "ethereal", "hair"],
#     "gear": ["book", "bottle", "candlestick", "chair", "plate"],
#     "pose": ["hovering"],
#     "race": ["ghost"],
#     "role": ["spirit"],
#     "weapons": ["knife"]}}
#  ]}
# ///

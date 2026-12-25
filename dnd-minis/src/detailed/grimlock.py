"""Grimlock, Medium, 25 mm base: a hunched, eyeless cave brute stalking over a stony Underdark floor,
its head cocked and its wide nostrils flared as it hunts by smell and sound, a heavy club studded with
bone spikes raised in the right hand and the left hand clawing forward. Its gray skin is ridged and
scarred, it wears a ragged loincloth and a cord of teeth round its neck, and its face is a blank brow
of smooth skin over where eyes should be, above a mouth of jagged teeth.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), muscular and
stooped, with long arms. Hands: long clawed fingers (`ghoul._hand`). Head: a heavy, eyeless brow
smoothed over the sockets, flared nostrils, small ears, a wide jaw with jagged teeth. Skin: ridged,
scarred noise with scar seams. Club: a gnarled wooden club with bone spikes. Gear: a ragged loincloth and
a cord of teeth.

Base (rocky): a cave floor with stalagmite stumps, scattered bones and a gnawed skull.

Engraved HP 11 (SRD 5.1 Grimlock).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.parts import bone_ops, skull_ops

META = {"name": "Grimlock", "diam": 25.0, "size": "M", "height": 20.0, "color": (126, 124, 120)}
TAGS = {"category": "monster", "race": "grimlock", "creature_type": "humanoid", "role": "brute",
        "weapons": ["spiked bone club"], "gear": ["loincloth", "tooth necklace"], "armor": "none",
        "features": ["eyeless", "flared nostrils", "jagged teeth", "gray skin", "claws"], "pose": "hunched stalk, club raised"}
HEAD_TOP = None


def build(seed=1733):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.08)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.0, "pelvis": (0.0, 1.6, Z(9.6)), "pelvis_rot": (18, 0, 8), "chest_rot": (28, 0, 10),
            "head_rot": (-36, 0, -24), "span_mul": 1.08, "head_scale": 0.95, "arm_mul": 1.12, "leg_mul": 0.92,
            "ankle": {-1: (-2.6, -1.6, Z(1.6)), 1: (2.6, 3.6, Z(1.6))},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "knee_pole": {-1: (-0.4, -1.0, 0.0), 1: (0.4, -1.0, 0.0)},
            "hand": {-1: (-4.2, 1.4, Z(19.4)), 1: (3.6, -6.8, Z(9.6))},
            "elbow_pole": {-1: (-1.0, 0.2, -0.6), 1: (0.8, 0.4, -0.6)}}
    J = solve_pose(pose)
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    ops = torso_ops(J, belly=-0.2, chest_mul=1.2)
    ops.append(("add", Ellipsoid(J["chest"] + Rc @ np.array([0, 1.2, 1.8]) * s, np.array([3.2, 2.0, 2.0]) * s, Rc), 0.9))  # hunched back muscle
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.1, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=1.05)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        fc = np.array([an[0], an[1], Z(0.55)]) + tf * 0.8
        ops.append(("add", Cone(an, fc, 0.8, 0.75), 0.3))
        ops.append(("add", Ellipsoid(fc + tf * 0.6, (1.0, 1.7, 0.55), np.stack([np.cross(tf, (0, 0, 1)), tf, np.array([0, 0, 1.0])], 1)), 0.2))  # bare foot
    hb, hd, P = head_ops(J, ears=True, hair=None, jaw=1.15)
    ops += hb
    det += hd
    # club raised in the right fist
    hr = J[("hand", -1)]
    cax = _n(np.array([-0.2, 0.55, 0.8]))
    fb, fd = fist_ops(hr, cax, (-1.0, 0.0, 0.0), s=s * 1.05, rh=config.r_haft(0.45))
    ops += fb
    det += fd
    c0, c1 = hr - cax * 1.6, hr + cax * 7.0
    ops.append(("add", Cone(c0, c1, config.r_haft(0.45), 1.1), 0.1))  # gnarled club, thickening to the head
    ops.append(("add", Ellipsoid(c1 - cax * 0.8, (1.2, 1.2, 1.6), np.stack([_n(np.cross(cax, (1, 0, 0))), np.cross(cax, _n(np.cross(cax, (1, 0, 0)))), cax], 1)), 0.3))
    hops = OpList()
    _hand(hops, J[("wrist", 1)], _n(J[("hand", 1)] - J[("elbow", 1)]), np.array([0, 0.2, -1.0]), s=1.05, spread=26.0, curl=30.0, talon=1.1)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(26.0)), h)
    f.apply_ops(ops)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.45
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    n1 = Noise3(1.1, seed)
    f.d[band] = (f.d[band] + 0.08 * np.abs(n1(Xb, Yb, Zb))).astype(np.float32)  # ridged hide
    for op, q, k in det + hops.ops:
        f.apply(q, op, k)
    for j in range(7):  # bone spikes on the club head
        d = _n(rng.normal(size=3) + cax * 0.3)
        q = c1 - cax * 0.8 + d * 1.1
        f.add(Cone(q, q + d * 1.1, 0.42, rf(0.28)), k=0.05)
    hs, Rh = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    # eyeless face: a smooth heavy brow over the sockets, flared nostrils, wide jaw of jagged teeth
    f.add(E((0, -1.8, 0.2), (1.7, 0.7, 0.75)), k=0.4)  # smooth skin over where the eyes would be
    f.add(E((0, -2.25, -0.55), (0.65, 0.45, 0.45)), k=0.2)  # broad nose
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 0.3, -2.6, -0.7)), 0.2 * hs), k=0.05)  # flared nostrils
    f.add(E((0, -1.5, -1.8), (1.4, 1.0, 0.75)), k=0.3)  # wide jaw
    f.sub(E((0, -2.25, -1.45), (1.0, 0.5, 0.4)), k=0.1)
    for j in range(7):
        x = -0.85 + 0.283 * j
        f.add(Cone(P((x, -2.15, -1.1)), P((x + rng.uniform(-0.1, 0.1), -2.25, -1.55)), rf(0.36), rf(0.28)), k=0.03)
    # scar seams
    for _ in range(4):
        d = _n(rng.normal(size=3))
        tp = f.surface_point(J["chest"], d, t_max=6.0)
        if tp is not None:
            t2 = _n(np.cross(d, rng.normal(size=3)))
            f.add(Cone(tp - t2 * 1.0, tp + t2 * 1.0, 0.3, 0.3), k=0.1)
    # ragged loincloth, cord of teeth
    pel = J["pelvis"]
    upp = Rp @ np.array([0, 0, 1.0])
    f.add(Torus(pel + upp * 0.5, upp, 2.85 * s, rf(0.36)), k=0.15)
    for sgn in (-1, 1):
        d = Rp @ np.array([0, sgn * 1.0, 0])
        top_ = pel + upp * 0.3 + d * 2.4 * s
        f.add(Box(top_ + d * 0.3 - upp * 1.6, np.array([1.2, 0.35, 1.6]), 0.2, np.stack([np.cross(upp, d), d, upp], 1)), k=0.2)
    nk = J["neck"]
    upc = Rc @ np.array([0, 0, 1.0])
    for j in range(9):
        a = math.pi * (0.15 + 0.7 * j / 8)
        d = Rc @ np.array([math.cos(a), -math.sin(a), 0])
        q = nk - upc * 0.9 + d * 1.9 * s
        f.add(Sphere(q, rf(0.3)), k=0.05)
        if j % 2 == 0:
            f.add(Cone(q, q - upc * 0.7 + d * 0.2, rf(0.32), rf(0.28)), k=0.04)  # teeth on the cord
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- cave floor: stalagmite stumps, bones, a gnawed skull
    gops = []
    for (x, y), hh in (((-8.0, -4.4), 3.0), ((7.8, 6.0), 4.2), ((8.6, -4.0), 1.8)):
        q = np.array([x, y, H - 0.2])
        gops.append(("add", Cone(q, q + np.array([0.1, 0, hh]), 1.4, 0.5), 0.3))
    gops += skull_ops(np.array([-6.8, 6.4, Z(0.9)]), yaw=-140.0, pitch=-10.0, scale=0.75)
    for a, b in (((-3.0, -9.0), (1.5, -8.0)), ((4.0, 8.4), (0.4, 9.6))):
        gops += bone_ops(np.array([a[0], a[1], Z(0.35)]), np.array([b[0], b[1], Z(0.35)]), r=0.42, knob=0.7)
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (club excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/grimlock.py",
#  "items": [
#   {"id": "detail:grimlock", "name": "Grimlock", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/grimlock.jpg", "hp": 11, "armor_class": 11, "challenge": 0.25, "stat_block": "Grimlock (SRD 5.1)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["caves", "plane-of-earth", "ruins", "sewer", "shadowfell", "tomb", "underdark"],
#     "features": ["claws", "eyeless", "flared nostrils", "gray skin", "jagged teeth"],
#     "gear": ["loincloth", "tooth necklace"],
#     "pose": ["hunched stalk, club raised"],
#     "race": ["grimlock"],
#     "role": ["brute"],
#     "weapons": ["spiked bone club"]}}
#  ]}
# ///

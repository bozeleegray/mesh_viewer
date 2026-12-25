"""Tengu, Medium, 25 mm base: the crow-headed mountain spirit of Japanese folklore standing on a mossy
mountain rock in a wanderer-monk's robes, a ringed staff planted in one hand and a feather fan raised in
the other, great black-feathered wings half spread behind its shoulders, on tall one-toothed geta clogs.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`). Robe: a crossed-front
jacket (overlapping collar bands), wide sleeves hanging from the forearms, a pleated hakama-like skirt
to the shins, a sash, and a pom-pom collar (the yamabushi's fluffy cords). Head: a crow's head with a
heavy black beak, round eyes, feathered crown and cheek feathers, and a tiny pillbox cap. Wings: each a
bone of three segments carrying rows of primary, secondary and covert feathers (thin flat feathers fanned
along the bone). Hands: a staff (a shaft topped with a loop holding four rings) and a fan of feathers.
Feet: geta clogs (a flat sole on a single tall tooth).

Base (rocky): a mountain outcrop: a ledge of layered rock with moss pads and a twisted pine sapling.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.human import arm_ops, fist_ops, leg_ops, solve_pose, torso_ops
from detailed.magma_mephit import crust_fn

META = {"name": "Tengu", "diam": 25.0, "size": "M", "height": 26.0, "color": (70, 70, 80)}
TAGS = {"category": "monster", "race": "tengu", "creature_type": "fey", "role": "trickster",
        "weapons": ["ringed staff", "feather fan"], "gear": ["robes", "geta", "cap"], "armor": "padded",
        "features": ["crow head", "beak", "feathered wings"], "pose": "standing, fan raised, staff planted"}
HEAD_TOP = None


def _feather(f, root, d, ln, w, t, side_hint, rf):
    d = _n(d)
    side = _n(np.cross(d, side_hint))
    f.add(FlatCone(root, root + d * ln, w, rf(0.22), t, side=side, rr=0.12), k=0.06)


def build(seed=4447):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.104)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    rock = crust_fn(seed, amp=0.18, crack=0.1, cell=1.4)
    T = H + 2.0  # top of the ledge
    Z = lambda z: T + z  # noqa: E731
    pose = {"scale": 0.92, "pelvis": (0.0, 0.8, Z(15.0)), "pelvis_rot": (0, 0, 8), "chest_rot": (-4, 0, 6),
            "head_rot": (8, 0, -16), "span_mul": 1.0, "head_scale": 0.95, "arm_mul": 1.0, "leg_mul": 1.0,
            "ankle": {-1: (-2.0, 1.2, Z(2.6)), 1: (2.2, -0.6, Z(2.6))},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "knee_pole": {-1: (-0.1, -1.0, 0.0), 1: (0.1, -1.0, 0.0)},
            "hand": {-1: (-4.6, -2.0, Z(17.0)), 1: (3.6, -3.6, Z(25.0))},
            "elbow_pole": {-1: (-1.0, 0.4, -0.6), 1: (1.0, 0.2, -0.4)}}
    J = solve_pose(pose)
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    ops = torso_ops(J, belly=0.0, chest_mul=1.05)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.2)
        ops += leg_ops(J, sx, trouser=1.1)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        sole = np.array([an[0], an[1], Z(1.6)]) + tf * 0.6
        ops.append(("add", Cone(an, sole + np.array([0, 0, 0.3]), 0.7, 0.65), 0.2))  # foot
        M = np.stack([np.cross(tf, (0, 0, 1.0)), tf, np.array([0, 0, 1.0])], 1)
        ops.append(("add", Box(sole + np.array([0, 0, 0.1]), np.array([0.85, 1.6, 0.25]), 0.1, M), 0.05))  # geta sole
        ops.append(("add", Box(np.array([sole[0], sole[1], T + 0.8]), np.array([0.7, 0.25, 0.85]), 0.05, M), 0.05))  # single tooth
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 31.0), h)
    f.apply_ops(ops)
    chest, pel = J["chest"], J["pelvis"]
    upc, fwd_c, sdc = Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0]), Rc @ np.array([1.0, 0, 0])
    upp = Rp @ np.array([0, 0, 1.0])
    # robe: crossed collar, sash, hakama skirt with pleats, wide sleeves, pom-poms
    for sg in (-1, 1):
        a = chest + upc * 2.6 * s + sdc * sg * 1.2 * s + fwd_c * 1.2 * s
        b = pel + upp * 1.0 + sdc * (-sg) * 1.4 * s + fwd_c * 2.3 * s
        f.add(Cone(a, b, rf(0.4), rf(0.4)), k=0.12)  # collar bands crossing
    f.add(Torus(pel + upp * 1.0, upp, 2.75 * s, rf(0.5)), k=0.15)  # sash
    for j in range(14):
        a_ = 2 * math.pi * j / 14
        d = Rp @ np.array([math.cos(a_), math.sin(a_), 0])
        top = pel + upp * 0.6 + d * 2.5 * s
        bot = np.array([top[0] + d[0] * 1.8, top[1] + d[1] * 1.8, Z(5.2)])
        f.add(Cone(top, bot, 0.7, 0.85), k=0.45)  # pleated hakama
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        f.add(Cone(el, wr + (wr - el) * 0.05 - upc * 1.6, 1.0, 1.7), k=0.3)  # wide sleeve hanging
        f.sub(Cone(wr - (wr - el) * 0.05, wr + (wr - el) * 0.3, 0.7, 0.9), k=0.05)  # sleeve opening
    for j in range(3):  # pom-pom cords down the chest
        q = chest + fwd_c * 2.4 * s + upc * (1.8 - 1.3 * j) * s
        for sg in (-1, 1):
            f.add(Sphere(q + sdc * sg * 0.9 * s, 0.6), k=0.08)
    # crow head
    C, Rh, hs = J["head"], J["Rh"], J["hs"]
    P = lambda q: C + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    up_h = Rh @ np.array([0, 0, 1.0])
    f.add(Ellipsoid(P((0, 0.3, 0.2)), np.array([1.9, 2.3, 2.0]) * hs, Rh), k=0.3)
    f.add(Cone(P((0, -1.4, -0.1)), P((0, -4.6, -0.6)), 1.0 * hs, 0.22 * hs), k=0.15)  # upper beak
    f.add(Cone(P((0, -4.4, -0.55)), P((0, -4.7, -1.0)), 0.25 * hs, rf(0.2)), k=0.04)  # hooked tip
    f.add(Cone(P((0, -1.3, -0.9)), P((0, -4.0, -0.95)), 0.75 * hs, 0.2 * hs), k=0.1)  # lower beak
    for sx in (-1, 1):
        f.add(Sphere(P((sx * 1.2, -1.2, 0.5)), 0.36 * hs), k=0.04)  # round eyes
        for j in range(4):  # cheek feathers
            q = P((sx * 1.6, -0.2 + 0.6 * j, -0.6))
            _feather(f, q, Rh @ np.array([sx * 0.3, 1.0, -0.4]), 1.4, 0.45, config.fdm_pick(0.62, 0.7), up_h, rf)
    for j in range(5):  # feathered crown sweeping back
        q = P((-0.8 + 0.4 * j, 0.0, 1.8))
        _feather(f, q, Rh @ np.array([(-0.8 + 0.4 * j) * 0.3, 1.0, 0.5]), 2.0, 0.5, config.fdm_pick(0.62, 0.7), Rh @ np.array([1.0, 0, 0]), rf)
    f.add(Cone(P((0, -0.6, 2.0)), P((0, -0.6, 2.8)), 0.75 * hs, 0.7 * hs), k=0.08)  # tiny pillbox cap
    # wings: three-segment bone, rows of feathers
    for sx in (-1, 1):
        root = chest - fwd_c * 1.8 * s + upc * 2.0 * s + sdc * sx * 1.2 * s
        e1 = root + np.array([sx * 3.0, 2.0, 3.0])
        e2 = e1 + np.array([sx * 3.6, 1.2, 1.2])
        tip = e2 + np.array([sx * 2.6, 0.8, -1.6])
        for a, b in ((root, e1), (e1, e2), (e2, tip)):
            f.add(Cone(a, b, 0.55, 0.45), k=0.15)
        hint = np.array([0, 1.0, 0.3])
        for i in range(9):  # primaries along the hand, secondaries along the forearm
            t = i / 8
            q = e1 + (e2 - e1) * min(t * 2, 1) if t < 0.5 else e2 + (tip - e2) * (t * 2 - 1)
            down = _n(np.array([sx * 0.3 * t, 0.5, -1.0]))
            _feather(f, q, down, 3.6 + 2.4 * t, 0.7, config.fdm_pick(0.64, 0.72), hint, rf)
        for i in range(5):  # coverts
            q = root + (e1 - root) * (0.2 + 0.18 * i)
            _feather(f, q, _n(np.array([sx * 0.2, 0.5, -1.0])), 2.4, 0.65, config.fdm_pick(0.64, 0.72), hint, rf)
    # ringed staff (right), feather fan (left)
    hr = J[("hand", -1)]
    for op, q, k in sum(fist_ops(hr, (0, 0, 1.0), (-1.0, 0, 0), s=s, rh=config.r_haft(0.42)), []):
        f.apply(q, op, k)
    foot_ = np.array([hr[0] - 0.4, hr[1] + 0.2, T + 0.1])
    top = hr + np.array([0.0, 0.0, 9.0])
    f.add(Cone(foot_, top, config.r_haft(0.42), config.r_haft(0.42)), k=0.05)
    f.add(Torus(top + np.array([0, 0, 1.0]), (0, 1.0, 0), 1.0, rf(0.3)), k=0.05)  # loop
    for sg in (-1, 1):
        for z in (0.3, 1.2):
            f.add(Torus(top + np.array([sg * 0.9, 0, z]), (1.0, 0, 0), 0.45, rf(0.24)), k=0.03)  # rings
    hl = J[("hand", 1)]
    fax = _n(np.array([0.0, -0.3, 1.0]))
    for op, q, k in sum(fist_ops(hl, fax, (1.0, 0, 0), s=s, rh=0.4), []):
        f.apply(q, op, k)
    for j in range(7):  # feather fan
        a_ = math.radians(-45 + 15 * j)
        d = _n(fax * math.cos(a_) + np.array([1.0, 0, 0]) * math.sin(a_))
        _feather(f, hl + fax * 0.6, d, 3.6, 0.75, config.fdm_pick(0.64, 0.72), np.array([0, 1.0, 0]), rf)
    # the ledge it stands on
    f.add(Displace(Box((0.0, 0.6, H + 1.0), (6.4, 5.2, 1.0), 0.6, rot_matrix(0, 0, 12)), rock, 0.25), k=0.3)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(P((0, 0.3, 2.2))[2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # moss pads and a twisted pine sapling
    gops = []
    for c in ((-6.6, 6.4), (7.4, -5.6), (-8.6, -2.0)):
        gops.append(("add", Displace(Ellipsoid((c[0], c[1], H + 0.2), (1.6, 1.2, 0.5)), rock, 0.1), 0.3))
    pb = np.array([7.6, 5.6, H])
    trunk = [pb, pb + np.array([0.4, -0.2, 2.0]), pb + np.array([-0.3, 0.2, 3.6]), pb + np.array([0.3, 0.0, 5.0])]
    for a, b in zip(trunk[:-1], trunk[1:]):
        gops.append(("add", Cone(a, b, 0.55, 0.42), 0.15))
    for z, r in ((2.4, 1.8), (3.8, 1.4), (5.0, 1.0)):
        gops.append(("add", Ellipsoid(pb + np.array([0, 0, z]), (r, r, 0.55)), 0.2))  # needle tufts
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (cap, wings and staff excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tengu.py",
#  "items": [
#   {"id": "detail:tengu", "name": "Tengu", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/tengu.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["padded"],
#     "creature_type": ["fey"],
#     "environment": ["mountain"],
#     "features": ["beak", "crow head", "feathered wings"],
#     "gear": ["cap", "geta", "robes"],
#     "origin": ["japanese"],
#     "pose": ["standing, fan raised, staff planted"],
#     "race": ["tengu"],
#     "role": ["trickster"],
#     "weapons": ["feather fan", "ringed staff"]}}
#  ]}
# ///

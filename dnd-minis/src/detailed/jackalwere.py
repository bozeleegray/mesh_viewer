"""Jackalwere (hybrid form), Medium, 25 mm base: a lean, jackal-headed shapechanger prowling through
desert ruins, scimitar drawn low and back in the right hand, the clawed left hand reaching out, its long
muzzle lifted to scent the wind and its tall ears pricked.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), slender and long-limbed,
crouched in a forward prowl. Head: a narrow jackal skull, built here: a domed cranium, a long, tapering
muzzle with a black nose pad, a lower jaw parted to show fangs, almond eyes under a sharp brow, and two
tall pointed ears with cupped fronts. A ruff of fur at the throat. Hands: long clawed fingers
(`ghoul._hand`). Feet: digitigrade, padded toes with claws.

Gear: a pleated linen kilt (`Skirt` shell) under a sash belt, a broad beaded collar, and a scimitar
(a curved blade on a wrapped grip with a small guard).

Base (earth): desert sand with a toppled, broken obelisk block carved with glyph bands and a
half-buried urn.

Engraved HP 18 (SRD 5.1 Jackalwere).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, fist_ops, leg_ops, solve_pose, torso_ops
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube

META = {"name": "Jackalwere", "diam": 25.0, "size": "M", "height": 22.0, "color": (170, 136, 92)}
TAGS = {"category": "monster", "race": "jackalwere", "creature_type": "humanoid", "role": "skirmisher",
        "weapons": ["scimitar", "bite"], "gear": ["kilt", "beaded collar", "sash"], "armor": "none",
        "features": ["jackal head", "tall ears", "fangs", "claws", "fur", "shapechanger"], "pose": "prowling, scimitar low"}
HEAD_TOP = None


def build(seed=2917):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.08)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.95, "pelvis": (0.0, 1.2, Z(10.6)), "pelvis_rot": (14, 0, -10), "chest_rot": (24, 0, -16),
            "head_rot": (-20, 0, 14), "span_mul": 1.0, "head_scale": 0.9, "arm_mul": 1.1, "leg_mul": 1.02,
            "ankle": {-1: (-2.2, 4.0, Z(2.0)), 1: (2.4, -2.8, Z(1.6))},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "knee_pole": {-1: (-0.2, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "hand": {-1: (-5.4, 3.0, Z(11.8)), 1: (3.4, -6.4, Z(16.6))},
            "elbow_pole": {-1: (-0.8, 0.6, -0.4), 1: (1.0, 0.2, -0.6)}}
    J = solve_pose(pose)
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    fur = Noise3(1.6, seed)
    ops = torso_ops(J, belly=-0.3, chest_mul=1.0)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.95, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.98)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        ball = np.array([an[0], an[1], Z(0.5)]) + tf * 1.8
        ops.append(("add", Cone(an, ball, 0.7, 0.62), 0.25))  # long digitigrade foot
        for a in (-22, -7, 8, 22):
            d = rot_matrix(0, 0, a) @ tf
            ops.append(("add", Cone(ball, ball + d * 0.9 + np.array([0, 0, -0.1]), 0.36, 0.3), 0.1))  # toes
    # ---- jackal head
    C, Rh, hs = J["head"], J["Rh"], J["hs"]
    P = lambda q: C + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    ops += [("add", E((0, 0.5, 0.2), (1.8, 2.2, 1.9)), 0.0),  # cranium
            ("add", Cone(P((0, -1.0, -0.2)), P((0, -4.6, -0.7)), 1.25 * hs, 0.55 * hs), 0.6),  # muzzle
            ("add", Cone(P((0, -1.0, -1.1)), P((0, -4.0, -1.4)), 0.95 * hs, 0.4 * hs), 0.4),  # lower jaw
            ("add", Cone(P((0, 0.6, -1.4)), J["neck"], 1.4 * hs, 1.9 * s), 0.6)]  # throat
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(30.0)), h)
    f.apply_ops(ops)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.4
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + 0.07 * fur(Xb, Yb, Zb)).astype(np.float32)  # short fur
    f.sub(Ellipsoid(P((0, -3.0, -0.95)), np.array([0.5, 1.7, 0.22]) * hs, Rh), k=0.06)  # parted mouth line
    f.add(E((0, -4.65, -0.5), (0.45, 0.4, 0.35)), k=0.08)  # nose pad
    for sx in (-1, 1):
        f.add(Cone(P((sx * 0.35, -3.6, -0.95)), P((sx * 0.33, -3.65, -1.35)), rf(0.28), rf(0.2)), k=0.03)  # fangs
        f.sub(Ellipsoid(P((sx * 0.75, -1.55, 0.3)), np.array([0.42, 0.3, 0.24]) * hs, Rh), k=0.06)  # eye socket
        f.add(Sphere(P((sx * 0.72, -1.45, 0.28)), 0.26 * hs), k=0.03)  # eye
        f.add(Cone(P((sx * 0.25, -1.9, 0.62)), P((sx * 1.15, -1.3, 0.75)), rf(0.28), rf(0.24)), k=0.1)  # brow
        b0 = P((sx * 0.95, 0.6, 1.5))
        tip = P((sx * 1.5, 1.1, 4.8))
        opening = Rh @ _n(np.array([sx * 0.25, -1.0, 0.1]))
        side = np.cross(opening, tip - b0)
        t = config.fdm_pick(0.7, 1.05)
        f.add(FlatCone(b0, tip, 0.95, rf(0.18), t, side=side, rr=0.3 * t), k=0.25)  # tall ear
        cut = opening * (t * 0.5 + 0.1)
        f.sub(FlatCone(b0 + (tip - b0) * 0.15 + cut, b0 + (tip - b0) * 0.8 + cut, 0.6, 0.12, 0.6, side=side), k=0.12)
    # ruff at the throat
    for j in range(7):
        a = math.radians(-60 + 20 * j)
        q = P((math.sin(a) * 1.5, -0.5 - math.cos(a) * 0.3, -1.8))
        f.add(Cone(q, q + Rh @ np.array([math.sin(a) * 0.3, -0.4, -0.9]), 0.45, rf(0.22)), k=0.12)
    # ---- hands: scimitar fist (right), clawed reaching hand (left)
    hr = J[("hand", -1)]
    gax = _n(np.array([-0.3, 0.85, -0.4]))  # grip axis toward the blade
    fb, fd = fist_ops(hr, gax, (-1.0, 0.0, 0.2), s=s, rh=config.r_haft(0.42))
    for op, q, k in fb + fd:
        f.apply(q, op, k)
    g0 = hr - gax * 1.4
    f.add(Cone(g0, hr + gax * 0.9, config.r_haft(0.42), config.r_haft(0.42)), k=0.05)  # grip
    f.add(Sphere(g0 - gax * 0.2, 0.55), k=0.05)  # pommel
    side_b = _n(np.cross(gax, (0, 0, 1.0)))
    f.add(Box(hr + gax * 1.0, np.array([1.2, 0.3, 0.3]), 0.12, np.stack([side_b, np.cross(gax, side_b), gax], 1)), k=0.05)  # guard
    curve_n = _n(np.cross(side_b, gax))  # the blade curves toward its back edge
    blade = [hr + gax * 1.2 + gax * (7.0 * t) + curve_n * (1.6 * t * t) for t in np.linspace(0, 1, 9)]
    bw = [0.62, 0.66, 0.7, 0.72, 0.72, 0.68, 0.58, 0.42, rf(0.24)]
    for i in range(8):
        dd = _n(blade[i + 1] - blade[i])
        M = np.stack([_n(np.cross(dd, side_b)), side_b, dd], 1)
        L = float(np.linalg.norm(blade[i + 1] - blade[i]))
        f.add(Box((blade[i] + blade[i + 1]) / 2, np.array([(bw[i] + bw[i + 1]) / 2, config.fdm_pick(0.3, 0.32), L / 2 + 0.05]), 0.08, M), k=0.03)
    ho = OpList()
    _hand(ho, J[("wrist", 1)], _n(J[("hand", 1)] - J[("elbow", 1)]), np.array([0, -0.2, -1.0]), s=1.0, spread=24.0, curl=32.0, talon=1.0)
    for op, q, k in ho.ops:
        f.apply(q, op, k)
    # ---- kilt, sash, beaded collar
    pel = J["pelvis"]
    upp = Rp @ np.array([0, 0, 1.0])
    for j in range(16):  # pleated kilt from flat pleat panels
        a = 2 * math.pi * j / 16
        d = Rp @ np.array([math.cos(a), math.sin(a), 0])
        top = pel + upp * 0.4 + d * 2.45 * s
        bot = pel - upp * 3.0 + d * 3.0 * s
        f.add(Cone(top, bot, 0.5, 0.42), k=0.25)
    f.add(Torus(pel + upp * 0.6, upp, 2.55 * s, rf(0.42)), k=0.15)  # sash
    nk = J["neck"]
    upc = Rc @ np.array([0, 0, 1.0])
    for ring in (1.7, 2.2):
        f.add(Torus(nk - upc * (0.6 + (ring - 1.7) * 0.7), upc, ring * s, rf(0.32)), k=0.1)  # beaded collar rows
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(P((0, 0.5, 2.1))[2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- desert ruin: toppled obelisk block with glyph bands, a half-buried urn, sand ripples
    stone = crust_fn(seed + 2, amp=0.12, crack=0.06, cell=1.3)
    gops = []
    ob = np.array([-6.4, -5.0, H + 1.3])
    Mo = rot_matrix(0, 4, 35)
    gops.append(("add", Displace(Box(ob, np.array([3.4, 1.4, 1.4]), 0.2, Mo), stone, 0.2), 0.1))
    for xx in (-2.2, -0.4, 1.4):
        gops.append(("sub", Box(ob + Mo @ np.array([xx, 0, 1.42]), np.array([0.5, 1.0, 0.12]), 0.05, Mo), 0.04))  # glyph cuts
    gops.append(("add", Displace(Box(ob + Mo @ np.array([3.6, 0, 0.0]), np.array([0.6, 1.2, 1.2]), 0.1, Mo @ rot_matrix(0, 25, 0)), stone, 0.25), 0.1))  # broken end
    uc = np.array([6.8, 4.6, H])
    gops.append(("add", Ellipsoid(uc + np.array([0, 0, 0.8]), (1.6, 1.6, 1.8)), 0.1))  # urn body
    gops.append(("add", Cone(uc + np.array([0, 0, 2.3]), uc + np.array([0, 0, 3.0]), 0.8, 0.95), 0.1))  # neck
    gops.append(("sub", Cone(uc + np.array([0, 0, 2.6]), uc + np.array([0, 0, 3.6]), 0.5, 0.6), 0.05))  # mouth
    for j in range(4):
        y = -8.0 + 4.2 * j
        gops.append(("add", Ellipsoid((3.0, y, H - 0.1), (6.0, 0.6, 0.3), rot_matrix(0, 0, 15)), 0.3))  # sand ripples
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the skull above the base top (ears excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/jackalwere.py",
#  "items": [
#   {"id": "detail:jackalwere", "name": "Jackalwere", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/jackalwere.jpg", "hp": 18, "armor_class": 12, "challenge": 0.5, "stat_block": "Jackalwere (Monster Manual 2014)", "engraved": "HP 18",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["desert", "ruins"],
#     "features": ["claws", "fangs", "fur", "jackal head", "shapechanger", "tall ears"],
#     "gear": ["beaded collar", "kilt", "sash"],
#     "immunity": ["bludgeoning", "piercing", "slashing"],
#     "pose": ["prowling, scimitar low"],
#     "race": ["jackalwere"],
#     "role": ["skirmisher"],
#     "weapons": ["bite", "scimitar"]}}
#  ]}
# ///

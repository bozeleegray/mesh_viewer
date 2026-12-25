"""Bone Golem, Large, 50 mm base: a hulking construct lashed together from the bones of many dead,
lurching forward across a crypt floor, one huge fist raised to smash and the other clawed hand reaching,
its horned skull head lowered and its shoulders heaped with skulls.

Skeleton laid out on the human kit's joints (`human.solve_pose` at scale 1.7) but built entirely from
bones (`parts.bone_ops`, `rib_ops`, `skull_ops`): each limb segment is a bundle of three long bones lashed
with cord wraps, with a skull for each kneecap; a broad pelvic girdle with flared iliac wings; a spine of
stacked vertebrae with spinous processes; a deep barrel rib cage of arcs round a sternum; heaps of
skulls on both shoulders; big bony claws (`ghoul._hand`) and a fist of knuckle bones. Head: a heavy
skull with a jutting jaw and two thick horns curving forward.

Base (flagstone): a crypt floor with a broken sarcophagus lid and scattered bones and skulls.

Generic construct (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import solve_pose
from detailed.parts import bone_ops, rib_ops, skull_ops
from detailed.undead import Tube

META = {"name": "Bone Golem", "diam": 50.0, "size": "L", "height": 42.0, "color": (196, 186, 160)}
TAGS = {"category": "monster", "race": "bone golem", "creature_type": "construct", "role": "brute",
        "weapons": ["fists", "claws"], "gear": [], "armor": "none",
        "features": ["bones", "skulls", "horns", "rib cage"], "pose": "lurching, fist raised"}
HEAD_TOP = None


def _bundle(ops, a, b, r, rng, n=3, spread=0.55):
    """Bundle of n long bones from a to b, lashed with two cord wraps."""
    d = _n(b - a)
    u = _n(np.cross(d, (0, 0, 1.0)) if abs(d[2]) < 0.9 else np.cross(d, (1.0, 0, 0)))
    v = np.cross(d, u)
    for i in range(n):
        ang = 2 * math.pi * i / n + rng.uniform(-0.3, 0.3)
        o = (u * math.cos(ang) + v * math.sin(ang)) * spread
        ops += bone_ops(a + o - d * 0.3, b + o * 0.8 + d * 0.3, r=r, knob=r * 1.7)
    for t in (0.3, 0.7):
        ops.append(("add", Torus(a + (b - a) * t, d, spread + r * 0.9, 0.32), 0.05))


def build(seed=6661):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.12)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    S = 1.7
    pose = {"scale": S, "pelvis": (0.0, 2.0, Z(21.0)), "pelvis_rot": (8, 0, -8), "chest_rot": (20, 0, -12),
            "head_rot": (16, 0, 10), "span_mul": 1.15, "head_scale": 0.9, "arm_mul": 1.1, "leg_mul": 0.95,
            "ankle": {-1: (-5.0, 6.0, Z(3.0)), 1: (5.0, -4.0, Z(3.0))},
            "toe": {-1: (-0.1, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "knee_pole": {-1: (-0.2, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "hand": {-1: (-10.0, -2.0, Z(40.0)), 1: (10.0, -11.0, Z(22.0))},
            "elbow_pole": {-1: (-1.0, 0.4, -0.4), 1: (1.0, 0.3, -0.6)}}
    J = solve_pose(pose)
    Rc, Rp = J["Rc"], J["Rp"]
    up_c, fwd_c, sd_c = Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0]), Rc @ np.array([1.0, 0, 0])
    ops = []
    # legs and feet
    for sx in (-1, 1):
        hp, kn, an = J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)]
        _bundle(ops, hp, kn, 0.9, rng, spread=0.9)
        _bundle(ops, kn, an, 0.8, rng, spread=0.8)
        ops += skull_ops(kn + np.array([0, -1.6, 0.2]), yaw=sx * 10.0, pitch=-15.0, scale=0.75)  # kneecap skull
        tf = J[("toe", sx)]
        ft = np.array([an[0], an[1], Z(0.8)])
        for a in (-25, -8, 9, 26):
            d = rot_matrix(0, 0, a) @ tf
            ops += bone_ops(ft, ft + d * 4.0 + np.array([0, 0, -0.2]), r=0.55, knob=0.9)  # toe bones
        ops.append(("add", Ellipsoid(ft + np.array([0, 0.6, 0.6]), (1.8, 2.0, 1.2)), 0.6))  # heel
    # pelvis
    pel = J["pelvis"]
    ops.append(("add", Ellipsoid(pel, np.array([3.8, 2.6, 1.8]) * S * 0.75, Rp), 0.0))
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(pel + Rp @ np.array([sx * 2.8, 0.4, 1.6]), (2.0, 1.0, 2.2), Rp @ rot_matrix(0, sx * 25, 0)), 0.6))  # iliac wings
    # spine
    nk = J["neck"]
    sp = [pel + (nk - pel) * t - fwd_c * 1.8 * math.sin(math.pi * t) for t in np.linspace(0, 1, 11)]
    for i, q in enumerate(sp):
        ops.append(("add", Sphere(q, 1.05), 0.4))
        ops.append(("add", Cone(q, q - fwd_c * 1.9 - up_c * 0.6, 0.6, rf(0.34)), 0.2))  # spinous process
    # rib cage
    chest = J["chest"]
    for i in range(6):
        z = 2.4 - 1.0 * i
        c = chest + up_c * z
        for sx in (-1, 1):
            Rr = np.stack([sd_c * sx, fwd_c, up_c], 1) @ rot_matrix(0, 0, 0)
            ops += rib_ops(c + fwd_c * 0.9, Rr, 2.9 - 0.18 * abs(i - 2), -1.57, 1.45, r=0.55, n=9)
    ops.append(("add", Cone(chest + fwd_c * 3.6 + up_c * 2.6, chest + fwd_c * 3.4 - up_c * 2.6, 0.75, 0.6), 0.3))  # sternum
    ops.append(("add", Cone(nk, sp[-2], 1.2, 1.2), 0.3))
    # collarbones, shoulder blades, neck bundle
    top = sp[-2]
    for sx in (-1, 1):
        sh = J[("sh", sx)]
        ops += bone_ops(chest + fwd_c * 3.2 + up_c * 2.6, sh, r=0.75, knob=1.2)  # collarbone
        ops += bone_ops(top, sh, r=0.75, knob=1.2)
        ops.append(("add", Ellipsoid((top + sh) / 2 - fwd_c * 0.6, (2.0, 0.7, 2.4), Rc), 0.5))  # shoulder blade
    _bundle(ops, nk - up_c * 1.0, J["head"] - (J["head"] - nk) * 0.25, 0.7, rng, spread=0.6)
    # arms
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        _bundle(ops, sh, el, 0.85, rng, spread=0.85)
        _bundle(ops, el, wr, 0.75, rng, spread=0.75)
        ops.append(("add", Sphere(el, 1.4), 0.4))
        for j in range(3):  # skull heap on the shoulder
            q = sh + up_c * (1.0 + 1.4 * (j == 2)) + sd_c * sx * (0.6 + 1.4 * (j == 1)) + fwd_c * (0.8 * (j == 0) - 0.6)
            ops += skull_ops(q, yaw=sx * (30 + 40 * j), pitch=rng.uniform(-20, 20), scale=0.8)
    f = field_from_ops(ops, h, pad=4.0)
    # hands: raised fist of knuckle bones (right), reaching claw (left)
    wr = J[("wrist", -1)]
    hr = J[("hand", -1)]
    fd = _n(hr - J[("elbow", -1)])
    f.add(Ellipsoid(hr, (2.0, 1.8, 2.2), rot_matrix(0, 0, 0)), k=0.5)
    for j in range(4):
        q = hr + fd * 1.6 + sd_c * (j - 1.5) * 0.95 - fwd_c * 0.8
        f.add(Sphere(q, 0.85), k=0.2)  # knuckles
    ho = OpList()
    _hand(ho, J[("wrist", 1)], _n(J[("hand", 1)] - J[("elbow", 1)]), np.array([0, 0.2, -1.0]), s=2.2, spread=24.0, curl=34.0, talon=1.4)
    for op, q, k in ho.ops:
        f.apply(q, op, k)
    # head: a heavy horned skull
    hc = J["head"]
    for op, q, k in skull_ops(hc, yaw=-12.0, pitch=-16.0, scale=1.1, jaw=True):
        f.apply(q, op, k)
    for sx in (-1, 1):
        Q = [hc + np.array([sx * 1.8, 0.4, 1.4]), hc + np.array([sx * 3.6, 0.0, 2.4]), hc + np.array([sx * 4.6, -1.6, 3.0]),
             hc + np.array([sx * 4.4, -3.4, 3.8])]
        f.add(Tube(Q, [1.0, 0.8, 0.55, rf(0.3)]), k=0.25)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(hc[2] + 2.3 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # crypt floor: a broken sarcophagus lid, bones and skulls
    gops = []
    lc = np.array([-13.0, -10.0, H + 0.9])
    Ml = rot_matrix(0, 3, 30)
    gops.append(("add", Box(lc, np.array([5.0, 2.6, 0.9]), 0.3, Ml), 0.1))
    gops.append(("sub", Box(lc + Ml @ np.array([4.6, 1.4, 0]), np.array([2.0, 1.4, 1.2]), 0.0, Ml @ rot_matrix(0, 0, 40)), 0.05))  # broken corner
    gops.append(("add", Box(lc + Ml @ np.array([0, 0, 0.95]), np.array([3.8, 1.6, 0.1]), 0.05, Ml), 0.05))  # carved panel
    for a, b in (((10.0, 12.0), (15.0, 9.0)), ((-16.0, 6.0), (-12.0, 10.0)), ((6.0, 16.0), (2.0, 19.0))):
        gops += bone_ops(np.array([a[0], a[1], H + 0.6]), np.array([b[0], b[1], H + 0.6]), r=0.6, knob=1.0)
    for c, yaw in (((15.0, -4.0), 50.0), ((-6.0, 17.0), -150.0)):
        gops += skull_ops(np.array([c[0], c[1], H + 1.6]), yaw=yaw, pitch=-10.0, scale=0.9)
    ground = field_from_ops(gops, config.vox(0.11), pad=0.8)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the skull above the base top (horns and the raised fist excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bone_golem.py",
#  "items": [
#   {"id": "detail:bone_golem", "name": "Bone Golem", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 42.0, "preview": "dnd-minis/previews/detail/bone_golem.jpg", "hp_note": "Construct", "engraved": "Construct",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "environment": ["tomb"],
#     "features": ["bones", "horns", "rib cage", "skulls"],
#     "pose": ["lurching, fist raised"],
#     "race": ["bone golem"],
#     "role": ["brute"],
#     "weapons": ["claws", "fists"]}}
#  ]}
# ///

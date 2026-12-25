"""Skeleton Mage, Medium, 25 mm base: a long-dead sorcerer's skeleton in rotting, tattered robes,
standing in a ring of ritual candles, a bone staff topped with a horned skull raised in one hand and the
other bony hand held over an open grimoire that floats on a wisp of necrotic fire.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`) hidden under the robe.
Robe: a hooded mantle over the shoulders, a long robe of hanging folds with a torn hem and holes, wide
sleeves falling back from the forearms. Bones where the cloth is gone: a skull face in the hood
(`parts.skull_ops`) with eye lights, the jaw dropped; a bony rib-cage window in the torn chest; bone
forearms (radius and ulna) and skeletal hands (finger bones). Staff: a bone shaft (`parts.bone_ops`
joints) topped with a small horned skull. Grimoire: an open book floating over a lick of fire.

Base (flagstone): a ritual circle cut in the floor with five candle stubs and a skull.

Generic undead spellcaster (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import solve_pose, torso_ops
from detailed.imp import _flame_ops
from detailed.parts import bone_ops, rib_ops, skull_ops
from detailed.undead import Tube

META = {"name": "Skeleton Mage", "diam": 25.0, "size": "M", "height": 27.0, "color": (128, 118, 104)}
TAGS = {"category": "monster", "race": "skeleton", "creature_type": "undead", "role": "caster",
        "weapons": ["bone staff", "necrotic fire"], "gear": ["robes", "grimoire", "candles"], "armor": "none",
        "features": ["skull", "bones", "eye lights", "tattered robes"], "pose": "casting, staff raised"}
HEAD_TOP = None


def _bone_hand(f, wrist, fwd, palm_n, rf, spread=18.0, curl=30.0, s=1.0):
    """Skeletal hand: metacarpals and two-phalanx fingers, and a thumb."""
    fwd, palm_n = _n(fwd), _n(palm_n)
    side = _n(np.cross(palm_n, fwd))
    for i, a in enumerate((-1.5, -0.5, 0.5, 1.5)):
        d = _n(fwd + side * math.tan(math.radians(a * spread / 1.5)) * 0.4)
        k0 = wrist + side * a * 0.28 * s + d * 0.9 * s
        f.add(Cone(wrist + side * a * 0.18 * s, k0, rf(0.26), rf(0.24)), k=0.04)
        c = math.radians(curl)
        d2 = _n(d * math.cos(c) - palm_n * math.sin(c))
        k1 = k0 + d2 * 0.7 * s
        f.add(Cone(k0, k1, rf(0.24), rf(0.22)), k=0.03)
        d3 = _n(d2 * math.cos(c) - palm_n * math.sin(c))
        f.add(Cone(k1, k1 + d3 * 0.55 * s, rf(0.22), rf(0.2)), k=0.03)
    th = wrist - side * 0.45 * s
    f.add(Cone(th, th + _n(fwd - side) * 0.9 * s, rf(0.25), rf(0.22)), k=0.04)


def build(seed=3033):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.087)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.95, "pelvis": (0.0, 1.0, Z(14.4)), "pelvis_rot": (0, 0, -8), "chest_rot": (4, 0, -10),
            "head_rot": (14, 0, 12), "span_mul": 0.95, "head_scale": 0.95, "arm_mul": 1.0, "leg_mul": 1.0,
            "ankle": {-1: (-1.8, 1.6, Z(1.4)), 1: (1.8, -0.8, Z(1.4))},
            "hand": {-1: (-4.4, -1.4, Z(25.0)), 1: (3.6, -4.8, Z(17.4))},
            "elbow_pole": {-1: (-1.0, 0.4, -0.4), 1: (1.0, 0.3, -0.7)}}
    J = solve_pose(pose)
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    ops = torso_ops(J, belly=-0.4, chest_mul=0.95)
    chest, pel, nk = J["chest"], J["pelvis"], J["neck"]
    upc, fwd_c, sdc = Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0]), Rc @ np.array([1.0, 0, 0])
    # robe skirt: hanging folds from the waist to a torn hem
    for j in range(16):
        a = 2 * math.pi * j / 16
        d = np.array([math.cos(a), math.sin(a), 0])
        top = pel + d * 2.4 * s + np.array([0, 0, 1.0])
        bot = np.array([d[0] * 4.0, 0.6 + d[1] * 3.8, Z(0.6 + rng.uniform(0, 1.6))])
        ops.append(("add", Cone(top, bot, 0.8, 0.95), 0.6))
    # upper arms in sleeves
    for sx in (-1, 1):
        sh, el = J[("sh", sx)], J[("elbow", sx)]
        ops.append(("add", Cone(sh, el, 1.15 * s, 1.0 * s), 0.4))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(32.0)), h)
    f.apply_ops(ops)
    cloth = Noise3(0.9, seed)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.4
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + 0.06 * cloth(Xb, Yb, Zb)).astype(np.float32)
    for _ in range(5):  # holes torn in the skirt
        a = rng.uniform(0, 2 * math.pi)
        q = np.array([math.cos(a) * 3.4, 0.6 + math.sin(a) * 3.2, Z(rng.uniform(2.5, 7.0))])
        f.sub(Sphere(q, rng.uniform(0.45, 0.6)), k=0.15)
    # torn chest: a window onto the ribs
    win = chest + fwd_c * 2.2 * s + upc * 0.2
    f.sub(Ellipsoid(win, np.array([1.6, 1.4, 1.9]), np.stack([sdc, fwd_c, upc], 1)), k=0.2)
    for i in range(4):
        c = chest + upc * (1.4 - 0.8 * i)
        for sx in (-1, 1):
            Rr = np.stack([sdc * sx, fwd_c, upc], 1)
            for op, q, k in rib_ops(c, Rr, 1.9, -0.2, 1.45, r=0.34, n=6):
                f.apply(q, op, k)
    f.add(Cone(chest + fwd_c * 1.8 + upc * 1.8, chest + fwd_c * 1.7 - upc * 1.4, rf(0.34), rf(0.3)), k=0.06)  # sternum
    # hood and mantle
    f.add(Ellipsoid(nk + upc * 0.2 - fwd_c * 0.4, np.array([3.6, 2.8, 1.4]) * s, Rc), k=0.4)  # mantle
    C, Rh, hs = J["head"], J["Rh"], J["hs"]
    up_h, fwd_h = Rh @ np.array([0, 0, 1.0]), Rh @ np.array([0, -1.0, 0])
    f.add(Ellipsoid(C + up_h * 0.4 - fwd_h * 0.3, np.array([2.5, 2.7, 2.6]) * hs, Rh), k=0.3)  # hood
    f.sub(Ellipsoid(C + fwd_h * 2.5, np.array([1.6, 1.4, 1.8]) * hs, Rh), k=0.2)  # hood opening
    yaw = math.degrees(math.atan2(fwd_h[0], -fwd_h[1]))
    for op, q, k in skull_ops(C + fwd_h * 0.3 - up_h * 0.2, yaw=yaw, pitch=-8.0, scale=0.82 * hs, jaw=True):
        f.apply(q, op, k)
    for sx in (-1, 1):
        f.add(Sphere(C + fwd_h * 1.75 + Rh @ np.array([sx * 0.6, 0, -0.45]) * hs, 0.32), k=0.03)  # eye lights
    # bone forearms and hands
    for sx in (-1, 1):
        el, wr, hd = J[("elbow", sx)], J[("wrist", sx)], J[("hand", sx)]
        f.add(Cone(el, el + (wr - el) * 0.35, 1.0 * s, 1.35 * s), k=0.2)  # sleeve falling back
        for o in (-0.22, 0.22):
            side = _n(np.cross(wr - el, (0, 0, 1.0))) * o
            for op, q, k in bone_ops(el + side, wr + side, r=0.25, knob=0.4):
                f.apply(q, op, k)
    # staff raised (right): bone shaft with knuckle joints, horned skull on top
    hr, wr_r = J[("hand", -1)], J[("wrist", -1)]
    sax = np.array([0, 0, 1.0])
    s0, s1 = np.array([hr[0], hr[1], Z(0.4)]), hr + sax * 4.4
    f.add(Cone(s0, s1, config.r_haft(0.45), config.r_haft(0.45)), k=0.05)
    for z in (0.25, 0.5, 0.75):
        f.add(Sphere(s0 + (s1 - s0) * z, 0.62), k=0.1)  # knuckle joints
    _bone_hand(f, wr_r, _n(hr - wr_r) + np.array([0.5, 0, 0]), np.array([0, -1.0, 0]), rf, curl=70.0)
    for op, q, k in skull_ops(s1 + sax * 0.9, yaw=0.0, pitch=0.0, scale=0.45):
        f.apply(q, op, k)
    for sx in (-1, 1):
        f.add(Tube([s1 + np.array([sx * 0.6, 0.2, 1.4]), s1 + np.array([sx * 1.5, 0.4, 2.2]), s1 + np.array([sx * 1.3, 0.0, 3.2])], [0.42, 0.36, rf(0.28)]), k=0.04)
    # grimoire on necrotic fire (left)
    hl, wr_l = J[("hand", 1)], J[("wrist", 1)]
    _bone_hand(f, wr_l, _n(hl - wr_l), np.array([0, 0, -1.0]), rf, spread=26.0, curl=20.0)
    bk = hl + np.array([0.2, -0.6, -2.2])
    Mb = rot_matrix(-20, 0, 0)
    for sg in (-1, 1):
        f.add(Box(bk + Mb @ np.array([sg * 1.0, 0, 0.0 + abs(sg) * 0.1]), np.array([1.0, 1.3, 0.3]), 0.08, Mb @ rot_matrix(0, sg * -12, 0)), k=0.05)  # boards
        f.add(Box(bk + Mb @ np.array([sg * 0.95, 0, 0.45]), np.array([0.85, 1.15, 0.28]), 0.08, Mb @ rot_matrix(0, sg * -10, 0)), k=0.05)  # pages
    f.apply_ops(_flame_ops(bk - np.array([0, 0, 2.0]), 0.9, rng, Noise3(0.4, seed + 4)))
    f.add(Cone(bk - np.array([0, 0, 0.6]), bk - np.array([0, 0, 1.3]), 0.45, 0.55), k=0.2)  # fire to book link
    f.add(Tube([hl - np.array([0, 0.2, 0.3]), (hl + bk) / 2 + np.array([0.4, 0, 0]), bk + np.array([0, 0, 0.3])], [0.35, 0.42, 0.4]), k=0.15)  # necrotic wisp from the palm
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float((C + up_h * 2.8 * hs)[2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # ritual circle, candles, a skull
    gops = [("sub", Torus(np.array([0, 0.6, H + 0.05]), (0, 0, 1.0), 9.2, 0.25), 0.02)]
    for j in range(5):
        a = 2 * math.pi * j / 5 + math.pi / 2
        c = np.array([math.cos(a) * 9.2, 0.6 + math.sin(a) * 9.2, H])
        gops.append(("add", Cone(c, c + np.array([0, 0, 1.4 + 0.4 * (j % 2)]), 0.6, 0.55), 0.05))  # candle
        gops.append(("add", Ellipsoid(c + np.array([0, 0, 0.1]), (0.95, 0.95, 0.2)), 0.05))  # wax pool
        gops.append(("add", Cone(c + np.array([0, 0, 1.4 + 0.4 * (j % 2)]), c + np.array([0, 0, 2.1 + 0.4 * (j % 2)]), rf(0.22), rf(0.2)), 0.02))  # wick
    gops += skull_ops(np.array([-6.0, -6.4, H + 1.0]), yaw=-40.0, pitch=-10.0, scale=0.6)
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the hood above the base top (staff excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/skeleton_mage.py",
#  "items": [
#   {"id": "detail:skeleton_mage", "name": "Skeleton Mage", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.0, "preview": "dnd-minis/previews/detail/skeleton_mage.jpg", "hp_note": "Undead caster", "engraved": "Undead caster",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["ruins", "shadowfell", "temple", "tomb", "urban"],
#     "features": ["bones", "eye lights", "skull", "tattered robes"],
#     "gear": ["candles", "grimoire", "robes"],
#     "pose": ["casting, staff raised"],
#     "race": ["skeleton"],
#     "role": ["caster"],
#     "weapons": ["bone staff", "necrotic fire"]}}
#  ]}
# ///

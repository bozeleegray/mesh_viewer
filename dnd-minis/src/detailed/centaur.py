"""Centaur, Large, 50 mm base: a wild-haired centaur warrior pausing mid-stride on a grassy rise, his
human torso twisted toward the front and a longbow fully drawn, the arrow nocked and the string at his
cheek. A quiver of arrows is slung across his back.

Horse body on the Horse kit (`horse.horse_ops`, no neck or head), with the right foreleg raised
mid-stride. Human torso on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`): the
waist grows out of the horse's chest, which is merged with a broad transition. The torso is bare and
muscled under a leather baldric, with a mane of hair falling down the back and a short beard. Bow:
`folk.bow_ops`, drawn to the right cheek, with the arrow along the line. The hands are
`human.fist_ops`.

Base (earth): a grassy rise with tufts, a fallen arrow and stones.

Engraved HP 45 (SRD 5.1 Centaur).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import bow_ops
from detailed.horse import horse_ops
from detailed.human import arm_ops, fist_ops, head_ops, solve_pose, torso_ops

META = {"name": "Centaur", "diam": 50.0, "size": "L", "height": 36.0, "color": (150, 112, 80)}
TAGS = {"category": "monster", "race": "centaur", "creature_type": "monstrosity", "role": "archer",
        "weapons": ["longbow", "hooves"], "gear": ["quiver", "baldric"], "armor": "none",
        "features": ["horse body", "human torso", "beard", "long hair"], "pose": "drawing a longbow mid-stride"}
HEAD_TOP = None


def build(seed=1517):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.112)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    s = 1.15
    y0 = 3.0
    ops, info = horse_ops(H, raise_fore=-1, s=s, y0=y0, neck=False)
    # ---- human torso grown from the horse's chest
    hs = 1.35
    pel = np.array([0.0, y0 - 8.6 * s, H + 19.0 * s])
    hand_bow = np.array([-0.6, pel[1] - 9.6, pel[2] + 12.8])  # left hand pushes the bow forward
    hand_draw = np.array([-1.5, pel[1] + 0.6, pel[2] + 13.8])  # right hand at the cheek
    pose = {"scale": hs, "pelvis": tuple(pel), "pelvis_rot": (-6, 0, 0), "chest_rot": (-6, 0, -28),
            "head_rot": (-4, 0, 22), "head_scale": 1.1,
            "ankle": {-1: tuple(pel + np.array([-2, 0, -8])), 1: tuple(pel + np.array([2, 0, -8]))},
            "hand": {1: tuple(hand_bow), -1: tuple(hand_draw)},
            "elbow_pole": {1: (0.6, 0.0, -0.8), -1: (-0.6, 1.0, 0.1)}}
    # x > 0 is its left: the bow arm is the left (+1), the drawing arm the right (-1)
    pose["hand"] = {1: tuple(hand_bow + np.array([1.2, 0, 0])), -1: tuple(hand_draw)}
    J = solve_pose(pose)
    tops = torso_ops(J, belly=0.0, chest_mul=1.1)
    ops += tops
    ops.append(("add", Ellipsoid(pel + np.array([0, 0.6, -2.0]), np.array([3.6, 3.4, 3.4]) * s), 1.6))  # waist into the withers
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.0, bare_forearm=True)
    hb, hd, P = head_ops(J, ears=True, hair="short")
    ops += hb
    det = list(hd)
    # long mane of hair down the back, and a short beard
    Rh = J["Rh"]
    det.append(("add", Ellipsoid(P((0, 0.45, 0.55)), np.array([2.1, 2.3, 2.1]) * J["hs"], Rh), 0.3))  # hair over the crown
    for j in range(5):
        a = P(((j - 2) * 0.7, 1.9, 0.2))
        b = a + Rc_up(J) * -3.4 * hs + J["Rc"] @ np.array([(j - 2) * 0.25, 1.0, 0]) * hs
        det.append(("add", Cone(a, b, 0.75 * hs, rf(0.4)), 0.4))  # locks falling down the back
    det.append(("add", Ellipsoid(P((0, -1.9, -1.6)), np.array([0.95, 0.6, 0.8]) * J["hs"], Rh), 0.3))  # beard
    # fists
    bow_axis = _n(np.array([0.15, -0.1, 1.0]))
    fb, fd = fist_ops(J[("hand", 1)], bow_axis, np.array([1.0, 0.2, 0.0]), s=hs, rh=0.5)
    ops += fb
    det += fd
    fb, fd = fist_ops(J[("hand", -1)], _n(np.array([0.0, 0.0, 1.0])), np.array([-1.0, 0.4, 0.2]), s=hs, rh=0.25)
    ops += fb
    det += fd
    # baldric across the chest
    c0 = J[("sh", 1)] + np.array([0, 0, 0.3])
    c1 = J["pelvis"] + J["Rp"] @ np.array([-2.8, 0, 1.6]) * hs
    ops.append(("add", Cone(c0 + np.array([0, -0.8, 0]), c1 + np.array([0, -1.4, 0]), 0.45, 0.45), 0.3))
    # quiver on the back with arrow fletchings
    qb = J["chest"] + J["Rc"] @ (np.array([0.8, 2.5, -1.6]) * hs)
    qa = _n(J["Rc"] @ np.array([-0.4, 0.15, 1.0]))
    ops.append(("add", Cone(qb - qa * 2.4, qb + qa * 2.0, 1.0, 1.15), 0.3))
    for j in range(4):
        o = qb + qa * 2.2 + J["Rc"] @ np.array([(j - 1.5) * 0.45, 0, 0])
        det.append(("add", Cone(o, o + qa * 1.1, rf(0.34), rf(0.32)), 0.1))
    # bow, drawn
    bops, (tt, bt, sm) = bow_ops(J[("hand", 1)], bow_axis, J[("hand", -1)] - J[("hand", 1)], 16.0, s=1.0,
                                 string_to=J[("hand", -1)])
    ops += bops
    ar0 = J[("hand", -1)]
    ad = _n(J[("hand", 1)] - ar0)
    ops.append(("add", Cone(ar0, J[("hand", 1)] + ad * 2.5, rf(0.3), rf(0.3)), 0.05))  # arrow
    ops.append(("add", Cone(J[("hand", 1)] + ad * 2.5, J[("hand", 1)] + ad * 3.4, 0.4, rf(0.18)), 0.05))  # arrowhead
    f = field_from_ops(ops, h, pad=5.0)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    n1 = Noise3(0.6, seed)
    f.d[band] = (f.d[band] + 0.03 * n1(Xb, Yb, Zb)).astype(np.float32)
    for op, p, k in det:
        f.apply(p, op, k)
    # horse tail: a long flowing switch
    tr = info["tail_root"]
    ctrl = [tr, tr + np.array([0, 2.4, 0.4]) * s, tr + np.array([0.6, 3.4, -3.0]) * s, tr + np.array([1.0, 3.2, -8.0]) * s]
    tp = [((1 - t) ** 3 * ctrl[0] + 3 * (1 - t) ** 2 * t * ctrl[1] + 3 * (1 - t) * t * t * ctrl[2] + t ** 3 * ctrl[3])
          for t in np.linspace(0, 1, 10)]
    for i in range(9):
        f.add(Cone(tp[i], tp[i + 1], (0.75 - 0.03 * i) * s, (0.75 - 0.03 * (i + 1)) * s), k=0.3)
    for j in range(7):
        a = (j - 3) * 0.35
        f.add(Cone(tp[3] + np.array([a * 0.5, 0, 0]), tp[9] + np.array([a * 1.8, 0.5 * abs(a) - 0.3, rng.uniform(-0.8, 0.6)]),
                   0.48, rf(0.36)), k=0.2)  # hair strands
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- grassy rise: tufts, stones, a fallen arrow
    gops = [("add", Ellipsoid((2.0, 4.0, H - 0.6), (16.0, 13.0, 1.6)), 0.8)]
    for _ in range(14):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(6.0, 21.0)
        c = np.array([r * math.cos(a), r * math.sin(a), H + 0.2])
        for k_ in range(4):
            d = _n(np.array([rng.normal() * 0.4, rng.normal() * 0.4, 1.0]))
            gops.append(("add", Cone(c, c + d * rng.uniform(1.4, 2.4), 0.36, rf(0.3)), 0.1))
    for c, r in (((-16.0, -8.0), 1.4), ((14.0, 12.0), 1.1), ((-10.0, 16.0), 1.0)):
        gops.append(("add", Ellipsoid((c[0], c[1], H + 0.3), (r * 1.3, r, r * 0.8)), 0.2))
    a0 = np.array([10.0, -14.0, H + 0.5])
    gops.append(("add", Cone(a0, a0 + np.array([-6.0, -2.0, 0.0]), 0.36, 0.36), 0.1))  # fallen arrow
    gops.append(("add", Cone(a0 + np.array([-6.0, -2.0, 0.0]), a0 + np.array([-7.0, -2.33, 0.0]), 0.5, rf(0.2)), 0.05))
    ground = field_from_ops(gops, config.vox(0.112), pad=0.8)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def Rc_up(J):
    return J["Rc"] @ np.array([0, 0, 1.0])


def measure_height(m):
    """Top of the head above the base top (bow excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/centaur.py",
#  "items": [
#   {"id": "detail:centaur", "name": "Centaur", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/centaur.jpg", "hp": 45, "armor_class": 12, "challenge": 2.0, "stat_block": "Centaur (SRD 5.1)", "engraved": "HP 45",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["feywild", "forest", "grassland"],
#     "features": ["beard", "horse body", "human torso", "long hair"],
#     "gear": ["baldric", "quiver"],
#     "origin": ["greek"],
#     "pose": ["drawing a longbow mid-stride"],
#     "race": ["centaur"],
#     "role": ["archer"],
#     "weapons": ["hooves", "longbow"]}}
#  ]}
# ///

"""Deep Gnome (Svirfneblin), Small, 25 mm base: a wiry, bald gnome of the deep earth creeping across a
crystal-studded cavern floor, a war pick held low and ready in the right hand and a glittering raw
crystal cradled in the left, its big ears pricked and its great nose lifted as it sniffs the air.

Body on the human kit with the Dwarf proportions (`dwarf.DWARF`), built small (scale 0.82), wiry, leaning
into a sneaking crouch. Head: bald, with the dwarven face (`dwarf.dwarf_face_ops`), an extra-large hooked
nose, large pointed ears and a short chin beard. Clothing: a leather jerkin to the hips with a wide belt
(`dwarf.wide_belt`), and wrapped soft boots. War pick: a long haft with a curved spike and a hammer back.
Crystal: a cluster of faceted prisms.

Base (rocky): a cavern floor sprouting clusters of crystal prisms, with loose gems and pebbles.

Engraved HP 16 (SRD 5.1 Gnome, Deep (Svirfneblin)).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.canine import _n
from detailed.dwarf import DWARF, dwarf_face_ops, wide_belt
from detailed.magma_mephit import crust_fn
from detailed.folk import Torus
from detailed.human import arm_ops, fist_ops, leg_ops, solve_pose, torso_ops

META = {"name": "Deep Gnome", "diam": 25.0, "size": "S", "height": 16.0, "color": (128, 124, 118)}
TAGS = {"category": "monster", "race": "deep gnome", "creature_type": "humanoid", "role": "scout",
        "weapons": ["war pick"], "gear": ["crystal", "belt"], "armor": "leather",
        "features": ["bald", "large nose", "large ears", "gray skin", "crystals"], "pose": "sneaking crouch, sniffing"}
HEAD_TOP = None
CROWN = 15.6


def build(seed=1709):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.07)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    g = H - 0.15
    za = g + 1.35
    p = dict(DWARF, scale=0.82, pelvis=(0.0, 0.0, 0.0), pelvis_rot=(12, 0, 10), chest_rot=(16, 0, 6), head_rot=(-30, 0, -14),
             ankle={1: (2.2, 2.4, za), -1: (-2.0, -2.2, za)},
             toe={1: (0.3, -1.0, 0), -1: (-0.3, -1.0, 0)},
             knee_pole={1: (0.3, -1.0, 0.0), -1: (-0.3, -1.0, 0.0)},
             hand={-1: (-3.6, -2.4, H + CROWN - 8.6), 1: (2.0, -3.8, H + CROWN - 6.0)},
             elbow_pole={-1: (-1.0, 0.4, -0.2), 1: (1.0, 0.2, -0.6)})
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.0, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    J = solve_pose(p)
    s, hs, Rc, Rp = J["s"], J["hs"], J["Rc"], J["Rp"]
    ops, det = [], []
    ops += torso_ops(J, belly=-0.3, chest_mul=1.0)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.0, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=1.0)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        fc = np.array([an[0], an[1], g + 0.55]) + tf * 0.7
        ops.append(("add", Cone(an, fc, 0.85, 0.8), 0.3))
        ops.append(("add", Ellipsoid(fc + tf * 0.5, (1.0, 1.55, 0.6), np.stack([np.cross(tf, (0, 0, 1)), tf, np.array([0, 0, 1.0])], 1)), 0.2))  # metal foot
    hb, hd, P = natural_head_ops(J, ears=True, hair=None, jaw=1.15, age=0.6)
    ops += hb
    det += hd + dwarf_face_ops(J, P)
    # fists: the right (-1) on the pick haft, the left (+1) cradling a crystal
    hand_r, hand_l = J[("hand", -1)], J[("hand", 1)]
    hax = _n(np.array([-0.2, -0.5, 0.85]))  # haft held low, angled forward
    fb, fd = fist_ops(hand_r, hax, (-0.8, 0.1, 0.3), s=s * 1.05, rh=config.r_haft(0.48))
    ops += fb
    det += fd
    fb, fd = fist_ops(hand_l, (0.0, 0.2, 1.0), (1.0, 0.0, 0.0), s=s * 1.05, rh=0.6)
    ops += fb
    det += fd
    # war pick
    butt = hand_r - hax * 2.2
    top = hand_r + hax * 6.0
    rh = config.r_haft(0.48)
    ops.append(("add", Cone(butt, top, rh, rh), 0.0))
    hd_ax = _n(np.cross(hax, (1.0, 0, 0)))  # striking direction: forward
    if hd_ax[1] > 0:
        hd_ax = -hd_ax
    Rhm = np.stack([np.cross(hd_ax, hax), hd_ax, hax], 1)
    hc = top - hax * 0.4
    ops.append(("add", Box(hc, np.array([0.7, 0.8, 0.9]), 0.15, Rhm), 0.1))  # socket
    p1 = hc + hd_ax * 1.6 - hax * 0.2
    ops.append(("add", Cone(hc + hd_ax * 0.4, p1, 0.6, 0.45), 0.1))  # curved, downswept pick spike
    ops.append(("add", Cone(p1, p1 + hd_ax * 1.4 - hax * 1.0, 0.45, rf(0.26)), 0.08))
    ops.append(("add", Box(hc - hd_ax * 0.9, np.array([0.6, 0.6, 0.6]), 0.1, Rhm), 0.08))  # hammer back
    # ---- field
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + CROWN + 6.5), h)
    f.apply_ops(ops)
    for op, q, k in det:
        f.apply(q, op, k)
    wide_belt(f, J)
    # leather jerkin to the hips, with a laced front
    f.add(Cone(J['pelvis'] + Rp @ np.array([0, 0, 4.4]) * s, J['pelvis'] + Rp @ np.array([0, 0, -0.8]) * s, 3.0 * s, 3.2 * s), k=0.5)
    fr = Rc @ np.array([0, -1.0, 0])
    for j in range(4):
        q = J["chest"] + Rc @ np.array([0, -2.35, -1.6 + 0.9 * j]) * s
        f.add(Cone(q - Rc @ np.array([0.5, 0, 0.2]), q + Rc @ np.array([0.5, 0, 0.2]), rf(0.3), rf(0.3)), k=0.05)  # lacing
    # a raw crystal cradled in the left hand
    cc = hand_l + np.array([0.0, -0.5, 0.9])
    for k_, d in enumerate(((0, 0, 1.0), (0.5, -0.2, 0.8), (-0.5, -0.3, 0.7), (0.1, 0.5, 0.8))):
        d = _n(np.array(d))
        ln = 1.8 - 0.3 * k_
        f.add(Cone(cc, cc + d * ln * 0.75, 0.5 - 0.06 * k_, 0.45 - 0.06 * k_), k=0.05)
        f.add(Cone(cc + d * ln * 0.75, cc + d * ln, 0.45 - 0.06 * k_, rf(0.3)), k=0.03)
    # big hooked nose, large pointed ears, short chin beard
    Rh = J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    f.add(Cone(P((0, -2.5, -0.3)), P((0, -3.0, -0.9)), 0.5 * hs, 0.5 * hs), k=0.3)
    f.add(Sphere(P((0, -3.0, -1.0)), 0.6 * hs), k=0.25)
    for sx in (-1, 1):
        a0 = P((sx * 2.0, 0.0, 0.0))
        f.add(Ellipsoid(a0 + Rh @ np.array([sx * 0.8, 0.3, 0.5]) * hs, np.array([0.35, 0.8, 1.2]) * hs, Rh @ rot_matrix(30, sx * 40, 0)), k=0.2)
        f.add(Cone(a0 + Rh @ np.array([sx * 1.0, 0.4, 0.9]) * hs, a0 + Rh @ np.array([sx * 2.0, 0.9, 1.6]) * hs, 0.45, rf(0.3)), k=0.15)
    f.add(E((0, -1.8, -2.4), (0.8, 0.6, 0.8)), k=0.3)  # chin beard
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- cavern floor: clusters of crystal prisms, loose gems, pebbles
    rock = crust_fn(seed + 2, amp=0.2, crack=0.08, cell=1.3)
    gops = []
    for c, n_, sz in (((-6.6, 5.4), 6, 1.0), ((7.4, 4.0), 5, 0.85), ((6.4, -7.0), 4, 0.7), ((-8.4, -4.4), 3, 0.6)):
        q = np.array([c[0], c[1], H - 0.2])
        gops.append(("add", Displace(Ellipsoid(q, (1.8 * sz, 1.6 * sz, 0.8)), rock, 0.2), 0.2))
        for j in range(n_):
            d = _n(np.array([rng.normal() * 0.4, rng.normal() * 0.4, 1.0]))
            ln = rng.uniform(2.6, 4.6) * sz
            r0 = rng.uniform(0.5, 0.75) * sz + 0.2
            gops.append(("add", Cone(q + d * 0.2, q + d * ln * 0.75, r0, r0 * 0.9), 0.05))
            gops.append(("add", Cone(q + d * ln * 0.75, q + d * ln, r0 * 0.9, rf(0.3)), 0.03))
    for _ in range(6):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(4.0, 10.0)
        gops.append(("add", Sphere((r * math.cos(a), r * math.sin(a), H + 0.2), rng.uniform(0.4, 0.6)), 0.05))  # loose gems and pebbles
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (ears excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/deep_gnome.py",
#  "items": [
#   {"id": "detail:deep_gnome", "name": "Deep Gnome", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 16.0, "preview": "dnd-minis/previews/detail/deep_gnome.jpg", "hp": 16, "armor_class": 15, "challenge": 0.5, "stat_block": "Deep Gnome (Svirfneblin) (SRD 5.1)", "engraved": "HP 16",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["caves", "underdark"],
#     "features": ["bald", "crystals", "gray skin", "large ears", "large nose"],
#     "gear": ["belt", "crystal"],
#     "origin": ["germanic"],
#     "pose": ["sneaking crouch, sniffing"],
#     "race": ["deep gnome"],
#     "role": ["scout"],
#     "weapons": ["war pick"]}}
#  ]}
# ///

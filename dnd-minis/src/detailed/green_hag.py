"""Green Hag, Medium, 25 mm base: a hunched, gaunt crone in swamp rags stooping over a bubbling
cauldron, leaning on a gnarled staff crowned with an animal skull in her right hand, the left hand
hooked over the pot, long clawed fingers spread as she casts a pinch of something into the brew.

Body on the clothed human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`,
`fist_ops`): a stooped back, a forward-thrust head, bony arms. Face: a long hooked nose with a wart,
a jutting chin, sunken cheeks, deep-set eyes under a heavy brow, a thin wide mouth with a snaggle
tooth, big pointed ears. Long, lank, matted hair hanging forward over the shoulders and down the back.
The free hand is the ghoul's long, knuckled, clawed hand (`ghoul._hand`). Clothing: a ragged dress to
the ankles in pipe folds torn into tatters at the hem, a shawl over the hunched shoulders with a
fringe of tatters, bare bony feet with long toes. Staff: a crooked branch with knots, a cord binding,
an antlered skull on top and two charms hanging from it.

Base (earth): the swamp bank: a three-legged iron cauldron over a small fire of sticks, its brew
bubbling (domed blisters and a burst bubble), a toad, mushrooms and a scatter of bones.

Detail pass (#757): folds over the bent knees (the cloth tight over each knee and falling from it,
sagging folds slung between them); the shawl's rolled edge and tattered fringe, found on the surface of
the hump; matted, knotted, clumped hair; more bubbles and wisps of steam on the brew; extra antler tines
and larger charms with beads; a bigger wart, a second on the cheek, eye glints. FDM: thicker fire sticks
and brew, no snaggle tooth, a blunter nose hook.

Engraved HP 82 (SRD 5.1 Green Hag).

Conventions: millimetres, Z up, the hag faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _basis, _n, _tip
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops, bone_ops, skull_ops

META = {"name": "Green Hag", "diam": 25.0, "size": "M", "height": 25.0, "color": (118, 132, 96)}
TAGS = {"category": "monster", "race": "green hag", "creature_type": "fey", "role": "spellcaster",
        "weapons": ["claws", "staff"], "gear": ["cauldron", "skull staff", "charms", "rags", "shawl"], "armor": "none",
        "features": ["hooked nose", "warts", "long claws", "lank hair", "hunched", "cauldron"],
        "pose": "stooping over a cauldron, leaning on a staff"}
HEAD_TOP = None


def _basis_z(fwd):
    return np.stack([np.cross(_n(fwd), (0, 0, 1)), _n(fwd), np.array([0, 0, 1.0])], 1)


def build(seed=8282):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.1, 0.105))
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.92, "pelvis": (0.4, 2.2, Z(13.6)), "pelvis_rot": (14, 0, 8), "chest_rot": (34, 0, -4),
            "head_rot": (-30, 0, 6), "span_mul": 0.86, "head_scale": 1.18,
            "ankle": {-1: (-1.8, 3.6, Z(1.7)), 1: (2.0, 1.0, Z(1.7))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.1, -1.0, 0.0)},
            "knee_pole": {-1: (-0.1, -1.0, 0.0), 1: (0.1, -1.0, 0.0)},
            "hand": {-1: (-4.8, -3.2, Z(15.0)), 1: (2.6, -6.2, Z(14.6))},
            "elbow_pole": {-1: (-0.8, 0.5, -0.3), 1: (0.7, 0.6, -0.4)}}
    J = solve_pose(pose)
    s = J["s"]
    ops, det = [], []
    ops += torso_ops(J, belly=-0.5, chest_mul=0.9)
    ops.append(("add", Ellipsoid(J["chest"] + J["Rc"] @ np.array([0, 1.4, 1.6]) * s, np.array([3.0, 1.8, 2.4]) * s, J["Rc"]), 1.2))  # the hump
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.8, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.85)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        fc = np.array([an[0], an[1], Z(0.55)]) + tf * 1.0
        ops.append(("add", Ellipsoid(fc, np.array([0.85, 1.9, 0.6]), _basis_z(tf)), 0.4))  # bare bony foot
        for t in range(4):
            tq = fc + tf * 1.8 + np.cross(tf, (0, 0, 1)) * (t - 1.5) * 0.36
            det.append(("add", Cone(tq - tf * 0.4, tq + tf * 0.55 + np.array([0, 0, -0.15]), config.r_feature(0.26), config.r_feature(0.18)), 0.06))  # long toes
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.85)
    ops += hb
    det += hd
    hs = J["hs"]
    E = lambda q, r, rr=None: Ellipsoid(P(q), np.asarray(r, float) * hs, J["Rh"] if rr is None else J["Rh"] @ rr)  # noqa: E731
    # ---- ragged dress and shawl
    Pp = lambda q: J["pelvis"] + J["Rp"] @ (np.asarray(q, float) * s)  # noqa: E731
    Pc = lambda q: J["chest"] + J["Rc"] @ (np.asarray(q, float) * s)  # noqa: E731
    for j in range(14):
        a = 2 * math.pi * j / 14
        top = Pp((2.8 * math.cos(a), 2.0 * math.sin(a), 0.6))
        bot = np.array([0.3 + 4.0 * math.cos(a), 1.2 + 3.4 * math.sin(a), Z(1.6)])
        ops.append(("add", Cone(top, bot, 0.7 * s, 0.95 * s), 0.25))
    ops.append(("add", Cone(Pp((0, 0, 0.6)), np.array([0.3, 1.2, Z(1.8)]), 2.6 * s, 3.4), 0.5))  # skirt body
    kc = (J[("knee", -1)] + J[("knee", 1)]) / 2
    ops.append(("add", Ellipsoid(kc + np.array([0, 0.2, 0]), np.array([3.0, 1.6, 2.2]), J["Rp"]), 0.9))  # dress over the knees, smaller
    # the cloth pulled tight over each bent knee and falling from it in folds to the hem
    for sx in (-1, 1):
        kn = J[("knee", sx)] + np.array([0, -0.7, 0.2])
        ops.append(("add", Sphere(kn, 1.25), 0.5))
        for j, a in enumerate(np.radians((-55, -20, 15, 50))):
            d = np.array([math.sin(a) * 0.28, -0.12, -1.0])
            bot = kn + d * (kn[2] - Z(1.7))
            ops.append(("add", Cone(kn + d * 0.3 + np.array([math.sin(a) * 0.6, 0, 0]), bot, 0.4, 0.7), 0.35))
    for j, dz in enumerate((-0.4, -1.5, -2.7)):  # sagging folds slung between the knees
        a0, a1 = J[("knee", -1)] + np.array([0.3, -0.8, dz]), J[("knee", 1)] + np.array([-0.3, -0.8, dz])
        ops += bezier_tube_ops(a0, (a0 + a1) / 2 + np.array([0, -0.5 - 0.2 * j, -1.0 - 0.3 * j]), a1, 0.4, 0.4, n=8, k=0.25)
    ops.append(("add", Ellipsoid(Pc((0, 0.8, 1.8)), np.array([4.1, 3.2, 2.0]) * s, J["Rc"]), 0.5))  # shawl over the hump
    # ---- the staff, planted, in the right fist
    gR = J[("hand", -1)]
    butt = np.array([-5.6, -4.6, Z(0.3)])
    ax = _n(gR - butt)
    top = gR + ax * 7.0
    fb, fd = fist_ops(gR, ax, _n(np.array([-1.0, 0.2, 0.2])), s=1.0, rh=0.5)
    ops += fb
    det += fd
    staff = bezier_tube_ops(butt, (butt + top) / 2 + np.array([0.5, 0.3, 0.0]), top, config.r_haft(0.5), config.r_haft(0.42), n=12, k=0.1)
    # ---- the free hand: long knuckled claws over the pot
    hops = OpList()
    _hand(hops, J[("wrist", 1)], _n(J[("hand", 1)] - J[("elbow", 1)] + np.array([0, 0, -0.6])), np.array([0.0, 0.2, -1.0]),
          s=1.15, spread=20.0, curl=26.0, talon=1.0)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(30.0)), h)
    f.apply_ops(ops + staff)
    for op, p, k in det + fd + hops.ops:
        f.apply(p, op, k)
    # ---- the face
    f.add(Cone(P((0, -2.1, 0.3)), P((0, -3.4, -1.05)), rf(0.36 * hs), rf(0.22 * hs)), k=0.25)  # long hooked nose
    f.add(Cone(P((0, -3.4, -1.05)), P((0, -3.1, -1.45)), rf(0.22 * hs), config.fdm_pick(_tip(0.1), 0.45)), k=0.1)  # its hook
    f.add(Sphere(P((0.24, -2.95, -0.55)), rf(0.3)), k=0.05)  # wart, big enough to read at 25 mm
    f.add(Sphere(P((-0.9, -2.05, -0.75)), rf(0.24)), k=0.04)  # a second on the cheek
    for sx in (-1, 1):
        f.add(Sphere(P((sx * 0.6, -2.1, 0.1)), rf(0.2)), k=0.03)  # a glint in each sunken eye
    f.add(E((0, -2.0, -2.05), (0.5, 0.45, 0.45)), k=0.3)  # jutting chin
    for sx in (-1, 1):
        f.sub(E((sx * 1.2, -1.6, -0.95), (0.4, 0.5, 0.55)), k=0.25)  # sunken cheeks
        f.add(E((sx * 0.62, -2.05, 0.4), (0.5, 0.25, 0.2)), k=0.12)  # heavy brow
        b0, tip = P((sx * 1.85, 0.2, -0.2)), P((sx * 3.3, 0.9, 0.9))  # big pointed ears
        f.add(Cone(b0, tip, rf(0.5), _tip(0.14)), k=0.2)
    f.sub(Cone(P((-0.7, -2.2, -1.5)), P((0.7, -2.2, -1.5)), 0.1 * hs), k=0.05)  # thin wide mouth
    if not config.FDM:
        f.add(Cone(P((0.3, -2.25, -1.45)), P((0.32, -2.3, -1.8)), rf(0.16), _tip(0.08)), k=0.03)  # snaggle tooth
    # ---- lank, matted hair hanging forward and down the back
    for j in range(18):
        a = math.radians(-150 + 300 * j / 17)
        q0 = P((1.9 * math.sin(a), 0.4 + 1.6 * math.cos(a) * 0.6, 1.2))
        out = _n(J["Rh"] @ np.array([math.sin(a), 0.4 * math.cos(a) + 0.3, 0.0]))
        ln = rng.uniform(5.0, 8.0)
        q2 = q0 + out * 1.2 + np.array([0, 0, -ln])
        q2[2] = max(q2[2], Z(4.0))
        q1 = q0 + out * 1.4 + np.array([0, 0, -1.0])
        f.apply_ops(bezier_tube_ops(q0, q1, q2, rf(0.45), rf(0.28), n=8, k=0.12))
        for t in rng.uniform(0.3, 0.9, 2):  # matted knots along the lock
            c = (1 - t) ** 2 * q0 + 2 * (1 - t) * t * q1 + t * t * q2
            f.add(Ellipsoid(c, (0.5, 0.5, 0.7)), k=0.15)
        if j % 3 == 0 and j < 17:  # clumped with its neighbour: a web of matted hair between them
            b2 = q2 + np.array([0, 0, 1.2])
            f.add(Cone(c, b2 + out * 0.6, 0.38, 0.38), k=0.2)
    # ---- staff: knots, a cord binding, an antlered skull and charms
    for t in (0.25, 0.5, 0.7):
        q = butt + (top - butt) * t
        f.add(Sphere(q + np.array([0.3, 0.2, 0]), rf(0.5)), k=0.15)
    for j in range(5):
        f.add(Torus(top - ax * (0.6 + 0.3 * j), ax, config.r_haft(0.45) + 0.05, rf(0.16)), k=0.03)
    sk = skull_ops(top + ax * 1.0, yaw=-20, pitch=-10, scale=0.68)
    for op, p, k in sk:
        f.apply(p, op, k)
    for sx in (-1, 1):  # antlers
        a0 = top + ax * 1.8 + np.array([sx * 0.8, 0.3, 0])
        f.apply_ops(bezier_tube_ops(a0, a0 + np.array([sx * 1.4, 0.6, 1.4]), a0 + np.array([sx * 1.6, 1.4, 3.0]), rf(0.44), rf(0.26), n=7, k=0.08))
        f.apply_ops(bezier_tube_ops(a0 + np.array([sx * 1.3, 0.5, 1.2]), a0 + np.array([sx * 2.2, 0.0, 1.6]), a0 + np.array([sx * 2.6, -0.2, 2.4]), rf(0.36), rf(0.26), n=5, k=0.06))
        for t0, dv in ((0.35, np.array([sx * 0.3, -0.9, 0.9])), (0.75, np.array([-sx * 0.5, -0.6, 1.0]))):  # extra tines
            q = a0 + np.array([sx * 1.4, 0.6, 1.4]) * (2 * t0 * (1 - t0)) * 2 + np.array([sx * 1.6, 1.4, 3.0]) * t0 * t0
            f.apply_ops(bezier_tube_ops(q, q + dv * 0.6, q + dv * 1.2, rf(0.34), rf(0.26), n=4, k=0.06))
    for j, dx in enumerate((-0.6, 0.6)):  # two charms on cords
        c0 = top - ax * 0.8 + np.array([dx, -0.4, 0])
        c1 = c0 + np.array([dx * 0.3, -0.2, -1.8 - 0.6 * j])
        f.add(Cone(c0, c1, rf(0.26)), k=0.04)
        f.add(Ellipsoid(c1 + np.array([0, 0, -0.5]), (0.55, 0.35, 0.72)), k=0.06)  # a bone-and-feather charm, large enough to read
        f.add(Sphere(c1 + np.array([0, 0, 0.1]), rf(0.32)), k=0.04)  # a bead above it
    # the shawl's rolled edge round the hump and a tattered fringe hanging from it
    sc_ = Pc((0, 0.8, 1.0))
    edge = []
    for a in np.linspace(-0.85 * math.pi, 0.85 * math.pi, 23):
        dirn = _n(J["Rc"] @ np.array([math.sin(a), math.cos(a), -0.15]))
        q = f.surface_point(sc_, dirn, t_max=7.0)
        if q is not None:
            edge.append((q, dirn))
    for (q0, d0), (q1, d1) in zip(edge[:-1], edge[1:]):
        if np.linalg.norm(q1 - q0) < 2.0:
            f.add(Cone(q0 + d0 * 0.15, q1 + d1 * 0.15, rf(0.36)), k=0.1)
    for i_, (q, d0) in enumerate(edge[::2]):
        ln = rng.uniform(1.0, 2.2)
        f.add(Cone(q + d0 * 0.1, q + d0 * 0.35 + np.array([0, 0, -ln]), rf(0.4), rf(0.3)), k=0.1)  # tatters
    # ragged hem tatters
    for j in range(14):
        a = 2 * math.pi * j / 14
        q = np.array([0.3 + 3.9 * math.cos(a), 1.2 + 3.3 * math.sin(a), Z(1.8)])
        f.add(Cone(q, q + np.array([0.3 * math.cos(a), 0.3 * math.sin(a), -rng.uniform(0.8, 1.4)]), rf(0.5), rf(0.35)), k=0.12)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- the swamp bank: cauldron on three legs over a fire of sticks, bubbling brew, toad, mushrooms, bones
    cc = np.array([1.6, -7.4, Z(3.6)])
    gops = [("add", Ellipsoid(cc, (3.0, 3.0, 2.6)), 0.0),
            ("sub", Ellipsoid(cc + np.array([0, 0, 1.5]), (2.05, 2.05, 1.5)), 0.1),  # the open pot
            ("add", Torus(cc + np.array([0, 0, 1.75]), (0, 0, 1), 2.45, 0.5), 0.2),  # rim
            ("add", Ellipsoid(cc + np.array([0, 0, config.fdm_pick(1.05, 0.85)]), (2.2, 2.2, config.fdm_pick(0.4, 0.75))), 0.1)]  # the brew's surface
    for j in range(11):  # bubbles and a burst one
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 1.3)
        b = cc + np.array([r * math.cos(a), r * math.sin(a), 1.35])
        gops.append(("add", Sphere(b, rng.uniform(0.35, 0.6)), 0.1))
        if j == 0:
            gops.append(("sub", Sphere(b + np.array([0, 0, 0.35]), 0.3), 0.05))
    for j in range(3):  # steam curling up off the brew
        a = 2 * math.pi * j / 4 + 0.3
        b0 = cc + np.array([0.9 * math.cos(a), 0.9 * math.sin(a), 1.3])
        for i_ in range(5):  # a wisp of swelling puffs, curling as it rises
            t = i_ / 4
            q = b0 + np.array([0.5 * math.sin(3 * t + a), 0.5 * math.cos(3 * t + a), 0.55 * i_])
            gops.append(("add", Sphere(q, 0.42 + 0.22 * t), 0.35))
    for j in range(3):  # three legs
        a = 2 * math.pi * j / 3 + 0.4
        d = np.array([math.cos(a), math.sin(a), 0])
        gops.append(("add", Cone(cc + d * 2.0 + np.array([0, 0, -1.2]), cc + d * 2.6 + np.array([0, 0, -3.5]), 0.5, 0.42), 0.2))
    for j in range(6):  # fire of crossed sticks under the pot
        a = math.pi * j / 6
        d = np.array([math.cos(a), math.sin(a), 0.25])
        gops.append(("add", Cone(cc + np.array([0, 0, -3.3]) - d * 1.8, cc + np.array([0, 0, -2.6]) + d * 1.4, config.fdm_pick(rf(0.36), 0.62)), 0.05))
    tc = np.array([-7.6, -3.8, Z(0.7)])  # a toad
    gops += [("add", Ellipsoid(tc, (1.2, 1.5, 0.8)), 0.0), ("add", Ellipsoid(tc + np.array([0, -1.1, 0.25]), (0.8, 0.6, 0.5)), 0.3)]
    for sx in (-1, 1):
        gops.append(("add", Sphere(tc + np.array([sx * 0.45, -1.3, 0.65]), 0.28), 0.05))
    for c in ((7.6, 3.6), (8.6, 1.8), (7.0, 5.6)):  # mushrooms
        gops += [("add", Cone((c[0], c[1], Z(0.0)), (c[0], c[1], Z(1.3)), rf(0.38), rf(0.32)), 0.1),
                 ("add", Ellipsoid((c[0], c[1], Z(1.5)), (0.95, 0.95, 0.5)), 0.12)]
    gops += bone_ops((-6.0, 6.0, Z(0.45)), (-3.0, 8.4, Z(0.45)), r=0.38, knob=0.65)
    ground = field_from_ops(gops, config.vox(0.09), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (hump and staff excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/green_hag.py",
#  "items": [
#   {"id": "detail:green_hag", "name": "Green Hag", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/green_hag.jpg", "hp": 82, "armor_class": 17, "challenge": 3.0, "stat_block": "Green Hag (SRD 5.1)", "engraved": "HP 82",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "damage": ["slashing"],
#     "environment": ["caves", "feywild", "forest", "hills", "jungle", "ruins", "shadowfell", "swamp", "urban"],
#     "features": ["cauldron", "hooked nose", "hunched", "lank hair", "long claws", "warts"],
#     "gear": ["cauldron", "charms", "rags", "shawl", "skull staff"],
#     "pose": ["stooping over a cauldron, leaning on a staff"],
#     "race": ["green hag"],
#     "role": ["spellcaster"],
#     "weapons": ["claws", "staff"]}}
#  ]}
# ///

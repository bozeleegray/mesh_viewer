"""Chupacabra, Medium, 25 mm base: the "goat-sucker" of Latin American cryptid lore, crouched by a
broken farm fence at night. It is a hunched, hairless, grey-skinned thing with a row of tall quills
down its spine, huge glossy almond eyes, a lipless mouth full of needle fangs, long clawed arms, and
springy reversed-knee legs.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), hunched forward and
low, with long, narrow, digitigrade shanks ending in three-toed clawed feet.
- Skin: pebbly reptilian texture (`magma_mephit.crust_fn`).
- Quills: a crest of long, backswept spines from the crown down the spine to the tail root.
- Head: narrow and wedge-shaped, with huge sunken almond eyes, slit nostrils, and a wide lipless
  mouth open on rows of needle teeth.
- Hands: long and three-fingered with hooked claws (`ghoul._hand`).
- Tail: thin and ratlike.

Base (earth): a broken split-rail fence section, an overturned milk pail, scattered straw, and the
three-toed tracks it left in the dirt.

Cryptid (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, leg_ops, solve_pose, torso_ops
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube

META = {"name": "Chupacabra", "diam": 25.0, "size": "M", "height": 17.0, "color": (112, 116, 108)}
TAGS = {"category": "monster", "race": "chupacabra", "creature_type": "monstrosity", "role": "predator",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["quills", "big eyes", "fangs", "claws", "digitigrade legs", "tail"],
        "pose": "crouched, hunched forward"}
HEAD_TOP = None


def build(seed=1995):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.08)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    Z = lambda z: H + z  # noqa: E731
    pose = {"scale": 0.85, "pelvis": (0.0, 2.0, Z(10.0)), "pelvis_rot": (30, 0, 0), "chest_rot": (34, 0, 0),
            "head_rot": (-52, 0, 0), "span_mul": 0.9, "head_scale": 0.95, "arm_mul": 1.25, "leg_mul": 0.9,
            "ankle": {-1: (-2.2, 4.4, Z(3.6)), 1: (2.2, 3.0, Z(3.6))},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "knee_pole": {-1: (-0.2, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "hand": {-1: (-4.4, -6.4, Z(5.6)), 1: (4.0, -7.0, Z(9.6))},
            "elbow_pole": {-1: (-1.0, 0.4, 0.2), 1: (1.0, 0.4, -0.2)}}
    J = solve_pose(pose)
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    ops = torso_ops(J, belly=-0.6, chest_mul=0.85)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.75, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.9)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        ball = np.array([an[0], an[1], Z(0.55)]) + tf * 1.6
        ops.append(("add", Cone(an, ball, 0.5, 0.42), 0.2))  # long digitigrade shank
        for a in (-28, 0, 28):  # three clawed toes
            d = rot_matrix(0, 0, a) @ tf
            tip = ball + d * 1.4 - np.array([0, 0, 0.2])
            ops.append(("add", Cone(ball, tip, 0.42, 0.32), 0.08))
            ops.append(("add", Cone(tip, tip + d * 0.6 - np.array([0, 0, 0.25]), 0.3, rf(0.26)), 0.03))
    pel = J["pelvis"]
    tail = [pel + Rp @ np.array([0, 2.0, -0.6]), pel + np.array([0.4, 5.0, -3.0]), pel + np.array([1.6, 7.0, -7.0]),
            np.array([3.4, 8.0, H + 0.5])]
    ops.append(("add", Tube(tail, [0.6, 0.45, 0.35, 0.3]), 0.3))
    # head: narrow wedge
    hc, Rh = J["head"], J["Rh"]
    P = lambda q: hc + Rh @ np.asarray(q, float)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float), Rh)  # noqa: E731
    ops += [("add", E((0, 0.3, 0.4), (1.45, 1.8, 1.5)), 0.6), ("add", Cone(P((0, -0.8, -0.2)), P((0, -2.6, -0.9)), 1.1, 0.6), 0.5),
            ("add", E((0, -1.2, -1.2), (1.0, 1.3, 0.55)), 0.4)]
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(22.0)), h)
    f.apply_ops(ops)
    skin = crust_fn(seed, amp=0.1, crack=0.0, cell=0.45)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.4
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + skin(Xb, Yb, Zb)).astype(np.float32)
    # face
    for sx in (-1, 1):
        ec = P((sx * 0.85, -1.0, 0.35))
        f.sub(Ellipsoid(ec, (0.7, 0.45, 0.42), Rh @ rot_matrix(0, -sx * 30, 0)), k=0.08)  # deep almond socket
        f.add(Ellipsoid(ec + Rh @ np.array([sx * -0.08, 0.15, 0]), (0.64, 0.4, 0.4), Rh @ rot_matrix(0, -sx * 30, 0)), k=0.05)  # glossy eye
        f.sub(Cone(P((sx * 0.25, -2.65, -0.55)), P((sx * 0.3, -2.5, -0.3)), rf(0.1)), k=0.02)  # slit nostrils
    f.sub(Ellipsoid(P((0, -2.0, -1.15)), (0.8, 0.8, 0.26), Rh), k=0.06)  # wide lipless mouth
    for j in range(7):
        x = -0.6 + 0.2 * j
        for zz, d in ((-0.92, -1.0), (-1.38, 1.0)):
            q = P((x, -2.0 + abs(x) * 0.5, zz))
            f.add(Cone(q, q + Rh @ np.array([0, 0, d * 0.4]), rf(0.26), rf(0.22)), k=0.03)  # needle teeth
    # quills: crest from the crown down the spine
    spine = [P((0, 0.4, 1.7)), J["neck"] + Rc @ np.array([0, 1.2, 0.6]), J["chest"] + Rc @ np.array([0, 2.0, 0.8]),
             pel + Rp @ np.array([0, 1.9, 1.6]), pel + Rp @ np.array([0, 2.1, 0.0])]
    for i in range(len(spine) - 1):
        for t in np.linspace(0, 1, 4, endpoint=False):
            q = spine[i] + (spine[i + 1] - spine[i]) * t
            ln = 2.6 - 0.25 * (i * 4 + t * 4) / 4
            d = _n(np.array([0, 0.9, 1.0]) + rng.normal(size=3) * 0.1)
            f.add(Cone(q - d * 0.2, q + d * ln, 0.45, rf(0.28)), k=0.08)
    for sx in (-1, 1):
        ho = OpList()
        _hand(ho, J[("wrist", sx)], _n(J[("hand", sx)] - J[("elbow", sx)]), np.array([0, -0.4, -1.0]), s=1.0, spread=20.0,
              curl=30.0, talon=0.8)
        for op, q, k in ho.ops:
            f.apply(q, op, k)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(J["crown"][2] - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    # ---- broken fence, milk pail, straw, tracks
    gops = []
    for x in (-7.0, -2.2):
        b = np.array([x, 7.0, H])
        gops.append(("add", Box(b + np.array([0, 0, 3.0]), np.array([0.9, 0.9, 3.0]), 0.25, rot_matrix(4, -3, 10)), 0.1))  # posts
    gops.append(("add", Box(np.array([-4.6, 6.9, H + 4.4]), np.array([3.0, 0.65, 0.65]), 0.2, rot_matrix(0, 4, 8)), 0.05))  # rail
    gops.append(("add", Box(np.array([-1.0, 6.6, H + 0.4]), np.array([3.0, 0.65, 0.65]), 0.2, rot_matrix(0, 0, -30)), 0.05))  # fallen rail
    pc = np.array([7.0, 4.4, H + 1.0])
    M = rot_matrix(0, 90, 20)
    gops.append(("add", Cone(pc - M @ np.array([0, 0, 1.4]), pc + M @ np.array([0, 0, 1.4]), 1.0, 1.25), 0.05))  # pail on its side
    gops.append(("sub", Ellipsoid(pc + M @ np.array([0, 0, 1.45]), (0.8, 0.8, 0.35), M), 0.05))  # open mouth, shallow
    gops.append(("add", Torus(pc + M @ np.array([0, 0, 0.2]), M @ np.array([0, 0, 1.0]), 1.2, rf(0.14)), 0.02))  # hoop
    gops.append(("add", Torus(pc + M @ np.array([0, 0, 0.0]), M @ np.array([1.0, 0, 0]), 1.5, rf(0.14)), 0.02))  # handle
    for _ in range(18):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(4, 10)
        p = np.array([math.cos(a) * r, math.sin(a) * r, H + 0.12])
        d = np.array([math.cos(a * 2.3), math.sin(a * 2.3), 0])
        gops.append(("add", Cone(p - d * 0.9, p + d * 0.9, rf(0.26), rf(0.24)), 0.02))  # straw
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg2 = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg2, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    tr = []
    from detailkit.sdf import field_from_ops as ffo
    tops = []
    for (x, y, a) in ((1.0, -6.0, 0), (-1.6, -9.0, 10), (1.4, -10.4, -8)):
        for k_ in (-28, 0, 28):
            d = rot_matrix(0, 0, a + k_) @ np.array([0, -1.0, 0])
            tops.append(("add", Cone(np.array([x, y, H + 0.05]), np.array([x, y, H + 0.05]) + d * 1.2, 0.24, 0.16), 0.03))
    tf_ = ffo(tops, config.vox(0.06), pad=0.4)
    return base - tf_.to_manifold() + ground.to_manifold() + m


def measure_height(m):
    """Top of the head above the base top (quills excluded)."""
    return HEAD_TOP

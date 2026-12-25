"""Lamia, Large, 50 mm base: a seductive desert fiend with the body of a great lion and the upper body of a
woman rising from its shoulders, prowling over a ruined desert shrine. She holds a curved dagger raised
in her right hand and beckons with a crooked finger of her left. Long hair falls down her back, and jewellery and a
draped sash adorn her.

Lion body, legs, paws and tail on the Lion / Androsphinx kit (built in the 25 mm frame and scaled x1.9
onto the 50 mm base, like the Androsphinx): ribcage, shoulders, haunches, the wolf-kit legs and paws,
with muscle masses over them (scapula ridge, triceps, chest, biceps femoris, quadriceps), hooked claws
unsheathed on the raised forepaw, and an S-curled tail ending in a flame-shaped tuft of locks. Upper body
on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`, no legs) with a lengthened
torso, its hips blended broadly into the lion's chest under a two-row fur ruff, a belt of coins at the
join, a draped sash, arm rings, a fine circlet hugging the brow with a jewel; refined face (arched
brows, cheekbones, a neat chin), a centre parting and twelve separate, wavy locks down her back. Dagger:
a curved blade (`human.Blade` along a bent spine) with a swept guard, a wrapped grip and a disc pommel.
The beckoning left hand is built here: palm up, the index finger extended and crooked, the others curled.

Base (rocky): a sandy desert shrine with a toppled idol head carved with a face (brow, eyes, nose, lips,
a headband and a pleated headcloth), a fluted pillar broken off at a slant, wind ripples in the sand
and piles of coins.

Engraved HP 97 (SRD 5.1 Lamia).

Conventions: millimetres, Z up, the lamia faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.bugbear import _seg_ell
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import Blade, arm_ops, fist_ops, head_ops, solve_pose, torso_ops
from detailed.lion import catmull, skeleton
from detailed.parts import bezier_tube_ops
from detailed.wolf import foreleg_ops, hindleg_ops, paw_frame, paw_ops

SCALE = 1.9
META = {"name": "Lamia", "diam": 50.0, "size": "L", "height": 36.0, "color": (196, 160, 112)}
TAGS = {"category": "monster", "race": "lamia", "creature_type": "monstrosity", "role": "deceiver",
        "weapons": ["dagger", "claws"], "gear": ["dagger", "jewellery", "sash"], "armor": "none",
        "features": ["lion body", "woman's torso", "long hair", "circlet", "tail"], "pose": "prowling, dagger raised, beckoning"}
TAIL = [(0.0, 7.2, 9.0), (-0.6, 9.6, 8.4), (-1.6, 11.4, 6.6), (-1.8, 12.0, 4.6), (-1.0, 10.9, 3.4), (-0.2, 10.0, 4.2), (0.2, 10.4, 5.6)]  # an S, the tip curling up
TOP = None


def build(seed=1097):
    global TOP
    D = 25.0
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.075, 0.085))
    rh, rf = config.r_haft, config.r_feature
    g = H + 0.15
    S = skeleton(g)
    rng = np.random.default_rng(seed)
    ops, det = [], []
    # ---- lion torso
    ops += [("add", Ellipsoid((0, -1.0, g + 8.5), (2.25, 3.6, 2.4), rot_matrix(-3, 0, 0)), 0.0),
            ("add", Ellipsoid((0, -3.6, g + 7.8), (1.9, 1.7, 2.2)), 0.9),
            ("add", Ellipsoid((0, 2.6, g + 8.9), (1.75, 2.6, 1.75)), 0.9),
            ("add", Ellipsoid((0, 5.6, g + 9.0), (2.0, 2.0, 1.9), rot_matrix(-8, 0, 0)), 0.9)]
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 1.4, -3.0, g + 9.2), (0.8, 1.5, 1.8), rot_matrix(-30, sx * 10, 0)), 1.0))
        ops.append(("add", Ellipsoid((sx * 1.75, -3.3, g + 7.2), (0.9, 1.3, 1.7), rot_matrix(20, 0, 0)), 0.6))
        ops.append(("add", Ellipsoid((sx * 1.45, 5.2, g + 7.2), (1.15, 2.4, 2.4), rot_matrix(22, 0, 0)), 0.8))
    for key in ("rf", "lf"):
        Jl = S[key]
        ops += foreleg_ops(Jl)
        sh, el, wr = (np.asarray(p, float) for p in Jl[:3])
        fwd = _n(np.cross((1, 0, 0), _n(wr - el)))
        if fwd[1] > 0:
            fwd = -fwd
        ops.append(("add", _seg_ell(el, wr, 0.3, (1.0, 1.05, 1.5), off=fwd * 0.15, up=fwd), 0.4))
        ops.append(("add", Cone(el, wr, 0.95, 0.72), 0.35))
    for key in ("lh", "rh"):
        ops += hindleg_ops(S[key])
        hp, st = np.asarray(S[key][0], float), np.asarray(S[key][1], float)
        ops.append(("add", _seg_ell(hp, st, 0.55, (1.15, 1.3, 1.8)), 0.6))
    for sx, kf, kh in ((-1, "rf", "rh"), (1, "lf", "lh")):  # muscle definition
        sh, el = np.asarray(S[kf][0], float), np.asarray(S[kf][1], float)
        hp, st = np.asarray(S[kh][0], float), np.asarray(S[kh][1], float)
        ops += [("add", Ellipsoid(sh + np.array([sx * 0.35, 0.6, 0.6]), (0.55, 1.4, 0.9), rot_matrix(-35, 0, 0)), 0.5),  # scapula ridge
                ("add", Ellipsoid(sh + (el - sh) * 0.45 + np.array([sx * 0.25, 0.55, 0]), (0.75, 0.75, 1.3)), 0.45),  # triceps
                ("add", Ellipsoid(sh + (el - sh) * 0.35 + np.array([sx * 0.2, -0.6, 0.2]), (0.6, 0.6, 1.1)), 0.45),  # biceps / chest
                ("add", Ellipsoid(hp + (st - hp) * 0.4 + np.array([sx * 0.45, 0.6, 0]), (0.8, 1.0, 1.6), rot_matrix(25, 0, 0)), 0.5),  # biceps femoris
                ("add", Ellipsoid(hp + (st - hp) * 0.35 + np.array([sx * 0.4, -0.8, 0.2]), (0.7, 0.8, 1.4), rot_matrix(-20, 0, 0)), 0.5)]  # quadriceps
    paws = [("rf", (0, -1, 0), (0, 0, 1), True, -1, False, 1.2), ("lh", (0, -1, 0), (0, 0, 1), False, 1, False, 1.1),
            ("rh", (0, -1, 0), (0, 0, 1), False, -1, False, 1.1),
            ("lf", (0, 0.34, -0.94), (0, -0.94, -0.34), True, 1, True, 1.15)]
    for key, f_, u_, front, side, pads, sc in paws:
        foot = np.array(S[key][-1], float)
        c = foot + np.array([0, 0.45, -0.35]) if key == "lf" else np.array([foot[0], foot[1] - 0.2, g - 0.1])
        b, d = paw_ops(c, f_, u_, s=sc, front=front, side=side, pads=pads)
        ops += b
        det += d
    tpts, tu = catmull([(x, y, g + z) for x, y, z in TAIL])
    tr = lambda q: 0.8 - 0.42 * q  # noqa: E731
    for i in range(len(tpts) - 1):
        ops.append(("add", Cone(tpts[i], tpts[i + 1], rh(tr(tu[i])), rh(tr(tu[i + 1]))), 0.15 if i else 0.6))
    # ---- the woman's upper body rising from the lion's shoulders
    pose = {"scale": 0.62, "pelvis": (0.0, -3.6, g + 10.9), "pelvis_rot": (-6, 0, 0), "chest_rot": (-4, 0, 12),
            "head_rot": (4, 0, -14), "span_mul": 0.88, "head_scale": 1.05, "torso_mul": 1.18,
            "ankle": {-1: (-1.0, -3.6, g + 5.0), 1: (1.0, -3.6, g + 5.0)},
            "hand": {-1: (-3.0, -5.4, g + 18.4), 1: (2.4, -8.0, g + 14.4)},
            "elbow_pole": {-1: (-1.0, 0.3, -0.5), 1: (0.8, 0.0, -1.0)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    ops += torso_ops(J, belly=-0.6, chest_mul=0.9)
    ops.append(("add", Ellipsoid(J["pelvis"] + np.array([0, 0.3, -0.9]), np.array([2.4, 2.4, 2.2]) * s, Rp), 0.9))  # hips into the shoulders
    ops.append(("add", Ellipsoid(J["pelvis"] + np.array([0, 0.6, -2.0]), (2.0, 2.2, 1.6)), 1.0))  # a broad blend down into the lion's chest
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.82, bare_forearm=True)
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.86)
    ops += hb
    det += hd
    hc = J[("hand", -1)]
    dax = _n(np.array([0.2, -0.5, 1.0]))
    fb, fd = fist_ops(hc, dax, _n(np.array([-1.0, 0.2, 0])), s=s, rh=0.45 * s)
    ops += fb
    det += fd
    # a curved dagger: wrapped grip, swept guard, a curving blade and a disc pommel
    flat = _n(np.array([1.0, 0.0, 0.2]))
    flat = _n(flat - dax * (flat @ dax))
    wd = np.cross(flat, dax)
    g0 = hc + dax * 0.62
    bl = 3.4
    bpts = [g0 + dax * 0.05, g0 + dax * bl * 0.4 + wd * 0.18, g0 + dax * bl * 0.78 + wd * 0.5, g0 + dax * bl + wd * 0.95]
    ops += [("add", Cone(hc - dax * 0.6, g0, rh(0.28), rh(0.3)), 0.0),
            ("add", Blade(bpts, [0.42, 0.4, 0.3, 0.0], config.fdm_pick(0.5, 0.8), flat), 0.05),
            ("add", Cone(g0 - wd * 0.75 + dax * 0.15, g0 + wd * 0.75 - dax * 0.1, rf(0.24), rf(0.24)), 0.06),  # swept guard
            ("add", Ellipsoid(hc - dax * 0.75, (0.45, 0.45, 0.22), _frame_z_(dax)), 0.06)]  # disc pommel
    # the beckoning left hand: palm up, index finger crooked toward her, the rest curled
    lh = J[("hand", 1)]
    fwd = _n(np.array([0.1, -0.7, 0.5]))
    up = _n(np.array([0, 0.3, 1.0]) - fwd * (np.array([0, 0.3, 1.0]) @ fwd))
    sd = np.cross(up, fwd)
    fr_ = config.fdm_pick(0.19, 0.27)
    ops.append(("add", Ellipsoid(lh, (0.55, 0.62, 0.24), np.stack([sd, fwd, up], 1)), 0.12))  # palm
    for j, x in enumerate((-0.33, -0.11, 0.11, 0.33)):
        k0 = lh + fwd * 0.55 + sd * x
        if j == 3:  # the index (outer) finger: extended, crooked up at the tip
            k1 = k0 + fwd * 0.55 + up * 0.1
            k2 = k1 + fwd * 0.3 + up * 0.38
            k3 = k2 - fwd * 0.15 + up * 0.28
            for q0, q1 in ((k0, k1), (k1, k2), (k2, k3)):
                ops.append(("add", Cone(q0, q1, fr_, fr_ * 0.95), 0.05))
        else:  # curled toward the palm
            k1 = k0 + fwd * 0.35 + up * 0.25
            k2 = k1 - fwd * 0.18 + up * 0.22
            ops += [("add", Cone(k0, k1, fr_, fr_), 0.05), ("add", Cone(k1, k2, fr_, fr_ * 0.95), 0.05)]
    t0 = lh - sd * 0.5 + fwd * 0.1
    ops.append(("add", Cone(t0, t0 + fwd * 0.45 - sd * 0.15 + up * 0.25, fr_ * 1.1, fr_), 0.06))  # thumb
    # long hair down her back, in heavy locks
    Rh, hs = J["Rh"], J["hs"]
    hair = []
    hair.append(("add", Ellipsoid(P((0, 0.4, 0.55)), np.array([1.98, 2.2, 1.95]) * hs, Rh), 0.25))  # close hair cap
    for j in range(12):  # separate locks falling down her back, each wavy
        a = -1.25 + 2.5 * j / 11
        root = P((1.75 * math.sin(a), 1.0 + 0.2 * math.cos(a), 0.7 - 0.35 * abs(a)))
        ln = 4.6 + rng.uniform(0, 1.4)
        end = root + np.array([0.7 * math.sin(a), 1.5 + rng.uniform(0, 0.6), -ln])
        mid = root + np.array([0.4 * math.sin(a) + rng.uniform(-0.25, 0.25), 1.5, -ln * 0.4])
        hair += bezier_tube_ops(root, mid, end, config.fdm_pick(0.3, 0.38), config.fdm_pick(0.17, 0.3), n=10, k=config.fdm_pick(0.1, 0.18))
    ops += hair
    f = field_from_ops(ops, h, pad=1.4)
    # ---- coat: short and sleek, fine noise
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Z))
    lionish = (Zb < g + 10.6) | (Yb > -2.0)
    n1 = Noise3(1.6, seed)
    f.d[band] = (f.d[band] + np.where(lionish, config.fdm_pick(0.035, 0.05) * n1(Xb, Yb, Zb), 0.0)).astype(np.float32)
    for op, p, k in det:
        f.apply(p, op, k)
    # ---- claws unsheathed on the raised forepaw
    foot = np.array(S["lf"][-1], float)
    cpaw = foot + np.array([0, 0.45, -0.35])
    Mp = paw_frame(np.array([0, 0.34, -0.94]), np.array([0, -0.94, -0.34]))
    Pp_ = lambda q: cpaw + 1.15 * (Mp @ np.asarray(q, float))  # noqa: E731
    for x, y in zip((-0.47, -0.16, 0.16, 0.47), (0.6, 0.9, 0.9, 0.6)):
        a0, a1, a2 = Pp_((x, y + 0.25, 0.4)), Pp_((x * 1.05, y + 0.65, 0.3)), Pp_((x * 1.08, y + 0.9, -0.05))
        f.add(Cone(a0, a1, 0.17, 0.13), k=0.04)
        f.add(Cone(a1, a2, 0.13, 0.08), k=0.03)  # hooked
    # ---- tail tuft
    tip = tpts[-1]
    td = _n(tpts[-1] - tpts[-6])
    f.add(Ellipsoid(tip + td * 0.7, (0.8, 0.8, 1.15), _frame_z_(td)), k=0.3)  # a flame-shaped tuft
    for j in range(config.fdm_pick(16, 0)):  # its hair locks (FDM: the solid tuft only), short and dense, twisting to a point
        d = _n(td * 1.4 + rng.normal(size=3) * 0.35)
        L = rng.uniform(0.9, 1.5)
        q0 = tip + td * 0.5 + rng.normal(size=3) * 0.2
        f.apply_ops(bezier_tube_ops(q0, q0 + d * L * 0.6, q0 + _n(d + td) * L + np.cross(td, d) * 0.25, config.fdm_pick(0.32, 0.4), config.fdm_pick(0.17, 0.3), n=5, k=0.15))
    # ---- adornments: coin belt at the join, sash, arm rings, circlet; face
    pc = J["pelvis"] + Rp @ np.array([0, 0, 0.4]) * s
    for row, (dz, n_r) in enumerate(((-0.25, 20), (-0.9, 24))):  # a fur ruff in two overlapping rows where she grows out of the lion
        for j in range(n_r):
            a = 2 * math.pi * (j + 0.5 * row) / n_r
            rad_ = Rp @ np.array([math.sin(a), -math.cos(a), 0.0])
            q = J["pelvis"] + Rp @ np.array([0, 0, dz]) * s + rad_ * (2.0 * s + 0.15 * row)
            f.add(Cone(q, q + rad_ * 0.45 + np.array([0, 0, -0.55 - 0.15 * ((j + row) % 3)]), 0.34, 0.17), k=0.25)
    f.add(Torus(pc, Rp @ np.array([0, 0, 1.0]), 2.0 * s + 0.2, rf(0.3)), k=0.1)
    for j in range(10):
        a = -math.pi * 0.9 + j * math.pi * 1.8 / 9
        q = pc + Rp @ np.array([math.sin(a) * (2.0 * s + 0.35), -math.cos(a) * (2.0 * s + 0.35), -0.35])
        f.add(Sphere(q, rf(0.3)), k=0.05)  # hanging coins
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    f.add(Cone(Pc((-2.6, -1.8, 2.0)), Pc((2.4, -2.1, -1.8)), 0.5, 0.45), k=0.25)  # draped sash
    f.add(Ellipsoid(Pc((0, -0.5, 0.3)), np.array([2.6, 1.95, 1.6]) * s, Rc), k=0.4)  # bust wrap
    for sx in (-1, 1):
        el, sh = J[("elbow", sx)], J[("sh", sx)]
        f.add(Torus(sh + (el - sh) * 0.6, _n(el - sh), 0.55 * s + 0.15, rf(0.27)), k=0.05)
    circ = [f.surface_point(P((0, 0.15, 1.05 - 0.3 * math.cos(a))), Rh @ np.array([math.sin(a), -math.cos(a), 0.0]), t_max=4.0)
            for a in np.linspace(0, 2 * math.pi, 21)[:-1]]
    for q0, q1 in zip(circ, circ[1:] + circ[:1]):  # a fine circlet hugging the brow
        if q0 is not None and q1 is not None:
            f.add(Cone(q0, q1, 0.16, 0.16), k=0.04)
    if circ[0] is not None:
        f.add(Ellipsoid(circ[0] + Rh @ np.array([0, -0.08, 0.05]), (0.24, 0.12, 0.3), Rh), k=0.04)  # its jewel
    f.sub(Cone(P((0, -1.5, 2.2)), P((0, 1.2, 2.15)), 0.12, 0.1), k=0.04)  # centre parting
    for sx in (-1, 1):
        f.add(Ellipsoid(P((sx * 0.85, -1.7, -0.3)), np.array([0.4, 0.3, 0.24]) * hs, Rh), k=0.12)  # cheekbones
        f.add(Cone(P((sx * 0.25, -2.0, 0.42)), P((sx * 1.0, -1.88, 0.55)), 0.08, 0.06), k=0.05)  # arched brows
    f.add(Ellipsoid(P((0, -1.85, -1.95)), np.array([0.42, 0.36, 0.34]) * hs, Rh), k=0.15)  # neat chin
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point(J["head"], (0, 0, 1), t_max=4.0)
    TOP = float((top[2] - H) * SCALE) if top is not None else float((J["crown"][2] - H) * SCALE)
    m_body = f.to_manifold()
    # ---- desert shrine: a toppled idol head, a broken pillar, coins, sand drifts
    ic = np.array([-6.6, 5.6, H + 1.15])  # a toppled idol head lying on its side, face toward -Y
    gops = [("add", Ellipsoid(ic, (1.8, 2.0, 1.9)), 0.0),
            ("add", Ellipsoid(ic + np.array([0, -1.55, 0.55]), (1.25, 0.55, 0.32)), 0.3),  # brow
            ("add", Cone(ic + np.array([0, -1.75, 0.4]), ic + np.array([0, -2.15, -0.4]), 0.25, 0.4), 0.2),  # nose
            ("add", Ellipsoid(ic + np.array([0, -1.75, -0.85]), (0.6, 0.3, 0.2)), 0.12),  # lips
            ("sub", Cone(ic + np.array([-0.45, -2.05, -0.85]), ic + np.array([0.45, -2.05, -0.85]), 0.07, 0.07), 0.03),
            ("add", Ellipsoid(ic + np.array([0, -1.2, -1.55]), (0.5, 0.5, 0.45)), 0.25)]  # chin
    for sx in (-1, 1):
        gops += [("sub", Ellipsoid(ic + np.array([sx * 0.6, -1.95, 0.05]), (0.38, 0.3, 0.24)), 0.06),  # carved eyes
                 ("add", Ellipsoid(ic + np.array([sx * 0.6, -1.78, 0.05]), (0.24, 0.12, 0.13)), 0.04)]
    gops.append(("add", Ellipsoid(ic + np.array([0, -0.9, 1.25]), (1.6, 0.9, 0.35), rot_matrix(-35, 0, 0)), 0.2))  # headband over the brow
    for j in range(7):  # pleats of a headcloth carved round the back of the head
        a = -1.2 + 0.4 * j
        d0 = np.array([math.sin(a), 0.2, math.cos(a)])
        d1 = np.array([math.sin(a) * 1.05, 1.0, math.cos(a) * 0.7])
        gops.append(("sub", Cone(ic + d0 * 1.95, ic + _n(d1) * 2.0, 0.13, 0.13), 0.04))
    gops += [("add", Cone((7.0, 6.0, H - 0.3), (7.0, 6.0, H + 4.2), 1.2, 1.15), 0.0),  # pillar stump
             ("sub", Box((7.0, 6.9, H + 4.9), (2.0, 2.0, 1.0), 0.0, rot_matrix(28, 0, 0)), 0.1),  # broken off at a slant
             ("add", Ellipsoid((5.0, -8.0, H), (2.6, 1.6, 0.5)), 0.4), ("add", Ellipsoid((-8.4, -4.0, H), (2.0, 1.4, 0.45)), 0.4)]
    for j in range(config.fdm_pick(7, 0)):  # flutes on the pillar (FDM: plain shaft)
        a = 2 * math.pi * j / 7
        gops.append(("sub", Cone((7.0 + 1.2 * math.cos(a), 6.0 + 1.2 * math.sin(a), H), (7.0 + 1.15 * math.cos(a), 6.0 + 1.15 * math.sin(a), H + 3.6), 0.2), 0.05))
    rr_ = config.fdm_pick(0.17, 0.27)
    for cx, cy, yaw in ((2.5, 9.0, 0.3), (-9.5, 1.0, 1.3), (9.0, -3.0, -0.5), (-2.5, -10.0, 0.1)):  # wind ripples in the sand
        for k in range(4):
            pts_r = []
            for t in np.linspace(-1.6, 1.6, 9):
                u = np.array([t, 0.75 * k + 0.15 * math.sin(2.2 * t + k)])
                c_, s_ = math.cos(yaw), math.sin(yaw)
                pts_r.append(np.array([cx + c_ * u[0] - s_ * u[1], cy + s_ * u[0] + c_ * u[1], H + 0.02]))
            for q0, q1 in zip(pts_r[:-1], pts_r[1:]):
                if np.hypot(q1[0], q1[1]) < 11.2:
                    gops.append(("add", Cone(q0, q1, rr_, rr_), 0.08))
    for cx, cy, n_ in ((-3.0, 8.4, 9), (7.4, -5.8, 7), (-8.4, -5.0, 6)):  # coin piles: a stack and a spill
        gops.append(("add", Ellipsoid((cx, cy, H + 0.15), (1.1, 1.1, 0.45)), 0.3))
        for k in range(4):
            gops.append(("add", Cone((cx + 0.05 * k, cy, H + 0.35 + 0.22 * k), (cx + 0.05 * k, cy, H + 0.45 + 0.22 * k), 0.42, 0.42), 0.02))
        for _ in range(n_):
            a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0.9, 1.7)
            q = (cx + r * math.cos(a), cy + r * math.sin(a))
            gops.append(("add", Cone((q[0], q[1], H + 0.05), (q[0], q[1], H + 0.2), 0.36, 0.36), 0.04))
    for _ in range(9):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(6.0, 10.5)
        gops.append(("add", Cone((r * math.cos(a), r * math.sin(a), H - 0.1), (r * math.cos(a), r * math.sin(a), H + 0.25), 0.42, 0.42), 0.05))
    gf = field_from_ops(gops, config.vox(0.08), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    fig = (gf.to_manifold() + m_body).scale((SCALE, SCALE, SCALE))
    R50, H50, _ = base_dims(META["diam"])
    fig = fig.translate((0.0, 0.0, H50 - SCALE * H))
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + fig


def _frame_z_(z):
    z = _n(z)
    x = _n(np.cross((0.3, 0.1, 1.0) if abs(z[2]) < 0.9 else (1.0, 0, 0), z))
    return np.stack([x, np.cross(z, x), z], 1)


def measure_height(m):
    """Crown of the head above the base top (raised dagger excluded)."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lamia.py",
#  "items": [
#   {"id": "detail:lamia", "name": "Lamia", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/lamia.jpg", "hp": 97, "armor_class": 13, "challenge": 4.0, "stat_block": "Lamia (SRD 5.1)", "engraved": "HP 97",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["abyss", "desert", "grassland", "hills"],
#     "features": ["circlet", "lion body", "long hair", "tail", "woman's torso"],
#     "gear": ["dagger", "jewellery", "sash"],
#     "origin": ["greek", "roman"],
#     "pose": ["prowling, dagger raised, beckoning"],
#     "race": ["lamia"],
#     "role": ["deceiver"],
#     "weapons": ["claws", "dagger"]}}
#  ]}
# ///

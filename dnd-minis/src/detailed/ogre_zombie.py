"""Ogre Zombie, Large, 50 mm base: the rotting corpse of an ogre shambling out of the open grave it clawed
its way from, hunched and lopsided, dragging a huge uprooted tree-limb club by the haft so its root ball
ploughs a furrow, its left forearm snapped and dangling, its jaw lolling off one hinge, flesh torn open
over its ribs, spine and gut, grave soil caked on it.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), scaled to Large and heavy:
a sagging gut, a hunch, thick limbs, big flat feet. Head: the Ogre's head (`ogre.head_ops`) tilted on a
broken neck. Its mouth gapes, its jaw lolls twisted off one hinge, its teeth are rotted, broken and some
missing, the left eye has rotted out of an empty socket, and skin has sloughed away in peeling flaps. Rot:
the chest is torn open at the front over curved ribs and the sternum, the lower back is laid open over the
spine and ribs, and the gut is split with loops of entrails sagging out. All the wounds have ragged flesh
edges. The left forearm is snapped: its lower half kinks at a sharp angle from a swollen break, a
splintered bone drives out through torn skin, and the slack hand dangles with loosely curled fingers.
Clothing: a tattered loincloth of torn hide strips on a rope belt, and shirt rags hanging from a hide
shoulder scrap. Grave soil is caked on the shoulders and legs. Club: an uprooted tree limb, knotted, ending
in a lumpy root ball of soil clods with roots twisting out and trailing, resting on the ground.

Base (earth): churned graveyard soil. A leaning, round-topped headstone (`_disc`) with a carved skull,
epitaph lines, a crack, a broken shoulder and a plinth. A broken picket fence with posts and caps, rails
and pointed pickets, one picket snapped and fallen. The open grave it climbed from: a heaped rim of dug
earth round the pit, a spoil heap and a broken coffin board. Ridges of turned soil either side of the
club's furrow, and grave clods.

Engraved HP 85 (SRD 5.1 Ogre Zombie).

Conventions: millimetres, Z up, the zombie faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.bone_devil import _frame_z
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import arm_ops, fist_ops, leg_ops, solve_pose, torso_ops
from detailed.ogre import head_ops as ogre_head_ops
from detailed.parts import bezier_tube_ops

META = {"name": "Ogre Zombie", "diam": 50.0, "size": "L", "height": 50.0, "color": (128, 136, 110)}
TAGS = {"category": "monster", "race": "ogre zombie", "creature_type": "undead", "role": "brute",
        "weapons": ["club"], "gear": ["club", "loincloth"], "armor": "none",
        "features": ["rotting", "exposed ribs", "broken arm", "slack jaw"], "pose": "shambling, dragging a club"}
HEAD_TOP = None


def _disc(c, R, r, t):
    """Flat round slab (axis = local y of R): the round top of a headstone."""
    c = np.asarray(c, float)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = np.stack([X - c[0], Y - c[1], Z - c[2]], -1) @ R
        return np.maximum(np.hypot(d[..., 0], d[..., 2]) - r, np.abs(d[..., 1]) - t)
    e = r + 0.5
    return Func(fn, c - e, c + e)


def build(seed=1085):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.7, "pelvis": (0.0, 1.0, Z(19.0)), "pelvis_rot": (8, 0, 10), "chest_rot": (26, -8, 6),
            "head_rot": (-6, 24, -10), "span_mul": 1.2, "head_scale": 0.9, "leg_mul": 0.88,
            "ankle": {-1: (-5.0, 4.0, Z(3.4)), 1: (5.2, -4.0, Z(3.4))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.25, -1.0, 0.0)},
            "knee_pole": {-1: (-0.4, -1.0, 0.0), 1: (0.4, -1.0, 0.0)},
            "hand": {-1: (-10.0, 2.0, Z(16.0)), 1: (9.4, -1.0, Z(11.0))},
            "elbow_pole": {-1: (-1.0, 0.6, 0.0), 1: (0.8, 0.6, -0.4)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=1.4, chest_mul=1.35)
    ops += [("add", Ellipsoid(Pc((0, 1.2, 1.8)), np.array([3.8, 2.4, 2.4]) * s, Rc), 1.0),  # hunch
            ("add", Ellipsoid(Pc((0, -1.4, -2.6)), np.array([3.3, 2.8, 2.6]) * s, Rc), 1.0)]  # sagging gut
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.3, bare_forearm=False)
        ops += leg_ops(J, sx, trouser=1.35)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        sd = np.cross(tf, (0, 0, 1))
        fc = np.array([an[0], an[1], Z(1.2)]) + tf * 1.8
        ops += [("add", Cone(an + np.array([0, 0, 0.6]), fc, 2.0, 1.8), 0.6),
                ("add", Ellipsoid(fc + tf * 0.8, (2.0, 3.2, 1.1), np.stack([sd, tf, np.array([0, 0, 1.0])], 1)), 0.5)]
        for a in (-1.0, -0.33, 0.33, 1.0):
            q = fc + tf * 3.6 + sd * a * 1.2
            ops.append(("add", Sphere(q + np.array([0, 0, -0.3]), 0.65), 0.3))
    # the club hand
    gh = J[("hand", -1)]
    cax = _n(np.array([-0.3, 0.9, -0.45]))  # club runs back and down from the fist
    fb, fd = fist_ops(gh, -cax, _n(np.array([-1.0, 0.0, 0.3])), s=s * 1.05, rh=1.1)
    ops += fb
    det += fd
    # limp left hand: a hanging open paw
    # the left forearm snapped: the lower half hangs at a sharp angle from the break, the hand dangling slack
    wl = J[("wrist", 1)]
    el_ = J[("elbow", 1)]
    brk = el_ + (wl - el_) * 0.55
    w2 = brk + _n(np.array([0.55, -0.75, -0.35])) * 4.2  # the lower forearm kinks forward and out
    ops += [("add", Cone(brk, w2, 1.25, 1.0), 0.35)]
    ops += [("add", Ellipsoid(brk, (1.55, 1.55, 1.3)), 0.4)]  # swollen break
    hd_ = _n(np.array([0.2, -0.25, -1.0]))
    ops += [("add", Ellipsoid(w2 + hd_ * 1.3, (1.25, 0.7, 1.5), _frame_z(hd_)), 0.5)]  # slack palm hanging down
    sdh = _n(np.cross(hd_, (0, 1.0, 0)))
    for j in range(4):
        q = w2 + hd_ * 2.4 + sdh * 0.55 * (j - 1.5)
        q2 = q + hd_ * 1.0 + np.array([0, -0.35, 0])
        ops.append(("add", Cone(q, q2, 0.48, 0.42), 0.12))
        ops.append(("add", Cone(q2, q2 + hd_ * 0.8 + np.array([0, 0.25, -0.1]) * (1 + 0.3 * j), 0.42, 0.36), 0.08))  # loosely curled fingers
    ops.append(("add", Cone(w2 + hd_ * 0.6 - sdh * 1.0, w2 + hd_ * 1.6 - sdh * 1.5, 0.5, 0.42), 0.15))  # thumb
    # ---- head on a broken neck, jaw slack
    hR = J["Rh"]
    hc = J["head"]
    hb, hd, hinfo = ogre_head_ops(hc, hR, s=1.05)
    ops += hb
    det += hd
    # ---- the uprooted tree-limb club
    rhh = 1.1
    tip = gh + cax * 13.0  # short enough that the root ball stays clear of the base rim
    tip[2] = Z(2.9)  # the root ball rests on the soil instead of being sliced off by it
    cpts = [gh + (tip - gh) * t + np.array([0.4 * math.sin(t * 7), 0.0, 0.3 * math.sin(t * 5)]) for t in np.linspace(-0.08, 1.0, 16)]
    for i in range(len(cpts) - 1):
        r0 = rhh + 1.0 * i / 15
        ops.append(("add", Cone(cpts[i], cpts[i + 1], r0, r0 + 1.0 / 15), 0.2))
    for j in range(5):  # knots
        q = cpts[3 + 2 * j]
        ops.append(("add", Sphere(q + rng.normal(size=3) * 0.4, 1.0 + 0.1 * j), 0.4))
    # the root ball: a lumpy clot of roots and soil, roots twisting out of it and trailing behind
    rb_ = tip + cax * 1.2
    ops.append(("add", Ellipsoid(rb_, (2.9, 3.1, 2.5), _frame_z(cax)), 0.6))
    for _ in range(7):
        ops.append(("add", Sphere(rb_ + rng.normal(size=3) * np.array([1.6, 1.6, 1.0]), rng.uniform(1.0, 1.5)), 0.6))  # clods
    for j in range(8):
        d = _n(rng.normal(size=3) * 0.8 + cax * 0.9 + np.array([0, 0, -0.2]))
        r0 = rb_ + d * 2.0
        r2 = r0 + d * rng.uniform(2.5, 4.0) + np.array([0, 0, -1.2])
        r2[2] = max(r2[2], Z(0.4))
        ops += bezier_tube_ops(r0, (r0 + r2) / 2 + rng.normal(size=3) * 0.6, r2, 0.75, rf(0.42), n=8, k=0.06)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(50.0)), h)
    f.apply_ops(ops)
    # ---- rotting, blotchy hide
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.7
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    n1, n2 = Noise3(2.0, seed), Noise3(0.6, seed + 1)
    f.d[band] = (f.d[band] + 0.18 * n1(Xb, Yb, Zb) + 0.05 * n2(Xb, Yb, Zb)).astype(np.float32)
    for op, p, k in det:
        f.apply(p, op, k)
    # slack, lolling jaw
    Pj = lambda q: hc + hR @ (np.asarray(q, float) * 1.05)  # noqa: E731
    jaw_drop = np.array([0.35, -0.2, -0.9])  # the jaw hangs slack and twisted off one hinge
    f.sub(Ellipsoid(Pj((0, -2.75, -1.75)), (1.7, 1.2, 1.05), hR), k=0.2)  # gaping mouth
    f.add(Ellipsoid(Pj(np.array([0, -2.1, -3.2]) + jaw_drop), (1.8, 1.5, 0.75), hR @ rot_matrix(-14, 10, 0)), k=0.35)  # lolling jaw
    trng = np.random.default_rng(seed + 9)
    for j in range(7):  # rotted, broken, uneven teeth: some missing
        if j in (2, 5):
            continue
        x = -1.2 + 0.4 * j
        ln = trng.uniform(0.35, 0.7)
        q = Pj((x, -3.3 + 0.15 * abs(x), -1.05))
        f.add(Cone(q, q + hR @ np.array([trng.uniform(-0.1, 0.1), -0.05, -ln]), config.fdm_pick(0.3, 0.5), rf(0.26)), k=0.04)  # upper
        if j % 2 == 0:
            q = Pj(np.array([x * 1.05, -3.2 + 0.15 * abs(x), -2.25]) + jaw_drop * 0.9)
            f.add(Cone(q, q + hR @ np.array([0, -0.05, ln * 0.8]), config.fdm_pick(0.3, 0.5), rf(0.26)), k=0.04)  # lower
    f.sub(Sphere(Pj((1.3, -3.0, 0.2)), 0.8), k=0.12)  # the left eye rotted out: an empty socket
    f.sub(Ellipsoid(Pj((1.3, -2.8, 0.2)), (0.45, 0.6, 0.45), hR), k=0.08)  # deep into the skull
    for o, nv in ((Pj((-2.5, -1.9, -1.1)), hR @ np.array([-1.0, -0.6, 0.0])), (Pj((1.6, -1.0, 2.0)), hR @ np.array([0.5, -0.2, 1.0]))):
        tp = f.surface_point(hc, _n(o - hc), t_max=8.0)
        if tp is None:
            continue
        nv = _n(nv)
        f.sub(Ellipsoid(tp, (1.0, 0.8, 0.35), _frame_z(nv)), k=0.15)  # skin sloughed away
        cu = _n(np.cross(nv, (0, 0, 1.0)))
        f.add(Box(tp + cu * 1.1 + nv * 0.5, np.array([0.7, 0.45, 0.9]), 0.4, _frame_z(_n(nv + cu * 0.8))), k=0.1)  # a peeling flap curling away
    # ---- torn wounds: the chest torn open at the front (ribs and sternum), the lower back laid open (spine and
    # ribs), the gut split with entrails spilling out
    fwd = Rc @ np.array([0, -1.0, 0])
    back = -fwd
    upc = Rc @ np.array([0, 0, 1.0])
    for (o, d, rr, kind) in ((Pc((1.0, -1.0, 0.8)), _n(Rc @ np.array([0.25, -1.0, 0.0])), (2.4, 2.8), "ribs"),
                             (Pc((0.0, 1.2, -1.2)), _n(Rc @ np.array([0.0, 1.0, 0.15])), (2.0, 3.0), "spine"),
                             (Pc((-0.6, -2.6, -2.2)), _n(Rc @ np.array([-0.15, -1.0, 0.05])), (2.2, 2.0), "gut")):
        tp = f.surface_point(o, d, t_max=14.0)
        if tp is None:
            continue
        Fz = _frame_z(d)
        if abs(Fz[:, 1] @ upc) < abs(Fz[:, 0] @ upc):
            Fz = Fz[:, [1, 0, 2]] * np.array([1, -1, 1])
        f.sub(Ellipsoid(tp, (rr[0], rr[1], 2.1), Fz), k=0.35)
        if kind in ("ribs", "spine"):
            for j in range(4):  # curved rib bars across the hole
                y = (-1.35 + 0.9 * j) * rr[1] / 2.8
                pts = [tp - d * (1.1 - 0.5 * u * u) + Fz[:, 0] * (u * rr[0] * 1.15) + Fz[:, 1] * y for u in np.linspace(-1, 1, 5)]
                for p0, p1 in zip(pts[:-1], pts[1:]):
                    f.add(Cone(p0, p1, 0.55, 0.55), k=0.1)
        if kind == "ribs":
            f.add(Cone(tp - d * 0.9 + Fz[:, 1] * rr[1] * 0.95, tp - d * 0.9 - Fz[:, 1] * rr[1] * 0.95, 0.75, 0.65), k=0.15)  # sternum
        if kind == "spine":
            for j in range(5):  # vertebrae down the middle with their spinous processes
                q = tp - d * 0.9 + Fz[:, 1] * (-2.2 + 1.1 * j) * rr[1] / 3.0
                f.add(Ellipsoid(q, (0.9, 0.55, 0.6), Fz), k=0.1)
                f.add(Cone(q, q + d * 0.9, 0.42, 0.34), k=0.08)
        if kind == "gut":
            erng = np.random.default_rng(seed + 5)
            for j in range(4):  # loops of entrails sagging out of the wound
                a0 = tp - d * 0.6 + Fz[:, 0] * (-1.0 + 0.7 * j)
                a2 = a0 + np.array([erng.uniform(-0.6, 0.6), -0.6, -3.0 - 1.2 * j])
                a1 = (a0 + a2) / 2 + d * 2.2
                f.apply_ops(bezier_tube_ops(a0, a1, a2, 0.95, 0.85, n=10, k=0.05))
            f.add(Ellipsoid(tp - d * 0.2 - upc * 0.4, (1.4, 1.1, 0.9), Fz), k=0.3)  # bulging coil in the wound
        for j in range(8):  # ragged flesh edge
            a = 2 * math.pi * j / 8
            q = tp + (Fz[:, 0] * math.cos(a) * rr[0] + Fz[:, 1] * math.sin(a) * rr[1]) * 1.05
            f.add(Ellipsoid(q, (0.75, 0.6, 0.45), Fz), k=0.25)
    # splintered bone driven out through the skin at the break, with torn skin round it
    bd = _n(np.cross(wl - el_, (0, 0, 1)) + np.array([0, -0.6, 0.6]))
    f.sub(Ellipsoid(brk + bd * 1.2, (0.9, 0.9, 0.6), _frame_z(bd)), k=0.2)
    f.add(Cone(brk, brk + bd * 3.4, 0.75, rf(0.4)), k=0.15)  # the broken radius
    f.add(Cone(brk + bd * 2.6, brk + bd * 3.4 + _n(np.cross(bd, (0, 0, 1))) * 0.5, rf(0.45), rf(0.4)), k=0.05)  # splinter
    for a in range(5):
        dv = _frame_z(bd) @ np.array([math.cos(a * 1.25), math.sin(a * 1.25), 0])
        f.add(Ellipsoid(brk + bd * 1.5 + dv * 1.0, (0.55, 0.45, 0.35), _frame_z(dv + bd * 0.5)), k=0.15)  # ragged skin
    # ---- rotted loincloth on a rope belt, hide shoulder scrap
    pel = J["pelvis"]
    up = Rp @ np.array([0, 0, 1.0])
    f.add(Torus(pel + up * 1.2, up, 2.9 * s, 0.55), k=0.2)
    crng = np.random.default_rng(seed + 3)
    for j in range(9):  # tattered loincloth: strips of rotted hide hanging round the hips, torn ragged
        a = -math.pi * 0.5 + j * math.pi / 4 + crng.uniform(-0.1, 0.1)
        d = Rp @ np.array([math.sin(a), -math.cos(a), 0])
        if abs(d @ (Rp @ np.array([1.0, 0, 0]))) > 0.8:
            continue
        tg = _n(np.cross(up, d))
        top_ = pel + up * 0.9 + d * 2.8 * s
        ln = crng.uniform(3.5, 6.0)
        Rk = np.stack([tg, d, up], 1)
        f.add(Box(top_ - up * ln / 2 + d * 0.35, np.array([crng.uniform(0.9, 1.4), 0.5, ln / 2]), 0.45, Rk), k=0.25)
        for q_ in (-0.6, 0.5):
            f.sub(Sphere(top_ - up * (ln + 0.2) + tg * q_ + d * 0.35, crng.uniform(0.5, 0.75)), k=0.05)  # torn end
    sh = J[("sh", -1)]
    f.add(Ellipsoid(sh + np.array([0, 0.2, 0.6]), (3.2, 2.8, 1.0), _frame_z(np.array([-0.5, 0.2, 1.0]))), k=0.5)
    for j in range(5):  # rags of a shirt hanging from the shoulder scrap across the chest and back
        q = sh + np.array([0.9 * j - 0.6, 0.6 * ((-1) ** j), 0.2])
        dn = _n(np.array([0.25 + 0.1 * j, 0.0, -1.0]))
        ln = 3.0 + 0.8 * (j % 3)
        f.add(Box(q + dn * ln / 2, np.array([0.8, 0.5, ln / 2]), 0.45, _frame_z(dn) @ rot_matrix(0, 0, 25 * j)), k=0.3)
    for o_, n_ in ((sh, 9), (J[("sh", 1)], 7)):  # grave soil caked on the shoulders
        for _ in range(n_):
            d = _n(rng.normal(size=3) * np.array([0.7, 0.7, 0.4]) + np.array([0, 0, 1.0]))
            tp = f.surface_point(o_, d, t_max=8.0)
            if tp is not None:
                f.add(Ellipsoid(tp, rng.uniform(0.6, 1.1, 3) * np.array([1, 1, 0.7]), _frame_z(d)), k=0.35)
    # clinging grave soil clods on the legs and feet
    for sx in (-1, 1):
        for _ in range(4):
            o = J[("ankle", sx)] + np.array([0, 0, rng.uniform(0.5, 4.0)])
            d = _n(rng.normal(size=3) * np.array([1, 1, 0.3]))
            tp = f.surface_point(o, d, t_max=6.0)
            if tp is not None:
                f.add(Sphere(tp, rng.uniform(0.6, 0.9)), k=0.3)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc, (0, 0, 1), t_max=8.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- graveyard: a broken headstone, a split fence post, grave clods
    # a leaning, round-topped headstone: carved skull and epitaph lines, a crack and a broken shoulder
    Rh_ = rot_matrix(-12, 6, 30)
    hs_c = np.array([12.0, 12.0, Z(3.5)])
    HS = lambda q: hs_c + Rh_ @ np.asarray(q, float)  # noqa: E731
    gops = [("add", Box(hs_c, np.array([3.6, 0.9, 3.4]), 0.4, Rh_), 0.0),
            ("add", _disc(HS((0, 0, 3.4)), Rh_, 3.55, 0.9), 0.1),  # rounded top
            ("sub", Box(HS((0, 0, 9.0)), np.array([5.0, 3.0, 2.0]), 0.1, Rh_), 0.05),
            ("sub", Ellipsoid(HS((2.9, 0, 5.4)), (2.4, 2.0, 2.2), Rh_), 0.2),  # broken shoulder
            ("add", Box(HS((0, 0, -3.3)), np.array([4.2, 1.5, 0.6]), 0.3, Rh_), 0.2)]  # plinth
    gops += [("add", Ellipsoid(HS((-0.3, -0.85, 3.4)), (1.0, 0.35, 1.1), Rh_), 0.1),  # skull relief
             ("sub", Sphere(HS((-0.7, -1.2, 3.55)), 0.32), 0.04), ("sub", Sphere(HS((0.1, -1.2, 3.55)), 0.32), 0.04)]
    for j, w in enumerate((2.4, 2.0, 2.2, 1.4)):  # epitaph lines
        gops.append(("sub", Box(HS((-0.2, -0.95, 1.4 - 0.9 * j)), np.array([w, 0.15, 0.2]), 0.08, Rh_), 0.02))
    gops.append(("sub", Cone(HS((1.4, -0.95, 4.6)), HS((0.4, -0.95, 0.6)), 0.2, 0.18), 0.02))  # crack
    # a broken picket fence: posts, rails and pointed pickets, one picket snapped and fallen
    Rf = rot_matrix(0, 0, -60)
    fp = np.array([-15.0, -9.0, Z(0.0)])
    FP = lambda q: fp + Rf @ np.asarray(q, float)  # noqa: E731
    for x in (0.0, 6.0):
        gops.append(("add", Box(FP((x, 0, 4.2)), np.array([0.75, 0.75, 4.2]), 0.2, Rf @ rot_matrix(4, -5, 0)), 0.0))  # posts
        gops.append(("add", Ellipsoid(FP((x, 0, 8.6)), (0.95, 0.95, 0.45), Rf), 0.1))  # post caps
    for zz in (2.6, 6.2):
        gops.append(("add", Box(FP((3.0, 0.75, zz)), np.array([3.4, config.fdm_pick(0.3, 0.55), 0.5]), 0.15, Rf), 0.05))  # rails
    for j, x in enumerate((1.4, 2.6, 3.8, 5.0)):
        if j == 2:
            continue
        hgt = 7.2 - 0.4 * j
        gops += [("add", Box(FP((x, 1.15, hgt / 2)), np.array([0.5, config.fdm_pick(0.3, 0.55), hgt / 2]), 0.15, Rf), 0.03),
                 ("add", Cone(FP((x, 1.15, hgt)), FP((x, 1.15, hgt + 0.9)), 0.5, rf(0.35)), 0.05)]  # pointed tops
    gops += [("add", Box(FP((3.4, 3.0, 0.4)), np.array([0.5, 3.2, config.fdm_pick(0.3, 0.55)]), 0.12, Rf @ rot_matrix(0, 0, 18)), 0.05),  # fallen picket
             ("add", Box(FP((3.8, 1.15, 1.2)), np.array([0.5, config.fdm_pick(0.3, 0.55), 1.2]), 0.12, Rf), 0.03)]  # its snapped stump
    # the open grave it climbed from: a heaped rim of dug earth round a dark pit, a broken coffin board
    gc = np.array([3.0, 15.5, Z(0.0)])
    Rg = rot_matrix(0, 0, 10)
    gops += [("add", Ellipsoid(gc, (7.0, 4.0, 1.9), Rg), 0.6),
             ("sub", Ellipsoid(gc + np.array([0, 0, 1.0]), (5.2, 2.4, 2.6), Rg), 0.4),
             ("add", Ellipsoid(gc + Rg @ np.array([-6.0, 3.0, 0.4]), (2.6, 1.8, 1.4), Rg), 0.6),  # spoil heap
             ("add", Box(gc + Rg @ np.array([1.5, 0.6, 0.9]), np.array([2.6, 0.45, config.fdm_pick(0.25, 0.55)]), 0.1, Rg @ rot_matrix(25, 0, 15)), 0.05)]  # board
    # the furrow the dragged root ball has ploughed: two low ridges of turned soil either side of its track
    t0 = np.array([tip[0], tip[1], Z(0.0)])
    tdir = _n(np.array([gh[0] - tip[0], gh[1] - tip[1], 0.0]))
    tside = np.array([-tdir[1], tdir[0], 0.0])
    for sg in (-1, 1):
        for j in range(5):
            q = t0 + tdir * (-1.5 - 2.0 * j) + tside * sg * 2.6
            if np.hypot(q[0], q[1]) < R_top - 2.5:
                gops.append(("add", Ellipsoid(q, (1.4, 1.1, 0.6), rot_matrix(0, 0, math.degrees(math.atan2(tdir[1], tdir[0])))), 0.4))
    for _ in range(10):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(8.0, 20.0)
        gops.append(("add", Ellipsoid((r * math.cos(a), r * math.sin(a), Z(0.0)), (rng.uniform(0.8, 1.6), rng.uniform(0.7, 1.3), 0.6)), 0.3))
    ground = field_from_ops(gops, config.vox(0.12), pad=0.8)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ogre_zombie.py",
#  "items": [
#   {"id": "detail:ogre_zombie", "name": "Ogre Zombie", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/ogre_zombie.jpg", "hp": 85, "armor_class": 8, "challenge": 2.0, "stat_block": "Ogre Zombie (SRD 5.1)", "engraved": "HP 85",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["bludgeoning"],
#     "environment": ["ruins", "shadowfell", "temple", "tomb"],
#     "features": ["broken arm", "exposed ribs", "rotting", "slack jaw"],
#     "gear": ["club", "loincloth"],
#     "immunity": ["poison"],
#     "pose": ["shambling, dragging a club"],
#     "race": ["ogre zombie"],
#     "role": ["brute"],
#     "weapons": ["club"]}}
#  ]}
# ///

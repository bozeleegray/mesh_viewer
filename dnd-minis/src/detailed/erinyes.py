"""Erinyes, Medium, 25 mm base: a fallen, avenging warrior-devil in plate, striding forward with her
longsword raised high to cut down, a coil of rope in her other hand, great feathered wings spread wide
behind her and long hair streaming back, on a broken stone floor.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), slender.
Armour: a ridged breastplate with a gorget rim and a rolled lower edge set with rivets, riveted layered
pauldrons, couters and vambraces; a belt with a buckle, two overlapping riveted tasset lames over each
hip, and a cloth tabard hanging front and back from the belt with swallow-tail notched hems; cuisses,
poleyns with side fans, shaped greaves (shin ridge, calf swell, flared lower edge) and sabatons of four
lames with a pointed toe over the boots (`human.boot_ops`). Head: a stern face with deeper sockets, high
cheekbones and lips, small backswept horns tapering to points, a circlet with a gem and a small spike,
long hair parted down the middle and streaming back in 13 fine locks. Sword: the arming sword from
`parts.sword_ops` gripped in the raised fist (`human.fist_ops`), with a tapered point and a deeper
fuller on each face. Rope: a coil of five thin loops in the left fist, its trailing end running to a
lasso loop with a slip knot lying open on the floor. Wings: raised high in a dramatic arc on a jointed
arm (shoulder, elbow, wrist), with six primaries fanning from the hand into separate feathers, seven
secondaries along the trailing edge, tertials and a row of coverts, each feather a flat vane of even
thickness.

Base (flagstone): broken flagstones and rubble.

Engraved HP 153 (SRD 5.1 Erinyes).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere, field_from_ops, frame, rot_matrix
from detailed.bone_devil import _frame_z
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import arm_ops, boot_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops, sword_ops

META = {"name": "Erinyes", "diam": 25.0, "size": "M", "height": 25.0, "color": (110, 100, 120)}
TAGS = {"category": "monster", "race": "erinyes", "creature_type": "fiend", "role": "avenger",
        "weapons": ["longsword", "rope of entanglement"], "gear": ["rope"], "armor": "plate",
        "features": ["feathered wings", "plate armour", "small horns", "long hair"], "pose": "striding, sword raised"}
HEAD_TOP = None


def build(seed=1153):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.092, 0.099))
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.95, "pelvis": (0.0, 0.8, Z(13.6)), "pelvis_rot": (4, 0, -10), "chest_rot": (2, 0, -14),
            "head_rot": (-6, 0, 14), "span_mul": 0.9, "head_scale": 1.02,
            "ankle": {-1: (-2.0, -3.2, Z(1.6)), 1: (2.0, 4.4, Z(1.6))},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "hand": {-1: (-5.2, -2.0, Z(25.0)), 1: (4.6, -2.8, Z(12.6))},
            "elbow_pole": {-1: (-1.0, 0.5, -0.4), 1: (0.8, 0.4, -0.6)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=-0.4, chest_mul=0.95)
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.0, bare_forearm=False)
        ops += leg_ops(J, sx, trouser=0.95)
        bb, bd = boot_ops(J, sx, cuff=False, top=0.5, ground=H)
        ops += bb
        det += bd
    hb, hd, P = head_ops(J, ears=False, hair="short", jaw=0.92)
    ops += hb
    det += hd
    # ---- sword raised in the right fist, rope coil in the left
    sh = J[("hand", -1)]
    sax = _n(np.array([0.35, -0.55, 1.0]))  # blade direction
    fb, fd = fist_ops(sh, -sax, _n(np.array([-1.0, 0.3, 0.2])), s=0.95, rh=0.45)
    ops += fb
    det += fd
    tip = sh + sax * (2.2 + 9.0)
    tip_b = tip - sax * 1.7  # the stock blade stops short; a tapered point is added to reach `tip`
    ops += sword_ops(tip_b, -sax, blade_len=9.0 - 1.7, spin=40.0)
    u_, v_, w_ = frame(-sax)
    Rs = np.stack([u_, v_, w_], 1) @ rot_matrix(0, 0, 40.0)
    T = max(0.5, config.min_feature() / 2 + 0.2)
    sword_det = [("add", Ellipsoid(tip_b - sax * 0.9, (0.95, T, 2.3), Rs), 0.1),  # tapering to a point
                 ("add", Cone(tip_b + sax * 0.6, tip, rf(0.45), rf(0.15)), 0.1)]
    for sg in (-1, 1):  # a deeper fuller down each face, running out before the point
        a0 = tip_b - sax * 0.2 + Rs[:, 1] * sg * (T + 0.1)
        a1 = tip_b - sax * 6.6 + Rs[:, 1] * sg * (T + 0.1)
        sword_det.append(("sub", Cone(a0, a1, config.fdm_pick(0.28, 0.3), config.fdm_pick(0.3, 0.32)), 0.06))
    rh_ = J[("hand", 1)]
    fb, fd = fist_ops(rh_, np.array([0, 0, 1.0]), _n(np.array([1.0, 0.3, 0])), s=0.95, rh=0.36)
    ops += fb
    det += fd
    rope_r = rf(0.27)
    for j in range(5):  # a looped coil of thin rope hanging from the fist
        c = rh_ + np.array([0.3 + 0.08 * j, -0.12 * j + 0.2, -2.0 - 0.06 * j])
        ops.append(("add", Torus(c, (1.0, 0.14 * (j - 2), 0.06 * (j - 2)), 1.75 + 0.05 * (j % 2), rope_r), 0.06))
    lasso_c = np.array([5.6, -7.6, Z(0.35)])
    end_ = lasso_c + np.array([-1.0, 1.25, 0.0])
    ops += bezier_tube_ops(rh_ + np.array([0.3, 0.0, -3.8]), rh_ + np.array([1.4, -2.0, -8.0]), end_ + np.array([0, 0, 0.1]),
                           rope_r, rope_r, n=14, k=0.08)  # trailing end to the ground
    ops.append(("add", Torus(lasso_c, (0, 0, 1.0), 1.6, rope_r), 0.08))  # the lasso loop lying open on the floor
    ops.append(("add", Ellipsoid(end_, (0.55, 0.55, 0.45)), 0.1))  # its slip knot
    # ---- wings: raised high in a dramatic arc, primaries spread into separate feathers
    wing_ops = []
    t_f = config.fdm_pick(0.36, 0.55)
    for sx in (-1, 1):
        root = Pc((sx * 1.4, 1.6, 1.6))
        elbow = root + np.array([sx * 3.1, 1.8, 2.7])
        wrist = elbow + np.array([sx * 2.3, 0.7, 5.2])
        wtip = wrist + np.array([sx * 0.4, 0.1, 4.4])
        wing_ops += bezier_tube_ops(root, root + np.array([sx * 1.4, 1.4, 0.4]), elbow, rf(0.75), rf(0.55), n=8, k=0.2)
        wing_ops += bezier_tube_ops(elbow, (elbow + wrist) / 2 + np.array([sx * 0.4, 0, 0]), wrist, rf(0.55), rf(0.45), n=8, k=0.15)
        wing_ops += bezier_tube_ops(wrist, (wrist + wtip) / 2 + np.array([sx * 0.25, 0, 0]), wtip, rf(0.45), rf(0.3), n=8, k=0.12)
        nrm = _n(np.cross(elbow - root, wrist - elbow) * sx)
        if nrm[1] < 0:
            nrm = -nrm
        def feather(a, d, L, w, kk=0.12):
            d = _n(d - nrm * (d @ nrm))
            x = _n(np.cross(nrm, d))
            Fm = np.stack([x, nrm, d], 1)
            return ("add", Box(a + d * L * 0.5, (w, t_f, L * 0.5), t_f * 0.95, Fm), kk)  # flat vane of even thickness
        out_dn = _n(np.array([sx * 0.9, 0.25, -1.0]))
        hdir = _n(wtip - wrist)
        for j in range(6):  # primaries fanning from the hand, longest at the tip, separate at their ends
            t = 0.12 + 0.88 * j / 5
            a = wrist + (wtip - wrist) * t
            d = _n(out_dn * (1 - j / 5) * 1.1 + hdir * (j / 5) + np.array([sx * 0.5, 0, 0]))
            wing_ops.append(feather(a, d, 5.2 + 0.45 * j, 0.62))
        for j in range(7):  # secondaries along the forearm, the trailing edge
            t = j / 6
            a = elbow + (wrist - elbow) * t
            d = _n(out_dn + np.array([0, 0, -0.25 * (1 - t)]) - np.array([sx * 0.35 * (1 - t), 0, 0]))
            wing_ops.append(feather(a, d, 4.3 + 0.4 * t, 0.68))
        for j in range(3):  # tertials near the body
            a = root + (elbow - root) * (0.35 + 0.3 * j)
            wing_ops.append(feather(a, _n(np.array([sx * 0.3, 0.3, -1.0])), 3.2 + 0.3 * j, 0.66))
        for seg in ((root, elbow), (elbow, wrist), (wrist, wtip)):  # a row of coverts over the bones
            for t in np.linspace(0.12, 0.88, 3):
                a = seg[0] + (seg[1] - seg[0]) * t
                wing_ops.append(feather(a - out_dn * 0.2, out_dn, 2.1, 0.62, 0.15))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(40.0)), h)
    f.apply_ops(ops + wing_ops)
    for op, p, k in det + sword_det:
        f.apply(p, op, k)
    hs, Rh = J["hs"], J["Rh"]
    rv = rf(0.22)
    # ---- armour: breastplate with a ridge, lower plate edge and rivets, gorget rim, pauldrons
    f.add(Ellipsoid(Pc((0, -0.4, 0.4)), np.array([3.1, 2.25, 2.9]) * s, Rc), k=0.4)
    f.add(Cone(Pc((0, -2.55, 1.6)), Pc((0, -2.4, -1.6)), rf(0.3), rf(0.3)), k=0.2)  # centre ridge
    f.add(Torus(Pc((0, 0.1, 3.1)), Rc @ np.array([0, 0, 1.0]), 1.5 * s, rf(0.3)), k=0.15)  # gorget rim
    edge = [f.surface_point(Pc((0, 0, -2.0)), Rc @ np.array([math.sin(a), -math.cos(a), 0.0]), t_max=6.0)
            for a in np.linspace(0, 2 * math.pi, 19)[:-1]]
    for i, (p0, p1) in enumerate(zip(edge, edge[1:] + edge[:1])):  # the breastplate's rolled lower edge
        if p0 is not None and p1 is not None:
            f.add(Cone(p0, p1, rf(0.36), rf(0.36)), k=0.12)
    for i in (16, 17, 0, 1, 2):  # rivets along it at the front
        if edge[i] is not None:
            f.add(Sphere(edge[i] + Rc @ np.array([0, 0, 0.55]), rv), k=0.05)
    for sx in (-1, 1):
        shp = J[("sh", sx)]
        for j in range(3):
            q = shp + Rc @ np.array([sx * 0.25 * j, 0, 0.75 - 0.55 * j]) * s
            f.add(Ellipsoid(q, np.array([1.55 - 0.1 * j, 1.5, 0.5]) * s, Rc @ _tilt(sx * 22)), k=0.15)
        tp = f.surface_point(shp, Rc @ np.array([sx * 0.4, -0.3, 1.0]), t_max=5.0)
        if tp is not None:
            f.add(Sphere(tp, rv), k=0.05)  # pauldron rivet
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        f.add(Cone(el + (wr - el) * 0.3, wr, 0.85 * s, 0.7 * s), k=0.15)  # vambrace
        f.add(Sphere(el, 0.82 * s), k=0.12)  # couter
        # legs: cuisses, poleyn with a side fan, a shaped greave with shin ridge and calf, sabatons
        hp, kn, an = J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)]
        f.add(Cone(hp + (kn - hp) * 0.25, kn + (hp - kn) * 0.12, 1.25 * s, 1.0 * s), k=0.2)  # cuisse
        f.add(Sphere(kn + np.array([0, -0.35, 0.1]), 0.88 * s), k=0.15)  # poleyn
        sd_ = _n(np.cross(kn - hp, (0, 1.0, 0)))
        sd_ = sd_ if sd_[0] * sx > 0 else -sd_
        f.add(Ellipsoid(kn + sd_ * 0.85 * s, np.array([0.3, 0.85, 0.75]) * s, _frame_y_out(sd_) @ np.array([[0, 1.0, 0], [1.0, 0, 0], [0, 0, 1.0]])), k=0.1)  # side fan
        f.add(Cone(kn + (an - kn) * 0.12, an + (kn - an) * 0.18, 0.98 * s, 0.72 * s), k=0.15)  # greave
        f.add(Ellipsoid(kn + (an - kn) * 0.38 + np.array([0, 0.45, 0]) * s, np.array([1.0, 1.0, 1.6]) * s, _frame_z(an - kn)), k=0.3)  # calf swell
        fr = f.surface_point(kn + (an - kn) * 0.5, (0, -1.0, 0), t_max=4.0)
        if fr is not None:
            ax = _n(an - kn)
            f.add(Cone(fr - ax * 1.8 * s, fr + ax * 1.6 * s, rf(0.3), rf(0.3)), k=0.12)  # shin ridge
        f.add(Cone(an + (kn - an) * 0.16, an + (kn - an) * 0.1, 0.98 * s, 0.98 * s), k=0.06)  # greave's flared lower edge
        tf = J[("toe", sx)]
        tf = _n(np.array([tf[0], tf[1], 0.0]))
        for j in range(4):  # sabaton lames over the top of the foot
            q = np.array([an[0], an[1], H + 1.25 * s - 0.17 * j * s]) + tf * (0.5 + 0.62 * j) * s
            f.add(Ellipsoid(q, np.array([0.95 - 0.06 * j, 0.42, 0.62 - 0.05 * j]) * s, _frame_z((0, 0, 1)) @ _yaw_to(tf)), k=0.06)
        f.add(Ellipsoid(np.array([an[0], an[1], H + 0.45 * s]) + tf * 3.05 * s, np.array([0.55, 0.9, 0.4]) * s, _yaw_to(tf)), k=0.25)  # pointed toe
    # ---- belt with a buckle, plate tassets over the hips, a cloth tabard front and back
    belt = []
    for a in np.linspace(0, 2 * math.pi, 19)[:-1]:
        tp = f.surface_point(Pp((0, 0, 0.9)), Rp @ np.array([math.sin(a), -math.cos(a), 0.0]), t_max=6.0)
        belt.append(tp if tp is not None else None)
    for p0, p1 in zip(belt, belt[1:] + belt[:1]):
        if p0 is not None and p1 is not None:
            f.add(Cone(p0, p1, rf(0.34), rf(0.34)), k=0.1)
    bf = belt[0]
    if bf is not None:
        out = _n(Rp @ np.array([0, -1.0, 0]))
        f.add(Ellipsoid(bf + out * 0.15, (0.75, 0.35, 0.6), _frame_y_out(out)), k=0.08)  # buckle
        f.sub(Ellipsoid(bf + out * 0.5, (0.38, 0.25, 0.28), _frame_y_out(out)), k=0.04)
    tab_t = config.fdm_pick(0.32, 0.55)
    for front in (1, -1):  # tabard panels hanging from the belt, swinging with the stride
        b0 = belt[0] if front == 1 else belt[9]
        if b0 is None:
            continue
        out = _n(Rp @ np.array([0, -1.0 * front, 0]))
        p0 = b0 + out * 0.25
        p2 = p0 + out * 1.6 + np.array([0.2, 0, -7.0])
        p1 = p0 + out * 1.2 + np.array([0, 0, -3.5])
        n = 9
        for i in range(n):
            t0, t1 = i / n, (i + 1) / n
            q0 = (1 - t0) ** 2 * p0 + 2 * (1 - t0) * t0 * p1 + t0 * t0 * p2
            q1 = (1 - t1) ** 2 * p0 + 2 * (1 - t1) * t1 * p1 + t1 * t1 * p2
            dz = _n(q1 - q0)
            x = _n(np.cross(dz, out))
            y = np.cross(dz, x)
            w = 1.45 - 0.1 * t0
            f.add(Box((q0 + q1) / 2, (w, tab_t, np.linalg.norm(q1 - q0) * 0.5 + 0.15), 0.12, np.stack([x, y, dz], 1)), k=0.15)
        dz = _n(p2 - p1)
        x = _n(np.cross(dz, out))
        f.sub(Box(p2 + dz * 0.35, (0.7, 1.5, 0.7), 0.05, np.stack([x, np.cross(dz, x), dz], 1) @ _rot_y(45)), k=0.05)  # a swallow-tail notch
        f.add(Cone(p0 + x * 1.3 + dz * 0.1, p0 - x * 1.3 + dz * 0.1, rf(0.28), rf(0.28)), k=0.1)  # hem at the belt
    for a in (-1.25, -0.7, 0.7, 1.25):  # tassets: two overlapping lames over each hip
        if abs(a) > 1.0:
            a_ = a
        else:
            a_ = a
        tp = f.surface_point(Pp((0, 0, 0.6)), Rp @ np.array([math.sin(a_), -math.cos(a_), 0.0]), t_max=6.0)
        if tp is None:
            continue
        out = _n(Rp @ np.array([math.sin(a_), -math.cos(a_), -0.25]))
        for j in range(2):
            q = tp + out * (0.35 + 0.2 * j) + np.array([0, 0, -0.9 - 1.05 * j])
            f.add(Box(q, (1.0, config.fdm_pick(0.34, 0.52), 0.8), config.fdm_pick(0.3, 0.5), _frame_y_out(out)), k=0.08)
            f.add(Sphere(q + out * 0.3 + np.array([0, 0, 0.45]), rv), k=0.04)  # rivet
    # ---- face: stern brow, defined cheeks and lips; small backswept horns; circlet; long parted hair
    f.add(Ellipsoid(P((0, -1.95, 0.42)), np.array([1.2, 0.3, 0.22]) * hs, Rh), k=0.2)
    for sx in (-1, 1):
        f.sub(Ellipsoid(P((sx * 0.62, -2.0, 0.02)), np.array([0.4, 0.2, 0.22]) * hs, Rh), k=0.18)  # eye sockets
        f.add(Ellipsoid(P((sx * 1.05, -1.55, -0.45)), np.array([0.45, 0.35, 0.3]) * hs, Rh), k=0.2)  # high cheekbones
        f.apply_ops(bezier_tube_ops(P((sx * 0.8, -1.0, 1.7)), P((sx * 1.3, 0.4, 2.4)), P((sx * 1.0, 2.0, 2.0)),
                                    rf(0.42), rf(0.15), n=8, k=0.1))
    f.add(Ellipsoid(P((0, -2.05, -1.25)), np.array([0.5, 0.15, 0.12]) * hs, Rh), k=0.06)  # lips
    circ = []
    for a in np.linspace(0, 2 * math.pi, 21)[:-1]:
        o = P((0, 0.15, 0.95 - 0.35 * math.cos(a)))
        tp = f.surface_point(o, Rh @ np.array([math.sin(a), -math.cos(a), 0.0]), t_max=5.0)
        circ.append(tp)
    for p0, p1 in zip(circ, circ[1:] + circ[:1]):
        if p0 is not None and p1 is not None:
            f.add(Cone(p0, p1, rf(0.3), rf(0.3)), k=0.08)
    if circ[0] is not None:
        fwd = _n(Rh @ np.array([0, -1.0, 0.3]))
        f.add(Sphere(circ[0] + fwd * 0.2, rf(0.4)), k=0.08)  # gem
        f.add(Cone(circ[0] + Rh @ np.array([0, 0, 0.3]), circ[0] + Rh @ np.array([0, -0.1, 1.2]), rf(0.32), rf(0.15)), k=0.08)  # a spike
    f.sub(Cone(P((0, -1.2, 2.25)), P((0, 0.9, 2.2)), 0.16, 0.12), k=0.06)  # parting
    for j in range(13):
        a = -1.3 + 2.6 * j / 12
        root = P((1.65 * math.sin(a), 0.85, 1.15 - 0.35 * abs(a)))
        flow = np.array([1.2 * math.sin(a) - 1.0, 5.0 + rng.uniform(0, 1.2), -2.4 - rng.uniform(0, 1.6)])
        f.apply_ops(bezier_tube_ops(root, root + flow * 0.5 + np.array([0, 0, 0.9]), root + flow, rf(0.42), rf(0.15), n=10, k=0.18))
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    # ---- broken flagstones and rubble
    gops = []
    for _ in range(7):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(6.0, 10.5)
        gops.append(("add", Ellipsoid((r * math.cos(a), r * math.sin(a), Z(0.1)), (rng.uniform(0.5, 0.9), rng.uniform(0.4, 0.7), 0.45)), 0.1))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def _tilt(deg):
    a = math.radians(deg)
    return np.array([[math.cos(a), 0, math.sin(a)], [0, 1.0, 0], [-math.sin(a), 0, math.cos(a)]])


def _rot_y(deg):
    return _tilt(deg)


def _yaw_to(fwd):
    """Rotation about Z taking local Y to the horizontal direction fwd."""
    y = _n(np.array([fwd[0], fwd[1], 0.0]))
    x = np.cross(y, (0, 0, 1.0))
    return np.stack([x, y, (0, 0, 1.0)], 1)


def _frame_y_out(out):
    """Frame with local Y along `out` (the plate's thin axis) and local Z roughly down the plate."""
    y = _n(out)
    x = _n(np.cross((0, 0, 1.0), y)) if abs(y[2]) < 0.95 else np.array([1.0, 0, 0])
    return np.stack([x, y, np.cross(x, y)], 1)


def measure_height(m):
    """Crown of the head above the base top (sword and wings excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/erinyes.py",
#  "items": [
#   {"id": "detail:erinyes", "name": "Erinyes", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/erinyes.jpg", "hp": 153, "armor_class": 18, "challenge": 12.0, "stat_block": "Erinyes (SRD 5.1)", "engraved": "HP 153",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing", "poison", "slashing"],
#     "environment": ["nine-hells"],
#     "features": ["feathered wings", "long hair", "plate armour", "small horns"],
#     "gear": ["rope"],
#     "immunity": ["fire", "poison"],
#     "origin": ["greek", "roman"],
#     "pose": ["striding, sword raised"],
#     "race": ["erinyes"],
#     "resistance": ["bludgeoning", "cold", "piercing", "slashing"],
#     "role": ["avenger"],
#     "weapons": ["longsword", "rope of entanglement"]}}
#  ]}
# ///

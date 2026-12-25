"""Horned Devil (Malebranche), Large, 50 mm base: a hulking, thick-hided devil lunging forward to drive a
great barbed fork into its foe, both fists on the haft, huge ram-swept horns jutting from its brow, bat
wings flared wide behind and a heavy barbed tail lashing for balance, on a cracked hellstone floor.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), heavy and brutish: a deep
chest with pectorals and ridged abdominals, biceps and calves, hunched shoulders, a thick, pebbled and
leathery hide (two noise layers over body, head and tail, not the wings or the fork), bony plates down
the spine and on the shoulders and forearms, clawed three-toed feet. Head, enlarged 1.15x: a broad,
brutish devil skull with a wide, heavy jaw, wide cheekbones, a flat nose with flared nostrils, great
tusks curving up from the lower jaw, a jutting brow with burning eyes, huge horns sweeping forward and
out, and a frill of smaller horns at the back of the skull. Fork: a long haft gripped in both fists
(`human.fist_ops`), a thick crossbar, two heavy tines with big swept-back barbs, a short central spike,
and a binding wrap where the head meets the haft. Wings: the bony wing from the Bone Devil
(`bone_devil._wing`) with varied scalloped edges, knuckled finger joints, claws at the finger tips and
a hooked thumb claw, half-spread. Tail: thick, tapering and ringed with barbs, ending in a flat spade
that points along the tail, with barbs at its shoulders.

Base (rocky): fissured hellstone: three jagged cracks running out from under the feet between broken,
upturned lips, and crusted mounds of jagged brimstone crystals (`glabrezu._shard`).

Engraved HP 178 (SRD 5.1 Horned Devil).

Conventions: millimetres, Z up, the devil faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.bone_devil import _cubic, _tube, _wing
from detailed.glabrezu import _shard
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.human import arm_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops

META = {"name": "Horned Devil", "diam": 50.0, "size": "L", "height": 50.0, "color": (120, 40, 36)}
TAGS = {"category": "monster", "race": "horned devil", "creature_type": "fiend", "role": "brute",
        "weapons": ["fork", "tail", "claws"], "gear": ["fork"], "armor": "none",
        "features": ["great horns", "bat wings", "barbed tail", "tusks", "bony plates", "leathery hide"], "pose": "lunging fork thrust"}
HEAD_TOP = None


def build(seed=1178):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    # the fork haft: back-low to front-high, the tines toward the foe
    butt = np.array([7.5, 10.0, Z(15.0)])
    head = np.array([-6.5, -17.5, Z(30.0)])
    ax = _n(head - butt)
    g0, g1 = butt + (head - butt) * 0.30, butt + (head - butt) * 0.52
    pose = {"scale": 1.6, "pelvis": (0.0, 3.0, Z(17.5)), "pelvis_rot": (12, 0, 14), "chest_rot": (20, 0, 14),
            "head_rot": (-22, 0, -16), "span_mul": 1.12, "head_scale": 1.15, "leg_mul": 0.95,
            "ankle": {-1: (-4.5, -6.0, Z(3.0)), 1: (5.5, 10.0, Z(3.0))},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.4, -1.0, 0.0)},
            "knee_pole": {-1: (-0.3, -1.0, 0.0), 1: (0.4, -1.0, 0.0)},
            "hand": {-1: tuple(g1), 1: tuple(g0)},
            "elbow_pole": {-1: (-1.0, 0.2, -0.7), 1: (1.0, 0.5, -0.6)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc = J["Rc"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=0.3, chest_mul=1.28)
    ops.append(("add", Ellipsoid(Pc((0, 0.9, 1.8)), np.array([3.8, 2.0, 2.1]) * s, Rc), 0.9))  # hunched shoulders
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.12, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=1.15)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        sd = np.cross(tf, (0, 0, 1))
        ball = np.array([an[0], an[1], Z(1.0)]) + tf * 2.4
        ops += [("add", Cone(an, ball, 1.5, 1.2), 0.4), ("add", Sphere(an + np.array([0, 0, -1.0]) - tf * 0.6, 1.2), 0.4)]
        for a in (-1, 0, 1):  # three clawed toes
            d = _n(tf + sd * a * 0.4)
            ops += [("add", Cone(ball, ball + d * 2.0 + np.array([0, 0, -0.2]), 0.85, 0.7), 0.2),
                    ("add", Cone(ball + d * 2.0 + np.array([0, 0, -0.2]), ball + d * 3.2 + np.array([0, 0, -0.8]), 0.6, rf(0.32)), 0.06)]
        # fists on the haft
        fb, fd = fist_ops(J[("hand", sx)], ax, _n(np.array([sx * 0.6, 0.3, 1.0])), s=s * 0.95, rh=0.8)
        ops += fb
        det += fd
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=1.15)
    ops += hb
    det += hd
    # ---- the fork: haft, crossbar, two barbed tines
    rhf = config.r_haft(0.8)
    ops.append(("add", Cone(butt, head, rhf, rhf), 0.0))
    ops.append(("add", Sphere(butt, rhf * 1.4), 0.2))
    side = _n(np.cross(ax, (0, 0, 1)))
    fork = [("add", Cone(head - side * 2.5, head + side * 2.5, 0.95, 0.95), 0.3), ("add", Sphere(head, 1.35), 0.3)]
    for sg in (-1, 1):
        a = head + side * sg * 2.3
        b = a + ax * 5.2 + side * sg * 0.2
        fork += [("add", Cone(a - ax * 0.4, b - ax * 0.6, 1.0, 0.62), 0.15), ("add", Cone(b - ax * 0.6, b, 0.62, _tip(0.16)), 0.05)]
        for t in (0.3, 0.62):  # big barbs, swept back
            q = a + (b - a) * t
            fork.append(("add", Cone(q, q - ax * 1.8 + side * sg * 1.3, 0.6, _tip(0.15)), 0.08))
    fork.append(("add", Cone(head - ax * 0.2, head + ax * 1.2, 0.55, _tip(0.15)), 0.1))  # a short central spike
    for j in range(7):  # a binding wrap where the head meets the haft
        fork.append(("add", Torus(head - ax * (1.3 + 0.36 * j), ax, rhf + 0.1, rf(0.22)), 0.03))
    fork.append(("add", Cone(head - ax * 3.9, head - ax * 1.05, rhf + 0.18, rhf + 0.18), 0.05))
    # ---- tail
    tc = [J["pelvis"] + J["Rp"] @ np.array([0, 2.6, -1.0]), np.array([-4.0, 14.0, Z(8.0)]), np.array([-14.0, 14.0, Z(2.0)]),
          np.array([-17.0, 4.0, Z(5.0)])]
    tpts = [_cubic(tc, t) for t in np.linspace(0, 1, 30)]
    _tube(ops, tpts, 2.0, 0.75, k=0.3)
    for i in range(3, 28, 3):
        tg = _n(tpts[i + 1] - tpts[i - 1])
        r = 2.0 - 1.25 * i / 29
        for d in (np.array([0, 0, 1.0]), _n(np.cross(tg, (0, 0, 1))), -_n(np.cross(tg, (0, 0, 1)))):
            q = tpts[i] + d * r * 0.9
            ops.append(("add", Cone(q, q + _n(d - tg * 0.8) * 1.2, 0.45, rf(0.3)), 0.06))
    end, td = tpts[-1], _n(tpts[-1] - tpts[-3])
    sd_ = _n(np.cross(td, (0, 0, 1.0)))
    nf = np.cross(sd_, td)
    Ms = np.stack([sd_, nf, td], 1)
    ops.append(("add", Ellipsoid(end + td * 1.6, (1.55, config.fdm_pick(0.5, 0.68), 2.0), Ms), 0.3))  # the spade, flat and pointing along the tail
    ops.append(("add", Cone(end + td * 3.0, end + td * 4.2, 0.55, _tip(0.15)), 0.1))  # its point
    for sg in (-1, 1):  # the barbs at its shoulders, swept back
        ops.append(("add", Cone(end + td * 1.2 + sd_ * sg * 1.3, end + td * 0.1 + sd_ * sg * 2.4, config.fdm_pick(0.45, 0.6), rf(0.15)), 0.08))
    # ---- wings
    t_mem = config.fdm_pick(0.85, 1.1)
    wing_ops = []
    for sx in (-1, 1):
        root = Pc((sx * 2.4, 1.8, 2.0))
        w, _ = _wing(sx, root, rng, t_mem, torn=True)  # varied scalloped edges; no rents are cut
        wing_ops += w
        # (`_wing` gives the knuckled finger joints and tip claws); a heavier, hooked thumb claw on its wrist
        wr = root + np.array([sx * 9.0, 4.4, 10.0])
        wing_ops += bezier_tube_ops(wr, wr + np.array([sx * 0.4, -1.4, 1.6]), wr + np.array([sx * 0.2, -2.4, 1.0]), 0.62, _tip(0.15), n=7, k=0.08)  # thumb claw
        wing_ops.append(("add", Sphere(wr, 1.0), 0.15))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(56.0)), h)
    f.apply_ops(ops)
    # ---- thick, leathery, pebbled hide over body, head and tail (not the wings or the fork)
    X0, Y0, Z0 = f.grid()
    band = np.abs(f.d) < 0.7
    n1, n2 = Noise3(0.55, seed), Noise3(1.6, seed + 3)
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X0, Y0, Z0))
    f.d[band] = (f.d[band] + 0.09 * np.abs(n1(Xb, Yb, Zb)) + 0.06 * n2(Xb, Yb, Zb)).astype(np.float32)
    # ---- muscle: pectorals, abdominals, biceps, calves
    fwd_ = _n(Rc @ np.array([0, -1.0, 0.0]))
    for sx in (-1, 1):
        q = f.surface_point(J["chest"], _n(fwd_ + Rc @ np.array([sx * 0.5, 0, 0.3])), t_max=12.0)
        if q is not None:
            f.add(Ellipsoid(q - fwd_ * 1.0, np.array([2.7, 1.4, 2.0]), np.stack([Rc[:, 0], fwd_, Rc[:, 2]], 1) @ rot_matrix(0, sx * 14, 0)), k=0.8)
        kn, an = J[("knee", sx)], J[("ankle", sx)]
        la = _n(an - kn)
        back = _n(-fwd_ - la * (la @ -fwd_))
        f.add(Ellipsoid(kn + (an - kn) * 0.3 + back * 0.9, (1.6, 1.6, 2.8), np.stack([np.cross(la, back), back, la], 1)), k=0.7)  # calf
        sh_, el_ = J[("sh", sx)], J[("elbow", sx)]
        aa = _n(el_ - sh_)
        f.add(Ellipsoid(sh_ + (el_ - sh_) * 0.5 + fwd_ * 0.5, (1.5, 1.5, 2.6), np.stack([np.cross(aa, fwd_ if abs(aa @ fwd_) < 0.9 else Rc[:, 0]), fwd_, aa], 1)), k=0.7)  # biceps
    for r_ in range(3):
        for sx in (-1, 1):
            o = J["chest"] + (J["pelvis"] - J["chest"]) * (0.45 + 0.16 * r_) + Rc[:, 0] * sx * 1.15
            q = f.surface_point(o, fwd_, t_max=10.0)
            if q is not None:
                f.add(Ellipsoid(q - fwd_ * 0.35, (1.05, 0.55, 0.85), np.stack([Rc[:, 0], fwd_, Rc[:, 2]], 1)), k=0.35)
    f.apply_ops(wing_ops + fork)
    for op, p, k in det:
        f.apply(p, op, k)
    hs, Rh = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    # ---- the face: jutting brow, burning eyes, heavy tusked jaw, great horns and a frill of small horns
    f.add(E((0, -1.95, 0.45), (1.45, 0.5, 0.4)), k=0.3)
    f.add(E((0, -1.65, -1.65), (1.8, 1.0, 0.85)), k=0.45)  # a broad, heavy, brutish jaw
    for sx in (-1, 1):
        f.add(E((sx * 1.3, -1.55, -0.4), (0.6, 0.5, 0.45)), k=0.3)  # wide cheekbones
        f.add(E((sx * 0.35, -2.55, -0.55), (0.32, 0.22, 0.2)), k=0.1)  # flared nostrils on a flat, wide nose
    f.add(Cone(P((0, -2.3, 0.1)), P((0, -2.65, -0.7)), rf(0.4), rf(0.3)), k=0.2)
    f.sub(E((0, -2.4, -1.4), (0.9, 0.35, 0.25)), k=0.08)
    for sx in (-1, 1):
        f.sub(E((sx * 0.62, -2.05, 0.1), (0.35, 0.3, 0.22)), k=0.08)
        f.add(Sphere(P((sx * 0.62, -1.92, 0.1)), rf(0.27)), k=0.04)
        f.apply_ops(bezier_tube_ops(P((sx * 0.9, -2.2, -1.75)), P((sx * 1.3, -2.65, -1.0)), P((sx * 1.35, -2.45, -0.05)),
                                    rf(0.6), _tip(0.16), n=8, k=0.06))  # great tusks curving up from the lower jaw
        f.apply_ops(bezier_tube_ops(P((sx * 1.1, -0.8, 1.3)), P((sx * 4.2, 0.6, 2.6)), P((sx * 4.4, -3.4, 4.6)),
                                    rf(1.0), rf(0.36), n=14, k=0.2))  # great horns sweeping out and forward
        for j in range(3):  # frill of small horns
            q = P((sx * (0.8 + 0.5 * j), 1.6 - 0.2 * j, 1.2 - 0.5 * j))
            f.add(Cone(q, q + Rh @ np.array([sx * 0.5, 1.2, 0.5]), rf(0.4), rf(0.28)), k=0.1)
    # ---- bony plates: spine, shoulders, forearms
    for j in range(9):
        q = J["chest"] + Rc @ (np.array([0, 0.4, 3.0 - 1.1 * j]) * s)
        tp = f.surface_point(q, _n(Rc @ np.array([0, 1.0, 0.25])), t_max=10.0)
        if tp is not None:
            f.add(Ellipsoid(tp, (0.6, 0.9, 0.6) if j % 2 else (0.5, 0.7, 0.5)), k=0.15)
            f.add(Cone(tp, tp + _n(Rc @ np.array([0, 1.0, 0.6])) * 1.2, 0.5, rf(0.3)), k=0.1)
    for sx in (-1, 1):
        sh = J[("sh", sx)]
        for j in range(3):
            q = sh + Rc @ np.array([sx * (0.6 + 0.4 * j), 0.2 * j, 1.4 - 0.5 * j]) * s
            f.add(Ellipsoid(q, np.array([1.0, 1.0, 0.45]) * s * 0.9, Rc), k=0.25)
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        out = _n(np.cross(wr - el, (0, 0, 1)) * -sx + np.array([0, 0, 0.6]))
        for t in (0.3, 0.6):
            tp = f.surface_point(el + (wr - el) * t, out, t_max=5.0)
            if tp is not None:
                f.add(Cone(tp - out * 0.2, tp + _n(out - _n(wr - el) * 0.7) * 1.1, 0.5, rf(0.3)), k=0.1)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=5.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    # ---- hellstone: brimstone lumps and a glowing crack
    gops = []
    for c, r in (((-15.0, -9.0), 2.6), ((14.0, -10.0), 2.2), ((16.0, 6.0), 2.4), ((-9.0, -17.0), 1.8), ((8.0, 17.0), 2.0)):
        gops.append(("add", Ellipsoid(np.array([c[0], c[1], Z(0.0)]), (r * 1.3, r * 1.1, r * 0.45)), 0.4))  # a crusted mound
        for kk in range(config.fdm_pick(4, 2)):  # clusters of jagged brimstone crystals on it (fewer, blunter for FDM)
            o = np.array([c[0], c[1], Z(-0.2)]) + (np.array([rng.uniform(-1.0, 1.0), rng.uniform(-1.0, 1.0), 0.0]) * r * 0.6 if kk else 0.0)
            gops.append(("add", _shard(o, r * (0.55 if kk == 0 else rng.uniform(0.3, 0.42)), rng, lean=(rng.uniform(-20, 20), rng.uniform(-20, 20))), config.fdm_pick(0.12, 0.3)))
    # fissures: jagged cracks running out from under the feet, each a channel between raised, broken lips
    for start, ang in (((-3.0, -4.0), -2.2), ((2.0, 3.0), 0.5), ((-1.0, 6.0), 2.0)):
        q = np.array([start[0], start[1]])
        pts = [q.copy()]
        a = ang
        while np.linalg.norm(q) < 21.0:
            a += rng.uniform(-0.5, 0.5)
            q = q + np.array([math.cos(a), math.sin(a)]) * rng.uniform(1.4, 2.2)
            pts.append(q.copy())
        for i in range(len(pts) - 1):
            p0, p1 = pts[i], pts[i + 1]
            d = p1 - p0
            nrm = np.array([-d[1], d[0]]) / max(np.linalg.norm(d), 1e-6)
            w0, w1 = 0.8 + 0.3 * (i % 3), 0.8 + 0.3 * ((i + 1) % 3)
            for sg in (-1, 1):  # the broken, upturned lips of the crack
                a0 = np.r_[p0 + nrm * sg * w0, Z(0.25)]
                a1 = np.r_[p1 + nrm * sg * w1, Z(0.25)]
                gops.append(("add", Cone(a0, a1, config.fdm_pick(0.62, 0.78), config.fdm_pick(0.62, 0.78)), 0.2))
                gops.append(("add", Cone(a0 + np.r_[nrm * sg * 0.7, -0.2], a1 + np.r_[nrm * sg * 0.7, -0.2], config.fdm_pick(0.55, 0.75), config.fdm_pick(0.55, 0.75)), 0.35))  # the crust sloping away
    ground = field_from_ops(gops, config.vox(0.12), pad=0.8)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (horns, wings and fork excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/horned_devil.py",
#  "items": [
#   {"id": "detail:horned_devil", "name": "Horned Devil", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/horned_devil.jpg", "hp": 178, "armor_class": 18, "challenge": 11.0, "stat_block": "Horned Devil (SRD 5.1)", "engraved": "HP 178",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["fire", "piercing"],
#     "environment": ["nine-hells"],
#     "features": ["barbed tail", "bat wings", "bony plates", "great horns", "leathery hide", "tusks"],
#     "gear": ["fork"],
#     "immunity": ["fire", "poison"],
#     "pose": ["lunging fork thrust"],
#     "race": ["horned devil"],
#     "resistance": ["bludgeoning", "cold", "piercing", "slashing"],
#     "role": ["brute"],
#     "weapons": ["claws", "fork", "tail"]}}
#  ]}
# ///

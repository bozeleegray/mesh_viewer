"""Bone Devil (Osyluth), Large, 50 mm base: a towering, emaciated devil, dried hide stretched over its
skeleton, stalking forward over a field of bones, tattered membrane wings half-raised behind it and a
great scorpion tail arched high over its skull, the stinger poised to strike. The left claw reaches out,
the right is drawn back to rake.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), drawn thin: ribs standing
out of the chest and flanks (`surface_ring` arcs), a sunken belly, a ridge of vertebrae down the back,
knobbed joints, bony upper arms and thighs (a shaft crest, condyle knobs at the joint, corded sinew),
sinew on the forearms and shins, bony hands with long hooked talons (`ghoul._hand`) and clawed, splayed
feet. Head, enlarged 1.2x: a skull-like face with deep orbits under a brow, pin-point eyes far back in
them, a heavy jutting jaw with its angles showing and lower teeth thrust forward, a lipless mouth full of
teeth, a ridged crown and backswept horns. Wings: bony arms and three finger bones with knuckled joints
and hooked claws at the tips, deeply ragged trailing edges and rents of varied size in the membranes
(`membrane_ops`). Tail: a segmented, tapering scorpion tail rising from the base of the spine in crisp,
overlapping plates (`mummy.Band` slabs), each with a dorsal spur, arching high and reaching forward
over the skull, a bulbous venom gland and the sting poised forward.

Base (rocky): a field of bones on cracked stone: four smaller, varied skulls (one with its jaw, two
decayed, some half-buried), long bones, ribs, and scattered vertebrae, five still in a short run.

Engraved HP 142 (SRD 5.1 Bone Devil).

Conventions: millimetres, Z up, the devil faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.ghoul import _hand
from detailed.human import arm_ops, head_ops, leg_ops, solve_pose, surface_ring, torso_ops
from detailed.membrane import membrane_ops, polyline
from detailed.mummy import Band
from detailed.parts import bezier_tube_ops, bone_ops, rib_ops, skull_ops

META = {"name": "Bone Devil", "diam": 50.0, "size": "L", "height": 50.0, "color": (196, 184, 160)}
TAGS = {"category": "monster", "race": "bone devil", "creature_type": "fiend", "role": "enforcer",
        "weapons": ["claws", "sting"], "gear": [], "armor": "none",
        "features": ["skeletal", "ribs", "membrane wings", "scorpion tail", "horns", "skull face"],
        "pose": "stalking, tail arched to strike"}
HEAD_TOP = None


def _cubic(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


def _tube(ops, pts, r0, r1, k=0.15, rmin=0.3):
    n = len(pts) - 1
    for i in range(n):
        ops.append(("add", Cone(pts[i], pts[i + 1], max(r0 + (r1 - r0) * i / n, rmin), max(r0 + (r1 - r0) * (i + 1) / n, rmin)), k))


def _wing(sx, root, rng, t_mem, torn=True):
    """Half-raised bony wing: arm, three finger bones, torn membranes between them."""
    rf = config.r_feature
    v = lambda x, y, z: root + np.array([sx * x, y, z])  # noqa: E731
    el = v(5.0, 3.6, 5.0)
    wr = v(9.0, 4.4, 10.0)
    tips = [v(13.0, 1.6, 13.0), v(16.0, 4.0, 7.0), v(15.0, 6.0, 0.5), v(10.0, 5.4, -5.5)]
    ops = []
    _tube(ops, [root, el], 1.1, 0.8, k=0.4)
    _tube(ops, [el, wr], 0.8, 0.6, k=0.2)
    ops += [("add", Sphere(el, 0.95), 0.2), ("add", Sphere(wr, 0.8), 0.2)]
    ops.append(("add", Cone(wr, wr + np.array([sx * 0.6, -1.0, 1.4]), 0.5, rf(0.3)), 0.1))  # thumb claw
    lines = []
    for i, tp in enumerate(tips[:3]):
        mid = (wr + tp) / 2 + np.array([0, 0.8, 0.4])
        pts = [(1 - u) ** 2 * wr + 2 * (1 - u) * u * mid + u * u * tp for u in np.linspace(0, 1, 9)]
        _tube(ops, pts, 0.5, rf(0.34), k=0.08)
        for jj, rr in ((3, 0.62), (6, 0.5)):  # knuckled finger joints
            ops.append(("add", Sphere(pts[jj], rr), 0.12))
        tg = _n(pts[-1] - pts[-2])
        ops.append(("add", Cone(pts[-1], pts[-1] + tg * 0.9 + np.array([0, 0, -0.5]), rf(0.36), rf(0.3)), 0.05))  # a hooked claw at the tip
        lines.append(pts)
    flank = [root + np.array([sx * 0.6, 1.0, -3.0]), root + np.array([sx * 1.6, 2.2, -8.0]), tips[3]]
    lines.append([pts_ for pts_ in flank])
    hint = (0, 1.0, 0.0)
    # torn trailing edges: each panel scalloped by a different amount
    for a in range(3):
        A, B = polyline(lines[a]), polyline(lines[a + 1])
        ops += membrane_ops(A, B, t_mem, nu=9, nv=4, scallop=float(rng.uniform(0.32, 0.5)) * config.fdm_pick(1.0, 0.75) if torn else 0.22, sag=0.9, hint=hint)  # deeply ragged trailing edges
    ops += membrane_ops(polyline([root, el, wr]), polyline([root, (root + wr) / 2 + np.array([0, -0.4, 0.6]), wr]),
                        t_mem, nu=6, nv=2, sag=0.2, hint=hint, closed=True)
    # rents in the membrane
    holes = []
    for a in range(3 if torn else 0):
        A, B = polyline(lines[a]), polyline(lines[a + 1])
        for _ in range(int(rng.integers(2, 4)) if not config.FDM else 1):  # rents of varied size (fewer for FDM)
            u, w = rng.uniform(0.3, 0.8), rng.uniform(0.3, 0.7)
            holes.append(((1 - w) * A(u) + w * B(u), rng.uniform(0.45, 1.25)))
    return ops, holes


def build(seed=1142):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.55, "pelvis": (0.0, 2.6, Z(20.5)), "pelvis_rot": (8, 0, 6), "chest_rot": (16, 0, 8),
            "head_rot": (-16, 0, -8), "span_mul": 0.95, "head_scale": 1.2, "leg_mul": 1.05, "arm_mul": 1.1,
            "ankle": {-1: (-5.0, 8.0, Z(2.6)), 1: (4.6, -3.0, Z(2.6))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.25, -1.0, 0.0)},
            "knee_pole": {-1: (-0.3, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "hand": {-1: (-13.0, -1.0, Z(24.0)), 1: (9.0, -14.0, Z(26.0))},
            "elbow_pole": {-1: (-0.6, 1.0, 0.2), 1: (1.0, 0.4, -0.6)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc = J["Rc"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=-1.0, chest_mul=0.85)
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.72, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.72)
        ops += [("add", Sphere(J[("elbow", sx)], 0.95 * s), 0.3), ("add", Sphere(J[("knee", sx)], 1.15 * s), 0.3)]  # knobbed joints
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        sd = np.cross(tf, (0, 0, 1))
        ball = np.array([an[0], an[1], Z(0.9)]) + tf * 2.6
        ops += [("add", Cone(an, ball, 1.0, 0.9), 0.3), ("add", Sphere(an + np.array([0, 0, -0.9]) - tf * 0.6, 0.9), 0.3)]
        for a in (-1, 0, 1):  # splayed clawed toes
            d = _n(tf + sd * a * 0.45)
            ops += [("add", Cone(ball, ball + d * 2.0 + np.array([0, 0, -0.3]), 0.6, 0.5), 0.15),
                    ("add", Cone(ball + d * 2.0 + np.array([0, 0, -0.3]), ball + d * 3.3 + np.array([0, 0, -0.9]), 0.45, rf(0.3)), 0.06)]
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.85)
    ops += hb
    det += hd
    hops = OpList()
    for sx in (-1, 1):
        wr = J[("wrist", sx)]
        palm = np.array([0.3, -1.0, -0.2]) if sx == -1 else np.array([-0.4, 0.0, -1.0])
        _hand(hops, wr, _n(J[("hand", sx)] - J[("elbow", sx)]), palm, s=s * 1.05, spread=30.0, curl=38.0, talon=1.15)
    # ---- the scorpion tail arching high over the skull
    tc = [J["pelvis"] + J["Rp"] @ np.array([0, 2.6, -1.0]), np.array([0.0, 17.0, Z(14.0)]), np.array([2.0, 13.0, Z(57.0)]),
          np.array([1.0, -1.5, Z(51.0)])]
    tpts = [_cubic(tc, t) for t in np.linspace(0, 1, 34)]
    _tube(ops, tpts, 2.0, 0.85, k=0.3)
    for i in range(2, 33, 2):  # crisp plated segments, overlapping like shingles, each with a dorsal spur
        tg = _n(tpts[i + 1] - tpts[i - 1])
        r = 2.0 - 1.15 * i / 33
        ops.append(("add", Band(tpts[i] + tg * 0.15, tg, r * 1.22, r * 1.22, max(0.32 * r, 0.32), rr=0.08), 0.06))
        ops.append(("add", Band(tpts[i] - tg * 0.25, tg, r * 1.08, r * 1.08, max(0.18 * r, 0.3), rr=0.06), 0.04))
        out = _n(np.cross(tg, np.cross((0, 1.0, 0.0) if abs(tg[1]) < 0.9 else (1.0, 0, 0), tg)))
        if out[1] < 0:
            out = -out
        ops.append(("add", Cone(tpts[i] + out * r * 1.05, tpts[i] + out * (r * 1.05 + 0.7) - tg * 0.4, rf(0.36), rf(0.3)), 0.05))
    end = tpts[-1]
    td = _n(tpts[-1] - tpts[-3])
    gl = end + td * 1.2
    ops.append(("add", Ellipsoid(gl, (1.5, 1.5, 2.0), _frame_z(td)), 0.4))  # venom gland
    sting = [gl + td * 1.6, gl + td * 2.8 + np.array([0, -1.2, -0.3]), gl + td * 3.0 + np.array([0, -3.0, -0.9])]  # poised forward over the head
    ops += [("add", Cone(gl, sting[0], 1.0, 0.75), 0.2), ("add", Cone(sting[0], sting[1], 0.75, 0.5), 0.1),
            ("add", Cone(sting[1], sting[2], 0.5, rf(0.3)), 0.06)]
    # ---- the wings, rooted at the shoulder blades
    t_mem = config.fdm_pick(0.85, 1.1)
    wing_ops, holes = [], []
    for sx in (-1, 1):
        root = Pc((sx * 2.0, 1.6, 1.8))
        w, hl = _wing(sx, root, rng, t_mem)
        wing_ops += w
        holes += hl
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(62.0)), h)
    f.apply_ops(ops + wing_ops)
    for op, p, k in det + hops.ops:
        f.apply(p, op, k)
    for c, r in holes:
        f.sub(Sphere(c, r), k=0.06)
    hs, Rh = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    # ---- skull face: sunken eye sockets with pin-point eyes, lipless toothed jaw, ridged crown, horns
    for sx in (-1, 1):
        f.sub(E((sx * 0.68, -2.0, 0.05), (0.58, 0.75, 0.52)), k=0.15)  # deep orbits
        f.add(Sphere(P((sx * 0.66, -1.45, 0.0)), rf(0.32)), k=0.05)  # pin-point eyes far back in them
        f.add(E((sx * 0.7, -2.0, 0.62), (0.55, 0.3, 0.2)), k=0.12)  # the brow over each orbit
        f.add(E((sx * 1.1, -1.2, -1.75), (0.35, 0.65, 0.55)), k=0.3)  # the angle of the jaw
        f.add(E((sx * 1.15, -1.6, -0.55), (0.45, 0.4, 0.35)), k=0.2)  # cheekbones
        f.sub(E((sx * 1.05, -1.3, -1.2), (0.3, 0.5, 0.4)), k=0.2)  # hollow cheeks
        f.apply_ops(bezier_tube_ops(P((sx * 0.9, -0.6, 1.7)), P((sx * 2.1, 0.8, 2.4)), P((sx * 1.7, 3.0, 1.6)),
                                    rf(0.7), rf(0.32), n=10, k=0.15))  # backswept horns
    f.sub(E((0, -2.1, -0.55), (0.22, 0.25, 0.3)), k=0.08)  # nasal hole
    f.add(E((0, -1.75, -1.85), (1.05, 0.75, 0.45)), k=0.35)  # a heavy, jutting jaw
    f.sub(E((0, -2.15, -1.45), (0.85, 0.35, 0.26)), k=0.08)
    for row, z0 in ((0, -1.25), (1, -1.68)):
        for j in range(7):
            x = -0.6 + 0.2 * j
            if row == 0:
                a, b = P((x, -2.02, z0)), P((x, -2.14, z0 - 0.3))
            else:  # the lower teeth jut forward with the jaw
                a, b = P((x * 1.05, -2.2, z0 - 0.1)), P((x * 1.05, -2.32, z0 + 0.32))
            f.add(Cone(a, b, rf(0.18), rf(0.15)), k=0.02)
    for j in range(4):  # ridged crown
        q = P((0, -1.2 + 0.9 * j, 2.2 - 0.05 * j * j))
        f.add(Ellipsoid(q, np.array([0.25, 0.6, 0.35]) * hs, Rh), k=0.15)
    # ---- ribs standing out of the chest and flanks, a ridge of vertebrae down the back
    up = Rc @ np.array([0, 0, 1.0])
    fwd = Rc @ np.array([0, -1.0, 0])
    for j in range(6):
        c = Pc((0, 0.2, 1.6 - 0.85 * j))
        for sx in (-1, 1):
            a0, a1 = (0.25, 2.2) if sx > 0 else (-2.2, -0.25)
            pts = surface_ring(f, c, up, fwd, 0.0, n=12, out=-0.05, t_max=8.0, arc=(a0, a1))
            for i in range(len(pts) - 1):
                if np.linalg.norm(pts[i + 1] - pts[i]) < 2.0:
                    f.add(Cone(pts[i], pts[i + 1], rf(0.36), rf(0.36)), k=0.12)
    for j in range(11):
        q = J["chest"] + Rc @ (np.array([0, 0.3, 3.2 - 1.0 * j]) * s)
        tp = f.surface_point(q, _n(Rc @ np.array([0, 1.0, 0.1])), t_max=8.0)
        if tp is not None:
            f.add(Ellipsoid(tp, (0.55, 0.45, 0.4)), k=0.15)
    for sx in (-1, 1):  # collarbones and shoulder knobs
        f.add(Cone(Pc((0, -1.6, 2.6)), Pc((sx * 3.8, -0.6, 2.6)), rf(0.4), rf(0.45)), k=0.2)
        f.add(Sphere(J[("sh", sx)] + np.array([0, 0, 0.4]), 0.75), k=0.3)
    # bony upper arms and thighs to match the ribcage: a shaft crest, condyle knobs and corded sinew
    for sx in (-1, 1):
        for a, b, rr in ((J[("sh", sx)], J[("elbow", sx)], 0.42), (J[("hip", sx)], J[("knee", sx)], 0.5)):
            ax = _n(b - a)
            ref = _n(np.cross(ax, (0, 0, 1)) if abs(ax[2]) < 0.95 else np.cross(ax, (1.0, 0, 0)))
            for ang in (0.0, 1.5, 3.0, 4.4):
                d = math.cos(ang) * ref + math.sin(ang) * np.cross(ax, ref)
                p0 = f.surface_point(a + (b - a) * 0.14, d, t_max=6.0)
                pm = f.surface_point(a + (b - a) * 0.5, d, t_max=6.0)
                p1 = f.surface_point(a + (b - a) * 0.86, d, t_max=6.0)
                if p0 is None or p1 is None or pm is None:
                    continue
                if ang == 0.0:  # the crest of the bone shaft
                    f.add(Cone(p0, pm + d * 0.15, rf(rr), rf(rr * 0.9)), k=0.2)
                    f.add(Cone(pm + d * 0.15, p1, rf(rr * 0.9), rf(rr)), k=0.2)
                else:
                    f.add(Cone(p0, pm - d * 0.05, rf(0.3), rf(0.3)), k=0.15)
                    f.add(Cone(pm - d * 0.05, p1, rf(0.3), rf(0.3)), k=0.15)
            for side in (-1, 1):  # condyles at the joint end
                q = f.surface_point(b - ax * 0.9, side * np.cross(ax, ref), t_max=6.0)
                if q is not None:
                    f.add(Sphere(q, rr * 1.2), k=0.2)
    # stringy sinew on the forearms and shins
    for sx in (-1, 1):
        for a, b in ((J[("elbow", sx)], J[("wrist", sx)]), (J[("knee", sx)], J[("ankle", sx)])):
            for ang in (0.6, 2.2):
                ax = _n(b - a)
                ref = _n(np.cross(ax, (0, 0, 1)))
                d = math.cos(ang) * ref + math.sin(ang) * np.cross(ax, ref)
                p0 = f.surface_point(a + (b - a) * 0.15, d, t_max=5.0)
                p1 = f.surface_point(a + (b - a) * 0.85, d, t_max=5.0)
                if p0 is not None and p1 is not None:
                    f.add(Cone(p0, p1, rf(0.3), rf(0.3)), k=0.15)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=5.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    # ---- a field of bones
    gops = []
    for c, yaw, sc, jaw, pitch, dz, dk in (((-12.0, -10.0), 30.0, 1.0, True, -10.0, 0.9, None), ((13.0, 8.0), -60.0, 0.85, False, 25.0, 0.5, 7),
                                           ((-14.0, 9.0), 120.0, 1.1, False, -35.0, 0.2, 11), ((6.5, -15.5), 200.0, 0.75, True, 0.0, 0.7, None)):
        gops += skull_ops(np.array([c[0], c[1], Z(dz)]), yaw=yaw, pitch=pitch, scale=sc, jaw=jaw, decay_seed=dk)  # varied, some half-buried
    for j in range(13):  # scattered vertebrae, five still in a short run
        if j < 5:
            c = np.array([-3.0 + 1.25 * j, 16.0 - 0.25 * j, Z(0.55)])
            yaw = 80.0
        else:
            ang = rng.uniform(0, 2 * math.pi)
            rr_ = rng.uniform(11.0, 19.0)
            c = np.array([rr_ * math.cos(ang), rr_ * math.sin(ang), Z(0.5)])
            yaw = rng.uniform(0, 360)
        Rv = rot_matrix(rng.uniform(-15, 15), rng.uniform(-15, 15), yaw)
        gops += [("add", Cone(c - Rv @ np.array([0.4, 0, 0]), c + Rv @ np.array([0.4, 0, 0]), 0.62, 0.62), 0.15),  # the body
                 ("add", Cone(c + Rv @ np.array([0, 0.5, 0.1]), c + Rv @ np.array([0, 1.5, 0.5]), config.fdm_pick(0.36, 0.52), config.fdm_pick(0.3, 0.5)), 0.1),  # spinous process
                 ("add", Cone(c + Rv @ np.array([0, 0.45, 0.1]), c + Rv @ np.array([0, 0.7, 1.2]), config.fdm_pick(0.33, 0.52), config.fdm_pick(0.3, 0.5)), 0.1),
                 ("add", Cone(c + Rv @ np.array([0, 0.45, 0.1]), c + Rv @ np.array([0, 0.7, -1.0]), config.fdm_pick(0.33, 0.52), config.fdm_pick(0.3, 0.5)), 0.1)]
    for a, b in (((-6.0, -17.0), (2.0, -15.0)), ((11.0, -12.0), (16.0, -4.0)), ((-18.0, -2.0), (-12.0, 2.0)), ((4.0, 14.0), (10.0, 18.0))):
        gops += bone_ops(np.array([a[0], a[1], Z(0.5)]), np.array([b[0], b[1], Z(0.5)]), r=0.7, knob=1.1)
    for c, a in (((15.0, -3.0), 0.4), ((-8.0, 15.0), 2.0)):
        Rr = rot_matrix(90, 0, math.degrees(a))
        for j in range(3):
            gops += rib_ops(np.array([c[0] + 1.2 * j * math.cos(a), c[1] + 1.2 * j * math.sin(a), Z(-1.4)]), Rr, 2.6, 0.2, 2.9, r=0.45)
    ground = field_from_ops(gops, config.vox(0.12), pad=0.8)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def _frame_z(z):
    """Rotation whose third column is z (for ellipsoids aligned to a direction)."""
    z = _n(z)
    x = _n(np.cross((0.3, 0.1, 1.0) if abs(z[2]) < 0.9 else (1.0, 0, 0), z))
    return np.stack([x, np.cross(z, x), z], 1)


def measure_height(m):
    """Crown of the skull above the base top (horns, wings and tail excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bone_devil.py",
#  "items": [
#   {"id": "detail:bone_devil", "name": "Bone Devil", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/bone_devil.jpg", "hp": 142, "armor_class": 19, "challenge": 9.0, "stat_block": "Bone Devil (SRD 5.1)", "engraved": "HP 142",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing", "poison", "slashing"],
#     "environment": ["nine-hells"],
#     "features": ["horns", "membrane wings", "ribs", "scorpion tail", "skeletal", "skull face"],
#     "immunity": ["fire", "poison"],
#     "pose": ["stalking, tail arched to strike"],
#     "race": ["bone devil"],
#     "resistance": ["bludgeoning", "cold", "piercing", "slashing"],
#     "role": ["enforcer"],
#     "weapons": ["claws", "sting"]}}
#  ]}
# ///

"""Night Hag, Medium, 25 mm base: a fiendish crone of the Gray Waste standing tall and hooded over a
sleeper's soul, ridged horns breaking out through her hood, holding up a glowing heartstone on its chain
in her long-taloned left hand, a gnarled staff crowned with a skull in her right, a bulging soul bag at
her feet.

Body on the Green Hag's frame (the human kit, gaunt), less stooped than the Green Hag, in a dark hooded
robe: a deep hood with a rolled rim and a crown seam, falling into a cape that hangs in folds to the
floor, and a robe front falling straight (no knee bulge). Face: a long hooked nose, a jutting chin,
sunken cheeks, a thin wide mouth with a snaggle tooth; lank locks escaping round it. Two ram horns root
in the brow under the hood, break out through it and curl back and down, with annular ridges. The
heartstone: a faceted hexagonal stone (table, crown, girdle, pavilion, culet bail) with six rays from
the girdle points, on a chain looping over the fingers. Staff: the Green Hag's crooked skull staff.

Base (flagstone): the soul bag (a bulging sack bound with cord, seven wailing faces and a hand pressing
out of it), three guttering candles with a cobweb strung from the staff to them, a cracked hand mirror
face up in front of her with a dropped shard, and a sheet web on the flagstones behind her.

Engraved HP 112 (SRD 5.1 Night Hag).

Conventions: millimetres, Z up, the hag faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _basis, _n, _tip
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops, bone_ops, skull_ops

META = {"name": "Night Hag", "diam": 25.0, "size": "M", "height": 25.0, "color": (92, 74, 110)}
TAGS = {"category": "monster", "race": "night hag", "creature_type": "fiend", "role": "spellcaster",
        "weapons": ["claws", "staff"], "gear": ["heartstone", "soul bag", "skull staff", "candles", "mirror", "hooded robe", "cobwebs"],
        "armor": "none", "features": ["ridged horns", "hood", "hooked nose", "long claws", "lank hair"],
        "pose": "standing tall, holding up a heartstone"}
HEAD_TOP = None


def _basis_z(fwd):
    return np.stack([np.cross(_n(fwd), (0, 0, 1)), _n(fwd), np.array([0, 0, 1.0])], 1)


def _gem(c, r, crown=1.05, table=0.6, pav=1.9, n=6):
    """Faceted stone, axis Z: n crown facets cut to a flat table, a short girdle band, n pavilion facets to a culet."""
    c = np.asarray(c, float)
    th = [2 * math.pi * k / n for k in range(n)]
    nu = [np.array([crown * math.cos(t), crown * math.sin(t), r]) / math.hypot(crown, r) for t in th]
    nl = [np.array([pav * math.cos(t), pav * math.sin(t), -r]) / math.hypot(pav, r) for t in th]
    ou, ol = r * crown / math.hypot(crown, r), r * pav / math.hypot(pav, r)

    def fn(X, Y, Z_):
        x, y, z = X - c[0], Y - c[1], Z_ - c[2]
        d = z - crown * table
        for k in range(n):
            d = np.maximum(d, x * nu[k][0] + y * nu[k][1] + (z - 0.12) * nu[k][2] - ou)
            d = np.maximum(d, x * nl[k][0] + y * nl[k][1] + (z + 0.12) * nl[k][2] - ol)
            d = np.maximum(d, x * math.cos(th[k]) + y * math.sin(th[k]) - r)
        return d
    e = r + 0.3
    return Func(fn, c - np.array([e, e, pav + 0.3]), c + np.array([e, e, crown + 0.3]))


def build(seed=1122):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.095)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.94, "pelvis": (0.4, 1.8, Z(14.2)), "pelvis_rot": (8, 0, 8), "chest_rot": (22, 0, -4),
            "head_rot": (-14, 0, 6), "span_mul": 0.86, "head_scale": 1.18,
            "ankle": {-1: (-1.6, 3.2, Z(1.7)), 1: (1.8, 2.4, Z(1.7))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.1, -1.0, 0.0)},
            "knee_pole": {-1: (-0.1, -1.0, 0.0), 1: (0.1, -1.0, 0.0)},
            "hand": {-1: (-5.0, -3.4, Z(16.4)), 1: (5.6, -4.8, Z(20.6))},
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
    hood_out = Ellipsoid(P((0, 0.6, 0.3)), np.array([2.45, 2.7, 2.6]) * J["hs"], J["Rh"])
    hood_in = Ellipsoid(P((0, -2.6, -0.7)), np.array([1.75, 1.9, 2.45]) * J["hs"], J["Rh"])
    lo, hi = hood_out.bbox()
    hood = Func(lambda X, Y, Z_: np.maximum(hood_out(X, Y, Z_), -hood_in(X, Y, Z_)), lo, hi)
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
    ops.append(("add", Cone(Pp((0, -0.8, 0.2)), np.array([0.3, -1.2, Z(1.8)]), 2.5 * s, 3.1), 0.9))  # robe front falling straight
    for j, dx in enumerate((-2.2, -0.9, 0.5, 1.9)):  # long folds down the robe front
        ops.append(("add", Cone(Pp((dx * 0.6, -2.2, -0.4)), np.array([0.3 + dx * 1.25, -3.9 + 0.35 * abs(dx), Z(1.7)]), 0.45 * s, 0.75), 0.6))
    # hooded cape: from the shawl down the back to the floor, in folds
    for j in range(9):
        a = math.radians(15 + 150 * j / 8)
        top = Pc((3.0 * math.cos(a), 1.0 + 1.4 * math.sin(a), 1.8))
        bot = np.array([0.3 + 4.6 * math.cos(a), 1.6 + 3.6 * math.sin(a), Z(1.4)])
        ops.append(("add", Cone(top, bot, 0.75 * s, 1.05 * s), 0.35))
    ops.append(("add", Ellipsoid(np.array([0.4, 3.0, Z(10.5)]), np.array([3.6, 1.9, 4.6])), 1.0))  # the cape hangs clear of the hips
    ops.append(("add", Ellipsoid(Pc((0, 0.4, 1.8)), np.array([4.0, 2.8, 1.7]) * s, J["Rc"]), 0.6))  # shawl over the hump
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
    _hand(hops, J[("wrist", 1)], _n(J[("hand", 1)] - J[("elbow", 1)] + np.array([0, 0, 0.4])), np.array([0.0, 0.0, 1.0]),
          s=1.15, spread=22.0, curl=30.0, talon=1.9)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(33.0)), h)
    f.apply_ops(ops + staff)
    for op, p, k in det + fd + hops.ops:
        f.apply(p, op, k)
    # ---- the face
    f.add(Cone(P((0, -2.1, 0.3)), P((0, -3.4, -1.05)), rf(0.36 * hs), rf(0.22 * hs)), k=0.25)  # long hooked nose
    f.add(Cone(P((0, -3.4, -1.05)), P((0, -3.1, -1.45)), rf(0.22 * hs), _tip(0.1)), k=0.1)  # its hook
    f.add(Sphere(P((0.22, -2.95, -0.55)), rf(0.2)), k=0.04)  # wart
    f.add(E((0, -2.0, -2.05), (0.5, 0.45, 0.45)), k=0.3)  # jutting chin
    for sx in (-1, 1):
        f.sub(E((sx * 1.2, -1.6, -0.95), (0.4, 0.5, 0.55)), k=0.25)  # sunken cheeks
        f.add(E((sx * 0.62, -2.05, 0.4), (0.5, 0.25, 0.2)), k=0.12)  # heavy brow
    f.sub(Cone(P((-0.7, -2.2, -1.5)), P((0.7, -2.2, -1.5)), 0.1 * hs), k=0.05)  # thin wide mouth
    # the hood, its rolled rim round the face, and a seam down the crown
    f.add(hood, k=0.3)
    rim = [P((1.62 * math.cos(a), -1.95 + 0.3 * abs(math.cos(a)), -0.75 + 2.3 * math.sin(a))) for a in np.linspace(-0.35, math.pi + 0.35, 25)]
    for q0, q1 in zip(rim, rim[1:]):  # rolled rim round the face
        f.add(Cone(q0, q1, rf(0.34)), k=0.25)
    seam = [P((0, -1.5 + 4.0 * t, 0.3 + 2.55 * math.sin(math.pi * (0.25 + 0.6 * t)))) for t in np.linspace(0, 1, 9)]
    for q0, q1 in zip(seam, seam[1:]):  # the seam over the crown
        f.add(Cone(q0, q1, rf(0.2)), k=0.15)
    f.add(Ellipsoid(P((0, 1.7, -1.9)), np.array([2.0, 1.4, 2.3]) * hs, J["Rh"]), k=0.8)  # hood falling onto the cape
    # ram-like horns: rooted in the brow under the hood, breaking out through it and curling back, ridged
    for sx in (-1, 1):
        p0, p1, p2 = P((sx * 0.75, -1.5, 1.5)), P((sx * 3.4, -0.6, 3.8)), P((sx * 3.6, 1.7, 1.2))
        p3, p4 = P((sx * 3.3, 0.6, -0.6)), P((sx * 2.7, -0.8, -0.2))
        f.apply_ops(bezier_tube_ops(p0, p1, p2, rf(0.62 * hs), rf(0.36), n=14, k=0.2))
        f.apply_ops(bezier_tube_ops(p2, p3, p4, rf(0.36), rf(0.27), n=7, k=0.08))
        for t in np.linspace(0.3, 0.95, 8):  # annular ridges
            c = (1 - t) ** 2 * p0 + 2 * (1 - t) * t * p1 + t * t * p2
            d = _n(2 * (1 - t) * (p1 - p0) + 2 * t * (p2 - p1))
            f.add(Torus(c, d, rf(0.62 * hs) * (1 - t) + rf(0.36) * t - 0.02, rf(0.14)), k=0.06)
    f.add(Cone(P((0.3, -2.25, -1.45)), P((0.32, -2.3, -1.8)), rf(0.16), _tip(0.08)), k=0.03)  # snaggle tooth
    # ---- lank, matted hair hanging forward and down the back
    for j in range(12):
        a = math.radians((-165 + 70 * j / 5) if j < 6 else (95 + 70 * (j - 6) / 5))
        q0 = P((1.9 * math.sin(a), 0.4 + 1.6 * math.cos(a) * 0.6, 1.2))
        out = _n(J["Rh"] @ np.array([math.sin(a), 0.4 * math.cos(a) + 0.3, 0.0]))
        ln = rng.uniform(5.0, 8.0)
        q2 = q0 + out * 1.2 + np.array([0, 0, -ln])
        q2[2] = max(q2[2], Z(4.0))
        f.apply_ops(bezier_tube_ops(q0, q0 + out * 1.4 + np.array([0, 0, -1.0]), q2, rf(0.45), rf(0.26), n=8, k=0.12))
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
    for j, dx in enumerate((-0.6, 0.6)):  # two charms on cords
        c0 = top - ax * 0.8 + np.array([dx, -0.4, 0])
        c1 = c0 + np.array([dx * 0.3, -0.2, -1.8 - 0.6 * j])
        f.add(Cone(c0, c1, rf(0.26)), k=0.04)
        f.add(Ellipsoid(c1 + np.array([0, 0, -0.4]), (0.4, 0.25, 0.55)), k=0.06)
    # the heartstone on its chain, held up in the clawed left hand
    hs_c = J[("hand", 1)] + np.array([0.0, -0.4, 2.4])
    f.add(_gem(hs_c, 1.2), k=0.0)  # a cut hexagonal stone: table, crown facets, girdle, pavilion
    for j in range(6):  # bright rays from the girdle points: the stone reads as glowing
        a = math.radians(30 + 60 * j)
        u = np.array([math.cos(a), math.sin(a), 0.0])
        g0 = hs_c + u * 1.2 / math.cos(math.radians(30)) * 0.92 + np.array([0, 0, -0.1])
        f.add(Cone(g0, g0 + u * 0.75 + np.array([0, 0, 0.12 * (j % 2 * 2 - 1)]), rf(0.32), _tip(0.12)), k=0.05)
    f.add(Cone(hs_c + np.array([0, 0, -2.1]), hs_c + np.array([0, 0, -1.4]), rf(0.3), rf(0.38)), k=0.05)  # the bail at the culet
    for j in range(5):  # the chain looping down over the fingers
        f.add(Torus(hs_c + np.array([0.3, 0, -2.5 - 0.45 * j]), (1.0, 0, 0) if j % 2 else (0, 1.0, 0), 0.3, rf(0.16)), k=0.04)
    # ragged hem tatters and the shawl's fringe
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
    # ---- lair floor: the soul bag, candles, a cracked hand mirror
    sb = np.array([3.8, -6.6, Z(2.0)])
    gops = [("add", Ellipsoid(sb, (2.9, 2.6, 2.1)), 0.0), ("add", Cone(sb + np.array([0, 0, 1.7]), sb + np.array([0.3, 0.2, 3.2]), 0.8, 0.6), 0.4),
            ("add", Torus(sb + np.array([0.1, 0.05, 2.25]), (0, 0, 1), 0.78, 0.22), 0.05),
            ("add", Ellipsoid(sb + np.array([0.35, 0.25, 3.35]), (0.9, 0.8, 0.35)), 0.2)]  # neck, cord and the gathered mouth
    faces = [(-150, 0.2), (-110, -0.5), (-70, 0.5), (-30, -0.3), (15, 0.6), (60, -0.1), (-90, 1.4)]
    for j, (az, el) in enumerate(faces):  # faces pressing out through the sack: brow, sockets, nose, screaming mouth
        a = math.radians(az)
        nrm = _n(np.array([math.cos(a) * 2.9, math.sin(a) * 2.6, el * 1.4]))
        c = sb + np.array([math.cos(a) * 2.6, math.sin(a) * 2.3, el * 1.3])
        sd = _n(np.cross((0, 0, 1), nrm))
        up = _n(np.cross(nrm, sd))
        M = np.stack([sd, nrm, up], 1)
        gops += [("add", Ellipsoid(c, (0.72, 0.42, 0.92), M), 0.3),
                 ("add", Ellipsoid(c + nrm * 0.3 + up * 0.32, (0.62, 0.22, 0.16), M), 0.12),  # brow
                 ("add", Ellipsoid(c + nrm * 0.42 - up * 0.02, (0.14, 0.18, 0.24), M), 0.08)]  # nose
        for sx in (-1, 1):
            gops.append(("sub", Sphere(c + nrm * 0.42 + sd * sx * 0.3 + up * 0.14, 0.18), 0.04))  # eye sockets
        gops.append(("sub", Ellipsoid(c + nrm * 0.38 - up * 0.45, (0.2, 0.2, 0.28), M), 0.04))  # wailing mouth
    hc = sb + np.array([1.5, -2.1, -0.4])  # a hand pressing out of the sack
    hn = _n(hc - sb)
    gops.append(("add", Ellipsoid(hc, (0.75, 0.75, 0.35), np.stack([_n(np.cross((0, 0, 1), hn)), _n(np.cross(hn, np.cross((0, 0, 1), hn))), hn], 1)), 0.3))
    for t in range(4):
        fq = hc + np.array([0.0, 0.0, 0.7]) + _n(np.cross((0, 0, 1), hn)) * (t - 1.5) * 0.36 + hn * 0.1
        gops.append(("add", Cone(fq - np.array([0, 0, 0.4]), fq + np.array([0, 0, 0.45]), 0.2, 0.17), 0.12))
    for j, c in enumerate(((-7.6, -3.6), (-6.2, -6.2), (-8.6, 0.2))):
        b0 = np.array([c[0], c[1], Z(0.0)])
        hgt = 1.4 + 0.5 * j
        gops += [("add", Cone(b0, b0 + np.array([0, 0, hgt]), 0.55, 0.5), 0.1), ("add", Ellipsoid(b0 + np.array([0, 0, 0.15]), (0.9, 0.9, 0.3)), 0.2),
                 ("add", Ellipsoid(b0 + np.array([0.45, 0, hgt - 0.5]), (0.22, 0.22, 0.45)), 0.1),  # a run of wax
                 ("add", Cone(b0 + np.array([0, 0, hgt]), b0 + np.array([0, 0, hgt + 0.45]), rf(0.2)), 0.04)]
    # the cracked hand mirror, face up in front of her: frame, glass, radiating cracks, a dropped shard
    mc = np.array([-2.4, -8.4, Z(0.3)])
    gops += [("add", Ellipsoid(mc, (1.6, 1.3, 0.3)), 0.0), ("add", Torus(mc + np.array([0, 0, 0.18]), (0, 0, 1), 1.35, 0.22), 0.05),
             ("add", Cone(mc + np.array([1.5, -0.6, 0]), mc + np.array([3.6, -1.6, 0]), 0.34, 0.28), 0.1),
             ("add", Sphere(mc + np.array([3.7, -1.65, 0]), 0.38), 0.05)]
    hit = mc + np.array([0.35, 0.2, 0.32])
    for j in range(6):
        a = math.radians(20 + 60 * j)
        gops.append(("sub", Cone(hit, hit + np.array([math.cos(a), math.sin(a) * 0.85, 0]) * 1.1, 0.075), 0.01))
    gops.append(("add", Box(mc + np.array([-2.0, 1.1, -0.15]), (0.45, 0.3, 0.12), 0.05, rot_matrix(0, 0, 35)), 0.02))
    # cobwebs: a web strung from the staff to the candles, and a sheet web on the flagstones behind her
    stA = butt + ax * 4.2
    hub = np.array([-7.4, -3.0, Z(3.0)])
    anchors = [stA, np.array([-8.6, 0.2, Z(2.6)]), np.array([-6.2, -6.2, Z(2.2)]), np.array([-9.2, -2.4, Z(0.1)]),
               np.array([-7.6, -3.6, Z(1.5)])]
    wr = config.r_haft(0.3)
    for q in anchors:
        gops.append(("add", Cone(hub, q, wr), 0.05))
    for fr in (0.4, 0.72):
        pts = [hub + (q - hub) * fr for q in anchors]
        for q0, q1 in zip(pts, pts[1:] + pts[:1]):
            if np.linalg.norm(q1 - q0) < 4.5:
                gops.append(("add", Cone(q0, q1 + (hub - q1) * 0.0 - np.array([0, 0, 0.1]), wr), 0.05))
    wc = np.array([-3.2, 7.4, Z(0.0)])
    for j in range(7):
        a = math.radians(-40 + 160 * j / 6)
        gops.append(("add", Cone(wc, wc + np.array([math.cos(a), math.sin(a), 0]) * 3.0, config.r_haft(0.28)), 0.03))
    for rr in (1.0, 1.9, 2.7):
        for j in range(6):
            a0, a1 = math.radians(-40 + 160 * j / 6), math.radians(-40 + 160 * (j + 1) / 6)
            q0 = wc + np.array([math.cos(a0), math.sin(a0), 0]) * rr
            q1 = wc + np.array([math.cos(a1), math.sin(a1), 0]) * rr
            gops.append(("add", Cone(q0, (q0 + q1) / 2 + _n(wc - (q0 + q1) / 2) * 0.12 * rr, config.r_haft(0.24)), 0.02))
            gops.append(("add", Cone((q0 + q1) / 2 + _n(wc - (q0 + q1) / 2) * 0.12 * rr, q1, config.r_haft(0.24)), 0.02))
    ground = field_from_ops(gops, config.vox(0.1), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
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
# {"path": "dnd-minis/src/detailed/night_hag.py",
#  "items": [
#   {"id": "detail:night_hag", "name": "Night Hag", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/night_hag.jpg", "hp": 112, "armor_class": 17, "challenge": 5.0, "stat_block": "Night Hag (SRD 5.1)", "engraved": "HP 112",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["slashing"],
#     "environment": ["caves", "feywild", "forest", "jungle", "nine-hells", "ruins", "shadowfell", "swamp", "urban"],
#     "features": ["hood", "hooked nose", "lank hair", "long claws", "ridged horns"],
#     "gear": ["candles", "cobwebs", "heartstone", "hooded robe", "mirror", "skull staff", "soul bag"],
#     "origin": ["britannic", "germanic", "norse", "slavic"],
#     "pose": ["standing tall, holding up a heartstone"],
#     "race": ["night hag"],
#     "resistance": ["bludgeoning", "cold", "fire", "piercing", "slashing"],
#     "role": ["spellcaster"],
#     "weapons": ["claws", "staff"]}}
#  ]}
# ///

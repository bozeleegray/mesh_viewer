"""Deva, Medium, 25 mm base: an angelic celestial messenger alighting on a broken stone outcrop, great
feathered wings swept up and back, long robes streaming in the wind of its landing, a flanged
mace raised high in the right hand and the left hand held out, palm open, a calm, stern face framed by
long hair under a simple circlet.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`), tall and lean, the
legs hidden under the robe, one bare foot with toes stepping down on the stone from under the lifted hem.
Robes: a belted robe with drapery swagged across the chest and hips, flaring into a full skirt of deep
folds billowing back in the wind of the landing, wide sleeves, and a stole over the left shoulder crossing
the chest and streaming out behind. Face: only the kit's cranium and face; soft full cheeks, calm almond
eyes under lowered lids, level brows, a small chin; hair parted in the centre, framing the face and
falling down the back; a fine circlet with a jewel; a halo ring with rays of radiance behind the head.
Wings: raised high and wide on a jointed arm, with seven separated primaries, secondaries, tertials and
two layered rows of coverts, each feather a flat vane of even thickness. Mace: a haft with a spiral grip
wrap, a pommel and a collar, and a head of seven tall, pointed flanges and a top spike, gripped in the
raised fist (`human.fist_ops`); the open left hand is built here with four spread, jointed fingers.

Base (rocky): broken classical masonry: a fluted column stump with a chipped top on a moulded plinth,
a fallen fluted drum, a broken capital with scrolled volutes, stone chips and grass tufts.

Engraved HP 136 (SRD 5.1 Deva).

Conventions: millimetres, Z up, the deva faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere, field_from_ops
from detailed.bone_devil import _frame_z
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import arm_ops, fist_ops, head_ops, open_hand_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops

META = {"name": "Deva", "diam": 25.0, "size": "M", "height": 25.0, "color": (222, 214, 190)}
TAGS = {"category": "monster", "race": "deva", "creature_type": "celestial", "role": "messenger",
        "weapons": ["mace"], "gear": ["mace", "circlet", "robes"], "armor": "none",
        "features": ["feathered wings", "robes", "circlet", "long hair"], "pose": "alighting, mace raised"}
HEAD_TOP = None


def build(seed=1136):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.12, 0.123))
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    rock = np.array([-2.0, 1.0, Z(2.4)])  # the outcrop top she alights on
    pose = {"scale": 0.98, "pelvis": (-0.6, 0.6, Z(17.4)), "pelvis_rot": (-4, 0, 8), "chest_rot": (-6, 0, 10),
            "head_rot": (-4, 0, -10), "span_mul": 0.88, "head_scale": 1.0,
            "ankle": {-1: (-2.0, 0.0, Z(4.2)), 1: (2.6, 4.2, Z(6.6))},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.2, -0.3, -1.0)},
            "hand": {-1: (-5.0, -2.0, Z(29.4)), 1: (5.6, -4.8, Z(19.4))},
            "elbow_pole": {-1: (-1.0, 0.3, -0.4), 1: (0.8, 0.4, -0.6)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=-0.5, chest_mul=0.95)
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.05, bare_forearm=False)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        ops.append(("add", Ellipsoid(an + tf * 1.0 + np.array([0, 0, -0.5]), np.array([0.6, 1.4, 0.5]),
                                     np.stack([_n(np.cross(tf, (0, 0, 1)) + np.array([1e-3, 0, 0])), tf, _n(np.cross(_n(np.cross(tf, (0, 0, 1)) + np.array([1e-3, 0, 0])), tf))], 1)), 0.4))
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.82)
    ops += hb[:2]  # cranium and face only: the kit's brow ridge, cheekbones and jaw angles read old
    det += hd
    # ---- mace raised high in the right fist
    gh = J[("hand", -1)]
    max_ = _n(np.array([0.3, -0.3, 1.0]))
    fb, fd = fist_ops(gh, max_, _n(np.array([-1.0, 0.2, 0.1])), s=0.95, rh=0.45)
    ops += fb
    det += fd
    rhh = config.r_haft(0.45)
    top = gh + max_ * 5.0
    ops += [("add", Cone(gh - max_ * 1.4, top, rhh, rhh), 0.0),
            ("add", Ellipsoid(gh - max_ * 1.65, (0.55, 0.55, 0.42), _frame_z(max_)), 0.08),  # pommel
            ("add", Torus(gh - max_ * 1.25, max_, rhh + 0.05, rf(0.3)), 0.04),
            ("add", Torus(top - max_ * 0.15, max_, rhh + 0.1, rf(0.3)), 0.05)]  # collar under the head
    ref = _n(np.cross(max_, (0, 0, 1)))
    for t in np.linspace(0, 1, 18):  # a spiral grip wrap below the fist
        a = t * 2 * math.pi * 3
        q = gh - max_ * (0.7 + 0.5 * t) + (ref * math.cos(a) + np.cross(max_, ref) * math.sin(a)) * rhh
        ops.append(("add", Sphere(q, rf(0.3)), 0.03))
    mh = top + max_ * 0.95
    ops.append(("add", Ellipsoid(mh, (0.85, 0.85, 1.15), _frame_z(max_)), 0.2))
    for j in range(7):  # flanges: tall, pointed, with a bevelled edge
        ang = 2 * math.pi * j / 7
        d = math.cos(ang) * ref + math.sin(ang) * np.cross(max_, ref)
        Mf = np.stack([np.cross(max_, d), d, max_], 1)
        ops.append(("add", Box(mh + d * 0.9, np.array([config.fdm_pick(0.33, 0.5), 0.6, 1.0]), 0.12, Mf), 0.06))
        ops.append(("add", Cone(mh + d * 1.35 + max_ * 0.7, mh + d * 1.1 + max_ * 1.55, config.fdm_pick(0.32, 0.48), rf(0.3)), 0.05))
    ops.append(("add", Cone(mh + max_ * 1.1, mh + max_ * 2.1, 0.45, rf(0.3)), 0.08))  # top spike
    # the open left hand, held out palm forward: palm, four spread fingers in two joints, thumb
    lh = J[("hand", 1)]
    fwd = _n(np.array([0.3, -0.5, 1.0]))
    pn = _n(np.array([0, -1.0, 0.25]) - fwd * (np.array([0, -1.0, 0.25]) @ fwd))
    sdh = np.cross(pn, fwd)
    fr_ = config.fdm_pick(0.2, 0.42)
    ops.append(("add", Ellipsoid(lh, (0.55, 0.25, 0.62), np.stack([sdh, pn, fwd], 1)), 0.1))
    for j, x in enumerate((-0.36, -0.12, 0.12, 0.36)):
        k0 = lh + fwd * 0.55 + sdh * x
        dv = _n(fwd + sdh * x * 0.5)
        k1 = k0 + dv * (0.55 + 0.1 * (j in (1, 2)))
        k2 = k1 + _n(dv - pn * 0.25) * 0.45
        ops += [("add", Cone(k0, k1, fr_, fr_), 0.04), ("add", Cone(k1, k2, fr_, fr_ * 0.9), 0.03)]
    t0 = lh - sdh * 0.5
    ops.append(("add", Cone(t0, t0 - sdh * 0.45 + fwd * 0.45 - pn * 0.1, fr_ * 1.1, fr_), 0.05))
    # ---- wings swept up and back
    wings = []
    t_f = config.fdm_pick(0.36, 0.55)
    for sx in (-1, 1):  # raised high and wide on a jointed arm: separated primaries, secondaries, layered coverts
        root = Pc((sx * 1.3, 1.6, 1.8))
        elbow = root + np.array([sx * 2.8, 1.6, 3.0])
        wrist = elbow + np.array([sx * 2.0, 0.6, 5.4])
        wtip = wrist + np.array([sx * 0.4, 0.1, 4.2])
        for a_, b_, ra, rb in ((root, elbow, 0.75, 0.55), (elbow, wrist, 0.55, 0.45), (wrist, wtip, 0.45, 0.3)):
            ops_b = bezier_tube_ops(a_, (a_ + b_) / 2 + np.array([sx * 0.4, 0.3, 0]), b_, rf(ra), rf(rb), n=8, k=0.2)
            wings += ops_b[:1] + [(o, p_, 0.03) for o, p_, _ in ops_b[1:]]
        nrm = _n(np.cross(elbow - root, wrist - elbow) * sx)
        if nrm[1] < 0:
            nrm = -nrm

        def feather(a, d, L, w, kk=0.12, nrm=nrm):
            d = _n(d - nrm * (d @ nrm))
            x = _n(np.cross(nrm, d))
            return ("add", Box(a + d * L * 0.5, (w, t_f, L * 0.5), t_f * 0.95, np.stack([x, nrm, d], 1)), kk)
        out_dn = _n(np.array([sx * 0.9, 0.25, -1.0]))
        hdir = _n(wtip - wrist)
        for j in range(7):  # primaries fanning from the hand, separate at their tips
            t = 0.1 + 0.9 * j / 6
            a = wrist + (wtip - wrist) * t
            d = _n(out_dn * (1 - j / 6) * 1.1 + hdir * (j / 6) + np.array([sx * 0.5, 0, 0]))
            wings.append(feather(a, d, 5.0 + 0.45 * j, 0.6))
        for j in range(8):  # secondaries along the forearm
            t = j / 7
            a = elbow + (wrist - elbow) * t
            d = _n(out_dn + np.array([0, 0, -0.25 * (1 - t)]) - np.array([sx * 0.35 * (1 - t), 0, 0]))
            wings.append(feather(a, d, 4.4 + 0.4 * t, 0.66))
        for j in range(3):  # tertials
            a = root + (elbow - root) * (0.35 + 0.3 * j)
            wings.append(feather(a, _n(np.array([sx * 0.3, 0.3, -1.0])), 3.2 + 0.3 * j, 0.64))
        for row, (off, L) in enumerate(((0.2, 2.4), (0.9, 1.6))):  # two rows of coverts layered over the bones
            for seg in ((root, elbow), (elbow, wrist), (wrist, wtip)):
                for t in np.linspace(0.15, 0.85, 3):
                    a = seg[0] + (seg[1] - seg[0]) * t
                    wings.append(feather(a - out_dn * off, out_dn, L, 0.6, 0.15))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(40.0)), h)
    f.apply_ops(ops + wings)
    for op, p, k in det:
        f.apply(p, op, k)
    # ---- robe: bodice, belt, full wind-swept skirt with deep folds, wide sleeves
    f.add(Ellipsoid(Pc((0, -0.2, 0.2)), np.array([3.0, 2.1, 3.0]) * s, Rc), k=0.4)
    pel = J["pelvis"]
    up = Rp @ np.array([0, 0, 1.0])
    f.add(Torus(pel + up * 1.0, up, 2.6 * s, rf(0.4)), k=0.15)  # belt
    wind = np.array([0.4, 1.0, 0.0])
    for j in range(18):  # a full skirt of deep folds, billowing back in the wind of the landing, lifted at the front
        a = 2 * math.pi * j / 18
        d = Rp @ np.array([math.sin(a), -math.cos(a), 0])
        downwind = max(0.0, d @ _n(wind))
        front = max(0.0, -d[1])
        top_ = pel + up * 0.8 + d * 2.5 * s
        hem = Z(0.5 + 2.9 * front ** 1.5)  # the train sweeps the floor behind; the hem lifts at the front, showing the foot
        bot = np.array([pel[0], pel[1], hem]) + d * (3.6 + 1.6 * downwind) + wind * (0.8 + 2.2 * downwind) + np.array([0, 0, 0.5 * math.sin(3 * a)])
        mid = (top_ + bot) / 2 + d * 0.8 + wind * 0.6 * downwind
        ops_f = bezier_tube_ops(top_, mid, bot, 0.95, 1.2 if j % 2 else 0.85, n=8, k=0.55)
        f.apply_ops(ops_f[:1] + [(o, p_, 0.06) for o, p_, _ in ops_f[1:]])
    for zz in (0.6, -0.6):  # drapery folds swagged across the hips and chest
        q0, q1 = Pc((-2.4, -1.9, zz * 2.4 - 1.0)), Pc((2.4, -2.0, zz * 2.4 - 1.6))
        rs_ = config.fdm_pick(0.45, 0.6)
        f.add(Cone(q0, (q0 + q1) / 2 + Rc @ np.array([0, -0.4, -0.6]), rs_, rs_), k=0.3)
        f.add(Cone((q0 + q1) / 2 + Rc @ np.array([0, -0.4, -0.6]), q1, rs_, rs_), k=0.3)
    # a stole over the left shoulder, crossing the chest and streaming out behind in the wind
    st = [Pc((1.8, -1.6, 2.6)), Pc((0.2, -2.1, 0.6)), Pc((-1.8, -1.7, -1.6)), Pc((-2.8, 0.4, -2.4)),
          Pc((-2.2, 3.4, -2.8)) + wind * 1.0, Pc((-1.0, 5.2, -4.6)) + wind * 2.4, Pc((0.5, 6.4, -7.0)) + wind * 3.6]
    tst = config.fdm_pick(0.32, 0.5)
    for i in range(len(st) - 1):
        q0, q1 = st[i], st[i + 1]
        zz = _n(q1 - q0)
        xx = _n(np.cross(zz, np.array([0.3, 0.2, 1.0])))
        yy = np.cross(zz, xx)
        f.add(Box((q0 + q1) / 2, (0.8, tst, np.linalg.norm(q1 - q0) / 2 + 0.25), tst * 0.95, np.stack([xx, yy, zz], 1)), k=0.15)
    # the bare foot stepping down on the stone from under the lifted hem
    an, tf = J[("ankle", -1)], _n(J[("toe", -1)])
    sd_f = _n(np.cross(tf, (0, 0, 1)))
    fc = np.array([an[0], an[1], rock[2] + 0.25]) + tf * 0.9  # planted on the stump
    f.add(Cone(an, fc, 0.55, 0.62), k=0.3)
    f.add(Ellipsoid(fc + tf * 0.3, (0.65, 1.3, 0.45), np.stack([sd_f, tf, np.array([0, 0, 1.0])], 1)), k=0.3)
    for x in (-0.42, -0.14, 0.14, 0.4):
        f.add(Sphere(fc + tf * 1.45 + sd_f * x + np.array([0, 0, -0.08]), rf(0.3)), k=0.08)  # toes
    for sx in (-1, 1):  # wide sleeves
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        f.add(Cone(el, wr - _n(wr - el) * 0.3 + np.array([0, 0.6, -0.6]), 0.9, 1.5), k=0.3)
    # ---- face: calm, stern brow; long hair streaming back; a simple circlet
    # ---- a serene, idealised face; hair framing it; a fine circlet; a radiant halo behind the head
    Rh, hs = J["Rh"], J["hs"]
    for sx in (-1, 1):
        f.add(Ellipsoid(P((sx * 0.85, -1.45, -0.8)), np.array([0.6, 0.55, 0.6]) * hs, Rh), k=0.45)  # smooth, full cheeks
        f.sub(Ellipsoid(P((sx * 0.6, -2.12, -0.05)), np.array([0.42, 0.22, 0.3]) * hs, Rh), k=0.1)  # calm almond eyes
        f.add(Ellipsoid(P((sx * 0.6, -1.97, -0.08)), np.array([0.32, 0.18, 0.2]) * hs, Rh), k=0.04)
        f.add(Ellipsoid(P((sx * 0.6, -2.05, 0.1)), np.array([0.38, 0.12, 0.1]) * hs, Rh), k=0.05)  # lowered lids
        f.add(Cone(P((sx * 0.25, -2.1, 0.42)), P((sx * 1.0, -1.9, 0.5)), 0.08, 0.06), k=0.05)  # level brows
    f.add(Ellipsoid(P((0, -1.65, -1.8)), np.array([0.48, 0.45, 0.42]) * hs, Rh), k=0.35)  # small rounded chin
    f.add(Ellipsoid(P((0, 0.3, 0.75)), np.array([2.06, 2.3, 2.0]) * hs, Rh), k=0.3)  # hair over the crown
    for sx in (-1, 1):
        f.add(Ellipsoid(P((sx * 0.95, -1.35, 1.15)), np.array([1.05, 0.7, 0.55]) * hs, Rh @ np.array([[math.cos(math.radians(sx * 28)), 0, math.sin(math.radians(sx * 28))], [0, 1, 0], [-math.sin(math.radians(sx * 28)), 0, math.cos(math.radians(sx * 28))]])), k=0.3)
    f.sub(Cone(P((0, -2.0, 1.9)), P((0, 1.2, 2.3)), 0.12, 0.1), k=0.04)  # a centre parting
    circ = [f.surface_point(P((0, 0.15, 1.05 - 0.3 * math.cos(a))), Rh @ np.array([math.sin(a), -math.cos(a), 0.0]), t_max=4.0)
            for a in np.linspace(0, 2 * math.pi, 21)[:-1]]
    for q0, q1 in zip(circ, circ[1:] + circ[:1]):  # a fine circlet
        if q0 is not None and q1 is not None:
            f.add(Cone(q0, q1, rf(0.3), rf(0.3)), k=0.05)
    if circ[0] is not None:
        f.add(Ellipsoid(circ[0] + Rh @ np.array([0, -0.1, 0.1]), (0.3, 0.14, 0.4), Rh), k=0.05)  # its jewel
    for j in range(11):  # long hair: locks framing the face and falling down the back
        a = -1.5 + 3.0 * j / 10
        root = P((1.75 * math.sin(a), 0.3 + 0.4 * math.cos(a), 1.1 - 0.4 * abs(a)))
        flow = np.array([0.7 * math.sin(a) + 0.5, 2.4 + 1.2 * math.cos(a) + rng.uniform(0, 0.8), -3.8 - rng.uniform(0, 1.0)])
        ops_l = bezier_tube_ops(root, root + flow * 0.5 + np.array([0, 0.4, 0.6]), root + flow, rf(0.42), rf(0.3), n=9, k=0.18)
        f.apply_ops(ops_l[:1] + [(o, p_, 0.04) for o, p_, _ in ops_l[1:]])
    hl_c = P((0, 1.9, 1.0))
    hn = _n(Rh @ np.array([0, 1.0, 0.25]))
    f.add(Torus(hl_c + hn * 0.9, hn, 2.5 * hs, rf(0.32)), k=0.08)  # the halo, a ring behind the head
    for j in range(12):  # rays of radiance standing off the ring
        a = 2 * math.pi * j / 12
        e1 = _n(np.cross(hn, (0, 0, 1)))
        dv = math.cos(a) * e1 + math.sin(a) * np.cross(hn, e1)
        q0 = hl_c + hn * 0.9 + dv * 2.5 * hs
        if dv[2] > -0.3:
            f.add(Cone(q0, q0 + dv * (0.9 if j % 2 else 0.55), rf(0.36), rf(0.3)), k=0.05)
    f.add(Cone(P((0, 1.4, 0.8)), hl_c + hn * 0.9 - _n(Rh @ np.array([0, 0, 1.0])) * 0.0 + np.array([0, 0, -2.5 * hs]) * 0.0, rf(0.4), rf(0.4)), k=0.1)  # a stem holding it
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- broken classical masonry: she alights on a fluted column stump on a moulded plinth; a fallen drum
    # and a broken capital lie beside it; grass tufts
    pc = rock[:2]

    def drum(c, z0, z1, r):
        def fn(X, Y, Zz):
            return np.maximum(np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2) - r, np.maximum(z0 - Zz, Zz - z1))
        return Func(fn, (c[0] - r, c[1] - r, z0), (c[0] + r, c[1] + r, z1))
    gops = [("add", Box(np.r_[pc, Z(0.0)], np.array([4.4, 4.4, 0.9]), 0.25), 0.05),  # square plinth
            ("add", Box(np.r_[pc, Z(0.9)], np.array([3.9, 3.9, 0.3]), 0.2), 0.05),
            ("add", Torus(np.r_[pc, Z(1.35)], (0, 0, 1), 3.2, 0.42), 0.1),  # torus moulding at the column's foot
            ("add", drum(pc, Z(1.2), rock[2] - 0.1, 3.0), 0.1)]  # the stump
    for j in range(16):  # flutes
        a = 2 * math.pi * j / 16
        q = np.array([pc[0] + 3.0 * math.cos(a), pc[1] + 3.0 * math.sin(a)])
        gops.append(("sub", Cone(np.r_[q, Z(1.9)], np.r_[q, rock[2] + 0.6], 0.28, 0.28), config.fdm_pick(0.05, 0.15)))
    for j in range(5):  # the stump's broken top: chipped and uneven
        a = 2 * math.pi * j / 5 + 0.4
        q = np.array([pc[0] + 2.6 * math.cos(a), pc[1] + 2.6 * math.sin(a), rock[2] + 0.2])
        gops.append(("sub", Ellipsoid(q, (1.0, 0.8, 0.5)), 0.1))
    fd = np.array([5.5, -6.0, Z(1.6)])  # a fallen drum lying on its side
    ax_ = _n(np.array([1.0, 0.45, 0]))
    gops.append(("add", Cone(fd - ax_ * 1.6, fd + ax_ * 1.6, 1.8, 1.8), 0.1))
    gops.append(("sub", Sphere(fd + ax_ * 3.1 + np.array([0, 0, 1.0]), 1.8), 0.1))  # a broken end
    for j in range(10):
        a = 2 * math.pi * j / 10
        e1 = _n(np.cross(ax_, (0, 0, 1)))
        dv = math.cos(a) * e1 + math.sin(a) * np.array([0, 0, 1.0])
        gops.append(("sub", Cone(fd - ax_ * 1.3 + dv * 1.8, fd + ax_ * 1.3 + dv * 1.8, 0.24, 0.24), 0.05))
    cp = np.array([-6.0, -5.5, Z(0.9)])  # a broken capital with scrolled volutes
    gops += [("add", Box(cp, np.array([1.9, 1.5, 0.9]), 0.25, _rz(25)), 0.1),
             ("add", Box(cp + np.array([0, 0, 1.05]), np.array([2.1, 1.7, config.fdm_pick(0.25, 0.45)]), 0.1, _rz(25)), 0.05)]
    for sg in (-1, 1):
        vq = cp + _rz(25) @ np.array([sg * 1.9, -1.3, 0.3])
        gops.append(("add", Torus(vq, _rz(25) @ np.array([0, 1.0, 0]), 0.55, config.fdm_pick(0.3, 0.5)), 0.05))
        gops.append(("add", Sphere(vq, 0.32), 0.05))
    for _ in range(5):  # stone chips
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(6.5, 10.0)
        gops.append(("add", Box((r * math.cos(a), r * math.sin(a), Z(0.25)), np.array([0.6, 0.45, 0.35]) * rng.uniform(0.8, 1.3), 0.12, _rz(rng.uniform(0, 180))), 0.05))
    for _ in range(5):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(7.0, 10.5)
        c = np.array([r * math.cos(a), r * math.sin(a), Z(-0.1)])
        for k_ in range(4):
            d = _n(np.array([rng.normal() * 0.4, rng.normal() * 0.4, 1.0]))
            gops.append(("add", Cone(c, c + d * rng.uniform(1.0, 1.6), config.fdm_pick(0.32, 0.55), config.fdm_pick(rf(0.3), 0.5)), 0.05))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def _rz(deg):
    a = math.radians(deg)
    return np.array([[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1.0]])


def measure_height(m):
    """Crown of the head above the base top (wings and mace excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/deva.py",
#  "items": [
#   {"id": "detail:deva", "name": "Deva", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/deva.jpg", "hp": 136, "armor_class": 17, "challenge": 10.0, "stat_block": "Deva (SRD 5.1)", "engraved": "HP 136",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "damage": ["bludgeoning", "radiant"],
#     "environment": ["astral-plane", "temple"],
#     "features": ["circlet", "feathered wings", "long hair", "robes"],
#     "gear": ["circlet", "mace", "robes"],
#     "pose": ["alighting, mace raised"],
#     "race": ["deva"],
#     "resistance": ["bludgeoning", "piercing", "radiant", "slashing"],
#     "role": ["messenger"],
#     "weapons": ["mace"]}}
#  ]}
# ///

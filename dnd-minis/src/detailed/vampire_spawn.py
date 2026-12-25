"""Vampire Spawn, Medium, 25 mm base: a feral, half-starved thrall of a vampire crouched like a beast on
the broken lid of its coffin in a crypt, one clawed hand braced on the lid and the other reaching up,
lips peeled back over long fangs, hissing, its fine clothes now rags hanging off an emaciated frame.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), in a low
predatory crouch, ready to spring. It is emaciated: ribs and a sternum laid along the bare chest
(`surface_line`), a hollow belly, vertebrae knobbing through the back and sinews corded along the
forearms. Hands: long claws (`ghoul._hand`), splayed wide and hooked. Face: sunken cheeks, a heavy brow
over deep-set eyes, large bat-like ears (broad forward-facing plates with a ridge, a hollow and a notch),
a wide snarling gape with peeled-back lips and snarl creases, long upper and lower fangs, slicked-back
hair. Clothes: a torn shirt that hangs open down the front with ragged edges and torn tags, a ragged
lower hem with torn tails, ripped sleeves, shoulder seams, tears in the back over the spine and a tall
frilled collar of layered ruffles. Breeches have a waistband (`human.add_strap`), frayed tears on the
thighs and frayed hems below the knee. The feet are bare and clawed.

Base (flagstone): a crypt floor with a stone coffin, its cracked lid slid half off. The lid has a moulded
border and a skull with bat wings in relief (no cross). Burial cloth spills over the open end in merging
folds and pools on the floor. A cobweb is strung across the coffin's foot corner. There are two guttered
candles with melted rims, wax drips and pools, scattered bones (`parts.bone_ops`), a skull
(`parts.skull_ops`) and earth clods. For FDM, the coffin walls are thickened.

Engraved HP 82 (SRD 5.1 Vampire Spawn).

Conventions: millimetres, Z up, the spawn faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.ghoul import _hand
from detailed.folk import Torus
from detailed.human import add_strap, arm_ops, head_ops, leg_ops, solve_pose, surface_ring, torso_ops
from detailed.parts import bezier_tube_ops, bone_ops, skull_ops

META = {"name": "Vampire Spawn", "diam": 25.0, "size": "M", "height": 25.0, "color": (170, 160, 170)}
TAGS = {"category": "monster", "race": "vampire spawn", "creature_type": "undead", "role": "predator",
        "weapons": ["claws", "bite"], "gear": ["coffin"], "armor": "none",
        "features": ["fangs", "claws", "pointed ears", "rags", "gaunt"], "pose": "feral crouch on a coffin lid"}
HEAD_TOP = None


def _fr(z, y):
    """Frame whose z axis is z and whose y axis is as close to y as possible."""
    z = _n(z)
    y = np.asarray(y, float)
    y = _n(y - z * (y @ z)) if np.linalg.norm(y - z * (y @ z)) > 1e-6 else _n(np.cross(z, (1.0, 0, 0)))
    return np.stack([np.cross(y, z), y, z], 1)


def surface_line(f, pts_o, d, push=0.0):
    """Points where rays from each origin along d (one vector, or one per origin) meet the surface."""
    out = []
    for i, o in enumerate(pts_o):
        dv = d[i] if np.ndim(d) == 2 else d
        tp = f.surface_point(o, dv, t_max=6.0)
        if tp is not None:
            out.append(tp + np.asarray(dv) * push)
    return out


def build(seed=1082):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.08, 0.084))
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    # the coffin: a stone box, lid slid half off at an angle
    cc = np.array([0.5, 1.5, Z(2.0)])
    Rco = rot_matrix(0, 0, 20)
    lid_c = cc + Rco @ np.array([-0.8, -1.4, 2.6])
    Rl = Rco @ rot_matrix(-6, 4, 0)
    top = lid_c[2] + 0.55
    pose = {"scale": 0.92, "pelvis": (0.6, 2.2, top + 6.2), "pelvis_rot": (34, 0, -8), "chest_rot": (40, 0, -8),
            "head_rot": (-62, 0, 10), "span_mul": 0.9, "head_scale": 1.0,
            "ankle": {-1: (-2.0, 2.6, top + 1.1), 1: (2.6, 3.4, top + 1.1)},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "knee_pole": {-1: (-0.6, -1.0, 0.4), 1: (0.6, -1.0, 0.4)},
            "hand": {-1: (-2.6, -4.2, top + 1.0), 1: (4.4, -5.4, top + 9.6)},
            "elbow_pole": {-1: (-1.0, 0.3, 0.2), 1: (1.0, 0.0, -0.6)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=-0.8, chest_mul=0.88)
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.92, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=1.0)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        sd = np.cross(tf, (0, 0, 1))
        fc = np.array([an[0], an[1], top + 0.45]) + tf * 0.9
        ops.append(("add", Ellipsoid(fc, (0.65, 1.3, 0.45), np.stack([sd, tf, np.array([0, 0, 1.0])], 1)), 0.35))
        ops.append(("add", Cone(an, fc, 0.6, 0.55), 0.3))
        for a in (-1, 0, 1):
            d = _n(tf + sd * a * 0.4)
            ops.append(("add", Cone(fc + d * 1.0, fc + d * 1.8 + np.array([0, 0, -0.3]), 0.3, rf(0.27)), 0.05))
    hb, hd, P = head_ops(J, ears=True, hair="short", jaw=0.92)
    ops += hb
    det += hd
    hops = OpList()
    _hand(hops, J[("wrist", -1)], _n(J[("hand", -1)] - J[("elbow", -1)]), np.array([0, 0, -1.0]), s=1.08, spread=44.0, curl=48.0, talon=1.25)
    _hand(hops, J[("wrist", 1)], _n(J[("hand", 1)] - J[("elbow", 1)]), np.array([0, -1.0, 0.2]), s=1.12, spread=52.0, curl=62.0, talon=1.3)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(26.0)), h)
    f.apply_ops(ops)
    for op, p, k in det + hops.ops:
        f.apply(p, op, k)
    hs, Rh = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    # ---- face: sunken cheeks, heavy brow, deep eyes, pointed ears, hissing mouth with fangs
    f.add(E((0, -1.95, 0.45), (1.3, 0.38, 0.3)), k=0.25)
    for sx in (-1, 1):
        f.sub(E((sx * 1.0, -1.5, -1.0), (0.4, 0.6, 0.5)), k=0.25)  # sunken cheeks
        f.sub(Sphere(P((sx * 0.6, -2.15, 0.0)), 0.38 * hs), k=0.1)
        # large, bat-like ears: a broad plate swept up and back to a point, with a ridge and a notched rear edge
        ea, eb = P((sx * 1.85, 0.3, -0.1)), P((sx * 3.1, 1.0, 1.15))
        ez = _n(eb - ea)
        ey = _n(Rh @ np.array([sx * 0.45, -1.0, 0.0]))  # the broad face of the ear turned forward, cupping sound
        te = config.fdm_pick(0.3, 0.5)
        f.add(Box((ea + eb) / 2, np.array([0.95 * hs, te, np.linalg.norm(eb - ea) / 2 + 0.2]), te * 0.95, _fr(ez, ey)), k=0.18)
        f.add(Cone(ea, eb + ez * 0.55, rf(0.3), rf(0.27)), k=0.1)  # ear ridge and tip
        f.sub(Ellipsoid((ea + eb) / 2 + ey * 0.42 + ez * 0.1, (0.5, 0.25, 0.75), _fr(ez, ey)), k=0.1)  # hollow of the ear
        f.sub(Sphere((ea + eb) / 2 + _fr(ez, ey)[:, 0] * sx * 1.0 * hs + ez * 0.2, 0.3), k=0.04)  # notch
    f.sub(E((0, -2.25, -1.75), (0.95, 0.55, 0.62)), k=0.1)  # wide, gaping hiss
    for sx in (-1, 1):
        f.add(Cone(P((sx * 0.42, -2.25, -1.05)), P((sx * 0.38, -2.4, -2.05)), rf(0.36), rf(0.27)), k=0.04)  # long upper fangs
        f.add(Cone(P((sx * 0.6, -2.2, -2.45)), P((sx * 0.56, -2.32, -1.85)), rf(0.33), rf(0.27)), k=0.04)  # lower fangs
        f.add(E((sx * 0.75, -2.15, -1.2), (0.42, 0.28, 0.16)), k=0.1)  # snarling upper lip peeled back
        f.add(Cone(P((sx * 0.35, -1.95, -0.25)), P((sx * 0.85, -1.9, -0.7)), rf(0.3), rf(0.3)), k=0.15)  # snarl creases by the nose
    for j in range(6):  # slicked-back hair
        x = -1.2 + 0.48 * j
        q = P((x, -0.6, 1.9))
        f.apply_ops(bezier_tube_ops(q, P((x * 1.05, 1.0, 2.2)), P((x * 0.9, 2.4, 0.6)), rf(0.42), rf(0.3), n=8, k=0.15))
    # ---- torn open shirt with a ragged frilled collar, tattered breeches
    # emaciated: ribs and sternum standing out on the bare chest in the open shirt, a hollow belly
    fwd = Rc @ np.array([0, -1.0, 0])
    for i in range(5):
        zz = 1.3 - 0.75 * i
        for sx in (-1, 1):
            o = [Pc((sx * (0.3 + 0.4 * u), -3.0, zz - 0.45 * u * u)) for u in np.linspace(0, 1, 5)]
            line = surface_line(f, o, fwd)
            for a_, b_ in zip(line[:-1], line[1:]):
                f.add(Cone(a_, b_, rf(0.3), rf(0.3)), k=0.08)  # rib
    sl = surface_line(f, [Pc((0, -3.0, z)) for z in np.linspace(1.6, -1.2, 5)], fwd)
    for a_, b_ in zip(sl[:-1], sl[1:]):
        f.add(Cone(a_, b_, rf(0.34), rf(0.3)), k=0.1)  # sternum
    f.sub(Ellipsoid(Pc((0, -2.1, -2.6)), np.array([1.4, 0.6, 1.0]) * s, Rc), k=0.4)  # hollow belly
    # torn shirt: a loose shell over the back and sides, hanging open down the front with ragged edges
    f.add(Ellipsoid(Pc((0, 0.45, 0.3)), np.array([2.95, 2.1, 2.95]) * s, Rc), k=0.3)
    f.sub(Ellipsoid(Pc((0, -2.3, 0.2)), np.array([1.35, 1.4, 3.0]) * s, Rc), k=0.15)  # shirt hangs open down the front
    for sx in (-1, 1):  # the open front edges, each a ragged hem
        o = [Pc((sx * 1.5, -3.0, z)) for z in np.linspace(2.0, -2.3, 8)]
        line = surface_line(f, o, _n(fwd + Rc @ np.array([-sx * 0.35, 0, 0])))
        for a_, b_ in zip(line[:-1], line[1:]):
            f.add(Cone(a_, b_, config.fdm_pick(0.3, 0.45), config.fdm_pick(0.3, 0.45)), k=0.08)
        for q in line[2::2]:  # torn tags along the edge
            f.add(Cone(q, q + Rc @ np.array([sx * 0.2, -0.15, -0.75]) * s, config.fdm_pick(0.3, 0.45), rf(0.28)), k=0.06)
    back = Rc @ np.array([0, 1.0, 0])
    upc = Rc @ np.array([0, 0, 1.0])
    hem = surface_ring(f, Pc((0, 0.3, -2.4)), upc, back, 0.0, n=16, out=0.03, arc=(-2.2, 2.2))
    add_strap(f, hem, Pc((0, 0.3, -2.4)), 0.55, config.fdm_pick(0.34, 0.5), closed=False, k=0.08)  # the shirt's ragged lower hem
    for j, q in enumerate(hem):
        if j % 2 == 0:
            f.add(Cone(q, q - upc * (0.6 + 0.4 * ((j * 7) % 3) / 2) * s + _n(q - Pc((0, 0.3, -2.4))) * 0.12,
                       config.fdm_pick(0.34, 0.5), rf(0.28)), k=0.06)  # torn tails
    for sx in (-1, 1):  # shoulder seams and a crease down each side of the back
        a_, b_ = J["neck"] + Rc @ np.array([sx * 0.9, 0.2, -0.2]) * s, J[("sh", sx)] + Rc @ np.array([0, 0.1, 0.4]) * s
        sl2 = surface_line(f, [a_ + (b_ - a_) * u + upc * 2.0 for u in np.linspace(0, 1, 4)], -upc)
        for p0, p1 in zip(sl2[:-1], sl2[1:]):
            f.add(Cone(p0, p1, rf(0.28), rf(0.28)), k=0.06)
    for z, x in ((0.9, -0.6), (-0.5, 0.9)):  # tears in the back showing the spine and ribs beneath
        tp = f.surface_point(Pc((x, 3.0, z)), -back, t_max=6.0)
        if tp is not None:
            f.sub(Ellipsoid(tp, np.array([0.55, 0.35, 0.85]) * s, Rc @ rot_matrix(0, 25 * np.sign(x), 0)), k=0.08)
    sp_pts = surface_line(f, [Pc((0, 3.0, z)) for z in np.linspace(2.4, -2.6, 9)], -back)
    for q in sp_pts:
        f.add(Ellipsoid(q + back * 0.05, np.array([0.52, 0.42, 0.4]) * s, Rc), k=0.06)  # vertebrae knobbing through the back
    for sx in (-1, 1):  # ripped sleeves: jagged flaps hanging off the upper arm
        S, El = J[("sh", sx)], J[("elbow", sx)]
        ax = _n(El - S)
        c0 = S + (El - S) * 0.55
        ring = surface_ring(f, c0, ax, np.array([0, 0, 1.0]), 0.0, n=9, out=0.0)
        for j, q in enumerate(ring):
            ln = (0.5 + 0.5 * ((j * 5) % 3) / 2) * s
            f.add(Cone(q, q + ax * ln + _n(q - c0) * 0.1, config.fdm_pick(0.3, 0.45), rf(0.28)), k=0.08)
        # sinews: tendons along the bare forearm
        W = J[("wrist", sx)]
        fa = _n(W - El)
        for a in (0.8, 2.6):
            dv = math.cos(a) * _n(np.cross(fa, (0, 0, 1))) + math.sin(a) * np.cross(fa, _n(np.cross(fa, (0, 0, 1))))
            tl = surface_line(f, [El + (W - El) * u - dv * 2.0 for u in np.linspace(0.2, 0.9, 5)], dv)
            for a_, b_ in zip(tl[:-1], tl[1:]):
                f.add(Cone(a_, b_, rf(0.26), rf(0.26)), k=0.08)
    for j in range(10):  # frilled collar standing up round the neck
        a = -math.pi * 0.75 + j * math.pi * 1.5 / 9
        q = J["neck"] + Rc @ np.array([1.5 * math.sin(a), -1.2 * math.cos(a) + 0.2, -0.3]) * s
        d = _n(Rc @ np.array([math.sin(a), -math.cos(a), 0.6]))
        f.add(Ellipsoid(q + d * 0.5, (0.62, 0.7, config.fdm_pick(0.3, 0.45)), _fr(d, Rc @ np.array([0, 0, 1.0]))), k=0.08)  # a ruffle
        f.add(Ellipsoid(q + d * 0.95 + Rc @ np.array([0, 0, 0.25]), (0.45, 0.55, config.fdm_pick(0.3, 0.45)), _fr(d, Rc @ np.array([0, 0, 1.0])) @ rot_matrix(0, 0, 30 * (-1) ** j)), k=0.06)
    for j in range(9):  # ragged shirt tails
        a = 2 * math.pi * j / 9
        d = Rp @ np.array([math.sin(a), -math.cos(a), 0])
        if d[1] < -0.6:
            continue
        q = J["pelvis"] + Rp @ np.array([0, 0, 1.2]) * s + d * 2.3 * s
        ln = rng.uniform(1.6, 2.6)
        f.add(Cone(q, q + d * 0.5 + Rp @ np.array([0, 0, -ln]), 0.55, 0.42), k=0.2)
    # breeches: a waistband with a lacing and tears on the thighs
    up = Rp @ np.array([0, 0, 1.0])
    wb = surface_ring(f, J["pelvis"] + up * 0.9, up, Rp @ np.array([0, -1.0, 0]), 0.0, n=18, out=0.02)
    add_strap(f, wb, J["pelvis"] + up * 0.9, 0.7, config.fdm_pick(0.32, 0.5), closed=True, k=0.1)
    for sx in (-1, 1):
        hp, kn = J[("hip", sx)] if ("hip", sx) in J else J["pelvis"] + Rp @ np.array([sx * 1.2, 0, -0.8]) * s, J[("knee", sx)]
        for u, a in ((0.45, 0.4), (0.7, -0.6)):
            c = hp + (kn - hp) * u
            ax = _n(kn - hp)
            ref = _n(np.cross(ax, (0, 0, 1)))
            dv = math.cos(a) * np.cross(ax, ref) + math.sin(a) * ref
            tp = f.surface_point(c, dv, t_max=4.0)
            if tp is not None:
                f.sub(Ellipsoid(tp, np.array([0.45, 0.3, 0.7]) * s, _fr(ax, dv)), k=0.06)  # a tear
                for e in (-1, 1):
                    f.add(Cone(tp + ax * e * 0.6 * s, tp + ax * e * 0.6 * s + dv * 0.15 + ref * 0.3, rf(0.28), rf(0.27)), k=0.05)  # frayed threads
    for sx in (-1, 1):  # frayed breeches hems below the knee
        kn, an = J[("knee", sx)], J[("ankle", sx)]
        c = kn + (an - kn) * 0.3
        ax = _n(an - kn)
        for j in range(6):
            ang = 2 * math.pi * j / 6
            ref = _n(np.cross(ax, (0, 0, 1)))
            d = math.cos(ang) * ref + math.sin(ang) * np.cross(ax, ref)
            f.add(Cone(c + d * 0.75, c + d * 0.8 + ax * rng.uniform(0.6, 1.1), 0.42, 0.33), k=0.1)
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
    # ---- crypt: stone coffin with its lid slid half off, a guttered candle, earth
    gops = [("add", Box(cc, np.array([3.6, 7.4, 2.0]), 0.3, Rco), 0.0),
            ("sub", Box(cc + np.array([0, 0, 0.8]), np.array([config.fdm_pick(2.9, 2.35), config.fdm_pick(6.7, 6.15), 1.6]), 0.2, Rco), 0.1),  # walls 1.25 thick for FDM
            ("add", Box(lid_c, np.array([3.9, 7.6, 0.55]), 0.3, Rl), 0.05)]
    gops.append(("sub", Cone(lid_c + Rl @ np.array([-2.0, 2.0, 0.6]), lid_c + Rl @ np.array([1.6, -1.0, 0.6]), 0.16, 0.16), 0.02))  # crack
    for j in range(3):  # carved band on the coffin side
        gops.append(("sub", Box(cc + Rco @ np.array([3.62, -4.0 + 4.0 * j, 0.2]), np.array([0.15, 1.2, 0.7]), 0.1, Rco), 0.03))
    L_ = lambda q: lid_c + Rl @ np.asarray(q, float)  # noqa: E731
    for sx in (-1, 1):  # moulded border round the lid top
        gops.append(("add", Box(L_((sx * 3.4, 0, 0.58)), np.array([config.fdm_pick(0.3, 0.45), 7.1, config.fdm_pick(0.18, 0.3)]), 0.12, Rl), 0.04))
        gops.append(("add", Box(L_((0, sx * 7.1, 0.58)), np.array([3.4, config.fdm_pick(0.3, 0.45), config.fdm_pick(0.18, 0.3)]), 0.12, Rl), 0.04))
    # a skull in relief at the head of the lid, with bat wings spread behind it (no cross)
    sk = L_((0.2, 4.4, 0.55))
    gops += [("add", Ellipsoid(sk, (1.1, 1.25, 0.45), Rl), 0.2),
             ("add", Ellipsoid(L_((0.2, 3.25, 0.5)), (0.7, 0.55, 0.35), Rl), 0.15)]  # jaw
    for sx in (-1, 1):
        gops.append(("sub", Ellipsoid(L_((0.2 + sx * 0.45, 4.25, 1.0)), (0.32, 0.36, 0.3), Rl), 0.06))  # sockets
        for k_ in range(3):  # wing fingers fanning out
            a = math.radians(20 + 28 * k_)
            gops.append(("add", Cone(L_((0.2 + sx * 0.9, 4.6, 0.62)), L_((0.2 + sx * (0.9 + 2.0 * math.cos(a)), 4.6 + 2.0 * math.sin(a) - 0.6, 0.62)),
                                     0.28, 0.22), 0.06))
        gops.append(("add", Ellipsoid(L_((0.2 + sx * 1.8, 4.9, 0.55)), (1.0, 0.8, 0.22), Rl @ rot_matrix(0, 0, sx * 25)), 0.15))  # wing membrane
    gops.append(("sub", Cone(L_((0.2, 3.6, 0.95)), L_((0.2, 3.85, 0.95)), 0.16, 0.16), 0.03))  # nasal cavity
    # burial cloth spilling over the open end of the coffin and pooling on the floor
    C_ = lambda q: cc + Rco @ np.asarray(q, float)  # noqa: E731
    cp = [C_((0.4, 6.3, 1.2)), C_((0.7, 7.6, 2.4)), C_((1.0, 8.3, 0.2)), C_((1.3, 9.0, -1.75))]
    ts_ = np.linspace(0, 1, 18)
    bez = [(1 - u) ** 3 * cp[0] + 3 * (1 - u) ** 2 * u * cp[1] + 3 * (1 - u) * u * u * cp[2] + u ** 3 * cp[3] for u in ts_]
    side = Rco @ np.array([1.0, 0, 0])
    rcl = config.fdm_pick(0.42, 0.55)
    for e in (-1.0, -0.5, 0.0, 0.5, 1.0):  # the sheet as parallel, merging folds that widen as it falls
        path = [q + side * e * (1.1 + 0.7 * u) + np.array([0, 0, 0.12 * math.sin(3.0 * e + 6.0 * u)]) for q, u in zip(bez, ts_)]
        for i, (a_, b_) in enumerate(zip(path[:-1], path[1:])):
            gops.append(("add", Cone(a_, b_, rcl, rcl), 0.25 if i == 0 else 0.05))
    gops.append(("add", Ellipsoid(C_((1.3, 9.3, -1.85)), (2.0, 1.1, 0.3), Rco), 0.3))  # the cloth pooled on the floor
    # cobweb across the foot corner of the coffin
    wc = C_((4.6, -8.2, -0.8))
    anchors = [C_((3.6, -6.0, 1.8)), C_((3.6, -8.0, 1.6)), C_((2.6, -7.4, 1.8)), C_((5.2, -7.0, -2.0)), C_((4.0, -9.0, -2.0)), C_((5.6, -8.8, -2.0))]
    wr = config.fdm_pick(0.3, 0.5)
    for a in anchors:
        gops.append(("add", Cone(wc, a, wr, wr), 0.02))
    for u in (0.45, 0.8):
        ring = [wc + (a - wc) * u for a in anchors]
        for a, b in zip(ring, ring[1:] + ring[:1]):
            gops.append(("add", Cone(a, b, wr, wr), 0.02))
    for kc, hgt in ((np.array([-8.0, -5.0, Z(0.0)]), 1.6), (np.array([-6.6, -6.6, Z(0.0)]), 0.9)):  # two guttered candles
        gops += [("add", Cone(kc, kc + np.array([0, 0, hgt]), 0.6, 0.55), 0.1),
                 ("add", Ellipsoid(kc + np.array([0, 0, 0.1]), (1.2, 1.1, 0.35)), 0.3),  # wax pool
                 ("add", Torus(kc + np.array([0, 0, hgt + 0.05]), (0, 0, 1.0), 0.48, config.fdm_pick(0.2, 0.32)), 0.06),  # melted rim
                 ("add", Cone(kc + np.array([0, 0, hgt]), kc + np.array([0, 0, hgt + 0.6]), rf(0.28), rf(0.27)), 0.05)]
        for a in (0.4, 2.2, 4.0):  # wax drips running down its side
            dv = np.array([math.cos(a), math.sin(a), 0.0])
            ln = 0.5 + 0.3 * (a % 1.0)
            gops += [("add", Cone(kc + dv * 0.58 + np.array([0, 0, hgt]), kc + dv * 0.62 + np.array([0, 0, hgt - ln]), 0.26, 0.3), 0.05),
                     ("add", Sphere(kc + dv * 0.64 + np.array([0, 0, hgt - ln - 0.05]), 0.33), 0.04)]
    # scattered bones and a skull
    gops += bone_ops(np.array([6.6, -6.4, Z(0.4)]), np.array([8.8, -3.8, Z(0.4)]), r=0.42, knob=0.75)
    gops += bone_ops(np.array([4.2, -8.6, Z(0.35)]), np.array([6.3, -9.2, Z(0.35)]), r=0.36, knob=0.62)
    gops += skull_ops(np.array([-8.4, 3.6, Z(0.55)]), yaw=40.0, pitch=-10.0, scale=0.55, jaw=False)
    for _ in range(5):
        a, r = rng.uniform(3.8, 6.0), rng.uniform(8.0, 10.0)
        gops.append(("add", Ellipsoid((r * math.cos(a), r * math.sin(a), Z(0.0)), (0.8, 0.6, 0.35)), 0.2))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (raised claw excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/vampire_spawn.py",
#  "items": [
#   {"id": "detail:vampire_spawn", "name": "Vampire Spawn", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/vampire_spawn.jpg", "hp": 82, "armor_class": 15, "challenge": 5.0, "stat_block": "Vampire Spawn (SRD 5.1)", "engraved": "HP 82",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["necrotic", "piercing", "slashing"],
#     "environment": ["forest", "hills", "mountain", "ruins", "shadowfell", "tomb", "underdark", "urban"],
#     "features": ["claws", "fangs", "gaunt", "pointed ears", "rags"],
#     "gear": ["coffin"],
#     "origin": ["slavic"],
#     "pose": ["feral crouch on a coffin lid"],
#     "race": ["vampire spawn"],
#     "resistance": ["bludgeoning", "necrotic", "piercing", "slashing"],
#     "role": ["predator"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///

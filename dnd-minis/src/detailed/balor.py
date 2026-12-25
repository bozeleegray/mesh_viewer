"""Balor, Large, 50 mm base: the tyrant king of the Fomorians in Irish mythology, a giant with one great eye
that wreaks destruction on whatever it looks upon. In the Cath Maige Tuired the eye is opened only on the
battlefield, its lid so heavy that it is lifted by a polished handle through the lid; Balor of the Evil Eye
keeps his tower on Tory Island and is slain at the Second Battle of Mag Tuired by his grandson Lugh, whose
sling-stone drives the eye out through the back of his head. Here the giant stands on the scorched shore,
his left fist hauling up the lid of the eye by its handle, a great spear grounded in his right hand.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`) scaled to Large:
an upright, heavy-limbed giant with a deep chest and thick neck, bare arms with bronze bracers, a pleated
belted kilt to the knee, a heavy cloak hanging from the shoulders down the back, pinned at the chest with a
ring brooch, a twisted torc at the throat, and bare, broad feet.
- Head: long locks falling down the back, a long forked beard and moustache, a heavy brow ridge broken in the
  middle by the single great eye (eyeball, iris ring and pupil) under a thick, wrinkled upper lid raised by a
  bar handle on two posts; a broad nose and deep scowl lines.
- Left arm raised, the fist round the handle bar; right fist round the spear shaft, the butt on the rock.

Base (rocky): the shore of Tory Island scorched by the gaze, a blasted tree stump with its broken branches,
cracks running out in front of him, a warrior's round shield dropped on the ground, and loose stones.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Dress, Torus
from detailed.human import Diff, Inter, Plane, arm_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops
from detailed.undead import Tube

META = {"name": "Balor", "diam": 50.0, "size": "L", "height": 46.0, "color": (104, 92, 80)}
TAGS = {"category": "monster", "race": "fomorian", "creature_type": "giant", "role": "tyrant king",
        "weapons": ["spear", "evil eye"], "gear": ["cloak", "torc", "bracers", "kilt"], "armor": "none",
        "features": ["one great eye", "eyelid handle", "forked beard", "long hair", "scorched ground",
                     "blasted tree stump", "dropped shield"],
        "pose": "standing, hauling up the lid of the eye by its handle, spear grounded"}
HEAD_TOP = None

G = 0.5   # top of the rocky ground above the base top


def _pose(H, hand_l=None):
    Z = lambda z: H + z  # noqa: E731
    return {"scale": 1.5, "pelvis": (0.0, 0.8, Z(G + 21.6)), "pelvis_rot": (-2, 0, 4), "chest_rot": (4, 0, -6),
            "head_rot": (-4, 0, 4), "arm_mul": 1.08, "leg_mul": 1.0, "span_mul": 1.1, "torso_mul": 1.02,
            "head_scale": 1.02,
            "ankle": {-1: (-4.4, 2.6, Z(G + 2.1)), 1: (4.6, -2.6, Z(G + 2.1))},
            "toe": {-1: (-0.35, -1.0, 0.0), 1: (0.25, -1.0, 0.0)},
            "knee_pole": {-1: (-0.3, -1.0, 0.0), 1: (0.25, -1.0, 0.0)},
            "hand": {-1: (-10.2, -3.2, Z(G + 21.0)), 1: hand_l if hand_l is not None else (4.0, -6.0, Z(G + 44.0))},
            "elbow_pole": {-1: (-1.0, 0.4, -0.4), 1: (1.0, -0.1, -0.3)}}


def _bare_foot(ops, an, fwd, s, ground):
    """Broad bare foot: sole slab, heel, instep and five toes."""
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.array([-f[1], f[0], 0.0])
    M = np.stack([sd, f, np.array([0, 0, 1.0])], 1)
    c = np.array([an[0], an[1], ground]) + f * 1.15 * s
    ops.append(("add", Ellipsoid(c + np.array([0, 0, 0.62 * s]), np.array([1.05, 2.2, 0.68]) * s, M), 0.5 * s))
    ops.append(("add", Sphere(an - f * 0.45 * s + np.array([0, 0, -0.55 * s]), 0.82 * s), 0.35 * s))  # heel
    for i, a in enumerate((-1.6, -0.8, 0.0, 0.8, 1.55)):
        r = (0.42 if i == 0 else 0.33 - 0.025 * i) * s
        b = c + f * 1.75 * s + sd * a * 0.42 * s + np.array([0, 0, 0.35 * s])
        t = b + f * (0.85 - 0.08 * abs(a)) * s + np.array([0, 0, -0.18 * s])
        ops.append(("add", Cone(b, t, r, r * 0.9), 0.15 * s))
        ops.append(("sub", Sphere(t + f * 0.1 * s + np.array([0, 0, r * 0.7]), r * 0.55), 0.06 * s))  # toenail bed


def build(seed=4141):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    # solve once to find the head, then put the left fist on the lid handle above the eye
    J0 = solve_pose(_pose(H))
    hs0 = J0["hs"]
    grip0 = J0["head"] + J0["Rh"] @ (np.array([0.0, -2.85, 2.75]) * hs0)
    J = solve_pose(_pose(H, hand_l=tuple(grip0 + np.array([0.15, -0.35, 1.05]))))
    s, hs = J["s"], J["hs"]
    Pc = lambda q: J["chest"] + J["Rc"] @ (np.asarray(q, float) * s)  # noqa: E731
    ops = []
    ops += torso_ops(J, belly=0.15, chest_mul=1.1)
    ops.append(("add", Ellipsoid(Pc((0, -1.2, 0.3)), np.array([3.2, 1.35, 2.3]) * s, J["Rc"]), 0.9 * s))  # deep chest
    ops.append(("add", Cone(Pc((0, 0.3, 2.2)), J["neck"] + J["Rh"] @ (np.array([0, 0.1, 1.2]) * s), 1.45 * s, 1.25 * s), 0.6 * s))  # thick neck
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.06, bare_forearm=False)
        ops += leg_ops(J, sx, trouser=1.04)
        ops.append(("add", Sphere(J[("knee", sx)] + np.array([0, -0.3, 0]) * s, 1.08 * s), 0.3 * s))
        _bare_foot(ops, J[("ankle", sx)], J[("toe", sx)], s, Z(G - 0.1))
    hb, _, P = head_ops(J, ears=True, hair=None, jaw=1.15)
    ops += hb
    E = lambda q, r, rr=None: Ellipsoid(P(q), np.asarray(r, float) * hs, J["Rh"] if rr is None else J["Rh"] @ rr)  # noqa: E731

    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(52.0)), config.vox(0.15))
    f.apply_ops(ops)

    # ---- the face: heavy brow broken by the single great eye
    for sx in (-1, 1):
        f.add(E((sx * 1.3, -1.8, 0.6), (0.62, 0.42, 0.32), rot_matrix(0, sx * 18, 0)), k=0.3 * hs)  # brow ridge halves
        f.add(E((sx * 1.98, 0.25, -0.35), (config.fdm_pick(0.32, 0.45), 0.55, 0.8), rot_matrix(0, 0, -sx * 18)), k=0.15)  # ears
        f.add(E((sx * 0.95, -1.75, -0.55), (0.55, 0.45, 0.4)), k=0.25)  # cheekbones
    eye = P((0, -2.05, 0.3))
    fwd = J["Rh"] @ np.array([0, -1.0, 0])
    up = J["Rh"] @ np.array([0, 0, 1.0])
    rE = 0.95 * hs
    f.sub(Sphere(eye - fwd * 0.12 * hs, rE * 1.12), k=0.15)  # socket
    f.add(Sphere(eye, rE), k=0.03)  # the great eyeball
    f.add(Torus(eye + fwd * rE * 0.86, fwd, rE * 0.5, rf(0.07 * hs)), k=0.03)  # iris ring
    f.sub(Sphere(eye + fwd * rE * 1.12, rE * 0.34), k=0.04)  # pupil
    f.add(Torus(eye + fwd * 0.55 * rE - up * 0.38 * rE, J["Rh"] @ np.array([0, -0.5, 0.86]), rE * 0.78, rf(0.1 * hs)), k=0.06)  # lower lid
    # the heavy upper lid, raised: a thick fold over the top of the eye with wrinkles across it
    lid_c = eye + up * 0.62 * rE + fwd * 0.42 * rE
    f.add(Ellipsoid(lid_c, np.array([1.08, 0.55, 0.5]) * hs, J["Rh"] @ rot_matrix(-30, 0, 0)), k=0.12)
    for j in range(3):
        a = lid_c + up * (0.05 + 0.18 * j) * hs + fwd * (0.42 - 0.12 * j) * hs
        sd = J["Rh"] @ np.array([1.0, 0, 0])
        f.sub(Tube([a - sd * 0.85 * hs + fwd * -0.12 * hs, a, a + sd * 0.85 * hs + fwd * -0.12 * hs], [0.06 * hs] * 3), k=0.03)
    # the polished handle through the lid: two posts and a bar
    sd = J["Rh"] @ np.array([1.0, 0, 0])
    pa = lid_c + up * 0.3 * hs + fwd * 0.25 * hs
    bar_c = J["head"] + J["Rh"] @ (np.array([0.0, -2.85, 2.75]) * hs)
    for sx in (-1, 1):
        f.add(Cone(pa + sd * sx * 0.55 * hs, bar_c + sd * sx * 0.6 * hs, rf(0.3 * hs), rf(0.28 * hs)), k=0.08)
        f.add(Sphere(bar_c + sd * sx * 0.62 * hs, rf(0.24 * hs)), k=0.04)
    bar_r = 0.22 * hs
    f.add(Tube([bar_c - sd * 0.8 * hs, bar_c + sd * 0.8 * hs], [bar_r, bar_r]), k=0.04)
    # broad nose, scowl lines
    f.add(Cone(P((0, -2.2, -0.35)), P((0, -2.7, -0.95)), 0.32 * hs, 0.42 * hs), k=0.2)
    for sx in (-1, 1):
        f.add(Sphere(P((sx * 0.38, -2.45, -1.0)), 0.26 * hs), k=0.12)  # nostril wings
        f.sub(Sphere(P((sx * 0.25, -2.62, -1.12)), 0.11 * hs), k=0.04)
        f.sub(Tube([P((sx * 0.55, -2.2, -0.9)), P((sx * 0.85, -2.0, -1.5))], [0.06 * hs] * 2), k=0.03)  # scowl line
    # moustache and long forked beard
    for sx in (-1, 1):
        q0 = P((sx * 0.15, -2.45, -1.3))
        f.apply_ops(bezier_tube_ops(q0, P((sx * 0.9, -2.35, -1.5)), P((sx * 1.25, -2.0, -2.4)), rf(0.32 * hs), config.fdm_pick(0.3, 0.45), n=6, k=0.1))
    chin = P((0, -1.9, -1.9))
    for j in range(22):
        a = rng.uniform(-1.0, 1.0)
        fork = -1 if a < 0 else 1
        p0 = P((a * 1.25, -1.7 - 0.35 * (1 - abs(a)), -1.4 - 0.4 * abs(a)))
        tip = chin + np.array([fork * 1.1 * s + a * 0.5, -1.6 * s, -7.0 * s * rng.uniform(0.8, 1.0) * (1.0 - 0.25 * abs(a))])
        tip = tip + rng.normal(size=3) * 0.25
        mid = (p0 + tip) / 2 + fwd * 1.1 * s
        f.apply_ops(bezier_tube_ops(p0, mid, tip, rf(rng.uniform(0.45, 0.6) * s), config.fdm_pick(0.34, 0.5), n=8, k=0.18))
    f.sub(Ellipsoid(P((0, -2.3, -1.7)), np.array([0.5, 0.25, 0.12]) * hs, J["Rh"]), k=0.05)  # mouth under the moustache
    # long hair: a cap over the crown and locks down the back
    f.add(E((0, 0.45, 0.6), (2.05, 2.25, 2.05)), k=0.3)
    for j in range(16):
        a = math.radians(-110 + 220 * j / 15 + rng.uniform(-6, 6))
        q0 = P((1.9 * math.sin(a), 0.3 + 1.6 * math.cos(a), 1.2 - 0.6 * abs(math.sin(a))))
        out = _n(J["Rh"] @ np.array([0.7 * math.sin(a), 0.9 * math.cos(a) + 0.3, 0.1]))
        ln = rng.uniform(8.0, 11.0)
        q2 = q0 + out * 1.8 + np.array([0, 0, -ln])
        f.apply_ops(bezier_tube_ops(q0, q0 + out * 1.4 + np.array([0, 0, 0.3]), q2, rf(0.55 * s), config.fdm_pick(0.36, 0.5), n=8, k=0.22))
    for j in range(10):  # strand grooves across the crown
        a = math.radians(-70 + 140 * j / 9)
        q0 = P((0.2 * math.sin(a), -0.8, 2.25))
        q1 = P((1.9 * math.sin(a), 0.6 + 0.5 * math.cos(a), 1.0))
        f.sub(Tube([q0, (q0 + q1) / 2 + up * 0.25 * hs, q1], [0.06 * hs] * 3), k=0.03)
    # torc at the throat
    nc = J["neck"] + J["Rc"] @ np.array([0, -0.15, 0.3]) * s
    f.add(Torus(nc, J["Rc"] @ np.array([0, 0.25, 1.0]), 1.55 * s, rf(0.26 * s)), k=0.06)
    for sx in (-1, 1):
        f.add(Sphere(nc + J["Rc"] @ np.array([sx * 0.55, -1.45, -0.05]) * s, rf(0.38 * s)), k=0.05)  # terminals
    # ---- hands: left fist round the handle bar, right fist round the spear
    for op, p, k in sum(fist_ops(bar_c, sd, J["Rh"] @ np.array([0, 0.2, 1.0]), s=s * 1.02, rh=bar_r), []):
        f.apply(p, op, k)
    ws = J[("wrist", 1)]
    f.add(Cone(ws, bar_c + (ws - bar_c) * 0.25, 0.7 * s, 0.75 * s), k=0.3)  # wrist into the fist
    butt = np.array([-10.6, -2.6, Z(G - 0.2)])
    stip = np.array([-9.3, -4.2, Z(49.0)])
    ax = _n(stip - butt)
    hand_r = butt + ax * ((Z(G + 21.0) - butt[2]) / ax[2])
    for op, p, k in sum(fist_ops(hand_r, ax, _n(np.array([-1.0, 0.3, 0.0])), s=s * 1.02, rh=0.6), []):
        f.apply(p, op, k)
    f.add(Cone(J[("wrist", -1)], hand_r + (J[("wrist", -1)] - hand_r) * 0.3, 0.7 * s, 0.75 * s), k=0.3)
    # bronze bracers on both forearms
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        a0, a1 = el + (wr - el) * 0.45, el + (wr - el) * 0.98
        f.add(Cone(a0, a1, 0.98 * s, 0.86 * s), k=0.08)
        for t in (0.0, 1.0):
            q = a0 + (a1 - a0) * t
            f.add(Torus(q, a1 - a0, (0.98 - 0.12 * t) * s, rf(0.12 * s)), k=0.03)
        for j in range(3):  # spiral tooling
            q = a0 + (a1 - a0) * (0.25 + 0.25 * j)
            f.sub(Torus(q, a1 - a0, (0.96 - 0.12 * (0.25 + 0.25 * j)) * s + 0.08, 0.06 * s), k=0.02)
    # ---- the pleated, belted kilt
    pc = J["pelvis"]
    f.add(Dress((pc[0], pc[1] + 0.1, pc[2] + 0.8 * s), 3.3 * s, 2.45 * s, pc[2] + 1.2 * s, pc[2] - 5.6 * s,
                flare=0.2, folds=(0.3, 16), hem_amp=0.25, bead=config.fdm_pick(0.32, 0.5), ragged=0.0, seed=seed), k=0.3)
    bz = pc + J["Rp"] @ np.array([0, 0, 1.25]) * s
    f.add(Torus(bz, J["Rp"] @ np.array([0, 0, 1.0]), 3.0 * s, 0.42 * s), k=0.12)  # belt
    f.add(Torus(bz + J["Rp"] @ np.array([0, -2.6, 0]) * s, J["Rp"] @ np.array([0, -1.0, 0]), 0.6 * s, rf(0.16 * s)), k=0.03)  # buckle ring
    # ---- the heavy cloak: a curved shell hanging down the back, pinned with a ring brooch
    cc = Pc((0, 0.2, -3.2))
    cr = np.array([4.5, 3.4, 10.5]) * s
    shell = Diff(Ellipsoid(cc + np.array([0, 0.25, 0]), cr), Ellipsoid(cc + np.array([0, -0.55, 0.3]), cr - np.array([1.0, 1.0, 0.3]) * config.fdm_pick(1.25, 1.6)), k=0.2)
    shell = Inter(shell, Plane(Pc((0, 0.1, 0)), (0, -1.0, 0)), k=0.2)  # keep only the back half
    shell = Inter(shell, Plane(np.array([0, 0, Z(G + 8.5)]), (0, 0, -1.0)), k=0.2)  # hem
    shell = Inter(shell, Plane(Pc((0, 0, 2.7)), J["Rc"] @ np.array([0, 0, 1.0])), k=0.4)  # neckline
    nzc = Noise3(1.6, seed + 7)
    f.add(Displace(shell, lambda X, Y, Z_: 0.35 * np.sin(X * 1.3 + 0.4 * nzc(X, Y, Z_)) + 0.08 * nzc(X * 2, Y * 2, Z_), 0.45), k=0.35)
    for sx in (-1, 1):
        f.add(Ellipsoid(J[("sh", sx)] + J["Rc"] @ np.array([sx * 0.2, 0.5, 0.9]) * s, np.array([1.5, 1.5, 0.6]) * s, J["Rc"]), k=0.4)  # cloak over the shoulders
    br = Pc((-2.2, -2.35, 1.3))
    f.add(Torus(br, J["Rc"] @ np.array([0, -1.0, 0.2]), 0.75 * s, rf(0.17 * s)), k=0.04)  # ring brooch
    f.add(Cone(br + J["Rc"] @ np.array([-1.1, -0.1, 0.4]) * s, br + J["Rc"] @ np.array([1.2, -0.1, -0.5]) * s, rf(0.13 * s)), k=0.03)  # pin
    # ---- sinew on the forearms and calves, and coarse skin
    tex = Noise3(1.3, seed + 3)
    band = np.abs(f.d) < 0.45
    Xb, Yb, Zb = [np.broadcast_to(g, f.d.shape)[band] for g in f.grid()]
    f.d[band] = (f.d[band] + 0.05 * tex(Xb, Yb, Zb)).astype(np.float32)
    # ---- the great spear, grounded beside him
    f.add(Tube([butt, butt + ax * 2.0, stip - ax * 5.5], [config.r_haft(0.72), 0.7, 0.62]), k=0.05)
    f.add(Cone(butt, butt + ax * 1.6, 0.85, 0.78), k=0.04)  # bronze butt-ferrule
    so = stip - ax * 5.5
    f.add(Cone(so - ax * 0.4, so + ax * 1.1, 0.8, 0.66), k=0.05)  # socket
    for j in range(2):
        f.add(Torus(so + ax * (0.2 + 0.5 * j), ax, 0.72, rf(0.13)), k=0.02)
    bw = _n(np.cross(ax, (0, 1.0, 0)))
    bf = np.cross(bw, ax)
    blade_t = config.fdm_pick(0.5, 0.7)
    f.add(Diff(Ellipsoid(so + ax * 3.1, np.array([1.45, blade_t, 3.6]), np.stack([bw, bf, ax], 1)),
               Plane(so + ax * 0.6, -ax)), k=0.12)  # leaf-shaped blade
    f.add(Cone(so + ax * 0.8, stip - ax * 0.2, 0.38, config.fdm_pick(0.2, 0.45)), k=0.08)  # midrib
    HEAD_TOP = float(P((0, 0.45, 2.6))[2] - H)
    if config.FDM:
        f.d = (f.d - 0.15).astype(np.float32)
    # ---- clip to the ground and the base disk
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H + G - 0.4) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("figure pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())

    # ---- the scorched shore: rock slabs, cracks, a blasted stump, a dropped shield, loose stones
    gr = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(16.0)), config.vox(0.12))
    crag = lambda n: (lambda X, Y, Z_: 0.5 * n(X, Y, Z_) - 0.22 * np.abs(n(X * 1.8, Y * 1.8, Z_ * 1.8)))  # noqa: E731
    gn = Noise3(2.0, seed + 11)
    gr.add(Displace(Ellipsoid(np.array([0, 0, Z(G - 1.4)]), (R_top, R_top, 1.4)), lambda X, Y, Z_: 0.18 * gn(X, Y, Z_), 0.2))
    for (x, y, a, sx_, sy_, sz_) in ((14.5, 9.0, 30, 4.2, 3.0, 2.2), (-15.5, 8.5, -20, 4.6, 3.4, 2.6),
                                    (9.0, 16.0, 70, 3.0, 2.4, 1.5), (-17.0, -6.0, 50, 2.8, 2.2, 1.6)):
        gr.add(Displace(Ellipsoid(np.array([x, y, Z(G)]), (sx_, sy_, sz_), rot_matrix(0, 0, a)), crag(Noise3(1.3, seed + int(x))), 0.5), k=0.4)
    for (x, y, r) in ((6.0, 9.5, 0.9), (-6.5, -13.0, 0.7), (17.5, -3.5, 0.8), (-12.0, 15.0, 0.75), (2.0, 19.5, 0.6)):
        gr.add(Displace(Sphere((x, y, Z(G + 0.15)), r), lambda X, Y, Z_: 0.12 * gn(X * 2, Y * 2, Z_ * 2), 0.14), k=0.15)
    # cracks fanning out over the ground in front of him, where the gaze has fallen
    for j in range(7):
        a = math.radians(-90 + (j - 3) * 18 + rng.uniform(-5, 5))
        p = np.array([rng.uniform(-2, 2), -7.0, Z(G + 0.05)])
        pts = [p.copy()]
        for _ in range(5):
            a += math.radians(rng.uniform(-20, 20))
            p = p + np.array([math.cos(a), math.sin(a), 0.0]) * rng.uniform(2.6, 3.4)
            pts.append(p.copy())
        pts = [q for q in pts if math.hypot(q[0], q[1]) < R_top - 1.6]
        if len(pts) >= 2:
            gr.sub(Tube(pts, [0.32] + [0.22] * (len(pts) - 2) + [0.12]), k=0.08)
    # the blasted tree stump: a split, charred trunk with broken limbs
    sb = np.array([7.5, -12.5, Z(G - 0.3)])
    bark = Noise3(0.5, seed + 13)
    trunk_top = sb + np.array([-0.8, -0.4, 10.5])
    gr.add(Displace(Cone(sb, trunk_top, 2.2, 1.25), lambda X, Y, Z_: 0.18 * np.sin(np.arctan2(Y - sb[1], X - sb[0]) * 9 + 0.6 * bark(X, Y, Z_)), 0.2), k=0.2)
    for j in range(4):  # roots
        a = math.radians(30 + 90 * j)
        d = np.array([math.cos(a), math.sin(a), 0.0])
        gr.add(Cone(sb + d * 1.4 + np.array([0, 0, 1.0]), sb + d * 4.2 + np.array([0, 0, -0.2]), 0.9, rf(0.35)), k=0.3)
    for j in range(3):  # splintered top
        a = math.radians(40 + 120 * j)
        d = np.array([math.cos(a), math.sin(a), 0.0])
        gr.add(Cone(trunk_top + d * 0.5, trunk_top + d * 0.7 + np.array([0, 0, 1.4 + 0.6 * j]), 0.55, rf(0.2)), k=0.1)
    for (h0, a, L, el) in ((5.8, 140, 4.5, 35), (8.2, 20, 3.6, 50), (3.6, 260, 3.0, 20)):  # broken limbs
        p0 = sb + (trunk_top - sb) * (h0 / 10.5)
        d = np.array([math.cos(math.radians(a)) * math.cos(math.radians(el)), math.sin(math.radians(a)) * math.cos(math.radians(el)),
                      math.sin(math.radians(el))])
        p1 = p0 + d * L
        gr.add(Cone(p0, p1, 0.75, rf(0.42)), k=0.2)
        gr.add(Cone(p1, p1 + _n(d + np.array([0, 0, 0.6])) * 1.2, rf(0.42), rf(0.2)), k=0.06)
    # a warrior's round shield dropped on the ground, face up, scorched
    sc = np.array([-8.5, -13.5, Z(G + 0.45)])
    sn = _n(np.array([0.15, -0.1, 1.0]))
    us_ = _n(np.cross(sn, (1, 0, 0)))
    gr.add(Ellipsoid(sc - sn * 0.15, (4.6, 4.6, config.fdm_pick(0.6, 0.75)), np.stack([np.cross(us_, sn), us_, sn], 1)), k=0.05)
    gr.add(Torus(sc + sn * 0.2, sn, 4.45, config.fdm_pick(0.45, 0.6)), k=0.06)  # rim
    gr.add(Sphere(sc + sn * 0.35, 1.25), k=0.15)  # boss
    for j in range(8):  # rivets
        a = 2 * math.pi * j / 8
        u = _n(np.cross(sn, (1, 0, 0)))
        v = np.cross(sn, u)
        gr.add(Sphere(sc + sn * 0.3 + (u * math.cos(a) + v * math.sin(a)) * 3.6, rf(0.3)), k=0.03)
    gr.sub(Tube([sc + np.array([-3.0, 2.0, 0.55]), sc + np.array([0.5, 0.4, 0.6]), sc + np.array([2.5, -3.0, 0.5])], [0.12] * 3), k=0.03)  # a crack across it
    if config.FDM:
        gr.d = (gr.d - 0.2).astype(np.float32)
    Xg, Yg, Zg = gr.grid()
    gr.d = np.maximum(gr.d, (H - 0.6) - np.broadcast_to(Zg, gr.d.shape)).astype(np.float32)
    gr.d = np.maximum(gr.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    gr.d[gr.d == 0] = 1e-4
    m_gr = gr.to_manifold()
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m_gr + m_fig


def measure_height(m):
    """Crown of the head above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/balor.py",
#  "items": [
#   {"id": "detail:balor", "name": "Balor", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 46.0, "preview": "dnd-minis/previews/detail/balor.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "environment": ["coast", "hills", "mountain"],
#     "features": ["blasted tree stump", "dropped shield", "eyelid handle", "forked beard", "long hair", "one great eye", "scorched ground"],
#     "gear": ["bracers", "cloak", "kilt", "torc"],
#     "origin": ["irish"],
#     "pose": ["standing, hauling up the lid of the eye by its handle, spear grounded"],
#     "race": ["fomorian"],
#     "role": ["tyrant king"],
#     "weapons": ["evil eye", "spear"]}}
#  ]}
# ///

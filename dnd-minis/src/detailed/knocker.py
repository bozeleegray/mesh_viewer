"""Knocker, Small, 25 mm base: the mine spirit of Cornish and Devon folklore (the knacker, the bucca of
the tin mines, the Tommyknocker of the miners who took him to America), a wizened little man about two
feet high who lives deep in the workings and is heard tapping in the rock. Miners who heard his knocking
followed it to rich lodes, or took it as a warning of a coming fall; they left him the last crust of their
pasty and never whistled or swore underground, for fear of angering him. He is shown at a lode in the rock
face, hunched over a chisel with a hammer raised to strike, a tallow candle stuck to the front of his hat.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `boot_ops`, `head_ops`),
small, stooped and big-headed.
- Head: big and wizened, a long hooked nose, deep-set eyes under bushy brows, a wide crafty grin, big
  pointed ears, straggling hair under a round felt miner's hat with a lump of clay and a tallow candle
  on the front, and a long forked beard down over his chest.
- Clothes: a smock to mid-thigh, a broad belt with a buckle and a pouch, patched trousers, boots.
- Hands: his left holds a chisel against the lode, his right raises a short hammer (`human.fist_ops`).

Base (rocky): a rugged outcrop of granite with a lode of tin crystals and chisel marks, rubble
and ore chips at its foot, the crust of a pasty left for him on a flat stone, a spare candle stub in
its clay lump, and a pick laid down.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import arm_ops, boot_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube

META = {"name": "Knocker", "diam": 25.0, "size": "S", "height": 14.0, "color": (118, 104, 88)}
TAGS = {"category": "monster", "race": "knocker", "creature_type": "fey", "role": "trickster",
        "weapons": ["hammer"], "gear": ["chisel", "miner's hat", "tallow candle", "belt pouch", "pick", "pasty"],
        "armor": "none", "features": ["long beard", "hooked nose", "pointed ears", "wizened face"],
        "pose": "hunched, chiselling the rock"}
HEAD_TOP = None

ROCK = np.array([4.6, -3.2])  # foot of the outcrop's face (x, y), to his left front


def build(seed=1172):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.075)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    Z = lambda z: H + z  # noqa: E731
    # chisel: point on the lode, butt toward him; hammer raised above and behind the butt
    c_tip = np.array([4.35, -4.1, Z(8.0)])
    c_ax = _n(np.array([-0.85, 0.45, 0.25]))  # from the tip back toward the butt
    c_len = 4.2
    c_grip = c_tip + c_ax * 2.2
    c_butt = c_tip + c_ax * c_len
    hm_grip = np.array([-2.9, -0.9, Z(12.6)])
    hm_ax = _n(np.array([0.35, -0.25, 0.9]))  # haft, toward the head
    pose = {"scale": 0.62, "pelvis": (-0.4, 1.0, Z(7.9)), "pelvis_rot": (6, 0, 24), "chest_rot": (20, 0, 8),
            "head_rot": (-24, 0, -12), "span_mul": 1.0, "head_scale": 1.32, "arm_mul": 1.1, "leg_mul": 0.88,
            "ankle": {-1: (-2.4, 1.6, Z(1.25)), 1: (1.2, -0.6, Z(1.25))},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.5, -1.0, 0.0)},
            "knee_pole": {-1: (-0.4, -1.0, 0.0), 1: (0.4, -1.0, 0.0)},
            "hand": {1: tuple(c_grip + np.array([-0.2, 0.35, -0.35])), -1: tuple(hm_grip + np.array([-0.35, 0.25, -0.2]))},
            "elbow_pole": {1: (0.6, 0.4, -1.0), -1: (-1.0, 0.6, -0.2)}}
    J = solve_pose(pose)
    s = J["s"]
    ops = torso_ops(J, belly=0.8, chest_mul=0.95)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=config.fdm_pick(0.95, 1.05))
        ops += leg_ops(J, sx, trouser=0.98)
    bdet = []
    for sx in (-1, 1):
        b, d = boot_ops(J, sx, cuff=True, top=0.38, ground=H + 0.05)
        ops += b
        bdet += d
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=1.0)
    hd = hd[1:]  # the long hooked nose is added below
    ops += hb
    # smock: a flared skirt from the waist to mid-thigh
    pel, Rp = J["pelvis"], J["Rp"]
    up_p = Rp @ np.array([0, 0, 1.0])
    ops.append(("add", Cone(pel + up_p * 2.2 * s, pel - up_p * 3.1 * s, 3.05 * s, 3.65 * s), 0.6))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(19.0)), h)
    f.apply_ops(ops)
    for op, q, k in hd + bdet:
        f.apply(q, op, k)
    Rh, hs = J["Rh"], J["hs"]
    # face: long hooked nose, bushy brows, crafty grin, wrinkles, big pointed ears
    nose = [P((0, -2.1, 0.2)), P((0, -2.75, -0.25)), P((0, -3.05, -0.85)), P((0, -2.85, -1.25))]
    f.add(Tube(nose, [0.26 * hs, 0.3 * hs, 0.3 * hs, 0.2 * hs]), k=0.15)
    for sx in (-1, 1):
        f.add(Sphere(P((sx * 0.3, -2.5, -0.98)), 0.22 * hs), k=0.1)  # nostril wings
        brow = [P((sx * 0.15, -2.15, 0.42)), P((sx * 0.65, -2.2, 0.55)), P((sx * 1.15, -2.0, 0.6))]
        f.add(Tube(brow, [0.2 * hs, 0.22 * hs, config.fdm_pick(rf(0.15 * hs), 0.2 * hs)]), k=0.08)  # bushy brows
        f.add(Ellipsoid(P((sx * 0.9, -1.95, -0.85)), np.array([0.45, 0.3, 0.35]) * hs, Rh), k=0.15)  # cheeks
        for j in range(3):  # crow's-feet creases
            a = P((sx * 1.15, -1.9, -0.05 + 0.18 * (j - 1)))
            f.sub(Cone(a, a + Rh @ np.array([sx * 0.55, 0.35, 0.12 * (j - 1)]) * hs, 0.06 * hs), k=0.03)
        # big pointed ears, swept up and back
        e0, e1 = P((sx * 1.85, 0.25, -0.35)), P((sx * 2.8, 1.05, 0.9))
        ea = _n(e1 - e0)
        en = _n(np.cross(ea, Rh @ np.array([0, 0, 1.0])))
        f.add(Ellipsoid((e0 + e1) / 2, np.array([config.fdm_pick(0.36, 0.5), 0.6 * hs, 1.0 * hs]),
                        np.stack([en, _n(np.cross(ea, en)), ea], 1)), k=0.12)
        f.add(Cone((e0 + e1) / 2, e1 + ea * 0.5, config.fdm_pick(0.3, 0.5), config.fdm_pick(rf(0.15), 0.42)), k=0.1)
        if not config.FDM:
            f.sub(Sphere((e0 + e1) / 2 - en * sx * 0.35 + Rh @ np.array([0, -0.2, 0]) * hs, 0.38 * hs), k=0.1)
    grin = [P((a * 0.75, -2.22 + 0.2 * abs(a) ** 1.6, -1.6 + 0.3 * abs(a) ** 1.5)) for a in np.linspace(-1, 1, 7)]
    f.sub(Tube(grin, [0.09 * hs] * len(grin)), k=0.05)
    for j in range(3):  # furrowed forehead
        a, b = P((-0.85, -2.05, 0.9 + 0.2 * j)), P((0.85, -2.05, 0.9 + 0.2 * j))
        f.sub(Tube([a, P((0, -2.2, 0.85 + 0.2 * j)), b], [0.055 * hs] * 3), k=0.03)
    # long forked beard from the jaw down over the chest, in two locks with strands
    up_h, fwd_h = Rh @ np.array([0, 0, 1.0]), Rh @ np.array([0, -1.0, 0])
    chin = P((0, -1.75, -2.0))
    for fk in (-1, 1):
        root = P((fk * 0.55, -1.7, -1.7))
        mid = chin + fwd_h * 0.35 - np.array([0, 0, 1.4]) + Rh @ np.array([fk * 0.55, 0, 0])
        tip = chin + fwd_h * 0.25 - np.array([0, 0, 3.1]) + Rh @ np.array([fk * 0.75, 0, 0])
        f.add(Tube([root, mid, tip], [0.75, 0.6, config.fdm_pick(0.3, 0.5)]), k=0.3)
        for j in range(config.fdm_pick(4, 2)):  # strands combed down each lock
            o = Rh @ np.array([fk * (0.35 + 0.3 * j), 0, 0])
            ln = rng.uniform(2.4, 3.2)
            a0 = root + o * 0.8 - fwd_h * 0.1
            a2 = chin + fwd_h * 0.3 - np.array([0, 0, ln]) + Rh @ np.array([fk * (0.6 + 0.25 * j), 0, 0])
            f.add(Tube([a0, (a0 + a2) / 2 + fwd_h * 0.3, a2], [config.fdm_pick(0.34, 0.45), config.fdm_pick(0.32, 0.45),
                                                                 config.fdm_pick(rf(0.15), 0.4)]), k=0.06)
    for j in range(2):  # moustache drooping over the grin
        for sx in (-1, 1):
            a = P((sx * 0.15, -2.6, -1.25))
            f.add(Tube([a, P((sx * 0.7, -2.35, -1.45 - 0.1 * j)), P((sx * 1.05, -2.05, -2.0 - 0.2 * j))],
                       [config.fdm_pick(0.32, 0.42), config.fdm_pick(0.3, 0.42), config.fdm_pick(rf(0.2), 0.38)]), k=0.06)
    # straggling hair under the hat brim, over the ears and nape
    back_h = Rh @ np.array([0, 1.0, 0])
    for j in range(config.fdm_pick(22, 12)):
        a = math.pi * (0.1 + 0.8 * j / max(1, config.fdm_pick(21, 11)))
        q = P((math.cos(a) * 2.0, math.sin(a) * 2.0 + 0.3, 0.6))
        end = q + back_h * rng.uniform(0.3, 0.8) - up_h * rng.uniform(1.2, 2.0) + (q - J["head"]) * 0.12
        f.add(Tube([q, (q + end) / 2 + (q - J["head"]) * 0.08, end],
                   [config.fdm_pick(0.36, 0.5), config.fdm_pick(0.32, 0.46), config.fdm_pick(rf(0.2), 0.42)]), k=0.08)
    # round felt miner's hat: a domed crown and a narrow brim, a lump of clay with a candle on the front
    Rt = Rh @ rot_matrix(-16, 0, 0)  # hat tipped back off the brow
    up_h = Rt @ np.array([0, 0, 1.0])
    hc = P((0, 0.45, 1.45))
    f.add(Ellipsoid(hc + up_h * 0.6 * hs, np.array([2.1, 2.3, 1.6]) * hs, Rt), k=0.2)
    f.add(Ellipsoid(hc - up_h * 0.2 * hs, np.array([3.05, 3.2, config.fdm_pick(0.5, 0.85)]) * hs, Rt), k=0.12)  # brim
    f.add(Torus(hc - up_h * 0.2 * hs, up_h, 3.1 * hs - 0.2, config.fdm_pick(0.24, 0.4)), k=0.08)  # rolled brim edge
    f.add(Torus(hc + up_h * 0.25 * hs, up_h, 2.1 * hs, rf(0.18)), k=0.06)  # hat band
    fwd_h = Rt @ np.array([0, -1.0, 0])
    clay = hc + fwd_h * 2.05 * hs + up_h * 0.75 * hs
    f.add(Ellipsoid(clay, (0.6, 0.45, 0.5)), k=0.15)
    cand_top = clay + fwd_h * 0.25 + up_h * 1.9
    f.add(Cone(clay + up_h * 0.1, cand_top, config.fdm_pick(0.36, 0.62), config.fdm_pick(0.34, 0.6)), k=0.08)
    for j in range(3):  # tallow drips
        a = 2 * math.pi * j / 3 + 0.4
        u = Rh @ np.array([math.cos(a), math.sin(a), 0]) * 0.28
        f.add(Tube([cand_top + u - up_h * 0.1, cand_top + u * 1.05 - up_h * 0.7], [config.fdm_pick(0.3, 0.5), config.fdm_pick(0.32, 0.52)]), k=0.06)
    fl = cand_top + up_h * 0.55
    f.add(Ellipsoid(fl, np.array([1.0, 1.0, 1.8]) * config.fdm_pick(0.34, 0.55), np.stack([Rt[:, 0], Rt[:, 1], up_h], 1)), k=0.1)
    f.add(Cone(fl + up_h * 0.3, fl + up_h * 0.95, config.fdm_pick(0.36, 0.55), config.fdm_pick(0.3, 0.5)), k=0.08)
    # belt with buckle and pouch, patches on the trousers, smock hem folds
    wc = pel + up_p * 1.9 * s
    fwd_p, side_p = Rp @ np.array([0, -1.0, 0]), Rp @ np.array([1.0, 0, 0])
    ring = []
    for t in np.linspace(0, 2 * math.pi, 33):
        rr = 3.15 * s * (1 + 0.1 * max(0.0, -math.sin(t)))
        ring.append(wc + (side_p * math.cos(t) + fwd_p * math.sin(t)) * rr)
    f.add(Tube(ring, [0.42] * len(ring)), k=0.08)
    bk = wc + fwd_p * 3.3 * s
    Mb = np.stack([side_p, fwd_p, up_p], 1)
    f.add(Box(bk, np.array([0.6, 0.2, 0.55]), 0.08, Mb), k=0.05)
    f.sub(Box(bk + fwd_p * 0.2, np.array([0.32, 0.12, 0.28]), 0.04, Mb), k=0.03)
    pch = wc + (side_p * math.cos(-2.4) + fwd_p * math.sin(-2.4)) * 3.2 * s - up_p * 0.9
    f.add(Ellipsoid(pch, (0.9, 0.7, 1.0), Mb), k=0.15)  # pouch
    f.add(Ellipsoid(pch + up_p * 0.75 + fwd_p * 0.1, (0.95, 0.75, 0.35), Mb), k=0.08)  # pouch flap
    hem_c = pel - up_p * 3.1 * s
    for j in range(12):  # smock folds
        a = 2 * math.pi * j / 12 + rng.uniform(-0.1, 0.1)
        u = side_p * math.cos(a) + fwd_p * math.sin(a)
        f.add(Cone(hem_c + u * 3.4 * s + up_p * 3.5 * s, hem_c + u * 3.7 * s + up_p * 0.1,
                   rf(0.15), config.fdm_pick(rf(0.28), 0.5)), k=0.15)
    for sx in (-1, 1):  # a square patch on each knee
        kn = J[("knee", sx)]
        th = _n(J[("hip", sx)] - kn)
        out = _n(np.cross(th, (0, 0, 1.0))) * sx
        fw = _n(np.cross(out, th)) * sx
        if fw[1] > 0:
            fw = -fw
        f.add(Box(kn + fw * 0.85 * s + th * 0.8, np.array([0.55, 0.15, 0.6]), 0.05, np.stack([out, fw, th], 1)), k=0.04)
    # hands: chisel in the left, hammer in the right
    for op, q, k in sum(fist_ops(c_grip, -c_ax, (0.2, 0.3, 1.0), s=s * config.fdm_pick(1.1, 1.25),
                                 rh=config.fdm_pick(config.r_haft(0.3), 0.6)), []):
        f.apply(q, op, k)
    f.add(Cone(J[("wrist", 1)], c_grip + np.array([0, 0, 0.3]), config.fdm_pick(0.42, 0.56), config.fdm_pick(0.38, 0.52)), k=0.2)
    for op, q, k in sum(fist_ops(hm_grip, hm_ax, (-0.6, 0.5, 0.3), s=s * config.fdm_pick(1.1, 1.25),
                                 rh=config.fdm_pick(config.r_haft(0.32), 0.62)), []):
        f.apply(q, op, k)
    f.add(Cone(J[("wrist", -1)], hm_grip + np.array([-0.2, 0.2, 0.0]), config.fdm_pick(0.42, 0.56), config.fdm_pick(0.38, 0.52)), k=0.2)
    if config.FDM:
        for sx in (-1, 1):
            f.add(Cone(J[("elbow", sx)], J[("wrist", sx)], 0.6, 0.55), k=0.2)
    # chisel: an octagon-ish steel bar, mushroomed butt
    f.add(Cone(c_tip + c_ax * 0.1, c_butt, config.fdm_pick(0.36, 0.55), config.fdm_pick(0.4, 0.6)), k=0.04)
    f.add(Cone(c_butt - c_ax * 0.1, c_butt + c_ax * 0.25, 0.48, config.fdm_pick(0.42, 0.62)), k=0.05)
    # hammer: short haft through the fist, square head poised behind the chisel butt
    h_top = hm_grip + hm_ax * 2.4
    f.add(Cone(hm_grip - hm_ax * 1.4, h_top, config.fdm_pick(config.r_haft(0.32), 0.62)), k=0.05)
    hd_ax = _n(c_butt - h_top)
    hd_ax = _n(hd_ax - hm_ax * (hd_ax @ hm_ax))
    Mh = np.stack([hd_ax, hm_ax, np.cross(hd_ax, hm_ax)], 1)
    f.add(Box(h_top, np.array([1.25, 0.5, 0.5]), 0.1, Mh), k=0.05)
    for sgn in (-1, 1):  # faces of the head
        f.add(Box(h_top + hd_ax * sgn * 1.25, np.array([0.12, 0.58, 0.58]), 0.06, Mh), k=0.03)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(max(J["crown"][2], fl[2] + 1.0) - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    # ---- outcrop with the lode, rubble, pasty crust, candle stub, pick
    gops = []
    rx, ry = ROCK
    gops.append(("add", Ellipsoid(np.array([rx + 2.6, ry + 2.4, H + 3.5]), (2.9, 4.0, 6.0), rot_matrix(0, 8, 25)), 0.0))
    gops.append(("add", Ellipsoid(np.array([rx + 2.1, ry - 0.6, H + 5.0]), (2.0, 2.5, 4.8), rot_matrix(-6, -10, 10)), 0.8))
    gops.append(("add", Ellipsoid(np.array([rx + 1.8, ry + 6.4, H + 2.2]), (2.6, 2.8, 3.4), rot_matrix(0, 0, 40)), 0.8))
    gops.append(("add", Ellipsoid(np.array([rx + 1.3, ry - 2.4, H + 1.3]), (2.0, 1.9, 1.8)), 0.6))
    gops.append(("sub", Box(np.array([rx + 1.4, ry + 2.6, H + 13.2]), np.array([5.0, 7.0, 2.0]), 0.4, rot_matrix(14, -18, 20)), 0.6))
    ground = field_from_ops(gops, config.vox(0.07), pad=0.8)
    rock_fn = crust_fn(seed, amp=0.35, crack=0.0, cell=1.3)
    Xg, Yg, Zg2 = ground.grid()
    band = np.abs(ground.d) < 0.6
    Xb, Yb, Zb = (np.broadcast_to(A, ground.d.shape)[band] for A in (Xg, Yg, Zg2))
    ground.d[band] = (ground.d[band] + rock_fn(Xb, Yb, Zb)).astype(np.float32)
    # the lode: a band of tin crystals across the face where the chisel bites, and chisel marks
    for j in range(config.fdm_pick(26, 14)):
        t = j / max(1, config.fdm_pick(25, 13))
        base_p = c_tip + np.array([0.6 - 1.4 * t, 2.4 * t - 1.4, 2.2 - 4.4 * t]) * 1.0
        d0 = _n(c_tip - c_butt)
        tp = ground.surface_point(base_p - d0 * 2.0, d0, t_max=6.0)
        if tp is None:
            continue
        n_out = -d0 + rng.normal(size=3) * 0.35
        sz = rng.uniform(0.35, 0.6) * config.fdm_pick(1.0, 1.5)
        ground.add(Cone(tp - n_out * 0.2, tp + _n(n_out) * sz * 0.9, max(sz * 0.5, config.fdm_pick(0.34, 0.6)), config.fdm_pick(0.3, 0.5)), k=0.05)
    if not config.FDM:
        for j in range(5):  # chisel marks round the bite
            a = c_tip + np.array([0.25, -0.4, 0.0]) + np.array([0, 0, (j - 2) * 0.55])
            ground.sub(Cone(a - c_ax * 0.4, a + c_ax * 0.3 + np.array([0, 0.5, 0]), 0.12), k=0.05)
    gops2 = []
    for j in range(9):  # rubble and ore chips at the foot of the face
        p = np.array([rx - 1.0 + rng.uniform(-1.6, 1.6), ry - 1.2 + rng.uniform(-1.5, 1.8), H + 0.2])
        sz = rng.uniform(0.45, 0.95)
        gops2.append(("add", Ellipsoid(p, (sz, sz * 0.8, sz * 0.6), rot_matrix(*rng.uniform(0, 180, 3))), 0.08))
    # crust of pasty on a flat stone, left for the knocker
    st = np.array([-5.2, -4.4, H + 0.35])
    gops2.append(("add", Ellipsoid(st, (2.3, 1.8, 0.45), rot_matrix(0, 0, 20)), 0.1))
    Mp = rot_matrix(0, 0, -30)
    pc = st + np.array([0, 0, 0.75])
    gops2.append(("add", Ellipsoid(pc, (1.3, 0.85, 0.55), Mp), 0.1))
    gops2.append(("sub", Box(pc + Mp @ np.array([1.35, 0, 0]), np.array([0.6, 1.2, 1.0]), 0.1, Mp), 0.1))  # bitten end
    for j in range(6):  # crimped edge along the top
        q = pc + Mp @ np.array([-1.05 + 0.4 * j, 0.0, 0.5])
        gops2.append(("add", Ellipsoid(q, (config.fdm_pick(0.3, 0.45), 0.35, config.fdm_pick(0.3, 0.42)), Mp @ rot_matrix(0, 30 * (-1) ** j, 0)), 0.05))
    # spare candle stub in a lump of clay
    cs = np.array([-6.2, 2.6, H + 0.4])
    gops2.append(("add", Ellipsoid(cs, (0.9, 0.85, 0.55)), 0.12))
    gops2.append(("add", Cone(cs, cs + np.array([0.1, 0, 1.6]), config.fdm_pick(0.34, 0.52), config.fdm_pick(0.32, 0.5)), 0.06))
    # pick laid on the ground behind him
    pk = np.array([-2.6, 6.2, H + 0.45])
    pax = _n(np.array([1.0, -0.2, 0.0]))
    gops2.append(("add", Cone(pk - pax * 3.4, pk + pax * 2.6, config.fdm_pick(0.38, 0.55)), 0.05))
    hd_c = pk + pax * 2.4 + np.array([0, 0, 0.15])
    pside = _n(np.cross(pax, (0, 0, 1.0)))
    gops2.append(("add", Cone(hd_c, hd_c + pside * 2.6 + np.array([0, 0, -0.2]), config.fdm_pick(0.42, 0.6), config.fdm_pick(0.34, 0.5)), 0.06))
    gops2.append(("add", Cone(hd_c, hd_c - pside * 2.2 + np.array([0, 0, -0.2]), config.fdm_pick(0.42, 0.6), config.fdm_pick(0.34, 0.5)), 0.06))
    gops2.append(("add", Sphere(hd_c, 0.55), 0.08))
    g2 = field_from_ops(gops2, config.vox(0.07), pad=0.6)
    out = None
    for g in (ground, g2):
        Xg, Yg, Zg2 = g.grid()
        g.d = np.maximum(g.d, (H - 0.6) - np.broadcast_to(Zg2, g.d.shape)).astype(np.float32)
        g.d = np.maximum(g.d, np.sqrt(np.broadcast_to(Xg, g.d.shape) ** 2 + np.broadcast_to(Yg, g.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
        gm = g.to_manifold()
        out = gm if out is None else out + gm
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + out + m


def measure_height(m):
    """Top of the head (the candle flame) above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/knocker.py",
#  "items": [
#   {"id": "detail:knocker", "name": "Knocker", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 14.0, "preview": "dnd-minis/previews/detail/knocker.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["caves", "hills", "mountain"],
#     "features": ["hooked nose", "long beard", "pointed ears", "wizened face"],
#     "gear": ["belt pouch", "chisel", "miner's hat", "pasty", "pick", "tallow candle"],
#     "origin": ["britannic"],
#     "pose": ["hunched, chiselling the rock"],
#     "race": ["knocker"],
#     "role": ["trickster"],
#     "weapons": ["hammer"]}}
#  ]}
# ///

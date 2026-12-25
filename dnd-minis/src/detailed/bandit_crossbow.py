"""Bandit (crossbow) (#57), Medium, 25 mm base: a bandit crossbowman taking aim, left foot forward, the
crossbow's butt braced in the right shoulder, the right hand on the wrist of the stock with a finger
by the trigger lever, the left hand under the fore-stock, and the head tilted onto the stock to sight
along the bolt.

Bandana knotted at the back of the head with two hanging tails; cloth mask over the nose and lower
face. Padded (quilted) jacket with vertical quilting channels on the body and skirt and ring-quilted
sleeves; belt with a buckle, a bolt quiver on the right hip and a pouch on the left; trousers; boots.
Crossbow: stock with a flared butt, bolt groove, nut and trigger lever; steel prod lashed to the
tiller; string drawn back to the nut; a bolt with a pointed head and fletching; a foot stirrup.

Conventions: millimetres, Z up, the bandit faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.canine import _basis, _n, _tip
from detailed.human import (Blade, Inter, Plane, Skirt, Union, add_ring, add_strap, sleeve_folds, solve_pose,
                            surface_ring, torso_ops, tube_ops)
from detailed import bandit_kit as bk

META = {"name": "Bandit (crossbow)", "diam": 25.0, "size": "M", "height": 31.0, "color": (146, 138, 120)}
TAGS = {"category": "monster", "race": "human", "creature_type": "humanoid", "role": "bandit",
        "weapons": ["crossbow"], "gear": ["quiver", "bolt", "pouch", "belt"], "armor": "padded",
        "features": ["bandana", "mask", "boots"], "pose": "aiming"}
INFO = {}
CROWN = 30.7
AIM = _n((0.03, -1.0, 0.0))
UP = np.array([0, 0, 1.0])


def pose(H):
    s = 1.07
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "pelvis": (0.0, 1.5, 0.0), "pelvis_rot": (2, 0, -16), "chest_rot": (6, 0, -14),
         "head_rot": (13, -15, 26),
         "ankle": {1: (2.2, -1.6, za), -1: (-2.6, 4.0, za)},
         "toe": {1: (0.1, -1.0, 0), -1: (-0.75, -0.65, 0)},
         "knee_pole": {1: (0.2, -1.0, 0.0), -1: (-0.6, -0.8, 0.0)},
         "hand": {-1: (-3, -5, H + 22), 1: (2, -7, H + 22)},
         "elbow_pole": {-1: (-1.0, 0.2, -0.5), 1: (0.3, 0.0, -1.0)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 1.5, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    J0 = solve_pose(p)
    B = J0[("sh", -1)] + np.array([1.05, -1.25, 0.55]) * s  # butt in the shoulder pocket
    p["hand"] = {-1: B + AIM * 2.3 * s - UP * 0.5 * s, 1: B + AIM * 5.5 * s - UP * 0.75 * s}
    return p, g, B


def crossbow_ops(B, s):
    """Crossbow from the butt B along AIM. Returns (ops, info)."""
    A = AIM
    W = np.cross(A, UP)  # toward the bandit's right
    M = np.stack([W, UP, A], 1)  # box frame: x side, y up, z along the aim
    rh = config.r_haft
    P = lambda a, u=0.0, w=0.0: B + A * a * s + UP * u * s + W * w * s
    ops = [("add", Box(P(1.0, -0.15), np.array([0.5, 1.0, 1.0]) * s, 0.35 * s, M), 0.0),  # flared butt
           ("add", Box(P(3.4, 0.15), np.array([0.42, 0.55, 2.2]) * s, 0.25 * s, M), 0.35 * s),  # stock
           ("add", Box(P(6.3, 0.2), np.array([0.5, 0.6, 1.0]) * s, 0.22 * s, M), 0.25 * s)]  # tiller head
    ops.append(("add", Box(P(0.05, -0.15), np.array([0.58, 1.08, 0.12]) * s, 0.08 * s, M), 0.05))  # butt plate
    det = [("sub", Cone(P(3.6, 0.78), P(7.4, 0.86), 0.17 * s), 0.05)]  # bolt groove
    # prod: steel bow across the front, curving back to the tips; lashing round the tiller
    pts_l, pts_r = [], []
    for t in np.linspace(0, 1, 9):
        pts_l.append(P(6.9 + 1.1 * t * t, 0.35, -3.9 * t))
        pts_r.append(P(6.9 + 1.1 * t * t, 0.35, 3.9 * t))
    rp = [max(0.36 - 0.1 * t, 0.26) * s for t in np.linspace(0, 1, 9)]
    for dz in (-0.22, 0.22):  # flat steel bar: two stacked tubes give a tall, narrow section
        sh_ = UP * dz * s * np.linspace(1.0, 0.35, 9)[:, None]
        ops += tube_ops(list(np.asarray(pts_l) + sh_), rp, k=0.12) + tube_ops(list(np.asarray(pts_r) + sh_), rp, k=0.12)
    for q in (pts_l[-1], pts_r[-1]):
        ops.append(("add", Ellipsoid(q, np.array([0.3, 0.4, 0.3]) * s, M), 0.06))  # tip nocks
    ops.append(("add", Box(P(1.6, -0.75), np.array([0.46, 0.45, 0.9]) * s, 0.3 * s, M), 0.4 * s))  # deeper butt (shoulder stock)
    ops.append(("add", Ellipsoid(P(2.0, 0.65, 0.42), np.array([0.25, 0.45, 1.2]) * s, M), 0.2 * s))  # cheek rest
    for k in range(3):
        a = 6.6 + 0.28 * k
        det.append(("add", Box(P(a, 0.25), np.array([0.62, 0.72, 0.09]) * s, 0.08 * s, M), 0.04))  # lashing turns
    # string drawn back to the nut
    nut = P(4.0, 0.8)
    rs = config.r_feature(0.3) * s
    det += tube_ops([pts_l[-1], nut], rs, k=0.04) + tube_ops([pts_r[-1], nut], rs, k=0.04)
    det.append(("add", Cone(P(4.0, 0.72, -0.45), P(4.0, 0.72, 0.45), config.r_feature(0.33) * s), 0.06))  # nut
    # bolt in the groove: shaft, pointed head, two fletching vanes
    rb = config.r_feature(0.31) * s
    det.append(("add", Cone(P(4.25, 0.92), P(8.2, 0.95), rb), 0.04))
    det.append(("add", Cone(P(8.2, 0.95), P(9.1, 0.97), config.r_feature(0.45) * s, _tip(0.1) * s), 0.04))
    t_v = config.fdm_pick(0.6, 1.0)
    det.append(("add", Blade([P(4.35, 1.1), P(5.5, 1.1)], [0.36 * s, 0.12 * s], t_v, W), 0.04))
    det.append(("add", Blade([P(4.35, 0.92, -0.18), P(5.5, 0.92, -0.18)], [0.3 * s, 0.1 * s], t_v, UP - W * 0.0), 0.0))
    # trigger lever under the stock and the stirrup loop ahead of the prod
    det.append(("add", Cone(P(2.4, -0.35), P(1.3, -1.45), rh(0.32) * s, rh(0.26) * s), 0.06))
    loop = [P(7.25 + 1.0 * math.sin(a), 0.1, 0.85 * math.cos(a)) for a in np.linspace(0, math.pi, 9)]
    det += tube_ops(loop, rh(0.42) * s, k=0.06)
    # iron fittings: bands at the tiller head and the butt
    for a in (5.35, 0.75):
        det.append(("add", Box(P(a, 0.1 if a > 2 else -0.15), np.array([0.6 if a > 2 else 0.6, 0.72 if a > 2 else 1.1, 0.12]) * s, 0.08 * s, M), 0.04))
    return ops, det


def bandana_ops(J, P):
    """Head scarf over the skull, edge across the forehead, knot at the back with two hanging tails."""
    s, R = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    up, fwd = R @ np.array([0, 0, 1.0]), R @ np.array([0, -1.0, 0])
    n = -(up - fwd * 0.6)  # keep the side above the forehead edge and behind it
    p0 = P((0, -1.9, 0.62))
    cap = Inter(E((0, 0.45, 0.55), (2.07, 2.38, 2.15)), Plane(p0, n), 0.05 * s)  # cloth pulled close over the hair
    hem = Inter(Inter(E((0, 0.45, 0.55), (2.17, 2.48, 2.25)), Plane(p0, n), 0.04 * s), Plane(p0 + _n(n) * 0.3 * s, -n), 0.04 * s)
    ops = [("add", cap, 0.1 * s), ("add", hem, 0.06 * s)]
    knot = P((0.35, 2.45, -0.75))
    ops.append(("add", Ellipsoid(knot, np.array([0.55, 0.45, 0.48]) * s, R), 0.15 * s))
    for sx in (-1, 1):  # the knot's two loops, pulled flat
        ops.append(("add", Ellipsoid(knot + R @ (np.array([sx * 0.55, 0.15, 0.12]) * s), np.array([0.5, 0.3, 0.34]) * s, R @ rot_matrix(0, sx * 25, 0)), 0.1 * s))
    t = config.fdm_pick(0.68, 1.05)
    # tails fall under gravity onto the nape and lie along the back of the neck and the collar, instead of
    # standing off the head as stiff paddles: each passes through a point just behind the neck surface
    sc_, Rc = J["s"], J["Rc"]
    nape = J["neck"] + Rc @ (np.array([0, 1.05, 0.1]) * sc_)
    back = Rc @ np.array([0, 1.0, 0])
    for dx, ln, sw in ((-0.3, 2.5, -0.35), (0.45, 2.0, 0.45)):
        a = knot + R @ (np.array([dx, 0.2, -0.3]) * s)
        e = nape + np.array([sw, 0, 0]) * s - back * 0.45 * s - np.array([0, 0, ln - 1.6]) * s
        m = 0.5 * (a + e) - back * 0.55 * s  # sags in against the nape
        ops.append(("add", Blade([a, m, e], [0.52 * s, 0.62 * s, 0.55 * s], t, _n(back + np.array([0, 0, 0.2]))), 0.12 * s))
    det = []
    cc, cr = np.array([0, 0.45, 0.55]), np.array([2.07, 2.38, 2.15])

    def on_cap(dl, out=0.0):  # local direction -> point on the cap surface (pushed out by `out` mm)
        dl = _n(dl)
        r = 1.0 / math.sqrt(float(np.sum((dl / cr) ** 2)))
        return P(cc + dl * r) + R @ dl * out

    kd = _n(np.array([0.35, 2.0, -1.3]) - cc)  # toward the knot
    for i, az in enumerate((-70, -48, -26, -6, 14, 34, 56, 76)):  # folds pulled from the brow line back to the knot
        a0 = math.radians(az)
        d0 = np.array([math.sin(a0) * 1.0, -0.55 * math.cos(a0), 0.75 - 0.35 * abs(math.sin(a0))])
        pts = []
        for u in np.linspace(0.15, 0.95, 6):
            d = _n(_n(d0) * (1 - u) + kd * u + np.array([0, 0, 0.25 * math.sin(math.pi * u)]))
            pts.append(on_cap(d, 0.02))
        # soft raised drape lines only: the old alternate grooves bored pits and gashes through the thin
        # cap where they left its surface, reading as scars on a bald scalp
        if i % 2:
            det += tube_ops(pts[1:], [0.05 * s, 0.07 * s, 0.09 * s, config.r_feature(0.1 * s), config.r_feature(0.1 * s)], k=0.1 * s)
        else:
            det += tube_ops(pts[2:], [0.06 * s, 0.1 * s, config.r_feature(0.14 * s), config.r_feature(0.15 * s)], k=0.12 * s)
    return ops, det


def build(seed=57):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.095)
    p, g, B = pose(H)
    J = solve_pose(p)
    s = J["s"]
    ops, det = [], []
    ops += torso_ops(J, chest_mul=1.06)
    ops += bk.torso_extra_ops(J)
    ops += bk.garment_ops(J, chest=1.04)
    for sx in (-1, 1):
        ops += bk.arm_ops(J, sx, sleeve=1.22)
        ops += bk.leg_ops(J, sx)
        b, d = bk.boot_ops(J, sx, ground=g, top=0.5)
        ops += b
        det += d
    hb, hd, P = bk.head_ops(J, masked=True, hair="short")
    ops += hb
    det += hd
    mo, md = bk.mask_ops(J, P)
    bo, bd = bandana_ops(J, P)
    pel = J["pelvis"]
    skirt = Skirt((pel[0], pel[1] - 0.1, 0), 3.3 * s, 2.45 * s, pel[2] + 1.1, pel[2] - 3.9 * s, config.fdm_pick(0.9, 1.15),
                  flare=0.2, open0=0.06, open1=0.2, folds=(0.16, 16), hem_amp=0.12, vent=0.1, yaw=-16)
    cb, cd = crossbow_ops(B, s)
    W = np.cross(AIM, UP)
    fb_r, fd_r = bk.grip_ops(J[("hand", -1)] + UP * 0.1 * s, AIM, W + UP * 0.3, 0.5 * s, s=s, thumb_end=1), []
    fb_l, fd_l = bk.grip_ops(J[("hand", 1)] + UP * 0.05 * s, -AIM, -UP - W * 0.3, 0.55 * s, s=s, thumb_end=-1), []
    allops = ops + det + mo + bo + [("add", skirt, 0)] + cb + cd + fb_r + fb_l
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.2, np.max(his, 0) + 1.2
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    f.apply(skirt, "add", 0.3)
    idx = np.nonzero(np.abs(f.d) < 0.5)
    Pk = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    nA = Noise3(1.4, seed)
    wface = np.clip((np.linalg.norm(Pk - J["head"], axis=1) - 2.9 * s) / 0.8, 0.0, 1.0)
    f.d[idx] = (f.d[idx] + 0.05 * wface * nA(Pk[:, 0], Pk[:, 1], Pk[:, 2])).astype(np.float32)
    for op, q, k in det + mo + md:
        f.apply(q, op, k)
    bk.garment_details(f, J, back_folds=0)
    jacket_details(f, J)
    for op, q, k in bo + bd:
        f.apply(q, op, k)
    for op, q, k in cb + cd + fb_r + fd_r + fb_l + fd_l:
        f.apply(q, op, k)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    eye = J["head"] + J["Rh"] @ (np.array([-0.6, -2.0, -0.06]) * J["hs"])
    INFO["eye_above_stock"] = float(eye[2] - (B[2] + 0.95 * s))
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m_body


def jacket_details(f, J):
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    up_c, fwd_c = Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0])
    # quilting: vertical channels round the body
    for a in np.radians(np.arange(-150, 181, 30)):
        d = Rc @ np.array([math.sin(a), -math.cos(a), 0.0])
        pts = []
        for z in np.linspace(-4.6, 1.8, 10):
            c0 = J["chest"] + up_c * z * s
            q = f.surface_point(c0, d, t_max=7.0)
            if q is not None:
                pts.append(q)
        for a0, b0 in zip(pts[:-1], pts[1:]):
            if np.linalg.norm(b0 - a0) < 1.6 * s:
                f.sub(Cone(a0, b0, 0.09 * s), k=0.06 * s)
    # quilted sleeves: rings
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        for a, b, n, r in ((sh, el, 3, 1.3), (el, wr, 3, 1.05)):
            for t in np.linspace(0.25, 0.8, n):
                c0 = a + (b - a) * t
                ring = surface_ring(f, c0 + (b - a) * 0.0, b - a, (0, 0, 1), 0.1, n=14, out=-0.02, t_max=3.0)
                for p0, p1 in zip(ring, ring[1:] + ring[:1]):
                    if np.linalg.norm(p1 - p0) < 1.0 * s:
                        f.sub(Cone(p0, p1, 0.08 * s), k=0.05 * s)
        f.add(Cone(wr + (el - wr) * 0.02, wr + (el - wr) * 0.12, 1.0 * s), k=0.05)  # cuff
        sleeve_folds(f, J[("knee", sx)], J[("hip", sx)], 1.2 * s, n=2, s=s, side=J[("ankle", sx)] - J[("knee", sx)])
    # high collar and front closure toggles
    collar = surface_ring(f, J["neck"] - up_c * 0.3 * s, up_c, fwd_c, 0.3, n=28, out=0.0, t_max=4.0)
    add_ring(f, collar, 0.36 * s, k=0.15)
    for z in (-2.6, -1.4, -0.2, 1.0):
        q = f.surface_point(J["chest"] + up_c * z * s, fwd_c, t_max=6.0)
        if q is not None:
            f.add(Ellipsoid(q, np.array([0.45, 0.2, 0.15]) * s, _basis(fwd_c, up_c)[:, [0, 2, 1]]), k=0.05)
    # belt with buckle; bolt quiver on the right hip; pouch on the left
    wc = J["pelvis"] + Rp @ (np.array([0, 0, 1.25]) * s)
    zp = Rp @ np.array([0, 0, 1.0])
    belt = surface_ring(f, wc, zp, Rp @ np.array([0, -1.0, 0]), 0.4, n=40, out=0.1)
    add_strap(f, belt, wc, 0.85 * s, 0.4 * s, k=0.1)
    fp = Rp @ np.array([0, -1.0, 0])
    q = f.surface_point(wc, fp, t_max=6.0)
    if q is not None:
        f.add(Box(q + fp * 0.3 * s, np.array([0.6, 0.55, 0.2]) * s, 0.12 * s, _basis(fp, zp)[:, [0, 2, 1]]), k=0.06)
        f.sub(Box(q + fp * 0.5 * s, np.array([0.34, 0.3, 0.2]) * s, 0.06 * s, _basis(fp, zp)[:, [0, 2, 1]]), k=0.04)
    d = Rp @ _n((-1.0, 0.25, 0.0))
    q = f.surface_point(wc - zp * 1.2 * s, d, t_max=8.0)
    if q is not None:  # quiver: a leather case angled forward, bolt fletchings showing at its mouth
        ax = _n(zp * 1.0 + Rp @ np.array([0, 0.45, 0]))
        c = q + d * 0.85 * s
        f.add(Cone(c - ax * 2.4 * s, c + ax * 1.6 * s, 0.75 * s, 0.85 * s), k=0.15)
        f.add(Cone(c + ax * 1.5 * s, c + ax * 1.75 * s, 0.95 * s), k=0.05)  # rim
        for k in range(4):
            a = 2 * math.pi * k / 4
            o = (math.cos(a) * _basis(ax, d)[:, 0] + math.sin(a) * _basis(ax, d)[:, 1]) * 0.42 * s
            f.add(Cone(c + ax * 1.6 * s + o, c + ax * 2.6 * s + o, config.r_feature(0.3) * s), k=0.05)
            f.add(Blade([c + ax * 1.9 * s + o * 1.6, c + ax * 2.6 * s + o * 1.6], [0.25 * s, 0.12 * s], config.fdm_pick(0.6, 1.0), np.cross(ax, o)), k=0.03)
    d = Rp @ _n((1.0, 0.1, 0.0))
    q = f.surface_point(wc - zp * 0.9 * s, d, t_max=8.0)
    if q is not None:
        M = _basis(d, zp)
        c = q + d * 0.45 * s
        f.add(Box(c, np.array([0.75, 0.9, 0.5]) * s, 0.32 * s, M), k=0.15)
        f.add(Box(c + M[:, 1] * 0.5 * s + d * 0.12 * s, np.array([0.82, 0.4, 0.45]) * s, 0.22 * s, M), k=0.06)
        f.add(Sphere(c + M[:, 1] * 0.22 * s + d * 0.58 * s, 0.17 * s), k=0.04)


def measure_height(m):
    """Crown of the skull above the base top (the bandana adds about 0.3 mm)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bandit_crossbow.py",
#  "items": [
#   {"id": "detail:bandit_crossbow", "name": "Bandit (crossbow)", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/bandit_crossbow.jpg", "hp": 11, "armor_class": 12, "challenge": 0.125, "stat_block": "Bandit (SRD 5.1)", "engraved": "HP 11 (Bandit)",
#    "tags": {
#     "armor": ["padded"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "caves", "coast", "desert", "forest", "grassland", "hills", "jungle", "laboratory", "mountain", "ruins", "sewer", "swamp", "urban"],
#     "features": ["bandana", "boots", "mask"],
#     "gear": ["belt", "bolt", "pouch", "quiver"],
#     "pose": ["aiming"],
#     "race": ["human"],
#     "role": ["bandit"],
#     "weapons": ["crossbow"]}}
#  ]}
# ///

"""Salamander, Large, 50 mm base: a fire-serpent of the elemental plane, its long scaled tail coiled
round the base and rearing up into a muscular humanoid torso, lunging with a barbed spear held in both
hands, flames streaming off its spine and the frill behind its head.

Tail: a tapering tube laid along a spiral on the ground (a full wrap round the figure, the tip curling
in front), rising behind into the hips; overlapping scales crossed by raised chevron bands
(`spirit_naga._scales`), a row of dorsal spines along the top with flames licking off every other one,
ventral belly plates across the rising part, and a girdle of overlapping scale plates with a front boss
where the hips meet the tail. Torso on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`) scaled
to Large, with fiery scales, pectorals, abdominal blocks, deltoids, spines raking back off the shoulders
and a ridge of spines down the back. Hands: knuckled, clawed (`ghoul._hand` curled round the haft). Head:
a reptilian wedge snout, a heavy brow, eyes with slit pupils (resin), a deep open jaw with three big fangs
a side above and below, and a crown frill of swept-back spines each wreathed in a large flame
(`flameskull.lick`).

Spear: a long thick haft, raised steeply clear of the snout, with a binding, barbs and a broad
flame-shaped blade with a mid-rib and curling edges.

Base (rocky): volcanic rock with winding lava rivulets, cinders and embers.

Engraved HP 90 (SRD 5.1 Salamander).

Conventions: millimetres, Z up, the salamander faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n, _tip
from detailed.flameskull import lick
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, solve_pose, torso_ops
from detailed.spirit_naga import _scales

META = {"name": "Salamander", "diam": 50.0, "size": "L", "height": 50.0, "color": (186, 92, 52)}
TAGS = {"category": "monster", "race": "salamander", "creature_type": "elemental", "role": "skirmisher",
        "weapons": ["spear", "tail"], "gear": ["spear"], "armor": "none",
        "features": ["serpent tail", "flames", "spines", "frill", "fangs", "claws"],
        "pose": "lunging with a spear, tail coiled"}
HEAD_TOP = None


def _cubic(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


def tail_curve(pelvis, Zf):
    """Centre line from the hips down behind, then a spiral round the figure to the tip; with radii."""
    rise = [np.asarray(pelvis, float) + np.array([0, 0.5, -1.0]), pelvis + np.array([0, 4.0, -6.0]),
            np.array([0.0, 8.5, Zf(6.0)]), np.array([0.0, 8.8, Zf(3.4)])]
    pts = [_cubic(rise, t) for t in np.linspace(0, 1, 14)]
    n = 70
    for i in range(1, n + 1):
        u = i / n
        th = math.radians(90 + 395 * u)
        r = 8.8 + 11.0 * u
        rt = 3.4 * (1 - u) + 0.6 * u
        pts.append(np.array([r * math.cos(th) * 0.98, r * math.sin(th), Zf(rt * 0.9 + 0.1 * (1 - u))]))
    m = len(pts)
    rads = [4.5 - 1.1 * i / 13 if i < 14 else 3.4 * (1 - (i - 13) / n) + 0.6 * (i - 13) / n for i in range(m)]
    rads[0] = 4.3
    return pts, rads


def build(seed=9090):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.6, "pelvis": (0.0, 3.0, Z(15.0)), "pelvis_rot": (6, 0, 0), "chest_rot": (14, 0, 18),
            "head_rot": (-12, 0, 12), "span_mul": 0.95, "head_scale": 1.05,
            "ankle": {-1: (-2.0, 3.0, Z(1.0)), 1: (2.0, 3.0, Z(1.0))},
            "hand": {-1: (-4.0, -7.0, Z(17.0)), 1: (6.0, -7.0, Z(26.0))},  # the spear raised clear of the snout
            "elbow_pole": {-1: (-1.0, 0.6, -0.5), 1: (0.8, 0.4, -0.8)}}
    J = solve_pose(pose)
    s = J["s"]
    ops = torso_ops(J, belly=-0.3, chest_mul=1.05)
    Pc = lambda q: J["chest"] + J["Rc"] @ (np.asarray(q, float) * s)  # noqa: E731
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.0, bare_forearm=True)
        ops += [("add", Ellipsoid(Pc((sx * 1.35, -1.75, 1.45)), np.array([1.35, 0.6, 0.95]) * s, J["Rc"]), 0.5),  # pectorals
                ("add", Ellipsoid(J[("sh", sx)] + J["Rc"] @ np.array([sx * 0.45, -0.1, 0.25]) * s, np.array([1.05, 1.15, 1.0]) * s, J["Rc"]), 0.5)]  # deltoids
        for j in range(3):  # abdominal blocks
            ops.append(("add", Ellipsoid(Pc((sx * 0.6, -1.75, -0.6 - 0.95 * j)), np.array([0.62, 0.42, 0.48]) * s, J["Rc"]), 0.35))
    # ---- the spear through both hands
    hR, hL = J[("hand", -1)], J[("hand", 1)]
    ax = _n(hL - hR)
    butt, tipb = hR - ax * 11.0, hL + ax * 10.5
    rh = config.r_haft(0.85)
    ops.append(("add", Cone(butt, tipb, rh, rh * 0.92), 0.0))
    hops = OpList()
    for sx, c in ((-1, hR), (1, hL)):
        wr = J[("wrist", sx)]
        _hand(hops, wr, _n(c - wr), _n(np.cross(ax, (0, 0, 1)) * -sx + np.array([0, 0, -0.3])), s=s * 1.1, spread=6.0, curl=62.0, talon=0.8)
    # ---- the tail
    pts, rads = tail_curve(J["pelvis"], Z)
    for i in range(len(pts) - 1):
        ops.append(("add", Cone(pts[i], pts[i + 1], rads[i], rads[i + 1]), 0.6 if i < 14 else 0.35))
    ops.append(("add", Cone(pts[-1], pts[-1] + _n(pts[-1] - pts[-2]) * 1.4, rads[-1], _tip(0.3)), 0.2))
    # ---- head: a reptilian wedge snout, brow, open fanged jaw, eyes
    Rh, hs = J["Rh"], J["hs"]
    P = lambda q: J["head"] + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    ops += [("add", E((0, 0.3, 0.2), (1.9, 2.2, 1.8)), 0.0),
            ("add", E((0, -1.8, -0.3), (1.25, 1.9, 0.95)), 0.6),  # upper snout
            ("add", E((0, -1.5, -1.45), (1.1, 1.7, 0.55)), 0.4),  # lower jaw, dropped
            ("add", Cone(J["neck"] - np.array([0, 0, 1.0]), P((0, 0.4, -0.8)), 1.6 * s, 1.3 * s), 0.6)]
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(58.0)), h)
    f.apply_ops(ops)
    for op, p, k in hops.ops:
        f.apply(p, op, k)
    # ---- scales: rows over the tail crossed by raised chevron bands, and fiery scales over the torso
    _scales(f, pts, rads, config.fdm_pick(0.24, 0.3), 1.0, ncol=18, sl=1.0, band=(6.5, 0.9, config.fdm_pick(0.22, 0.26)))
    tpts = [J["pelvis"] + np.array([0, 0, -1.0]), J["chest"], J["neck"] - np.array([0, 0, 0.6])]
    _scales(f, tpts, [5.5 * s, 4.8 * s, 3.0 * s], config.fdm_pick(0.16, 0.24), 0.6, ncol=34, sl=0.75)
    f.sub(E((0, -2.45, -1.05), (0.98, 1.5, 0.42)), k=0.15)  # the gape, deep
    f.add(E((0, -1.35, -1.85), (1.0, 1.6, 0.42)), k=0.35)  # the lower jaw, dropped further
    for sx in (-1, 1):
        f.add(E((sx * 0.85, -1.2, 0.55), (0.55, 0.75, 0.3)), k=0.25)  # brow ridge
        f.add(Sphere(P((sx * 0.98, -1.35, 0.25)), 0.38 * hs), k=0.05)  # eye
        if not config.FDM:
            f.sub(Cone(P((sx * 1.28, -1.45, 0.55)), P((sx * 1.28, -1.45, -0.05)), 0.12), k=0.02)  # slit pupil
        f.sub(Sphere(P((sx * 0.35, -3.55, -0.05)), rf(0.16)), k=0.03)  # nostril
        for j in range(3):  # fewer, bigger fangs, readable at print scale
            y = -3.25 + 0.75 * j
            ln = 0.75 if j == 0 else 0.55
            f.add(Cone(P((sx * 0.72 * (0.7 + 0.12 * j), y, -0.72)), P((sx * 0.7 * (0.7 + 0.12 * j), y, -0.72 - ln)), rf(0.3), _tip(0.12)), k=0.03)
            f.add(Cone(P((sx * 0.66 * (0.7 + 0.12 * j), y + 0.3, -1.6)), P((sx * 0.64 * (0.7 + 0.12 * j), y + 0.3, -1.6 + ln * 0.85)), rf(0.28), _tip(0.12)), k=0.03)
    # ---- the crown frill: swept-back spines, wreathed in flame
    fops = []
    for j in range(9):
        a = math.radians(-80 + 160 * j / 8)
        b = P((1.6 * math.sin(a), 0.6 + 0.6 * math.cos(a), 1.1 + 0.6 * math.cos(a)))
        d = _n(Rh @ np.array([0.7 * math.sin(a), 1.0, 0.8 * math.cos(a) + 0.2]))
        ln = 3.2 - 1.2 * abs(math.sin(a))
        f.add(Cone(b, b + d * ln, rf(0.6), rf(0.26)), k=0.2)
        lick(fops, b + d * ln * 0.3, _n(d + np.array([0, 0.5, 0.9])), rng.uniform(3.4, 5.0) * (1.0 if j % 2 == 0 else 0.75), rf(0.85), rng, curl=(0, 1.2, 0.5))
    # ---- spine ridge down the back
    for j in range(9):
        t = j / 8
        q = Pc((0, 2.6 - 0.3 * t, 2.8 - 5.0 * t))
        tp = f.surface_point(q - J["Rc"] @ np.array([0, 2.0, 0]) * s, J["Rc"] @ np.array([0, 1.0, 0.3]), t_max=8.0)
        if tp is not None:
            d = _n(J["Rc"] @ np.array([0, 1.0, 0.9]))
            f.add(Cone(tp - d * 0.3, tp + d * (1.5 - 0.5 * t), rf(0.55), _tip(0.2)), k=0.15)
    for sx in (-1, 1):  # spines raking back off the shoulders
        for j in range(3):
            q = J[("sh", sx)] + J["Rc"] @ np.array([sx * (0.3 + 0.35 * j), 0.5 + 0.25 * j, 1.0 - 0.15 * j]) * s
            d = _n(J["Rc"] @ np.array([sx * 0.5, 0.9, 0.9]))
            f.add(Cone(q - d * 0.3, q + d * (1.9 - 0.4 * j), rf(0.55), _tip(0.16)), k=0.12)
    # ---- a girdle of overlapping scale plates where the hips meet the tail, with a front boss
    gc = J["pelvis"] + J["Rp"] @ np.array([0, 0, 0.4]) * s
    for j in range(16):
        a = 2 * math.pi * j / 16
        dv = J["Rp"] @ np.array([math.cos(a), math.sin(a), 0.0])
        tp = f.surface_point(gc, dv, t_max=9.0)
        if tp is not None:
            Rg = np.stack([np.cross(J["Rp"] @ np.array([0, 0, 1.0]), dv), dv, J["Rp"] @ np.array([0, 0, 1.0])], 1) @ rot_matrix(-12, 0, 0)
            f.add(Ellipsoid(tp - dv * 0.1, np.array([1.05, 0.42, 0.9]) * s, Rg), k=0.08)
    tpb = f.surface_point(gc, J["Rp"] @ np.array([0, -1.0, 0.0]), t_max=9.0)
    if tpb is not None:
        nb = J["Rp"] @ np.array([0, -1.0, 0])
        f.add(Ellipsoid(tpb + nb * 0.2, np.array([1.0, 0.5, 1.0]) * s, J["Rp"]), k=0.08)  # boss
        f.add(Sphere(tpb + nb * 0.7, rf(0.5)), k=0.05)
    # flame tongues licking down from the front of the girdle (ported from #1505); own random stream
    rng_b = np.random.default_rng(seed + 11)
    for j in range(5):
        a = math.radians(-60 + 30 * j)
        bq = f.surface_point(gc, _n(J["Rp"] @ np.array([math.sin(a), -math.cos(a), 0.0])), t_max=10.0)
        if bq is not None:
            lick(fops, bq, _n(np.array([math.sin(a) * 0.4, -0.8, -0.6])), 2.6, rf(0.7), rng_b, curl=(0, -1.0, -0.4), fork=False)
    # ---- dorsal spines along the tail, flames off every third; ventral plates up the rising front
    up = np.array([0, 0, 1.0])
    for i in range(4, len(pts) - 4, 3):
        tg = _n(pts[i + 1] - pts[i - 1])
        sd = np.cross(tg, up)
        dors = _n(np.cross(sd, tg)) if np.linalg.norm(sd) > 1e-3 else np.array([0, 1.0, 0])
        if i < 14:
            dors = _n(dors * 0.3 + np.array([0, 1.0, 0.2]))
        r = rads[i]
        base_p = pts[i] + dors * r * 0.75
        sl = max(0.6, 1.8 * r / 3.6)
        f.add(Cone(base_p, base_p + _n(dors - tg * 0.5) * sl, rf(0.5 * max(r / 3.6, 0.6)), _tip(0.18)), k=0.15)
        if i % 6 == 4 and i < len(pts) - 16:
            lick(fops, base_p + dors * 0.4, _n(dors + up * 0.6), rng.uniform(2.6, 4.0), rf(0.75), rng, curl=(0, 1.0, 0.5))
    for i in range(3, 13):  # ventral plates: broad flat scutes up the rising front
        tg = _n(pts[i + 1] - pts[i - 1])
        belly = _n(np.array([0, -1.0, 0]) - tg * (tg @ np.array([0, -1.0, 0])))
        sd2 = _n(np.cross(tg, belly))
        f.add(Ellipsoid(pts[i] + belly * rads[i] * 0.82, (rads[i] * 0.62, 0.45, 0.55), np.stack([sd2, belly, tg], 1)), k=0.12)
    for op, p, k in fops:
        f.apply(p, op, k)
    # ---- spear head: a barbed flame-shaped blade, a binding below it, and a butt cap
    for j in range(5):
        f.add(Torus(tipb - ax * (0.4 + 0.35 * j), ax, rh + 0.05, rf(0.18)), k=0.03)
    sd = _n(np.cross(ax, (0, 0, 1)))
    blade_c = tipb + ax * 3.6
    Mb = np.stack([sd, np.cross(ax, sd), ax], 1)
    f.add(Ellipsoid(blade_c, (2.1, config.fdm_pick(0.55, 0.6), 4.2), Mb), k=0.2)
    f.add(Ellipsoid(blade_c, (0.5, 0.75, 3.6), Mb), k=0.2)  # the mid-rib
    f.add(Cone(blade_c + ax * 3.2, tipb + ax * 9.6, rf(0.65), _tip(0.2)), k=0.2)
    for sx in (-1, 1):  # barbs, and flame-curl edges
        b0 = tipb + ax * 1.3 + sd * sx * 1.2
        f.add(Cone(b0, b0 - ax * 2.0 + sd * sx * 2.0, rf(0.55), _tip(0.18)), k=0.1)
        for t_, ln in ((0.8, 1.5), (2.6, 1.2)):
            b1 = blade_c + ax * (t_ - 1.2) + sd * sx * 1.6
            f.add(Cone(b1, b1 + ax * ln + sd * sx * 1.0, rf(0.5), _tip(0.16)), k=0.1)
    f.add(Sphere(butt, rh * 1.5), k=0.1)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=5.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- volcanic floor: lava rivulets winding through cracks, cinders and embers
    gops = []
    lt = config.fdm_pick(0.34, 0.52)
    for k_ in range(5):
        a = 2 * math.pi * k_ / 5 + rng.uniform(-0.3, 0.3)
        q = np.array([5.0 * math.cos(a), 5.0 * math.sin(a), Z(0.0)])
        dd = np.array([math.cos(a), math.sin(a), 0.0])
        for i in range(22):
            dd = _n(dd + np.array([rng.normal() * 0.35, rng.normal() * 0.35, 0.0]))
            dd[2] = 0.0
            q = q + dd * 0.85
            if np.hypot(q[0], q[1]) > R_top - 1.2:
                break
            w_ = 0.75 - 0.025 * i
            gops.append(("add", Ellipsoid(q, (w_, w_, lt), rot_matrix(0, 0, math.degrees(math.atan2(dd[1], dd[0])))), 0.25))
    for _ in range(28):  # cinders
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(4.0, R_top - 1.5)
        sz = rng.uniform(0.35, 0.7)
        gops.append(("add", Box(np.array([r * math.cos(a), r * math.sin(a), Z(0.15)]), np.array([sz, sz * 0.8, sz * 0.6]), 0.08,
                                rot_matrix(rng.uniform(-30, 30), rng.uniform(-30, 30), rng.uniform(0, 90))), 0.05))
    for _ in range(18):  # embers
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(4.0, R_top - 1.5)
        gops.append(("add", Sphere(np.array([r * math.cos(a), r * math.sin(a), Z(0.1)]), rf(0.38)), 0.05))
    ground = field_from_ops(gops, config.vox(0.1), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (frill and flames excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/salamander.py",
#  "items": [
#   {"id": "detail:salamander", "name": "Salamander", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/salamander.jpg", "hp": 90, "armor_class": 15, "challenge": 5.0, "stat_block": "Salamander (SRD 5.1)", "engraved": "HP 90",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["bludgeoning", "fire", "piercing"],
#     "environment": ["caves", "plane-of-fire", "underdark"],
#     "features": ["claws", "fangs", "flames", "frill", "serpent tail", "spines"],
#     "gear": ["spear"],
#     "immunity": ["fire"],
#     "origin": ["germanic"],
#     "pose": ["lunging with a spear, tail coiled"],
#     "race": ["salamander"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["skirmisher"],
#     "vulnerability": ["cold"],
#     "weapons": ["spear", "tail"]}}
#  ]}
# ///

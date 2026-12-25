"""Shambling Mound, Large, 50 mm base: a towering heap of rotting vegetation hauling itself out of a
swamp, hunched forward, the right arm (a twisted bundle of vines) raised high with its tendril fingers
splayed to strike, the left arm dragging through the muck, knuckles of root pressed into the mud.

The mound is a lumpy heap of mulch (overlapping ellipsoids under a large-scale noise displacement) with
a forward-slung crown. Over it run dozens of vines that follow its surface (each traced by rays from
the centre and lifted just proud of the skin), sprouting small leaves; curtains of moss and slime hang
in tapering strands from every overhang; bracket fungi stack up one flank and a few small caps grow on
the crown. In place of a face a dark maw gapes under the crown, fringed by root fangs. A sword hilt
and a boot stick out of the mass where the mound has engulfed its last victim.

Arms: bundles of five vines twisted round each other along a curved centreline, with a mossy cuff
where they leave the body; the raised hand splays into six hooked tendrils, the dragging hand sinks its
root knuckles into the mud.

Base (earth): swamp mud with a still pool, reeds and cattails, a lily pad and a half-sunk skull.

Engraved HP 136 (SRD 5.1 Shambling Mound).

Detail pass: slumped lobes, a hunched right shoulder and forked dead branches break the pear
silhouette; vines run down over the lower heap and roots spread from its foot; the maw is kept clear
of hanging moss; the arm vines are separate strands round a thin core, one or two peeling free; the
sword is half buried and the boot thrust further out with a cuff; the pool is sunk inside a raised mud
rim with flat water and drip rings; voxel 0.15 -> 0.18 (the STL was 40 MB).

Conventions: millimetres, Z up, the mound faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed.canine import _n, _tip
from detailed.parts import bezier_tube_ops, skull_ops, sword_ops

META = {"name": "Shambling Mound", "diam": 50.0, "size": "L", "height": 34.0, "color": (96, 110, 72)}
TAGS = {"category": "monster", "race": "shambling mound", "creature_type": "plant", "role": "ambusher",
        "weapons": ["slam", "engulf"], "gear": ["engulfed sword", "boot", "skull"], "armor": "none",
        "features": ["vines", "moss", "fungi", "maw", "tendrils", "swamp base"],
        "pose": "hunched forward, right arm raised to strike, left arm dragging"}
HEAD_TOP = None


def bezier(ctrl, t):
    """Point on a Bezier curve of any degree (de Casteljau)."""
    P = [np.asarray(p, float) for p in ctrl]
    while len(P) > 1:
        P = [a + (b - a) * t for a, b in zip(P[:-1], P[1:])]
    return P[0]


def vine_bundle(f, ctrl, r_total, n=5, twist=2.2, r_end=None, k=0.15, peel=(), rng=None):
    """Bundle of n separate vines twisted round a Bezier centreline (thin core between them) from
    r_total to r_end; strands listed in peel leave the bundle toward the end and curl away."""
    r_end = r_total * 0.7 if r_end is None else r_end
    ts = np.linspace(0, 1, 30)
    C = [bezier(ctrl, t) for t in ts]
    for j in range(n):
        a0 = 2 * math.pi * j / n
        pts = []
        rs = []
        for i, t in enumerate(ts):
            tg = _n(C[min(i + 1, len(C) - 1)] - C[max(i - 1, 0)])
            u, v, _w = frame(tg)
            R = r_total + (r_end - r_total) * t
            a = a0 + twist * 2 * math.pi * t
            off = 0.72 + (1.2 * max(0.0, t - 0.6) / 0.4 if j in peel else 0.0)  # peeling strands spring free
            pts.append(C[i] + (math.cos(a) * u + math.sin(a) * v) * R * off)
            rs.append(R * 0.4 * (1.0 - (0.5 * max(0.0, t - 0.6) / 0.4 if j in peel else 0.0)))
        for q0, q1, r0, r1 in zip(pts[:-1], pts[1:], rs[:-1], rs[1:]):
            f.add(Cone(q0, q1, max(r0, config.r_feature(0.3)), max(r1, config.r_feature(0.3))), k=k * 0.6)
    for q0, q1, t in zip(C[:-1], C[1:], ts[:-1]):  # the thin core the strands wind round
        R = r_total + (r_end - r_total) * t
        f.add(Cone(q0, q1, R * 0.45), k=0.3)
    return C


def build(seed=2718):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.18)  # (40 MB at 0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    nA, nB = Noise3(4.0, seed), Noise3(1.3, seed + 1)
    lumpy = lambda X, Y, Z_: 0.9 * nA(X, Y, Z_) + 0.25 * nB(X, Y, Z_)  # noqa: E731
    # ---- the heap
    core = [Ellipsoid((0, 1.5, Z(7.5)), (11.0, 9.5, 8.0)),
            Ellipsoid((0, 0.2, Z(17.0)), (9.6, 8.0, 7.0), rot_matrix(-10, 0, 0)),
            Ellipsoid((0, -2.6, Z(23.5)), (6.8, 6.0, 5.2), rot_matrix(-22, 0, 0)),
            Ellipsoid((0, -5.6, Z(26.0)), (4.6, 4.0, 3.6), rot_matrix(-30, 0, 0))]  # crown slung forward
    for sx in (-1, 1):
        core.append(Ellipsoid((sx * 7.6, -0.6, Z(20.0)), (4.0, 4.4, 3.8)))  # shoulders
    # break the pear: slumped lobes sagging off the flanks, the right shoulder hunched higher
    core += [Ellipsoid((-8.4, 4.6, Z(5.2)), (5.0, 4.6, 4.2), rot_matrix(0, 15, 20)),
             Ellipsoid((9.6, 5.4, Z(6.0)), (4.4, 4.0, 3.6), rot_matrix(0, -20, -15)),
             Ellipsoid((5.0, 8.4, Z(10.5)), (3.6, 3.2, 3.4)),
             Ellipsoid((-7.4, -2.0, Z(24.0)), (3.6, 3.4, 3.2))]
    ops = [("add", Displace(p, lumpy, 1.2), 2.2) for p in core]
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(36.0)), h)
    f.apply_ops(ops)
    # dead branches sticking out of the mass, with a fork or two
    for b0, b1, r0 in (((3.0, 6.0, Z(22.0)), (8.6, 11.2, Z(30.0)), 0.75), ((-4.0, 5.0, Z(14.0)), (-12.4, 9.0, Z(19.5)), 0.7),
                       ((6.0, 1.0, Z(17.0)), (13.0, 3.0, Z(23.5)), 0.6)):
        b0, b1 = np.asarray(b0), np.asarray(b1)
        mid = (b0 + b1) / 2 + np.array([0, 0, 0.8])
        f.apply_ops(bezier_tube_ops(b0, mid, b1, r0, rf(0.32), n=8, k=0.3))
        fk = b0 + (b1 - b0) * 0.65
        f.apply_ops(bezier_tube_ops(fk, fk + np.array([0.4, -0.6, 1.2]), fk + np.array([0.3, -1.4, 2.4]), r0 * 0.55, rf(0.3), n=5, k=0.12))
    # ---- the maw under the crown, fringed by root fangs
    maw = np.array([0, -9.6, Z(21.0)])
    f.sub(Ellipsoid(maw, (3.2, 2.6, 2.2), rot_matrix(-15, 0, 0)), k=0.8)
    for i in range(9):
        a = math.pi * (0.1 + 0.8 * i / 8)
        top = i % 2 == 0
        p0 = maw + np.array([3.5 * math.cos(a), 0.9, (2.5 if top else -2.5) * math.sin(a)])  # rooted in the rim
        tip = p0 + np.array([-math.cos(a) * 0.6, -1.6, (-1.7 if top else 1.5) * math.sin(a) * 0.9])
        if float(np.ravel(f.sample(p0[None, :]))[0]) > -0.3:
            continue  # only fangs rooted in solid rim
        f.add(Cone(p0, tip, rf(0.55), _tip(0.12)), k=0.15)
    # ---- arms
    sR, sL = np.array([-8.6, -1.4, Z(21.0)]), np.array([8.6, -1.0, Z(19.0)])
    armR = [sR, np.array([-14.0, -4.0, Z(24.0)]), np.array([-14.4, -9.0, Z(29.5)]), np.array([-11.2, -12.4, Z(31.0)])]
    armL = [sL, np.array([14.2, -2.0, Z(15.0)]), np.array([15.4, -7.0, Z(6.0)]), np.array([14.4, -10.4, Z(1.6)])]
    CR = vine_bundle(f, armR, 2.6, r_end=1.7, twist=1.2, peel=(1,))
    CL = vine_bundle(f, armL, 2.8, r_end=2.0, twist=1.0, peel=(2, 4))
    for s0, C in ((sR, CR), (sL, CL)):  # mossy cuff where the arm leaves the body
        f.add(Displace(Ellipsoid(C[3], (3.2, 3.2, 3.0)), lumpy, 1.0), k=1.2)
    # raised hand: six hooked tendril fingers splaying forward and up
    hR = CR[-1]
    dR = _n(CR[-1] - CR[-4])
    u, v, _w = frame(dR)
    for j in range(6):
        a = 2 * math.pi * j / 6 + 0.3
        side = math.cos(a) * u + math.sin(a) * v
        p1 = hR + dR * 2.0 + side * 1.6
        p2 = p1 + dR * 1.6 + side * 1.4 - np.array([0, 0, 0.6])
        f.apply_ops(bezier_tube_ops(hR, p1, p2, 0.75, _tip(0.15), n=10, k=0.2))
    # dragging hand: root knuckles pushed into the mud
    hL = CL[-1]
    for j in range(5):
        a = math.pi * (0.9 + 1.2 * j / 4)
        d = np.array([math.cos(a), math.sin(a), 0.0])
        p2 = np.array([hL[0], hL[1], Z(0.2)]) + d * 2.8 + np.array([0, -1.0, 0])
        f.apply_ops(bezier_tube_ops(hL, hL + d * 1.4 + np.array([0, -0.8, 0.4]), p2, 0.8, rf(0.4), n=9, k=0.25))
    # ---- vines running over the body, with leaves
    cen = np.array([0, 0.5, Z(13.0)])
    for i in range(120):
        cen = np.array([0, 0.5, Z(rng.uniform(4.0, 19.0))])  # down over the lower heap too
        a0 = rng.uniform(0, 2 * math.pi)
        el0 = rng.uniform(-1.0, 1.35)
        da = rng.uniform(-1.6, 1.6)
        de = rng.uniform(-0.9, 0.6)
        pts = []
        for t in np.linspace(0, 1, 14):
            a, el = a0 + da * t, el0 + de * t
            d = np.array([math.cos(a) * math.cos(el), math.sin(a) * math.cos(el), math.sin(el)])
            p = f.surface_point(cen, d, t_max=24.0)
            if p is None:
                break
            pts.append(p + (p - cen) / max(np.linalg.norm(p - cen), 1e-6) * 0.05)
        if len(pts) < 4:
            continue
        r0 = rng.uniform(0.38, 0.62)
        for q0, q1 in zip(pts[:-1], pts[1:]):
            if np.linalg.norm(q1 - q0) > 4.0:
                break
            f.add(Cone(q0, q1, rf(r0), rf(r0 * 0.92)), k=0.15)
        for q in pts[2::4]:  # a small leaf every few segments
            nrm = _n(q - cen)
            tg = _n(np.cross(nrm, rng.normal(0, 1, 3)))
            f.add(Ellipsoid(q + nrm * 0.12 + tg * 0.55, (0.55, 1.1, config.fdm_pick(0.34, 0.5)),
                            np.stack([np.cross(tg, nrm), tg, nrm], 1)), k=0.1)
    # roots spreading from the foot of the heap into the mud
    for j in range(11):
        a = 2 * math.pi * j / 11 + rng.uniform(-0.2, 0.2)
        d = np.array([math.cos(a), math.sin(a), 0.0])
        p = f.surface_point(np.array([0, 1.5, Z(2.0)]), d, t_max=20.0)
        if p is None:
            continue
        p0 = p - d * 0.6
        p2 = np.array([p[0], p[1], Z(0.15)]) + d * rng.uniform(2.5, 4.5) + np.cross(d, (0, 0, 1)) * rng.uniform(-1, 1)
        f.apply_ops(bezier_tube_ops(p0, (p0 + p2) / 2 + np.array([0, 0, 0.6]), p2, rf(0.7), rf(0.35), n=7, k=0.25))
    # ---- moss and slime hanging from the overhangs
    cen = np.array([0, 0.5, Z(13.0)])
    for i in range(70):
        a = rng.uniform(0, 2 * math.pi)
        el = rng.uniform(-0.55, 0.25)
        d = np.array([math.cos(a) * math.cos(el), math.sin(a) * math.cos(el), math.sin(el)])
        o = cen + np.array([0, 0, rng.uniform(2.0, 10.0)])
        p = f.surface_point(o, d, t_max=24.0)
        if p is None or p[2] < Z(4.0):
            continue
        if np.linalg.norm(p - maw) < 6.0:
            continue  # keep the maw clear of hanging moss
        ln = rng.uniform(2.0, 5.5)
        p0 = p - d * 0.25
        p2 = p0 + np.array([rng.uniform(-0.4, 0.4), rng.uniform(-0.4, 0.4), -ln])
        if p2[2] < Z(0.6):
            p2[2] = Z(0.6)
        f.apply_ops(bezier_tube_ops(p0, (p0 + p2) / 2 + d * 0.4, p2, rf(rng.uniform(0.5, 0.75)), _tip(0.14), n=7, k=0.2))
    for C in (CR, CL):  # moss hanging off the arms
        for t in (0.3, 0.45, 0.6, 0.75):
            q = C[int(t * (len(C) - 1))] - np.array([0, 0, 1.4])
            p2 = q + np.array([rng.uniform(-0.3, 0.3), rng.uniform(-0.3, 0.3), -rng.uniform(2.0, 3.5)])
            p2[2] = max(p2[2], Z(0.6))
            f.apply_ops(bezier_tube_ops(q + np.array([0, 0, 0.6]), (q + p2) / 2, p2, rf(0.6), _tip(0.14), n=6, k=0.2))
    # ---- fungi: bracket shelves up the left flank, small caps on the crown
    for i, (zz, a) in enumerate(((9.0, 0.35), (11.5, 0.5), (13.8, 0.3), (16.0, 0.55))):
        d = np.array([math.cos(a), -math.sin(a), 0.0])
        p = f.surface_point(np.array([0, 0.5, Z(zz)]), d, t_max=20.0)
        if p is None:
            continue
        w = 2.2 - 0.3 * i
        R = np.stack([np.cross((0, 0, 1), d), d, np.array([0, 0, 1.0])], 1)
        f.add(Ellipsoid(p + d * w * 0.35, (w, w * 0.7, config.fdm_pick(0.55, 0.7)), R), k=0.25)
        f.sub(Cone(p + d * w * 0.4 + np.array([0, 0, 0.6]), p + d * w * 0.4 + np.array([0, 0, 0.75]), w * 0.5), k=0.1)
    for q in ((-1.8, -5.2, 30.0), (1.6, -4.0, 30.2), (0.2, -7.2, 29.0), (2.8, -6.4, 28.6)):
        p = f.surface_point(np.array([q[0], q[1], Z(20.0)]), (0, 0, 1), t_max=20.0)
        if p is None:
            continue
        hgt = rng.uniform(0.9, 1.6)
        f.add(Cone(p - np.array([0, 0, 0.3]), p + np.array([0, 0, hgt]), rf(0.6), rf(0.5)), k=0.2)  # stem
        f.add(Ellipsoid(p + np.array([0, 0, hgt + 0.35]), (1.35, 1.35, 0.8)), k=0.15)  # domed cap
        f.sub(Ellipsoid(p + np.array([0, 0, hgt - 0.3]), (1.1, 1.1, 0.4)), k=0.1)  # gills hollow under it
        f.add(Cone(p - np.array([0, 0, 0.3]), p + np.array([0, 0, hgt + 0.3]), rf(0.6), rf(0.5)), k=0.2)  # stem through it
    # ---- the engulfed victim: a sword hilt and a boot sticking out of the mass
    st = np.array([7.6, -7.2, Z(10.4)])
    sw_dir = _n(np.array([0.45, -0.75, 0.45]))
    sword = sword_ops(st - sw_dir * 7.0, sw_dir, blade_len=11.0, spin=20.0)  # half buried: a hand's breadth of blade, crossguard and hilt out
    for op, p, k in sword:
        f.apply(p, op, k)
    bt = np.array([-8.6, -7.6, Z(4.8)])  # thrust further out of the mass
    bd = _n(np.array([-0.5, -0.8, -0.2]))
    f.add(Cone(bt - bd * 2.5, bt + bd * 1.0, 1.2, 1.1), k=0.3)  # boot shaft
    f.add(Cone(bt - bd * 0.2, bt + bd * 0.3, 1.32, 1.32), k=0.05)  # the turned-down cuff
    f.add(Ellipsoid(bt + bd * 1.4 + np.array([0, 0, -0.9]), (0.95, 1.8, 0.75),
                    np.stack([np.cross(bd, (0, 0, 1)), bd, np.array([0, 0, 1.0])], 1) if abs(bd[2]) < 0.9 else None), k=0.3)
    f.add(Cone(bt + bd * 0.9 + np.array([0, 0, -1.4]), bt + bd * 0.4 + np.array([0, 0, -1.4]), 0.85, 0.8), k=0.1)  # heel
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(np.array([0, -3.0, Z(20.0)]), (0, 0, 1), t_max=20.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    parts = sorted(f.to_manifold().decompose(), key=lambda m: -m.volume())
    m_fig = parts[0]  # safeguard: drop any leaf or moss tip the mesher leaves floating (none at print quality)
    # ---- swamp floor
    gops = []
    pc = np.array([-12.0, -13.0])
    pR = rot_matrix(0, 0, 25)
    gops.append(("add", Ellipsoid((pc[0], pc[1], Z(0.25)), (7.4, 5.0, 0.55), pR), 0.6))  # a raised rim of mud round it
    gops.append(("sub", Ellipsoid((pc[0], pc[1], Z(0.62)), (6.4, 4.1, 0.4), pR), 0.3))  # the pool, sunk into it
    gops.append(("add", Box((pc[0], pc[1], Z(0.12)), (6.0, 3.7, 0.18), 0.6, pR), 0.0))  # flat, still water
    for rr_ in (1.2, 2.0):  # rings spreading from a drip
        gops.append(("add", Ellipsoid((-10.4, -12.0, Z(0.3)), (rr_, rr_ * 0.8, 0.1)), 0.0))
        gops.append(("sub", Ellipsoid((-10.4, -12.0, Z(0.34)), (rr_ - 0.3, rr_ * 0.8 - 0.3, 0.12)), 0.0))
    gops.append(("add", Ellipsoid((-12.6, -13.4, Z(0.42)), (1.9, 1.7, 0.12)), 0.0))  # lily pad
    gops.append(("sub", Box((-11.6, -13.4, Z(0.45)), (0.9, 0.08, 0.3), 0.0, rot_matrix(0, 0, 30)), 0.03))  # its notch
    for cx, cy, n in ((15.0, 9.0, 9), (-16.0, 6.0, 8), (3.0, 18.0, 7), (17.0, -9.0, 6)):
        for j in range(n):
            a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 1.4)
            p0 = np.array([cx + r * math.cos(a), cy + r * math.sin(a), Z(-0.2)])
            ln = rng.uniform(4.0, 8.0)
            lean = np.array([rng.uniform(-0.25, 0.25), rng.uniform(-0.25, 0.25), 1.0])
            p2 = p0 + _n(lean) * ln
            gops += bezier_tube_ops(p0, (p0 + p2) / 2 + np.array([0.2, 0, 0]), p2, rf(0.42), rf(0.3), n=6, k=0.1)
            if j % 3 == 0:  # cattail head
                gops.append(("add", Cone(p2 - _n(lean) * 0.4, p2 + _n(lean) * 1.6, 0.6, 0.55), 0.2))
                gops.append(("add", Cone(p2 + _n(lean) * 1.6, p2 + _n(lean) * 2.4, rf(0.22)), 0.05))
    gops += skull_ops((10.0, -16.0, Z(0.9)), yaw=30, pitch=-20, roll=15, scale=1.0)
    ground = field_from_ops(gops, config.vox(0.1), pad=0.6)
    Xg, Yg, _ = ground.grid()
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.5)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the heap (crown) above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shambling_mound.py",
#  "items": [
#   {"id": "detail:shambling_mound", "name": "Shambling Mound", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/shambling_mound.jpg", "hp": 136, "armor_class": 15, "challenge": 5.0, "stat_block": "Shambling Mound (SRD 5.1)", "engraved": "HP 136",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "damage": ["bludgeoning"],
#     "environment": ["feywild", "forest", "jungle", "swamp"],
#     "features": ["fungi", "maw", "moss", "swamp base", "tendrils", "vines"],
#     "gear": ["boot", "engulfed sword", "skull"],
#     "immunity": ["lightning"],
#     "pose": ["hunched forward, right arm raised to strike, left arm dragging"],
#     "race": ["shambling mound"],
#     "resistance": ["cold", "fire"],
#     "role": ["ambusher"],
#     "weapons": ["engulf", "slam"]}}
#  ]}
# ///

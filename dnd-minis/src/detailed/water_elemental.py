"""Water Elemental (new monster, #661), Large, 50 mm base. A great surge of living water rising out
of a pool: a column of water twists up from the pool, narrowing above the surface and swelling
into a broad chest and shoulders. At the top the water rolls up and forward into a breaking crest
that curls over the face like a hood, its lip throwing spray. Beneath the crest, a face: hollow
eyes and a wide mouth in the smooth water. Two arms of water reach forward, the right a heavy fist
of water, the left an open hand that breaks into spray. Swirl lines run up the body, with bubbles
rising inside the surface. Base: a pool with ripple rings, two wet stones and a fish leaping from
the water. Engraved HP 114 (SRD 5.1 Water Elemental).

Detail pass: the crest drops further toward the sides (resin), its even tread of grooves replaced by
three irregular flow lines drifting sideways and streaming ripples drawn out along the curl; the foam
fingers curl down and back under the lip at uneven lengths; the jets end in droplets on longer
stalks, clearly separated; surges of water swell along both arms; the fist's splash crown is a
coronet, a flaring wall breaking into short points instead of ball-tipped fingers; fewer, smaller,
half-sunk bubbles; smoother (finer-segmented) current and flow grooves."""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Func, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.elemental import CurlSheet, Vortex, _n, _seg_frame, catmull, droplets, rock, tube_ops

META = {"name": "Water Elemental", "diam": 50.0, "size": "L", "height": 43.0, "color": (150, 176, 196)}
TAGS = {"category": "monster", "race": "water elemental", "creature_type": "elemental", "role": "brute",
        "weapons": ["fists"], "gear": [], "armor": "none",
        "features": ["water body", "wave crest", "spray", "bubbles", "no legs"], "pose": "surging"}


def build(seed=64):
    D = META["diam"]
    R, H, _ = base_dims(D)
    h = config.vox(0.14)
    g = H + 0.1
    pool_r = 20.5
    pool_z = H + 0.9  # pool surface

    def radius(Z):
        t = (Z - pool_z)
        close = np.sqrt(np.clip((g + 22.0 - Z) / 5.0, 0.0, 1.0))  # closes inside the chest, no ledge
        return (4.6 + 7.0 * np.exp(-t / 2.0) + 2.4 * np.clip((t - 6.0) / 12.0, 0.0, 1.0) ** 1.3) * close

    def axis(Z):
        t = np.clip((Z - g) / 20.0, 0.0, 1.0)
        return -0.8 * np.sin(t * 2.0), 1.0 * t

    nz = Noise3(3.0, seed)
    amp_fn = lambda th, Z: 0.07 * np.clip((g + 22.0 - Z) / 6.0, 0.0, 1.0)
    col = Vortex(g - 0.8, g + 22.0, radius, axis, lobes=5, amp_fn=amp_fn, twist=0.2, noise=nz, namp=0.2,
                 rmax=12.5, lip=0.6)
    ops = [("add", col, 0.0)]
    # ---- the pool: a disc with ripple rings
    def pool(X, Y, Z):
        r = np.sqrt(X * X + Y * Y)
        top = pool_z + 0.22 * np.sin(r * 1.25) * np.clip(1.0 - r / pool_r, 0.0, 1.0) ** 0.5
        d_top = Z - top
        d_side = r - pool_r
        k = 0.8  # rounded pool edge
        a = np.maximum(d_top + k, 0.0)
        b = np.maximum(d_side + k, 0.0)
        e = np.where((d_top + k > 0) & (d_side + k > 0), np.sqrt(a * a + b * b) - k, np.maximum(d_top, d_side))
        return np.maximum(e, (H - 1.0) - Z)
    ops.append(("add", Func(pool, (-pool_r, -pool_r, H - 1.0), (pool_r, pool_r, pool_z + 0.4)), 1.0))
    # ---- chest, shoulders, the rising back of the wave
    ops.append(("add", Ellipsoid((-0.6, 1.6, g + 21.5), (7.0, 5.4, 6.0), rot_matrix(-10, 0, 0)), 2.2))
    ops.append(("add", Ellipsoid((-0.6, 0.8, g + 26.5), (8.6, 5.4, 3.8), rot_matrix(-12, 0, 0)), 1.8))
    sh = {-1: np.array([-8.4, 0.2, g + 27.0]), 1: np.array([7.4, 1.2, g + 26.6])}
    for sx, c in sh.items():
        ops.append(("add", Ellipsoid(c, (3.3, 3.2, 3.0)), 1.4))
    # head under the crest
    hc = np.array([-0.4, -1.8, g + 30.2])
    ops.append(("add", Ellipsoid(hc, (3.6, 3.6, 4.0), rot_matrix(-8, 0, 0)), 1.6))
    # ---- breaking crest: a sheet of water rising up the back and curling forward over the head into a
    # barrel, its lip tapering and dropping toward the sides
    prof = [(4.6, g + 22.0), (5.6, g + 29.5), (4.2, g + 35.6), (0.8, g + 39.2), (-3.2, g + 39.8), (-6.6, g + 38.0),
            (-8.0, g + 35.0), (-7.2, g + 32.6), (-5.4, g + 32.0)]
    th = [2.8, 2.4, 2.0, 1.6, 1.25, 1.0, 0.8, config.fdm_pick(0.62, 0.66), config.fdm_pick(0.55, 0.6)]
    halfw = lambda u: 2.8 + 3.8 * np.sin(np.pi * np.clip(u * 0.8, 0.0, 1.0))  # a tongue: narrow root, wide curl
    sm = catmull([np.array(q) for q in prof], 6)  # smooth the profile: no facets on the sheet
    u_c = np.linspace(0, 1, len(prof))
    u_s = np.linspace(0, 1, len(sm))
    th_s = np.interp(u_s, u_c, th)
    ops.append(("add", CurlSheet([tuple(q) for q in sm], th_s, halfw, sag=config.fdm_pick(0.2, 0.1), x0=-0.4, R=1.0), 1.0))
    lip = np.array([-0.4, -8.0, g + 35.0])
    f = field_from_ops(ops, h, pad=3.0)
    # flow grooves along the back of the crest, following the curl
    P = catmull([np.array([0.0, y, z]) for y, z in prof[:7]], 5)
    # three irregular flow lines following the curl (not an even tread), each starting at a different
    # height and drifting sideways as it rises
    for xo, i0, drift in ((-2.8, 1, 0.5), (0.2, 3, -0.4), (2.6, 2, 0.7)):
        gp = []
        for i in range(i0, len(P) - 2, 2):
            xo_i = xo + drift * (i - i0) / len(P)
            tg = _n(P[i + 1] - P[i - 1])
            nout = np.array([0.0, tg[2], -tg[1]])  # outward normal of the profile
            q = f.surface_point(P[i] + np.array([-0.4 + xo_i, 0, -0.1 * xo_i * xo_i]) - nout * 0.2, nout, t_max=6.0)
            if q is not None:
                gp.append(q)
        if len(gp) >= 3:
            for op, p, k in tube_ops(gp, config.fdm_pick(0.2, 0.3), config.fdm_pick(0.42, 0.55), n=12, op="sub", k=0.3, ease=0.6):
                f.apply(p, op, k)
    # streaming ripples over the crest: noise drawn out along the curl, fading toward the body
    band = np.abs(f.d) < 0.6
    idx = np.nonzero(band)
    Pc = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    wc = np.clip((Pc[:, 2] - (g + 32.0)) / 3.0, 0, 1) * np.clip((Pc[:, 1] + 9.5) / 2.0, 0, 1)
    nc = Noise3(1.0, seed + 17)
    f.d[idx] = (f.d[idx] + config.fdm_pick(0.12, 0.05) * wc * nc(Pc[:, 0] / 0.45, Pc[:, 1] / 2.2, Pc[:, 2] / 2.2)).astype(np.float32)
    # ---- arms of water reaching forward
    ar = [sh[-1] + (-0.6, -0.6, 0), (-12.4, -4.0, g + 25.0), (-13.8, -9.4, g + 22.0), (-13.0, -13.0, g + 20.4)]
    al = [sh[1] + (0.6, -0.6, 0), (11.6, -3.4, g + 26.4), (13.0, -9.0, g + 27.4), (12.6, -12.4, g + 28.0)]
    for op, p, k in tube_ops(ar, 2.9, 2.2, n=6, k=0.9) + tube_ops(al, 2.7, 1.8, n=6, k=0.9):
        f.apply(p, op, k)
    for arm, r0, ts in ((ar, 2.9, (0.3, 0.68)), (al, 2.7, (0.35, 0.72))):  # surges of water swelling along each arm
        C = catmull(arm, 6)
        for t in ts:
            i = int(t * (len(C) - 1))
            tg = _n(C[min(i + 1, len(C) - 1)] - C[max(i - 1, 0)])
            f.add(Ellipsoid(C[i], (r0 * 0.95, r0 * 0.95, r0 * 1.5), _seg_frame(C[i] - tg, C[i] + tg, (0, 0, 1.0))[:, [1, 2, 0]]), k=0.9)
    fist = np.array([-12.8, -14.6, g + 20.0])
    f.add(Ellipsoid(fist, (2.8, 2.7, 2.5)), k=0.9)
    rng0 = np.random.default_rng(seed + 3)
    for arm, r0 in ((ar, 2.9), (al, 2.7)):  # surface currents spiralling down each arm into the body
        C = catmull(arm, 6)
        for ph in (0.0, math.pi):
            gp = []
            for i in range(1, len(C) - 1):
                tg = _n(C[i + 1] - C[i - 1])
                u, v = _seg_frame(C[i - 1], C[i + 1], (0, 0, 1.0))[:, 1], _seg_frame(C[i - 1], C[i + 1], (0, 0, 1.0))[:, 2]
                a = ph + 0.22 * i
                d = math.cos(a) * u + math.sin(a) * v
                q = f.surface_point(C[i], d, t_max=6.0)
                if q is not None:
                    gp.append(q)
            if len(gp) >= 3:
                for op, p, k in tube_ops(gp, config.fdm_pick(0.35, 0.5), config.fdm_pick(0.2, 0.3), n=8, op="sub", k=0.25):
                    f.apply(p, op, k)
    # a splash crown thrown up round the fist of water
    fd = _n(fist - np.asarray(ar[-2]))
    fu, fv = _seg_frame(fist - fd, fist, (0, 0, 1.0))[:, 1], _seg_frame(fist - fd, fist, (0, 0, 1.0))[:, 2]
    for j in range(16):  # a coronet: a thin flaring wall of water round the knuckles, breaking into short points
        a = 2 * math.pi * j / 16
        rd = math.cos(a) * fu + math.sin(a) * fv
        b0 = fist + fd * 1.0 + rd * 2.3
        mid = b0 + _n(rd * 0.7 + fd * 1.0) * 0.8
        tip = mid + _n(rd * 1.0 + fd * 0.5) * (0.5 + 0.5 * (j % 2) + rng0.uniform(0, 0.3))
        f.add(Cone(b0, mid, 0.62, 0.52), k=0.35)
        f.add(Cone(mid, tip, 0.52, config.r_haft(0.45)), k=0.15)
    hand = np.array([12.4, -14.0, g + 28.4])
    f.add(Ellipsoid(hand, (2.2, 1.6, 2.0), rot_matrix(20, 0, 0)), k=0.8)
    rng = np.random.default_rng(seed)
    for i in range(5):  # the open hand breaking into spray: short splayed jets
        a = math.radians(-60 + 30 * i)
        d = _n((0.5 * math.sin(a), -0.6, 0.7 * math.cos(a)))
        b = hand + d * 1.4
        f.add(Cone(b, b + d * (3.0 + rng.uniform(0, 1.0)), 0.75, config.r_haft(0.5)), k=0.3)
    # ---- face
    fc = hc + (0, -3.5, 0)
    for sx in (-1, 1):
        f.sub(Ellipsoid(fc + (sx * 1.4, 0.2, 0.6), (1.0, 1.2, 0.8)), k=0.4)
    f.sub(Ellipsoid(fc + (0, 0.1, -2.2), (1.6, 1.3, 1.1)), k=0.5)
    f.add(Ellipsoid(fc + (0, 0.5, 1.7), (3.0, 0.9, 0.8)), k=0.6)  # brow
    # ---- foam fingers along the lip, and directional jets ending in droplets on short stalks
    for j, xo in enumerate(np.linspace(-4.2, 4.2, 9)):
        q = lip + np.array([xo, 0.4, -0.1 * xo * xo])
        d = _n((xo * 0.08 + rng0.uniform(-0.1, 0.1), -0.7, -0.6))
        ln = 1.3 + 0.9 * rng0.uniform()
        m_ = q + d * ln
        d2 = _n(d + np.array([0, 0.5, -0.8]))  # curling down and back under the lip
        f.add(Cone(q, m_, 0.6, 0.5), k=0.25)
        f.add(Cone(m_, m_ + d2 * ln * 0.6, 0.5, config.r_haft(0.45)), k=0.12)
    for j, xo in enumerate((-3.6, -1.2, 1.4, 3.8)):
        q = lip + np.array([xo, 0.2, 0.6 - 0.1 * xo * xo])
        d = _n((xo * 0.12, -1.0, 0.25 + 0.1 * (j % 2)))
        jet = q + d * 2.4
        f.add(Cone(q, jet, 0.7, config.r_haft(0.45)), k=0.25)
        stalk = jet + d * 1.5
        f.add(Cone(jet, stalk, config.r_haft(0.45)), k=0.04)
        f.add(Sphere(stalk + d * 0.4, config.fdm_pick(0.5, 0.6)), k=0.05)
    # ---- swirl lines and bubbles up the body
    for j in range(4):
        a0 = j * math.pi / 2 + 0.4
        pts = []
        for t in np.linspace(0, 1, 7):
            z = pool_z + 1.5 + 11.5 * t
            a = a0 + 2.4 * t
            cx, cy = (float(v) for v in axis(np.array(z)))
            rr = float(radius(np.array(z)))
            pts.append((cx + (rr - 0.1) * math.cos(a), cy + (rr - 0.1) * math.sin(a), z))
        for op, p, k in tube_ops(pts, config.fdm_pick(0.45, 0.6), 0.12, n=5, op="sub", k=0.25, ease=0.6):
            f.apply(p, op, k)
    bub = []
    for i in range(6):  # fewer, smaller bubbles, half sunk into the surface
        z = pool_z + 2.0 + rng.uniform(0, 20.0)
        a = rng.uniform(0, 2 * math.pi)
        o = np.array([0.0, 0.0, z])
        q = f.surface_point(o, (math.cos(a), math.sin(a), 0.0), t_max=16.0)
        if q is not None:
            bub.append((q - np.array([math.cos(a), math.sin(a), 0.0]) * 0.28, rng.uniform(0.32, 0.4)))
    for q, r in bub:
        f.add(Sphere(q, config.fdm_pick(r, r + 0.2)), k=0.12)
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    # ---- in the pool: two wet stones and a fish leaping
    gops = []
    for (x, y, rx, ry, rz) in [(-15.5, 9.5, 2.6, 2.2, 1.8), (16.0, 8.0, 2.0, 1.7, 1.5)]:
        gops.append(("add", rock((x, y, pool_z - 0.2), (rx, ry, rz), seed=abs(int(x * 7 + y)) + 9, amp=0.35, cell=2.2), 0.3))
    # a fish leaping from a splash: laterally flattened body, forked tail, dorsal and pectoral fins
    sp0 = np.array([14.0, -4.0, pool_z + 0.2])
    spine = catmull([(15.2, -6.0, pool_z + 2.6), (16.4, -9.0, pool_z + 4.0), (17.0, -12.2, pool_z + 3.4), (17.0, -14.0, pool_z + 2.2)], 8)
    gops += tube_ops([sp0, (14.6, -5.0, pool_z + 1.4), spine[0]], 0.8, 0.6, n=4, k=0.3)  # the water it leaves by
    for j in range(8):  # splash crown where it broke the surface
        a = 2 * math.pi * j / 8
        b0 = sp0 + np.array([1.4 * math.cos(a), 1.4 * math.sin(a), 0.0])
        gops.append(("add", Cone(b0, b0 + np.array([0.5 * math.cos(a), 0.5 * math.sin(a), 1.2 + 0.3 * (j % 2)]), 0.55, config.r_haft(0.45)), 0.2))
    nseg = len(spine) - 1
    for i in range(nseg):
        t = (i + 0.5) / nseg
        a_, b_ = spine[i], spine[i + 1]
        tg = _n(b_ - a_)
        lat = _n(np.cross(tg, (0, 0, 1.0)))
        hz = 1.35 * math.sin(math.pi * (0.12 + 0.8 * t)) + 0.3
        hw = max(0.55 * hz, config.fdm_pick(0.45, 0.55))
        gops.append(("add", Ellipsoid((a_ + b_) / 2, (np.linalg.norm(b_ - a_) * 0.9 + 0.3, hz, hw), _seg_frame(a_, b_, lat)), 0.6))
    tail, head = spine[0], spine[-1]
    tg0 = _n(spine[1] - spine[0])
    lat0 = _n(np.cross(tg0, (0, 0, 1.0)))
    up0 = np.cross(lat0, tg0)
    for sgn in (-1, 1):  # forked tail
        d = _n(-tg0 * 0.8 + up0 * sgn * 0.6)
        gops.append(("add", Ellipsoid(tail + d * 1.2, (1.3, 0.55, config.fdm_pick(0.33, 0.5)), _seg_frame(tail, tail + d, lat0)), 0.2))
    mid = spine[nseg // 2]
    tgm = _n(spine[nseg // 2 + 1] - spine[nseg // 2 - 1])
    latm = _n(np.cross(tgm, (0, 0, 1.0)))
    upm = np.cross(latm, tgm)
    gops.append(("add", Ellipsoid(mid + upm * 1.5 - tgm * 0.4, (1.3, 0.8, config.fdm_pick(0.32, 0.5)),
                                  _seg_frame(mid, mid + _n(tgm - upm * 0.4), latm)), 0.2))  # dorsal fin
    tgh = _n(spine[-1] - spine[-3])
    lath = _n(np.cross(tgh, (0, 0, 1.0)))
    uph = np.cross(lath, tgh)
    for sgn in (-1, 1):  # pectoral fins
        q = head - tgh * 1.8 + lath * sgn * 0.6 - uph * 0.4
        d = _n(-tgh + lath * sgn * 0.6 - uph * 0.5)
        gops.append(("add", Ellipsoid(q + d * 0.6, (0.9, 0.45, config.fdm_pick(0.3, 0.5)), _seg_frame(q, q + d, uph)), 0.15))
    ground = field_from_ops(gops, config.vox(0.12), pad=0.8)
    for sgn in (-1, 1):
        ground.sub(Sphere(head - tgh * 0.7 + lath * sgn * 0.62 + uph * 0.25, 0.28), k=0.05)  # eyes
    ground.sub(Cone(head + tgh * 0.2 - uph * 0.15 - lath * 0.45, head + tgh * 0.2 - uph * 0.15 + lath * 0.45, 0.16), k=0.05)  # mouth
    ground.d = np.maximum(ground.d, (H - 0.7) - np.broadcast_to(ground.grid()[2], ground.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_body


def measure_height(m):
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/water_elemental.py",
#  "items": [
#   {"id": "detail:water_elemental", "name": "Water Elemental", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 43.0, "preview": "dnd-minis/previews/detail/water_elemental.jpg", "hp": 114, "armor_class": 14, "challenge": 5.0, "stat_block": "Water Elemental (SRD 5.1)", "engraved": "HP 114",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["bludgeoning"],
#     "environment": ["coast", "desert", "laboratory", "plane-of-water", "swamp", "water"],
#     "features": ["bubbles", "no legs", "spray", "water body", "wave crest"],
#     "immunity": ["poison"],
#     "origin": ["germanic"],
#     "pose": ["surging"],
#     "race": ["water elemental"],
#     "resistance": ["acid", "bludgeoning", "piercing", "slashing"],
#     "role": ["brute"],
#     "weapons": ["fists"]}}
#  ]}
# ///

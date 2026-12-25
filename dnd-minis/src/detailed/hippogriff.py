"""Hippogriff, Large, 50 mm base: an eagle-fronted, horse-bodied beast rearing up on a windy hilltop,
great feathered wings raised half open, the left foreleg lifted with its talons spread, the hooked beak
open in a scream. Behind the feathered shoulders it is a horse: a deep barrel, rounded hindquarters,
hind legs ending in hooves and a long, flowing horse tail.

Front half on the Griffon kit: the eagle head with crest feathers and a ruff of hackles, the eagle
forefeet (the right planted, the left raised) and the feathered wings. Hindquarters: the Lion / Wolf
hind legs (`wolf.hindleg_ops`) thickened for a horse, ending in the Horse kit's hooves
(`horse.hoof_ops`); a heavier barrel and rump; a flowing horse tail of many strands. Everything is built
in the 25 mm frame and scaled x1.9 onto the 50 mm base.

Base (rocky): a windy hilltop with grass tufts, a weathered boulder, a broken fence post and pebbles.

Engraved HP 19 (SRD 5.1 Hippogriff).

Conventions: millimetres, Z up, the hippogriff faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.bugbear import _seg_ell
from detailed.canine import _n, _tip
from detailed.parts import bezier_tube_ops
from detailed.lion import skeleton
from detailed.mummy import Band
from detailed.wolf import foreleg_ops, hindleg_ops, paw_ops
from detailed.horse import hoof_ops

SCALE = 1.9
META = {"name": "Hippogriff", "diam": 50.0, "size": "L", "height": 34.0, "color": (176, 150, 112)}
TAGS = {"category": "monster", "race": "hippogriff", "creature_type": "monstrosity", "role": "flying mount",
        "weapons": ["beak", "talons"], "gear": ["fence post"], "armor": "none",
        "features": ["feathered wings", "eagle head", "hooked beak", "talons", "horse hindquarters", "hooves", "horse tail"],
        "pose": "rearing, wings raised"}


def eagle_head_ops(c, R):
    """Eagle head in its frame (local -Y forward). Returns ops."""
    P = lambda q: c + R @ np.asarray(q, float)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), r, R)  # noqa: E731
    rf = config.r_feature
    ops = [("add", E((0, 0.2, 0.35), (1.35, 1.75, 1.35)), 0.0),  # domed crown
           ("add", E((0, -0.85, 0.0), (1.1, 1.15, 1.0)), 0.5),  # face
           ("add", E((0, -1.95, 0.0), (0.62, 1.05, 0.62)), 0.35),  # beak base
           ("add", Cone(P((0, -2.4, 0.0)), P((0, -3.0, -0.15)), 0.5, 0.42), 0.25),
           ("add", Cone(P((0, -3.0, -0.15)), P((0, -3.3, -0.8)), 0.42, rf(0.16)), 0.15),  # the hook
           ("add", Cone(P((0, -1.55, -0.6)), P((0, -2.55, -0.95)), 0.48, 0.24), 0.2),  # lower mandible, dropped
           ("sub", Cone(P((0, -1.6, -0.42)), P((0, -2.8, -0.55)), 0.2, 0.12), 0.08),  # the gape
           ("add", E((0, -1.6, 0.42), (0.62, 0.32, 0.3)), 0.15)]  # cere
    for sx in (-1, 1):
        ops += [("sub", Sphere(P((sx * 0.4, -2.05, 0.28)), rf(0.11)), 0.02),  # nostril
                ("add", Sphere(P((sx * 0.78, -1.05, 0.42)), 0.3), 0.05),  # eye
                ("add", E((sx * 0.72, -1.1, 0.8), (0.48, 0.6, 0.2)), 0.12)]  # heavy brow
        for j in range(3):  # swept-back crest feathers
            b = P((sx * (0.35 + 0.35 * j), 1.1, 1.0 - 0.25 * j))
            ops.append(("add", Cone(b, P((sx * (0.6 + 0.5 * j), 3.0 - 0.3 * j, 1.5 - 0.4 * j)), rf(0.42), rf(0.2)), 0.15))
    return ops


def talon_ops(c, fwd, raised):
    """Eagle foot at c: a scaly pad, three forward toes and a hind toe, each with a hooked talon."""
    rf = config.r_feature
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.array([-f[1], f[0], 0.0])
    up = np.array([0, 0, 1.0])
    ops = [("add", Sphere(c, 0.62), 0.3)]
    toes = [(f + sd * a * 0.6, 1.0) for a in (-1, 0, 1)] + [(-f, 0.7)]
    for d, ln in toes:
        d = _n(d)
        if raised:
            k1 = c + d * 0.9 * ln + up * 0.15
            k2 = k1 + _n(d - up * 0.3) * 0.8 * ln
            tp = k2 + _n(-up + d * 0.4) * 0.85
        else:
            k1 = c + d * 0.9 * ln + up * -0.2
            k2 = k1 + d * 0.8 * ln + up * -0.1
            tp = k2 + _n(d * 0.6 - up) * 0.75
        ops += [("add", Cone(c, k1, 0.34, 0.3), 0.15), ("add", Sphere(k1, 0.31), 0.08),
                ("add", Cone(k1, k2, 0.3, 0.26), 0.1), ("add", Cone(k2, tp, 0.26, rf(0.14)), 0.05)]
    return ops


def feather_wing_ops(sx, sh):
    """Feathered wing: arm bones, coverts, secondaries and a fan of primaries. Returns ops."""
    z = lambda x, y, zz: sh + np.array([sx * x, y, zz])  # noqa: E731
    el, wr, hd = z(2.6, 1.4, 1.5), z(5.0, 0.8, 3.1), z(6.9, 0.2, 4.6)
    span = _n(hd - wr)
    nrm = _n(np.cross(span, np.array([0, 1.0, -0.6]))) * sx
    back = _n(np.cross(nrm, span)) * sx
    if back[1] < 0:
        back = -back
    ops = [("add", Cone(sh, el, 0.62, 0.48), 0.3), ("add", Cone(el, wr, 0.48, 0.38), 0.2), ("add", Cone(wr, hd, 0.38, 0.28), 0.15)]
    hh = 0.17
    for i in range(9):  # primaries
        t = i / 8
        root = hd + (wr - hd) * t * 0.9
        ph = math.radians(8 + 70 * t)
        d = _n(span * math.cos(ph) + back * math.sin(ph))
        L = 3.8 - 1.0 * t
        ops.append(("add", Band(root + d * L * 0.5 + nrm * 0.04 * i, nrm, L * 0.5, 0.5, hh, side=d), 0.05))
    for i in range(7):  # secondaries along the forearm
        t = i / 6
        root = wr + (el - wr) * t
        d = _n(back - span * 0.15)
        L = 3.1 - 0.4 * t
        ops.append(("add", Band(root + d * L * 0.5 - nrm * 0.04 * i, nrm, L * 0.5, 0.55, hh, side=d), 0.05))
    for i in range(3):  # tertials by the body
        root = el + (sh - el) * (i / 3)
        d = _n(back + np.array([0, 0, -0.3]))
        ops.append(("add", Band(root + d * 1.2, nrm, 1.3, 0.55, hh, side=d), 0.05))
    for a, b in ((sh, el), (el, wr), (wr, hd)):  # coverts over the arm
        m = (a + b) / 2 + back * 0.8
        ops.append(("add", Band(m, nrm, float(np.linalg.norm(b - a)) * 0.6, 1.1, hh + 0.12, side=_n(b - a)), 0.3))
    return ops
TOP = None


def catmull(ctrl, n=200):
    P = np.asarray(ctrl, float)
    C = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    pts = []
    for i in range(1, len(C) - 2):
        p0, p1, p2, p3 = C[i - 1], C[i], C[i + 1], C[i + 2]
        for t in np.linspace(0, 1, 30, endpoint=False):
            t2, t3 = t * t, t * t * t
            pts.append(0.5 * (2 * p1 + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    pts.append(P[-1])
    pts = np.asarray(pts)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))])
    si = np.linspace(0, s[-1], n)
    return np.stack([np.interp(si, s, pts[:, k]) for k in range(3)], 1), si / s[-1]


def build(seed=1557):
    global TOP
    D = 25.0
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.08, 0.09))
    rh, rf = config.r_haft, config.r_feature
    g = H + 0.15
    S = skeleton(g)
    ops, det = [], []
    # ---- torso: deep chest, heavy shoulders, straight back, slim loin, rounded haunches
    ops += [("add", Ellipsoid((0, -1.0, g + 8.5), (2.25, 3.6, 2.4), rot_matrix(-3, 0, 0)), 0.0),  # ribcage
            ("add", Ellipsoid((0, -3.6, g + 7.8), (1.9, 1.7, 2.2)), 0.9),  # deep chest
            ("add", Ellipsoid((0, -4.5, g + 8.4), (1.4, 1.1, 1.5)), 0.6),  # point of the chest
            ("add", Ellipsoid((0, 2.2, g + 8.6), (2.3, 3.0, 2.3)), 0.9),  # horse barrel
            ("add", Ellipsoid((0, 5.6, g + 9.2), (2.35, 2.3, 2.2), rot_matrix(-8, 0, 0)), 0.9),  # rounded rump
            ("add", Ellipsoid((0, 6.4, g + 10.6), (1.6, 1.5, 1.0)), 0.8)]  # croup
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 1.4, -3.0, g + 9.4), (0.8, 1.5, 1.8), rot_matrix(-30, sx * 10, 0)), 1.0))  # shoulder blade
        ops.append(("add", Ellipsoid((sx * 1.15, -2.9, g + 10.3), (0.55, 1.1, 0.4), rot_matrix(-20, 0, 0)), 0.9))  # blade tip, standing up in the stalk
        ops.append(("add", Ellipsoid((sx * 1.75, -3.3, g + 7.2), (0.9, 1.3, 1.7), rot_matrix(20, 0, 0)), 0.6))  # deltoid / triceps mass
        ops.append(("add", Ellipsoid((sx * 1.45, 5.2, g + 7.2), (1.15, 2.4, 2.4), rot_matrix(22, 0, 0)), 0.8))  # haunch
    # ---- neck, carried low and forward
    ops.append(("add", Cone((0, -3.8, g + 9.2), (0.25, -6.3, g + 8.4), 1.75, 1.35), 0.8))
    ops.append(("add", Ellipsoid((0.1, -5.0, g + 8.7), (1.6, 1.6, 1.5)), 0.7))
    # ---- legs
    for key in ("rf", "lf"):
        J = S[key]
        ops += foreleg_ops(J)
        sh, el, wr = (np.asarray(p, float) for p in J[:3])
        fwd = _n(np.cross((1, 0, 0), _n(wr - el)))
        if fwd[1] > 0:
            fwd = -fwd
        ops.append(("add", _seg_ell(el, wr, 0.3, (1.0, 1.05, 1.5), off=fwd * 0.15, up=fwd), 0.4))  # big cat forearm
        ops.append(("add", Cone(el, wr, 0.95, 0.72), 0.35))  # heavy wrist and lower forearm
    for key in ("lh", "rh"):
        ops += hindleg_ops(S[key])
        hp, st = np.asarray(S[key][0], float), np.asarray(S[key][1], float)
        ops.append(("add", _seg_ell(hp, st, 0.55, (1.35, 1.5, 2.0)), 0.6))  # heavy horse thigh
    paws = []
    for key in ("lh", "rh"):  # hind hooves
        foot = np.array(S[key][-1], float)
        ops += hoof_ops(np.array([foot[0], foot[1] - 0.15, g - 0.15]), (0, -1.0, 0), r=0.62)
    rfoot = np.array(S["rf"][-1], float)
    ops += talon_ops(np.array([rfoot[0], rfoot[1] - 0.2, g + 0.45]), (0, -1, 0), False)
    ops += talon_ops(np.array(S["lf"][-1], float) + np.array([0, -0.2, -0.1]), (0.1, -1, 0), True)
    for key, f_, u_, front, side, pads, sc in paws:
        foot = np.array(S[key][-1], float)
        c = foot + np.array([0, 0.45, -0.35]) if key == "lf" else np.array([foot[0], foot[1] - 0.2, g - 0.1])
        b, d = paw_ops(c, f_, u_, s=sc, front=front, side=side, pads=pads)
        ops += b
        det += d
    # ---- horse tail: a short dock, then a long flowing switch of strands
    tr0 = np.array([0.0, 7.4, g + 10.0])
    ops.append(("add", Cone(tr0, tr0 + np.array([0, 1.0, -0.5]), 0.7, 0.55), 0.3))
    trng = np.random.default_rng(seed + 9)
    for j in range(7):
        a = (j - 3) * 0.22
        c4 = [tr0 + np.array([0, 1.0, -0.5]), tr0 + np.array([a * 0.3, 2.4, -0.2]), tr0 + np.array([a, 3.2, -3.2]),
              tr0 + np.array([a * 1.5, 3.0 + trng.uniform(-0.3, 0.3), -6.8 + trng.uniform(-0.6, 0.6)])]
        lp = [(1 - t) ** 3 * c4[0] + 3 * (1 - t) ** 2 * t * c4[1] + 3 * (1 - t) * t * t * c4[2] + t ** 3 * c4[3]
              for t in np.linspace(0, 1, 8)]
        for i in range(7):
            r0 = 0.42 - 0.025 * i
            ops.append(("add", Cone(lp[i], lp[i + 1], max(r0, rf(0.22)), max(r0 - 0.025, rf(0.2))), 0.15))
    # ---- head
    hc, hR = S["head_c"], S["head_R"]
    ops += eagle_head_ops(hc, hR)
    hd, he = [], []
    # ---- ruff of hackles round the neck and over the chest
    P = lambda q: hc + hR @ np.asarray(q, float)  # noqa: E731
    ops += [("add", Ellipsoid(P((0, 1.3, -0.2)), (1.9, 1.9, 1.9), hR), 0.8),
            ("add", Ellipsoid((0, -4.6, g + 8.0), (2.0, 2.0, 2.2)), 0.8),
            ("add", Ellipsoid((0, -3.6, g + 6.4), (1.4, 2.2, 1.1)), 0.7)]  # chest feathers
    # ---- feathered wings rooted over the shoulder blades, raised half open
    wing_ops = []
    for sx in (-1, 1):
        wing_ops += feather_wing_ops(sx, np.array([sx * 1.1, -2.6, g + 10.4]))
    ops += [("add", Ellipsoid((sx * 1.2, -2.5, g + 10.2), (0.8, 1.0, 0.7)), 0.5) for sx in (-1, 1)]  # wing roots
    f = field_from_ops(ops + wing_ops, h, pad=1.4)
    Xm, Ym, Zm = f.grid()
    mc = np.asarray(hc, float)
    near = np.abs(f.d) < 0.6
    near &= (np.broadcast_to(Ym, f.d.shape) < -1.0) & (np.broadcast_to(Ym, f.d.shape) > -7.0)
    near &= np.broadcast_to(Zm, f.d.shape) > g + 5.0
    Xs, Ys, Zs = (np.broadcast_to(A, f.d.shape)[near] for A in (Xm, Ym, Zm))
    ang = np.arctan2(Zs - (mc[2] + 0.3), Xs - mc[0])
    rad = np.hypot(Zs - (mc[2] + 0.3), Xs - mc[0])
    locks = 0.09 * np.abs(np.sin(9.0 * ang + 1.6 * Ys)) * np.clip(rad / 3.0, 0, 1)  # layered hackle scallops
    f.d[near] = (f.d[near] + locks).astype(np.float32)
    # ---- coat: short and sleek, fine streaks (resin) over a faint ripple
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Z))
    n1, n2 = Noise3(1.6, seed), Noise3(0.45, seed + 1)
    disp = config.fdm_pick(0.035, 0.05) * n1(Xb, Yb, Zb)
    if not config.FDM:
        disp = disp + 0.008 * np.sin(26.0 * (Xb * 0.55 + Zb * 0.85) + 2.5 * n2(Xb, Yb * 0.3, Zb))
    f.d[band] = (f.d[band] + disp).astype(np.float32)
    for op, p, k in det + hd + he:
        f.apply(p, op, k)
    for op, p, k in wing_ops:  # wings over the coat, so the membranes stay smooth
        f.apply(p, op, k)
    # keep everything above the ground plane
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point((-1.25, -2.85, g + 9.0), (0, 0, 1), t_max=4.0)
    TOP = float((top[2] - H) * SCALE) if top is not None else None
    m_body = f.to_manifold()
    # ---- rocky ledge: a slab, a gnawed bone, grass tufts, pebbles
    T = H + 0.1
    gops = [("add", Ellipsoid((-6.6, 6.2, H + 0.4), (3.0, 2.2, 1.6), rot_matrix(0, 8, 30)), 0.2),  # weathered boulder
            ("add", Ellipsoid((-8.2, 3.6, H + 0.2), (1.6, 1.3, 1.1), rot_matrix(0, -10, 60)), 0.4),
            ("add", Ellipsoid((-5.0, 8.8, H + 0.1), (1.3, 1.1, 0.8), rot_matrix(0, 0, 10)), 0.35),
            ("sub", Ellipsoid((-4.6, 4.8, H + 2.4), (2.0, 2.0, 0.9), rot_matrix(0, 30, 30)), 0.2),  # fractured face
            ("sub", Cone((-9.4, 5.0, H + 2.2), (-5.0, 8.6, H + 1.6), 0.16), 0.05)]  # crack
    fp = np.array([7.0, 6.4, H - 0.2])  # broken fence post with a dangling rail
    gops.append(("add", Box(fp + np.array([0, 0, 2.2]), np.array([0.6, 0.6, 2.4]), 0.15, rot_matrix(4, -6, 20)), 0.1))
    gops.append(("sub", Box(fp + np.array([0.4, 0, 4.6]), np.array([1.0, 1.0, 0.5]), 0.0, rot_matrix(0, 35, 20)), 0.1))  # snapped top
    gops.append(("add", Box(fp + np.array([-1.6, -1.2, 1.0]), np.array([2.2, 0.32, 0.45]), 0.1, rot_matrix(0, 25, 38)), 0.1))  # fallen rail
    rng = np.random.default_rng(seed)
    for cx, cy in ((7.5, -6.0), (-9.0, -1.5), (4.0, -9.4)):
        for _ in range(9):
            a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 0.8)
            p0 = np.array([cx + r * math.cos(a), cy + r * math.sin(a), H - 0.2])
            lean = rng.uniform(20, 45)
            ln = rng.uniform(1.1, 1.8)
            d = np.array([math.cos(a) * math.sin(math.radians(lean)), math.sin(a) * math.sin(math.radians(lean)),
                          math.cos(math.radians(lean))])
            gops += bezier_tube_ops(p0, p0 + np.array([0, 0, ln * 0.55]) + d * ln * 0.15, p0 + d * ln,
                                    rf(0.3), rf(0.2), n=4, k=0.05)
    for (x, y, r) in [(9.4, 1.0, 0.7), (-2.0, -10.2, 0.6), (2.6, 10.4, 0.55)]:
        gops.append(("add", Ellipsoid((x, y, H), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    for (x, y, a) in ((-8.8, 0.8, 30), (7.6, -4.8, -50)):  # dropped feathers
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        gops.append(("add", Band(np.array([x, y, H + 0.15]), (0, 0, 1), 1.4, 0.45, 0.14, side=d), 0.05))
        gops.append(("add", Cone(np.array([x, y, H + 0.25]) - d * 1.9, np.array([x, y, H + 0.25]) + d * 1.2, rf(0.22)), 0.03))
    gf = field_from_ops(gops, config.vox(0.08), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    fig = (gf.to_manifold() + m_body).scale((SCALE, SCALE, SCALE))
    R50, H50, _ = base_dims(META["diam"])
    fig = fig.translate((0.0, 0.0, H50 - SCALE * H))
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + fig


def measure_height(m):
    """Top of the shoulder blades above the base top (wings, head and tail excluded)."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hippogriff.py",
#  "items": [
#   {"id": "detail:hippogriff", "name": "Hippogriff", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/hippogriff.jpg", "hp": 19, "armor_class": 11, "challenge": 1.0, "stat_block": "Hippogriff (SRD 5.1)", "engraved": "HP 19",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["forest", "grassland", "hills", "mountain", "plane-of-air"],
#     "features": ["eagle head", "feathered wings", "hooked beak", "hooves", "horse hindquarters", "horse tail", "talons"],
#     "gear": ["fence post"],
#     "pose": ["rearing, wings raised"],
#     "race": ["hippogriff"],
#     "role": ["flying mount"],
#     "weapons": ["beak", "talons"]}}
#  ]}
# ///

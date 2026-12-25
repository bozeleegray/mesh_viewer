"""Gynosphinx, Large, 50 mm base: a lion-bodied sphinx with the serene head of a woman and great
feathered wings, crouched watchful on a desert ruin with one forepaw raised, her calm face framed by a
heavy fall of braided hair under a jewelled circlet with a rearing cobra on the brow.

Body, legs, paws, tail and feathered wings on the Androsphinx kit (itself on the Griffon / Manticore / Lion
kit, scaled x1.9 onto the 50 mm base): the lion's forepaws (the left raised), hind paws and tufted tail; the
Griffon's feathered wings raised half open. Head: a woman's composed face (a fine brow, almond eyes, a
straight slender nose, full lips, a rounded chin), no beard; a circlet with a central jewel and a uraeus;
long beaded braids falling over the chest and a mass of hair down the back of the neck (the mane-lock
texture of the Manticore, read here as hair).

Base (rocky): a desert ruin with a broken obelisk carved with glyph bands, a boulder, a bone and pebbles.

Engraved HP 136 (SRD 5.1 Gynosphinx).

Conventions: millimetres, Z up, the sphinx faces -Y, x > 0 is its left side.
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
from detailed.vrock import _scaled
from detailed.wolf import foreleg_ops, hindleg_ops, paw_ops

SCALE = 1.9
META = {"name": "Gynosphinx", "diam": 50.0, "size": "L", "height": 34.0, "color": (196, 168, 118)}
TAGS = {"category": "monster", "race": "sphinx", "creature_type": "monstrosity", "role": "guardian",
        "weapons": ["claws", "spells"], "gear": ["circlet", "uraeus", "obelisk"], "armor": "none",
        "features": ["feathered wings", "human head", "braided hair", "lion body"], "pose": "crouched watchful, forepaw raised"}
TAIL = [(0.0, 7.2, 9.0), (0.3, 9.4, 9.4), (0.8, 11.0, 8.6), (1.4, 11.6, 7.0), (2.0, 11.0, 5.8)]  # swept out behind in a curl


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


def woman_head_ops(c, R):
    """A woman's serene head with long beaded braids under a jewelled circlet (local -Y forward). Returns ops."""
    P = lambda q: c + R @ np.asarray(q, float)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), r, R)  # noqa: E731
    rf = config.r_feature
    ops = [("add", E((0, 0.1, 0.3), (1.15, 1.35, 1.4)), 0.0),  # cranium
           ("add", E((0, -0.75, -0.45), (0.88, 0.9, 0.98)), 0.5),  # face, tapering to the chin
           ("add", E((0, -1.42, 0.42), (0.8, 0.26, 0.18)), 0.25),  # fine brow
           ("add", Cone(P((0, -1.6, 0.3)), P((0, -1.85, -0.35)), 0.16, 0.22), 0.12),  # slender straight nose
           ("add", E((0, -1.55, -0.72), (0.36, 0.17, 0.13)), 0.1),  # full lips
           ("sub", Cone(P((-0.3, -1.72, -0.72)), P((0.3, -1.72, -0.72)), 0.045), 0.03),  # mouth line
           ("add", E((0, -1.25, -1.12), (0.42, 0.32, 0.3)), 0.2)]  # rounded chin
    for sx in (-1, 1):
        ops += [("sub", E((sx * 0.4, -1.42, 0.12), (0.26, 0.16, 0.14)), 0.06),  # almond socket
                ("add", Sphere(P((sx * 0.4, -1.32, 0.1)), 0.15), 0.03),  # eye
                ("add", E((sx * 0.62, -0.95, -0.35), (0.3, 0.28, 0.32)), 0.25)]  # cheekbone
    # hair: a mass over the crown, falling behind the ears
    ops.append(("add", E((0, 0.35, 0.55), (1.35, 1.5, 1.25)), 0.3))
    for sx in (-1, 1):
        ops.append(("add", E((sx * 1.15, 0.0, -0.5), (0.4, 0.9, 1.4)), 0.3))  # side falls over the ears
        for j in range(2):  # long beaded braids falling over the chest
            x0 = sx * (0.95 + 0.3 * j)
            pts = [P((x0, -0.6 - 0.1 * j, -0.6 - 0.6 * i)) + R @ np.array([0, -0.1 * i, 0]) for i in range(4)]
            for i in range(3):
                ops.append(("add", Cone(pts[i], pts[i + 1], rf(0.26), rf(0.24)), 0.1))
                ops.append(("add", Sphere((pts[i] + pts[i + 1]) / 2, rf(0.3)), 0.04))  # bead / plait knot
            ops.append(("add", Cone(pts[-1], pts[-1] + R @ np.array([0, 0, -0.5]), rf(0.32), rf(0.24)), 0.05))  # end cap
    # jewelled circlet with a central jewel and the uraeus
    ops.append(("add", E((0, 0.1, 0.95), (1.3, 1.45, 0.16)), 0.08))
    ops.append(("add", Sphere(P((0, -1.45, 0.85)), rf(0.22)), 0.04))
    ops.append(("add", Cone(P((0, -1.45, 1.0)), P((0, -1.65, 1.6)), rf(0.2), rf(0.18)), 0.05))
    ops.append(("add", E((0, -1.7, 1.7), (0.26, 0.13, 0.22)), 0.05))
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


def build(seed=1471):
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
            ("add", Ellipsoid((0, 2.6, g + 8.9), (1.75, 2.6, 1.75)), 0.9),  # slim loin
            ("add", Ellipsoid((0, 5.6, g + 9.0), (2.0, 2.0, 1.9), rot_matrix(-8, 0, 0)), 0.9)]  # rump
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
        ops.append(("add", _seg_ell(hp, st, 0.55, (1.15, 1.3, 1.8)), 0.6))  # thick thigh
    paws = [("rf", (0, -1, 0), (0, 0, 1), True, -1, False, 1.2), ("lh", (0, -1, 0), (0, 0, 1), False, 1, False, 1.1),
            ("rh", (0, -1, 0), (0, 0, 1), False, -1, False, 1.1),
            ("lf", (0, 0.34, -0.94), (0, -0.94, -0.34), True, 1, True, 1.15)]
    for key, f_, u_, front, side, pads, sc in paws:
        foot = np.array(S[key][-1], float)
        c = foot + np.array([0, 0.45, -0.35]) if key == "lf" else np.array([foot[0], foot[1] - 0.2, g - 0.1])
        b, d = paw_ops(c, f_, u_, s=sc, front=front, side=side, pads=pads)
        ops += b
        det += d
    # ---- tail: long and thick, nearly even to a rounded tip
    tpts, tu = catmull([(x, y, g + z) for x, y, z in TAIL])
    tr = lambda q: 0.8 - 0.42 * q  # tapering to the tuft
    for i in range(len(tpts) - 1):
        ops.append(("add", Cone(tpts[i], tpts[i + 1], rh(tr(tu[i])), rh(tr(tu[i + 1]))), 0.15 if i else 0.6))
    ops.append(("add", Sphere(tpts[-1], rh(tr(1.0))), 0.1))
    # ---- head
    hc, hR = S["head_c"], S["head_R"]
    ops += _scaled(woman_head_ops(np.zeros(3), hR), hc + hR @ np.array([0, -0.7, -0.1]), 1.5)
    hd, he = [], []
    # ---- ruff of hackles round the neck and over the chest
    P = lambda q: hc + hR @ np.asarray(q, float)  # noqa: E731
    ops += [("add", Ellipsoid(P((0, 1.6, 0.0)), (2.3, 1.8, 2.4), hR), 0.8),  # the mane round the head
            ("add", Ellipsoid((0, -4.4, g + 8.2), (2.3, 2.3, 2.4)), 0.8),
            ("add", Ellipsoid((0, -3.4, g + 6.2), (1.5, 2.4, 1.2)), 0.7)]  # chest fringe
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
    locks = 0.12 * np.sin(14.0 * ang + 0.8 * Ys) * np.clip(rad / 3.0, 0, 1)  # mane locks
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
    # ---- tail tuft
    tip = tpts[-1]
    td = _n(tpts[-1] - tpts[-6])
    f.add(Ellipsoid(tip + td * 0.6, (0.9, 0.9, 0.9)), k=0.3)
    rngs = np.random.default_rng(seed + 3)
    for j in range(7):
        d = _n(td + rngs.normal(size=3) * 0.35)
        f.add(Cone(tip + td * 0.5, tip + td * 0.5 + d * rngs.uniform(1.3, 1.9), rf(0.36), rf(0.26)), k=0.15)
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
    bc = np.array([-6.2, -6.6, T + 0.45])  # gnawed bone
    ba = _n(np.array([1.0, -0.5, 0.0]))
    gops.append(("add", Cone(bc - ba * 1.8, bc + ba * 1.8, rh(0.36), rh(0.32)), 0.1))
    for e in (-1, 1):
        for o in (-1, 1):
            gops.append(("add", Sphere(bc + ba * e * 1.9 + np.array([-ba[1], ba[0], 0]) * o * 0.3, rh(0.42)), 0.15))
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
    oc = np.array([5.8, 7.0, H + 0.0])  # a broken obelisk with glyph bands
    gops.append(("add", Box(oc + np.array([0, 0, 2.4]), np.array([1.1, 1.1, 2.4]), 0.1, rot_matrix(0, 4, 20)), 0.0))
    gops.append(("sub", Ellipsoid(oc + np.array([1.0, 0.4, 5.2]), (1.6, 1.6, 1.2), rot_matrix(30, 0, 0)), 0.15))  # broken top
    for j in range(4):
        gops.append(("sub", Box(oc + rot_matrix(0, 0, 20) @ np.array([0, -1.12, 0.8 + 0.9 * j]), np.array([0.8, 0.08, 0.1]), 0.0, rot_matrix(0, 4, 20)), 0.02))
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
# {"path": "dnd-minis/src/detailed/gynosphinx.py",
#  "items": [
#   {"id": "detail:gynosphinx", "name": "Gynosphinx", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/gynosphinx.jpg", "hp": 136, "armor_class": 17, "challenge": 11.0, "stat_block": "Gynosphinx (SRD 5.1)", "engraved": "HP 136",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["slashing"],
#     "environment": ["desert", "ruins"],
#     "features": ["braided hair", "feathered wings", "human head", "lion body"],
#     "gear": ["circlet", "obelisk", "uraeus"],
#     "immunity": ["psychic"],
#     "origin": ["egyptian", "greek"],
#     "pose": ["crouched watchful, forepaw raised"],
#     "race": ["sphinx"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["guardian"],
#     "weapons": ["claws", "spells"]}}
#  ]}
# ///

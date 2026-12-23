"""Griffon, Large, 50 mm base: an eagle-headed, eagle-winged lion rearing to strike on a rocky eyrie,
great feathered wings raised half open, the left foreleg lifted with its talons spread, the hooked beak
open in a scream.

Body, hind legs, paws and tail on the Manticore / Lion kit (`lion.skeleton`, `wolf` legs, scaled x1.9
onto the 50 mm base). Head: an eagle's: a domed crown, a heavy brow over the eyes, a cere, a long
hooked upper beak with the lower mandible dropped wide on a curled tongue, and swept-back crest
feathers; a ruff of hackles round the neck and chest with a layered scallop texture, and overlapping
feathers over the chest, forequarters and forelegs that give way to lion fur at the waist. Forelegs end
in eagle feet: scutes down the front of the shin, a scaly pad, three two-jointed forward toes and a hind
toe, each with a big hooked talon (the right planted, the left raised and spread). Hind paws with splayed
clawed toes. Wings: feathered, raised high, on an arm of humerus, forearm and hand bones; nine staggered
primaries and seven secondaries (constant-thickness feather slabs, `mummy.Band`, with shafts on both
faces), rows of greater and lesser coverts on both faces, marginal coverts over the arm. Lion tail
ending in a brush of locks curling down together.

Base (rocky): the eyrie ledge: a boulder, a woven nest of crossing twigs with two eggs, a gnawed bone,
tufts of flat grass blades, pebbles and two dropped feathers.

Engraved HP 59 (SRD 5.1 Griffon).

Conventions: millimetres, Z up, the griffon faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.bugbear import _seg_ell
from detailed.canine import _n
from detailed.parts import bezier_tube_ops
from detailed.lion import skeleton
from detailed.mummy import Band
from detailed.wolf import foreleg_ops, hindleg_ops, paw_ops

SCALE = 1.9
META = {"name": "Griffon", "diam": 50.0, "size": "L", "height": 34.0, "color": (168, 128, 84)}
TAGS = {"category": "monster", "race": "griffon", "creature_type": "monstrosity", "role": "flying predator",
        "weapons": ["beak", "talons"], "gear": ["nest", "egg"], "armor": "none",
        "features": ["feathered wings", "eagle head", "hooked beak", "talons", "tufted tail"], "pose": "rearing to strike, wings raised"}
def rs(r):
    """Radius for a feature built at the 25 mm scale and printed at x1.9: at least the minimum feature after scaling."""
    return max(r, config.fdm_pick(0.16, 0.27))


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
           ("add", Cone(P((0, -1.55, -0.62)), P((0, -2.45, -1.25)), 0.48, rs(0.22)), 0.2),  # lower mandible, dropped wide
           ("sub", Cone(P((0, -1.45, -0.42)), P((0, -2.75, -0.72)), 0.28, 0.16), 0.08),  # the gape
           ("add", Cone(P((0, -1.5, -0.72)), P((0, -2.15, -0.95)), rs(0.17), rs(0.12)), 0.05),  # tongue
           ("add", Cone(P((0, -2.15, -0.95)), P((0, -2.4, -0.82)), rs(0.12), rs(0.1)), 0.03)]  # its curled tip
    ops += [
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
            tp = k2 + _n(-up + d * 0.4) * 1.15
        else:
            k1 = c + d * 0.9 * ln + up * -0.2
            k2 = k1 + d * 0.8 * ln + up * -0.1
            tp = k2 + _n(d * 0.6 - up) * 1.0
        ops += [("add", Cone(c, k1, 0.34, 0.3), 0.15), ("add", Sphere(k1, 0.31), 0.08),
                ("add", Cone(k1, k2, 0.3, 0.28), 0.1), ("add", Cone(k2, tp, 0.3, rs(0.1)), 0.05)]  # big hooked talon
    return ops


def feather_wing_ops(sx, sh):
    """Feathered wing: arm bones, coverts, secondaries and a fan of primaries. Returns ops."""
    z = lambda x, y, zz: sh + np.array([sx * x, y, zz])  # noqa: E731
    el, wr, hd = z(2.5, 1.5, 2.2), z(4.7, 0.9, 4.6), z(6.1, 0.1, 7.0)  # raised high in a dramatic spread
    span = _n(hd - wr)
    nrm = _n(np.cross(span, np.array([0, 1.0, -0.6]))) * sx
    back = _n(np.cross(nrm, span)) * sx
    if back[1] < 0:
        back = -back
    ops = [("add", Cone(sh, el, 0.62, 0.48), 0.3), ("add", Cone(el, wr, 0.48, 0.38), 0.2), ("add", Cone(wr, hd, 0.38, 0.28), 0.15)]
    hh = config.fdm_pick(0.17, 0.27)
    sh_r = rs(0.11)

    def feather(root, d, L, w, off):
        c_ = root + d * L * 0.5 + nrm * off
        ops.append(("add", Band(c_, nrm, L * 0.5, w, hh, side=d), 0.03))
        for sg in (-1, 1):  # the shaft, standing on both faces
            ops.append(("add", Cone(root + d * 0.15 + nrm * (off + sg * hh * 0.8), root + d * L * 0.9 + nrm * (off + sg * hh * 0.6), sh_r, rs(0.08)), 0.02))
    for i in range(9):  # primaries, staggered so each vane steps over the next
        t = i / 8
        root = hd + (wr - hd) * t * 0.9
        ph = math.radians(6 + 74 * t)
        d = _n(span * math.cos(ph) + back * math.sin(ph))
        L = (4.3 - 1.1 * t) * (1.0 if i % 2 else 0.94)
        feather(root, d, L, 0.48, 0.09 * i)
        if i < 5:  # emarginated outer primaries: the tip narrows to a separate finger (ported from #1567)
            ops.append(("add", Band(root + d * (L + 0.5) + nrm * 0.09 * i, nrm, 0.65, 0.3, hh, side=d), 0.03))
    for i in range(7):  # secondaries along the forearm
        t = i / 6
        root = wr + (el - wr) * t
        d = _n(back - span * 0.15)
        L = 3.2 - 0.4 * t
        feather(root, d, L, 0.55, -0.09 * i)
    for row, (ln, n_, w_) in enumerate(((1.7, 9, 0.5), (1.0, 8, 0.42))):  # greater and lesser covert rows, both faces
        for i in range(n_):
            t = i / (n_ - 1)
            root = hd + (el - hd) * t + back * (0.15 + 0.35 * row)
            d = _n(back - span * 0.1)
            for sg in (-1, 1):
                ops.append(("add", Band(root + d * ln * 0.5 + nrm * sg * (hh * (2.0 + 1.6 * row)), nrm, ln * 0.5, w_, hh, side=d), 0.04))
    for i in range(3):  # tertials by the body
        root = el + (sh - el) * (i / 3)
        d = _n(back + np.array([0, 0, -0.3]))
        ops.append(("add", Band(root + d * 1.2, nrm, 1.3, 0.55, hh, side=d), 0.05))
    for a, b in ((sh, el), (el, wr), (wr, hd)):  # marginal coverts over the arm
        m = (a + b) / 2 + back * 0.45
        ops.append(("add", Band(m, nrm, float(np.linalg.norm(b - a)) * 0.6, 0.75, hh + 0.12, side=_n(b - a)), 0.3))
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


def build(seed=1468):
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
    paws = [("lh", (0, -1, 0), (0, 0, 1), False, 1, False, 1.1), ("rh", (0, -1, 0), (0, 0, 1), False, -1, False, 1.1)]
    for key in ("rf", "lf"):  # scutes down the front of the eagle shins
        wr_, ft_ = np.asarray(S[key][2], float), np.asarray(S[key][3], float)
        ax_ = _n(ft_ - wr_)
        fw_ = _n(np.array([0, -1.0, 0]) - ax_ * (ax_ @ np.array([0, -1.0, 0])))
        Rs = np.stack([_n(np.cross(fw_, ax_)), fw_, ax_], 1)
        for t_ in np.linspace(-0.2, 1.0, 6):
            det.append(("add", Ellipsoid(wr_ + (ft_ - wr_) * t_ + fw_ * 0.45, (0.42, 0.2, 0.24), Rs), 0.04))
    for key, sxp in (("lh", 1), ("rh", -1)):  # hind toes splayed forward of the paw, with claws
        ft_ = np.array(S[key][-1], float)
        c0 = np.array([ft_[0], ft_[1] - 0.2, g - 0.1])
        for a_ in (-1.5, -0.5, 0.5, 1.5):
            tq = c0 + np.array([a_ * 0.42, -0.95 - 0.12 * (1.5 - abs(a_)), 0.3])
            det.append(("add", Ellipsoid(tq, (0.28, 0.36, 0.26)), 0.12))
            det.append(("add", Cone(tq + np.array([0, -0.25, 0.0]), tq + np.array([0, -0.65, -0.12]), rs(0.12), rs(0.09)), 0.04))
    rfoot = np.array(S["rf"][-1], float)
    ops += talon_ops(np.array([rfoot[0], rfoot[1] - 0.2, g + 0.45]), (0, -1, 0), False)
    ops += talon_ops(np.array(S["lf"][-1], float) + np.array([0, -0.2, -0.1]), (0.1, -1, 0), True)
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
    wf = np.clip((-0.6 - Yb) / 1.6, 0.0, 1.0) * np.clip((Zb - (g + 0.6)) / 0.6, 0.0, 1.0)  # feathered forequarters
    if not config.FDM:
        disp = disp + (1 - wf) * 0.008 * np.sin(26.0 * (Xb * 0.55 + Zb * 0.85) + 2.5 * n2(Xb, Yb * 0.3, Zb))
    a_ = (g + 13.0 - Zb) / 0.42
    row_ = np.floor(a_)
    b_ = (Xb + 0.5 * Yb) / 0.5 + 0.5 * row_
    fb_ = b_ - np.floor(b_) - 0.5
    saw_ = a_ + 1.2 * fb_ * fb_
    saw_ = saw_ - np.floor(saw_)
    disp = disp + wf * config.fdm_pick(0.055, 0.07) * (0.45 - saw_ ** 1.3)  # overlapping feathers, free edges down
    f.d[band] = (f.d[band] + disp).astype(np.float32)
    for op, p, k in det + hd + he:
        f.apply(p, op, k)
    for op, p, k in wing_ops:  # wings over the coat, so the membranes stay smooth
        f.apply(p, op, k)
    # ---- tail tuft
    tip = tpts[-1]
    td = _n(tpts[-1] - tpts[-6])
    f.add(Ellipsoid(tip + td * 0.45, (0.62, 0.62, 0.62)), k=0.3)
    rngs = np.random.default_rng(seed + 3)
    curl_d = _n(np.cross(td, np.array([1.0, 0, 0])))
    if curl_d[2] > 0:
        curl_d = -curl_d
    for j in range(11):  # locks of the tuft, bundled like a brush and curling down together
        d = _n(td + rngs.normal(size=3) * 0.18)
        st_ = tip + td * 0.35 + rngs.normal(size=3) * 0.16
        ln = rngs.uniform(1.6, 2.4)
        cv = curl_d * rngs.uniform(0.5, 0.9) + rngs.normal(size=3) * 0.12
        f.apply_ops(bezier_tube_ops(st_, st_ + d * ln * 0.55 + cv * 0.3, st_ + d * ln * 0.85 + cv * ln * 0.5,
                                    rs(0.3), rs(0.12), n=6, k=0.1))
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
    bt = config.fdm_pick(0.17, 0.27)
    for cx, cy in ((7.5, -6.0), (-9.0, -1.5), (4.0, -9.4)):  # tufts of flat grass blades arching over
        for _ in range(12):
            a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 0.5)
            p0 = np.array([cx + r * math.cos(a), cy + r * math.sin(a), H - 0.2])
            lean = rng.uniform(25, 55)
            ln = rng.uniform(1.3, 2.1)
            dh = np.array([math.cos(a), math.sin(a), 0.0])
            for k_ in range(7):
                t0 = k_ / 7
                q = p0 + dh * ln * math.sin(math.radians(lean)) * t0 ** 1.4 + np.array([0, 0, ln * math.cos(math.radians(lean)) * t0 * (1.3 - 0.5 * t0) + 0.15])
                w_ = 0.3 * (1 - 0.65 * t0) + bt * 0.5
                gops.append(("add", Ellipsoid(q, (w_, bt, 0.36), rot_matrix(0, 0, math.degrees(a) + 90) @ rot_matrix(lean * t0, 0, 0)), 0.06))
    for (x, y, r) in [(9.4, 1.0, 0.7), (-2.0, -10.2, 0.6), (2.6, 10.4, 0.55)]:
        gops.append(("add", Ellipsoid((x, y, H), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    nc = np.array([5.6, 6.6, H + 0.35])  # nest of sticks with an egg
    for j in range(26):  # a woven rim of crossing twigs, some poking out
        a = 2 * math.pi * j / 26 + rng.uniform(-0.15, 0.15)
        rr_ = rng.uniform(1.7, 2.3)
        p0 = nc + np.array([rr_ * math.cos(a), rr_ * math.sin(a), 0.12 + 0.28 * (j % 3) / 2])
        tw = rng.uniform(-0.6, 0.6)
        d = _n(np.array([-math.sin(a) + tw * math.cos(a), math.cos(a) + tw * math.sin(a), rng.uniform(-0.25, 0.25)]))
        ln = rng.uniform(0.9, 1.6)
        gops.append(("add", Cone(p0 - d * ln, p0 + d * ln, rs(0.2), rs(0.16)), 0.05))
    gops.append(("add", Ellipsoid(nc + np.array([0, 0, -0.1]), (1.8, 1.8, 0.4)), 0.3))
    for eo, ea in (((0.45, 0.25, 0.42), 20), ((-0.55, -0.2, 0.38), -35)):  # two eggs nestled in the bowl
        gops.append(("add", Ellipsoid(nc + np.array(eo), (0.72, 0.55, 0.55), rot_matrix(0, 75, ea)), 0.08))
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

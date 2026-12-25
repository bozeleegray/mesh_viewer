"""Village Child (#47), Small, 25 mm base: a child waving with the right hand raised high, weight on
the right leg, a wooden toy sword held in the left hand with its tip resting on the ground.

Child proportions (large head, short limbs, round face with full cheeks, a small snub nose, big eyes
and an open smile). Tousled hair as strand clumps flowing from a crown whorl, with a fringe swept to
one side. An oversized tunic: wide sleeves with rolled-back cuffs, a loose skirt to the knees with
folds and a slightly ragged hem, a patch on the front, a drawstring neckline; a twisted rope belt
knotted at the hip with hanging ends. Bare legs and bare feet (toes, nails, ankle bones). Toy sword:
two sticks nailed crosswise, the blade whittled to a point, a cloth strip wrapped round the grip.
Cobblestone (village street) base with a dropped wooden ball.

Realism pass: the child is playing knight. An old grain sack serves as a cape: it hangs from the
shoulders to mid-thigh, flares and billows behind, has a ragged hem with running stitches, a darned
patch and a crude sewn-on crown; cords from its corners tie in a knot at the breastbone. A cloth
bandage is knotted round the scraped left knee; a stitched patch covers the raised right elbow; the
tunic hem has running stitches. A forked-stick slingshot (leather pouch, cord band) is tucked in the
rope belt and a drawstring marble bag hangs at the right hip. Face: freckles, smile dimples, upper
lids. Toy sword: extra nail heads and a whittled notch. Base: a spinning top on its side, three
marbles and a dandelion (leaf rosette, seed head) between the cobbles. On FDM the freckles, dimples,
lids, elbow-patch stitching, darning and leaf teeth (all below the 1.0 mm minimum) are left out.

Conventions: millimetres, Z up, the child faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere
from detailed.biped import rope_ops
from detailed.canine import FlatCone, _basis, _n
from detailed.folk import Dress, Torus, bare_foot_ops, cloth_noise, hair_clumps, tube_ops
from detailed.human import (Diff, Inter, Plane, add_strap, arm_ops, fist_ops, head_ops, leg_ops, solve_pose,
                            surface_ring, torso_ops)

META = {"name": "Village Child", "diam": 25.0, "size": "S", "height": 20.0, "color": (152, 138, 118)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "child", "weapons": [],
        "gear": ["toy sword", "rope belt", "ball", "sack cape", "slingshot", "marble bag", "spinning top"],
        "armor": "none", "features": ["tunic", "barefoot", "cape", "bandage", "freckles"],
        "pose": "waving"}
INFO = {}
CROWN = 19.3


def pose(H):
    s = 0.62
    g = H - 0.15
    za = g + 1.0 * s
    p = {"scale": s, "head_scale": 1.56, "pelvis": (0.0, 0.2, 0.0), "pelvis_rot": (0, -5, 8),
         "chest_rot": (-6, 6, -6), "head_rot": (-10, -12, -8),
         "ankle": {1: (1.75, -0.9, za), -1: (-0.85, 0.5, za)},
         "toe": {1: (0.45, -1.0, 0), -1: (-0.2, -1.0, 0)},
         "knee_pole": {1: (0.3, -1.0, 0.0), -1: (-0.1, -1.0, 0.0)},
         "hand": {1: (3.0, -1.9, H + 6.6), -1: (-4.0, -0.9, H + 17.6)},
         "elbow_pole": {1: (1.0, 0.3, -0.5), -1: (-1.0, 0.4, -0.3)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.2, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


def face_ops(J, P):
    """Child's face: full cheeks, a small snub nose, big eyes with irises, an open smile."""
    s, R = J["hs"], J["Rh"]
    ops, det = [], []
    for sx in (-1, 1):
        ops.append(("add", Sphere(P((sx * 1.0, -1.7, -1.0)), 0.7 * s), 0.5))  # cheeks
        det.append(("add", Sphere(P((sx * 0.62, -2.08, -0.06)), 0.3 * s), 0.05))  # bigger eyeballs
        det.append(("sub", Sphere(P((sx * 0.62, -2.37, -0.1)), 0.12 * s), 0.03))  # iris / pupil
        det.append(("add", Cone(P((sx * 0.35, -2.22, 0.42)), P((sx * 0.9, -2.1, 0.47)), 0.09 * s), 0.05))  # raised brows
    ops.append(("add", Sphere(P((0, -2.42, -0.68)), 0.34 * s), 0.2))  # snub nose tip
    # open smile: a crescent hollow with the upper lip line
    pts = [P((x, -2.12 + 0.15 * x * x, -1.48 + 0.3 * x * x)) for x in np.linspace(-0.55, 0.55, 7)]
    for a, b in zip(pts[:-1], pts[1:]):
        det.append(("sub", Cone(a, b, 0.15 * s), 0.05))
    det.append(("sub", Ellipsoid(P((0, -2.15, -1.6)), np.array([0.38, 0.25, 0.16]) * s, R), 0.05))
    for sx in (-1, 1):
        if not config.FDM:
            # smile dimples and upper lids over the big eyes (below the FDM minimum feature)
            det.append(("sub", Sphere(P((sx * 0.68, -2.05, -1.38)), 0.1 * s), 0.04))
            det.append(("add", Ellipsoid(P((sx * 0.62, -2.12, 0.16)), np.array([0.32, 0.14, 0.09]) * s, R), 0.04))
    return ops, det


def waving_hand(c, fwd, palm, s=1.0):
    """Open, waving hand sized for a child figure: palm, four fingers spread in a fan (each at least
    0.72 mm thick so they stay distinct and printable), thumb out to the side."""
    f = _n(fwd)
    pn = _n(np.asarray(palm, float) - f * (np.asarray(palm, float) @ f))
    sd = np.cross(pn, f)
    c = np.asarray(c, float)
    ops = [("add", Ellipsoid(c, np.array([0.95, 0.5, 0.85]) * s, np.stack([sd, pn, f], 1)), 0.2 * s)]
    rr = max(config.fdm_pick(0.36, 0.53), 0.25 * s)
    for i in range(4):
        x = (-0.62 + 0.41 * i) * s
        a = c + sd * x + f * 0.6 * s
        dirv = _n(f + sd * (-0.45 + 0.3 * i))
        ops.append(("add", Cone(a, a + dirv * 1.05 * s - pn * 0.1 * s, rr, rr * 0.95), config.fdm_pick(0.12 * s, 0.4)))
    ops.append(("add", Cone(c - sd * 0.7 * s, c - sd * 1.35 * s + f * 0.5 * s - pn * 0.1 * s, rr, rr * 0.95), config.fdm_pick(0.14 * s, 0.4)))
    return ops


def toy_sword(c, axis, flat, s=1.0):
    """Toy sword: a whittled stick blade with a point, a cross stick nailed on as the guard, a cloth
    wrap on the grip. c: grip centre; blade along +axis. Returns ops."""
    ax = _n(axis)
    nn = _n(np.asarray(flat, float) - ax * (np.asarray(flat, float) @ ax))
    wd = np.cross(nn, ax)
    c = np.asarray(c, float)
    t = config.fdm_min(0.62, 1.05)
    w = config.fdm_min(0.62, 1.05)
    M = np.stack([wd, nn, ax], 1)
    g0 = c + ax * 1.05 * s
    L = 7.4 * s
    ops = [("add", Box(c + ax * (L / 2 - 0.9 * s), np.array([w * 0.55, t * 0.6, L / 2 + 0.15]), 0.18, M), 0.0),  # stick
           ("add", Cone(g0 + ax * (L - 2.3 * s), g0 + ax * (L - 1.0 * s), w * 0.55, 0.2), 0.08)]  # point
    # guard: a cross stick nailed on, with a nail head
    ops.append(("add", Box(g0, np.array([1.55 * s, t * 0.55, 0.36 * s]), 0.16, M), 0.06))
    ops.append(("add", Sphere(g0 + nn * t * 0.62, config.r_feature(0.2)), 0.03))
    for sg in (-1, 1):  # two more nails, near the ends of the cross stick
        ops.append(("add", Sphere(g0 + nn * t * 0.6 + wd * sg * 1.05 * s, config.r_feature(0.16)), 0.03))
    # a whittled notch on one edge of the blade, half way up
    ops.append(("sub", Sphere(g0 + ax * L * 0.42 + wd * w * 0.62, 0.22), 0.04))
    # knife facets along the blade and the grain
    for sg in (-1, 1):
        for z in np.linspace(0.6, L - 3.0, 4):
            p0 = g0 + ax * z * s * 0.9 + nn * sg * t * 0.68
            ops.append(("sub", Box(p0 + wd * 0.1, np.array([w * 0.35, 0.06, 0.5]), 0.04, M), 0.03))
    # cloth wrap on the grip
    for i in range(4):
        ops.append(("add", Torus(c + ax * (-0.65 + 0.4 * i) * s, _n(ax + wd * 0.25), w * 0.62, config.r_feature(0.17)), 0.04))
    return ops


def build(seed=47):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.072, 0.075))
    p, g = pose(H)
    J = solve_pose(p)
    s, hs = J["s"], J["hs"]
    rng = np.random.default_rng(seed)
    ops, det = [], []
    ops += torso_ops(J, belly=0.3)
    Rc, Rp = J["Rc"], J["Rp"]
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.32)
        ops += leg_ops(J, sx, trouser=0.86)
        b, d = bare_foot_ops(J[("ankle", sx)], J[("toe", sx)], g + 0.05, s=s * 1.05)
        ops += b
        det += d
    hb, hd, P = head_ops(J, hair=None, jaw=0.92)
    ops += hb
    det += hd
    fo, fd = face_ops(J, P)
    hair = hair_clumps(P, hs, rng, n=85, whorl=(0.5, 0.9, 2.1), length=(0.95, 1.6), r0=0.38, lift=0.16,
                      fringe=not config.FDM)
    # ---- tunic skirt: loose, knee length, ragged hem
    pel = J["pelvis"]
    wz = pel[2] + 1.6 * s
    tunic = Dress((pel[0], pel[1], 0), 3.35 * s, 2.65 * s, wz, pel[2] - 3.9 * s, flare=0.3, folds=(0.14, 9),
                  hem_amp=0.2, bead=config.fdm_pick(0.3, 0.5), ragged=0.15, seed=seed)
    cape = cape_prim(J, seed)
    # ---- waving right hand, toy sword in the left
    rh = J[("hand", -1)]
    wave = waving_hand(rh + np.array([-0.05, 0, 0.3]), _n((-0.3, -0.05, 1.0)), (0.0, -1.0, 0.1), s=s * 1.15)
    lh = J[("hand", 1)]
    tip = np.array([lh[0] + 1.6, lh[1] - 3.2, g + 0.35])
    s_ax = _n(tip - lh)
    fb_l, fd_l = fist_ops(lh, -s_ax, (0.9, 0.2, 0.3), s=s * 1.1, rh=0.38)
    sword = toy_sword(lh, s_ax, (1.0, 0.0, 0.25), s=1.0)
    # ---- dropped wooden ball on the street
    ball = [("add", Sphere(np.array([-5.4, -5.0, H + 0.95]), 1.15), 0.2)]
    props = base_props(H)
    allops = ops + det + fo + fd + hair + wave + fb_l + sword + ball + props + [("add", tunic, 0), ("add", cape, 0)]
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.0, np.max(his, 0) + 1.0
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.0)
        f.apply(q, op, k)
    f.apply(tunic, "add", 0.35)
    cloth_noise(f, J, seed, amp=0.04, cell=1.0, keep_clear=[(J["head"], 2.9 * hs), (rh, 1.2), (lh, 1.0)]
                + [(J[("ankle", sx)], 1.6) for sx in (-1, 1)] + [(J[("knee", sx)], 1.4) for sx in (-1, 1)])
    for op, q, k in fo + det + fd:
        f.apply(q, op, k)
    for op, q, k in hair:
        f.apply(q, op, k)
    tunic_details(f, J, seed)
    tunic_extras(f, J, seed)
    freckles(f, J, P)
    f.apply(cape, "add", 0.12)
    play_details(f, J, seed)
    for op, q, k in wave + fb_l + fd_l + sword + ball + props:
        f.apply(q, op, k)
    # wood grain on the ball
    for a in (0.0, 1.0, 2.1):
        c0 = np.array([-5.4, -5.0, H + 0.95])
        f.apply(Torus(c0, (math.cos(a), math.sin(a), 0.4), 1.15, 0.06), "sub", 0.03)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    top = f.surface_point(J["head"], (0, 0, 1))
    INFO["top"] = float(top[2] - H) if top is not None else None
    base, _ = textured_base(D, "cobblestone", seed=seed)
    return base + m_body


def tunic_details(f, J, seed):
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    rf = config.r_feature
    # twisted rope belt, knot on the left hip with two hanging ends
    wc = J["pelvis"] + Rp @ (np.array([0, 0, 1.55]) * s)
    ring = surface_ring(f, wc, Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.3, n=36, out=0.12)
    if ring:
        pts = ring + ring[:1]
        for op, q, k in rope_ops(pts, config.fdm_pick(0.42, 0.66), twist=3.0):
            f.apply(q, op, k)
        hip = max(ring, key=lambda q: q @ (Rp @ np.array([1.0, -0.6, 0])))
        out = _n(hip - wc)
        f.add(Sphere(hip + out * 0.2, 0.55), k=0.1)  # knot
        for j, dx in enumerate((-0.3, 0.35)):
            a = hip + out * 0.3 + Rp @ np.array([0, dx, 0])
            b = a + out * 0.35 + np.array([0, 0, -2.0 - 0.5 * j]) + Rp @ np.array([0, dx * 0.6, 0])
            for op, q, k in rope_ops([a, (a + b) / 2 + out * 0.15, b], config.fdm_pick(0.4, 0.66), twist=3.0):
                f.apply(q, op, k)
            f.add(Sphere(b, rf(0.36)), k=0.05)  # frayed end
            for t in range(4):
                ang = t * math.pi / 2
                f.add(Cone(b, b + np.array([0.25 * math.cos(ang), 0.25 * math.sin(ang), -0.55]), rf(0.15)), k=0.04)
    # drawstring neckline: a rolled collar with a small slit and two tie ends
    collar = surface_ring(f, J["neck"] - up_c * 0.35 * s, up_c, fwd_c, 0.3, n=28, out=0.0, t_max=4.0)
    for a_, b_ in zip(collar, collar[1:] + collar[:1]):
        f.add(Cone(a_, b_, rf(0.26)), k=0.12)
    if collar:
        front = max(collar, key=lambda q: q @ fwd_c)
        f.sub(Cone(front + fwd_c * 0.1, front + fwd_c * 0.1 - up_c * 1.6, 0.14), k=0.05)
        for sx in (-1, 1):
            f.add(Cone(front + fwd_c * 0.25, front + fwd_c * 0.35 - up_c * 1.4 + Rc @ np.array([sx * 0.35, 0, 0]), rf(0.15)), k=0.04)
    # a square patch sewn on the tunic front, with stitches
    q = f.surface_point(J["chest"] + Rc @ (np.array([0.9, 0, -2.4]) * s), fwd_c, t_max=6.0)
    if q is not None:
        M = _basis(fwd_c, up_c)[:, [0, 2, 1]]
        f.add(Box(q + fwd_c * 0.02, np.array([0.7, config.fdm_min(0.3, 0.5), 0.65]), 0.12, _basis(fwd_c, up_c)[:, [0, 2, 1]]), k=0.05)
        for u in np.linspace(-0.55, 0.55, 5):
            for v in (-0.55, 0.55):
                f.sub(Sphere(q + fwd_c * 0.18 + M[:, 0] * u + M[:, 1] * v, 0.08), k=0.02)
    # wide sleeves: rolled-back cuffs, folds at the elbows
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        f.add(Torus(wr - ax * 0.55, ax, 0.98 * s * 1.05, rf(0.34)), k=0.12)
        f.sub(Torus(wr - ax * 0.12, ax, 0.6, 0.22), k=0.08)  # sleeve opening round the wrist
        sd = _n(np.cross(ax, (0, 0, 1)) + 1e-6)
        for i in range(2):
            c0 = el + ax * (0.25 + 0.3 * i)
            f.sub(Torus(c0, _n(ax + sd * 0.5), 0.86 * s * 1.32 + 0.04, 0.06), k=0.04)


CAPE = {"c": (-0.1, 0.62), "rx": 2.05, "ry": 1.38, "top": 18.1, "bot": 8.9}


def cape_prim(J, seed):
    """Grain-sack cape: a shell hung round the shoulders (closed over them, open at the front),
    flaring and billowing out behind, with tubular folds and a ragged, rolled hem."""
    c = (CAPE["c"][0], CAPE["c"][1], 0)
    t = config.fdm_pick(1.05, 1.45)
    kw = dict(flare=0.27, folds=(0.12, 9), hem_amp=0.25, ragged=0.22, seed=seed + 3, back_bulge=0.9)
    outer = Dress(c, CAPE["rx"], CAPE["ry"], CAPE["top"], CAPE["bot"], bead=config.fdm_pick(0.26, 0.5), **kw)
    inner = Dress(c, CAPE["rx"] - t, CAPE["ry"] - t, CAPE["top"] - t, CAPE["bot"] - 1.5, bead=0.0, **kw)
    shell = Diff(outer, inner, 0.08)
    shell = Inter(shell, Plane((0, 0.95, 0), (0, -1.0, 0)), 0.15)  # open in front of the shoulders
    cx, cy, top = CAPE["c"][0], CAPE["c"][1], CAPE["top"]

    def slope(X, Y, Z):  # the top falls away from the neck over the shoulders instead of a flat shelf
        r = np.sqrt((X - cx) ** 2 + (1.3 * (Y - cy)) ** 2)
        return 0.92 * (Z - (top + 0.5 - 0.45 * r))

    lo, hi = shell.bbox()
    return Inter(shell, Func(slope, lo, hi), 0.2)


def _cape_dir(th):
    return np.array([math.sin(th), -math.cos(th), 0.0])


def tunic_extras(f, J, seed):
    """Running stitches above the tunic hem (front half)."""
    pel = J["pelvis"]
    s = J["s"]
    zb = pel[2] - 3.9 * s
    for th in np.linspace(-1.75, 1.75, 30):
        q = f.surface_point((pel[0], pel[1], zb + 0.62), _cape_dir(th), t_max=5.0)
        if q is not None:
            f.sub(Cone(q - np.array([0, 0, 0.0]) + _cape_dir(th + 0.5 * math.pi) * 0.09,
                       q - _cape_dir(th + 0.5 * math.pi) * 0.09, 0.055), k=0.02)


def freckles(f, J, P):
    """Freckles over the nose and cheeks: shallow dents on the face surface (resin only)."""
    if config.FDM:
        return
    rng = np.random.default_rng(470)
    hs = J["hs"]
    for i in range(18):
        sx = -1 if i % 2 else 1
        x, z = sx * rng.uniform(0.2, 1.3), rng.uniform(-1.0, -0.35)
        tgt = P((x, -2.6, z))
        q = f.surface_point(J["head"], tgt - J["head"], t_max=float(np.linalg.norm(tgt - J["head"])) + 0.6)
        # only on the skin itself: solid behind the point (not on a hair strand over the face)
        if q is not None and f.sample((q - _n(tgt - J["head"]) * 0.45)[None])[0] < -0.25:
            f.sub(Sphere(q, 0.075 * hs), k=0.02)


def _onto(f, origin, pt, out=0.2):
    """Project pt onto the surface along the ray from origin; push it out by `out`."""
    d = np.asarray(pt, float) - origin
    L = float(np.linalg.norm(d))
    q = f.surface_point(origin, d, t_max=L + 0.8)
    return None if q is None else q + d / L * out


def play_details(f, J, seed):
    s = J["s"]
    Rp = J["Rp"]
    rf = config.r_feature
    up = np.array([0, 0, 1.0])
    cx, cy = CAPE["c"]
    # ---- cape: gathered collar rolled round the back of the neck
    pts = []
    for a in np.linspace(-1.45, 1.45, 15):
        x_, y_ = math.sin(a) * (CAPE["rx"] + 0.05), math.cos(a) * (CAPE["ry"] + 0.05)
        pts.append(np.array([cx + x_, cy + y_, CAPE["top"] + 0.15 - 0.45 * math.hypot(x_, 1.3 * y_)]))
    for op, q, k in tube_ops(pts, rf(0.3), k=0.1):
        f.apply(q, op, k)
    for a in np.linspace(-1.3, 1.3, 9):  # gathers below the collar
        x_, y_ = math.sin(a) * (CAPE["rx"] + 0.25), math.cos(a) * (CAPE["ry"] + 0.25)
        p0 = np.array([cx + x_, cy + y_, CAPE["top"] - 0.2 - 0.45 * math.hypot(x_, 1.3 * y_)])
        f.sub(Cone(p0, p0 + np.array([math.sin(a) * 0.3, math.cos(a) * 0.3, -1.1]), 0.09, 0.04), k=0.04)
    # ---- cape: running stitches above the hem, a darned patch, a sewn-on crown
    for th in np.linspace(math.pi - 1.85, math.pi + 1.85, 34):
        d = _cape_dir(th)
        z = CAPE["bot"] + 0.85
        q = f.surface_point((cx, cy, z), d, t_max=7.0)
        if q is not None and q[1] > 1.15:
            tg = _cape_dir(th + 0.5 * math.pi)
            f.sub(Cone(q + tg * 0.1, q - tg * 0.1, 0.06), k=0.02)
    q = f.surface_point((cx, cy, 14.4), (0, 1.0, 0), t_max=7.0)
    if q is not None:
        n_ = _n(f.surface_point((cx, cy, 14.4), (0.05, 1.0, 0), t_max=7.0) - q + 1e-9) if False else np.array([0, 1.0, 0])
        M = np.stack([np.array([1.0, 0, 0]), n_, up], 1)
        tr = config.fdm_pick(0.28, 0.6)
        f.add(Box(q + n_ * 0.02, np.array([0.8, tr, 0.24]), 0.08, M), k=0.04)  # crown band
        for i, x in enumerate((-0.62, 0.0, 0.62)):  # three rounded points, sewn flat on the cloth
            b0 = q - n_ * 0.12 + np.array([x, 0, 0.15])
            f.add(Cone(b0, b0 + up * (0.62 if i == 1 else 0.45), config.fdm_pick(0.34, 0.55), config.fdm_pick(0.3, 0.5)), k=0.06)
        for x in np.linspace(-0.7, 0.7, 6):  # stitches along the band
            f.sub(Sphere(q + n_ * (tr + 0.02) + np.array([x, 0, -0.12]), 0.06), k=0.02)
    th = math.pi - 0.75  # darned patch, lower on the cape's left
    q = f.surface_point((cx, cy, 11.0), _cape_dir(th), t_max=7.0)
    if q is not None:
        n_ = _cape_dir(th)
        M = np.stack([_cape_dir(th + 0.5 * math.pi), n_, up], 1)
        f.add(Box(q, np.array([0.6, config.fdm_min(0.22, 0.5), 0.55]), 0.12, M), k=0.04)
        for u in (np.linspace(-0.45, 0.45, 4) if not config.FDM else []):  # cross-hatched darning
            f.sub(Cone(q + n_ * 0.2 + M[:, 0] * u + up * 0.45, q + n_ * 0.2 + M[:, 0] * u - up * 0.45, 0.045), k=0.02)
            f.sub(Cone(q + n_ * 0.2 + up * u - M[:, 0] * 0.5, q + n_ * 0.2 + up * u + M[:, 0] * 0.5, 0.045), k=0.02)
    # ---- cords from the cape's corners, knotted at the breastbone
    ch = J["chest"]
    k0 = f.surface_point(ch + np.array([0, 0, 0.75]), (0, -1.0, 0), t_max=5.0)
    if k0 is not None:
        knot = k0 + np.array([0, -0.22, 0])
        rr = config.fdm_pick(0.3, 0.5)
        for sx in (-1, 1):
            c0 = np.array([sx * 2.0, 0.95, CAPE["top"] - 0.35])
            pts = []
            for t in np.linspace(0, 1, 9):
                b = (1 - t) ** 2 * c0 + 2 * (1 - t) * t * np.array([sx * 1.9, -1.2, 17.6]) + t * t * knot
                q = _onto(f, ch, b, out=0.18) if 0 < t < 1 else b
                if q is not None:
                    pts.append(q)
            for op, q, k in rope_ops(pts, rr, twist=3.0):
                f.apply(q, op, k)
        f.add(Sphere(knot, 0.42), k=0.08)
        for j, sx in enumerate((-1, 1)):  # two tie ends with frayed tips
            e = knot + np.array([sx * 0.35, -0.18, -1.15 - 0.3 * j])
            f.add(Cone(knot, e, rf(0.2)), k=0.04)
            for a in range(3):
                ang = 2 * math.pi * a / 3
                f.add(Cone(e, e + np.array([0.18 * math.cos(ang), 0.18 * math.sin(ang) - 0.05, -0.4]), rf(0.12)), k=0.03)
    # ---- bandage knotted round the scraped left knee
    kn, hp, an = J[("knee", 1)], J[("hip", 1)], J[("ankle", 1)]
    shin = _n(an - kn)
    thigh = _n(hp - kn)
    side = _n(np.cross(shin, (0, 1.0, 0)))
    for i, (c_, ax_, tl) in enumerate(((kn + shin * 0.3, shin, 0.35), (kn + thigh * 0.15, _n(thigh - shin), -0.4))):
        axt = _n(ax_ + side * tl)
        f.add(Torus(c_, axt, 0.5, rf(0.16)), k=0.06)
    ko = f.surface_point(kn, side, t_max=3.0)
    if ko is not None:
        f.add(Sphere(ko + side * 0.12, 0.33), k=0.05)
        for j, dz in enumerate((-0.25, 0.2)):
            f.add(Cone(ko + side * 0.2, ko + side * 0.55 + shin * (0.75 + 0.25 * j) + np.array([0, -0.1 * j, dz * 0.3]), rf(0.15)), k=0.03)
    # ---- patch on the raised right elbow
    el, sh_, wr = J[("elbow", -1)], J[("sh", -1)], J[("wrist", -1)]
    out = _n(el - (sh_ + wr) / 2)
    q = f.surface_point(el, out, t_max=3.0)
    if q is not None and not config.FDM:  # stitched outline below the FDM minimum feature
        M = _basis(out, wr - el)  # columns: across, along the forearm, normal
        corners = [q + M[:, 0] * u + M[:, 1] * v for u, v in ((-0.5, -0.55), (0.5, -0.55), (0.5, 0.55), (-0.5, 0.55))]
        for c0, c1 in zip(corners, corners[1:] + corners[:1]):
            f.sub(Cone(c0, c1, 0.06), k=0.02)  # the patch's edge
        for u in np.linspace(-0.36, 0.36, 4):
            for v in (-0.4, 0.4):
                f.sub(Sphere(q + M[:, 0] * u + M[:, 1] * v, 0.06), k=0.02)
                f.sub(Sphere(q + M[:, 1] * u + M[:, 0] * v * 0.85, 0.06), k=0.02)
    # ---- slingshot tucked behind the rope belt, front right
    wc = J["pelvis"] + Rp @ (np.array([0, 0, 1.55]) * s)
    d = _n(Rp @ np.array([-0.55, -0.83, 0]))
    q = f.surface_point(wc, d, t_max=6.0)
    if q is not None:
        rh_ = config.r_haft(0.3)
        sd = _n(np.cross(d, up))
        h0, j0 = q + d * 0.3 - up * 1.5, q + d * 0.48 + up * 0.75
        f.add(Cone(h0, j0, rh_, rh_ * 1.05), k=0.05)
        f.add(Sphere(h0, rh_ * 1.05), k=0.04)
        tips = []
        for sg in (-1, 1):
            tp = j0 + _n(sd * sg * 0.55 + up * 0.85 + d * 0.15) * 1.15
            f.add(Cone(j0, tp, rh_, rh_ * 0.9), k=0.06)
            f.add(Sphere(tp, rh_ * 1.05), k=0.03)  # knob where the band is tied
            tips.append(tp)
        pouch = (tips[0] + tips[1]) / 2 + d * 0.55 - up * 0.85
        for tp in tips:
            f.add(Cone(tp + d * 0.1, pouch, rf(0.13)), k=0.03)  # cord band sagging to the pouch
        f.add(Ellipsoid(pouch, np.array([0.45, 0.34, 0.36]), _basis(d, up)), k=0.05)
        for z in np.linspace(-1.2, 0.0, 4):  # whittled grip: shallow rings
            f.sub(Torus(q + d * 0.32 + up * (z - 0.1), up, rh_ + 0.03, 0.05), k=0.02)
    # ---- drawstring marble bag at the right hip
    d2 = _n(Rp @ np.array([-1.0, -0.55, 0]))
    q = f.surface_point(wc, d2, t_max=6.0)
    if q is not None:
        neck = q + d2 * 0.6 - up * 0.55
        body = neck - up * 1.0 + d2 * 0.25
        f.add(Ellipsoid(body, np.array([0.8, 0.7, 0.85]), _basis(up, d2)), k=0.12)
        f.add(Cone(neck - up * 0.25, neck + up * 0.28, 0.42, 0.3), k=0.08)  # gathered neck
        f.add(Torus(neck, up, 0.34, rf(0.12)), k=0.03)  # drawstring
        f.add(Cone(neck + d2 * 0.1, q + d2 * 0.12 + up * 0.15, rf(0.14)), k=0.03)  # loop to the belt
        sb = np.cross(up, d2)
        for (a, z) in ((-0.5, -0.1), (0.4, 0.15), (0.0, -0.45)):  # marbles pressing out the cloth
            dd = _n(d2 * math.cos(a) + sb * math.sin(a))
            f.add(Sphere(body + dd * 0.68 + up * z, 0.24), k=0.12)


def base_props(H):
    """Spinning top on its side, three marbles, a weed tuft between the cobbles."""
    ops = []
    c = np.array([6.3, 2.4, H + 0.72])
    ax = _n((0.85, 0.4, -0.28))
    M = _basis(ax, (0, 0, 1.0))
    ops.append(("add", Ellipsoid(c, np.array([0.95, 0.95, 0.5]), M), 0.1))  # the top's body
    ops.append(("add", Cone(c, c + ax * 1.35, 0.85, 0.22), 0.12))  # cone to the point
    ops.append(("add", Cone(c - ax * 0.3, c - ax * 1.25, config.r_haft(0.3)), 0.06))  # spindle
    ops.append(("add", Sphere(c - ax * 1.3, config.r_haft(0.33)), 0.04))
    for z in (-0.15, 0.2, 0.55):
        ops.append(("sub", Torus(c + ax * z, ax, 0.9 - 0.45 * max(z, 0), 0.055), 0.02))  # turned rings
    for (x, y) in ((3.1, -7.7), (4.05, -8.15), (-3.7, -6.9)):
        ops.append(("add", Sphere(np.array([x, y, H + 0.32]), config.fdm_pick(0.48, 0.62)), 0.06))
    root = np.array([-7.6, 3.6, H + 0.05])
    for i in range(7):  # dandelion growing between the cobbles: a rosette of toothed leaves on the ground
        a = 2 * math.pi * i / 7 + 0.3
        o = np.array([math.cos(a), math.sin(a), 0.0])
        c = root + o * 1.0 + np.array([0, 0, 0.12])
        ops.append(("add", Ellipsoid(c, np.array([1.05, 0.42, config.fdm_pick(0.34, 0.6)]), _basis((0, 0, 1.0), np.cross((0, 0, 1.0), o))), 0.12))
        for t in ((-0.45, 0.1, 0.6) if not config.FDM else ()):  # teeth notched along each leaf's edges
            for sg in (-1, 1):
                ops.append(("sub", Sphere(c + o * t + np.cross((0, 0, 1.0), o) * sg * 0.52, 0.16), 0.03))
    tipd = root + np.array([0.5, -0.2, 3.1])
    ops += tube_ops([root, root + np.array([0.15, 0, 1.6]), tipd], config.r_haft(0.3), k=0.06)  # stalk
    ops.append(("add", Sphere(tipd + np.array([0.05, 0, 0.45]), 0.75), 0.15))  # seed head clock
    rng = np.random.default_rng(5)
    for _ in range(26):
        v = _n(rng.normal(size=3))
        ops.append(("sub", Sphere(tipd + np.array([0.05, 0, 0.45]) + v * 0.82, 0.14), 0.03))
    return ops


def measure_height(m):
    """Crown of the skull above the base top (the hair rises about 0.6 mm above it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/child.py",
#  "items": [
#   {"id": "detail:child", "name": "Village Child", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/child.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["bandage", "barefoot", "cape", "freckles", "tunic"],
#     "gear": ["ball", "marble bag", "rope belt", "sack cape", "slingshot", "spinning top", "toy sword"],
#     "pose": ["waving"],
#     "race": ["human"],
#     "role": ["child"]}}
#  ]}
# ///

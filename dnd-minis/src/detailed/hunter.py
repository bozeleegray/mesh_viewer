"""Hunter (#49), Medium, 25 mm base: a village hunter stalking forward, left foot leading, a strung
shortbow held low in the left hand with an arrow nocked and the right hand at the string.

Deep hood with the face visible inside it (brow, eyes, short beard); a fur mantle over the shoulders
with directional fur clumps, a ragged hem and an antler-tine toggle at the throat. Leather jerkin with
laced front, stitched side seams and a split skirt; belt with a buckle and a knife in a sheath; laced
archer's bracer on the bow arm; trousers and turned-down boots. Back quiver (mouth over the right
shoulder) with crude arrows, on a strap crossing the chest. A brace of two rabbits hangs by their hind
feet from the right hip. Earth (forest floor) base with a fern.

Realism pass: a weathered face (open eyes under a heavy brow, crow's feet, nasolabial folds) with a
scar through the left eyebrow and a combed, grooved beard; a pheasant tail feather tucked into the
left side of the hood. Shins cross-gartered over the trousers above the boots, three horn toggles on
each boot shaft, a sewn leather patch on the forward knee, a cut-leather fringe round the hem of the
split skirt, a centre-back seam and yoke stitching on the jerkin. On the belt: an ox-horn hunting
horn with brass bands, mouthpiece and carrying cord (left rear), a fox tail hanging at the back, and
a flap pouch with a toggle (right rear). Base: a line of cloven deer slots pressed into the earth, a
fallen forked twig and a mossy stone.

Conventions: millimetres, Z up, the hunter faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere
from detailed.bandit_dagger import hood_ops
from detailed.canine import FlatCone, _basis, _n
from detailed.folk import (Torus, arrow_ops, bow_ops, cloth_noise, fur_region_pass, quiver_ops, rabbit_ops,
                           tube_ops)
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.human import (Inter, Plane, Skirt, Union, add_ring, add_strap, arm_ops, boot_ops, fist_ops, head_ops,
                            leg_ops, sleeve_folds, solve_pose, surface_ring, torso_ops)

META = {"name": "Hunter", "diam": 25.0, "size": "M", "height": 31.0, "color": (146, 132, 108)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "hunter",
        "weapons": ["shortbow", "knife"], "gear": ["quiver", "arrows", "rabbits", "bracer", "hunting horn", "pouch", "fox tail"],
        "armor": "leather", "features": ["hood", "beard", "fur", "boots", "feather", "scar", "fringe"], "pose": "stalking"}
INFO = {}
CROWN = 30.7


def pose(H):
    s = 1.16
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "pelvis": (0.0, 0.6, 0.0), "pelvis_rot": (6, 0, -12), "chest_rot": (8, 0, 20),
         "head_rot": (-6, 0, -12),
         "ankle": {1: (2.9, -4.6, za), -1: (-2.6, 4.4, za + 0.15)},
         "toe": {1: (0.2, -1.0, 0), -1: (-0.35, -0.95, 0)},
         "knee_pole": {1: (0.2, -1.0, 0.0), -1: (-0.15, -1.0, 0.0)},
         "hand": {1: (5.0, -6.4, H + 13.6), -1: (1.0, -4.2, H + 14.0)},
         "elbow_pole": {1: (1.0, 0.2, -0.4), -1: (-1.0, 0.6, -0.4)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.6, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


def mantle_ops(J):
    """Fur mantle over the shoulders: a thick, rounded cape-collar open in a V at the front."""
    s, Rc = J["s"], J["Rc"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    E = lambda q, r: Ellipsoid(Pc(q), np.asarray(r, float) * s, Rc)
    up = Rc @ np.array([0, 0, 1.0])
    fwd = Rc @ np.array([0, -1.0, 0])
    outer = Union([E((0, 0.15, 1.6), (5.6, 3.55, 2.55)),
                   E((0, 1.4, 0.2), (4.6, 2.7, 2.7))], k=0.8 * s)
    # hem: lower at the back than the front
    hem_n = -_n(up + fwd * 0.28)
    m = Inter(outer, Plane(Pc((0, 0, 0.15)), hem_n), 0.15 * s)
    # V opening at the front
    v = Union([Cone(Pc((0, -3.5, -1.5)), Pc((0, -2.6, 2.1)), 0.4 * s, 1.0 * s)], k=0)
    from detailed.human import Diff
    return [("add", Diff(m, v, 0.25 * s), 0.35)]


def build(seed=49):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.103, 0.106))
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    rng = np.random.default_rng(seed)
    ops, det = [], []
    ops += torso_ops(J)
    for sx in (-1, 1):
        ops += arm_ops(J, sx)
        ops += leg_ops(J, sx)
        b, d = boot_ops(J, sx, ground=g)
        ops += b
        det += d
    hb, hd, P = natural_head_ops(J, hair=None, ears=False, age=0.8)
    ops += hb
    det += hd
    # short beard and moustache on the face inside the hood
    Rh, hs = J["Rh"], J["hs"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
    beard = [("add", E((0, -1.55, -1.6), (1.45, 0.75, 0.95)), 0.35), ("add", E((0, -1.95, -2.15), (0.75, 0.45, 0.55)), 0.3)]
    for sx in (-1, 1):
        beard.append(("add", Cone(P((sx * 0.1, -2.42, -1.18)), P((sx * 0.72, -2.2, -1.55)), 0.2 * hs, config.r_feature(0.15 * hs)), 0.08))
    # weathering: a scar through the left eyebrow, combed grooves through the beard
    det.append(("sub", Cone(P((0.38, -2.2, 0.75)), P((0.9, -2.05, -0.35)), 0.07 * hs), 0.03))
    for i, x in enumerate(np.linspace(-1.0, 1.0, 9)):
        beard.append(("sub", Cone(P((x, -2.0 - 0.25 * (1 - abs(x)), -1.35)), P((x * 0.85, -2.05 - 0.2 * (1 - abs(x)), -1.95)), 0.045 * hs), 0.02))
    hood, hood_det = hood_ops(J)
    feather = feather_ops(J, P)
    mantle = mantle_ops(J)
    pel = J["pelvis"]
    skirt = Skirt((pel[0], pel[1] - 0.15, 0), 3.15 * s, 2.35 * s, pel[2] + 0.9, pel[2] - 3.1 * s, config.fdm_pick(0.85, 1.1),
                  flare=0.17, open0=0.06, open1=0.2, folds=(0.14, 12), hem_amp=0.12, vent=0.14, yaw=-10)
    # ---- bow (left hand), arrow nocked, right hand on the string
    lh = J[("hand", 1)]
    b_up = _n((0.22, 0.55, 1.0))  # top limb canted back toward the shoulder: arrow points forward and down
    b_back = _n((-0.3, 1.0, -0.45))
    G = lh
    rh = J[("hand", -1)]
    bow, (t_top, t_bot, smid) = bow_ops(G, b_up, b_back, 15.0, s=1.2, string_to=None)
    smid = G + b_back * 3.0 + b_up * 0.7
    bow = bow[:-2]
    rs = config.fdm_pick(0.34, 0.54)
    bow += [("add", Cone(t_top, smid, rs), 0.04), ("add", Cone(t_bot, smid, rs), 0.04)]
    rest = G + b_up * 1.35 - b_back * 0.1 + np.cross(b_up, b_back) * 0.0
    ad = _n(rest - smid)
    arrow = arrow_ops(smid - ad * 0.1, ad, float(np.linalg.norm(rest - smid)) + 3.4, s=1.0, crude=False, seed=seed)
    fb_l, fd_l = fist_ops(G, b_up, -b_back + np.array([0.6, 0, 0]), s=s * 0.95, rh=0.62)
    # draw hand: fingers hooked on the string at the nock
    rh = smid + b_back * 0.75 - b_up * 0.05
    fb_r, fd_r = fist_ops(rh, b_up, b_back - np.array([0.4, 0, 0]), s=s * 0.9, rh=0.3)
    p_hand = dict(p)
    p_hand["hand"] = {1: tuple(J[("hand", 1)]), -1: tuple(rh + b_back * 0.3)}
    J2 = solve_pose(p_hand)
    for k_ in (("elbow", -1), ("wrist", -1), ("hand", -1)):
        J[k_] = J2[k_]
    ops = [o for o in ops]  # arms were built from J before: rebuild the right arm
    ops = torso_ops(J)
    for sx in (-1, 1):
        ops += arm_ops(J, sx)
        ops += leg_ops(J, sx)
        b, _d = boot_ops(J, sx, ground=g)
        ops += b
    ops += hb
    # ---- quiver on the back, mouth over the right shoulder
    Rc = J["Rc"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    q_top, q_bot = Pc((-2.0, 3.1, 3.2)), Pc((1.6, 2.6, -3.4))
    quiver = quiver_ops(q_bot, q_top, r=1.05, n_arrows=6, seed=seed)
    # ---- rabbits on the right hip
    Rp = J["Rp"]
    out = _n(Rp @ np.array([-1.0, -0.1, 0]))
    tie = pel + Rp @ (np.array([0, 0, 1.25]) * s) + out * 4.05 * s
    rabbits = []
    for i, (dy, sd) in enumerate(((-0.6, 0.1), (0.75, -0.1))):
        t = tie + Rp @ np.array([0, dy, 0]) * s
        down = _n(np.array([0, 0, -1.0]) + out * 0.34 + Rp @ np.array([0, sd, 0]))
        rabbits += rabbit_ops(t, down, out, s=0.8, seed=seed + i)
    rabbits.append(("add", Torus(tie + out * 0.1, Rp @ np.array([0, 1.0, 0.0]), 0.5, config.r_feature(0.22)), 0.06))  # cord loop
    rabbits.append(("add", Cone(tie - out * 1.4, tie + out * 0.3, config.r_haft(0.3)), 0.08))  # cord to the belt
    # ---- fern on the base
    fern = []
    froot = np.array([-6.2, -3.8, H - 0.1])
    for i, ang in enumerate((-30, 10, 45, 80)):
        a = math.radians(ang + 200)
        d0 = np.array([math.cos(a), math.sin(a), 0.0])
        pts = [froot + d0 * L + np.array([0, 0, 1.6 * math.sin(math.pi * L / 5.2)]) for L in np.linspace(0, 4.6 - 0.4 * i, 8)]
        fern += tube_ops(pts, config.r_haft(0.3), k=0.06)
        for j, q in enumerate(pts[1:-1]):
            sd = np.cross(d0, (0, 0, 1))
            for sg in (-1, 1):
                L = 0.9 * (1 - j / 7)
                fern.append(("add", FlatCone(q, q + sd * sg * L + d0 * 0.35 - np.array([0, 0, 0.2]), config.fdm_pick(0.36, 0.55), config.fdm_pick(0.2, 0.46),
                                             config.fdm_pick(0.78, 1.05), side=d0, rr=0.2), 0.06))
    props = base_props(H, seed)
    allops = ops + det + hood + mantle + beard + feather + props + [("add", skirt, 0)] + fb_l + fb_r + bow + arrow + quiver + rabbits + fern
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.2, np.max(his, 0) + 1.2
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    f.apply(skirt, "add", 0.25)
    cloth_noise(f, J, seed, keep_clear=[(J["head"], 2.9 * s)])
    for op, q, k in det + beard:
        f.apply(q, op, k)
    for op, q, k in hood + hood_det:
        f.apply(q, op, k)
    jerkin_details(f, J)
    hunter_extras(f, J, seed)
    for op, q, k in mantle:
        f.apply(q, op, k)
    # fur on the mantle: clumps flowing down and outward from the neck
    up_c = Rc @ np.array([0, 0, 1.0])
    caps = [(Pc((-3.6, 0.6, 1.0)), Pc((3.6, 0.6, 1.0)), 2.4 * s), (Pc((0, 1.6, 0.2)), Pc((0, 1.6, 2.0)), 2.6 * s)]
    fur_region_pass(f, caps, -up_c, seed + 7, cell=0.4, stretch=3.0, amp=0.2,
                    quiet=[(J["head"], J["head"] + up_c * 0.1, 2.4 * s)])
    # toggle at the throat: an antler tine through a loop
    tq = Pc((0, -2.35, 2.2))
    f.add(Cone(tq - Rc @ np.array([0.85, 0, 0.15]) * s, tq + Rc @ np.array([0.85, 0, -0.1]) * s, config.r_feature(0.25 * s), config.r_feature(0.18 * s)), k=0.06)
    for op, q, k in quiver:
        f.apply(q, op, k)
    # quiver strap: right shoulder (over the quiver mouth) across the chest to the left hip
    ax = Rc @ _n((-0.72, 0.0, 0.7))
    strap = surface_ring(f, J["chest"] - up_c * 0.4 * s, ax, Rc @ np.array([0, -1.0, 0]), 0.3, n=48, out=0.05, t_max=10.0)
    strap = [q for q in strap if (q - J["chest"]) @ (Rc @ np.array([0, -1.0, 0])) > -0.5 * s]
    add_strap(f, strap, J["chest"], 0.95 * s, config.fdm_min(0.34 * s, 1.0), closed=False, k=0.1)
    for op, q, k in rabbits:
        f.apply(q, op, k)
    for op, q, k in fb_l + fd_l + fb_r + fd_r + bow + arrow:
        f.apply(q, op, k)
    for op, q, k in fern + feather + props:
        f.apply(q, op, k)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + m_body


def jerkin_details(f, J):
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    wc = J["pelvis"] + Rp @ (np.array([0, 0, 1.35]) * s)
    belt = surface_ring(f, wc, Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.4 * s, n=40, out=0.12)
    add_strap(f, belt, wc, 0.8 * s, config.fdm_min(0.4 * s, 1.0), k=0.1)
    fp = Rp @ np.array([0, -1.0, 0])
    upp = Rp @ np.array([0, 0, 1.0])
    if belt:
        front = min(belt, key=lambda q: q @ (Rp @ np.array([0, 1.0, 0])))
        Mb = _basis(fp, upp)[:, [0, 2, 1]]
        f.add(Box(front + fp * 0.25 * s, np.array([0.55 * s, config.fdm_min(0.22 * s, 0.5), 0.5 * s]), 0.12 * s, Mb), k=0.08)
        f.sub(Box(front + fp * 0.45 * s, np.array([0.32, 0.2, 0.28]) * s, 0.06 * s, Mb), k=0.04)
    # knife in a sheath on the left hip, angled forward
    a = math.radians(70)
    d = Rp @ np.array([math.sin(a), -math.cos(a), 0.0])
    q = f.surface_point(wc - upp * 0.3 * s, d, t_max=8.0)
    if q is not None:
        ax = _n(-upp + fp * 0.35)
        c = q + d * 0.45 * s
        f.add(Box(c + ax * 1.2 * s, np.array([0.42 * s, config.fdm_min(0.3 * s, 0.55), 1.45 * s]), 0.2 * s, _basis(ax, d)[:, [0, 1, 2]]), k=0.08)
        f.add(Cone(c - ax * 0.3 * s, c - ax * 1.6 * s, config.r_haft(0.3 * s)), k=0.05)  # handle
        f.add(Sphere(c - ax * 1.7 * s, config.r_feature(0.36 * s)), k=0.04)
        f.add(Cone(c - ax * 0.2 * s - fp * 0.0, c - ax * 0.35 * s, 0.52 * s), k=0.04)  # guard collar
    # laced front
    pts = []
    for z in (-2.2, -1.4, -0.6, 0.2):
        q = f.surface_point(J["chest"] + Rc @ (np.array([0, 0, z]) * s), fwd_c, t_max=6.0)
        if q is not None:
            pts.append(q)
    for a_, b_ in zip(pts[:-1], pts[1:]):
        sd = Rc @ np.array([0.36, 0, 0]) * s
        f.add(Cone(a_ - sd, b_ + sd, config.r_feature(0.13 * s)), k=0.04)
        f.add(Cone(a_ + sd, b_ - sd, config.r_feature(0.13 * s)), k=0.04)
    for sx in (-1, 1):  # front edges of the jerkin
        pts = []
        for z in np.linspace(-3.4, 1.2, 8):
            q = f.surface_point(J["chest"] + Rc @ (np.array([sx * 0.7 * (1 - 0.1 * z), 0, z]) * s), fwd_c, t_max=6.0)
            if q is not None:
                pts.append(q)
        for a_, b_ in zip(pts[:-1], pts[1:]):
            f.add(Cone(a_, b_, config.r_feature(0.16 * s)), k=0.1)
    for sx in (-1, 1):  # stitched side seams
        for z in np.linspace(-2.4, 1.0, 8):
            q = f.surface_point(J["chest"] + Rc @ (np.array([0, 0.2, z]) * s), Rc @ np.array([sx, 0.15, 0]), t_max=6.0)
            if q is not None:
                f.sub(Sphere(q, 0.1 * s), k=0.03)
    for sx in (-1, 1):
        sleeve_folds(f, J[("elbow", sx)], J[("sh", sx)], 0.98 * s, n=2, s=s, side=J[("wrist", sx)] - J[("elbow", sx)])
        sleeve_folds(f, J[("knee", sx)], J[("hip", sx)], 1.2 * s, n=2, s=s, side=J[("ankle", sx)] - J[("knee", sx)])
    # archer's bracer on the bow (left) forearm, laced on the inside; a plain cuff on the right
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        a_, b_ = wr + (el - wr) * 0.06, wr + (el - wr) * (0.7 if sx == 1 else 0.3)
        f.add(Cone(a_, b_, 0.88 * s, 1.0 * s), k=0.06)
        u, v, _w = (_basis(b_ - a_, (0, 0, 1))[:, i] for i in range(3))
        if sx == 1:
            for t in np.linspace(0.15, 0.85, 5):
                c0 = a_ + (b_ - a_) * t
                f.add(Cone(c0 - v * 0.95 * s - u * 0.3 * s, c0 - v * 0.95 * s + u * 0.3 * s, config.r_feature(0.1 * s)), k=0.03)
        for t in (0.02, 0.98):
            f.add(Cone(a_ + (b_ - a_) * (t - 0.02), a_ + (b_ - a_) * (t + 0.02), (0.94 + 0.12 * t) * s), k=0.04)


def feather_ops(J, P):
    """Pheasant tail feather tucked into the left side of the hood, sweeping back and up: a quill and
    a tapering vane with barbs cut on the slant, bands across it."""
    Rh, hs = J["Rh"], J["hs"]
    b = P((2.2, -0.35, 0.55))
    d = _n(Rh @ np.array([0.1, 1.0, 0.3]))
    side = _n(np.cross(d, Rh @ np.array([1.0, 0, 0])))  # vane lies flat against the hood's side
    L = 5.4
    rf = config.r_feature
    ops = [("add", Cone(b - d * 0.6, b + d * L, rf(0.22), rf(0.16)), 0.05)]  # quill
    t = config.fdm_pick(0.7, 1.05)
    ops.append(("add", FlatCone(b + d * 0.9, b + d * L, 0.72, 0.22, t, side=side, rr=0.2), 0.14))  # vane
    nrm = np.cross(d, side)
    for i in range(8):  # barbs: slanted grooves on both halves of the vane
        c = b + d * (1.4 + 0.52 * i)
        for sg in (-1, 1):
            f0 = c + side * sg * 0.08 + nrm * (t * 0.5)
            f1 = c + side * sg * 0.6 + d * 0.35 + nrm * (t * 0.5)
            ops.append(("sub", Cone(f0, f1, 0.05), 0.02))
    for i in range(4):  # dark bars across the feather read as low ridges
        c = b + d * (1.9 + 1.05 * i)
        ops.append(("add", Cone(c - side * 0.45 + nrm * t * 0.45, c + side * 0.45 + nrm * t * 0.45, 0.08), 0.03))
    return ops


def _belt_point(f, J, ang, dz=0.0):
    """Surface point on the belt line at angle `ang` (degrees, 0 = front, 90 = the hunter's left)."""
    s, Rp = J["s"], J["Rp"]
    wc = J["pelvis"] + Rp @ (np.array([0, 0, 1.35]) * s) + np.array([0, 0, dz])
    a = math.radians(ang)
    d = Rp @ np.array([math.sin(a), -math.cos(a), 0.0])
    return f.surface_point(wc, d, t_max=8.0), d


def hunter_extras(f, J, seed):
    s, Rp, Rc = J["s"], J["Rp"], J["Rc"]
    rf = config.r_feature
    up = np.array([0, 0, 1.0])
    # ---- cross-gartering: two leather thongs spiralling opposite ways up each shin
    for sx in (-1, 1):
        kn, an = J[("knee", sx)], J[("ankle", sx)]
        ax = _n(kn - an)
        u, v, _w = (_basis(ax, (0, -1.0, 0))[:, i] for i in range(3))
        for sg in (-1, 1):
            pts = []
            for t in np.linspace(0.5, 0.9, 13):
                c0 = an + (kn - an) * t
                ph = sg * 2 * math.pi * 1.6 * (t - 0.5) / 0.4 + (0.0 if sg > 0 else math.pi)
                dr = math.cos(ph) * u + math.sin(ph) * v
                q = f.surface_point(c0, dr, t_max=3.5)
                if q is not None:
                    pts.append(q + dr * 0.05)
            for a_, b_ in zip(pts[:-1], pts[1:]):
                f.add(Cone(a_, b_, config.fdm_pick(0.34, 0.5)), k=0.06)
        c0 = an + (kn - an) * 0.92  # tie below the knee, on the outside
        q = f.surface_point(c0, Rp @ np.array([sx, 0, 0]), t_max=3.5)
        if q is not None:
            f.add(Sphere(q, 0.4), k=0.06)
            for j in (-1, 1):
                f.add(Cone(q, q - ax * (1.0 + 0.3 * j) + Rp @ np.array([sx * 0.3, j * 0.25, 0]), config.fdm_pick(0.36, 0.5)), k=0.05)
        # horn toggles down the outside of the boot shaft
        bt = an + (kn - an) * 0.42
        for t in (0.15, 0.5, 0.85):
            c1 = an + (bt - an) * t
            dt = _n(Rp @ np.array([sx * 0.8, -0.6, 0]))
            q = f.surface_point(c1, dt, t_max=3.5)
            if q is not None:
                f.add(Cone(q - dt * 0.1 - ax * 0.38, q - dt * 0.1 + ax * 0.38, rf(0.24 * s)), k=0.14)
    # ---- leather patch sewn on the forward (left) knee
    kn = J[("knee", 1)]
    out = _n(kn - (J[("hip", 1)] + J[("ankle", 1)]) / 2)
    q = f.surface_point(kn, out, t_max=3.5)
    if q is not None:
        M = _basis(out, J[("hip", 1)] - kn)
        f.add(Box(q - out * 0.2, np.array([0.95, 1.05, 0.3]), 0.25, M), k=0.16)
        for i in range(14):
            a = 2 * math.pi * i / 14
            f.sub(Sphere(q + out * 0.06 + M[:, 0] * 0.78 * math.cos(a) + M[:, 1] * 0.88 * math.sin(a), 0.09), k=0.03)
    # ---- cut-leather fringe round the hem of the split skirt
    pel = J["pelvis"]
    zh = pel[2] - 3.1 * s
    for th in np.linspace(-math.pi, math.pi, 15, endpoint=False):
        d = Rp @ np.array([math.sin(th), -math.cos(th), 0.0])
        q = f.surface_point((pel[0], pel[1] - 0.15, zh + 0.9), d - up * 0.15, t_max=6.0)
        if q is None or q[2] > zh + 1.6:
            continue
        if abs(abs(th) - math.pi) < 0.75 or abs(th) < 0.75:
            continue  # the fox tail hangs over the back of the hem
        tg = np.cross(up, d)
        for o in (-0.45, 0.45):  # scalloped (cut) leather edge: pairs of round notches
            f.sub(Sphere(q - up * 0.95 + tg * o, 0.33), k=0.04)

    # ---- jerkin back: centre seam and yoke stitching
    fwd = Rc @ np.array([0, -1.0, 0])
    upc = Rc @ np.array([0, 0, 1.0])
    for z in np.linspace(-3.2, 1.6, 14):
        q = f.surface_point(J["chest"] + Rc @ (np.array([0, 0, z]) * s), -fwd, t_max=8.0)
        if q is not None:
            f.sub(Sphere(q, 0.11), k=0.03)
    # ---- drape folds in the hood: grooves and ridges running from the face opening back over the
    # skull to the nape, traced on the built surface so they follow the cloth
    Rh, hs, hc = J["Rh"], J["hs"], J["head"]
    for i, (a, kind) in enumerate(((-25, "sub"), (25, "sub"))):
        ar = math.radians(a)
        pts = []
        for t in np.linspace(0.0, 1.0, 9):
            t = 0.18 + 0.82 * t
            loc = np.array([math.sin(ar) * (1.0 - 0.15 * t), -0.85 + 3.2 * t, math.cos(ar) * (1.0 - 0.55 * t) - 0.1 - 0.9 * t * t])
            dr = Rh @ loc
            q = f.surface_point(hc, dr, t_max=6.0)
            if q is not None:
                pts.append(q - _n(dr) * (0.04 if kind == "sub" else 0.0))
        r0 = 0.11 * hs if kind == "sub" else 0.09 * hs
        for j, (a_, b_) in enumerate(zip(pts[:-1], pts[1:])):
            taper = math.sin(math.pi * (j + 0.5) / max(len(pts) - 1, 1))
            f.apply(Cone(a_, b_, r0 * (0.4 + 0.6 * taper)), kind, 0.08)
    # ---- belt gear: hunting horn (left rear), fox tail (back), flap pouch (right rear)
    q, d = _belt_point(f, J, 128)
    if q is not None:
        tg = _n(np.cross(up, d))  # along the waist toward the back
        m0 = q + d * 0.85 - up * 0.9 - tg * 1.6
        cc = q + d * 1.5 - up * 3.1 - tg * 0.7
        m2 = q + d * 1.45 - up * 3.2 + tg * 1.5
        pts = [(1 - t) ** 2 * m0 + 2 * (1 - t) * t * cc + t * t * m2 for t in np.linspace(0, 1, 12)]
        rs = [config.r_haft(0.3) + (1.05 - config.r_haft(0.3)) * (i / 11) ** 1.6 for i in range(12)]
        for i in range(10):
            f.add(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), k=0.05)
        bd = _n(pts[-1] - pts[-2])
        e0, e1 = pts[-2], pts[-1]
        # flared bell, cut flat at the mouth, with a shallow open mouth and a rolled brass rim
        f.add(Inter(Cone(e0, e1 + bd * 0.4, rs[-2], rs[-1] + 0.15), Plane(e1, bd), 0.08), k=0.05)
        f.add(Torus(e1 - bd * 0.3, bd, rs[-1] - 0.05, rf(0.3)), k=0.12)
        f.sub(Sphere(e1 + bd * 0.4, 0.62), k=0.06)
        for i in (3, 8):  # brass bands with the cord rings
            bd_ = _n(pts[i + 1] - pts[i - 1])
            f.add(Torus(pts[i], bd_, rs[i] - 0.05, rf(0.3)), k=0.08)
            f.add(Cone(pts[i] + up * rs[i], q + d * 0.3 + tg * (0.5 if i == 8 else -0.5), config.fdm_pick(0.37, 0.5)), k=0.06)  # carrying cord
        f.add(Cone(m0, m0 - _n(pts[1] - m0) * 0.5, config.r_haft(0.32), config.r_haft(0.38)), k=0.04)  # mouthpiece
        f.add(Sphere(q + d * 0.3, 0.42), k=0.06)  # cord knot on the belt
    q, d = _belt_point(f, J, 194)
    if q is not None:  # fox tail tied to the belt at the back, hanging over the skirt
        tg = _n(np.cross(up, d))
        pts, caps = [], []
        for t in np.linspace(0, 1, 9):
            p_ = q + d * (0.5 + 0.9 * math.sin(math.pi * t * 0.8)) - up * 4.3 * t + tg * 0.7 * t * t
            pts.append(p_)
        rr = [0.6, 0.9, 1.05, 1.1, 1.05, 0.95, 0.82, 0.68, 0.55]
        for i in range(8):
            f.add(Cone(pts[i], pts[i + 1], rr[i], rr[i + 1]), k=0.25)
            if i < 7:
                caps.append((pts[i], pts[i + 1], rr[i] + 0.6))
        fur_region_pass(f, caps, -up, seed + 31, cell=0.34, stretch=3.4, amp=0.12)
        f.add(Torus(pts[0] - up * 0.15, _n(pts[1] - pts[0]), 0.5, rf(0.18)), k=0.04)  # binding
    q, d = _belt_point(f, J, 222, dz=-0.2)
    if q is not None:  # flap pouch
        tg = _n(np.cross(up, d))
        M = np.stack([tg, d, up], 1)
        c = q + d * 0.55 - up * 0.95
        f.add(Box(c, np.array([1.05, 0.6, 1.05]), 0.32, M), k=0.12)
        f.add(Box(c + d * 0.5 + up * 0.35, np.array([1.1, 0.3, 0.75]), 0.22, M), k=0.1)  # flap
        f.add(Cone(c + d * 0.8 - up * 0.25 - tg * 0.45, c + d * 0.8 - up * 0.25 + tg * 0.45, rf(0.19 * s)), k=0.08)  # toggle
        for x in np.linspace(-0.85, 0.85, 7):
            f.sub(Sphere(c + d * 0.8 + tg * x + up * 0.95, 0.08), k=0.02)  # stitches along the flap fold


def base_props(H, seed):
    """Cloven deer slots in a line across the earth, a forked twig, a mossy stone."""
    ops = []
    for i, (x, y, a) in enumerate(((5.6, 6.6, 200), (7.6, 4.0, 205), (2.9, 8.6, 195))):
        r = math.radians(a)
        fw = np.array([math.cos(r), math.sin(r), 0.0])
        sd = np.array([-fw[1], fw[0], 0.0])
        c = np.array([x, y, H + 0.05])
        for sg in (-1, 1):  # two half-hearts, points forward
            ops.append(("sub", Ellipsoid(c + sd * sg * 0.32, np.array([0.3, 0.75, 0.32]), _basis((0, 0, 1.0), fw)), 0.05))
            ops.append(("sub", Sphere(c + sd * sg * 0.3 - fw * 1.1, 0.2), 0.04))  # dew claws
    tw = [np.array([-2.4, 7.9, H + 0.25]), np.array([-4.6, 6.6, H + 0.4]), np.array([-7.2, 5.4, H + 0.3])]
    ops += tube_ops(tw, [config.r_haft(0.5), config.r_haft(0.45), config.r_haft(0.4)], k=0.08)
    ops += tube_ops([tw[1], np.array([-5.6, 8.3, H + 0.45])], config.r_haft(0.36), k=0.06)  # fork
    for p_ in tw[:2]:
        ops.append(("add", Sphere(p_, config.r_haft(0.55)), 0.06))  # nodes
    st = np.array([8.3, -4.3, H + 0.1])
    ops.append(("add", Ellipsoid(st, np.array([1.5, 1.15, 0.95]), _basis((0.1, 0.2, 1.0), (1.0, 0.3, 0))), 0.3))
    rng = np.random.default_rng(seed + 9)
    for _ in range(14):  # moss: small bumps over the stone's top
        a = rng.uniform(0, 2 * math.pi)
        r_ = rng.uniform(0.0, 0.95)
        ops.append(("add", Sphere(st + np.array([math.cos(a) * r_ * 1.2, math.sin(a) * r_, 0.8 - 0.35 * r_ * r_]), 0.22), 0.1))
    return ops


def measure_height(m):
    """Crown of the skull above the base top (the hood rises about 1 mm above it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hunter.py",
#  "items": [
#   {"id": "detail:hunter", "name": "Hunter", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/hunter.jpg", "hp": 16, "armor_class": 13, "challenge": 0.5, "stat_block": "Scout (SRD 5.1)", "engraved": "HP 16 (Scout)",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["urban"],
#     "features": ["beard", "boots", "feather", "fringe", "fur", "hood", "scar"],
#     "gear": ["arrows", "bracer", "fox tail", "hunting horn", "pouch", "quiver", "rabbits"],
#     "pose": ["stalking"],
#     "race": ["human"],
#     "role": ["hunter"],
#     "weapons": ["knife", "shortbow"]}}
#  ]}
# ///

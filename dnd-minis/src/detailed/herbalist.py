"""Herbalist (#48), Medium, 25 mm base: a gnome herbalist standing with a woven basket of herbs and
mushrooms hanging from her left hand and a fresh-picked herb bundle held up in her right.

Gnome proportions (large head, short limbs); round face with full cheeks, a big bulbous nose, crow's
feet, and round wire spectacles (rims, lenses, bridge and temple arms to the ears). A headscarf tied
at the nape with a knot and two tails, wisps of hair at the temples. A long dress with tubular folds
and a rolled hem, puffed sleeves with rolled cuffs, a fitted bodice with a laced front; an apron with
a pocket, tied at the back in a bow; three dried-herb bundles hanging from the apron string. Woven
basket (over-under weave, rolled rim, wrapped handle) filled with mushrooms and leafy herbs. Small
pointed shoes. Earth base with a mushroom cluster and a fallen leaf.

Realism pass: the spectacles are open rims, so the eyes show through them; laugh lines beside the
nose. The headscarf is embroidered with small rosettes and has a daisy tucked in above the left ear;
a long plait falls from under the knot down the back, tied off with a ribbon and a tuft. Hanging
from the apron string: a bronze sickle tucked in at the back left and three corked vials at the
front right. The apron is gathered at the top and its pocket carries an embroidered sprig; the
dress hem has a zigzag-embroidered band. The basket also holds a cluster of berries and a trowel.
Base: a stone mortar with its pestle and a snail.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere
from detailed.canine import FlatCone, _basis, _n
from detailed.folk import (Dress, Torus, apron_ops, basket_ops, cloth_noise, herb_bundle_ops, mushroom_ops,
                           tube_ops)
from detailed.human import (Inter, Plane, Union, add_strap, arm_ops, boot_ops, fist_ops, head_ops, leg_ops,
                            solve_pose, surface_ring, torso_ops)

META = {"name": "Herbalist", "diam": 25.0, "size": "M", "height": 19.0, "color": (140, 132, 112)}
TAGS = {"category": "npc", "race": "gnome", "creature_type": "humanoid", "role": "herbalist",
        "weapons": [], "gear": ["basket", "herb bundle", "spectacles", "apron", "sickle", "vials", "mortar and pestle", "trowel"],
        "armor": "none", "features": ["kerchief", "dress", "braid", "flower", "embroidery"], "pose": "standing"}
INFO = {}
CROWN = 18.9


def pose(H):
    s = 0.6
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "head_scale": 1.0 / s * 1.02, "pelvis": (0.0, 0.3, 0.0), "pelvis_rot": (0, 0, 6),
         "chest_rot": (-4, 0, -4), "head_rot": (-6, 8, 10),
         "ankle": {1: (1.25, -0.2, za), -1: (-1.2, 0.7, za)},
         "toe": {1: (0.45, -1.0, 0), -1: (-0.35, -1.0, 0)},
         "knee_pole": {1: (0.2, -1.0, 0.0), -1: (-0.2, -1.0, 0.0)},
         "hand": {1: (3.55, -0.7, H + 6.7), -1: (-1.35, -3.3, H + 10.2)},
         "elbow_pole": {1: (1.0, 0.4, -0.5), -1: (-1.0, 0.5, -0.8)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.3, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


def face_ops(J, P):
    """Gnome face additions: bulbous nose, full cheeks, crow's feet, a smile; spectacles."""
    s, R = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    ops = [("add", Sphere(P((0, -2.72, -0.72)), 0.62 * s), 0.3),  # big nose bulb
           ("add", E((0, -2.5, -0.25), (0.36, 0.4, 0.55)), 0.25)]  # nose bridge
    det = []
    for sx in (-1, 1):
        ops.append(("add", Sphere(P((sx * 1.05, -1.95, -0.95)), 0.62 * s), 0.45))  # full cheeks
        det.append(("add", Sphere(P((sx * 0.42, -2.62, -0.95)), 0.28 * s), 0.12))  # nostril wings
        for a in (-25, 0, 25):  # crow's feet
            d = np.array([sx * math.cos(math.radians(a)), 0.25, math.sin(math.radians(a))])
            p0 = np.array([sx * 1.02, -2.0, -0.05])
            det.append(("sub", Cone(P(p0), P(p0 + d * 0.45), 0.05 * s), 0.03))
        det.append(("sub", Cone(P((sx * 0.55, -2.45, -0.75)), P((sx * 0.82, -2.2, -1.45)), 0.065 * s), 0.03))  # laugh lines
    # smile: a curved mouth line with upturned corners
    pts = [P((x, -2.3 + 0.12 * x * x, -1.62 + 0.18 * x * x)) for x in np.linspace(-0.62, 0.62, 7)]
    for a, b in zip(pts[:-1], pts[1:]):
        det.append(("sub", Cone(a, b, 0.075 * s), 0.04))
    # spectacles: two round rims with lenses, a bridge, and temple arms to the ears
    fwd = R @ np.array([0, -1.0, 0])
    spec = []
    for sx in (-1, 1):
        c = P((sx * 0.68, -2.55, 0.0))
        spec.append(("add", Torus(c, fwd, 0.42 * s, rf(0.11 * s)), 0.04))
        spec.append(("add", Cone(c + R @ np.array([sx * 0.44, 0.0, 0.05]) * s, P((sx * 1.95, -0.4, 0.05)), rf(0.1 * s)), 0.05))
    spec.append(("add", Cone(P((-0.2, -2.6, 0.1)), P((0.2, -2.6, 0.1)), rf(0.1 * s)), 0.04))  # bridge
    return ops, det, spec


def scarf_ops(J, P):
    """Headscarf over the cranium, edge across the forehead, knotted at the nape with two tails."""
    s, R = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    up = R @ np.array([0, 0, 1.0])
    fwd = R @ np.array([0, -1.0, 0])
    shell = Union([E((0, 0.3, 0.3), (2.18, 2.48, 2.42)), E((0, 1.4, -1.1), (1.7, 1.3, 1.25))], k=0.5 * s)
    front = Plane(P((0, -1.25, 0.6)), _n(fwd * 0.75 + up * 0.66))  # hairline over the forehead
    bottom = Plane(P((0, 0.0, -0.75)), _n(-up + fwd * 0.42))  # lower edge: above the ears, down at the nape
    sc = Inter(Inter(shell, front, 0.15 * s), bottom, 0.15 * s)
    ops = [("add", sc, 0.12)]
    det = []
    # rolled front edge
    pts = []
    for a in np.linspace(-1.25, 1.25, 11):
        pts.append(P((math.sin(a) * 2.18, -1.35 * math.cos(a) + 0.55 * (1 - math.cos(a)) + 0.1, 0.55 + 1.05 * (1 - math.cos(a)) - 0.25)))
    ops += tube_ops(pts, config.r_feature(0.24 * s), k=0.12)
    # folds gathered toward the knot
    knot = P((0, 2.35, -1.25))
    for a in (-55, -25, 0, 25, 55):
        r = math.radians(a)
        p0 = P((math.sin(r) * 1.7, -0.6, 1.9 * math.cos(r)))
        det.append(("sub", Cone(p0, knot + (p0 - knot) * 0.25, 0.12 * s, 0.07 * s), 0.08))
    ops.append(("add", Sphere(knot, 0.6 * s), 0.2))  # knot
    for sx in (-1, 1):
        ops.append(("add", Sphere(knot + R @ np.array([sx * 0.55, 0.05, 0.0]) * s, 0.42 * s), 0.12))  # knot ears
        base = knot + R @ np.array([sx * 0.3, 0.15, -0.3]) * s
        tip = base + R @ np.array([sx * 0.9, 0.55, -2.6]) * s
        ops.append(("add", FlatCone(base, tip, 0.6 * s, config.fdm_pick(0.32 * s, 0.5), config.fdm_pick(0.62, 1.05), side=R @ np.array([1.0, 0, 0]), rr=0.25), 0.15))
    # wisps of hair at the temples, below the scarf
    for sx in (-1, 1):
        for j in range(3):
            a = P((sx * (1.85 - 0.12 * j), -0.9 + 0.35 * j, -0.2))
            b = P((sx * (2.0 - 0.1 * j), -1.15 + 0.3 * j, -1.05))
            ops.append(("add", Cone(a, b, config.r_feature(0.2 * s), config.r_feature(0.14 * s)), 0.06))
    return ops, det


def build(seed=48):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.07)
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    hs = J["hs"]
    ops, det = [], []
    ops += torso_ops(J, chest_mul=1.05)
    Rc = J["Rc"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(Pc((sx * 1.4, -1.45, 0.2)), np.array([1.35, 1.0, 1.15]) * s, Rc), 0.6))  # bust
        ops += arm_ops(J, sx, sleeve=1.25)
        ops.append(("add", Ellipsoid(J[("sh", sx)] + Rc @ np.array([sx * 0.2, 0, 0.1]), np.array([1.45, 1.35, 1.3]) * s, Rc), 0.5))  # puffed sleeve
        ops += leg_ops(J, sx)
        b, d = boot_ops(J, sx, cuff=False, top=0.2, ground=g)
        ops += b
        det += d
    hb, hd, P = head_ops(J, jaw=1.08)
    ops += hb
    det += hd
    fo, fd, spec = face_ops(J, P)
    so, sd = scarf_ops(J, P)
    # ---- dress and apron
    pel = J["pelvis"]
    Rp = J["Rp"]
    waist = pel + Rp @ (np.array([0, 0, 1.4]) * s)
    dress = Dress((pel[0], pel[1] - 0.1, 0), 3.05 * s, 2.45 * s, waist[2], g - 0.25, flare=0.24, folds=(0.16, 11),
                  hem_amp=0.12, bead=0.2, seed=seed, back_bulge=0.4)
    apron = apron_ops(dress, 1.75, waist[2] - 0.2, g + 1.2, pel[1] - 1.0, t=config.fdm_min(0.4, 0.5))
    # ---- hands, basket and herb bundle
    lh = J[("hand", 1)]
    fb_l, fd_l = fist_ops(lh, (0.0, -1.0, 0.0), (1.0, 0.1, 0.25), s=s * 1.1, rh=0.4)
    b_top_h = lh - np.array([0, 0, 0.35])
    bh = 3.3
    r_top = 2.15
    basket_bottom = np.array([lh[0] + 0.25, lh[1], g + 0.15])
    handle_h = (b_top_h[2] - (basket_bottom[2] + bh)) / (r_top * 1.1)
    basket, rim = basket_ops(basket_bottom, (0, 0, 1), (0, 1.0, 0), r_top, 1.6, bh, t=0.75, handle=False, seed=seed)
    # handle arching from the rim up through the fist
    hb_ = np.array([0, 1.0, 0])
    pts = []
    for a in np.linspace(0, math.pi, 15):
        pts.append(rim + hb_ * math.cos(a) * (r_top - 0.35) + np.array([0, 0, 1.0]) * math.sin(a) * (b_top_h[2] - rim[2]))
    basket += tube_ops(pts, config.r_haft(0.42), k=0.08)
    for i, a in enumerate(np.linspace(0.15, math.pi - 0.15, 13)):
        q = rim + hb_ * math.cos(a) * (r_top - 0.35) + np.array([0, 0, 1.0]) * math.sin(a) * (b_top_h[2] - rim[2])
        basket.append(("add", Sphere(q + np.array([0.24 * (1 if i % 2 else -1), 0, 0]), config.r_feature(0.3)), 0.05))
    # contents: a mound of leaves, three mushrooms, herb sprigs
    rng = np.random.default_rng(seed)
    contents = [("add", Ellipsoid(rim - np.array([0, 0, 0.35]), np.array([1.75, 1.75, 0.75])), 0.2)]
    for i in range(9):
        a = rng.uniform(0, 2 * math.pi)
        r = rng.uniform(0.3, 1.4)
        c = rim + np.array([math.cos(a) * r, math.sin(a) * r, 0.25])
        d = _n(np.array([math.cos(a), math.sin(a), 0.6]) + rng.normal(0, 0.2, 3))
        contents.append(("add", Ellipsoid(c + d * 0.4, np.array([0.55, 0.4, 0.95]), _basis(d, (0, 0, 1))), 0.15))
    for (dx, dy, cap, st) in ((0.6, -0.5, 0.85, 1.0), (-0.5, 0.2, 0.7, 0.8), (0.2, 0.8, 0.6, 0.9)):
        contents += mushroom_ops(rim + np.array([dx, dy, -0.1]), (dx * 0.3, dy * 0.3, 1.0), s=1.0, cap=cap, stem=st)
    contents += herb_bundle_ops(rim + np.array([-0.6, -0.6, -0.2]), _n((-0.5, -0.6, 1.0)), s=0.75, n=5, length=2.2, seed=seed + 3)
    rh = J[("hand", -1)]
    r_ax = _n((0.05, -0.25, 1.0))
    fb_r, fd_r = fist_ops(rh, r_ax, (-0.7, 0.6, 0.0), s=s * 1.1, rh=0.45)
    bundle = herb_bundle_ops(rh + r_ax * 0.3, r_ax, s=0.9, n=8, length=3.0, seed=seed + 5, spread=1.1)
    bundle += [("add", Cone(rh - r_ax * 0.4, rh - r_ax * 1.3 + np.array([0.1, 0, 0]), config.r_haft(0.3)), 0.05)]  # stems below the fist
    # ---- base dressing: mushroom cluster and a fallen leaf
    base_d = []
    for (x, y, cap, st) in ((-6.8, 2.8, 0.9, 1.2), (-7.6, 1.9, 0.65, 0.8), (-6.1, 3.7, 0.55, 0.7)):
        base_d += mushroom_ops((x, y, H - 0.1), (0.1 * (x + 6.8), 0.1, 1.0), s=1.0, cap=cap, stem=st)
    lf = np.array([4.8, -6.6, H + 0.2])
    base_d.append(("add", Ellipsoid(lf, np.array([1.6, 0.9, 0.35]), _basis((0, 0, 1), (0.6, -0.8, 0))), 0.15))
    base_d.append(("sub", Cone(lf + np.array([-1.0, 0.75, 0.4]), lf + np.array([1.0, -0.75, 0.4]), 0.1), 0.05))
    flower = flower_ops(P, J)
    contents += basket_extras(rim)
    base_d += base_extras(H)
    allops = ops + det + fo + fd + spec + so + sd + apron + fb_l + fb_r + basket + contents + bundle + base_d + flower + [("add", dress, 0)]
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.0, np.max(his, 0) + 1.0
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.0)
        f.apply(q, op, k)
    f.apply(dress, "add", 0.5)
    cloth_noise(f, J, seed, amp=0.04, cell=1.1, keep_clear=[(J["head"], 2.9 * hs), (lh, 1.0), (rh, 1.0)])
    for op, q, k in fo + det + fd:
        f.apply(q, op, k)
    for op, q, k in so + sd:
        f.apply(q, op, k)
    for op, q, k in spec + flower:
        f.apply(q, op, k)
    scarf_embroidery(f, J, P)
    for op, q, k in apron:
        f.apply(q, op, k)
    dress_details(f, J, dress, seed)
    herbalist_extras(f, J, P, seed)
    for op, q, k in fb_l + fd_l + fb_r + fd_r + basket + contents + bundle + base_d:
        f.apply(q, op, k)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    top = f.surface_point(J["head"], (0, 0, 1))
    INFO["top"] = float(top[2] - H) if top is not None else None
    base, _ = textured_base(D, "earth", seed=seed)
    return base + m_body


def dress_details(f, J, dress, seed):
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    rf = config.r_feature
    # apron string round the waist, bow at the back
    wc = J["pelvis"] + Rp @ (np.array([0, 0, 1.45]) * s)
    ring = surface_ring(f, wc, Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.3, n=36, out=0.06)
    add_strap(f, ring, wc, config.fdm_min(0.7, 1.15), config.fdm_min(0.55, 1.0), k=0.1)
    back = f.surface_point(wc, Rp @ np.array([0, 1.0, 0]), t_max=6.0)
    if back is not None:
        bk = Rp @ np.array([0, 1.0, 0])
        f.add(Sphere(back + bk * 0.25, 0.4), k=0.1)
        for sx in (-1, 1):
            sd = Rp @ np.array([sx, 0, 0])
            f.add(Torus(back + bk * 0.25 + sd * 0.75 + np.array([0, 0, 0.12]), bk, 0.45, rf(0.2)), k=0.06)  # bow loops
            f.add(Cone(back + bk * 0.3, back + bk * 0.3 + sd * 0.6 - np.array([0, 0, 2.2]), rf(0.32), rf(0.3)), k=0.12)  # tails
    # apron pocket with a stitched edge, and the apron's top hem
    q = f.surface_point(wc - np.array([0, 0, 2.1]) + Rp @ np.array([-0.75, 0, 0]), Rp @ np.array([0, -1.0, 0]), t_max=6.0)
    if q is not None:
        fp = Rp @ np.array([0, -1.0, 0])
        M = _basis(fp, (0, 0, 1))[:, [0, 2, 1]]
        f.add(Box(q + fp * 0.05, np.array([0.75, config.fdm_min(0.2, 0.5), 0.62]), 0.15, M), k=0.06)
        f.sub(Cone(q + fp * 0.25 + np.array([-0.6, 0, 0.55]), q + fp * 0.25 + np.array([0.6, 0, 0.55]), 0.07), k=0.03)
    # dried-herb bundles hanging from the apron string (front left, right hip, back right)
    for i, ang in enumerate((40, -80, -140)):
        a = math.radians(ang)
        d = Rp @ np.array([math.sin(a), -math.cos(a), 0.0])
        q = f.surface_point(wc, d, t_max=8.0)
        if q is None:
            continue
        for op, prim, k in herb_bundle_ops(q + d * 0.35, _n(np.array([0, 0, -1.0]) + d * 0.35), s=0.7, n=5,
                                           length=2.4, seed=seed + 20 + i, spread=0.45):
            f.apply(prim, op, k)
    # laced bodice front
    pts = []
    for z in (-1.8, -1.0, -0.2, 0.6):
        q = f.surface_point(J["chest"] + Rc @ (np.array([0, 0, z]) * s), fwd_c, t_max=6.0)
        if q is not None:
            pts.append(q)
    for a_, b_ in zip(pts[:-1], pts[1:]):
        sd = Rc @ np.array([0.35, 0, 0])
        f.add(Cone(a_ - sd, b_ + sd, rf(0.1)), k=0.03)
        f.add(Cone(a_ + sd, b_ - sd, rf(0.1)), k=0.03)
    # neckline: a rolled collar
    collar = surface_ring(f, J["neck"] - up_c * 0.35 * s, up_c, fwd_c, 0.3, n=28, out=0.0, t_max=4.0)
    for a_, b_ in zip(collar, collar[1:] + collar[:1]):
        f.add(Cone(a_, b_, rf(0.24)), k=0.12)
    # rolled cuffs at the wrists
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        f.add(Torus(wr - ax * 0.25, ax, 0.62, rf(0.3)), k=0.1)


def flower_ops(P, J):
    """Daisy tucked into the headscarf above the left ear: a ring of round petals, a domed centre,
    two leaves."""
    R, hs = J["Rh"], J["hs"]
    c = P((1.95, -0.55, 0.85))
    n_ = _n(R @ np.array([0.85, -0.35, 0.4]))
    u = _n(np.cross(n_, (0, 0, 1.0)))
    v = np.cross(n_, u)
    ops = []
    for i in range(7):
        a = 2 * math.pi * i / 7
        ops.append(("add", Ellipsoid(c + (u * math.cos(a) + v * math.sin(a)) * 0.5, np.array([0.34, 0.3, 0.3]), _basis(n_, u * math.cos(a) + v * math.sin(a))), 0.08))
    ops.append(("add", Sphere(c + n_ * 0.2, 0.34), 0.08))  # centre
    for sg in (-1, 1):
        lc = c + u * sg * 0.75 - v * 0.55 - n_ * 0.15
        ops.append(("add", Ellipsoid(lc, np.array([0.32, 0.32, 0.62]), _basis(_n(u * sg - v * 0.8), n_)), 0.1))
    return ops


def scarf_embroidery(f, J, P):
    """Embroidered rosettes on the headscarf: five petal dents round a centre dot."""
    R, hc = J["Rh"], J["head"]
    for el, az in ((25, 70), (25, 115), (25, 160), (25, -70), (25, -115), (25, -160), (55, 90), (55, 140),
                   (55, -90), (55, -140), (55, 180), (80, 0)):
        e, a = math.radians(el), math.radians(az)
        loc = np.array([math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e)])
        dr = R @ loc
        q = f.surface_point(hc, dr, t_max=5.0)
        if q is None:
            continue
        n_ = _n(dr)
        u = _n(np.cross(n_, R @ np.array([0, 0, 1.0])) + 1e-6)
        v = np.cross(n_, u)
        f.sub(Sphere(q, 0.08), k=0.02)
        for i in range(5):
            b = 2 * math.pi * i / 5
            f.sub(Sphere(q + (u * math.cos(b) + v * math.sin(b)) * 0.24, 0.09), k=0.02)


def _plait_path(f, J, P):
    """Points down the middle of the back from the scarf knot to above the apron bow."""
    Rc = J["Rc"]
    bk = Rc @ np.array([0, 1.0, 0])
    pts = [P((0, 2.1, -1.7)), P((0, 1.95, -2.4))]
    for z in np.linspace(J["neck"][2] - 0.6, J["pelvis"][2] + 2.7, 6):
        c0 = np.array([J["chest"][0], J["chest"][1], z])
        q = f.surface_point(c0, bk, t_max=6.0)
        if q is not None:
            pts.append(q + bk * 0.42)
    return pts


def herbalist_extras(f, J, P, seed):
    s, Rp = J["s"], J["Rp"]
    rf = config.r_feature
    up = np.array([0, 0, 1.0])
    # ---- plait from under the scarf knot down the back: interlocking lobes alternating side to side,
    # a ribbon tie and a tuft
    pts = _plait_path(f, J, P)
    if len(pts) > 3:
        L = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))]
        n = int(L[-1] / 0.42)
        side = J["Rc"] @ np.array([1.0, 0, 0])
        for i in range(n):
            t = L[-1] * i / n
            j = min(int(np.searchsorted(L, t, side="right")) - 1, len(pts) - 2)
            q = pts[j] + (pts[j + 1] - pts[j]) * ((t - L[j]) / max(L[j + 1] - L[j], 1e-9))
            ax = _n(pts[j + 1] - pts[j])
            sg = 1 if i % 2 else -1
            w = 1.0 - 0.15 * t / L[-1]  # tapering toward the end
            lobe = _n(ax + side * sg * 0.75)
            f.add(Ellipsoid(q + side * sg * 0.17 * w, np.array([0.42, 0.4, 0.56]) * w * config.fdm_pick(1.0, 1.2), _basis(lobe, np.cross(side, ax))[:, [0, 1, 2]]), k=0.06)
        end, ax = pts[-1], _n(pts[-1] - pts[-2])
        f.add(Torus(end, ax, 0.36, rf(0.24)), k=0.06)  # ribbon
        f.add(Cone(end + ax * 0.15, end + ax * 1.0, 0.42, 0.33), k=0.08)  # tuft below the tie
        for sg in (-1, 1):
            f.sub(Cone(end + ax * 0.35 + side * sg * 0.14 - np.cross(side, ax) * 0.38, end + ax * 1.1 + side * sg * 0.2 - np.cross(side, ax) * 0.3, 0.06), k=0.02)
    # ---- apron gathered at the top: short vertical grooves below the string
    wc = J["pelvis"] + Rp @ (np.array([0, 0, 1.45]) * s)
    fp = Rp @ np.array([0, -1.0, 0])
    for x in np.linspace(-1.35, 1.35, 9):
        q = f.surface_point(wc - up * 0.75 + Rp @ np.array([x, 0, 0]), fp, t_max=6.0)
        if q is not None:
            f.sub(Cone(q + up * 0.35, q - up * 0.55, 0.07, 0.03), k=0.03)
    # embroidered sprig on the apron pocket
    q = f.surface_point(wc - up * 2.15 + Rp @ np.array([-0.75, 0, 0]), fp, t_max=6.0)
    if q is not None:
        p0 = q + fp * 0.22 - up * 0.35
        f.sub(Cone(p0, p0 + up * 0.75, 0.05), k=0.02)
        for i, z in enumerate((0.2, 0.42, 0.62)):
            sg = 1 if i % 2 else -1
            f.sub(Ellipsoid(p0 + up * z + Rp @ np.array([sg * 0.17, 0, 0]), np.array([0.14, 0.08, 0.07]), _basis(fp, (sg * 1.0, 0, 0.6))), k=0.02)
    # ---- zigzag embroidery round the dress hem
    pel = J["pelvis"]
    prev = None
    for i, th in enumerate(np.linspace(0, 2 * math.pi, 73)):
        z = 3.7 + (0.35 if i % 2 else 0.0)
        q = f.surface_point((pel[0], pel[1] - 0.1, z), (math.sin(th), -math.cos(th), 0.0), t_max=7.0)
        if q is not None and prev is not None and np.linalg.norm(q - prev) < 1.0:
            f.sub(Cone(prev, q, 0.055), k=0.02)
        prev = q
    # ---- bronze sickle tucked behind the apron string at the back left
    a = math.radians(138)
    d = Rp @ np.array([math.sin(a), -math.cos(a), 0.0])
    q = f.surface_point(wc, d, t_max=8.0)
    if q is not None:
        tg = _n(np.cross(up, d))
        top = q + d * 0.32 + up * 0.55
        f.add(Cone(q + d * 0.3 - up * 1.9, top, config.r_haft(0.3), config.r_haft(0.34)), k=0.05)  # handle
        for z in (-1.5, -0.9):
            f.add(Torus(q + d * 0.3 + up * z, up, config.r_haft(0.3) - 0.02, rf(0.13)), k=0.03)  # grip bindings
        f.add(Sphere(q + d * 0.3 - up * 1.95, config.r_haft(0.36)), k=0.04)  # butt knob
        f.add(Torus(top - up * 0.05, up, config.r_haft(0.34), rf(0.16)), k=0.04)  # ferrule
        R0 = 1.15
        cen = top + tg * R0
        prev = None
        for i, b in enumerate(np.linspace(math.pi, math.radians(15), 9)):
            p_ = cen + tg * R0 * math.cos(b) + up * R0 * 1.05 * math.sin(b) + d * 0.05
            if prev is not None:
                w = 0.42 * (1 - i / 10) + 0.12
                f.add(FlatCone(prev, p_, w, max(w - 0.05, 0.1), config.fdm_pick(0.7, 1.05), side=_n(cen - p_), rr=0.15), k=0.05)
            prev = p_
    # ---- three corked vials hanging from the apron string at the front right
    for i, ang in enumerate((-28, -48, -66)):
        a = math.radians(ang)
        d = Rp @ np.array([math.sin(a), -math.cos(a), 0.0])
        q = f.surface_point(wc, d, t_max=8.0)
        if q is None:
            continue
        top = q + d * 0.45 - up * (0.45 + 0.15 * i)
        f.add(Torus(q + d * 0.2 - up * 0.05, _n(np.cross(up, d)), 0.3, rf(0.12)), k=0.03)  # loop over the string
        f.add(Cone(top + up * 0.35, top - up * 0.15, config.r_feature(0.32)), k=0.05)  # cork
        f.add(Cone(top - up * 0.2, top - up * 0.5, config.r_feature(0.31)), k=0.04)  # neck
        f.add(Torus(top - up * 0.22, up, 0.33, rf(0.1)), k=0.03)  # lip
        f.add(Cone(top - up * 0.7, top - up * 1.65, 0.52, 0.55), k=0.12)  # body
        f.add(Sphere(top - up * 1.65, 0.55), k=0.06)


def basket_extras(rim):
    """A cluster of berries and a trowel handle in the basket."""
    ops = []
    bc = rim + np.array([0.85, -0.55, 0.1])
    for i in range(7):
        a = 2 * math.pi * i / 7
        ops.append(("add", Sphere(bc + np.array([math.cos(a) * 0.38, math.sin(a) * 0.38, 0.12 * (i % 2)]), 0.3), 0.04))
    ops.append(("add", Sphere(bc + np.array([0, 0, 0.35]), 0.32), 0.04))
    h0 = rim + np.array([-0.3, 0.7, -0.4])
    h1 = h0 + _n((-0.15, 0.75, 1.0)) * 2.4
    ops.append(("add", Cone(h0, h1, config.r_haft(0.32), config.r_haft(0.36)), 0.05))  # trowel handle
    ops.append(("add", Sphere(h1, config.r_haft(0.4)), 0.04))
    ops.append(("add", Torus(h0 + (h1 - h0) * 0.25, h1 - h0, config.r_haft(0.32), config.r_feature(0.14)), 0.03))  # ferrule
    return ops


def base_extras(H):
    """Stone mortar with a pestle; a snail."""
    ops = []
    mc = np.array([-5.6, -5.3, H - 0.05])
    ops.append(("add", Inter(Cone(mc, mc + np.array([0, 0, 1.3]), 1.05, 1.25), Plane(mc + np.array([0, 0, 1.3]), (0, 0, 1.0)), 0.05), 0.15))  # bowl
    ops.append(("add", Torus(mc + np.array([0, 0, 1.3]), (0, 0, 1.0), 1.05, config.fdm_pick(0.28, 0.45)), 0.08))  # rim
    ops.append(("sub", Sphere(mc + np.array([0, 0, config.fdm_pick(1.55, 1.7)]), config.fdm_pick(0.72, 0.6)), 0.06))  # hollow
    ops.append(("add", Cone(mc + np.array([0.2, 0.1, 0.95]), mc + np.array([1.2, 0.85, 2.7]), config.fdm_pick(0.42, 0.55), config.fdm_pick(0.33, 0.5)), 0.06))  # pestle
    ops.append(("add", Sphere(mc + np.array([0.2, 0.1, 0.9]), 0.46), 0.05))
    sc = np.array([6.6, -4.0, H + 0.2])
    fw = _n(np.array([-0.6, -0.8, 0.0]))
    sd = np.array([-fw[1], fw[0], 0.0])
    ops.append(("add", Ellipsoid(sc + fw * 0.3, np.array([0.38, 1.25, 0.32]), _basis((0, 0, 1.0), fw)), 0.1))  # foot
    ops.append(("add", Cone(sc + fw * 1.25 + np.array([0, 0, 0.15]), sc + fw * 1.45 + np.array([0, 0, 0.6]), config.r_feature(0.3)), 0.06))  # head
    for sg in (-1, 1):
        ops.append(("add", Cone(sc + fw * 1.45 + np.array([0, 0, 0.6]), sc + fw * 1.75 + sd * sg * 0.3 + np.array([0, 0, 1.05]), config.r_feature(0.15)), 0.04))  # eye stalks
    for i in range(10):  # shell: spheres winding inward along a spiral standing on the foot
        t = i / 9
        ang = 2 * math.pi * 1.4 * t
        rr = max(0.62 * (1 - 0.65 * t), config.fdm_pick(0.0, 0.5))
        rad = 0.55 * (1 - 0.8 * t)
        ops.append(("add", Sphere(sc - fw * 0.15 + fw * rad * math.cos(ang) + np.array([0, 0, 0.75 + rad * math.sin(ang)]) + sd * 0.12 * t, rr), 0.12))
    return ops


def measure_height(m):
    """Crown of the skull above the base top (the headscarf rises about 0.4 mm above it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/herbalist.py",
#  "items": [
#   {"id": "detail:herbalist", "name": "Herbalist", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/herbalist.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["braid", "dress", "embroidery", "flower", "kerchief"],
#     "gear": ["apron", "basket", "herb bundle", "mortar and pestle", "sickle", "spectacles", "trowel", "vials"],
#     "pose": ["standing"],
#     "race": ["gnome"],
#     "role": ["herbalist"]}}
#  ]}
# ///

"""Hulder, Medium, 25 mm base: the seductive forest spirit of Norse (Scandinavian) folklore, beautiful from the front like a young farm woman, but with a cow's tail and a back hollow like a rotten tree, disguised under long clothing. She stands at the edge of a mountain pasture with long loose hair, one hand raised to beckon, a wooden milk pail on her other arm, her tufted cow's tail peeking out under the hem of her skirt and her back, seen from behind, hollowed like an old trunk.

Built here:
- A slender young woman on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`) with the
  soft face of `priestess.face_ops`; right hand raised beckoning, left forearm bent with the pail.
- Clothes: a full ankle-length skirt and apron (`folk.Dress`, `folk.apron_ops`), a laced bodice over a
  blouse with short puffed sleeves.
- Long loose hair to mid-back, parted at the nape into two bunches that leave the back bare.
- The hollow back: a long cavity from the shoulder blades to the waist with vertical rotten-wood grooves and
  a ragged bark lip.
- A cow's tail out from under the back hem, along the ground, ending in a tufted brush.
- A stave milk pail with two hoops and a bail handle over the forearm.

Base (earth): mountain pasture with grass tufts, a tree stump behind her and a few small flowers.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Noise3, Sphere, field_from_ops
from detailed.canine import _basis, _n
from detailed.folk import Dress, Func, Torus, apron_ops
from detailed.human import Inter, Plane, add_strap, arm_ops, head_ops, solve_pose, surface_ring, torso_ops
from detailed.priestess import face_ops
from detailed.undead import Tube

META = {"name": "Hulder", "diam": 25.0, "size": "M", "height": 23.4, "color": (150, 128, 104)}
TAGS = {"category": "monster", "race": "hulder", "creature_type": "fey", "role": "forest temptress",
        "weapons": [], "gear": ["milk pail"], "armor": "none",
        "features": ["cow's tail", "hollow back like a tree", "long hair", "long skirt", "apron", "beckoning"],
        "pose": "standing, beckoning, pail on one arm"}
HEAD_TOP = None
SC = 0.77
CROWN = 23.2


def pose(H):
    g = H - 0.1
    za = g + 1.35 * SC
    p = {"scale": SC, "head_scale": 1.17, "pelvis": (0.0, -0.3, 0.0), "span_mul": 0.88, "arm_mul": 1.02,
         "head_rot": (5, 6, -12),
         "ankle": {-1: (-1.1, -0.5, za), 1: (1.1, -0.1, za)},
         "hand": {-1: (-4.7, -3.6, 0.0), 1: (4.9, -3.9, 0.0)},
         "elbow_pole": {-1: (-1.0, 0.2, -0.8), 1: (0.8, 0.8, -0.5)}}
    J = solve_pose(p)
    p["pelvis"] = (0.0, -0.3, H + CROWN - (J["crown"][2] - J["pelvis"][2]))
    J = solve_pose(p)
    p["hand"] = {-1: (-4.6, -3.0, float(J["head"][2]) - 1.6), 1: (4.9, -3.6, float(J["pelvis"][2]) + 3.0)}
    return p


def hand_ops(J, sx):
    """Slim hand: the right one raised, fingers curling back toward her; the left one relaxed over the pail."""
    rf = config.r_feature
    wr, hd = J[("wrist", sx)], J[("hand", sx)]
    if sx == -1:
        f = _n((-0.05, -0.15, 1.0))
        pn = _n((0.25, 1.0, 0.1))
    else:
        f = _n(hd - J[("elbow", sx)])
        pn = _n((-0.3, 0.0, -1.0))
    pn = _n(pn - f * (pn @ f))
    sd = np.cross(pn, f)
    pc = wr + f * 0.65
    ops = [("add", Ellipsoid(pc, (0.62, rf(0.34), 0.72), np.stack([sd, pn, f], 1)), 0.2),
           ("add", Cone(wr - f * 0.3, pc, 0.48, 0.45), 0.2)]
    for i in range(4):
        x = -0.48 + 0.32 * i
        curl = (0.15 + 0.3 * i) if sx == -1 else 0.35
        a = pc + sd * x + f * 0.5
        b = a + _n(f + pn * curl * 0.6) * 0.75
        c = b + _n(f * max(0.0, 1.0 - curl) + pn * (0.3 + curl)) * 0.65
        ops += [("add", Cone(a, b, rf(0.21), rf(0.19)), 0.05), ("add", Cone(b, c, rf(0.19), rf(0.17)), 0.04)]
    ops.append(("add", Cone(pc - sd * 0.5, pc - sd * 0.95 + f * 0.55 + pn * 0.45, rf(0.25), rf(0.2)), 0.1))
    return ops


def pail(f, c, top):
    """Stave milk pail with its rim at c (axis vertical); the bail rises over the forearm at `top`."""
    rf = config.r_feature
    up = np.array([0, 0, 1.0])
    hgt, r0, r1 = 3.4, 1.35, 1.7
    bot = c - up * hgt

    def body(X, Y, Z):
        r = np.hypot(X - c[0], Y - c[1])
        t = np.clip((Z - bot[2]) / hgt, 0.0, 1.0)
        a = np.arctan2(Y - c[1], X - c[0])
        groove = 0.16 * np.clip(1.0 - np.abs(np.sin(5.0 * a)) / 0.35, 0.0, 1.0)
        return np.maximum(r - (r0 + (r1 - r0) * t) + groove, np.maximum(bot[2] - Z, Z - c[2]))

    f.add(Func(body, bot - (2.0, 2.0, 0.2), c + (2.0, 2.0, 0.2)), k=0.05)
    wall = config.fdm_pick(0.5, 1.05)
    f.sub(Cone(c - up * 1.1, c + up * 0.6, r1 - wall - 0.12, r1 - wall), k=0.05)  # open top with milk inside
    for z in (0.55, hgt - 0.8):
        f.add(Torus(bot + up * z, up, r0 + (r1 - r0) * z / hgt + 0.02, rf(0.22)), k=0.03)
    f.add(Torus(c, up, r1 - 0.2, rf(0.28)), k=0.03)
    side = np.array([0, 1.0, 0])  # ears front and back: the bail runs across the forearm
    pts = [c - side * (r1 - 0.15) - up * 0.3, c - side * (r1 - 0.1) + up * 0.7,
           top - side * 0.65 + up * 0.15, top + up * 0.55, top + side * 0.65 + up * 0.15,
           c + side * (r1 - 0.1) + up * 0.7, c + side * (r1 - 0.15) - up * 0.3]
    f.add(Tube(pts, [rf(0.3)] * len(pts)), k=0.08)


def back_profile(f, x, zs, y0):
    """Outer back surface y at (x, z) for each z."""
    out = []
    for z in zs:
        p = f.surface_point(np.array([x, y0, z]), (0, 1.0, 0), t_max=9.0)
        out.append(p[1] if p is not None else np.nan)
    out = np.array(out, float)
    ok = ~np.isnan(out)
    if not ok.any():
        return np.full(len(zs), y0 + 1.6)
    return np.interp(zs, zs[ok], out[ok])


def hollow_back(f, cx, y0, z0, z1, seed):
    """A tree-like cavity in the back between heights z0 and z1: grooved rotten wood inside, ragged lip."""
    rf = config.r_feature
    zc, a, b = 0.5 * (z0 + z1), 1.55, 0.5 * (z1 - z0)
    zs = np.linspace(z0 - 0.8, z1 + 0.8, 40)
    yb = back_profile(f, cx, zs, y0)
    nz = Noise3(0.7, seed + 3)
    pitch, land = config.fdm_pick((0.95, 0.55), (1.7, 0.8))  # FDM: fewer, broader ribs

    def cav(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        wob = 0.18 * nz(X, Y * 0.3, Z)
        q = np.sqrt(((X - cx) / a) ** 2 + ((Z - zc) / b) ** 2)
        depth = 1.2 * np.clip(1.0 - q ** 4, 0.0, 1.0) ** 0.5
        ridge = 0.42 * np.clip(1.0 - np.abs(np.sin(math.pi * (X - cx) / pitch + 1.6 * nz(X * 0.4, 0 * Y, Z * 0.45))) / land,
                               0.0, 1.0)  # vertical ribs of sound wood left standing
        floor = np.interp(Z, zs, yb) - depth + ridge * (depth > 0.3) + 0.14 * nz(X * 2.2, Y * 2.2, Z * 1.1)
        return np.maximum((q - 1.0) * a + wob, floor - Y)

    lo = np.array([cx - a - 0.6, yb.min() - 2.0, z0 - 0.6])
    hi = np.array([cx + a + 0.6, yb.max() + 1.5, z1 + 0.6])
    f.sub(Func(cav, lo, hi), k=0.05)
    pts, rad = [], []
    rng = np.random.default_rng(seed + 4)
    for i, t in enumerate(np.linspace(0, 2 * math.pi, 29)):
        x, z = cx + (a + 0.2) * math.sin(t), zc + (b + 0.15) * math.cos(t)
        y = back_profile(f, x, np.array([z, z + 0.01]), y0)[0]
        pts.append(np.array([x, y - 0.08, z]))
        rad.append(rf(0.3) * rng.uniform(0.95, 1.3))
    pts[-1], rad[-1] = pts[0], rad[0]
    for p0, p1, r0, r1 in zip(pts[:-1], pts[1:], rad[:-1], rad[1:]):
        f.add(Cone(p0, p1, r0, r1), k=0.12)


def build(seed=2111):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    J = solve_pose(pose(H))
    s, hs, Rh = J["s"], J["hs"], J["Rh"]
    pel, chest = J["pelvis"], J["chest"]
    Pc = lambda q: chest + np.asarray(q, float) * s  # noqa: E731
    up = np.array([0, 0, 1.0])
    fwd = np.array([0, -1.0, 0])
    ops = torso_ops(J, belly=-0.4, chest_mul=0.92)
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(Pc((sx * 1.35, -1.5, 0.35)), np.array([1.3, 1.1, 1.15]) * s), 0.5))
        ops += arm_ops(J, sx, sleeve=0.85, bare_forearm=True)
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.8)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 27.0), config.vox(config.fdm_pick(0.09, 0.1)))
    face = hb[:2] + [("add", Ellipsoid(P((0, -1.65, -1.75)), np.array([0.55, 0.5, 0.48]) * hs, Rh), 0.4)]  # soft jaw
    f.apply_ops(ops + face)
    for op, q, k in hd + face_ops(J, P):
        f.apply(q, op, k)
    # ---- long full skirt to the ground, apron
    waist = pel + up * 1.3 * s
    skirt = Dress((0.0, pel[1], 0), 2.55 * s, 2.1 * s, waist[2] + 0.3, H - 0.25, flare=0.21, folds=(0.3, 13),
                  hem_amp=0.08, bead=0.3, seed=seed, back_bulge=0.7)
    f.add(skirt, k=0.35)
    for op, q, k in apron_ops(skirt, 1.75, waist[2] - 0.1, H + 3.6, pel[1] - 0.5, t=config.fdm_min(0.38, 0.55)):
        f.apply(q, op, k)
    # ---- laced bodice
    bod = Ellipsoid(Pc((0, -0.15, -1.4)), np.array([3.15, 2.3, 3.1]) * s)
    f.add(Inter(Inter(bod, Plane(Pc((0, 0, 0.45)), up), 0.1), Plane(waist - up * 0.4, -up), 0.1), k=0.15)
    lace = []
    for z in np.linspace(-3.0, 0.0, 4):
        row = [f.surface_point(Pc((sx * 0.55, 0, z)), fwd, t_max=6.0) for sx in (-1, 1)]
        if all(q is not None for q in row):
            lace.append(row)
    for (a0, a1), (b0, b1) in zip(lace[:-1], lace[1:]):
        f.add(Cone(a0, b1, rf(0.16)), k=0.03)
        f.add(Cone(a1, b0, rf(0.16)), k=0.03)
    ring = surface_ring(f, waist, up, fwd, 0.3, n=40, out=0.03)
    add_strap(f, ring, waist, config.fdm_min(0.7, 1.15), config.fdm_min(0.45, 1.0), k=0.1)
    nk = surface_ring(f, J["neck"] - up * 0.85 * s, _n(up - fwd * 0.35), fwd, 0.3, n=30, out=0.0, t_max=6.0)
    for a_, b_ in zip(nk, nk[1:] + nk[:1]):
        if np.linalg.norm(b_ - a_) < 1.5:
            f.add(Cone(a_, b_, rf(0.24)), k=0.08)  # neckline of the blouse
    for sx in (-1, 1):  # short puffed sleeves
        sh, el = J[("sh", sx)], J[("elbow", sx)]
        au = _n(el - sh)
        f.add(Ellipsoid(sh + au * 1.2 * s, np.array([1.6, 1.6, 2.0]) * s, _basis(au, up)), k=0.3)
        f.add(Torus(sh + au * 2.9 * s, au, 0.95 * s, rf(0.28)), k=0.08)
    # ---- the hollow back (between the shoulder blades and just below the waist)
    y0 = float(pel[1])
    z1 = float(chest[2]) + 2.0
    hollow_back(f, 0.0, y0, z1 - 6.8, z1, seed)
    # ---- long loose hair, parted at the nape round the hollow
    cap = Ellipsoid(P((0, 0.3, 0.45)), np.array([2.15, 2.4, 2.15]) * hs, Rh)
    f.add(Inter(cap, Plane(P((0, -1.0, 1.05)), _n(Rh @ np.array([0, -1.0, 0.7]))), 0.3), k=0.25)  # high hairline
    nape = Ellipsoid(P((0, 0.55, -0.45)), np.array([2.1, 2.2, 1.9]) * hs, Rh)
    f.add(Inter(nape, Plane(P((0, -0.1, 0)), _n(Rh @ np.array([0, -1.0, 0]))), 0.2), k=0.3)
    f.sub(Cone(P((0, -1.9, 2.3)), P((0, 1.6, 2.6)), 0.14, 0.14), k=0.04)  # centre parting
    def lock(pts, rad, out, k):
        """A wavy lock along pts with a strand groove pressed along its outer face."""
        fine, fr = [pts[0]], [rad[0]]
        for i, (a_, b_) in enumerate(zip(pts[:-1], pts[1:])):
            mid = (a_ + b_) / 2 + np.array([0.18 * (-1) ** i, 0, 0])
            fine += [mid, b_]
            fr += [(rad[i] + rad[i + 1]) / 2, rad[i + 1]]
        f.add(Tube(fine, fr), k=k)
        for a_, b_, r_ in zip(fine[1:-1], fine[2:], fr[1:]):
            f.sub(Cone(a_ + out * (r_ + 0.06), b_ + out * (r_ + 0.04), 0.12, 0.1), k=0.05)

    for sx in (-1, 1):
        # a soft curtain of hair from the side of the head to the shoulder
        f.add(Cone(P((sx * 1.6, 0.5, 0.2)), np.array([sx * 2.2, y0 + 0.6, chest[2] + 2.2]), 0.9 * hs, 0.75), k=0.5)
        for j, (x, zend) in enumerate(((2.3, -2.7), (2.95, -1.8), (3.35, -0.6))):  # back bunches
            pts = [P((sx * (0.9 + 0.35 * j), 1.85 - 0.45 * j, 0.5 - 0.25 * j))]
            for z, xx in ((chest[2] + 2.0, x - 0.2), (chest[2] + 0.4, x + 0.1), (chest[2] + zend, x - 0.1)):
                y = back_profile(f, sx * xx, np.array([z, z + 0.01]), y0)[0]
                pts.append(np.array([sx * (xx + rng.uniform(-0.1, 0.1)), y + 0.05, z]))
            lock(pts, [0.7, 0.68, 0.6, rf(0.3)], np.array([0, 1.0, 0]), 0.45)
        for j in range(2):  # locks framing the face, falling over the shoulders to the front
            sh = J[("sh", sx)]
            r0 = P((sx * (1.6 + 0.25 * j), -0.75 + 0.5 * j, 0.55))
            q1 = P((sx * (1.95 + 0.3 * j), -0.65 + 0.4 * j, -1.2))
            z = chest[2] + 0.6 - 0.9 * j
            x = sx * (1.55 + 0.7 * j)
            y = f.surface_point(np.array([x, y0, z]), fwd, t_max=8.0)[1]
            q2 = np.array([sx * (1.95 + 0.45 * j), min(y, sh[1] - 0.9) + 0.25, sh[2] + 0.4])
            q3 = np.array([x, y - 0.05, z])
            lock([r0, q1, q2, q3], [0.45, 0.55, 0.5, rf(0.3)], np.array([0, -1.0, 0]), 0.35)
    for sx in (-1, 1):  # strand grooves over the crown
        for a in (0.4, 0.95, 1.5):
            pts = [f.surface_point(J["head"], _n(Rh @ np.array([sx * math.sin(a * t), 0.9 * t - 0.45, 1.0 - 0.7 * t])), t_max=5.0)
                   for t in np.linspace(0.15, 1.0, 7)]
            for a_, b_ in zip(pts[:-1], pts[1:]):
                if a_ is not None and b_ is not None and np.linalg.norm(b_ - a_) < 1.4:
                    f.sub(Cone(a_, b_, 0.07), k=0.04)
    # ---- arms: beckoning hand and the pail
    for sx in (-1, 1):
        for op, q, k in hand_ops(J, sx):
            f.apply(q, op, k)
    el, wr = J[("elbow", 1)], J[("wrist", 1)]
    over = el + (wr - el) * 0.62
    pail(f, np.array([over[0] + 0.35, over[1], over[2] - 2.3]), over + up * 0.3)
    # ---- cow's tail: out from under the back hem, along the ground, up to a tufted brush
    rt = config.r_haft(0.5)
    back = pel[1] + 2.1 * s + 0.21 * (waist[2] - H) + 0.6
    tail = [np.array(p, float) for p in ((0.2, back - 2.0, H + 2.6), (0.6, back + 0.4, H + 0.55),
                                         (2.2, back + 2.0, H + 0.4), (4.6, back + 1.9, H + 0.5),
                                         (6.4, back + 0.4, H + 1.2), (7.1, back - 1.0, H + 2.6))]
    f.add(Tube(tail, [rt + 0.15, rt + 0.1, rt, rt, rt, rt]), k=0.2)
    e, ax = tail[-1], _n((0.25, -0.65, 1.0))
    M = _basis(ax, (1.0, 0, 0))
    f.add(Ellipsoid(e + ax * 1.3, (0.95, 0.95, 1.7), M), k=0.3)
    for j in range(7):
        a = 2 * math.pi * j / 7
        d = M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a)
        f.add(Tube([e + ax * 0.2 + d * 0.35, e + ax * 1.3 + d * 0.9, e + ax * (2.9 + 0.4 * (j % 3)) + d * 0.2],
                   [rf(0.34), rf(0.36), rf(0.2)]), k=0.08)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point(J["head"], (0, 0, 1), t_max=5.0)
    HEAD_TOP = float(top[2] - H) if top is not None else float(J["crown"][2] - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    # ---- pasture: a tree stump behind her, grass tufts, small flowers
    n1 = Noise3(0.5, seed + 1)
    st = np.array([-5.6, 5.8, H - 0.3])

    def stump(X, Y, Z):
        a = np.arctan2(Y - st[1], X - st[0])
        t = np.clip((Z - H) / 3.6, 0.0, 1.0)
        r = 2.2 - 0.45 * t + 0.6 * (1 - t) ** 3 * np.cos(5 * a) + 0.16 * np.abs(np.sin(7 * a + n1(X, Y, Z * 0.3)))
        topz = H + 3.5 + 0.3 * n1(X * 0.8, Y * 0.8, 0 * Z)
        return np.maximum(np.hypot(X - st[0], Y - st[1]) - r, np.maximum(st[2] - Z, Z - topz)) * 0.8

    g = [("add", Func(stump, st - (3.2, 3.2, 0.1), st + (3.2, 3.2, 5.0)), 0.0),
         ("sub", Torus(np.array([st[0], st[1], H + 3.95]), (0, 0, 1.0), 0.9, 0.3), 0.1)]
    for x, y in ((-7.8, -3.2), (-5.0, -8.2), (6.4, -7.0), (8.6, -1.6), (-9.0, 1.4), (2.6, 9.6), (-1.4, 9.0), (8.2, 4.8)):
        for j in range(6):
            b = np.array([x + 0.45 * math.cos(j * 1.05), y + 0.45 * math.sin(j * 1.05), H - 0.1])
            tip = b + np.array([0.8 * math.cos(j * 1.05) + rng.uniform(-0.2, 0.2), 0.8 * math.sin(j * 1.05),
                                rng.uniform(1.4, 2.5)])
            g.append(("add", Cone(b, tip, rf(0.36), rf(0.18)), 0.1))
    for x, y in ((4.6, -8.8), (-8.2, -5.8), (-2.2, -9.4), (9.4, 1.6)):
        q = np.array([x, y, H + 0.55])
        g.append(("add", Cone(q - (0, 0, 0.6), q, rf(0.3), rf(0.3)), 0.05))
        for j in range(5):
            a = 2 * math.pi * j / 5
            g.append(("add", Ellipsoid(q + (0.55 * math.cos(a), 0.55 * math.sin(a), 0.1), (0.42, 0.42, rf(0.25))), 0.05))
        g.append(("add", Sphere(q + (0, 0, 0.3), 0.35), 0.05))
    ground = field_from_ops(g, config.vox(0.1), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.2)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hulder.py",
#  "items": [
#   {"id": "detail:hulder", "name": "Hulder", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 23.4, "preview": "dnd-minis/previews/detail/hulder.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest", "hills"],
#     "features": ["apron", "beckoning", "cow's tail", "hollow back like a tree", "long hair", "long skirt"],
#     "gear": ["milk pail"],
#     "origin": ["norse"],
#     "pose": ["standing, beckoning, pail on one arm"],
#     "race": ["hulder"],
#     "role": ["forest temptress"]}}
#  ]}
# ///

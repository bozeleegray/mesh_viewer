"""Ultroloth, Medium, 25 mm base: a faceless yugoloth general hovering over the ground it has just bought.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`), gaunt and long, under a narrow pleated robe with a
sigil-cut tabard and a heavy cloak whose torn train is the only thing that touches the ground. Head built here: a tall
smooth skull with no nose, mouth or ears, only two great slanted, lidless eyes, framed by a standing collar.

Hands: the right hand wields the mercurial whip, a lash of quicksilver that loops behind the figure and round to the
front, where it pools on the ground; the left hand is raised, palm out, for the hypnotic gaze.

Base (rocky): a stunned soldier's dropped shield, sword and helmet, a burst purse of coins and jagged slag.

Ultroloth has no stat block in SRD 5.1 or 5.2, so the base carries the name only. The sculpt is original.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold, OpType

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, OpList, Sphere, rot_matrix, smax
from detailed.arcanaloth import _sleeve
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import Blade, Diff, Plane, arm_ops, fist_ops, solve_pose, torso_ops
from detailed.undead import Tube, spline

META = {"name": "Ultroloth", "diam": 25.0, "size": "M", "height": 32.6, "color": (112, 116, 134)}
TAGS = {"category": "monster", "race": "yugoloth", "creature_type": "fiend", "role": "yugoloth general",
        "weapons": ["whip", "spells"], "gear": ["robes", "cloak", "tabard", "coins", "shield", "sword", "helmet"], "armor": "none",
        "features": ["featureless face", "huge eyes", "tall skull", "standing collar", "quicksilver whip", "hovering"],
        "pose": "hovering, whip looped round it, left palm raised"}
HEAD_TOP = None


def _polar(X, Y, Z, c, trail, q):
    x, y = X - c[0], Y - c[1] - trail * q ** 2
    return np.arctan2(x, -y), np.sqrt(x * x + y * y)


def _ell(th, a, b):
    return 1 / np.sqrt((np.sin(th) / a) ** 2 + (np.cos(th) / b) ** 2)


def _robe(c, z_top, z_hem):
    """Narrow pleated robe, its torn hem hanging clear of the ground; the underside is a cone, so it needs no flat bridge."""
    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        q = np.clip((z_top - Z) / (z_top - z_hem), 0, 1.1)
        th, r = _polar(X, Y, Z, c, 0.5, q)
        w = np.clip(q * 3, 0, 1)
        pleat = 0.3 * (np.abs(np.sin(7 * th + 0.5 * np.sin(4 * q))) ** 0.7 - 0.6) * w
        ro = _ell(th, 2.55, 2.1) + 1.25 * q ** 1.3 + pleat
        hem = z_hem + 0.7 * np.sin(5 * th + 0.6) + 0.25 * np.sin(9 * th)
        under = hem + np.clip(1.1 * (ro - r - config.fdm_pick(0.9, 1.3)), 0, 3.0)       # blunt lip
        return smax((r - ro) * 0.85, np.maximum((under - Z) * 0.65, Z - z_top), 0.15)
    return Func(fn, (c[0] - 5.5, c[1] - 5.5, z_hem - 1.5), (c[0] + 5.5, c[1] + 6, z_top + 0.1))


def _cloak(c, z_top, H):
    """Heavy cloak behind the arms, solid to the robe: it falls in deep folds and sweeps back to a train on the ground."""
    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        q = np.clip((z_top - Z) / (z_top - H), 0, 1.02)
        th, r = _polar(X, Y, Z, c, 1.7, q)
        cap = 1 - np.exp(-np.clip(z_top - Z, 0, None) / 0.8)
        fold = 0.95 * (np.abs(np.sin(4.5 * th + 0.35 * np.sin(5 * q))) ** 0.8 - 0.55) * np.clip(q * 2.2, 0, 1)
        ro = _ell(th, 2.0 + 2.5 * cap + 1.2 * q, 1.6 + 1.3 * cap + 1.7 * q ** 1.4 + 0.9 * q ** 6) + fold
        side = np.abs(th)
        gap = 1.72 - 0.55 * (1 - (1 - np.clip(q, 0, 1)) ** 2) + 0.07 * np.sin(9 * q)
        edge = (gap - side) * np.maximum(r, 1.0)
        ro = ro + 0.3 * np.clip((0.85 + edge) / 0.25, 0, 1)                       # rolled border down the front edges
        back = np.clip((side - 1.3) / 1.2, 0, 1)
        hem = H - 0.6 + 4.2 * (1 - back) ** 1.4 + (0.6 * np.sin(7 * th) + 0.25 * np.sin(11 * th + 1)) * (1 - 0.6 * back)
        under = hem + np.clip(1.0 * (ro - r - config.fdm_pick(1.0, 1.4)), 0, 2.6) * (1 - 0.6 * back)
        return smax(smax((r - ro) * 0.8, edge * 0.9, config.fdm_pick(0.6, 1.1)), np.maximum((under - Z) * 0.65, Z - z_top), 0.2)
    return Func(fn, (c[0] - 8, c[1] - 6, H - 0.6), (c[0] + 8, c[1] + 9.5, z_top + 0.1))


def _collar(o, R, t):
    """Standing collar: a flaring shell open at the front, its top edge rising to a point at each side and at the back."""
    def fn(X, Y, Z):
        d = [X - o[0], Y - o[1], Z - o[2]]
        x, y, z = (sum(R[i, j] * d[i] for i in range(3)) for j in range(3))
        th = np.arctan2(x, -y)
        r = np.sqrt(x * x + y * y)
        u = np.clip(z / 5.0, -0.3, 1.2)
        rs = _ell(th, 2.15, 1.85) + 1.7 * np.clip(u, 0, None) ** 1.3
        top = 3.3 + 1.7 * np.abs(np.cos(1.5 * (np.abs(th) - math.pi))) ** 1.5
        rib = 0.16 * np.clip((0.3 - np.abs(np.sin(4.5 * th))) / 0.2, 0, 1)
        sh = (np.abs(r - rs) - t / 2 - rib) * 0.88
        return smax(smax(sh, (0.95 + 0.1 * z - np.abs(th)) * np.maximum(r, 0.5), 0.25), np.maximum((z - top) * 0.8, -1.4 - z), 0.25)
    return Func(fn, o - 6, o + 6.5)


def _head_ops(P, Rh, hs):
    """Tall smooth skull narrowing to a small chin; -y is the face."""
    E = lambda q, r, R=None: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh if R is None else Rh @ R)  # noqa: E731
    ops = [("add", E((0, 0.35, 1.0), (1.9, 2.15, 2.3)), 0.0),
           ("add", E((0, 1.0, 1.9), (1.55, 1.7, 1.9), rot_matrix(-25, 0, 0)), 0.8),     # skull drawn up and back
           ("add", E((0, -0.45, -0.7), (1.2, 1.25, 1.7)), 0.8),                           # long blank face
           ("add", E((0, -0.95, -1.75), (0.6, 0.6, 0.6)), 0.5)]                           # chin
    for s in (-1, 1):
        ops += [("add", E((s * 1.15, -0.75, -0.35), (0.5, 0.7, 0.45)), 0.5),              # cheekbone
                ("sub", E((s * 1.2, -0.75, -1.35), (0.35, 0.8, 0.7), rot_matrix(0, s * 15, 0)), 0.4)]
        M = rot_matrix(0, 0, s * 30) @ rot_matrix(-6, s * 32, 0)                          # slanted, turned to the side
        c = np.array([s * 0.98, -1.42, 0.5])
        ops += [("add", E(c, (0.95, 0.5, 1.5), M), 0.2), ("sub", E(c + M @ (0, -0.42, 0), (0.8, 0.42, 1.32), M), 0.05),
                ("add", E(c + M @ (0, 0.03, 0), (0.7, 0.62, 1.2), M), 0.03)]              # smooth, lidless opal
        if not config.FDM:                                                                 # veins over the temples
            for pts in ([(1.5, -0.7, 1.7), (1.75, 0.1, 2.2), (1.45, 0.8, 3.0), (0.9, 1.0, 3.6)], [(1.75, 0.1, 2.2), (1.95, 0.8, 1.9), (1.7, 1.7, 2.1)]):
                ln = spline([P((s * x, y, z)) for x, y, z in pts], 6)
                ops.append(("vein", ln, 0.2))
    return ops


def _lash(H, grip, ax):
    """Centre line of the whip: out of the handle, up behind the head, round the left side and down to a coil in front."""
    V = lambda x, y, z: np.array([x, y, H + z])  # noqa: E731
    pts = [grip + ax * 2.6, grip + ax * 5.0, V(-9.3, 1.6, 30.0), V(-6.6, 6.6, 31.6), V(-1.0, 9.6, 28.4), V(5.2, 9.0, 22.4), V(9.6, 4.6, 16.2),
           V(10.5, -1.2, 10.6), V(8.0, -6.3, 6.2), V(3.2, -9.0, 3.0), V(-1.2, -9.2, 1.0)]
    pts += [V(-2.4 + 2.2 * math.cos(a), -7.2 + 1.9 * math.sin(a), 0.65) for a in np.radians((-120, -170, -230, -290, -345))]
    return np.array(spline(pts, 10))


def _ground_ops(H, seed):
    """Dropped arms, coins and slag."""
    pick, rf = config.fdm_pick, config.r_feature
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    g = []
    # round shield, lying tilted on a rock at the right
    S = Local(V(-7.7, 1.2, 1.7), rot_matrix(0, -30, 0) @ rot_matrix(14, 0, 0))
    g += [("add", Ellipsoid(V(-9.0, 1.4, 0.4), (1.9, 2.4, 1.6)), 0.0),
          ("add", Diff(S.ell((0, 0, -1.2), (3.6, 3.6, 2.0)), Plane(S.p((0, 0, -0.35)), S.R @ np.array([0, 0, 1.0])), 0.05), 0.05),
          ("add", Torus(S.p((0, 0, -0.1)), S.R[:, 2], 2.95, pick(0.36, 0.5)), 0.05), ("add", S.sphere((0, 0, 0.55), 0.85), 0.1)]
    for i in range(8):
        a = math.pi * i / 4
        g.append(("add", S.sphere((2.2 * math.cos(a), 2.2 * math.sin(a), 0.38), rf(0.3)), 0.04))
    # sword, flat on the ground at the front left
    a, d = V(9.4, -3.0, 0.65), _n([-0.62, -0.78, 0.0])
    sd = np.array([-d[1], d[0], 0])
    q = V(3.6, -10.2, 0.62)
    g += [("add", Blade([a, a + (q - a) * 0.72, q], [0.72, 0.62, pick(0.2, 0.5)], pick(0.75, 1.2), (0, 0, 1)), 0.0),
          ("add", Cone(a - sd * 1.6, a + sd * 1.6, pick(0.42, 0.52)), 0.05), ("add", Cone(a, a - d * 1.7, pick(0.4, 0.5)), 0.04),
          ("add", Sphere(a - d * 2.0, 0.62), 0.04), ("sub", Cone(a + d * 0.6 + (0, 0, 0.5), a + d * 5 + (0, 0, 0.5), 0.2), 0.03)]
    # helmet on its side at the left
    h = Local(V(8.0, 2.6, 1.55), rot_matrix(0, 0, 35) @ rot_matrix(-62, 14, 0))
    dome = Diff(h.ell((0, 0, 0), (1.95, 2.15, 2.3)), Plane(h.p((0, 0, -0.75)), h.R @ np.array([0, 0, 1.0])), 0.05)
    hollow = h.ell((0, 0, -0.6), (1.2, 1.4, 1.3))
    g += [("add", Diff(dome, hollow, 0.08), 0.0),
          ("add", Diff(Torus(h.p((0, 0, -0.65)), h.R[:, 2], 1.95, pick(0.4, 0.52)), hollow, 0.05), 0.05),
          ("add", Tube([h.p((0, 2.1 * math.sin(t), 0.1 + 2.25 * math.cos(t))) for t in np.linspace(-1.35, 1.35, 12)], [pick(0.32, 0.45)] * 12), 0.08)]
    # purse and coins at the front right
    p = V(-7.8, -5.6, 0.9)
    g += [("add", Ellipsoid(p, (1.7, 1.5, 1.15)), 0.0), ("add", Cone(p + (0.9, -0.6, 0.35), p + (2.0, -1.3, 0.25), 0.55, 0.85), 0.25),
          ("sub", Cone(p + (2.1, -1.35, 0.25), p + (3.2, -2.0, 0.1), 0.22, 0.42), 0.06), ("add", Torus(p + (1.25, -0.8, 0.33), _n([1.0, -0.65, 0]), 0.6, pick(0.25, 0.34)), 0.05)]
    rng = np.random.default_rng(seed)
    for x, y, z, t in ((-5.2, -7.9, 0.5, 8), (-6.4, -8.4, 0.5, -10), (-4.9, -9.2, 0.45, 6), (-6.0, -7.4, 0.8, 24), (-7.9, -7.9, 0.45, 9), (-9.6, -4.0, 0.5, 14), (-2.5, -7.2, 0.75, 5)):
        C = Local(V(x, y, z), rot_matrix(t, rng.uniform(-10, 10), 0))
        r = 0.85
        g.append(("add", Func(lambda X, Y, Q, C=C, r=r: _disc(X, Y, Q, C, r, pick(0.3, 0.5)), C.c - 1.2, C.c + 1.2), 0.03))
        if not config.FDM:
            g.append(("sub", Torus(C.p((0, 0, 0.32)), C.R[:, 2], 0.52, 0.09), 0.02))
    # slag spikes at the back and sides
    for x, y, h1, r, lx, ly in ((-6.2, 7.2, 4.2, 1.5, -0.6, 0.4), (-8.0, 5.4, 2.5, 1.3, -0.7, 0.1), (-4.2, 9.2, 2.2, 1.2, -0.2, 0.5),
                                (6.6, 7.6, 3.4, 1.5, 0.5, 0.5), (8.4, 5.8, 1.9, 1.1, 0.4, 0.2)):
        g.append(("add", _spike(V(x, y, -0.4), V(x + lx, y + ly, h1), r, pick(0.35, 0.55), rng.uniform(0, 6)), 0.15))
    return g


def _disc(X, Y, Z, C, r, t):
    d = [X - C.c[0], Y - C.c[1], Z - C.c[2]]
    x, y, z = (sum(C.R[i, j] * d[i] for i in range(3)) for j in range(3))
    return smax(np.sqrt(x * x + y * y) - r, np.abs(z) - t, 0.08)


def _spike(a, b, ra, rb, ph):
    """Five-sided splinter of slag."""
    def fn(X, Y, Z):
        u = np.clip((Z - a[2]) / (b[2] - a[2]), 0, 1)
        x, y = X - a[0] - (b[0] - a[0]) * u, Y - a[1] - (b[1] - a[1]) * u
        d = None
        for i in range(5):
            t = ph + 2 * math.pi * i / 5 + 0.35 * math.sin(3 * i)
            v = x * math.cos(t) + y * math.sin(t)
            d = v if d is None else np.maximum(d, v)
        return np.maximum((d - (ra + (rb - ra) * u)) * 0.85, np.maximum(Z - b[2], a[2] - Z))
    e = ra * 1.6
    return Func(fn, np.minimum(a, b) - (e, e, 0), np.maximum(a, b) + (e, e, 0.05))


def build(seed=1170):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    pick, vox, rf = config.fdm_pick, config.vox, config.r_feature
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    grip, ax = V(-8.0, -3.4, 22.6), _n([-0.12, 0.28, 0.95])
    palm = V(6.3, -5.2, 23.6)
    J = solve_pose({"scale": 0.95, "pelvis": V(0, 0.6, 16.6), "pelvis_rot": (0, 0, 0), "chest_rot": (3, 0, 6), "head_rot": (7, 0, -6),
                    "span_mul": 0.9, "head_scale": 1.14, "arm_mul": 1.1, "torso_mul": 1.04,
                    "ankle": {-1: V(-1.1, 0.4, 3.6), 1: V(1.1, 0.9, 4.4)}, "hand": {-1: grip + (0.4, 0.5, -0.2), 1: palm},
                    "elbow_pole": {-1: (-0.6, 0.5, -0.9), 1: (0.8, 0.3, -0.9)}})
    s, Rc, Rh, hs = J["s"], J["Rc"], J["Rh"], J["hs"]
    pel, neck = np.asarray(J["pelvis"], float), J["neck"]
    waist = pel + (0, -0.05, 1.7)
    f = Field((-R_b, -R_b, H - 0.7), (R_b, R_b, H + 34.5), vox(0.118))
    # ---- body, robe, cloak
    ops = [("add", _robe(pel[:2], waist[2], H + 4.6), 0.0)] + [o for i, o in enumerate(torso_ops(J, chest_mul=0.86)) if i not in (5, 8)]  # no pectorals: a flat, gaunt chest
    ops += [("add", _cloak((0, 0.75), neck[2] - 0.2, H), 0.25)]
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.98) + _sleeve(J[("elbow", sx)], J[("wrist", sx)], 3.3)
    # ---- feet hanging slack under the hem
    for sx, y, z in ((-1, 0.2, 3.7), (1, 0.8, 4.4)):
        a = V(sx * 1.15, y, z)
        ops += [("add", Cone(a + (0, 0, 3.2), a, 0.85, 0.68), 0.15), ("add", Cone(a, a + (sx * 0.1, -0.75, -1.1), 0.7, 0.62), 0.2)]
        for u in (-0.42, 0, 0.42):
            b = a + (sx * 0.1 + u, -0.95, -1.35)
            ops.append(("add", Cone(b, b + (u * 0.35, -0.35, -1.0), rf(0.33), rf(0.3)), 0.1))
    f.apply_ops(ops)
    # ---- belt, tabard with cut sigils
    det = [("add", Torus(waist + (0, 0, z), (0, 0, 1.0), 2.3, r), 0.12) for z, r in ((0.35, 0.36), (-0.3, 0.46))]
    cl = []
    for z in np.linspace(waist[2] - 0.5, H + 6.2, 14):
        p = f.surface_point((pel[0], pel[1], z), (0, -1.0, 0), t_max=8.0)
        if p is not None:
            cl.append(p)
    co_y = np.polyfit([p[2] for p in cl], [p[1] for p in cl], 2)
    z1, z0, th = cl[0][2] + 0.3, cl[-1][2], pick(0.42, 0.57)
    cl = [np.array([pel[0], np.polyval(co_y, p[2]), p[2]]) for p in cl]

    def tabard(X, Y, Z):                                                       # one panel with a raised border and a pointed foot
        x = np.abs(X - pel[0])
        w = np.minimum(0.95 + 0.4 * (z1 - Z) / (z1 - z0), (Z - (z0 - 1.5)) * 0.9)
        lip = pick(0.22, 0.12) * np.clip((x - w + 0.42) / 0.12, 0, 1)
        y = Y - np.polyval(co_y, Z)
        return smax(smax((x - w) * 0.8, Z - z1, 0.1), np.maximum(-y - th - lip, y - 0.7), 0.12)
    ym = np.polyval(co_y, np.linspace(z0 - 1.5, z1, 20))
    det.append(("add", Func(tabard, (pel[0] - 1.6, ym.min() - 0.9, z0 - 1.5), (pel[0] + 1.6, ym.max() + 0.8, z1)), 0.05))
    g = pick(0.15, 0.2)
    for i, kind in ((2, 0), (5, 1), (8, 2), (11, 0)):                          # sigils: eye, scales, spiral
        c = cl[i] + (0, -th, 0)
        if kind == 0:
            L = [[(-0.6, 0), (0, 0.42), (0.6, 0), (0, -0.42), (-0.6, 0)]]
        elif kind == 1:
            L = [[(0, 0.7), (0, -0.7)], [(-0.6, 0.35), (0.6, 0.35)], [(-0.6, 0.35), (-0.6, -0.2)], [(0.6, 0.35), (0.6, -0.2)]]
        else:
            L = [[(0.09 * a * math.cos(a), 0.09 * a * math.sin(a)) for a in np.linspace(1.0, 7.2, 14)]]
        for ln in L:
            det.append(("sub", Tube([c + (x, 0, z) for x, z in ln], [g] * len(ln)), 0.03))
    b = waist + (0, -2.5, 0)                                                    # buckle: a lidless eye
    det += [("add", Ellipsoid(b, (1.0, 0.5, 0.75)), 0.08), ("sub", Ellipsoid(b + (0, -0.55, 0), (0.65, 0.3, 0.42)), 0.04), ("add", Sphere(b + (0, -0.28, 0), 0.36), 0.02)]
    # ---- crossed lapels, collar and shoulder plates
    for sx in (1, -1):
        pts = []
        for t in np.linspace(0, 1, 12):
            o = neck + Rc @ np.array([0, 0.3, -0.7 - 5.4 * t])
            p = f.surface_point(o, Rc @ np.array([sx * (0.75 - 0.95 * t), -1.0, 0.25 * (1 - t)]), t_max=5.0)
            if p is not None:
                pts.append(p)
        u = np.linspace(0, 1, len(pts))
        co = np.polyfit(u, np.array(pts), 3)
        det.append(("add", Tube([np.array([np.polyval(co[:, k], v) for k in range(3)]) for v in np.linspace(0, 1, 24)], [0.46] * 24), 0.1))
        sh = J[("sh", sx)]
        for k, (dz, r) in enumerate(((0.75, 1.75), (0.0, 1.95))):                 # two lapped cloth-of-metal pauldrons
            R = Rc @ rot_matrix(0, sx * (18 + 16 * k), 0)
            det.append(("add", Diff(Ellipsoid(sh + R @ np.array([sx * 0.15, 0, dz - 0.35]), (r, r * 1.05, 1.15), R),
                                    Plane(sh + R @ np.array([0, 0, dz - 0.45]), R @ np.array([0, 0, 1.0])), 0.1), 0.06))
    det.append(("add", _collar(neck + Rc @ np.array([0, 0.15, -0.6]), Rc, pick(0.85, 1.15)), 0.2))
    det.append(("add", Torus(neck + Rc @ np.array([0, 0.1, -0.1]), Rc @ np.array([0, -0.25, 1.0]), 1.45, 0.5), 0.2))
    f.apply_ops(det)
    # ---- head
    C = neck + Rh @ np.array([0, -0.6, 3.0])
    P = lambda q: C + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    f.add(Cone(neck - (0, 0, 0.8), P((0, 0.2, -0.6)), 1.05, 0.9), 0.3)
    hd = _head_ops(P, Rh, hs)
    f.apply_ops([o for o in hd if o[0] != "vein"])
    for _, ln, r in (o for o in hd if o[0] == "vein"):                           # laid on the measured skull
        o = P((0, 0.5, 1.0))
        q = [f.surface_point(o, p - o, t_max=4.0) for p in ln]
        q = [p for p in q if p is not None]
        f.add(Tube(q, [r] * len(q)), 0.12)
    HEAD_TOP = float(P((0, 1.0, 3.8))[2] - H)
    # ---- raised left hand
    wr, el = J[("wrist", 1)], J[("elbow", 1)]
    fw = _n(wr - el)
    f.add(Cone(wr - fw * 2.0, wr + fw * 0.2, 0.75, 0.66), 0.15)
    ho = OpList()
    _hand(ho, wr, _n(fw * 0.35 + np.array([0.12, -0.1, 1.0])), _n([0.1, -1.0, -0.12]), s=1.3, spread=17.0, curl=9.0, talon=0.7)
    f.apply_ops(ho.ops)
    # ---- whip hand, handle and lash
    bk = np.array([-0.8, -0.5, 0.1])
    body, fd = fist_ops(grip, ax, bk, s=s * 1.05, rh=0.45)
    wr = J[("wrist", -1)]
    f.apply_ops([("add", Cone(wr - _n(wr - J[("elbow", -1)]) * 1.8, grip, 0.74, 0.74), 0.2)] + body + fd)
    f.add(Cone(grip - ax * 1.9, grip + ax * 2.6, 0.5), 0.05)
    f.add(Sphere(grip - ax * 2.1, 0.75), 0.05)
    for t in (1.45, 2.6):
        f.add(Torus(grip + ax * t, ax, 0.5, pick(0.27, 0.36)), 0.05)
    L = _lash(H, grip, ax)
    t = np.linspace(0, 1, len(L))
    r = 0.80 - 0.18 * t + 0.13 * np.sin(46 * t + 2.5 * np.sin(9 * t))            # liquid metal: swells and necks
    for i in range(0, len(L) - 1, 6):                                            # short runs keep each window small
        f.add(Tube(L[i:i + 7], r[i:i + 7], exact=True), 0.12 if i == 0 else 0.0)
    f.add(Sphere(L[-1], 0.85), 0.2)
    rng = np.random.default_rng(seed)
    for u in (0.27, 0.36, 0.46, 0.55, 0.63, 0.70):                               # drops gathering under it
        i = int(u * (len(L) - 1))
        b = L[i] - (0, 0, r[i] * 0.6 + rng.uniform(0.7, 1.3))
        f.add(Cone(L[i], b, 0.5, 0.4), 0.3)
        f.add(Sphere(b, 0.55), 0.15)
    f.add(Ellipsoid(V(-2.4, -7.2, 0.1), (3.4, 2.7, 0.55)), 0.5)                  # pool of quicksilver
    # ---- ground
    f.apply_ops(_ground_ops(H, seed))
    if config.FDM:
        f.d -= 0.1
    X, Y, Zg = f.grid()
    Zf = np.broadcast_to(Zg, f.d.shape)
    rad = np.broadcast_to(np.sqrt(X ** 2 + Y ** 2), f.d.shape)
    f.d = np.maximum(f.d, (H - 0.6) - Zf).astype(np.float32)
    f.d = np.where(Zf < H + 0.4, np.maximum(f.d, rad - (R_top - 0.15)), f.d).astype(np.float32)
    f.d = np.maximum(f.d, rad - (R_b - 0.05)).astype(np.float32)
    f.fill_voids()
    base, _ = textured_base(D, "rocky", seed=seed)
    parts = Manifold.batch_boolean([base, f.to_manifold()], OpType.Add).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


def measure_height(m):
    """Top of the skull above the base top (collar and whip excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ultroloth.py",
#  "items": [
#   {"id": "detail:ultroloth", "name": "Ultroloth", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 32.6, "preview": "dnd-minis/previews/detail/ultroloth.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["abyss", "nine-hells"],
#     "features": ["featureless face", "hovering", "huge eyes", "quicksilver whip", "standing collar", "tall skull"],
#     "gear": ["cloak", "coins", "helmet", "robes", "shield", "sword", "tabard"],
#     "pose": ["hovering, whip looped round it, left palm raised"],
#     "race": ["yugoloth"],
#     "role": ["yugoloth general"],
#     "weapons": ["spells", "whip"]}}
#  ]}
# ///

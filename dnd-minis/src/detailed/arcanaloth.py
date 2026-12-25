"""Arcanaloth, Medium, 25 mm base: a jackal-headed fiend scholar who deals in secrets and binding contracts, looking up
from an open ledger with the quill already on the page and a knowing half-snarl.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`), hidden by two robes modelled as one solid: a pleated
inner robe and an open, heavier over-robe with a raised border, bell sleeves, a scalloped shoulder cape, a sash with a scroll case, and an amulet.
Head built here: long parted muzzle with teeth, lidded eyes, tall cupped ears (one ringed) and a layered ruff. A brush
of a tail sweeps out from under the hem.

Hands: the clawed left hand carries the ledger from below; the right hand holds a long plume whose nib rests on the page.

Base (flagstone): a stack of books under a guttering candle, sealed scrolls and an unrolled contract with its wax seal.

Arcanaloth has no stat block in SRD 5.1 or 5.2, so the base carries the name only. The sculpt is original.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold, OpType
from scipy.ndimage import label

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, OpList, Sphere, field_from_ops, rot_matrix, smax
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import Blade, Diff, Plane, Union, arm_ops, fist_ops, solve_pose, torso_ops

META = {"name": "Arcanaloth", "diam": 25.0, "size": "M", "height": 27.4, "color": (128, 92, 74)}
TAGS = {"category": "monster", "race": "yugoloth", "creature_type": "fiend", "role": "spellcaster",
        "weapons": ["claws", "spells"], "gear": ["ledger", "quill", "robes", "amulet", "scrolls", "books"], "armor": "none",
        "features": ["jackal head", "tall ears", "fangs", "claws", "bushy tail", "bell sleeves"],
        "pose": "writing in an open ledger, looking up"}
HEAD_TOP = None


def _chain(pts, rs, k):
    """Round cones through pts with radii rs (or one radius)."""
    rs = [rs] * len(pts) if np.isscalar(rs) else rs
    return [("add", Cone(a, b, ra, rb), k) for a, b, ra, rb in zip(pts[:-1], pts[1:], rs[:-1], rs[1:])]


def _curve(p0, p1, p2, n):
    t = np.linspace(0, 1, n)[:, None]
    p0, p1, p2 = (np.asarray(p, float) for p in (p0, p1, p2))
    return (1 - t) ** 2 * p0 + 2 * t * (1 - t) * p1 + t * t * p2


def _fill_voids(f):
    """Fill air pockets sealed inside the solid (they would trap resin): every empty region but the outer one."""
    lab, n = label(f.d >= 0)
    if n > 1:
        f.d[(lab > 0) & (lab != lab[0, 0, -1])] = -f.h


def _robe(c, z_top, H):
    """Inner robe and open over-robe as one solid of revolution with folds: the over-robe stands proud of the inner one
    outside the front opening, which widens downward and is edged by a raised border; its hem is higher and bordered."""
    span = z_top - H

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        q = np.clip((z_top - Z) / span, 0, 1.05)
        x, y = X - c[0], Y - c[1] - 0.9 * q ** 2                       # the skirts trail backward
        th = np.arctan2(x, -y)
        r = np.sqrt(x * x + y * y)
        r0 = 1 / np.sqrt((np.sin(th) / 2.75) ** 2 + (np.cos(th) / 2.3) ** 2)
        body = r0 + 2.5 * q ** 1.15 + 0.7 * q ** 6
        pleat = 0.16 * np.abs(np.sin(13 * th)) ** 0.6 * np.clip(q * 5, 0, 1)
        ri = body - 0.45 + pleat
        fold = (np.abs(np.sin(4.5 * th + 0.5 + 0.5 * np.sin(3 * q))) - 0.6) * 0.95 * np.clip(q * 1.6, 0, 1) ** 1.2
        ro = body + 0.35 + fold
        half = 0.20 + 0.42 * q
        e = (np.abs(th) - half) * np.maximum(r, 1.0)                   # arc distance outside the opening
        ro = ro + 0.24 * np.clip((0.85 - np.abs(e - 0.6)) / 0.25, 0, 1)            # front border
        zh = H + 0.75 + 0.2 * np.sin(4 * th)
        ro = ro + 0.24 * np.clip((0.75 - np.abs(Z - zh - 0.75)) / 0.25, 0, 1)      # hem border
        inner = (r - ri) * 0.88
        outer = smax(smax((r - ro) * 0.8, -e, 0.25), zh - Z, 0.25)
        return np.maximum(np.minimum(inner, outer), np.maximum(Z - z_top, H - 0.5 - Z))
    return Func(fn, (c[0] - 8, c[1] - 8, H - 0.5), (c[0] + 8, c[1] + 9.5, z_top + 0.1))


def _head_ops(P, Rh, hs, neck, s):
    """Jackal head in its local frame (-y is the muzzle). Returns ops."""
    pick, rf = config.fdm_pick, config.r_feature
    E = lambda q, r, R=None: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh if R is None else Rh @ R)  # noqa: E731
    C = lambda a, b, ra, rb: Cone(P(a), P(b), ra * hs, rb * hs)  # noqa: E731
    ops = [("add", E((0, 0.5, 0.25), (1.7, 2.1, 1.65)), 0.0),
           ("add", C((0, 0.8, -0.8), Rh.T @ (neck - P((0, 0, 0))) / hs, 1.45, 1.7), 0.7),
           ("add", C((0, -1.0, 0.0), (0, -4.3, -0.42), 1.12, 0.62), 0.55),        # muzzle
           ("add", E((0, -2.4, 0.42), (0.42, 1.9, 0.34), rot_matrix(8, 0, 0)), 0.35),  # bridge
           ("add", C((0, -0.6, -1.2), (0, -3.6, -1.98), 0.98, 0.52), 0.35)]       # lower jaw, parted
    for sx in (-1, 1):
        ops += [("add", E((sx * 1.15, -0.35, -0.55), (0.62, 1.1, 0.8)), 0.45),   # cheek
                ("add", E((sx * 0.42, -4.0, -0.6), (0.45, 0.9, 0.48)), 0.2)]    # flews
    ops += [("sub", E((0, -3.5, -1.27), (1.5, 1.95, pick(0.30, 0.28)), rot_matrix(13, 0, 0)), 0.1),   # gape
            ("add", C((0, -1.6, -1.42), (0, -3.5, -1.62), 0.42, 0.3), 0.15)]      # tongue
    for sx in (-1, 1):                                                            # teeth
        ops.append(("add", Cone(P((sx * 0.45, -4.1, -0.85)), P((sx * 0.45, -4.1, -1.6)), rf(0.31), pick(0.22, 0.45)), 0.04))
        ops.append(("add", Cone(P((sx * 0.36, -3.55, -1.8)), P((sx * 0.45, -3.6, -1.15)), rf(0.3), pick(0.22, 0.45)), 0.04))
        if not config.FDM:
            for y in (-3.3, -2.7, -2.1):
                ops.append(("add", Cone(P((sx * 0.66, y, -0.75)), P((sx * 0.66, y, -1.25)), 0.31, 0.22), 0.04))
    ops.append(("add", E((0, -4.85, -0.1), (0.52, 0.4, 0.4)), 0.08))              # nose pad
    for sx in (-1, 1):
        ops += [("sub", Sphere(P((sx * 0.3, -5.2, -0.12)), 0.13), 0.04),
                ("sub", E((sx * 0.98, -1.35, 0.42), (0.5, 0.62, 0.42)), 0.1),     # eye
                ("add", Sphere(P((sx * 0.86, -1.2, 0.40)), 0.46 * hs), 0.02),
                ("sub", Sphere(P((sx * 1.16, -1.62, 0.40)), 0.12), 0.03),
                ("add", C((sx * 0.42, -1.95, 0.55), (sx * 1.42, -0.75, 1.05), 0.27, 0.3), 0.12),     # brow
                ("add", C((sx * 0.6, -1.85, 0.02), (sx * 1.35, -0.85, 0.12), 0.2, 0.22), 0.1)]       # lower lid
        b0, tip = P((sx * 1.0, 0.75, 1.25)), P((sx * 1.95, 1.25, 5.3))            # ear
        opening = Rh @ _n(np.array([sx * 0.45, -1.0, 0.15]))
        side = np.cross(opening, tip - b0)
        t = pick(0.85, 1.15)
        ops.append(("add", FlatCone(b0, tip, 1.12 * hs, rf(0.24), t, side=side, rr=0.3 * t), 0.3))
        cut = opening * (t * 0.5 + 0.12)
        ops.append(("sub", FlatCone(b0 + (tip - b0) * 0.12 + cut, b0 + (tip - b0) * 0.78 + cut, 0.72 * hs, 0.16, pick(0.7, 0.5), side=side), 0.12))
        for a in (-0.25, 0.25):                                                   # tufts in the ear
            q = b0 + (tip - b0) * 0.12 + _n(side) * a + opening * 0.3
            ops.append(("add", Cone(q, q + (tip - b0) * 0.3, 0.3, pick(0.26, 0.45)), 0.08))
    q = P((2.35, 0.95, 3.1))
    ops.append(("add", Torus(q, Rh @ np.array([0.1, 1.0, 0.2]), pick(0.55, 0.6), pick(0.3, 0.5)), 0.03))   # earring
    # layered ruff: cheek tufts, then two rows round the neck
    for row, (z, y0, n, ln, r) in enumerate(((-0.6, 0.6, 9, 1.5, 0.55), (-1.7, 0.9, 12, 1.9, 0.6))):
        for i in range(n):
            a = 2 * math.pi * (i + 0.5 * row) / n
            d = np.array([math.sin(a), math.cos(a), 0.0])
            if row == 0 and d[1] < -0.45:
                continue                                                          # leave the jaw clear
            b = np.array([0, y0, z]) + d * (1.25 + 0.2 * row)
            tipq = b + d * (0.75 + 0.15 * (i % 2)) + np.array([0, 0.1, -ln])
            ops.append(("add", Cone(P(b), P(tipq), r * hs, pick(0.28, 0.5)), 0.14))
    for i in range(7):                                                            # nape crest
        y, z = 0.4 + 0.33 * i, 1.75 - 0.05 * i * i
        ops.append(("add", Cone(P((0, y, z)), P((0.12 * (-1) ** i, y + 0.95, z + 0.15)), 0.5 * hs, pick(0.31, 0.5)), 0.15))
    return ops


def _sleeve(E, W, drop):
    """Bell sleeve: a fan of cones from the elbow to an open, bordered mouth hanging `drop` below the wrist. Cut as one
    part (Diff), so the hollow does not bite into the robe behind it."""
    ax = _n(W - E)
    dn = _n(np.array([0, 0, -1.0]) + ax * ax[2])
    sd = np.cross(ax, dn)
    ts = np.linspace(0, 1, 6)
    mouth = [W - ax * (0.7 + 0.5 * t) + dn * drop * t for t in ts]
    r = [1.35 - 0.35 * t for t in ts]
    wall = config.fdm_pick(0.78, 1.1)
    solid = [Cone(E, m + ax * 0.4, 1.25, q) for m, q in zip(mouth, r)]
    cuts = [Plane(mouth[0] + ax * 0.35, -ax)]
    a, b = mouth[0] - ax * 1.0, mouth[-1] - ax * 0.6 - dn * 0.35                  # hollow: a fan, so its wall is smooth
    for v in np.linspace(0, 1, 16):
        m, q = a + (b - a) * v, (r[0] + (r[-1] - r[0]) * v) - wall
        cuts.append(Cone(m, m + ax * 3.5, q))
    for t, z in ((0.25, 0.1), (0.45, 0.45), (0.6, 0.8)):                          # drape creases fanning from the elbow
        for s in (-1, 1):
            a = E + (mouth[2] - E) * t * 0.5 + sd * s * 1.38
            b = mouth[0] + (mouth[-1] - mouth[0]) * z - ax * 0.7 + sd * s * 1.38
            cuts.append(Cone(a, b, 0.12, 0.3))
    ops = [("add", Diff(Union(solid, 0.3), Union(cuts, 0.0), 0.12), 0.2)]
    ring = [mouth[0] - dn * r[0]] + [m + sd * q for m, q in zip(mouth, r)] + [mouth[-1] + dn * r[-1]] + \
           [m - sd * q for m, q in list(zip(mouth, r))[::-1]] + [mouth[0] - dn * r[0]]
    return ops + _chain([p + ax * 0.1 for p in ring], config.fdm_pick(0.42, 0.56), 0.08)


def _mantle(o, Rc):
    """Short shoulder cape: solid to the body, softly folded, open at the front, with a scalloped and corded hem."""
    def fn(X, Y, Z):
        d = [X - o[0], Y - o[1], Z - o[2]]
        x, y, z = (sum(Rc[i, j] * d[i] for i in range(3)) for j in range(3))
        y = y - 0.25
        q = np.clip(1.25 - z, 0, None)                                            # depth below the neckline
        th = np.arctan2(x, -y)
        r = np.sqrt(x * x + y * y)
        e = 1 - np.exp(-q / 0.75)
        a, b = 1.7 + 4.65 * (1 - np.exp(-q / 0.42)), 1.7 + 1.25 * e + 0.16 * q
        r0 = 1 / np.sqrt((np.sin(th) / a) ** 2 + (np.cos(th) / b) ** 2)
        hump = 0.75 * np.exp(-((np.abs(x) - 3.7) / 1.5) ** 2 - (y / 1.9) ** 2)      # rides over the shoulder joints
        r0 = r0 + 0.26 * (np.abs(np.sin(6 * th)) - 0.6) * np.clip(q / 2.5, 0, 1)
        bot = 4.4 + 0.5 * np.abs(np.sin(6 * th))
        hem = np.clip((0.55 - np.abs(q - bot + 0.55)) / 0.2, 0, 1)
        gap = (0.30 + 0.09 * q - np.abs(th)) * r
        edge = np.clip((0.5 - np.abs(-gap - 0.4)) / 0.2, 0, 1)
        side = (r - r0 - 0.22 * np.maximum(hem, edge)) * 0.6
        return smax(np.maximum(side, (z - 0.75 - hump) * 0.85), np.maximum((1.25 - z) - bot, gap), 0.15)
    return Func(fn, o - 7.5, o + 7.5)


def _book(B, hw, hh, t):
    """Open book in frame B (x across, y up the page, z out of the page); hw page width, hh half height, t thickness."""
    ops = [("add", B.box((0, 0, -0.1), (0.55, hh + 0.2, 0.45), 0.2), 0.0)]
    for sx in (-1, 1):
        R = rot_matrix(0, -sx * 11, 0)
        o = R @ np.array([sx * hw / 2, 0, 0])
        ops += [("add", B.box(o, (hw / 2 + 0.2, hh + 0.25, config.fdm_pick(0.36, 0.56)), 0.12, R), 0.05),
                ("add", B.box(o + R @ np.array([0, 0, 0.3 + t / 2]), (hw / 2, hh, t / 2 + 0.15), 0.12, R), 0.03),
                ("add", B.ell(o + R @ np.array([-sx * hw * 0.12, 0, 0.3 + t]), (hw * 0.4, hh * 0.98, 0.32), R), 0.15)]
        for j in range(5):                                                        # lines of writing
            y = hh * (0.66 - 0.33 * j)
            x1 = hw * (0.78 if j != 4 else 0.5)
            z = 0.3 + t + 0.28
            a, b = (R @ np.array([sx * x, y, z]) for x in ((0.24 * hw, x1) if sx > 0 else (x1, 0.24 * hw)))
            ops.append(("sub", B.cone(a, b, 0.15), 0.04))
        for dz in config.fdm_pick((0.38, 0.72), ()):                                                   # page edges
            a, b = (R @ np.array([sx * (hw + 0.05), y, dz]) for y in (-hh, hh))
            ops.append(("sub", B.cone(a, b, 0.09), 0.03))
    return ops


def _closed_book(B, hx, hy, hz):
    """Closed book lying flat: spine toward -x, page block inset between the boards, raised spine bands."""
    th = config.fdm_pick(0.24, 0.34)
    ops = [("add", B.box((0, 0, 0), (hx - 0.22, hy - 0.22, hz), 0.05), 0.0)]
    ops += [("add", B.box((0, 0, s * (hz - th)), (hx, hy, th), 0.08), 0.02) for s in (-1, 1)]
    ops.append(("add", B.box((-hx + 0.25, 0, 0), (0.35, hy, hz), 0.2), 0.03))
    ops += [("add", B.box((-hx + 0.12, y, 0), (0.36, 0.2, hz + 0.05), 0.12), 0.05) for y in (-hy * 0.55, 0, hy * 0.55)]
    return ops


def _scroll(a, b, r):
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = _n(b - a)
    ops = [("add", Cone(a, b, r), 0.0)]
    for e, s in ((a, -1), (b, 1)):
        ops += [("sub", Sphere(e + d * s * (r + 0.55), r * 0.95), 0.05), ("add", Sphere(e + d * s * r * 0.35, r * 0.42), 0.05)]
    m = (a + b) / 2
    ops.append(("add", Torus(m, d, r + 0.02, config.fdm_pick(0.22, 0.32)), 0.05))
    ops.append(("add", Ellipsoid(m + (0, 0, r), (0.6, 0.6, 0.35)), 0.06))
    return ops


def build(seed=1098):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    pick, vox, rf = config.fdm_pick, config.vox, config.r_feature
    rng = np.random.default_rng(seed)
    Z = lambda z: H + z  # noqa: E731
    # the ledger and the quill fix the hands
    B = Local(np.array([2.3, -6.0, Z(17.1)]), rot_matrix(24, 0, 12))
    nib = B.p((-1.5, 0.1, 1.45))
    qd = _n(np.array([-0.68, -0.02, 0.8]))
    hr = nib + qd * 2.9
    hl = B.p((0.5, 0.4, -1.0))
    J = solve_pose({"scale": 0.95, "pelvis": (0.0, 0.9, Z(14.2)), "pelvis_rot": (0, 0, 0), "chest_rot": (7, 0, 3),
                    "head_rot": (0, 5, 12), "span_mul": 0.98, "head_scale": 1.1, "arm_mul": 1.0,
                    "ankle": {-1: (-1.6, 0.4, Z(1.35)), 1: (1.6, 0.0, Z(1.35))},
                    "toe": {-1: (-0.1, -1.0, 0.0), 1: (0.1, -1.0, 0.0)},
                    "knee_pole": {-1: (0, -1.0, 0), 1: (0, -1.0, 0)},
                    "hand": {-1: hr + np.array([-0.5, 0.5, 0.0]), 1: hl},
                    "elbow_pole": {-1: (-1.0, 0.25, -0.7), 1: (1.0, 0.3, -0.7)}})
    s, Rc = J["s"], J["Rc"]
    pel = np.asarray(J["pelvis"], float)
    upc = Rc @ np.array([0, 0, 1.0])
    waist = pel + np.array([0, -0.1, 1.6])
    ops = [("add", _robe((pel[0], pel[1] - 0.1), waist[2], H), 0.0)] + torso_ops(J, belly=0.0, chest_mul=1.02)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.2)
        ops += _sleeve(J[("elbow", sx)], J[("wrist", sx)], 2.7)
    # ---- sash with a knot and hanging ends
    for i in range(3):
        ops.append(("add", Torus(waist + (0, 0, -0.55 + 0.5 * i), (0.03 * i, 0.04, 1.0), 2.45 + 0.06 * (i != 1), 0.36), 0.12))
    kn = waist + np.array([-1.0, -2.55, -0.1])
    ops.append(("add", Ellipsoid(kn, (0.7, 0.5, 0.65)), 0.1))
    for dx, l in ((-0.55, 5.4), (0.35, 4.4)):
        q = _curve(kn, kn + (dx * 0.6, -0.75, -l * 0.5), kn + (dx, -1.15, -l), 9)
        ops.append(("add", Blade(q[:, [0, 1, 2]], np.linspace(0.45, 0.62, 9), pick(0.8, 1.1), (0, -1, 0.2)), 0.1))
        ops += [("sub", Cone(q[-1] + (x, -0.4, -0.7), q[-1] + (x, -0.4, 0.5), 0.09), 0.03) for x in (-0.22, 0.22)]
    # ---- stole over the shoulders, amulet
    f = Field((-9.5, -11.0, H - 0.6), (9.5, 9.0, H + 35.0), vox(pick(0.105, 0.11)))
    f.apply_ops(ops)
    chest = J["neck"] - upc * 3.3
    det = []
    for sx in (-1, 1):
        pts = []
        for t in np.linspace(0, 1, 12):
            o = J["neck"] - upc * (0.9 + 5.4 * t)
            p = f.surface_point(o + Rc @ np.array([0, 0.3, 0]), Rc @ np.array([sx * (0.95 - 0.55 * t), -1.0, 0.35 * (1 - t)]), t_max=5.0)
            if p is not None:
                pts.append(p)
        pts = np.array(pts)
        co = np.polyfit(np.linspace(0, 1, len(pts)), pts, 3)                      # smooth line through the samples
        pts = [np.array([np.polyval(co[:, k], u) for k in range(3)]) for u in np.linspace(0, 1, 30)]
        det += _chain(pts, 0.5, 0.12)
    am = f.surface_point(chest, Rc @ np.array([0, -1.0, 0]), t_max=5.0)
    Ra = Rc @ rot_matrix(0, 45, 0)                                                # a square plaque hung by its corner
    det += [("add", Box(am, (0.85, 0.5, 0.85), 0.08, Ra), 0.04), ("sub", Box(am + Rc @ np.array([0, -0.5, 0]), (0.58, 0.16, 0.58), 0.03, Ra), 0.02),
            ("add", Box(am + Rc @ np.array([0, -0.4, 0]), (0.3, 0.3, 0.3), 0.08, Ra), 0.02)]
    for sx in (-1, 1):                                                            # its chain
        for v in np.linspace(0.12, 1, 8):
            o = chest + upc * (0.9 + 2.2 * v)
            q = f.surface_point(o + Rc @ np.array([0, 0.3, 0]), Rc @ np.array([sx * 0.62 * v, -1.0, 0]), t_max=5.0)
            if q is not None:
                det.append(("add", Sphere(q, 0.34), 0.05))
    f.apply_ops(det)
    # ---- shoulder cape and a scroll case slung on the back of the sash
    det = [("add", _mantle(J["neck"] - upc * 0.3, Rc), 0.12)]
    a, b = waist + np.array([-2.3, 2.75, 0.5]), waist + np.array([2.3, 2.75, -0.9])
    u = _n(b - a)
    det += [("add", Cone(a, b, 0.82), 0.1)]
    det += [("add", Torus(a + (b - a) * v, u, 0.8, pick(0.26, 0.36)), 0.04) for v in (0.0, 0.14, 0.86, 1.0)]
    det += [("add", Torus(a + (b - a) * v, u, 0.85, 0.36), 0.06) for v in (0.36, 0.64)]
    # ---- head
    C, Rh, hs = J["head"], J["Rh"], J["hs"]
    P = lambda q: C + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    det += _head_ops(P, Rh, hs, J["neck"], s)
    HEAD_TOP = float(P((0, 0.5, 1.9))[2] - H)
    # ---- hands
    fb, fd = fist_ops(hr, qd, (-0.75, 0.15, -0.6), s=s, rh=0.4)
    det += [("add", Cone(J[("wrist", -1)] - _n(J[("wrist", -1)] - J[("elbow", -1)]) * 1.6, hr, 0.72, 0.72), 0.2)] + fb + fd
    bk = _n(np.array([-0.75, 0.15, -0.6]) - qd * (np.array([-0.75, 0.15, -0.6]) @ qd))
    fg = np.cross(qd, bk)
    for i in range(4):                                                            # talons at the finger ends
        o = hr + qd * (-0.68 + 0.45 * i) * s + fg * 0.5 * s - bk * 0.62 * s
        det.append(("add", Cone(o, o - bk * 0.55 - fg * 0.6, rf(0.24), pick(0.14, 0.45)), 0.04))
    ho = OpList()
    fw = _n(J[("hand", 1)] - J[("elbow", 1)])
    det.append(("add", Cone(J[("wrist", 1)] - fw * 1.8, J[("wrist", 1)] + fw * 0.2, 0.72, 0.66), 0.15))
    _hand(ho, J[("wrist", 1)], _n(fw * 0.6 + B.R @ np.array([-0.1, 0.5, 0])), B.R[:, 2], s=1.15, spread=20.0, curl=10.0, talon=1.0)
    det += ho.ops
    f.apply_ops(det)
    f.apply_ops(_book(B, 2.75, 2.15, 0.62))
    # ribbon bookmark hanging from the foot of the spine
    q = _curve(B.p((0.1, -2.1, 0.1)), B.p((0.1, -3.0, 0.0)), B.p((0.1, -2.9, 0)) + (0.3, 0, -2.0), 20)
    f.apply_ops(_chain(q, rf(0.4), 0.05))
    # ---- quill: nib on the page, a long curved plume above the hand
    qops = [("add", Cone(nib - qd * 0.1, nib + qd * 1.0, pick(0.3, 0.5), config.r_haft(0.42)), 0.04),
            ("add", Cone(nib + qd * 1.0, nib + qd * 5.0, config.r_haft(0.42)), 0.04)]
    bend = _n(np.cross(np.array([0, -1.0, 0]), qd))
    t = np.linspace(0, 1, 15)
    rib = [nib + qd * (4.3 + 7.6 * a) - bend * 1.7 * a ** 2 for a in t]
    w = 0.5 + 1.0 * np.sin(np.pi * np.clip(t * 0.86 + 0.06, 0, 1)) ** 0.7
    qops.append(("add", Blade(rib, w, pick(0.8, 1.35), (0, 1, 0)), 0.08))
    for y in (-1, 1):
        off = np.array([0, y * pick(0.32, 0.55), 0])
        qops += _chain([p + off for p in rib[:-2]], np.linspace(0.32, 0.22, 13), 0.06)            # rachis
        for i in range(2, 13):                                                                    # barbs
            d = _n(rib[i + 1] - rib[i])
            sd = _n(np.cross(d, (0, 1, 0)))
            for sg in (-1, 1):
                a = rib[i] + off * 1.35 + sd * sg * 0.42
                qops.append(("sub", Cone(a, a + (sd * sg * 0.9 + d * 0.85) * 1.1, pick(0.15, 0.11)), 0.03))
    f.apply_ops(qops)

    # ---- tail: a brush sweeping out from under the hem at the back right
    T = _curve((-1.5, 5.0, Z(2.6)), (-6.0, 11.8, Z(0.6)), (-9.6, 2.2, Z(2.3)), 22)
    rt = 0.75 + 0.95 * np.sin(np.pi * np.linspace(0.08, 0.97, 22)) ** 0.9
    g = _chain(T, rt, 0.1)
    for i in range(3, 21):
        d = _n(T[min(i + 1, 21)] - T[i - 1])
        u = _n(np.cross(d, (0, 0, 1.0)))
        v = np.cross(u, d)
        for j in range(8):
            a = 2 * math.pi * (j + 0.5 * (i % 2)) / 8
            o = u * math.cos(a) + v * math.sin(a)
            if o[2] < -0.6:
                continue
            p = T[i] + o * rt[i] * 0.72
            g.append(("add", Cone(p, p + d * rng.uniform(1.3, 1.8) + o * 0.45, 0.45, pick(0.27, 0.5)), 0.12))
    g.append(("add", Cone(T[-1], T[-1] + _n(T[-1] - T[-3]) * 1.7 + (0, 0, 0.5), 0.8, pick(0.24, 0.5)), 0.15))
    # ---- paws under the hem
    for sx in (-1, 1):
        for a in (-26, 0, 26):
            d = rot_matrix(0, 0, a + sx * 6) @ np.array([0, -1.0, 0])
            o = np.array([sx * 1.7, -4.1, Z(0.6)])
            g += [("add", Ellipsoid(o + d * 1.1, (0.5, 0.8, 0.5), rot_matrix(0, 0, a + sx * 6)), 0.12),
                  ("add", Cone(o + d * 1.7 + (0, 0, 0.1), o + d * 2.4 - (0, 0, 0.2), rf(0.27), pick(0.16, 0.45)), 0.04)]
    # ---- book stack and candle
    z = H + 0.1
    for (x, y), a, (hx, hy, hz) in (((-7.0, -5.0), 24, (2.0, 2.6, 0.8)), ((-6.9, -4.9), 2, (1.8, 2.3, 0.62)), ((-7.0, -5.0), 41, (1.5, 2.0, 0.7))):
        z += hz
        g += _closed_book(Local(np.array([x, y, z]), rot_matrix(0, 0, a)), hx, hy, hz + 0.03)
        z += hz
    c = np.array([-7.0, -5.0, z])
    g += [("add", Cone(c + (0, 0, 0.3), c + (0, 0, 2.2), 0.78, 0.68), 0.1), ("add", Ellipsoid(c + (0, 0, 0.12), (1.25, 1.1, 0.35)), 0.25),
          ("add", Cone(c + (0, 0, 2.7), c + (0.05, 0, 3.3), pick(0.3, 0.5)), 0.04),
          ("add", Cone(c + (0.05, 0, 3.6), c + (0.2, 0, 4.7), pick(0.46, 0.58), pick(0.2, 0.5)), 0.12)]
    for a, l in ((0.4, 1.5), (1.9, 1.0), (3.4, 1.8), (5.0, 1.2)):                 # wax runs
        o = np.array([math.cos(a), math.sin(a), 0]) * 0.72
        g += [("add", Cone(c + o + (0, 0, 2.5), c + o * 1.1 + (0, 0, 2.5 - l), 0.24, 0.3), 0.1)]
    # ---- scrolls and the contract
    g += _scroll((6.2, 3.8, Z(0.85)), (8.6, -0.6, Z(0.85)), 0.85) + _scroll((8.7, 3.6, Z(0.75)), (5.4, 6.6, Z(0.75)), 0.75)
    g += _scroll((7.4, 0.9, Z(2.0)), (6.6, 4.6, Z(2.1)), 0.72)
    K = Local(np.array([5.2, -7.1, Z(0.3)]), rot_matrix(0, 0, 32))
    g += [("add", K.box((0, 0, 0), (1.85, 2.5, 0.42), 0.08), 0.0),
          ("add", K.cone((-1.7, 2.45, 0.35), (1.7, 2.45, 0.35), 0.62), 0.1), ("add", K.cone((-1.7, -2.45, 0.2), (1.7, -2.45, 0.2), 0.62), 0.1)]
    for i, y in enumerate((1.35, 0.8, 0.25, -0.3)):
        g.append(("sub", K.cone((-1.4, y, 0.48), (1.4 - 0.5 * (i == 3), y, 0.48), 0.15), 0.03))
    g += [("add", K.ell((0.8, -1.3, 0.45), (0.65, 0.65, 0.3)), 0.05), ("sub", K.sphere((0.8, -1.3, 0.85), 0.22), 0.04)]
    ground = field_from_ops(g, vox(pick(0.115, 0.12)), pad=0.5)
    X, Y, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.15)).astype(np.float32)
    _fill_voids(ground)
    _fill_voids(f)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return Manifold.batch_boolean([base, ground.to_manifold(), f.to_manifold()], OpType.Add)


def measure_height(m):
    """Top of the skull above the base top (ears excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/arcanaloth.py",
#  "items": [
#   {"id": "detail:arcanaloth", "name": "Arcanaloth", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.4, "preview": "dnd-minis/previews/detail/arcanaloth.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["abyss", "nine-hells"],
#     "features": ["bell sleeves", "bushy tail", "claws", "fangs", "jackal head", "tall ears"],
#     "gear": ["amulet", "books", "ledger", "quill", "robes", "scrolls"],
#     "pose": ["writing in an open ledger, looking up"],
#     "race": ["yugoloth"],
#     "role": ["spellcaster"],
#     "weapons": ["claws", "spells"]}}
#  ]}
# ///

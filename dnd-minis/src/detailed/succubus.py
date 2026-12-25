"""Succubus, Medium, 25 mm base: the fiend at the end of the masquerade. She has just taken off the face she wore to it:
the left hand holds the mask, a mild mortal face on a stick, beside her own; the right hand beckons, palm up.

Kept distinct from the Incubus (a nobleman with cane and goblet): a ball gown with a train, wings raised, and the
disguise itself as the prop (the stat block lets the fiend change its shape and charm its victim).

Head: open, slanted eyes under arched brows, high cheekbones, a smile, pointed ears, ridged horns that curve back and up,
and waved hair parted in the middle that falls behind the shoulders.
Gown: a laced bodice with a high standing collar at the back, long sleeves that end in a point, a jeweled girdle, and a
pleated skirt whose train spills down the steps. The left foot steps out from under the hem.
Wings: bat wings raised behind her, each with an arm, a thumb claw and three finger bones, the skin between them hollowed
and scalloped (`membrane.membrane_ops`). Tail: from under the train round her right side, lifting to a spade tip.

Base: two worn round steps on a flagged ballroom floor, with what is left of her last partner: a knight's great helm and
sword, laid down of his own accord, and his empty goblet; rose petals on the steps.

Engraved HP 71 (SRD 5.2 Succubus). The pose, dress and scene are original.

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np
from scipy.ndimage import gaussian_filter, map_coordinates

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.membrane import membrane_ops, polyline
from detailed.siren import _hand
from detailed.thunderbird import _limb
from detailed.undead import spline

META = {"name": "Succubus", "diam": 25.0, "size": "M", "height": 26.5, "color": (138, 58, 76)}
TAGS = {"category": "monster", "race": "succubus", "creature_type": "fiend", "role": "tempter",
        "weapons": ["claws", "charm"], "gear": ["gown", "mask", "girdle", "helmet", "sword", "goblet"], "armor": "none",
        "features": ["bat wings", "curved horns", "barbed tail", "long hair", "standing collar", "steps", "rose petals"],
        "pose": "standing on a stair, mask lowered in one hand, the other beckoning"}
HEAD_TOP = None
STEP = ((0.0, 0.9, 9.2, 0.85), (0.0, 1.5, 6.7, 1.7))     # x, y, radius, top of each step


def _steps(f, H):
    """Two round steps with a rolled nosing, worn hollow in the middle of the front edge."""
    for i, (x, y, r, z) in enumerate(STEP):
        def fn(X, Y, Z, x=x, y=y, r=r, z=z, i=i):
            dx, dy = X - x, Y - y
            q, th = np.hypot(dx, dy), np.arctan2(dx, -dy)
            wear = 0.16 * np.exp(-(th / 0.5) ** 2) * np.clip((q - r + 2.0) / 2.0, 0, 1)
            seam = np.abs(np.mod(th * (4 + i) / math.pi + 0.5, 1.0) - 0.5) * math.pi / (4 + i) * q
            nose = 0.22 * np.clip((z - 0.42 - (Z - H)) / 0.12, 0, 1)
            return smax(q - r + nose + 0.12 * np.exp(-(seam / 0.13) ** 2), (Z - H) - z + wear + 0.12 * np.exp(-(seam / 0.13) ** 2), 0.14) * 0.85
        f.add(Func(fn, (x - r - 0.3, y - r - 0.3, H - 0.6), (x + r + 0.3, y + r + 0.3, H + z + 0.2)), k=0.04)


def _gown(H, waist, z_hem):
    """Pleated skirt from the girdle to the steps. The centre line runs back to the train, which follows the steps down."""
    zt = H + 16.4

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        q = np.clip((zt - Z) / (zt - H - z_hem), 0, 1.35)
        cy = waist[1] + 0.55 * q + 0.5 * q ** 4
        cx = waist[0] * (1 - 0.6 * np.clip(q, 0, 1))
        x, y = X - cx, Y - cy
        th, r = np.arctan2(x, -y), np.hypot(x, y)
        back = np.clip((np.abs(th) - 1.1) / 1.6, 0, 1)
        hip = np.exp(-((q - 0.17) / 0.13) ** 2)
        a = 1.5 + 0.75 * hip + 2.75 * q ** 1.5
        b = 1.25 + 0.55 * hip + 2.35 * q ** 1.6 + back * (0.45 * hip + 2.9 * np.clip(q, 0, 1.3) ** 5)
        ro = 1 / np.sqrt((np.sin(th) / a) ** 2 + (np.cos(th) / b) ** 2)
        w = np.clip((q - 0.12) * 1.8, 0, 1)
        n = 6.5
        pl = np.abs(np.sin(n * th + 0.55 * np.sin(3.2 * q + th))) ** 0.75 - 0.6
        ro = ro + (0.34 + 0.3 * q) * pl * w
        hem = np.exp(-((Z - H - z_hem - 0.55 - 0.15 * np.sin(13 * th)) / 0.17) ** 2) * (np.abs(th) < 2.2)
        # overskirt: parted at the front, its edge a rolled border swept back to the train
        part = 0.18 + 1.35 * np.clip(q, 0, 1.1) ** 1.3
        e = (np.abs(th + 0.12) - part) * np.maximum(r, 0.8)
        ro = ro + (0.3 * np.clip(e / 0.25, 0, 1) + 0.26 * np.exp(-((e - 0.3) / 0.28) ** 2)) * np.clip((q - 0.06) * 8, 0, 1) + 0.12 * hem
        return smax((r - ro) * 0.72, Z - zt, 0.2)
    return Func(fn, (-7.6, -6.4, H + 0.2), (7.6, 9.6, zt + 0.1))


def _wing(sx, root, up, fp, rf):
    """Raised bat wing, `up` lifts its hand. Returns ops."""
    v = lambda x, y, z: root + np.array([sx * x, y, z], float)  # noqa: E731
    el, wr = v(3.5, 2.5, 3.3 + 0.5 * up), v(5.6, 2.2, 8.0 + up)
    tips = [v(9.7, 0.0, 8.2 + 1.2 * up), v(10.6, 1.3, 1.4 + 0.8 * up), v(8.8, 2.4, -4.3 + 0.4 * up)]
    ops = []
    lines = []
    for i, tp in enumerate(tips):
        mid = (wr + tp) / 2 + np.array([sx * (0.9 - 0.2 * i), 0.7, 1.35 - 0.25 * i])
        pts = [np.array(p) for p in spline([wr, (wr + mid) / 2 + np.array([0, 0.15, 0.25]), mid, (mid + tp) / 2 + np.array([sx * 0.2, 0.1, 0.12]), tp], 5)]
        lines.append(pts)
    flank = [np.array(p) for p in spline([wr, el + np.array([sx * 0.1, 0.3, -0.7]), v(1.9, 1.7, -1.6), v(2.7, 2.0, -5.0)], 6)]
    lines.append(flank)
    t = fp(0.62, 1.1)
    for a, sg in zip(range(3), (0.55, 0.7, 0.75)):
        ops += membrane_ops(polyline(lines[a]), polyline(lines[a + 1]), t, nu=13, nv=7, scallop=0.2, sag=sg, hint=(0, 1.0, 0), k=0.0)
    ops += membrane_ops(polyline([root + (0, 0.2, 0), v(1.9, 1.7, -1.6), v(2.7, 2.0, -5.0)]), polyline([root + (0, 0.2, 0), v(0.4, 0.9, -2.4), v(0.8, 0.9, -4.4)]), t, nu=8, nv=4, k=0.0)
    ops += membrane_ops(polyline([root, el, wr]), polyline([root, (root + wr) / 2 + np.array([-sx * 0.1, -0.7, 0.9]), wr]), t, nu=10, nv=4, sag=0.1, closed=True, k=0.0)
    ops += [("add", _limb([root, (root + el) / 2 + np.array([0, 0.2, 0.4]), el], [0.95, 0.72, 0.62]), 0.35), ("add", _limb([el, (el + wr) / 2 + np.array([sx * 0.25, 0.1, 0]), wr], [0.62, 0.5, 0.5]), 0.15),
            ("add", Sphere(el, 0.72), 0.15), ("add", Sphere(wr, 0.62), 0.15),
            ("add", _limb([wr, wr + np.array([-sx * 0.1, -0.5, 0.9]), wr + np.array([-sx * 0.55, -1.0, 1.7])], [fp(0.42, 0.52), fp(0.38, 0.5), fp(0.3, 0.46)], 4), 0.08)]
    for i, pts in enumerate(lines[:3]):
        rs = fp([0.44, 0.4, 0.38, 0.36, 0.34], [0.5] * 5)
        ops.append(("add", _limb(pts[::3] + [pts[-1]], rs, 3), 0.08))
        for u in (0.36, 0.68):
            ops.append(("add", Sphere(pts[int(u * (len(pts) - 1))], fp(0.5, 0.58)), 0.1))
        d = _n(pts[-1] - pts[-3])
        ops.append(("add", _limb([pts[-1], pts[-1] + d * 0.5, pts[-1] + d * 0.95 + (0, -0.25, -0.15)], [fp(0.36, 0.5), fp(0.34, 0.48), fp(0.3, 0.46)], 3), 0.05))
    return ops


def _face(L, mask=False):
    """Face on the frame L (y < 0 is the front). mask: the placid mortal face, with cut-out eyes."""
    E, P = L.ell, L.p
    lim = lambda pts, rs: _limb([P(p) for p in pts], [r * L.s for r in rs], 4)  # noqa: E731
    ops = []
    for sx in (-1, 1):
        k = 0.0 if mask else 1.0        # slant of the eyes and brows
        ops += [("add", E((sx * 0.68, -1.02, -0.42), (0.42, 0.4, 0.3 + 0.06 * (not mask))), 0.22),               # cheekbone
                ("sub", E((sx * 0.5, -1.6, 0.05), (0.42, 0.28, 0.25), rot_matrix(0, -sx * 14 * k, 0)), 0.1)]
        if mask:
            ops.append(("sub", E((sx * 0.5, -1.45, 0.02), (0.3, config.fdm_pick(0.6, 0.3), 0.17)), 0.04))
        else:
            ops += [("sub", E((sx * 0.92, -0.98, -1.0), (0.3, 0.42, 0.4)), 0.2),                               # hollow under it
                    ("add", E((sx * 0.5, -1.2, 0.04), (0.3, 0.22, 0.2)), 0.03),                                  # eyeball
                    ("sub", E((sx * 0.47, -1.45, 0.03), (0.09, 0.08, 0.12)), 0.02),
                    ("add", lim([(sx * 0.17, -1.42, -0.06), (sx * 0.5, -1.47, 0.25), (sx * 0.95, -1.13, 0.27)], [0.1, 0.13, 0.09]), 0.04),   # upper lid
                    ("add", lim([(sx * 0.2, -1.4, -0.12), (sx * 0.52, -1.4, -0.18), (sx * 0.85, -1.18, 0.08)], [0.08, 0.09, 0.08]), 0.04)]
        ops.append(("add", lim([(sx * 0.15, -1.46, 0.42 - 0.12 * k), (sx * 0.52, -1.44, 0.54 + 0.08 * k), (sx * 0.98, -1.06, 0.34 + 0.36 * k)], [0.13, 0.14, 0.09]), 0.07))
    ops += [("add", lim([(0, -1.38, 0.35), (0, -1.58, -0.05), (0, -1.8, -0.42)], [0.15, 0.16, 0.18]), 0.1),
            ("add", E((-0.17, -1.58, -0.47), (0.14, 0.18, 0.12)), 0.06), ("add", E((0.17, -1.58, -0.47), (0.14, 0.18, 0.12)), 0.06),
            ("add", E((0, -1.42, -0.9), (0.42, 0.22, 0.15)), 0.08), ("add", E((0, -1.4, -1.16), (0.34, 0.24, 0.17)), 0.08),     # lips
            ("sub", lim([(-0.56, -1.36, -0.9), (-0.25, -1.63, -1.02), (0.2, -1.64, -1.03), (0.6, -1.34, -0.84 + 0.02 * mask)], [0.05, 0.085, 0.085, 0.05]), 0.03)]
    return ops


def _head(g, L, H, fp, rf):
    E, P = L.ell, L.p
    ops = [("add", E((0, 0.2, 0.4), (1.28, 1.45, 1.32)), 0.0), ("add", E((0, -0.45, -0.35), (1.02, 1.0, 1.25)), 0.3),
           ("add", E((0, -0.98, -1.5), (0.42, 0.4, 0.34)), 0.35)] + _face(L)
    for sx in (-1, 1):      # pointed ears through the hair
        ops += [("add", _limb([P((sx * 1.15, 0.0, -0.35)), P((sx * 1.6, 0.25, 0.2)), P((sx * 2.05, 0.8, 1.0))], [0.4, 0.42, fp(0.3, 0.46)], 4), 0.1),
                ("sub", _limb([P((sx * 1.5, -0.2, -0.1)), P((sx * 1.8, 0.1, 0.45))], [0.16, 0.12], 3), 0.06)]
    g.apply_ops(ops)
    # ---- hair: a cap, then waves from the parting, combed behind the shoulders
    ops = [("add", E((0, 0.45, 0.55), (1.36, 1.36, 1.32)), 0.05)]
    r = fp(0.31, 0.46)
    hc = P((0, 0, 0))
    for sx in (-1, 1):
        n = fp(6, 4)
        for i in range(n):
            u = i / (n - 1)
            y0, side = -0.8 + 2.2 * u, 1.0 - 0.75 * u
            q = [P((sx * 0.1, y0 * 0.95, 1.9 - 0.3 * abs(y0 - 0.3) ** 1.7)), P((sx * (0.55 + 0.6 * side), y0 * 0.95 + 0.15, 1.5 - 0.15 * (1 - side))),
                 P((sx * (0.4 + 1.12 * side), 0.55 + 0.5 * y0 + 0.75 * (1 - side), 0.35)), P((sx * 1.5 * side, 1.2 + 0.75 * (1 - side), -0.75))]
            end = q[-1]
            for m in range(1, 5):
                t = m / 4
                x = sx * (0.05 + 1.5 * side) * (1 + 0.12 * t) + 0.3 * math.sin(5.6 * t + 0.9 * i + sx)
                q.append(np.array([hc[0] + x, end[1] + 0.12 * t + 0.32 * math.sin(4.4 * t + i), end[2] - 1.15 * m]))
            ops.append(("add", _limb(q, [r * 0.85, r, r * 1.1, r * 1.2, r * 1.25, r * 1.2, r * 1.1, rf(0.32)], 6), 0.06))
    ops.append(("add", _limb([P((0, 0.75, -0.2)), hc + (0, 1.35, -2.0), hc + (0, 1.6, -3.6), hc + (0, 1.7, -4.7)], [1.0, 1.0, 0.9, 0.6]), 0.12))
    for x in fp((-0.55, 0.0, 0.55), (-0.4, 0.4)):
        q = [P((x * 0.5, 1.0, 1.6)), P((x, 1.66, 0.9)), P((x * 1.1, 1.92, 0.0)), P((x * 1.1, 1.95, -0.9))]
        q += [np.array([hc[0] + x * 1.15 + 0.3 * math.sin(1.4 * m + 2 * x), q[3][1] + 0.12 * m, q[3][2] - 1.15 * m]) for m in (1, 2, 3, 4)]
        ops.append(("add", _limb(q, [r * 0.9, r * 1.1, r * 1.2, r * 1.25, r * 1.25, r * 1.2, r * 1.05, rf(0.3)], 6), 0.06))
    ops.append(("add", _limb([P((-1.2, -0.35, 0.5)), hc + (-1.45, -0.3, -1.2), hc + (-1.75, -0.75, -2.6), hc + (-1.45, -1.5, -3.9), hc + (-1.65, -1.6, -5.2), hc + (-1.35, -1.55, -6.3)],
                             [0.36, 0.46, 0.5, 0.52, 0.46, rf(0.3)], 6), 0.06))     # a long wave over the right shoulder
    # ---- horns: out of the hairline, back, then up, ringed
    for sx in (-1, 1):
        pts = [P(p) for p in ((sx * 0.72, -0.62, 1.35), (sx * 1.1, -0.35, 2.2), (sx * 1.62, 0.5, 2.75), (sx * 1.85, 1.35, 3.3), (sx * 1.6, 1.75, 4.25))]
        Q = np.array(spline(pts, 8))
        rs = np.interp(np.linspace(0, 1, len(Q)), [0, 0.3, 0.7, 1], [0.52, 0.46, 0.36, fp(0.3, 0.46)])
        ops.append(("add", _limb(pts, [0.52, 0.5, fp(0.41, 0.5), fp(0.35, 0.48), fp(0.3, 0.46)], 8), 0.06))
        for j in range(2, int(len(Q) * 0.72), 3):
            a = _n(Q[j + 1] - Q[j - 1])
            e1 = _n(np.cross(a, (1.0, 0.1, 0.2)))
            e2 = np.cross(a, e1)
            ops.append(("add", _limb([Q[j] + (e1 * math.cos(t) + e2 * math.sin(t)) * (rs[j] - 0.04) for t in np.linspace(0, 2 * math.pi, 9)], [fp(0.13, 0.2)] * 9, 2), 0.05))
    g.apply_ops(ops)
    g.add(Sphere(P((0, -1.18, 1.22)), rf(0.3)), k=0.05)        # jewel on the brow


def _helm(f, c, M):
    """Great helm lying on its side."""
    L = Local(c, M)

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        x, y, z = (sum(M[i, j] * d[i] for i in range(3)) for j in range(3))
        r = np.sqrt((x / 1.0) ** 2 + (y / 1.12) ** 2)
        R = 1.62 - 0.12 * np.clip(z, 0, 3) - 0.1 * np.clip(-z, 0, 2)
        th = np.arctan2(x, -y)
        rel = 0.13 * np.exp(-((z - 0.42) / 0.2) ** 2) + 0.13 * np.exp(-(th * r / 0.24) ** 2) * (np.abs(th) < 1.2)
        d = smax(r - R - rel, np.abs(z - 0.1) - 1.85, 0.25)
        slit = np.maximum(np.maximum(np.abs(z - 0.42) - 0.15, np.abs(np.abs(th) - 0.55) - 0.38), 1.1 - r)
        inside = np.maximum(r - R + config.fdm_pick(0.5, 0.75), z - 1.0)
        return np.maximum(np.maximum(d, -slit), -inside) * 0.8
    f.add(Func(fn, c - 2.9, c + 2.9), k=0.06)
    if not config.FDM:
        for x in (0.45, 0.8, 1.15):
            for z in (-0.55, -1.0):
                f.sub(L.sphere((x, -math.sqrt(max(0.0, 1 - (x / 1.62) ** 2)) * 1.84, z), 0.17), k=0.02)


def _sword(f, tip, d, flat, L):
    """Arming sword lying down: tip, direction toward the pommel, normal of the flat."""
    d, flat = _n(d), _n(flat)
    s = np.cross(d, flat)
    M = np.stack([s, flat, d], 1)
    t = config.fdm_pick(0.34, 0.48)
    f.add(Box(tip + d * (L / 2 + 0.4), (0.62, t, L / 2 - 0.4), 0.12, M), k=0.03)
    f.add(Cone(tip, tip + d * 0.9, 0.25, 0.5), k=0.15)
    f.sub(Cone(tip + d * 1.4 + flat * (t + 0.08), tip + d * (L - 0.4) + flat * (t + 0.08), 0.2), k=0.04)
    g = tip + d * L
    f.add(_limb([g - s * 1.75 - d * 0.25, g, g + s * 1.75 - d * 0.25], [config.fdm_pick(0.36, 0.48), 0.5, config.fdm_pick(0.36, 0.48)], 4), k=0.06)
    f.add(Cone(g, g + d * 2.3, config.r_haft(0.36)), k=0.05)
    for j in range(5):
        f.add(Ellipsoid(g + d * (0.5 + 0.38 * j), (0.44, 0.44, 0.14), M), k=0.05)
    f.add(Ellipsoid(g + d * 2.65, (0.62, 0.4, 0.62), M), k=0.08)


def build(seed=71):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rf, fp = config.r_feature, config.fdm_pick
    rng = np.random.default_rng(seed)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-12.4, -12.4, H - 0.6), (12.4, 12.4, H + 33.0), config.vox(fp(0.12, 0.13)))
    _steps(f, H)
    zs = STEP[1][3]

    # ---- gown and body; the weight is on the right leg, the left foot steps out
    waist = np.array([-0.35, 0.35])
    f.add(_gown(H, waist, zs), k=0.05)
    ops = [("add", _limb([P(-0.35, 0.35, 15.6), P(-0.3, 0.2, 17.2), P(-0.1, 0.0, 18.9), P(0, 0.15, 20.6)], [1.35, 1.22, 1.55, 1.35]), 0.5),
           ("add", Ellipsoid(P(-0.05, 0.05, 19.6), (1.95, 1.3, 1.75), rot_matrix(0, 4, 0)), 0.5),
           ("add", _limb([P(-2.05, 0.2, 20.95), P(0, 0.2, 21.4), P(2.05, 0.2, 21.25)], [0.74, 0.8, 0.74]), 0.5)]
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(P(sx * 0.82 - 0.05, -0.95, 19.35), (0.84, 0.72, 0.8)), 0.4))
    f.apply_ops(ops)
    f.apply_ops([("add", _limb([P(1.25, -2.6, 2.75), P(1.5, -4.0, 2.5), P(1.75, -5.2, 2.1), P(1.9, -6.0, 2.0)], [0.85, 0.74, 0.52, 0.3]), 0.15),      # slipper under the hem
                 ("add", _limb([P(0.75, -3.95, 2.45), P(1.45, -3.75, 3.2), P(2.2, -3.85, 2.45)], [0.24, 0.26, 0.24]), 0.06), ("add", Sphere(P(1.5, -4.05, 3.2), rf(0.34)), 0.05)])
    # neckline and lacing of the bodice, boning, girdle with its pendant
    for sx in (-1, 1):
        for dx, r in ((0.95, 0.13), (1.55, 0.12)):
            pts = [f.surface_point(P(sx * dx * w - 0.2, 0.2, z), (0, -1.0, 0), t_max=4) for w, z in ((0.55, 16.5), (0.6, 17.4), (0.85, 18.3))]
            pts = [p for p in pts if p is not None]
            if len(pts) == 3:
                f.add(_limb(pts, [fp(r, 0.2)] * 3, 4), k=0.05)
    pts = []
    for x, z in ((-2.15, 20.75), (-1.75, 20.2), (-1.0, 20.05), (-0.05, 19.65), (0.9, 20.1), (1.7, 20.35), (2.15, 20.95)):      # sweetheart neckline
        p = f.surface_point(P(x, 0.2, z), (0, -1.0, 0), t_max=4)
        if p is not None:
            pts.append(p)
    if len(pts) > 3:
        f.add(_limb(pts, [fp(0.24, 0.32)] * len(pts), 5), k=0.05)
    for j in range(4):      # lacing
        z = 16.9 + 0.62 * j
        c = [f.surface_point(P(-0.25 + s * 0.42, 0.2, z + 0.24 * k), (0, -1.0, 0), t_max=4) for s, k in ((-1, 0), (1, 1), (1, 0), (-1, 1))]
        if not config.FDM and all(p is not None for p in c):
            f.add(_limb([c[0], c[1]], [0.13, 0.13], 2), k=0.03)
            f.add(_limb([c[2], c[3]], [0.13, 0.13], 2), k=0.03)
    ring = []
    for a in np.linspace(0, 2 * math.pi, 25):       # girdle, dipping to a point at the front
        o = P(waist[0], waist[1], 15.95 - 0.75 * max(0.0, math.cos(a)) ** 3)
        p = f.surface_point(o, (math.sin(a), -math.cos(a), 0), t_max=5)
        if p is not None:
            ring.append(p)
    f.add(_limb(ring, [fp(0.32, 0.38)] * len(ring), 3), k=0.05)
    for p in ring[1:-1:2]:
        f.add(Sphere(p + _n((p - P(*waist, 15.8)) * (1, 1, 0)) * 0.22, fp(0.3, 0.42)), k=0.04)
    p = ring[0]
    f.add(Ellipsoid(p + (0, -0.2, -0.2), (0.5, 0.3, 0.62)), k=0.05)
    drop = [f.surface_point((p[0] + 0.05 * j, waist[1], p[2] - 0.8 - 0.55 * j), (0, -1.0, 0), t_max=6) for j in range(5)]
    for j, q in enumerate(q for q in drop if q is not None):
        f.add(Sphere(q + (0, -0.05, 0), rf(0.27 if j < 4 else 0.42)), k=0.06)

    # ---- wings, unevenly raised, and the tail
    for sx, up in ((-1, 0.0), (1, 1.4)):
        f.apply_ops(_wing(sx, P(sx * 0.85, 1.25, 19.8), up, fp, rf))
    tail = [P(-1.0, 4.4, 4.6), P(-3.6, 6.6, 2.9), P(-7.2, 5.6, 1.6), P(-9.4, 2.0, 1.5), P(-9.3, -1.6, 2.4), P(-8.0, -3.8, 4.4), P(-7.9, -4.3, 6.8), P(-8.9, -3.7, 8.6)]
    f.add(_limb(tail, [0.75, 0.68, 0.6, 0.54, 0.48, 0.44, 0.42, 0.42]), k=0.2)
    d = _n(tail[-1] - tail[-2])
    s = _n(np.array([1.0, 0.25, 0]) - d * float(np.array([1.0, 0.25, 0]) @ d))
    e = tail[-1]
    th = fp(0.3, 0.45)
    for sg in (-1, 1):       # spade
        f.apply_ops([("add", o, 0.08) for o in (_limb([e + d * 2.4, e + d * 1.3 + s * sg * 0.75, e + d * 0.2 + s * sg * 1.2, e - d * 0.45 + s * sg * 1.25], [fp(0.3, 0.46), th, th, fp(0.3, 0.46)], 5),
                                                _limb([e + d * 1.6, e + d * 0.9 + s * sg * 0.45, e + d * 0.25 + s * sg * 0.6, e], [th] * 4, 4))])
    f.add(Cone(e - d * 0.2, e + d * 2.2, 0.42, fp(0.3, 0.46)), k=0.1)

    # ---- head, arms and mask in a finer field
    g = Field((-6.4, -8.0, H + 15.0), (9.2, 4.8, H + 30.4), config.vox(fp(0.085, 0.1)))
    hc = P(0.1, -0.25, 24.35)
    L = Local(hc, rot_matrix(0, 0, -12) @ rot_matrix(5, 0, 0) @ rot_matrix(0, 6, 0), 1.0)
    ops = [("add", _limb([P(0, 0.2, 21.2), P(0, 0.05, 22.2), hc + (0, 0.25, -0.6)], [0.82, 0.68, 0.74]), 0.0),
           ("add", _limb([P(-1.4, 0.1, 21.35), P(0, 0.0, 21.5), P(1.4, 0.1, 21.55)], [0.6, 0.66, 0.6]), 0.4)]
    for i in range(fp(9, 7)):       # necklace
        a = math.radians(-96 + 192 * i / fp(8, 6))
        ops.append(("add", Sphere(P(0.86 * math.sin(a), 0.1 - 0.84 * math.cos(a), 21.85 - 0.5 * math.cos(a)), fp(0.3, 0.42)), 0.05))
    armR = [P(-2.15, 0.15, 21.0), P(-3.7, -0.9, 17.4), P(-3.5, -4.7, 18.9)]
    armL = [P(2.15, 0.15, 21.3), P(4.6, 0.1, 18.2), P(5.7, -2.9, 20.7)]
    for sh, el, wr in (armR, armL):
        ops += [("add", _limb([sh, (sh + el) / 2 + (0, -0.05, 0.05), el], [0.82, 0.66, 0.54]), 0.2),
                ("add", _limb([el, el + (wr - el) * 0.3, el + (wr - el) * 0.7, wr], [0.54, 0.62, 0.48, 0.4]), 0.12)]
        a = _n(wr - el)
        e1 = _n(np.cross(a, (0.2, 0.3, 1.0)))
        e2 = np.cross(a, e1)
        for u, r, w in ((0.84, 0.47, 0.17), (0.76, 0.5, 0.14)):         # cuff
            q = el + (wr - el) * u
            ops.append(("add", _limb([q + (e1 * math.cos(t) + e2 * math.sin(t)) * r for t in np.linspace(0, 2 * math.pi, 13)], [fp(w, 0.2)] * 13, 2), 0.03))
        for u in (0.22, 0.5, 0.78):     # folds at the elbow
            q = sh + (el - sh) * (0.62 + 0.4 * u)
            ax = _n(el - sh)
            c1 = _n(np.cross(ax, (0.1, 1.0, 0.2)))
            c2 = np.cross(ax, c1)
            ops.append(("add", _limb([q + (c1 * math.cos(t) + c2 * math.sin(t)) * 0.56 + ax * 0.2 * math.sin(t) for t in np.linspace(0.3 + u, 3.6 + u, 8)], [0.1, 0.16, 0.18, 0.18, 0.18, 0.18, 0.16, 0.1], 2), 0.12))
    _hand(ops, armR[2], (0.18, -1.0, 0.12), (0.1, 0.1, 1.0), (-1.0, 0, 0), 0.4, 1.0, 0.92)
    grip = _hand(ops, armL[2], (-0.1, -0.75, 0.62), (-0.35, -0.55, -0.75), (-1.0, 0, 0.1), 1.0, 0.35, 0.92)
    # nails on the beckoning hand are left to the fingertips; the mask stands on its stick above the left hand
    sd = _n(np.array([0.16, -0.12, 1.0]))
    s0 = grip + np.array([-0.05, -0.62, -0.75])
    mc = s0 + sd * 5.0
    ops.append(("add", Cone(s0 - sd * 0.9, mc - sd * 1.0, config.r_haft(0.32), config.r_haft(0.32)), 0.05))
    ops.append(("add", Sphere(s0 - sd * 0.95, rf(0.42)), 0.05))
    g.apply_ops(ops)
    MR = rot_matrix(0, 0, 14) @ rot_matrix(4, 0, 0) @ rot_matrix(0, 12, 0)
    ML = Local(mc + MR @ np.array([0, 0.75, 0.2]), MR, 0.98)
    mt = fp(0.95, 3.0)      # solid behind for FDM
    blank = [("add", ML.ell((0, 0.0, 0.15), (1.22, 1.32, 1.62)), 0.0), ("add", ML.ell((0, -0.35, -0.75), (0.95, 0.95, 1.05)), 0.3)] + _face(ML, True)
    q = Field(ML.c - 2.6, ML.c + 2.6, g.h)
    q.apply_ops(blank)
    # a shell of the face only: the front of the form, hollow behind
    back = Field(ML.c - 2.6, ML.c + 2.6, g.h)
    back.apply_ops([("add", ML.ell((0, 0.0, 0.15), (1.22, 1.32, 1.62)), 0.0), ("add", ML.ell((0, -0.35, -0.75), (0.95, 0.95, 1.05)), 0.3)])
    X, Y, Z = q.grid()
    yl = MR[0, 1] * (X - ML.c[0]) + MR[1, 1] * (Y - ML.c[1]) + MR[2, 1] * (Z - ML.c[2])
    q.d = np.maximum(np.maximum(q.d, -(back.d + mt)), yl + 0.35).astype(np.float32)
    lo = q.lo

    def shell(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        return map_coordinates(q.d, np.stack([(X - lo[0]) / q.h, (Y - lo[1]) / q.h, (Z - lo[2]) / q.h]), order=1, mode="nearest")
    g.add(Func(shell, ML.c - 2.4, ML.c + 2.4), k=0.0)
    g.add(_limb([ML.p((1.2 * math.sin(a), -0.32, 0.15 + 1.62 * math.cos(a))) for a in np.linspace(-2.0, 2.0, 15)], [fp(0.24, 0.3)] * 15, 3), k=0.04)       # rim
    for a in (-0.7, -0.35, 0, 0.35, 0.7):       # plumes along the top of the mask
        o = ML.p((1.2 * math.sin(a), -0.3, 0.15 + 1.62 * math.cos(a)))
        v = MR @ np.array([math.sin(a), 0.1, math.cos(a)])
        ln = 1.5 - 0.5 * abs(a)
        g.add(_limb([o, o + v * ln * 0.55, o + v * ln + MR @ np.array([0.35, 0.1, 0.0])], [fp(0.3, 0.5), fp(0.38, 0.52), fp(0.27, 0.48)], 4), k=0.05)
    _head(g, L, H, fp, rf)
    # standing collar behind the head: a fan of points between ribs
    cc = P(0, 0.35, 21.3)

    def collar(X, Y, Z):
        x, y, z = X - cc[0], Y - cc[1], Z - cc[2]
        th = np.arctan2(x, y)       # 0 at the back
        r = np.hypot(x, y * 1.08)
        rs = 1.55 + 0.62 * np.clip(z, -0.5, 4) ** 1.0 * 0.8
        tp = 2.55 + 0.45 * np.abs(np.cos(3.0 * th)) - 0.9 * np.clip(np.abs(th) - 1.2, 0, 1)
        rib = 0.14 * np.exp(-(np.sin(3.0 * th + math.pi / 2) * r / 3.0 / 0.16) ** 2)
        return smax(smax((np.abs(r - rs) - fp(0.32, 0.54) - rib) * 0.82, (np.abs(th) - 1.95) * np.maximum(r, 0.6), 0.12), np.maximum((z - tp) * 0.85, -0.9 - z), 0.12)
    g.add(Func(collar, cc - (5, 5, 1.2), cc + (5, 5, 3.6)), k=0.08)
    HEAD_TOP = float(L.p((0, 0.4, 1.85))[2] - H)

    # ---- on the steps: great helm, sword, goblet, rose petals
    _helm(f, P(6.6, -6.4, 1.62), rot_matrix(0, 0, 38) @ rot_matrix(-78, 0, 0) @ rot_matrix(0, 0, 20))
    _sword(f, P(3.6, -8.9, 0.6), (-1.0, 0.2, 0.09), (0.09, 0, 1.0), 6.2)
    a, b = P(8.0, 2.0, 1.55), P(8.4, 0.1, 1.6)       # empty goblet on its side
    d = _n(b - a)
    f.apply_ops([("add", Ellipsoid(a, (0.85, 0.85, 0.3), np.stack([np.cross(d, (0, 0, 1.0)), np.cross(np.cross(d, (0, 0, 1.0)), d), d], 1)), 0.04), ("add", Cone(a, b, rf(0.32)), 0.12), ("add", _limb([b - d * 0.1, b + d * 0.5, b + d * 1.4], [0.42, 0.85, 0.92], 5), 0.08),
                 ("sub", Cone(b + d * 1.5, b + d * 3.2, 0.4, 0.55), 0.05)])
    for i in range(16):     # petals
        a = rng.uniform(-2.3, 2.3)
        r = rng.uniform(5.3, 8.9)
        x, y = r * math.sin(a), 1.0 - r * math.cos(a)
        if math.hypot(x, y) > R_top - 1.0 or math.hypot(x - 6.6, y + 6.4) < 2.6 or x > 6.2 or abs(y + 8.4) < 0.9 and abs(x) < 5:
            continue
        tp = f.surface_point(P(x, y, -0.4), (0, 0, 1), t_max=4)
        if tp is not None and tp[2] < H + 2.2:
            f.add(Ellipsoid(tp + (0, 0, 0.1), (fp(0.5, 0.6), 0.36, fp(0.17, 0.26)), rot_matrix(rng.uniform(-14, 14), rng.uniform(-14, 14), rng.uniform(0, 180))), k=0.05)

    if config.FDM:
        f.d = gaussian_filter(np.clip(f.d, -1.0, 1.0), 0.7) - 0.1
        g.d = gaussian_filter(np.clip(g.d, -1.0, 1.0), 0.6) - 0.08
    X, Y, Z = f.grid()
    if not config.FDM:
        f.d -= 0.015
        g.d -= 0.03
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.hypot(X, Y) - np.where(Z < H + 0.6, R_top - 0.25, R - 0.12)).astype(np.float32)
    for q in (f, g):
        q.d[q.d == 0] = 1e-4
        q.fill_voids()
    m = f.to_manifold() + g.to_manifold()
    out, _ = textured_base(D, "flagstone", seed=seed)
    for q in m.decompose():
        if q.bounding_box()[2] < H - 0.05:
            out = out + q
        elif q.volume() > 0.02:
            print("succubus: loose piece", round(q.volume(), 2), [round(float(v), 1) for v in q.bounding_box()])
    return out


def measure_height(m):
    """Crown of the head above the base top (horns and wings excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/succubus.py",
#  "items": [
#   {"id": "detail:succubus", "name": "Succubus", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.5, "preview": "dnd-minis/previews/detail/succubus.jpg", "hp": 71, "armor_class": 15, "challenge": 4.0, "stat_block": "Succubus (SRD 5.2)", "engraved": "HP 71",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["psychic"],
#     "environment": ["any"],
#     "features": ["barbed tail", "bat wings", "curved horns", "long hair", "rose petals", "standing collar", "steps"],
#     "gear": ["girdle", "goblet", "gown", "helmet", "mask", "sword"],
#     "pose": ["standing on a stair, mask lowered in one hand, the other beckoning"],
#     "race": ["succubus"],
#     "resistance": ["cold", "fire", "poison", "psychic"],
#     "role": ["tempter"],
#     "weapons": ["charm", "claws"]}}
#  ]}
# ///

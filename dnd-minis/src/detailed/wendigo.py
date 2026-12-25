"""Wendigo, Medium, 25 mm base: the starved winter hunter of Algonquian folklore, leaning out from behind a dead tree
over the snow where its last victim went under.

Detail pass: a starved body in place of a smooth mannequin.
- Trunk: a rib cage of separate ribs meeting a breastbone under tight skin, a belly drawn in to the spine, sharp hip
  bones and shoulder blades, and a ridge of vertebrae down the stooped back.
- Limbs: over-long, stringy arms and legs with bony joints and sinew; digitigrade legs on cloven hooves. The right hand
  reaches with hooked claws (`_open_hand`), the left is wrapped round the tree (`_grip_hand`).
- Head: a bare deer skull with ringed orbits, cheekbones, a long nasal opening, grinding teeth and a hanging jaw, under
  branching antlers with burrs (`_skull`, `_antler`).
- Coat: a shaggy mane round the neck and shoulders, ragged locks at the elbows, hips and hocks.

Base: wind-packed snow as one height field (`_snow`) with cloven tracks, a dead tree with bark and broken boughs, a
snowshoe standing in a drift and a frozen hand reaching out of the snow.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import label

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Ellipsoid, Field, Func, Noise2, Noise3, Sphere, rot_matrix
from detailed.bodyfur import LockFur
from detailed.canine import _basis, _n, _smoothstep, fur_pass
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Wendigo", "diam": 25.0, "size": "M", "height": 28.0, "color": (150, 142, 128)}
TAGS = {"category": "monster", "race": "wendigo", "creature_type": "monstrosity", "role": "hunter",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["deer skull", "antlers", "emaciated", "ribs", "claws", "hooves", "digitigrade", "mane", "dead tree",
                     "snow", "snowshoe"], "pose": "leaning out from behind a dead tree, one clawed hand reaching"}
HEAD_TOP = None
TREE = (7.0, 6.0)  # foot of the dead tree
TRACKS = ((-3.3, -7.2, 0.15), (0.2, 9.0, -0.1))


def _limb(pts, rs, n=5):
    """Seamless tapered tube along a spline; on FDM no part of it is thinner than the minimum feature."""
    Q = np.array(spline(pts, n))
    r = np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs)
    return Tube(Q, np.maximum(r, 0.52) if config.FDM else r, exact=True)


def _lock(p, d, bend, ln, r):
    """A lock of matted hair from p along d: broad at the root, its pointed end carried by `bend`."""
    p, d, bend = np.asarray(p, float), _n(d), np.asarray(bend, float)
    return _limb([p - d * 0.5, p + d * ln * 0.3 + bend * 0.08, p + d * ln * 0.65 + bend * 0.42, p + d * ln * 0.88 + bend * 0.78, p + d * ln + bend],
                 [r, r * 1.15, r * 0.98, r * 0.8, 0.27], 4)


def _snow(R_top, seed):
    """Height of the snow above the base top as a function of (x, y)."""
    n1, n2, n3 = Noise2(4.2, seed), Noise2(1.3, seed + 1), Noise2(0.45, seed + 2)
    lim = R_top - 0.25

    def h(x, y):
        r = np.sqrt(x * x + y * y)
        z = 0.75 + 0.35 * n1(x, y) + 0.09 * n2(x, y) + 0.025 * n3(x, y)
        z = z + 0.13 * np.sin(2.6 * (0.8 * y - 0.45 * x) + 1.6 * n1(x + 7, y)) * _smoothstep(-0.3, 0.5, n1(x, y + 5))  # sastrugi
        for cx, cy, a, sx, sy in ((TREE[0], TREE[1], 1.5, 2.6, 2.4), (-7.6, 4.6, 1.3, 2.4, 2.2), (6.0, -6.4, 0.9, 2.0, 1.8), (-8.0, -4.0, 0.6, 2.4, 2.8)):
            z = z + a * np.exp(-((x - cx) / sx) ** 2 - ((y - cy) / sy) ** 2)
        for cx, cy, a in TRACKS:  # cloven tracks with a pushed-up rim
            u, v = math.cos(a) * (x - cx) + math.sin(a) * (y - cy), -math.sin(a) * (x - cx) + math.cos(a) * (y - cy)
            e = np.sqrt(((np.abs(u) - 0.62) / 0.42) ** 2 + ((v + 0.3 * np.abs(u)) / 1.15) ** 2) - 1
            z = z - 0.55 * _smoothstep(0.3, -0.5, e) + 0.1 * np.exp(-((e - 0.9) / 0.4) ** 2)
        return np.maximum(z, 0.12) * _smoothstep(lim + 0.2, lim - 1.8, r) ** 0.6
    return h


def _claw(f, p, d, down, ln, r):
    """Hooked claw from p along d, its point carried by `down`."""
    f.add(_limb([p - d * 0.25, p + d * ln * 0.4 + down * 0.05 * ln, p + d * ln * 0.75 + down * 0.25 * ln, p + d * ln * 0.92 + down * 0.62 * ln],
                [r, r * 0.98, r * 0.94, 0.25], 5), k=0.05)


def _open_hand(f, W, fwd, palm, s=1.0, thumb=1):
    """Spread, long-fingered hand. W: wrist; fwd: towards the knuckles; palm: palm normal; thumb: side of the thumb."""
    rf = config.r_feature
    fwd = _n(fwd)
    side = _n(np.cross(fwd, palm)) * thumb
    palm = _n(palm - fwd * (palm @ fwd))
    c = W + fwd * 1.15 * s
    f.add(Ellipsoid(c, np.array([0.95, 1.35, 0.5]) * s, np.stack([side, fwd, palm], 1)), k=0.35)
    for i, a in enumerate((0.42, 0.13, -0.16, -0.48)):
        d = _n(fwd * math.cos(a) + side * math.sin(a) * 1.25)
        k0 = W + (fwd * (1.95 - 0.12 * abs(i - 1.3)) + side * (0.78 - 0.52 * i)) * s
        ln = (1.0, 1.12, 1.06, 0.88)[i] * s
        b = 0.12 + 0.1 * i
        k1 = k0 + _n(d - palm * 0.28) * 1.55 * ln
        k2 = k1 + _n(d + palm * (0.55 + b)) * 1.3 * ln
        k3 = k2 + _n(d + palm * (1.25 + b)) * 0.8 * ln
        f.add(_limb([W + fwd * 0.5 * s + side * (0.3 - 0.2 * i) * s - palm * 0.2 * s, k0 - palm * 0.12], [0.3, 0.38], 3), k=0.15)  # tendon
        f.add(_limb([k0, (k0 + k1) / 2, k1], [0.46, 0.36, 0.42], 2), k=0.12)
        f.add(_limb([k1, (k1 + k2) / 2, k2], [0.42, 0.34, 0.4], 2), k=0.06)
        f.add(_limb([k2, k3], [0.4, 0.38], 2), k=0.06)
        for q, r in ((k0 - palm * 0.12, 0.5), (k1 - palm * 0.08, 0.47), (k2, 0.43)):
            f.add(Sphere(q, r), k=0.1)
        _claw(f, k3, _n(k3 - k2), _n(palm - fwd * 0.5), 1.75 * ln, rf(0.45))
    t0 = W + (fwd * 0.7 + side * 0.65) * s
    t1 = t0 + _n(fwd * 0.6 + side + palm * 0.35) * 1.4 * s
    t2 = t1 + _n(fwd * 0.9 + side * 0.4 + palm * 0.6) * 1.05 * s
    f.add(_limb([t0, t1, t2], [0.48, 0.44, 0.38], 3), k=0.15)
    f.add(Sphere(t1, 0.48), k=0.08)
    _claw(f, t2, _n(t2 - t1), palm, 1.5 * s, rf(0.42))


def _grip_hand(f, W, axis_pt, axis, rad):
    """Hand laid on a trunk (axis point, axis direction, radius), long fingers wrapped round it, claws in the bark."""
    rf = config.r_feature
    ax = _n(axis)
    o = W - axis_pt
    o = _n(o - ax * (o @ ax))  # from the trunk out to the wrist
    tg = np.cross(ax, o)

    def P(a, z, lift):
        c = axis_pt + ax * ((W - axis_pt) @ ax + z)
        return c + (o * math.cos(a) + tg * math.sin(a)) * (rad + lift)
    f.add(_limb([W, P(0.15, 0.5, 0.5), P(0.5, 0.75, 0.42)], [0.72, 0.85, 0.75], 4), k=0.3)
    for i in range(4):
        z0, z1 = 1.35 - 0.62 * i, 2.1 - 1.12 * i
        reach = (2.6, 2.85, 2.7, 2.35)[i]
        an = np.linspace(0.45, reach, 7)
        zs = z0 + (z1 - z0) * np.linspace(0, 1, 7) ** 0.7
        lift = [0.5, 0.72, 0.42, 0.52, 0.36, 0.42, 0.3]
        pts = [P(a, z, q) for a, z, q in zip(an, zs, lift)]
        f.add(_limb(pts, [0.44, 0.48, 0.37, 0.45, 0.36, 0.42, 0.37], 3), k=0.08)
        d = _n(pts[-1] - pts[-2])
        inw = _n(axis_pt + ax * ((pts[-1] - axis_pt) @ ax) - pts[-1])
        _claw(f, pts[-1], _n(d + inw * 0.15), inw, 1.35, rf(0.42))
    pts = [P(0.0, 0.7, 0.55), P(-0.6, 1.6, 0.6), P(-1.2, 2.1, 0.42), P(-1.6, 2.35, 0.3)]
    f.add(_limb(pts, [0.5, 0.48, 0.42, 0.37], 4), k=0.12)
    _claw(f, pts[-1], _n(pts[-1] - pts[-2]), -_n(o * math.cos(1.6) - tg * math.sin(1.6)), 1.2, rf(0.42))


def _antler(f, P, sx):
    """One antler in the skull frame: pedicle, burr, a beam sweeping back, out and up, and curved tines."""
    rf = config.r_feature
    k = 1.0 if sx > 0 else 0.94
    beam = [(0.72, 0.35, 0.85), (1.15, 0.95, 2.0), (2.5, 2.0, 3.5), (4.0, 2.5, 5.2), (4.7, 1.9, 7.1), (4.4, 0.9, 8.9 * k)]
    B = [P(sx * x, y, z) for x, y, z in beam]
    f.add(_limb(B, [0.62, 0.6, 0.56, 0.52, 0.45, 0.28], 6), k=0.15)
    d = _n(B[1] - B[0])
    for j in range(9):  # burr: a knobbed ring at the root
        M = _basis(d, (0, 1, 0))
        q = 2 * math.pi * j / 9
        f.add(Sphere(B[0] + d * 0.55 + (M[:, 0] * math.cos(q) + M[:, 1] * math.sin(q)) * 0.58, config.fdm_pick(0.31, 0.45)), k=0.12)
    tines = [(1, (1.5, -0.9, 2.4), (1.75, -2.1, 3.5), 0.44), (2, (3.0, 0.9, 4.5), (2.8, 0.1, 6.2), 0.42),
             (3, (5.2, 2.9, 6.1), (5.7, 2.7, 7.6), 0.4), (4, (4.2, 2.6, 8.2), (3.7, 2.9, 9.5), 0.38), (3, (3.4, 1.9, 6.3), (2.9, 1.9, 7.5), 0.38)]
    if sx < 0:
        tines = tines[:4]
        tines[2] = (3, (4.7, 2.8, 5.7), (5.0, 2.9, 6.3), 0.42)  # snapped short
    for i, m, e, r in tines:
        f.add(_limb([B[i], P(sx * m[0], m[1], m[2]), P(sx * e[0], e[1], e[2])], [r + 0.05, r + 0.02, 0.28 if m[2] != 5.7 else 0.38], 5), k=0.18)


def _skull(f, c, M):
    """Bare deer skull with a hanging lower jaw. Local frame: -y forward, z up, millimetres."""
    rf = config.r_feature
    P = lambda x, y, z: c + M @ np.array([x, y, z], float)  # noqa: E731
    E = lambda q, r, R=None: Ellipsoid(P(*q), np.array(r, float), M if R is None else M @ R)  # noqa: E731
    ops = [("add", E((0, 0.75, 0.1), (1.3, 1.6, 1.2)), 0.0), ("add", E((0, -0.5, 0.35), (1.25, 1.2, 0.85)), 0.5),
           ("add", _limb([P(0, -0.8, 0.42), P(0, -2.6, 0.0), P(0, -4.6, -0.62)], [0.8, 0.66, 0.48], 4), 0.4)]
    for sx in (-1, 1):
        ops += [("add", _limb([P(sx * 0.62, -0.9, -0.35), P(sx * 0.55, -2.4, -0.6), P(sx * 0.36, -4.0, -0.95), P(sx * 0.24, -5.3, -1.1)], [0.64, 0.58, 0.5, 0.42], 4), 0.25)]
    f.apply_ops(ops)
    f.sub(E((0, -4.35, -0.12), (0.28, 0.95, 0.3), rot_matrix(16, 0, 0)), k=0.12)  # nasal opening
    f.sub(E((0, -2.9, -1.35), (0.3, 1.8, 0.3), rot_matrix(12, 0, 0)), k=0.15)  # palate
    f.sub(_limb([P(0, 1.6, 1.25), P(0, 0.4, 1.36), P(0, -0.7, 1.22), P(0, -2.6, 0.7)], [0.1] * 4, 4), k=0.12)  # suture
    j0, a = np.array([0, 0.55, -0.75]), 0.42
    Rj = rot_matrix(math.degrees(a), 0, 0)
    J = lambda x, y, z: P(*(j0 + Rj @ (np.array([x, y, z], float) - j0)))  # noqa: E731
    for sx in (-1, 1):
        oc = np.array([sx * 1.02, -0.75, 0.3])
        out = _n(M @ np.array([sx * 0.88, -0.45, 0.12]))
        f.add(Torus(P(*(oc + [sx * 0.12, -0.02, 0.0])), out, 0.74, config.fdm_pick(0.29, 0.42)), k=0.16)  # orbital ring
        f.sub(Ellipsoid(P(*oc) + out * 0.3, (0.56, 0.56, 0.86), _basis(out, M[:, 2])), k=0.08)
        f.add(_limb([P(sx * 0.95, -1.6, -0.35), P(sx * 1.38, -0.6, -0.62), P(sx * 1.42, 0.4, -0.42), P(sx * 1.15, 1.1, -0.15)], [0.36, 0.38, 0.36, 0.38], 4), k=0.15)  # cheekbone
        f.sub(E((sx * 0.92, -2.15, 0.02), (0.2, 0.55, 0.22), rot_matrix(12, 0, 0)), k=0.12)  # pit before the eye
        f.add(E((sx * 0.55, 1.85, -0.5), (0.42, 0.42, 0.5)), k=0.2)  # occipital knob
        for i in range(5):  # upper grinders
            y = -1.25 - 0.47 * i
            f.add(_limb([P(sx * (0.66 - 0.03 * i), y, -0.8 - 0.06 * i), P(sx * (0.66 - 0.03 * i), y, -1.28 - 0.06 * i)], [0.3, 0.27], 2), k=0.05)
        # lower jaw: ramus up to the joint, blade, grinders and front teeth
        f.add(_limb([J(sx * 1.05, 0.5, -0.6), J(sx * 0.98, 0.45, -1.7), J(sx * 0.7, -1.6, -1.75), J(sx * 0.4, -3.6, -1.7), J(sx * 0.18, -4.9, -1.55)], [0.42, 0.52, 0.45, 0.37, 0.4], 5), k=0.15)
        for i in range(4):
            y = -1.35 - 0.5 * i
            f.add(_limb([J(sx * (0.7 - 0.06 * i), y, -1.6), J(sx * (0.7 - 0.06 * i), y, -1.12)], [0.3, 0.27], 2), k=0.05)
        for i in range(2):
            f.add(_limb([J(sx * (0.15 + 0.26 * i), -5.0, -1.5), J(sx * (0.17 + 0.33 * i), -5.45, -1.1)], [0.31, 0.29], 2), k=0.08)
        f.add(_limb([P(sx * 0.3, -4.9, -1.2), P(sx * 0.36, -5.1, -1.85)], [0.34, 0.28], 2), k=0.08)  # fang
        _antler(f, P, sx)
    return P


def _tree(f, H, hz, seed):
    """Dead tree: leaning, twisted trunk with bark ridges, broken top, boughs and roots."""
    rf = config.r_feature
    B = np.array([TREE[0], TREE[1], H])
    pts = [B + (0.1, 0.1, -0.4), B + (0.0, -0.1, 6.0), B + (0.35, 0.05, 13.0), B + (0.15, 0.1, 19.5), B + (0.4, 0.2, 24.5)]
    n1, n2 = Noise3(1.1, seed), Noise3(0.5, seed + 1)
    trunk = _limb(pts, [1.75, 1.3, 1.12, 0.98, 0.8], 6)

    def bark(X, Y, Z):
        t = np.arctan2(Y - B[1], X - B[0])
        w = np.sin(7 * t + 0.35 * (Z - H) + 1.6 * n1(X, Y, Z * 0.35))
        return trunk(X, Y, Z) * 0.9 + 0.13 * np.clip(-w * 1.6, -0.4, 1) + 0.06 * n2(X, Y, Z * 0.5)
    lo, hi = trunk.bbox()
    f.add(Func(bark, lo - 0.3, hi + 0.3))
    top = pts[-1]
    for i, (a, l) in enumerate(((0.3, 2.4), (1.7, 1.2), (3.0, 1.9), (4.6, 0.9))):  # splintered top
        d = np.array([math.cos(a), math.sin(a), 0]) * 0.42
        f.add(_limb([top + d * 0.8 - (0, 0, 0.8), top + d * 1.1 + (0, 0, l)], [0.5, rf(0.31)], 3), k=0.08)
    for z, d, l, r in ((22.0, (-0.75, 0.6, 0.5), 2.9, 0.5), (9.6, (0.75, -0.75, 0.6), 2.3, 0.5), (14.2, (-0.8, 0.5, 0.45), 2.7, 0.48)):  # boughs
        c, d = B + (0.2, 0, z), _n(d)
        e = c + d * (l + 0.9)
        f.add(_limb([c, c + d * l * 0.6, e + (0, 0, 0.5)], [r + 0.2, r, 0.42], 4), k=0.35)
        f.add(_limb([c + d * l * 0.75, c + d * l * 0.9 + (-0.5, 0.0, 1.5)], [0.42, rf(0.32)], 3), k=0.1)
        f.add(Ellipsoid(c + d * l * 0.62 + (0, 0, r + 0.1), (0.7, 0.75, 0.32)), k=0.3)  # snow lying on it
    for a in (-0.75, 2.35, 3.5, 4.6):  # roots running under the drift
        d = np.array([math.cos(a), math.sin(a), 0])
        f.add(_limb([B + d * 0.9 + (0, 0, 2.6), B + d * 2.0 + (0, 0, 1.6), B + d * 3.0 + (0, 0, 0.5)], [0.75, 0.62, 0.45], 4), k=0.45)
    k = (hz - 13.0) / 6.5
    return pts[2] + (pts[3] - pts[2]) * k, _n(pts[3] - pts[2])


def _relics(f, H, snow):
    """A snowshoe standing in the drift and a frozen hand reaching out of the snow."""
    at = lambda x, y: H + float(snow(np.array([float(x)]), np.array([float(y)]))[0])  # noqa: E731
    # snowshoe: bent-wood frame, two crossbars, laced webbing
    M = rot_matrix(-14, 12, 38)
    c = np.array([-7.7, 4.7, at(-7.7, 4.7) - 0.6])
    S = lambda u, w: c + M @ np.array([u, 0, w], float)  # noqa: E731
    half = lambda w: 1.95 * math.sqrt(max(0.0, 1 - ((w - 4.6) / 3.3) ** 2)) if w > 4.6 else 1.95 * max(0.0, w / 4.6) ** 0.75  # noqa: E731
    ws = list(np.linspace(0, 4.6, 7)) + [4.6 + 3.3 * math.sin(q) for q in np.linspace(0.25, math.pi / 2, 6)]
    rim = [S(half(w), w) for w in ws] + [S(-half(w), w) for w in ws[-2::-1]]
    f.add(_limb(rim, [0.4] * len(rim), 2), k=0.08)
    for w in (3.1, 5.9):
        f.add(_limb([S(-half(w), w), S(half(w), w)], [0.36, 0.36], 2), k=0.08)
    pitch, wl, tl = config.fdm_pick(1.0, 1.7), config.fdm_pick(0.16, 0.26), config.fdm_pick(0.3, 0.52)

    def web(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        u, v, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        hw = np.where(w > 4.6, 1.95 * np.sqrt(np.clip(1 - ((w - 4.6) / 3.3) ** 2, 0, 1)), 1.95 * np.clip(w / 4.6, 0, 1) ** 0.75)
        tri = lambda q: np.abs((q / pitch + 0.5) % 1 - 0.5) * pitch  # noqa: E731
        lace = np.minimum(tri(u * 0.707 + w * 0.707), tri(u * 0.707 - w * 0.707)) - wl
        relief = tl + 0.14 * _smoothstep(0.1, -0.1, lace)  # laces in relief on a thin membrane: printable
        return np.maximum(np.maximum(np.abs(v) - relief, np.abs(u) - hw), np.maximum(-w, w - 7.9)) * 0.7
    f.add(Func(web, c - 9, c + 9), k=0.0)
    # frozen hand: wrist, palm, crooked fingers
    b = np.array([5.8, -7.0, at(5.8, -7.0) - 0.5])
    w = b + (-0.15, 0.3, 1.5)
    f.add(_limb([b, w], [0.72, 0.6], 3), k=0.35)
    f.add(Torus(b + (0, 0.1, 0.75), (-0.1, 0.2, 1.0), 0.72, 0.3), k=0.1)  # cuff
    pm = w + (-0.1, 0.1, 0.85)
    f.add(Ellipsoid(pm, (0.85, 0.48, 0.95), rot_matrix(-6, 0, 20)), k=0.25)
    side, up = np.array([math.cos(0.35), math.sin(0.35), 0]), np.array([-0.05, 0.1, 1.0])
    cu = np.array([-0.34, 0.94, 0.0])
    for i, l in enumerate((0.9, 1.05, 1.0, 0.8)):
        k0 = pm + side * (0.62 - 0.42 * i) + up * 0.75
        k1 = k0 + _n(up + side * (0.35 - 0.25 * i) - cu * 0.1) * l * 1.05
        k2 = k1 + _n(up * (0.75 - 0.25 * (i % 2)) + cu * (0.7 + 0.2 * i)) * l * 0.9
        f.add(_limb([k0, k1, k2], [0.36, 0.35, config.r_feature(0.32)], 3), k=0.06)
    t0 = pm + side * 0.6 - up * 0.2
    f.add(_limb([t0, t0 + side * 0.75 + up * 0.5, t0 + side * 0.95 + up * 1.15 + cu * 0.2], [0.4, 0.36, config.r_feature(0.32)], 3), k=0.1)


def build(seed=3301):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R + 0.1, -R + 0.1, H - 0.7), (R - 0.1, R - 0.1, H + 37.5), config.vox(config.fdm_pick(0.106, 0.111)))
    snow = _snow(R_top, seed)
    # ---- trunk: spine, rib core, sunken belly, pelvis
    spine = [P(0, 4.3, 13.6), P(0.1, 4.5, 16.0), P(0.0, 3.7, 18.8), P(-0.2, 1.9, 21.6), P(-0.4, -0.4, 23.4), P(-0.6, -2.6, 24.4)]
    TM = rot_matrix(30, 0, 4)
    tc = P(-0.1, 1.2, 20.3)
    rad = np.array([2.75, 2.35, 3.7])
    ops = [("add", _limb([spine[0], spine[1], spine[2]], [1.25, 1.0, 1.3], 5), 0.0),
           ("add", Ellipsoid(tc, rad, TM), 0.9),
           ("add", Ellipsoid(P(0, 3.5, 13.9), (2.0, 1.35, 1.35), rot_matrix(18, 0, 0)), 0.7),
           ("add", _limb([spine[3], spine[4], spine[5]], [1.5, 1.35, 1.1], 5), 0.8)]
    # ---- legs: digitigrade, bony at the joints
    legs = [(1, P(1.75, 3.3, 13.6), P(3.5, -2.2, 10.6), P(2.9, 1.9, 5.4), P(2.9, -1.5, 1.3)),
            (-1, P(-1.75, 3.7, 13.6), P(-4.0, 0.9, 8.6), P(-3.2, 6.9, 5.9), P(-3.4, 6.2, 1.4))]
    for sx, hp, kn, hk, ho in legs:
        v = _n(kn - hp)
        ops += [("add", _limb([hp, hp + (kn - hp) * 0.45, kn - v * 0.8], [1.25, 1.02, 0.66], 4), 0.6),
                ("add", _limb([hp + (0, 1.0, -0.3), hp + (kn - hp) * 0.5 + (0, 0.5, -0.7), kn + (0, 0.7, -0.5)], [0.75, 0.6, 0.34], 4), 0.3),  # hamstring
                ("add", Ellipsoid(kn, (0.92, 0.95, 1.05)), 0.25),
                ("add", _limb([kn, kn + (hk - kn) * 0.35 + (0, 0.35, 0.1), hk], [0.72, 0.8, 0.52], 5), 0.3),
                ("add", _limb([kn + (0, -0.25, -0.6), hk + (0, -0.35, 0.2)], [0.42, 0.36], 3), 0.15),  # shin edge
                ("add", _limb([kn + (hk - kn) * 0.45 + (0, 0.75, 0.55), hk + (0, 0.75, 0.55)], [0.42, 0.36], 3), 0.15),  # heel tendon
                ("add", Ellipsoid(hk + (0, 0.3, 0.1), (0.66, 0.85, 0.75)), 0.2),
                ("add", _limb([hk, (hk + ho) / 2, ho], [0.6, 0.5, 0.62], 4), 0.2)]
    # ---- arms
    axp, axd = _tree(f, H, 18.3, seed + 5)
    trunk_r = 1.05
    lw = axp + np.array([0.6, -1.0, 0]) / math.hypot(0.6, 1.0) * (trunk_r + 0.75)
    arms = [(-1, P(-3.2, 0.2, 22.2), P(-7.3, 2.0, 18.3), P(-7.0, -3.7, 16.3)), (1, P(3.1, 0.4, 22.6), P(7.9, -1.7, 21.3), lw)]
    for sx, sh, el, wr in arms:
        v, w = _n(el - sh), _n(wr - el)
        ops += [("add", Ellipsoid(sh, (1.05, 1.1, 1.0)), 0.5),
                ("add", _limb([P(-0.3, -0.9, 22.9) + (sx * 0.5, 0, 0), sh + (0, -0.6, 0.35)], [0.42, 0.4], 3), 0.18),  # collarbone
                ("add", _limb([sh, sh + v * 2.0 + (0, 0, 0.12), el - v * 0.6], [0.85, 0.78, 0.55], 4), 0.35),
                ("add", _limb([sh + v * 0.7 - (0, 0, 0.55), sh + v * 2.6 - (0, 0, 0.5), el], [0.5, 0.52, 0.34], 4), 0.15),  # triceps
                ("add", Ellipsoid(el, (0.78, 0.78, 0.78)), 0.2),
                ("add", _limb([el - w * 0.75, el + w * 0.8], [0.42, 0.5], 2), 0.15),  # point of the elbow
                ("add", _limb([el, el + w * 1.7, wr], [0.66, 0.74, 0.5], 4), 0.25),
                ("add", _limb([el + (0, 0, 0.3), el + w * 2.2 + (0, 0, 0.5), wr + (0, 0, 0.25)], [0.36, 0.42, 0.34], 4), 0.12)]
    f.apply_ops(ops)
    # ---- hollow under the ribs, and the ribs themselves
    L = lambda x, y, z: tc + TM @ np.array([x, y, z], float)  # noqa: E731
    f.sub(Ellipsoid(P(0, 0.9, 15.9), (2.2, 1.9, 1.9), rot_matrix(24, 0, 0)), k=0.8)
    nr = 7
    for i in range(nr):
        z = 2.35 - 0.88 * i
        for sx in (-1, 1):
            end = 0.14 + 0.09 * max(0, i - 3) ** 1.35
            pts = []
            for a in np.linspace(math.pi - 0.12, end, 13):  # from the spine round to the breastbone
                q = (math.pi - a) / math.pi
                zz = z - 1.5 * math.sin(math.pi * min(q * 0.72, 0.5)) + (0.9 if i > 2 else 0.3) * max(0.0, q - 0.7) / 0.3
                g = math.sqrt(max(0.06, 1 - (zz / (rad[2] + 0.5)) ** 2))
                pts.append(L(sx * (rad[0] + 0.12) * g * math.sin(a), -(rad[1] + 0.12) * g * math.cos(a), zz))
            f.add(_limb(pts, [0.33] * 11 + [0.36, 0.34], 3), k=0.1)
    f.add(_limb([L(0, -1.95, 2.4), L(0, -2.38, 0.8), L(0, -2.3, -1.2)], [0.42, 0.4, 0.34], 4), k=0.15)
    # vertebrae, shoulder blades, hip bones
    sp = np.array(spline(spine, 24))
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(sp, axis=0), axis=1))]
    for q in np.arange(0.4, s[-1] - 1.0, 0.98):
        j = min(int(np.searchsorted(s, q)), len(sp) - 2)
        t = _n(sp[j + 1] - sp[j - 1 if j else 0])
        b = _n(np.cross(np.array([1.0, 0, 0]), t))
        b = b if b[1] > 0 or b[2] > 0.8 else -b
        p = f.surface_point(sp[j], b, t_max=4.5)
        if p is not None:
            f.add(_limb([p - b * 0.35, p + b * 0.38 - t * 0.15], [0.44, config.r_feature(0.33)], 2), k=0.12)
    for sx, sh, *_ in arms:
        a, b, c = sh + (sx * -0.3, 1.1, 0.4), P(sx * 1.2 - 0.2, 3.0, 22.2), P(sx * 1.9 - 0.1, 4.7, 18.9)
        f.add(_limb([a, b], [0.42, 0.34], 3), k=0.15)
        f.add(_limb([b, c], [0.34, 0.42], 3), k=0.2)
        f.add(_limb([a, c], [0.4, 0.42], 3), k=0.2)
        f.add(_limb([P(sx * 0.7, 4.9, 14.9), P(sx * 1.8, 4.0, 15.3), P(sx * 2.25, 2.7, 14.7), P(sx * 2.0, 2.2, 13.9)], [0.4, 0.42, 0.44, 0.36], 4), k=0.2)
    # ---- leathery, stringy skin
    regs = []
    for sx, sh, el, wr in arms:
        regs += [LockFur([(sh, el, 1.6)], el - sh, 0.5, 3.4, 0.12, seed + 1), LockFur([(el, wr, 1.4)], wr - el, 0.45, 3.4, 0.11, seed + 2)]
    for sx, hp, kn, hk, ho in legs:
        regs += [LockFur([(hp, kn, 2.0)], kn - hp, 0.55, 3.6, 0.13, seed + 3), LockFur([(kn, hk, 1.5)], hk - kn, 0.5, 3.4, 0.12, seed + 4)]
    quiet = [(axp - axd * 20, axp + axd * 12, 1.9), (tc - (0, 0, 2.5), tc + (0, 0, 2.0), 3.6)]
    fur_pass(f, regs, LockFur([], (0, 0.3, -1.0), 0.6, 2.6, 0.05, seed + 6), quiet=quiet, band=0.4)
    # ---- hooves
    for sx, hp, kn, hk, ho in legs:
        z0 = H + float(snow(ho[:1], ho[1:2])[0])
        fw = np.array([0.08 * sx, -1.0, 0])
        for sg in (-1, 1):
            sd = np.array([sg * 0.42, 0, 0])
            a, b = np.array([ho[0], ho[1] - 0.1, z0 + 0.65]) + sd * 0.8, np.array([ho[0], ho[1], z0 + 0.12]) + sd * 1.15 + fw * 1.15
            f.add(_limb([a, (a + b) / 2, b], [0.52, 0.5, 0.34], 3), k=0.06)
        f.add(_limb([ho, ho + (0, -0.1, -0.5)], [0.6, 0.5], 2), k=0.12)
        for sg in (-1, 1):
            f.add(_limb([ho + (sg * 0.35, 0.45, 0.35), ho + (sg * 0.42, 0.85, -0.05)], [0.3, 0.3], 2), k=0.06)  # dew claws
    # ---- hands
    _sx, _sh, el, wr = arms[0]
    _open_hand(f, wr, _n(np.array([0.22, -1.0, -0.12])), _n(np.array([0.25, -0.2, -1.0])), s=1.0, thumb=1)
    _grip_hand(f, lw, axp, axd, trunk_r)
    # ---- neck and skull
    HM = rot_matrix(14, -7, 10)
    hc = P(-0.7, -4.6, 26.6)
    f.add(_limb([spine[4], spine[5], hc + HM @ np.array([0, 1.4, -0.4])], [1.45, 1.15, 0.95], 5), k=0.5)
    # ---- mane: rings of locks from the shoulders forward, the front ones on top
    nk = np.array(spline([P(-0.1, 2.6, 21.6), spine[4], spine[5], hc + HM @ np.array([0, 1.7, -0.3])], 10))
    rings = 8
    for i in range(rings):
        q = i / (rings - 1)
        j = int(q * (len(nk) - 2))
        ax = _n(nk[j + 1] - nk[j])
        u = _n(np.cross(ax, (0, 0, 1.0)))
        v = np.cross(u, ax)
        n = int(round(15 - 4 * q))
        for m in range(n):
            a = 2 * math.pi * (m + 0.5 * (i % 2)) / n + rng.uniform(-0.12, 0.12)
            if q < 0.45 and math.sin(a) < -0.15:
                continue  # bare chest: the ribs stay in sight
            d = u * math.cos(a) + v * math.sin(a)
            p = f.surface_point(nk[j], d, t_max=3.4)
            if p is None:
                continue
            ln = rng.uniform(1.7, 2.5) * (1.15 - 0.25 * q)
            f.add(_lock(p - d * 0.12, -ax * 0.9 + d * 0.5, np.array([0, 0.1, -0.75]) * ln * 0.45, ln, 0.42), k=0.1)
    # ragged locks: beard under the throat, elbows, hips, hocks
    def tuft(c, d, n, ln, spread, fall=0.5):
        d = _n(d)
        M = _basis(d, (0, 0.2, 1.0))
        for m in range(n):
            e = M[:, 0] * rng.uniform(-1, 1) * spread + M[:, 1] * rng.uniform(-1, 1) * spread
            g = ln * rng.uniform(0.75, 1.15)
            f.add(_lock(np.asarray(c) + e * 0.8, d + e * 0.35, np.array([0, 0, -fall * g]), g, 0.42), k=0.1)
    for sx, sh, el, wr in arms:
        tuft(el, _n(el - wr) + _n(el - sh) * 0.4 + (0, 0, -0.5), 6, 1.9, 0.45)
    for sx, hp, kn, hk, ho in legs:
        tuft(hk + (0, 0.5, 0), (0, 0.8, -0.8), 5, 1.6, 0.35)
    for m in range(26):  # matted hair hanging off the hip bones, longest behind and before
        a = 2 * math.pi * m / 26 + rng.uniform(-0.1, 0.1)
        d = np.array([math.cos(a), math.sin(a), 0])
        p = f.surface_point(P(0, 3.6, 13.6 + 0.9 * (m % 2)), d, t_max=3.4)
        if p is not None:
            ln = rng.uniform(1.5, 2.8) * (1.45 if abs(math.cos(a)) < 0.4 else 0.75)
            sw = np.array([-d[1], d[0], 0]) * rng.uniform(-0.5, 0.5)
            f.add(_lock(p - d * 0.15, d * 0.45 + sw * 0.5 - np.array([0, 0, 1.0]), sw - d * 0.25, ln, rng.uniform(0.45, 0.62)), k=0.22)
    S = _skull(f, hc, HM)
    HEAD_TOP = float(S(0, 0.7, 1.3)[2] - H)
    # ---- snow and relics
    _relics(f, H, snow)
    f.add(Func(lambda X, Y, Z: (Z - H - snow(X, Y)) * 0.8, (-R, -R, H - 0.7), (R, R, H + 3.6)), k=0.18)
    X, Y, Z = f.grid()
    r = np.sqrt(X ** 2 + Y ** 2)
    low = np.where(Z < H + 0.05, r - (R_top - 0.25), r - (R - 0.15))
    f.d = np.maximum(f.d, np.maximum((H - 0.55) - Z, low)).astype(np.float32)
    # fill air pockets sealed between touching locks and fingers
    lab, n = label(np.pad(f.d >= 0, 1, constant_values=True))
    lab = lab[1:-1, 1:-1, 1:-1]
    f.d[(lab > 0) & (lab != np.bincount(lab[lab > 0]).argmax())] = -0.02
    m = f.to_manifold()
    parts = sorted(m.decompose(), key=lambda q: -q.volume())
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(x, 1) for x in p.bounding_box()]) for p in parts[1:6]])
        m = parts[0]
    return bevel_base(D) + m


def measure_height(m):
    """Top of the skull above the base top (antlers excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wendigo.py",
#  "items": [
#   {"id": "detail:wendigo", "name": "Wendigo", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/wendigo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["arctic", "forest"],
#     "features": ["antlers", "claws", "dead tree", "deer skull", "digitigrade", "emaciated", "hooves", "mane", "ribs", "snow", "snowshoe"],
#     "origin": ["native american"],
#     "pose": ["leaning out from behind a dead tree, one clawed hand reaching"],
#     "race": ["wendigo"],
#     "role": ["hunter"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///

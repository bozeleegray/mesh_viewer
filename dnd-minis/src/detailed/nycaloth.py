"""Nycaloth, Large, 50 mm base: a winged, scaled brute of a yugoloth, its axe just back in its hand.

It has come down on a slope of Gehenna with one foot on a slab of basalt. The right arm is flung up with the great
double-bitted axe; the left reaches out with the claws open. The wings are raised and the jaws are wide.

Head: heavy horned skull with a short snout, hooked brow, tusks, pointed ears and a chin barb.
Body: broad chest and belly scutes in front, overlapping scales over the back, shoulders, arms and thighs, a crest of spines.
Wings: `imp.Panel` webs between an arm and three fingers, scalloped at the free edge.
Gear: ragged hide kilt, a belt with a skull boss and a pouch, ridged bracers.

Base (rocky): basalt slab and columns, a split lava crust, and what is left of the last contract: a cloven round shield,
a helmet and a sword.

No SRD stat block, so the base is engraved with the name only. Size (Large), the flight, the axe that returns to the
hand and the home plane (Gehenna) are from the summary at https://www.aidedd.org/monster/nycaloth; the pose and scene
are original.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.imp import Panel, _Cyl
from detailed.membrane import polyline
from detailed.spined_devil import GROW, _horn, _limb, _slab, _taper, _tip
from detailed.undead import Tube, ik, spline

META = {"name": "Nycaloth", "diam": 50.0, "size": "L", "height": 41.0, "color": (96, 122, 88)}
TAGS = {"category": "monster", "race": "nycaloth", "creature_type": "fiend", "role": "mercenary brute",
        "weapons": ["greataxe", "claws"], "gear": ["belt", "bracers", "pouch", "round shield", "helmet", "sword"], "armor": "none",
        "features": ["wings", "horns", "tail", "scales", "tusks", "claws", "digitigrade", "spines"],
        "pose": "landed with one foot on a rock, axe raised, claw reaching out"}
HEAD_TOP = None
UP = np.array([0, 0, 1.0])


def _placed(M, c, fn, r):
    """Func of the local coordinates in frame M (columns = axes) at c, valid within r of c."""
    c = np.asarray(c, float)

    def g(X, Y, Z):
        d = (X - c[0], Y - c[1], Z - c[2])
        return fn(*(M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3)))
    return Func(g, c - r, c + r)


def _axe(f, hand, d, s, up, down):
    """Double-bitted axe: haft through `hand` along d, `up` mm to the eye and `down` mm to the butt; blades along s."""
    d = _n(d)
    s = _n(np.asarray(s, float) - d * float(np.dot(s, d)))
    M = np.stack([s, np.cross(d, s), d], 1)
    eye, butt = hand + d * up, hand - d * down
    r = config.fdm_pick(0.72, 0.8)
    f.add(Cone(butt, eye + d * 3.2, r), 0.0)
    _horn(f, [eye + d * 2.6, eye + d * 4.6, eye + d * 6.6], 1.0, 0.3, 0.1, 1.2)  # top spike
    f.add(Sphere(butt, 1.25), 0.1)
    _horn(f, [butt, butt - d * 1.4, butt - d * 2.6], 0.75, 0.3, 0.1)
    f.add(Box(eye, (1.35, 1.25, 2.5), 0.35, M), 0.1)
    for t in (-3.3, -2.7, 2.7):
        f.add(Torus(eye + d * t, d, 0.9, 0.42), 0.05)
    for t in np.arange(-down + 2.0, up - 4.0, 0.95):  # leather binding
        if abs(t) > 2.6:
            f.add(Torus(hand + d * t, _n(d + s * 0.35), r + 0.02, 0.24), 0.05)
    edge = config.fdm_pick(0.34, 0.5)

    def blade(x, y, z):
        x = np.abs(x)
        q = np.clip((x - 0.8) / 5.2, 0, 1.2)
        rim = np.sqrt(np.maximum(x + 1.6, 0) ** 2 + z * z) - 8.2  # curved cutting edge
        plan = np.maximum(rim, (np.abs(z) - (1.9 + 3.6 * q ** 1.7)) * 0.75)
        t = np.clip(-rim / 1.7, 0, 1) * 0.42 + edge + 0.22 * (1 - q)
        t = t - 0.2 * np.exp(-((rim + 2.6) / 0.28) ** 2)  # line engraved behind the bevel
        return np.maximum(np.maximum(plan, (np.abs(y) - t) * 0.9), 0.4 - x)
    f.add(_placed(M, eye, blade, 9.0), 0.08)


def _grip(f, p, axis, wrist, r, s):
    """Fist closed round a haft of radius r at p: palm on the wrist's side, four clawed fingers and a thumb."""
    a = _n(axis)
    w = np.asarray(wrist, float) - p
    w = _n(w - a * (w @ a))
    q = np.cross(a, w)
    fr = 0.5 * s
    R = r + fr * 0.8
    f.add(Ellipsoid(p + w * (r + 0.7 * s), (1.15 * s, 0.95 * s, 1.95 * s), np.stack([q, w, a], 1)), 0.4)
    for dz, sg, a1 in ((1.5, 1, 215), (0.5, 1, 225), (-0.5, 1, 225), (-1.5, 1, 215), (0.9, -1, 125)):
        th = np.radians(np.linspace(15, a1, 14))
        f.add(Tube([p + a * dz * s + (w * math.cos(t) + q * sg * math.sin(t)) * R for t in th], _taper(fr * 1.1, fr * 0.85, 14)), 0.07)
        e = [p + a * dz * s + (w * math.cos(t) + q * sg * math.sin(t)) * (R + 0.1) for t in np.radians((a1 - 8, a1 + 14, a1 + 40))]
        _horn(f, e, fr * 0.85, 0.3, 0.05)
        t = math.radians(75)
        f.add(Sphere(p + a * dz * s + (w * math.cos(t) + q * sg * math.sin(t)) * (R + 0.1), fr * 1.25), 0.1)


def _hand(f, wr, d, palm, s, inner):
    """Open hand: four spread, clawed fingers along d curling toward `palm`; the thumb is on the side of `inner`."""
    d = _n(d)
    n = _n(np.asarray(palm, float) - d * float(np.dot(palm, d)))
    q = np.cross(d, n)
    if q @ np.asarray(inner, float) < 0:
        q = -q
    f.add(Ellipsoid(wr + d * 1.5 * s, np.array((1.75, 0.9, 1.7)) * s, np.stack([q, n, d], 1)), 0.5)
    for off, ln in ((1.25, 0.95), (0.42, 1.1), (-0.42, 1.06), (-1.25, 0.88)):
        e = _n(d + q * off * 0.34)
        b = wr + (d * 2.4 + q * off) * s
        k1 = b + (e * 1.75 - n * 0.35) * ln * s
        k2 = k1 + _n(e + n * 0.55) * 1.35 * ln * s
        f.add(Cone(b, k1, 0.62 * s, 0.52 * s), 0.18)
        f.add(Cone(k1, k2, 0.54 * s, 0.46 * s), 0.05)
        f.add(Sphere(k1 - n * 0.06, 0.64 * s), 0.1)
        f.add(Sphere(k2 - n * 0.05, 0.53 * s), 0.08)
        _horn(f, [k2, k2 + _n(e * 0.7 + n) * 0.9 * s, k2 + _n(e * 0.3 + n) * 2.0 * s], 0.5 * s, 0.24, 0.05)
    b = wr + (d * 0.9 + q * 1.4) * s
    k1 = b + _n(q + n * 0.5 + d * 0.5) * 1.5 * s
    k2 = k1 + _n(q * 0.3 + n * 0.5 + d) * 1.1 * s
    f.add(Cone(b, k1, 0.68 * s, 0.56 * s), 0.2)
    f.add(Cone(k1, k2, 0.56 * s, 0.48 * s), 0.05)
    _horn(f, [k2, k2 + _n(n * 0.6 + d) * 0.8 * s, k2 + _n(n + d * 0.7) * 1.7 * s], 0.5 * s, 0.24, 0.05)


def _foot(f, hock, foot, fwd):
    """Three-toed taloned foot with a hind claw; `foot` is the ball of the foot."""
    fwd = _n(fwd)
    q = np.cross(fwd, UP)
    f.add(Ellipsoid(foot, (2.0, 2.0, 1.25)), 0.6)
    for g in (-1, 0, 1):
        e = _n(fwd + q * g * 0.5)
        a = foot + q * g * 0.9 + fwd * 0.6 - UP * 0.1
        k = a + e * 2.0 + UP * 0.35
        f.add(Cone(a, k, 1.05, 0.9), 0.25)
        f.add(Sphere(k, 1.0), 0.12)
        f.add(Cone(k, k + e * 1.3 - UP * 0.35, 0.85, 0.75), 0.08)
        _horn(f, [k + e * 1.2 - UP * 0.3, k + e * 2.3 - UP * 0.1, k + e * 3.5 - UP * 1.1], 0.72, 0.3, 0.08)
    _horn(f, [foot - fwd * 1.0, foot - fwd * 2.4 + UP * 0.2, foot - fwd * 3.5 - UP * 0.9], 0.85, 0.3, 0.25)


def _wing(f, sx, P, sh):
    """Raised bat wing: arm, thumb hook, three fingers and scalloped webs."""
    tm = config.fdm_pick(0.85, 1.05)
    q = lambda x, y, z: P(sx * x, y, z)  # noqa: E731
    el, wr = q(9.0, 8.5, 36.0), q(12.0, 8.5, 46.5)
    fing = [[wr, q(16.0, 8.0, 52.5), q(19.0, 6.0, 57.0)], [wr, q(18.6, 9.0, 45.0), q(21.6, 8.0, 38.0)],
            [wr, q(17.0, 12.8, 37.0), q(17.6, 13.8, 26.0)]]
    mid, hint = q(10.6, 13.6, 23.5), (0, 1, 0)
    low = [sh, q(4.0, 8.6, 25.0), q(4.6, 10.4, 18.8)]
    panels = [Panel(polyline(fing[0]), polyline(fing[1]), tm, 14, 8, 0.3, 0.9, hint),
              Panel(polyline(fing[1]), polyline(fing[2]), tm, 14, 8, 0.3, 1.0, hint),
              Panel(polyline([el, wr] + fing[2][1:]), polyline([el, mid]), tm, 16, 8, 0.2, 0.9, hint),
              Panel(polyline([sh, el, mid]), polyline(low), tm, 16, 8, 0.24, 1.0, hint)]
    for i, p in enumerate(panels):
        ops = p.ops()
        for v in (0.33, 0.67):  # tension lines on both faces
            for side in (1, -1):
                ops += p.ridge(lambda x, v=v: (0.3 + 0.62 * x, v), side, 0.2, 0.3)
        for _op, s, k in ops:
            f.add(s, k)
    f.add(Tube([sh, (sh + el) / 2 + UP * 0.4, el], [2.2, 1.75, 1.3]), 0.6)
    f.add(Tube([el, (el + wr) / 2 + [sx * 0.5, 0, 0], wr], [1.3, 1.1, 1.05]), 0.2)
    f.add(Sphere(el, 1.55), 0.2)
    f.add(Sphere(wr, 1.45), 0.2)
    for g in fing + [[el, mid]]:
        e = _n(g[-1] - g[-2])
        Q = spline(g + [g[-1] + e * 1.2], 8)
        f.add(Tube(Q, _taper(0.95, 0.42, len(Q), 1.6)), 0.15)
        if len(g) > 2:
            f.add(Sphere(g[1], 0.95), 0.12)
    _horn(f, [wr, wr + [-sx * 0.6, -1.6, 1.8], wr + [-sx * 0.8, -3.4, 1.9], wr + [-sx * 0.8, -4.4, 0.9]], 1.0, 0.28, 0.15)


def _scales(f, axis, step, size, keep=lambda n, p: True, r_max=9.0, lift=0.0):
    """Overlapping scales round the polyline `axis` (root to tip): the points are all found on the bare skin, then the
    scales are returned as primitives, each flat on the skin with its free tip standing off it."""
    A = np.array(axis, float)
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(A, axis=0), axis=1))]
    out = []
    for i, l in enumerate(np.arange(0.4 * step, L[-1], step)):
        c = np.array([np.interp(l, L, A[:, k]) for k in range(3)])
        j = min(int(np.searchsorted(L, l, "right")) - 1, len(A) - 2)
        t = _n(A[j + 1] - A[j])
        u = _n(np.cross(t, (0, 1.0, 0.1)))
        w = np.cross(t, u)
        probe = [f.surface_point(c, u * math.cos(a) + w * math.sin(a), r_max) for a in np.arange(0, 6.2, 0.8)]
        rr = [np.linalg.norm(p - c) for p in probe if p is not None]
        if not rr:
            continue
        m = max(6, int(round(2 * math.pi * np.mean(rr) / (size * 1.55))))
        for g in range(m):
            a = 2 * math.pi * (g + 0.5 * (i % 2)) / m
            o = u * math.cos(a) + w * math.sin(a)
            p = f.surface_point(c, o, r_max)
            if p is None or np.linalg.norm(p - c) > 1.6 * np.median(rr):
                continue
            e = 0.3
            n = np.array([f.sample([p + v])[0] - f.sample([p - v])[0] for v in np.eye(3) * e])
            if np.linalg.norm(n) < 1e-6:
                continue
            n = _n(n)
            if n @ o < 0.45 or not keep(n, p):
                continue
            d = _n(t - n * (t @ n))
            z = _n(d + n * 0.2)
            x = np.cross(z, n)
            y = np.cross(z, x)
            out.append(Ellipsoid(p + n * (0.02 + lift), (size * 0.88, 0.42, size * 1.15), np.stack([x, y, z], 1)))
    return out


def _flap(f, c, yaw, w, ln, seed, pitch=0.0):
    """Ragged hide flap hanging from c: folds down its length and a torn hem."""
    M = rot_matrix(pitch, 0, yaw)
    th = config.fdm_pick(0.5, 0.6)

    def fn(x, y, z):
        s = np.clip(-z / ln, 0, 1)
        y = y + 0.55 * np.sin(1.75 * x + seed) * (0.3 + 0.9 * s) + 0.7 * np.sin(2.6 * s + seed) * s
        hem = -ln + 1.0 * np.abs(((x * 0.62 + seed) % 2.0) - 1.0) * 1.7 + 0.12 * x * x
        return np.maximum.reduce([np.abs(y) - th, (np.abs(x) - w * (1 - 0.15 * s)) * 0.95, (hem - z) * 0.6, z - 0.4])
    f.add(_placed(M, c, fn, ln + 1.5), 0.25)


def build(seed=1148):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    f = Field((-R_b - 0.4, -R_b - 0.4, H - 0.7), (R_b + 0.4, R_b + 0.4, H + 61.0), config.vox(config.fdm_pick(0.18, 0.185)))
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    n3, n1 = Noise3(2.6, seed + 1), Noise3(0.9, seed + 2)
    stone = lambda X, Y, Z: 0.3 * n3(X, Y, Z) + 0.13 * n1(X, Y, Z)  # noqa: E731

    # ================= the bare body
    pelvis, chest = P(0, 3.2, 17.6), P(0, 0.6, 27.2)
    C = Local(chest, rot_matrix(16, 0, -6))
    f.add(Ellipsoid(pelvis, (4.3, 3.5, 3.4)), 0.0)
    f.add(Ellipsoid(P(0, 1.6, 21.6), (3.9, 3.2, 4.2), rot_matrix(14, 0, 0)), 1.6)
    f.add(C.ell((0, 0.2, 0), (6.0, 4.2, 5.2)), 1.6)
    f.add(C.ell((0, 1.8, 2.8), (6.6, 3.4, 3.2)), 1.4)
    for sx in (-1, 1):
        f.add(C.ell((sx * 2.7, -2.9, 1.7), (3.0, 1.7, 2.3), rot_matrix(0, sx * 14, sx * 14)), 0.5)  # pectorals
        f.add(C.ell((sx * 3.6, 1.6, 4.2), (2.7, 2.4, 1.9)), 0.9)  # trapezius
    # legs
    legs = []
    for sx, foot, knee, fwd in ((-1, P(-8.4, 2.6, 1.0), P(-8.6, -1.8, 13.2), (-0.35, -1, 0)), (1, P(6.6, -7.8, 7.2), P(8.6, -5.0, 18.2), (0.15, -1, 0))):
        hip = P(sx * 3.0, 2.6, 17.2)
        hock = foot + (P(-9.4, 7.2, 7.2) - P(-8.4, 2.6, 1.0) if sx < 0 else P(8.2, -1.0, 12.0) - P(6.6, -7.8, 7.2))
        _limb(f, hip, knee, ((0, 3.5), (0.35, 3.35), (0.8, 2.2), (1, 2.05)), 1.1)
        _limb(f, knee, hock, ((0, 1.95), (0.3, 2.2), (0.75, 1.4), (1, 1.4)), 0.4)
        _limb(f, hock, foot, ((0, 1.4), (0.5, 1.3), (1, 1.6)), 0.35)
        f.add(Ellipsoid(knee + [0, -0.5, 0.2], (1.9, 1.7, 2.0)), 0.3)
        legs.append((hip, knee, hock, foot, fwd))
    # arms
    sR, sL = C.p((-6.9, 0.4, 3.4)), C.p((6.9, 0.2, 2.9))
    wR, wL = P(-13.0, -4.6, 38.2), P(11.6, -12.4, 27.4)
    eR, eL = ik(sR, wR, 8.4, 8.6, (-1.0, -0.5, -0.7)), ik(sL, wL, 8.2, 8.4, (1.0, 0.7, -0.9))
    for sh, el, wr in ((sR, eR, wR), (sL, eL, wL)):
        f.add(Ellipsoid(sh, (2.9, 2.8, 2.9)), 1.0)
        _limb(f, sh, el, ((0, 2.3), (0.45, 2.35), (0.85, 1.6), (1, 1.6)), 0.6)
        _limb(f, el, wr, ((0, 1.65), (0.3, 2.05), (0.8, 1.35), (1, 1.25)), 0.35)
        o = _n(el - (sh + wr) / 2)
        _horn(f, [el + o * 0.6, el + o * 2.4, el + o * 4.0 + UP * 0.9], 1.1, 0.3, 0.3)
    # tail
    tail = spline([pelvis + [0, 1.0, -0.6], P(1.0, 9.4, 13.2), P(3.2, 14.0, 7.6), P(7.4, 16.2, 3.0), P(13.4, 13.4, 1.7), P(17.4, 7.6, 2.2),
                   P(18.4, 1.6, 4.6), P(17.0, -2.4, 7.6)], 9)
    f.add(Tube(tail, np.interp(np.linspace(0, 1, len(tail)), [0, 0.2, 0.6, 1], [2.9, 2.2, 1.5, 0.85])), 1.0)
    # head and neck
    K = Local(P(-0.3, -5.4, 36.0), rot_matrix(3, 0, -9), 1.62)
    f.add(Cone(C.p((0, 0.4, 4.0)), K.p((0, 0.9, -0.4)), 3.2, 2.5), 1.0)
    f.add(K.ell((0, 0.2, 0.55), (2.05, 2.15, 1.75)), 0.5)

    # ================= scales over it, found on the bare skin
    back = lambda n, p: n[1] > -0.12 and p[2] < H + 34  # noqa: E731
    coat = _scales(f, [C.p((0, 0, 5.5)), C.p((0, 0, 0)), P(0, 2.4, 20), P(0, 3.4, 14.4)], 1.55, 1.12, back)
    coat += _scales(f, [K.p((0, 0.9, 0.2)), C.p((0, 0.6, 3.0))], 1.35, 0.95, lambda n, p: n[1] > 0.0, 5.5)  # nape
    for hip, knee, hock, foot, _fwd in legs:
        coat += _scales(f, [hip, knee], 1.4, 1.0, lambda n, p: p[2] < H + 21, 5.0)
        coat += _scales(f, [knee, hock], 1.25, 0.85, r_max=3.5)
    coat += _scales(f, [sR, eR], 1.4, 1.0, r_max=4.5) + _scales(f, [sL, eL], 1.4, 1.0, r_max=4.5)
    coat += _scales(f, tail[8:-4], 1.3, 0.85, r_max=3.6)
    for s in coat:
        f.add(s, 0.06)

    # ================= front: scutes, breast line, ribs
    for i, (z, y, w) in enumerate(((24.0, -3.1, 2.7), (22.2, -2.4, 2.6), (20.4, -1.55, 2.5), (18.6, -0.9, 2.4))):
        for sx in (-1, 1):
            f.add(Ellipsoid(P(sx * 1.42, y + 0.45, z), (1.5, 1.0, 0.95), rot_matrix(12, sx * 8, sx * 14)), 0.14)
    for sx in (-1, 1):
        for j in range(3):
            z = -1.7 - 1.35 * j
            f.add(Tube(spline([C.p((sx * 5.4, 0.2, z + 1.0)), C.p((sx * 4.6, -2.4, z + 0.2)), C.p((sx * 3.0, -3.55, z - 0.1))], 5), np.full(11, 0.55)), 0.3)
        f.add(C.cone((sx * 0.4, -3.9, 3.6), (sx * 5.6, -1.5, 4.8), 0.55, 0.6), 0.4)  # collar bones
    for y, z, s in ((3.4, 4.6, 1.0), (4.6, 2.2, 1.1), (4.5, -0.4, 1.0), (4.0, -3.0, 0.9)):  # spines down the back
        _horn(f, [C.p((0, y - 0.8, z)), C.p((0, y + 1.2 * s, z + 0.7)), C.p((0, y + 2.5 * s, z + 2.0 * s))], 1.05, 0.32, 0.35)
    for i in range(10, len(tail) - 8, 5):
        t = _n(tail[i + 1] - tail[i])
        r = np.interp(i / (len(tail) - 1), [0, 0.2, 0.6, 1], [2.9, 2.2, 1.5, 0.85])
        n = _n(UP + np.array([0, 0.6, 0]) - t * float((UP + np.array([0, 0.6, 0])) @ t))
        _horn(f, [tail[i] + n * (r - 0.4), tail[i] + n * (r + 0.6) + t * 0.3, tail[i] + n * (r + 1.5) + t * 1.0], 0.75, 0.3, 0.2)
    td = _n(tail[-1] - tail[-4])
    q = _n(np.cross(td, (0.3, 1.0, 0)))
    for g in (-1, 0, 1):  # barbed end
        e = _n(td + q * g * 0.95)
        _horn(f, [tail[-1] - td * 0.6, tail[-1] + e * 2.0, tail[-1] + e * (4.6 if g == 0 else 3.2) - td * 0.4 * abs(g)], 1.0, 0.3, 0.25)

    # ================= hands, feet, axe, bracers
    ax = _n((-0.32, 0.34, 0.89))
    grip = wR + np.array([0.1, -1.0, 0]) * 1.4 + UP * 1.7
    _axe(f, grip, ax, (0.96, -0.28, 0.0), 11.0, 9.5)
    _grip(f, grip, ax, wR, config.fdm_pick(0.72, 0.8), 1.3)
    _hand(f, wL, (0.25, -0.75, 0.35), (-0.35, -0.3, -0.9), 1.3, (-1, 0, 0))
    for hip, knee, hock, foot, fwd in legs:
        _foot(f, hock, foot, fwd)
        _horn(f, [hock, hock + [0, 1.8, 0.5], hock + [0, 3.0, 1.7]], 0.95, 0.3, 0.3)  # heel spur
        for u in np.arange(0.12, 0.85, 0.145):  # plates down the front of the shank
            c = hock + (foot - hock) * u
            d = _n(foot - hock)
            n = _n(np.array([0, -1.0, 0.9]) - d * float(np.array([0, -1.0, 0.9]) @ d))
            f.add(Ellipsoid(c + n * 0.75, (1.25, 0.85, 0.75), np.stack([np.cross(n, d), n, d], 1)), 0.08)
    for el, wr in ((eR, wR), (eL, wL)):
        d = _n(wr - el)
        f.add(_Cyl(el + d * 5.6, d, 1.95, 1.7, 0.3), 0.08)
        for t in (3.9, 5.6, 7.3):
            f.add(Torus(el + d * t, d, 1.9, 0.38), 0.06)
        o = _n(np.cross(d, UP))
        n = np.cross(o, d)
        for t in (4.75, 6.45):
            for a in np.arange(0, 6.2, math.pi / 3):
                f.add(Sphere(el + d * t + (o * math.cos(a) + n * math.sin(a)) * 1.95, 0.5), 0.05)
    # ================= wings
    for sx in (-1, 1):
        _wing(f, sx, P, C.p((sx * 2.8, 3.6, 3.2)))

    # ================= head
    f.add(K.ell((0, -1.75, -0.05), (1.45, 1.7, 0.98)), 0.4)  # snout
    f.add(K.ell((0, -3.05, 0.25), (0.85, 0.6, 0.6)), 0.3)  # nose
    f.add(K.ell((0, -1.15, -2.2), (1.35, 2.0, 0.62), rot_matrix(24, 0, 0)), 0.25)  # lower jaw
    for sx in (-1, 1):
        f.add(K.cone((sx * 1.6, 0.4, -0.3), (sx * 1.25, -0.3, -1.75), 0.75, 0.62), 0.3)  # jaw muscle
    f.sub(K.ell((0, -2.0, -1.38), (1.2, 1.75, 0.62), rot_matrix(12, 0, 0)), 0.1)  # throat
    f.add(K.ell((0, -1.75, -1.98), (0.62, 1.35, 0.26), rot_matrix(20, 0, 0)), 0.1)  # tongue
    f.add(K.cone((0, -2.5, -2.9), (0, -3.0, -4.0), 0.55, _tip(0.32) / 1.62), 0.2)  # chin barb
    for z, y in ((0.95, -1.5), (0.82, -2.05), (0.66, -2.55)):  # snarl wrinkles
        f.add(Tube([K.p((-0.8, y + 0.35, z - 0.35)), K.p((0, y, z)), K.p((0.8, y + 0.35, z - 0.35))], [0.3, 0.4, 0.3]), 0.12)
    for sx in (-1, 1):
        f.sub(K.sphere((sx * 0.42, -3.5, 0.28), 0.2), 0.05)  # nostril
        f.sub(K.ell((sx * 1.05, -1.45, 0.72), (0.68, 0.8, 0.44), rot_matrix(0, sx * -20, 0)), 0.1)  # socket
        f.add(K.sphere((sx * 1.0, -1.12, 0.66), 0.44), 0.03)
        f.add(Tube(spline([K.p((sx * 0.22, -2.0, 0.98)), K.p((sx * 1.05, -1.95, 1.35)), K.p((sx * 1.95, -1.15, 1.85))], 5),
                   np.linspace(0.62, 0.72, 11)), 0.12)  # brow
        f.add(K.ell((sx * 1.6, -1.05, -0.1), (0.5, 0.75, 0.4), rot_matrix(0, 0, sx * -20)), 0.2)  # cheekbone
        for x, y, ln in ((1.1, -2.3, 1.05), (0.6, -2.95, 0.6), (1.25, -1.55, 0.6)):  # upper fangs
            f.add(K.cone((sx * x, y, -0.7), (sx * x, y - 0.05, -0.85 - ln), 0.27, _tip(0.24) / 1.62), 0.04)
        _horn(f, [K.p((sx * 1.05, -2.45, -2.35)), K.p((sx * 1.5, -2.95, -1.5)), K.p((sx * 1.6, -2.95, -0.55))], 0.66, 0.27, 0.1)  # tusk
        f.add(K.cone((sx * 0.45, -2.75, -2.5), (sx * 0.45, -2.85, -1.75), 0.24, _tip(0.24) / 1.62), 0.04)
        # ear
        _horn(f, [K.p((sx * 1.8, 0.4, 0.5)), K.p((sx * 3.0, 0.9, 1.0)), K.p((sx * 4.2, 1.8, 1.9))], 0.95, 0.3, 0.25, 1.4)
        # great horns: out, back and up, ringed
        h = _horn(f, [K.p((sx * 1.2, -0.3, 1.7)), K.p((sx * 2.6, 0.3, 3.0)), K.p((sx * 3.7, 1.3, 4.3)), K.p((sx * 3.6, 1.7, 6.0)),
                      K.p((sx * 2.8, 1.2, 7.3))], 1.35, 0.34, 0.3, 1.5, 8)
        for i in range(3, 23, 3):
            r = _taper(1.35, 0.34, len(h), 1.5)[i]
            f.add(Torus(h[i], h[i + 1] - h[i - 1], r - 0.08, 0.27), 0.08)
        _horn(f, [K.p((sx * 1.7, 0.9, 1.3)), K.p((sx * 2.4, 2.2, 1.7)), K.p((sx * 2.6, 3.3, 2.6))], 0.8, 0.3, 0.2)
    for y, z in ((-0.4, 2.2), (0.7, 2.3), (1.7, 1.8)):  # crest
        _horn(f, [K.p((0, y, z - 0.4)), K.p((0, y + 0.4, z + 0.5)), K.p((0, y + 1.0, z + 1.2))], 0.75, 0.3, 0.2)

    # ================= belt and kilt
    belt = [P(5.0 * math.sin(a), 2.3 - 4.3 * math.cos(a), 19.0 - 0.7 * math.cos(a)) for a in np.linspace(0, 2 * math.pi, 41)]
    _flap(f, P(0, -2.1, 18.1), 0, 3.5, 10.5, 0.4, -3)
    for sx in (-1, 1):
        _flap(f, P(sx * 4.6, 0.6, 18.6), sx * 62, 2.3, 5.2, 0.9 + sx, -26)  # hides over the hips
    _flap(f, P(0, 6.4, 19.2), 0, 3.4, 6.0, 1.3, 38)
    f.add(Tube(belt, np.full(41, 0.85)), 0.12)
    B = Local(P(0, -2.7, 18.4), rot_matrix(-6, 0, 0), 1.25)  # skull boss
    f.add(B.ell((0, 0, 0.35), (1.15, 0.85, 1.1)), 0.05)
    f.add(B.box((0, -0.15, -0.8), (0.65, 0.6, 0.55), 0.2), 0.15)
    for sx in (-1, 1):
        f.sub(B.sphere((sx * 0.45, -0.8, 0.2), 0.32), 0.05)
    f.add(Ellipsoid(P(-4.2, -2.6, 16.4), (1.35, 1.2, 1.7)), 0.12)  # pouch
    f.add(Torus(P(-4.2, -2.4, 17.8), (0, 0, 1), 0.75, 0.32), 0.08)

    # ================= the ground of Gehenna
    f.add(_slab((6.6, -7.6), 6.0, H - 0.6, H + 5.9, (0.05, 0.06), seed + 5, stone), 0.1)
    f.add(_slab((10.4, -9.8), 4.6, H - 0.6, H + 2.9, (-0.08, 0.05), seed + 6, stone), 0.1)
    f.add(_slab((2.2, -4.2), 4.2, H - 0.6, H + 2.2, (0.06, -0.08), seed + 7, stone), 0.1)
    for x, y, r, h in ((-3.0, 14.6, 2.4, 8.6), (-7.0, 15.6, 2.2, 5.6), (-1.6, 18.6, 2.2, 5.2), (-10.6, 13.6, 2.0, 3.6), (-5.6, 19.2, 1.9, 3.0)):
        th = 0.3

        def hexa(X, Y, Z, x=x, y=y, r=r, h=h, th=th):
            dx, dy = X - x, Y - y
            d = np.maximum.reduce([np.abs(dx * math.cos(a) + dy * math.sin(a)) for a in (th, th + math.pi / 3, th + 2 * math.pi / 3)]) - r * 0.87
            return np.maximum(d, Z - H - h - 0.14 * dx + 0.1 * dy) + 0.5 * stone(X, Y, Z)
        f.add(Func(hexa, (x - r - 0.4, y - r - 0.4, H - 0.7), (x + r + 0.4, y + r + 0.4, H + h + 1.0)), 0.05)
    # lava crust: a raised, split welt with beads in the split
    crack = spline([P(-20.5, 6.0, 0.2), P(-16.4, 2.4, 0.2), P(-15.6, -3.0, 0.2), P(-11.0, -6.4, 0.2), P(-7.0, -8.0, 0.2)], 8)
    f.add(Tube(crack, np.interp(np.linspace(0, 1, len(crack)), [0, 0.2, 0.8, 1], [0.6, 1.5, 1.4, 0.6])), 0.5)
    f.sub(Tube([p + UP * 1.35 for p in crack[2:-2]], np.full(len(crack) - 4, 0.62)), 0.15)
    for i in range(4, len(crack) - 3, 3):
        f.add(Sphere(crack[i] + UP * 0.75, 0.62), 0.1)
    # cloven round shield leaning on the slab's left
    S = Local(P(-8.6, -14.2, 2.3), rot_matrix(24, -14, 0))
    f.add(S.ell((0, 0, -0.2), (5.0, 5.0, 1.1)), 0.05)
    f.add(Torus(S.p((0, 0, -0.1)), S.R[:, 2], 4.8, 0.62), 0.08)
    f.add(S.ell((0, 0, 0.8), (1.5, 1.5, 1.1)), 0.05)
    for a in np.arange(0.3, 6.4, math.pi / 4):
        f.add(S.sphere((4.8 * math.cos(a), 4.8 * math.sin(a), 0.5), 0.5), 0.05)
    for x in (-2.6, 2.6):
        f.sub(S.cone((x, -4.0, 1.15), (x, 4.0, 1.15), 0.32), 0.05)
    f.sub(S.box((1.2, 3.4, 0.6), (0.55, 3.2, 1.9), 0.1, rot_matrix(0, 0, 24)), 0.05)  # the axe's cut
    # helmet on its side
    Q = Local(P(-1.0, -19.2, 1.5), rot_matrix(18, 24, 30))
    f.add(Q.ell((0, 0, 0), (2.4, 2.6, 2.5)), 0.05)
    f.add(Torus(Q.p((0, 0, -0.5)), Q.R[:, 2], 2.55, 0.5), 0.06)
    f.add(Tube([Q.p((0, 2.6 * math.sin(a), 2.5 * math.cos(a))) for a in np.linspace(-1.5, 1.5, 12)], np.full(12, 0.45)), 0.05)
    # sword driven into the ground behind the right foot
    a, d = P(-17.2, 10.4, -0.5), _n((-0.1, 0.12, 1.0))
    M = rot_matrix(-7, -6, 35)
    f.add(Box(a + d * 4.4, (1.05, config.fdm_pick(0.45, 0.5), 4.8), 0.15, M), 0.05)
    f.add(Cone(a + d * 9.4 - M[:, 0] * 2.5, a + d * 9.4 + M[:, 0] * 2.5, 0.62), 0.08)
    f.add(Cone(a + d * 9.4, a + d * 12.4, 0.6), 0.08)
    f.add(Sphere(a + d * 12.8, 1.0), 0.08)
    for x, y, r in ((13.4, 4.6, 1.5), (18.8, -8.0, 1.3), (-19.6, -5.0, 1.3), (4.6, -18.6, 1.2), (8.8, 19.6, 1.4), (0.2, 6.8, 1.0), (15.6, 15.0, 1.1),
                    (-13.0, 17.4, 1.2), (-14.6, -10.6, 0.9), (4.8, 11.2, 0.9)):
        f.add(Displace(Ellipsoid(P(x, y, 0.2), (r * 1.25, r, r * 0.85), rot_matrix(8, 11, 53 * x)), stone, 0.45), 0.2)

    if config.FDM:
        f.d -= GROW
    # ---- trim to the base
    X, Y, Z = f.grid()
    Zf = np.broadcast_to(Z, f.d.shape)
    rad = np.broadcast_to(np.sqrt(X ** 2 + Y ** 2), f.d.shape)
    f.d = np.maximum(f.d, (H - 0.6) - Zf).astype(np.float32)
    f.d = np.where(Zf < H + 0.4, np.maximum(f.d, rad - (R_top - 0.2)), f.d).astype(np.float32)
    f.d = np.maximum(f.d, rad - (R_b - 0.05)).astype(np.float32)
    f.fill_voids()
    HEAD_TOP = float(K.p((0, 0.2, 2.3))[2] - H)
    base, _ = textured_base(D, "rocky", seed=seed)
    parts = (base + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


def measure_height(m):
    """Top of the skull, without the horns or wings, above the base top."""
    return HEAD_TOP

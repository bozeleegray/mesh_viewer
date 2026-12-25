"""Mezzoloth, Medium, 25 mm base: a beetle-shelled, four-armed fiend soldier who fights for whoever pays.

It stands on a slope of black basalt with its trident grounded, both right hands on the haft. The upper left claw is
open to strike; the lower left dangles the purse it was hired with, and coins have already spilled from it.

Head: wide and low under the shell's front edge, with bulging faceted eyes, a forked brow horn, toothed sickle
mandibles, palps and clubbed antennae.
Body: a rimmed pronotum over the shoulders, two grooved wing cases with a seam and flared points, and belly plates.
Limbs: `arthro` podomeres, keeled and spurred; three-fingered claws; two-clawed feet on back-bent legs.
Trident: leaf-bladed centre tine, two barbed side tines, collar, grip binding and a butt spike.

Base (rocky): hexagonal basalt columns, a split lava crust with molten beads, a cloven helmet and the coins.

No SRD stat block, so the base is engraved with the name only. Size (Medium), the trident, the claws and the home
plane (Gehenna) are from the summary at https://www.aidedd.org/monster/mezzoloth; the pose and scene are original.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix
from detailed.arthro import jointed_ops
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.undead import Tube, ik, spline

META = {"name": "Mezzoloth", "diam": 25.0, "size": "M", "height": 27.0, "color": (158, 162, 142)}
TAGS = {"category": "monster", "race": "mezzoloth", "creature_type": "fiend", "role": "soldier",
        "weapons": ["trident", "claws"], "gear": ["coin purse"], "armor": "none",
        "features": ["four arms", "beetle carapace", "mandibles", "faceted eyes", "antennae", "clawed feet"],
        "pose": "standing with a grounded trident, one claw raised, dangling a purse"}
HEAD_TOP = None


def _taper(r0, r1, n, p=1.4):
    return r0 + (r1 - r0) * np.linspace(0, 1, n) ** p


def _saw(t):
    q = t - np.floor(t)
    return np.where(q < 0.84, q / 0.84, (1 - q) / 0.16)


def _local(c, R, fn):
    """fn(x, y, z) of the coordinates in the frame R at c."""
    c, R = np.asarray(c, float), np.asarray(R, float)

    def g(X, Y, Z):
        d = X - c[0], Y - c[1], Z - c[2]
        return fn(*(R[0, i] * d[0] + R[1, i] * d[1] + R[2, i] * d[2] for i in range(3)))
    return g


def _horn(f, pts, r0, r1, k=0.12, p=1.4, n=6):
    q = spline(pts, n)
    f.add(Tube(q, _taper(r0, _tip(r1), len(q), p)), k)
    return q


def _limb(f, pts, prof, up, k=0.5, flat=0.88):
    ops = []
    jointed_ops(ops, pts, prof, up=up, flat=flat, k_base=k, k_rest=0.12, membrane=0.95, keels=4,
                keel_amp=config.fdm_pick(0.13, 0.0), square=2.5)
    f.apply_ops(ops)


def _grip(f, p, axis, wrist, r):
    """Claw closed round a haft (radius r) at p: a palm on the wrist's side, three fingers and an opposed thumb."""
    a = _n(axis)
    w = np.asarray(wrist, float) - p
    w = _n(w - a * (w @ a))
    s = np.cross(a, w)
    fr = config.fdm_pick(0.42, 0.55)
    R = r + fr * 0.75
    f.add(Ellipsoid(p + w * (r + 0.6), (0.85, 0.75, 1.35), np.stack([s, w, a], 1)), 0.3)
    for dz, sg, a1 in ((0.98, 1, 235), (0.0, 1, 245), (-0.98, 1, 235), (0.45, -1, 120)):
        q = [p + a * dz + (w * math.cos(t) + s * sg * math.sin(t)) * R
             for t in np.radians(np.linspace(20, a1, 14))]
        f.add(Tube(q, _taper(fr * 1.12, fr * 0.8, len(q))), 0.06)
        t = math.radians(80)
        f.add(Sphere(p + a * dz + (w * math.cos(t) + s * sg * math.sin(t)) * (R + 0.08), fr * 1.25), 0.08)  # knuckle


def _claw(f, wr, d, palm, ln):
    """Open claw: three spread, hooked fingers along d and a thumb, curling toward `palm`."""
    d = _n(d)
    n = _n(np.asarray(palm, float) - d * float(np.dot(palm, d)))
    s = np.cross(d, n)
    f.add(Ellipsoid(wr + d * 0.95, (1.35, 0.8, 1.35), np.stack([s, n, d], 1)), 0.35)
    for sp, off, l in ((-0.55, -0.85, 0.92), (0.0, 0.0, 1.05), (0.55, 0.85, 0.92)):
        b = wr + d * 1.7 + s * off
        e = _n(d + s * sp)
        k1 = b + e * ln * 0.42 - n * 0.25
        k2 = k1 + _n(e + n * 0.45) * ln * 0.3 * l
        f.add(Cone(b, k1, 0.62, 0.52), 0.15)
        f.add(Sphere(k1 - n * 0.05, 0.64), 0.08)
        _horn(f, [k1, k2, k2 + _n(e * 0.6 + n) * ln * 0.34 * l], 0.55, 0.2, 0.06)
    for sg in (1,):
        b = wr + d * 0.7 + s * sg * 1.1
        k1 = b + _n(s * sg + n * 0.6 + d * 0.2) * ln * 0.34
        f.add(Cone(b, k1, 0.62, 0.52), 0.15)
        f.add(Sphere(k1, 0.6), 0.08)
        _horn(f, [k1, k1 + _n(s * sg * 0.3 + n + d * 0.5) * ln * 0.25, k1 + _n(n + d) * ln * 0.5], 0.52, 0.2, 0.06)


class _Blade(Func):
    """Leaf blade of diamond section from c along the frame's third axis: half width w, half thickness t, length ln."""

    def __init__(self, c, M, w, t, ln):
        c = np.asarray(c, float)
        e = 0.33  # half thickness kept at the edge

        def fn(x, y, z):
            q = np.clip(z / ln, 0, 1)
            hw = np.interp(q, [0, 0.12, 0.32, 0.6, 0.85, 1.0], [0.3, 0.7, 1.0, 0.8, 0.42, 0.16]) * w
            ht = np.maximum(t * (1 - np.abs(x) / (w * 1.15)), config.fdm_pick(e, 0.6)) * np.interp(q, [0, 0.8, 1], [1, 1, 0.75])
            return np.maximum(np.maximum(np.abs(x) - hw, np.abs(y) - ht) * 0.85, np.maximum(-z, z - ln))
        super().__init__(_local(c, M, fn), np.minimum(c, c + M[:, 2] * ln) - w - 0.3, np.maximum(c, c + M[:, 2] * ln) + w + 0.3)


def _trident(f, a, b, tines):
    """Trident from butt a to collar b; the tines spread along `tines`."""
    d = _n(b - a)
    s = _n(np.asarray(tines, float) - d * float(np.dot(tines, d)))
    n = np.cross(d, s)
    M = np.stack([s, n, d], 1)
    r = config.fdm_pick(0.52, 0.6)
    f.add(Cone(a - d * 0.6, b, r), 0.0)
    f.add(Cone(a + d * 0.2, a + d * 1.6, 0.85, 0.7), 0.1)
    for z in (0.0, 0.75, 1.5):
        f.add(Torus(b - d * (1.9 - z), d, r + 0.1, 0.32), 0.05)
    f.add(Ellipsoid(b + d * 0.2, (1.2, 0.75, 0.95), M), 0.25)
    th = config.fdm_pick(0.48, 0.62)
    # centre tine: a leaf blade with a mid-rib
    f.add(Cone(b, b + d * 3.0, 0.6, 0.5), 0.15)
    f.add(_Blade(b + d * 2.4, M, config.fdm_pick(1.35, 1.15), th * 1.15, 5.9), 0.08)
    for g in (-1, 1):
        q = _horn(f, [b, b + s * g * 1.35 + d * 0.35, b + s * g * 2.35 + d * 1.6, b + s * g * 2.35 + d * 3.6,
                      b + s * g * 2.3 + d * 5.0], 0.62, 0.24, 0.12, 2.5)
        f.add(_Blade(b + s * g * 2.3 + d * 2.5, M, config.fdm_pick(0.85, 0.62), th * 1.15, 4.0), 0.08)
        if config.FDM:  # no room for a printable barb
            continue
        m = b + s * g * 2.45 + d * 3.4
        _horn(f, [m, m + s * g * 0.5 - d * 0.35, m + s * g * 0.95 - d * 1.05], 0.5, 0.26, 0.1, n=4)  # barb


def build(seed=1144):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    fdm = config.FDM
    f = Field((-R_b - 0.4, -R_b - 0.4, H - 0.7), (R_b + 0.4, R_b + 0.4, H + 37.0), config.vox(config.fdm_pick(0.124, 0.132)))
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    up = np.array([0, 0, 1.0])
    grit = Noise3(0.8, seed + 1)
    stone = lambda X, Y, Z: 0.22 * grit(X, Y, Z)  # noqa: E731

    # ---- trunk, leaning forward: belly plates, then the shell behind
    chest = P(0, 0.6, 16.8)
    Mc = rot_matrix(14, 0, 0)
    C = Local(chest, Mc)
    bc = C.p((0, -0.3, -3.0))
    f.add(Displace(Ellipsoid(bc, (4.2, 3.5, 6.6), Mc),
                   _local(bc, Mc, lambda x, y, z: -0.36 * _saw((-z - 0.03 * x * x) / 1.65)), 0.4))
    f.add(C.ell((0, -0.4, 2.0), (4.9, 3.2, 3.2)), 0.8)
    for sx in (-1, 1):  # breast plates
        f.add(C.ell((sx * 1.75, -2.5, 1.5), (1.9, 1.2, 1.6), rot_matrix(0, sx * 18, 0)), 0.15)
    for sx in (-1, 1):  # wing cases, striate, flared to a point
        ec, Re = C.p((sx * 2.05, 2.2, -2.2)), Mc @ rot_matrix(-5, sx * -5, 0)
        amp = config.fdm_pick(0.17, 0.0)
        str_ = _local(ec, Re, lambda x, y, z: amp * np.clip(np.cos(2 * np.pi * (x + 0.02 * x * np.abs(z)) / 1.05) - 0.25, 0, 1)
                      * np.clip(y - 0.4, 0, 1))
        f.add(Displace(Ellipsoid(ec, (3.05, 3.0, 8.0), Re), str_, 0.2), 0.05)
        _horn(f, [C.p((sx * 2.4, 3.0, -7.6)), C.p((sx * 2.8, 4.0, -9.8)), C.p((sx * 3.1, 5.2, -11.6))], 1.35, 0.3, 0.5, 1.0)
        rim = [C.p(p) for p in ((sx * 5.0, 1.6, 1.6), (sx * 5.25, 1.7, -2.0), (sx * 4.9, 2.2, -5.6), (sx * 3.5, 3.0, -8.8))]
        q = spline(rim, 6)
        f.add(Tube(q, np.full(len(q), 0.5)), 0.2)
    # pronotum: a rimmed shield over the shoulders with two short horns
    f.add(C.ell((0, 1.1, 4.2), (6.1, 4.2, 3.0)), 0.12)
    q = [C.p((6.15 * math.sin(a), 1.1 + 4.25 * math.cos(a) * 1.0, 3.2 + 0.5 * math.cos(2 * a)))
         for a in np.linspace(-math.pi * 0.72, math.pi * 0.72, 40)]
    f.add(Tube(q, np.full(len(q), 0.52)), 0.15)
    for sx in (-1, 1):
        _horn(f, [C.p((sx * 4.5, 0.8, 5.4)), C.p((sx * 6.0, 0.9, 7.0)), C.p((sx * 6.5, 0.6, 8.9))], 1.0, 0.25, 0.35)
        for y, z in ((3.7, 5.5), (4.7, 4.4)):
            f.add(C.sphere((sx * 1.7, y, z), 0.55), 0.25)
    # ---- legs: hip, high knee, hock, foot; the left one forward
    for sx, hip, knee, hock, ball, yaw in ((-1, P(-2.6, 0.8, 9.6), P(-6.4, -2.6, 10.4), P(-6.2, 3.6, 5.2), P(-6.6, 0.4, 1.0), -14),
                                           (1, P(2.6, 0.6, 9.6), P(6.0, -4.6, 10.0), P(6.4, 0.4, 4.8), P(6.2, -3.6, 1.0), 12)):
        f.add(Ellipsoid(hip, (2.3, 2.5, 2.4)), 0.6)
        _limb(f, [hip, knee, hock, ball], [(1.7, 2.0, 1.35, 0.4), (1.15, 1.45, 0.9, 0.35), (0.85, 1.0, 0.95, 0.5)],
              lambda i, sx=sx: (sx, 0, 0.4))
        f.add(Sphere(knee, 1.3), 0.15)
        f.add(Sphere(hock, 0.98), 0.12)
        o = _n(knee - (hip + hock) / 2)
        _horn(f, [knee + o * 0.4, knee + o * 1.8 + up * 0.35, knee + o * 2.6 + up * 1.2], 0.8, 0.25, 0.2)
        _horn(f, [hock, hock + [0, 1.4, 0.3], hock + [0, 2.2, 0.9]], 0.62, 0.25, 0.15)
        for t in (0.3, 0.55, 0.78):  # tibial spurs
            m = knee * (1 - t) + hock * t
            f.add(Cone(m, m + [sx * 1.6, 0.5, -0.5], 0.5, _tip(0.24)), 0.12)
        F = Local(ball, rot_matrix(0, 0, yaw))
        f.add(F.ell((0, -0.2, -0.1), (1.35, 1.5, 0.95)), 0.35)
        for g in (-1, 1):  # two forward claws
            _horn(f, [F.p((g * 0.6, -0.8, 0)), F.p((g * 1.15, -2.2, 0.55)), F.p((g * 1.35, -3.5, 0.15)), F.p((g * 1.25, -4.3, -0.75))],
                  0.78, 0.26, 0.15)
        _horn(f, [F.p((0, 0.8, -0.1)), F.p((0, 2.0, 0.1)), F.p((0, 2.8, -0.7))], 0.7, 0.28, 0.2)
    # ---- trident, grounded at its right
    ta, tb = P(-7.0, -8.2, 0.2), P(-7.9, -5.3, 26.2)
    td = _n(tb - ta)
    hr = config.fdm_pick(0.52, 0.6)
    g1, g2 = ta + td * 20.2, ta + td * 13.6
    if not fdm:  # grip binding between the hands
        q = [ta + td * (15.2 + 3.4 * t) + (np.array([math.cos(a), math.sin(a), 0])) * hr
             for t, a in zip(np.linspace(0, 1, 90), np.linspace(0, 2 * math.pi * 6, 90))]
        f.add(Tube(q, np.full(len(q), 0.18)), 0.05)
    # ---- arms: (shoulder, wrist, pole for the elbow, upper, fore)
    w_ul, w_ll = P(7.5, -4.6, 21.8), P(5.8, -6.4, 14.4)
    arms = ((C.p((-5.0, -0.8, 3.0)), g1 + _n([0.55, 1.0, -0.15]) * 1.9, (-1.0, 0.7, -0.35), 5.0, 4.8, 1.0),
            (C.p((-3.9, -1.9, -0.6)), g2 + _n([0.75, 1.0, 0.0]) * 1.8, (-1.0, 0.5, -0.8), 4.0, 4.0, 0.88),
            (C.p((5.0, -0.8, 3.0)), w_ul, (0.8, 0.9, -1.0), 5.2, 5.2, 1.0),
            (C.p((3.9, -1.9, -0.6)), w_ll, (1.0, 0.6, -0.7), 4.3, 4.3, 0.88))
    for sh, wr, pole, a, b, s in arms:
        el = ik(sh, wr, a, b, pole)
        sg = math.copysign(1, sh[0])
        f.add(Ellipsoid(sh, np.array([1.9, 1.9, 1.9]) * s), 0.45)
        _limb(f, [sh, el, wr], [(1.15 * s, 1.35 * s, 1.0 * s, 0.45), (0.95 * s, 1.3 * s, 0.85 * s, 0.4)], (sg, 0, 0.6), 0.35)
        f.add(Sphere(el, 1.08 * s), 0.12)
        o = _n(el - (sh + wr) / 2)
        lim = 0.8 if np.hypot(*(el + o * 2.4)[:2]) > 11.9 else 1.0
        _horn(f, [el, el + o * 1.3 * lim, el + o * 2.1 * lim + up * 0.5], 0.72, 0.25, 0.15)
        if s == 1.0:  # shoulder plate
            f.add(Displace(Ellipsoid(sh + [sg * 0.5, 0, 0.5], (2.1, 2.2, 1.9), rot_matrix(0, sg * 30, 0)),
                           lambda X, Y, Z, z0=sh[2]: -0.25 * _saw((z0 - Z) / 1.3), 0.3), 0.08)
    _grip(f, g1, td, arms[0][1], hr)
    _grip(f, g2, td, arms[1][1], hr)
    _claw(f, w_ul, (0.0, -0.1, 1.0), (-0.45, -1.0, 0), 3.3)
    # ---- purse on its cord, held in the lower left claw
    pc = P(5.8, -7.9, 9.4)
    knot = pc + up * 2.5
    _grip(f, pc + up * 3.9, (1.0, 0.15, 0), w_ll, 0.45)
    f.add(Cone(pc + up * 3.9 - [1.5, 0.2, 0], pc + up * 3.9 + [1.5, 0.2, 0], 0.5), 0.05)
    f.add(Cone(knot - up * 0.4, pc + up * 4.0, 0.62, 0.55), 0.1)
    fold = _local(pc, np.eye(3), lambda x, y, z: config.fdm_pick(0.16, 0.0) * np.cos(9 * np.arctan2(y, x)) * np.clip((z + 0.6) / 2, 0, 1))
    f.add(Displace(Ellipsoid(pc, (1.95, 1.85, 1.9)), fold, 0.2), 0.05)
    f.add(Cone(pc + up * 1.2, knot, 1.25, 0.72), 0.3)
    f.add(Torus(knot - up * 0.1, up, 0.72, 0.36), 0.05)
    f.add(Displace(Cone(knot, knot + up * 0.75, 0.6, 1.05), fold, 0.2), 0.1)
    for j in range(5):  # coins pressing through the leather
        a = -math.pi / 2 + (j - 2) * 0.62
        f.add(Sphere(pc + [1.55 * math.cos(a), 1.5 * math.sin(a), -0.7 + 0.5 * (j % 2)], 0.62), 0.12)
    # ---- head, low under the shell's front edge
    hc = P(0.3, -5.2, 21.0)
    Mh = rot_matrix(10, 0, 10)
    K = Local(hc, Mh)
    f.add(Cone(C.p((0, -1.0, 3.6)), K.p((0, 1.0, 0)), 2.7, 2.3), 0.4)
    f.add(K.ell((0, 0, 0), (2.9, 2.5, 2.05)), 0.25)
    f.add(K.ell((0, -1.7, -0.75), (1.9, 1.3, 1.3)), 0.3)
    f.add(K.ell((0, -2.6, -0.3), (1.25, 0.7, 0.6)), 0.12)  # clypeus
    for sx in (-1, 1):
        ec = K.p((sx * 2.35, -1.1, 0.5))
        en = _n(Mh @ np.array([sx, -0.75, 0.3]))
        f.add(Sphere(ec, 1.2), 0.05)
        u = _n(np.cross(en, up))
        v = np.cross(u, en)
        for ring, m in ((0.0, 1), (0.48, 6), (0.95, 11)):
            for j in range(m):
                a = 2 * math.pi * j / m
                w = en * math.cos(ring) + (u * math.cos(a) + v * math.sin(a)) * math.sin(ring)
                f.add(Sphere(ec + w * 1.05, 0.32), 0.03)
        _horn(f, [K.p((sx * 0.7, -2.0, 1.1)), K.p((sx * 2.0, -1.5, 1.85)), K.p((sx * 3.4, 0.0, 1.8))], 0.52, 0.4, 0.15)  # brow
        # forked brow horn
        _horn(f, [K.p((sx * 0.15, -1.2, 1.5)), K.p((sx * 0.35, -2.2, 3.0)), K.p((sx * 1.15, -2.7, 4.2)), K.p((sx * 1.55, -2.5, 5.3))],
              0.85, 0.25, 0.2)
        # sickle mandibles, toothed inside
        q = _horn(f, [K.p((sx * 1.35, -1.9, -1.2)), K.p((sx * 2.45, -3.2, -1.9)), K.p((sx * 2.2, -4.7, -2.7)), K.p((sx * 0.75, -5.4, -3.3))],
                  0.88, 0.25, 0.12)
        inn = Mh @ np.array([-sx, 0.1, -0.1])
        for i in (8, 12):
            f.add(Cone(q[i], q[i] + inn * 1.25, 0.48, _tip(0.2)), 0.06)
        _horn(f, [K.p((sx * 0.6, -2.0, -1.7)), K.p((sx * 0.85, -2.9, -2.8)), K.p((sx * 0.5, -3.0, -4.0))], 0.45, 0.36, 0.1, 1)  # palp
        # antenna, swept back, clubbed
        q = spline([K.p((sx * 1.7, -1.7, 1.3)), K.p((sx * 2.9, -2.0, 3.0)), K.p((sx * 3.5, -0.6, 5.0)), K.p((sx * 3.5, 1.4, 6.6))], 6)
        ar = config.fdm_pick(0.36, 0.55)
        f.add(Tube(q, np.full(len(q), ar)), 0.1)
        e = _n(q[-1] - q[-2])
        for j in range(3):
            f.add(Sphere(q[-1] + e * (0.1 + 0.62 * j), 0.62 - 0.05 * j), 0.05)
    # ---- shell texture
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.4
    Xb, Yb, Zb = (np.broadcast_to(q, f.d.shape)[band] for q in (X, Y, Z))
    n1, n2 = Noise3(1.1, seed + 3), Noise3(0.45, seed + 4)
    f.d[band] += (0.05 * n1(Xb, Yb, Zb) + 0.035 * n2(Xb, Yb, Zb)).astype(np.float32)
    _trident(f, ta, tb, (1, 0.1, 0))
    # ---- ground: basalt columns, crusted lava, a cloven helmet, coins
    def column(x, y, r, ht, rot, tilt):
        c, s = math.cos(rot), math.sin(rot)
        n = _n([tilt * c, tilt * s, 1.0])
        top = P(x, y, ht)

        def fn(X, Y, Z):
            dx, dy = X - x, Y - y
            d = np.maximum.reduce([dx * math.cos(rot + k * math.pi / 3) + dy * math.sin(rot + k * math.pi / 3) for k in range(6)]) - r
            t = (X - top[0]) * n[0] + (Y - top[1]) * n[1] + (Z - top[2]) * n[2]
            return np.maximum(d, t) + stone(X, Y, Z) * 0.5
        f.add(Func(fn, P(x - r * 1.3, y - r * 1.3, -0.6), P(x + r * 1.3, y + r * 1.3, ht + 0.8)), 0.05)
    for x, y, r, ht, rot, tl in ((-0.6, 9.0, 1.6, 5.4, 0.2, 0.2), (2.8, 8.6, 1.6, 3.6, 0.25, -0.15), (-3.9, 8.4, 1.55, 3.0, 0.2, 0.1),
                                 (1.2, 6.0, 1.5, 2.2, 0.2, 0.1), (5.7, 7.2, 1.4, 1.9, 0.3, 0.2), (-6.9, 7.0, 1.4, 1.6, 0.2, -0.1)):
        column(x, y, r, ht, rot, tl)
    for x, y, r in ((9.6, 3.0, 1.1), (-9.9, 3.2, 1.0), (-10.0, -2.6, 0.9), (1.2, 1.2, 1.0), (-3.0, -2.6, 0.8), (9.9, 0.4, 0.7)):
        f.add(Displace(Ellipsoid(P(x, y, 0.15), (r * 1.2, r, r * 0.8), rot_matrix(8, 11, 53 * x)), stone, 0.3), 0.2)
    lava = spline([P(-2.6, 3.8, 0.3), P(-1.2, 0.2, 0.3), P(1.6, -2.4, 0.3), P(1.4, -5.0, 0.3), P(2.6, -7.6, 0.2)], 7)
    for i, p in enumerate(lava):  # raised crust, split by a channel with molten beads in it
        w = 1.75 + 0.35 * math.sin(i * 1.9)
        f.add(Displace(Ellipsoid(p - up * 0.2, (w, w, 1.0)), stone, 0.3), 0.3)
    zig = [p + np.array([0.3 * (-1) ** i, 0, config.fdm_pick(0.9, 0.95)]) for i, p in enumerate(lava)]
    f.sub(Tube(zig, [0.38 + 0.1 * math.sin(i * 1.3) for i in range(len(zig))]), 0.05)
    for i in range(2, len(lava) - 1, 5):
        f.add(Sphere(zig[i] - up * 0.3, 0.5), 0.08)
    S = Local(P(-2.2, -8.4, 1.25), rot_matrix(-16, 20, 24))  # cloven helmet
    f.add(S.ell((0, 0, 0), (2.1, 2.3, 2.0)), 0.1)
    f.add(Tube([S.p((2.15 * math.cos(a), 2.35 * math.sin(a), -0.35)) for a in np.linspace(0, 2 * math.pi, 33)], np.full(33, 0.38)), 0.05)
    f.add(Tube([S.p((0, 2.25 * math.cos(a), 2.05 * math.sin(a))) for a in np.linspace(0.1, math.pi - 0.1, 15)], np.full(15, 0.42)), 0.08)
    f.sub(S.ell((0, -2.2, -0.75), (0.95, 0.9, 0.5)), 0.06)
    f.sub(S.cone((0.5, -1.9, 2.0), (1.9, 1.5, 1.4), 0.34), 0.05)
    for x, y, z, a in ((6.4, -9.4, 0.55, 5), (8.2, -7.6, 0.5, -8), (5.2, -10.2, 0.75, 22), (8.9, -5.6, 0.5, 6), (7.0, -8.3, 0.95, -14),
                       (4.6, -8.4, 0.5, 0)):
        n = rot_matrix(a, a * 0.7, 0) @ up
        c = P(x, y, z)
        f.add(Cone(c - n * 0.02, c + n * 0.02, 0.3), 0.0)
        f.add(Func(lambda X, Y, Z, c=c, n=n: _coin(X, Y, Z, c, n), c - 1.2, c + 1.2), 0.03)
    if fdm:  # thicken every claw, spur and tine for a 0.4 mm nozzle
        f.d -= 0.15
    # ---- trim to the base
    Zf = np.broadcast_to(Z, f.d.shape)
    rad = np.broadcast_to(np.sqrt(X ** 2 + Y ** 2), f.d.shape)
    f.d = np.maximum(f.d, (H - 0.6) - Zf).astype(np.float32)
    f.d = np.where(Zf < H + 0.4, np.maximum(f.d, rad - (R_top - 0.2)), f.d).astype(np.float32)
    f.d = np.maximum(f.d, rad - (R_b - 0.05)).astype(np.float32)
    HEAD_TOP = float(K.p((0, 0, 2.05))[2] - H)
    base, _ = textured_base(D, "rocky", seed=seed)
    parts = (base + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


def _coin(X, Y, Z, c, n, r=0.95, t=0.46):
    """Coin with a raised rim (resin), axis n."""
    t = config.fdm_pick(t, 0.5)
    dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
    a = dx * n[0] + dy * n[1] + dz * n[2]
    q = np.sqrt(np.maximum(dx * dx + dy * dy + dz * dz - a * a, 0))
    return np.maximum(q - r, np.abs(a) - np.where(q > r - 0.25, t, t - config.fdm_pick(0.12, 0.0)))


def measure_height(m):
    """Top of the skull, without the horns or the trident, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mezzoloth.py",
#  "items": [
#   {"id": "detail:mezzoloth", "name": "Mezzoloth", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.0, "preview": "dnd-minis/previews/detail/mezzoloth.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["abyss", "nine-hells"],
#     "features": ["antennae", "beetle carapace", "clawed feet", "faceted eyes", "four arms", "mandibles"],
#     "gear": ["coin purse"],
#     "pose": ["standing with a grounded trident, one claw raised, dangling a purse"],
#     "race": ["mezzoloth"],
#     "role": ["soldier"],
#     "weapons": ["claws", "trident"]}}
#  ]}
# ///

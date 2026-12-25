"""Nycaloth, Large, 50 mm base: a four-armed, bat-winged fiend for hire dropping onto a castle wall, greataxe overhead.

Body: a hulking, hunched trunk in pebbled scales, with belly plates and a row of spines from nape to tail. The upper
arms swing the axe over the head in both fists; the lower pair, set on the ribs under them, reach out with open claws.
Digitigrade legs: the right talons hook over the edge of a broken merlon, the left ones stand on the wall walk.
Head: a broad, short-muzzled hound's skull with a dropped, fanged jaw, deep eyes under a knotted brow, ragged ears and
horns that sweep out and forward.
Wings: `imp` panels between a heavy arm and three fingers, thrown up to brake the landing.
Axe: a double-bitted head with bevelled, crescent blades, a riveted socket, a spike, a wrapped haft and a spiked butt.

Base (flagstone): the wall walk, the merlon with its mortar courses, fallen blocks, and the defenders' standard,
snapped, its torn cloth lying over the rubble beside a dented shield.

No SRD stat block, so the base is engraved with the name only. The pose and scene are original.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix
from detailed.arms import Plate
from detailed.canine import _n
from detailed.folk import Torus
from detailed.imp import Panel, _Cyl
from detailed.membrane import polyline
from detailed.spined_devil import GROW, _horn, _limb, _taper, _tip
from detailed.undead import Tube, ik, spline

META = {"name": "Nycaloth", "diam": 50.0, "size": "L", "height": 46.0, "color": (98, 128, 84)}
TAGS = {"category": "monster", "race": "nycaloth", "creature_type": "fiend", "role": "mercenary shock trooper",
        "weapons": ["greataxe", "claws"], "gear": ["greataxe", "fallen standard", "shield", "broken merlon"], "armor": "none",
        "features": ["four arms", "bat wings", "horns", "fangs", "scales", "spines", "tail", "digitigrade"],
        "pose": "landing on a broken battlement, axe swung overhead"}
HEAD_TOP = None
UP = np.array([0, 0, 1.0])


def _hand(f, wr, d, palm, s):
    """Open hand of size s: palm, three hooked fingers fanned along d and an opposed thumb, curling toward `palm`."""
    d = _n(d)
    n = _n(np.asarray(palm, float) - d * float(np.dot(palm, d)))
    w = np.cross(d, n)
    f.add(Ellipsoid(wr + d * 0.9 * s, np.array([1.2, 0.75, 1.25]) * s, np.stack([w, n, d], 1)), 0.5)
    rows = [(wr + d * 1.5 * s + w * o * s, _n(d + w * sp), l) for sp, o, l in ((-0.5, -0.75, 0.9), (0.0, 0.0, 1.05), (0.5, 0.75, 0.9))]
    rows.append((wr + d * 0.5 * s - w * 0.85 * s, _n(-w + n * 0.5 + d * 0.45), 0.8))
    for b, e, l in rows:
        k1 = b + e * 1.35 * l * s - n * 0.15 * s
        k2 = k1 + _n(e + n * 0.5) * 1.05 * l * s
        f.add(Cone(b, k1, 0.52 * s, 0.46 * s), 0.25)
        f.add(Sphere(k1, 0.54 * s), 0.12)
        f.add(Cone(k1, k2, 0.46 * s, 0.4 * s), 0.1)
        _horn(f, [k2 - e * 0.2 * s, k2 + _n(e + n * 0.9) * 0.7 * s, k2 + _n(e * 0.5 + n) * 1.5 * s], 0.42 * s, 0.24, 0.08)


def _fist(f, p, axis, wrist, r):
    """Fist closed round a haft (radius r) at p: the palm on the wrist's side, four knuckled fingers, a thumb across."""
    a = _n(axis)
    w = wrist - p
    w = _n(w - a * (w @ a))
    s = np.cross(a, w)
    s = s if s[1] > 0 else -s  # the fingers start at the back and close toward the front
    fr = 0.58
    R = r + fr * 0.8
    f.add(Ellipsoid(p + w * (r + 0.75) + s * 0.3, (1.5, 1.15, 2.15), np.stack([np.cross(w, a), w, a], 1)), 0.35)
    f.add(Cone(wrist, p + w * (r + 0.9), 1.2, 1.15), 0.4)
    for i in range(4):
        dz = -1.62 + 1.08 * i
        ring = lambda t, k=0.0: p + a * dz + (w * math.cos(t) + s * math.sin(t)) * (R + k)  # noqa: E731
        q = [ring(t) for t in np.radians(np.linspace(30, 292, 16))]
        f.add(Tube(q, _taper(fr * 1.08, fr * 0.86, len(q))), 0.05)
        for t in (85, 175):  # knuckles
            f.add(Sphere(ring(math.radians(t), 0.12), fr * 1.16), 0.08)
        t = math.radians(292)
        _horn(f, [ring(t), ring(t + 0.35, 0.25), ring(t + 0.6, 0.75)], 0.42, 0.26, 0.05)
    q = [p + a * (2.0 - 0.055 * k) + (w * math.cos(t) - s * math.sin(t)) * (R + 0.15) for k, t in enumerate(np.radians(np.linspace(15, 72, 8)))]
    f.add(Tube(q, _taper(0.8, 0.62, len(q))), 0.15)


def _foot(f, c, fwd, drop, s=1.0):
    """Three-toed taloned foot at c; `drop` lowers the claw tips (toes hooked over an edge)."""
    fw = _n([fwd[0], fwd[1], 0])
    sd = np.cross(fw, UP)
    f.add(Ellipsoid(c + UP * 0.2, np.array([1.9, 2.0, 1.25]) * s, np.stack([sd, fw, UP], 1)), 0.6)
    for t in (-1, 0, 1):
        e = _n(fw + sd * t * 0.5)
        a = c + sd * t * 0.9 * s
        L = (3.7 if t == 0 else 3.3) * s
        q = spline([a, a + e * L * 0.55 + UP * 0.65, a + e * L - UP * (0.2 + 0.25 * drop)], 5)
        f.add(Tube(q, _taper(1.15 * s, 0.85 * s, len(q), 1.0)), 0.2)
        f.add(Sphere(a + e * L * 0.6 + UP * 0.55, 1.05 * s), 0.15)
        _horn(f, [a + e * (L - 0.4), a + e * (L + 1.0) - UP * (0.3 + 0.5 * drop), a + e * (L + 1.5) - UP * (0.9 + drop)], 0.7 * s, 0.26, 0.12)
    _horn(f, [c - fw * 1.0, c - fw * 2.4 + UP * 0.2, c - fw * 3.3 - UP * 0.7], 0.8 * s, 0.28, 0.25)


def _wing(f, sx, P):
    """Raised wing: arm, thumb hook, three fingers and the webs between them."""
    tm = config.fdm_pick(0.85, 1.0)
    q = lambda x, y, z: P(sx * x, y, z)  # noqa: E731
    sh, el, wr = q(3.2, 4.2, 33.6), q(9.6, 10.2, 37.6), q(12.8, 10.2, 48.0)
    fing = [[wr, q(16.4, 9.6, 53.2), q(20.4, 7.0, 56.0)], [wr, q(18.8, 10.8, 46.4), q(21.8, 8.2, 38.6)],
            [wr, q(17.0, 13.6, 38.0), q(17.2, 13.4, 26.6)]]
    low = [sh, q(4.4, 8.2, 27.0), q(6.4, 10.6, 21.0)]
    mid = q(10.6, 14.0, 25.4)
    hint = (0, 1, 0)
    for A, B, nu, sc, sag in ((fing[0], fing[1], 12, 0.32, 0.8), (fing[1], fing[2], 12, 0.34, 0.9),
                              ([el, wr] + fing[2][1:], [el, mid], 14, 0.2, 0.8), ([sh, el, mid], low, 14, 0.28, 1.0)):
        for _op, s, k in Panel(polyline(A), polyline(B), tm, nu, 7, sc, sag, hint).ops():
            f.add(s, k)
    f.add(Tube([sh, (sh + el) / 2 + UP * 0.5, el], [2.2, 1.7, 1.35]), 0.7)
    f.add(Tube([el, (el + wr) / 2 + [sx * 0.6, 0, 0], wr], [1.35, 1.15, 1.1]), 0.25)
    f.add(Sphere(el, 1.55), 0.25)
    f.add(Sphere(wr, 1.45), 0.25)
    for g in fing + [[el, mid]]:
        e = _n(g[-1] - g[-2])
        Q = spline(g + [g[-1] + e * 1.3], 6)
        f.add(Tube(Q, _taper(0.95, _tip(0.36), len(Q), 1.7)), 0.18)
        if len(g) == 3:
            f.add(Sphere(g[1], 1.05), 0.2)
    _horn(f, [wr, wr + [-sx * 0.6, -1.8, 1.6], wr + [-sx * 0.8, -3.6, 1.0]], 1.05, 0.3, 0.2)


def _axe(f, a, b, face):
    """Greataxe: butt a, head centre b; the bits lie along `face` and its opposite."""
    d = _n(b - a)
    v = _n(np.asarray(face, float) - d * float(np.dot(face, d)))
    n = np.cross(d, v)
    M = np.stack([v, n, d], 1)
    r = 0.88
    f.add(Cone(a, b + d * 2.6, r), 0.0)
    _horn(f, [a + d * 0.4, a - d * 1.0, a - d * 2.8], 1.25, 0.32, 0.15, 1.3)
    f.add(Torus(a + d * 0.4, d, 1.0, 0.45), 0.08)
    _horn(f, [b + d * 2.0, b + d * 3.6, b + d * 5.4], 1.15, 0.32, 0.15, 1.3)
    f.add(Box(b, (1.55, 1.35, 2.5), 0.35, M), 0.1)
    for z in (-2.5, 2.5):
        f.add(Torus(b + d * z, d, 1.05, 0.5), 0.1)
    arc = [(6.9 * math.sin(t), 2.0 + 6.6 * math.cos(t)) for t in np.radians(np.linspace(-72, 72, 25))]
    pts = [(-1.7, 0.8), (-2.2, 2.4), (-3.8, 3.4)] + arc + [(3.8, 3.4), (2.2, 2.4), (1.7, 0.8)]
    mask = [False, False, False] + [True] * 24 + [False] * 4
    for g in (-1, 1):
        f.add(Plate(b, d, v * g, pts, 1.5, config.fdm_pick(0.62, 0.95), 1.9, mask), 0.12)
        for w in (-1, 1):
            f.add(Sphere(b + v * g * 1.0 + n * w * 1.3, 0.5), 0.05)
            f.add(Sphere(b + v * g * 3.1 + n * w * 0.72, 0.5), 0.05)


def _scales(f, seed, z0, quiet, cell=1.25, depth=0.19):
    """Pebbled scales: Voronoi cells of points scattered on the skin, with a groove along the cell borders.
    quiet: (centre, radius) balls in which the grooves are only a third as deep (hands, feet, face)."""
    X, Y, Z = f.grid()
    skin = np.argwhere((np.abs(f.d) < 0.6 * f.h) & (np.broadcast_to(Z, f.d.shape) > z0))
    pts = f.lo + f.h * np.random.default_rng(seed).permutation(skin)
    keep = np.zeros(len(pts), bool)
    dead = np.zeros(len(pts), bool)
    tree = cKDTree(pts)
    for i in range(len(pts)):  # Poisson-disc thinning
        if not dead[i]:
            keep[i] = True
            dead[tree.query_ball_point(pts[i], cell * 0.82)] = True
    idx = np.argwhere((np.abs(f.d) < 0.6) & (np.broadcast_to(Z, f.d.shape) > z0))
    Q = f.lo + f.h * idx
    dd, _ = cKDTree(pts[keep]).query(Q, k=2, workers=-1)
    amp = np.full(len(Q), depth)
    for c, rad in quiet:
        amp = np.minimum(amp, depth * (0.33 + 0.67 * np.clip((np.linalg.norm(Q - c, axis=1) - rad) / 1.5, 0.0, 1.0)))
    g = np.clip(1.0 - (dd[:, 1] - dd[:, 0]) / 0.42, 0.0, 1.0)
    i = tuple(idx.T)
    f.d[i] += (amp * g * g * (3 - 2 * g) - 0.05).astype(np.float32)


def build(seed=1148):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    f = Field((-R_b - 0.4, -R_b - 0.4, H - 0.7), (R_b + 0.4, R_b + 0.4, H + 62.0), config.vox(config.fdm_pick(0.18, 0.183)))
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    rng = np.random.default_rng(seed)
    n3, n1 = Noise3(2.4, seed + 1), Noise3(0.8, seed + 2)
    stone = lambda X, Y, Z: 0.2 * n3(X, Y, Z) + 0.09 * n1(X, Y, Z)  # noqa: E731

    # ---- trunk
    pelvis, chest = P(0, 3.4, 20.6), P(0, 0.4, 29.4)
    C = Local(chest, rot_matrix(20, 0, 0))
    B = Local(P(0, 2.0, 24.4), rot_matrix(18, 0, 0))
    f.add(Ellipsoid(pelvis, (4.0, 3.2, 3.2)), 0.0)
    f.add(B.ell((0, 0, 0), (3.7, 3.0, 4.2)), 1.4)
    f.add(C.ell((0, 0, 0), (5.3, 3.8, 5.0)), 1.6)
    f.add(C.ell((0, 1.4, 3.2), (6.0, 3.2, 3.0)), 1.2)  # hunched shoulders
    for sx in (-1, 1):
        f.add(C.ell((sx * 2.5, -2.5, 2.2), (2.7, 1.8, 2.1), rot_matrix(0, sx * 12, 0)), 0.45)  # pectorals
        f.add(C.ell((sx * 2.9, 2.6, 0.6), (2.4, 1.7, 3.6), rot_matrix(0, sx * 14, 0)), 0.6)  # back
        f.add(C.ell((sx * 4.3, -0.4, -1.8), (1.6, 2.4, 2.4)), 0.7)  # ribs behind the lower arms
        f.add(Cone(C.p((sx * 1.6, 0.8, 5.0)), C.p((sx * 5.2, 0.8, 4.2)), 1.7, 1.7), 1.2)  # trapezius

    # ---- legs
    top_z = 9.0  # of the merlon
    quiet = []  # where the scales are fainter
    for sx, knee, hock, foot, fwd in ((-1, P(-8.0, -4.2, 20.6), P(-7.4, 3.0, 14.2), P(-6.6, -3.0, top_z + 0.9), (-0.15, -1.0)),
                                      (1, P(8.2, -2.8, 14.6), P(8.8, 5.4, 8.0), P(9.4, 1.6, 1.2), (0.3, -1.0))):
        hip = pelvis + np.array([sx * 2.6, 0, -0.4])
        _limb(f, hip, knee, ((0, 3.0), (0.4, 2.9), (0.85, 1.75), (1, 1.7)), 1.1)
        _limb(f, knee, hock, ((0, 1.7), (0.35, 2.0), (0.8, 1.15), (1, 1.2)), 0.4)
        _limb(f, hock, foot, ((0, 1.2), (0.5, 1.1), (1, 1.45)), 0.35)
        f.add(Sphere(knee, 1.85), 0.3)
        bk = _n(hock - knee)
        _horn(f, [hock, hock + [0, 1.6, 0.6], hock + [0, 3.0, 2.0]], 1.05, 0.3, 0.25)
        out = _n(np.array([sx * 0.2, -1.0, 0.5]) - bk * 0.2)
        _horn(f, [knee, knee + out * 1.9, knee + out * 3.1 + UP * 0.6], 1.2, 0.32, 0.3)
        quiet.append((foot + np.array([fwd[0], fwd[1], 0]) * 2.5, 4.0))
        _foot(f, foot, fwd, 1.0 if sx < 0 else 0.0, 1.0)

    # ---- upper arms and the axe haft
    hR, hL = P(-8.8, -2.6, 48.8), P(8.2, -4.4, 44.2)
    ax = _n(hR - hL)
    butt, head = hL - ax * 4.6, hR + ax * 8.2
    arms = []
    for sx, hd, pole in ((-1, hR, (-1.0, -0.1, 0.0)), (1, hL, (1.0, -0.1, 0.0))):
        sh = C.p((sx * 6.0, 0.4, 3.6))
        away = _n(sh + [sx * 4.0, 0, 2.0] - hd)
        wr = hd + away * 1.9
        el = ik(sh, wr, 8.6, 8.0, pole)
        arms.append((sx, sh, el, wr, hd))
        f.add(Sphere(sh, 2.6), 0.9)
        _limb(f, sh, el, ((0, 2.1), (0.45, 2.15), (0.85, 1.45), (1, 1.5)), 0.6)
        _limb(f, el, wr, ((0, 1.5), (0.3, 1.85), (0.85, 1.15), (1, 1.2)), 0.35)
        o = _n(el - (sh + wr) / 2)
        _horn(f, [el, el + o * 2.0, el + o * 3.6 + UP * 0.8], 1.15, 0.3, 0.25)
    # ---- lower arms, set on the ribs
    for sx, wr, pole, d, palm in ((-1, P(-10.6, -11.2, 24.6), (-1.0, 0.6, -0.5), (-0.15, -1.0, 0.15), (0.45, -0.25, -0.9)),
                                  (1, P(14.2, -7.2, 26.6), (0.4, 0.7, -1.0), (0.45, -0.7, 0.6), (-0.6, -0.6, 0.1))):
        sh = C.p((sx * 5.0, -0.9, -1.4))
        el = ik(sh, wr, 7.4, 7.2, pole)
        f.add(Sphere(sh, 2.1), 0.8)
        _limb(f, sh, el, ((0, 1.75), (0.45, 1.75), (0.88, 1.2), (1, 1.3)), 0.5)
        _limb(f, el, wr, ((0, 1.3), (0.3, 1.55), (0.85, 0.98), (1, 1.05)), 0.3)
        o = _n(el - (sh + wr) / 2)
        _horn(f, [el, el + o * 1.7, el + o * 3.0 + UP * 0.6], 1.0, 0.3, 0.2)
        _hand(f, wr, d, palm, 1.75)
        quiet.append((wr + _n(d) * 4.0, 4.6))
    # ---- tail: out behind, round the merlon, its barbed end lifting
    tail = spline([pelvis + [0, 1.4, -0.4], P(-0.6, 9.8, 17.0), P(-3.0, 15.0, 11.4), P(-8.6, 17.2, 7.4), P(-14.6, 14.2, 7.0),
                   P(-18.2, 8.6, 9.6), P(-18.8, 3.6, 14.0)], 8)
    f.add(Tube(tail, np.interp(np.linspace(0, 1, len(tail)), [0, 0.15, 0.55, 1], [2.6, 2.1, 1.35, 0.8])), 0.8)

    # ---- head
    K = Local(P(0, -6.0, 38.0), rot_matrix(6, 0, -12), 1.85)
    f.add(Cone(C.p((0, 0.2, 4.0)), K.p((0, 0.9, -0.2)), 3.0, 2.5), 0.9)
    f.add(K.ell((0, 0.3, 0.45), (1.9, 2.0, 1.6)), 0.5)
    f.add(K.ell((0, -1.6, -0.25), (1.3, 1.6, 0.85)), 0.5)  # muzzle
    f.add(K.ell((0, -2.95, 0.05), (0.72, 0.5, 0.45)), 0.2)  # nose
    f.add(K.ell((0, -1.15, -2.0), (1.25, 1.85, 0.6), rot_matrix(24, 0, 0)), 0.35)  # jaw
    for sx in (-1, 1):
        f.add(K.cone((sx * 1.4, 0.3, -0.3), (sx * 1.1, -0.4, -1.75), 0.72, 0.6), 0.4)
        f.add(K.ell((sx * 1.35, -0.7, -0.2), (0.6, 0.8, 0.5)), 0.3)  # cheekbone

    quiet.append((K.p((0, -1.6, -0.6)), 3.6))

    # ---- skin: scales over everything so far
    _scales(f, seed, H + 1.5, quiet)

    # ---- belly plates
    for j in range(6):
        z = -2.6 - 1.45 * j
        o = C.p((0, 0, z)) if j < 2 else B.p((0, 0, 2.2 - 1.45 * (j - 2)))
        q = f.surface_point(o, C.R @ np.array([0, -1.0, 0]), t_max=7.0)
        if q is not None:
            f.add(Ellipsoid(q + [0, 0.35, 0], (2.5 - 0.17 * j, 0.95, 0.92), C.R @ rot_matrix(-14, 0, 0)), 0.1)
    # ---- spines from the nape to the end of the tail
    for (y, z), L in zip(((2.6, 5.2), (3.9, 3.2), (4.1, 1.0), (3.8, -1.2)), (3.2, 3.6, 3.4, 3.0)):
        b = C.p((0, y - 0.6, z))
        d = _n(C.R @ np.array([0, 1.0, 0.35]))
        _horn(f, [b, b + d * L * 0.6, b + d * L + UP * L * 0.35], 1.15, 0.3, 0.3)
    for j in range(5, len(tail) - 4, 5):
        tg = _n(tail[j + 1] - tail[j - 1])
        u = _n(UP - tg * tg[2])
        t = j / len(tail)
        b, L = tail[j] + u * (1.5 - 0.9 * t), 2.9 - 1.5 * t
        _horn(f, [b, b + u * L * 0.6 - tg * -0.4, b + u * L + tg * L * 0.5], 0.95 - 0.35 * t, 0.28, 0.2)
    tip, td = tail[-1], _n(tail[-1] - tail[-4])
    side = _n(np.cross(td, (1.0, 0.3, 0)))
    for g in (-1, 0, 1):
        e = _n(td + side * g * 0.9)
        _horn(f, [tip - td * 0.5, tip + e * 1.8, tip + e * (4.2 if g == 0 else 3.0) - td * 0.4 * abs(g)], 0.95, 0.28, 0.3)

    # ---- face
    f.sub(K.ell((0, -2.05, -1.2), (1.5, 1.85, 0.52), rot_matrix(12, 0, 0)), 0.1)
    f.add(K.ell((0, -1.45, -1.72), (0.62, 1.5, 0.26), rot_matrix(20, 0, 0)), 0.12)  # tongue
    for sx in (-1, 1):
        f.sub(K.ell((sx * 0.92, -1.45, 0.5), (0.52, 0.62, 0.38), rot_matrix(0, sx * -22, 0)), 0.1)
        f.add(K.sphere((sx * 0.88, -1.08, 0.48), 0.36), 0.03)
        f.add(Tube(spline([K.p((sx * 0.14, -1.95, 0.55)), K.p((sx * 0.85, -1.62, 1.0)), K.p((sx * 1.85, -0.75, 1.3))], 5), np.linspace(0.62, 0.72, 11)), 0.18)
        f.sub(K.sphere((sx * 0.3, -3.35, 0.05), 0.15), 0.05)  # nostril
        if not config.FDM:
            for j in range(3):  # snarl wrinkles
                f.sub(K.cone((sx * 0.25, -2.35 + 0.3 * j, 0.62 + 0.04 * j), (sx * 0.95, -2.2 + 0.3 * j, 0.1), 0.07), 0.05)
        for x, y, ln, r in ((0.62, -2.75, 1.05, 0.3), (0.95, -2.1, 0.55, 0.25), (1.08, -1.45, 0.45, 0.25), (0.2, -3.0, 0.42, 0.22)):
            f.add(K.cone((sx * x, y, -0.62), (sx * x, y - 0.05, -0.7 - ln), r, _tip(0.24) / 1.85), 0.05)
        for x, y, z, ln in ((0.72, -2.55, -2.35, 1.15), (0.98, -1.75, -1.95, 0.6)):
            f.add(K.cone((sx * x, y, z), (sx * x * 1.03, y - 0.12, z + ln), 0.28, _tip(0.24) / 1.85), 0.06)
        # horns: out, forward and up
        h = [K.p((sx * 1.2, 0.1, 1.4)), K.p((sx * 2.6, 0.3, 2.0)), K.p((sx * 3.5, -0.7, 2.2)), K.p((sx * 3.5, -1.9, 2.9)), K.p((sx * 3.2, -2.3, 4.1))]
        q = _horn(f, h, 1.4, 0.32, 0.3, 1.5)
        for j in range(3, 14, 2):  # growth rings on the lower half
            f.add(Torus(q[j], _n(q[j + 1] - q[j - 1]), 1.4 - 1.08 * (j / (len(q) - 1)) ** 1.5 - 0.1, 0.32), 0.12)
        # ears: ragged, laid back below the horns
        f.add(Ellipsoid(K.p((sx * 2.35, 0.9, 0.25)), (1.0, 2.2, 0.62), K.R @ rot_matrix(18, sx * 20, -sx * 38)), 0.3)
        _horn(f, [K.p((sx * 2.5, 1.2, 0.3)), K.p((sx * 3.2, 2.0, 0.7)), K.p((sx * 3.7, 2.7, 1.3))], 0.85, 0.3, 0.3)
        for j in range(2):  # jaw spines
            b = K.p((sx * (1.2 - 0.1 * j), -0.5 - 0.7 * j, -1.95 - 0.25 * j))
            _horn(f, [b, b + K.R @ np.array([sx * 0.8, 0.5, -0.5]), b + K.R @ np.array([sx * 1.5, 1.2, -0.7])], 0.7, 0.28, 0.2)

    # ---- wings, then the axe in the fists
    for sx in (-1, 1):
        _wing(f, sx, P)
    _axe(f, butt, head, (0, -0.45, 0.9))
    for j in range(8):
        f.add(Torus(hL + (hR - hL) * (0.2 + 0.085 * j), _n(ax + 0.3 * np.cross(ax, UP)), 0.85, 0.32), 0.08)
    for sx, sh, el, wr, hd in arms:
        _fist(f, hd, ax, wr, 0.88)

    # ---- the merlon: courses of dressed blocks, its top broken
    mx, my = -7.2, 0.6
    Mm = rot_matrix(0, 0, 6)
    W = Local(P(mx, my, 0), Mm)
    for lev, (z, n) in enumerate(((1.2, 2), (4.1, 2), (7.0, 2))):
        off = 0.0 if lev % 2 else 1.6
        for j in range(n):
            x0, x1 = (-6.2, off) if j == 0 else (off, 6.2)
            c = W.p(((x0 + x1) / 2, rng.uniform(-0.15, 0.15), z))
            f.add(Displace(Box(c, ((x1 - x0) / 2 - 0.12, 5.6, 1.72), 0.4, Mm @ rot_matrix(rng.uniform(-1, 1), 0, rng.uniform(-1.2, 1.2))), stone, 0.3), 0.06)
    f.add(Displace(Box(W.p((-3.6, 3.0, 9.6)), (2.4, 2.4, 1.9), 0.4, Mm @ rot_matrix(6, -9, 14)), stone, 0.3), 0.15)  # what is left of the next course
    f.sub(Displace(Box(W.p((6.6, -5.4, 8.6)), (2.6, 2.4, 2.4), 0.3, rot_matrix(24, 30, 20)), stone, 0.3), 0.1)  # broken corner

    # ---- fallen blocks and chips
    for x, y, z, e, rot in ((13.8, 13.2, 1.4, (3.2, 2.2, 1.9), (12, -8, 35)), (5.6, 17.6, 1.0, (2.3, 1.9, 1.6), (-10, 14, -20)),
                            (17.4, -7.4, 0.9, (1.9, 1.6, 1.4), (14, 10, 50)), (-17.6, -8.0, 0.8, (1.8, 2.2, 1.4), (8, -14, 25))):
        f.add(Displace(Box(P(x, y, z), e, 0.4, rot_matrix(*rot)), stone, 0.3), 0.15)
    for j in range(16):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(11.0, 20.5)
        s = rng.uniform(0.6, 1.1)
        f.add(Displace(Box(P(r * math.cos(a), r * math.sin(a), 0.2), (s, s * 0.8, s * 0.7), 0.2, rot_matrix(*rng.uniform(-30, 30, 3))), stone, 0.3), 0.12)

    # ---- the snapped standard: staff, finial and torn cloth over the rubble
    s0, s1 = P(-9.0, -15.6, 1.0), P(12.6, -14.0, 1.6)
    d = _n(s1 - s0)
    f.add(Cone(s0, s1, 0.72), 0.1)
    for g in (-1, 0, 1):  # splintered end
        _horn(f, [s0, s0 - d * 1.2 + UP * 0.3 * g, s0 - d * (2.0 + 0.5 * g) + UP * 0.5 * g], 0.55, 0.3, 0.1)
    f.add(Sphere(s1, 1.05), 0.1)
    f.add(Ellipsoid(s1 + d * 2.0, (0.75, 0.55, 1.9), np.stack([np.cross(d, UP), UP, d], 1)), 0.15)
    cx0, cx1 = 0.4, 10.6

    def cloth(X, Y, Z):
        u, v = X, -14.4 - Y + 0.074 * X  # along the staff, away from it
        top = H + 0.95 + 0.45 + 0.55 * np.sin(1.25 * u + 0.5 * v) + 0.3 * np.sin(0.9 * v + 1.0) + 0.5 * np.exp(-(v / 1.0) ** 2)
        hem = 5.0 + 0.9 * np.sin(2.1 * u) + 0.6 * np.sin(4.7 * u + 1.0)
        return np.maximum(np.maximum(0.8 * (Z - top), H - 0.5 - Z), 0.8 * np.maximum(np.maximum(cx0 - u, u - cx1), np.maximum(-0.9 - v, v - hem)))
    f.add(Func(cloth, (cx0 - 0.3, -22.0, H - 0.6), (cx1 + 0.3, -12.0, H + 3.0)), 0.15)

    # ---- dented shield leaning on the wall walk
    Ms = rot_matrix(-24, 14, 0)
    sc = P(16.4, 1.2, 1.7)
    nrm = Ms @ UP
    f.add(_Cyl(sc, nrm, 3.9, 0.6, 0.2), 0.1)
    f.add(Torus(sc + nrm * 0.45, nrm, 3.7, 0.5), 0.06)
    f.add(Ellipsoid(sc + nrm * 0.5, (1.35, 1.35, 1.0), Ms), 0.1)
    for j in range(8):
        t = 2 * math.pi * j / 8
        f.add(Sphere(sc + Ms @ np.array([2.6 * math.cos(t), 2.6 * math.sin(t), 0.6]), 0.42), 0.05)
    f.sub(Box(sc + Ms @ np.array([-1.6, -2.6, 0.9]), (0.35, 1.8, 0.6), 0.15, Ms @ rot_matrix(0, 0, 30)), 0.05)  # axe cut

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
    HEAD_TOP = float(K.p((0, 0.3, 2.05))[2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    parts = (base + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


def measure_height(m):
    """Top of the skull, without the horns, wings or axe, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nycaloth.py",
#  "items": [
#   {"id": "detail:nycaloth", "name": "Nycaloth", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 46.0, "preview": "dnd-minis/previews/detail/nycaloth.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["abyss", "nine-hells"],
#     "features": ["bat wings", "digitigrade", "fangs", "four arms", "horns", "scales", "spines", "tail"],
#     "gear": ["broken merlon", "fallen standard", "greataxe", "shield"],
#     "pose": ["landing on a broken battlement, axe swung overhead"],
#     "race": ["nycaloth"],
#     "role": ["mercenary shock trooper"],
#     "weapons": ["claws", "greataxe"]}}
#  ]}
# ///

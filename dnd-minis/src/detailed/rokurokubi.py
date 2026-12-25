"""Rokurokubi, Medium, 25 mm base: the long-necked woman of Japanese folklore, an ordinary woman by day
whose neck stretches out while she sleeps, so her head can wander the house and lap the oil from the lamps.

Detail pass, sculpted from scratch. She kneels in seiza on a cushion, her body still and proper, while the
neck climbs out of her loosened collar, sweeps over in a high arch, drops behind her head and curls up into it.
The head hangs over a paper floor lantern (andon) with its tongue down in the oil dish.

Body: kimono folded over the thighs and under the knees, tabi soles behind, crossed collar bands set
back from the nape, broad patterned obi with cord, knot and drum bow (taiko), long hanging sleeves, plum
blossoms in relief. One hand rests on her lap, the other holds an open folding fan.
Head: narrow eyes, high smudged brows, shimada hairdo with combed strands, comb and hairpins.
Base: two tatami mats with cloth borders, a sake flask and cup, and a box pillow.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Local, Noise2, OpList, Sphere, rot_matrix
from detailed.undead import Tube, spline

META = {"name": "Rokurokubi", "diam": 25.0, "size": "M", "height": 27.0, "color": (196, 170, 160)}
TAGS = {"category": "monster", "race": "rokurokubi", "creature_type": "monstrosity", "role": "spirit",
        "weapons": [], "gear": ["kimono", "obi", "folding fan", "hair pins", "comb", "lantern", "sake flask"], "armor": "none",
        "features": ["long neck", "shimada hair", "long tongue", "lantern", "tatami"],
        "pose": "kneeling, neck arched over to a lantern"}
HEAD_TOP = None
BODY = (-2.3, 2.3)            # where she kneels
LAMP = np.array([5.3, -6.0])  # centre of the lantern
LAMP_H = 7.4


def _cyl(L, c, radii, half, rnd=0.2, fn=None):
    """Upright elliptic drum in the frame L: centre c, radii (rx, ry), half height; fn(angle, z) adds relief."""
    c = np.asarray(c, float)
    s = L.s
    ext = math.hypot(*radii) * s + 0.4

    def f(X, Y, Z):
        dx, dy, dz = X - L.c[0], Y - L.c[1], Z - L.c[2]
        x, y, z = [(L.R[0, i] * dx + L.R[1, i] * dy + L.R[2, i] * dz) / s - c[i] for i in range(3)]
        q = np.sqrt((x / radii[0]) ** 2 + (y / radii[1]) ** 2)
        d = (q - 1.0) * min(radii)
        if fn is not None:
            d = d + fn(np.arctan2(x, -y), z)
        e = np.abs(z) - half
        a, b = d + rnd, e + rnd
        return (np.minimum(np.maximum(a, b), 0) + np.sqrt(np.maximum(a, 0) ** 2 + np.maximum(b, 0) ** 2) - rnd) * s
    p = L.p(c)
    r = np.array([ext, ext, ext + half * s])
    return Func(f, p - r, p + r)


def _hand(o, wrist, along, palm, s=1.0, curl=0.2, side=1):
    """Slim hand: wrist, finger direction, palm normal; side puts the thumb on +/- the cross axis."""
    a = np.asarray(along, float) / np.linalg.norm(along)
    n = np.asarray(palm, float)
    n = n - a * (n @ a)
    n /= np.linalg.norm(n)
    c = np.cross(a, n) * side
    R = np.stack([c, n, a], 1)
    rf = config.r_feature
    o.add(Ellipsoid(wrist + a * 0.65 * s, np.array([0.72, 0.42, 0.95]) * s, R), 0.25)
    for i, (off, ln) in enumerate(((-0.55, 1.05), (-0.18, 1.3), (0.2, 1.35), (0.56, 1.15))):
        k = wrist + a * 1.25 * s + c * off * s
        m = k + a * ln * 0.55 * s + n * curl * 0.4 * s + c * off * 0.12
        t = m + a * ln * 0.5 * s + n * curl * 1.1 * s
        o.add(Cone(k, m, rf(0.3 * s), rf(0.28 * s)), 0.08)
        o.add(Cone(m, t, rf(0.28 * s), rf(0.24 * s)), 0.05)
    k = wrist + a * 0.5 * s + c * 0.6 * s
    o.add(Cone(k, k + (a * 0.75 + c * 0.45 + n * 0.3) * s, rf(0.32 * s), rf(0.27 * s)), 0.12)


def _panel(o, top, bot, n, r0, r1, k=0.3, wave=0.0, nrm=(1, 0, 0)):
    """Hanging cloth between two edge lines: n round-edged pleats, alternate ones pushed out by wave."""
    top, bot, nrm = [np.asarray(v, float) for v in (top, bot, nrm)]
    for i in range(n):
        t = i / (n - 1)
        w = nrm * wave * (1 if i % 2 else -1)
        o.add(Cone(top[0] + (top[1] - top[0]) * t, bot[0] + (bot[1] - bot[0]) * t + w, r0, r1), k)


def _body(L):
    """Kimono, sash, collar and arms; returns (ops for the cloth, ops added after the blossoms)."""
    rf = config.r_feature
    o = OpList()
    # legs folded under her, the cloth stretched over thighs and knees
    o.add(L.ell((0, 1.5, 2.2), (2.9, 2.7, 1.5)), 0.3)
    for sx in (-1, 1):
        o.add(L.cone((sx * 1.25, 0.8, 3.7), (sx * 1.55, -4.0, 2.75), 1.95, 1.5), 0.6)
        o.add(L.cone((sx * 1.75, -4.0, 1.7), (sx * 1.9, 1.8, 1.7), 1.0, 1.2), 0.6)
        o.add(L.ell((sx * 0.85, 4.3, 1.55), (0.62, 1.25, 0.6), rot_matrix(-8, 0, sx * -10)), 0.12)  # tabi soles
        o.sub(L.cone((sx * 0.85 - sx * 0.12, 5.7, 1.5), (sx * 0.85 - sx * 0.1, 5.0, 2.0), 0.1), 0.05)
    o.add(L.ell((0, -2.9, 2.5), (1.6, 2.2, 1.7)), 0.7)  # cloth drawn between the knees
    # hem: overlapping front edge lying across the lap and spilling off the cushion
    o.add(L.ell((-2.4, -3.6, 1.2), (1.6, 2.2, 0.55), rot_matrix(0, 0, 25)), 0.5)
    o.add(L.ell((2.9, -1.6, 1.2), (1.5, 2.6, 0.5), rot_matrix(0, 0, -12)), 0.5)
    # torso
    o.add(L.ell((0, 0.9, 5.0), (2.65, 2.2, 2.1)), 0.6)
    o.add(L.cone((0, 0.7, 6.0), (0, 0.65, 9.4), 1.85, 1.75), 0.5)
    o.add(L.ell((0, 0.35, 9.9), (2.25, 1.65, 1.75)), 0.5)
    for sx in (-1, 1):
        o.add(L.cone((sx * 0.7, 0.8, 11.5), (sx * 2.05, 0.8, 10.7), 0.75, 1.0), 0.7)
    # pull folds: from hip to knee, across the lap, and off the bust
    for sx in (-1, 1):
        for x0, x1, z0, z1, r in ((1.9, 2.9, 5.0, 2.2, 0.16), (2.7, 3.1, 4.0, 1.5, 0.15), (0.9, 1.9, 5.6, 4.1, 0.13)):
            c = spline([L.p((sx * x0, -0.4, z0)), L.p((sx * (x0 + x1) / 2 + sx * 0.35, -2.4, (z0 + z1) / 2 + 0.25)),
                        L.p((sx * x1, -4.6, z1))], 6)
            o.sub(Tube(c, [r * 1.4] * len(c)), 0.35)
    c = spline([L.p((0.9, -1.2, 5.75)), L.p((0.1, -3.2, 5.0)), L.p((-0.5, -4.9, 3.2)), L.p((-0.6, -5.2, 1.3))], 6)
    o.add(Tube(c, [0.42] * len(c)), 0.45)  # the overlapped edge, with a crease beside it
    o.sub(Tube([q + L.R @ np.array([0.5, 0, 0.12]) for q in c], [0.2] * len(c)), 0.15)
    # sleeves: arm, then the long bag hanging from it
    late = OpList()
    sr, er, wr = [L.p(v) for v in ((-2.3, 0.7, 10.6), (-3.5, -0.4, 7.3), (-1.7, -3.0, 5.75))]
    sl, el, wl = [L.p(v) for v in ((2.3, 0.7, 10.6), (3.9, -0.6, 7.7), (3.0, -3.3, 9.0))]
    for a, b, c in ((sr, er, wr), (sl, el, wl)):
        late.add(Cone(a, b, 1.1, 0.95), 0.45)
        late.add(Cone(b, b + (c - b) * 0.82, 0.95, 0.95), 0.3)
    out = L.R @ np.array([1.0, 0, 0])
    _panel(late, (er, er + (wr - er) * 0.72), (L.p((-3.7, 2.3, 1.5)), L.p((-3.5, -3.3, 1.6))), 7, 0.7, 0.85, 0.35, 0.2, out)
    _panel(late, (el, el + (wl - el) * 0.8), (L.p((3.8, 2.2, 1.6)), L.p((3.7, -3.5, 1.9))), 7, 0.7, 0.85, 0.35, 0.2, out)
    for b, c in ((er, wr), (el, wl)):  # open cuff
        ax = (c - b) / np.linalg.norm(c - b)
        late.sub(Cone(b + (c - b) * 0.97, c + ax * 0.6, 0.55), 0.1)
        late.add(Cone(b + (c - b) * 0.5, c, 0.42, 0.38), 0.05)
    fwd = L.R @ np.array([0, -1.0, 0])
    _hand(late, wr, fwd * 1.0 + L.R @ np.array([0.45, 0, -0.35]), (0, 0, -1), 0.92, 0.25, side=-1)
    # sash: diaper pattern, cord with a knot, drum bow
    def lozenge(a, z):
        u, v = a * 3.82 + z * 2.3, a * 3.82 - z * 2.3
        g = np.minimum(np.abs(np.sin(u)), np.abs(np.sin(v)))
        return 0.13 * np.clip(1 - g / 0.42, 0, 1)
    late.add(_cyl(L, (0, 0.62, 7.35), (2.3, 1.95), 1.3, 0.2, lozenge), 0.03)
    late.add(_cyl(L, (0, 0.62, 7.35), (2.45, 2.1), 0.3, 0.25), 0.04)
    late.add(_cyl(L, (0, 0.62, 8.65), (2.3, 1.95), 0.32, 0.25), 0.06)  # scarf along the top edge
    for sx in (-1, 1):
        late.add(L.ell((sx * 0.38, -1.52, 7.35), (0.42, 0.3, 0.3), rot_matrix(0, sx * 20, 0)), 0.05)
    late.add(L.box((0, 3.1, 7.7), (1.85, 0.85, 1.6), 0.6), 0.12)
    late.sub(L.box((0, 4.05, 6.75), (2.2, 0.35, 0.12), 0.05), 0.08)
    late.add(L.box((0, 3.1, 5.75), (1.45, 0.6, 0.75), 0.25), 0.12)
    _blossom(late, L.p((0, 3.93, 8.05)), L.R @ np.array([0, 1.0, 0]), 0.95, 0.5)
    # bare chest and nape in the opening, then the crossed collar bands, set back from the nape
    late.add(L.cone((0, 0.7, 10.6), (0, 0.85, 12.6), 1.15, 0.85), 0.25)
    for sx, lift in ((1, 0.0), (-1, 0.14)):  # her left side over her right
        c = spline([L.p((0, 2.2, 11.75)), L.p((sx * 1.15, 1.75, 11.95)), L.p((sx * 1.35, 0.4, 11.65)), L.p((sx * 0.75, -0.95 - lift, 10.4)),
                    L.p((-sx * 0.35, -1.45 - lift, 9.2))], 8)
        late.add(Tube(c, [rf(0.36)] * len(c)), 0.08)
        c2 = [p + L.R @ np.array([sx * 0.42, 0.0, -0.5]) for p in c]
        late.add(Tube(c2, [rf(0.36)] * len(c)), 0.06)
    # open folding fan held up before her chest
    tip = wl + L.R @ np.array([-0.15, -0.55, 0.45])
    _hand(late, wl, L.R @ np.array([-0.35, -0.75, 0.55]), L.R @ np.array([-1.0, 0.1, 0.2]), 0.92, 0.75, side=-1)
    F = Local(tip + L.R @ np.array([-0.6, -0.6, 0.1]), L.R @ rot_matrix(-14, -12, -14))
    late.add(_fan(F, 3.2), 0.02)
    return o, late


def _fan(F, rad):
    """Open fan in the local xz plane, pivot at the origin: pleated leaf, bare sticks below."""
    th = config.fdm_min(0.72, 1.0) / 2

    def f(X, Y, Z):
        dx, dy, dz = X - F.c[0], Y - F.c[1], Z - F.c[2]
        x, y, z = [F.R[0, i] * dx + F.R[1, i] * dy + F.R[2, i] * dz for i in range(3)]
        r, a = np.sqrt(x * x + z * z), np.arctan2(x, z)
        fold = 0.17 * np.sin(a * 13.0) * np.clip((r - 1.0) / 1.0, 0, 1)
        d = np.maximum(np.maximum(np.abs(y - fold) - th, r - rad), (np.abs(a) - 1.12) * np.maximum(r, 0.35))
        step = np.where(r > 1.65, 0.0, 0.12)
        return (d + step) * 0.9
    return Func(f, F.c - rad - 0.6, F.c + rad + 0.6)


def _comb(prim, L, axis, n, amp):
    """Combed strands: ridges running from the pole `axis` of the head frame, around it."""
    u = np.cross(axis, (1.0, 0, 0))
    u /= np.linalg.norm(u)
    v = np.cross(axis, u)
    U, V = L.R @ u, L.R @ v

    def f(X, Y, Z):
        dx, dy, dz = X - L.c[0], Y - L.c[1], Z - L.c[2]
        p, q = dx * V[0] + dy * V[1] + dz * V[2], dx * U[0] + dy * U[1] + dz * U[2]
        fade = np.clip(np.sqrt(p * p + q * q) * 6.28 / n / 0.35 - 0.5, 0, 1)  # no strands finer than they can print
        return amp * np.sin(n * np.arctan2(p, q)) * fade
    return Displace(prim, f, amp)


def _head(L, o):
    rf = config.r_feature
    # face
    o.add(L.ell((0, 0.3, 0.6), (1.7, 1.9, 1.75)), 0.2)
    o.add(L.ell((0, -0.5, -0.35), (1.42, 1.5, 1.85)), 0.4)
    o.add(L.ell((0, -1.25, -1.75), (0.6, 0.55, 0.45)), 0.4)
    for sx in (-1, 1):
        o.add(L.ell((sx * 0.72, -1.3, -0.65), (0.55, 0.5, 0.55)), 0.35)
        o.sub(L.ell((sx * 0.7, -2.05, 0.12), (0.55, 0.32, 0.26), rot_matrix(0, sx * -12, 0)), 0.18)
        o.add(L.ell((sx * 0.68, -1.6, 0.08), (0.46, 0.33, 0.24), rot_matrix(0, sx * -12, sx * 12)), 0.02)
        lid = [L.p((sx * x, y, z)) for x, y, z in ((0.22, -1.86, 0.12), (0.62, -1.95, 0.35), (1.18, -1.6, 0.42))]
        o.add(Tube(spline(lid, 4), [0.13 * L.s] * len(spline(lid, 4))), 0.05)
        o.sub(L.cone((sx * 0.35, -2.05, 0.04), (sx * 1.02, -1.86, 0.14), 0.07), 0.03)  # slit of the eye
        o.add(L.ell((sx * 0.62, -1.7, 1.02), (0.36, 0.2, 0.17), rot_matrix(0, sx * -14, 0)), 0.08)  # smudged brow
    o.add(L.cone((0, -1.72, 0.35), (0, -2.12, -0.45), 0.2, 0.26), 0.2)
    for sx in (-1, 1):
        o.add(L.sphere((sx * 0.2, -1.98, -0.5), 0.17), 0.08)
    # mouth, open in a sly smile
    o.sub(L.ell((0, -1.95, -1.1), (0.55, 0.5, 0.24)), 0.08)
    up = spline([L.p(v) for v in ((-0.72, -1.55, -0.92), (-0.25, -1.96, -0.9), (0, -2.0, -0.95), (0.25, -1.96, -0.9), (0.72, -1.55, -0.92))], 4)
    o.add(Tube(up, [0.13 * L.s] * len(up)), 0.05)
    lo = spline([L.p(v) for v in ((-0.68, -1.55, -0.98), (-0.3, -1.85, -1.35), (0.3, -1.85, -1.35), (0.68, -1.55, -0.98))], 4)
    o.add(Tube(lo, [0.14 * L.s] * len(lo)), 0.05)
    # shimada: front roll, side wings, nape loop, topknot
    ax = np.array([0, 0.55, 0.83])
    o.add(_comb(L.ell((0, 0.75, 1.3), (2.15, 2.0, 1.75)), L, ax, 26, 0.09), 0.05)
    o.add(_comb(L.ell((0, -0.65, 1.95), (1.65, 0.95, 0.85), rot_matrix(20, 0, 0)), L, ax, 26, 0.08), 0.12)
    for sx in (-1, 1):
        o.add(_comb(L.ell((sx * 1.75, 0.25, 0.05), (0.75, 1.25, 1.25), rot_matrix(0, sx * -14, 0)), L, ax, 26, 0.08), 0.15)
    o.add(_comb(L.ell((0, 2.2, -0.3), (1.15, 1.1, 0.95)), L, ax, 26, 0.08), 0.2)
    o.add(L.cone((0, 0.9, 2.7), (0, 0.8, 3.3), 0.75), 0.12)
    knot = L.ell((0, 0.85, 3.65), (0.95, 1.75, 0.72), rot_matrix(-8, 0, 0))
    o.add(_comb(knot, Local(L.p((0, 0.85, 3.65)), L.R), np.array([0, 1.0, 0]), 12, 0.07), 0.08)
    o.add(L.ell((0, 0.85, 3.65), (1.14, 0.42, 0.9)), 0.04)  # paper tie
    o.add(L.box((0, -0.55, 2.95), (1.0, max(0.24, rf(0.3) / L.s), 0.5), 0.2, rot_matrix(-24, 0, 0)), 0.05)  # comb
    for sx in (-1, 1):
        for dz, ln in ((0.0, 2.5), (0.75, 2.2)):
            a, b = L.p((sx * 0.8, 0.55, 2.45 + dz * 0.6)), L.p((sx * (0.6 + ln), 0.15, 2.75 + dz * 1.5))
            o.add(Cone(a, b, rf(0.32)), 0.05)
            o.add(Sphere(b, 0.46), 0.05)
    for i in range(5):  # flower on her left temple
        t = 2 * math.pi * i / 5
        o.add(L.sphere((1.75, -0.95 + 0.38 * math.cos(t), 1.6 + 0.38 * math.sin(t)), 0.3), 0.03)
    o.add(L.sphere((1.98, -0.98, 1.6), 0.24), 0.02)


def _blossom(o, p, n, r=0.62, petal=0.37):
    """Five-petalled plum blossom in low relief at surface point p with normal n."""
    n = n / np.linalg.norm(n)
    u = np.cross(n, (0.3, 0.1, 1.0))
    u /= np.linalg.norm(u)
    v = np.cross(n, u)
    for i in range(5):
        t = 2 * math.pi * i / 5
        o.add(Sphere(p + (u * math.cos(t) + v * math.sin(t)) * r * 0.62 - n * (petal - 0.13), petal), 0.02)
    o.sub(Sphere(p + n * 0.22, 0.24), 0.03)


def _scatter(f, L, o):
    """Blossoms on the lap, thighs and hips, spaced apart, each on the surface along its own ray."""
    for q, d in (((-1.4, -1.6, 3.4), (-0.2, 0, 1)), ((1.5, -3.2, 3.0), (0.1, -0.1, 1)), ((-1.7, -3.7, 2.8), (-0.3, -1, 0.5)),
                 ((1.7, -3.8, 2.4), (0.2, -1, 0.0)), ((-0.4, 1.4, 4.6), (-0.6, 1, 0.1)), ((1.4, 1.2, 4.2), (0.8, 1, 0.0)),
                 ((1.2, 0.6, 10.4), (0.6, 1.0, 0.1)), ((-1.2, 0.6, 10.2), (-0.6, 1.0, 0.1)), ((0, 1.6, 2.6), (1.0, 0.7, -0.1)),
                 ((0, 1.6, 2.6), (-1.0, 0.7, -0.1))):
        dd = L.R @ np.array(d, float)
        p = f.surface_point(L.p(q), dd, 8.0)
        if p is None:
            continue
        e = 0.12
        g = np.array([f.sample([p + e * v])[0] - f.sample([p - e * v])[0] for v in np.eye(3)])
        _blossom(o, p, g)


def _props(H, o):
    rf = config.r_feature
    # cushion
    C = Local((BODY[0], BODY[1] - 0.2, H), rot_matrix(0, 0, 8))
    o.add(C.box((0, 0, 0.55), (4.6, 5.0, 0.62), 0.55), 0.0)
    for sx in (-1, 1):
        for sy in (-1, 1):
            o.add(C.cone((sx * 4.35, sy * 4.75, 0.55), (sx * 4.9, sy * 5.25, 0.35), 0.42, 0.5), 0.1)
    # lantern: foot, posts, paper panels behind a lattice, open top with the oil dish
    A = Local((LAMP[0], LAMP[1], H), np.eye(3))
    b, hh = 1.75, LAMP_H
    o.add(A.box((0, 0, 0.45), (2.15, 2.15, 0.5), 0.15), 0.0)
    o.add(A.box((0, 0, (hh + 0.9) / 2 + 0.2), (b - 0.22, b - 0.22, (hh - 0.9) / 2 - 0.1), 0.1), 0.0)
    pr = config.fdm_min(0.62, 1.0) / 2
    for sx in (-1, 1):
        for sy in (-1, 1):
            o.add(A.box((sx * b, sy * b, hh / 2), (0.4, 0.4, hh / 2 + 0.15), 0.08), 0.0)
    for z in (1.6, hh - 0.35):
        o.add(A.box((0, 0, z), (b + 0.12, b + 0.12, 0.36), 0.08), 0.0)
    for z in (3.45, 5.55):
        o.add(A.box((0, 0, z), (b - 0.02, b - 0.02, pr), 0.05), 0.0)
    o.add(A.box((0, 0, hh / 2), (pr, b - 0.02, hh / 2 - 0.4), 0.05), 0.0)
    o.add(A.box((0, 0, hh / 2), (b - 0.02, pr, hh / 2 - 0.4), 0.05), 0.0)
    o.sub(A.cone((0, 0, hh + 0.9), (0, 0, hh + 1.0), 1.5), 0.05)  # oil dish sunk in the open top
    # sake flask and cup
    S = Local((-6.2, -6.3, H), np.eye(3))
    o.add(S.ell((0, 0, 1.15), (1.15, 1.15, 1.3)), 0.0)
    o.add(S.cone((0, 0, 2.0), (0, 0, 3.0), 0.62, 0.5), 0.5)
    o.add(S.cone((0, 0, 3.15), (0, 0, 3.25), 0.72), 0.12)
    o.sub(S.cone((0, 0, 3.7), (0, 0, 3.9), 0.4), 0.05)
    K = Local((-3.6, -8.4, H), np.eye(3))
    o.add(K.cone((0, 0, 0.2), (0, 0, 0.45), 0.55, 0.85), 0.1)
    o.sub(K.sphere((0, 0, 1.35), 0.68), 0.05)
    # box pillow: a flared lacquer stand under a tied roll
    P = Local((6.3, 5.2, H), rot_matrix(0, 0, -38))
    for i in range(16):
        t = i / 15
        o.add(P.box((0, 0, 0.3 + 1.6 * t), (1.9 - 0.5 * t, 1.05 - 0.25 * t, 0.3), 0.1), 0.0)
    o.add(P.cone((-1.35, 0, 2.6), (1.35, 0, 2.6), 0.85), 0.05)
    for x in (-1.45, 1.45):
        o.add(P.cone((x, 0, 2.6), (x * 1.32, 0, 2.6), 0.45, 0.6), 0.1)


def _tatami(D, seed):
    """Two mats meeting under her: woven rush ribs, cloth borders, a gap between."""
    _R, H, R_top = base_dims(D)
    rp = R_top - 0.15
    f = Field((-rp - 0.3, -rp - 0.3, H - 0.6), (rp + 0.3, rp + 0.3, H + 0.7), config.vox(0.11))
    X, Y, Z = f.grid()
    c, s = math.cos(math.radians(14)), math.sin(math.radians(14))
    x, y = X * c + Y * s, -X * s + Y * c
    e = x - 1.6  # the joint
    rib = 0.09 * np.abs(np.sin(math.pi * y / 0.62)) + 0.03 * np.cos(math.pi * np.floor(y / 0.62) + math.pi * x / 0.9)
    hf = 0.22 + rib
    band = np.abs(e) < 1.35
    dia = 0.07 * (np.cos(2 * math.pi * y / 1.5) * np.cos(math.pi * (np.abs(e) - 0.7) / 0.9) > 0.35)
    hf = np.where(band, 0.36 + dia, hf)
    hf = hf - 0.4 * np.clip(1.0 - np.abs(e) / 0.2, 0, 1)
    hf = hf + 0.03 * Noise2(1.4, seed)(X, Y)
    r = np.sqrt(X ** 2 + Y ** 2)
    top = H - 0.15 + (hf + 0.15) * np.clip((rp - r) / 0.7, 0.0, 1.0)
    f.d = np.maximum(np.maximum(Z - top, (H - 0.5) - Z), r - rp).astype(np.float32)
    return bevel_base(D) + f.to_manifold()


def build(seed=1212):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    L = Local((BODY[0], BODY[1], H + 0.55), rot_matrix(0, 0, 8), 1.0)
    HL = Local((4.7, -2.6, H + 14.4), rot_matrix(12, 0, 6), 1.12)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 28.5), config.vox(0.09))
    cloth, late = _body(L)
    f.apply_ops(cloth.ops)
    o = OpList()
    _scatter(f, L, o)
    o.ops += late.ops
    # the neck: out of the collar, up, over, down behind the head and up into it
    ctrl = [L.p((0, 0.75, 11.2)), L.p((0, 0.8, 13.0)), (-4.0, 3.6, H + 16.6), (-5.3, 3.9, H + 20.2), (-3.6, 3.6, H + 24.0),
            (0.4, 3.2, H + 25.6), (4.2, 3.2, H + 24.0), (5.4, 3.9, H + 20.4), (6.7, 3.8, H + 16.6), (5.8, 1.5, H + 12.7), HL.p((0, 0.3, -2.1)), HL.p((0, 0.2, -0.6))]
    neck = np.array(spline([np.asarray(p, float) for p in ctrl], 30))
    seg = np.r_[0, np.cumsum(np.linalg.norm(np.diff(neck, axis=0), axis=1))]
    fine = np.arange(0, seg[-1], 0.16)
    pts = np.stack([np.interp(fine, seg, neck[:, i]) for i in range(3)], 1)
    u = fine / fine[-1]
    rings = np.cumsum(np.random.default_rng(seed).uniform(1.1, 2.9, 40))
    crease = 0.03 * np.exp(-(np.abs(fine[:, None] - rings).min(1) / 0.16) ** 2)  # fine creases round it
    rad = 0.94 - 0.16 * np.sin(math.pi * u) ** 2 + 0.25 * np.exp(-(u / 0.06) ** 2) - crease
    o.add(Tube(list(pts), list(rad)), 0.2)
    _head(HL, o)
    _props(H, o)
    # tongue, from the mouth down into the oil
    dish = np.array([LAMP[0], LAMP[1], H + LAMP_H - 0.6])
    m = HL.p((0, -1.5, -1.15))
    tg = spline([m, HL.p((0.02, -2.5, -1.25)), HL.p((0.1, -3.05, -2.2)), (dish + HL.p((0.1, -3.0, -2.6))) / 2 + np.array([-0.15, 0.1, 0]), dish], 6)
    side = HL.R @ np.array([0.25, 0, 0])  # two rolls side by side: a flat tongue with a groove down the middle
    for sx in (-1, 1):
        o.add(Tube([q + sx * side for q in tg], list(np.linspace(0.42, 0.36, len(tg)))), 0.05)
    f.apply_ops(o.ops)
    if config.FDM:
        f.d -= 0.12  # everything 0.24 mm thicker for a 0.4 mm nozzle
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - Z).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    f.fill_voids()
    global HEAD_TOP
    HEAD_TOP = float((pts[:, 2] + rad).max() - H)
    fig = f.to_manifold()
    parts = fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
    return _tatami(D, seed) + fig


def measure_height(m):
    """Top of the neck arch above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/rokurokubi.py",
#  "items": [
#   {"id": "detail:rokurokubi", "name": "Rokurokubi", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.0, "preview": "dnd-minis/previews/detail/rokurokubi.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["urban"],
#     "features": ["lantern", "long neck", "long tongue", "shimada hair", "tatami"],
#     "gear": ["comb", "folding fan", "hair pins", "kimono", "lantern", "obi", "sake flask"],
#     "origin": ["japanese"],
#     "pose": ["kneeling, neck arched over to a lantern"],
#     "race": ["rokurokubi"],
#     "role": ["spirit"]}}
#  ]}
# ///

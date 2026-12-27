"""Ao-andon, Medium, 25 mm base: the blue lantern spirit of Japanese folklore. At a gathering for a hundred ghost
stories (hyakumonogatari) a light is put out after each tale; when the last one goes dark, she comes out of the andon.

Second detail pass, sculpted from scratch:
- Pose: she pours out of the burst paper lamp as a twist of flame that becomes her kimono, looms forward over the
  floor and reaches down to pinch out the last candle, the other clawed hand raised.
- Head: a gaunt face with glaring eyes under knotted brows, smudged court eyebrows high on the forehead, a wide open
  mouth with two rows of (blackened) teeth, thick ringed oni horns, and hair that streams up and back like fire.
- Dress: a white kimono with doubled collars, folds that wind up out of the flame, a broad obi with a cord and
  streaming ends, and long sleeves with ragged, flame-like hems.
- Lamp: a wooden frame with a fine lattice over the paper, the front panel torn open on the oil dish, fire licking out
  of the top.
- Base: two tatami mats with cloth borders and a woven grain; a tall candlestick with the last light, dishes with
  snuffed stubs, and the cushion of a storyteller who has fled, the book of tales still open on it.
In FDM the strands, fingers and folds are fewer and thicker, and the finest relief is left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.tengu import Sheet, _folded

META = {"name": "Ao-andon", "diam": 25.0, "size": "M", "height": 27.9, "color": (170, 196, 214)}
TAGS = {"category": "monster", "race": "ao-andon", "creature_type": "undead", "role": "haunt",
        "weapons": [], "gear": ["andon lamp", "candles", "candlestick", "book"], "armor": "none",
        "features": ["horns", "blackened teeth", "long nails", "wild hair", "white kimono", "flame", "tatami"],
        "pose": "pouring out of a burst lamp as flame, pinching out the last candle, one clawed hand raised"}
HEAD_TOP = None
A = np.array
MAT = 0.55  # top of the tatami
LAMP = A([1.5, 3.6])
LW, LZ0, LZ1 = 2.55, MAT + 1.3, MAT + 8.3  # half width, bottom and top of the paper box
TORSO = Local((0.0, -0.5, 18.4), rot_matrix(20, 4, -6))
HEAD = Local((-0.35, -3.0, 23.1), rot_matrix(13, -8, -8), 1.08)
CANDLE = A([-4.3, -7.5])
FLAME = A([CANDLE[0], CANDLE[1], 9.7])


# ------------------------------------------------------------------ floor and props
def _floor(R_top):
    """Two tatami mats: cloth borders either side of the joint, woven grain that turns on the second mat."""
    pick = config.fdm_pick
    joint = -1.6
    p, d = pick(0.62, 1.3), pick(0.1, 0.12)

    def fn(X, Y, Z):
        X, Y = np.broadcast_arrays(X, Y)
        q = np.abs(X - joint)
        a = np.where(X < joint, Y, X)
        b = np.where(X < joint, X, Y)
        weave = 0.5 + 0.5 * np.cos(2 * math.pi * a / p)
        warp = pick(0.05, 0.0) * np.clip(np.cos(2 * math.pi * b / 2.4) * 6 - 5, 0, 1)
        h = MAT - d * (1 - weave) - warp
        cloth = MAT + 0.16 + pick(0.05, 0.0) * np.sign(np.sin(2 * math.pi * Y / 1.5)) * np.clip(1 - np.abs(q - 0.75) / 0.3, 0, 1)
        h = np.where(q < 1.35, cloth, h)
        h = h - 0.4 * np.clip(1 - q / pick(0.17, 0.25), 0, 1)
        return np.maximum((Z - h) * 0.8, np.sqrt(X ** 2 + Y ** 2) - R_top)
    return Func(fn, (-R_top, -R_top, -0.7), (R_top, R_top, MAT + 0.5))


def _stub(f, x, y, h, lean=0.0):
    """Burnt-out candle in its dish: a stub with a dead wick, slumped wax."""
    pick = config.fdm_pick
    b = A([x, y, MAT])
    f.add(Cone(b + A([0, 0, 0.1]), b + A([0, 0, 0.3]), 0.85, 0.95), k=0.05)
    f.add(Torus(b + A([0, 0, 0.5]), (0, 0, 1), 1.0, pick(0.31, 0.45)), k=0.08)
    t = b + A([lean, 0.1 * lean, h])
    f.add(Cone(b + A([0, 0, 0.3]), t, 0.6, 0.52), k=0.15)
    if not config.FDM:
        f.sub(Ellipsoid(t + A([0, 0, 0.55]), (0.36, 0.36, 0.25)), k=0.06)
        f.add(_limb([t + A([0, 0, 0.1]), t + A([0.02, 0, 0.7]), t + A([0.2, 0, 1.0])], [0.33, 0.32, 0.31], 4), k=0.04)
        for a, q in ((0.6, 0.5), (2.6, 0.7), (4.4, 0.35)):
            o = A([math.cos(a), math.sin(a), 0]) * 0.5
            f.add(_limb([t + o + A([0, 0, 0.3]), t + o * 0.9 - A([0, 0, q * h * 0.5])], [0.22, 0.26], 3), k=0.08)


def _candlestick(f):
    pick = config.fdm_pick
    c = A([CANDLE[0], CANDLE[1], 0.0])
    z = lambda h: c + A([0, 0, h])  # noqa: E731
    f.add(Cone(z(MAT), z(MAT + 0.35), 1.45, 1.3), k=0.0)
    f.add(Cone(z(MAT + 0.7), z(MAT + 1.4), 0.75, 0.45), k=0.35)
    f.add(Cone(z(1.0), z(5.4), pick(0.44, 0.6)), k=0.15)
    for h, r in ((2.4, 0.68), (3.9, 0.62)):
        f.add(Ellipsoid(z(h), (max(r, pick(0, 0.8)), max(r, pick(0, 0.8)), 0.38)), k=0.1)
    f.add(Cone(z(5.0), z(5.75), 0.5, 1.0), k=0.1)
    f.add(Torus(z(5.95), (0, 0, 1), 1.12, pick(0.32, 0.48)), k=0.08)
    f.add(Cone(z(5.7), z(8.4), 0.72, 0.62), k=0.12)
    for a, h, l in ((0.4, 8.3, 1.4), (1.9, 8.3, 0.8), (3.3, 8.3, 1.9), (4.9, 8.3, 1.1)):  # running wax
        o = A([math.cos(a), math.sin(a), 0])
        f.add(_limb([z(h) + o * 0.5, z(h - 0.4) + o * 0.6, z(h - l) + o * 0.62], [0.24, 0.26, 0.31], 4), k=0.08)
    f.add(_limb([z(8.4), z(9.3), FLAME, FLAME + A([0.1, 0.05, 0.85])], [0.32, 0.45, 0.52, pick(0.28, 0.42)], 5), k=0.08)


def _cushion(f):
    """The fled storyteller's cushion with an open book on it."""
    pick = config.fdm_pick
    L = Local((5.6, -6.0, MAT + 0.45), rot_matrix(0, 0, 24))

    def pad(X, Y, Z):
        q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
        x, y = L.R[0, 0] * q[0] + L.R[1, 0] * q[1], L.R[0, 1] * q[0] + L.R[1, 1] * q[1]
        e = np.clip(np.maximum(np.abs(x), np.abs(y)) / 2.9, 0, 1)
        h = 0.3 + 0.55 * np.sqrt(np.clip(1 - e ** 3, 0, 1)) + pick(0.09, 0) * np.sin(3 * x + 2 * np.sin(y)) * e
        pinch = 0.28 * np.cos(math.pi * x / 5.8) ** 2 * (np.abs(y) > np.abs(x)) + 0.28 * np.cos(math.pi * y / 5.8) ** 2 * (np.abs(x) >= np.abs(y))
        s = smax(np.abs(x), np.abs(y), 0.5) - 2.95 + pinch
        return smax(np.abs(q[2]) - h, s, 0.35) * 0.75
    f.add(Func(pad, L.c - A([4.4, 4.4, 1.0]), L.c + A([4.4, 4.4, 1.0])), k=0.05)
    for sx in (-1, 1):  # corner tassels
        for sy in (-1, 1):
            p = L.p((sx * 2.75, sy * 2.75, 0))
            o = L.R @ A([sx, sy, 0]) * 0.7
            f.add(_limb([p, p + o * 0.3, p + o * 0.6 - A([0, 0, 0.25])], [0.33, 0.3, pick(0.33, 0.5)], 3), k=0.08)
    B = Local(L.p((0.1, 0.15, 0.95)), L.R @ rot_matrix(6, -3, -14))
    for s in (-1, 1):  # two leaves that swell up from the gutter
        def leaf(X, Y, Z, s=s):
            q = (X - B.c[0], Y - B.c[1], Z - B.c[2])
            x, y, z = (B.R[0, i] * q[0] + B.R[1, i] * q[1] + B.R[2, i] * q[2] for i in range(3))
            t = np.clip(x * s / 1.75, 0, 1)
            top = 0.22 + 0.34 * np.sin(math.pi * t ** 0.6)
            line = pick(0.09, 0.0) * (np.cos(2 * math.pi * x / 0.58) > 0.45) * (np.abs(y) < 0.95 + 0.25 * np.sin(5 * np.round(x / 0.58))) * (t > 0.12) * (t < 0.93)
            return smax(np.maximum(z - top + line, -z - 0.45), np.maximum(np.abs(x * s - 0.87) - 0.88, np.abs(y) - 1.35), 0.08) * 0.85
        f.add(Func(leaf, B.c - 2.4, B.c + 2.4), k=0.0)


def _lamp(f, seed):
    """Andon: frame, lattice and paper, the front torn open on the burning oil dish."""
    pick = config.fdm_pick
    c = A([LAMP[0], LAMP[1], 0.0])
    L = Local(c, rot_matrix(0, 0, 14))
    zc, hz = (LZ0 + LZ1) / 2, (LZ1 - LZ0) / 2
    f.add(L.box((0, 0, zc), (LW - 0.12, LW - 0.12, hz), 0.05), k=0.0)
    # torn front panel: a ragged hollow with a lip of curled paper
    nz = Noise3(0.8, seed)
    D = L.p((0.1, -LW + 0.9, LZ0 + 2.0))
    f.sub(Func(lambda X, Y, Z: Ellipsoid(D + A([0, 0, 0.9]), (1.65, 1.9, 2.1), L.R)(X, Y, Z) + pick(0.3, 0.12) * nz(X, Y, Z), D - 3.2, D + 3.6), k=0.05)
    f.add(L.cone((0.1, -LW + 1.25, LZ0 + 0.3), (0.1, -LW + 1.25, LZ0 + 0.95), 0.6, 1.0), k=0.1)
    for dx, h, r in ((-0.35, 2.0, 0.5), (0.4, 2.7, 0.55), (0.05, 1.5, 0.6)):
        b = L.p((0.1 + dx, -LW + 1.1, LZ0 + 1.1))
        f.add(_limb([b, b + A([0.15 * dx, -0.2, h * 0.5]), b + A([-0.5 * dx, 0.1, h])], [r, r, pick(0.3, 0.45)], 5), k=0.12)
    m = pick(9, 6)
    for i in range(m):  # torn flaps of paper blown outward round the hole
        a = 2 * math.pi * (i + 0.3) / m
        p = L.p((0.1 + 1.55 * math.cos(a), -LW + 0.12, LZ0 + 2.95 + 1.95 * math.sin(a)))
        o, t = L.R @ A([math.cos(a), 0, math.sin(a)]), L.R @ A([-math.sin(a), 0, math.cos(a)])
        ln, w = (1.25, 0.85, 1.05)[i % 3], pick(0.62, 0.75)

        def flap(u, v, p=p, o=o, t=t, ln=ln, w=w):
            b = (2 * v - 1) * w * (1 - 0.92 * u)
            return tuple(p[k] + o[k] * ln * 0.75 * u + L.R[k, 1] * -ln * np.sin(1.5 * u) * 0.75 + t[k] * (b + 0.25 * u * u) for k in range(3))
        f.add(Sheet(flap, pick(0.31, 0.5), 2.6), k=0.06)
    # lattice, posts, rails
    r = pick(0.23, 0.36)
    for face in range(4):
        F = Local(c, L.R @ rot_matrix(0, 0, 90 * face))
        for i in range(1, pick(4, 3)):
            x = -LW + 2 * LW * i / pick(4, 3)
            f.add(F.box((x, -LW + 0.15, zc), (r, 0.2, hz), 0.05), k=0.03) if face else None
        for i in range(1, pick(5, 4)):
            z = LZ0 + 2 * hz * i / pick(5, 4)
            f.add(F.box((0, -LW + 0.15, z), (LW, 0.2, r), 0.05), k=0.03) if face else None
        if not face:  # broken lattice ends at the front
            for x0, x1, z in ((-LW, -1.5, 0.72), (1.45, LW, 0.72), (-LW, -1.75, 0.3), (1.8, LW, 0.3)):
                f.add(F.box(((x0 + x1) / 2, -LW + 0.08, LZ0 + 2 * hz * z), ((x1 - x0) / 2, 0.27, pick(0.24, 0.4)), 0.05, rot_matrix(0, 6 * (z - 0.5), 0)), k=0.03)
        f.add(F.box((-LW, -LW, (LZ1 + MAT) / 2 + 0.2), (pick(0.46, 0.56), pick(0.46, 0.56), (LZ1 - MAT) / 2 + 0.55), 0.1), k=0.03)
        for z, e in ((LZ0, pick(0.4, 0.56)), (LZ1 - 0.1, pick(0.42, 0.56))):
            f.add(F.box((0, -LW, z), (LW, pick(0.4, 0.55), e), 0.08), k=0.03)
    # fire at the mouth of the lamp: tongues that lap over the rails and climb round her
    m = pick(11, 7)
    for i in range(m):
        a = 2 * math.pi * i / m + 0.3
        o = A([math.cos(a), math.sin(a), 0.0])
        t = A([-o[1], o[0], 0.0])
        h = (4.2, 2.6, 3.4)[i % 3]
        q = c + A([0, 0, LZ1])
        f.add(_limb([q + o * 1.5 - A([0, 0, 0.3]), q + o * 2.35 + t * 0.4 + A([0, 0, 0.25 * h]), q + o * 2.5 + t * 1.2 + A([0, 0, 0.6 * h]), q + o * 2.9 + t * 1.5 + A([0, 0, h])],
                    [0.95, 0.8, 0.55, pick(0.29, 0.45)], 6), k=0.35)


# ------------------------------------------------------------------ body and dress
_ZS = (7.0, 9.0, 11.0, 13.0, 15.0, 16.9)
_CX, _CY = PchipInterpolator(_ZS, (1.5, 1.45, 1.15, 0.75, 0.3, 0.1)), PchipInterpolator(_ZS, (3.6, 3.5, 3.0, 2.1, 1.0, 0.1))
_SR = PchipInterpolator((6.0, 9.0, 10.5, 12.5, 14.3, 15.6, 17.5), (2.1, 1.95, 2.15, 2.75, 2.95, 2.6, 2.2))


def _axis(z):
    """Centre line of the flame-skirt, from the lamp's mouth up to the waist."""
    z = np.clip(z, 7.0, 16.9)
    return _CX(z), _CY(z)


def _skirt(f):
    """Flame that turns to cloth: folds winding up out of the lamp into the kimono."""
    pick = config.fdm_pick

    def fn(X, Y, Z):
        cx, cy = _axis(Z)
        x, y = X - cx, Y - cy
        r, a = np.sqrt(x * x + y * y), np.arctan2(x, -y)
        R = _SR(np.clip(Z, 6.0, 17.5))
        g = np.clip((16.2 - Z) / 3.0, 0, 1)
        aw = a - 0.30 * (Z - 8) + 0.15 * np.sin(2 * a + 0.4 * Z)
        fold = np.sqrt(np.sin(3.5 * aw) ** 2 + 0.02) - 0.6
        fine = np.sin(14 * aw + np.sin(0.8 * Z)) * pick(0.07, 0.0)
        w = np.clip((r - 0.8) / 0.8, 0, 1)
        return smax((r - R - (pick(0.8, 0.6) * fold + fine) * g * w) * 0.7, Z - 16.6, 0.2)
    f.add(Func(fn, (-3.6, -4.0, 7.2), (5.6, 7.8, 16.8)), k=0.3)
    # tongues that peel off the skirt
    for a, z, h, s in ((1.9, 11.2, 3.6, 1), (-2.2, 11.8, 3.8, -1), (-1.35, 10.4, 3.0, -1)):
        cx, cy = _axis(z)
        o = A([math.sin(a), -math.cos(a), 0.0])
        p = A([cx, cy, z]) + o * 2.2
        t = A([o[1], -o[0], 0]) * s
        f.add(_limb([p - A([0, 0, 0.8]), p + o * 0.9 + A([0, 0, 0.3 * h]), p + o * 1.7 + t * 0.4 + A([0, 0, 0.65 * h]), p + o * 1.8 + t * 0.9 + A([0, 0, h])], [0.9, 0.8, 0.55, pick(0.29, 0.45)], 6), k=0.4)


def _torso(f):
    pick, T = config.fdm_pick, TORSO
    f.add(T.ell((0, 0, -0.4), (1.95, 1.55, 2.6)), k=0.3)
    f.add(T.ell((0, 0.1, 1.55), (2.35, 1.35, 1.25)), k=0.5)
    for s in (-1, 1):  # folds of the bodice running into the obi
        for x, r in ((1.55, 0.36), (0.95, 0.3)):
            f.add(_limb([T.p((s * (x + 0.5), -0.9, 2.0)), T.p((s * x, -1.45, 0.6)), T.p((s * x * 0.7, -1.5, -1.2))], [r * 0.8, r, r * 0.7], 5), k=0.25)
    # neck with tendons, collarbones
    n0, n1 = T.p((0, 0.2, 2.2)), HEAD.p((0, 0.45, -1.0))
    f.add(_limb([n0, n0 * 0.5 + n1 * 0.5 + A([0, 0.1, 0]), n1], [1.0, 0.72, 0.8], 5), k=0.3)
    if not config.FDM:
        for s in (-1, 1):
            f.add(_limb([HEAD.p((s * 1.0, 0.1, -0.9)), T.p((s * 0.3, -0.95, 2.0))], [0.27, 0.27], 4), k=0.15)
    # collars, left over right: the outer band and the under-collar inside it
    for q, r, zz in ((1.0, pick(0.42, 0.55), 0.0), (0.72, pick(0.31, 0.46), 0.12)):
        for s in (-1, 1):
            y = -0.12 if s > 0 else 0.08
            f.add(_limb([T.p((0, 1.35 * q + 0.1, 2.85 + zz)), T.p((s * 1.0 * q, 0.85 * q, 2.95 + zz)), T.p((s * 1.35 * q, -0.2, 2.6 + zz)), T.p((s * 0.95 * q, -1.2 + y, 1.6 + zz)), T.p((-s * 0.1, -1.62 + y, 0.3 + 1.2 * (1 - q))), T.p((-s * 0.9 * q, -1.6 + y, -0.9 + 2.2 * (1 - q)))], [r] * 6, 6), k=0.05)


def _obi(f):
    pick = config.fdm_pick
    c, R = A([0.05, 0.0, 16.6]), rot_matrix(14, 3, -3)
    L = Local(c, R)

    def fn(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        x, y, z = (R[0, i] * q[0] + R[1, i] * q[1] + R[2, i] * q[2] for i in range(3))
        e = np.sqrt((x / 2.4) ** 2 + (y / 2.05) ** 2)
        a = np.arctan2(x, -y)
        band = pick(0.09, 0.0) * np.cos(12 * a + 2 * np.abs((z / 0.6) % 2 - 1))
        return smax((e - 1) * 2.1 + band, np.abs(z) - 1.25, 0.2) * 0.85
    f.add(Func(fn, c - 2.9, c + 2.9), k=0.06)
    for z, r in ((0.05, pick(0.33, 0.46)), (1.2, pick(0.3, 0.46)), (-1.2, pick(0.3, 0.46))):
        ring = [L.p((2.45 * math.sin(a), -2.1 * math.cos(a), z)) for a in np.linspace(0, 2 * math.pi, 29)]
        f.add(_limb(ring, [r] * 29, 2), k=0.06)
    f.add(L.ell((-0.2, -2.25, 0.05), (0.55, 0.4, 0.48)), k=0.05)
    for s in (-1, 1):
        f.add(_limb([L.p((-0.2, -2.2, 0)), L.p((-0.2 + s * 0.45, -2.5, -1.0)), L.p((-0.2 + s * 0.4, -2.5, -2.3))], [pick(0.31, 0.46), pick(0.31, 0.46), pick(0.42, 0.54)], 4), k=0.05)
    # bow: two loops, a knot, and long ends that stream away from her
    for s in (-1, 1):
        K = Local(L.p((s * 1.75, 2.75, 0.75)), R @ rot_matrix(0, s * -16, s * 14))

        def loop(X, Y, Z, K=K, s=s):
            q = (X - K.c[0], Y - K.c[1], Z - K.c[2])
            x, y, z = (K.R[0, i] * q[0] + K.R[1, i] * q[1] + K.R[2, i] * q[2] for i in range(3))
            t = np.clip((x * s + 1.8) / 3.6, 0, 1)
            h = 0.6 + 1.05 * np.sin(math.pi / 2 * t)
            pl = pick(0.13, 0.0) * np.abs(np.sin(2.9 * z / (0.45 + 0.55 * t)))
            return smax(smax(np.abs(z) - h, np.abs(x) - 1.8, 0.5), np.abs(y) - 0.5 - 0.4 * np.sin(math.pi * np.clip(t, 0.05, 1) ** 0.8) + pl, 0.3) * 0.8
        f.add(Func(loop, K.c - 2.6, K.c + 2.6), k=0.08)
        p0 = L.p((s * 0.4, 2.7, 0.2))

        def tail(u, v, p0=p0, s=s):
            b = (2 * v - 1) * (0.6 + 0.75 * u)
            ripple = 0.3 * np.sin(5.5 * (2 * v - 1) + 2 * u) * u ** 0.5
            return p0[0] + s * (0.3 + 2.2 * u + 0.5 * np.sin(4 * u)) + 0.85 * b, p0[1] + 0.3 + 3.9 * u ** 0.8 + ripple, p0[2] - 3.6 * u + 1.0 * np.sin(5.2 * u + 0.6 * s) + 0.5 * b * s + 0.7 * (np.abs(2 * v - 1) - 0.5) * np.clip(u - 0.7, 0, 1) * 3
        f.add(Sheet(tail, pick(0.36, 0.54), 7.0), k=0.1)
    f.add(L.box((0, 2.75, 0.4), (0.65, 0.65, 0.9), 0.3), k=0.1)


def _sleeve(f, top, cuff, ln, blow, seed):
    """Long sleeve hanging below the forearm top-cuff, its hem torn into tongues."""
    pick = config.fdm_pick
    d = _n(cuff - top)
    side = _n(np.cross(d, (0, 0, -1.0)))
    n = pick(3.5, 2.5)

    def fn(u, v):
        h = ln * v * (0.72 + 0.28 * np.abs(np.sin(math.pi * n * u + 0.7)) * v + 0.16 * u)
        w = (0.62 * np.sin(7.0 * u + 1.8 * v + seed) + 0.15 * np.sin(15 * u + seed)) * v ** 0.7
        return tuple(top[k] + (cuff[k] - top[k]) * u + (-h if k == 2 else 0) + blow[k] * v ** 1.5 + side[k] * w for k in range(3))
    f.add(Sheet(fn, pick(0.44, 0.58), 9.0), k=0.25)
    E = [fn(A(float(u)), A(float(v))) for u, v in [(1, q) for q in np.linspace(0, 1, 6)]]
    f.add(_limb([A([float(q) for q in p]) for p in E], [pick(0.55, 0.64)] * 6, 5), k=0.1)


def _finger(f, P, r):
    """Bony finger through P with a long nail: the last point is the nail's tip."""
    pick = config.fdm_pick
    f.add(_limb(P[:-1], [r * 1.12, r, r * 0.97, r * 0.95][:len(P) - 1], 5), k=0.05)
    if not config.FDM:
        for p in P[1:-2]:
            f.add(Sphere(p, r * 1.2), k=0.1)
    f.add(_limb([P[-2], P[-1]], [r * 0.95, pick(0.27, 0.49)], 4), k=0.02)


def _arms(f):
    pick, T = config.fdm_pick, TORSO
    r = pick(0.34, 0.54)
    # right: down to the last candle, thumb and forefinger closing on the flame
    sh, el, wr = T.p((-2.35, 0.1, 1.55)), A([-5.3, -1.3, 16.6]), A([-5.0, -5.6, 13.2])
    d = _n(wr - el)
    cuff = el + d * 2.0
    f.add(_folded([sh, sh * 0.5 + el * 0.5 + A([-0.2, 0, 0.3]), el], [1.25, 1.2, 1.15], [0.05, 0.18, 0.22], 7, 1.0, 1), k=0.4)
    f.add(_folded([el, cuff], [1.15, 1.35], [0.2, 0.1], 7, -0.8, 2), k=0.3)
    _sleeve(f, el + A([0.2, 0.7, -0.2]), cuff, 7.4, A([-0.4, 1.7, 0]), 0.4)
    f.sub(Cone(cuff - d * 0.2, cuff + d * 1.5, pick(0.6, 0.45), pick(0.66, 0.5)), k=0.15)
    f.add(_limb([el, el * 0.4 + wr * 0.6, wr], [0.75, pick(0.58, 0.68), pick(0.44, 0.6)], 6), k=0.1)
    x = _n(np.cross(d, (0, 0, 1.0)))
    if not config.FDM:
        for s in (-1, 1):
            f.add(_limb([el + x * s * 0.3 + A([0, 0, 0.3]), wr + x * s * 0.28 + A([0, 0, 0.12])], [0.28, 0.27], 4), k=0.12)
    f.add(Sphere(wr + A([-0.3, 0, 0.2]), 0.4), k=0.12)
    hand = wr + A([0.15, -0.85, -0.6])
    f.add(Ellipsoid(hand, (0.85, 0.95, 0.42), rot_matrix(38, 0, 0)), k=0.15)
    _finger(f, [hand + A([0.25, -0.5, -0.1]), hand + A([0.35, -1.9, 0.05]), hand + A([0.5, -2.45, -1.0]), FLAME + A([0.0, -0.8, 0.25]), FLAME + A([-0.02, -0.5, -0.35])], r)
    _finger(f, [hand + A([0.5, 0.0, -0.1]), hand + A([1.05, -0.4, -1.05]), FLAME + A([0.75, 0.85, 0.55]), FLAME + A([0.45, 0.5, -0.15])], r * 1.05)
    m = pick(3, 2)
    for i in range(m):  # the others fanned out, little finger highest
        q = i / (m - 1)
        k0 = hand + A([-0.1 - 0.55 * q, -0.5, 0])
        k1 = k0 + A([-0.3 - 0.45 * q, -1.35, 0.35 + 0.3 * q])
        k2 = k1 + A([-0.3 - 0.35 * q, -0.95, -0.35 + 0.4 * q])
        _finger(f, [k0, k1, k2, k2 + A([-0.15 - 0.2 * q, -0.65, -0.65 + 0.2 * q]), k2 + A([-0.2 - 0.35 * q, -1.1, -1.45 + 0.35 * q])], r)
    # left: raised, claws spread
    sh, el, wr = T.p((2.35, 0.1, 1.55)), A([5.5, -0.9, 17.9]), A([7.1, -3.0, 21.3])
    d = _n(wr - el)
    cuff = el + d * 1.6
    f.add(_folded([sh, sh * 0.5 + el * 0.5 + A([0.1, 0, 0.3]), el], [1.25, 1.2, 1.15], [0.05, 0.18, 0.22], 7, 1.2, 4), k=0.4)
    f.add(_folded([el, cuff], [1.15, 1.35], [0.2, 0.1], 7, -0.8, 5), k=0.3)
    _sleeve(f, el + A([-0.7, 0.6, 0.0]), cuff + A([0.1, 0, -0.3]), 8.2, A([0.9, 1.6, 0]), 2.1)
    f.sub(Cone(cuff - d * 0.2, cuff + d * 1.5, pick(0.6, 0.45), pick(0.66, 0.5)), k=0.15)
    f.add(_limb([el, el * 0.4 + wr * 0.6, wr], [0.75, pick(0.58, 0.68), pick(0.44, 0.6)], 6), k=0.1)
    x = _n(np.cross(d, (0, -1.0, 0.2)))
    if not config.FDM:
        for s in (-1, 1):
            f.add(_limb([el + x * s * 0.3, wr + x * s * 0.3], [0.28, 0.27], 4), k=0.12)
    up = _n(A([0.12, 0.05, 1.0]))
    pn = _n(A([-0.35, -1.0, 0.1]))  # the palm faces the viewer
    s = _n(np.cross(up, pn))  # toward the little finger or thumb
    if s[0] < 0:
        s = -s
    pn = _n(pn - up * float(pn @ up))
    hand = wr + up * 0.85
    f.add(Ellipsoid(hand, (0.9, 0.42, 0.95), np.stack([s, pn, up], 1)), k=0.15)
    m = pick(4, 3)
    for i in range(m):
        q = (i / (m - 1) - 0.5) * 2
        o = _n(up + s * q * 0.55)
        ln = 1.0 - 0.12 * q * q
        k0 = hand + up * 0.45 + s * q * 0.6
        k1 = k0 + (o * 1.2 - pn * 0.2) * ln
        k2 = k1 + (o * 0.85 + pn * 0.55) * ln
        k3 = k2 + (o * 0.35 + pn * 0.65) * ln
        _finger(f, [k0, k1, k2, k3, k3 + pn * 0.75 + o * 0.45], r)
    k0 = hand - s * 0.6 - up * 0.2
    k1 = k0 - s * 0.95 + up * 0.35 + pn * 0.25
    k2 = k1 - s * 0.45 + up * 0.7 + pn * 0.35
    _finger(f, [k0, k1, k2, k2 + up * 0.55 + pn * 0.65], r * 1.05)


# ------------------------------------------------------------------ head
def _face(f):
    pick, L = config.fdm_pick, HEAD
    ops = [("add", L.ell((0, 0.2, 0.55), (1.6, 1.8, 1.6)), 0.0), ("add", L.ell((0, -0.5, -0.45), (1.27, 1.2, 1.5)), 0.35),
           ("add", L.ell((0, -1.05, -2.0), (0.62, 0.62, 0.5)), 0.35)]
    for s in (-1, 1):
        ops += [("add", _limb([L.p((s * 0.72, -1.5, -0.42)), L.p((s * 1.2, -1.0, -0.25)), L.p((s * 1.5, -0.2, 0.0))], [0.4, 0.42, 0.36], 5), 0.2),
                ("add", _limb([L.p((s * 1.35, -0.1, -0.9)), L.p((s * 1.05, -0.6, -1.65)), L.p((s * 0.4, -1.15, -2.15))], [0.4, 0.42, 0.42], 5), 0.25),
                ("sub", L.ell((s * 1.2, -1.15, -1.0), (0.3, 0.45, 0.42)), 0.3),
                ("sub", L.ell((s * 0.64, -1.78, 0.2), (0.52, 0.55, 0.36), rot_matrix(0, -s * 16, 0)), 0.08)]
        if not config.FDM:
            ops += [("add", L.sphere((s * 0.62, -1.32, 0.17), 0.36), 0.02),
                    ("sub", L.sphere((s * 0.58, -1.74, 0.13), 0.14), 0.02),
                    ("add", L.ell((s * 0.62, -1.42, 1.32), (0.36, 0.24, 0.19), rot_matrix(18, s * 14, 0)), 0.06)]
        ops += [("add", _limb([L.p((s * 0.14, -1.78, 0.36)), L.p((s * 0.6, -1.74, 0.62)), L.p((s * 1.15, -1.3, 0.92)), L.p((s * 1.45, -0.8, 0.85))], [pick(0.27, 0.36), pick(0.3, 0.4), pick(0.28, 0.38), 0.27], 5), 0.12),
                ("add", L.sphere((s * 0.22, -1.86, -0.38), 0.24), 0.1)]
    ops += [("add", _limb([L.p((0, -1.62, 0.5)), L.p((0, -1.85, 0.1)), L.p((0, -2.05, -0.36))], [0.24, 0.24, 0.3], 5), 0.12)]
    # the mouth, wide open with its corners drawn up
    for x, z, a, h in ((0, -1.25, 0.72, 0.5), (0.55, -1.08, pick(0.5, 0.36), 0.34), (-0.55, -1.08, pick(0.5, 0.36), 0.34)):
        ops += [("sub", L.ell((x, -1.5, z), (a, pick(0.85, 0.6), h), rot_matrix(0, -22 * np.sign(x), 0)), 0.04)]
    m = pick(6, 4)
    w = pick(0.155, 0.27)
    for i in range(m):
        b = (i - (m - 1) / 2) * pick(0.305, 0.5)
        y, zz = -1.5 + 0.45 * b * b, 0.17 * b * b
        ops += [("add", L.box((b, y, -0.9 + zz), (w, 0.28, 0.24), 0.05), pick(0.015, 0.1)), ("add", L.box((b * 0.9, y + 0.05, -1.68 + 1.3 * zz), (w, 0.28, 0.22), 0.05), pick(0.015, 0.1))]
    f.apply_ops(ops)
    for s in (-1, 1):  # horns with growth rings
        P = [L.p((s * 0.75, -0.75, 1.75)), L.p((s * 1.15, -1.0, 2.6)), L.p((s * 1.55, -0.85, 3.4)), L.p((s * 1.5, -0.4, 4.2))]
        h = _limb(P, [0.72, 0.62, 0.48, pick(0.3, 0.45)], 8)
        f.add(h, k=0.12)
        if not config.FDM:
            Q = [g.a for g in h.segs]
            for j in (5, 8, 11, 14):
                f.sub(Torus(Q[j], Q[j + 1] - Q[j - 1], h.segs[j].ra + 0.07, 0.13), k=0.06)
        f.add(L.ell((s * 1.62, 0.05, -0.1), (0.24, 0.5, 0.62), rot_matrix(-15, 0, 0)), k=0.08)


def _hair(f, rng):
    """Hair streaming up and back like fire: locks of twisted strands that run together to a point."""
    pick, L = config.fdm_pick, HEAD
    r = pick(0.32, 0.5)

    def lock(P, w, m):
        """Lock of m strands round the path P (head frame), half width w."""
        P = [L.p(p) for p in P]
        ax = _n(P[-1] - P[0])
        u = _n(np.cross(ax, (0.3, 0.2, 1.0)))
        v = np.cross(ax, u)
        t = np.linspace(0, 1, len(P))
        prof = np.interp(t, (0, 0.35, 1), (0.8, 1.0, 0.3))
        n = len(P) - 1
        f.add(_limb(P, [w * 0.8, w * 0.95, w * 0.6, r], 6), k=0.12)
        a0 = rng.uniform(0, 6.3)
        end = _n(P[-1] - P[-2])
        for i in range(m):
            a = a0 + 2 * math.pi * i / m + 1.5 * t
            S = [p + (u * math.cos(b) + v * math.sin(b)) * w * q for p, b, q in zip(P, a, prof)]
            S[n] = S[n] + end * rng.uniform(-2.2, 0.6)  # tips part at different lengths
            f.add(_limb(S, [r * 1.1, r * 1.15, r * 1.05, pick(0.28, 0.49)], 6), k=0.05)
    f.add(L.ell((0, 0.65, 0.95), (1.75, 1.7, 1.45)), k=0.1)
    n = pick(13, 7)
    for i in range(n):  # combed back from a centre parting
        b = -1 + 2 * i / (n - 1)
        x = 1.68 * math.sin(1.35 * b)
        z = 0.6 + 1.35 * math.cos(1.35 * b)
        f.add(_limb([L.p((x * 0.92, -0.95 + 0.7 * b * b, z * 0.95)), L.p((x * 1.12, -0.2, z * 1.12 + 0.05)), L.p((x * 1.15, 1.0, z * 1.1 + 0.1)), L.p((x * 0.9, 2.2, z * 0.8 + 0.3))], [r * 0.9, r, r, r], 5), k=0.05)
    m = pick(5, 3)
    f.add(L.ell((0, 1.7, -0.3), (1.4, 1.1, 1.6)), k=0.3)
    for P, w in (([(0.3, 1.0, 1.9), (0.7, 3.0, 2.9), (1.9, 5.0, 3.0), (2.5, 7.0, 4.2)], 0.85),
                 ([(-0.8, 1.0, 1.8), (-1.5, 2.9, 2.6), (-1.9, 4.8, 2.6), (-3.3, 6.4, 3.8)], 0.85),
                 ([(1.2, 0.9, 1.3), (2.5, 2.5, 1.7), (3.8, 4.2, 1.2), (5.6, 5.4, 2.0)], 0.8),
                 ([(-1.3, 0.8, 1.0), (-2.6, 2.3, 1.1), (-3.7, 3.9, 0.7), (-5.6, 4.9, 1.4)], 0.8),
                 ([(0.0, 1.5, 1.2), (-0.1, 3.6, 1.5), (-0.6, 5.6, 1.0), (-0.3, 8.0, 1.9)], 0.95),
                 ([(0.9, 1.5, 0.7), (1.8, 3.2, 0.4), (2.0, 5.2, -0.4), (3.6, 7.2, -0.1)], 0.9),
                 ([(-0.9, 1.5, 0.5), (-1.7, 3.1, 0.1), (-2.2, 5.0, -0.8), (-3.8, 6.8, -0.6)], 0.85),
                 ([(1.3, 0.9, 0.0), (2.4, 2.2, -1.2), (2.7, 3.8, -2.2), (4.3, 5.4, -2.5)], 0.75),
                 ([(-1.3, 0.9, 0.0), (-2.3, 2.1, -1.2), (-2.6, 3.6, -2.4), (-4.0, 5.2, -2.8)], 0.75),
                 ([(0.2, 1.8, 0.0), (0.4, 3.4, -1.0), (0.2, 4.8, -2.4), (1.0, 6.8, -3.2)], 0.95),
                 ([(-0.6, 1.6, -0.6), (-1.0, 2.6, -2.2), (-1.0, 3.6, -3.8), (-1.6, 5.4, -4.8)], 0.8),
                 ([(0.7, 1.6, -0.6), (1.1, 2.5, -2.4), (1.5, 3.3, -4.2), (1.3, 5.0, -5.6)], 0.8)):
        lock(P, w, m)
    for s in (-1, 1):  # locks that frame the face and fall over the shoulders
        lock([(s * 1.45, -0.35, 1.1), (s * 1.98, -0.55, -0.6), (s * 1.75, -0.7, -2.4), (s * 2.1, -1.5, -4.4)], 0.42, pick(3, 2))
        f.add(_limb([L.p((s * 0.9, -1.0, 1.75)), L.p((s * 1.72, -1.15, 0.9)), L.p((s * 1.9, -1.25, -0.5)), L.p((s * 1.65, -1.6, -1.7))], [r, r, r, pick(0.28, 0.49)], 6), k=0.05)


def build(seed=1001):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    f = Field((-R, -R, -0.7), (R, R, 32.0), config.vox(0.088))
    g = Field((-R, -R, -0.7), (R, R, 13.5), f.h)
    g.add(_floor(R_top))
    _lamp(g, seed)
    _candlestick(g)
    _cushion(g)
    for x, y, h, q in ((-8.6, -4.6, 1.7, 0.1), (-9.0, -1.4, 1.2, 0.0), (0.2, -9.6, 1.5, -0.1), (-0.6, -6.9, 2.2, 0.1), (-8.2, 2.0, 2.0, 0.15), (-5.9, 4.6, 1.2, 0.0), (-6.3, 7.8, 1.6, -0.1)):
        _stub(g, x, y, h, q)
    _skirt(f)
    _torso(f)
    _obi(f)
    _arms(f)
    _hair(f, rng)
    _face(f)
    s = (slice(None), slice(None), slice(0, g.d.shape[2]))
    f.d[s] = -smax(-f.d[s], -g.d, 0.12)
    # ---- trim to the base
    X, Y, Z = f.grid()
    q = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = smax(f.d, q - (R_top - 0.12 + (R - R_top) * np.clip((Z - 0.4) / 2.0, 0, 1)), 0.12).astype(np.float32)
    f.fill_voids()
    m = bevel_base(META["diam"]) + f.to_manifold().translate((0, 0, H))
    HEAD_TOP = float(HEAD.p((1.5, -0.4, 4.45))[2])
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-5:])
        m = max(parts, key=lambda p: p.volume())
    return m.simplify(config.vox(0.006))


def measure_height(m):
    """Top of the horns above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ao_andon.py",
#  "items": [
#   {"id": "detail:ao_andon", "name": "Ao-andon", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.9, "preview": "dnd-minis/previews/detail/ao_andon.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["blackened teeth", "flame", "horns", "long nails", "tatami", "white kimono", "wild hair"],
#     "gear": ["andon lamp", "book", "candles", "candlestick"],
#     "origin": ["japanese"],
#     "pose": ["pouring out of a burst lamp as flame, pinching out the last candle, one clawed hand raised"],
#     "race": ["ao-andon"],
#     "role": ["haunt"]}}
#  ]}
# ///

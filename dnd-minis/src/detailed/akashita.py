"""Akashita, Medium, 25 mm base: the red tongue of Japanese folklore (Toriyama Sekien), a hairy, clawed beast that
looms out of a black cloud over the sluice gate of a rice field. The tale tells of a quarrel over irrigation water, and
of the akashita that came to guard the gate.

Second detail pass, sculpted from scratch. The storm cloud boils up behind the gate as a stack of scroll-carved billows,
and the beast bursts out of it: a huge shaggy head with its jaws wide open, one clawed hand raised to strike, the other
clamped on the top beam of the gate. The long, broad tongue rolls out over the gate, down to the channel, and laps up
the water, its tip curled. A lightning bolt strikes the paddy on its right. On its left the farmer who came to steal the
water has fled, and has left his straw hat and his hoe on the bank.

Built as one signed-distance field; z = 0 is the top of the base.

Base: two flooded rice paddies with earth banks, either side of a stone-lined channel.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.gray_ooze import _curve
from detailed.rusalka import _limb
from detailed.tengu import Sheet

META = {"name": "Akashita", "diam": 25.0, "size": "M", "height": 25.9, "color": (128, 118, 134)}
TAGS = {"category": "monster", "race": "akashita", "creature_type": "fey", "role": "sluice guardian",
        "weapons": ["claws"], "gear": [], "armor": "none",
        "features": ["storm cloud", "thundercloud swirls", "lightning bolt", "red tongue", "shaggy face",
                     "matted mane", "sluice gate", "flooded rice paddies", "rice seedlings", "straw hat", "hoe"],
        "pose": "bursting from a cloud over a sluice gate, claws raised, tongue lapping the channel"}
HEAD_TOP = None
A = np.array
HEAD = Local((0.2, -1.4, 17.6), rot_matrix(10, 5, -9), 1.12)
GATE_Y, BEAM_Z, POST_X = -2.4, 8.3, 3.5
WATER, CHANNEL = 0.75, 0.45  # water levels: paddies, channel
HAND_R = A([-7.9, -3.7, 18.8])
HAND_L = A([4.9, GATE_Y, BEAM_Z])
STRIKE = A([-8.2, -3.4, WATER])


# ------------------------------------------------------------------ ground
def _fields(f, R_top, seed):
    """Two paddies of still water inside rounded earth banks, and the channel between them."""
    nz = Noise3(1.3, seed)

    def side(X, Y):  # distance outside the plan of a paddy, corners rounded
        return smax(np.sqrt(X * X + Y * Y) - (R_top - 0.75), 3.75 - np.abs(X), 1.6)

    def water(X, Y, Z):
        return smax(side(X, Y), Z - WATER, 0.1)
    lim = R_top + 0.2
    f.add(Func(water, (-lim, -lim, -0.7), (lim, lim, WATER)), k=0.0)

    def bank(X, Y, Z):
        g = np.sqrt((side(X, Y) + 0.55) ** 2 + (1.05 * (Z - WATER + 0.15)) ** 2) - 0.85
        return (g + 0.13 * nz(X, Y, Z)) * 0.85
    f.add(Func(bank, (-lim, -lim, -0.7), (lim, lim, WATER + 0.9)), k=0.15)

    def channel(X, Y, Z):  # the current: long ridges that part round the tongue
        w = np.sin(3.6 * X + 0.7 * np.sin(0.9 * Y) + 0.25 * X * Y * 0.3) * 0.13
        return smax(smax(np.abs(X) - 3.3, np.sqrt(X * X + Y * Y) - (R_top - 0.3), 0.3), (Z - CHANNEL - w) * 0.85, 0.15)
    f.add(Func(channel, (-3.4, -lim, -0.7), (3.4, lim, CHANNEL + 0.2)), k=0.05)
    rng = np.random.default_rng(seed)
    for s in (-1, 1):  # stones along the channel
        y = -9.7
        while y < 2.5:
            ln = rng.uniform(0.8, 1.15)
            f.add(Box((s * 3.05 + rng.uniform(-0.1, 0.1), y + ln, 0.5), (0.62, ln, rng.uniform(0.75, 0.95)), 0.32,
                      rot_matrix(rng.uniform(-6, 6), rng.uniform(-8, 8), rng.uniform(-6, 6))), k=0.04)
            y += 2 * ln + 0.02


def _rings(f, c, radii):
    for i, r in enumerate(radii):
        f.add(Torus(A([c[0], c[1], WATER - 0.02]), (0, 0, 1), r, 0.16 - 0.02 * i), k=0.08)


def _rice(f, x, y, rng):
    """A clump of rice: arching, pointed blades from one root."""
    pick = config.fdm_pick
    n = pick(6, 4)
    a0 = rng.uniform(0, 6.28)
    f.add(Ellipsoid((x, y, WATER), (0.62, 0.62, 0.5)), k=0.1)
    for i in range(n):
        a = a0 + 2 * math.pi * i / n + rng.uniform(-0.2, 0.2)
        o = A([math.cos(a), math.sin(a), 0])
        h = rng.uniform(2.5, 3.3)
        b = A([x, y, WATER])
        P = [b + o * 0.15, b + o * 0.42 + A([0, 0, h * 0.6]), b + o * 0.9 + A([0, 0, h * 0.95]), b + o * 1.5 + A([0, 0, h * 1.08])]
        f.add(_limb(P, [pick(0.36, 0.52), pick(0.36, 0.54), pick(0.34, 0.52), pick(0.3, 0.5)], 4), k=0.04)
    f.add(_limb([(x, y, WATER), (x + 0.1, y, WATER + 3.7)], [pick(0.38, 0.54), pick(0.31, 0.5)], 3), k=0.05)


def _gate(f):
    """Sluice gate: pegged posts, a heavy top beam, and the board pulled up on its handle; water bursts out below."""
    pick = config.fdm_pick
    grain = Noise3(0.55, 91)
    amp = pick(0.07, 0.0)

    def wood(c, e, ax, R=None):
        b = Box(c, e, 0.12, R)

        def fn(X, Y, Z):
            q = [X, Y, Z]
            q = [v * (0.14 if i == ax else 1.0) for i, v in enumerate(q)]
            return b(X, Y, Z) + (amp * grain(*q) if amp else 0.0)
        lo, hi = b.bbox()
        return Func(fn, lo - amp, hi + amp)
    for s in (-1, 1):
        f.add(wood((s * POST_X, GATE_Y, 4.3), (0.68, 0.68, 4.9), 2), k=0.03)
        f.add(Cone((s * POST_X, GATE_Y - 0.7, BEAM_Z), (s * POST_X, GATE_Y - 1.0, BEAM_Z), 0.34, 0.3), k=0.03)  # peg
        f.add(wood((s * (POST_X + 1.2), GATE_Y + 0.2, 1.9), (0.42, 0.42, 1.9), 2, rot_matrix(0, -s * 28, 0)), k=0.05)  # brace
    f.add(wood((0, GATE_Y, BEAM_Z), (5.9, 0.78, 0.66), 0, rot_matrix(0, 1.5, 0)), k=0.03)
    for i in range(3):  # boards
        f.add(wood((0, GATE_Y + 0.05, 2.75 + 1.32 * i), (3.2, 0.46, 0.63), 0), k=0.02)
    for x in (-1.9, 1.9):
        f.add(wood((x, GATE_Y - 0.4, 4.6), (0.42, 0.36, 2.6), 2), k=0.03)
    # the rush of water: a rounded lip under the board, breaking into foam
    f.add(Ellipsoid((0, GATE_Y - 0.4, 0.7), (2.6, 1.5, 1.5)), k=0.2)
    rng = np.random.default_rng(5)
    for i in range(pick(20, 11)):
        x = rng.uniform(-2.4, 2.4)
        y = GATE_Y - 1.3 - 1.6 * rng.uniform() ** 1.3
        r = rng.uniform(0.32, 0.62)
        f.add(Sphere((x, y, 0.55 + 0.32 * (1 - (GATE_Y - 1.3 - y) / 1.6)), pick(r, max(r, 0.5))), k=0.06)


def _hat_and_hoe(f):
    """What the water thief left: a conical straw hat on the bank and a hoe against the brace of the gate."""
    pick = config.fdm_pick
    L = Local((7.4, -6.6, 1.35), rot_matrix(-16, 14, 0))

    def hat(X, Y, Z):
        q = [L.R[0, i] * (X - L.c[0]) + L.R[1, i] * (Y - L.c[1]) + L.R[2, i] * (Z - L.c[2]) for i in range(3)]
        r = np.sqrt(q[0] ** 2 + q[1] ** 2)
        a = np.arctan2(q[1], q[0])
        rel = pick(0.07, 0.0) * np.sin(2 * math.pi * r / 0.62) + pick(0.05, 0.0) * np.sin(26 * a) * np.clip(r - 0.8, 0, 1)
        g = (q[2] - 1.75 + 0.66 * np.sqrt(r * r + 0.05)) * 0.83 - rel
        return smax(smax(g, r - 2.45, 0.15), -q[2] - 0.35, 0.1)
    f.add(Func(hat, L.c - 2.9, L.c + 2.9), k=0.03)
    f.add(Torus(L.p((0, 0, 0.05)), L.R[:, 2], 2.32, pick(0.27, 0.45)), k=0.05)
    f.add(L.sphere((0, 0, 1.62), pick(0.36, 0.5)), k=0.05)
    # hoe: blade bitten into the bank, haft leaning on the post
    a, b = A([8.9, -1.6, 1.35]), A([4.45, -3.5, 7.0])
    d = _n(b - a)
    r = config.r_haft(0.42)
    f.add(Cone(a - d * 0.4, b + d * 1.0, r), k=0.03)
    Rb = np.stack([_n(np.cross(d, (0, 0, 1.0))), np.cross(_n(np.cross(d, (0, 0, 1.0))), d), -d], 1)
    f.add(Box(a + A([0.35, 0.1, -0.45]), (0.95, pick(0.36, 0.52), 1.3), 0.15, Rb @ rot_matrix(38, 0, 0)), k=0.05)
    f.add(Torus(a + d * 0.15, d, r + 0.05, 0.26), k=0.04)


# ------------------------------------------------------------------ cloud
def _billow(f, c, n, r, spin, turns=1.55, flat=0.72, hand=1):
    """A lobe of cloud facing n, with a scroll carved into it."""
    pick = config.fdm_pick
    c, n = A(c, float), _n(A(n, float))
    u = _n(np.cross((0.05, 0.1, 1.0), n))
    v = np.cross(n, u)
    f.add(Ellipsoid(c, (r, r, r * flat), np.stack([u, v, n], 1)), k=0.14)
    P, w = [], []
    for q in np.linspace(0, 1, 34):
        b = spin + hand * 2 * math.pi * turns * q
        rr = r * (0.97 - 0.77 * q ** 0.85)
        P.append(c + (u * math.cos(b) + v * math.sin(b)) * rr + n * r * flat * math.sqrt(max(0.0, 1 - (rr / r) ** 2)))
        w.append(pick(0.2, 0.26) * (0.75 + 0.25 * math.sin(math.pi * q)))
    f.sub(_limb(P, w, 2), k=0.1)


def _streams(f, L):
    """Streams of cloud that sweep over the surface already in f and wind up into scrolls, as in the old prints.
    L: (x, z, r, spin, hand) with x the distance round the cloud from the middle of its back."""
    pick = config.fdm_pick
    out = []
    for x0, z0, r, spin, hand in L:
        P, w = [], []
        for q in np.linspace(-0.42, 1.0, 58):
            b = spin + hand * 2 * math.pi * 1.45 * q
            rr = r * (1 - 0.8 * q ** 0.9) if q > 0 else r * (1 + 9.0 * q * q)  # scroll, and the tail that feeds it
            x, z = x0 + rr * math.cos(b), z0 + rr * math.sin(b)
            a = math.pi / 2 - x / 6.6
            if not 0.7 < z < 24.0:
                continue
            o = A([0, 4.0, z])
            p = f.surface_point(o, (math.cos(a), math.sin(a), 0), 9.5)
            if p is None:
                continue
            t = r / 2.9 * (0.78 - 0.22 * q if q > 0 else 0.78 * (1 + q / 0.42) ** 0.7 + 0.1)
            P.append(p - _n(p - o) * (0.12 if q > -0.2 else 0.12 + 3.2 * (-0.2 - q)))
            w.append(max(t, pick(0.34, 0.5)))
        if len(P) > 6:
            P = A(P)
            P[1:-1] = (P[:-2] + 2 * P[1:-1] + P[2:]) / 4
            out.append(_limb(P, w, 2))
    for t in out:
        f.add(t, k=0.1)


def _cloud(f, seed):
    """A thunderhead that rises behind the gate, spreads over it, and curls forward round the beast."""
    for c, rad in (((0, 5.2, 2.0), (6.6, 4.8, 4.0)), ((0.6, 4.8, 7.0), (5.4, 4.2, 5.0)), ((0, 4.2, 13.5), (7.2, 5.0, 5.2)),
                   ((-0.4, 3.6, 18.6), (5.6, 4.4, 4.6)), ((-5.0, 3.0, 12.6), (3.0, 2.8, 2.8)), ((5.0, 3.0, 12.6), (3.0, 2.8, 2.8)),
                   # billows of the back, uneven in size
                   ((-3.6, 6.6, 1.8), (4.0, 3.4, 3.0)), ((4.6, 6.6, 1.2), (3.6, 3.0, 2.2)), ((2.8, 7.2, 5.2), (3.0, 2.4, 2.4)),
                   ((-3.0, 6.6, 7.2), (3.2, 2.8, 2.4)), ((-4.6, 5.6, 14.6), (4.2, 3.8, 3.6)), ((3.8, 6.0, 12.0), (4.0, 3.4, 3.2)),
                   ((3.4, 5.2, 18.0), (3.6, 3.6, 3.0)), ((-1.2, 5.0, 21.2), (3.4, 3.0, 2.8))):
        f.add(Ellipsoid(c, rad), k=0.45)
    _streams(f, [(-1.8, 16.6, 3.1, 2.2, 1), (5.6, 11.0, 2.7, 0.4, -1), (-7.4, 11.2, 2.3, 5.2, 1), (0.8, 5.4, 2.6, 3.6, -1),
                 (-3.6, 11.6, 1.9, 0.2, -1), (3.4, 14.9, 1.8, 3.4, 1), (-7.6, 17.4, 2.0, 3.6, 1), (0.6, 21.0, 1.9, 3.0, -1), (-7.0, 3.4, 2.1, 0.6, -1), (8.0, 3.6, 2.2, 2.4, 1), (5.4, 18.6, 2.1, 4.2, 1)])
    rng = np.random.default_rng(seed)
    L = []
    for s in (-1, 1):  # scroll-carved lobes of the front, bottom to top
        L += [((s * 6.2, 3.6, 1.6), (s * 0.7, -0.6, 0.35), 2.2), ((s * 5.0, 3.6, 5.4), (s * 0.85, -0.5, 0.2), 2.2),
              ((s * 4.4, 1.9, 9.0), (s * 0.55, -0.85, -0.05), 1.8), ((s * 8.0, 1.7, 13.4), (s * 0.7, -0.7, 0.1), 2.5),
              ((s * 6.2, 1.4, 17.4), (s * 0.7, -0.6, 0.4), 2.4)]
    L += [((-3.6, 3.2, 21.2), (-0.45, -0.3, 0.8), 2.3), ((3.5, 3.2, 21.0), (0.45, -0.3, 0.8), 2.1), ((-0.4, 3.2, 23.2), (0.0, -0.75, 0.65), 2.8)]
    for c, n, r in L:
        _billow(f, c, n, r * rng.uniform(0.9, 1.1), rng.uniform(0, 6.28), rng.uniform(1.4, 1.75), hand=1 if c[0] >= 0 else -1)
    # wisps that end in a curl
    for s, z, y, dz in ((-1, 0.75, 1.6, 0.0), (1, 0.75, 1.3, 0.0)):
        P = [A([s * 5.4, y + 2.4, z]), A([s * 7.2, y + 0.2, z]), A([s * 8.9, y - 0.4, z + 0.1])]
        e = P[-1]
        for q in np.linspace(0.1, 1.0, 12):
            b = 2 * math.pi * 1.15 * q
            P.append(e + A([s * math.sin(b) * 1.15 * (1 - 0.6 * q), 0, 1.15 - math.cos(b) * 1.15 * (1 - 0.6 * q)]))
        f.add(_limb(P, [0.95, 0.75, 0.6, 0.55, 0.52, 0.5], 5), k=0.25)


def _bolt(f):
    """Lightning: a flat, bevelled zigzag from the cloud into the paddy, with a splash where it strikes."""
    pick = config.fdm_pick
    a, b = A([-7.3, 2.6, 13.0]), STRIKE - A([0, 0, 0.5])
    d = b - a
    ln = float(np.linalg.norm(d))
    d = d / ln
    s = _n(A([1.0, 0.25, 0]) - d * float(d @ A([1.0, 0.25, 0])))
    m = np.cross(s, d)
    V = A([(-0.9, 0), (1.1, 0), (0.55, 3.9), (1.8, 3.65), (0.6, 7.8), (1.6, 7.6), (0.45, 13.6), (-0.45, 13.6), (-0.6, 9.0),
           (-1.6, 9.2), (-0.65, 5.0), (-1.85, 5.2)]) * A([pick(1.0, 1.1), ln / 13.6])

    def fn(X, Y, Z):
        q = (X - a[0], Y - a[1], Z - a[2])
        u, v, t = (e[0] * q[0] + e[1] * q[1] + e[2] * q[2] for e in (s, d, m))
        g, inside = None, False
        for (x0, y0), (x1, y1) in zip(V, np.roll(V, -1, 0)):  # signed distance to the outline
            ex, ey = x1 - x0, y1 - y0
            k = np.clip(((u - x0) * ex + (v - y0) * ey) / (ex * ex + ey * ey), 0, 1)
            e = np.hypot(u - x0 - k * ex, v - y0 - k * ey)
            g = e if g is None else np.minimum(g, e)
            if y0 != y1:
                inside = inside ^ (((y0 > v) != (y1 > v)) & (u < x0 + (v - y0) * ex / ey))
        g = np.where(inside, -g, g)
        return np.maximum(np.maximum(g, np.abs(t) - pick(0.5, 0.6)), (g + 0.8 * np.abs(t)) * 0.78 - 0.1)  # bevelled edges
    f.add(Func(fn, np.minimum(a, b) - 2.2, np.maximum(a, b) + 2.2), k=0.03)
    for i in range(pick(8, 6)):
        a = 2 * math.pi * i / pick(8, 6)
        o = A([math.cos(a), math.sin(a), 0])
        b = STRIKE + o * 0.7
        f.add(_limb([b - A([0, 0, 0.3]), b + o * 0.3 + A([0, 0, 0.6]), b + o * 0.7 + A([0, 0, 1.0])], [0.42, pick(0.34, 0.5), pick(0.3, 0.5)], 3), k=0.1)
    _rings(f, STRIKE, (1.9,))


# ------------------------------------------------------------------ the beast
def _lock(f, p, d, ln, r, sag=0.0, side=(0, 0, 0), k=0.06):
    """Pointed lock of fur from p along d, its tip pulled by sag (down) and side."""
    pick = config.fdm_pick
    p, d = A(p, float), _n(A(d, float))
    s = A(side, float)
    g = A([0, 0, -1.0]) * sag
    f.add(_limb([p - d * 0.3, p + d * ln * 0.4 + s * 0.15, p + d * ln * 0.75 + g * 0.45 + s * 0.6, p + d * ln * 0.95 + g + s * 1.1],
                [r * 0.95, pick(r, max(r, 0.6)), pick(r * 0.72, max(r * 0.72, 0.54)), pick(0.27, 0.5)], 4), k=k)


def _hand(f, c, R, curl, spread):
    """Four-fingered clawed hand; local frame: fingers along +Z, palm facing -Y. curl: bend per joint (degrees)."""
    pick = config.fdm_pick
    L = Local(c, R)
    f.add(L.ell((0, 0, 0), (1.35, 0.8, 1.3)), k=0.25)
    f.add(L.ell((0, -0.35, -0.6), (1.0, 0.7, 0.7)), k=0.2)
    fingers = [(x, 0.95, a * spread, 1.0) for x, a in ((-0.95, -20), (0.0, 0), (0.95, 20))] + [(-1.25, -0.5, -62, 0.85)]
    for x, z, a, s in fingers:
        p = A([x, -0.05 if z > 0 else -0.45, z])
        t = math.radians(a)
        b = 0.0
        P = [p]
        for ln, cr in ((1.35 * s, curl[0]), (1.15 * s, curl[1])):
            b += math.radians(cr)
            p = p + ln * A([math.sin(t) * math.cos(b), -math.sin(b), math.cos(t) * math.cos(b)])
            P.append(p)
        f.add(_limb([L.p(q) for q in P], [pick(0.52, 0.6), pick(0.48, 0.58), pick(0.46, 0.57)], 4), k=0.12)
        for q in P[:2]:
            f.add(L.sphere(q + A([0, 0.14, 0.05]), 0.55), k=0.12)  # knuckles
        C = [p]
        for ln, cr in ((0.75, curl[2]), (0.8, curl[2])):
            b += math.radians(cr)
            C.append(C[-1] + ln * A([math.sin(t) * math.cos(b), -math.sin(b), math.cos(t) * math.cos(b)]))
        f.add(_limb([L.p(q) for q in C], [pick(0.44, 0.56), pick(0.38, 0.54), pick(0.27, 0.5)], 5), k=0.03)


def _arms(f, rng):
    pick = config.fdm_pick
    for s, sh, el, wr in ((-1, A([-4.4, 0.6, 15.0]), A([-8.6, -0.9, 13.6]), HAND_R - A([0.0, -0.75, 1.5])),
                          (1, A([4.4, 0.4, 14.2]), A([7.7, -1.8, 11.6]), HAND_L + A([0.75, 0.1, 1.75]))):
        f.add(_limb([sh, sh * 0.5 + el * 0.5 + A([0, 0, 0.35]), el], [2.0, 1.65, 1.3]), k=0.4)
        f.add(_limb([el, el * 0.5 + wr * 0.5 + _n(el - sh) * 0.3, wr], [1.3, 1.3, 0.9]), k=0.3)
        Q = _curve([sh, sh * 0.5 + el * 0.5 + A([0, 0, 0.35]), el, el * 0.5 + wr * 0.5 + _n(el - sh) * 0.3, wr], pick(9, 6))
        rs = np.interp(np.linspace(0, 1, len(Q)), (0, 0.25, 0.5, 0.75, 1), (1.7, 1.45, 1.15, 1.1, 0.75))
        for i in range(1, len(Q)):  # shaggy coat, hanging from the arm
            d = _n(Q[i] - Q[i - 1])
            u = _n(np.cross(d, (0.1, 1.0, 0.2)))
            v = np.cross(d, u)
            m = pick(7, 5)
            for j in range(m):
                a = 2 * math.pi * (j + 0.5 * (i % 2)) / m + rng.uniform(-0.15, 0.15)
                o = u * math.cos(a) + v * math.sin(a)
                # the coat runs from the hand to the elbow, and from the elbow to the shoulder, as gravity takes it
                fl = d * (0.6 if i < len(Q) / 2 else -0.6) + o * 0.42 + A([0, 0, -0.55])
                _lock(f, Q[i] * 0.6 + Q[i - 1] * 0.4 + o * rs[i] * 0.85, fl, rng.uniform(1.4, 2.0), pick(0.44, 0.56), 0.35)
    f.add(_limb([HAND_R - A([0.0, -0.75, 1.5]), HAND_R], [0.9, 0.9]), k=0.2)
    _hand(f, HAND_R, rot_matrix(16, -8, 12), (22, 34, 24), 1.15)
    # the other hand: palm on the beam, fingers over the front edge
    f.add(_limb([HAND_L + A([0.75, 0.1, 1.75]), HAND_L + A([0.1, 0.0, 1.2])], [0.9, 0.85]), k=0.2)
    _hand(f, HAND_L + A([0.0, 0.05, 1.05]), rot_matrix(72, 0, 0) @ rot_matrix(0, 0, 0), (28, 62, 14), 0.5)


def _head(f, rng):
    L, pick = HEAD, config.fdm_pick
    f.add(_limb([(0, 3.5, 16.0), L.p((0, 1.0, 0))], [4.2, 3.3]), k=0.6)
    ops = [("add", L.ell((0, 0.4, 0.5), (3.2, 3.2, 2.9)), 0.5),
           ("add", L.ell((0, -2.3, 0.05), (2.25, 1.9, 1.35)), 0.45),           # muzzle
           ("add", _limb([L.p(q) for q in ((-2.6, 0.3, -1.5), (-1.9, -1.7, -3.35), (0, -2.9, -3.85), (1.9, -1.7, -3.35), (2.6, 0.3, -1.5))],
                         [1.0, 0.9, 0.95, 0.9, 1.0]), 0.3),                      # lower jaw
           ("add", L.ell((0, -0.5, -3.2), (2.0, 2.0, 0.9)), 0.4),
           ("sub", L.ell((0, -2.3, -1.95), (1.85, 2.6, 1.15)), 0.2)]             # gape
    ops += [("add", L.ell((0, -4.0, 0.75), (1.15, 0.7, 0.68)), 0.15)]            # nose
    for s in (-1, 1):
        ops += [("add", L.ell((s * 0.85, -3.8, 0.55), (0.62, 0.62, 0.55)), 0.12),
                ("sub", L.ell((s * 0.62, -4.45, 0.42), (0.3, 0.45, 0.24)), 0.06),
                ("add", _limb([L.p(q) for q in ((s * 0.4, -3.7, -0.75), (s * 1.6, -3.1, -0.45), (s * 2.35, -1.6, -0.75), (s * 2.5, -0.4, -1.6))], [0.5, 0.55, 0.5, 0.4]), 0.12),  # lip
                ("sub", L.ell((s * 1.42, -2.35, 1.35), (1.05, 0.9, 0.85)), 0.15),   # socket
                ("add", L.sphere((s * 1.4, -2.3, 1.38), 0.84), 0.03),            # bulging eye
                ("sub", L.sphere((s * 1.3, -3.2, 1.25), pick(0.28, 0.33)), 0.04),
                ("add", _limb([L.p(q) for q in ((s * 0.3, -3.0, 1.75), (s * 1.1, -2.85, 2.35), (s * 2.2, -2.0, 2.95), (s * 2.9, -0.8, 2.9))], [0.5, 0.52, 0.5, 0.45]), 0.12),
                ("add", _limb([L.p(q) for q in ((s * 0.7, -3.1, 0.75), (s * 1.5, -2.95, 0.42), (s * 2.35, -2.0, 0.7))], [0.33, 0.36, 0.33]), 0.1),   # lower lid
                ("add", L.ell((s * 2.3, -1.1, 0.2), (0.85, 0.9, 0.7)), 0.3)]
        for i in range(pick(3, 0)):  # snarl
            ops.append(("sub", _limb([L.p(q) for q in ((s * 0.15, -3.35 + 0.35 * i, 1.35 + 0.12 * i), (s * 0.75, -3.4 + 0.3 * i, 1.0), (s * (1.25 + 0.3 * i), -3.55 + 0.5 * i, 0.3))], [0.07, 0.12, 0.07]), 0.08))
    f.apply_ops(ops)
    # teeth: long fangs at the corners of the upper jaw, tusks below, small ones between
    def tooth(p, d, ln, r):
        p, d = A(p, float), _n(A(d, float))
        f.add(_limb([L.p(p - d * 0.3), L.p(p + d * ln * 0.5 + A([0, -0.08, 0])), L.p(p + d * ln)], [r, r * 0.85, pick(0.24, 0.45)], 4), k=0.03)
    for s in (-1, 1):
        tooth((s * 1.65, -3.0, -0.8), (s * 0.05, -0.1, -1), 1.75, pick(0.5, 0.58))
        tooth((s * 1.85, -2.3, -3.1), (s * 0.15, -0.15, 1), 1.55, pick(0.48, 0.58))
        for x, y in ((0.45, -3.6), (1.05, -3.4))[: pick(2, 1)]:
            tooth((s * x, y, -0.85), (0, 0, -1), 0.65, pick(0.33, 0.48))
        for y in (-2.15, -1.4)[: pick(2, 0)]:
            tooth((s * 2.1, y, -0.95), (0, 0, -1), 0.7, 0.36)
    # pointed, tattered ears
    for s in (-1, 1):
        f.add(_limb([L.p((s * 2.4, 0.2, 2.2)), L.p((s * 3.7, 0.2, 3.5)), L.p((s * 4.5, 0.5, 5.0))], [1.0, 0.8, pick(0.34, 0.5)], 5), k=0.2)
        f.sub(_limb([L.p((s * 2.75, -0.75, 2.6)), L.p((s * 3.65, -0.6, 3.55)), L.p((s * 4.2, -0.15, 4.4))], [0.3, 0.42, 0.15], 5), k=0.1)
    # mane: rows of locks that stream from the face, up over the crown and down past the jaw
    for row, (n, y, rr, ln, fw) in enumerate(((pick(26, 15), 1.7, 3.0, 3.2, 0.55), (pick(26, 15), 0.6, 3.05, 3.0, 0.35), (pick(23, 14), -0.55, 2.85, 2.5, 0.15))):
        for i in range(n):
            a = math.radians(-168 + 336 * (i + 0.5 * (row % 2)) / (n - 0.5)) + rng.uniform(-0.05, 0.05)
            sa, ca = math.sin(a), math.cos(a)
            if row == 2 and ca < -0.35 and abs(sa) < 0.55:
                continue
            if abs(abs(math.degrees(a)) - 47) < 11 and row > 0:
                continue  # ears
            z = ca * 0.95 + 0.1
            p = L.p((sa * rr * (1.0 if ca > -0.3 else 0.92), y, z * rr - (0.9 if ca < -0.2 else 0)))
            d = L.R @ _n(A([sa * 0.9, fw, ca * 0.8 + 0.1]))
            q = rng.uniform(0.85, 1.2)
            _lock(f, p, d, ln * q, pick(0.52, 0.64), 0.9 + 0.5 * abs(sa), (0.4 * rng.uniform(-1, 1), 0.3, 0))
    # forelock between the brows, bushy brows, whiskers on the lip and a beard under the jaw
    for i in range(pick(7, 5)):
        x = -1.5 + 3.0 * i / (pick(7, 5) - 1)
        _lock(f, L.p((x, -1.7, 2.75)), L.R @ A([x * 0.35, -0.35, 0.9]), rng.uniform(1.4, 2.0), pick(0.44, 0.56), 0.3, (0.3 * x, 0.6, 0))
    for s in (-1, 1):
        for i in range(pick(5, 3)):
            t = i / (pick(5, 3) - 1)
            _lock(f, L.p((s * (0.9 + 1.7 * t), -2.8 + 1.4 * t, 2.4 + 0.5 * t)), L.R @ A([s * (0.45 + 0.8 * t), -0.1 + 0.2 * t, 1.0 - 0.45 * t]), rng.uniform(1.3, 1.7) + 0.9 * t, pick(0.42, 0.54), 0.1 + 0.3 * t)
        for i in range(pick(5, 3)):
            t = i / (pick(5, 3) - 1)
            _lock(f, L.p((s * (2.1 + 0.5 * t), -2.4 + 1.7 * t, -0.2 - 0.6 * t)), L.R @ A([s * 1.0, 0.1 + 0.5 * t, 0.45 - 0.9 * t]), rng.uniform(1.5, 2.5), pick(0.42, 0.54), 0.7)
        for i in range(pick(5, 3)):
            t = i / (pick(5, 3) - 1)
            _lock(f, L.p((s * (1.35 + 1.1 * t), -2.6 + 2.3 * t, -4.0 + 0.8 * t)), L.R @ A([s * 0.35, -0.15, -1.0]), rng.uniform(1.7, 2.3), pick(0.46, 0.56), 0.2)


def _tongue(f):
    """The red tongue: broad and thick, hollowed along the middle, rolling out over the jaw and down to the channel."""
    pick = config.fdm_pick
    L = HEAD
    Q = _curve([L.p((0, -0.2, -2.2)), L.p((0, -2.3, -2.35)), L.p((0.05, -4.3, -2.55)), A([-0.2, -7.3, 11.9]), A([0.35, -7.0, 8.9]), A([0.9, -5.6, 6.2]),
                A([0.5, -5.2, 3.8]), A([-0.4, -6.4, 1.7]), A([-0.8, -8.3, 1.0]), A([-0.6, -9.9, 1.7]), A([-0.3, -10.0, 3.0]), A([-0.2, -9.1, 3.4])], 160)
    T = np.gradient(Q, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    tt = np.linspace(0, 1, len(Q))
    S = np.cross(T, np.cross(A([1.0, 0, 0]), T))
    ang = 0.28 * np.sin(2 * math.pi * tt * 1.3)
    S = np.stack([np.cos(ang), 0 * ang, np.sin(ang) * 0.6], 1)
    S = S - T * np.sum(S * T, 1)[:, None]
    S /= np.linalg.norm(S, axis=1)[:, None]
    N = np.cross(S, T)
    if N[60] @ A([0, -1.0, 0]) < 0:
        N = -N
    W = np.interp(tt, (0, 0.2, 0.4, 0.62, 0.8, 0.92, 1), (1.25, 1.35, 1.45, 1.5, 1.3, 0.9, 0.25))

    def at(u, k):
        return np.interp(u, tt, k)

    def fn(u, v):
        x = (v - 0.5) * 2
        w = at(u, W)
        h = 0.42 * x * x - 0.1 + 0.07 * np.sin(60 * u) * (1 - x * x)
        return tuple(at(u, Q[:, k]) + at(u, S[:, k]) * x * w + at(u, N[:, k]) * h for k in range(3))
    f.add(Sheet(fn, pick(0.62, 0.7), 19.0), k=0.08)
    i = np.arange(18, 146, 4)
    f.sub(_limb(Q[i] + N[i] * pick(0.52, 0.62), [0.1] + [pick(0.27, 0.28)] * (len(i) - 2) + [0.1], 2), k=0.12)
    if not config.FDM:  # taste buds and drips
        rng = np.random.default_rng(12)
        for _ in range(60):
            j = int(rng.uniform(25, 135))
            x = rng.uniform(0.35, 0.85) * rng.choice((-1, 1))
            f.add(Sphere(Q[j] + S[j] * x * W[j] + N[j] * (0.5 + 0.42 * x * x), 0.17), k=0.06)


def build(seed=7979):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    f = Field((-R, -R, -0.7), (R, R, 28.0), config.vox(config.fdm_pick(0.092, 0.1)))
    _fields(f, R_top, seed)
    _gate(f)
    for x, y in ((-5.3, -6.9), (-7.5, -6.0), (-5.6, -3.9), (5.3, -8.0), (6.2, -3.9), (9.0, -3.9)):
        _rice(f, x, y, rng)
        if math.hypot(x, y) < 8.7:
            _rings(f, (x, y), (1.15,))
    _hat_and_hoe(f)
    _cloud(f, seed)
    _bolt(f)
    _head(f, rng)
    _arms(f, rng)
    _tongue(f)
    # ---- trim to the base
    X, Y, Z = f.grid()
    q = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = smax(f.d, q - (R_top - 0.12 + (R - R_top) * np.clip((Z - 0.4) / 2.0, 0, 1)), 0.12).astype(np.float32)
    f.fill_voids()
    s = f.to_manifold()
    parts = s.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), [(round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts][:12])
    m = bevel_base(META["diam"]) + s.simplify(config.vox(0.007)).translate((0, 0, H))
    HEAD_TOP = float(m.bounding_box()[5] - H)
    return m


def measure_height(m):
    """Top of the storm cloud above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/akashita.py",
#  "items": [
#   {"id": "detail:akashita", "name": "Akashita", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.9, "preview": "dnd-minis/previews/detail/akashita.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["grassland", "water"],
#     "features": ["flooded rice paddies", "hoe", "lightning bolt", "matted mane", "red tongue", "rice seedlings", "shaggy face", "sluice gate", "storm cloud", "straw hat", "thundercloud swirls"],
#     "origin": ["japanese"],
#     "pose": ["bursting from a cloud over a sluice gate, claws raised, tongue lapping the channel"],
#     "race": ["akashita"],
#     "role": ["sluice guardian"],
#     "weapons": ["claws"]}}
#  ]}
# ///

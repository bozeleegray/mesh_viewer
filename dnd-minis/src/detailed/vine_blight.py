"""Vine Blight, Medium, 25 mm base: a strangling vine that has grown itself a body in the ruins and armed it with the sword of
the last explorer who came through.

Detail pass, sculpted from scratch:
- Pose: one root-foot up on a fallen column drum, trunk pitched forward, the left arm thrown out at the viewer with its
  tendril fingers spread, the right arm wound up behind the head with a stolen sword caught in its coils.
- Body: legs and arms are ropes of twisted creepers. The trunk is a basket of woven vines, burst open in front, with the skull
  of the explorer looking out through the bars and one bony arm still groping between them.
- Head: a hollow face of bark-like vine, scowling brow, seed eyes at the bottom of their sockets, a gaping maw set with
  thorns, a beard of tendrils and two curling horns of new growth.
- Leaves: a mantle of overlapping ivy leaves over the shoulders and down the back, a mane of them on the head, a ragged skirt.
- Base: temple paving, a fluted column drum, a block carved with a stepped fret, the explorer's helmet with a creeper
  through it, and roots running out over all of it.
In FDM the vines, thorns and leaves are thicker and fewer, and the trunk behind the bars is less deeply hollowed.

Engraved HP 26 (Vine Blight).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.interpolate import CubicSpline
from scipy.ndimage import gaussian_filter

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Local, Sphere, rot_matrix, smax
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.skeleton_mage import _skull
from detailed.yokai_kit import A, axes, finish, ground, lay, new_field

META = {"name": "Vine Blight", "diam": 25.0, "size": "M", "height": 26.5, "color": (122, 142, 92)}
TAGS = {"category": "monster", "race": "vine blight", "creature_type": "plant", "role": "ambusher",
        "weapons": ["constricting vines", "sword"], "gear": [], "armor": "none",
        "features": ["vines", "leaves", "whip arms", "thorns", "hollow face", "seed eyes", "skull in the trunk"],
        "pose": "one foot on a column drum, reaching out, a stolen sword coiled up behind its head"}
HEAD_TOP = None

CH = Local((-0.1, 0.0, 16.4), rot_matrix(20, 0, -6))
HD = Local((-0.7, -4.2, 23.6), rot_matrix(2, 6, -12), 1.12)
PEL = A(0.0, 2.0, 10.4)
DRUM = Local((4.7, -5.4, 2.3), rot_matrix(0, 4, 24))
SH_R, EL_R, WR_R = A(-4.6, 0.6, 20.0), A(-8.6, 3.2, 22.6), A(-8.3, 0.4, 27.4)
SH_L, EL_L, WR_L = A(4.4, -0.6, 19.4), A(8.4, -1.4, 16.8), A(5.9, -5.4, 18.0)


# ------------------------------------------------------------------ plant parts shared with other figures
def _bez(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


def _tube(ops, pts, r0, r1, k=0.12):
    n = len(pts) - 1
    for i in range(n):
        ops.append(("add", Cone(pts[i], pts[i + 1], r0 + (r1 - r0) * i / n, r0 + (r1 - r0) * (i + 1) / n), k))


def _leaf(ops, c, nrm, ax, size):
    nrm, ax = _n(nrm), _n(ax)
    sd = _n(np.cross(nrm, ax))
    ax = np.cross(sd, nrm)
    M = np.stack([sd, ax, nrm], 1)
    t = config.fdm_pick(0.36, 0.5)
    ops.append(("add", Ellipsoid(c + ax * size * 0.8, np.array([size * 0.55, size, t]), M), 0.06))
    ops.append(("add", Cone(c, c + ax * size * 1.8, t * 0.9, config.r_feature(0.2)), 0.04))  # midrib and tip


# ------------------------------------------------------------------ plant parts of this figure
def _ivy(f, root, d, n, L, w=None, bend=0.25, k=0.05):
    """Ivy leaf from root along d, upper face toward n: heart-shaped base, two side points, drawn-out tip; it folds up along
    the midrib and droops (bend > 0) at the tip."""
    d = _n(A(d))
    n = _n(A(n) - d * float(A(n) @ d))
    s = np.cross(n, d)
    w = w or 0.46 * L
    t = config.fdm_pick(0.32, 0.56)
    vein = config.fdm_pick(0.09, 0.0)

    def fn(X, Y, Z):
        q = (X - root[0], Y - root[1], Z - root[2])
        a, b, c = (e[0] * q[0] + e[1] * q[1] + e[2] * q[2] for e in (d, s, n))
        u = np.clip(a / L, 0, 1)
        ab = np.abs(b)
        c = c + bend * L * u * u - 0.22 * ab
        W = w * np.interp(u, (0, 0.06, 0.2, 0.34, 0.5, 0.62, 0.85, 1.0), (0.42, 0.72, 0.98, 1.0, 0.62, 0.52, 0.27, 0.1))
        rib = 0.12 * np.exp(-(b / 0.2) ** 2) - vein * np.exp(-(((a - 0.8 * ab) / 0.62 + 0.3) % 1 - 0.5) ** 2 / 0.022) * np.clip(ab / 0.25 - 0.6, 0, 1)
        g = smax(ab - W, np.maximum(a - L, -a - 0.15), 0.12)
        return smax(g * 0.75, (np.abs(c) - t - rib) * 0.85, config.fdm_pick(0.12, 0.4))
    e = root + d * L
    m = w + t + 0.3
    lo, hi = np.minimum(root, e), np.maximum(root, e)
    f.add(Func(fn, np.minimum(lo, lo - n * bend * L) - m, np.maximum(hi, hi - n * bend * L) + m), k=k)


def _path(pts):
    P = A(pts)
    u = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    return CubicSpline(u / u[-1], P)


def _frames(S, n):
    """Points and rotation-minimizing frames along the curve S."""
    T = np.linspace(0, 1, n)
    P, D = S(T), [_n(v) for v in S(T, 1)]
    U = [axes(D[0])[:, 0]]
    for d in D[1:]:
        U.append(_n(U[-1] - d * (U[-1] @ d)))
    return P, D, U


def _rope(f, pts, R, r, n, turns, rng, k=0.07, core=True, ends=0.0):
    """Creepers twisted into a rope along pts. R: radius of the lay from end to end, r: radii of the strands. Returns the strands."""
    n = config.fdm_pick(n, max(3, n - 1))
    m = 7 + int(abs(turns) * 9)
    P, D, U = _frames(_path(pts), m)
    t = np.linspace(0, 1, m)
    RR, rr = np.interp(t, np.linspace(0, 1, len(R)), R), np.interp(t, np.linspace(0, 1, len(r)), r)
    rr = np.maximum(rr, config.fdm_pick(0.33, 0.56))
    if core:
        f.add(_limb(list(P), list(np.maximum(RR * 0.92, 0.4)), 2), k=0.1)
    out = []
    for i in range(n):
        ph = 2 * math.pi * i / n + rng.uniform(-0.15, 0.15)
        a = ph + 2 * math.pi * turns * t
        bump = 1 + 0.14 * np.sin(2.3 * t * math.pi * 2 + 5 * ph)
        Q = [P[j] + (U[j] * math.cos(a[j]) + np.cross(D[j], U[j]) * math.sin(a[j])) * RR[j] * bump[j] for j in range(m)]
        f.add(_limb(Q, list(rr * rng.uniform(0.88, 1.12)), 3), k=k)
        out.append(Q)
    return out


def _thorn(f, p, d, L=0.9, r=0.34):
    pick = config.fdm_pick
    d = _n(d)
    f.add(Cone(p - d * 0.3, p + d * L * pick(1, 0.8), pick(r, 0.6), pick(0.2, 0.45)), k=0.12)


def _curl(p, d, up, L, turn=1.3, n=12):
    """Points of a tendril that leaves p along d and rolls up toward `up`."""
    d = _n(d)
    up = _n(up - d * (up @ d))
    out, a, q = [A(p)], 0.0, A(p)
    for i in range(n):
        s = (i + 1) / n
        q = q + (d * math.cos(a) + up * math.sin(a)) * L / n * (1.35 - 0.7 * s)
        a += turn * 2 * math.pi / n * 1.6 * s ** 1.4
        out.append(q)
    return out


# ------------------------------------------------------------------ trunk
def _outer(f, o, d, reach=8.0):
    p = f.surface_point(o, d, reach)
    return None if p is None else p


def _trunk(f, rng):
    pick = config.fdm_pick
    f.add(CH.ell((0, 0.9, 0.4), (4.0, 3.5, 4.6)), k=0.3)
    f.add(CH.ell((0, 1.0, 3.4), (4.5, 2.9, 2.2)), k=0.8)
    f.add(Ellipsoid(PEL + A(0, -0.1, 0.2), (2.9, 2.4, 2.0)), k=1.0)
    f.add(_limb([CH.p((0, 1.2, 2.5)), CH.p((0, 0.2, 5.6)), HD.p((0, 1.0, -0.4))], [2.5, 2.0, 1.7], 4), k=0.8)
    # creepers wound round it, both ways, over and under one another; all are laid on the plain trunk
    S = _path([PEL + A(0, 0, -1.2), PEL + A(0, -0.4, 2.0), CH.p((0, 0.9, -1.0)), CH.p((0, 0.9, 2.0)), CH.p((0, 0.8, 4.6))])
    vines = []
    n = pick(17, 11)
    for j in range(n):
        s = 1 if j % 2 else -1
        ph = 2 * math.pi * j / n + rng.uniform(-0.2, 0.2)
        t0, t1 = rng.uniform(0.0, 0.22), rng.uniform(0.86, 1.0)
        turns = rng.uniform(0.55, 0.95) * s
        Q = []
        for t in np.linspace(t0, t1, 20):
            a = ph + 2 * math.pi * turns * t
            c = S(t)
            p = _outer(f, c, A(math.cos(a), math.sin(a), 0.12))
            if p is not None:
                u = _n(p - c)
                Q.append(p + u * (0.12 + 0.28 * math.sin(9.4 * t + 2.1 * j)))
        vines.append((Q, rng.uniform(0.5, 0.78)))
    # across the shoulders and round the nape
    for i in range(pick(9, 6)):
        u = i / (pick(9, 6) - 1)
        Q = []
        for v in np.linspace(-1, 1, 15):
            c = CH.p((3.6 * v, 0.4, 3.6))
            w = math.radians(28 + 118 * u + 16 * v * (1 if i % 2 else -1))
            p = _outer(f, c, CH.R @ A(0.25 * v, math.cos(w), math.sin(w)), 6.5)
            if p is not None:
                Q.append(p + _n(p - c) * (0.1 + 0.25 * math.sin(5 * v + 2.4 * i)))
        if len(Q) > 3:
            vines.append((Q, rng.uniform(0.5, 0.7)))
    for i in range(pick(8, 5)):
        w = math.radians(-20 + 220 * i / (pick(8, 5) - 1))
        Q = []
        for t in np.linspace(0, 1, 9):
            c = CH.p((0, 0.9, 2.6)) * (1 - t) + HD.p((0, 0.9, -0.4)) * t
            a = w + 0.9 * t * (1 if i % 2 else -1)
            p = _outer(f, c, A(math.cos(a), math.sin(a), 0.15), 6.0)
            if p is not None:
                Q.append(p + _n(p - c) * 0.18)
        if len(Q) > 3:
            vines.append((Q, rng.uniform(0.5, 0.65)))
    # the hollow, and what is in it
    f.sub(CH.ell((0.1, -2.6, -0.3), pick((2.7, 3.2, 3.3), (2.5, 2.7, 3.1))), k=0.35)
    front = CH.R @ A(0.03, -1.0, 0.05)
    for Q, r in vines:
        r = max(r, pick(0.4, 0.62))
        seg = []
        for q in Q + [None]:  # they part in front of the skull
            hole = q is not None and (lambda v: v[1] < -0.6 and (v[0] / 2.5) ** 2 + ((v[2] + 0.4) / 2.8) ** 2 < 1)(CH.R.T @ (q - CH.c))
            if q is None or hole:
                if len(seg) > 3:
                    f.add(_limb(seg, [r * 0.8, r, r, r * 0.8], 3), k=0.07)
                seg = []
            else:
                seg.append(q)
    L = Local(CH.p((0.25, -1.75, -0.35)), CH.R @ rot_matrix(-14, 14, 12), 1.0)
    f.add(CH.ell((0.1, 0.4, 0.2), (2.0, 1.2, 2.4)), k=0.2)
    _skull(f, L)
    # lips of the hollow: thick vines round its edge
    for s in (-1, 1):
        P = [CH.p(q) for q in ((s * 0.2, -2.9, 3.9), (s * 1.9, -2.9, 2.9), (s * 2.95, -2.35, 0.6), (s * 2.7, -2.0, -1.9), (s * 0.9, -2.2, -3.6), (-s * 0.6, -1.9, -4.4))]
        f.add(_limb(P, [0.62, 0.7, 0.72, 0.66, 0.6, 0.5], 6), k=0.08)
        for q, d in ((P[1], (s * 0.5, -1, 0.4)), (P[2], (s * 0.6, -1, -0.1)), (P[3], (s * 0.5, -1, -0.5))):
            _thorn(f, q, CH.R @ A(d))
    # bars across it
    for P in (((-2.9, -2.4, 1.9), (-1.2, -3.6, 2.75), (0.9, -3.7, 2.9), (2.9, -2.5, 2.9)), ((-2.7, -2.2, -3.2), (-1.0, -3.7, -3.1), (1.2, -3.7, -2.9), (2.9, -2.3, -1.9))):
        f.add(_limb([CH.p(q) for q in P], [pick(0.46, 0.58)] * 4, 6), k=0.08)


def _bone_arm(f):
    """The explorer's arm, through the bars and hanging, the hand half closed."""
    pick = config.fdm_pick
    r = pick(0.36, 0.55)
    a, b = CH.p((-2.1, -3.1, -2.5)), CH.p((-2.6, -4.4, -6.2))
    f.add(_limb([CH.p((-2.0, -0.9, -0.2)), a], [pick(0.5, 0.62), pick(0.42, 0.58)], 2), k=0.06)
    f.add(Sphere(a, pick(0.66, 0.78)), k=0.1)
    for s in (-1, 1) if not config.FDM else (0,):
        f.add(_limb([a + A(s * 0.36, 0, 0), (a + b) / 2 + A(s * 0.5, 0, 0), b + A(s * 0.3, 0, 0)], [r * 1.1, r * 0.95, r], 3), k=0.05)
    f.add(Sphere(b, pick(0.62, 0.75)), k=0.12)
    for i in range(4):
        x = i - 1.5
        p = b + A(x * pick(0.38, 0.45), -0.15, -0.6)
        q = p + A(x * 0.28, -0.75, -1.0)
        e = q + A(x * 0.1, 0.35, -1.05)
        f.add(_limb([p, q, e], [pick(0.31, 0.5), pick(0.31, 0.5), pick(0.3, 0.48)], 2), k=0.05)
    p = b + A(0.6, -0.2, -0.3)
    f.add(_limb([p, p + A(0.7, -0.5, -0.5), p + A(0.8, -0.7, -1.3)], [pick(0.33, 0.5)] * 3, 2), k=0.05)


# ------------------------------------------------------------------ head
def _head(f, rng):
    L, pick = HD, config.fdm_pick
    lb = lambda P, q, n=6: _limb([L.p(v) for v in P], [v * L.s for v in q], n)  # noqa: E731
    r = lambda v: max(v, pick(0.3, 0.5))  # noqa: E731
    ops = [("add", L.ell((0, 0.5, 0.5), (1.95, 2.2, 1.9)), 0.5), ("add", L.ell((0, -0.9, -0.3), (1.5, 1.2, 1.3)), 0.5),
           ("add", L.ell((0, -0.2, -1.9), (1.5, 1.5, 1.0)), 0.5)]
    for s in (-1, 1):
        ops += [("sub", L.ell((s * 0.82, -1.75, 0.3), (0.62, 0.95, 0.55), rot_matrix(0, s * 24, 0)), 0.15)]
    ops += [("sub", L.ell((0, -1.75, -1.75), (1.12, 1.35, pick(0.95, 0.9))), 0.2)]
    f.apply_ops(ops)
    # vines running from the brow over the crown to the nape
    for x in pick((-1.5, -0.95, -0.35, 0.3, 0.9, 1.5), (-1.3, -0.45, 0.45, 1.3)):
        P = [(x * 0.55, -1.85, 0.95), (x * 0.95, -1.2, 1.75), (x * 1.25, 0.4, 2.15 - 0.3 * x * x), (x * 1.2, 1.9, 1.3 - 0.2 * x * x), (x * 0.9, 2.5, -0.4)]
        f.add(lb(P, [r(0.34), r(0.42), r(0.46), r(0.42), r(0.36)]), k=0.08)
    for s in (-1, 1):
        f.add(lb([(s * 0.05, -2.15, 0.35), (s * 0.75, -2.15, 0.85), (s * 1.5, -1.45, 1.25), (s * 2.0, -0.2, 1.3)], [r(0.42), r(0.5), r(0.46), r(0.36)]), k=0.12)  # scowl
        f.add(lb([(s * 0.3, -2.2, -0.35), (s * 1.0, -1.95, -0.35), (s * 1.65, -1.1, -0.1), (s * 2.0, 0.2, 0.2)], [r(0.33), r(0.4), r(0.4), r(0.34)]), k=0.12)  # cheek
        f.add(lb([(s * 1.85, 0.2, -0.3), (s * 1.62, -0.6, -1.7), (s * 1.15, -1.7, -2.65), (0, -2.2, -2.95)], [r(0.42), r(0.45), r(0.45), r(0.48)]), k=0.15)  # jaw
        f.add(lb([(s * 1.95, 0.6, -0.8), (s * 1.6, 0.2, -2.0), (s * 1.0, -0.8, -3.0)], [r(0.5), r(0.5), r(0.42)]), k=0.12)
        f.add(L.sphere((s * 0.82, -1.18, 0.27), pick(0.36, 0.46)), k=0.04)  # seed eyes
        if not config.FDM:
            f.sub(L.cone((s * 0.80, -1.75, 0.27), (s * 0.80, -1.45, 0.27), 0.1), k=0.03)
    f.add(lb([(0, -2.05, 0.7), (0, -2.45, 0.0), (0, -2.45, -0.5)], [r(0.34), r(0.42), r(0.42)]), k=0.12)  # nose knot
    f.add(lb([(-1.4, -1.5, -0.75), (-0.7, -2.15, -0.72), (0, -2.35, -0.75), (0.7, -2.15, -0.72), (1.4, -1.5, -0.75)], [r(0.32)] * 5), k=0.1)  # upper lip
    # thorn teeth
    R0, R1 = pick((0.31, 0.23), (0.44, 0.38))
    for x in pick((-1.1, -0.62, -0.18, 0.3, 0.72, 1.12), (-0.85, 0.05, 0.9)):
        y = -2.2 + 0.5 * x * x
        big = 1.35 if abs(abs(x) - 0.65) < 0.12 else 1.0
        f.add(L.cone((x, y, -0.8), (x * 0.95, y + 0.02, -1.15 - 0.42 * big), R0, R1), k=0.05)
    for x in pick((-0.9, -0.42, 0.06, 0.5, 0.95), (-0.45, 0.5)):
        y = -2.1 + 0.55 * x * x
        f.add(L.cone((x, y, -2.75), (x, y - 0.02, -2.15), R0, R1), k=0.05)
    # beard of tendrils
    for x, y, h, c in ((-1.15, -1.6, 1.8, -0.9), (-0.45, -2.1, 1.0, -0.5), (0.35, -2.1, 1.15, 0.6), (1.15, -1.55, 1.9, 0.9)):
        P = [(x, y, -2.8), (x * 1.05, y - 0.15, -2.8 - h * 0.45), (x * 1.0 + 0.25 * c, y + 0.15, -2.8 - h * 0.85), (x + 0.75 * c, y + 0.1, -2.8 - h)]
        f.add(lb(P, [r(0.4), r(0.36), r(0.32), r(0.31)]), k=0.12)
    # horns of new growth, rolled at the tip like fern fronds
    for s, h in ((-1, 1.0), (1, 0.82)):
        P = _curl(L.p((s * 1.45, 0.2, 1.7)), L.R @ A(s * 0.55, 0.55, 1.0), L.R @ A(s * 0.9, -0.5, -0.4), 6.6 * h, 1.05)
        f.add(_limb(P, [0.72, 0.62, 0.52, pick(0.42, 0.56), pick(0.42, 0.58)], 3), k=0.2)


# ------------------------------------------------------------------ limbs
def _roots(f, c, dirs, rng, L=4.6, r=0.6, up=1.6):
    """Root toes from the ankle c, down onto whatever lies there and creeping on over it."""
    for a in dirs:
        a = math.radians(a)
        l = L * rng.uniform(0.8, 1.2)
        P = [A(c)]
        for t in np.linspace(0.28, 1, 11):
            w = a + 0.5 * math.sin(3.1 * t + 7 * a)
            x, y = c[0] + math.cos(w) * l * t, c[1] + math.sin(w) * l * t
            q = math.hypot(x, y)
            if q > 11.2:
                x, y = x * 11.2 / q, y * 11.2 / q
            p = lay(f, x, y, 0.08, c[2] + 0.7)
            p[2] = max(p[2], c[2] - up * 3 * t) if t < 0.35 else p[2]
            P.append(p)
        f.add(_limb(P, [r * 1.25, r * 1.1, r, r * 0.85, r * 0.7, max(r * 0.55, config.fdm_pick(0.31, 0.5))], 4), k=0.2)


def _legs(f, rng):
    hl, kl, al = PEL + A(1.9, -0.6, 0.2), A(5.2, -3.4, 10.3), A(4.3, -4.6, 5.3)
    hr, kr, ar = PEL + A(-1.9, 0.2, 0.0), A(-4.3, 1.4, 6.2), A(-4.0, 4.8, 1.5)
    _rope(f, [hl, (hl + kl) / 2 + A(0.3, 0, 0.5), kl, (kl + al) / 2 + A(0.3, 0.2, 0), al], [1.45, 1.35, 1.2, 1.05, 0.95], [0.82, 0.75, 0.7, 0.62, 0.6], 5, 1.7, rng)
    _rope(f, [hr, (hr + kr) / 2 + A(-0.5, 0, 0.2), kr, (kr + ar) / 2 + A(-0.1, -0.1, 0), ar], [1.5, 1.45, 1.25, 1.1, 1.05], [0.85, 0.8, 0.7, 0.65, 0.62], 5, -1.6, rng)
    for k_, o in ((kl, (0.2, -0.9, 0.5)), (kr, (-0.4, -0.9, 0.2))):  # knots for knees
        for i in range(2):
            f.add(Torus(k_ + A(o) * 0.35 + A(0, 0, 0.45 - 0.9 * i), _n(A(o) + A(0.4 - 0.8 * i, 0.2, 1.4)), 1.35, config.fdm_pick(0.5, 0.6)), k=0.12)
        _thorn(f, k_ + A(o) * 1.6, A(o), 1.2, 0.42)
    _roots(f, al, (-114, -90, -66, -42), rng, 3.9, 0.62)
    _roots(f, ar, (-170, -125, -75, -20, 40, 85, 140), rng, 5.2, 0.7)


def _arms(f, rng):
    pick = config.fdm_pick
    for s, sh in ((-1, SH_R), (1, SH_L)):
        f.add(Sphere(sh, 1.9), k=0.8)
    # right arm, back and up; its strands run on into the coil round the hilt
    _rope(f, [CH.p((-2.6, 1.2, 3.6)), SH_R, (SH_R + EL_R) / 2 + A(0, 0.3, -0.3), EL_R, (EL_R + WR_R) / 2 + A(-0.5, 0.4, 0), WR_R],
          [1.3, 1.4, 1.2, 1.05, 0.9, 0.75], [0.8, 0.8, 0.7, 0.62, 0.55, 0.5], 4, 2.1, rng)
    g, d = A(-7.3, -2.0, 29.0), _n(A(0.62, 0.36, 0.72))
    M = axes(d)
    t = np.linspace(0, 1, 34)
    w0 = math.atan2((WR_R - g) @ M[:, 1], (WR_R - g) @ M[:, 0])
    Q = [g + d * (-1.5 + 2.7 * u) + (M[:, 0] * math.cos(w0 + 15.5 * u) + M[:, 1] * math.sin(w0 + 15.5 * u)) * pick(0.98, 1.05) for u in t]
    f.add(_limb([WR_R - _n(WR_R - EL_R) * 0.6, WR_R] + Q, [0.85, 0.72] + [pick(0.5, 0.6)] * 30 + [pick(0.36, 0.55)] * 2, 2), k=0.08)
    e = Q[-1]
    f.add(_limb(_curl(e, d * 0.3 + (Q[-1] - Q[-3]), A(-0.6, -1.0, 0.3), 3.4, 0.95), [pick(0.42, 0.56), pick(0.32, 0.52)], 3), k=0.08)
    _sword(f, g, d)
    # left arm, thrown forward
    _rope(f, [CH.p((2.4, 1.0, 3.4)), SH_L, (SH_L + EL_L) / 2 + A(0.4, 0, 0.5), EL_L, (EL_L + WR_L) / 2 + A(0.5, 0, -0.4), WR_L],
          [1.3, 1.4, 1.2, 1.1, 1.05, 0.95], [0.8, 0.8, 0.7, 0.65, 0.62, 0.55], 4, -2.0, rng)
    f.add(Ellipsoid(WR_L + A(0, -0.4, 0.1), (1.35, 1.2, 1.15)), k=0.3)
    for i, (a, b, L) in enumerate(((-1.0, 0.65, 5.2), (-0.35, 1.1, 5.4), (0.42, 1.05, 4.9), (0.95, 0.35, 4.0), (-0.75, -0.8, 4.2))):
        o = _n(A(a, -0.55, b))
        P = _curl(WR_L + A(a * 0.6, -0.5, b * 0.5), o, A(-0.1 * a, -1.0, -0.65 * b), L, 0.62)
        f.add(_limb(P, [0.68, 0.58, pick(0.48, 0.55), pick(0.33, 0.53)], 3), k=0.12)
        if not config.FDM:
            for j in (3, 6):
                _thorn(f, P[j], A(a, 0.5, b) + 0.0, 0.62, 0.28)


def _sword(f, g, d):
    """Broad, notched explorer's sword, point up."""
    pick = config.fdm_pick
    s = _n(np.cross(d, A(0.35, -1.0, 0.1)))
    n = np.cross(d, s)
    b, e = g + d * 1.9, g + d * 11.4
    f.add(_limb([g - d * 2.2, b], [pick(0.5, 0.6)] * 2, 2), k=0.0)
    f.add(Sphere(g - d * 2.6, 0.85), k=0.1)
    f.add(FlatCone(b, e - d * 1.7, 0.92, 0.82, pick(0.72, 1.15), side=s, rr=0.18), k=0.04)
    f.add(FlatCone(e - d * 1.9, e, 0.8, 0.22, pick(0.7, 1.1), side=s, rr=0.18), k=0.04)
    f.add(_limb([b, e - d * 1.6], [pick(0.44, 0.64), pick(0.42, 0.6)], 2), k=0.08)  # ridge of the blade
    f.add(_limb([b - s * 2.0 + d * 0.5, b - s * 0.9, b + s * 0.9, b + s * 2.0 + d * 0.5], [pick(0.5, 0.62), pick(0.42, 0.6), pick(0.42, 0.6), pick(0.5, 0.62)], 4), k=0.08)
    for t, q in ((4.6, 1), (6.9, -1), (8.1, 1)):
        c = b + d * t + s * q * 1.02
        f.sub(Cone(c - n * 1.0, c + n * 1.0, 0.24), k=0.05)


# ------------------------------------------------------------------ foliage
def _foliage(f, rng):
    pick = config.fdm_pick
    big = pick(1.0, 1.15)
    S = _path([CH.p((0, 1.0, -4.2)), CH.p((0, 0.9, 0)), CH.p((0, 0.6, 3.2)), CH.p((0, -0.2, 5.0))])
    jobs = []
    # mantle down the back, laid like tiles from the bottom row up
    for i, (t, n, half) in enumerate(((0.1, 5, 62), (0.32, 6, 80), (0.54, 7, 95), (0.74, 7, 100), (0.95, 6, 85))):
        for j in range(n):
            a = 90 + half * (2 * (j + 0.5 * (i % 2) * 0.5) / (n - 1) - 1) + rng.uniform(-5, 5)
            w = math.radians(a)
            u = CH.R @ A(math.cos(w), math.sin(w), 0.22)
            jobs.append((S(t), u, A(0, 0, -1.0) + u * 0.32 + A(math.cos(w) * 0.35, 0, 0), rng.uniform(2.9, 3.5) * big))
    # shoulder tufts
    for s, sh in ((-1, SH_R), (1, SH_L)):
        for v in ((0.9, 0.2, 0.3), (0.75, -0.8, 0.15), (0.5, 0.9, 0.5), (0.7, -0.2, 0.9), (0.15, -0.7, 0.9)):
            u = _n(A(s * v[0], v[1], v[2]))
            jobs.append((sh, u, A(s * 0.75, v[1] * 0.5, -0.75) + u * 0.2, rng.uniform(2.6, 3.1) * big))
    for c, u, d, L in jobs:
        p = f.surface_point(c, u, 6.0)
        if p is None:
            continue
        if L > 0 and np.linalg.norm(p - c) > 5.4:
            continue
        _ivy(f, p - u * 0.12, d, u + A(0, 0, 0.5), L)
    # skirt
    for a, L in ((-150, 3.2), (-105, 3.0), (-62, 2.7), (-15, 3.1), (35, 3.4), (78, 3.6), (118, 3.4), (165, 3.2)):
        w = math.radians(a)
        u = A(math.cos(w), math.sin(w), 0)
        p = f.surface_point(PEL + A(0, 0, 0.9), u, 5.0)
        if p is not None:
            _ivy(f, p - u * 0.1, A(0, 0, -1.0) + u * 0.4, u + A(0, 0, 0.3), L * big, bend=0.12)
    # mane
    for x, y, z, L in ((0.0, 0.2, 1, 3.0), (-0.7, 0.3, 0.8, 2.8), (0.7, 0.35, 0.8, 2.8), (0.0, 1.0, 0.45, 3.2), (-0.9, 0.9, 0.2, 2.9), (0.9, 0.9, 0.2, 2.9), (0, 1, -0.25, 3.0)):
        u = HD.R @ _n(A(x, y, z))
        c = HD.p((0, 0.5, 0.3))
        p = f.surface_point(c, u, 5.0)
        if p is not None and np.linalg.norm(p - c) < 3.7:  # not on a horn
            _ivy(f, p - u * 0.15, HD.R @ A(x * 0.5, 1.0, 0.1 - 0.75 * y) + u * 0.12, u + A(0, 0, 0.35), L * big, bend=0.22)
    # single leaves along the arms and legs
    for a, b, t, u, d in ((SH_R, EL_R, 0.75, (-0.7, 0.2, -0.7), (-0.6, 0.6, -0.8)), (EL_R, WR_R, 0.35, (-1, 0.4, 0), (-0.8, 0.5, -0.5)), (EL_R, WR_R, 0.7, (0.6, 0.8, 0), (0.5, 0.9, -0.2)),
                          (SH_L, EL_L, 0.7, (0.8, 0.4, 0.5), (0.8, 0.5, -0.3)), (EL_L, WR_L, 0.4, (0.9, 0, 0.3), (0.7, 0.2, -0.7)), (EL_L, WR_L, 0.75, (0, 0.1, 1), (-0.5, 0.7, 0.4)),
                          (PEL + A(1.9, -0.6, 0.2), A(5.2, -3.4, 10.3), 0.6, (-0.2, -0.6, 0.8), (-0.3, -0.8, -0.7)), (A(5.2, -3.4, 10.3), A(4.3, -4.6, 5.3), 0.45, (1, 0.2, 0), (0.8, 0.3, -0.7)), (A(-4.3, 1.4, 6.2), A(-4.0, 4.8, 1.5), 0.4, (-1, 0, 0.2), (-0.7, -0.4, -0.7))):
        u = _n(A(u))
        p = f.surface_point(a + (b - a) * t, u, 3.0)
        if p is not None:
            _ivy(f, p - u * 0.15, A(d), u + A(0, 0, 0.4), 2.6 * big)


# ------------------------------------------------------------------ base
def _ruin(f, rng):
    """Fluted column drum, carved block, helmet."""
    pick = config.fdm_pick
    R, h = 2.55, 3.0
    nf = pick(14, 10)

    def drum(X, Y, Z):
        q = [DRUM.R[0, i] * (X - DRUM.c[0]) + DRUM.R[1, i] * (Y - DRUM.c[1]) + DRUM.R[2, i] * (Z - DRUM.c[2]) for i in range(3)]
        a, r = np.arctan2(q[2], q[1]), np.sqrt(q[1] ** 2 + q[2] ** 2)
        fl = 0.26 * np.sqrt(np.abs(np.sin(0.5 * nf * a)) + 0.02)
        edge = h + 0.28 * np.sin(3 * a + 1) * np.sin(5 * a)
        g = smax(r - R - 0.12 + 0.26 - fl, np.abs(q[0]) - edge, 0.15)
        return np.maximum(g, -np.maximum(np.maximum(np.abs(q[1]), np.abs(q[2])) - 0.6, h - 0.55 - np.abs(q[0]))) * 0.8  # dowel sockets
    f.add(Func(drum, DRUM.c - 4.4, DRUM.c + 4.4), k=0.08)
    # carved block with a stepped fret, sunk at one corner
    B = Local((5.2, 7.2, 1.35), rot_matrix(7, -8, -32))
    f.add(B.box((0, 0, 0), (2.9, 1.7, 1.9), 0.18), k=0.08)
    w = pick(0.2, 0.3)
    for sy in (1,):
        y = 1.72 * sy
        for x0 in (-1.35, 1.35):
            P = [(-1.0, -0.9), (-1.0, 0.9), (0.85, 0.9), (0.85, -0.45), (-0.2, -0.45), (-0.2, 0.25)]
            for (a, b), (c, d) in zip(P[:-1], P[1:]):
                f.sub(B.cone((x0 + a, y, b), (x0 + c, y, d), w), k=0.04)
    for x in (-1.4, 0.0, 1.4):
        f.sub(B.sphere((x, 0, 2.05), 0.45), k=0.06)
    f.sub(_limb([B.p(q) for q in ((-0.6, 2.0, 1.9), (-0.2, 1.0, 2.0), (0.5, 0.4, 1.95), (0.7, -0.8, 1.95), (1.4, -1.9, 1.9))], [0.22, 0.3, 0.2, 0.26, 0.2], 3), k=0.04)
    # helmet, on its side
    H = Local((-6.0, -6.6, 1.5), rot_matrix(-24, 26, -38), 1.0)
    f.add(H.ell((0, 0, 0.1), (2.15, 2.4, 2.2)), k=0.1)
    f.add(Torus(H.p((0, 0, -0.35)), H.R @ A(0, 0.12, 1.0), 2.3, pick(0.42, 0.56)), k=0.08)
    f.sub(H.ell((0, -2.1, -1.0), (1.35, 1.5, 1.1)), k=0.12)
    f.add(_limb([H.p(q) for q in ((0, -2.3, 0.0), (0, 0, 2.35), (0, 2.35, 0.0))], [pick(0.42, 0.55)] * 3, 8), k=0.1)
    f.add(_limb([H.p(q) for q in ((0, -2.35, -0.2), (0, -2.55, -1.5))], [pick(0.42, 0.55)] * 2, 3), k=0.1)  # nasal
    for i in range(8):
        w = 2 * math.pi * (i + 0.5) / 8
        f.add(H.sphere((2.68 * math.cos(w), 2.68 * math.sin(w), -0.35), 0.28), k=0.04)
    return H


def _undergrowth(f, H, rng):
    """Creepers over the ground, the stones and the helmet, with leaves of their own."""
    pick = config.fdm_pick
    big = pick(1.0, 1.15)
    runs = (((-3.4, -2.8), (-4.6, -4.6), (-6.0, -6.4), (-7.6, -7.6), (-9.6, -5.0), (-10.6, -1.8)),
            ((-2.0, 6.0), (0.6, 7.4), (3.6, 7.0), (6.0, 6.4), (8.4, 5.0), (10.6, 2.4)),
            ((-6.0, 6.6), (-8.4, 4.4), (-10.4, 2.6), (-10.9, 0.0)),
            ((0.0, -2.0), (-0.8, -5.0), (0.2, -8.0), (-1.6, -10.8)),
            ((-1.0, 8.4), (1.0, 10.6), (-3.2, 10.9), (-6.6, 9.0)))
    for P in runs:
        S = _path([(x, y, 0) for x, y in P])
        Q = [lay(f, *S(t)[:2], 0.1, 9.0) for t in np.linspace(0, 1, 16)]
        f.add(_limb(Q, [pick(0.52, 0.62), pick(0.5, 0.6), pick(0.36, 0.55)], 2), k=0.12)
        for i, t in enumerate(np.linspace(0.18, 0.95, 5)):
            p, d = S(t)[:2], _n(S(t, 1))
            s = 1 if i % 2 else -1
            v = A(-d[1] * s, d[0] * s, 0) + d * 0.4
            q = lay(f, p[0], p[1], 0.0, 9.0)
            e = p + _n(v)[:2] * 2.0
            if math.hypot(*e) > 11.3 or q[2] > 7:
                continue
            z = lay(f, e[0], e[1], 0.0, 9.0)
            if abs(z[2] - q[2]) > 1.6:
                continue
            _ivy(f, q + A(0, 0, 0.15), z + A(0, 0, 0.3) - q, A(0, 0, 1.0), rng.uniform(2.0, 2.5) * big, bend=0.06)


def build(seed=1597):
    global HEAD_TOP
    D = META["diam"]
    R = base_dims(D)[0]
    rng = np.random.default_rng(seed)
    f = new_field(D, 40.0, config.fdm_pick(0.088, 0.095))
    f.add(ground(R, "flagstone", seed), k=0.0)
    H = _ruin(f, rng)
    _undergrowth(f, H, rng)
    _legs(f, rng)
    _trunk(f, rng)
    _arms(f, rng)
    _head(f, rng)
    _foliage(f, rng)
    _bone_arm(f)
    f.d -= config.fdm_pick(0.025, 0.05)  # a little thicker all over: leaf edges, thorns and the teeth of the skull
    if config.FDM:  # soften ridges and rims that a 0.4 mm nozzle cannot follow
        f.d = gaussian_filter(np.clip(f.d, -2.0, 2.0), 0.9).astype(np.float32)
    HEAD_TOP = float(HD.p((0, 0.4, 2.55))[2])
    return finish(f, D, config.vox(0.011))


def measure_height(m):
    """Top of the crown above the base top (horns, leaves and sword excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/vine_blight.py",
#  "items": [
#   {"id": "detail:vine_blight", "name": "Vine Blight", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.5, "preview": "dnd-minis/previews/detail/vine_blight.jpg", "hp": 26, "armor_class": 12, "challenge": 0.5, "stat_block": "Vine Blight (Monster Manual 2014)", "engraved": "HP 26",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest", "ruins"],
#     "features": ["hollow face", "leaves", "seed eyes", "skull in the trunk", "thorns", "vines", "whip arms"],
#     "pose": ["one foot on a column drum, reaching out, a stolen sword coiled up behind its head"],
#     "race": ["vine blight"],
#     "role": ["ambusher"],
#     "weapons": ["constricting vines", "sword"]}}
#  ]}
# ///

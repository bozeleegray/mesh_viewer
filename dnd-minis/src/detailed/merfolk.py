"""Merfolk, Medium, 25 mm base: a merman warrior holding a sunken ship's anchor against a moray eel.
His tail winds once round the leaning shank; he twists out from it with a barbed trident in both hands, levelled past
his left shoulder at the moray that has shot up out of a broken amphora with its jaws wide open.

Sculpted from scratch (the Merfolk Wavebenders are his unarmed kin):
- Tail: a tube along one spline, wound round the shank and across the sand to a lifted, rayed fluke, with rows of
  overlapping scales that shrink toward the tip (`scales`), a dorsal fin and a pair of hip fins.
- Body: chest, belly and arm muscles built in a frame turned against the hips (`T`); a scallop pauldron on a strap, a girdle
  of kelp cord with hanging fronds and a bone knife, forearm fins, gill slits.
- Head: scowling over the left shoulder, a rayed crest from brow to nape, fin ears, a forked beard, wet locks behind.
- Anchor: shank, stock, one buried arm and one raised arm with its palm, ring and chain running off into the sand.

Base: rippled sea-bed sand, two reef rocks, the amphora with its broken side, coral, barnacles and a starfish.

Engraved HP 11 (SRD 5.1 Merfolk).

Conventions: millimetres, Z up, the base faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from scipy.ndimage import gaussian_filter

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Sphere, frame, rot_matrix
from detailed.bandit_kit import grip_ops, head_ops
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import two_bone
from detailed.merfolk_wavebender_breaker import _fin
from detailed.thunderbird import _limb, _shard
from detailed.undead import spline

META = {"name": "Merfolk", "diam": 25.0, "size": "M", "height": 23.4, "color": (96, 140, 150)}
TAGS = {"category": "monster", "race": "merfolk", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["trident", "knife"], "gear": ["shell pauldron", "kelp girdle", "anchor", "broken amphora"], "armor": "none",
        "features": ["fish tail", "scales", "fluke", "fin ears", "crest fin", "forked beard", "long hair", "moray eel"],
        "pose": "tail wound round a sunken anchor, trident levelled at a moray eel"}
H = base_dims(META["diam"])[1]
HEAD_TOP = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


T = Local(V(0.2, 0.6, 10.6), rot_matrix(9, 0, -22))  # chest frame: origin at the hips
HEAD_C = T.p((0.35, -0.75, 10.9))
HEAD_R = rot_matrix(12, 4, 34)
HS = 0.92

# trident: a line from the butt behind his right shoulder to the points in front of the moray
HAND = {-1: V(-4.3, -1.9, 16.7), 1: V(1.8, -5.0, 13.4)}
AIM = _n(HAND[1] - HAND[-1])

# anchor
CROWN, TOP = V(1.0, 2.2, 0.3), V(-6.0, 6.0, 14.6)
SHANK = _n(TOP - CROWN)

TAIL = [V(*p) for p in ((0.25, 0.5, 10.9), (0.5, 0.2, 9.2), (1.2, 0.8, 7.0), (1.4, 3.4, 5.3), (-1.0, 6.3, 4.0), (-4.6, 5.2, 2.9), (-5.6, 1.4, 2.0), (-3.2, -2.1, 1.7),
                        (1.2, -2.9, 1.6), (5.6, -1.6, 1.6), (8.4, 1.6, 2.7), (8.8, 4.4, 5.4), (8.3, 5.2, 8.0))]
TAIL_R = [1.5, 2.45, 2.4, 2.25, 2.1, 1.95, 1.8, 1.62, 1.42, 1.2, 0.98, 0.8, 0.68]
ROCKS = ((-7.4, -4.6, 2.5, 2.7, 6, -6), (5.6, 8.0, 2.2, 1.7, -6, 4))


def fp(resin, fdm):
    return config.fdm_pick(resin, fdm)


def ring(c, axis, ref, r, t0=0.0, t1=2 * math.pi, n=25):
    """Points on a circle of radius r (or (r1, r2)) about axis, starting toward ref."""
    axis = _n(axis)
    u = _n(np.asarray(ref, float) - axis * float(axis @ np.asarray(ref, float)))
    v = np.cross(axis, u)
    a, b = r if isinstance(r, tuple) else (r, r)
    return [c + u * a * math.cos(t) + v * b * math.sin(t) for t in np.linspace(t0, t1, n)]


# ------------------------------------------------------------------ sea bed
def sand(R, seed):
    n1, n2 = Noise2(3.4, seed), Noise2(0.9, seed + 1)
    Q = np.array(spline(TAIL[5:11], 6))

    def fn(X, Y, Z):
        X, Y = np.broadcast_arrays(X, Y)[:2]
        x, y = X[..., :1], Y[..., :1]
        s = (0.35 * x + 0.94 * y) / 1.9 + 0.55 * n1(x, y)
        s = s - np.floor(s)
        rip = np.where(s < 0.68, s / 0.68, (1 - s) / 0.32)  # asymmetric current ripples
        h = 0.3 + 0.42 * rip * rip * (3 - 2 * rip) + 0.22 * n1(x * 0.7, y * 0.7) + 0.05 * n2(x, y)
        d = np.min([np.hypot(x - c[0], y - c[1]) for c in Q], axis=0)
        h = h + 0.5 * np.exp(-((d - 1.9) / 0.7) ** 2)  # sand pushed up along the tail
        t = np.clip((R - 1.1 - np.hypot(x, y)) / 1.6, 0, 1)
        return (Z - H - (-0.12 + (h + 0.12) * t * t * (3 - 2 * t))) * 0.75
    return Func(fn, (-R, -R, H - 0.6), (R, R, H + 2.0))


def anchor(f):
    f.add(_limb([CROWN, CROWN + (TOP - CROWN) * 0.5, TOP], [1.0, 0.85, 0.72], 2), k=0.1)
    # raised arm with a spade-shaped palm; the other one is under the sand
    arm = [CROWN + (0, 0, 0.1), V(3.0, 3.6, 0.7), V(4.6, 4.6, 2.4), V(5.2, 5.0, 4.6)]
    f.add(_limb(arm, [1.0, 0.95, 0.78, 0.5]), k=0.25)
    d = _n(arm[3] - arm[2])
    inn = _n(np.cross(d, _n(np.cross(arm[3] - CROWN, (0, 0, 1.0)))))
    M = np.stack([_n(np.cross(d, inn)), d, inn], 1)
    f.add(Ellipsoid(arm[2] + d * 1.1 + inn * 0.35, (1.35, 1.75, fp(0.5, 0.65)), M), k=0.08)
    f.add(_limb([V(-0.4, 1.2, 0.2), V(-2.4, 0.4, 0.5), V(-3.9, -0.2, -0.3)], [0.95, 0.8, 0.6]), k=0.25)
    # wooden stock, banded with iron, across the top of the shank
    c, ax = CROWN + (TOP - CROWN) * 0.86, _n(np.array([0.22, 0.95, -0.12]))
    ax = _n(ax - SHANK * float(ax @ SHANK))
    B = np.stack([_n(np.cross(ax, SHANK)), ax, SHANK], 1)
    for s, e in ((-1, 4.1), (1, 4.1)):
        f.add(_limb([c, c + ax * s * e], [1.05, 0.66], 1), k=0.06)
        for t in (0.75, 2.5):
            f.add(Torus(c + ax * s * t, ax, 1.02 - 0.09 * t, fp(0.24, 0.34)), k=0.04)
        if not config.FDM:  # wood grain
            for a in np.linspace(0, 2 * math.pi, 7)[:-1] + 0.3:
                o = B[:, 0] * math.cos(a) + B[:, 2] * math.sin(a)
                f.sub(_limb([c + ax * s * 1.1 + o * 1.0, c + ax * s * 2.1 + o * 0.9], [0.1, 0.1], 1), k=0.03)
                f.sub(_limb([c + ax * s * 2.9 + o * 0.84, c + ax * s * 4.0 + o * 0.72], [0.1, 0.1], 1), k=0.03)
    # ring, and the chain hanging down to the sand behind
    r = fp(0.36, 0.52)
    rc = TOP + SHANK * 1.0
    f.add(Sphere(TOP, 0.92), k=0.1)
    f.add(_limb(ring(rc, B[:, 1], SHANK, 1.25), [r] * 25, 1), k=0.04)
    path = spline([rc + (-0.95, 0.2, -0.5), V(-8.1, 6.4, 11.4), V(-8.2, 6.6, 7.0), V(-7.9, 6.6, 3.2), V(-7.4, 7.2, 1.0), V(-5.2, 8.7, 0.9), V(-2.4, 9.8, 0.9), V(0.4, 9.7, 0.7), V(2.4, 9.0, 0.3)], 12)
    P = np.array(path)
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    at = lambda s: np.array([np.interp(s, L, P[:, i]) for i in range(3)])  # noqa: E731
    step, i, s = fp(1.62, 1.75), 0, 0.5
    while s < L[-1] - 0.5:
        q, d = at(s), _n(at(s + 0.4) - at(s - 0.4))
        u, v, _ = frame(d, up=(0.3, 1, 0.4))
        side = u if i % 2 else v
        f.add(_limb(ring(q, np.cross(d, side), d, (1.12, 0.68), n=17), [r * 0.92] * 17, 1), k=0.05)
        s += step
        i += 1


def scales(f, b, C, tr, s0, s1, ref):
    """Rows of overlapping scales, each tilted so that its tip stands over the next row."""
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(C, axis=0), axis=1))]
    at = lambda s: np.array([np.interp(s, L, C[:, i]) for i in range(3)])  # noqa: E731
    s, row = s0, 0
    while s < s1:
        c, d = at(s), _n(at(s + 0.3) - at(s - 0.3))
        ref = _n(ref - d * float(ref @ d))
        v = np.cross(d, ref)
        r = float(np.interp(s, L, tr))
        w = max(fp(0.47, 0.6), 0.29 * r + 0.1)
        m = max(6, int(round(2 * math.pi * r / (1.6 * w))))
        for j in range(m):
            a = 2 * math.pi * (j + 0.5 * (row % 2)) / m
            nr = ref * math.cos(a) + v * math.sin(a)
            y = _n(d * 0.97 + nr * 0.25)
            z = _n(nr - y * float(nr @ y))
            f.add(Ellipsoid(c + nr * (r + 0.02), (w, w * 1.15, fp(0.29, 0.34)), np.stack([np.cross(y, z), y, z], 1)), k=0.04)
        s += w * 1.15
        row += 1


def tail(f):
    C = np.array(spline(TAIL, 8))
    tr = np.interp(np.linspace(0, 1, len(C)), np.linspace(0, 1, len(TAIL_R)), TAIL_R)
    for q in range(0, len(C) - 1, 16):
        e = min(q + 16, len(C) - 1)
        f.add(_limb(C[q:e + 1], tr[q:e + 1], 1), k=0.05)
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(C, axis=0), axis=1))]
    scales(f, None, C, tr, 0.75, L[-1] - 0.4, np.array([1.0, 0, 0]))
    r_, w_ = fp(0.34, 0.52), fp(0.31, 0.5)

    def fin(u0, u1, n, height, out):
        roots, tips = [], []
        for u in np.linspace(u0, u1, n):
            i = int(u * (len(C) - 2))
            d = _n(C[i + 1] - C[i])
            o = _n(out(C[i]) - d * float(out(C[i]) @ d))
            roots.append(C[i] + o * tr[i] * 0.8)
            tips.append(C[i] + o * (tr[i] + height * math.sin(math.pi * (0.16 + 0.8 * (u - u0) / (u1 - u0))) ** 0.8) + d * 0.9)
        f.apply_ops(_fin(roots, tips, r_, w_, 0.8))
    up = lambda c: _n(np.array([c[0] * 0.05, c[1] * 0.05, 1.0]))  # noqa: E731
    fin(0.50, 0.80, fp(10, 8), 1.7, up)
    for sx in (-1, 1):  # hip fins
        o = V(0.4 + sx * 2.1, 0.5, 10.0)
        roots = [o + (0, 0.15 * i, -0.42 * i) for i in range(5)]
        tips = [o + np.array([sx * x, y, z]) for x, y, z in ((1.8, 0.7, 0.5), (2.5, 1.1, -0.7), (2.5, 1.4, -2.0), (1.9, 1.5, -3.1), (1.0, 1.4, -3.8))]
        f.apply_ops(_fin(roots, tips, r_, w_, 0.8))
    e, u = C[-1], _n(C[-1] - C[-5])  # fluke
    ac = _n(np.array([0.55, -0.83, 0.0]))
    bk = _n(np.cross(ac, u))
    for sg in (-1, 1):
        roots, tips = [], []
        for j, (an, ln) in enumerate(((7, 2.1), (22, 3.2), (37, 4.3), (52, 4.8), (68, 4.1))):
            an = math.radians(an)
            roots.append(e - u * 0.1 + ac * sg * 0.09 * j)
            tips.append(e + (u * math.cos(an) + ac * sg * math.sin(an)) * ln + bk * sg * 0.9 * (ln / 4.8) ** 2)
        f.apply_ops(_fin(roots, tips, fp(0.36, 0.52), fp(0.33, 0.5), 0.86))
    f.add(Ellipsoid(e, (0.9, 0.8, 0.9)), k=0.2)


# ------------------------------------------------------------------ amphora and moray
def amphora(f):
    c = V(0.9, -7.7, 1.75)
    d = _n(np.array([0.97, 0.16, 0.1]))
    q = lambda t: c + d * t  # noqa: E731
    f.add(_limb([q(-4.2), q(-3.4), q(-1.6), q(0.4), q(1.8), q(2.7), q(3.7)], [0.55, 0.85, 1.65, 2.0, 1.6, 0.98, 0.95], 5), k=0.1)
    f.add(Torus(q(3.75), d, 1.05, fp(0.36, 0.5)), k=0.06)
    for t, r in ((1.25, 1.84), (-0.7, 1.91)):
        f.add(Torus(q(t), d, r, fp(0.2, 0.3)), k=0.05)
    side = _n(np.cross(d, (0, 0, 1.0)))
    for s in (-1, 1):  # handles from the neck to the shoulder
        o = _n(side * s + np.array([0, 0, 0.75]))
        f.add(_limb([q(3.2) + o * 0.9, q(3.0) + o * 1.75, q(2.1) + o * 2.1, q(1.3) + o * 1.65], [fp(0.36, 0.52)] * 4), k=0.08)
    # hole knocked in the front, with a jagged edge
    o = _n(side + np.array([0, 0, 0.55]))
    h = q(-0.1) + o * 2.0
    e1, e2, _ = frame(o)
    f.sub(Ellipsoid(h, (0.95, 0.95, 0.95)), k=0.04)
    for a in (0.4, 1.9, 3.1, 4.4, 5.4):
        w = e1 * math.cos(a) + e2 * math.sin(a)
        f.sub(Cone(h + w * 0.5, h + w * 1.35, 0.42, 0.14), k=0.03)
    for x, y, a in ((-1.9, -10.0, 20), (3.4, -10.2, -35)):  # shards
        f.add(Box(V(x, y, 0.75), (0.85, 0.6, fp(0.32, 0.5)), 0.15, rot_matrix(14, -10, a)), k=0.06)


EEL = [V(3.6, -7.3, 1.9), V(5.2, -7.0, 1.9), V(7.2, -6.0, 2.0), V(8.9, -4.6, 3.1), V(9.7, -4.2, 5.0), V(9.6, -5.0, 6.7), V(8.8, -5.9, 7.5)]
EEL_D = _n(np.array([-0.80, -0.30, 0.52]))


def moray(f):
    Q = np.array(spline(EEL, 8))
    rr = np.interp(np.linspace(0, 1, len(Q)), [0, 0.3, 0.7, 0.9, 1], [0.8, 0.95, 1.1, 1.2, 1.1])
    f.add(_limb(Q, rr, 1), k=0.08)
    # dorsal fin, one frill along the outside of the curve
    mid = V(6.6, -6.6, 5.0)
    roots, tips = [], []
    for i in np.linspace(12, len(Q) - 4, fp(13, 9)).astype(int):
        d = _n(Q[i + 1] - Q[i])
        o = Q[i] - mid
        o = _n(o - d * float(o @ d))
        roots.append(Q[i] + o * rr[i] * 0.8)
        tips.append(Q[i] + o * (rr[i] + 0.75) - d * 0.25)
    f.apply_ops(_fin(roots, tips, fp(0.32, 0.5), fp(0.31, 0.5), 0.9))
    if not config.FDM:  # spotted skin: shallow pits in staggered rings
        for j, i in enumerate(range(9, len(Q) - 3, 2)):
            u, v, d = frame(Q[i + 1] - Q[i])
            for t in range(6):
                a = 2 * math.pi * (t + 0.5 * (j % 2)) / 6
                f.sub(Sphere(Q[i] + (u * math.cos(a) + v * math.sin(a)) * (rr[i] + 0.12), 0.26), k=0.08)
    # head: domed skull, jaws gaping 50 degrees, needle teeth
    w = _n(np.cross(EEL_D, (0, 0, 1.0)))
    M = np.stack([w, EEL_D, np.cross(w, EEL_D)], 1)
    E = Local(Q[-1] + EEL_D * 0.2, M)
    f.add(E.ell((0, 0.1, 0.35), (1.12, 1.5, 1.2)), k=0.25)
    th = math.radians(26)
    up, lo = np.array([0, math.cos(th), math.sin(th)]), np.array([0, math.cos(th), -math.sin(th)])
    n = np.array([0, -math.sin(th), math.cos(th)])
    f.add(E.cone((0, 0.5, 0.55), np.array([0, 0.5, 0.4]) + up * 2.5, 0.92, 0.5), k=0.2)
    f.add(E.cone((0, 0.4, -0.5), np.array([0, 0.4, -0.4]) + lo * 2.2, 0.78, 0.45), k=0.2)
    f.sub(E.cone((0, 1.1, 0.0), (0, 3.6, 0.0), 0.36, 0.75), k=0.12)
    if not config.FDM:
        for s in (-1, 1):
            for t in (1.2, 1.75, 2.3):
                p = np.array([s * (0.62 - 0.16 * t), 0.5, 0.3]) + up * t
                f.add(E.cone(p, p - n * 0.72, 0.24, 0.12), k=0.04)
                p = np.array([s * (0.55 - 0.14 * t), 0.4, -0.3]) + lo * (t - 0.2)
                f.add(E.cone(p, p + np.array([0, 0.25, 0.62]), 0.24, 0.12), k=0.04)
    for s in (-1, 1):
        f.add(E.sphere((s * 0.72, 1.15, 1.35), 0.34), k=0.06)
        if not config.FDM:
            f.sub(E.sphere((s * 1.04, 1.3, 1.45), 0.13), k=0.03)
            f.sub(E.sphere((s * 1.15, -1.1, 0.1), 0.24), k=0.06)  # gill hole


# ------------------------------------------------------------------ the merman
def body_ops():
    L, k = T, 0.4
    ops = [("add", _limb([V(0.3, 0.4, 9.6), L.p((0, 0, 0.6)), L.p((0, -0.1, 2.6)), L.p((0, 0, 4.4))], [2.3, 2.05, 1.75, 1.9]), 0.0),
           ("add", L.ell((0, 0.05, 5.3), (2.65, 1.75, 2.2)), 0.6),
           ("add", L.cone((-2.3, 0.15, 6.9), (2.3, 0.15, 6.9), 1.0), 0.6),
           ("add", L.cone((0, 0.25, 7.0), (0.2, -0.3, 9.6), 1.35, 1.05), 0.5)]
    for s in (-1, 1):
        ops += [("add", L.ell((s * 1.2, -1.2, 5.75), (1.3, 0.8, 0.95), rot_matrix(0, 0, s * 14)), 0.18),  # chest
                ("add", L.ell((s * 1.95, 0.7, 4.7), (0.95, 1.15, 2.1), rot_matrix(0, s * 12, 0)), 0.35),  # back muscle
                ("add", L.cone((s * 0.5, 0.45, 9.0), (s * 2.5, 0.35, 7.5), 0.55, 0.65), 0.45)]  # trapezius
        for z, w in ((1.35, 0.5), (2.45, 0.54), (3.55, 0.56)):
            ops.append(("add", L.ell((s * 0.6, -1.5 - 0.03 * z, z), (w, 0.42, 0.5)), 0.12))
        for i in range(3):  # ribs and serratus
            ops.append(("add", L.cone((s * 1.55, -1.25, 4.35 - 0.7 * i), (s * 2.15, -0.45, 4.75 - 0.7 * i), 0.24, 0.3), 0.15))
        if not config.FDM:
            for i in range(3):  # gill slits on the neck
                ops.append(("sub", L.cone((s * 1.12, -0.75, 8.75 - 0.36 * i), (s * 1.35, 0.15, 8.95 - 0.36 * i), 0.1), 0.05))
    ops += [("sub", L.cone((0, -2.2, 6.4), (0, -2.05, 1.0), 0.17), 0.2), ("sub", L.sphere((0, -1.98, 1.85), 0.17), 0.1),
            ("sub", L.cone((0, 1.95, 7.0), (0, 2.1, 1.0), 0.22), 0.35)]
    return ops


def arm_ops():
    ops = []
    for s, pole in ((-1, (-0.75, 0.75, -0.35)), (1, (0.95, 0.1, -0.5))):
        S = T.p((s * 3.0, 0.1, 6.75))
        E, W = two_bone(S, HAND[s], 4.5, 4.7, pole)
        b, d = _n(E - S), _n(W - E)
        W = W - d * 1.0
        F, inn = np.stack(frame(b), 1), _n(_n(S - E) + d)
        ops += [("add", Ellipsoid(S + b * 0.4, (1.35, 1.35, 1.7), F), 0.35), ("add", Cone(S, E, 1.05, 0.76), 0.3),
                ("add", Ellipsoid(S + b * 2.5 + inn * 0.4, (0.85, 0.85, 1.35), F), 0.15), ("add", Ellipsoid(S + b * 2.3 - inn * 0.4, (0.8, 0.8, 1.45), F), 0.15),
                ("add", Sphere(E - inn * 0.1, 0.76), 0.15), ("add", Cone(E, W, 0.8, 0.52), 0.15),
                ("add", Ellipsoid(E + d * 1.3 + inn * 0.12, (0.95, 0.88, 1.4), np.stack(frame(d), 1)), 0.2),
                ("add", Cone(W, HAND[s] - d * 0.3, 0.52, 0.55), 0.12)]
        for t in (0.15, 0.6) if not config.FDM else (0.35,):  # cord bracelet
            ops.append(("add", Torus(W - d * t, d, 0.56, fp(0.24, 0.36)), 0.04))
        o = _n(np.cross(d, inn) * 0.3 - inn)  # forearm fin off the outside of the arm
        o = _n(o - d * float(o @ d))
        n = float(np.linalg.norm(W - E))
        roots = [E + d * n * t + o * 0.35 for t in (0.05, 0.28, 0.5, 0.7)]
        tips = [E + d * n * t + o * ln - d * 0.8 for t, ln in ((0.0, 1.7), (0.22, 2.1), (0.45, 1.8), (0.68, 1.25))]
        ops += _fin(roots, tips, fp(0.32, 0.5), fp(0.3, 0.5), 0.78)
        ops += grip_ops(HAND[s], AIM, _n(W - HAND[s]), config.r_haft(0.45), s=1.0)
    return ops


def trident_ops():
    r = config.r_haft(0.45)
    a, b = HAND[-1] - AIM * 4.6, HAND[1] + AIM * 2.7
    up = _n(np.array([0, 0, 1.0]) - AIM * AIM[2])
    ops = [("add", Cone(a, b, r), 0.03), ("add", _limb([a - AIM * 0.9, a - AIM * 0.3, a + AIM * 0.3], [0.32, 0.72, 0.5]), 0.05)]
    for t in (0.0, 0.5, 1.0) if not config.FDM else (0.2,):
        ops.append(("add", Torus(b - AIM * (0.5 + t), AIM, r + 0.02, fp(0.22, 0.3)), 0.04))
    ops.append(("add", Sphere(b, 0.75), 0.1))
    rt = fp(0.4, 0.54)
    for s in (-1, 1):  # outer tines curve out of the socket
        ops.append(("add", _limb([b, b + up * s * 1.0 + AIM * 0.15, b + up * s * 1.6 + AIM * 1.1, b + up * s * 1.6 + AIM * 3.1], [0.55, 0.5, rt * 1.05, rt * 0.85]), 0.08))
        q = b + up * s * 1.6 + AIM * 3.2
        ops.append(("add", Cone(q - AIM * 0.7 - up * s * 0.1, q + AIM * 0.6, rt * 1.3, fp(0.2, 0.5)), 0.05))
        ops.append(("add", Cone(q - AIM * 0.2, q - AIM * 1.0 - up * s * 0.6, rt, fp(0.3, 0.5)), 0.05))  # barb
    q = b + AIM * 4.0
    ops += [("add", Cone(b, q, 0.48, rt), 0.05), ("add", Cone(q - AIM * 0.7, q + AIM * 0.8, rt * 1.4, fp(0.2, 0.5)), 0.05)]
    ops += [("add", Cone(q - AIM * 0.2, q - AIM * 1.0 + up * s * 0.62, rt, fp(0.3, 0.5)), 0.05) for s in (-1, 1)]
    return ops


def gear(g):
    """Pauldron, its strap, the girdle with its fronds, the knife."""
    pts = []
    for q, d in (((1.9, 0, 7.0), (0.1, -1, 0.4)), ((1.2, 0, 6.2), (0, -1, 0)), ((0.2, 0, 5.2), (0, -1, 0)), ((-0.8, 0, 4.2), (-0.2, -1, 0)), ((-1.0, 0, 3.6), (-1, -0.6, 0)),
                 ((-1.0, 0, 3.5), (-1, 0.4, 0)), ((-0.6, 0, 4.0), (-0.3, 1, 0)), ((0.4, 0, 5.2), (0, 1, 0)), ((1.4, 0, 6.4), (0, 1, 0)), ((1.9, 0, 7.0), (0.1, 1, 0.5))):
        p = g.surface_point(T.p(q), T.R @ _n(np.array(d, float)), t_max=3.6)
        if p is not None:
            pts.append(p)
    g.add(_limb(pts, [fp(0.3, 0.42)] * len(pts), 6), k=0.05)
    # scallop pauldron over the left shoulder: ribs fan out from the hinge at the neck
    c = T.p((3.2, 0.0, 7.0))
    n = _n(T.R @ np.array([0.62, -0.25, 0.75]))
    y = _n(T.R @ np.array([0.75, -0.1, -0.65]))
    x = np.cross(y, n)
    M = np.stack([x, y, n], 1)
    S = Local(c + n * 0.35, M)
    rad = np.array([1.95, 1.8, 1.35])
    g.add(S.ell((0, 0, 0), rad), k=0.05)
    h = np.array([0, -1.55, 0.35])
    for a in np.radians(np.linspace(-62, 62, fp(9, 5))):
        q = []
        for t in np.linspace(0.3, 3.35, 8):
            p = np.array([math.sin(a) * t, h[1] + math.cos(a) * t])
            e = 1 - (p[0] / rad[0]) ** 2 - (p[1] / rad[1]) ** 2
            if e > 0.02:
                q.append(S.p((p[0], p[1], rad[2] * math.sqrt(e))))
        if len(q) > 2:
            g.add(_limb(q, [0.14, fp(0.26, 0.4)], 3), k=0.05)
    g.add(S.cone((-0.75, -1.5, 0.75), (0.75, -1.5, 0.75), fp(0.34, 0.5)), k=0.08)
    # girdle: twisted kelp cord
    gc, ga = V(0.22, 0.45, 11.0), _n(np.array([0.0, 0.05, 1.0]))
    for j in (0, 1):
        base = ring(gc, ga, (0, -1, 0), 2.42, n=61)
        pts = []
        for i, p in enumerate(base):
            t = 2 * math.pi * i / 60
            o = _n(p - gc)
            pts.append(p + o * 0.2 * math.cos(9 * t + j * math.pi) + ga * 0.24 * math.sin(9 * t + j * math.pi))
        g.add(_limb(pts, [fp(0.34, 0.42)] * 2, 1), k=0.06)
    for t, ln in ((-0.75, 2.5), (-0.3, 3.4), (0.15, 2.7), (0.6, 3.1), (2.4, 2.8), (3.0, 3.5), (3.6, 2.6)):  # fronds
        o = np.array([math.sin(t), -math.cos(t), 0.0])
        sd = np.array([math.cos(t), math.sin(t), 0.0])
        q = [gc + o * 2.4, gc + o * 2.75 + sd * 0.2 - (0, 0, 0.35 * ln), gc + o * 2.65 - sd * 0.2 - (0, 0, 0.7 * ln), gc + o * 2.75 + sd * 0.25 - (0, 0, ln)]
        g.add(_limb(q, [0.34, fp(0.46, 0.56), 0.5, fp(0.3, 0.5)], 5), k=0.05)
    sc = gc + np.array([0.15, -2.75, -0.1])  # scallop clasp
    g.add(Ellipsoid(sc, (0.8, 0.42, 0.75)), k=0.05)
    for a in (-0.8, -0.27, 0.27, 0.8):
        g.add(Cone(sc + np.array([0, -0.38, -0.45]), sc + np.array([math.sin(a) * 0.75, -0.2, -0.45 + math.cos(a) * 1.05]), 0.12, fp(0.2, 0.28)), k=0.03)
    # bone knife through the girdle at the right hip
    k0, kd = gc + np.array([-1.7, -1.95, 0.3]), _n(np.array([-0.35, -0.25, 1.0]))
    g.add(_limb([k0 - kd * 2.3, k0 - kd * 0.4, k0], [fp(0.3, 0.5), 0.5, 0.42]), k=0.05)
    g.add(_limb([k0, k0 + kd * 1.4], [0.4, 0.36], 1), k=0.04)
    for s in (-1, 1):
        g.add(Sphere(k0 + kd * 1.6 + np.array([s * 0.28, -s * 0.2, 0]), 0.4), k=0.05)


def head(g):
    global HEAD_TOP
    L = Local(HEAD_C, HEAD_R, HS)
    rf = config.r_feature
    body, det, _ = head_ops({"hs": HS, "head": HEAD_C, "Rh": HEAD_R}, hair="none", jaw=1.1, age=0.0, ears=False)
    g.apply_ops(body + det)
    for s in (-1, 1):  # scowl
        g.add(_limb([L.p((s * 0.2, -2.32, 0.36)), L.p((s * 0.75, -2.24, 0.72)), L.p((s * 1.3, -1.72, 0.62))], [rf(0.3), rf(0.3), 0.2]), k=0.08)
        roots = [L.p((s * 1.7, 0.0 + 0.14 * i, 0.75 - 0.42 * i)) for i in range(4)]  # fin ears
        tips = [L.p((s * a, b, c)) for a, b, c in ((2.6, 1.1, 2.3), (3.2, 1.5, 1.05), (3.1, 1.6, -0.2), (2.3, 1.3, -1.2))]
        g.apply_ops(_fin(roots, tips, fp(0.32, 0.5), fp(0.3, 0.5), 0.74))
        # moustache and forked beard
        g.add(_limb([L.p((s * 0.12, -2.45, -1.12)), L.p((s * 0.75, -2.25, -1.35)), L.p((s * 1.05, -1.85, -2.2))], [0.2, 0.3, 0.24]), k=0.06)
        for x0, x1, z1, y1 in ((0.25, 0.4, -4.1, -2.75), (0.7, 0.95, -3.7, -2.4), (1.1, 1.35, -3.1, -1.7)):
            g.add(_limb([L.p((s * x0, -1.95 + 0.4 * x0, -1.85)), L.p((s * (x0 + 0.15), -2.4 + 0.5 * x0, -2.8)), L.p((s * x1, y1, z1))], [0.42, 0.46, fp(0.25, 0.5)]), k=0.1)
    # wet locks: from the crest down behind the ears, streaming back past the shoulders
    n = fp(9, 7)
    for i in range(n):
        u = -1 + 2 * i / (n - 1)
        a = 1.55 * u
        x, y = 1.85 * math.sin(a), 0.35 + 2.0 * math.cos(a)
        q = [L.p((x * 0.3, 0.3 + 0.4 * y, 1.95)), L.p((x * 0.95, 0.15 + 0.85 * y, 1.3)), L.p((x * 1.05, 0.2 + y, -0.3)), L.p((x * 0.95, 0.35 + y, -1.8))]
        e = q[-1]
        for t in (0.35, 0.7, 1.0):
            w = 0.3 * math.sin(5 * t + 1.9 * i)
            q.append(e + np.array([-1.3 * t * t + w, 1.2 * t + 0.3 * t * t * (i % 2), -3.1 * t + 0.35 * (i % 3) * t]))
        g.add(_limb(q, [0.3, 0.5, 0.56, 0.6, 0.56, 0.48, fp(0.3, 0.5)], 5), k=0.08)
    g.add(_limb([L.p((0, 1.5, -0.4)), L.p((0, 2.0, -2.0)), L.p((0, 2.6, -4.0))], [1.3, 1.1, 0.7]), k=0.1)
    # crest from the brow over the crown to the nape
    roots, tips = [], []
    for a, ln in zip(np.radians(np.linspace(-52, 128, fp(9, 7))), np.interp(np.linspace(0, 1, fp(9, 7)), [0, 0.35, 0.7, 1], [1.0, 2.3, 2.2, 1.1])):
        o = np.array([0, math.sin(a), math.cos(a)])
        b = np.array([0, 0.3, 0.2]) + o * np.array([0, 2.2, 2.15]) * 0.93
        roots.append(L.p(b))
        tips.append(L.p(b + _n(o + np.array([0, 0.45, 0.1])) * ln))
    g.apply_ops(_fin(roots, tips, fp(0.36, 0.52), fp(0.33, 0.5), 0.8))
    HEAD_TOP = float(L.p((0, 0.3, 2.35))[2] - H)


def shore(f, rng):
    c = V(-9.3, 0.7, 0.7)
    for j in range(5):  # starfish
        a = 2 * math.pi * j / 5 + 0.5
        d = np.array([math.cos(a), math.sin(a), 0])
        f.add(_limb([c + (0, 0, 0.15), c + d * 0.9, c + d * 1.75 - (0, 0, 0.25)], [0.62, 0.52, 0.36], 3), k=0.12)
    for k, (x, y, r, h) in enumerate((q[:4] for q in ROCKS)):  # barnacles
        for i in range(9):
            a = 2 * math.pi * i / 9 + rng.uniform(-0.2, 0.2)
            d = np.array([math.cos(a), math.sin(a), 0.35])
            p = f.surface_point(V(x, y, rng.uniform(0.7, h * 0.7)), d, t_max=r * 1.4)
            if p is not None and math.hypot(p[0], p[1]) < 10.8:
                d = _n(d)
                f.add(_limb([p - d * 0.2, p + d * 0.35], [0.55, 0.42], 2), k=0.05)
                if not config.FDM:
                    f.sub(Sphere(p + d * 0.75, 0.25), k=0.03)
    b = V(ROCKS[0][0], ROCKS[0][1], 2.3)  # branching coral on the front rock
    for a, ln, tw in ((0.2, 3.6, 0.5), (2.2, 3.0, -0.5), (4.1, 3.3, 0.6)):
        d = _n(np.array([math.cos(a) * 0.45, math.sin(a) * 0.45, 1.0]))
        sd = np.array([-math.sin(a), math.cos(a), 0.2])
        r = fp(0.42, 0.54)
        f.add(_limb([b, b + d * ln * 0.5 + sd * 0.15, b + d * ln], [0.62, 0.5, r]), k=0.15)
        for t, s in ((0.5, 1), (0.72, -1)):
            p = b + d * ln * t
            f.add(_limb([p, p + sd * s * tw * 1.3 + d * 0.5, p + sd * s * tw * 1.7 + d * 1.2], [0.45, r, r * 0.95]), k=0.08)


def build(seed=1691):
    D = META["diam"]
    R, _, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    f = Field((-12.6, -12.6, H - 0.6), (12.6, 12.6, H + 19.0), config.vox(0.142))
    for i, (x, y, r, h, lx, ly) in enumerate(ROCKS):
        f.add(_shard((x, y), H, r, h, (lx, ly), seed + 7 * i, sides=5 + i), k=0.08)
    f.add(sand(R, seed + 90), k=0.12)
    anchor(f)
    tail(f)
    amphora(f)
    moray(f)
    shore(f, rng)
    g = Field((-12.2, -11.8, H + 5.6), (12.2, 8.0, H + 27.5), config.vox(0.105))
    g.apply_ops(body_ops() + arm_ops())
    gear(g)
    g.apply_ops(trident_ops())
    head(g)
    if config.FDM:
        f.d = gaussian_filter(np.clip(f.d, -1.0, 1.0), 0.8) - 0.1
        g.d = gaussian_filter(np.clip(g.d, -1.0, 1.0), 0.5) - 0.05
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 0.4, R_top - 0.2, R - 0.1)).astype(np.float32)
    for q in (f, g):
        q.fill_voids()
        q.d[q.d == 0] = 1e-4
    m = f.to_manifold() + g.to_manifold()
    out = bevel_base(D)
    for q in m.decompose():
        if q.bounding_box()[2] < H - 0.05:
            out = out + q
        elif q.volume() > 0.02:
            print("loose piece", round(q.volume(), 2), [round(float(v), 1) for v in q.bounding_box()])
    return out


def measure_height(m):
    """Top of the skull above the base top (crest and trident excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/merfolk.py",
#  "items": [
#   {"id": "detail:merfolk", "name": "Merfolk", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 23.4, "preview": "dnd-minis/previews/detail/merfolk.jpg", "hp": 11, "armor_class": 11, "challenge": 0.125, "stat_block": "Merfolk (SRD 5.1)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["coast", "desert", "water"],
#     "features": ["crest fin", "fin ears", "fish tail", "fluke", "forked beard", "long hair", "moray eel", "scales"],
#     "gear": ["anchor", "broken amphora", "kelp girdle", "shell pauldron"],
#     "origin": ["britannic", "germanic", "greek", "irish", "norse", "roman", "scottish"],
#     "pose": ["tail wound round a sunken anchor, trident levelled at a moray eel"],
#     "race": ["merfolk"],
#     "role": ["warrior"],
#     "weapons": ["knife", "trident"]}}
#  ]}
# ///

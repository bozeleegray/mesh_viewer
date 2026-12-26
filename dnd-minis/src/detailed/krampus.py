"""Krampus, Medium, 25 mm base: the horned winter demon of Alpine folklore, who walks beside Saint Nicholas on the eve of
6 December and carries the naughty children off.

Detail pass, sculpted from scratch:
- Pose: stalking forward through deep snow on goat legs, hunched under its load, a birch switch raised in its right fist
  and a rusty chain hanging from its left.
- Head: a long snarling goat muzzle with fangs, a wrinkled nose, slanted eyes under a heavy brow, drooping ears, a split
  beard and a long tongue lolling over the chest. Two ridged ibex horns sweep up, back and out.
- Body: bare, muscled chest and belly between shaggy shoulders, back, arms and haunches; the fur is laid in stranded locks
  that follow each limb. Cloven hooves with feathered fetlocks.
- Gear: a broad belt hung with cowbells, a woven basket on two straps, and in it a caught child in a bobble hat, howling
  over the rim with both mittens on it.
- Base: drifted snow with cloven prints behind it, an abandoned sledge, and a child's boot put out for Saint Nicholas with
  a birch twig in it.
In FDM the fingers, twigs, locks, chain and weave are thicker and fewer.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.gray_ooze import _curve
from detailed.rusalka import _limb

META = {"name": "Krampus", "diam": 25.0, "size": "M", "height": 22.1, "color": (118, 88, 70)}
TAGS = {"category": "monster", "race": "krampus", "creature_type": "fiend", "role": "brute",
        "weapons": ["birch switch", "chains"], "gear": ["basket", "chains", "belt", "cowbells", "sledge"], "armor": "none",
        "features": ["horns", "fur", "goat legs", "hooves", "long tongue", "fangs", "claws", "beard", "captive child", "snow"],
        "pose": "stalking through snow, switch raised"}
HEAD_TOP = None
A = np.array
HEAD = Local((0.25, -3.7, 20.2), rot_matrix(-9, 8, 14), 1.0)
BASKET = Local((0.0, 4.7, 12.3), rot_matrix(11, 0, 0), 1.0)
BH = 6.6  # basket height
# joints, by side: -1 = its right
HIP = {-1: A([-1.5, 1.3, 11.6]), 1: A([1.5, 0.7, 11.6])}
KNEE = {-1: A([-3.3, -1.0, 8.0]), 1: A([3.0, -3.3, 8.9])}
HOCK = {-1: A([-3.4, 3.7, 4.7]), 1: A([3.2, 0.2, 4.7])}
FETL = {-1: A([-3.3, 2.7, 1.6]), 1: A([3.3, -1.5, 1.6])}
SHO = {-1: A([-3.1, -0.9, 18.3]), 1: A([3.1, -1.1, 18.1])}
ELB = {-1: A([-7.0, 0.0, 19.3]), 1: A([6.1, 0.5, 15.2])}
WRI = {-1: A([-7.6, -2.0, 23.2]), 1: A([6.5, -3.4, 13.4])}
CHAIN_HAND = A([6.5, -4.9, 12.9])
SWITCH_HAND = A([-7.7, -2.9, 24.6])
SWITCH_AX = _n(A([-0.12, 0.5, 0.86]))


def _seg(a, b, r):
    return Ellipsoid((a + b) / 2, (r, r, float(np.linalg.norm(b - a)) * 0.5), _along(b - a))


def _along(d):
    d = _n(d)
    u = _n(np.cross(d, (0.3, 1.0, 0.2) if abs(d[2]) > 0.5 else (0.0, 0.0, 1.0)))
    return np.stack([u, np.cross(d, u), d], 1)


# ------------------------------------------------------------------ body
def _body(f):
    f.add(Ellipsoid((0, 1.1, 11.9), (2.35, 1.75, 1.6)), k=0.3)
    f.add(Ellipsoid((0, 0.4, 13.9), (2.0, 1.5, 2.0), rot_matrix(14, 0, 0)), k=0.6)
    f.add(Ellipsoid((0, -0.4, 16.6), (2.75, 1.85, 2.5), rot_matrix(28, 0, 0)), k=0.7)
    f.add(Cone((-2.7, -0.6, 18.2), (2.7, -0.7, 18.1), 1.15), k=0.7)
    f.add(_limb([(0, -0.5, 18.2), (0.05, -1.9, 19.3), HEAD.p((0, 0.8, 0.2))], [1.7, 1.45, 1.35], 5), k=0.6)
    for s in (-1, 1):
        # pectorals and abdominals, separated by grooves
        f.add(Ellipsoid((s * 1.2, -2.0, 16.9), (1.35, 0.75, 1.0), rot_matrix(20, s * 14, s * 12)), k=0.18)
        for z, y, w in ((15.2, -1.2, 0.74), (14.2, -0.95, 0.74), (13.2, -0.7, 0.7)):
            f.add(Ellipsoid((s * 0.62, y, z), (w, 0.5, 0.56)), k=0.22)
        # legs
        hp, kn, hk, ft = HIP[s], KNEE[s], HOCK[s], FETL[s]
        f.add(Cone(hp, kn, 1.75, 1.05), k=0.6)
        f.add(_seg(hp + A([s * 0.45, 0.4, 0]), kn + A([0, 0.5, 0.4]), 1.45), k=0.5)
        f.add(Sphere(kn, 1.1), k=0.3)
        f.add(Cone(kn, hk, 0.95, 0.62), k=0.35)
        f.add(_seg(kn + (hk - kn) * 0.02 + A([0, 0.25, -0.35]), kn + (hk - kn) * 0.75, 0.95), k=0.4)
        f.add(Sphere(hk + A([0, 0.15, 0.05]), 0.72), k=0.25)
        f.add(Cone(hk, ft, 0.62, 0.55), k=0.25)
        f.add(Sphere(ft, 0.68), k=0.2)
        # arms
        sh, el, wr = SHO[s], ELB[s], WRI[s]
        f.add(Ellipsoid(sh + _n(el - sh) * 0.35 + A([0, 0, 0.15]), (1.4, 1.35, 1.3)), k=0.5)
        f.add(Cone(sh, el, 0.95, 0.75), k=0.4)
        f.add(_seg(sh + _n(el - sh) * 0.9, el - _n(el - sh) * 0.3, 1.05), k=0.3)
        f.add(Sphere(el, 0.8), k=0.25)
        f.add(Cone(el, wr, 0.78, 0.56), k=0.25)
        f.add(_seg(el, el + (wr - el) * 0.75, 0.95), k=0.3)


def _hooves(f):
    for s in (-1, 1):
        ft = FETL[s]
        fw = _n(A([s * 0.12, -1.0, 0]))
        sd = A([-fw[1], fw[0], 0])
        for q in (-1, 1):
            a = ft + sd * q * 0.3 + fw * 0.15 - A([0, 0, 0.35])
            b = A([ft[0], ft[1], 0.62]) + sd * q * 0.48 + fw * 1.2
            f.add(Cone(a, b, 0.5, 0.6), k=0.03)
            f.add(Cone(A([ft[0], ft[1], 0.6]) + sd * q * 0.42, b, 0.58), k=0.05)
        if not config.FDM:
            for q in (-1, 1):
                f.add(Cone(ft - fw * 0.55 + sd * q * 0.35, ft - fw * 0.85 + sd * q * 0.4 - A([0, 0, 0.4]), 0.32, 0.3), k=0.05)  # dew claw


BONES = [(HIP, KNEE, 0.9), (KNEE, HOCK, 1.0), (HOCK, FETL, 1.0), (SHO, ELB, 0.45), (ELB, WRI, 0.35)]


def _fur(f, rng):
    """Stranded locks on the body surface as it stands, combed along the nearest limb and hanging a little."""
    pick = config.fdm_pick
    m = f.to_manifold().to_mesh()
    V = np.asarray(m.vert_properties)[:, :3].astype(float)
    V = V[rng.permutation(len(V))]
    e = f.h
    N = np.stack([f.sample(V + e * d) - f.sample(V - e * d) for d in np.eye(3)], 1)
    N /= np.linalg.norm(N, axis=1, keepdims=True) + 1e-9
    segs = [(A([0, -1.2, 18.8]), A([0, 1.2, 12.2]), 0.0)] + [(a[s], b[s], w) for a, b, w in BONES for s in (-1, 1)]
    D = np.stack([_seg_dist(V, a, b) for a, b, _w in segs], 1) - A([2.0, 1.4, 1.4, 0.8, 0.8, 0.6, 0.6, 1.0, 1.0, 0.8, 0.8])
    near = np.argmin(D, 1)
    kept, out = np.zeros((0, 3)), []
    gap = pick(0.72, 1.15)
    for p, n, i in zip(V, N, near):
        a, b, w = segs[i]
        t = float(np.clip((p - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1))
        if i == 0:  # bare chest and belly; nothing under the basket or the head
            if (n[1] < 0.15 and abs(p[0]) < 2.55 and p[2] < 18.1) or np.linalg.norm(p - HEAD.c) < 2.3:
                continue
        if abs(p[0]) < 2.45 and p[1] < 0.6 and 12.0 < p[2] < 18.1:
            continue
        if p[1] > 1.6 and abs(p[0]) < 1.9 and p[2] > 12.6:
            continue
        if i >= 9 and t > 0.86 or (i in (5, 6) and t > 0.55 or np.linalg.norm(p - FETL[-1]) < 1.1 or np.linalg.norm(p - FETL[1]) < 1.1):
            continue
        if abs(p[2] - 12.4) < 0.75 and abs(p[0]) < 2.7 and i < 3:  # belt line
            continue
        if len(kept) and np.min(np.sum((kept - p) ** 2, 1)) < gap ** 2:
            continue
        kept = np.vstack([kept, p])
        down = A([0, 0, -1.0])
        d = _n(b - a) * w + down * (1.0 if i == 0 else 0.55) + rng.normal(size=3) * 0.13
        d = _n(d - n * (d @ n))
        L = {0: 1.9, 1: 2.2, 2: 2.2, 3: 1.6, 4: 1.6, 5: 1.0, 6: 1.0}.get(i, 1.6) * rng.uniform(0.8, 1.25)
        if i in (3, 4, 5, 6) and n[1] > 0.3:
            L *= 1.25  # feathering behind the shanks
        out.append((p, n, d, L))
    r = pick(0.31, 0.55)
    for p, n, d, L in out:
        sd = np.cross(n, d)
        c = sd * rng.uniform(-0.25, 0.25)
        P = [p - n * 0.3, p + d * L * 0.35 + n * 0.16, p + d * L * 0.7 + n * 0.2 + c * 0.5, p + d * L + n * rng.uniform(0.05, 0.4) + c]
        for q in ((-1, 0, 1) if not config.FDM else (0,)):
            Q = [v + sd * q * o for v, o in zip(P, (0.22, 0.34, 0.24, 0.04))]
            f.add(_limb(Q, [r, r * 1.08, r, r * 0.95], 4), k=0.04)


def _seg_dist(V, a, b):
    t = np.clip((V - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1)
    return np.linalg.norm(V - a - t[:, None] * (b - a), axis=1)


# ------------------------------------------------------------------ head
def _head(f, rng):
    pick, rf = config.fdm_pick, config.r_feature
    H = HEAD
    f.add(H.ell((0, 0.2, 0.4), (1.75, 1.95, 1.65)), k=0.4)
    f.add(H.cone((0, -0.8, 0.15), (0, -3.5, -0.75), 1.3, 0.82), k=0.4)  # muzzle
    f.add(H.ell((0, -2.3, 0.35), (0.6, 1.5, 0.45), rot_matrix(18, 0, 0)), k=0.3)  # bridge of the nose
    f.add(H.cone((0, -0.4, -1.5), (0, -2.65, -3.0), 0.95, 0.6), k=0.3)  # dropped jaw
    f.add(H.ell((0, -3.85, -0.45), (0.85, 0.5, 0.55)), k=0.12)  # nose pad
    for s in (-1, 1):
        f.add(H.ell((s * 0.55, -3.7, -0.35), (0.4, 0.45, 0.38)), k=0.1)
        if not config.FDM:
            f.sub(H.ell((s * 0.5, -4.2, -0.38), (0.2, 0.3, 0.13), rot_matrix(0, s * 30, 0)), k=0.04)
        f.add(H.ell((s * 1.2, -0.95, -0.35), (0.6, 0.95, 0.55), rot_matrix(20, 0, 0)), k=0.25)  # cheekbone
    f.sub(H.ell((0, -2.75, -1.72), (1.6, 2.0, 0.66), rot_matrix(19, 0, 0)), k=0.1)  # gape
    for s in (-1, 1):
        # curled lip, fangs, tusks
        f.add(_limb([H.p(p) for p in ((0, -3.95, -0.95), (s * 0.7, -3.6, -1.0), (s * 0.98, -2.5, -0.72), (s * 1.18, -1.2, -0.95))], [pick(q, 0.5) for q in (0.27, 0.3, 0.3, 0.27)], 6), k=0.1)
        for y, x, L in pick(((-3.3, 0.72, 1.15), (-2.6, 0.92, 0.65), (-1.95, 1.0, 0.5)), ((-3.3, 0.66, 0.9),)):
            z = -1.0 + 0.2 * (y + 3.4)
            f.add(H.cone((s * x, y, z), (s * x * 0.97, y - 0.08, z - L), rf(0.3), pick(0.3, 0.52)), k=0.03)
        f.add(H.cone((s * 0.5, -2.65, -2.75), (s * 0.82, -3.05, -1.75), rf(0.31), pick(0.3, 0.52)), k=0.04)
        # wrinkles across the muzzle
        if not config.FDM:
            for j in range(3):
                y = -1.9 - 0.45 * j
                f.add(_limb([H.p(p) for p in ((s * 0.15, y - 0.1, 0.62 - 0.16 * j), (s * 0.6, y + 0.1, 0.42 - 0.17 * j), (s * 0.95, y + 0.35, -0.1 - 0.14 * j))], [0.17, 0.2, 0.15], 5), k=0.1)
        # slanted eye under the brow
        e = A([s * 0.92, -1.38, 0.72])
        f.sub(H.sphere(e, 0.66), k=0.1)
        f.add(H.sphere(e + A([-s * 0.02, 0.06, 0]), 0.52), k=0.02)
        if not config.FDM:
            f.sub(H.ell(e + A([s * 0.16, -0.44, -0.02]), (0.24, 0.2, 0.11)), k=0.02)  # goat's slit pupil
        f.add(_limb([H.p(p) for p in ((s * 0.12, -2.0, 0.82), (s * 0.75, -1.85, 1.4), (s * 1.45, -1.15, 1.8), (s * 1.75, -0.4, 1.7))], [pick(q, 0.52) for q in (0.32, 0.4, 0.38, 0.28)], 6), k=0.12)
        f.add(_limb([H.p(p) for p in ((s * 0.5, -1.95, 0.35), (s * 1.0, -1.72, 0.2), (s * 1.5, -1.05, 0.5))], [pick(0.17, 0.28)] * 3, 5), k=0.08)
        # drooping ear, cupped
        r = rot_matrix(12, s * 118, s * 12)
        c = A([s * 1.6, 0.1, 0.4])
        f.add(H.ell(c + r @ A([0, 0, 1.45]), (0.8, pick(0.42, 0.62), 1.65), r), k=0.15)
        f.sub(H.ell(c + r @ A([0, -0.62, 1.5]), (0.42, pick(0.38, 0.2), 1.15), r), k=0.08)
    # tongue over the lower jaw, hanging clear of the chest and curling at the tip
    T = _curve([H.p(p) for p in ((0, -1.2, -1.9), (0, -2.5, -2.3), (0.1, -3.35, -2.8), (0.25, -3.4, -3.9), (0.5, -3.0, -4.9), (0.8, -3.2, -5.7), (1.05, -3.75, -6.0))], 7)
    n = len(T)
    W = np.interp(np.linspace(0, 1, n), [0, 0.4, 0.8, 1], [0.6, 0.72, 0.62, 0.36])
    for i in range(n - 1):
        t = _n(T[i + 1] - T[i])
        x = _n(H.R[:, 0] - t * (t @ H.R[:, 0]))
        f.add(Ellipsoid((T[i] + T[i + 1]) / 2, (max(W[i], pick(0, 0.56)), pick(0.36, 0.55), 0.5), np.stack([x, np.cross(t, x), t], 1)), k=0.08)
    # split beard and a mane between and behind the horns
    r = pick(0.31, 0.55)
    for s in (-1, 1):
        for x, y, L in ((0.3, -2.3, 2.6), (0.6, -1.7, 2.3), (0.95, -1.0, 1.9), (1.2, -0.3, 1.8)):
            q = A([s * x, y, -2.75 + 0.6 * abs(y + 2.3)])
            for j in range(config.fdm_pick(3, 1)):
                o = rng.normal(size=3) * 0.22
                f.add(_limb([H.p(q + A([0, 0, 0.4])), H.p(q + o + A([s * 0.15, 0.05, -L * 0.4])), H.p(q + o * 0.6 + A([s * 0.35, 0.3, -L * 0.75])), H.p(q + o * 0.2 + A([s * 0.3, 0.1, -L]))], [r * 1.1, r * 1.1, r, r * 0.95], 5), k=0.05)
    for x in np.linspace(-1.5, 1.5, config.fdm_pick(8, 4)):
        for y0, z0, L in ((-0.9, 1.75, 2.4), (0.6, 1.75, 2.6), (1.5, 0.9, 2.6), (1.8, 0.0, 2.6)):
            z = z0 - 0.28 * x * x
            q = A([x, y0, z])
            d = A([x * 0.25, 1.0, 0.15 - 0.3 * max(0, y0)]) + rng.normal(size=3) * 0.12
            f.add(_limb([H.p(q - A([0, 0.3, 0.3])), H.p(q + d * L * 0.35 + A([0, 0, 0.15])), H.p(q + d * L * 0.7 - A([0, 0, 0.2])), H.p(q + d * L - A([0, 0, 0.8]))], [r, r * 1.15, r * 1.05, r * 0.95], 5), k=0.05)
    # ibex horns: knotted ridges on the front, smooth tip
    for s in (-1, 1):
        C = _curve([H.p(p) for p in ((s * 0.8, -0.6, 1.2), (s * 1.35, -0.6, 3.0), (s * 2.3, 0.2, 5.0), (s * 3.0, 2.0, 6.3), (s * 3.6, 4.2, 6.1), (s * 4.1, 5.6, 4.7), (s * 4.6, 5.9, 3.3))], 16)
        L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(C, axis=0), axis=1))]
        u = L / L[-1]
        rr = np.maximum(1.05 * (1 - u) ** 0.62, pick(0.31, 0.55))
        saw = (L / pick(0.78, 1.1)) % 1.0
        rr = rr * (1 + pick(0.17, 0.12) * (saw - 0.4) * np.clip((0.86 - u) / 0.15, 0, 1))
        for i in range(len(C) - 1):
            f.add(Cone(C[i], C[i + 1], rr[i], rr[i + 1]))
        f.add(H.ell((s * 0.85, -0.5, 1.45), (1.15, 1.1, 0.5), rot_matrix(0, s * 15, 0)), k=0.12)  # burr


# ------------------------------------------------------------------ hands, switch, chain
def _grip(f, c, ax, palm, wr, rh, turn=1):
    """Clawed fist closed round a shaft of radius rh through c; `palm` points from the shaft to the palm."""
    pick = config.fdm_pick
    r = pick(0.33, 0.52)
    palm = _n(palm - ax * (palm @ ax))
    b = np.cross(ax, palm) * turn
    pm = c + palm * (rh + 0.45)
    f.add(Ellipsoid(pm, (0.55, 0.75, 1.15), np.stack([palm, np.cross(ax, palm), ax], 1)), k=0.15)
    f.add(Cone(wr, pm, 0.58, 0.6), k=0.25)

    def pt(o, a, x=0.0):
        a = math.radians(a)
        return c + ax * o + (palm * math.cos(a) + b * math.sin(a)) * (rh + r * 0.85 + x)
    for o, k in pick(((-0.95, -22), (-0.33, -4), (0.31, 8), (0.93, 0)), ((-0.95, -15), (0.0, 0), (0.95, 0))):
        P = [pt(o * 0.85, 15, 0.3), pt(o, 72 + k, 0.42), pt(o * 0.97, 150 + k, 0.3), pt(o * 0.9, 215 + k, 0.05)]
        for i in range(3):  # straight phalanges between swollen joints
            f.add(Cone(P[i], P[i + 1], r * (1.08 - 0.06 * i), r * (1.0 - 0.05 * i)), k=0.04)
            f.add(Sphere(P[i + 1], r * (1.25 - 0.09 * i)), k=0.08)
        f.add(_limb([P[3], pt(o * 0.9 - 0.1, 240 + k, 0.4), pt(o * 0.9 - 0.3, 256 + k, 0.95)], [r * 0.95, pick(0.31, 0.52), pick(0.3, 0.52)], 4), k=0.03)
    f.add(_limb([pt(0.6, -20, 0.1), pt(1.25, -70, 0.1), pt(1.35, -130, 0.05)], [r * 1.15, r * 1.1, r], 6), k=0.06)
    f.add(_limb([pt(1.35, -130, 0.05), pt(1.45, -165, 0.3)], [r * 0.9, pick(0.3, 0.52)], 4), k=0.03)


def _switch(f, rng):
    """Bundle of birch twigs, bound above and below the fist, fanning and forking to the top."""
    pick = config.fdm_pick
    c, ax = SWITCH_HAND, SWITCH_AX
    R = _along(ax)
    r = pick(0.31, 0.53)
    n = pick(9, 5)
    f.add(Cone(c - ax * 1.9, c + ax * 2.4, 0.4, 0.45), k=0.05)
    for i in range(n):
        a = 2 * math.pi * i / n
        o = R[:, 0] * math.cos(a) + R[:, 1] * math.sin(a)
        L = rng.uniform(6.6, 8.6)
        g = pick(0.34, 0.34)
        sp = rng.uniform(0.17, 0.27) if i % 3 else 0.06
        P = [c - ax * rng.uniform(2.0, 2.5) + o * g * 1.3, c + o * g, c + ax * 2.0 + o * g, c + ax * (2.0 + (L - 2) * 0.5) + o * (g + L * sp * 0.45), c + ax * L + o * (g + L * sp) + rng.normal(size=3) * 0.25]
        f.add(_limb(P, [r, r, r, r, r * 0.97], 6), k=0.04)
        for t in pick((0.45, 0.72), ()):  # side twigs
            q = P[2] + (P[4] - P[2]) * t + (P[3] - (P[2] + P[4]) / 2) * 4 * t * (1 - t)
            d = _n(ax + o * 0.35 + rng.normal(size=3) * 0.5)
            f.add(Cone(q, q + d * rng.uniform(1.1, 1.8), 0.3), k=0.05)
    for z in (1.75, 2.15, -1.55):
        f.add(Torus(c + ax * z, ax, pick(0.72, 0.75), pick(0.25, 0.4)), k=0.05)


def _link(f, c, d, side, half, w, r):
    """Oval chain link: axis d, straight part 2 * half long, `side` is across the opening, wire radius r."""
    d, side = _n(d), _n(side - d * (side @ d))
    nn = np.cross(d, side)

    def fn(X, Y, Z):
        p = [X - c[0], Y - c[1], Z - c[2]]
        x, y, z = (p[0] * v[0] + p[1] * v[1] + p[2] * v[2] for v in (d, side, nn))
        q = np.sqrt(np.maximum(np.abs(x) - half, 0) ** 2 + y * y) - w
        return np.sqrt(q * q + z * z) - r
    e = half + w + r
    f.add(Func(fn, c - e, c + e), k=0.03)


def _chain(f, P, rng):
    r = config.fdm_pick(0.31, 0.5)
    half, w = config.fdm_pick(0.42, 0.55), config.fdm_pick(0.52, 0.72)
    pitch = 2 * half + 2 * w - r * 0.75
    C = _curve(P, 14)
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(C, axis=0), axis=1))]
    at = lambda v: A([np.interp(v, L, C[:, i]) for i in range(3)])  # noqa: E731
    for i, v in enumerate(np.arange(pitch / 2, L[-1], pitch)):
        c, d = at(v), at(v + 0.2) - at(v - 0.2)
        u = _along(d)
        a = math.radians(90 * (i % 2) + 40 + rng.uniform(-10, 10))
        _link(f, c, d, u[:, 0] * math.cos(a) + u[:, 1] * math.sin(a), half, w, r)


# ------------------------------------------------------------------ belt, basket, child
def _belt(f):
    pick = config.fdm_pick
    c = A([0, 0.75, 12.45])
    R = A([2.62, 2.05])
    ring = lambda a, x=0.0, z=0.0: c + A([(R[0] + x) * math.sin(a), -(R[1] + x) * math.cos(a), z - 0.15 * math.cos(a)])  # noqa: E731
    for a in np.linspace(0, 2 * math.pi, 40, endpoint=False):
        b = Box(ring(a), (0.36, pick(0.3, 0.45), 0.62), 0.1, rot_matrix(0, 0, math.degrees(math.atan2(R[1] * math.sin(a), R[0] * math.cos(a)))))
        f.add(b, k=0.05)
    f.add(Box(ring(0, 0.25), (0.8, 0.3, 0.8), 0.15), k=0.03)  # buckle
    f.sub(Box(ring(0, 0.62), (0.45, 0.22, 0.45), 0.08), k=0.03)
    for a, s, dz in ((0.0, 1.15, 0.0), (0.8, 1.0, 0.05), (-0.8, 1.0, 0.0), (1.55, 0.9, 0.1), (-1.55, 0.9, 0.1)):  # cowbells
        q = ring(a, 0.55 if a == 0 else 1.15, -0.55)
        f.add(Cone(ring(a, 0.0), q, pick(0.32, 0.5)), k=0.05)  # its strap
        lean = rot_matrix(-6, 0, math.degrees(a))
        B = Local(q, lean, s)
        f.add(Torus(B.p((0, 0, 0.05)), B.R @ A([1.0, 0, 0]), 0.36, pick(0.25, 0.4)), k=0.04)

        def bell(X, Y, Z, B=B, s=s):
            p = [((X - B.c[0]) * B.R[0, i] + (Y - B.c[1]) * B.R[1, i] + (Z - B.c[2]) * B.R[2, i]) / s for i in range(3)]
            g = np.clip((-0.3 - p[2]) / 1.7, 0, 1)
            w, d = 0.55 + 0.42 * g, 0.42 + 0.33 * g
            e = (((np.abs(p[0]) / w) ** 3 + (np.abs(p[1]) / d) ** 3) ** (1 / 3) - 1) * d
            rim = 0.1 * np.exp(-((p[2] + 1.85) / 0.16) ** 2)
            return smax(e - rim, np.abs(p[2] + 1.15) - 0.88, 0.12) * s * 0.85
        f.add(Func(bell, B.c - 2.4 * s, B.c + 2.4 * s), k=0.03)
        if not config.FDM:
            f.add(B.sphere((0, 0, -2.1), 0.34), k=0.04)  # clapper


def _basket(f):
    pick = config.fdm_pick
    B = BASKET
    n = 8  # waves of the weave round the basket
    row = pick(0.62, 1.05)

    def rad(z):
        return 2.05 + 0.75 * np.clip(z / BH, 0, 1) ** 0.8

    def fn(X, Y, Z):
        p = [(X - B.c[0]) * B.R[0, i] + (Y - B.c[1]) * B.R[1, i] + (Z - B.c[2]) * B.R[2, i] for i in range(3)]
        X1, Y1, Z1 = np.broadcast_arrays(*p)
        r, a = np.sqrt(X1 ** 2 + Y1 ** 2), np.arctan2(X1, Y1)
        j = np.floor(Z1 / row)
        v = (Z1 / row - j - 0.5) * 2
        sg = np.where(j % 2 == 0, 1.0, -1.0)
        weave = pick(0.17, 0.3) * np.sqrt(np.maximum(1 - v * v, 0)) * (0.75 + 0.75 * sg * np.cos(a * n))
        out = r - (rad(Z1) + weave - 0.12)
        cup = np.maximum(r - (rad(Z1) - pick(0.75, 1.15)), (BH - 1.3) - Z1)
        return np.maximum(smax(out, np.abs(Z1 - BH / 2) - BH / 2, 0.1), -cup) * 0.75
    e = 4.6
    ctr = B.p((0, 0, BH / 2))
    f.add(Func(fn, ctr - e, ctr + e), k=0.05)
    # plaited rim
    th = np.linspace(0, 2 * math.pi, 90)
    for ph in (0, math.pi):
        P = [B.p(((rad(BH) - 0.12 + 0.2 * math.cos(11 * t + ph)) * math.sin(t), (rad(BH) - 0.12 + 0.2 * math.cos(11 * t + ph)) * math.cos(t), BH + 0.2 * math.sin(11 * t + ph))) for t in th]
        for a, b in zip(P[:-1], P[1:]):
            f.add(Cone(a, b, pick(0.33, 0.46)), k=0.03)
    # shoulder straps
    for s in (-1, 1):
        P = [B.p((s * 1.5, -1.6, 5.6)), A([s * 1.9, 0.4, 19.75]), A([s * 1.95, -1.6, 19.35]), A([s * 2.15, -2.65, 17.7]), A([s * 2.45, -1.95, 15.6]), A([s * 2.35, 0.2, 14.0]), B.p((s * 1.7, -0.9, 1.4))]
        C = _curve(P, 24)
        for a, b in zip(C[:-1], C[1:]):
            q = (a + b) / 2
            o = q - A([0, 0.0, 16.2])
            t = _n(b - a)
            o = _n(o - t * (o @ t))
            f.add(Box(q, (0.52, pick(0.3, 0.5), float(np.linalg.norm(b - a)) * 0.5 + 0.16), 0.12, np.stack([np.cross(o, t), o, t], 1)), k=0.05)


def _child(f):
    """Caught child: head in a bobble hat over the rim, howling, both mittens on it, a scarf below."""
    pick = config.fdm_pick
    top = BASKET.p((0.35, 0.55, BH))
    H = Local(top + A([0, 0, 1.55]), rot_matrix(0, 0, 138) @ rot_matrix(-6, 9, 0), 1.0)
    f.add(Cone(top - A([0, 0, 1.8]), top + A([0, 0, 0.4]), 1.35, 0.95), k=0.2)
    f.add(Torus(H.p((0, 0.05, -1.25)), H.R @ A([0, 0.1, 1.0]), 0.85, pick(0.38, 0.5)), k=0.05)  # scarf
    f.add(H.ell((0, 0, 0), (1.42, 1.38, 1.4)), k=0.1)
    f.add(H.ell((0, -0.75, -0.45), (1.05, 0.75, 0.8)), k=0.2)  # cheeks and chin
    f.sub(H.ell((0, -1.5, -0.6), (0.46, 0.5, 0.4)), k=0.06)  # open mouth
    f.add(H.sphere((0, -1.5, 0.02), 0.27), k=0.06)  # nose
    for s in (-1, 1):
        f.sub(H.ell((s * 0.52, -1.3, 0.28), (0.34, 0.3, 0.27)), k=0.06)
        if not config.FDM:
            f.add(H.sphere((s * 0.52, -1.16, 0.26), 0.24), k=0.02)
            f.add(_limb([H.p((s * 0.2, -1.42, 0.68)), H.p((s * 0.55, -1.36, 0.58)), H.p((s * 0.9, -1.1, 0.4))], [0.15] * 3, 4), k=0.05)  # brow, raised in the middle
    # knitted hat: ribbed cuff, slouching crown, bobble
    f.add(H.ell((0, 0.2, 1.2), (1.45, 1.42, 1.1), rot_matrix(-10, 0, 0)), k=0.03)
    for i in range(pick(15, 11)):
        a = 2 * math.pi * i / pick(15, 11)
        q = A([1.42 * math.sin(a), 0.12 - 1.4 * math.cos(a), 1.12 + 0.16 * math.cos(a)])
        f.add(H.cone(q - A([0, 0, 0.27]), q + A([0, 0, 0.27]), pick(0.31, 0.44)), k=0.05)
    f.add(H.cone((0, 0.5, 1.9), (0.3, 1.0, 2.7), 0.85, 0.5), k=0.3)
    f.add(H.sphere((0.4, 1.2, 3.05), 0.68), k=0.05)
    # mittens on the rim
    for a in (8, 92):
        t = math.radians(a)
        o = A([math.sin(t), math.cos(t), 0])
        P = lambda r, z: BASKET.p(tuple(o[:2] * r) + (BH + z,))  # noqa: E731
        f.add(Cone(P(1.5, -0.8), P(2.35, 0.5), 0.55, 0.5), k=0.1)
        f.add(Torus(P(2.2, 0.45), BASKET.R @ (o + A([0, 0, 0.6])), 0.45, pick(0.2, 0.3)), k=0.05)
        f.add(_limb([P(2.4, 0.5), P(2.95, 0.4), P(3.2, -0.35)], [0.55, 0.58, 0.52], 5), k=0.06)
        sd = BASKET.R @ A([o[1], -o[0], 0]) * (1 if a < 50 else -1)
        f.add(Cone(P(2.6, 0.4), P(2.9, 0.25) + sd * 0.7, 0.35, pick(0.33, 0.5)), k=0.06)  # thumb


# ------------------------------------------------------------------ snow, sledge, boot
PRINTS = ((3.4, 6.6), (-3.6, 8.7), (6.6, 2.0))


def _snow(seed, RT):
    n1, n2, n3 = Noise2(5.2, seed), Noise2(1.9, seed + 1), Noise2(0.45, seed + 2)
    drifts = ((-7.2, 5.2, 3.2, 2.4, 1.0), (7.6, 5.0, 2.4, 2.8, 0.8), (-0.5, -5.4, 3.5, 1.6, 0.35), (0.6, 7.8, 2.6, 1.6, 0.5))
    holes = []
    for s in (-1, 1):
        holes.append((FETL[s][0] + s * 0.05, FETL[s][1] - 0.6, 1.45))
    P = [(x + q * 0.42, y) for x, y in PRINTS for q in (-1, 1)]

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[:, :, 0], Y[:, :, 0]
        r = np.sqrt(x * x + y * y)
        t = 0.42 + 0.24 * n1(x, y) + 0.13 * n2(x, y) + 0.035 * n3(x, y)
        for cx, cy, a, b, z in drifts:
            t = t + z * np.exp(-((x - cx) / a) ** 2 - ((y - cy) / b) ** 2)
        for cx, cy, w in holes:  # snow pushed up round the planted hooves
            q = np.sqrt((x - cx) ** 2 + ((y - cy) * 0.8) ** 2)
            t = t - 0.45 * np.exp(-(q / w) ** 4) + 0.3 * np.exp(-((q - w - 0.45) / 0.35) ** 2)
        for cx, cy in P:
            q = np.sqrt(((x - cx) / 0.36) ** 2 + ((y - cy) / 0.85) ** 2)
            t = t - 0.5 / (1 + np.exp((q - 1) * 7)) + 0.12 * np.exp(-((q - 1.6) / 0.35) ** 2)
        t = t * np.clip((RT - r) / 1.3, 0, 1) ** 0.5
        return np.maximum(np.maximum(Z - t[:, :, None], -0.6 - Z), np.sqrt(X * X + Y * Y) - RT) * 0.8
    return Func(fn, (-RT, -RT, -0.7), (RT, RT, 2.6))


def _sledge(f):
    pick = config.fdm_pick
    S = Local((-5.9, -5.7, 0.45), rot_matrix(0, -4, -38) @ rot_matrix(-5, 0, 0), 1.0)
    rr = pick(0.34, 0.52)
    for s in (-1, 1):
        x = s * 1.15
        f.add(_limb([S.p(p) for p in ((x, 2.9, 0.1), (x, 0.0, 0.05), (x, -2.0, 0.15), (x, -2.95, 0.8), (x, -2.85, 1.7), (x, -2.2, 1.85))], [rr] * 6, 7), k=0.04)
        for y in (-1.3, 1.7):
            f.add(S.cone((x, y, 0.1), (x * 0.9, y, 1.3), pick(0.33, 0.52)), k=0.06)
    for y in (-1.3, 1.7):
        f.add(S.box((0, y, 1.15), (1.35, 0.33, pick(0.32, 0.5)), 0.08), k=0.04)
    for x, a, b in ((-0.95, -1.95, 2.5), (0.0, -2.1, 2.7), (0.95, -1.9, 2.3)):  # slats
        f.add(S.box((x, (a + b) / 2, 1.6), (0.38, (b - a) / 2, pick(0.31, 0.5)), 0.08), k=0.02)
        if not config.FDM:
            for y in (-1.3, 1.7):
                f.add(S.sphere((x, y, 1.9), 0.17), k=0.02)
    f.add(S.cone((-1.15, -2.25, 1.85), (1.15, -2.25, 1.85), rr), k=0.05)
    f.add(S.ell((0.1, 0.9, 1.85), (1.25, 1.35, 0.5)), k=0.25)  # snow settled on the seat


def _boot(f):
    pick = config.fdm_pick
    B = Local((1.3, -8.3, 0.4), rot_matrix(0, 5, 52), 1.15)
    f.add(B.cone((0, 0.6, 0.7), (0, 0.75, 1.9), 0.8, 0.92), k=0.1)
    f.add(B.ell((0, -0.75, 0.42), (0.8, 1.15, 0.72)), k=0.3)
    f.add(B.box((0, -0.25, 0.0), (0.8, 1.6, 0.24), 0.18), k=0.03)  # sole
    f.add(B.box((0, 0.95, -0.15), (0.72, 0.5, 0.3), 0.12), k=0.03)  # heel
    f.add(Torus(B.p((0, 0.75, 2.05)), B.R @ A([0, 0.08, 1.0]), 0.82, pick(0.36, 0.44)), k=0.05)  # turned-down cuff
    f.sub(B.sphere((0, 0.75, 2.6), 0.62), k=0.05)
    for x, y, L in pick(((-0.3, 0.5, 2.1), (0.35, 0.7, 2.6), (0.0, 1.15, 1.8)), ((0.0, 0.75, 2.0),)):  # birch twigs in place of a present
        f.add(B.cone((x * 0.5, 0.75, 1.4), (x * 2.2, 0.75 + (y - 0.75) * 2.4, 1.6 + L), pick(0.31, 0.5)), k=0.04)


def build(seed=1206):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.085, 0.09))
    hb = config.vox(0.1)
    rng = np.random.default_rng(seed)
    RT = R_top - 0.2

    def clip(f):
        X, Y, Z = f.grid()
        f.d = np.maximum(f.d, np.maximum(np.sqrt(X * X + Y * Y) - RT, -0.6 - Z)).astype(np.float32)
        return f

    f = Field((-11.6, -11.6, -0.7), (11.6, 11.6, 35.5), h)
    _body(f)
    if not config.FDM:  # veins and coarse skin on the bare parts
        b = np.abs(f.d) < 0.3
        g = [np.broadcast_to(q, f.d.shape)[b] for q in f.grid()]
        f.d[b] += (0.04 * Noise3(0.45, seed + 7)(*g)).astype(np.float32)
    _hooves(f)
    _fur(f, rng)
    _basket(f)
    _belt(f)
    _child(f)
    _head(f, rng)
    _grip(f, SWITCH_HAND, SWITCH_AX, WRI[-1] - SWITCH_HAND + A([-0.4, 0.8, 0]), WRI[-1], 0.6, turn=-1)
    _switch(f, rng)
    ax = _n(A([0.05, 0.12, 1.0]))
    _grip(f, CHAIN_HAND, ax, WRI[1] - CHAIN_HAND, WRI[1], 0.5)
    c = CHAIN_HAND
    f.add(Cone(c - ax * 0.9, c + ax * 0.9, 0.55), k=0.05)  # the chain, bunched in the fist
    _chain(f, [c - ax * 0.9, (6.7, -5.2, 7.5), (6.75, -5.3, 2.6), (6.3, -5.9, 0.9), (5.2, -7.6, 0.75), (3.9, -8.2, 0.75)], rng)
    _chain(f, [c + ax * 0.9, c + A([0.45, -0.3, 1.55]), c + A([1.15, -0.55, 1.6]), c + A([1.6, -0.7, 0.4]), c + A([1.6, -0.7, -1.2]), c + A([1.6, -0.7, -2.6])], rng)
    g = Field((-R_top, -R_top, -0.7), (R_top, R_top, 7.0), hb)
    g.add(_snow(seed, RT))
    _sledge(g)
    _boot(g)
    global HEAD_TOP
    HEAD_TOP = float(HEAD.p((0, 0.2, 2.05))[2])
    f.fill_voids()
    slim = lambda m: m.simplify(0.01) if config.QUALITY == "print" else m  # noqa: E731
    m = slim(clip(f).to_manifold()) + slim(clip(g).to_manifold())
    m = bevel_base(D) + m.translate((0, 0, H))
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", sorted(((round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in parts), key=lambda q: q[0])[:-1])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the skull above the base top (horns excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/krampus.py",
#  "items": [
#   {"id": "detail:krampus", "name": "Krampus", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.1, "preview": "dnd-minis/previews/detail/krampus.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["arctic", "mountain", "urban"],
#     "features": ["beard", "captive child", "claws", "fangs", "fur", "goat legs", "hooves", "horns", "long tongue", "snow"],
#     "gear": ["basket", "belt", "chains", "cowbells", "sledge"],
#     "origin": ["germanic"],
#     "pose": ["stalking through snow, switch raised"],
#     "race": ["krampus"],
#     "region": ["alpine"],
#     "role": ["brute"],
#     "weapons": ["birch switch", "chains"]}}
#  ]}
# ///

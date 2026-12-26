"""Headless Horseman, Large, 50 mm base: the Hessian of Sleepy Hollow at the bridge, his black horse rearing where he may not cross,
the burning pumpkin drawn back to be thrown at whoever is on the other side.

Detail pass, sculpted from scratch (the Horse kit and the human kit are no longer used for the bodies):
- Horse: a gaunt stallion up on its hind legs, one foreleg folded, the other striking out. Trunk and neck are lofted skins
  (`kelpie.Loft`) in a frame of their own (`HS`) that is tipped back as a whole; the neighing head is the Hippocampus's
  (`hippocampus.head_ops`), turned aside so that the rider shows. Mane and tail are blown back in locks; the tail reaches the
  road and carries the figure as a third leg.
- Tack: shabrack, saddle, girth, breast strap, bridle, stirrups, and the reins let go over the neck.
- Rider: a cavalry coat with frogging, belt, cuffs and skirts flying over the croup, tall boots with spurs, a torn cape, and a
  high collar standing open round the stump of the neck. A flaming jack-o'-lantern in the right hand, a sabre swept out in the left.
- Base: the end of the churchyard road and the plank bridge over the brook, one rail smashed. On the planks lie Ichabod Crane's
  hat and the pumpkin of the last throw. Behind: a headstone with a winged skull and pumpkins on the vine.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, heightfield
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Local, Noise2, Sphere, frame, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.hippocampus import _step, head_ops
from detailed.human import fist_ops
from detailed.kelpie import Loft
from detailed.rusalka import _limb
from detailed.yokai_kit import A, axes, cloth, finish, lay, new_field, on

META = {"name": "Headless Horseman", "diam": 50.0, "size": "L", "height": 43.9, "color": (92, 88, 96)}
TAGS = {"category": "monster", "race": "headless horseman", "creature_type": "undead", "role": "rider",
        "weapons": ["sabre", "jack-o'-lantern"], "gear": ["horse", "saddle", "cape", "coat"], "armor": "none",
        "features": ["headless", "mounted", "jack-o'-lantern", "plank bridge", "headstone"],
        "pose": "horse rearing at the bridge, burning pumpkin drawn back to throw, sabre swept out"}
HEAD_TOP = None

GR = 1.5     # road
WATER = 0.35
DECK = 2.0   # top of the planks
PITCH = -40.0
_R = rot_matrix(PITCH, 0, 0)
HS = Local(A(0, 9.6, 18.2) - 1.06 * _R @ A(0, 8.0, 17.0), _R, 1.06)  # horse space: a standing horse, tipped back about its hips

LEGS = {("hind", 1): [HS.p((3.0, 6.4, 14.4)), A(3.3, 11.0, 9.6), A(3.2, 8.4, 4.2), A(3.2, 7.4, GR + 0.1)],
        ("hind", -1): [HS.p((-3.0, 6.4, 14.4)), A(-3.4, 8.2, 9.4), A(-3.3, 5.0, 4.4), A(-3.3, 3.8, GR + 0.1)],
        ("fore", 1): [HS.p((2.8, -5.4, 14.8)), A(3.2, -10.6, 26.4), A(3.2, -11.8, 21.0), A(3.2, -10.2, 18.9)],
        ("fore", -1): [HS.p((-2.8, -5.4, 14.8)), A(-3.0, -9.9, 21.6), A(-3.0, -14.6, 18.6), A(-3.0, -16.9, 17.3)]}

# rider
PELV, WAIST, CHEST, NECK = A(-0.1, 7.6, 29.4), A(-0.3, 7.2, 33.0), A(-0.8, 6.0, 37.0), A(-1.1, 5.0, 40.6)
SH_R, EL_R, WR_R = A(-4.7, 7.2, 39.4), A(-9.4, 9.2, 42.2), A(-9.5, 5.6, 46.6)
SH_L, EL_L, WR_L = A(2.8, 4.4, 38.6), A(7.4, 5.4, 35.0), A(11.0, 1.6, 34.4)
PUMP = Local(A(-9.4, 3.4, 51.3), rot_matrix(6, 8, 10), 1.0)


# ------------------------------------------------------------------ horse
def _body(f):
    H, up = HS, _R @ A(0, 0, 1.0)
    row = lambda c, a, b, d=(0, 0, 1.0): (H.p(c), a * H.s, b * H.s, _R @ A(d))  # noqa: E731
    trunk = Loft([row((0, 12.8, 18.6), 2.3, 3.8), row((0, 11.8, 18.7), 3.0, 4.4), row((0, 9.4, 18.6), 4.0, 5.0), row((0, 5.4, 18.8), 3.4, 4.0),
                  row((0, 1.2, 17.9), 3.9, 4.8), row((0, -2.6, 17.7), 4.0, 5.6), row((0, -5.6, 18.0), 3.5, 5.6), row((0, -8.2, 18.0), 2.6, 4.4),
                  row((0, -9.8, 17.8), 1.4, 2.6)])
    w = lambda p, a, b, d: (A(p), a, b, A(d))  # noqa: E731
    base = H.p((0, -4.0, 18.6))
    neck = Loft([w(base, 2.6, 5.0, up), w(A(0.2, -4.4, 30.4), 2.4, 4.7, (0, 0.8, 0.6)), w(A(0.9, -6.6, 34.6), 2.0, 3.8, (0, 1, 0.3)),
                 w(A(1.9, -8.6, 38.4), 1.65, 2.9, (0, 1, 0.5)), w(A(3.0, -10.6, 41.0), 1.5, 2.3, (0, 0.8, 1)), w(A(4.0, -12.2, 41.6), 1.3, 1.7, (0, 0.3, 1))])
    E = lambda c, r, *rot: H.ell(c, r, rot_matrix(*rot))  # noqa: E731
    P = lambda *q: [H.p(v) for v in q]  # noqa: E731
    ops = [("add", trunk, 0.0), ("add", E((0, -4.0, 22.4), (1.3, 3.6, 1.6), 8, 0, 0), 1.2), ("add", neck, 1.6)]
    for x in (-1, 1):
        ops += [("add", E((x * 2.7, -4.6, 18.8), (1.25, 2.1, 4.6), 24, 0, 0), 0.7), ("add", E((x * 3.0, -4.2, 15.6), (1.45, 2.4, 2.2), 20, 0, 0), 0.6),
                ("add", E((x * 2.4, -7.6, 15.8), (1.5, 1.9, 2.6), -20, 0, 0), 0.6), ("add", E((x * 1.25, -9.7, 16.2), (1.25, 1.3, 2.5), -8, 0, x * 10), 0.35),
                ("add", _limb([neck.at(t, x * (math.pi - w), -0.35) for t, w in ((0.92, 0.75), (0.72, 0.65), (0.5, 0.6), (0.28, 0.5))], [0.5, 0.65, 0.8, 0.8], 6), 0.4),
                ("add", E((x * 2.6, 9.0, 20.7), (1.5, 3.6, 2.4), 14, 0, 0), 1.0), ("add", E((x * 3.0, 5.6, 21.6), (0.7, 1.2, 0.9)), 0.7),
                ("add", E((x * 3.0, 7.4, 16.2), (1.6, 2.7, 4.4), -22, 0, 0), 1.2), ("add", E((x * 2.4, 11.2, 16.8), (1.6, 2.4, 3.8), 14, 0, 0), 1.3),
                ("sub", E((x * 4.9, 4.0, 17.6), (1.1, 1.1, 2.8), -20, 0, 0), 0.9),
                ("sub", _limb(P((x * 4.7, 9.6, 20.4), (x * 4.6, 9.4, 16.6), (x * 4.2, 8.6, 13.4)), [0.2, 0.42, 0.2], 5), 0.6)]
        for j in range(7):  # ribs of a starved horse
            y = -1.6 + j * 0.92
            ops.append(("add", _limb(P((x * 3.0, y - 0.5, 21.0), (x * (4.0 - 0.05 * j), y - 0.1, 18.4), (x * (3.7 - 0.08 * j), y + 0.5, 15.2)), [0.3, 0.4, 0.3], 6), 0.3))
        ops.append(("add", _limb(P((x * 1.3, -7.6, 13.6), (x * 2.2, -2.0, 12.7), (x * 2.6, 2.4, 13.6)), [0.35, 0.45, 0.3], 6), 0.4))  # vein under the belly
    f.apply_ops(ops)
    return neck


def _leg(f, P, hind, r, toe):
    """Leg through root, knee or hock, fetlock and sole centre; toe: the way the hoof points."""
    a, k, t, h = P
    M = lambda d: np.stack(frame(d), 1)  # noqa: E731
    d1, d2, d3 = _n(k - a), _n(t - k), _n(h - t)
    perp = lambda d: _n(A(toe) - d * float(A(toe) @ d))  # noqa: E731
    fr, tw = perp(d2), perp(d3)
    H = np.stack([_n(np.cross(tw, d3)), tw, d3], 1)
    ops = [("add", Cone(a, k, r[0], r[1]), 0.8)]
    if hind:
        ops += [("add", Ellipsoid(a + d1 * 2.0 + perp(d1) * 0.1, (1.3, 1.8, 3.2), M(d1)), 0.7), ("add", Ellipsoid(k - fr * 0.35 - d2 * 0.3, (0.82, 1.1, 1.2), M(d2)), 0.3),
                ("add", _limb([k - fr * 0.8 - d2 * 0.5, k - fr * 0.55 - d1 * 3.6], [0.5, 0.6], 3), 0.4)]
    else:
        ops += [("add", Ellipsoid(a + d1 * 2.2, (1.3, 1.5, 3.0), M(d1)), 0.7), ("add", Ellipsoid(k, (0.98, 1.0, 1.15), M(_n(d1 + d2))), 0.25)]
    ops += [("add", Cone(k, t, 0.78, 0.66), 0.3), ("add", _limb([k + d2 * 0.9 - fr * 0.55, t - d2 * 0.3 - fr * 0.5], [0.42, 0.42], 3), 0.12),
            ("add", Ellipsoid(t - fr * 0.12, (0.86, 0.95, 0.9), M(d2)), 0.25), ("add", Cone(t, h - d3 * 1.3, 0.7, 0.78), 0.25),
            ("add", Ellipsoid(h - d3 * 1.35, (1.05, 1.12, 0.36), H), 0.1), ("add", Cone(h - d3 * 1.2, h + d3 * 0.5 + tw * 0.35, 0.95, 1.34), 0.06), ("sub", Box(h + d3 * 2.0, (3, 3, 2.0), 0, H), 0.06)]
    if not hind and not config.FDM:  # frog and shoe of the lifted hoof
        ops += [("sub", Ellipsoid(h + tw * 0.25, (0.72, 0.78, 0.35), H), 0.05), ("add", Cone(h - tw * 0.8 - d3 * 0.1, h + tw * 0.25 - d3 * 0.1, 0.34, 0.16), 0.05)]
    f.apply_ops(ops)
    for b in np.radians(np.linspace(-75, 75, config.fdm_pick(6, 4))):  # feathering behind the fetlock
        o = -fr * math.cos(b) + A(1.0, 0, 0) * math.sin(b)
        blow = A(0, 0.55, 0.0) if hind else A(0, 0.6, -0.35)
        f.add(_limb([t + o * 0.5 - d2 * 0.8, t + o * 1.05 + d2 * 0.15, t + o * 1.35 + d2 * 0.8 + blow * 0.7], [0.45, 0.46, config.fdm_pick(0.31, 0.5)], 4), k=0.1)


def _wrap(f, t, lo, hi, k=0.06):
    """Cloth or leather of thickness t laid on the horse inside the box lo..hi of horse space."""
    c, e = (A(lo) + A(hi)) / 2, (A(hi) - A(lo)) / 2
    b = HS.box(c, e, 0.25)
    p, q = b.bbox()
    i0, i1 = f._window(p - 0.4, q + 0.4)
    sl = tuple(slice(m, n) for m, n in zip(i0, i1))
    X, Y, Z = f.grid(i0, i1)
    old = f.d[sl]
    f.d[sl] = np.minimum(old, smax(old - t, b(X, Y, Z), k)).astype(np.float32)


def _tack(f):
    pick = config.fdm_pick
    t = pick(0.32, 0.45)
    _wrap(f, t, (-6, 1.6, 12.0), (6, 2.7, 26))              # girth
    _wrap(f, t, (-7, -2.4, 16.4), (7, 6.6, 27))             # shabrack
    _wrap(f, pick(0.22, 0.4), (-7, -1.6, 17.2), (7, 5.8, 27))  # its inner panel; the step is the braid
    for z in (17.4,):  # breast strap
        _wrap(f, t, (-6, -13, z), (6, -2.6, z + pick(0.95, 1.15)))
    f.add(HS.ell((0, -10.4, 17.9), (0.85, 0.5, 0.85)), k=0.05)
    _wrap(f, 0.5, (-3.4, -1.2, 21.0), (3.4, 5.2, 27))       # saddle
    f.add(HS.ell((0, 4.9, 23.4), (2.5, 0.75, 1.7), rot_matrix(-18, 0, 0)), k=0.35)
    f.add(HS.ell((0, -1.2, 23.6), (1.4, 0.8, 1.6), rot_matrix(16, 0, 0)), k=0.35)
    f.add(_limb([HS.p((-2.2, 6.2, 23.2)), HS.p((0, 6.5, 24.0)), HS.p((2.2, 6.2, 23.2))], [0.95, 1.0, 0.95], 5), k=0.12)  # cloak roll


def _head(f, neck):
    poll = A(4.2, -12.3, 41.5)
    yaw, pitch = math.radians(34), math.radians(-32)
    fy = A(math.sin(yaw) * math.cos(pitch), -math.cos(yaw) * math.cos(pitch), math.sin(pitch))
    lx = _n(np.cross(fy, (0, 0, 1.0)))
    lx = lx if lx[0] > 0 else -lx
    uz = np.cross(lx, fy)
    R = np.stack([lx, fy, uz if uz[2] > 0 else -uz], 1)
    ops, T = head_ops(poll, R, 1.04)
    f.apply_ops(ops)
    r = config.fdm_pick(0.31, 0.5)

    def band(rays):
        P = [p for p in (f.surface_point(o, d, 3.6) for o, d in rays) if p is not None]
        f.add(_limb(P, [r, r], 2), k=0.05)
    band([(T(0, 4.7, 0.1), R @ A(math.sin(b), 0, math.cos(b))) for b in np.radians(np.linspace(-150, 150, 25))])
    band([(T(0, 0.95, 0.0), R @ A(math.sin(b), 0, math.cos(b))) for b in np.radians(np.linspace(-112, 112, 21))])
    bits = []
    for x in (-1, 1):
        band([(T(0, y, z), R[:, 0] * x) for y, z in zip(np.linspace(0.95, 4.7, 10), np.linspace(-0.45, -0.2, 10))])
        for y, z in ((0.95, -0.4), (4.7, -0.2)):
            f.add(Sphere(on(f, T(0, y, z), R[:, 0] * x, 0.0, 3.6), config.fdm_pick(0.5, 0.62)), k=0.05)
        c = T(x * 0.95, 4.9, -1.25)
        f.add(Torus(c, R[:, 0], 0.8, r), k=0.05)
        bits.append(c)
    return T, R, bits


def _reins(f, bits):
    r = config.fdm_pick(0.34, 0.6)
    end = HS.p((0, -2.6, 24.4))
    for x, c in zip((-1, 1), bits):
        Q = []
        for t in np.linspace(0, 1, 22):
            p = c * (1 - t) + end * t + A(x * 3.4 * math.sin(math.pi * t) ** 0.8, 0, -2.4 * math.sin(math.pi * t))
            for _ in range(6):  # keep it on the hide
                v = f.sample([p])[0]
                if v > 0.2 or v < -90:
                    break
                g = A([f.sample([p + s])[0] - f.sample([p - s])[0] for s in np.eye(3) * 0.2])
                p = p + _n(g + A(x * 1e-3, 0, 0)) * (0.25 - v)
            Q.append(p)
        f.add(_limb(Q, [r, r], 2), k=0.06)


def _hair(f, neck, T, R, rng):
    pick = config.fdm_pick
    tip = pick(0.31, 0.52)
    n = pick(17, 11)
    for j in range(n):  # mane, blown back off the crest
        t = 0.16 + 0.8 * j / (n - 1)
        i = int(t * (len(neck.P) - 1))
        for m, x in enumerate((-0.5, 0.05, 0.6) if not config.FDM else (-0.4, 0.45)):
            root = neck.at(t, x * 0.5, -0.25)
            L = (4.0 + 2.2 * math.sin(math.pi * t)) * rng.uniform(0.8, 1.15)
            d = _n(neck.D[i] * 0.75 + A(x * 0.6 - 0.12, 0.9, 0.12) + rng.normal(0, 0.09, 3))
            w = neck.U[i] * rng.uniform(-0.7, 0.7) + A(0, 0, rng.uniform(-0.3, 0.5))
            P = [root, root + d * L * 0.35 + w * 0.3, root + d * L * 0.7 - w * 0.5 + A(0, 0.3, -0.35), root + d * L + w * 0.6 + A(0, 0.6, -0.5)]
            f.add(_limb(P, [pick(0.72, 0.85), pick(0.78, 0.9), 0.6, tip], 5), k=0.16)
    for x in (-0.6, 0.0, 0.6):  # forelock
        f.add(_limb([T(x * 0.4, -0.2, 1.5), T(x, 1.0, 1.9), T(x * 1.5, 2.2, 1.55), T(x * 1.7 + 0.2, 3.2, 1.5)], [0.6, 0.55, 0.45, tip], 5), k=0.12)
    # tail: sweeps up, back and down to the road
    core = [HS.p((0, 12.6, 20.4)), A(0.3, 16.4, 17.8), A(0.9, 18.6, 14.0), A(0.7, 18.9, 9.0), A(-0.4, 18.2, 4.6), A(-0.8, 18.4, GR)]
    f.add(_limb(core, [1.05, 1.15, 1.5, 1.7, 1.5, 1.3], 6), k=0.4)
    n = pick(17, 11)
    for j in range(n):
        a0, ph, e = 2 * math.pi * j / n, rng.uniform(0, 6.3), rng.uniform(0.75, 1.0)
        P = []
        for i, (c, q) in enumerate(zip(core, (0.75, 1.15, 1.75, 2.0, 1.85, 2.3))):
            a = a0 + 0.35 * i + 0.3 * math.sin(ph + 1.7 * i)
            P.append(c + A(math.cos(a) * 1.15, math.sin(a) * 0.8, 0) * q * (1 + 0.12 * math.sin(ph + 2.3 * i)))
        if j % 3 == 0:  # some ends fly free
            P = P[:4] + [P[4] + A(math.cos(a0) * 1.3, 0.5, 0.6)]
        else:
            P[-1] = P[-1] * A(1, 1, 0) + A(0, 0, GR + 0.2)
        f.add(_limb(P, [0.55, 0.62, 0.6, 0.55, tip * 1.2 * e if j % 3 else tip], 6), k=0.12)


# ------------------------------------------------------------------ rider
def _boot(f, s):
    hip, kn, an = PELV + A(s * 1.7, -0.2, -0.3), A(s * 6.0, 1.6, 27.2), A(s * 6.6, 4.4, 20.4)
    d = _n(an - kn)
    f.add(_limb([hip, (hip + kn) / 2 + A(s * 0.4, 0, 0.5), kn], [1.95, 1.75, 1.3], 7), k=0.5)
    f.add(_limb([kn + d * 0.2, kn + d * 3.0 + A(0, 0.25, 0), an], [1.3, 1.2, 0.86], 6), k=0.2)
    M = axes(d)
    f.add(Cone(kn - d * 0.4, kn + d * 1.5, 1.62, 1.4), k=0.08)  # turned-over top
    f.sub(Torus(kn + d * 2.1, d, 1.5, 0.22), k=0.12)
    F = _n(A(s * 0.25, -1.0, 0.22))
    f.add(_limb([an + d * 0.5 - F * 0.5, an + d * 0.95 + F * 1.2, an + d * 1.0 + F * 2.8], [0.95, 0.86, 0.72], 5), k=0.25)
    f.add(Box(an + d * 1.55 - F * 0.55, (0.6, 0.6, 0.42), 0.1, np.stack([_n(np.cross(F, d)), F, d], 1)), k=0.08)
    for t in (0.55, 0.75):
        f.sub(_limb([kn + (an - kn) * t + M[:, 0] * 1.15 + A(0, -0.4, 0), kn + (an - kn) * t - M[:, 0] * 0.2 - F * -1.1], [0.16, 0.12], 3), k=0.15)
    # stirrup, its leather and the spur
    r = config.fdm_pick(0.34, 0.6)
    c = an + d * 0.55 + F * 1.7
    f.add(Torus(c, F, 1.2, r), k=0.05)
    f.add(_limb([c - d * 1.2, (c + kn) / 2 + F * 0.8 - A(s * 0.9, 0, 0), HS.p((s * 3.7, 0.4, 20.4))], [r, r], 6), k=0.06)
    h = an - F * 0.9 + d * 0.3
    f.add(_limb([h + F * 0.4, h - F * 1.2 + A(0, 0, 0.1)], [r, r], 2), k=0.08)
    f.add(Ellipsoid(h - F * 1.6 + A(0, 0, 0.1), (0.32 + 0.2 * config.FDM, 0.62, 0.62)), k=0.05)


def _coat(f):
    tw = rot_matrix(0, 0, -20)  # chest wound up to the right
    B, L = tw @ A(0, 1.0, 0.05), tw @ A(1.0, 0, 0)
    f.add(Loft([(PELV, 2.8, 2.4, A(0, 1.0, 0)), (WAIST, 2.35, 2.0, A(0, 1.0, 0)), ((WAIST + CHEST) / 2, 2.8, 2.25, _n(B + A(0, 1.0, 0))), (CHEST, 3.4, 2.45, B),
                (CHEST * 0.4 + NECK * 0.6, 2.9, 1.9, B), (NECK, 1.35, 1.3, B)]), k=0.5)
    f.add(_limb([SH_R, CHEST + A(0, 0, 2.3), SH_L], [1.5, 1.7, 1.5], 5), k=0.6)
    up = _n(NECK - WAIST)
    # frogging: rows of braid ending in knots, with buttons down the middle
    r = config.fdm_pick(0.31, 0.45)
    ax = lambda t: WAIST + (NECK - WAIST) * t  # noqa: E731
    for t in config.fdm_pick((0.1, 0.24, 0.38, 0.52, 0.66), (0.14, 0.38, 0.62)):
        w = 0.55 + 0.35 * t
        P = [on(f, ax(t) + up * 0.45 * abs(q), -B + L * q * w * 1.5, 0.03, 5) for q in np.linspace(-1, 1, 9)]
        f.add(_limb(P, [r, r], 3), k=0.06)
        for p in (P[0], P[4], P[-1]):
            f.add(Sphere(p, r + 0.16), k=0.05)
    # sash, with a knot and tails on the left hip
    P = [on(f, WAIST + A(0, 0, -0.5), (math.cos(a), math.sin(a), 0.0), 0.05, 5) for a in np.linspace(0, 2 * math.pi, 25)]
    for z in (-0.35, 0.35):
        f.add(_limb([p + A(0, 0, z) for p in P], [0.45, 0.45], 2), k=0.12)
    k = on(f, WAIST + A(0, 0, -0.5), (1.0, -0.5, 0), 0.1, 5)
    f.add(Sphere(k, 0.75), k=0.1)
    for q in (0.0, 0.9):
        f.add(_limb([k, k + A(0.7, 0.7 + q, -1.6), k + A(1.4, 1.6 + 1.5 * q, -2.8), k + A(1.9, 3.0 + 1.8 * q, -3.6)], [0.5, 0.6, 0.65, 0.5], 5), k=0.08)
    # crossbelt over the back and chest
    P = [on(f, ax(0.5) + up * 2.1 * math.sin(a), -B * math.cos(a) * 0.999 + L * math.sin(a), 0.0, 5) for a in np.linspace(0, 2 * math.pi, 29)]
    f.add(_limb(P, [0.42, 0.42], 2), k=0.12)
    # collar standing open round the stump
    c0, c1 = NECK - up * 0.5, NECK + up * 2.6
    M = axes(up)

    def collar(X, Y, Z):
        q = (X - c0[0], Y - c0[1], Z - c0[2])
        x, y, z = (M[0, i] * q[0] + M[1, i] * q[1] + M[2, i] * q[2] for i in range(3))
        fw = -(B[0] * (X - c0[0]) + B[1] * (Y - c0[1])) / (np.sqrt(x * x + y * y) + 1e-6)  # 1 = in front
        rr = 1.75 + 0.28 * np.clip(z, 0, 4)
        top = config.fdm_pick(3.5, 3.2) - 1.7 * np.clip(fw, 0, 1) ** 2 + 0.25 * np.clip(-fw, 0, 1)
        gap = np.clip((fw - 0.93) / 0.07, 0, 1) * np.clip(z - 0.9, 0, 1) * config.fdm_pick(1.2, 0.0)
        th = config.fdm_pick(0.44, 0.7)
        return smax(np.abs(np.sqrt(x * x + y * y) - rr) - th + gap, np.maximum(z - top, -z - 0.6), 0.12) * 0.85
    f.add(Func(collar, c0 - 5, c0 + 5), k=0.12)

    def stump(X, Y, Z):  # cut level
        q = (X - NECK[0], Y - NECK[1], Z - NECK[2])
        x, y, z = (M[0, i] * q[0] + M[1, i] * q[1] + M[2, i] * q[2] for i in range(3))
        return smax(np.sqrt(x * x + y * y) - config.fdm_pick(1.15, 1.25), np.maximum(z - 1.6, -z - 1.0), 0.12)
    f.add(Func(stump, NECK - 2.5, NECK + 2.5), k=0.1)
    s = NECK + up * 1.55
    if not config.FDM:
        f.sub(Torus(s, up, 0.72, 0.2), k=0.08)
    f.add(Sphere(s + B * 0.1, 0.46), k=0.05)  # neck bone
    return c1, up, B, L


def _arms(f, rng):
    pick = config.fdm_pick
    for sh, el, wr in ((SH_R, EL_R, WR_R), (SH_L, EL_L, WR_L)):
        f.add(_limb([sh, (sh + el) / 2, el], [1.7, 1.4, 1.22], 6), k=0.45)
        f.add(_limb([el, (el + wr) / 2, wr], [1.22, 1.2, 0.95], 6), k=0.25)
        d = _n(wr - el)
        M = axes(d)
        for t, w in ((0.12, 0.4), (0.24, 2.4)):  # creases inside the elbow
            for a, b in ((el, wr), (el, sh)):
                c = a + (b - a) * t
                o = _n((wr - el) / 2 + (sh - el) / 2)
                s = np.cross(o, d)
                f.sub(_limb([c + (o * math.cos(q) + s * math.sin(q)) * 1.28 for q in (-0.9 + 0.1 * w, 0.0, 0.9)], [0.08, 0.2, 0.08], 4), k=0.18)
        f.add(Cone(el + (wr - el) * 0.52, wr - d * 0.5, 1.4, 1.72), k=0.06)  # deep cuff
        if not config.FDM:  # its open mouth
            f.sub(Cone(wr + d * 0.75, wr + d * 1.6, 1.1, 1.2), k=0.06)
        f.add(_limb([el * 0.4 + wr * 0.6, wr + d * 0.8], pick([0.9, 0.8], [1.0, 1.0]), 2), k=0.1)
        for q in (-0.5, 0.5):  # cuff buttons
            f.add(Sphere(on(f, el + (wr - el) * 0.72, M[:, 0] + M[:, 1] * q, 0, 4), pick(0.32, 0.45)), k=0.04)
        o = _n(sh - CHEST + A(0, 0, 1.0))  # epaulette with a fringe
        c = sh + A(0, 0, 1.0)
        f.add(Ellipsoid(c, (1.75, 1.5, pick(0.6, 0.75)), np.stack(frame(_n(o + A(0, 0, 2.0))), 1)), k=0.08)
        v = _n(A(o[0], o[1], 0))
        for a in np.radians(np.linspace(-80, 80, pick(8, 5))):
            u = rot_matrix(0, 0, math.degrees(a)) @ v
            f.add(_limb([c + u * 1.3 + A(0, 0, 0.1), c + u * 1.85 - A(0, 0, 0.9)], [pick(0.34, 0.5)] * 2, 2), k=0.05)
    # right hand under the pumpkin, fingers spread up its sides
    p, r = PUMP.p((0, 0, -0.2)), 3.6
    d = _n(p - WR_R)
    palm = WR_R + d * 1.0
    M = axes(d, (1.0, 0.2, 0))
    f.add(Ellipsoid(palm, (1.35, 1.25, 0.95), M), k=0.25)
    for a in (-150, -115, -80, -45, 60):
        u = M[:, 0] * math.cos(math.radians(a)) + M[:, 1] * math.sin(math.radians(a))
        f.add(_limb([palm + u * 0.8] + [p + (-d * math.cos(q) + u * math.sin(q)) * (r + 0.1) for q in (0.55, 0.85, 1.1)], [0.52, 0.52, 0.48, pick(0.42, 0.52)], 5), k=0.08)


def _sabre(f):
    hl = WR_L + _n(WR_L - EL_L) * 1.1
    d0 = _n(A(0.62, -0.42, 0.66))
    f.apply_ops(sum(fist_ops(hl, d0, _n(WR_L - EL_L), s=1.12, rh=config.r_haft(0.45)), []))
    side = _n(np.cross(d0, (0, 0, 1.0)))
    cv = _n(np.cross(d0, side))  # the blade curves this way
    cv = cv if cv[2] < 0 else -cv
    hilt = hl + d0 * 1.35
    f.add(_limb([hl - d0 * 1.7, hilt], [0.52, 0.52], 2), k=0.05)
    f.add(Sphere(hl - d0 * 1.8, 0.72), k=0.08)
    f.add(Ellipsoid(hilt, (1.35, 1.1, 0.42), np.stack([cv, side, d0], 1)), k=0.08)
    f.add(_limb([hilt + cv * 1.1, hl + cv * 1.75 + d0 * 0.4, hl + cv * 1.55 - d0 * 0.9, hl - d0 * 1.8], [config.fdm_pick(0.34, 0.52)] * 2, 5), k=0.08)  # knuckle bow
    L, hw, ht = 14.5, 0.78, config.fdm_pick(0.36, 0.56)

    def blade(X, Y, Z):
        q = (X - hilt[0], Y - hilt[1], Z - hilt[2])
        a, b, c = (e[0] * q[0] + e[1] * q[1] + e[2] * q[2] for e in (d0, cv, side))
        t = np.clip(a / L, 0, 1)
        b = b + 1.9 * t * t - 0.0  # sabre curve, tip rising
        w = hw * (1 - 0.25 * t)
        lo = np.maximum(b - w, -b - w + np.clip((t - 0.86) / 0.14, 0, 1) * config.fdm_pick(1.3, 0.6))
        th = ht * np.clip(1.0 - config.fdm_pick(0.45, 0.2) * np.clip(b / w, 0, 1), 0.3, 1) - config.fdm_pick(0.14, 0.0) * np.exp(-((b + 0.2) / 0.2) ** 2) * (t < 0.8)
        return smax(smax(lo, np.abs(c) - th, 0.1), np.maximum(a - L, -a), 0.1) * 0.85
    e = hilt + d0 * L
    f.add(Func(blade, np.minimum(hilt, e) - 3, np.maximum(hilt, e) + 3), k=0.04)


def _cloths(f):
    """Skirts of the coat over the croup, and the cape."""
    h = config.fdm_pick(0.4, 0.7)
    for s in (-1, 1):
        f.add(cloth([(s * 2.0, 5.6, 32.0), (s * 2.9, 7.2, 31.8), (s * 2.0, 9.4, 31.6)], [(s * 5.4, 7.6, 25.6), (s * 7.0, 11.8, 24.4), (s * 5.2, 17.4, 25.0)],
                    0.55, 2, h, 0.35, 1.0 + s, 0.9, (s, 0, 0.5), 13), k=0.2)
    f.add(cloth([(-5.6, 7.8, 40.0), (-3.2, 8.4, 40.6), (-1.0, 7.4, 41.0), (1.4, 6.6, 40.4), (3.2, 5.6, 39.4)],
                [(-13.2, 17.4, 35.2), (-7.0, 21.4, 31.4), (-1.0, 22.6, 33.6), (4.4, 21.8, 30.6), (9.6, 19.0, 34.4)], 1.35, 2, h, 0.75, 0.6, 1.6, (0, 0.5, 1), 26), k=0.3)
    f.add(_limb([SH_R + A(0.4, 0.2, 1.1), CHEST + A(0.0, 1.9, 3.6), SH_L + A(-0.2, 0.8, 1.1)], [0.75, 0.8, 0.75], 5), k=0.2)


def _gourd(f, L, r, seed=0, k=0.1):
    """Ribbed pumpkin."""
    b = L.sphere((0, 0, 0), r * 1.1)

    def fn(X, Y, Z):
        q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
        x, y, z = (L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2] for i in range(3))
        rho = np.sqrt(x * x + y * y)
        w = np.abs(np.cos(5 * np.arctan2(y, x) + seed))
        prof = np.sqrt(rho ** 2 + (z / 0.9 + 0.35 * r * np.exp(-(rho / (0.35 * r)) ** 2) * np.sign(z)) ** 2)
        return (prof - r * (1 - 0.11 * (1 - np.clip(w * 1.9, 0, 1) ** 0.6) * np.clip(rho / r, 0, 1))) * 0.75
    lo, hi = b.bbox()
    f.add(Func(fn, lo, hi), k=k)


def _prism(L, poly, y0, y1, taper=0.0):
    """Convex polygon in the local x-z plane (counter-clockwise from the front), cut from y0 to y1."""
    P = A([tuple(p) for p in poly])
    lo = L.p((0, (y0 + y1) / 2, 0)) - 5.0

    def fn(X, Y, Z):
        q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
        x, y, z = (L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2] for i in range(3))
        d = np.maximum(y0 - y, y - y1)
        for i in range(len(P)):
            e = P[(i + 1) % len(P)] - P[i]
            n = _n(A(e[1], -e[0]))
            d = np.maximum(d, n[0] * (x - P[i][0]) + n[1] * (z - P[i][1]))
        return d
    return Func(fn, lo, lo + 10.0)


def _face(f, L, r, depth):
    s = r / 3.5
    for x in (-1, 1):
        eye = [(x * 0.55, 0.35), (x * 2.0, 0.6), (x * 1.75, 1.75)]
        eye = [(a * s, b * s) for a, b in (eye if x > 0 else eye[::-1])]
        f.sub(_prism(L, eye, -r - 1, -r + depth), k=0.05)
    f.sub(_prism(L, [(-0.4 * s, -0.35 * s), (0.4 * s, -0.35 * s), (0, 0.35 * s)], -r - 1, -r + depth * 0.8), k=0.05)
    # a sneering mouth: a strip of quads rising at the corners, with teeth left standing
    X = np.linspace(-2.15, 2.15, 9) * s
    lo = lambda x: (config.fdm_pick(-2.0, -1.75) + 0.30 * (x / s) ** 2) * s  # noqa: E731
    hi = lambda x: (-0.85 + 0.17 * (x / s) ** 2 + (0.15 if abs(x) < 2 * s else -0.15)) * s  # noqa: E731
    for i in range(8):
        a, b = X[i], X[i + 1]
        tooth = i in config.fdm_pick((2, 5), ())
        up = i in config.fdm_pick((1, 4), (3, 4))
        zl = lambda x: lo(x) + (0.62 * s if tooth else 0)  # noqa: E731
        zh = lambda x: hi(x) - (0.6 * s if up else 0)  # noqa: E731
        f.sub(_prism(L, [(a - 0.02, zl(a)), (b + 0.02, zl(b)), (b + 0.02, zh(b)), (a - 0.02, zh(a))], -r - 1, -r + depth), k=0.03)


def _lantern(f, rng):
    pick = config.fdm_pick
    _gourd(f, PUMP, 3.9, 0.3)
    _face(f, PUMP, 3.75, config.fdm_pick(1.9, 1.5))
    # lid blown off by the fire: a ring of ragged rind and flames streaming back
    tip = pick(0.31, 0.52)
    n = pick(13, 9)
    for j in range(n):
        a = 2 * math.pi * j / n + 0.2
        q = 1.0 if j % 2 else 0.45
        p = PUMP.p((math.cos(a) * 1.5 * q, math.sin(a) * 1.5 * q + 0.4, 2.7))
        L = (4.2 + 3.0 * (0.5 + 0.5 * math.sin(a)) + (1.6 if j % 2 == 0 else 0)) * rng.uniform(0.85, 1.1)
        o = A(math.cos(a) * 0.35, 0.55 + 0.25 * math.sin(a), 0.8)
        w = _n(np.cross(o, (0.3, 1.0, 0.1))) * rng.uniform(0.5, 0.9) * (-1) ** j
        f.add(_limb([p, p + o * L * 0.3 + w * 0.7, p + o * L * 0.62 - w * 0.6, p + o * L * 0.98 + w * 0.5], [1.0, pick(0.95, 1.05), 0.62, tip], 6), k=0.25)


# ------------------------------------------------------------------ base
def _ground(f, R, seed):
    n1, n2 = Noise2(5.0, seed), Noise2(1.7, seed + 1)

    def fn(X, Y, Z):
        x, y = X[:, :, :1], Y[:, :, :1]
        r = np.sqrt(x * x + y * y)
        e = y + 0.9 * n1(x, y) + 0.004 * x * x
        road = GR - 0.25 + 0.9 * heightfield("earth", x, y, seed + 3)
        for s in (-1, 1):  # cart ruts
            road = road - 0.35 * np.exp(-((x - s * 6.6 - 0.5 * n1(y, y * 0 + 3)) / 0.7) ** 2)
        wat = WATER + 0.16 * np.sin(2.1 * y + 1.5 * n1(x, y) + 0.5 * x) + 0.1 * n2(x, y)
        for px in (-9.0, 9.0):  # water parting round the bridge posts
            d = np.hypot(np.abs(x) - 9.6, y + 14.5)
            wat = wat + 0.06 * np.sin(2 * math.pi * d / 1.5) * np.exp(-d / 3.5)
        b = _step(-6.2, -3.6, e)
        h = wat * (1 - b) + road * b
        q = np.clip((R - 0.2 - r) / 1.0, 0, 1)
        return (Z - h * np.sqrt(q)) * 0.6
    f.add(Func(fn, (-R, -R, -0.7), (R, R, 2.8)))


def _bridge(f, rng):
    pick = config.fdm_pick
    f.add(Box((0, pick(-14.0, -14.4), 0.5), (pick(8.8, 10.0), pick(10.4, 10.8), 0.95)))  # beams and shadow under the deck
    n, y = 0, -3.4
    while y > -23.5:
        w = rng.uniform(0.95, 1.15)
        x0, x1 = -9.6 + rng.uniform(-0.5, 0.4), 9.6 + rng.uniform(-0.4, 0.5)
        if n == 4:
            x0 = -3.2  # a plank stove in
        c = A((x0 + x1) / 2, y - w, DECK - 0.45 + rng.uniform(-0.1, 0.08))
        M = rot_matrix(rng.uniform(-2, 2), rng.uniform(-0.5, 0.5), rng.uniform(-0.8, 0.8))
        f.add(Box(c, ((x1 - x0) / 2, w - pick(0.1, 0.16), 0.5), 0.12, M))
        for _ in range(pick(3, 0)):  # grain
            q, u = rng.uniform(-0.6, 0.6), rng.uniform(-7, 5)
            f.sub(_limb([c + M @ A(u, q, 0.52), c + M @ A(u + 1.5, q + 0.12, 0.52), c + M @ A(u + rng.uniform(2.5, 5), q, 0.52)], [0.05, 0.13, 0.05], 4), k=0.05)
        for x in (-8.3, 8.3):
            if x0 + 0.4 < x < x1 - 0.4:
                f.add(Sphere(c + M @ A(x - c[0], 0, 0.45), pick(0.34, 0.5)), k=0.03)
        y -= 2 * w
        n += 1
    if not config.FDM:  # splinter of the broken plank
        f.add(_limb([(-3.6, -12.8, 1.7), (-2.6, -12.9, 2.6), (-1.9, -13.1, 3.0)], [0.55, 0.45, 0.31], 4), k=0.1)

    def beam(a, b, hw, ht=None):
        a, b = A(a), A(b)
        M = axes(b - a, (0, 0.1, 1.0))
        L = float(np.linalg.norm(b - a))
        f.add(Box((a + b) / 2, (hw, ht or hw, L / 2), 0.12, M), k=0.05)
        for q in (-0.35, 0.3) if hw > 0.7 and not config.FDM else ():
            for s in (-1, 1):
                for e in (0, 1):
                    o = M[:, e] * s * hw + M[:, 1 - e] * q * hw
                    f.sub(_limb([a + (b - a) * 0.12 + o, (a + b) / 2 + o * 1.03, a + (b - a) * 0.86 + o], [0.05, 0.11, 0.05], 3), k=0.05)

    def jag(p, d, r, m=4):  # splintered end
        for j in range(m):
            o = axes(d) @ A(math.cos(1.6 * j) * r * 0.55, math.sin(1.6 * j) * r * 0.55, 0)
            f.add(Cone(p + o - _n(d) * 0.6, p + o * 1.1 + _n(d) * rng.uniform(0.6, 1.7), r * 0.5, pick(0.3, 0.45)), k=0.05)
    pw = 0.85
    for x in (-10.0, 10.0):
        beam((x, -5.6, -0.3), (x * 1.01, -5.6, 9.0), pw)
        f.add(Cone((x * 1.01, -5.6, 8.9), (x * 1.01, -5.6, 9.6), 1.05, 0.5), k=0.08)
    beam((-10.0, -14.0, -0.3), (-10.1, -14.0, 8.4), pw)
    f.add(Cone((-10.1, -14.0, 8.3), (-10.1, -14.0, 9.0), 1.05, 0.5), k=0.08)
    beam((-10.0, -20.6, -0.3), (-10.0, -20.6, 7.6), pw)
    beam((-10.1, -5.4, 7.6), (-10.1, -20.6, 6.6), 0.55, 0.7)
    beam((-10.1, -5.4, 4.9), (-10.1, -20.6, 4.3), 0.5, 0.6)
    # the other side is broken: a post snapped short, a stub of rail, the rail itself in the brook
    beam((10.0, -14.0, -0.3), (10.5, -14.2, 4.0), pw)
    jag(A(10.5, -14.2, 4.0), A(0.1, 0, 1.0), pw)
    beam((10.1, -5.4, 7.4), (10.2, -9.0, 6.9), 0.55, 0.7)
    jag(A(10.2, -9.0, 6.9), A(0, -1.0, -0.1), 0.62)
    beam((12.6, -17.6, 0.2), (18.6, -9.0, 1.1), 0.6, 0.7)
    jag(A(12.6, -17.6, 0.2), A(-0.6, -0.8, 0.0), 0.62)


def _relics(f, rng):
    """On the planks: the schoolmaster's hat and the pumpkin that hit it."""
    pick = config.fdm_pick
    H = Local(A(4.2, -15.0, DECK + 0.5), rot_matrix(-9, 12, 28))
    t = pick(0.42, 0.6)

    def brim(X, Y, Z):
        q = (X - H.c[0], Y - H.c[1], Z - H.c[2])
        x, y, z = (H.R[0, i] * q[0] + H.R[1, i] * q[1] + H.R[2, i] * q[2] for i in range(3))
        r, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        return smax(r - 3.7, np.abs(z - 0.035 * r * r * np.cos(2 * a + 0.5) - 0.25) - t, 0.25) * 0.8
    f.add(Func(brim, H.c - 4.6, H.c + 4.6), k=0.1)
    f.add(H.cone((0, 0, 0.6), (0.1, 0.1, 2.3), 1.95, 1.6), k=0.15)
    f.sub(H.ell((0.1, 0.0, 4.1), (1.2, 0.6, 0.7)), k=0.25)
    f.add(Torus(H.p((0, 0, 1.0)), H.R[:, 2], 1.95, pick(0.3, 0.42)), k=0.05)
    f.add(H.box((0, -2.15, 1.0), (0.6, 0.28, 0.55), 0.08), k=0.03)
    # smashed pumpkin: half a shell on its side, jagged round the break, with shards and pulp
    P = Local(A(-4.0, -17.4, DECK + 1.9), rot_matrix(-28, 14, 24))
    _gourd(f, P, 2.9, 0.8, 0.05)
    f.sub(P.ell((0, 0, 1.7), (pick(1.95, 1.4), pick(1.95, 1.4), 3.0)), k=0.08)
    n = pick(7, 4)
    for j in range(n):
        a = 2 * math.pi * j / n
        f.sub(P.cone((math.cos(a) * 1.2, math.sin(a) * 1.2, 0.95 + 0.5 * (j % 2)), (math.cos(a) * 4, math.sin(a) * 4, 1.4 + 0.5 * (j % 2)), 0.75, 1.0), k=0.06)
    f.sub(P.box((0, 0, 3.6), (4, 4, 2.2)), k=0.05)
    for x, y, a in ((-0.4, -13.8, 20), (0.6, -18.8, 130), (-7.0, -13.0, 250), (1.4, -21.0, 60), (-7.2, -20.4, 310)):
        c = lay(f, x, y, 0.15)
        f.add(Ellipsoid(c, (1.15, 0.75, 0.42 + 0.1 * config.FDM), rot_matrix(14, -10, a)), k=0.05)
    for _ in range(pick(12, 5)):
        x, y = rng.uniform(-6.5, 1.0), rng.uniform(-21, -14)
        f.add(Ellipsoid(lay(f, x, y, 0.05), (0.42, 0.3, 0.32) if not config.FDM else (0.6, 0.55, 0.5), rot_matrix(0, 0, rng.uniform(0, 180))), k=0.04)


def _churchyard(f, rng):
    pick = config.fdm_pick
    S = Local(A(-13.6, 11.6, GR - 0.6), rot_matrix(-9, -7, -14))
    f.add(S.box((0, 0, 4.6), (3.3, 0.85, 4.6), 0.15), k=0.1)
    f.add(Cone(S.p((0, -0.0, 9.0)), S.p((0, 0.0, 9.1)), 0.85, 0.85), k=0.1)

    def arch(X, Y, Z):  # tympanum with shoulders
        q = (X - S.c[0], Y - S.c[1], Z - S.c[2])
        x, y, z = (S.R[0, i] * q[0] + S.R[1, i] * q[1] + S.R[2, i] * q[2] for i in range(3))
        return smax(np.sqrt(x * x + (z - 9.1) ** 2) - 2.35, np.abs(y) - 0.85, 0.15)
    f.add(Func(arch, S.p((0, 0, 9.1)) - 3.2, S.p((0, 0, 9.1)) + 3.2), k=0.12)
    y = -0.85
    f.add(S.ell((0, y, 9.6), (1.0, 0.55, 1.0)), k=0.06)  # winged skull
    f.add(S.box((0, y, 8.7), (0.55, 0.45, 0.5), 0.15), k=0.12)
    for x in (-1, 1):
        f.sub(S.ell((x * 0.42, y - 0.5, 9.6), (0.27, 0.4, 0.3)), k=0.04)
        for j in range(pick(4, 2)):
            z = 8.9 - j * pick(0.55, 0.9)
            f.add(_limb([S.p((x * 0.7, y, 8.9 - 0.2 * j)), S.p((x * (1.7 - 0.1 * j), y - 0.05, z + 0.35)), S.p((x * (2.75 - 0.25 * j), y, z - 0.35))], [0.34, 0.42, pick(0.31, 0.5)], 4), k=0.05)
    f.sub(S.box((0, y - 0.35, 8.95), (0.13, 0.4, 0.14)), k=0.03)
    for j, w in enumerate(pick((2.3, 1.7, 2.1, 1.3), (2.2, 1.6))):  # epitaph
        z = 5.9 - pick(1.05, 1.5) * j
        x = -w
        while x < w - 0.2:
            L = rng.uniform(0.4, 1.0)
            f.sub(S.box((min(x + L / 2, w), y, z), (L / 2, pick(0.2, 0.22), pick(0.16, 0.24)), 0.03), k=0.03)
            x += L + 0.32
    f.sub(_limb([S.p((3.4, y - 0.1, 7.2)), S.p((2.2, y - 0.05, 6.4)), S.p((1.9, y - 0.1, 5.0)), S.p((0.7, y - 0.05, 3.2))], [0.32, 0.2, 0.16, 0.08], 4), k=0.05)
    f.sub(S.sphere((3.5, -0.4, 8.6), 1.0), k=0.12)
    f.add(Ellipsoid(S.p((0, -0.8, 0.8)), (4.6, 2.4, 0.9)), k=0.5)
    # pumpkins on the vine
    for (x, y, r, a) in ((14.4, 8.6, 2.7, 20), (17.6, 3.6, 1.9, 100), (11.4, 14.2, 1.7, 200)):
        L = Local(A(x, y, GR + r * 0.72), rot_matrix(12, -8, a))
        _gourd(f, L, r, a)
        f.add(_limb([L.p((0, 0, r * 0.55)), L.p((0.1, 0, r * 0.95)), L.p((0.7, 0.2, r * 1.2))], [0.62, 0.45, pick(0.42, 0.55)], 4), k=0.12)
    V = [(9.4, 17.0), (12.6, 11.6), (16.6, 11.0), (17.6, 6.6), (15.0, 4.4), (15.6, 0.6), (19.2, -0.6)]
    f.add(_limb([lay(f, x, y, 0.15, 3.4) * A(1, 1, 0) + A(0, 0, GR + 0.35) for x, y in V], [pick(0.4, 0.55)] * 2, 8), k=0.1)
    for x, y, a in ((9.0, 16.2, 0), (17.4, 9.6, 140), (14.0, 2.6, 60), (19.0, 1.2, 260), (13.4, 17.4, 200)):  # lobed leaves
        c = lay(f, x, y, 0.35)
        for q in (-55, 0, 55):
            u = rot_matrix(0, 0, a + q) @ A(0.85, 0, 0.1)
            f.add(Ellipsoid(c + u, (1.15, 0.75, pick(0.34, 0.52)), rot_matrix(0, -8, a + q)), k=0.1)
    for _ in range(pick(26, 9)):  # fallen leaves on the road
        x, y = rng.uniform(-20, 12), rng.uniform(-2.5, 21)
        if math.hypot(x, y) > 21.5 or math.hypot(x + 13.6, y - 11.6) < 4 or min(np.linalg.norm(A(x, y) - P[3][:2]) for k, P in LEGS.items() if k[0] == "hind") < 1.9 or math.hypot(x, y - 18.4) < 3.2:
            continue
        a = rng.uniform(0, 360)
        f.add(Ellipsoid(lay(f, x, y, 0.1, 3.4), (1.0, 0.55, pick(0.32, 0.5)), rot_matrix(rng.uniform(-14, 14), rng.uniform(-14, 14), a)), k=0.05)


def build(seed=1031):
    global HEAD_TOP
    D = META["diam"]
    R, _H, _ = base_dims(D)
    rng = np.random.default_rng(seed)
    f = new_field(D, 62.5, 0.1)
    neck = _body(f)
    for key, P in LEGS.items():
        hind = key[0] == "hind"
        toe = {("fore", 1): (0, -0.8, -0.6), ("fore", -1): (0, -0.45, 0.9)}.get(key, (0, -1.0, 0))
        _leg(f, P, hind, (1.7, 0.9) if hind else (1.45, 0.92), toe)
    _tack(f)
    T, hR, bits = _head(f, neck)
    _reins(f, bits)
    _hair(f, neck, T, hR, rng)
    for s in (-1, 1):
        _boot(f, s)
    top, *_ = _coat(f)
    _cloths(f)
    _arms(f, rng)
    _lantern(f, rng)
    _sabre(f)
    _ground(f, R, seed)
    _bridge(f, rng)
    _relics(f, rng)
    _churchyard(f, rng)
    HEAD_TOP = float(top[2] + 0.8)
    return finish(f, D, 0.012)


def measure_height(m):
    """Top of the coat collar above the base top (pumpkin, flames and sabre excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/headless_horseman.py",
#  "items": [
#   {"id": "detail:headless_horseman", "name": "Headless Horseman", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 43.9, "preview": "dnd-minis/previews/detail/headless_horseman.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["tomb"],
#     "features": ["headless", "headstone", "jack-o'-lantern", "mounted", "plank bridge"],
#     "gear": ["cape", "coat", "horse", "saddle"],
#     "origin": ["germanic", "irish", "scottish"],
#     "pose": ["horse rearing at the bridge, burning pumpkin drawn back to throw, sabre swept out"],
#     "race": ["headless horseman"],
#     "role": ["rider"],
#     "weapons": ["jack-o'-lantern", "sabre"]}}
#  ]}
# ///

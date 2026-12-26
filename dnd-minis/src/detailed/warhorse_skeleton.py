"""Warhorse Skeleton, Large, 50 mm base: the bones of a knight's charger, still making the charge that killed it.

Detail pass, sculpted from scratch:
- Pose: rearing over a line of battlefield stakes. One foreleg is folded high, the other comes down on the barricade and snaps
  its beam. The stake it died on runs in through the breastbone and out beside the withers (and helps to carry the print).
- Skeleton: a horse's own anatomy: tall withers, a deep keeled rib cage, ridged shoulder blades, a flared pelvis, stifle,
  hock and splint bones, shod hooves. The long skull has ringed eye sockets, the nasal beak, cheek teeth, the toothless gap
  and incisors, the jaw wide open.
- Harness: a spiked chanfron, lames of the crinet, a war saddle with high pommel and cantle, reins blown back, and the rags
  of a caparison streaming from the croup.
- Rider: its knight, long dead, dragged by one foot caught in the stirrup, sword under his hand.
- Base: churned earth with hoof prints, the broken barricade, arrows and splinters.
In FDM the bones, teeth and cloth are thicker, and the ribs fewer.

Engraved HP 22 (SRD 5.1 Warhorse Skeleton).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.interpolate import CubicSpline

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Ellipsoid, Func, Local, Sphere, rot_matrix, smax
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.skeleton_mage import _skull
from detailed.tengu import Sheet
from detailed.yokai_kit import A, axes, cloth, finish, ground, lay, new_field, rod

META = {"name": "Warhorse Skeleton", "diam": 50.0, "size": "L", "height": 36.7, "color": (214, 204, 178)}
TAGS = {"category": "monster", "race": "warhorse skeleton", "creature_type": "undead", "role": "mount",
        "weapons": ["hooves"], "gear": ["barding", "chanfron", "saddle"], "armor": "plate",
        "features": ["skeleton", "horse skull", "ribcage", "rusted barding", "dragged rider"],
        "pose": "rearing over a barricade, impaled on a stake"}
HEAD_TOP = None

T = Local((0, 0, 23.2), rot_matrix(-22, 0, 0))      # trunk: origin in the backbone under the saddle
HD = Local((1.0, -14.9, 35.2), rot_matrix(44, 0, 0), 1.06)
HD.R = rot_matrix(0, 0, 15) @ HD.R
JAW = 25.0                                           # gape, degrees
SADDLE = Local(T.p((0, 1.0, 2.5)), T.R)
STAKE = (A(0.9, -16.6, -0.5), A(3.3, -2.6, 31.4))
STIRRUP = A(7.6, 0.2, 12.6)


def _bone(f, a, b, r, ra=1.35, rb=1.35, side=(1.0, 0, 0), bow=(0, 0, 0), k=0.1):
    """Long bone: waisted, slightly bowed shaft with a pair of condyles at each end, set apart along `side`."""
    a, b, d = A(a), A(b), _n(A(b) - A(a))
    s = _n(A(side) - d * (d @ A(side)))
    M = np.stack([s, np.cross(d, s), d], 1)
    w = A(bow)
    f.add(_limb([a, a * 0.8 + b * 0.2 + w * 0.6, (a + b) / 2 + w, a * 0.2 + b * 0.8 + w * 0.6, b], [r * 1.25, r * 1.0, r * 0.92, r * 1.0, r * 1.25], 7), k=k)
    for e, q, sg in ((a, ra, 1), (b, rb, -1)):
        for x in (-1, 1):
            f.add(Ellipsoid(e + s * x * r * 0.6 * q + d * sg * 0.15 * r, (r * 0.62 * q, r * 0.95 * q, r * 0.82 * q), M), k=0.2)
        f.add(_limb([e + d * sg * 0.9 * r * q, e + d * sg * 2.4 * r], [r * 1.08 * q, r * 0.95], 3), k=0.25)  # flare of the joint
    return M


def _hoof(f, top, sole, toe, r=1.55):
    """Shod hoof: truncated cone from the coronet to a flat sole, longer at the toe, with a shoe, coronet band and frog."""
    top, sole = A(top), A(sole)
    a = _n(sole - top)
    L = float(np.linalg.norm(sole - top))
    t = _n(A(toe) - a * (a @ A(toe)))
    s = np.cross(a, t)

    def loc(X, Y, Z):
        q = (X - top[0], Y - top[1], Z - top[2])
        return [e[0] * q[0] + e[1] * q[1] + e[2] * q[2] for e in (s, t, a)]

    def wall(X, Y, Z):
        x, y, z = loc(X, Y, Z)
        u = np.clip(z / L, 0, 1)
        rr = 0.78 * r + 0.34 * r * u
        q = np.sqrt(x * x + ((y - 0.42 * r * u) / 1.1) ** 2) - rr
        ridge = 0.09 * np.exp(-((z - 0.72 * L) / 0.12) ** 2)  # joint between horn and shoe
        return smax(q + ridge, np.maximum(z - L, -z - 0.1), 0.12) * 0.88
    m = r * 1.8
    f.add(Func(wall, np.minimum(top, sole) - m, np.maximum(top, sole) + m), k=0.08)
    f.add(Torus(top + a * 0.1, a, r * 0.74, 0.3), k=0.12)
    if not config.FDM:
        c = sole + t * 0.42 * r
        f.sub(_limb([c - t * 1.5 * r, c + t * 0.1 * r], [0.42, 0.1], 3), k=0.06)


# ------------------------------------------------------------------ trunk
COL = [T.p(q) for q in ((0, 12.6, -1.4), (0, 10.0, -0.3), (0, 5.0, 0.1), (0, 0.0, 0.0), (0, -4.6, 0.0), (0, -8.2, -1.6))] + \
      [A(0.1, -11.6, 25.6), A(0.5, -13.0, 29.6), HD.p((0, 0.5, -0.1))]


def _column(f):
    pick = config.fdm_pick
    u = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(A(COL), axis=0), axis=1))])
    sp = CubicSpline(u, A(COL))
    ts = np.linspace(0, u[-1], 40)
    f.add(_limb([sp(t) for t in ts[::3]], [np.interp(t, (0, 8, u[5], u[5] + 4, u[-1]), (0.75, 0.95, 1.05, 1.15, 0.95)) for t in ts[::3]], 4), k=0.2)
    # neck vertebrae: long, waisted, winged; trunk vertebrae: short, with a blade above
    n = pick(17, 12)
    for i in range(n):
        q = u[5] * (0.03 + 0.95 * i / (n - 1))
        c, t = sp(q), _n(sp(q, 1))
        side = A(1.0, 0, 0)
        up = _n(np.cross(side, t))
        up = up if up[2] > 0 else -up
        M = np.stack([side, up, t], 1)
        f.add(Ellipsoid(c, (1.3, 1.2, 0.62), M), k=0.1)
        w = math.exp(-((q - 0.80 * u[5]) / 3.6) ** 2)  # withers
        h = 2.0 + 3.0 * w
        lean = t * (-1.0 - 0.9 * w)
        f.add(FlatCone(c + up * 0.7, c + up * h + lean, 0.55, 0.5, pick(0.8, 1.15), side=t, rr=0.25), k=0.15)
        if q < 0.42 * u[5]:  # transverse processes of the loin
            for s in (-1, 1):
                f.add(_limb([c, c + A(s * 2.7, 0, 0) - up * 0.1], [0.65, pick(0.42, 0.56)], 3), k=0.12)
    L = u[-1] - u[5]
    for i in range(6):
        q = u[5] + L * (0.08 + 0.155 * i)
        c, t = sp(q), _n(sp(q, 1))
        side = _n(A(1.0, 0, 0) - t * t[0])
        back = np.cross(side, t)
        back = back if back[1] > 0 else -back
        M = np.stack([side, back, t], 1)
        f.add(Ellipsoid(c + t * 0.8, (1.35, 1.35, 0.7), M), k=0.12)
        f.add(Ellipsoid(c - t * 0.7, (1.2, 1.2, 0.65), M), k=0.12)
        f.add(FlatCone(c + back * 0.6 - t * 0.2, c + back * (2.2 - 0.08 * i) - t * 0.3, 0.95, 0.55, pick(0.9, 1.2), side=t, rr=0.3), k=0.2)
        for s in (-1, 1):
            f.add(_limb([c + side * s * 0.8 + t * 0.6, c + side * s * 2.1 - t * 0.7 - back * 0.3], [0.7, pick(0.45, 0.58)], 3), k=0.18)
    return sp, u


def _ribs(f):
    pick = config.fdm_pick
    n = pick(9, 7)
    ster = lambda y: -8.3 - 0.13 * (y + 8.0) + 0.02 * (y + 8.0) ** 2 - 0.9 * math.sin(math.pi * np.clip((y + 9.5) / 11, 0, 1))  # noqa: E731
    arch = []
    for i in range(n):
        v = i / (n - 1)
        y = -7.2 + 12.0 * v
        w = 2.9 + 1.9 * math.sin(math.pi * (0.18 + 0.62 * v)) ** 0.8
        top = -0.1 - 1.0 * max(0, (-y - 5.5) / 2.0)
        bot = ster(y) if v < 0.62 else ster(y) + 7.0 * (v - 0.62) ** 1.15
        r = pick(0.52, 0.62)
        for s in (-1, 1):
            P = [(s * 0.6, y, top), (s * w * 0.62, y + 0.2, top + 0.25), (s * w, y + 0.7, top * 0.7 + bot * 0.3), (s * w * 0.95, y + 1.4, top * 0.35 + bot * 0.65)]
            P += [(s * w * 0.52, y + 1.5, bot + 0.55), (s * 0.4, y + 0.6, bot)] if v < 0.62 else [(s * w * 0.78, y + 1.6, bot + 0.6)]
            if v >= 0.62:
                arch.append((s, i, T.p(P[-1])))
            f.add(_limb([T.p(q) for q in P], [r * 1.25, r * 1.2, r * 1.1, r * 1.08, r * 1.0, r][:len(P)], 8), k=0.12)
    for s in (-1, 1):  # gristle joining the false ribs to the breastbone
        P = [p for q, i, p in arch if q == s]
        f.add(_limb([T.p((s * 0.4, 0.6, ster(0.0)))] + P, [0.62] * (len(P) + 1), 6), k=0.18)
    ys = np.linspace(-9.4, 1.2, 7)
    f.add(_limb([T.p((0, y, ster(y) + (0.9 if j == 0 else 0))) for j, y in enumerate(ys)], [0.8, 0.95, 0.95, 0.9, 0.85, 0.75, 0.55], 5), k=0.2)
    for y in ys[1:-1]:  # segments and keel of the breastbone
        f.add(T.ell((0, y, ster(y) - 0.35), (0.6, 0.62, 0.95)), k=0.15)


def _girdles(f):
    pick = config.fdm_pick
    for s in (-1, 1):
        # shoulder blade: a long triangle with a raised spine, lying on the ribs
        a, b = T.p((s * 3.3, -4.0, 0.9)), T.p((s * 4.9, -9.0, -5.0))
        d = _n(b - a)
        nr = _n(np.cross(d, T.R @ A(0, 1.0, 0.75)) * s)
        nr = nr if nr[0] * s > 0 else -nr
        wd = np.cross(nr, d)  # across the blade
        wd = wd if wd[1] > 0 else -wd
        f.add(FlatCone(a, b, 2.5, 0.9, pick(1.05, 1.3), side=wd, rr=0.35), k=0.2)
        f.add(_limb([a - d * 1.2 + wd * 1.7, a - d * 1.9, a - d * 1.0 - wd * 1.8], [0.5, 0.6, 0.5], 5), k=0.2)
        f.add(_limb([a + nr * 0.4 - d * 1.2, a * 0.5 + b * 0.5 + nr * 0.95, b * 0.85 + a * 0.15 + nr * 0.5], [0.35, 0.5, 0.4], 6), k=0.15)
        f.sub(_limb([a + nr * 0.95 + wd * 1.1, a * 0.45 + b * 0.55 + nr * 0.95 + wd * 0.7], [0.55, 0.3], 4), k=0.25)
        f.sub(_limb([a + nr * 0.95 - wd * 1.1, a * 0.45 + b * 0.55 + nr * 0.95 - wd * 0.75], [0.5, 0.25], 4), k=0.25)
        f.add(Sphere(b, 1.05), k=0.3)
        f.add(_limb([a - d * 0.4, T.p((0, -3.6, 1.0))], [0.7, 0.8], 3), k=0.2)  # holds the blade to the withers
        f.add(_limb([b - d * 1.8, T.p((s * 1.8, -7.0, -4.6))], [0.6, 0.6], 3), k=0.2)
        # pelvis: flared wing, crest, seat bone, floor
        hip = T.p((s * 2.9, 10.0, -2.9))
        f.add(_limb([T.p((s * 0.9, 7.8, 0.9)), T.p((s * 2.7, 6.6, 0.75)), T.p((s * 4.3, 6.4, -1.2))], [0.72, 0.85, 0.95], 6), k=0.2)
        f.add(FlatCone(T.p((s * 2.5, 7.1, -0.1)), hip, 1.7, 0.85, pick(1.1, 1.3), side=T.R @ A(s * 0.8, 0.0, -0.75), rr=0.35), k=0.35)
        f.add(_limb([hip, T.p((s * 2.5, 12.2, -3.0)), T.p((s * 2.3, 14.2, -2.3))], [1.05, 0.72, 1.0], 6), k=0.25)
        f.add(_limb([hip, T.p((s * 1.4, 10.6, -4.4)), T.p((0, 10.8, -4.7))], [0.95, 0.7, 0.75], 5), k=0.25)
        f.add(_limb([T.p((s * 2.3, 14.0, -2.7)), T.p((s * 0.9, 12.6, -4.3)), T.p((0, 11.2, -4.7))], [0.75, 0.65, 0.7], 5), k=0.25)
        f.add(Sphere(hip, 1.35), k=0.25)


# ------------------------------------------------------------------ legs
def _foreleg(f, s, kn, fl, sole, toe):
    sh, el = T.p((s * 4.8, -9.3, -5.7)), T.p((s * 4.5, -5.4, -8.2))
    _bone(f, sh, el, 0.95, 1.25, 1.25)
    d = _n(kn - el)
    back = _n(el - sh)
    f.add(_limb([el + d * 0.7, el - d * 0.8 + back * 0.4, el - d * 1.8 + A(0, 0.6, 0.5)], [0.85, 0.7, 0.62], 5), k=0.2)  # point of the elbow
    f.add(_limb([el, T.p((s * 2.6, -4.8, -7.4))], [0.8, 0.6], 3), k=0.2)  # tie to the ribs
    _bone(f, el, kn, 0.82, 1.35, 1.35, bow=_n(np.cross(d, (1.0, 0, 0))) * 0.15)
    e = _n(fl - kn)
    f.add(Ellipsoid(kn + e * 0.4, (1.25, 1.15, 0.75), axes(e)), k=0.12)  # carpal bones, two rows
    f.add(Sphere(kn + e * 0.2 + _n(np.cross(e, (1.0, 0, 0))) * -1.0, 0.62), k=0.2)
    _cannon(f, kn + e * 0.7, fl, sole, toe)


def _cannon(f, a, fl, sole, toe):
    d = _n(fl - a)
    t = _n(A(toe) - d * (d @ A(toe)))
    _bone(f, a, fl, 0.72, 1.3, 1.45)
    for x in (-1, 1):  # splint bones
        f.add(_limb([a + A(x * 0.6, 0, 0) - t * 0.55 + d * 0.3, a * 0.35 + fl * 0.65 + A(x * 0.5, 0, 0) - t * 0.5], [0.45, 0.32], 4), k=0.1)
        f.add(Sphere(fl + A(x * 0.55, 0, 0) - t * 0.95, 0.5), k=0.15)  # sesamoids
    q = fl * 0.42 + sole * 0.58
    f.add(_limb([fl, fl * 0.6 + q * 0.4, q], [0.95, 0.75, 1.0], 6), k=0.12)
    _hoof(f, q, sole, toe)


def _hindleg(f, s, st, ho, fl, sole, toe=(0, -1.0, 0)):
    hip = T.p((s * 3.3, 10.0, -3.1))
    _bone(f, hip, st, 1.05, 1.25, 1.2, bow=A(0, -0.25, 0.1))
    f.add(Ellipsoid(hip + _n(st - hip) * 1.6 + A(s * 0.9, 0.7, 0), (0.7, 0.8, 1.0)), k=0.25)  # trochanter
    f.add(Ellipsoid(st + A(0, -1.35, 0.35), (0.85, 0.62, 1.0)), k=0.18)  # kneecap
    d = _n(ho - st)
    f.add(_limb([st + d * 0.6 + A(0, -0.9, -0.5), st + d * 2.6 + A(0, -0.35, -0.3)], [0.7, 0.45], 4), k=0.2)  # shin crest
    _bone(f, st, ho, 0.88, 1.35, 1.2)
    e = _n(fl - ho)
    f.add(_limb([ho + e * 1.1 + A(0, 0.4, 0), ho + A(0, 1.0, 0.3), ho - e * 1.7 + A(0, 1.5, 0.2)], [0.85, 0.75, 0.85], 5), k=0.15)  # point of the hock
    f.add(Ellipsoid(ho + e * 0.8, (1.2, 1.2, 0.8), axes(e)), k=0.12)
    _cannon(f, ho + e * 1.2, fl, sole, toe)


# ------------------------------------------------------------------ head
def _head(f):
    pick = config.fdm_pick
    L = HD
    J = Local(L.p((0, -1.5, -0.8)), L.R @ rot_matrix(JAW, 0, 0), L.s)
    lb = lambda F, P, q, n=6: _limb([F.p(v) for v in P], [v * F.s for v in q], n)  # noqa: E731
    ops = [("add", L.ell((0, -1.3, 0.35), (1.45, 1.9, 1.35)), 0.3),
           ("add", lb(L, [(0, -2.4, 0.25), (0, -5.0, 0.0), (0, -7.4, -0.35), (0, -9.0, -0.8)], [1.45, 1.2, 0.85, 0.72]), 0.4),
           ("add", L.ell((0, -4.9, -0.85), (1.2, 2.2, 0.95)), 0.35),
           ("add", L.ell((0, 0.2, 0.1), (1.0, 0.7, 0.9)), 0.3)]
    for s in (-1, 1):
        ops += [("sub", L.ell((s * 1.55, -1.2, 0.5), (0.5, 0.95, 0.7)), 0.25),  # temple
                ("sub", L.ell((s * 1.5, -5.7, 0.05), (0.42, 1.7, 0.42)), 0.35),  # hollow above the cheek teeth
                ("add", lb(L, [(s * 1.05, -6.0, -0.5), (s * 1.45, -4.4, -0.45), (s * 1.9, -3.0, -0.45), (s * 1.95, -1.9, -0.3), (s * 1.45, -0.8, -0.3)],
                           [0.3, 0.4, 0.42, 0.4, 0.4]), 0.18),  # cheekbone
                ("add", lb(L, [(s * 1.15, -3.95, 0.7), (s * 1.35, -3.1, 1.25), (s * 1.6, -2.3, 1.05), (s * 1.95, -1.95, 0.2)], [0.35, 0.42, 0.4, 0.36]), 0.15),  # rim
                ("sub", L.ell((s * 1.75, -2.95, 0.42), (0.95, 0.72, 0.68)), 0.1),
                ("sub", L.ell((s * 0.62, -8.2, -0.3), (0.42, 1.1, 0.42), rot_matrix(12, 0, 0)), 0.12)]  # nostril opening
    ops += [("add", lb(L, [(0, -5.4, 0.75), (0, -7.2, 0.42), (0, -8.6, 0.05)], [0.62, 0.5, pick(0.32, 0.45)]), 0.15),  # nasal beak
            ("add", L.ell((0, -9.3, -1.0), (0.95, 0.75, 0.6)), 0.25)]
    # lower jaw: deep cheek plates, bars meeting at the chin
    for s in (-1, 1):
        ops += [("add", lb(J, [(s * 1.35, 0.1, 0.1), (s * 1.35, 0.35, -1.2), (s * 1.25, -0.3, -2.4)], [0.5, 0.6, 0.7]), 0.2),
                ("add", J.ell((s * 1.25, -1.2, -1.75), (0.48, 1.7, 1.25)), 0.3),
                ("add", lb(J, [(s * 1.2, -1.6, -1.9), (s * 0.95, -4.4, -1.75), (s * 0.6, -6.4, -1.35), (s * 0.3, -7.6, -1.05)], [0.8, 0.68, 0.6, 0.62]), 0.2)]
    ops.append(("add", J.ell((0, -7.7, -0.95), (0.9, 0.85, 0.5)), 0.25))
    f.apply_ops(ops)
    r = pick(0.2, 0.3)
    for s in (-1, 1):
        for i in range(pick(6, 4)):  # cheek teeth
            y = -3.6 - pick(0.56, 0.85) * i
            f.add(L.box((s * (1.0 - 0.03 * i), y, -1.75), (0.34, pick(0.25, 0.36), 0.5), 0.08), k=0.05)
            f.add(J.box((s * (1.0 - 0.03 * i), y + 1.6, -1.05), (0.34, pick(0.25, 0.36), 0.5), 0.08), k=0.05)
        f.add(L.cone((s * 0.72, -8.4, -1.2), (s * 0.72, -8.45, -1.75), r, r * 0.7), k=0.05)  # tushes
    for x in pick((-0.7, -0.42, -0.14, 0.14, 0.42, 0.7), (-0.6, 0.0, 0.6)):
        y = 0.55 * x * x
        f.add(L.cone((x, -9.75 + y, -1.2), (x, -10.0 + y, -2.0), r * 1.1), k=0.04)
        f.add(J.cone((x, -8.2 + y, -0.8), (x, -8.55 + y, -0.05), r * 1.1), k=0.04)
    if not config.FDM:  # crack across the cheek and sutures of the brow
        f.sub(lb(L, [(0.95, -4.4, 0.95), (1.15, -5.0, 0.55), (1.0, -5.5, 0.6), (1.1, -6.2, 0.2)], [0.12, 0.16, 0.13, 0.05], 3), k=0.04)
    # chanfron: plate down the face with a flared brow, central ridge, rivets and a spike
    t = pick(0.7, 1.0)
    f.add(FlatCone(L.p((0, -1.7, 1.75)), L.p((0, -6.6, 0.98)), 1.4 * L.s, 0.78 * L.s, t, side=L.R @ A(1.0, 0, 0), rr=0.2), k=0.06)
    f.add(lb(L, [(0, -0.7, 2.0), (0, -3.0, 2.0), (0, -7.0, 1.2)], [0.35, 0.36, 0.3], 4), k=0.12)
    f.add(lb(L, [(-1.25, -1.2, 1.55), (-0.7, -0.5, 1.95), (0, -0.3, 2.1), (0.7, -0.5, 1.95), (1.25, -1.2, 1.55)], [0.36] * 5, 5), k=0.08)
    f.add(L.cone((0, -2.5, 1.9), (0, -3.9, 4.6), 0.62, pick(0.3, 0.46)), k=0.12)
    f.add(Torus(L.p((0, -2.65, 2.2)), L.R @ A(0, -0.45, 0.88), 0.62, 0.24), k=0.06)
    for y, w in ((-1.9, 1.12), (-4.2, 0.85), (-6.3, 0.6)):
        for s in (-1, 1):
            f.add(L.sphere((s * w, y, 1.75 - 0.155 * (-1.7 - y) + 0.36), pick(0.27, 0.34)), k=0.04)
    # bit ring and reins, the loose one blown back over the neck
    rr = pick(0.36, 0.56)
    for s in (-1, 1):
        c = L.p((s * 1.25, -6.9, -1.35))
        f.add(Torus(c, L.R @ A(1.0, 0, 0.0), 0.72, pick(0.32, 0.46)), k=0.06)
        f.add(L.cone((s * 1.25, -6.6, -0.9), (s * 0.7, -6.8, -0.7), 0.35), k=0.1)
        f.add(lb(L, [(s * 1.25, -6.7, -0.75), (s * 1.75, -4.4, -0.6), (s * 1.9, -1.6, -0.9), (s * 1.3, -0.1, 0.5), (0, 0.15, 1.35)], [pick(0.34, 0.5)] * 5, 6), k=0.06)  # cheek strap
    c = L.p((1.3, -6.6, -1.9))
    f.add(rod([c, A(5.0, -16.6, 25.4), A(5.0, -12.2, 25.0), A(3.7, -8.2, 27.0), SADDLE.p((1.4, -3.5, 1.8))], [rr] * 5, 8), k=0.06)


def _crinet(f, sp, u):
    """Lames of plate over the crest of the neck; the lower ones have fallen away."""
    n = 5
    for i in range(n):
        q = u[-1] - 1.9 - 1.75 * i
        c, t = sp(q), _n(sp(q, 1))
        side = _n(A(1.0, 0, 0) - t * t[0])
        back = np.cross(side, t)
        back = back if back[1] > 0 else -back
        r = 2.15 + 0.14 * i
        w = math.radians(78 - 6 * (i % 2))

        def fn(U, V):
            a = (2 * U - 1) * w
            z = (V - 0.5) * 1.9
            rr = r + 0.42 * (0.5 - V) + 0.35 * np.exp(-(a / 0.16) ** 2)
            return tuple(c[j] + side[j] * np.sin(a) * rr + back[j] * np.cos(a) * rr + t[j] * z for j in range(3))
        f.add(Sheet(fn, config.fdm_pick(0.36, 0.56), 9.0), k=0.05)
        for s in (-1, 1):
            a = s * w * 0.82
            f.add(Sphere(c + side * math.sin(a) * (r + 0.4) + back * math.cos(a) * (r + 0.4), config.fdm_pick(0.34, 0.42)), k=0.04)


# ------------------------------------------------------------------ saddle, cloth, tail
def _saddle(f):
    pick = config.fdm_pick
    L = SADDLE
    f.add(L.ell((0, 0.2, -0.5), (1.5, 3.4, 1.4)), k=0.3)  # tree, down on the backbone

    def seat(U, V):
        x, y = (2 * U - 1), (2 * V - 1)
        a = x * 1.25
        X, Y, Z = 4.1 * np.sin(a), 3.3 * y + 0.0 * x, 1.0 * y * y + 0.4 - 4.0 * (1 - np.cos(a)) * 1.05
        return [L.c[j] + L.R[j, 0] * X + L.R[j, 1] * Y + L.R[j, 2] * Z for j in range(3)]
    f.add(Sheet(seat, pick(0.5, 0.65), 12.0), k=0.2)
    for y, h, w, lean in ((-3.2, 3.1, 2.2, -0.5), (3.2, 3.5, 2.9, 0.9)):  # pommel and cantle, with rolled edges
        f.add(FlatCone(L.p((0, y, 0.0)), L.p((0, y + lean * 0.7, h - w * 0.75)), w, w * 0.85, pick(1.0, 1.2), side=L.R @ A(1.0, 0, 0), rr=0.3), k=0.25)
        P = [L.p((w * math.cos(a) * 0.98, y + lean * (0.4 + 0.5 * math.sin(a)), h - w * 0.75 + w * 0.85 * math.sin(a))) for a in np.linspace(-0.35, math.pi + 0.35, 9)]
        f.add(_limb(P, [0.5] * 9, 4), k=0.1)
        for a in (0.5, 1.2, 1.94, 2.64):
            f.add(Sphere(L.p((w * 0.62 * math.cos(a), y + lean * 0.6 + (0.62 if y > 0 else -0.62), h - w * 0.75 + w * 0.55 * math.sin(a))), pick(0.3, 0.38)), k=0.05)
    f.add(L.ell((0, -3.9, 2.9), (0.75, 0.75, 0.75)), k=0.15)
    f.sub(_limb([L.p(q) for q in ((-1.8, 4.6, 3.8), (-1.1, 4.0, 2.4), (-1.5, 3.8, 1.4))], [0.5, 0.3, 0.12], 3), k=0.05)  # sword cut in the cantle
    # girth under the breastbone
    r = pick(0.42, 0.58)
    for s in (-1, 1):
        f.add(_limb([L.p((s * 3.6, -0.6, -2.4)), T.p((s * 5.0, 0.0, -3.6)), T.p((s * 4.8, 0.2, -6.6)), T.p((s * 2.6, 0.2, -8.7)), T.p((0, 0.0, -9.3))], [r * 1.25] * 5, 7), k=0.1)
    # stirrup leather, pulled back by the rider's foot
    f.add(_limb([L.p((3.6, 0.2, -2.2)), L.p((5.4, 0.8, -4.6)), STIRRUP + A(0, 0, 1.9)], [r * 1.3, r * 1.2, r * 1.2], 5), k=0.1)
    # empty stirrup on the other side, swung forward
    c = A(-6.3, -2.4, 14.0)
    f.add(_limb([L.p((-3.6, 0.0, -2.2)), L.p((-5.3, -0.8, -4.6)), c + A(0, 0, 1.5)], [r * 1.2] * 3, 5), k=0.1)
    _stirrup(f, c, A(1.0, 0.3, 0))


def _stirrup(f, c, n, s=1.0):
    n = _n(n)
    e = np.cross(A(0, 0, 1.0), n)
    r = config.fdm_pick(0.4, 0.56)
    P = [c + e * x * s + A(0, 0, z * s) for x, z in ((0, 1.6), (-0.95, 0.9), (-1.3, -0.4), (-1.15, -1.3), (1.15, -1.3), (1.3, -0.4), (0.95, 0.9), (0, 1.6))]
    for a, b in zip(P[:-1], P[1:]):
        f.add(Cone(a, b, r), k=0.05)
    f.add(Cone(P[3], P[4], r * 1.25), k=0.05)


def _rags(f, sp):
    """What is left of the caparison, streaming from the croup, and the tail."""
    pick = config.fdm_pick
    top = [T.p((0.9, 4.2, 2.2)), T.p((0.6, 6.4, 2.5)), T.p((0.2, 8.8, 2.2)), T.p((0, 11.0, 1.4))]
    mid = [T.p((-4.9, 4.0, -0.6)), T.p((-5.2, 6.4, -0.6)), T.p((-5.2, 9.2, -0.8)), T.p((-4.4, 12.2, -1.2))]
    bot = [A(-7.4, 4.6, 11.4), A(-8.0, 8.4, 9.8), A(-8.6, 12.4, 10.2), A(-8.4, 16.4, 12.0)]
    f.add(cloth(top, mid, wave=0.4, n=3, rag=0.0, belly=1.2, out=T.R @ A(-0.5, 0, 1.0), size=11.0, half=pick(0.42, 0.6)), k=0.12)
    f.add(cloth(mid, bot, wave=0.95, n=3, rag=2.6, seed=1.3, belly=0.8, out=(-1, 0.1, 0.25), size=13.0, half=pick(0.42, 0.6)), k=0.12)
    f.add(_limb([p + T.R @ A(0, 0, 0.35) for p in top], [pick(0.4, 0.55)] * 4, 5), k=0.1)
    # tail: small vertebrae in a plume of dead hair
    P = [COL[0], A(0.2, 14.6, 18.7), A(0.6, 17.6, 18.0), A(1.2, 20.0, 15.4), A(1.5, 21.6, 11.8)]
    f.add(_limb(P, [0.9, 0.8, 0.72, 0.62, 0.5], 7), k=0.2)
    C = CubicSpline(range(5), A(P))
    for v in np.linspace(0.2, 2.9, 11):
        f.add(Ellipsoid(C(v), (1.05 - 0.12 * v, 1.05 - 0.12 * v, 0.42), axes(C(v, 1))), k=0.1)
    for i, (dx, dz, e) in enumerate(((-1.3, 0.2, 9.4), (1.2, 0.5, 8.2), (-0.5, 1.1, 10.8), (0.7, -1.0, 7.2), (0.0, 0.1, 6.0))):
        a = C(1.9 + 0.12 * i)
        b = A(1.0 + dx * 1.2, 20.6 + 0.5 * math.sin(2.1 * i), 14.4 + dz)
        f.add(rod([a, b, A(1.4 + dx * 1.7, 21.9, e + 2.0), A(1.2 + dx * 1.5, 20.9, e)], [0.62, 0.7, 0.52, 0.3], 8), k=0.2)


# ------------------------------------------------------------------ rider
def _rider(f):
    """The knight: on his back behind his horse, one foot in the stirrup, his arms trailing, the sword under one hand."""
    pick = config.fdm_pick
    _stirrup(f, STIRRUP, A(1.0, 0.25, 0), 1.05)
    an, kn, hp = STIRRUP + A(0.3, 0.6, -0.3), A(9.9, 4.2, 8.2), A(11.0, 9.0, 4.2)
    r = pick(0.6, 0.72)
    f.add(_limb([an + A(0, 0.5, -0.5), an + A(-0.1, -0.7, 0.1), an + A(-0.2, -2.3, 0.6), an + A(-0.2, -3.4, 0.6)], [0.85, 0.75, 0.68, pick(0.35, 0.52)], 6), k=0.1)  # sabaton
    _bone(f, an, kn, r, 1.25, 1.35)
    f.add(_limb([an * 0.75 + kn * 0.25 + A(-0.2, -0.3, 0.2), kn * 0.8 + an * 0.2 + A(-0.2, -0.3, 0.2)], [0.75, 0.9], 4), k=0.2)  # greave
    _bone(f, kn, hp, r * 1.1, 1.3, 1.2)
    f.add(Ellipsoid(kn + A(0.2, -0.6, 0.5), (1.15, 0.8, 1.15)), k=0.12)  # poleyn
    # torso in a dented breastplate over a torn mail skirt
    P = Local(A(11.0, 13.6, 2.9), rot_matrix(0, 0, 16) @ rot_matrix(-82, 0, 0))  # local z to the head, -y up
    f.add(P.ell((0, 0, 0.4), (2.6, 1.9, 3.0)), k=0.2)
    f.add(P.ell((0, -0.5, 1.1), (2.3, 1.9, 2.0)), k=0.2)
    f.add(_limb([P.p((0, -2.3, 2.8)), P.p((0, -2.55, 0.8)), P.p((0, -1.9, -1.8))], [0.3, 0.42, 0.3], 5), k=0.25)
    for z, q in ((-2.2, 2.4), (-3.2, 2.7)):  # fauld
        f.add(P.ell((0, 0, z), (q, 1.75, 0.75)), k=0.05)
    f.add(P.ell((0, 0.2, -4.2), (2.8, 1.7, 1.0)), k=0.15)
    f.add(_limb([P.p((-1.3, -1.6, 3.1)), P.p((0, -1.9, 2.9)), P.p((1.3, -1.6, 3.1))], [0.38] * 3, 5), k=0.08)
    f.sub(_limb([P.p((0.7, -2.9, 1.7)), P.p((1.5, -2.6, 0.6))], [0.45, 0.25], 3), k=0.05)  # lance hole
    # free leg, thrown out
    h2, k2, a2 = P.p((1.6, 0.2, -4.4)) + A(0.6, 0, 0), A(17.6, 5.6, 3.6), A(19.6, 0.4, 1.2)
    _bone(f, h2, k2, r * 1.1, 1.2, 1.3)
    _bone(f, k2, a2, r, 1.3, 1.2)
    f.add(Ellipsoid(k2 + A(0.2, 0, 0.6), (1.1, 1.1, 0.8)), k=0.12)
    f.add(_limb([a2, a2 + A(0.4, -1.0, 0.7), a2 + A(0.9, -1.6, 1.9)], [0.8, 0.72, 0.5], 5), k=0.12)
    # arms
    for s, el, wr in ((1, A(16.4, 15.4, 1.2), A(19.0, 11.0, 1.1)), (-1, A(5.2, 13.8, 1.2), A(1.0, 16.0, 1.0))):
        sh = P.p((s * 2.5, 0.2, 2.2))
        f.add(Ellipsoid(sh + A(s * 0.2, 0, 0.3), (1.35, 1.35, 1.15)), k=0.1)
        f.add(Torus(sh + A(s * 0.2, 0, 0.3), _n(el - sh), 1.2, 0.34), k=0.08)
        _bone(f, sh, el, r * 0.95, 1.2, 1.25)
        _bone(f, el, wr, r * 0.9, 1.25, 1.1)
        d = _n(wr - el)
        w = np.cross(d, A(0, 0, 1.0))
        f.add(Ellipsoid(wr + d * 0.7, (0.95, 0.85, 0.6), np.stack([d, w, A(0, 0, 1.0)], 1)), k=0.15)
        for i in range(pick(4, 3)):
            x = (i - 1.35) * pick(0.52, 0.75)
            b = wr + d * 1.2 + w * x
            f.add(_limb([b, b + d * 1.0 + A(0, 0, 0.25), b + d * 1.8 + w * x * 0.3 - A(0, 0, 0.35)], [pick(0.34, 0.5)] * 3, 4), k=0.05)
    # sword under the outflung hand, its blade lying along the edge of the base
    g, d = A(20.1, 8.0, 0.8), _n(A(0.1, -1.0, 0.0))
    w = np.cross(d, A(0, 0, 1.0))
    f.add(FlatCone(g, g + d * 10.0, 0.95, pick(0.5, 0.6), pick(0.75, 1.1), side=w, rr=0.2), k=0.05)
    f.add(Cone(g - d * 3.0, g, pick(0.45, 0.58)), k=0.06)
    f.add(_limb([g + w * 1.9 + d * 0.3, g, g - w * 1.9 + d * 0.3], [pick(0.45, 0.58)] * 3, 4), k=0.08)
    f.add(Sphere(g - d * 3.5, 0.75), k=0.08)
    # skull, thrown back
    n = P.p((0, 0.2, 3.6))
    c = n + (P.R @ A(0, 0, 1.0)) * 2.6 + A(0, 0, -0.3)
    f.add(_limb([n - (P.R @ A(0, 0, 0.6)), c], [0.95, 0.9], 3), k=0.2)
    F = _n(A(-0.45, 0.25, 0.75))
    z = _n(A(-0.2, 1.0, 0.0) - F * (F @ A(-0.2, 1.0, 0.0)))
    _skull(f, Local(c + A(0, 0, 0.5), np.stack([np.cross(-F, z), -F, z], 1), 0.92))


# ------------------------------------------------------------------ barricade and ground
def _timber(f, a, b, ra, rb, seed, point=None, broken=None, k=0.08):
    """Rough pole from a to b with bark furrows; `point`: sharpened length at b; `broken`: torn end at b."""
    a, b = A(a), A(b)
    d = _n(b - a)
    L = float(np.linalg.norm(b - a))
    M = axes(d)
    amp = config.fdm_pick(0.1, 0.06)

    def fn(X, Y, Z):
        q = (X - a[0], Y - a[1], Z - a[2])
        x, y, z = (M[0, i] * q[0] + M[1, i] * q[1] + M[2, i] * q[2] for i in range(3))
        w = np.arctan2(y, x)
        r = np.interp(z, (0, L), (ra, rb)) if not point else np.interp(z, (0, L - point, L), (ra, rb, config.fdm_pick(0.28, 0.42)))
        r = r + amp * np.sin(7 * w + 0.5 * np.sin(0.9 * z + seed)) * (1 if not point else np.clip((L - point - z) / 0.4, 0, 1))
        if point:  # hewn facets
            r = r - 0.1 * np.clip((z - L + point) / 0.5, 0, 1) * np.abs(np.sin(2.5 * w))
        end = z - L
        if broken:
            end = z - L - broken * (0.6 * np.sin(3 * w + seed) * np.sin(5 * w + 2 * seed) + 0.25 * np.sin(9 * w)) * np.clip(np.sqrt(x * x + y * y) / 0.9, 0, 1)
        return smax(np.sqrt(x * x + y * y) - r, np.maximum(end * 0.45, -z), 0.1) * 0.85
    m = max(ra, rb) + (broken or 0) + 0.4
    f.add(Func(fn, np.minimum(a, b) - m, np.maximum(a, b) + m), k=k)


def _lash(f, c, d, r, turns=3):
    q = config.fdm_pick(0.34, 0.5)
    for j in range(turns):
        f.add(Torus(A(c) + _n(d) * (j - (turns - 1) / 2) * q * 1.7, d, r + 0.05, q), k=0.05)


def _barricade(f):
    pick = config.fdm_pick
    _timber(f, *STAKE, 1.15, 0.95, 0.4, point=5.0)
    # beam, snapped under the striking hoof
    _timber(f, (15.6, -13.6, 4.8), (-4.9, -19.0, 4.0), 1.3, 1.2, 1.7, broken=1.3)
    _timber(f, (-16.6, -14.0, 2.9), (-5.6, -19.0, 1.5), 1.25, 1.2, 2.9, broken=1.4)
    for a, b, q in (((13.6, -18.2, -0.4), (12.4, -9.4, 12.4), 0.4), ((9.4, -9.8, -0.4), (12.6, -17.6, 9.6), 2.2), ((6.4, -19.8, -0.4), (6.9, -11.4, 9.8), 5.2)):
        _timber(f, a, b, 1.0, 0.9, q, point=3.6)
    _timber(f, (-11.0, -20.0, -0.4), (-12.6, -10.8, 7.6), 1.0, 0.9, 3.3, point=3.4)
    _timber(f, (-14.6, -10.0, -0.4), (-12.4, -17.4, 6.6), 1.0, 0.95, 6.1, broken=0.9)
    u = _n(A(-20.5, -5.4, -0.8))
    for x in (11.6, 6.4, 1.6):
        c = A(15.6, -13.6, 4.8) + u * (15.6 - x) / -u[0]
        _lash(f, c, u, 1.3)
    v = _n(A(11.0, -5.0, -1.4))
    _lash(f, A(-16.6, -14.0, 2.9) + v * 4.0, v, 1.27)


def _field_things(f, rng):
    pick = config.fdm_pick
    for x, y in ((4.0, 1.0), (-5.2, 4.6), (-10.0, 14.0), (-14.0, 4.0)):  # hoof prints
        z = lay(f, x, y, 0, 3.0)[2]
        f.sub(Ellipsoid(A(x, y, z + 0.25), (1.6, 1.8, 0.75)), k=0.12)
        f.add(_limb([A(x + 1.9 * math.cos(a), y + 2.1 * math.sin(a), z + 0.05) for a in np.linspace(-2.6, 0.2, 6) + 1.2], [0.35, 0.5, 0.45, 0.55, 0.4, 0.3], 4), k=0.3)
    # clods thrown up round the hind hooves
    for x, y in ((4.0, 9.6), (-4.4, 14.8)):
        for i in range(9):
            a = 2 * math.pi * i / 9 + 0.3
            q = rng.uniform(0.6, 1.1)
            f.add(Ellipsoid(A(x + 2.3 * math.cos(a), y + 0.3 + 2.3 * math.sin(a), 0.35), (q * 1.1, q, q * 0.9)), k=0.25)
    # arrows in the ground and in the saddle
    for a, d, L in ((A(-17.6, 8.4, -0.2), A(0.25, 0.45, 1.0), 9.0), (A(-14.6, 11.4, -0.2), A(-0.1, 0.5, 1.0), 8.0), (SADDLE.p((-2.4, 1.6, -0.8)), A(-0.65, 0.55, 0.9), 7.0)):
        _arrow(f, a, _n(d), L)
    # splinters, stones, a lost kettle helm
    for i in range(12):
        a = rng.uniform(0, 2 * math.pi)
        c = A(-5.0, -17.6, 0) + A(math.cos(a) * 4.5, math.sin(a) * 2.8, 0)
        if math.hypot(c[0], c[1]) > 22:
            continue
        w = rng.uniform(0, math.pi)
        d = A(math.cos(w), math.sin(w), rng.uniform(-0.05, 0.25)) * rng.uniform(0.8, 1.6)
        c = lay(f, c[0], c[1], 0.15, 1.5)
        f.add(_limb([c - d, c + d], [pick(0.5, 0.6), pick(0.32, 0.5)], 2), k=0.08)
    for x, y, r in ((-20.0, -2.0, 1.4), (-18.6, -4.4, 0.9), (-9.0, 20.0, 1.2), (18.8, -8.0, 1.2), (20.6, -5.6, 0.8), (1.8, -21.8, 0.9), (-11.4, 8.4, 0.8)):
        f.add(Ellipsoid(A(x, y, 0.3), (r * 1.25, r, r * 0.8), rot_matrix(8, 10, 40 * x)), k=0.12)
    H = Local(A(-14.6, -3.2, 1.0), rot_matrix(-14, 12, 20))
    f.add(H.ell((0, 0, 0.3), (2.0, 2.2, 2.1)), k=0.0)
    f.add(H.ell((0, 0, 0.1), (3.3, 3.5, pick(0.5, 0.62))), k=0.2)
    f.add(Torus(H.p((0, 0, 0.1)), H.R[:, 2], 3.2, pick(0.36, 0.52)), k=0.06)
    f.add(_limb([H.p((0, 2.1, 0.7)), H.p((0, 1.3, 2.05)), H.p((0, 0, 2.5)), H.p((0, -1.3, 2.05)), H.p((0, -2.1, 0.7))], [0.34] * 5, 6), k=0.1)


def _arrow(f, a, d, L):
    r = config.fdm_pick(0.42, 0.58)
    f.add(Cone(a, a + d * L, r), k=0.08)
    u = axes(d)
    for i in range(3):
        w = 2 * math.pi * i / 3 + 0.4
        o = u[:, 0] * math.cos(w) + u[:, 1] * math.sin(w)
        f.add(FlatCone(a + d * (L - 2.6) + o * 0.45, a + d * (L - 0.5) + o * 0.6, 0.65, 0.62, config.fdm_pick(0.68, 1.1), side=o, rr=0.15), k=0.06)


def build(seed=1571):
    global HEAD_TOP
    D = META["diam"]
    R = base_dims(D)[0]
    rng = np.random.default_rng(seed)
    f = new_field(D, 42.0, config.fdm_pick(0.115, 0.13))
    f.add(ground(R, "earth", seed, relief=1.25), k=0.0)
    _field_things(f, rng)
    _barricade(f)
    _ribs(f)
    sp, u = _column(f)
    _girdles(f)
    _foreleg(f, 1, A(5.2, -15.4, 20.8), A(5.6, -17.6, 15.6), A(5.6, -14.8, 13.2), (0, -0.7, -0.8))
    _foreleg(f, -1, A(-4.1, -14.9, 14.8), A(-4.3, -17.8, 9.9), A(-4.3, -19.3, 5.2), (0, -1.0, 0.2))
    _hindleg(f, 1, A(4.3, 4.6, 11.2), A(4.0, 11.8, 8.6), A(4.0, 10.9, 3.5), A(4.0, 9.4, 0.15))
    _hindleg(f, -1, A(-4.2, 5.8, 10.6), A(-4.2, 13.6, 9.6), A(-4.4, 16.0, 4.0), A(-4.4, 14.4, 0.15))
    _crinet(f, sp, u)
    _saddle(f)
    _rags(f, sp)
    _rider(f)
    _head(f)
    f.d -= config.fdm_pick(0.04, 0.09)
    HEAD_TOP = float(HD.p((0, -0.4, 2.3))[2])
    return finish(f, D, config.vox(0.015))


def measure_height(m):
    """Top of the skull above the base top (the spike of the chanfron excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/warhorse_skeleton.py",
#  "items": [
#   {"id": "detail:warhorse_skeleton", "name": "Warhorse Skeleton", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.7, "preview": "dnd-minis/previews/detail/warhorse_skeleton.jpg", "hp": 22, "armor_class": 13, "challenge": 0.5, "stat_block": "Warhorse Skeleton (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["undead"],
#     "damage": ["bludgeoning"],
#     "environment": ["any"],
#     "features": ["dragged rider", "horse skull", "ribcage", "rusted barding", "skeleton"],
#     "gear": ["barding", "chanfron", "saddle"],
#     "immunity": ["poison"],
#     "pose": ["rearing over a barricade, impaled on a stake"],
#     "race": ["warhorse skeleton"],
#     "role": ["mount"],
#     "vulnerability": ["bludgeoning"],
#     "weapons": ["hooves"]}}
#  ]}
# ///

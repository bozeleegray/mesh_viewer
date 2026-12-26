"""Saber-Toothed Tiger, Large, 50 mm base: a Smilodon that has climbed onto the skull of a mammoth and roars over it.

Detail pass, sculpted from scratch (it was the Lion's smooth body with the Lion's head and two thin teeth):
- Pose: forepaws up on the crown of the half-buried skull, the right one ahead of the left, the hind legs braced in the snow;
  the back slopes from high withers to low hips. The head is turned to its left with the jaws dropped wide.
- Head of its own, meshed on a finer grid: a long, deep muzzle, 7.5 mm sabers (flat, curved, standing in swollen
  gums), incisors, cheek teeth, a grooved tongue, stretched cheeks, wrinkled nose, scowling brow, ears laid back.
- Body: a bear's forequarters on a cat: shoulder blades, triceps, thick forearms and spread claws; ribs, a tucked belly,
  tendons at the hocks. A coat of layered locks, a ruff, hackles, chest and elbow fringes, a bobbed tail and an old scar.
- Base: the mammoth skull with twin-domed crown, high nasal opening, eye sockets and tusk sheaths; one tusk sweeps out and
  up past the cat, the other is snapped and its end lies in the snow; ribs and a run of the backbone, drifts, rocks and paw prints.
In FDM the locks, claws, teeth and sabers are thicker, the cheek teeth are one ridge, and incisors, whisker pits and wrinkles are left out.

Engraved HP 52 (SRD 5.1 Saber-Toothed Tiger).

Conventions: millimetres, Z up, z = 0 at the base top, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailed.bodyfur import LockFur
from detailed.canine import FlatCone, _basis, _n, _tip, fur_pass, paw_ops
from detailed.folk import Torus
from detailed.nemean_lion import _limb, _lock
from detailed.yokai_kit import ground, lay

META = {"name": "Saber-Toothed Tiger", "diam": 50.0, "size": "L", "height": 26.0, "color": (196, 152, 92)}
TAGS = {"category": "monster", "race": "saber-toothed tiger", "creature_type": "beast", "role": "predator",
        "weapons": ["bite", "claws"], "gear": ["bones"], "armor": "none",
        "features": ["sabers", "roar", "bobbed tail", "cheek ruff", "mammoth skull"],
        "pose": "forepaws up on a mammoth skull, roaring"}
TOP = None


def A(*v):
    return np.array(v, float)


HD = Local((1.5, -11.9, 27.6), rot_matrix(-4, 5, 30), 1.0)
JAW = 64.0  # gape, degrees


# ------------------------------------------------------------------ head
def _jaw(q):
    piv = A(0, 0.5, -1.5)
    return piv + rot_matrix(JAW, 0, 0) @ (A(*q) - piv)


def _saber(L, sx):
    """Upper canine: a flat, lens-shaped blade swept back in an even curve down to a point."""
    z = [-8.6, -7.6, -6.0, -4.0, -2.4, -1.0]
    yc = PchipInterpolator(z, [-5.05, -5.72, -6.35, -6.65, -6.6, -6.35])
    w = PchipInterpolator(z, [config.fdm_pick(0.2, 0.5), 0.56, 0.82, 0.98, 1.02, 0.95])
    t = PchipInterpolator(z, [config.fdm_pick(0.2, 0.5), config.fdm_pick(0.38, 0.55), 0.55, 0.6, 0.62, 0.6])

    def fn(X, Y, Z):
        d = (X - L.c[0], Y - L.c[1], Z - L.c[2])
        x, y, q = (sum(L.R[a, i] * d[a] for a in range(3)) for i in range(3))
        c = np.clip(q, z[0], z[-1])
        a, b, dz = (x - sx * (1.15 + 0.02 * (c + 1))) / t(c), (y - yc(c)) / w(c), q - c
        k0 = np.sqrt(a * a + b * b)
        k1 = np.sqrt((a / t(c)) ** 2 + (b / w(c)) ** 2) + 1e-6
        e = np.where(k0 < 0.2, (k0 - 1) * np.minimum(t(c), w(c)), k0 * (k0 - 1) / k1)
        return np.where(np.abs(dz) > 0, np.sqrt(np.maximum(e + 0.2, 0) ** 2 + dz * dz) - 0.2, e) * 0.85
    a, b = L.p((sx * 1.15, -5.0, -9.0)), L.p((sx * 1.15, -6.4, -0.8))
    return Func(fn, np.minimum(a, b) - 1.6, np.maximum(a, b) + 1.6)


def _head(f):
    """Head in millimetres in its own frame: -Y forward, x > 0 its left."""
    L, rf = HD, config.r_feature
    RJ = rot_matrix(JAW, 0, 0)
    E = L.ell
    J = lambda c, r, R=None: L.ell(_jaw(c), r, RJ if R is None else RJ @ R)  # noqa: E731
    lim = lambda pts, rs, n=4: _limb([L.p(p) for p in pts], rs, n)  # noqa: E731
    jl = lambda pts, rs, n=4: _limb([L.p(_jaw(p)) for p in pts], rs, n)  # noqa: E731
    ops = [("add", E((0, 1.2, 0.5), (2.9, 3.6, 2.7)), 0.0),
           ("add", E((0, 3.2, 2.3), (0.9, 2.4, 1.1)), 0.9),
           ("add", E((0, -1.7, 1.2), (2.3, 2.3, 1.5)), 0.9),
           ("add", E((0, -4.4, -0.05), (1.9, 3.0, 1.5)), 0.9),
           ("add", E((0, -4.7, 0.95), (1.05, 2.9, 0.85)), 0.6)]
    for sx in (-1, 1):
        ops += [("add", E((sx * 2.0, -0.7, -0.2), (1.1, 2.6, 1.0), rot_matrix(0, 0, sx * 12)), 1.1),  # cheek bone
                ("add", E((sx * 2.3, 1.4, -1.0), (1.45, 2.1, 2.2)), 1.0),  # jaw muscle
                ("add", E((sx * 1.15, -6.1, -0.6), (1.2, 1.5, 1.2)), 0.45),  # whisker pad
                ("add", lim([(sx * 0.55, -3.7, 1.75), (sx * 1.6, -3.1, 1.95), (sx * 2.6, -1.8, 1.5)], [0.42, 0.5, 0.35]), 0.6)]  # brow
    # lower jaw
    ops += [("add", jl([(0, 0.4, -2.2), (0, -2.0, -2.9)], [1.9, 1.3]), 0.8)]
    for sx in (-1, 1):
        ops.append(("add", jl([(sx * 2.0, 0.6, -1.7), (sx * 1.65, -2.2, -2.7), (sx * 1.1, -5.2, -2.85)], [1.35, 0.95, 0.85]), 0.5))
    ops += [("add", J((0, -5.7, -2.9), (1.35, 1.1, 1.15)), 0.5), ("add", J((0, -3.2, -3.2), (1.4, 2.7, 0.75)), 0.4)]
    f.apply_ops(ops)
    fur_pass(f, [], LockFur([], L.R @ A(0, 1.0, -0.25), 0.62, 1.7, 0.13, 71), quiet=[(L.p((0, -3.6, 0)), L.p((0, -7.0, 0)), 2.3), (L.p(_jaw((0, -3.0, -2.4))), L.p(_jaw((0, -6.0, -2.4))), 1.7)], band=0.5)
    # mouth: hollow the roof and the floor, leaving the gums standing
    f.sub(E((0, -3.6, -2.05), (1.25, 2.9, 0.95)), k=0.3)
    f.sub(J((0, -3.1, -1.75), (0.95, 2.6, 0.75)), k=0.3)
    f.sub(E((0, -1.8, -2.9), (1.3, 1.5, 1.5)), k=0.4)
    for sx in (-1, 1):  # the cheek stretched from lip to lip
        f.add(lim([(sx * 2.05, -1.9, -1.35), (sx * 2.1, -1.05, -2.4), _jaw((sx * 1.95, -1.6, -2.0))], [0.42, 0.5, 0.42]), k=0.35)
        f.add(lim([(sx * 1.85, -2.0, -1.4), (sx * 1.65, -4.2, -1.4), (sx * 1.45, -6.0, -1.6), (sx * 0.6, -7.2, -1.35), (0, -7.35, -1.0)],
                  [0.4, 0.42, 0.5, 0.42, 0.32]), k=0.16)  # upper lip
        f.add(jl([(sx * 1.85, -1.8, -2.0), (sx * 1.45, -3.6, -2.15), (sx * 1.1, -5.6, -2.15), (0, -6.5, -2.2)], [0.38, 0.36, 0.38, 0.34]), k=0.14)
    f.add(jl([(0, 0.0, -2.3), (0, -2.4, -2.0), (0, -4.2, -1.7), (0, -5.2, -1.15)], [0.85, 0.85, 0.75, 0.5]), k=0.12)  # tongue
    if not config.FDM:
        f.sub(jl([(0, -1.8, -1.1), (0, -4.4, -0.95)], [0.12, 0.12]), k=0.2)
    # nose
    f.add(E((0, -7.35, 0.35), (0.85, 0.6, 0.55)), k=0.18)
    f.add(lim([(-0.75, -7.3, 0.55), (0, -7.55, 0.72), (0.75, -7.3, 0.55)], [0.25, 0.28, 0.25]), k=0.12)
    for sx in (-1, 1):
        f.sub(lim([(sx * 0.32, -8.0, 0.3), (sx * 0.78, -7.75, 0.18)], [0.2, 0.15], 2), k=0.06)
    f.sub(lim([(0, -8.05, 0.0), (0, -7.75, -1.0)], [0.1, 0.1], 2), k=0.1)
    # wrinkles of the snarl, over the bridge and down beside the nose
    if not config.FDM:
        for i in range(4):
            y = -3.9 - 0.62 * i
            pts = [f.surface_point(L.p((0, y + 0.5, 0.0)), L.R @ _n(A(math.sin(a), -0.25 - 0.3 * abs(math.sin(a)), math.cos(a))), 4) for a in np.radians(np.linspace(-68, 68, 11))]
            f.sub(_limb([p for p in pts if p is not None], [0.13] * 2, 2), k=0.2)
    # eyes
    for sx in (-1, 1):
        f.sub(E((sx * 1.62, -3.35, 1.05), (0.95, 0.7, 0.62), rot_matrix(0, sx * -20, sx * 28)), k=0.2)
        e = A(sx * 1.5, -3.0, 1.0)
        f.add(L.sphere(e, 0.7), k=0.04)
        o, i_ = (sx * 2.25, -2.75, 1.25), (sx * 0.8, -3.75, 0.75)
        f.add(lim([i_, (sx * 1.5, -3.62, 1.55), o], [0.2, 0.26, 0.22]), k=0.08)  # lids
        f.add(lim([i_, (sx * 1.7, -3.6, 0.42), o], [0.18, 0.2, 0.18]), k=0.08)
        if not config.FDM:
            f.sub(L.sphere(e + _n(A(sx * 0.4, -1.0, 0.02)) * 0.76, 0.19), k=0.03)
    # teeth
    for sx in (-1, 1):
        f.add(_saber(L, sx), k=0.05)
        f.add(E((sx * 1.18, -6.3, -1.55), (0.85, 1.15, 0.75)), k=0.12)  # gum
        f.add(jl([(sx * 0.95, -5.75, -2.2), (sx * 0.98, -5.95, -1.0)], [rf(0.36), _tip(0.13)], 2), k=0.05)
        if config.FDM:  # cheek teeth as one low ridge: single ones would print as balls
            f.add(lim([(sx * 1.4, -4.7, -1.55), (sx * 1.5, -3.0, -1.6)], [0.5, 0.55], 2), k=0.15)
            f.add(jl([(sx * 1.3, -4.5, -1.9), (sx * 1.35, -2.8, -1.85)], [0.5, 0.5], 2), k=0.15)
            continue
        f.add(lim([(sx * 1.35, -4.5, -1.5), (sx * 1.35, -4.4, -2.3)], [rf(0.42), _tip(0.16)], 2), k=0.06)
        f.add(lim([(sx * 1.5, -3.4, -1.5), (sx * 1.5, -3.3, -2.35)], [rf(0.5), _tip(0.18)], 2), k=0.06)
        for y in (-4.1, -3.1):
            f.add(jl([(sx * 1.32, y, -2.1), (sx * 1.3, y, -1.35)], [rf(0.38), _tip(0.15)], 2), k=0.05)
    if not config.FDM:
        for i in range(4):
            x = (i - 1.5) * 0.34
            f.add(lim([(x, -7.15 + 0.35 * x * x, -1.35), (x, -7.2 + 0.35 * x * x, -2.05)], [0.24, 0.12], 2), k=0.03)
            f.add(jl([(x * 0.9, -6.35 + 0.3 * x * x, -2.2), (x * 0.9, -6.4 + 0.3 * x * x, -1.65)], [0.22, 0.12], 2), k=0.03)
        for sx in (-1, 1):  # whisker roots
            for r in range(3):
                for i in range(4 - r % 2):
                    p = f.surface_point(L.p((sx * 0.7, -5.9 + 0.5 * i, -0.3)), L.R @ _n(A(sx, -0.45 + 0.28 * i, 0.35 - 0.42 * r)), 3)
                    if p is not None:
                        f.sub(Sphere(p, 0.13), k=0.06)
    else:
        f.add(lim([(-0.7, -6.9, -1.5), (0, -7.15, -1.6), (0.7, -6.9, -1.5)], [0.5] * 3), k=0.05)


def _ears(f):
    for sx in (-1, 1):
        b, t = HD.p((sx * 2.1, 1.5, 1.9)), HD.p((sx * 3.3, 2.9, 2.9))
        op = HD.R @ _n(A(sx * 0.75, -0.55, 0.5))
        sd = np.cross(op, t - b)
        th = config.fdm_pick(0.95, 1.25)
        f.add(FlatCone(b, t, 1.4, 1.1, th, side=sd, rr=0.35), k=0.3)
        f.sub(FlatCone(b + (t - b) * 0.3 + op * th * 0.62, b + (t - b) * 0.95 + op * th * 0.62, 0.9, 0.7, 0.7, side=sd, rr=0.3), k=0.12)


def _ruff(f, rng):
    """Locks from the cheeks and nape, swept back; roots are found on the bare surface first."""
    out = []
    for i in range(4):
        n = 15
        for j in range(n):
            a = 2 * math.pi * (j + 0.5 * (i % 2)) / n
            d = A(math.cos(a), 0, math.sin(a))
            if i == 0 and (d[2] > 0.35 or d[2] < -0.75):  # leave brow, ears and the open mouth free
                continue
            if i in (1, 2) and d[2] > 0.2 and abs(d[0]) > (0.0 if i == 1 else 0.35):
                continue
            o = HD.p((0, 1.5 + 1.25 * i, -0.2 - 0.35 * i))
            p = f.surface_point(o, HD.R @ d, 7.0)
            if p is None:
                continue
            low = max(0.0, -d[2])
            v = HD.R @ (A(0, 0.9, 0) + d * 0.26) + A(0, 0.1, -0.35 - 0.8 * low)
            out.append(_lock(p - HD.R @ d * 0.4, v, A(rng.uniform(-0.35, 0.35), 0.2, -0.45), (2.5 + 0.8 * low) * rng.uniform(0.85, 1.15), 0.8 * rng.uniform(0.88, 1.1)))
    for q in out[::-1]:
        f.add(q, k=0.2)


# ------------------------------------------------------------------ the cat
def _cat(base, rng, seed):
    g = lambda x, y: lay(base, x, y, top=16.0)[2] - 0.1  # noqa: E731
    f = Field((-13.0, -21.0, -0.4), (14.0, 23.5, 36.0), config.vox(config.fdm_pick(0.13, 0.14)))
    ops = [("add", _limb([A(1.2, 12.6, 14.2), A(0.9, 7.0, 16.0), A(0.2, 1.0, 18.8), A(0, -4.0, 21.8), A(0.4, -7.4, 24.4), HD.p((0, 2.2, 0.2))], [3.3, 2.9, 3.6, 3.9, 3.5, 2.9], 4), 0.0),
           ("add", Ellipsoid(A(0.1, -1.4, 17.8), (3.9, 5.7, 5.0), rot_matrix(-22, 0, 0)), 1.6),
           ("add", Ellipsoid(A(0.1, -6.6, 19.0), (3.4, 2.9, 4.5), rot_matrix(-10, 0, 0)), 1.5),
           ("add", Ellipsoid(A(1.1, 11.6, 14.2), (3.7, 3.6, 3.5)), 1.4),
           ("add", Ellipsoid(A(0.7, -8.6, 22.6), (2.9, 2.7, 3.2), rot_matrix(20, 0, 0)), 1.2)]
    paws, limbs = [], []
    for sx, wx, wy, a in ((-1, -2.9, -10.2, -14), (1, 2.9, -8.0, 10)):
        z = max(g(wx, wy - 1.2), g(wx, wy + 0.6) - 0.5)
        sh, el = A(sx * 3.2, -5.6, 20.6), A(sx * 4.3, -3.4 + 0.35 * (wy + 7.6), 15.4 + 0.45)
        wr, pw = A(wx, wy + 0.9, z + 2.7), A(wx, wy, z + 1.2)
        v, u = _n(wr - el), _n(el - sh)
        fw = _n(np.cross(np.cross(v, (0, -1.0, 0)), v))
        ops += [("add", Ellipsoid(A(sx * 2.8, -3.2, 21.6), (1.35, 2.7, 3.9), rot_matrix(-26, sx * 8, 0)), 0.9),  # blade
                ("add", Ellipsoid(sh + A(sx * 0.3, -0.3, -1.6), (1.95, 2.4, 3.1), rot_matrix(18, 0, 0)), 0.7),
                ("add", Ellipsoid(A(sx * 3.7, -2.7, 18.2), (1.7, 1.9, 3.1), rot_matrix(-26, 0, 0)), 0.5),  # triceps
                ("add", _limb([sh, el], [2.4, 1.85], 2), 0.6), ("add", Sphere(el + A(0, 1.0, 0.2), 1.05), 0.6),
                ("add", _limb([el, el + (wr - el) * 0.4, wr], [1.9, 1.95, 1.4], 3), 0.5),
                ("add", Ellipsoid(el + v * 1.9 + fw * 0.5 + A(sx * 0.35, 0, 0), (1.35, 1.35, 2.5), _basis(v, fw)), 0.35),
                ("add", Ellipsoid(el + v * 2.1 - fw * 0.8, (1.2, 1.05, 2.3), _basis(v, fw)), 0.35),
                ("add", _limb([wr, pw], [1.45, 1.45], 2), 0.4)]
        paws.append((A(wx, wy - 0.4, z - 0.1), _n(A(math.sin(math.radians(a)), -1, 0)), True, sx, 2.45))
        limbs.append((sh, el, 2.6))
        limbs.append((el, wr, 1.9))
    for sx, hp, st, hk, (wx, wy), a in ((-1, A(-1.6, 11.6, 14.0), A(-3.9, 7.2, 8.7), A(-3.8, 13.0, 5.0), (-3.9, 11.0), -6),
                                        (1, A(3.6, 12.0, 13.8), A(5.5, 11.4, 7.7), A(6.0, 17.4, 5.1), (6.1, 15.4), 16)):
        z = g(wx, wy - 0.8)
        pw = A(wx, wy, z + 1.1)
        s_ = _n(hk - st)
        ops += [("add", Ellipsoid((hp + st) / 2 + A(sx * 0.2, 0.9, 0.8), (2.1, 3.6, 4.5), rot_matrix(28, 0, 0)), 0.9),
                ("add", _limb([hp, st], [2.9, 1.95], 2), 0.7), ("add", Sphere(st + A(0, -0.4, 0), 1.4), 0.5),
                ("add", _limb([st, st + (hk - st) * 0.35, hk], [1.9, 1.75, 1.0], 3), 0.5),
                ("add", Ellipsoid(st + s_ * 1.9 + A(sx * 0.3, 0.2, 0.7), (1.2, 1.2, 2.2), _basis(s_, (0, 0, 1))), 0.4),
                ("add", _limb([st + (hk - st) * 0.4 + A(0, 1.2, 1.0), hk + A(0, 0.8, 0.4)], [0.8, 0.62], 2), 0.4),
                ("add", Sphere(hk + A(0, 0.6, 0.15), 1.05), 0.35), ("add", _limb([hk, pw], [1.2, 1.2], 2), 0.4)]
        paws.append((A(wx, wy, z - 0.15), _n(A(math.sin(math.radians(a)), -1, 0)), False, sx, 2.15))
        limbs.append((hp, st, 3.0))
        limbs.append((st, hk, 1.8))
    det = []
    for c, d, front, sx, s in paws:
        b, e = paw_ops(c, d, A(0, 0, 1.0), s=s, front=front, side=sx, spread=1.16 if front else 1.0)
        ops += b
        M = np.stack([np.cross(d, (0, 0, 1.0)), d, A(0, 0, 1.0)], 1)
        for x, y in ((-0.6, 0.45), (-0.21, 0.66), (0.21, 0.66), (0.6, 0.45)):  # arched toes
            ops.append(("add", Ellipsoid(c + s * (M @ A(x * (1.16 if front else 1.0), y, 0.62)), A(0.23, 0.55, 0.36) * s, M @ rot_matrix(-20, 0, 0)), 0.12 * s))
        det += e
    tail = [A(1.2, 14.6, 15.4), A(1.5, 17.2, 16.2), A(1.2, 19.0, 17.9), A(0.6, 19.6, 19.8)]
    ops.append(("add", _limb(tail, [1.7, 1.25, 1.05, 0.85]), 0.8))
    f.apply_ops(ops)
    for sx in (-1, 1):  # ribs just showing behind the elbow
        for j in range(4):
            pts = [f.surface_point(A(0.4, 4.6 - 1.75 * j - 1.6 * q, 18.6 + 0.5 * j - 4.0 * q), (sx, 0, -0.4 * q), 7) for q in np.linspace(0, 1, 6)]
            f.sub(_limb([p + A(sx * 0.12, 0, 0) for p in pts if p is not None], [0.28] * 2, 2), k=0.7)
    body = LockFur([(A(1, 12.0, 15.0), A(0, -4.0, 20.0), 5.4)], (0, 0.8, -0.6), 1.0, 2.7, 0.25, seed)
    regs = [LockFur([(a, b, r)], _n(b - a) + A(0, 0.25, 0), 0.85 if r > 2 else 0.7, 2.3 if r > 2 else 1.7, 0.17 if r > 2 else 0.12, seed + 3 + i) for i, (a, b, r) in enumerate(limbs)]
    fur_pass(f, [body, *regs], LockFur([], (0, 0.5, -0.8), 0.8, 2.2, 0.15, seed + 2),
             quiet=[(c + A(0, 0, 0.6), c + d * 2.6 + A(0, 0, 0.5), 2.0) for c, d, *_ in paws], band=0.6)
    f.apply_ops(det)
    _fringes(f, tail, rng)
    p0 = f.surface_point(A(0, 3.4, 18.0), (1, 0, 0.1), 7)
    for j in range(3):  # an old scar raked across its left flank
        pts = [f.surface_point(A(0.5, 6.4 - 4.2 * q + 0.8 * j, 17.4 - 3.0 * q + 0.95 * j), (1, 0, 0), 7) for q in np.linspace(0, 1, 6)]
        if p0 is not None:
            f.sub(_limb([p for p in pts if p is not None], [0.1, 0.3, 0.1], 2), k=0.12)
    return f


def _fringes(f, tail, rng):
    tip = config.fdm_pick(0.36, 0.56)
    L = lambda *a: _lock(*a, tip=tip)  # noqa: E731
    out = []
    for i, y in enumerate(np.linspace(3.5, -8.2, 11)):  # hackles
        for sx in (-0.55, 0.55) if i % 2 else (0.0, 1.1, -1.1):
            p = f.surface_point(A(0.3 + sx, y, 16.0 - 0.45 * y), (0.12 * sx, 0, 1), 9)
            if p is not None:
                out.append(L(p - A(0, 0, 0.35), A(0.3 * sx, 0.95, 0.12 - 0.1 * abs(sx)), A(0.1 * sx, 0.25, -0.25), rng.uniform(2.3, 3.0), 0.82))
    for i, z in enumerate(np.linspace(15.0, 24.2, 7)):  # chest, the upper rows on top
        for x in np.linspace(-2.9, 2.9, 5) + (0.35 if i % 2 else -0.35):
            p = f.surface_point(A(0.4 + 0.5 * x, -5.4, z), (0.18 * x, -1.0, 0), 9)
            if p is not None:
                out.append(L(p + A(0, 0.35, 0), A(0.1 * x, -0.12, -1.0), A(rng.uniform(-0.4, 0.4), 0.7, -0.2), rng.uniform(2.4, 3.3), 0.78))
    for y in np.linspace(-3.0, 8.0, 9):  # under the belly
        p = f.surface_point(A(0.4, y, 17.0), (0, 0, -1), 9)
        if p is not None:
            for sx in (-0.7, 0.7):
                out.append(L(p + A(sx, 0, 0.5), A(0.2 * sx, 0.55, -0.8), A(0, 0.5, 0.1), rng.uniform(1.4, 1.9), 0.6))
    for sx in (-1, 1):
        for j in range(5):  # elbow
            out.append(L(A(sx * 4.2, -1.9 - 0.3 * j, 16.4 - 0.75 * j), A(sx * 0.12 * (j - 2), 0.75, -0.75), A(0, 0.2, -0.4), 1.9, 0.6))
    for q in out:
        f.add(q, k=0.2)
    te, td = tail[-1], _n(tail[-1] - tail[-2])
    for j in range(14):
        a = 2.4 * j
        o = A(math.cos(a), math.sin(a), 0)
        c = tail[1] + (te - tail[1]) * (0.25 + 0.75 * j / 13)
        f.add(L(c + o * 0.55, td + o * 0.22, td * 0.25 - o * 0.35, 1.7, 0.72), k=0.25)


# ------------------------------------------------------------------ the mammoth, the snow
def _break(c, d, seed):
    """Cutter for a snapped tusk: everything past c along d, with a stepped, splintered face."""
    M = _basis(d, (0, 0, 1.0))
    n = Noise3(0.8, seed)

    def fn(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        u, v, w = (sum(M[a, i] * q[a] for a in range(3)) for i in range(3))
        t = np.round(2.5 * n(u, v, 0 * w)) / 2.5
        return np.maximum((0.9 * t + 0.5 * v + 0.3 * u - w) * 0.55, np.sqrt(u * u + v * v) - 2.2)
    return Func(fn, c - 3.2, c + 3.2)


def _rock(c, s, rng):
    """A split stone: a few planes round a centre."""
    P = [(_n(A(rng.uniform(-0.25, 0.25), rng.uniform(-0.25, 0.25), 1)), 0.75 * s)]
    a0 = rng.uniform(0, 6)
    for j in range(6):
        a = a0 + 2 * math.pi * j / 6 + rng.uniform(-0.3, 0.3)
        P.append((_n(A(math.cos(a), math.sin(a), rng.uniform(0.15, 0.8))), s * rng.uniform(0.7, 1.05)))

    def fn(X, Y, Z):
        d = None
        for n, q in P:
            v = n[0] * (X - c[0]) + n[1] * (Y - c[1]) + n[2] * (Z - c[2]) - q
            d = v if d is None else np.maximum(d, v)
        return np.maximum(d, -(Z - c[2]) - s) * 0.95
    return Func(fn, c - 2.0 * s, c + 2.0 * s)


def _mammoth(f, seed):
    L = Local((0, -1.0, 0.9), rot_matrix(0, 0, 0))
    E = L.ell
    lim = lambda pts, rs, n=5: _limb([L.p(p) for p in pts], rs, n)  # noqa: E731
    ops = [("add", E((0, -6.6, 3.0), (5.2, 4.8, 5.0)), 0.0),
           ("add", E((0, -10.2, 3.9), (3.7, 3.4, 3.8), rot_matrix(20, 0, 0)), 1.0)]
    for sx in (-1, 1):
        ops += [("add", E((sx * 1.8, -6.5, 5.7), (2.9, 3.5, 2.6)), 0.5),  # twin domes
                ("add", lim([(sx * 1.5, -9.8, 5.0), (sx * 1.85, -12.6, 4.2), (sx * 2.5, -14.8, 2.9), (sx * 3.1, -16.1, 1.8)], [2.3, 2.0, 1.85, 1.8]), 0.9),  # tusk sheath
                ("add", lim([(sx * 4.2, -11.4, 3.5), (sx * 5.9, -9.2, 2.0), (sx * 5.8, -6.2, 1.9), (sx * 4.6, -4.2, 2.6)], [0.8, 0.75, 0.75, 1.1]), 0.3)]  # cheek bone
    ops.append(("add", lim([(0, -11.4, 4.6), (0, -13.6, 3.6), (0, -15.4, 2.0)], [1.9, 1.7, 1.5]), 0.8))  # bone between them
    f.apply_ops(ops)
    for sx in (-1, 1):
        f.sub(E((sx * 5.6, -6.8, 4.7), (1.5, 2.2, 1.7), rot_matrix(0, 0, sx * -8)), k=0.5)  # temple
        f.sub(E((sx * 4.3, -11.0, 4.7), (1.7, 1.5, 1.3)), k=0.2)  # orbit
        f.add(lim([(sx * 2.9, -12.6, 5.6), (sx * 3.9, -11.3, 6.5), (sx * 4.4, -9.5, 5.9)], [0.45, 0.55, 0.45]), k=0.3)
    f.sub(E((0, -13.3, 6.3), (2.3, 1.7, 0.95), rot_matrix(30, 0, 0)), k=0.25)  # nasal opening
    f.sub(lim([(0, -13.6, 5.6), (0, -15.6, 4.0), (0, -17.6, 2.0)], [0.4, 0.5, 0.6]), k=0.7)
    f.sub(lim([(0, -3.5, 8.6), (0, -6.5, 8.6), (0, -9.6, 8.1)], [0.35] * 2), k=0.5)
    for sx in (-1, 1):  # grooves down the sheaths
        for a in (-0.5, 0.4, 1.3):
            pts = [f.surface_point(L.p((sx * (1.5 + 1.5 * q), -10.2 - 5.6 * q, 5.0 - 2.9 * q)), A(sx * math.sin(a), -0.4, math.cos(a)), 4) for q in np.linspace(0.3, 0.95, 5)]
            f.sub(_limb([p for p in pts if p is not None], [0.13, 0.22, 0.13], 2), k=0.2)
    for pts in ([(1.0, -9.8), (1.9, -8.4), (1.5, -7.0), (2.6, -5.6), (2.4, -4.0)], [(-4.6, -8.8), (-3.3, -8.0), (-3.6, -6.4), (-2.6, -5.2), (-2.9, -3.4)]):  # cracks
        P = [f.surface_point(L.p((x * 0.5, y, 3.0)), A(x * 0.09, 0, 1), 9) for x, y in pts]
        f.sub(_limb([p for p in P if p is not None], [0.16, 0.26, 0.1], 2), k=0.08)
    # tusks out of their sockets: the left one whole, the right one snapped
    r = [1.35, 1.4, 1.4, 1.35, 1.2, 0.95, config.fdm_pick(0.36, 0.58)]
    T = [A(3.2, -15.6, 3.8), A(5.6, -18.6, 2.2), A(10.4, -19.2, 2.2), A(15.6, -15.4, 3.9), A(18.2, -9.4, 7.4), A(17.6, -4.2, 11.8), A(15.0, -1.4, 15.6)]
    B = [A(-3.2, -15.6, 3.8), A(-5.6, -18.4, 2.3), A(-8.6, -19.4, 2.6)]
    g = Field(f.lo, f.lo + f.h * (f.n - 1), f.h)
    g.add(_limb(T, r, 7))
    g.add(_limb(B, [1.35, 1.4, 1.4]), k=0.1)
    d = _n(B[-1] - B[-2])
    g.sub(_break(B[-1] + d * 0.3, d, seed), k=0.05)
    F = [A(-12.8, -17.4, 1.3), A(-16.4, -13.4, 2.0), A(-18.6, -8.6, 2.1), A(-19.0, -4.4, 1.2)]
    g.add(_limb(F, [1.35, 1.3, 1.05, 0.42], 7), k=0.1)
    g.sub(_break(F[0] + _n(F[0] - F[1]) * 0.1, F[0] - F[1], seed + 1), k=0.05)
    if not config.FDM:  # growth rings, close at the root and fading towards the tip
        for P, rr in ((T, r), (F, (1.35, 1.3, 1.05))):
            for i in range(1, len(rr) - 1 - (P is T)):
                c, dd = P[i], _n(P[i + 1] - P[i - 1])
                for j in (-1.2, -0.7, 0.6, 1.0):
                    g.sub(Torus(c + dd * j, dd, rr[i] + 0.05, 0.1), k=0.12)
    # weathered bone: fine pits and a shallow grain
    X, Y, Z = f.grid()
    b = np.abs(f.d) < 0.5
    q = [np.broadcast_to(v, f.d.shape)[b] for v in (X, Y, Z)]
    n1, n2 = Noise3(1.5, seed + 4), Noise3(0.55, seed + 5)
    f.d[b] += (0.09 * n1(*q) + config.fdm_pick(0.14, 0.0) * np.clip(n2(*q) - 0.35, 0, 1)).astype(np.float32)
    f.d = np.minimum(f.d, g.d)


def _rib(f, pts, r):
    f.add(_limb(pts, [r * 1.15, r, r * 0.95, r * 0.8], 6), k=0.25)


def _ground(f, rng, seed):
    R = base_dims(META["diam"])[0]
    f.add(ground(R, "rocky", seed))
    n = Noise3(3.2, seed + 9)
    drifts = [((-10.5, -8.0, -0.6), (6.0, 7.0, 2.3), 20), ((9.6, -7.0, -0.6), (6.0, 6.4, 2.1), -25), ((0, -1.0, -0.8), (8.5, 4.2, 2.6), 5),
              ((-13.5, 9.0, -0.6), (6.5, 9.0, 2.3), 20), ((14.0, 9.5, -0.7), (6.0, 7.0, 1.9), -15), ((1.0, 19.0, -0.7), (9.0, 4.5, 1.8), 0),
              ((0.5, -20.5, -0.6), (5.5, 2.6, 1.7), 0)]
    for c, r, a in drifts:
        f.add(Ellipsoid(A(*c), r, rot_matrix(0, 0, a)), k=1.2)
    X, Y, Z = f.grid()
    b = np.abs(f.d) < 0.6
    f.d[b] += (0.16 * n(*(np.broadcast_to(q, f.d.shape)[b] for q in (X, Y, Z)))).astype(np.float32)


def _bones_and_rocks(f, rng, seed):
    # ribs on its right, standing out of the drift; two stubs on its left
    for i, (y, h) in enumerate(((1.2, 12.0), (5.8, 13.6), (10.4, 12.6), (14.6, 7.0))):
        x = -16.6 + 0.35 * i + 0.12 * max(0, i - 1) ** 2 * 2
        P = [A(x + 1.8, y, -0.4), A(x - 2.4, y + 0.3, h * 0.36), A(x - 1.9, y + 0.9, h * 0.72), A(x + 1.4, y + 1.6, h)]
        if i == 3:
            P = [A(x + 1.8, y, -0.4), A(x - 0.6, y + 0.2, h * 0.36), A(x - 0.9, y + 0.5, h * 0.7), A(x - 0.5, y + 0.8, h)]
        _rib(f, P, 0.88)
    for y, h in ((2.2, 5.0), (6.6, 3.6)):
        _rib(f, [A(14.4, y, -0.4), A(17.0, y + 0.3, h * 0.4), A(17.8, y + 0.5, h * 0.75), A(17.7, y + 0.8, h)], 0.88)
    for i in range(5):  # a run of the backbone breaking the snow behind it
        a = 47 + 8.6 * i
        x, y, t = 20.4 * math.cos(math.radians(a)), 20.4 * math.sin(math.radians(a)), (6, -4, 8, -7, 14)[i]
        z = lay(f, x, y, top=6)[2]
        L = Local((x, y, z + 0.35 - 0.12 * abs(i - 2)), rot_matrix(6, t, a))
        th = config.fdm_pick(0.75, 1.15)
        side = L.R @ A(0, 1.0, 0)
        f.add(L.box((0, -0.3, 0), (1.45, 0.95, 1.2), 0.5), k=0.1)
        f.sub(L.ell((0, -1.35, 0.1), (0.95, 0.35, 0.75)), k=0.15)
        f.add(FlatCone(L.p((0, 0.2, 1.0)), L.p((0, 1.2, 2.7)), 1.0, 0.7, th, side=side, rr=0.25), k=0.35)
        for sx in (-1, 1):
            f.add(FlatCone(L.p((sx * 1.0, 0.1, 0.5)), L.p((sx * 2.3, 0.6, 0.45)), 0.75, 0.5, th, side=side, rr=0.25), k=0.35)
    for x, y, s in ((20.0, -1.4, 2.0), (17.2, 11.6, 1.7), (-11.6, 17.6, 1.7), (-11.8, -6.6, 1.3), (21.0, 3.2, 1.1), (-21.0, 2.0, 1.2)):  # rocks
        z = lay(f, x, y, top=5)[2]
        f.add(_rock(A(x, y, z), s, rng), k=0.12)
    for x, y in ((-1.9, 17.4), (-5.6, 19.4)):  # its own tracks
        z = lay(f, x, y, top=5)[2]
        f.sub(Ellipsoid(A(x, y + 0.4, z + 0.1), (1.0, 0.85, 0.5)), k=0.15)
        for j in range(4):
            f.sub(Ellipsoid(A(x + (j - 1.5) * 0.75, y - 1.0 - 0.3 * (j in (1, 2)), z + 0.1), (0.36, 0.48, 0.45)), k=0.1)


def build(seed=52):
    global TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    b = Field((-R, -R, -0.7), (R, R, 17.0), config.vox(config.fdm_pick(0.13, 0.14)))
    _ground(b, rng, seed)
    m = Field((-R, -R, -0.7), (R, R, 17.0), b.h)
    _mammoth(m, seed)
    b.d = np.minimum(b.d, m.d)  # drifts bank against the bone with a crisp line
    del m
    _bones_and_rocks(b, rng, seed)
    f = _cat(b, rng, seed)
    h = Field(HD.c - 11.0, HD.c + 11.0, config.vox(config.fdm_pick(0.085, 0.1)))
    _head(h)
    h.add(_limb([HD.p((0, 2.2, 0.2)), HD.p((0, 5.0, -1.2))], [2.9, 3.1]), k=0.8)
    _ears(h)
    _ruff(h, rng)
    if config.FDM:
        b.d -= 0.05
        f.d -= 0.06
        h.d -= 0.04
    TOP = float(f.surface_point(A(0, -4.0, 20.0), (0, 0, 1), 10)[2])
    X, Y, Z = b.grid()
    b.d = np.maximum(smax(b.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3), 0.7), -0.55 - Z).astype(np.float32)
    b.fill_voids()
    m = bevel_base(D) + (b.to_manifold() + f.to_manifold() + h.to_manifold()).translate((0, 0, H))
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", [(round(q.volume(), 2), [round(v, 1) for v in q.bounding_box()]) for q in parts][:10])
        m = max(parts, key=lambda q: q.volume())
    return m.simplify(config.vox(0.006))


def measure_height(m):
    """Top of the withers above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/saber_toothed_tiger.py",
#  "items": [
#   {"id": "detail:saber_toothed_tiger", "name": "Saber-Toothed Tiger", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/saber_toothed_tiger.jpg", "hp": 52, "armor_class": 12, "challenge": 2.0, "stat_block": "Saber-Toothed Tiger (SRD 5.1)", "engraved": "HP 52",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "mountain"],
#     "features": ["bobbed tail", "cheek ruff", "mammoth skull", "roar", "sabers"],
#     "gear": ["bones"],
#     "pose": ["forepaws up on a mammoth skull, roaring"],
#     "race": ["saber-toothed tiger"],
#     "role": ["predator"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///

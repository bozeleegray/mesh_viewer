"""Camazotz, Medium, 25 mm base: the "death bat" of Maya (Latin American) mythology, a bat spirit in the service of the
lords of the underworld, Xibalba. In the Popol Vuh the Hero Twins spend a night in the House of Bats squeezed into their
blowguns; when Hunahpu puts his head out to see whether the sun has risen, Camazotz snatches it off, and it is carried
to the ballcourt.

Detail pass, sculpted from scratch:
- Pose: squatting like a gargoyle on the edge of a temple platform, wings mantled behind it, a flint knife drawn back in
  its right fist, and Hunahpu's head held out by the topknot in its left.
- Head: a leaf-nosed bat's, as in Classic Maya art: a tall ribbed nose leaf over a horseshoe pad, a wrinkled muzzle,
  the jaws wide open on long fangs, small eyes under a scowl, and huge cupped ears with cross ridges.
- Body: a barrel chest in shaggy fur with a ruff of separate locks, sinewy bare forearms and shins, and long-toed feet
  whose talons hook over the edge of the stone.
- Regalia: the collar of torn-out eyes that the bats of Maya vase painting wear, wristlets, and a loincloth with
  crossed bones.
- Wings: arm, wrist with thumb claw and three fingers; billowing membranes with tension ridges and torn, scalloped edges.
- Hunahpu's head: a sloping Maya forehead, shut eyes, slack mouth, ear flares, a bound topknot, a torn neck.
- Base: a two-stepped platform with a rack of carved skulls on its upper riser and stepped frets on the lower, chipped
  and cracked; the twin's blowgun and the rubber ball of the ballgame lie in front of it.
In FDM the fingers, claws, locks, membranes and blade are thicker, and the fine relief of the carving is simpler.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base, heightfield
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailed.bugbear import StrandFur
from detailed.canine import _n, fur_pass
from detailed.folk import Torus
from detailed.gray_ooze import _curve
from detailed.manananggal import _sheet
from detailed.membrane import membrane_ops, polyline
from detailed.rusalka import _limb

META = {"name": "Camazotz", "diam": 25.0, "size": "M", "height": 20.7, "color": (112, 96, 90)}
TAGS = {"category": "monster", "race": "camazotz", "creature_type": "fiend", "role": "death bat",
        "weapons": ["flint knife", "bite", "claws"], "gear": ["severed head", "eyeball collar", "loincloth"], "armor": "none",
        "features": ["bat wings", "leaf nose", "enormous ears", "fangs", "claws", "severed head", "eyeball collar",
                     "blowgun", "rubber ball", "skull rack", "temple platform"],
        "pose": "squatting on a temple platform, knife drawn back, holding out a head"}
HEAD_TOP = None
A = np.array
TOP = 4.9  # top of the platform
MID = 2.3  # top of its lower step
PC = A([0.0, 1.3])  # centre of the platform
UPPER, LOWER = (6.0, 4.9), (7.9, 6.7)  # half sizes of the two steps
HEAD = Local((0.0, -3.0, 18.3), rot_matrix(6, 0, 8), 1.2)
TROPHY = Local((6.1, -6.6, 10.5), rot_matrix(-4, 5, 16), 0.95)
SHO = {-1: A([-3.0, -0.4, 15.3]), 1: A([3.0, -0.5, 15.0])}
ELB = {-1: A([-6.7, 0.0, 16.6]), 1: A([6.3, -1.6, 13.6])}
WRI = {-1: A([-7.1, -3.0, 19.9]), 1: A([6.0, -5.4, 15.2])}
HIP = {-1: A([-1.5, 1.7, 9.0]), 1: A([1.5, 1.7, 9.0])}
KNE = {-1: A([-5.3, -2.6, 10.6]), 1: A([5.0, -2.8, 10.1])}
ANK = {-1: A([-3.9, -0.9, 6.0]), 1: A([3.7, -0.9, 6.0])}


def _frame(d, u=(0.0, 0.0, 1.0)):
    """Columns (x, y, z): z along d, y as near to u as it can be."""
    d = _n(A(d, float))
    u = _n(A(u, float))
    if abs(u @ d) > 0.97:
        u = _n(A([0.3, 1.0, 0.1]))
    y = _n(u - d * (u @ d))
    return np.stack([np.cross(y, d), y, d], 1)


def _in(L, X, Y, Z):
    """Coordinates of the grid in the Local frame L (its scale divided out)."""
    X, Y, Z = np.broadcast_arrays(X, Y, Z)
    return [((X - L.c[0]) * L.R[0, i] + (Y - L.c[1]) * L.R[1, i] + (Z - L.c[2]) * L.R[2, i]) / L.s for i in range(3)]


# ------------------------------------------------------------------ body
def _body(f):
    f.add(Ellipsoid((0, 1.6, 9.0), (2.2, 1.9, 1.7)), k=0.3)
    f.add(_limb([(0, 1.7, 9.2), (0, 1.3, 11.3), (0, 0.2, 13.8), (0, -0.7, 15.6)], [1.8, 1.75, 2.2, 1.7], 7), k=0.5)
    f.add(Ellipsoid((0, -0.2, 14.0), (2.75, 2.0, 2.0), rot_matrix(22, 0, 0)), k=0.6)
    for s in (-1, 1):
        f.add(Ellipsoid((s * 1.2, -1.6, 14.4), (1.35, 0.8, 1.15), rot_matrix(18, 0, s * 14)), k=0.35)  # breast muscle
        f.add(Ellipsoid((s * 1.7, 1.2, 14.6), (1.25, 0.9, 1.7), rot_matrix(20, s * 14, 0)), k=0.5)  # shoulder blade, root of the wing
        sh, el, wr = SHO[s], ELB[s], WRI[s]
        f.add(Sphere(sh, 1.45), k=0.5)
        f.add(_limb([sh, sh * 0.5 + el * 0.5, el], [1.3, 1.12, 0.8]), k=0.35)
        f.add(_limb([el, el * 0.68 + wr * 0.32, wr], [0.8, 0.95, 0.56]), k=0.15)
        f.add(Sphere(el + _n(el - (sh + wr) / 2) * 0.35, 0.6), k=0.2)
        for o in (-0.35, 0.35):  # sinews of the forearm
            u = _frame(wr - el)[:, 0] * o
            f.add(_limb([el * 0.55 + wr * 0.45 + u * 1.5 + A([0, -0.3, 0.3]), wr + u * 0.9 + A([0, -0.1, 0.2])], [0.3, 0.26], 3), k=0.2)
        hp, kn, an = HIP[s], KNE[s], ANK[s]
        f.add(_limb([hp, hp * 0.5 + kn * 0.5 + A([0, 0, 0.35]), kn], [1.75, 1.6, 1.0]), k=0.4)
        f.add(_limb([kn, kn * 0.62 + an * 0.38 + A([s * 0.15, 0.45, 0]), an], [0.95, 1.0, 0.58]), k=0.2)
        f.add(Sphere(kn + A([s * 0.15, -0.35, 0.25]), 0.75), k=0.25)


def _fur(f, seed):
    flow = [((0, 0.1, -1.0), [(A([0, 1.3, 10.0]), A([0, -0.3, 15.6]), 3.3), (A([0, -0.5, 16.0]), HEAD.p((0, 0.9, 0.0)), 1.9)], 0.62, 1.7, 0.36)]
    for s in (-1, 1):
        flow.append((ELB[s] - SHO[s], [(SHO[s], ELB[s] * 0.8 + SHO[s] * 0.2, 1.35)], 0.55, 1.5, 0.3))
        flow.append((KNE[s] - HIP[s], [(HIP[s], KNE[s] * 0.85 + HIP[s] * 0.15, 1.7)], 0.6, 1.6, 0.34))
    reg = [StrandFur(c, d, w, ln, config.fdm_pick(a, a * 0.8), seed + 7 * i) for i, (d, c, w, ln, a) in enumerate(flow)]
    bare = []
    for s in (-1, 1):
        bare += [(ELB[s] * 0.85 + WRI[s] * 0.15, WRI[s], 0.9), (KNE[s] * 0.75 + ANK[s] * 0.25, ANK[s], 0.9)]
    fur_pass(f, reg, StrandFur([], (0, 0, -1), 0.6, 1.6, 0.22, seed + 99), quiet=bare)


def _lock(f, p, flow, n, L, r):
    """Pointed lock of fur rooted at p, lying along `flow`, its tip lifted along n."""
    flow, n = _n(A(flow, float)), _n(A(n, float))
    t = config.fdm_pick(0.3, 0.56)
    f.add(_limb([p - flow * 0.5 - n * 0.2, p + flow * L * 0.35 + n * 0.16, p + flow * L * 0.75 + n * 0.12, p + flow * L + n * 0.08], [r * 0.7, r, r * 0.78, t], 4), k=0.12)


def _ruff(f, rng):
    """Mane of separate locks round the neck, over the shoulders and down the back."""
    pick = config.fdm_pick
    for row, (z, n, L) in enumerate(((13.4, 15, 1.9), (14.7, 17, 1.9), (16.0, 15, 1.9), (17.2, 11, 1.8))):
        n = pick(n, n * 2 // 3)
        for i in range(n):
            a = math.pi * (0.36 + 1.28 * (i + 0.5 * (row % 2)) / (n - 0.5))  # 0 = front; the chest is left to the collar
            d = A([math.sin(a), -math.cos(a), 0.0])
            o = A([0, 0.9 - 0.55 * row, z])
            p = f.surface_point(o, d, 3.6)
            if p is None or (abs(p[0]) > 2.4 and p[1] < 0.6):  # not on the upper arms
                continue
            _lock(f, p, (0.35 * d[0], 0.35 * d[1] + 0.12, -1.0), d, L * rng.uniform(0.85, 1.2), pick(0.52, 0.62))


def _feet(f):
    """Long bat's feet: five toes laid over the stone, the talons hooked down over its edge."""
    pick = config.fdm_pick
    edge = PC[1] - UPPER[1]
    for s in (-1, 1):
        an = ANK[s]
        c = A([an[0] + s * 0.1, -2.0, TOP + 0.55])
        f.add(Cone(an, c + A([0, 0.5, 0.15]), 0.6, 0.72), k=0.25)
        f.add(Cone(an, A([an[0], an[1] + 0.9, TOP + 0.35]), 0.6, 0.57), k=0.2)  # heel
        for i in range(pick(5, 4)):
            q = i - pick(2.0, 1.5)
            x = c[0] + q * pick(0.62, 0.95)
            k = c + A([q * 0.42, -0.45, 0.02])
            b = A([x + q * 0.16, edge - 0.05, TOP + 0.38])
            r = pick(0.37, 0.6)
            f.add(_limb([k, (k + b) / 2 + A([0, 0, 0.42]), b], [r * 1.1, r * 1.12, r], 4), k=0.06)
            f.add(Sphere((k + b) / 2 + A([0, 0, 0.42]), r * 1.25), k=0.08)
            f.add(_limb([b + A([0, 0.1, 0]), b + A([0, -0.55, -0.15]), b + A([0.03 * q, -0.62, -0.85]), b + A([0.05 * q, -0.3, -1.45])], [r, r, r * 0.95, pick(0.32, 0.55)], 4), k=0.04)


def _fist(wr, c, ax, back, s, thumb, r0):
    """Fist closed round a haft of radius r0 (axis ax through c); back: from the haft to the back of the hand."""
    pick = config.fdm_pick
    ax = _n(A(ax, float))
    bk = _n(A(back, float) - ax * (A(back, float) @ ax))
    sd = np.cross(ax, bk) * thumb
    ops = [("add", Ellipsoid(c + bk * (r0 + 0.42) * s, (1.0 * s, 0.55 * s, 1.15 * s), np.stack([np.cross(bk, ax), bk, ax], 1)), 0.15),
           ("add", Cone(wr, c + bk * (r0 + 0.4) * s, 0.56, 0.72), 0.2)]
    r = pick(0.36, 0.57)
    n = pick(4, 3)
    for i in range(n):
        z = (i - (n - 1) / 2) * pick(0.62, 0.86) * s
        P = [c + ax * z + (bk * math.cos(t) + sd * math.sin(t)) * (r0 + r * 0.75) * s * m for t, m in ((0.5, 1.25), (1.35, 1.25), (2.2, 1.15), (3.1, 1.05), (4.0, 1.0))]
        ops.append(("add", _limb(P, [r, r * 1.08, r, r * 0.98, pick(0.32, 0.55)], 4), 0.03))
        ops.append(("add", Sphere(P[1], r * 1.25), 0.05))
    P = [c + ax * 0.75 * s + bk * (r0 + 0.35) * s - sd * 0.5 * s, c + ax * 1.0 * s - sd * (r0 + 0.45) * s, c + ax * 0.95 * s - bk * (r0 + 0.4) * s, c + ax * 0.75 * s - bk * (r0 + 0.45) * s + sd * 0.6 * s]
    ops.append(("add", _limb(P, [r * 1.15, r * 1.15, r * 1.05, pick(0.32, 0.55)], 4), 0.05))
    return ops


# ------------------------------------------------------------------ head
def _ear(L, s):
    """Cupped ear: a curved leaf with a thick rim and cross ridges inside."""
    pick = config.fdm_pick
    E = Local(L.p((s * 1.05, 0.35, 1.0)), L.R @ rot_matrix(-4, s * 24, s * 24), L.s)
    H, W = 4.3, 1.42
    t = pick(0.32, 0.52)

    def fn(X, Y, Z):
        x, y, z = _in(E, X, Y, Z)
        u = np.clip((z + 0.6) / (H + 0.6), 0, 1)
        w = W * (np.sin(np.pi * np.clip(0.2 + 0.8 * u, 0, 1)) ** 0.62) * (1 - 0.12 * u) + pick(0.14, 0.5)
        c = 0.6 * w  # depth of the cup
        q = np.clip(np.abs(x) / w, 0, 1.5)
        mid = 0.55 - c * q ** 2 + 0.5 * u ** 2
        g = np.sqrt(1 + sum(e ** 2 for e in np.gradient(mid, config.vox(0.08) / E.s)))  # slope of the cup, so that t is the true half-thickness
        rib = pick(0.12, 0.08) * np.maximum(0, np.sin(2 * np.pi * z / pick(0.62, 0.95))) * np.clip((0.85 - q) / 0.15, 0, 1) * np.clip((0.85 - u) / 0.1, 0, 1)
        front = (mid - y) / g - t - rib
        back = (y - mid) / g - t - 0.25 * np.exp(-(x / 0.35) ** 2) * (1 - u)
        # the rim is cut square to the sheet (slope 1.2 there), not to x: a cut along x leaves a knife edge
        rim = ((np.abs(x) - w) - 1.2 * (y - (0.55 - c + 0.5 * u ** 2))) / 1.56
        rim = np.maximum(rim, np.abs(x) - w - pick(0.3, 0.45))
        return smax(smax(np.maximum(front, back), rim, 0.1), np.maximum(z - H, -0.6 - z), 0.2) * 0.75 * E.s
    ops = [("add", Func(fn, E.c - 5.8, E.c + 5.8), 0.12),
           ("add", E.ell((0, 0.15, -0.1), (0.95, 0.8, 0.75)), 0.35)]
    return ops


def _head(g):
    """Sculpts the head into the field g: the masses first, then folds, teeth and leaf laid on their surface."""
    L, pick = HEAD, config.fdm_pick
    ops = [("add", L.ell((0, 0.4, 0.45), (1.65, 1.6, 1.5)), 0.0),
           ("add", L.ell((0, -0.95, 0.0), (1.3, 1.15, 0.82)), 0.4),  # broad short muzzle
           ("add", L.ell((0, 0.1, -1.0), (1.2, 0.9, 1.1)), 0.3)]  # throat
    for s in (-1, 1):
        ops += [("add", L.ell((s * 1.0, -0.6, -0.15), (0.66, 0.85, 0.62)), 0.3),  # cheek
                ("add", L.cone((s * 1.25, 0.1, -0.7), (s * 0.75, -1.4, -2.25), pick(0.48, 0.54), pick(0.46, 0.54)), 0.25)]  # dropped jaw
    ops += [("add", L.ell((0, -1.35, -2.3), (0.98, 0.7, pick(0.45, 0.56)), rot_matrix(-24, 0, 0)), 0.2),
            ("sub", L.ell((0, -1.35, -1.32), (0.98, 1.15, pick(0.72, 0.68)), rot_matrix(24, 0, 0)), 0.1)]
    for s in (-1, 1):
        ops.append(("sub", L.sphere((s * 0.9, -1.35, 0.85), 0.45), 0.2))  # socket
    g.apply_ops(ops)

    def on(x, z, o=0.0):
        """Point of the face at x, z, raised by o."""
        p = g.surface_point(L.p((x * 0.6, 0.2, z * 0.8 if z > 0 else z)), L.p((x, -1.6, z)) - L.p((x * 0.6, 0.2, z * 0.8 if z > 0 else z)), 4.2)
        return (p if p is not None else L.p((x, -1.6, z))) + L.R @ A([0, -o, 0])
    folds, balls = [], []
    for s in (-1, 1):
        balls.append(L.R.T @ (on(s * 0.88, 0.72) - L.c) / L.s)
        folds += [("add", _limb([on(s * x, z, o) for x, z, o in ((0.3, 0.6, 0.0), (0.6, 0.95, 0.08), (1.05, 1.25, 0.05), (1.45, 1.35, -0.05))], [0.24, 0.42, 0.4, 0.22], 5), 0.2),  # scowl
                  ("add", _limb([on(s * x, z, -0.03) for x, z in ((0.55, 0.36), (0.95, 0.27), (1.35, 0.5))], [0.18, 0.27, 0.18], 5), 0.15)]
        for i in range(pick(3, 2)):  # snarl folds down the muzzle
            q = i * 0.3
            folds.append(("add", _limb([on(s * (0.55 + q * 0.9), 0.12 - 0.05 * i, -0.06), on(s * (0.72 + q), -0.18, -0.02), on(s * (0.74 + q), -0.5, -0.08)], [0.16, 0.23, 0.16], 4), 0.1))
        folds.append(("add", _limb([on(s * x, z, 0.0) for x, z in ((0, -0.42), (0.42, -0.34), (0.6, 0.0), (0.42, 0.34))], [0.26, 0.27, 0.26, 0.2], 5), 0.08))  # horseshoe pad
        folds.append(("sub", Sphere(on(s * 0.24, -0.02, 0.1), 0.24), 0.05))  # nostril
    for s, b in zip((-1, 1), balls):
        folds.append(("add", L.sphere(b + (0, 0.12, 0), pick(0.36, 0.42)), 0.02))
        if not config.FDM:
            folds.append(("sub", L.sphere(b + (0, -0.32, 0), 0.13), 0.03))
        fang = [L.p((s * 0.62, -1.5, -0.4)), L.p((s * 0.66, -1.75, -0.95)), L.p((s * 0.62, -1.68, -1.5))]
        folds.append(("add", _limb(fang, [pick(0.5, 0.6), pick(0.45, 0.6), pick(0.29, 0.58)], 4), 0.05))
        folds.append(("add", _limb([L.p((s * 0.4, -1.62, -2.1)), L.p((s * 0.4, -1.8, -1.72)), L.p((s * 0.42, -1.76, -1.38))], [pick(0.42, 0.57), pick(0.38, 0.57), pick(0.29, 0.57)], 4), 0.05))
        if not config.FDM:
            for x, y, z, ln in ((0.2, -1.82, -0.5, 0.42), (1.02, -1.2, -0.45, 0.5), (0.8, -1.35, -2.0, -0.5)):
                folds.append(("add", L.cone((s * x, y, z), (s * x, y - 0.05, z - ln), 0.34, 0.25), 0.03))
    folds.append(("add", _limb([L.p((0, 0.0, -1.7)), L.p((0, -0.95, -1.78)), L.p((0, -1.8, -1.85)), L.p((0, -2.35, -2.35))], [pick(0.42, 0.6), pick(0.42, 0.6), pick(0.42, 0.6), pick(0.37, 0.6)], 5), 0.06))  # tongue
    # nose leaf: a spearhead with a midrib, leaning back
    N = Local(on(0, 0.28, -0.2), L.R @ rot_matrix(-20, 0, 0), L.s)
    t = pick(0.31, 0.5)

    def leaf(X, Y, Z):
        x, y, z = _in(N, X, Y, Z)
        w = np.interp(z, [-0.3, 0.1, 0.6, 1.0, 1.5, 1.9, 2.1], [0.3, 0.36, 0.56, 0.56, 0.4, 0.29, 0.27]) + pick(0.02, 0.12)
        q = np.abs(x)
        ridge = 0.17 * np.exp(-(x / 0.17) ** 2) * np.clip((2.2 - z) / 0.9, 0, 1)
        return smax(smax(q - w, np.abs(y) - t - ridge + pick(0.08, 0) * np.exp(-((q - 0.3) / 0.12) ** 2), 0.18), np.maximum(z - 2.15, -0.3 - z), 0.15) * 0.75 * N.s
    folds.append(("add", Func(leaf, N.c - 3.0, N.c + 3.0), 0.06))
    for s in (-1, 1):
        folds += _ear(L, s)
    g.apply_ops(folds)


def _wing(s, lift):
    """Mantled wing on side s: arm, wrist, thumb claw, three fingers, membranes with tension ridges and tears."""
    pick = config.fdm_pick
    v = lambda x, y, z: A([s * x, y, z + lift])  # noqa: E731
    root = A([s * 1.7, 1.7, 15.2])
    el, wr = v(5.3, 4.3, 19.9), v(6.6, 4.0, 26.0)
    tips = [v(11.6, 0.4, 24.4), v(11.5, 2.6, 16.6), v(9.0, 6.6, 9.6)]
    low = A([s * 1.5, 3.0, 9.4])
    bow = [A([s * 0.9, 0.4, 1.7]), A([s * 1.3, 1.1, 1.0]), A([s * 0.9, 1.3, 0.4])]
    fing = [_curve([wr, (wr + t) / 2 + b, t], 8) for t, b in zip(tips, bow)]
    arm = _curve([wr, el, root + A([0, 0.5, 0]), low], 6)
    ops = [("add", _limb([root, (root + el) / 2 + A([0, 0.5, -0.4]), el], [1.1, 0.82, 0.66]), 0.35),
           ("add", _limb([el, (el + wr) / 2 + A([s * 0.3, 0.2, 0]), wr], [0.66, 0.62, 0.52]), 0.1),
           ("add", Sphere(el, 0.78), 0.15), ("add", Sphere(wr, 0.72), 0.15),
           ("add", _limb([wr, wr + A([-s * 0.15, -0.8, 0.9]), wr + A([s * 0.1, -1.8, 0.9]), wr + A([s * 0.2, -2.3, 0.2])], [pick(0.46, 0.58), pick(0.44, 0.58), pick(0.38, 0.58), pick(0.31, 0.56)]), 0.1)]
    for F in fing:
        ops.append(("add", _limb(F[::4], [pick(0.5, 0.6), pick(0.46, 0.6), pick(0.43, 0.6), pick(0.35, 0.58)], 4), 0.1))
        ops.append(("add", Sphere(F[len(F) // 2], pick(0.55, 0.62)), 0.1))
    t = pick(0.76, 1.3)
    E = [polyline(F) for F in fing] + [polyline(arm)]
    tears = {(1, 0): (0.6, 0.24), (1, 1): (0.4, 0.3), (1, 2): (0.62, 0.26), (-1, 0): (0.42, 0.28), (-1, 1): (0.6, 0.26), (-1, 2): (0.42, 0.3)}
    for i in range(3):
        depth, sag, (v0, dv) = (0.2, 0.22, 0.3)[i], (0.8, 1.0, 1.1)[i], tears[(s, i)]
        edge = lambda q: 1 - depth * math.sin(math.pi * q) - dv * max(0.0, 1 - abs(q - v0) / 0.17)  # noqa: E731
        sh, at = _sheet(E[i], E[i + 1], t, edge, sag)
        ops += sh
        for q in ((0.33, 0.67) if i < 2 else (0.25, 0.5, 0.78)):
            ops.append(("add", _limb([at(u, q) for u in np.linspace(0.3, edge(q) - 0.02, 9)], [t * 0.5] + [t * 0.66] * 7 + [t * 0.55], 2), 0.12))
    sh = polyline([root, (root + wr) / 2 + A([s * 0.1, -0.5, 0.2]), wr])
    ops += membrane_ops(sh, polyline([root, el, wr]), t, nu=10, nv=3, sag=0.15, hint=(0, 1, 0), closed=True, k=0.03)
    return ops


# ------------------------------------------------------------------ regalia
def _collar(f):
    """Torn-out eyes on a cord: each a ball with a sunk pupil."""
    pick = config.fdm_pick
    n = pick(9, 7)
    P = []
    for i in range(n):
        a = (i / (n - 1) - 0.5) * 2.75
        o = A([0, -0.3 - 0.3 * math.cos(a), 15.6 - 1.45 * math.cos(a) ** 2])
        p = f.surface_point(o, (math.sin(a), -math.cos(a), 0), 4.0)
        if p is not None:
            P.append((p, _n(A([math.sin(a), -math.cos(a), 0.12]))))
    f.add(_limb([p + d * 0.1 + A([0, 0, 0.45]) for p, d in P], [pick(0.33, 0.5)] * len(P), 5), k=0.05)
    r = pick(0.62, 0.78)
    for p, d in P:
        c = p + d * 0.32
        f.add(Sphere(c, r), k=0.03)
    for p, d in P:
        c = p + d * 0.32
        f.sub(Ellipsoid(c + d * (r + 0.02), (0.27, 0.27, 0.2), _frame(d)), k=0.04)


def _loincloth(f):
    pick = config.fdm_pick
    belt = []
    for a in np.linspace(0, 2 * math.pi, 41):
        p = f.surface_point(A([0, 1.5, 10.2]), (math.sin(a), -math.cos(a), 0), 3.2)
        belt.append((p if p is not None else A([2.2 * math.sin(a), 1.5 - 2.0 * math.cos(a), 10.2])))
    for o in pick((-0.36, 0.36), (0.0,)):
        f.add(_limb([p + A([0, 0, o]) for p in belt], [pick(0.42, 0.66)] * 41, 2), k=0.05)
    # front panel, falling between the thighs onto the stone and over it
    y0 = min(p[1] for p in belt) - 0.15
    pts = A([[10.3, y0], [9.2, y0 - 0.45], [7.2, y0 - 0.65], [5.6, y0 - 1.0], [5.15, y0 - 1.7]])
    C = _curve(np.c_[np.zeros(5), pts[:, 1], pts[:, 0]], 6)
    t = pick(0.4, 0.58)
    for i in range(len(C) - 1):
        u = i / (len(C) - 2)
        d = C[i + 1] - C[i]
        R = _frame(d, (0, -1, 0.2))
        f.add(Box((C[i] + C[i + 1]) / 2, (1.15 + 0.3 * u, t, np.linalg.norm(d) / 2 + 0.25), 0.2, R), k=0.12)
    for s in (-1, 1):  # crossed bones, and the hem's fringe
        c = A([0, y0 - 1.0, 7.9])
        a, b = c + A([-0.85, 0.12, -s * 0.85]), c + A([0.85, 0.12, s * 0.85])
        f.add(Cone(a, b, pick(0.24, 0.34)), k=0.03)
        for e, q in ((a, -1), (b, 1)):
            for w in (-1, 1):
                f.add(Sphere(e + A([q * 0.12 + w * 0.16 * s, 0, q * s * 0.12 - w * 0.16]), pick(0.27, 0.34)), k=0.04)
    for i in range(pick(6, 4)):
        x = (i / (pick(6, 4) - 1) - 0.5) * 2.5
        f.add(Cone((x, y0 - 1.5, TOP + 0.3), (x * 1.15, y0 - 2.5, TOP + 0.12), pick(0.33, 0.45)), k=0.04)
    for s in (-1, 1):  # wristlets of two rows of beads
        d = _n(ELB[s] - WRI[s])
        R = _frame(d)
        for o in pick((0.35, 0.95), (0.6,)):
            m = pick(9, 7)
            for i in range(m):
                a = 2 * math.pi * i / m
                f.add(Sphere(WRI[s] + d * o + (R[:, 0] * math.cos(a) + R[:, 1] * math.sin(a)) * 0.72, pick(0.33, 0.45)), k=0.06)


def _knife_ops():
    """Sacrificial knife: a flint blade flaked in scallops, bound into a haft with a knob."""
    pick = config.fdm_pick
    ax = _n(A([-0.42, -0.1, 1.0]))
    c = WRI[-1] + A([0.0, -1.0, 0.55])
    R = _frame(ax, (0.35, -1, 0))
    K = Local(c, R, 1.0)
    L0, L1 = 1.6, 7.6

    def blade(X, Y, Z):
        x, y, z = _in(K, X, Y, Z)
        u = np.clip((z - L0) / (L1 - L0), 0, 1)
        w = np.interp(u, [0, 0.12, 0.35, 0.6, 0.85, 1], [0.6, 1.1, 1.5, 1.35, 0.8, 0.25]) + pick(0, 0.1)
        q = np.clip(np.abs(x) / w, 0, 1.2)
        nick = 0.07 * np.abs(np.sin(np.pi * z / 0.75 + (x > 0) * 1.3))
        th = pick(0.68, 0.88) - 0.26 * q
        scar = pick(0.07, 0.04) * np.abs(np.sin(np.pi * (z - 0.55 * np.abs(x)) / 0.95 + (x > 0) * 1.1 + (y > 0) * 0.8)) * np.clip(q * 2.5 - 0.4, 0, 1)
        return smax(smax(np.abs(x) - w + nick, np.abs(y) - th + scar, 0.12), np.maximum(z - L1, L0 - 0.6 - z), 0.15) * 0.7
    ops = [("add", K.cone((0, 0, -1.7), (0, 0, 1.6), 0.5, 0.58), 0.0), ("add", K.sphere((0, 0, -1.95), 0.8), 0.1),
           ("add", Func(blade, K.c - 9, K.c + 9), 0.08)]
    for z in pick((1.25, 1.65, 2.05), (1.4, 2.0)):
        ops.append(("add", Torus(K.p((0, 0, z)), ax, 0.5, pick(0.24, 0.32)), 0.05))
    return ops, c, ax


def _trophy_ops():
    """Hunahpu's head, hanging by its bound topknot."""
    L, pick = TROPHY, config.fdm_pick
    ops = [("add", L.ell((0, 0.3, 0.35), (1.3, 1.55, 1.4)), 0.0),
           ("add", L.ell((0, 0.35, 1.2), (1.05, 1.1, 1.1), rot_matrix(20, 0, 0)), 0.35),  # sloping, lengthened skull
           ("add", L.ell((0, -0.55, -0.75), (1.0, 0.9, 1.05)), 0.35),
           ("add", L.ell((0, -1.15, -1.5), (0.5, 0.45, 0.4)), 0.2),
           ("add", L.cone((0, 0.35, -0.7), (0, 0.45, -2.35), 0.92, 0.85), 0.2),
           ("add", _limb([L.p((0, -1.0, 0.95)), L.p((0, -1.5, 0.25)), L.p((0, -1.75, -0.35))], [0.25, 0.27, 0.36], 5), 0.12),  # one line, brow to nose tip
           ("sub", L.ell((0, -1.6, -0.98), (0.42, 0.45, pick(0.2, 0.26))), 0.05)]
    for s in (-1, 1):
        ops += [("add", L.sphere((s * 0.3, -1.4, -0.42), 0.24), 0.08),
                ("sub", L.ell((s * 0.55, -1.42, 0.1), (0.42, 0.3, 0.32)), 0.15),
                ("add", L.ell((s * 0.55, -1.12, 0.08), (0.42, 0.3, 0.32)), 0.04),  # shut lid
                ("add", _limb([L.p((s * 0.22, -1.38, 0.45)), L.p((s * 0.6, -1.35, 0.55)), L.p((s * 1.0, -0.95, 0.35))], [0.2, 0.22, 0.18], 4), 0.08),
                ("add", _limb([L.p((s * 0.2, -1.4, -0.08)), L.p((s * 0.55, -1.42, -0.17)), L.p((s * 0.92, -1.05, -0.05))], [0.15, 0.17, 0.14], 4), 0.03),  # lashes
                ("add", L.ell((s * 0.72, -0.95, -0.55), (0.42, 0.4, 0.36)), 0.2),
                ("add", _limb([L.p((s * 0.42, -1.32, -0.95)), L.p((0, -1.52, -0.74)), L.p((0, -1.52, -0.74)) + A([0, 0, 0.01])], [0.2, 0.22, 0.22], 3), 0.05),
                ("add", _limb([L.p((s * 0.42, -1.3, -1.0)), L.p((0, -1.46, -1.24)), L.p((0, -1.46, -1.24)) + A([0, 0, 0.01])], [0.2, 0.24, 0.24], 3), 0.05)]
        ax = L.R @ _n(A([s, -0.35, 0]))
        e = L.p((s * 1.35, -0.1, -0.45))
        ops += [("add", L.sphere((s * 1.2, 0.0, -0.4), 0.45), 0.1), ("add", Torus(e, ax, 0.4, pick(0.33, 0.42)), 0.05)]  # ear flare
        if not config.FDM:
            ops.append(("sub", Sphere(e + ax * 0.4, 0.24), 0.04))
    # hair combed up into the topknot, a band round it
    for i in range(pick(14, 9)):
        a = 2 * math.pi * i / pick(14, 9) + 0.2
        front = max(0.0, -math.cos(a) * -1.0)
        z0 = -0.6 + 1.75 * front ** 0.6 if math.cos(a) > 0 else -0.7
        P = [L.p((1.36 * math.sin(a), 0.3 - 1.42 * math.cos(a), z0)), L.p((1.3 * math.sin(a), 0.32 - 1.25 * math.cos(a), 1.15 + 0.2 * front)), L.p((0.75 * math.sin(a), 0.4 - 0.7 * math.cos(a), 2.15)), L.p((0.3 * math.sin(a), 0.4 - 0.3 * math.cos(a), 2.75))]
        ops.append(("add", _limb(P, [pick(0.32, 0.46), pick(0.36, 0.48), pick(0.36, 0.44), pick(0.34, 0.42)], 4), 0.05))
    ops.append(("add", Torus(L.p((0, 0.4, 2.55)), L.R[:, 2], 0.45, pick(0.32, 0.4)), 0.05))
    # torn neck
    ops.append(("sub", L.ell((0, 0.45, -3.0), (0.62, 0.6, 0.42)), 0.1))
    for i in range(pick(8, 6)):
        a = 2 * math.pi * i / pick(8, 6)
        ln = (0.55, 0.95, 0.35, 0.75)[i % 4]
        p = L.p((0.72 * math.sin(a), 0.45 - 0.7 * math.cos(a), -2.2))
        ops.append(("add", Cone(p, p + A([0.06 * math.sin(a), 0, -ln]), pick(0.4, 0.57), pick(0.36, 0.56)), 0.08))
    ops.append(("add", L.cone((0, 0.7, -2.0), (0, 0.75, -3.15), 0.4, 0.38), 0.05))  # stub of the spine
    return ops


# ------------------------------------------------------------------ platform and ground
def _skull(p, q, r):
    """Relief height of a carved skull at panel coordinates p, q in units of r (0 at its centre)."""
    p, q = p / r, q / r
    d = np.sqrt((p / 0.92) ** 2 + ((q - 0.18) / 0.8) ** 2)
    h = 0.62 * np.sqrt(np.clip(1 - d ** 2, 0, 1))
    jaw = np.clip((0.56 - np.abs(p)) / 0.12, 0, 1) * np.clip((q + 0.98) / 0.12, 0, 1) * np.clip((0.1 - q) / 0.1, 0, 1)
    h = np.maximum(h, 0.44 * jaw)
    for s in (-1, 1):
        h = h - 0.62 * np.clip(1.25 - np.sqrt(((p - s * 0.38) / 0.27) ** 2 + ((q - 0.12) / 0.27) ** 2), 0, 1) ** 0.6
    h = h - 0.4 * np.clip(1.2 - np.abs(p) / 0.13 - np.abs(q + 0.27) / 0.2, 0, 1)
    if not config.FDM:
        teeth = np.clip(1 - np.abs(np.abs((p / 0.22 + 0.5) % 1 - 0.5)) / 0.18, 0, 1) * (np.abs(p) < 0.52)
        h = h - 0.16 * teeth * (q < -0.45)
    return np.maximum(h - 0.3 * np.exp(-((q + 0.66) / 0.07) ** 2) * (np.abs(p) < 0.55), 0)


def _fret(p, q, w, hh):
    """Stepped fret (xicalcoliuhqui): 1 where the stone is raised. w: length of one unit; hh: half height."""
    n = 6
    c = np.floor((p / w % 1) * n)
    r = np.floor(np.clip((q + hh) / (2 * hh), 0, 0.999) * 4)
    M = A([[1, 1, 1, 1, 1, 0], [1, 0, 0, 0, 1, 0], [1, 0, 1, 1, 1, 0], [1, 0, 0, 0, 0, 0]])  # rows from the bottom
    return M[r.astype(int), c.astype(int)]


def _platform(f, seed):
    pick = config.fdm_pick
    nz = Noise3(1.1, seed)
    nf = Noise3(0.45, seed + 1)

    def step(hx, hy, z0, z1, kind):
        c = PC

        def fn(X, Y, Z):
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            x, y = X - c[0], Y - c[1]
            m, hh = (z0 + z1) / 2, (z1 - z0) / 2
            q = Z - m
            top = q > hh - pick(0.76, 1.15)  # plain moulding along the upper edge
            fx, fy = np.abs(x) - hx, np.abs(y) - hy
            p = np.where(fy > fx, x, y)  # along the nearer face
            if kind == "skulls":
                # four across the front and the back, three on each side
                n = np.where(fy > fx, 4, 3)
                half = np.where(fy > fx, hx, hy) - 0.25
                w = 2 * half / n
                pp = ((p + half) % w) - w / 2
                rel = 0.85 * _skull(pp, q + 0.36, 1.05) * (np.abs(p) < half)
            else:
                half = np.where(fy > fx, hx, hy)
                w = 2 * (half - 0.2) / np.round(2 * half / 3.9)
                rel = pick(0.3, 0.34) * _fret(p + half - 0.2, q + 0.36, w, hh - 0.36) * (np.abs(p) < half - 0.2)
            inset = np.where(top, 0.0, 0.38 - rel)
            d = np.maximum(fx, fy) + inset
            d = smax(d, np.abs(q) - hh, 0.25)
            wear = 0.09 * nz(X, Y, Z) + pick(0.03, 0.0) * nf(X, Y, Z)
            return (d + wear) * 0.7
        return Func(fn, (c[0] - hx - 0.4, c[1] - hy - 0.4, z0 - 0.3), (c[0] + hx + 0.4, c[1] + hy + 0.4, z1 + 0.4))
    f.add(step(LOWER[0], LOWER[1], -0.4, MID, "fret"), k=0.05)
    f.add(step(UPPER[0], UPPER[1], MID - 0.3, TOP, "skulls"), k=0.05)
    # chipped corners and a crack across the top
    for x, y, z, r in ((-6.2, -3.7, 5.0, 0.95), (6.3, 6.3, 4.9, 1.3), (-8.2, -5.5, 2.4, 1.1), (8.2, 1.5, 2.6, 0.8), (2.6, -5.7, 2.6, 0.65), (3.0, 8.2, 2.4, 0.8)):
        f.sub(Ellipsoid((x, y, z), (r, r * 0.8, r * 0.75), rot_matrix(20 * x, 15 * y, 40 * x)), k=0.08)
    for P in ([(-6.4, 1.6, TOP), (-4.4, 2.4, TOP), (-3.2, 4.0, TOP), (-3.6, 5.2, TOP), (-3.0, 6.6, TOP), (-3.2, 6.1, 3.6)], [(6.4, 2.8, TOP), (4.6, 3.4, TOP), (3.6, 5.0, TOP), (4.0, 6.5, TOP)]):
        f.sub(_limb(P, [pick(0.17, 0.25)] * len(P), 4), k=0.05)


def _ground(R, seed):
    def fn(X, Y, Z):
        q = np.sqrt(X * X + Y * Y)
        h = 0.05 + 0.85 * heightfield("flagstone", X[:, :, :1], Y[:, :, :1], seed) * np.clip((R - q) / 0.9, 0, 1)
        return (Z - np.maximum(h, -0.2)) * 0.75
    return Func(fn, (-R, -R, -0.7), (R, R, 1.0))


def _props(f):
    """The twin's blowgun, dropped across the flags, and the rubber ball his head will replace."""
    pick = config.fdm_pick
    a, b = A([-9.6, -4.6, 0.95]), A([1.9, -10.0, 0.95])
    d = _n(b - a)
    f.add(Cone(a, b, 0.66), k=0.08)
    for q, w in ((0.0, 0.55), (0.33, 0.35), (0.62, 0.35), (1.0, 0.55)):  # mouthpiece, cord bindings, muzzle
        c = a + (b - a) * q
        for o in ((-0.3, 0.05, 0.4) if w < 0.5 else (0.0,)):
            f.add(Torus(c + d * o, d, 0.62, pick(0.2, 0.28) if w < 0.5 else 0.3), k=0.05)
    for e, s in ((a, -1), (b, 1)):
        f.sub(Cone(e + d * s * pick(0.45, 0.6), e + d * s * 1.5, pick(0.32, 0.36)), k=0.04)
    c, r = A([5.9, -7.4, 1.65]), 1.75
    f.add(Sphere(c, r), k=0.08)
    for n in pick(((1, 0.3, 0.4), (-0.4, 1, 0.5), (0.2, -0.5, 1), (0.8, -0.8, 0.1)), ((1, 0.3, 0.4), (-0.4, 1, 0.5))):  # wound strips of rubber
        f.sub(Torus(c, _n(A(n, float)), r + 0.02, pick(0.13, 0.18)), k=0.05)


def build(seed=1554):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    f = Field((-R, -R, -0.7), (R, R, 30.0), config.vox(0.08))
    rng = np.random.default_rng(seed)
    _body(f)
    f.add(Cone((0, -0.6, 15.6), HEAD.p((0, 0.5, -0.4)), 1.65, 1.5), k=0.3)
    _fur(f, seed)
    _ruff(f, rng)
    _loincloth(f)
    _collar(f)
    for s, lift in ((-1, 0.5), (1, 0.0)):
        f.apply_ops(_wing(s, lift))

    def merge(sculpt, lo, hi, k):
        """Parts built on their own grid, so that their cuts do not reach the body."""
        g = Field(lo, hi, f.h)
        sculpt(g)
        lo, hi = A(lo) + 0.2, A(hi) - 0.2
        f.apply(Func(lambda X, Y, Z: g.sample(np.stack([q.ravel() for q in np.broadcast_arrays(X, Y, Z)], 1)).reshape(np.broadcast_shapes(X.shape, Y.shape, Z.shape)), lo, hi), k=k)
    merge(_head, HEAD.c - (6.2, 4.6, 4.2), HEAD.c + (6.2, 4.0, 8.2), 0.08)
    kn, c, ax = _knife_ops()
    f.apply_ops(kn + _fist(WRI[-1], c, ax, (0.1, 1, -0.3), 1.0, 1, 0.5))
    merge(lambda g: g.apply_ops(_trophy_ops()), TROPHY.c - 4, TROPHY.c + 4, 0.03)
    top = TROPHY.p((0, 0.4, 2.5))
    c = A([6.05, -6.35, 15.3])
    f.add(_limb([top, (top + c) / 2, c, c + A([0.2, -0.2, 1.4]), c + A([0.7, -0.9, 2.3]), c + A([1.0, -1.5, 1.7])], [0.5, 0.5, 0.5, 0.58, 0.58, config.fdm_pick(0.37, 0.58)], 6), k=0.08)
    f.apply_ops(_fist(WRI[1], c, (0.05, 0.05, 1), (0.0, 1, 0.1), 1.0, -1, 0.4))
    _platform(f, seed)
    _feet(f)
    f.add(_ground(R_top, seed + 3), k=0.05)
    _props(f)
    X, Y, Z = f.grid()
    q = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, q - np.where(Z < 0.6, R_top - 0.12, R - 0.1)).astype(np.float32)
    f.fill_voids()
    HEAD_TOP = float(HEAD.p((0, 0.35, 1.95))[2])
    m = f.to_manifold().simplify(config.vox(0.009))
    m = bevel_base(META["diam"]) + m.translate((0, 0, H))
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in sorted(parts, key=lambda p: p.volume())[:-1]])
        m = max(parts, key=lambda p: p.volume())
    return m


def measure_height(m):
    """Crown of the skull above the base top (ears and wings excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/camazotz.py",
#  "items": [
#   {"id": "detail:camazotz", "name": "Camazotz", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.7, "preview": "dnd-minis/previews/detail/camazotz.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["caves", "underdark"],
#     "features": ["bat wings", "blowgun", "claws", "enormous ears", "eyeball collar", "fangs", "leaf nose", "rubber ball", "severed head", "skull rack", "temple platform"],
#     "gear": ["eyeball collar", "loincloth", "severed head"],
#     "origin": ["latin american"],
#     "pose": ["squatting on a temple platform, knife drawn back, holding out a head"],
#     "race": ["camazotz"],
#     "role": ["death bat"],
#     "weapons": ["bite", "claws", "flint knife"]}}
#  ]}
# ///

"""Tsurube-otoshi, Medium, 25 mm base: the "well-bucket drop" of Japanese folklore, a giant severed-looking head that
waits in the crown of a roadside tree, drops on a passer-by like a bucket down a well, and hauls the meal back up.

Second detail pass, sculpted from scratch:
- Pose: it has just dropped. The hair rope is taut, the loose hair still streams upward from the fall, and the last
  traveller is already in its mouth up to the thighs, legs kicking.
- Head: a leering giant's face with one eye wider than the other, flying brows, a hooked, warty nose, furrowed cheeks,
  big peg teeth with gaps, a lolling tongue.
- Hair: locks swept up over the skull into a loose rope of five strands, wound round the bough and knotted there.
- Tree: an old pine leaning over the road, plated bark, a hollow, gnarled roots, tufts of needles.
- Base: a rutted road with his straw hat, his staff and his cloth bundle.
In FDM the needles, hair ends, toes and teeth are thicker and fewer, and wrinkles and straw grain are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.yokaikit import A, bark, finish, grass, sandal_foot, straw_hat, top_at

META = {"name": "Tsurube-otoshi", "diam": 25.0, "size": "M", "height": 27.7, "color": (150, 120, 96)}
TAGS = {"category": "monster", "race": "tsurube-otoshi", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bite"], "gear": [], "armor": "none",
        "features": ["giant head", "hangs by its hair", "grinning teeth", "lurks in trees", "swallowed traveller", "pine tree"],
        "pose": "dropped from a pine bough on a rope of hair, a traveller's legs kicking from its mouth"}

HEAD = Local((-1.5, -2.3, 9.3), rot_matrix(-4, 9, -10), 1.0)
TRUNK = [(6.0, 6.4, -0.6), (7.0, 6.7, 5.0), (6.9, 6.0, 11.0), (5.6, 4.6, 16.5), (3.0, 2.4, 20.6), (-0.6, -0.4, 22.3), (-4.6, -1.8, 21.9), (-8.2, -2.2, 23.4)]
KNOT = A([-1.0, -0.65, 22.35])  # where the hair holds the bough


def _road(f, R, seed):
    pick = config.fdm_pick
    n1, n2, n3 = Noise3(3.4, seed), Noise3(1.1, seed + 1), Noise3(0.55, seed + 2)

    def fn(X, Y, Z):
        O = 0 * Z
        a = n1(X, Y, O)
        c = Y * 0.92 + 0.38 * X + 0.5 * a  # across the road
        rut = np.exp(-((c + 8.6) / 0.62) ** 2) + np.exp(-((c + 3.4) / 0.62) ** 2)
        h = 0.42 + 0.2 * a + 0.1 * n2(X, Y, O) + pick(0.05, 0) * n3(X, Y, O) - 0.36 * rut + 0.5 * np.clip((c - 1.0) / 4, 0, 1)
        q = np.clip((R - 0.2 - np.sqrt(X * X + Y * Y)) / 0.8, 0, 1)
        return (Z - 0.02 - h * q) * 0.8
    f.add(Func(fn, (-R, -R, -0.7), (R, R, 1.8)))


def _tree(f, rng):
    pick = config.fdm_pick
    f.add(bark(TRUNK, [2.7, 2.0, 1.85, 1.65, 1.4, 1.2, 0.95, 0.6], 11, pick(0.26, 0.2), pick((1.3, 2.3), (1.8, 3.0))), k=0.0)
    # roots
    for i, (a, L, w) in enumerate(((200, 5.6, 1.15), (250, 5.0, 1.0), (300, 3.8, 0.9), (155, 5.4, 1.0), (105, 4.0, 0.9), (35, 2.7, 0.9))):
        t = math.radians(a)
        o, s = A([math.cos(t), math.sin(t), 0]), A([-math.sin(t), math.cos(t), 0])
        c = A(TRUNK[0]) * A([1, 1, 0])
        P = [c + A([0.3, 0.1, 3.6]) + o * 1.1, c + o * 2.4 + A([0, 0, 1.4]), c + o * (L * 0.68) + s * 0.6 * (-1) ** i + A([0, 0, 0.75]), c + o * L - s * 0.3 * (-1) ** i + A([0, 0, 0.0])]
        f.add(bark(P, [0.7, w, w * 0.8, 0.5], 40 + i, pick(0.16, 0.0), (0.9, 1.7), 0.35), k=0.35)
    # a hollow with a rolled lip, and the stub of a lost limb
    c = A([5.85, 5.2, 9.0])
    n = _n(A([-0.75, -0.75, 0.1]))
    f.add(Torus(c + n * 0.05, n, 1.05, 0.42), k=0.3)
    f.sub(Ellipsoid(c + n * 0.3, (0.75, 0.75, 1.0)), k=0.15)
    f.add(_limb([(6.8, 5.8, 13.4), (8.3, 5.9, 14.6), (9.3, 5.6, 14.9)], [0.95, 0.75, 0.62]), k=0.3)
    # boughs
    tw = pick(0.45, 0.58)
    for P in ([(5.4, 4.4, 16.8), (7.6, 4.6, 19.6), (8.8, 3.6, 21.8)], [(4.0, 3.2, 19.4), (4.2, 5.6, 22.2), (3.0, 7.4, 23.6)], [(2.0, 1.6, 21.2), (3.0, -0.4, 23.6), (4.6, -1.8, 24.8)], [(-4.4, -1.7, 22.0), (-5.6, 0.8, 23.8), (-6.4, 2.4, 24.4)]):
        f.add(_limb(P, [0.9, 0.62, tw], 6), k=0.3)
    # needles: spiky tufts turned up toward the light
    r = pick(0.31, 0.57)
    for i, (x, y, z, s) in enumerate(((8.8, 3.6, 21.9, 1.15), (8.9, 5.8, 20.3, 0.95), (7.2, 3.0, 21.0, 0.9), (3.0, 7.4, 23.6, 1.15), (4.9, 6.4, 22.4, 0.95), (4.6, -1.8, 24.9, 1.15), (2.6, 0.0, 24.3, 0.95), (4.9, 0.6, 23.4, 0.9),
                                      (-8.4, -2.2, 23.6, 1.15), (-6.6, -2.4, 23.3, 0.95), (-6.4, 2.4, 24.4, 1.1), (-5.0, 0.4, 24.0, 0.9), (9.3, 5.6, 15.1, 0.85), (1.3, 2.6, 22.6, 0.9))):
        c = A([x, y, z])
        f.add(Ellipsoid(c + A([0, 0, 0.1]), (0.95 * s, 0.95 * s, 0.62 * s)), k=0.25)
        n = pick(17, 9)
        for j in range(n):
            t = (j + 0.5) / n
            el = math.asin(1 - 1.12 * t)
            a = 2.4 * j + i
            d = A([math.cos(a) * math.cos(el), math.sin(a) * math.cos(el), math.sin(el)])
            f.add(_limb([c + d * 0.4, c + d * s * (1.35 + 0.15 * math.sin(5 * j))+A([0,0,.12]), c + d * s * (1.95 + 0.2 * math.sin(7 * j)) + A([0, 0, 0.35])], [r * 1.15, r * 1.05, r * 0.98], 2), k=0.05)


def _head(f):
    L, pick = HEAD, config.fdm_pick
    f.add(L.ell((0, 0.3, 1.0), (4.6, 4.6, 4.3)), k=0.0)
    f.add(L.ell((0, -0.7, -1.7), (3.7, 3.5, 3.4)), k=0.9)
    ops = []
    ad = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    cut = lambda p, k: ops.append(("sub", p, k))  # noqa: E731
    ad(_limb([L.p((-3.7, 0.0, -1.2)), L.p((-3.35, -2.2, -4.0)), L.p((0, -4.2, -5.35)), L.p((3.35, -2.2, -4.0)), L.p((3.7, 0.0, -1.2))], [1.0, 1.15, 1.25, 1.15, 1.0], 8), 0.6)
    ad(L.ell((0, -4.3, -5.7), (1.35, 1.0, 0.95)), 0.4)  # chin
    # mouth: gaping, the corners dragged up into the grin
    cut(L.ell((0, -4.0, -2.75), (3.0, 2.8, 1.75)), 0.25)
    cut(_limb([L.p((-3.75, -2.35, -1.3)), L.p((-2.3, -4.1, -2.3)), L.p((0, -4.9, -2.8)), L.p((2.3, -4.1, -2.3)), L.p((3.75, -2.35, -1.3))], [0.35, 0.8, 1.0, 0.8, 0.35], 8), 0.2)
    # lips
    ad(_limb([L.p((-3.9, -2.45, -0.95)), L.p((-2.2, -4.05, -1.0)), L.p((0, -4.75, -1.0)), L.p((2.2, -4.05, -1.0)), L.p((3.9, -2.45, -0.95))], [0.45, 0.5, 0.52, 0.5, 0.45], 8), 0.2)
    ad(_limb([L.p((-3.9, -2.4, -1.35)), L.p((-2.5, -3.9, -3.75)), L.p((0, -4.95, -4.6)), L.p((2.5, -3.9, -3.75)), L.p((3.9, -2.4, -1.35))], [0.42, 0.55, 0.62, 0.55, 0.42], 8), 0.2)
    # teeth: broad pegs, uneven, some gone
    for z, dz, xs in ((-1.45, -1, (-2.6, -1.55, -0.45, 0.65, 2.55)), (-4.15, 1, (-2.1, -1.05, 0.15, 2.0))):
        for i, x in enumerate(xs):
            h = (0.95, 1.2, 0.95, 1.15, 0.85)[i] * (1.0 if dz < 0 else 0.85)
            y = -4.35 + 0.17 * x * x
            zz = z + (0.05 * x * x if dz > 0 else 0.02 * x * x)
            ad(L.box((x, y, zz + dz * h * 0.42), (pick(0.47, 0.55), pick(0.42, 0.55), h * 0.72), 0.17, rot_matrix(0, 5 * math.sin(3 * i + dz), 17 * x)), 0.05)
    # tongue over the lower lip
    ad(_limb([L.p((-0.9, -1.8, -3.6)), L.p((-1.2, -4.1, -3.35)), L.p((-1.6, -5.6, -4.0)), L.p((-1.9, -6.0, -5.4)), L.p((-2.2, -5.9, -6.5))], [1.0, 0.95, 0.8, 0.72, 0.5], 8), 0.12)
    ad(_limb([L.p((-0.5, -4.1, -3.4)), L.p((-0.9, -5.5, -4.1)), L.p((-1.3, -5.9, -5.4))], [0.8, 0.7, 0.6], 8), 0.2)
    # nose
    ad(_limb([L.p((0, -4.1, 1.9)), L.p((0.1, -5.2, 0.9)), L.p((0.0, -6.2, -0.15))], [0.6, 0.72, 1.0], 6), 0.35)
    for s in (-1, 1):
        ad(L.ell((s * 0.95, -5.2, -0.25), (0.68, 0.8, 0.6)), 0.15)
        cut(L.sphere((s * 0.52, -5.95, -0.95), pick(0.33, 0.36)), 0.1)
        # sockets, eyes, lids
        big = 1.0 if s < 0 else 1.2
        c = A([s * 1.95, -3.75, 1.35])
        cut(L.ell(c + A([0, -0.6, 0]), (1.5 * big, 1.0, 1.35 * big)), 0.3)
        ad(L.sphere(c + A([0, 0.05, 0]), 1.12 * big), 0.05)
        up = 0.85 if s < 0 else 1.2
        ad(_limb([L.p(c + A([-s * 1.25, -0.55, up - 0.55])), L.p(c + A([-s * 0.4, -1.12 * big, up * 0.9])), L.p(c + A([s * 0.6, -0.95 * big, up])), L.p(c + A([s * 1.35, -0.05, up - 0.35]))], [pick(0.33, 0.52), pick(0.4, 0.56), pick(0.4, 0.56), pick(0.33, 0.52)], 6), pick(0.1, 0.3))
        ad(_limb([L.p(c + A([-s * 1.2, -0.6, -0.4])), L.p(c + A([0, -0.85 * big, -1.12 * big])), L.p(c + A([s * 1.3, -0.05, -0.45]))], [pick(0.32, 0.52), pick(0.4, 0.56), pick(0.32, 0.52)], 6), pick(0.1, 0.3))
        cut(L.sphere(c + A([-s * 0.12, -1.22 * big, 0.02]), pick(0.36, 0.42)), 0.04)
        ad(L.ell((s * 2.75, -3.05, -0.45), (1.25, 1.1, 0.95)), 0.35)  # cheek pushed up by the grin
        # brow and its hairs, blown up by the fall
        lift = 0.0 if s < 0 else 0.7
        B = [A([s * 0.45, -4.75, 2.1 + lift * 0.4]), A([s * 1.7, -4.55, 3.1 + lift]), A([s * 3.3, -3.2, 3.2 + lift])]
        ad(_limb([L.p(b) for b in B], [0.55, 0.72, 0.5], 6), 0.25)
        for j, t in enumerate(pick((0.1, 0.35, 0.6, 0.85, 1.0), (0.2, 0.6, 1.0))):
            b = B[0] * (1 - t) ** 2 + B[1] * 2 * t * (1 - t) + B[2] * t * t + A([0, 0, 0.25])
            ad(_limb([L.p(b), L.p(b + A([s * 0.35, -0.4, 0.7])), L.p(b + A([s * 0.95, -0.25, 1.35 + 0.3 * t]))], [0.45, 0.4, pick(0.31, 0.57)], 4), 0.1)
        # ear
        e = A([s * 4.55, 0.0, 0.2])
        ad(L.ell(e, (0.5, 1.0, 1.55), rot_matrix(-12, 0, s * 25)), 0.2)
        ad(_limb([L.p(e + A([s * 0.2, -0.6, -1.3])), L.p(e + A([s * 0.45, 0.6, -0.9])), L.p(e + A([s * 0.65, 1.05, 0.5])), L.p(e + A([s * 0.45, 0.35, 1.6])), L.p(e + A([s * 0.15, -0.7, 1.1]))], [0.42, 0.36, 0.36, 0.38, 0.34], 6), 0.12)
        cut(L.ell(e + A([s * 0.5, -0.25, 0.1]), (0.3, 0.4, 0.75)), 0.12)
        if not config.FDM:
            cut(_limb([L.p((s * 1.35, -5.0, 0.1)), L.p((s * 2.8, -4.35, -0.8)), L.p((s * 4.05, -2.6, -1.5))], [0.1, 0.17, 0.1], 6), 0.12)
            for j in range(3):  # crow's feet
                cut(_limb([L.p((s * 3.35, -2.95, 1.35 + 0.1 * j)), L.p((s * 4.0, -2.2, 1.1 + 0.65 * j))], [0.13, 0.07], 4), 0.08)
            for j in range(2):  # bags under the eyes
                cut(_limb([L.p((s * 0.95, -4.6, 0.05 - 0.4 * j)), L.p((s * 2.0, -4.35, -0.2 - 0.35 * j)), L.p((s * 3.1, -3.5, 0.2 - 0.4 * j))], [0.06, 0.11, 0.06], 5), 0.08)
    if not config.FDM:
        for j in range(3):
            z = 3.0 + 0.62 * j
            y = -math.sqrt(max(4.6 ** 2 * (1 - ((z - 1) / 4.3) ** 2), 0)) + 0.3
            cut(_limb([L.p((-1.6, y + 0.35, z + 0.1)), L.p((-0.6, y - 0.02, z - 0.15)), L.p((0.5, y - 0.02, z + 0.1)), L.p((1.7, y + 0.35, z + 0.35))], [0.08, 0.15, 0.15, 0.08], 6), 0.1)
        for x, y, z, r in ((-1.9, -4.75, -4.95, 0.3), (2.9, -3.6, -3.1, 0.34), (0.75, -6.55, 0.35, 0.28), (3.6, -2.5, 0.0, 0.3)):  # warts
            ad(L.sphere((x, y, z), r + 0.05), 0.08)
    # stubble locks of the beard, blown back along the jaw
    for i, (x, y, z) in enumerate(pick(((-2.9, -2.9, -4.5), (-1.3, -4.4, -5.9), (0.4, -4.8, -6.2), (1.9, -4.0, -5.5), (3.1, -2.6, -4.3)), ((-2.6, -3.0, -4.8), (0.3, -4.6, -6.0), (2.7, -3.0, -4.7)))):
        o = _n(A([x, -1.0, -1.6]))
        ad(_limb([L.p((x, y + 0.4, z + 0.2)), L.p(A([x, y, z]) + o * 0.8), L.p(A([x, y, z]) + o * 1.3 + A([0.5 * np.sign(x), 0.3, 0.5]))], [0.6, 0.45, pick(0.31, 0.57)], 5), 0.12)
    f.apply_ops(ops)


def _hair(f, rng):
    L, pick = HEAD, config.fdm_pick
    top = L.p((0, 0.9, 5.0))
    tip = pick(0.32, 0.57)
    # cap swept up from the hairline to the crown
    n = pick(22, 15)
    for i in range(n):
        a = 2 * math.pi * i / n
        y = -math.cos(a)
        front = max(0.0, -y)
        z0 = -2.6 + 6.0 * front ** 0.8 if y < 0.0 else -2.4 - 0.9 * y + 0.75 * math.sin(2.7 * i)
        P = []
        for t in (0, 0.33, 0.66, 1.0):
            z = z0 + (4.9 - z0) * t
            q = math.sqrt(max(1 - ((z - 1.0) / 4.55) ** 2, 0.03))
            tw = 0.25 * t
            P.append(L.p((4.75 * q * math.sin(a + tw), 0.35 - 4.75 * q * math.cos(a + tw), z)))
        P[-1] = top + (P[-1] - top) * 0.6
        f.add(_limb([P[0], P[1], P[2], P[3], top + A([0.55 * math.sin(a + 0.8), -0.55 * math.cos(a + 0.8), 1.6])], [tip, 0.72, 0.8, 0.7, 0.45], 7), k=0.1)
    # finer strands lying across them down the back
    for i in range(pick(15, 0)):
        a = math.radians(98 + 164 * i / 14)
        P = []
        for t in (0, 0.25, 0.5, 0.75, 1.0):
            z = -2.9 + 0.9 * math.sin(4.1 * i) + 7.2 * t
            q = math.sqrt(max(1 - ((z - 1.0) / 4.75) ** 2, 0.05))
            b = a + 0.13 * math.sin(6 * t + 2.3 * i) + 0.25 * t
            P.append(L.p((5.25 * q * math.sin(b), 0.35 - 5.25 * q * math.cos(b), z)))
        f.add(_limb(P, [tip, 0.42, 0.45, 0.42, 0.34], 6), k=0.08)
    # rope: loose strands twisting up to the bough
    m = 5
    ax = KNOT + A([0, 0, -1.0]) - top
    u = _n(np.cross(ax, (0, 1, 0)))
    v = np.cross(_n(ax), u)
    for i in range(m):
        P = []
        for t in np.linspace(-0.04, 1, 13):
            a = 2 * math.pi * (i / m + 1.35 * t) + 0.25 * math.sin(6 * t + i)
            q = 1.45 - 1.05 * min(1, max(0, t) * 1.6) ** 0.7 + 0.42 * min(1, t * 2) + 0.2 * math.sin(math.pi * t)
            P.append(top + ax * t + (u * math.cos(a) + v * math.sin(a)) * q)
        f.add(_limb(P, [0.72 + 0.07 * math.sin(2 * i), 0.62, 0.56, 0.55, 0.58], 4), k=0.05)
    # wound round the bough, knotted, the ends flying
    d = _n(A(TRUNK[6]) - A(TRUNK[4]))
    for i, o in enumerate(pick((-1.35, -0.45, 0.45, 1.35), (-1.1, 0.0, 1.1))):
        c = KNOT + d * o - A([0, 0, 0.08 * o * o])
        f.add(Torus(c, _n(d + A([0.1, 0.25 * (-1) ** i, 0.1])), 1.38, pick(0.46, 0.55)), k=0.05)
    k = KNOT + A([0.2, -1.55, 0.35])
    f.add(Ellipsoid(k, (0.95, 0.7, 0.8)), k=0.1)
    for e in ((-1.6, -2.4, 1.9), (0.3, -2.9, 1.0), (1.9, -2.3, 2.6), (-0.5, -1.4, 3.3)):
        e = A(e)
        f.add(_limb([k, k + e * 0.45 + A([0, 0, 0.35]), k + e * A([1, 0.55, 0.9])], [0.55, 0.45, tip], 5), k=0.08)
    # loose locks still streaming upward from the drop
    for i, (a, h, o) in enumerate(((78, 8.0, 3.0), (100, 6.4, 3.8), (125, 8.8, 2.8), (155, 7.0, 2.6), (205, 8.4, 2.4), (232, 6.6, 3.0), (258, 8.8, 3.4), (282, 7.2, 3.9), (55, 5.8, 2.4), (303, 5.8, 2.6))):
        if config.FDM and i in (3, 8, 9):
            continue
        t = math.radians(a)
        o2 = A([math.sin(t), -math.cos(t), 0])
        s = A([math.cos(t), math.sin(t), 0]) * (-1) ** i
        b = A([0, 0.3, 1.6]) + o2 * 4.3
        P = [L.p(b - A([0, 0, 1.0]) - o2 * 0.2), L.p(b + o2 * 0.9 + A([0, 0, 0.9])), L.p(b + o2 * o * 0.62 + s * 0.6 + A([0, 0, h * 0.42])), L.p(b + o2 * o * 0.5 - s * 0.35 + A([0, 0, h * 0.74])), L.p(b + o2 * o * 0.95 + s * 0.7 + A([0, 0, h]))]
        f.add(_limb(P, [0.6, 0.85, 0.7, 0.52, tip], 7), k=0.15)
        f.add(_limb([P[1], P[2] + s * 0.5, P[3] + s * 0.9 + o2 * 0.3 - A([0, 0, 0.8])], [0.6, 0.5, tip], 6), k=0.12)


def _legs(f):
    """The traveller, swallowed to the thighs: leggings, straw sandals."""
    L, pick = HEAD, config.fdm_pick
    ops = []
    for s, hip, kn, an, fw in ((1, (1.0, -2.4, -2.6), (2.0, -6.7, -2.75), (2.9, -6.9, -6.2), (0.35, -0.75, -0.75)),
                               (-1, (0.2, -2.4, -2.9), (0.1, -6.8, -4.0), (-0.3, -7.6, -7.0), (-0.15, -0.8, -0.65))):
        hip, kn, an = L.p(hip), L.p(kn), L.p(an)
        ops.append(("add", _limb([hip, hip * 0.45 + kn * 0.55, kn], [1.25, 1.05, 0.88], 6), 0.08))
        d = _n(an - kn)
        ops.append(("add", _limb([kn, kn * 0.62 + an * 0.38, an], [0.82, 0.98, 0.6], 6), 0.12))
        ops.append(("add", Sphere(kn + _n(kn - hip) * 0.2, 0.85), 0.12))
        if not config.FDM:
            for t in (0.22, 0.45, 0.68, 0.9):  # wound leggings
                c = kn + (an - kn) * t
                ops.append(("add", Torus(c, _n(d + A([0.25, 0, 0.1])), 0.93 - 0.32 * abs(t - 0.38) ** 0.8, 0.15), 0.08))
        for t in pick((0.35, 0.62), ()):  # rucked cloth on the thigh
            c = hip + (kn - hip) * t
            ops.append(("add", Torus(c, _n(kn - hip + A([0.8, 0, 0.9])), 1.05, 0.2), 0.12))
        ops += sandal_foot(an, fw, -d + A([0, -0.2, 0]), 1.0)
    f.apply_ops(ops)


def _belongings(f, rng):
    pick = config.fdm_pick
    p = top_at(f, -7.4, -6.0)
    straw_hat(f, p + A([0, 0, 0.45]), rot_matrix(14, -16, 0), 2.7, 1.5)
    # staff across the road
    a, b = A([2.6, -10.0, 0.75]), A([9.8, -3.6, 0.95])
    f.add(_limb([a, a * 0.5 + b * 0.5 + A([0.12, -0.1, 0.05]), b], [pick(0.42, 0.55)] * 3, 6), k=0.08)
    f.add(Sphere(b, 0.62), k=0.1)
    # bundle, tied at the top, one corner spilling rice balls
    c = top_at(f, 7.6, -1.2) + A([0, 0, 0.9])
    f.add(Ellipsoid(c, (1.6, 1.4, 1.15)), k=0.1)
    f.add(Sphere(c + A([0, 0, 1.15]), 0.55), k=0.15)
    for s in (-1, 1):
        f.add(_limb([c + A([0, 0, 1.2]), c + A([s * 0.9, -0.2, 1.9]), c + A([s * 1.6, -0.4, 1.45])], [0.45, 0.5, pick(0.33, 0.57)], 5), k=0.08)
        for t in pick((-0.5, 0.5), ()):
            f.sub(_limb([c + A([s * 0.2, t * 0.4, 1.25]), c + A([s * 1.0, t * 1.6, 0.85]), c + A([s * 1.5, t * 2.0, -0.2])], [0.08, 0.15, 0.06], 5), k=0.1)


def _verge(f, rng):
    """Grass and stones, set before anything else lies on the road."""
    for x, y in ((-9.3, 1.5), (-7.6, 5.4), (-3.5, 9.6), (1.0, 9.9), (9.5, 0.6), (-10.3, -1.4), (9.0, 2.6)):
        grass(f, rng, x, y, 6, 1.9)
    for i in range(16):
        a, q = rng.uniform(0, 2 * math.pi), rng.uniform(5, 10.6)
        x, y = q * math.cos(a), q * math.sin(a)
        r = rng.uniform(0.35, 0.7)
        f.add(Ellipsoid(top_at(f, x, y) + A([0, 0, 0.05]), (r * 1.2, r, r * 0.7), rot_matrix(0, 0, 50 * i)), k=0.06)


def build(seed=6619):
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    f = Field((-R, -R, -0.7), (R, R, 28.0), config.vox(0.0915))
    _road(f, R_top, seed)
    _verge(f, rng)
    _tree(f, rng)
    _belongings(f, rng)
    b = Field((-R, -R, -0.7), (R, R, 28.0), f.h)
    _head(b)
    _hair(b, rng)
    _legs(b)
    f.d = -np.maximum(-f.d, -b.d)
    return finish(f, META["diam"], "tsurube_otoshi", config.vox(0.006))


def measure_height(m):
    """Highest point above the base top (the pine; the crown of the head is at 14.5 mm)."""
    return m.bounding_box()[5] - base_dims(META["diam"])[1]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tsurube_otoshi.py",
#  "items": [
#   {"id": "detail:tsurube_otoshi", "name": "Tsurube-otoshi", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.7, "preview": "dnd-minis/previews/detail/tsurube_otoshi.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest"],
#     "features": ["giant head", "grinning teeth", "hangs by its hair", "lurks in trees", "pine tree", "swallowed traveller"],
#     "origin": ["japanese"],
#     "pose": ["dropped from a pine bough on a rope of hair, a traveller's legs kicking from its mouth"],
#     "race": ["tsurube-otoshi"],
#     "role": ["ambusher"],
#     "weapons": ["bite"]}}
#  ]}
# ///

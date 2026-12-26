"""Ippon-datara, Medium, 25 mm base: the one-eyed, one-legged smith spirit of Japanese (Kii, Nara) folklore, said to be
the ghost of a smith who lost an eye watching the furnace and a leg pumping the great foot-bellows (tatara). It is met
on the twentieth of the twelfth month, and leaves single footprints a foot wide in the snow.

Second detail pass, sculpted from scratch:
- Pose: hunched over the anvil on its one bent leg, the sledge hauled up behind its head for the next blow, the other
  hand pinning a half-forged blade with the tongs.
- Head: one huge staring eye (iris with rays, pupil, heavy lids) under a knotted scowl, a squashed nose, a gritted
  snarl with two tusks, a tufted beard, a twisted headband, and a mane that runs down the spine.
- Body: a heavily muscled torso and arms with scars and burn marks, a ragged waistcloth with a rope belt, and a scorched
  leather apron over the knee; a colossal foot with horny nails.
- Hammer: a square sledge with two iron bands, a chamfered, dented face and a wedge peen.
- Base: a clay tatara furnace in flames with tuyere holes and a tapped slag run, the treadle bellows with its duct, an
  anvil on a stump with sparks bursting from it, and one giant footprint in the snow.
In FDM the teeth and hair are fewer and thicker, the sparks blunt, and the scars, the stitching and the iris rays are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smax, smin
from detailed.canine import _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.tengu import Sheet, _rock

META = {"name": "Ippon-datara", "diam": 25.0, "size": "M", "height": 25.0, "color": (164, 124, 100)}
TAGS = {"category": "monster", "race": "ippon_datara", "creature_type": "giant", "role": "smith spirit",
        "weapons": ["cross-peen sledge hammer"],
        "gear": ["tongs", "anvil", "foot-bellows", "leather apron", "headband", "tatara furnace"], "armor": "none",
        "features": ["one huge eye", "one leg", "forge", "muscled arms", "scars", "burn scars", "tusks", "tuyeres",
                     "slag run", "star-burst sparks", "giant footprint", "snow"],
        "pose": "hunched on one leg over the anvil, sledge hauled up overhead, tongs pinning a blade"}
HEAD_TOP = None
A = np.array
PELVIS = A([0.7, 2.6, 11.6])
CHEST = A([0.2, 0.4, 17.2])
TORSO = Local(CHEST, rot_matrix(26, 8, -12))
HEAD = Local((0.0, -4.3, 21.3), rot_matrix(8, 0, -6), 1.0)
KNEE = A([1.7, -1.6, 7.6])
ANKLE = A([1.5, 2.4, 2.3])
FOOT = Local((1.4, 0.2, 0.75), rot_matrix(0, 0, -3))
SH_R, SH_L = TORSO.p((-4.1, 0.3, 2.2)), TORSO.p((4.1, 0.0, 2.0))
EL_R, HAND_R = A([-8.6, 2.4, 21.6]), A([-7.4, -0.4, 26.6])
EL_L, HAND_L = A([7.2, -3.6, 13.6]), A([2.9, -8.0, 10.6])
HAFT = _n(A([0.5, 0.42, 0.75]))
HAMMER = HAND_R + HAFT * 6.4
ANVIL = A([-4.7, -5.9, 0.0])
FACE = 7.3  # height of the anvil's face
BLADE = (A([-1.9, -6.5, FACE + 0.35]), A([-9.2, -5.6, FACE + 0.35]))
FURNACE = Local((7.1, 5.0, 0.0), rot_matrix(0, 0, -55))  # local x along the furnace, y toward the rim
BELLOWS = Local((-5.6, 6.6, 0.0), rot_matrix(0, 0, 32))
PRINT = Local((5.3, -6.5, 0.0), rot_matrix(0, 0, -51), 0.72)  # the footprint


def _pick(a, b):
    return config.fdm_pick(a, b)


def _local(L, X, Y, Z):
    q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
    return [(L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2]) / L.s for i in range(3)]


def _sole(x, y):
    """Distance (2D) to the outline of a broad bare left foot, toes toward -y; about 7.8 long."""
    g = np.sqrt((x / 1.35) ** 2 + ((y - 2.7) / 1.45) ** 2) - 1.0
    g = smin(g, np.sqrt(((x - 0.25) / 1.25) ** 2 + ((y - 0.2) / 2.6) ** 2) - 1.0, 0.5)
    return smin(g, np.sqrt((x / 1.95) ** 2 + ((y + 1.9) / 1.5) ** 2) - 1.0, 0.5)


TOES = ((-1.35, -3.65, 0.72), (-0.42, -3.85, 0.56), (0.42, -3.7, 0.52), (1.16, -3.4, 0.49), (1.8, -2.9, 0.46))


# ------------------------------------------------------------------ base
def _ground(R_top, seed):
    n1, n2, n3 = Noise2(3.6, seed), Noise2(1.1, seed + 1), Noise2(5.0, seed + 2)

    def fn(X, Y, Z):
        rock = 0.18 + 0.14 * n1(X, Y) + 0.07 * n2(X, Y) - 0.2 * np.clip(1 - np.abs(n3(X, Y)) / 0.07, 0, 1)
        # snow: a deep drift at the front left, thinner ones elsewhere, melted back from the furnace
        d1 = np.sqrt(((X - 5.0) / 6.0) ** 2 + ((Y + 6.8) / 4.6) ** 2)
        d2 = np.sqrt(((X + 8.8) / 3.2) ** 2 + ((Y - 0.6) / 4.6) ** 2)
        d3 = np.sqrt(((X + 0.6) / 5.0) ** 2 + ((Y - 9.8) / 2.4) ** 2)
        w = 0.16 * n1(X + 7, Y)
        snow = np.maximum(np.maximum(1.45 * (1 - np.abs(d1 + w) ** 2.2), 0.95 * (1 - np.abs(d2 + w) ** 2)), 0.9 * (1 - np.abs(d3 + w) ** 2))
        x, y, _ = _local(PRINT, X, Y, Z * 0)
        g = _sole(x, y)
        for tx, ty, tr in TOES:
            g = smin(g, np.sqrt((x - tx) ** 2 + (y - ty) ** 2) - tr * 0.95, _pick(0.1, 1.0))
        dig = np.clip(0.5 - g / _pick(0.35, 0.7), 0, 1)
        rim = _pick(0.22, 0.0) * np.exp(-((g - 0.35) / 0.28) ** 2)
        snow = np.where(snow > 0, snow + rim, snow) - 1.05 * dig
        top = smax(rock, np.maximum(snow, -0.5), 0.45)
        e = np.clip((R_top - 0.1 - np.sqrt(X * X + Y * Y)) / 1.3, 0, 1)
        top = (top + 0.3) * np.sqrt(e * (2 - e)) - 0.3
        return (Z - top) * 0.8
    return Func(fn, A([-R_top - 0.8, -R_top - 0.8, -0.7]), A([R_top + 0.8, R_top + 0.8, 2.2]))


def _furnace(f, rng, seed):
    """Clay tatara: a tapered trough of rammed clay, charge burning in the open top, tuyeres low down, slag tapped at the end."""
    L = FURNACE
    A0, B0, HT = 3.7, 2.15, 6.0
    nz, nf = Noise3(1.5, seed), Noise3(0.5, seed + 1)

    def wall(x, y, z):
        a, b = A0 - 0.1 * z, B0 - 0.1 * z
        a, b = a + 0.3 * np.exp(-((z - HT + 0.35) / 0.45) ** 2), b + 0.3 * np.exp(-((z - HT + 0.35) / 0.45) ** 2)  # rim
        qx, qy = np.abs(x) - a + 0.6, np.abs(y) - b + 0.6
        return np.sqrt(np.maximum(qx, 0) ** 2 + np.maximum(qy, 0) ** 2) + np.minimum(np.maximum(qx, qy), 0) - 0.6

    def fn(X, Y, Z):
        x, y, z = _local(L, X, Y, Z)
        n = nz(X, Y, Z)
        course = np.exp(-((((z + 0.15 * n) / 1.35) % 1 - 0.5) / 0.09) ** 2)
        crack = np.clip(1 - np.abs(nz(X + 9, Y, Z)) / _pick(0.05, 0.03), 0, 1)
        g = wall(x, y, z) + 0.12 * n + 0.04 * nf(X, Y, Z) + 0.13 * course + 0.17 * crack
        g = smax(g, z - HT - 0.18 * n, 0.2)
        t = _pick(0.72, 0.9)
        inner = np.maximum(np.maximum(np.abs(x) - (A0 - 0.6 - t), np.abs(y) - (B0 - 0.6 - t)), HT - 1.1 - z)
        return smax(g, -inner, 0.12) * 0.85
    f.add(Func(fn, L.c - A([5, 5, 0.6]), L.c + A([5, 5, HT + 0.5])), k=0.12)
    for i in range(16):  # charcoal
        p = L.p((rng.uniform(-2.2, 2.2), rng.uniform(-0.7, 0.7), HT - 0.75 + rng.uniform(0, 0.35)))
        f.add(Box(p, (0.5, 0.42, 0.45), 0.08, rot_matrix(*rng.uniform(0, 90, 3))), k=0.04)
    for x, y, h, s in ((-2.1, 0.15, 2.6, 1), (-1.25, -0.3, 4.3, -1), (-0.35, 0.3, 3.4, 1), (0.45, -0.1, 5.6, 1), (1.3, 0.3, 3.8, -1), (2.1, -0.1, 2.4, -1)):
        q = [(x, y, HT - 0.8), (x + 0.35 * s, y, HT - 0.4 + 0.3 * h), (x - 0.3 * s, y + 0.15, HT - 0.4 + 0.65 * h), (x + 0.3 * s, y, HT - 0.4 + h)]
        f.add(_limb([L.p(p) for p in q], [0.85, 0.82, 0.55, _pick(0.36, 0.66)]), k=0.18)
    for s in (-1, 1):
        for x in (-2.4, -0.8, 0.8, 2.4):
            y = s * (B0 - 0.1)
            f.add(L.cone((x, y - s * 0.2, 1.35), (x, y + s * 0.4, 1.3), 1.0, 0.94), k=0.1)
            f.sub(L.cone((x, y + s * _pick(0.5, 1.0), 1.33), (x, y + s * 1.6, 1.28), 0.27, 0.3), k=0.05)
    # tap hole and slag: ropy, crusted, running round to the front
    f.add(L.ell((A0 - 0.1, 0, 1.2), (0.6, 1.3, 1.35)), k=0.15)
    f.sub(L.ell((A0 + 0.5, 0, 1.2), (0.9, 0.55, 0.65)), k=0.08)
    e = L.p((A0 - 0.2, 0, 0.8))
    P = [e, L.p((A0 + 0.9, 0, 0.35)), A([10.1, 0.2, 0.2]), A([9.6, -1.5, 0.2]), A([8.9, -2.6, 0.2])]
    f.add(_limb(P, [0.5, 0.75, 0.95, 1.15, 0.9]), k=0.2)
    for i in range(7):  # folds of the crust
        t = 0.3 + 0.1 * i
        c = P[1] * (1 - t) ** 2 + 2 * P[2] * t * (1 - t) + P[4] * t * t
        d = _n(2 * (P[2] - P[1]) * (1 - t) + 2 * (P[4] - P[2]) * t)
        w = np.cross(d, (0, 0, 1.0))
        r = 0.75
        f.add(_limb([c - w * r + A([0, 0, 0.35]), c + d * 0.4 + A([0, 0, 0.85]), c + w * r + A([0, 0, 0.35])], [0.24, 0.3, 0.24], 5), k=0.08)


def _bellows(f):
    """Treadle bellows (tatara): a plank chest with a rocking board on a pivot, and a clay duct to the furnace."""
    L = BELLOWS
    f.add(L.box((0, 0, 0.75), (3.6, 1.65, 1.2), 0.1), k=0.05)
    for s in (-1, 1):
        for x in (-3.0, 3.0):
            f.add(L.box((x, s * 1.65, 0.75), (0.36, 0.2, 1.25), 0.06), k=0.03)
    f.add(L.cone((0, -1.5, 2.2), (0, 1.5, 2.2), 0.6), k=0.08)
    T = Local(L.p((0, 0, 2.95)), L.R @ rot_matrix(0, 11, 0))
    f.add(T.box((0, 0, 0), (3.9, 1.5, _pick(0.36, 0.52)), 0.1), k=0.05)
    f.add(L.box((-2.6, 0, 2.5), (0.55, 1.1, 0.9), 0.1), k=0.05)  # leather gusset under the raised end
    for y in (-0.5, 0.5):
        f.sub(T.box((0, y, 0.45), (4.2, 0.09, 0.2), 0.02), k=0.04)
    for x in (-2.9, 2.9):
        f.add(T.box((x, 0, 0.35), (_pick(0.35, 0.58), 1.6, _pick(0.28, 0.5)), 0.08), k=0.03)
    f.add(T.ell((2.1, 0.3, 0.35), (1.3, 1.0, 0.45)), k=0.25)  # snow left on the low end
    a, b = L.p((3.3, 0.4, 0.9)), FURNACE.p((-3.4, 0.4, 1.2))
    P = [a, A([0.8, 9.4, 0.8]), b]
    f.add(_limb(P, [0.8, 0.85, 0.75]), k=0.15)
    for t in (0.2, 0.5, 0.8):
        c = a * (1 - t) ** 2 + 2 * (P[1] * 2 - (a + b) / 2) * t * (1 - t) + b * t * t
        d = _n(2 * (P[1] - a) * (1 - t) + 2 * (b - P[1]) * t)
        f.add(Torus(c, d, 0.78, 0.26), k=0.08)


def _star(f, c, r):
    """Four-point spark, its rays in one plane facing the front, the upright pair longer."""
    R = rot_matrix(0, 12, -8)
    for i in range(4):
        a = i * math.pi / 2
        ln = r * (1.0 if i % 2 == 0 else 0.75)
        d = R @ A([math.sin(a), 0, math.cos(a)])
        f.add(Cone(c, c + d * ln, _pick(0.52, 0.7), _pick(0.34, 0.7)), k=0.02)


def _anvil(f, seed):
    c = ANVIL
    nz = Noise2(0.5, seed)
    ST = 4.1

    def stump(X, Y, Z):
        x, y = X - c[0], Y - c[1]
        a = np.arctan2(y, x)
        r = np.sqrt(x * x + y * y)
        R = 2.45 + 0.75 * np.exp(-np.maximum(Z, 0) / 0.8) * (0.5 + 0.5 * np.cos(5 * a + 1)) + 0.12 * np.cos(3 * a)
        bark = 0.17 * np.abs(np.sin(9 * a + 0.5 * np.sin(1.3 * Z) + 0.6 * nz(a * 2, Z * 0.35)))
        g = r - R + bark * (r > 1.9)
        ring = 0.07 * np.cos(2 * math.pi * r / 0.6) if not config.FDM else 0
        return smax(g, Z - ST + ring, 0.12) * 0.8
    f.add(Func(stump, c + A([-3.5, -3.5, -0.6]), c + A([3.5, 3.5, ST + 0.2])), k=0.1)
    for a in range(10):  # iron hoop's rivets
        t = a * math.pi / 5
        f.add(Sphere(c + A([2.52 * math.cos(t), 2.52 * math.sin(t), 3.3]), 0.3), k=0.03)
    f.add(Func(lambda X, Y, Z: smax(np.abs(np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2) - 2.3) - 0.28, np.abs(Z - 3.3) - 0.42, 0.08),
               c + A([-2.7, -2.7, 2.8]), c + A([2.7, 2.7, 3.8])), k=0.03)
    # anvil: waisted body, square heel, tapering horn
    L = Local(c + A([0, 0, ST]), rot_matrix(0, 0, -7))
    h = FACE - ST

    def body(X, Y, Z):
        x, y, z = _local(L, X, Y, Z)
        w = 1.0 - 0.36 * np.sin(math.pi * np.clip(z / (h * 0.68), 0, 1)) ** 0.8
        g = np.maximum(np.abs(x) - 2.0 * w - 0.35 * (z > h * 0.62), np.abs(y) - 1.45 * w)
        return smax(g, np.maximum(z - h, -z - 0.2), 0.12) * 0.75
    f.add(Func(body, L.c - A([3, 3, 0.3]), L.c + A([3, 3, h + 0.1])), k=0.05)
    f.add(_limb([L.p((-1.6, 0, h - 0.78)), L.p((-3.0, 0, h - 0.7)), L.p((-4.5, 0, h - 0.4))], [0.78, 0.68, _pick(0.36, 0.54)]), k=0.08)
    # the blade being forged, with a rough tang end in the tongs
    a, b = BLADE
    d = _n(b - a)
    M = Local((a + b) / 2, np.stack([d, np.cross((0, 0, 1.0), d), A([0, 0, 1.0])], 1))
    ln = float(np.linalg.norm(b - a)) / 2

    def blade(X, Y, Z):
        x, y, z = _local(M, X, Y, Z)
        y = y - 0.018 * (x + ln) ** 2 + 0.2
        w = 0.72 * np.clip((ln - x) / 1.5, _pick(0.55, 0.85), 1)
        return smax(np.abs(y) - w, np.abs(z) + 0.18 * np.abs(y) - _pick(0.42, 0.62), 0.08) * 0.9 + np.maximum(np.abs(x) - ln, 0)
    f.add(Func(blade, np.minimum(a, b) - 1.6, np.maximum(a, b) + 1.6), k=0.03)
    # sparks still flying from the last blow
    s0 = c + A([-0.3, -0.3, FACE + 0.6])
    for (x, y, z, r) in ((-4.0, -1.4, 2.2, 1.4), (-0.7, -2.2, 3.9, 1.6), (-3.0, 0.6, 5.4, 1.4)):
        e = s0 + A([x, y, z])
        f.add(_limb([s0, s0 * 0.5 + e * 0.5 + A([0, 0, 0.35]), e], [0.5, _pick(0.4, 0.6), _pick(0.38, 0.6)], 5), k=0.05)
        _star(f, e, r)
    for (x, y, z) in ((-2.6, -1.9, 0.7), (1.0, -1.9, 1.0), (-1.6, 1.6, 1.7)):
        f.add(Cone(s0, s0 + A([x, y, z]), 0.5, _pick(0.34, 0.58)), k=0.05)


# ------------------------------------------------------------------ figure
def _torso(f):
    T = TORSO
    e = lambda q, r, R=None, k=0.35: f.add(T.ell(q, r, R), k=k)
    f.add(Ellipsoid(PELVIS, (2.7, 2.3, 2.0)), k=0.0)
    f.add(_limb([PELVIS, PELVIS * 0.5 + CHEST * 0.5 + A([0, 0.5, 0]), CHEST], [2.45, 2.45, 2.9]), k=0.6)
    e((0, 0.2, 0.3), (3.6, 2.5, 2.9), k=0.7)
    e((0, 0.7, 2.2), (3.9, 1.8, 1.5), k=0.7)
    f.add(_limb([T.p((0, 0.7, 2.6)), T.p((0, -0.5, 3.9)), HEAD.p((0, 0.9, -0.6))], [2.3, 2.0, 1.9]), k=0.6)
    for s in (-1, 1):
        e((s * 1.65, -1.85, 1.1), (1.75, 0.95, 1.3), rot_matrix(0, s * 14, s * 12), 0.18)  # chest
        e((s * 2.2, 1.0, 2.9), (1.9, 1.35, 1.0), rot_matrix(0, s * 22, 0), 0.3)  # trapezius
        e((s * 1.9, 2.05, 1.0), (1.45, 0.75, 1.6), rot_matrix(0, -s * 15, s * 14), 0.22)  # shoulder blade
        e((s * 3.0, 0.7, -0.6), (0.95, 1.6, 2.3), rot_matrix(0, s * 12, 0), 0.3)  # lats
        e((s * 0.95, 2.05, -2.0), (0.8, 0.7, 2.0), None, 0.25)  # loins
        for i in range(3):
            e((s * 0.75, -2.0 + 0.12 * i, -0.7 - 1.05 * i), (0.78, 0.6, 0.56), None, 0.1)  # belly
            f.sub(_limb([T.p((s * 3.55, -0.6, -0.3 - 0.85 * i)), T.p((s * 2.9, -1.65, -0.75 - 0.85 * i)), T.p((s * 1.9, -2.2, -0.9 - 0.85 * i))], [0.1, _pick(0.2, 0.17), 0.1]), k=0.15)
        f.add(_limb([T.p((s * 0.3, -2.1, 2.55)), T.p((s * 1.9, -1.35, 3.05)), T.p((s * 3.5, -0.3, 2.95))], [0.36, 0.4, 0.4]), k=0.2)  # collar bone
        f.sub(T.sphere((s * 2.05, -2.85, 0.55), 0.13), k=0.05)
        f.add(T.sphere((s * 2.05, -2.62, 0.5), 0.24), k=0.06)
    f.sub(_limb([T.p((0, -2.9, 1.9)), T.p((0, -2.75, 0.4))], [0.16, 0.16]), k=0.2)
    if not config.FDM:  # scars across the chest and the side
        for P in (((-2.9, -2.55, 1.9), (-1.7, -2.95, 1.2), (-0.7, -2.85, 0.4)), ((-2.6, -2.75, 1.2), (-1.5, -2.95, 0.6), (-0.6, -2.7, -0.1))):
            f.sub(_limb([T.p(q) for q in P], [0.07, 0.17, 0.07]), k=0.06)


def _leg(f):
    """The one leg: a bent, tree-trunk thigh and calf on a colossal bare foot."""
    e = lambda c, r, d, k=0.35: f.add(Ellipsoid(A(c, float), r, _frame(d)), k=k)
    th, sh = _n(KNEE - PELVIS), _n(ANKLE - KNEE)
    f.add(_limb([PELVIS + A([0, 0.2, -0.3]), PELVIS * 0.5 + KNEE * 0.5 + A([0, -0.1, 0.1]), KNEE], [2.6, 2.55, 1.7]), k=0.6)
    f.add(_limb([KNEE, KNEE * 0.55 + ANKLE * 0.45 + A([0, 0.35, 0]), ANKLE], [1.65, 1.75, 1.2]), k=0.35)
    e(KNEE + A([0, -0.85, 0.15]), (0.95, 0.75, 0.85), (0, 0.4, 1.0), 0.2)  # kneecap
    for s in (-1, 1):
        e(KNEE - th * 1.7 + A([s * 1.05, -0.75, 0.25]), (0.95, 0.95, 1.6), th, 0.2)
        e(KNEE + sh * 1.9 + A([s * 0.85, 1.25, 0.35]), (0.95, 1.0, 1.9), sh, 0.2)  # calf
        f.add(Sphere(ANKLE + A([s * 1.05, -0.1, -0.2]), 0.62), k=0.25)  # ankle bones
    f.add(_limb([KNEE + sh * 0.9 + A([0, -1.15, -0.4]), ANKLE + A([0, -0.95, 0.4])], [0.5, 0.45]), k=0.35)  # shin
    f.add(_limb([ANKLE + A([0, 0.55, 2.0]), ANKLE + A([0, 0.95, 0.0]), FOOT.p((0, 3.3, 0.0))], [0.45, 0.45, 0.7]), k=0.5)  # tendon
    F = FOOT

    def foot(X, Y, Z):
        x, y, z = _local(F, X, Y, Z)
        top = 0.65 + 1.9 * np.exp(-((y - 2.1) / 2.2) ** 2) - 0.12 * x * x + 0.1
        return smax(_sole(x, y) * 1.15 + 0.28 * np.maximum(z, 0), smax(z - top, -z - 1.1, 0.2) * 0.75, 0.7)
    f.add(Func(foot, F.c + A([-3, -5, -1.2]), F.c + A([3, 5, 3])), k=0.45)
    for i, (x, y, r) in enumerate(TOES):
        r *= 1.08
        f.add(_limb([F.p((x * 0.85, y + 1.7, 0.45)), F.p((x, y + 0.55, 0.42)), F.p((x * 1.02, y - 0.15, -0.05))], [r * 0.9, r, r]), k=0.1)
        f.add(F.ell((x * 1.02, y - 0.15 - r * 0.72, 0.16), (r * 0.62, 0.34, r * 0.42), rot_matrix(-25, 0, 0)), k=0.03)  # nail
        if not config.FDM:
            f.add(_limb([F.p((x * 0.8, y + 1.7, 0.95)), F.p((x * 0.5, 0.2, 1.75))], [0.28, 0.28]), k=0.35)  # tendons


def _frame(d, up=(0.0, 1.0, 0.0)):
    w = _n(A(d, float))
    u = _n(np.cross(up, w))
    return np.stack([u, np.cross(w, u), w], 1)


def _cloth(f, seed):
    """Ragged waistcloth, rope belt knotted behind, and the scorched apron hanging over the knee."""
    rng = np.random.default_rng(seed)
    ph = rng.uniform(0, 6.28, 4)
    zt, zb = PELVIS[2] + 0.9, 7.6

    def fn(X, Y, Z):
        t = np.clip((zt - Z) / (zt - zb), 0, 1.3)
        x, y = X - PELVIS[0] - 0.7 * t, Y - PELVIS[1] + 0.9 * t
        a = np.arctan2(x, -y)
        fold = np.abs(np.sin(5.5 * a + 0.5 * np.sin(2 * a + ph[0]) + 0.6 * t)) ** 0.7
        R = 1.0 / np.sqrt((np.sin(a) / (2.75 + 0.75 * t)) ** 2 + (np.cos(a) / (2.4 + 1.0 * t)) ** 2) + (0.12 + _pick(0.5, 0.3) * t) * (fold - 0.55)
        r = np.sqrt(x * x + y * y)
        rag = 0.75 * np.sin(3 * a + ph[1]) + 0.5 * np.sin(7 * a + ph[2]) + _pick(0.15, 0.0) * np.sin(12 * a + ph[3])
        rag = rag * _pick(1.0, 0.3)
        hem = zb + 0.3 + (rag - 0.3) * np.clip((r - 1.6) / 1.2, 0, 1)  # ragged at the edge, level inside
        return smax((r - R) * 0.75, np.maximum(Z - zt, (hem - Z) * 0.6), 0.2)
    f.add(Func(fn, A([-4.6, -3.6, 5.6]), A([6.0, 7.0, zt + 0.1])), k=0.12)
    # apron
    ys = np.interp

    def apron(u, v):
        z = zt + 0.3 - 9.3 * v
        x = PELVIS[0] + 1.1 * v + (u - 0.5) * (4.0 + 1.0 * v)
        y = ys(z, [2.8, 5.0, 7.2, 8.6, 10.5, 12.8], [-2.9, -3.75, -4.15, -3.7, -1.45, 0.0])
        q = (u - 0.5) * 2
        y = y + (0.5 + 0.7 * (1 - v)) * q * q + 0.24 * np.sin(8.5 * u + 0.6) * v
        z = z + (0.5 * np.sin(9 * u + 1) + 0.35 * np.sin(17 * u)) * np.clip(v - 0.7, 0, 1) / 0.3 + 0.3 * q * q
        return x, y, z
    f.add(Sheet(apron, _pick(0.4, 0.6), 11.0), k=0.1)
    if not config.FDM:
        for u, v, r in ((0.25, 0.62, 0.34), (0.68, 0.8, 0.42), (0.55, 0.45, 0.28), (0.8, 0.5, 0.25)):  # burns
            p = A([float(q) for q in apron(A(u), A(v))])
            f.sub(Sphere(p + A([0, -0.45, 0]), r), k=0.06)
        for u in (0.05, 0.95):  # stitched edge
            for v in np.arange(0.1, 0.9, 0.075):
                p = A([float(q) for q in apron(A(u), A(v))])
                f.add(Ellipsoid(p + A([0, -0.3, 0]), (0.16, 0.18, 0.24)), k=0.03)
    # rope belt
    c = PELVIS + A([0, -0.05, 1.15])
    n = 72
    for s in range(2):
        P = []
        for i in range(n + 1):
            a = 2 * math.pi * i / n
            w = 17 * a + math.pi * s
            r = 1 + 0.085 * math.cos(w)
            P.append(c + A([2.85 * r * math.sin(a), -2.6 * r * math.cos(a), 0.24 * math.sin(w)]))
        f.add(_limb(P, [_pick(0.36, 0.45)] * (n + 1), 1), k=0.03)
    k = c + A([0.2, 2.75, 0])
    f.add(Ellipsoid(k, (0.75, 0.55, 0.62)), k=0.05)
    for s in (-1, 1):
        f.add(_limb([k, k + A([s * 1.0, 0.45, 0.55]), k + A([s * 1.5, 0.35, -0.2]), k + A([s * 0.3, 0.15, -0.1])], [_pick(0.38, 0.55), _pick(0.42, 0.56), _pick(0.42, 0.56), _pick(0.38, 0.55)]), k=0.04)
        f.add(_limb([k, k + A([s * 0.45, 0.6, -1.2]), k + A([s * 0.85, 0.5, -2.7])], [_pick(0.4, 0.55), _pick(0.42, 0.58), 0.6]), k=0.05)


def _fist(f, c, ax, out, rh, s=1.4):
    """Big hand closed round a shaft of radius rh along ax; out points from the shaft to the back of the hand."""
    ax = _n(ax)
    out = _n(A(out, float) - ax * float(np.dot(out, ax)))
    t = np.cross(ax, out)
    f.add(Ellipsoid(c + out * (rh + 0.5 * s), (0.55 * s, 0.85 * s, 1.02 * s), np.stack([out, t, ax], 1)), k=0.15)
    r = 0.32 * s
    for i in range(4):
        z = (i - 1.5) * 0.52 * s
        P = [c + ax * z + (out * math.cos(b) + t * math.sin(b)) * (rh + q * s) for b, q in ((0.35, 0.62), (1.2, 0.5), (2.2, 0.3), (3.2, 0.25), (3.9, 0.2))]
        f.add(_limb(P, [r, r * 1.12, r, r, r * 0.9], 4), k=0.03)
        f.add(Sphere(P[1] * 0.55 + P[0] * 0.45 + out * 0.08, r * 1.12), k=0.08)  # knuckle
    P = [c + ax * 0.8 * s + (out * math.cos(b) + t * math.sin(b)) * (rh + q * s) for b, q in ((-0.4, 0.5), (-1.4, 0.42), (-2.4, 0.3))]
    f.add(_limb(P, [r * 1.25, r * 1.2, r], 4), k=0.05)


def _arm(f, s, sh, el, hd, rng):
    u, v = _n(el - sh), _n(hd - el)
    lu, lv = float(np.linalg.norm(el - sh)), float(np.linalg.norm(hd - el))
    wr = hd - v * 1.3
    b = _n(v - u * float(np.dot(u, v)))  # the side the elbow bends to: biceps
    side = np.cross(u, b)
    e = lambda c, r, d, k=0.18: f.add(Ellipsoid(c, r, _frame(d, b)), k=k)
    f.add(_limb([sh, sh * 0.5 + el * 0.5, el], [1.75, 1.45, 1.2]), k=0.5)
    f.add(_limb([el, el + v * lv * 0.3, wr, hd - v * 0.5], [1.2, 1.45, 0.92, 0.9]), k=0.25)
    e(sh + u * 0.55 + A([0.35 * s, 0, 0.3]), (1.75, 1.8, 2.05), u, 0.25)  # shoulder cap
    e(sh + u * lu * 0.6 + b * 0.62, (1.05, 1.15, 1.6), u)  # biceps
    for q in (-1, 1):
        e(sh + u * lu * 0.55 - b * 0.6 + side * 0.55 * q, (0.85, 0.95, 1.75), u)  # triceps
    e(el + v * lv * 0.28 + side * 0.55, (0.95, 1.05, 1.75), v)  # forearm
    e(el + v * lv * 0.32 - side * 0.6, (0.85, 1.0, 1.7), v)
    f.add(Sphere(el - (b - u) * 0.55, 0.75), k=0.3)
    if not config.FDM:
        for i in range(3):  # tendons at the wrist
            o = -b * 0.5 + side * (i - 1) * 0.5
            f.add(_limb([el + v * lv * 0.45 + o * 1.9, wr + o * 1.35], [0.22, 0.2]), k=0.18)
        # burn marks (raised rings of scar) and cuts, placed on the skin
        for t, a, r in ((0.35, 0.4, 0.42), (0.55, 1.5, 0.34), (0.45, -0.9, 0.4), (0.7, -0.2, 0.3), (0.6, 2.6, 0.36)):
            c = el + v * lv * t
            d = -b * math.cos(a) + side * math.sin(a)
            p = f.surface_point(c, d, 2.4)
            if p is not None:
                f.add(Torus(p, d, r, 0.13), k=0.06)
                f.sub(Ellipsoid(p + d * 0.05, (r * 0.75, r * 0.75, 0.2), _frame(d, u)), k=0.06)
        for t, a in ((0.42, 0.7), (0.52, 0.8), (0.62, 0.9), (0.45, -1.2)):
            P = []
            for q in (-0.45, 0, 0.45):
                d = -b * math.cos(a + q) + side * math.sin(a + q)
                P.append(f.surface_point(sh + u * lu * (t + 0.12 * q), d, 2.6))
            if all(p is not None for p in P):
                f.sub(_limb(P, [0.08, 0.17, 0.08]), k=0.05)


def _head(f, rng):
    L = HEAD
    EYE = A([0, -1.7, 0.85])
    RE = 2.15
    ops = [("add", L.ell((0, 0.3, 0.7), (2.75, 2.7, 2.75)), 0.4),
           ("add", L.ell((0, -0.7, -1.7), (2.45, 1.95, 1.35)), 0.4),  # jaw
           ("add", L.ell((0, -1.75, -2.35), (1.35, 0.95, 0.8)), 0.3),  # chin
           ("sub", L.sphere(EYE + A([0, -0.5, 0]), RE + 0.12), 0.3),
           ("add", L.sphere(EYE, RE), 0.03)]
    f.apply_ops(ops)
    # iris raised off the eyeball, with rays; a deep pupil that keeps a highlight
    E = Local(L.p(EYE), L.R @ rot_matrix(6, 0, -3), L.s)

    def iris(X, Y, Z):
        x, y, z = _local(E, X, Y, Z)
        q = np.sqrt(x * x + z * z)
        r = np.sqrt(q * q + y * y)
        a = np.arctan2(z, x)
        ray = _pick(0.04, 0.0) * np.cos(14 * a) * np.clip((q - 0.5) / 0.2, 0, 1)
        lift = _pick(0.2, 0.12) - _pick(0.12, 0.05) * np.clip((1.3 - q) / 0.4, 0, 1)
        return smax(r - RE - lift - ray, np.maximum(q - 1.5, y), 0.1)
    f.add(Func(iris, E.c - 2.4, E.c + 2.4), k=0.02)
    f.sub(E.cone((0, -RE - 0.6, 0), (0, -RE + 0.35, 0), 0.58, 0.46), k=0.04)
    f.add(E.sphere((0.34, -RE - 0.02, 0.36), _pick(0.26, 0.32)), k=0.02)

    def lids(X, Y, Z):  # one skin over the eyeball with an almond-shaped opening
        x, y, z = _local(E, X, Y, Z)
        shut = 1 - (np.abs(x) / 1.9) ** 2.4
        edge = np.where(z > 0, z - 1.15 * shut + 0.16 * (1 - np.abs(x) / 1.9), -z - 1.35 * shut)
        return smax(np.sqrt(x * x + y * y + z * z) - RE - _pick(0.46, 0.3), -np.where(y < 0, edge, 1.0) * 0.8, 0.14)
    f.add(Func(lids, E.c - RE - 0.8, E.c + RE + 0.8), k=0.05)
    if not config.FDM:
        for i in range(3):  # bags under the eye
            r = RE + 0.45 + 0.34 * i
            f.sub(_limb([L.p(EYE + A([r * math.sin(a), -0.75 + 0.5 * abs(a) + 0.12 * i, -r * math.cos(a)])) for a in (-0.95, -0.5, 0, 0.5, 0.95)], [0.07, 0.13, 0.13, 0.13, 0.07]), k=0.08)
    for s in (-1, 1):
        # brow: one knotted V, with bristling tufts at its ends
        f.add(_limb([L.p((0, -3.35, 2.45)), L.p((s * 1.1, -3.1, 2.95)), L.p((s * 2.15, -2.0, 3.1)), L.p((s * 2.75, -0.9, 2.5))], [0.62, 0.68, 0.6, 0.42]), k=0.15)
        for i in range(_pick(6, 4)):
            t = i / (_pick(6, 4) - 1.0)
            p = A([s * (0.5 + 1.9 * t), -3.45 + 1.9 * t ** 1.4, 2.75 + 0.35 * t])
            f.add(_limb([L.p(p), L.p(p + A([s * 0.22, -0.32, 0.5])), L.p(p + A([s * (0.5 + 0.7 * t), -0.1, 1.05 + 0.2 * math.cos(3 * i)]))], [0.4, _pick(0.4, 0.58), _pick(0.36, 0.66)], 4), k=0.05)
        f.sub(_limb([L.p((s * 0.3, -4.0, 2.6)), L.p((s * 0.34, -3.7, 3.25))], [0.12, 0.1]), k=0.1)  # frown
        # nose, folds, cheek
        f.add(L.ell((s * 0.62, -3.35, -1.25), (0.5, 0.5, 0.42)), k=0.12)
        f.sub(L.sphere((s * 0.42, -3.85, -1.5), _pick(0.2, 0.22)), k=0.06)
        f.add(L.ell((s * 1.75, -2.25, -1.1), (0.85, 0.7, 0.6), rot_matrix(0, s * 25, s * 25)), k=0.2)
        # ear
        f.add(L.ell((s * 2.75, 0.35, 0.3), (0.5, 0.85, 1.2), rot_matrix(-12, s * 12, s * 25)), k=0.12)
        f.add(_limb([L.p((s * 2.9, 0.6, 0.9)), L.p((s * 3.5, 1.1, 1.8))], [0.55, _pick(0.32, 0.53)]), k=0.15)
        f.sub(L.ell((s * 3.2, 0.0, 0.35), (0.3, 0.42, 0.7), rot_matrix(-12, s * 12, s * 25)), k=0.1)
    f.add(L.ell((0, -3.45, -1.1), (0.62, 0.68, 0.52)), k=0.15)
    # snarl: gritted teeth, two tusks from the lower jaw
    mz = -2.12
    M = [L.p((x, -2.95 + 0.17 * x * x, mz - 0.1 * x * x + 0.0)) for x in (-1.75, -0.9, 0, 0.9, 1.75)]
    f.add(_limb(M, [0.55, 0.78, 0.82, 0.78, 0.55]), k=0.15)
    M2 = [p + L.R @ A([0, -0.62, 0]) for p in M]
    f.sub(_limb(M2, [0.3, 0.5, 0.54, 0.5, 0.3]), k=0.06)
    n = _pick(7, 4)
    for i in range(n):
        x = -1.2 + 2.4 * i / (n - 1)
        for q in (-1, 1):
            c = (x, -3.28 + 0.17 * x * x, mz - 0.1 * x * x + q * 0.25)
            f.add(L.ell(c, (_pick(0.24, 0.44), 0.36, _pick(0.3, 0.34))), k=0.015)
    for s in (-1, 1):
        f.add(_limb([L.p((s * 1.28, -3.05, -2.6)), L.p((s * 1.42, -3.6, -2.0)), L.p((s * 1.5, -3.6, -1.1))], [0.46, _pick(0.42, 0.55), _pick(0.32, 0.55)]), k=0.04)
    # beard round the jaw
    for row, m in enumerate((_pick(13, 8), _pick(11, 7))):
        for i in range(m):
            a = -1.75 + 3.5 * i / (m - 1)
            o = A([math.sin(a), -math.cos(a), 0])
            p = A([0, -0.35, -2.3 - 0.45 * row]) + o * A([2.25, 2.0, 0]) * (1 - 0.18 * row)
            ln = rng.uniform(1.5, 2.2) * (1.15 - 0.2 * abs(a) / 1.75)
            f.add(_limb([L.p(p), L.p(p + o * 0.5 + A([0, 0, -0.5 * ln])), L.p(p + o * 0.35 + A([0.3 * math.sin(3 * i), 0, -ln]))], [0.46, _pick(0.44, 0.56), _pick(0.35, 0.66)], 4), k=0.06)
    # twisted headband, knotted at its left temple
    c0, n = A([0, 0.35, 2.95]), 64
    for s in range(2):
        P = []
        for i in range(n + 1):
            a = 2 * math.pi * i / n
            w = 13 * a + math.pi * s
            r = 1 + 0.09 * math.cos(w)
            P.append(L.p(c0 + A([2.28 * r * math.sin(a), -2.3 * r * math.cos(a), 0.27 * math.sin(w) + 0.75 * math.cos(a)])))
        f.add(_limb(P, [_pick(0.38, 0.46)] * (n + 1), 1), k=0.03)
    k = L.p(c0 + A([2.45, -0.4, 0.2]))
    f.add(Sphere(k, 0.66), k=0.05)
    for d in ((0.55, -0.5, 1.5), (1.5, 0.3, 1.1)):
        f.add(_limb([k, k + L.R @ A(d) * 0.55, k + L.R @ A(d)], [0.42, 0.44, _pick(0.5, 0.66)], 4), k=0.05)
    # wild hair: crown, then the mane down the back
    for row, (y, z, m, sp, ln, up) in enumerate(((-0.9, 2.95, 7, 1.3, 1.9, 1.5), (0.4, 3.0, 8, 1.6, 2.5, 1.0), (1.6, 2.1, 9, 2.1, 2.9, 0.25), (2.1, 0.8, 9, 2.3, 2.8, -0.35), (2.0, -0.5, 8, 2.1, 2.6, -0.8))):
        m = _pick(m, max(4, m * 2 // 3))
        for i in range(m):
            q = -1 + 2 * i / (m - 1)
            p = A([sp * q, y - 0.55 * q * q * (row > 1), z - 0.45 * q * q])
            d = _n(A([0.95 * q + rng.uniform(-0.2, 0.2), 1.0 if row else 0.35, up + rng.uniform(-0.15, 0.15)]))
            l1 = ln * rng.uniform(0.8, 1.2)
            f.add(_limb([L.p(p), L.p(p + d * l1 * 0.5 + A([0, 0, 0.12])), L.p(p + d * l1 + A([0.15 * math.sin(5 * i), 0, 0.3 if row < 2 else -0.45]))], [0.58, _pick(0.52, 0.62), _pick(0.35, 0.66)], 5), k=0.06)
    for j in range(8):  # down the spine
        t = j / 7.0
        c = TORSO.p((0, 2.35 - 0.35 * t, 3.0 - 5.2 * t))
        w = 1.25 * (1 - 0.65 * t)
        m = _pick(5, 3) if j < 5 else 3
        for i in range(m):
            q = -1 + 2 * i / (m - 1)
            p = c + TORSO.R @ A([w * q, -0.15 * q * q - 0.2, 0.2 * (i % 2)])
            d = TORSO.R @ _n(A([0.45 * q, 0.75, -0.75]))
            l1 = rng.uniform(1.5, 2.1) * (1 - 0.3 * t)
            f.add(_limb([p, p + d * l1 * 0.55, p + d * l1 + A([0, -0.1, -0.35])], [0.5, _pick(0.44, 0.58), _pick(0.34, 0.7)], 4), k=0.06)


def _hammer(f):
    d = HAFT
    rh = config.r_haft(0.56)
    f.add(Cone(HAND_R - d * 3.1, HAMMER + d * 2.1, rh, rh), k=0.0)
    f.add(Cone(HAND_R - d * 3.3, HAND_R - d * 2.9, rh + 0.22), k=0.06)
    if not config.FDM:
        for i in range(4):
            f.add(Torus(HAND_R + d * (1.75 + 0.42 * i), d, rh, 0.17), k=0.04)  # binding
    ax = A([-0.62, -0.78, 0.0])
    ax = _n(ax - d * float(np.dot(ax, d)))  # toward the striking face
    L = Local(HAMMER, np.stack([ax, np.cross(d, ax), d], 1))
    nz = Noise3(0.9, 77)

    def head(X, Y, Z):
        x, y, z = _local(L, X, Y, Z)
        band = np.maximum(np.clip(1 - np.abs(x - 2.35) / 0.42, 0, 1), np.clip(1 - np.abs(x - 0.95) / 0.42, 0, 1))
        w = 1.55 + 0.24 * np.clip(band * 5, 0, 1) - 0.45 * np.clip((x - 3.05) / 0.6, 0, 1)
        t = np.clip((-x - 0.7) / 2.9, 0, 1)  # peen
        hz = w * (1 - t) + 0.38 * t
        hy = w * (1 - t) + 1.3 * t
        qy, qz = np.abs(y) - hy, np.abs(z) - hz
        g = smax(smax(qy, qz, 0.1), (np.abs(y) + np.abs(z)) * 0.7071 - (hy + hz) * 0.7071 * 0.86, 0.08)
        return smax(g * 0.9, np.maximum(x - 3.6, -x - 3.6), 0.12) * 0.9 + 0.035 * nz(X, Y, Z)
    f.add(Func(head, HAMMER - 4.6, HAMMER + 4.6), k=0.04)
    for y, z, r in ((0.4, 0.3, 0.5), (-0.5, -0.4, 0.42), (0.35, -0.65, 0.35)):  # dents in the face
        f.sub(L.sphere((3.75, y, z), r * 0.75), k=0.06)
    f.add(L.box((0, 0, 1.75), (0.5, 0.75, 0.3), 0.08), k=0.05)  # collar round the eye
    f.add(L.box((0, 0, 2.3), (_pick(0.3, 0.5), 0.62, 0.45), 0.06), k=0.04)  # wedge


def _tongs(f):
    r = _pick(0.4, 0.55)
    a, b = HAND_L, BLADE[0] + _n(BLADE[1] - BLADE[0]) * 0.8
    d = _n(b - a)
    side = _n(np.cross(d, (0, 0, 1.0)))
    up = np.cross(side, d)
    ln = float(np.linalg.norm(b - a))
    for s in (-1, 1):
        P = [a - d * 2.6 + up * 0.5 * s, a + up * 0.3 * s, a + d * ln * 0.5 - up * 0.1 * s, a + d * ln * 0.75 - up * 0.85 * s, b - up * 0.62 * s]
        f.add(_limb(P, [r] * 5), k=0.05)
    f.add(Cone(a + d * ln * 0.5 - side * 0.55, a + d * ln * 0.5 + side * 0.55, 0.62), k=0.05)  # rivet


def build(seed=8383):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    f = Field((-R, -R, -0.7), (R, R, 37.5), config.vox(0.095))
    g = Field((-R, -R, -0.7), (R, R, 16.0), f.h)
    g.add(_ground(R_top, seed))
    for i, (x, y, r) in enumerate(((-9.6, -3.3, 1.5), (-1.2, -9.9, 1.2), (-10.0, 3.6, 1.2), (9.7, -4.7, 1.0), (4.2, 10.0, 1.1))):
        g.add(_rock((x, y, 0.2), (r, r * 0.85, r * 0.75), seed + 10 + i, 11), k=0.06)
    _furnace(g, rng, seed + 3)
    _bellows(g)
    _anvil(g, seed + 5)
    # ---- the smith
    _torso(f)
    _leg(f)
    _arm(f, -1, SH_R, EL_R, HAND_R, rng)
    _arm(f, 1, SH_L, EL_L, HAND_L, rng)
    _cloth(f, seed + 7)
    _head(f, rng)
    _hammer(f)
    _tongs(f)
    _fist(f, HAND_R, HAFT, HAND_R - EL_R, config.r_haft(0.56))
    _fist(f, HAND_L, BLADE[0] - HAND_L, HAND_L - EL_L + A([0, 0, 1.0]), 0.5)
    sl = (slice(None), slice(None), slice(0, g.d.shape[2]))
    f.d[sl] = -smax(-f.d[sl], -g.d, 0.08)
    # ---- trim to the base
    X, Y, Z = f.grid()
    q = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = smax(f.d, q - (R_top - 0.12 + (R - R_top) * np.clip((Z - 0.4) / 2.0, 0, 1)), 0.12).astype(np.float32)
    f.fill_voids()
    m = bevel_base(META["diam"]) + f.to_manifold().translate((0, 0, H))
    HEAD_TOP = float(HEAD.p((0, 0.3, 3.45))[2])
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-5:])
        m = max(parts, key=lambda p: p.volume())
    return m.simplify(config.vox(0.006))


def measure_height(m):
    """Crown of the head above the base top (hair and hammer excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ippon_datara.py",
#  "items": [
#   {"id": "detail:ippon_datara", "name": "Ippon-datara", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/ippon_datara.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "environment": ["arctic", "mountain"],
#     "features": ["burn scars", "forge", "giant footprint", "muscled arms", "one huge eye", "one leg", "scars", "slag run", "snow", "star-burst sparks", "tusks", "tuyeres"],
#     "gear": ["anvil", "foot-bellows", "headband", "leather apron", "tatara furnace", "tongs"],
#     "origin": ["japanese"],
#     "pose": ["hunched on one leg over the anvil, sledge hauled up overhead, tongs pinning a blade"],
#     "race": ["ippon_datara"],
#     "role": ["smith spirit"],
#     "weapons": ["cross-peen sledge hammer"]}}
#  ]}
# ///

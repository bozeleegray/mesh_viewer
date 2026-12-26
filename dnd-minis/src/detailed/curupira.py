"""Curupira, Small, 25 mm base: the flame-haired guardian of the forest, storming down off a felled tree with the
woodcutter's axe snapped in two in its fists. Tupi-Guarani (Brazilian, Latin American) folklore.

Detail pass, sculpted from scratch:
- Feet: turned backwards, as in the tales: heels to the front, toes behind. One foot grips the log, the other has
  landed in front of it, and the tracks behind the log point back the way it came.
- Pose: lunging down off the trunk, one fist raised with the head of the axe, the other low with the splintered haft.
- Head: a mane of flames blown up and back, long pointed ears, a glare under a heavy brow, a broad nose and a wide grin
  of pointed teeth (to paint green or blue).
- Body: small and wiry, with shaggy forearms and calves, a skirt of overlapping leaves on a vine belt, a necklace of seeds
  and jaguar teeth, and macaw feathers tied round the arm.
- Base: the felled trunk with bark, growth rings and the axe's notch, bracket fungi, a liana and a fern, a tortoise,
  and the offerings hunters leave: a bottle of cachaca and a coil of rope tobacco.
In FDM the flames, fingers, teeth, leaves and feathers are thicker and fewer, and the small beads and veins are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.gray_ooze import _curve
from detailed.rusalka import _limb
from detailed.scarecrow import _frame, _inside, _ribbon, _rope

META = {"name": "Curupira", "diam": 25.0, "size": "S", "height": 19.8, "color": (150, 92, 62)}
TAGS = {"category": "monster", "race": "curupira", "creature_type": "fey", "role": "forest guardian",
        "weapons": ["broken axe"], "gear": ["leaf skirt", "tooth necklace", "feather armband"], "armor": "none",
        "features": ["backward feet", "flaming hair", "red hair", "pointed ears", "pointed teeth", "felled log", "axe",
                     "tortoise", "tobacco", "bottle", "footprints", "fern"],
        "pose": "lunging off a felled tree, snapped axe in both fists"}
HEAD_TOP = None
A = np.array
HEAD = Local((0.1, -3.2, 17.0), rot_matrix(6, 5, -10), 1.12)
# joints, by side: -1 = its right
HIP = {-1: A([-1.25, 0.2, 9.0]), 1: A([1.3, 0.5, 9.1])}
KNE = {-1: A([-3.2, -3.2, 6.0]), 1: A([3.9, -2.5, 8.7])}
ANK = {-1: A([-3.6, -4.9, 1.75]), 1: A([3.5, 1.3, 6.35])}
SHO = {-1: A([-2.65, -1.3, 14.0]), 1: A([2.6, -1.5, 13.6])}
ELB = {-1: A([-5.8, -0.9, 15.0]), 1: A([5.6, 0.3, 11.9])}
WRI = {-1: A([-6.4, -2.7, 18.1]), 1: A([7.4, -2.4, 11.1])}
FIST = {-1: A([-6.25, -3.35, 19.1]), 1: A([7.75, -3.35, 10.75])}
HAFT = {-1: _n(A([-0.22, -0.10, 1.0])), 1: _n(A([-0.12, -0.28, 1.0]))}
LOG = (A([-9.8, 3.4, 2.1]), A([10.2, 2.4, 2.35]))
LOG_R = 2.6


def _seg(a, b, r, t=0.5, L=0.5):
    """Muscle belly on the segment a-b."""
    d = b - a
    return Ellipsoid(a + d * t, (r, r, float(np.linalg.norm(d)) * L), _frame(d))


# ------------------------------------------------------------------ body
def _body(f):
    pick = config.fdm_pick
    f.add(Ellipsoid((0, 0.5, 9.3), (2.05, 1.6, 1.4)), k=0.3)
    f.add(Ellipsoid((0, -0.2, 11.0), (1.75, 1.35, 2.0), rot_matrix(18, 0, 0)), k=0.6)
    f.add(Ellipsoid((0, -0.9, 13.0), (2.35, 1.7, 1.9), rot_matrix(22, 0, 0)), k=0.6)
    for s in (-1, 1):
        f.add(Ellipsoid((s * 1.0, -2.25, 13.35), (1.12, 0.55, 0.8), rot_matrix(24, 0, s * 14)), k=0.22)  # chest
        f.add(Cone((s * 0.25, -2.35, 14.5), SHO[s] + A([0, -0.55, 0.65]), 0.3, 0.32), k=0.25)  # collarbone
        f.add(_limb([(s * 0.5, -0.3, 15.6), (s * 1.5, -0.5, 15.0), SHO[s] + A([0, 0.2, 0.5])], [0.8, 0.85, 0.7], 5), k=0.4)
        f.add(Ellipsoid((s * 1.25, 0.65, 13.4), (0.95, 0.5, 1.25), rot_matrix(20, 0, -s * 12)), k=0.25)  # shoulder blade
        for j in range(3):  # ribs
            z = 12.3 - 0.62 * j
            P = [(s * 0.75, -1.93 + 0.17 * j, z), (s * 1.6, -1.35 + 0.17 * j, z + 0.18), (s * 2.0, -0.4 + 0.1 * j, z + 0.45)]
            f.add(_limb(P, [0.18, 0.24, 0.16], 5), k=0.22)
        for j in range(3):  # belly
            f.add(Ellipsoid((s * 0.45, -1.72 + 0.22 * j, 11.75 - 0.72 * j), (0.42, 0.3, 0.36)), k=0.12)
    if not config.FDM:
        for j in range(9):  # spine
            z = 10.0 + 0.55 * j
            f.add(Sphere((0, 1.42 - 0.2 * max(z - 11.5, 0) + 0.12 * math.sin(z), z), 0.28), k=0.2)
    f.add(Cone((0, -1.2, 14.6), HEAD.p((0, 0.5, -0.9)), 1.05, 0.98), k=0.4)
    for s in (-1, 1):
        f.add(Cone((s * 0.3, -2.3, 14.5), HEAD.p((s * 0.95, 0.1, -0.9)), 0.3, 0.35), k=0.2)

    for s in (-1, 1):
        hp, kn, an = HIP[s], KNE[s], ANK[s]
        f.add(Cone(hp, kn, 1.35, 0.85), k=0.45)
        f.add(_seg(hp, kn, 1.42, 0.45), k=0.3)
        f.add(Sphere(kn, 0.92), k=0.25)
        f.add(Ellipsoid(kn + _n(kn - (hp + an) / 2) * 0.45, (0.6, 0.55, 0.62)), k=0.15)  # kneecap
        f.add(Cone(kn, an, 0.72, 0.52), k=0.25)
        c = _n((hp + an) / 2 - kn)
        f.add(_seg(kn + c * 0.35, an + c * 0.15, 0.95, 0.36, 0.34), k=0.3)  # calf
        # arm
        sh, el, wr = SHO[s], ELB[s], WRI[s]
        f.add(Ellipsoid(sh, (1.12, 1.08, 1.1)), k=0.4)
        f.add(Cone(sh, el, 0.78, 0.62), k=0.3)
        up = _n((sh + wr) / 2 - el)
        f.add(_seg(sh + up * 0.28, el + up * 0.28, 0.72, 0.52, 0.32), k=0.2)  # biceps
        f.add(_seg(sh - up * 0.22, el - up * 0.22, 0.7, 0.42, 0.36), k=0.2)
        f.add(Sphere(el, 0.68), k=0.15)
        f.add(Cone(el, wr, 0.62, 0.46), k=0.2)
        f.add(_seg(el, wr, 0.84, 0.32, 0.34), k=0.25)
        # hair on the forearm and calf, shaggy at the outer side
        rng = np.random.default_rng(40 + s)
        for a, b, o, r0, n, L in ((el, wr, -up, 0.58, pick(13, 6), 1.35), (kn, an, c, 0.68, pick(15, 7), 1.5)):
            R = _frame(b - a, o)
            for i in range(n):
                t = 0.1 + 0.68 * i / (n - 1)
                q = (-1) ** i * rng.uniform(0.1, 1.15)
                e = R[:, 1] * math.cos(q) + R[:, 0] * math.sin(q)
                p = a + (b - a) * t + e * r0
                f.add(_limb([p - e * 0.15, p + e * 0.42 + R[:, 2] * L * 0.45, p + e * 0.5 + R[:, 2] * L], [0.36, pick(0.38, 0.55), pick(0.3, 0.5)], 4), k=0.1)


def _foot(f, s):
    """Bare foot turned backwards: the heel to the front, long toes behind."""
    pick = config.fdm_pick
    an = ANK[s]
    if s < 0:  # flat on the ground
        gz = lambda y: 0.42  # noqa: E731
        yaw = 10
    else:  # wrapped over the log
        yc = float(np.interp(an[0], [LOG[0][0], LOG[1][0]], [LOG[0][1], LOG[1][1]]))
        zc = float(np.interp(an[0], [LOG[0][0], LOG[1][0]], [LOG[0][2], LOG[1][2]]))
        gz = lambda y: zc + math.sqrt(max((LOG_R + 0.1) ** 2 - (y - yc) ** 2, 0.2))  # noqa: E731
        yaw = -8
    R = rot_matrix(0, 0, yaw)

    def P(x, y, z):
        q = an + R @ A([x, y, 0])
        return A([q[0], q[1], gz(q[1]) + z])
    f.add(Ellipsoid(P(0, -0.75, 0.52), (0.8, 0.85, 0.78)), k=0.25)  # heel, in front
    f.add(Cone(an + A([0, -0.45, 0.6]), P(0, -0.85, 0.6), 0.42, 0.42), k=0.3)  # tendon
    f.add(_limb([P(0, -0.4, 0.55), P(0, 0.8, 0.85), P(0, 1.9, 0.5)], [0.78, 0.76, 0.6], 6), k=0.3)
    f.add(_limb([an, P(0, 0.4, 1.1), P(0, 1.6, 0.7)], [0.58, 0.6, 0.45], 5), k=0.3)
    for t in (-1, 1):
        f.add(Sphere(an + R @ A([t * 0.5, 0, 0.0]), 0.36), k=0.2)  # ankle bone
        f.add(Ellipsoid(P(t * 0.45, 1.75, 0.42), (0.55, 0.7, 0.45), R), k=0.2)  # ball
    n = pick(5, 3)
    for i in range(n):
        u = i / (n - 1) * 2 - 1  # -1 = big toe side
        big = i == 0
        x = u * pick(0.98, 0.95) * -s * -1
        r = pick(0.42 if big else 0.32, 0.62 if big else 0.56)
        L = (1.75 if big else 1.55 - 0.18 * abs(u)) * 0.95
        f.add(_limb([P(x * 0.8, 1.9, 0.45), P(x * 1.2, 2.2 + L * 0.45, 0.62), P(x * 1.4, 2.2 + L, 0.32)], [r, r * 1.02, r * 0.98], 5), k=0.08)


def _fist(f, s):
    """Hand closed round the haft."""
    pick = config.fdm_pick
    c, ax, wr = FIST[s], HAFT[s], WRI[s]
    u = wr - c
    u = _n(u - ax * (u @ ax))
    v = np.cross(ax, u) * s
    rh = 0.5
    f.add(Ellipsoid(c + u * 0.62, (0.52, 0.9, 1.05), np.stack([u, v, np.cross(u, v)], 1)), k=0.15)
    f.add(Cone(wr, c + u * 0.7, 0.5, 0.6), k=0.2)
    n = pick(4, 3)
    r = pick(0.33, 0.45)
    for i in range(n):
        h = (i - (n - 1) / 2) * pick(0.56, 0.75)
        rr = rh + r * 0.62
        P = []
        for q in (25, 75, 125, 170, 215):
            q = math.radians(q)
            g = 1.18 if 1.2 < q < 1.7 or 2.2 < q < 2.5 else 1.0  # knuckles
            P.append(c + ax * h + (u * math.cos(q) + v * math.sin(q)) * rr * g)
        f.add(_limb(P, [r * 1.05, r * 1.08, r, r, r * 0.95], 5), k=0.05)
    rr = rh + 0.4
    P = [c + ax * (0.35 + 0.35 * j) + (u * math.cos(q) + v * math.sin(q)) * rr for j, q in enumerate((-0.35, -1.0, -1.75))]
    f.add(_limb(P, [0.42, pick(0.38, 0.5), pick(0.36, 0.48)], 5), k=0.08)


# ------------------------------------------------------------------ axe
def _splinters(f, c, d, rng, n):
    R = _frame(d)
    for i in range(n):
        a = i * 2.4
        o = (R[:, 0] * math.cos(a) + R[:, 1] * math.sin(a)) * 0.22
        L = 0.5 + 1.9 * ((i * 0.618) % 1.0)
        f.add(Cone(c + o - d * 0.5, c + o * 2.3 + d * L, config.fdm_pick(0.36, 0.56), config.fdm_pick(0.3, 0.5)), k=0.02)


def _axe(f, rng):
    pick = config.fdm_pick
    r = pick(0.5, 0.58)
    # head half, in the raised fist
    c, d = FIST[-1], HAFT[-1]
    top = c + d * 4.3
    f.add(Cone(c - d * 1.6, top, r), k=0.05)
    _splinters(f, c - d * 1.7, -d, rng, pick(6, 3))
    bx = _n(A([-1.0, -0.25, 0]) - d * (A([-1.0, -0.25, 0]) @ d))  # toward the edge
    nn = np.cross(d, bx)
    E = c + d * 3.45

    def blade(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        p = [(X - E[0]) * w[0] + (Y - E[1]) * w[1] + (Z - E[2]) * w[2] for w in (bx, nn, d)]
        x, t, z = p
        hh = 0.85 + 1.25 * np.clip((x - 0.5) / 2.6, 0, 1) ** 1.7  # flares toward the edge
        z = z + 0.12 * np.clip(x, 0, 3) ** 1.5  # bearded
        edge = np.sqrt((x + 0.6) ** 2 + z ** 2) - 3.85
        th = np.interp(x, [-1.4, 0.6, 2.4, 3.3], [0.95, 0.85, 0.5, pick(0.33, 0.52)])
        nick = 0.22 - np.sqrt((x - 3.2) ** 2 + (z - 0.75) ** 2)  # a nick in the edge
        return np.maximum(np.maximum(smax(smax(np.abs(z) - hh, edge, 0.1), -1.35 - x, 0.15), np.abs(t) - th), nick) * 0.75
    f.add(Func(blade, E - 4.3, E + 4.3), k=0.04)
    # the long half in the low fist
    c, d = FIST[1], HAFT[1]
    lo = c - d * 4.6
    f.add(_limb([c + d * 1.7, c, c - d * 2.8, lo + A([0, -0.15, 0])], [r, r, r * 1.05, r * 1.25], 6), k=0.05)
    f.add(Ellipsoid(lo + A([0, -0.25, 0]), (0.78, 0.9, 0.62)), k=0.2)  # knob
    _splinters(f, c + d * 1.7, d, rng, pick(6, 3))


# ------------------------------------------------------------------ head
def _head(f, rng):
    pick = config.fdm_pick
    H = HEAD
    f.add(H.ell((0, 0.3, 0.55), (1.95, 2.05, 1.95)), k=0.3)
    f.add(H.ell((0, -0.65, -1.05), (1.6, 1.4, 1.1)), k=0.4)
    f.add(H.ell((0, -1.6, -1.75), (0.75, 0.5, 0.45)), k=0.3)  # chin
    for s in (-1, 1):
        f.add(H.ell((s * 1.18, -1.35, -0.42), (0.62, 0.55, 0.5)), k=0.3)  # cheeks lifted by the grin
        f.sub(H.ell((s * 0.84, -1.98, 0.42), (0.74, 0.5, 0.56)), k=0.12)
        f.add(H.sphere((s * 0.82, -1.42, 0.42), 0.57), k=0.02)
        f.add(H.cone((s * 0.22, -1.98, 0.82), (s * 1.0, -1.88, 1.25), 0.34, 0.36), k=0.12)  # scowling brow
        f.add(H.cone((s * 1.0, -1.88, 1.25), (s * 1.7, -1.2, 1.2), 0.36, 0.25), k=0.12)
        f.add(_limb([H.p(p) for p in ((s * 0.3, -1.88, 0.03), (s * 0.85, -1.85, -0.13), (s * 1.4, -1.45, 0.14))], [0.17, 0.22, 0.17], 5), k=0.08)
        if not config.FDM:
            f.sub(H.sphere((s * 0.74, -1.98, 0.4), 0.18), k=0.03)
    f.add(H.cone((0, -1.85, 0.5), (0, -2.3, -0.2), 0.32, 0.42), k=0.15)  # broad nose
    for s in (-1, 1):
        f.add(H.ell((s * 0.42, -2.1, -0.25), (0.35, 0.36, 0.28)), k=0.1)
        if not config.FDM:
            f.sub(H.sphere((s * 0.27, -2.42, -0.45), 0.15), k=0.05)
    # grin: a wide gash with its corners pulled up, lips, pointed teeth
    q = np.linspace(-1, 1, 11)
    M = [A([1.35 * t, -2.02 + 0.62 * t * t, -1.18 + 0.55 * t * t]) for t in q]
    W = 0.44 * np.sqrt(np.clip(1 - (0.93 * q) ** 4, 0, 1)) + 0.05
    for o, k in ((1, 1), (-1, 1)):
        f.add(_limb([H.p(m + A([0, pick(0.16, 0.24), o * (w + pick(0.16, 0.24))])) for m, w in zip(M, W)], [pick(0.28, 0.42) * H.s] * 11, 3), k=0.12)
    f.sub(_limb([H.p(m + A([0, 0.0, 0])) for m in M], list(W * H.s), 3), k=pick(0.05, 0.12))
    n = pick(7, 4)
    for i in range(n):
        t = (i + 0.5) / n * 2 - 1
        t *= 0.88
        w = float(np.interp(t, q, W))
        b = A([1.35 * t, -1.83 + 0.55 * t * t, -1.18 + 0.55 * t * t])
        L = (0.66 if i in (1, n - 2) else 0.46)
        for o in pick((1, -1), (1,)):
            x = 0.0 if o > 0 else 0.17
            f.add(H.cone(b + A([x, 0.05, o * (w + 0.05)]), b + A([x, -0.05, o * (w - L)]), pick(0.27, 0.42), pick(0.09, 0.34)), k=0.02)
    # ears: long, pointed, cupped, swept out and back
    for s in (-1, 1):
        P = [H.p(p) for p in ((s * 1.6, 0.1, 0.1), (s * 2.6, 0.45, 0.6), (s * 3.7, 0.9, 1.35), (s * 4.75, 1.35, 2.3))]
        up = H.R @ A([-s * 0.15, -1.0, 0.35])
        _ribbon(f, P, [0.85, 1.12, 0.82, 0.38], pick(0.46, 0.7), up, k=0.1, n=7)
        cup = _curve([H.p(p) + _n(up) * pick(0.47, 0.76) for p in ((s * 1.95, 0.2, 0.15), (s * 2.7, 0.5, 0.6), (s * 3.75, 0.92, 1.35))], 6)
        for i, p in enumerate(cup):
            r = 0.55 - 0.3 * i / (len(cup) - 1)
            f.sub(Ellipsoid(p, (r, 0.2, r * 1.3), _frame(cup[1] - cup[0], up)), k=0.14)
        f.add(H.ell((s * 1.95, -0.25, -0.25), (0.3, 0.3, 0.4)), k=0.1)


def _flames(f, rng):
    """Hair burning upward: tongues that rise from the scalp and are blown back, in layers."""
    pick = config.fdm_pick
    H = HEAD
    f.add(H.ell((0, 1.1, 1.6), (1.95, 1.9, 1.8)), k=0.35)
    f.add(H.ell((0, 2.3, 2.7), (1.25, 1.2, 1.6), rot_matrix(-32, 0, 0)), k=0.5)
    rows = pick(((1.0, 15, 2.7), (0.7, 11, 4.0), (0.34, 6, 4.7), (0.0, 1, 5.0)), ((0.98, 10, 2.8), (0.6, 7, 4.2), (0.2, 3, 4.9)))
    for lev, n, L in rows:
        for i in range(n):
            a = 2 * math.pi * (i + 0.5 * (n % 2)) / n + rng.uniform(-0.1, 0.1)
            e = A([math.sin(a), -math.cos(a), 0])
            fr = max(-e[1], 0)  # 1 at the forehead
            root = A([1.85 * lev * e[0], 0.6 + 1.7 * lev * e[1], 1.3 + 1.1 * math.sqrt(1 - 0.9 * lev ** 2) + 0.25 * fr])
            ln = L * rng.uniform(0.8, 1.25)
            sg = 1 if e[0] >= 0 else -1  # the tongues curl outward, then lick back in
            side = A([math.cos(a), math.sin(a), 0]) * sg * (-1) ** (i // 2)
            w = 0.55 * rng.uniform(0.7, 1.2)
            P = [root - e * 0.4 - A([0, 0, 0.6]),
                 root + e * 0.5 + A([0, 0.08 * ln, 0.24 * ln]) + side * w * 0.6,
                 root + e * (0.4 + 0.5 * lev) + A([0, 0.3 * ln, 0.5 * ln]) - side * w * 0.5,
                 root + e * (0.4 + 0.6 * lev) * (1 - 0.4 * fr) + A([0, 0.52 * ln, 0.74 * ln]) - side * w * 0.2,
                 root + e * (0.4 + 0.9 * lev) * (1 - 0.8 * fr) + A([0, 0.62 * ln, 1.0 * ln]) + side * w * 1.5]
            r = 0.5 + 0.1 * L
            f.add(_limb([H.p(p) for p in P], [r * 0.7, r, r * 0.85, max(r * 0.55, pick(0.36, 0.55)), pick(0.29, 0.48)], 8), k=pick(0.06, 0.1))
    # nape: ragged tongues run down between the shoulders
    n = pick(9, 5)
    for lay in pick((0, 1), (0,)):
        for i in range(n - lay):
            x = ((i + 0.5 * lay) / (n - 1) - 0.5) * 2
            L = rng.uniform(0.75, 1.3) * (1.0 - 0.3 * abs(x)) * (0.72 if lay else 1)
            o = 0.45 * lay + rng.uniform(0, 0.2)
            w = 0.3 * (-1) ** i
            P = [H.p((1.6 * x, 1.7 - 0.7 * x * x + o, 1.3)), H.p((1.85 * x + w, 2.65 - 0.7 * x * x + o, 0.1)), H.p((1.75 * x - w, 3.2 - 0.6 * x * x + o, -1.7 * L)), H.p((1.9 * x + 1.5 * w, 4.0 - 0.6 * x * x + o * 1.6, -3.3 * L))]
            f.add(_limb(P, [0.5, 0.58, 0.46, pick(0.29, 0.5)], 7), k=0.05)


# ------------------------------------------------------------------ dress
def _leaf(f, P, w, t, up):
    """Leaf with a midrib along the points P."""
    pick = config.fdm_pick
    _ribbon(f, P, [w * 0.5, w * 0.95, w, w * 0.7, pick(0.31, 0.5)], t, up, k=0.05, n=5)
    C = _curve(P, 5)
    u = _n(A(up, float))
    f.add(_limb([p + u * t * 0.92 for p in C[:-2]], [pick(0.19, 0.26)] * (len(C) - 2), 2), k=0.05)


def _dress(f, rng):
    pick = config.fdm_pick
    ring = lambda a, z, r=0.0: A([(2.1 + r) * math.sin(a), 0.4 - (1.72 + r) * math.cos(a), z])  # noqa: E731
    for z0, L, n, o, r in pick(((9.55, 3.4, 9, 0.0, 0.0), (9.9, 2.5, 9, 0.5, 0.38)), ((9.7, 2.9, 9, 0.0, 0.15),)):
        for i in range(n):
            a = 2 * math.pi * (i + o) / n + rng.uniform(-0.08, 0.08)
            e = A([math.sin(a), -math.cos(a), 0])
            ln = L * rng.uniform(0.85, 1.15)
            p = ring(a, z0, r)
            # lifted over the thighs in front, blown back behind
            lift = 0.95 * max(-e[1], 0) + 0.55 * abs(e[0])
            tw = A([-e[1], e[0], 0]) * rng.uniform(-0.35, 0.35)
            P = [p + A([0, 0, 0.25]), p + e * (0.35 + 0.25 * lift) - A([0, 0, 0.28 * ln]), p + e * (0.5 + 0.5 * lift) - A([0, 0, 0.55 * ln]) + tw * 0.5,
                 p + e * (0.55 + 0.7 * lift) + A([0, 0.25, -0.8 * ln]) + tw, p + e * (0.75 + 0.75 * lift) + A([0, 0.45, -ln]) + tw * 1.6]
            _leaf(f, P, pick(1.0, 1.0), pick(0.35, 0.57), e + A([0, 0, 0.35]))
    _rope(f, [ring(t, 10.0 + 0.12 * math.sin(2 * t), 0.18) for t in np.linspace(0, 2 * math.pi, 37)], 0.4)
    # necklace of seeds with jaguar teeth
    n = pick(17, 9)
    for i in range(n):
        t = (i / (n - 1) - 0.5) * 2
        o = A([2.0 * t, -2.9 + 1.7 * t * t, 13.55 + 1.55 * t * t])
        s = f.surface_point(A([o[0] * 0.6, -0.9, o[2]]), A([o[0] * 0.35, -1.0, 0.12]), 3.0)
        if s is None:
            continue
        f.add(Sphere(s + A([0, -0.08, 0]), pick(0.29, 0.45)), k=0.03)
        if i % pick(3, 2) == pick(2, 0) and abs(t) < 0.7:
            f.add(_limb([s + A([0, -0.12, 0]), s + A([0.05 * t, -0.3, -0.65]), s + A([0, -0.1, -1.25])], [0.36, pick(0.33, 0.48), pick(0.27, 0.45)], 4), k=0.05)
    # feathers tied round the upper arms
    for s in (-1, 1):
        d = _n(ELB[s] - SHO[s])
        c = SHO[s] + d * 1.75
        for o in pick((-0.2, 0.2), (0.0,)):
            f.add(Torus(c + d * o, d, 0.78, pick(0.25, 0.42)), k=0.03)
        R = _frame(d, (0, 0.9, 0.3))
        for q in pick((-0.55, 0.0, 0.55), (-0.3, 0.45)):
            e = R[:, 1] * math.cos(q) + R[:, 0] * math.sin(q)
            p = c + e * 0.75
            _leaf(f, [p, p + e * 0.8 + A([0, 0.2, -0.3]), p + e * 1.4 + A([0, 0.35, -1.0]), p + e * 1.7 + A([0, 0.5, -1.9]), p + e * 1.7 + A([0, 0.6, -2.7])], 0.46, pick(0.35, 0.57), e + A([0, 0, 0.3]))


# ------------------------------------------------------------------ forest floor
def _log(f, seed):
    pick = config.fdm_pick
    a, b = LOG
    d = b - a
    L = float(np.linalg.norm(d))
    R = _frame(d)
    n1, n2 = Noise2(0.8, seed + 3), Noise2(0.35, seed + 4)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        p = [(X - a[0]) * R[0, i] + (Y - a[1]) * R[1, i] + (Z - a[2]) * R[2, i] for i in range(3)]
        th = np.arctan2(p[0], p[1])
        r = np.sqrt(p[0] ** 2 + p[1] ** 2)
        w = th * 2.6 + 0.35 * n1(p[2] * 0.4, th * 1.2)  # bark: long plates split by furrows
        g = np.abs(((w * 1.45 + 0.25 * np.sin(p[2] * 0.9)) % 1.0) - 0.5) * 2
        bark = pick(0.22, 0.15) * np.clip(g * 1.7, 0, 1) + 0.07 * n2(th * 2.6, p[2] * 0.35)
        cr = np.abs(((p[2] / 1.9 + 0.5 * np.floor(w * 1.45)) % 1.0) - 0.5) * 2
        bark = bark - pick(0.14, 0.08) * np.clip(1 - cr / 0.12, 0, 1)
        side = r - (LOG_R - 0.12 + bark + 0.12 * np.sin(2 * th + 0.3 * p[2]))
        # sawn ends with rings; the bark stands a little proud of the wood
        ring = pick(0.09, 0.07) * np.cos(2 * math.pi * r / pick(0.52, 0.8)) * (r < LOG_R - 0.35)
        crack = pick(0.12, 0.0) * np.clip(1 - np.abs(p[0] * 0.8 + p[1] * 0.6) / 0.14, 0, 1) * (r < 1.9)
        end = 0.14 * (r < LOG_R - 0.3) + ring + crack
        cut = np.maximum(p[2] - L + end, -p[2] + end)
        # the axe's notch
        nz, ny = p[2] - 2.9, p[0] * R[2, 0] + p[1] * R[2, 1]
        notch = np.minimum(1.35 - np.abs(nz) - 0.85 * (LOG_R - ny), 9)
        return np.maximum(np.maximum(side, cut), notch * 0.75) * 0.8
    e = LOG_R + 0.7
    f.add(Func(fn, np.minimum(a, b) - A([0.2, e, e]), np.maximum(a, b) + A([0.2, e, e])), k=0.04)


def _ground(seed, RT):
    n1, n2, n3 = Noise2(2.6, seed), Noise2(0.9, seed + 1), Noise2(0.4, seed + 2)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[:, :, 0], Y[:, :, 0]
        r = np.sqrt(x * x + y * y)
        t = 0.38 + 0.2 * n1(x, y) + 0.12 * n2(x, y) + 0.05 * n3(x, y)
        t = t + 0.7 * np.exp(-((y - np.interp(x, [LOG[0][0], LOG[1][0]], [LOG[0][1], LOG[1][1]])) / 2.6) ** 4)  # litter banked against the log
        flat = np.exp(-(((x - ANK[-1][0]) / 1.5) ** 2 + ((y - ANK[-1][1] - 0.8) / 2.7) ** 2) ** 2)
        t = t * (1 - flat) + 0.45 * flat
        for cx, cy, rz in ((-2.6, 7.3, 8), (0.6, 9.0, -6)):  # tracks: heel to the front, toes behind
            c, s = math.cos(math.radians(rz)), math.sin(math.radians(rz))
            u, v = (x - cx) * c + (y - cy) * s, -(x - cx) * s + (y - cy) * c
            m = np.minimum(np.sqrt((u / 0.62) ** 2 + ((v + 0.85) / 0.65) ** 2), np.sqrt((u / 0.72) ** 2 + ((v - 0.25) / 0.95) ** 2))
            for j in range(5):
                m = np.minimum(m, np.sqrt((u + 0.78 - 0.4 * j) ** 2 + (v - 1.72 + 0.1 * j) ** 2) / (0.21 if j else 0.29))
            t = t - 0.42 * np.clip((1.15 - m) / 0.3, 0, 1) + 0.12 * np.exp(-((m - 1.4) / 0.25) ** 2)
        t = np.maximum(t, 0.05) * np.clip((RT - r) / 1.1, 0, 1) ** 0.5
        return np.maximum(np.maximum(Z - t[:, :, None], -0.6 - Z), np.sqrt(X * X + Y * Y) - RT) * 0.75
    return Func(fn, (-RT, -RT, -0.7), (RT, RT, 1.9))


def _tortoise(f):
    pick = config.fdm_pick
    T = Local((5.4, -7.2, 0.35), rot_matrix(0, 0, -62), 1.0)
    n = pick(1.0, 0.5)

    def shell(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        p = [(X - T.c[0]) * T.R[0, i] + (Y - T.c[1]) * T.R[1, i] + (Z - T.c[2]) * T.R[2, i] for i in range(3)]
        k = np.sqrt((p[0] / 1.75) ** 2 + (p[1] / 2.3) ** 2 + ((p[2] - 0.55) / 1.75) ** 2)
        # scutes: distance to the nearest two of a set of centres
        C = [(0, -1.45), (0, -0.1), (0, 1.25)] + [(s * 1.35, y) for s in (-1, 1) for y in (-1.5, -0.45, 0.6, 1.6)]
        D = np.sort(np.stack([np.sqrt((p[0] - a) ** 2 + (p[1] - b) ** 2) for a, b in C]), 0)
        q = D[1] - D[0]
        g = n * (0.17 * np.clip(1 - q / 0.28, 0, 1) - 0.12 * np.clip(1 - D[0] / 0.65, 0, 1) - 0.0)
        return np.maximum((k - 1) * 1.6 + g, 0.45 - p[2]) * 0.75
    f.add(Func(shell, T.c - 2.6, T.c + 2.8), k=0.05)
    f.add(T.ell((0, 0, 0.55), (1.85, 2.4, 0.38)), k=0.08)
    f.add(T.ell((0, 0, 0.3), (1.35, 1.9, 0.5)), k=0.1)
    f.add(T.cone((0, -1.9, 0.75), (0, -2.9, 1.35), 0.5, 0.5), k=0.15)
    f.add(T.ell((0, -3.15, 1.45), (0.55, 0.72, 0.5)), k=0.12)
    for s in (-1, 1):
        if not config.FDM:
            f.sub(T.sphere((s * 0.5, -3.35, 1.6), 0.14), k=0.03)
        for y, dy in ((-1.5, -0.75), (1.55, 0.6)):
            f.add(T.cone((s * 1.05, y, 0.6), (s * 1.8, y + dy, 0.1), 0.56, 0.5), k=0.12)


def _fern(f, c, a0, n, L, rng):
    """Clump of arching fronds with leaflets."""
    pick = config.fdm_pick
    r = pick(0.36, 0.57)
    for i in range(n):
        a = a0 + i * 3.5 / (n - 1) + rng.uniform(-0.1, 0.1)  # away from the log
        e = A([math.cos(a), math.sin(a), 0])
        ln = L * rng.uniform(0.85, 1.1)
        P = _inside(_curve([c, c + e * 0.25 * ln + A([0, 0, 0.6 * ln]), c + e * 0.65 * ln + A([0, 0, 0.78 * ln]), c + e * ln + A([0, 0, 0.45 * ln])], 5), 11.0)
        for p, q in zip(P[:-1], P[1:]):
            f.add(Cone(p, q, r), k=0.04)
        s = np.cross(e, A([0, 0, 1.0]))
        if config.FDM:
            _ribbon(f, [P[4], P[8], P[12], P[-1]], [0.7, 1.1, 0.95, 0.57], 0.6, A([0, 0, 1.0]) + e * 0.4, n=3)
            continue
        for j in range(3, len(P) - 1, 2):
            w = 1.45 * math.sin(math.pi * (j - 1) / (len(P) + 0.5))
            t = _n(P[j + 1] - P[j - 1])
            for k in (-1, 1):
                f.add(Cone(P[j], _inside([P[j] + s * k * w + t * 0.45 * w - A([0, 0, 0.18 * w])], 11.1)[0], 0.33, 0.3), k=0.04)


def _litter(f, rng):
    pick = config.fdm_pick
    # bracket fungi on the front of the log
    for x, z, r in pick(((-7.6, 2.6, 1.1), (-6.6, 1.7, 0.85), (6.6, 3.0, 1.15), (7.8, 2.0, 0.95)), ((-7.4, 2.4, 1.2), (7.0, 2.6, 1.3))):
        y = float(np.interp(x, [LOG[0][0], LOG[1][0]], [LOG[0][1], LOG[1][1]])) - math.sqrt(LOG_R ** 2 - (z - 2.2) ** 2)
        f.add(Ellipsoid((x, y, z), (r * 1.15, r, pick(0.38, 0.57)), rot_matrix(8, 0, 0)), k=0.08)
        f.add(Ellipsoid((x, y + 0.2, z + 0.3), (r * 0.75, r * 0.6, 0.3), rot_matrix(8, 0, 0)), k=0.06)
    # liana wound over the trunk
    P = []
    for t in np.linspace(0, 1, 15):
        x = 8.6 - 3.6 * t
        yc = float(np.interp(x, [LOG[0][0], LOG[1][0]], [LOG[0][1], LOG[1][1]]))
        a = -2.0 + 4.6 * t
        P.append((x, yc + (LOG_R + 0.18) * math.sin(a), 2.25 + (LOG_R + 0.18) * math.cos(a)))
    f.add(_limb(P, [pick(0.42, 0.57)] * len(P), 3), k=0.06)
    # stump of a branch on the back
    f.add(_limb([(-5.4, 4.2, 3.8), (-6.0, 5.8, 5.4), (-6.2, 6.5, 6.6)], [0.95, 0.72, 0.62], 5), k=0.35)
    _splinters(f, A([-6.2, 6.5, 6.5]), _n(A([-0.1, 0.35, 1.0])), rng, pick(5, 3))
    # bottle of cachaca, corked, and a coil of rope tobacco
    B = Local((1.6, -3.9, 1.0), rot_matrix(-82, 0, 118), 1.0)
    f.add(B.cone((0, 0, -0.9), (0, 0, 1.2), 0.82), k=0.05)
    f.add(B.cone((0, 0, 1.2), (0, 0, 2.2), 0.8, 0.45), k=0.12)
    f.add(B.cone((0, 0, 2.2), (0, 0, 3.1), pick(0.4, 0.57)), k=0.03)
    f.add(Torus(B.p((0, 0, 2.95)), B.R[:, 2], 0.4, pick(0.2, 0.3)), k=0.03)
    if not config.FDM:
        for z in (-0.75, 1.05):
            f.add(Torus(B.p((0, 0, z)), B.R[:, 2], 0.8, 0.13), k=0.03)
    c = A([-7.6, -4.2, 0.62])
    C = [c + A([(0.6 + 0.115 * t) * math.cos(t), (0.6 + 0.115 * t) * math.sin(t), 0.05 * math.sin(3 * t)]) for t in np.linspace(0, 4 * math.pi, 45)]
    _rope(f, C + [C[-1] + A([0.1, 1.0, -0.1])], pick(0.42, 0.5))
    _rope(f, [c + A([1.05 * math.cos(t), 1.05 * math.sin(t), 0.62 - 0.03 * t]) for t in np.linspace(1, 7.5, 25)], pick(0.42, 0.5))
    # fallen leaves
    for x, y, a, s in ((-6.0, -8.0, 40, 1.1), (0.6, -8.4, -35, 1.05), (8.9, -3.4, 80, 1.05), (-9.8, -1.0, 100, 1.0), (-6.9, 8.0, -50, 1.0), (-1.6, -8.0, 160, 0.8)):
        q = math.radians(a)
        e = A([math.cos(q), math.sin(q), 0])
        c = A([x, y, 0.55])
        _leaf(f, [c - e * 1.3 * s + A([0, 0, 0.15]), c - e * 0.6 * s, c, c + e * 0.7 * s, c + e * 1.4 * s + A([0, 0, 0.2])], 0.68 * s, pick(0.35, 0.57), (0.1, 0.05, 1.0))
    _fern(f, A([6.4, 7.0, 0.3]), -0.2, pick(5, 4), 3.9, rng)


def build(seed=1560):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.08, 0.09))
    rng = np.random.default_rng(seed)
    f = Field((-11.7, -11.7, -0.7), (11.7, 11.7, 28.5), h)
    _body(f)
    for s in (-1, 1):
        _foot(f, s)
    if not config.FDM:  # skin
        b = np.abs(f.d) < 0.3
        g = [np.broadcast_to(q, f.d.shape)[b] for q in f.grid()]
        f.d[b] += (0.02 * Noise3(0.6, seed + 7)(*g)).astype(np.float32)
    _head(f, rng)
    _dress(f, rng)
    _flames(f, rng)
    _axe(f, rng)
    for s in (-1, 1):
        _fist(f, s)
    f.d -= config.fdm_pick(0.0, 0.07)  # FDM: the whole figure grows a little (tips, fingers, lids)
    f.add(_ground(seed, R_top - 0.2))
    _log(f, seed)
    _litter(f, rng)
    _tortoise(f)
    global HEAD_TOP
    HEAD_TOP = float(HEAD.p((0, 0.3, 2.5))[2])
    f.fill_voids()
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, np.maximum(np.sqrt(X * X + Y * Y) - (R_top - 0.05), -0.6 - Z)).astype(np.float32)
    m = f.to_manifold()
    if config.QUALITY == "print":
        m = m.simplify(0.01)
    m = bevel_base(D) + m.translate((0, 0, H))
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", sorted(((round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in parts), key=lambda q: q[0])[:-1])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the skull above the base top (flames excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/curupira.py",
#  "items": [
#   {"id": "detail:curupira", "name": "Curupira", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.8, "preview": "dnd-minis/previews/detail/curupira.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest", "jungle"],
#     "features": ["axe", "backward feet", "bottle", "felled log", "fern", "flaming hair", "footprints", "pointed ears", "pointed teeth", "red hair", "tobacco", "tortoise"],
#     "gear": ["feather armband", "leaf skirt", "tooth necklace"],
#     "origin": ["latin american"],
#     "pose": ["lunging off a felled tree, snapped axe in both fists"],
#     "race": ["curupira"],
#     "role": ["forest guardian"],
#     "weapons": ["broken axe"]}}
#  ]}
# ///

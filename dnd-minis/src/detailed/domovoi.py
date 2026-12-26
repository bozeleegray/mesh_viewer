"""Domovoi, Small, 25 mm base: the household spirit of Slavic folklore, a little old man covered head to foot
in shaggy grey hair who lives behind the stove. He guards the house and plays tricks when he is neglected.

Detail pass, sculpted from scratch:
- Pose: storming out from beside the stove after a thieving mouse, birch besom swung back over his shoulder, the other
  hand pointing at the thief.
- Head: big for the body, shouting; a bulbous nose, hollow cheeks, glaring eyes under tufted brows, pointed ears, hair
  streaming back, a moustache, and a beard to the knees, blown to one side and tied near its tip.
- Body: shaggy with stranded locks that hang along each limb, a knotted sash, foot wraps (onuchi) with crossed cords and
  plaited bast shoes (lapti).
- Base: plank floor with a Russian stove (pech): stepped cornice, chimney, arched mouth with an iron pot over the embers,
  a hearth shelf, two warming niches, a sun rosette, plaster fallen from the bricks. A cat watches from the quilt on top.
  The bowl of milk left out for him lies knocked over; the mouse has the bread. By the stove lies the old bast shoe on a
  cord in which a family carries its domovoi to a new house.
In FDM the fingers, twigs, locks and cords are thicker and fewer, and the stove has one niche.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.gray_ooze import _curve
from detailed.krampus import _along, _seg, _seg_dist
from detailed.rusalka import _limb

META = {"name": "Domovoi", "diam": 25.0, "size": "S", "height": 13.0, "color": (150, 140, 128)}
TAGS = {"category": "monster", "race": "domovoi", "creature_type": "fey", "role": "guardian",
        "weapons": ["broom"], "gear": ["broom", "bast shoes", "sash", "milk bowl", "bread"], "armor": "none",
        "features": ["long beard", "shaggy hair", "pointed ears", "bushy brows", "stove", "cat", "mouse"],
        "pose": "charging, broom raised, pointing"}
HEAD_TOP = None

A = lambda v: np.asarray(v, float)  # noqa: E731
FLOOR = 0.4  # top of the planks
HEAD = Local((-1.0, -3.9, 10.6), rot_matrix(-10, -5, 16), 1.0)
HIP = {-1: A([-2.5, -1.2, 4.6]), 1: A([-0.7, -1.7, 4.6])}
KNEE = {-1: A([-3.6, -1.3, 2.9]), 1: A([0.5, -3.9, 3.5])}
ANK = {-1: A([-4.3, 1.0, 1.75]), 1: A([0.6, -4.6, 1.2])}
SHO = {-1: A([-3.3, -2.1, 8.5]), 1: A([0.9, -2.7, 8.3])}
ELB = {-1: A([-6.1, -1.0, 9.0]), 1: A([3.4, -3.3, 6.8])}
WRI = {-1: A([-6.7, -1.9, 11.7]), 1: A([4.4, -5.3, 7.5])}
BROOM = A([-6.7, -2.6, 13.0])
BROOM_AX = _n(A([0.3, 0.5, 0.8]))
STOVE = Local((2.35, 5.35, 0.0), np.eye(3), 1.0)  # square to the grid: crisp edges


# ------------------------------------------------------------------ body
def _body(f):
    f.add(Ellipsoid((-1.6, -1.6, 5.2), (2.25, 1.95, 1.9)), k=0.3)
    f.add(Ellipsoid((-1.4, -2.2, 7.3), (2.35, 1.95, 2.2), rot_matrix(14, 0, 0)), k=0.6)
    f.add(Cone(SHO[-1] + A([0.6, 0, 0]), SHO[1] - A([0.6, 0, 0]), 1.15), k=0.6)
    f.add(Cone((-1.2, -2.6, 8.6), HEAD.p((0, 0.4, -0.6)), 1.35, 1.3), k=0.4)
    for s in (-1, 1):
        f.add(Cone(HIP[s], KNEE[s], 1.25, 0.98), k=0.4)
        f.add(Cone(KNEE[s], ANK[s], 0.95, 0.68), k=0.25)
        sh, el, wr = SHO[s], ELB[s], WRI[s]
        f.add(Sphere(sh, 1.15), k=0.4)
        f.add(Cone(sh, el, 0.95, 0.78), k=0.35)
        f.add(Cone(el, wr, 0.8, 0.55), k=0.2)
        f.add(_seg(el, el + (wr - el) * 0.75, 0.9), k=0.25)


BONES = [(SHO, ELB, 0.5), (ELB, WRI, 0.5), (HIP, KNEE, 0.7)]


def _fur(f, rng):
    """Locks of three strands on the body surface, combed along the nearest limb and hanging."""
    pick = config.fdm_pick
    m = f.to_manifold().to_mesh()
    V = np.asarray(m.vert_properties)[:, :3].astype(float)
    V = V[rng.permutation(len(V))]
    N = np.stack([f.sample(V + f.h * d) - f.sample(V - f.h * d) for d in np.eye(3)], 1)
    N /= np.linalg.norm(N, axis=1, keepdims=True) + 1e-9
    segs = [(A([-1.3, -2.4, 8.6]), A([-1.6, -1.6, 4.6]), 0.0)] + [(a[s], b[s], w) for a, b, w in BONES for s in (-1, 1)]
    near = np.argmin(np.stack([_seg_dist(V, a, b) for a, b, _w in segs], 1) - A([2.1, 0.9, 0.9, 0.7, 0.7, 1.1, 1.1]), 1)
    kept, out, gap = np.zeros((0, 3)), [], pick(0.78, 1.25)
    for p, n, i in zip(V, N, near):
        a, b, w = segs[i]
        t = float(np.clip((p - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1))
        if i in (3, 4) and t > 0.8 or p[2] < 2.9 or np.linalg.norm(p - HEAD.c) < 2.4:
            continue
        if len(kept) and np.min(np.sum((kept - p) ** 2, 1)) < gap ** 2:
            continue
        kept = np.vstack([kept, p])
        d = _n(b - a) * w + A([0, 0.12, -1.0]) * (1.0 if i == 0 else 0.6) + rng.normal(size=3) * 0.12
        out.append((p, n, _n(d - n * (d @ n)), (2.0 if i in (0, 5, 6) else 1.6) * rng.uniform(0.8, 1.2)))
    r = pick(0.31, 0.56)
    for p, n, d, L in out:
        sd = np.cross(n, d)
        c = sd * rng.uniform(-0.25, 0.25)
        P = [p - n * 0.3, p + d * L * 0.35 + n * 0.16, p + d * L * 0.7 + n * 0.2 + c * 0.5, p + d * L + n * rng.uniform(0.05, 0.35) + c]
        for q in pick((-1, 0, 1), (0,)):
            f.add(_limb([v + sd * q * o for v, o in zip(P, (0.22, 0.34, 0.24, 0.04))], [r, r * 1.08, r, r * 0.95], 4), k=0.04)


def _plait(u, v):
    """Height 0..1 of a diagonal bast plait: each strip is long one way, rounded across, dipping where it goes under."""
    fu, fv = np.sin(math.pi * (u % 1)), np.sin(math.pi * (v % 1))
    over = (np.floor(u) + np.floor(v)) % 2 == 0
    return np.where(over, np.minimum(1, 3 * fu) * np.sqrt(fv), np.minimum(1, 3 * fv) * np.sqrt(fu)) * (0.75 + 0.25 * over)


def _feet(f):
    """Wrapped shins with crossed cords, plaited bast shoes."""
    pick = config.fdm_pick
    for s, yaw, pit in ((-1, -14, -24), (1, 8, 0)):
        an, kn = ANK[s], KNEE[s]
        ax = _n(kn - an)
        R = _along(ax)
        L = float(np.linalg.norm(kn - an))
        rad = lambda t: 0.72 + 0.3 * t  # noqa: E731
        f.add(Cone(an, an + ax * L * 0.8, 0.72, 0.94), k=0.06)
        for ph in (0, math.pi):  # cords
            C = [an + ax * L * 0.8 * t + (R[:, 0] * math.cos(ph + q) + R[:, 1] * math.sin(ph + q)) * rad(t) for t, q in ((t, 2 * math.pi * 0.9 * t * (1 if ph else -1)) for t in np.linspace(0, 1, 22))]
            for a, b in zip(C[:-1], C[1:]):
                f.add(Cone(a, b, pick(0.2, 0.3)), k=0.03)
        S = Local(an, rot_matrix(0, 0, yaw) @ rot_matrix(pit, 0, 0), 1.0)
        g = pick(0.72, 1.0)

        def shoe(X, Y, Z, S=S, g=g):
            p = [(X - S.c[0]) * S.R[0, i] + (Y - S.c[1]) * S.R[1, i] + (Z - S.c[2]) * S.R[2, i] for i in range(3)]
            y = p[1] + 0.75
            e = (np.sqrt((np.abs(p[0]) / 0.98) ** 2 + (np.abs(y) / 1.75) ** 2 + ((p[2] + 0.2) / 0.78) ** 2) - 1) * 0.85
            u, v = (p[0] + y) / g, (p[0] - y) / g  # diagonal plait
            chk = _plait(u, v)
            return smax(e - pick(0.13, 0.08) * chk, -0.72 - p[2], 0.1) * 0.8
        f.add(Func(shoe, S.c - 2.9, S.c + 2.9), k=0.05)
        f.add(Torus(S.p((0, 0.1, 0.42)), S.R @ A([0, 0.1, 1.0]), 0.78, pick(0.24, 0.34)), k=0.04)  # rim


def _sash(f):
    pick = config.fdm_pick
    c = A([-1.55, -1.75, 5.75])
    ring = lambda a, x=0.0: c + A([(2.55 + x) * math.sin(a), -(2.25 + x) * math.cos(a), 0.1 * math.sin(2 * a)])  # noqa: E731
    th = np.linspace(0, 2 * math.pi, 49)
    for dz in pick((-0.42, 0.0, 0.42), (-0.35, 0.35)):
        for a, b in zip(th[:-1], th[1:]):
            f.add(Cone(ring(a) + A([0, 0, dz]), ring(b) + A([0, 0, dz]), pick(0.33, 0.52)), k=0.04)
    k0 = ring(-0.95, 0.35)  # knot on his right hip, two fringed ends blown back
    f.add(Ellipsoid(k0, (0.6, 0.55, 0.6)), k=0.06)
    for d, L in ((A([-0.55, 0.1, -1.0]), 2.5), (A([-1.0, 0.45, -0.5]), 2.3)):
        d = _n(d)
        for o in pick((-0.28, 0.28), (0.0,)):
            sd = _n(np.cross(d, (0, 1.0, 0))) * o
            f.add(_limb([k0, k0 + d * L * 0.5 + sd + A([0, 0, 0.15]), k0 + d * L + sd * 1.7], [0.34, pick(0.36, 0.55), pick(0.36, 0.55)], 6), k=0.05)


# ------------------------------------------------------------------ head
def _head(f, rng):
    pick = config.fdm_pick
    H = HEAD
    f.add(H.ell((0, 0.2, 0.3), (2.05, 2.05, 2.05)), k=0.3)
    f.add(H.ell((0, -1.0, -1.0), (1.45, 1.1, 1.35)), k=0.3)
    f.add(H.ell((0, -1.55, -2.3), (1.0, 0.8, 0.55)), k=0.2)  # dropped jaw
    f.sub(H.ell((0, -2.35, -1.5), (0.8, 0.95, 0.62)), k=0.06)  # shouting mouth
    f.add(H.ell((0, -1.8, -1.98), (0.45, 0.5, 0.22)), k=0.05)  # tongue
    for x in (-0.32, 0.36):  # the two teeth he has left
        f.add(H.cone((x, -2.0, -0.9), (x, -2.12, -1.25), pick(0.24, 0.3)), k=0.02)
    f.add(H.cone((0, -1.95, 0.55), (0, -2.65, -0.15), 0.4, 0.62), k=0.15)  # nose
    for s in (-1, 1):
        f.add(H.sphere((s * 0.48, -2.45, -0.28), 0.36), k=0.1)
        f.add(H.ell((s * 1.15, -1.6, -0.3), (0.62, 0.55, 0.45), rot_matrix(0, s * 20, 0)), k=0.2)  # cheekbone
        e = A([s * 0.82, -1.72, 0.55])
        f.sub(H.sphere(e, 0.58), k=0.1)
        f.add(H.sphere(e + A([0, 0.08, 0]), 0.47), k=0.02)
        if not config.FDM:
            f.sub(H.sphere(e + A([-s * 0.03, -0.44, -0.02]), 0.17), k=0.03)
            f.add(_limb([H.p(p) for p in ((s * 0.4, -2.05, 0.18), (s * 0.85, -2.1, 0.02), (s * 1.3, -1.75, 0.2))], [0.15, 0.18, 0.14], 5), k=0.06)  # bag under the eye
        for j, (o, u) in enumerate(pick(((0.0, 0.0), (0.12, 0.28), (-0.1, 0.5)), ((0.0, 0.1),))):  # tufted brow, down at the nose
            f.add(_limb([H.p(p) for p in ((s * 0.18, -2.25, 0.8 + u * 0.6), (s * 0.85, -2.4 + o, 1.12 + u), (s * 1.45, -1.95 + o * 0.5, 1.3 + u), (s * 1.85, -1.5, 1.3 + 1.1 * u))], [pick(0.3, 0.56), pick(0.34, 0.6), pick(0.32, 0.6), pick(0.3, 0.56)], 6), k=0.05)
        if not config.FDM:  # furrows across the forehead
            for z, y in ((1.75, -1.62), (2.0, -1.4)):
                f.add(_limb([H.p(p) for p in ((0, y - 0.02, z - 0.1), (s * 0.45, y, z), (s * 0.9, y + 0.32, z - 0.12))], [0.16, 0.17, 0.13], 5), k=0.08)
        # pointed ear
        r = rot_matrix(14, s * 62, s * 24)
        c = A([s * 1.75, -0.1, 0.1])
        f.add(H.ell(c + r @ A([0, 0, 0.95]), (0.62, pick(0.4, 0.58), 1.35), r), k=0.12)
        f.add(H.cone(c + r @ A([0, 0, 1.4]), c + r @ A([0, 0.1, 2.45]), 0.42, pick(0.31, 0.5)), k=0.15)
        if not config.FDM:
            f.sub(H.ell(c + r @ A([0, -0.5, 1.0]), (0.34, 0.3, 0.8), r), k=0.06)
        # moustache
        for j in range(pick(3, 1)):
            o = 0.24 * j
            f.add(_limb([H.p(p) for p in ((s * 0.12, -2.5, -0.66), (s * 0.8, -2.5, -0.72 - o * 0.7), (s * 1.45, -2.05, -1.15 - o * 1.3), (s * 1.95, -1.75, -1.75 - 1.6 * o))], [pick(0.3, 0.5), pick(0.34, 0.52), pick(0.32, 0.5), pick(0.3, 0.5)], 6), k=0.05)
    # hair streaming back from the brow
    r = pick(0.32, 0.55)
    for i in range(pick(120, 34)):
        z = rng.uniform(-0.75, 1.0)
        a = rng.uniform(-math.pi, math.pi)
        d = A([math.cos(a) * math.sqrt(1 - z * z), math.sin(a) * math.sqrt(1 - z * z), z])
        if d[1] < -0.35 and z < 0.75 or abs(d[0]) > 0.75 and -0.45 < z < 0.4 and d[1] < 0.3:
            continue
        q = A([0, 0.2, 0.3]) + d * 1.95
        t = A([d[0] * 0.45, 1.0, 0.25 - 0.55 * max(0.0, d[1])]) + rng.normal(size=3) * 0.12
        t = _n(t - d * min(0.0, t @ d) * 1.0)
        L = rng.uniform(1.8, 2.7)
        P = [q - d * 0.2, q + t * L * 0.4 + d * 0.2, q + t * L * 0.75 + d * 0.15 - A([0, 0, 0.15]), q + t * L + A([0, 0, 0.1])]
        sd = np.cross(d, t)
        for g in pick((-1, 1), (0,)):
            f.add(_limb([H.p(v + sd * g * w) for v, w in zip(P, (0.2, 0.26, 0.18, 0.04))], [r, r * 1.1, r, r * 0.95], 4), k=0.05)


def _beard(f, rng):
    """To the knees, blown to his right, drawn into a cord near the tip."""
    pick = config.fdm_pick
    C = A([HEAD.p((0, -1.45, -2.75)), (-0.95, -5.8, 6.6), (-1.7, -6.0, 5.0), (-2.9, -5.7, 3.7), (-4.4, -5.8, 2.7)])
    w = A([1.3, 1.45, 1.15, 0.6, 0.6])
    f.add(_limb(C[:4], [0.8, 1.05, 0.8, 0.5], 8), k=0.2)
    f.add(Cone(C[1] + A([0, 0.3, 0.4]), (-1.2, -3.6, 6.6), 0.9, 1.0), k=0.4)  # tied to the chest, no gap behind
    f.add(Cone(C[2], (-1.5, -3.2, 5.2), 0.65, 0.8), k=0.4)
    r = pick(0.31, 0.55)
    n = pick(22, 9)
    for i in range(n):
        a = 2 * math.pi * i / n
        ph = rng.uniform(0, 6.28)
        P = []
        for j, (c, ww) in enumerate(zip(C, w)):
            t = _n(C[min(j + 1, 4)] - C[max(j - 1, 0)])
            u = _n(np.cross(t, (0, 1.0, 0)))
            v = np.cross(t, u)
            b = a + 0.22 * math.sin(ph + j * 1.9)
            if j == 4:  # ragged tip
                c = c + t * rng.uniform(-0.5, 0.9)
                ww = ww * rng.uniform(0.3, 1.1)
            P.append(c + (u * math.cos(b) * ww + v * math.sin(b) * ww * 0.72) * (0.86 if j < 4 else 1.0))
        f.add(_limb(P, [r * 1.1, r * 1.25, r * 1.15, r, r], 7), k=0.05)
    t = _n(C[4] - C[2])
    q = C[3] + t * 0.15
    f.add(Torus(q, t, 0.72, pick(0.3, 0.42)), k=0.04)
    f.add(Torus(q + t * 0.42, t, 0.68, pick(0.28, 0.4)), k=0.04)


# ------------------------------------------------------------------ hands and besom
def _fist(f):
    """Right hand closed round the haft: four fingers over the knuckles, thumb across them."""
    c, ax, wr, rh = BROOM, BROOM_AX, WRI[-1], 0.45
    r = config.fdm_pick(0.34, 0.52)
    palm = wr - c + A([-0.2, 0.5, 0])
    palm = _n(palm - ax * (palm @ ax))
    b = -np.cross(ax, palm)
    f.add(Cone(wr, c + palm * 0.7, 0.56, 0.66), k=0.25)
    f.add(Ellipsoid(c + palm * 0.7, (0.55, 0.75, 1.15), np.stack([palm, np.cross(ax, palm), ax], 1)), k=0.15)
    pt = lambda o, a: c + ax * o + (palm * math.cos(math.radians(a)) + b * math.sin(math.radians(a))) * (rh + r * 0.75)  # noqa: E731
    for o, j in config.fdm_pick(((-1.0, 0), (-0.35, 7), (0.32, 9), (0.98, 2)), ((-0.95, 0), (0.0, 6), (0.95, 0))):
        Q = [pt(o * 0.9, 15) + palm * 0.25, pt(o, 72 + j) + b * 0.12, pt(o, 145 + j), pt(o * 0.95, 215 + j)]
        for i in range(3):
            f.add(Cone(Q[i], Q[i + 1], r * (1.08 - 0.05 * i), r * (1.02 - 0.05 * i)), k=0.04)
            f.add(Sphere(Q[i], r * (1.24 - 0.06 * i)), k=0.06)
    f.add(_limb([pt(0.7, -25) + palm * 0.2, pt(1.3, -80), pt(1.2, -140), pt(0.9, -175)], [r * 1.2, r * 1.15, r * 1.1, r], 6), k=0.05)


def _point(f):
    """Left hand: index finger out at the mouse, the rest curled, thumb cocked."""
    pick = config.fdm_pick
    r = pick(0.33, 0.52)
    wr = WRI[1]
    d = _n(A([0.12, -0.9, -0.32]))
    H = Local(wr + d * 0.95, np.stack([_n(np.cross((0, 0, 1.0), -d)), -d, np.cross(_n(np.cross((0, 0, 1.0), -d)), -d)], 1), 1.0)
    f.add(Cone(wr, H.p((0, 0.2, 0)), 0.56, 0.6), k=0.2)
    f.add(H.ell((0, 0, 0), (0.95, 0.95, 0.55)), k=0.15)
    x0 = -0.68
    P = [H.p(p) for p in ((x0, -0.6, 0.1), (x0 - 0.03, -1.55, 0.2), (x0, -2.35, 0.12), (x0 + 0.02, -3.0, 0.0))]
    for i in range(3):
        f.add(Cone(P[i], P[i + 1], r * (1.12 - 0.06 * i), r * (1.04 - 0.05 * i)), k=0.04)
        f.add(Sphere(P[i], r * 1.25), k=0.06)
    for x in pick((-0.12, 0.38, 0.85), (0.05, 0.75)):
        Q = [H.p(p) for p in ((x, -0.6, 0.12), (x, -1.35, 0.0), (x, -1.2, -0.62), (x, -0.45, -0.65))]
        for i in range(3):
            f.add(Cone(Q[i], Q[i + 1], r * 1.05, r), k=0.04)
            f.add(Sphere(Q[i + 1], r * 1.15), k=0.05)
    f.add(_limb([H.p(p) for p in ((-0.7, 0.25, 0.1), (-1.25, -0.3, 0.35), (-1.45, -0.95, 0.85))], [r * 1.15, r * 1.1, r], 6), k=0.06)


def _besom(f, rng):
    pick = config.fdm_pick
    c, ax = BROOM, BROOM_AX
    R = _along(ax)
    bend = R[:, 0] * 0.22
    f.add(_limb([c - ax * 3.6, c - ax * 1.4 + bend, c + ax * 1.5, c + ax * 4.2 - bend, c + ax * 5.4], [config.r_haft(0.45)] * 5, 6), k=0.05)
    for t, a in ((-2.5, 0.6), (2.6, 2.6)):  # knots in the haft
        f.add(Sphere(c + ax * t + (R[:, 0] * math.cos(a) + R[:, 1] * math.sin(a)) * 0.22, 0.4), k=0.12)
    b = c + ax * 3.9
    f.add(Cone(b, b + ax * 3.2, 0.7, 1.1), k=0.08)
    r = pick(0.31, 0.54)
    n = 0
    for ring, m, spread, L in pick(((0.42, 7, 0.12, 5.7), (0.72, 13, 0.27, 5.2), (0.82, 10, 0.42, 4.5)), ((0.4, 4, 0.12, 5.2), (0.72, 8, 0.3, 4.7))):
        for i in range(m):
            a = 2 * math.pi * (i + 0.5 * (n % 2)) / m + rng.uniform(-0.12, 0.12)
            o = R[:, 0] * math.cos(a) + R[:, 1] * math.sin(a)
            l1 = L * rng.uniform(0.86, 1.12)
            P = [b - ax * rng.uniform(0.3, 0.6) + o * ring * 0.8, b + ax * 0.6 + o * ring, b + ax * l1 * 0.55 + o * (ring + l1 * spread * 0.4), b + ax * l1 + o * (ring + l1 * spread) + A([0.0, 0.35, -0.1]) * rng.uniform(0, 1.5)]
            f.add(_limb(P, [r, r, r * 1.05, r * 0.97], 6), k=0.04)
        n += 1
    for z in (0.15, 0.62, 1.09):
        f.add(Torus(b + ax * z, ax, 0.98, pick(0.27, 0.4)), k=0.04)


# ------------------------------------------------------------------ floor
def _floor(seed, RT):
    n1, n2 = Noise2(2.6, seed), Noise2(0.5, seed + 1)
    rng = np.random.default_rng(seed)
    W = 3.1
    off = rng.uniform(-0.05, 0.07, 32)
    cut = rng.uniform(-6, 6, 32)
    th = math.radians(14)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[:, :, 0], Y[:, :, 0]
        u, v = x * math.cos(th) + y * math.sin(th), -x * math.sin(th) + y * math.cos(th)
        j = np.floor(u / W + 0.4).astype(int)
        e = W / 2 - np.abs(u / W + 0.4 - j - 0.5) * W
        c = cut[j + 12]
        e = np.minimum(e, np.abs(v - c))
        grain = np.sin((u + 0.35 * n1(x * 0.6, y * 0.6)) * 9.0 + 1.2 * n1(x + 9, y))
        t = FLOOR + off[j + 12] + 0.045 * grain + 0.03 * n2(x, y) - 0.34 * np.exp(-(e / 0.16) ** 2)
        for sv in (-0.45, 0.45):  # nail heads beside the butt joints
            for su in (-0.8, 0.8):
                q = np.sqrt((v - c + sv) ** 2 + ((u / W + 0.4 - j - 0.5) * W - su) ** 2)
                t = t + 0.14 * np.clip((0.3 - q) / 0.08, 0, 1)
        t = t * np.clip((RT - np.sqrt(x * x + y * y)) / 0.5, 0, 1) ** 0.5
        return np.maximum(np.maximum(Z - t[:, :, None], -0.6 - Z), np.sqrt(X * X + Y * Y) - RT) * 0.8
    return Func(fn, (-RT, -RT, -0.7), (RT, RT, 1.2))


# ------------------------------------------------------------------ stove
SW, SD, SH = 4.6, 2.8, 9.6  # half width, half depth, height to the sleeping ledge


def _stove(f, seed):
    pick = config.fdm_pick
    S = STOVE
    f.add(S.box((0, 0, 0.9), (SW + 0.35, SD + 0.35, 0.95), 0.12))  # plinth
    f.add(S.box((0, 0, SH / 2), (SW, SD, SH / 2), 0.25), k=0.06)
    # plaster fallen away: running-bond bricks in a ragged patch, front and sides
    n = Noise3(1.7, seed + 3)
    bh, bl, mo = 0.86, 1.9, pick(0.1, 0.16)
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.6
    p = np.stack([np.broadcast_to(q, f.d.shape)[band] for q in (X, Y, Z)])
    q = S.R.T @ (p - S.c[:, None])
    front = np.abs(q[1] + SD) < np.abs(np.abs(q[0]) - SW)
    u = np.where(front | (np.abs(q[1] - SD) < np.abs(np.abs(q[0]) - SW)), q[0], q[1])
    row = np.floor(q[2] / bh)
    uu = u / bl + 0.5 * (row % 2)
    e = np.minimum(np.abs(q[2] / bh - row - 0.5) * -bh + bh / 2, (0.5 - np.abs(uu - np.floor(uu) - 0.5)) * bl)
    brick = 0.12 + 0.2 * np.clip(1 - e / (mo * 1.8), 0, 1)
    patch = np.maximum.reduce([
        1.0 - np.hypot((q[0] + 3.9) / 1.9, (q[2] - 3.0) / 2.6) * (q[1] < SD * 0.6) - 9 * (q[1] >= SD * 0.6),
        1.0 - np.hypot((q[0] - 1.6) / 2.6, (q[2] - 6.0) / 2.4) - 9 * (q[1] < SD * 0.5),
        1.0 - np.hypot((q[1] - 0.6) / 1.9, (q[2] - 5.6) / 2.3) - 9 * (q[0] < SW * 0.9)])
    w = np.clip((patch + 0.35 * n(*p)) / 0.07, 0, 1) * (q[2] > 1.9)
    f.d[band] += (w * brick + (1 - w) * 0.03 * Noise3(0.9, seed + 4)(*p)).astype(np.float32)
    # stepped cornice
    for z, x in ((SH - 0.75, 0.22), (SH - 0.2, 0.5)):
        f.add(S.box((0, 0, z), (SW + x, SD + x, pick(0.36, 0.52)), 0.08), k=0.03)
    # chimney
    f.add(S.box((3.0, 1.35, SH + 2.4), (1.35, 1.2, 2.6), 0.15), k=0.08)
    f.add(S.box((3.0, 1.35, SH + 4.4), (1.65, 1.5, pick(0.36, 0.52)), 0.08), k=0.03)
    f.add(S.box((3.0, 1.35, SH + 5.0), (1.45, 1.3, pick(0.36, 0.52)), 0.08), k=0.03)
    f.sub(S.box((3.0, 1.35, SH + 5.4), pick((0.75, 0.62, 0.8), (0.55, 0.42, 0.8)), 0.08), k=0.03)
    if not config.FDM:  # damper plate
        f.add(S.box((3.0, 0.1, SH + 2.6), (0.6, 0.22, 0.42), 0.06), k=0.02)
        f.add(Torus(S.p((3.0, -0.2, SH + 2.5)), S.R @ A([0, 1.0, 0]), 0.3, 0.17), k=0.03)
    # hearth shelf and arched mouth
    mx, mz = 1.75, 3.0
    f.add(S.box((mx, -SD - 0.35, mz - 0.45), (2.35, 0.85, pick(0.4, 0.55)), 0.12), k=0.05)
    for s in (-1, 1):
        f.add(S.cone((mx + s * 1.7, -SD - 0.1, mz - 0.8), (mx + s * 1.7, -SD - 0.65, mz - 0.6), pick(0.36, 0.52)), k=0.08)  # corbels
    a = np.linspace(0, math.pi, pick(9, 7))
    for i, t in enumerate(a):  # voussoirs
        M = rot_matrix(0, math.degrees(math.pi / 2 - t), 0)
        f.add(S.box((mx + 1.85 * math.cos(t), -SD - 0.05, mz + 1.35 + 1.85 * math.sin(t)), (0.27, 0.36, 0.42) if not config.FDM else (0.52, 0.5, 0.5), 0.07, M), k=pick(0.02, 0.12))
    for s in (-1, 1):
        f.add(S.box((mx + s * 1.85, -SD - 0.05, mz + 0.55), (0.42, 0.36, 0.62) if not config.FDM else (0.52, 0.5, 0.65), 0.07), k=pick(0.02, 0.12))

    def mouth(X, Y, Z):
        x, y, z = (((X - S.c[0]) * S.R[0, i] + (Y - S.c[1]) * S.R[1, i] + (Z - S.c[2]) * S.R[2, i]) for i in range(3))
        zz = np.maximum(z - (mz + 1.35), 0)
        return np.maximum(np.maximum(np.sqrt((x - mx) ** 2 + zz ** 2) - 1.45, mz - z), np.abs(y + SD + 0.2) - 2.6)
    f.sub(Func(mouth, S.p((mx, -SD, mz)) - 4, S.p((mx, -SD, mz)) + 4.5), k=0.05)
    rng = np.random.default_rng(seed + 5)
    for i in range(pick(16, 9)):  # embers
        f.add(S.sphere((mx + rng.uniform(-1.15, 1.15), -SD + rng.uniform(-0.1, 1.9), mz + 0.12), rng.uniform(*pick((0.33, 0.48), (0.5, 0.6)))), k=0.05)
    for s in (-1, 1):
        f.add(S.cone((mx + s * 0.95, -SD + 0.2, mz + 0.25), (mx + s * 0.35, -SD + 1.6, mz + 0.45), pick(0.36, 0.52)), k=0.04)  # logs
    P = S.p((mx, -SD + 0.35, mz + 1.35))  # iron pot (chugunok)
    f.add(Ellipsoid(P, (0.92, 0.92, 0.8)), k=0.05)
    f.add(Cone(P - A([0, 0, 0.9]), P - A([0, 0, 0.3]), 0.5, 0.75), k=0.05)
    f.add(Torus(P + A([0, 0, 0.72]), (0, 0, 1.0), 0.62, pick(0.26, 0.36)), k=0.04)
    # warming niches and a sun rosette
    for x in pick((-3.4, -1.7), (-2.4,)):
        f.sub(S.box((x, -SD, 6.6), (0.55, 0.7, 0.6), 0.1), k=0.05)
        f.sub(S.cone((x, -SD - 0.7, 7.15), (x, -SD + 0.12, 7.15), 0.55), k=0.03)
    c = A([mx, -SD - 0.03, 7.55])
    f.add(S.ell(c, (0.42, 0.3, 0.42)), k=0.03)
    for i in range(pick(10, 7)):
        t = 2 * math.pi * i / pick(10, 7)
        o = A([math.cos(t), 0, math.sin(t)])
        f.add(S.cone(c + o * 0.72, c + o * 0.98, pick(0.2, 0.42)), k=pick(0.02, 0.1))


def _quilt_and_cat(f):
    pick = config.fdm_pick
    S = STOVE
    z = SH + 0.2
    g = 1.15

    def quilt(X, Y, Z):  # patchwork, hanging over the front cornice
        x, y, zz = (((X - S.c[0]) * S.R[0, i] + (Y - S.c[1]) * S.R[1, i] + (Z - S.c[2]) * S.R[2, i]) for i in range(3))
        x, y, zz = np.broadcast_arrays(x, y, zz)
        top = np.maximum.reduce([np.abs(x + 1.7) - 2.75, np.abs(y + 0.5) - 2.95 - 0.0 * x, np.abs(zz - z - 0.25) - 0.3])
        wav = 0.14 * np.sin(x * 2.3)
        fall = np.maximum.reduce([np.abs(x + 1.7) - 2.75, np.abs(y + 3.55 + wav) - pick(0.36, 0.5), np.abs(zz - z + 0.75) - 1.3 - 0.12 * np.sin(x * 4.6)])
        v = np.where(y < -3.2, zz, y)
        e = np.minimum(np.abs((x / g) % 1 - 0.5), np.abs((v / g) % 1 - 0.5))
        e = 0.5 - np.maximum(np.abs((x / g) % 1 - 0.5), np.abs((v / g) % 1 - 0.5))
        return smax(np.minimum(top, fall), -9 + 0 * x, 0.1) - 0.08 + 0.16 * np.exp(-(e * g / 0.13) ** 2)
    f.add(Func(quilt, S.p((-1.7, -1.3, z)) - A([3.8, 4.2, 2.6]), S.p((-1.7, -1.3, z)) + A([3.8, 4.2, 1.6])), k=0.06)
    # cat lying along the edge, looking down, tail hanging over
    C = Local(S.p((-1.9, -1.55, z + 1.3)), S.R @ rot_matrix(0, 0, 12), 1.0)
    f.add(C.ell((0.55, 0.25, 0.05), (1.8, 1.1, 1.05)), k=0.1)
    f.add(C.ell((1.5, 0.15, 0.05), (1.0, 1.0, 0.95)), k=0.25)  # haunch
    f.add(C.ell((1.45, -0.6, -0.35), (0.75, 0.42, 0.55)), k=0.12)
    f.add(C.cone((-0.75, -0.2, 0.35), (-1.35, -0.95, 0.75), 0.75, 0.72), k=0.25)
    K = Local(C.p((-1.45, -1.25, 0.95)), C.R @ rot_matrix(22, 0, -6), 1.0)
    f.add(K.ell((0, 0, 0), (0.95, 0.85, 0.78)), k=0.1)
    f.add(K.ell((0, -0.72, -0.24), (0.46, 0.36, 0.32)), k=0.1)
    for s in (-1, 1):
        f.add(K.cone((s * 0.5, 0.05, 0.4), (s * 0.66, 0.05, 0.98), 0.5, pick(0.3, 0.46)), k=0.12)
        if not config.FDM:
            f.sub(K.ell((s * 0.36, -0.76, 0.16), (0.19, 0.16, 0.14)), k=0.03)
        f.add(_limb([C.p(p) for p in ((-0.7 + s * 0.4, -0.5, -0.35), (-1.0 + s * 0.42, -1.4, -0.72), (-1.05 + s * 0.42, -2.3, -0.85))], [0.45, 0.42, 0.42], 5), k=0.08)
    f.add(_limb([C.p(p) for p in ((2.2, 0.0, -0.4), (2.6, -1.0, -0.7), (2.45, -2.2, -0.9), (2.35, -2.45, -2.2), (2.9, -2.4, -3.0))], [0.42, 0.42, 0.42, 0.42, pick(0.4, 0.52)], 7), k=0.06)


# ------------------------------------------------------------------ bowl, mouse, bast shoe
def _props(f, rng):
    pick = config.fdm_pick
    z = FLOOR
    # milk spilled from the tipped bowl
    for x, y, a, b in ((-6.0, -6.6, 1.7, 1.25), (-4.6, -7.9, 1.6, 0.95), (-3.0, -8.7, 1.0, 0.65), (-7.5, -5.4, 0.7, 0.55)):
        f.add(Ellipsoid((x, y, z + 0.02), (a, b, 0.32)), k=0.35)
    B = Local((-7.7, -3.7, z + 1.05), rot_matrix(66, 0, -38), 1.0)
    f.add(B.ell((0, 0, 0), (1.65, 1.65, 1.15)), k=0.05)
    f.sub(B.box((0, 0, 1.55), (2.2, 2.2, 1.25)), k=0.05)
    f.add(Torus(B.p((0, 0, 0.3)), B.R @ A([0, 0, 1.0]), pick(1.42, 1.38), pick(0.33, 0.6)), k=0.05)
    f.sub(B.ell((0, 0, 0.55), pick((1.12, 1.12, 1.0), (0.95, 0.95, 0.7))), k=0.05)
    f.add(B.cone((0, 0, -1.0), (0, 0, -1.2), 0.75), k=0.06)
    # mouse at full stretch with the crust
    M = Local((5.0, -6.7, z), rot_matrix(0, 0, 50), 1.12)
    f.add(M.ell((0, 0.3, 0.72), (0.72, 1.15, 0.68), rot_matrix(8, 0, 0)), k=0.1)
    f.add(M.ell((0, -0.85, 0.8), (0.52, 0.7, 0.5), rot_matrix(12, 0, 0)), k=0.15)
    f.add(M.cone((0, -1.1, 0.72), (0, -1.6, 0.6), 0.36, 0.28), k=0.1)
    for s in (-1, 1):
        f.add(M.ell((s * 0.48, -0.55, 1.28), (0.4, pick(0.29, 0.5), 0.42 if not config.FDM else 0.5), rot_matrix(-15, 0, s * 25)), k=0.04)
        f.add(M.cone((s * 0.45, 0.8, 0.45), (s * 0.7, 1.45, 0.12), pick(0.36, 0.48), pick(0.27, 0.46)), k=0.08)
        f.add(M.cone((s * 0.35, -0.6, 0.45), (s * 0.55, -1.15, 0.1), pick(0.28, 0.46), pick(0.27, 0.46)), k=0.06)
    f.add(_limb([M.p(p) for p in ((0, 1.3, 0.6), (0.2, 2.2, 0.4), (-0.3, 3.1, 0.3), (0.3, 3.9, 0.22))], [pick(0.3, 0.5)] * 4, 6), k=0.05)
    if not config.FDM:
        for s in (-1, 1):
            f.add(M.sphere((s * 0.36, -1.12, 0.98), 0.17), k=0.02)  # eye
    f.add(M.ell((0, -2.0, 0.62), (0.95, 0.5, 0.6)), k=0.03)  # crust of bread
    if not config.FDM:
        for x in (-0.4, 0.05, 0.5):
            f.sub(M.cone((x, -2.2, 1.25), (x + 0.12, -1.7, 1.25), 0.14), k=0.03)
    for x, y in ((3.0, -8.9), (3.9, -9.4), (2.2, -7.9)):  # crumbs
        f.add(Sphere((x, y, z + 0.1), pick(0.34, 0.55)), k=0.05)
    # the old bast shoe on its cord
    S = Local((8.4, -0.9, z + 0.75), rot_matrix(0, 0, 28), 1.0)
    g = pick(0.8, 1.05)

    def shoe(X, Y, Z):
        p = [(X - S.c[0]) * S.R[0, i] + (Y - S.c[1]) * S.R[1, i] + (Z - S.c[2]) * S.R[2, i] for i in range(3)]
        e = (np.sqrt((p[0] / 1.15) ** 2 + (p[1] / 2.2) ** 2 + (p[2] / 1.0) ** 2) - 1) * 1.0
        u, v = (p[0] + p[1] + 0.5 * p[2]) / g, (p[0] - p[1] + 0.5 * p[2]) / g
        chk = _plait(u, v)
        open_ = np.sqrt((p[0] / pick(0.72, 0.5)) ** 2 + ((p[1] - 0.75) / pick(1.05, 0.8)) ** 2 + ((p[2] - pick(0.75, 1.0)) / pick(0.95, 0.6)) ** 2) - 1
        return smax(smax(e - pick(0.14, 0.08) * chk, -0.75 - p[2], 0.1), -open_ * 0.7, 0.08) * 0.8
    f.add(Func(shoe, S.c - 2.7, S.c + 2.7), k=0.05)
    f.add(_limb([S.p(p) for p in ((0, 2.0, 0.4), (-0.7, 2.6, 0.0), (-1.7, 1.9, -0.55), (-2.0, 0.4, -0.6), (-1.5, -0.9, -0.6), (-2.1, -2.0, -0.6))], [pick(0.3, 0.5)] * 6, 6), k=0.05)


def build(seed=1147):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    RT = R_top - 0.2

    def clip(f):
        X, Y, Z = f.grid()
        f.d = np.maximum(f.d, np.maximum(np.sqrt(X * X + Y * Y) - RT, -0.6 - Z)).astype(np.float32)
        return f

    f = Field((-11.6, -10.5, -0.7), (7.4, 7.5, 25.5), config.vox(config.fdm_pick(0.075, 0.085)))
    _body(f)
    _fur(f, rng)
    _feet(f)
    _sash(f)
    _head(f, rng)
    _beard(f, rng)
    _fist(f)
    _besom(f, rng)
    _point(f)
    f.fill_voids()
    g = Field((-R_top, -R_top, -0.7), (R_top, R_top, 16.0), config.vox(0.09))
    _stove(g, seed)
    _quilt_and_cat(g)
    g.add(_floor(seed, RT), k=0.05)
    _props(g, rng)
    global HEAD_TOP
    HEAD_TOP = float(HEAD.p((0, 0.2, 2.35))[2])
    slim = lambda m: m.simplify(0.01) if config.QUALITY == "print" else m  # noqa: E731
    m = slim(clip(f).to_manifold()) + slim(clip(g).to_manifold())
    m = bevel_base(D) + m.translate((0, 0, H))
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", sorted(((round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in parts), key=lambda q: q[0])[:-1])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the head above the base top (raised besom excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/domovoi.py",
#  "items": [
#   {"id": "detail:domovoi", "name": "Domovoi", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 13.0, "preview": "dnd-minis/previews/detail/domovoi.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["bushy brows", "cat", "long beard", "mouse", "pointed ears", "shaggy hair", "stove"],
#     "gear": ["bast shoes", "bread", "broom", "milk bowl", "sash"],
#     "origin": ["slavic"],
#     "pose": ["charging, broom raised, pointing"],
#     "race": ["domovoi"],
#     "role": ["guardian"],
#     "weapons": ["broom"]}}
#  ]}
# ///

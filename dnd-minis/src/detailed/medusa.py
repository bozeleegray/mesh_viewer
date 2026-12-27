"""Medusa, Medium, 25 mm base: she has caught the last hero by the chin and makes him look.

Detail pass, sculpted from scratch:
- Pose: striding down off the step of her ruined temple, leaning over a kneeling hoplite, her right hand clamped under his
  jaw to turn his face up to hers, her left holding a serpent-tipped bow planted on the step.
- Snakes in place of hair: tapering coils with diamond scales, wedge heads, brows and eyes; some rear and strike with
  fangs bared, two go for the hoplite, the long ones hang down her back.
- Dress: a belted chiton blown back by the stride, the left leg bare through its slit, crossed cords over the breast, a
  living snake for a girdle and another round the upper arm. Scales come through the skin of her arms and leg.
- Hoplite: crested helmet, cuirass and a skirt of leather strips. He is stone from the feet to the ribs, cracked through, and
  the flesh is still fighting: his left hand drags at her wrist. The sword arm went first, and has snapped off: it lies
  in front of him, the sword still in its fist.
- Base: worn step, flagstones, his bronze shield propped on the step, a broken fluted column and a stone head from an earlier visit.
In FDM the snakes are fewer, thicker and have their jaws shut; scales, claws and the finest cracks are left out.

Engraved HP 127 (SRD 5.1 Medusa).

Conventions: millimetres, Z up, the medusa faces -Y, x > 0 is her left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.ndimage import map_coordinates
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Ellipsoid, Field, Func, Local, Noise3, Prim, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.loft import curve
from detailed.rusalka import _limb, _pc
from detailed.yokai_kit import A, axes, finish, ground, lay, new_field, on, rod

META = {"name": "Medusa", "diam": 25.0, "size": "M", "height": 30.5, "color": (150, 166, 136)}
TAGS = {"category": "monster", "race": "medusa", "creature_type": "monstrosity", "role": "spellcaster",
        "weapons": ["shortbow", "petrifying gaze", "snake bites"], "gear": ["chiton", "snake girdle", "bow"],
        "armor": "none", "features": ["snake hair", "petrifying gaze", "fangs", "scaly skin", "victim turning to stone"],
        "pose": "striding down a step, forcing a kneeling hoplite to look at her"}
HEAD_TOP = None

STEP = 1.7  # height of the temple step
EN, EC = _n(A(0.37, 0.93, 0)), -1.1  # its edge: the step is where EN . (x, y) > EC
G = Local((-0.9, -0.5, 26.9), rot_matrix(0, 0, -20) @ rot_matrix(20, 0, 0) @ rot_matrix(0, -5, 0), 1.12)  # her head
FACE = _n(A(0.86, -0.10, 0.52))  # where he is made to look
_X = _n(np.cross(-FACE, (0, 0, 1.0)))
W = Local((-7.1, -4.7, 13.4), np.stack([_X, -FACE, np.cross(_X, -FACE)], 1), 0.98)  # his head
STONE = 8.3  # he is stone below this height


class Snake(Prim):
    """Tapering tube through pts with diamond scales. amp: depth of the scales; near: reach of the exact distance."""
    near = 1.3

    def __init__(self, pts, rs, n=8, amp=0.07, pitch=0.62):
        self.C = curve(pts, n * len(pts))
        self.r = np.interp(np.linspace(0, 1, len(self.C)), np.linspace(0, 1, len(rs)), rs)
        T = np.gradient(self.C, axis=0)
        self.T = T / np.linalg.norm(T, axis=1)[:, None]
        u, U = A(0.31, 0.2, 0.9), []
        for t in self.T:
            u = _n(u - (u @ t) * t)
            U.append(u)
        self.U = A(U)
        self.V = np.cross(self.T, self.U)
        self.s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(self.C, axis=0), axis=1))]
        self.amp, self.pitch = config.fdm_pick(amp, 0.0), pitch

    def bbox(self):
        m = self.r.max() + 0.1
        return self.C.min(0) - m, self.C.max(0) + m

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X, Y, Z], -1).reshape(-1, 3)
        out = np.full(len(P), 1e3, np.float32)
        best = np.full(len(P), 1e9)
        q = np.zeros(len(P))
        for i in range(len(self.C) - 1):
            a, b = self.C[i], self.C[i + 1] - self.C[i]
            m = self.r[i] + self.near + np.linalg.norm(b) / 2
            w = np.nonzero(np.abs(P - (a + b / 2)).max(1) < m)[0]
            if len(w) == 0:
                continue
            t = np.clip((P[w] - a) @ b / (b @ b + 1e-12), 0, 1)
            d = np.linalg.norm(P[w] - a - t[:, None] * b, axis=1) - (self.r[i] + (self.r[i + 1] - self.r[i]) * t)
            k = d < best[w]
            best[w[k]], q[w[k]] = d[k], i + t[k]
        w = np.nonzero(best < 1e8)[0]
        if len(w):
            i = np.minimum(q[w].astype(int), len(self.C) - 2)
            t = (q[w] - i)[:, None]
            c = self.C[i] * (1 - t) + self.C[i + 1] * t
            e = P[w] - c
            a = np.arctan2((e * (self.V[i] * (1 - t) + self.V[i + 1] * t)).sum(1), (e * (self.U[i] * (1 - t) + self.U[i + 1] * t)).sum(1))
            s = self.s[i] + t[:, 0] * (self.s[i + 1] - self.s[i])
            n = max(4, round(2 * math.pi * self.r.max() / self.pitch))
            g = np.minimum(np.abs(np.sin(0.5 * n * a + math.pi * s / self.pitch / 1.25)), np.abs(np.sin(0.5 * n * a - math.pi * s / self.pitch / 1.25)))
            out[w] = best[w] - self.amp * (np.sin(math.pi / 2 * np.minimum(g / 0.7, 1.0)) - 0.5)
        return out.reshape(X.shape)


def _snake_head(f, p, d, up, r, bite=0.0):
    """Wedge head at p looking along d; r: radius of the neck; bite: how far the jaws are open."""
    pick = config.fdm_pick
    d = _n(d)
    sd = _n(np.cross(d, up))
    M = np.stack([sd, d, np.cross(sd, d)], 1)
    L = Local(p, M, r / 0.5)
    if bite:
        for sg, ry, rz in ((1, 0.95, 0.46), (-1, 0.85, 0.42)):
            J = Local(L.p((0, 0.15, 0)), M @ rot_matrix(sg * bite, 0, 0), L.s)
            f.add(J.ell((0, 0.55, sg * 0.16), (0.62, ry, rz)), k=0.1)
            f.add(J.ell((0, 1.15, sg * 0.14), (0.44, 0.5, rz * 0.9)), k=0.14)
            if sg > 0:
                T = J
                for s in (-1, 1):
                    a = J.p((s * 0.27, 1.25, 0.0))
                    f.add(_limb([a, a - J.R[:, 2] * 0.5 * L.s - d * 0.08], [0.27, 0.2], 4), k=0.08)
    else:
        T = L
        f.add(L.ell((0, 0.45, 0.0), (0.72, 0.9, pick(0.48, 0.58))), k=0.12)
        f.add(L.ell((0, 1.1, -0.02), (pick(0.46, 0.55), 0.6, pick(0.4, 0.52))), k=0.2)
        if not config.FDM:
            for s in (-1, 1):  # the line of the mouth
                f.sub(_limb([L.p((s * 0.78, 0.45, -0.1)), L.p((s * 0.5, 1.25, -0.08)), L.p((s * 0.1, 1.82, -0.06))], [0.07, 0.07, 0.06], 4), k=0.03)
    for s in (-1, 1):
        if not config.FDM:
            f.add(T.sphere((s * 0.45, 0.74, 0.32), 0.2), k=0.03)
        f.add(_limb([T.p((s * 0.46, 0.25, 0.36)), T.p((s * 0.4, 0.7, 0.44)), T.p((s * 0.22, 1.05, 0.34))], [pick(0.16, 0.24)] * 2, 4), k=pick(0.08, 0.15))  # brow


def _snake(f, pts, r, up=(0, 0, 1), bite=0.0, root=1.15, look=None, k=0.05):
    pts = [A(p) for p in pts]
    r = config.fdm_pick(r, max(r, 0.56))
    f.add(Snake(pts, [r * root, r * 1.12, r * 1.05, r * 0.92, config.fdm_pick(r * 0.76, r * 0.95)]), k=k)
    d = _n(pts[-1] - pts[-2]) if look is None else _n(look)
    _snake_head(f, pts[-1], d, up, r * 0.95, config.fdm_pick(bite, 0.0))  # FDM: jaws shut, open ones would be too thin


# ------------------------------------------------------------------ her body and dress
# trunk stations by height: centre and half widths
_CX = _pc((1.6, 3.6), (6, 3.3), (11, 2.9), (15.0, 2.6), (18.2, 1.7), (20.6, 1.05), (22.6, 0.55), (24, 0.2))
_CY = _pc((1.6, 5.0), (6, 4.6), (11, 3.9), (15.0, 3.35), (18.2, 2.6), (20.6, 1.9), (22.6, 1.45), (24, 1.1))
_RX = _pc((1.6, 4.5), (6, 3.75), (11, 3.15), (14.0, 3.0), (16.0, 2.6), (18.0, 1.95), (20.4, 2.4), (22.0, 2.7), (23.2, 1.9), (24, 1.0))
_RY = _pc((1.6, 4.0), (6, 3.2), (11, 2.6), (14.0, 2.35), (16.0, 2.0), (18.0, 1.5), (20.4, 1.75), (22.0, 1.55), (23.2, 1.1), (24, 0.85))


def _dress(X, Y, Z):
    """Skirt with deep wind-swept folds that gather at the girdle, and the finer folds of the bodice."""
    pick = config.fdm_pick
    z = np.clip(Z, 1.6, 24)
    x, y = X - _CX(z), Y - _CY(z)
    rx, ry = _RX(z), _RY(z)
    a = np.arctan2(y / ry, x / rx)
    r = np.sqrt((x / rx) ** 2 + (y / ry) ** 2)
    g = np.clip((17.6 - z) / 15.0, 0, 1)
    b = a + 0.055 * (17.6 - z) * (0.6 + 0.4 * np.sin(a)) + 0.16 * np.sin(2 * a + 0.8) + 0.07 * np.sin(0.5 * z + 3 * a)  # swept back
    big = np.sqrt(np.sin(5.5 * b) ** 2 + pick(0.03, 0.1))  # round ridges, sharp valleys
    small = np.sqrt(np.sin(11.5 * b + 0.9 * np.sin(0.45 * z)) ** 2 + 0.04)
    rel = g ** 0.7 * (pick(1.1, 0.9) * (big - 0.7) + pick(0.34, 0.12) * (small - 0.65)) * (z < 17.6)
    up = np.clip((z - 17.8) / 0.8, 0, 1) * np.clip((22.6 - z) / 1.0, 0, 1)
    rel = rel + pick(0.1, 0.05) * up * np.sin(17 * a + 0.8 * np.sin(z * 1.3))
    d = (r - 1) * np.minimum(rx, ry) - rel
    hem = 1.45 + 0.3 * np.sin(5.5 * b + 1)  # trailing on the step
    return smax(smax(d, hem - Z, 0.3), Z - 23.6, 0.5) * 0.72


def _skin(f, seed, a, b, r0, r1, p=0.62, amp=0.075):
    """Scales that come through the skin along a limb, on its outer side."""
    if config.FDM:
        return
    n = _n(b - a)
    M = axes(n)
    N = Noise3(1.5, seed)
    lo, hi = np.minimum(a, b) - max(r0, r1) - 0.3, np.maximum(a, b) + max(r0, r1) + 0.3
    w = f._window(lo, hi)
    sl = tuple(slice(i, j) for i, j in zip(*w))
    X, Y, Z = np.meshgrid(*f.axes(*w), indexing="ij")
    e = np.stack([X, Y, Z], -1) - a
    s = e @ n
    L = np.linalg.norm(b - a)
    u, v = e @ M[:, 0], e @ M[:, 1]
    q = np.sqrt(u * u + v * v)
    ang = np.arctan2(v, u)
    rad = r0 + (r1 - r0) * np.clip(s / L, 0, 1)
    k = max(6, round(2 * math.pi * (r0 + r1) / 2 / p))
    g = np.minimum(np.abs(np.sin(0.5 * k * ang + math.pi * s / p / 1.2)), np.abs(np.sin(0.5 * k * ang - math.pi * s / p / 1.2)))
    on_ = np.clip((N(X, Y, Z) + 0.15) / 0.25, 0, 1) * (np.abs(f.d[sl]) < 0.5) * (q < rad + 0.35) * np.clip(np.minimum(s, L - s) / 0.5, 0, 1)
    f.d[sl] -= (amp * on_ * (np.minimum(g / 0.6, 1) - 0.4)).astype(np.float32)


SH_R, EL_R, WR_R = A(-1.95, 0.75, 22.35), A(-4.0, 1.6, 17.7), A(-3.55, -2.75, 14.75)
SH_L, EL_L, WR_L = A(3.15, 1.95, 22.5), A(7.0, 4.3, 19.9), A(9.0, 0.55, 17.0)
HIP, KNEE, ANK = A(4.0, 2.4, 14.2), A(5.5, -1.5, 9.4), A(5.1, 0.35, STEP + 1.5)


def _body(f, seed):
    pick = config.fdm_pick
    f.add(Func(_dress, (-4.5, -2.5, 1.0), (10.5, 11.5, 24.0)))
    # left leg, out through the slit
    f.add(_limb([HIP, HIP * 0.5 + KNEE * 0.5 + A(0.15, -0.3, 0.2), KNEE], [2.0, 1.75, 1.15], 8), k=0.35)
    f.add(Ellipsoid(KNEE + A(0, -0.35, 0.05), (0.8, 0.75, 0.95)), k=0.25)
    f.add(_limb([KNEE, KNEE * 0.62 + ANK * 0.38 + A(0.05, 0.35, 0), KNEE * 0.25 + ANK * 0.75, ANK], [1.08, 1.2, 0.8, 0.66], 7), k=0.25)
    f.add(_limb([KNEE + A(0, -0.6, -1.0), ANK + A(0, -0.4, 1.0)], [0.42, 0.34], 3), k=0.25)
    f.add(_limb([A(4.4, 3.6, 15.0), A(5.8, 4.2, 9.0), A(6.9, 5.2, 1.9)], [1.3, 1.5, 1.6], 6), k=0.6)  # cloth behind the leg
    # the cloth edges of the slit, falling either side of the thigh
    for p, dx, dy in (([(3.0, 0.9, 16.4), (3.0, -0.6, 13.6), (3.1, -0.8, 10.4), (2.5, 0.0, 6.4), (1.9, 0.6, 2.1)], -0.3, 0.8),
                      ([(5.0, 2.0, 16.4), (6.2, 1.4, 13.6), (7.2, 1.9, 10.2), (7.9, 2.8, 6.2), (8.4, 3.7, 2.1)], -0.55, 0.85)):
        for j in range(4):  # the turned edge, and folds behind it that join the skirt
            q = [A(v) + A(dx, dy, 0) * j * (0.45 + 0.75 * i / 4) + A(0, 0, 0.25 * j * (i == 4)) for i, v in enumerate(p)]
            w = pick(0.46, 0.6) if j == 0 else 0.55
            f.add(_limb(q, [w * 0.9, w, w * 1.15, w * 1.35, w * 1.2], 6), k=pick(0.25, 0.4) if j == 0 else 0.8)
    # foot in a sandal
    fw, sd = _n(A(0.12, -1, 0)), _n(A(1, 0.12, 0))
    M = np.stack([sd, fw, A(0, 0, 1.0)], 1)
    z = STEP + 0.35
    f.add(Box(A(5.2, -0.95, z), (0.95, 2.35, 0.32), 0.3, M), k=0.05)  # sole
    F = Local(A(5.12, 0.15, z + 0.2), M)
    f.add(F.ell((0, 0.0, 0.5), (0.72, 0.9, 0.7)), k=0.3)
    f.add(F.ell((0, 1.2, 0.42), (0.75, 1.5, 0.58), rot_matrix(-9, 0, 0)), k=0.35)
    for i, x in enumerate((-0.58, -0.18, 0.2, 0.55)):
        f.add(F.cone((x, 2.1, 0.28), (x * 1.08, 2.85 - 0.16 * i, 0.2), 0.27 if i else 0.33), k=0.06)
    for y, r in ((0.5, 0.92), (1.5, 0.85)):
        f.add(_limb([F.p((-r, y, 0.1)), F.p((-0.45, y - 0.15, 1.05 - 0.22 * y)), F.p((0.45, y - 0.15, 1.05 - 0.22 * y)), F.p((r, y, 0.1))], [pick(0.2, 0.3)] * 2, 5), k=0.05)
    for i, t in enumerate((0.12, 0.34, 0.58)):  # lacing up the shin
        c = ANK + (KNEE - ANK) * t
        f.add(Torus(c + A(0, 0.1 * i, 0), _n(KNEE - ANK + A(1.6, 0, 0) * (-1) ** i), (0.68, 0.88, 1.13)[i], pick(0.19, 0.3)), k=0.05)
    # bust, shoulders, neck
    for s, c in ((-1, A(-0.35, -0.1, 20.5)), (1, A(2.0, 0.5, 20.7))):
        f.add(Ellipsoid(c, (1.12, 1.05, 1.1)), k=0.35)
    f.add(_limb([SH_R, A(0.55, 1.35, 23.0), SH_L], [0.95, 0.95, 0.95], 6), k=0.6)
    f.add(_limb([A(0.55, 1.4, 22.7), A(0.0, 0.75, 24.2), G.p((0, 0.5, -0.8))], [1.15, 0.88, 0.92], 6), k=0.45)
    for s, q in ((-1, A(-0.2, 0.3, 22.4)), (1, A(0.75, 0.45, 22.5))):  # neck tendons, collar bones
        f.add(_limb([q, G.p((s * 1.2, 0.3, -0.9))], [0.33, 0.33], 3), k=0.25)
    f.add(_limb([A(-0.1, 0.15, 22.5), A(-1.7, 0.1, 22.85)], [0.33, 0.33], 3), k=0.25)
    f.add(_limb([A(0.8, 0.35, 22.6), A(2.9, 1.2, 23.0)], [0.33, 0.33], 3), k=0.25)


def _arms(f, seed):
    pick = config.fdm_pick
    for sh, el, wr in ((SH_R, EL_R, WR_R), (SH_L, EL_L, WR_L)):
        f.add(Sphere(sh, 1.12), k=0.4)
        f.add(_limb([sh, sh * 0.55 + el * 0.45, el], [1.05, 0.93, 0.7], 7), k=0.3)
        f.add(Sphere(el, 0.74), k=0.15)
        f.add(_limb([el, el * 0.68 + wr * 0.32, wr], [0.74, 0.86, 0.52], 7), k=0.15)
        _skin(f, seed + int(sh[0] > 0), sh, el, 1.0, 0.75)
        _skin(f, seed + 4, el, wr, 0.85, 0.55)
        d = _n(wr - el)
        for t in (0.82, 0.93):  # bangles
            f.add(Torus(el + (wr - el) * t, d, 0.62, pick(0.2, 0.32)), k=0.04)
    # asp round the left upper arm
    M = axes(EL_L - SH_L)
    pts = [SH_L + (EL_L - SH_L) * (0.3 + 0.5 * t) + (M[:, 0] * math.cos(9.5 * t) + M[:, 1] * math.sin(9.5 * t)) * (1.18 - 0.2 * t) for t in np.linspace(1, 0, 10)]
    if not config.FDM:
        f.add(Snake(pts, [0.24, 0.34, 0.36, 0.33], amp=0.05, pitch=0.5), k=0.05)
        _snake_head(f, pts[-1], pts[-1] - pts[-2], pts[-1] - SH_L, 0.33)


def _cords(f):
    pick = config.fdm_pick
    r = pick(0.24, 0.34)
    ax = lambda z: A(_CX(z), _CY(z), z)  # noqa: E731
    for s in (-1, 1):  # crossed between the breasts
        pts = [on(f, ax(z), A(s * x, y, 0), 0.02) for z, x, y in ((22.6, 0.7, -0.5), (21.6, 0.36, -1), (20.3, 0.0, -1), (19.0, -0.5, -0.9), (18.1, -1, -0.3))]
        f.add(_limb(pts, [r, r], 5), k=0.05)
    f.add(Torus(on(f, ax(20.4), A(-0.12, -1, 0), 0.0), _n(A(-0.12, -1, 0.1)), 0.5, pick(0.24, 0.32)), k=0.05)
    f.add(Sphere(on(f, ax(20.4), A(-0.12, -1, 0), 0.0), 0.4), k=0.05)
    # neckline, pinned on the shoulders
    pts = [on(f, ax(z), A(math.sin(a), -math.cos(a), 0), 0.0) for a, z in ((-1.5, 23.1), (-0.8, 22.35), (-0.1, 21.85), (0.7, 22.4), (1.45, 23.1))]
    f.add(_limb(pts, [pick(0.27, 0.4), pick(0.31, 0.42), pick(0.27, 0.4)], 6), k=pick(0.1, 0.3))
    for p in (pts[0], pts[-1]):
        f.add(Sphere(p + A(0, 0, 0.3), 0.5), k=0.08)
    # overfold of the dress above the girdle, then the girdle: a snake
    q = [on(f, ax(18.55), A(math.cos(t), math.sin(t), 0), 0.05) + A(0, 0, 0.12 * math.sin(6 * t)) for t in np.linspace(0, 2 * math.pi, 30)]
    f.add(_limb(q, [0.42] * 2, 2), k=0.2)
    q = [on(f, ax(17.6), A(math.cos(t), math.sin(t), 0), 0.12) for t in np.linspace(-1.75, 2 * math.pi - 1.5, 18)]
    tail = q[-1]
    q += [tail + A(0.3, -0.55, -0.7), tail + A(-0.1, -0.75, -1.7), tail + A(0.45, -0.6, -2.7)]
    f.add(Snake(q[::-1], [pick(0.31, 0.52), pick(0.43, 0.54), pick(0.46, 0.54), pick(0.46, 0.54), pick(0.42, 0.54)], n=5), k=0.08)
    _snake_head(f, q[0] + A(0, -0.25, 0.1), A(-0.8, -0.35, -0.35), A(0, -1, 0.2), 0.42)


def _claws(f, pts, r=0.36, nail=True):
    """Finger through pts ending in a claw."""
    pick = config.fdm_pick
    r = pick(r, 0.46)
    pts = [A(p) for p in pts]
    f.add(_limb(pts, [r * 1.08, r * 0.95, r * 1.02, r * 0.92], 5), k=pick(0.08, 0.2))
    d = _n(pts[-1] - pts[-2])
    if nail and not config.FDM:
        f.add(_limb([pts[-1], pts[-1] + d * 0.5, pts[-1] + d * 0.8], [r * 0.8, r * 0.7, 0.24], 4), k=0.05)


def _hands(f):
    """Right hand under the hoplite's jaw, left round the grip of the bow."""
    H = W
    palm = H.p((-0.15, -2.35, -2.75))
    f.add(_limb([WR_R, palm * 0.6 + WR_R * 0.4, palm], [0.54, 0.7, 0.72], 5), k=0.2)
    f.add(H.ell((-0.1, -1.95, -2.75), (1.05, 1.0, 0.55), rot_matrix(20, 0, 0)), k=0.25)
    _claws(f, [H.p(q) for q in ((-0.8, -2.2, -2.6), (-1.65, -1.95, -2.0), (-1.95, -1.65, -0.95), (-1.75, -1.5, -0.25))], 0.42)  # thumb on the near cheek
    for y, z in ((-2.0, 0.0), (-1.35, 0.15), (-0.7, 0.0), (-0.1, -0.35)):
        _claws(f, [H.p(q) for q in ((0.7, y - 0.1, -2.6), (1.5, y, -2.0), (1.75, y, -1.2 + z), (1.5, y, -0.7 + z))], 0.42, nail=False)


BOW = A(9.45, -0.45, 16.3)
BACK = _n(A(0.62, 0.78, 0))  # from the grip toward the string


def _bow(f):
    pick = config.fdm_pick
    c = BOW
    off = lambda z: 2.6 * (abs(z) / 13.5) ** 1.4 * (1 + 0.45 * math.sin(abs(z) * 0.42))  # noqa: E731
    at = lambda z: c + BACK * off(z) + A(0, 0, z)  # noqa: E731
    zs = np.r_[np.linspace(-14.0, -2, 7), 0, np.linspace(2, 11.2, 6)]
    pts = [at(z) for z in zs]
    f.add(_limb(pts, [pick(0.36, 0.55), 0.46, 0.56, 0.6, 0.5, 0.6, 0.56, 0.46, pick(0.36, 0.55)], 5), k=0.05)
    for z in np.linspace(-1.5, 1.9, 7):  # wrapped grip
        f.add(Torus(at(z), A(0, 0.25, 1), 0.42, 0.24), k=0.04)
    for z in (-10, -6.2, 5.4, 8.6):  # sinew bindings
        for o in (-0.24, 0.24):
            f.add(Torus(at(z + o), at(z + 0.1) - at(z - 0.1), 0.45, pick(0.2, 0.3)), k=0.05)
    top = pts[-1]
    f.add(_limb([top, top + BACK * 0.5 + A(0, 0, 0.8), top + BACK * 0.25 + A(0, 0, 1.7), top - BACK * 0.6 + A(0, 0, 2.0)], [pick(0.4, 0.55), pick(0.44, 0.56), pick(0.44, 0.56), pick(0.46, 0.56)], 5), k=0.1)
    _snake_head(f, top - BACK * 0.55 + A(0, 0, 2.0), -BACK - A(0, 0, 0.12), A(0, 0, 1), 0.44)
    # string, tight behind the grip
    f.add(rod([top + BACK * 0.65 + A(0, 0, 0.8), pts[0] + BACK * 0.3 + A(0, 0, 1.0)], [0.31, 0.31], 2), k=0.05)
    # fist
    f.add(_limb([WR_L, c + A(-0.25, 0.75, 0.05)], [0.54, 0.72], 4), k=0.2)
    f.add(Ellipsoid(c + A(-0.1, 0.15, 0.05), (0.8, 0.9, 1.1)), k=0.2)
    for i in range(4):
        z = 0.95 - 0.6 * i
        _claws(f, [c + A(-0.75, 0.35, z), c + A(-0.65, -0.6, z), c + A(0.3, -0.8, z - 0.03), c + A(0.62, -0.2, z - 0.05)], 0.42, nail=False)
    _claws(f, [c + A(-0.5, 0.8, 0.9), c + A(0.3, 0.7, 1.2), c + A(0.6, 0.0, 1.1)], 0.42, nail=False)


# ------------------------------------------------------------------ her head
def _face(f):
    pick = config.fdm_pick
    lm = lambda q, r, n=5, k=0.08: f.add(_limb([G.p(x) for x in q], [x * G.s for x in r], n), k=k)  # noqa: E731
    f.add(G.ell((0, 0.45, 0.75), (1.9, 2.15, 2.0)), k=0.3)
    f.add(G.ell((0, -0.55, -0.35), (1.55, 1.45, 2.0)), k=0.35)
    lm([(-1.25, -0.1, -1.1), (-0.65, -1.15, -2.0), (0, -1.5, -2.25), (0.65, -1.15, -2.0), (1.25, -0.1, -1.1)], [0.5, 0.45, 0.5, 0.45, 0.5], 5, 0.35)
    for s in (-1, 1):
        f.add(G.ell((s * 1.02, -1.35, -0.35), (0.55, 0.5, 0.4), rot_matrix(0, s * 25, 0)), k=0.25)  # cheekbone
        f.sub(G.ell((s * 1.2, -1.45, -1.15), (0.32, 0.45, 0.6)), k=0.35)  # hollow under it
        f.sub(G.ell((s * 0.76, -2.05, 0.32), (0.62, 0.5, 0.42), rot_matrix(0, s * -10, 0)), k=0.18)
        f.add(G.sphere((s * 0.76, -1.52, 0.3), 0.52), k=0.03)
        f.sub(G.ell((s * 0.7, -2.08, 0.27), (pick(0.13, 0.17), 0.22, 0.2)), k=0.03) if not config.FDM else None  # pupil
        lm([(s * 0.2, -1.92, 0.36), (s * 0.7, -2.12, 0.62), (s * 1.35, -1.55, 0.62)], [pick(0.17, 0.22), pick(0.2, 0.25), 0.15], 5, pick(0.12, 0.3))  # upper lid
        if not config.FDM:
            lm([(s * 0.25, -1.85, 0.06), (s * 0.75, -1.96, -0.08), (s * 1.3, -1.5, 0.24)], [0.14, 0.16, 0.14], 5, 0.12)
        lm([(s * 0.14, -2.12, 0.72), (s * 0.75, -2.0, 1.06), (s * 1.35, -1.38, 1.14)], [0.24, 0.25, 0.16], 5, pick(0.26, 0.4))  # angry brow
    # nose
    lm([(0, -1.8, 0.95), (0, -2.1, 0.45), (0, -2.4, -0.15), (0, -2.5, -0.42)], [0.27, pick(0.25, 0.32), pick(0.28, 0.38), pick(0.3, 0.42)], 5, pick(0.18, 0.35))
    for s in (-1, 1) if not config.FDM else ():
        f.add(G.sphere((s * 0.25, -2.15, -0.45), 0.22), k=0.14)
    # open mouth with fangs
    f.sub(G.ell((0, -2.0, -1.32), (0.68, pick(0.75, 0.5), pick(0.36, 0.3))), k=pick(0.07, 0.2))
    up = [(-0.78, -1.62, -1.3), (-0.36, -2.0, -0.98), (0, -2.08, -1.04), (0.36, -2.0, -0.98), (0.78, -1.62, -1.3)]
    lo = [(-0.78, -1.62, -1.3), (-0.4, -1.95, -1.66), (0, -2.02, -1.72), (0.4, -1.95, -1.66), (0.78, -1.62, -1.3)]
    lm(up, [0.12, 0.17, 0.18, 0.17, 0.12], 5, pick(0.14, 0.4))
    lm(lo, [0.15, 0.22, 0.25, 0.22, 0.15], 5, pick(0.12, 0.4))
    for s in (-1, 1) if not config.FDM else ():
        lm([(s * 0.34, -1.88, -1.0), (s * 0.33, -1.88, -1.42)], [0.22, 0.16], 3, 0.06)
    if not config.FDM:  # scales over the forehead and cheeks
        for x, z in ((0, 1.3), (-0.42, 1.55), (0.42, 1.55), (0, 1.8), (-0.85, 1.75), (0.85, 1.75), (1.45, -0.1), (-1.45, -0.1), (1.5, 0.35), (-1.5, 0.35), (1.55, -0.6), (-1.55, -0.6)):
            p = f.surface_point(G.p((x * 0.5, 0, z * 0.6)), G.R @ _n(A(x * 0.5, -1.6 if abs(x) < 1 else -0.7, z * 0.4)), 4)
            if p is not None:
                f.add(Sphere(p - G.R @ A(0, -0.12, 0), 0.26), k=0.03)


def _hair(f):
    """Scalp of scales, long snakes down the back and over the shoulders, a rearing crown, and the strikers."""
    g = lambda *q: G.p(q)  # noqa: E731
    cap = G.ell((0, 0.75, 1.15), (2.0, 2.1, 1.95))
    f.add(cap, k=0.15)
    H = [  # points in the frame of the head, radius, bite, up
        # strikers: at the hoplite, and past her cheek
        ([(-1.3, -0.4, 1.9), (-2.6, -1.0, 2.7), (-3.7, -1.9, 1.8), (-3.6, -3.1, 0.5), (-3.9, -4.3, -0.3)], 0.6, 26),
        ([(-1.7, 0.3, 0.8), (-3.1, 0.2, 0.7), (-4.0, -0.6, -0.8), (-3.5, -1.7, -2.0), (-3.7, -2.8, -2.9)], 0.56, 22),
        ([(1.3, -0.4, 1.9), (2.6, -0.8, 2.9), (4.0, -1.0, 2.4), (4.6, -1.9, 1.5), (5.6, -2.7, 1.8)], 0.58, 24),
        # crown
        ([(-0.6, -0.8, 2.4), (-1.0, -1.6, 3.5), (-0.4, -1.4, 4.8), (-0.9, -2.0, 5.8), (-1.2, -3.1, 5.9)], 0.58, 0),
        ([(0.6, -0.8, 2.4), (1.1, -1.3, 3.7), (1.9, -0.8, 4.7), (1.7, -1.4, 5.9), (2.2, -2.5, 6.2)], 0.58, 24),
        ([(-1.2, 0.2, 2.6), (-2.4, 0.0, 3.6), (-3.0, -0.4, 4.9), (-4.0, -0.7, 5.0), (-4.7, -1.4, 4.4)], 0.56, 0),
        ([(1.3, 0.3, 2.5), (2.6, 0.4, 3.3), (3.4, 0.0, 4.4), (4.4, -0.3, 4.3), (5.0, -1.1, 3.8)], 0.56, 0),
        ([(0.0, 0.6, 2.9), (0.4, 0.4, 4.4), (-0.5, 0.5, 5.4), (0.1, 0.1, 6.4), (0.3, -1.0, 6.7)], 0.62, 22),
        ([(-0.8, 1.2, 2.7), (-1.9, 1.5, 4.0), (-1.7, 1.3, 5.5), (-2.7, 1.0, 6.2), (-3.3, 0.1, 6.3)], 0.56, 0),
        ([(0.9, 1.3, 2.6), (1.9, 1.8, 3.9), (2.8, 1.5, 5.2), (3.5, 1.1, 5.9), (4.0, 0.1, 6.0)], 0.56, 0),
        ([(0.0, 1.9, 2.4), (-0.4, 3.0, 3.8), (0.5, 3.2, 5.1), (0.3, 2.9, 6.4), (0.9, 3.4, 7.3)], 0.54, 0),
        # framing the face
        ([(-1.8, -0.2, 0.9), (-2.4, -0.3, -0.4), (-2.0, -0.2, -1.9), (-2.5, -0.9, -3.0), (-2.2, -2.0, -3.4)], 0.55, 0),
        ([(1.8, -0.2, 0.9), (2.5, -0.3, -0.3), (2.0, -0.2, -1.8), (2.6, -0.8, -2.9), (2.1, -1.9, -3.4)], 0.55, 0),
        ([(1.9, 0.6, 0.8), (3.2, 0.6, 0.5), (3.9, 0.7, -0.9), (3.4, 0.4, -2.2), (4.3, -0.2, -2.9)], 0.55, 0),
        # down the back
        ([(-1.5, 1.6, 1.2), (-2.7, 2.4, 0.2), (-2.2, 2.9, -1.8), (-3.0, 3.4, -3.6), (-2.3, 4.4, -5.0), (-3.2, 5.2, -5.2)], 0.6, 0),
        ([(1.5, 1.6, 1.2), (2.8, 2.3, 0.2), (2.3, 2.9, -1.7), (3.2, 3.3, -3.4), (2.6, 4.2, -4.9), (3.5, 5.0, -5.0)], 0.6, 0),
        ([(-0.6, 2.4, 1.2), (-1.0, 3.4, -0.4), (-0.3, 3.2, -2.4), (-1.2, 3.5, -4.5), (-0.6, 4.2, -6.6), (-1.4, 5.1, -7.2)], 0.64, 0),
        ([(0.6, 2.4, 1.2), (1.1, 3.4, -0.4), (0.4, 3.4, -2.4), (1.4, 3.7, -4.4), (0.9, 4.2, -6.0), (1.7, 5.3, -6.4)], 0.64, 24),
        ([(0.0, 2.6, 1.9), (0.0, 4.1, 0.9), (0.4, 4.3, -1.0), (-0.3, 4.5, -2.6), (0.2, 5.4, -3.6), (0.0, 6.4, -3.2)], 0.58, 0),
    ]
    if config.FDM:
        H = [h for i, h in enumerate(H) if i not in (5, 9, 13)]
    for i, (q, r, bite) in enumerate(H):
        _snake(f, [g(*p) for p in q], r, up=G.R @ A(0, 0.25, 1), bite=bite, k=0.04)
    # short ones that fill the scalp
    for a, z in ((-150, 2.2), (-100, 2.3), (100, 2.3), (150, 2.2), (180, 0.2), (130, -0.1), (-130, -0.1)):
        t = math.radians(a)
        o = A(math.sin(t), -math.cos(t), 0)
        p = A(0, 0.8, 0) + o * 1.5 + A(0, 0, z)
        s = A(-o[1], o[0], 0)
        q = [p, p + o * 0.8 + s * 0.3, p + o * 1.1 + s * 1.2 - A(0, 0, 0.4), p + o * 1.0 + s * 2.0 - A(0, 0, 0.1)]
        f.add(Snake([g(*v) for v in q], [0.62, 0.62, 0.58, 0.5]), k=0.08)


# ------------------------------------------------------------------ the hoplite
def _hoplite(f, seed):
    """Built in a field of his own: what is below STONE gets cracks and a worn surface before he joins the scene."""
    pick = config.fdm_pick
    h = Field((-12.4, -12.4, -0.6), (0.6, 2.6, 18.6), config.vox(0.088))
    fw = _n(A(0.93, -0.30, 0))
    sd = A(-fw[1], fw[0], 0)  # his left
    up = _n(A(0, 0, 1) - fw * 0.22)
    f0 = _n(fw + A(0, 0, 0.22))
    T = Local(A(-7.75, -4.35, 5.0), np.stack([sd, -f0, up], 1), 0.95)  # pelvis; local -y is his front, +x his left
    lm = lambda q, r, n=6, k=0.15: h.add(_limb([T.p(x) for x in q], [x * T.s for x in r], n), k=k)  # noqa: E731
    # legs: left knee down, right knee up
    h.add(T.ell((0, 0, 0), (1.9, 1.6, 1.4)))
    kl, al = A(-3.7, -2.7, 1.15), A(-7.6, -1.7, 0.95)
    kr, ar = A(-3.5, -6.6, 6.0), A(-3.1, -6.9, 1.35)
    for s, k_, an, bk in ((1, kl, al, A(0, 0, 0.3)), (-1, kr, ar, A(-0.4, 0, 0))):
        hp = T.p((s * 1.0, 0, -0.2))
        h.add(_limb([hp, (hp + k_) / 2 + A(0, 0, 0.1), k_], [1.45, 1.3, 1.0], 6), k=0.4)
        h.add(_limb([k_, k_ * 0.6 + an * 0.4 + bk, an], [0.98, 1.05, 0.66], 6), k=0.2)
        d = _n(an - k_)
        q = k_ + (A(0.45, 0, 0.1) if s < 0 else A(0.2, 0, -0.1))
        h.add(Ellipsoid(q, (0.85, 0.85, 0.95)), k=0.1)  # kneecap of the greave
        h.add(Torus(k_ + d * 0.95, d, 1.0, pick(0.24, 0.34)), k=0.06)
        h.add(Torus(an - d * 0.25, d, 0.68, pick(0.24, 0.34)), k=0.06)
    ft = _n(A(1.0, -0.12, 0))
    h.add(_limb([ar + A(-0.35, 0, -0.75), ar + ft * 1.0 - A(0, 0, 0.85), ar + ft * 2.0 - A(0, 0, 0.95)], [0.72, 0.68, 0.52], 5), k=0.25)
    h.add(_limb([al, al + A(-1.1, 0.25, -0.1), al + A(-1.6, 0.3, -0.75)], [0.66, 0.6, 0.45], 5), k=0.2)
    # cuirass: muscled, with a waist band
    h.add(T.ell((0, 0.05, 2.0), (1.85, 1.5, 2.0)), k=0.5)
    h.add(T.ell((0, 0.05, 4.5), (2.35, 1.65, 2.1)), k=0.6)
    for s in (-1, 1):
        h.add(T.ell((s * 1.0, -1.25, 4.7), (1.05, 0.6, 0.8)), k=0.15)
        for z in (3.45, 2.6):
            h.add(T.ell((s * 0.5, -1.42, z), (0.5, 0.35, 0.42)), k=0.1)
        h.add(T.ell((s * 0.95, 1.2, 4.6), (0.95, 0.6, 1.1)), k=0.15)  # blades
        lm([(s * 1.55, 1.0, 5.8), (s * 1.5, 0.0, 6.35), (s * 1.25, -1.35, 5.65)], [0.52, 0.58, 0.5], 5, pick(0.12, 0.35))  # shoulder strap
        h.add(T.sphere((s * 1.2, -1.7, 5.5), pick(0.32, 0.42)), k=pick(0.06, 0.25))
    for t in np.linspace(0, 2 * math.pi, 14, endpoint=False):  # leather strips over the hips
        o = A(1.95 * math.cos(t), 1.65 * math.sin(t), 0)
        e = A(2.65 * math.cos(t), 2.3 * math.sin(t), 0)
        front = math.sin(t) < -0.2
        zz = -0.5 if front else -1.35
        lm([o + A(0, 0, 0.9), e + A(0, 0, zz + 0.4) - A(0, 0.3 * front, 0)], [0.46, 0.5], 3, 0.04)
        h.add(T.sphere(e + A(0, -0.3 * front, zz + 0.5), pick(0.36, 0.42)), k=0.03)
    h.add(T.ell((0, 0, 1.0), (2.05, 1.72, 0.5)), k=0.08)
    # left arm: free, hauling at her wrist
    sh, el, wr = T.p((2.5, -0.1, 5.4)), A(-6.6, 0.55, 10.4), A(-4.75, -0.75, 14.0)
    h.add(Sphere(sh, 1.05), k=0.3)
    h.add(_limb([sh, sh * 0.5 + el * 0.5, el], [1.02, 1.0, 0.78], 6), k=0.25)
    h.add(_limb([el, el * 0.65 + wr * 0.35, wr], [0.8, 0.9, 0.58], 6), k=0.15)
    ax = _n(WR_R - EL_R)
    c = EL_R + (WR_R - EL_R) * 0.62
    h.add(_limb([wr, c + _n(wr - c) * 0.75], [0.56, 0.62], 4), k=0.15)
    b = _n((wr - c) - ax * ((wr - c) @ ax))
    e = np.cross(ax, b)
    for i in range(4):
        o = c + ax * (0.8 - 0.52 * i)
        h.add(_limb([o + b * 0.95, o + e * 0.95 + b * 0.35, o + e * 0.75 - b * 0.65], [pick(0.38, 0.5), pick(0.37, 0.5), pick(0.35, 0.5)], 5), k=pick(0.08, 0.25))
    h.add(_limb([c + b * 0.95 + ax * 0.7, c - e * 0.9 + b * 0.3 + ax * 0.9, c - e * 0.7 - b * 0.5 + ax * 0.9], [pick(0.38, 0.46), pick(0.37, 0.46), pick(0.33, 0.45)], 5), k=0.07)
    # right arm: a stone stump, snapped above the elbow
    sr = T.p((-2.25, -0.1, 5.2))
    er = sr + A(1.3, -0.45, -2.0)
    h.add(Sphere(sr, 1.08), k=0.3)
    h.add(_limb([sr, er], [1.08, 1.05], 4), k=0.2)
    d = _n(er - sr)
    nz = Noise3(0.75, seed + 3)

    def snap(X, Y, Z):
        x, y, z = X - er[0], Y - er[1], Z - er[2]
        s = x * d[0] + y * d[1] + z * d[2]
        return np.maximum(0.1 - s - pick(0.36, 0.2) * nz(X, Y, Z), np.sqrt(np.maximum(x * x + y * y + z * z - s * s, 0)) - 1.35)
    h.sub(Func(snap, er - 1.6, er + 1.6), k=0.03)
    # neck
    h.add(_limb([T.p((0, 0, 6.0)), W.p((0, 0.4, -1.2))], [1.0, 0.95], 4), k=0.3)
    _petrify(h, seed)
    _hoplite_head(h)
    merge_at(f, h)


def merge_at(f, h, k=0.1):
    """Union of the smaller field h with f."""
    i0, i1 = f._window(h.lo + 2 * h.h, h.lo + (h.n - 3) * h.h)
    sl = tuple(slice(a, b) for a, b in zip(i0, i1))
    ax = [f.lo[j] + f.h * np.arange(i0[j], i1[j]) for j in range(3)]
    c = np.meshgrid(*[(ax[j] - h.lo[j]) / h.h for j in range(3)], indexing="ij")
    v = map_coordinates(np.minimum(h.d, 3.0), c, order=1).astype(np.float32)
    f.d[sl] = -smax(-f.d[sl], -v, k)


def _petrify(h, seed):
    """Cracks along Voronoi edges and spalled skin below STONE; its border is torn and stands proud."""
    pick = config.fdm_pick
    rng = np.random.default_rng(seed)
    n1, n2 = Noise3(1.8, seed + 1), Noise3(0.55, seed + 2)
    pts = rng.uniform((-13, -13, -1), (1, 3, 19), (560, 3))
    tree = cKDTree(pts)
    ix = np.nonzero(np.abs(h.d) < 0.6)
    P = [h.lo[k] + h.h * ix[k] for k in range(3)]
    arm = (P[1] < -6.4) & (P[2] > 7) & (P[0] < -5.5)  # the snapped arm is stone up to the shoulder
    edge = STONE + 0.9 * n1(*P) - P[2]
    edge = np.where(arm, np.maximum(edge, 0.35 * (10.9 - P[2]) + 0.4), edge)
    on_ = np.clip(edge / 0.12, 0, 1)
    d, _ = tree.query(np.stack(P, 1), k=2, workers=-1)
    crack = np.clip(1 - (d[:, 1] - d[:, 0]) / pick(0.34, 0.3), 0, 1)
    deep = np.clip((n1(P[1], P[2], P[0]) + 0.75) / 0.4, 0.15, 1)
    h.d[ix] += (on_ * (pick(0.34, 0.14) * crack * deep - 0.1 + pick(0.07, 0.0) * n2(*P))).astype(np.float32)


def _hoplite_head(h):
    """Corinthian helmet pushed back on the crown, his face bare: eyes wide, mouth open."""
    pick = config.fdm_pick
    lm = lambda q, r, n=5, k=0.08: h.add(_limb([W.p(x) for x in q], [x * W.s for x in r], n), k=k)  # noqa: E731
    h.add(W.ell((0, 0.25, 0.5), (1.72, 1.95, 1.8)), k=0.2)
    h.add(W.ell((0, -0.6, -0.6), (1.45, 1.3, 1.55)), k=0.3)
    for s in (-1, 1):
        h.sub(W.ell((s * 0.72, -1.9, 0.12), (0.55, pick(0.5, 0.4), 0.45)), k=pick(0.15, 0.3))
        h.add(W.sphere((s * 0.72, -1.4, 0.1), 0.48), k=pick(0.03, 0.15))
        h.sub(W.sphere((s * 0.68, -1.93, 0.14), 0.17), k=0.03) if not config.FDM else None
        lm([(s * 0.18, -1.95, 0.62), (s * 0.72, -2.0, 0.85), (s * 1.35, -1.45, 0.5)], [0.28, 0.34, 0.28], 5, pick(0.28, 0.4))
        h.add(W.ell((s * 0.95, -1.35, -0.55), (0.5, 0.45, 0.4)), k=0.2)
    lm([(0, -1.75, 0.55), (0, -2.2 + pick(0, 0.2), -0.1), (0, -2.4 + pick(0, 0.3), -0.45)], [pick(0.28, 0.4), pick(0.3, 0.45), pick(0.34, 0.5)], 5, pick(0.14, 0.3))
    h.sub(W.ell((0, -1.85, -1.3), (0.5, pick(0.6, 0.45), 0.42)), k=pick(0.08, 0.25))
    # short beard
    if config.FDM:
        h.add(W.ell((0, -1.1, -1.75), (1.25, 1.0, 1.0)), k=0.35)
    for x in np.linspace(-1.35, 1.35, 8) if not config.FDM else ():
        y = -1.75 + 0.45 * x * x
        lm([(x, y + 0.3, -1.2 - 0.45 * (abs(x) < 0.7)), (x * 0.92, y - 0.05, -2.05), (x * 0.75, y - 0.1, -2.55)], [pick(0.34, 0.45), pick(0.38, 0.48), pick(0.28, 0.42)], 4, 0.1)
    lm([(-0.95, -1.5, -1.25), (-0.4, -1.95, -0.85), (0.4, -1.95, -0.85), (0.95, -1.5, -1.25)], [0.24, 0.3, 0.3, 0.24], 5, pick(0.14, 0.3))
    # helmet: bowl, brow band, cheek pieces lifted off the face, crest
    h.add(W.ell((0, 0.65, 0.95), (2.05, 2.2, 1.9)), k=0.05)
    lm([(-1.95, 0.2, -0.3), (-1.75, -0.75, 1.0), (-0.9, -1.4, 1.65), (0, -1.6, 1.5), (0.9, -1.4, 1.65), (1.75, -0.75, 1.0), (1.95, 0.2, -0.3)], [pick(0.3, 0.42)] * 2, 5, pick(0.08, 0.2))
    for s in (-1, 1):
        lm([(s * 1.85, 0.3, 0.2), (s * 1.95, 0.55, -0.9), (s * 1.6, 0.9, -1.7)], [0.55, pick(0.58, 0.66), pick(0.46, 0.6)], 5, pick(0.12, 0.5))
    lm([(-1.6, 1.7, -0.6), (0, 2.85, -0.9), (1.6, 1.7, -0.6)], [0.4, 0.45, 0.4], 5, 0.1)  # neck guard
    C = curve([A(0, -1.5, 2.55), A(0, -0.4, 3.45), A(0, 1.2, 3.55), A(0, 2.7, 2.5), A(0, 3.5, 0.8), A(0, 3.6, -0.9)], 26)
    for i in range(25):
        o = _n(np.cross(C[i + 1] - C[i], (1, 0, 0)))
        o = o if o @ (C[i] - A(0, 0.6, 0.6)) > 0 else -o
        w = pick(0.44, 0.66)
        L = 0.75 + 0.35 * math.sin(math.pi * i / 24)
        h.add(_limb([W.p(C[i] - o * 0.75), W.p(C[i] + o * L * (1 + 0.1 * (-1) ** i))], [w, w], 2), k=pick(0.03, 0.12))
    lm([tuple(c * 0.82 + A(0, 0.12, 0.12)) for c in C[::5]], [0.4, 0.4], 5, 0.05)


def _lost_arm(f, seed):
    """The sword arm, stone, broken off and lying on the flags; the fist still grips a leaf-bladed sword."""
    pick = config.fdm_pick
    z = 1.05
    a, e, w = A(-7.2, -8.7, z + 0.05), A(-4.8, -9.7, z + 0.1), A(-2.1, -9.6, z)
    f.add(_limb([a, e], [0.98, 0.82], 4), k=0.08)
    f.add(_limb([e, e * 0.6 + w * 0.4, w], [0.84, 0.92, 0.62], 6), k=0.15)
    d = _n(a - e)
    nz = Noise3(0.75, seed + 5)
    f.sub(Func(lambda X, Y, Z: smax(-((X - a[0]) * d[0] + (Y - a[1]) * d[1]) + 0.1 - 0.45 * nz(X, Y, Z), 0.45 - Z, 0.1), a - 1.7, a + 1.7), k=0.03)
    v = _n(w - e)
    c = w + v * 0.75
    f.add(Ellipsoid(c, (0.95, 0.85, 0.8)), k=0.15)
    b = _n(A(0.94, 0.30, 0.0))
    q = np.cross(A(0, 0, 1), b)
    for i in range(4):
        o = c + b * (0.75 - 0.5 * i)
        f.add(_limb([o - q * 0.2 + A(0, 0, 0.75), o - q * 0.95 + A(0, 0, 0.45), o - q * 0.95 - A(0, 0, 0.4)], [pick(0.36, 0.46), pick(0.37, 0.46), pick(0.34, 0.45)], 4), k=0.06)
    f.add(_limb([c - b * 1.7, c + b * 1.2], [0.42, 0.42], 2), k=0.04)
    f.add(Sphere(c - b * 1.9, 0.62), k=0.05)
    f.add(Box(c + b * 1.45, (1.25, 0.36, 0.42), 0.15, np.stack([q, b, A(0, 0, 1)], 1)), k=0.05)  # guard
    L = 5.2

    def blade(X, Y, Z):
        s = (X - c[0]) * b[0] + (Y - c[1]) * b[1] - 1.6
        t = np.abs((X - c[0]) * q[0] + (Y - c[1]) * q[1])
        u = np.clip(s / L, 0, 1)
        hw = (0.72 + 0.32 * np.sin(math.pi * np.clip((u - 0.15) / 0.85, 0, 1))) * np.sqrt(np.clip(1 - np.clip((u - 0.55) / 0.45, 0, 1) ** 1.7, 0, 1))
        th = 0.42 - 0.22 * t / 0.9 + 0.12 * np.clip(1 - t / 0.16, 0, 1)
        zc = z - 0.05
        return smax(smax(t - hw, np.maximum(-s, s - L), 0.1) * 0.8, np.maximum(Z - zc - th, zc - 1.0 - Z), 0.08)
    f.add(Func(blade, c + A(-1.5, -1.5, -1.6), c + A(8.0, 4.0, 1.0)), k=0.05)


# ------------------------------------------------------------------ the temple
def _temple(f, R, seed):
    pick = config.fdm_pick
    n1, n2 = Noise3(2.2, seed + 7), Noise3(0.6, seed + 8)
    f.add(ground(R, "flagstone", seed, 0.12, pick(1.1, 0.9)))
    t = _n(A(EN[1], -EN[0], 0))

    def step(X, Y, Z):
        e = X * EN[0] + Y * EN[1] - EC
        s = X * t[0] + Y * t[1]
        z0 = 0 * Z
        chip = 0.30 * n1(X, Y, Z) + 0.10 * n2(X, Y, Z)
        joint = np.minimum(np.abs((s + 2.4) % 6.2 - 3.1), np.abs((e - 5.6)) + 9 * (e < 1))
        top = STEP + 0.10 * n1(X, Y, z0) + 0.04 * n2(X, Y, z0) - 0.28 * np.clip(1 - joint / 0.35, 0, 1) - 0.25 * np.exp(-((s - 3.5) / 2.2) ** 2 - (e / 1.6) ** 2)
        nose = np.where(Z > 1.0, 0.0, 0.3)  # moulding under the tread
        front = -(e - nose) + 0.28 * np.clip(1 - np.abs((s + 2.4) % 6.2 - 3.1) / 0.25, 0, 1) + chip * 0.8
        rim = np.sqrt(X * X + Y * Y) - (R - 0.45) + chip * 0.4
        return smax(smax(front, Z - top, pick(0.5, 0.9)), rim, 0.35) * 0.7
    f.add(Func(step, (-R, -R, -0.7), (R, R, 2.6)), k=0.05)


def _column(f, seed):
    """Stump of a fluted column, snapped, on its base mouldings."""
    pick = config.fdm_pick
    c = A(-6.3, 6.6, STEP)
    top = _n(A(0.22, -0.26, 1))
    n1, n2 = Noise3(1.7, seed + 11), Noise3(0.6, seed + 12)

    def shaft(X, Y, Z):
        x, y, z = X - c[0], Y - c[1], Z - c[2]
        a = np.arctan2(y, x)
        r = np.sqrt(x * x + y * y)
        fl = pick(0.34, 0.3) * np.clip(1.5 * np.abs(np.cos(4 * a)) - 0.75, 0, 1) ** 0.7
        lost = 0.4 * np.clip(n1(X, Y, Z) - 0.55, 0, 1) + 0.05 * n2(X, Y, Z)
        br = x * top[0] + y * top[1] + z * top[2] - 9.0 + pick(0.7, 0.5) * n1(X, Y, 0 * Z) + pick(0.14, 0.05) * n2(X, Y, 0 * Z)
        return smax(r - 2.55 + 0.035 * z + fl + lost, br * 0.7, pick(0.25, 0.4)) * 0.75
    f.add(Func(shaft, c + A(-3, -3, -0.3), c + A(3, 3, 13)), k=0.05)
    f.add(Torus(c + A(0, 0, 0.55), (0, 0, 1), 2.45, 0.6), k=0.05)
    f.add(Torus(c + A(0, 0, 1.45), (0, 0, 1), 2.35, 0.36), k=0.05)


def _shield(f):
    """His bronze shield, propped on the step: wide rim, and an owl in relief."""
    pick = config.fdm_pick
    L = Local((6.7, -5.3, 3.15), rot_matrix(50, 0, 24))
    Rr = 2.8

    def bowl(X, Y, Z):
        q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
        x, y, z = [L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2] for i in range(3)]
        r = np.sqrt(x * x + y * y)
        s = z - 0.85 * np.sqrt(np.clip(1 - (r / Rr) ** 2, 0, 1))
        dent = 0.25 * np.exp(-((x - 1.5) ** 2 + (y + 1.3) ** 2) / 0.5)
        return smax(np.maximum(s + dent, -(s + pick(1.05, 1.4))), r - Rr, 0.1) * 0.8
    f.add(Func(bowl, L.c - 4, L.c + 4), k=0.06)
    f.add(Torus(L.p((0, 0, -0.1)), L.R[:, 2], Rr - 0.1, pick(0.5, 0.64)), k=0.1)
    if not config.FDM:
        for i in range(22):
            a = 2 * math.pi * i / 22
            f.add(L.sphere(((Rr - 0.75) * math.cos(a), (Rr - 0.75) * math.sin(a), 0.45), 0.22), k=0.06)
    f.add(L.ell((0, -0.2, -0.95), (2.7, 2.7, pick(1.0, 1.3))), k=0.5)  # the block it leans on
    # owl of Athena
    f.add(L.ell((0, -0.35, 0.8), (0.95, 1.35, 0.45)), k=0.05)
    f.add(L.ell((0, 1.05, 0.8), (1.0, 0.75, 0.45)), k=0.08)
    for s in (-1, 1):
        f.add(Torus(L.p((s * 0.46, 1.1, 1.12)), L.R[:, 2], 0.36, pick(0.15, 0.22)), k=0.06) if not config.FDM else f.sub(L.sphere((s * 0.46, 1.15, 1.35), 0.24), k=0.1)
        f.add(L.cone((s * 0.75, 1.5, 0.9), (s * 0.95, 1.95, 0.75), 0.3, 0.26), k=pick(0.1, 0.25))
        f.add(_limb([L.p((s * 0.85, 0.3, 1.0)), L.p((s * 1.25, -0.6, 0.85)), L.p((s * 0.75, -1.7, 0.75))], [0.28, 0.38, 0.28], 5), k=pick(0.12, 0.3))
    f.add(L.cone((0, 0.95, 1.2), (0, 0.65, 1.2), 0.22, 0.15), k=0.03)


def _relics(f, seed):
    """An older victim's stone head, broken off at the neck, and rubble."""
    pick = config.fdm_pick
    H = Local(A(8.2, 7.0, STEP + 1.25), rot_matrix(0, 0, 60) @ rot_matrix(-62, 0, 0) @ rot_matrix(0, 25, 0), 0.92)
    f.add(H.ell((0, 0.2, 0.4), (1.7, 1.9, 1.75)), k=0.1)
    f.add(H.ell((0, -0.5, -0.7), (1.35, 1.2, 1.4)), k=0.3)
    f.add(_limb([H.p((0, -1.65, 0.4)), H.p((0, -2.1, -0.4))], [pick(0.24, 0.45), pick(0.32, 0.55)], 4), k=pick(0.1, 0.35))
    for s in (-1, 1):
        f.sub(H.ell((s * 0.65, -1.75, 0.15), (0.42, pick(0.4, 0.3), 0.28)), k=pick(0.12, 0.3))
        f.add(H.ell((s * 1.65, 0.1, 0.0), (0.25, 0.4, 0.55)), k=pick(0.08, 0.4))
    f.sub(H.ell((0, -1.65, -1.2), (0.42, pick(0.45, 0.3), 0.3)), k=pick(0.08, 0.3))
    for i in range(9):  # curls
        a = math.radians(-100 + 25 * i)
        f.add(H.sphere((1.55 * math.sin(a), -1.0 * math.cos(a) - 0.1, 1.45), pick(0.5, 0.62)), k=pick(0.08, 0.2))
    rng = np.random.default_rng(seed + 20)
    for x, y, r in ((-9.3, 2.6, 0.8), (-2.8, 8.9, 0.9), (-1.2, 10.4, 0.6), (-10.6, 4.0, 0.55), (-8.4, -9.0 + 1.6, 0.55), (1.5, -5.4, 0.7), (2.6, -4.6, 0.5), (3.4, 10.6, 0.7)):
        p = lay(f, x, y, top=3.5)
        f.add(Box(p + A(0, 0, r * 0.35), (r * pick(1, 1.15), r * pick(0.8, 1.0), r * pick(0.7, 0.9)), 0.12, rot_matrix(*rng.uniform(-30, 30, 2), rng.uniform(0, 90))), k=0.06)


def build(seed=451):
    global HEAD_TOP
    f = new_field(META["diam"], 38.0, 0.088)
    R = base_dims(META["diam"])[2]
    _body(f, seed)
    _skin(f, seed + 2, HIP, KNEE, 1.9, 1.3, 0.7)
    _cords(f)  # before the arms: it probes the surface of the trunk
    _arms(f, seed)
    _face(f)
    HEAD_TOP = float(G.p((0, 0.75, 3.1))[2])
    _hair(f)
    _temple(f, R, seed)
    _column(f, seed)
    _shield(f)
    _relics(f, seed)
    _lost_arm(f, seed)
    _hoplite(f, seed)
    _hands(f)
    _bow(f)
    return finish(f, META["diam"], tol=0.012)


def measure_height(m):
    """Crown of the head above the base top (snakes excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/medusa.py",
#  "items": [
#   {"id": "detail:medusa", "name": "Medusa", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.5, "preview": "dnd-minis/previews/detail/medusa.jpg", "hp": 127, "armor_class": 15, "challenge": 6.0, "stat_block": "Medusa (SRD 5.1)", "engraved": "HP 127",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "poison"],
#     "environment": ["arctic", "caves", "desert", "forest", "jungle", "mountain", "plane-of-earth", "urban"],
#     "features": ["fangs", "petrifying gaze", "scaly skin", "snake hair", "victim turning to stone"],
#     "gear": ["bow", "chiton", "snake girdle"],
#     "origin": ["greek", "roman"],
#     "pose": ["striding down a step, forcing a kneeling hoplite to look at her"],
#     "race": ["medusa"],
#     "role": ["spellcaster"],
#     "weapons": ["petrifying gaze", "shortbow", "snake bites"]}}
#  ]}
# ///

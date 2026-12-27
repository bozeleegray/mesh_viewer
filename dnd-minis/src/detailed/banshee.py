"""Banshee, Medium, 25 mm base: the ghost of an elf maiden, bound to the place of her grief among the beautiful things
she hoarded in life. She cannot bear a mirror, and has just found one.

Detail pass, sculpted from scratch (she was a stiff cone of a skirt under a bald head with twigs for hair):
- Pose: she swoops at the viewer in the middle of her wail. She has no legs: from the girdle her gown winds down in
  one long S to a wisp that coils on the floor. One hand tears at her own hair, the other claws forward.
- Head: a gaunt elven face, hollow eyes under brows drawn up in the middle, sunken cheeks, jaw dropped far too wide,
  long ears swept back, and the hair blown back and up off her skull in heavy, waving locks.
- Gown: bare, bony shoulders, a gathered bodice, a girdle with a jewel and a hanging end, folds that wind with the skirt,
  and torn panels and sleeves streaming behind her.
- Base: palace flagstones with her hoard: a standing mirror that the wail has cracked, its shards on the floor, a jewel
  casket spilling pearls, and an elven harp with its strings snapped. Mist curls round the wisp.
In FDM the fingers, locks, ears and cloth are thicker, the pearls larger and fewer, two shards fewer, and the harp strings are left out.

Engraved HP 58 (SRD 5.1 Banshee).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.interpolate import CubicSpline, PchipInterpolator
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Local, Prim, Sphere, rot_matrix
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.yokai_kit import axes, cloth, finish, ground, lay, new_field, rod

META = {"name": "Banshee", "diam": 25.0, "size": "M", "height": 25.0, "color": (200, 208, 218)}
TAGS = {"category": "monster", "race": "banshee", "creature_type": "undead", "role": "haunter",
        "weapons": ["wail", "corrupting touch"], "gear": ["gown", "girdle", "mirror", "jewel casket", "harp"], "armor": "none",
        "features": ["incorporeal", "streaming hair", "torn gown", "wailing", "pointed ears", "cracked mirror"],
        "pose": "swooping forward in a wail, one hand tearing her hair, the other clawing out"}
HEAD_TOP = None


def A(*v):
    return np.array(v, float)


HD = Local((0.1, -3.3, 20.3), rot_matrix(-6, 5, 6), 1.2)
CH = Local((0.0, -0.9, 15.9), rot_matrix(20, 3, -8))
SH = {-1: CH.p((-2.0, 0.0, 1.3)), 1: CH.p((2.0, 0.0, 1.3))}
EL = {-1: A(-5.5, -1.2, 18.0), 1: A(4.8, -2.6, 15.3)}
WR = {-1: A(-3.9, -2.9, 21.3), 1: A(5.0, -6.1, 16.8)}
# the gown below the girdle: x, y, z, radius, depth of the folds
GOWN = ((0.0, 0.1, 13.6, 1.5, 0.08), (0.15, 1.0, 12.0, 1.95, 0.16), (0.6, 2.4, 9.9, 2.5, 0.36), (1.0, 3.4, 7.3, 2.6, 0.5), (0.7, 3.2, 4.8, 2.35, 0.52),
        (-0.4, 1.7, 2.9, 1.95, 0.42), (-2.1, -0.4, 1.7, 1.45, 0.3), (-4.4, -1.1, 1.1, 1.05, 0.2), (-6.2, 0.3, 0.8, 0.8, 0.1), (-5.9, 2.1, 0.6, 0.6, 0.05), (-4.6, 2.4, 0.5, 0.45, 0.0))


class Swathe(Prim):
    """Cloth wound along a curved spine, rows (x, y, z, radius, fold depth): n folds that turn round it by `twist` radians per mm."""

    def __init__(self, rows, n=9, twist=0.16, seed=0.0):
        P = A(*rows)
        s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P[:, :3], axis=0), axis=1))])
        self.t = np.linspace(0, s[-1], 400)
        c = CubicSpline(s, P[:, :3])
        self.C, self.T = c(self.t), c(self.t, 1)
        self.T /= np.linalg.norm(self.T, axis=1)[:, None]
        U = [_n(np.cross(self.T[0], (1.0, 0, 0)))]
        for T in self.T[1:]:  # carried along without spin
            U.append(_n(U[-1] - T * (U[-1] @ T)))
        self.U = A(*U)
        self.V = np.cross(self.T, self.U)
        self.r, self.a = PchipInterpolator(s, P[:, 3])(self.t), PchipInterpolator(s, P[:, 4])(self.t)
        self.n, self.tw, self.seed = n, twist, seed
        self.tree = cKDTree(self.C)

    def bbox(self):
        m = (self.r + self.a)[:, None]
        return (self.C - m).min(0), (self.C + m).max(0)

    def ridge(self, a, t):
        q = a + self.tw * t + 0.22 * np.sin(2 * a + self.seed) + 0.1 * np.sin(0.8 * t + 3 * a)
        w = lambda k, p: 1.15 - 2 * np.sqrt(np.sin(0.5 * (k * q + p)) ** 2 + config.fdm_pick(0.27, 0.3))  # noqa: E731
        return 0.75 * w(self.n, self.seed) + config.fdm_pick(0.14, 0.1) * w(2 * self.n - 1, 1.3 + 0.12 * t)

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        _, i = self.tree.query(P, workers=-1)
        q = P - self.C[i]
        e = (q * self.T[i]).sum(1)  # between the samples, so that the folds have no steps
        t = np.clip(self.t[i] + e, 0, self.t[-1])
        q = q - self.T[i] * (t - self.t[i])[:, None]
        a = np.arctan2((q * self.V[i]).sum(1), (q * self.U[i]).sum(1))
        d = np.linalg.norm(q, axis=1) - np.interp(t, self.t, self.r) - np.interp(t, self.t, self.a) * self.ridge(a, t)
        return (d * 0.72).reshape(X.shape)

    def at(self, t, deg, lift=0.0):
        """Point on the unfolded surface, t in 0..1 along the spine; deg 0 is one side, turning round the spine."""
        i = int(t * 399)
        a = math.radians(deg)
        return self.C[i] + (self.U[i] * math.cos(a) + self.V[i] * math.sin(a)) * (self.r[i] + lift)


# ------------------------------------------------------------------ body and gown
def _torso(f):
    pick = config.fdm_pick
    E = CH.ell
    f.apply_ops([("add", _limb([A(0, 0.35, 13.3), CH.p((0, 0.1, -1.0)), CH.p((0, 0, 0.6))], [1.35, 1.45, 1.6]), 0.0),
                 ("add", E((0, 0.05, 0.2), (1.9, 1.25, 1.7)), 0.5), ("add", E((0, 0.25, 1.2), (2.1, 0.95, 0.75)), 0.4),
                 ("add", E((-0.8, -1.0, 0.05), (0.85, 0.7, 0.85)), 0.35), ("add", E((0.8, -1.0, 0.05), (0.85, 0.7, 0.85)), 0.35)])
    nk = HD.p((0, 0.55, -0.9))
    ops = [("add", _limb([CH.p((0, 0.1, 1.2)), CH.p((0, -0.05, 2.4)), nk], [0.95, 0.72, 0.8]), 0.35)]
    for s in (-1, 1):
        ops += [("add", _limb([CH.p((s * 0.18, -0.95, 1.35)), HD.p((s * 0.75, 0.15, -0.75))], [0.17, 0.2], 3), 0.12),  # cords of the neck
                ("add", _limb([CH.p((s * 0.25, -0.98, 1.38)), CH.p((s * 1.1, -0.85, 1.62)), CH.p((s * 1.95, -0.2, 1.65))], [0.2, 0.2, 0.24]), 0.12),  # collar bones
                ("add", _limb([CH.p((s * 0.5, 1.05, 1.3)), CH.p((s * 1.25, 1.05, 0.5))], [0.25, 0.3], 3), 0.25)]  # shoulder blades
    f.apply_ops(ops)
    for i in range(6):  # spine over the low back of the gown
        p = f.surface_point(CH.p((0, 0, 1.9 - 0.5 * i)), CH.R @ A(0, 1, 0), 4)
        if p is not None:
            f.add(Sphere(p - CH.R @ A(0, 0.1, 0), 0.24), k=0.12)
    # bodice: gathers running from the girdle over the breast to the neckline
    for j in range(-13, 14):
        a = j * math.pi / 13.5
        pts = []
        for z, w in ((-2.5, 0.7), (-1.5, 0.75), (-0.5, 1.0), (0.45 if math.cos(a) > 0 else 0.1, 1.05)):
            d = CH.R @ _n(A(math.sin(a) * 1.15 * w, -math.cos(a), 0))
            p = f.surface_point(CH.p((0, 0.2, z)), d, 4)
            if p is not None:
                pts.append(p)
        f.add(_limb(pts, [pick(0.17, 0.24)] * 2, 5), k=0.12)
    rim = [f.surface_point(CH.p((0, 0.1, 0.5 + 0.35 * abs(math.sin(a)) - 0.45 * (math.cos(a) < 0) * -math.cos(a))), CH.R @ A(math.sin(a), -math.cos(a), 0), 4) for a in np.linspace(0, 2 * math.pi, 25)]
    f.add(_limb([p for p in rim if p is not None], [pick(0.27, 0.36)] * 2, 3), k=0.06)


def _girdle(f, gown):
    pick = config.fdm_pick
    for z, dz in ((13.55, 0.0), (12.95, 0.12)):
        c = A(0, 0.35 + (13.5 - z) * 0.6, z)
        pts = [f.surface_point(c + A(0, 0, 0), _n(A(math.sin(a), -math.cos(a), -0.25 * math.cos(a) * -1)), 4) for a in np.linspace(0, 2 * math.pi, 25)]
        f.add(_limb([p for p in pts if p is not None], [pick(0.3, 0.4)] * 2, 3), k=0.05)
    j = f.surface_point(A(0, 0.4, 13.2), A(0, -1, 0.15), 4)
    f.add(Ellipsoid(j, (0.62, 0.42, 0.75)), k=0.05)
    f.add(Torus(j + A(0, -0.22, 0), A(0, -1, 0.15), 0.58, pick(0.17, 0.27)), k=0.04)
    e = [j + A(0, 0, -0.5)]  # the hanging end, lying on the skirt
    for t, dx in ((0.10, 0.12), (0.18, 0.35), (0.27, 0.3), (0.36, -0.1)):
        c = gown.C[int(t * 399)]
        d = _n(A(dx, -1, 0.1))
        e.append(f.surface_point(c, d, 5) + d * 0.12)
    f.add(rod(e, [0.36, 0.36, 0.36, 0.4, 0.44], 14), k=0.08)
    f.add(Ellipsoid(e[-1], (0.55, 0.55, 0.75)), k=0.08)


def _hand(f, w, d, pn, thumb, fan, curl, L=1.25):
    """Long, bony hand from the wrist w along d, palm toward pn: knuckles, two-jointed fingers and pointed nails."""
    q = config.r_feature
    d = _n(d)
    pn = _n(A(*pn) - (A(*pn) @ d) * d)
    sd = np.cross(pn, d)
    sd = sd if sd @ A(*thumb) > 0 else -sd
    M = np.stack([sd, np.cross(d, sd), d], 1)
    f.add(_limb([w - d * 0.4, w + d * 0.5], [0.46, 0.5], 2), k=0.15)
    f.add(Ellipsoid(w + d * 0.85, (0.85, 0.42, 1.0), M), k=0.2)
    for i, (l, c) in enumerate(zip((0.95, 1.08, 1.0, 0.8), curl)):
        g = math.radians(fan * (1.5 - i))
        o = d * math.cos(g) + sd * math.sin(g)
        p = [w + d * 0.8 + sd * 0.35 * (1.5 - i), w + d * (1.6 - 0.08 * abs(i - 1)) + sd * 0.48 * (1.5 - i) - pn * 0.12]
        for k, s in enumerate((0.95, 0.75, 0.75)):
            a = math.radians(c * (k + 0.4))
            p.append(p[-1] + L * l * s * (o * math.cos(a) + pn * math.sin(a)))
        f.add(_limb(p, [q(0.3), q(0.33), q(0.31), q(0.31), q(config.fdm_pick(0.24, 0.4))], 9), k=0.05)
        for z, r in ((p[1], 0.4), (p[2], 0.36), (p[3], 0.34)):
            f.add(Sphere(z, max(r, q(0.3) + 0.03)), k=0.06)
    p = [w + d * 0.3 + sd * 0.4, w + d * 0.9 + sd * 1.0 + pn * 0.2, w + d * 1.75 + sd * 1.55 + pn * 0.5, w + d * 2.6 + sd * 1.65 + pn * 0.85]
    f.add(_limb(p, [0.4, 0.4, q(0.33), q(0.27)], 7), k=0.1)


def _arm(f, s):
    sh, el, wr = SH[s], EL[s], WR[s]
    u, v = _n(el - sh), _n(wr - el)
    f.apply_ops([("add", Ellipsoid(sh, (0.88, 0.88, 0.88)), 0.4), ("add", _limb([sh, (sh + el) / 2, el], [0.8, 0.72, 0.56], 6), 0.35),
                 ("add", Sphere(el, 0.66), 0.15), ("add", _limb([el, el * 0.68 + wr * 0.32, wr], [0.6, 0.7, 0.45], 6), 0.15)])
    M = axes(v)
    for o in (-0.36, 0.36):  # the two bones of the forearm
        f.add(_limb([el * 0.7 + wr * 0.3 + M[:, 0] * o, wr + M[:, 0] * o * 0.7], [0.28, 0.24], 3), k=0.1)
    # torn cuff above the elbow, and the sleeve streaming from it
    c = sh * 0.35 + el * 0.65
    f.add(Torus(c, u, 0.72, config.fdm_pick(0.3, 0.42)), k=0.08)
    f.add(Torus(c - u * 0.55, u, 0.72, config.fdm_pick(0.24, 0.36)), k=0.12)


def _sleeves(f):
    f.add(cloth([(-3.1, -0.7, 17.4), (-4.3, -0.6, 17.6), (-5.2, -0.7, 17.7)], [(-3.6, 5.6, 14.2), (-6.0, 5.6, 13.6), (-8.0, 4.6, 14.6)], 0.5, 1.6, rag=0.6, seed=1.0, belly=0.9, out=(0.1, 0.3, 1)), k=0.12)
    f.add(cloth([(2.6, -1.3, 16.8), (3.6, -1.8, 16.0), (4.6, -2.3, 15.1)], [(5.0, 4.8, 14.6), (7.2, 4.0, 12.6), (8.8, 2.0, 11.4)], 0.5, 1.6, rag=0.6, seed=3.0, belly=0.8, out=(0.3, 0.2, 1)), k=0.12)


def _panels(f, G):
    """Torn panels peeling off the skirt and streaming behind it."""
    for t0, t1, a0, a1, bot, sd in (
            (0.16, 0.24, 60, 110, ((-3.6, 8.6, 7.0), (-1.2, 9.6, 6.0), (0.8, 9.8, 6.6)), 0.5),
            (0.24, 0.30, 100, 170, ((3.6, 9.4, 4.4), (6.0, 8.2, 5.0), (7.4, 6.4, 6.2)), 2.0),
            (0.34, 0.40, 30, 90, ((-5.2, 7.2, 3.0), (-3.6, 8.6, 2.4), (-1.2, 9.6, 2.2)), 3.4),
            (0.20, 0.26, 170, 235, ((6.4, 3.0, 5.0), (6.8, 1.4, 5.8), (6.2, -0.4, 7.2)), 4.4)):
        top = [G.at(t0 + (t1 - t0) * u, a0 + (a1 - a0) * u, -0.35) for u in (0, 0.5, 1)]
        f.add(cloth(top, bot, 0.55, 1.25, rag=0.55, seed=sd, belly=0.9, out=_n(A(0.2, 0.3, 1))), k=0.2)


# ------------------------------------------------------------------ head
def _head(f):
    L = HD
    E = L.ell
    T = lambda pts, rs, n=5: _limb([L.p(p) for p in pts], [r * L.s for r in rs], n)  # noqa: E731
    ops = [("add", E((0, 0.2, 0.55), (1.25, 1.55, 1.35)), 0), ("add", E((0, -0.45, -0.6), (0.98, 1.0, 1.2)), 0.45),
           ("add", T([(0, -0.55, -1.2), (0, -0.95, -2.5)], [0.75, 0.42], 3), 0.35)]  # the dropped jaw
    for s in (-1, 1):
        ops += [("add", T([(s * 0.95, 0.1, -0.75), (s * 0.78, -0.35, -1.7), (s * 0.25, -1.0, -2.55)], [0.3, 0.28, 0.32]), 0.2),  # jaw bone
                ("add", E((s * 0.74, -0.95, -0.12), (0.4, 0.34, 0.24), rot_matrix(0, s * 26, 0)), 0.35),  # cheek bones
                ("sub", E((s * 1.03, -0.95, -1.05), (0.3, 0.42, 0.62)), 0.35),
                ("sub", E((s * 0.53, -1.28, 0.27), (0.42, 0.72, 0.36), rot_matrix(0, s * 20, 0)), 0.12),  # sockets
                ("add", T([(s * 0.12, -1.32, 0.92), (s * 0.55, -1.33, 0.72), (s * 1.02, -0.95, 0.34)], [0.15, 0.19, 0.12]), 0.15),  # brows
                
                ("add", T([(s * 0.24, -1.2, 0.02), (s * 0.55, -1.22, -0.1), (s * 0.9, -1.0, 0.06)], [0.1, 0.13, 0.1]), 0.12),  # bags
                ("sub", T([(s * 0.32, -1.45, -0.2), (s * 0.72, -1.28, -0.7), (s * 0.78, -1.05, -1.5)], [0.08, 0.1, 0.07]), 0.12)]
    ops += [("add", T([(0, -1.25, 0.6), (0, -1.45, 0.2), (0, -1.68, -0.16)], [0.14, 0.14, 0.16]), 0.12), ("add", E((0, -1.42, -0.22), (0.27, 0.2, 0.12)), 0.08),
            ("add", E((0, -1.12, -1.3), (0.7, 0.4, 1.06)), 0.15), ("sub", E((0, -1.5, -1.32), (0.43, 1.0, 0.8)), 0.08)]  # lips and mouth
    f.apply_ops(ops)
    if not config.FDM:
        for i in (-1.5, -0.5, 0.5, 1.5):  # upper teeth
            f.add(E((i * 0.19, -1.16 + 0.05 * i * i, -0.62), (0.13, 0.18, 0.22)), k=0.02)
    f.add(E((0, -0.75, -1.72), (0.26, 0.45, 0.2)), k=0.05)  # tongue


def _ears(f):
    L = HD
    for s in (-1, 1):
        b, t = L.p((s * 1.1, 0.0, 0.1)), L.p((s * 2.75, 0.95, 1.35))
        out = _n(L.R @ A(s * 0.55, -1, 0.1))
        side = np.cross(out, t - b)
        th = config.fdm_pick(0.95, 1.3)
        f.add(FlatCone(b, t, 0.62, config.fdm_pick(0.2, 0.42), th, side=side, rr=0.2), k=0.12)
        f.sub(FlatCone(b + (t - b) * 0.2 + out * th * 0.6, b + (t - b) * 0.75 + out * th * 0.6, 0.32, 0.12, 0.34, side=side, rr=0.1), k=0.14)


WIND = _n(A(0.28, 1.0, 0.42))


def _hair(f, rng):
    """Combed back off the brow, then torn away by the wail in waving locks that gather into tongues."""
    L, pick = HD, config.fdm_pick
    f.add(L.ell((0, 0.5, 0.75), (1.38, 1.52, 1.35)), k=0.08)
    roots = []  # taken on the bare skull, before any lock is on it
    for ring, (n, y0, z0) in enumerate(((13, -0.85, 0.75), (11, 0.2, 0.6))):
        for j in range(n):
            u = 2 * j / (n - 1) - 1
            a = u * math.radians(112 + 45 * ring)
            d = L.R @ A(math.sin(a), 0, math.cos(a))
            p = f.surface_point(L.p((0, y0 + 0.8 * abs(u) ** 1.5, z0)), d, 2.2 * L.s)
            if p is not None:
                roots.append((j, d, p))
    side = _n(np.cross(WIND, (0, 0, 1.0)))
    side = side if side[0] > 0 else -side
    up = np.cross(side, WIND)
    up = up if up[2] > 0 else -up
    c0 = L.p((0, 1.2, 0.5))
    # nine tongues of hair: azimuth round the wind (0 = up), distance out, length, lift of the tip
    tongues = ((0, 1.2, 8.0, 1.5), (42, 1.5, 7.0, 0.9), (-42, 1.5, 7.4, 1.3), (85, 1.6, 6.0, 0.2), (-85, 1.6, 6.6, 0.5), (130, 1.4, 5.4, -0.6), (-130, 1.4, 5.0, -0.2), (180, 1.2, 5.2, -0.9), (0, 0.1, 8.6, 0.5))
    f.add(_limb([L.p((0, 0.6, 0.6)), c0 + WIND * 1.4, c0 + WIND * 3.4 + up * 0.2, c0 + WIND * 5.4 + up * 0.5], [1.5, 1.55, 1.2, 0.4]), k=0.4)
    for i, (az, out, ln, lift) in enumerate(tongues):
        a = math.radians(az)
        o = side * math.sin(a) + up * math.cos(a)
        ph = 1.9 * i
        spine = lambda h: c0 + o * out * (0.75 + 0.55 * h) + WIND * ln * h + up * lift * h * h + (side * math.sin(ph + 5 * h) + up * math.cos(ph + 5 * h)) * 0.55 * h  # noqa: E731, B023
        f.add(_limb([spine(h) for h in np.linspace(0, 1, 9)], [0.8, 0.82, 0.8, 0.74, 0.66, 0.56, 0.46, 0.36, pick(0.27, 0.45)], 16), k=0.25)
        m = pick(6, 4)
        for j in range(m):  # strands wound round each tongue
            b0 = 2 * math.pi * j / m + ph
            q = []
            top = rng.uniform(0.78, 0.98)
            for h in np.linspace(0, top, 9):
                b = b0 + 1.6 * h
                r = 0.68 * (1 - h) ** 0.7 + 0.12
                q.append(spine(h) + (side * math.cos(b) + up * math.sin(b)) * r)
            f.add(_limb(q, [pick(0.33, 0.45)] * 8 + [pick(0.25, 0.45)], 16), k=0.06)
    # combed locks over the skull, from the brow, the temples and the nape into the mass
    for j, d, p in roots:
        w = side * (d @ side) + up * (d @ up)
        q = [p - d * 0.45, p + WIND * 0.9 + d * 0.22, p + WIND * 1.9 + d * 0.3, c0 + w * 1.72 + WIND * 1.8, c0 + w * 1.0 + WIND * 3.8 + side * 0.3 * math.sin(2 * j)]
        f.add(_limb(q, [pick(0.27, 0.4), pick(0.36, 0.45), 0.42, 0.42, 0.3], 14), k=0.09)


# ------------------------------------------------------------------ her hoard
def _mirror(f):
    """Oval mirror on a stand, its glass burst by the wail."""
    pick = config.fdm_pick
    M = rot_matrix(-14, 0, 26)
    L = Local(lay(f, 6.6, -3.9) * A(1, 1, 0) + A(0, 0, 5.3), M)
    a, b = 2.35, 3.1
    f.add(Box(L.p((0, 0.75, -4.0)) * A(1, 1, 0) + A(0, 0, 0.55), (1.9, 1.1, 0.4), 0.2, rot_matrix(0, 0, 26)), k=0.1)  # foot
    f.add(_limb([L.p((0, 0.9, -4.4)), L.p((0, 0.55, -2.6)), L.p((0, 0.45, 0.6))], [0.75, 0.55, 0.45]), k=0.2)

    def disc(X, Y, Z):
        q = [M[0, i] * (X - L.c[0]) + M[1, i] * (Y - L.c[1]) + M[2, i] * (Z - L.c[2]) for i in range(3)]
        r = np.sqrt((q[0] / a) ** 2 + (q[2] / b) ** 2)
        return np.maximum((r - 1) * a, np.abs(q[1]) - pick(0.42, 0.6)) * 0.85
    f.add(Func(disc, L.c - 3.8, L.c + 3.8), k=0.05)
    hit, fc = A(0.95, -0.7), -pick(0.45, 0.62)
    edge = lambda g: A(a * math.cos(math.radians(g)), b * math.sin(math.radians(g)))  # noqa: E731
    P3 = lambda q: L.p((q[0], fc, q[1]))  # noqa: E731
    w = pick(0.13, 0.17)
    for g, bend, fork in ((345, 0.1, None), (42, -0.15, None), (88, 0.3, 66), (124, -0.35, 148), (186, 0.25, None), (262, -0.2, None), (305, 0.1, None)):  # cracks from the blow
        e = edge(g)
        n = A(-(e - hit)[1], (e - hit)[0]) / np.linalg.norm(e - hit)
        m = hit * 0.5 + e * 0.5 + n * bend
        f.sub(_limb([P3(hit), P3(hit * 0.75 + e * 0.25 - n * bend * 0.6), P3(m), P3(e)], [w] * 2, 2), k=0.02)
        if fork:
            f.sub(_limb([P3(m), P3(m * 0.5 + edge(fork) * 0.5 + n * 0.15), P3(edge(fork))], [w * 0.9] * 2, 2), k=0.02)
    tri = [hit * 0.7 + edge(222) * 0.3, edge(204) * 0.84, edge(246) * 0.84]  # where a shard has fallen out

    def gone(X, Y, Z):
        q = [M[0, i] * (X - L.c[0]) + M[1, i] * (Y - L.c[1]) + M[2, i] * (Z - L.c[2]) for i in (0, 1, 2)]
        d = np.abs(q[1] - fc) - 0.24
        c = sum(tri) / 3
        for i in range(3):
            u = tri[(i + 1) % 3] - tri[i]
            n = A(-u[1], u[0]) / np.linalg.norm(u)
            n = n if n @ (tri[i] - c) > 0 else -n
            d = np.maximum(d, n[0] * (q[0] - tri[i][0]) + n[1] * (q[2] - tri[i][1]))
        return d
    f.sub(Func(gone, L.c - 3.8, L.c + 3.8), k=0.02)
    ring = [L.p((a * math.cos(t), 0, b * math.sin(t))) for t in np.linspace(0, 2 * math.pi, 41)]
    f.add(_limb(ring, [pick(0.47, 0.58)] * 2, 2), k=0.05)
    n = pick(26, 18)
    for i in range(n):  # beaded frame
        t = 2 * math.pi * i / n
        f.add(Sphere(L.p(((a + 0.12) * math.cos(t), -0.3, (b + 0.12) * math.sin(t))), pick(0.27, 0.36)), k=0.05)
    for s in (-1, 1):  # scrolled crest and leaves at the foot of the frame
        f.add(_limb([L.p((s * 0.1, 0, b + 0.3)), L.p((s * 0.75, 0, b + 1.1)), L.p((s * 1.5, 0, b + 0.75)), L.p((s * 1.35, 0, b + 0.15))], [0.38, 0.36, pick(0.32, 0.5), pick(0.36, 0.5)]), k=0.06)
    f.add(FlatCone(L.p((0, 0, b + 0.2)), L.p((0, 0, b + 1.7)), 0.55, 0.25, pick(0.7, 1.1), side=M @ A(1, 0, 0), rr=0.2), k=0.08)


def _casket(f, rng):
    """Open jewel casket heaped with pearls, a rope of them hanging over the rim to the floor."""
    pick = config.fdm_pick
    M = rot_matrix(0, 0, -28)
    L = Local(lay(f, -6.2, -6.6) * A(1, 1, 0) + A(0, 0, 1.15), M)
    f.add(L.box((0, 0, 0), (1.9, 1.25, 1.15), 0.15), k=0.05)
    f.sub(L.box((0, 0, 1.0), (1.9 - pick(0.55, 0.7), 1.25 - pick(0.55, 0.68), 0.55), 0.1), k=0.04)
    for x in (-1.45, 0, 1.45):  # straps
        f.add(L.box((x, 0, -0.05), (0.26, 1.42, 1.13), 0.1), k=0.03)
    f.add(L.box((0, -1.4, 0.35), (0.36, 0.2, 0.4), 0.08), k=0.03)
    lid = Local(L.p((0, 1.3, 2.15)), M @ rot_matrix(-72, 0, 0))

    def arch(X, Y, Z):
        q = [lid.R[0, i] * (X - lid.c[0]) + lid.R[1, i] * (Y - lid.c[1]) + lid.R[2, i] * (Z - lid.c[2]) for i in range(3)]
        r = np.sqrt(q[1] ** 2 + (q[2] + 0.5) ** 2)
        band = 0.13 * (np.abs(np.abs(np.abs(q[0]) - 0.725) - 0.725) < 0.26)
        return np.maximum(np.maximum(np.abs(r - 1.3 - 0.5 * band) - pick(0.42, 0.6) - 0.5 * band, -q[2] - 0.15), np.abs(q[0]) - 1.9) * 0.8
    f.add(Func(arch, lid.c - 2.9, lid.c + 2.9), k=0.05)
    f.add(L.ell((0, 0, 0.55), (1.35, 0.8, 0.6)), k=0.08)
    rp = pick(0.32, 0.5)
    for i in range(pick(30, 12)):
        x, y = rng.uniform(-1.3, 1.3), rng.uniform(-0.7, 0.7)
        f.add(Sphere(L.p((x, y, 0.62 + 0.5 * math.sqrt(max(0, 1 - (x / 1.4) ** 2 - (y / 0.85) ** 2)))), rp), k=0.03)
    # a rope of pearls over the rim and across the floor
    path = CubicSpline(np.linspace(0, 1, 6), [L.p((0.7, -0.5, 1.25)), L.p((0.95, -1.35, 1.4)), L.p((1.15, -1.75, 0.0)), A(*lay(f, -3.9, -8.7)), A(*lay(f, -1.9, -8.6)), A(*lay(f, -1.2, -7.0))])
    P = path(np.linspace(0, 1, 200))
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    for d in np.arange(0, s[-1], rp * 1.55):
        q = A(*[np.interp(d, s, P[:, k]) for k in range(3)])
        q[2] = max(q[2], 0.1 + lay(f, q[0], q[1], top=0.9)[2]) if d > s[-1] * 0.5 else q[2]
        f.add(Sphere(q, rp), k=0.04)


def _harp(f):
    """Small elven harp leaning behind her, strings snapped."""
    pick = config.fdm_pick
    L = Local(A(-7.0, 5.6, 0.2), rot_matrix(6, 10, 34), 1.0)
    T = lambda pts, rs, n=6: _limb([L.p(p) for p in pts], rs, n)  # noqa: E731
    f.add(L.ell((0.2, 0, 0.3), (1.7, 1.0, 0.7)), k=0.1)
    f.add(T([(-1.0, 0, 0.5), (-1.7, 0, 3.0), (-1.9, 0, 5.6), (-1.5, 0, 7.4)], [0.85, 0.75, 0.62, 0.5]), k=0.15)  # sound box
    f.add(T([(1.2, 0, 0.5), (2.3, 0, 2.6), (2.5, 0, 5.2), (1.9, 0, 7.6), (2.4, 0, 8.6), (3.0, 0, 8.3), (2.9, 0, 7.75)], [0.6, 0.5, 0.48, 0.5, 0.45, pick(0.38, 0.5), pick(0.38, 0.52)], 9), k=0.12)  # pillar and scroll
    f.add(T([(-1.5, 0, 7.3), (-0.6, 0, 7.5), (0.5, 0, 6.6), (1.9, 0, 7.5)], [0.5, 0.52, 0.55, 0.5]), k=0.12)  # neck
    for i in range(4):  # pegs
        f.add(Cone(L.p((-0.9 + 0.65 * i, -0.75, 7.4 - 0.28 * i + 0.1 * (i == 3))), L.p((-0.9 + 0.65 * i, 0.3, 7.4 - 0.28 * i)), pick(0.27, 0.42)), k=0.04)
    if not config.FDM:
        for i, (x0, z0, x1, z1) in enumerate(((-1.5, 2.6, -0.2, 7.3), (-0.95, 1.0, 0.55, 6.6))):  # the strings that held
            f.add(T([(x0, 0, z0), (x1, 0, z1)], [0.31, 0.31], 2), k=0.05)
        f.add(T([(-1.7, 0, 4.4), (-0.9, -0.3, 5.0), (-0.6, -0.8, 4.4), (-1.0, -0.95, 3.8)], [0.32] * 2, 6), k=0.05)  # one that did not
        f.add(T([(1.3, 0, 7.0), (1.25, -0.3, 5.6), (0.85, -0.8, 5.2), (0.6, -0.6, 5.7)], [0.32] * 2, 6), k=0.05)


def _shards(f, rng):
    for x, y, a, s in ((3.4, -7.6, 20, 1.0), (4.9, -8.8, 75, 0.8), (1.6, -5.9, 140, 0.75), (8.6, -6.6, 200, 0.7), (3.9, -5.6, 260, 0.6))[:config.fdm_pick(5, 3)]:
        c = lay(f, x, y, 0.05)
        d = rot_matrix(0, 0, a) @ A(1, 0, 0.25)
        f.add(FlatCone(c - d * 0.7 * s, c + d * 1.3 * s, 0.75 * s, 0.25, 0.7, side=np.cross((0, 0, 1.0), d), rr=0.08), k=0.03)


def _mist(f):
    """Low banks of mist drawn into the wisp: flat, tapering scrolls of three strands each."""
    pt = PchipInterpolator((0, 0.25, 0.7, 1.0), (0.25, 0.85, 0.6, 0.35))
    for q in (((-1.4, -1.6), (0.4, -3.6), (3.0, -3.0), (3.6, -0.9), (2.2, -0.2), (1.8, -1.4)), ((-4.0, -2.0), (-7.0, -3.2), (-9.8, -1.4), (-9.6, 1.0), (-8.0, 1.2), (-7.9, 0.0)),
              ((0.0, 3.0), (-1.8, 5.8), (-0.6, 9.0), (2.4, 9.2), (3.0, 7.2), (1.6, 6.8)), ((1.6, 2.6), (5.0, 4.6), (8.8, 4.2), (9.4, 1.6), (7.6, 0.8), (7.0, 2.2))):
        c = CubicSpline(np.linspace(0, 1, 6), A(*q))
        t = np.linspace(0, 1, 26)
        d = c(t, 1)
        n = np.stack([-d[:, 1], d[:, 0]], 1) / np.linalg.norm(d, axis=1)[:, None]
        for o, h, u in ((0.0, 0.3, 1.0), (0.62, 0.12, 0.86), (-0.62, 0.12, 0.8)):
            m = t <= u
            r = pt(t[m] / u)
            p = c(t[m]) + n[m] * (o * r)[:, None] * 1.5
            f.add(_limb(np.column_stack([p, 0.1 + h * r]), list(r * 0.62), 2), k=0.18)


def build(seed=1313):
    global HEAD_TOP
    D = META["diam"]
    R = base_dims(D)[0]
    rng = np.random.default_rng(seed)
    f = new_field(D, 27.5)
    f.add(ground(R, "flagstone", seed), k=0.0)
    _mist(f)
    _mirror(f)
    _casket(f, rng)
    _harp(f)
    _shards(f, rng)
    g = new_field(D, 27.5)
    G = Swathe(GOWN)
    _torso(g)
    g.add(G, k=0.3)
    _girdle(g, G)
    _panels(g, G)
    for s in (-1, 1):
        _arm(g, s)
    _sleeves(g)
    _head(g)
    _hair(g, rng)
    _ears(g)
    _hand(g, WR[-1], A(0.8, 0.38, 0.52), (0.5, 0.1, -0.85), (0.2, -1.0, 0.0), 17, (30, 27, 27, 30), 0.98)
    _hand(g, WR[1], A(0.0, -0.75, 0.62), (0.0, -0.7, -0.75), (-1.0, 0, 0), 19, (26, 18, 20, 28))
    f.d = np.minimum(f.d, g.d)
    del g
    f.d -= config.fdm_pick(0.025, 0.075)
    HEAD_TOP = float(HD.p((0, 0.4, 2.1))[2])
    return finish(f, D)


def measure_height(m):
    """Top of the head above the base top (streaming hair excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/banshee.py",
#  "items": [
#   {"id": "detail:banshee", "name": "Banshee", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/banshee.jpg", "hp": 58, "armor_class": 12, "challenge": 4.0, "stat_block": "Banshee (Monster Manual 2014)", "engraved": "HP 58",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["necrotic", "psychic"],
#     "environment": ["tomb"],
#     "features": ["cracked mirror", "incorporeal", "pointed ears", "streaming hair", "torn gown", "wailing"],
#     "gear": ["girdle", "gown", "harp", "jewel casket", "mirror"],
#     "immunity": ["cold", "necrotic", "poison"],
#     "origin": ["irish"],
#     "pose": ["swooping forward in a wail, one hand tearing her hair, the other clawing out"],
#     "race": ["banshee"],
#     "resistance": ["acid", "bludgeoning", "fire", "lightning", "piercing", "slashing", "thunder"],
#     "role": ["haunter"],
#     "weapons": ["corrupting touch", "wail"]}}
#  ]}
# ///

"""La Llorona, Medium, 25 mm base: the Weeping Woman of Hispanic American (Latin American) folklore, a vengeful
ghost who roams near bodies of water mourning the children she drowned in the river; whoever hears her crying
suffers misfortune or death. She is caught here in the middle of her wail, wading after them against the current.

Detail pass (modelled from scratch; she was a plain column of a skirt under a dome of a veil):
- Woman: she leans into the river with her head thrown back, a gaunt face with hollow eyes, tears down both cheeks
  and a mouth stretched wide. One hand drags the veil from her face, the other gropes out over the water.
- Gown: wet cloth clinging to the forward thigh, heavy folds winding down from the sash to a hem that spreads on the
  river, with a train drawn out by the current. Trumpet sleeves hang dripping, the reaching one hollow.
- Veil and hair: a mantilla blown back off her head in deep folds with a scalloped hem; long wet locks over
  her breast and shoulder.
- Base: the river parting round her, a bank with reeds, cattails and stones, and what is left of the children:
  a pair of small shoes set side by side by a candle, and a paper boat on the water.

Folklore ghost (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.ndimage import distance_transform_edt, gaussian_filter
from scipy.spatial import ConvexHull, cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise2, Noise3, Prim, Sphere, rot_matrix
from detailed.bean_nighe import Sleeve
from detailed.canine import _n, _smoothstep
from detailed.loft import Loft, cord, no_specks
from detailed.wulver import Rock

META = {"name": "La Llorona", "diam": 25.0, "size": "M", "height": 23.0, "color": (214, 216, 220)}
TAGS = {"category": "monster", "race": "la llorona", "creature_type": "undead", "role": "ghost",
        "weapons": [], "gear": ["dress", "veil"], "armor": "none",
        "features": ["long hair", "veil", "wet dress", "wailing", "tears", "river", "reeds", "paper boat", "child's shoes", "candle"],
        "pose": "wading, head thrown back in a wail, dragging off her veil, reaching out"}
TOP = None
WATER = 0.85  # river surface above the base top
HEAD, HROT, HS = np.array([-0.1, -1.75, 20.0]), rot_matrix(-13, -7, -10), 1.14
SH = {-1: (-2.05, -0.35, 16.75), 1: (1.95, -0.6, 16.6)}
EL = {-1: (-5.1, -1.3, 16.2), 1: (4.5, -2.5, 14.5)}
WR = {-1: (-3.5, -2.55, 18.6), 1: (5.0, -5.9, 15.6)}
TRAIN = math.radians(118)  # bearing of the train, from the front (-Y) toward her left (+X)
BOAT = np.array([4.9, -7.9])


def A(q, H):
    return np.asarray(q, float) + (0, 0, H)


def tube(pts, rs):
    """`cord`, never thinner than 1.05 mm on FDM."""
    return cord(pts, [config.fdm_pick(r, max(r, 0.53)) for r in rs])


def band(rows, side, t=0.27):
    """Flat strip of wet cloth through rows of (x, y, z, half width)."""
    t = config.fdm_pick(t, 0.4)
    return Loft([(*q[:3], t, max(q[3], t), max(q[3], t)) for q in rows], side, n=4 * len(rows), blade=True)


def drip(q, l):
    """Water running off a hem: a short neck and a hanging drop."""
    q = np.asarray(q, float)
    r = config.fdm_pick(0.31, 0.5)
    return Loft([(*(q + (0, 0, z)), a, a, a) for z, a in ((0.4, 0.45), (-0.35 * l, r), (-l, 1.15 * r))], None, n=8, cap=1.0)


class Sheet(Prim):
    """Cloth of thickness 2 t through the surface points S[i, j] (a grid dense enough to touch, about 0.1 mm)."""

    def __init__(self, S, t):
        self.S = S.reshape(-1, 3)
        self.t = np.broadcast_to(t, S.shape[:2]).ravel()
        self.tree = cKDTree(self.S)

    def bbox(self):
        m = self.t.max()
        return self.S.min(0) - m, self.S.max(0) + m

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d, i = self.tree.query(np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1), distance_upper_bound=1.6, workers=-1)
        far = ~np.isfinite(d)
        i[far], d[far] = 0, 1.6
        return (d - self.t[i]).reshape(X.shape)


class Hull(Prim):
    """Convex hull of pts, for folded paper."""

    def __init__(self, pts, r=0.0):
        self.p = np.asarray(pts, float)
        self.e, self.r = np.unique(ConvexHull(self.p).equations.round(6), axis=0), r

    def bbox(self):
        return self.p.min(0) - self.r, self.p.max(0) + self.r

    def __call__(self, X, Y, Z):
        d = None
        for a, b, c, e in self.e:
            v = a * X + b * Y + c * Z + e
            d = v if d is None else np.maximum(d, v)
        return d - self.r


# ------------------------------------------------------------------ the gown
def bearing(x, y):
    """Angle round her, 0 at the front, positive toward her left."""
    return np.arctan2(x, -y)


def skirt(H):
    """Solid skirt from the sash to the river: a flaring section with folds that wind down it and deepen to the hem."""
    zs = (0.0, 1.2, 3.0, 6.0, 9.0, 11.0, 12.4, 13.3)
    n1 = Noise3(1.6, 31)
    at = lambda Z, v: PchipInterpolator(zs, v)(np.clip(Z, 0, 13.3))  # noqa: E731

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z - H)
        cx = at(Z, (0.5, 0.4, 0.25, 0.1, 0.1, 0.15, 0.1, 0.05))
        cy = at(Z, (1.5, 1.45, 1.4, 1.35, 1.2, 0.9, 0.6, 0.4))
        x, y = X - cx, Y - cy
        th, r = bearing(x, y), np.hypot(x, y)
        R = at(Z, (5.0, 4.45, 3.85, 3.1, 2.75, 2.35, 1.72, 1.62))
        dt = np.angle(np.exp(1j * (th - TRAIN)))
        R = R + at(Z, (3.6, 2.5, 1.35, 0.5, 0.12, 0, 0, 0)) * np.exp(-(dt / 0.62) ** 2)
        R = R * (1 - 0.1 * np.cos(th) ** 2 * (Z > 0))
        knee = np.exp(-((th + 0.42) / 0.55) ** 2) * np.exp(-((Z - 8.0) / 2.6) ** 2)  # the forward thigh and knee under the wet cloth
        R = R + 0.95 * knee
        g = th + 0.05 * (12.5 - Z) + 0.12 * n1(X, Y, Z * 0.45)  # the folds wind with the current
        ridge = lambda k, p: 1.1 - 2 * np.sqrt(np.sin(0.5 * (k * g + p)) ** 2 + 0.06)  # noqa: E731
        amp = at(Z, (0.5, 0.48, 0.42, 0.3, 0.17, 0.1, 0.1, 0.06))
        amp = amp * (1 - 0.7 * knee)  # drawn smooth over it
        up = _smoothstep(7.5, 3.5, Z)  # more folds open out toward the hem
        R = R + amp * (0.62 * ridge(11, 0.7 + 1.1 * np.sin(2 * th)) + 0.32 * up * ridge(19, 2.0 + 1.3 * np.sin(3 * th + 1)))
        return 0.72 * np.maximum(r - R, np.maximum(Z - 13.2, -0.9 - Z))

    return Func(fn, (-7.5, -6.0, H - 0.8), (9.6, 9.8, H + 13.3))


def body_ops(H):
    n1 = Noise3(0.8, 5)

    def wet(X, Y, Z):  # clinging linen, pulled up from the sash
        th, z = bearing(X, Y), Z - H
        g = np.interp(z, (12.5, 14.0, 15.5, 16.5), (0.13, 0.1, 0.05, 0.01))
        return g * np.sin(10 * th + 0.9 * np.sin(3 * th + z)) + 0.05 * n1(X, Y, Z * 0.6) * (z < 16.3)

    t = Loft([(*A((0.05, 0.45, 12.2), H), 1.75, 1.45, 1.45), (*A((0.05, 0.35, 13.2), H), 1.62, 1.25, 1.3), (*A((0.0, 0.05, 14.7), H), 1.9, 1.45, 1.45),
              (*A((-0.05, -0.3, 16.0), H), 2.15, 1.3, 1.4), (*A((-0.05, -0.5, 16.95), H), 1.85, 0.95, 0.95), (*A((-0.05, -0.65, 17.5), H), 1.0, 0.75, 0.75)], (0, -1.0, 0), n=18)
    ops = [("add", skirt(H), 0.0), ("add", Displace(t, wet, 0.2), 0.25)]
    for s in (-1, 1):
        ops.append(("add", Ellipsoid(A((-0.03 + s * 0.85, -1.15, 15.2), H), (0.9, 0.72, 0.9)), 0.5))
    ring = lambda z, a, b, cx, cy, r, tilt=0.0: cord([A((cx + a * math.sin(q), cy - b * math.cos(q), z + tilt * math.cos(q)), H) for q in np.linspace(0, 2 * math.pi, 15)], [r] * 15)  # noqa: E731
    ops += [("add", ring(13.05, 1.62, 1.35, 0.05, 0.38, 0.3), 0.05), ("add", ring(12.55, 1.72, 1.42, 0.05, 0.45, 0.28), 0.05)]  # sash, two turns
    k = A((1.35, -0.62, 12.75), H)  # its knot and tails
    ops += [("add", Ellipsoid(k, (0.5, 0.42, 0.45)), 0.08),
            ("add", band([(*k, 0.32), (*A((1.7, -1.35, 11.5), H), 0.42), (*A((1.8, -1.95, 9.9), H), 0.55), (*A((2.2, -2.45, 8.2), H), 0.7)], (1.0, 0.4, 0)), 0.08),
            ("add", band([(*k, 0.32), (*A((2.15, -0.95, 11.6), H), 0.42), (*A((2.6, -1.45, 10.2), H), 0.52), (*A((3.0, -1.6, 9.2), H), 0.62)], (0.6, 0.8, 0)), 0.08)]
    # neck, strained; collar bones; the frill of the neckline
    ops.append(("add", tube([A((-0.05, -0.55, 16.8), H), A((-0.05, -0.95, 18.1), H), A((-0.1, -1.3, 19.2), H)], [0.95, 0.72, 0.78]), 0.35))
    for s in (-1, 1):
        ops.append(("add", cord([A((-0.05 + s * 0.16, -1.42, 17.05), H), A((-0.08 + s * 0.45, -1.62, 18.1), H), A((-0.1 + s * 0.8, -1.35, 19.1), H)], [0.13, 0.17, 0.15]), 0.12))
        ops.append(("add", cord([A((-0.05 + s * 0.25, -1.4, 17.0), H), A((-0.05 + s * 1.5, -0.95, 17.3), H)], [0.16, 0.18]), 0.15))
    for i, q in enumerate(np.linspace(-1.15, 1.15, 10)):
        ops.append(("add", Sphere(A((-0.05 + 1.75 * math.sin(q), -0.3 - 1.52 * math.cos(q), 16.25 + 0.55 * abs(math.sin(q)) ** 1.5), H), 0.36), 0.06))
    return ops


def hand(w, d, pn, thumb, fan, curl):
    """Thin, long-fingered hand from the wrist w along d. pn: palm side; thumb: side of the thumb; fan: degrees between
    the fingers; curl: bend of each finger toward the palm, degrees per joint."""
    d = _n(d)
    pn = _n(np.asarray(pn, float) - (np.asarray(pn, float) @ d) * d)
    sd = np.cross(pn, d)
    sd = sd if sd @ np.asarray(thumb, float) > 0 else -sd
    M = np.stack([sd, np.cross(d, sd), d], 1)
    r = config.fdm_pick(0.29, 0.5)
    ops = [("add", Ellipsoid(w + d * 0.72, (0.72, 0.4, 0.92), M), 0.2), ("add", tube([w - d * 0.4, w + d * 0.4], [0.47, 0.5]), 0.2)]
    for i, (L, c) in enumerate(zip((0.94, 1.05, 1.0, 0.82), curl)):
        g = math.radians(fan * (1.5 - i))
        o = d * math.cos(g) + sd * math.sin(g)
        q = [w + d * 0.7 + sd * 0.3 * (1.5 - i), w + d * (1.35 - 0.07 * abs(i - 1)) + sd * 0.38 * (1.5 - i) - pn * 0.08]
        for k, l in enumerate((0.95, 0.72, 0.62)):
            a = math.radians(c * (k + 0.5))
            q.append(q[-1] + L * l * (o * math.cos(a) + pn * math.sin(a)))
        ops.append(("add", cord(q, [0.3, 0.35, r + 0.04, r + 0.02, r]), 0.05))
    q = [w + d * 0.3 + sd * 0.35, w + d * 0.75 + sd * 0.85 + pn * 0.2, w + d * 1.35 + sd * 1.2 + pn * 0.42, w + d * 1.95 + sd * 1.3 + pn * 0.6]
    return ops + [("add", cord(q, [0.36, 0.4, 0.34, r]), 0.12)]


def arm_ops(H, s):
    """Upper sleeve, then a trumpet sleeve hanging open from the forearm, and the hand."""
    sh, el, wr = A(SH[s], H), A(EL[s], H), A(WR[s], H)
    d = _n(wr - el)
    ops = [("add", Sleeve(sh, el, 1.0, 0.85, 0.13, 1.15, 1.0 + s), 0.45), ("add", Sphere(el, 0.84), 0.25)]
    ops.append(("add", tube([el, el * 0.5 + wr * 0.5, wr], [0.72, 0.66, 0.48]), 0.1))
    down = np.array([0, 0, -1.0])
    fold = Noise3(0.8, 90 + s)
    if s > 0:  # the arm is level: the sleeve hangs from its whole length
        rows = [(0.0, 0.9, 0.85, 0.9), (0.3, 1.0, 0.85, 1.6), (0.6, 1.15, 0.9, 2.7), (0.8, 1.25, 0.95, 3.5)]
        L = Loft([(*(el * (1 - u) + wr * u), a, b, c) for u, a, b, c in rows], (0, 0, 1.0), n=16, cap=0.25)
        w_ = config.fdm_pick(1.0, 0.6)  # a shallower, narrower hollow on FDM keeps its walls above 1 mm
        mouth = Loft([(*(el * (1 - u) + wr * u - (0, 0, 0.1)), a * w_, b * w_, c * (0.4 + 0.6 * w_)) for u, a, b, c in ((0.64, 0.32, 0.3, 1.3), (0.8, 0.45, 0.35, 2.35), (1.1, 0.5, 0.4, 2.6))], (0, 0, 1.0), n=12, cap=0.3)
        w = lambda X, Y, Z: 0.14 * np.sin(5.2 * ((X - el[0]) * d[0] + (Y - el[1]) * d[1]) + 0.35 * (Z - el[2]) + 1.2 * fold(X, Y, Z)) * _smoothstep(el[2] + 0.2, el[2] - 1.0, Z)  # noqa: E731
        ops += [("add", Displace(L, w, 0.16), 0.15), ("sub", mouth, 0.1), ("add", tube([el + d * 0.5, wr], [0.62, 0.48]), 0.05)]
        for u, z, l in ((0.55, 2.4, 0.7), (0.76, 3.3, 1.0)):  # drips off the hem
            q = el * (1 - u) + wr * u + down * z
            ops.append(("add", drip(q, l), 0.15))
    else:  # the arm is raised: the sleeve has slid back to the elbow and hangs from there
        a = el * 0.55 + wr * 0.45
        L = Loft([(*a, 0.85, 0.8, 0.85), (*el, 1.0, 0.95, 1.0), (*(el + (-0.35, 0.25, -1.6)), 1.25, 0.95, 0.95), (*(el + (-0.3, 0.45, -3.4)), 1.55, 0.8, 0.8), (*(el + (-0.1, 0.6, -4.6)), 1.7, 0.7, 0.7)], (0.35, 1.0, 0.1), n=18, cap=0.7)
        w = lambda X, Y, Z: 0.17 * np.sin(4.6 * (X * 0.95 - Y * 0.3) + 0.3 * (Z - el[2]) + 1.1 * fold(X, Y, Z * 0.5)) * _smoothstep(el[2] + 0.4, el[2] - 1.0, Z)  # noqa: E731
        ops.append(("add", Displace(L, w, 0.2), 0.2))
        for dx, l in ((-1.1, 0.6), (0.9, 0.9)):
            q = el + (-0.1 + dx, 0.6 - 0.3 * dx * 0.35, -4.7)
            ops.append(("add", drip(q, l), 0.15))
    if s > 0:
        return ops, hand(wr, d + (0.06, 0, 0.12), (0.15, 0, -1.0), (-1.0, 0, 0), 15, (16, 7, 10, 24))
    return ops, hand(wr, (0.34, 0.12, 1.0), (0.9, 0.5, -0.3), (0.3, -1.0, 0), 9, (20, 24, 26, 24))


# ------------------------------------------------------------------ head, hair, veil
def head_ops(H):
    """Gaunt, wailing face. Local frame: faces -Y, z up, origin in the middle of the skull."""
    C = A(HEAD, H)
    P = lambda *q: C + HS * (HROT @ np.asarray(q, float))  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(*q), np.array(rad) * HS, HROT if rr is None else HROT @ rr)  # noqa: E731
    T = lambda pts, rs: cord([P(*p) for p in pts], [r * HS for r in rs])  # noqa: E731
    ops = [("add", E((0, 0.15, 0.5), (1.3, 1.55, 1.4)), 0), ("add", E((0, -0.42, -0.7), (1.0, 1.06, 1.3)), 0.45), ("add", E((0, -1.0, -1.98), (0.5, 0.45, 0.34)), 0.4),
           ("add", E((0, -1.02, -1.0), (0.66, 0.48, 0.8)), 0.4)]
    for s in (-1, 1):
        ops += [("add", E((s * 0.66, -0.92, -0.2), (0.42, 0.36, 0.3), rot_matrix(0, s * 24, 0)), 0.45), ("sub", E((s * 1.02, -1.16, -1.0), (0.26, 0.34, 0.6)), 0.5),  # cheek bone over a sunken cheek
                ("add", T([(s * 0.14, -1.3, 0.86), (s * 0.52, -1.32, 0.74), (s * 1.0, -0.98, 0.36)], [0.16, 0.2, 0.12]), 0.25),  # brows drawn up in the middle
                ("sub", E((s * 0.53, -1.62, 0.24), (0.43, 0.46, 0.33), rot_matrix(0, s * 16, 0)), 0.14),
                ("add", E((s * 0.52, -1.02, 0.2), (0.31, 0.27, 0.27)), 0.04),
                ("add", T([(s * 0.2, -1.2, 0.3), (s * 0.5, -1.3, 0.43), (s * 0.86, -1.04, 0.16)], [0.07, 0.11, 0.08]), 0.05),  # heavy upper lid
                ("sub", Sphere(P(s * 0.5, -1.36, 0.17), 0.13 * HS), 0.03)]
    ops += [("add", T([(0, -1.28, 0.55), (0, -1.46, 0.14), (0, -1.66, -0.2)], [0.15, 0.15, 0.17]), 0.16), ("add", E((0, -1.44, -0.26), (0.3, 0.22, 0.13)), 0.1)]
    ops += [("sub", E((s * 0.13, -1.62, -0.38), (0.09, 0.12, 0.09)), 0.04) for s in (-1, 1)]
    # the wail: a ridge of stretched lip, the mouth, the upper teeth just inside it, and the creases beside it
    ops += [("add", E((0, -1.3, -1.14), (0.52, 0.26, 0.68)), 0.16), ("sub", E((0, -1.55, -1.16), (0.35, 0.8, 0.5)), 0.12), ("add", E((0, -1.2, -0.72), (0.28, 0.2, 0.13)), 0.03)]
    for s in (-1, 1):
        ops.append(("sub", T([(s * 0.34, -1.52, -0.32), (s * 0.68, -1.38, -0.72), (s * 0.74, -1.24, -1.35)], [0.07, 0.11, 0.06]), 0.12))
        # tears welling over the lid and running off the jaw
        for a, b in (((0.5, -1.27, -0.02), (0.62, -1.3, -0.4)), ((0.62, -1.3, -0.4), (0.7, -1.16, -1.0))):
            ops.append(("add", T([(s * a[0], *a[1:]), (s * b[0], *b[1:])], [0.09, 0.12]), 0.07))
        ops.append(("add", E((s * 0.71, -1.13, -1.12), (0.15, 0.16, 0.24)), 0.07))
    return ops


def hair_ops(H):
    C = A(HEAD, H)
    P = lambda *q: C + HS * (HROT @ np.asarray(q, float))  # noqa: E731
    fp = config.fdm_pick
    ops = [("add", Ellipsoid(P(0, 0.4, 0.62), np.array([1.5, 1.6, 1.5]) * HS, HROT), 0.05),
           ("add", Loft([(*P(0, 1.0, 0.3), 1.4, 1.0, 1.1), (*P(0, 1.1, -1.3), 1.35, 0.9, 1.0), (*A((0.0, 0.95, 16.4), H), 1.6, 0.8, 0.9), (*A((0.2, 1.7, 14.0), H), 1.5, 0.6, 0.9)], (0, 1.0, 0), n=14), 0.35)]
    for s in (-1, 1):  # combed from the parting
        for j, y in enumerate((-0.95, -0.55, -0.15)):
            ops.append(("add", cord([P(s * 0.08, y, 1.98 - 0.3 * max(0, -y)), P(s * 0.85, y - 0.08 + 0.1 * j, 1.72 - 0.25 * max(0, -y)), P(s * 1.36, y * 0.6 - 0.1 + 0.2 * j, 0.7), P(s * 1.42, -0.15 + 0.3 * j, -0.7)], [0.2, 0.3, 0.33, 0.34]), 0.05))
    # wet locks: over her right breast, and caught by the wind on her left
    P1, P2 = P(-1.38, -0.4, -0.2), P(1.38, -0.4, -0.2)
    for j, (x, z, y) in enumerate(((-1.75, 11.6, -1.6), (-1.15, 12.6, -2.1), (-2.2, 12.9, -1.2))):
        ops.append(("add", cord([P1 + (0.1 * j, 0.1 * j, 0.6), P1 + (0.05, 0.12 * j, -1.2), A((-1.35 - 0.2 * (j - 1), -1.75 + 0.2 * j, 17.0), H), A((x * 0.95 - 0.15, y - 0.35, 15.0), H), A((x + 0.2, y - 0.2, 13.5), H), A((x, y, z), H)],
                                [0.3, 0.36, 0.38, 0.4, 0.38, fp(0.31, 0.5)]), 0.05))
    for j, (x, y, z) in enumerate(((2.0, -1.9, 12.3), (3.0, 1.5, 12.8), (3.4, 0.6, 14.0), (1.4, -2.2, 13.6))):
        a = A((1.5 + 0.12 * j * (j < 3), -1.55 + 0.5 * j * (j < 3), 17.3), H)
        ops.append(("add", cord([P2 + (0, 0.15 * j, 0.6), P2 + (0.12, 0.15 * j, -1.2), a, A((x * 0.8 + 0.25, y * 0.75 - 0.35, (17.0 + z) / 2 + 0.3), H), A((x, y, z), H)], [0.3, 0.36, 0.4, 0.42, fp(0.31, 0.5)]), 0.05))
    return ops


def veil(H):
    """Mantilla: over the crown, down the back of the head, then blown out to her left behind her."""
    C = A(HEAD, H)
    nu, nv = 330, 300
    u = np.linspace(-1, 1, nu)[:, None]
    v = np.linspace(0, 1, nv)[None, :]
    # over the head: arcs from the parting down either side, u = across, v = front to back
    phi = u * math.radians(128)  # 0 straight back
    top = np.clip(v / 0.36, 0, 1)
    el = math.radians(90) * (1 - top)  # elevation on the skull: crown to equator
    r = np.array([1.66, 1.78, 1.68]) * HS
    x, y, z = np.sin(phi) * np.cos(el) * r[0], np.cos(phi) * np.cos(el) * r[1] + 0.35, np.sin(el) * r[2] + 0.55
    L = np.stack(np.broadcast_arrays(x, y, z), -1) @ HROT.T + C
    q = np.clip((v - 0.36) / 0.64, 0, 1)  # below the equator: falls, spreads and drifts with the wind
    e = np.clip((v - 0.16) / 0.84, 0, 1)  # the folds begin on the head
    fall = 9.2 * q + 0.9 * q * np.cos(1.5 * phi) - 0.7 * q * u
    fly = 4.3 * q ** 1.7
    spread = 1 + 0.55 * q ** 1.4
    f1 = np.sin(5.2 * phi + 0.9 * np.sin(2.1 * phi) + 1.4 * q) * 0.72 * e ** 1.5 + 0.2 * e ** 1.5 * np.sin(11.3 * phi + 2.0 * q + 1)
    rad = np.stack(np.broadcast_arrays(np.sin(phi), np.cos(phi), 0 * phi), -1)
    S = C + (L - C) * np.stack([spread, spread, np.ones_like(spread)], -1) * [1, 1, 1]
    S = S + rad * f1[..., None] + np.stack(np.broadcast_arrays(fly * 0.75, fly * 0.95, -fall + 0.5 * q * np.sin(2.3 * phi + 1)), -1)
    lace = 0.22 * np.abs(np.sin(8.5 * phi)) * _smoothstep(0.9, 1.0, q)
    S[..., 2] = S[..., 2] - lace
    t = config.fdm_pick(0.36, 0.55) + 0.12 * _smoothstep(0.94, 0.97, q) + 0.1 * _smoothstep(0.955, 0.98, np.abs(u)) * _smoothstep(0.1, 0.35, v)
    return Sheet(S, t)


# ------------------------------------------------------------------ river and bank
def bank_ops(H):
    r = lambda x, y, a, b, top, seed: ("add", Rock((x, y, H + 0.3), (a, b, 12.0), H + top, seed, n=13), 0.25)  # noqa: E731
    return [r(-8.0, 5.2, 4.2, 5.6, 2.3, 3), r(-9.3, 0.2, 2.6, 3.0, 1.9, 8), r(-4.2, 9.2, 4.0, 2.6, 2.0, 12), r(1.6, 10.4, 1.9, 1.2, 1.5, 21), r(-7.2, -5.6, 1.2, 1.0, 1.55, 33), r(-4.9, -8.6, 0.9, 0.8, 1.3, 41)]


def river(f, H, seed):
    """Current from the front right, parting round everything that stands in it and closing behind."""
    X, Y, Z = f.grid()
    k = int(round((H + 1.0 - f.lo[2]) / f.h))
    dr = (distance_transform_edt(f.d[:, :, k] > 0) * f.h)[:, :, None]
    x, y = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
    n1, n2 = Noise2(2.6, seed), Noise2(0.8, seed + 1)
    c, s = math.sin(TRAIN), -math.cos(TRAIN)
    a = -x * s + y * c + 0.55 * n1(x * 0.7, y * 0.7) + 0.9 * np.exp(-(dr / 2.0) ** 2)  # across the flow
    w = WATER + 0.1 * np.sin(a * 2.9 + 1.2 * n1(x * 0.5 + 9, y * 0.5)) + 0.05 * np.sin(a * 6.1 + 2 * n1(x, y + 5)) + 0.07 * n1(x, y + 20)
    w = w + 0.16 * np.cos(dr * 2 * math.pi / 1.25) * np.exp(-dr / 1.6) + 0.22 * np.exp(-(dr / 0.5) ** 2)
    w = w + 0.12 * np.clip(1 - (n2(x, y) / 0.5) ** 2, 0, 1) ** 2 * np.exp(-(dr / 0.9) ** 2)
    w = w * (1 - 0.6 * _smoothstep(9.8, 11.6, np.hypot(x, y)))
    f.d = np.minimum(f.d, 0.8 * (Z - H - w)).astype(np.float32)


def ground_z(f, x, y):
    """Height of the top of field f at (x, y)."""
    z = np.arange(f.lo[2], f.lo[2] + f.h * (f.n[2] - 1), f.h * 0.5)
    d = f.sample(np.stack([np.full_like(z, x), np.full_like(z, y), z], 1))
    i = np.nonzero(d < 0)[0]
    return z[i[-1]] if len(i) else f.lo[2]


def reed_ops(f):
    """Arching blades with a flat section, and cattails on their stems."""
    rng = np.random.default_rng(4)
    fp = config.fdm_pick
    ops = []
    for x, y, n, hgt, cat in ((-9.0, 5.6, 6, 7.5, 2), (-3.6, 9.6, 6, 6.6, 2), (-10.0, 0.2, 4, 4.8, 1), (1.9, 10.4, 4, 4.4, 0)):
        z = ground_z(f, x, y) - 0.3
        for i in range(n):
            a = 2 * math.pi * (i + rng.uniform(-0.3, 0.3)) / n
            o = np.array([math.cos(a), math.sin(a)])
            hh, out = hgt * rng.uniform(0.7, 1.1), rng.uniform(0.7, 1.7)
            rows = []
            for u in np.linspace(0, 1, 7):
                p = np.array([x, y]) + o * (0.35 + out * u ** 2)
                if np.hypot(*p) > 11.2:
                    p *= 11.2 / np.hypot(*p)
                hw = max(fp(0.31, 0.5), 0.85 * (1 - 0.85 * u ** 1.6))
                rows.append((*p, z + hh * (u - 0.12 * u ** 4), fp(0.32, 0.45), hw, hw))
            ops.append(("add", Loft(rows, (-o[1], o[0], 0), n=12, blade=True), 0.08))
        for i in range(cat):
            t = np.array([x + 0.7 * (i - 0.4), y - 0.5 * i, z + hgt + 1.3 - 1.4 * i])
            b = np.array([x + 0.2 * i, y, z])
            ops += [("add", tube([b, (b + t) / 2 + (0.1, 0.1, 0), t], [0.42, 0.36, 0.33]), 0.06),
                    ("add", tube([t - (0, 0, 2.3), t - (0, 0, 1.5), t - (0, 0, 0.7)], [0.55, 0.62, 0.55]), 0.04)]
    return ops


def keepsake_ops(f, H):
    """What she left behind: two small shoes side by side, a candle in its wax, a paper boat."""
    ops = []
    M = rot_matrix(0, 0, 62)
    for k in (-1, 1):
        c = np.array([-7.6, 2.9]) + (M[:2, :2] @ np.array([k * 0.62, 0.12 * k]))
        z = ground_z(f, *c)
        P = lambda *q: np.array([*c, z]) + M @ np.asarray(q, float)  # noqa: E731, B023
        ops += [("add", Loft([(*P(0, 0.85, 0.25), 0.44, 0.3, 0.4), (*P(0, 0.2, 0.22), 0.42, 0.3, 0.4), (*P(0, -0.7, 0.2), 0.5, 0.32, 0.4), (*P(0, -1.15, 0.18), 0.42, 0.24, 0.35)], (0, 0, 1), n=12), 0.0),
                ("add", Loft([(*P(0, 0.75, 0.3), 0.43, 0.55, 0.3), (*P(0, 0.2, 0.3), 0.42, 0.42, 0.3)], (0, 0, 1), n=6), 0.12),
                ("sub", Ellipsoid(P(0, 0.5, 0.92), (0.27, 0.52, 0.42), M), 0.04),
                ("add", cord([P(-0.45, -0.12, 0.35), P(0, -0.2, 0.62), P(0.45, -0.12, 0.35)], [0.14, 0.17, 0.14]), 0.03)]  # strap
    c = np.array([-5.6, 5.3])
    z = ground_z(f, *c)
    ops += [("add", Ellipsoid((*c, z), (1.05, 0.95, 0.35)), 0.15), ("add", Cone((*c, z - 0.2), (*c, z + 2.0), 0.62, 0.58), 0.12), ("sub", Ellipsoid((*c, z + 2.7), (0.42, 0.42, 0.3)), 0.05),
            ("add", tube([(*c, z + 2.2), (c[0], c[1], z + 3.0), (c[0] + 0.1, c[1] + 0.05, z + 3.7)], [0.33, 0.42, 0.3]), 0.05)]
    for a, l in ((0.4, 1.3), (2.6, 0.9), (4.4, 1.6)):  # wax run down it
        o = np.array([math.cos(a), math.sin(a), 0]) * 0.52
        ops.append(("add", cord([np.array([*c, z + 2.45]) + o, np.array([*c, z + 2.45 - l]) + o * 1.05], [0.14, 0.2]), 0.06))
    B = rot_matrix(6, -5, 38)
    Q = lambda q: np.array([*BOAT, H + WATER]) + 1.12 * (B @ np.asarray(q, float))  # noqa: E731
    ops += [("add", Hull([Q(p) for p in ((-1.0, 0, -0.5), (1.0, 0, -0.5), (-2.1, 0, 1.15), (2.1, 0, 1.15), (0, -0.95, 0.75), (0, 0.95, 0.75), (0, 0.5, -0.5), (0, -0.5, -0.5))], 0.17), 0.0),
            ("sub", Hull([Q(p) for p in ((-1.4, 0, 1.5), (1.4, 0, 1.5), (0, -0.55, 1.5), (0, 0.55, 1.5), (0, 0, config.fdm_pick(0.5, 0.85)))]), 0.03),
            ("add", Hull([Q(p) for p in ((-1.15, 0, 0.3), (1.15, 0, 0.3), (0, -0.5, 0.3), (0, 0.5, 0.3), (0, 0, 2.3))], config.fdm_pick(0.17, 0.3)), 0.03)]
    return ops


def build(seed=1550):
    global TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    f = Field((-R - 0.2, -R - 0.2, H - 0.8), (R + 0.2, R + 0.2, H + 23.6), config.vox(0.08))
    X, Y, Z = f.grid()
    new = lambda: Field(f.lo, f.lo + f.h * (f.n - 1) - 1e-6, f.h)  # noqa: E731
    f.apply_ops(bank_ops(H))
    f.d = np.maximum(f.d, np.hypot(X, Y) - (R_top - 0.7) + 0.35 * Noise3(1.3, seed + 9)(X, Y, Z * 1.6)).astype(np.float32)
    ground = new()
    ground.d = f.d.copy()
    keep = keepsake_ops(ground, H)
    f.apply_ops(reed_ops(ground))
    f.apply_ops(keep)
    del ground
    g = new()  # the woman
    arms = [arm_ops(H, s) for s in (-1, 1)]
    g.apply_ops(body_ops(H) + arms[0][0] + arms[1][0])
    f.d = np.minimum(f.d, g.d)
    river(f, H, seed)
    del g
    g = new()
    g.apply_ops(head_ops(H) + hair_ops(H))
    b = new()
    b.add(veil(H))
    b.d = gaussian_filter(np.minimum(b.d, 1.5), 0.11 / f.h)  # soft creases
    q = np.clip(0.5 + 0.5 * (b.d - g.d) / 0.2, 0, 1)
    g.d = np.where(b.d > 1.3, g.d, b.d * (1 - q) + g.d * q - 0.2 * q * (1 - q)).astype(np.float32)
    del b, q
    g.apply_ops(arms[0][1])
    f.d = np.minimum(f.d, g.d)
    del g
    f.apply_ops(arms[1][1])
    if config.FDM:
        f.d -= 0.09  # thicker all over
    r = np.hypot(X, Y)
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(r - np.where(Z < H + 2.0, R_top - 0.2, R - 0.15), f.d.shape)).astype(np.float32)
    f.fill_voids()
    f.d[np.abs(f.d) < 1e-3] = 1e-3  # no surface exactly through a grid point
    TOP = float(HEAD[2] + 2.23 * HS)
    m = f.to_manifold()
    if config.QUALITY == "print":  # merge the flat runs of voxel facets, far below print resolution
        m = m.simplify(0.008)
    base, _ = textured_base(D, "earth", seed=seed)
    out = no_specks(base + m, n=200)
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(x, 1) for x in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume()) if len(parts) > 1 else out


def measure_height(m):
    """Top of the head above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/la_llorona.py",
#  "items": [
#   {"id": "detail:la_llorona", "name": "La Llorona", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "preview": "dnd-minis/previews/detail/la_llorona.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban", "water"],
#     "features": ["candle", "child's shoes", "long hair", "paper boat", "reeds", "river", "tears", "veil", "wailing", "wet dress"],
#     "gear": ["dress", "veil"],
#     "origin": ["latin american"],
#     "pose": ["wading, head thrown back in a wail, dragging off her veil, reaching out"],
#     "race": ["la llorona"],
#     "role": ["ghost"]}}
#  ]}
# ///

"""Jiangshi, Medium, 25 mm base: the hopping corpse of Chinese folklore, a stiff revenant in the robes and
hat of a dead Qing official. It has thrown the lid off its coffin and comes down on it in one hop, feet together,
arms rigid before it, long nails reaching for the breath of the living. The paper talisman that held it still
has torn loose at the foot and curls away from its face.

Detail pass (modelled from scratch; it was a smooth column on the human kit with a string of beads for a talisman):
- Robes (`Robe`): a long court robe with a wave-and-stripe hem, blown back and ragged, under a knee-length surcoat
  with folds, a front closing with toggles, and a rank badge (a crane over waves) on chest and back.
- Sleeves: the surcoat's hang open below the elbow; the robe's end in horse-hoof cuffs over the hands.
- Head: sunken eyes and cheeks, bared teeth and fangs, a winter hat with upturned brim, fringe, finial and
  peacock feather, a three-strand queue flying up behind, a string of court beads swinging to one side.
- Base (earth): the open coffin with its quilt, the lid slid down in front of it with a longevity medallion, a
  leaning gravestone, a censer with joss sticks, a paper lantern, and the bell and coin sword of the priest who ran.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, Prim, Sphere, frame, rot_matrix, smax
from detailed.canine import _n, _smoothstep
from detailed.chuul import Cyl
from detailed.folk import Torus
from detailed.loft import Loft, curve, lock, no_specks
from detailed.loft import cord as _cord

META = {"name": "Jiangshi", "diam": 25.0, "size": "M", "height": 24.0, "color": (88, 112, 104)}
TAGS = {"category": "monster", "race": "jiangshi", "creature_type": "undead", "role": "revenant",
        "weapons": ["claws", "bite"], "gear": ["talisman", "official's hat", "robe", "court beads", "coffin", "coin sword", "bell"],
        "armor": "none",
        "features": ["long nails", "paper talisman", "queue braid", "outstretched arms", "fangs", "rank badge", "gravestone"],
        "pose": "hopping out of its coffin, feet together, arms held straight out"}
HEAD_TOP = None

SLOPE, YAW = 32.0, 6.0  # the coffin lid under its feet
# height, half width, half depth, y of the centre
UNDER = [(0.4, 3.75, 3.5, 1.5), (2.0, 3.6, 3.2, 1.15), (4.5, 3.3, 2.8, 0.75), (8.0, 2.95, 2.4, 0.3), (11.0, 2.7, 2.1, 0.1)]
COAT = [(6.4, 3.95, 3.35, 0.65), (8.5, 3.55, 2.95, 0.4), (11.0, 3.15, 2.5, 0.15), (13.5, 3.0, 2.3, 0.0), (16.0, 3.3, 2.3, 0.0),
        (17.8, 3.3, 2.05, 0.1), (18.9, 2.3, 1.6, 0.1), (19.7, 1.3, 1.25, 0.0), (20.1, 1.15, 1.15, -0.05)]


def cord(pts, rs):
    """`loft.cord`, never thinner than 1.1 mm on FDM."""
    return _cord(pts, [config.fdm_pick(r, max(r, 0.55)) for r in rs])


def seg_dist(u, v, path):
    """Distance in the plane from (u, v) to a polyline."""
    d = np.full(np.broadcast(u, v).shape, 9.0)
    for p, q in zip(path[:-1], path[1:]):
        e = np.subtract(q, p)
        t = np.clip(((u - p[0]) * e[0] + (v - p[1]) * e[1]) / (e @ e + 1e-9), 0, 1)
        d = np.minimum(d, np.hypot(u - p[0] - e[0] * t, v - p[1] - e[1] * t))
    return d


def line(u, v, path, w=0.13):
    w = config.fdm_pick(w, w * 1.45)
    return 1 - _smoothstep(w, w + 0.12, seg_dist(u, v, path))


def badge(u, v):
    """Rank badge, relief 0..1 on (u, v) in -1.65..1.65: a crane over waves under the sun, in a frame."""
    m = np.maximum(np.abs(u), np.abs(v))
    h = 0.4 * (1 - _smoothstep(1.62, 1.74, m))
    h = np.maximum(h, _smoothstep(1.28, 1.36, m) * (1 - _smoothstep(1.62, 1.74, m)))
    art = np.maximum(line(u, v, [(-0.75, 0.05), (-0.1, -0.2), (0.35, -0.05), (0.5, 0.45), (0.3, 0.8), (0.75, 0.75)], 0.15), line(u, v, [(-0.1, -0.15), (-0.55, 0.85)], 0.2))
    art = np.maximum(art, line(u, v, [(0.1, -0.1), (-0.95, 0.5)], 0.16))
    art = np.maximum(art, line(u, v, [(0.0, -0.2), (0.1, -0.75)], 0.1))
    art = np.maximum(art, 1 - _smoothstep(0.2, 0.3, np.hypot(u - 0.85, v - 0.15)))
    art = np.maximum(art, 1 - _smoothstep(0.1, 0.22, np.abs(v + 0.95 - 0.13 * np.cos(u * 6.5))))
    return np.where(m < 1.3, np.maximum(h, art), h)


class Robe(Prim):
    """Hanging garment in a local frame: an elliptical section by height (rows: z, half width, half depth, centre y),
    with folds that deepen toward a ragged hem. style 'under' has the wave hem, 'coat' the badge and closing."""

    def __init__(self, C, R, rows, style, seed, hem):
        self.C, self.R, self.style, self.hem = C, R, style, hem
        self.q = curve(rows, 80)
        rng = np.random.default_rng(seed)
        n = 13 if style == "under" else 11
        n = config.fdm_pick(n, n - 3)
        self.folds = [((i + rng.uniform(-0.3, 0.3)) * 2 * math.pi / n, rng.uniform(0.65, 1.15), rng.uniform(0.0, 0.45), rng.uniform(-0.35, 0.35)) for i in range(n)]
        self.jag = Noise3(0.75, seed + 1)
        self.pad = 0.6

    def bbox(self):
        r = np.abs(self.q[:, 1:3]).max() + 0.8
        z0, z1 = self.q[0, 0] - 0.4, self.q[-1, 0]
        P = np.array([self.C + self.R @ np.array([x, y, z]) for x in (-r, r) for y in (-r, r + 1.6) for z in (z0, z1)])
        return P.min(0), P.max(0)

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        D = [X - self.C[0], Y - self.C[1], Z - self.C[2]]
        x, y, z = (sum(self.R[i, k] * D[i] for i in range(3)) for k in range(3))
        q = self.q
        a, b, cy = (np.interp(z, q[:, 0], q[:, k]) for k in (1, 2, 3))
        y0 = y - cy
        k0 = np.hypot(x / a, y0 / b)
        k1 = np.hypot(x / a ** 2, y0 / b ** 2) + 1e-6
        d = np.where(k0 < 0.3, -0.7 * np.minimum(a, b), k0 * (k0 - 1) / k1)
        th = np.arctan2(x / a, -y0 / b)  # 0 in front
        z0, z1 = q[0, 0], q[-1, 0]
        down = np.clip((z1 - z) / (z1 - z0), 0, 1)  # 1 at the hem
        f = np.zeros_like(d)
        for t0, amp, start, drift in self.folds:
            w = np.angle(np.exp(1j * (th - t0 - drift * (1 - down))))
            wid = 0.13 + 0.05 * down
            f += amp * _smoothstep(start, 1.0, down) * (np.exp(-(w / wid) ** 2) - 0.35 * np.exp(-((np.abs(w) - 0.27) / 0.1) ** 2))
        fold = 0.62 if self.style == "under" else 0.55
        front, back = np.abs(th) < 1.2, np.abs(th) > 1.9
        h = fold * f
        near = np.abs(d) < 1.4
        rel = np.zeros_like(d)
        if self.style == "under":
            u, v = th * 3.4, z - z0
            stripes = 0.5 + 0.5 * np.cos((u + 0.75 * v) * 2 * math.pi / config.fdm_pick(0.85, 1.3))
            wave = 2.5 + 0.35 * np.abs(np.sin(u * 1.7))
            rel = np.where(v < wave, 0.16 * _smoothstep(0.35, 0.65, stripes), 0)
            rel = np.maximum(rel, 0.2 * (1 - _smoothstep(0.14, 0.27, np.abs(v - wave))))
            rel = np.maximum(rel, 0.2 * (1 - _smoothstep(0.14, 0.27, np.abs(v - wave - 0.62))) * (np.abs(np.sin(u * 1.7)) > 0.45))
        else:
            in_b = (np.abs(x) < 1.8) & (np.abs(z - 14.7) < 1.8) & (front | back)
            sgn = np.where(back, -1.0, 1.0)
            calm = (1 - _smoothstep(1.7, 2.3, np.abs(x))) * (1 - _smoothstep(1.7, 2.3, np.abs(z - 14.7))) * (front | back)
            h = h * (1 - calm)
            rel = np.where(in_b & near, 0.27 * badge(x * sgn, z - 14.7), 0)
            slit = front & (np.abs(x + 0.12) < 0.35) & (z < 12.9)
            rel = np.where(slit, -0.2 * (1 - _smoothstep(0.05, 0.2, np.abs(x + 0.12))), rel)
            rel += 0.15 * _smoothstep(0.0, 0.1, z - z0) * (1 - _smoothstep(0.55, 0.7, z - z0))
        d = d - h - rel
        hem = z0 + self.hem * (0.5 + 0.9 * self.jag(X, Y, 0 * Z)) + (1.0 * np.exp(-(th / 0.75) ** 2) if self.style == "under" else 0)
        return np.maximum(smax(0.93 * d, hem - z, config.fdm_pick(0.5, 0.9)), z - z1)


def head_ops(C, R):
    """Face, hat, talisman and feather, in the head's frame."""
    P = lambda *q: C + R @ np.asarray(q, float)  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(*q), rad, R if rr is None else R @ rr)  # noqa: E731
    rf, fp = config.r_feature, config.fdm_pick
    ops = [("add", E((0, 0.1, 0.55), (1.6, 1.85, 1.7)), 0.0), ("add", E((0, -0.65, -0.75), (1.2, 1.15, 1.35)), 0.5), ("add", E((0, -1.15, -1.75), (0.72, 0.68, 0.5)), 0.3)]
    for s in (-1, 1):
        ops += [("add", E((s * 0.98, -1.2, -0.25), (0.5, 0.5, 0.34), rot_matrix(0, s * 20, 0)), 0.2),
                ("sub", E((s * 1.18, -1.15, -1.05), (0.36, 0.55, 0.5)), 0.25),
                ("sub", E((s * 0.62, -1.78, 0.28), (0.56, 0.55, 0.48)), 0.12), ("add", Sphere(P(s * 0.62, -1.45, 0.26), 0.4), 0.02),
                ("add", _cord([P(s * 0.18, -1.82, 0.5), P(s * 0.7, -1.82, 0.88), P(s * 1.3, -1.3, 0.8)], [0.22, 0.27, 0.2]), 0.1),
                ("add", E((s * 1.62, 0.1, 0.0), (0.27, 0.5, 0.72), rot_matrix(12, 0, s * 20)), 0.1), ("sub", E((s * 1.86, -0.05, 0.05), (0.14, 0.25, 0.4)), 0.05)]
    ops += [("add", Cone(P(0, -1.65, 0.5), P(0, -2.1, -0.3), fp(0.25, 0.42), fp(0.36, 0.5)), 0.12), ("sub", E((0, -1.8, -1.22), (0.82, 0.8, 0.5)), 0.08)]
    for x in fp((-0.18, 0.18), ()):
        ops.append(("add", Cone(P(x, -1.72, -0.75), P(x, -1.75, -1.12), 0.2, 0.17), 0.02))
    for x in fp((-0.4, 0.0, 0.4), ()):
        ops.append(("add", Cone(P(x, -1.55, -1.75), P(x, -1.6, -1.42), 0.2, 0.16), 0.02))
    for s in (-1, 1):
        ops.append(("add", Cone(P(s * 0.46, -1.62, -0.8), P(s * 0.44, -1.72, -1.6), fp(0.28, 0.45), fp(0.22, 0.4)), 0.03))
    # winter hat, set back on the skull
    Q, W = P(0, 0.05, 1.05), R @ rot_matrix(-6, 0, 0)
    q = lambda *v: Q + W @ np.asarray(v, float)  # noqa: E731
    ops += [("add", Cyl(q(0, 0, 0), q(0, 0, 0.5), 1.95, 2.05), 0.05), ("add", Cyl(q(0, 0, 0.3), q(0, 0, 1.75), 2.0, 2.62), 0.1),
            ("sub", Cyl(q(0, 0, 1.15), q(0, 0, 2.3), fp(1.72, 1.35), fp(1.9, 1.45)), 0.05), ("add", Torus(q(0, 0, 1.75), W[:, 2], fp(2.4, 2.3), fp(0.3, 0.5)), 0.05),
            ("add", Ellipsoid(q(0, 0, 0.8), (1.95, 1.95, 1.65), W), 0.05)]
    n = fp(16, 10)
    for i in range(n):  # fur nap round the brim, silk fringe over the crown
        a = 2 * math.pi * i / n
        o = np.array([math.sin(a), -math.cos(a)])
        ops.append(("add", _cord([q(*(o * 0.35), 2.5), q(*(o * 1.2), 2.25), q(*(o * 1.85), 1.4)], [fp(0.2, 0.3), fp(0.24, 0.34), fp(0.2, 0.3)]), 0.05))
        a += math.pi / n
        o = np.array([math.sin(a), -math.cos(a)])
        ops.append(("sub", _cord([q(*(o * 2.28), 0.45), q(*(o * 2.78), 1.5)], [0.13, 0.15]), 0.08))
    ops += [("add", Cyl(q(0, 0, 2.3), q(0, 0, 2.75), 0.7, 0.55), 0.08), ("add", Sphere(q(0, 0, 3.1), 0.55), 0.06), ("add", Cone(q(0, 0, 3.4), q(0, 0, 4.1), 0.4, rf(0.28)), 0.05)]
    # peacock feather from the finial, out over the brim and down behind
    ff = fp(0.34, 0.5)
    ft = Loft([(*q(0.1, 0.3, 2.45), ff, 0.45, 0.45), (*q(0.5, 2.0, 2.5), ff, 0.5, 0.5), (*q(0.9, 3.6, 1.8), ff, 0.66, 0.66), (*q(1.2, 4.7, 0.6), ff, 0.95, 0.95), (*q(1.35, 5.2, -0.6), ff, 0.55, 0.55)], W[:, 0], blade=True, strand=fp(0.2, 0.0))
    ops.append(("add", ft, 0.08))
    c, _t, U, S, _r = ft.at(0.74)
    for s in (-1, 1):
        ops.append(("add", Torus(c + S * s * (ff + 0.05), S, 0.42, fp(0.13, 0.2)), 0.03))
    # talisman, pasted on the brim, torn loose below
    tal = Loft([(*P(-0.62, -2.62, 2.75), fp(0.31, 0.48), 0.78, 0.78), (*P(-0.62, -2.68, 1.6), fp(0.31, 0.48), 0.78, 0.78), (*P(-0.68, -2.62, 0.5), fp(0.31, 0.48), 0.78, 0.78), (*P(-0.95, -2.95, -0.7), fp(0.31, 0.48), 0.78, 0.78),
                (*P(-1.45, -3.7, -1.6), fp(0.31, 0.48), 0.76, 0.76), (*P(-2.0, -4.6, -1.8), fp(0.29, 0.45), 0.7, 0.7)], R @ np.array([1.0, 0, 0]), blade=True)
    ops.append(("add", tal, 0.03))
    g = fp(0.13, 0.19)
    def on(t, u):
        c, _T, U, S, r = tal.at(t)
        S = S if S @ (R @ np.array([0, -1.0, 0])) > 0 else -S
        return c + U * u + S * (r[0] * 1.4 - 0.02)
    for path in ([(0.07, -0.42), (0.07, 0.42)], [(0.16, -0.42), (0.21, 0.0), (0.16, 0.42)], [(0.07, 0.0), (0.36, 0.0)], [(0.36, 0.42), (0.36, -0.42), (0.47, -0.42), (0.47, 0.42), (0.36, 0.42)],
                 [(0.47, 0.0), (0.56, 0.42), (0.64, -0.42), (0.72, 0.42), (0.8, -0.35)]):
        for p0, p1 in zip(path, path[1:]):
            ops.append(("add", Cone(on(*p0), on(*p1), g), 0.02))
    return ops


def arm_ops(P, R, s):
    """Rigid arm: surcoat sleeve, court-robe sleeve, horse-hoof cuff, hand with long nails."""
    rf, fp = config.r_feature, config.fdm_pick
    up = R @ np.array([0, 0, 1.0])
    lift = 0.35 if s > 0 else 0.0
    sh, el, wr = (np.array(q, float) for q in ((s * 2.95, 0.2, 17.35), (s * 3.3, -3.3, 17.7 + lift), (s * 2.95, -5.65, 18.1 + lift)))
    ops = [("add", Ellipsoid(P(*sh), (1.4, 1.5, 1.45), R), 1.0)]
    m = (sh + el) / 2
    ops.append(("add", Loft([(*P(*(sh + (0, 0.3, 0))), 1.35, 1.35, 1.5), (*P(*(m + (0, 0, 0.05))), 1.35, 1.3, 1.9), (*P(*el), 1.45, 1.3, 2.7), (*P(*(el + (0, -1.0, 0.15))), 1.5, 1.3, 3.1)], up, cap=0.15), 0.4))
    f = _n(wr - el)
    e2 = el + f * 1.2
    ops.append(("sub", Loft([(*P(*(e2 - f * 1.4 - (0, 0, 0.5))), 0.5, 0.5, 1.2), (*P(*(e2 + f * 0.9 - (0, 0, 0.3))), fp(0.88, 0.6), 0.85, fp(2.25, 1.95))], up, cap=0.2), 0.08))
    for o in (-1, 1):  # folds hanging from the top of the arm, with grooves between them
        for i, y in enumerate((-0.7, 0.35, 1.4, 2.45)):
            q = [P(*(el + (o * 0.95, y + 0.2, 0.65))), P(*(el + (o * 1.42, y, -0.3))), P(*(el + (o * 1.3, y - 0.45, -1.75 + 0.33 * i)))]
            ops.append(("add", _cord(q, [0.16, 0.34, 0.26]), 0.4))
            ops.append(("sub", _cord([p + R @ np.array([o * 0.12, 0.52, 0]) for p in q], [0.1, 0.24, 0.16]), 0.3))
    ops.append(("add", cord([P(*(el - f * 1.0)), P(*((el + wr) / 2)), P(*wr)], [1.0, 1.02, 0.92]), 0.05))
    u, v, w = frame(R @ f)
    for t in np.arange(1.6, 2.4, fp(0.5, 0.75)):
        ops.append(("add", Torus(P(*(el + f * t)), w, 0.9, fp(0.17, 0.24)), 0.1))
    # cuff flared over the back of the hand
    ops.append(("add", Loft([(*P(*(wr - f * 0.6 + (0, 0, 0.25))), 1.0, 0.85, 1.0), (*P(*(wr + f * 0.4 + (0, 0, 0.35))), 1.2, 0.85, 0.75), (*P(*(wr + f * 1.05 + (0, 0, 0.55))), 1.12, 0.6, 0.35)], up, cap=0.3), 0.1))
    ops.append(("add", Torus(P(*(wr - f * 0.55)), w, 1.02, fp(0.2, 0.28)), 0.06))
    # hand
    H = wr + f * 1.35 - (0, 0, 0.12)
    side = np.array([1.0, 0, 0])
    ops.append(("add", Ellipsoid(P(*H), (0.95, 1.1, 0.48), R), 0.12))
    for i, k in enumerate((-1.5, -0.5, 0.5, 1.5)):
        L = (1.5, 1.85, 1.8, 1.35)[i if s > 0 else 3 - i]
        a = H + f * 0.75 + side * k * fp(0.47, 0.6)
        d = _n(f + side * k * fp(0.17, 0.21))
        b = a + d * L * 0.55 + (0, 0, 0.28)
        c = a + d * L * 1.05 + (0, 0, 0.02)
        ops.append(("add", cord([P(*a), P(*b), P(*c)], [0.36, 0.36, 0.33]), 0.06))
        ops.append(("add", Sphere(P(*b), fp(0.4, 0.6)), 0.05))
        ops.append(("add", _cord([P(*(c + d * 0.05 + (0, 0, 0.08))), P(*(c + d * 0.85 + (0, 0, -0.12))), P(*(c + d * 1.4 + (0, 0, -0.7)))], [fp(0.31, 0.5), fp(0.31, 0.5), fp(0.3, 0.48)]), 0.03))
    a = H - side * s * 0.8 - f * 0.1
    b = a + (-s * 0.45, -0.85, -0.45)
    ops.append(("add", cord([P(*a), P(*b)], [0.4, 0.34]), 0.1))
    ops.append(("add", cord([P(*b), P(*(b + (-s * 0.1, -0.7, -0.35))), P(*(b + (0, -1.1, -0.9)))], [0.3, 0.3, rf(0.22)]), 0.03))
    return ops


def braid_ops(P):
    """Queue flying up behind: three strands plaited along a curve, a tie and a tassel."""
    fp = config.fdm_pick
    q = curve([P(0, 1.5, 20.2), P(-0.4, 2.6, 18.9), P(-1.0, 4.3, 18.3), P(-1.7, 6.0, 19.0), P(-2.0, 6.9, 20.9), P(-1.7, 6.7, 22.9)], 90)
    T = np.gradient(q, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]
    S = np.cross(T, (0.25, 0.7, 0.7))
    S /= np.linalg.norm(S, axis=1)[:, None]
    U = np.cross(S, T)
    taper = 1 - 0.3 * s / s[-1]
    ops = [("add", _cord(q[::9], [fp(0.4, 0.46)] * len(q[::9])), 0.0)]
    for k in range(3):
        ph = 2 * math.pi * (s / 2.3 + k / 3)
        c = q + S * (fp(0.45, 0.52) * taper * np.cos(ph))[:, None] + U * (0.27 * np.sin(2 * ph))[:, None]
        ops.append(("add", _cord(c[::3], list((fp(0.36, 0.44) * taper)[::3])), 0.04))
    e, t = q[-1], T[-1]
    ops += [("add", Torus(e, t, 0.36, fp(0.22, 0.3)), 0.05)]
    v = S[-1]
    tip = e + t * 2.3 + U[-1] * 0.7
    ops.append(("add", _cord([e, e + t * 0.9, e + t * 1.7 + U[-1] * 0.25, tip], [0.36, 0.62, 0.55, config.fdm_pick(0.32, 0.5)]), 0.08))
    for a in np.linspace(0, 2 * math.pi, 7)[:config.fdm_pick(6, 0)]:
        o = v * math.cos(a) + U[-1] * math.sin(a)
        ops.append(("sub", _cord([e + t * 0.45 + o * 0.62, e + t * 1.1 + o * 0.72, e + t * 1.7 + U[-1] * 0.25 + o * 0.66], [0.1, 0.14, 0.1]), 0.06))
    return ops


def boots_ops(L):
    """Thick-soled court boots, toes down the slope of the lid; L maps the lid's frame (z = 0 on top) to the world."""
    c, R = L
    P = lambda *q: c + R @ np.asarray(q, float)  # noqa: E731
    ops = []
    for s in (-1, 1):
        x = s * 1.12
        ops += [("add", Loft([(*P(x, 1.5, 0.35), 0.85, 0.35, 0.5), (*P(x, 0.0, 0.35), 0.85, 0.35, 0.5), (*P(x * 1.05, -1.7, 0.35), 0.98, 0.35, 0.5), (*P(x * 1.05, -2.8, 0.5), 0.6, 0.3, 0.5)], R[:, 2], cap=0.6), 0.0),
                ("add", Loft([(*P(x, 1.4, 0.9), 0.8, 0.9, 0.5), (*P(x, 0.0, 0.9), 0.8, 0.95, 0.5), (*P(x * 1.05, -1.5, 0.85), 0.88, 0.6, 0.4), (*P(x * 1.05, -2.6, 0.95), 0.5, 0.35, 0.3)], R[:, 2], cap=0.6), 0.06),
                ("add", cord([P(x, 0.7, 1.0), P(x, 0.9 + 1.4, 3.6)], [0.95, 1.1]), 0.35),
                ("add", _cord([P(x, -2.7, 1.25), P(x, -1.6, 1.5), P(x, -0.7, 2.0)], [0.16, 0.2, 0.16]), 0.08)]
    return ops


def shou_ops(P, n, r0):
    """Round longevity character on a plane: P maps (u, v, w), w off the plane."""
    g = config.fdm_pick(0.17, 0.26)
    ring = [P(r0 * math.cos(a), r0 * math.sin(a), 0) for a in np.linspace(0, 2 * math.pi, 25)]
    ops = [("add", _cord(ring, [g * 1.15] * 25), 0.02)]
    k = r0 * 0.72
    paths = [[(0, k), (0, -k)], [(-k * 0.6, k * 0.62), (k * 0.6, k * 0.62)], [(-k, 0.12 * k), (k, 0.12 * k)], [(-k * 0.85, 0.12 * k), (-k * 0.85, -0.45 * k), (-0.35 * k, -0.45 * k), (-0.35 * k, -0.85 * k)],
             [(k * 0.85, 0.12 * k), (k * 0.85, -0.45 * k), (0.35 * k, -0.45 * k), (0.35 * k, -0.85 * k)]]
    for p in paths:
        ops += [("add", Cone(P(*a, 0), P(*b, 0), g), 0.02) for a, b in zip(p, p[1:])]
    return ops


def coffin_ops(H, L, seed):
    """Open coffin behind the figure and its lid sliding down in front, with the earth thrown up round them."""
    fp = config.fdm_pick
    M = rot_matrix(0, 0, YAW)
    C = np.array([0.0, 5.7, H])
    P = lambda *q: C + M @ np.asarray(q, float)  # noqa: E731
    n = Noise3(1.1, seed)
    ops = [("add", Box(P(0, 0, 1.9), (7.0, 2.65, 2.3), 0.25, M), 0.0), ("add", Box(P(0, 0, 0.5), (7.3, 2.95, 0.75), 0.2, M), 0.1), ("add", Box(P(0, 0, 3.85), (7.25, 2.9, 0.35), 0.15, M), 0.08)]
    for s in (-1, 1):  # raised end boards
        ops += [("add", Box(P(s * 7.05, 0, 2.2), (0.5, 3.05, 2.65), 0.25, M), 0.05), ("add", Cyl(P(s * 6.6, 0, 4.0), P(s * 7.5, 0, 4.0), 1.9, 1.9), 0.15)]
        N = M @ rot_matrix(0, 0, 90 * s)
        ops += shou_ops(lambda u, v, w, s=s, N=N: P(s * 7.58, 0, 2.9) + N @ np.array([u, -w, v]), None, 1.55)
    ops.append(("sub", Box(P(0, 0, 4.4), (6.2, fp(1.9, 1.62), 2.9), 0.3, M), 0.1))
    for y in (-0.95, 0.35, 1.45):  # burial quilt, dented where it lay
        ops.append(("add", cord([P(x, y + 0.35 * math.sin(x * 1.1 + y), 1.55 + 0.25 * math.cos(x * 0.9 + 2 * y)) for x in np.linspace(-5.4, 5.4, 9)], [0.85, 0.75, 0.6, 0.7, 0.55, 0.65, 0.75, 0.6, 0.8]), 0.35))
    ops.append(("add", muscle_pillow(P, M), 0.15))
    for x in np.linspace(-5.4, 5.4, 5):  # panels and studs on the far side
        ops.append(("add", Box(P(x, 2.72, 2.2), (fp(0.22, 0.35), 0.2, 1.3), 0.08, M), 0.05))
    for x in np.linspace(-4.05, 4.05, 4):
        ops.append(("add", Torus(P(x, 2.65, 2.2), M[:, 1], 0.62, fp(0.2, 0.28)), 0.03))
    c, R = L
    Q = lambda *q: c + R @ np.asarray(q, float)  # noqa: E731
    ops += [("add", Box(Q(0, 0, -0.75), (7.3, 3.2, 0.65), 0.15, R), 0.05), ("add", Loft([(*Q(-7.0, 0, -0.5), 2.7, 0.5, 0.5), (*Q(0, 0, -0.5), 2.7, 0.5, 0.5), (*Q(7.0, 0, -0.5), 2.7, 0.5, 0.5)], R[:, 2], cap=0.2), 0.2)]
    for s in (-1, 1):
        ops += [("add", Box(Q(s * 6.6, 0, -0.45), (0.5, 3.25, 0.65), 0.15, R), 0.05)]
        ops += shou_ops(lambda u, v, w, s=s: Q(s * 4.35 + u, v - 0.1, 0.0), None, 1.45)
        for y in (-2.4, 0, 2.4):
            ops.append(("add", Sphere(Q(s * 6.6, y, 0.15), fp(0.36, 0.5)), 0.03))
    for y, x0, x1 in ((-1.9, -6.0, 6.0), (1.7, -6.0, 6.0)):  # board joints, and splits where it landed
        ops.append(("sub", _cord([Q(x, y, 0.42) for x in np.linspace(x0, x1, 7)], [0.16] * 7), 0.05))
    for pts in ([(-1.9, -1.0), (-2.5, -1.7), (-2.3, -2.4), (-2.9, -3.3)], [(1.9, -0.6), (2.5, -1.4), (2.2, -2.3), (2.7, -3.3)], [(0.0, -2.6), (0.2, -3.3)]):
        ops.append(("sub", _cord([Q(x, y, 0.1) for x, y in pts], [0.2, 0.27, 0.27, 0.33][:len(pts)]), 0.04))
    rng = np.random.default_rng(seed + 9)
    for _ in range(14):  # grain of the lid
        x, y = rng.uniform(-5.6, 2.0), rng.uniform(-2.8, 2.8)
        ops.append(("sub", _cord([Q(x + u, y + 0.1 * math.sin(2 * u + x), 0.22 + 0.1 * (1 - (y / 3) ** 2)) for u in np.linspace(0, rng.uniform(1.8, 3.8), 5)], [0.06, 0.12, 0.12, 0.12, 0.06]), 0.03))
    # thrown earth, also filling the wedge under the lid
    for x, y, a, b, h in ((-7.6, 1.0, 2.2, 2.6, 1.6), (7.8, 1.4, 2.0, 2.4, 1.7), (-4.0, 0.8, 3.2, 1.8, 1.9), (0.0, 0.8, 3.6, 1.8, 1.9), (4.2, 0.9, 3.2, 1.8, 1.9), (-5.2, -3.4, 2.6, 1.2, 0.9), (3.6, -3.0, 2.6, 1.1, 0.8), (-3.4, 9.2, 3.4, 1.0, 0.9), (3.0, 9.6, 3.6, 0.9, 1.0)):
        ops.append(("add", Lumpy(Ellipsoid((x, y, H), (a, b, h)), n), 0.25))
    rng = np.random.default_rng(seed)
    for _ in range(16):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(8.8, 10.9)
        k = rng.uniform(0.4, 0.75)
        ops.append(("add", Box((r * math.cos(a), r * math.sin(a), H + 0.15), (k, k * 0.8, k * 0.7), 0.15, rot_matrix(*rng.uniform(0, 90, 3))), 0.1))
    return ops


def muscle_pillow(P, M):
    return Ellipsoid(P(-5.0, 0, 1.9), (0.95, 1.7, 0.8), M)


class Lumpy(Prim):
    """Prim roughened by noise."""
    pad = 0.5

    def __init__(self, p, n):
        self.p, self.n = p, n

    def bbox(self):
        return self.p.bbox()

    def __call__(self, X, Y, Z):
        return self.p(X, Y, Z) - 0.28 * self.n(X, Y, Z) - config.fdm_pick(0.2, 0.1) * self.n(2.7 * X, 2.7 * Y, 2.7 * Z)


def coin(c, n, r, t):
    """Cash coin with a square hole."""
    u, v, w = frame(n)
    M = np.stack([u, v, w], 1)
    return [("add", Cyl(c - w * 0.75, c + w * t, r, r), 0.0), ("add", Torus(c + w * t * 0.8, w, r - 0.14, config.fdm_pick(0.15, 0.24)), 0.02),
            ("sub", Box(c + w * t, (0.2, 0.2, t * 0.8), 0.0, M), 0.0)]


def props(H):
    """Gravestone, censer, lantern, and the priest's bell and coin sword."""
    fp, rf = config.fdm_pick, config.r_feature
    # gravestone, leaning, carved with two columns of writing
    c, R = np.array([8.1, -4.7, H]), rot_matrix(6, 7, 24)
    P = lambda *q: c + R @ np.asarray(q, float)  # noqa: E731
    ops = [("add", Box(P(0, 0, 0.3), (2.2, 1.15, 0.85), 0.2, R), 0.0), ("add", Box(P(0, 0, 3.7), (1.65, fp(0.6, 0.7), 3.5), 0.15, R), 0.05), ("add", Cyl(P(0, -0.6, 7.0), P(0, 0.6, 7.0), 1.65, 1.65), 0.05)]
    ops.append(("add", Lumpy(Ellipsoid((8.2, -4.4, H), (2.7, 1.9, 0.8)), Noise3(1.0, 5)), 0.2))
    for s in (-1, 1):
        ops.append(("add", _cord([P(s * 1.4, -0.62, z) for z in (1.4, 4.2, 7.0)], [fp(0.16, 0.24)] * 3), 0.03))
    ops.append(("add", _cord([P(1.4 * math.cos(a), -0.62, 7.0 + 1.4 * math.sin(a)) for a in np.linspace(0, math.pi, 13)], [fp(0.16, 0.24)] * 13), 0.03))
    ops += shou_ops(lambda u, v, w: P(u, -0.62, 7.05 + v), None, 0.82)
    glyphs = ([(-1, 0.9, 1, 0.9), (0, 1, 0, -1), (-1, 0, 1, 0), (-0.9, -1, 0.9, -1)], [(-1, 1, -1, -1), (-1, 1, 1, 1), (1, 1, 1, -1), (-1, 0, 1, 0), (-1, -1, 1, -1)], [(0, 1, 0, 0), (-1, 0.4, 1, 0.4), (0, 0.3, -1, -1), (0, 0.3, 1, -1)])
    for i, g in enumerate(glyphs):
        k = fp(0.62, 0.75)
        z = 5.35 - i * 1.65
        for a, b, e, d in g:
            ops.append(("sub", Cone(P(a * k, -0.68, z + b * k), P(e * k, -0.68, z + d * k), fp(0.18, 0.31)), 0.02))
    ops.append(("sub", _cord([P(-1.8, 0.66, 6.2), P(-0.6, 0.68, 5.2), P(-0.2, 0.68, 4.0), P(0.9, 0.68, 3.2), P(1.8, 0.66, 3.0)], [0.22, 0.18, 0.2, 0.17, 0.2]), 0.03))
    for x, y, h, k in ((-1.6, 0.5, 2.6, 0.5), (1.5, 0.6, 7.7, 0.55), (-1.5, -0.6, 7.9, 0.4), (0.5, 0.75, 6.6, 0.45)):
        ops.append(("sub", Sphere(P(x, y, h), k), 0.1))
    # censer with three joss sticks
    c = np.array([-3.6, -8.3, H])
    z = lambda h: c + (0, 0, h)  # noqa: E731
    ops += [("add", Ellipsoid(z(1.65), (1.6, 1.6, 1.15)), 0.0), ("add", Cyl(z(1.9), z(2.6), 1.3, 1.5), 0.15), ("add", Torus(z(2.6), (0, 0, 1.0), 1.35, 0.28), 0.05), ("sub", Cyl(z(2.35), z(3.2), fp(0.92, 0.6), fp(0.92, 0.6)), 0.04), ("add", Torus(z(1.65), (0, 0, 1.0), 1.58, fp(0.16, 0.24)), 0.05)]
    for i in range(3):
        a = 2 * math.pi * i / 3 - math.pi / 2
        o = np.array([math.cos(a), math.sin(a), 0])
        ops.append(("add", cord([z(1.0) + o * 1.0, z(0.5) + o * 1.45, z(-0.2) + o * 1.4], [0.55, 0.45, 0.42]), 0.12))
    for s in (-1, 1):
        ops.append(("add", cord([z(2.4) + (s * 1.35, 0, 0), z(2.9) + (s * 2.0, 0, 0), z(3.4) + (s * 1.75, 0, 0)], [0.36, 0.36, 0.33]), 0.08))
    for x, y, h, tx, ty in ((-0.5, 0.2, 5.2, -0.5, 0.1), (0.1, -0.3, 5.7, 0.05, -0.2), (0.5, 0.35, 4.4, 0.55, 0.2)):
        ops.append(("add", Cone(z(2.0) + (x, y, 0), z(h) + (x + tx, y + ty, 0), fp(0.38, 0.52)), 0.08))
        ops.append(("add", Sphere(z(h) + (x + tx, y + ty, 0), fp(0.45, 0.55)), 0.05))
    # paper lantern on its side, ribbed
    c, ax = np.array([-8.4, -4.4, H + 1.75]), _n((0.45, 0.9, 0.08))
    u, v, w = frame(ax)
    M = np.stack([u, v, w], 1)
    ops += [("add", Ellipsoid(c, (1.95, 1.95, 1.9), M), 0.0)]
    for t in np.arange(-1.35, 1.4, fp(0.45, 0.68)):
        ops.append(("add", Torus(c + w * t, w, 1.93 * math.sqrt(1 - (t / 1.92) ** 2), fp(0.15, 0.24)), 0.04))
    for s in (-1, 1):
        ops.append(("add", Cyl(c + w * s * 1.6, c + w * s * 2.15, 0.95, 0.85), 0.05))
    ops.append(("add", cord([c - w * 2.1, c - w * 2.7 - (0, 0, 0.8), c - w * 3.4 + (0.5, 0, -1.45)], [0.4, 0.42, 0.55]), 0.08))
    # coin sword: cash strung edge over edge on a grip
    a, b = np.array([-0.6, -6.0, H + 0.55]), np.array([6.0, -9.0, H + 0.55])
    d = _n(b - a)
    n = np.array([-d[1], d[0], 0.0])
    ops.append(("add", Cone(a, b, config.r_haft(0.42)), 0.0))
    for i in range(6):
        ops += coin(a + d * (0.3 + 0.82 * i) + (0, 0, 0.18 + 0.07 * (i % 2)), _n((d[0] * -0.12, d[1] * -0.12, 1.0)), fp(0.72, 0.85), fp(0.32, 0.5))
    g = a + d * 5.3
    ops.append(("add", cord([g - n * 1.35, g + (0, 0, 0.15), g + n * 1.35], [0.45, 0.42, 0.45]), 0.06))
    for t in (5.8, 6.25, 6.7):
        ops.append(("add", Torus(a + d * t, d, 0.42, 0.2), 0.04))
    ops.append(("add", Sphere(b, 0.6), 0.05))
    # hand bell, dropped mouth down on its side
    c, ax = np.array([1.2, -9.7, H + 0.95]), _n((-0.75, 0.25, 0.22))
    ops += [("add", Cone(c - ax * 0.9, c + ax * 0.6, 1.15, 0.75), 0.0), ("sub", Cone(c - ax * 2.6, c - ax * 0.7, fp(0.85, 0.6), fp(0.35, 0.25)), 0.04), ("add", Torus(c - ax * 1.1, ax, 1.08, fp(0.2, 0.3)), 0.04), ("add", Cone(c + ax * 1.2, c + ax * 2.6, config.r_haft(0.4)), 0.08), ("add", Sphere(c + ax * 2.7, 0.55), 0.05)]
    # grave money and cash strewn about
    for x, y, nx, ny in ((-6.4, -7.6, 0.2, 0.1), (3.0, -5.2, -0.1, 0.2), (4.4, -4.6, 0.1, -0.2), (-1.6, -5.0, 0.15, 0.1), (-5.0, -5.6, -0.2, 0.1), (7.2, -8.0, 0.1, 0.1), (-9.6, 3.4, 0.2, 0.2), (0.4, -7.6, -0.2, 0.1)):
        ops += coin(np.array([x, y, H + 0.32]), _n((nx, ny, 1.0)), fp(0.8, 0.95), fp(0.34, 0.5))
    return ops


def bead_ops(f, P, R):
    """String of court beads laid on the surcoat, swung to its left by the hop."""
    pts = []
    for u in np.linspace(0, 1, 200):
        a = 2 * math.pi * u
        x = 2.3 * np.sign(math.sin(a)) * abs(math.sin(a)) ** 0.8 + 0.2 * (1 - math.cos(a))
        z = 15.4 + 3.7 * math.cos(a)
        q = f.surface_point(P(x, 0.0, z), R @ np.array([0, -1.0, 0]), t_max=4.2)
        pts.append(q)
    pts = [q for q in pts if q is not None]
    ops, last, i = [], None, 0
    out = R @ np.array([0, -1.0, 0.0])
    gap = config.fdm_pick(0.72, 0.95)
    for q in pts:
        if last is None or np.linalg.norm(q - last) >= gap:
            r = config.fdm_pick(0.36, 0.46) + (0.17 if i % 9 == 4 else 0)
            ops.append(("add", Sphere(q + out * 0.1, r), 0.04))
            last, i = q, i + 1
    return ops


def build(seed=2828):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    f = Field((-12.3, -12.6, H - 0.9), (12.3, 12.3, H + 32.0), config.vox(0.085))
    L = (np.array([0.0, -0.1, H + 2.95]), rot_matrix(SLOPE, 0, YAW))
    f.apply_ops(coffin_ops(H, L, seed) + props(H))
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - 11.9, f.d.shape)).astype(np.float32)
    # the figure, leaning into its leap
    C, R = np.array([0.0, 0.55, H + 3.1]), rot_matrix(3.5, 0, 0)
    P = lambda *q: C + R @ np.asarray(q, float)  # noqa: E731
    ops = boots_ops(L)
    ops += [("add", Robe(C, R, UNDER, "under", seed + 1, 0.55), 0.05), ("add", Robe(C, R, COAT, "coat", seed + 2, 0.3), config.fdm_pick(0.3, 0.6))]
    for s in (-1, 1):
        ops += arm_ops(P, R, s)
    for z in (12.2, 10.6, 9.0):  # toggles
        ops.append(("add", _cord([P(-0.75, -2.45 - (12.2 - z) * 0.12, z), P(0.5, -2.45 - (12.2 - z) * 0.12, z)], [config.fdm_pick(0.27, 0.36), config.fdm_pick(0.3, 0.4)]), 0.05))
    ops += [("add", Cone(P(0, 0.0, 19.4), P(0, -0.3, 21.4), 1.0, 0.95), 0.1), ("add", Torus(P(0, -0.05, 20.05), R[:, 2], 1.1, 0.3), 0.06)]
    f.apply_ops(ops)
    f.apply_ops(bead_ops(f, P, R))
    Ch, Rh = P(0, -0.75, 22.3), R @ rot_matrix(-4, 0, 7)
    f.apply_ops(head_ops(Ch, Rh) + braid_ops(P))
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d -= config.fdm_pick(0.03, 0.125)  # grow the thin parts to the print minimum
    f.fill_voids()
    HEAD_TOP = float((Ch + Rh @ np.array([0, 0.1, 2.25]))[2] - H)
    m = f.to_manifold()
    if config.QUALITY == "print":  # merge the flat runs of voxel facets, far below print resolution
        m = m.simplify(0.006)
    base, _ = textured_base(D, "earth", seed=seed)
    out = no_specks(base + m, n=2500)  # also fills the pocket sealed between the earth and the base
    parts = out.decompose()
    return max(parts, key=lambda q: q.volume()) if len(parts) > 1 else out


def measure_height(m):
    """Crown of the head above the base top (hat excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/jiangshi.py",
#  "items": [
#   {"id": "detail:jiangshi", "name": "Jiangshi", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/jiangshi.jpg", "hp_note": "Undead", "engraved": "Undead",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["tomb"],
#     "features": ["fangs", "gravestone", "long nails", "outstretched arms", "paper talisman", "queue braid", "rank badge"],
#     "gear": ["bell", "coffin", "coin sword", "court beads", "official's hat", "robe", "talisman"],
#     "origin": ["chinese"],
#     "pose": ["hopping out of its coffin, feet together, arms held straight out"],
#     "race": ["jiangshi"],
#     "role": ["revenant"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///

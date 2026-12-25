"""Twig Blight, Small, 25 mm base: a hateful little tree-man tearing its roots out of the forest floor, one twig claw
raised to strike and the other reaching out.

Detail pass:
- Build: one gnarled trunk with a pinched waist and single branches for limbs, with knotted joints. It was a bundle of
  strands, all of one thickness, in which nothing stood out.
- Bark (`Bark`): furrows that follow each limb and twist round it, with cross cracks and knots.
- Face: slanted hollow eyes under heavy brows, and a split maw full of splinters, with a beard of rootlets.
- Crown: forking branches with snapped side twigs; shelf fungi and a creeper on the body.
- Hands and feet: long, jointed twig fingers; roots that fork and dive into the soil.
- Base: earth heaped up round the roots, toadstools, fallen leaves, a broken stump and stones.

Engraved with the name and hit points. Conventions: millimetres, Z up, faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Displace, Ellipsoid, Field, Func, Noise3, OpList, Sphere, rot_matrix, smax
from detailed.undead import HardUnion, Tube, spline

META = {"name": "Twig Blight", "diam": 25.0, "size": "S", "height": 23.7, "color": (138, 112, 82)}
TAGS = {"category": "monster", "race": "twig blight", "creature_type": "plant", "role": "ambusher",
        "weapons": ["claws"], "gear": ["toadstools", "leaves", "tree stump"], "armor": "none",
        "features": ["claws", "twigs", "bark", "root feet"], "pose": "lunging, one claw raised"}
FIG_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / (np.linalg.norm(v) + 1e-12)


def _limb(pts, rs, n=5):
    Q = np.array(spline([np.asarray(p, float) for p in pts], n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


class Bark(Func):
    """A branch through pts with radii rs, its bark furrowed along the branch: `n` ridges round it that twist by
    `twist` radians a millimetre, wander, and are broken by cross cracks. knots: (place 0..1, angle, size)."""

    def __init__(self, pts, rs, seed, n=7, twist=0.12, amp=0.2, knots=()):
        P = np.array(spline([np.asarray(p, float) for p in pts], 12))
        s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
        self.s = np.linspace(0, s[-1], max(8, int(s[-1] / 0.12)))
        self.P = np.stack([np.interp(self.s, s, P[:, i]) for i in range(3)], 1)
        k = np.linspace(0, 1, len(P))
        self.r = np.interp(self.s, s, np.interp(k, np.linspace(0, 1, len(rs)), rs))
        ker = np.hanning(9)
        self.r = np.convolve(np.pad(self.r, 4, mode="edge"), ker / ker.sum(), mode="valid")
        T = np.gradient(self.P, axis=0)
        self.T = T / np.linalg.norm(T, axis=1, keepdims=True)
        U = [_n(np.cross(self.T[0], (0.31, 0.95, 0.02)))]
        for t in self.T[1:]:
            U.append(_n(U[-1] - t * (U[-1] @ t)))
        self.U = np.array(U)
        self.S = np.cross(self.T, self.U)
        self.tree = cKDTree(self.P)
        self.n, self.tw, self.amp = n, twist, amp * config.fdm_pick(1.0, 0.8)
        self.nz, self.n2 = Noise3(1.3, seed), Noise3(0.55, seed + 1)
        self.knots = knots
        m = self.r.max() + amp + 0.45
        super().__init__(self._d, self.P.min(0) - m, self.P.max(0) + m)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        Q = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        dist, j = self.tree.query(Q)
        d = dist - self.r[j]
        m = np.abs(d) < 1.0
        if m.any():
            q, i = Q[m], j[m]
            v = q - self.P[i]
            phi = np.arctan2(np.einsum("ij,ij->i", v, self.S[i]), np.einsum("ij,ij->i", v, self.U[i]))
            s, r = self.s[i], self.r[i]
            a, b = self.nz(*q.T), self.n2(*q.T)
            th = 0.5 * self.n * (phi + self.tw * s) + 1.1 * a
            fur = 1 - np.abs(np.sin(th))  # 1 in a furrow
            # cross cracks, staggered from ridge to ridge
            cr = np.clip(1 - np.abs(np.sin(1.5 * s + 2.4 * np.floor(th / np.pi) + 1.2 * b)) / 0.16, 0, 1)
            am = self.amp * np.clip(r / 0.9, 0.35, 1.25)
            x = d[m] + am * (fur ** 1.6 * 1.15 - 0.3) + 0.35 * am * cr * (1 - fur) + 0.10 * am * b
            for t, ang, size in self.knots:  # a raised ring round a sunken heart
                dp = (phi - ang + np.pi) % (2 * np.pi) - np.pi
                e = np.sqrt(((s - t * self.s[-1]) * 0.8) ** 2 + (dp * r) ** 2) / size
                x -= 0.34 * size * np.exp(-((e - 0.85) / 0.33) ** 2) - 0.35 * size * np.exp(-(e / 0.42) ** 2)
            d[m] = x
        return d.reshape(X.shape) * 0.8


def _twig(ops, a, d, ln, r, rng, fork=0, k=0.08, bend=0.35):
    """Crooked twig from a along d, kinked at its nodes and drawn to a point; fork: how often it branches."""
    rt = config.fdm_pick(0.29, 0.54)
    r = max(r, rt)
    d = _n(d)
    pts, p, e = [a], np.asarray(a, float), d
    n = 3
    for i in range(n):
        e = _n(e + rng.normal(0, bend * 0.5, 3))
        p = p + e * ln / n
        pts.append(p)
    ops.add(_limb(pts, [r, r * 0.86, max(r * 0.68, rt), rt], 4), k)
    ops.add(Sphere(pts[1], r * 1.06), 0.08)
    if fork:
        for sg, j in ((1, 1), (-1, 2))[:fork]:
            side = _n(np.cross(d, rng.normal(0, 1, 3)))
            _twig(ops, pts[j], _n(d + side * 0.95), ln * 0.52, r * 0.74, rng, 0, 0.08)
    return pts


class Leaf(Func):
    """Pointed leaf blade from p along d (its upper face towards up): bowed, cupped along the midrib, with a raised
    rib and side veins cut into the blade."""

    def __init__(self, p, d, up, ln, wide=0.3):
        p, d = np.asarray(p, float), _n(d)
        n = _n(np.asarray(up, float) - d * (np.asarray(up, float) @ d))
        s = np.cross(d, n)
        th = config.fdm_pick(0.36, 0.56)

        def fn(X, Y, Z):
            v = [X - p[0], Y - p[1], Z - p[2]]
            a, b, t = (v[0] * e[0] + v[1] * e[1] + v[2] * e[2] for e in (s, n, d))
            u = np.clip(t / ln, 0, 1)
            w = ln * wide * (np.sin(np.pi * u ** 0.8) ** 0.8 + 0.12 * (1 - u))
            aa = np.abs(a)
            mid = ln * (0.05 * np.sin(np.pi * u) - 0.09 * u * u) + 0.22 * aa
            vein = 0.07 * np.clip(1 - np.abs(np.sin((t - 0.9 * aa) * 4.6 / ln ** 0.5)) / 0.35, 0, 1) * (aa > 0.12)
            rib = 0.13 * np.exp(-(aa / 0.14) ** 2)
            face = np.abs(b - mid) - th + (vein - rib) * (b > mid)
            edge = np.maximum(aa - w, np.maximum(-t - 0.3, t - ln))
            return smax(face, edge, 0.12) * 0.8
        super().__init__(fn, np.minimum(p, p + d * ln) - ln * 0.45 - 0.5, np.maximum(p, p + d * ln) + ln * 0.45 + 0.5)


def _leaf(ops, p, d, up, ln):
    ops.add(Leaf(p, d, up, ln * 1.45), 0.05)


def _claw(ops, wrist, fwd, palm, rng, curl):
    """Hand of four long jointed twig fingers and a thumb, spread from a knotted wrist."""
    fwd = _n(fwd)
    palm = _n(palm - fwd * (palm @ fwd))
    side = np.cross(palm, fwd)
    ops.add(Ellipsoid(wrist + fwd * 0.35, (0.8, 0.8, 0.8)), 0.15)
    rt = config.fdm_pick(0.28, 0.54)
    for a, ln in ((-0.62, 3.6), (-0.2, 4.4), (0.22, 4.4), (0.64, 3.6), (1.45, 2.6)):
        d = _n(fwd * math.cos(a) + side * math.sin(a) - palm * (0.12 if a < 1 else -0.35))
        p0 = wrist + fwd * 0.4 + side * a * 0.55
        p1 = p0 + d * ln * 0.42 - palm * 0.12
        d2 = _n(d + palm * curl * 0.75 + rng.normal(0, 0.08, 3))
        p2 = p1 + d2 * ln * 0.34
        d3 = _n(d2 + palm * curl)
        p3 = p2 + d3 * ln * 0.34
        r = config.fdm_pick(0.42, 0.56)
        ops.add(HardUnion([_limb([p0, p1], [r * 1.05, r * 0.9], 2), _limb([p1, p2], [r * 0.92, r * 0.74], 2), _limb([p2, (p2 + p3) / 2 + d2 * 0.08, p3], [r * 0.76, r * 0.62, rt], 3)]), 0.1)
        ops.add(Sphere(p1, r * 1.16), 0.06)
        ops.add(Sphere(p2, r * 0.95), 0.06)


def _roots(ops, ankle, out, rng, H, seed, blocked=()):
    """Foot: the leg flares into five roots that arch, fork and dive into the soil."""
    for i, a in enumerate((-72, -34, 4, 44, 96, 178)):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        d = np.array([out[0] * c - out[1] * s, out[0] * s + out[1] * c, 0.0])
        ln = (4.3 if abs(a) < 80 else 3.2) * rng.uniform(0.85, 1.1)
        w = np.array([-d[1], d[0], 0]) * rng.uniform(-0.5, 0.5)
        end = ankle + d * ln + w
        end[:2] *= min(1.0, 10.7 / np.linalg.norm(end[:2]))
        end[2] = H - 0.05
        mid = ankle + d * ln * 0.52 + w * 0.2
        mid[2] = H + 1.35
        ops.add(Bark([ankle + (0, 0, 0.15), ankle + d * 1.0 + (0, 0, 0.25), mid, end], [0.85, 0.72, 0.55, 0.36], seed + i, n=4, amp=0.12), 0.18)
        e2 = mid + _n(d + np.array([-d[1], d[0], 0]) * (0.9 if i % 2 else -0.9)) * ln * 0.45
        e2[2] = H - 0.05
        ops.add(_limb([mid, (mid + e2) / 2 + (0, 0, 0.12), e2], [0.42, 0.38, config.fdm_pick(0.33, 0.54)], 4), 0.1)


def _head(f, c, rng, seed):
    M = rot_matrix(-9, -5, -5)
    L = lambda x, y, z: c + M @ np.array([x, y, z], float)  # noqa: E731
    E = lambda x, y, z, r, Q=None: Ellipsoid(L(x, y, z), r, M if Q is None else M @ Q)  # noqa: E731
    ops = OpList()
    ops.add(Bark([L(0, 0.7, -2.1), L(0, 0.35, -0.9), L(0, 0.1, 0.4), L(0, 0.35, 1.7), L(0.1, 0.6, 2.4)], [1.05, 1.6, 1.85, 1.45, 0.8], seed + 40, n=9, twist=0.05, amp=0.24), 0.3)
    ops.add(E(0, -0.85, -2.05, (1.05, 1.0, 0.62)), 0.3)  # chin
    for sx in (-1, 1):
        ops.add(E(sx * 1.05, -0.95, -0.55, (0.72, 0.7, 0.62)), 0.25)  # cheeks
    f.apply_ops(ops.ops)
    # brow: two short, knotted ridges that meet in a scowl, then cheekbones
    ops = OpList()
    for sx in (-1, 1):
        ops.add(Bark([L(sx * 0.1, -1.75, 0.62), L(sx * 0.85, -1.72, 1.12), L(sx * 1.6, -1.15, 1.7), L(sx * 2.05, -0.75, 2.35)], [0.42, 0.52, 0.42, 0.32], seed + 50 + sx, n=4, amp=0.10), 0.12)
        ops.add(_limb([L(sx * 0.5, -1.72, -0.42), L(sx * 1.15, -1.5, -0.3), L(sx * 1.7, -0.9, 0.1)], [0.36, 0.5, 0.42]), 0.25)
    f.apply_ops(ops.ops)
    ops = OpList()
    for sx in (-1, 1):  # eyes: slanted hollows, narrow at the nose
        ops.sub(HardUnion([E(sx * x, -1.95, z, (0.34, 1.05, h)) for x, z, h in ((0.48, 0.12, 0.2), (0.78, 0.26, 0.32), (1.08, 0.44, 0.36), (1.32, 0.62, 0.26))]), 0.05)
    # maw: a split from cheek to cheek, turned up at the corners
    ops.sub(HardUnion([E(x, -2.0, -1.32 + 0.36 * x * x, (0.36, 1.45, 0.68 - 0.26 * x * x)) for x in np.linspace(-1.2, 1.2, 9)]), 0.05)
    rt = config.fdm_pick(0.17, 0.4)
    for x, up in ((-0.8, 1), (-0.38, -1), (0.32, 1), (0.85, 1)):  # splinters, some up, some down
        z, y = -1.32 + 0.36 * x * x, -1.55 + 0.28 * x * x
        ops.add(_limb([L(x, y, z + 0.8 * up), L(x * 0.96, y - 0.1, z + 0.02 * up)], [0.3, rt], 2), 0.04)
    for x, ln in ((-0.8, 0.9), (-0.1, 1.5), (0.7, 1.2)):  # beard of rootlets
        ops.add(_limb([L(x, -1.1, -2.55), L(x * 1.2, -1.35, -2.65 - ln * 0.5), L(x * 1.1 + 0.15, -1.3, -2.4 - ln)], [0.38, 0.34, config.fdm_pick(0.29, 0.52)], 4), 0.1)
    # crown
    for x, y, d, ln, r, fk in ((-0.85, 0.2, (-0.75, 0.15, 1.0), 4.9, 0.6, 2), (0.85, 0.3, (0.55, 0.3, 1.0), 5.2, 0.62, 2), (0.1, 0.5, (-0.05, 0.35, 1.0), 4.6, 0.62, 1),
                               (-1.2, 0.9, (-1.0, 0.7, 0.45), 4.0, 0.48, 1), (1.25, 0.9, (1.0, 0.75, 0.4), 3.8, 0.48, 1)):
        _twig(ops, L(x, y, 1.3), M @ np.array(d), ln, r, rng, fk, 0.2)
    f.apply_ops(ops.ops)


def _shelf(ops, p, out, r):
    """Bracket fungus: a half disc with a rolled rim and a growth ring."""
    out = _n(np.asarray(out, float) * (1, 1, 0))
    q = p + out * r * 0.35
    ops.add(Ellipsoid(q, (r, r, config.fdm_pick(0.36, 0.52))), 0.08)
    ops.sub(Ellipsoid(q + (0, 0, 0.62), (r * 0.78, r * 0.78, 0.38)), 0.1)
    ops.add(Ellipsoid(q - out * 0.2 + (0, 0, 0.12), (r * 0.5, r * 0.5, 0.26)), 0.06)


def _soil(H, R_top, seed, feet):
    nz, fine, clod = Noise3(2.4, seed + 5), Noise3(0.5, seed + 6), Noise3(1.0, seed + 7)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        h = 0.36 + 0.18 * nz(X, Y, Z * 0) + 0.05 * fine(X, Y, Z * 0)
        for (x, y) in feet:  # earth heaved up in a broken ring round each foot
            r = np.sqrt((X - x) ** 2 + (Y - y) ** 2)
            h = h + (0.05 + 0.6 * np.clip(clod(X, Y, Z * 0) + 0.1, 0, 1)) * np.exp(-((r - 2.9) / 0.9) ** 2)
        return (Z - H - h * np.clip((R_top - 0.25 - np.sqrt(X * X + Y * Y)) / 1.1, 0, 1) ** 0.6) * 0.7
    return Func(fn, (-R_top, -R_top, H - 0.5), (R_top, R_top, H + 2.2))


def _forest(ops, H, seed, rng):
    # broken stump with rings and a splintered edge
    c = np.array([-5.6, 6.0, H])
    nz = Noise3(0.9, seed + 11)

    def stump(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = X - c[0], Y - c[1], Z - c[2]
        r, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        n = nz(X, Y, Z * 0.5)
        flare = 1.0 * np.exp(-z / 0.8) * (0.55 + 0.45 * np.cos(5 * a + 0.6))
        side = r - 2.0 - flare + 0.22 * (1 - np.abs(np.sin(6.5 * a + 0.8 * n))) ** 1.5
        top = 2.3 + 0.55 * x + 0.12 * n + 0.07 * np.sin(9 * r) + 0.9 * np.clip((r - 0.95) / 0.35, 0, 1) * np.clip(np.sin(5 * a + 1.0) - 0.1, 0, 1)
        return smax(side, z - top, 0.08) * 0.65
    ops.add(Func(stump, c - (3.6, 3.6, 0.4), c + (3.6, 3.6, 5.2)), 0.08)
    for x, y, h, r, t in ((6.9, -5.6, 2.3, 1.15, 0.12), (8.2, -4.1, 1.5, 0.8, -0.1), (5.7, -7.2, 1.3, 0.72, 0.2)):  # toadstools
        a, b = np.array([x, y, H + 0.1]), np.array([x + t * 2, y + t, H + h])
        ops.add(_limb([a, (a + b) / 2 + (t, 0, 0), b], [0.52, 0.4, 0.42], 4), 0.12)
        M = rot_matrix(6, 22 * t * 5, 0)
        ops.add(Ellipsoid(b + (0, 0, 0.1), (r, r, r * 0.62), M), 0.05)
        ops.sub(Ellipsoid(b + (0, 0, -r * 0.66), (r * 0.9, r * 0.9, r * 0.58), M), 0.06)
        ops.add(_limb([a, b], [0.5, 0.42], 2), 0.06)
        for k in range(6):
            v = M @ _n(np.array([math.cos(k * 1.9), math.sin(k * 1.9), 0.75 + 0.5 * (k % 2)]))
            ops.add(Sphere(b + (0, 0, 0.1) + v * np.array([r, r, r * 0.62]) * 1.0, config.fdm_pick(0.16, 0.4)), 0.05)
    for x, y, yaw, ln in ((-1.0, -8.8, 20, 2.0), (-4.2, -7.6, 140, 1.8), (1.6, -6.6, 250, 1.8), (8.4, 1.2, 60, 1.9), (1.2, 8.6, 200, 2.0), (-9.4, 0.6, 100, 1.7)):
        a = math.radians(yaw)
        _leaf(ops, np.array([x, y, H + 0.5]), (math.cos(a), math.sin(a), 0.05), (0.15, 0.1, 1.0), ln)
    for x, y, q in ((-7.4, -5.6, 0.8), (-8.3, -4.5, 0.5), (4.6, 8.2, 0.75), (6.9, 6.6, 0.5)):
        ops.add(Ellipsoid((x, y, H + 0.55), (q * 1.25, q, q * 0.8), rot_matrix(6, 0, x * 25)), 0.06)


def build(seed=71):
    global FIG_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    f = Field((-R - 0.2, -R - 0.2, H - 0.7), (R + 0.2, R + 0.2, H + 26.5), config.vox(0.093))
    rng = np.random.default_rng(seed)
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    ops = OpList()
    # trunk: broad hips, pinched waist, barrel chest, bent forward
    ops.add(Bark([V(0.1, 1.0, 5.9), V(0, 0.9, 7.4), V(0, 0.8, 9.2), V(0, 0.0, 11.4), V(0, -0.9, 13.2), V(0, -1.9, 14.6)], [1.2, 1.65, 1.25, 1.95, 1.75, 1.0], seed, n=10, twist=0.16, amp=0.27,
                 knots=((0.62, 2.0, 0.75), (0.3, -1.0, 0.55))), 0.0)
    ops.add(Sphere(V(0.05, 0.95, 6.5), 1.45), 0.3)  # a sound core where the bark ends
    leg = dict(n=6, amp=0.2)
    ops.add(Bark([V(-0.8, 0.9, 6.9), V(-2.2, -0.9, 6.2), V(-3.2, -2.5, 4.9)], [1.2, 1.1, 0.95], seed + 2, **leg), 0.45)
    ops.add(Bark([V(-3.2, -2.5, 4.9), V(-3.5, -2.3, 3.1), V(-3.4, -1.5, 1.1)], [0.95, 0.75, 0.9], seed + 3, knots=((0.1, 0.4, 0.5),), **leg), 0.25)
    ops.add(Bark([V(0.8, 1.0, 6.9), V(2.3, 0.7, 6.0), V(3.5, 0.6, 4.6)], [1.2, 1.1, 0.92], seed + 4, **leg), 0.45)
    ops.add(Bark([V(3.5, 0.6, 4.6), V(3.8, 1.8, 3.0), V(4.2, 3.2, 1.1)], [0.92, 0.74, 0.9], seed + 5, **leg), 0.25)
    # arms
    ops.add(Bark([V(-1.2, -0.7, 12.9), V(-3.2, -1.2, 12.5), V(-5.1, -1.9, 10.9)], [1.05, 0.88, 0.76], seed + 6, n=6, amp=0.18), 0.4)
    ops.add(Bark([V(-5.1, -1.9, 10.9), V(-5.5, -3.4, 10.5), V(-5.0, -4.9, 11.0)], [0.78, 0.68, 0.7], seed + 7, n=5, amp=0.16), 0.22)
    ops.add(Bark([V(1.2, -0.5, 13.0), V(3.4, -0.2, 13.2), V(5.4, 0.6, 14.0)], [1.05, 0.88, 0.76], seed + 8, n=6, amp=0.18), 0.4)
    ops.add(Bark([V(5.4, 0.6, 14.0), V(6.3, 0.2, 15.8), V(6.4, -0.9, 17.6)], [0.78, 0.68, 0.7], seed + 9, n=5, amp=0.16), 0.22)
    for p, r in ((V(-3.2, -2.6, 5.0), 1.05), (V(3.6, 0.6, 4.7), 1.02), (V(-5.2, -1.9, 10.8), 0.88), (V(5.5, 0.65, 14.0), 0.88)):  # knotted joints
        ops.add(Displace(Sphere(p, r), lambda X, Y, Z: 0.16 * Noise3(0.7, seed + 12)(X, Y, Z), 0.18), 0.2)
    _roots(ops, V(-3.4, -1.5, 1.0), _n((-0.45, -0.9, 0)), rng, H, seed + 20)
    _roots(ops, V(4.2, 3.2, 1.0), _n((0.8, 0.35, 0)), rng, H, seed + 30)
    _claw(ops, V(-5.0, -4.9, 11.0), np.array([-0.05, -1.0, 0.22]), np.array([0.1, -0.2, -1.0]), rng, 0.62)
    _claw(ops, V(6.4, -0.9, 17.6), np.array([-0.1, -0.5, 1.0]), np.array([-0.25, -1.0, -0.2]), rng, 0.62)
    # side twigs: snapped and living, at the shoulders, elbows, hips and knees
    for p, d, ln, r, fk in ((V(-1.9, 0.2, 13.6), (-0.7, 0.7, 0.9), 3.4, 0.46, 1), (V(1.8, 0.4, 13.8), (0.4, 0.9, 0.8), 3.4, 0.46, 1), (V(-5.3, -1.6, 11.0), (-0.9, 0.9, 0.2), 2.3, 0.4, 0),
                            (V(5.7, 0.8, 13.8), (0.8, 0.8, -0.3), 2.2, 0.4, 0), (V(-3.6, -2.7, 5.1), (-0.8, -0.7, 0.45), 1.7, 0.4, 0), (V(3.9, 0.3, 4.9), (0.9, -0.7, 0.4), 1.8, 0.4, 0),
                            (V(0.3, 2.2, 8.2), (0.2, 1.0, 0.45), 2.4, 0.44, 1), (V(0.2, 1.6, 11.6), (-0.3, 1.0, 0.6), 2.6, 0.46, 1)):
        _twig(ops, p - _n(d) * 0.5, d, ln, r, rng, fk, 0.18)
    # creeper winding up the trunk
    cr = []
    for t in np.linspace(0, 1, 15):
        z = 6.6 + 7.0 * t
        cy = np.interp(z, [6, 9, 11.4, 13.4], [1.0, 0.8, 0.0, -1.1])
        rr = np.interp(z, [6, 7.4, 9.2, 11.4, 13.2], [1.6, 1.85, 1.5, 2.12, 1.95])
        a = -1.2 + 7.2 * t
        cr.append(V(rr * math.cos(a), cy + rr * math.sin(a), z))
    ops.add(_limb(cr, [0.36, 0.38, 0.34, config.fdm_pick(0.3, 0.5)], 4), 0.06)
    f.apply_ops(ops.ops)
    _head(f, V(0, -2.9, 16.5), rng, seed)
    ops = OpList()
    for o, z, r in (((-0.9, 0.55, 0), 11.2, 0.95), ((-0.75, 0.75, 0), 9.9, 0.7), ((0.95, 0.6, 0), 7.3, 0.85)):  # shelf fungi
        hit = f.surface_point(V(0, 0.4, z), _n(o), 4.0)
        if hit is not None:
            _shelf(ops, hit, o, r)
    ops.add(_soil(H, R_top, seed, ((-3.6, -1.7), (4.4, 3.4))), 0.10)
    _forest(ops, H, seed, rng)
    f.apply_ops(ops.ops)
    f.d -= config.fdm_pick(0.05, 0.12)  # grow thin edges over the minimum feature
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.where(Z < H + 1.0, np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2)), f.d).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R - 0.05)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    out = base + f.to_manifold()
    FIG_TOP = out.bounding_box()[5] - H
    return out


def measure_height(m):
    return FIG_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/twig_blight.py",
#  "items": [
#   {"id": "detail:twig_blight", "name": "Twig Blight", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 23.7, "preview": "dnd-minis/previews/detail/twig_blight.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "environment": ["forest"],
#     "features": ["bark", "claws", "root feet", "twigs"],
#     "gear": ["leaves", "toadstools", "tree stump"],
#     "pose": ["lunging, one claw raised"],
#     "race": ["twig blight"],
#     "role": ["ambusher"],
#     "weapons": ["claws"]}}
#  ]}
# ///

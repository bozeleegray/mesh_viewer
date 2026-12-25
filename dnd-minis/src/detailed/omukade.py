"""Omukade, Medium, 25 mm base: the giant centipede of Japanese folklore, wound round Mount Mikami above Lake Biwa,
where it preyed on the dragon folk until Fujiwara no Hidesato shot it with an arrow wetted with his spit.

Detail pass: a jointed animal on a mountain in place of a stack of discs round a boulder.
- Pose: the tail lies at the foot of the mountain; the body winds up the slope on its own feet, crosses behind the
  summit and rears over it, legs fanned, head bent down towards the lake.
- Body: built in the frame of its own spine (`_trunk`): overlapping back plates with a raised hind lip, a keel,
  furrows and a spine at each hind corner, over soft flanks and belly plates.
- Legs: a jointed pair to every segment, each foot set on the slope; the last pair trails long.
- Head: ridged shield, bulging eyes, ringed antennae swept back, mandibles, and two sickle-shaped venom claws.
- The hero's arrow, with three vanes, stands in a plate of the neck (larger than the mountain's scale, to print).

Base: the mountain is one height field (`_Land`) with gullies, rock ledges and a flight of steps. At its foot are
a torii, wind-bent pines and the arched Seta bridge over the lake: they give the scale.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import gaussian_filter1d
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Ellipsoid, Field, Func, Noise2, Noise3, OpList, Sphere, rot_matrix, smax, smin
from detailed.giant_centipede import _limb, _n, _step
from detailed.undead import HardUnion, Tube, spline

META = {"name": "Omukade", "diam": 25.0, "size": "M", "height": 18.7, "color": (150, 70, 50)}
TAGS = {"category": "monster", "race": "omukade", "creature_type": "monstrosity", "role": "giant centipede",
        "weapons": ["bite", "venom claws"], "gear": [], "armor": "none",
        "features": ["giant centipede", "carapace", "armoured segments", "many legs", "venomous forcipules", "antennae",
                     "arrow wound", "mountain", "pines", "torii", "bridge", "lake"],
        "pose": "wound round a mountain, reared over the summit"}
HEAD_TOP = None
SEG = 1.7      # length of one body segment
SUMMIT = 9.6   # height of the mountain above the base top
WATER = 0.42   # lake level above the base top
STAIR_X = -0.4
BRIDGE = (-0.6, -9.35, 4.9, 0.85)  # centre x, y, half span, half width


class _Land:
    """Mountain, shore and lake as heights above the base top."""

    def __init__(self, R_top, seed):
        self.R = R_top - 0.25
        self.n1, self.n2, self.n3 = Noise2(3.0, seed), Noise2(0.95, seed + 1), Noise2(0.42, seed + 2)

    def cone(self, x, y):
        r = np.sqrt(x * x + y * y + 0.5)
        return SUMMIT * np.clip(1.03 - r / 10.2, 0.0, 1.0) ** 1.25 + 0.55

    def ground(self, x, y):
        r, t = np.sqrt(x * x + y * y), np.arctan2(y, x)
        c = self.cone(x, y)
        m = _step(0.6, 2.2, c)
        rib = np.abs(np.sin(4.5 * t + 1.1 * self.n1(x, y) + 0.25 * r))  # ravines running down between sharp ridges
        h = c + m * (0.55 * (0.5 - rib ** 0.8) * _step(0.8, 3.0, r) + 0.24 * self.n2(x, y))
        led = h / 0.8 + 0.5 * self.n1(x + 7, y)  # rock ledges
        h = h + m * 0.17 * np.sin(2 * np.pi * led) + 0.07 * self.n3(x, y)
        # steps from the torii up to the first coil
        w = _step(0.95, 0.7, np.abs(x - STAIR_X)) * _step(-4.4, -4.8, y) * _step(-8.2, -7.9, y)
        q = (y + 8.2) / 0.62
        st = self.cone(0 * x + STAIR_X, -8.2 + 0.62 * (np.floor(q) + _step(0.0, 0.22, q - np.floor(q)))) + 0.05
        h = h * (1 - w) + st * w
        shore = y + 8.1 + 0.55 * np.sin(0.8 * x + 1.0) + 0.5 * self.n1(x, y + 5) - 0.02 * x * x
        h = h * _step(-0.5, 0.75, shore) + 0.12 * _step(0.75, -0.5, shore)
        return h * _step(self.R + 0.25, self.R - 0.9, r) ** 0.7

    def water(self, x, y):
        r = np.sqrt(x * x + y * y)
        u = 0.35 * x + y
        w = 0.24 * (1 - np.abs(np.sin(2.1 * u + 0.8 * np.sin(1.1 * x) + 0.6 * self.n1(x, y)))) ** 1.5 + 0.03 * self.n2(x, y)
        return (WATER + w) * _step(self.R + 0.25, self.R - 0.8, r) ** 0.5 * (y < -4.5)

    def top(self, x, y):
        return np.maximum(self.ground(x, y), self.water(x, y))

    def at(self, x, y):
        return float(self.top(np.array([float(x)]), np.array([float(y)]))[0])

    def normal(self, x, y, e=0.3):
        a = lambda u, v: float(self.cone(np.array([u]), np.array([v]))[0])  # noqa: E731
        return _n([(a(x - e, y) - a(x + e, y)) / (2 * e), (a(x, y - e) - a(x, y + e)) / (2 * e), 1.0])


class _Spine:
    """The body's centre line with its frames, sampled every 0.12 mm; tail first."""

    def __init__(self, H, land):
        P, U = [], []
        for t in np.linspace(0, 1, 26):  # up the mountain
            a, r = math.radians(-34 + 478 * t), 8.75 - 5.75 * t ** 0.93
            x, y = r * math.cos(a), r * math.sin(a)
            n = land.normal(x, y)
            z = float(land.cone(np.array([x]), np.array([y]))[0])
            P.append(np.array([x, y, z]) + n * (1.05 + 0.15 * t))
            U.append(n)
        for p, u in (((-0.9, 2.95, 9.0), (0.2, 0.9, 0.5)), ((-1.75, 2.3, 10.8), (0.0, 1, 0.25)), ((-1.3, 1.9, 13.1), (0.05, 1, 0.1)),
                     ((0.1, 1.55, 15.3), (0.05, 1, 0.15)), ((0.75, 0.3, 17.4), (0, 0.8, 0.6)), ((0.5, -1.9, 18.3), (0, 0.1, 1))):
            P.append(np.array(p, float))
            U.append(_n(u))
        n = len(P)
        Q = np.array(spline([p + (0, 0, H) for p in P], 24))
        k = np.linspace(0, n - 1, len(Q))
        U = np.stack([np.interp(k, np.arange(n), [u[i] for u in U]) for i in range(3)], 1)
        s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))])
        self.L = s[-1]
        self.s = np.arange(0, self.L, 0.12)
        self.P = np.stack([np.interp(self.s, s, Q[:, i]) for i in range(3)], 1)
        self.P = gaussian_filter1d(self.P, 9, axis=0, mode="nearest")  # evens out the turn from the slope into the rear
        T = np.gradient(self.P, axis=0)
        self.T = T / np.linalg.norm(T, axis=1, keepdims=True)
        U = np.stack([np.interp(self.s, s, U[:, i]) for i in range(3)], 1)
        U = gaussian_filter1d(U, 12, axis=0, mode="nearest")
        U -= self.T * np.einsum("ij,ij->i", U, self.T)[:, None]
        self.U = U / np.linalg.norm(U, axis=1, keepdims=True)
        self.S = np.cross(self.T, self.U)
        self.n = int(self.L / SEG)

    def w(self, s):
        """Half-width: narrow at the tail, full from the middle on, a little slimmer at the neck."""
        t = np.asarray(s, float) / self.L
        return 1.1 + 0.6 * _step(0.0, 0.45, t) - 0.18 * _step(0.9, 1.0, t)

    def at(self, s):
        i = int(np.clip(round(s / 0.12), 0, len(self.s) - 1))
        return self.P[i], self.T[i], self.U[i], self.S[i]


def _trunk(f, sp, seed):
    """Lays the trunk into the field f: every voxel near the spine is measured in the spine's own frame, and the
    plates are cut from that frame's length (s), width (a) and height (b)."""
    tree = cKDTree(sp.P)
    q = 8  # coarse blocks first, so that only voxels near the body are searched
    cs = [f.lo[i] + f.h * (np.arange(0, f.n[i], q) + q / 2) for i in range(3)]
    G = np.stack(np.meshgrid(*cs, indexing="ij"), -1)
    near = tree.query(G.reshape(-1, 3), distance_upper_bound=3.0 + f.h * q)[0].reshape(G.shape[:3]) < 1e6
    idx = np.nonzero(np.repeat(np.repeat(np.repeat(near, q, 0), q, 1), q, 2)[:f.n[0], :f.n[1], :f.n[2]])
    X = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    _, j = tree.query(X, workers=-1)
    v = X - sp.P[j]
    along = np.einsum("ij,ij->i", v, sp.T[j])
    s = sp.s[j] + along
    a, b = np.einsum("ij,ij->i", v, sp.S[j]), np.einsum("ij,ij->i", v, sp.U[j])
    w, aa = sp.w(s), np.abs(a)
    nz = Noise3(0.5, seed)(X[:, 0], X[:, 1], X[:, 2])
    ph = (s / SEG) % 1.0  # 0 at the hind edge of a plate, 1 at its front edge
    mid = _step(0.08, 0.25, ph) * _step(1.0, 0.85, ph)
    pinch = 0.09 * np.cos(2 * np.pi * ph)
    cw, ch = w * 0.76 - pinch, w * 0.52
    core = (np.sqrt((aa / cw) ** 2 + (b / ch) ** 2) - 1) * np.minimum(cw, ch) * 0.9
    # belly plates: gently domed shields, a groove at every joint and one down the middle
    bot = w * (0.62 - 0.1 * (aa / (0.55 * w)) ** 2) - 0.05 * np.exp(-(a / 0.13) ** 2) - 0.2 * np.exp(-(np.minimum(ph, 1 - ph) * SEG / 0.13) ** 2)
    belly = smax(smax(-b - bot, aa - w * 0.55, 0.25), b, 0.1)
    # back plates: a bowed slab, its hind lip lifted over the next plate, hind corners drawn out into spines
    lift = 0.38 * (1 - ph) ** 1.5 * _step(0.0, 0.16, ph)
    wide = w * (0.87 + 0.15 * _step(0.0, 0.17, ph) * _step(1.0, 0.55, ph)) + config.fdm_pick(0.26, 0.06) * _step(0.0, 0.17, ph) * _step(0.5, 0.17, ph)
    top = w * 0.60 * (1 - 0.5 * (aa / w) ** 2.2) + lift
    top = top + mid * (0.13 * np.exp(-(a / 0.17) ** 2) - 0.11 * np.exp(-((aa - 0.42 * w) / 0.13) ** 2) - 0.02 * nz)  # keel, furrows, pitting
    rim = 0.08 * np.exp(-((aa - wide + 0.17) / 0.12) ** 2)  # raised side margin
    th = config.fdm_pick(0.82, 1.2)
    plate = smax(smax(b - top - rim, top - lift - th - b, 0.08), aa - wide, 0.16)
    d = smin(np.minimum(plate, belly), core, 0.1) * 0.8
    cap = np.where(s < 0.3, 0.3 - s, np.where(s > sp.L - 0.2, s - sp.L + 0.2, -9.0))
    cap = np.where((j == 0) & (along < 0), -along, cap)
    f.d[idx] = np.minimum(f.d[idx], smax(d, cap, 0.3)).astype(np.float32)


def _leg(ops, P, r, claw):
    """Jointed leg through the points P (hip, knee, ankle, toe): three podomeres that swell and pinch, and a claw."""
    rt = config.fdm_pick(0.31, 0.54)
    rs = [r, r * 0.88, r * 0.74, rt]
    segs = []
    for p, q, r0, r1 in zip(P[:-1], P[1:], rs[:-1], rs[1:]):
        r0, r1 = max(r0, rt), max(r1, rt)
        segs.append(_limb([p, p + (q - p) * 0.42, q], [r0 * 0.88, (0.6 * r0 + 0.4 * r1) * 1.18, r1 * 0.94], 3))
    segs.append(_limb([P[-1], P[-1] + claw], [rt, config.fdm_pick(0.27, 0.54)], 2))
    ops.add(HardUnion(segs), 0.06)


def _legs(ops, sp, H, land):
    R = land.R - 0.35
    for i in range(1, sp.n):
        s = (i + 0.5) * SEG
        if s > sp.L - 1.5:
            break
        p, t, u, sd = sp.at(s)
        w = float(sp.w(s))
        up = p[2] - H - float(land.cone(p[:1], p[1:2])[0])  # height of the body over the slope
        for sx in (-1, 1):
            side = sd * sx
            root = p + side * w * 0.68 - u * 0.26 * w
            wave = math.sin(i * 1.05 + (1.0 if sx > 0 else 0.0))
            r = 0.4 + 0.05 * _step(0.0, 0.4, s / sp.L)
            if up < 2.4:  # walking on the mountain
                ln = 0.85 + 0.2 * _step(0.0, 0.4, s / sp.L)
                hill = float(side[:2] @ p[:2]) < 0  # the uphill leg lies flatter and reaches further
                toe = p + side * (w + (1.8 if hill else 1.45) * ln) + t * (0.42 * wave - 0.1)
                toe[:2] *= min(1.0, R / max(1e-6, float(np.linalg.norm(toe[:2]))))
                toe[2] = H + land.at(toe[0], toe[1]) + 0.12
                knee = root + side * 0.85 * ln + u * (0.3 if hill else 0.62) + t * 0.12 * wave
                ankle = knee + (toe - knee) * 0.5 + side * 0.22 + u * 0.2
                _leg(ops, [root, knee, ankle, toe], r, _n(toe - ankle) * 0.3)
            else:  # reared: fanned out, hooked in at the ends
                k = root + (_n(side + u * 0.35 + t * (0.3 + 0.2 * wave))) * 1.35
                a = k + _n(side * 0.85 - u * 0.5 + t * (0.1 + 0.25 * wave)) * 1.2
                e = a + _n(side * 0.15 - u + t * (0.3 + 0.2 * wave)) * 1.1
                _leg(ops, [root, k, a, e], r + 0.03, _n(-side * 0.35 - u) * 0.4)
    # last pair: long, trailing along the shore
    p, t, u, sd = sp.at(0.35)
    for sx, pts in ((1, ((0.5, 0.7, 1.2), (0.9, 2.1, 1.05), (0.7, 3.7, 0))), (-1, ((0.5, 0.7, 1.15), (1.4, 1.9, 1.0), (2.3, 3.1, 0)))):
        Q = [p + sd * sx * 0.45]
        for o, back, z in pts:
            v = p + sd * sx * o - t * back
            v[:2] *= min(1.0, R / float(np.linalg.norm(v[:2])))
            v[2] = H + land.at(v[0], v[1]) + z + 0.15
            Q.append(v)
        ops.add(_limb(Q, [0.52, 0.5, 0.42, config.fdm_pick(0.31, 0.56)], 7), 0.12)


def _head(f, sp):
    """Head in a local frame: -y forward, z up."""
    fp = config.fdm_pick
    M = rot_matrix(24, 0, -7)
    c = sp.P[-1] + M @ np.array([0, -1.0, 0.05])
    L = lambda x, y, z: c + M @ np.array([x, y, z], float)  # noqa: E731
    E = lambda q, r, Q=None: Ellipsoid(L(*q), r, M if Q is None else M @ Q)  # noqa: E731
    ops = OpList()
    ops.add(E((0, 0.35, 0.0), (1.75, 1.75, 0.8)), 0.2)  # shield
    ops.add(E((0, -0.85, -0.05), (1.3, 1.25, 0.66)), 0.3)
    ops.add(E((0, 0.35, -0.85), (1.95, 1.45, 0.72)), 0.15)  # plate that carries the venom claws
    ops.add(E((0, -1.1, -0.85), (0.95, 0.75, 0.4)), 0.15)
    for sx in (-1, 1):
        rt = fp(0.28, 0.55)
        # venom claw: swollen base, a pinched joint, then a long sickle closing towards the middle
        ops.add(_limb([L(sx * 1.45, 0.45, -0.95), L(sx * 2.3, -0.35, -1.05), L(sx * 2.65, -1.2, -1.2)], [0.9, 1.0, 0.74], 6), 0.12)
        ops.add(_limb([L(sx * 2.65, -1.3, -1.2), L(sx * 2.72, -2.2, -1.4), L(sx * 2.05, -3.45, -1.75), L(sx * 0.8, -4.15, -2.1)], [0.72, 0.66, 0.46, rt], 7), 0.05)
        ops.add(_limb([L(sx * 2.4, -1.7, -1.2), L(sx * 1.6, -2.05, -1.3)], [0.4, fp(0.3, 0.55)], 2), 0.08)  # tooth on the claw
        for x in (0.3, 0.72):  # teeth of the front plate
            ops.add(_limb([L(sx * x, -1.5, -0.88), L(sx * x * 0.95, -2.15, -1.0)], [fp(0.33, 0.5), fp(0.29, 0.52)], 2), 0.04)
        ops.add(_limb([L(sx * 1.0, -1.4, -0.35), L(sx * 1.2, -2.15, -0.45), L(sx * 0.45, -2.6, -0.5)], [fp(0.4, 0.56), fp(0.42, 0.56), fp(0.3, 0.55)], 4), 0.05)  # mandible
        # brow ridge over a bulging eye
        ops.add(_limb([L(sx * 0.5, -1.7, 0.42), L(sx * 1.15, -1.05, 0.62), L(sx * 1.6, -0.1, 0.55)], [0.26, 0.34, 0.26], 5), 0.15)
        ops.add(Sphere(L(sx * 1.4, -1.08, 0.16), 0.56), 0.03)
        for y, z in ((-0.35, 0.12), (-0.02, 0.0)):
            ops.add(Sphere(L(sx * 1.66, y, z), 0.3), 0.03)
        # antenna: up from the brow, then swept back over the body
        A = [L(sx * 0.62, -1.6, 0.35), L(sx * 1.15, -2.5, 1.5), L(sx * 2.3, -2.4, 2.9), L(sx * 3.8, -1.1, 3.5), L(sx * 5.2, 0.7, 2.9), L(sx * 6.1, 2.0, 1.7)]
        Q = np.array(spline(A, 11))
        k = np.linspace(0, 1, len(Q))
        ring = 0.055 * (np.arange(len(Q)) % 3 == 0) if not config.FDM else 0.0
        ops.add(Tube(Q, np.maximum(0.45 - 0.14 * k, fp(0.32, 0.56)) + ring, exact=True), 0.1)
        ops.sub(_limb([L(sx * 0.35, -0.9, 0.72), L(sx * 0.55, 0.3, 0.92), L(sx * 0.4, 1.5, 0.72)], [0.12, 0.16, 0.12], 4), 0.07)
        ops.sub(_limb([L(sx * 0.5, 0.55, 0.92), L(sx * 1.1, 0.75, 0.72), L(sx * 1.65, 0.6, 0.35)], [0.13, 0.13, 0.1], 4), 0.07)
    f.apply_ops(ops.ops)
    return float(L(0, 0.35, 0.8)[2])


def _arrow(f, sp):
    """The hero's arrow in a joint of the neck, cracks running from it."""
    r, t = config.fdm_pick(0.36, 0.6), config.fdm_pick(0.37, 0.62)
    p, tt, u, sd = sp.at(sp.L - 4.6)
    p = p + u * 0.6 - sd * 0.45
    ax = _n((1.0, 0.35, 0.3))
    e = p + ax * 5.6
    f.add(Sphere(p + ax * 0.45, 0.62), k=0.25)
    f.add(_limb([p, e], [r, r], 2), k=0.05)
    c = config.fdm_pick(0.05, 0.35)  # rounding of the vanes' edges
    B = _n(np.cross(ax, (0, 0, 1.0)))
    C = np.cross(ax, B)
    for j in range(3):
        a = 2 * math.pi * j / 3 + 0.5
        v = B * math.cos(a) + C * math.sin(a)
        R = np.stack([v, np.cross(ax, v), ax], 1)

        def vane(X, Y, Z, R=R, o=e - ax * 0.95):
            d = [X - o[0], Y - o[1], Z - o[2]]
            x, y, z = (R[0, i] * d[0] + R[1, i] * d[1] + R[2, i] * d[2] for i in range(3))
            z = z + 0.55 * x  # swept back
            return np.maximum(smax(smax(np.abs(y) - t, np.abs(z) - 0.95, c), x - 0.95, c), -x) * 0.8
        f.add(Func(vane, e - ax * 0.95 - 1.9, e - ax * 0.95 + 1.9), k=0.05)


def _pine(g, c, h, lean, rng):
    """A wind-bent pine: crooked trunk and flat pads of needles."""
    lean = np.array([lean[0], lean[1], 0.0])
    fp = config.fdm_pick
    top = c + (0, 0, h) + lean * 0.9
    m = c + (0, 0, h * 0.5) - lean * 0.35
    g.add(_limb([c - (0, 0, 0.4), c + (0, 0, 0.1), m, top], [fp(0.5, 0.6), fp(0.42, 0.58), fp(0.36, 0.57), fp(0.34, 0.57)], 5), k=0.1)
    a0 = math.atan2(lean[1], lean[0])
    for j, (q, rad, off) in enumerate(((0.5, 0.95, 0.75), (0.76, 0.82, 0.6), (1.03, 0.72, 0.1))):
        a = a0 + math.pi * j + rng.uniform(-0.5, 0.5)  # pads on alternate sides of the trunk
        base = m + (top - m) * (q - 0.5) * 2
        d = np.array([math.cos(a), math.sin(a), 0])
        o = base + d * off * rad
        n = np.array([-d[1], d[0], 0])
        g.add(_limb([base - (0, 0, 0.25), o - (0, 0, 0.1)], [fp(0.34, 0.57)] * 2, 2), k=0.1)
        if config.FDM:  # one plain cushion: creases between tufts would be too fine
            g.add(Ellipsoid(o, (1.05 * rad, 1.05 * rad, 0.55)), k=0.3)
            continue
        for i in range(7):  # a flat cloud of tufts, longer than wide
            b = i * 2 * math.pi / 7 + j
            u = (d * math.cos(b) * 0.78 + n * math.sin(b) * 0.58) * rad
            g.add(Ellipsoid(o + u + (0, 0, rng.uniform(-0.06, 0.06)), (0.36 * rad + 0.03, 0.36 * rad + 0.03, 0.34)), k=0.07)
        g.add(Ellipsoid(o + (0, 0, 0.1), (0.75 * rad, 0.75 * rad, 0.42)), k=0.1)


def _torii(g, x, y, z):
    r = config.fdm_pick(0.35, 0.55)
    w, h, lh = (1.35, 3.5, 0.55) if config.FDM else (1.25, 2.9, 0.38)
    segs = [_limb([np.array([x + s * (w + 0.12), y, z - 0.4]), np.array([x + s * (w - 0.08), y, z + h])], [r + 0.05, r], 2) for s in (-1, 1)]
    segs += [Ellipsoid(np.array([x + s * (w + 0.1), y, z + 0.05]), (0.55, 0.55, 0.3)) for s in (-1, 1)]
    if not config.FDM:  # tie beam and name tablet; FDM has no room for them under the lintel
        segs.append(Box(np.array([x, y, z + 2.0]), (w + 0.42, r, r), 0.05))
        segs.append(Box(np.array([x, y, z + 2.5]), (0.33, r * 0.95, 0.5), 0.05))
    g.add(HardUnion(segs), k=0.05)

    def lintel(X, Y, Z):
        u = (X - x) / (w + 0.95)
        zz = Z - (z + h + 0.12) - 0.4 * np.abs(u) ** 2.4  # ends curve up
        step = 0.0 if config.FDM else 0.13 * (zz > 0.02)
        return np.maximum(np.maximum(np.abs(Y - y) - r - 0.06 - step, np.abs(zz) - lh), np.abs(X - x) - w - 0.72 - config.fdm_pick(0.35, 0.0) * zz) * 0.8
    g.add(Func(lintel, (x - 2.4, y - 0.9, z + 2.4), (x + 2.4, y + 0.9, z + 5.0)))


def _bridge(g, H, land):
    """The long bridge of Seta: planked arch, railings with onion-shaped finials, piles in the water."""
    x, y, L, W = BRIDGE
    fp = config.fdm_pick
    arc = lambda X: H + 0.75 + 1.15 * (1 - ((X - x) / L) ** 2)  # noqa: E731

    def deck(X, Y, Z):
        a = arc(X)
        plank = 0.07 * np.exp(-((((X - x) / 0.62) % 1.0 - 0.5) / 0.12) ** 2)
        return np.maximum(np.maximum(np.abs(Z - a) - fp(0.42, 0.58) + plank, np.abs(Y - y) - W - 0.2), np.abs(X - x) - L) * 0.85
    g.add(Func(deck, (x - L, y - W - 0.3, H - 0.2), (x + L, y + W + 0.3, H + 2.6)))
    rp, rr = fp(0.36, 0.55), fp(0.33, 0.55)
    for s in (-1, 1):
        yy = y + s * (W - 0.05)
        X = np.linspace(x - L + 0.35, x + L - 0.35, 19)
        g.add(Tube([np.array([q, yy, arc(q) + 1.05]) for q in X], [rr] * 19), k=0.04)
        if config.FDM:  # solid parapet in place of an open railing
            g.add(Func(lambda X, Y, Z, yy=yy: np.maximum(np.maximum(np.abs(Y - yy) - 0.55, np.abs(X - x) - L + 0.35), np.maximum(Z - arc(X) - 1.05, arc(X) - 0.2 - Z)) * 0.85,
                       (x - L, yy - 0.6, H), (x + L, yy + 0.6, H + 3.2)), k=0.04)
        for q in np.linspace(x - L + 0.35, x + L - 0.35, fp(6, 4)):
            z = arc(q)
            g.add(_limb([np.array([q, yy, z]), np.array([q, yy, z + 1.3])], [rp, rp], 2), k=0.04)
            g.add(Ellipsoid((q, yy, z + 1.55), (rp + 0.1, rp + 0.1, fp(0.36, 0.6))), k=0.05)
        for q in (x - 1.7, x + 1.7):
            g.add(_limb([np.array([q, yy, H - 0.3]), np.array([q, yy, arc(q)])], [rp + 0.05] * 2, 2), k=0.08)
    for s in (-1, 1):  # stone abutments
        g.add(Box((x + s * (L - 0.1), y, H + 0.35), (0.6, W + 0.35, 0.75), 0.15), k=0.12)


def _scene(H, R_top, land, sp, seed):
    rng = np.random.default_rng(seed)
    g = Field((-R_top, -R_top, H - 0.6), (R_top, R_top, H + 14.5), config.vox(config.fdm_pick(0.09, 0.095)))
    g.add(Func(lambda X, Y, Z: (Z - H - land.top(X, Y)) * 0.6, (-R_top, -R_top, H - 0.6), (R_top, R_top, H + SUMMIT + 1.6)))
    _torii(g, STAIR_X, -7.55, H + land.at(STAIR_X + 1.2, -7.4))
    _bridge(g, H, land)
    # pines wherever the coils leave room
    tree, put = cKDTree(sp.P), []
    for _ in range(6000):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(1.0, land.R - 1.3)
        x, y = r * math.cos(a), r * math.sin(a)
        c = np.array([x, y, H + land.at(x, y)])
        h = rng.uniform(2.3, 3.2)
        if r < 4.5 and (y > 0 or x > -1.2 or sum(np.linalg.norm(q[:2]) < 4.5 for q in put) >= 2):
            continue  # two on the summit, clear of the reared body
        if (y < -7.0 and abs(x) < 7) or (abs(x - STAIR_X) < 2.0 and y < -3.5) or land.at(x, y) < 0.6:
            continue
        clear = min(tree.query(c + (0, 0, z))[0] for z in (0.3, 0.5 * h, h))
        if clear < 2.75 or any(np.linalg.norm(c - q) < 2.1 for q in put):
            continue
        put.append(c)
        _pine(g, c, h, np.array([math.cos(a), math.sin(a)]) * 0.35 + rng.uniform(-0.3, 0.3, 2), rng)
        if len(put) == 14:
            break
    print("pines", len(put))
    for _ in range(26):  # rocks along the shore and the foot
        a, s = rng.uniform(0, 2 * math.pi), rng.uniform(0.35, 0.8)
        r = rng.uniform(9.0, land.R - 0.9)
        x, y = r * math.cos(a), r * math.sin(a)
        if y < -7.6 and abs(x) < 6.5:
            continue
        g.add(Box((x, y, H + land.at(x, y)), np.array([1.0, 0.8, 0.6]) * s, 0.14, rot_matrix(*rng.uniform(-25, 25, 2), rng.uniform(0, 180))), k=0.1)
    X, Y, Z = g.grid()
    lim = np.maximum((H - 0.5) - np.broadcast_to(Z, g.d.shape), np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25))
    g.d = np.maximum(g.d, lim).astype(np.float32)
    return g.to_manifold().simplify(config.vox(0.006))


def build(seed=5151):
    global HEAD_TOP
    _R, H, R_top = base_dims(META["diam"])
    land = _Land(R_top, seed)
    sp = _Spine(H, land)
    f = Field((-R_top, -R_top, H - 0.4), (R_top, R_top, H + 25.0), config.vox(config.fdm_pick(0.082, 0.088)))
    _trunk(f, sp, seed)
    ops = OpList()
    _legs(ops, sp, H, land)
    f.apply_ops(ops.ops)
    HEAD_TOP = _head(f, sp) - H
    _arrow(f, sp)
    X, Y, _z = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (_R - 0.2)).astype(np.float32)
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    m = base + _scene(H, R_top, land, sp, seed) + f.to_manifold().simplify(config.vox(0.006))  # merges flat faces, under 0.01 mm off
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", [(round(q.volume(), 2), [round(b, 1) for b in q.bounding_box()]) for q in parts])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/omukade.py",
#  "items": [
#   {"id": "detail:omukade", "name": "Omukade", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.7, "preview": "dnd-minis/previews/detail/omukade.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["mountain"],
#     "features": ["antennae", "armoured segments", "arrow wound", "bridge", "carapace", "giant centipede", "lake", "many legs", "mountain", "pines", "torii", "venomous forcipules"],
#     "origin": ["japanese"],
#     "pose": ["wound round a mountain, reared over the summit"],
#     "race": ["omukade"],
#     "role": ["giant centipede"],
#     "weapons": ["bite", "venom claws"]}}
#  ]}
# ///

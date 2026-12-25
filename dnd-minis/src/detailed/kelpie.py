"""Kelpie, Large, 50 mm base: the shape-shifting water-horse of Scottish folklore stepping out of a dark loch
onto the shingle, neck arched and head turned to its left, jaws open, the left foreleg raised. Its mane and tail are
wet water-weed. It wears the bridle of the tales (whoever takes a kelpie's bridle commands it) with the reins
torn, and its hooves point backwards, the mark by which a kelpie is known.

Built here (detail pass; the Horse kit is no longer used):
- Body: trunk and neck are lofted skins (`Loft`), with separate shoulder, triceps, breast, rib, flank, croup, thigh
  and gaskin masses; the head is the Hippocampus's (`hippocampus.head_ops`).
- Legs: forearm, knee, cannon with its tendon, fetlock, pastern and reversed hoof (`leg`), with wet feathering.
- Weed: `drape` lets every strand fall under gravity over the skin, so mane, forelock, tail and reins lie on the
  body and hang free where the body ends. The tail trails into the loch and fans out on the surface.
- Base: one height field: a pebbled bank sloping under the water, ripples spreading from each leg and from the tail.
- Props: a Pictish stone (crescent and V-rod, mirror and comb), bulrushes, lily pads, a lost boot.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import label
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise2, Noise3, Sphere, frame, rot_matrix, smin
from detailed.canine import _n
from detailed.hippocampus import _step, head_ops
from detailed.undead import Tube
from detailed.unicorn import _curve, _tube

META = {"name": "Kelpie", "diam": 50.0, "size": "L", "height": 33.0, "color": (62, 84, 88)}
TAGS = {"category": "monster", "race": "kelpie", "creature_type": "fey", "role": "lure",
        "weapons": ["bite", "hooves"], "gear": ["bridle"], "armor": "none",
        "features": ["weed mane", "weed tail", "reversed hooves", "torn bridle", "pictish stone"],
        "pose": "stepping out of a loch, foreleg raised"}
HEAD_TOP = None
WATER = 2.3  # loch surface above the base top
BANK = 3.0   # top of the shingle bank


class Loft(Func):
    """Elliptical skin along a smooth curve. rows: (centre xyz, half width, half depth, dorsal hint)."""

    def __init__(self, rows, n=20):
        self.P = _curve([r[0] for r in rows], n)
        ab = _curve([(r[1], r[2], 0) for r in rows], n)
        self.a, self.b = ab[:, 0], ab[:, 1]
        k = np.arange(len(self.P)) / n
        T = np.gradient(self.P, axis=0)
        self.ds = np.linalg.norm(T, axis=1)
        self.T = T / self.ds[:, None]
        hint = np.stack([np.interp(k, range(len(rows)), [r[3][j] for r in rows]) for j in range(3)], 1)
        D = hint - self.T * (hint * self.T).sum(1)[:, None]
        self.D = D / np.linalg.norm(D, axis=1)[:, None]
        self.U = np.cross(self.D, self.T)
        self.tree = cKDTree(self.P)
        m = float(max(self.a.max(), self.b.max()))
        super().__init__(self._d, self.P.min(0) - m, self.P.max(0) + m)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        Q = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        _, i = self.tree.query(Q, workers=-1)
        n = len(self.P) - 1
        k = np.clip(i + ((Q - self.P[i]) * self.T[i]).sum(1) / self.ds[i], 0, n)  # between samples, or the skin steps
        j = np.minimum(k.astype(int), n - 1)
        t = k - j
        mix = lambda A: A[j] * (1 - t)[:, None] + A[j + 1] * t[:, None]  # noqa: E731
        q = Q - mix(self.P)
        u, v, w = ((q * mix(A)).sum(1) for A in (self.U, self.D, self.T))
        w = np.where((k <= 0) | (k >= n), w, 0.0)
        a, b = self.a[j] * (1 - t) + self.a[j + 1] * t, self.b[j] * (1 - t) + self.b[j + 1] * t
        c = np.minimum(a, b)
        k0 = np.sqrt((u / a) ** 2 + (v / b) ** 2 + (w / c) ** 2)
        k1 = np.sqrt((u / a ** 2) ** 2 + (v / b ** 2) ** 2 + (w / c ** 2) ** 2) + 1e-6
        return (k0 * (k0 - 1) / k1).reshape(X.shape)

    def at(self, t, th, out=0.0):
        """Surface point at t in 0..1 along the curve, th radians from the dorsal line toward +U."""
        i = int(round(t * (len(self.P) - 1)))
        return self.P[i] + self.U[i] * (self.a[i] + out) * math.sin(th) + self.D[i] * (self.b[i] + out) * math.cos(th)


def body(W):
    """Trunk, neck and muscles. W places a point given above the base top."""
    up, bk = (0, 0, 1.0), (0, 1.0, 0.5)
    trunk = Loft([(W(0, 12.8, 18.8), 2.5, 4.0, up), (W(0, 11.8, 18.8), 3.1, 4.5, up), (W(0, 9.4, 18.5), 4.1, 5.1, up),
                  (W(0, 5.4, 18.2), 3.95, 4.7, up), (W(0, 1.2, 17.6), 4.2, 5.0, up), (W(0, -2.6, 17.8), 4.05, 5.6, up),
                  (W(0, -5.6, 18.1), 3.5, 5.6, up), (W(0, -8.2, 18.0), 2.6, 4.4, up), (W(0, -9.8, 17.8), 1.4, 2.6, up)])
    neck = Loft([(W(0, -3.6, 18.6), 2.6, 5.0, (0, 0.5, 1)), (W(0, -6.4, 21.6), 2.35, 4.7, (0, 0.8, 1)),
                 (W(0.2, -8.6, 25.6), 1.95, 3.7, (0, 1, 0.8)), (W(0.7, -10.2, 29.4), 1.6, 2.8, bk),
                 (W(1.2, -11.8, 32.3), 1.45, 2.2, (0, 0.8, 1)), (W(1.7, -13.4, 33.6), 1.3, 1.7, (0, 0.4, 1))])
    E = lambda c, r, *rot: Ellipsoid(W(*c), r, rot_matrix(*rot))  # noqa: E731
    ops = [("add", trunk, 0.0), ("add", E((0, -4.0, 22.6), (1.3, 3.6, 1.7), 8, 0, 0), 1.2), ("add", neck, 1.6)]
    for x in (-1, 1):
        ops += [
            ("add", E((x * 2.7, -4.4, 19.2), (1.15, 2.1, 4.6), 24, 0, 0), 0.9),    # shoulder blade
            ("add", E((x * 3.0, -3.6, 15.7), (1.35, 2.6, 2.2), 20, 0, 0), 0.7),    # triceps
            ("add", E((x * 2.5, -7.2, 16.2), (1.4, 1.9, 2.5), -20, 0, 0), 0.7),    # point of the shoulder
            ("add", E((x * 1.2, -9.4, 16.0), (1.2, 1.3, 2.3), -8, 0, x * 10), 0.4),  # breast
            ("add", _tube([W(x * 1.3 + 1.0, -13.0, 31.0), W(x * 1.75 + 0.5, -11.6, 27.4), W(x * 1.95, -10.6, 23.0), W(x * 1.7, -9.6, 18.4)], 0.5, 0.75), 0.6),  # neck strap
            ("add", E((x * 2.6, 9.0, 20.6), (1.5, 3.6, 2.4), 14, 0, 0), 1.1),      # croup
            ("add", E((x * 3.35, 5.7, 21.2), (0.6, 1.1, 0.8)), 1.1),               # point of the hip
            ("add", E((x * 3.0, 7.6, 16.4), (1.6, 2.6, 4.4), -22, 0, 0), 1.5),     # thigh
            ("add", E((x * 2.4, 11.4, 17.0), (1.6, 2.5, 3.6), 14, 0, 0), 1.6),    # hamstring
            ("sub", E((x * 5.1, 4.3, 17.2), (0.9, 1.0, 2.6), -20, 0, 0), 1.0)]     # hollow of the flank
        for j in range(6):  # ribs, faint, under a wet coat
            y = -1.0 + j * 0.95
            ops.append(("sub", _tube([W(x * 4.45, y - 0.3, 19.6), W(x * 4.75, y + 0.1, 17.4), W(x * 4.35, y + 0.6, 15.0)], 0.2, 0.16), 0.35))
    ops.append(("sub", _tube([W(0, 14.6, 21.4), W(0, 9.0, 24.2), W(0, 5.0, 23.3)], 0.42, 0.3), 0.6))  # croup furrow
    return ops, neck


def leg(P, r, hind=False):
    """Leg through P = root, knee or hock, fetlock, sole centre. The hoof's toe points backwards."""
    a, k, f, h = (np.asarray(q, float) for q in P)
    M = lambda d: np.stack(frame(d), 1)  # noqa: E731
    d1, d2, d3 = _n(k - a), _n(f - k), _n(h - f)
    side = np.array([1.0, 0, 0])
    front = _n(np.cross(side, d2))
    front = front if front[1] < 0.2 else -front
    toe = np.cross(d3, side)
    toe = _n(toe if toe[1] > 0 or d3[1] > 0.7 else -toe)
    H = np.stack([_n(np.cross(toe, d3)), toe, d3], 1)
    ops = [("add", Cone(a, k, r[0], r[1]), 0.8)]
    if hind:
        ops += [("add", Ellipsoid(a + d1 * 1.8 + front * 0.1, (1.2, 1.7, 3.0), M(d1)), 0.7),           # gaskin
                ("add", Ellipsoid(k - front * 0.35 - d2 * 0.3, (0.8, 1.05, 1.15), M(d2)), 0.3),         # hock
                ("add", Tube([k - front * 0.75 - d2 * 0.5, k - front * 0.5 - d1 * 3.4], [0.5, 0.6]), 0.4)]  # hamstring tendon
    else:
        ops += [("add", Ellipsoid(a + d1 * 1.9, (1.25, 1.45, 2.7), M(d1)), 0.7),                       # forearm
                ("add", Ellipsoid(k + front * 0.12, (0.92, 0.95, 1.1), M(_n(d1 + d2))), 0.25)]          # knee
    ops += [("add", Cone(k, f, 0.74, 0.62), 0.3),
            ("add", Tube([k + d2 * 0.9 - front * 0.5, f - d2 * 0.3 - front * 0.45], [0.42, 0.42]), 0.15),  # tendon
            ("add", Ellipsoid(f - front * 0.12, (0.82, 0.9, 0.85), M(d2)), 0.25),
            ("add", Cone(f, h - d3 * 1.3, 0.66, 0.74), 0.25),
            ("add", Ellipsoid(h - d3 * 1.3, (0.98, 1.05, 0.32), H), 0.12),                              # coronet
            ("add", Cone(h - d3 * 1.2, h + d3 * 0.5 + toe * 0.35, 0.88, 1.24), 0.08),
            ("sub", Box(h + d3 * 2.0, (3, 3, 2.0), 0, H), 0.08)]
    return ops


LEGS = {("fore", 1): [(2.75, -5.6, 14.6), (2.9, -11.4, 13.7), (2.9, -11.9, 9.0), (2.9, -10.6, 6.9)],
        ("fore", -1): [(-2.7, -4.8, 14.6), (-2.7, -6.0, 9.4), (-2.6, -6.2, 5.2), (-2.6, -6.7, BANK - 0.1)],
        ("hind", 1): [(3.1, 6.0, 14.2), (2.9, 9.6, 8.6), (2.8, 7.8, 3.6), (2.8, 7.0, 1.4)],
        ("hind", -1): [(-3.1, 7.2, 14.2), (-2.9, 13.2, 9.3), (-2.8, 12.4, 3.9), (-2.8, 11.7, 1.4)]}


def head_frame(W):
    poll = W(1.75, -13.6, 33.4)
    yaw, pitch = math.radians(24), math.radians(-44)
    fy = np.array([math.sin(yaw) * math.cos(pitch), -math.cos(yaw) * math.cos(pitch), math.sin(pitch)])
    lx = _n(np.cross(fy, (0, 0, 1.0)))
    lx = lx if lx[0] > 0 else -lx
    uz = np.cross(lx, fy)
    return poll, np.stack([lx, fy, uz if uz[2] > 0 else -uz], 1)


def drape(skin, p, d, L, wave=(0.0, 0.0), lie=0.2, cling=1.1, step=0.4, fall=0.3):
    """A strand of length L from p, setting out along d and falling under gravity over the skin: it is lifted out to
    `lie` mm above the hide, held to it while within `cling` mm, and hangs free beyond. wave = (amplitude, phase)."""
    p, d = np.asarray(p, float), _n(np.asarray(d, float))
    out, e = [p.copy()], 0.15
    n = max(int(L / step), 3)
    for i in range(n):
        d = _n(d + np.array([0, 0, -fall]))
        side = np.cross(d, (0, 0, 1.0)) if abs(d[2]) < 0.9 else np.array([0, 1.0, 0])
        d_ = _n(d + side * wave[0] * math.sin(wave[1] + 2.0 * i * step))
        p = p + d_ * step
        v = skin.sample([p])[0]
        if v < cling:
            g = np.array([skin.sample([p + a])[0] - skin.sample([p - a])[0] for a in np.eye(3) * e])
            g = g / (np.linalg.norm(g) + 1e-6)
            p = p + g * (lie - v) * (1.0 if v < lie else 0.5)
            d = _n(d - g * min(float(d @ g), 0.0))
        out.append(p.copy())
    return np.array(out)


def strand(f, skin, Q, r0, r1, k=0.14, drip=False, leaves=0.0, side=1.0):
    """Lay a tube along Q, optionally with pondweed leaves down both edges and a drop at the end."""
    t = np.linspace(0, 1, len(Q))
    f.add(Tube(Q, r0 + (r1 - r0) * t + 0.1 * np.sin(math.pi * t), exact=True), k=k)
    if drip:
        f.add(Ellipsoid(Q[-1] - (0, 0, 0.25), (r1 + 0.14, r1 + 0.14, r1 + 0.42)), k=0.12)
    if leaves:  # narrow blades lying flat on the hide, alternating down the strand
        for i in range(4, len(Q) - 1, 5):
            d = _n(Q[i + 1] - Q[i - 1])
            g = np.array([skin.sample([Q[i] + e])[0] - skin.sample([Q[i] - e])[0] for e in np.eye(3) * 0.2])
            g = _n(g) if np.linalg.norm(g) > 1e-3 else np.array([1.0, 0, 0])
            side = -side
            a = _n(d + _n(np.cross(g, d)) * side * 0.55)
            o = _n(np.cross(g, a))
            f.add(Ellipsoid(Q[i] + a * leaves * 0.85, (0.55, config.fdm_pick(0.34, 0.52), leaves), np.stack([o, np.cross(a, o), a], 1)), k=0.12)


def weed(f, skin, neck, T, W, rng):
    """Mane, forelock, strands over the back, fetlock feathering and tail."""
    r0, r1 = config.fdm_pick(0.5, 0.58), config.fdm_pick(0.31, 0.5)
    for j in range(15):  # mane: locks of three strands down both sides of the crest
        t = 0.2 + 0.79 * j / 14
        i = int(t * (len(neck.P) - 1))
        for sx in (1, -1):
            if sx < 0 and j % 3 == 2:
                continue
            root = neck.at(t, sx * 0.12, -0.1)
            L = (8.6 if sx > 0 else 6.8) + 2.2 * math.sin(math.pi * t) + rng.uniform(-1.2, 1.4)
            ph, amp = rng.uniform(0, 6.28), rng.uniform(0.3, 0.6)
            hi = 0.12 + 0.3 * (j % 2)  # alternate locks lie over their neighbours
            for m in range(3):
                Q = drape(skin, root + neck.T[i] * (m - 1) * 0.42, neck.U[i] * sx + neck.D[i] * 0.35 - neck.T[i] * 0.25,
                          L * (1.0, 0.8, 1.12)[m], (amp, ph + 0.9 * m), lie=hi + 0.14 * (m == 1))
                strand(f, skin, Q, r0, r1, k=0.07, drip=m == 2, leaves=1.1 if (m == 2 and j % 4 == 1) else 0.0)
    for j, x in enumerate((-0.75, -0.3, 0.2, 0.7)):  # forelock
        Q = drape(skin, T(x * 0.5, -0.1, 1.5), T(x * 1.6, 4.0, 0) - T(0, 0, 0), (4.6, 6.0, 5.2, 4.2)[j], (0.25, 1.7 * j), lie=0.18, fall=0.12)
        strand(f, skin, Q, r0 * 0.95, r1)
    for y, x, L, a in ((-0.6, 1, 8.5, 0.2), (0.6, -1, 8.5, 0.1), (3.6, 1, 9.5, 0.5), (9.0, -1, 8.6, 0.2)):
        c = skin.surface_point(W(0, y, 19.0), (0, 0, 1.0), t_max=9.0)  # pondweed trailing over the back
        for m in range(2):
            Q = drape(skin, c + (-x * 0.8, m * 0.6, -0.1), (x, a + 0.25 * m, 0.0), L * (1, 0.7)[m], (0.16, y + 2 * m), lie=0.18)
            strand(f, skin, Q, r0 * 0.85, r1, leaves=1.1 if m == 0 else 0.0, drip=True)
    for key, P in LEGS.items():  # wet feathering behind and beside the fetlocks
        fl, ho = W(*P[2]), W(*P[3])
        ax = _n(ho - fl)
        fr = _n(np.cross(ax, (1.0, 0, 0)))  # the foot is turned round, so its feathering is in front
        fr = -fr if (fr[1] > 0 if key != ("fore", 1) else fr[1] > 0 and fr[2] < 0) else fr
        for j in range(9):
            b = math.radians(-100 + 25 * j)
            o = fr * math.cos(b) + np.array([1.0, 0, 0]) * math.sin(b)
            f.add(_tube([fl + o * 0.5 - ax * 0.8, fl + o * 0.92 + ax * 0.1, fl + o * 0.98 + ax * (0.85 + 0.35 * (j % 2))], 0.42, r1), k=0.12)
    # tail: a core with weed ropes round it, falling into the loch and fanning out on the water
    core = _curve([W(0, 12.8, 20.8), W(0.1, 15.2, 21.6), W(0.7, 17.4, 20.0), W(1.9, 18.4, 15.8), W(2.6, 18.2, 10.6), W(2.0, 18.6, 6.0), W(1.6, 19.0, WATER)], 6)
    n = len(core)
    f.add(Tube(core, np.interp(np.arange(n) / n, [0, 0.35, 0.8, 1], [1.05, 0.9, 1.1, 0.9]), exact=True), k=0.4)
    for j in range(15):
        a0 = 2 * math.pi * j / 15
        ph, amp = rng.uniform(0, 6.28), rng.uniform(0.25, 0.6)
        Q = []
        for i in range(2, n - 3):
            q = i / n
            u, v, _ = frame(core[min(i + 1, n - 1)] - core[i - 1], (1.0, 0, 0))
            a, R = a0 + 1.5 * q + amp * math.sin(ph + 6 * q), 0.5 + 1.9 * q ** 1.5 + 0.35 * math.sin(2 * ph + 7 * q) * q
            Q.append(core[i] + (u * math.cos(a) * 1.35 + v * math.sin(a) * 0.8) * R)
        e = Q[-1]
        if j % 4 == 3:  # some locks end above the water, dripping
            strand(f, skin, _curve(Q[:-2 - j % 3], 2), r0, r1, k=0.16, drip=True)
            continue
        th = math.atan2(e[1], e[0])
        sg = 1 if e[0] < core[-1][0] else -1
        reach = rng.uniform(0.22, 0.62)
        for q in (0.25, 0.5, 0.75, 1.0):  # the rest fan out on the loch, curling with the ripples
            R = min(float(np.hypot(e[0], e[1])) + 0.4, 20.4) * (1 - 0.12 * q * (j % 3)) + 0.55 * math.sin(ph + 5.5 * q)
            Q.append(np.array([R * math.cos(th + sg * q * reach), R * math.sin(th + sg * q * reach), W(0, 0, WATER + 0.15)[2]]))
        strand(f, skin, _curve(Q, 3), r0 * 1.05, r1 * 1.1, k=0.16)


def bridle(f, skin, neck, T, hR, W):
    """Headstall, browband, noseband, rosettes and bit rings; the reins are torn."""
    r = config.fdm_pick(0.31, 0.5)

    def lay(rays):
        P = [skin.surface_point(o, d, t_max=3.4) for o, d in rays]
        f.add(Tube([p for p in P if p is not None], [r] * sum(p is not None for p in P), exact=True), k=0.06)
    for y, z, a in ((4.7, 0.1, 180), (0.95, 0.0, 112)):  # noseband, browband
        lay([(T(0, y, z), hR @ np.array([math.sin(b), 0, math.cos(b)])) for b in np.radians(np.linspace(-a, a, 33))])
    for x in (-1, 1):
        lay([(T(0, y, z), hR[:, 0] * x) for y, z in zip(np.linspace(0.95, 4.7, 12), np.linspace(-0.45, -0.2, 12))])
        for y, z in ((0.95, -0.4), (4.7, -0.2)):
            p = skin.surface_point(T(0, y, z), hR[:, 0] * x, t_max=3.4)
            f.add(Ellipsoid(p, (0.62, 0.62, 0.42), np.stack(frame(hR[:, 0]), 1)), k=0.05)
        c = T(x * 0.95, 4.9, -1.25)  # bit ring
        an = np.linspace(0, 2 * math.pi, 15)
        f.add(Tube([c + (hR[:, 1] * math.cos(q) + hR[:, 2] * math.sin(q)) * 0.85 for q in an], [r] * 15), k=0.05)
        if x > 0:  # this rein still lies along the neck and is torn off at the shoulder
            a, b = c - hR[:, 2] * 0.8, neck.at(0.3, x * 1.75, 0.4)
            Q = []
            for q in np.linspace(0, 1, 14):
                p = a + (b - a) * q - np.array([0, 0, 2.6 * math.sin(math.pi * q)])
                v = skin.sample([p])[0]
                if v < 0.45:
                    g = np.array([skin.sample([p + s])[0] - skin.sample([p - s])[0] for s in np.eye(3) * 0.2])
                    p = p + _n(g) * (0.45 - v)
                Q.append(p)
            Q = list(_curve(Q, 2)) + list(drape(skin, Q[-1], Q[-1] - Q[-2], 5.0, (0.2, 0), lie=0.4)[1:])
        else:
            Q = drape(skin, c - hR[:, 2] * 0.8, (0, 0, -1.0), 6.0, (0.3, 1.0))
        f.add(Tube(Q, [r * 1.12] * len(Q), exact=True), k=0.08)


def pebbles(X, Y, cell, seed, relief):
    """Heights of closely packed, water-rounded stones."""
    g = np.arange(-26.0, 26.0 + cell, cell)
    rng = np.random.default_rng(seed)
    C = np.array([(x, y) for x in g for y in g]) + rng.uniform(-0.42, 0.42, (len(g) ** 2, 2)) * cell
    d, i = cKDTree(C).query(np.stack([X.ravel(), Y.ravel()], 1), k=2, workers=-1)
    e = np.clip((d[:, 1] ** 2 - d[:, 0] ** 2) / (1.5 * cell ** 2), 0, 1)
    dome = np.sqrt(1 - (1 - e) ** 2.4)
    return ((dome - 0.75) * relief + rng.uniform(-0.18, 0.22, len(C))[i[:, 0]] * np.minimum(3 * e, 1)).reshape(X.shape)


def ground(H, seed):
    """Height of bank and loch, z(x, y)."""
    n1, n2, n3 = Noise2(5.5, seed), Noise2(1.5, seed + 1), Noise2(3.0, seed + 2)
    src = [(P[2][0], P[2][1], 1.0) for k, P in LEGS.items() if k[0] == "hind"] + [(1.5, 18.6, 1.0), (-2.7, 14.0, 0.0)]

    def bank(X, Y):
        e = Y + 1.5 * n1(X, Y) - 0.012 * X ** 2
        return BANK + 0.25 * n1(X + 9, Y) - 3.0 * _step(-6.5, 6.0, e) + 0.7 * _step(-9, -20, Y)

    def z(X, Y):
        X, Y = np.broadcast_arrays(np.asarray(X, float), np.asarray(Y, float))
        r = np.sqrt(X ** 2 + Y ** 2)
        b = bank(X, Y)
        dry = _step(WATER - 0.2, WATER + 0.25, b)
        peb = pebbles(X, Y, 1.9, seed + 4, 0.75)
        wat = WATER + 0.16 * n3(X, Y) + 0.1 * np.sin(1.3 * Y + 1.4 * n1(X, Y) + 0.2 * X) + 0.05 * n2(X, Y)
        for x0, y0, w in src:  # rings spreading from the legs and the tail
            d = np.hypot(X - x0, Y - y0)
            wat = wat + w * 0.26 * np.sin(2 * math.pi * d / 1.55) * np.exp(-d / 5.0) * _step(0.6, 1.4, d)
        wat = wat + 0.32 * np.exp(-((b - WATER + 0.03) / 0.13) ** 2) * (0.75 + 0.4 * n2(X, Y))  # the lip of water on the shingle
        top = np.where(dry > 0, np.maximum(wat, (b + peb) * dry + wat * (1 - dry)), wat)
        rim = np.clip((r - 20.6) / (23.3 - 20.6), 0, 1)
        return H + top * np.sqrt(np.clip(1 - 0.92 * rim ** 2.4, 0, 1))
    return z


def props(H, z, rng):
    rf = config.r_feature
    ops = []
    at = lambda x, y, dz=0.0: np.array([x, y, float(z(x, y)) + dz])  # noqa: E731
    # ---- Pictish stone
    c = at(-12.6, -10.6, 3.6)
    M = rot_matrix(-7, 5, 24)
    w0, hh, th = 2.7, 4.9, 1.05
    nz = Noise3(1.3, 77)
    g = config.fdm_pick(0.15, 0.21)

    def stone(X, Y, Z):
        q = [X - c[0], Y - c[1], Z - c[2]]
        x, y, v = (q[0] * M[0, i] + q[1] * M[1, i] + q[2] * M[2, i] for i in range(3))
        wide = w0 - 0.05 * (v + hh) + 0.25 * np.sin(0.7 * v + 1)
        edge = np.maximum(np.abs(x) - wide, v - hh + 0.16 * (x + 0.6) ** 2)
        d = np.maximum(edge, np.abs(y) - th) + 0.22 * np.clip(1 + np.minimum(edge, np.abs(y) - th) / 0.35, 0, 1)
        d = np.maximum(d, -hh - 1 - v) + 0.1 * nz(X, Y, Z)
        ln = np.full_like(d, 9.0)

        def seg(x0, v0, x1, v1):
            dx, dv = x1 - x0, v1 - v0
            t = np.clip(((x - x0) * dx + (v - v0) * dv) / (dx * dx + dv * dv), 0, 1)
            return np.hypot(x - x0 - t * dx, v - v0 - t * dv)
        cv = v - 2.9
        ro, ri = np.hypot(x, cv + 1.1), np.hypot(x, cv + 2.3)  # crescent
        ln = np.minimum(ln, np.where(ri > 1.75, np.abs(ro - 1.8), 9))
        ln = np.minimum(ln, np.where(ro < 1.8, np.abs(ri - 1.75), 9))
        for sx in (-1, 1):  # V-rod
            ln = np.minimum(ln, seg(0, 0.1, sx * 1.7, 3.2))
        ln = np.minimum(ln, np.abs(np.hypot(x + 1.0, v + 1.6) - 0.7))  # mirror and its handle
        ln = np.minimum(ln, seg(-1.0, -2.3, -1.0, -3.3))
        ln = np.minimum(ln, seg(0.4, -1.1, 1.7, -1.1))  # comb
        for x0 in (0.4, 1.05, 1.7):
            ln = np.minimum(ln, seg(x0, -1.1, x0, -2.9))
        cut = np.clip(1 - (ln - g) / 0.16, 0, 1) * (y < 0) * np.clip((-0.4 - edge) / 0.2, 0, 1)
        return (d + 0.3 * cut) * 0.8
    ops.append(("add", Func(stone, c - 7.0, c + 7.0), 0.2))
    for x, y, r in ((-14.9, -9.0, 1.0), (-10.6, -12.4, 0.8), (-12.8, -13.2, 1.1), (-9.6, -10.2, 0.6)):  # packing stones
        ops.append(("add", Ellipsoid(at(x, y, 0.1), (r * 1.2, r, r * 0.8), rot_matrix(10, -8, 40 * r)), 0.15))
    # ---- larger stones on the bank and at the waterline
    for x, y, r in ((6.4, -18.6, 1.3), (-4.8, -18.2, 1.0), (17.0, -7.6, 1.6), (18.6, -4.6, 1.0), (-19.3, -3.4, 1.4), (8.6, -4.6, 0.9), (2.4, -20.0, 0.8), (-8.0, -4.0, 0.8)):
        ops.append(("add", Ellipsoid(at(x, y, 0.0), (r * 1.25, r, r * 0.75), rot_matrix(rng.uniform(-12, 12), rng.uniform(-12, 12), rng.uniform(0, 180))), 0.15))
    # ---- bulrushes
    for j, (x, y, L, a) in enumerate(((-16.4, 1.6, 13.0, 0.3), (-18.4, 4.0, 10.6, 0.9), (-14.6, 4.8, 11.6, -0.6), (-16.8, 7.6, 9.0, 1.5))):
        b = at(x, y, -0.6)
        t = b + np.array([-0.9 * math.cos(a), 0.9 * math.sin(a), L])
        ops.append(("add", _tube([b, (b + t) / 2 + (0.35, 0, 0), t], config.fdm_pick(0.48, 0.6), config.fdm_pick(0.4, 0.55)), 0.25))
        d = _n(t - b)
        ops.append(("add", Cone(t - d * 3.6, t - d * 1.3, 0.88, 0.84), 0.06))
    for j in range(9):  # leaf blades, bent over at the tips
        a = 2.4 * j
        b = at(-16.6 + 2.3 * math.cos(a), 4.6 + 3.2 * math.sin(a), -0.5)
        o = np.array([math.cos(a), math.sin(a), 0]) * rng.uniform(0.6, 1.0)
        if np.hypot(*(b + o * 2.0)[:2]) > 21.8:
            o = -o * 0.5
        L = rng.uniform(5.0, 9.0)
        ops.append(("add", _tube([b, b + o * 0.35 + (0, 0, L * 0.55), b + o * 1.1 + (0, 0, L * 0.95), b + o * 1.7 + (0, 0, L * 1.2)], 0.46, max(rf(0.32), config.fdm_pick(0.32, 0.5)), belly=0.1), 0.2))
    # ---- lily pads, one in flower
    for x, y, r, a in ((13.2, 9.6, 2.5, 0.4), (17.6, 5.6, 2.1, 2.0), (16.6, 11.6, 1.7, 3.6), (-9.0, 15.8, 2.2, 5.0), (-12.8, 12.8, 1.8, 1.0)):
        p = np.array([x, y, H + WATER + 0.25])

        def pad(X, Y, Z, p=p, r=r, a=a):
            u, v, w = X - p[0], Y - p[1], Z - p[2]
            q = np.hypot(u, v)
            ph = np.arctan2(v, u) - a
            ph = np.abs((ph + math.pi) % (2 * math.pi) - math.pi)
            top = 0.16 + 0.3 * np.clip((q - r * 0.72) / (r * 0.28), 0, 1) ** 2 - 0.14 * np.clip(1 - np.abs(((ph * 4.5 / math.pi) % 1) - 0.5) * q * 0.7 / 0.16, 0, 1) * (q < r * 0.8)
            notch = (0.24 - ph) * q
            return np.maximum(np.maximum(q - r, w - top), np.maximum(-0.7 - w, notch)) * 0.8
        ops.append(("add", Func(pad, p - r - 0.8, p + r + 0.8), 0.05))
    p = np.array([14.6, 12.9, H + WATER + 0.5])
    ops.append(("add", Sphere(p + (0, 0, 0.35), 0.6), 0.1))
    for ring, (n, tilt, L) in enumerate(config.fdm_pick(((8, 32, 1.25), (6, 62, 1.1)), ((6, 30, 1.35), (3, 66, 1.1)))):
        for j in range(n):
            a, b = 2 * math.pi * (j + 0.5 * ring) / n, math.radians(tilt)
            d = np.array([math.cos(a) * math.cos(b), math.sin(a) * math.cos(b), math.sin(b)])
            ops.append(("add", Ellipsoid(p + d * L * 0.85, (config.fdm_pick(0.46, 0.62), config.fdm_pick(0.33, 0.56), L * 0.9), np.stack(frame(d), 1)), 0.06))
    # ---- a rider's boot, lost on the shingle
    q = at(11.4, -13.6, 1.05)
    B = rot_matrix(0, 0, 38) @ rot_matrix(-6, -9, 0)
    P = lambda a, b, c_: q + B @ np.array([a, b, c_], float)  # noqa: E731
    ops += [("add", Cone(P(0, 1.2, 0.2), P(0, 1.3, 4.6), 1.0, 1.3), 0.1), ("add", Ellipsoid(P(0, 0.0, 0.15), (0.95, 1.7, 0.95), B), 0.4),
            ("add", Ellipsoid(P(0, -1.6, -0.1), (1.02, 1.5, 0.75), B), 0.4), ("sub", Box(P(0, 1.2, 6.7), (3, 3, 1.3), 0, B), 0.05),
            ("sub", Cone(P(0, 1.3, config.fdm_pick(2.8, 4.7)), P(0, 1.3, 6.0), 0.55, config.fdm_pick(0.8, 0.62)), 0.06),
            ("add", Ellipsoid(P(0, -0.35, -0.75), (1.18, 2.8, 0.38), B), 0.04), ("add", Box(P(0, 1.35, -1.2), (0.95, 0.75, 0.6), 0.15, B), 0.05)]
    for j in range(3):  # creases at the ankle
        ops.append(("sub", _tube([P(-1.2, 0.3, 1.3 + 0.5 * j), P(0, -0.15, 0.95 + 0.5 * j), P(1.2, 0.3, 1.3 + 0.5 * j)], 0.12, 0.12), 0.12))
    an = np.linspace(0, 2 * math.pi, 17)
    ops.append(("add", Tube([P(1.3 * math.cos(t), 1.3 + 1.3 * math.sin(t), 4.9) for t in an], [rf(0.3)] * 17), 0.06))  # turned-down top
    return ops


def build(seed=1802):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.125, 0.128))
    rng = np.random.default_rng(seed)
    W = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 40.0), h)
    ops, neck = body(W)
    for (which, sx), P in LEGS.items():
        ops += leg([W(*q) for q in P], (1.9, 1.0) if which == "hind" else (1.5, 0.95), which == "hind")
    poll, hR = head_frame(W)
    hops, T = head_ops(poll, hR, 1.3)
    f.apply_ops(ops + hops)
    HEAD_TOP = float(T(0, 0.5, 1.5)[2] - H)
    skin = Field.__new__(Field)  # the bare hide: weed and straps are laid on this, not on each other
    skin.h, skin.lo, skin.n, skin.d = f.h, f.lo, f.n, f.d.copy()
    bridle(f, skin, neck, T, hR, W)
    weed(f, skin, neck, T, W, rng)
    # ---- bank, loch and props
    z = ground(H, seed)
    X, Y, _ = f.grid()
    zs = z(X[:, :, 0], Y[:, :, 0]).astype(np.float32)
    rr = np.sqrt(X ** 2 + Y ** 2)[:, :, 0]
    f.apply_ops(props(H, z, rng))
    for k, zk in enumerate(f.axes()[2]):
        f.d[:, :, k] = np.maximum(np.maximum(smin(f.d[:, :, k], (zk - zs) * 0.8, 0.22), (H - 0.6) - zk), rr - (R_top - 0.25))
    f.d[f.d == 0] = 1e-4
    air, n_air = label(f.d >= 0)  # fill the specks of air sealed in between strands and hide
    if n_air > 1:
        f.d[(air > 0) & (air != air[0, 0, -1])] = -0.02
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-6:])
        m = max(parts, key=lambda q: q.volume())
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the poll above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kelpie.py",
#  "items": [
#   {"id": "detail:kelpie", "name": "Kelpie", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/kelpie.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["water"],
#     "features": ["pictish stone", "reversed hooves", "torn bridle", "weed mane", "weed tail"],
#     "gear": ["bridle"],
#     "origin": ["irish", "scottish"],
#     "pose": ["stepping out of a loch, foreleg raised"],
#     "race": ["kelpie"],
#     "role": ["lure"],
#     "weapons": ["bite", "hooves"]}}
#  ]}
# ///

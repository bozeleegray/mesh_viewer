"""Black Shuck, Large, 50 mm base: the great black dog of East Anglian folklore, on the day it is best remembered for. On 4 August
1577 it broke into Holy Trinity, Blythburgh, in a thunderstorm, killed two of the congregation, brought the steeple
down through the roof, and left its claw marks burnt into the church door. Here it stalks out over that door, head
low and jaws open.

Body: lofted sections (`loft.Loft`) for the barrel, neck and skull, with separate muscles over the shoulder, forearm,
thigh and gaskin, and a trace of ribs under the coat. Eyes as big as saucers, a wrinkled muzzle, a full set of fangs and
a lolling tongue; the face is meshed on a finer grid than the rest and set into it.
Coat: every lock is a flat, S-curved blade (`loft.lock`): ruff, raised hackles, belly fringe, breeches and brush.

Base: the oak church door, torn off its hinges, with two rakes of four scorched claw marks; the bell from the fallen
steeple, cracked; a leaning headstone with a winged death's head; masonry and churchyard grass.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold
from scipy.ndimage import label, map_coordinates

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n, _smoothstep
from detailed.loft import Loft, cord, curve, lock, muscle, no_specks

META = {"name": "Black Shuck", "diam": 50.0, "size": "L", "height": 21.0, "color": (92, 94, 106)}
TAGS = {"category": "monster", "race": "black shuck", "creature_type": "fiend", "role": "omen",
        "weapons": ["bite", "claws"], "gear": [], "armor": "none",
        "features": ["saucer eyes", "shaggy", "gaunt", "raised hackles", "church door", "scorched claw marks",
                     "fallen bell", "gravestone"],
        "pose": "stalking, head low, jaws open"}
HEAD_TOP = None
DOOR = (-0.4, -9.6, 9.0)  # centre and yaw (degrees) of the door
DOOR_TOP = 1.95


class _Door:
    """Pointed church door lying on the grass, apex to the front, its near end splintered off. (u, v) is its own
    frame: v along the planks, toward the apex."""
    HW, L0, L1 = 8.6, -9.0, 11.4

    def __init__(self, V, seed):
        a = math.radians(DOOR[2])
        self.c, self.s = math.cos(a), math.sin(a)
        self.V, self.n = V, Noise2(0.5, seed)
        self.rakes = []

    def uv(self, x, y):
        dx, dy = x - DOOR[0], y - DOOR[1]
        return dx * self.c + dy * self.s, dx * self.s - dy * self.c

    def xy(self, u, v):
        return DOOR[0] + u * self.c + v * self.s, DOOR[1] + u * self.s - v * self.c

    def edge(self, u, v):
        """Signed distance (roughly) to the outline."""
        arc = np.hypot(np.abs(u) + 5.4, np.maximum(v - 0.6, 0)) - (self.HW + 5.4)  # two-centred arch
        jag = self.L0 + 1.7 * np.sin(2.3 * np.floor((u + 8.6) / 2.15) + 0.6) + 0.5 * np.abs(np.mod(u * 1.3, 1.0) - 0.5)
        return np.maximum(arc, jag - v)

    def prim(self):
        g = config.fdm_pick(0.17, 0.24)

        def fn(X, Y, Z):
            u, v = self.uv(X, Y)
            top = DOOR_TOP + 0.045 * self.n(u * 2.2, v * 0.28)  # grain
            pl = np.abs(np.mod(u + 8.6 + 1.075, 2.15) - 1.075)
            top = top - 0.26 * np.exp(-(pl / g) ** 2)
            for pts in self.rakes:  # scorched claw marks: a deep groove with a blistered lip
                d = np.min([np.hypot(u - a, v - b) / w for a, b, w in pts], 0)
                top = top - 0.75 * np.exp(-(d / 0.42) ** 2) + 0.14 * np.exp(-((d - 1.0) / 0.3) ** 2)
            return smax(self.edge(u, v), Z - self.V(0, 0, 0)[2] - top, 0.15) * 0.8
        lo, hi = self.V(-13.5, -23.6, 0.2), self.V(13.5, 3.5, DOOR_TOP + 0.6)
        return Func(fn, lo, hi)

    def rake(self, u, v, L, lean, sp=1.6):
        for i in range(4):
            k = i - 1.5
            n = L * (1 - 0.1 * abs(k) - 0.05 * i)
            self.rakes.append([(u + k * sp + lean * t * n + 0.25 * math.sin(2.2 * t), v + n * t - 0.3 * abs(k),
                                config.fdm_pick(0.95, 1.05) * (0.35 + 0.65 * math.sin(math.pi * min(1, 0.12 + 0.85 * t)))) for t in np.linspace(0, 1, 26)])

    def iron(self, f):
        """Strap hinges with split curling ends, studs and a ring handle."""
        z = DOOR_TOP + 0.05
        P = lambda u, v, dz=0.0: self.V(*self.xy(u, v), z + dz)  # noqa: E731
        for v in (-4.6, 4.4):
            f.add(Loft([(*P(u, v), 0.3, w, w) for u, w in ((-8.0, 0.75), (-4, 0.66), (1, 0.58), (4.4, 0.5))], self.dirv(), n=24, blade=True), k=0.08)
            for sg in (-1, 1):
                f.add(cord([P(4.0, v), P(5.2, v + sg * 0.6), P(6.1, v + sg * 1.4), P(5.8, v + sg * 2.1), P(5.1, v + sg * 1.8)], [0.4, 0.4, 0.38, 0.38, 0.42]), k=0.08)
            for u in (-7.2, -4.6, -2.0, 0.6, 3.2):
                f.add(Sphere(P(u, v, 0.28), 0.42), k=0.06)
        for v in (-1.8, 1.4, 7.4):
            for i in range(8):
                u = -7.52 + 2.15 * i
                if self.edge(u, v) < -0.8 and all(np.hypot(a - u, b - v) > 1.1 for pts in self.rakes for a, b, _w in pts):
                    f.add(Sphere(P(u, v, 0.02), 0.42), k=0.06)

    def dirv(self):
        return np.array([self.s, -self.c, 0.0])


class _Land:
    """Churchyard turf as a height field above the base top, level under the paws."""

    def __init__(self, R_top, seed, level):
        self.R, self.level = R_top - 0.25, level
        self.n1, self.n2, self.n3 = Noise2(4.6, seed), Noise2(1.4, seed + 1), Noise2(0.55, seed + 2)

    def top(self, x, y):
        h = 0.95 + 0.3 * self.n1(x, y) + 0.2 * self.n2(x, y) + 0.09 * self.n3(x, y)
        h = h + 1.0 * np.exp(-((x - 14.0) ** 2 + (y - 11.5) ** 2) / 26.0)  # grave mound
        for px, py, pr in self.level:
            w = _smoothstep(pr + 1.0, pr, np.hypot(x - px, y - py))
            h = h * (1 - w) + 0.9 * w
        w = _smoothstep(self.R + 0.1, self.R - 1.6, np.hypot(x, y)) ** 0.6
        return h * w - 0.15 * (1 - w)

    def at(self, x, y):
        return float(self.top(np.array([float(x)]), np.array([float(y)]))[0])


def _paw(f, wr, c, yaw, s=1.0):
    """A big splayed paw: c is the middle of the sole. `s` scales it."""
    a = math.radians(yaw)
    F, S = np.array([math.sin(a), -math.cos(a), 0]), np.array([math.cos(a), math.sin(a), 0])
    up = np.array([0, 0, 1.0])
    f.add(Cone(wr, c + up * 1.15 * s - F * 0.4, 1.2 * s, 1.35 * s), k=0.5)
    f.add(Ellipsoid(c + up * 0.85 * s, (1.75 * s, 1.75 * s, 0.95 * s), rot_matrix(0, 0, yaw)), k=0.5)
    for k, spread, L in ((-1.5, -0.3, 1.35), (-0.5, -0.09, 1.85), (0.5, 0.09, 1.85), (1.5, 0.3, 1.35)):
        d = _n(F + S * spread)
        r = c + S * k * 0.98 * s + F * 0.3 * s
        kn = r + d * L * 0.45 * s + up * 1.35 * s
        tip = r + d * L * s + up * 0.62 * s
        f.add(Cone(r + up * 1.0 * s, kn, 0.84 * s, 0.9 * s), k=0.22)
        f.add(Cone(kn, tip, 0.88 * s, 0.78 * s), k=0.12)
        cl = tip + d * 0.35 * s + up * 0.18 * s
        rt = config.fdm_pick(0.2, 0.42)
        f.add(cord([cl, cl + d * 0.75 * s + up * 0.08, cl + d * 1.3 * s - up * 0.65 * s], [0.46, max(rt, 0.38), rt]), k=0.08)


def _head(f, L):
    """Head in the frame L (x its left, -y toward the nose)."""
    P, up = L.p, L.R[:, 2]
    row = lambda y, z, w, a, b: (*P((0, y, z)), w * L.s, a * L.s, b * L.s)  # noqa: E731
    f.add(Loft([row(2.2, 0.0, 2.0, 1.6, 2.0), row(0, 0.25, 2.6, 1.9, 2.3), row(-2.0, 0.25, 2.3, 1.6, 2.0), row(-3.5, -0.1, 1.85, 1.5, 1.45),
                row(-5.4, -0.3, 1.62, 1.35, 1.25), row(-7.1, -0.35, 1.6, 1.3, 1.25), row(-8.1, -0.45, 1.2, 1.05, 0.95)], up, n=18), k=0.7)
    # lower jaw, swung open about the corner of the mouth
    J = Local(P((0, -0.6, -1.5)), L.R @ rot_matrix(33, 0, 0), L.s)
    jp = lambda y, z, w, a, b: (*J.p((0, y, z)), w * L.s, a * L.s, b * L.s)  # noqa: E731
    f.add(Loft([jp(0.8, 0.0, 2.1, 0.9, 1.3), jp(-1.6, -0.3, 1.85, 0.6, 1.35), jp(-4.0, -0.4, 1.5, 0.55, 1.1), jp(-5.9, -0.4, 1.38, 0.55, 1.0), jp(-7.0, -0.3, 1.0, 0.5, 0.8)], up, n=16), k=0.5)
    f.sub(J.ell((0, -4.0, 0.42), (0.92, 3.0, 0.5)), k=0.15)  # floor of the mouth
    f.sub(L.ell((0, -4.6, -1.75), (0.95, 2.9, 0.42)), k=0.15)  # palate
    f.sub(L.cone((0, -1.6, -1.7), (0, -4.0, -2.3), 0.85, 0.9), k=0.3)  # throat
    tr = config.fdm_pick(0.17, 0.36)
    for sx in (-1, 1):
        f.add(L.ell((sx * 1.75, -0.9, -0.95), (0.85, 1.75, 1.35)), k=0.5)  # jaw muscle
        f.add(L.cone((sx * 2.25, -0.8, -0.1), (sx * 1.6, -3.4, -0.25), 0.55, 0.4), k=0.35)  # cheekbone
        # flews: the upper lip, folded back off the teeth and joined to the lower one behind them
        f.add(cord([P(q) for q in ((sx * 1.62, -2.2, -2.3), (sx * 1.78, -3.4, -1.7), (sx * 1.68, -5.0, -1.4), (sx * 1.58, -6.9, -1.45), (sx * 0.95, -8.15, -1.2))], [0.42, 0.45, 0.45, 0.5, 0.4]), k=0.22)
        f.add(cord([P((sx * 1.62, -2.2, -2.3))] + [J.p(q) for q in ((sx * 1.62, -3.0, 0.1), (sx * 1.42, -4.8, 0.08), (sx * 1.2, -6.2, 0.08))], [0.42, 0.36, 0.33, 0.3]), k=0.2)
        # wrinkles up the side of the muzzle
        for j in range(4):
            y = -4.1 - 0.85 * j
            f.sub(cord([P((sx * x, y + dy, z)) for x, dy, z in ((0.25, 0.25, 1.15 - 0.05 * j), (1.0, 0.0, 0.8), (1.6, 0.15, 0.1), (1.7, 0.5, -0.6))], [0.12, 0.22, 0.22, 0.1]), k=0.18)
        # teeth
        for y, l, r in ((-7.4, 1.95, 0.5), (-6.3, 0.75, 0.36), (-5.4, 0.9, 0.4), (-4.45, 1.0, 0.43), (-3.5, 0.8, 0.4)):
            x = 1.22 if y > -7.0 else 1.08
            f.add(L.cone((sx * x, y, -1.35), (sx * (x + 0.05), y + 0.12 * l, -1.55 - l), r, tr), k=0.05)
        for y, l, r in ((-6.35, 1.75, 0.46), (-5.3, 0.75, 0.36), (-4.4, 0.85, 0.38), (-3.5, 0.75, 0.36)):
            x = 1.14 if y > -6.0 else 0.92
            f.add(J.cone((sx * x, y, 0.0), (sx * (x + 0.05), y + 0.1, 0.2 + l), r, tr), k=0.05)
        for x in (0.22, 0.62):
            f.add(L.cone((sx * x, -8.0 + 0.4 * x, -1.2), (sx * x, -8.05 + 0.4 * x, -1.95), 0.27, max(tr, 0.2)), k=0.04)
            f.add(J.cone((sx * x * 0.85, -7.05 + 0.4 * x, 0.0), (sx * x * 0.85, -7.05 + 0.4 * x, 0.6), 0.26, max(tr, 0.2)), k=0.04)
        # saucer eye: socket, great domed ball, lids, burning ring and pupil
        e = np.array([sx * 1.42, -2.75, 0.78])
        a = _n(np.array([sx * 0.62, -1.0, 0.18]))
        f.sub(L.ell(e + a * 0.5, (1.15, 1.0, 1.05)), k=0.3)
        f.add(L.sphere(e, 1.02), k=0.0)
        v = _n(np.array([0, 0, 1.0]) - a * a[2])
        w = np.cross(a, v)
        circ = lambda r, d, n=17: [P(e + a * d + r * (w * math.cos(q) + v * math.sin(q))) for q in np.linspace(0, 2 * math.pi, n)]  # noqa: B023,E731
        f.add(cord(circ(0.98, 0.32), [0.25] * 17), k=0.14)
        f.sub(cord(circ(0.5, 0.9), [0.13] * 17), k=0.05)
        # brow: heavy, drawn down to the nose
        f.add(L.cone((sx * 1.55, -1.2, 1.25), (sx * 0.55, -3.6, 1.35), 0.5, 0.42), k=0.6)
        # nostril
        f.add(L.ell((sx * 0.5, -8.25, 0.3), (0.62, 0.65, 0.58)), k=0.2)
        f.sub(L.ell((sx * 0.62, -8.85, 0.27), (0.27, 0.36, 0.23), rot_matrix(0, sx * 25, 0)), k=0.06)
        # ears laid back, the left one torn
        b, tip = np.array([sx * 1.75, 0.6, 1.5]), np.array([sx * 3.5, 4.0, 3.3])
        ax, op = _n(tip - b), _n(np.array([sx * 0.75, -0.9, 0.6]))
        op = _n(op - ax * (op @ ax))
        wd, ln = np.cross(ax, op), np.linalg.norm(tip - b)
        th = config.fdm_pick(0.42, 0.58)
        q = lambda t, dz=0.0: b + ax * ln * t + op * (dz - 0.3 * math.sin(math.pi * t))  # noqa: B023,E731
        f.add(Loft([(*P(q(t)), th, k, k) for t, k in zip(np.linspace(0, 1, 5), (1.15, 1.3, 1.1, 0.8, config.fdm_pick(0.35, 0.58)))], L.R @ wd, n=16, blade=True), k=0.25)
        f.sub(Loft([(*P(q(t, th + 0.2)), 0.36, k, k) for t, k in zip(np.linspace(0.08, 0.8, 4), (0.75, 0.85, 0.65, 0.4))], L.R @ wd, n=12, blade=True), k=0.15)
        if sx > 0:
            f.sub(L.cone(q(0.62) + wd * 1.5, q(0.55) + wd * 0.35, 0.62, 0.2), k=0.05)
    f.sub(L.cone((0, -8.95, 0.1), (0, -8.45, -1.2), 0.14), k=0.08)  # philtrum
    f.sub(L.cone((0, -0.6, 2.3), (0, -3.6, 1.35), 0.2, 0.25), k=0.4)  # furrow between the brows
    # tongue: up out of the floor, over the teeth on its left and hanging
    f.add(Loft([(*J.p(q), t, w, w) for q, t, w in (((0, -1.6, 0.2), 0.45, 0.7), ((0.05, -3.6, 0.5), 0.36, 0.9), ((0.25, -5.7, 0.95), 0.32, 0.95), ((0.5, -7.5, 0.7), 0.32, 1.05),
                                                   ((0.8, -8.1, -0.5), 0.33, 1.1), ((0.95, -7.9, -1.8), 0.33, 0.8))], L.R[:, 0], n=26, blade=True), k=0.06)


def _bell(f, V, land):
    """The bell out of the steeple, on its side in the turf with a crack up from the lip."""
    x, y = -14.6, 5.2
    ax = _n(np.array([-0.62, -0.72, 0.16]))  # crown to mouth
    c = V(x, y, land.at(x, y) + 3.1)
    s = _n(np.cross(ax, (0, 0, 1.0)))
    u = np.cross(s, ax)
    prof = curve([(-4.4, 0.6), (-4.0, 2.0), (-3.0, 2.55), (0.0, 2.95), (2.4, 3.7), (3.9, 4.9), (4.4, 5.1)], 60)
    wall = config.fdm_pick(0.95, 1.2)

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        t, p, q = (sum(d[i] * a[i] for i in range(3)) for a in (ax, s, u))
        r, th = np.hypot(p, q), np.arctan2(q, p)
        R = np.interp(t, prof[:, 0], prof[:, 1])
        band = sum(0.2 * np.exp(-((t - b) / 0.2) ** 2) for b in (-2.6, -1.0, 2.6, 3.5))
        lett = 0.2 * _smoothstep(0.62, 0.5, np.abs(t + 1.8)) * (np.abs(np.mod(th * 13 / math.pi, 1.0) - 0.5) < 0.27)
        out = np.maximum((r - R - band - lett) * 0.72, np.abs(t) - 4.4)
        inn = np.maximum((r - R + wall) * 0.72, -t - 3.2)
        crack = np.abs(th - 1.15 - 0.1 * np.sin(t * 3.1)) * r - 0.28 * _smoothstep(-0.6, 4.4, t) - 0.02
        return np.maximum(smax(out, -inn, 0.15), -np.maximum(crack, -t - 0.4))
    f.add(Func(fn, c - 7.4, c + 7.4), k=0.12)
    for a in (-0.8, 0.0, 0.8):  # canons (the loops it hung from)
        b = c - ax * 4.3
        f.add(cord([b + s * a * 0.6, b - ax * 1.1 + s * a * 1.6, b - ax * 1.5 + s * a, b - ax * 1.1 + u * 0.7, b + u * 0.6], [0.5] * 5), k=0.1)
    e = c + ax * 3.9 - u * 2.9
    f.add(cord([c - ax * 2.6, c + ax * 1.0 - u * 1.4, e], [0.5, 0.55, 0.6]), k=0.1)  # clapper
    f.add(Sphere(e, 1.05), k=0.15)


def _headstone(f, V, land):
    """Leaning headstone: shouldered top, winged death's head, lines of lettering."""
    x, y = 14.4, 12.4
    M = rot_matrix(-9, 7, 24)
    c = V(x, y, land.at(x, y) + 4.6)
    n1, n2 = Noise3(1.9, 3), Noise3(0.6, 4)
    amp = 0.36

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        a, b, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        aa = np.abs(a)
        slab = np.maximum(aa - 4.0, w - 3.6)
        lobes = np.minimum(np.hypot(a, w - 3.4) - 2.7, np.hypot(aa - 3.2, w - 3.6) - 0.8)
        q = smax(np.minimum(slab, lobes), np.abs(b) - 0.95, 0.2)
        inner = np.minimum(np.maximum(aa - 3.35, w - 2.9), np.hypot(a, w - 3.4) - 2.1)
        face = _smoothstep(0.55, 0.15, np.abs(b + 0.95))
        cut = np.exp(-(inner / 0.16) ** 2)  # border
        for i, (z, L) in enumerate(((0.9, 2.4), (-0.1, 2.7), (-1.1, 2.0), (-2.1, 2.5))):
            word = np.abs(np.mod(a * 1.45 + 0.37 * i, 1.0) - 0.5) < 0.36
            cut = np.maximum(cut, _smoothstep(0.32, 0.2, np.abs(w - z)) * (aa < L) * word)
        chip = np.hypot(a - 4.1, w - 3.9) - 1.0 + 0.3 * n1(X, Y, Z)
        q = q + 0.12 * n1(X, Y, Z) + 0.05 * n2(X, Y, Z) + amp * cut * face
        return np.maximum(q, -chip) * 0.8
    f.add(Func(fn, c - 7.6, c + 7.6), k=0.25)
    L = Local(c, M)
    f.add(L.ell((0, -1.0, 3.95), (0.95, 0.6, 0.95)), k=0.05)  # skull
    f.add(L.box((0, -1.1, 3.05), (0.55, 0.42, 0.42), 0.15), k=0.1)
    for sx in (-1, 1):
        f.sub(L.ell((sx * 0.4, -1.6, 3.9), (0.28, 0.35, 0.3)), k=0.04)
        for j in range(3):  # wing feathers
            f.add(L.cone((sx * 0.9, -0.95, 3.75 - 0.42 * j), (sx * (2.0 - 0.1 * j), -0.95, 4.3 - 0.72 * j), 0.34, 0.27), k=0.03)


def build(seed=1577):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.165, 0.168))
    rng = np.random.default_rng(seed)
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top - 0.5, -24.9, H - 0.6), (R_top + 0.5, 24.9, H + 27.0), h)

    # ---- barrel, high at the withers and tucked up behind; neck carried low
    barrel = Loft([(*V(0, 14.6, 14.6), 1.9, 1.9, 2.3), (*V(0, 12.0, 15.6), 3.3, 2.7, 3.2), (*V(0, 8.0, 16.0), 3.2, 2.3, 3.1),
                   (*V(0, 3.6, 15.9), 3.7, 2.8, 4.3), (*V(0, -1.0, 15.7), 4.5, 3.7, 5.6), (*V(0, -5.0, 15.9), 4.2, 4.3, 5.5),
                   (*V(0, -8.0, 15.6), 3.1, 3.4, 4.2)], (0, 0, 1.0), n=36)
    f.add(barrel, k=0.0)
    neck = Loft([(*V(0, -4.4, 17.0), 3.4, 3.4, 4.4), (*V(0.1, -8.2, 17.6), 3.1, 3.0, 3.7), (*V(0.0, -11.2, 17.2), 2.8, 2.5, 3.1), (*V(-0.3, -13.8, 16.4), 2.4, 2.0, 2.5)], (0, 0, 1.0), n=26)
    f.add(neck, k=1.5)
    # ---- legs: joints above the base top; the forefeet stand on the door
    q = lambda sx, *a: [V(sx * x, y, z) for x, y, z in a]  # noqa: E731
    zt = DOOR_TOP - 0.1
    fore = {1: q(1, (3.0, -6.6, 13.6), (4.4, -5.0, 9.8), (4.5, -10.6, 5.6), (4.7, -13.0, zt)),
            -1: q(-1, (3.0, -5.4, 13.4), (4.3, -1.6, 9.8), (4.5, -3.0, 4.9), (4.6, -4.8, zt))}
    hind = {1: q(1, (2.7, 11.8, 15.0), (4.3, 7.0, 10.2), (4.1, 12.4, 6.2), (4.3, 10.4, 0.8)),
            -1: q(-1, (2.7, 12.4, 15.0), (4.3, 9.6, 9.6), (4.1, 16.6, 6.6), (4.3, 16.2, 0.8))}
    for sx in (-1, 1):
        sh, el, wr, pa = fore[sx]
        f.add(muscle(barrel.surf(0.80, 24, sx, -0.9), sh + np.array([sx * 0.5, 0, -0.6]), 1.35, 2.5, 0.62), k=0.7)  # shoulder blade
        f.add(muscle(sh + np.array([0, -1.0, 0.6]), el, 1.6, 2.1, 0.75), k=0.6)
        f.add(muscle(barrel.surf(0.66, 82, sx, -0.6), el + np.array([0, 0.8, 0.3]), 1.2, 1.7, 0.6), k=0.6)  # triceps
        f.add(Sphere(el + np.array([0, 0.7, 0.2]), 1.05), k=0.4)
        f.add(Cone(el, wr, 1.45, 1.05), k=0.5)
        f.add(muscle(el, el + (wr - el) * 0.75, 1.55, 1.75, 0.55), k=0.4)
        f.add(Ellipsoid(wr, (1.15, 1.15, 1.2)), k=0.3)
        f.add(cord([wr + (el - wr) * 0.5 + (0, -1.05, 0), wr + (0, -0.9, 0.4), (wr + pa) / 2 + (0, -0.7, 0.8)], [0.3, 0.32, 0.3]), k=0.25)
        _paw(f, wr, pa, sx * 6, 1.05)
        hp, st, ho, pa = hind[sx]
        f.add(muscle(hp + np.array([0, 1.0, 1.4]), st + np.array([0, 0.5, 0.2]), 2.2, 3.3, 0.62), k=0.9)
        f.add(muscle(hp + np.array([0, 2.2, 0]), st + (ho - st) * 0.45 + np.array([0, 0.9, 0.5]), 1.5, 1.7, 0.6), k=0.7)
        f.add(Sphere(st, 1.45), k=0.6)
        f.add(muscle(barrel.surf(0.40, 112, sx, -1.0), st + np.array([-sx * 0.8, 0.2, 0.5]), 0.9, 1.5, 0.6), k=1.0)  # flank fold
        f.add(Cone(st, ho, 1.5, 0.9), k=0.5)
        f.add(muscle(st + np.array([sx * 0.2, 0.3, 0.1]), st + (ho - st) * 0.65, 1.35, 1.65, 0.6), k=0.5)
        f.add(Cone(ho + (st - ho) * 0.5 + np.array([0, 1.4, 0.9]), ho + np.array([0, 0.85, 0.6]), 0.5, 0.55), k=0.3)  # Achilles tendon
        f.add(Ellipsoid(ho, (0.95, 1.15, 1.2)), k=0.25)
        w = pa + np.array([0, 0.6, 2.1])
        f.add(Cone(ho, w, 0.98, 1.0), k=0.3)
        _paw(f, w, pa, sx * 5, 1.0)
        # ribs behind the shoulder, hip bone
        for j in range(5):
            t0 = 0.40 + 0.052 * j
            pts = [barrel.surf(t0 + 0.03 * math.cos(math.radians(a)), a, sx, 0.28) for a in range(48, 146, 12)]
            f.sub(cord(pts, [0.12 + 0.34 * math.sin(math.pi * (i + 1) / (len(pts) + 1)) for i in range(len(pts))]), k=0.55)
        p = barrel.surf(0.24, 42, sx, -0.3)
        f.add(muscle(p + np.array([0, -1.2, 0]), p + np.array([0, 1.5, 0]), 0.75, 0.9), k=0.5)
    for i in range(9):  # knobs of the spine over the loins
        f.add(Sphere(barrel.surf(0.14 + 0.05 * i, 0, 1, -0.12), 0.62), k=0.3)

    X, Y, Zg = f.grid()  # short coat: fine streaks running back and down
    band = np.abs(f.d) < 0.5
    Q = [np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg)]
    al, ac = 0.8 * Q[1] - 0.6 * Q[2], 0.6 * Q[1] + 0.8 * Q[2]
    f.d[band] += (config.fdm_pick(0.12, 0.08) * Noise3(0.62, seed)(Q[0], 0.22 * al, ac) + 0.04 * Noise3(1.7, seed + 5)(*Q)).astype(np.float32)

    # ---- the coat
    def tuft(o, nrm, flow, L, w, lift=0.45, k=0.16, t=0.36, droop=0.35):
        nrm = _n(nrm)
        for _ in range(3):  # root it on the surface
            o = o - nrm * float(np.clip(f.sample([o])[0], -0.25, 1.0))
        flow = _n(flow - nrm * (flow @ nrm))
        d = _n(flow + nrm * lift + rng.uniform(-0.1, 0.1, 3))
        b = _n(flow - nrm * 0.12 + np.array([0, 0, -droop]) + rng.uniform(-0.12, 0.12, 3))
        f.add(lock(o - nrm * 0.25, d, L * rng.uniform(0.85, 1.15), w * rng.uniform(0.85, 1.15), np.cross(d, nrm), b, t=t, n=9,
                   wob=rng.uniform(0.04, 0.1) * rng.choice((-1, 1))), k=k)

    def on(lf, t, ang, sx):
        a = lf.surf(t, ang, sx)
        return a, _n(lf.surf(t, ang, sx, 0.5) - a), lf.at(t)[1]
    down = np.array([0, 0, -1.0])
    # ruff: rings of long locks from the shoulders to behind the ears, longest under the throat
    for i, t in enumerate(np.linspace(0.14, 0.95, 8)):
        n = 8
        for sx in (-1, 1):
            for j in range(n):
                ang = 12 + (j + 0.5 * (i % 2)) * 158 / n
                o, nr, T = on(neck, t, ang, sx)
                a = math.radians(ang)
                tuft(o, nr, -T * 1.0 + down * (0.35 + 0.6 * math.sin(a)), 3.5 + 1.1 * (ang > 120), 0.95, 0.5)
    # shoulders and brisket
    for t, a0, a1, n in ((0.88, 50, 175, 6), (0.79, 30, 175, 8), (0.70, 25, 60, 3), (0.70, 125, 176, 3)):
        for sx in (-1, 1):
            for ang in np.linspace(a0, a1, n):
                o, nr, T = on(barrel, t, ang, sx)
                tuft(o + nr * 0.3 * (ang < 110), nr, -T + down * 0.7, 3.3, 0.95, 0.45)
    # belly fringe
    for t in np.linspace(0.30, 0.66, 9):
        for sx in (-1, 1):
            o, nr, T = on(barrel, t + 0.012 * sx, 160, sx)
            tuft(o, nr, -T * 0.8 + down * 0.6, 2.9, 0.8, 0.5, droop=0.8)
    # hackles, standing up along the whole back
    for row, (off, n) in enumerate(((0, 17), (15, 16), (-15, 16))):
        for t in np.linspace(0.10, 0.93, n) + 0.02 * (row % 2):
            o, nr, T = on(barrel, min(t, 0.96), abs(off), 1 if off >= 0 else -1)
            L = (2.2 + 2.0 * _smoothstep(0.25, 0.75, t)) * (1.0 if row == 0 else 0.85)
            tuft(o, nr, -T, float(L), 0.75, 1.15, droop=-0.1)
    # short locks lying close over loins, rump and flanks
    for i, t in enumerate(np.linspace(0.05, 0.56, 10)):
        for sx in (-1, 1):
            for ang in np.arange(32 + 9 * (i % 2), 62 if t > 0.36 else 118, 19):
                o, nr, T = on(barrel, t, ang, sx)
                tuft(o + nr * (0.5 * math.exp(-((t - 0.2) / 0.1) ** 2) * (ang > 45)), nr, -T + down * 0.5, 2.0, 0.72, 0.16, t=0.3)
    # breeches, thighs, elbows and hocks
    for sx in (-1, 1):
        hp, st, ho, _pa = hind[sx]
        for i in range(5):
            for j in range(3):
                o = hp + (ho - hp) * (0.12 + 0.13 * i) + np.array([sx * (1.9 - 0.75 * j), 1.9 + 0.35 * j - 0.1 * i, 0.4])
                tuft(o, np.array([sx * (0.9 - 0.4 * j), 0.8, 0.0]), np.array([0, 0.55, -1.0]), 3.0 - 0.2 * i, 0.85, 0.4)
        for i in range(5):
            for j in range(4):
                o = hp + (st - hp) * (-0.1 + 0.24 * i) + np.array([sx * 1.95, 2.0 - 1.35 * j - 0.6 * (i % 2), 1.4 - 0.3 * j])
                tuft(o, np.array([sx * 1.0, -0.1 * j, 0.15]), np.array([0, 0.75, -0.8]), 2.6, 0.85, 0.3)
        for i in range(3):
            tuft(ho + (st - ho) * (0.05 + 0.2 * i) + np.array([0, 0.8, 0.5]), np.array([sx * 0.2, 1.0, 0.1]), down, 1.9, 0.6, 0.45)
        sh, el, wr, _pa = fore[sx]
        for i in range(5):
            o = el + (wr - el) * (0.17 * i - 0.05) + np.array([sx * 0.2 * (i % 2), 1.2, 0.1])
            tuft(o, np.array([sx * 0.15, 1.0, -0.1]), np.array([0, 0.4, -1.0]), 2.7 - 0.25 * i, 0.72, 0.5)
        for i in range(3):
            for j in range(3):
                o = sh + (el - sh) * (0.1 + 0.3 * i) + np.array([sx * 1.65, 1.2 - 1.2 * j, 0.3])
                tuft(o, np.array([sx * 1.0, 0.0, 0.1]), np.array([0, 0.6, -1.0]), 2.7, 0.85, 0.3)
    # ---- brush: low, swung to its left
    tl = Loft([(*V(0, 14.4, 15.4), 1.3, 1.3, 1.3), (*V(0.3, 17.0, 14.6), 1.25, 1.25, 1.25), (*V(1.2, 19.0, 11.6), 1.3, 1.3, 1.3), (*V(2.6, 20.2, 8.4), 1.2, 1.2, 1.2),
               (*V(4.8, 20.6, 6.4), 0.95, 0.95, 0.95), (*V(7.4, 19.8, 6.4), 0.6, 0.6, 0.6)], None, n=20)
    f.add(tl, k=0.6)
    for i in range(40):
        t = 0.05 + 0.93 * i / 39
        c, T, U, S, r = tl.at(t)
        a = 2.4 * i
        e = U * math.cos(a) + S * math.sin(a)
        d = _n(T + e * 0.5)
        f.add(lock(c + e * r[0] * 0.55, d, (3.6 + 1.6 * math.sin(math.pi * t)) * rng.uniform(0.9, 1.1), 0.9, np.cross(d, e), _n(T * 1.0 + e * 0.15 + down * 0.25), n=9, wob=0.07 * (1 if i % 2 else -1)), k=0.16)

    # ---- the churchyard
    level = [(*hind[sx][3][:2], 2.2) for sx in (-1, 1)]
    land = _Land(R_top, seed, level)
    f.add(Func(lambda X, Y, Z: (Z - H - land.top(X, Y)) * 0.8, (-R_top, -R_top, H - 0.6), (R_top, R_top, H + 3.2)), k=0.1)
    door = _Door(V, seed)
    door.rake(-4.9, -1.6, 8.6, 0.5)
    door.rake(0.6, -7.2, 9.0, 0.45)
    f.add(door.prim(), k=0.05)
    door.iron(f)
    _bell(f, V, land)
    _headstone(f, V, land)
    for x, y, s in ((-10.6, 14.6, 1.7), (-7.6, 18.6, 1.3), (15.8, 2.4, 1.5), (18.8, -1.2, 1.0), (12.8, 4.6, 0.9), (-13.4, 12.6, 1.0), (17.0, -9.6, 1.1), (-17.6, -5.2, 0.9)):  # masonry
        M = rot_matrix(rng.uniform(-22, 22), rng.uniform(-22, 22), rng.uniform(0, 180))
        c = V(x, y, land.at(x, y) + 0.35 * s)
        f.add(Box(c, (1.35 * s, 0.95 * s, 0.75 * s), 0.18, M), k=0.1)
        f.sub(Box(c + M @ np.array([1.3 * s, 0.9 * s, 0.7 * s]), (0.5 * s,) * 3, 0.1, rot_matrix(30, 40, 20)), k=0.08)
    for x, y, s in ((-20.6, 0.6, 1.0), (-12.8, -15.6, 1.0), (12.6, -14.8, 1.0), (19.4, 7.0, 1.0), (10.4, 9.2, 0.9), (17.4, 14.4, 0.9), (-15.6, 14.2, 1.0),
                    (10.2, 16.8, 0.9), (-3.0, 21.6, 0.9), (20.4, -5.6, 0.9), (-9.6, 9.4, 0.8), (-14.8, -9.8, 0.8)):  # grass
        c = V(x, y, land.at(x, y) - 0.25)
        m = config.fdm_pick(11, 6)
        for j in range(m):
            q0, w = 2.4 * j + x, math.sqrt((j + 0.3) / m)
            d = np.array([math.cos(q0), math.sin(q0), 0]) * w
            if math.hypot(x, y) > 18.5:  # near the rim: lean in
                o = np.array([x, y, 0]) / math.hypot(x, y)
                d = d - 0.85 * o * max(0.0, float(d @ o))
            f.add(lock(c + d * 0.8 * s, d * 0.3 + (0, 0, 1.0), s * rng.uniform(3.0, 4.4) * (1.1 - 0.3 * w), config.fdm_pick(0.42, 0.5), (-math.sin(q0), math.cos(q0), 0), d * 1.3 + (0, 0, 0.45), t=0.28, n=7, wob=0.0), k=0.06)

    # ---- the face, on this grid and once more on a finer one
    HL = Local(V(-0.5, -12.4, 16.7), rot_matrix(0, 0, -14) @ rot_matrix(12, 0, 0) @ rot_matrix(0, -5, 0), 1.24)

    def face(g):
        st = np.random.default_rng(seed + 9)
        _head(g, HL)
        for sx in (-1, 1):  # cheek tufts and the hair between the ears
            for j in range(5):
                o = HL.p((sx * (2.35 - 0.1 * j), 0.6, 0.9 - 0.8 * j))
                d = HL.R @ np.array([sx * 0.6, 0.9, -0.25 - 0.1 * j])
                g.add(lock(o, d, 3.0 * st.uniform(0.9, 1.1), 0.8, HL.R @ np.array([0, 0.3, 1.0]), HL.R @ np.array([sx * 0.15, 1.0, -0.5]), n=9), k=0.15)
        for x in (-0.9, 0.0, 0.9):
            g.add(lock(HL.p((x, -0.3, 1.9)), HL.R @ np.array([0.1 * x, 0.8, 0.7]), 3.2, 0.75, HL.R @ np.array([1.0, 0, 0]), HL.R @ np.array([0.1 * x, 1.0, -0.05]), n=9), k=0.15)

    lo, hi = np.array([-3.0, -10.2, -8.4]), np.array([3.0, -0.6, 3.0])  # the box (head frame) taken from the fine grid
    cor = np.array([HL.p((x, y, z)) for x in (lo[0], hi[0]) for y in (lo[1], hi[1]) for z in (lo[2], hi[2])])
    g = Field(cor.min(0) - 0.4, cor.max(0) + 0.4, config.vox(0.1))
    ax = [np.clip((a - f.lo[k]) / f.h, 0, f.n[k] - 1) for k, a in enumerate(g.axes())]
    g.d = map_coordinates(np.minimum(f.d, 5.0), np.stack(np.meshgrid(*ax, indexing="ij")).astype(np.float32), order=1).astype(np.float32)
    face(f)
    face(g)

    if config.FDM:
        f.d -= 0.04
        g.d -= 0.04
    Xg, Yg, Zg = f.grid()
    f.d = np.maximum(f.d, np.maximum((H - 0.55) - Zg, np.where(Zg < H + 1.5, np.hypot(Xg, Yg) - (R_top - 0.2), -9.0))).astype(np.float32)
    f.d = np.maximum(f.d, np.hypot(Xg, Yg) - (R - 0.25)).astype(np.float32)
    for q in (f, g):  # fill the air pockets left where locks and muscles overlap: air not joined to the outside
        air, _ = label(np.pad(q.d >= 0, 1, constant_values=q is f))
        rim = np.unique(np.r_[air[1].ravel(), air[-2].ravel(), air[:, 1].ravel(), air[:, -2].ravel(), air[:, :, 1].ravel(), air[:, :, -2].ravel(), air[0, 0, 0]])
        q.d[~np.isin(air[1:-1, 1:-1, 1:-1], rim) & (q.d >= 0)] = -0.5 * q.h
    HEAD_TOP = float(HL.p((0, -0.2, 2.15))[2] - H)
    box = lambda e: Manifold.cube([float(v) for v in (hi - lo) * HL.s + 2 * e], True).transform(np.column_stack([HL.R, HL.p((lo + hi) / 2)]))  # noqa: E731
    m = (f.to_manifold() - box(-0.03)) + (g.to_manifold() ^ box(0.0))
    m = no_specks(m)
    parts = m.decompose()
    if len(parts) > 1:
        print("black_shuck: loose parts", [(round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in sorted(parts, key=lambda p: -p.volume())[1:]])
        m = max(parts, key=lambda p: p.volume())
    return bevel_base(D) + m


def measure_height(m):
    """Top of the skull above the base top (ears and hackles excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/black_shuck.py",
#  "items": [
#   {"id": "detail:black_shuck", "name": "Black Shuck", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/black_shuck.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["tomb"],
#     "features": ["church door", "fallen bell", "gaunt", "gravestone", "raised hackles", "saucer eyes", "scorched claw marks", "shaggy"],
#     "origin": ["britannic"],
#     "pose": ["stalking, head low, jaws open"],
#     "race": ["black shuck"],
#     "region": ["east anglian"],
#     "role": ["omen"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///

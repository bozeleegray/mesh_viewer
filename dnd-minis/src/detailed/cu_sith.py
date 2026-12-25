"""Cù-sìth, Large, 50 mm base: the fairy hound of Scottish folklore, dark green and shaggy, as big as a young bull,
with paws as broad as a man's hand and a long tail coiled or plaited over its back. It hunts in silence and then bays
three times; whoever is not safe by the third is overtaken by terror. Nursing women it drives off to the fairy mound,
to give milk to the children there. Here it stands with its forepaws up on the lintel of the mound's door, head
thrown back, at the third bay; the milkmaid's pail and stool lie where she dropped them.

Detail pass (modelled from scratch; it stood stiffly on a bare base, on the Dire Wolf's kit):
- Body: lofted barrel, neck and skull climbing the mound, with separate muscles over the shoulder, forearm, thigh and
  gaskin. The face is meshed on a finer grid: open jaws with a full set of teeth, a curling tongue, beard and brows.
- Coat: every lock is a flat, S-curved blade (`loft.lock`): ruff, throat, shoulders, saddle, belly fringe, breeches.
- Tail: a true three-strand plait, each strand of three cords, in a flat coil over the loins, tied off with a tuft.
- Base: a turf mound (sìthean) with a drystone front and an open door of two jambs and a carved lintel; a leaning
  stone with a triple spiral; the staved pail on its side in its spilled milk; the milking stool; heather; the
  hound's own broad tracks.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold
from scipy.ndimage import map_coordinates

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smax
from detailed.black_shuck import _paw
from detailed.canine import _n, _smoothstep
from detailed.folk import Torus
from detailed.loft import Loft, cord, curve, lock, muscle, no_specks

META = {"name": "Cu-sith", "diam": 50.0, "size": "L", "height": 39.0, "color": (74, 108, 80)}
TAGS = {"category": "monster", "race": "cu-sith", "creature_type": "fey", "role": "fairy hound",
        "weapons": ["bite", "claws"], "gear": [], "armor": "none",
        "features": ["giant hound", "shaggy coat", "coiled tail", "plaited tail", "huge paws", "fangs", "claws", "fur",
                     "fairy mound", "standing stone", "milk pail"],
        "pose": "forepaws up on the door of a fairy mound, head thrown back, baying"}
HEAD_TOP = None
LINTEL = 9.4  # top of the door's lintel above the base top
FRONT = -14.0  # y of the mound's drystone front at the door


def front(x):
    """y of the drystone front: it curves back into the mound on both sides of the door."""
    return FRONT + 0.045 * np.asarray(x, float) ** 2


class _Land:
    """Moor as a height field above the base top, and the mound on it (its front is cut off by `front`)."""

    def __init__(self, R_top, seed):
        self.R = R_top - 0.25
        self.n1, self.n2, self.n3 = Noise2(4.6, seed), Noise2(1.4, seed + 1), Noise2(0.55, seed + 2)
        self.level, self.prints = [], []

    def ground(self, x, y):
        h = 0.95 + 0.28 * self.n1(x, y) + 0.17 * self.n2(x, y) + 0.08 * self.n3(x, y)
        for px, py, yaw in self.prints:  # broad tracks pressed into the peat
            a = math.radians(yaw)
            u, v = (x - px) * math.cos(a) + (y - py) * math.sin(a), (x - px) * math.sin(a) - (y - py) * math.cos(a)
            d = np.hypot(u / 1.35, (v + 0.5) / 1.05) - 1
            for k, L in ((-1.5, 1.2), (-0.5, 1.9), (0.5, 1.9), (1.5, 1.2)):
                d = np.minimum(d, (np.hypot((u - k * 1.05) / 0.62, (v - L) / 0.85) - 1) * 0.8)
            h = h - 0.8 * _smoothstep(0.12, -0.35, d) + 0.24 * np.exp(-((d - 0.3) / 0.22) ** 2)
        return self._rim(h, x, y)

    def mound(self, x, y):
        a = 9.0 - 6.6 * _smoothstep(-7.0, 9.0, y) - 2.4 * _smoothstep(9.0, 21.0, y)
        w = _smoothstep(14.5, 6.4, np.abs(x))
        h = 0.9 + a * w - 0.9 * w + 0.35 * self.n1(x, y) + 0.24 * self.n2(x, y) + 0.1 * self.n3(x, y)
        for px, py, pr, z in self.level:
            t = _smoothstep(pr + 3.5, pr - 0.3, np.hypot(x - px, y - py))
            h = h * (1 - t) + z * t
        return self._rim(h, x, y)

    def _rim(self, h, x, y):
        w = _smoothstep(self.R + 0.1, self.R - 1.6, np.hypot(x, y)) ** 0.6
        return h * w - 0.15 * (1 - w)

    def at(self, x, y):
        q = np.array([float(x)]), np.array([float(y)])
        g = float(self.ground(*q)[0])
        return max(g, float(self.mound(*q)[0])) if y > front(x) else g


def _head(f, L):
    """Wolfhound's head in the frame L (x its left, -y toward the nose), jaws open in a bay."""
    P, up = L.p, L.R[:, 2]
    row = lambda y, z, w, a, b: (*P((0, y, z)), w * L.s, a * L.s, b * L.s)  # noqa: E731
    f.add(Loft([row(2.2, -0.2, 1.9, 1.5, 1.9), row(0, 0.15, 2.4, 1.75, 2.1), row(-2.0, 0.2, 2.15, 1.5, 1.8), row(-3.6, -0.2, 1.6, 1.2, 1.25),
                row(-5.6, -0.4, 1.38, 1.05, 1.05), row(-7.6, -0.5, 1.35, 1.05, 1.0), row(-8.7, -0.55, 1.05, 0.9, 0.8)], up, n=18), k=0.7)
    J = Local(P((0, -0.6, -1.5)), L.R @ rot_matrix(35, 0, 0), L.s)  # jaw, about the corner of the mouth
    jp = lambda y, z, w, a, b: (*J.p((0, y, z)), w * L.s, a * L.s, b * L.s)  # noqa: E731
    f.add(Loft([jp(0.8, 0.0, 1.95, 0.9, 1.25), jp(-1.6, -0.3, 1.65, 0.6, 1.2), jp(-4.2, -0.4, 1.32, 0.55, 0.95), jp(-6.3, -0.4, 1.2, 0.55, 0.9), jp(-7.4, -0.3, 0.9, 0.5, 0.7)], up, n=16), k=0.5)
    f.sub(J.ell((0, -4.2, 0.42), (0.8, 3.1, 0.48)), k=0.15)  # floor of the mouth
    f.sub(L.ell((0, -4.8, -1.6), (0.82, 3.0, 0.4)), k=0.15)  # palate
    f.sub(L.cone((0, -1.6, -1.7), (0, -4.0, -2.3), 0.8, 0.85), k=0.3)  # throat
    tr = config.fdm_pick(0.23, 0.36)
    for sx in (-1, 1):
        f.add(L.ell((sx * 1.55, -0.9, -0.95), (0.8, 1.7, 1.3)), k=0.5)  # jaw muscle
        f.add(L.cone((sx * 2.0, -0.9, -0.1), (sx * 1.35, -3.5, -0.4), 0.5, 0.36), k=0.35)  # cheekbone
        # lips, folded back off the teeth and joined behind them
        f.add(cord([P(q) for q in ((sx * 1.5, -2.2, -2.3), (sx * 1.55, -3.4, -1.55), (sx * 1.42, -5.2, -1.25), (sx * 1.32, -7.3, -1.25), (sx * 0.8, -8.7, -1.1))], [0.4, 0.42, 0.4, 0.42, 0.35]), k=0.22)
        f.add(cord([P((sx * 1.5, -2.2, -2.3))] + [J.p(q) for q in ((sx * 1.45, -3.0, 0.1), (sx * 1.24, -5.0, 0.08), (sx * 1.02, -6.7, 0.08))], [0.4, 0.35, 0.32, 0.3]), k=0.2)
        for y, l, r in ((-7.9, 1.75, 0.46), (-6.7, 0.7, 0.34), (-5.7, 0.8, 0.38), (-4.7, 0.95, 0.42), (-3.7, 0.75, 0.38)):
            x = 1.05 if y > -7.5 else 0.92
            f.add(L.cone((sx * x, y, -1.2), (sx * (x + 0.05), y + 0.12 * l, -1.4 - l), r, tr), k=0.05)
        for y, l, r in ((-6.75, 1.6, 0.43), (-5.6, 0.7, 0.34), (-4.6, 0.8, 0.37), (-3.6, 0.7, 0.35)):
            x = 0.98 if y > -6.3 else 0.8
            f.add(J.cone((sx * x, y, 0.0), (sx * (x + 0.05), y + 0.1, 0.2 + l), r, tr), k=0.05)
        for x in (0.2, 0.56):
            f.add(L.cone((sx * x, -8.5 + 0.4 * x, -1.1), (sx * x, -8.55 + 0.4 * x, -1.75), 0.25, max(tr, 0.2)), k=0.04)
            f.add(J.cone((sx * x * 0.85, -7.4 + 0.4 * x, 0.0), (sx * x * 0.85, -7.4 + 0.4 * x, 0.6), 0.25, max(tr, 0.2)), k=0.04)
        # eye: set deep, glaring down its nose, between heavy lids
        e = np.array([sx * 1.3, -2.55, 0.72])
        a = _n(np.array([sx * 0.8, -1.0, 0.1]))
        f.sub(L.ell(e + a * 0.45, (0.8, 0.8, 0.62)), k=0.3)
        f.add(L.sphere(e + a * 0.05, 0.66), k=0.0)
        f.sub(L.sphere(e + a * 0.78, 0.2), k=0.03)
        i, o = np.array([sx * 0.78, -3.35, 0.42]), np.array([sx * 1.95, -1.9, 0.72])
        f.add(cord([P(i), P(e + a * 0.55 + (0, 0, 0.42)), P(o)], [0.22, 0.32, 0.22]), k=0.12)
        f.add(cord([P(i), P(e + a * 0.52 - (0, 0, 0.45)), P(o)], [0.2, 0.25, 0.2]), k=0.12)
        f.add(L.cone((sx * 1.55, -1.3, 1.25), (sx * 0.55, -3.3, 1.05), 0.46, 0.36), k=0.5)  # brow ridge
        for j in range(3):  # wrinkles up the side of the muzzle
            y = -4.6 - 0.95 * j
            f.sub(cord([P((sx * x, y + dy, z)) for x, dy, z in ((0.25, 0.25, 0.72), (0.85, 0.0, 0.4), (1.3, 0.15, -0.1), (1.42, 0.5, -0.6))], [0.1, 0.19, 0.19, 0.1]), k=0.16)
        f.add(L.ell((sx * 0.42, -8.95, 0.05), (0.52, 0.58, 0.5)), k=0.2)
        f.sub(L.ell((sx * 0.52, -9.45, 0.02), (0.28, 0.4, 0.25), rot_matrix(0, sx * 25, 0)), k=0.06)
        # ears: folded back along the neck, the tips breaking over
        b = np.array([sx * 1.75, 0.4, 1.2])
        line = [b, b + (sx * 0.75, 1.5, 0.75), b + (sx * 1.15, 3.2, 0.8), b + (sx * 1.35, 5.0, 0.2)]
        th = config.fdm_pick(0.4, 0.58)
        wd = L.R @ _n(np.array([sx * 0.25, 0.35, -1.0]))
        f.add(Loft([(*P(q), th, w, w) for q, w in zip(line, (1.35, 1.75, 1.25, config.fdm_pick(0.35, 0.58)))], wd, n=16, blade=True), k=0.25)
        out = np.array([sx * 0.72, -0.3, 0.1])
        f.sub(Loft([(*P(np.asarray(q) + out), 0.3, w, w) for q, w in zip(line[:3], (0.7, 1.1, 0.6))], wd, n=12, blade=True), k=0.15)
    f.add(L.ell((0, -8.9, 0.15), (0.62, 0.6, 0.52)), k=0.2)
    f.sub(L.cone((0, -9.55, -0.1), (0, -9.05, -1.1), 0.12), k=0.08)  # philtrum
    f.sub(L.cone((0, -0.6, 2.1), (0, -3.4, 1.0), 0.18, 0.22), k=0.4)  # furrow between the brows
    # tongue: arched in the bay, its tip curling up over the lower teeth
    f.add(Loft([(*J.p(q), t, w, w) for q, t, w in (((0, -1.4, 0.1), 0.45, 0.65), ((0, -3.4, 0.55), 0.36, 0.8), ((0.05, -5.0, 1.1), 0.33, 0.85), ((0.1, -6.3, 1.45), 0.33, 0.85),
                                                   ((0.15, -7.2, 2.1), 0.33, 0.62))], L.R[:, 0], n=22, blade=True), k=0.06)


def _face_hair(g, L, seed):
    """Beard, moustache, brows, cheeks and forelock."""
    st = np.random.default_rng(seed)
    J = Local(L.p((0, -0.6, -1.5)), L.R @ rot_matrix(35, 0, 0), L.s)
    D = lambda *v: L.R @ np.asarray(v, float)  # noqa: E731
    fw = config.fdm_pick(1.0, 1.12)

    def lk(o, d, ln, w, side, bend, k=0.15):
        g.add(lock(o, d, ln * st.uniform(0.88, 1.12), w * fw, side, bend, n=9), k=k)
    for sx in (-1, 1):
        for j in range(5):  # cheeks
            lk(L.p((sx * (2.1 - 0.1 * j), 0.4, 0.8 - 0.8 * j)), D(sx * 0.6, 0.9, -0.3 - 0.1 * j), 3.4, 0.8, D(0, 0.3, 1.0), D(sx * 0.15, 0.9, -0.7))
        for j in range(8):  # beard along the jaw, in two overlapping ranks
            in_ = j % 2
            lk(J.p((sx * (0.95 - 0.5 * in_), -1.7 - 0.72 * j, -0.85 - 0.25 * in_)), J.R @ np.array([sx * (0.45 - 0.3 * in_), 0.7, -0.9]), (2.3, 3.6)[in_] * st.uniform(0.8, 1.15), 0.85,
               J.R @ np.array([0, 1.0, 0.5]), D(sx * 0.1, 0.9, -0.6), 0.22)
        for j in range(2):  # moustache, swept back
            lk(L.p((sx * 1.25, -7.0 + 1.6 * j, -0.75)), D(sx * 0.7, 0.8, -0.3), 2.2, 0.5, D(0, 0.2, 1.0), D(sx * 0.1, 1.0, -0.35))
        for j in range(2):  # brows
            lk(L.p((sx * (0.75 + 0.6 * j), -2.75 + 0.55 * j, 1.35)), D(sx * 0.45, 0.35, 0.8), 2.0, 0.5, D(1.0, 0.3 * sx, 0), D(sx * 0.4, 1.0, 0.0))
    lk(J.p((0, -7.0, -0.8)), J.R @ np.array([0, -0.1, -1.0]), 3.2, 0.7, D(1.0, 0, 0), D(0, 0.75, -0.7))
    for x in (-0.95, 0.0, 0.95):  # forelock
        lk(L.p((x, -0.9, 1.6)), D(0.12 * x, 0.6, 0.8), 3.4, 0.75, D(1.0, 0, 0), D(0.12 * x, 1.0, -0.1))


def _tail(f, V):
    """Three-strand plait in a flat coil over the loins, tied off, with a loose tuft."""
    cy, cz = 12.6, 25.7
    pts = [(0.0, 10.6, 17.9), (0.0, 12.8, 18.4)]
    for a in np.linspace(-68, 370, 28):
        t = math.radians(a)
        r = 6.7 - 4.9 * (a + 68) / 438
        pts.append((0.0, cy + r * math.cos(t), cz + r * math.sin(t)))
    c = curve([V(*p) for p in pts], 260)
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(c, axis=0), axis=1))]
    T = np.gradient(c, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    X = np.array([1.0, 0, 0])
    N = np.cross(T, X)
    q = np.linspace(0, s[-1], 72)
    at = lambda A: np.stack([np.interp(q, s, A[:, k]) for k in range(3)], 1)  # noqa: E731
    C, N = at(c), at(N)
    size = np.interp(q / s[-1], [0, 0.15, 0.6, 1], [0.98, 1.1, 0.95, 0.66])
    sub = config.fdm_pick(3, 1)
    f.add(Loft([(*p, 0.62 * z, 0.62 * z, 0.62 * z) for p, z in zip(C[::3], size[::3])], None, n=60), k=0.4)  # core: no gaps in the plait
    for i in range(3):
        ph = 2 * math.pi * (q / 6.4 + i / 3)
        L = C + N * (1.2 * size * np.sin(ph))[:, None] + X * (0.72 * size * np.sin(2 * ph))[:, None]
        for j in range(sub):
            w = 2 * math.pi * (q / 9.0 + j / 3)
            o = (0.42 * size)[:, None] * (N * np.cos(w)[:, None] + X * np.sin(w)[:, None]) if sub > 1 else 0.0
            r = size * (0.5 if sub > 1 else 0.88)
            K = L + o
            for a in range(0, 71, 12):  # short lengths: each is evaluated in its own small box
                b = min(72, a + 13)
                f.add(Loft([(*p, z, z, z) for p, z in zip(K[a:b], r[a:b])], None, n=2 * (b - a), cap=1.0), k=0.04)
    e, d = C[-1], _n(C[-1] - C[-3])
    f.add(Torus(e, d, 0.95, config.fdm_pick(0.34, 0.5)), k=0.08)  # the tie
    f.add(Sphere(e, 0.9), k=0.1)
    n = np.cross(d, X)
    for i in range(7):
        a = 2 * math.pi * i / 7
        o = X * math.cos(a) + n * math.sin(a)
        f.add(lock(e + o * 0.4, d + o * 0.45, 3.0, 0.62, np.cross(d, o), d + o * 0.35 - (0, 0, 0.3), n=9), k=0.12)


def _door(f, V, rng, land):
    """Drystone front with the open door of the mound."""
    n = Noise3(1.7, 21)
    rough = lambda X, Y, Z: 0.14 * n(X, Y, Z) + 0.07 * n(2.7 * X, 2.7 * Y, 2.7 * Z)  # noqa: E731
    z, i = 0.9, 0
    while z < 9.0:  # courses of stones either side
        hz = rng.uniform(0.8, 1.05)
        for sx in (-1, 1):
            x = 3.9 + rng.uniform(0, 0.8)
            while x < 11.5:
                w = rng.uniform(0.95, 1.7)
                cx = sx * (x + w)
                yy = float(front(cx))
                if z + 1.5 * hz < land.mound(np.array([cx]), np.array([yy + 0.8]))[0] + 0.5:
                    yaw = math.degrees(math.atan(0.09 * cx))
                    f.add(Displace(Box(V(cx, yy + 0.25 + rng.uniform(-0.15, 0.15), z + hz), (w - 0.06, 1.15, hz - 0.05), 0.35, rot_matrix(0, rng.uniform(-4, 4), yaw)), rough, 0.25), k=0.05)
                x += 2 * w
        z += 2 * hz
        i += 1
    f.sub(Box(V(0, FRONT + 0.6, 3.6), (2.35, 4.4, 3.1), 0.3), k=0.1)  # the way in
    for sx in (-1, 1):
        f.add(Displace(Box(V(sx * 3.25, FRONT + 0.1, 3.4), (1.05, 1.5, 3.5), 0.35, rot_matrix(0, sx * 2.5, sx * 4)), rough, 0.25), k=0.05)
    f.add(Displace(Box(V(0, FRONT + 0.45, 7.95), (6.1, 1.9, LINTEL - 7.95), 0.35, rot_matrix(0, 0.8, 0)), rough, 0.25), k=0.05)
    f.add(Displace(Box(V(0, FRONT - 1.2, 0.95), (2.7, 1.1, 0.55), 0.25), rough, 0.25), k=0.08)  # threshold
    r, y = config.fdm_pick(0.2, 0.3), FRONT - 1.5
    zz = [V(x, y, 7.55 + (0.5 if j % 2 else -0.4)) for j, x in enumerate(np.linspace(-5.3, 5.3, 13))]
    for a, b in zip(zz, zz[1:]):  # chevrons along the lintel
        f.sub(Cone(a, b, r), k=0.05)


def _stone(f, V, land):
    """Leaning standing stone with a triple spiral on the face toward the front."""
    x, y = -16.4, 8.2
    M = rot_matrix(5, -7, -14)
    c = V(x, y, land.at(x, y) + 6.6)
    n = Noise3(2.4, 8)
    crag = lambda X, Y, Z: 0.38 * n(X, Y, Z) - 0.16 * np.abs(n(X * 2.2, Y * 2.2, Z * 1.6))  # noqa: E731

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        a, b, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        hw = 3.0 - 0.07 * (w + 6) - 0.5 * _smoothstep(4.0, 8.0, w)
        body = smax(smax(np.abs(a) - hw, np.abs(b) - 1.55, 0.7), w - 7.6 + 0.35 * a, 0.8)
        q = body + crag(X, Y, Z)
        rel = np.zeros_like(q)
        face = _smoothstep(-0.7, -1.1, b)
        pitch, wd = config.fdm_pick(0.62, 0.95), config.fdm_pick(0.15, 0.25)
        for px, pz, s in ((-1.12, 1.9, 1), (1.12, 1.9, 1), (0.0, 3.85, 1)):
            r, t = np.hypot(a - px, w - pz), np.arctan2(w - pz, a - px)
            k = np.abs(np.mod(r / pitch - s * t / (2 * math.pi), 1.0) - 0.5) * pitch
            rel = np.maximum(rel, _smoothstep(wd + 0.08, wd - 0.06, k) * _smoothstep(1.2, 1.05, r))
        return (q + 0.34 * rel * face) * 0.8
    f.add(Func(fn, c - (4.8, 3.6, 8.2), c + (4.8, 3.6, 9.2)), k=0.3)


def _pail(f, V, land):
    """Staved milk pail on its side, its milk run out over the ground."""
    x, y = 14.2, -10.6
    ax = _n(np.array([0.05, -1.0, -0.13]))
    c = V(x, y, land.at(x, y) + 2.35)
    s = _n(np.cross(ax, (0, 0, 1.0)))
    u = np.cross(s, ax)
    wall = config.fdm_pick(0.72, 1.1)

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        t, p, q = (sum(d[i] * a[i] for i in range(3)) for a in (ax, s, u))
        r, th = np.hypot(p, q), np.arctan2(q, p)
        R = 2.45 + 0.1 * t
        stave = np.abs(np.mod(th * 14 / (2 * math.pi), 1.0) - 0.5) * R * 2 * math.pi / 14
        hoop = sum(_smoothstep(0.42, 0.3, np.abs(t - b)) for b in (-1.7, 1.5))
        out = np.maximum(r - R - 0.24 * hoop + 0.16 * np.exp(-(stave / 0.13) ** 2) * (1 - hoop), np.abs(t) - 2.9)
        return smax(out, -np.maximum(r - R + wall, -t - 2.0), 0.1) * 0.9
    f.add(Func(fn, c - 4.4, c + 4.4), k=0.08)
    hr = config.fdm_pick(0.34, 0.55)  # bail handle, dropped on the ground beside the mouth
    m = c + ax * 2.4
    f.add(cord([m + s * 2.7, m + s * 3.0 + ax * 1.6 - u * 1.2, V(x - 1.0, y - 5.9, land.at(x - 1.0, y - 5.9) + 0.3), m - s * 2.6 + ax * 1.4 - u * 1.5, m - s * 2.7 - u * 0.4], [hr] * 5), k=0.08)
    for dx, dy, a, b in ((0.0, -3.0, 1.6, 1.5), (-0.7, -4.7, 2.3, 1.5), (-2.8, -5.6, 1.9, 1.1), (-4.6, -6.5, 1.1, 0.8), (0.9, -5.6, 1.4, 0.8)):
        f.add(Ellipsoid(V(x + dx, y + dy, land.at(x + dx, y + dy) + 0.0), (a * 1.15, b * 1.15, 0.6)), k=0.35)
    f.add(Ellipsoid(V(x - 6.4, y - 6.7, land.at(x - 6.4, y - 6.7)), (0.6, 0.5, 0.4)), k=0.1)


def _stool(f, V, land):
    """Three-legged milking stool, kicked over."""
    x, y = -14.6, -9.4
    c = V(x, y, land.at(x, y) + 2.1)
    w = _n(np.array([-0.55, -0.62, 0.36]))
    s = _n(np.cross(w, (0, 0, 1.0)))
    M = np.stack([s, np.cross(w, s), w], 1)
    n = Noise2(0.5, 4)

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        a, b, t = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        r = np.hypot(a, b)
        return smax(r - 2.6, np.abs(t) - 0.55 - 0.05 * n(a * 2.0, b * 0.3), 0.2)
    f.add(Func(fn, c - 3.0, c + 3.0), k=0.05)
    for i in range(3):
        a = 2 * math.pi * i / 3 + 0.52
        o = np.array([math.cos(a), math.sin(a), 0])
        f.add(Cone(c + M @ (o * 1.5 + (0, 0, 0.3)), c + M @ (o * 2.3 + (0, 0, 4.2)), 0.5, config.fdm_pick(0.42, 0.55)), k=0.12)
        f.add(Sphere(c + M @ (o * 1.4 - (0, 0, 0.45)), 0.42), k=0.05)  # the leg's end, through the seat


def build(seed=5309):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top - 0.5, -24.9, H - 0.6), (R_top + 0.5, 24.9, H + 49.0), config.vox(0.145))

    # ---- barrel climbing from the croup to the withers; neck thrown up
    barrel = Loft([(*V(0, 13.8, 17.2), 1.9, 1.9, 2.3), (*V(0, 11.4, 18.8), 3.3, 2.7, 3.2), (*V(0, 7.4, 20.4), 3.2, 2.3, 3.1),
                   (*V(0, 2.8, 21.9), 3.7, 2.8, 4.3), (*V(0, -1.8, 23.7), 4.5, 3.7, 5.6), (*V(0, -5.6, 25.4), 4.2, 4.3, 5.5),
                   (*V(0, -8.4, 26.2), 3.1, 3.4, 4.2)], (0, 0, 1.0), n=36)
    f.add(barrel, k=0.0)
    neck = Loft([(*V(0, -4.6, 26.6), 3.5, 3.4, 4.4), (*V(0, -7.4, 30.0), 3.2, 3.0, 3.6), (*V(0.1, -9.2, 33.4), 2.8, 2.6, 3.0), (*V(0.3, -10.2, 36.2), 2.4, 2.2, 2.4)], (0, 0.9, 0.5), n=26)
    f.add(neck, k=1.5)
    # ---- legs
    zt = LINTEL - 0.08
    q = lambda sx, *a: [V(sx * x, y, z) for x, y, z in a]  # noqa: E731
    fore = {1: q(1, (3.0, -7.6, 23.4), (4.3, -5.4, 19.4), (4.1, -9.6, 13.9), (4.1, -11.9, zt)),
            -1: q(-1, (3.0, -7.0, 23.2), (4.3, -4.0, 19.3), (4.1, -7.9, 13.8), (3.9, -10.8, zt))}
    zh = {1: 2.5, -1: 1.45}
    hind = {1: q(1, (2.7, 11.0, 18.2), (4.4, 5.8, 13.0), (4.2, 12.0, 8.9), (4.4, 10.0, zh[1])),
            -1: q(-1, (2.7, 11.6, 18.2), (4.4, 8.4, 12.4), (4.2, 15.6, 8.0), (4.4, 15.0, zh[-1]))}
    for sx in (-1, 1):
        sh, el, wr, pa = fore[sx]
        f.add(muscle(barrel.surf(0.80, 24, sx, -0.9), sh + np.array([sx * 0.5, 0, -0.6]), 1.35, 2.5, 0.62), k=0.7)
        f.add(muscle(sh + np.array([0, -1.0, 0.6]), el, 1.6, 2.1, 0.75), k=0.6)
        f.add(muscle(barrel.surf(0.66, 82, sx, -0.6), el + np.array([0, 0.8, 0.3]), 1.2, 1.7, 0.6), k=0.6)
        f.add(Sphere(el + np.array([0, 0.7, 0.2]), 1.1), k=0.4)
        f.add(Cone(el, wr, 1.5, 1.12), k=0.5)
        f.add(muscle(el, el + (wr - el) * 0.75, 1.6, 1.8, 0.55), k=0.4)
        f.add(Ellipsoid(wr, (1.2, 1.2, 1.25)), k=0.3)
        _paw(f, wr, pa, sx * 5, 1.16)
        hp, st, ho, pa = hind[sx]
        f.add(muscle(hp + np.array([0, 1.0, 1.0]), st + np.array([0, 0.5, 0.2]), 2.2, 3.3, 0.62), k=0.9)
        f.add(muscle(hp + np.array([0, 2.0, 0]), st + (ho - st) * 0.45 + np.array([0, 0.9, 0.5]), 1.5, 1.7, 0.6), k=0.7)
        f.add(Sphere(st, 1.5), k=0.6)
        f.add(muscle(barrel.surf(0.40, 112, sx, -1.0), st + np.array([-sx * 0.8, 0.2, 0.5]), 0.9, 1.5, 0.6), k=1.0)
        f.add(Cone(st, ho, 1.55, 0.95), k=0.5)
        f.add(muscle(st + np.array([sx * 0.2, 0.3, 0.1]), st + (ho - st) * 0.65, 1.4, 1.7, 0.6), k=0.5)
        f.add(Cone(ho + (st - ho) * 0.5 + np.array([0, 1.4, 0.9]), ho + np.array([0, 0.85, 0.6]), 0.5, 0.55), k=0.3)
        f.add(Ellipsoid(ho, (1.0, 1.2, 1.25)), k=0.25)
        w = pa + np.array([0, 0.6, 2.2])
        f.add(Cone(ho, w, 1.02, 1.05), k=0.3)
        _paw(f, w, pa, sx * 6, 1.1)

    X, Y, Zg = f.grid()  # short coat between the locks: fine streaks running back and down
    band = np.abs(f.d) < 0.5
    Q = [np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg)]
    al, ac = 0.6 * Q[1] - 0.8 * Q[2], 0.8 * Q[1] + 0.6 * Q[2]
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
                   wob=rng.uniform(0.05, 0.12) * rng.choice((-1, 1))), k=k)

    def on(lf, t, ang, sx):
        a = lf.surf(t, ang, sx)
        return a, _n(lf.surf(t, ang, sx, 0.5) - a), lf.at(t)[1]
    down = np.array([0, 0, -1.0])
    # lowest rows first, so that each row lies over the one below or behind it
    for t in np.linspace(0.24, 0.68, 11):  # belly fringe
        for sx in (-1, 1):
            o, nr, T = on(barrel, t + 0.012 * sx, 158, sx)
            tuft(o, nr, -T * 0.6 + down * 0.8, 3.4, 0.8, 0.45, droop=0.9)
    for sx in (-1, 1):  # breeches, thighs, hocks, forelegs
        hp, st, ho, _pa = hind[sx]
        for i in range(4, -1, -1):
            for j in range(3):
                o = hp + (ho - hp) * (0.12 + 0.14 * i) + np.array([sx * (1.9 - 0.75 * j), 1.9 + 0.35 * j - 0.1 * i, 0.4])
                tuft(o, np.array([sx * (0.9 - 0.4 * j), 0.8, 0.0]), np.array([0, 0.45, -1.0]), 3.5 - 0.2 * i, 0.9, 0.4)
        for i in range(4, -1, -1):
            for j in range(4):
                o = hp + (st - hp) * (-0.1 + 0.24 * i) + np.array([sx * 1.95, 2.0 - 1.35 * j - 0.6 * (i % 2), 1.4 - 0.3 * j])
                tuft(o, np.array([sx * 1.0, -0.1 * j, 0.15]), np.array([0, 0.7, -0.9]), 3.0, 0.9, 0.28)
        for i in range(4):
            tuft(ho + (st - ho) * (0.02 + 0.18 * i) + np.array([0, 0.8, 0.5]), np.array([sx * 0.2, 1.0, 0.1]), down, 2.3, 0.65, 0.45)
        sh, el, wr, _pa = fore[sx]
        for i in range(5, -1, -1):
            for e in (-1, 1):
                o = el + (wr - el) * (0.17 * i - 0.05) + np.array([e * 0.55, 1.1, 0.1])
                tuft(o, np.array([e * 0.4, 1.0, -0.1]), np.array([0, 0.35, -1.0]), 3.1 - 0.25 * i, 0.75, 0.45)
        for i in range(2, -1, -1):
            for j in range(3):
                o = sh + (el - sh) * (0.1 + 0.32 * i) + np.array([sx * 1.65, 1.4 - 1.3 * j, 0.3])
                tuft(o, np.array([sx * 1.0, -0.15 * j, 0.1]), np.array([0, 0.5, -1.0]), 3.1, 0.9, 0.3)
    for i, t in enumerate(np.linspace(0.05, 0.62, 11)):  # saddle and flanks: hanging either side of a parting
        for sx in (-1, 1):
            for ang in np.arange(106 if t < 0.36 else 118, 8, -19) + 7 * (i % 2):
                o, nr, T = on(barrel, t, ang, sx)
                tuft(o, nr, -T * 0.75 + down * (0.35 + 0.6 * math.sin(math.radians(ang))), 2.9, 0.82, 0.22, t=0.32)
    for t, a0, a1, n in ((0.70, 175, 30, 7), (0.79, 175, 25, 8), (0.88, 175, 45, 7)):  # brisket and shoulders
        for sx in (-1, 1):
            for ang in np.linspace(a0, a1, n):
                o, nr, T = on(barrel, t, ang, sx)
                tuft(o + nr * 0.3 * (ang < 110), nr, -T * 0.7 + down * 0.9, 3.7, 0.98, 0.42)
    for i, t in enumerate(np.linspace(0.1, 0.95, 9)):  # ruff, longest under the throat
        for sx in (-1, 1):
            for j in range(8):
                ang = 12 + (j + 0.5 * (i % 2)) * 158 / 8
                o, nr, T = on(neck, t, ang, sx)
                tuft(o, nr, -T + down * 0.25, 3.7 + 1.2 * (ang > 115), 0.98, 0.5)
    for i, z in enumerate((21.6, 23.2, 24.8, 26.4, 28.0)):  # bib over the point of the chest
        for x in np.linspace(-2.9, 2.9, 5) + 0.6 * (-1) ** i:
            hit = f.surface_point(V(x, -5.0, z), (0, -1.0, 0), 9.0)
            if hit is not None:
                tuft(hit, np.array([0.18 * x, -1.0, 0.1]), np.array([-0.06 * x, 0.1, -1.0]), 3.9, 1.0, 0.4)
    for lf, ts in ((barrel, np.linspace(0.42, 0.96, 10)), (neck, np.linspace(0.12, 0.9, 7))):  # hackles
        for i, t in enumerate(ts):
            for sx, ang in ((1, 0), (1, 20), (-1, 20)):
                o, nr, T = on(lf, min(t + 0.02 * (ang > 0), 0.97), ang, sx)
                tuft(o, nr, -T, 3.3, 0.8, 0.95, droop=0.0)
    _tail(f, V)

    # ---- the mound and the moor
    land = _Land(R_top, seed)
    land.level = [(sx * 4.4, hind[sx][3][1], 2.3, zh[sx] + 0.12) for sx in (-1, 1)]
    land.prints = [(-7.6, -18.4, 14), (17.6, 0.6, -150)]
    lo, hi = (-R_top, -R_top, H - 0.6), (R_top, R_top, H + 10.6)
    f.add(Func(lambda X, Y, Z: (Z - H - land.ground(X, Y)) * 0.8, lo, hi), k=0.1)
    f.add(Func(lambda X, Y, Z: smax((Z - H - land.mound(X, Y)) * 0.75, front(X) + 0.6 - Y, 0.3), lo, hi), k=0.1)
    _door(f, V, rng, land)
    _stone(f, V, land)
    _pail(f, V, land)
    _stool(f, V, land)
    for x, y, s in ((-12.2, 15.8, 1.6), (13.2, 14.4, 1.7), (16.6, 11.2, 1.0), (-20.2, 2.2, 1.2), (-19.2, 13.6, 0.9), (20.4, -3.4, 0.9), (-13.6, 0.8, 1.1), (10.8, 4.4, 1.1)):
        M = rot_matrix(rng.uniform(-20, 20), rng.uniform(-20, 20), rng.uniform(0, 180))
        nn = Noise3(1.3, int(s * 10 + 40 + x))
        f.add(Displace(Box(V(x, y, land.at(x, y) + 0.25 * s), (1.5 * s, 1.1 * s, 0.9 * s), 0.5 * s, M), lambda X, Y, Z, nn=nn: 0.28 * nn(X, Y, Z), 0.3), k=0.2)
    for x, y, s in ((-9.6, 18.6, 1.0), (16.4, 7.0, 1.0), (-11.6, 6.4, 0.9), (9.8, 17.4, 1.0), (-20.8, -4.2, 0.9), (0.4, 21.2, 0.9), (11.4, -1.6, 0.9), (-12.0, -16.6, 0.85), (19.8, 5.2, 0.8), (-10.6, -4.6, 0.9)):
        c = V(x, y, land.at(x, y) - 0.25)  # heather: woody sprigs strung with bells
        m = config.fdm_pick(9, 5)
        for j in range(m):
            q0, w = 2.4 * j + x, math.sqrt((j + 0.3) / m)
            d = np.array([math.cos(q0), math.sin(q0), 0]) * w
            if math.hypot(x, y) > 18.0:  # near the rim: lean in
                o = np.array([x, y, 0]) / math.hypot(x, y)
                d = d - 0.85 * o * max(0.0, float(d @ o))
            L = s * rng.uniform(3.3, 4.8) * (1.1 - 0.3 * w)
            p = [c + d * 0.6, c + d * (0.6 + 0.3 * L) + (0, 0, 0.55 * L), c + d * (0.6 + 0.45 * L) + (0, 0, L)]
            f.add(cord(p, [config.fdm_pick(0.34, 0.52)] * 3), k=0.08)
            for t in config.fdm_pick((0.62, 0.74, 0.86, 0.98), (0.75, 1.0)):
                a = 2.4 * t * 7 + j
                e = p[1] + (p[2] - p[1]) * (2 * t - 1) if t > 0.5 else p[0] + (p[1] - p[0]) * 2 * t
                f.add(Sphere(e + np.array([math.cos(a), math.sin(a), 0]) * 0.2, config.fdm_pick(0.4, 0.6)), k=0.1)

    for x, y, s in ((8.6, -8.0, 1.0), (-8.2, -8.6, 1.0), (0.3, -6.2, 0.9), (7.4, -2.2, 0.9), (-7.4, 0.4, 0.9), (0.2, 3.0, 1.0), (9.0, 1.8, 0.9), (-10.4, -1.2, 0.9), (-0.6, 12.6, 0.9),
                    (10.6, 9.4, 1.0), (-9.4, 11.0, 1.0), (9.0, -17.6, 0.8), (-3.2, -20.8, 0.8), (18.8, -7.4, 0.9), (4.8, 20.0, 0.9), (-16.0, -14.6, 0.9)):  # moor grass
        c = V(x, y, land.at(x, y) - 0.25)
        m = config.fdm_pick(9, 5)
        for j in range(m):
            q0, w = 2.4 * j + x, math.sqrt((j + 0.3) / m)
            d = np.array([math.cos(q0), math.sin(q0), 0]) * w
            if math.hypot(x, y) > 18.0:
                o = np.array([x, y, 0]) / math.hypot(x, y)
                d = d - 0.85 * o * max(0.0, float(d @ o))
            f.add(lock(c + d * 0.7 * s, d * 0.3 + (0, 0, 1.0), s * rng.uniform(2.4, 3.6) * (1.1 - 0.3 * w), config.fdm_pick(0.42, 0.52), (-math.sin(q0), math.cos(q0), 0), d * 1.3 + (0, 0, 0.45), t=0.3, n=7, wob=0.0), k=0.08)

    # ---- the face, on this grid and once more on a finer one
    HL = Local(V(0.4, -10.8, 37.4), rot_matrix(0, 0, 9) @ rot_matrix(-34, 0, 0) @ rot_matrix(0, 5, 0), 1.2)
    lo, hi = np.array([-2.9, -10.6, -8.0]), np.array([2.9, -0.6, 2.8])  # the box (head frame) taken from the fine grid
    cor = np.array([HL.p((x, y, z)) for x in (lo[0], hi[0]) for y in (lo[1], hi[1]) for z in (lo[2], hi[2])])
    g = Field(cor.min(0) - 0.4, cor.max(0) + 0.4, config.vox(0.1))
    ax = [np.clip((a - f.lo[k]) / f.h, 0, f.n[k] - 1) for k, a in enumerate(g.axes())]
    g.d = map_coordinates(np.minimum(f.d, 5.0), np.stack(np.meshgrid(*ax, indexing="ij")).astype(np.float32), order=1).astype(np.float32)
    for q in (f, g):
        _head(q, HL)
        _face_hair(q, HL, seed + 9)
    grow = config.fdm_pick(0.03, 0.05)  # a little more body in the finest tips
    f.d -= grow
    g.d -= grow
    f.d = np.maximum(f.d, np.maximum((H - 0.55) - Zg, np.where(Zg < H + 1.5, np.hypot(X, Y) - (R_top - 0.2), -9.0))).astype(np.float32)
    f.d = np.maximum(f.d, np.hypot(X, Y) - (R - 0.25)).astype(np.float32)
    f.fill_voids()
    g.fill_voids()
    HEAD_TOP = float(HL.p((0, -0.2, 1.9))[2] - H)
    box = lambda e: Manifold.cube([float(v) for v in (hi - lo) * HL.s + 2 * e], True).transform(np.column_stack([HL.R, HL.p((lo + hi) / 2)]))  # noqa: E731
    m = (f.to_manifold() - box(-0.03)) + (g.to_manifold() ^ box(0.0))
    if config.QUALITY == "print":  # merge flat runs of voxel facets; from 0.006 up it pinches surfaces together
        m = m.simplify(0.004)
    m = no_specks(bevel_base(D) + m)
    parts = m.decompose()
    if len(parts) > 1:
        print("cu_sith: loose parts", [(round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in sorted(parts, key=lambda p: -p.volume())[1:]])
        m = max(parts, key=lambda p: p.volume())
    return m


def measure_height(m):
    """Top of the skull above the base top (forelock, ears and nose excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cu_sith.py",
#  "items": [
#   {"id": "detail:cu_sith", "name": "Cu-sith", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 39.0, "preview": "dnd-minis/previews/detail/cu_sith.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["feywild", "hills"],
#     "features": ["claws", "coiled tail", "fairy mound", "fangs", "fur", "giant hound", "huge paws", "milk pail", "plaited tail", "shaggy coat", "standing stone"],
#     "origin": ["irish", "scottish"],
#     "pose": ["forepaws up on the door of a fairy mound, head thrown back, baying"],
#     "race": ["cu-sith"],
#     "role": ["fairy hound"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///

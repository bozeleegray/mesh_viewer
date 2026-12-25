"""Triceratops (#1091), Huge in the SRD, on the 50 mm Large base like the other Huge figures: a mother standing over
her nest, head lowered so that horns and frill face the predator whose tracks lead away through the mud in front of her.

- Body: a deep barrel, highest over the hips, on columnar hind legs and bent, wide-set forelegs; the right forefoot
  stands on a fallen log. The heavy tail swings round to her left and stays inside the base.
- Head: a long wedge skull with a hooked, toothless beak held a little open, a short nose horn, two long brow horns
  curving forward, cheek spikes, and a broad solid frill, saddle-shaped, grooved like bone under horn and edged with
  blunt triangular studs.
- Skin: a mosaic of small scales with scattered larger, raised ones, folds at the neck, shoulder and flank, and a
  line of low knobs down the back.
- Ground: a mud-rimmed nest with eggs and one hatchling, ferns, the log, and the three-toed tracks.

Statistics: name, size and hit points (HP 114) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, Sphere, frame, rot_matrix, smax
from detailed.canine import _n
from detailed.purple_worm import Sweep
from detailed.undead import tube_chunks
from detailed.young_dragon import catmull

META = {"name": "Triceratops", "diam": 50.0, "size": "L", "height": 25.0, "color": (138, 126, 92)}
TAGS = {"category": "monster", "race": "triceratops", "creature_type": "beast", "role": "nest guardian",
        "weapons": ["gore", "horns"], "gear": [], "armor": "none",
        "features": ["three horns", "bony frill", "hooked beak", "scaly hide", "tail", "nest with eggs", "hatchling",
                     "ferns", "fallen log", "predator tracks"],
        "pose": "braced over its nest, head lowered to present horns and frill, one forefoot on a log"}
HEAD_TOP = None
FRILL_TILT = math.radians(44.0)  # how far the frill rises from the line of the skull


def frill(L):
    """Saddle-shaped shield behind the skull. L: head frame (x side, y up, z forward)."""
    s, c = math.sin(FRILL_TILT), math.cos(FRILL_TILT)
    O = np.array([0, 0.9, 1.0])
    th = config.fdm_pick(0.55, 0.68)

    def edge(ph):  # outline: broad, a little wider than long
        return 9.6 + 0.9 * np.cos(2 * ph) + 0.25 * np.sin(ph)

    def sag(x, l):  # the sides fall back and the rim turns up
        return -0.030 * x * x + 0.022 * np.maximum(l, 0) ** 2

    def fn(X, Y, Z):
        d = [X - L.c[0], Y - L.c[1], Z - L.c[2]]
        x, y, z = (sum(L.R[k, i] * d[k] for k in range(3)) / L.s for i in range(3))
        y, z = y - O[1], z - O[2]
        l, n = y * s - z * c, y * c + z * s
        q, ph = np.sqrt(x * x + l * l), np.arctan2(l, x)
        e = edge(ph)
        u = np.clip(q / e, 0, 1.2)
        rim = 0.28 * np.exp(-((u - 0.93) / 0.07) ** 2)
        groove = 0.24 * np.clip(np.cos(ph * 15 + 0.9 * np.sin(q * 0.9)), 0, 1) ** 3 * np.clip((u - 0.42) / 0.2, 0, 1) \
            * np.clip((0.86 - u) / 0.08, 0, 1)
        slope = np.sqrt(1 + (0.06 * x) ** 2 + (0.044 * np.maximum(l, 0)) ** 2)
        sheet = np.abs(n - sag(x, l)) / slope - (th + rim - groove + 0.5 * np.clip(1 - u * 1.6, 0, 1))
        low = (-0.32 * np.abs(x) - 1.0 - l) * 0.9  # lower corners
        return smax(smax(sheet, (q - e) * 0.9, 0.35), low, 0.5) * 0.9 * L.s

    ops = [("add", Func(fn, L.c - 13.5 * L.s, L.c + 13.5 * L.s), 0.7)]

    def at(ph, k=1.0):
        q = edge(ph) * k
        x, l = q * math.cos(ph), q * math.sin(ph)
        n = float(sag(x, l))
        return L.p(O + np.array([x, l * s + n * c, -l * c + n * s]))

    studs = []
    for ph in np.radians(np.linspace(-14, 194, 17)):  # studs round the rim
        a, b = at(ph, 0.93), at(ph, 1.065)
        studs.append(("add", Cone(a, b, 1.05 * L.s, config.fdm_pick(0.5, 0.58)), 0.35))
    return ops, studs, at


def head(L):
    """Returns (skin parts, hard parts added after the skin texture)."""
    M, H = [], []
    m = lambda p, k: M.append(("add", p, k))  # noqa: E731
    a = lambda p, k: H.append(("add", p, k))  # noqa: E731
    cut = lambda p, k: H.append(("sub", p, k))  # noqa: E731
    m(L.ell((0, 0.3, 1.2), (3.3, 3.1, 3.4)), 1.2)
    m(L.ell((0, 0.35, 4.6), (2.45, 2.5, 4.0)), 1.0)
    m(L.ell((0, 0.1, 8.0), (1.75, 2.0, 2.7)), 0.9)
    J = rot_matrix(9, 0, 0)  # lower jaw, slightly dropped
    m(L.ell((0, -2.5, 3.9), (2.0, 1.35, 4.6), J), 0.7)
    fr, studs, at = frill(L)
    M += fr
    for sg in (-1, 1):
        m(L.ell((sg * 2.0, -1.5, 2.9), (1.35, 1.7, 2.6)), 0.8)  # cheek
        m(L.ell((sg * 2.0, 1.7, 4.0), (1.15, 1.0, 1.7)), 0.7)  # brow
        m(L.cone((sg * 2.7, -1.5, 1.9), (sg * 4.3, -3.0, 1.0), 1.15, config.fdm_pick(0.45, 0.58)), 0.6)  # cheek spike
    H += studs
    # mouth: a narrow wedge that opens toward the beak
    for sg in (-1, 1):
        cut(L.cone((sg * 2.0, -1.5, 5.2), (sg * 1.35, -1.75, 10.4), 0.22, 0.42), 0.12)
    cut(L.ell((0, -1.9, 10.3), (2.4, 0.42, 2.4), rot_matrix(6, 0, 0)), 0.15)
    # beak: hooked above, scooped below
    B = catmull([(0, 0.5, 8.6), (0, 0.35, 10.4), (0, -0.7, 11.6), (0, -1.75, 11.9)], 6)
    for q in tube_chunks([L.p(p) for p in B], list(np.linspace(1.62, config.fdm_pick(0.42, 0.55), len(B)) * L.s), 12, exact=True):
        a(q, 0.45)
    B = catmull([(0, -2.75, 6.6), (0, -3.05, 8.8), (0, -2.6, 10.4)], 6)
    for q in tube_chunks([L.p(p) for p in B], list(np.linspace(1.25, config.fdm_pick(0.5, 0.6), len(B)) * L.s), 12, exact=True):
        a(q, 0.4)
    for sg in (-1, 1):
        cut(L.ell((sg * 1.75, 0.45, 8.7), (0.55, 0.62, 0.95), rot_matrix(-20, 0, 0)), 0.2)  # nostril
        # eye under the horn, with a lid above and below
        e = np.array([sg * 2.85, 0.5, 5.2])
        a(L.sphere(e, 0.98), 0.35)
        cut(L.ell(e + (sg * 0.75, -0.05, 0.1), (0.66, 0.62, 0.8)), 0.1)
        a(L.sphere(e + (sg * 0.36, -0.03, 0.05), 0.76), 0.0)
        cut(L.sphere(e + (sg * 1.16, -0.02, 0.15), 0.27), 0.06)
        # brow horn, ringed at the root and grooved along its length
        W = catmull([(sg * 1.9, 2.0, 3.7), (sg * 2.5, 4.3, 4.6), (sg * 3.3, 6.2, 6.7), (sg * 3.5, 7.7, 9.2), (sg * 3.0, 9.8, 11.2)], 7)
        t = np.linspace(0, 1, len(W))
        r = 1.6 * (1 - t) ** 0.8 + config.fdm_pick(0.36, 0.52) + 0.07 * np.sin(t * 60) * (t < 0.4)
        for q in tube_chunks([L.p(p) for p in W], list(r * L.s), 10, exact=True):
            a(q, 0.35)
    W = catmull([(0, 1.5, 7.7), (0, 3.0, 8.2), (0, 4.3, 9.3)], 6)
    for q in tube_chunks([L.p(p) for p in W], list(np.linspace(1.3, config.fdm_pick(0.38, 0.54), len(W)) * L.s), 12, exact=True):
        a(q, 0.5)
    return M, H, at


def leg(J, r, toe, belly, toes):
    """Pillar leg through joints J with radii r; belly: muscle mass at the top; toes: nail angles (degrees)."""
    J = [np.asarray(p, float) for p in J]
    M = [("add", belly, 1.6)]
    for i in range(len(J) - 1):
        M.append(("add", Cone(J[i], J[i + 1], r[i], r[i + 1]), 0.9))
    f = J[-1]
    M.append(("add", Ellipsoid(f + (0, 0, -0.1), (r[-1] * 1.22, r[-1] * 1.22, 1.25)), 0.6))
    H = []
    for t in toes:
        t = math.radians(t + toe)
        d = np.array([math.sin(t), -math.cos(t), 0.0])
        u, v, w = frame(d)
        H.append(("add", Ellipsoid(f + d * r[-1] * 1.12 + (0, 0, -0.35), (0.72, 0.62, 0.85), np.column_stack([u, v, w])), 0.15))
    return M, H


def skin(f, seed, H, L):
    """Scale mosaic, larger feature scales and folds, displaced into the field near its surface."""
    fdm = config.FDM
    near = np.nonzero(np.abs(f.d) < 0.9)
    ax = f.axes()
    P = np.stack([ax[k][near[k]] for k in range(3)], 1)
    rng = np.random.default_rng(seed)

    def lattice(a, jit=0.38):
        g = [np.arange(f.lo[k] - a, f.lo[k] + f.h * f.n[k] + a, a) for k in range(3)]
        q = np.stack(np.meshgrid(*g, indexing="ij"), -1).reshape(-1, 3)
        return q + rng.uniform(-jit, jit, q.shape) * a

    a = config.fdm_pick(0.92, 1.4)
    d, _ = cKDTree(lattice(a)).query(P, k=2, workers=-1)
    gap = np.clip((d[:, 1] - d[:, 0]) / (0.34 * a), 0, 1)
    disp = 0.17 * (gap * (2 - gap)) - 0.09
    big = lattice(4.6, 0.45)
    b = cKDTree(big).query(P, workers=-1)[0]
    disp += 0.26 * np.clip(1 - (b / 1.15) ** 2, 0, 1) ** 0.7  # raised feature scales
    n = Noise3(3.0, seed + 3)(*P.T)
    x, y, z = P[:, 0], P[:, 1], P[:, 2] - H
    fold = np.zeros(len(P))
    for y0, lean, dep in ((-9.0, 0.15, 0.30), (-7.4, 0.1, 0.26), (0.4, -0.3, 0.24), (2.0, -0.32, 0.18), (13.4, 0.1, 0.2), (15.2, 0.1, 0.18)):
        u = y - (y0 + lean * (z - 11) + 0.9 * n)
        fold += dep * (0.6 * np.exp(-((u + 0.75) / 0.5) ** 2) - np.exp(-(u / 0.28) ** 2))
    disp += fold * np.clip((z - 5.5) / 2.0, 0, 1) * (y > -10.5)
    ring = np.clip(np.sin(z * 4.2 + 2.2 * n), 0, 1) ** 3  # creases above the feet
    disp -= 0.16 * ring * np.clip((6.0 - z) / 1.5, 0, 1) * np.clip((z - 1.6) / 0.6, 0, 1)
    q = (P - L.c) @ L.R / L.s  # quieter on the head and the frill
    face = np.clip((q[:, 2] + 0.5) / 2.0, 0, 1)
    shield = np.clip((np.hypot(q[:, 0], q[:, 1]) - 4.0) / 1.0, 0, 1) * (np.abs(q[:, 2] + 0.9 * (q[:, 1] - 1.0)) < 5.0) * (q[:, 2] > -7.5) * (y < -5.0) * (z > 6.5)
    disp *= 1 - 0.62 * np.maximum(face, shield)
    f.d[near] -= disp.astype(np.float32)


def nest(c, H, rng):
    """Mud-rimmed bowl with eggs and a hatchling looking out of its shell."""
    c = np.array([c[0], c[1], H])
    nz = Noise3(1.5, 7)
    R0 = 4.5

    def bowl(X, Y, Z):
        q = np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2)
        top = 0.5 + 1.75 * np.exp(-((q - R0) / 1.15) ** 2) + 0.28 * nz(X, Y, Z)
        return smax((Z - H - top) * 0.6, q - 6.6, 0.4)

    ops = [("add", Func(bowl, c - (6.8, 6.8, 0.8), c + (6.8, 6.8, 3.2)), 0.2)]
    for i in range(16):  # twigs and stems trodden into the rim
        t = i * 2 * math.pi / 16 + rng.uniform(-0.15, 0.15)
        o, tg = np.array([math.cos(t), math.sin(t), 0]), np.array([-math.sin(t), math.cos(t), 0])
        m = c + o * (R0 + rng.uniform(-0.3, 0.6)) + (0, 0, 2.1)
        v = tg * rng.uniform(1.0, 1.7) + o * rng.uniform(-0.4, 0.4)
        ops.append(("add", Cone(m - v, m + v - (0, 0, 0.35), config.fdm_pick(0.34, 0.5)), 0.12))
    for x, y, yaw, tilt in ((-1.9, 0.9, 20, 25), (0.3, 2.2, 80, 20), (2.2, 0.6, -40, 25), (-1.4, -1.8, 130, 22)):
        ops.append(("add", Ellipsoid(c + (x, y, 1.35), (1.05, 1.05, 1.5), rot_matrix(90 - tilt, 0, yaw)), 0.08))
    # hatchling: broken shell, head and small frill
    e = c + (1.2, -1.5, 1.5)
    ops.append(("add", Ellipsoid(e, (1.3, 1.3, 1.45)), 0.08))
    ops.append(("sub", Ellipsoid(e + (0, 0, 1.5), (1.05, 1.05, 0.75)), 0.05))
    for t in np.arange(6) * math.pi / 3:
        p = e + (1.0 * math.cos(t), 1.0 * math.sin(t), 0.75)
        ops.append(("add", Cone(p - (0, 0, 0.3), p + (0.1 * math.cos(t), 0.1 * math.sin(t), 0.4), 0.42, config.fdm_pick(0.3, 0.45)), 0.05))
    h = e + (0, 0, 1.6)
    d = _n((-0.75, 0.5, 0.05))
    s = np.cross(d, (0, 0, 1))
    ops += [("add", Cone(e, h, 0.95, 0.85), 0.1), ("add", Sphere(h, 1.0), 0.2),
            ("add", Cone(h + d * 0.3, h + d * 1.9 - (0, 0, 0.4), 0.8, config.fdm_pick(0.34, 0.5)), 0.15),
            ("add", Ellipsoid(h - d * 0.55 + (0, 0, 0.6), (1.5, 1.25, 0.5), np.column_stack([s, np.cross(-d, s), -d])), 0.15)]
    for sg in (-1, 1):
        ops.append(("sub", Sphere(h + d * 0.6 + s * sg * 0.8 + (0, 0, 0.2), 0.26), 0.03))
        ops.append(("add", Cone(h + d * 0.5 + s * sg * 0.4 + (0, 0, 0.7), h + d * 0.9 + s * sg * 0.5 + (0, 0, 1.25), 0.42, config.fdm_pick(0.3, 0.45)), 0.1))
    return ops


def fern(c, H, n, ln, yaw, rng):
    """Rosette of arching fronds with paired leaflets."""
    ops = [("add", Ellipsoid((c[0], c[1], H + 0.2), (1.1, 1.1, 0.8)), 0.2)]
    lo = config.fdm_pick(0.33, 0.52)
    for i in range(n):
        t = yaw + i * 2 * math.pi / n + rng.uniform(-0.2, 0.2)
        o, s = np.array([math.cos(t), math.sin(t), 0]), np.array([-math.sin(t), math.cos(t), 0])
        k = ln * rng.uniform(0.85, 1.1)
        b = np.array([c[0], c[1], H + 0.4])
        W = catmull([b, b + o * 0.3 * k + (0, 0, 0.62 * k), b + o * 0.72 * k + (0, 0, 0.72 * k), b + o * k + (0, 0, 0.42 * k)], 5)
        for q in tube_chunks(W, list(np.linspace(0.5, lo, len(W))), 15, exact=True):
            ops.append(("add", q, 0.08))
        for j in range(4, len(W) - 1, config.fdm_pick(2, 3)):
            w = 1.45 * (1 - 0.6 * (j - 4) / (len(W) - 5))
            tg = _n(W[j + 1] - W[j])
            for sg in (-1, 1):
                ops.append(("add", Cone(W[j], W[j] + (s * sg + tg * 0.55) * w - (0, 0, 0.2), lo + 0.1, lo), 0.12))
    return ops


def log(a, b, r, seed):
    """Fallen trunk with furrowed bark, broken ends and a branch stub."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    u, v, w = frame(b - a)
    nz = Noise3(1.8, seed)

    def bark(X, Y, Z):
        dx, dy, dz = X - a[0], Y - a[1], Z - a[2]
        p, q, s = (dx * k[0] + dy * k[1] + dz * k[2] for k in (u, v, w))
        t = np.arctan2(q, p)
        return 0.26 * np.abs(np.sin(5 * t + 1.6 * nz(0.5 * X, 0.5 * Y, 0.5 * Z) + 0.35 * s)) ** 0.6 - 0.1 + 0.12 * nz(X, Y, Z)

    ops = [("add", Displace(Cone(a, b, r, r * 0.88), bark, 0.4), 0.2)]
    for p, d in ((a, -w), (b, w)):  # hollow, ragged ends
        ops.append(("sub", Ellipsoid(p + d * r * 1.1, (r * 0.62, r * 0.62, r * 0.75), np.column_stack([u, v, w])), 0.2))
    m = a + (b - a) * 0.22
    ops.append(("add", Cone(m, m + _n((-0.5, -0.45, 0.8)) * (r + 1.9), 0.95, 0.65), 0.3))
    return ops


def mud(a, b, r, H):
    """Low, uneven patch of mud along the line a-b, deep enough to take the tracks."""
    nz = Noise3(2.6, 23)

    def fn(X, Y, Z):
        t = np.clip(((X - a[0]) * (b[0] - a[0]) + (Y - a[1]) * (b[1] - a[1])) / ((b[0] - a[0]) ** 2 + (b[1] - a[1]) ** 2), 0, 1)
        q = np.hypot(X - a[0] - t * (b[0] - a[0]), Y - a[1] - t * (b[1] - a[1])) + 1.3 * nz(X, Y, 0 * X)
        top = 0.95 * np.clip((r - q) / 2.2, 0, 1) ** 0.7 + 0.07 * nz(2.5 * X, 2.5 * Y, 0 * X)
        return (Z - H - top) * 0.8

    lo, hi = np.minimum(a, b) - r - 1.4, np.maximum(a, b) + r + 1.4
    return [("add", Func(fn, (lo[0], lo[1], H - 0.7), (hi[0], hi[1], H + 1.1)), 0.15)]


def track(c, yaw, H):
    """Three-toed footprint pressed into the mud."""
    Rz = rot_matrix(0, 0, yaw)
    c = np.array([c[0], c[1], H + 0.8])
    ops = [("sub", Ellipsoid(c + Rz @ np.array([0, 0.8, 0.35]), (0.85, 0.95, 0.75)), 0.15)]
    for t in (-34, 0, 34):
        d = Rz @ np.array([math.sin(math.radians(t)), -math.cos(math.radians(t)), 0])
        ops.append(("sub", Cone(c + d * 0.2 + (0, 0, 0.3), c + d * (2.7 if t == 0 else 2.3) + (0, 0, 0.35), 0.7, 0.42), 0.12))
    return ops


def build(seed=1091):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    h = config.vox(config.fdm_pick(0.155, 0.165))
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 28.0), h)

    ops, hard = [], []
    m = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    m(Ellipsoid(V(0.6, 7.2, 13.0), (6.4, 7.6, 7.0)), 0)  # hips
    m(Ellipsoid(V(0.2, 0.2, 11.6), (7.4, 8.2, 7.0)), 2.0)  # ribs and belly
    m(Ellipsoid(V(0, -5.2, 11.4), (5.9, 5.4, 6.2)), 2.0)  # shoulders
    m(Cone(V(0, -6.0, 12.2), V(-0.6, -9.2, 12.6), 5.0, 3.6), 1.6)  # neck
    tail = Sweep([V(0.6, 9.0, 13.4), V(1.6, 14.0, 12.4), V(5.4, 17.8, 9.8), V(11.0, 17.6, 7.4), V(15.8, 13.6, 5.8), V(18.4, 8.2, 5.2),
                  V(18.8, 3.2, 5.6)], [5.6, 4.7, 3.6, 2.6, 1.9, 1.25, 0.6], [(0, 0, 1)] * 7)
    for q in tube_chunks(tail.P, list(tail.r), 12, exact=True):
        m(q, 0.8)
    LOG_TOP = 3.5
    for M_, H_ in (
        leg([V(4.6, -5.6, 9.6), V(6.9, -3.6, 6.9), V(6.7, -6.2, 3.2), V(6.8, -7.0, 1.0)], [3.0, 2.35, 1.75, 1.85], 14,
            Ellipsoid(V(4.7, -4.9, 9.6), (2.7, 3.4, 4.4), rot_matrix(-15, 0, 0)), (-62, -22, 18, 58)),
        leg([V(-4.6, -6.0, 9.8), V(-7.0, -5.2, 7.8), V(-7.0, -9.4, 6.4), V(-7.2, -11.2, LOG_TOP + 0.8)], [3.0, 2.35, 1.75, 1.8], -14,
            Ellipsoid(V(-4.7, -5.2, 9.8), (2.7, 3.4, 4.2), rot_matrix(-25, 0, 0)), (-58, -18, 22, 62)),
        leg([V(4.6, 7.6, 11.8), V(6.2, 5.0, 7.6), V(6.1, 8.4, 3.7), V(6.2, 7.6, 1.0)], [4.0, 2.9, 1.95, 2.1], 8,
            Ellipsoid(V(4.7, 7.4, 10.8), (3.0, 4.6, 5.4), rot_matrix(-14, 0, 0)), (-54, -18, 18, 54)),
        leg([V(-3.6, 7.0, 11.8), V(-5.2, 3.2, 7.6), V(-5.1, 5.6, 3.7), V(-5.1, 4.4, 1.0)], [4.0, 2.9, 1.95, 2.1], -8,
            Ellipsoid(V(-3.8, 6.4, 10.8), (3.0, 4.6, 5.4), rot_matrix(-22, 0, 0)), (-54, -18, 18, 54)),
    ):
        ops += M_
        hard += H_
    fwd = _n((-0.16, -1.0, -0.40))
    u, v, w = frame(fwd)
    L = Local(V(-0.7, -9.3, 12.5), np.column_stack([u, v, w]), 0.98)
    M_, H_, at = head(L)
    ops += M_
    hard += H_
    f.apply_ops(ops)
    skin(f, seed, H, L)
    for s in np.linspace(-6.5, 8.0, 9):  # knobs down the back, then down the tail
        p = f.surface_point(V(0.3, s, 13.0), (0, 0, 1), t_max=12.0)
        if p is not None:
            hard.append(("add", Ellipsoid(p, (0.62, 0.85, 0.6)), 0.3))
    for s in np.linspace(4.5, tail.L - 5.0, 9):
        p, t, d, sd, r = tail.at(s)
        k = 0.45 + 0.05 * r
        hard.append(("add", Sphere(p + d * r, k + 0.1), 0.3))
    a, b = V(-15.6, -12.9, 1.8), V(-2.2, -10.9, 1.7)
    hard += log(a, b, 1.95, seed)
    hard += nest((-13.0, 11.0), H, rng)
    for c, n, ln in (((15.6, -6.4), 7, 5.0), ((-18.6, -2.6), 7, 4.6), ((13.2, 7.0), 6, 3.6), ((1.6, 20.0), 6, 3.6)):
        hard += fern(c, H, n, ln, rng.uniform(0, 1), rng)
    hard += mud(np.array([2.6, -18.4]), np.array([12.6, -15.4]), 4.6, H)
    hard += track((3.4, -17.8), 20, H) + track((11.6, -16.2), 40, H)
    for _ in range(22):  # stones
        t, q = rng.uniform(0, 2 * math.pi), rng.uniform(10, 21.5)
        x, y, g = q * math.cos(t), q * math.sin(t), rng.uniform(0.45, 0.95)
        if math.hypot(x + 13, y - 11) < 7.5 or (y < -12 and x > -2):
            continue
        hard.append(("add", Ellipsoid((x, y, H + 0.25), (g, 0.8 * g, 0.7 * g), rot_matrix(0, 0, rng.uniform(0, 180))), 0.12))
    f.apply_ops(hard)

    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2), f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    HEAD_TOP = float(at(math.pi / 2, 1.1)[2] + 0.4 - H)
    man = f.to_manifold()
    base, _ = textured_base(D, "earth", seed=seed)
    parts = sorted((base + man).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only sub-millimetre crumbs cut off by the rim may be dropped
        if q.volume() > 0.5:
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3 at {q.bounding_box()}")
    return parts[0]


def measure_height(m):
    """Top of the frill above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/triceratops.py",
#  "items": [
#   {"id": "detail:triceratops", "name": "Triceratops", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/triceratops.jpg", "hp": 114, "armor_class": 14, "challenge": 5.0, "stat_block": "Triceratops (SRD 5.2)", "engraved": "HP 114",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["grassland", "jungle"],
#     "features": ["bony frill", "fallen log", "ferns", "hatchling", "hooked beak", "nest with eggs", "predator tracks", "scaly hide", "tail", "three horns"],
#     "pose": ["braced over its nest, head lowered to present horns and frill, one forefoot on a log"],
#     "race": ["triceratops"],
#     "role": ["nest guardian"],
#     "weapons": ["gore", "horns"]}}
#  ]}
# ///

"""Selkie, Medium, 25 mm base: the seal-woman of Scottish and Irish folklore, who sheds her sealskin to come ashore
as a woman and must go back to the sea if she ever finds it again. She is caught here halfway out of it.

Detail pass (modelled from scratch; she was a column of a shift in a pool with a cap on her head):
- Sealskin: she sits up out of it on a skerry. From the waist down she is still a grey seal, lying along the rock
  with the hind flippers lifted; at the waist the pelt is peeled back in a rolled, sagging collar. The seal's face
  hangs from it, empty-eyed, over the front of the rock, with the limp fore-flippers beside it. The coat is faintly dappled.
- Woman: a wet shift with creased sleeves, a turned head with a modelled face, one hand braced on the rock, the other
  wringing the sea out of a rope of hair; the rest of the hair falls down her back in wet locks.
- Base: a bedded skerry in a swell with foam at its edge, kelp, limpets and a starfish on the rock, and a live
  seal that has put its head up to watch.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise2, Noise3, Sphere, rot_matrix
from detailed.bean_nighe import Sleeve
from detailed.canine import _n, _smoothstep
from detailed.loft import Loft, cord, no_specks
from detailed.wulver import Rock

META = {"name": "Selkie", "diam": 25.0, "size": "M", "height": 19.0, "color": (120, 130, 136)}
TAGS = {"category": "monster", "race": "selkie", "creature_type": "fey", "role": "shapeshifter",
        "weapons": [], "gear": ["sealskin", "shift"], "armor": "none",
        "features": ["seal tail", "peeled sealskin", "seal face", "flippers", "long hair", "skerry"],
        "pose": "sitting up out of her sealskin on a rock, wringing out her hair"}
TOP = None
ROCK = 2.7  # top of the skerry above the base top
AX = np.array([-1.5, 0.7])  # axis of her waist
HEAD, HROT, HS = np.array([-1.2, -0.45, 16.75]), rot_matrix(4, 7, 24), 1.12
SH = {-1: (-3.6, 0.45, 12.75), 1: (0.75, 0.35, 12.75)}
EL = {-1: (-5.7, 1.3, 9.2), 1: (3.3, -0.9, 10.1)}
HAND = {-1: (-6.4, -0.5, 5.75), 1: (1.0, -3.0, 12.1)}


def A(q, H):
    return np.asarray(q, float) + (0, 0, H)


def tube(pts, rs):
    """`cord`, never thinner than 1.05 mm on FDM."""
    return cord(pts, [config.fdm_pick(r, max(r, 0.53)) for r in rs])


# ------------------------------------------------------------------ rock and sea
def rock_ops(H):
    r = lambda x, y, a, b, top, seed: ("add", Rock((x, y, H + 0.4), (a, b, 12.0), H + top, seed, n=15), 0.15)  # noqa: E731
    return [r(0.2, 1.4, 9.6, 5.6, ROCK, 6), r(-6.9, -0.9, 3.0, 3.7, 5.1, 8), r(-3.9, -3.9, 3.7, 3.2, 2.2, 11),
            r(3.0, 5.6, 4.4, 3.4, 3.7, 21), r(8.6, -4.6, 1.5, 1.3, 1.6, 31), r(-1.2, -9.4, 1.3, 1.0, 1.4, 41)]


def sea(f, H, seed):
    """Swell running in from the front, foam laced round everything that breaks it."""
    X, Y, Z = f.grid()
    k = int(round((H + 1.0 - f.lo[2]) / f.h))
    dr = np.maximum(f.d[:, :, k:k + 1], 0)
    x, y = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
    n1, n2 = Noise2(2.8, seed), Noise2(0.75, seed + 1)
    s = y + 0.35 * x + 0.9 * n1(x * 0.6, y)
    w = 0.85 + 0.2 * (1 - 2 * np.abs(np.sin(s * 1.25)) ** 0.8) + 0.07 * np.sin(s * 5.5 + 2 * n1(x, y)) + 0.1 * n1(x * 1.2, y * 1.2 + 7)
    q = np.hypot(x - WATCH[0], y - WATCH[1])
    w = w + 0.13 * np.cos(q * 2 * math.pi / 1.1) * np.exp(-(q / 2.6) ** 4)
    lace = np.clip(1 - (n2(x, y) / 0.5) ** 2, 0, 1) ** 2
    w = w + np.exp(-(dr / 0.7) ** 2) * (0.25 + config.fdm_pick(0.25, 0.1) * lace)
    w = w * (1 - 0.6 * _smoothstep(9.8, 11.6, np.hypot(x, y)))
    f.d = np.minimum(f.d, 0.8 * (Z - H - w)).astype(np.float32)


def ground_z(f, x, y):
    """Height of the top of field f at (x, y)."""
    z = np.arange(f.lo[2], f.lo[2] + f.h * (f.n[2] - 1), f.h * 0.5)
    d = f.sample(np.stack([np.full_like(z, x), np.full_like(z, y), z], 1))
    i = np.nonzero(d < 0)[0]
    return z[i[-1]] if len(i) else f.lo[2]


def shore_ops(f, H):
    """Kelp straps, limpets, barnacles and a starfish, all laid on the rock as built so far."""
    rng = np.random.default_rng(12)
    ops = []
    for x, y, a, L, w in ((3.6, -2.6, -75, 3.8, 0.5), (4.5, -2.4, -52, 4.0, 0.55), (5.3, -2.0, -28, 3.6, 0.5), (-7.6, 3.4, 128, 3.0, 0.5), (-6.8, 4.0, 104, 3.4, 0.55),
                          (-5.9, 4.4, 80, 3.0, 0.5), (5.2, 5.9, 52, 2.7, 0.8), (3.5, 6.4, 86, 2.9, 0.85)):
        rows = []
        for u in np.linspace(0, 1, 9):
            b = math.radians(a + 16 * math.sin(5 * u + x))
            px, py = x + L * u * math.cos(b), y + L * u * math.sin(b)
            t = config.fdm_pick(0.24, 0.4)
            rows.append((px, py, max(ground_z(f, px, py), H + 0.7) + 0.12 + 0.08 * math.sin(9 * u), t, *([max(t, w * (0.8 + 0.8 * math.sin(math.pi * min(u + 0.15, 1))))] * 2)))
        ops.append(("add", Loft(rows, (-math.sin(math.radians(a)), math.cos(math.radians(a)), 0), n=20, blade=True), 0.05))
        ops.append(("add", Sphere(rows[0][:3], 0.5), 0.12))  # holdfast
    for x, y, r in ((-8.4, -0.9, 0.62), (-7.9, -2.0, 0.5), (0.9, 6.0, 0.62), (2.2, 6.7, 0.5), (3.4, 5.2, 0.6), (-1.4, 5.9, 0.5), (-6.5, -4.6, 0.5)):  # limpets
        z = ground_z(f, x, y)
        ops.append(("add", Cone((x, y, z - 0.1), (x, y, z + 0.3), r, 0.34), 0.04))
    for i in range(26):  # barnacles, in two drifts
        c = ((-3.2, 5.2), (4.9, 4.4))[i % 2]
        x, y = np.array(c) + rng.normal(0, 0.95, 2)
        z = ground_z(f, x, y)
        if z > H + 1.5:
            ops.append(("add", Cone((x, y, z - 0.1), (x, y, z + 0.2), 0.36, 0.27), 0.04))
            ops.append(("sub", Sphere((x, y, z + 0.52), 0.17), 0.02))
    c = np.array([0.4, -3.35])
    for j in range(5):  # starfish on the ledge in front of her
        p = [c + k * np.array([math.cos(1.257 * j + 0.3 + 0.2 * k), math.sin(1.257 * j + 0.3 + 0.2 * k)]) for k in (0, 0.7, 1.35)]
        ops.append(("add", tube([(*q, max(ground_z(f, *q), H + 0.8) + 0.12) for q in p], [0.42, 0.36, 0.3]), 0.12))
    return ops


# ------------------------------------------------------------------ the seal
class Pelt:
    """Wet pelt: blotches standing a little proud of the coat."""

    def __init__(self, seed):
        self.n, self.m = Noise3(1.35, seed), Noise3(0.7, seed + 1)

    def __call__(self, X, Y, Z):
        q = self.n(X, Y, Z) + 0.2 * self.m(X, Y, Z)
        return -config.fdm_pick(0.17, 0.12) * _smoothstep(-0.05, 0.55, q)  # softer than the voxels: a steep edge reads as a crack


def on(prim, pelt):
    return Displace(prim, pelt, 0.18)


def flipper(root, ax, side, L, spread, lens, r0, bend=(0, 0, 0)):
    """Webbed flipper: five digits fanned from root along ax, broad along side, claws at the tips, web between them."""
    ax, side = _n(ax), _n(side)
    fp = config.fdm_pick
    tips, ops = [], []
    for i, l in enumerate(lens):
        g = spread * (i - 2) / 2
        d = ax * math.cos(g) + side * math.sin(g)
        o = root + side * 0.28 * r0 * (i - 2)
        m, t = o + d * L * l * 0.55, o + d * L * l + np.asarray(bend, float)
        ops.append(("add", tube([o, m, t], [r0 * 0.75, fp(0.4, 0.55), fp(0.33, 0.52)]), 0.18))
        tips.append((o, m, t))
    for (o, m, t), (o2, m2, t2) in zip(tips, tips[1:]):  # web, stopping short of the tips
        for u in (0.3, 0.6):
            ops.append(("add", tube([(o + o2) / 2, (m * (1 - u) + m2 * u), (t * (1 - u) + t2 * u) * 0.84 + (m * (1 - u) + m2 * u) * 0.16], [0.4, 0.33, 0.31]), 0.15))
    return ops


def seal_head(C, M, s, pelt, empty):
    """Grey seal's head facing local -Y. empty: the hollow-eyed face of the shed skin."""
    P = lambda *q: C + s * (M @ np.asarray(q, float))  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(*q), np.array(rad) * s, M if rr is None else M @ rr)  # noqa: E731
    T = lambda pts, rs: cord([P(*p) for p in pts], [r * s for r in rs])  # noqa: E731
    ops = [("add", on(E((0, 0.2, 0.1), (1.6, 1.8, 1.4)), pelt), 0.3), ("add", E((0, -1.35, -0.25), (0.95, 1.05, 0.78)), 0.4),
           ("add", E((0, -1.5, -0.8), (0.66, 0.8, 0.36)), 0.15), ("add", E((0, -2.18, 0.08), (0.36, 0.36, 0.28)), 0.15)]
    for k in (-1, 1):
        ops += [("add", E((k * 0.45, -2.05, -0.3), (0.6, 0.55, 0.5)), 0.12)]  # whisker pads
        if empty:
            ops += [("add", E((k * 0.84, -1.05, 0.5), (0.66, 0.5, 0.62), rot_matrix(0, 0, k * 38)), 0.15), ("sub", E((k * 0.92, -1.45, 0.48), (0.42, 0.62, 0.4), rot_matrix(0, k * 20, k * 38)), 0.05)]
        else:
            ops += [("sub", E((k * 0.86, -1.4, 0.42), (0.52, 0.34, 0.48), rot_matrix(0, 0, k * 38)), 0.1), ("add", E((k * 0.78, -1.02, 0.42), (0.52, 0.5, 0.5)), 0.02)]
        ops.append(("sub", T([(k * 0.12, -2.62, 0.2), (k * 0.3, -2.5, 0.42)], [0.13, 0.13]), 0.03))  # nostrils, a V
        ops.append(("sub", T([(0, -2.62, -0.45), (k * 0.45, -2.5, -0.72), (k * 0.95, -1.7, -0.62)], [0.12, 0.12, 0.1]), 0.05))  # mouth
        ops.append(("sub", Sphere(P(k * 1.42, 0.05, 0.42), 0.17 * s), 0.05))  # ear
        if not config.FDM:
            for a, b in ((0.42, -0.12), (0.72, -0.2), (0.5, -0.42), (0.82, -0.45)):  # whisker pits
                ops.append(("sub", Sphere(P(k * a, -2.62 + 0.62 * (a - 0.3), b), 0.1 * s), 0.02))
    return ops


TAIL = [(-1.5, 0.7, 8.1, 2.0), (-1.5, 0.8, 6.8, 2.5), (-0.9, 0.8, 5.4, 2.85), (1.2, 0.7, 4.8, 2.75), (3.9, 0.3, 4.5, 2.25), (6.2, -0.4, 4.6, 1.6), (7.9, -1.1, 5.3, 1.1), (8.8, -1.5, 6.5, 0.85)]
WATCH = np.array([6.0, -7.7])  # the live seal


def pelt_ops(H, pelt):
    ops = [("add", on(Loft([(*A(r[:3], H), r[3], r[3], r[3]) for r in TAIL], None, n=26), pelt), 0.0)]
    e = A(TAIL[-1][:3], H)
    lens = (1.0, 0.86, 0.76, 0.84, 0.97)  # the outer toes are the long ones
    ops += flipper(e - (0, 0, 0.4), (0.25, -0.62, 1.0), (0.35, 0.8, 0.45), 4.0, 0.55, lens, 0.75, (0.25, 0, 0))
    ops += flipper(e - (0, 0, 0.4), (0.15, 0.62, 1.0), (-0.3, 0.8, -0.5), 4.1, 0.55, lens, 0.75, (0.25, 0, 0))
    # the pelt creases where the tail lifts and where she turns out of it
    lf = ops[0][1].p
    for t, r in ((0.66, 0.1), (0.72, 0.12), (0.78, 0.12), (0.84, 0.1)):
        ops.append(("sub", cord([lf.surf(t + 0.012 * math.sin(a / 25), a, k, 0.03) for k, a in ((-1, 80), (-1, 40), (1, 5), (1, 45), (1, 85))], [0.05, r, r, r, 0.05]), 0.12))
    return ops


def collar(H, pelt):
    """The skin peeled down round her waist: a rolled lip, then a sagging flap in folds with an uneven edge."""
    n1 = Noise3(0.9, 77)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - AX[0], Y - AX[1], Z - H)
        th, r = np.arctan2(X, -Y), np.hypot(X, Y * 1.04)
        lip = 8.25 + 0.3 * np.sin(2 * th + 0.8) + 0.16 * np.sin(5 * th)
        hem = 5.75 + 0.45 * np.sin(3 * th + 0.5) + 0.25 * np.sin(7 * th + 1)
        q = np.clip(lip - Z, 0, 4)
        fold = 1 - 2 * np.abs(np.sin(4.5 * th + 0.5 * np.sin(2 * th) + 0.3 * q)) ** 1.4
        R = np.interp(q, (0, 0.45, 1.0, 1.8, 3.0), (2.3, 2.75, 2.75, 3.05, 3.35)) - np.interp(q, (0, 0.8, 2.5), (0.05, 0.1, 0.3)) * fold + 0.05 * n1(X, Y, Z)
        d = np.maximum(np.maximum(r - R, Z - lip), hem - Z)
        k = 0.35  # rounded lip and hem
        a, b = np.maximum(r - R + k, 0), np.maximum(np.maximum(Z - lip, hem - Z) + k, 0)
        return 0.75 * (np.where((a > 0) & (b > 0), np.hypot(a, b) - k, d) + pelt(X, Y, Z))

    return Func(fn, (AX[0] - 3.9, AX[1] - 3.9, H + 4.6), (AX[0] + 3.9, AX[1] + 3.9, H + 9.0))


def skin_ops(H, pelt):
    """Face and fore-flippers of the shed skin, hanging over the front of the rock."""
    M = rot_matrix(6, 0, -24)
    C = A((-4.5, -4.35, 3.45), H)
    b = M @ np.array([0, 1.0, 0.0])
    up = (-0.3, -0.75, 0.6)
    neck = Loft([(*A((-2.6, -1.2, 7.0), H), 1.7, 0.9, 1.0), (*A((-3.2, -2.3, 5.7), H), 1.75, 0.8, 1.2), (*A((-3.7, -2.9, 4.4), H), 1.6, 0.9, 1.5), (*(C + b * 0.2), 1.5, 1.2, 1.2)], up, n=14)
    ops = [("add", on(neck, pelt), 0.35)]
    for t, r in ((0.2, 0.13), (0.38, 0.15), (0.56, 0.15)):  # slack skin
        ops.append(("sub", cord([neck.surf(t + 0.03 * math.cos(a / 30), a, k, 0.04) for k, a in ((-1, 85), (-1, 40), (1, 5), (1, 45), (1, 85))], [0.05, r, r, r, 0.05]), 0.15))
    ops += seal_head(C, M, 1.0, pelt, True)
    lens = (1.0, 0.98, 0.9, 0.8, 0.68)
    a = A((1.0, -2.0, 6.4), H)
    ops.append(("add", on(tube([A((0.5, -1.4, 7.2), H), a, A((1.7, -2.9, 5.0), H)], [0.8, 0.95, 0.8]), pelt), 0.3))
    ops += flipper(A((1.6, -2.75, 5.2), H), (0.25, -0.42, -1.0), (1.0, 0.1, 0.2), 3.0, 0.4, lens, 0.8, (0, -0.2, 0))
    ops.append(("add", on(tube([A((-3.2, 2.3, 7.2), H), A((-3.8, 3.2, 6.2), H), A((-4.2, 3.7, 5.0), H)], [0.8, 0.95, 0.8]), pelt), 0.3))
    ops += flipper(A((-4.1, 3.6, 5.2), H), (-0.2, 0.35, -1.0), (-1.0, -0.35, 0.1), 2.9, 0.4, lens, 0.8, (0, 0.2, 0))
    return ops


def watcher_ops(H, pelt):
    M = rot_matrix(-14, 0, -38)
    C = A((*WATCH, 2.5), H)
    return [("add", tube([A((*(WATCH + (0.35, 0.45)), 0.2), H), C + (0.2, 0.25, -0.5)], [1.5, 1.1]), 0.0)] + seal_head(C, M, 0.82, pelt, False)


# ------------------------------------------------------------------ the woman
def body_ops(H):
    n1 = Noise3(0.8, 5)

    def wet(X, Y, Z):  # clinging linen, gathered at the waist
        th = np.arctan2(X - AX[0], -(Y - AX[1]))
        z = Z - H
        g = np.interp(z, (7.5, 9.5, 11.5, 13.0), (0.17, 0.12, 0.06, 0.02))
        return g * np.sin(9 * th + 0.9 * np.sin(3 * th + z) + 0.25 * z) + 0.07 * n1(X, Y, Z * 0.6) * (z < 13.2)

    t = Loft([(*A((-1.5, 0.75, 7.4), H), 1.85, 1.5, 1.4), (*A((-1.5, 0.7, 8.9), H), 1.7, 1.35, 1.25), (*A((-1.5, 0.45, 10.7), H), 2.0, 1.55, 1.45),
              (*A((-1.45, 0.35, 12.1), H), 2.3, 1.45, 1.5), (*A((-1.42, 0.4, 13.1), H), 2.0, 1.05, 1.15), (*A((-1.4, 0.35, 13.7), H), 1.1, 0.8, 0.85)], (0, -1.0, 0), n=18)
    ops = [("add", Displace(t, wet, 0.25), 0.0)]
    for s in (-1, 1):
        ops.append(("add", Ellipsoid(A((-1.45 + s * 0.88, -0.62, 11.2), H), (0.95, 0.75, 0.95)), 0.5))
    # neck, collar bones, neckline of the shift
    ops.append(("add", tube([A((-1.4, 0.45, 13.0), H), A((-1.3, 0.1, 14.6), H), A((-1.2, -0.1, 15.8), H)], [0.95, 0.78, 0.8]), 0.35))
    ops.append(("add", cord([A(q, H) for q in ((-3.1, 0.2, 13.55), (-2.5, -0.62, 13.0), (-1.45, -1.12, 12.5), (-0.4, -0.65, 13.0), (0.25, 0.15, 13.5))], [0.16, 0.24, 0.26, 0.24, 0.16]), 0.08))
    for s in (-1, 1):
        ops.append(("add", cord([A((-1.42 + s * 0.25, -0.55, 13.3), H), A((-1.42 + s * 1.5, -0.2, 13.62), H)], [0.16, 0.18]), 0.15))
    return ops


def arm_ops(H, s):
    sh, el, ha = A(SH[s], H), A(EL[s], H), A(HAND[s], H)
    d, u = _n(ha - el), _n(el - sh)
    cuff = el + d * 0.75
    ops = [("add", Sleeve(sh, el, 1.02, 0.92, 0.17, 1.05, 1.0 + s), 0.45), ("add", Sphere(el, 0.86), 0.2), ("add", Sleeve(el, cuff, 0.9, 0.98, 0.1, 0.8, 2.0), 0.2)]
    q = np.cross(d, u)
    q = _n(q) if np.linalg.norm(q) > 1e-3 else np.array([1.0, 0, 0])
    p = np.cross(q, d)
    ops.append(("add", cord([cuff + d * 0.12 + (q * math.cos(g) + p * math.sin(g)) * 0.86 for g in np.linspace(0, 2 * math.pi, 11)], [0.24] * 11), 0.08))  # turned cuff
    wr = ha - d * (1.0 if s > 0 else 0.5)
    ops.append(("add", tube([cuff - d * 0.3, cuff * 0.6 + wr * 0.4, wr], [0.74, 0.7, 0.5]), 0.06))
    return ops


def braced_hand(H, zf):
    """Right hand flat on the rock, fingers spread toward the front and the edge. zf(x, y): height of the rock."""
    w = A(HAND[-1], H) - _n(A(HAND[-1], H) - A(EL[-1], H)) * 0.5
    c = np.array([-6.45, -1.05])
    kn = np.array([*c, zf(*c) + 0.45])
    ops = [("add", tube([w, (w + kn) / 2 + (0, -0.1, 0.12), kn], [0.52, 0.6, 0.55]), 0.15), ("add", Ellipsoid(kn, (0.85, 0.75, 0.42)), 0.2)]
    for i, (a, L) in enumerate(((-128, 1.65), (-108, 1.95), (-88, 1.95), (-66, 1.75))):
        o = np.array([math.cos(math.radians(a)), math.sin(math.radians(a))])
        b = c + np.array([0.42 * (i - 1.5), -0.35])
        m, t = b + o * L * 0.5, b + o * L
        ops.append(("add", tube([(*b, kn[2] + 0.05), (*m, max(zf(*m), kn[2] - 0.6) + 0.4), (*t, max(zf(*t), kn[2] - 0.8) + 0.2)], [0.36, 0.34, 0.31]), 0.06))
    t = c + (1.25, -0.35)
    ops.append(("add", tube([w + (0.2, 0, -0.1), (*(c + (0.85, 0.15)), kn[2]), (*t, zf(*t) + 0.25)], [0.4, 0.37, 0.32]), 0.1))
    return ops


def fist_ops(H):
    """Left fist closed round the rope of hair."""
    p, e = A(HAND[1], H), A(EL[1], H)
    w = _n(A(TRESS[4], H) - A(TRESS[2], H))
    n = _n((e - p) - ((e - p) @ w) * w)
    b = np.cross(w, n)
    if b[1] > 0:  # knuckles to the front
        b = -b
    M = np.stack([w, b, n], 1)
    ops = [("add", Ellipsoid(p + n * 0.68 + b * 0.2, (1.0, 0.62, 0.62), M), 0.2), ("add", tube([p + n * 1.3, p + n * 0.7], [0.52, 0.6]), 0.2)]
    for i in range(4):
        c = p + w * (0.52 * (i - 1.5))
        q = [c + (n * math.cos(t) + b * math.sin(t)) * 0.86 * k for t, k in zip(np.radians((30, 78, 130, 180, 222)), (1.0, 1.12, 1.03, 1.08, 0.95))]
        ops.append(("add", cord(q, [0.3, 0.34, 0.28, 0.31, 0.26]), 0.04))
    ops.append(("add", cord([p + n * 0.8 - w * 0.5, p + n * 0.4 - w * 1.05 + b * 0.55, p - n * 0.45 - w * 0.95 + b * 0.7], [0.38, 0.35, 0.3]), 0.08))  # thumb
    return ops


def head_ops(H):
    """Young woman's head, local frame: faces -Y, z up, origin in the middle of the skull."""
    C = A(HEAD, H)
    P = lambda *q: C + HS * (HROT @ np.asarray(q, float))  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(*q), np.array(rad) * HS, HROT if rr is None else HROT @ rr)  # noqa: E731
    T = lambda pts, rs: cord([P(*p) for p in pts], [r * HS for r in rs])  # noqa: E731
    ops = [("add", E((0, 0.15, 0.5), (1.3, 1.55, 1.4)), 0), ("add", E((0, -0.45, -0.55), (1.02, 1.05, 1.15)), 0.45), ("add", E((0, -1.12, -1.4), (0.42, 0.4, 0.34)), 0.4)]
    for s in (-1, 1):
        ops += [("add", E((s * 0.72, -0.95, -0.3), (0.42, 0.4, 0.36)), 0.3), ("sub", E((s * 0.53, -1.52, 0.2), (0.4, 0.32, 0.25), rot_matrix(0, s * 6, 0)), 0.14),
                ("add", E((s * 0.52, -1.1, 0.16), (0.34, 0.33, 0.28)), 0.02), ("add", T([(s * 0.2, -1.3, 0.22), (s * 0.52, -1.46, 0.38), (s * 0.88, -1.14, 0.2)], [0.07, 0.11, 0.08]), 0.04),
                ("add", T([(s * 0.18, -1.38, 0.55), (s * 0.55, -1.4, 0.68), (s * 0.98, -1.06, 0.5)], [0.09, 0.12, 0.08]), 0.12)]
        ops.append(("sub", Sphere(P(s * 0.52 + 0.04, -1.5, 0.15), 0.12 * HS), 0.02))
    ops += [("add", T([(0, -1.36, 0.45), (0, -1.56, 0.08), (0, -1.78, -0.28)], [0.15, 0.17, 0.2]), 0.12), ("add", E((0, -1.52, -0.38), (0.31, 0.24, 0.15)), 0.08),
            ("add", T([(-0.42, -1.24, -0.76), (-0.14, -1.47, -0.7), (0, -1.47, -0.73), (0.14, -1.47, -0.7), (0.42, -1.24, -0.76)], [0.06, 0.13, 0.12, 0.13, 0.06]), 0.04),
            ("add", T([(-0.36, -1.24, -0.94), (0, -1.45, -0.98), (0.36, -1.24, -0.94)], [0.07, 0.15, 0.07]), 0.04),
            ("sub", T([(-0.46, -1.32, -0.84), (0, -1.6, -0.84), (0.46, -1.32, -0.84)], [0.05, 0.08, 0.05]), 0.02)]
    return ops


TRESS = [(-0.35, -0.75, 18.0), (0.55, -0.75, 16.4), (0.95, -1.7, 14.2), (1.0, -3.0, 12.1), (0.8, -3.3, 10.2), (0.55, -3.05, 8.6), (0.35, -2.75, 7.3)]


def hair_ops(H):
    C = A(HEAD, H)
    P = lambda *q: C + HS * (HROT @ np.asarray(q, float))  # noqa: E731
    fp = config.fdm_pick
    ops = [("add", Ellipsoid(P(0, 0.45, 0.62), np.array([1.52, 1.62, 1.52]) * HS, HROT), 0.05), ("add", Loft([(*P(0, 1.1, 0.4), 1.5, 1.0, 1.1), (*P(0, 1.35, -1.2), 1.4, 0.9, 1.1), (*A((-1.5, 1.9, 13.0), H), 1.5, 0.8, 0.9),
           (*A((-1.6, 2.1, 10.8), H), 1.55, 0.6, 0.8), (*A((-1.6, 2.2, 8.9), H), 1.3, 0.5, 0.75)], (0, 1.0, 0), n=16), 0.35)]
    # locks combed back from the parting, then down the back
    for s in (-1, 1):
        for j, (y, k) in enumerate(((-0.95, 0.0), (-0.45, 0.3), (0.1, 0.62), (0.7, 1.0))):
            a = P(s * 0.1, y - 0.1, 2.02 - 0.32 * max(0, -y) - 0.1 * max(0, y))
            b = P(s * 1.2, y * 0.75 + 0.15, 1.45)
            c = P(s * 1.62, 0.1 + 0.42 * j, 0.1)
            x = -1.5 + s * (1.75 - 0.42 * j)
            e = A((x, 1.75 + 0.22 * j, 13.2), H)
            if s < 0 or j > 0:
                g, z = A((x * 1.02, 2.5 + 0.1 * j, 10.8), H), A((x + 0.25 * math.sin(2.1 * j + s), 2.75 + 0.1 * j, 8.5 - 0.35 * ((j + (s > 0)) % 3)), H)
                ops.append(("add", cord([a, b, c, P(s * 1.45, 0.75 + 0.3 * j, -1.5), e, g, z], [0.24, 0.34, 0.4, 0.42, 0.45, 0.43, fp(0.32, 0.5)]), 0.06))
            else:
                ops.append(("add", cord([a, b, c], [0.24, 0.34, 0.4]), 0.06))
    for j in range(7):  # the fall behind, from the crown
        q = (j - 3) / 3
        a, b = P(q * 0.25, 0.75, 1.98), P(q * 0.75, 1.75, 1.35)
        c, d = P(q * 1.0, 2.2, 0.1), P(q * 1.15, 2.25, -1.4)
        e = A((-1.55 + q * 1.25, 2.75, 12.6), H)
        g = A((-1.6 + q * 1.3 + 0.3 * math.sin(2.6 * j + 1), 2.8 + 0.22 * math.sin(4.1 * j), 10.6), H)
        z = A((-1.6 + q * 1.15 + 0.35 * math.sin(2.3 * j), 2.95 + 0.25 * math.cos(3.3 * j), 9.0 - (0.0, 1.0, 0.3, 1.3, 0.6, 0.1, 0.9)[j]), H)
        ops.append(("add", cord([a, b, c, d, e, g, z], [0.24, 0.32, 0.36, 0.38, 0.4, 0.38, fp(0.31, 0.5)]), 0.05))
    # the rope through her fist: three strands wound together, dripping at the end
    core = Loft([(*A(q, H), r, r, r) for q, r in zip(TRESS, (0.35, 0.5, 0.5, 0.46, 0.5, 0.5, 0.4))], None, n=28, cap=1.0)
    ops.append(("add", core, 0.1))
    for ph in range(3):
        rows = []
        for q in np.linspace(0.06, 1, 34):
            c, _T, U, S, _r = core.at(q)
            g = 2 * math.pi * (ph / 3 + 2.1 * q)
            rows.append((*(c + (U * math.cos(g) + S * math.sin(g)) * 0.36), 0.36, 0.36, 0.36))
        ops.append(("add", Loft(rows, None, n=80, cap=1.0), 0.04))
    # one loose lock down the right side of her face
    ops.append(("add", cord([P(-0.2, -1.0, 1.75), P(-1.12, -0.85, 1.0), P(-1.35, -0.7, -0.4), A((-2.75, -0.75, 14.0), H), A((-2.75, -1.25, 12.2), H), A((-2.6, -1.3, 10.8), H)], [0.24, 0.32, 0.36, 0.38, 0.36, fp(0.3, 0.5)]), 0.05))
    return ops


def build(seed=1861):
    global TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    pelt = Pelt(seed)
    f = Field((-R - 0.2, -R - 0.2, H - 0.8), (R + 0.2, R + 0.2, H + 20.0), config.vox(0.08))
    X, Y, Z = f.grid()
    f.apply_ops(rock_ops(H))
    f.d = np.maximum(f.d, np.hypot(X, Y) - (R_top - 0.7) + 0.35 * Noise3(1.3, seed + 9)(X, Y, Z * 1.6)).astype(np.float32)
    sea(f, H, seed)
    zf = lambda x, y: ground_z(f, x, y)  # noqa: E731
    hand = braced_hand(H, zf)
    f.apply_ops(shore_ops(f, H))
    new = lambda: Field(f.lo, f.lo + f.h * (f.n - 1) - 1e-6, f.h)  # noqa: E731
    g = new()  # the seal and its skin
    g.apply_ops(pelt_ops(H, pelt))
    g.add(collar(H, pelt), 0.12)
    g.apply_ops(skin_ops(H, pelt) + watcher_ops(H, pelt))
    f.d = np.minimum(f.d, g.d)
    g = new()  # the woman
    g.apply_ops(body_ops(H) + arm_ops(H, -1) + arm_ops(H, 1))
    b = new()
    b.apply_ops(head_ops(H) + hair_ops(H))
    g.d = np.minimum(g.d, b.d)
    del b
    g.apply_ops(hand + fist_ops(H))
    f.d = np.minimum(f.d, g.d)
    del g
    if config.FDM:
        f.d -= 0.09  # thicker all over
    r = np.hypot(X, Y)
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(r - np.where(Z < H + 2.0, R_top - 0.2, R - 0.15), f.d.shape)).astype(np.float32)
    f.fill_voids()
    f.d[np.abs(f.d) < 1e-3] = 1e-3  # no surface exactly through a grid point
    TOP = float(HEAD[2] + 2.15 * HS)
    m = f.to_manifold()
    if config.QUALITY == "print":  # merge the flat runs of voxel facets, far below print resolution
        m = m.simplify(0.008)
    base, _ = textured_base(D, "rocky", seed=seed)
    out = no_specks(base + m, n=200)
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(x, 1) for x in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume()) if len(parts) > 1 else out


def measure_height(m):
    """Top of the head above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/selkie.py",
#  "items": [
#   {"id": "detail:selkie", "name": "Selkie", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/selkie.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["coast", "water"],
#     "features": ["flippers", "long hair", "peeled sealskin", "seal face", "seal tail", "skerry"],
#     "gear": ["sealskin", "shift"],
#     "origin": ["irish", "scottish"],
#     "pose": ["sitting up out of her sealskin on a rock, wringing out her hair"],
#     "race": ["selkie"],
#     "role": ["shapeshifter"]}}
#  ]}
# ///

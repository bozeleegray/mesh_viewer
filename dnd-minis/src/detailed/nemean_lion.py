"""Nemean Lion, Large, 50 mm base: the invulnerable lion of Greek myth whose golden hide no weapon could
pierce. It stands on the rocks over its den and roars, among the weapons that failed on it.

Detail pass: a lion of its own, no longer the Lion (`lion.py`) with world-aligned scale rings over its coat, in
front of an arch of balls.
- Pose: forepaws up on a higher block, chest out, head raised and turned to its left in a full roar.
- Body: shoulder blades, triceps and forearms, a deep rib cage over a tucked belly, thighs, hocks and tendons, under
  a short coat of layered locks.
- Mane: a mass of long, pointed locks in rings from the cheeks to the shoulders and down the chest, each its own
  curved lock, swept back; tufts at the elbows and a brush on the lashing tail.
- Head: the Lion's snarling face (`lion.head_ops`), jaws wide.

Base (rocky): fractured limestone blocks with the mouth of the den under them, a skull and bones inside; a spear
splintered into three with its head crumpled, a sword bent nearly double, snapped arrows, and a bronze shield torn
through by three claws.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix, smax
from detailed import lion
from detailed.bodyfur import LockFur
from detailed.canine import FlatCone, _basis, _n, fur_pass, paw_ops
from detailed.folk import Torus
from detailed.undead import Tube, skull_ops, spline

META = {"name": "Nemean Lion", "diam": 50.0, "size": "L", "height": 30.0, "color": (196, 160, 70)}
TAGS = {"category": "monster", "race": "nemean lion", "creature_type": "monstrosity", "role": "predator",
        "weapons": ["bite", "claws"], "gear": ["broken weapons"], "armor": "none",
        "features": ["impenetrable hide", "mane", "roar", "den", "broken weapons"], "pose": "roaring on the rocks"}
TOP = None


def _limb(pts, rs, n=5):
    Q = np.array(spline(pts, n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


def _lock(p, d, bend, ln, r, tip=None):
    """A pointed lock of hair from p along d, its end carried by `bend`."""
    p, d, bend = np.asarray(p, float), _n(d), np.asarray(bend, float)
    tip = config.fdm_pick(0.38, 0.56) if tip is None else tip
    return _limb([p - d * 0.5, p + d * ln * 0.35 + bend * 0.1, p + d * ln * 0.72 + bend * 0.5, p + d * ln + bend], [r, r * 1.05, r * 0.75, tip], 3)


def _block(c, half, top_n, seed, crust):
    """A fractured limestone block: planes with bedding steps. half: rough (x, y, z) half sizes; top_n: normal of the top."""
    rng = np.random.default_rng(seed)
    c = np.asarray(c, float)
    planes = [(_n(top_n), half[2])]
    for j in range(9):
        a = 2 * math.pi * j / 9 + rng.uniform(-0.25, 0.25)
        n = _n(np.array([math.cos(a), math.sin(a), rng.uniform(-0.05, 0.3)]))
        planes.append((n, rng.uniform(0.86, 1.04) / math.sqrt((math.cos(a) / half[0]) ** 2 + (math.sin(a) / half[1]) ** 2)))
    for j in range(3):  # knocked-off corners
        a = rng.uniform(0, 2 * math.pi)
        n = _n(np.array([math.cos(a), math.sin(a), 1.0]))
        planes.append((n, (half[2] + 1.0 / math.sqrt((math.cos(a) / half[0]) ** 2 + (math.sin(a) / half[1]) ** 2)) * 0.655))

    def fn(X, Y, Z):
        x, y, z = X - c[0], Y - c[1], Z - c[2]
        d = None
        bed = config.fdm_pick(0.28, 0.18) * np.clip(np.sin(2 * np.pi * (Z + 0.12 * X - 0.1 * Y) / 2.7) * 3, -1, 1)
        for i, (n, r) in enumerate(planes):
            v = n[0] * x + n[1] * y + n[2] * z - r + (bed if 0 < i < 10 else 0)
            d = v if d is None else smax(d, v, 0.2)
        return (d + crust(X, Y, Z)) * 0.8
    e = np.array(half) + 2.2
    return Func(fn, c - e, c + e)


def _shield(c, M):
    """Bronze hoplite shield: dished, rimmed, torn by three claws. Columns of M: across, up, out."""
    t = config.fdm_pick(0.58, 0.8)

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        u, v, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        r = np.sqrt(u * u + v * v)
        dome = w - 1.5 * np.sqrt(np.clip(1 - (r / 5.0) ** 2, 0, 1)) * (r < 4.3) - 0.76 * (r >= 4.3)
        key = 0.16 * np.maximum(np.exp(-((r - 3.75) / 0.17) ** 2), np.exp(-((r - 1.0) / 0.2) ** 2))  # raised rings
        rim = 0.2 * np.clip((r - 4.25) / 0.1, 0, 1)
        body = np.maximum(r - 5.2, np.abs(dome) - t - rim - key)
        tear = 10.0
        for k in range(3):
            uu = u - (-1.9 + 1.95 * k) - 0.22 * v
            wd = 0.33 * np.sqrt(np.clip(1 - ((v + 0.4 - 0.3 * k) / 3.1) ** 2, 0, 1))
            tear = np.minimum(tear, np.maximum(np.abs(uu) - wd, np.abs(v + 0.4 - 0.3 * k) - 3.1))
        lips = 0.24 * np.exp(-(np.clip(tear, 0, 9) / 0.3) ** 2)  # torn edges curl out
        return np.maximum(body - lips, -tear) * 0.7
    return Func(fn, c - 6.2, c + 6.2)


def _rocks(H, R_top, seed):
    n1, n2 = Noise3(2.4, seed), Noise3(0.7, seed + 1)

    def crust(X, Y, Z):
        a = n1(X, Y, Z)
        return 0.32 * a + 0.12 * n2(X, Y, Z) + config.fdm_pick(0.18, 0.08) * np.clip(1 - np.abs(a) / 0.07, 0, 1)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    g = Field((-R_top, -R_top, H - 0.6), (R_top, R_top, H + 13.5), config.vox(0.15))
    g.add(_block(P(0.4, 8.5, 0.0), (10.5, 11.5, 4.2), (0.0, -0.05, 1.0), seed + 2, crust))
    g.add(_block(P(0.2, -5.6, 1.5), (8.6, 7.6, 7.2), (0.03, 0.10, 1.0), seed + 3, crust), k=0.15)
    g.add(_block(P(-10.8, -1.0, 0.0), (4.8, 6.0, 3.4), (-0.2, 0.1, 1.0), seed + 4, crust), k=0.15)
    g.add(_block(P(10.6, 1.2, 0.0), (4.6, 5.4, 2.5), (0.2, -0.15, 1.0), seed + 5, crust), k=0.15)
    # the den: a dark mouth under the front block
    g.sub(Ellipsoid(P(0.9, -12.4, 1.9), (4.9, 6.4, 3.7), rot_matrix(0, 7, 0)), k=0.35)
    rng = np.random.default_rng(seed)
    for _ in range(13):  # spalls
        a, r, s = rng.uniform(0, 2 * math.pi), rng.uniform(17, 21.5), rng.uniform(0.6, 1.4)
        g.add(Box(P(r * math.cos(a), r * math.sin(a), 0.3), np.array([s, s * 0.8, s * 0.6]), 0.1, rot_matrix(*rng.uniform(-22, 22, 2), rng.uniform(0, 180))), k=0.08)
    X, Y, Z = g.grid()
    g.d = np.maximum(g.d, np.maximum((H - 0.5) - np.broadcast_to(Z, g.d.shape), np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3))).astype(np.float32)
    return g


def _relics(H, R_top, seed):
    """Weapons, shield and bones round the foot of the rocks."""
    rf, rh = config.r_feature, config.r_haft(0.46)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    g = Field((-R_top, -R_top, H - 0.3), (R_top, 3.0, H + 11.5), config.vox(0.115))
    g.add(_shield(P(-14.0, -11.2, 4.4), np.stack([_n(np.array([0.78, -0.62, 0.05])), _n(np.cross(_n(np.array([-0.42, -0.62, 0.66])), _n(np.array([0.78, -0.62, 0.05])))), _n(np.array([-0.42, -0.62, 0.66]))], 1)))
    # skull and long bones in the den mouth
    g.apply_ops(skull_ops(P(3.0, -14.6, 2.3), rot_matrix(-6, 16, 18), s=0.95, jaw_open=0.0, teeth=not config.FDM)[0])
    for a, b in (((-3.0, -16.4, 0.8), (0.4, -18.2, 0.9)), ((-1.6, -13.2, 0.9), (1.0, -16.0, 1.2))):
        a, b = P(*a), P(*b)
        d = _n(b - a)
        sd = np.cross(d, (0, 0, 1.0))
        g.add(Tube([a, (a + b) / 2, b], [0.55, 0.42, 0.55]), k=0.1)
        for e in (a, b):
            for sg in (-1, 1):
                g.add(Sphere(e + sd * sg * 0.38, 0.55), k=0.15)
    # spear in three pieces, the ends splintered, the head crumpled back on itself
    for a, b in (((8.4, -18.6, 0.6), (15.0, -14.0, 0.75)), ((16.6, -11.8, 0.6), (20.0, -5.6, 0.85)), ((5.4, -20.6, 0.6), (0.4, -21.2, 0.6))):
        a, b = P(*a), P(*b)
        d = _n(b - a)
        g.add(Tube([a, b], [rh, rh]), k=0.05)
        for j in range(3):
            q = 2.1 * j + a[0]
            o = _n(np.cross(d, (0, 0, 1.0))) * math.cos(q) + np.array([0, 0, 1.0]) * abs(math.sin(q))
            g.add(_limb([b + o * 0.12, b + d * 0.9 + o * 0.35], [0.36, rf(0.3)], 2), k=0.05)
    hp, hd = P(0.4, -21.2, 0.6), _n(np.array([-1.0, -0.05, 0]))
    hs = np.cross(hd, (0, 0, 1.0))
    th = config.fdm_pick(0.36, 0.55)
    g.add(Tube([hp, hp + hd * 1.6], [0.72, 0.6]), k=0.06)
    g.add(Box(hp + hd * 2.6, np.array([1.3, 0.95, th]), 0.25, np.stack([hd, hs, (0, 0, 1.0)], 1)), k=0.1)
    g.add(_limb([hp + hd * 3.4, hp + hd * 4.2 + (0, 0, 0.5), hp + hd * 3.7 + (0, 0, 1.5), hp + hd * 2.7 + (0, 0, 1.9)], [0.72, 0.6, 0.5, rf(0.34)]), k=0.12)
    # sword leaning on the rock, blade bent
    sb = P(9.4, -11.6, 0.9)
    pts = [sb + (0, 0, 0.0), sb + (0.5, 1.4, 3.2), sb + (0.1, 1.9, 5.2), sb + (-1.0, 0.7, 6.8), sb + (-1.6, -1.2, 6.2)]
    Q = np.array(spline(pts, 5))
    T = np.gradient(Q, axis=0)
    for i in range(len(Q) - 1):
        t = _n(T[i])
        s_ = _n(np.array([1.0, 0.1, 0]) - t * (np.array([1.0, 0.1, 0]) @ t))
        w = 0.95 * (1 - 0.55 * max(0.0, i / (len(Q) - 1) - 0.7) / 0.3)
        g.add(Box((Q[i] + Q[i + 1]) / 2, np.array([w, th * 0.95, np.linalg.norm(Q[i + 1] - Q[i]) * 0.62]), 0.12, np.stack([s_, np.cross(t, s_), t], 1)), k=0.1)
    d = _n(pts[0] - pts[1])
    g.add(Tube([sb + (-1.6, 0, 0.2), sb + (1.6, 0, 0.2)], [0.5, 0.5]), k=0.06)
    g.add(Tube([sb, sb + d * 0.4 + (1.2, -1.2, -0.2), sb + (2.0, -2.0, -0.2)], [0.45, 0.45, 0.45]), k=0.06)
    g.add(Sphere(sb + (2.2, -2.2, -0.2), 0.75), k=0.06)
    # snapped arrows
    for x, y, a, ln in ((-6.6, -18.0, 0.4, 3.6), (-8.6, -16.4, 2.2, 2.8), (12.6, -17.2, 1.0, 3.2), (17.6, -3.4, 1.9, 3.0)):
        u = np.array([math.cos(a), math.sin(a), 0.06])
        a0 = P(x, y, 0.34)
        g.add(Tube([a0, a0 + u * ln], [rf(0.36)] * 2), k=0.04)
        v = np.cross(_n(u), (0, 0, 1.0))
        for sg in (-1, 1):
            g.add(_limb([a0 + u * 0.3 + v * sg * 0.25, a0 + u * 0.1 + v * sg * 0.75, a0 + u * 1.1 + v * sg * 0.7, a0 + u * 1.4 + v * sg * 0.25], [rf(0.3)] * 4, 2), k=0.08)
    if config.FDM:
        g.d -= 0.12
    X, Y, Z = g.grid()
    g.d = np.maximum(g.d, np.maximum((H - 0.2) - np.broadcast_to(Z, g.d.shape), np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3))).astype(np.float32)
    return g.to_manifold()


def build(seed=1212):
    global TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    rng = np.random.default_rng(seed)
    rocks = _rocks(H, R_top, seed)

    def ground(x, y):
        q = rocks.surface_point(P(x, y, 0.6), (0, 0, 1), t_max=11.0)
        return (q[2] - H if q is not None else 0.4) - 0.12
    f = Field((-9.5, -21.5, H + 2.0), (12.5, 22.0, H + 38.5), config.vox(config.fdm_pick(0.145, 0.155)))
    # ---- trunk
    ops = [("add", _limb([P(0, 11.4, 17.0), P(0, 6.4, 18.0), P(0, 1.0, 19.4), P(0, -3.6, 21.6), P(0.4, -7.2, 24.4)], [3.3, 3.1, 3.5, 3.6, 3.0], 3), 0.0),
           ("add", Ellipsoid(P(0, -1.8, 18.0), (3.7, 5.6, 4.9), rot_matrix(-14, 0, 0)), 1.6),  # rib cage
           ("add", Ellipsoid(P(0, -6.6, 19.0), (3.1, 2.7, 4.4), rot_matrix(-14, 0, 0)), 1.4),  # chest
           ("add", Ellipsoid(P(0, 10.6, 17.0), (3.4, 3.4, 3.3)), 1.4)]
    paws = []
    for sx, wx, wy in ((-1, -3.1, -6.8), (1, 3.4, -10.4)):
        gz = ground(wx, wy - 1.0)
        sh, el, wr = P(sx * 2.9, -5.0, 20.6), P(sx * 3.5, -3.6 + 0.35 * (wy + 6.8), 15.8), P(wx, wy + 0.5, gz + 2.6)
        pw = P(wx, wy, gz + 1.0)
        v = _n(wr - el)
        ops += [("add", Ellipsoid(P(sx * 2.7, -3.4, 20.8), (1.35, 2.6, 3.9), rot_matrix(-24, sx * 6, 0)), 1.0),  # shoulder blade
                ("add", Ellipsoid(P(sx * 3.2, -5.6, 18.4), (1.7, 2.3, 2.9), rot_matrix(16, 0, 0)), 0.8),  # upper arm
                ("add", Ellipsoid(P(sx * 3.3, -3.0, 17.6), (1.5, 1.8, 2.8), rot_matrix(-24, 0, 0)), 0.6),  # triceps
                ("add", _limb([sh, el], [2.2, 1.55], 2), 0.7), ("add", Sphere(el + (0, 0.9, 0.2), 0.95), 0.6),
                ("add", _limb([el, el + (wr - el) * 0.35, wr], [1.6, 1.6, 1.15], 3), 0.6),
                ("add", Ellipsoid(el + v * 2.6 + (0, -0.35, 0), (1.45, 1.5, 2.7), _basis(v, (0, -1, 0))), 0.5),
                ("add", _limb([wr, pw], [1.2, 1.15], 2), 0.4)]
        paws.append((P(wx, wy - 0.4, gz - 0.15), True, sx, 2.15))
    for sx, wx, wy in ((-1, -3.3, 8.8), (1, 3.4, 12.6)):
        gz = ground(wx, wy - 0.6)
        hp, st, hk, pw = P(sx * 2.4, 10.4, 16.8), P(sx * 3.5, wy - 4.2, gz + 8.4), P(wx, wy + 2.4, gz + 5.2), P(wx, wy + 0.6, gz + 1.0)
        ops += [("add", Ellipsoid((hp + st) / 2 + (sx * 0.2, 0.7, 0.8), (2.0, 3.6, 4.4), rot_matrix(28, 0, 0)), 1.0),  # thigh
                ("add", _limb([hp, st], [2.7, 1.8], 2), 0.8), ("add", Sphere(st + (0, -0.35, 0), 1.35), 0.6),
                ("add", _limb([st, st + (hk - st) * 0.35, hk], [1.75, 1.6, 0.95], 3), 0.6),
                ("add", _limb([st + (hk - st) * 0.35 + (0, 1.0, 0.7), hk + (0, 0.7, 0.4)], [0.8, 0.6], 2), 0.5),  # tendon
                ("add", Sphere(hk + (0, 0.55, 0.1), 0.95), 0.4), ("add", _limb([hk, pw], [1.1, 1.1], 2), 0.4)]
        paws.append((P(wx, wy, gz - 0.15), False, sx, 2.0))
    det = []
    for c, front, sx, s in paws:
        b, d = paw_ops(c, (0, -1, 0), (0, 0, 1), s=s, front=front, side=sx)
        ops += b
        det += d
    f.apply_ops(ops)
    # ---- coat
    side = LockFur([(P(0, 10.0, 16.5), P(0, -2.0, 18.5), 5.0)], (0, 0.85, -0.52), 0.95, 2.6, 0.17, seed)
    haunch = LockFur([(P(sx * 2.8, 9.0, 15.5), P(sx * 3.4, 6.8, 12.0), 2.8) for sx in (-1, 1)], (0, 0.3, -0.95), 0.9, 2.4, 0.16, seed + 1)
    fur_pass(f, [side, haunch], LockFur([], (0, 0.12, -1.0), 0.75, 2.0, 0.11, seed + 2), quiet=[(c + (0, -0.4, 0.5), c + (0, -2.4, 0.4), 1.6) for c, *_ in paws], band=0.6)
    for sx in (-1, 1):  # ribs just showing
        for j in range(4):
            pts = [f.surface_point(P(0, 2.6 - 1.7 * j - 1.4 * q, 19.4 - 3.6 * q), (sx, 0, -0.35 * q), t_max=6) for q in np.linspace(0, 1, 6)]
            pts = [p + (sx * 0.12, 0, 0) for p in pts if p is not None]
            if len(pts) > 3:
                f.sub(Tube(pts, [0.24] * len(pts)), k=0.6)
    f.apply_ops(det)
    # ---- tail
    tail = [P(0, 13.6, 17.4), P(0.6, 16.6, 15.6), P(2.4, 18.6, 12.8), P(5.4, 18.8, 12.6), P(7.6, 16.8, 15.4), P(7.4, 14.4, 18.4)]
    f.add(_limb(tail, [1.25, 0.95, 0.85, 0.8, 0.72, 0.7]), k=0.9)
    te, td = tail[-1], _n(tail[-1] - tail[-2])
    f.add(Ellipsoid(te + td * 1.0, (1.05, 1.05, 1.8), _basis(td, (1, 0, 0))), k=0.4)
    u = _n(np.cross(td, (1, 0, 0)))
    v = np.cross(td, u)
    for j in range(15):
        a = 2.4 * j
        o = u * math.cos(a) + v * math.sin(a)
        f.add(_lock(te + td * (0.11 * j - 0.5) + o * 0.62, td + o * 0.22, td * 0.5 - o * 0.45 + np.array([0.3, -0.35, 0]), 2.5, 0.6), k=0.14)
    # ---- mane
    s = 2.05
    hc = P(1.9, -11.4, 27.6)
    HM = rot_matrix(12, 0, 24)
    L = lambda x, y, z: hc + s * (HM @ np.array([x, y, z], float))  # noqa: E731
    mops = [("add", Ellipsoid(L(0, 1.0, 0.1), np.array([2.15, 1.7, 2.1]) * s, HM), 1.2),
            ("add", Ellipsoid(P(0.7, -6.6, 24.4), (4.7, 4.3, 5.2), rot_matrix(20, 0, 10)), 1.6),
            ("add", Ellipsoid(P(0.4, -7.4, 19.6), (3.9, 3.4, 4.6), rot_matrix(-12, 0, 0)), 1.6)]
    f.apply_ops(mops)
    AX0, AX1 = L(0, 0.35, 0.0), P(0.2, -1.8, 23.0)
    n_ring = 7
    locks = []  # roots are found on the bare mass first: a root found on another lock starts a chain of them
    for i in range(n_ring - 1, -1, -1):  # from the shoulders forward, so the front rings lie on top
        q = i / (n_ring - 1)
        o = AX0 + (AX1 - AX0) * q
        ax = _n((HM @ np.array([0, 1.0, 0.0])) * (1 - q) + _n(np.array([0, 0.75, -0.4])) * q)
        uu = _n(np.cross((0, 0, 1.0), ax))
        vv = np.cross(ax, uu)
        n = 17 + (i % 2)
        for j in range(n):
            a = 2 * math.pi * (j + 0.5 * (i % 2)) / n + rng.uniform(-0.08, 0.08)
            rd = uu * math.cos(a) + vv * math.sin(a)
            p = f.surface_point(o, rd, t_max=9.0)
            if p is None:
                continue
            low = max(0.0, -rd[2])
            d = ax * (0.95 - 0.35 * low) + rd * (0.42 - 0.2 * q) + np.array([0, 0, -0.35 - 0.75 * low])
            ln = (3.6 + 1.5 * q + 1.0 * low) * rng.uniform(0.85, 1.15)
            locks.append(_lock(p - rd * 0.5, d, np.array([rng.uniform(-0.5, 0.5), 0.2, -0.6]), ln, 0.92 * rng.uniform(0.85, 1.1)))
    chest = []
    for i, z in enumerate(np.linspace(15.2, 23.5, 7)):  # down the chest, the upper rows on top
        for x in np.linspace(-3.0, 3.0, 6) + (0.3 if i % 2 else -0.3):
            p = f.surface_point(P(0.4 + 0.5 * x, -5.0, z), (0.16 * x, -1.0, 0), t_max=9.0)
            if p is not None:
                chest.append(_lock(p + (0, 0.35, 0), (0.1 * x, -0.12, -1.0), (rng.uniform(-0.45, 0.45), 0.75, -0.2), rng.uniform(2.9, 3.9), 0.86))
    for q in chest + locks:
        f.add(q, k=0.16)
    for sx in (-1, 1):  # elbow tufts
        for j in range(4):
            f.add(_lock(P(sx * 3.4, -2.2 - 0.3 * j, 16.4 - 0.7 * j), (sx * 0.1 * (j - 1.5), 0.6, -0.9), (0, 0.1, -0.4), 2.0, 0.55), k=0.2)
    # ---- head
    hb, hd, he, _info = lion.head_ops(hc, HM, s=s, jaw_open=42.0)
    f.apply_ops(hb)
    f.apply_ops(hd)
    for sx in (-1, 1):  # cheek and brow locks framing the face
        for j in range(9):
            a = math.radians(-100 + 23 * j)
            p = L(sx * 1.45 * math.cos(a) * (0.9 if j < 3 else 1.0), 0.1, 0.05 + 1.35 * math.sin(a))
            d = HM @ np.array([sx * 0.95 * math.cos(a), 0.75, 0.9 * math.sin(a) - 0.2])
            f.add(_lock(p, d, HM @ np.array([0, 0.8, -0.35]), 3.3, 0.85), k=0.16)
    for sx in (-1, 1):  # round ears standing out of the mane
        b0, tip = L(sx * 1.05, 0.25, 1.05), L(sx * 1.72, 0.55, 2.0)
        op = HM @ _n(np.array([sx * 0.35, -0.9, 0.2]))
        sd = np.cross(op, tip - b0)
        t = config.fdm_pick(1.0, 1.25)
        f.add(FlatCone(b0, tip, 1.5, 1.15, t, side=sd, rr=0.35), k=0.25)
        f.sub(Ellipsoid(tip - (tip - b0) * 0.15 + op * (t * 0.5 + 0.12), (0.85, 0.85, 0.62), _basis(op, tip - b0)), k=0.15)
    for j in range(5):  # beard
        f.add(_lock(L(-0.7 + 0.35 * j, -0.35 + 0.1 * abs(j - 2), -1.75), HM @ np.array([0.15 * (j - 2), -0.1, -1.0]), (0, 0.9, -0.2), 3.0 - 0.3 * abs(j - 2), 0.75), k=0.2)
    if config.FDM:
        f.d -= 0.06
    TOP = float(P(0, -3.6, 25.2)[2] - H)
    m = f.to_manifold()
    base, _ = textured_base(D, "rocky", seed=seed)
    m = base + rocks.to_manifold() + _relics(H, R_top, seed) + m
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", [(round(q.volume(), 2), [round(b, 1) for b in q.bounding_box()]) for q in parts])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the shoulders above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nemean_lion.py",
#  "items": [
#   {"id": "detail:nemean_lion", "name": "Nemean Lion", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/nemean_lion.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["caves"],
#     "features": ["broken weapons", "den", "impenetrable hide", "mane", "roar"],
#     "gear": ["broken weapons"],
#     "origin": ["greek"],
#     "pose": ["roaring on the rocks"],
#     "race": ["nemean lion"],
#     "role": ["predator"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///

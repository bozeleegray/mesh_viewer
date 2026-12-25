"""Xiezhi, Large, 50 mm base: the righteous one-horned beast of Chinese legend, which can tell right from
wrong, rams the guilty party with its horn and devours corrupt officials. Its image became the badge of the
censors and the name of the judicial hat. Here it stamps an official's strongbox of bribes to pieces and lowers
its horn at whoever ran.

Detail pass: a guardian beast of its own, no longer the Giant Goat (`giant_goat.py`) with ridges for a coat.
- Body: deep-chested and heavy, scaled along the back and flanks, with plated underside, a crest of flame-shaped
  tufts down the spine, and jointed legs on cloven hooves with flame tufts at the elbows and hocks.
- Head: broad and square-muzzled, lowered and turned to its left, with bulging eyes under flaming brows, flared
  nostrils, bared teeth, a beard, and one long horn, stout at the root, ringed and curving forward.
- Mane: rows of tight spiral curls, as on a temple guardian, ending in trailing locks. A tail like a flame.

Base (flagstone): the court floor. The iron-bound strongbox is stove in under the right forehoof and spills
square-holed cash and boat-shaped silver ingots; the official's winged cap and a tied scroll lie where they fell.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Ellipsoid, Field, Func, Noise3, Sphere, frame, rot_matrix, smax
from detailed.boar import hoof_ops
from detailed.canine import FlatCone, _basis, _n
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Xiezhi", "diam": 50.0, "size": "L", "height": 27.0, "color": (104, 96, 90)}
TAGS = {"category": "monster", "race": "xiezhi", "creature_type": "celestial", "role": "judge",
        "weapons": ["horn", "ram"], "gear": [], "armor": "none",
        "features": ["single horn", "curled mane", "scales", "beard", "cloven hooves", "official's cap", "coins"],
        "pose": "stamping, horn lowered"}
TOP = None


def _limb(pts, rs, n=5):
    Q = np.array(spline(pts, n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


def _lock(p, d, bend, ln, r):
    """A flame-shaped lock from p along d, its pointed end carried by `bend`."""
    p, d, bend = np.asarray(p, float), _n(d), np.asarray(bend, float)
    return _limb([p - d * 0.6, p + d * ln * 0.35, p + d * ln * 0.72 + bend * 0.4, p + d * ln + bend], [r, r * 1.1, r * 0.75, config.fdm_pick(0.38, 0.56)], 3)


def _curl(p, n, up, R, sg):
    """A spiral curl of hair lying on the surface at p (normal n)."""
    n = _n(n)
    u = _n(np.cross(up, n))
    v = np.cross(n, u)
    pts, rs = [], []
    for t in np.linspace(0, 1, 15):
        a = sg * (0.6 + 3.5 * math.pi * t)
        r = R * (1 - 0.86 * t)
        pts.append(p + (u * math.cos(a) + v * math.sin(a)) * r + n * (0.1 + 0.55 * t * R * 0.6))
        rs.append(0.46 * R / 1.4 + 0.06)
    return Tube(np.array(pts), np.array(rs), exact=True)


def _coin(c, M, r=1.1):
    """Square-holed cash coin with a raised rim."""
    t = config.fdm_pick(0.34, 0.52)

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        u, v, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        q = np.sqrt(u * u + v * v)
        hole = 0.34 - np.maximum(np.abs(u), np.abs(v))
        rim = 0.1 * ((q > r - 0.3) | (hole > -0.2))
        body = np.maximum(q - r, np.abs(w) - t - rim + 0.08)
        return body if config.FDM else np.maximum(body, hole)
    return Func(fn, c - r - 0.4, c + r + 0.4)


def _ingot(c, a, s=1.0):
    """Boat-shaped silver ingot: [(op, prim, k)]."""
    M = rot_matrix(0, 0, a)
    ops = [("add", Ellipsoid(c, np.array([1.7, 1.0, 0.7]) * s, M), 0.0), ("add", Ellipsoid(c + (0, 0, 0.55 * s), np.array([0.75, 0.62, 0.6]) * s, M), 0.15)]
    for e in (-1, 1):
        ops.append(("add", Ellipsoid(c + M @ np.array([e * 1.4, 0, 0.6]) * s, np.array([0.62, 0.9, 0.5]) * s, M @ rot_matrix(0, -e * 35, 0)), 0.3))
    return ops


def _scales(f, P, U, y0, zlo):
    """Overlapping scales on the trunk behind the mane, plates underneath, fading into the legs."""
    band = np.nonzero(np.abs(f.d) < 0.7)
    X = f.lo + f.h * np.stack(band, 1).astype(np.float64)
    keep = (X[:, 1] > y0 - 1.5) & (X[:, 2] > zlo - 2)
    band = tuple(b[keep] for b in band)
    X = X[keep]
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1, keepdims=True)
    S = np.cross(T, U)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    _, j = cKDTree(P).query(X)
    v = X - P[j]
    sv = s[j] + np.einsum("ij,ij->i", v, T[j])
    phi = np.arctan2(np.einsum("ij,ij->i", v, S[j]), np.einsum("ij,ij->i", v, U[j]))
    u, w = sv / 1.75, phi / (2 * np.pi) * 18
    best, second = np.full(len(X), 9.0), np.full(len(X), 9.0)
    lip = np.zeros(len(X))
    r0 = np.floor(u)
    for dr in (-1, 0, 1, 2):
        row = r0 + dr
        off = 0.5 * (row % 2)
        col = np.round(w - off)
        for dc in (-1, 0, 1):
            du, dv = u - row - 0.5, w - (col + dc + off)
            d = np.abs(du) * 0.95 + np.abs(dv) + 0.25 * dv * dv
            b = d < best
            second = np.where(b, best, np.minimum(second, d))
            lip = np.where(b, du, lip)
            best = np.where(b, d, best)
    gap = np.clip((second - best) / 0.4, 0, 1)
    disp = 0.2 * (0.55 - gap ** 0.6) - 0.2 * lip  # free edges towards the tail
    ph = (sv / 1.7) % 1.0
    plate = 0.24 * (0.5 - ph)
    under = np.clip((np.abs(phi) - 2.2) / 0.2, 0, 1)
    disp = disp * (1 - under) + plate * under
    fade = np.clip((X[:, 1] - y0) / 1.5, 0, 1) * np.clip((X[:, 2] - zlo) / 2.5, 0, 1)
    fade = fade * np.clip((np.linalg.norm(v - T[j] * np.einsum("ij,ij->i", v, T[j])[:, None], axis=1) - 1.2) / 1.0, 0, 1)  # the rows pinch where the axis leaves the rump
    f.d[band] = (f.d[band] + disp * fade).astype(np.float32)


def _head(f, c, M, s):
    """Head: local -Y forward."""
    L = lambda x, y, z: c + s * (M @ np.array([x, y, z], float))  # noqa: E731
    E = lambda x, y, z, r, R=None: Ellipsoid(L(x, y, z), np.asarray(r, float) * s, M if R is None else M @ R)  # noqa: E731
    rf = config.r_feature
    J = rot_matrix(26, 0, 0)
    piv = np.array([0, -0.3, -0.6])
    Lj = lambda x, y, z: L(*(piv + J @ (np.array([x, y, z], float) - piv)))  # noqa: E731
    ops = [("add", E(0, 0.3, 0.1, (1.5, 1.6, 1.35)), 0.5), ("add", E(0, -0.6, 0.45, (1.2, 0.9, 0.75)), 0.8),
           ("add", E(0, -1.5, -0.05, (1.0, 1.2, 0.75)), 0.8), ("add", Box(L(0, -2.3, 0.0), np.array([1.0, 0.65, 0.62]) * s, 0.45 * s, M), 0.7),
           ("sub", Ellipsoid(L(0, -1.9, -0.85), np.array([0.85, 1.5, 0.34]) * s, M @ rot_matrix(12, 0, 0)), 0.2)]
    for sx in (-1, 1):
        ops += [("add", E(sx * 1.05, -0.35, -0.45, (0.7, 1.0, 0.8)), 0.7)]
    ops += [("add", Ellipsoid(Lj(0, -1.4, -1.0), np.array([0.85, 1.3, 0.4]) * s, M @ J), 0.5), ("add", Ellipsoid(Lj(0, -2.35, -0.95), np.array([0.7, 0.5, 0.42]) * s, M @ J), 0.4),
            ("add", _limb([Lj(0, -0.6, -0.6), Lj(0, -1.6, -0.55), Lj(0, -2.5, -0.35)], [0.42 * s, 0.4 * s, 0.26 * s]), 0.15)]  # tongue
    f.apply_ops(ops)
    det = []
    for sx in (-1, 1):
        det += [("add", E(sx * 0.48, -2.72, 0.38, (0.42, 0.4, 0.36)), 0.25), ("sub", E(sx * 0.52, -3.05, 0.34, (0.2, 0.24, 0.16)), 0.1),  # nostrils
                ("add", _limb([L(sx * 0.4, -2.95, -0.32), L(sx * 0.95, -2.5, -0.42), L(sx * 1.05, -1.5, -0.55), L(sx * 0.95, -0.7, -0.85)], [0.2 * s, 0.22 * s, 0.2 * s, 0.16 * s]), 0.12),  # lip
                ("sub", E(sx * 0.9, -1.25, 0.42, (0.6, 0.62, 0.54)), 0.15),
                ("add", E(sx * 0.8, -1.15, 0.42, (0.54, 0.54, 0.52)), 0.05),  # bulging eye
                ("add", Torus(L(sx * 0.84, -1.22, 0.42), M @ np.array([sx * 0.75, -0.62, 0.1]), 0.54 * s, 0.13 * s), 0.08),  # lids
                ("sub", Sphere(L(sx * 1.16, -1.55, 0.44), 0.14 * s), 0.05)]
        for j, (x, y, ln) in enumerate(((0.62, -2.6, 0.62), (0.8, -2.05, 0.26), (0.84, -1.6, 0.24), (0.22, -2.85, 0.2))):  # teeth
            det.append(("add", _limb([L(sx * x, y, -0.35), L(sx * x, y - 0.02, -0.42 - ln)], [0.17 * s, rf(0.09 * s)], 3), 0.05))
        for x, y, ln in ((0.5, -2.4, 0.42), (0.68, -1.85, 0.12)):
            det.append(("add", _limb([Lj(sx * x, y, -0.8), Lj(sx * x, y, -0.55 + ln)], [0.16 * s, rf(0.09 * s)], 3), 0.05))
        for j in range(4):  # flaming brows
            q = L(sx * (0.5 + 0.27 * j), -1.3 + 0.16 * j, 1.0 - 0.04 * j * j)
            det.append(("add", _lock(q, M @ np.array([sx * (0.35 + 0.2 * j), 0.55, 0.65 - 0.12 * j]), M @ np.array([0, 0.5, 0.35]), 2.0 + 0.45 * j, 0.66), 0.22))
        t = config.fdm_pick(0.95, 1.25)  # ears: long, held out sideways
        b0, tip = L(sx * 1.35, 0.35, 0.65), L(sx * 2.75, 0.75, 0.75)
        op = M @ _n(np.array([sx * 0.25, -0.95, 0.25]))
        det.append(("add", FlatCone(b0, tip, 0.95, 0.42, t, side=np.cross(op, tip - b0), rr=0.35), 0.35))
        det.append(("sub", Ellipsoid((b0 * 0.55 + tip * 0.45) + op * (t * 0.5 + 0.12), (0.5, 1.35, 0.42), _basis(op, tip - b0)), 0.12))
    for j in range(7):  # beard
        a = (j - 3) / 3.0
        det.append(("add", _lock(Lj(0.55 * a, -2.2 + 0.7 * abs(a), -1.25), (0.25 * a, -0.12, -1.0), (0.2 * a, 0.9, -0.2), 3.9 - 1.0 * abs(a), 0.62), 0.2))
    # one horn
    h = [L(0, -0.7, 0.95), L(0, -1.25, 1.9), L(0, -1.95, 2.9), L(0, -2.5, 4.1), L(0, -2.65, 5.5)]
    Q = np.array(spline(h, 9))
    rs = np.interp(np.linspace(0, 1, len(Q)), [0, 0.3, 0.7, 1], [1.45, 1.15, 0.8, config.fdm_pick(0.4, 0.58)])
    det.append(("add", Tube(Q, rs, exact=True), 0.5))
    det.append(("add", Ellipsoid(h[0] + (h[1] - h[0]) * 0.1, (2.0, 2.0, 1.2), _basis(h[1] - h[0], (0, 1, 0.1))), 0.6))
    f.apply_ops(det)
    for i in range(6, len(Q) - 6, 2):  # growth rings
        f.add(Torus(Q[i], _n(Q[i + 1] - Q[i - 1]), rs[i] * 0.98, 0.17), k=0.12)
    return L


def _scene(H, R_top, seed):
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    rng = np.random.default_rng(seed)
    g = Field((-R_top, -R_top, H - 0.4), (R_top, 1.0, H + 9.0), config.vox(0.115))
    # ---- strongbox, stove in from above
    c, M = P(-4.4, -13.0, 0.2), rot_matrix(0, 0, 16)
    nz = Noise3(1.1, seed)

    def chest(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        u, v = (M[0, i] * d[0] + M[1, i] * d[1] for i in range(2))
        z = d[2]
        plank = 0.1 * np.clip(1 - np.abs(((z / 1.45) % 1.0) - 0.5) / 0.08, 0, 1) + 0.03 * np.sin(3 * u + 2 * nz(X * 0.5, Y * 0.5, Z * 2))
        strap = 0.17 * np.clip((0.55 - np.abs(np.abs(u) - 2.6)) / 0.08, 0, 1) + 0.17 * np.clip((0.4 - np.abs(z - 3.95)) / 0.08, 0, 1)
        box = smax(np.maximum(np.abs(u) - 4.3, np.abs(v) - 3.0), z - 4.4, 0.15) + plank - np.clip(strap, 0, 0.17)
        dent = np.sqrt((u - 0.3) ** 2 + (v - 0.2) ** 2 + ((z - 4.7) * 1.15) ** 2) - 2.4 + 0.5 * nz(X, Y, Z)
        burst = np.maximum(np.sqrt((u - 1.0) ** 2 + (z - 1.7) ** 2) - 1.55 + 0.45 * nz(X + 9, Y, Z), v + 0.9)
        return smax(smax(box, -dent, 0.12), -burst, 0.12) * 0.75
    g.add(Func(chest, c - (5.6, 5.0, 0.6), c + (5.6, 5.0, 5.0)))
    for u in (-2.6, 2.6):  # rivets
        for z in (0.8, 2.2, 3.4):
            g.add(Sphere(c + M @ np.array([u, -3.15, z]), 0.26), k=0.05)
    for j in range(6):  # splinters round the hole
        a = 2 * math.pi * j / 6 + 0.5
        q = c + M @ np.array([0.3 + 2.2 * math.cos(a), 0.2 + 1.9 * math.sin(a), 3.9])
        d = M @ np.array([0.35 * math.cos(a), 0.35 * math.sin(a), 1.0])
        g.add(_limb([q, q + d * rng.uniform(1.0, 1.9)], [0.62, config.fdm_pick(0.36, 0.55)], 2), k=0.08)
    # ---- money pouring out of the front
    out = M @ np.array([0.15, -1.0, 0])
    side = M @ np.array([1.0, 0.0, 0])
    o = c + M @ np.array([1.0, -3.0, 0])
    g.add(Ellipsoid(o + out * 0.8 + (0, 0, 0.1), (2.6, 2.4, 1.3), M), k=0.3)
    for j in range(24):
        r, b = abs(rng.normal(0, 2.3)) + 0.2, rng.normal(0, 2.0)
        q = o + out * r + side * b
        z = 0.42 + max(0.0, 1.25 * (1 - ((r - 0.8) / 2.4) ** 2 - (b / 2.6) ** 2))
        if math.hypot(q[0], q[1]) > R_top - 1.8:
            continue
        lean = 16 if z > 0.6 else 6
        g.add(_coin(np.array([q[0], q[1], H + z]), rot_matrix(rng.uniform(-lean, lean), rng.uniform(-lean, lean), rng.uniform(0, 90))), k=0.02)
    for x, y, a, z, s in ((-0.6, -19.6, 25, 0.6, 1.0), (4.0, -17.6, -40, 0.6, 1.0), (-7.2, -19.0, 70, 0.6, 0.95), (-3.0, -17.4, -10, 1.75, 0.9), (1.8, -21.2, 5, 0.55, 0.9)):
        g.apply_ops(_ingot(P(x, y, z), a, s))
    # ---- the official's cap, on its side: crown, raised back, long flat wings
    hc, HM = P(11.2, -14.6, 1.75), rot_matrix(-16, 14, 32)
    K = lambda x, y, z: hc + HM @ np.array([x, y, z], float)  # noqa: E731
    g.add(Ellipsoid(K(0, 0, 0), (2.2, 2.0, 1.6), HM))
    g.add(Box(K(0, 1.15, 1.2), np.array([1.6, 0.95, 1.5]), 0.6, HM), k=0.35)
    g.add(Torus(K(0, 0, -0.85), HM @ np.array([0, 0, 1.0]), 2.15, 0.42), k=0.1)
    g.sub(Ellipsoid(K(0, 0, -1.4), (1.5, 1.3, 0.9), HM), k=0.15)
    wt = config.fdm_pick(0.36, 0.55)
    for sx in (-1, 1):
        g.add(Box(K(sx * 4.0, 1.7, 0.75), np.array([2.4, 0.72, wt]), 0.3, HM @ rot_matrix(0, sx * 4, -sx * 5)), k=0.12)
        g.add(Ellipsoid(K(sx * 6.2, 1.9, 0.62), (0.95, 0.95, wt * 1.05), HM), k=0.2)
    g.add(Ellipsoid(K(0, -2.0, 0.2), (0.6, 0.35, 0.6), HM), k=0.06)  # jade plaque
    # ---- tied scroll
    a, b = P(15.4, -7.8, 0.95), P(19.8, -4.0, 0.95)
    d = _n(b - a)
    g.add(Tube([a, b], [0.95, 0.95]), k=0.03)
    for t in (0.0, 1.0):
        g.add(Tube([a + (b - a) * t - d * 0.7, a + (b - a) * t + d * 0.7], [0.55, 0.55]), k=0.04)
        g.sub(Torus(a + (b - a) * t + d * (0.95 if t else -0.95), d, 0.6, 0.1), k=0.02)
    g.add(Torus((a + b) / 2, d, 0.95, 0.24), k=0.05)
    if config.FDM:
        g.d -= 0.06
    X, Y, Z = g.grid()
    g.d = np.maximum(g.d, np.maximum((H - 0.3) - np.broadcast_to(Z, g.d.shape), np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3))).astype(np.float32)
    return g.to_manifold()


def build(seed=1719):
    global TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    g0 = 0.35  # sole height above the plate
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    rng = np.random.default_rng(seed)
    f = Field((-10.0, -24.4, H - 0.2), (12.5, 21.5, H + 34.0), config.vox(config.fdm_pick(0.145, 0.155)))
    # ---- trunk
    back = [P(0, 11.4, 15.6), P(0, 7.6, 16.8), P(0, 2.4, 17.2), P(0, -2.6, 18.6), P(0.3, -7.2, 20.6), P(0.9, -10.6, 20.6)]
    ops = [("add", _limb(back, [3.3, 3.5, 3.6, 4.0, 3.7, 3.0], 3), 0.0),
           ("add", Ellipsoid(P(0, -2.4, 16.2), (3.9, 5.6, 4.7), rot_matrix(-10, 0, 0)), 1.6), ("add", Ellipsoid(P(0.1, -7.0, 17.0), (3.4, 2.7, 4.0)), 1.4),
           ("add", Ellipsoid(P(0, 10.2, 15.4), (3.7, 3.7, 3.7)), 1.4)]
    hooves = []
    fr = [P(-3.0, -5.6, 17.6), P(-3.7, -4.6, 12.6), P(-3.9, -10.4, 10.8), P(-4.0, -12.4, 6.4)]
    fl = [P(3.0, -5.8, 18.0), P(3.9, -5.6, 12.8), P(4.9, -11.4, 12.4), P(4.9, -11.2, 8.0)]
    for J, sx in ((fr, -1), (fl, 1)):
        sh, el, kn, ft = J
        v = _n(kn - el)
        up = _n(np.cross(v, (1.0, 0, 0)))
        up = up if up[2] > 0 else -up
        ops += [("add", Ellipsoid(P(sx * 2.8, -4.0, 18.2), (1.5, 2.8, 3.9), rot_matrix(-22, sx * 6, 0)), 1.0),
                ("add", Ellipsoid((sh + el) / 2 + (0, -0.4, 0.3), (1.8, 2.3, 3.4)), 0.8), ("add", _limb([sh, el], [2.3, 1.6], 2), 0.8),
                ("add", Sphere(el + (0, 0.8, 0), 1.0), 0.6), ("add", _limb([el, el + (kn - el) * 0.4, kn], [1.65, 1.6, 1.15], 3), 0.6),
                ("add", Ellipsoid(el + v * 2.4 + up * 0.25, (1.5, 1.5, 2.6), _basis(v, up)), 0.5),
                ("add", Sphere(kn, 1.32), 0.4), ("add", _limb([kn, (kn + ft) / 2, ft], [1.1, 0.92, 1.1], 3), 0.4), ("add", Sphere(ft, 1.18), 0.3)]
    hooves.append((np.array([-4.2, -13.4, H + 3.6]), _n(np.array([0, -1.0, -0.18])), _n(np.array([0, -0.18, 1.0])), fr[3]))
    hooves.append((fl[3] + (0, 1.5, -2.3), _n(np.array([0, -0.45, -0.9])), _n(np.array([0, -0.9, 0.45])), fl[3]))
    for sx, y in ((-1, 7.6), (1, 12.4)):
        hp, st, hk, ft = P(sx * 2.6, 9.4, 15.6), P(sx * 3.7, y - 3.6, 10.0), P(sx * 3.5, y + 2.6, 6.8), P(sx * 3.5, y + 0.9, g0 + 2.4)
        ops += [("add", Ellipsoid((hp + st) / 2 + (sx * 0.2, 0.8, 0.6), (2.2, 3.7, 4.2), rot_matrix(26, 0, 0)), 1.0), ("add", _limb([hp, st], [2.8, 1.9], 2), 0.8),
                ("add", Sphere(st + (0, -0.3, 0), 1.4), 0.6), ("add", _limb([st, st + (hk - st) * 0.35, hk], [1.8, 1.65, 1.0], 3), 0.6),
                ("add", _limb([st + (hk - st) * 0.35 + (0, 1.0, 0.7), hk + (0, 0.8, 0.5)], [0.8, 0.62], 2), 0.5), ("add", Sphere(hk + (0, 0.6, 0.1), 1.05), 0.4),
                ("add", _limb([hk, (hk + ft) / 2, ft], [1.1, 0.95, 1.12], 3), 0.4), ("add", Sphere(ft, 1.2), 0.3)]
        hooves.append((P(sx * 3.5, y - 0.1, g0), np.array([0, -1.0, 0]), np.array([0, 0, 1.0]), ft))
    det = []
    for c, d, u, ft in hooves:
        b, dd = hoof_ops(c, d, u, s=2.35)
        ops += [("add", _limb([ft, c + u * 2.0 - d * 0.4], [1.15, 1.2], 2), 0.4)] + b
        det += dd
    f.apply_ops(ops)
    # ---- scales on the trunk
    Q = np.array(spline(back[::-1] + [P(0, 16.5, 14.2)], 14))  # carried on past the rump, so the rows do not meet in a point on it
    T = np.gradient(Q, axis=0)
    U = np.tile((0, 0, 1.0), (len(Q), 1)) - T * (T[:, 2] / np.einsum("ij,ij->i", T, T))[:, None]
    U /= np.linalg.norm(U, axis=1, keepdims=True)
    _scales(f, Q, U, -3.5, 12.0)
    f.apply_ops(det)
    # ---- flame tufts at the joints
    for q, sx in ((fr[1] + (0, 1.3, 0), -1), (fl[1] + (0, 1.3, 0), 1), (P(-3.5, 11.2, 7.4), -1), (P(3.5, 16.0, 7.4), 1)):
        for j in range(4):
            f.add(_lock(q + (sx * 0.35 * (j % 2), 0, 1.1 - 0.75 * j), (sx * 0.25, 1.0, 0.45 - 0.35 * j), (0, 0.2, 0.9), 2.7 - 0.25 * j, 0.68), k=0.22)
    # ---- tail
    rt = P(0, 13.6, 17.0)
    f.add(_limb([rt - (0, 1.5, 0.4), rt, rt + (0, 1.8, 1.6), rt + (0.4, 1.9, 4.0)], [1.7, 1.4, 1.3, 1.4]), k=0.7)
    for j in range(12):
        a = 2.4 * j
        b = rt + np.array([0.3 + 0.7 * math.cos(a), 1.7 + 0.6 * math.sin(a), 2.0 + 0.32 * j])
        d = np.array([0.55 * math.cos(a), 0.35 + 0.45 * math.sin(a), 1.0])
        f.add(_lock(b, d, np.array([0.5 * math.cos(a), -1.5, 0.9]), 4.8 + 0.12 * j, 0.95), k=0.2)
    # ---- head and mane
    s = 2.1
    hc = P(1.7, -12.6, 20.8)
    M = rot_matrix(27, 0, 24)
    f.add(Ellipsoid((hc + P(0.6, -8.6, 20.6)) / 2 + (0, 0.6, 0), (3.5, 3.6, 3.7)), k=1.4)
    ax0, ax1 = hc + s * (M @ np.array([0, 0.9, 0.0])), P(0.1, -4.6, 19.2)
    curls, trail = [], []
    for i, q in enumerate(np.linspace(0, 1, 5)):
        o = ax0 + (ax1 - ax0) * q
        ax = _n(ax1 - ax0 + (0, 0, -1.2 * q))
        uu, vv, _w = frame(ax)
        n = 11 + (i > 1) + 2 * (i > 2)
        for j in range(n):
            a = 2 * math.pi * (j + 0.5 * (i % 2)) / n
            d = uu * math.cos(a) + vv * math.sin(a)
            p = f.surface_point(o, d, t_max=8.0)
            if p is None:
                continue
            if i < 4:
                curls.append(_curl(p, d - ax * 0.15, ax, 1.42 * rng.uniform(0.92, 1.08), 1 if d[0] > 0 else -1))
            else:
                trail.append(_lock(p - d * 0.2, ax + d * 0.35 + np.array([0, 0, -0.35]), d * 0.3 + np.array([0, 0.3, 0.5]), 3.9 * rng.uniform(0.85, 1.15), 0.95))
    for p in trail + curls[::-1]:
        f.add(p, k=0.12)
    L = _head(f, hc, M, s)
    for x in (-0.8, -0.4, 0.0, 0.4, 0.8):  # forelock, swept back over the crown
        f.add(_lock(L(x, -0.1 + 0.25 * abs(x), 1.2 - 0.25 * abs(x)), M @ np.array([0.35 * x, 1.0, 0.45]), (0, 0.5, -0.5), 4.2 - abs(x), 0.95), k=0.18)
    # ---- crest of flame tufts down the back
    for i in range(36, len(Q) - 15, 4):
        tp = f.surface_point(Q[i], U[i], t_max=6.0)
        if tp is not None:
            t = _n(T[i])
            for sx in (-1, 1):
                f.add(_lock(tp + (sx * 0.4, 0, -0.35), U[i] * 0.55 + t + np.array([sx * 0.3, 0, 0]), U[i] * 0.7, 2.3, 0.62), k=0.16)
            f.add(_lock(tp - U[i] * 0.3, U[i] * 0.9 + t * 0.8, U[i] * 0.5 + t * 0.5, 2.9, 0.72), k=0.16)
    if config.FDM:
        f.d -= 0.06
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.1) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    tp = f.surface_point(P(0, -2.6, 18.6), (0, 0, 1), t_max=8.0)
    TOP = float(tp[2] - H) if tp is not None else 23.0
    base, _ = textured_base(D, "flagstone", seed=seed)
    m = base + _scene(H, R_top, seed) + f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", [(round(q.volume(), 2), [round(b, 1) for b in q.bounding_box()]) for q in parts])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the back above the base top (the horn excluded)."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/xiezhi.py",
#  "items": [
#   {"id": "detail:xiezhi", "name": "Xiezhi", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 27.0, "preview": "dnd-minis/previews/detail/xiezhi.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["mountain"],
#     "features": ["beard", "cloven hooves", "coins", "curled mane", "official's cap", "scales", "single horn"],
#     "origin": ["chinese"],
#     "pose": ["stamping, horn lowered"],
#     "race": ["xiezhi"],
#     "role": ["judge"],
#     "weapons": ["horn", "ram"]}}
#  ]}
# ///

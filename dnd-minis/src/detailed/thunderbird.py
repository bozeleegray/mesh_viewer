"""Thunderbird, Large, 50 mm base: the colossal storm-eagle of North American and Pacific Northwest
legend, whose wingbeats are thunder and whose eyes flash lightning. It comes down on a mountain crag with
its wings thrown up, screaming, one foot on the summit and the other driving a bolt of lightning into the ground.

Detail pass: rebuilt at full size (it was a small ringed barrel of a body, scaled up from the 25 mm frame).
- Head: large and turned toward the bolt: a deep hooked beak, wide open with the tongue raised, heavy brows, a
  crest of swept-back feathers.
- Wings: arm, forearm and hand under real plumage: ten slotted primaries, secondaries and tertials, each with a
  shaft and barbs, under three rows of coverts on both faces.
- Body: a deep breast shingled with feathers that follow its form, long hackles on the neck, feathered thighs,
  a fanned tail.
- Feet: scutes on the shank, jointed toes with pads, long hooked talons.
- Lightning: a faceted, jagged bolt held in the right foot (it was two coil springs), and forks that crawl from the
  talons down the rock and over the ground.

Base (rocky): a crag of split, angular shards with ledges, the ground burst open where the bolt strikes, and a pine
snag riven by an earlier one.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import gaussian_filter

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.undead import Tube, spline

META = {"name": "Thunderbird", "diam": 50.0, "size": "L", "height": 34.0, "color": (112, 98, 84)}
TAGS = {"category": "monster", "race": "thunderbird", "creature_type": "elemental", "role": "storm",
        "weapons": ["talons", "beak", "lightning"], "gear": [], "armor": "none",
        "features": ["giant eagle", "feathered wings", "lightning", "crag"],
        "pose": "landing on a crag, wings raised, a lightning bolt in one foot"}
HEAD_TOP = None


def _limb(pts, rs, n=6):
    Q = np.array(spline(pts, n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


def _feather(p, d, nrm, L, w, t, lift=0.0, sweep=0.0, barbs=0.0, point=4.0):
    """A feather from p along d, its face toward nrm. lift: how far the tip curls toward nrm; sweep: how far it
    curves sideways; barbs: depth of the slanting grooves; point: higher is blunter."""
    p, d = np.asarray(p, float), _n(np.asarray(d, float))
    nrm = _n(np.asarray(nrm, float) - d * float(np.dot(nrm, d)))
    x = np.cross(d, nrm)

    def fn(X, Y, Z):
        dx, dy, dz = X - p[0], Y - p[1], Z - p[2]
        u, v, h = (dx * e[0] + dy * e[1] + dz * e[2] for e in (x, d, nrm))
        q = np.clip(v / L, 0.0, 1.0)
        u, h = u - sweep * q * q, h - lift * q * q
        half = w * np.sqrt(np.clip(1.0 - q ** point, 0, 1)) * (0.6 + 0.4 * np.minimum(1.0, q * 3))
        au = np.abs(u)
        face = np.abs(h) - t * (1 - 0.25 * np.clip(au / w, 0, 1) ** 2) - 0.13 * np.clip(1 - au / 0.24, 0, 1)
        if barbs:  # half as deep for FDM, where they would thin the blade
            s = (v - 1.1 * au) / 0.85
            face = face + config.fdm_pick(barbs, barbs * 0.5) * (1 - np.abs(2 * (s - np.floor(s)) - 1)) * np.clip((au - 0.2) / 0.2, 0, 1)
        return smax(smax(au - half, np.maximum(-v, v - L), 0.1), face, 0.16) * 0.8
    m = w + abs(sweep) + abs(lift) + t + 0.2
    e = p + d * L
    return Func(fn, np.minimum(p, e) - m, np.maximum(p, e) + m)


def _bolt(pts, ws, flat, thick=0.62, flare=(1.0, 1.0)):
    """Lightning: straight, tapering segments of diamond section that overlap in sharp elbows. flare: width factors at
    the start and end of every segment; (>1, <1) gives the stepped outline of a drawn thunderbolt."""
    pts = [np.asarray(q, float) for q in pts]
    segs = []
    for a, b, wa, wb in zip(pts[:-1], pts[1:], ws[:-1], ws[1:]):
        wa, wb = wa * flare[0], wb * flare[1]
        d = _n(b - a)
        nrm = _n(np.asarray(flat, float) - d * float(np.dot(flat, d)))
        segs.append((a - d * wa * 0.45, d, np.cross(d, nrm), nrm, float(np.linalg.norm(b - a)) + (wa + wb) * 0.45, wa, wb))

    def fn(X, Y, Z):
        out = None
        for a, d, s, n, L, wa, wb in segs:
            dx, dy, dz = X - a[0], Y - a[1], Z - a[2]
            v, u, h = (dx * e[0] + dy * e[1] + dz * e[2] for e in (d, s, n))
            w = wa + (wb - wa) * np.clip(v / L, 0, 1)
            th = np.maximum(w * thick, config.min_feature() * 0.5)
            k = np.maximum(np.abs(u) / w + np.abs(h) / (th * 1.5) - 1.0, np.abs(h) / th - 1.0) * th * 0.8
            q = np.maximum(k, np.maximum(-v, v - L))
            out = q if out is None else np.minimum(out, q)
        return out
    P = np.array(pts)
    m = max(ws) * max(flare) * 1.6 + 0.2
    return Func(fn, P.min(0) - m, P.max(0) + m)


def _shard(c, H, r, h, lean, seed, sides=6, slope=0.25):
    """An angular block of rock: a tapering prism of uneven faces with a sloping top, ledged along its bedding."""
    rng = np.random.default_rng(seed)
    planes = []
    for i in range(sides):
        a = 2 * math.pi * (i + rng.uniform(-0.28, 0.28)) / sides
        planes.append((_n(np.array([math.cos(a), math.sin(a), rng.uniform(0.14, 0.42)])), r * rng.uniform(0.82, 1.08)))
    a = rng.uniform(0, 2 * math.pi)
    top = _n(np.array([slope * math.cos(a), slope * math.sin(a), 1.0]))
    R = rot_matrix(lean[0], lean[1], 0)
    o = np.array([c[0], c[1], H])
    n1, n2 = Noise3(2.6, seed), Noise3(0.8, seed + 1)
    bed = _n(np.array([rng.uniform(-0.2, 0.2), rng.uniform(-0.2, 0.2), 1.0]))
    step = rng.uniform(2.0, 2.7)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        dx, dy, dz = X - o[0], Y - o[1], Z - o[2]
        x, y, z = (R[0, i] * dx + R[1, i] * dy + R[2, i] * dz for i in range(3))
        q = n1(X, Y, Z)
        s = (x * bed[0] + y * bed[1] + z * bed[2] + 0.5 * q) / step
        s = s - np.floor(s)
        ledge = 0.42 * s + 0.35 * np.clip(1 - s / 0.12, 0, 1)
        d = None
        for n, off in planes:
            v = x * n[0] + y * n[1] + z * n[2] - off - h * 0.5 * n[2]
            d = v if d is None else np.maximum(d, v)
        d = np.maximum(d + ledge - 0.25, x * top[0] + y * top[1] + (z - h) * top[2])
        return (d + 0.22 * q + 0.09 * n2(X, Y, Z)) * 0.85
    e = r * 1.9 + 1.0 + h * 0.35
    return Func(fn, (c[0] - e, c[1] - e, H - 1.0), (c[0] + e, c[1] + e, H + h + r * slope + 1.5))


def _grad(f, p, e=0.35):
    I = np.eye(3) * e
    return _n(np.array([float((f.sample([p + I[i]]) - f.sample([p - I[i]]))[0]) for i in range(3)]))


def _drape(f, xy, H, sink=0.0):
    """Points on the terrain under the polyline xy."""
    out = []
    for x, y in xy:
        tp = f.surface_point((x, y, H - 0.3), (0, 0, 1), t_max=16)
        out.append(np.array([x, y, max(tp[2] if tp is not None else H, H + 0.42) - sink]))
    return out


def _crag(f, H, seed):
    """Shards, riven snag and burst ground. Returns nothing; everything is added to f."""
    rng = np.random.default_rng(seed)
    for i, (x, y, r, h, lx, ly) in enumerate((
            (3.6, 2.4, 5.2, 10.6, 0, 0), (-1.6, 5.4, 4.3, 8.2, -7, -6), (8.4, 5.6, 4.2, 6.4, -6, 10), (8.6, -1.4, 3.5, 5.0, 8, 9),
            (2.2, -3.6, 3.6, 6.6, 10, -3), (4.6, 10.4, 3.9, 5.2, -12, 2), (-5.6, 1.6, 3.2, 4.4, 3, -12), (-3.0, 11.0, 3.0, 3.0, -8, -5),
            (12.6, 1.8, 2.5, 2.7, 0, 10), (6.6, -7.0, 2.4, 2.3, 9, 5))):
        f.add(_shard((x, y), H, r, h, (lx, ly), seed + 7 * i, sides=5 + i % 3, slope=0.06 if i == 0 else 0.3), k=0.08)
    for _ in range(26):  # scree
        a, rr = rng.uniform(0, 2 * math.pi), rng.uniform(12.5, 21.5)
        x, y = 1.5 + rr * math.cos(a), 1.5 + rr * math.sin(a)
        s = rng.uniform(0.55, 1.35)
        if math.hypot(x, y) < 22.0 and math.hypot(x + 14, y - 6) > 4.5:
            f.add(_shard((x, y), H - 0.1, s, s * rng.uniform(0.8, 1.3), rng.uniform(-14, 14, 2), int(rng.integers(1e6)), sides=5), k=0.05)


def _snag(f, H, seed):
    """A dead pine split down the middle by lightning."""
    rng = np.random.default_rng(seed)
    o = np.array([-14.4, 6.6, H])
    grain = Noise3(0.55, seed)
    fp = config.fdm_pick
    parts = [("a", [o + (0, 0, -0.3), o + (0.3, 0, 3.4), o + (-0.9, 0.5, 8.0), o + (-2.2, 1.0, 12.6)], [2.1, 1.65, 1.15, 0.45]),
             ("b", [o + (0.4, 0, -0.3), o + (0.6, -0.2, 3.4), o + (1.8, -0.9, 6.6), o + (3.0, -1.7, 9.4)], [1.9, 1.5, 1.0, 0.42])]
    for _, pts, rs in parts:
        T = _limb(pts, rs)
        lo, hi = T.bbox()

        def bark(X, Y, Z, T=T):
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            return (T(X, Y, Z) + 0.2 * np.abs(grain(X, Y, Z * 0.22)) - 0.05) * 0.85
        f.add(Func(bark, lo - 0.2, hi + 0.2), k=0.15)
        e, d = pts[-1], _n(pts[-1] - pts[-2])
        for j in range(4):  # splinters at the break
            q = e - d * (1.2 + 0.9 * j) + rng.uniform(-0.25, 0.25, 3)
            f.add(_limb([q, q + d * 1.5 + rng.uniform(-0.35, 0.35, 3), q + d * 2.9 + rng.uniform(-0.6, 0.6, 3)], [0.6, 0.48, fp(0.32, 0.5)], 3), k=0.12)
    for z, a, L in ((3.2, 170, 3.6), (5.4, 250, 3.0), (6.9, 130, 2.6), (4.2, 20, 2.4), (8.6, 200, 1.9)):  # broken boughs
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        q = o + (0.3 - 0.13 * max(z - 3.4, 0) * 1.3 if a != 20 else 0.9, 0.05 * z, z)
        f.add(_limb([q, q + d * L * 0.5 + (0, 0, -0.15), q + d * L + (0, 0, 0.45)], [0.62, 0.5, fp(0.34, 0.5)], 4), k=0.25)
    for a in (20, 95, 165, 235, 300):  # roots
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        n = np.array([-d[1], d[0], 0])
        f.add(_limb([o + (0, 0, 1.3), o + d * 1.9 + (0, 0, 0.6), o + d * 3.2 + n * 0.5 + (0, 0, 0.25), o + d * 4.5 - n * 0.2 + (0, 0, -0.1)], [1.0, 0.72, 0.52, 0.36], 5), k=0.3)


# wing stations: shoulder, elbow, wrist, end of the hand (left side), with the direction and length of the flight feathers
W_S = np.array([0.0, 0.30, 0.64, 1.0])
W_P = np.array([(3.0, 1.2, 25.2), (7.6, 3.6, 28.6), (12.4, 0.8, 35.0), (15.4, 1.6, 41.0)])
D_S = np.array([0.0, 0.16, 0.30, 0.48, 0.64, 0.80, 0.92, 1.0])
D_V = np.array([(0.12, 0, -1.0), (0.22, 0, -0.97), (0.4, 0, -0.9), (0.68, 0, -0.68), (0.9, 0, -0.30), (0.90, 0, 0.40), (0.66, 0, 0.75), (0.42, 0, 0.92)])
D_L = np.array([6.0, 7.2, 8.6, 9.6, 10.6, 11.6, 12.2, 11.6])


def _wing(f, sx, H, rng):
    M = np.array([sx, 1.0, 1.0])
    fine = np.linspace(0, 1, 60)
    line = np.array(spline(list(W_P), 12))
    ls = np.interp(np.linspace(0, 1, len(line)), [0, 1 / 3, 2 / 3, 1], W_S)
    at = lambda T, s, S: np.array([np.interp(s, S, T[:, i]) for i in range(3)])  # noqa: E731

    def frame_at(s):
        p = at(line, s, ls)
        N = _n((1 - s) * np.array([-0.05, -0.95, -0.28]) + s * np.array([-0.5, -0.86, 0.1]))  # ventral face, cupped forward
        d = at(D_V, s, D_S)
        d = _n(d - N * float(d @ N))
        return (p + (0, 0, H)) * M, d * M, N * M, float(np.interp(s, D_S, D_L))
    t = config.fdm_pick(0.42, 0.7)
    ops = []
    # bones and muscle along the leading edge
    P = [frame_at(s)[0] for s in fine]
    ops.append(("add", Tube(P, np.interp(fine, [0, 0.12, 0.3, 0.42, 0.64, 0.8, 1.0], [2.1, 1.75, 1.25, 1.4, 1.15, 0.9, 0.55]), exact=True), 0.6))
    # flight feathers: tertials and secondaries, then slotted primaries
    ss = list(np.linspace(0.06, 0.62, 15)) + list(np.linspace(0.66, 1.0, 10))
    for i, s in enumerate(ss):
        p, d, N, L = frame_at(s)
        prim = i >= 15
        L *= 1 + rng.uniform(-0.03, 0.03)
        side = np.cross(d, N) * sx
        w = 1.02 if prim else 1.12
        ops.append(("add", _feather(p, d, N + side * 0.16, L, w, t, lift=0.9 if prim else 0.5, sweep=(-0.5 if prim else 0.25) * sx,
                                    barbs=0.13, point=3.2 if prim else 6.0), 0.03))
    # coverts, three rows on each face
    for face in (1, -1):
        for frac, off, n, w in ((0.52, 0.42, 22, 0.98), (0.35, 0.72, 24, 0.86), (0.2, 0.98, 26, 0.76)):
            for j in range(n):
                s = 0.03 + 0.95 * (j + 0.5 * (n == 24)) / n
                p, d, N, L = frame_at(s)
                k = float(np.interp(s, [0, 0.8, 1.0], [1.0, 1.0, 0.72]))
                q = p + N * face * off * k - d * 0.15
                side = np.cross(d, N) * sx
                ops.append(("add", _feather(q, d - N * face * 0.05, N * face + side * 0.14 * face, L * frac * k * rng.uniform(0.94, 1.06), w * (0.8 + 0.2 * k),
                                            config.fdm_pick(0.36, 0.45), lift=0.12, barbs=0.09, point=5.0), 0.04))
        for j in range(26):  # marginal coverts rolling over the leading edge
            s = 0.05 + 0.93 * j / 26
            p, d, N, L = frame_at(s)
            r = float(np.interp(s, [0, 0.12, 0.3, 0.42, 0.64, 0.8, 1.0], [2.1, 1.75, 1.25, 1.4, 1.15, 0.9, 0.55]))
            for u, l_ in ((0.62, 1.5), (-0.25, 1.7)):
                o = _n(N * face * math.sqrt(1 - u * u) - d * u)
                ops.append(("add", _feather(p + o * (r - 0.16), d + o * 0.05, o, l_, 0.66, 0.3, lift=0.05), 0.05))
    f.apply_ops(ops)


def _foot(f, c, fwd, up, s, toes, grip):
    """Eagle's foot at c. toes: [(angle, length)]; grip: how far the toes curl down (mm)."""
    rf = config.r_feature
    fwd, up = _n(fwd), _n(up)
    lat = np.cross(fwd, up)
    ops = [("add", Sphere(c, 1.0 * s), 0.3)]
    for a, L in toes:
        d = _n(fwd * math.cos(math.radians(a)) + lat * math.sin(math.radians(a)))
        q = [c, c + d * L * 0.36 + up * 0.35 * s, c + d * L * 0.74 - up * grip * 0.3, c + d * L - up * grip * 0.75]
        ops.append(("add", _limb(q, [0.85 * s, 0.72 * s, 0.66 * s, 0.6 * s], 5), 0.2))
        for t in (0.38, 0.72):  # knuckles and pads
            m = q[1] if t < 0.5 else q[2]
            ops.append(("add", Ellipsoid(m + up * 0.12 * s, np.array([0.78, 0.78, 0.74]) * s), 0.18))
        if not config.FDM:
            for t in np.linspace(0.18, 0.9, 7):  # scutes over the toe
                m = c + d * L * t + up * (0.35 * s if t < 0.5 else -grip * (t - 0.45) * 1.2)
                ops.append(("sub", _limb([m + lat_ + up * 0.45 * s for lat_ in (-np.cross(d, up) * 0.7 * s, up * 0.42 * s, np.cross(d, up) * 0.7 * s)], [0.09] * 3, 3), 0.05))
        e = q[-1]
        ops.append(("add", _limb([e + up * 0.1, e + d * 0.95 * s + up * 0.15 * s, e + d * 1.6 * s - up * 0.75 * s, e + d * 1.5 * s - up * 1.75 * s],
                                 [0.6 * s, 0.52 * s, rf(0.38 * s), config.fdm_pick(0.31, 0.55)], 5), 0.08))  # talon
    return ops


def build(seed=1907):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rf, fp = config.r_feature, config.fdm_pick
    rng = np.random.default_rng(seed)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-24.6, -24.2, H - 0.6), (24.6, 24.2, H + 54.0), config.vox(0.155))
    # ---- terrain
    _crag(f, H, seed)
    _snag(f, H, seed + 5)
    # ---- lightning crawling from the summit over the rock and the ground
    crawl = [([(4.6, -1.4), (5.6, -3.0), (4.4, -4.2), (6.6, -6.2), (5.6, -8.0), (8.4, -10.8), (7.4, -12.6), (10.2, -16.0)], 0.95),
             ([(6.6, -6.2), (9.0, -6.6), (9.6, -8.4), (13.0, -9.0), (14.0, -11.0)], 0.7),
             ([(6.8, 2.0), (8.8, 1.0), (9.6, 2.8), (12.4, 1.6), (13.6, 4.0), (16.8, 3.0), (18.4, 5.2), (20.6, 5.0)], 0.9),
             ([(12.4, 1.6), (14.2, -1.0), (16.4, -1.2), (18.0, -4.0)], 0.66)]
    strike = np.array([-8.6, -13.6])
    for a, L in ((200, 7.0), (262, 6.4), (320, 7.6), (25, 5.6), (120, 7.5)):
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a))])
        n = np.array([-d[1], d[0]])
        crawl.append(([strike + d * L * t + n * o for t, o in ((0, 0), (0.28, 0.75), (0.4, -0.55), (0.7, 0.5), (0.8, -0.45), (1.0, 0.1))], 0.82))
    bolts = []
    for xy, w in crawl:
        dense = []
        for a, b in zip(xy[:-1], xy[1:]):
            a, b = np.asarray(a, float), np.asarray(b, float)
            m = max(1, int(np.linalg.norm(b - a) / 0.9))
            dense += [a + (b - a) * i / m for i in range(m)]
        dense.append(np.asarray(xy[-1], float))
        dense = [q for q in dense if np.hypot(*q) < 22.8]
        pts = _drape(f, dense, H, sink=-0.12)
        bolts.append(_bolt(pts, np.linspace(w, max(0.42, fp(0.42, 0.55)), len(pts)), (0, 0, 1.0), thick=0.75))
    for i in range(9):  # slabs thrown up round the strike
        a = 2 * math.pi * (i + rng.uniform(-0.2, 0.2)) / 9
        q = strike + np.array([math.cos(a), math.sin(a)]) * rng.uniform(1.9, 2.6)
        f.add(_shard(q, H - 0.2, rng.uniform(0.8, 1.2), rng.uniform(1.0, 2.2), (-24 * math.sin(a), 24 * math.cos(a)), seed + 200 + i, sides=5), k=0.05)
    for b in bolts:
        f.add(b, k=0.02)
    # ---- body
    tail, chest = P(0.2, 6.6, 15.6), P(-0.2, -1.2, 24.4)
    ax = _n(chest - tail)
    BM = np.stack([np.array([1.0, 0, 0]), np.cross(ax, (1.0, 0, 0)), ax], 1)
    bc = (tail + chest) / 2
    hc = P(-1.3, -5.6, 32.2)
    neck = [P(-0.1, 0.0, 25.4), P(-0.3, -1.6, 28.6), P(-0.8, -3.2, 31.0), hc + (0.2, 1.0, 0)]
    b = Field((-17.5, -11.0, H + 9.0), (17.5, 12.0, H + 43.0), config.vox(0.3))
    ops = [("add", Ellipsoid(bc, (4.0, 4.0, 6.9), BM), 0.0), ("add", Ellipsoid(chest + (0, -0.5, -0.6), (4.1, 3.7, 4.3), BM), 1.6),
           ("add", Ellipsoid(tail + (0, 0.4, 0), (2.4, 1.7, 3.2), BM), 1.2), ("add", _limb(neck, [3.3, 2.8, 2.3, 2.0]), 1.4)]
    for sx in (-1, 1):  # pectorals running out to the shoulders
        ops.append(("add", _limb([P(sx * 1.4, -2.6, 23.2), P(sx * 2.8, -1.2, 25.2), P(sx * 4.2, 1.4, 26.0)], [2.2, 2.0, 1.7]), 1.0))
    hipL, kneeL, ankL, ftL = P(2.6, 2.6, 18.6), P(3.8, -0.8, 16.0), P(3.7, 1.7, 13.2), P(3.6, 0.6, 11.5)
    hipR, kneeR, ankR, ftR = P(-2.6, 1.8, 19.0), P(-4.8, -3.4, 18.6), P(-5.4, -5.0, 15.6), P(-6.4, -7.4, 14.2)
    for hp, kn, an in ((hipL, kneeL, ankL), (hipR, kneeR, ankR)):
        ops += [("add", _limb([hp, (hp + kn) / 2, kn], [2.7, 2.45, 1.75]), 0.9), ("add", _limb([kn, (kn + an) / 2, an], [1.75, 1.3, 0.95]), 0.5)]
    arm = {}
    for sx in (-1, 1):  # the wing's arm, so the plumage runs from the breast on to the leading edge
        arm[sx] = [q * (sx, 1, 1) + (0, 0, H) for q in np.array(spline(list(W_P), 12))]
        ops.append(("add", Tube(arm[sx], np.interp(np.arange(37), [0, 5, 11, 16, 24, 30, 36], [2.1, 1.75, 1.25, 1.4, 1.15, 0.9, 0.55]), exact=True), 0.6))
    b.apply_ops(ops)
    f.apply_ops(ops)
    # ---- wings
    for sx in (-1, 1):
        _wing(f, sx, H, rng)
    # ---- tail fan
    root = tail + np.array([0, 0.9, -0.6])
    down = _n(np.array([0, 0.86, -0.5]))
    tn = _n(np.cross(down, (1.0, 0, 0)))
    tn = tn if tn[2] > 0 else -tn
    lat = np.array([1.0, 0, 0])
    for j in (-5, 5, -4, 4, -3, 3, -2, 2, -1, 1, 0):
        a = math.radians(9.5 * j)
        d = down * math.cos(a) + lat * math.sin(a)
        f.add(_feather(root + lat * 0.28 * j - tn * 0.09 * abs(j), d, tn + lat * 0.12 * np.sign(j), 11.4 - 0.12 * abs(j), 1.15, fp(0.42, 0.7), lift=0.7, barbs=0.13, point=7.0), k=0.03)
    for face in (1, -1):
        for r_, L in ((0.5, 5.6), (0.85, 3.7)):
            for j in np.linspace(-4, 4, 8):
                a = math.radians(9.0 * j)
                d = down * math.cos(a) + lat * math.sin(a)
                f.add(_feather(root + lat * 0.3 * j + tn * face * (r_ - 0.05 * abs(j)), d, tn * face, L, 0.92, fp(0.36, 0.45), barbs=0.09), k=0.05)
    # ---- contour feathers over body, neck and thighs, laid along the form
    def shingle(a0, a1, rad, flow, pitch, L, w, lift=0.16, k=0.05, skip=None, t_max=6.5):
        a0, a1 = np.asarray(a0, float), np.asarray(a1, float)
        A = _n(a1 - a0)
        u = _n(np.cross(A, (0.31, 0.2, 0.93) if abs(A[2]) < 0.9 else (1.0, 0, 0)))
        v = np.cross(A, u)
        n = max(2, int(np.linalg.norm(a1 - a0) / pitch))
        for i in range(n + 1):
            o = a0 + (a1 - a0) * i / n
            m = max(6, int(2 * math.pi * rad / (w * 1.55)))
            for j in range(m):
                t = 2 * math.pi * (j + 0.5 * (i % 2) + rng.uniform(-0.12, 0.12)) / m
                dr = u * math.cos(t) + v * math.sin(t)
                tp = b.surface_point(o, dr, t_max=t_max)
                if tp is None or (skip is not None and skip(tp)):
                    continue
                g = _grad(b, tp)
                fl = flow(tp) if callable(flow) else np.asarray(flow, float)
                fl = fl - g * float(fl @ g)
                if np.linalg.norm(fl) < 0.2:
                    continue
                s = rng.uniform(0.9, 1.12)
                f.add(_feather(tp - g * 0.18, _n(fl) + g * 0.07, g, L * s, w, 0.3, lift=lift, point=2.8), k=k)
    near_wing = lambda q: abs(q[0]) > 4.6  # noqa: E731
    shingle(tail, chest + ax * 1.0, 4.0, -ax, 1.15, 2.3, 0.82, skip=near_wing)
    nk = np.array(spline(neck, 3))
    for i in range(1, len(nk) - 2):
        A = _n(nk[i + 1] - nk[i])
        shingle(nk[i], nk[i] + A * 0.5, 2.7, -A + np.array([0, 0, -0.25]), 0.8, 2.9, 0.62, lift=0.3, skip=near_wing)
    for hp, kn, an in ((hipL, kneeL, ankL), (hipR, kneeR, ankR)):
        sx = np.sign(hp[0])
        side = lambda q, sx=sx, hp=hp: q[0] * sx < 1.2  # noqa: E731
        shingle(hp, kn, 2.4, _n(kn - hp) + _n(an - kn) * 0.7, 1.15, 2.2, 0.72, skip=side)
        shingle(kn, kn + (an - kn) * 0.75, 1.5, _n(an - kn), 0.85, 2.1, 0.6, lift=0.3)
    for sx in (-1, 1):  # shoulder and leading edge, out to the hand
        for i in range(1, 34, 2):
            q = arm[sx][i]
            shingle(q, q + (arm[sx][i + 1] - q) * 0.3, 2.1 if i < 15 else 1.5, (sx * (0.35 + 0.02 * i), 0.12, -1.0 + 0.03 * i), 3.0, 2.1 - 0.02 * i, 0.68 - 0.004 * i, t_max=3.4)
    # ---- feet
    for an, ft in ((ankL, ftL), (ankR, ftR)):
        f.add(_limb([an, (an + ft) / 2, ft], [1.0, 0.86, 0.95]), k=0.25)
    f.apply_ops(_foot(f, ftL, np.array([0.12, -1.0, -0.12]), np.array([0, -0.12, 1.0]), 1.12, ((-42, 3.3), (0, 3.7), (40, 3.3), (180, 2.4)), 1.1))
    # the right foot closes round the bolt
    grip = ftR + np.array([-0.35, -1.35, -0.55])
    gx = _n(np.array([-0.25, -0.3, 1.0]))  # bolt axis at the grip
    f.add(Sphere(ftR, 1.15), k=0.3)
    for zo, sg in ((0.95, 1), (-0.1, 1), (-1.15, 1), (0.1, -1)):
        c0 = grip + gx * zo
        u = _n((ftR - grip) - gx * float((ftR - grip) @ gx))
        v = np.cross(gx, u) * sg
        ring = [c0 + (u * math.cos(t) + v * math.sin(t)) * 1.55 for t in np.radians([10, 65, 120, 170])]
        f.add(_limb([ftR] + ring, [0.95, 0.8, 0.76, 0.7, 0.62], 5), k=0.15)
        for q in ring[1:3]:
            f.add(Sphere(q, 0.86), k=0.15)
        tip = [c0 + (u * math.cos(t) + v * math.sin(t)) * r for t, r in ((math.radians(170), 1.6), (math.radians(205), 1.95), (math.radians(238), 1.85))]
        f.add(_limb([tip[0], tip[1], tip[2] - gx * 0.35], [0.62, rf(0.5), fp(0.31, 0.5)], 5), k=0.06)
    s3 = np.array([strike[0], strike[1], H - 0.2])
    g = grip
    zig = [g + (-1.9, -1.0, 7.6), g + (-0.2, -0.3, 4.6), g + (-1.3, -0.7, 3.7), g + (0.35, 0.1, -2.4), g + (-1.5, -1.2, -3.2), g + (-0.4, -2.3, -7.4),
           g + (-2.2, -3.1, -8.2), s3]
    f.add(_bolt(zig, [0.6, 1.1, 1.3, 1.4, 1.5, 1.4, 1.4, 0.8], (0.35, -1.0, 0.1), thick=0.5, flare=(1.25, 0.72)), k=0.03)
    for q, off, w in ((zig[2], [(-1.9, -0.2, 1.4), (-2.0, -0.4, 2.7), (-4.1, -0.7, 4.6)], 0.8), (zig[4], [(-1.9, -0.6, -1.4), (-1.7, -0.8, -2.8), (-4.2, -1.6, -5.2)], 0.8)):
        pts = [q] + [q + np.array(o) for o in off]
        f.add(_bolt(pts, [w, w * 0.9, w * 0.75, fp(0.5, 0.65)], (0.35, -1.0, 0.1), thick=0.62, flare=(1.2, 0.8)), k=0.03)
    # ---- head
    HM = rot_matrix(9, 0, -24)
    L = lambda x, y, z: hc + HM @ np.array([x, y, z], float)  # noqa: E731
    h = [("add", Ellipsoid(hc, (2.05, 2.7, 1.95), HM), 0.6), ("add", Ellipsoid(L(0, -1.5, -0.15), (1.5, 1.7, 1.45), HM), 0.5),
         ("add", _limb([L(0, -1.6, 0.15), L(0, -3.3, 0.45), L(0, -4.9, 0.0), L(0, -5.75, -1.1), L(0, -5.75, -2.35)], [1.35, 1.25, 0.95, 0.62, fp(0.32, 0.5)]), 0.25),
         ("add", _limb([L(0, -2.5, 0.75), L(0, -3.0, 0.85)], [1.0, 0.95], 2), 0.12),  # cere
         ("add", _limb([L(0, -0.8, -1.2), L(0, -2.4, -2.5), L(0, -4.0, -3.25)], [1.2, 0.92, fp(0.4, 0.5)]), 0.2)]
    # gape, tongue
    h += [("sub", _limb([L(0, -2.0, -1.0), L(0, -3.4, -1.45), L(0, -5.0, -2.0)], [0.5, 0.62, 0.7], 3), 0.12),
          ("add", _limb([L(0, -1.6, -1.5), L(0, -2.9, -1.95), L(0, -3.7, -1.7)], [0.5, 0.42, fp(0.32, 0.5)], 4), 0.06)]
    for sx in (-1, 1):
        h += [("sub", _limb([L(sx * 1.15, -1.1, -0.95), L(sx * 0.9, -2.8, -1.25)], [0.3, 0.5], 2), 0.15),
              ("sub", Ellipsoid(L(sx * 1.62, -1.55, 0.35), (0.6, 0.85, 0.6), HM), 0.2),
              ("add", Sphere(L(sx * 1.2, -1.5, 0.35), 0.6), 0.03),
              ("add", _limb([L(sx * 0.75, -2.7, 0.75), L(sx * 1.4, -1.7, 1.05), L(sx * 1.75, -0.3, 1.0)], [0.36, 0.46, 0.4]), 0.1),
              ("sub", Ellipsoid(L(sx * 0.98, -3.1, 0.75), (0.2, 0.36, 0.17), HM), 0.04)]
    f.apply_ops(h)
    # small feathers on crown and cheeks, then the crest
    for y, zs in ((0.0, 6), (0.9, 7), (1.8, 7)):
        for j in range(zs + 1):
            a = math.radians(-115 + 230 * j / zs)
            d = HM @ np.array([math.sin(a), 0, math.cos(a)])
            tp = f.surface_point(L(0, y, 0), d, t_max=2.8)
            if tp is not None:
                f.add(_feather(tp - d * 0.16, HM @ np.array([0, 1.0, -0.15]) + d * 0.1, d, 1.9, 0.55, 0.3, lift=0.2, point=2.5), k=0.05)
    for x, l_, up_ in ((0, 5.6, 0.62), (-0.7, 5.2, 0.5), (0.7, 5.2, 0.5), (-1.3, 4.5, 0.3), (1.3, 4.5, 0.3), (-1.75, 3.8, 0.02), (1.75, 3.8, 0.02)):
        z = 1.75 * math.sqrt(max(0.05, 1 - (x / 2.15) ** 2))
        f.add(_feather(L(x * 0.9, 0.2, z - 0.25), HM @ np.array([x * 0.2, 1.0, up_]), HM @ np.array([x * 0.35, -0.5, 1.0]), l_, 0.72, fp(0.42, 0.64), lift=0.75, barbs=0.07, point=2.4), k=0.12)
    if config.FDM:
        # round the knife edges of bolts, talons and rock, which a 0.4 mm nozzle cannot draw, and thicken everything
        f.d = gaussian_filter(np.clip(f.d, -1.0, 1.0), 0.9) - 0.13
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    rim = np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 6, R_top - 0.3, R - 0.45)
    f.d = np.maximum(f.d, rim).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    HEAD_TOP = float(hc[2] + 2.0 - H)
    parts = f.to_manifold().decompose()
    m = parts[0]
    base, _ = textured_base(D, "rocky", seed=seed)
    out = base
    for q in parts:  # scree and the snag stand on the plate by themselves; anything else loose is a sliver
        if q.bounding_box()[2] < H - 0.05:
            out = out + q
        elif q.volume() > 0.5:
            print("loose piece", round(q.volume(), 2), [round(float(t), 1) for t in q.bounding_box()])
    return out


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/thunderbird.py",
#  "items": [
#   {"id": "detail:thunderbird", "name": "Thunderbird", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/thunderbird.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "environment": ["mountain"],
#     "features": ["crag", "feathered wings", "giant eagle", "lightning"],
#     "origin": ["native american"],
#     "pose": ["landing on a crag, wings raised, a lightning bolt in one foot"],
#     "race": ["thunderbird"],
#     "role": ["storm"],
#     "weapons": ["beak", "lightning", "talons"]}}
#  ]}
# ///

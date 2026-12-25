"""Firebird, Medium, 25 mm base: the Zhar-ptitsa of Slavic folklore, whose feathers glow like flame and who steals the
golden apples from the tsar's orchard. Caught in the act: it stands on a bough with its wings thrown up, an apple
clutched in one foot, and its burning train pours off the branch and sweeps round the tree to the ground.

Detail pass:
- Train (`_plume`): six long plumes that follow curves, each with a shaft, slanting barbs, a flame-tongued edge, a
  raised eye-spot and a licking tip. They come to rest on the ground. It was five stiff rods ending in lumps.
- Wings: an arm under slotted flight feathers with burning tips, and two rows of coverts on both faces.
- Body: contour feathers laid along the form, hackles down the neck, feathered thighs, bare shanks, hooked talons.
- Head: hooked beak with a gape and nostrils, browed eyes, a fan of five flame-tipped crest plumes.
- Tree: ridged bark, spreading roots, a knot hole, twigs, veined leaves, and dimpled apples on stems.

Base (earth): the gardener's wicker basket of apples, windfalls, grass, and the one glowing feather that Ivan finds.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import gaussian_filter
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.thunderbird import _feather, _grad, _limb
from detailed.undead import spline

META = {"name": "Firebird", "diam": 25.0, "size": "M", "height": 21.0, "color": (214, 120, 52)}
TAGS = {"category": "monster", "race": "firebird", "creature_type": "celestial", "role": "omen",
        "weapons": ["talons", "fire"], "gear": ["golden apples", "wicker basket"], "armor": "none",
        "features": ["flame plumes", "feathered wings", "long tail", "crest", "golden apples", "apple tree"],
        "pose": "on an apple bough, wings raised, an apple in one foot, train sweeping to the ground"}
HEAD_TOP = None


def _plume(pts, face, ws, t, eye=None, tongues=(0.0, 0.3), pitch=0.95, barbs=0.1):
    """A feather along the curve pts, its face toward face (a vector, or a function of the curve points).
    ws: [(fraction of the length, half width)]; tongues: (where the flame-cut edge starts, its depth);
    eye: distance of the eye-spot from the tip in mm."""
    Q = np.array(spline(pts, 40))
    seg = np.linalg.norm(np.diff(Q, axis=0), axis=1)
    S = np.concatenate([[0], np.cumsum(seg)])
    L = S[-1]
    s_ = np.linspace(0, L, max(12, int(L / 0.09)))
    Q = np.stack([np.interp(s_, S, Q[:, i]) for i in range(3)], 1)
    T = np.gradient(Q, axis=0)
    T /= np.linalg.norm(T, axis=1, keepdims=True)
    N = face(Q) if callable(face) else np.tile(np.asarray(face, float), (len(Q), 1))
    N = N - T * np.sum(N * T, 1, keepdims=True)
    N /= np.linalg.norm(N, axis=1, keepdims=True)
    B = np.cross(T, N)
    tree = cKDTree(Q)
    wm = max(w for _, w in ws)
    fr, wv = [a for a, _ in ws], [w for _, w in ws]
    reach = math.hypot(wm, t) + 0.9
    barbs = config.fdm_pick(barbs, barbs * 0.5)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        dist, i = tree.query(P, distance_upper_bound=reach, workers=-1)
        out = np.full(len(P), 0.8)
        ok = np.isfinite(dist)
        i, P = i[ok], P[ok]
        D = P - Q[i]
        v = s_[i] + np.sum(D * T[i], 1)
        u, h = np.sum(D * B[i], 1), np.sum(D * N[i], 1)
        au, q = np.abs(u), np.clip(v / L, 0, 1)
        w = np.interp(q, fr, wv)
        ph = (v - 0.9 * au) / pitch
        ph = ph - np.floor(ph)
        ph = np.where(ph < 0.64, ph / 0.64, (1 - ph) / 0.36)  # rises slowly, falls back fast: a tongue of flame
        cut = tongues[1] * np.clip((q - tongues[0]) / 0.15, 0, 1) * np.clip((0.97 - q) / 0.05, 0, 1)
        half = w * (1 - cut * (1 - ph))
        rel = 0.13 * np.clip(1 - au / 0.24, 0, 1)
        g = (v - 1.0 * au) / 0.6
        groove = barbs * (1 - np.abs(2 * (g - np.floor(g)) - 1)) * np.clip((au - 0.18) / 0.15, 0, 1) * np.clip((half - au - 0.08) / 0.2, 0, 1)
        if eye:
            r = np.sqrt((u / 0.92) ** 2 + ((v - (L - eye)) / 1.2) ** 2)
            on = np.clip((1.05 - r) / 0.12, 0, 1)
            rel = rel * (1 - on) + on * (0.24 * np.clip(1 - np.abs(r - 0.82) / 0.2, 0, 1) + 0.34 * np.sqrt(np.clip(1 - (r / 0.45) ** 2, 0, 1)))
            groove = groove * (1 - on)
        d = np.abs(h) - t * (1 - 0.2 * np.clip(au / wm, 0, 1) ** 2) - rel + groove
        out[ok] = smax(np.maximum(au - half, np.maximum(-v - 0.2, v - L)), d, 0.16) * 0.8
        return out.reshape(X.shape)
    m = reach - 0.4
    return Func(fn, Q.min(0) - m, Q.max(0) + m)


def _leaf(p, d, up, L=2.1, w=0.95):
    return _feather(p, d, up, L, w, config.fdm_pick(0.42, 0.52), lift=-0.5, barbs=0.1, point=1.5)


def _apple(f, c, r, tilt=(0, 0, 1.0), stem=0.55):
    """An apple with a dimple at each end and a stem."""
    c, a = np.asarray(c, float), _n(np.asarray(tilt, float))

    def fn(X, Y, Z):
        x, y, z = X - c[0], Y - c[1], Z - c[2]
        h = x * a[0] + y * a[1] + z * a[2]
        q = np.sqrt(np.maximum(x * x + y * y + z * z - h * h, 0))
        k = 1 + 0.10 * h / r  # broader at the shoulder
        d = np.sqrt((q / k) ** 2 + (h / 0.94) ** 2) - r
        return smax(d, 0.42 * r - np.sqrt(q ** 2 + (np.abs(h) - 1.22 * r) ** 2), 0.15 * r) * 0.85
    f.add(Func(fn, c - r * 1.15, c + r * 1.15), k=0.03)
    if stem:
        f.add(_limb([c + a * r * 0.6, c + a * (r + stem)], [config.r_feature(0.3)] * 2, 2), k=0.06)


def _tree(f, H, seed):
    """Trunk, roots and the bough. Returns the bough's centre line."""
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    n1, n2 = Noise3(0.62, seed), Noise3(1.7, seed + 1)

    def barked(pts, rs, k, amp=0.26):
        T = _limb(pts, rs, 7)
        lo, hi = T.bbox()
        ax = _n(np.asarray(pts[-1], float) - np.asarray(pts[0], float))

        def fn(X, Y, Z):
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            s = (X * ax[0] + Y * ax[1] + Z * ax[2]) * 0.78  # stretch the noise along the grain
            q = n1(X - ax[0] * s, Y - ax[1] * s, Z - ax[2] * s)
            return (T(X, Y, Z) + amp * (np.abs(q) * 1.6 - 0.35) + 0.1 * n2(X, Y, Z)) * 0.8
        f.add(Func(fn, lo - 0.3, hi + 0.3), k=k)
    barked([P(-6.6, 5.0, -0.4), P(-6.9, 4.7, 2.2), P(-6.3, 4.0, 4.8), P(-5.0, 2.8, 6.6)], [2.25, 1.75, 1.6, 1.3], 0.0)
    bough = [P(-5.0, 2.8, 6.6), P(-3.0, 1.2, 7.0), P(-0.6, 0.0, 6.9), P(1.8, -0.7, 7.1), P(4.4, -1.8, 8.1)]
    barked(bough, [1.3, 1.05, 0.95, 0.8, 0.5], 0.4, 0.2)
    barked([P(-6.4, 4.2, 4.6), P(-7.6, 4.9, 7.0), P(-7.6, 5.6, 9.4), P(-6.8, 6.6, 11.6)], [1.2, 1.0, 0.8, 0.5], 0.5, 0.2)
    barked([P(-7.7, 5.2, 8.2), P(-8.7, 3.6, 9.6), P(-8.8, 1.8, 10.2)], [0.72, 0.58, 0.45], 0.3, 0.12)
    for a, L in ((-150, 2.9), (-95, 4.0), (-40, 4.2), (15, 4.0), (70, 3.8), (130, 2.9)):  # roots
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        n = np.array([-d[1], d[0], 0])
        o = P(-6.6, 5.0, 0)
        barked([o + d * 0.9 + (0, 0, 1.3), o + d * 1.9 + (0, 0, 0.65), o + d * L * 0.75 + n * 0.45 + (0, 0, 0.3), o + d * L + (0, 0, -0.1)], [0.95, 0.72, 0.55, 0.38], 0.35, 0.12)
    kd = _n(np.array([-0.25, -1.0, 0.1]))  # knot hole
    c = P(-6.75, 4.6, 2.7) + kd * 1.65
    f.add(Ellipsoid(c, (0.85, 0.5, 1.1), rot_matrix(0, 0, -14)), k=0.35)
    f.sub(Ellipsoid(c + kd * 0.45, (0.42, 0.6, 0.65), rot_matrix(0, 0, -14)), k=0.12)
    # leaves and hanging fruit
    for q, a, up, L in ((P(4.4, -1.8, 8.1), -20, 0.5, 2.3), (P(4.2, -1.7, 8.1), 40, 0.35, 2.2), (P(4.2, -1.8, 8.0), -85, 0.2, 2.1), (P(3.2, -1.3, 7.6), 80, 0.3, 2.0),
                        (P(-3.0, 1.0, 7.2), -100, 0.4, 2.2), (P(-3.7, 1.6, 7.3), -145, 0.4, 2.1), (P(-3.2, 1.5, 7.3), 100, 0.5, 2.0),
                        (P(-6.8, 6.6, 11.5), 60, 0.7, 2.3), (P(-6.9, 6.5, 11.4), 150, 0.5, 2.1), (P(-6.9, 6.4, 11.3), -20, 0.5, 2.1), (P(-7.4, 5.9, 10.2), 100, 0.3, 2.0),
                        (P(-7.5, 5.7, 9.6), 0, 0.3, 2.0), (P(-8.8, 1.9, 10.2), -90, 0.3, 2.2), (P(-8.8, 2.0, 10.2), -30, 0.4, 2.1), (P(-8.8, 2.2, 10.1), -150, 0.1, 1.9), (P(-8.6, 3.6, 9.8), 10, 0.6, 2.0)):
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), up])
        f.add(_leaf(q, d, (0.55 * math.sin(3 * a), -0.8, 0.75), L * 1.3), k=0.08)
    for q, r in ((P(-3.3, 0.8, 4.75), 1.1), (P(4.0, -1.7, 5.75), 1.05), (P(-8.8, 2.2, 8.0), 1.05)):
        _apple(f, q, r, (0.05, 0.05, 1.0), stem=0.8)
    return bough


def _basket(f, o, r=1.9, h=2.5):
    """A round wicker basket, heaped with apples."""
    o = np.asarray(o, float)

    def fn(X, Y, Z):
        x, y, z = X - o[0], Y - o[1], Z - o[2]
        q, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        rr = r * (0.82 + 0.18 * np.clip(z / h, 0, 1))
        row = z / 0.52
        i = np.floor(row)
        weave = np.sin(a * 9 + math.pi * (i % 2)) * np.sin(math.pi * (row - i))
        rim = 0.3 * np.sqrt(np.clip(1 - ((z - h + 0.25) / 0.38) ** 2, 0, 1)) * (1 + 0.25 * np.sin(a * 22 + z * 5))
        d = q - rr - 0.17 * weave - rim
        well = np.maximum(rr - 0.62 - q, 0) - 1e-9
        return np.maximum(np.maximum(d, -z - 0.5), np.where(well > 0, z - h + 0.7, z - h)) * 0.75
    f.add(Func(fn, o - (r + 0.6, r + 0.6, 0.5), o + (r + 0.6, r + 0.6, h + 0.1)), k=0.03)
    for x, y, z, rr, t in ((-0.7, -0.45, 0.1, 0.92, (0.4, -0.5, 1)), (0.75, -0.3, 0.05, 0.9, (-0.3, -0.8, 0.7)), (0.05, 0.8, 0.15, 0.92, (0.2, 0.4, 1)), (0.0, -0.05, 1.05, 0.9, (0.3, -0.3, 1))):
        _apple(f, o + (x, y, h + z), rr, t, stem=0.35 if z > 0.12 else 0)


W_S = np.array([0.0, 0.30, 0.64, 1.0])
W_P = np.array([(1.3, 0.9, 14.4), (3.7, 2.3, 16.0), (5.7, 1.0, 19.6), (7.0, 1.2, 23.2)])  # shoulder, elbow, wrist, end of the hand
D_S = np.array([0.0, 0.16, 0.30, 0.48, 0.64, 0.80, 0.92, 1.0])
D_V = np.array([(0.10, 0, -1.0), (0.25, 0, -0.95), (0.45, 0, -0.85), (0.72, 0, -0.6), (0.92, 0, -0.2), (0.80, 0, 0.55), (0.56, 0, 0.83), (0.30, 0, 0.95)])
D_L = np.array([3.0, 3.9, 4.8, 5.4, 5.7, 6.0, 6.6, 6.9])
ARM = ([0, 0.12, 0.3, 0.42, 0.64, 0.8, 1.0], [1.15, 1.0, 0.78, 0.82, 0.7, 0.58, 0.42])


def _wing(f, sx, H, rng):
    M = np.array([sx, 1.0, 1.0])
    line = np.array(spline(list(W_P), 12))
    ls = np.interp(np.linspace(0, 1, len(line)), [0, 1 / 3, 2 / 3, 1], W_S)
    at = lambda T, s, S: np.array([np.interp(s, S, T[:, i]) for i in range(3)])  # noqa: E731

    def frame_at(s):
        p = at(line, s, ls)
        N = _n((1 - s) * np.array([-0.05, -0.95, -0.28]) + s * np.array([-0.5, -0.86, 0.1]))  # underside, cupped forward
        d = at(D_V, s, D_S)
        d = _n(d - N * float(d @ N))
        return (p + (0, 0, H)) * M, d * M, N * M, float(np.interp(s, D_S, D_L))
    t = config.fdm_pick(0.42, 0.55)
    ops = [("add", _limb([frame_at(s)[0] for s in np.linspace(0, 1, 12)], np.interp(np.linspace(0, 1, 12), *ARM), 4), 0.4)]
    for i, s in enumerate(list(np.linspace(0.08, 0.60, 8)) + list(np.linspace(0.67, 1.0, 7))):  # flight feathers
        p, d, N, L = frame_at(s)
        prim = i >= 8
        L *= 1 + rng.uniform(-0.04, 0.04)
        side = np.cross(d, N) * sx  # toward the wing tip or back again: the burning tips flicker both ways
        b = (-0.55 if prim else 0.4) + 0.22 * (-1) ** i
        q = [p, p + d * L * 0.4, p + d * L * 0.75 - side * b * 0.45, p + d * L + side * b * 0.75 + N * 0.25]
        w = 0.74 if prim else 0.82
        ops.append(("add", _plume(q, N + side * 0.18, [(0, 0.5), (0.3, w), (0.68, w), (0.86, w * 0.75), (1.0, 0.3)], t, tongues=(0.45, 0.32), pitch=1.3), 0.03))
    for face in (1, -1):
        for frac, off, n, w in ((0.5, 0.36, 13, 0.7), (0.29, 0.6, 15, 0.6)):  # coverts
            for j in range(n):
                s = 0.04 + 0.94 * (j + 0.4 * (n == 15)) / n
                p, d, N, L = frame_at(s)
                side = np.cross(d, N) * sx
                ops.append(("add", _feather(p + N * face * off * (1 - 0.25 * s), d - N * face * 0.05, N * face + side * 0.14 * face, L * frac * rng.uniform(0.93, 1.07), w,
                                            config.fdm_pick(0.32, 0.4), lift=0.12, barbs=0.08, point=3.0), 0.04))
        for j in range(16):  # marginal coverts over the leading edge
            s = 0.06 + 0.92 * j / 16
            p, d, N, L = frame_at(s)
            r = float(np.interp(s, *ARM))
            for u, l_ in ((0.62, 1.05), (-0.25, 1.15)):
                o = _n(N * face * math.sqrt(1 - u * u) - d * u)
                ops.append(("add", _feather(p + o * (r + 0.02), d + o * 0.04, o, l_, 0.5, 0.28, lift=0.05, point=3.0), 0.05))
    f.apply_ops(ops)


def _toe(pts, s=1.0):
    """A toe through pts that ends in a hooked talon."""
    pts = [np.asarray(q, float) for q in pts]
    return _limb(pts, list(np.linspace(0.42 * s, 0.36 * s, len(pts) - 1)) + [config.fdm_pick(0.31, 0.45)], 5)


def build(seed=1902):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rf, fp = config.r_feature, config.fdm_pick
    rng = np.random.default_rng(seed)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-12.6, -12.6, H - 0.6), (12.6, 12.6, H + 32.0), config.vox(fp(0.12, 0.126)))
    _tree(f, H, seed + 2)
    # ---- body, kept in its own field as the form that the feathers follow
    tail, chest = P(0.1, 3.0, 11.0), P(0.0, -0.3, 14.0)
    ax = _n(chest - tail)
    BM = np.stack([np.array([1.0, 0, 0]), np.cross(ax, (1.0, 0, 0)), ax], 1)
    hc = P(0.5, -2.3, 20.0)
    neck = [P(0, -0.6, 14.6), P(0, -1.6, 16.4), P(0.1, -1.6, 18.2), hc + (0, 0.35, -0.2)]
    b = Field((-6.0, -6.0, H + 7.0), (6.0, 7.0, H + 23.0), config.vox(0.15))
    ops = [("add", Ellipsoid((tail + chest) / 2, (2.05, 2.0, 3.6), BM), 0.0), ("add", Ellipsoid(chest + (0, -0.2, -0.3), (2.15, 1.95, 2.2), BM), 0.8),
           ("add", Ellipsoid(tail + (0, 0.3, 0), (1.35, 1.05, 1.8), BM), 0.6), ("add", _limb(neck, [1.75, 1.3, 0.98, 0.95]), 0.7)]
    legs = {-1: (P(-1.1, 1.5, 11.6), P(-1.7, -0.5, 10.6), P(-1.3, 0.75, 9.0), P(-1.2, 0.25, 8.0)),
            1: (P(1.2, 1.0, 12.0), P(2.3, -1.9, 11.7), P(2.5, -2.0, 10.1), P(2.6, -2.7, 9.3))}
    for sx, (hp, kn, an, ft) in legs.items():
        ops += [("add", _limb([hp, (hp + kn) / 2, kn], [1.45, 1.3, 0.92]), 0.5), ("add", _limb([kn, (kn + an) / 2, an], [0.92, 0.68, 0.5]), 0.3)]
    arm = {sx: [q * (sx, 1, 1) + (0, 0, H) for q in np.array(spline(list(W_P), 12))] for sx in (-1, 1)}
    for sx in (-1, 1):
        ops += [("add", _limb([P(sx * 0.7, -1.2, 13.4), P(sx * 1.4, -0.4, 14.3), arm[sx][2]], [1.2, 1.1, 0.95]), 0.6),
                ("add", _limb(arm[sx][:14], np.interp(np.linspace(0, 0.33, 14), *ARM), 2), 0.35)]
    b.apply_ops(ops)
    f.apply_ops(ops)
    # ---- the train
    root = tail + np.array([0.05, 0.9, -0.3])
    outward = lambda Q: np.stack([Q[:, 0], Q[:, 1], np.full(len(Q), 7.0)], 1)  # noqa: E731
    t = fp(0.48, 0.58)
    for j, (end, mid, r1, lift) in enumerate(((-64, 10, 9.4, 1.5), (-33, 33, 10.0, 1.9), (-3, 54, 9.6, 1.5), (27, 75, 10.1, 1.9), (57, 97, 9.7, 1.5), (88, 121, 10.0, 1.8))):
        def ring(a, r, z):
            return P(r * math.cos(math.radians(a)), r * math.sin(math.radians(a)), z)
        q1 = root + _n(np.array([math.cos(math.radians(mid)), 1.1, 0.45])) * 2.3
        q = [root - (0, 0.8, 0), q1, ring(mid, 7.6, 7.4), ring(mid + (end - mid) * 0.42, 9.4, 3.2), ring(mid + (end - mid) * 0.74, r1, 0.95), ring(end, r1 - 0.2, 1.0), ring(end - 11, r1 - 0.8 + 0.5 * (j % 2), lift + 0.3)]
        f.add(_plume(q, outward, [(0, 0.5), (0.2, 0.66), (0.5, 0.88), (0.68, 1.0), (0.83, 1.5), (0.9, 1.3), (0.95, 0.8), (1.0, 0.36)], t, eye=3.1, tongues=(0.2, 0.3), pitch=1.7, barbs=0.12), k=0.05)
    down = _n(np.array([0.05, 0.92, -0.25]))
    up = _n(np.cross((1.0, 0, 0), down))
    for r_, n, L, sp in ((0.1, 7, 4.0, 60), (0.5, 6, 3.0, 50), (0.8, 5, 2.1, 42)):  # coverts over the root of the train
        for a in np.linspace(-sp, sp, n):
            c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
            f.add(_feather(tail + np.array([s * 0.9, 0.2, 0]) + up * (0.55 + r_ * c), down * c + np.array([s, 0, 0]) + (0, 0, -0.25 * abs(s)), up + np.array([s * 0.7, 0, 0]), L, 0.68, fp(0.34, 0.45), lift=-0.35, barbs=0.09, point=2.6), k=0.05)
    for sx in (-1, 1):
        _wing(f, sx, H, rng)

    # ---- contour feathers
    def shingle(a0, a1, rad, flow, pitch, L, w, lift=0.12, skip=None, t_max=3.4):
        a0, a1 = np.asarray(a0, float), np.asarray(a1, float)
        A = _n(a1 - a0)
        u = _n(np.cross(A, (0.31, 0.2, 0.93) if abs(A[2]) < 0.9 else (1.0, 0, 0)))
        v = np.cross(A, u)
        n = max(1, int(np.linalg.norm(a1 - a0) / pitch))
        for i in range(n + 1):
            o = a0 + (a1 - a0) * i / n
            m = max(6, int(2 * math.pi * rad / (w * 1.55)))
            for j in range(m):
                an = 2 * math.pi * (j + 0.5 * (i % 2) + rng.uniform(-0.1, 0.1)) / m
                tp = b.surface_point(o, u * math.cos(an) + v * math.sin(an), t_max=t_max)
                if tp is None or (skip is not None and skip(tp)):
                    continue
                g = _grad(b, tp, 0.2)
                fl = np.asarray(flow, float) - g * float(np.dot(flow, g))
                if np.linalg.norm(fl) > 0.2:
                    f.add(_feather(tp - g * 0.15, _n(fl) + g * 0.08, g, L * rng.uniform(0.9, 1.12), w, 0.27, lift=lift, point=2.6), k=0.04)
    wing = lambda q: abs(q[0]) > 2.5 and q[2] > H + 12.5  # noqa: E731
    shingle(tail, chest + ax * 0.5, 2.1, -ax, 0.72, 1.4, 0.5, skip=wing)
    nk = np.array(spline(neck, 3))
    for i in range(1, len(nk) - 2):
        A = _n(nk[i + 1] - nk[i])
        shingle(nk[i], nk[i] + A * 0.3, 1.25, -A + np.array([0, 0, -0.25]), 0.6, 1.6, 0.4, lift=0.22, skip=wing)
    for sx, (hp, kn, an, ft) in legs.items():
        shingle(hp, kn, 1.25, _n(kn - hp) + _n(an - kn) * 0.7, 0.72, 1.3, 0.46, skip=lambda q, sx=sx: q[0] * sx < 0.7)
        shingle(kn, kn + (an - kn) * 0.7, 0.85, _n(an - kn), 0.55, 1.2, 0.38, lift=0.18)
        f.add(_limb([an, (an + ft) / 2, ft], [0.5, 0.44, 0.5]), k=0.12)
        f.add(Sphere(ft, 0.56), k=0.15)
    # ---- the right foot grips the bough; the left one has the apple
    c = P(-1.2, 0.3, 6.95)
    ba = _n(np.array([2.4, -1.0, 0.0]))
    fwd = np.array([-ba[1], ba[0], 0]) * -1
    for off, sg, spread in ((-0.95, 1, -0.5), (0, 1, 0), (0.95, 1, 0.5), (0.05, -1, 0)):
        arc = [(0.35, 1.25), (0.95, 1.34), (1.5, 1.32), (2.05, 1.2)] if sg > 0 else [(0.4, 1.25), (1.1, 1.3), (1.8, 1.15)]
        f.add(_toe([legs[-1][3]] + [c + ba * (off * k + spread * k * 0.3) + fwd * sg * math.sin(a) * r + np.array([0, 0, math.cos(a) * r]) for k, (a, r) in zip((0.5, 0.9, 1.0, 1.0), arc)]), k=0.1)
    ac = P(2.7, -3.3, 8.0)
    _apple(f, ac, 1.2, (0.55, -0.75, 0.45), stem=0.45)
    top = _n(legs[1][3] - ac)
    e1 = _n(np.cross(top, (0.3, 0.2, 1.0)))
    e2 = np.cross(top, e1)
    for a in (15, 85, 155, 265):
        o = e1 * math.cos(math.radians(a)) + e2 * math.sin(math.radians(a))
        f.add(_toe([legs[1][3]] + [ac + (top * math.cos(q) + o * math.sin(q)) * r for q, r in ((0.45, 1.36), (1.0, 1.42), (1.5, 1.4), (2.0, 1.2))]), k=0.08)
    # ---- head
    HM = rot_matrix(8, 0, 26)
    s = 0.62
    L = lambda x, y, z: hc + HM @ (np.array([x, y, z], float) * s)  # noqa: E731
    h = [("add", Ellipsoid(hc, np.array([1.95, 2.35, 1.9]) * s, HM), 0.3), ("add", Ellipsoid(L(0, -1.4, -0.2), np.array([1.35, 1.6, 1.35]) * s, HM), 0.25),
         ("add", _limb([L(0, -1.8, 0.1), L(0, -3.2, 0.25), L(0, -4.4, -0.35), L(0, -4.8, -1.5)], [0.8, 0.68, 0.48, rf(0.26)]), 0.12),
         ("add", _limb([L(0, -1.4, -1.1), L(0, -2.7, -1.75), L(0, -3.6, -1.9)], [0.6, 0.46, rf(0.32)]), 0.1),
         ("add", _limb([L(-0.9, -2.35, 0.3), L(0, -2.5, 1.15), L(0.9, -2.35, 0.3)], [0.24] * 3), 0.1)]  # cere
    for sx in (-1, 1):
        h += [("sub", _limb([L(sx * 1.35, -1.7, -0.75), L(sx * 0.95, -3.0, -0.95), L(sx * 0.5, -4.1, -1.3)], [0.13, 0.17, 0.15], 3), 0.05),
              ("sub", Ellipsoid(L(sx * 1.6, -1.15, 0.35), np.array([0.6, 0.85, 0.7]) * s, HM), 0.1),
              ("add", Sphere(L(sx * 1.22, -1.15, 0.33), 0.41), 0.02),
              ("add", _limb([L(sx * 0.8, -2.2, 0.85), L(sx * 1.4, -1.3, 1.15), L(sx * 1.7, -0.1, 1.0)], [0.2, 0.27, 0.22]), 0.06),
              ("sub", Sphere(L(sx * 0.98, -2.75, 0.5), 0.13), 0.03)]
    f.apply_ops(h)
    for y, zs in ((0.1, 6), (1.1, 7), (2.0, 7)):  # crown and cheeks
        for j in range(zs + 1):
            a = math.radians(-120 + 240 * j / zs)
            d = HM @ np.array([math.sin(a), 0, math.cos(a)])
            tp = f.surface_point(L(0, y, 0), d, t_max=1.8)
            if tp is not None:
                f.add(_feather(tp - d * 0.13, HM @ np.array([0, 1.0, -0.2]) + d * 0.1, d, 1.2, 0.36, 0.26, lift=0.14, point=2.5), k=0.04)
    for a in (-58, -29, 0, 29, 58):  # crest: a fan of plumes that catch fire at the tip
        d = np.array([math.sin(math.radians(a)), 0, math.cos(math.radians(a))])
        l_ = 5.0 - 0.018 * abs(a)
        q = [L(0, 0, 0) + HM @ (d * 0.8 + (0, 0.2, 0)), hc + HM @ (d * l_ * 0.5 + (0, 0.7, 0)), hc + HM @ (d * l_ * 0.8 + (0, 1.35, 0)), hc + HM @ (d * l_ * 1.04 + (0.35 * np.sign(a + 1), 1.4, 0))]
        f.add(_plume(q, HM @ np.array([0, -1.0, 0.3]), [(0, 0.4), (0.45, 0.4), (0.7, 0.86), (0.84, 0.7), (1.0, 0.32)], fp(0.44, 0.55), tongues=(0.55, 0.28), pitch=1.2), k=0.08)
    # ---- the orchard floor
    _basket(f, P(-4.6, -6.4, 0.1))
    for x, y, r, tl in ((-0.7, -7.6, 1.05, (0.8, -0.4, 0.5)), (-8.9, -2.6, 1.0, (-0.3, -0.8, 0.6)), (0.6, 5.2, 1.0, (0.5, 0.2, 0.9))):
        _apple(f, P(x, y, r * 0.88), r, tl, stem=0.4)
    f.add(Ellipsoid(P(0.6, -4.3, 0.1), (0.8, 2.5, 0.55), rot_matrix(0, 0, -57)), k=0.3)  # a swell of ground under the lost feather
    f.add(_plume([P(3.2, -2.3, 0.7), P(1.8, -3.5, 0.8), P(0.2, -4.6, 0.75), P(-1.7, -5.1, 1.1)], (0, 0, 1.0), [(0, 0.3), (0.2, 0.42), (0.5, 1.0), (0.75, 1.1), (0.9, 0.7), (1.0, 0.25)], fp(0.4, 0.55), eye=1.9, tongues=(0.25, 0.4), pitch=1.1), k=0.05)
    for x, y in ((-3.0, -2.4), (-9.3, 0.6), (-1.6, 8.6), (4.4, -3.3), (-6.9, -9.0), (-0.9, 2.2), (4.6, 3.0)):  # grass
        for j in range(6):
            a = 2 * math.pi * (j + rng.uniform(-0.3, 0.3)) / 6
            d = np.array([math.cos(a), math.sin(a), 0])
            l_ = rng.uniform(1.0, 1.7)
            f.add(_limb([P(x, y, -0.2) + d * 0.15, P(x, y, l_ * 0.6) + d * 0.4, P(x, y, l_) + d * rng.uniform(0.7, 1.0)], [0.46, 0.42, fp(0.34, 0.45)], 4), k=0.05)
    for x, y, a in ((-2.7, -9.4, 30), (0.4, -10.2, 160), (-9.6, -5.2, 70), (-2.4, 5.6, 200)):  # fallen leaves
        f.add(_leaf(P(x, y, 0.45), (math.cos(math.radians(a)), math.sin(math.radians(a)), 0.12), (0, 0, 1.0), 2.5, 0.95), k=0.05)
    if config.FDM:  # round the knife edges that a 0.4 mm nozzle cannot draw, and thicken everything
        f.d = gaussian_filter(np.clip(f.d, -1.0, 1.0), 0.9) - 0.13
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 0.4, R_top - 0.2, R - 0.1)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    HEAD_TOP = float(hc[2] + 1.9 * s - H)
    out, _ = textured_base(D, "earth", seed=seed)
    for q in f.to_manifold().decompose():
        if q.bounding_box()[2] < H - 0.05:
            out = out + q
        elif q.volume() > 0.05:
            print("loose piece", round(q.volume(), 2), [round(float(v), 1) for v in q.bounding_box()])
    return out


def measure_height(m):
    """Top of the head above the base top (crest excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/firebird.py",
#  "items": [
#   {"id": "detail:firebird", "name": "Firebird", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/firebird.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["forest", "grassland"],
#     "features": ["apple tree", "crest", "feathered wings", "flame plumes", "golden apples", "long tail"],
#     "gear": ["golden apples", "wicker basket"],
#     "origin": ["slavic"],
#     "pose": ["on an apple bough, wings raised, an apple in one foot, train sweeping to the ground"],
#     "race": ["firebird"],
#     "role": ["omen"],
#     "weapons": ["fire", "talons"]}}
#  ]}
# ///

"""Merfolk Wavebender (Breaker), Medium, 25 mm base: a merfolk mystic reared up on her coiled tail on a reef, calling the sea.
Her right hand is flung up and a breaker rises behind her at the gesture, curling over in foam claws; her left arm is
thrust out, palm first, and a waterspout twists up under it, ready to throw an enemy back.

A second pose beside `merfolk_wavebender.py` (ribbon of water). Sculpted from scratch, not a variant of the Merfolk (`merfolk.py`), who is a warrior with a trident:
- Tail: a scaled tail that drops from the hips, coils once round the reef and lifts a forked, rayed fluke at the
  front; overlapping scales in staggered rows, a rayed dorsal fin, and a pair of fins at the hips.
- Body: scallop-shell top with ribs, pearl necklace, girdle of kelp cord, shells and pearls, armlets, webbed fins on the forearms.
- Head: level stare under stern brows, rayed fin ears, a crown of branching coral with a pearl, and wet locks that the
  wind carries back to her left.
- Water: the breaker is a row of strands over a sheet, each with its own crest, so the grooves follow the flow; the
  waterspout is five strands wound round a swaying core. Both stand on the base and carry themselves.

Base: a rock in a running swell, foam round it, with barnacles, a starfish and a spiral shell.

Engraved HP 97 (2024 Monster Manual Merfolk Wavebender, Medium, CR 6).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np
from scipy.ndimage import gaussian_filter

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Ellipsoid, Field, Func, Noise2, Prim, Sphere, rot_matrix
from detailed.canine import _n
from detailed.siren import _hand
from detailed.thunderbird import _limb, _shard
from detailed.undead import spline

META = {"name": "Merfolk Wavebender (Breaker)", "diam": 25.0, "size": "M", "height": 24.0, "color": (92, 146, 158)}
TAGS = {"category": "monster", "race": "merfolk", "creature_type": "elemental", "role": "caster",
        "weapons": ["water magic"], "gear": ["coral crown", "pearl necklace", "shell top", "armlets"], "armor": "none",
        "features": ["fish tail", "scales", "fin ears", "forearm fins", "fluke", "long hair", "breaking wave", "waterspout"],
        "pose": "reared on a coiled tail, one hand raising a wave, the other thrust out over a waterspout"}
HEAD_TOP = None
ROCKS = ((-0.6, 1.2, 4.6, 2.3, 0, 0), (4.6, 4.4, 2.4, 2.6, -6, 8), (-6.6, -2.2, 2.3, 1.5, 4, -6), (3.4, -5.2, 2.0, 1.3, 8, 5))


class Tri(Prim):
    """Triangle a, b, c thickened to radius r: a web between two fin rays."""

    def __init__(self, a, b, c, r):
        self.v, self.r = [np.asarray(q, float) for q in (a, b, c)], float(r)

    def bbox(self):
        return np.min(self.v, 0) - self.r, np.max(self.v, 0) + self.r

    def __call__(self, X, Y, Z):
        P = np.stack(np.broadcast_arrays(X, Y, Z), -1).astype(float)
        a, b, c = self.v
        n = np.cross(b - a, c - a)
        edge, inside = None, True
        for p, q in ((a, b), (b, c), (c, a)):
            e, w = q - p, P - p
            t = np.clip(w @ e / (e @ e), 0, 1)
            d2 = ((w - t[..., None] * e) ** 2).sum(-1)
            edge = d2 if edge is None else np.minimum(edge, d2)
            inside = inside & (w @ np.cross(n, e) >= 0)
        return np.sqrt(np.where(inside, (P - a) @ n * ((P - a) @ n) / (n @ n), edge)) - self.r


def _fin(roots, tips, r_ray, r_web, scallop=0.78, k=0.05):
    """A rayed fin: rays from roots to tips, webbed; the web's free edge dips between the rays."""
    ops = []
    for i, (a, b) in enumerate(zip(roots, tips)):
        ops.append(("add", _limb([a, (a + b) / 2, b], [r_ray * 1.25, r_ray * 1.05, r_ray], 2), k))
        if i + 1 < len(roots):
            a2, b2 = roots[i + 1], tips[i + 1]
            m = (a + a2) / 2 * (1 - scallop) + (b + b2) / 2 * scallop
            for t in ((a, a2, m), (a, m, a + (b - a) * 0.93), (a2, m, a2 + (b2 - a2) * 0.93)):
                if np.linalg.norm(np.cross(t[1] - t[0], t[2] - t[0])) > 1e-3:
                    ops.append(("add", Tri(*t, r_web), k))
    return ops


def _sea(H, R, seed):
    n1, n2 = Noise2(2.8, seed), Noise2(0.95, seed + 1)

    def fn(X, Y, Z):
        X, Y = np.broadcast_arrays(X, Y)[:2]
        s = (0.35 * X - 0.94 * Y) / 3.0 + 0.35 * n1(X, Y)
        s = s - np.floor(s)
        crest = np.where(s < 0.7, (s / 0.7) ** 2.0, (1 - s) / 0.3) * 0.85
        d = np.min([np.hypot(X - c[0], Y - c[1]) - c[2] for c in ROCKS], axis=0)
        foam = np.exp(-((d - 0.4) / 0.7) ** 2)
        h = 0.3 + crest * (1 - 0.6 * foam) + foam * (0.5 + 0.5 * np.abs(n2(X * 1.3, Y * 1.3))) + 0.1 * n2(X, Y)
        t = np.clip((R - 1.15 - np.hypot(X, Y)) / 1.8, 0, 1)
        h = -0.12 + (h + 0.12) * t * t * (3 - 2 * t)
        return (Z - H - h) * 0.7
    return Func(fn, (-R, -R, H - 0.6), (R, R, H + 2.4))


def _breaker(f, P, fp, rng):
    """The wave: strands side by side on an arc behind her, highest behind the raised hand, each curling over. They
    run down to ripples at both ends, sway, and vary in width, and a sheet of water behind fills between them."""
    n = 21
    crest = []
    for i in range(n):
        q = i / (n - 1)
        a = math.radians(8 + 172 * q)  # from her left, round the back, to her right
        out = np.array([math.cos(a), math.sin(a), 0.0])
        side = np.array([-math.sin(a), math.cos(a), 0.0])
        env = math.exp(-abs((q - 0.66) / 0.33) ** 2.4)
        hgt = 1.3 + 21.3 * env + rng.uniform(-0.7, 0.7) * env
        o = P(0, 0, 0)
        lean = side * (0.05 * hgt)
        sway = side * (0.35 * math.sin(1.7 * i))
        c = 0.125 * hgt + 0.2  # size of the curl
        pts = [o + out * 9.9 + (0, 0, -0.4), o + out * 10.15 + lean * 0.3 + sway + (0, 0, hgt * 0.35), o + out * 9.95 + lean * 0.7 - sway + (0, 0, hgt * 0.7),
               o + out * (9.6 - 0.3 * c) + lean + (0, 0, hgt * 0.92), o + out * (9.4 - 1.1 * c) + lean + (0, 0, hgt),
               o + out * (9.2 - 1.8 * c) + lean + (0, 0, hgt - 0.35 * c), o + out * (9.3 - 2.05 * c) + lean + (0, 0, hgt - 0.9 * c)]
        w = (0.98, 0.72, 0.86, 0.66)[i % 4] * min(1.0, 0.6 + hgt / 16)
        lift = 0.25 * (i % 2)  # alternate strands stand a little proud
        pts = [p + out * lift * min(1, j) for j, p in enumerate(pts)]
        f.add(_limb(pts, [w * 1.25, w * 1.1, w * 1.05, w, w * 0.95, max(0.55, w * 0.8), fp(0.42, 0.55)], 6), k=0.3)
        crest.append([p - out * 0.35 for p in pts[:5]])
        if hgt > 5:  # foam claws off the crest
            for t, l_ in ((4, 1.35), (5, 1.15)):
                for s in ((-1, 1) if t == 5 else (1 if i % 2 else -1,)):
                    p = pts[t]
                    d = _n(-out * 0.8 + side * s * 0.75 + np.array([0, 0, 0.6 if t == 4 else -0.1]))
                    e = p + d * l_ * rng.uniform(0.8, 1.2)
                    f.add(_limb([p, e, e - out * 0.5 + (0, 0, -0.5)], [0.58, 0.47, fp(0.36, 0.54)], 4), k=0.18)
            if i % 3 == 0:  # spray sunk into the back of the crest
                f.add(Sphere(pts[3] + out * 0.6 + (0, 0, 0.4), 0.5), k=0.12)
    for u, v in zip(crest[:-1], crest[1:]):
        for j in range(4):
            for t in ((u[j], v[j], v[j + 1]), (u[j], v[j + 1], u[j + 1])):
                f.add(Tri(*t, fp(0.42, 0.55)), k=0.15)


def _spout(f, path, fp, rng):
    """Waterspout: strands of unequal width and pitch round a swaying core, wide where it leaves the sea, narrow at the
    waist and opening into a splash at the head."""
    C = np.array(spline(path, 10))
    n = len(C)
    tt = np.linspace(0, 1, n)
    rad = 0.62 + 0.85 * (1 - tt) ** 2.2 + 0.75 * tt ** 3
    f.add(_limb(C, rad * 0.98, 1), k=0.35)
    for j, (r, turns, t0, t1) in enumerate(((0.62, 1.5, 0, 1), (0.46, 1.75, 0, 0.94), (0.55, 1.45, 0, 1), (0.42, 1.7, 0.08, 1), (0.5, 1.6, 0, 0.9))):
        pts, k0, k1 = [], int(t0 * (n - 1)), int(t1 * (n - 1))
        for i in range(k0, k1 + 1):
            a = 2 * math.pi * (turns * tt[i] ** 0.8 + j / 5) + 0.3 * math.sin(6 * tt[i] + j)
            pts.append(C[i] + np.array([math.cos(a), math.sin(a), 0]) * rad[i] * 0.95)
        o = _n(pts[-1] - C[k1])
        l_ = rng.uniform(0.8, 1.2)
        pts += [pts[-1] + o * 0.7 * l_ + (0, 0, 0.75), pts[-1] + o * 1.45 * l_ + (0, 0, 0.9), pts[-1] + o * 1.8 * l_ + (0, 0, 0.2)]
        m = len(pts)
        f.add(_limb(pts, [r * 1.15] + [r] * (m - 4) + [r * 0.95, fp(0.42, 0.55), fp(0.36, 0.54)], 2), k=0.22)
    f.sub(Ellipsoid(C[-1] + (0, 0, 1.15), (1.05, 1.05, 1.5)), k=0.3)  # hollow of the splash
    for i in range(8):  # splash thrown up round the foot
        a = 2 * math.pi * i / 8 + rng.uniform(-0.2, 0.2)
        d = np.array([math.cos(a), math.sin(a), 0])
        q = C[0] + d * 1.5
        if math.hypot(*(q + d * 0.9)[:2]) < 10.6:
            f.add(_limb([q, q + d * 0.6 + (0, 0, 1.0), q + d * 1.1 + (0, 0, 1.25)], [0.7, 0.5, fp(0.36, 0.54)], 4), k=0.25)


def _head(g, hc, M, fp, rf):
    L = lambda x, y, z: hc + M @ np.array([x, y, z], float)  # noqa: E731
    E = lambda q, r: Ellipsoid(L(*q), r, M)  # noqa: E731
    ops = [("add", E((0, 0.2, 0.4), (1.28, 1.45, 1.32)), 0.0), ("add", E((0, -0.5, -0.3), (1.02, 1.0, 1.3)), 0.3),
           ("add", E((0, -0.92, -1.42), (0.46, 0.42, 0.34)), 0.35)]
    for sx in (-1, 1):
        ops += [("add", E((sx * 0.64, -1.02, -0.42), (0.42, 0.4, 0.34)), 0.25),
                ("sub", E((sx * 0.5, -1.62, 0.06), (0.43, 0.32, 0.25)), 0.12),
                ("add", E((sx * 0.5, -1.15, 0.05), (0.33, 0.26, 0.22)), 0.02),
                ("add", _limb([L(sx * 0.16, -1.42, 0.1), L(sx * 0.5, -1.47, 0.25), L(sx * 0.9, -1.2, 0.12)], [0.09, 0.1, 0.08], 4), 0.03),  # upper lid
                ("add", _limb([L(sx * 0.15, -1.5, 0.3), L(sx * 0.52, -1.47, 0.5), L(sx * 0.98, -1.1, 0.6)], [0.14, 0.14, 0.1]), 0.07)]  # stern brow
    ops += [("add", _limb([L(0, -1.4, 0.35), L(0, -1.62, -0.05), L(0, -1.84, -0.4)], [0.15, 0.17, 0.2]), 0.1),
            ("add", E((-0.18, -1.6, -0.46), (0.16, 0.2, 0.13)), 0.06), ("add", E((0.18, -1.6, -0.46), (0.16, 0.2, 0.13)), 0.06),
            ("add", E((0, -1.36, -0.88), (0.44, 0.26, 0.15)), 0.06), ("add", E((0, -1.32, -1.1), (0.36, 0.27, 0.16)), 0.05),
            ("sub", _limb([L(-0.45, -1.52, -1.0), L(0, -1.68, -0.98), L(0.45, -1.52, -1.0)], [0.05, 0.07, 0.05], 4), 0.02)]
    # hair: a cap, and locks swept back and to her left by the wind
    ops.append(("add", E((0, 0.45, 0.55), (1.36, 1.36, 1.3)), 0.05))
    r = fp(0.36, 0.5)
    n = fp(11, 8)
    for i in range(n):
        u = -1 + 2 * i / (n - 1)
        a = u * 1.75  # round the head from temple to temple over the back
        x0, y0 = 1.32 * math.sin(a), 0.4 + 1.3 * math.cos(a)
        q = [L(x0 * 0.35, -0.7 + 0.5 * y0, 1.75), L(x0 * 0.85, y0 * 0.7 - 0.1, 1.35), L(x0 * 1.1, y0 * 1.05, 0.3), L(x0 * 1.1, y0 * 1.1 + 0.1, -0.9)]
        s0 = q[-1]
        for m in range(1, 6):
            t = m / 5
            q.append(s0 + np.array([2.2 * t * t + 0.4 * math.sin(5 * t + i * 0.8) - 0.55 * u * t, 0.75 * t + 1.2 * t * t + 0.25 * math.cos(4 * t + i), -4.6 * t + 1.9 * t ** 3 + 0.25 * math.sin(i * 2.1) * t]))
        ops.append(("add", _limb(q, [r * 0.9, r, r * 1.15, r * 1.2, r * 1.25, r * 1.2, r * 1.1, r, rf(0.34)], 5), 0.07))
    c0 = L(0, 1.1, -0.6)
    ops.append(("add", _limb([c0, c0 + (0.2, 0.7, -1.6), c0 + (0.9, 1.3, -2.8), c0 + (2.0, 1.9, -3.2)], [1.0, 0.95, 0.75, 0.5]), 0.15))
    # fin ears
    for sx in (-1, 1):
        roots = [L(sx * 1.15, -0.1 + 0.1 * i, 0.35 - 0.25 * i) for i in range(4)]
        tips = [L(sx * (1.7 + d[0]), d[1], d[2]) for d in ((0.55, 0.3, 1.75), (1.15, 0.55, 0.95), (1.15, 0.65, 0.0), (0.5, 0.5, -0.8))]
        ops += _fin(roots, tips, fp(0.32, 0.5), fp(0.3, 0.5), 0.72)
    # crown of coral
    band = [L(1.5 * math.sin(a), 0.3 - 1.46 * math.cos(a), 1.0 + 0.1 * math.cos(a)) for a in np.linspace(-1.9, 1.9, 13)]
    ops.append(("add", _limb(band, [fp(0.3, 0.36)] * 13, 3), 0.03))
    rr = fp(0.32, 0.5)
    for a, h in ((-1.25, 1.5), (-0.62, 2.1), (0.62, 2.1), (1.25, 1.5)):
        p = L(1.46 * math.sin(a), 0.3 - 1.42 * math.cos(a), 1.05)
        d = M @ _n(np.array([0.45 * math.sin(a), -0.12, 1.0]))
        sd = M @ np.array([math.cos(a), math.sin(a), 0.0])
        ops.append(("add", _limb([p, p + d * h * 0.55 + sd * 0.12, p + d * h], [0.42, rr * 1.1, rr], 4), 0.05))
        for t, s in fp(((0.42, 1), (0.62, -1)), ((0.5, 1 if a > 0 else -1),)):
            b = p + d * h * t
            ops.append(("add", _limb([b, b + sd * s * 0.55 + d * 0.3, b + sd * s * 0.65 + d * 0.8], [rr, rr, rr], 3), 0.05))
    p = L(0, -1.16, 1.15)
    ops += [("add", _limb([p, p + M @ np.array([0, -0.05, 0.75])], [0.42, 0.4], 2), 0.05), ("add", Sphere(p + M @ np.array([0, -0.05, 1.05]), 0.52), 0.03)]
    g.apply_ops(ops)


def build(seed=1143):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rf, fp = config.r_feature, config.fdm_pick
    rng = np.random.default_rng(seed)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-12.6, -12.6, H - 0.6), (12.6, 12.6, H + 28.0), config.vox(fp(0.142, 0.142)))
    for i, (x, y, r, h, lx, ly) in enumerate(ROCKS):
        f.add(_shard((x, y), H, r, h, (lx, ly), seed + 7 * i, sides=5 + i % 3, slope=0.06 if i == 0 else 0.25), k=0.08)
    f.add(_sea(H, R, seed + 90), k=0.12)
    _breaker(f, P, fp, rng)

    # ---- tail
    way = [P(0, 0.2, 14.2), P(0, -0.5, 11.6), P(0.5, -0.9, 8.6), P(1.9, 0.0, 5.6), P(2.0, 2.9, 3.9), P(-1.4, 4.6, 3.5), P(-4.9, 2.7, 3.3),
           P(-6.3, -1.0, 3.0), P(-6.2, -4.4, 3.4), P(-6.4, -6.4, 5.4), P(-6.8, -6.9, 7.6)]
    T = np.array(spline(way, 8))
    tr = np.interp(np.linspace(0, 1, len(T)), np.linspace(0, 1, 11), [1.95, 2.3, 2.3, 2.15, 2.0, 1.8, 1.55, 1.3, 1.05, 0.82, 0.7])
    b = Field((-9.5, -9.5, H - 0.4), (6.0, 8.0, H + 16.5), config.vox(0.15))
    for q in range(0, len(T) - 1, 16):
        e = min(q + 16, len(T) - 1)
        tube = _limb(T[q:e + 1], tr[q:e + 1], 1)
        b.add(tube, k=0.05)
        f.add(tube, k=0.05)
    seglen = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(T, axis=0), axis=1))])
    at = lambda s: np.array([np.interp(s, seglen, T[:, i]) for i in range(3)])  # noqa: E731
    s, row = 0.9, 0
    ref = np.array([1.0, 0, 0])
    total = seglen[-1]
    frames = []
    while s < total - 0.5:
        c, d = at(s), _n(at(min(s + 0.3, total)) - at(s - 0.3))
        ref = _n(ref - d * float(ref @ d))
        v = np.cross(d, ref)
        r = float(np.interp(s, seglen, tr))
        frames.append((s, c, d, r))
        w = max(0.5, 0.36 * r + 0.06)
        m = max(6, int(round(2 * math.pi * r / (1.62 * w))))
        for j in range(m):
            an = 2 * math.pi * (j + 0.5 * (row % 2)) / m
            nr = ref * math.cos(an) + v * math.sin(an)
            y = d * 0.97 + nr * 0.25  # tilted, so each scale's tip stands over the next row
            y = _n(y)
            z = _n(nr - y * float(nr @ y))
            f.add(Ellipsoid(c + nr * (r + 0.02), (w, w * 1.12, fp(0.3, 0.34)), np.stack([np.cross(y, z), y, z], 1)), k=0.04)
        s += w * 1.15
        row += 1
    # dorsal fin along the outside of the coil
    roots, tips = [], []
    for u in np.linspace(0.40, 0.74, 9):
        c, d = at(u * total), _n(at(u * total + 0.3) - at(u * total - 0.3))
        r = float(np.interp(u * total, seglen, tr))
        o = np.array([c[0] + 1.6, c[1] - 0.6, 0])
        nr = _n(_n(o) * 0.35 + np.array([0, 0, 1.0]))
        nr = _n(nr - d * float(nr @ d))
        roots.append(c + nr * r * 0.8)
        tips.append(c + nr * (r + 1.7 * math.sin(math.pi * (u - 0.34) / 0.46)) + d * 0.8)
    f.apply_ops(_fin(roots, tips, fp(0.33, 0.52), fp(0.31, 0.5), 0.8))
    # fins at the hips
    for sx in (-1, 1):
        o = P(sx * 1.9, 0.3, 12.6)
        roots = [o + (0, 0.25 * i, -0.45 * i) for i in range(5)]
        tips = [o + np.array([sx * x, y, z]) for x, y, z in ((2.3, 0.7, 0.3), (2.9, 1.2, -1.0), (2.8, 1.6, -2.4), (2.1, 1.8, -3.6), (1.1, 1.7, -4.4))]
        f.apply_ops(_fin(roots, tips, fp(0.34, 0.52), fp(0.32, 0.5), 0.8))
    # fluke: two rayed lobes
    e = T[-1]
    up = _n(T[-1] - T[-4])
    ac = _n(np.array([0.9, -0.42, 0.0]))
    for sg in (-1, 1):
        roots, tips = [], []
        for j, (an, l_) in enumerate(((8, 2.1), (24, 3.3), (39, 4.5), (54, 5.0), (70, 4.4))):
            an = math.radians(an)
            roots.append(e - up * 0.1 + ac * sg * 0.09 * j)
            tips.append(e + (up * math.cos(an) + ac * sg * math.sin(an)) * l_ + np.array([0.2, 0.42, 0]) * (l_ / 5) ** 2 * 1.6)
        f.apply_ops(_fin(roots, tips, fp(0.36, 0.52), fp(0.33, 0.5), 0.86))
    f.add(Ellipsoid(e, (0.95, 0.8, 0.9)), k=0.2)

    # ---- upper body, in a finer field
    g = Field((-8.0, -9.4, H + 12.6), (8.6, 6.0, H + 29.0), config.vox(fp(0.096, 0.105)))
    dz = 3.2
    ops = [("add", _limb([P(0, 0.2, 13.2), P(0, 0.0, 14.8), P(0, -0.15, 16.2), P(0, -0.3, 17.3), P(0, -0.1, 18.8)], [2.0, 1.62, 1.28, 1.5, 1.35]), 0.0),
           ("add", Ellipsoid(P(0, -0.25, 14.9 + dz), (1.85, 1.3, 1.5)), 0.5),
           ("add", _limb([P(-1.9, 0.05, 19.35), P(0, 0.05, 19.6), P(1.9, 0.05, 19.1)], [0.8, 0.82, 0.8]), 0.5),
           ("sub", _limb([P(0, -1.62, 14.6), P(0, -1.5, 16.4)], [0.12, 0.1], 3), 0.35),
           ("sub", Sphere(P(0, -1.62, 14.9), 0.17), 0.12),
           ("sub", _limb([P(0, 1.55, 14.6), P(0, 1.35, 16.5), P(0, 1.35, 18.6)], [0.14, 0.14, 0.1], 3), 0.35)]
    for sx in (-1, 1):  # scallop shells
        c = P(sx * 0.88, -1.12, 17.75)
        nr = _n(np.array([sx * 0.42, -1.0, 0.08]))
        x = _n(np.cross((0, 0, 1.0), nr))
        z = np.cross(nr, x)
        ops.append(("add", Ellipsoid(c, (0.95, 0.98, 0.78), np.stack([x, z, nr], 1)), 0.12))
        for an in np.radians(fp((-66, -40, -14, 14, 40, 66), (-52, -18, 18, 52))):  # ribs
            q = [c + (x * math.sin(an) * t + z * (math.cos(an) * t - 0.55)) + nr * (0.78 * math.sqrt(max(0.05, 1 - (t * math.sin(an) / 0.95) ** 2 - ((t * math.cos(an) - 0.55) / 0.98) ** 2))) for t in (0.1, 0.6, 1.0, 1.3)]
            ops.append(("add", _limb(q, [0.12, 0.17, 0.2, 0.2], 3), 0.03))
    ops.append(("add", _limb([P(1.7 * math.sin(a), -0.15 - 1.25 * math.cos(a), 17.25) for a in np.linspace(0.75, 2 * math.pi - 0.75, 13)], [0.24] * 13, 2), 0.05))
    hc = P(0.1, -0.7, 22.5)
    HM = rot_matrix(4, -4, 14)
    ops += [("add", _limb([P(0, 0.05, 19.3), P(0, -0.15, 20.3), hc + (0, 0.25, -0.6)], [0.85, 0.74, 0.8]), 0.25)]
    for i in range(11):  # pearls
        a = math.radians(-115 + 23 * i)
        ops.append(("add", Sphere(P(1.02 * math.sin(a), -0.15 - 1.0 * math.cos(a), 20.0 - 0.55 * math.cos(a)), rf(0.36)), 0.04))
    ops.append(("add", Sphere(P(0, -1.35, 18.95), 0.46), 0.05))
    # girdle over the join of skin and scales: a twisted kelp cord, hung with shells and pearls
    ring = lambda t, k: P(k * 2.3 * math.sin(t), -0.02 - k * 2.4 * math.cos(t), 13.95 - 0.1 * math.cos(t))  # noqa: E731
    for j in (0, 1):
        pts = [ring(t, 1 + 0.07 * math.cos(9 * t + j * math.pi)) + (0, 0, 0.2 * math.sin(9 * t + j * math.pi)) for t in np.linspace(0, 2 * math.pi, 73)]
        ops.append(("add", _limb(pts, [0.33, 0.33], 1), 0.08))
    for i in range(10):
        t = 2 * math.pi * i / 10
        q = ring(t, 1.09) - (0, 0, 0.55)
        o = _n(np.array([math.sin(t), -math.cos(t), 0.0]))
        if i % 2 == 0:
            x = np.cross((0, 0, 1.0), o)
            ops.append(("add", Ellipsoid(q - (0, 0, 0.15), (0.62, 0.68, 0.42), np.stack([x, np.array([0, 0, 1.0]), o], 1)), 0.05))
            for an in (-0.5, 0.0, 0.5):
                ops.append(("add", _limb([q + (0, 0, 0.35) + o * 0.3, q + x * math.sin(an) * 0.8 - (0, 0, math.cos(an) * 0.75) + o * 0.15], [0.12, 0.2], 3), 0.03))
        else:
            ops.append(("add", Sphere(q, rf(0.38)), 0.05))
    armR = [P(-2.1, 0.0, 19.2), P(-4.7, -0.5, 20.6), P(-5.3, -1.3, 24.2)]
    armL = [P(2.1, 0.0, 18.95), P(4.0, -1.4, 16.9), P(4.5, -4.7, 17.9)]
    for sx, (sh, el, wr) in ((-1, armR), (1, armL)):
        a = _n(wr - el)
        ops += [("add", _limb([sh, (sh + el) / 2 + (0, -0.1, 0.05), el], [0.9, 0.72, 0.52]), 0.2), ("add", _limb([el, el + (wr - el) * 0.3, el + (wr - el) * 0.7, wr], [0.52, 0.68, 0.48, 0.42]), 0.12)]
        ua = _n(el - sh)
        for c, d, rad in ((sh + (el - sh) * 0.5, ua, 0.74), (el + (wr - el) * 0.86, a, 0.5)):  # armlet, bracelet
            e1 = _n(np.cross(d, (0.2, 0.3, 1.0) if abs(d[2]) < 0.8 else (1.0, 0.2, 0)))
            e2 = np.cross(d, e1)
            ops.append(("add", _limb([c + (e1 * math.cos(t) + e2 * math.sin(t)) * rad for t in np.linspace(0, 2 * math.pi, 13)], [0.22] * 13, 2), 0.03))
        o = _n(np.array([sx * 0.9, 0.5, 0.0]) if sx < 0 else np.array([0.55, 0.3, -0.8]))  # forearm fin
        o = _n(o - a * float(o @ a))
        roots = [el + (wr - el) * t + o * 0.3 for t in (0.08, 0.28, 0.48, 0.68)]
        tips = [el + (wr - el) * t + o * l_ - a * 0.75 for t, l_ in ((0.0, 1.7), (0.2, 2.0), (0.45, 1.7), (0.68, 1.15))]
        ops += _fin(roots, tips, fp(0.32, 0.5), fp(0.3, 0.5), 0.78)
    _hand(ops, armR[2], (-0.05, -0.1, 1.0), (0.45, -0.9, 0.1), (1.0, 0, 0), 0.4, fp(1.25, 1.5), 0.95)
    _hand(ops, armL[2], (0.1, -0.35, 1.0), (0.1, -1.0, -0.3), (-1.0, 0, 0), 0.15, fp(1.2, 1.5), 0.95)
    g.apply_ops(ops)
    _head(g, hc, HM, fp, rf)
    HEAD_TOP = float(hc[2] + 1.8 - H)

    # ---- the waterspout, up to just under the outstretched hand
    _spout(f, [P(6.6, -5.6, 0.3), P(6.9, -5.9, 4.0), P(5.7, -6.3, 8.2), P(5.5, -5.6, 11.6), P(4.8, -5.5, 14.4)], fp, rng)

    # ---- shore life
    ops = []
    c0 = P(1.0, -9.2, 0.75)
    for j in range(5):
        a = 2 * math.pi * j / 5 + 0.3
        d = np.array([math.cos(a), math.sin(a), 0])
        ops.append(("add", _limb([c0 + (0, 0, 0.1), c0 + d * 0.9, c0 + d * 1.7 - (0, 0, 0.2)], [0.6, 0.5, 0.36], 3), 0.12))
    sp = P(-1.9, -6.7, 0.9)  # spiral shell
    ax = _n(np.array([-0.9, -0.25, 0.3]))
    e1 = _n(np.cross(ax, (0, 0, 1.0)))
    e2 = np.cross(ax, e1)
    q = [sp + ax * 2.9 * t + (e1 * math.cos(4 * 2 * math.pi * t) + e2 * math.sin(4 * 2 * math.pi * t)) * 0.62 * (1 - t) for t in np.linspace(0, 1, 41)]
    ops.append(("add", _limb(q, [0.72, 0.52, 0.42, 0.34], 1), 0.03))
    f.apply_ops(ops)
    for i in range(16):  # barnacles on the rock
        a = 2 * math.pi * i / 16 + rng.uniform(-0.15, 0.15)
        d = np.array([math.cos(a), math.sin(a), 0])
        tp = f.surface_point(P(-0.6, 1.2, rng.uniform(1.0, 1.9)), d, t_max=5.4)
        if tp is not None and math.hypot(tp[0], tp[1]) < 8.4:
            f.add(_limb([tp - d * 0.2, tp + d * 0.3], [0.52, 0.4], 2), k=0.04)
            f.sub(Sphere(tp + d * 0.68, 0.24), k=0.03)

    if config.FDM:
        f.d = gaussian_filter(np.clip(f.d, -1.0, 1.0), 0.8) - 0.1
        g.d = gaussian_filter(np.clip(g.d, -1.0, 1.0), 0.5) - 0.05
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 0.4, R_top - 0.2, R - 0.1)).astype(np.float32)
    for q in (f, g):
        q.fill_voids()
        q.d[q.d == 0] = 1e-4
    m = f.to_manifold() + g.to_manifold()
    out = bevel_base(D)
    for q in m.decompose():
        if q.bounding_box()[2] < H - 0.05:
            out = out + q
        elif q.volume() > 0.02:
            print("loose piece", round(q.volume(), 2), [round(float(v), 1) for v in q.bounding_box()])
    return out


def measure_height(m):
    """Top of the head above the base top (crown, hand and wave excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/merfolk_wavebender_breaker.py",
#  "items": [
#   {"id": "detail:merfolk_wavebender_breaker", "name": "Merfolk Wavebender (Breaker)", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/merfolk_wavebender_breaker.jpg", "hp": 97, "armor_class": 14, "challenge": 6.0, "stat_block": "Merfolk Wavebender (Monster Manual 2024)", "engraved": "HP 97",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["cold"],
#     "environment": ["coast", "water"],
#     "features": ["breaking wave", "fin ears", "fish tail", "fluke", "forearm fins", "long hair", "scales", "waterspout"],
#     "gear": ["armlets", "coral crown", "pearl necklace", "shell top"],
#     "pose": ["reared on a coiled tail, one hand raising a wave, the other thrust out over a waterspout"],
#     "race": ["merfolk"],
#     "resistance": ["cold"],
#     "role": ["caster"],
#     "weapons": ["water magic"]}}
#  ]}
# ///

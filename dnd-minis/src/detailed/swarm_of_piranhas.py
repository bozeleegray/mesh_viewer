"""Swarm of Piranhas (#1095), Medium, 25 mm base: a river that boils. A treasure hunter's dugout has gone down by the stern
and its owner with it; all that still shows is an arm, stripped to the bone, holding the stolen idol up out of the water.

- Fish: ten piranhas, each a deep, flat body with a blunt head, an underslung jaw, open mouth with triangular teeth, big
  eyes, gill cover, scales, and rayed fins. Two have bitten into the arm, one into the canoe, one leaps for the idol, one
  comes straight at the viewer, the others break the surface.
- Arm: ulna and radius, wrist, and finger bones closed round a squat gold idol with a stepped headdress.
- Canoe: the hollow prow of a dugout, standing up out of the water, with a keel, carved chevrons and bites out of its rim.
- Water: a churned surface with ripple rings, splash crowns where fish break through, and ropes of water behind the leapers.

The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise2, OpList, Sphere, frame, rot_matrix, smin
from detailed.canine import _n
from detailed.myconid_adult import _poly_table
from detailed.undead import Tube, spline

META = {"name": "Swarm of Piranhas", "diam": 25.0, "size": "M", "height": 26.0, "color": (120, 158, 160)}
TAGS = {"category": "monster", "race": "piranha", "creature_type": "beast", "role": "swarm",
        "weapons": ["bite"], "gear": [], "armor": "none",
        "features": ["swarm", "fins", "teeth", "scales", "water", "splash", "skeletal arm", "idol", "canoe"],
        "pose": "boiling out of the water round a stripped arm that still holds up an idol"}
FIG_TOP = None
UP = np.array([0, 0, 1.0])
SEA = 1.7  # mean water level above the base top

# ---- piranha, in units of a tenth of its length: x forward, y left, z up
PROF_X = [-4.0, -3.3, -2.4, -1.0, 0.7, 2.2, 3.4, 4.2, 4.7, 5.0]
TOP = [0.62, 0.7, 1.2, 2.25, 2.75, 2.45, 1.95, 1.55, 1.22, 0.85]
BOT = [-0.6, -0.65, -1.1, -2.2, -2.9, -2.95, -2.8, -2.65, -2.5, -2.15]
WID = [0.42, 0.5, 0.7, 1.12, 1.42, 1.5, 1.38, 1.15, 0.95, 0.7]
FINS = [[(1.1, 2.2), (0.4, 4.3), (-0.3, 4.4), (-1.6, 3.1), (-2.1, 2.2), (-2.0, 0.9)],
        [(-0.1, -2.0), (-0.8, -4.0), (-1.4, -3.7), (-2.9, -1.6), (-3.1, -0.3), (-1.2, -1.0)],
        [(-3.1, 0.5), (-5.3, 2.9), (-5.9, 2.7), (-5.1, 0.0), (-5.9, -2.7), (-5.3, -2.9), (-3.1, -0.5)]]
MOUTH = [(3.2, -0.6), (5.8, 0.7), (5.8, -1.85)]
BLUNT_TAIL = [(-3.1, 0.6), (-4.9, 2.6), (-5.6, 2.3), (-5.35, 0.0), (-5.6, -2.3), (-4.9, -2.6), (-3.1, -0.6)]  # FDM
_TAB = {}


def _tables(teeth):
    fp_tooth = config.fdm_pick(0.52, 0.3)
    if teeth not in _TAB:
        lo, hi = (-6.6, -4.8), (6.4, 5.2)
        a, u, l_ = (np.array(q) for q in MOUTH)
        jag = [a]
        for edge, sgn in ((u, -1), (l_, 1)):  # triangular teeth along both edges of the gape
            row = []
            d = _n(edge - a)
            nr = np.array([-d[1], d[0]]) * sgn
            for i in range(teeth):
                w = 1.5 / teeth
                t = 0.75 + i * w
                row += [a + d * t, a + d * (t + w * 0.5) + nr * min(fp_tooth, 0.32 * t), a + d * (t + w)]
            row.append(edge)
            jag += row if sgn < 0 else row[::-1]
        _TAB[teeth] = ([_poly_table(q, lo, hi) for q in (FINS[:2] + [BLUNT_TAIL] if config.FDM else FINS)], _poly_table(jag, lo, hi), _poly_table(MOUTH, lo, hi))
    return _TAB[teeth]


def piranha(o, c, fwd, up=(0, 0, 1), s=1.0, bend=0.0, k=0.12):
    """One fish of length 10.5 s with its middle at c. bend: sideways swing of the tail (mm at s = 1)."""
    fp = config.fdm_pick
    c = np.asarray(c, float)
    x = _n(fwd)
    y = _n(np.cross(np.asarray(up, float), x))
    R = np.stack([x, y, np.cross(x, y)], 1)
    fins, jag, plain = _tables(fp(3, 2))
    th = fp(0.9, 1.35) / s
    sc = fp(0.85, 1.25)
    shift = lambda lx: bend * np.clip((1.5 - lx) / 6.5, 0, 1.2) ** 2  # noqa: E731

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        D = (X - c[0], Y - c[1], Z - c[2])
        lx, ly, lz = ((R[0, i] * D[0] + R[1, i] * D[1] + R[2, i] * D[2]) / s for i in range(3))
        ly = ly - shift(lx)
        q = np.clip(lx, -4.0, 5.0)
        t, b, w = (np.interp(q, PROF_X, p) for p in (TOP, BOT, WID))
        m, h = (t + b) / 2, (t - b) / 2
        zz = lz - m
        k0 = np.sqrt((ly / w) ** 2 + (zz / h) ** 2)
        k1 = np.sqrt((ly / w ** 2) ** 2 + (zz / h ** 2) ** 2) + 1e-6
        body = np.maximum(k0 * (k0 - 1) / k1, -np.minimum(w, h))
        ex = np.abs(lx - q)
        body = np.where(ex > 0, np.hypot(np.maximum(body, 0), ex), body)
        # scales behind the gill cover, the cover itself, the lateral line
        side = np.clip((2.0 - lx) / 0.5, 0, 1) * np.clip((lx + 3.7) / 0.6, 0, 1)
        u, v = lx / sc, lz / (0.72 * sc)
        body = body + side * 0.13 * (0.5 - np.sqrt(np.abs(np.sin(math.pi * (u + v)) * np.sin(math.pi * (u - v)))))
        rho = np.hypot(lx - 3.5, lz + 0.35)
        body = body + 0.2 * np.exp(-((rho - 1.6) / 0.17) ** 2) * (lx < 3.2) - 0.07 * np.exp(-((rho - 1.25) / 0.3) ** 2) * (lx < 3.2)
        # mouth: toothed edges at the lips, a plain hollow inside
        gape, open_ = jag(lx, lz), plain(lx, lz)
        if not config.FDM:  # a gap in the middle of the front teeth, and a hollow behind them
            gape = np.minimum(gape, np.maximum(open_, np.maximum(np.abs(ly) - 0.13, 4.0 - lx)))
            gape = np.minimum(gape, np.maximum(np.maximum(open_, np.abs(ly) - (w - 0.8)), lx - 4.2))
        body = np.maximum(body, -gape)
        for i, tab in enumerate(fins):
            ray = np.sin(6.2 * (lx + 0.3 * lz)) if i < 2 else np.sin(17 * np.arctan2(lz, -lx - 1.6))
            rr = fp(0.22, 0.42)  # rounded edges
            fa, fb = tab(lx, lz) - fp(0.08, 0.2) + rr, np.abs(ly) - th / 2 - fp(0.08, 0.05) * ray + rr
            f2 = np.hypot(np.maximum(fa, 0), np.maximum(fb, 0)) + np.minimum(np.maximum(fa, fb), 0) - rr
            body = smin(body, f2, 0.3)
        return body * s * 0.85

    e = 6.3 * s
    o.add(Func(fn, c - e, c + e), k)
    P = lambda *q: c + s * (R @ (np.array(q, float) + [0, float(shift(np.array(q[0], float))), 0]))  # noqa: E731
    for sd in (-1, 1):
        o.add(Sphere(P(3.55, sd * 0.98, 0.62), 0.66 * s), 0.05)
        o.sub(Sphere(P(3.62, sd * 1.75, 0.64), 0.27 * s), 0.03)
        root, tip = P(1.75, sd * 1.25, -1.35), P(0.2, sd * 2.35, -2.0)
        ax = _n(tip - root)
        o.add(Ellipsoid((root + tip) / 2, (1.35 * s, fp(0.42, 0.62), 0.72 * s), np.stack([ax, _n(np.cross(R[:, 2], ax)), _n(np.cross(ax, np.cross(R[:, 2], ax)))], 1)), 0.12)
    return P


def bone(o, pts, r, ends=1.35):
    """Long bone through pts with swollen ends."""
    sp = spline(pts, 5)
    o.add(Tube(sp, [r] * len(sp)), 0.1)
    for q in (pts[0], pts[-1]):
        o.add(Sphere(q, r * ends), 0.25)


def idol(o, c, M, s):
    """Squat idol with folded arms and a stepped headdress; c is the middle of its foot."""
    P = lambda *q: c + M @ (np.array(q, float) * s)  # noqa: E731
    B = lambda q, e, r=0.12: o.add(Box(P(*q), np.array(e) * s, r * s, M), 0.06)  # noqa: E731
    B((0, 0, 0.5), (1.75, 1.35, 0.5))
    B((0, 0, 2.1), (1.4, 1.1, 1.35), 0.4)
    B((0, 0, 4.5), (1.75, 1.3, 1.35), 0.35)
    B((0, 0, 6.05), (2.15, 1.45, 0.4))
    B((0, 0.1, 6.9), (1.55, 1.1, 0.55))
    B((0, 0.1, 7.8), (0.95, 0.8, 0.55))
    for sx in (-1, 1):
        B((sx * 1.95, 0.0, 4.4), (0.4, 0.75, 0.75), 0.25)  # ear discs
        o.sub(Box(P(sx * 0.72, -1.4, 5.0), np.array([0.44, 0.4, 0.27]) * s, 0.08, M @ rot_matrix(0, sx * 12, 0)), 0.04)
        o.add(Tube([P(sx * 1.35, -0.3, 2.9), P(sx * 1.45, -0.95, 2.1), P(sx * 0.35, -1.25, 1.9)], [0.42 * s] * 3), 0.08)
        if not config.FDM:
            o.sub(Box(P(sx * 1.2, -1.5, 6.05), np.array([0.2, 0.3, 0.6]) * s, 0.0, M), 0.03)
    B((0, -1.35, 4.5), (0.3, 0.32, 0.5), 0.15)
    o.sub(Box(P(0, -1.4, 3.7), np.array([0.85, 0.42, 0.25]) * s, 0.06, M), 0.04)
    if not config.FDM:
        o.sub(Box(P(0, -1.5, 6.05), np.array([0.2, 0.3, 0.6]) * s, 0.0, M), 0.03)


def canoe(o, c, axis, open_dir, L, W, wall, seed):
    """Prow of a dugout from c (under water) along axis to its tip; open_dir is the side the hollow faces."""
    ax = _n(axis)
    op = _n(np.asarray(open_dir, float) - ax * (np.asarray(open_dir, float) @ ax))
    sd = np.cross(ax, op)
    n2 = Noise2(1.1, seed)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        D = (X - c[0], Y - c[1], Z - c[2])
        a, u, v = (sum(e[i] * D[i] for i in range(3)) for e in (ax, sd, op))
        t = np.clip(a / L, 0, 1)
        v = v - 2.2 * t ** 3  # the stem sweeps up
        b = W * np.clip(1 - t ** 1.9, 0.13, 1)
        dep = 4.3 * np.clip(1 - 0.72 * t ** 2.2, 0.2, 1)
        # V-shaped section: round at the rim, sharp along the keel
        r = lambda bb, dd: ((np.abs(u / bb) ** 1.25 + np.abs(np.minimum(v, 0) / dd) ** 1.25) ** 0.8 - 1) * np.minimum(bb, dd) * 0.8  # noqa: E731
        hull = r(b, dep) + 0.1 * n2(a * 0.45, u * 1.2 + v)
        zig = np.abs(((np.abs(u) + 0.0) * 0.9 + a) % 2.6 - 1.3)  # chevrons carved over the bow, pointing at the tip
        hull = hull + 0.24 * np.exp(-(zig / 0.24) ** 2) * np.clip((t - 0.5) / 0.03, 0, 1) * np.clip((0.86 - t) / 0.03, 0, 1) * (v < -0.6)
        keel = np.maximum(np.abs(u) - 0.55, np.maximum(-(v + dep + 0.55), v + dep * 0.5))
        hull = smin(hull, keel, 0.3)
        hollow = np.maximum(r(np.maximum(b - wall, 0.05), np.maximum(dep - wall, 0.05)), a - (L - 5.0))
        out = np.maximum(np.maximum(hull, -hollow), v - 0.35)
        return np.maximum(out, a - L) * 0.75

    o.add(Func(fn, np.minimum(c, c + ax * L) - W - 3.0, np.maximum(c, c + ax * L) + W + 3.0), 0.0)
    return lambda t, side, dv=0.0: (c + ax * L * t + sd * side * (W * max(1 - t ** 1.9, 0.13) - wall / 2)
                                    + op * (2.2 * t ** 3 + 0.3 + dv), sd)


def crown(o, x, y, r, n, hgt, rng, z0, lean=(0, 0), gap=None):
    """Ring of splash tongues round a fish that breaks the surface."""
    fp = config.fdm_pick
    for j in range(n):
        a = 2 * math.pi * (j + rng.uniform(-0.25, 0.25)) / n
        if gap is not None and math.cos(a - gap) > 0.75:
            continue
        d = np.array([math.cos(a), math.sin(a), 0.0])
        hh = hgt * rng.uniform(0.6, 1.15)
        p = np.array([x, y, z0]) + d * r
        q = p + d * 0.5 + UP * hh * 0.6 + np.array([*lean, 0]) * 0.4
        t = p + d * 1.35 + UP * hh + np.array([*lean, 0])
        lim = config_R - 0.75
        for v in (p, q, t):
            v[:2] *= min(1.0, lim / np.hypot(v[0], v[1]))
        o.add(Tube(spline([p - UP * 0.8, q, t], 4), np.linspace(1.05, fp(0.46, 0.62), 9).tolist()), 0.45)
        o.add(Sphere(t, fp(0.58, 0.74)), 0.15)


config_R = 12.5


def build(seed=1095):
    global FIG_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp = config.fdm_pick
    rng = np.random.default_rng(seed)
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R - 0.3, -R - 0.3, H - 0.7), (R + 0.3, R + 0.3, H + 33.0), config.vox(0.13))

    # ---- fish: middle, heading, up, scale, tail swing
    arm = [V(1.6, 1.6, -1.0), V(1.0, 0.8, 7.0), V(0.3, -0.2, 14.6)]
    fish = {
        "front": (V(-0.6, -7.0, 5.6), (-0.12, -0.72, 0.75), (0.15, 0.8, 0.7), 1.08, 0.9),
        "left": (V(7.0, -3.2, 5.6), (0.42, -0.35, 0.9), (0.75, -0.5, -0.4), 1.0, -1.2),
        "right": (V(-7.4, -2.6, 6.2), (-0.35, -0.3, 0.92), (-0.8, -0.45, -0.4), 1.0, 1.2),
        "arm_l": (V(4.9, -0.6, 11.6), (-0.93, 0.10, -0.10), (0.05, -0.2, 1.0), 0.88, 1.6),
        "arm_r": (V(-3.4, -1.5, 14.6), (0.80, 0.22, -0.02), (0.3, -0.15, 1.0), 0.88, -1.6),
        "idol": (V(6.2, 1.8, 20.8), (-0.78, -0.48, 0.40), (0.35, 0.0, 0.95), 0.95, 1.4),
        "canoe": (V(-7.6, 3.3, 13.2), (0.64, 0.60, 0.25), (-0.2, 0.0, 1.0), 0.9, 1.2),
        "back": (V(6.2, 7.2, 4.6), (0.3, 0.45, 0.85), (0.5, 0.65, -0.5), 0.92, 1.0),
        "fin_l": (V(3.6, -9.3, 0.6), (0.9, 0.25, 0.12), (0.0, -0.1, 1.0), 0.72, 0.8),
        "fin_r": (V(-5.3, -8.2, 0.8), (-0.9, 0.32, 0.1), (0.0, -0.1, 1.0), 0.7, 0.8),
    }

    # ---- water
    n2, n3 = Noise2(3.0, seed), Noise2(1.2, seed + 1)
    rings = [(fish[q][0][0], fish[q][0][1] + (1.5 if q == "front" else 0.0)) for q in ("front", "left", "right", "back")]

    def water(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[:, :, 0], Y[:, :, 0]
        r = np.hypot(x, y)
        h = SEA + 0.3 * n2(x, y) + 0.14 * n3(x, y) + 0.9 * np.exp(-(r / 5.5) ** 2)
        for cx, cy in rings:
            q = np.hypot(x - cx, y - cy)
            h = h + 0.3 * np.cos(2.6 * (q - 2.4)) * np.exp(-((q - 2.4) / 2.6) ** 2)
        h = h - 1.2 * np.clip((r - R_top + 1.3) / 1.3, 0, 1) ** 2
        return np.maximum((Z - H - h[:, :, None]) * 0.8, r[:, :, None] - R_top + 0.05)

    o = OpList()
    o.add(Func(water, (-R_top, -R_top, H - 0.7), (R_top, R_top, H + 3.6)), 0.0)

    # ---- canoe behind
    cc = V(-1.6, 4.4, -2.0)
    rim = canoe(o, cc, (-0.24, 0.17, 1.0), (0.12, -1.0, 0.1), 24.5, 4.8, fp(1.6, 2.1), seed)
    for t, sd, r in ((0.42, 1, 1.0), (0.50, 1, 0.8), (0.66, 1, 0.85), (0.36, -1, 0.9), (0.78, -1, 0.7)):
        q, across = rim(t, sd, 0.5)
        o.sub(Cone(q - across * 2.0, q + across * 2.0, r), 0.05)
    f.apply_ops(o.ops)

    # ---- arm and idol
    o = OpList()
    rb = fp(0.62, 0.78)
    side = np.array([0.95, -0.1, 0.1])
    wrist = arm[-1]
    bone(o, [arm[0] + side * 0.4, arm[1] + side * 1.2, wrist + side * 0.75], rb)
    bone(o, [arm[0] - side * 0.4, arm[1] - side * 0.95, wrist - side * 0.7], rb)
    M = rot_matrix(8, -7, 10)
    foot = wrist + V(-0.35, -0.9, 3.0) - V(0, 0, 0)
    for q, r in (((0.75, 0, 0.7), 0.85), ((-0.7, 0, 0.7), 0.85), ((0.0, -0.1, 1.4), 0.95)):  # wrist bones
        o.add(Sphere(wrist + np.array(q), r), 0.15)
    idol(o, foot, M, 0.98)
    P = lambda *q: foot + M @ np.array(q, float)  # noqa: E731
    rf = fp(0.52, 0.72)
    palm = wrist + UP * 1.6
    for i, zz in enumerate((3.4, 2.45, 1.5)):  # fingers come round its right side to the front
        kn = P(-2.3 - 0.1 * i, 0.5, zz - 0.1)
        o.add(Tube(spline([palm + np.array([-0.3, 0.3, 0]), P(-1.9, 1.5, zz * 0.5 - 0.3), kn], 4), [rf * 1.05] * 9), 0.12)
        mid, tip = P(-1.95, -1.6, zz), P(-0.35, -1.95, zz - 0.15)
        for a, b in ((kn, mid), (mid, tip)):
            o.add(Cone(a, b, rf, rf * 0.92), 0.06)
            o.add(Sphere(a, rf * 1.32), 0.1)
        o.add(Sphere(tip, rf * 1.12), 0.1)
    kn, mid, tip = P(2.0, 0.6, 0.5), P(2.1, -1.1, 1.7), P(1.1, -1.9, 2.6)  # thumb
    for a, b in ((palm + np.array([0.3, 0, 0]), kn), (kn, mid), (mid, tip)):
        o.add(Cone(a, b, rf * 1.05, rf), 0.08)
        o.add(Sphere(b, rf * 1.3), 0.1)
    # rag of a sleeve round the elbow
    for j in range(7):
        a = 2 * math.pi * j / 7
        d = np.array([math.cos(a), math.sin(a), 0])
        b = np.array([1.35, 1.3, H + 1.6])
        o.add(Tube([b + d * 1.7, b + d * 1.95 + UP * 1.7, b + d * (2.3 + 0.4 * (j % 2)) + UP * (2.5 + 0.9 * (j % 3))], [0.95, 0.75, fp(0.5, 0.65)]), 0.4)

    # ---- fish
    tail = {}
    for name, (c, d, u, s, bend) in fish.items():
        tail[name] = piranha(o, c, d, u, s, bend)(-4.6, 0, 0)

    # ---- ropes of water behind the leapers
    def rope(a, via, end, r0, r1):
        sp = spline([a, *via, end], 6)
        n = len(sp)
        o.add(Tube(sp, np.linspace(r0, r1, n).tolist()), 0.35)
        for ph in (0, math.pi):
            pts = []
            for i in range(1, n - 1):
                e1, e2, _ = frame(sp[i + 1] - sp[i - 1], up=(0.2, 1, 0.1))
                w = ph + 0.55 * i
                pts.append(sp[i] + (np.interp(i, [0, n], [r0, r1]) * 0.85) * (e1 * math.cos(w) + e2 * math.sin(w)))
            o.add(Tube(pts, [fp(0.42, 0.55)] * len(pts)), 0.25)

    rope(tail["idol"], [V(9.9, 3.6, 13.0), V(9.0, 3.4, 6.5)], V(7.6, 3.0, 0.8), fp(0.75, 0.9), 1.7)
    rope(tail["canoe"], [V(-10.6, 0.8, 7.5)], V(-9.2, 1.0, 0.8), fp(0.75, 0.9), 1.6)

    # ---- splashes
    for q, r, n, hg, ln in (("front", 2.4, 9, 2.6, (0, 0)), ("left", 2.3, 9, 2.8, (0.3, 0)), ("right", 2.3, 9, 2.8, (-0.3, 0)), ("back", 2.2, 8, 2.6, (0.2, 0.2))):
        c, d = fish[q][0], _n(fish[q][1])
        e = c - d * (c[2] - H - SEA) / max(d[2], 0.3)
        crown(o, e[0], e[1], r, n, hg, rng, H + SEA, ln, gap=math.atan2(d[1], d[0]))
    f.apply_ops(o.ops)

    if config.FDM:
        f.d -= 0.06  # everything grows a little
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    rq = np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.05) - 0.85 * np.clip((Zg - H - 0.4) / 1.5, 0, 1)
    f.d = np.maximum(f.d, np.broadcast_to(rq, f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    print("voids filled", f.fill_voids())
    zz = np.nonzero((f.d < 0).any(axis=(0, 1)))[0]
    FIG_TOP = float(f.lo[2] + f.h * zz[-1] - H)
    base, _ = textured_base(D, "rocky", seed=seed)
    parts = sorted((base + f.to_manifold()).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only sub-millimetre crumbs may be dropped
        if q.volume() > 0.05:
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3 at {q.bounding_box()}")
    return parts[0]


def measure_height(m):
    """Highest point above the base top."""
    return FIG_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/swarm_of_piranhas.py",
#  "items": [
#   {"id": "detail:swarm_of_piranhas", "name": "Swarm of Piranhas", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/swarm_of_piranhas.jpg", "hp": 28, "armor_class": 13, "challenge": 1.0, "stat_block": "Swarm of Piranhas (SRD 5.2)", "engraved": "HP 28",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["jungle", "swamp", "water"],
#     "features": ["canoe", "fins", "idol", "scales", "skeletal arm", "splash", "swarm", "teeth", "water"],
#     "pose": ["boiling out of the water round a stripped arm that still holds up an idol"],
#     "race": ["piranha"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["swarm"],
#     "weapons": ["bite"]}}
#  ]}
# ///

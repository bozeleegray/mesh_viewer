"""Displacer Beast, Large, 50 mm base: the six-legged hunting cat of the Feywild, never quite where it seems to be.

It has stepped up onto a fallen trunk, head low between its shoulder blades and jaws open. One tentacle is drawn up
over its back to strike, the other reaches out to its left. The arrows in the wood hit the place where it seemed
to stand; the archer's quiver lies spilled in front of the trunk.

- Body: long and gaunt, on six legs: forelegs and a second pair behind them, each with its own shoulder blade, triceps
  and forearm, and coiled hind legs. Ribs, spine knobs and a tucked belly show under a short, sleek coat.
- Tentacles (`_tentacle`): muscular, ringed on the underside, growing out of the shoulders, each ending in a
  leaf-shaped pad with a hooked rim and two rows of horny spikes on its gripping face.
- Head: the big-cat snarl (`lion.head_ops`) with long pointed ears laid flat.

Base (earth): a mossy trunk with furrowed bark, growth rings and a hollow at its broken ends, bracket fungus, a
part of a fairy ring of toadstools, stones, arrows and a quiver.

No SRD stat block: the base carries the name only. The sculpt is an original design.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix, smax
from detailed import lion
from detailed.bodyfur import LockFur, limb_regions
from detailed.canine import FlatCone, _basis, _n, _tip, fur_pass, paw_ops
from detailed.undead import Tube, spline

META = {"name": "Displacer Beast", "diam": 50.0, "size": "L", "height": 24.0, "color": (122, 116, 172)}
TAGS = {"category": "monster", "race": "displacer beast", "creature_type": "monstrosity", "role": "predator",
        "weapons": ["tentacles", "bite", "claws"], "gear": [], "armor": "none",
        "features": ["six legs", "shoulder tentacles", "spiked pads", "displacement", "fallen trunk", "toadstools"],
        "pose": "stepping onto a fallen trunk, tentacles raised"}
TOP = None
LOG_A, LOG_B = np.array([-17.6, -7.4, 2.9]), np.array([17.2, -11.6, 2.5])  # trunk axis, above the base top
LOG_R = 3.5


def _limb(pts, rs, n=5):
    Q = np.array(spline(pts, n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


def _trunk(a, b, r, seed):
    """Fallen trunk: bark ridges along the grain, ends broken off, hollow, with growth rings."""
    ax = _n(b - a)
    v = _n(np.array([0, 0, 1.0]) - ax * ax[2])
    u = np.cross(v, ax)
    L = float(np.linalg.norm(b - a))
    n1, n2, n3 = Noise3(3.2, seed), Noise3(0.8, seed + 1), Noise3(1.1, seed + 2)
    amp = config.fdm_pick(0.34, 0.26)

    def fn(X, Y, Z):
        d = [X - a[0], Y - a[1], Z - a[2]]
        t, p, q = (e[0] * d[0] + e[1] * d[1] + e[2] * d[2] for e in (ax, u, v))
        rr, th = np.sqrt(p * p + q * q), np.arctan2(q, p)
        w = n1(X, Y, Z)
        ridge = np.abs(np.sin(6.5 * th + 0.28 * t + 1.7 * w))  # 13 furrows, wandering with the grain
        plate = np.clip(np.abs(np.sin(0.85 * t + 2.5 * w + 2.0 * np.sin(3 * th))) / 0.2, 0, 1)
        side = rr - (r + 0.35 * w - 0.5 * t / L - amp * (1 - np.minimum(ridge / 0.55, plate)))
        jag = 0.9 * n3(p * 1.0, q * 1.0, 0 * t + 3.0)
        rings = 0.14 * np.cos(2 * np.pi * rr / 0.95)
        end = np.abs(t - L / 2) - (L / 2 + jag + rings)
        core = np.maximum(rr - 1.35 - 0.3 * w, (L / 2 - 3.5) - np.abs(t - L / 2))
        return smax(smax(side, end, 0.25), -core, 0.2) * 0.7 + 0.04 * n2(X, Y, Z)
    e = r + 1.8
    return Func(fn, np.minimum(a, b) - e, np.maximum(a, b) + e)


def _toadstool(g, p, h, r, lean, seed):
    top = p + np.array([lean[0], lean[1], h])
    rs = config.r_haft(0.3 * r + 0.12)
    g.add(_limb([p - (0, 0, 0.4), p + (top - p) * 0.5 + (0.1, 0, 0), top], [rs * 1.35, rs, rs], 3), k=0.15)
    M = _basis(_n(np.array([lean[0], lean[1], h * 1.6])), (0, 1, 0))
    g.add(Ellipsoid(top, (r, r, r * 0.62), M), k=0.1)
    g.sub(Ellipsoid(top - M[:, 2] * r * 0.62, (r * 0.86, r * 0.86, r * 0.4), M), k=0.08)
    g.add(_limb([p, top], [rs * 1.1, rs], 2), k=0.12)
    for j in range(5):  # warts
        a = 2.4 * j + seed
        n = M @ _n(np.array([math.cos(a) * 0.65, math.sin(a) * 0.65, 0.8 if j else 5.0]))
        o = M.T @ n
        t = 1 / math.sqrt((o[0] / r) ** 2 + (o[1] / r) ** 2 + (o[2] / (0.62 * r)) ** 2)
        g.add(Sphere(top + n * t, 0.17 * r + 0.06), k=0.06)


def _arrow(g, p, d, ln):
    """Arrow stuck at p, its shaft running back along d, with three vanes."""
    d = _n(d)
    r = config.r_haft(0.4)
    g.add(Tube([p - d * 1.6, p + d * ln], [r, r]), k=0.05)
    u = _n(np.cross(d, (0.2, 0.1, 1.0)))
    v = np.cross(d, u)
    t = config.fdm_pick(0.62, 1.05)
    for j in range(3):
        a = 2 * math.pi * j / 3 + 0.5
        o = u * math.cos(a) + v * math.sin(a)
        g.add(FlatCone(p + d * (ln - 2.7) + o * 0.35, p + d * (ln - 0.5) + o * 0.7, 0.35, 0.6, t, side=o, rr=0.15), k=0.05)
    g.add(Sphere(p + d * ln, r * 1.15), k=0.04)


def _terrain(H, R_top, seed):
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    up = np.array([0, 0, H])
    rng = np.random.default_rng(seed)
    g = Field((-R_top, -R_top, H - 0.6), (R_top, R_top, H + 15.0), config.vox(0.14))
    a, b = LOG_A + up, LOG_B + up
    ax = _n(b - a)
    g.add(_trunk(a, b, LOG_R, seed))
    # a branch stub and the root of another
    g.add(_limb([a + ax * 6.5 + (0, 1.6, 1.5), a + ax * 5.6 + (0, 3.6, 3.6), a + ax * 4.4 + (0, 4.3, 6.2)], [1.4, 1.0, 0.75]), k=0.7)
    g.add(_limb([b - ax * 5.0 + (0, -1.8, 0.6), b - ax * 4.2 + (0, -4.2, 1.4), b - ax * 3.0 + (0, -5.8, 0.6)], [1.3, 0.9, 0.7]), k=0.7)
    # moss cushions over the back of the trunk
    mn = Noise3(0.55, seed + 9)
    for t, dy, s in ((10.5, 1.9, 1.9), (13.6, 2.4, 1.4), (23.4, 1.6, 1.7), (30.5, 0.4, 1.6), (3.0, -0.6, 1.4)):
        c = a + ax * t + np.array([0, dy, math.sqrt(LOG_R ** 2 - dy ** 2) - 0.45])
        e = Ellipsoid(c, (s * 1.3, s * 0.9, 0.75), rot_matrix(-math.degrees(math.asin(dy / LOG_R)), 0, 0))
        lo, hi = e.bbox()
        g.add(Func(lambda X, Y, Z, e=e: (e(X, Y, Z) - 0.18 * mn(X, Y, Z)) * 0.85, lo - 0.3, hi + 0.3), k=0.25)
    # bracket fungus on the front of the trunk
    for t, z, r in ((9.0, 1.3, 1.7), (10.8, 0.2, 1.3), (7.6, -0.2, 1.2), (20.6, 1.0, 1.5), (22.0, -0.2, 1.15)):
        c = a + ax * t + np.array([0, -math.sqrt(LOG_R ** 2 - z ** 2) + 0.35, z])
        g.add(Ellipsoid(c, (r, r * 0.95, 0.55), rot_matrix(-8, 0, 0)), k=0.12)
        g.add(Ellipsoid(c + (0, 0.35, 0.36), (r * 0.62, r * 0.6, 0.4), rot_matrix(-8, 0, 0)), k=0.06)
    # stones
    sn = Noise3(1.1, seed + 5)
    for x, y, s in ((15.8, 6.5, 2.3), (18.6, 3.4, 1.3), (-17.8, 3.8, 1.7), (9.6, 18.6, 1.6), (-4.4, 20.4, 1.1), (13.0, 14.8, 0.9), (-8.0, -19.0, 1.2)):
        e = Ellipsoid(P(x, y, 0.15 * s), (s, s * 0.8, s * 0.7), rot_matrix(*rng.uniform(-18, 18, 2), rng.uniform(0, 180)))
        lo, hi = e.bbox()
        g.add(Func(lambda X, Y, Z, e=e: (e(X, Y, Z) + 0.3 * np.abs(sn(X, Y, Z))) * 0.85, lo, hi), k=0.1)
    # part of a fairy ring round the left hind quarter
    for j, q in enumerate(np.linspace(-0.5, 1.75, 8)):
        rr = 16.0 + 0.7 * math.sin(3.1 * j)
        x, y = 3.0 + rr * math.cos(q), 3.0 + rr * math.sin(q)
        if math.hypot(x, y) > 20.6:
            x, y = np.array([x, y]) * 20.6 / math.hypot(x, y)
        s = (1.0, 1.35, 0.85, 1.5, 1.05, 1.3, 0.9, 1.2)[j]
        _toadstool(g, P(x, y, 0.15), 1.5 * s + 0.6, 1.15 * s, (0.25 * math.cos(2 * j), 0.25 * math.sin(2 * j)), j)
    # arrows that hit where it was not, and the quiver
    _arrow(g, a + ax * 8.6 + (0, -2.4, 2.4), (-0.25, -0.75, 0.62), 7.6)
    _arrow(g, a + ax * 26.4 + (0, -2.0, 2.7), (-0.1, -0.62, 0.8), 7.2)
    _arrow(g, P(-9.4, 9.8, 0.4), (-0.3, -0.28, 0.9), 7.6)
    q0, qd = P(-3.4, -20.3, 1.45), _n(np.array([1.0, 0.13, 0.0]))
    q1 = q0 + qd * 7.6
    g.add(_drum(q0, q1, 1.4, 1.7), k=0.05)
    for t, w in ((-0.1, 0.8), (3.4, 0.7), (6.9, 0.8)):  # leather bands
        g.add(_drum(q0 + qd * t, q0 + qd * (t + w), 1.64 + 0.04 * t, 1.64 + 0.04 * (t + w), 0.12), k=0.04)
    g.sub(_drum(q1 - qd * 1.8, q1 + qd * 1.0, 0.9, 0.95), k=0.06)
    g.add(_limb([q0 + qd * 0.8 + (0, 1.2, 0.2), q0 + qd * 3.0 + (0, 2.6, -0.9), q0 + qd * 5.2 + (0, 2.6, -0.9), q0 + qd * 7.4 + (0, 1.3, 0.1)], [config.r_haft(0.42)] * 4), k=0.1)
    for (x, y), an in (((6.4, -19.6), 0.25), ((6.6, -20.4), -0.12), ((13.6, -16.0), 0.75)):  # spilled arrows
        d = np.array([math.cos(an), math.sin(an), 0.0])
        g.add(Tube([P(x, y, 0.55) - d * 2.0, P(x, y, 0.45) + d * 4.4], [config.r_haft(0.4)] * 2), k=0.05)
        side = np.cross(d, (0, 0, 1.0))
        for sg in (-1, 1):
            g.add(FlatCone(P(x, y, 0.45) + d * 2.2 + side * sg * 0.4, P(x, y, 0.45) + d * 4.0 + side * sg * 0.75, 0.35, 0.5, config.fdm_pick(0.7, 1.0), side=side, rr=0.15), k=0.05)
    X, Y, Z = g.grid()
    g.d = np.maximum(g.d, np.maximum((H - 0.5) - np.broadcast_to(Z, g.d.shape), np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3))).astype(np.float32)
    return g


def _drum(a, b, r0, r1, rr=0.18):
    """Flat-ended tapered cylinder from a to b with rounded edges."""
    d, L = _n(b - a), float(np.linalg.norm(b - a))

    def fn(X, Y, Z):
        q = [X - a[0], Y - a[1], Z - a[2]]
        t = d[0] * q[0] + d[1] * q[1] + d[2] * q[2]
        rad = np.sqrt(np.maximum(q[0] ** 2 + q[1] ** 2 + q[2] ** 2 - t * t, 0))
        return smax(rad - (r0 + (r1 - r0) * np.clip(t / L, 0, 1)), np.abs(t - L / 2) - L / 2, rr)
    e = max(r0, r1) + 0.2
    return Func(fn, np.minimum(a, b) - e, np.maximum(a, b) + e)


def _tentacle(f, pts, grip, r0, r1):
    """Tentacle along pts; its gripping side faces `grip` at the pad. Added to the field f."""
    Q = np.array(spline(pts, 10))
    seg = np.linalg.norm(np.diff(Q, axis=0), axis=1)
    s = np.concatenate([[0], np.cumsum(seg)])
    q = s / s[-1]
    f.add(Tube(Q, r0 * (1 - q) ** 1.6 + r1, exact=True), k=0.9)
    T = np.gradient(Q, axis=0)
    # rings on the underside: shallow grooves carried across the gripping side only
    n = int(s[-1] / 1.25)
    for i in range(3, n):
        x = i * 1.25
        c = np.array([np.interp(x, s, Q[:, j]) for j in range(3)])
        t = _n(np.array([np.interp(x, s, T[:, j]) for j in range(3)]))
        g = _n(np.asarray(grip, float) - t * (np.asarray(grip, float) @ t))
        w = np.cross(t, g)
        r = r0 * (1 - x / s[-1]) ** 1.6 + r1
        arc = [c + (g * math.cos(a) + w * math.sin(a)) * (r + 0.1) for a in np.linspace(-1.5, 1.5, 9)]
        f.sub(Tube(arc, [0.2 * math.cos(a * 0.8) + 0.05 for a in np.linspace(-1.5, 1.5, 9)]), k=0.16)
    # pad
    d = _n(Q[-1] - Q[-4])
    g = _n(np.asarray(grip, float) - d * (np.asarray(grip, float) @ d))
    M = np.stack([np.cross(d, g), d, np.cross(np.cross(d, g), d)], 1)  # across, along, grip side
    e = Q[-1]
    L = lambda a, b, c: e + M @ np.array([a, b, c], float)  # noqa: E731
    ln, wd = 4.3, 2.25

    def leaf(X, Y, Z):
        D = [X - e[0], Y - e[1], Z - e[2]]
        a, b, c = (M[0, i] * D[0] + M[1, i] * D[1] + M[2, i] * D[2] for i in range(3))
        u = np.clip((b + 0.6) / (2 * ln), 0, 1)
        half = wd * np.sin(np.pi * u ** 0.75) ** 0.8 + 0.15
        cc = c - 0.055 * a * a - 0.012 * (b - 2.0) ** 2  # cupped to the grip side
        plan = np.maximum(np.abs(a) - half, np.abs(b + 0.6 - ln) - ln)
        th = config.fdm_pick(0.7, 0.74) + 0.42 * np.exp(-(a / 0.7) ** 2) * (cc < 0)
        return smax(plan, np.abs(cc) - th, 0.5) * 0.75
    f.add(Func(leaf, e - ln * 2.3, e + ln * 2.3), k=0.45)
    rs, tp = config.r_feature(0.48), _tip(0.24)
    for j in range(5):  # two rows of spikes on the gripping face
        b = 0.9 + 1.25 * j
        hw = wd * math.sin(math.pi * ((b + 0.6) / (2 * ln)) ** 0.75) ** 0.8
        for sg in (-1, 1):
            a = sg * hw * 0.42
            z = 0.055 * a * a + 0.012 * (b - 2.0) ** 2 + 0.3
            f.add(Cone(L(a, b, z), L(a * 1.15, b - 0.45, z + 1.65), rs * 1.15, tp), k=0.12)
            if j < 4:  # hooks along the rim
                a, b2 = sg * (hw - 0.1), b + 0.5
                z = 0.055 * a * a
                f.add(Cone(L(a, b2, z), L(a + sg * 1.15, b2 - 0.5, z + 0.75), rs * 1.1, tp), k=0.12)
    f.add(Cone(L(0, 2 * ln - 1.3, 0.3), L(0, 2 * ln + 0.6, 1.3), rs * 1.3, tp), k=0.15)  # end hook


def build(seed=1122):
    global TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    land = _terrain(H, R_top, seed)

    def ground(x, y):
        q = land.surface_point(P(x, y, 0.3), (0, 0, 1), t_max=8.0)
        return (q[2] - H if q is not None else 0.3) - 0.12
    f = Field((-18.5, -24.0, H - 0.1), (19.5, 23.0, H + 40.0), config.vox(config.fdm_pick(0.15, 0.16)))
    # ---- trunk: hips low, shoulders high, belly tucked up
    back = [P(0, 13.0, 14.6), P(0, 9.0, 15.6), P(0, 3.6, 15.4), P(0, -1.0, 16.2), P(0, -5.4, 17.8), P(0.4, -9.0, 18.4), P(1.1, -11.6, 18.6)]
    ops = [("add", _limb(back, [2.5, 2.9, 2.5, 2.9, 3.0, 2.5, 2.2], 4), 0.0),
           ("add", Ellipsoid(P(0, -1.6, 14.7), (3.1, 6.6, 3.7), rot_matrix(-13, 0, 0)), 1.3),  # rib cage
           ("add", Ellipsoid(P(0, -7.2, 15.6), (2.6, 2.4, 3.3), rot_matrix(-15, 0, 0)), 1.2),  # chest
           ("add", Ellipsoid(P(0, 10.6, 14.8), (2.9, 3.2, 2.9)), 1.2)]
    paws, segs = [], []
    # ---- two pairs of forelegs
    for sx, wx, wy, y0, z0, e_dy in ((-1, -3.5, -9.2, -6.2, 17.0, 3.4), (1, 3.9, -11.2, -6.6, 17.0, 3.8),
                                     (-1, -4.1, -2.4, 0.4, 14.6, 2.4), (1, 4.0, 1.6, 0.8, 14.6, 1.4)):
        gz = ground(wx, wy - 1.0)
        sh, wr = P(sx * 2.6, y0, z0 - 0.6), P(wx, wy + 0.6, gz + 2.4)
        el = P(sx * 3.5, max(y0 + 1.2, wy + e_dy), gz + 2.4 + 0.52 * (z0 - gz - 2.4))
        pw, v = P(wx, wy, gz + 0.95), _n(wr - el)
        ops += [("add", Ellipsoid(P(sx * 2.25, y0 + 1.1, z0 + 0.9), (1.1, 2.0, 3.2), rot_matrix(-28, sx * 9, 0)), 0.9),  # blade
                ("add", Ellipsoid(P(sx * 2.8, y0 - 0.4, z0 - 1.6), (1.35, 1.8, 2.5), rot_matrix(18, 0, 0)), 0.7),  # upper arm
                ("add", Ellipsoid((sh + el) / 2 + (sx * 0.1, 0.9, 0.3), (1.15, 1.4, 2.5), _basis(sh - el, (0, 1, 0))), 0.6),  # triceps
                ("add", _limb([sh, el], [1.8, 1.25], 2), 0.6), ("add", Sphere(el + (0, 0.6, 0.15), 0.85), 0.5),
                ("add", _limb([el, el + (wr - el) * 0.35, wr], [1.3, 1.35, 0.95], 3), 0.5),
                ("add", Ellipsoid(el + v * 1.8 + (0, -0.25, 0), (1.15, 1.2, 2.1), _basis(v, (0, -1, 0))), 0.5),
                ("add", _limb([wr, pw], [1.0, 1.0], 2), 0.35)]
        paws.append((P(wx, wy - 0.3, gz - 0.12), True, sx, 1.75))
        segs += [(sh, el, 1.9), (el, wr, 1.5)]
    # ---- hind legs
    for sx, wx, wy in ((-1, -3.6, 9.0), (1, 3.9, 12.6)):
        gz = ground(wx, wy - 0.6)
        hp, st = P(sx * 2.1, 10.8, 14.6), P(sx * 3.4, wy - 3.6, gz + 8.0)
        hk, pw = P(wx, wy + 2.7, gz + 4.7), P(wx, wy + 0.6, gz + 0.95)
        ops += [("add", Ellipsoid((hp + st) / 2 + (sx * 0.2, 0.7, 0.6), (1.7, 3.1, 3.7), rot_matrix(28, 0, 0)), 0.9),  # thigh
                ("add", _limb([hp, st], [2.4, 1.5], 2), 0.7), ("add", Sphere(st + (0, -0.3, 0), 1.15), 0.5),
                ("add", _limb([st, st + (hk - st) * 0.35, hk], [1.45, 1.35, 0.8], 3), 0.5),
                ("add", _limb([st + (hk - st) * 0.35 + (0, 0.9, 0.6), hk + (0, 0.6, 0.35)], [0.7, 0.5], 2), 0.45),  # tendon
                ("add", Sphere(hk + (0, 0.45, 0.1), 0.8), 0.35), ("add", _limb([hk, pw], [0.95, 0.95], 2), 0.35)]
        paws.append((P(wx, wy, gz - 0.12), False, sx, 1.7))
        segs += [(hp, st, 2.6), (st, hk, 1.6)]
    det = []
    for c, front, sx, s in paws:
        b, d = paw_ops(c, (0, -1, 0), (0, 0, 1), s=s, front=front, side=sx)
        ops += b
        det += d
    # ---- tail, swept round to the right
    ops.append(("add", _limb([P(0, 12.8, 15.0), P(-0.4, 16.0, 13.4), P(-2.6, 18.6, 9.6), P(-7.0, 19.0, 6.6), P(-11.6, 16.4, 6.6), P(-14.0, 12.4, 9.2), P(-13.6, 9.6, 12.6)],
                             [1.35, 1.0, 0.85, 0.8, 0.8, 0.85, 0.6], 6), 0.9))
    f.apply_ops(ops)
    # ---- gaunt relief: ribs, spine
    for sx in (-1, 1):
        for j in (0, 1, 4, 5, 6):  # none across the middle shoulder
            pts = [f.surface_point(P(0, 5.4 - 1.45 * j - 1.2 * q, 16.4 - 4.2 * q), (sx, 0, -0.4 * q), t_max=6) for q in np.linspace(0, 1, 7)]
            pts = [p + (sx * 0.1, 0, 0) for p in pts if p is not None]
            if len(pts) > 3:
                f.sub(Tube(pts, [0.26] * len(pts)), k=0.6)
    B = np.array(spline(back, 5))
    for p in B[2:-6]:
        q = f.surface_point(p, (0, 0, 1), t_max=6)
        if q is not None:
            f.add(Ellipsoid(q - (0, 0, 0.12), (0.42, 0.5, 0.42)), k=0.35)
    # ---- short coat along the body and down the limbs
    A = config.fdm_pick(0.1, 0.08)
    regs = [LockFur([(P(0, 12, 14.5), P(0, -7, 16.5), 4.4)], (0, 0.9, -0.42), 0.6, 2.3, A, seed)]
    regs += limb_regions(segs, seed + 1, 0.55, 1.9, A)
    fur_pass(f, regs, LockFur([], (0, 0.5, -0.85), 0.55, 1.8, A * 0.8, seed + 2), quiet=[(c + (0, 0.2, 0.5), c + (0, -2.2, 0.4), 1.5) for c, *_ in paws], band=0.5)
    f.apply_ops(det)
    # ---- tentacles out of the shoulders
    _tentacle(f, [P(-1.8, -3.6, 18.6), P(-3.8, -1.6, 22.0), P(-6.8, 1.6, 26.4), P(-8.4, 1.6, 31.4), P(-8.4, -2.8, 34.6), P(-7.6, -7.4, 34.0)], (0, -0.45, -1.0), 1.1, 0.82)
    _tentacle(f, [P(1.8, -3.6, 18.6), P(4.6, -1.4, 21.4), P(8.6, 0.4, 24.4), P(12.6, -1.4, 25.4), P(14.6, -5.6, 23.4), P(14.6, -9.4, 20.0)], (0, -0.6, -1.0), 1.1, 0.82)
    # ---- head, low and turned a little to its left
    s = 1.72
    hc, HM = P(1.9, -14.0, 18.6), rot_matrix(8, 0, 16)
    L = lambda x, y, z: hc + s * (HM @ np.array([x, y, z], float))  # noqa: E731
    hb, hd, _he, _info = lion.head_ops(hc, HM, s=s, jaw_open=38.0)
    for i in (3, 6):  # a leaner face than the lion's: smaller cheeks
        hb[i][1].rad = hb[i][1].rad * np.array([0.8, 0.95, 0.85])
    f.add(_limb([P(0.5, -9.0, 18.2), L(0, 0.9, -0.1)], [2.5, 1.9], 3), k=0.8)
    f.apply_ops([(o, p, k if i else 0.5) for i, (o, p, k) in enumerate(hb)])
    f.apply_ops(hd)
    for sx in (-1, 1):  # long ears laid back
        b0, tip = L(sx * 0.95, 0.35, 0.8), L(sx * 1.85, 2.75, 1.0)
        op = HM @ _n(np.array([sx * 0.8, 0.1, 0.6]))
        t = config.fdm_pick(0.85, 1.15)
        sd = np.cross(op, tip - b0)
        f.add(FlatCone(b0, tip, 1.05, config.r_feature(0.3), t, side=sd, rr=0.3), k=0.25)
        cut = op * (t * 0.5 + 0.12)
        f.sub(FlatCone(b0 + (tip - b0) * 0.12 + cut, b0 + (tip - b0) * 0.75 + cut, 0.68, 0.2, 0.55, side=sd), k=0.12)
    if config.FDM:
        f.d -= 0.06
    TOP = float(P(0, 0, 21.0)[2] - H)
    base, _ = textured_base(D, "earth", seed=seed)
    m = base + land.to_manifold() + f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", [(round(q.volume(), 2), [round(b, 1) for b in q.bounding_box()]) for q in parts])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the shoulders above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/displacer_beast.py",
#  "items": [
#   {"id": "detail:displacer_beast", "name": "Displacer Beast", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/displacer_beast.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["feywild", "forest"],
#     "features": ["displacement", "fallen trunk", "shoulder tentacles", "six legs", "spiked pads", "toadstools"],
#     "pose": ["stepping onto a fallen trunk, tentacles raised"],
#     "race": ["displacer beast"],
#     "role": ["predator"],
#     "weapons": ["bite", "claws", "tentacles"]}}
#  ]}
# ///

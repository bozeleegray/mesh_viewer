"""Myconid Adult (#1068), Medium, 25 mm base: a mushroom folk gardener that has heard strangers in the cave. It has
stepped in front of its sprout and holds up an open palm; heavy pacifying spores pour out of the palm, down to the rock
and over the torch that one of the intruders dropped.

- Cap: a tall, bell-shaped cap with a drooping tip, thrown back off the face, with a wavy inrolled rim, scabs and deep
  radial gills beneath. (The Sovereign has a broad, flat one.)
- Body: a pear-shaped stalk with sinuous fibres, split into two stout legs with root toes; a torn veil as a collar and
  bracket fungi up the back.
- Face: round, wide-set eyes under heavy lids drawn together, a small turned-down mouth, no nose.
- Arms: the left one thrust out, palm forward, three fingers and a thumb spread; the right one down and back, its hand on
  the sprout's cap.
- Sprout: pot-bellied and wide-eyed, clinging to the leg with both hands.
- Ground: cave rock, the spore cloud, the smothered torch, toadstools and puffballs.

There is no SRD stat block. The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import map_coordinates

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, OpList, Sphere, frame, rot_matrix
from detailed.canine import _n
from detailed.magma_mephit import crust_fn
from detailed.myconid_sovereign import _bracket, _veil
from detailed.shrieker import _toadstool
from detailed.undead import Tube, spline

META = {"name": "Myconid Adult", "diam": 25.0, "size": "M", "height": 33.0, "color": (150, 168, 178)}
TAGS = {"category": "monster", "race": "myconid", "creature_type": "plant", "role": "circle guardian",
        "weapons": ["spores"], "gear": [], "armor": "none",
        "features": ["fungus", "mushroom cap", "gills", "torn veil", "bracket fungi", "spore cloud", "sprout",
                     "toadstools", "dropped torch"],
        "pose": "stepping in front of a sprout, left palm thrust out pouring spores, right hand on the sprout's cap"}
HEAD_TOP = None
UP = np.array([0, 0, 1.0])


def _poly_table(poly, lo, hi, h=0.05):
    """Signed distance to a closed polygon in the (r, w) half plane, as an interpolating function."""
    P = np.asarray(poly, float)
    r, w = np.meshgrid(np.arange(lo[0], hi[0], h), np.arange(lo[1], hi[1], h), indexing="ij")
    d, inside = np.full(r.shape, 1e9), np.zeros(r.shape, bool)
    for a, b in zip(P, np.roll(P, -1, 0)):
        e = b - a
        t = np.clip(((r - a[0]) * e[0] + (w - a[1]) * e[1]) / (e @ e + 1e-12), 0, 1)
        d = np.minimum(d, np.hypot(r - a[0] - t * e[0], w - a[1] - t * e[1]))
        if a[1] != b[1]:
            inside ^= ((a[1] > w) != (b[1] > w)) & (r < e[0] * (w - a[1]) / (b[1] - a[1]) + a[0])
    d = np.where(inside, -d, d).astype(np.float32)
    return lambda R, W: map_coordinates(d, [(R - lo[0]) / h, (W - lo[1]) / h], order=1, mode="nearest")


OUTER = [(8.55, 0.0), (8.95, 0.8), (8.6, 2.1), (7.6, 3.7), (6.1, 5.4), (4.6, 7.2), (3.3, 9.0), (2.2, 10.8), (1.45, 12.2), (0.98, 13.2), (0.55, 13.75)]
INNER = [(7.7, 0.0), (7.35, 0.9), (6.7, 2.3), (5.3, 3.5), (3.6, 4.2)]


def cap(c, M, s, bend, seed, gills, th):
    """Bell cap with its rim plane through c: hollow, on radial gills. bend: local xy shift of the tip."""
    sp = lambda P: [p[:2] for p in spline([np.array([a, b, 0.0]) for a, b in P], 5)]  # noqa: E731
    top, inn = sp(OUTER), sp(INNER)
    lo, hi = (-1.0, -3.0), (13.0, 17.0)
    shell = _poly_table([(-1.0, 13.95), (0.0, 13.95), *top[::-1], (8.12, -0.3), *inn, (-1.0, 4.3)], lo, hi)
    lip = (-0.75, -0.75, -0.7) if th > 5 else (1.5, 1.3, 1.2)  # a small FDM cap is solid down to its rim
    fill = _poly_table([(0.0, lip[0]), (6.9, lip[1]), (8.0 if th > 5 else 7.6, lip[2]), *[(a + 0.35, b + 0.35) for a, b in inn[4:]], (0.0, 4.7)], lo, hi)
    ph = np.random.default_rng(seed).uniform(0, 6.28, 4)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = (X - c[0], Y - c[1], Z - c[2])
        x, y, w = ((M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2]) / s for i in range(3))
        q = np.clip((w - 4.0) / 10.0, 0, 1.3) ** 2
        x, y = x - bend[0] * q, y - bend[1] * q
        a, r = np.arctan2(y, x), np.hypot(x, y)
        e = np.clip(r / 8.5, 0, 1.2) ** 3
        w = w - e * (0.55 * np.sin(3 * a + ph[0]) + 0.3 * np.sin(5 * a + ph[1]))
        r = r * (1 + 0.02 * np.sin(4 * a + ph[2]) + 0.012 * np.sin(9 * a + ph[3]) * e)
        body = shell(r, w) + 0.1 * np.abs(np.sin(21 * a + 0.5 * np.sin(4 * a))) * np.clip((r - 5.2) / 2.5, 0, 1) * (s > 0.6)
        g = np.abs((a / (2 * math.pi) * gills) % 1 - 0.5) * 2 * math.pi / gills * r - th / s / 2
        g = np.where(r < 3.9, np.minimum(g, r - 3.8), g)
        return np.minimum(body, np.maximum(fill(r, w), g)) * s * 0.85

    e = 14.8 * s
    ctr = np.asarray(c, float) + M @ np.array([0, 0, 5.5 * s])
    return Func(fn, ctr - e * 0.82, ctr + e * 0.82)


def fingers(o, pts_list, r0, r1, k=0.2):
    for pts in pts_list:
        sp = spline(pts, 4)
        o.add(Tube(sp, np.linspace(r0, r1, len(sp)).tolist()), k)
        o.add(Sphere(pts[-1], r1 * 1.18), 0.15)
        o.add(Sphere(pts[1], (r0 + r1) / 2 * 1.14), 0.15)


def sprout(o, foot, yaw, s, leg):
    """Child clinging to the leg at `leg` (point on the leg's axis at chest height). Returns the top of its cap."""
    fp = config.fdm_pick
    M = rot_matrix(0, 0, yaw)
    P = lambda *q: foot + M @ (np.array(q, float) * s)  # noqa: E731
    o.add(Ellipsoid(P(0, 0, 2.5), np.array([1.75, 1.65, 2.0]) * s, M), 0.0)
    o.add(Cone(P(0, 0, 3.4), P(0, 0.1, 6.2), 1.5 * s, 1.35 * s), 0.6)
    for sx in (-1, 1):
        o.add(Cone(P(sx * 0.95, 0, 1.6), P(sx * 1.1, -0.2, 0.3), 0.85 * s), 0.3)
        o.add(Ellipsoid(P(sx * 1.15, -0.75, 0.3), np.array([0.85, 1.2, 0.65]) * s, M), 0.25)
    for z, sd in ((2.7, -1), (3.5, 1)):  # both hands on the leg
        side = _n(np.cross(UP, leg - foot)) * sd
        hand = np.array([leg[0], leg[1], foot[2] + z * s]) + side * 2.35 - _n((leg - foot) * (1, 1, 0)) * 0.9
        sh = foot + UP * 3.6 * s + side * 1.2 * s
        o.add(Tube([sh, (sh + hand) / 2 + side * 0.5 - UP * 0.25, hand], [0.62, 0.58, 0.66]), 0.25)
    Mc = M @ rot_matrix(-16, 5, 0)
    c = P(0, 0.2, 5.9)
    cs = 0.36 * s
    o.add(cap(c, Mc, cs, (1.4, 1.6), 5, fp(12, 9), fp(0.62, 9.0)), 0.2)
    for sx in (-1, 1):
        e = P(sx * 0.62, -1.2, 4.85)
        o.sub(Sphere(e, 0.55 * s), 0.08)
        o.add(Sphere(e + M @ np.array([0, 0.18, 0]), 0.44 * s), 0.0)
    o.sub(Ellipsoid(P(0, -1.55, 3.7), np.array([0.32, 0.45, 0.34]) * s, M), 0.08)
    return c, Mc, cs


def torch(o, a, b, rng):
    """Dropped torch: haft, cloth binding and a charred head."""
    fp = config.fdm_pick
    ax = _n(b - a)
    u, v, _ = frame(ax)
    o.add(Cone(a, b, fp(0.5, 0.6), fp(0.62, 0.7)), 0.05)
    o.add(Cone(b - ax * 0.3, b + ax * 2.0, 0.95, 1.15), 0.1)
    for i in range(3):  # wound cloth
        t = np.linspace(0, 2 * math.pi, 14)
        q = b + ax * (0.1 + 0.75 * i)
        o.add(Tube([q + (u * math.cos(k) + v * math.sin(k)) * (0.95 + 0.07 * i) + ax * 0.09 * k for k in t], [0.32] * 14), 0.05)
    for _ in range(5):
        d = _n(rng.normal(size=3) + ax * 1.2)
        o.add(Sphere(b + ax * 2.0 + d * 0.6, 0.62), 0.12)


def build(seed=1068):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp, rf = config.fdm_pick, config.r_feature
    rng = np.random.default_rng(seed)
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    lumpy = crust_fn(seed, amp=0.1, crack=0.0, cell=1.4)
    W = R_top + 1.6
    f = Field((-W, -W, H - 0.7), (W, W + 1.5, H + 36.0), config.vox(0.139))

    def fibres(axis, n, amp, lo, hi):
        zs, xs, ys = (np.array(q) for q in zip(*sorted((p[2], p[0], p[1]) for p in axis)))

        def fn(X, Y, Z):
            a = np.arctan2(Y - np.interp(Z, zs, ys), X - np.interp(Z, zs, xs))
            q = np.sin(n * a + 0.8 * np.sin(0.6 * Z) + 1.1 * np.sin(3 * a + 0.2 * Z))
            return amp * np.abs(q) * np.clip((Z - H - lo) / 1.0, 0, 1) * np.clip((H + hi - Z) / 1.5, 0, 1) + lumpy(X, Y, Z)
        return fn

    # ---- stalk and legs
    o = OpList()
    spine = [V(0.4, 1.6, 7.6), V(0.4, 1.5, 9.8), V(0.4, 0.9, 13.4), V(0.4, 0.2, 17.0), V(0.4, 0.3, 21.2)]
    o.add(Displace(Tube(spline(spine, 4), np.interp(np.linspace(0, 1, len(spline(spine, 4))), [0, 0.25, 0.5, 0.75, 1],
                                                    [4.3, 4.6, 3.8, 3.35, 3.0]).tolist()), fibres(spine, 15, 0.2, 6.0, 60), 0.4), 0.0)
    legs = {-1: [V(-1.9, 1.2, 7.6), V(-3.6, -0.6, 4.4), V(-3.5, -1.8, 1.2)], 1: [V(2.6, 1.8, 7.6), V(4.2, 2.6, 4.6), V(4.4, 4.4, 1.2)]}
    for sx in (-1, 1):
        ft = legs[sx][2]
        o.add(Displace(Tube(spline(legs[sx], 5), np.linspace(3.0, 2.2, len(spline(legs[sx], 5))).tolist()), fibres(legs[sx], 10, 0.2, 0.8, 7.0), 0.4), 1.0)
        o.add(Displace(Ellipsoid(ft - UP * 0.5, (2.75, 2.95, 1.5)), lumpy, 0.15), 0.7)
        for j in range(8):
            a = 2 * math.pi * (j + rng.uniform(-0.15, 0.15)) / 8
            d = np.array([math.cos(a), math.sin(a), 0.0])
            e = np.array([-d[1], d[0], 0.0]) * rng.uniform(-0.5, 0.5)
            g = np.array([ft[0], ft[1], H])
            o.add(Tube([g + d * 2.0 + UP * 1.0, g + d * 3.1 + UP * 0.6, g + d * (4.0 + 0.5 * rng.random()) + e + UP * 0.1], [0.8, 0.66, rf(0.4)]), 0.35)

    # ---- arms
    sp_c = V(-8.0, -4.2, 0)  # the sprout stands here
    arms = {1: [V(3.0, 0.6, 15.0), V(5.8, 1.2, 13.9), V(7.6, -0.2, 12.7), V(7.6, -3.0, 13.8), V(6.8, -5.3, 15.2)],
            -1: [V(-2.2, 0.8, 15.0), V(-5.4, 1.9, 14.6), V(-8.1, 2.8, 12.7), V(-8.6, 0.6, 12.0), V(-8.2, -1.9, 11.7)]}
    for sx in (-1, 1):
        sp = spline(arms[sx], 5)
        rad = np.interp(np.linspace(0, 1, len(sp)), [0, 0.25, 0.5, 0.75, 1], [1.8, 1.5, 1.4, 1.4, 1.05])
        o.add(Displace(Tube(sp, rad.tolist()), lumpy, 0.15), 0.7)
        for j in range(6):  # cords of flesh down the arm
            pts = []
            for i in range(2, len(sp) - 1):
                u, v, _ = frame(sp[i + 1] - sp[i - 1], up=(0.15, 1.0, 0.1))
                a = 2 * math.pi * j / 6 + 0.06 * i + 0.25 * math.sin(0.55 * i + 2 * j)
                pts.append(sp[i] + (rad[i] - 0.05) * (u * math.cos(a) + v * math.sin(a)))
            o.add(Tube(pts, [0.27] * len(pts)), 0.16)
        for q, r in (((0.5 * sx, 0.55, -0.3), 0.95), ((0.2 * sx, 0.9, 0.4), 0.6)):
            o.add(Sphere(arms[sx][2] + np.array(q), r), 0.35)
    # left hand: palm forward, fingers spread
    w = arms[1][-1]
    pn = _n(np.array([0.12, -1.0, -0.12]))  # palm normal
    pu = _n(np.array([0.1, 0.0, 1.0]) - pn * (np.array([0.1, 0.0, 1.0]) @ pn))
    ps = np.cross(pu, pn)
    if ps[0] < 0:
        ps = -ps
    pc = w + pu * 0.9 + pn * 0.75
    o.add(Ellipsoid(pc, (1.55, 0.85, 1.6), np.stack([ps, -pn, pu], 1)), 0.5)
    hand = []
    for a, ln in ((-34, 3.3), (-6, 3.7), (22, 3.4), (-88, 2.6)):
        d = pu * math.cos(math.radians(a)) + ps * math.sin(math.radians(a))
        hand.append([pc + d * 0.9, pc + d * (0.9 + 0.55 * ln) - pn * 0.25, pc + d * (0.9 + ln) + pn * 0.45])
    fingers(o, hand, fp(0.72, 0.8), fp(0.56, 0.66))
    f.apply_ops(o.ops)

    # ---- face, on the stalk under the rim
    fz = H + 17.7
    front = lambda x, z: f.surface_point((0.4 + x, 0.4, z), (0, -1.0, 0), t_max=7.0)  # noqa: E731
    eyes = {sx: front(sx * 1.4, fz) for sx in (-1, 1)}
    brow = {sx: [front(sx * x, fz + z) for x, z in ((0.3, 0.45), (1.1, 1.05), (2.0, 1.2), (2.65, 0.6))] for sx in (-1, 1)}
    bag = {sx: [front(sx * x, fz + z) for x, z in ((0.55, -0.6), (1.25, -1.05), (2.05, -0.9), (2.55, -0.25))] for sx in (-1, 1)}
    mouth = [front(x, fz - 2.6 - 0.16 * x * x) for x in np.linspace(-1.35, 1.35, 7)]
    o = OpList()
    for sx in (-1, 1):
        o.sub(Ellipsoid(eyes[sx], (0.98, 0.9, 0.82)), 0.2)
        o.add(Sphere(eyes[sx] + np.array([0, 0.32, 0]), 0.74), 0.0)
        o.sub(Sphere(eyes[sx] + np.array([-sx * 0.05, -0.5, -0.05]), 0.24), 0.04)
        o.add(Tube([p + np.array([0, -0.1, 0]) for p in brow[sx]], [0.42, 0.55, 0.5, 0.36]), 0.18)
        o.add(Tube([p + np.array([0, 0.08, 0]) for p in bag[sx]], [0.26, 0.36, 0.34, 0.26]), 0.15)
    o.sub(Tube(mouth, [0.12, 0.28, 0.36, 0.4, 0.36, 0.28, 0.12]), 0.1)
    o.add(Tube([p + np.array([0, 0.08, -0.62]) for p in mouth[1:-1]], [0.28, 0.36, 0.42, 0.36, 0.28]), 0.18)

    # ---- collar and brackets
    o.add(_veil(V(0.4, 0.75, 14.4), 3.55, 1.7, 3.6, fp(0.75, 1.35), seed + 3), 0.3)
    for x, y, z, w_ in ((-1.6, 5.4, 11.0, 1.6), (0.5, 5.6, 9.2, 1.75), (2.6, 5.4, 11.4, 1.35), (-2.9, 5.0, 8.4, 1.3)):
        for op, q, k in _bracket(V(x, y - 0.4, z), (x * 0.15, 1, 0.1), w_, fp(0.5, 0.68)):
            o.add(q, k)
    for x, y, z, w_ in ((5.2, 1.3, 15.4, 1.5), (-4.6, 1.9, 16.0, 1.6)):
        for op, q, k in _bracket(V(x, y, z), (math.copysign(1, x), 0.35, 0.1), w_, fp(0.48, 0.66)):
            o.add(q, k)

    # ---- cap
    cc = V(0.4, 0.9, 20.2)
    M = rot_matrix(-13, -5, 0)
    s = 1.0
    o.add(cap(cc, M, s, (3.2, 3.4), seed, fp(22, 16), fp(0.66, 1.05)), 0.15)
    o.add(Cone(spine[-1] - UP * 1.0, cc + M @ np.array([0, 0, 3.6]), 3.0, 3.3), 0.5)

    # ---- sprout, with the right hand on its cap
    leg = np.array([-3.5, -1.5, H + 3.5])
    sc, sm, ss = sprout(o, sp_c, 14, 1.06, leg)
    f.apply_ops(o.ops)

    o = OpList()
    w = arms[-1][-1]
    hp = w + np.array([0.15, -1.0, -0.65])
    o.add(Ellipsoid(hp, (1.45, 1.6, 0.85), rot_matrix(14, 0, 0)), 0.45)
    hand = []
    for x, y, y2 in ((-1.35, -1.6, -2.4), (-0.05, -2.0, -2.9), (1.3, -1.6, -2.3), (1.7, -0.2, -0.6)):
        kn = hp + np.array([x * 0.8, y * 0.8, 0.0])
        tip = np.array([hp[0] + x * 1.25, hp[1] + y2, H + 12.0])
        on = f.surface_point(tip * (1, 1, 0) + UP * (H + 6.3), UP, t_max=6.0)  # fingertips follow the cap
        tip = on + UP * 0.25 if on is not None else tip - UP * 2.0
        hand.append([hp + np.array([x * 0.4, y * 0.3, 0]), kn, tip])
    fingers(o, hand, fp(0.7, 0.78), fp(0.55, 0.66), 0.18)

    # ---- scabs on the cap
    top = cc + M @ np.array([0, 0, 4.6])
    for ring, (t, n, sz) in enumerate(((1.42, 13, 0.62), (1.12, 11, 0.78), (0.8, 8, 0.75), (0.5, 6, 0.6))):
        for j in range(n):
            a = 2 * math.pi * (j + rng.uniform(-0.28, 0.28)) / n + ring * 0.7
            tt = t + rng.uniform(-0.09, 0.09)
            d = M @ np.array([math.sin(tt) * math.cos(a), math.sin(tt) * math.sin(a), math.cos(tt)])
            p = f.surface_point(top, d, t_max=12.0)
            if p is None:
                continue
            nr = _n(np.array([f.sample([p + e])[0] - f.sample([p - e])[0] for e in np.eye(3) * 0.4]))
            r = sz * rng.uniform(0.75, 1.25)
            o.add(Ellipsoid(p + nr * 0.03, (r, r * rng.uniform(0.65, 0.95), 0.3 * r + 0.12), np.stack(frame(nr), 1)), 0.08)

    # ---- spores: they well out of the palm, fall and roll over the rock
    path = spline([pc + pn * 0.5, pc + pn * 1.3 - UP * 1.5, V(7.1, -7.3, 10.4), V(6.3, -6.9, 7.2), V(5.9, -5.9, 4.2), V(5.2, -5.6, 1.4)], 6)
    m = len(path)
    o.add(Tube(path, np.interp(np.linspace(0, 1, m), [0, 0.3, 0.7, 1], [0.6, 0.85, 1.5, 2.0]).tolist()), 0.15)
    for i in range(80):
        t = ((i + 0.5) / 80) ** 0.85
        p = path[int(t * (m - 1))]
        a = 2.4 * i  # billows wind round the stream, larger towards the ground
        d = _n(np.array([math.cos(a), math.sin(a), rng.uniform(-0.6, 0.6)]))
        r = rng.uniform(0.6, 1.0) * (0.8 + 0.75 * t)
        c = p + d * (0.3 + 1.75 * t)
        lim = R - 0.25 - r - (1.4 if c[2] < H + 3 else 0.0)
        c[:2] *= min(1.0, lim / np.hypot(c[0], c[1]))
        o.add(Sphere(c, r), 0.12)
    for a, q, r in ((-1, 9.4, 1.35), (13, 9.1, 1.6), (27, 8.8, 1.9), (42, 8.6, 2.1), (57, 8.8, 1.9), (71, 9.2, 1.6), (84, 9.6, 1.2),
                    (20, 7.6, 1.6), (62, 7.6, 1.5)):  # bank of cloud along the ground
        t = math.radians(a)
        c = V(q * math.sin(t), -q * math.cos(t), 0.35 * r)
        o.add(Sphere(c, r), 0.12)
        for _ in range(4):
            d = _n(rng.normal(size=3) + UP * 0.5)
            o.add(Sphere(c + d * r * 0.72, r * rng.uniform(0.36, 0.46)), 0.1)

    # ---- ground
    torch(o, V(-6.0, -9.0, 0.45), V(0.4, -9.3, 0.95), rng)
    for x, y, hh, r_, lean in ((-3.0, 9.0, 4.4, 1.7, (-0.3, 0.6)), (-6.4, 7.2, 3.0, 1.35, (-0.6, 0.3)), (-0.2, 10.2, 2.5, 1.15, (0.1, 0.5)),
                               (9.8, 3.4, 2.9, 1.3, (0.5, 0.1))):
        for op, q, k in _toadstool(x, y, H, hh, r_ * fp(1.0, 1.2), lean):
            (o.add if op == "add" else o.sub)(q, k)
    for x, y, r in ((-9.6, 4.0, 1.2), (8.6, 6.4, 0.9), (-10.6, 1.6, 0.8)):
        c = V(x, y, r * 0.6)
        o.add(Displace(Sphere(c, r), lumpy, 0.15), 0.2)
        o.add(Sphere(c + UP * r * 0.95, r * 0.36), 0.2)
    f.apply_ops(o.ops)

    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    rq = np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2) - 1.0 * np.clip((Zg - H - 1.0) / 3.0, 0, 1)
    f.d = np.maximum(f.d, np.broadcast_to(rq, f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    print("voids filled", f.fill_voids())
    zz = np.nonzero((f.d < 0).any(axis=(0, 1)))[0]
    HEAD_TOP = float(f.lo[2] + f.h * zz[-1] - H)
    base, _ = textured_base(D, "rocky", seed=seed)
    parts = sorted((base + f.to_manifold()).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only sub-millimetre crumbs may be dropped
        if q.volume() > 0.05:
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3 at {q.bounding_box()}")
    return parts[0]


def measure_height(m):
    """Tip of the cap above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/myconid_adult.py",
#  "items": [
#   {"id": "detail:myconid_adult", "name": "Myconid Adult", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/myconid_adult.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "environment": ["caves", "underdark"],
#     "features": ["bracket fungi", "dropped torch", "fungus", "gills", "mushroom cap", "spore cloud", "sprout", "toadstools", "torn veil"],
#     "pose": ["stepping in front of a sprout, left palm thrust out pouring spores, right hand on the sprout's cap"],
#     "race": ["myconid"],
#     "role": ["circle guardian"],
#     "theme": ["mushroom"],
#     "weapons": ["spores"]}}
#  ]}
# ///

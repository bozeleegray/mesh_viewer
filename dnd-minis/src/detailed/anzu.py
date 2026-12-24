"""Anzû, Large, 50 mm base: the storm bird of Mesopotamian myth (Sumerian Imdugud), a giant eagle with the head of
a lion, which stole the Tablet of Destinies from Enlil and fled to the mountains. It stands on its crag as on the
copper relief from Tell al-'Ubaid (British Museum 1919,1011.4874): front on, wings spread, each foot clamped on the
haunches of a stag.

Detail pass: rebuilt at full size (it was a small ringed barrel of a body, scaled up from the 25 mm frame).
- Head: roaring, with an angled brow, folds of a snarl over the muzzle, teeth and tongue, round ears, and a mane of
  swept locks in rings that runs down into the hackles of the breast.
- Wings: spread wide and hanging, the arm under real plumage: primaries, secondaries and tertials, each with a shaft
  and barbs, under three rows of coverts on both faces.
- Body: a deep breast shingled with feathers that follow its form, feathered thighs, a tail fanned down the rock behind.
- Feet: scutes on the shank, toes that follow the stags' haunches, hooked talons.
- Stags: two, back to back, brought down with their legs folded, heads up, with branching antlers and a neck ruff.
- Tablet: the Tablet of Destinies, ruled in columns and pressed with wedges, propped against the crag.

Base (rocky): a crag of split, ledged blocks, and scree.

Feathers and rock use the constructions of the Thunderbird's detail pass (#1243).

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import gaussian_filter

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix, smax
from detailed.canine import FlatCone, _basis, _n
from detailed.undead import Tube, spline

META = {"name": "Anzû", "diam": 50.0, "size": "L", "height": 34.0, "color": (150, 118, 78)}
TAGS = {"category": "monster", "race": "anzu", "creature_type": "monstrosity", "role": "storm bird",
        "weapons": ["bite", "talons"], "gear": ["tablet of destinies"], "armor": "none",
        "features": ["lion head", "eagle body", "wings", "mane", "talons", "fan tail", "stags", "crag"],
        "pose": "standing on two stags, wings spread, roaring"}
HEAD_TOP = None
SLAB = 2.2  # height of the ledge the stags lie on


def _limb(pts, rs, n=6):
    Q = np.array(spline(pts, n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


def _feather(p, d, nrm, L, w, t, lift=0.0, sweep=0.0, barbs=0.0, point=4.0):
    """A feather from p along d, its face toward nrm. lift: how far the tip curls toward nrm; sweep: how far it
    curves sideways; barbs: depth of the slanting grooves; point: higher is blunter."""
    p, d = np.asarray(p, float), _n(d)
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


def _block(c, H, r, h, lean, seed, sides=6, slope=0.25, sx=1.0):
    """An angular block of rock: a tapering prism of uneven faces with a sloping top, ledged along its bedding.
    sx: stretch along x."""
    rng = np.random.default_rng(seed)
    planes = []
    for i in range(sides):
        a = 2 * math.pi * (i + rng.uniform(-0.28, 0.28)) / sides
        planes.append((_n(np.array([math.cos(a), math.sin(a), rng.uniform(0.12, 0.4)])), r * rng.uniform(0.85, 1.08)))
    a = rng.uniform(0, 2 * math.pi)
    top = _n(np.array([slope * math.cos(a), slope * math.sin(a), 1.0]))
    R = rot_matrix(lean[0], lean[1], 0)
    n1, n2 = Noise3(2.6, seed), Noise3(0.8, seed + 1)
    bed = _n(np.array([rng.uniform(-0.2, 0.2), rng.uniform(-0.2, 0.2), 1.0]))
    step = rng.uniform(1.7, 2.4)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        dx, dy, dz = (X - c[0]) / sx, Y - c[1], Z - H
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
        return (d + 0.2 * q + 0.08 * n2(X, Y, Z)) * 0.8
    e = r * 1.7 + 1.0 + h * 0.35
    return Func(fn, (c[0] - e * sx, c[1] - e, H - 1.0), (c[0] + e * sx, c[1] + e, H + h + r * slope + 1.5))


def _grad(f, p, e=0.35):
    I = np.eye(3) * e
    return _n(np.array([float((f.sample([p + I[i]]) - f.sample([p - I[i]]))[0]) for i in range(3)]))


def _crag(f, H, seed):
    """The ledge the stags lie on, the peak behind and the scree."""
    rng = np.random.default_rng(seed)
    f.add(_block((0.0, -1.0), H, 7.6, SLAB, (0, 0), seed, sides=8, slope=0.0, sx=2.15))
    for i, (x, y, r, h, lx, ly) in enumerate((
            (0.6, 9.6, 5.4, 7.3, -6, 2), (-6.4, 10.2, 4.4, 4.9, -5, -8), (7.4, 10.0, 4.6, 5.4, -6, 8), (-12.6, 8.0, 3.6, 3.6, -4, -10),
            (13.4, 7.6, 3.4, 3.2, -4, 10), (0.4, 15.6, 4.2, 3.6, -12, 0), (-8.6, 15.0, 3.0, 2.4, -10, -6), (9.4, 15.0, 2.8, 2.8, -10, 6),
            (0.3, -7.0, 2.9, 5.6, 4, 0))):
        f.add(_block((x, y), H, r, h, (lx, ly), seed + 7 * i + 3, sides=5 + i % 3, slope=0.28), k=0.08)
    for _ in range(30):
        a, rr = rng.uniform(0, 2 * math.pi), rng.uniform(13.5, 21.8)
        x, y = rr * math.cos(a), rr * math.sin(a)
        s = rng.uniform(0.55, 1.3)
        if not (abs(x) < 7 and y < -8):  # keep the ground before the tablet clear
            f.add(_block((x, y), H - 0.1, s, s * rng.uniform(0.7, 1.2), rng.uniform(-14, 14, 2), int(rng.integers(1e6)), sides=5), k=0.05)


def _tablet(f, c, M):
    """The Tablet of Destinies: a pillow-shaped clay tablet, ruled in columns and pressed with wedges. M: across, up, out."""
    hw, hh, ht = 3.7, 4.7, config.fdm_pick(0.95, 1.05)
    rng = np.random.default_rng(77)
    W = lambda u, v, w=0.0: np.asarray(c) + M @ np.array([u, v, w])  # noqa: E731
    front = lambda u, v: ht * (1 - 0.18 * (u / hw) ** 2 - 0.18 * (v / hh) ** 2)  # noqa: E731

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        u, v, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        side = smax(np.abs(u) - hw + 0.03 * v * v / hh, np.abs(v) - hh + 0.05 * u * u / hw, 1.3)
        return smax(side, np.abs(w) - front(np.clip(u, -hw, hw), np.clip(v, -hh, hh)), 0.45) * 0.85
    f.add(Func(fn, np.asarray(c) - 6.6, np.asarray(c) + 6.6), k=0.04)
    r = config.fdm_pick(0.13, 0.17)
    ops = [("sub", _limb([W(u, v, front(u, v) + 0.02) for v in np.linspace(-hh + 0.7, hh - 0.7, 5)], [r] * 5, 2), 0.04) for u in (-1.12, 1.12)]
    rows = config.fdm_pick(7, 6)
    for i in range(rows + 1):
        v = -hh + 0.75 + (2 * hh - 1.5) * i / rows
        ops.append(("sub", _limb([W(u, v, front(u, v) + 0.04) for u in np.linspace(-hw + 0.65, hw - 0.65, 5)], [r * 0.85] * 5, 2), 0.03))
    if not config.FDM:
        dv = (2 * hh - 1.5) / rows
        for i in range(rows):
            v = -hh + 0.75 + dv * (i + 0.5)
            for u0 in (-2.3, 0.0, 2.3):
                u = u0 - 0.72
                while u < u0 + 0.8:  # wedges: a deep triangular head and a thin tail, upright, level or slanting
                    a = rng.choice([-math.pi / 2, 0.0, -math.pi / 4])
                    e = np.array([math.cos(a), math.sin(a)])
                    q = np.array([u, v]) - e * 0.2
                    z = front(u, v)
                    ops.append(("sub", _limb([W(*q, z + 0.03), W(*(q + e * 0.2), z + 0.08), W(*(q + e * 0.58), z + 0.09)], [0.27, 0.2, 0.12], 2), 0.02))
                    u += rng.uniform(0.62, 0.78)
    f.apply_ops(ops)


def _stag(f, sx, H, seed):
    """A stag brought down on the ledge, rump under the bird's foot, head up and turned to the front."""
    fp = config.fdm_pick
    z0 = H + SLAB
    rng = np.random.default_rng(seed)
    P = lambda x, y, z: np.array([sx * x, y, z0 + z], float)  # noqa: E731
    ops = [("add", _limb([P(2.9, -0.6, 3.0), P(6.4, -0.6, 3.0), P(9.6, -1.0, 3.2), P(12.0, -1.6, 4.0)], [2.6, 2.45, 2.65, 2.2]), 0.0),
           ("add", Ellipsoid(P(4.6, -0.7, 3.1), (3.5, 2.7, 2.7), rot_matrix(0, -sx * 8, 0)), 1.2),
           ("add", Ellipsoid(P(5.4, -2.5, 2.5), (2.9, 1.35, 2.2), rot_matrix(0, sx * 24, 0)), 0.7),  # near thigh
           ("add", Ellipsoid(P(11.0, -2.8, 3.3), (1.7, 1.2, 2.3), rot_matrix(0, -sx * 20, 0)), 0.7),  # shoulder
           # neck, arched back and up
           ("add", _limb([P(11.8, -1.6, 4.6), P(13.5, -2.0, 6.6), P(14.0, -2.8, 9.0)], [2.3, 1.7, 1.25]), 0.9)]
    ops += [("add", _limb([P(7.4, -3.4, 1.7), P(5.4, -4.3, 1.1), P(4.2, -4.5, 0.75)], [1.05, 0.72, 0.62]), 0.35),  # shank to hock
            ("add", _limb([P(4.2, -4.5, 0.75), P(6.4, -5.2, 0.5), P(8.0, -5.3, 0.45)], [0.62, 0.5, 0.52]), 0.12),
            ("add", _limb([P(11.2, -3.2, 2.0), P(13.2, -3.8, 1.2), P(14.3, -3.9, 0.85)], [1.0, 0.72, 0.66]), 0.35),  # forearm to knee
            ("add", _limb([P(14.3, -3.9, 0.85), P(12.6, -4.8, 0.55), P(11.2, -4.9, 0.45)], [0.66, 0.5, 0.52]), 0.12),
            ("add", _limb([P(12.6, 0.1, 2.4), P(14.9, 0.3, 1.9), P(16.2, -0.2, 0.5), P(16.9, -0.8, -0.3)], [1.1, 0.75, 0.58, 0.56]), 0.35)]
    for a, b in ((P(8.0, -5.3, 0.45), P(9.3, -5.1, 0.35)), (P(11.2, -4.9, 0.45), P(9.95, -4.6, 0.35))):  # cloven hooves
        s = np.cross(_n(b - a), (0, 0, 1.0))
        for o in (-1, 1):
            ops.append(("add", _limb([a + s * o * 0.25, b + s * o * 0.3], [0.5, fp(0.4, 0.5)], 2), 0.08))
    # head: poll, cheeks, tapering muzzle, turned out and to the front
    hc = P(14.3, -3.4, 9.9)
    m = _n(np.array([sx * 0.62, -1.0, -0.42]))
    lat = _n(np.cross(m, (0, 0, 1.0)))
    up = np.cross(lat, m)
    Q = lambda a, b, c: hc + m * a + lat * b + up * c  # noqa: E731
    ops += [("add", _limb([P(14.0, -2.8, 9.0), hc], [1.25, 1.3], 2), 0.4),
            ("add", _limb([Q(0, 0, 0), Q(1.3, 0, -0.1), Q(2.7, 0, -0.25), Q(3.7, 0, -0.3)], [1.3, 1.08, 0.78, 0.74]), 0.35),
            ("add", _limb([Q(0.3, 0, -0.75), Q(2.0, 0, -0.85), Q(3.3, 0, -0.75)], [0.85, 0.62, 0.52], 3), 0.25)]
    f.apply_ops(ops)
    # coat: short strokes of hair on the barrel and haunch, a ruff of longer hair down the neck
    def lay(tp, flow):
        g = _grad(f, tp)
        fl = np.asarray(flow, float)
        return g, _n(fl - g * float(fl @ g))
    cuts, locks = [], []
    if not config.FDM:
        for i, x in enumerate(np.arange(2.2, 12.4, 0.62)):
            for j in range(9):
                a = math.radians(-100 + 24 * j + 12 * (i % 2) + rng.uniform(-5, 5))  # round the barrel, belly to back
                tp = f.surface_point(P(x, -0.9, 3.0), (0, -math.cos(a), math.sin(a)), t_max=4.5)
                if tp is None or tp[2] < z0 + 0.8:
                    continue
                g, d = lay(tp, (-sx * 1.0, 0, -0.55))
                cuts.append(("sub", _limb([tp - d * 0.55 + g * 0.12, tp + g * 0.03, tp + d * 0.55 + g * 0.12], [0.1, 0.17, 0.1], 2), 0.12))
    axis = [P(12.3, -1.7, 4.8), P(13.1, -1.9, 6.0), P(13.7, -2.2, 7.2), P(13.9, -2.6, 8.3)]
    for i, o in enumerate(axis):
        for j in range(11):
            a = 2 * math.pi * (j + 0.5 * (i % 2)) / 11
            rd = np.array([math.cos(a), math.sin(a), 0.1])
            p = f.surface_point(o, rd, t_max=3.6)
            if p is None:
                continue
            g, d = lay(p, (-sx * 0.45, 0.05, -1.0))
            ln = rng.uniform(1.5, 2.1)
            locks.append(_limb([p - g * 0.3 - d * 0.3, p - g * 0.08 + d * ln * 0.5, p + d * ln - g * 0.05], [0.46, 0.45, fp(0.28, 0.45)], 3))
    f.apply_ops(cuts)
    for q in locks:
        f.add(q, k=0.2)
    f.add(_limb([P(2.0, 1.6, 3.6), P(1.2, 2.1, 3.0)], [0.6, 0.5], 2), k=0.2)
    # face
    det = [("sub", _limb([Q(1.5, 0.95, -0.72), Q(3.2, 0.72, -0.68), Q(4.3, 0.0, -0.66), Q(3.2, -0.72, -0.68), Q(1.5, -0.95, -0.72)], [0.12] * 5, 4), 0.06)]
    for o in (-1, 1):
        det += [("sub", Ellipsoid(Q(1.05, o * 0.98, 0.42), (0.42,) * 3), 0.12), ("add", Sphere(Q(1.05, o * 0.84, 0.4), 0.4), 0.02),
                ("add", _limb([Q(0.5, o * 0.95, 0.75), Q(1.1, o * 0.95, 0.9), Q(1.7, o * 0.72, 0.62)], [0.3, 0.3, 0.26], 3), 0.1),
                ("sub", Sphere(Q(4.25, o * 0.36, 0.05), 0.17), 0.05)]
        # ears, out and back below the antlers
        b0, tip = Q(-0.25, o * 0.95, 0.45), Q(-0.9, o * 2.9, 0.75)
        opn = _n(m * 0.7 + up * 0.35 + lat * o * 0.3)
        det += [("add", FlatCone(b0, tip, 0.72, config.r_feature(0.32), fp(0.72, 1.05), side=np.cross(opn, tip - b0), rr=0.25), 0.15)]
        if not config.FDM:
            det.append(("sub", _limb([b0 + (tip - b0) * 0.3 + opn * 0.5, b0 + (tip - b0) * 0.8 + opn * 0.46], [0.3, 0.16], 2), 0.1))
        # antlers: a beam curving back, out and up, with brow, trez and crown tines
        r0, r1 = fp(0.55, 0.64), fp(0.36, 0.54)
        B = [Q(-0.05, o * 0.5, 1.0), Q(-0.85, o * 1.25, 2.4), Q(-1.0, o * 2.15, 4.0), Q(-0.3, o * 2.45, 5.8)]
        det += [("add", _limb([B[0] - up * 0.2, B[0] + up * 0.15], [0.78, 0.74], 2), 0.1), ("add", _limb(B, [r0, r0, r0 * 0.92, r1]), 0.08)]
        for a, d, L in ((0.16, m * 1.0 + up * 0.35 + lat * o * 0.25, 1.9), (0.5, m * 0.9 + up * 0.6 + lat * o * 0.1, 1.9), (0.74, up * 0.9 - m * 0.35 + lat * o * 0.75, 1.7)):
            q = np.array(spline(B, 10))[int(a * 30)]
            d = _n(d)
            det.append(("add", _limb([q, q + d * L * 0.6, q + d * L + up * 0.45], [r0 * 0.95, r0 * 0.85, r1], 3), 0.12))
    f.apply_ops(det)


# wing stations: shoulder, elbow, wrist, end of the hand (left side), with the direction and length of the flight feathers
W_S = np.array([0.0, 0.30, 0.64, 1.0])
W_P = np.array([(2.8, 1.6, 25.6), (8.2, 3.4, 26.8), (13.2, 1.4, 31.6), (16.4, 0.6, 31.8)])
W_R = ([0, 0.12, 0.3, 0.42, 0.64, 0.8, 1.0], [2.2, 1.85, 1.3, 1.45, 1.25, 1.0, 0.65])
D_S = np.array([0.0, 0.16, 0.30, 0.48, 0.64, 0.76, 0.88, 1.0])
D_V = np.array([(0.10, 0, -1.0), (0.12, 0, -1.0), (0.14, 0, -0.98), (0.20, 0, -0.98), (0.32, 0, -0.95), (0.50, 0, -0.86), (0.74, 0, -0.66), (0.98, 0, -0.18)])
D_L = np.array([7.0, 8.6, 10.0, 11.6, 13.0, 13.2, 11.4, 8.4])


def _wing(f, sx, H, rng):
    M = np.array([sx, 1.0, 1.0])
    line = np.array(spline(list(W_P), 12))
    ls = np.interp(np.linspace(0, 1, len(line)), [0, 1 / 3, 2 / 3, 1], W_S)
    at = lambda T, s, S: np.array([np.interp(s, S, T[:, i]) for i in range(3)])  # noqa: E731
    rad = lambda s: float(np.interp(s, *W_R))  # noqa: E731

    def frame_at(s):
        p = at(line, s, ls)
        N = _n((1 - s) * np.array([-0.05, -1.0, -0.12]) + s * np.array([-0.32, -0.95, 0.0]))  # ventral face, cupped forward
        d = at(D_V, s, D_S)
        d = _n(d - N * float(d @ N))
        return (p + (0, 0, H)) * M, d * M, N * M, float(np.interp(s, D_S, D_L))
    t = config.fdm_pick(0.42, 0.7)
    fine = np.linspace(0, 1, 60)
    ops = [("add", Tube([frame_at(s)[0] for s in fine], [rad(s) for s in fine], exact=True), 0.6)]
    ss = list(np.linspace(0.05, 0.62, 16)) + list(np.linspace(0.66, 1.0, 10))
    for i, s in enumerate(ss):  # tertials and secondaries, then slotted primaries
        p, d, N, L = frame_at(s)
        prim = i >= 16
        side = np.cross(d, N) * sx
        ops.append(("add", _feather(p, d, N + side * 0.16, L * (1 + rng.uniform(-0.03, 0.03)), 1.05 if prim else 1.1, t, lift=0.9 if prim else 0.5,
                                    sweep=(-0.7 if prim else 0.2) * sx, barbs=0.13, point=3.2 if prim else 6.0), 0.03))
    for face in (1, -1):  # coverts, three rows on each face
        for frac, off, n, w in ((0.52, 0.42, 22, 0.98), (0.35, 0.72, 24, 0.88), (0.2, 0.98, 26, 0.78)):
            for j in range(n):
                s = 0.03 + 0.95 * (j + 0.5 * (n == 24)) / n
                p, d, N, L = frame_at(s)
                k = float(np.interp(s, [0, 0.8, 1.0], [1.0, 1.0, 0.75]))
                side = np.cross(d, N) * sx
                ops.append(("add", _feather(p + N * face * off * k - d * 0.15, d - N * face * 0.05, N * face + side * 0.14 * face,
                                            L * frac * k * rng.uniform(0.94, 1.06), w * (0.8 + 0.2 * k), config.fdm_pick(0.36, 0.45),
                                            lift=0.12, barbs=0.09, point=5.0), 0.04))
        for j in range(26):  # marginal coverts rolling over the leading edge
            s = 0.05 + 0.93 * j / 26
            p, d, N, L = frame_at(s)
            for u, l_ in ((0.55, 2.5), (-0.35, 2.3)):
                o = _n(N * face * math.sqrt(1 - u * u) - d * u)
                ops.append(("add", _feather(p + o * (rad(s) - 0.16), d + o * 0.04, o, l_, 0.86, 0.3, lift=0.05, point=3.0), 0.05))
    f.apply_ops(ops)


def _foot(f, hc, c0, ank, sx, up0, s=1.12):
    """An eagle's foot closed over the stag's haunch: every toe follows the hide out from c0. hc: a point inside the haunch."""
    fp = config.fdm_pick
    ops, toes, late = [], [], []
    for a, reach in ((-58, 84), (-12, 78), (34, 80), (178, 62)):  # bearing from straight ahead, degrees down the flank
        fwd = np.array([sx * math.sin(math.radians(a)), -math.cos(math.radians(a)), 0])
        path = []
        for q in np.linspace(0.12, 1.0, 5):
            b = math.radians(reach) * q
            d = up0 * math.cos(b) + fwd * math.sin(b)
            tp = f.surface_point(hc, d, t_max=5.5)
            if tp is not None:
                path.append((tp, _grad(f, tp)))
        toes.append(path)
    ops.append(("add", _limb([ank, (ank + c0) / 2 + (0, 0.1, 0), c0 + up0 * 0.6], [1.0, 0.9, 1.05]), 0.25))
    ops.append(("add", Sphere(c0 + up0 * 0.55, 1.1 * s), 0.25))
    for path in toes:
        rs = np.array([0.9, 0.76, 0.7, 0.62])[:len(path) - 1] * s
        Q = [p + g * r * 0.72 for (p, g), r in zip(path[:-1], rs)]
        ops.append(("add", _limb(Q, rs), 0.18))
        for i in (1, 2, 3):
            if i < len(Q):
                ops.append(("add", Sphere(Q[i], rs[i] * 1.14), 0.15))
        p, g = path[-1]
        d = _n(p - path[-2][0])
        e = Q[-1]
        ops.append(("add", _limb([e + g * 0.1, e + d * 0.9 + g * 0.55, e + d * 1.9 + g * 0.4, e + d * 2.7 - g * 0.7], [0.5 * s, 0.44 * s, fp(0.38, 0.52), fp(0.26, 0.5)], 5), 0.04))
        if not config.FDM:  # scutes over the toe
            D_ = np.array(spline(Q, 4))
            for i in range(1, len(D_) - 1):
                dd = _n(D_[i + 1] - D_[i - 1])
                gg = _n(np.interp(i / (len(D_) - 1), [0, 1], [0, 1]) * path[-1][1] + (1 - i / (len(D_) - 1)) * up0)
                gg = _n(gg - dd * float(gg @ dd))
                lt = np.cross(dd, gg)
                rr = float(np.interp(i / (len(D_) - 1), np.linspace(0, 1, len(rs)), rs)) * 1.04
                late.append(("sub", _limb([D_[i] + (gg * math.cos(b) + lt * math.sin(b)) * rr - dd * 0.14 * math.cos(b) for b in np.linspace(-1.1, 1.1, 5)], [0.1] * 5, 2), 0.05))
    f.apply_ops(ops)
    if not config.FDM:  # scutes across shank and toes
        cuts = late
        ax = _n(c0 - ank)
        for t in np.linspace(0.1, 0.85, 6):
            m = ank + (c0 - ank) * t
            cuts.append(("sub", _limb([m + np.array([math.sin(b) * 0.98, -math.cos(b) * 0.98, 0]) - ax * 0.12 * math.cos(b) for b in np.linspace(-1.2, 1.2, 5)], [0.1] * 5, 2), 0.05))
        f.apply_ops(cuts)


def _lock(p, d, bend, ln, r):
    """A pointed lock of mane from p along d, its end carried by bend."""
    p, d, bend = np.asarray(p, float), _n(d), np.asarray(bend, float)
    return _limb([p - d * 0.5, p + d * ln * 0.35 + bend * 0.1, p + d * ln * 0.72 + bend * 0.5, p + d * ln + bend],
                 [r, r * 1.05, r * 0.72, config.fdm_pick(0.34, 0.54)], 3)


def _head(f, hc, HM, s, rng):
    """The roaring lion's head, after the mane is on."""
    fp = config.fdm_pick
    L = lambda x, y, z: hc + s * (HM @ np.array([x, y, z], float))  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(L(*q), np.asarray(rad, float) * s, HM if rr is None else HM @ rr)  # noqa: E731
    T = lambda pts, rs, n=4: _limb([L(*q) for q in pts], [r * s for r in rs], n)  # noqa: E731
    k = s
    piv = np.array([0, -0.15, -0.55])
    Rj = rot_matrix(36, 0, 0)
    J = lambda x, y, z: tuple(piv + Rj @ (np.array([x, y, z], float) - piv))  # noqa: E731
    ops = [("add", E((0, 0.2, 0.15), (1.4, 1.4, 1.25)), 0.3 * k), ("add", E((0, -0.7, 0.55), (1.0, 0.7, 0.6)), 0.35 * k),
           ("add", T([(0, -0.8, 0.45), (0, -1.6, 0.2), (0, -2.25, 0.02)], [0.72, 0.62, 0.52]), 0.3 * k)]  # broad nose bridge
    for x in (-1, 1):
        ops += [("add", E((x * 1.05, -0.45, -0.22), (0.62, 0.95, 0.66)), 0.45 * k), ("add", E((x * 0.46, -2.0, -0.32), (0.56, 0.6, 0.42)), 0.18 * k)]
    ops += [("sub", E((0, -1.75, -1.12), (0.68, 1.35, 0.5), rot_matrix(17, 0, 0)), 0.12 * k),
            ("add", Ellipsoid(L(*J(0, -1.15, -0.95)), np.array([0.78, 1.15, 0.36]) * s, HM @ Rj), 0.25 * k),
            ("add", Ellipsoid(L(*J(0, -1.95, -0.98)), np.array([0.5, 0.42, 0.42]) * s, HM @ Rj), 0.18 * k),
            ("sub", Ellipsoid(L(*J(0, -1.25, -0.52)), np.array([0.5, 1.1, 0.26]) * s, HM @ Rj), 0.1 * k),
            ("add", T([J(0, -0.4, -0.62), J(0, -1.2, -0.62), J(0, -1.75, -0.5)], [0.36, 0.34, 0.27]), 0.05 * k)]  # tongue
    ops += [("add", E((0, -2.5, 0.06), (0.5, 0.2, 0.2)), 0.08 * k), ("add", E((0, -2.52, -0.12), (0.24, 0.18, 0.2)), 0.08 * k), ("sub", T([(0, -2.62, -0.2), (0, -2.52, -0.55)], [0.055, 0.055], 2), 0.04 * k)]
    for x in (-1, 1):
        ops += [("sub", E((x * 0.27, -2.7, 0.0), (0.14, 0.13, 0.08)), 0.03 * k),
                ("sub", E((x * 0.72, -1.38, 0.3), (0.42, 0.4, 0.27), rot_matrix(0, -x * 22, 0)), 0.1 * k),
                ("add", Sphere(L(x * 0.72, -1.17, 0.29), 0.31 * s), 0.02 * k),
                ("add", T([(x * 0.22, -1.62, 0.44), (x * 0.65, -1.45, 0.66), (x * 1.18, -0.95, 0.92)], [0.22, 0.32, 0.26]), 0.28 * k),  # brow, angled in
                ("add", T([(x * 0.42, -1.72, 0.06), (x * 0.78, -1.42, 0.0), (x * 1.08, -1.05, 0.2)], [0.12, 0.13, 0.12]), 0.06 * k),  # lower lid
                ("add", T([(x * 0.62, -2.28, -0.42), (x * 0.86, -1.7, -0.52), (x * 0.92, -1.05, -0.75), (x * 0.82, -0.75, -1.2)], [0.15, 0.17, 0.17, 0.15]), 0.07 * k),  # lip
                ("add", T([J(x * 0.6, -0.9, -0.68), J(x * 0.52, -1.55, -0.66), J(x * 0.3, -2.1, -0.68)], [0.15, 0.15, 0.14]), 0.07 * k),
                ("add", T([(x * 0.4, -2.12, -0.55), (x * 0.4, -2.2, -0.95), (x * 0.36, -2.1, -1.3)], [0.18, 0.16, fp(0.11, 0.2)]), 0.04 * k),  # canines
                ("add", T([J(x * 0.36, -1.98, -0.72), J(x * 0.37, -2.08, -0.38), J(x * 0.35, -2.02, -0.05)], [0.18, 0.15, fp(0.11, 0.2)]), 0.04 * k)]
        if not config.FDM:
            for j in range(3):  # snarl folds from the nose to the cheek, whisker pits
                ops.append(("sub", T([(x * 0.16, -1.72 - 0.17 * j, 0.62 - 0.1 * j), (x * 0.5, -1.72 - 0.17 * j, 0.3 - 0.1 * j)], [0.06, 0.06], 2), 0.05 * k))
                ops += [("sub", Sphere(L(x * (0.74 + 0.06 * i), -2.42 + 0.22 * i, -0.18 - 0.13 * j), 0.045 * s), 0.03 * k) for i in range(3)]
            for j in range(3):  # cheek teeth
                ops.append(("add", T([(x * 0.55, -1.75 + 0.32 * j, -0.58), (x * 0.55, -1.75 + 0.32 * j, -0.88)], [0.15, 0.09], 2), 0.03 * k))
    for j in range(4):  # incisors
        ops.append(("add", Sphere(L((j - 1.5) * 0.15, -2.28, -0.64), 0.13 * s), 0.03 * k))
        ops.append(("add", Sphere(L(*J((j - 1.5) * 0.13, -2.12, -0.55)), 0.12 * s), 0.03 * k))
    f.apply_ops(ops)
    det = []
    for x in (-1, 1):
        det.append(("sub", Sphere(L(x * 0.74, -1.5, 0.27), 0.09 * s), 0.02 * k))
        for j in range(8):  # short locks framing the face
            a = math.radians(-82 + 24 * j)
            det.append(("add", _lock(L(x * 1.32 * math.cos(a), -0.05, 0.05 + 1.3 * math.sin(a)), HM @ np.array([x * 0.9 * math.cos(a), 0.55, 0.8 * math.sin(a) - 0.1]),
                                     HM @ np.array([0, 0.7, -0.4]), 2.7, 0.78), 0.14))
        b0, tip = L(x * 1.0, 0.15, 0.9), L(x * 1.78, 0.35, 1.6)  # round ears
        op = HM @ _n(np.array([x * 0.35, -0.9, 0.2]))
        t = fp(1.0, 1.25)
        det += [("add", FlatCone(b0, tip, 1.3, 0.95, t, side=np.cross(op, tip - b0), rr=0.35), 0.25),
                ("sub", Ellipsoid(tip - (tip - b0) * 0.15 + op * (t * 0.5 + 0.12), (0.66, 0.66, 0.5), _basis(op, tip - b0)), 0.15)]
    for j in range(5):  # beard
        det.append(("add", _lock(L(*J(-0.5 + 0.25 * j, -1.1 + 0.12 * abs(j - 2), -1.2)), HM @ np.array([0.15 * (j - 2), 0.1, -1.0]), (0, 0.7, -0.2), 2.5 - 0.25 * abs(j - 2), 0.66), 0.18))
    f.apply_ops(det)


def build(seed=1919):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp = config.fdm_pick
    rng = np.random.default_rng(seed)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-25.0, -23.2, H - 0.6), (25.0, 23.2, H + 39.5), config.vox(0.155))
    _crag(f, H, seed)
    out_ = _n(np.array([0, -0.9, 0.44]))  # the tablet leans back on the block in front
    upv = _n(np.cross(out_, (1.0, 0, 0)))
    upv = upv if upv[2] > 0 else -upv
    acr = np.cross(upv, out_)
    roll = math.radians(-7)
    _tablet(f, P(0.2, -11.6, 4.0), np.stack([acr * math.cos(roll) + upv * math.sin(roll), upv * math.cos(roll) - acr * math.sin(roll), out_], 1))
    for sx in (-1, 1):
        _stag(f, sx, H, seed + sx)
    # ---- body, also alone in b, where feather roots are found
    tail, chest = P(0, 4.4, 16.4), P(0, -0.4, 24.2)
    ax = _n(chest - tail)
    BM = np.stack([np.array([1.0, 0, 0]), np.cross(ax, (1.0, 0, 0)), ax], 1)
    hc = P(0.2, -3.9, 31.4)
    neck = [P(0, 0.4, 25.4), P(0, -0.8, 28.2), hc + (0, 1.6, -0.4)]
    b = Field((-18.5, -12.0, H + 8.0), (18.5, 12.0, H + 39.0), config.vox(0.3))
    ops = [("add", Ellipsoid((tail + chest) / 2, (4.0, 3.9, 6.6), BM), 0.0), ("add", Ellipsoid(chest + (0, -0.7, -0.9), (4.3, 3.7, 4.4), BM), 1.6),
           ("add", Ellipsoid(tail + (0, 0.2, 0), (2.5, 1.9, 3.0), BM), 1.2), ("add", _limb(neck, [3.5, 3.2, 2.9]), 1.4)]
    legs = []
    for sx in (-1, 1):
        ops.append(("add", _limb([P(sx * 1.4, -2.4, 23.4), P(sx * 2.8, -0.8, 25.2), P(sx * 4.2, 1.6, 26.0)], [2.2, 2.1, 1.8]), 1.0))  # pectoral
        hp, kn, an = P(sx * 2.5, 1.8, 18.4), P(sx * 4.0, -1.7, 15.6), P(sx * 4.5, 0.6, 12.0)
        legs.append((sx, hp, kn, an))
        ops += [("add", _limb([hp, (hp + kn) / 2, kn], [2.8, 2.6, 1.95]), 0.9), ("add", _limb([kn, (kn + an) / 2, an], [1.95, 1.45, 1.0]), 0.5)]
    arm = {}
    for sx in (-1, 1):
        arm[sx] = [q * (sx, 1, 1) + (0, 0, H) for q in np.array(spline(list(W_P), 12))]
        ops.append(("add", Tube(arm[sx], np.interp(np.interp(np.arange(37), [0, 12, 24, 36], W_S), *W_R), exact=True), 0.6))
    b.apply_ops(ops)
    f.apply_ops(ops)
    for sx, _hp, _kn, an in legs:
        hc_ = np.array([sx * 4.4, -0.7, H + SLAB + 3.2])
        up0 = np.array([0, 0.0, 1.0])
        _foot(f, hc_, np.array([sx * 4.4, -0.7, H + SLAB + 6.2]), an, sx, up0)
    for sx in (-1, 1):
        _wing(f, sx, H, rng)
    # ---- tail, fanned down the rock behind
    root = tail + np.array([0, 0.9, -0.8])
    down = _n(np.array([0, 0.62, -0.78]))
    tn = _n(np.array([0, 0.78, 0.62]))
    lat = np.array([1.0, 0, 0])
    for j in (-5, 5, -4, 4, -3, 3, -2, 2, -1, 1, 0):
        a = math.radians(9.5 * j)
        f.add(_feather(root + lat * 0.28 * j - tn * 0.09 * abs(j), down * math.cos(a) + lat * math.sin(a), tn + lat * 0.12 * np.sign(j), 12.6 - 0.12 * abs(j), 1.2,
                       fp(0.42, 0.7), lift=1.0, barbs=0.13, point=7.0), k=0.03)
    for face in (1, -1):
        for r_, L in ((0.5, 6.2), (0.85, 4.0)):
            for j in np.linspace(-4, 4, 8):
                a = math.radians(9.0 * j)
                f.add(_feather(root + lat * 0.3 * j + tn * face * (r_ - 0.05 * abs(j)), down * math.cos(a) + lat * math.sin(a), tn * face, L, 0.95, fp(0.36, 0.45), barbs=0.09), k=0.05)

    # ---- contour feathers, laid along the form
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
                tp = b.surface_point(o, u * math.cos(t) + v * math.sin(t), t_max=t_max)
                if tp is None or (skip is not None and skip(tp)):
                    continue
                g = _grad(b, tp)
                fl = np.asarray(flow, float) - g * float(np.asarray(flow, float) @ g)
                if np.linalg.norm(fl) < 0.2:
                    continue
                f.add(_feather(tp - g * 0.18, _n(fl) + g * 0.07, g, L * rng.uniform(0.9, 1.12), w, 0.3, lift=lift, point=2.8), k=k)
    near_wing = lambda q: abs(q[0]) > 4.9  # noqa: E731
    shingle(tail, chest + ax * 1.0, 4.0, -ax, 1.15, 2.4, 0.84, skip=near_wing)
    shingle(chest + ax, chest + ax * 2.6, 3.6, (0, -0.1, -1.0), 0.9, 2.6, 0.74, lift=0.25, skip=near_wing)
    for sx, hp, kn, an in legs:
        shingle(hp, kn, 2.6, _n(kn - hp) + _n(an - kn) * 0.7, 1.15, 2.3, 0.74, skip=lambda q, sx=sx: q[0] * sx < 1.2)
        shingle(kn, kn + (an - kn) * 0.75, 1.6, _n(an - kn), 0.85, 2.1, 0.62, lift=0.3)
        for i in range(1, 12, 2):  # shoulder, out to the elbow
            q = arm[sx][i]
            shingle(q, q + (arm[sx][i + 1] - q) * 0.3, 2.1 if i < 15 else 1.5, (sx * 0.25, 0.1, -1.0), 3.0, 2.1 - 0.02 * i, 0.68 - 0.004 * i, t_max=3.4)
    # ---- mane: rings of locks from the nape forward, so the front ones lie on top
    s = 1.95
    HM = rot_matrix(3, 0, -12)
    A0, A1 = hc + HM @ np.array([0, 0.5, 0.0]), P(0, 0.6, 26.6)
    mass = [("add", Ellipsoid(hc + HM @ np.array([0, 1.9, -0.1]), (4.0, 3.0, 4.0), HM), 1.2), ("add", Ellipsoid(P(0, -1.4, 27.0), (4.2, 3.3, 3.8)), 1.4)]
    b.apply_ops(mass)
    f.apply_ops(mass)
    locks = []
    for i, z in enumerate(np.linspace(23.4, 29.6, 6)):  # down the throat and breast, the upper rows on top
        for x in np.linspace(-3.6, 3.6, 8) + (0.26 if i % 2 else -0.26):
            p = b.surface_point(P(0.55 * x, 0.0, z), (0.2 * x, -1.0, 0), t_max=7.0)
            if p is not None:
                locks.append(_lock(p + (0, 0.3, 0), (0.12 * x, -0.25, -1.0), (rng.uniform(-0.45, 0.45), 0.35, -0.2), rng.uniform(2.9, 3.8), 0.78))
    rings = 7
    for i in range(rings - 1, -1, -1):
        q = i / (rings - 1)
        o = A0 + (A1 - A0) * q
        axm = _n((HM @ np.array([0, 1.0, 0])) * (1 - q) + np.array([0, 0.35, -0.95]) * q)
        uu = _n(np.cross((1.0, 0, 0), axm))
        vv = np.cross(axm, uu)
        n = 17 + i % 2
        for j in range(n):
            a = 2 * math.pi * (j + 0.5 * (i % 2)) / n + rng.uniform(-0.08, 0.08)
            rd = uu * math.cos(a) + vv * math.sin(a)
            p = b.surface_point(o, rd, t_max=5.6)
            if p is None or (rd[1] < -0.4 and i > 1):
                continue
            low = max(0.0, -rd[2])
            d = axm * (0.45 + 0.35 * q - 0.3 * low) + rd * (0.95 - 0.6 * q) + np.array([0, 0, -0.1 - 0.7 * low - 0.3 * q])
            locks.append(_lock(p - rd * 0.6, d, HM @ np.array([rng.uniform(-0.4, 0.4), 0.7, -0.7]), (3.6 + 0.6 * q + 0.8 * low) * rng.uniform(0.85, 1.15), 0.92 * rng.uniform(0.85, 1.1)))
    for q in locks:
        f.add(q, k=0.15)
    _head(f, hc, HM, s, rng)
    if config.FDM:
        # round the knife edges a 0.4 mm nozzle cannot draw, and thicken everything
        f.d = gaussian_filter(np.clip(f.d, -1.0, 1.0), 0.9) - 0.13
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    rim = np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 6, R_top - 0.3, R - 0.2)
    f.d = np.maximum(f.d, rim).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    HEAD_TOP = float(hc[2] + 1.4 * s - H)
    base, _ = textured_base(D, "rocky", seed=seed)
    out = base
    for q in f.to_manifold().decompose():  # scree stands on the plate by itself; anything else loose is a sliver
        if q.bounding_box()[2] < H - 0.05:
            out = out + q
        elif q.volume() > 0.5:
            print("loose piece", round(q.volume(), 2), [round(float(t), 1) for t in q.bounding_box()])
    return out


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP

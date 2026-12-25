"""Peryton, Large, 50 mm base: half stag, half bird of prey, and it casts the shadow of a man. It rears on a mountain
ledge with its talons locked on the rock, forehooves striking, wings thrown up and antlers high, bellowing.

Detail pass: a body of its own, no longer the Griffon (`griffon.py`) with the head swapped, which left it a lion's
trunk, paws and tufted tail.
- Forequarters of a stag: shoulders, a long upright neck with a shaggy rutting mane down to the brisket, a coat of
  short locks, jointed forelegs with cloven hooves and dewclaws.
- Hindquarters of an eagle: contour feathers from the ribs back, feathered thighs, bare scaled shanks, hooked talons
  and a fanned tail.
- Wings: an arm under slotted primaries and secondaries, with coverts on both faces.
- Head: long muzzle with a dropped jaw, fangs, tongue, nostrils, preorbital pits, lidded eyes and cupped ears.
- Antlers: beams that taper from a burr through brow, bez and trez tines to a three-point crown, furrowed lengthwise.

Base (rocky): the shadow in front of it, sunk into the bare rock with a crisp edge so that a dark wash settles in it, is
that of a walking man. Beside it lie the last traveller's helm, sword and skull; behind is a nest with two eggs.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import gaussian_filter, label

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise2, Noise3, Sphere, rot_matrix, smin
from detailed.bodyfur import LockFur
from detailed.canine import FurRegion, _n, fur_pass
from detailed.thunderbird import _feather, _foot, _grad, _limb, _shard
from detailed.undead import skull_ops, spline

META = {"name": "Peryton", "diam": 50.0, "size": "L", "height": 34.0, "color": (120, 96, 72)}
TAGS = {"category": "monster", "race": "peryton", "creature_type": "monstrosity", "role": "predator",
        "weapons": ["antlers", "talons", "hooves"], "gear": [], "armor": "none",
        "features": ["stag head", "antlers", "feathered wings", "talons", "cloven hooves", "mane", "fan tail", "human shadow"],
        "pose": "rearing on a ledge, wings raised, bellowing"}
HEAD_TOP = None

# wing: shoulder, elbow, wrist, end of the hand (left side, z above the base top)
W_P = np.array([(2.3, 0.4, 21.4), (7.6, 4.6, 24.0), (12.0, 2.6, 31.0), (14.6, 4.4, 38.4)])
W_S = np.array([0.0, 0.30, 0.62, 1.0])
D_S = np.array([0.0, 0.16, 0.30, 0.48, 0.62, 0.78, 0.92, 1.0])
D_V = np.array([(0.10, 0.6, -0.9), (0.25, 0.6, -0.8), (0.45, 0.6, -0.65), (0.72, 0.55, -0.42), (0.9, 0.5, -0.05), (0.72, 0.4, 0.55), (0.46, 0.3, 0.85), (0.22, 0.2, 0.97)])
D_L = np.array([5.5, 6.8, 8.0, 8.9, 9.6, 10.4, 11.0, 11.2])
ARM = ([0, 0.12, 0.3, 0.42, 0.62, 0.8, 1.0], [1.9, 1.6, 1.15, 1.25, 1.05, 0.8, 0.52])


def _wing(f, sx, H, rng):
    M = np.array([sx, 1.0, 1.0])
    line = np.array(spline(list(W_P), 12))
    ls = np.interp(np.linspace(0, 1, len(line)), [0, 1 / 3, 2 / 3, 1], W_S)
    at = lambda T, s, S: np.array([np.interp(s, S, T[:, i]) for i in range(3)])  # noqa: E731

    def frame_at(s):
        p = at(line, s, ls)
        N = _n((1 - s) * np.array([0.25, -0.85, -0.45]) + s * np.array([-0.5, -0.86, 0.1]))  # underside, cupped forward
        d = at(D_V, s, D_S)
        d = _n(d - N * float(d @ N))
        return (p + (0, 0, H)) * M, d * M, N * M, float(np.interp(s, D_S, D_L))
    t = config.fdm_pick(0.42, 0.62)
    fine = np.linspace(0, 1, 40)
    ops = [("add", _limb([frame_at(s)[0] for s in fine], np.interp(fine, *ARM), 2), 0.5)]
    for i, s in enumerate(list(np.linspace(0.07, 0.60, 12)) + list(np.linspace(0.65, 1.0, 9))):  # flight feathers
        p, d, N, L = frame_at(s)
        prim = i >= 12
        side = np.cross(d, N) * sx
        ops.append(("add", _feather(p, d, N + side * 0.16, L * (1 + rng.uniform(-0.03, 0.03)), 0.92 if prim else 1.05, t, lift=0.8 if prim else 0.4,
                                    sweep=(-0.6 if prim else 0.2) * sx, barbs=0.13, point=3.0 if prim else 5.0), 0.03))
    for face in (1, -1):
        for frac, off, n, w in ((0.54, 0.38, 17, 0.92), (0.36, 0.66, 19, 0.8), (0.21, 0.9, 21, 0.7)):  # coverts
            for j in range(n):
                s = 0.03 + 0.95 * (j + 0.5 * (n == 19)) / n
                p, d, N, L = frame_at(s)
                k = float(np.interp(s, [0, 0.8, 1.0], [1.0, 0.95, 0.65]))
                side = np.cross(d, N) * sx
                ops.append(("add", _feather(p + N * face * off * k - d * 0.15, d - N * face * 0.05, N * face + side * 0.14 * face, L * frac * k * rng.uniform(0.94, 1.06), w * (0.8 + 0.2 * k),
                                            config.fdm_pick(0.34, 0.45), lift=0.12, barbs=0.09, point=4.0), 0.04))
        for j in range(25):  # marginal coverts over the leading edge
            s = 0.04 + 0.94 * j / 25
            p, d, N, L = frame_at(s)
            r = float(np.interp(s, *ARM))
            for u, l_ in ((0.62, 1.4), (-0.25, 1.5)):
                o = _n(N * face * math.sqrt(1 - u * u) - d * u)
                ops.append(("add", _feather(p + o * (r + 0.02), d + o * 0.08, o, l_, 0.62, 0.32, lift=0.1), 0.05))
    f.apply_ops(ops)


def _man(x, y):
    """Plan distance to the shadow: a walking man, his feet toward the ledge and his head toward the rim."""
    o, a = np.array([0.0, -2.6]), math.radians(-8)  # origin between the feet, lean of the body axis
    c, s = math.cos(a), math.sin(a)
    u, v = (x - o[0]) * c - (y - o[1]) * s, -(x - o[0]) * s - (y - o[1]) * c

    def cap(p, q, r0, r1):
        bx, by = q[0] - p[0], q[1] - p[1]
        t = np.clip(((u - p[0]) * bx + (v - p[1]) * by) / (bx * bx + by * by), 0, 1)
        return np.hypot(u - p[0] - bx * t, v - p[1] - by * t) - (r0 + (r1 - r0) * t)
    d = cap((0.0, 9.0), (0.0, 12.6), 1.65, 2.1)  # trunk
    for q in (cap((-1.6, 13.5), (1.6, 13.5), 0.85, 0.85),  # shoulders
              cap((-0.75, 8.4), (-1.7, 4.4), 1.15, 0.85), cap((-1.7, 4.4), (-2.4, 0.2), 0.85, 0.6), cap((-2.4, 0.2), (-3.6, -0.1), 0.6, 0.45),  # legs
              cap((0.75, 8.4), (1.9, 4.6), 1.15, 0.85), cap((1.9, 4.6), (2.0, 0.4), 0.85, 0.6), cap((2.0, 0.4), (3.2, -0.1), 0.6, 0.45),
              cap((-2.3, 13.4), (-3.9, 10.6), 0.75, 0.6), cap((-3.9, 10.6), (-4.6, 7.6), 0.6, 0.48), cap((-4.6, 7.6), (-4.6, 6.7), 0.6, 0.4),  # arms
              cap((2.3, 13.4), (4.1, 11.0), 0.75, 0.6), cap((4.1, 11.0), (5.4, 8.6), 0.6, 0.48), cap((5.4, 8.6), (5.9, 7.9), 0.6, 0.4)):
        d = smin(d, q, 0.35)
    d = smin(d, cap((0, 14.0), (0, 15.2), 0.65, 0.65), 0.3)
    return np.minimum(d, np.hypot(u, (v - 16.6) / 1.15) - 1.35)


def _ground(H, R_top, seed):
    n1, n2, n3, n4 = Noise2(5.5, seed), Noise2(1.5, seed + 1), Noise2(7.0, seed + 2), Noise2(0.5, seed + 3)

    def fn(X, Y, Z):
        x, y = X[:, :, :1], Y[:, :, :1]
        x, y = np.broadcast_arrays(x, y)
        r = np.hypot(x, y)
        top = 1.15 + 0.16 * n1(x, y) + 0.12 * n2(x, y) + 0.05 * n4(x, y) - 0.32 * np.clip(1 - np.abs(n3(x, y)) / 0.05, 0, 1)
        man = _man(x, y)
        near = np.clip((1.2 - man) / 1.0, 0, 1)  # level the rock around the outline so that it reads
        top = top * (1 - near) + 1.18 * near
        top = np.where(man < 0, np.maximum(1.18 + man * 3.5, 0.62), top)
        top = top * np.clip((R_top - 0.25 - r) / 0.9, 0, 1) ** 0.5
        return np.maximum((Z - H - top) * 0.75, r - (R_top - 0.25))
    return Func(fn, (-R_top, -R_top, H - 0.6), (R_top, R_top, H + 1.9))


def _antler(f, L, sx, s, seed):
    """One antler in the frame L (a function local -> world); the tines curve up from a tapering beam."""
    fp = config.fdm_pick
    tip = fp(0.31, 0.5)
    nz = Noise3(0.5, seed)
    beam = [(0.8, 0.3, 0.9), (1.7, 1.2, 3.0), (3.7, 2.1, 5.6), (5.3, 1.7, 8.6), (5.5, 0.6, 11.4)]
    Q = np.array(spline(beam, 8))
    at = lambda t: Q[int(round(t * (len(Q) - 1)))]  # noqa: E731
    parts = [(beam, [0.86, 0.72, 0.64, 0.58, 0.5])]
    for t, (dx, dy, dz) in ((0.07, (0.5, -3.0, 1.7)), (0.27, (1.1, -2.7, 1.9)), (0.53, (0.7, -2.6, 2.4))):  # brow, bez, trez
        p = at(t)
        parts.append(([p, p + (dx * 0.55, dy * 0.62, dz * 0.22), p + (dx, dy, dz)], [0.54, 0.46, tip]))
    for dx, dy, dz in ((-1.3, -0.7, 2.9), (0.9, -1.5, 2.3), (1.5, 1.2, 2.5)):  # crown
        p = np.array(beam[-1])
        parts.append(([p - (0, 0, 0.3), p + (dx * 0.6, dy * 0.6, dz * 0.42), p + (dx, dy, dz)], [0.5, 0.45, tip]))
    for pts, rs in parts:
        W = [L(np.array(q) * (sx, 1, 1)) for q in pts]
        ax = _n(W[-1] - W[0])

        def fur(X, Y, Z, ax=ax):  # furrows along the beam
            h = (X * ax[0] + Y * ax[1] + Z * ax[2]) * 0.85
            return fp(0.17, 0.08) * (np.abs(nz(X - ax[0] * h, Y - ax[1] * h, Z - ax[2] * h)) - 0.3)
        f.add(Displace(_limb(W, rs, 6), fur, 0.15), k=0.22)
    b0 = np.array([0.8, 0.35, 1.05])
    for j in range(9):  # burr
        a = 2 * math.pi * j / 9
        f.add(Sphere(L((b0 + np.array([0.86 * math.cos(a), 0.86 * math.sin(a), -0.05])) * (sx, 1, 1)), 0.36), k=0.12)


def _hoof(f, ank, d, front):
    """Cloven hoof below the fetlock ank, pointing along d."""
    d, front = _n(np.asarray(d, float)), np.asarray(front, float)
    front = _n(front - d * float(front @ d))
    side = np.cross(front, d)
    R = np.stack([side, front, d], 1)
    f.add(Sphere(ank, 0.92), k=0.3)
    f.add(_limb([ank, ank + d * 1.3 + front * 0.35], [0.8, 0.86], 3), k=0.2)
    c = ank + d * 2.3 + front * 0.5
    f.add(Cone(c - d * 0.8, c + d * 0.85 + front * 0.25, 0.95, 1.12), k=0.08)
    f.sub(Box(c + d * 2.5, (3.0, 3.0, 1.5), 0.0, R), k=0.08)
    f.sub(Box(c + front * 1.0 + d * 0.5, (config.fdm_pick(0.17, 0.24), 1.0, 1.7), 0.05, R), k=0.08)
    for sg in (-1, 1):  # dewclaws
        f.add(Ellipsoid(ank + d * 0.55 - front * 0.75 + side * sg * 0.45, (0.38, 0.38, 0.62), R), k=0.1)


def _props(f, H, rng):
    """The last traveller's helm, sword and skull; the nest; grass."""
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    fp, rf = config.fdm_pick, config.r_feature
    # helm, tipped on its side: a domed shell with a brow band, comb and nasal
    c, R = P(12.6, -9.6, 2.9), rot_matrix(-58, 18, 40)
    G = lambda x, y, z: c + R @ np.array([x, y, z], float)  # noqa: E731
    f.add(Ellipsoid(c, (2.35, 2.6, 2.75), R), k=0.0)
    f.sub(Box(G(0, 0, -3.1), (4, 4, 2.6), 0.0, R), k=0.05)
    f.sub(Ellipsoid(G(0, 0, -0.5), (2.35 - fp(0.75, 1.15), 2.6 - fp(0.75, 1.15), 2.0), R), k=0.05)
    f.add(_limb([G(2.42 * math.cos(a), 2.68 * math.sin(a), -0.3) for a in np.linspace(0, 2 * math.pi, 19)], [0.38] * 19, 2), k=0.05)
    f.add(_limb([G(0, 2.6 * math.cos(a), 2.75 * math.sin(a)) for a in np.linspace(0.05, math.pi - 0.05, 9)], [0.36] * 9, 3), k=0.08)
    f.add(_limb([G(0, -2.62, 0.0), G(0, -2.75, -2.2)], [0.46, 0.5], 2), k=0.08)
    for a in np.linspace(0, 2 * math.pi, 8, endpoint=False):
        f.add(Sphere(G(2.72 * math.cos(a), 2.98 * math.sin(a), -0.3), 0.3), k=0.03)
    # sword flat on the rock
    a, b = np.array([10.2, -16.2]), np.array([19.6, -4.6])
    d = _n(np.array([*(b - a), 0]))
    n = np.array([-d[1], d[0], 0])
    S = np.stack([d, n, (0, 0, 1.0)], 1)
    o, ln = P(*a, 1.55), float(np.linalg.norm(b - a))

    def blade(X, Y, Z):
        h, w, z = ((X - o[0]) * e[0] + (Y - o[1]) * e[1] + (Z - o[2]) * e[2] for e in S.T)
        half = 0.85 - 0.02 * h - np.clip(h - (ln - 1.6), 0, None) * 0.45
        ridge = 0.55 - 0.32 * np.clip(np.abs(w) / 0.85, 0, 1)
        return np.maximum(np.maximum(np.abs(w) - half, np.abs(z) - ridge), np.maximum(3.0 - h, h - ln)) * 0.8
    f.add(Func(blade, np.minimum(P(*a, 0.7), P(*b, 0.7)) - 1, np.maximum(P(*a, 2.3), P(*b, 2.3)) + 1), k=0.03)
    f.add(_limb([o + d * 3.0 - n * 2.0, o + d * 2.8, o + d * 3.0 + n * 2.0], [0.5, 0.45, 0.5], 4), k=0.06)
    f.add(_limb([o + d * 0.5, o + d * 2.9], [0.48, 0.52], 3), k=0.05)
    f.add(Sphere(o + d * 0.2, 0.72), k=0.05)
    for t in np.linspace(0.95, 2.4, 4):
        f.add(_limb([o + d * t - n * 0.3, o + d * (t + 0.12) + (0, 0, 0.3), o + d * t + n * 0.3], [0.33] * 3, 2), k=0.05)
    # skull and rib-bones on the other side
    f.apply_ops(skull_ops(P(-13.4, -9.2, 3.05), rot_matrix(6, 14, -24), 1.0, jaw_open=6.0, teeth=not config.FDM)[0])
    f.add(Ellipsoid(P(-13.4, -9.0, 1.4), (1.7, 1.7, 0.6)), k=0.3)
    for (x0, y0), (x1, y1) in (((-18.6, -4.2), (-14.6, -5.0)), ((-17.6, -11.4), (-15.2, -14.4))):
        p, q = P(x0, y0, 1.7), P(x1, y1, 1.6)
        e = _n(q - p)
        m = np.cross(e, (0, 0, 1.0))
        f.add(_limb([p, q], [0.52, 0.48], 2), k=0.1)
        for c_ in (p, q):
            for sg in (-1, 1):
                f.add(Sphere(c_ + m * sg * 0.42, 0.62), k=0.15)
    # nest: woven sticks round a bowl, two eggs
    c = P(-13.6, 10.2, 1.2)
    f.add(Ellipsoid(c + (0, 0, 0.2), (3.7, 3.7, 1.3)), k=0.3)
    f.sub(Ellipsoid(c + (0, 0, 1.6), (2.5, 2.5, 1.5)), k=0.3)
    for i in range(46):
        a, r, z = rng.uniform(0, 2 * math.pi), rng.uniform(2.9, 3.9), rng.uniform(0.2, 1.7)
        t = a + math.pi / 2 + rng.uniform(-0.45, 0.45)
        e = np.array([math.cos(t), math.sin(t), rng.uniform(-0.16, 0.16)])
        m, l_ = c + (r * math.cos(a), r * math.sin(a), z - 0.25 * abs(r - 3.3)), rng.uniform(1.3, 2.2)
        f.add(_limb([m - e * l_, m + (0.2 * math.cos(a), 0.2 * math.sin(a), 0), m + e * l_], [rf(0.3), 0.4, rf(0.3)], 3), k=0.08)
    for x, y, a in ((-0.95, -0.2, 25), (1.0, 0.35, -40)):
        f.add(Ellipsoid(c + (x, y, 1.35), (0.98, 0.98, 1.35), rot_matrix(68, 0, a)), k=0.05)
    for x, y in ((-20.0, 2.0), (14.8, 12.8), (17.8, 6.0), (-8.6, -18.4), (6.8, -20.2), (4.6, 19.8), (-7.4, 17.8), (19.8, 0.4)):  # grass
        for j in range(9):  # blades arching out from the clump
            a = 2 * math.pi * (j + rng.uniform(-0.3, 0.3)) / 9
            d = np.array([math.cos(a), math.sin(a), 0])
            q, l_ = P(x, y, 0.8) + d * rng.uniform(0.3, 0.9), rng.uniform(1.5, 3.4)
            f.add(_limb([q, q + d * 0.25 + (0, 0, l_ * 0.6), q + d * 0.4 * l_ + (0, 0, l_)], [0.46, 0.42, fp(0.3, 0.48)], 4), k=0.04)


def build(seed=1499):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rf, fp = config.r_feature, config.fdm_pick
    rng = np.random.default_rng(seed)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-24.8, -24.8, H - 0.6), (24.8, 24.8, H + 52.0), config.vox(0.145))
    f.add(_ground(H, R_top, seed + 1))
    for i, (x, y, r, h, lx, ly) in enumerate(((-3.8, 4.6, 4.3, 4.6, 3, -2), (3.9, 4.4, 4.2, 4.9, -3, -2), (0.2, 7.6, 4.6, 4.1, 0, 3), (0.0, 2.9, 3.2, 4.0, 0, -4),
                                              (-7.2, 7.0, 3.0, 2.6, 8, 3), (7.6, 7.4, 3.2, 2.5, -6, 4), (1.6, 11.6, 3.2, 2.3, 3, 6), (8.2, 2.4, 2.1, 2.2, -8, -4))):
        f.add(_shard((x, y), H, r, h, (lx, ly), seed + 7 * i, sides=5 + i % 3, slope=0.05), k=0.12)
    for _ in range(26):  # scree
        a, rr = rng.uniform(0, 2 * math.pi), rng.uniform(8, 21.5)
        x, y = rr * math.cos(a), rr * math.sin(a)
        s = rng.uniform(0.5, 1.1)
        if _man(np.array(x), np.array(y)) > 1.6 and math.hypot(x + 13.6, y - 10.2) > 5 and math.hypot(x + 13.4, y + 9.2) > 3.4:
            f.add(_shard((x, y), H + 0.6, s, s * rng.uniform(0.9, 1.3), rng.uniform(-14, 14, 2), int(rng.integers(1e6)), sides=5), k=0.05)

    # ---- the body, in a field of its own as the form that coat and feathers follow
    rump, chest = P(0, 6.0, 14.2), P(0, -2.6, 20.4)
    ax = _n(chest - rump)
    BM = np.stack([np.array([1.0, 0, 0]), np.cross(ax, (1.0, 0, 0)), ax], 1)
    hc = P(0.5, -6.6, 33.0)
    HM = rot_matrix(10, 0, 16)
    neck = [chest + (0, -0.2, 0.6), P(0, -4.4, 24.2), P(0.1, -5.6, 28.0), P(0.3, -5.4, 31.2), hc + (0, 0.3, -0.2)]
    b = Field((-9.5, -20.0, H + 3.5), (9.5, 13.0, H + 37.0), config.vox(0.17))
    ops = [("add", Ellipsoid(chest - ax * 1.6, (3.7, 4.0, 5.0), BM), 0.0), ("add", Ellipsoid((rump + chest) / 2 - ax * 0.6, (3.0, 3.1, 5.4), BM), 1.2),
           ("add", Ellipsoid(rump, (3.1, 3.1, 3.8), BM), 1.2), ("add", Ellipsoid(P(0, -4.6, 19.2), (2.4, 2.0, 3.0), rot_matrix(-20, 0, 0)), 1.0),
           ("add", _limb(neck, [3.3, 2.7, 2.1, 1.75, 1.6]), 1.2)]
    # forelegs: shoulder, elbow, knee, fetlock
    fore = {-1: (P(-2.7, -2.8, 20.4), P(-3.1, -4.2, 16.2), P(-3.5, -9.6, 16.9), P(-3.4, -10.8, 11.8)),
            1: (P(2.7, -3.0, 20.8), P(3.2, -5.2, 17.2), P(3.6, -10.4, 19.6), P(3.7, -14.4, 16.6))}
    for sx, (sh, el, kn, fe) in fore.items():
        ops += [("add", Ellipsoid(sh + (sx * 0.1, 0.3, -0.4), (1.5, 2.3, 3.4), rot_matrix(-22, 0, 0)), 0.8), ("add", _limb([sh, el], [2.0, 1.5], 3), 0.7),
                ("add", _limb([el, el + (kn - el) * 0.35 + (0, 0, -0.1), kn], [1.45, 1.35, 0.92]), 0.45), ("add", Ellipsoid(kn, (0.95, 1.0, 1.05)), 0.25),
                ("add", _limb([kn, (kn + fe) / 2, fe], [0.86, 0.66, 0.74]), 0.2)]
    # hind legs: hip, knee, ankle
    hind, feet = {}, {}
    for sx in (-1, 1):
        fx, fy = sx * 3.9, 2.9 + 0.5 * sx
        tp = f.surface_point(P(fx, fy, 0.2), (0, 0, 1), t_max=8)
        feet[sx] = np.array([fx, fy, tp[2] + 0.75])
        hind[sx] = (rump + np.array([sx * 2.0, -0.4, -0.2]), P(sx * 4.3, 1.0, 11.6), P(sx * 3.9, 5.3, 8.3), feet[sx])
        hp, kn, an, ft = hind[sx]
        ops += [("add", _limb([hp, (hp + kn) / 2 + (0, 0.4, 0), kn], [2.7, 2.4, 1.5]), 0.9), ("add", _limb([kn, (kn + an) / 2 + (0, 0.1, -0.1), an], [1.5, 1.2, 0.85]), 0.4)]
    line = np.array(spline(list(W_P), 12)) + (0, 0, H)
    for sx in (-1, 1):
        ops += [("add", _limb([P(sx * 1.2, -0.6, 19.6), P(sx * 2.0, 0.0, 21.0), line[3] * (sx, 1, 1)], [2.0, 1.9, 1.6]), 0.9),
                ("add", _limb(line[:14] * (sx, 1, 1), np.interp(np.linspace(0, 0.32, 14), *ARM), 2), 0.5)]
    b.apply_ops(ops)
    f.apply_ops(ops)
    # ---- the stag's coat: short locks over neck, shoulders and forelegs
    regs = [LockFur([(a, c, r)], fl, 0.62, 1.9, 0.17, seed + 20 + i) for i, (a, c, r, fl) in enumerate(
        [(neck[i], neck[i + 1], 3.4 - 0.4 * i, _n(neck[i] - neck[i + 1]) + (0, 0.2, 0)) for i in range(4)] + [(chest, chest - ax * 3.5, 4.2, -ax)]
        + [(q[i], q[i + 1], r, _n(q[i + 1] - q[i])) for q in fore.values() for i, r in ((0, 2.2), (1, 1.6), (2, 1.0))])]
    fur_pass(f, regs, FurRegion([], (0, 0, 1), 1.0, 2.0, 0.0, seed), quiet=[(P(-20, y, 0.0), P(20, y, 0.0), 6.0) for y in np.arange(-24, 25, 4.0)], band=0.5)

    # ---- the eagle's half
    def shingle(a0, a1, rad, flow, pitch, L, w, put, keep=None, t_max=6.0, gap=1.6):
        a0, a1 = np.asarray(a0, float), np.asarray(a1, float)
        A = _n(a1 - a0)
        u = _n(np.cross(A, (0.31, 0.2, 0.93) if abs(A[2]) < 0.9 else (1.0, 0, 0)))
        v = np.cross(A, u)
        n = max(1, int(np.linalg.norm(a1 - a0) / pitch))
        for i in range(n + 1):
            o = a0 + (a1 - a0) * i / n
            m = max(6, int(2 * math.pi * rad / (w * gap)))
            for j in range(m):
                an = 2 * math.pi * (j + 0.5 * (i % 2) + rng.uniform(-0.1, 0.1)) / m
                tp = b.surface_point(o, u * math.cos(an) + v * math.sin(an), t_max=t_max)
                if tp is None or (keep is not None and not keep(tp)):
                    continue
                g = _grad(b, tp, 0.25)
                fl = np.asarray(flow, float) - g * float(np.dot(flow, g))
                if np.linalg.norm(fl) > 0.2:
                    put(tp, _n(fl), g, L * rng.uniform(0.9, 1.12), w)
    plume = lambda q, d, g, L, w: f.add(_feather(q - g * 0.15, d + g * 0.07, g, L, w, fp(0.32, 0.4), lift=0.14, barbs=0.07, point=2.8), k=0.04)  # noqa: E731

    def lock(q, d, g, L, w):
        side = np.cross(d, g) * rng.uniform(-0.35, 0.35)
        f.add(_limb([q - g * 0.25, q + (d + side * 0.4) * L * 0.4 + g * 0.3, q + (d + side) * L * 0.8 + g * 0.55 - (0, 0, 0.08 * L), q + (d + side * 0.6) * L + g * 0.75 - (0, 0, 0.12 * L)],
                    [w * 0.8, w * 1.15, w * 0.75, fp(0.31, 0.48)], 4), k=0.07)
    along = lambda q: float((q - rump) @ ax)  # noqa: E731
    tail_d = _n(np.array([0, 0.80, -0.60]))
    tail_u = _n(np.cross((1.0, 0, 0), tail_d))
    root = rump + np.array([0, 2.0, -0.6])
    for sp, L, w, up, n in ((44, 10.6, 1.35, 0.0, 9), (40, 6.4, 1.1, 0.55, 8), (36, 4.2, 0.95, 1.0, 7)):  # tail fan and its coverts
        for a in sorted(np.linspace(-sp, sp, n), key=lambda q: -abs(q)):
            c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
            f.add(_feather(root + np.array([s * 1.6, 0, 0]) + tail_u * (up - 0.016 * abs(a)), tail_d * c + np.array([s, 0, 0]), tail_u + np.array([s * 0.5, 0, 0]), L * (1 - 0.0025 * abs(a)), w,
                           fp(0.44, 0.62), lift=0.5, barbs=0.13, point=5.0), k=0.05)
    f.add(_limb([rump + (0, 0.6, -0.2), root + tail_d * 1.6], [2.3, 1.3], 4), k=0.6)
    for sx in (-1, 1):
        _wing(f, sx, H, rng)
    wing = lambda q: abs(q[0]) > 3.7 and q[2] > H + 20.5  # noqa: E731
    shingle(rump - ax * 1.6, rump + ax * 8.4, 3.4, -ax, 1.0, 2.1, 0.74, plume, keep=lambda q: not wing(q) and not (q[1] < -2.6 and q[2] > H + 17.0))
    for sx, (hp, kn, an, ft) in hind.items():
        shingle(hp, kn, 2.4, _n(kn - hp) * 0.6 + _n(an - kn), 1.0, 2.0, 0.7, plume, keep=lambda q, sx=sx: q[0] * sx > 1.2)
        shingle(kn, kn + (an - kn) * 0.8, 1.35, _n(an - kn), 0.85, 1.9, 0.56, plume)
        f.add(_limb([an, (an + ft) / 2, ft], [0.86, 0.72, 0.8]), k=0.2)
        for t in np.linspace(0.12, 0.85, 6):  # scutes down the shank
            c = an + (ft - an) * t
            f.add(_limb([c + (-0.62, -0.42, 0.05), c + (0, -0.72, -0.08), c + (0.62, -0.42, 0.05)], [0.27] * 3, 3), k=0.1)
        fwd = np.array([sx * 0.18, -1.0, 0])
        f.apply_ops(_foot(f, ft, fwd, (0, 0, 1.0), 0.86, [(-34, 3.0), (0, 3.4), (34, 3.0), (180, 2.2)], 0.9))
    for sx in (-1, 1):  # scapulars and small feathers over the shoulder of the wing
        arm = line * (sx, 1, 1)
        shingle(arm[1], arm[12], 1.9, (sx * 0.35, 0.75, -0.65), 0.95, 1.8, 0.66, plume, keep=lambda q: abs(q[0]) > 2.6)
    # ---- the mane, thickest at the throat and brisket, breaking over the first feathers
    nk = np.array(spline(neck, 4))
    for i in range(1, 15, 2):
        A = _n(nk[min(i + 1, len(nk) - 1)] - nk[i])
        q = i / 14
        shingle(nk[i], nk[i] + A * 0.2, 2.9 - 1.1 * q, -A + np.array([0, 0.12, -0.35]), 1.0, 3.5 - 0.9 * q, 0.52, lock, keep=lambda q: not wing(q), gap=2.5)
    shingle(P(0, -3.2, 17.0), P(0, -3.4, 21.0), 2.6, (0, 0.1, -1.0), 1.7, 3.0, 0.52, lock, keep=lambda q: q[1] < -4.2 and abs(q[0]) < 2.3, gap=2.5)
    # ---- forehooves
    for sx, (sh, el, kn, fe) in fore.items():
        d = _n(fe - kn)
        _hoof(f, fe, d + np.array([0, 0.25, -0.35]), (0, -0.9, 0.55) if sx > 0 else (0, -1.0, 0))
        for j in range(5):  # hair at the elbow
            f.add(_limb([el + (sx * 0.2, 0.7, -0.5), el + (sx * (0.4 - 0.2 * j), 1.5, -1.2), el + (sx * (0.5 - 0.3 * j), 1.9, -2.3 - 0.2 * (j % 2))], [0.6, 0.48, fp(0.32, 0.48)], 4), k=0.15)

    # ---- head
    L = lambda q: hc + HM @ np.asarray(q, float)  # noqa: E731
    E = lambda q, r, M=np.eye(3): Ellipsoid(L(q), r, HM @ M)  # noqa: E731
    h = [("add", E((0, 0.1, 0.1), (1.65, 2.0, 1.75)), 0.4), ("add", _limb([L((0, -0.8, 0.25)), L((0, -3.4, -0.1)), L((0, -6.0, -0.75))], [1.45, 1.08, 0.86], 5), 0.4),
         ("add", E((0, -6.35, -0.7), (0.98, 0.72, 0.78)), 0.2), ("add", E((0, -2.6, 0.55), (0.75, 2.2, 0.75)), 0.4),
         ("add", _limb([L((0, -0.3, -1.1)), L((0, -2.4, -2.35)), L((0, -4.7, -3.75)), L((0, -5.3, -4.0))], [1.05, 0.72, 0.6, 0.55], 5), 0.25),
         ("add", _limb([L((0, -1.6, -1.45)), L((0, -3.6, -2.35)), L((0, -5.0, -2.75)), L((0, -5.8, -3.3))], [0.55, 0.5, 0.5, 0.4], 5), 0.08)]  # tongue
    for sx in (-1, 1):
        h += [("add", E((sx * 0.95, -0.7, -0.75), (0.7, 1.35, 1.2), rot_matrix(20, 0, 0)), 0.3),  # cheek
              ("sub", E((sx * 1.32, -1.75, 0.5), (0.55, 0.72, 0.52)), 0.12), ("add", Sphere(L((sx * 1.14, -1.74, 0.5)), 0.56), 0.0),  # eye
              ("add", _limb([L((sx * 1.02, -2.55, 0.65)), L((sx * 1.5, -1.8, 1.08)), L((sx * 1.6, -0.9, 0.8))], [0.26, 0.32, 0.28], 4), 0.08),  # lids
              ("add", _limb([L((sx * 1.05, -2.5, 0.3)), L((sx * 1.48, -1.75, 0.02)), L((sx * 1.58, -0.95, 0.3))], [0.2, 0.24, 0.2], 4), 0.06),
              ("sub", _limb([L((sx * 1.2, -2.75, 0.25)), L((sx * 1.05, -3.5, -0.05))], [0.24, 0.16], 3), 0.08),  # preorbital pit
              ("sub", E((sx * 0.62, -6.85, -0.55), (0.24, 0.42, 0.3), rot_matrix(0, 0, sx * 35)), 0.06),  # nostril
              ("add", _limb([L((sx * 0.62, -5.3, -1.25)), L((sx * 0.66, -5.35, -2.25))], [0.42, fp(0.31, 0.48)], 3), 0.05),  # fangs
              ("add", _limb([L((sx * 0.48, -5.1, -3.55)), L((sx * 0.5, -5.3, -2.75))], [0.38, fp(0.31, 0.48)], 3), 0.05)]
        M = rot_matrix(0, sx * 62, 0) @ rot_matrix(-12, 0, 0) @ rot_matrix(0, 0, sx * 12)  # ear: out, back and a little up
        t = fp(0.5, 0.68)
        c = np.array([sx * 2.9, 0.9, 0.75])
        h += [("add", E(c, (0.85, t, 1.9), M), 0.2), ("sub", Ellipsoid(L(c) + HM @ M @ np.array([0, -t * 1.0, 0.05]), (0.5, t * 0.8, 1.3), HM @ M), 0.08)]
    f.apply_ops(h)
    AM = rot_matrix(4, 0, 16)
    for sx in (-1, 1):
        _antler(f, lambda q: hc + AM @ np.asarray(q, float), sx, 1.0, seed + 40 + sx)
    for x, y, l_ in ((0, -0.9, 1.3), (-0.5, -0.6, 1.2), (0.5, -0.6, 1.2)):  # forelock
        f.add(_limb([L((x * 0.8, y + 0.6, 1.55)), L((x, y - 0.3, 1.85)), L((x * 1.2, y - l_, 1.35))], [0.5, 0.45, fp(0.32, 0.48)], 4), k=0.12)

    _props(f, H, rng)
    if config.FDM:  # round the knife edges that a 0.4 mm nozzle cannot draw, and thicken everything
        f.d = gaussian_filter(np.clip(f.d, -1.0, 1.0), 0.8) - 0.13
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 0.4, R_top - 0.2, R - 0.1)).astype(np.float32)
    air, _ = label(f.d >= 0)  # fill the air pockets sealed in between overlapping feathers
    f.d[(air > 0) & (air != air[0, 0, -1])] = -0.02
    f.d[f.d == 0] = 1e-4
    HEAD_TOP = float(hc[2] + 1.8 - H)
    out, _ = textured_base(D, "rocky", seed=seed)
    for q in f.to_manifold().decompose():
        if q.bounding_box()[2] < H - 0.05:
            out = out + q
        elif q.volume() > 0.05:
            print("loose piece", round(q.volume(), 2), [round(float(v), 1) for v in q.bounding_box()])
    return out


def measure_height(m):
    """Top of the head above the base top (antlers and wings excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/peryton.py",
#  "items": [
#   {"id": "detail:peryton", "name": "Peryton", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/peryton.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["mountain"],
#     "features": ["antlers", "cloven hooves", "fan tail", "feathered wings", "human shadow", "mane", "stag head", "talons"],
#     "pose": ["rearing on a ledge, wings raised, bellowing"],
#     "race": ["peryton"],
#     "role": ["predator"],
#     "weapons": ["antlers", "hooves", "talons"]}}
#  ]}
# ///

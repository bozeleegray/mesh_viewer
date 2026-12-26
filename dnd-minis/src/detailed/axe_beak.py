"""Axe Beak, Large, 50 mm base: the tall, flightless, bad-tempered bird of the plains, come back to its nest.

Detail pass, sculpted from scratch. A goblin was robbing the nest. The bird has run him down: its right foot is stamped
on his back, and the long neck is coming over and down to bring the axe on his head while he claws after the stolen egg.

Kept distinct from the Giant Axe Beak (tall, upright, one foot on a chopped trunk): this one is lean, level and fast,
its back pitched forward, its neck thrown out in front and its tail cocked high.

- Beak: the giant's axe-head plate (`giant_axe_beak._Axe`), leaner, thinning to a cutting edge with a bevel line and nicks,
  over a dropped lower mandible with a tongue; a horny casque runs back over the skull.
- Plumage: short shingles on the neck, long shaggy plumes on the body like an emu's, breeches to the heel, a mane down the
  nape, a cocked fan tail and stubby wings thrown up and back.
- Legs: bare shanks with scutes, and four-toed feet (`roc._foot`) that take hold of whatever is under them.
- Goblin: flat on his belly, one arm stretched out, one hand clawing the ground, bare feet kicking, a pouch on
  his belt; the head is the Goblin (scimitar)'s (`goblin_scimitar.head_ops`).
- Base: a woven nest with two eggs and a chick breaking out of a third, the egg rolling away from the goblin's fingers, his
  sack with a smashed egg beside it, his knife, long grass and stones.
In FDM the feathers, fingers, twigs and grass are fewer and thicker, and the finest relief is left out.

SRD 5.1 stat block: Axe Beak, HP 19.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side; z = 0 at the base top while building.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.giant_axe_beak import _Axe, _outline
from detailed.goblin_scimitar import head_ops
from detailed.loft import Loft, cord, muscle
from detailed.roc import Feather, _foot, _normal, _plumage
from detailed.undead import spline
from detailed.yokai_kit import finish, ground, lay, new_field

META = {"name": "Axe Beak", "diam": 50.0, "size": "L", "height": 32.0, "color": (150, 120, 84)}
TAGS = {"category": "monster", "race": "axe beak", "creature_type": "beast", "role": "beast",
        "weapons": ["beak", "talons"], "gear": [], "armor": "none",
        "features": ["axe beak", "flightless bird", "vestigial wings", "long legs", "feathers", "talons", "grass", "nest with eggs",
                     "hatching chick", "pinned goblin thief"],
        "pose": "one foot stamped on a goblin egg thief, neck driving the beak down"}
HEAD_TOP = None
P = lambda x, y, z: np.array([x, y, z], float)  # noqa: E731
NEST = P(12.6, 11.4, 0.0)
SACK = PchipInterpolator((-4.6, -4.3, -3.6, -2.0, 0.5, 2.2, 3.0, 4.6), (0.3, 1.5, 2.6, 3.4, 3.3, 2.3, 1.6, 2.5))      # its radius along it


def _vane(f, q, d, L, w, lift, point, t, k=0.1, sink=0.2, bend=-0.02):
    """Feather lying on the surface at q, running along d."""
    nr = _normal(f, q)
    d = _n(np.asarray(d, float) - nr * float(np.dot(d, nr)))
    return Feather(q - nr * 0.05 - d * L * sink, d + nr * lift, nr, L, w, t, bend=bend, point=point)


def _wing(f, sx, sh):
    """Stubby wing thrown up and back: the arm, seven quills and two rows of coverts on each face."""
    fp = config.fdm_pick
    s = _n([sx * 0.8, 0.42, 0.5])
    c = P(sx * 0.1, 0.8, -0.55)
    c = _n(c - s * float(c @ s))
    n = np.cross(s, c) * sx
    W = lambda a, b, o=0.0: sh + s * a + c * b + n * o  # noqa: E731
    D = lambda deg: s * math.cos(math.radians(deg)) + c * math.sin(math.radians(deg))  # noqa: E731
    f.add(Cone(W(-1.2, 0.5), W(2.4, 0.8), 1.5, 1.0), k=0.9)
    f.add(Cone(W(2.4, 0.8), W(5.6, 0.0), 1.0, 0.65), k=0.4)
    f.add(Ellipsoid(W(2.4, 1.2), (3.2, 1.5, 0.65), np.stack([s, c, n], 1)), k=0.5)
    for a, b in ((0.2, -0.3), (1.5, -0.5), (2.8, -0.35), (0.6, 0.8), (2.0, 0.8), (3.8, -0.2)):      # over the shoulder
        for face in (1, -1):
            q = f.surface_point(W(a, b), n * face, t_max=3.0)
            if q is not None:
                f.add(_vane(f, q, c + s * 0.25, 2.3, 0.75, 0.14, 0.45, fp(0.33, 0.46)), k=0.1)
    m = fp(8, 6)
    for i in range(m):
        u = i / (m - 1)
        f.add(Feather(W(5.6 - 5.0 * u, 0.3, -0.1 + 0.2 * (i % 2)), D(6 + 80 * u ** 0.85), n, 6.4 - 1.2 * u, 0.85 + 0.1 * u, fp(0.36, 0.52),
                      bend=-0.08, point=0.4, barbs=fp(0.06, 0.0)), k=0.06)
    for face in (1, -1):
        for L, o, m, b0 in ((3.0, 0.45, 6, 0.3), (2.0, 0.75, 6, -0.2)):
            for i in range(m):
                u = i / (m - 1)
                f.add(Feather(W(5.4 - 5.2 * u, b0 + 0.4 * math.sin(math.pi * u), face * o), D(22 + 66 * u), n * face, L, 0.75, fp(0.34, 0.48),
                              bend=-0.03, point=0.3), k=0.08)


def _bird(f, rng, seed):
    fp = config.fdm_pick
    t = fp(0.34, 0.5)
    # ---- trunk and neck: back pitched forward, neck thrown out and down
    up = (0, -0.2, 1.0)
    f.add(Loft([(*P(0, 14.6, 25.6), 1.4, 1.3, 1.3), (*P(0, 11.6, 24.4), 3.2, 2.8, 3.0), (*P(0, 7.4, 22.8), 4.6, 4.2, 4.5),
                (*P(0, 3.0, 22.0), 4.8, 4.5, 4.9), (*P(0, -0.8, 22.8), 3.8, 3.7, 4.2), (*P(0, -3.4, 24.6), 2.9, 2.9, 3.2)], up, n=30))
    nk = [P(0, -0.8, 23.4), P(0, -4.2, 26.6), P(0, -6.6, 30.0), P(0.1, -9.8, 31.8), P(0.9, -12.8, 30.4)]
    f.add(Loft([(*q, r, r, r) for q, r in zip(nk, (3.4, 2.75, 2.2, 1.95, 1.95))], None, n=28, cap=1.0), k=1.4)
    K = Local(P(1.4, -13.9, 28.9), rot_matrix(0, 0, 36) @ rot_matrix(38, 0, 0), 0.98)
    f.add(K.ell((0, 0.1, 0.2), (2.15, 2.9, 2.2)), k=0.8)
    # ---- plumage
    axis = spline([nk[4], nk[3], nk[2], nk[1], P(0, -0.4, 23.0), P(0, 3.4, 22.2), P(0, 8.0, 22.9), P(0, 14.0, 25.2)], 5)
    rows = [(0.03 + 0.046 * i, 10 + i // 2, 2.4, 0.75, 0.75, 0.16) for i in range(10)]
    _plumage(f, axis, rows, seed + 3, t_max=9.0)
    # body: long plumes that hang down the flanks and stream back, shaggier towards the rump
    vanes = []
    for j, y in enumerate(np.arange(-4.0, 13.6, 1.35)):
        for i, a in enumerate(np.radians(np.arange(-168, 169, fp(24, 28)) + 12 * (j % 2))):
            c = P(0, y, 22.4 + 0.02 * (y - 3) ** 2)
            q = f.surface_point(c, P(math.sin(a), -0.05, math.cos(a)), t_max=9.0)
            if q is None or q[1] < -7.0:
                continue
            side = abs(math.sin(a))
            L = 4.4 * rng.uniform(0.85, 1.2) * (1.0 if math.cos(a) > -0.6 else 0.8)
            vanes.append(_vane(f, q, P(0.1 * math.sin(a), 1.0, -0.15 - 0.75 * side), L, 0.85, 0.12, 0.6, t))
    for z in (23.6, 22.2, 20.8, 19.4):      # the breast, between the neck and the rows above
        for a in np.radians(np.arange(-64, 65, 16) + (8 if z in (22.2, 19.4) else 0)):
            q = f.surface_point(P(0, -0.6, z), P(math.sin(a), -math.cos(a), 0.0), t_max=7.0)
            if q is not None:
                vanes.append(_vane(f, q, P(0.3 * math.sin(a), 0.35, -1.0), 3.2 * rng.uniform(0.9, 1.15), 0.85, 0.13, 0.6, t))
    for v in vanes:
        f.add(v, k=0.1)
    # ---- legs: hip, knee, heel, ankle. The left stands, the right is stamped on the goblin
    legs = {1: [P(2.8, 5.0, 20.6), P(4.3, 0.6, 15.8), P(4.6, 7.6, 10.2), P(4.6, 2.6, 2.5)],
            -1: [P(-2.8, 3.6, 21.0), P(-4.4, -4.2, 18.4), P(-4.4, -0.6, 12.6), P(-3.2, -8.8, 6.9)]}
    for sx, (hp, kn, hk, an) in legs.items():
        f.add(muscle(hp + [0, 0.8, 1.0], kn, 2.4, 3.1, 0.72), k=1.0)
        f.add(Cone(kn, hk, 2.0, 1.05), k=0.7)
        f.add(muscle(kn, kn + (hk - kn) * 0.75, 1.75, 2.0, 0.6), k=0.5)
        _plumage(f, [hp + [sx * 0.3, 0, 0], (hp + kn) / 2 + [sx * 0.3, 0, 0], kn], [(0.35, 9, 2.8, 0.85, 0.5, 0.13), (0.62, 9, 2.8, 0.8, 0.5, 0.13)], seed + 9 + sx, t_max=3.6)
        _plumage(f, [kn, (kn + hk) / 2, hk], [(0.12, 10, 2.7, 0.8, 0.6, 0.12), (0.4, 9, 2.6, 0.75, 0.6, 0.12), (0.66, 8, 2.5, 0.65, 0.8, 0.14)], seed + 19 + sx, t_max=2.9)
        fwd = _n((kn - hp) * 0.5 + (kn - hk) * 0.9)       # the front of the knee, where the rows miss
        sd = _n(np.cross(fwd, hk - kn))
        dn = _n(np.cross(sd, fwd))
        dn = dn if dn @ (hk - kn) > 0 else -dn
        for j in range(4):
            for i in range(5):
                a, b = (i - 2 + 0.5 * (j % 2)) * 0.42, 0.75 - 0.5 * j
                q = f.surface_point(kn, _n(fwd * math.cos(b) * math.cos(a) + sd * math.sin(a) - dn * math.sin(b) * math.cos(a)), t_max=3.8)
                if q is not None:
                    f.add(_vane(f, q, dn, 2.5 * rng.uniform(0.9, 1.1), 0.8, 0.13, 0.5, t, sink=0.28), k=0.1)
    for sx in (-1, 1):
        _wing(f, sx, P(sx * 3.7, 0.0, 24.6))
    # ---- tail cocked up, coverts closing the rump under it
    tail = P(0, 13.4, 25.6)
    for row, (n, L, w, el) in enumerate(((9, 8.0, 1.05, 0.75), (8, 5.6, 1.0, 1.0))):
        for i in range(n):
            a = math.radians((i - (n - 1) / 2) * 12.5)
            f.add(Feather(tail + [0.26 * (i - (n - 1) / 2), -1.0 - 0.5 * row, 0.16 * (i % 2) + 0.3 * row], _n([math.sin(a), math.cos(a) * 0.85, el]), (0, -0.8, 1), L, w,
                          fp(0.38, 0.54), bend=-0.08, point=0.35, barbs=fp(0.06, 0)), k=0.08)
    for row, (n, z, L) in enumerate(((7, -2.0, 4.0), (6, -1.0, 4.6), (5, 0.0, 5.0))):
        for i in range(n):
            a = math.radians((i - (n - 1) / 2) * 17)
            f.add(Feather(tail + [2.1 * math.sin(a), -2.0, z + 0.4 * math.cos(a)], _n([0.8 * math.sin(a), 0.9, 0.1 + 0.25 * row]), (0.6 * math.sin(a), 0.3, -1.0), L, 1.0,
                          fp(0.36, 0.5), bend=-0.04, point=0.45), k=0.12)
    _head(f, K)
    return legs


def _head(f, K):
    global HEAD_TOP
    fp = config.fdm_pick
    lo_ = _outline([(1.0, -0.9), (-2.2, -2.6), (-4.6, -5.2), (-6.2, -7.4), (-5.2, -7.9), (-2.6, -6.0), (-0.4, -3.9), (1.4, -2.2)], sharp=(3,))
    f.add(_Axe(K, lo_, (16, 25), 1.1, fp(0.36, 0.6), 0.35), k=0.35)
    for a, b, r in (((0, -0.5, -1.4), (0, -2.8, -2.9), 0.55), ((0, -2.8, -2.9), (0, -4.6, -3.9), 0.42)):
        f.add(K.cone(a, b, r, r * 0.85), k=0.1)     # tongue
    pts = [(0.8, 2.2), (-2.6, 2.7), (-5.4, 2.4), (-8.0, 3.2), (-9.8, 0.8), (-10.4, -2.2), (-9.8, -6.2), (-8.0, -3.2), (-5.4, -1.2), (-2.6, -0.6), (0.8, -0.6)]
    ax_ = _outline(pts, sharp=(3, 6))
    f.add(_Axe(K, ax_, (24, 48), 1.4, fp(0.32, 0.58), 0.3), k=0.35)
    for t, r in ((0.36, 0.4), (0.62, 0.5)):       # nicks in the edge
        y, z = ax_[24 + int(24 * t)]
        f.sub(K.cone((-1, y - 0.1, z), (1, y - 0.1, z), r), k=0.05)
    # casque: a low horn ridge from the beak over the crown
    f.add(Loft([(*K.p(q), 0.6 * a, a, a) for q, a in (((0, -4.2, 2.2), 0.7), ((0, -1.8, 2.9), 1.0), ((0, 0.6, 3.0), 1.15), ((0, 2.6, 2.6), 0.8))], K.R @ P(0, 0, 1), n=16), k=0.3)
    for sx in (-1, 1):
        f.sub(K.ell((sx * 1.95, -0.9, 0.6), (0.65, 0.95, 0.8)), k=0.15)
        f.add(K.sphere((sx * 1.58, -0.95, 0.55), 0.78), k=0.02)
        f.sub(K.sphere((sx * 2.38, -1.2, 0.5), 0.25), k=0.03)
        f.add(cord([K.p(q) for q in ((sx * 0.9, -3.2, 1.0), (sx * 1.8, -1.7, 1.45), (sx * 2.1, 0.4, 1.8), (sx * 1.7, 1.9, 2.1))], [0.4, 0.52, 0.5, 0.4]), k=0.15)
        f.sub(K.ell((sx * 1.25, -3.6, 1.2), (0.5, 0.7, 0.26), rot_matrix(20, 0, 0)), k=0.05)
        for i in range(4):
            f.add(Feather(K.p((sx * 1.55, 0.3 + 0.35 * i, -0.2 - 0.55 * i)), K.R @ _n([sx * 0.25, 0.95, -0.4]), K.R @ _n([sx, 0, 0.1]), 3.0, 0.65, fp(0.34, 0.5), point=0.8), k=0.12)
    # mane: feathers standing up along the nape
    for i in range(7):
        for s in (-1, 1) if i % 2 else (0,):
            o = K.p((s * 0.8, 1.6, 0.9)) * (1 - i / 6) + P(0.2 + s * 0.6, -5.6, 30.6) * (i / 6)
            o[2] += 1.4 * math.sin(math.pi * i / 6)
            q = f.surface_point(o, _n([s * 0.3, 0.45, 1.0]), t_max=5.0)
            if q is not None:
                f.add(Feather(q - P(0, 0.2, 0.7), _n([s * 0.25, 1.0, 0.62 - 0.05 * i]), (s * 0.4, -0.6, 1), 4.6 - 0.25 * i, 0.8, fp(0.38, 0.52), bend=-0.12, point=0.6), k=0.15)
    HEAD_TOP = float(K.p((0, 0.6, 4.1))[2])


def _hand(f, w, fwd, spread, drop=0.0):
    """Clawed hand laid on the ground, fingers dug in."""
    fp = config.fdm_pick
    fwd = _n([fwd[0], fwd[1], 0])
    s = np.cross((0, 0, 1.0), fwd)
    f.add(Ellipsoid(w + fwd * 0.6, (0.8, 0.8, 0.5)), k=0.3)
    for a in np.radians(fp((-38, -12, 14, 62), (-36, 4, 58))):
        d = fwd * math.cos(a) + s * math.sin(a) * spread
        k1, k2 = w + d * 1.35 + [0, 0, 0.35], w + d * 2.3 + [0, 0, 0.05]
        f.add(Cone(w + d * 0.6, k1, fp(0.4, 0.54), fp(0.38, 0.52)), k=0.1)
        f.add(Cone(k1, k2, fp(0.38, 0.52), fp(0.34, 0.5)), k=0.06)
        f.add(Cone(k2, k2 + d * 0.65 + [0, 0, -0.55], fp(0.3, 0.5), fp(0.2, 0.45)), k=0.04)


def _goblin(f, rng, seed):
    """Flat on his belly under the foot, reaching after the egg."""
    fp = config.fdm_pick
    up = (0, 0, 1.0)
    f.add(Loft([(*P(-9.4, -9.2, 1.7), 1.9, 1.5, 1.6), (*P(-7.0, -9.6, 2.0), 2.3, 1.7, 1.9), (*P(-4.0, -10.6, 1.9), 1.95, 1.3, 1.9),
                (*P(-1.0, -11.8, 2.4), 2.6, 1.7, 2.2), (*P(1.6, -12.8, 3.0), 2.3, 1.5, 1.8), (*P(3.0, -13.4, 3.6), 1.2, 1.1, 1.1)], up, n=26))
    c = P(5.2, -14.4, 4.7)
    f.add(cord([P(1.8, -12.8, 3.4), P(3.4, -13.5, 4.2), c], [1.25, 1.1, 1.1]), k=0.4)
    # jerkin: hem over the hips, belt, stitched seam down the spine
    n1 = Noise3(1.1, seed)
    f.add(Func(lambda X, Y, Z: _tunic(X, Y, Z) + 0.12 * n1(X, Y, Z), P(-9.6, -14.6, -0.3), P(3.0, -6.6, 5.0)), k=0.06)
    ax = _n(P(8.0, -3.2, 0))
    sd = P(-ax[1], ax[0], 0)
    belt = [P(-5.4, -10.1, 1.8) + sd * 2.6 * math.cos(a) + P(0, 0, 1.0) * 2.0 * math.sin(a) for a in np.radians(np.arange(-20, 201, 20))]
    f.add(cord(belt, [fp(0.38, 0.55)] * len(belt)), k=0.05)
    if not config.FDM:
        for u in np.linspace(0, 1, 5):
            q = f.surface_point(P(0.2, -12.2, 2.0) * (1 - u) + P(2.0, -12.9, 2.6) * u, up, 5.0)
            if q is not None:
                f.add(Cone(q - sd * 0.5, q + sd * 0.5 + ax * 0.25, 0.2), k=0.04)
    # a pouch on the belt, its flap tied down, and a patch sewn over the hip
    q = P(-5.6, -12.9, 1.7)
    f.add(Ellipsoid(q, (1.15, 0.8, 1.15), rot_matrix(0, 0, -20)), k=0.12)
    f.add(Ellipsoid(q + [0, -0.12, 0.65], (1.2, 0.9, 0.6), rot_matrix(0, 0, -20)), k=0.04)
    f.add(Sphere(q + [-0.25, -0.85, 0.25], fp(0.32, 0.5)), k=0.05)
    q = f.surface_point(P(-7.4, -10.0, 2.0), _n([0, -0.35, 1.0]), 5.0)
    if q is not None:
        f.add(Box(q, (0.95, 0.8, 0.28), 0.1, rot_matrix(18, 0, 12)), k=0.06)
    # arms: the left stretched after the egg, the right bent, clawing the ground
    for sh, el, wr, fw in ((P(1.2, -10.7, 2.8), P(5.8, -8.9, 1.9), P(10.0, -9.6, 0.95), P(1, -0.25, 0)),
                           (P(0.4, -14.4, 2.6), P(0.6, -18.2, 1.9), P(4.0, -19.4, 0.95), P(1, -0.1, 0))):
        f.add(Sphere(sh, 1.15), k=0.5)
        f.add(cord([sh, (sh + el) / 2 + [0, 0, 0.2], el], [0.95, 0.9, 0.7]), k=0.3)
        f.add(Sphere(el, 0.74), k=0.15)
        f.add(cord([el, el * 0.6 + wr * 0.4, wr], [0.72, 0.85, 0.52]), k=0.15)
        _hand(f, wr, fw, 1.0)
        a, b = el * 0.35 + wr * 0.65, wr
        for u in np.linspace(0, 1, fp(4, 3)):     # rag wound round the forearm
            q = a + (b - a) * u
            d, e = _n(b - a), _n(np.cross(b - a, up))
            g = np.cross(d, e)
            f.add(cord([q + (e * math.cos(t) + g * math.sin(t)) * (0.68 - 0.08 * u) + d * 0.1 * t for t in np.linspace(0, 2 * math.pi, 9)], [fp(0.24, 0.3)] * 9), k=0.06)
    # legs: one flat, one kicking up from the knee
    for hp, kn, an, toe in ((P(-9.0, -10.6, 1.7), P(-13.2, -12.8, 1.3), P(-16.0, -10.6, 4.4), P(-0.35, 0.35, 0.87)),
                            (P(-9.2, -8.2, 1.6), P(-13.8, -6.6, 1.2), P(-18.4, -5.6, 1.1), P(-1, 0.1, -0.12))):
        f.add(cord([hp, (hp + kn) / 2 + [0, 0, 0.25], kn], [1.45, 1.25, 0.88]), k=0.4)
        f.add(Sphere(kn, 0.92), k=0.2)
        f.add(cord([kn, kn * 0.62 + an * 0.38 + [0, 0, 0.15], an], [0.85, 1.0, 0.58]), k=0.2)
        toe = _n(toe)
        sd2 = _n(np.cross(toe, (0.2, 0.9, 0.35)))
        f.add(Sphere(an, 0.72), k=0.2)
        f.add(Cone(an, an + toe * 1.7, 0.66, 0.78), k=0.25)
        for j in (-1, 0, 1):
            r = an + toe * 1.8 + sd2 * 0.55 * j
            f.add(Cone(r, r + toe * 1.05 + sd2 * 0.18 * j, fp(0.38, 0.52), fp(0.3, 0.48)), k=0.08)
    H = rot_matrix(0, 0, 52) @ rot_matrix(-14, 0, 0) @ rot_matrix(0, -8, 0)
    body, det, ears = head_ops(c, H)
    f.apply_ops(body)
    f.apply_ops(det)
    f.apply_ops(ears)


def _tunic(X, Y, Z):
    """Jerkin: a sleeve of hide round the trunk with a torn hem."""
    a, b = P(-9.0, -9.2, 1.9), P(1.6, -12.8, 2.9)
    ax = b - a
    L = np.linalg.norm(ax)
    ax = ax / L
    q = [X - a[0], Y - a[1], Z - a[2]]
    t = sum(ax[i] * q[i] for i in range(3))
    s = -ax[1] * q[0] + ax[0] * q[1]
    u = q[2] - ax[2] * t
    ang = np.arctan2(u, s)
    k = [0, 2.2, 4.0, 5.4, 8.4, L]
    rx = np.interp(t, k, (3.15, 2.95, 2.55, 2.6, 3.1, 2.7))
    rz = np.interp(t, k, (2.4, 2.3, 1.95, 1.9, 2.25, 1.9))
    d = (np.hypot(s / rx, u / rz) - 1) * 1.8 + config.fdm_pick(0.2, 0.07) * np.sin(6 * ang + 0.9 * t + np.sin(0.8 * t))
    hem = 0.55 * np.sin(4 * ang + 1) + 0.3 * np.sin(9 * ang)
    return smax(smax(d, hem - t, 0.2), t - L - 0.4, 0.4) * 0.75


def _egg(f, c, d, s=1.0, crack=False):
    """Egg with its narrow end toward d, 2.3 x 3.1 mm radii at s = 1, freckled."""
    d = _n(d)
    M = np.stack([_n(np.cross(d, (0.3, 0.2, 0.93))), np.zeros(3), d], 1)
    M[:, 1] = np.cross(M[:, 2], M[:, 0])
    f.add(Ellipsoid(c, (2.1 * s, 2.1 * s, 2.3 * s), M), k=0.05)
    f.add(Ellipsoid(c + d * 0.5 * s, (1.75 * s, 1.75 * s, 2.5 * s), M), k=0.6)
    return M


def _shell(f, c, M, s, keep, seed):
    """Broken bowl of eggshell: open towards M's third column, ragged edge at height keep."""
    w = config.fdm_pick(0.42, 0.62)

    def fn(X, Y, Z):
        q = [X - c[0], Y - c[1], Z - c[2]]
        x, y, z = (sum(M[i, j] * q[i] for i in range(3)) for j in range(3))
        a = np.arctan2(y, x)
        r = np.sqrt(x * x + y * y + (z * 0.84) ** 2)
        saw = np.abs(((a / (2 * math.pi) * config.fdm_pick(9, 6) + seed) % 1) - 0.5) * 2
        return smax(np.abs(r - 2.1 * s) - w, z - keep - 0.9 * saw, 0.06) * 0.8
    f.add(Func(fn, c - 3.2 * s, c + 3.2 * s), k=0.04)


def _nest(f, rng, seed):
    fp = config.fdm_pick
    c = NEST
    f.add(Func(lambda X, Y, Z: (np.hypot(np.hypot(X - c[0], Y - c[1]) - 5.0, Z - 0.9) - 1.45) * 0.95, c - [7, 7, 1], c + [7, 7, 3]), k=0.3)
    f.add(Ellipsoid(c + [0, 0, 0.1], (5, 5, 0.8)), k=0.3)
    m = fp(64, 34)
    for i in range(m):      # twigs wound round the rim, each slanting across its neighbours, some ends sticking out
        a, b = 2.39996 * i, math.radians(rng.uniform(-25, 185))
        span, tw, w = rng.uniform(0.28, 0.5), rng.uniform(-0.7, 0.7), rng.uniform(0.0, 0.55)
        q = []
        for v in (-1, -0.4, 0.3, 1):
            e = 1.5 + (w * v ** 4 if v > 0 else 0.1 * v * v)
            r = 5.0 + e * math.cos(b + tw * v)
            q.append(c + P(r * math.cos(a + v * span), r * math.sin(a + v * span), max(0.2, 0.9 + e * math.sin(b + tw * v))))
        f.add(cord(q, [fp(0.32, 0.5)] * 4), k=0.04)
    _egg(f, c + [-1.9, 1.7, 2.3], (-0.3, 0.5, 0.8), 0.92)
    _egg(f, c + [2.0, 1.5, 2.3], (0.6, 0.1, 0.8), 0.92)
    # the third egg hatching: a bowl of shell with the chick's head and one stub wing out of it
    e = c + P(0.4, -2.0, 2.3)
    _shell(f, e, rot_matrix(12, 0, 0), 1.0, 0.0, 0.3)
    f.add(Ellipsoid(e + [0, 0, 0.2], (1.75, 1.75, 1.9)), k=0.1)
    hd = e + P(0.1, -0.5, 3.0)
    f.add(Cone(e + [0, 0, 1.2], hd, 1.15, 1.0), k=0.3)
    f.add(Sphere(hd + [0, 0, 0.2], 1.45), k=0.3)
    C = Local(hd + [0, 0, 0.2], rot_matrix(0, 0, 30) @ rot_matrix(-22, 0, 0), 1.0)
    for z0, z1, y1, r in ((0.35, 0.75, -3.0, 0.5), (-0.5, -1.05, -2.5, 0.42)):      # gape, begging
        f.add(C.cone((0, -0.9, z0), (0, y1, z1), r * 1.15, fp(0.34, 0.5)), k=0.1)
    f.add(C.cone((0, -2.6, 0.75), (0, -3.0, 0.15), fp(0.4, 0.5), fp(0.28, 0.48)), k=0.08)
    for sx in (-1, 1):
        f.add(C.sphere((sx * 1.05, -0.75, 0.45), 0.45), k=0.02)
        f.add(C.cone((sx * 1.3, 1.2, -2.0), (sx * 2.6, 0.8, -1.2), 0.6, fp(0.36, 0.5)), k=0.15)
    for x, y in ((0, 0.2), (-0.5, 0.6), (0.5, 0.6)):       # down on the crown
        f.add(C.cone((x, y, 1.1), (x * 2, y + 0.7, 2.3), fp(0.38, 0.5), fp(0.26, 0.46)), k=0.1)


def _props(f, rng, seed):
    fp = config.fdm_pick
    _egg(f, lay(f, 15.4, -11.0) + [0, 0, 1.85], (0.85, -0.45, 0.18))
    # knife dropped by the right hand
    a = lay(f, 9.6, -18.8) + [0, 0, 0.35]
    d = _n([0.86, 0.5, 0])
    R = np.stack([d, np.cross((0, 0, 1.0), d), P(0, 0, 1)], 1)
    f.add(Box(a + d * 2.1, (2.1, 0.62, fp(0.36, 0.5)), 0.1, R), k=0.05)
    f.add(Cone(a + d * 4.0, a + d * 5.2 + R[:, 1] * 0.3, 0.45, fp(0.3, 0.5)), k=0.1)
    f.add(Box(a, (0.35, 1.1, 0.5), 0.1, R), k=0.05)
    f.add(Cone(a, a - d * 1.9, 0.48, 0.55), k=0.05)
    # sack on its side, mouth toward the viewer, and a smashed egg
    s = P(-13.6, 4.2, 2.4)
    n1 = Noise3(1.6, seed + 5)
    md = _n([-0.45, -0.85, -0.05])
    f.add(Func(lambda X, Y, Z: _sack(X, Y, Z, s, md) + 0.18 * n1(X, Y, Z), s - 6.4, s + 6.4), k=0.12)
    e1 = _n(np.cross(md, (0, 0, 1.0)))
    ring = [s + md * 3.0 + (e1 * math.cos(t) + P(0, 0, 1) * math.sin(t)) * 1.75 for t in np.linspace(0, 2 * math.pi, 14)]
    f.add(cord(ring, [fp(0.34, 0.5)] * 14), k=0.05)
    g = lay(f, -19.0, -2.2)
    f.add(Ellipsoid(g + [0, 0, 0.05], (2.9, 2.2, 0.4)), k=0.3)      # the white, and the yolk in it
    f.add(Ellipsoid(g + [0.6, -0.4, 0.45], (0.95, 0.95, 0.6)), k=0.08)
    _shell(f, g + [-0.9, 1.5, 1.5], rot_matrix(48, -12, 0), 0.85, -0.2, 0.1)
    # stones and long grass
    for x, y, r in ((-6.0, 18.4, 1.9), (-8.8, 19.8, 1.2), (20.6, -4.2, 1.3), (-1.2, 21.0, 1.0), (-20.6, -9.6, 1.1), (6.4, 21.4, 1.1)):
        f.add(Ellipsoid(P(x, y, 0.4), (r * 1.2, r, r * 0.8), rot_matrix(6, 8, 31 * x)), k=0.2)
    for x, y, n, L in ((-16.6, 12.6, 9, 6.0), (-8.0, 15.6, 7, 4.6), (18.6, 2.0, 7, 4.8), (20.2, -10.0, 5, 3.6), (-3.0, -21.0, 6, 3.6), (-12.4, -18.6, 6, 4.0),
                       (1.0, 15.0, 6, 4.0), (-20.6, 6.0, 6, 4.4)):
        n = fp(n, n - 2)
        for i in range(n):
            a = 2 * math.pi * i / n + rng.uniform(-0.3, 0.3)
            o = P(x + 0.7 * math.cos(a), y + 0.7 * math.sin(a), -0.2)
            u = P(math.cos(a), math.sin(a), 0)
            l_ = L * rng.uniform(0.7, 1.1)
            tilt = rng.uniform(0.25, 0.6)
            f.add(Feather(o, _n(u * tilt + [0, 0, 1.0]), -u, l_, fp(0.58, 0.72), fp(0.4, 0.58), bend=-0.18, point=fp(0.6, 0.4)), k=0.2)


def build(seed=2212):
    D = META["diam"]
    R, _H, R_top = base_dims(D)
    fp = config.fdm_pick
    rng = np.random.default_rng(seed)
    f = new_field(D, 40.0, fp(0.118, 0.13))
    legs = _bird(f, rng, seed)
    f.add(ground(R_top, "earth", seed), k=0.1)
    _nest(f, rng, seed)
    _goblin(f, rng, seed)
    _props(f, rng, seed)
    for sx, (_hp, _kn, hk, an) in legs.items():
        f.add(Sphere(hk, 1.2), k=0.35)
        f.add(Cone(hk, an, 1.12, 0.98), k=0.35)
        fr = _n(np.cross(np.cross(an - hk, (0, -1.0, 0)), an - hk))
        m = fp(9, 6)
        for j in range(m):
            q = hk + (an - hk) * (0.12 + 0.8 * j / (m - 1))
            f.add(Ellipsoid(q + fr * 0.55, (0.85, 0.68, 0.45)), k=0.08)
        f.apply_ops(_foot(f, an, 14 if sx > 0 else 6, 4.6, an[2] + 0.2))
    f.d -= fp(0.025, 0.06)
    return finish(f, D, tol=0.004)


def _sack(X, Y, Z, s, md):
    """Slack sack lying on its side, gathered at a hollow mouth toward md."""
    q = [X - s[0], Y - s[1], Z - s[2]]
    t = sum(md[i] * q[i] for i in range(3))
    e = _n(np.cross(md, (0, 0, 1.0)))
    u = np.cross(e, md)
    x, z = (sum(v[i] * q[i] for i in range(3)) for v in (e, u))
    r = SACK(np.clip(t, -4.6, 4.6))
    a = np.arctan2(z, x)
    rr = np.hypot(x, z * np.where(z > 0, 1.2, 1.0))
    d = rr - r - config.fdm_pick(0.2, 0.1) * np.sin(9 * a) * np.clip(t / 3, 0.2, 1)
    mouth = np.maximum(rr - (r - config.fdm_pick(1.0, 1.45)), 2.7 - t)
    d = smax(d, -4.3 - t, 0.5)
    return smax(smax(d, t - 4.4 - 0.25 * np.sin(4 * a), 0.2), -mouth, 0.1) * 0.7


def measure_height(m):
    """Top of the casque above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/axe_beak.py",
#  "items": [
#   {"id": "detail:axe_beak", "name": "Axe Beak", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/axe_beak.jpg", "hp": 19, "armor_class": 11, "challenge": 0.25, "stat_block": "Axe Beak (SRD 5.1)", "engraved": "HP 19",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["slashing"],
#     "environment": ["forest", "grassland", "hills", "jungle", "swamp"],
#     "features": ["axe beak", "feathers", "flightless bird", "grass", "hatching chick", "long legs", "nest with eggs", "pinned goblin thief", "talons", "vestigial wings"],
#     "pose": ["one foot stamped on a goblin egg thief, neck driving the beak down"],
#     "race": ["axe beak"],
#     "role": ["beast"],
#     "weapons": ["beak", "talons"]}}
#  ]}
# ///

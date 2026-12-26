"""Normal Squirrel, Tiny, 25 mm base: a perfectly ordinary garden squirrel on the ridge of the bird feeder it was never supposed to reach, one arm round an acorn and the other hand putting one more seed into a cheek that is already full. Everything the homeowner has tried so far lies around it in pieces, and there is a second squirrel in the feeder.

Built here:
- Squirrel: sitting on its folded hind legs, long hind feet clamped to both slopes of the roof; arched back, wedge of a
  head cocked and turned to its left, large dark eyes, tufted ears, cheeks stuffed unequally. The coat is laid in
  overlapping locks that follow the body, longer on the chest.
- Tail: a plume of about 170 long locks, in an S up behind the back with the tip curled over; an arrow has gone right
  through it without being noticed.
- Bird feeder: gabled house of boards, knocked off its chain and down at one corner, uneven shingles with a few missing.
  A young squirrel looks out of the entrance hole, its cheeks too full to go back in.
- What did not work: a sword snapped across the blade (slashing), arrows (piercing), a wizard's hat with a bite out of the
  brim (psychic), a horn split at the bell (thunder).

Base (earth): lawn with grass tufts, spilled seed, acorns and the end of the feeder's chain.

Comic outlier, no published statistics: hit points, armor class, challenge rating and bite are those of the SRD 5.1
Weasel; the immunities and resistances are the joke and stand in dnd/other_stat_blocks.json.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, OpList, Sphere, rot_matrix, smax
from detailed.canine import FlatCone, _n
from detailed.undead import Tube
from detailed.young_dragon import arclen, catmull

META = {"name": "Normal Squirrel", "diam": 25.0, "size": "S", "height": 23.0, "color": (196, 138, 92)}
TAGS = {"category": "monster", "race": "squirrel", "creature_type": "beast", "role": "garden pest",
        "weapons": ["bite"], "gear": ["acorn"], "armor": "none",
        "features": ["squirrel", "bushy tail", "ear tufts", "stuffed cheeks", "acorn", "bird feeder", "broken sword",
                     "arrow through the tail", "snapped arrow", "chewed wizard hat", "split horn", "young squirrel"],
        "pose": "sitting on a wrecked bird feeder, hugging an acorn and stuffing its cheek"}
HEAD_TOP = None

UP = np.array([0.0, 0.0, 1.0])
RIDGE, SLOPE = 5.7, math.atan2(3.6, 5.2)  # feeder: height of the ridge, pitch of the roof
YAW = 10.0  # feeder and squirrel are turned a little to its left


def A3(*v):
    return np.array(v, float)


def feeder_frame(H):
    return Local((0.2, 0.7, H - 0.1), rot_matrix(ry=5.0, rz=YAW))


def seat_frame(H):
    return Local(feeder_frame(H).p((0, -0.3, RIDGE)), rot_matrix(rz=YAW))


def in_frame(L, X, Y, Z):
    d = (X - L.c[0], Y - L.c[1], Z - L.c[2])
    return [sum(L.R[j, i] * d[j] for j in range(3)) / L.s for i in range(3)]


def seed_shape(f, c, u, s=1.0):
    """Sunflower seed: a plump teardrop along u."""
    f.add(Cone(c - u * 0.22 * s, c + u * 0.42 * s, config.fdm_pick(0.36 * s, 0.58), config.fdm_pick(0.3, 0.52)), 0.05)


# ------------------------------------------------------------------ bird feeder
def feeder(f, H, seed):
    L = feeder_frame(H)
    p = config.fdm_pick
    c, s = math.cos(SLOPE), math.sin(SLOPE)
    rng = np.random.default_rng(seed)
    lift = rng.uniform(-0.1, 0.12, (2, 8, 12))
    skew = rng.uniform(-0.22, 0.22, (2, 8, 12))
    lift, skew = lift * p(1, 0), skew * p(1, 0.4)
    gone = np.zeros((2, 8, 12), bool)
    for q in ((1, 2, 1), (1, 3, 8), (0, 2, 8), (0, 1, 1)):  # shingles torn off
        gone[q] = not config.FDM
    HY = p(5.1, 4.8)

    def house(X, Y, Z):
        x, y, z = in_frame(L, X, Y, Z)
        n = (z - RIDGE) * c + np.abs(x) * s  # height above the slope
        t = np.abs(x) * c - (z - RIDGE) * s  # distance down it from the ridge
        side = (x > 0).astype(int)
        r0 = np.clip(np.floor(t / 1.5).astype(int), 0, 7)
        yy = (y + 7.0) / 1.55 + 0.5 * (r0 % 2)
        k = np.clip(np.floor(yy).astype(int), 0, 11)
        u = t / 1.5 - r0 + skew[side, r0, k]
        lap = np.clip(0.38 * np.minimum((u + 0.1) / 0.95, (1.18 - u) / 0.14), -0.1, 0.4) + lift[side, r0, k]
        lap = np.where(gone[side, r0, k], -0.12, lap)
        gap = np.abs(yy - np.round(yy)) * 1.55
        slot = p(0.24, 0.18) * np.clip(1.0 - gap / p(0.2, 0.3), 0, 1)
        d = np.maximum(n - lap + slot, -(n + p(0.95, 1.7)))
        d = np.maximum(np.maximum(d, t - 6.3 - 0.25 * skew[side, r0, k]), np.abs(y) - HY)
        board = np.abs((x + 0.65) % 1.3 - 0.65)
        plank = 0.16 * np.clip(1.0 - board / 0.2, 0, 1)  # upright boards in the gables
        rail = 0.16 * np.clip(1.0 - np.abs((z + 0.1) % 1.2 - 0.6) / 0.2, 0, 1)  # laid boards on the long sides
        wall = np.maximum(np.maximum(np.abs(x) - 3.8 + rail, np.abs(y) - 4.2 + plank), np.maximum(n + 0.5, -0.4 - z))
        return np.minimum(d, wall) * 0.85

    f.add(Func(house, (-8, -7, H - 0.5), (8, 8, H + 6.8)), 0.0)
    f.add(L.box((0, 0, 0.3), (4.7, 5.0, 0.5), 0.12), 0.0)  # floor board
    for y0, y1 in ((-5.4, -2.0), (-1.9, 5.4)):  # ridge capping in two lengths
        f.add(L.cone((0, y0, RIDGE + 0.05), (0, y1, RIDGE + 0.05), 0.5), 0.06)
    for sx in (-1, 1):  # corner posts
        for sy in (-1, 1):
            f.add(L.box((sx * 3.75, sy * 4.15, 1.6), (p(0.42, 0.56), p(0.42, 0.56), 1.7), 0.1), 0.0)
    # entrance hole with a turned rim
    hc = A3(0, -4.2, 2.35)
    f.sub(Cone(L.p(hc + A3(0, 0.9, 0)), L.p(hc - A3(0, 2.0, 0)), 1.5), 0.0)
    th = np.linspace(0, 2 * math.pi, 25)
    f.add(Tube([L.p(hc + A3(1.75 * math.cos(a), -0.1, 1.75 * math.sin(a))) for a in th], [config.fdm_pick(0.36, 0.5)] * 25), 0.05)


class Ring(Func):
    """Chain link: a torus stretched along u, in the plane of u and v."""

    def __init__(self, c, u, v, R, r, stretch):
        c, u = np.asarray(c, float), _n(np.asarray(u, float))
        v = _n(np.asarray(v, float) - (np.asarray(v, float) @ u) * u)
        w = np.cross(u, v)

        def fn(X, Y, Z):
            p = (X - c[0], Y - c[1], Z - c[2])
            a, b, e = (sum(q[i] * p[i] for i in range(3)) for q in (u, v, w))
            a = np.maximum(np.abs(a) - stretch, 0)
            return np.sqrt((np.sqrt(a * a + b * b) - R) ** 2 + e * e) - r

        m = R + r + stretch
        super().__init__(fn, c - m, c + m)


class Blade(Func):
    """Sword blade from a to b, flat side facing `nn`: lens-shaped section with a fuller; `tip` mm run to a point."""

    def __init__(self, a, b, w, t, nn, tip=0.0):
        a, b = np.asarray(a, float), np.asarray(b, float)
        d = _n(b - a)
        side = _n(np.cross(nn, d))
        nn = np.cross(d, side)
        ln = float(np.linalg.norm(b - a))

        def fn(X, Y, Z):
            p = [X - a[0], Y - a[1], Z - a[2]]
            u, v, n = (sum(e[i] * p[i] for i in range(3)) for e in (d, side, nn))
            hw = w / 2 * (np.clip((ln - u) / tip, config.fdm_pick(0.12, 0.55), 1.0) if tip else 1.0)
            e = np.abs(v) / (w / 2)
            half = t / 2 * (1.0 - config.fdm_pick(0.6, 0.35) * np.clip((e - 0.3) / 0.7, 0, 1))
            half = half - 0.16 * np.clip(1.0 - e / 0.3, 0, 1) * np.clip((ln - tip - u) / 0.4, 0, 1)  # fuller
            return np.maximum(np.maximum(np.abs(v) - hw, (np.abs(n) - half) * 0.85), np.maximum(-u, u - ln))

        m = max(w, t)
        super().__init__(fn, np.minimum(a, b) - m, np.maximum(a, b) + m)


# ------------------------------------------------------------------ what did not work
def sword(f, H):
    rf = config.r_feature
    t = config.fdm_pick(1.1, 1.8)
    # hilt end, lying on the grass with its pommel up on the seed
    o = A3(8.2, -4.3, H + 1.15)
    d = _n(A3(0.12, 1.0, -0.06))
    sd = _n(np.cross(UP, d))
    ops = OpList()
    ops.add(Blade(o, o + d * 6.2, 2.1, t, UP + sd * 0.25), 0.0)
    e = o + d * 6.2
    ops.sub(Box(e + sd * 0.8 - d * 0.1, (1.0, 0.6, 1.5), 0.0, rot_matrix(rz=34)), 0.0)  # ragged break
    ops.sub(Box(e - sd * 0.7 + d * 0.2, (0.9, 0.45, 1.5), 0.0, rot_matrix(rz=-48)), 0.0)
    for u, sg in ((2.0, 1), (3.6, -1), (4.6, 1)):  # notches: it was tried more than once
        ops.sub(Cone(o + d * u + sd * sg * 1.2 - UP * 2, o + d * u + sd * sg * 1.2 + UP * 2, 0.36), 0.0)
    g = config.fdm_pick(0.46, 0.6)
    ops.add(Tube([o - sd * 2.1 + d * 0.5, o - sd * 1.1 + d * 0.05, o, o + sd * 1.1 + d * 0.05, o + sd * 2.1 + d * 0.5], [g * 1.25, g, g * 1.15, g, g * 1.25]), 0.06)
    ops.add(Cone(o, o - d * 2.5, rf(0.46), rf(0.4)), 0.05)
    for j in range(config.fdm_pick(4, 3)):  # wire on the grip
        q = o - d * (0.7 + (0.52 if not config.FDM else 0.7) * j)
        ops.add(Cone(q - d * 0.08, q + d * 0.08, config.fdm_pick(0.58, 0.68)), 0.03)
    ops.add(Ellipsoid(o - d * 3.0, (0.85, 0.85, 0.7)), 0.05)
    # point end, driven into the lawn where it flew off
    a, b = A3(8.4, 5.6, H + 4.6), A3(7.7, 4.5, H - 0.7)
    n = A3(0.7, -0.7, 0.1)
    ops.add(Blade(a, b, 2.1, t, n, tip=1.4), 0.0)
    dd = _n(b - a)
    s2 = _n(np.cross(n, dd))
    M = np.stack([s2, _n(np.cross(dd, s2)), dd], 1)
    ops.sub(Box(a + s2 * 0.75, (0.9, 1.5, 0.55), 0.0, M @ rot_matrix(ry=32)), 0.0)
    if not config.FDM:
        ops.sub(Box(a - s2 * 0.75, (0.9, 1.5, 0.4), 0.0, M @ rot_matrix(ry=-46)), 0.0)
    for op, q, k in ops.ops:
        f.apply(q, op, k, reach=0.1)
    for j in range(5):  # clods round the cut
        an = j * 1.3
        f.add(Ellipsoid(A3(7.8 + 1.0 * math.cos(an), 4.7 + 1.0 * math.sin(an), H + 0.1), (0.6, 0.5, 0.45)), 0.15)


def arrow(f, a, b, side, head=True, fletch=True):
    """Shaft a -> b with a head at b and feathers at a."""
    r = config.fdm_pick(0.36, 0.6)
    d = _n(b - a)
    w0 = _n(side - (side @ d) * d)
    w1 = np.cross(d, w0)
    f.add(Cone(a, b, r, r), 0.0)
    if head:
        f.add(FlatCone(b - d * 0.1, b + d * 1.8, 1.05, config.r_feature(0.2), config.fdm_pick(0.75, 1.05), side=w0, rr=0.2), 0.05)
        f.add(Cone(b - d * 0.5, b + d * 0.2, r * 1.35), 0.05)
    if fletch:
        for j in range(3):
            an = math.pi / 2 + j * 2 * math.pi / 3
            w = math.cos(an) * w0 + math.sin(an) * w1
            f.add(FlatCone(a + w * 0.45 + d * 0.15, a + w * 0.35 + d * 2.0, 0.72, 0.4, config.fdm_pick(0.6, 1.0), side=w, rr=0.12), 0.03)


def broken_arrow(f, H):
    r = config.fdm_pick(0.36, 0.6)
    a0, a1 = A3(5.9, -8.9, H + 0.75), A3(2.4, -9.6, H + 0.55)
    arrow(f, a0, a1, UP, head=False)
    f.add(Cone(a1, a1 + A3(-0.55, 0.2, 0.3), r * 0.85, config.r_feature(0.2)), 0.0)
    b0, b1 = A3(1.7, -8.5, H + 0.75), A3(-1.6, -9.7, H + 0.5)
    arrow(f, b0, b1, A3(0.3, -0.9, 0.2), fletch=False)
    f.add(Cone(b0, b0 + A3(0.6, -0.05, 0.25), r * 0.85, config.r_feature(0.2)), 0.0)


def hat(f, H):
    """The wizard's: brim up on one side, crown fallen over, and a bite taken out of it."""
    L = Local((-7.75, -4.3, H + 0.45), rot_matrix(rx=12, ry=-8, rz=-25), 0.93)
    t = config.fdm_pick(0.42, 0.72)
    ops = OpList()

    def brim(X, Y, Z):
        x, y, z = in_frame(L, X, Y, Z)
        r = np.sqrt(x * x + y * y)
        th = np.arctan2(y, x)
        zz = 0.3 * np.sin(2 * th + 0.6) * (r / 2.8) ** 2 + 0.18 * np.sin(5 * th) * (r / 2.8) ** 3
        roll = 0.14 * np.clip(1 - np.abs(r - 2.65) / 0.25, 0, 1)
        a, b = np.abs(z - zz) - t - roll + 0.25, r - 2.6
        return (np.hypot(np.maximum(a, 0), np.maximum(b, 0)) + np.minimum(np.maximum(a, b), 0) - 0.25) * 0.8

    ops.add(Func(brim, L.c - 3.3, L.c + 3.3), 0.0)
    for an, q in ((-1.05, 2.95), (-1.38, 2.7), (-1.7, 2.95)):  # the bite
        ops.sub(L.cone((q * math.cos(an), q * math.sin(an), -2), (q * math.cos(an), q * math.sin(an), 2), 0.62), 0.0)
    Q = catmull(A3((0, 0, 0), (0.05, 0.1, 1.4), (-0.1, 0.35, 2.7), (-0.95, 0.65, 3.65), (-2.0, 0.8, 3.45), (-2.7, 0.85, 2.7)).reshape(-1, 3), 8)
    s = arclen(Q) / arclen(Q)[-1]
    rr = np.interp(s, [0, 0.2, 0.45, 0.65, 0.85, 1], [1.7, 1.3, 0.9, 0.66, 0.46, 0.32])
    rr = rr + 0.07 * np.sin(s * 24) * np.clip(np.sin(math.pi * s), 0, 1)  # crumpled
    ops.add(Tube([L.p(q) for q in Q], np.maximum(rr, config.min_feature() / 2), exact=True), 0.3)
    th = np.linspace(0, 2 * math.pi, 25)
    ops.add(Tube([L.p((1.6 * math.cos(a), 1.6 * math.sin(a), 0.62)) for a in th], [0.32] * 25), 0.05)  # band
    ops.add(L.box((0.35, -1.75, 0.68), (0.5, 0.3, 0.45), 0.08, rot_matrix(rz=10)), 0.02)  # buckle
    ops.sub(L.box((0.35, -2.08, 0.68), (0.24, 0.16, 0.2), 0.0, rot_matrix(rz=10)), 0.0)
    for q in ((-0.55, -1.35, 1.35), (0.75, -0.95, 1.75)):  # stars
        for a in (0, 60, 120):
            u = A3(math.cos(math.radians(a)), 0, math.sin(math.radians(a))) * 0.36
            ops.add(L.cone(A3(*q) - u, A3(*q) + u, 0.16), 0.02)
    f.apply_ops(ops.ops)


def horn(f, H):
    """War horn, blown at it once; the bell has split."""
    Q = catmull(np.array([(-5.2, 8.2, 1.0), (-6.4, 7.0, 0.9), (-7.4, 5.4, 1.0), (-8.1, 3.7, 1.35), (-8.6, 2.2, 1.9)], float) + UP * H, 8)
    s = arclen(Q) / arclen(Q)[-1]
    rr = np.interp(s, [0, 0.3, 0.7, 0.9, 1], [0.42, 0.62, 1.1, 1.5, 1.8])
    ops = OpList()
    ops.add(Tube(Q, rr, exact=True), 0.0)
    d = _n(Q[-1] - Q[-3])
    e = Q[-1]
    ops.sub(Box(e + d * 1.5, (3, 1.5, 3), 0.0, np.stack([_n(np.cross(d, UP)), d, np.cross(_n(np.cross(d, UP)), d)], 1)), 0.0)
    w = config.fdm_pick(0.7, 1.3)
    ops.sub(Tube([e + d * 0.4, e - d * 1.5, e - d * 2.4], [1.85 - w, 1.4 - w, 0.25]), 0.05)
    side = _n(np.cross(d, UP))
    for a, ln in ((0.35, 2.6), (2.0, 1.7))[:config.fdm_pick(2, 1)]:  # cracks
        o = math.cos(a) * UP + math.sin(a) * side
        q = np.cross(o, d)
        for g in (1.1, 1.4, 1.7, 2.0):
            ops.sub(Tube([e + o * g + d * 0.2, e + o * g - d * ln * 0.4 + q * 0.2, e + o * g - d * ln * 0.7 - q * 0.15, e + o * g - d * ln], [0.42, 0.3, 0.24, 0.12]), 0.0)
    for v in (0.12, 0.45, 0.72):  # bands
        i = int(v * (len(Q) - 1))
        t = _n(Q[i + 1] - Q[i])
        ops.add(Cone(Q[i] - t * 0.2, Q[i] + t * 0.2, rr[i] + 0.17), 0.02)
    ops.add(Cone(Q[0] - _n(Q[1] - Q[0]) * 0.3, Q[0], 0.62, 0.4), 0.05)
    f.apply_ops(ops.ops)


def acorn(f, c, R, s):
    """Acorn, point down in its frame, with a scaled cap."""
    L = Local(c, R, s)
    for op, q, k in (("add", L.ell((0, 0, -0.2), (1.55, 1.55, 1.95)), 0.0), ("add", L.cone((0, 0, -1.9), (0, 0, -2.35), 0.4, 0.22), 0.25)):
        f.apply(q, op, k)

    def cap(X, Y, Z):
        x, y, z = in_frame(L, X, Y, Z)
        z0 = z - 0.45
        r = np.sqrt((x / 1.82) ** 2 + (y / 1.82) ** 2 + (z0 / 1.4) ** 2)
        th = np.arctan2(y, x)
        v = z0 / 0.42
        knob = 0.13 * np.cos(th * 11 + math.pi * (np.floor(v) % 2)) * np.abs(np.sin(math.pi * v))
        return np.maximum((r - 1.0) * 1.4 - knob, -z0) * s * 0.85

    f.add(Func(cap, L.c - 2.4 * s, L.c + 2.4 * s), 0.03)
    q = max(0.32, config.r_feature(0.3) / s)
    f.add(L.cone((0, 0, 1.6), (0.3, 0, 2.4), q * 1.15, q), 0.1)


def lawn(f, H, seed):
    rng = np.random.default_rng(seed + 3)
    # seed: a drift under the entrance hole, thinning out over the grass
    L = feeder_frame(H)
    c0 = L.p((-0.4, -5.6, 0.0))
    f.add(Ellipsoid((c0[0], c0[1], H - 0.1), (3.0, 1.6, 0.95)), 0.2)
    for i in range(config.fdm_pick(75, 34)):
        x, y = c0[0] + rng.normal(0, 1.7), c0[1] - abs(rng.normal(0, 1.3)) + 0.5
        if math.hypot(x, y) > 10.6 or math.hypot(x + 7.9, y + 4.6) < 3.2:
            continue
        e = ((x - c0[0]) / 3.0) ** 2 + ((y - c0[1]) / 1.6) ** 2
        z = H + 0.12 + 0.95 * math.sqrt(max(0.0, 1 - e))
        t = rng.uniform(0, 2 * math.pi)
        seed_shape(f, A3(x, y, z), _n(A3(math.cos(t), math.sin(t), rng.uniform(-0.1, 0.35))), rng.uniform(0.9, 1.1))
    sword(f, H)
    broken_arrow(f, H)
    hat(f, H)
    horn(f, H)
    for x, y, a, s in ((4.6, 8.9, 200, 0.62), (-9.6, -0.6, 70, 0.6)):
        acorn(f, A3(x, y, H + 0.9), rot_matrix(rx=76, rz=a), s)
    # the last links of the chain, off the back of the ridge and over the grass
    r = config.fdm_pick(0.31, 0.56)
    R = config.fdm_pick(0.62, 0.85)
    Q = [A3(-2.6, 7.6, H + 0.55), A3(-1.1, 8.5, H + 0.6), A3(0.5, 9.1, H + 0.6), A3(2.1, 9.2, H + 0.6)]
    for j, q in enumerate(Q):
        u = _n((Q[j + 1] - q) if j + 1 < len(Q) else (q - Q[j - 1]))
        v = _n(np.cross(UP, u))
        f.add(Ring(q, u, v + UP * (0.45 if j % 2 else -0.45), R, r, 0.42), 0.0)
    # grass: tapering blades that bend outward
    for x, y, m in ((-8.9, 5.8, 0.9), (10.1, -0.4, 0.9), (-4.4, 9.2, 1.0), (7.1, 7.4, 1.1), (10.0, 3.4, 0.8),
                    (5.6, 6.6, 1.0), (-6.0, 1.0, 1.0), (6.2, 1.6, 1.0)):
        k = config.fdm_pick(6, 3)
        for j in range(k):
            a = 2 * math.pi * (j + rng.uniform(-0.3, 0.3)) / k
            u = A3(math.cos(a), math.sin(a), 0.0)
            ln = m * rng.uniform(1.7, 3.1)
            c = A3(x, y, H - 0.2) + u * 0.36
            b = rng.uniform(0.4, 1.0)
            out = np.hypot(*(c + u * b * 1.2)[:2]) + 0.6
            b -= max(0.0, out - 11.3)  # none cut off by the rim of the base
            f.add(Tube([c, c + UP * ln * 0.55 + u * b * 0.35, c + UP * ln + u * b * 1.2], config.fdm_pick([0.42, 0.4, 0.31], [0.66, 0.66, 0.62])), 0.08)


# ------------------------------------------------------------------ squirrel
def head_mass(f, L, cheeks=(1.0, 1.0), k=0.6):
    """Skull, muzzle, cheeks and ears in the frame L (faces -y). `cheeks`: how full, right and left."""
    s = L.s
    mn = config.min_feature() / s
    ops = OpList()
    ops.add(L.ell((0, 0.1, 0.25), (2.95, 3.05, 2.7)), k * s)
    ops.add(L.ell((0, -1.6, 0.35), (1.7, 1.8, 1.7)), 0.8 * s)  # bridge of the nose
    ops.add(L.ell((0, -2.85, -0.55), (1.2, 1.45, 1.02)), 0.6 * s)  # muzzle
    ops.add(L.ell((0, -2.4, -1.35), (0.95, 1.2, 0.7)), 0.4 * s)  # chin
    for sx, c in zip((-1, 1), cheeks):
        ops.add(L.ell((sx * (1.5 + 0.35 * c), -1.35, -1.05), (1.65 * c, 1.7 * c, 1.5 * c)), 0.45 * s)
    for sx in (-1, 1):
        b, d = A3(sx * 1.75, 0.75, 2.1), _n(A3(sx * 0.42, 0.16, 1.0))
        side = _n(L.R @ A3(1.0, sx * 0.55, 0.0))
        ops.add(FlatCone(L.p(b - d * 0.4), L.p(b + d * 1.9), 1.3 * s, 0.45 * s, max(1.0, 1.3 * mn) * s, side=side, rr=0.3 * s), 0.35 * s)
    f.apply_ops(ops.ops)


def face(f, L, tufts=True):
    """Eyes, nose, mouth, teeth, hollows of the ears."""
    s = L.s
    mn = config.min_feature() / 2 / s
    for sx in (-1, 1):
        e = A3(sx * 1.88, -1.78, 0.55)
        look = _n(A3(sx * 0.66, -0.75, 0.1))
        f.sub(L.sphere(e + look * 0.3, 1.2), 0.15 * s)  # socket
        f.add(L.sphere(e - look * 0.3, 1.2), 0.02 * s)  # all dark, no pupil
        nz = _n(UP - 0.5 * look + A3(sx * 0.12, 0, 0))  # upper lid, arched over the eye
        o, ro = L.p(e - look * 0.3), 1.31 * s
        nw = L.R @ nz

        def lid(X, Y, Z, o=o, nw=nw, ro=ro):
            p = (X - o[0], Y - o[1], Z - o[2])
            return smax(np.sqrt(p[0] ** 2 + p[1] ** 2 + p[2] ** 2) - ro, 0.62 * s - (p[0] * nw[0] + p[1] * nw[1] + p[2] * nw[2]), 0.14 * s)

        f.add(Func(lid, o - ro, o + ro), 0.07 * s)
        ex = _n(np.cross(nw, UP + 0.01))
        ey = np.cross(nw, ex)
        f.add(Tube([o + nw * 0.63 * s + (ex * math.cos(a) + ey * math.sin(a)) * 1.07 * s for a in np.linspace(0, 2 * math.pi, 37)], [0.13 * s] * 37), 0.04 * s)  # its edge
        u = _n(np.cross(look, UP))
        v = np.cross(u, look)
        n = 25
        pts, rs = [], []
        for a in np.linspace(0, 2 * math.pi, n):  # lids: a rim, heavier above, drawn out to a corner in front
            ca, sa = math.cos(a), math.sin(a)
            front = max(0.0, ca * -sx * (1 if u[0] > 0 else -1))
            pts.append(L.p(e + look * (0.3 - 0.2 * front) + (u * ca * (1.0 + 0.2 * front) + v * sa * 0.93) * 1.08))
            rs.append(max(0.17 + 0.07 * max(0.0, sa), 0.6 * mn) * s)
        f.add(Tube(pts, rs), 0.1 * s)
        b, d = A3(sx * 1.75, 0.75, 2.1), _n(A3(sx * 0.42, 0.16, 1.0))  # ear
        side = _n(A3(1.0, sx * 0.55, 0.0))
        fr = _n(np.cross(side, d))
        fr = fr if fr[1] < 0 else -fr
        if s > 0.8 or not config.FDM:
            f.sub(Ellipsoid(L.p(b + d * 0.85 + fr * (0.95 if config.FDM or s < 0.8 else 0.76)), A3(0.75, 0.55, 1.3) * s, L.R @ np.stack([side, fr, d], 1)), 0.1 * s)
        if tufts:
            t = b + d * 1.9
            for j in (-1, 0, 1):
                w = _n(d + side * j * 0.22 + A3(0, 0.1, 0))
                f.add(Tube([L.p(t - d * 0.5 + side * j * 0.26), L.p(t + w * 0.55), L.p(t + _n(w + A3(0, 0.25, 0)) * (1.25 - 0.5 * abs(j)))],
                           [0.4 * s, max(0.34, mn) * s, max(0.22, mn) * s], exact=True), 0.14)
        # nostril, smile
        f.sub(L.sphere((sx * 0.3, -4.38, -0.32), 0.12), 0.02)
        f.sub(Tube([L.p((0, -4.2, -1.0)), L.p((sx * 0.5, -3.95, -1.22)), L.p((sx * 1.0, -3.35, -1.15)), L.p((sx * 1.3, -2.9, -0.85))], [0.15 * s] * 4), 0.05 * s)
    f.add(L.ell((0, -4.12, -0.2), (0.55, 0.4, 0.38)), 0.05 * s)
    for sx in (-1, 1):
        f.sub(L.sphere((sx * 0.27, -4.48, -0.24), 0.12), 0.02 * s)
    f.sub(L.cone((0, -4.4, -0.55), (0, -4.2, -1.0), 0.12), 0.03 * s)
    w = max(0.42, 1.05 * mn)
    f.add(L.box((0, -3.7, -1.42), (w, max(0.32, mn), 0.55), 0.1), 0.02 * s)  # front teeth
    if not config.FDM and s > 0.8:
        f.sub(L.cone((0, -4.05, -1.2), (0, -4.05, -2.2), 0.09), 0.0)


def surface(f, step, seed, keep):
    """Points spread over the surface of the field, at least `step(p)` apart, with their outward normals."""
    i = np.nonzero(np.abs(f.d) < 0.55 * f.h)
    P = f.lo + f.h * np.stack(i, 1).astype(float)
    P = P[keep(P)]
    rng = np.random.default_rng(seed)
    P = P[rng.permutation(len(P))]
    st = step(P)
    tree = cKDTree(P)
    alive = np.ones(len(P), bool)
    out = []
    for j in range(len(P)):
        if alive[j]:
            out.append(j)
            alive[tree.query_ball_point(P[j], st[j])] = False
    P = P[out]
    N = gradient(f, P)
    return P - N * f.sample(P)[:, None], N, st[out]


def gradient(f, P, e=0.25):
    N = np.stack([f.sample(P + e * a) - f.sample(P - e * a) for a in np.eye(3)], 1)
    return N / (np.linalg.norm(N, axis=1)[:, None] + 1e-9)


def lay_fur(f, P, N, F, size, lift=0.2):
    """Overlapping locks: each starts under the surface, follows it along the flow F and ends a little proud of it."""
    F = F - (F * N).sum(1)[:, None] * N
    ln = np.linalg.norm(F, axis=1)
    ok = ln > 0.12
    P, N, F, size = P[ok], N[ok], F[ok] / ln[ok, None], size[ok]
    path, nrm = [P], [N]
    for _ in range(3):  # walk over the surface as it was before the first lock
        q = path[-1] + F * (0.55 * size)[:, None]
        for _ in range(2):
            n = gradient(f, q)
            q = q - n * np.clip(f.sample(q), -0.6, 0.6)[:, None]
        F = F - (F * n).sum(1)[:, None] * n
        F /= np.linalg.norm(F, axis=1)[:, None] + 1e-9
        path.append(q)
        nrm.append(n)
    rt = 0.6 * config.min_feature() / 2
    for i, z in enumerate(size):
        rs = [0.42 * z, 0.42 * z, 0.34 * z, max(0.2 * z, rt)]
        up = [-0.1 * z, 0.06 * z, 0.14 * z, lift * z * 0.9]
        f.add(Tube([path[j][i] + nrm[j][i] * (up[j] - rs[j]) for j in range(4)], rs), 0.04)


def tail(f, S):
    """The plume: a flat core under overlapping locks that sweep out and up from it."""
    Q = catmull(np.array([(0.0, 3.6, 1.9), (-0.1, 5.4, 1.7), (-0.5, 7.0, 3.0), (-1.0, 7.6, 5.6), (-1.6, 7.2, 8.6), (-2.2, 6.3, 11.4),
                          (-2.7, 6.0, 13.8), (-3.0, 7.0, 15.6), (-2.9, 8.5, 15.5), (-2.6, 9.1, 14.2)]), 12)
    widths = (1.2, 1.7, 2.4, 3.0, 3.3, 3.3, 3.0, 2.5, 1.9, 1.0)
    s = arclen(Q)
    si = np.linspace(0, s[-1], 600)
    P = np.stack([np.interp(si, s, Q[:, k]) for k in range(3)], 1)
    w = np.interp(si / s[-1], np.linspace(0, 1, len(widths)), widths)
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    A = A3(1.0, 0, 0) - T * T[:, :1]
    A /= np.linalg.norm(A, axis=1)[:, None]
    B = np.cross(T, A)
    flat = 0.6
    ops = OpList()
    core = 0.62
    for i in range(0, len(P) - 1, 12):
        M = S.R @ np.stack([A[i], B[i], T[i]], 1)
        ops.add(Ellipsoid(S.p(P[i]), (core * w[i], core * flat * w[i] + 0.15, 0.9), M), 0.25)
    rng = np.random.default_rng(77)
    rt = config.fdm_pick(0.27, 0.55)
    pitch, wide = config.fdm_pick((1.15, 1.2), (1.6, 1.7))
    x, ring = 0.2, 0
    while x < si[-1]:
        i = int(x / si[-1] * (len(si) - 1))
        n = max(5, int(round(2 * math.pi * w[i] * 0.75 / wide)))
        for j in range(n):
            a = 2 * math.pi * (j + 0.5 * (ring % 2) + rng.uniform(-0.18, 0.18)) / n
            ca, sa = math.cos(a), math.sin(a)
            i0 = min(max(i + rng.integers(-6, 7), 0), len(si) - 1)
            ln = (0.75 + 0.45 * w[i0]) * rng.uniform(1.3, 1.75)
            q = []
            for v, rad in ((0.0, 0.42), (0.3, 0.7), (0.65, 0.92), (1.0, 1.06 + 0.12 * abs(ca))):
                g = x + (i0 - i) * si[-1] / (len(si) - 1) + v * ln
                m = min(int(g / si[-1] * (len(si) - 1)), len(si) - 1)
                over = max(0.0, g - si[-1])
                ww = max(w[m], 0.9) * rad * (1.0 if over == 0 else max(0.25, 1 - over * 0.5))
                twist = a + 0.22 * v * math.sin(3 * x)
                q.append(S.p(P[m] + T[m] * over + A[m] * ww * math.cos(twist) + B[m] * ww * flat * math.sin(twist)))
            rb = config.fdm_pick(0.62, 0.8)
            q = catmull(np.array(q), 3)
            ops.add(Tube(q, np.interp(np.linspace(0, 1, len(q)), [0, 0.3, 0.65, 1], [rb, rb * 1.08, rb * 0.84, rt]), exact=True), 0.04)
        x += pitch
        ring += 1
    f.apply_ops(ops.ops)
    return S.p(P[330]), S.R @ T[330], S.R @ A[330], S.R @ B[330]


def fingers(f, pts, r):
    for q in pts:
        f.add(Tube(q, [r * 1.08, r, r * 0.92]), 0.05)


def squirrel(H, h, R_top, seed):
    """The animal in a field of its own, so that its fur leaves the feeder alone."""
    S, L0 = seat_frame(H), feeder_frame(H)
    rf = config.r_feature
    f = Field((-10.5, -7.5, H + 2.0), (7.0, R_top + 0.6, H + 24.0), h)
    HL = Local(S.p((0.1, -1.5, 9.9)), S.R @ rot_matrix(rx=4, ry=9, rz=15), 1.0)  # turned to its left, cocked
    ops = OpList()
    for c, r in (((0, 2.0, 2.7), (3.0, 2.9, 3.0)), ((0, 0.4, 3.3), (2.8, 2.6, 3.0)), ((0, 1.1, 5.6), (2.5, 2.3, 2.7)), ((0, -0.2, 6.5), (2.3, 2.0, 2.4)), ((0, -0.4, 8.0), (2.0, 1.9, 1.8))):
        ops.add(S.ell(c, r), 0.9)
    feet, arms = [], []
    for sx in (-1, 1):  # folded hind leg: hip, knee up beside the belly, heel under the rump
        on = lambda x, y, u: L0.p((x, y, RIDGE - abs(x) * math.tan(SLOPE) + u))  # noqa: E731
        he, ba = on(sx * 3.35, 1.3, 1.15), on(sx * 3.75, -2.6, 0.95)
        hip, kn = S.p((sx * 1.9, 2.2, 2.4)), S.p((sx * 3.15, -1.5, 2.1))
        ops.add(Tube([hip, S.p((sx * 2.7, 0.5, 2.5)), kn], [2.3, 2.05, 1.25], exact=True), 0.5)
        ops.add(Tube([kn, he], [1.05, 0.8], exact=True), 0.3)
        d = _n(ba - he)
        nr = _n(L0.R @ A3(sx * math.sin(SLOPE), 0, math.cos(SLOPE)))
        s = np.cross(d, nr)
        ops.add(Ellipsoid((he + ba) / 2 - nr * 0.15, (1.0, 2.45, 0.75), np.stack([s, d, nr], 1)), 0.25)
        feet.append((ba, d, s, nr))
    # right arm round the acorn, left hand at the mouth
    ac = S.p((-0.55, -3.75, 5.0))
    arm_r = [S.p(q) for q in ((-1.8, -0.7, 7.0), (-3.3, -1.9, 5.0), (-2.4, -4.4, 4.4))]
    arm_l = [S.p(q) for q in ((1.8, -0.7, 7.0), (3.5, -2.3, 5.5), (2.75, -4.35, 6.9))]
    for a in (arm_r, arm_l):
        ops.add(Tube(a, [1.25, 1.0, 0.66], exact=True), 0.35)
    f.apply_ops(ops.ops)
    head_mass(f, HL, cheeks=(1.0, 1.22), k=0.7)

    # ---- coat
    bare = [(HL.p((0, -3.5, -0.5)), 1.5)] + [(HL.p((sx * 2.1, -2.0, 0.6)), 1.5) for sx in (-1, 1)] + [(HL.p((sx * 2.3, 0.85, 3.5)), 1.35) for sx in (-1, 1)] \
        + [(a[-1], 0.9) for a in (arm_r, arm_l)] + [(ac, 1.7)] + [(b - d * 0.7, 1.9) for b, d, _s, _n2 in feet]
    I = S.R.T
    hc = HL.c

    def keep(P):
        k = np.ones(len(P), bool)
        for c, r in bare:
            k &= np.linalg.norm(P - c, axis=1) > r
        q = (P - S.c) @ I.T
        return k & (q[:, 2] > -1.0)

    def headness(P):
        return np.clip((3.9 - np.linalg.norm(P - hc, axis=1)) / 0.7, 0, 1)

    def size(P):
        q = (P - S.c) @ I.T
        chest = np.clip(1 - np.linalg.norm((q - A3(0, -2.3, 6.8)) / A3(2.2, 1.6, 1.7), axis=1), 0, 0.4) / 0.4
        return config.fdm_pick(1.0, 1.45) * (0.95 - 0.27 * headness(P) + 0.3 * chest)

    P, N, z = surface(f, lambda P: size(P) * 0.8, seed, keep)
    q = (P - S.c) @ I.T
    F = np.tile(A3(0, 0.35, -1.0), (len(P), 1))  # down the body and back
    F[:, 0] += 0.25 * np.sign(q[:, 0])
    leg = np.clip((np.abs(q[:, 0]) - 1.6) / 0.8, 0, 1) * (q[:, 2] < 4.4)
    F = F * (1 - leg[:, None]) + leg[:, None] * np.stack([0.8 * np.sign(q[:, 0]), np.full(len(P), 0.6), np.full(len(P), -0.6)], 1)
    for a in (arm_r, arm_l):  # along the arms
        for i in (0, 1):
            u = I @ (a[i + 1] - a[i])
            ln = np.linalg.norm(u)
            t = np.clip(((P - a[i]) @ (a[i + 1] - a[i])) / ln ** 2, 0, 1)
            near = np.linalg.norm(P - (a[i] + t[:, None] * (a[i + 1] - a[i])), axis=1) < 1.35
            F[near] = u / ln
    F = F @ S.R.T
    hd = headness(P)[:, None]
    away = P - HL.p((0, -4.2, -0.3))
    away /= np.linalg.norm(away, axis=1)[:, None]
    F = F * (1 - hd) + hd * (away + A3(0, 0, -0.25))
    lay_fur(f, P, N, F, z)
    for sx in (-1, 1):  # cheek ruff, standing off the neck
        for j in range(3):
            c = A3(2.65 if sx > 0 else -2.25, -0.5 + 0.55 * j, -0.9 - 0.4 * j)
            d = _n(A3(sx * 0.75, 0.75, -0.55 - 0.1 * j))
            f.add(Tube([HL.p(c - d * 0.3), HL.p(c + d * 0.35), HL.p(c + d * 0.85 + A3(0, 0, -0.35))], [0.6, 0.52, rf(0.25)]), 0.08)
    for x, y, z0 in ((0, -2.0, 7.5), (-0.9, -1.9, 7.3), (0.9, -1.9, 7.3), (-0.45, -2.15, 6.8), (0.5, -2.15, 6.8), (1.3, -1.9, 6.4), (0.15, -2.3, 6.1)):  # bib
        f.add(Tube([S.p((x, y + 0.3, z0 + 0.4)), S.p((x * 1.05, y - 0.25, z0 - 0.4)), S.p((x * 1.1, y - 0.4, z0 - 1.3))], [0.6, 0.52, rf(0.26)]), 0.06)
    at, tt, ta, tb = tail(f, S)
    face(f, HL)

    # ---- acorn and hands
    acorn(f, ac, S.R @ rot_matrix(rx=-16, ry=-14), 1.0)
    r = config.fdm_pick(0.33, 0.56)
    AL = Local(ac, S.R)
    f.add(Sphere(arm_r[2], 0.78), 0.25)
    n = config.fdm_pick(4, 3)
    fingers(f, [[AL.p((-1.55, -1.0, z)), AL.p((-0.85, -1.62, z - 0.05)), AL.p((0.05, -1.72, z - 0.15))] for z in np.linspace(0.05, -1.4, n)], r)
    # left hand pinching a seed at the corner of the mouth
    wr = arm_l[2]
    hand = S.p((2.35, -4.95, 7.45))
    f.add(Tube([wr, hand], [0.72, 0.72]), 0.2)
    sd = HL.p((1.0, -4.35, -1.65))
    u = _n(sd - hand)
    v = _n(np.cross(u, UP))
    w = np.cross(v, u)
    for j in range(n):
        a = -0.9 + 1.8 * j / (n - 1)
        o = (v * math.cos(a) * 0.9 + w * math.sin(a)) * 0.62
        f.add(Tube([hand + o * 0.8, hand + u * 0.6 + o * 1.05, sd - u * 0.1 + o * 0.6], [r * 1.05, r, r * 0.92]), 0.05)
    seed_shape(f, sd, _n(HL.p((0.3, -3.6, -1.3)) - sd), 1.15)
    # ---- toes with claws, over the edges of the shingles
    k = config.fdm_pick(5, 3)
    for b, d, s, nr in feet:
        for j in np.linspace(-1, 1, k):
            a = b + s * j * 0.82 - d * (0.25 + 0.3 * abs(j)) - nr * 0.2
            e = _n(d + s * j * 0.32)
            m = a + e * 0.75 + nr * 0.12
            t = a + e * 1.35 - nr * 0.2
            f.add(Tube([a, m, t], config.fdm_pick([0.42, 0.37, 0.34], [0.6, 0.6, 0.58])), 0.05)
            if not config.FDM:
                f.add(Cone(t, t + e * 0.35 - nr * 0.32, 0.27, 0.2), 0.03)
    # ---- the arrow in the tail
    d = _n(ta * 0.93 + tb * 0.22 + UP * -0.3)
    c = at + tt * 0.6
    arrow(f, c - d * 6.7, c + d * 5.3, UP)
    return f


def young(f, H):
    """The second squirrel, in the entrance hole."""
    L = feeder_frame(H)
    HL = Local(L.p((0.0, -5.15, 2.75)), L.R @ rot_matrix(rx=-4, ry=-12, rz=-8), 0.56)
    f.add(L.cone((0, -3.4, 2.3), (0, -4.8, 2.5), 1.2, 1.1), 0.05)
    head_mass(f, HL, cheeks=(1.2, 1.12))
    face(f, HL, tufts=False)
    r = config.fdm_pick(0.3, 0.56)
    for sx in (-1, 1):
        c = L.p((sx * 1.65, -4.75, 1.05))
        f.add(Sphere(c, 0.58), 0.1)
        for j in config.fdm_pick((-1, 0, 1), (-0.6, 0.6)):
            q = A3(sx * 1.65 + j * 0.46, -4.95, 1.15)
            f.add(Tube([L.p(q), L.p(q + A3(0, -0.5, -0.05)), L.p(q + A3(0, -0.65, -0.55))], [r] * 3), 0.05)


def build(seed=1903):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    h = config.vox(0.108)
    g = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 7.2), h)
    feeder(g, H, seed)
    young(g, H)
    lawn(g, H, seed)
    X, Y, Zg = g.grid()
    g.d = np.maximum(g.d, (H - 0.6) - np.broadcast_to(Zg, g.d.shape)).astype(np.float32)
    g.d = np.maximum(g.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.15)).astype(np.float32)
    f = squirrel(H, h, R_top, seed)
    solid = np.nonzero((f.d < 0).any((0, 1)))[0]
    HEAD_TOP = float(f.lo[2] + solid[-1] * f.h - H)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + g.to_manifold() + f.to_manifold()


def measure_height(m):
    """Highest point (tail or ear tufts) above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/normal_squirrel.py",
#  "items": [
#   {"id": "detail:normal_squirrel", "name": "Normal Squirrel", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 23.0, "preview": "dnd-minis/previews/detail/normal_squirrel.jpg", "hp": 1, "armor_class": 13, "challenge": 0.0, "stat_block": "Normal Squirrel (Homebrew)", "engraved": "HP 1",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["forest", "grassland", "urban"],
#     "features": ["acorn", "arrow through the tail", "bird feeder", "broken sword", "bushy tail", "chewed wizard hat", "ear tufts", "snapped arrow", "split horn", "squirrel", "stuffed cheeks", "young squirrel"],
#     "gear": ["acorn"],
#     "immunity": ["piercing", "psychic", "slashing", "thunder"],
#     "pose": ["sitting on a wrecked bird feeder, hugging an acorn and stuffing its cheek"],
#     "race": ["squirrel"],
#     "resistance": ["acid", "cold", "fire", "force", "lightning", "necrotic", "poison", "radiant"],
#     "role": ["garden pest"],
#     "weapons": ["bite"]}}
#  ]}
# ///

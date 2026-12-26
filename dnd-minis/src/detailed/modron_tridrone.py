"""Modron Tridrone (#1067), Medium, 25 mm base: the squad leader of the clockwork servants of Mechanus, a three-sided
pyramid standing on its point, with a face on every side, three arms and three legs. It can do three things at once,
and it is doing them: holding the squad's standard, timing the march with an hourglass and aiming a javelin.

- Body: an inverted, blunted three-sided pyramid in a riveted frame: corner posts, a rim band and a sunk panel on each
  side. The rank plate on the front of the rim has three strokes. On the lid a toothed wheel and a knob.
- Faces: an eye in a riveted bezel over a grilled slot mouth on every side. The lids differ: the front one is alert, the
  left one half closed, the right one wide open.
- Limbs: one arm and one leg at each corner, built like those of the Monodrone (ball joints, banded tubes, three toes,
  three fingers).
- Props: a standard with a spoked cogwheel and three pennant strips, an hourglass in a three-post cage, a javelin.
- Ground: a sun gear driving three planet gears, one under each foot, on riveted floor plates; a dropped spanner and nut.

There is no SRD stat block. The sculpt is an original design: no published artwork or miniature was used as a
reference; the inverted pyramid with three faces, arms and legs is the creature's general description.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, OpList, Sphere, rot_matrix, smax
from detailed.assassin import Sheet
from detailed.canine import _n
from detailed.folk import Torus
from detailed.modron_monodrone import GEAR_TOP, bolts, disc, floor_gear, foot, hand, tube_limb
from detailed.undead import Tube

META = {"name": "Modron Tridrone", "diam": 25.0, "size": "M", "height": 21.0, "color": (168, 138, 88)}
TAGS = {"category": "monster", "race": "modron", "creature_type": "construct", "role": "clockwork squad leader",
        "weapons": ["javelin"], "gear": ["cogwheel standard", "hourglass"], "armor": "plate",
        "features": ["inverted pyramid body", "three faces", "three arms", "three legs", "rivets", "ball joints",
                     "planetary gears", "spanner"],
        "pose": "on three planted feet, standard in one hand, hourglass held out in the second, javelin aimed overhead in the third"}

HB = 9.8                 # body height
A0, A1 = 1.5, 4.25       # distance of the sides from the axis at the bottom and at the top
C0, C1 = 2.3, 6.2        # the same for the blunted corners
FACES = (0, 120, 240)    # azimuth of the sides, degrees from -Y towards +X
CORNERS = (60, 180, 300)
UP = np.array([0, 0, 1.0])


def az(deg):
    t = math.radians(deg)
    return np.array([math.sin(t), -math.cos(t), 0.0])


def body_ops(o, B):
    fp = config.fdm_pick
    sa, sc = (A1 - A0) / HB, (C1 - C0) / HB
    ka, kc = 1 / math.hypot(1, sa), 1 / math.hypot(1, sc)

    def shell(X, Y, Z):
        d = (X - B.c[0], Y - B.c[1], Z - B.c[2])
        x, y, z = (B.R[0, i] * d[0] + B.R[1, i] * d[1] + B.R[2, i] * d[2] for i in range(3))
        fa = np.maximum.reduce([x * az(a)[0] + y * az(a)[1] for a in FACES]) - A0 - sa * z
        co = np.maximum.reduce([x * az(a)[0] + y * az(a)[1] for a in CORNERS]) - C0 - sc * z
        fa, co = fa * ka, co * kc
        # panels are sunk between the corner posts, the rim band and the foot band
        inset = np.minimum(np.minimum(-co - 0.75, HB - 1.75 - z), z - 1.0)
        fa = fa + fp(0.32, 0.38) * np.clip(inset / 0.14, 0, 1)
        q = smax(fa, co, 0.25)
        return smax(q, np.maximum(z - HB, -z), 0.3) * 0.95

    e = C1 + 2.5
    o.add(Func(shell, B.c - e - (0, 0, 1), B.c + (e, e, HB + 2.5)), 0.0)
    rv = fp(0.32, 0.58)
    for a in FACES:
        n = az(a)
        s = np.cross(UP, n)
        for z in (HB - 0.9,):  # rim rivets
            for t in np.linspace(-4.3, 4.3, fp(8, 5)):
                if a == 0 and abs(t) < 2.3:
                    continue
                o.add(B.sphere(n * (A0 + sa * z) + s * t + UP * z, rv), 0.03)
        for z in np.linspace(1.9, HB - 2.6, fp(5, 3)):  # post rivets on either side of the panel
            w = (C0 + sc * z - 0.5 * (A0 + sa * z)) / math.cos(math.radians(30))
            for sg in (-1, 1):
                o.add(B.sphere(n * (A0 + sa * z) + s * sg * (w - 0.42) + UP * z, rv), 0.03)
    # lid: stepped plate, toothed wheel, knob
    n = B.R @ UP
    o.add(disc(B.p((0, 0, HB)), n, 3.7, 0.4, 0.12), 0.05)
    bolts(o, B.p((0, 0, HB + 0.4)), n, 3.1, fp(9, 6), fp(0.32, 0.58))
    o.add(disc(B.p((0, 0, HB + 0.85)), n, 2.05, 0.5, 0.08), 0.03)
    nt = fp(12, 7)
    for i in range(nt):
        t = i * 360 / nt
        o.add(B.box(az(t) * 2.15 + UP * (HB + 0.88), (fp(0.36, 0.62), 0.42, 0.45), 0.05, rot_matrix(0, 0, t)), 0.02)
    o.add(B.cone((0, 0, HB + 1.2), (0, 0, HB + 1.75), 0.95, 0.7), 0.08)
    o.add(B.sphere((0, 0, HB + 2.35), 0.72), 0.08)
    o.add(disc(B.p((0, 0, 0.0)), n, 2.0, 0.5, 0.15), 0.08)  # cap on the point
    o.add(B.sphere((0, 0, -0.5), 1.0), 0.1)
    # rank plate with three strokes
    P = B.p(az(0) * (A0 + sa * (HB - 0.85)) + UP * (HB - 0.85))
    M = B.R @ rot_matrix(math.degrees(math.atan(sa)), 0, 0)
    N = -M[:, 1]
    o.add(Box(P + N * 0.15, (fp(1.6, 1.9), 0.42, 0.78), 0.1, M), 0.04)
    for x in fp((-0.92, 0, 0.92), (-1.25, 0, 1.25)):
        o.sub(Box(P + M[:, 0] * x + N * 0.58, (fp(0.17, 0.24), 0.26, 0.48), 0.02, M), 0.02)


def face_ops(o, B, a, lid_drop, look):
    """Eye, lid and mouth of the side at azimuth a. lid_drop: height of the lid's edge above the eye's middle."""
    fp = config.fdm_pick
    sa = (A1 - A0) / HB
    F = B.R @ rot_matrix(0, 0, a) @ rot_matrix(math.degrees(math.atan(sa)), 0, 0)  # x across, -y out, z up the side
    N, S, U = -F[:, 1], F[:, 0], F[:, 2]
    on = lambda x, z, y=0.0: B.p(az(a) * (A0 + sa * z) + UP * z) + S * x + N * y  # noqa: E731
    E = on(0, 5.95)
    o.add(disc(E + N * 0.1, N, fp(2.62, 2.95), 0.72, 0.18), 0.08)
    if not config.FDM:
        bolts(o, E + N * 0.8, N, 2.23, 10, 0.31, math.pi / 12)
    o.sub(Sphere(E + N * 0.85, fp(1.85, 1.8)), 0.03)
    er, ec = 1.75, E + N * 0.05
    o.add(Sphere(ec, er), 0.0)
    G = _n(N + S * look[0] + U * look[1])  # line of sight
    if not config.FDM:
        o.sub(Torus(ec + G * math.sqrt(er * er - 1.1 ** 2), G, 1.1, 0.12), 0.03)
    o.sub(Cone(ec + G * (er + 0.3), ec + G * (er - 0.3), 0.6, 0.48), 0.05)
    o.add(Sphere(ec + G * (er - 0.38) - S * 0.22 + U * 0.25, fp(0.3, 0.42)), 0.05)
    ln = _n(0.42 * N - U)  # normal of the lid's edge, out and down
    p0 = ec + N * 0.8 + U * lid_drop

    def lid(X, Y, Z):
        q = np.sqrt((X - ec[0]) ** 2 + (Y - ec[1]) ** 2 + (Z - ec[2]) ** 2)
        s = (X - p0[0]) * ln[0] + (Y - p0[1]) * ln[1] + (Z - p0[2]) * ln[2]
        return np.maximum(q - er - fp(0.42, 0.8) - fp(0.15, 0.0) * np.clip((s + 0.45) / 0.1, 0, 1), s)

    o.add(Func(lid, ec - er - 0.7, ec + er + 0.7), 0.05)
    # mouth
    zc, w = 2.35, 1.2
    o.sub(Tube([on(x, zc, 0.05) for x in np.linspace(-w + 0.3, w - 0.3, 7)], [0.42] * 7), 0.04)
    ring = [on(w * math.cos(t), zc + 0.62 * math.sin(t), -0.12) for t in np.linspace(0, 2 * math.pi, 37)]
    o.add(Tube(ring, [fp(0.33, 0.58)] * 37), 0.05)
    for x in fp((-0.5, 0.5), (0.0,)):
        o.add(Cone(on(x, zc - 0.6, -0.25), on(x, zc + 0.6, -0.25), fp(0.32, 0.6)), 0.03)


def standard(o, p, ax, L):
    """Pole with a spoked cogwheel, facing the viewer, and three strips of cloth below it."""
    fp = config.fdm_pick
    top = p + ax * L
    o.add(Cone(p, top, fp(0.5, 0.58)), 0.03)
    n = _n(np.array([0.22, -1.0, 0]) - ax * (np.array([0.22, -1.0, 0]) @ ax))
    s = np.cross(ax, n)
    c, r, nt = top + ax * 2.5, 2.3, fp(12, 7)

    def wheel(X, Y, Z):
        d = (X - c[0], Y - c[1], Z - c[2])
        x, y, z = (d[0] * e[0] + d[1] * e[1] + d[2] * e[2] for e in (s, ax, n))
        q, a = np.hypot(x, y), np.arctan2(x, y)
        ring = np.maximum((q - r - 0.38 * np.clip(1.7 * np.cos(nt * a) + 0.35, -1, 1)) * 0.75, r - fp(0.9, 1.1) - q)
        da = np.abs((a + math.pi / 3) % (2 * math.pi / 3) - math.pi / 3) * q
        spoke = np.maximum(np.where(np.cos(a - np.round(a / (2 * math.pi / 3)) * 2 * math.pi / 3) > 0, da, 9) - fp(0.4, 0.62), q - r)
        return np.maximum(np.minimum(np.minimum(ring, spoke), q - 0.75), np.abs(z) - fp(0.5, 0.68))

    o.add(Func(wheel, c - 3.0, c + 3.0), 0.03)
    o.add(Sphere(c, 0.78), 0.05)
    o.add(Cone(top - ax * 0.6, top + ax * 0.3, 0.78, 0.7), 0.06)
    bar = top - ax * 1.0
    o.add(Cone(bar - s * 2.6, bar + s * 2.6, fp(0.45, 0.6)), 0.05)
    for sg in (-1, 1):
        o.add(Sphere(bar + s * sg * 2.8, 0.62), 0.05)
    for i, (x, ln) in enumerate(((-1.85, 5.4), (0.0, 6.4), (1.85, 5.0))):  # strips hang in front of the pole
        u, v = np.meshgrid(np.linspace(-1, 1, 24), np.linspace(0, 1, 90), indexing="ij")
        w = 0.42
        tip = fp(0.8, 0.35) * np.abs(u) * np.clip((v - 0.8) / 0.2, 0, 1)  # swallow tail
        S = (bar + n * 0.35)[None, None] + s * (x + u * w)[..., None] - ax * (v * ln - 0.7 + tip)[..., None] \
            + n * (0.16 + 0.32 * np.sin(6.5 * v + 1.3 * i) * v)[..., None]
        o.add(Sheet(S, fp(0.78, 1.25)), 0.08)
        o.add(Cone(bar + s * (x - 0.4), bar + s * (x + 0.4), fp(0.58, 0.68)), 0.05)  # loop over the bar


def hourglass(o, c, ax):
    fp = config.fdm_pick
    ax = _n(ax)
    u = _n(np.cross(ax, (0, 1.0, 0)))
    v = np.cross(ax, u)
    for sg in (-1, 1):
        o.add(disc(c + ax * sg * 2.45, ax, 1.75, fp(0.38, 0.58), 0.1), 0.04)
        o.add(disc(c + ax * sg * 2.9, ax, 1.1, 0.25, 0.08), 0.04)
        o.add(Ellipsoid(c + ax * sg * 1.3, (1.12, 1.12, 1.15), np.stack([u, v, ax], 1)), 0.12)
    o.add(Cone(c - ax * 0.6, c + ax * 0.6, 0.55), 0.25)
    for i in range(3):
        t = 2 * math.pi * i / 3 + 0.5
        q = (u * math.cos(t) + v * math.sin(t)) * 1.42
        o.add(Cone(c + q - ax * 2.4, c + q + ax * 2.4, fp(0.34, 0.58)), 0.03)
        o.add(Sphere(c + q, fp(0.42, 0.64)), 0.04)


def javelin(o, tail, top, g):
    fp = config.fdm_pick
    jx = _n(top - tail)
    o.add(Cone(tail, top, fp(0.46, 0.56)), 0.03)
    o.add(Cone(top - jx * 1.0, top + jx * 0.2, 0.72, 0.66), 0.05)
    o.add(disc(top - jx * 1.2, jx, 0.88, 0.24, 0.08), 0.03)
    o.add(Sphere(tail, 0.66), 0.05)
    o.add(Cone(g - jx * 1.9, g + jx * 1.9, 0.6), 0.05)
    s = _n(np.cross(jx, UP))
    n = np.cross(jx, s)

    def head(X, Y, Z):
        d = (X - top[0], Y - top[1], Z - top[2])
        a, b, c = (d[0] * e[0] + d[1] * e[1] + d[2] * e[2] for e in (jx, s, n))
        w = np.interp(a, [0, 0.9, 4.3], [0.5, 1.15, fp(0.4, 0.65)])
        v = np.interp(a, [0, 0.9, 4.3], [0.5, fp(0.85, 1.1), fp(0.4, 0.65)])
        d1 = np.abs(b) / w + np.abs(c) / v
        d2 = np.abs(c) / w + np.abs(b) / v
        return np.maximum(np.maximum((np.minimum(d1, d2) - 1) * 0.42, -a), a - 4.0)

    lo, hi = np.minimum(top, top + jx * 4.3) - 1.2, np.maximum(top, top + jx * 4.3) + 1.2
    o.add(Func(head, lo, hi), 0.06)


def spanner(o, p, yaw):
    """Open-ended spanner lying on the floor plate, and a hexagon nut beside it."""
    fp = config.fdm_pick
    T = Local(p, rot_matrix(0, 0, yaw))
    o.add(T.box((0, 0, 0.35), (1.6, fp(0.45, 0.58), 0.42), 0.12), 0.04)
    for sg, r in ((-1, fp(1.1, 1.0)), (1, fp(1.2, 1.55))):
        o.add(disc(T.p((sg * 1.8, 0, 0.38)), UP, r, 0.45, 0.08), 0.06)
    o.sub(T.box((2.6, 0.0, 0.6), (0.8, fp(0.4, 0.3), 0.9), 0.05), 0.02)
    if not config.FDM:  # hanging hole
        o.sub(Cone(T.p((-1.85, 0, 0.55)), T.p((-1.85, 0, 1.5)), 0.36), 0.02)


def nut(o, c, r):
    fp = config.fdm_pick

    def fn(X, Y, Z):
        x, y = X - c[0], Y - c[1]
        q = np.maximum.reduce([np.abs(x * math.cos(t) + y * math.sin(t)) for t in (0.2, 0.2 + math.pi / 3, 0.2 + 2 * math.pi / 3)]) - r
        return np.maximum(np.maximum(q, fp(0.36, 0.3) - np.hypot(x, y)), np.abs(Z - c[2]) - 0.5)
    o.add(Func(fn, np.asarray(c) - 1.2 * r - 0.2, np.asarray(c) + 1.2 * r + 0.2), 0.03)


def floor_plates(H, R):
    """Three floor plates with seams between the planet gears."""
    def fn(X, Y, Z):
        q, a = np.hypot(X, Y), np.arctan2(X, -Y)
        s = np.abs((a / (2 * math.pi) * 3 + 0.5) % 1 - 0.5) / 3 * 2 * math.pi * q
        top = H + 0.4 - 0.3 * np.clip((config.fdm_pick(0.2, 0.3) - s) / 0.1, 0, 1)
        return np.maximum((Z - top) * 0.8, np.maximum(q - R, H - 0.6 - Z))
    return Func(fn, (-R, -R, H - 0.6), (R, R, H + 0.4))


def build(seed=1067):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp = config.fdm_pick
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    W = R_top + 0.7
    f = Field((-W, -W, H - 0.7), (W, W, H + 32.5), config.vox(0.0965))
    o = OpList()
    yaw = -10.0
    B = Local(V(0, 0.2, 8.9), rot_matrix(-8, 0, 0) @ rot_matrix(0, 3, yaw))
    body_ops(o, B)
    for a, drop, look in ((0, 0.62, (0.12, -0.1)), (120, 0.1, (-0.2, -0.1)), (240, 1.0, (0.2, 0.05))):
        face_ops(o, B, a, drop, look)

    # ---- legs
    feet = []
    gy = 0.0  # azimuth offset of the gear train
    for a, kr, kz in ((60, 7.0, 8.5), (180, 6.9, 8.2), (300, 6.7, 8.9)):
        c = az(a + gy) * 7.1
        feet.append(c)
        hip = B.p(az(a) * 2.7 + UP * 1.0)
        kn = az(a + 0.5 * yaw) * kr + V(0, 0, kz)
        an = V(c[0], c[1], GEAR_TOP + 1.75)
        o.add(Sphere(hip, 1.3), 0.12)
        o.add(disc(hip - B.R @ az(a) * 0.45, B.R @ az(a), 1.55, 0.3, 0.1), 0.05)
        tube_limb(o, hip, kn, 0.9)
        tube_limb(o, kn, an, 0.8, 1.2)
        o.add(Sphere(kn, 1.15), 0.06)
        o.add(disc(kn, np.cross(kn - hip, an - kn), 0.7, 1.28, 0.12), 0.04)
        foot(o, an, a + gy, 0, 1.75)

    # ---- arms: standard, hourglass, javelin
    sx = _n(np.array([0.05, 0.0, 1.0]))
    sp = V(-10.0, -2.4, 0)
    g1 = sp + sx * 14.6
    hc = V(9.0, -5.0, 21.4)
    ha = _n(np.array([0.10, 0.08, 1.0]))
    g3 = V(0.6, 5.6, 25.4)
    jd = _n(np.array([0.42, -1.0, 0.10]))
    arms = ((300, V(-9.0, 2.0, 13.0), g1 + (0.35, 1.5, -0.3)), (60, V(10.2, -1.6, 13.6), hc - ha * 5.0 + (0.1, 0.4, 0)),
            (180, V(-1.6, 10.3, 20.3), g3 + (-0.6, 1.0, -1.35)))
    for a, el, wr in arms:
        z = HB - 1.9
        cr = C0 + (C1 - C0) * z / HB
        sh = B.p(az(a) * (cr + 0.7) + UP * z)
        o.add(disc(B.p(az(a) * (cr + 0.1) + UP * z), B.R @ az(a), 1.4, 0.42, 0.12), 0.06)
        o.add(Sphere(sh, 1.15), 0.08)
        tube_limb(o, sh, el, 0.74)
        tube_limb(o, el, wr, 0.68, 1.12)
        o.add(Sphere(el, 1.0), 0.05)
        o.add(disc(el, np.cross(el - sh, wr - el), 0.6, 1.12, 0.1), 0.04)
        if a == 300:
            hand(o, wr, g1 - wr, np.array([1.0, 0, 0]), (g1, sx))
        elif a == 180:
            hand(o, wr, g3 - wr, np.array([1.0, 0, 0]), (g3, jd))
        else:  # flat hand under the hourglass, fingers up round its foot
            P = hc - ha * 3.7
            o.add(Sphere(wr, 0.74), 0.05)
            o.add(Cone(wr, P, 0.7, 0.8), 0.1)
            o.add(disc(P, ha, 1.15, 0.45, 0.2), 0.12)
            for t in (-100, 20, 140):
                q = _n(az(t) - ha * (az(t) @ ha))
                o.add(Tube([P + q * 0.8, P + q * 2.0 + ha * 0.2, P + q * 2.15 + ha * 1.7], [fp(0.42, 0.62)] * 3), 0.05)
                o.add(Sphere(P + q * 2.05 + ha * 0.25, fp(0.5, 0.58)), 0.03)
    standard(o, sp, sx, 24.6)
    hourglass(o, hc, ha)
    javelin(o, g3 - jd * 5.6, g3 + jd * 9.6, g3)

    # ---- ground: planetary gears
    o.add(floor_plates(H, R_top - 0.5), 0.0)
    n1 = n2 = fp(12, 8)
    r1 = 3.49
    ph1 = 0.1
    rc = R_top + 1.0
    o.add(floor_gear(np.zeros(2), r1, n1, ph1, H - 0.6, H + GEAR_TOP, 3, rc))
    o.add(Ellipsoid((0, 0, H + GEAR_TOP), (1.1, 1.1, 0.5)), 0.05)
    for c in feet:
        th = math.atan2(c[1], c[0])
        ph2 = th + math.pi - (n1 * (ph1 - th) + math.pi) / n2
        o.add(floor_gear(c[:2], r1, n2, ph2, H - 0.6, H + GEAR_TOP, 5, rc))
    o.add(Cone(sp, sp + UP * 1.0, 1.05, 0.85), 0.1)  # socket of the standard
    spanner(o, V(0.1, -9.6, 0.35), 4)
    nut(o, V(8.6, 4.4, 0.75), fp(1.05, 1.4))
    for t in (24, -42, 78, 142, 218, 262):
        q = az(t) * 10.7
        if min(np.hypot(*(q - c)[:2]) for c in feet) > 4.6:
            o.add(Sphere(V(q[0], q[1], 0.35), fp(0.4, 0.55)), 0.03)
    f.apply_ops(o.ops)

    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    rq = np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2) - 0.8 * np.clip((Zg - H - 1.0) / 3.0, 0, 1)
    f.d = np.maximum(f.d, np.broadcast_to(rq, f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    print("voids filled", f.fill_voids())
    parts = sorted((bevel_base(D) + f.to_manifold()).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only sub-millimetre crumbs may be dropped
        if q.volume() > 0.05:
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3 at {q.bounding_box()}")
    return parts[0]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/modron_tridrone.py",
#  "items": [
#   {"id": "detail:modron_tridrone", "name": "Modron Tridrone", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/modron_tridrone.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "environment": ["astral-plane", "laboratory"],
#     "features": ["ball joints", "inverted pyramid body", "planetary gears", "rivets", "spanner", "three arms", "three faces", "three legs"],
#     "gear": ["cogwheel standard", "hourglass"],
#     "pose": ["on three planted feet, standard in one hand, hourglass held out in the second, javelin aimed overhead in the third"],
#     "race": ["modron"],
#     "role": ["clockwork squad leader"],
#     "weapons": ["javelin"]}}
#  ]}
# ///

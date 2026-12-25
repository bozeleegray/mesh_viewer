"""Modron Monodrone (#1067), Medium, 25 mm base: the lowest rank of the clockwork servants of Mechanus, a ball with one
eye, two arms, two legs and a pair of small metal wings. It can hold one order at a time, and the order was to march.
A snail is crossing the gear in front of it, so it has stopped with one foot in the air to look.

- Body: a spherical shell of riveted plates with an equator band, tipped forward and a little sideways so that the
  eye looks at the snail. One tally stroke on the brow plate for its rank.
- Eye: a big glassy ball in a riveted bezel with iris rings, a sunk pupil and a heavy upper lid. Under it a small
  slot mouth with a grille.
- Limbs: ball joints, banded tubes, flared greaves and three-toed feet; three-fingered hands. The right hand has a
  javelin planted on the floor, the left is up, palm out: halt.
- Wings: five overlapping metal vanes each, on a toothed pivot at the back, either side of a round gear-case cover.
- Ground: the floor of Mechanus, one large spoked gear meshing with three others that run on under the rim.

There is no SRD stat block. The sculpt is an original design: no published artwork or miniature was used as a
reference; one eye, spherical body, limbs and wings are the creature's general description.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, OpList, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.undead import Tube
from detailed.young_dragon import catmull

META = {"name": "Modron Monodrone", "diam": 25.0, "size": "M", "height": 24.0, "color": (176, 146, 92)}
TAGS = {"category": "monster", "race": "modron", "creature_type": "construct", "role": "lowest-ranking clockwork soldier",
        "weapons": ["javelin"], "gear": [], "armor": "plate",
        "features": ["spherical body", "single eye", "metal vane wings", "rivets", "ball joints", "meshing gears", "snail"],
        "pose": "halted in mid-step with one foot raised over a snail, left palm up, javelin planted"}

GEAR_TOP = 1.25  # top of the floor gears above the base


def disc(c, n, r, t, edge=0.0):
    """Flat round plate through c, normal n, radius r, half-thickness t, rounded by edge."""
    c, n = np.asarray(c, float), _n(np.asarray(n, float))

    def fn(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        a = dx * n[0] + dy * n[1] + dz * n[2]
        q = np.sqrt(np.maximum(dx * dx + dy * dy + dz * dz - a * a, 0)) - (r - edge)
        w = np.abs(a) - (t - edge)
        return np.minimum(np.maximum(q, w), 0) + np.sqrt(np.maximum(q, 0) ** 2 + np.maximum(w, 0) ** 2) - edge

    m = r + t
    return Func(fn, c - m, c + m)


def vane(p, d, n, L, w, t):
    """Metal wing vane from p along d: a flat blade, widest past the middle, with a midrib and a bevelled edge."""
    d = _n(d)
    n = _n(n - (n @ d) * d)
    s = np.cross(n, d)

    def fn(X, Y, Z):
        dx, dy, dz = X - p[0], Y - p[1], Z - p[2]
        a, b, c = (dx * e[0] + dy * e[1] + dz * e[2] for e in (d, s, n))
        u = np.clip(a / L, 0, 1)
        half = w * np.interp(u, [0, 0.55, 0.8, 0.93, 1.0], [0.6, 1.0, 0.95, 0.65, 0.35])
        edge = np.maximum(np.abs(b) - half, np.maximum(-a, a - L)) * 0.95
        th = t + 0.16 * np.clip(1 - np.abs(b) / 0.3, 0, 1) - 0.10 * np.clip(1 - (half - np.abs(b)) / 0.25, 0, 1)
        return np.maximum(edge, (np.abs(c) - th) * 0.9)

    e = np.abs(d) * L / 2 + np.abs(s) * w + np.abs(n) * (t + 0.2)
    m = p + d * L / 2
    return Func(fn, m - e, m + e)


def floor_gear(c, r, n, phase, z0, z1, spokes, R_clip):
    """Horizontal gear with trapezoid teeth and a sunk web between rim, spokes and hub."""
    lo = np.array([c[0] - r - 0.9, c[1] - r - 0.9, z0])
    hi = np.array([c[0] + r + 0.9, c[1] + r + 0.9, z1])

    def fn(X, Y, Z):
        dx, dy = X - c[0], Y - c[1]
        q, a = np.sqrt(dx * dx + dy * dy), np.arctan2(dy, dx)
        tooth = np.clip(1.7 * np.cos(n * (a - phase)) + config.fdm_pick(-0.12, 0.1), -1, 1)
        ac = np.hypot(c[0] + r * np.cos(phase + np.round((a - phase) * n / (2 * math.pi)) * 2 * math.pi / n),
                      c[1] + r * np.sin(phase + np.round((a - phase) * n / (2 * math.pi)) * 2 * math.pi / n))
        tooth = np.where(ac > R_clip - 0.35, -1.0, tooth)  # no slivers of teeth cut off by the base edge
        out = (q - r - 0.62 * tooth) * 0.75
        da = np.abs((a - phase + math.pi / spokes) % (2 * math.pi / spokes) - math.pi / spokes) * q  # arc to the next spoke
        web = np.minimum(np.minimum(r - 1.55 - q, q - 0.27 * r), da - config.fdm_pick(0.5, 0.65))  # > 0 inside a window
        top = z1 - config.fdm_pick(0.55, 0.5) * np.clip(web / 0.22, 0, 1)
        return np.maximum(np.maximum(out, (Z - top) * 0.8), np.maximum(z0 - Z, np.sqrt(X * X + Y * Y) - R_clip))

    return Func(fn, lo, hi)


def bolts(o, c, ax, R, n, r, a0=0.0, k=0.03):
    ax = _n(np.asarray(ax, float))
    u = _n(np.cross(ax, (0, 0, 1.0)) if abs(ax[2]) < 0.9 else np.cross(ax, (1.0, 0, 0)))
    v = np.cross(ax, u)
    for t in a0 + np.arange(n) * 2 * math.pi / n:
        o.add(Sphere(c + (u * math.cos(t) + v * math.sin(t)) * R, r), k)


def tube_limb(o, a, b, r, flare=1.0):
    """Limb tube from a to b with a collar at each end and a band in the middle; flare widens the lower end."""
    d = _n(b - a)
    L = np.linalg.norm(b - a)
    o.add(Cone(a, b, r, r * flare), 0.08)
    for t, w in ((0.27, config.fdm_pick(0.18, 0.42)), (0.76, config.fdm_pick(0.26, 0.45))):
        o.add(disc(a + d * L * t, d, r * (1 + (flare - 1) * t) + 0.2, w, 0.08), 0.04)


def body_ops(o, B, r):
    fp = config.fdm_pick
    g = fp(0.17, 0.2)  # seam depth
    c, R = B.c, B.R

    def shell(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        x, y, z = (R[0, i] * dx + R[1, i] * dy + R[2, i] * dz for i in range(3))
        q = np.sqrt(x * x + y * y + z * z) + 1e-9
        a = np.arctan2(x, -y)
        rho = np.sqrt(x * x + y * y)
        seam = np.full(np.broadcast_shapes(q.shape), 9.0)
        for m, up in ((6, 1), (4, -1)):  # meridian seams: six plates above, four below
            s = np.abs((a / (2 * math.pi) * m) % 1 - 0.5) / m * 2 * math.pi * rho
            seam = np.minimum(seam, np.where((z * up > 0) & (rho > 2.3), s, 9.0))
        seam = np.minimum(seam, np.abs(rho - 2.3) + 9.0 * (z < 0))  # crown cap
        w = fp(0.15, 0.24)
        cut = g * np.clip((w + 0.12 - seam) / 0.12, 0, 1)
        band = 0.32 * np.clip((0.95 - np.abs(z + 0.9)) / 0.12, 0, 1)  # equator band, a little low
        return q - r + cut * (band == 0) - band

    o.add(Func(shell, c - r - 0.5, c + r + 0.5), 0.0)
    rv = fp(0.27, 0.45)
    for i in range(20):  # band rivets
        a = (i + 0.5) * 2 * math.pi / 20
        rr = math.sqrt((r + 0.32) ** 2 - 0.9 ** 2)
        o.add(B.sphere((rr * math.sin(a), -rr * math.cos(a), -0.9), rv), 0.03)
    for m, zs in ((6, (0.42, 0.78)), (4, (-0.62,))):  # rivets beside the seams
        for i in range(m):
            for s in (-1, 1):
                for z in zs:
                    rho = r * math.sqrt(1 - z * z)
                    a = (i + 0.5) * 2 * math.pi / m + s * 0.62 / rho
                    o.add(B.sphere((rho * math.sin(a), -rho * math.cos(a), z * r), rv), 0.03)
    o.add(B.ell((0, 0, r), (0.95, 0.95, 0.5)), 0.1)  # crown boss
    o.add(B.sphere((0, 0, r + 0.5), 0.42), 0.12)


def face_ops(o, B, r):
    fp = config.fdm_pick
    e0 = np.array([0, -r + 0.75, 1.0])
    n = _n(np.array([0, -1.0, 0.1]))
    E = B.p(e0)
    N = B.R @ n
    # bezel, eyeball, iris (the bezel is wider on FDM, so its rim prints)
    o.add(disc(E + N * 0.1, N, fp(3.05, 3.4), 0.75, 0.2), 0.1)
    bolts(o, E + N * 0.82, N, fp(2.72, 2.92), fp(12, 8), fp(0.24, 0.42), math.pi / 12)
    o.sub(Sphere(E + N * 0.75, 2.38), 0.03)
    er = 2.25
    ec = E - N * 0.15
    o.add(Sphere(ec, er), 0.0)
    iris = ec + N * 0.05
    for t, w in ((1.42, fp(0.13, 0.17)), (0.0, 0.0)):
        if t:
            o.sub(Torus(iris + N * math.sqrt(er * er - t * t), N, t, w), 0.03)
    o.sub(Cone(ec + N * (er + 0.3), ec + N * (er - 0.35), 0.78, 0.62), 0.05)
    o.add(Sphere(ec + N * (er - 0.42) + B.R @ np.array([-0.3, 0, 0.32]), fp(0.36, 0.5)), 0.05)  # glint
    # upper lid: a hood over the top of the ball, thick at its lip
    lid_n = B.R @ _n(np.array([0.10, -0.42, -1.0]))
    lo = ec + N * 0.9 + B.R @ np.array([0, 0, 0.72])

    def lid(X, Y, Z):
        q = np.sqrt((X - ec[0]) ** 2 + (Y - ec[1]) ** 2 + (Z - ec[2]) ** 2)
        s = (X - lo[0]) * lid_n[0] + (Y - lo[1]) * lid_n[1] + (Z - lo[2]) * lid_n[2]
        lip = 0.16 * np.clip((s + 0.5) / 0.1, 0, 1)
        return np.maximum(q - er - config.fdm_pick(0.42, 0.6) - lip, s)

    o.add(Func(lid, ec - er - 0.7, ec + er + 0.7), 0.05)

    # mouth: rolled lip round a slot, with grille bars
    def face(x, z, lift=0.0):
        y = -math.sqrt(max((r + lift) ** 2 - x * x - z * z, 0.0))
        return B.p((x, y, z))

    zc = -3.05
    ring = [face(1.6 * math.cos(t), zc + 0.62 * math.sin(t) + 0.22 * math.cos(t) ** 2, 0.02) for t in np.linspace(0, 2 * math.pi, 41)]
    slot = [face(x, zc + 0.22 * (x / 1.6) ** 2, 0.15) for x in np.linspace(-1.3, 1.3, 11)]
    o.sub(Tube(slot, [0.55] * 11), 0.05)
    o.add(Tube(ring, [fp(0.32, 0.46)] * 41), 0.06)
    for x in ((-0.85, 0.0, 0.85) if not config.FDM else (0.0,)):
        o.add(Cone(face(x, zc - 0.65, -0.12), face(x, zc + 0.75, -0.12), fp(0.3, 0.5)), 0.03)


def back_ops(o, B, r):
    fp = config.fdm_pick
    n = _n(np.array([0, 1.0, 0.12]))
    N, C = B.R @ n, B.p(n * r * 0.93)
    o.add(disc(C, N, 1.95, 0.62, 0.15), 0.1)  # gear-case cover between the wings
    bolts(o, C + N * 0.62, N, 1.55, 8, fp(0.23, 0.36))
    o.add(disc(C + N * 0.55, N, 0.85, 0.42, 0.1), 0.05)
    o.sub(Box(C + N * 1.05, (0.68, 0.25, fp(0.17, 0.22)), 0.02, B.R), 0.02)  # screw slot
    for s in (-1, 1):
        a = _n(np.array([s * 0.62, 0.72, 0.42]))
        P = B.p(a * (r + 0.55))
        M = _n(B.R @ a)
        o.add(Cone(B.p(a * (r - 0.6)), P, 1.05, 0.95), 0.25)  # bracket
        nw = _n(np.array([s * 0.22, 1.0, -0.42]))  # wings nearly in the plane facing the viewer, leaning a little back
        nw = B.R @ nw
        out = B.R @ _n(np.array([s, -0.22 * 1.0, 0.0]))
        up = _n(np.cross(nw, out)) * 1.0
        up = up if up[2] > 0 else -up
        W = P + M * 0.35
        for j, (deg, L) in enumerate(((82, 9.0), (61, 8.8), (40, 7.9), (19, 6.6), (-3, 5.2))):
            t = math.radians(deg)
            d = out * math.cos(t) + up * math.sin(t)
            o.add(vane(W + nw * (0.42 - 0.21 * j), d, nw + 0.10 * up, L, 1.18, fp(0.42, 0.56)), 0.04)
        o.add(disc(W + nw * 0.35, nw, 1.35, 0.85, 0.12), 0.05)
        nt = fp(10, 7)
        for i in range(nt):
            t = i * 2 * math.pi / nt
            q = out * math.cos(t) + up * math.sin(t)
            o.add(Box(W + nw * 0.75 + q * 1.45, (fp(0.33, 0.55), 0.3, fp(0.42, 0.55)), 0.05, np.stack([np.cross(nw, q), q, nw], 1)), 0.03)
        o.add(Sphere(W + nw * 1.25, 0.55), 0.05)


def foot(o, an, fwd, pitch, sole):
    """Three-toed plate foot under the ankle an, heading fwd (degrees from -Y), pitched toes-up."""
    F = Local(an, rot_matrix(0, 0, fwd) @ rot_matrix(pitch, 0, 0))
    o.add(F.cone((0, 0, 0), (0, 0, -sole + 0.65), 0.95, 1.1), 0.1)
    for a, L in ((-27, 2.35), (0, 2.75), (27, 2.35), (180, 1.5)):
        t = math.radians(a)
        d = np.array([math.sin(t), -math.cos(t), 0])
        R = rot_matrix(0, 0, a)
        o.add(F.box(d * L * 0.5 + (0, 0, -sole + 0.42), (0.56, L * 0.5, 0.42), 0.14, R), 0.05)
        o.add(F.cone(d * (L - 0.1) + (0, 0, -sole + 0.55), d * (L - 0.1) + (0, 0, -sole + 0.58), 0.55), 0.08)  # toe cap
    o.add(F.sphere((0, 0, 0), 1.02), 0.05)


def hand(o, wr, d, palm, grip=None):
    """Three-fingered hand at the wrist, reaching along d, palm facing palm. grip: point and axis of a haft."""
    fp = config.fdm_pick
    d = _n(d)
    palm = _n(palm - (palm @ d) * d)
    s = np.cross(d, palm)
    R = np.stack([s, d, palm], 1)
    o.add(Sphere(wr, 0.72), 0.05)
    if grip is None:
        P = wr + d * 1.2
        o.add(Box(P, (0.95, 0.85, 0.42), 0.2, R), 0.15)
        for x, a, L in ((-0.72, -0.24, 2.0), (0.0, 0.0, 2.3), (0.72, 0.24, 2.0)):
            q = P + s * x + d * 0.6
            e = _n(d + s * a)
            m = q + e * L * 0.55
            o.add(Tube([q, m, m + _n(e + palm * 0.25) * L * 0.45], [fp(0.4, 0.5)] * 3), 0.05)
            o.add(Sphere(m, fp(0.48, 0.57)), 0.03)
        q = P + s * 0.8 - d * 0.35
        o.add(Tube([q, q + s * 0.95 + d * 0.3, q + s * 1.35 + d * 1.1], [fp(0.42, 0.52)] * 3), 0.05)
        return
    g, ax = grip
    o.add(Box((wr + g) / 2 + (g - wr) * 0.12, (0.6, 0.6, 0.95), 0.25, np.stack([np.cross(ax, d), d, ax], 1)), 0.1)
    u = _n(d - (d @ ax) * ax)
    v = np.cross(ax, u)
    for z in (-0.95, 0.0, 0.95):  # rings of finger round the haft
        P = [g + ax * z + 0.68 * (u * math.cos(t) + v * math.sin(t)) for t in np.linspace(-2.6, 2.2, 13)]
        o.add(Tube(P, [fp(0.38, 0.46)] * 13), 0.04)


def snail(o, p, yaw):
    """A snail on the gear: foot, raised head with two eye stalks and a coiled shell."""
    fp = config.fdm_pick
    S = Local(p, rot_matrix(0, 0, yaw), fp(1.0, 1.15))
    Q = catmull([S.p(q) for q in ((0, 1.9, 0.2), (0, 0.9, 0.38), (0, -0.7, 0.45), (0, -1.6, 0.65), (0, -2.0, 1.15))], 5)
    o.add(Tube(Q, list(np.interp(np.linspace(0, 1, len(Q)), [0, 0.3, 0.6, 1], [0.3, 0.55, 0.6, 0.52]))), 0.05)
    for s in (-1, 1):
        o.add(S.cone((s * 0.22, -2.05, 1.35), (s * 0.55, -2.5, 2.0), fp(0.3, 0.46), fp(0.31, 0.5)), 0.05)
    c = np.array([0.0, 0.35, 1.5])
    o.add(S.ell(c, (0.72, 1.15, 1.15)), 0.08)
    t = np.linspace(0, 4.0 * math.pi, 60)  # raised coil on both faces
    for s in (-1, 1):
        rr = 0.12 + 0.95 * t / t[-1]
        o.add(Tube([S.p(c + (s * (0.86 - 0.42 * (q / 1.07) ** 2), q * math.sin(a), -q * math.cos(a))) for a, q in zip(t, rr)],
                   list(np.interp(t, [0, t[-1]], [fp(0.17, 0.25), fp(0.32, 0.46)]))), 0.04)


def build(seed=1067):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp = config.fdm_pick
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 30.0), config.vox(0.088))
    r = 5.45
    B = Local(V(-0.6, 0.6, 15.0), rot_matrix(11, 0, 0) @ rot_matrix(0, 7, 9))
    o = OpList()
    body_ops(o, B, r)
    face_ops(o, B, r)
    # brow plate with the one stroke of its rank
    a = _n(np.array([0, -0.53, 0.85]))
    N, P = B.R @ a, B.p(a * r)
    T = B.R @ np.array([1.0, 0, 0])
    M = np.stack([T, np.cross(N, T), N], 1)
    o.add(Box(P, (0.85, 0.8, 0.42), 0.12, M), 0.05)
    o.sub(Box(P + N * 0.45, (fp(0.2, 0.26), 0.52, 0.24), 0.02, M), 0.02)
    back_ops(o, B, r)

    # ---- legs: right one planted, left one stopped in the air over the snail
    for s, kn, an, yaw, pitch in ((-1, V(-3.1, -0.9, 6.6), V(-2.2, 1.1, GEAR_TOP + 1.75), -8, 0),
                                  (1, V(3.3, -5.3, 10.2), V(3.4, -5.5, 6.6), 10, 14)):
        hip = B.p((s * 2.35, -0.1, -4.75))
        o.add(Sphere(hip, 1.45), 0.15)
        o.add(disc(hip + (B.p((0, 0, 0)) - hip) * 0.13, B.p((0, 0, 0)) - hip, 1.75, 0.35, 0.1), 0.06)  # socket ring
        tube_limb(o, hip, kn, 0.95)
        tube_limb(o, kn, an, 0.82, 1.2)
        o.add(Sphere(kn, 1.2), 0.06)
        ax = _n(np.cross(kn - hip, an - kn))
        o.add(disc(kn, ax, 0.72, 1.32, 0.12), 0.04)  # knee pin
        foot(o, an, yaw, pitch, 1.75)

    # ---- arms
    jv = V(-8.4, -4.0, 0)  # javelin foot
    jx = _n(np.array([-0.02, 0.05, 1.0]))
    g = jv + jx * 14.2
    for s, el, wr in ((-1, V(-9.0, 1.7, 11.6), g + (0.15, 1.35, -0.1)), (1, V(8.4, 0.9, 13.6), V(8.7, -1.9, 17.3))):
        sh = B.p((s * (r + 0.55), 0, 0.2))
        o.add(disc(B.p((s * (r + 0.05), 0, 0.2)), sh - B.c, 1.55, 0.45, 0.12), 0.06)
        o.add(Sphere(sh, 1.2), 0.08)
        tube_limb(o, sh, el, 0.74)
        tube_limb(o, el, wr, 0.68, 1.12)
        o.add(Sphere(el, 1.0), 0.05)
        o.add(disc(el, np.cross(el - sh, wr - el), 0.6, 1.12, 0.1), 0.04)
        if s < 0:
            hand(o, wr, g - wr, np.array([1.0, 0, 0]), (g, jx))
        else:
            hand(o, wr, np.array([0.12, -0.25, 1.0]), np.array([0, -1.0, -0.2]))
    # javelin
    top = jv + jx * 24.6
    o.add(Cone(jv, top, config.r_haft(0.46)), 0.03)
    o.add(Cone(top - jx * 1.0, top + jx * 0.2, 0.72, 0.66), 0.05)
    o.add(disc(top - jx * 1.2, jx, 0.88, 0.24, 0.08), 0.03)
    o.add(Cone(g - jx * 1.9, g - jx * 1.6, 0.66), 0.05)
    for sx in (np.array([1.0, 0, 0]), np.array([0, 1.0, 0])):  # four-edged point
        side = _n(sx - (sx @ jx) * jx)

        def head(X, Y, Z, side=side):
            dx, dy, dz = X - top[0], Y - top[1], Z - top[2]
            a = dx * jx[0] + dy * jx[1] + dz * jx[2]
            b = np.abs(dx * side[0] + dy * side[1] + dz * side[2])
            n = np.cross(jx, side)
            c = np.abs(dx * n[0] + dy * n[1] + dz * n[2])
            w = np.interp(a, [0, 0.9, 4.6], [0.5, 1.15, fp(0.24, 0.5)])
            v = np.interp(a, [0, 0.9, 4.6], [0.5, fp(0.75, 1.0), fp(0.24, 0.5)])
            return np.maximum(np.maximum((b / w + c / v - 1) * 0.42, -a), a - 4.3)

        o.add(Func(head, top - 1.3, top + (1.3, 1.3, 4.4)), 0.06)

    # ---- floor of gears
    c1, r1, n1 = np.array([-1.5, 1.7]), 7.2, fp(24, 16)  # coarser teeth on FDM
    ph1 = 0.05
    rc = R_top - 0.25
    o.add(floor_gear(c1, r1, n1, ph1, H - 0.6, H + GEAR_TOP, 6, rc))
    for deg, n2, dz in ((-54, fp(14, 9), 0.0), (201, fp(12, 8), -0.3), (42, fp(16, 11), -0.15)):
        r2 = r1 * n2 / n1
        th = math.radians(deg)
        c2 = c1 + (r1 + r2 + 0.12) * np.array([math.cos(th), math.sin(th)])
        ph2 = th + math.pi - (n1 * (ph1 - th) + math.pi) / n2
        o.add(floor_gear(c2, r2, n2, ph2, H - 0.6, H + GEAR_TOP + dz, 5, rc))
        o.add(Ellipsoid((c2[0], c2[1], H + GEAR_TOP + dz), (0.8, 0.8, 0.45)), 0.05)
        if deg == -54:
            c_snail = c2
    o.add(Ellipsoid((c1[0], c1[1], H + GEAR_TOP), (1.3, 1.3, 0.3)), 0.05)
    snail(o, V(c_snail[0] - 0.7, c_snail[1] + 0.6, GEAR_TOP - 0.05), 62)
    f.apply_ops(o.ops)

    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2), f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    parts = sorted((bevel_base(D) + f.to_manifold()).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only sub-millimetre crumbs may be dropped
        if q.volume() > 0.05:
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3 at {q.bounding_box()}")
    return parts[0]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/modron_monodrone.py",
#  "items": [
#   {"id": "detail:modron_monodrone", "name": "Modron Monodrone", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/modron_monodrone.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "environment": ["astral-plane", "laboratory"],
#     "features": ["ball joints", "meshing gears", "metal vane wings", "rivets", "single eye", "snail", "spherical body"],
#     "pose": ["halted in mid-step with one foot raised over a snail, left palm up, javelin planted"],
#     "race": ["modron"],
#     "role": ["lowest-ranking clockwork soldier"],
#     "weapons": ["javelin"]}}
#  ]}
# ///

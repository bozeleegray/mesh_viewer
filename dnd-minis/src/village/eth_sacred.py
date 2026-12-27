"""Ethereal Mist Village (#1496), batch 3: sacred places, on the set kit (village/eth_kit.py).

  eth_spirit_well   Spirit Well (#1505, 2x2): a broad star-traced rim round a shaft that opens on another sky; three spirits
                    climb out of it on a column of mist under an arch of crystal.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from detailkit.sdf import Cone, Ellipsoid, Func, Local, Noise3, rot_matrix
from village.eth_kit import PH, ball, bank, crystal, curl, drift, extrude, hull, lathe, mark, mist_plate, polar, shard, star, star_finial, turn, wisp
from village.ud_kit import rock
from village.vkit import D, U, box, cyl

LIM2 = 25.3                                 # half size of a 2-square plate, less a hair
RO, RI = 13.4, 8.4                          # rim of the well, outside and inside
Z1, Z2 = PH + 2.2, PH + 4.4                 # the two steps
ZR = PH + 11.0                              # top of the rim
SKY = PH + 1.2                              # floor of the shaft


def _ring(r0, r1, z0, z1, seg=96):
    return cyl(0, 0, z0, r1, z1 - z0, config.seg(seg)) - cyl(0, 0, z0 - 1, r0, z1 - z0 + 2, config.seg(seg))


def _sector(r0, r1, a0, a1, z0, z1, g=0.0):
    """Ring block from angle a0 to a1 (degrees from the front, counterclockwise seen from above), its sides moved in by g."""
    n = 6
    p = []
    for r, aa in ((r1, np.linspace(a0, a1, n)), (r0, np.linspace(a1, a0, n))):
        e = math.degrees(g / r)
        for a in np.clip(aa, a0 + e, a1 - e):
            p.append(polar(0, 0, r, a))
    return extrude(CrossSection([p]), z0, z1)


def _steps(rng):
    """Round platform of two steps in separate slabs. Broad flights in front and at the back; the rear right quarter has begun
    to break up and float off."""
    out = [cyl(0, 0, PH - 1.0, 21.2, Z1 - PH + 0.6, config.seg(128)), cyl(0, 0, PH - 1.0, 17.0, Z2 - PH + 0.6, config.seg(128))]
    gone = lambda a: 118 < a % 360 < 158  # noqa: E731
    e = fdm_pick(0.28, 0.4)
    for r0, r1, z, n, off in ((16.0, 21.8, Z1, fdm_pick(18, 12), 0), (12.0, 17.6, Z2, fdm_pick(14, 10), 6)):
        for i in range(n):
            a = 360 * i / n + off
            if gone(a + 180 / n):
                continue
            h = rng.uniform(-0.12, 0.12)
            b = _sector(r0, r1, a, a + 360 / n, z - 1.5, z + h, e)
            out.append(b)
            if r1 > 20:                                         # marks on the risers and stars let into the treads
                x, y = polar(0, 0, 19.7, a + 180 / n)
                if i % 3 == 1:
                    out.append(extrude(star(1.35), z - 0.3, z + h + fdm_pick(0.35, 0.5)).rotate((0, 0, a)).translate((x, y, 0)))
    for s in (-1, 1):                                           # flights up to the rim in front and at the back
        for y0, y1, z in ((21.0, 24.4, PH + 1.1), (16.8, 18.7, Z1 + 1.1)):
            for x0, x1 in ((-5.6, -1.7), (-1.6, 2.2), (2.3, 5.6)):
                q = (x0 + 0.1, x1 - 0.1, *sorted((s * y0, s * y1)))
                out.append(hull([(x, y, h) for h, g in ((z - 1.6, 0.0), (z - 0.3, 0.0), (z, 0.3)) for x in (q[0] + g, q[1] - g) for y in (q[2] + g, q[3] - g)]))
    m = U(out)
    cut = [_sector(18.4, 30, 112, 162, PH + 0.4, 60), _sector(14.9, 30, 122, 150, PH + 1.6, 60)]
    return D(m, cut)


def _rim(rng):
    """Curb: battered ashlar, marks in roundels, and star tracery round the top."""
    e = fdm_pick(0.2, 0.32)
    z0 = Z2 - 0.8
    out = [_ring(RI, RO - 0.55, SKY - 1, ZR - 1.8)]
    zs = (z0, Z2 + 2.3, ZR - 1.7)
    for k, (a, b) in enumerate(zip(zs[:-1], zs[1:])):
        n = 16
        for i in range(n):
            t = 360 * (i + 0.5 * k) / n + rng.uniform(-1.5, 1.5)
            out.append(_sector(RI + 1.0, RO + rng.uniform(-0.12, 0.18), t, t + 360 / n - 0.6, a + (e if k else 0), b - e / 2, e))
    # moulded coping: flares at 45 degrees, flat on top
    out.append(lathe([(RI, ZR - 3.0), (RO - 0.6, ZR - 3.0), (RO + 0.9, ZR - 1.5), (RO + 0.9, ZR - 0.3), (RO + 0.6, ZR), (RI + 0.3, ZR), (RI, ZR - 0.3)], seg=128))
    h = fdm_pick(0.45, 0.6)
    w = fdm_pick(0.6, 1.2)
    for r in (RI + 0.8, RO - 0.2):                              # tracery: two rings, stars between, links from star to star
        out.append(_ring(r - w / 2, r + w / 2, ZR - 0.5, ZR + h, 128))
    n, rm = 12, (RI + RO + 0.6) / 2
    for i in range(n):
        a = 360 * (i + 0.5) / n
        x, y = polar(0, 0, rm, a)
        big = i % 2 == 0
        out.append(extrude(star(*fdm_pick((2.05, 8), (2.35, 4)) if big else (fdm_pick(1.45, 1.8), 4)), ZR - 0.5, ZR + h + 0.1).rotate((0, 0, a)).translate((x, y, 0)))
        if not big or not config.FDM:
            P = [polar(0, 0, rm + 0.75 * math.sin(2 * math.pi * t), a + 360 / n * t) for t in np.linspace(0, 1, 9)]
            for p, q in zip(P[:-1], P[1:]):
                out.append(Manifold.batch_hull([cyl(*p, ZR - 0.5, w / 2, h + 0.4, 12), cyl(*q, ZR - 0.5, w / 2, h + 0.4, 12)]))
    for i in range(8):                                          # roundels with invented marks
        m = mark(i, 1.75, -0.6, 0.45).translate((0, -RO, Z2 + 2.7))
        d = cyl(0, 0, -1.0, 2.75, 1.25, config.seg(40)).rotate((90, 0, 0)).translate((0, -RO, Z2 + 2.7))
        out.append(turn(U([d, m]), 0, 0, 45 * i + 22.5))
    return U(out)


def _sky(rng):
    """Floor of the shaft: another night sky, stars standing in a spiral of cloud."""
    out = [cyl(0, 0, PH - 1, RI + 0.5, SKY - PH + 1, config.seg(96))]
    w = fdm_pick(0.7, 1.1)
    for arm in range(3):
        P = [polar(0, 0, 2.4 + 5.6 * t, 120 * arm + 150 * t) for t in np.linspace(0, 1, 14)]
        for p, q in zip(P[:-1], P[1:]):
            out.append(Manifold.batch_hull([cyl(*p, SKY - 0.5, w, 1.0, 14), cyl(*q, SKY - 0.5, w, 1.0, 14)]))
        for t, r in ((0.2, 1.0), (0.55, 1.3), (0.88, 0.95)):
            x, y = polar(0, 0, 2.6 + 5.0 * t, 120 * arm + 150 * t + 62)
            out.append(extrude(star(r, 4), SKY - 0.5, SKY + 0.8).rotate((0, 0, rng.uniform(0, 90))).translate((x, y, 0)))
    return U(out)


# ------------------------------------------------------------------ spirits
def _spirit(c, yaw, pitch, s, wail, arms, root):
    """Hooded spirit as SDF ops. c: middle of the head; yaw, pitch turn it; wail: how far the mouth is open; arms: list of
    (elbow, hand) points; root: where its shroud leaves the column of mist."""
    L = Local(c, rot_matrix(0, 0, yaw) @ rot_matrix(pitch, 0, 0), s)
    c, root = np.asarray(c, float), np.asarray(root, float)
    neck = L.p((0, 0.7, -2.6))
    sh = L.p((0, 0.9, -4.6))
    ops = [("add", Cone(root, sh, 3.3 * s, 2.5 * s), 1.6), ("add", Ellipsoid(sh, np.array((3.5, 2.0, 1.7)) * s, L.R), 1.0), ("add", Cone(sh, neck, 1.7 * s, 1.3 * s), 0.8),
           ("add", L.ell((0, 0.35, 0.35), (2.35, 2.6, 2.75)), 0.7), ("add", L.ell((0, -0.7, -1.5 - 0.3 * wail), (1.6, 1.6, 1.7 + 0.35 * wail)), 0.7),
           ("add", L.cone((0, 1.6, 1.4), (0, 4.4, 2.7), 1.6, 0.6), 1.0)]                          # wisp trailing off the crown
    for x in (-1, 1):
        ops += [("add", L.ell((x * 1.15, -1.75, -0.55), (0.75, 0.6, 0.55)), 0.4), ("add", L.cone((x * 0.35, -2.2, 0.95), (x * 1.6, -1.7, 0.75 - 0.35 * wail), 0.36, 0.3), 0.3),
                ("sub", L.ell((x * 0.95, -2.35, 0.2), (0.66, 0.85, 0.62 + 0.12 * wail), rot_matrix(0, x * 14, 0)), 0.25)]
    ops += [("add", L.cone((0, -2.2, 0.35), (0, -2.65, -0.65), 0.3, 0.42), 0.2), ("sub", L.ell((0, -2.35, -1.95 - 0.25 * wail), (0.5 + 0.22 * wail, 0.95, 0.35 + 0.6 * wail)), 0.2)]
    for k in range(fdm_pick(5, 0)):                              # folds of the shroud
        a = -0.9 + 0.45 * k
        ops.append(("sub", Cone(sh + L.R @ np.array((2.3 * math.sin(a), -2.3 * math.cos(a), -0.5)) * s, root + L.R @ np.array((3.4 * math.sin(a), -3.4 * math.cos(a), 0)) * s, 0.28 * s, 0.4 * s), 0.35))
    for sx, elbow, hand, palm in arms:
        S = sh + L.R @ np.array((sx * 2.6, 0, 0.2)) * s
        E, W = np.asarray(elbow, float), np.asarray(hand, float)
        d = (W - E) / np.linalg.norm(W - E)
        r = fdm_pick(1.0, 1.0)
        ops += [("add", Cone(S, E, 1.35 * s, 1.05 * s), 0.6), ("add", Cone(E, W, 1.05 * s, fdm_pick(0.72, 0.8) * r), 0.3),
                ("add", Cone(E + (0, 0, -0.3), E + (0, 0, -2.6), 0.9 * s, fdm_pick(0.4, 0.55)), 0.7)]                           # torn sleeve
        f = np.asarray(palm, float) / np.linalg.norm(palm)      # direction of the fingers
        side = np.cross(f, d if abs(f @ d) < 0.9 else np.array([0, 0, 1.0]))
        side /= np.linalg.norm(side)
        ops.append(("add", Ellipsoid(W + f * 0.5, (1.0, 1.0, 0.75), None), 0.3))
        n = fdm_pick(4, 3)
        for i in range(n):
            o = (i - (n - 1) / 2) * fdm_pick(0.62, 1.0)
            a, b = W + f * 0.6 + side * o, W + f * 2.0 + side * o * 1.45
            e = b + (f * 0.55 - np.array([0, 0, 1.0]) * (0.75 if f[2] < 0.5 else -0.2)) * 1.3
            rf = fdm_pick(0.4, 0.6)
            ops += [("add", Cone(a, b, rf * 1.1, rf), 0.12), ("add", Cone(b, e, rf, rf * 0.9), 0.08)]
        ops.append(("add", Cone(W + side * 0.8 * (1 if sx > 0 else -1), W + f * 1.3 + side * 1.9 * (1 if sx > 0 else -1), 0.45, fdm_pick(0.4, 0.55)), 0.2))
    return ops


def _spirits(seed):
    n1 = Noise3(3.6, seed)

    def column(X, Y, Z):                                        # twisting mist: a spread foot, slim waist, wide head
        t = np.clip((Z - SKY) / 22.0, 0, 1)
        dx, dy = X - 0.5 * np.sin(4 * t), Y - 0.6 - 0.8 * t
        a, r = np.arctan2(dy, dx), np.sqrt(dx * dx + dy * dy)
        R = 5.8 - 5.6 * t + 3.3 * t * t
        fl = np.abs(np.cos(2.5 * a + 5.5 * t))
        return np.maximum((r - R + 1.1 * (1 - np.sqrt(fl + 0.02)) - 0.35 * n1(X, Y, Z)) * 0.6, np.maximum(SKY - 0.6 - Z, (Z - SKY - 21.0 + 0.5 * r) * 0.7))
    ops = [("add", Func(column, (-9, -9, SKY - 0.6), (9, 9, SKY + 21.0)), 0.0)]
    top = ZR + fdm_pick(0.9, 1.0)
    # the tall one in the middle, arms thrown up; one leaning over the front of the rim; one looking back over its shoulder
    ops += _spirit((0.4, 1.0, 34.6), 8, -14, 1.08, 1.0, [(-1, (-5.6, 0.0, 31.4), (-6.3, -1.8, 36.2), (-0.25, -0.2, 1)), (1, (6.2, 0.4, 30.4), (6.6, -1.6, 35.0), (0.25, -0.25, 1))], (0.2, 1.2, 21.0))
    ops += _spirit((-3.6, -6.4, 22.4), -22, 12, 0.92, 0.35, [(-1, (-8.0, -5.4, 17.2), (-9.4, -7.6, top + 0.7), (-0.6, -0.8, -0.05)), (1, (0.6, -7.8, 17.0), (0.8, -10.6, top + 0.7), (0.15, -1, -0.05))], (-1.4, -1.6, 12.5))
    ops += _spirit((5.6, 4.6, 21.8), 118, 6, 0.86, 0.7, [(1, (7.2, 8.4, 16.8), (7.0, 10.0, top + 0.7), (0.5, 0.9, -0.05))], (2.2, 2.0, 12.5))
    return rock(ops, 0.26)


# ------------------------------------------------------------------ arch
def _arch(rng):
    """Pointed arch of long faceted crystals over the well, on two clusters that stand on the platform; star at the crown."""
    out = []
    xs, zs, zt = 16.4, 20.0, 50.0                               # foot, springing, crown
    for s in (-1, 1):
        # path: up the jamb, then the arc about the opposite side
        P = [np.array([s * xs, 0.8, Z1 - 0.8]), np.array([s * (xs + 0.2), 0.8, 12.0]), np.array([s * xs, 0.8, zs])]
        R = (xs ** 2 + (zt - zs) ** 2) / (2 * xs)
        a1 = math.asin((zt - zs) / R)
        P += [np.array([s * (xs - R + R * math.cos(a)), 0.8, zs + R * math.sin(a)]) for a in np.linspace(0, a1, 6)[1:]]
        r = np.linspace(2.7, 1.75, len(P))
        for i in range(len(P) - 1):                             # each segment is one six-sided crystal, its shoulder over the next
            a, b = P[i], P[i + 1]
            d = (b - a) / np.linalg.norm(b - a)
            u = np.array([0, 1.0, 0])
            w = np.cross(d, u)
            ring = lambda c, q, tw: [c + (u * math.cos(t) + w * math.sin(t)) * q for t in np.radians(np.arange(0, 360, 60) + tw)]  # noqa: E731
            tw = 14 * i
            L = np.linalg.norm(b - a)
            out.append(hull(ring(a - d * 0.5, r[i] * 0.74, tw) + ring(a + d * L * 0.72, r[i], tw) + ring(b + d * 0.7, r[i] * 0.52, tw)))
            if 1 <= i < len(P) - 1:                              # splinters along the outer side
                o = np.array([s * d[2], 0, -s * d[0]])
                c = a + d * L * 0.35
                e = d * 0.88 + o * 0.45
                e /= np.linalg.norm(e)
                h, q = 5.4 - 0.4 * i, fdm_pick(0.85, 1.1)
                f = [np.array([0, 1.0, 0]), np.cross(e, (0, 1.0, 0))]
                rr = lambda c, q: [c + (f[0] * math.cos(t) + f[1] * math.sin(t)) * q for t in np.radians(np.arange(0, 360, 60))]  # noqa: E731
                out.append(hull(rr(c + o * r[i] * 0.4, q * 0.8) + rr(c + o * r[i] * 0.6 + e * h * 0.7, q) + rr(c + o * r[i] * 0.6 + e * h, q * fdm_pick(0.3, 0.55))))
        for k, (dx, dy, h, q, tilt, a) in enumerate(((2.6, 0.8, 13.0, 1.35, 9, 90), (0.6, 3.6, 16.0, 1.6, 6, 180), (0.8, -2.8, 9.5, 1.35, 9, 0), (3.0, 3.4, 8.0, 1.1, 16, 135), (2.8, -2.0, 6.2, 1.05, 20, 45))):
            ang = a if s > 0 else -a
            out.append(crystal(s * (xs + dx), 0.8 + dy, Z1 - 1.0, q * fdm_pick(1.0, 1.2), h + rng.uniform(-0.8, 0.8), tilt, ang, 17 * k))
    out.append(ball(0, 0.8, zt - 0.3, 2.1, seg=8))
    out.append(star_finial(0, 0.8, zt + 0.6, 4.0, 1.2))
    return U(out)


def _bowl(x, y, z, kind, rng):
    """Offering bowl on a foot: kind 0 fruit, 1 coins, 2 a pale flame, 3 a rose of crystal."""
    w, sg = fdm_pick(0.8, 1.6), 40
    m = [lathe([(0, -0.5), (1.7, -0.5), (1.7, 0.4), (1.1, 1.0), (1.4, 1.5), (2.9, 3.0), (2.9, 3.6), (2.9 - w, 3.6), (2.9 - w - 0.3, 2.8), (0, 2.4)], x, y, z, sg)]
    if kind == 0:
        m += [ball(x + 0.9, y, z + 3.0, 1.15), ball(x - 0.7, y + 0.8, z + 3.0, 1.05), ball(x - 0.4, y - 0.9, z + 3.0, 1.0), ball(x + 0.05, y, z + 4.1, 0.95)]
    elif kind == 1:
        for k in range(9):
            a, q = rng.uniform(0, 360), rng.uniform(0, 1.0)
            px, py = polar(x, y, q, a)
            m.append(cyl(0, 0, -0.35, 0.95, fdm_pick(0.6, 1.15), config.seg(24)).rotate((rng.uniform(-35, 35), rng.uniform(-35, 35), 0)).translate((px, py, z + 2.7 + 0.16 * k)))
    elif kind == 2:
        m += [lathe([(0, 2.0), (1.5, 2.2), (1.7, 3.4), (1.1, 4.8), (0.5, 6.2), (fdm_pick(0.3, 0.45), 7.2), (0, 7.3)], x, y, z, 7), curl(x - 0.3, y, z + 2.8, 3.6, 40, 0.75)]
    else:
        m += [crystal(x, y, z + 2.2, fdm_pick(0.75, 1.15), 5.0)] + [crystal(*polar(x, y, 0.9, 360 / n * k), z + 2.3, fdm_pick(0.6, 0.95), 3.6, 24, 360 / n * k) for n in [fdm_pick(5, 3)] for k in range(n)]
    return U(m)


def spirit_well(seed=1505):
    """Spirit Well (#1505), 2x2. One piece."""
    rng = np.random.default_rng(seed)
    L = LIM2
    ops = []
    for x, y, q, h in ((-22.0, -21.5, 4.0, 4.2), (22.0, -21.0, 4.4, 4.0), (-21.5, 21.5, 4.6, 4.8), (14.5, 21.8, 4.0, 3.0), (22.4, 11.5, 3.4, 2.8), (-23.0, -9.5, 2.6, 2.4), (23.0, -8.5, 2.6, 2.2)):
        ops += bank(x, y, q, h, rng)
    plate = mist_plate(2, 2, seed, flat=[(0, 0, 20.0), (-6.5, 6.5, -26, -18), (-6.5, 6.5, 18, 26)], eddies=[(-14.6, -22.0, 3.6, 1), (15.0, -22.0, 3.6, -1), (-22.0, 14.0, 3.4, 1)], ops=ops)
    ground = U([plate, _steps(rng)])
    ground = ground - cyl(0, 0, PH - 0.5, RI, 60, config.seg(96))
    parts = [ground, _rim(rng), _sky(rng), _arch(rng)]
    # the broken quarter of the steps drifts away
    parts += [drift([(12.6, 13.6, PH + 1.5), (16.8, 15.8, 9.5), (19.6, 17.8, 16.0), (18.0, 20.6, 23.0)], rng, 4, 4.4, 2.4, 1.0, 5.0, 150),
              drift([(17.6, 9.8, PH + 0.8), (21.2, 12.2, 8.0), (22.6, 15.0, 13.0)], rng, 2, 3.6, 2.6, 0.9, 3.6, 100), shard(16.6, 12.4, PH + 1.8, 4.4, rng), shard(12.0, 17.4, PH + 1.4, 3.6, rng)]
    for k, a in enumerate((-48, 58, 236)):
        parts.append(_bowl(*polar(0, 0, 19.0 if k < 2 else 18.8, a), Z1, k, rng))
    parts.append(_bowl(*polar(0, 0, 19.0, 208), Z1, 3, rng))
    parts += [curl(-22.6, -17.0, PH + 0.4, 7.0, 100, 1.0), curl(22.4, -16.6, PH + 0.4, 6.4, 80, 0.95), curl(-20.4, 22.6, PH + 1.0, 8.0, 0, 1.05), curl(-23.2, 6.0, PH, 5.0, -90, 0.9)]
    # breath of the well spilling over the rim
    parts += [wisp([(4.6, -6.4, ZR - 2.0), (6.6, -9.0, ZR + 0.9), (9.2, -12.6, ZR + 0.7), (10.6, -14.6, ZR - 2.6), (11.4, -15.6, Z2 + 0.8), (13.4, -16.6, Z2 + 0.1)], 1.1, 0.8),
              wisp([(-5.6, 5.6, ZR - 2.0), (-7.6, 8.0, ZR + 0.9), (-9.4, 11.0, ZR + 0.7), (-10.6, 12.6, ZR - 2.6), (-11.4, 13.6, Z2 + 0.8), (-12.8, 14.8, Z2 + 0.1)], 1.1, 0.8)]
    parts.append(_spirits(seed))
    return {"well": U(parts) ^ box(-L, L, -L, L, 0, 90)}


spirit_well.open_view = ((),)               # nothing lifts off: two high views into the well


ETH_SACRED = {
    "eth_spirit_well": ("Spirit Well", (2, 2), spirit_well),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/eth_sacred.py",
#  "items": [
#   {"id": "village:eth_spirit_well", "name": "Spirit Well", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/eth_spirit_well.jpg", "function": "spirit_well",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}}
#  ]}
# ///

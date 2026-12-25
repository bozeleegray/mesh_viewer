"""Fomorian, Huge, on the 50 mm Large base like the other Huge figures (#1129): a misshapen giant of the Underdark
lumbering forward with a stone-headed greatclub raised and its evil eye fixed on its next victim.

No two halves match. The right arm is swollen with muscle and carries the club; the left is thin and long, reaching out
with bony fingers. A hump rises behind the right shoulder, the left leg is thinner with a four-toed foot, and the paunch hangs
in folds over the belt.

Head: thrust forward from the hump and tilted, the left half of the skull swollen round a bulging eye with a ringed
iris and a slit pupil, the right eye a squint under a heavy brow; a lumpy, crooked nose, a mouth dragged down to one
side with a few uneven teeth, a big torn ear and a shrivelled one, growths on the brow, and lank strands of hair.
Skin: folds, warts, boils, ribs and a stitched scar. Ragged hide kilt, a rope belt with a skull and a pouch.
Greatclub: a knotted trunk with a boulder lashed into its split end.

Base (rocky cave floor): stalagmites, cave mushrooms, and what is left of a deep-gnome miner's kit: a pickaxe, a
lantern on its side and a burst sack of cut gems.

No SRD stat block, so the base is engraved with the name only. Size (Huge),
type and habitat (Underdark) are from the summary at https://www.aidedd.org/monster/fomorian; the pose and scene are
original.

FDM: surfaces grow by 0.12 mm, teeth, nails and hair are blunter, and the pupil, the iris ring and the stitches are
wider.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, OpList, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.loft import cord, lock, muscle
from detailed.undead import Tube, ik, spline

META = {"name": "Fomorian", "diam": 50.0, "size": "L", "height": 40.0, "color": (158, 176, 150)}
TAGS = {"category": "monster", "race": "fomorian", "creature_type": "giant", "role": "brute",
        "weapons": ["greatclub", "evil eye"], "gear": ["hide kilt", "rope belt", "pouch", "skull trophy"], "armor": "none",
        "features": ["evil eye", "hunched back", "mismatched arms", "warts", "torn ear", "stalagmites",
                     "miner's pickaxe", "lantern", "spilled gems"],
        "pose": "lumbering forward, greatclub raised, the other hand reaching out"}
HEAD_TOP = None
GROW = 0.12  # the FDM field grows by this much (mm)
UP = np.array([0, 0, 1.0])


def _digit(f, b, d, n, ln, r, curl, k=0.12):
    """Finger or toe from b along d, bending toward n by `curl` radians at each joint, with a broad nail on top."""
    p, a = np.asarray(b, float), 0.0
    pts = [p]
    for c, l_ in zip(curl, (0.45, 0.32, 0.23)):
        a += c
        p = p + (d * math.cos(a) + n * math.sin(a)) * ln * l_
        pts.append(p)
    rs = [r * 1.05, r * 0.96, r * 0.9, r * 0.84]
    for i in range(3):
        f.add(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), k)
        f.add(Sphere(pts[i] - n * r * 0.12, rs[i] * 1.13), k)  # knuckle
    e, o = d * math.cos(a) + n * math.sin(a), d * -math.sin(a) + n * math.cos(a)
    f.add(Ellipsoid(pts[3] - o * r * 0.42 + e * r * 0.55, (r * 0.72, r * 0.5, r * 1.05), np.stack([np.cross(o, e), o, e], 1)), 0.04)


def _wart_field(f, rng, centres, count, r0, r1, keep):
    """Warts at random directions round the given centres; keep(p, normal) filters them."""
    P = []
    for _ in range(count):
        c, rad = centres[rng.integers(len(centres))]
        d = _n(rng.normal(0, 1, 3))
        p = f.surface_point(c, d, t_max=rad)
        if p is not None and keep(p, d):
            P.append((p, d, rng.uniform(r0, r1)))
    for p, d, r in P:
        f.add(Sphere(p - d * r * 0.4, r), 0.3)


def _stalagmite(x, y, h, r, H, nz, lean=(0.0, 0.0), top=0.55):
    """Dripstone: a column narrowing in uneven steps, with vertical flutes."""
    a, b = np.array([x, y, H - 0.4]), np.array([x + lean[0], y + lean[1], H + h])

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        t = np.clip((Z - a[2]) / (b[2] - a[2]), 0, 1)
        dx, dy = X - a[0] - (b[0] - a[0]) * t, Y - a[1] - (b[1] - a[1]) * t
        th = np.arctan2(dy, dx)
        rad = top + (r - top) * (1 - t) ** 1.35
        step = 0.16 * np.sin(t * h * 1.7 + 1.2 * np.sin(th + x)) + 0.1 * np.sin(7 * th + 2 * t + y)
        rad = rad * (1 + step * np.clip(rad - 0.6, 0, 1) * 0.8) + 0.12 * nz(X * 0.9, Y * 0.9, Z * 0.35) * np.clip(rad - 0.7, 0, 1)
        side = (np.sqrt(dx * dx + dy * dy) - rad) * 0.8
        return np.where(Z > b[2], np.sqrt(dx * dx + dy * dy + (Z - b[2]) ** 2) - top, side)
    m = r * 1.45 + 0.4
    return Func(fn, np.minimum(a, b) - [m, m, 0.3], np.maximum(a, b) + [m, m, top + 0.3])


def _skirt(c, rx, ry, z1, hem, H, seed):
    """Ragged hide kilt: a solid, flaring skirt with deep folds and a torn hem."""
    ph = np.random.default_rng(seed).uniform(0, 6.28, 6)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        dx, dy = X - c[0], Y - c[1]
        th = np.arctan2(dy / ry, dx / rx)
        t = np.clip((z1 - Z) / (z1 - hem), 0, 1.3)
        fold = np.sin(9 * th + 1.1 * np.sin(2 * th + ph[0])) + 0.5 * np.sin(17 * th + ph[1])
        q = 1 + 0.2 * t + 0.045 * fold * np.minimum(t * 1.6, 1)
        rr = np.sqrt((dx / rx) ** 2 + (dy / ry) ** 2)
        side = (rr - q) * min(rx, ry) * 0.85
        tear = hem + 1.0 * np.sin(5 * th + ph[2]) + 0.8 * np.abs(np.sin(6.5 * th + ph[3])) - 0.4
        under = tear + 1.8 * np.clip(1 - rr, 0, 1) - Z  # hollowed a little from below
        return np.maximum(np.maximum(side, under * 0.75), Z - z1)
    e = 1.35
    return Func(fn, (c[0] - rx * e, c[1] - ry * e, hem - 2.6), (c[0] + rx * e, c[1] + ry * e, z1))


def build(seed=1129):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    f = Field((-R_b - 0.4, -R_b - 0.4, H - 0.7), (R_b + 0.4, R_b + 0.4, H + 58.0), config.vox(0.18))
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    rng = np.random.default_rng(seed)
    nz = Noise3(1.0, seed)
    stone = lambda X, Y, Z: 0.3 * nz(X * 0.45, Y * 0.45, Z * 0.45) + 0.1 * nz(X * 1.4, Y * 1.4, Z * 1.4)  # noqa: E731
    pk = config.fdm_pick

    # ---- trunk
    pelvis, belly, chest = P(0.2, 3.2, 16.4), P(0.4, 0.2, 20.6), P(-0.6, 1.6, 28.4)
    Mc = rot_matrix(26, 7, 6)
    C = Local(chest, Mc)
    ops = OpList()
    ops.add(Ellipsoid(pelvis, (6.6, 5.2, 4.6)))
    ops.add(Ellipsoid(belly, (7.6, 6.9, 6.0), rot_matrix(-8, 4, 0)), 1.6)
    ops.add(C.ell((0, 0, 0), (8.8, 6.2, 6.6)), 2.0)
    ops.add(C.ell((-3.4, 4.2, 4.0), (6.2, 4.8, 4.8)), 1.8)  # hump
    ops.add(C.ell((-5.0, 6.6, 6.0), (2.6, 2.3, 2.3)), 1.0)
    for sx, q in ((-1, 1.12), (1, 0.9)):
        ops.add(C.ell((sx * 3.5, -4.5, 0.0), (3.7 * q, 2.0 * q, 2.7 * q), rot_matrix(12, sx * 12, 0)), 0.5)  # sagging pectorals
        ops.add(C.ell((sx * 4.0, -6.1, -1.3), (0.55, 0.4, 0.5)), 0.2)

    # ---- legs: the right long and thick, the left thinner, with four toes
    feet = {-1: (P(-9.2, 4.6, 2.6), (-0.5, -1.0, 0), 1.12), 1: (P(8.6, -3.4, 2.6), (0.12, -1.0, 0), 0.95)}
    knees = {-1: P(-10.2, -1.2, 11.4), 1: P(8.8, -6.0, 10.6)}
    for sx in (-1, 1):
        an, _toe, q = feet[sx]
        hip, kn = pelvis + [sx * 4.3, -0.6, -1.0], knees[sx]
        u = _n(kn - hip)
        ops.add(muscle(hip - u, kn + u * 0.4, 4.1 * q, 3.9 * q), 0.9)
        ops.add(Cone(hip, kn, 3.7 * q, 2.6 * q), 0.8)
        ops.add(Sphere(kn - [0, 0.5, 0], 2.55 * q), 0.4)
        ops.add(Ellipsoid(kn + [0, -2.3 * q, 0.1], (1.5 * q, 0.9, 1.6 * q)), 0.4)  # kneecap
        ops.add(Cone(kn, an, 2.3 * q, 1.75 * q), 0.4)
        ops.add(muscle(kn + [0, 0.9, -0.4], an + [0, 0.8, 1.6], 2.4 * q, 2.6 * q), 0.5)
        ops.add(Cone(an + [0, 1.2, 2.5], an + [0, 1.6, -1.0], 0.75, 0.9), 0.5)  # Achilles tendon

    # ---- arms: the right huge, the left thin and long
    shR, shL = C.p((-9.4, -0.6, 3.0)), C.p((8.6, -0.8, 2.6))
    wrR, wrL = P(-16.4, -11.4, 27.2), P(15.6, -13.2, 24.2)
    elR = ik(shR, wrR, 10.4, 9.8, (-0.6, 0.0, -1.0))
    elL = ik(shL, wrL, 10.6, 11.0, (0.9, 0.5, -0.9))
    for sh, el, wr, q in ((shR, elR, wrR, 1.32), (shL, elL, wrL, 0.76)):
        u, v = _n(el - sh), _n(wr - el)
        fr = _n(v - u * (v @ u))
        ops.add(Ellipsoid(sh, (3.5 * q, 3.4 * q, 3.5 * q)), 1.2)
        ops.add(muscle(sh - u * 2.0 * q, sh + u * 5.2 * q, 3.3 * q, 3.2 * q), 0.6)  # deltoid
        ops.add(Cone(sh, el, 2.6 * q, 1.9 * q), 0.6)
        ops.add(muscle(sh + u * 2.2 + fr * 1.1 * q, el - u * 0.5 + fr * 0.8 * q, 2.0 * q, 1.9 * q), 0.3)
        ops.add(muscle(sh + u * 2.2 - fr * 1.2 * q, el - u * 0.3 - fr * 0.7 * q, 2.1 * q, 1.9 * q), 0.3)
        ops.add(Sphere(el - fr * 0.5 * q, 2.0 * q), 0.35)
        ops.add(Cone(el, wr, 2.0 * q, 1.45 * q), 0.45)
        ops.add(muscle(el - v * 0.4, el + v * 6.8, 2.6 * q, 2.45 * q), 0.45)
        ops.add(muscle(el - v * 0.8 - fr * 0.9 * q, el + v * 6.0 - fr * 0.6 * q, 1.5 * q, 1.5 * q), 0.25)
    # ---- neck
    hc = P(3.2, -9.6, 33.6)
    ops.add(Cone(C.p((0.4, -0.2, 4.6)), hc + [-0.4, 2.0, -0.6], 5.0, 3.7), 1.4)
    for sx in (-1, 1):
        ops.add(Cone(C.p((sx * 2.6, -4.6, 4.2)), hc + [sx * 2.6, 1.2, -1.4], 0.8, 0.9), 0.6)  # neck cords
    f.apply_ops(ops.ops)

    # ribs on the wasted left side and the knobs of the spine, laid on the skin
    for i in range(4):
        q = [f.surface_point(C.p((0, 0, -0.6 - 1.45 * i - 0.9 * t)), Mc @ _n([math.cos(t * 1.25 - 0.35), -math.sin(t * 1.25 - 0.35), 0]), t_max=12) for t in np.linspace(0, 1, 9)]
        f.add(Tube(q, 0.25 + 0.4 * np.sin(np.linspace(0.1, math.pi - 0.1, 9))), 0.45)
    for i in range(9):
        q = f.surface_point(C.p((-1.6 + 0.2 * i, 0, 5.6 - 1.55 * i)), Mc @ np.array([0, 1.0, 0.1]), t_max=14)
        if q is not None and q[2] > H + 19:
            f.add(Ellipsoid(q, (0.95, 0.8, 0.7), Mc), 0.5)

    # belly: creases of the paunch, and the navel
    for dz, w in ((-1.6, 1.0), (1.9, 0.85)):
        pts = []
        for a in np.linspace(-62, 62, 17):
            d = np.array([math.sin(math.radians(a)), -math.cos(math.radians(a)), 0])
            p = f.surface_point(belly + [0, 0, dz + 0.9 * math.cos(math.radians(a * 1.4)) * -np.sign(dz)], d, t_max=12)
            if p is not None:
                pts.append(p + d * 0.05)
        f.sub(Tube(pts, 0.12 + 0.36 * w * np.sin(np.linspace(0.05, math.pi - 0.05, len(pts)))), 0.35)
    nv = f.surface_point(belly + [0.2, 0, -0.1], (0.02, -1, 0), t_max=12)
    f.add(Torus(nv, (0, -1, 0.1), 0.8, 0.35), 0.3)
    f.sub(Sphere(nv + [0, -0.1, 0], 0.55), 0.15)

    # ---- feet
    for sx in (-1, 1):
        an, toe, q = feet[sx]
        d = _n(toe)
        w = np.cross(UP, d)
        w = w if w[0] * sx < 0 else -w  # inner side
        g = an - UP * (an[2] - H - 1.3)
        M = np.stack([np.cross(d, UP), d, UP], 1)
        f.add(Ellipsoid(g - d * 0.9 + UP * 0.4, (2.1 * q, 2.1 * q, 1.7)), 0.7)
        f.add(Ellipsoid(g + d * 2.1 + UP * 0.2, (2.8 * q, 3.6 * q, 1.45), M), 0.8)
        n = 5 if sx < 0 else 4
        for i in range(n):
            t = 1 - 2 * i / (n - 1)  # +1 is the big toe
            e = _n(d + w * (0.22 * t if sx < 0 else 0.35))
            r = (0.95 + 0.38 * (i == 0) - 0.07 * i) * q
            _digit(f, g + d * (4.6 - 0.45 * i) * q + w * 2.2 * t * q - UP * 0.1, e, -UP, (2.7 - 0.2 * i) * q, r, (-0.15, 0.3, 0.25))
        for t in (-0.5, 0.0, 0.5):  # tendons
            f.add(Cone(g + d * 0.6 + w * t * 1.4 + UP * 1.55, g + d * 4.0 + w * t * 3.4 + UP * 0.85, 0.35, 0.42), 0.35)

    # ---- kilt, belt, trophies
    waist = H + 17.6
    kc = np.array([0.2, 1.7, 0])
    f.add(Displace(_skirt(kc, 7.0, 6.4, waist, H + 9.4, H, seed), lambda X, Y, Z: 0.09 * nz(X * 1.6, Y * 1.6, Z * 0.6), 0.1), 0.12)
    belt = [kc + [7.25 * math.cos(a), 6.6 * math.sin(a), waist + 0.1 - 0.9 * max(0, -math.sin(a))] for a in np.linspace(0, 2 * math.pi, 73)]
    r_strand = pk(0.62, 0.68)
    for s in (0, math.pi):  # two-strand rope
        pts = []
        for i in range(len(belt) * 3 - 2):
            u = i / 3
            j = min(int(u), len(belt) - 2)
            p = belt[j] + (belt[j + 1] - belt[j]) * (u - j)
            o = _n(p - np.array([kc[0], kc[1], p[2]]))
            a = 2 * math.pi * 22 * u / (len(belt) - 1) + s
            pts.append(p + (o * math.cos(a) + UP * math.sin(a)) * 0.5)
        f.add(Tube(pts, [r_strand] * len(pts)), 0.08)
    knot = kc + [-3.4, -6.5, waist - 0.9]
    f.add(Ellipsoid(knot, (1.35, 1.1, 1.15)), 0.15)
    f.add(cord([knot, knot + [-0.5, -0.9, -1.8], knot + [-0.3, -0.7, -4.4]], [0.6, 0.55, 0.6]), 0.1)
    f.add(cord([knot, knot + [0.8, -0.9, -1.6], knot + [1.3, -0.8, -3.4]], [0.6, 0.55, 0.6]), 0.1)
    # skull trophy
    S = Local(kc + [1.7, -8.1, waist - 3.6], rot_matrix(14, 8, 8), 1.0)
    f.add(S.cone((0, 1.0, 3.6), (0, 0.2, 1.4), 0.55), 0.1)
    f.add(S.ell((0, 0, 0.3), (1.75, 1.9, 1.7)), 0.05)
    f.add(S.ell((0, -0.9, -1.35), (1.1, 1.0, 1.0)), 0.35)
    for sx in (-1, 1):
        f.add(S.ell((sx * 1.15, -1.05, -0.7), (0.5, 0.55, 0.4)), 0.15)
        f.sub(S.sphere((sx * 0.72, -1.95, -0.15), 0.52), 0.1)
    f.sub(S.ell((0, -2.0, -0.95), (0.25, 0.5, 0.36)), 0.06)
    for x in (-0.36, 0.0, 0.36):
        f.sub(S.box((x, -1.95, -1.95), (0.07, 0.35, 0.4)), 0.03)
    # pouch at the left hip
    b = kc + [7.4, -3.2, waist - 2.8]
    f.add(Displace(Ellipsoid(b, (1.7, 1.7, 2.1)), lambda X, Y, Z: 0.1 * np.sin(7 * np.arctan2(Y - b[1], X - b[0])) * np.clip(Z - b[2] + 1, 0, 1), 0.12), 0.1)
    f.add(Torus(b + [0, 0, 1.75], (0, 0, 1), 0.85, 0.42), 0.08)
    f.add(Ellipsoid(b + [0, 0, 2.4], (1.2, 1.2, 0.7)), 0.12)

    # ---- greatclub, raised and tipped back
    ca = _n([-0.13, 0.62, 0.78])
    grip = wrR + np.array([0.3, -1.5, 1.2])
    c0, c1 = grip - ca * 5.0, grip + ca * 25.5
    e1 = _n(np.cross(ca, UP))
    e2 = np.cross(ca, e1)

    def trunk(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        q = [X - c0[0], Y - c0[1], Z - c0[2]]
        L = float(np.linalg.norm(c1 - c0))
        t = sum(q[i] * ca[i] for i in range(3))
        u, v = (sum(q[i] * e[i] for i in range(3)) for e in (e1, e2))
        s = np.clip(t / L, 0, 1)
        u = u - 0.5 * np.sin(s * 7) * np.clip(s - 0.3, 0, 1)
        th, rr = np.arctan2(v, u), np.sqrt(u * u + v * v)
        rough = np.clip((s - 0.32) * 8, 0, 1)
        rad = 1.25 + 1.75 * np.clip((s - 0.25) / 0.75, 0, 1) ** 1.3 + rough * 0.2 * np.abs(np.sin(4 * th + 0.25 * t + 0.8 * nz(X * 0.4, Y * 0.4, Z * 0.4))) + 0.45 * np.exp(-((t - 0.5) / 0.9) ** 2)
        return np.maximum((rr - rad) * 0.85, np.maximum(-t - 0.2, t - L))
    f.add(Func(trunk, np.minimum(c0, c1) - 3.6, np.maximum(c0, c1) + 3.6), 0.05)
    for t, a, r in ((12.5, 0.6, 1.0), (16.5, 3.4, 1.15), (15.0, 5.2, 0.85)):  # knots and stubs
        o = e1 * math.cos(a) + e2 * math.sin(a)
        p = c0 + ca * t
        f.add(Cone(p, p + o * (2.3 + r * 0.7) + ca * 0.5, r * 1.1, r * 0.7), 0.5)
    bl = c0 + ca * 28.0  # boulder in the split end
    Mb = np.stack([e1, e2, ca], 1)
    f.add(Displace(Ellipsoid(bl, (4.5, 4.0, 4.7), Mb @ rot_matrix(10, 14, 20)), lambda X, Y, Z: 1.3 * stone(X, Y, Z), 0.6), 0.15)
    for i in range(7):  # facets
        o = _n(rng.normal(0, 1, 3) + ca * 0.5)
        f.sub(Box(bl + o * 6.7, (3.2, 3.2, 2.7), 0.2, np.stack([_n(np.cross(o, [0.3, 0.5, 0.8])), np.cross(o, _n(np.cross(o, [0.3, 0.5, 0.8]))), o], 1)), 0.2)
    for i in range(3):  # prongs of the split trunk that hold it
        a = 0.5 + 2 * math.pi * i / 3
        o = e1 * math.cos(a) + e2 * math.sin(a)
        f.add(cord([bl - ca * 5.2 + o * 1.8, bl - ca * 2.6 + o * 4.0, bl + ca * 0.2 + o * 4.6, bl + ca * 2.6 + o * 3.9], [1.3, 1.1, 0.95, 0.65]), 0.15)
    for s, tl in ((-0.6, 0.3), (0.9, -0.28), (0.2, 0.05)):  # lashing, pulled tight round the stone and the prongs
        q = [f.surface_point(bl + ca * s, _n(e1 * math.cos(a) + e2 * math.sin(a) + ca * tl * math.cos(a)), t_max=8) for a in np.linspace(0, 2 * math.pi, 49)]
        q = np.array(q)[:-1]
        q = (np.roll(q, 1, 0) + q * 2 + np.roll(q, -1, 0)) / 4
        f.add(Tube(np.vstack([q, q[:1]]), [pk(0.55, 0.62)] * 49), 0.08)
    for i in range(4):
        f.add(Torus(bl - ca * (5.0 + 0.95 * i), ca, 2.95 - 0.08 * i, 0.55), 0.06)
    # the fist
    o = _n((wrR - grip) - ca * float((wrR - grip) @ ca))  # from the haft toward the wrist
    w = np.cross(ca, o)
    if w[0] < 0:
        w = -w
    pc = grip + o * 2.0
    f.add(Ellipsoid(pc, (3.1, 1.75, 2.4), np.stack([ca, o, np.cross(ca, o)], 1)), 0.6)
    f.add(Cone(wrR, pc, 1.95, 1.9), 0.6)
    for i in range(4):  # fingers wrap round the outside of the haft and back to the palm: straight phalanges, big knuckles
        ax = grip + ca * (2.75 - 1.8 * i)
        R = (2.1, 2.3, 2.25, 2.05)[i]
        q = [ax + (o * math.cos(a) - w * math.sin(a)) * R * m + ca * z for a, m, z in ((0.35, 1.15, 0), (1.45, 1.32, 0.12), (2.85, 1.12, 0.0), (4.1, 0.95, -0.1))]
        rs = (1.02, 0.98, 0.9, 0.82)
        for j in range(3):
            f.add(Cone(q[j], q[j + 1], rs[j] * 0.95, rs[j + 1] * 0.9), 0.06 if j else 0.2)
            f.add(Sphere(q[j + 1], rs[j + 1] * 1.1), 0.12)
        t, u = _n(q[3] - q[2]), _n(q[3] - ax)
        f.add(Ellipsoid(q[3] + u * 0.5 + t * 0.35, (0.62, 0.4, 0.85), np.stack([np.cross(u, t), u, t], 1)), 0.04)  # nail
    pts = [grip + ca * (3.1 + 0.3 * math.sin(a)) + (o * math.cos(a) + w * math.sin(a)) * 2.1 for a in np.linspace(0.2, 2.6, 10)]
    f.add(Tube(pts, np.linspace(1.15, 0.92, 10)), 0.1)

    # ---- the left hand: long bony fingers, reaching
    v = _n(wrL - elL)
    d = _n(v * 0.35 + np.array([0.1, -1.0, 0.25]))
    n = _n(np.array([-0.35, -0.1, -1.0]) - d * float(np.array([-0.35, -0.1, -1.0]) @ d))
    w = np.cross(d, n)
    w = w if w[0] < 0 else -w  # thumb side
    M = np.stack([w, n, d], 1)
    M[:, 0] *= np.sign(np.linalg.det(M))
    f.add(Ellipsoid(wrL + d * 1.8, (2.35, 1.15, 2.6), M), 0.7)
    for i in range(4):
        t = 1 - 2 * i / 3
        b = wrL + d * (3.6 - 0.4 * t * t) + w * 1.9 * t
        f.add(Cone(wrL + d * 0.4 + w * 0.6 * t - n * 0.6, b - n * 0.35, 0.36, 0.45), 0.3)
        e = _n(d + w * 0.3 * t - n * 0.12)
        nn = _n(n - e * float(n @ e))
        _digit(f, b, e, nn, (5.9, 6.4, 6.0, 4.9)[i], 0.76, [(0.0, 0.42, 0.42), (-0.12, 0.36, 0.45), (0.12, 0.5, 0.4), (0.0, 0.6, 0.45)][i])
    e = _n(w * 0.95 + d * 0.6 + n * 0.45)
    nn = _n(d - e * float(d @ e))
    f.add(Ellipsoid(wrL + d * 1.2 + w * 1.4 + n * 0.4, (1.0, 0.95, 1.5), M), 0.4)
    _digit(f, wrL + d * 1.3 + w * 1.9 + n * 0.4, e, nn, 4.4, 0.86, (0.0, 0.3, 0.3))

    # ---- head
    Mh = rot_matrix(4, -11, 6)
    K = Local(hc, Mh, 1.22)
    h = OpList()
    h.add(K.ell((0, 0.6, 1.3), (3.6, 3.9, 3.4)))
    h.add(K.ell((1.7, -0.9, 2.3), (2.8, 2.9, 2.8)), 0.9)  # swollen half of the skull
    h.add(K.ell((-0.2, -1.6, -1.6), (3.0, 2.5, 2.4)), 0.9)  # face
    h.add(K.ell((-0.3, -2.5, -3.7), (2.7, 2.2, 1.55), rot_matrix(0, -9, 0)), 0.7)  # heavy jaw
    h.add(K.ell((-0.6, -4.1, -4.1), (1.5, 0.95, 1.0)), 0.5)  # chin
    h.add(K.ell((-2.6, -1.7, -0.9), (1.2, 1.3, 1.0)), 0.5)  # cheekbones
    h.add(K.ell((2.6, -1.9, -1.4), (1.3, 1.3, 1.0)), 0.5)
    h.add(K.ell((-0.3, -0.4, -4.6), (2.5, 2.4, 1.5)), 0.8)  # wattle
    f.apply_ops(h.ops)
    # mouth: a gash dragged down to its right
    lip = [(-2.55, -3.05, -3.55), (-1.6, -4.25, -2.95), (-0.3, -4.75, -2.6), (1.0, -4.35, -2.5), (2.0, -3.4, -2.35)]
    low = [(-2.55, -3.05, -3.6), (-1.7, -4.4, -3.95), (-0.4, -4.95, -3.8), (0.95, -4.55, -3.4), (2.0, -3.4, -2.4)]
    mid = [tuple((np.array(a) + b) / 2 + [0, 0.35, 0]) for a, b in zip(lip, low)]
    q = spline([K.p(p) for p in mid], 6)
    f.sub(Tube(q, 1.22 * np.interp(np.linspace(0, 1, len(q)), [0, 0.25, 0.6, 1], [0.25, 0.66, 0.6, 0.2])), 0.12)
    for L, r in ((lip, 0.42), (low, 0.52)):
        q = spline([K.p(p) for p in L], 6)
        f.add(Tube(q, 1.22 * np.interp(np.linspace(0, 1, len(q)), [0, 0.3, 0.7, 1], [0.32, r, r, 0.3])), 0.2)
    tip = pk(0.33, 0.42)
    for x, y, z, L, r in ((-1.55, -4.2, -3.85, 1.55, 0.5), (-0.55, -4.65, -3.75, 0.9, 0.46), (0.55, -4.5, -3.5, 1.25, 0.46), (1.3, -4.05, -3.2, 0.8, 0.42)):
        f.add(K.cone((x, y, z), (x + 0.12, y - 0.2, z + L), r, tip), 0.05)  # lower teeth
    for x, y, z, L, r in ((-0.95, -4.15, -2.75, 0.8, 0.42), (0.1, -4.35, -2.55, 0.7, 0.42)):
        f.add(K.cone((x, y, z), (x - 0.05, y - 0.05, z - L), r, tip), 0.05)
    # nose: broken, lumpy
    f.add(Tube(spline([K.p((0.1, -3.3, 1.2)), K.p((-0.35, -4.4, 0.2)), K.p((-0.2, -5.3, -0.9))], 6), np.linspace(0.75, 1.3, 13)), 0.4)
    f.add(K.sphere((-0.15, -5.35, -1.1), 1.02), 0.3)
    f.add(K.sphere((-0.55, -5.2, -0.1), 0.45), 0.2)
    for sx, r in ((-1, 0.82), (1, 0.7)):
        f.add(K.ell((-0.15 + sx * 0.95, -4.6, -1.35), (r, 0.8, 0.65)), 0.2)
        f.sub(K.ell((-0.15 + sx * 0.62, -5.0, -1.95), (0.33, 0.42, 0.4)), 0.1)
    # the evil eye
    ec, er = np.array([1.95, -3.15, 1.15]), 1.62
    out = _n([0.12, -1.0, -0.02])
    f.sub(K.sphere(ec + out * 0.35, er + 0.18), 0.25)
    f.add(K.sphere(ec, er), 0.02)
    ew, el_ = K.p(ec), Mh @ out
    f.add(Torus(ew + el_ * er * 1.22 * 0.86, el_, er * 1.22 * 0.5, pk(0.24, 0.3)), 0.06)  # iris
    if config.FDM:
        f.sub(K.ell(ec + out * er, (0.34, 0.5, 0.66)), 0.05)
    else:
        f.sub(K.ell(ec + out * er, (0.22, 0.5, 0.68)), 0.04)
    for top in (1, -1):  # thick lids, wide open
        q = [K.p(ec + [1.72 * math.cos(a), -0.72 * math.sin(a) - 0.35, top * (1.5 if top > 0 else 1.42) * math.sin(a)]) for a in np.linspace(0, math.pi, 15)]
        f.add(Tube(q, [pk(0.5, 0.55) if top > 0 else pk(0.44, 0.5)] * 15), 0.12)
        q = [K.p(ec + [2.3 * math.cos(a), -0.35 * math.sin(a) + 0.15, top * 2.2 * math.sin(a)]) for a in np.linspace(0.35, math.pi - 0.35, 13)]
        f.add(Tube(q, [0.4] * 13), 0.4)  # fold round the socket
    # the squint
    f.sub(K.ell((-1.75, -3.35, 0.75), (0.95, 0.7, 0.5), rot_matrix(0, 12, 0)), 0.2)
    f.add(K.sphere((-1.7, -2.95, 0.72), 0.62), 0.05)
    f.add(Tube(spline([K.p((-0.75, -3.6, 1.05)), K.p((-1.7, -3.85, 1.2)), K.p((-2.75, -2.9, 0.85))], 6), [0.4] * 13), 0.12)
    f.add(Tube(spline([K.p((-0.8, -3.6, 0.45)), K.p((-1.7, -3.7, 0.2)), K.p((-2.6, -2.95, 0.4))], 6), [0.4] * 13), 0.15)
    f.add(Tube(spline([K.p((-0.2, -3.6, 1.5)), K.p((-1.6, -3.75, 2.0)), K.p((-3.1, -2.2, 1.9))], 6), np.linspace(0.75, 0.9, 13)), 0.6)  # brow
    f.add(Tube(spline([K.p((0.4, -3.6, 2.9)), K.p((1.9, -3.7, 3.75)), K.p((3.6, -2.2, 3.2))], 6), np.linspace(0.55, 0.65, 13)), 0.7)
    for i in range(3):  # forehead furrows
        q = [f.surface_point(K.p((0, 0, 1)), Mh @ _n([x, -1.0, 0.95 + 0.27 * i + 0.1 * math.sin(3 * x)]), t_max=9) for x in np.linspace(-0.55, 0.7, 11)]
        f.sub(Tube(q, 0.1 + 0.24 * np.sin(np.linspace(0.1, math.pi - 0.1, 11))), 0.2)
    # cheek folds
    for sx, x0 in ((-1, -1.5), (1, 1.2)):
        q = [f.surface_point(K.p((0, 0.5, z0)), Mh @ _n([x, -1.0, 0]), t_max=9) for x, z0 in zip(np.linspace(0.36, 0.72, 8) * sx, np.linspace(-1.1, -3.7 + 0.5 * (sx > 0), 8))]
        f.sub(Tube(q, 0.1 + 0.26 * np.sin(np.linspace(0.1, math.pi - 0.1, 8))), 0.25)
    # ears: a big torn one on its right, a shrivelled one on its left
    for sx, L, wd in ((-1, 5.0, 1.75), (1, 1.7, 1.15)):
        Er = Mh @ rot_matrix(0, -sx * 24, sx * -24)
        a = K.p((sx * 3.3, 0.7, 0.1))
        ax = Er @ np.array([sx, 0, 0.0])
        Me = np.stack([ax, Er @ np.array([0, 1.0, 0]), Er @ UP], 1)
        f.add(Ellipsoid(a + ax * L * 0.42, (L * 0.72, 0.8, wd), Me), 0.3)
        if sx < 0:
            f.add(Cone(a + ax * L * 0.5, a + ax * L * 1.25 - UP * 0.7, 1.05, 0.5), 0.5)
            f.sub(Sphere(a + ax * L * 0.72 + Er @ UP * 1.75, 0.85), 0.15)  # torn notch
            f.add(Torus(a + ax * L * 0.66 - Er @ UP * 1.6, Er @ np.array([0.4, 0.2, 0.0]) + 1e-3, 0.95, pk(0.36, 0.42)), 0.05)  # ring
        f.sub(Ellipsoid(a + ax * L * 0.45 - Me[:, 1] * 0.95, (L * 0.5, 0.62, wd * 0.6), Me), 0.15)
        f.add(Ellipsoid(a + ax * 0.5 - Me[:, 1] * 0.6, (0.6, 0.5, 0.7), Me), 0.15)
    # growths on the brow
    for x, y, z, r in ((-2.5, -0.9, 3.6, 0.95), (-1.5, -1.8, 3.9, 0.6), (-3.2, -0.1, 2.7, 0.65), (3.9, 0.2, 3.3, 0.8), (3.5, -1.4, 4.2, 0.5)):
        f.add(K.sphere((x, y, z), r), 0.3)
    HEAD_TOP = float(K.p((1.6, -0.6, 5.2))[2] - H)

    # ---- warts and boils
    centres = [(belly, 11), (C.p((0, 0, 0)), 12), (C.p((-3.4, 4.2, 4.0)), 9), (C.p((-3.4, 4.2, 4.0)), 9), (shR, 7), (elR, 5), (shL, 6), (knees[-1], 6), (knees[1], 6), (K.p((0, 0, -1)), 8)]
    eye = K.p(ec)
    clear = [(eye, 4.2), (K.p((-0.3, -4.6, -2.6)), 4.0), (grip, 5.0), (nv, 1.8), (S.c, 4.0)]
    _wart_field(f, rng, centres, 95, 0.4, 0.85, lambda p, d: p[2] > H + 6 and not (H + 8 < p[2] < H + 18.5 and abs(p[0]) < 9.5) and all(np.linalg.norm(p - c) > r for c, r in clear)
                and abs((p - c0) @ e1) + abs((p - c0) @ e2) > 4.5)
    # stitched scar across the chest
    pts = [f.surface_point(C.p((x, 0, 2.6 - 0.28 * x)), Mc @ np.array([0, -1.0, 0]), t_max=11) for x in np.linspace(-6.0, 1.6, 15)]
    pts = [p for p in pts if p is not None]
    f.sub(Tube(pts, [pk(0.26, 0.34)] * len(pts)), 0.12)
    for i in range(1, len(pts) - 1, 2):
        t = _n(pts[i + 1] - pts[i - 1])
        s = _n(np.cross(t, Mc @ np.array([0, -1.0, 0])))
        f.add(Cone(pts[i] - s * 0.95, pts[i] + s * 0.95, pk(0.3, 0.38)), 0.05)

    # ---- lank hair from the back of the skull
    for i in range(15):
        a = math.radians(-105 + 15 * i)
        d = _n([math.sin(a), 0.35 + math.cos(a), 0.55 + 0.25 * math.sin(5 * i)])
        p = f.surface_point(K.p((0.3, 0.6, 1.3)), Mh @ d, t_max=8)
        if p is None:
            continue
        nr = Mh @ d
        g = _n(nr * 0.6 - UP * 0.5)
        f.add(lock(p - nr * 0.4, g, rng.uniform(4.6, 6.6), 0.8, np.cross(nr, UP), _n(nr * 0.15 - UP + rng.normal(0, 0.1, 3)), t=0.5, wob=rng.uniform(-0.1, 0.1)), 0.12)

    # ---- hide: grain on the bare skin
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.4
    Xb, Yb, Zb = (np.broadcast_to(q, f.d.shape)[band] for q in (X, Y, Z))
    f.d[band] += (0.055 * nz(Xb * 1.2, Yb * 1.2, Zb * 1.2)).astype(np.float32)

    # ---- cave floor: stalagmites
    for x, y, hh, r, ln in ((16.8, 9.4, 17.5, 3.4, (0.8, -0.4)), (12.6, 14.6, 11.0, 2.7, (-0.3, 0.5)), (19.8, 4.2, 7.0, 2.0, (0.3, -0.2)),
                            (17.0, 14.0, 6.0, 1.8, (0.3, 0.3)), (-17.6, 11.0, 7.6, 2.3, (-0.4, 0.2)), (-14.6, 14.6, 4.6, 1.8, (0, 0))):
        f.add(_stalagmite(x, y, hh, r, H, nz, ln), 0.5)
    for x, y, q in ((-3.6, 16.8, 2.1), (-0.6, 18.8, 1.4), (6.4, 18.8, 1.5), (-20.6, 4.2, 1.5), (20.4, -2.6, 1.3), (17.8, -9.2, 1.0), (-19.6, -8.4, 1.2), (0.4, -20.4, 1.1)):
        f.add(Displace(Ellipsoid(P(x, y, 0.2), (q * 1.25, q, q * 0.85), rot_matrix(9, 12, 57 * x)), stone, 0.4), 0.25)
    # cave mushrooms
    for x, y, q in ((-12.4, 17.0, 1.5), (-9.6, 18.6, 1.1), (-10.2, 15.6, 0.9), (15.6, -15.0, 1.4), (17.8, -13.0, 1.0), (13.6, -17.4, 0.85)):
        t = P(x, y, 2.2 * q + 0.5)
        f.add(Cone(P(x, y, -0.2), t, 0.5 * q ** 0.5 + 0.1, 0.42 * q ** 0.5 + 0.05), 0.2)
        f.add(Ellipsoid(t, (1.35 * q, 1.35 * q, 0.95 * q), rot_matrix(8, -6, 0)), 0.1)
    # pickaxe
    a, b = P(-16.6, -13.4, 0.9), P(-5.0, -16.6, 1.0)
    d = _n(b - a)
    s = _n(np.cross(d, UP))
    r = pk(0.55, 0.62)
    f.add(Cone(a, b, r, r * 1.1), 0.12)
    f.add(Box(b, (0.95, 0.9, 0.85), 0.2, np.stack([d, s, UP], 1)), 0.05)
    for g in (-1, 1):
        f.add(Tube(spline([b, b + s * g * 2.6 - d * 0.15, b + s * g * 5.0 - d * 1.3], 6), np.linspace(0.8, pk(0.36, 0.45), 13)), 0.08)
    # lantern on its side
    lc = P(2.8, -17.6, 1.55)
    ax = _n([0.9, 0.3, 0])
    s = np.cross(UP, ax)
    f.add(Cone(lc - ax * 1.4, lc + ax * 1.4, 0.95), 0.0)
    for g in (-1, 1):
        f.add(Torus(lc + ax * 1.75 * g, ax, 0.95, 0.55), 0.1)
        f.add(Ellipsoid(lc + ax * 1.75 * g, (1.3, 1.3, 0.5), np.stack([s, UP, ax], 1)), 0.1)
    for i in range(6):
        t = 2 * math.pi * i / 6 + 0.3
        q = (s * math.cos(t) + UP * math.sin(t)) * 1.35
        f.add(Cone(lc - ax * 1.8 + q, lc + ax * 1.8 + q, pk(0.33, 0.4)), 0.04)
    f.add(Cone(lc + ax * 1.8, lc + ax * 3.0, 0.8, 0.5), 0.1)
    f.add(Torus(lc + ax * 3.7 - UP * 0.4, UP, 0.95, pk(0.38, 0.45)), 0.1)
    # burst sack and gems
    sk = P(-16.6, -7.0, 1.0)
    f.add(Displace(Ellipsoid(sk, (2.7, 2.1, 1.7), rot_matrix(0, 0, 30)), lambda X, Y, Z: 0.35 * nz(X * 0.6, Y * 0.6, Z * 0.6), 0.36), 0.2)
    f.add(Torus(sk + [-2.0, -1.3, 0.1], (-0.85, -0.5, 0.1), 1.0, 0.45), 0.2)
    for i, (x, y, q) in enumerate(((-19.8, -9.4, 0.95), (-18.2, -10.9, 0.8), (-16.4, -10.6, 0.85), (-21.0, -7.6, 0.7), (-14.4, -10.6, 0.7), (-19.6, -11.6, 0.7))):
        M = rot_matrix(25 * i, 17 + 30 * i, 40 * i)
        c = P(x, y, 0.75 * q)

        def gem(X, Y, Z, c=c, M=M, q=q):
            L = [M[0, k] * (X - c[0]) + M[1, k] * (Y - c[1]) + M[2, k] * (Z - c[2]) for k in range(3)]
            return np.maximum((np.abs(L[0]) + np.abs(L[1]) + np.abs(L[2]) - 1.45 * q) / 1.732, np.abs(L[2]) - 0.75 * q)
        f.add(Func(gem, c - 1.5 * q, c + 1.5 * q), 0.05)

    if config.FDM:
        f.d -= GROW
    # ---- trim to the base
    Zf = np.broadcast_to(Z, f.d.shape)
    rad = np.broadcast_to(np.sqrt(X ** 2 + Y ** 2), f.d.shape)
    f.d = np.maximum(f.d, (H - 0.6) - Zf).astype(np.float32)
    f.d = np.where(Zf < H + 0.4, np.maximum(f.d, rad - (R_top - 0.2)), f.d).astype(np.float32)
    f.d = np.maximum(f.d, rad - (R_b - 0.05)).astype(np.float32)
    f.fill_voids()
    base, _ = textured_base(D, "rocky", seed=seed)
    parts = (base + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


def measure_height(m):
    """Top of the skull above the base top; the club stands higher."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fomorian.py",
#  "items": [
#   {"id": "detail:fomorian", "name": "Fomorian", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 40.0, "preview": "dnd-minis/previews/detail/fomorian.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "environment": ["caves", "underdark"],
#     "features": ["evil eye", "hunched back", "lantern", "miner's pickaxe", "mismatched arms", "spilled gems", "stalagmites", "torn ear", "warts"],
#     "gear": ["hide kilt", "pouch", "rope belt", "skull trophy"],
#     "pose": ["lumbering forward, greatclub raised, the other hand reaching out"],
#     "race": ["fomorian"],
#     "role": ["brute"],
#     "weapons": ["evil eye", "greatclub"]}}
#  ]}
# ///

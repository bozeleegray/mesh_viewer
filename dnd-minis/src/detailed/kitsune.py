"""Kitsune, Small, 25 mm base: the nine-tailed fox spirit of Japanese folklore sitting on a shrine
rock, chest out, its head turned with a sly half-open mouth, one fore paw laid on its star ball
(hoshi no tama), and its nine tails fanned behind it in two ranks, the tips curling like flames.

The fox is sculpted for this figure: folded haunches with the long hind paws forward, a deep chest
with a bib of pointed locks, straight slender forelegs, a long fine muzzle under slanted eyes, cheek
ruffs, tall cupped ears and a raised jewel mark on the brow. Fur is grooved along the body, the legs
and each tail; the grooves stop short of every tail's smooth pale tip. FDM keeps the tails smooth, closes the
mouth and blinds the lantern windows.

Base (earth): the shrine rock; a stone lantern (toro) with foxfire burning in its fire box; the skull a
fox sets on its head to take human shape, with the leaf it uses for the same trick; wisps of kitsune-bi
and pebbles.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import FlatCone, _n
from detailed.imp import _flame_ops
from detailed.parts import bezier_tube_ops
from detailed.spinefur import spine_hair

META = {"name": "Kitsune", "diam": 25.0, "size": "S", "height": 22.0, "color": (210, 150, 84)}
TAGS = {"category": "monster", "race": "kitsune", "creature_type": "fey", "role": "trickster",
        "weapons": ["bite", "foxfire"], "gear": ["star ball"], "armor": "none",
        "features": ["nine tails", "pointed ears", "foxfire", "open jaws", "claws"],
        "pose": "sitting, paw on the star ball, tails fanned"}

ROCK_H = 1.9  # top of the shrine rock above the base top


def V3(*p):
    return np.array(p, float)


def spline(ctrl, radii, n=40):
    """Catmull-Rom curve through ctrl with radii interpolated along it: (points, radii)."""
    c = np.asarray(ctrl, float)
    c = np.vstack([2 * c[0] - c[1], c, 2 * c[-1] - c[-2]])
    m = len(ctrl) - 1
    pts, rs = [], []
    for t in np.linspace(0, m, n):
        i = min(int(t), m - 1)
        u = t - i
        p0, p1, p2, p3 = c[i:i + 4]
        pts.append(0.5 * (2 * p1 + (p2 - p0) * u + (2 * p0 - 5 * p1 + 4 * p2 - p3) * u * u
                          + (3 * p1 - p0 - 3 * p2 + p3) * u ** 3))
        rs.append(np.interp(t, np.arange(m + 1), radii))
    return np.asarray(pts), np.asarray(rs)


def chain_ops(pts, rs, k=0.05):
    return [("add", Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), k) for i in range(len(pts) - 1)]


class Hair:
    """Spine samples of every furred limb, for spine_hair."""

    def __init__(self):
        self.pts, self.tang, self.up = [], [], []

    def add(self, pts, up):
        d = np.gradient(pts, axis=0)
        self.pts.append(pts)
        self.tang.append(d)
        self.up.append(np.tile(_n(up), (len(pts), 1)))

    def arrays(self):
        return np.vstack(self.pts), np.vstack(self.tang), np.vstack(self.up)


def lock(base, tip, r, side, t=None):
    """A flat pointed lock of fur."""
    t = config.fdm_pick(0.85, 1.15) if t is None else t
    return FlatCone(base, tip, r, 0.3 if not config.FDM else 0.45, t, side=side, rr=0.25 * t)


# ------------------------------------------------------------------ tails
# (mid point, upper point, tip) relative to the base top; x mirrored for the right-hand tails
BACK = [  # the far rank: the centre tail and two pairs
    [(0.0, 6.8, 8.5), (0.5, 7.4, 14.6), (-0.4, 7.0, 18.4), (-1.9, 6.2, 20.2)],
    [(3.4, 6.6, 7.6), (5.4, 6.8, 12.6), (5.0, 6.4, 16.6), (3.6, 5.6, 18.4)],
    [(5.6, 5.6, 4.4), (8.4, 5.2, 8.4), (8.3, 4.6, 12.4), (6.9, 3.8, 14.6)],
]
FRONT = [  # the near rank, in the gaps
    [(2.0, 4.8, 8.0), (2.9, 5.0, 12.0), (2.4, 4.4, 14.8), (1.2, 3.4, 16.0)],
    [(4.8, 4.2, 5.4), (7.0, 3.8, 9.4), (7.2, 3.2, 12.0), (6.0, 2.2, 13.4)],
    [(5.4, 4.0, 2.4), (8.3, 2.8, 3.8), (9.3, 1.4, 6.4), (8.4, 0.2, 8.4)],
]


def tails(g):
    """[(points, radii)] for the nine tails."""
    root = V3(0.0, 3.3, g + 3.0)
    out = []
    specs = [(BACK[0], 1)] + [(t, s) for t in BACK[1:] for s in (-1, 1)] + [(t, s) for t in FRONT for s in (-1, 1)]
    for i, (spec, sx) in enumerate(specs):
        ctrl = [root + V3(sx * 0.4 * bool(spec[0][0]), 0.0, 0.0)]
        ctrl += [V3(sx * x, y, g + z) for x, y, z in spec]
        fat = 1.0 if i < 5 else 0.92
        out.append(spline(ctrl, [0.8, 1.1 * fat, 1.55 * fat, 1.15 * fat, config.r_feature(0.22)], n=64))
    return out


def tail_locks(pts, rs, phase):
    """Long grooves twisting up a tail, dividing it into locks; they stop short of the pale tip."""
    n = len(pts)
    tang = np.gradient(pts, axis=0)
    ops = []
    r_cut = 0.16
    for k in range(6):
        line = []
        for i in range(int(n * 0.14), int(n * 0.72)):
            t = _n(tang[i])
            u = _n(np.cross(t, (0, 1, 0)))
            w = np.cross(t, u)
            a = phase + 2 * math.pi * k / 6 + 1.7 * i / n
            line.append(pts[i] + (u * math.cos(a) + w * math.sin(a)) * (rs[i] + r_cut * 0.45))
        line = np.asarray(line)
        ops += [("sub", Cone(line[i], line[i + 1], r_cut), 0.2) for i in range(len(line) - 1)]
    return ops


# ------------------------------------------------------------------ head
def head(hc, R):
    """(solid ops, detail ops applied after the fur) for the head; local frame -y forward, +z up."""
    hs = 1.18
    P = lambda q: hc + R @ np.asarray(q, float) * hs  # noqa: E731
    E = lambda q, r, rr=None: Ellipsoid(P(q), np.asarray(r, float) * hs, R if rr is None else R @ rr)  # noqa: E731
    ops = [("add", E((0, 0.15, 0.15), (1.75, 1.7, 1.55)), 0.3),  # skull
           ("add", E((0, -0.9, -0.3), (1.25, 1.3, 1.0)), 0.5),  # stop and upper cheeks
           ("add", Cone(P((0, -1.0, -0.2)), P((0, -3.3, -0.55)), 1.05, 0.55), 0.4),  # muzzle
           ("add", E((0, -2.0, 0.02), (0.42, 1.4, 0.3)), 0.3),  # bridge
           ("add", Cone(P((0, -0.6, -1.15)), P((0, -2.75, -1.48)), 0.68, 0.42), 0.2)]  # jaw
    det = []
    for sx in (-1, 1):
        ops.append(("add", E((sx * 0.95, -0.55, -0.55), (0.85, 0.8, 0.72)), 0.4))  # cheek
        ops.append(("add", E((sx * 0.72, -1.15, 0.55), (0.62, 0.45, 0.3), rot_matrix(0, sx * -24, sx * 22)), 0.25))  # brow
    # mouth: a gap between muzzle and jaw, turned up at the corners
    if not config.FDM:
        det.append(("sub", E((0, -2.75, -1.13), (1.1, 1.35, 0.13), rot_matrix(-6, 0, 0)), 0.1))
    for sx in (-1, 1):
        det.append(("sub", Cone(P((sx * 0.95, -1.55, -0.98)), P((sx * 1.35, -0.85, -0.6)), 0.16, 0.1), 0.08))
        # slanted eyes: a socket, an eyeball, an upright slit
        eye = V3(sx * 0.82, -1.3, 0.1)
        Re = rot_matrix(0, sx * -28, sx * 30)
        det.append(("sub", E(eye, (0.56, 0.42, 0.36), Re), 0.08))
        det.append(("add", E(eye + V3(-sx * 0.04, 0.16, 0.0), (0.45, 0.38, 0.27), Re), 0.04))
        front = eye + V3(sx * 0.1, -0.2, 0.0)
        det.append(("sub", Cone(P(front + V3(0, -0.04, 0.24)), P(front + V3(0, -0.04, -0.24)), 0.1), 0.02))
        # fangs
        det.append(("add", Cone(P((sx * 0.36, -2.75, -0.8)), P((sx * 0.38, -2.8, -1.25)),
                                0.34 if not config.FDM else 0.5, 0.3 if not config.FDM else 0.45), 0.03))
    det.append(("add", E((0, -3.55, -0.42), (0.48, 0.36, 0.36)), 0.15))  # nose
    for sx in (-1, 1):
        det.append(("sub", Sphere(P((sx * 0.26, -3.9, -0.45)), 0.14), 0.03))
    # flame mark engraved on the brow, between the eyes and the ears
    mark = V3(0, -1.12, 1.43)
    det.append(("sub", Sphere(P(mark), 0.3), 0.04))
    det.append(("sub", Cone(P(mark), P(mark + V3(0, 0.75, 0.24)), 0.2, 0.08), 0.03))
    # cheek ruffs
    for sx in (-1, 1):
        for b, t, r in (((1.0, -0.2, -0.3), (2.5, 0.7, -0.55), 1.0), ((0.9, -0.1, -0.7), (2.1, 0.7, -1.5), 0.95),
                        ((0.7, 0.0, -0.9), (1.4, 0.3, -2.1), 0.6)):
            b, t = P(V3(*b) * (sx, 1, 1)), P(V3(*t) * (sx, 1, 1))
            det.append(("add", lock(b, t, r, np.cross(R @ V3(0, -1, 0), t - b)), 0.2))
    # tall cupped ears
    for sx in (-1, 1):
        b0, tip = P((sx * 0.98, 0.3, 0.85)), P((sx * 1.95, 0.45, 3.45))
        opening = R @ _n((sx * 0.3, -1.0, 0.1))
        side = np.cross(opening, tip - b0)
        t = config.fdm_pick(1.05, 1.25)
        det.append(("add", FlatCone(b0, tip, 1.25, 0.16 if not config.FDM else 0.5, t, side=side, rr=0.3 * t), 0.2))
        cut = opening * (t * 0.5 + config.fdm_pick(0.22, 0.55))
        det.append(("sub", FlatCone(b0 + (tip - b0) * 0.2 + cut, b0 + (tip - b0) * 0.82 + cut, 0.6, 0.08,
                                    0.8, side=side), 0.1))
        det.append(("add", Cone(b0 - opening * 0.2, b0 + (tip - b0) * 0.4 - opening * 0.2, 0.6, 0.35), 0.35))
    return ops, det


# ------------------------------------------------------------------ paw
def paw(c, fwd=(0.0, -1.0, 0.0), s=1.0, drape=0.0):
    """(solid ops, detail ops) for a paw whose pad centre is c: four toes with claws; drape lowers
    the toes, for a paw curved over a ball."""
    f = _n(fwd)
    x = _n(np.cross((0, 0, 1), f))
    ops = [("add", Ellipsoid(c, (0.72 * s, 0.85 * s, 0.5 * s)), 0.3)]
    det = []
    for i, off in enumerate((-0.54, -0.18, 0.18, 0.54)):
        lead = 0.82 if i in (1, 2) else 0.62
        t = c + x * off * s + f * lead * s + V3(0, 0, -0.1 - drape)
        det.append(("add", Ellipsoid(t, (0.24 * s, 0.34 * s, 0.3 * s)), 0.08))
        det.append(("add", Cone(t + f * 0.22 * s, t + f * 0.52 * s + V3(0, 0, -0.25),
                                0.36 if not config.FDM else 0.52, 0.32 if not config.FDM else 0.5), 0.03))
    return ops, det


# ------------------------------------------------------------------ build
def build(seed=9009):
    D = META["diam"]
    _, H, R_top = base_dims(D)
    h = config.vox(0.118)
    g = H + ROCK_H
    rng = np.random.default_rng(seed)
    ops, det, hair = [], [], Hair()

    def limb(ctrl, radii, up, k=0.35):
        pts, rs = spline(ctrl, radii, n=36)
        ops.extend(chain_ops(pts, rs, k=0.08))
        hair.add(pts, up)
        return pts

    # ---- trunk: seated, rising from the pelvis to a deep chest
    ops += [("add", Ellipsoid((0, 1.6, g + 3.0), (2.15, 2.5, 2.4), rot_matrix(30, 0, 0)), 0.0),  # pelvis
            ("add", Ellipsoid((0, 0.35, g + 5.3), (1.9, 2.0, 3.0), rot_matrix(30, 0, 0)), 1.1),  # loin and ribs
            ("add", Ellipsoid((0, -1.0, g + 7.6), (2.15, 1.95, 2.45), rot_matrix(22, 0, 0)), 1.0),  # chest
            ("add", Ellipsoid((0, -2.0, g + 7.0), (1.45, 1.2, 1.8)), 0.8)]  # brisket
    hair.add(spline([(0, 2.8, g + 2.0), (0, 0.6, g + 5.4), (0, -1.0, g + 8.4)], [1, 1, 1])[0], (0, 1.0, 0.6))
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 1.35, -1.15, g + 8.0), (0.95, 1.4, 2.1), rot_matrix(20, 0, 0)), 0.7))  # shoulder
        ops.append(("add", Ellipsoid((sx * 2.1, 1.3, g + 2.7), (1.25, 2.55, 2.0), rot_matrix(38, 0, sx * -8)), 0.55))  # thigh
        limb([(sx * 2.4, 0.0, g + 1.7), (sx * 2.55, 1.9, g + 0.8), (sx * 2.45, -1.6, g + 0.55)],
             [1.05, 0.72, 0.6], (0, 0, 1))  # shank and long hind foot
        a, b = paw(V3(sx * 2.45, -2.15, g + 0.4), (sx * 0.12, -1, 0), s=0.95)
        ops += a
        det += b
    # ---- forelegs: the right one straight, the left one raised onto the star ball
    ball = V3(2.15, -4.6, g + 1.6)
    limb([(-1.3, -1.6, g + 7.4), (-1.35, -2.3, g + 4.9), (-1.3, -3.4, g + 2.2), (-1.35, -3.8, g + 0.65)],
         [1.15, 0.85, 0.58, 0.6], (0, -1, 0))
    limb([(1.35, -1.6, g + 7.4), (1.85, -2.6, g + 5.0), (2.0, -4.0, g + 4.4), (2.15, -4.6, g + 3.75)],
         [1.15, 0.85, 0.62, 0.62], (0, -1, 0))
    a, b = paw(V3(-1.35, -4.1, g + 0.42))
    ops += a
    det += b
    a, b = paw(V3(2.15, -4.75, g + 3.5), s=1.0, drape=0.35)
    ops += a
    det += b
    # ---- neck and head, turned to the fox's right
    hc = V3(-0.45, -2.5, g + 12.6)
    R = rot_matrix(4.0, -9.0, -24.0)
    limb([(0, -0.7, g + 8.2), (-0.1, -1.55, g + 10.3), tuple(hc + R @ V3(0, 0.5, -0.4))],
         [1.9, 1.45, 1.3], (0, 1, 0.3))
    hops, hdet = head(hc, R)
    # ---- nine tails
    tl = tails(g)
    for pts, rs in tl:
        ops += chain_ops(pts, rs, k=0.03)
    f = field_from_ops(ops, h, pad=4.0)
    # ---- fur: short grooves along the body and legs, long locks up each tail; the muzzle stays smooth
    pts, tang, up = hair.arrays()
    spine_hair(f, pts, tang, config.fdm_pick(1.0, 1.5), config.fdm_pick(0.06, 0.07), seed, band_w=0.4,
               slant=0.2, clump=2.0, up=up)
    f2 = field_from_ops([op for p_, r_ in tl for op in chain_ops(p_, r_, k=0.03)], h, pad=1.0)
    off = np.round((f2.lo - f.lo) / h).astype(int)
    sl = tuple(slice(o, o + n) for o, n in zip(off, f2.d.shape))
    # tails back to their smooth surface wherever they are outside the body
    f.d[sl] = np.where(np.abs(f2.d) < 0.3, np.minimum(f.d[sl], f2.d), f.d[sl])
    # on FDM the ridges between the grooves would fall under 1 mm, so the tails stay smooth there
    for i, (p_, r_) in enumerate([] if config.FDM else tl):
        f.apply_ops(tail_locks(p_, r_, 0.9 * i))
    f.apply_ops(hops + hdet)
    # bib of overlapping pointed locks down the chest
    for z, xs, ln in ((9.2, (-1.1, 0.0, 1.1), 1.3), (8.2, (-1.3, -0.45, 0.45, 1.3), 1.25),
                      (7.2, (-0.8, 0.0, 0.8), 1.3), (6.2, (-0.4, 0.4), 1.2)):
        for x in xs:
            top = f.surface_point(V3(x, -0.9, g + z), (0, -1, 0))
            low = f.surface_point(V3(x * 0.85, -0.9, g + z - ln), (0, -1, 0))
            if top is None or low is None:
                continue
            det.append(("add", lock(top + V3(0, 0.3, 0.1), low + V3(x * 0.15, -0.12, 0), 0.6, (1, 0, 0)), 0.15))
    f.apply_ops(det)
    # ---- the star ball under the raised paw: a pearl with a flame-shaped point, on the rock
    ball_ops = [("add", Sphere(ball, 1.6), 0.1),
                ("add", Cone(ball + V3(0.9, -0.5, 0.9), ball + V3(2.0, -1.0, 2.5), 0.65, config.r_feature(0.12)), 0.35)]
    f.apply_ops(ball_ops)
    for tilt in (rot_matrix(20, 30, 0), ):
        for i in range(24):  # engraved swirl round the pearl
            a0, a1 = 2 * math.pi * i / 24, 2 * math.pi * (i + 1) / 24
            q = lambda a: ball + tilt @ (V3(math.cos(a), math.sin(a), 0.25 * math.sin(a)) * 1.62)  # noqa: E731
            if q(a0)[2] < g + 3.0 and q(a0)[1] < ball[1] + 0.6:
                f.sub(Cone(q(a0), q(a1), 0.17), k=0.03)
    # keep everything above the ground and inside the base
    f.fill_voids()
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(hc[2] + 2.0 - H)
    return textured_base(D, "earth", seed=seed)[0] + scenery(H, rng, seed) + f.to_manifold()


def scenery(H, rng, seed):
    """The shrine rock, the lantern with its foxfire, the skull and leaf, foxfire wisps and pebbles."""
    nz = Noise3(0.9, seed + 20)
    ops = []
    # ---- the rock: a flat-topped, weathered boulder under the fox
    top = H + ROCK_H
    for c, r in (((0.0, -0.6, H + 0.4), (5.2, 5.6, 2.1)), ((2.0, -3.6, H + 0.3), (3.4, 3.0, 2.0)),
                 ((-2.4, 1.6, H + 0.2), (3.8, 3.8, 1.9))):
        ops.append(("add", Ellipsoid(c, r), 0.4))
    ops.append(("sub", Box((0, 0, top + 3.0), (9, 9, 3.0)), 0.25))  # flat top
    rock = field_from_ops(ops, config.vox(0.125), pad=1.0)
    X, Y, Z = rock.grid()
    band = (np.abs(rock.d) < 0.5) & (np.broadcast_to(Z, rock.d.shape) < top - 0.25)
    xb, yb, zb = (np.broadcast_to(A, rock.d.shape)[band] for A in (X, Y, Z))
    rock.d[band] += (0.22 * nz(xb, yb, zb * 2.5)).astype(np.float32)
    # ---- stone lantern at the front right
    lc = V3(-7.4, -5.2, H)
    z = lambda dz: lc + V3(0, 0, dz)  # noqa: E731
    def roof(X, Y, Z):
        u = np.maximum(np.abs(X - lc[0]), np.abs(Y - lc[1]))
        zz = Z - lc[2]
        return np.maximum(np.maximum((u - np.minimum(1.75, config.fdm_pick(2.55, 2.95) - (zz - 5.7) * 1.05)) * 0.75, 5.7 - zz), zz - 7.25)

    lan = [("add", Box(z(0.35), (1.55, 1.55, 0.45), 0.15), 0.0),
           ("add", Cone(z(0.6), z(3.0), 0.8, 0.65), 0.2),
           ("add", Box(z(3.25), (1.4, 1.4, 0.55), 0.12), 0.1),
           ("add", Box(z(4.6), (1.15, 1.15, 1.15), 0.1), 0.05),
           ("add", Func(roof, z(5.6) - 2.1, z(7.4) + 2.1), 0.03),
           ("add", Sphere(z(7.4), 0.55), 0.15),
           ("add", Cone(z(7.6), z(8.1), 0.45, 0.45 if not config.FDM else 0.55), 0.1)]
    flame = [("add", a[1], a[2]) for a in _flame_ops(z(4.15), 0.55, rng, Noise3(0.4, seed + 11))]
    if config.FDM:  # thin posts would break: blind windows, the flame carved in relief in each
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            n = V3(dx, dy, 0.0)
            half = V3(0.45 if dx else 0.55, 0.45 if dy else 0.55, 0.68)
            lan.append(("sub", Box(z(4.6) + n * 1.15, half, 0.2), 0.03))
            lan.append(("add", Ellipsoid(z(4.45) + n * 0.75, (0.45, 0.45, 0.62)), 0.1))
    else:
        lan += [("sub", Box(z(4.6), (0.52, 1.4, 0.68), 0.2), 0.03), ("sub", Box(z(4.6), (1.4, 0.52, 0.68), 0.2), 0.03)]
        lan += flame
    ops = list(lan)
    # ---- the skull and the leaf, front left
    sc = V3(6.8, -5.4, H + 0.9)
    ops += [("add", Ellipsoid(sc, (1.35, 1.45, 1.2)), 0.05),
            ("add", Ellipsoid(sc + V3(-0.25, -1.0, -0.45), (0.9, 0.8, 0.65)), 0.3)]
    for sx in (-1, 1):
        ops.append(("sub", Sphere(sc + V3(-0.25 + sx * 0.52, -1.42, -0.05), 0.42), 0.06))
    ops.append(("sub", Ellipsoid(sc + V3(-0.25, -1.8, -0.55), (0.2, 0.25, 0.3)), 0.04))
    lf = V3(4.6, -8.4, H + 0.12)
    d = _n((1.0, -0.25, 0.0))
    for sgn in (1, -1):
        ops.append(("add", FlatCone(lf, lf + sgn * d * 1.7, 0.95, 0.1, config.fdm_pick(0.6, 1.0),
                                    side=np.cross(d, (0, 0, 1)), rr=0.1), 0.05))
    ops.append(("add", Cone(lf - d * 1.9 + V3(0, 0, 0.2), lf + d * 1.5 + V3(0, 0, 0.25), config.r_feature(0.36)), 0.05))
    for c, r in (((-7.6, 3.4), 0.6), ((-9.0, 0.4), 0.45), ((7.8, 4.6), 0.55), ((0.8, -9.6), 0.45), ((-3.4, 8.6), 0.5)):
        ops.append(("add", Ellipsoid((c[0], c[1], H + 0.1), (r * 1.2, r, r * 0.7), rot_matrix(0, 0, rng.uniform(0, 180))), 0.12))
    # foxfire (kitsune-bi) wisps drifting up from the ground
    for cx, cy, sz in ((-8.6, 0.0, 1.25), (8.6, -0.8, 1.05), (-6.2, 6.6, 0.95), (6.0, 7.2, 1.15)):
        out = _n((cx, cy, 0.0))  # each teardrop flame curls round the rim, all the same way
        side = V3(-out[1], out[0], 0.0)
        c = V3(cx, cy, H + 0.5 * sz)
        pts, rs = spline([c, c + V3(0, 0, 0.9 * sz), c + side * 0.25 * sz + V3(0, 0, 2.0 * sz),
                          c + side * 1.0 * sz + V3(0, 0, 3.0 * sz)],
                         [0.95 * sz, 0.8 * sz, 0.45 * sz, config.fdm_pick(0.34, 0.52)], n=24)
        ops += chain_ops(pts, rs, k=0.08)
    props = field_from_ops(ops, config.vox(0.105), pad=0.6)
    props.fill_voids()
    return rock.to_manifold() + props.to_manifold()


def measure_height(m):
    """Top of the skull above the base top (ears and tails excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kitsune.py",
#  "items": [
#   {"id": "detail:kitsune", "name": "Kitsune", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/kitsune.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["grassland", "temple"],
#     "features": ["claws", "foxfire", "nine tails", "open jaws", "pointed ears"],
#     "gear": ["star ball"],
#     "origin": ["japanese"],
#     "pose": ["sitting, paw on the star ball, tails fanned"],
#     "race": ["kitsune"],
#     "role": ["trickster"],
#     "weapons": ["bite", "foxfire"]}}
#  ]}
# ///

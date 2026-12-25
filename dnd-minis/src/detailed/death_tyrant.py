"""Death Tyrant, Large, 50 mm base: what is left of a beholder that dreamed itself past death, a huge fleshless
one-eyed skull drifting over a broken crypt while the dead claw their way up to serve it.

Skull: a broad domed cranium of bare bone (no chitin, no lids: kept distinct from the Beholder), one great socket
under a heavy scowling brow, slit nostrils, flaring cheekbones with open arches behind them, hollow temples, and
a separate jaw dropped in a roar with a gaping hollow behind two rows of long uneven fangs. Zigzag sutures and
cracks run over the dome, and a hole is broken through it at the back left. In the socket hangs a burning orb with
a slit pupil; its flames lick up over the brow.

Eyestalks: ten chains of bare vertebrae, each with a spinous and two transverse processes, bending away from bony
collars on the crown; each ends in a bone cup holding a small burning eye that trails a plume of flame.

Support: a twisting column of grave mist rises into the base of the skull with wailing faces in it.

Base (flagstone; left and right as seen from the front): a crypt floor. A skeleton hauls itself out of a hole ringed by heaved slabs at the front left;
two bony hands claw up at the right and the back; a leaning headstone with a carved eye, a skull and loose bones.

Death Tyrant has no stat block in SRD 5.1 or 5.2, so the base carries the name only. The sculpt is original.

Conventions: millimetres, Z up, the skull faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold, OpType

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Local, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed.canine import _n
from detailed.parts import bezier_tube_ops, bone_ops
from detailed.undead import arm_ops, ribcage_ops, skull_ops, spine_ops

META = {"name": "Death Tyrant", "diam": 50.0, "size": "L", "height": 51.5, "color": (196, 190, 166)}
TAGS = {"category": "monster", "race": "beholder", "creature_type": "undead", "role": "tyrant",
        "weapons": ["eye rays", "bite"], "gear": ["headstone", "bones"], "armor": "none",
        "features": ["giant skull", "burning central eye", "ten vertebral eyestalks", "fangs", "floating",
                     "grave mist", "rising skeleton"],
        "pose": "hovering on a column of grave mist, roaring, raising the dead"}
HEAD_TOP = None

RAD = np.array([11.2, 10.6, 9.4])       # cranium semi-axes
CC = np.array([0.0, 0.8, 1.0])          # cranium centre, skull frame
EYE = np.array([0.0, -8.3, 1.4])        # burning orb
HINGE = np.array([0.0, 2.0, -4.6])


def _dir(az, el):
    """Unit direction from degrees: az from the front (-Y) toward its left (+X), el up."""
    a, e = math.radians(az), math.radians(el)
    return np.array([math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e)])


def _chain(pts, rs, k):
    """Round cones through pts with radii rs."""
    return [("add", Cone(a, b, ra, rb), k) for a, b, ra, rb in zip(pts[:-1], pts[1:], rs[:-1], rs[1:])]


def _curve(p0, p1, p2, n):
    t = np.linspace(0, 1, n)[:, None]
    p0, p1, p2 = (np.asarray(p, float) for p in (p0, p1, p2))
    return (1 - t) ** 2 * p0 + 2 * t * (1 - t) * p1 + t * t * p2


def _flame(p0, p1, p2, r, n=36):
    """Lick of flame: swells near its root and tapers to a point."""
    q = _curve(p0, p1, p2, n)
    tip = config.fdm_pick(0.22, 0.5)
    return _chain(list(q), [max(tip, r * (1 - w) ** 0.8 * (0.8 + 0.9 * w)) for w in np.linspace(0, 1, n)], 0.02)


def _skull(L, jaw):
    """Bone of the skull and jaw; returns (ops, J, Rj), J taking closed-jaw points to the open jaw."""
    ops = []
    Rj = rot_matrix(jaw, 0, 0)
    J = lambda q: HINGE + Rj @ (np.asarray(q, float) - HINGE)  # noqa: E731

    def A(p, k):
        ops.append(("add", p, k))

    def C(p, k):
        ops.append(("sub", p, k))
    A(L.ell(CC, RAD), 0.0)                                                  # cranium
    A(L.ell((0, 6.2, -2.6), (7.4, 4.8, 4.6)), 2.0)                          # occiput
    A(L.ell((0, 1.6, -5.6), (6.6, 6.4, 2.6)), 1.6)                          # skull base
    A(L.ell((0, -6.0, -4.6), (6.7, 5.0, 3.3)), 1.4)                         # maxilla
    for sx in (-1, 1):
        A(L.ell((sx * 5.0, 3.0, 5.0), (5.2, 6.0, 5.0)), 2.0)                # parietal boss
        C(L.ell((sx * 11.6, -3.4, -0.6), (2.7, 4.6, 4.0)), 1.2)             # hollow temple
        A(L.cone((sx * 7.0, -7.4, 4.6), (sx * 7.0, -7.3, -1.6), 1.15, 1.25), 1.0)    # outer rim of the socket
        A(L.ell((sx * 6.6, -7.4, -3.0), (2.5, 1.9, 1.6)), 0.9)              # cheekbone
        ops.extend(_chain([L.p(q) for q in ((sx * 7.6, -6.6, -3.0), (sx * 10.9, -3.6, -3.2), (sx * 11.7, 0.0, -3.0),
                                            (sx * 9.6, 3.0, -2.6))], (1.1, 0.85, 0.8, 1.1), 0.5))   # zygomatic arch
    ops.extend(_chain([L.p((5.0 * math.sin(a), -9.9 + 1.2 * a * a, 1.0 - 4.9 * math.cos(a)))
                       for a in np.linspace(-1.1, 1.1, 9)], [0.9] * 9, 1.3))        # lower rim of the socket
    C(L.ell((0, -10.6, 1.4), (5.0, 6.0, 4.4)), 0.35)                        # the great socket
    for sx in (-1, 1):                                                      # scowling brow, overhanging the socket
        for y, z, rr in ((0.0, 0.0, 1.0), (1.5, 1.3, 1.15)):
            ops.extend(_chain([L.p((sx * x, a + y, b + z)) for x, a, b in ((0.0, -10.3, 3.9), (2.4, -10.5, 4.7), (4.9, -9.6, 6.0), (7.4, -7.4, 6.6))],
                              (1.1 * rr, 1.5 * rr, 1.4 * rr, 0.9 * rr), 1.0))
    ops.extend(_chain([L.p(q) for q in _arc(6.0, -4.4, -7.0, 78, 13)], [1.0] * 13, 1.3))     # upper tooth line
    C(L.ell((0, -4.2, -8.4), (4.7, 5.0, 2.6)), 0.6)                         # palate
    for sx in (-1, 1):
        C(L.cone((sx * 0.6, -11.6, -4.5), (sx * 1.5, -11.2, -6.0), 0.5, 0.85), 0.12)         # nostril slits
        C(L.ell((sx * 5.6, -9.2, -5.4), (1.4, 1.6, 1.1)), 0.7)              # hollow under the cheekbone
    # jaw: a deep horseshoe with a chin boss, and a broad ramus up to the hinge
    path = [(sx * x, y, z) for sx in (-1, 1) for x, y, z in ((0, -9.6, -10.4), (3.6, -8.8, -10.3), (6.6, -5.9, -10.0), (8.4, -1.6, -9.2))]
    for q in (path[:4], path[4:]):
        ops.extend(_chain([L.p(J(p)) for p in q], (1.5, 1.5, 1.5, 1.4), 0.9))
        ops.extend(_chain([L.p(J(np.add(p, (0, 0.2, 1.3)))) for p in q], (1.05, 1.1, 1.2, 1.2), 0.9))
    A(L.ell(J((0, -10.2, -11.0)), (2.3, 1.2, 1.3), Rj), 0.7)
    for sx in (-1, 1):
        for y0, y1, z1 in ((-2.6, -0.4, -4.6), (-0.8, 1.0, -4.0), (0.8, 2.4, -4.0)):
            A(L.cone(J((sx * 8.3, y0, -8.8)), J((sx * 9.2, y1, z1)), 1.1, 0.95), 0.7)
        A(L.sphere((sx * 9.0, 2.2, -4.0), 1.5), 0.7)                        # hinge knuckle
    return ops, J, Rj


def _arc(rad, yc, z, half, n):
    return [np.array([rad * math.sin(a), yc - rad * 0.95 * math.cos(a), z]) for a in np.radians(np.linspace(-half, half, n))]


def _teeth(L, J, rng):
    """Two rows of uneven curved fangs."""
    ops = []
    tip = config.fdm_pick(0.18, 0.5)
    for up, n, half, rad, yc, z in ((True, 11, 72, 6.0, -4.4, -7.8), (False, 10, 66, 6.0, -3.5, -8.7)):
        for i, q in enumerate(_arc(rad, yc, z, half, n)):
            w = abs(2 * i / (n - 1) - 1)
            big = i in (2, n - 3) if up else i in (1, n - 2)
            ln = (3.7 if big else 2.5 - 0.7 * w) * rng.uniform(0.85, 1.12)
            r = (0.92 if big else 0.74) * rng.uniform(0.93, 1.07)
            out = _n((q[0], q[1] - yc, 0))
            s = -1.0 if up else 1.0
            side = np.array([rng.uniform(-0.25, 0.25), 0, 0])
            p = [q - (0, 0, s * 0.7), q + out * 0.45 + side * 0.5 + (0, 0, s * ln * 0.5), q + out * 0.1 + side + (0, 0, s * ln)]
            p = [L.p(v if up else J(v)) for v in p]
            ops += _chain(p, (r, r * 0.8, tip), 0.08)
    return ops


def _groove(f, L, dirs, r, zig=0.0, n=26, k=0.05):
    """Crack or zigzag suture on the cranium along directions from its centre (skull frame)."""
    o = L.p(CC)
    d = np.array([_n(v) for v in dirs])
    s = np.linspace(0, len(d) - 1, n)
    q = np.stack([np.interp(s, range(len(d)), d[:, i]) for i in range(3)], 1)
    tg = np.gradient(q, axis=0)
    pts = []
    for i, (v, t) in enumerate(zip(q, tg)):
        v = _n(v + _n(np.cross(v, t)) * zig * (-1) ** i)
        p = f.surface_point(o, L.R @ v)
        if p is not None:
            pts.append(p)
    return [("sub", Cone(a, b, r), k) for a, b in zip(pts[:-1], pts[1:])]


def _burning_eye(c, look, r, up, flames, slit=True):
    """Orb with a raised iris ring and a cut slit pupil. Returns (add ops, cuts)."""
    look = _n(look)
    u, v, _ = frame(look, up)
    ops = [("add", Sphere(c, r), 0.05)]
    ca = 0.62
    ring = [c + look * r * math.sqrt(1 - ca ** 2) + (u * math.cos(a) + v * math.sin(a)) * r * ca for a in np.linspace(0, 2 * math.pi, 25)]
    rr = max(config.fdm_pick(0.16, 0.3), r * 0.085)
    ops += _chain(ring, [rr] * 25, 0.05)
    ops += flames
    e = r * 0.42
    b = r * 0.93
    cuts = []
    if slit:
        q = [c + look * math.sqrt(b * b - (e * t) ** 2) + v * e * t for t in np.linspace(-1, 1, 7)]
        w = max(config.fdm_pick(0.17, 0.3), r * 0.15)
        cuts = [("sub", Cone(p, s, w * m, w * m2), 0.03) for p, s, m, m2 in
                zip(q[:-1], q[1:], (0.4, 0.8, 1, 1.1, 1, 0.8), (0.8, 1, 1.1, 1, 0.8, 0.4))]
    return ops, cuts


def _stalk(root, n0, end, look, rng):
    """Chain of vertebrae from root, leaving along n0, to a bone cup at end that holds a burning eye."""
    rf = config.r_feature
    ln = np.linalg.norm(end - root)
    Q = _curve(root - n0 * 0.6, root + n0 * ln * 0.6, end, 60)
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))]
    n = int(s[-1] / 1.5)
    ops = [("add", Cone(root - n0 * 0.8, root + n0 * 0.5, 2.0, 1.35), 0.6)]
    ops += _chain(list(Q[::4]) + [Q[-1]], np.linspace(0.72, config.fdm_pick(0.5, 0.58), 16), 0.05)
    ref = np.array([0.0, 1.0, 0.25])
    for i in range(1, n):
        w = i / n
        p = np.array([np.interp(w * s[-1], s, Q[:, j]) for j in range(3)])
        t = _n(np.array([np.interp(min(w + 0.02, 1) * s[-1], s, Q[:, j]) for j in range(3)]) - p)
        back = _n(ref - t * (ref @ t))
        lat = np.cross(t, back)
        r = 1.15 - 0.38 * w
        ops.append(("add", Ellipsoid(p, (r, r * 0.9, 0.52), np.stack([lat, back, t], 1)), 0.1))
        ops.append(("add", Cone(p + back * r * 0.5, p + back * (r + 0.75) - t * 0.35, rf(0.36), rf(0.27)), 0.1))
        for sx in (-1, 1):
            ops.append(("add", Cone(p + lat * sx * r * 0.5, p + lat * sx * (r + 0.5), rf(0.34), rf(0.27)), 0.1))
    # cup: a bony ring round the eye with a brow spur
    look = _n(look)
    re = 1.3
    c = end + _n(Q[-1] - Q[-3]) * 0.9
    ops.append(("add", Sphere(c - look * 0.35, re + 0.62), 0.3))
    u, v, _ = frame(look, (0, 0, 1))
    if v[2] < 0:
        u, v = -u, -v
    cut = [("sub", Sphere(c + look * 1.5, re + 0.35), 0.08)]
    fl = []
    sw = rng.uniform(-0.5, 0.5)                                             # plume streaming up and back from the cup
    for a, l, w in ((0.0, 4.4, 1.05), (0.75, 2.7, 0.8), (-0.75, 2.2, 0.8)):
        d = _n(v * math.cos(a) + u * math.sin(a) - look * 0.5)
        o = c - look * 0.6 + d * 0.8
        fl += _flame(o, o + d * l * 0.55 - look * 0.3 * l + u * sw, o + v * l * 0.95 - look * 0.4 * l - u * sw * 2.2 + u * math.sin(a) * 0.3, w)
    e, ec = _burning_eye(c + look * 0.3, look, re, (0, 0, 1), fl)
    return ops + cut + e + ec


def _hand(w, d, palm_n, s=1.0, curl=0.55):
    """Clawing skeletal hand at wrist w, reaching along d, palm facing palm_n."""
    d = _n(d)
    pn = _n(palm_n - d * (np.asarray(palm_n, float) @ d))
    lat = np.cross(d, pn)
    r = config.fdm_pick(0.36, 0.52) * s
    ops = [("add", Ellipsoid(w + d * 0.8 * s, (1.15 * s, 0.5 * s, 1.1 * s), np.stack([lat, -pn, d], 1)), 0.2)]
    for i, (x, ln) in enumerate(((-1.0, 2.2), (-0.33, 2.7), (0.35, 2.6), (1.0, 2.0))):
        a = w + (d * 1.4 + lat * x * 0.85) * s
        b = a + (d * ln * 0.5 + lat * x * 0.42 - pn * 0.1) * s
        c = b + (d * ln * 0.4 + lat * x * 0.12 + pn * curl * 0.9) * s
        e = c + (d * 0.25 + pn * curl * 1.6) * s
        ops += _chain([a, b, c, e], (r, r * 1.05, r, config.fdm_pick(0.24, 0.48) * s), 0.06)
        ops += [("add", Sphere(b, r * 1.25), 0.06)]
    a = w + (d * 0.5 + lat * 1.0) * s
    ops += _chain([a, a + (lat * 0.9 + d * 0.6 + pn * 0.4) * s, a + (lat * 1.1 + d * 1.5 + pn * 1.1) * s], (r, r, r * 0.8), 0.06)
    return ops


def build(seed=1119):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    pick, vox = config.fdm_pick, config.vox
    O = np.array([0.0, 1.5, H + 24.6])  # noqa: E741
    M = rot_matrix(5.0, 0.0, 10.0)                                          # glaring a little down and to its left
    L = Local(O, M)
    # ---- skull
    ops, J, Rj = _skull(L, 28.0)
    f = field_from_ops(ops, vox(pick(0.158, 0.165)), pad=1.5)
    X, Y, Z = f.grid()
    pit = Noise3(1.3, seed)(X, Y, Z) * 0.05 + Noise3(4.0, seed + 1)(X, Y, Z) * 0.12
    f.d = np.where(np.abs(f.d) < 3, f.d + pit, f.d).astype(np.float32)      # weathered bone
    cr = pick(0.2, 0.32)
    cuts = _groove(f, L, [(0, -0.72, 0.95), (0, 0, 1), (0, 0.8, 0.75)], cr, 0.035, 34)               # sagittal suture
    cuts += _groove(f, L, [(-1, -0.25, 0.2), (-0.6, -0.42, 0.9), (0, -0.4, 1), (0.6, -0.42, 0.9), (1, -0.25, 0.2)], cr, 0.035, 48)  # coronal
    cuts += _groove(f, L, [(-1, 0.55, -0.1), (-0.5, 0.85, 0.5), (0, 0.8, 0.75), (0.5, 0.85, 0.5), (1, 0.55, -0.1)], cr, 0.035, 42)  # lambdoid
    for path in ([(0.35, -0.75, 0.75), (0.5, -0.5, 0.72), (0.45, -0.3, 0.85), (0.75, -0.1, 0.7), (0.8, 0.2, 0.55), (0.75, 0.45, 0.4)],
                 [(0.75, -0.1, 0.7), (0.95, -0.1, 0.45), (0.98, 0.1, 0.2)],
                 [(-0.6, -0.65, 0.5), (-0.7, -0.35, 0.65), (-0.9, -0.15, 0.5), (-0.95, 0.15, 0.55), (-0.85, 0.4, 0.35)],
                 [(-0.3, 0.95, 0.2), (-0.15, 1, 0.0), (-0.25, 1, -0.2), (-0.1, 1, -0.4)]):
        cuts += _groove(f, L, path, pick(0.26, 0.36), 0.02, 12)
    f.apply_ops(cuts)
    f.apply_ops(_teeth(L, J, rng))
    # hole broken through the dome
    hd = M @ _n((0.72, 0.62, 0.42))
    hp = f.surface_point(L.p(CC), hd)
    hu, hv, _ = frame(hd)
    poly = [(2.3, 0.4), (1.2, 1.9), (0.1, 1.3), (-1.0, 2.1), (-2.2, 0.5), (-1.3, -0.4), (-1.6, -1.7), (0.4, -1.3), (1.5, -1.9)]
    tri = [Manifold.hull_points([tuple(map(float, hp + hd * z + (hu * x + hv * y) * m)) for x, y in ((0, 0), a, b)
                                 for z, m in ((-3.2, 0.95), (2.0, 1.1))]) for a, b in zip(poly, poly[1:] + poly[:1])]
    hole = Manifold.batch_boolean(tri, OpType.Add)
    # ---- central eye and its flames
    eye = L.p(EYE)
    look = M @ _n((0.05, -1, -0.12))
    fl = []
    for x, z, l, b, sw in ((-2.3, 1.0, 5.6, 1.25, -1.6), (-0.6, 2.2, 8.4, 1.7, 1.6), (1.1, 2.2, 6.0, 1.45, 2.2), (2.5, 0.8, 7.6, 1.3, 2.6)):
        a = EYE + (x, -0.6, z)                                              # broad tongues of fire, rooted together, curling
        fl += _flame(L.p(a), L.p(a + (x * 0.9 - sw, -4.4, l * 0.5)), L.p(a + (x * 0.5 + sw, -1.9, l)), b)
    e, ec = _burning_eye(eye, look, 3.2, M @ np.array([0, 0, 1.0]), fl)
    big = field_from_ops(e + [("add", Sphere(eye + M @ np.array([0, 2.6, 0]), 2.4), 0.5)] + ec, vox(0.135), pad=0.6)
    # ---- ten eyestalks: root azimuth and elevation, tip offset from the root (skull frame), look direction
    spec = [(-34, 50, (-3.5, -5.5, 6.5), (-15, -5)), (30, 52, (2.5, -5.5, 8.0), (10, -10)),
            (-2, 72, (-1.0, -3.0, 11.5), (-5, 0)), (-72, 40, (-7.0, -3.5, 5.5), (-50, 0)),
            (70, 42, (7.0, -3.5, 6.5), (45, -5)), (-104, 60, (-6.5, 1.5, 9.5), (-80, 5)),
            (104, 60, (5.5, 1.0, 10.5), (75, 10)), (-140, 44, (-5.0, 5.5, 6.0), (-135, 0)),
            (142, 66, (2.5, 4.5, 10.0), (150, 5)), (178, 44, (0.5, 6.0, 6.5), (175, 0))]
    sops = []
    for az, el, off, (la, le) in spec:
        d = M @ _dir(az, el)
        root = f.surface_point(L.p(CC), d)
        sops += _stalk(root, _n(d + (0, 0, 0.25)), root + M @ np.array(off), M @ _dir(la, le), rng)
    stalks = field_from_ops(sops, vox(pick(0.168, 0.182)), pad=0.6)
    # ---- column of grave mist with wailing faces
    bot = np.array([1.2, 3.8, H - 0.5])
    top = L.p((0, 3.6, -5.6))
    zl = top[2] - bot[2]

    def axis(t):
        return (bot[0] + (top[0] - bot[0]) * t + 1.1 * np.sin(2 * math.pi * t), bot[1] + (top[1] - bot[1]) * t + 0.9 * np.sin(math.pi * t))

    def rad(t):
        return 2.7 + 3.2 * (1 - t) ** 3.5 + 1.5 * t ** 3

    def column(X, Y, Z):
        t = np.clip((Z - bot[2]) / zl, 0, 1)
        ax, ay = axis(t)
        dx, dy = X - ax, Y - ay
        th = np.arctan2(dy, dx)
        rel = np.abs(np.sin(2.0 * th - 6.0 * t + 0.5 * np.sin(6 * t))) ** 1.3 + 0.35 * np.sin(7 * th - 13 * t)
        return np.maximum((np.sqrt(dx * dx + dy * dy) - rad(t) - 0.62 * rel + 0.3) * 0.75, np.maximum(bot[2] - Z, Z - top[2]))
    mops = [("add", Func(column, (-8, -5, bot[2]), (10, 13, top[2])), 0.0)]
    for a0, t0, t1, turn in ((0.2, 0.03, 0.75, 4.6), (2.3, 0.05, 0.9, 5.0), (4.3, 0.02, 0.6, 4.2)):  # winding streamers
        n = 28
        pts, rs = [], []
        for w in np.linspace(0, 1, n):
            t = t0 + (t1 - t0) * w
            ax, ay = axis(t)
            r, a = rad(t) + 0.25 + 1.5 * max(0, w - 0.7), a0 + turn * w
            pts.append(np.array([ax + r * math.cos(a), ay + r * math.sin(a), bot[2] + zl * t]))
            rs.append(max(pick(0.35, 0.52), 0.85 - 0.5 * w))
        mops += _chain(pts, rs, 0.4)
    for t, az in ((0.36, -22), (0.60, 95), (0.45, 205)):                    # wailing faces
        d = _dir(az, 0)
        ax, ay = axis(t)
        c = np.array([ax, ay, bot[2] + zl * t]) + d * (rad(t) + 0.1)
        F = Local(c, np.stack([np.cross(-d, (0, 0, 1)), -d, (0, 0, 1)], 1), 1.0)
        mops += [("add", F.ell((0, 0.2, 0.5), (1.65, 1.5, 1.8)), 0.6), ("add", F.ell((0, -0.1, -1.4), (1.15, 1.2, 1.5)), 0.6),
                 ("add", F.cone((-1.0, -1.15, 1.0), (1.0, -1.15, 1.0), 0.45), 0.3), ("add", F.cone((0, -1.35, 0.8), (0, -1.5, 0.0), 0.3), 0.2)]
        for sx in (-1, 1):
            mops.append(("sub", F.ell((sx * 0.72, -1.45, 0.35), (0.42, 0.7, 0.5), rot_matrix(0, sx * 25, 0)), 0.08))
        mops.append(("sub", F.ell((0, -1.35, -1.5), (0.58, 0.8, 0.95)), 0.1))
    mist = field_from_ops(mops, vox(0.185), pad=0.6)
    # ---- crypt floor
    g = []
    gz = H + 0.1

    def slab(x, y, ex, ey, yaw, tx, ty, z=0.35):
        T = rot_matrix(tx, ty, 0)
        g.append(("add", Box((x, y, gz + z), (ex, ey, 0.75), 0.18, rot_matrix(0, 0, yaw) @ T), 0.0))
    # the rising skeleton, bursting out waist-deep at the front left
    sc = np.array([-10.8, -9.8, H + 3.2])
    SR = rot_matrix(0, 0, 32) @ rot_matrix(18, 0, 0)  # leaning forward, face to the front
    for i, a in enumerate(np.linspace(0, 2 * math.pi, 9)[:-1]):             # slabs heaved up round it
        if i == 6:
            continue
        slab(sc[0] + 4.6 * math.cos(a), sc[1] + 4.6 * math.sin(a), 1.7 + 0.3 * (i % 2), 1.5, math.degrees(a) + rng.uniform(-14, 14), 0,
             -rng.uniform(18, 34), 0.45)
    g.append(("add", Ellipsoid((sc[0], sc[1], H + 0.1), (4.2, 4.2, 1.3)), 0.4))                # churned earth
    ribs, info = ribcage_ops(sc, SR, s=0.98, r=pick(0.36, 0.52))
    bone = list(ribs)
    neck = Local(sc, SR, 0.98).p((0, 0.6, 4.4))
    bone += spine_ops([info["spine"][0], info["spine"][1], info["spine"][2], info["spine"][3], neck], SR @ np.array([0, 1.0, 0]), 0.75, 0.55)
    KR = rot_matrix(0, 0, 25) @ rot_matrix(-22, 0, 0)                       # face thrown up toward the tyrant
    bone += skull_ops(neck + np.array([0, -0.6, 1.9]), KR, 1.08, jaw_open=20)[0]
    s0, s1 = info["shoulders"][-1], info["shoulders"][1]
    w0 = np.array([sc[0] - 4.6, sc[1] - 2.9, H + 2.4])                      # right hand braced on a slab
    bone += arm_ops(s0, (s0 + w0) / 2 + np.array([-1.7, 0.8, 0.9]), w0, SR @ np.array([-1.0, 0, 0]), 0.52)
    bone += _hand(w0, (-0.25, -1, -0.45), (0, 0, -1), 0.95, 0.35)
    e1 = s1 + np.array([2.6, -1.6, 0.6])                                    # left arm flung up
    w1 = e1 + np.array([0.9, -0.9, 4.0])
    bone += arm_ops(s1, e1, w1, SR @ np.array([1.0, 0, 0]), 0.52)
    bone += _hand(w1, (0.15, -0.2, 1), (0.1, -1, 0), 0.95, 0.5)
    # two more hands clawing up
    for (x, y), lean, pn, hh in (((13.6, -9.4), (-0.12, -0.2, 1), (-0.5, -1, 0), 4.6), ((-14.2, 9.0), (0.1, 0.15, 1), (0.4, 1, 0), 4.0)):
        a, d = np.array([x, y, H - 0.2]), _n(lean)
        w = a + d * hh
        lat = _n(np.cross(d, pn))
        for sx in (-1, 1):
            bone += [("add", Cone(a + lat * sx * 0.62, w + lat * sx * 0.42, pick(0.46, 0.56), pick(0.42, 0.52)), 0.1)]
        bone += [("add", Sphere(w, 0.75), 0.2)] + _hand(w, d, pn, 1.15)
        g.append(("add", Ellipsoid((x, y, H), (2.7, 2.6, 1.1)), 0.3))
        for i in range(5):
            q = 2 * math.pi * i / 5 + 0.4
            slab(x + 2.7 * math.cos(q), y + 2.7 * math.sin(q), 1.15, 1.0, math.degrees(q), 0, -rng.uniform(18, 36), 0.25)
    # leaning headstone with a carved eye
    T = Local(np.array([13.2, 9.2, H]), rot_matrix(0, 0, 38) @ rot_matrix(-9, 7, 0))
    g += [("add", T.box((0, 0, 0.5), (4.1, 1.9, 1.0), 0.2), 0.0), ("add", T.box((0, 0, 4.2), (3.2, 0.95, 3.6), 0.2), 0.05),
          ("add", Func(lambda X, Y, Z: _disc(T, X, Y, Z, 7.6, 3.2, 0.95), T.p((0, 0, 7.6)) - 5, T.p((0, 0, 7.6)) + 5), 0.05)]
    for sy in (-1, 1):
        y = sy * 0.95
        arc = lambda s: [T.p((x, y, 7.2 + s * 1.25 * (1 - (x / 2.2) ** 2))) for x in np.linspace(-2.2, 2.2, 9)]  # noqa: E731, B023
        cw = pick(0.2, 0.32)
        for s in (-1, 1):
            q = arc(s)
            g += [("sub", Cone(a, b, cw), 0.03) for a, b in zip(q[:-1], q[1:])]
        g.append(("sub", T.sphere((0, y, 7.2), pick(0.55, 0.6)), 0.03))
        for z, w in ((4.9, 2.1), (3.8, 1.7), (2.7, 2.0)):
            g.append(("sub", T.cone((-w, y, z), (w, y, z), cw), 0.03))
    g += [("sub", T.cone((3.4, -1.4, 6.2), (1.6, -1.2, 4.6), pick(0.24, 0.34)), 0.03), ("sub", T.box((-3.4, 0, 10.3), (1.5, 2, 1.0), 0.1, rot_matrix(0, 35, 0)), 0.05)]
    # skull, bones, rubble and creeping mist
    bone += skull_ops(np.array([6.2, -15.6, H + 1.75]), rot_matrix(0, 0, 28) @ rot_matrix(-14, 10, 0), 0.95, jaw_open=0)[0]
    bone += bone_ops((1.0, -18.6, H + 0.6), (-4.0, -16.4, H + 0.6), 0.5, 0.85) + bone_ops((17.8, -1.6, H + 0.6), (18.6, 3.6, H + 0.6), 0.5, 0.85)
    bone += bone_ops((-3.0, 18.4, H + 0.6), (2.6, 17.4, H + 0.6), 0.5, 0.85)
    for _ in range(26):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(12, R_top - 1.4)
        s = rng.uniform(0.5, 0.95)
        g.append(("add", Box((r * math.cos(a), r * math.sin(a), H + 0.25), (s, s * 0.8, s * 0.7), 0.15, rot_matrix(*rng.uniform(-30, 30, 2), rng.uniform(0, 90))), 0.05))
    for a, l, tw in ((0.1, 9.5, 0.9), (1.5, 9, -0.8), (2.7, 10.5, 0.7), (3.9, 7.0, -0.7), (4.9, 11, 0.8), (5.6, 10, 0.6)):   # mist along the floor
        p0 = np.array([bot[0] + 3 * math.cos(a), bot[1] + 3 * math.sin(a), H + 0.6])
        p2 = p0 + np.array([math.cos(a + tw), math.sin(a + tw), 0]) * l
        g += bezier_tube_ops(p0, p0 + np.array([math.cos(a), math.sin(a), 0]) * l * 0.6, p2, 1.5, pick(0.5, 0.6), n=14, k=0.5)
    ground = field_from_ops(g, vox(0.195), pad=0.5)
    bones = field_from_ops(bone, vox(pick(0.137, 0.145)), pad=0.5)
    for fl_ in (ground, bones, mist, stalks):                               # inside the base disc, nothing below its top
        X, Y, Z = fl_.grid()
        fl_.d = np.maximum(fl_.d, (H - 0.8) - np.broadcast_to(Z, fl_.d.shape)).astype(np.float32)
        lim = R - 0.2 if fl_ is stalks else R_top - 0.2
        fl_.d = np.maximum(fl_.d, np.sqrt(X ** 2 + Y ** 2) - lim).astype(np.float32)
    HEAD_TOP = float(f.surface_point(L.p(CC), (0, 0, 1))[2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    parts = [base, ground.to_manifold(), bones.to_manifold(), mist.to_manifold(), f.to_manifold() - hole,
             big.to_manifold(), stalks.to_manifold()]
    return Manifold.batch_boolean(parts, OpType.Add)


def _disc(T, X, Y, Z, z0, r, hy):
    """Upright disc (axis local Y) of radius r and half thickness hy at local height z0."""
    d = [X - T.c[0], Y - T.c[1], Z - T.c[2]]
    x, y, z = (sum(T.R[i, j] * d[i] for i in range(3)) for j in range(3))
    return np.maximum(np.sqrt(x * x + (z - z0) ** 2) - r, np.abs(y) - hy)


def measure_height(m):
    """Top of the cranium above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/death_tyrant.py",
#  "items": [
#   {"id": "detail:death_tyrant", "name": "Death Tyrant", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 51.5, "preview": "dnd-minis/previews/detail/death_tyrant.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["ruins", "tomb", "underdark"],
#     "features": ["burning central eye", "fangs", "floating", "giant skull", "grave mist", "rising skeleton", "ten vertebral eyestalks"],
#     "gear": ["bones", "headstone"],
#     "pose": ["hovering on a column of grave mist, roaring, raising the dead"],
#     "race": ["beholder"],
#     "role": ["tyrant"],
#     "weapons": ["bite", "eye rays"]}}
#  ]}
# ///

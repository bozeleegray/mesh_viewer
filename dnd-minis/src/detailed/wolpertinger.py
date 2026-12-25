"""Wolpertinger, Small, 25 mm base: the chimeric hare of Bavarian folklore, a hare with roe-deer antlers, a
bird's wings and little fangs, caught sitting up on a forest stump beside a beer stein it has knocked over
(the traditional bait), wings going up to be off.

Detail pass:
- Body: a hare's build with a deep chest, arched back, folded haunches, long hind feet with toes, and forepaws held
  up (it was a pile of smooth balls), in lock fur that follows the body, with a thick ruff and a flagged tail.
- Head: turned to its left, with a long cheeked face, split lip, whisker pads, lidded eyes and two fangs.
- Ears: long, broad and cupped, swept back out of the way of the antlers, one of them half cocked.
- Antlers: forked roe antlers with pearled burrs, standing clear in front of the ears.
- Wings: raised and half spread, with two layers of coverts over fanned primaries (they were flat combs).
- Base (earth): a stump with bark, growth rings and roots; an overturned, studded stein with beer foaming out,
  toadstools and leaves.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, field_from_ops, rot_matrix, smax
from detailed.bodyfur import LockFur
from detailed.canine import FlatCone, _n, fur_pass
from detailed.gray_ooze import _limb
from detailed.magma_mephit import crust_fn
from detailed.vine_blight import _leaf

META = {"name": "Wolpertinger", "diam": 25.0, "size": "S", "height": 18.0, "color": (150, 120, 92)}
TAGS = {"category": "monster", "race": "wolpertinger", "creature_type": "monstrosity", "role": "trickster",
        "weapons": ["fangs", "antlers"], "gear": ["beer stein"], "armor": "none",
        "features": ["long ears", "antlers", "wings", "fangs", "fur"], "pose": "sitting up on a stump, wings rising"}
HEAD_TOP = None


def _feather(f, a, b, w, side, t, k=0.05):
    """A vaned feather from a to b: a flat, round-ended blade with a raised quill."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    m = a + (b - a) * 0.6
    f.add(FlatCone(a, m, w * 0.72, w, t, side=side, rr=0.12), k=k)
    f.add(FlatCone(m, b, w, config.fdm_pick(0.34, 0.5), t, side=side, rr=0.12), k=0.04)


def _wing(f, root, sx):
    """Half-spread wing: arm, fanned primaries and secondaries, two rows of coverts on its outer face."""
    t = config.fdm_pick(0.62, 1.1)
    el = root + (sx * 2.0, 1.5, 1.7)
    wr = el + (sx * 1.7, 0.1, 3.0)
    f.add(_limb([root + (-sx * 0.5, -0.4, -0.3), root, el, wr], [1.0, 0.85, 0.62, 0.55]), k=0.35)
    out = _n(np.array([sx * 0.62, 1.0, 0.1]))  # the wing's back face
    n = 9
    for i in range(n):  # flight feathers, from the outermost primary in to the last secondary
        u = i / (n - 1)
        q = wr + (el - wr) * min(1.0, u * 1.25) if u < 0.8 else el + (root - el) * (u - 0.8) * 2.2
        ang = math.radians(62 - 118 * u)  # up and out, round to down and out
        d = _n(np.array([sx * math.cos(ang) * 0.95, 0.42, math.sin(ang)]))
        L = 5.2 - 2.0 * u + 0.6 * math.sin(math.pi * u)
        side = _n(np.cross(d, out))
        _feather(f, q - out * 0.12 * (i % 2), q + d * L, 0.72, side, t)
    for row, (L, w, lift, m) in enumerate(((2.9, 0.68, 0.34, 7), (1.7, 0.62, 0.66, 6))):
        for i in range(m):
            u = (i + 0.5 * row) / (m - 0.5)
            q = wr + (el - wr) * min(1.0, u * 1.2)
            ang = math.radians(55 - 112 * u)
            d = _n(np.array([sx * math.cos(ang) * 0.95, 0.42, math.sin(ang)]))
            side = _n(np.cross(d, out))
            for face in (1, -1):
                _feather(f, q + out * lift * face, q + out * lift * face + d * L, w, side, t, k=0.08)


def build(seed=1516):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.078)
    rng = np.random.default_rng(seed)
    pick = config.fdm_pick
    T = H + 3.2
    V = lambda x, y, z: np.array([x, y, T + z], float)  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 23.0), h)
    # ---- body
    add = f.add
    add(Ellipsoid(V(0, 2.3, 2.5), (2.7, 3.0, 2.7), rot_matrix(12, 0, 0)))  # rump
    add(Ellipsoid(V(0, 1.2, 4.8), (2.25, 2.3, 2.9), rot_matrix(-16, 0, 0)), k=1.4)  # arched back
    add(Ellipsoid(V(0, -0.5, 6.1), (1.95, 1.9, 2.3), rot_matrix(-8, 0, 0)), k=1.2)  # chest
    add(Ellipsoid(V(0, -0.7, 3.4), (1.7, 1.5, 1.9)), k=1.0)  # belly
    for sx in (-1, 1):
        add(Ellipsoid(V(sx * 2.15, 1.4, 2.2), (1.25, 2.45, 2.0), rot_matrix(24, 0, sx * 10)), k=0.45)  # folded thigh
        add(_limb([V(sx * 2.4, -0.5, 1.5), V(sx * 2.45, 0.9, 0.75), V(sx * 2.2, -0.9, 0.5), V(sx * 2.1, -3.0, 0.42)], [0.85, 0.75, 0.62, 0.7]), k=0.3)  # hock, long foot
        for tx in (-0.5, 0.0, 0.5):
            add(Ellipsoid(V(sx * 2.1 + tx, -3.55, 0.36), (0.33, 0.62, 0.4)), k=0.1)
        lift = 0.5 if sx < 0 else 0.0
        el, pw = V(sx * 1.55, -2.0, 4.7 + lift), V(sx * 0.95, -3.45, 5.6 + lift)
        add(_limb([V(sx * 1.35, -0.7, 6.4), el, pw, pw + (-sx * 0.05, -0.55, -0.55)], [0.95, 0.68, 0.5, 0.55]), k=0.3)  # forepaw held up
        for tx in (-0.26, 0.26):
            add(Ellipsoid(pw + (tx, -0.75, -0.75), (0.3, 0.36, 0.45)), k=0.06)
    add(_limb([V(0, 4.6, 2.2), V(0, 5.7, 3.2), V(0, 5.9, 4.6)], [1.0, 1.15, 0.65]), k=0.4)  # flagged scut
    # ---- head
    hc = V(0.25, -1.7, 9.6)
    M = rot_matrix(-4, 0, 20)
    P = lambda x, y, z: hc + M @ np.array([x, y, z], float)  # noqa: E731
    E = lambda c, r, rx=0, ry=0, rz=0: Ellipsoid(P(*c), r, M @ rot_matrix(rx, ry, rz))  # noqa: E731
    add(_limb([V(0, -0.4, 7.4), P(0, 0.6, -0.4)], [1.65, 1.35]), k=0.7)  # neck
    add(E((0, 0.2, 0.25), (1.45, 1.75, 1.45)), k=0.5)  # skull
    add(E((0, -1.5, -0.25), (1.0, 1.5, 0.95), 14), k=0.5)  # muzzle
    for sx in (-1, 1):
        add(E((sx * 0.9, -0.5, -0.55), (0.75, 1.0, 0.8)), k=0.35)  # cheek
        add(E((sx * 0.42, -2.45, -0.55), (0.55, 0.55, 0.48)), k=0.1)  # whisker pad
        add(E((sx * 1.18, -0.75, 0.42), (0.42, 0.55, 0.52)), k=0.04)  # eye
        f.sub(Sphere(P(sx * 1.62, -0.95, 0.46), pick(0.2, 0.22)), k=0.03)  # pupil
        add(_limb([P(sx * 0.85, -1.4, 0.6), P(sx * 1.2, -0.75, 0.98), P(sx * 1.2, 0.0, 0.62)], [pick(0.26, 0.4), pick(0.32, 0.45), 0.3]), k=0.12)  # lid
        add(Cone(P(sx * 0.3, -2.5, -0.8), P(sx * 0.27, -2.6, -1.75), pick(0.36, 0.5), pick(0.27, 0.47)), k=0.04)  # fang
    add(E((0, -1.8, -1.05), (0.65, 0.95, 0.4), 10), k=0.2)  # chin
    f.sub(E((0, -2.85, -0.62), (0.09, 0.4, 0.45)), k=0.08)  # split lip
    add(E((0, -2.78, -0.12), (0.42, 0.32, 0.28)), k=0.06)  # nose
    # ---- fur
    reg = [LockFur([(V(0, -0.8, 7.6), V(0, -1.4, 4.6), 2.2)], (0, -0.25, -1), 0.75, 2.0, 0.42, seed + 1),  # ruff and chest
           LockFur([(V(0, 0.8, 7.2), V(0, 2.8, 3.0), 3.2)], (0, 0.6, -1), 0.62, 1.7, 0.3, seed + 2),  # back
           LockFur([(V(-2.2, 2.4, 3.2), V(-2.4, 0.6, 1.6), 2.0)], (-0.1, 0.6, -0.8), 0.6, 1.5, 0.28, seed + 3),
           LockFur([(V(2.2, 2.4, 3.2), V(2.4, 0.6, 1.6), 2.0)], (0.1, 0.6, -0.8), 0.6, 1.5, 0.28, seed + 4),
           LockFur([(V(0, 4.8, 2.4), V(0, 5.8, 4.4), 1.5)], (0, 0.5, 1.0), 0.6, 1.4, 0.36, seed + 5),
           LockFur([(P(0, 0.4, 0.4), P(0, -0.8, 0.4), 1.8)], M @ np.array([0, 1.0, -0.15]), 0.42, 1.0, 0.13, seed + 6)]
    quiet = [(P(0, -2.2, -0.5), P(0, -3.0, -0.5), 1.0), (P(-1.2, -0.8, 0.4), P(-1.2, -0.8, 0.5), 0.75), (P(1.2, -0.8, 0.4), P(1.2, -0.8, 0.5), 0.75),
             (V(-2.1, -1.0, 0.3), V(-2.1, -3.8, 0.3), 0.9), (V(2.1, -1.0, 0.3), V(2.1, -3.8, 0.3), 0.9), (V(-1.0, -3.4, 5.6), V(1.0, -3.4, 5.4), 0.9)]
    fur_pass(f, reg, LockFur([], (0, 0.4, -1), 0.6, 1.4, 0.2, seed + 9), quiet=quiet, band=0.7)
    # ---- ears, antlers
    te = pick(0.8, 1.2)
    for sx in (-1, 1):
        b0 = P(sx * 0.75, 0.7, 1.15)
        m0 = b0 + M @ np.array([sx * 1.0, 1.0, 2.6])
        tip = m0 + M @ (np.array([sx * 0.9, 1.0, 2.4]) if sx < 0 else np.array([sx * 2.2, 0.7, 1.0]))
        op = _n(M @ np.array([sx * 0.45, -1.0, 0.25]))
        s1, s2 = _n(np.cross(op, m0 - b0)), _n(np.cross(op, tip - m0))
        add(FlatCone(b0, m0, 0.65, 1.15, te, side=s1, rr=0.3), k=0.25)
        add(FlatCone(m0, tip, 1.15, pick(0.34, 0.5), te, side=s2, rr=0.3), k=0.15)
        add(FlatCone(b0 - op * 0.25, m0 - op * 0.3, 0.45, 0.62, te, side=s1, rr=0.3), k=0.3)  # thick back
        f.sub(_limb([b0 + op * 0.62 + (m0 - b0) * 0.25, m0 + op * 0.72, m0 + op * 0.66 + (tip - m0) * 0.55], [0.3, 0.55, 0.3]), k=0.15)  # cup
        r = pick(0.42, 0.55)
        a0 = P(sx * 0.62, -0.35, 1.45)
        a1, a2 = a0 + M @ np.array([sx * 0.75, -0.35, 1.7]), a0 + M @ np.array([sx * 0.95, -0.1, 3.4])
        a3 = a0 + M @ np.array([sx * 1.55, 0.25, 4.7])
        tp = pick(0.3, 0.56)
        add(_limb([a0 - (0, 0, 0.3), a1, a2, a3], [r * 1.15, r, r * 0.85, tp]), k=0.12)
        add(_limb([a1, a1 + M @ np.array([sx * 0.25, -0.75, 0.75]), a1 + M @ np.array([sx * 0.25, -1.0, 1.6])], [r * 0.9, r * 0.8, tp]), k=0.1)  # brow tine
        add(_limb([a2, a2 + M @ np.array([-sx * 0.35, 0.35, 0.7]), a2 + M @ np.array([-sx * 0.35, 0.45, 1.5])], [r * 0.8, r * 0.75, tp]), k=0.1)  # back tine
        for i in range(7):  # pearled burr
            a = 2 * math.pi * i / 7
            add(Sphere(a0 + M @ np.array([0.5 * math.cos(a), 0.5 * math.sin(a), 0.05]), 0.22), k=0.08)
        _wing(f, V(sx * 1.6, 0.9, 6.6), sx)
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top + 0.3)).astype(np.float32)
    HEAD_TOP = float(hc[2] + 1.7 - H)
    # ---- stump
    g = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, T + 3.0), config.vox(0.09))
    bark, nz = crust_fn(seed, amp=0.18, crack=0.09, cell=0.7), Noise3(0.8, seed)
    sc = np.array([0.0, 0.9])

    def stump(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X - sc[0], Y - sc[1]
        r, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        rr = 4.9 + 0.22 * np.sin(3 * a + 1) + 1.1 * np.exp(-(Z - H) / 0.9) * (0.65 + 0.35 * np.cos(5 * a))
        ridge = 0.24 * np.abs(np.sin(10 * a + 1.5 * nz(X, Y, Z * 0.4)))
        top = T + 0.12 - 0.11 * np.clip(1 - np.abs(np.sin(r * 3.7 + 0.3 * np.sin(2 * a))) / 0.35, 0, 1) * (r < 4.5)
        return smax((r - rr + ridge + 0.5 * bark(X, Y, Z)) * 0.8, Z - top, 0.12)
    g.add(Func(stump, (-7.2, -6.3, H - 0.7), (7.2, 8.1, T + 0.5)))
    for a, L in ((-150, 3.4), (-60, 3.0), (-10, 3.2), (55, 2.8), (120, 2.8), (175, 3.2)):
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        b = np.array([sc[0], sc[1], H]) + d * 4.8
        g.add(_limb([b + (0, 0, 1.1), b + d * L * 0.5 + (0.3, 0.2, 0.4), b + d * L + (0, 0, -0.15)], [1.05, 0.75, 0.5]), k=0.45)
    for x, y, z, r in ((-4.0, 2.4, 2.9, 1.1), (-3.2, 3.9, 2.6, 1.0), (4.6, 2.2, 2.7, 0.9)):
        g.add(Displace(Ellipsoid((x, y, H + z), (r * 1.15, r, r * 0.55)), lambda X, Y, Z: 0.16 * nz(X * 3, Y * 3, Z * 3), 0.2), k=0.2)
    # ---- the stein, knocked over
    ax = _n(np.array([-0.95, -0.32, -0.04]))
    c = np.array([5.6, -6.6, H + 1.75])
    u = _n(np.cross((0, 0, 1.0), ax))

    def stein(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        w = d[0] * ax[0] + d[1] * ax[1] + d[2] * ax[2]
        r = np.sqrt(np.maximum(d[0] ** 2 + d[1] ** 2 + d[2] ** 2 - w * w, 0))
        rr = 1.6 + 0.16 * np.clip(1 - np.abs(np.abs(w) - 1.75) / 0.3, 0, 1) - 0.05 * w
        return np.maximum(smax(r - rr, np.abs(w) - 2.2, 0.15), -np.maximum(r - pick(0.95, 0.5), 0.9 - w))
    g.add(Func(stein, c - 3.2, c + 3.2))
    up = np.cross(ax, u) * (1 if np.cross(ax, u)[2] > 0 else -1)
    hd = _n(up * 0.75 - u * 0.65 * np.sign(u[1]) * -1)
    g.add(_limb([c + hd * 1.4 - ax * 1.2, c + hd * 2.7 - ax * 1.1, c + hd * 2.8 + ax * 0.7, c + hd * 1.4 + ax * 1.1], [0.5, 0.45, 0.45, 0.5]), k=0.12)  # handle
    for i in range(5):  # studs round the middle
        a = 2 * math.pi * i / 5 + 0.5
        g.add(Sphere(c + (u * math.cos(a) + up * math.sin(a)) * 1.55, 0.42), k=0.1)
    m0 = c + ax * 2.3
    foam = lambda X, Y, Z: 0.2 * nz(X * 1.6, Y * 1.6, Z * 1.6)  # noqa: E731
    g.add(Displace(Ellipsoid(m0 + (0, 0, -0.3), (0.8, 1.2, 1.15)), foam, 0.25), k=0.15)
    g.add(Displace(Ellipsoid(m0 + (-1.5, -0.5, -1.5), (2.2, 1.45, 0.85)), foam, 0.25), k=0.4)
    g.add(Displace(Ellipsoid(m0 + (-3.8, -0.7, -1.7), (1.5, 1.0, 0.55)), foam, 0.25), k=0.4)
    for dx, dy, dz, r in ((-0.5, -0.7, -0.4, 0.5), (-1.1, 0.4, -0.95, 0.5), (-2.0, -0.9, -1.0, 0.45), (-0.2, 0.6, 0.3, 0.5), (-2.4, 0.1, -1.1, 0.4)):
        g.add(Sphere(m0 + (dx, dy, dz), r), k=0.12)
    # ---- toadstools, leaves
    for x, y, z, r in ((-8.0, -4.6, 2.3, 1.45), (-6.6, -6.4, 1.4, 1.0), (-9.0, -2.4, 1.3, 0.85)):
        b = np.array([x, y, H - 0.1])
        g.add(_limb([b, b + (0.12, 0, z * 0.5), b + (0, 0, z)], [0.6, 0.45, 0.45]), k=0.05)
        g.add(Ellipsoid(b + (0, 0, z + 0.1), (r, r, r * 0.62)), k=0.08)
        for a in (30, 150, 270):
            q = np.array([math.cos(math.radians(a)) * 0.55 * r, math.sin(math.radians(a)) * 0.55 * r, z + 0.1 + 0.5 * r])
            g.add(Sphere(b + q, 0.2 * r + 0.05), k=0.04)
    gops = []
    for x, y in ((-3.2, -8.6), (8.6, 3.2), (-8.4, 4.8), (3.4, 9.4), (9.4, -1.6)):
        _leaf(gops, np.array([x, y, H + 0.25]), np.array([0, 0, 1.0]), _n(rng.normal(size=3) * np.array([1, 1, 0])), 1.2)
    gl = field_from_ops(gops, config.vox(0.08), pad=0.6)
    base, _ = textured_base(D, "earth", seed=seed)
    m = base
    for q in (g, gl):
        X, Y, Zg = q.grid()
        q.d = np.maximum(q.d, (H - 0.6) - np.broadcast_to(Zg, q.d.shape)).astype(np.float32)
        q.d = np.maximum(q.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
        m = m + q.to_manifold()
    m = m + f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the head above the base top (ears and antlers excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wolpertinger.py",
#  "items": [
#   {"id": "detail:wolpertinger", "name": "Wolpertinger", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/wolpertinger.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest"],
#     "features": ["antlers", "fangs", "fur", "long ears", "wings"],
#     "gear": ["beer stein"],
#     "origin": ["germanic"],
#     "pose": ["sitting up on a stump, wings rising"],
#     "race": ["wolpertinger"],
#     "region": ["bavarian"],
#     "role": ["trickster"],
#     "weapons": ["antlers", "fangs"]}}
#  ]}
# ///

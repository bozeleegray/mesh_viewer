"""Abura-sumashi, Small, 25 mm base: the oil-presser of the Kusazumi pass on Amakusa in Japanese folklore, said to be the
ghost of an oil thief. An old woman crossing the pass told her grandchild that a thing dangling an oil bottle used to come
out here. "It still does!" said a voice, and there it was.

Second detail pass, sculpted from scratch; it joins the best of the two versions made for #73 (#1671 and #1674):
- Pose: sprung out onto a boulder of the pass, leaning over its edge on a gnarled staff and dangling the stolen oil
  bottle by its cord in the traveller's face; the oil runs out of the tipped neck and splashes on the path.
- Head: a big, lopsided potato with dents, warts and shoots opening their leaves; one eye popping, the other squinting
  under a heavy brow, a bulbous nose, jug ears and a wide crooked grin with a few teeth left.
- Dress: a straw raincoat (mino) of four layered tiers flaring behind it, a plaited straw collar with a knotted cord,
  straw over the shoulders of its sleeves, a straw skirt hung from a rope under a bare pot belly, and straw sandals.
- Base: the paved pass road with the boulder, a crooked, mossy marker stone, mountain grass, and what the travellers
  dropped when they ran: a burst paper lantern on its stick, a sandal and, behind the boulder, a sedge hat.
In FDM the straw, fingers and grass are fewer and thicker, and the finest creases, ribs and carving are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.ndimage import distance_transform_edt, gaussian_filter

from detailkit import config
from detailkit.bases import _voronoi_height, base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, frame, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.tengu import Sheet, _rock

META = {"name": "Abura-sumashi", "diam": 25.0, "size": "S", "height": 19.9, "color": (176, 150, 100)}
TAGS = {"category": "monster", "race": "abura-sumashi", "creature_type": "fey", "role": "thief",
        "weapons": ["staff"], "gear": ["straw raincoat", "straw skirt", "straw sandals", "oil bottle", "gnarled staff"], "armor": "none",
        "features": ["potato head", "sprouting eyes", "crooked grin", "pot belly", "pouring oil", "boulder", "stone pass marker",
                     "dropped lantern", "dropped straw hat", "lost sandal"],
        "pose": "leaning off a boulder on a staff, dangling a stolen bottle of lamp oil"}


HEAD_TOP = None
A = np.array
UP = A([0, 0, 1.0])
ROCK_TOP = 3.4
PELVIS = A([0.2, 2.2, 7.4])
BELLY = A([0.1, 0.7, 8.9])
CHEST = A([0.0, 0.2, 11.0])
NECK = A([0.0, -0.7, 12.9])
HEAD = Local((0.0, -3.0, 15.2), rot_matrix(4, 8, -8), 1.0)
STAFF = (A([7.9, -5.2, 0.0]), A([7.5, -4.6, 6.0]), A([7.6, -4.7, 11.0]), A([6.9, -4.2, 15.6]), A([7.5, -4.4, 18.2]))
CORD = A([-5.7, -7.3, 13.1])  # where the fist holds the bottle's cord
CAPE0, CAPE1 = A([0, -0.1, 13.2]), A([0, 2.7, 5.2])  # axis of the raincoat, neck to hem


# ------------------------------------------------------------------ straw
def _cape(a, t, out=0.0):
    """Point of the raincoat at angle a (0 = back, positive toward its left) and t = 0 (neck) .. 1 (hem)."""
    r = 1.7 + 2.6 * np.sqrt(np.clip(t, 0, None)) + 1.5 * t * t + out
    return tuple(CAPE0[k] + (CAPE1[k] - CAPE0[k]) * t + r * (np.sin(a), np.cos(a), 0.0)[k] for k in range(3))


def _straw(f, rng):
    pick = config.fdm_pick
    f.add(Sheet(lambda u, v: _cape(-1.75 + 3.5 * u, 0.94 * v), pick(0.42, 0.55), 11.0), k=0.1)
    tiers = ((0.62, 1.12, 47, 1.78), (0.4, 0.86, 41, 1.8), (0.18, 0.62, 33, 1.85), (-0.02, 0.36, 25, 2.0))
    for j, (t0, t1, n, w) in enumerate(tiers):
        n = pick(n, int(n * 0.55))
        for i in range(n):
            a = -w + 2 * w * (i + rng.uniform(-0.25, 0.25)) / (n - 1)
            e = t1 + rng.uniform(-0.07, 0.07)
            da = rng.uniform(-0.05, 0.05)
            o = pick(0.3, 0.35) + rng.uniform(-0.06, 0.1)
            P = [A(_cape(a, t0, 0.1)), A(_cape(a + 0.3 * da, t0 + 0.4 * (e - t0), o)), A(_cape(a + da, t0 + 0.8 * (e - t0), o + 0.22)), A(_cape(a + 1.4 * da, e, o + 0.3))]
            f.add(_limb(P, [0.3, pick(0.36, 0.56), pick(0.37, 0.58), pick(0.27, 0.5)], 4), k=0.03)
    # ---- skirt of straw under the belly, hung from a rope
    c = A([0.1, 0.8, 7.7])
    n = pick(40, 22)
    for i in range(n):
        a = 2 * math.pi * i / n + rng.uniform(-0.05, 0.05)
        o = A([math.sin(a), -math.cos(a), 0])
        ln = rng.uniform(2.1, 2.9)
        P = [c + o * A([2.6, 2.4, 0]), c + o * 3.15 + A([0, 0, -0.5 * ln]), c + o * 3.55 + A([0.15 * math.sin(5 * i), 0, -ln])]
        f.add(_limb(P, [0.4, pick(0.37, 0.56), pick(0.28, 0.5)], 4), k=0.04)
    f.add(Ellipsoid(c + A([0, 0, -0.8]), (2.7, 2.5, 1.5)), k=0.2)
    for s in (0, math.pi):
        ring = [c + A([(2.85 + 0.14 * math.cos(9 * q + s)) * math.sin(q), -(2.7 + 0.14 * math.cos(9 * q + s)) * math.cos(q), 0.1 + 0.24 * math.sin(9 * q + s)]) for q in np.linspace(0, 2 * math.pi, 73)]
        f.add(_limb(ring, [pick(0.33, 0.45)] * 73, 1), k=0.03)


def _collar(f):
    pick = config.fdm_pick
    # plaited collar: two ropes twisted round each other
    c, m = NECK + A([0, 0.45, 0.15]), 40
    R = rot_matrix(20, 0, 0)
    for ph in (0, math.pi):
        P = []
        for t in np.linspace(0, 2 * math.pi, m + 1):
            tw = 9 * t + ph
            o = A([math.sin(t), -math.cos(t), 0])
            P.append(c + R @ (o * (2.55 + 0.3 * math.cos(tw)) * A([1.05, 1.0, 1]) + UP * 0.3 * math.sin(tw)))
        f.add(_limb(P, [pick(0.4, 0.52)] * len(P), 2), k=0.04)
    # knot and two cord ends on the breast
    k0 = c + R @ A([0, -2.75, -0.45])
    f.add(Ellipsoid(k0, (0.75, 0.55, 0.55)), k=0.08)
    for s in (-1, 1):
        f.add(_limb([k0, k0 + A([s * 0.6, -0.4, -0.9]), k0 + A([s * 0.95, -0.35, -2.1])], [pick(0.35, 0.52)] * 2 + [pick(0.45, 0.56)], 5), k=0.05)


# ------------------------------------------------------------------ body and limbs
def _grip(f, wr, axis, c, rp, turn):
    """Fist round a pole of radius rp through c along axis; turn: +1 or -1, the way the fingers close."""
    pick = config.fdm_pick
    ax = _n(axis)
    u = wr - c
    u = _n(u - ax * float(u @ ax))
    v = np.cross(ax, u) * turn
    r = pick(0.5, 0.58)
    f.add(_limb([wr, wr * 0.4 + (c + u * (rp + 0.6)) * 0.6], [0.95, 1.05]), k=0.3)
    f.add(Ellipsoid(c + u * (rp + 0.6) + v * 0.25, (1.35, 0.8, 0.75), np.stack([ax, np.cross(u, ax), u], 1)), k=0.3)

    def arc(z, a0, a1, rr, rad):
        P = [c + ax * z + (u * math.cos(a) + v * math.sin(a)) * rr for a in np.linspace(math.radians(a0), math.radians(a1), 6)]
        f.add(_limb(P, rad, 3), k=0.05)
        for q in (1, 3):
            f.add(Sphere(P[q], max(rad[q] * 1.14, 0.3)), k=0.05)  # knuckles
    for i in range(4):
        z = (1.5 - i) * pick(0.86, 0.95)
        arc(z, 30, (255, 270, 262, 240)[i], rp + r * 0.75, [r, r * 1.08, r, r, r * 0.94, r * 0.8])
    arc(1.5 * 0.86 + 0.75, -10, -165, rp + r * 0.8, [r * 1.1, r * 1.15, r * 1.05, r, r, r * 0.85])


def _sleeve(f, sh, el, wr):
    """Wide cotton sleeve to just past the elbow, pushed up in folds."""
    pick = config.fdm_pick
    e = el + (wr - el) * 0.3
    f.add(_limb([sh, sh * 0.5 + el * 0.5, el, e], [1.45, 1.5, 1.55, 1.75], 6), k=0.3)
    d = _n(wr - el)
    f.sub(Cone(e + d * 1.0, e + d * 2.4, 1.15, 1.35), k=0.1)
    f.add(Torus(e + d * 0.85, d, 1.32, pick(0.36, 0.5)), k=0.15)
    for t, tilt in ((0.35, 0.25), (0.62, -0.3), (0.88, 0.2)):  # folds
        c = sh + (el - sh) * t
        f.add(Torus(c - UP * 0.15, _n(_n(el - sh) + A([0, tilt, tilt])), 1.36, pick(0.26, 0.34)), k=0.28)
    n = pick(11, 7)
    x = _n(np.cross(el - sh, (0, 0, 1.0)))
    y = np.cross(_n(el - sh), x)
    for i in range(n):  # straw of the raincoat over the shoulder
        a = 2 * math.pi * i / n
        o = x * math.cos(a) + y * math.sin(a)
        f.add(_limb([sh + o * 1.2, sh * 0.6 + el * 0.4 + o * 1.62, sh * 0.3 + el * 0.7 + o * 1.8], [0.4, pick(0.4, 0.56), pick(0.31, 0.5)], 4), k=0.05)


def _foot(f, s, an, yaw):
    """Broad foot in a straw sandal (waraji), three thick toes gripping its front edge."""
    pick = config.fdm_pick
    L = Local(an, rot_matrix(0, 0, yaw))

    def sole(X, Y, Z):
        q = (X - an[0], Y - an[1], Z - an[2])
        a, b, c = (L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2] for i in range(3))
        w = 1.35 - 0.05 * (b + 0.8)
        g = np.sqrt((a / w) ** 2 + ((b + 0.9) / 2.75) ** 2 + 1e-9)
        g = (g - 1) * 1.3 + pick(0.05, 0.0) * np.sin(b * 2 * math.pi / 0.62)
        return smax(g * 0.8, np.abs(c + 1.15) - 0.42, 0.12)
    f.add(Func(sole, an - 4.2, an + 4.2), k=0.03)
    f.add(L.ell((0, -0.5, -0.35), (1.1, 1.85, 0.75), rot_matrix(10, 0, 0)), k=0.25)
    f.add(_limb([an + UP * 0.6, L.p((0, 0.3, -0.3))], [0.95, 0.95]), k=0.3)
    for i in range(3):
        x = s * (-0.68 + 0.66 * i)
        f.add(_limb([L.p((x * 0.9, -1.6, -0.45)), L.p((x * 1.1, -2.6 + 0.2 * i, -0.3)), L.p((x * 1.15, -3.45 + 0.3 * i, -0.75))],
                    [0.55, 0.55 - 0.04 * i, pick(0.5, 0.54) - 0.03 * i], 5), k=0.05)
    r = pick(0.31, 0.5)
    for x in (-1, 1):  # thongs from between the toes round to the heel
        f.add(_limb([L.p((0, -1.9, 0.2)), L.p((x * 0.75, -0.9, 0.25)), L.p((x * 1.12, 0.2, -0.55))], [r] * 3, 5), k=0.05)
    f.add(Torus(an + UP * 0.45, _n(A([0, 0.25, 1.0])), 0.88, r), k=0.05)


def _body(f):
    pick = config.fdm_pick
    f.add(Ellipsoid(PELVIS, (2.7, 2.3, 1.9)), k=0.0)
    f.add(Ellipsoid(BELLY, (2.9, 2.85, 2.5), rot_matrix(18, 0, 0)), k=0.6)
    f.add(Ellipsoid(CHEST, (2.9, 2.2, 2.2), rot_matrix(24, 0, 0)), k=0.6)
    f.add(_limb([CHEST + A([0, 0.3, 0.8]), NECK, HEAD.p((0, 0.9, -1.2))], [2.1, 1.9, 2.0]), k=0.6)
    legs = {-1: (PELVIS + A([-1.5, -0.2, -0.3]), A([-3.7, -2.2, 6.9]), A([-2.9, -0.9, ROCK_TOP + 1.65]), -8),
            1: (PELVIS + A([1.5, 0.1, -0.3]), A([4.3, 0.3, 6.6]), A([3.7, 1.3, ROCK_TOP + 1.55]), 26)}
    for s, (hip, kn, an, yaw) in legs.items():
        f.add(_limb([hip, hip * 0.5 + kn * 0.5, kn], [1.7, 1.55, 1.2]), k=0.5)
        f.add(_limb([kn, kn * 0.5 + an * 0.5 + A([0, 0.35, 0]), an], [1.15, 1.2, 0.9]), k=0.3)
        f.add(Sphere(kn + A([0, -0.35, 0.05]), 1.05), k=0.25)
        _foot(f, s, an, yaw)
    q = f.surface_point(BELLY, (0.0, -1.0, 0.12), 5.0)
    if q is not None:
        f.sub(Ellipsoid(q, (0.32, 0.5, 0.42)), k=0.18)  # navel
    if not config.FDM:  # creases over and under the belly
        for z, w in ((1.75, 1.5), (1.25, 1.9)):
            P = [f.surface_point(BELLY + UP * z, (math.sin(a), -math.cos(a), 0), 5.0) for a in (-0.55 * w / 1.9, 0, 0.55 * w / 1.9)]
            if all(p is not None for p in P):
                f.sub(_limb(P, [0.1, 0.17, 0.1]), k=0.15)


def _arms(f):
    arms = {-1: (CHEST + A([-2.6, -0.5, 0.5]), A([-6.1, -2.3, 10.3]), CORD + A([-0.35, 1.9, -0.2])),
            1: (CHEST + A([2.6, -0.2, 0.5]), A([6.8, -0.4, 9.7]), A([7.7, -2.6, 11.4]))}
    for s, (sh, el, wr) in arms.items():
        f.add(_limb([el, el * 0.5 + wr * 0.5, wr], [1.05, 1.1, 0.85]), k=0.0)
        _sleeve(f, sh, el, wr)
    return arms


# ------------------------------------------------------------------ head
def _head(f):
    global HEAD_TOP
    K, pick = HEAD, config.fdm_pick
    tube = lambda P, r, k: ("add", _limb([K.p(q) for q in P], r, 6), k)  # noqa: E731
    # the potato: a tall lump, broader at the jaw, with knobs of growth
    ops = [("add", K.ell((0.1, 0.4, 0.4), (3.45, 3.1, 3.3), rot_matrix(0, 14, 0)), 0.0),
           ("add", K.ell((0, -0.5, -1.4), (3.35, 2.75, 2.1)), 0.8),
           ("add", K.ell((-1.1, 0.5, 3.0), (2.0, 2.0, 1.7)), 0.7),
           ("add", K.ell((2.0, 1.5, 1.7), (1.6, 1.6, 1.6)), 0.6),
           ("add", K.ell((-2.0, 1.9, 0.3), (1.6, 1.5, 1.8)), 0.6),
           ("add", K.ell((0.7, 2.4, -0.4), (1.9, 1.3, 1.6)), 0.6)]
    # dents with a lip above them, as on a potato; three have sprouted
    dents = [((1.4, -1.0, 4.4), 0), ((-2.6, 0.2, 3.4), 1.0), ((0.9, 1.4, 3.6), 0), ((3.8, 1.0, 1.8), 0), ((2.6, 2.6, 1.6), 0.8), ((-0.9, 3.4, 1.4), 0.7),
             ((-2.7, 3.0, -0.6), 0), ((0.9, 3.7, -1.2), 0), ((-3.5, 1.4, 1.4), 0), ((-0.5, -1.9, 3.0), 0)]
    f.apply_ops(ops)
    ops = []
    for q, sprout in dents:
        d = K.R @ _n(A(q))
        p = f.surface_point(K.p((0, 0.3, 0.3)), d, 6.0)
        if p is None:
            continue
        u, v, w = frame(d)
        M = np.stack([u, v, w], 1)
        tilt = 0.9 * math.sin(7.0 * q[0] + 3.0 * q[1])  # every dent lies at its own angle
        u, v = u * math.cos(tilt) + v * math.sin(tilt), v * math.cos(tilt) - u * math.sin(tilt)
        M = np.stack([u, v, w], 1)
        ops.append(("sub", Ellipsoid(p + w * 0.1, (0.5, 0.42, 0.36), M), 0.35))
        if sprout:  # a fat curled shoot with two leaves opening
            tip = p + w * 0.85 * sprout + u * 0.3
            ops.append(("add", _limb([p - w * 0.3, p + w * 0.42 * sprout - u * 0.12, tip], [pick(0.58, 0.65), pick(0.46, 0.55), pick(0.42, 0.5)]), 0.1))
            for e in (-1, 1):
                d = _n(u * e + w * 0.55)
                nr = _n(w - d * float(w @ d))
                ops.append(("add", Ellipsoid(tip + d * 0.62, (0.78, 0.46, pick(0.31, 0.46)), np.stack([d, np.cross(nr, d), nr], 1)), 0.06))
    if not config.FDM:  # warty skin over the crown and the nape
        rng = np.random.default_rng(12)
        for _ in range(46):
            d = _n(rng.normal(size=3) + A([0, 0.5, 0.5]))
            if d[1] < 0.05 and d[2] < 0.72:
                continue
            p = f.surface_point(K.p((0, 0.3, 0.3)), K.R @ d, 6.0)
            if p is not None:
                r = rng.uniform(0.14, 0.3)
                ops.append(("sub", Sphere(p + K.R @ d * r * 0.5, r), 0.12) if rng.uniform() < 0.6 else ("add", Sphere(p - K.R @ d * r * 0.4, r + 0.06), 0.15))
    # eyes: the left one pops, the right one squints
    for s in (-1, 1):
        big = s > 0
        e = A([s * 1.35, -2.55, 0.55 + (0.12 if big else 0)])
        r = 0.98 if big else 0.82
        ops += [("sub", K.ell(e + A([0, -0.55, 0]), (1.2, 0.8, 1.05 if big else 0.8)), 0.2),
                ("add", K.sphere(e, r), 0.03),
                ("sub", K.sphere(e + A([0.05, -r - 0.03, -0.12]), pick(0.32, 0.36)), 0.03)]
        up, lo = (0.92, 0.88) if big else (0.42, 0.42)  # lids
        a, b = pick(0.3, 0.42), pick(0.36, 0.46)
        ops += [tube([e + A([-1.12, 0.05, 0.05]), e + A([-0.5, -0.78, up]), e + A([0.5, -0.78, up]), e + A([1.12, 0.05, 0.05])], [a, b, b, a], 0.08),
                tube([e + A([-1.12, 0.05, -0.05]), e + A([-0.45, -0.8, -lo]), e + A([0.45, -0.8, -lo]), e + A([1.12, 0.05, -0.05])], [a, b, b, a], 0.12)]
        z = 1.75 if big else 1.05
        ops.append(tube([(s * 0.35, -3.05, z - (0.15 if big else 0.35)), (s * 1.2, -3.15, z + 0.3), (s * 2.2, -2.5, z + 0.1), (s * 2.85, -1.6, z - 0.6)], [0.5, 0.62, 0.55, 0.38], 0.2))
        if not config.FDM:  # crow's feet
            for i in (-1, 0, 1):
                ops.append(("sub", _limb([K.p((s * 2.7, -1.75, 0.45 + 0.3 * i)), K.p((s * 3.25, -0.95, 0.5 + 0.6 * i))], [0.13, 0.09]), 0.1))
        # jug ears
        M = rot_matrix(0, s * 14, s * 32)
        ops += [("add", K.ell((s * 3.75, -0.1, 0.0), (pick(1.0, 1.1), pick(0.6, 0.8), pick(1.35, 1.45)), M), 0.2), ("sub", K.ell((s * 3.95, -0.62, 0.05), (pick(0.62, 0.5), pick(0.45, 0.35), pick(0.9, 0.75)), M), 0.15)]
    # nose
    ops += [("add", K.ell((0, -3.05, 0.0), (0.6, 0.7, 1.0)), 0.25), ("add", K.ell((0.05, -3.85, -0.6), (1.0, 0.85, 0.75)), 0.2)]
    for s in (-1, 1):
        ops += [("add", K.ell((s * 0.85, -3.45, -0.75), (0.52, 0.55, 0.45)), 0.15),
                ("sub", K.ell((s * 0.48, -3.95, -1.2), (0.24, 0.3, 0.3)), 0.08)]
    # crooked grin: open wider and pulled up higher on its left
    X = A([-2.35, -1.25, 0.1, 1.45, 2.7])
    Yf = A([-2.35, -3.0, -3.3, -3.0, -1.95])
    Zc = A([-1.35, -1.95, -2.2, -1.85, -0.75])
    H = A([0.12, 0.5, 0.75, 0.85, 0.2])
    line = lambda dz, dy: [(x, y + dy, z + h * dz) for x, y, z, h in zip(X, Yf, Zc, H)]  # noqa: E731
    ops += [("add", _limb([K.p(q) for q in line(0, 0.35)], [0.9, 1.15, 1.3, 1.25, 0.8], 6), 0.35),  # muzzle
            ("sub", _limb([K.p(q) for q in line(0, -0.45)], [0.25, 0.62, 0.82, 0.88, 0.3], 6), 0.06),
            ("add", _limb([K.p((0.2, -2.3, -2.6)), K.p((0.3, -3.35, -2.5)), K.p((0.4, -3.8, -2.7))], [0.75, 0.68, 0.55], 5), 0.03)]  # tongue
    lip = [pick(0.32, 0.44), pick(0.38, 0.46), pick(0.4, 0.48), pick(0.38, 0.46), pick(0.32, 0.44)]
    ops += [tube(line(1.18, -0.62), lip, 0.1), tube(line(-1.22, -0.55), lip, 0.1)]
    for x, top, w, h in ((-1.25, 1, 0.36, 0.5), (-0.25, 1, 0.42, 0.62), (0.75, 1, 0.42, 0.55), (1.5, 1, 0.38, 0.5), (-0.75, 0, 0.36, 0.48), (1.75, 0, 0.38, 0.55)):
        if config.FDM and x in (-1.25, 0.75, -0.75):  # three stout teeth in FDM
            continue
        y, z, g = (float(np.interp(x, X, q)) for q in (Yf, Zc, H))
        ops.append(("add", K.box((x, y - 0.62, z + (g * 0.95 - h * 0.45) * (1 if top else -1)), (pick(w, 0.5), pick(0.36, 0.55), h), 0.14, rot_matrix(0, 6 * x, 14 * x)), 0.03))
    for s, x, z in ((-1, 2.75, -1.1), (1, 3.0, -0.45)):  # cheeks bunched by the grin, with a fold
        ops.append(("add", K.ell((s * (x - 0.45), -2.0, z + 0.45), (0.85, 0.8, 0.7)), 0.3))
        ops.append(tube([(s * 1.45, -3.0, -0.75), (s * (x - 0.1), -2.35, z - 0.05), (s * (x + 0.1), -1.75, z - 1.0)], [0.22, 0.33, 0.24], 0.18))
    # wart and chin stubble
    ops += [("add", K.sphere((-1.9, -2.85, -0.45), 0.3), 0.08)]
    f.apply_ops(ops)
    q = f.surface_point(K.p((0, 0.3, 0.3)), UP, 8.0)
    HEAD_TOP = float(q[2])


# ------------------------------------------------------------------ bottle and staff
def _bottle(f):
    pick = config.fdm_pick
    d = _n(A([0.55, -0.30, 0.62]))  # from the foot of the bottle to its mouth, tipped by the swing
    nk = CORD + A([0.25, -0.35, -4.6])  # cord round the neck
    B = Local(nk, np.stack(frame(d), 1))
    r = pick(0.42, 0.55)
    f.add(_limb([CORD + UP * 1.7 + A([0.2, 0.2, 0]), CORD, CORD - UP * 2.2 + A([0.05, -0.05, 0]), nk + UP * 0.75], [r] * 4, 4), k=0.05)
    f.add(_limb([CORD + UP * 1.5, CORD + A([0.6, -0.5, 2.3]), CORD + A([1.0, -0.9, 1.3])], [r, r, pick(0.45, 0.56)], 5), k=0.05)  # loose end
    prof = [(-4.55, 1.35), (-3.9, 1.85), (-2.9, 2.05), (-1.9, 1.75), (-1.0, 0.95), (-0.1, 0.68), (0.7, 0.72), (1.15, 1.05)]
    zs, rs = zip(*prof)
    P = PchipInterpolator(zs, rs)

    def pot(X, Y, Z):
        q = (X - nk[0], Y - nk[1], Z - nk[2])
        a, b, w = (B.R[0, i] * q[0] + B.R[1, i] * q[1] + B.R[2, i] * q[2] for i in range(3))
        R = P(np.clip(w, zs[0], zs[-1]))
        th = np.arctan2(b, a)
        on = np.clip((-1.5 - w) / 0.3, 0, 1) * np.clip((w + 4.3) / 0.3, 0, 1)  # netted belly
        net = np.maximum(np.exp(-(np.sin(3 * th + 1.4 * w) / 0.3) ** 2), np.exp(-(np.sin(3 * th - 1.4 * w) / 0.3) ** 2))
        band = pick(0.17, 0.0) * on * net + 0.1 * np.exp(-((w + 1.3) / 0.14) ** 2)  # and a turned ring over it
        g = (np.sqrt(a * a + b * b) - R - band) * 0.75
        return smax(g, np.maximum(zs[0] - w, w - zs[-1]), 0.25)
    f.add(Func(pot, nk - 5.6, nk + 5.6), k=0.03)
    f.sub(B.cone((0, 0, 0.75), (0, 0, 1.6), 0.45, 0.62), k=0.06)
    f.add(Torus(nk, d, 0.82, pick(0.36, 0.5)), k=0.04)
    f.add(Torus(nk - d * 0.5, d, 0.92, pick(0.34, 0.5)), k=0.04)
    # the oil: over the lip, down in a rope and out in a slick
    p = B.p((0, 0, 1.0))
    o = _n(A([d[0], d[1], 0]))
    t = p + o * 0.95 - UP * 0.35
    foot = A([t[0] + 0.25, t[1] + 0.1, 0.4])
    ro = pick(0.42, 0.56)
    f.add(_limb([p - o * 0.2, p + o * 0.5 + UP * 0.05, t, t * 0.8 + foot * 0.2 + o * 0.22, t * 0.5 + foot * 0.5 - o * 0.05, t * 0.22 + foot * 0.78 + o * 0.12, foot], [0.5, 0.5, 0.46, ro + 0.1, ro, ro + 0.08, 0.75], 5), k=0.12)
    f.add(Sphere(t * 0.6 + foot * 0.4, ro + 0.16), k=0.25)
    for x, y, rx, ry in ((0, 0.2, 1.9, 1.35), (1.5, 0.7, 1.3, 0.9), (-1.6, 0.8, 1.2, 0.85), (2.9, 0.4, 0.7, 0.5)):
        f.add(Ellipsoid(A([foot[0] + x, foot[1] + y, 0.5]), (rx, ry, 0.45)), k=0.3)
    f.add(Torus(A([foot[0], foot[1], 0.95]), UP, 1.0, 0.24), k=0.2)
    n = pick(7, 5)
    for i in range(n):  # crown of the splash
        o = A([math.cos(2 * math.pi * i / n + 0.4), math.sin(2 * math.pi * i / n + 0.4), 0])
        c = A([foot[0], foot[1], 0.0])
        f.add(_limb([c + o * 0.85 + UP * 0.6, c + o * 1.15 + UP * 1.15, c + o * 1.4 + UP * (1.4 + 0.3 * (i % 2))], [0.55, 0.46, pick(0.36, 0.52)]), k=0.3)


def _staff(f):
    pick = config.fdm_pick
    P = list(STAFF)
    f.add(_limb(P, [0.62, 0.56, 0.55, 0.66, 0.72], 8), k=0.05)
    e = P[-1]
    f.add(Sphere(e, 0.95), k=0.3)
    f.add(_limb([e, e + A([-0.9, -0.2, 1.0]), e + A([-2.0, -0.3, 0.8]), e + A([-2.5, -0.4, -0.2])], [0.7, 0.62, 0.55, pick(0.42, 0.54)], 6), k=0.2)
    for z, a in ((3.2, 0.6), (7.3, 2.6), (14.3, 5.2)):  # knots and a trimmed twig
        q = A([np.interp(z, [p[2] for p in P], [p[i] for p in P]) for i in range(3)])
        o = A([math.cos(a), math.sin(a), 0.35])
        f.add(Sphere(q + o * 0.35, 0.52), k=0.2)
        f.add(Cone(q, q + _n(o) * 1.25, 0.5, pick(0.4, 0.54)), k=0.15)


# ------------------------------------------------------------------ the pass
def _ground(R, seed):
    """Worn paving slabs across the front, turf and earth behind."""
    fine, mid = Noise2(0.55, seed + 2), Noise2(2.6, seed + 3)

    def fn(X, Y, Z):
        X2, Y2 = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
        w = mid(X2, Y2)
        pav = 0.12 + 1.35 * _voronoi_height(X2 + 0.3 * w, Y2, 4.2, seed, joint=0.6)
        ear = 0.42 + 0.22 * w + 0.12 * fine(X2, Y2)
        m = np.clip((Y2 - 1.5 + 0.9 * w + 0.12 * X2) / 0.7, 0, 1)
        h = pav * (1 - m) + ear * m + 0.05 * fine(X2, Y2)
        q = np.clip((R - 0.25 - np.sqrt(X2 * X2 + Y2 * Y2)) / 0.9, 0, 1)
        return (Z - 0.05 - h * q) * 0.7
    return Func(fn, (-R, -R, -0.7), (R, R, 1.8))


def _marker(f, seed):
    """Crooked marker stone of the pass: chipped, carved, with moss on its head."""
    pick = config.fdm_pick
    M = Local((-8.2, 4.6, 0.2), rot_matrix(3, -8, -14))
    nz = Noise3(1.3, seed + 5)
    b = Box(M.p((0, 0, 4.3)), (1.75, 1.2, 4.7), 0.35, M.R)
    f.add(Func(lambda X, Y, Z: smax(b(X, Y, Z) + 0.12 * nz(X, Y, Z), Ellipsoid(M.p((0, 0, 2.0)), (3.0, 3.0, 7.1), M.R)(X, Y, Z), 0.3), *b.bbox()), k=0.1)
    for p, e, r in (((1.8, -1.2, 7.3), (0.7, 0.6, 0.9), 40), ((-1.8, -1.1, 3.2), (0.45, 0.5, 1.1), 45), ((1.8, 1.2, 4.0), (0.5, 0.5, 1.3), 45)):
        f.sub(Box(M.p(p), e, 0.05, M.R @ rot_matrix(0, 12, r)), k=0.05)
    f.sub(Box(M.p((0, -1.35, 4.3)), (1.15, 0.36, 2.9), 0.12, M.R), k=0.06)
    r = pick(0.15, 0.24)
    for z, strokes in ((6.0, (((-0.75, 0.45), (0.75, 0.55)), ((0, 0.9), (0, -0.8)), ((-0.65, -0.75), (0.65, -0.75)))),
                       (3.9, (((-0.75, 0.6), (0.75, 0.6)), ((-0.1, 0.6), (-0.7, -0.7)), ((0.1, 0.1), (0.75, -0.7)))),
                       (2.2, (((-0.7, 0.35), (0.7, 0.45)), ((0, 0.45), (0, -0.55))))):
        for (x0, z0), (x1, z1) in strokes:
            f.sub(_limb([M.p((x0, -1.0, z + z0)), M.p((x1, -1.0, z + z1))], [r, r * 0.9]), k=0.03)
    for x, y, z, q in ((-0.7, 0.2, 8.75, 0.8), (0.4, 0.4, 8.9, 0.7), (-1.5, 0.3, 7.9, 0.6), (-0.9, 0.9, 8.3, 0.7), (1.0, 0.8, 0.7, 0.9), (-1.4, -0.9, 0.7, 0.7)):
        n2 = Noise3(0.45, seed + 6)
        e = Ellipsoid(M.p((x, y, z)), (q, q, 0.45), M.R)
        f.add(Func(lambda X, Y, Z, e=e, n2=n2: e(X, Y, Z) + 0.1 * n2(X, Y, Z), *e.bbox()), k=0.15)


def _lantern(f):
    """Paper lantern, dropped and rolled on its side, one panel burst."""
    pick = config.fdm_pick
    L = Local((3.7, -8.0, 2.05), rot_matrix(0, -80, -20))

    def body(X, Y, Z):
        q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
        x, y, z = (L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2] for i in range(3))
        r = np.sqrt(x * x + y * y)
        rib = pick(0.11, 0.12) * (0.5 + 0.5 * np.cos(2 * math.pi * z / pick(0.62, 1.05)))
        return smax((r - 2.05 * np.sqrt(np.clip(1 - (z / 2.2) ** 2, 0.05, 1)) + rib) * 0.8, np.abs(z) - 1.95, 0.1)
    f.add(Func(body, L.c - 3, L.c + 3), k=0.05)
    f.sub(L.ell((1.75, -0.5, 0.3), (0.95, 0.7, 0.85), rot_matrix(0, 0, 20)), k=0.05)  # burst panel (the top one)
    for s in (-1, 1):  # lacquered rims
        f.add(Func(lambda X, Y, Z, s=s: smax(np.sqrt((X - L.p((0, 0, s * 2.1))[0]) ** 2 + (Y - L.p((0, 0, s * 2.1))[1]) ** 2 + (Z - L.p((0, 0, s * 2.1))[2]) ** 2) - 1.12,
                                           np.abs((X - L.c[0]) * L.R[0, 2] + (Y - L.c[1]) * L.R[1, 2] + (Z - L.c[2]) * L.R[2, 2] - s * 2.1) - pick(0.33, 0.5), 0.08),
                   L.p((0, 0, s * 2.1)) - 1.5, L.p((0, 0, s * 2.1)) + 1.5), k=0.04)
    f.sub(L.ell((0, 0, -2.6), (0.75, 0.75, 0.6)), k=0.05)  # open mouth of the lantern
    r = config.r_haft(0.45)
    a = L.p((0, 0, 2.2))
    f.add(_limb([a, A([a[0] - 0.7, a[1] + 0.7, 1.15]), A([a[0] - 1.1, a[1] + 1.8, 0.85]), A([a[0] - 1.0, a[1] + 3.2, 0.9])], [r, r, r, r]), k=0.06)


def _hat(f):
    """The traveller's sedge hat, lying behind the boulder."""
    pick = config.fdm_pick
    c = A([1.0, 9.1, 0.75])
    R = np.stack(frame(_n(A([0.1, 0.42, 0.9]))), 1)
    n = pick(20, 12)

    def fn(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        a, b, w = (R[0, i] * q[0] + R[1, i] * q[1] + R[2, i] * q[2] for i in range(3))
        r = np.sqrt(a * a + b * b)
        th = np.arctan2(b, a)
        top = 1.75 - 0.6 * r
        rib = pick(0.09, 0.1) * np.sin(n * th) * np.clip((r - 0.7) / 0.8, 0, 1)
        ring = pick(0.08, 0.0) * np.cos(r * 2 * math.pi / 0.72)
        return smax(smax((w - top - rib - ring) * 0.75, r - 2.95, 0.15), -(w + 1.2), 0.1)
    f.add(Func(fn, c - 3.4, c + 3.4), k=0.04)
    f.add(Torus(c + R @ A([0, 0, 0.05]), R[:, 2], 2.8, pick(0.36, 0.5)), k=0.05)
    f.add(Sphere(c + R @ A([0, 0, 1.75]), 0.42), k=0.1)


def _props(f, rng):
    pick = config.fdm_pick
    # ---- straw sandal that came off in the rush, tipped against the slab
    S = Local((-0.2, -9.6, 1.0), rot_matrix(12, 8, 70))
    f.add(Func(lambda X, Y, Z: smax(S.ell((0, 0, 0), (1.15, 2.05, 6.0))(X, Y, Z), S.box((0, 0, 0), (3, 3, 0.34), 0.05)(X, Y, Z), 0.15), S.c - 2.4, S.c + 2.4), k=0.05)
    for y in np.linspace(-1.5, 1.5, pick(8, 4)):  # plaited straw
        w = 1.05 * math.sqrt(max(1 - (y / 2.05) ** 2, 0.05))
        f.add(_limb([S.p((-w, y, 0.25)), S.p((0, y + 0.12, 0.34)), S.p((w, y, 0.25))], [pick(0.17, 0.25)] * 3), k=0.05)
    for s in (-1, 1):
        f.add(_limb([S.p((0, -1.3, 0.3)), S.p((s * 0.65, -0.3, 0.95)), S.p((s * 0.95, 0.9, 0.3))], [pick(0.31, 0.5)] * 3), k=0.05)
    # ---- mountain grass and ferns behind
    for x, y, n, h0 in ((7.6, 4.9, 13, 6.4), (5.9, 8.2, 8, 3.8), (-4.2, 8.9, 9, 4.8), (9.2, 0.2, 8, 3.6), (-9.6, -0.8, 7, 3.0)):
        n = pick(n, int(n * 0.6))
        for i in range(n):
            a = 2 * math.pi * i / n * 2 + rng.uniform(-0.3, 0.3)
            o = A([math.cos(a), math.sin(a), 0])
            inner = i % 2
            h = h0 * (1.0 if inner else 0.6) * rng.uniform(0.8, 1.0)
            p = A([x, y, 0.2]) + o * (0.35 if inner else 0.95)
            lean = pick(0.32, 0.22) if inner else pick(0.62, 0.45)
            f.add(_limb([p, p + o * 0.25 * lean * h + A([0, 0, h * 0.5]), p + o * lean * h * 0.65 + A([0, 0, h * 0.85]), p + o * lean * h * 1.15 + A([0, 0, h * pick(0.86, 0.95)])],
                        [pick(0.4, 0.55), pick(0.36, 0.53), pick(0.32, 0.5), pick(0.29, 0.5)], 5), k=0.03)


def _open(f, r):
    """Pare off fins and slivers that a ball of radius r does not fit into; everything thicker keeps its surface."""
    if config.QUALITY == "draft":
        return
    core = distance_transform_edt(f.d < 0, sampling=f.h) >= r
    d = distance_transform_edt(~core, sampling=f.h) - r
    f.d = np.maximum(f.d, gaussian_filter(d.astype(np.float32), 1.1) - 0.17).astype(np.float32)


def build(seed=3131):
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    f = Field((-R, -R, -0.7), (R, R, 23.0), config.vox(0.088))
    g = Field((-R, -R, -0.7), (R, R, 11.0), f.h)
    # ---- the pass
    g.add(_ground(R_top, seed))
    g.add(_rock((0.8, 2.6, 0.9), (6.6, 6.0, ROCK_TOP - 0.9), 1828, 18), k=0.1)
    g.add(_rock((-3.0, -0.6, 0.9), (3.6, 3.7, ROCK_TOP - 1.0), 1833, 14), k=0.1)
    for i, (x, y, r) in enumerate(((7.4, 1.6, 1.7), (-7.0, 0.9, 1.2), (8.9, -2.2, 1.0), (-1.6, 10.3, 0.9), (-10.4, 1.4, 0.8))):
        g.add(_rock((x, y, 0.3), (r, r * 0.85, r * 0.7), seed + 10 + i, 10), k=0.06)
    _marker(g, seed)
    _lantern(g)
    _hat(g)
    _props(g, rng)
    # ---- the oil-presser
    _body(f)
    _straw(f, rng)
    _collar(f)
    arms = _arms(f)
    _head(f)
    _staff(f)
    _bottle(f)
    zs = [p[2] for p in STAFF]
    wr = arms[1][2]
    at = A([np.interp(wr[2], zs, [p[i] for p in STAFF]) for i in range(3)])
    _grip(f, wr, STAFF[3] - STAFF[2], at, 0.56, 1)
    _grip(f, arms[-1][2], A([0.0, -0.05, 1.0]), CORD, 0.42, -1)
    sl = (slice(None), slice(None), slice(0, g.d.shape[2]))
    f.d[sl] = -smax(-f.d[sl], -g.d, 0.08)
    _open(f, config.fdm_pick(0.25, 0.42))
    f.d = gaussian_filter(np.clip(f.d, -0.8, 0.8), 0.6) - np.float32(config.fdm_pick(0.0, 0.03))  # evens out ragged creases
    # ---- trim to the base
    X, Y, Z = f.grid()
    q = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = smax(f.d, q - (R_top - 0.12 + (R - R_top) * np.clip((Z - 0.4) / 2.0, 0, 1)), 0.12).astype(np.float32)
    f.fill_voids()
    m = bevel_base(META["diam"]) + f.to_manifold().translate((0, 0, H))
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-5:])
        m = max(parts, key=lambda p: p.volume())
    return m.simplify(config.vox(0.006))


def measure_height(m):
    """Crown of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/abura_sumashi.py",
#  "items": [
#   {"id": "detail:abura_sumashi", "name": "Abura-sumashi", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.9, "preview": "dnd-minis/previews/detail/abura_sumashi.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["mountain"],
#     "features": ["boulder", "crooked grin", "dropped lantern", "dropped straw hat", "lost sandal", "pot belly", "potato head", "pouring oil", "sprouting eyes", "stone pass marker"],
#     "gear": ["gnarled staff", "oil bottle", "straw raincoat", "straw sandals", "straw skirt"],
#     "origin": ["japanese"],
#     "pose": ["leaning off a boulder on a staff, dangling a stolen bottle of lamp oil"],
#     "race": ["abura-sumashi"],
#     "role": ["thief"],
#     "weapons": ["staff"]}}
#  ]}
# ///

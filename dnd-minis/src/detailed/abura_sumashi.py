"""Abura-sumashi, Small, 25 mm base: the oil-presser of Japanese folklore (Kumamoto), said to be the ghost of an oil thief.
On the Kusazumi pass an old woman told her grandchild that a thing with an oil bottle used to come out here. "It still does!"
said a voice, and out it came.

Second detail pass, sculpted from scratch. The first figure stood stiffly in the middle of an empty base; this one shows the
moment it answers:
- Abura-sumashi: stepping down off a roadside boulder, leaning on a gnarled staff, the stolen oil bottle swinging from its
  raised fist and slopping oil on the path. A huge potato head with sprouting eyes, goggling eyes under knotted brows, a
  bulbous nose and a wide gap-toothed grin. A straw raincoat of layered bundles flares behind it, over a pot belly and a straw skirt.
- Base: the paved pass road, with a crooked marker stone, and what the travellers dropped when they ran: a paper lantern and
  a straw sandal.
In FDM the straw, fingers and grass are fewer and thicker, and the finest wrinkles, ribs and carving are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.ndimage import distance_transform_edt, gaussian_filter

from detailkit import config
from detailkit.bases import _voronoi_height, base_dims, bevel_base
from detailkit.sdf import Box, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.tengu import Sheet, _fist, _rock

META = {"name": "Abura-sumashi", "diam": 25.0, "size": "S", "height": 19.6, "color": (176, 150, 100)}
TAGS = {"category": "monster", "race": "abura-sumashi", "creature_type": "fey", "role": "thief",
        "weapons": ["staff"], "gear": ["straw raincoat", "straw skirt", "oil bottle", "gnarled staff"], "armor": "none",
        "features": ["potato head", "sprouting eyes", "gap-toothed grin", "pot belly", "pouring oil", "stone pass marker",
                     "dropped lantern", "lost sandal"],
        "pose": "stepping down off a boulder, leaning on a staff, swinging a stolen bottle of lamp oil"}
HEAD_TOP = None
A = np.array
HEAD = Local((0.0, -2.0, 15.7), rot_matrix(7, -5, 9))
STAFF = (A([-6.7, -5.2, 0.2]), A([-6.0, -3.0, 18.6]))
HAND_R = STAFF[0] + (STAFF[1] - STAFF[0]) * 0.62
HAND_L = A([6.1, -3.7, 14.9])
BOTTLE = Local((6.2, -3.7, 9.0), rot_matrix(24, 10, 0))
CAPE0, CAPE1 = A([0, 0.1, 13.3]), A([0, 2.6, 5.4])  # axis of the raincoat, neck to hem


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
    c = A([0, 0.9, 8.1])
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
    # ---- rope tie of the raincoat, knotted on the breast
    kn = A([0.1, -3.1, 11.0])
    for s in (-1, 1):
        f.add(_limb([A([s * 2.9, -0.6, 12.4]), A([s * 1.6, -2.4, 11.7]), kn], [pick(0.36, 0.5)] * 3), k=0.05)
        f.add(_limb([kn, kn + A([s * 0.7, -0.25, -0.5]), kn + A([s * 1.15, -0.15, -1.15])], [0.36, pick(0.34, 0.5), pick(0.4, 0.55)]), k=0.05)
    f.add(Sphere(kn, pick(0.6, 0.7)), k=0.06)


# ------------------------------------------------------------------ body
def _body(f):
    pick = config.fdm_pick
    f.add(Ellipsoid(A([0, 1.3, 8.0]), (2.7, 2.4, 2.0)), k=0.0)
    f.add(Ellipsoid(A([0, 0.0, 9.6]), (2.85, 2.85, 2.3)), k=0.5)  # pot belly
    f.add(Ellipsoid(A([0, 0.0, 12.0]), (2.9, 2.0, 1.7)), k=0.7)
    f.add(_limb([A([0, -0.2, 12.4]), HEAD.p((0, 0.6, -1.6))], [1.5, 1.6]), k=0.4)
    f.sub(Sphere(A([0, -2.95, 9.3]), pick(0.32, 0.36)), k=0.1)  # navel
    # ---- legs: the right braced on the boulder, the left stepping down
    for s, hip, kn, an, yaw in ((-1, A([-1.5, 0.8, 7.2]), A([-3.7, -1.3, 7.0]), A([-3.2, 0.1, 5.0]), -24),
                                (1, A([1.5, 0.3, 7.2]), A([3.0, -3.4, 6.4]), A([2.7, -3.9, 3.1]), 14)):
        f.add(_limb([hip, (hip + kn) / 2, kn], [1.55, 1.45, 1.1]), k=0.3)
        f.add(_limb([kn, (kn + an) / 2 + A([0, 0.25, 0]), an], [1.1, 1.05, 0.72]), k=0.15)
        f.add(Ellipsoid(kn + A([0, -0.45, 0.1]), (0.7, 0.6, 0.65)), k=0.2)  # knobbly knee
        F = Local(an, rot_matrix(0, 0, yaw))
        f.add(F.ell((0, -0.75, -0.42), (0.98, 1.65, 0.62), rot_matrix(12, 0, 0)), k=0.25)
        for j in range(3):
            x = (j - 1) * 0.68
            f.add(_limb([F.p((x * 0.8, -1.7, -0.5)), F.p((x, -2.35, -0.38)), F.p((x * 1.1, -2.8, -0.62))], [0.44, 0.47, 0.42]), k=0.06)
        for q in (0.5, 0.78):  # straw bindings of the shin
            f.add(Torus(kn + (an - kn) * q + A([0, 0.22, 0]) * (1 - q) * 2, an - kn, 1.06 - 0.32 * (q - 0.5) / 0.28 * 0.8, pick(0.24, 0.36)), k=0.05)
    # ---- arms
    for s, sh, el, hd in ((-1, A([-2.6, -0.4, 12.4]), A([-5.4, 0.0, 10.4]), HAND_R), (1, A([2.6, -0.4, 12.5]), A([5.7, -1.4, 11.6]), HAND_L)):
        d = _n(hd - el)
        wr = hd - d * 0.95
        f.add(_limb([sh, (sh + el) / 2 + A([0, 0, 0.2]), el], [1.25, 1.1, 0.88]), k=0.35)
        f.add(_limb([el, (el + wr) / 2 + A([s * 0.1, 0.15, 0]), wr], [0.88, 1.0, 0.62]), k=0.12)
        n = pick(11, 7)
        x = _n(np.cross(el - sh, (0, 0, 1.0)))
        y = np.cross(_n(el - sh), x)
        for i in range(n):  # short straw sleeve over the shoulder
            a = 2 * math.pi * i / n
            o = x * math.cos(a) + y * math.sin(a)
            f.add(_limb([sh + o * 1.0, sh * 0.6 + el * 0.4 + o * 1.4, sh * 0.25 + el * 0.75 + o * 1.45], [0.4, pick(0.4, 0.56), pick(0.29, 0.5)], 4), k=0.05)
    _fist(f, HAND_R, STAFF[1] - STAFF[0], A([-0.4, 1.0, 0]), config.r_haft(0.5), 1)
    _fist(f, HAND_L, A([1.0, 0.25, 0.1]), A([0.1, 0.8, 0.5]), 0.36, 1)


def _head(f, rng, seed):
    L, pick = HEAD, config.fdm_pick
    nz, fine = Noise3(2.1, seed), Noise3(0.7, seed + 1)
    lumps = [L.ell((0, 0.2, 0.2), (3.35, 3.0, 2.9)), L.ell((0.7, 0.5, 2.5), (2.4, 2.4, 2.0)), L.ell((0, -0.5, -1.4), (3.0, 2.4, 1.7)),
             L.ell((-2.2, 0.9, 1.7), (1.5, 1.6, 1.4)), L.ell((2.5, 1.5, 0.4), (1.5, 1.5, 1.6)), L.ell((-0.9, 2.5, 0.3), (1.7, 1.3, 1.6)), L.ell((1.0, 2.2, 2.2), (1.5, 1.4, 1.4))]
    g = Field(L.c - 5.5, L.c + 5.5, f.h)
    for i, p in enumerate(lumps):
        g.add(p, k=0.45 if i else 0.0)
    X, Y, Z = g.grid()
    g.d = (g.d + 0.24 * nz(X, Y, Z) + 0.035 * fine(X, Y, Z)).astype(np.float32)
    f.add(Func(lambda X, Y, Z: g.sample(np.stack([q.ravel() for q in np.broadcast_arrays(X, Y, Z)], 1)).reshape(np.broadcast_shapes(X.shape, Y.shape, Z.shape)), L.c - 4.9, L.c + 4.9), k=0.3)

    def at(x, z, off=0.0, d=(0, -1.0, 0)):
        """Point of the bare head in front of local (x, z), moved outward by off."""
        p = g.surface_point(L.p((x, 0, z)), L.R @ A(d, float), 5.0)
        return p + L.R @ _n(L.R.T @ (p - L.c)) * off

    def line(pts, rs, k, op="add", n=5):
        getattr(f, op)(_limb([at(*p) for p in pts], rs, n), k=k)
    for j in range(pick(3, 2)):  # furrows of the forehead
        z = 1.95 + pick(0.5, 0.65) * j
        line([(x * (1.7 - 0.25 * j), z + 0.22 * math.cos(3 * x) + 0.1 * x, 0.0) for x in np.linspace(-1, 1, 7)], [0.1] + [pick(0.2, 0.26)] * 5 + [0.1], 0.14)
    for s in (-1, 1):
        up = 0.25 if s > 0 else 0.0  # one brow cocked
        f.sub(Ellipsoid(at(s * 1.2, 0.55, 0.0), (0.98, 0.5, 0.85), L.R), k=0.2)
        e = at(s * 1.2, 0.52, -0.5)
        f.add(Ellipsoid(e, (0.86, 0.8, 0.8), L.R), k=0.03)  # goggling eye
        fwd = L.R @ A([-s * 0.12, -1.0, -0.22])
        if config.FDM:
            f.sub(Sphere(e + _n(fwd) * 0.95, 0.4), k=0.06)
        else:
            f.sub(Torus(e + _n(fwd) * 0.7, fwd, 0.4, 0.075), k=0.03)
            f.sub(Sphere(e + _n(fwd) * 0.86, 0.17), k=0.03)
        line([(s * 0.35, 1.0 + up * 0.4, 0.22), (s * 1.0, 1.5 + up, 0.38), (s * 1.85, 1.35 + up, 0.28), (s * 2.35, 0.75 + up, 0.05)], [pick(0.4, 0.46), pick(0.42, 0.48), 0.36, 0.25], 0.08)
        line([(s * 0.5, 0.0, 0.05), (s * 1.2, -0.26, 0.16), (s * 1.95, 0.05, 0.02)], [0.2, pick(0.28, 0.33), 0.2], 0.07)  # eye bag
        f.add(Ellipsoid(at(s * 2.05, -0.75, -0.25), (0.9, 0.75, 0.7), L.R), k=0.2)  # cheek pushed up by the grin
        f.add(L.ell((s * 3.3, 0.3, 0.0), (0.4, 0.75, 0.95), rot_matrix(0, s * 10, s * 28)), k=0.15)  # ear
        f.sub(L.ell((s * 3.68, 0.05, 0.05), (0.26, 0.36, 0.52), rot_matrix(0, s * 10, s * 28)), k=0.12)
    # ---- grin
    m = [(x * 2.15, -1.95 + 0.85 * abs(x) ** 2.2 + 0.1 * x) for x in np.linspace(-1, 1, 9)]
    line([(x, z - 0.62 * (1 - (x / 2.5) ** 2), 0.05) for x, z in m], [0.2] + [pick(0.36, 0.4)] * 7 + [0.2], 0.12)  # lower lip
    line([(x, z, pick(0.12, 0.15)) for x, z in m], [pick(0.5, 0.52) * (1 - 0.75 * (x / 2.3) ** 4) for x, _ in m], 0.06, "sub")
    for x, u, h, w in ((-1.45, 1, 0.3, 0.27), (-0.8, 1, 0.4, 0.31), (0.05, 1, 0.34, 0.33), (1.15, 1, 0.42, 0.32), (-0.4, -1, 0.3, 0.28), (0.65, -1, 0.42, 0.3), (1.6, -1, 0.26, 0.26)):
        if config.FDM and u < 0:
            continue
        z = float(np.interp(x, [q[0] for q in m], [q[1] for q in m]))
        f.add(Box(at(x, z + u * 0.3, -0.12), (pick(w, 0.38), 0.34, h), 0.12, L.R @ rot_matrix(0, 6 * math.sin(9 * x), 0)), k=0.03)
    f.add(Ellipsoid(at(0, -2.75, -0.15), (0.75, 0.5, 0.4), L.R), k=0.15)  # chin
    # ---- nose
    n = at(0, -0.45, 0.3)
    f.add(_limb([at(0, 0.8, 0.0), at(0, 0.2, 0.2), n], [0.35, 0.5, 0.8]), k=0.15)
    for s in (-1, 1):
        f.add(Ellipsoid(n + L.R @ A([s * 0.68, 0.22, -0.1]), (0.48, 0.48, 0.42)), k=0.08)
        if not config.FDM:
            f.sub(Sphere(n + L.R @ A([s * 0.36, -0.42, -0.6]), 0.19), k=0.05)
    # ---- potato: eyes in little pits under a brow of skin, some of them sprouting
    for v, spr in (((-0.42, -0.45, 1.0), 1.0), ((0.8, -0.1, 0.95), 0.75), ((0.3, 0.9, 0.75), 0.95), ((-0.9, 0.35, 0.75), 0),
                   ((-0.45, 1.0, 0.05), 0), ((0.95, 0.6, 0.1), 0), ((0.45, 1.0, -0.15), 0), ((-0.3, 0.6, 1.0), 0)):
        v = L.R @ _n(v)
        p = g.surface_point(L.c, v, 5.4)
        if p is None:
            continue
        q = _n(np.cross(v, L.R @ A([0.2, 1.0, 0.3])))
        w = np.cross(v, q)
        w = w if w[2] > 0 else -w
        f.sub(Ellipsoid(p + v * 0.1, (0.78, 0.5, 0.45), np.stack([q, w, v], 1)), k=0.25)
        f.add(_limb([p - q * 0.95 - v * 0.05, p + w * 0.48 + v * 0.08, p + q * 0.95 - v * 0.05], [0.15, pick(0.25, 0.3), 0.15], 5), k=0.12)
        if spr:  # a fat curled shoot with two leaves opening
            tip = p + v * spr * 0.9 + q * 0.35
            f.add(_limb([p - v * 0.3, p + v * spr * 0.45 - q * 0.12, tip], [pick(0.58, 0.65), pick(0.46, 0.55), pick(0.42, 0.5)]), k=0.1)
            for u in (-1, 1):
                d = _n(q * u + v * 0.55)
                c = tip + d * 0.62
                f.add(Ellipsoid(c, (0.78, 0.46, pick(0.31, 0.46)), np.stack([d, np.cross(_n(v - d * float(v @ d)), d), _n(v - d * float(v @ d))], 1)), k=0.06)


# ------------------------------------------------------------------ staff and oil
def _staff(f):
    a, b = STAFF
    r = config.r_haft(0.5)
    d = b - a
    P = [a + d * t + A([0.22 * math.sin(11 * t), 0.2 * math.sin(8 * t + 1), 0]) * (abs(t - 0.62) > 0.08) for t in np.linspace(0, 1, 15)]
    f.add(_limb(P, [r + 0.05 + 0.07 * (i % 2) for i in range(15)], 4), k=0.05)
    f.add(_limb([b, b + A([0.5, -0.3, 0.8]), b + A([1.5, -0.4, 0.9]), b + A([1.9, -0.4, 0.1]), b + A([1.2, -0.3, -0.5])], [r + 0.2, r + 0.22, r + 0.15, r + 0.05, r], 5), k=0.1)
    for t, v in ((0.3, (-0.6, -0.5, 0.35)), (0.48, (0.55, -0.4, 0.4)), (0.83, (-0.7, -0.1, 0.5))):  # knots and stubs of twigs
        p = a + d * t
        f.add(_limb([p, p + A(v) * 1.3], [r + 0.1, config.fdm_pick(0.34, 0.5)]), k=0.18)


def _oil(f):
    B, pick = BOTTLE, config.fdm_pick
    # ---- round-shouldered bottle with a netted belly
    prof = [(-2.6, 1.3), (-2.2, 1.55), (-1.2, 1.72), (0.0, 1.6), (0.9, 1.05), (1.6, 0.62), (2.7, 0.62), (3.2, 1.0)]
    zs, rs = [p[0] for p in prof], [p[1] for p in prof]

    def body(X, Y, Z):
        q = (X - B.c[0], Y - B.c[1], Z - B.c[2])
        x, y, z = (B.R[0, i] * q[0] + B.R[1, i] * q[1] + B.R[2, i] * q[2] for i in range(3))
        r, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        zz = np.linspace(-2.6, 3.2, 60)
        rad = np.interp(z, zz, gaussian_filter(np.interp(zz, zs, rs), 2.5, mode="nearest"))
        on = np.clip((0.75 - z) / 0.3, 0, 1) * np.clip((z + 2.2) / 0.3, 0, 1)
        net = np.maximum(np.exp(-(np.sin(3 * a + 1.5 * z) / 0.3) ** 2), np.exp(-(np.sin(3 * a - 1.5 * z) / 0.3) ** 2))
        g = r - rad - pick(0.17, 0.0) * on * net
        g = smax(g * 0.8, np.abs(z - 0.3) - 2.9, 0.25)
        return smax(g, -np.maximum(r - 0.42, 2.5 - z), 0.08)
    f.add(Func(body, B.c - 4.0, B.c + 4.0), k=0.04)
    # ---- carrying cord: round the neck and up both sides to the fist
    ax = B.R @ A([0, 0, 1.0])
    f.add(Torus(B.p((0, 0, 1.95)), ax, 0.74, pick(0.3, 0.42)), k=0.05)
    for s in (-1, 1):
        f.add(_limb([B.p((s * 0.85, 0.2, 1.95)), B.p((s * 1.15, 0.7, 3.2)), HAND_L + A([s * 0.45, 0.0, -0.6]), HAND_L + A([s * 0.4, 0, 0.1])], [pick(0.33, 0.5)] * 4), k=0.05)
    # ---- oil slopping over the lip in a heavy tongue, and the pool under it
    p = B.p((0.1, -0.35, 2.9))
    P = [p, B.p((0.1, -0.95, 3.3)), A([p[0] - 0.1, p[1] - 1.45, p[2] - 0.7]), A([p[0] - 0.25, p[1] - 1.5, p[2] - 2.1])]
    f.add(_limb(P, [0.4, pick(0.58, 0.62), pick(0.4, 0.55), pick(0.56, 0.62)], 8), k=0.12)
    f.add(_limb([B.p((-0.5, -0.5, 3.0)), B.p((-0.95, -0.95, 2.3)), B.p((-1.2, -1.2, 1.1))], [0.4, pick(0.38, 0.5), pick(0.46, 0.55)], 6), k=0.12)
    P = [A([p[0] - 0.4, p[1] - 1.8, 0.35])]
    c = P[-1] + A([-0.6, 0.5, 0.2])
    for q, r in (((0, 0), 1.7), ((-1.7, 0.5), 1.2), ((1.2, 1.4), 1.2), ((-2.7, -0.4), 0.8), ((0.4, 2.4), 0.8)):
        f.add(Ellipsoid(c + A([q[0], q[1], 0]), (r, r * 0.85, 0.42)), k=0.35)
    f.add(Torus(P[-1] + A([0, 0, 0.42]), (0, 0, 1.0), 1.05, 0.2), k=0.15)  # ripple
    n = pick(7, 5)
    for i in range(n):  # crown of the splash
        o = A([math.cos(2 * math.pi * i / n), math.sin(2 * math.pi * i / n), 0])
        f.add(_limb([P[-1] + o * 0.75 + A([0, 0, 0.2]), P[-1] + o * 1.0 + A([0, 0, 0.8]), P[-1] + o * 1.35 + A([0, 0, 1.15 + 0.35 * (i % 2)])], [0.45, pick(0.36, 0.52), pick(0.36, 0.52)]), k=0.14)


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
    """Crooked marker stone of the pass: chipped, carved, with moss on its head and a stolen offering dish at its foot."""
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
    L = Local((-4.1, -8.2, 2.05), rot_matrix(0, 80, 22))

    def body(X, Y, Z):
        q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
        x, y, z = (L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2] for i in range(3))
        r = np.sqrt(x * x + y * y)
        rib = pick(0.11, 0.12) * (0.5 + 0.5 * np.cos(2 * math.pi * z / pick(0.62, 1.05)))
        return smax((r - 2.05 * np.sqrt(np.clip(1 - (z / 2.2) ** 2, 0.05, 1)) + rib) * 0.8, np.abs(z) - 1.95, 0.1)
    f.add(Func(body, L.c - 3, L.c + 3), k=0.05)
    f.sub(L.ell((-1.75, -0.5, 0.3), (0.95, 0.7, 0.85), rot_matrix(0, 0, 20)), k=0.05)  # burst panel (the top one)
    for s in (-1, 1):  # lacquered rims
        f.add(Func(lambda X, Y, Z, s=s: smax(np.sqrt((X - L.p((0, 0, s * 2.1))[0]) ** 2 + (Y - L.p((0, 0, s * 2.1))[1]) ** 2 + (Z - L.p((0, 0, s * 2.1))[2]) ** 2) - 1.12,
                                           np.abs((X - L.c[0]) * L.R[0, 2] + (Y - L.c[1]) * L.R[1, 2] + (Z - L.c[2]) * L.R[2, 2] - s * 2.1) - pick(0.33, 0.5), 0.08),
                   L.p((0, 0, s * 2.1)) - 1.5, L.p((0, 0, s * 2.1)) + 1.5), k=0.04)
    f.sub(L.ell((0, 0, -2.6), (0.75, 0.75, 0.6)), k=0.05)  # open mouth of the lantern
    r = config.r_haft(0.45)
    a = L.p((0, 0, 2.2))
    f.add(_limb([a, A([a[0] + 0.9, a[1] + 0.7, 1.15]), A([a[0] + 1.6, a[1] + 2.0, 0.85]), A([-1.9, -4.6, 0.9])], [r, r, r, r]), k=0.06)  # bamboo carrying stick


def _props(f, rng):
    pick = config.fdm_pick
    # ---- straw sandal that came off in the rush, tipped against the slab
    S = Local((1.5, -9.2, 1.1), rot_matrix(12, 10, 62))
    f.add(Func(lambda X, Y, Z: smax(S.ell((0, 0, 0), (1.15, 2.05, 6.0))(X, Y, Z), S.box((0, 0, 0), (3, 3, 0.34), 0.05)(X, Y, Z), 0.15), S.c - 2.4, S.c + 2.4), k=0.05)
    for y in np.linspace(-1.5, 1.5, pick(8, 4)):  # plaited straw
        w = 1.05 * math.sqrt(max(1 - (y / 2.05) ** 2, 0.05))
        f.add(_limb([S.p((-w, y, 0.25)), S.p((0, y + 0.12, 0.34)), S.p((w, y, 0.25))], [pick(0.17, 0.25)] * 3), k=0.05)
    for s in (-1, 1):
        f.add(_limb([S.p((0, -1.3, 0.3)), S.p((s * 0.65, -0.3, 0.95)), S.p((s * 0.95, 0.9, 0.3))], [pick(0.31, 0.5)] * 3), k=0.05)
    # ---- mountain grass and ferns behind
    for x, y, n, h0 in ((7.4, 4.9, 13, 6.6), (3.4, 9.0, 9, 4.0), (-4.0, 8.9, 9, 4.8), (9.0, -0.4, 8, 3.6), (-9.2, -0.6, 7, 3.2)):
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
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    f = Field((-R, -R, -0.7), (R, R, 23.0), config.vox(0.088))
    g = Field((-R, -R, -0.7), (R, R, 11.0), f.h)
    # ---- the pass
    g.add(_ground(R_top, seed))
    g.add(_rock((0.0, 3.2, 0.6), (6.6, 5.0, 3.5), seed + 1, 18), k=0.08)
    g.add(_rock((2.7, -4.6, 0.3), (3.0, 3.0, 1.95), seed + 2, 14), k=0.08)
    for i, (x, y, r) in enumerate(((-6.6, 0.4, 1.4), (6.6, 1.8, 1.8), (-0.9, -5.4, 0.9), (0.0, 10.0, 1.2), (9.6, -2.6, 0.9))):
        g.add(_rock((x, y, 0.3), (r, r * 0.85, r * 0.7), seed + 10 + i, 10), k=0.06)
    _marker(g, seed)
    _lantern(g)
    _props(g, rng)
    # ---- the oil-presser
    _body(f)
    _straw(f, rng)
    _head(f, rng, seed)
    _staff(f)
    _oil(f)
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
    HEAD_TOP = float(HEAD.p((0.3, 0.4, 3.9))[2])
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-5:])
        m = max(parts, key=lambda p: p.volume())
    return m.simplify(config.vox(0.006))


def measure_height(m):
    """Crown of the potato head above the base top (its sprouts and the staff excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/abura_sumashi.py",
#  "items": [
#   {"id": "detail:abura_sumashi", "name": "Abura-sumashi", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.6, "preview": "dnd-minis/previews/detail/abura_sumashi.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["mountain"],
#     "features": ["dropped lantern", "gap-toothed grin", "lost sandal", "pot belly", "potato head", "pouring oil", "sprouting eyes", "stone pass marker"],
#     "gear": ["gnarled staff", "oil bottle", "straw raincoat", "straw skirt"],
#     "origin": ["japanese"],
#     "pose": ["stepping down off a boulder, leaning on a staff, swinging a stolen bottle of lamp oil"],
#     "race": ["abura-sumashi"],
#     "role": ["thief"],
#     "weapons": ["staff"]}}
#  ]}
# ///

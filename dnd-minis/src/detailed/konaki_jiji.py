"""Konaki-jiji, Small, 25 mm base: the old man who cries like a baby, from the folklore of Tokushima. A creature with the
body of an infant and the wrinkled face of an old man lies crying by a mountain path; whoever picks it up finds it growing
heavier and heavier, until it is a boulder that crushes them.

Second detail pass, sculpted from scratch. The first figure sat small and alone in the middle of its base; this one shows
the moment the trap closes:
- Konaki-jiji: astride the back of the traveller who took pity on it, one fat arm locked round his throat and the other
  fist in his topknot. A huge bald head with knitted brows, squeezed-shut eyes streaming tears, a bulbous nose, jowls, long
  lobes and a straggling beard bawls over the man's head. It wears a bib (mostly hidden by its arms), tied in a bow at the back.
- The weight: from the feet up it is turning to stone; cracked blocks of rock climb its legs and back to the belly.
- The traveller: driven down on one knee and one hand, jaw clenched, the free hand clutching at the air. Short kimono
  with a sash, tight leggings, wrapped gaiters, straw sandals and a knotted headband.
- Base: a mountain path burst into tilted slabs under the load, with his staff snapped in two, his sedge hat, his gourd
  and his cloth bundle where they fell.
In FDM the fingers and locks are fewer and thicker, and the finest wrinkles, plaiting and cracks are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, both face -Y, x > 0 is their left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.ndimage import distance_transform_edt, gaussian_filter
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.tengu import Sheet, _folded

META = {"name": "Konaki-jiji", "diam": 25.0, "size": "S", "height": 19.2, "color": (206, 170, 150)}
TAGS = {"category": "monster", "race": "konaki-jiji", "creature_type": "fey", "role": "trickster",
        "weapons": [], "gear": ["bib", "furoshiki bundle", "sedge hat", "gourd", "broken staff"], "armor": "none",
        "features": ["infant body", "old man's face", "crying", "grows heavy", "turning to stone", "baby fat creases",
                     "sagging jowls", "crushed traveller"],
        "pose": "clinging to the back of a traveller, wailing, crushing him to his knees as it turns to stone"}
HEAD_TOP = None
A = np.array
HEAD = Local((0.15, -1.35, 16.1), rot_matrix(3, 5, -9))
MAN = Local((-0.5, -6.1, 8.3), rot_matrix(-6, -7, 10), 1.06)
PELVIS = A([0.0, 4.1, 6.5])
CHEST = A([0.0, -1.3, 7.4])
HAND = A([-4.5, -6.0, 0.95])  # planted hand of the traveller
KNEE = A([-2.7, 2.6, 1.5])


# ------------------------------------------------------------------ hands
def _hand(f, wr, d, n, s, spread=0.26, curl=0.0, size=1.0, k=0.05):
    """Open hand from the wrist along d, its back toward n; s = +1 puts the thumb toward cross(n, d)."""
    pick = config.fdm_pick
    d = _n(d)
    n = _n(A(n, float) - d * float(np.dot(n, d)))
    x = np.cross(n, d)
    c = wr + d * 0.85 * size
    f.add(Ellipsoid(c, (0.85 * size, 0.46 * size, 0.95 * size), np.stack([x, n, d], 1)), k=0.15)
    m = pick(4, 3)
    for i in range(m):
        q = i / (m - 1) * 2 - 1
        p0 = c + x * q * 0.6 * size + d * 0.55 * size
        v = _n(d + x * q * spread * 1.6)
        ln = (1.55 - 0.22 * q * q) * size
        P = [p0, p0 + v * ln * 0.5 + n * 0.16 * size, p0 + v * ln - n * curl * size]
        f.add(_limb(P, [pick(0.32, 0.46) * size ** 0.5, pick(0.33, 0.5), pick(0.29, 0.5)], 4), k=k)
    p0 = c + x * s * 0.55 * size - d * 0.3 * size
    P = [p0, p0 + (x * s * 0.75 + d * 0.35) * size, p0 + (x * s * 1.0 + d * 1.0 - n * curl * 0.6) * size]
    f.add(_limb(P, [pick(0.36, 0.5), pick(0.34, 0.5), pick(0.3, 0.5)], 4), k=k)


# ------------------------------------------------------------------ the traveller
def _man(f, rng):
    pick = config.fdm_pick
    # ---- trunk under the load, back bent
    f.add(Ellipsoid(PELVIS, (2.2, 2.0, 1.9)), k=0.0)
    f.add(_folded([PELVIS, PELVIS * 0.5 + CHEST * 0.5 + A([0, 0, -0.35]), CHEST], [2.1, 1.9, 2.15], [0.0, 0.14, 0.05], 9, 0.5, 1), k=0.5)
    f.add(Ellipsoid(CHEST, (2.65, 1.9, 1.75)), k=0.6)
    f.add(_limb([CHEST + A([0, -0.8, 0.1]), MAN.p((0, 0.7, -0.9))], [1.25, 1.0]), k=0.4)
    for s in (-1, 1):  # crossed collar, round the neck
        P = [CHEST + A(q) for q in ((s * 1.1, 0.2, 1.7), (s * 1.6, -1.3, 1.0), (s * 1.0, -2.0, -0.2), (-s * 0.4, -1.5, -1.4))]
        f.add(_limb(P, [pick(0.4, 0.5)] * 4), k=0.08)
    for z in (-0.42, 0.42):  # sash
        c = PELVIS + A([0, -1.75 + z, 0.15])
        ring = [c + A([2.15 * math.sin(a), 0.08 * math.sin(3 * a), 2.05 * math.cos(a)]) for a in np.linspace(0, 2 * math.pi, 33)]
        f.add(_limb(ring, [0.42] * 33, 2), k=0.06)
    # ---- skirt of the kimono, hitched over the thighs and flapping behind
    for i, (a0, a1, L) in enumerate(((-2.0, 0.05, 3.7), (-0.05, 2.0, 3.4))):
        def fn(u, v, a0=a0, a1=a1, L=L, i=i):
            a = a0 + (a1 - a0) * u
            r = 2.15 + 0.75 * v
            fold = 0.2 * v * np.sin(9 * u + 2 * i)
            return (r + fold) * np.sin(a), 2.8 + L * v + 0.3 * np.sin(6 * u) * v, 6.55 + (r + fold) * 0.95 * np.cos(a) - 1.7 * v ** 1.6
        f.add(Sheet(fn, pick(0.36, 0.55), 7.0), k=0.2)
    # ---- legs: right knee down, left foot braced
    toe_l = A([4.6, -0.3, 0.6])
    for s, hip, kn, an, heel, toe in ((-1, PELVIS + A([-1.2, 0.0, -0.4]), KNEE, A([-3.3, 7.3, 1.5]), A([-3.4, 8.2, 2.1]), A([-3.4, 8.9, 0.6])),
                                      (1, PELVIS + A([1.2, -0.2, -0.3]), A([4.7, -0.5, 6.0]), A([4.7, 2.2, 1.9]), A([4.7, 2.5, 0.9]), toe_l)):
        f.add(_folded([hip, hip * 0.5 + kn * 0.5, kn], [1.6, 1.5, 1.2], [0.0, 0.17, 0.0], 7, 0.6, s), k=0.4)
        f.add(Ellipsoid(kn, (1.15, 1.15, 1.15)), k=0.25)
        d = _n(an - kn)
        L = float(np.linalg.norm(an - kn))
        shin = _limb([kn, kn * 0.6 + an * 0.4 + (A([0, 0.35, 0]) if s > 0 else A([0, 0, 0.3])), an], [1.1, 1.18, 0.75])
        ax = _n(d + A([0.3 * s, 0.1, 0.0]))

        def wrapped(X, Y, Z, shin=shin, kn=kn, ax=ax, L=L):
            t = ax[0] * (X - kn[0]) + ax[1] * (Y - kn[1]) + ax[2] * (Z - kn[2])
            on = np.clip((t - 1.5) / 0.3, 0, 1) * np.clip((L - 0.3 - t) / 0.3, 0, 1)
            return shin(X, Y, Z) + pick(0.17, 0.0) * on * np.exp(-(((t / 0.68) % 1 - 0.5) / 0.17) ** 2)
        lo, hi = shin.bbox()
        f.add(Func(wrapped, lo, hi), k=0.2)
        f.add(Torus(kn + d * 1.35, d, 0.98, pick(0.28, 0.42)), k=0.06)  # gaiter tie
        f.add(_limb([an, heel, (heel + toe) / 2 + A([0, 0, 0.25]), toe], [0.72, 0.68, 0.72, 0.6]), k=0.15)
        if s > 0:  # straw sandal on the braced foot, with its cords
            f.add(Box((heel + toe) / 2 + A([0, -0.25, -0.42]), (0.95, 2.05, 0.3), 0.28), k=0.04)
            for y in (0.55, 1.25):
                f.add(_limb([A([3.75, y + 0.5, 0.6]), A([4.65, y, 1.62]), A([5.6, y + 0.5, 0.6])], [pick(0.25, 0.42)] * 3), k=0.04)
            for x in (-0.55, -0.18, 0.18, 0.55):
                f.add(Sphere(toe + A([x, -0.45 + 0.4 * x * x, 0.12]), pick(0.3, 0.36)), k=0.05)
        else:  # sole turned up behind, toes dug in
            f.add(_limb([heel + A([0, 0.35, 0.1]), toe + A([0, 0.3, 0.6])], [0.85, 0.9]), k=0.05)
            for y in (0.2, 0.8):
                f.add(_limb([an + A([-0.85, y, -0.3]), an + A([0, y - 0.1, 0.95]), an + A([0.85, y, -0.3])], [pick(0.25, 0.42)] * 3), k=0.04)
    # ---- arms: the right one planted and buckling, the left clutching at the air
    sh = CHEST + A([-2.3, -0.5, 0.3])
    el = A([-5.5, -2.6, 4.6])
    wr = A([-4.6, -5.0, 1.7])
    f.add(_folded([sh, (sh + el) / 2, el], [1.35, 1.3, 1.45], [0.0, 0.18, 0.02], 7, 0.8, 2), k=0.45)
    f.add(_limb([el, (el + wr) / 2, wr], [0.95, 0.88, 0.62]), k=0.1)
    f.add(Torus(el + (wr - el) * 0.16, wr - el, 1.1, pick(0.36, 0.48)), k=0.12)  # sleeve hem
    _hand(f, wr, A([-0.12, -1.0, -0.42]), A([0.1, -0.3, 1.0]), -1, 0.4, 0.25, 1.1)
    sh = CHEST + A([2.3, -0.5, 0.4])
    el = A([5.4, -3.6, 5.9])
    wr = A([5.2, -7.0, 7.0])
    f.add(_folded([sh, (sh + el) / 2, el], [1.35, 1.3, 1.45], [0.0, 0.18, 0.02], 7, -0.8, 4), k=0.45)

    def bag(u, v):
        p = [sh[k] + (el[k] - sh[k]) * (0.2 + 0.95 * u) for k in range(3)]
        return p[0] + 0.25 * np.sin(8 * u) * v, p[1] + 0.35 * v, p[2] - (1.5 + 1.2 * np.sin(math.pi * np.clip(u, 0, 1) * 0.8)) * v
    f.add(Sheet(bag, pick(0.5, 0.6), 6.0), k=0.3)
    d = _n(wr - el)
    f.add(Torus(el + d * 0.35, d, 1.1, pick(0.36, 0.48)), k=0.12)
    f.add(_limb([el, (el + wr) / 2, wr], [0.95, 0.88, 0.62]), k=0.1)
    _hand(f, wr, A([0.05, -1.0, 0.5]), A([0.1, 0.5, 1.0]), -1, 0.5, 0.45, 1.12)
    for a, b in (((-5.5, -2.6, 4.6), (-4.6, -5.0, 1.7)), ((5.4, -3.6, 5.9), (5.2, -7.0, 7.0))):  # cloth hand guards, tied
        a, b = A(a), A(b)
        f.add(Torus(b - _n(b - a) * 0.35, b - a, 0.62, pick(0.24, 0.36)), k=0.05)
        f.add(Torus(b - _n(b - a) * 1.5, b - a, 0.76, pick(0.24, 0.36)), k=0.05)
    _man_head(f)


def _man_head(f):
    L, pick = MAN, config.fdm_pick
    ops = [("add", L.ell((0, 0.1, 0.45), (1.5, 1.7, 1.5)), 0.2),
           ("add", L.ell((0, -0.45, -0.75), (1.15, 1.2, 1.15)), 0.35),
           ("add", L.ell((0, -1.2, -1.55), (0.6, 0.45, 0.4)), 0.25)]  # chin
    for s in (-1, 1):
        ops += [("add", L.ell((s * 0.85, -1.05, -0.35), (0.5, 0.5, 0.4)), 0.2),  # cheekbone
                ("sub", L.ell((s * 0.62, -1.62, 0.12), (0.46, 0.4, 0.34)), 0.1),
                ("add", L.sphere((s * 0.6, -1.27, 0.12), 0.38), 0.02),
                ("add", _limb([L.p((s * 0.2, -1.72, 0.42)), L.p((s * 0.65, -1.62, 0.7)), L.p((s * 1.2, -1.15, 0.62))], [pick(0.23, 0.32), pick(0.25, 0.34), 0.2]), 0.06),
                ("add", L.ell((s * 1.5, 0.15, -0.05), (0.26, 0.42, 0.6)), 0.08),
                ("sub", _limb([L.p((s * 0.42, -1.75, -0.35)), L.p((s * 0.85, -1.5, -0.8)), L.p((s * 0.85, -1.35, -1.35))], [pick(0.09, 0.1)] * 3), 0.08)]
        if not config.FDM:
            ops.append(("sub", L.sphere((s * 0.58, -1.68, 0.25), 0.13), 0.02))  # pupils turned up
    ops += [("add", _limb([L.p((0, -1.5, 0.4)), L.p((0, -1.95, -0.15)), L.p((0, -2.02, -0.35))], [0.22, 0.27, 0.34]), 0.1),
            ("sub", L.ell((0, -1.72, -1.0), (0.68, 0.42, pick(0.4, 0.34))), 0.05),  # clenched mouth
            ("add", L.ell((0, -1.3, -1.0), (0.66, 0.36, 0.42)), 0.02)]
    if not config.FDM:
        ops.append(("sub", _limb([L.p((-0.6, -1.5, -1.0)), L.p((0, -1.72, -1.0)), L.p((0.6, -1.5, -1.0))], [0.07] * 3), 0.02))
        for x in (-0.36, -0.12, 0.12, 0.36):
            ops.append(("sub", _limb([L.p((x, -1.72, -0.65)), L.p((x, -1.72, -1.35))], [0.055] * 2), 0.02))
    ops.append(("add", _limb([L.p((1.55 * math.sin(a), 0.1 - 1.78 * math.cos(a), 1.02 + 0.12 * math.cos(a))) for a in np.linspace(0, 2 * math.pi, 21)], [pick(0.33, 0.45)] * 21, 2), 0.04))  # headband
    for s in (-1, 1):  # knotted on the right temple
        ops.append(("add", _limb([L.p((-1.6, -0.3, 1.0)), L.p((-2.2, -0.45 - 0.2 * s, 1.1 + 0.4 * s)), L.p((-2.75, -0.35, 1.05 + 0.75 * s))], [pick(0.3, 0.45), pick(0.33, 0.5), pick(0.28, 0.5)]), 0.05))
    for i in range(pick(15, 7)):  # combed-back hair
        a = -1.35 + 2.7 * i / (pick(15, 7) - 1)
        P = [L.p((1.4 * math.sin(a), -1.0 * math.cos(a), 1.35 + 0.25 * math.cos(a))), L.p((1.1 * math.sin(a), 0.2, 1.65 + 0.35 * math.cos(a))), L.p((0.2 * math.sin(a), 1.2, 1.75))]
        ops.append(("add", _limb(P, [pick(0.24, 0.4), pick(0.27, 0.45), 0.35]), 0.04))
    f.apply_ops(ops)


# ------------------------------------------------------------------ Konaki-jiji
def _infant(f, rng, seed):
    """Fat infant body astride the traveller, turning to stone from the feet up."""
    pick = config.fdm_pick
    gr = pick(0.13, 0.17)
    f.add(Ellipsoid(A([0, 2.5, 10.2]), (3.0, 2.7, 2.1)), k=0.0)
    for s in (-1, 1):
        f.add(Ellipsoid(A([s * 1.35, 3.4, 9.9]), (1.65, 1.8, 1.7)), k=0.25)  # buttocks
    f.add(Ellipsoid(A([0, 1.35, 12.0]), (2.75, 2.5, 2.3)), k=0.6)
    f.add(Ellipsoid(A([0, 0.9, 13.6]), (2.5, 1.9, 1.5)), k=0.6)
    for s in (-1, 1):  # legs gripping the man's ribs
        hip, kn, an = A([s * 1.9, 2.0, 10.1]), A([s * 4.0, -0.1, 9.2]), A([s * 3.6, 0.3, 6.4])
        f.add(_limb([hip, (hip + kn) / 2 + A([s * 0.2, 0, 0.35]), kn], [1.75, 1.75, 1.45]), k=0.4)
        f.add(_limb([kn, (kn + an) / 2 + A([s * 0.25, 0, 0]), an], [1.4, 1.35, 0.95]), k=0.2)
        ft = an + A([s * 0.2, -0.75, -0.55])
        f.add(Ellipsoid(ft, (0.85, 1.35, 0.72), rot_matrix(14, 0, s * 12)), k=0.2)
        for j in range(pick(4, 3)):
            f.add(Sphere(ft + A([s * (-0.5 + pick(0.34, 0.5) * j) + s * 0.2, -1.2 + 0.1 * j, -0.12]), pick(0.36, 0.45) - 0.03 * j), k=0.05)
    f.fill_voids()
    # ---- stone: split blocks up to an uneven line round the belly
    X, Y, Z = f.grid()
    ix = np.nonzero(np.abs(f.d) < 0.9)
    P = np.stack([X.ravel()[ix[0]], Y.ravel()[ix[1]], Z.ravel()[ix[2]]], 1)
    cell = pick(1.55, 2.2)
    r2 = np.random.default_rng(seed)
    g = np.arange(-6, 7, cell)
    pts = A([(x, y, z + 9) for x in g for y in g for z in g]) + r2.uniform(-0.42, 0.42, (len(g) ** 3, 3)) * cell
    warp = Noise3(1.3, seed + 2)
    w3 = warp(P[:, 0], P[:, 1], P[:, 2])
    dd, ii = cKDTree(pts).query(P + 0.16 * w3[:, None], k=2, workers=-1)
    gap = dd[:, 1] - dd[:, 0]
    line = 11.7 + 0.9 * r2.uniform(-1, 1, len(pts))[ii[:, 0]]
    w = np.clip((line - P[:, 2]) / 0.5, 0, 1)
    up = np.clip((13.1 - P[:, 2] + 0.5 * w3) / 0.9, 0, 1)  # the cracks run on into the flesh
    e = np.clip(gap / pick(0.42, 0.6), 0, 1)
    e = e * e * (3 - 2 * e)
    tilt = r2.normal(size=(len(pts), 3)) * pick(0.16, 0.06)
    rel = np.clip(np.einsum("ij,ij->i", P - pts[ii[:, 0]], tilt[ii[:, 0]]), -0.2, 0.2)
    rough = 0.05 * Noise3(0.45, seed + 3)(P[:, 0], P[:, 1], P[:, 2])
    disp = up * pick(0.26, 0.22) * (1 - e) + w * (e * (r2.uniform(pick(-0.22, -0.15), 0.0, len(pts))[ii[:, 0]] + rel) + rough)
    f.d[ix] = f.d[ix] + disp.astype(np.float32)
    r = pick(0.3, 0.45)
    zc = 13.2
    ring = []
    for a in np.linspace(-2.0, 2.0, 15):
        p = f.surface_point(A([0, 1.3, zc]), A([math.sin(a), math.cos(a), 0]), 4.5)
        if p is not None and p[1] < 5:
            ring.append(p)
    # ---- arms: the right round his throat, the left with a fist in his topknot
    for s, sh, el, wr, hd in ((-1, A([-2.3, 0.4, 13.2]), A([-4.1, -2.7, 11.1]), A([-2.9, -5.0, 8.0]), A([-1.7, -5.6, 6.9])),
                              (1, A([2.3, 0.4, 13.2]), A([4.2, -2.9, 12.2]), A([2.5, -5.0, 11.1]), MAN.p((0.75, 0.0, 2.35)))):
        f.add(_limb([sh, (sh + el) / 2 + A([s * 0.25, 0, 0.1]), el], [1.35, 1.45, 1.15]), k=0.4)
        f.add(_limb([el, (el + wr) / 2 + A([s * 0.15, 0, 0]), wr], [1.12, 1.25, 0.82]), k=0.15)
        f.add(_limb([wr, hd], [0.7, 0.85]), k=0.1)
        f.sub(Torus(wr, hd - wr, 0.84, gr), k=0.06)
        for q in (0.0, 0.42):  # rolls of fat at the elbow and on the forearm
            c = el + (wr - el) * q
            f.sub(Torus(c + A([s * 0.15 * (q > 0), 0, 0]), (wr - el) + (el - sh) * (0.9 if q == 0 else 0.0), (1.2, 1.3)[q > 0], gr), k=0.12)
        d = _n(hd - wr)
        o = _n(np.cross(d, A([0, 0.3, 1.0])) * s)
        for j in range(pick(4, 3)):
            q = (j - pick(1.5, 1.0)) * pick(0.46, 0.62)
            u = np.cross(d, o)
            P3 = [hd + d * 0.45 + u * q + o * 0.35, hd + d * 0.95 + u * q, hd + d * 0.75 + u * q - o * 0.55]
            f.add(_limb(P3, [pick(0.36, 0.46)] * 3, 3), k=0.04)
    # ---- bib over the chest and belly, its cords tied in a bow behind
    b = A([0, 1.2, 12.6])

    def bib(X, Y, Z):
        x, y, z = X - b[0], Y - b[1], Z - b[2]
        a = np.arctan2(x, -y)
        shell = np.sqrt((x / 2.95) ** 2 + (y / 2.72) ** 2 + (z / 3.3) ** 2) - 1.0
        span = np.sqrt((a / 1.25) ** 2 + ((z + 0.2) / 2.6) ** 4) - 1.0
        hem = np.clip((span + 0.24) / 0.05, 0, 1)
        return smax((shell * 2.7) - 0.17 * hem, np.maximum(span * 2.0, y + 0.2), 0.1)
    f.add(Func(bib, b - 3.6, b + 3.6), k=0.06)
    f.add(_limb(ring, [r] * len(ring), 3), k=0.05)
    bk = ring[len(ring) // 2] + A([0, 0.3, 0])
    f.add(Ellipsoid(bk, (0.55, 0.5, 0.5)), k=0.05)
    for s in (-1, 1):
        f.add(_limb([bk, bk + A([s * 1.15, 0.3, 0.95]), bk + A([s * 2.1, 0.0, 0.45]), bk + A([s * 1.15, 0.2, -0.3]), bk], [r * 1.1] * 5, 5), k=0.04)
        f.add(_limb([bk, bk + A([s * 0.6, 0.45, -1.0]), bk + A([s * 1.1, 0.75, -2.2])], [r, r, r * 1.1], 4), k=0.04)


def _face(f, rng):
    L, pick = HEAD, config.fdm_pick
    f.add(L.ell((0, 0.35, 0.3), (3.1, 3.05, 2.85)), k=0.3)
    f.add(L.ell((0, -0.55, -1.7), (2.65, 2.2, 1.85)), k=0.7)

    def S(x, z, off=0.0):
        """Point of the front of the head at local (x, z), moved outward by off."""
        p = f.surface_point(L.p((x, 0, z)), L.R @ A([0, -1.0, 0]), 6.0)
        q = L.R.T @ (p - L.c)
        return p + L.R @ _n(q * A([1.0, 1.1, 0.9])) * off
    pts = {(x, z): S(x, z) for x in (0.0,) for z in (0.0,)}  # noqa: F841 (first cast fixes the bare skull)
    skull = f.d.copy()

    def at(x, z, off=0.0):
        g = Field.__new__(Field)
        g.h, g.lo, g.n, g.d = f.h, f.lo, f.n, skull
        p = g.surface_point(L.p((x, 0, z)), L.R @ A([0, -1.0, 0]), 6.0)
        q = L.R.T @ (p - L.c)
        return p + L.R @ _n(q) * off
    # ---- forehead: heaped wrinkles, drawn up in the middle
    for j in range(pick(4, 3)):
        z = 1.35 + pick(0.42, 0.55) * j
        w = 1.75 - 0.22 * j
        P = [at(x * w, z + 0.34 * math.cos(x * 2.6) - 0.1, 0.02) for x in np.linspace(-1, 1, 7)]
        f.add(_limb(P, [0.1] + [pick(0.21, 0.27)] * 5 + [0.1], 4), k=0.12)
    for s in (-1, 1):
        # brow, squeezed eye, bags, crow's feet
        f.sub(Ellipsoid(at(s * 1.15, 0.2, 0.1), (0.95, 0.45, 0.6), L.R @ rot_matrix(0, s * 14, 0)), k=0.25)
        f.add(_limb([at(s * 0.34, 1.38, 0.12), at(s * 0.95, 1.08, 0.24), at(s * 1.75, 0.6, 0.2), at(s * 2.35, 0.0, 0.05)], [pick(0.33, 0.4), pick(0.4, 0.46), 0.36, 0.24]), k=0.08)
        f.add(Ellipsoid(at(s * 1.2, 0.18, -0.12), (0.92, 0.6, 0.55), L.R @ rot_matrix(0, s * 16, 0)), k=0.06)
        f.sub(_limb([at(s * 0.45, 0.02, 0.2), at(s * 0.95, 0.3, 0.42), at(s * 1.5, 0.2, 0.42), at(s * 2.1, -0.25, 0.14)], [0.14, pick(0.2, 0.19), pick(0.2, 0.19), 0.13]), k=0.05)
        f.add(_limb([at(s * 0.55, -0.32, 0.03), at(s * 1.15, -0.5, 0.08), at(s * 1.8, -0.45, 0.02)], [0.2, pick(0.28, 0.32), 0.18]), k=0.08)
        if not config.FDM:
            for z0, dz in ((0.25, 0.35), (-0.05, 0.02), (-0.32, -0.3)):
                f.sub(_limb([at(s * 2.12, z0, 0.02), at(s * 2.6, z0 + dz * 0.8, 0.0)], [0.11, 0.08]), k=0.05)
        # cheeks bunched up over the wail, folds, jowls
        f.add(Ellipsoid(at(s * 1.75, -1.05, -0.45), (0.95, 0.8, 0.75)), k=0.2)
        f.add(L.ell((s * 1.95, -0.85, -2.45), (0.95, 1.15, 1.15)), k=0.35)
        f.sub(_limb([at(s * 0.75, -0.55, 0.12), at(s * 1.35, -1.3, 0.12), at(s * 1.6, -2.2, 0.1), at(s * 1.35, -2.9, 0.05)], [pick(0.13, 0.15)] * 4), k=0.12)
        # ears with long lobes
        f.add(L.ell((s * 3.05, 0.45, 0.05), (0.42, 0.85, 1.05), rot_matrix(0, s * 8, s * 24)), k=0.12)
        f.add(L.ell((s * 3.1, 0.2, -1.15), (0.42, 0.5, 0.75)), k=0.15)
        f.sub(L.ell((s * 3.45, 0.2, 0.1), (0.28, 0.42, 0.55), rot_matrix(0, s * 8, s * 24)), k=0.12)
        # tears: a stream down the cheek and a fat drop flying off
        P = [at(s * 1.75, -0.3, 0.12), at(s * 2.1, -0.95, 0.12), at(s * 2.2, -1.7, 0.2), at(s * 2.15, -2.5, 0.3)]
        f.add(_limb(P, [pick(0.25, 0.3), pick(0.3, 0.36), pick(0.36, 0.42), pick(0.5, 0.54)]), k=0.03)
        f.add(_limb([at(s * 1.2, -0.45, 0.12), at(s * 1.28, -0.95, 0.2), at(s * 1.32, -1.4, 0.22)], [0.18, pick(0.26, 0.32), pick(0.36, 0.42)]), k=0.03)
    # ---- mouth
    m = at(0, -1.95, 0.0)
    f.add(Ellipsoid(m, (1.62, 0.7, 1.5), L.R), k=0.3)
    f.sub(Ellipsoid(m + L.R @ A([0, -0.35, 0]), (pick(1.1, 0.95), pick(1.3, 0.9), pick(0.96, 0.8)), L.R @ rot_matrix(12, 0, 0)), k=0.16)
    f.add(L.ell((0, -1.35, -2.5), (0.72, 0.95, 0.4), rot_matrix(-12, 0, 0)), k=0.08)  # tongue
    f.add(L.ell((0, -1.95, -1.1), (0.85, 0.6, 0.27)), k=0.08)  # gum
    for x, z, h in ((-0.32, -1.38, 0.36), (0.5, -1.4, 0.3)):  # the last teeth
        f.add(L.box((x, -2.32, z), (pick(0.27, 0.36), 0.3, h), 0.12), k=0.03)
    # ---- nose
    n = at(0, -0.35, 0.25)
    f.add(_limb([at(0, 0.75, 0.0), at(0, 0.1, 0.2), n], [0.35, 0.45, 0.7]), k=0.15)
    for s in (-1, 1):
        f.add(Ellipsoid(n + L.R @ A([s * 0.58, 0.18, -0.18]), (0.42, 0.42, 0.36)), k=0.08)
        f.sub(Sphere(n + L.R @ A([s * 0.34, -0.42, -0.52]), pick(0.17, 0.0)), k=0.05) if not config.FDM else None
    # ---- hair: a fringe of wild locks round the bald crown, one tuft on top, beard
    t = pick(0.3, 0.5)
    for row, (n_, z0, r0, ln) in enumerate(((pick(19, 8), 0.6, 0.98, 1.7), (pick(18, 8), -0.1, 1.0, 1.8), (pick(17, 7), -0.9, 1.0, 1.7))):
        for i in range(n_):
            a = -1.75 + 3.5 * i / (n_ - 1) + rng.uniform(-0.05, 0.05)
            o = A([math.sin(a), math.cos(a), 0])
            q = math.sqrt(max(1 - (z0 / 2.85) ** 2, 0.1)) * r0
            p0 = A([3.1 * o[0] * q, 0.35 + 3.05 * o[1] * q, z0])
            l1 = ln * rng.uniform(0.8, 1.2)
            side = A([o[1], -o[0], 0]) * rng.uniform(-0.35, 0.35)
            P = [p0, p0 + o * 0.25 + side * 0.4 + A([0, 0, -0.45 * l1]), p0 + (o * 0.65 + side) * l1 * 0.6 + A([0, 0, -0.8 * l1])]
            f.add(_limb([L.p(v) for v in P], [t * 1.2, t * 1.3, pick(0.28, 0.5)], 5), k=0.03)
    for dx, h in ((-0.95, 1.2), (0.0, 1.8), (0.85, 1.0)):
        P = [A([0.1 + 0.2 * dx, 0.3, 3.0]), A([0.1 + 0.5 * dx, 0.2, 3.1 + 0.5 * h]), A([0.1 + dx, 0.55, 3.05 + 0.85 * h])]
        f.add(_limb([L.p(v) for v in P], [t * 1.4, t * 1.2, pick(0.24, 0.48)], 5), k=0.04)
    nb = pick(9, 5)
    for i in range(nb):
        q = 2 * i / (nb - 1) - 1
        p0 = A([1.5 * q, -1.75 + 0.5 * q * q, -3.05 + 0.25 * q * q])
        l1 = 1.7 - 0.6 * q * q + rng.uniform(-0.2, 0.2)
        P = [p0, p0 + A([0.15 * q, -0.45, -0.5 * l1]), p0 + A([0.55 * q + 0.15 * math.sin(4 * i), -0.35, -l1])]
        f.add(_limb([L.p(v) for v in P], [t * 1.3, t * 1.35, pick(0.29, 0.5)], 5), k=0.06)
    if not config.FDM:  # liver spots
        for x, y, z, r in ((1.5, -1.2, 2.4, 0.4), (-1.3, 0.4, 2.75, 0.45), (0.9, 1.4, 2.6, 0.35), (-2.0, -0.6, 1.9, 0.33), (1.9, 0.9, 2.0, 0.42)):
            u = _n(A([x / 3.1, (y - 0.35) / 3.05, (z - 0.3) / 2.85]))
            f.add(Sphere(L.p(A([0, 0.35, 0.3]) + u * A([3.1, 3.05, 2.85]) * 0.98), r * 0.42), k=0.18)


# ------------------------------------------------------------------ the path
def _ground(R, seed):
    """Mountain path burst into slabs that dip toward the planted hand and knee."""
    rng = np.random.default_rng(seed)
    c0 = A([-1.6, -1.2])
    P = [c0]
    for k, (r, n) in enumerate(((3.0, 6), (6.2, 10), (9.6, 13), (13.2, 17))):
        for i in range(n):
            a = 2 * math.pi * (i + 0.5 * (k % 2)) / n + rng.uniform(-0.2, 0.2)
            P.append(c0 + (r + rng.uniform(-0.7, 0.7)) * A([math.cos(a), math.sin(a)]))
    P = A(P)
    tree = cKDTree(P)
    r = np.linalg.norm(P - c0, axis=1)
    lift = 0.35 + 0.75 * np.exp(-((r - 7.0) / 2.6) ** 2) * rng.uniform(0.35, 1.0, len(P))
    u = (P - c0) / (r[:, None] + 1e-6)
    tilt = u * rng.uniform(0.02, 0.13, len(P))[:, None] * np.exp(-((r - 6.5) / 4.5) ** 2)[:, None] + rng.uniform(-0.03, 0.03, (len(P), 2))
    warp, fine, mid = Noise2(1.6, seed + 1), Noise2(0.55, seed + 2), Noise2(2.6, seed + 3)
    wd = config.fdm_pick(0.62, 0.7)

    def fn(X, Y, Z):
        X2, Y2 = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
        Q = np.stack([X2.ravel(), Y2.ravel()], 1)
        wv = warp(X2, Y2).ravel()
        d, i = tree.query(Q + 0.45 * np.stack([wv, -wv], 1), k=2, workers=-1)
        e = np.clip((d[:, 1] - d[:, 0]) / wd - 0.2, 0, 1)
        e = e * e * (3 - 2 * e)
        h = lift[i[:, 0]] + np.einsum("ij,ij->i", Q - P[i[:, 0]], tilt[i[:, 0]])
        h = (h * e - 0.15 * (1 - e)).reshape(X2.shape) + 0.05 * fine(X2, Y2) + 0.09 * mid(X2, Y2)
        q = np.clip((R - 0.25 - np.sqrt(X2 * X2 + Y2 * Y2)) / 0.9, 0, 1)
        return (Z - 0.05 - h * q) * 0.7
    return Func(fn, (-R, -R, -0.7), (R, R, 2.4))


def _props(f, rng):
    pick = config.fdm_pick
    # ---- sedge hat, thrown off, resting on its brim
    c, Rm = A([-8.0, 3.2, 1.5]), rot_matrix(-14, -20, 0)

    def hat(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        x, y, z = (Rm[0, i] * q[0] + Rm[1, i] * q[1] + Rm[2, i] * q[2] for i in range(3))
        r = np.sqrt(x * x + y * y)
        a = np.arctan2(y, x)
        rib = pick(0.07, 0.0) * np.cos(18 * a) * np.clip(r, 0, 1) + pick(0.05, 0.06) * np.cos(2 * math.pi * r / pick(0.7, 1.1))
        return smax((z - 1.75 * (1 - r / 3.2) - 0.12 - rib) * 0.8, np.maximum(r - 3.2, -z - 2.6), 0.2)
    f.add(Func(hat, c - 3.9, c + 3.9), k=0.05)
    f.add(Sphere(c + Rm @ A([0, 0, 1.8]), pick(0.42, 0.5)), k=0.08)
    # ---- cloth bundle with its knot
    b, Rb = A([7.6, 5.6, 1.7]), rot_matrix(6, -8, 32)
    B = Local(b, Rb)
    nz = Noise3(1.5, 5)
    f.add(Func(lambda X, Y, Z: Box(b, (2.1, 1.75, 1.5), 1.0, Rb)(X, Y, Z) + 0.12 * nz(X, Y, Z), b - 3, b + 3), k=0.05)
    kt = (0, 0, 1.75)
    for x in (-1, 1):
        for y in (-1, 1):
            f.add(_limb([B.p(kt), B.p((x * 1.0, y * 0.8, 1.45)), B.p((x * 1.62, y * 1.3, 0.65)), B.p((x * 1.62, y * 1.3, -0.6))], [0.4, 0.33, pick(0.3, 0.36), 0.3]), k=0.12)
            f.sub(_limb([B.p((x * 0.35, y * 1.0, 1.6)), B.p((x * 0.6, y * 1.7, 0.6)), B.p((x * 0.5, y * 1.85, -0.7))], [0.08, 0.17, 0.08]), k=0.12)
    f.add(B.ell(kt, (0.65, 0.55, 0.5)), k=0.06)
    for s in (-1, 1):
        f.add(_limb([B.p(kt), B.p((s * 0.9, 0.1, 2.4)), B.p((s * 1.7, -0.1 * s, 2.35))], [0.4, pick(0.48, 0.55), pick(0.33, 0.5)], 4), k=0.05)
    # ---- gourd on its cord
    g = A([8.7, -2.6, 1.15])
    f.add(Sphere(g, 1.15), k=0.0)
    f.add(Sphere(g + A([-0.55, -1.5, 0.05]), 0.8), k=0.3)
    f.add(_limb([g + A([-0.8, -2.15, 0.1]), g + A([-1.05, -2.8, 0.25])], [0.36, pick(0.36, 0.5)]), k=0.06)
    f.add(Torus(g + A([-0.33, -0.92, 0]), A([-0.55, -1.5, 0.05]), 0.68, pick(0.27, 0.4)), k=0.05)
    f.add(_limb([g + A([0.2, -0.8, 0.3]), A([10.0, -3.9, 0.75]), A([9.0, -5.9, 0.7]), A([7.4, -5.9, 0.6])], [pick(0.3, 0.5)] * 4), k=0.05)
    # ---- walking staff snapped in two, the breaks splintered
    r = config.r_haft(0.5)
    for a, e in ((A([-9.4, -3.0, 0.85]), A([-7.4, -7.6, 1.1])), (A([3.8, -9.9, 0.55]), A([-2.2, -9.7, 1.05]))):
        d = _n(e - a)
        f.add(_limb([a, (a + e) / 2 + A([0, 0, 0.08]), e], [r, r * 1.08, r]), k=0.05)
        f.add(Sphere(a * 0.6 + e * 0.4, r + 0.15), k=0.2)
        x = _n(np.cross(d, (0, 0, 1.0)))
        for i, (u, v, ln) in enumerate(((-0.3, 0.1, 1.2), (0.28, 0.2, 0.75), (0.0, 0.4, 1.6))[:pick(3, 1)]):
            p = e + x * u + A([0, 0, v * 0.5])
            f.add(Cone(p - d * 0.4, p + d * ln * 0.7 + A([0, 0, 0.2 * i]), 0.36, pick(0.31, 0.45)), k=0.04)
    # ---- tufts of mountain grass, loose stones
    for x, y, n in ((-6.8, 8.0, 7), (2.4, 10.2, 6), (9.8, 2.2, 5)):
        for i in range(pick(n, 4)):
            a = 2 * math.pi * i / pick(n, 4) + 0.4
            o = A([math.cos(a), math.sin(a), 0])
            h = rng.uniform(1.7, 3.0)
            p = A([x, y, 0.2]) + o * 0.3
            f.add(_limb([p, p + o * 0.3 + A([0, 0, h * 0.6]), p + o * pick(1.15, 0.6) + A([0, 0, h])], [0.42, pick(0.38, 0.52), pick(0.3, 0.5)], 4), k=0.05)
    for x, y, r0 in ((-10.0, -1.0, 0.8), (-6.2, -9.0, 0.7), (6.2, -8.4, 0.75), (0.4, -7.6, 0.6), (6.4, 9.0, 0.8), (-0.4, 7.8, 0.8), (-10.0, 6.0, 0.7), (1.4, -4.2, 0.7), (7.6, 1.2, 0.6)):
        N = rng.normal(size=(9, 3))
        N /= np.linalg.norm(N, axis=1)[:, None]
        off = rng.uniform(0.62, 0.95, 9) * r0
        p = A([x, y, 0.75])

        def stone(X, Y, Z, N=N, off=off, p=p, r0=r0):
            g_ = np.sqrt((X - p[0]) ** 2 + (Y - p[1]) ** 2 + (Z - p[2]) ** 2) - r0 * 1.1
            for v, o in zip(N, off):
                g_ = smax(g_, v[0] * (X - p[0]) + v[1] * (Y - p[1]) + v[2] * (Z - p[2]) - o, 0.06)
            return g_
        f.add(Func(stone, p - r0 * 1.2, p + r0 * 1.2), k=0.1)


def _open(f, r):
    """Pare off fins and slivers that a ball of radius r does not fit into; everything thicker keeps its surface."""
    if config.QUALITY == "draft":
        return
    core = distance_transform_edt(f.d < 0, sampling=f.h) >= r
    d = distance_transform_edt(~core, sampling=f.h) - r
    f.d = np.maximum(f.d, gaussian_filter(d.astype(np.float32), 0.8) - 0.13).astype(np.float32)


def build(seed=7575):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    lo, hi, h = (-R, -R, -0.7), (R, R, 22.0), config.vox(0.088)
    f, man, imp = Field(lo, hi, h), Field(lo, hi, h), Field(lo, hi, h)
    f.add(_ground(R_top, seed))
    _props(f, rng)
    _man(man, rng)
    _infant(imp, rng, seed)
    _face(imp, rng)
    f.d = -smax(-f.d, -man.d, 0.1)
    k = 0.06 + 0.4 * np.clip((11.0 - f.grid()[2]) / 1.5, 0, 1)  # the stone settles into the man's back
    h_ = np.clip(0.5 + 0.5 * (imp.d - f.d) / k, 0, 1)
    f.d = (imp.d * (1 - h_) + f.d * h_ - k * h_ * (1 - h_)).astype(np.float32)
    _open(f, config.fdm_pick(0.25, 0.42))
    # ---- trim to the base
    X, Y, Z = f.grid()
    q = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = smax(f.d, q - (R_top - 0.12 + (R - R_top) * np.clip((Z - 0.4) / 2.0, 0, 1)), 0.12).astype(np.float32)
    f.fill_voids()
    m = bevel_base(META["diam"]) + f.to_manifold().translate((0, 0, H))
    HEAD_TOP = float(HEAD.p((0, 0.35, 3.15))[2])
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-5:])
        m = max(parts, key=lambda p: p.volume())
    return m.simplify(config.vox(0.006))


def measure_height(m):
    """Crown of Konaki-jiji's bald head above the base top (its tuft excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/konaki_jiji.py",
#  "items": [
#   {"id": "detail:konaki_jiji", "name": "Konaki-jiji", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.2, "preview": "dnd-minis/previews/detail/konaki_jiji.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["mountain"],
#     "features": ["baby fat creases", "crushed traveller", "crying", "grows heavy", "infant body", "old man's face", "sagging jowls", "turning to stone"],
#     "gear": ["bib", "broken staff", "furoshiki bundle", "gourd", "sedge hat"],
#     "origin": ["japanese"],
#     "pose": ["clinging to the back of a traveller, wailing, crushing him to his knees as it turns to stone"],
#     "race": ["konaki-jiji"],
#     "role": ["trickster"]}}
#  ]}
# ///

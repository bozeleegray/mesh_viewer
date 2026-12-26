"""Nure-onna, Medium, 25 mm base: the wet woman of Japanese folklore, a serpent with the head and arms of a woman who
haunts the shore, washing her long hair. She holds out a swaddled child to whoever comes by; the bundle turns to stone
in their arms, and while they are pinned under it she drinks their blood with her long tongue.

Detail pass 2 (modelled from scratch; she was a small figure with a face hidden by its tongue and hair like sausages):
- Pose: reared up out of her coils on a shore rock, leaning over the viewer. One hand holds out the bundle; the other
  draws a comb through a wet lock.
- Head: wide eyes with slit pupils, a smile too wide for the face, fangs, and a long forked tongue curling out.
- Hair: parted in the middle and soaked. Every strand is traced as it falls: it slides down the back, clings to the coils,
  runs over their edge and ends in a drip.
- Body: one tapering serpent with lapped scales, belly scutes and a ridge down the back, wound over the rock.
- Dress: a soaked white under-robe with crossed collars, a cord sash, dripping sleeves and a torn hem where the scales begin.
- Base: bedded rock in a swell, kelp, barnacles, a starfish, and the straw hat of the last fisherman who took the child.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. Built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.ndimage import distance_transform_edt, gaussian_filter

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailed.bean_nighe import Sleeve
from detailed.canine import _n, _smoothstep
from detailed.la_llorona import WATER, band, drip, ground_z, hand, river, tube
from detailed.lindworm import Hide, Part
from detailed.loft import Loft, cord, no_specks
from detailed.rusalka import _limb
from detailed.wulver import Rock

META = {"name": "Nure-onna", "diam": 25.0, "size": "M", "height": 24.0, "color": (90, 110, 100)}
TAGS = {"category": "monster", "race": "nure_onna", "creature_type": "monstrosity", "role": "shore serpent",
        "weapons": [], "gear": ["comb", "bundle", "wet robe"], "armor": "none",
        "features": ["serpent body", "woman's head and torso", "long wet hair", "long forked tongue", "fangs", "scale texture",
                     "belly scutes", "shore rock", "kelp", "straw hat"],
        "pose": "reared from her coils on a shore rock, holding out a swaddled bundle, combing her wet hair"}
TOP = None

A = lambda *v: np.asarray(v, float)  # noqa: E731
HEAD = Local((0.0, -3.0, 21.3), rot_matrix(12, 7, 10), 1.2)
# the serpent, from the hips to the tip of the tail: x, y, z, radius
BODY = ((-0.5, -0.5, 14.6, 1.5), (-0.9, 0.2, 13.0, 1.75), (-1.3, 1.6, 11.0, 1.95), (0.2, 3.7, 9.2, 2.05), (3.6, 3.3, 7.7, 2.15), (5.6, -0.4, 6.7, 2.2),
        (3.4, -4.4, 5.9, 2.25), (-1.6, -5.6, 5.3, 2.25), (-6.2, -3.2, 4.5, 2.2), (-7.9, 1.6, 3.5, 2.1), (-5.0, 6.7, 2.6, 1.95), (0.6, 8.7, 2.0, 1.75),
        (5.9, 7.0, 1.6, 1.5), (9.1, 2.3, 1.35, 1.2), (9.3, -2.8, 1.3, 0.9), (7.4, -6.4, 1.8, 0.66), (6.0, -8.0, 3.3, 0.48), (6.6, -7.9, 4.7, 0.34))
SH = {-1: A(-1.95, -1.35, 18.1), 1: A(1.95, -1.5, 17.9)}
EL = {-1: A(-5.1, -1.6, 17.0), 1: A(4.4, -2.7, 15.7)}
WR = {-1: A(-5.0, -4.0, 19.3), 1: A(4.0, -5.7, 15.9)}
BUNDLE = A(3.4, -7.6, 17.0)


def _hint(p):
    """Which way her back faces: up on the coils, away from the viewer where she rears."""
    w = _smoothstep(9.0, 12.0, A(p[2])) if p[1] < 5 else 0.0
    return (1 - w) * A(0, 0, 1.0) + w * A(0.1, 1.0, 0.35)


# ------------------------------------------------------------------ serpent
def serpent(w):
    body = Hide([(x, y, z, r, r, r * 0.95) for x, y, z, r in BODY], _hint, config.fdm_pick(18, 13))
    n = len(body.c)
    edges = np.linspace(0, n, 15).astype(int)
    w.apply_ops([("add", Part(body, a, min(b + 1, n)), 0.0) for a, b in zip(edges, edges[1:])])
    # ridge of low, swept-back keels down the back
    s, ops = 5.2, []
    while body.r[body.at(s), 0] > 0.95:
        i = body.at(s)
        r = body.r[i, 0]
        p, o = body.skin(i, 0)
        t = body.T[i]
        h = config.fdm_pick(0.42, 0.34) * r ** 0.6
        ops.append(("add", Loft([(*(p - o * 0.3 - t * 0.1 * r), 0.3, 0.3, 0.3), (*(p + o * h * 0.5 + t * 0.3 * r), 0.33, h, 0.4), (*(p + o * h * 1.4 + t * 0.62 * r), config.fdm_pick(0.29, 0.5), 0.3, 0.3)], o, n=7), 0.08))
        s += config.fdm_pick(0.62, 0.95) * r
    ops.append(("add", cord([row[:3] for row in BODY[-4:]], [row[3] + 0.09 for row in BODY[-4:]]), 0.1))  # scales too fine to print at the tip
    w.apply_ops(ops)
    return body


# ------------------------------------------------------------------ torso and robe
def robe_ops(body):
    n1 = Noise3(0.8, 5)

    def wet(X, Y, Z):  # clinging linen: folds pulled round the waist by the sash
        th = np.arctan2(X + 0.2, -(Y + 0.9))
        g = np.interp(Z, (13.6, 15.0, 16.4, 17.6), (0.13, 0.1, 0.05, 0.0))
        return g * np.sin(9 * th + 1.1 * np.sin(2 * th + 1.3 * Z)) + 0.05 * n1(X, Y, Z * 0.6) * (Z < 17.4)

    t = Loft([(-0.55, -0.4, 14.0, 1.75, 1.6, 1.6), (-0.4, -0.75, 15.0, 1.5, 1.25, 1.25), (-0.15, -1.15, 16.4, 1.85, 1.45, 1.4),
              (0.0, -1.5, 17.5, 2.1, 1.25, 1.35), (0.0, -1.75, 18.3, 1.75, 0.95, 0.95), (0.0, -1.95, 18.8, 0.95, 0.75, 0.75)], (0, -1.0, 0), n=18)
    ops = [("add", Displace(t, wet, 0.2), 0.2)]
    for s in (-1, 1):
        ops.append(("add", Ellipsoid((-0.1 + s * 0.85, -2.2, 16.7), (0.9, 0.75, 0.9)), 0.5))
    # skirt of the robe, plastered to the serpent, with a torn hem that the scales run out from under
    k = body.at(3.6)
    c, T, U, S = body.c[:k + 14], body.T, body.U, body.S
    n2 = Noise3(1.1, 77)

    def skirt(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        _, j = body.tree.query(P, workers=-1)
        v = P - body.c[j]
        a, u, q = ((v * M[j]).sum(1) for M in (S, U, T))
        th, rho = np.arctan2(a, u), np.hypot(a, u)
        s = body.s[j] + q
        w = np.clip(s / 4.0, 0, 1.3)
        R = body.r[j, 0] + config.fdm_pick(0.3, 0.5) + 0.12 * w
        R = R + (0.05 + 0.2 * w) * np.sin(8 * th + 1.2 * np.sin(2 * th) + 0.5 * s) + 0.06 * n2(X, Y, Z).ravel()
        hem = 3.5 + 0.55 * np.sin(2 * th + 0.7) + 0.4 * np.sin(5 * th + 2) + 0.22 * np.sin(11 * th)
        return (0.75 * np.maximum(np.maximum(rho - R, s - hem), -0.4 - s)).reshape(X.shape)
    ops.append(("add", Func(skirt, c.min(0) - 2.9, c.max(0) + 2.9), 0.08))
    # collars, her left over her right, and the cord sash
    e = config.fdm_pick(0.0, 0.1)
    for s, lift in ((-1, 0.0), (1, 0.1)):
        q = [(s * 1.0, -1.35, 18.95, 0.3), (s * 1.12, -2.55, 18.2, 0.4), (s * 0.45, -3.02 - lift, 17.0, 0.42), (-s * 0.5, -2.62 - lift, 15.8, 0.42), (-s * 0.95, -2.0 - lift, 15.1, 0.4)]
        ops.append(("add", band(q, (0.8, 0, 0.6 * s), t=0.27 + e), 0.05))
    ring = lambda z, a, b, r: cord([(-0.42 + a * math.sin(g), -0.72 - b * math.cos(g), z + 0.12 * math.cos(g)) for g in np.linspace(0, 2 * math.pi, 15)], [r] * 15)  # noqa: E731
    ops += [("add", ring(15.1, 1.52, 1.3, 0.3), 0.04), ("add", ring(14.6, 1.6, 1.4, 0.3), 0.04)]
    k = A(-0.9, -2.15, 14.8)
    ops += [("add", Ellipsoid(k, (0.52, 0.42, 0.48)), 0.06),
            ("add", tube([k, k + (0.2, -0.5, -0.9), k + (0.0, -0.35, -2.1), k + (0.25, -0.2, -3.3)], [0.32, 0.34, 0.36, 0.4]), 0.06),
            ("add", tube([k, k + (-0.55, -0.3, -0.8), k + (-0.7, -0.25, -1.8), k + (-0.55, -0.05, -2.6)], [0.32, 0.34, 0.36, 0.4]), 0.06)]
    # neck, craned forward
    ops.append(("add", tube([(0, -1.7, 18.2), (0, -2.1, 19.2), HEAD.p((0, 0.35, -0.9))], [0.95, 0.76, 0.85]), 0.3))
    for s in (-1, 1):
        ops.append(("add", cord([(s * 0.18, -2.62, 18.55), (s * 0.5, -2.75, 19.2), HEAD.p((s * 0.85, 0.0, -1.0))], [0.13, 0.17, 0.15]), 0.12))
    return ops


def arm_ops(s):
    """Upper sleeve, a long soaked sleeve hanging from the forearm, and the wrist."""
    sh, el, wr = SH[s], EL[s], WR[s]
    d = _n(wr - el)
    fold = Noise3(0.8, 90 + s)
    ops = [("add", Sleeve(sh, el, 0.98, 0.86, 0.13, 1.1, 1.0 + s), 0.4), ("add", Sphere(el, 0.85), 0.2), ("add", tube([el, (el + wr) / 2, wr], [0.7, 0.64, 0.47]), 0.1)]
    if s > 0:  # level forearm: the sleeve hangs from its length
        L = Loft([(*(el + d * a), 0.88, 0.85, c) for a, c in ((0.0, 0.95), (0.8, 2.0), (1.6, 3.2), (2.2, 3.9))], (0, 0, 1.0), n=16, cap=0.25)
        w = lambda X, Y, Z: 0.14 * np.sin(5.4 * ((X - el[0]) * d[0] + (Y - el[1]) * d[1]) + 0.4 * (Z - el[2]) + 1.2 * fold(X, Y, Z)) * _smoothstep(el[2] + 0.2, el[2] - 1.0, Z)  # noqa: E731
        mouth = Loft([(*(el + d * a - (0, 0, 0.1)), b, 0.4, c) for a, b, c in ((1.75, 0.35, 1.3), (2.3, 0.46, 2.6), (3.2, 0.5, 2.9))], (0, 0, 1.0), n=12, cap=0.3)
        ops += [("add", Displace(L, w, 0.16), 0.12), ("sub", mouth, 0.08), ("add", tube([el + d * 0.5, wr], [0.62, 0.47]), 0.05)]
        ends = [(el + d * 1.4 - (0, 0, 2.9), 0.7), (el + d * 2.15 - (0, 0, 3.8), 1.0)]
    else:  # raised forearm: it has slid back to the elbow
        L = Loft([(*(el * 0.55 + wr * 0.45), 0.85, 0.8, 0.85), (*el, 1.0, 0.95, 1.0), (*(el + (-0.35, 0.25, -1.6)), 1.2, 0.9, 0.9), (*(el + (-0.45, 0.4, -3.2)), 1.45, 0.75, 0.75), (*(el + (-0.35, 0.5, -4.3)), 1.55, 0.65, 0.65)], (0.35, 1.0, 0.1), n=18, cap=0.7)
        w = lambda X, Y, Z: 0.16 * np.sin(4.8 * (X * 0.95 - Y * 0.3) + 0.3 * (Z - el[2]) + 1.1 * fold(X, Y, Z * 0.5)) * _smoothstep(el[2] + 0.4, el[2] - 1.0, Z)  # noqa: E731
        ops.append(("add", Displace(L, w, 0.2), 0.15))
        ends = [(el + (-1.35, 0.85, -4.4), 0.6), (el + (0.6, 0.25, -4.4), 0.95)]
    return ops + [("add", drip(q, l), 0.12) for q, l in ends]


# ------------------------------------------------------------------ head
def face_ops():
    L, pick = HEAD, config.fdm_pick
    T = lambda pts, rs, n=5: _limb([L.p(p) for p in pts], [r * L.s for r in rs], n)  # noqa: E731
    ops = [("add", L.ell((0, 0.3, 0.45), (1.42, 1.65, 1.5)), 0.0), ("add", L.ell((0, -0.4, -0.5), (1.16, 1.17, 1.4)), 0.4), ("add", L.sphere((0, -1.0, -1.72), 0.36), 0.45)]
    for s in (-1, 1):
        ops += [("add", L.ell((s * 0.72, -0.98, -0.32), (0.42, 0.33, 0.34), rot_matrix(0, s * 20, 0)), 0.45),  # cheek bone
                ("sub", L.ell((s * 1.0, -1.12, -0.92), (0.16, 0.2, 0.36)), 0.5),
                ("sub", L.ell((s * 0.57, -1.7, 0.1), (0.46, 0.42, 0.3), rot_matrix(0, -s * 14, 0)), 0.12)]
    ops += [("add", L.cone((0, -1.38, 0.35), (0, -1.68, -0.38), 0.14, 0.17), 0.16), ("add", L.ell((0, -1.56, -0.45), (0.27, 0.2, 0.12)), 0.08)]
    mass, ops = ops, []  # the features below stay crisp: they are cut after the head is smoothed
    for s in (-1, 1):
        mass += [                ("add", T([(s * 0.2, -1.4, 0.12), (s * 0.5, -1.47, 0.36), (s * 1.02, -1.12, 0.42)], [0.07, 0.1, 0.07]), 0.12),  # slanted lids
                ("add", T([(s * 0.24, -1.38, -0.05), (s * 0.55, -1.42, -0.2), (s * 0.95, -1.12, 0.1)], [0.05, 0.07, 0.05]), 0.12),
                ("add", T([(s * 0.18, -1.36, 0.42), (s * 0.55, -1.34, 0.52), (s * 0.95, -1.06, 0.52)], [0.08, 0.1, 0.08]), 0.35),  # brow bone, shaved
                ("add", L.ell((s * 0.46, -1.24, 0.98), (0.25, 0.15, 0.13), rot_matrix(-18, -s * 14, s * 20)), 0.08)]  # and a court lady's brow smudged high above it
        ops += [("add", L.ell((s * 0.57, -1.12, 0.1), (0.42, 0.36, 0.27), rot_matrix(0, -s * 14, 0)), 0.02),  # wide eye, slit pupil
                ("sub", L.ell((s * 0.53, -1.5, 0.1), (pick(0.09, 0.12), 0.2, 0.22)), 0.02)]
    # the smile: open, cut back to the hinge of the jaw, lips drawn off the teeth
    mass.append(("add", T([(-0.82, -1.0, -0.8), (-0.45, -1.33, -1.0), (0, -1.45, -1.08), (0.45, -1.33, -1.0), (0.82, -1.0, -0.8)], [0.24, 0.32, 0.36, 0.32, 0.24]), 0.3))
    ops.append(("sub", T([(-0.84, -1.24, -0.74), (-0.46, -1.6, -1.02), (0, -1.74, -1.12), (0.46, -1.6, -1.02), (0.84, -1.24, -0.74)], [q + pick(0, 0.12) for q in (0.14, 0.21, 0.27, 0.21, 0.14)], 6), 0.06))
    for s in (-1, 1):
        ops.append(("add", L.cone((s * 0.5, -1.42, -0.78), (s * 0.5, -1.47, -1.06), pick(0.13, 0.17), pick(0.08, 0.13)), 0.02))  # fang
    # the tongue: out, down, and round toward her right, forked
    r = pick(0.27, 0.34)
    P = [L.p((0, -0.9, -1.15)), L.p((0, -1.75, -1.2)), L.p((-0.05, -2.6, -1.55)), L.p((-0.4, -3.1, -2.6)), L.p((-1.0, -3.0, -3.6)), L.p((-1.75, -3.3, -4.2)), L.p((-2.3, -4.0, -4.0))]
    ops.append(("add", Loft([(*p, r * a, r * b, r * b) for p, a, b in zip(P, (0.9, 0.95, 1.05, 1.1, 1.1, 1.1, 1.15), (1.5, 1.6, 1.6, 1.5, 1.4, 1.4, 1.2))], L.R @ A(1.0, 0, -0.2), n=26), 0.03))
    for a in ((-2.45, -4.75, -3.35), (-3.1, -4.4, -3.9)):
        ops.append(("add", cord([P[-1], (P[-1] + L.p(a)) / 2, L.p(a)], [r * 1.1, r * 1.05, pick(0.27, 0.36)]), 0.05))
    return mass, ops


def cap_ops():
    """Wet hair combed flat from a centre parting."""
    L, pick = HEAD, config.fdm_pick

    def cap(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - L.c[0], Y - L.c[1], Z - L.c[2])
        x, y, z = ((X * L.R[0, i] + Y * L.R[1, i] + Z * L.R[2, i]) / L.s for i in range(3))
        d = (np.sqrt((x / 1.62) ** 2 + ((y - 0.42) / 1.86) ** 2 + ((z - 0.5) / 1.72) ** 2) - 1) * 1.62
        ang = np.arctan2(np.abs(x), z - 0.2)
        d = d - pick(0.055, 0.02) * np.cos(7.0 * (y + 0.5 * ang)) * np.clip(ang * 1.5, 0, 1) + pick(0.17, 0.2) * np.exp(-(x / 0.14) ** 2) * (z > 0.3)
        face = np.sqrt((x / 1.22) ** 2 + ((z + 0.36) / 1.98) ** 2) - 1
        return smax(d, -np.maximum(face * 1.3, y + 0.35), 0.2) * 0.8 * L.s
    return [("add", Func(cap, L.c - 3.4, L.c + 3.4), 0.1)]


def distance(w):
    """Field of true distances to the surface of w, on every second grid point."""
    q = Field(w.lo, w.lo + w.h * (w.n - 1), 2 * w.h)
    d = w.d[::2, ::2, ::2]
    v = (distance_transform_edt(d > 0) - distance_transform_edt(d <= 0)).astype(np.float32) * q.h
    q.d[:] = 9.0
    q.d[tuple(slice(0, k) for k in v.shape)] = v[tuple(slice(0, k) for k in q.d.shape)]
    return q


def trace(f, p, d, L, off, drift):
    """A wet strand that leaves p along d and runs for length L, clinging to the surface of the distance field f at the
    height `off`. It stops 2 mm after it has lost it."""
    st, free = 0.12, 0.0
    p, d = A(*p), _n(d)
    pts = [p]
    for _ in range(int(L / st)):
        q = f.sample([p + e * s for e in np.eye(3) * 0.2 for s in (1, -1)] + [p])
        g, h = _n(q[[0, 2, 4]] - q[[1, 3, 5]] + 1e-6), q[-1]
        d = d + 0.15 * (A(0, 0, -1.0) + drift)
        if h > off:
            d = d - g * 0.12 * min(h - off, 1.2)
        else:
            d = d - g * min(0.0, d @ g)
            p = p + g * min(off - h, 0.15)
        d = _n(d)
        p = p + d * st
        free = free + st if h > off + 0.7 else 0.0
        if p[2] < WATER + 0.1 or free > 2.0:
            break
        pts.append(p)
    return np.array(pts)


def hair(w):
    """Long wet hair, traced over the finished body in clumps: each strand runs into the middle strand of its clump."""
    L, pick = HEAD, config.fdm_pick
    rng = np.random.default_rng(12)
    core = Loft([(*L.p((0, 0.9, 0.6)), 1.7, 1.3, 1.3), (*L.p((0, 1.25, -1.0)), 1.75, 1.0, 1.2), (-0.1, 0.25, 17.8, 1.7, 0.7, 1.2), (-0.35, 0.75, 15.8, 1.45, 0.55, 1.0), (-0.75, 1.3, 13.8, 1.1, 0.45, 0.9)], (0, 1.0, 0.2), n=16)
    w.add(core, 0.2)  # the mass under the strands
    D = distance(w)
    clumps = []
    for layer in pick((0, 1), (0,)):
        n = pick((9, 8), (7, 7))[layer]
        for b in np.linspace(-1, 1, n) * (1 - 0.12 * layer):
            a = b * math.radians(100)
            clumps.append((a, 0.0 + 0.6 * layer, (rng.uniform(15, 21) if layer == 0 else rng.uniform(8, 13)) * (1 - 0.3 * abs(b)), pick(0.16, 0.25) + 0.36 * layer,
                           A(0.05 * b + rng.uniform(-0.06, 0.06), 0.1, 0), math.radians(100) / n))
    for s in (-1, 1):  # before the ears, down over the breast
        clumps += [(s * math.radians(108), 0.35, 9.5 - s, 0.4, A(-s * 0.02, -0.06, 0), math.radians(9))]
    ops = []
    for a, z, ln, off, dr, da in clumps:
        P = []
        for k in pick((0, -1, 1), (0,)):
            g = a + k * da * 0.75
            root = L.p((1.5 * math.sin(g), 0.42 + 1.7 * math.cos(g), z + 0.12 * abs(k)))
            P.append(trace(D, root, L.R @ A(0.35 * math.sin(g), 0.35 * math.cos(g), -1.0), ln * (1 if k == 0 else rng.uniform(0.72, 0.92)), off + (0.12 if k == 0 else 0.0), dr))
        for i, q in enumerate(P):
            if len(q) < 25:
                continue
            u = np.linspace(0, 1, len(q))
            if i:  # drawn into the clump
                m = P[0][np.minimum(np.arange(len(q)), len(P[0]) - 1)]
                v = (0.75 * _smoothstep(0.25, 1.0, u))[:, None]
                q = q * (1 - v) + m * v
            for _ in range(12):
                q[1:-1] = 0.25 * q[:-2] + 0.5 * q[1:-1] + 0.25 * q[2:]
            k = np.unique(np.r_[np.arange(0, len(q) - 4, 7), len(q) - 1])
            r = pick(0.42 if i == 0 else 0.36, 0.64)
            R = np.maximum(r * np.interp(u[k], (0, 0.12, 0.65, 1), (0.8, 1.0, 1.0, 0.7)), pick(0.3, 0.5))
            ops.append(("add", _limb(list(q[k]), list(R), 4), 0.08))
    w.apply_ops(ops)


def comb_ops():
    """Her right hand, the comb, and the lock drawn out through its teeth."""
    L, pick = HEAD, config.fdm_pick
    wr = WR[-1]
    d = _n(A(0.85, -0.22, 0.42))
    ops = hand(wr, d, (0.35, -0.45, -0.75), (0, -1.0, 0.5), 4, (30, 34, 36, 38))
    # the lock
    P = [L.p((-1.3, -0.45, 1.0)), L.p((-1.75, -0.8, 0.1)), A(-2.75, -4.5, 19.6), A(-3.2, -5.0, 17.8), A(-2.9, -4.6, 15.6), A(-3.2, -4.3, 13.6)]
    for j in pick((-1, 0, 1), (-0.5, 0.5)):
        o = A(0.25, 0.32, 0.1) * j
        ops.append(("add", _limb([p + o * (0.7 if i in (0, 5) else 1) for i, p in enumerate(P)], [pick(q, max(q, 0.52)) for q in (0.32, 0.4, 0.4, 0.42, 0.38, 0.31)], 7), 0.05))
    # a half-moon comb across it
    c = A(-2.65, -5.35, 18.75)
    R = np.stack([_n(A(0.93, -0.3, 0.12)), _n(np.cross(A(0.12, 0.1, -1.0), A(0.93, -0.3, 0.12))), A(0, 0, 0)], 1)
    R[:, 2] = np.cross(R[:, 0], R[:, 1])
    t = pick(0.36, 0.52)

    def comb(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - c[0], Y - c[1], Z - c[2])
        x, y, z = (X * R[0, i] + Y * R[1, i] + Z * R[2, i] for i in range(3))
        q = np.maximum(np.maximum(np.hypot(x / 1.1, z) - 1.4, np.abs(y) - t), z - 1.05)
        teeth = 0.2 * np.clip(1.4 * np.cos(x * 2 * math.pi / pick(0.55, 0.9)), 0, 1) * np.clip((z + 0.5) * 6, 0, 1)
        return 0.85 * (q + teeth)
    ops.append(("add", Func(comb, c - 1.8, c + 1.8), 0.02))
    return ops


# ------------------------------------------------------------------ the bundle
def bundle_ops():
    """Swaddled child on her palm: crossed wrappings, a hood, and a face like a carved stone Jizo's."""
    pick = config.fdm_pick
    B = Local(BUNDLE, np.stack([_n(A(0.9, 0.15, 0.42)), _n(A(-0.1, -0.75, 0.6)), A(0, 0, 0)], 1))
    B.R[:, 1] = _n(B.R[:, 1] - B.R[:, 0] * (B.R[:, 1] @ B.R[:, 0]))
    B.R[:, 2] = np.cross(B.R[:, 0], B.R[:, 1])  # local x along the child, y up toward the viewer
    nz = Noise3(0.7, 21)
    ops = [("add", Displace(Loft([(*B.p((x, 0, 0)), a, a * 0.95, a) for x, a in ((-2.2, 0.55), (-1.3, 0.95), (0.0, 1.15), (1.0, 1.0), (1.4, 0.9))], B.R[:, 1], n=14), lambda X, Y, Z: 0.05 * nz(X, Y, Z), 0.06), 0.0),
           ("add", B.ell((1.8, 0.1, 0), (1.35, 1.12, 1.28)), 0.15),
           ("add", B.cone((2.4, -0.2, 0), (3.3, 0.0, 0), 0.75, 0.36), 0.25), ("sub", B.ell((1.75, 1.15, 0), (1.05, 0.55, 0.95)), 0.08), ("add", B.ell((1.72, 0.55, 0), (0.86, 0.72, 0.76)), 0.02),
           ("add", B.sphere((1.66, 1.24, 0), 0.13), 0.08), ("sub", B.cone((1.3, 1.2, -0.13), (1.3, 1.2, 0.13), 0.1), 0.04)]  # nose and mouth
    ops += [("sub", B.cone((1.92, 1.26, s * 0.18), (1.86, 1.12, s * 0.5), 0.1), 0.04) for s in (-1, 1)]  # closed eyes
    for k, (x0, x1, f0) in enumerate(((-1.9, -0.7, 1), (-1.0, 0.3, -1), (-0.1, 1.0, 1))):  # crossed wraps
        q = []
        for g in np.linspace(-math.pi, math.pi, 13):
            x = (x0 + x1) / 2 + f0 * (x1 - x0) / 2 * math.sin(g)
            a = np.interp(x, (-2.2, -1.3, 0, 1.0), (0.55, 0.95, 1.15, 1.02))
            q.append(B.p((x, a * math.cos(g), a * math.sin(g))))
        ops.append(("add", cord(q, [pick(0.21, 0.3)] * 13), 0.04))
    e = B.p((-2.35, 0, 0))
    ops += [("add", Sphere(e, 0.5), 0.08), ("add", band([(*e, 0.35), (*(e + (-0.35, -0.1, -0.7)), 0.5), (*(e + (-0.3, 0.0, -1.5)), 0.62)], (0.3, 1.0, 0)), 0.05)]
    return ops


# ------------------------------------------------------------------ shore
def rock_ops():
    r = lambda x, y, a, b, top, seed: ("add", Rock((x, y, 0.3), (a, b, 12.0), top, seed), 0.15)  # noqa: E731
    return [r(-0.6, 0.6, 5.2, 5.2, 7.0, 3), r(-3.4, -4.4, 4.0, 3.4, 3.7, 8), r(3.4, -3.6, 3.7, 3.2, 4.3, 5), r(-7.4, 2.0, 2.8, 3.8, 2.0, 21), r(-3.0, 7.0, 3.4, 2.6, 1.7, 13),
            r(-7.2, -6.0, 1.5, 1.3, 1.9, 33), r(5.2, 8.7, 1.3, 1.0, 1.6, 41)]


def shore_ops(f):
    pick = config.fdm_pick
    rng = np.random.default_rng(8)
    ops = []
    # the fisherman's straw hat, washed against the rock
    c, M = A(-3.1, -8.9, 1.5), rot_matrix(24, -12, 0)

    def hat(X, Y, Z, c=c, M=M):
        X, Y, Z = np.broadcast_arrays(X - c[0], Y - c[1], Z - c[2])
        x, y, z = (X * M[0, i] + Y * M[1, i] + Z * M[2, i] for i in range(3))
        r = np.hypot(x, y)
        h = 1.45 - 0.6 * r + 0.09 * np.cos(r * 2 * math.pi / 0.52) + 0.04 * np.cos(np.arctan2(y, x) * 22) * np.clip(r - 0.4, 0, 1)
        return 0.8 * np.maximum(np.maximum(z - h, r - 2.2), -0.5 - z)
    ops.append(("add", Func(hat, c - 2.7, c + 2.7), 0.05))
    # kelp hung over the rock and trailing in the water
    for x, y, a, n, ln in ((-7.6, -5.4, 2.6, 3, 3.2), (3.0, -7.0, -0.9, 4, 3.6), (-9.2, 4.2, 2.9, 3, 2.6), (5.4, 8.6, 0.3, 2, 2.4)):
        for j in range(n):
            g = a + (j - (n - 1) / 2) * 0.5
            o = A(math.cos(g), math.sin(g), 0)
            sd, rows = A(-o[1], o[0], 0), []
            L = ln * rng.uniform(0.8, 1.15)
            for u in np.linspace(0, 1, 8):
                p = A(x, y, 0) + o * L * u + sd * 0.35 * math.sin(5 * u + j)
                if np.hypot(p[0], p[1]) > 10.3:
                    p *= 10.3 / np.hypot(p[0], p[1])
                z = max(ground_z(f, p[0], p[1]), WATER) + 0.16
                hw = max(pick(0.33, 0.5), 0.62 * math.sin(math.pi * (0.15 + 0.8 * u)) * (1 + 0.18 * math.sin(16 * u + j)))
                rows.append((p[0], p[1], z, pick(0.26, 0.42), hw, hw))
            ops.append(("add", Loft(rows, sd, n=20, blade=True), 0.06))
    # barnacles
    for _ in range(400):
        if len(ops) > pick(48, 30):
            break
        g, q = rng.uniform(0, 2 * math.pi), rng.uniform(3, 10.5)
        x, y = q * math.cos(g), q * math.sin(g)
        z = ground_z(f, x, y)
        if not 1.1 < z < 2.7:
            continue
        r = rng.uniform(0.34, 0.5)
        ops += [("add", Cone((x, y, z - 0.2), (x, y, z + 0.22), r * 1.25, r * 0.8), 0.04), ("sub", Sphere((x, y, z + 0.22 + r * 0.85), r * 0.55), 0.03)]
    # starfish on the front rock
    c = A(0.3, -8.4, 0)
    c[2] = max(ground_z(f, c[0], c[1]), WATER) + 0.1
    for k in range(5):
        g = 0.3 + k * 2 * math.pi / 5
        e = c + A(1.25 * math.cos(g), 1.25 * math.sin(g), 0)
        e[2] = max(ground_z(f, e[0], e[1]), WATER) + 0.08
        ops.append(("add", cord([c, (c + e) / 2 + (0, 0, 0.12), e], [0.46, 0.42, pick(0.31, 0.5)]), 0.1))
    return ops


def build(seed=80):
    global TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    f = Field((-R - 0.2, -R - 0.2, -0.8), (R + 0.2, R + 0.2, 25.2), config.vox(0.08))
    X, Y, Z = f.grid()
    new = lambda: Field(f.lo, f.lo + f.h * (f.n - 1) - 1e-6, f.h)  # noqa: E731
    edge = (0.7 * (Z - 0.12 - 1.6 * np.sqrt(np.maximum(R_top - 0.2 - np.hypot(X, Y), 0)))).astype(np.float32)  # the shore rounds off to the rim
    f.apply_ops(rock_ops())
    f.d = np.maximum(f.d, 0.7 * (Z - 0.12 - 3.6 * np.sqrt(np.maximum(R_top - 0.3 - np.hypot(X, Y), 0)))).astype(np.float32)
    f.apply_ops(shore_ops(f))
    w = new()
    body = serpent(w)
    w.apply_ops(robe_ops(body) + arm_ops(-1) + arm_ops(1))
    q = new()
    mass, features = face_ops()
    q.apply_ops(mass + cap_ops())
    q.d = gaussian_filter(np.minimum(q.d, 1.5), 0.055 / f.h)  # soft creases
    q.d[q.d > 1.3] = 9.0
    q.apply_ops(features)
    w.d = np.minimum(w.d, q.d)
    del q
    g = new()  # hair falls over her and over the rock
    g.d = np.minimum(w.d, f.d)
    hair(g)
    f.d = np.minimum(f.d, w.d)
    river(f, 0.0, seed)
    f.d = np.maximum(f.d, edge)
    f.d = np.minimum(f.d, g.d)
    del g, w, edge
    q = new()
    q.apply_ops(comb_ops())
    f.d = np.minimum(f.d, q.d)
    q = new()
    q.apply_ops(bundle_ops() + hand(WR[1], (-0.12, -1.0, 0.0), (0, 0.1, 1.0), (1.0, 0, 0), 14, (20, 16, 18, 26)))
    f.d = np.minimum(f.d, q.d)
    del q
    if config.FDM:
        f.d -= 0.15  # thicker all over
    f.d = np.maximum(f.d, -0.6 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.hypot(X, Y) - np.where(Z < 2.0, R_top - 0.2, R - 0.15), f.d.shape)).astype(np.float32)
    f.fill_voids()
    f.d[np.abs(f.d) < 1e-3] = 1e-3  # no surface exactly through a grid point
    TOP = float(HEAD.p((0, 0.42, 2.2))[2])
    m = f.to_manifold().translate((0, 0, H))
    if config.QUALITY == "print":  # merge the flat runs of voxel facets, far below print resolution
        m = m.simplify(0.008)
    base, _ = textured_base(D, "rocky", seed=seed)
    out = no_specks(base + m, n=200)
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(x, 1) for x in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume()) if len(parts) > 1 else out


def measure_height(m):
    """Crown of the head above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nure_onna.py",
#  "items": [
#   {"id": "detail:nure_onna", "name": "Nure-onna", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/nure_onna.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["coast", "water"],
#     "features": ["belly scutes", "fangs", "kelp", "long forked tongue", "long wet hair", "scale texture", "serpent body", "shore rock", "straw hat", "woman's head and torso"],
#     "gear": ["bundle", "comb", "wet robe"],
#     "origin": ["japanese"],
#     "pose": ["reared from her coils on a shore rock, holding out a swaddled bundle, combing her wet hair"],
#     "race": ["nure_onna"],
#     "role": ["shore serpent"]}}
#  ]}
# ///

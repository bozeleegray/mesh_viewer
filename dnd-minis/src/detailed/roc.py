"""Roc, Gargantuan, shown on the 50 mm Large base: the giant bird of prey of Arabian and Persian folklore, so large
that it carries off elephants to feed its young. It has just landed on a crag with a seized elephant under its left
foot, wings still thrown high, and screams over the kill. Its single great egg lies beside it in a nest of whole tree
trunks. The elephant and the trunks give the scale.

Bird: a deep-chested raptor leaning forward over its prey, a heavy hooked beak open on a tongue, brow ridges, a crest
of long lances swept back from the crown, and pointed hackles down the neck. The body is shingled with separate
contour feathers laid along the surface (`_plumage`). Every flight feather is modelled (`Feather`: a curved vane with
a shaft ridge and, on resin, slanting barbs): primaries with parted tips, secondaries, and two rows of coverts on
both faces of the wing. Feathered thighs, scaled shanks, knuckled toes that follow the ground, long hooked talons,
and a fan tail braced on the rock.

Base (rocky): the split crag, the elephant on its side with trunk and tusks, the egg and the nest of trunks.

Engraved HP 248 (SRD 5.2 Roc). The design is original; the elephant and the egg are from the voyages of Sindbad.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Local, Noise3, Prim, Sphere, rot_matrix, smax
from detailed.canine import _n, _tip
from detailed.undead import Tube, spline

META = {"name": "Roc", "diam": 50.0, "size": "L", "height": 34.0, "color": (150, 112, 74)}
TAGS = {"category": "monster", "race": "roc", "creature_type": "monstrosity", "role": "apex predator",
        "weapons": ["talons", "beak"], "gear": [], "armor": "none",
        "features": ["giant bird of prey", "feathered wings", "crest", "seized elephant", "giant egg", "nest of tree trunks"],
        "pose": "landed on a crag over a seized elephant, wings raised, screaming"}
HEAD_TOP = None


class Feather(Prim):
    """A vane from the quill p along d (length L, half width w, thickness 2 t), facing n. `bend` curves it along n and
    `sweep` sideways, both as a fraction of the length reached at the tip; `point` 0 is a round tip, 1 a lance."""

    def __init__(self, p, d, n, L, w, t, bend=0.0, sweep=0.0, point=0.0, barbs=0.0):
        self.p, self.f = np.asarray(p, float), _n(np.asarray(d, float))
        self.nn = _n(np.asarray(n, float) - self.f * float(np.dot(n, self.f)))
        self.s = np.cross(self.f, self.nn)
        self.L, self.w, self.t, self.bend, self.sweep, self.point, self.barbs = L, w, t, bend, sweep, point, barbs

    def bbox(self):
        u = np.linspace(0, 1, 9)[:, None]
        q = self.p + self.f * u * self.L + (self.nn * self.bend + self.s * self.sweep) * u * u * self.L
        e = self.w + self.t + 0.25
        return q.min(0) - e, q.max(0) + e

    def __call__(self, X, Y, Z):
        x, y, z = X - self.p[0], Y - self.p[1], Z - self.p[2]
        a, b, c = (x * v[0] + y * v[1] + z * v[2] for v in (self.f, self.s, self.nn))
        u = np.clip(a / self.L, 0, 1)
        b = np.abs(b - self.sweep * u * u * self.L)
        c = np.abs(c - self.bend * u * u * self.L)
        m = 0.72 - 0.4 * self.point  # where the vane starts to narrow
        tip = np.sqrt(np.clip(1 - (np.clip(u - m, 0, 1) / (1 - m)) ** 2, 0, 1))
        hw = self.w * (0.55 + 0.45 * np.clip(u / 0.4, 0, 1)) * tip ** (1 + 0.8 * self.point)
        edge = np.maximum((b - hw) * 0.8, np.maximum(-a, a - self.L))
        th = self.t + 0.14 * np.exp(-(b / 0.24) ** 2)
        if self.barbs:
            th = th - self.barbs * (0.5 + 0.5 * np.sin(2 * math.pi * (a - 0.9 * b) / 0.62)) * np.clip((b - 0.2) / 0.2, 0, 1)
        return smax(edge, c - th, 0.12)


def _normal(f, q):
    e = f.h * 1.5
    return _n([float(f.sample([q + e * v])[0] - f.sample([q - e * v])[0]) for v in np.eye(3)])


def _ground(f, x, y, zmax):
    """Height of the topmost surface in the column at (x, y), below zmax."""
    i, j = (int(round((v - f.lo[k]) / f.h)) for k, v in ((0, x), (1, y)))
    top = int((zmax - f.lo[2]) / f.h)
    w = np.nonzero(f.d[i, j, :top] < 0)[0]
    return f.lo[2] + f.h * w[-1] if len(w) else f.lo[2] + 0.7


def _plumage(f, axis, rows, seed, t_max=8.5):
    """Shingles along a body axis. rows: (u along the axis, count, length, half width, point, lift)."""
    rng = np.random.default_rng(seed)
    A = np.asarray(axis, float)
    out, t = [], config.fdm_pick(0.3, 0.42)
    for r, (u, n, L, w, point, lift) in enumerate(rows):
        x = u * (len(A) - 1)
        i = min(int(x), len(A) - 2)
        c, ax = A[i] + (A[i + 1] - A[i]) * (x - i), _n(A[i + 1] - A[i])  # the axis runs head to tail
        e1 = _n(np.cross(ax, (1.0, 0, 0)))
        e2 = np.cross(ax, e1)
        for k in range(n):
            a = 2 * math.pi * (k + 0.5 * (r % 2) + rng.uniform(-0.12, 0.12)) / n
            q = f.surface_point(c, e1 * math.cos(a) + e2 * math.sin(a), t_max=t_max)
            if q is None:
                continue
            nr = _normal(f, q)
            d = _n(ax - nr * float(ax @ nr))
            j = rng.uniform(0.9, 1.12)
            out.append(Feather(q - nr * 0.05 - d * L * 0.2, d + nr * lift, nr, L * j, w, t, bend=-0.02, point=point))
    for p in out:
        f.add(p, k=0.1)


def _wing(sx, sh):
    """Raised, open wing: (arm ops, feathers). Laid out in span (s) and chord (c) millimetres from the shoulder."""
    fp = config.fdm_pick
    s = _n([sx * 0.46, 0.1, 0.88])
    c = np.array([sx * 0.5, 0.86, -0.1])
    c = _n(c - s * float(c @ s))
    n = np.cross(s, c) * sx  # the back (dorsal) face
    W = lambda a, b, o=0.0: sh + s * a + c * b + n * o  # noqa: E731
    D = lambda deg: s * math.cos(math.radians(deg)) + c * math.sin(math.radians(deg))  # noqa: E731
    el, wr, hd = W(5.6, 2.6), W(12.2, -0.6), W(16.0, 0.0)
    arm = [("add", Cone(sh, el, 2.0, 1.35), 0.9), ("add", Cone(el, wr, 1.35, 1.0), 0.5), ("add", Cone(wr, hd, 1.0, 0.65), 0.4),
           ("add", Ellipsoid(W(2.8, 0.6), (2.0, 1.7, 1.4), np.stack([s, c, n], 1)), 0.9),
           ("add", Ellipsoid(W(5.5, 1.4), (6.0, 2.6, 0.75), np.stack([s, c, n], 1)), 0.6),
           ("add", Cone(W(1.0, -1.0), W(11.5, -1.0), 0.75, 0.7), 1.2)]  # the skin fold along the leading edge
    t, bar = fp(0.36, 0.5), fp(0.07, 0.0)
    fe = []
    for i in range(9):  # primaries, tips parted
        u = i / 8
        fe.append(Feather(W(15.8 - 4.2 * u, 0.1, -0.12 + 0.24 * (i % 2)), D(3 + 72 * u ** 0.9), n, 12.6 - 2.6 * u,
                          0.98 + 0.2 * u, t, bend=-0.09, sweep=0.05 * sx, point=0.3, barbs=bar))
    for i in range(9):  # secondaries and tertials
        u = i / 8
        fe.append(Feather(W(11.2 - 10.4 * u, 0.6 + 1.2 * math.sin(math.pi * u), -0.12 + 0.24 * (i % 2)), D(80 + 24 * u), n,
                          9.8 - 2.6 * u, 1.15, t, bend=-0.08, barbs=bar))
    for face in (1, -1):  # coverts lie on both faces
        for L, w, o, m, b0 in ((5.6, 1.0, 0.55, 14, 0.4), (3.3, 0.9, 0.95, 14, 0.0)):
            for i in range(m):
                u = i / (m - 1)
                a = 15.6 - 14.6 * u
                b = b0 - 0.3 + 1.6 * math.sin(math.pi * np.clip((13 - a) / 12, 0, 1))
                fe.append(Feather(W(a, b, face * o), D(22 + 74 * min(1.0, u * 1.9)) + n * face * 0.02, n * face, L, w, t, bend=-0.03,
                                  point=0.1, barbs=bar))
    return arm, fe


def _foot(f, ankle, yaw, reach, zmax):
    """Four knuckled toes from the ankle that follow the ground below them, each with a long hooked talon."""
    fp = config.fdm_pick
    ops = [("add", Sphere(ankle, 1.25), 0.4)]
    for deg, L in ((-38, 0.92), (0, 1.0), (38, 0.92), (180, 0.7)):
        d = rot_matrix(0, 0, yaw + deg) @ np.array([0, -1.0, 0])
        P = [np.array(ankle, float)]
        for q, up in ((0.45, 0.95), (0.8, 0.8), (1.0, 0.55)):
            p = ankle + d * reach * L * q
            g = max(_ground(f, p[0], p[1], zmax), ankle[2] - 3.4)
            P.append(np.array([p[0], p[1], min(g + up, ankle[2] + 0.2)]))
        for i, r in enumerate((0.85, 0.75, 0.7)):
            ops += [("add", Cone(P[i], P[i + 1], r, r * 0.88), 0.2), ("add", Sphere(P[i + 1] + [0, 0, 0.1], r * 1.08), 0.15)]
        e = P[-1]
        tal = spline([e - d * 0.2, e + d * 0.95 + [0, 0, 0.45], e + d * 1.8 - [0, 0, 0.15], e + d * 2.1 - [0, 0, 1.15]], 6)
        ops.append(("add", Tube(tal, np.linspace(0.62, _tip(fp(0.3, 0.45)), len(tal))), 0.06))
    return ops


def _elephant(c):
    """An elephant on its right side: head toward +X, spine toward the bird, legs toward the viewer."""
    fp = config.fdm_pick
    fw = _n([0.96, -0.22, 0.05])
    up = _n(np.array([0.2, 0.9, 0.12]) - fw * float(np.array([0.2, 0.9, 0.12]) @ fw))
    sd = np.cross(fw, up)  # the side that lies uppermost
    M = np.stack([fw, up, sd], 1)
    E = Local(c, M)
    ops = [("add", E.ell((0, 0, 0), (4.9, 3.0, 2.6)), 0.0), ("add", E.ell((-3.0, 0.1, 0), (2.4, 2.7, 2.3)), 0.8),
           ("add", E.ell((2.9, 0.2, 0), (2.2, 2.7, 2.2)), 0.8), ("add", E.ell((5.9, 0.7, 0), (2.1, 2.2, 1.75)), 0.7)]
    for z in (-0.65, 0.65):  # the twin domes of the crown
        ops.append(("add", E.ell((6.1, 2.2, z), (1.3, 0.9, 0.8)), 0.4))
    for x, z, a, L in ((3.2, 1.2, 0.35, 4.7), (2.7, -1.2, -0.1, 4.6), (-3.4, 1.2, -0.3, 4.5), (-3.0, -1.2, 0.15, 4.6)):
        d = _n([a, -1, 0.03 * z])
        h = np.array([x, -1.4, z])
        k, q = h + d * L * 0.5 + [0.25, 0, 0], h + d * L
        ops += [("add", E.cone(h, k, 1.35, 1.05), 0.6), ("add", E.cone(k, q, 1.0, 1.0), 0.25), ("add", E.cone(q, q + d * 0.35, 1.12, 1.12), 0.15)]
        for j in (-1, 0, 1):  # toenails
            ops.append(("add", E.sphere(q + d * 0.5 + np.array([0.95, 0, 0.6 * j]), 0.32), 0.06))
    tr = spline([E.p(q) for q in ((7.3, 0.4, 0), (8.9, -0.9, -0.3), (9.7, -2.8, -0.9), (9.5, -4.8, -1.5), (8.4, -6.1, -1.7), (7.5, -5.5, -1.4))], 8)
    ops.append(("add", Tube(tr, np.linspace(1.15, 0.5, len(tr))), 0.4))
    if not config.FDM:
        for i in range(6, len(tr) - 3, 2):  # trunk rings
            r = np.linspace(1.15, 0.5, len(tr))[i]
            ops.append(("sub", Cone(tr[i] + sd * (r + 0.06) - up * 0.5 * r, tr[i] + sd * (r + 0.06) + up * 0.5 * r, 0.13), 0.05))
    for z in (-0.95, 0.95):
        tk = spline([E.p(q) for q in ((6.9, -0.7, z), (7.7, -2.1, z * 1.5), (8.9, -2.8, z * 1.75))], 6)
        ops.append(("add", Tube(tk, np.linspace(0.48, _tip(fp(0.32, 0.5)), len(tk))), 0.08))
    # the upper ear, fallen back over the shoulder
    ops += [("add", E.ell((3.9, 0.3, 2.35), (1.9, 2.3, fp(0.42, 0.55)), rot_matrix(6, 8, 12)), 0.12),
            ("sub", E.ell((3.8, 0.2, 2.95), (1.2, 1.5, 0.32), rot_matrix(6, 8, 12)), 0.2),
            ("add", E.sphere((6.75, 0.75, 1.42), 0.36), 0.05), ("add", E.ell((6.7, 1.1, 1.45), (0.65, 0.25, 0.3)), 0.12)]
    tl = spline([E.p(q) for q in ((-5.0, 0.9, 0.2), (-6.2, 0.0, -0.4), (-6.6, -1.6, -1.3))], 6)
    ops += [("add", Tube(tl, np.linspace(0.5, fp(0.34, 0.5), len(tl))), 0.2), ("add", Sphere(tl[-1], 0.6), 0.2)]
    return ops, E


def _band(f, zlo=None):
    X, Y, Z = f.grid()
    b = np.abs(f.d) < 0.45
    if zlo is not None:
        b &= np.broadcast_to(Z, f.d.shape) > zlo
    return b, [np.broadcast_to(q, f.d.shape)[b] for q in (X, Y, Z)]


def build(seed=1156):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    fp = config.fdm_pick
    h = config.vox(0.155)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_b, -R_b, H - 0.7), (R_b, R_b, H + 54.0), h)
    # ---- crag: split, tilted blocks
    n1, n2 = Noise3(2.6, seed), Noise3(0.9, seed + 1)
    rough = lambda X, Y, Z: 0.45 * n1(X, Y, Z) + 0.16 * n2(X, Y, Z)  # noqa: E731
    ops = []
    for c, e, r in (((-3.5, 7.0, 2.4), (9.5, 8.5, 3.6), (5, -4, 14)), ((-4.0, 4.6, 6.0), (6.3, 6.2, 2.7), (-6, 5, 38)),
                    ((3.5, 11.5, 3.6), (5.2, 5.0, 3.4), (8, 6, -20)), ((-12.8, 8.0, 1.6), (3.6, 4.2, 2.6), (0, 14, 55)),
                    ((3.0, -8.6, 0.4), (10.5, 5.4, 1.3), (3, -2, -10)), ((12.6, 5.0, 0.9), (3.0, 3.6, 2.0), (-10, 9, 25)),
                    ((-15.4, 1.0, 0.4), (1.6, 1.3, 1.2), (12, 9, 70)), ((16.2, -1.4, 0.3), (1.3, 1.6, 1.0), (8, -12, 20))):
        ops.append(("add", Displace(Box(P(*c), e, 0.35, rot_matrix(*r)), rough, 0.62), 0.12))
    f.apply_ops(ops)
    # ---- elephant, with wrinkled hide
    # built round the origin on a grid finer by ES, then scaled up onto the main grid
    ES, ec = 1.32, P(1.4, -8.8, 5.0)
    eo, E = _elephant(np.zeros(3))
    off = np.floor((ec + ES * (np.min([p.bbox()[0] for _, p, _ in eo], 0) - 1) - f.lo) / h).astype(int)
    g = Field((f.lo + off * h - ec) / ES, np.max([p.bbox()[1] for _, p, _ in eo], 0) + 1, h / ES)
    g.apply_ops(eo)
    b, (x, y, z) = _band(g)
    w1 = Noise3(1.1, seed + 2)
    g.d[b] += (fp(0.03, 0.02) * np.sin(9.0 * (x * E.R[0, 0] + y * E.R[1, 0]) + 5.0 * w1(x, y, z)) + 0.05 * w1(x * 2, y * 2, z * 2)).astype(np.float32)
    lo, hi = np.maximum(off, 0), np.minimum(off + g.n, f.n)
    sl = tuple(slice(a, c) for a, c in zip(lo, hi))
    sg = tuple(slice(a - o, c - o) for a, c, o in zip(lo, hi, off))
    f.d[sl] = np.minimum(f.d[sl], g.d[sg] * ES)
    # ---- nest of tree trunks round the egg
    rng = np.random.default_rng(seed)
    nc = P(-14.6, -9.4, 0.0)
    for i in range(17):
        a = 2 * math.pi * i / 17 + rng.uniform(-0.1, 0.1)
        r = 4.3 + 0.35 * (i % 3)
        m = nc + [r * math.cos(a), r * math.sin(a), 0.5 + 0.75 * (i % 3)]
        d = _n([-math.sin(a) + rng.uniform(-0.35, 0.35), math.cos(a) + rng.uniform(-0.35, 0.35), rng.uniform(-0.16, 0.22)])
        L, q = rng.uniform(2.1, 2.9), rng.uniform(0.5, 0.66)
        f.add(Cone(m - d * L, m + d * L, q, q * 0.85), k=0.1)
        if i % 2:  # a broken branch
            f.add(Cone(m + d * 0.4, m + d * 1.1 + _n(m - nc + [0, 0, 1.5]) * 1.2, 0.42, fp(0.34, 0.5)), k=0.1)
    f.add(Ellipsoid(nc + [0, 0, 0.1], (4.2, 4.2, 1.2)), k=0.4)
    f.add(Ellipsoid(nc + [0, 0, 3.5], (2.75, 2.75, 3.6), rot_matrix(12, -14, 0)), k=0.05)
    # ---- the bird: body leaning over the prey
    tail, chest, hc = P(0, 11.2, 16.2), P(0, 0.6, 20.6), P(1.0, -6.6, 29.6)
    Mb = rot_matrix(-24, 0, 0)
    K = Local(hc, rot_matrix(10, 0, 14), 1.12)
    ops = [("add", Ellipsoid(P(0, 4.0, 19.2), (4.9, 7.6, 5.0), Mb), 0.0), ("add", Ellipsoid(chest, (4.6, 4.4, 5.2), Mb), 1.4),
           ("add", Cone(P(0, 8.0, 17.6), tail, 3.6, 2.0), 1.4), ("add", Cone(P(0, -1.0, 23.2), P(0.5, -4.4, 27.2), 3.7, 2.6), 1.6),
           ("add", Cone(P(0.5, -4.4, 27.2), hc, 2.6, 2.3), 1.0)]
    ops += [("add", K.ell((0, 0.2, 0.3), (2.15, 2.7, 2.05)), 0.7), ("add", K.ell((0, -1.4, -0.1), (1.6, 1.7, 1.5)), 0.5)]
    f_b = Field(f.lo, f.lo + (f.n - 1) * h, h)  # trunk and head first, so the plumage probes meet nothing else
    f_b.apply_ops(ops)
    axis = spline([P(0.6, -5.2, 28.2), P(0.2, -2.6, 25.0), P(0, 1.0, 21.2), P(0, 6.0, 18.4), tail], 5)
    rows = [(0.03 + 0.05 * i, 13 + i, 2.5, 0.72, 0.8, 0.17) for i in range(7)]  # hackles
    rows += [(0.37 + 0.062 * i, 19 - (i > 6) * 4, 3.1, 1.0, 0.25, 0.17) for i in range(10)]
    _plumage(f_b, axis, rows, seed + 3)
    ops = []
    ank = {-1: P(-5.0, 2.0, 10.4), 1: P(0.6, -7.6, 10.3)}
    for sx, hk in ((-1, P(-4.6, 5.0, 13.2)), (1, P(3.4, -3.6, 14.2))):  # feathered thighs, then the heel
        hip = P(sx * 3.4, 3.0 - 1.4 * (sx > 0), 18.0)
        ops += [("add", Cone(hip, hk, 3.1, 1.55), 1.0)]
    wings = []
    for sx in (-1, 1):
        a, fe = _wing(sx, P(sx * 3.9, 2.6, 23.6))
        ops += a
        wings += fe
    f_b.apply_ops(ops)
    for sx, hk in ((-1, P(-4.6, 5.0, 13.2)), (1, P(3.4, -3.6, 14.2))):  # breeches over the thighs
        hip = P(sx * 3.4, 3.0 - 1.4 * (sx > 0), 18.0)
        _plumage(f_b, [hip, (hip + hk) / 2, hk], [(0.45, 11, 2.7, 0.85, 0.5, 0.12), (0.68, 10, 2.6, 0.8, 0.6, 0.12), (0.9, 9, 2.5, 0.7, 0.8, 0.1)], seed + 9 + sx, t_max=3.5)
    for q in wings:
        f_b.add(q, k=0.06)
    for i in range(9):  # fan tail
        a = math.radians(-38 + 9.5 * i)
        d = _n([math.sin(a), math.cos(a), -0.62])
        f_b.add(Feather(tail + [0.25 * (i - 4), -0.6, 0.16 * (i % 2) - 0.05 * abs(i - 4)], d, (0, 0.5, 1), 11.0 - 0.25 * abs(i - 4), 1.2, fp(0.38, 0.52),
                        bend=0.08, barbs=fp(0.07, 0)), k=0.08)
    f.d = np.minimum(f.d, f_b.d)
    del f_b
    # shanks and feet, on whatever lies below them
    for sx, hk in ((-1, P(-4.6, 5.0, 13.2)), (1, P(3.4, -3.6, 14.2))):
        an = ank[sx]
        f.add(Cone(hk, an, 1.35, 1.05), k=0.5)
        for j in range(fp(6, 4)):  # scutes down the front of the shank
            q = hk + (an - hk) * (0.3 + 0.65 * j / fp(6, 4))
            f.add(Ellipsoid(q + [0, -0.55, 0.1], (0.85, 0.75, 0.42)), k=0.08)
        f.apply_ops(_foot(f, an, -12 if sx < 0 else 10, 4.0, an[2] - 0.3))
    # ---- head: beak open in a scream
    f.apply_ops([("add", K.ell((0, -2.5, 0.15), (1.15, 1.2, 1.1)), 0.35)])  # cere
    up = spline([K.p(q) for q in ((0, -2.4, 0.3), (0, -3.9, 0.45), (0, -5.1, -0.1), (0, -5.55, -1.3), (0, -5.35, -2.0))], 6)
    f.add(Tube(up, np.interp(np.linspace(0, 1, len(up)), [0, 0.35, 0.65, 1], [1.12, 0.95, 0.68, _tip(0.32)])), k=0.12)
    lw = spline([K.p(q) for q in ((0, -1.3, -1.3), (0, -2.7, -2.1), (0, -4.0, -2.75))], 6)
    f.add(Tube(lw, np.linspace(0.95, fp(0.42, 0.5), len(lw))), k=0.25)
    f.add(Tube([K.p((0, -1.6, -1.05)), K.p((0, -2.7, -1.45)), K.p((0, -3.5, -1.55))], [0.55, 0.45, 0.36]), k=0.1)  # tongue
    for sx in (-1, 1):
        f.add(K.cone((sx * 0.9, -1.4, -0.6), (sx * 0.75, -3.0, -0.35), 0.42, 0.34), k=0.15)  # the edge of the gape
        f.sub(K.ell((sx * 1.62, -1.35, 0.55), (0.55, 0.75, 0.6)), k=0.12)
        f.add(K.sphere((sx * 1.36, -1.4, 0.55), 0.62), k=0.02)
        f.sub(K.sphere((sx * 1.98, -1.62, 0.55), 0.2), k=0.03)
        f.add(K.cone((sx * 0.95, -2.5, 0.95), (sx * 1.75, -0.3, 1.4), 0.36, 0.46), k=0.15)  # brow
        f.sub(K.ell((sx * 1.02, -3.0, 0.5), (0.3, 0.32, 0.16)), k=0.04)  # nostril
    for i, (x, z, L, el) in enumerate(((0, 2.0, 6.2, 40), (-0.8, 1.8, 5.6, 32), (0.8, 1.8, 5.6, 32), (-1.4, 1.3, 4.8, 20), (1.4, 1.3, 4.8, 20),
                                       (-1.8, 0.4, 4.0, 4), (1.8, 0.4, 4.0, 4))):  # crest
        d = K.R @ _n([x * 0.32, math.cos(math.radians(el)), math.sin(math.radians(el))])
        f.add(Feather(K.p((x, 0.3, z - 0.5)), d, K.R @ _n([x * 0.6, -0.6, 1]), L, 0.78, fp(0.36, 0.5), bend=-0.12, point=0.6), k=0.15)
    HEAD_TOP = float(K.p((0, 0.2, 2.35))[2] - H)
    # ---- keep to the base
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - Z).astype(np.float32)
    rad = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, np.where(Z < H + 0.4, rad - (R_top - 0.2), rad - (R_b - 0.1))).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    parts = (base + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


def measure_height(m):
    """Top of the skull, without the crest, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/roc.py",
#  "items": [
#   {"id": "detail:roc", "name": "Roc", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/roc.jpg", "hp": 248, "armor_class": 15, "challenge": 11.0, "stat_block": "Roc (SRD 5.1)", "engraved": "HP 248",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "coast", "desert", "grassland", "hills", "mountain", "water"],
#     "features": ["crest", "feathered wings", "giant bird of prey", "giant egg", "nest of tree trunks", "seized elephant"],
#     "pose": ["landed on a crag over a seized elephant, wings raised, screaming"],
#     "race": ["roc"],
#     "role": ["apex predator"],
#     "weapons": ["beak", "talons"]}}
#  ]}
# ///

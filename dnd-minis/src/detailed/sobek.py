"""Sobek, Medium, 25 mm base: the crocodile-headed god of the Nile in Egyptian myth, crowned with ram
horns, a sun disc and tall ostrich plumes. He strides along the reedy bank of the river, the was-sceptre
planted in his right hand and an ankh held out by its loop in his left, a sacred crocodile at his side.

Detail pass: his own body instead of the Anubis's (`anubis.god_build`), which was a smooth mannequin.
- Body: broad chest and shoulders with pectorals, a six-part belly, flanks, shoulder blades and a spine furrow;
  deltoids, biceps and forearms; thighs, kneecaps, shins and calves.
- Head: a long, heavy crocodile head with raised eyes and nostrils, a waved lip line, teeth that interlock outside
  it, and rows of keeled scutes from the brow to the nape. It rises out of a striped, three-part wig.
- Crown: a drum with a rearing cobra, waved and twisted ram horns, a rimmed sun disc and two feathered plumes.
- Dress: a broad collar of bead rows, a finely pleated kilt with a banded apron, arm bands and wristlets.

Base (earth): the river bank. Water laps at the front in ripples with a lily pad; papyrus grows behind; a small
crocodile has hauled itself out beside him.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _basis, _n
from detailed.folk import Torus, bare_foot_ops
from detailed.human import fist_ops
from detailed.undead import Tube, spline

META = {"name": "Sobek", "diam": 25.0, "size": "M", "height": 34.0, "color": (96, 110, 80)}
TAGS = {"category": "monster", "race": "sobek", "creature_type": "celestial", "role": "river god",
        "weapons": ["was-sceptre", "bite"], "gear": ["ankh", "crown", "kilt", "broad collar"], "armor": "none",
        "features": ["crocodile head", "teeth", "ram horns", "sun disc", "plumes"], "pose": "striding, sceptre planted, ankh held out"}
HEAD_TOP = None


def _limb(pts, rs, n=6):
    Q = np.array(spline(pts, n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


class Flat(Func):
    """A primitive given in a local frame (columns of M), stretched by `sc` along the local axes."""

    def __init__(self, prim, c, M, sc):
        self.p, self.c, self.M, self.sc = prim, np.asarray(c, float), np.asarray(M, float), np.asarray(sc, float)
        lo, hi = prim.bbox()
        cs = np.array([[(lo, hi)[i][0], (lo, hi)[j][1], (lo, hi)[k][2]] for i in (0, 1) for j in (0, 1) for k in (0, 1)]) * self.sc
        w = cs @ self.M.T + self.c
        super().__init__(self._d, w.min(0), w.max(0))

    def _d(self, X, Y, Z):
        d = [X - self.c[0], Y - self.c[1], Z - self.c[2]]
        q = [sum(self.M[a, i] * d[a] for a in range(3)) / self.sc[i] for i in range(3)]
        return self.p(*q) * float(self.sc.min())


def body_ops(H, J):
    """Muscled male torso, arms and legs. J: joints (world)."""
    P = lambda x, y, z: np.array([x, y, H + z])  # noqa: E731
    E = lambda x, y, z, r, k, R=None: ("add", Ellipsoid(P(x, y, z), r, R), k)  # noqa: E731
    ops = [E(0, 0.0, 14.3, (2.5, 1.85, 2.0), 0.0), E(0, -0.1, 17.0, (2.25, 1.6, 2.5), 0.9),
           E(0, 0.05, 20.4, (2.95, 1.95, 2.9), 1.0), E(0, 0.45, 22.9, (3.5, 1.35, 1.2), 0.9),
           ("add", _limb([P(0, 0.3, 22.8), P(0, 0.1, 24.6), P(0, -0.2, 26.3)], [1.6, 1.2, 1.2]), 0.8)]
    for sx in (-1, 1):
        ops += [E(sx * 1.4, -1.35, 21.75, (1.5, 0.8, 1.05), 0.3, rot_matrix(-6, sx * 14, 0)),  # chest
                E(sx * 2.35, 0.35, 20.0, (0.85, 1.25, 2.3), 0.5, rot_matrix(0, sx * 10, 0)),  # flank
                E(sx * 1.55, 1.45, 21.3, (1.05, 0.65, 1.55), 0.45, rot_matrix(0, sx * 16, 0)),  # shoulder blade
                E(sx * 0.75, 1.45, 17.6, (0.62, 0.55, 2.0), 0.4),  # small of the back
                ("add", _limb([P(sx * 0.7, 0.4, 25.0), P(sx * 2.0, 0.35, 23.9), P(sx * 3.4, 0.2, 23.2)], [0.75, 0.8, 0.75]), 0.5)]  # trapezius
        for i, z in enumerate((19.1, 17.95, 16.8)):  # belly
            ops.append(E(sx * 0.6, -1.5 + 0.05 * i, z, (0.62, 0.42, 0.6), 0.16))
        ops.append(E(sx * 1.75, -0.85, 17.4, (0.6, 0.85, 1.6), 0.35, rot_matrix(0, -sx * 12, 0)))  # side of the belly
        sh, el, wr, hd = (J[(k, sx)] for k in ("sh", "el", "wr", "hand"))
        u = _n(el - sh)
        v = _n(wr - el)
        front = _n(np.cross(np.cross(u, (0, -1.0, 0.1)), u))
        ops += [("add", Ellipsoid(sh + u * 0.55, (1.2, 1.25, 1.7), _basis(u, front)), 0.45),  # deltoid
                ("add", _limb([sh, el], [0.95, 0.72]), 0.4),
                ("add", Ellipsoid(sh + (el - sh) * 0.58 + front * 0.32, (0.72, 0.68, 1.45), _basis(u, front)), 0.25),  # biceps
                ("add", Ellipsoid(sh + (el - sh) * 0.52 - front * 0.42, (0.7, 0.6, 1.6), _basis(u, front)), 0.25),  # triceps
                ("add", Sphere(el, 0.72), 0.25),
                ("add", _limb([el, el + (wr - el) * 0.35, wr], [0.72, 0.86, 0.55]), 0.3),
                ("add", Ellipsoid(el + v * 1.1 + front * 0.2, (0.72, 0.8, 1.35), _basis(v, front)), 0.25),
                ("add", _limb([wr, hd], [0.55, 0.6]), 0.2)]
        hp, kn, an = (J[(k, sx)] for k in ("hip", "kn", "an"))
        t, s = _n(kn - hp), _n(an - kn)
        ops += [("add", _limb([hp, (hp + kn) / 2, kn], [1.65, 1.42, 0.98]), 0.6),
                ("add", Ellipsoid(hp + (kn - hp) * 0.72 + (sx * -0.45, -0.35, 0), (0.6, 0.65, 1.2), _basis(t, (0, -1, 0))), 0.25),  # teardrop
                ("add", Ellipsoid(hp + (kn - hp) * 0.66 + (sx * 0.5, -0.35, 0), (0.6, 0.65, 1.5), _basis(t, (0, -1, 0))), 0.25),
                ("add", Ellipsoid(kn + (0, -0.55, 0.05), (0.62, 0.5, 0.7)), 0.18),  # kneecap
                ("add", _limb([kn, kn + (an - kn) * 0.45, an], [0.95, 0.82, 0.55]), 0.35),
                ("add", Ellipsoid(kn + (an - kn) * 0.33 + np.cross((1.0, 0, 0), s) * 0.0 + (sx * 0.1, 0.55, 0), (0.85, 0.72, 1.75), _basis(s, (0, 1, 0))), 0.35),  # calf
                ("add", _limb([kn + (0, -0.6, -0.9), an + (0, -0.35, 0.8)], [0.4, 0.3]), 0.3)]  # shin
    return ops


def head(f, c, M, s):
    """Crocodile head. Local -Y is forward."""
    L = lambda x, y, z: c + M @ (np.array([x, y, z]) * s)  # noqa: E731
    U = np.eye(3)
    rf = config.r_feature
    gape = M @ rot_matrix(9, 0, 0)

    def snout(pts, rs, flat, k, MM=M):
        f.add(Flat(_limb([np.array(p) * s for p in pts], [r * s for r in rs]), c, MM, flat), k)
    f.add(Ellipsoid(L(0, 0.4, 0.1), np.array([1.55, 1.75, 1.2]) * s, M), 0.4)
    f.add(Box(L(0, 0.25, 0.85), np.array([1.15, 1.35, 0.42]) * s, 0.35 * s, M), 0.35)  # flat skull table
    snout([(0, -0.6, 0.45), (0, -2.2, 0.28), (0, -3.8, 0.18), (0, -5.0, 0.22), (0, -5.55, 0.22)], [0.85, 0.62, 0.5, 0.56, 0.42], (1.42, 1, 1), 0.35)  # upper jaw
    for sx in (-1, 1):  # bulge that carries the big upper teeth
        f.add(Ellipsoid(L(sx * 0.6, -3.0, 0.12), np.array([0.32, 0.6, 0.4]) * s, M), 0.25)
        f.add(Ellipsoid(L(sx * 1.05, 0.75, -0.35), np.array([0.7, 1.15, 0.85]) * s, M), 0.35)  # jaw muscle
    snout([(0, 0.6, -0.95), (0, -1.2, -0.78), (0, -3.2, -0.62), (0, -5.0, -0.55)], [0.72, 0.55, 0.42, 0.38], (1.45, 1, 1), 0.18, gape)
    # mouth: the gap between the jaws
    # teeth along both jaws, standing outside the lips
    for sx in (-1, 1):
        for j, (y, ln) in enumerate(((-5.2, 0.5), (-4.5, 0.75), (-3.8, 0.5), (-3.05, 0.85), (-2.3, 0.6), (-1.55, 0.5))):
            q = f.surface_point(L(0, y, 0.12), M @ _n(np.array([sx, 0, -0.35])), t_max=3)
            if q is not None:
                f.add(_limb([q - M @ (np.array([sx * 0.12, 0, -0.12]) * s), q + M @ (np.array([sx * 0.06, -0.04, -0.45 * ln]) * s), q + M @ (np.array([sx * 0.02, 0, -ln]) * s)],
                            [rf(0.24), rf(0.2), rf(0.08) if config.FDM else 0.11], 3), k=0.05)
        for j, (y, ln) in enumerate(((-4.85, 0.7), (-4.1, 0.5), (-2.7, 0.5), (-1.95, 0.42))):
            q = f.surface_point(c + gape @ (np.array([0, y, -0.6]) * s), M @ _n(np.array([sx, 0, 0.3])), t_max=1.6)
            if q is not None:
                f.add(_limb([q - M @ (np.array([sx * 0.12, 0, 0.1]) * s), q + M @ (np.array([sx * 0.1, 0, 0.4 * ln]) * s), q + M @ (np.array([sx * 0.06, 0, ln]) * s)],
                            [rf(0.22), rf(0.18), rf(0.08) if config.FDM else 0.11], 3), k=0.05)
        # raised eye: a lidded dome on the edge of the skull table
        e = L(sx * 0.98, -0.85, 1.05)
        f.add(Ellipsoid(e, np.array([0.5, 0.7, 0.5]) * s, M @ rot_matrix(0, 0, sx * 12)), 0.15)
        o = M @ _n(np.array([sx * 0.95, -0.5, 0.05]))
        f.sub(Ellipsoid(e + o * 0.5 * s, np.array([0.24, 0.46, 0.3]) * s, M @ rot_matrix(0, 0, sx * 12)), 0.05)
        f.add(Ellipsoid(e + o * 0.2 * s, np.array([0.3, 0.36, 0.25]) * s, M @ rot_matrix(0, 0, sx * 12)), 0.02)
        f.add(_limb([L(sx * 0.5, -1.5, 0.95), L(sx * 0.95, -1.0, 1.5), L(sx * 1.2, 0.0, 1.35), L(sx * 1.15, 1.2, 1.2)], [0.18, 0.22, 0.2, 0.2], 4), 0.15)  # brow into the table's edge
        # nostril
        f.add(Ellipsoid(L(sx * 0.3, -5.25, 0.68), np.array([0.3, 0.36, 0.24]) * s, M), 0.12)
        f.sub(Sphere(L(sx * 0.33, -5.35, 0.9), 0.15 * s), 0.05)
    # scutes: two rows of keels down the snout, rows over the skull table and nape
    for y in np.arange(-4.4, -1.2, 0.62):
        for sx in (-1, 1):
            q = f.surface_point(L(sx * 0.3, y, 0.2), M @ np.array([0, 0, 1.0]), t_max=2)
            if q is not None:
                f.add(Ellipsoid(q, np.array([0.24, 0.3, 0.14]) * s, M), 0.06)
    for y in (-0.3, 0.45, 1.15):
        for x in (-0.55, 0, 0.55):
            q = f.surface_point(L(x, y, 0.4), M @ np.array([0, 0, 1.0]), t_max=2)
            if q is not None:
                f.add(Ellipsoid(q, np.array([0.27, 0.34, 0.15]) * s, M), 0.05)
    return L


def _hammered(f, box, fn):
    """Displace the band of the field inside box (lo, hi) by fn(X, Y, Z)."""
    i0, i1 = f._window(np.asarray(box[0], float), np.asarray(box[1], float))
    sl = tuple(slice(a, b) for a, b in zip(i0, i1))
    X, Y, Z = f.grid(i0, i1)
    cur = f.d[sl]
    b = np.abs(cur) < 0.8
    Xb, Yb, Zb = (np.broadcast_to(A, cur.shape)[b] for A in (X, Y, Z))
    cur[b] = (cur[b] + fn(Xb, Yb, Zb)).astype(np.float32)


def _kilt(H, J):
    """Finely pleated kilt wrapped to the front, with a stiff banded apron panel."""
    z0, z1 = H + 9.2, H + 15.7
    ns = Noise3(2.0, 5)

    def fn(X, Y, Z):
        q = np.clip((z1 - Z) / (z1 - z0), 0, 1.05)
        cy = -0.1 - 0.42 * q
        rx, ry = 2.5 + 0.98 * q ** 0.7, 1.95 + 1.75 * q ** 0.62
        x, y = X, Y - cy
        r = (np.abs(x / rx) ** 2.6 + np.abs(y / ry) ** 2.6) ** (1 / 2.6) + 1e-6
        a = np.arctan2(x, -y)
        pl = 0.13 * np.abs(np.sin(17 * a + 0.35 * ns(X, Y, Z))) * np.clip(q * 5, 0.2, 1)
        d = (r - 1) * np.minimum(rx, ry) * 0.92 + pl
        hem = z0 + 0.55 * np.clip(np.cos(a), -0.6, 0) * -1.0
        # hollow under the hem
        return smax(smax(d, np.maximum(Z - z1, hem - Z), 0.12), -np.maximum(Z - hem - 1.0, d + config.fdm_pick(0.7, 1.1)), 0.2)
    return Func(fn, (-3.8, -4.6, z0 - 0.1), (3.8, 3.5, z1 + 0.1))


def _plume(b, M, ln, w, t):
    """Ostrich plume: a broad blade with a rib and slanting barbs, its tip curling forward."""

    def fn(X, Y, Z):
        d = [X - b[0], Y - b[1], Z - b[2]]
        u, v, z = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        q = np.clip(z / ln, 0, 1)
        v = v - 0.75 * np.clip((q - 0.65) / 0.35, 0, 1) ** 2  # curl
        half = w * (0.55 + 0.45 * np.sin(np.pi * np.clip(0.1 + 0.6 * q, 0, 1))) * np.sqrt(np.clip(1.0 - ((q - 0.82) / 0.18).clip(0, 1) ** 2, 0, 1))
        barb = 0.07 * np.clip((0.92 - q) / 0.1, 0, 1) * np.sin((z - 0.9 * np.abs(u)) * 2 * np.pi / 0.62)
        rib = 0.16 * np.exp(-(u / 0.16) ** 2)
        side = np.abs(u) - half + 0.8 * barb
        return smax(side, np.abs(v) - t / 2 - rib + barb * np.clip(np.abs(u) / 0.25, 0, 1), 0.22) * 0.8
    f = Func(lambda X, Y, Z: np.maximum(fn(X, Y, Z), np.maximum(b[2] - 0.3 - Z, Z - b[2] - ln - 0.3)), b - (2.2, 2.2, 0.4), b + (2.2, 2.2, ln + 0.5))
    return f


def crown(f, L, M, s):
    rf = config.r_feature
    up, fw = M @ np.array([0, 0, 1.0]), M @ np.array([0, -1.0, 0])
    o = L(0, 0.45, 1.15)
    f.add(Cone(o - up * 0.3, o + up * 0.75, 1.0, 0.95), k=0.12)
    for j in range(2):
        f.add(Torus(o + up * (0.2 + 0.75 * j), up, 1.02, rf(0.2)), k=0.04)
    base = o + up * 1.15
    f.add(Ellipsoid(base, (1.0, 0.8, 0.5), M), k=0.2)
    for sx in (-1, 1):  # ram horns: waved, level, twisted
        pts = [base + M @ np.array(q) for q in ((sx * 0.3, 0, 0.1), (sx * 1.3, 0, 0.42), (sx * 2.3, -0.05, 0.02), (sx * 3.3, -0.1, 0.42), (sx * 4.3, -0.15, 0.15))]
        Q = np.array(spline(pts, 7))
        rs = np.interp(np.linspace(0, 1, len(Q)), [0, 0.6, 1], [0.58, 0.46, rf(0.27)])
        f.add(Tube(Q, rs, exact=True), k=0.1)
        for i in range(2, len(Q) - 2, 2):
            t = _n(Q[i + 1] - Q[i - 1] + M @ np.array([0, 0.0, 0.25]))
            f.add(Torus(Q[i], t, rs[i] * 0.95, 0.11), k=0.05)
    dc = base + up * 2.15 + fw * 0.15
    f.add(Ellipsoid(dc, (1.62, 0.5, 1.62), M), k=0.12)  # sun disc
    f.add(Torus(dc, fw, 1.6, rf(0.24)), k=0.06)
    for sx in (-1, 1):
        PM = M @ rot_matrix(3, sx * 5, 0)
        f.add(_plume(base + M @ np.array([sx * 0.82, 0.5, -0.2]), PM @ np.diag([1.0, -1.0, 1.0]), 7.4, 0.86, config.fdm_pick(0.62, 1.0)), k=0.12)
    # rearing cobra on the drum
    cb = [o + fw * 0.95 + up * 0.0, o + fw * 1.25 + up * 0.55, o + fw * 1.05 + up * 1.15, o + fw * 1.45 + up * 1.55]
    f.add(_limb(cb, [0.3, 0.34, 0.36, rf(0.28)], 4), k=0.06)
    f.add(Ellipsoid(cb[2] + fw * 0.05 - up * 0.1, (0.55, 0.3, 0.6), M), k=0.08)


def wig(H, c, M, s):
    """Striped three-part wig: a cap behind the crocodile head, lappets on the chest and a fall down the back."""
    P = lambda x, y, z: np.array([x, y, H + z])  # noqa: E731
    ops = [("add", Ellipsoid(c + M @ np.array([0, 1.15, -0.55]) * s, (1.95, 1.4, 1.95), M), 0.0),
           ("add", Flat(_limb([(0, 1.0, 1.0), (0, 1.45, -1.4), (0, 1.6, -4.0)], [1.0, 0.85, 0.75]), P(0, 0.1, 26.0), np.eye(3), (1.9, 1, 1)), 0.6)]
    for sx in (-1, 1):
        ops.append(("add", Flat(_limb([(0, 0.95, 1.6), (0, -0.1, -0.4), (0, -1.1, -2.0), (0, -1.5, -4.3)], [0.75, 0.7, 0.58, 0.5]), P(sx * 1.75, 0.0, 25.4), rot_matrix(0, 0, sx * 14), (1.35, 1, 1)), 0.35))
    return ops


def small_croc(H):
    """The sacred crocodile, hauled out on his left with its tail curling to the back."""
    z = H + 0.95
    pts = [(6.3, -6.1, z), (6.9, -4.2, z + 0.1), (7.4, -1.8, z + 0.15), (7.6, 0.6, z + 0.1), (7.1, 3.0, z - 0.15), (5.8, 5.2, z - 0.3), (4.0, 6.6, z - 0.4), (2.2, 6.9, z - 0.45)]
    Q = np.array(spline(pts, 7))
    u = np.linspace(0, 1, len(Q))
    rs = np.interp(u, [0, 0.12, 0.25, 0.45, 0.6, 0.8, 1], [0.72, 0.78, 1.05, 1.05, 0.75, 0.55, 0.34])
    ops = [("add", Flat(Tube((Q - (0, 0, z)) , rs, exact=True), (0, 0, z), np.eye(3), (1.0, 1.0, 0.85)), 0.0)]
    d = _n(Q[0] - Q[3])
    sd = np.cross(d, (0, 0, 1.0))
    h = Q[0]
    ops += [("add", Ellipsoid(h + d * 0.2 + (0, 0, 0.1), (0.95, 1.0, 0.7), _basis((0, 0, 1), d)), 0.3),
            ("add", _limb([h + d * 0.6, h + d * 1.9 - (0, 0, 0.12), h + d * 3.0 - (0, 0, 0.12)], [0.68, 0.5, 0.46]), 0.25),
            ("add", Ellipsoid(h + d * 3.0 + (0, 0, 0.05), (0.5, 0.45, 0.42), _basis((0, 0, 1), d)), 0.15)]
    for sg in (-1, 1):
        ops += [("add", Sphere(h + d * 0.55 + sd * sg * 0.48 + (0, 0, 0.62), 0.32), 0.1),
                ("add", Sphere(h + d * 3.05 + sd * sg * 0.2 + (0, 0, 0.42), 0.18), 0.08),
                ("sub", _limb([h + d * 0.3 + sd * sg * 1.0 - (0, 0, 0.1), h + d * 1.7 + sd * sg * 0.55 - (0, 0, 0.12), h + d * 3.2 + sd * sg * 0.48 - (0, 0, 0.12)], [0.07] * 3, 4), 0.06)]
    for i, ft in ((9, 1.0), (21, -1.0)):
        t = _n(Q[i - 1] - Q[i + 1])
        for sg in (-1, 1):
            o = np.cross(t, (0, 0, 1.0)) * sg
            a = Q[i] + o * 0.8 - (0, 0, 0.1)
            e = Q[i] + o * 1.75 - t * 0.4 * ft + (0, 0, 0.05)
            w = Q[i] + o * 2.0 + t * 0.6
            w[2] = H + 0.45
            ops += [("add", _limb([a, e, w], [0.55, 0.45, 0.4], 4), 0.15)]
            for k in (-0.4, 0, 0.4):
                ops.append(("add", _limb([w, w + t * 0.75 + o * k - (0, 0, 0.05)], [0.32, config.r_feature(0.22)], 2), 0.06))
    for i in range(6, len(Q) - 3):  # back scutes: two rows, joining on the tail
        t = _n(Q[i + 1] - Q[i - 1])
        o = np.cross(t, (0, 0, 1.0))
        w = 0.42 if i < 24 else (0.24 if i < 33 else 0.0)
        for sg in ((-1, 1) if w else (0,)):
            ops.append(("add", Ellipsoid(Q[i] + o * sg * w + (0, 0, rs[i] * 0.83 - 0.02), (0.2, 0.3, config.fdm_pick(0.3, 0.24)), _basis((0, 0, 1), t)), 0.05))
        if i < 24:
            for sg in (-1, 1):
                ops.append(("add", Ellipsoid(Q[i] + o * sg * 0.88 + (0, 0, rs[i] * 0.42), (0.2, 0.28, 0.2), _basis((0, 0, 1), t)), 0.05))
    return ops


def papyrus(H, seed):
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    ops = []
    for x, y, h, lx, ly in ((-3.6, 7.6, 9.5, -0.6, 0.5), (-5.6, 6.6, 7.4, -1.3, 0.3), (-1.8, 8.6, 6.6, 0.3, 0.6), (-7.2, 5.2, 5.4, -1.0, -0.4)):
        b = np.array([x, y, H - 0.1])
        t = b + (lx, ly, h)
        ops.append(("add", _limb([b, (b + t) / 2 + (lx * -0.15, 0, 0), t], [0.6, 0.48, 0.42]), 0.15))
        ops.append(("add", _limb([t - (0, 0, 0.1), t + (0, 0, 0.55)], [0.5, 0.62], 2), 0.1))
        for j in range(9):  # umbel: a mop of rays, thick enough to print
            a = 2 * math.pi * j / 9 + rng.uniform(-0.15, 0.15)
            d = np.array([math.cos(a), math.sin(a), 0])
            ops.append(("add", _limb([t + (0, 0, 0.35), t + d * 0.75 + (0, 0, 1.35), t + d * 1.55 + (0, 0, 1.5 + 0.35 * rng.uniform())], [0.34, rf(0.3), rf(0.25)], 3), 0.12))
        for j in range(5):  # inner rays, standing up
            a = 2 * math.pi * j / 5 + 0.3
            d = np.array([math.cos(a), math.sin(a), 0])
            ops.append(("add", _limb([t + (0, 0, 0.4), t + d * 0.35 + (0, 0, 1.5), t + d * 0.75 + (0, 0, 2.2)], [0.34, rf(0.3), rf(0.25)], 3), 0.12))
        for j in range(3):  # sheath leaves at the foot
            a = 2.1 * j + x
            d = np.array([math.cos(a), math.sin(a), 0])
            ops.append(("add", _limb([b + d * 0.2, b + d * 0.65 + (0, 0, 1.5), b + d * 1.15 + (0, 0, 2.3)], [0.42, 0.36, rf(0.24)], 4), 0.1))
    return ops


def _bank(H, R_top, seed):
    nz = Noise3(2.2, seed)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        n = nz(X, Y, Z * 0)
        shore = -6.7 - 0.10 * X + 0.55 * np.sin(0.7 * X + 1) + 0.4 * n  # water in front of this line
        w = np.clip((Y - shore) / 1.1, 0, 1)
        w = w * w * (3 - 2 * w)
        ds = np.abs(Y - shore)
        water = 0.18 + 0.12 * np.sin(4.2 * (Y - shore) + 0.8 * n) * np.exp(-ds / 6)
        r = np.sqrt((X + 1.2) ** 2 + (Y + 9.0) ** 2)
        water = water + 0.07 * np.sin(5.0 * r) * np.exp(-r / 1.6)
        land = 0.85 + 0.16 * n + 0.05 * nz(X * 3, Y * 3, Z * 0 + 4)
        edge = np.clip((R_top - 0.2 - np.sqrt(X * X + Y * Y)) / 0.9, 0, 1)
        return (Z - H + 0.1 - (water * (1 - w) + land * w + 0.1) * edge) * 0.8
    return Func(fn, (-R_top, -R_top, H - 0.5), (R_top, R_top, H + 1.2))


def build(seed=7303):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rf = config.r_feature
    P = lambda x, y, z: np.array([x, y, H + z])  # noqa: E731
    J = {("sh", -1): P(-3.75, 0.1, 23.0), ("el", -1): P(-5.9, 0.9, 18.6), ("hand", -1): P(-5.5, -3.6, 16.4),
         ("sh", 1): P(3.75, 0.0, 23.0), ("el", 1): P(5.4, 0.2, 18.4), ("hand", 1): P(4.7, -4.5, 19.0),
         ("hip", -1): P(-1.45, 0.2, 13.9), ("kn", -1): P(-1.75, 0.5, 7.9), ("an", -1): P(-1.75, 3.0, 1.75),
         ("hip", 1): P(1.45, -0.1, 13.9), ("kn", 1): P(1.7, -2.5, 8.1), ("an", 1): P(1.65, -2.6, 1.75)}
    for sx in (-1, 1):
        J[("wr", sx)] = J[("el", sx)] + (J[("hand", sx)] - J[("el", sx)]) * 0.8
    f = Field((-8.6, -10.2, H - 0.3), (8.6, 7.2, H + 40.5), config.vox(config.fdm_pick(0.095, 0.104)))
    ops = body_ops(H, J)
    det = []
    for sx, fwd in ((-1, (-0.12, -1.0, 0)), (1, (0.12, -1.0, 0))):
        b, d = bare_foot_ops(J[("an", sx)], fwd, H + 0.7, s=0.92)
        ops += b
        det += d
    f.apply_ops(ops)
    f.apply_ops(det)
    # furrows: breast bone, spine, collar bones
    f.sub(_limb([P(0, -2.2, 22.3), P(0, -2.05, 20.4), P(0, -1.98, 18.0), P(0, -1.85, 16.2)], [0.16, 0.16, 0.13, 0.1]), 0.3)
    f.sub(_limb([P(0, 2.05, 23.0), P(0, 2.1, 20.5), P(0, 1.95, 17.0)], [0.2, 0.25, 0.2]), 0.35)
    f.sub(Sphere(P(0, -1.75, 17.35), 0.16), 0.1)
    # ---- broad collar: bead rows raised out of the skin round the neck
    lo, hi = P(-4.2, -3.2, 20.0), P(4.2, 3.0, 25.4)

    def collar(X, Y, Z):
        r = np.sqrt((X / 1.18) ** 2 + ((Y - 0.15) * 1.12) ** 2 + (0.72 * (Z - H - 24.6)) ** 2)
        a = np.arctan2(X, -(Y - 0.15))
        lift = 0.1 * np.clip((2.95 - r) / 0.1, 0, 1)
        for j, (r0, n) in enumerate(((1.55, 22), (1.95, 26), (2.36, 30), (2.8, 26))):
            hw = 0.23 if j < 3 else 0.3
            lift = np.maximum(lift, 0.24 * np.sqrt(np.clip(1 - ((r - r0) / hw) ** 2, 0, 1)) * (0.6 + 0.4 * np.abs(np.cos(a * n / 2))))
        return -lift * (np.abs(X) < 3.45)
    _hammered(f, (lo, hi), collar)
    # ---- kilt, belt, apron
    f.add(_kilt(H, J), k=0.08)
    bl = P(0, -0.1, 15.6)
    f.add(Flat(Torus((0, 0, 0), (0, 0, 1.0), 2.05, 0.36), bl, np.eye(3), (1.24, 1.0, 1.1)), k=0.06)
    AM = rot_matrix(-14, 0, 0)
    ac = P(0, -3.42, 12.45)

    def apron(X, Y, Z):
        d = [X - ac[0], Y - ac[1], Z - ac[2]]
        u, v, w = (AM[0, i] * d[0] + AM[1, i] * d[1] + AM[2, i] * d[2] for i in range(3))
        half = 0.72 - 0.16 * w / 3.2
        fan = 0.09 * np.abs(np.sin(2 * np.pi * u / (0.46 * half / 0.72)))
        band = np.abs(((w + 3.3) % 1.5) - 0.75) < 0.2
        return smax(smax(np.abs(u) - half, np.abs(w) - 3.25, 0.12), np.abs(v) - 0.42 + np.where(band, -0.1, fan), 0.1) * 0.85
    f.add(Func(apron, ac - (1.3, 1.6, 3.7), ac + (1.3, 1.6, 3.7)), k=0.05)
    f.add(Ellipsoid(P(0, -2.42, 15.6), (0.75, 0.32, 0.55)), k=0.05)  # buckle
    f.sub(Torus(P(0, -2.72, 15.6), (0, 1.0, 0), 0.32, 0.07), k=0.03)
    # ---- bands
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("el", sx)], J[("wr", sx)]
        u, v = _n(el - sh), _n(wr - el)
        for t in (-0.32, 0, 0.32):
            f.add(Torus(sh + (el - sh) * 0.6 + u * t, u, 1.0, 0.2), k=0.06)
        for t in (-0.3, 0, 0.3):
            f.add(Torus(wr - v * 0.25 + v * t, v, 0.62, 0.2), k=0.06)
    # ---- head, turned a little to his left
    M = rot_matrix(6, 0, 14)
    s = 1.12
    c = P(0.1, -0.75, 27.9)
    f.apply_ops(wig(H, c, M, s))

    # carve the stripes in the wig only: wherever the wig itself makes the surface
    wf = Field(f.lo + 0, f.lo + (f.n - 1) * f.h, f.h)
    wf.apply_ops(wig(H, c, M, s))
    m_ = (np.abs(f.d) < 0.6) & (np.abs(wf.d - f.d) < 0.05)
    X, Y, Z = f.grid()
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[m_] for A in (X, Y, Z))
    f.d[m_] += (0.09 * np.clip(0.4 + 1.6 * np.sin(2 * np.pi * (Zb + 0.2 * np.abs(Xb)) / 0.78), 0, 1) * np.clip((Zb - H - 21.3) / 0.4, 0, 1)).astype(np.float32)
    del wf, m_
    L = head(f, c, M, s)
    crown(f, L, M, s)
    # ---- was-sceptre
    hr = J[("hand", -1)]
    rh = config.r_haft(0.4)
    foot, top = np.array([hr[0], hr[1], H + 0.6]), np.array([hr[0], hr[1], H + 27.0])
    f.add(Tube([foot + (0, 0, 1.4), top], [rh, rh]), k=0.05)
    for sg in (-1, 1):
        f.add(_limb([foot + (0, 0, 1.7), foot + (0, sg * 0.45, 0.8), foot + (0, sg * 0.75, 0)], [rh, rh, rh], 3), k=0.08)
    f.add(_limb([top - (0, 0, 0.6), top + (0, -0.2, 0.35), top + (0, -1.3, 0.2), top + (0, -2.4, -0.7)], [0.52, 0.62, 0.48, rf(0.34)]), k=0.08)
    for sg in (-1, 1):
        f.add(_limb([top + (sg * 0.25, 0.1, 0.5), top + (sg * 0.35, 0.35, 1.7)], [0.34, rf(0.3)], 2), k=0.06)
    for z in (0.3, 0.85, 4.6, 5.1, 12.0, 12.5):
        f.add(Torus(top - (0, 0, 0.9 + z), (0, 0, 1.0), rh, 0.16), k=0.03)
    for op, q, k in sum(fist_ops(hr, (0, 0, 1.0), (-1.0, 0.25, 0.0), s=1.0, rh=rh), []):
        f.apply(q, op, k)
    # ---- ankh, held out by its loop
    hl = J[("hand", 1)]
    n = _n(np.array([0.72, -0.69, 0.0]))
    u = np.cross((0, 0, 1.0), n)
    AK = np.stack([u, n, (0, 0, 1.0)], 1)
    w = config.fdm_pick(0.34, 0.52)
    for op, q, k in sum(fist_ops(hl, n, (0.25, 0.2, 1.0), s=1.0, rh=0.4), []):
        f.apply(q, op, k)
    lc = hl + np.array([0, 0, -1.0])
    f.add(Flat(Torus((0, 0, 0), (0, 1.0, 0), 0.92, w), lc, AK, (1.0, 1.0, 1.4)), k=0.05)
    cb = lc + np.array([0, 0, -1.65])
    for q0, q1 in ((-1.55, 0), (1.55, 0)):
        f.add(Tube([cb, cb + u * q0], [w, w * 1.45], exact=True), k=0.04)
    f.add(Tube([cb, cb - (0, 0, 3.0)], [w, w * 1.5], exact=True), k=0.04)
    if config.FDM:
        f.d -= 0.08
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H + 0.1) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    HEAD_TOP = 29.6
    m_fig = f.to_manifold()
    # ---- river bank
    g = Field((-R_top, -R_top, H - 0.6), (R_top, R_top, H + 12.4), config.vox(0.1))
    g.add(_bank(H, R_top, seed))
    g.apply_ops(small_croc(H + 0.5))
    g.apply_ops(papyrus(H + 0.5, seed))
    lp = P(-6.0, -7.6, 0.28)  # lily pad with its slit, and a bud
    g.add(Flat(Sphere((0, 0, 0), 1.0), lp, np.eye(3), (1.45, 1.25, 0.32)), k=0.03)
    g.sub(Box(lp + (0.9, -0.5, 0.3), np.array([0.9, 0.12, 0.4]), 0.0, rot_matrix(0, 0, -30)), k=0.03)
    g.add(Ellipsoid(lp + (-2.0, 1.1, 0.35), (0.5, 0.5, 0.8)), k=0.08)
    for x, y, r in ((-8.6, 0.6, 0.8), (-7.7, -0.9, 0.5), (3.5, -6.0, 0.55), (-3.4, -4.6, 0.42)):
        g.add(Ellipsoid(P(x, y, 0.8), (r, r * 0.8, r * 0.6)), k=0.08)
    if config.FDM:
        g.d -= 0.08
    Xg, Yg, Zg2 = g.grid()
    g.d = np.maximum(g.d, (H - 0.5) - np.broadcast_to(Zg2, g.d.shape)).astype(np.float32)
    g.d = np.maximum(g.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.2)).astype(np.float32)
    return bevel_base(D) + g.to_manifold() + m_fig


def measure_height(m):
    """Top of the skull above the base top (crown excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sobek.py",
#  "items": [
#   {"id": "detail:sobek", "name": "Sobek", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/sobek.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["temple", "water"],
#     "features": ["crocodile head", "plumes", "ram horns", "sun disc", "teeth"],
#     "gear": ["ankh", "broad collar", "crown", "kilt"],
#     "origin": ["egyptian"],
#     "pose": ["striding, sceptre planted, ankh held out"],
#     "race": ["sobek"],
#     "role": ["river god"],
#     "weapons": ["bite", "was-sceptre"]}}
#  ]}
# ///

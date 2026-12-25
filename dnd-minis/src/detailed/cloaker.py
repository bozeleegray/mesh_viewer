"""Cloaker, Large, 50 mm base: a lurker of the deep caves that hangs like a discarded cloak until someone walks
beneath it. It has just dropped open: reared upright, its mantle spread and curling forward to wrap its prey, the
fanged face glaring out of the lining, over the bones of the last traveller who mistook it for a cloak.

The creature is one continuous sheet of hide (`Mantle`), a parametric surface sampled densely and thickened on each
side separately, so body, wings and hem are a single form:
- plan: an arc curling forward at both sides; the crown leans out over the prey and the hem billows back;
- outline: hooked peaks at the top, scalloped hem points below, two of them resting on the cave floor;
- folds of drapery fan out from the shoulders and deepen towards the hem;
- finger rays run from the shoulders to every point of the outline, ending in claws;
- lining (front): a muscular belly crossed by plates; back: a knobbed spine between rows of round eye-spots that
  pass for a cloak's buttons.
Face: slanted eyes with slit pupils under heavy brows, slit nostrils, a wide lipped maw with interlocking fangs and a
curling tongue, and a manta ray's paired head lobes. A segmented whip tail sweeps round the base and lifts a barbed sting.

Base (rocky): flowstone stalagmites, rubble, a skeleton on its back with one arm stretched towards its sword, and
its dropped lantern.

Engraved HP 78 (SRD 5.1 Cloaker).

Conventions: millimetres, Z up, the cloaker faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold, Mesh
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed import undead
from detailed.canine import _n, _tip
from detailed.grick import sword_ops
from detailed.rug_of_smothering import _lantern
from detailed.swarm_of_bats import stalagmite
from detailed.undead import Tube, spline

META = {"name": "Cloaker", "diam": 50.0, "size": "L", "height": 34.0, "color": (132, 122, 146)}
TAGS = {"category": "monster", "race": "cloaker", "creature_type": "aberration", "role": "ambusher",
        "weapons": ["bite", "tail"], "gear": ["lantern", "sword"], "armor": "none",
        "features": ["cloak body", "whip tail", "eye-spots", "fangs", "claws", "head lobes", "skeleton", "stalagmites"],
        "pose": "rearing with its mantle spread to engulf"}
HEAD_TOP = None

ARC = 1.35  # half-angle of the plan arc (rad)
RAD = 20.4 / math.sin(ARC)  # its radius: the sides reach x = +-20.4
HEM = ((0.0, 5.0), (0.22, 1.6), (0.43, -0.3), (0.63, 1.4), (0.82, 6.5), (1.0, 15.0))  # (|u|, z) of the hem points
CROWN = ((0.0, 32.5), (0.74, 39.5), (1.0, 26.5))  # (|u|, z) of the peaks
SHOULDER = (3.2, 31.0)  # flattened (|arc length|, z) that the rays and folds radiate from


def _smooth(a, b, t):
    q = np.clip((t - a) / (b - a), 0.0, 1.0)
    return q * q * (3 - 2 * q)


def _scallop(s, pts, depth):
    """Outline through the points pts, bowed by depth[i] in the middle of span i."""
    xs, zs = np.array(pts).T
    i = np.clip(np.searchsorted(xs, s, side="right") - 1, 0, len(xs) - 2)
    t = (s - xs[i]) / (xs[i + 1] - xs[i])
    return zs[i] + (zs[i + 1] - zs[i]) * t + np.asarray(depth)[i] * 4 * t * (1 - t)


class Mantle(Func):
    """The sheet of hide: samples S with unit normals N (towards the lining) and half-thicknesses front and back."""

    def __init__(self, H, seed):
        fine = 1 if config.QUALITY == "print" else 2
        nu, nv = 721 // fine, 451 // fine
        u, v = np.meshgrid(np.linspace(-1, 1, nu), np.linspace(0, 1, nv), indexing="ij")
        s, side = np.abs(u), np.where(u < 0, -1.0, 1.0)
        top = _scallop(s, CROWN, (-3.0, -1.6))
        hem = _scallop(s, HEM, (0.6, 2.0, 2.4, 2.8, 3.0))
        for c, w, dp, sd in ((0.34, 0.045, 3.4, 1), (0.72, 0.05, 4.0, -1), (0.53, 0.04, 2.6, -1), (0.9, 0.05, 3.0, 1)):
            hem = hem + dp * np.clip(1 - np.abs(s - c) / w, 0, 1) * (side == sd)  # tears in the hem
        z = top + (hem - top) * v
        a = RAD * ARC * u
        self.a, self.z = a, z
        # folds fan out from the shoulders
        da, dz = np.abs(a) - SHOULDER[0], SHOULDER[1] + 5.0 - z
        rho = np.hypot(da, dz)
        psi = np.arctan2(da, np.maximum(dz, 0.5))
        fold = 0.034 * rho * _smooth(0.22, 0.42, s) * _smooth(0.98, 0.65, s) * _smooth(0.1, 0.6, v) * np.sin(31 * psi + 0.9 * side + 0.8 * np.sin(5 * psi))
        phi = ARC * u
        r = RAD - 7.5 + fold  # flattened arc: less deep than a true circle
        x = (RAD + 0.6 * fold) * np.sin(phi)
        y = 4.5 - r * (1 - np.cos(phi)) - 4.2 * (1 - v) ** 2 * (1 - 0.6 * s ** 2) + 4.5 * v ** 2 - fold * np.cos(phi) * 0.6
        S = np.stack([x, y, H + z], -1)
        N = np.cross(np.gradient(S, axis=0), np.gradient(S, axis=1))
        N /= np.linalg.norm(N, axis=-1, keepdims=True) + 1e-12
        if N[nu // 2, nv // 2, 1] > 0:
            N = -N
        # relief
        A = np.abs(a)
        edge = _smooth(0, 0.05, 1 - s) * _smooth(0, 0.04, v) * _smooth(0, 0.04, 1 - v)
        both = np.full(s.shape, config.fdm_pick(0.56, 0.66))
        for p, q, w in self.rays():
            d, t = self._seg(A, z, p, q)
            both += w * (1 - 0.45 * t) * np.exp(-(d / 0.62) ** 2) * _smooth(0, 0.12, t)
            for tk in (0.42, 0.74):  # knuckles
                both += 0.4 * w * np.exp(-(d / 0.8) ** 2 - ((t - tk) / 0.03) ** 2)
        env = _smooth(0.0, 0.16, v) * (1 - 0.55 * _smooth(0.55, 1.0, v))
        core = np.exp(-(A / 4.3) ** 2) * env
        nz = Noise3(0.7, seed)(x, y, z)
        front = both + 2.9 * core + 0.05 * nz * edge
        back = both + 2.5 * core + 0.05 * nz * edge
        plate = np.mod((z + 0.10 * A ** 2) / 1.55, 1.0)  # belly plates, each lapping the one below
        front += 0.34 * _smooth(0.0, 0.25, plate) * (1 - 0.8 * plate) * _smooth(5.2, 3.6, A) * _smooth(18.0, 16.0, z)
        knob = np.mod(z / 2.1, 1.0) - 0.5
        back += 0.85 * np.exp(-(A / 0.85) ** 2 - (knob / 0.24) ** 2) * _smooth(31, 28, z) * _smooth(4, 7, z)
        self.spots = []
        for i in range(6):
            self.spots.append((4.6 + 0.4 * i, 28.0 - 4.0 * i, 1.45 - 0.13 * i))
        self.spots += [(15.5, 25.0, 2.6)]  # and one great eye-spot on each wing
        for sa, sz, sr in self.spots:
            d = np.hypot(A - sa, z - sz) / sr
            back += 0.42 * np.exp(-((d - 1.0) / 0.2) ** 2) + 0.55 * np.sqrt(np.clip(1 - (d / 0.62) ** 2, 0, 1))
        self.shape = s.shape
        self.S, self.N = S.reshape(-1, 3), N.reshape(-1, 3)
        self.tf, self.tb = front.ravel(), back.ravel()
        gap = np.full(s.shape, 0.12 * fine)  # sample spacing: inside the sheet the distance is to the tangent plane
        gap[[0, -1], :] = gap[:, [0, -1]] = 0.0
        self.gap = gap.ravel()
        self.tree = cKDTree(self.S, balanced_tree=False, compact_nodes=False)  # 4x faster at 3 mm than the default
        self.pick = np.arange(len(self.S)).reshape(s.shape)[::8 // fine, ::8 // fine].ravel()
        self.sparse = cKDTree(self.S[self.pick])  # for the coarse test: far queries of the full tree are very slow
        pad = 5.0
        super().__init__(self._d, self.S.min(0) - pad, self.S.max(0) + pad)

    @staticmethod
    def rays():
        """Finger rays in flattened coordinates: (from, to, height)."""
        L = RAD * ARC
        tips = [(CROWN[1][0], CROWN[1][1], 0.75), (1.0, CROWN[2][1], 0.65)] + [(s, z, 0.55) for s, z in HEM[2:]]
        return [(np.array(SHOULDER), np.array([s * L, z]), w) for s, z, w in tips]

    @staticmethod
    def _seg(A, z, p, q):
        e = q - p
        t = np.clip(((A - p[0]) * e[0] + (z - p[1]) * e[1]) / (e @ e), 0, 1)
        bow = 1.3 * np.sin(math.pi * t)  # the fingers bow outwards
        n = np.array([-e[1], e[0]]) / np.linalg.norm(e)
        return np.hypot(A - p[0] - e[0] * t - n[0] * bow, z - p[1] - e[1] * t - n[1] * bow), t

    def at(self, u, v):
        """(point, normal, front half-thickness, back half-thickness) at u in -1..1, v in 0..1."""
        i = int(round((u + 1) / 2 * (self.shape[0] - 1))) * self.shape[1] + int(round(v * (self.shape[1] - 1)))
        return self.S[i], self.N[i], self.tf[i], self.tb[i]

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        out = np.full(X.shape, 5.0, np.float32)
        b = 6  # skip blocks of b^3 voxels that lie clear of the sheet
        c = tuple(np.minimum(np.arange(0, n, b) + b // 2, n - 1) for n in X.shape)
        C = np.stack([A[np.ix_(*c)] for A in (X, Y, Z)], -1)
        half = np.linalg.norm([X[-1, 0, 0] - X[0, 0, 0], Y[0, -1, 0] - Y[0, 0, 0], Z[0, 0, -1] - Z[0, 0, 0]] / np.array(X.shape)) * b
        dist, i = self.sparse.query(C.reshape(-1, 3), workers=-1)
        near = (dist - np.maximum(self.tf, self.tb)[self.pick[i]] < half + 2.2).reshape(C.shape[:3])
        for k in range(X.shape[0]):  # slab by slab, to bound the memory
            m = near[k // b].repeat(b, 0).repeat(b, 1)[:X.shape[1], :X.shape[2]].ravel()
            if not m.any():
                continue
            P = np.stack([X[k].ravel()[m], Y[k].ravel()[m], Z[k].ravel()[m]], 1)
            dist, i = self.tree.query(P, k=4, workers=-1)
            q = P - self.S[i[:, 0]]
            h = (q * self.N[i[:, 0]]).sum(1)
            w = 1.0 / (dist + 0.02) ** 2
            w /= w.sum(1, keepdims=True)
            t = np.where(h > 0, (self.tf[i] * w).sum(1), (self.tb[i] * w).sum(1))
            row = out[k].ravel()
            lat = np.sqrt(np.maximum(dist[:, 0] ** 2 - h * h, 0.0))  # past the edge of the sheet: round it off
            row[m] = np.sqrt(h * h + np.maximum(lat - self.gap[i[:, 0]], 0.0) ** 2) - t
            out[k] = row.reshape(out[k].shape)
        return out


def _face(f, M):
    """Eyes, brows, nostrils, maw, tongue and head lobes on the upper lining."""
    fp = config.fdm_pick
    c, F, tf, _ = M.at(0.0, 0.27)
    F = _n(np.array([0, F[1], F[2]]))
    X = np.array([1.0, 0, 0])
    U = _n(np.cross(F, X))
    U = U if U[2] > 0 else -U
    P = lambda x, d, u: c + x * X + d * F + u * U  # noqa: E731
    Rf = np.stack([X, F, U], 1)
    f.add(Ellipsoid(P(0, 0.6, 0), (6.6, 4.0, 7.4), Rf), 1.6)  # the head swelling out of the lining
    f.add(Ellipsoid(P(0, 2.6, -3.2), (4.9, 2.6, 3.8), Rf), 1.2)  # muzzle

    def on(x, u, off=0.0):
        """Point on the skin at face coordinates (x, u), raised by off."""
        p = f.surface_point(P(x, 0.5, u), F, t_max=9.0)
        return (P(x, 3.0, u) if p is None else p) + off * F

    nz = Noise3(0.8, 91)
    gx, gy, gz = f.grid()
    band = (np.abs(f.d) < 0.6) & np.broadcast_to((gx / 6.5) ** 2 + (gz - c[2]) ** 2 / 75.0 < 1, f.d.shape)
    f.d[band] += 0.09 * nz(*(np.broadcast_to(a, f.d.shape)[band] for a in (gx, gy, gz))).astype(np.float32)  # leathery skin

    mu = lambda t, k=1.0: (4.0 * k * math.cos(t), -3.4 + 2.5 * k * math.sin(t) + 0.05 * (4.0 * math.cos(t)) ** 2)  # noqa: E731
    lip = [on(*mu(t), 0.0) for t in np.linspace(0, 2 * math.pi, 49)]
    deep = float(np.mean([(p - c) @ F for p in lip]))
    eyes = {}
    for sx in (-1, 1):
        eyes[sx] = on(sx * 2.95, 2.6)
    f.sub(Ellipsoid(P(0, deep, -3.1), (3.9, 3.4, 2.45), Rf), 0.35)
    f.add(Tube(lip, [fp(0.42, 0.55)] * 49), 0.4)
    for j, u0 in enumerate((5.6, 6.8, 7.9)):  # furrows across the forehead
        q = [on(x, u0 - 0.12 * abs(x) ** 1.6 + 0.15 * math.sin(2.3 * x + j), 0.0) for x in np.linspace(-2.9 + 0.3 * j, 2.9 - 0.3 * j, 15)]
        f.add(Tube(q, list(0.34 - 0.2 * np.linspace(-1, 1, 15) ** 2)), 0.35)
    # tongue
    tq = spline([P(0.2, deep - 2.6, -4.2), P(0.1, deep - 0.6, -4.3), P(-0.5, deep + 0.9, -5.0), P(-0.9, deep + 1.7, -6.6),
                 P(-0.3, deep + 2.5, -7.6)], 6)
    f.add(Tube(tq, list(np.linspace(0.95, fp(0.42, 0.55), len(tq)))), 0.15)
    # interlocking fangs
    for up, n, dt in ((True, 8, 0.0), (False, 7, 0.0)):
        for j in range(n):
            t = (math.radians(24) + math.radians(132) * j / (n - 1)) * (1 if up else -1)
            x, u = mu(t, 0.93)
            i = int(round((t % (2 * math.pi)) / (2 * math.pi) * 48))
            dd = float((lip[i] - c) @ F)
            big = 1.0 if (up and j in (2, 5)) or (not up and j in (1, 5)) else 0.0
            ln = (1.25 + 0.95 * big) * (1 if up else 0.95)
            a = P(x, dd - 0.1, u)
            b = P(x * 0.93, dd + 0.05, u - (ln if up else -ln))
            f.add(Cone(a, b, fp(0.36, 0.5) + 0.1 * big, _tip(0.12)), 0.06)
    for sx in (-1, 1):
        e = eyes[sx]
        tilt = Rf @ rot_matrix(0, -sx * 24, 0)
        f.sub(Ellipsoid(e + 0.1 * F, (2.15, 1.1, 1.45), tilt), 0.2)
        ball = e - 0.7 * F
        f.add(Sphere(ball, 1.55), 0.04)
        if not config.FDM:
            f.sub(Ellipsoid(ball + 1.55 * F - 0.1 * X * sx, (0.2, 0.32, 1.0), Rf), 0.03)  # slit pupil
        # brow above, a bag of skin below
        bq = spline([on(sx * 0.75, 1.7, 0.1), on(sx * 1.8, 3.5, 0.35), on(sx * 3.5, 4.9, 0.3), on(sx * 5.2, 5.0, 0.0), on(sx * 6.0, 4.1, -0.3)], 6)
        f.add(Tube(bq, list(np.interp(np.linspace(0, 1, len(bq)), [0, 0.4, 1], [0.42, 0.7, 0.32]))), 0.5)
        lq = spline([on(sx * 1.5, 1.0, -0.05), on(sx * 3.0, 0.85, 0.0), on(sx * 4.7, 2.1, -0.1)], 6)
        f.add(Tube(lq, [0.36] * len(lq)), 0.25)
        f.sub(Ellipsoid(on(sx * 0.62, 0.1), (0.22, 0.5, 0.55), Rf @ rot_matrix(0, sx * 25, 0)), 0.08)  # nostril
        # wrinkles running from the nose round the maw
        wq = spline([on(sx * 1.2, 0.0, -0.05), on(sx * 3.4, -0.3, 0.0), on(sx * 5.1, -1.7, -0.05), on(sx * 5.4, -4.0, -0.15)], 6)
        f.add(Tube(wq, [0.42] * len(wq)), 0.3)
        # head lobe: a flattened horn of flesh curling forward, like a manta ray's
        hq = np.array(spline([P(sx * 3.6, 0.0, 6.0), P(sx * 4.6, 1.8, 8.6), P(sx * 4.4, 4.4, 9.8), P(sx * 3.5, 6.6, 8.8)], 7))
        for off in (-0.45, 0.45):
            f.add(Tube(hq + off * X, list(np.interp(np.linspace(0, 1, len(hq)), [0, 0.35, 1], [1.3, 1.0, fp(0.45, 0.55)]))), 0.35)


def _claws(f, M):
    fp = config.fdm_pick
    for sx in (-1, 1):
        for (s, v, d, ln, r) in ((0.74, 0.0, (sx * 0.15, -0.55, 0.85), 3.6, 0.75), (1.0, 0.0, (-sx * 0.1, -0.9, 0.35), 2.6, 0.62),
                                 (1.0, 1.0, (-sx * 0.3, -0.9, -0.45), 2.6, 0.62), (0.82, 1.0, (0.0, -0.75, -0.65), 2.2, 0.58)):
            p = M.at(sx * s, v)[0]
            d = _n(d)
            hook = _n(np.array([0, -0.8, -0.6]))
            q = spline([p - 0.8 * d, p + 0.45 * ln * d, p + 0.8 * ln * d + 0.22 * ln * hook, p + 0.95 * ln * d + 0.5 * ln * hook], 5)
            f.add(Sphere(p, r * 1.25), 0.4)  # knuckle
            f.add(Tube(q, list(np.interp(np.linspace(0, 1, len(q)), [0, 0.5, 1], [r, 0.75 * r, fp(0.16, 0.5)]))), 0.1)


def _tail(f, H):
    fp = config.fdm_pick
    Z = lambda z: H + z  # noqa: E731
    Q = np.array(spline([(0, 5.6, Z(20.0)), (0, 7.4, Z(14.0)), (0, 10.4, Z(8.2)), (1.2, 14.0, Z(3.4)), (5.5, 18.0, Z(1.5)), (12.0, 17.2, Z(1.3)),
                         (17.6, 12.0, Z(1.2)), (20.3, 5.0, Z(1.2)), (20.2, -2.5, Z(1.8)), (18.6, -7.5, Z(4.6)),
                         (17.4, -9.6, Z(8.4)), (16.0, -12.0, Z(11.2))], 26))
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))]
    t = s / s[-1]
    r = 2.5 * (1 - t) ** 0.9 + 0.62
    r *= 0.3 + 0.7 * _smooth(0.0, 0.2, t)  # it grows out of the spine
    n = 38
    ph = np.mod(n * t ** 0.85, 1.0)
    r = r * (1 + 0.2 * np.sin(math.pi * ph) ** 0.6 - 0.1)
    first = True
    for p in undead.tube_chunks(Q, list(r), n=60):
        f.add(p, 0.9 if first else 0.02)
        first = False
    d = _n(Q[-1] - Q[-8])
    e = Q[-1]
    f.add(Ellipsoid(e + 0.2 * d, (1.15, 1.15, 1.15)), 0.3)  # venom bulb
    f.add(Cone(e + 0.4 * d, e + 4.2 * d + np.array([0, 0, -0.9]), 0.85, _tip(0.14)), 0.2)
    sd = _n(np.cross(d, (0, 0, 1.0)))
    for g in (-1, 1):  # barbs swept back
        f.add(Cone(e + 1.0 * d, e - 0.9 * d + g * 1.9 * sd, fp(0.5, 0.58), _tip(0.14)), 0.12)


def _remains(H):
    """The last victim: a skeleton on its back, head to the cloaker's right, one arm flung out to its sword."""
    G = H + 0.25
    ops = []
    X, Zv = np.array([1.0, 0, 0]), np.array([0, 0, 1.0])
    # body frame: local z (towards the head) -> along, local -y (front) -> up
    yaw = 10
    Rb = rot_matrix(0, 0, yaw) @ np.stack([np.array([0, -1.0, 0]), -Zv, -X], 1)
    if np.linalg.det(Rb) < 0:
        Rb[:, 0] *= -1
    al = Rb[:, 2]  # towards the head
    lat = Rb[:, 0]
    ch = np.array([-3.0, -14.6, G + 1.9])
    rb, inf = undead.ribcage_ops(ch, Rb, s=0.95)
    ops += rb
    pc = ch - al * 6.9 + np.array([0, 0, -0.9])
    pv, pinf = undead.pelvis_ops(pc, Rb, s=0.95)
    ops += undead.spine_ops([pinf["sacrum_top"]] + list(inf["spine"]) + [ch + al * 4.4 - 0.9 * Zv], -Zv)
    ops += pv
    sk = ch + al * 6.6 + np.array([0.0, -0.3, 0.2])
    Rs = Rb @ rot_matrix(0, 0, -38) @ rot_matrix(-10, 0, 0)
    so, _ = undead.skull_ops(sk, Rs, s=0.98, jaw_open=24.0)
    ops += so
    for sx in (-1, 1):
        hp = pinf["hips"][sx]
        front = (lat * sx)[1] < 0
        if front:
            kn = np.array([hp[0] + 6.0, hp[1] - 1.6, G + 4.6])
            an = np.array([hp[0] + 10.0, hp[1] - 0.6, G + 0.6])
        else:
            kn = np.array([hp[0] + 6.8, hp[1] + 1.4, G + 0.7])
            an = np.array([hp[0] + 13.0, hp[1] + 1.6, G + 0.6])
        side = lat * sx
        ops += undead.long_bone_ops(hp, kn, 0.6, side, top="head", bottom="condyle")
        ops += undead.long_bone_ops(kn, an, 0.52, side, top="plateau", bottom="knob")
        ops += undead.long_bone_ops(kn + side * 0.7, an + side * 0.5, 0.36, side, top="knob", bottom="knob")
        up = 0.35 if front else 1.0  # the bent leg's foot is planted, the other falls open
        fo = _n(np.array([1.0 - 0.8 * up, -0.55 if front else 0.35, up]))
        ops.append(("add", Ellipsoid(an + 0.25 * fo, (0.75, 0.6, 0.6)), 0.2))
        for j in range(5):
            o = side * (0.32 * (j - 2))
            k = an + 0.3 * fo + o
            ops.append(("add", Tube([k, k + 1.5 * fo + 0.5 * o, k + 2.5 * fo + 0.7 * o], [undead.rf(0.27)] * 3), 0.06))
        S = inf["shoulders"][sx]
        if front:  # reaching out along the floor
            E_, W_ = np.array([S[0] - 2.2, S[1] - 3.2, G + 0.7]), np.array([S[0] + 1.6, S[1] - 5.6, G + 0.55])
        else:  # thrown up over the chest
            E_, W_ = np.array([S[0] + 2.4, S[1] + 3.4, G + 0.8]), np.array([S[0] + 7.2, S[1] + 3.6, G + 0.6])
        ops += undead.arm_ops(S, E_, W_, side)
        fd = _n((W_ - E_) * np.array([1, 1, 0]))
        sd = np.cross(Zv, fd)
        ops.append(("add", Ellipsoid(W_ + 0.6 * fd, (0.75, 0.75, 0.45)), 0.15))
        for j in range(5):
            a = math.radians(-38 + 19 * j)
            dd = math.cos(a) * fd + math.sin(a) * sd
            k = W_ + 0.8 * fd + 1.5 * dd
            ops.append(("add", Tube([W_ + 0.7 * fd, k + 0.15 * Zv, k + 1.5 * dd - 0.15 * Zv], [undead.rf(0.27)] * 3), 0.05))
    return ops


def _fill_voids(m):
    """m without its sealed internal voids: shells of the surface that enclose a negative volume."""
    mesh = m.to_mesh()
    v, t = np.asarray(mesh.vert_properties)[:, :3], np.asarray(mesh.tri_verts).astype(np.int64)
    a = np.concatenate([t[:, 0], t[:, 1]])
    b = np.concatenate([t[:, 1], t[:, 2]])
    _, lab = connected_components(coo_matrix((np.ones(len(a)), (a, b)), shape=(len(v), len(v))), directed=False)
    p = v[t].astype(float)
    vol = np.bincount(lab[t[:, 0]], np.einsum("ij,ij->i", p[:, 0], np.cross(p[:, 1], p[:, 2])) / 6, minlength=lab.max() + 1)
    t = t[vol[lab[t[:, 0]]] > 1e-3]
    used, idx = np.unique(t, return_inverse=True)
    return Manifold(Mesh(vert_properties=np.ascontiguousarray(v[used], np.float32),
                         tri_verts=np.ascontiguousarray(idx.reshape(-1, 3), np.uint32)))


def build(seed=7878):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.16, 0.163))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 45.0), h)
    M = Mantle(H, seed)
    f.add(M, 0.0)
    _face(f, M)
    _claws(f, M)
    _tail(f, H)
    X, Y, Zg = f.grid()

    def clip(g):
        x, y, z = g.grid()
        g.d = np.maximum(g.d, (H - 0.6) - np.broadcast_to(z, g.d.shape)).astype(np.float32)
        g.d = np.maximum(g.d, np.broadcast_to(np.sqrt(x ** 2 + y ** 2), g.d.shape) - (R_top - 0.3)).astype(np.float32)
    clip(f)
    HEAD_TOP = CROWN[0][1]
    fig = f.to_manifold()
    # ---- cave floor
    rng = np.random.default_rng(seed)
    nz = Noise3(0.9, seed + 5)
    gops = [("add", stalagmite(-13.0, 15.6, H, 11.0, 0.62, seed), 0.0), ("add", stalagmite(-18.6, 9.6, H, 5.0, 0.45, seed + 1), 0.3),
            ("add", stalagmite(-6.6, 19.2, H, 4.6, 0.42, seed + 2), 0.3)]
    for _ in range(46):
        a, d, q = rng.uniform(0, 2 * math.pi), rng.uniform(16.5, 22.5), rng.uniform(0.4, 1.15)
        if math.sin(a) * d < -9 and abs(math.cos(a) * d) < 18:  # keep the remains clear
            continue
        gops.append(("add", Displace(Ellipsoid((d * math.cos(a), d * math.sin(a), H + 0.15), (q * 1.25, q, q * 0.8),
                                               rot_matrix(0, 0, rng.uniform(0, 180))), lambda X, Y, Z: 0.16 * nz(X, Y, Z), 0.16), 0.12))
    gops += sword_ops((-4.6, -20.9, H + 0.62), (8.6, -20.2, H + 0.5))
    _lantern(gops, np.array([-16.6, -6.0, H + 1.75]), 62)
    gops += _remains(H)
    g = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 15.0), config.vox(0.12))
    g.apply_ops(gops)
    clip(g)
    base, _ = textured_base(D, "rocky", seed=seed)
    m = base + g.to_manifold() + fig
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), [(round(p.volume(), 3), [round(x, 1) for x in p.bounding_box()]) for p in sorted(parts, key=lambda p: p.volume())[:-1]])
        m = max(parts, key=lambda p: p.volume())
    return _fill_voids(m)


def measure_height(m):
    """Top of the head between the wing peaks, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cloaker.py",
#  "items": [
#   {"id": "detail:cloaker", "name": "Cloaker", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/cloaker.jpg", "hp": 78, "armor_class": 14, "challenge": 8.0, "stat_block": "Cloaker (SRD 5.1)", "engraved": "HP 78",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["caves", "laboratory", "sewer", "underdark"],
#     "features": ["claws", "cloak body", "eye-spots", "fangs", "head lobes", "skeleton", "stalagmites", "whip tail"],
#     "gear": ["lantern", "sword"],
#     "pose": ["rearing with its mantle spread to engulf"],
#     "race": ["cloaker"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "tail"]}}
#  ]}
# ///

"""Mušḫuššu, Large, 50 mm base: the scaly dragon of Mesopotamian myth, beast of Marduk, which strides
along the walls of the Ishtar Gate of Babylon: a slim scaly body, the forelegs of a lion, hind legs like
the talons of an eagle, a long neck and tail, a horned viper's head with a snake's tongue and a curled
crest. It paces down the processional way as on the gate, neck upright, tail carried high, the left
foreleg leading, past a broken stretch of the glazed wall it belongs to.

Detail pass (modelled from scratch; it was a low dragon with the Young Dragon's head and spines):
- Body, neck and tail: one swept form (`Swept`) with a deep chest and a tucked belly, in lapped scales that
  follow the body and shrink with it (`lap_scales`), and broad belly scutes from throat to groin.
- Head: long flat viper's skull, slightly gaping, with almond eyes under a brow, two straight ringed horns,
  a forked tongue, and spiral curls behind the horns and down the nape.
- Forelegs: a lion's, heavy at the shoulder and forearm, short-furred, on broad paws with claws.
- Hind legs: an eagle's, scaled thigh with a fringe of feathers, bare scuted shank, hooked talons.
- Base: the paved processional way; a ruined wall of glazed brick with a rosette frieze and the spade of
  Marduk in relief, fallen bricks, and one of Nebuchadnezzar's square bricks stamped with cuneiform.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, Prim, Sphere, frame, rot_matrix
from detailed.canine import _n, _smoothstep, paw_ops
from detailed.loft import cord, curve, lock, muscle, no_specks

META = {"name": "Mušḫuššu", "diam": 50.0, "size": "L", "height": 32.0, "color": (70, 98, 140)}
TAGS = {"category": "monster", "race": "mushhushshu", "creature_type": "dragon", "role": "guardian",
        "weapons": ["bite", "claws", "talons"], "gear": ["glazed brick wall", "stamped brick"], "armor": "scale",
        "features": ["horns", "forked tongue", "curled crest", "lion forelegs", "eagle hind legs", "long neck",
                     "raised tail"],
        "pose": "striding, neck and tail raised"}
HEAD_TOP = None

# x, y, z above the base, half width, height above the line, depth below it: skull to tail tip
BODY = [(0, -13.6, 29.6, 1.15, 1.15, 1.15), (0, -12.6, 27.6, 1.2, 1.2, 1.25), (0, -11.7, 24.6, 1.35, 1.35, 1.45),
        (0, -10.6, 21.4, 1.7, 1.7, 1.95), (0, -8.4, 18.2, 2.3, 2.2, 2.9), (0, -5.0, 16.4, 2.75, 2.2, 3.7),
        (0, -1.0, 15.9, 2.75, 2.1, 3.5), (0, 3.2, 15.9, 2.45, 2.0, 2.6), (0, 7.2, 16.0, 2.45, 2.1, 2.3),
        (0, 10.4, 15.8, 1.95, 1.8, 1.9), (0.1, 13.4, 15.9, 1.4, 1.35, 1.35), (0.4, 16.4, 17.9, 1.15, 1.15, 1.15),
        (0.8, 18.1, 21.4, 1.0, 1.0, 1.0), (1.1, 18.2, 25.2, 0.88, 0.88, 0.88), (1.2, 16.6, 28.4, 0.78, 0.78, 0.78),
        (1.1, 13.9, 29.4, 0.68, 0.68, 0.68), (1.0, 11.6, 27.9, 0.6, 0.6, 0.6), (0.9, 11.5, 26.0, 0.54, 0.54, 0.54),
        (0.85, 13.0, 25.2, 0.46, 0.46, 0.46), (0.8, 14.1, 26.1, 0.38, 0.38, 0.38)]
HEAD_C, HEAD_TILT, HEAD_S = (0, -14.2, 30.6), 9.0, 1.12
# the side the beast's legs stand on: joints from the body to the foot, height above the base
FORE = {1: [(2.1, -7.0, 16.0), (3.1, -5.9, 10.8), (3.2, -10.2, 5.0), (3.2, -11.3, 1.3)],
        -1: [(-2.1, -5.6, 16.0), (-3.1, -2.9, 10.6), (-3.2, -3.5, 4.8), (-3.2, -4.4, 1.3)]}
HIND = {1: [(1.8, 8.6, 15.6), (3.2, 6.8, 10.6), (3.1, 12.4, 6.8), (3.1, 11.4, 1.0)],
        -1: [(-1.8, 7.6, 15.6), (-3.2, 3.4, 10.7), (-3.1, 7.6, 6.2), (-3.1, 5.4, 1.0)]}


class Swept(Prim):
    """Tube with an egg-shaped section along a spline (rows as BODY). coords() gives each point the
    conformal coordinates (length / radius, angle from the back) in which equal scales stay in proportion."""

    def __init__(self, rows, dorsal=None):
        n = int(np.linalg.norm(np.diff(np.asarray(rows)[:, :3], axis=0), axis=1).sum() / 0.08) + 2
        q = curve(rows, n)
        self.c, self.r = q[:, :3], q[:, 3:]
        T = np.gradient(self.c, axis=0)
        self.T = T / np.linalg.norm(T, axis=1)[:, None]
        U = np.cross((1.0, 0, 0), self.T) if dorsal is None else np.broadcast_to(np.asarray(dorsal, float), T.shape)
        U = U - (U * self.T).sum(1)[:, None] * self.T
        self.U = U / np.linalg.norm(U, axis=1)[:, None]
        self.S = np.cross(self.T, self.U)
        ds = np.r_[0.0, np.linalg.norm(np.diff(self.c, axis=0), axis=1)]
        self.s = np.cumsum(ds)
        self.t = np.cumsum(ds / self.r.mean(1))
        self.tree = cKDTree(self.c)

    def bbox(self):
        m = self.r.max(1)[:, None]
        return (self.c - m).min(0), (self.c + m).max(0)

    def coords(self, P):
        """(distance, sample index, angle from the back in -pi..pi) of points P."""
        _, j = self.tree.query(P, workers=-1)
        v = P - self.c[j]
        a, u, q = ((v * A[j]).sum(1) for A in (self.S, self.U, self.T))
        ra, rb = self.r[j, 0], np.where(u > 0, self.r[j, 1], self.r[j, 2])
        rc = 0.8 * np.minimum(ra, rb)
        k0 = np.sqrt((a / ra) ** 2 + (u / rb) ** 2 + (q / rc) ** 2)
        k1 = np.sqrt((a / ra ** 2) ** 2 + (u / rb ** 2) ** 2 + (q / rc ** 2) ** 2) + 1e-6
        return np.where(k0 < 0.25, -0.75 * np.minimum(ra, rb), k0 * (k0 - 1) / k1), j, np.arctan2(a, u)

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        return self.coords(P)[0].reshape(X.shape)


def scale_height(t, th, n_round, belly):
    """Relief 0..1 of overlapping round-ended scales, n_round to the circumference, tips toward +t; `belly`
    (0..1) fades to broad scutes across the underside."""
    dth = 2 * math.pi / n_round
    dt = dth * 0.72
    k0 = np.floor(t / dt)
    h = np.zeros_like(t)
    done = np.zeros(t.shape, bool)
    for back in (2, 1, 0):  # the scale rooted nearest the head lies on top
        k = k0 - back
        x = (t - k * dt) / (2.35 * dt)
        off = 0.5 * np.mod(k, 2)
        y = (th / dth - off) - np.round(th / dth - off)
        inside = (np.abs(y) / 0.56) ** 2.4 + np.clip((x - 0.35) / 0.65, 0, None) ** 2 < 1
        m = inside & ~done
        h[m] = (0.2 + 0.8 * x[m]) * (1 - 0.35 * (y[m] / 0.5) ** 2)
        done |= m
    p = np.mod(t / (dt * 1.5) + 0.25 * np.cos(th), 1.0)
    plate = np.clip(p / 0.8, 0, 1) * (1 - _smoothstep(0.84, 1.0, p))
    return h * (1 - belly) + plate * belly


def head_ops(C, R, s):
    """Viper's head with the mouth a little open. Returns (body ops, detail ops, eye seats, crown)."""
    P = lambda q: C + s * (R @ np.asarray(q, float))  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(q), np.asarray(rad, float) * s, R if rr is None else R @ rr)  # noqa: E731
    rf = config.r_feature
    hinge = np.array([0, 0.5, -0.55])
    Rj = rot_matrix(11, 0, 0)
    J = lambda q: hinge + Rj @ (np.asarray(q, float) - hinge)  # noqa: E731
    up = [(0, 1.3, 0.0, 1.15, 0.9, 0.8), (0, 0.2, 0.15, 1.6, 0.95, 0.75), (0, -1.5, 0.15, 1.45, 0.9, 0.6),
          (0, -3.0, 0.05, 1.15, 0.8, 0.5), (0, -4.3, -0.05, 1.0, 0.72, 0.45), (0, -5.0, -0.12, 0.78, 0.52, 0.4)]
    lo = [(0, 0.9, -0.7, 1.15, 0.4, 0.55), (0, -1.0, -0.8, 1.25, 0.32, 0.62), (0, -2.9, -0.85, 1.0, 0.3, 0.58),
          (0, -4.5, -0.8, 0.72, 0.28, 0.48)]
    tr = lambda rows, g=lambda q: q: [(*P(g(r[:3])), *(np.array(r[3:]) * s)) for r in rows]  # noqa: E731
    body = [("add", Swept(tr(up), R @ np.array([0, 0, 1.0])), 0.5), ("add", Swept(tr(lo, J), R @ Rj @ np.array([0, 0, 1.0])), 0.2)]
    det, eyes = [], []
    for sx in (-1, 1):
        body += [("add", E((sx * 1.1, 0.35, -0.35), (0.75, 1.15, 0.8), rot_matrix(0, 0, sx * 12)), 0.45),  # venom gland and jaw angle
                 ("add", E((sx * 0.85, -1.35, 0.8), (0.42, 1.25, 0.32), rot_matrix(-6, sx * 14, sx * 10)), 0.25),  # brow
                 ("add", E((sx * 0.5, -4.5, 0.42), (0.34, 0.5, 0.3)), 0.2)]  # nostril
        det.append(("sub", Sphere(P((sx * 0.66, -4.92, 0.46)), 0.17 * s), 0.05))
        eyes.append((P((sx * 0.4, -1.55, 0.35)), R @ _n((sx * 1.0, -0.22, 0.16))))
        # straight upright horns, ringed at the foot
        a, b, c = (P((sx * x, y, z)) for x, y, z in ((0.62, 0.15, 0.7), (0.8, 0.45, 3.0), (0.72, 1.35, 5.5)))
        h = curve([(*a, 0.62), (*b, 0.5), (*c, 0.24)], 12)
        det.append(("add", cord(h[:, :3], [max(v, config.fdm_pick(0.24, 0.5)) for v in h[:, 3]]), 0.2))
        for i in (2, 3, 4, 5):
            u, v, w = frame(h[i + 1, :3] - h[i - 1, :3])
            det.append(("add", Ellipsoid(h[i, :3], (h[i, 3] + 0.13, h[i, 3] + 0.13, 0.15), np.stack([u, v, w], 1)), 0.06))
        # fangs
        for y, L in ((-4.1, 0.75), (-3.3, 0.5), (-2.6, 0.4)):
            q = np.array([sx * (0.86 + 0.12 * (y + 4.1)), y, -0.3])
            det.append(("add", Cone(P(q), P(q + (0, 0.05, -L)), rf(0.2), config.r_feature(0.1) * 0.6), 0.05))
    # forked tongue, out over the lower lip
    tg = [P(J((0, -2.2, -0.45))), P(J((0, -4.4, -0.35))), P(J((0, -6.0, -0.55)))]
    det.append(("add", cord(tg, [rf(0.36), rf(0.34), rf(0.3)]), 0.08))
    for sx in (-1, 1):
        det.append(("add", cord([tg[2], P(J((sx * 0.4, -6.9, -0.5))), P(J((sx * 0.95, -7.6, -0.05)))], [rf(0.3), rf(0.27), rf(0.2)]), 0.06))
    return body, det, eyes, P((0, 0.0, 1.05))


def curl(c, a, b, r0, turns=1.45, t=0.3, lift=None):
    """Spiral curl centred on c in the plane of a (start direction) and b, r0 across the outside."""
    n = 26
    lift = np.zeros(3) if lift is None else np.asarray(lift, float)
    pts = []
    for u in np.linspace(0, 1, n):
        w = 2 * math.pi * turns * u
        pts.append(c + (np.asarray(a) * math.cos(w) + np.asarray(b) * math.sin(w)) * r0 * (1 - 0.86 * u) + lift * u)
    return cord(pts, np.linspace(t, t * 0.95, n))


def crest_ops(body, H):
    """Curls behind the horns and down the nape."""
    ops = []
    t = config.fdm_pick(0.31, 0.42)
    for i, (s, r0) in enumerate(((0.0, 1.25), (2.1, 1.2), (4.1, 1.1), (6.0, 1.0), (7.8, 0.9))):
        j = int(np.searchsorted(body.s, s))
        T, U, S = body.T[j], body.U[j], body.S[j]
        c = body.c[j] + U * (body.r[j, 1] + r0 * 0.5)
        ops.append(("add", Ellipsoid(c - U * 0.1, (config.fdm_pick(0.42, 0.6), r0 * 0.95, r0 * 0.95), np.stack([S, U, T], 1)), 0.2))
        for sx in (-1, 1):  # the coil shows on both faces of the lock
            ops.append(("add", curl(c + S * sx * config.fdm_pick(0.3, 0.45), -T, U, r0 - t * 0.4, t=t, lift=S * sx * 0.12), 0.04))
    return ops


def talon_foot(c, ground, sx, yaw):
    """Eagle's foot: three splayed jointed toes and a hind toe, knuckled, with hooked talons."""
    ops = [("add", Ellipsoid(c, (0.95, 1.0, 0.8)), 0.3)]
    for ang, L in ((-34, 2.6), (0, 3.0), (34, 2.6), (180, 1.7)):
        a = math.radians(ang + yaw)
        d = np.array([math.sin(a), -math.cos(a), 0.0])
        p = [c - (0, 0, 0.1), np.r_[(c + d * L * 0.5)[:2], ground + 0.95], np.r_[(c + d * L)[:2], ground + 0.5]]
        ops.append(("add", cord(p, [0.6, 0.55, 0.5]), 0.2))
        for q in (p[1], p[2]):
            ops.append(("add", Sphere(q, 0.62), 0.12))
        k = p[2] + (0, 0, 0.12)
        ops.append(("add", cord([k, k + d * 0.95 + (0, 0, 0.22), k + d * 1.7 + (0, 0, -0.4)], [0.45, 0.38, config.fdm_pick(0.2, 0.42)]), 0.06))
    return ops


def leg_parts(H):
    """(body ops, detail ops, forelimb sweeps, hind limb sweeps)."""
    Z = lambda J: [np.array([x, y, H + z]) for x, y, z in J]  # noqa: E731
    ops, det, fores, hinds = [], [], [], []
    for sx in (1, -1):
        sh, el, wr, pw = Z(FORE[sx])
        lim = Swept([(*sh, 1.6, 1.9, 1.9), (*el, 1.25, 1.35, 1.4), (*((el * 0.62 + wr * 0.38) + (0, -0.1, 0)), 1.2, 1.35, 1.3),
                     (*wr, 0.95, 0.95, 0.95), (*pw, 1.0, 1.0, 1.0)], (0, -1.0, 0))
        fores.append(lim)
        ops += [("add", muscle(sh + (sx * 0.35, 0.3, 1.0), el + (0, -0.3, 0.8), 1.5, 2.0), 0.8),  # shoulder and upper arm
                ("add", lim, 0.6), ("add", Sphere(el + (0, 0.55, 0.1), 0.95), 0.5)]  # elbow
        for i, (u, L) in enumerate(((0.0, 1.9), (0.22, 1.7), (0.45, 1.4))):  # feathering behind the elbow
            q = el * (1 - u) + wr * u
            det.append(("add", lock(q + (sx * 0.1, 0.85 - 0.1 * i, 0.3), (0, 0.8, -0.6), L, 0.5, (0, 0.5, 0.6), (0, 0.1, -1.0), t=0.4), 0.15))
        pb, pd = paw_ops(np.array([pw[0], pw[1] - 1.15, H - 0.05]), (sx * 0.06, -1.0, 0), (0, 0, 1.0), s=1.85, front=False, side=sx)
        ops += pb
        det += pd
        hp, kn, hk, ft = Z(HIND[sx])
        lim = Swept([(*hp, 1.7, 2.2, 2.2), (*kn, 1.3, 1.5, 1.5), (*(kn * 0.4 + hk * 0.6), 0.95, 1.05, 1.05), (*hk, 0.8, 0.85, 0.85),
                     (*(hk * 0.5 + ft * 0.5), 0.68, 0.7, 0.7), (*ft, 0.78, 0.8, 0.8)], (0, -1.0, 0.25))
        hinds.append(lim)
        ops += [("add", muscle(hp + (sx * 0.5, 0.2, 0.8), kn + (0, 0.5, -0.2), 1.6, 2.6), 0.9), ("add", lim, 0.5),
                ("add", muscle(kn + (0, 0.5, 0.4), hk + (0, -0.9, 0.7), 0.95, 1.35, 0.55), 0.6)]  # drumstick
        ops += talon_foot(ft, H, sx, sx * 6)
        # feathers fringing the back of the drumstick, over the hock
        for i, u in enumerate((0.1, 0.32, 0.54, 0.76, 0.95)):
            q = kn * (1 - u) + hk * u
            for side in (-1, 1):
                det.append(("add", lock(q + (side * 0.55, 0.35, -0.35 + 0.1 * i), (side * 0.12, 0.75, -0.75), 2.5 - 0.22 * i, 0.55,
                                        (0, 0.5, 0.5), (0, 0.25, -1.0), t=0.36), 0.1))
        for k in np.linspace(0.12, 0.86, config.fdm_pick(9, 6)):  # scutes down the front of the shank
            q = hk * (1 - k) + ft * k
            det.append(("add", Ellipsoid(q + (0, -0.38, 0), (0.62, 0.5, 0.3), rot_matrix(-22, 0, 0)), 0.05))
    return ops, det, fores, hinds


def skin(f, body, fores, hinds, H, seed):
    """Lapped scales on the body and thighs, belly scutes, short hair on the lion's forelegs."""
    idx = np.nonzero(np.abs(f.d) < 0.45)
    P = f.lo + f.h * np.stack(idx, 1).astype(float)
    parts = [body] + hinds + fores
    D = [q.coords(P) for q in parts]
    dist = np.stack([d[0] for d in D], 1)
    dist[:, 0] -= 0.25
    own = dist.argmin(1)
    disp = np.zeros(len(P))
    for i, q in enumerate(parts):
        m = own == i
        j, th = D[i][1][m], D[i][2][m]
        if i < 5:
            n = config.fdm_pick((18, 14, 14, 14, 14)[i], (14, 11, 11, 11, 11)[i])
            t = q.t[j] + ((P[m] - q.c[j]) * q.T[j]).sum(1) / q.r[j].mean(1)
            belly = np.zeros(len(j))
            fade = np.ones(len(j))
            if i == 0:
                belly = _smoothstep(math.radians(128), math.radians(142), np.abs(th)) * _smoothstep(42.0, 38.0, q.s[j])
            elif i > 2:  # the lion's forearm is furred, not scaled
                fade = _smoothstep(H + 10.2, H + 11.6, P[m][:, 2])
            else:  # bare shank below the hock
                fade = _smoothstep(H + 6.2, H + 7.2, P[m][:, 2])
            amp = np.clip(0.105 * q.r[j].mean(1), 0.13, 0.26) * config.fdm_pick(1.0, 1.15)
            disp[m] = -amp * fade * (scale_height(t, th, n, belly) - 0.45)
        if i > 2:  # short pointed tufts, lying down the leg in staggered rows
            z = P[m][:, 2]
            wob = 0.35 * Noise3(1.6, seed)(*P[m].T)
            row = q.s[j] / 1.5 + wob
            k = np.floor(row)
            x = row - k
            y = np.mod(th / (2 * math.pi) * 9 + 0.5 * np.mod(k, 2) + wob, 1.0) - 0.5
            tuft = (0.25 + 0.75 * x) * np.clip(1 - np.abs(y) / (0.56 - 0.42 * x * x), 0, 1) ** 0.6
            w = _smoothstep(H + 11.6, H + 10.2, z) * _smoothstep(H + 1.9, H + 2.8, z)
            disp[m] -= config.fdm_pick(0.2, 0.17) * (tuft - 0.4) * w
    f.d[idx] = (f.d[idx] + disp).astype(np.float32)


def skull_scales(f, skull, C, R):
    """Small scales over the crown and cheeks, fading out toward the bare snout."""
    idx = np.nonzero(np.abs(f.d) < 0.35)
    P = f.lo + f.h * np.stack(idx, 1).astype(float)
    L = (P - C) @ R / HEAD_S  # head frame: -y is forward
    m = (L[:, 1] > -4.0) & (L[:, 1] < 2.2) & (np.abs(L[:, 0]) < 2.4) & (L[:, 2] > -1.6) & (L[:, 2] < 1.6)
    idx, P, L = tuple(i[m] for i in idx), P[m], L[m]
    _, j, th = skull.coords(P)
    w = _smoothstep(-3.6, -1.6, L[:, 1]) * _smoothstep(2.2, 1.2, L[:, 1]) * _smoothstep(-1.5, -0.9, L[:, 2])
    # the skull is swept from the nape to the snout: negate the length so the scale tips point back
    h = scale_height(-skull.t[j], th, config.fdm_pick(17, 12), np.zeros(len(j)))
    f.d[idx] = (f.d[idx] - config.fdm_pick(0.13, 0.15) * w * (h - 0.45)).astype(np.float32)


def eyes_on(f, eyes):
    for o, d in eyes:
        p = f.surface_point(o, d, t_max=3.0)
        if p is None:
            continue
        u, v, w = frame(d)
        M = np.stack([u, v, w], 1)
        f.sub(Ellipsoid(p, (0.72, 0.5, 0.36), M), k=0.08)
        f.add(Ellipsoid(p - w * 0.16, (0.56, 0.38, 0.38), M), k=0.03)
        f.sub(Ellipsoid(p + w * 0.24, (0.1, 0.3, 0.14), M), k=0.03)


# ------------------------------------------------------------------ base
WALL_X, WALL_T = -9.6, 1.7  # glazed face (looks toward +x) and half thickness
COURSE, BRICK = 1.95, 4.3


def wall_top(y, course):
    """Whether the broken wall still stands at y in the given course (0 at the ground)."""
    prof = [(-10.6, 1), (-8.4, 2), (-5.6, 4), (-3.0, 5), (-0.6, 8), (1.8, 11), (9.6, 12), (12.2, 9), (14.4, 6), (17.2, 3)]
    n = 0
    for y0, k in prof:
        if y >= y0:
            n = k
    return (course < n) & (y < 18.6)


def rosette(c, r, h):
    """Glazed rosette on the +x wall face: petals round a boss, in a ring."""
    ops = [("add", Ellipsoid(c, (h * 1.3, r * 0.3, r * 0.3)), 0.03)]
    for i in range(8):
        a = 2 * math.pi * (i + 0.5) / 8
        d = np.array([0, math.cos(a), math.sin(a)])
        ops.append(("add", Ellipsoid(c + d * r * 0.63, (h, r * 0.42, r * 0.245), np.stack([[1.0, 0, 0], d, np.cross([1.0, 0, 0], d)], 1)), 0.02))
    return ops


def wall(H, seed):
    lo, hi = np.array([WALL_X - 2 * WALL_T - 0.6, -12.0, H - 0.7]), np.array([WALL_X + 1.0, 19.4, H + 12 * COURSE + 0.8])
    f = Field(lo, hi, config.vox(0.1))
    X, Y, Z = f.grid()
    rng = np.random.default_rng(seed)
    g = config.fdm_pick(0.13, 0.22)  # half the joint
    xc = WALL_X - WALL_T
    for k in range(12):
        z0 = H + k * COURSE
        y = -12.9 + (BRICK / 2 if k % 2 else 0.0)
        while y < 19:
            ys, ye = max(y, -10.8), min(y + BRICK, 18.4)
            y += BRICK
            mid = (ys + ye) / 2
            if ye - ys < 1.2 or not wall_top(mid, k):
                continue
            edge = not wall_top(mid, k + 1)
            half = (ye - ys) / 2
            j = rng.uniform(-0.07, 0.07)
            f.add(Box((xc + j, mid, z0 + COURSE / 2), (WALL_T, half - g, COURSE / 2 - g), 0.14,
                      rot_matrix(0, 0, rng.uniform(-3, 3) if edge else 0)), 0.0)
            # mortar bed, a little behind the faces and tying each brick to the one under it and beside it
            f.add(Box((xc, mid, z0 + COURSE / 2 - 0.25), (WALL_T - 0.3, half + 0.1, COURSE / 2), 0.05), 0.0)
            if edge:  # chipped upper corners
                for _ in range(2):
                    f.sub(Sphere((xc + rng.choice((-1, 1)) * WALL_T, mid + rng.uniform(-half, half), z0 + COURSE), rng.uniform(0.45, 0.85)), 0.1)
    # frieze: rosettes between two raised fillets
    face = WALL_X
    for z in (2 * COURSE - 0.05, 4 * COURSE + 0.05):
        y1 = 14.2
        f.add(Box((face, (-5.2 + y1) / 2, H + z), (config.fdm_pick(0.3, 0.45), (y1 + 5.2) / 2, config.fdm_pick(0.3, 0.5)), 0.12), 0.05)
    for y in np.arange(-3.4, 14.0, 4.1):
        f.apply_ops(rosette(np.array([face, y, H + 3 * COURSE]), 1.65, config.fdm_pick(0.42, 0.55)))
    # the spade of Marduk, his emblem, on a shaft
    sp = (6.3, H + 9.3 * COURSE)
    f.add(Cone((face, sp[0], sp[1] - 1.8), (face, sp[0], sp[1] + 0.4), 0.42, 0.42), 0.05)
    f.add(Box((face, sp[0], sp[1] - 0.1), (0.5, 1.0, 0.3), 0.12), 0.05)

    def blade(X, Y, Z):
        u, v = np.abs(Y - sp[0]), Z - sp[1] - 0.2
        return np.maximum(np.maximum(0.83 * u + 0.55 * (v - 3.9), -v), np.abs(X - face) - 0.48)
    f.add(Func(blade, (face - 0.5, sp[0] - 2.8, sp[1]), (face + 0.5, sp[0] + 2.8, sp[1] + 4.4)), 0.08)
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(f.grid()[2], f.d.shape)).astype(np.float32)
    return f.to_manifold()


def rubble(H, seed):
    """Fallen glazed bricks, crumbs, and a square brick stamped with cuneiform."""
    rng = np.random.default_rng(seed)
    ops = []
    for x, y, z, yaw, tilt, L in ((-6.6, -14.6, 0.75, 28, 10, 2.0), (-10.6, -14.6, 0.8, -40, -8, 1.5), (13.6, 12.8, 0.75, 62, 9, 2.0),
                                  (-8.2, -12.4, 1.7, 75, 16, 1.7)):
        M = rot_matrix(tilt, 0, yaw)
        c = np.array([x, y, H + z])
        ops.append(("add", Box(c, (L, 1.45, 0.86), 0.16, M), 0.05))
        if L == 2.0:  # a rosette on its face
            n, u, v = M[:, 2], M[:, 0], M[:, 1]
            for i in range(8):
                a = 2 * math.pi * i / 8
                d = u * math.cos(a) + v * math.sin(a)
                ops.append(("add", Ellipsoid(c + n * 0.86 + d * 0.72, (0.42, 0.21, 0.24), np.stack([d, np.cross(n, d), n], 1)), 0.02))
            ops.append(("add", Sphere(c + n * 0.86, 0.34), 0.02))
    for x, y in ((-7.0, 17.0), (-5.6, -17.6), (-13.4, -11.6), (9.4, 17.0), (16.6, 8.6), (-6.2, 13.6), (15.8, -3.0)):
        r = rng.uniform(0.55, 1.0)
        ops.append(("add", Box((x, y, H + r * 0.35), (r, r * 0.8, r * 0.6), 0.2, rot_matrix(rng.uniform(-20, 20), 0, rng.uniform(0, 90))), 0.05))
    # the stamped brick, propped on a broken one
    M = rot_matrix(24, 0, 32)
    c = np.array([12.6, -12.4, H + 1.9])
    ops.append(("add", Box(c + M @ np.array([0.3, 1.9, -1.9]), (1.9, 1.3, 1.0), 0.15, rot_matrix(0, 0, 32)), 0.05))
    ops.append(("add", Box(c, (3.5, 3.5, 0.8), 0.18, M), 0.05))
    ops.append(("sub", Box(c + M @ np.array([0, 0, 0.86]), (2.75, 2.45, 0.18), 0.1, M), 0.05))  # the stamp's sunk panel
    w = config.fdm_pick(0.17, 0.26)
    rows = config.fdm_pick(4, 3)
    for i in range(rows):  # wedges: a triangular head and a tail, upright, level or slanting, standing in the panel
        v = 1.75 - 3.5 * i / (rows - 1)
        u = -2.3
        while u < 2.2:
            kind = rng.integers(0, 3)
            d = np.array([(0, -1.0, 0), (1.0, 0, 0), (0.7, -0.7, 0)][kind])
            L = config.fdm_pick(0.72, 0.85)
            q = np.array([u, v + (0.35 if kind == 0 else 0.0), 0.66])
            ops.append(("add", Cone(c + M @ q, c + M @ (q + d * L), w * 1.75, w * 0.8), 0.02))
            u += (0.62, 1.2, 0.95)[kind] * config.fdm_pick(1.0, 1.35)
    f = Field((-20, -21, H - 0.7), (20, 20, H + 5.2), config.vox(0.1))
    f.apply_ops(ops)
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - 23.3, f.d.shape)).astype(np.float32)
    return f.to_manifold()


def beast(seed=6767):
    """The animal alone, standing on the base top."""
    global HEAD_TOP
    D = META["diam"]
    _, H, _ = base_dims(D)
    body = Swept([(x, y, H + z, a, b, c) for x, y, z, a, b, c in BODY])
    f = Field((-7.0, -24.5, H - 0.8), (7.0, 20.5, H + 38.5), config.vox(0.1))
    legs, det, fores, hinds = leg_parts(H)
    f.apply_ops([("add", body, 0.0)] + legs)
    skin(f, body, fores, hinds, H, seed)
    C, R = np.array(HEAD_C, float) + (0, 0, H), rot_matrix(HEAD_TILT, 0, 0)
    hb, hd, eyes, crown = head_ops(C, R, HEAD_S)
    f.apply_ops(hb)
    skull_scales(f, hb[0][1], C, R)
    eyes_on(f, eyes)
    f.apply_ops(crest_ops(body, H) + hd + det)
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    HEAD_TOP = float(crown[2] - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    return m


def build(seed=6767):
    D = META["diam"]
    _, H, _ = base_dims(D)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return no_specks(base + wall(H, seed) + rubble(H, seed) + beast(seed), n=400)


def measure_height(m):
    """Crown of the skull above the base top (horns excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mushhushshu.py",
#  "items": [
#   {"id": "detail:mushhushshu", "name": "Mušḫuššu", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/mushhushshu.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["dragon"],
#     "environment": ["temple", "urban"],
#     "features": ["curled crest", "eagle hind legs", "forked tongue", "horns", "lion forelegs", "long neck", "raised tail"],
#     "gear": ["glazed brick wall", "stamped brick"],
#     "origin": ["mesopotamian"],
#     "pose": ["striding, neck and tail raised"],
#     "race": ["mushhushshu"],
#     "role": ["guardian"],
#     "weapons": ["bite", "claws", "talons"]}}
#  ]}
# ///

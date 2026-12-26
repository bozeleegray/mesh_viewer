"""Swarm of Venomous Snakes (#1095), Medium, 25 mm base: somebody has cracked the big offering jar in a snake temple, and
it was not full of oil. Eleven snakes boil out of its mouth and its broken belly.

- Jar: a tall amphora leaning on its foot, with incised bands, a zigzag frieze, one handle and the stump of the other; the
  hole in its belly has a jagged edge, a visible wall thickness and cracks running from it.
- Out of the mouth: a hooded cobra swaying over everything, a viper striking to the right, two more pouring
  down the front and the back.
- Out of the hole: one drawn back in an S with its jaws open, one sliding down to the flagstones.
- Round the jar: one climbing its back, a rattlesnake coiled at the front, a second cobra reared behind, two on the floor.
- Skin: every snake is measured in the frame of its own spine: keeled scales, belly plates, and diamonds, bands or plain.
- Ground: flagstones, shards of the jar and spilled coins.

FDM: thicker jaws, fangs, coins and shards, larger scales, no tongues. The viper head is `giant_snake.head_ops`, scaled. The snakes are thicker than true scale, so that each one prints.
The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, the front is -Y, x > 0 is the left side of a figure facing -Y.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, OpList, Sphere, frame, rot_matrix
from detailed.giant_snake import _limb, _n, _Scaled, _ss, head_ops
from detailed.undead import spline

META = {"name": "Swarm of Venomous Snakes", "diam": 25.0, "size": "M", "height": 27.8, "color": (122, 134, 84)}
TAGS = {"category": "monster", "race": "snake", "creature_type": "beast", "role": "swarm",
        "weapons": ["bite"], "gear": ["broken amphora", "coins"], "armor": "none",
        "features": ["swarm", "fangs", "forked tongue", "cobra hood", "rattle", "scales"],
        "pose": "eleven snakes boiling out of a cracked temple jar, a hooded cobra swaying on top"}
FIG_TOP = None
UP = np.array([0, 0, 1.0])

JAR = [(2.7, 0.0), (2.5, 0.9), (3.3, 2.6), (4.6, 5.6), (5.2, 9.0), (4.9, 12.2), (3.7, 15.0), (2.75, 16.8), (2.6, 18.2), (3.3, 19.4), (3.35, 20.2)]
JAR_R = rot_matrix(4, 5, 0)
JAR_C = (0.0, 1.4)
WALL = 0.95


def _jar_r(z):
    p = np.array(spline([np.array([r, h, 0.0]) for r, h in JAR], 8))
    return np.interp(z, p[:, 1], p[:, 0])


class _Snake:
    """Centre line with frames and radius. The dorsal side turns towards `out` (away from the jar), up, or away from
    where the head looks when the neck rears."""

    def __init__(self, pts, fwd, r, out=0.0, neck=0.76):
        P = np.array(spline([np.asarray(p, float) for p in pts], 16))
        s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
        self.L, self.r0, self.neck, self.fwd = s[-1], r, neck, _n(fwd)
        self.s = np.arange(0, self.L, 0.1)
        self.P = np.stack([np.interp(self.s, s, P[:, i]) for i in range(3)], 1)
        T = np.gradient(self.P, axis=0)
        self.T = T / np.linalg.norm(T, axis=1, keepdims=True)
        rad = (self.P - (*JAR_C, 0)) * (1, 1, 0)
        rad /= np.linalg.norm(rad, axis=1, keepdims=True) + 1e-6
        U = UP * (1.0 - 0.6 * out) + rad * out - self.fwd * (1, 1, 0) * 0.7 * _ss(self.L - 13, self.L - 7, self.s)[:, None]
        for _ in range(2):
            U = U - self.T * np.einsum("ij,ij->i", U, self.T)[:, None]
            U = np.stack([np.convolve(np.pad(U[:, i], 6, mode="edge"), np.ones(13) / 13, "valid") for i in range(3)], 1)
        U -= self.T * np.einsum("ij,ij->i", U, self.T)[:, None]
        self.U = U / np.linalg.norm(U, axis=1, keepdims=True)
        self.S = np.cross(self.T, self.U)

    def r(self, s):
        lo = config.fdm_pick(0.36, 0.55) / self.r0
        return self.r0 * (lo + (1 - lo) * _ss(-1.0, 11, s)) * (1 - (1 - self.neck) * _ss(self.L - 9, self.L - 2, s))


def _body(f, sp, pattern):
    """Trunk and scales in one step: each voxel near the spine is measured in the spine's own frame."""
    fp = config.fdm_pick
    lo = np.clip(((sp.P.min(0) - 2 - f.lo) / f.h).astype(int), 0, f.n)
    hi = np.clip(((sp.P.max(0) + 2 - f.lo) / f.h).astype(int), 0, f.n)
    tree, q = cKDTree(sp.P), 6
    cs = [f.lo[i] + f.h * (np.arange(lo[i], hi[i], q) + q / 2) for i in range(3)]
    G = np.stack(np.meshgrid(*cs, indexing="ij"), -1)
    near = tree.query(G.reshape(-1, 3), distance_upper_bound=1.9 + f.h * q)[0].reshape(G.shape[:3]) < 1e6
    n = hi - lo
    idx = np.nonzero(np.repeat(np.repeat(np.repeat(near, q, 0), q, 1), q, 2)[:n[0], :n[1], :n[2]])
    idx = tuple(i + a for i, a in zip(idx, lo))
    X = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    _, j = tree.query(X)
    v = X - sp.P[j]
    along = np.einsum("ij,ij->i", v, sp.T[j])
    s = sp.s[j] + along
    a, b = np.einsum("ij,ij->i", v, sp.S[j]), np.einsum("ij,ij->i", v, sp.U[j])
    phi, r = np.arctan2(a, b), sp.r(s)
    d = np.hypot(a, b) - r
    band = np.abs(d) < 0.5
    s_, ph, r_ = s[band], phi[band], r[band]
    ps, na = fp(0.98, 1.3), fp(9, 7)
    u, w = s_ / ps, ph / (2 * np.pi) * na
    best, second = np.full(len(u), 9.0), np.full(len(u), 9.0)
    lip, cr, cc = (np.zeros(len(u)) for _ in range(3))
    for dr in (-1, 0, 1, 2):
        row = np.floor(u) + dr
        off = 0.5 * (row % 2)
        col = np.round(w - off)
        for dc in (-1, 0, 1):
            du, dv = u - row - 0.5, w - (col + dc + off)
            e = np.abs(du) * 0.96 + np.abs(dv)
            m = e < best
            second = np.where(m, best, np.minimum(second, e))
            lip, cr, cc = np.where(m, -du, lip), np.where(m, row, cr), np.where(m, col + dc + off, cc)
            best = np.where(m, e, best)
    gap = np.clip((second - best) / 0.45, 0, 1)
    amp = np.clip(r_ / 0.9, 0.45, 1.0)
    skin = amp * (0.13 * (0.5 - gap ** 0.6) - 0.07 * lip)
    sc, pc = (cr + 0.5) * ps, cc / na * 2 * np.pi  # the pattern follows whole scales
    if pattern == "diamond":
        mark = np.abs(((sc / (ps * 5)) % 1.0) - 0.5) * 2 + np.abs((pc + np.pi) % (2 * np.pi) - np.pi) / 1.35 < 0.95
        skin -= 0.1 * amp * mark * gap ** 0.5
    elif pattern == "band":
        skin -= 0.12 * amp * ((cr % 5) < 2) * gap ** 0.5
    p2 = (s_ / fp(0.8, 1.1)) % 1.0  # belly plates
    scute = amp * (0.13 * (p2 - 0.5) + 0.03 + 0.13 * np.clip(0.14 - p2, 0, 1) / 0.14)
    wb = _ss(2.0, 2.25, np.abs(ph))
    d[band] += (skin * (1 - wb) + scute * wb) * (1 - _ss(sp.L - 1.2, sp.L - 0.2, s_))
    d = np.maximum(d, np.where(j == 0, -along, np.where(j == len(sp.P) - 1, along, -9.0)))
    f.d[idx] = np.minimum(f.d[idx], d * 0.92).astype(np.float32)


def _head(f, sp, g, gape, tongue=True):
    fp = config.fdm_pick
    fwd = sp.fwd
    up = _n(UP - fwd[2] * fwd)
    side = np.cross(up, fwd)
    end = sp.P[-1]
    c = end + fwd * 0.95 * g
    body, det, info = head_ops(c, fwd, up, side, gape)
    ops = [("add", Cone(end - sp.T[-1] * 0.4, c - fwd * 0.2, sp.r(sp.L) * 1.02, 0.95 * g), 0.3)]
    ops += [(o, _Scaled(p, c, g), k * g) for o, p, k in body]
    if gape < 10:  # closed: no fangs, the mouth is a line between the jaws
        det = det[2 * len(info["fangs"][0]) + 2:]
        ops.append(("add", _Scaled(Ellipsoid(c + fwd * 1.4 - up * 0.12, (0.85, 0.42, 2.0), np.stack([side, up, fwd], 1)), c, g), 0.1))
    ops += [(o, _Scaled(p, c, g), k * g) for o, p, k in det]
    if tongue and not config.FDM:  # at 1 mm a forked tongue is a knob
        rt = 0.3
        a = c + ((info["L"]((0, 0.0, 1.5)) if gape > 10 else info["U"]((0, -0.25, 2.4))) - c) * g
        dr = info["lf"] if gape > 10 else _n(fwd - up * 0.12)
        ln = (2.4 if gape > 10 else 2.1) * g
        m = a + dr * ln + up * 0.1
        t = OpList()
        t.add(_limb([a, (a + m) / 2 + up * 0.12, m], [rt * 1.1, rt, rt]), 0.08)
        for sx in (-1, 1):
            t.add(_limb([m, m + dr * 0.5 + side * sx * 0.25 + up * 0.1, m + dr * 0.95 + side * sx * 0.55 + up * 0.35], [rt, rt, rt * 0.9], 3), 0.05)
        ops += t.ops
    grow = fp(0.04, 0.14)  # thin jaws, brows and forks up to the minimum feature
    f.apply_ops([(o, Displace(p, lambda X, Y, Z: -grow, grow) if o == "add" else p, k) for o, p, k in ops])


def _hood(f, sp, w, ln):
    """Spread hood behind the head, cupped forwards, with ribs and an eye mark on its back."""
    fp = config.fdm_pick
    i = int(np.searchsorted(sp.s, sp.L - 0.42 * ln - 0.6))
    c, ax = sp.P[i], sp.T[i]
    fr = _n(-sp.U[i])  # the way the belly faces
    sd = np.cross(ax, fr)
    th = fp(0.55, 0.68)

    def fn(X, Y, Z):
        d = (X - c[0], Y - c[1], Z - c[2])
        x, y, z = (sum(m[k] * d[k] for k in range(3)) for m in (sd, fr, ax))
        t = z / (0.5 * ln)
        half = w * np.sqrt(np.clip(1 - np.where(t > 0, t, t * 0.92) ** 2, 1e-4, 1)) * (1 + 0.16 * t)
        y = y - 0.16 * x * x / w + 0.12
        rib = 0.07 * np.abs(np.sin(z * math.pi / fp(1.0, 1.4) + 0.5 * np.abs(x))) * np.clip(np.abs(x) - 0.8, 0, 1)
        e = np.sqrt(np.maximum(np.abs(x) - (half - th), 0) ** 2 + y * y) - th
        return np.maximum(e + rib, np.abs(z) - 0.5 * ln) * 0.75

    ex = np.abs(sd) * (w * 1.3) + np.abs(fr) * 1.8 + np.abs(ax) * 0.55 * ln
    f.apply_ops([("add", Func(fn, c - ex, c + ex), 0.35)])
    ops = OpList()
    for sx in (-1, 1):  # spectacle mark
        q = f.surface_point(c + sd * sx * w * 0.42 + fr * 0.1 + ax * 0.5, -fr, 2.5)
        if q is not None:
            ops.add(Sphere(q, fp(0.42, 0.5)), 0.06)
            if not config.FDM:
                ops.sub(Sphere(q - fr * 0.38, 0.24), 0.04)
    f.apply_ops(ops.ops)


def _jar(f, H, seed, hole):
    """The amphora: solid below, hollow behind the hole and in the neck, both open to the outside."""
    fp = config.fdm_pick
    o = np.array([*JAR_C, H - 0.25])
    zs = np.linspace(-0.4, 20.2, 240)
    rs = _jar_r(zs)
    rng = np.random.default_rng(seed)
    hv = JAR_R.T @ (hole - o)  # the hole in jar coordinates
    ha = math.atan2(hv[1], hv[0])
    jag = rng.uniform(-1, 1, 11)

    def local(X, Y, Z):
        d = (X - o[0], Y - o[1], Z - o[2])
        return [sum(JAR_R[k, i] * d[k] for k in range(3)) for i in range(3)]

    def edge(a, z):
        """> 0 outside the hole: distance on the wall from its jagged outline."""
        x = ((a - ha + math.pi) % (2 * math.pi) - math.pi) * 5.0
        y = z - hv[2]
        t = (np.arctan2(y, x) / (2 * math.pi)) % 1 * 11
        i = np.floor(t).astype(int) % 11
        u = t - np.floor(t)
        return np.hypot(x, y * 1.05) - (3.15 + 0.62 * (jag[i] * (1 - u) + jag[(i + 1) % 11] * u)), x, y

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = local(X, Y, Z)
        r, a = np.hypot(x, y), np.arctan2(y, x)
        R = np.interp(z, zs, rs)
        d = r - R
        for z0 in (3.6, 11.4, 14.0, 16.9):  # raised bands
            d = d - 0.2 * np.clip(1.6 - np.abs(z - z0) / 0.24, 0, 1)
        n = fp(16, 11)
        zig = np.abs(((a * n / (2 * math.pi)) % 1) - 0.5) * 2 * 1.3 + 12.05  # zigzag frieze between two bands
        d = d + 0.2 * np.clip(1.5 - np.abs(z - zig) / fp(0.2, 0.3), 0, 1) * (np.abs(z - 12.7) < 1.0)
        e, hx, hy = edge(a, z)
        for ang, ln, sd in ((62, 5.5, 1), (140, 4.6, 2), (205, 4.8, 3), (330, 4.5, 4)):  # cracks from the hole
            t = math.radians(ang)
            p, q = hx * math.cos(t) + hy * math.sin(t), -hx * math.sin(t) + hy * math.cos(t)
            q = q + 0.35 * np.sin(2.1 * p + sd) + 0.16 * np.sin(5.3 * p + 2 * sd)
            d = d + 0.3 * np.clip(1.5 - np.abs(q) / 0.16, 0, 1) * ((p > 2) & (p < 2.6 + ln))
        body = np.maximum(d, np.maximum(-z - 0.4, z - 20.2)) * 0.9
        inner = r - (R - WALL * fp(1.0, 1.25))
        pit = np.maximum(np.maximum(inner, 3.8 - z), z - 13.2)  # hollow belly
        cut = np.maximum(e, 1.5 - r) * 0.8
        depth = np.maximum(pit, -(x * math.cos(ha) + y * math.sin(ha)) - 0.5)
        front = (x * math.cos(ha) + y * math.sin(ha)) > 0
        cut = np.where(front, cut, 9.0)
        neck = np.maximum(inner, 16.0 - z)
        return np.maximum(body, -np.minimum(np.minimum(depth, cut), neck))

    f.apply_ops([("add", Func(fn, (o[0] - 7.6, o[1] - 7.6, H - 0.6), (o[0] + 7.6, o[1] + 7.6, H + 21.5)), 0.0)])
    J = lambda a, z, k: o + JAR_R @ np.array([(_jar_r(z) + k) * math.cos(math.radians(a)), (_jar_r(z) + k) * math.sin(math.radians(a)), z])  # noqa: E731
    ops = OpList()
    rh = fp(0.62, 0.72)
    ops.add(_limb([J(8, 17.6, -0.3), J(8, 18.0, 1.5), J(8, 16.6, 2.6), J(8, 14.2, 1.9), J(8, 12.6, -0.2)], [rh * 1.2, rh, rh, rh, rh * 1.3]), 0.3)
    ops.add(_limb([J(176, 13.0, -0.3), J(176, 13.8, 1.1)], [rh * 1.35, rh * 1.05]), 0.3)  # stump of the broken handle
    ops.sub(Box(J(176, 14.4, 1.9), (0.9, 0.9, 0.75), 0.0, rot_matrix(20, 35, 10)), 0.0)
    f.apply_ops(ops.ops)
    return J


def _rattle(f, sp, g):
    ax = _n(-sp.T[0] + UP * 0.35)
    u, v, w = frame(ax)
    R = np.stack([u, v, w], 1)
    p, ops = sp.P[0] - ax * 0.1, OpList()
    for i in range(5):
        k = g * (1 - 0.08 * i)
        ops.add(Ellipsoid(p + ax * 0.3, (0.78 * k, 0.6 * k, 0.4), R), 0.12)
        p = p + ax * 0.62
    f.apply_ops(ops.ops)


def _shard(ops, c, yaw, tilt, w, h, rad):
    """Curved, broken piece of the jar wall."""
    M = rot_matrix(tilt, 0, 0)
    M = rot_matrix(0, 0, yaw) @ M
    th = config.fdm_pick(0.42, 0.72)

    def fn(X, Y, Z):
        d = (X - c[0], Y - c[1], Z - c[2])
        x, y, z = (sum(M[k, i] * d[k] for k in range(3)) for i in range(3))
        shell = np.abs(np.hypot(x, z + rad) - rad) - th
        cut = np.maximum.reduce([x - w + 0.35 * y, -x - w * 0.8 - 0.5 * y, y - h + 0.3 * x, -y - h * 0.8 + 0.45 * x])
        return np.maximum(shell, cut) * 0.8
    e = max(w, h) * 1.7
    ops.add(Func(fn, np.asarray(c) - e, np.asarray(c) + e), 0.05)


def build(seed=1095):
    global FIG_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp = config.fdm_pick
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    W = R + 0.2
    f = Field((-W, -W, H - 0.7), (W, W, H + 34.0), config.vox(0.139))
    hole = V(1.0, -3.6, 8.0)
    J = _jar(f, H, seed, hole)
    A = lambda x, y, z: np.array([*JAR_C, H - 0.25]) + JAR_R @ np.array([x, y, z], float)  # noqa: E731

    q = np.linspace(0, 1, 13)
    gc = (5.3, -6.0)  # the rattlesnake's coils
    coil = [V(9.6, -4.4, 3.4), V(9.2, -5.0, 1.9)] + [V(gc[0] + (2.75 - 1.1 * t) * math.cos(5.9 + 10.4 * t), gc[1] + (2.75 - 1.1 * t) * math.sin(5.9 + 10.4 * t), 0.95 + 2.0 * _ss(0.45, 0.8, t)) for t in q]
    snakes = [  # points, look, radius, outward, pattern, head size, gape, hood
        ([A(0.4, 0.6, 14.8), A(0.6, 0.9, 18.0), A(0.2, 1.7, 21.0), A(-0.3, 1.5, 23.6), A(-0.4, 0.2, 26.0), A(-0.4, -1.1, 27.6)],
         (-0.05, -1, -0.12), 1.12, 0.0, "plain", 0.86, 0, (2.75, 6.6)),
        ([A(0.9, -0.6, 14.8), A(1.3, -0.8, 19.0), A(2.6, -1.4, 21.7), A(4.4, -1.7, 21.8), A(5.4, -3.1, 20.5), A(5.4, -4.6, 20.4)],
         (0.12, -1, 0.0), 0.98, 0.0, "diamond", 0.86, 62, None),
        ([A(-1.0, 0.2, 14.8), A(-1.3, 0.1, 19.0), A(-2.7, 0.2, 21.4), A(-4.5, -0.1, 20.2), J(188, 16.6, 1.0), J(202, 13.6, 0.8), J(216, 11.4, 0.85),
          J(229, 9.8, 1.6), J(236, 10.0, 3.0)],
         (-0.45, -0.88, 0.05), 0.95, 0.5, "band", 0.8, 0, None),
        ([V(0.6, 3.0, 5.6), V(1.0, 0.2, 7.0), V(1.4, -2.4, 7.9), V(2.6, -5.1, 8.0), V(3.6, -6.3, 9.8), V(2.4, -5.9, 11.9), V(1.0, -6.9, 13.0)],
         (-0.12, -1, -0.05), 0.98, 0.0, "band", 0.86, 66, None),
        ([V(-1.6, 3.0, 4.6), V(-1.0, 0.2, 5.8), V(-0.4, -2.6, 6.3), V(-1.0, -5.1, 5.4), V(-2.3, -6.3, 2.6), V(-4.2, -6.9, 0.95), V(-6.9, -6.2, 0.9), V(-8.7, -3.7, 0.9),
          V(-9.1, -1.0, 1.3), V(-8.4, 0.7, 2.9)],
         (-0.22, 0.96, 0.12), 0.95, 0.0, "diamond", 0.8, 0, None),
        ([V(8.4, -2.4, 0.8), V(9.7, -0.4, 0.85), V(8.3, 1.4, 1.0), J(8, 3.0, 1.0), J(32, 4.6, 0.85), J(62, 6.6, 0.8), J(94, 8.8, 0.8), J(124, 11.2, 0.85),
          J(142, 13.6, 1.4), J(130, 15.6, 2.9)],
         (-0.35, 0.93, 0.0), 0.95, 1.0, "diamond", 0.82, 55, None),
        (coil + [V(5.6, -4.8, 4.3), V(5.0, -5.2, 5.6)], (0.15, -1, 0.08), 0.98, 0.0, "diamond", 0.84, 55, None),
        ([V(-0.4, 10.2, 0.8), V(2.6, 9.9, 0.9), V(5.4, 8.4, 0.9), V(7.0, 6.1, 1.2), V(6.7, 5.0, 3.6), V(6.2, 4.8, 6.2), V(6.6, 5.1, 8.4)],
         (-0.05, 1, -0.05), 1.0, 0.0, "band", 0.78, 0, (2.3, 5.2)),
        ([V(2.0, 7.1, 0.8), V(-0.7, 7.8, 0.9), V(-3.0, 9.6, 0.9), V(-5.6, 8.6, 0.95), V(-6.2, 6.3, 1.6), V(-5.7, 6.0, 3.6)],
         (0.45, 0.88, 0.05), 0.95, 0.0, "plain", 0.78, 0, None),
        ([V(-8.6, -6.2, 0.7), V(-6.5, -8.9, 0.8), V(-3.6, -9.3, 0.9), V(-1.0, -8.3, 1.0), V(0.0, -6.5, 2.4)],
         (-0.12, -1, 0.05), 0.92, 0.0, "band", 0.78, 0, None),
        ([A(1.4, 0.9, 14.8), A(1.5, 1.4, 19.0), A(2.2, 3.0, 21.3), A(2.3, 4.3, 19.8), J(58, 16.4, 1.0), J(66, 14.4, 0.9), J(80, 13.0, 1.1), J(90, 12.9, 2.3)],
         (0.12, 1, -0.05), 0.92, 0.5, "band", 0.78, 0, None),
    ]
    sps = []
    for pts, fwd, r, out, pat, g, gape, hood in snakes:
        sp = _Snake(pts, fwd, r, out, 0.82 if hood else 0.76)
        _body(f, sp, pat)
        tip = sp.r(0.0)  # a pointed tail in place of a flat cut
        f.apply_ops([("add", Cone(sp.P[0], sp.P[0] - sp.T[0] * 1.5, tip * 1.02, fp(0.3, 0.5)), 0.05)])
        sps.append(sp)
    for sp, (_p, _f, _r, _o, _pt, g, gape, hood) in zip(sps, snakes):
        if hood:
            _hood(f, sp, *hood)
        _head(f, sp, g, gape)
    _rattle(f, sps[6], 1.0)

    # ---- shards and coins
    ops = OpList()
    for x, y, z, yaw, tilt, w, h in ((-1.9, -10.0 + 5.0, 0.7, 20, 14, 1.5, 1.3), (9.6, 3.6, 0.75, 70, -14, 1.2, 1.5), (-9.0, 4.9, 0.75, 130, 12, 1.4, 1.2),
                                     (1.6, -10.4, 0.7, -25, -12, 1.3, 0.9), (-6.0, 2.6, 0.9, 60, 24, 1.5, 1.4)):
        _shard(ops, V(x, y, z), yaw, tilt, w, h, 4.5)
    for x, y, z, t in ((-3.6, -4.6, 0.5, 8), (-5.0, -3.9, 0.55, -10), (-4.3, -3.4, 0.85, 16), (-6.3, -2.6, 0.5, 6), (3.4, -10.6, 0.55, 10), (8.9, 6.0, 0.5, -8)):
        M = rot_matrix(t, t * 0.6, 0)
        c = V(x, y, z)
        ax = M[:, 2]

        def coin(X, Y, Z, c=c, ax=ax):
            d = (X - c[0], Y - c[1], Z - c[2])
            h = sum(ax[k] * d[k] for k in range(3))
            r = np.sqrt(np.maximum(sum(q * q for q in d) - h * h, 0))
            return np.maximum(r - 0.95, np.abs(h) - fp(0.36, 0.56) - 0.1 * ((r > 0.62) | (r < 0.25)))
        ops.add(Func(coin, c - 1.2, c + 1.2), 0.0)
    f.apply_ops(ops.ops)

    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    rq = np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2) - 0.9 * np.clip((Zg - H - 1.0) / 3.0, 0, 1)
    print("clipped at the rim (voxels):", int(((f.d < 0) & (np.broadcast_to(rq, f.d.shape) > 0)).sum()))
    f.d = np.maximum(f.d, np.broadcast_to(rq, f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    print("voids filled", f.fill_voids())
    zz = np.nonzero((f.d < 0).any(axis=(0, 1)))[0]
    FIG_TOP = float(f.lo[2] + f.h * zz[-1] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    parts = sorted((base + f.to_manifold()).decompose(), key=lambda p: -p.volume())
    for p in parts[1:]:  # only sub-millimetre crumbs may be dropped
        if p.volume() > 0.05:
            raise RuntimeError(f"detached piece of {p.volume():.2f} mm3 at {p.bounding_box()}")
    return parts[0]


def measure_height(m):
    """Crown of the top cobra above the base top."""
    return FIG_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/swarm_of_venomous_snakes.py",
#  "items": [
#   {"id": "detail:swarm_of_venomous_snakes", "name": "Swarm of Venomous Snakes", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.8, "preview": "dnd-minis/previews/detail/swarm_of_venomous_snakes.jpg", "hp": 36, "armor_class": 14, "challenge": 2.0, "stat_block": "Swarm of Venomous Snakes (SRD 5.2)", "engraved": "HP 36",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "poison"],
#     "environment": ["desert", "forest", "grassland", "hills", "jungle", "ruins", "swamp", "temple", "tomb"],
#     "features": ["cobra hood", "fangs", "forked tongue", "rattle", "scales", "swarm"],
#     "gear": ["broken amphora", "coins"],
#     "pose": ["eleven snakes boiling out of a cracked temple jar, a hooded cobra swaying on top"],
#     "race": ["snake"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["swarm"],
#     "weapons": ["bite"]}}
#  ]}
# ///

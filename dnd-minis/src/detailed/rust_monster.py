"""Rust Monster, Medium, 25 mm base: an armoured, hump-backed scavenger with feathered antennae, one of them resting on
the iron shield it is about to eat, its propeller tail curled up behind.

Detail pass:
- Pose: the head is up and turned towards the viewer. It used to hang under the body, out of sight.
- Shell: seven overlapping back plates with thick, scalloped hind lips, knobs in rows and pitted hide, built in the
  frame of the spine (`_shell`); creased flanks and a ribbed belly below them.
- Head: a blunt, lipped muzzle with side jaws, heavy brows, bead eyes and nostrils.
- Antennae: long, curved stalks with combs down both sides, as on a moth.
- Legs: four thick, plated legs with high knees and three-toed feet.
- Tail: ringed, ending in the two-bladed paddle.
- Base: flagstones with a boss-and-rim shield, holed and eaten at the edge, a half-eaten sword and flakes of rust.

Engraved with the name and hit points. Conventions: millimetres, Z up, faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, OpList, Sphere, rot_matrix, smax, smin
from detailed.folk import Torus
from detailed.undead import HardUnion, Tube, spline

META = {"name": "Rust Monster", "diam": 25.0, "size": "M", "height": 14.6, "color": (176, 104, 60)}
TAGS = {"category": "monster", "race": "rust monster", "creature_type": "monstrosity", "role": "scavenger",
        "weapons": ["bite", "antennae"], "gear": ["shield", "sword", "rust flakes"], "armor": "none",
        "features": ["armored plates", "feathered antennae", "paddle tail"], "pose": "sniffing out iron"}
FIG_TOP = None

# spine: x, y, z above the base top, half-width, height above the spine; tail end first
PATH = [((3.4, 7.2, 5.2), 1.5, 1.3), ((2.9, 5.6, 5.9), 2.6, 2.3), ((2.0, 3.4, 6.5), 3.5, 3.2), ((1.0, 1.0, 6.7), 3.8, 3.5),
        ((0.1, -1.3, 6.5), 3.4, 3.1), ((-0.6, -3.2, 6.3), 2.5, 2.3), ((-1.1, -4.6, 6.4), 1.8, 1.6)]
PLATES = 7


def _n(v):
    v = np.asarray(v, float)
    return v / (np.linalg.norm(v) + 1e-12)


def _step(a, b, x):
    q = np.clip((x - a) / (b - a), 0, 1)
    return q * q * (3 - 2 * q)


def _limb(pts, rs, n=5):
    Q = np.array(spline([np.asarray(p, float) for p in pts], n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


class _Back:
    def __init__(self, H):
        P = np.array(spline([np.array(p) + (0, 0, H) for p, _w, _h in PATH], 24))
        k = np.linspace(0, len(PATH) - 1, len(P))
        s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
        self.L = s[-1]
        self.s = np.arange(0, self.L, 0.1)
        self.P = np.stack([np.interp(self.s, s, P[:, i]) for i in range(3)], 1)
        T = np.gradient(self.P, axis=0)
        self.T = T / np.linalg.norm(T, axis=1, keepdims=True)
        U = np.array([0, 0, 1.0]) - self.T * self.T[:, 2:3]
        self.U = U / np.linalg.norm(U, axis=1, keepdims=True)
        self.S = np.cross(self.T, self.U)
        self.w = np.interp(self.s, s, np.interp(k, range(len(PATH)), [w for _p, w, _h in PATH]))
        self.h = np.interp(self.s, s, np.interp(k, range(len(PATH)), [h for _p, _w, h in PATH]))
        ker = np.hanning(25)
        pad = lambda v: np.convolve(np.pad(v, 12, mode="edge"), ker / ker.sum(), mode="valid")  # noqa: E731
        self.w, self.h = pad(self.w), pad(self.h)

    def at(self, t):
        i = int(np.clip(t * (len(self.s) - 1), 0, len(self.s) - 1))
        return self.P[i], self.T[i], self.U[i], self.S[i], self.w[i], self.h[i]


def _shell(f, sp, seed):
    """Trunk and back plates, measured in the frame of the spine: s along it, a across, b up."""
    tree = cKDTree(sp.P)
    lo, hi = sp.P.min(0) - 5.6, sp.P.max(0) + 5.6
    i0, i1 = f._window(lo, hi)
    X, Y, Z = np.broadcast_arrays(*f.grid(i0, i1))
    Q = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
    _, j = tree.query(Q)
    v = Q - sp.P[j]
    al = np.einsum("ij,ij->i", v, sp.T[j])
    s = sp.s[j] + al
    a, b = np.einsum("ij,ij->i", v, sp.S[j]), np.einsum("ij,ij->i", v, sp.U[j])
    w, h = sp.w[j], sp.h[j]
    n1, n2 = Noise3(0.6, seed), Noise3(0.28, seed + 1)
    nz, pit = n1(*Q.T), n2(*Q.T)
    phi = np.arctan2(a / w, b / h)  # 0 on top, +-pi/2 at the sides
    ap = np.abs(phi)
    # plates: 0 at a hind lip, 1 at the front edge; the lip is scalloped into lobes
    lobes = 0.10 * np.abs(np.cos(3.5 * phi)) - 0.05
    u = s / sp.L * PLATES + lobes * _step(1.75, 1.2, ap)
    ph = u % 1.0
    grow = 0.44 * np.clip(w / 3.4, 0.45, 1.0) * (1 - ph) ** 1.5 * _step(0.0, 0.2, ph) + 0.10 * np.exp(-((ph - 0.24) / 0.1) ** 2)
    on = _step(2.0, 1.6, ap)  # the plates stop a little below the widest point
    grow = grow * on + 0.30 * on
    crease = 0.16 * np.cos(2 * np.pi * (2 * u)) * (1 - on) * _step(3.0, 2.4, ap)  # folds in the flank
    rib = 0.10 * np.cos(2 * np.pi * (2 * u)) * _step(2.3, 2.7, ap)
    low = np.where(b < 0, 0.72, 1.0)
    e = np.sqrt((a / w) ** 2 + (b / (h * low)) ** 2) + 1e-6
    g = np.sqrt((a / w ** 2) ** 2 + (b / (h * low) ** 2) ** 2) + 1e-6
    d = e * (e - 1) / g - grow - crease - rib
    d = d - 0.05 * nz + 0.07 * np.clip(pit - 0.45, 0, 1) * on  # hide texture, pits of corrosion
    cap = np.where(j == 0, -al, np.where(j == len(sp.P) - 1, al, -9.0))
    r_end = np.sqrt((a / w) ** 2 + (b / h) ** 2)
    cap = cap - 0.5 * np.sqrt(np.clip(1 - r_end ** 2, 0, None))
    d = smax(d, cap, 0.5) * 0.8
    sl = tuple(slice(p, q) for p, q in zip(i0, i1))
    f.d[sl] = smin(f.d[sl], d.reshape(X.shape).astype(np.float32), 0.0).astype(np.float32)
    # knobs in rows along every plate
    ops = OpList()
    q = config.fdm_pick(0.27, 0.46)
    for i in range(PLATES):
        t = (i + 0.42) / PLATES
        p, _t, U, S, ww, hh = sp.at(t)
        for k in (-3, -2, -1, 0, 1, 2, 3):
            if config.FDM and k % 2:
                continue
            an = k * 0.42
            dr = _n(S * math.sin(an) * ww + U * math.cos(an) * hh)
            hit = f.surface_point(p, dr, 6.5)
            if hit is not None:
                r = q * (1.35 if k == 0 else 1.0) * (0.75 + 0.1 * ww)
                ops.add(Ellipsoid(hit + dr * 0.04, (r, r, r)), 0.10)
    f.apply_ops(ops.ops)


def _leg(ops, hip, knee, ankle, foot, fwd, r):
    """Plated leg: a deep thigh with a shell cap over the knee, a shin with two rings, three clawed toes."""
    hip, knee, ankle, foot = (np.asarray(p, float) for p in (hip, knee, ankle, foot))
    ops.add(_limb([hip, (hip + knee) / 2 + (0, 0, 0.35), knee], [1.15 * r, 1.05 * r, 0.78 * r]), 0.4)
    ops.add(_limb([knee, (knee * 0.6 + ankle * 0.4) + _n(knee - hip) * 0.35, ankle], [0.78 * r, 0.76 * r, 0.52 * r]), 0.06)
    out = _n((knee - hip) * (1, 1, 0.3))
    ops.add(Ellipsoid(knee + out * 0.22 + (0, 0, 0.32), (0.92 * r, 0.92 * r, 0.8 * r)), 0.08)  # knee cap
    ops.add(_limb([knee + out * 0.6 + (0, 0, 0.75), knee + out * 1.05 + (0, 0, 1.45)], [0.42, config.fdm_pick(0.26, 0.5)], 2), 0.10)
    e = _n(ankle - knee)
    for t in (0.42, 0.72):  # lapped rings down the shin
        p = knee + (ankle - knee) * t + _n(knee - hip) * 0.33 * (1 - abs(2 * t - 0.8))
        ops.add(Torus(p, e, (0.62 - 0.12 * t) * r, 0.24), 0.08)
    ops.add(_limb([ankle, (ankle + foot) / 2, foot + (0, 0, 0.25)], [0.52 * r, 0.5 * r, 0.6 * r], 3), 0.06)
    fw = _n(np.asarray(fwd, float) * (1, 1, 0))
    for ang in (-46, 0, 46, 180):
        c, s = math.cos(math.radians(ang)), math.sin(math.radians(ang))
        d = np.array([fw[0] * c - fw[1] * s, fw[0] * s + fw[1] * c, 0.0])
        ln = 1.55 if ang != 180 else 0.95
        rt = config.fdm_pick(0.24, 0.5)
        ops.add(_limb([foot + (0, 0, 0.3), foot + d * ln * 0.55 + (0, 0, 0.55), foot + d * ln + (0, 0, 0.02)], [0.5, 0.45, rt], 4), 0.08)


def _antenna(ops, pts, seed, comb, hint):
    """Stalk with two rows of barbs that lengthen and shrink again, set in the plane square to hint."""
    Q = np.array(spline([np.asarray(p, float) for p in pts], 16))
    k = np.linspace(0, 1, len(Q))
    r = np.maximum(0.52 - 0.2 * k, config.fdm_pick(0.31, 0.54))
    ops.add(Tube(Q, r, exact=True), 0.12)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))])
    barbs = []
    for d in np.arange(s[-1] * 0.3, s[-1] - 0.1, config.fdm_pick(0.62, 1.25)):
        i = int(np.searchsorted(s, d))
        i = min(max(i, 1), len(Q) - 2)
        t = _n(Q[i + 1] - Q[i - 1])
        side = _n(np.cross(t, hint))
        x = d / s[-1]
        ln = comb * math.sin(math.pi * min(1.0, (x - 0.22) / 0.80)) ** 0.6
        for sg in (-1, 1):
            rr = config.fdm_pick(0.29, 0.54)
            barbs.append(_limb([Q[i], Q[i] + side * sg * ln * 0.6 + t * ln * 0.25, Q[i] + side * sg * ln + t * ln * 0.75], [rr * 1.15, rr * 1.05, rr], 2))
    ops.add(HardUnion(barbs), 0.06)


G = 1.2  # size of the head


def _head(f, sp, H):
    """Blunt head on a short neck, turned to its right and a little down towards the iron."""
    p = sp.P[-1]
    M = rot_matrix(12, 0, -14)
    c = p + np.array([-0.35, -1.55, 0.1])
    L = lambda x, y, z: c + M @ np.array([x, y, z], float) * G  # noqa: E731
    E = lambda x, y, z, r, Q=None: Ellipsoid(L(x, y, z), np.array(r) * G, M if Q is None else M @ Q)  # noqa: E731
    tube = lambda pts, rs, n=5: _limb(pts, [q * G for q in rs], n)  # noqa: E731
    ops = OpList()
    ops.add(_limb([p + (0.4, 1.0, 0), p, c], [1.7, 1.55, 1.4]), 0.4)
    ops.add(E(0, 0, 0.1, (1.75, 1.85, 1.5)), 0.35)
    ops.add(E(0, -1.6, -0.25, (1.35, 1.35, 1.0)), 0.4)  # muzzle
    ops.add(E(0, -2.35, 0.05, (0.95, 0.65, 0.62)), 0.25)  # nose pad
    ops.add(E(0, 0.75, 1.15, (2.0, 1.0, 0.8), rot_matrix(-22, 0, 0)), 0.12)  # shield over the neck
    for sx in (-1, 0, 1):  # its lobes
        ops.add(E(sx * 1.25, 0.95 if sx else 1.0, 1.35 if sx else 1.7, (0.72, 0.75, 0.5), rot_matrix(-25, 0, -sx * 25)), 0.12)
    f.apply_ops(ops.ops)
    ops = OpList()
    # mouth: a wide slot, open, with a lower jaw and two hooked side jaws
    ops.sub(E(0, -2.1, -1.0, (1.25, 1.35, 0.36), rot_matrix(-6, 0, 0)), 0.12)
    ops.add(E(0, -1.25, -1.55, (1.1, 1.35, 0.42), rot_matrix(14, 0, 0)), 0.15)
    for x in (-0.75, -0.25, 0.25, 0.75):
        ops.add(tube([L(x, -2.45 + 0.35 * abs(x), -0.55), L(x, -2.5 + 0.35 * abs(x), -1.05)], [0.3, config.fdm_pick(0.2, 0.42)], 2), 0.05)
    for sx in (-1, 1):
        rt = config.fdm_pick(0.25, 0.52)
        ops.add(tube([L(sx * 1.35, -0.7, -0.8), L(sx * 1.85, -1.8, -1.0), L(sx * 1.6, -2.8, -1.15), L(sx * 0.75, -3.3, -1.2)], [0.62, 0.55, 0.42, rt]), 0.12)
        ops.sub(Sphere(L(sx * 1.25, -1.05, 0.5), 0.52 * G), 0.08)
        ops.add(Sphere(L(sx * 1.2, -1.12, 0.5), 0.55 * G), 0.03)  # eye
        ops.add(tube([L(sx * 0.75, -1.45, 0.95), L(sx * 1.25, -0.95, 1.18), L(sx * 1.7, -0.25, 0.95)], [0.3, 0.38, 0.32]), 0.08)  # brow
        ops.add(tube([L(sx * 1.0, -1.45, 0.1), L(sx * 1.45, -1.05, -0.08), L(sx * 1.65, -0.5, 0.15)], [0.2, 0.24, 0.2]), 0.06)  # lower lid
        ops.sub(Sphere(L(sx * 0.42, -2.9, 0.2), 0.2 * G), 0.06)  # nostril
    for y, z in ((-1.7, 0.72), (-1.2, 1.12)):  # wrinkles over the nose
        ops.sub(tube([L(-0.6, y + 0.1, z - 0.05), L(0, y - 0.1, z + 0.12), L(0.6, y + 0.1, z - 0.05)], [0.1, 0.14, 0.1]), 0.06)
    # antennae: the right one reaches down to the shield, the left one is raised
    _antenna(ops, [L(-0.7, -0.9, 1.2), L(-1.6, -1.8, 2.5), L(-3.6, -2.7, 2.4), L(-5.0, -3.0, 0.0), np.array([-6.0, -7.7, H + 2.05])], 1, 1.25, (0.25, -0.9, 0.5))
    _antenna(ops, [L(0.7, -0.9, 1.2), L(1.2, -1.5, 3.1), L(2.4, -1.3, 5.0), L(4.3, -0.9, 5.8), L(5.9, -0.8, 4.7)], 2, 1.25, (0.0, -0.9, 0.5))
    f.apply_ops(ops.ops)


def _tail(ops, sp):
    """Tail curling up over the rump: lapped rings, then two broad paddle blades with veins."""
    p, t = sp.P[0], -sp.T[0]
    pts = [p - t * 0.6, p + t * 1.4 + (0, 0, 0.1), p + t * 2.6 + (0.1, 0.0, 1.8), p + t * 2.3 + (0.2, 0, 4.0), p + t * 1.2 + (0.2, 0, 5.7)]
    Q = np.array(spline(pts, 20))
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))])
    x = s / s[-1]
    ring = (s / 0.95) % 1.0
    r = 1.25 - 0.68 * x + 0.17 * (1 - ring) * _step(0, 0.12, ring)
    for i in range(0, len(Q) - 1, 8):
        ops.add(Tube(Q[i:i + 9], r[i:i + 9], exact=True), 0.3 if i == 0 else 0.03)
    e, d = Q[-1], _n(Q[-1] - Q[-4])
    side = _n(np.cross(d, (0.25, 1.0, 0.0)))
    th = config.fdm_pick(0.40, 0.58)
    for sg in (-1, 1):
        ax = _n(side * sg + d * 0.55)
        nr = _n(np.cross(ax, np.cross(side, d)))
        N = np.cross(side, d)
        tw = _n(N + nr * sg * 0.35)
        tw = _n(tw - ax * (tw @ ax))
        M = np.stack([np.cross(tw, ax), tw, ax], 1)
        c = e + ax * 1.95
        ops.add(Ellipsoid(c, (1.15, th, 2.05), M), 0.12)
        ops.add(_limb([e - d * 0.1, c, c + ax * 1.75], [0.6, 0.5, 0.36], 4), 0.10)
        for v in (-0.6, 0.1, 0.8):  # veins
            for q in (-1, 1):
                a = c + ax * v
                b = a + M[:, 0] * q * 0.72 + ax * 0.55
                ops.add(_limb([a + tw * 0.2, b + tw * 0.12], [0.3, 0.27], 2), 0.05)
                ops.add(_limb([a - tw * 0.2, b - tw * 0.12], [0.3, 0.27], 2), 0.05)
    ops.add(Sphere(e, 0.72), 0.12)


def _iron(H, seed):
    """The meal: a round shield with rim, boss, rivets and planks, bitten at the edge and holed; half a sword."""
    c = np.array([-5.5, -5.9, H + 0.95])
    M = rot_matrix(16, -14, 25)
    n1, n2 = Noise3(0.8, seed + 4), Noise3(0.35, seed + 5)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        x, y, z = (M[0, i] * dx + M[1, i] * dy + M[2, i] * dz for i in range(3))
        r, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        n, m = n1(X, Y, Z), n2(X, Y, Z)
        dome = 0.32 * (1 - (r / 3.6) ** 2)
        plank = 0.13 * np.clip(1 - np.abs(((x + 0.45) / 0.9) % 1.0 - 0.5) / 0.09, 0, 1) * (r > 1.2)
        rim = 0.24 * np.exp(-((r - 3.25) / 0.24) ** 4)
        boss = np.sqrt(np.clip(1.15 ** 2 - r * r, 0, None)) * 0.95
        flange = 0.16 * (r < 1.5)
        rivet = 0.2 * np.clip(1 - ((r - 3.22) ** 2 + (r * (((a * 6 / np.pi) % 1.0) - 0.5) * np.pi / 6) ** 2) / 0.06, 0, 1)
        top = dome + 0.25 - plank * 0.8 + rim * 1.2 + np.maximum(boss, flange) + rivet + 0.025 * m
        d = smax(np.abs(z - (top - config.fdm_pick(0.85, 1.1)) / 2) - (top + config.fdm_pick(0.85, 1.1)) / 2, r - 3.55 - 0.05 * n, 0.12)
        # bites out of the edge, and holes rusted through
        for bx, by, br in ((-1.4, -3.5, 1.25), (0.5, -3.75, 0.95), (3.3, 1.5, 0.95), (1.75, -1.6, 0.42), (-2.15, 0.9, 0.38)):
            d = smax(d, br + 0.05 * m + 0.08 * n - np.sqrt((x - bx) ** 2 + (y - by) ** 2), 0.08)
        return d * 0.8
    ops = [("add", Func(fn, c - 4.2, c + 4.2), 0.0)]
    # sword: hilt whole, blade eaten to a ragged stump
    a, e = np.array([4.0, -7.9, H + 0.62]), _n((0.93, 0.32, 0.02))
    sd = np.array([-e[1], e[0], 0])
    R = np.stack([e, sd, np.cross(e, sd)], 1)
    W = lambda x, y, z=0.0: a + R @ np.array([x, y, z], float)  # noqa: E731
    ops += [("add", Box(W(-2.0, 0, 0), np.array([2.1, 0.62, config.fdm_pick(0.32, 0.5)]), 0.14, R), 0.05),
            ("sub", Cone(W(-4.0, 0, 0.42), W(-0.2, 0, 0.42), 0.18), 0.06),
            ("add", _limb([W(0, -1.65, 0.1), W(0.05, 0, 0.12), W(0, 1.65, 0.1)], [0.4, 0.36, 0.4], 4), 0.05),
            ("add", _limb([W(0, 0, 0.1), W(2.1, 0, 0.1)], [0.36, 0.36], 3), 0.05),
            ("add", Ellipsoid(W(2.5, 0, 0.12), (0.56, 0.56, 0.45), R), 0.05)]
    ops += [("add", Torus(W(x, 0, 0.1), e, 0.34, 0.12), 0.03) for x in (0.6, 1.0, 1.4, 1.8)]
    for x, y, r in ((-4.1, 0.35, 0.55), (-3.3, -0.75, 0.42), (-2.3, 0.75, 0.36), (-1.3, -0.72, 0.3), (-3.0, 0.15, 0.24)):
        ops.append(("sub", Cone(W(x, y, -0.6), W(x, y, 0.9), r), 0.05))
    # flakes of rust
    rng = np.random.default_rng(seed)
    for bx, by, n in ((-1.6, -8.9, 9), (0.8, -7.2, 7), (-9.2, -1.6, 5)):
        for _ in range(n):
            q = np.array([bx + rng.normal(0, 0.75), by + rng.normal(0, 0.55), H + 0.42])
            if np.hypot(q[0], q[1]) < 10.8:
                z = rng.uniform(0.28, 0.5)
                ops.append(("add", Box(q, np.array([z, z * 0.75, 0.24]), 0.08, rot_matrix(rng.uniform(-25, 25), rng.uniform(-25, 25), rng.uniform(0, 180))), 0.04))
    return ops


def build(seed=53):
    global FIG_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    f = Field((-R - 0.3, -R - 0.3, H - 0.7), (R + 0.3, R + 0.3, H + 17.0), config.vox(0.09))
    sp = _Back(H)
    _shell(f, sp, seed)
    ops = OpList()
    for t, sx, k, a, ft, fw, r in ((0.74, -1, (-5.6, -2.0, 6.6), (-6.4, -1.6, 2.6), (-6.9, -1.2, 0.5), (-0.6, -1.0, 0), 1.0),
                                   (0.76, 1, (4.8, -4.2, 6.5), (5.5, -5.0, 2.6), (5.9, -5.0, 0.5), (0.45, -1.0, 0), 1.0),
                                   (0.26, -1, (-3.0, 5.4, 6.8), (-4.8, 7.0, 2.7), (-5.2, 7.2, 0.5), (-1.0, -0.2, 0), 1.08),
                                   (0.26, 1, (7.4, 3.0, 6.6), (8.6, 4.0, 2.7), (8.8, 3.9, 0.5), (1.0, -0.6, 0), 1.08)):
        p, _t, U, S, ww, _h = sp.at(t)
        out = S if S[0] * sx > 0 else -S
        _leg(ops, p + out * ww * 0.72 - U * 0.75, np.array(k) + (0, 0, H - 0.6), np.array(a) + (0, 0, H), np.array(ft) + (0, 0, H - 0.2), fw, r)
    _tail(ops, sp)
    f.apply_ops(ops.ops)
    _head(f, sp, H)
    f.apply_ops(_iron(H, seed))
    f.d -= config.fdm_pick(0.035, 0.08)  # grow thin edges over the minimum feature
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.where(Z < H + 0.8, np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2)), f.d).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R - 0.1)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    out = base + f.to_manifold()
    FIG_TOP = out.bounding_box()[5] - H
    return out


def measure_height(m):
    return FIG_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/rust_monster.py",
#  "items": [
#   {"id": "detail:rust_monster", "name": "Rust Monster", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 14.6, "preview": "dnd-minis/previews/detail/rust_monster.jpg", "hp": 27, "armor_class": 14, "challenge": 0.5, "stat_block": "Rust Monster (SRD 5.1)", "engraved": "HP 27",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["caves", "underdark"],
#     "features": ["armored plates", "feathered antennae", "paddle tail"],
#     "gear": ["rust flakes", "shield", "sword"],
#     "pose": ["sniffing out iron"],
#     "race": ["rust monster"],
#     "role": ["scavenger"],
#     "weapons": ["antennae", "bite"]}}
#  ]}
# ///

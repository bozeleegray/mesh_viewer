"""Behir, Huge in the SRD, on the 50 mm Large base like the other Huge figures: a twelve-legged serpentine
lightning-breather wound up a natural stone column, its head thrust out over the floor it has just scorched.

Built here:
- Body: one swept tube from the neck down round the column and out along the floor to the tail tip. Its relief is
  laid out in body coordinates (arc length, angle round the body): staggered keeled scales over the back and
  flanks, broad shingled scutes on the belly, and a crest of backswept spines.
- Six pairs of legs: the first pair claws at the air, four pairs grip the column above and below the body, the last
  pair stands on the floor.
- Head: long and crocodilian, with interlocking teeth, brow ridges, cheek spikes and two long swept horns.
- Cave floor: the column with flowstone ribs, stalagmites, veins of fulgurite fused into the rock by its breath, and
  the helmet, sword and shield of whoever stood there.

Statistics: name, size and hit points (HP 168) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, rot_matrix, smax
from detailed.canine import FlatCone, _basis, _n, _smoothstep
from detailed.parts import bezier_tube_ops
from detailed.undead import tube_chunks
from detailed.young_dragon import arclen, catmull, eye_details, limb_tube

META = {"name": "Behir", "diam": 50.0, "size": "L", "height": 34.0, "color": (74, 104, 150)}
TAGS = {"category": "monster", "race": "behir", "creature_type": "monstrosity", "role": "lightning-breathing ambusher",
        "weapons": ["bite", "claws", "lightning breath"], "gear": ["helmet", "sword", "shield"], "armor": "scale",
        "features": ["twelve legs", "serpent body", "crocodilian head", "swept horns", "back spines", "stone column",
                     "fulgurite"],
        "pose": "wound up a stone column, head thrust out with jaws open"}
HEAD_TOP = None
COL = np.array([0.5, 4.0])  # column axis
COL_H = 25.0


def col_r(z):
    """Mean column radius at height z above the base top: flared foot, narrow waist, widening again at the top."""
    return 4.3 + 2.6 * np.exp(-np.maximum(z, 0) / 3.0) + 0.9 * np.clip((z - 14.0) / 11.0, 0, 1) ** 2


def spine():
    """Control points (base top at z = 0), radii and back directions from the neck to the tail tip."""
    pts = [(-3.6, -8.2, 30.6), (-4.6, -5.4, 30.6), (-6.2, -2.0, 28.4)]
    rad = [2.1, 2.3, 2.7]
    dors = [(0, 0.15, 1), (-0.2, 0.3, 1), (-0.7, 0.3, 0.8)]
    for a in np.arange(180, -121, -25.0):  # down round the column
        z = np.interp(a, (-120, -95, 180), (3.0, 4.6, 24.0))
        r = np.interp(a, (-120, -40, 80, 180), (2.75, 3.2, 3.2, 2.9))
        q = col_r(z) + r + 0.1 + 1.6 * np.clip((-70 - a) / 50, 0, 1)
        e = np.array([math.cos(math.radians(a)), math.sin(math.radians(a))])
        w = np.clip((-60 - a) / 60, 0, 1)
        pts.append((COL[0] + q * e[0], COL[1] + q * e[1], z))
        rad.append(r)
        dors.append(tuple((1 - w) * e) + (0.25 + 0.9 * w,))
    for a, q, z, r in ((-143, 14.6, 2.3, 2.5), (-166, 17.0, 2.05, 2.25), (-190, 18.6, 1.8, 2.0), (-214, 19.4, 1.6, 1.75),
                       (-238, 19.6, 1.4, 1.5), (-262, 19.5, 1.2, 1.25), (-286, 19.3, 1.1, 1.05), (-308, 19.1, 1.3, 0.85),
                       (-326, 18.6, 2.9, 0.68), (-338, 17.6, 5.4, 0.55)):
        a = math.radians(a)
        pts.append((q * math.cos(a), q * math.sin(a), z))
        rad.append(r)
        dors.append((0, 0, 1))
    return pts, rad, dors


class Sweep:
    """A spline body: points, radii, arc length and a frame (tangent T toward the tail, dorsal D, side S)."""

    def __init__(self, pts, rad, dors, n=10):
        self.P = catmull(pts, n)
        self.s = arclen(self.P)
        u, k = np.linspace(0, len(pts) - 1, len(self.P)), np.arange(len(pts))
        self.r = np.maximum(np.interp(u, k, rad), config.r_haft(0.5))
        T = np.gradient(self.P, axis=0)
        self.T = T / np.linalg.norm(T, axis=1)[:, None]
        hint = np.stack([np.interp(u, k, np.asarray(dors, float)[:, i]) for i in range(3)], 1)
        D = hint - self.T * (hint * self.T).sum(1)[:, None]
        self.D = D / np.linalg.norm(D, axis=1)[:, None]
        self.S = np.cross(self.T, self.D)
        self.L = self.s[-1]

    def at(self, s):
        v = [np.array([np.interp(s, self.s, A[:, k]) for k in range(3)]) for A in (self.P, self.T, self.D, self.S)]
        return (*v, float(np.interp(s, self.s, self.r)))


def relief(f, sw, seed):
    """Keeled scales on the back and flanks and shingled belly scutes, in body coordinates."""
    near = np.nonzero(np.abs(f.d) < 1.0)
    ax = f.axes()
    X = np.stack([ax[k][near[k]] for k in range(3)], 1)
    fine = np.linspace(0, sw.L, int(sw.L / 0.08))
    C = np.stack([np.interp(fine, sw.s, sw.P[:, k]) for k in range(3)], 1)
    dist, i = cKDTree(C).query(X, workers=-1)
    s, rr = fine[i], np.interp(fine[i], sw.s, sw.r)
    D, S = (np.stack([np.interp(s, sw.s, A[:, k]) for k in range(3)], 1) for A in (sw.D, sw.S))
    v = X - C[i]
    a = np.arctan2((v * S).sum(1), (v * D).sum(1))  # 0 on the spine, +-pi on the belly
    # scale rows get shorter toward the tail with the radius: integrate 1 / pitch
    pitch = np.clip(0.52 * np.interp(fine, sw.s, sw.r), 0.75, 1.5)
    q = np.r_[0, np.cumsum(np.diff(fine) / pitch[1:])][i]
    n_a = 14
    amp = np.clip(rr / 2.8, 0.45, 1.0)
    best = np.full(len(s), -1.0)
    for k in (0, 1):  # two interleaved rows of pointed, keeled scales, the higher one showing
        row = np.floor(q + 0.5 * k)
        u = q + 0.5 * k - row  # 0 at the front of the scale, 1 at its point
        w = a * n_a / (2 * math.pi) + 0.5 * k
        w = np.abs(w - np.round(w)) * 2  # 0 on the keel, 1 at the side
        half = np.sqrt(np.clip(1.0 - np.clip((u - 0.35) / 0.65, 0, 1) ** 2, 0, 1))
        inside = np.clip((half - w) / 0.22, 0, 1)
        best = np.maximum(best, inside * (0.35 + 0.65 * u) + 0.3 * inside * np.exp(-(w / 0.22) ** 2))
    scales = 0.34 * best - 0.12
    ub = (q * 0.8) % 1.0
    scute = 0.26 * _smoothstep(0.0, 0.75, ub) * _smoothstep(1.0, 0.86, ub) - 0.08
    belly = _smoothstep(2.05, 2.25, np.abs(a))
    n1 = Noise3(1.8, seed)
    disp = amp * ((1 - belly) * scales + belly * scute + 0.05 * n1(*X.T))
    disp *= np.clip((1.0 - np.abs(dist - rr)) / 0.4, 0, 1) * _smoothstep(0.0, 1.5, s)
    f.d[near] -= disp.astype(np.float32)


def head_ops(c, R, gape=30.0):
    """Long crocodilian head at c (local -Y forward, +Z up): body ops, detail ops and eye information."""
    C = np.asarray(c, float)
    P = lambda q: C + R @ np.asarray(q, float)  # noqa: E731
    hinge = np.array([0, 0.9, -0.9])
    Rj = rot_matrix(gape, 0, 0)
    J = lambda q: P(hinge + Rj @ (np.asarray(q, float) - hinge))  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(q), rad, R if rr is None else R @ rr)  # noqa: E731
    pick = config.fdm_pick
    tip = pick(0.16, 0.46)
    body = [("add", E((0, 0.5, 0.2), (2.6, 2.8, 1.9)), 0.0),
            ("add", E((0, -3.6, 0.0), (1.75, 3.9, 1.05)), 1.0),
            ("add", E((0, -7.5, 0.05), (1.55, 1.35, 0.95)), 0.6),  # bulbous snout tip
            ("add", E((0, -7.6, 0.75), (0.95, 0.8, 0.5)), 0.4)]
    for sx in (-1, 1):
        body += [("add", Cone(P((sx * 1.55, -2.3, 1.15)), P((sx * 1.95, 1.2, 1.55)), 0.5, 0.75), 0.4),  # brow
                 ("add", Cone(P((sx * 0.7, -6.8, 0.75)), P((sx * 1.2, -2.6, 1.05)), 0.32, 0.42), 0.35),  # snout ridge
                 ("add", E((sx * 2.0, 0.6, -0.5), (1.1, 1.9, 1.3)), 0.6)]  # jaw muscle
    body += [("add", Ellipsoid(J((0, -3.2, -1.45)), (1.6, 4.2, 0.65), R @ Rj), 0.35),
             ("add", Ellipsoid(J((0, -6.8, -1.4)), (1.25, 1.0, 0.7), R @ Rj), 0.4),
             ("sub", Ellipsoid(J((0, -3.8, -0.75)), (0.95, 3.0, 0.42), R @ Rj), 0.2),
             ("add", E((0, 2.0, -1.2), (1.8, 2.0, 1.4)), 0.8)]
    det = []
    # tongue, arched off the floor of the mouth
    det += bezier_tube_ops(J((0, -0.6, -0.9)), J((0, -3.2, -0.3)), J((0, -5.4, -0.7)), 0.7, 0.5, n=8, k=0.15)
    n_t = pick(7, 5)
    for sx in (-1, 1):
        det.append(("sub", Ellipsoid(P((sx * 0.5, -8.15, 0.95)), (0.24, 0.34, 0.24), R), 0.08))
        for i in range(n_t):
            u = i / (n_t - 1)
            big = pick(1.0, 0.95) * (1.35 if i in (1, 4) else 0.85) * (1 - 0.25 * u)
            y, x = -7.9 + 6.3 * u, sx * (1.05 + 0.62 * _smoothstep(0.0, 0.25, u) - 0.12 * math.sin(math.pi * u))
            det.append(("add", Cone(P((x, y, -0.45)), P((x * 1.05, y - 0.1, -0.7 - big)), pick(0.42, 0.62), tip), 0.08))
            y, x = -7.4 + 6.0 * u, sx * (0.95 + 0.4 * _smoothstep(0.0, 0.25, u))
            det.append(("add", Cone(J((x, y, -1.2)), J((x * 1.08, y - 0.1, -0.8 + 0.85 * big)), pick(0.4, 0.6), tip), 0.08))
        # long horns: up, back and slightly in at the tips, with growth rings
        b = [P((sx * 1.5, 1.6, 1.4)), P((sx * 3.1, 5.4, 4.4)), P((sx * 2.5, 9.6, 3.9))]
        det += bezier_tube_ops(*b, 0.95, pick(0.24, 0.5), n=16, k=0.25)
        for t in (0.14, 0.23, 0.32, 0.41, 0.5):
            q = (1 - t) ** 2 * b[0] + 2 * t * (1 - t) * b[1] + t * t * b[2]
            d = _n((1 - t) * (b[1] - b[0]) + t * (b[2] - b[1]))
            r = 0.95 - 0.7 * t
            det.append(("add", Ellipsoid(q, (r + 0.2, r + 0.2, 0.3), _basis(d, (0, 0, 1))), 0.12))
        for y, z, ln in ((0.4, -0.9, 1.7), (1.7, -0.4, 2.3), (2.3, 0.5, 2.0)):  # cheek spikes
            q = P((sx * 2.5, y, z))
            det.append(("add", Cone(q, q + R @ np.array([sx * 0.55 * ln, 0.8 * ln, 0.1]), pick(0.55, 0.7), pick(0.2, 0.5)), 0.25))
    for y in (-5.6, -4.4, -3.2, -2.0):  # midline scutes on the snout
        det.append(("add", E((0, y, 0.95 + 0.06 * (y + 5.6)), (0.42, 0.5, 0.38)), 0.12))
    eyes = [(P((sx * 0.9, -1.5, 0.55)), R @ _n((sx, -0.35, 0.12))) for sx in (-1, 1)]
    return body, det, {"eyes": eyes, "top": P((0, 0, 0.4))}


def claw(a, d, down):
    """Hooked claw from the toe tip a along d, curling toward down."""
    return bezier_tube_ops(a, a + d * 0.85, a + d * 1.2 + down * 0.8, config.fdm_pick(0.46, 0.66), config.fdm_pick(0.2, 0.48), n=7, k=0.08)


def leg(sh, foot, fwd, out, pole, r, claws_down, toes=4):
    """A stout reptilian leg from the shoulder sh to a foot whose sole faces -out, toes fanned round fwd."""
    out, fwd = _n(out), _n(fwd - _n(out) * (fwd @ _n(out)))
    side = np.cross(out, fwd)
    wrist = foot + out * 0.9 - fwd * 0.5
    el = (sh + wrist) / 2 + pole
    body = [("add", Ellipsoid(sh, (1.35 * r, 1.35 * r, 1.35 * r)), 0.9),
            ("add", limb_tube([sh, el, wrist, foot + out * 0.45], [1.2 * r, 0.95 * r, 0.7 * r, 0.75 * r], n_per=7,
                              swell=((0.17, 0.2 * r),)), 0.4),
            ("add", Ellipsoid(foot + out * 0.4, (1.0, 1.0, 0.6), np.column_stack([side, fwd, out])), 0.35)]
    det = []
    for a in np.linspace(-52, 52, toes):
        a = math.radians(a)
        d = fwd * math.cos(a) + side * math.sin(a)
        tip = foot + d * 1.9 + out * 0.4
        body.append(("add", limb_tube([foot + d * 0.4 + out * 0.45, foot + d * 1.2 + out * 0.8, tip], config.fdm_pick([0.58, 0.56, 0.5], [0.66, 0.66, 0.62])), 0.12))
        det += claw(tip, d, claws_down)
    return body, det


def legs(sw, H):
    """The six pairs, front to back."""
    body, det = [], []

    def put(o):
        body.extend(o[0])
        det.extend(o[1])

    # first pair: raised off the column, clawing forward
    p, t, d, s, r = sw.at(8.0)
    for sg in (-1, 1):
        o = s * sg
        x = 1.0 if o[0] > 0 else -1.0
        sh = p + o * r * 0.8 - d * 0.6
        foot = sh + np.array([x * 2.6, -5.6, -2.4 if x > 0 else -1.2])
        put(leg(sh, foot, np.array([x * 0.1, -0.75, -0.6]), np.array([0, -0.6, 0.8]), np.array([x * 1.5, 1.2, -1.3]), 1.0,
                np.array([0, 0.3, -1.0])))
    # four pairs gripping the column, above and below the body
    for sv in (17.5, 27.0, 36.5, 46.0):
        p, t, d, s, r = sw.at(sv)
        for sg in (-1, 1):
            up = 1.0 if s[2] * sg > 0 else -1.0
            z = p[2] - H + up * (r + 2.7)
            a = math.atan2(p[1] - COL[1], p[0] - COL[0]) + 0.16
            z = float(np.clip(z, 1.0, COL_H - 1.8))
            e = np.array([math.cos(a), math.sin(a), 0.0])
            foot = np.array([COL[0], COL[1], H + z]) + e * (col_r(z) + 0.15)
            put(leg(p + s * sg * r * 0.72 + d * 0.2, foot, np.array([-e[1] * 0.7, e[0] * 0.7, up]), e, e * 1.7 + np.array([0, 0, up * 1.1]),
                    0.95, -e))
    # last pair on the floor
    p, t, d, s, r = sw.at(59.5)
    for sg in (-1, 1):
        o = _n(np.array([s[0], s[1], 0]) * sg)
        foot = p + o * (r + 2.7) - t * 1.2
        foot[2] = H + 0.25
        put(leg(p + o * r * 0.75 + np.array([0, 0, 0.3]), foot, o * 0.7 - t, np.array([0, 0, 1.0]), o * 1.0 + np.array([0, 0, 1.6]),
                0.95, np.array([0, 0, -1.0])))
    return body, det


def crest(sw):
    """Backswept spines along the back, tallest behind the head and over the shoulders."""
    ops, s = [], 1.6
    tf = config.fdm_pick(0.75, 1.1)
    while s < sw.L - 2.5:
        p, t, d, _s, r = sw.at(s)
        ln = float(np.interp(s, (0, 6, 45, 75, sw.L), (2.0, 2.8, 2.3, 1.5, 0.8)))
        b = p + d * (r - 0.3)
        ops.append(("add", FlatCone(b, b + d * ln + t * ln * 0.75, 0.3 * ln + 0.3, config.r_feature(0.15), tf, side=t, rr=0.3 * tf), 0.25))
        s += 0.62 * ln + 0.5
    return ops


def column(H, seed):
    """Natural stone column with a broken top: flowstone ribs, bulging bands and rough skin."""
    n1, n2 = Noise3(4.0, seed), Noise3(1.1, seed + 1)

    def fn(X, Y, Z):
        dx, dy, z = X - COL[0], Y - COL[1], Z - H
        a = np.arctan2(dy, dx)
        w = n1(X, Y, Z * 0.35)
        r = col_r(z) + 0.28 * np.abs(np.sin(6.5 * a + 2.2 * w)) ** 0.7 + 0.22 * np.sin(z * 1.25 + 2.5 * w) + 0.35 * w + 0.12 * n2(X, Y, Z)
        top = COL_H + 0.35 * dx - 0.25 * dy + 0.7 * w + 0.3 * n2(X, Y, Z)
        return smax(np.sqrt(dx * dx + dy * dy) - r, (z - top) * 0.8, 1.6) * 0.85

    return Func(fn, (COL[0] - 8.5, COL[1] - 8.5, H - 0.6), (COL[0] + 8.5, COL[1] + 8.5, H + COL_H + 4.5))


def fulgurite(f, H, rng):
    """Fulgurite: branching veins of fused rock standing out of the floor round a small pit where the bolt struck."""
    segs = []

    def grow(p, a, n, w, depth):
        a0, sg = a, rng.choice((-1, 1))
        for i in range(n):
            a = a0 + sg * rng.uniform(0.3, 0.55)
            sg = -sg
            q = p + rng.uniform(2.0, 2.9) * np.array([math.cos(a), math.sin(a)])
            if np.hypot(*q) > 21.6:
                return
            w1 = max(0.85 * w, 0.42)
            segs.append((p, q, w, w1))
            if depth and i == 1:
                grow(q, a0 - 0.95 * sg, 2, w1, depth - 1)
            p, w = q, w1

    c = np.array([-1.6, -15.2])
    for deg in (8, 62, 128, 186, 238, 305):
        grow(c, math.radians(deg), 4, 0.62, 1)
    f.add(Ellipsoid((c[0], c[1], H), (2.4, 2.4, 0.8)), k=0.3)
    for p, q, w0, w1 in segs:
        f.add(Cone((*p, H + 0.2), (*q, H + 0.2), w0, w1), k=0.12)
    f.sub(Ellipsoid((c[0], c[1], H + 1.35), (1.7, 1.7, 0.85)), k=0.2)


def relics(f, H):
    """What is left of the last visitor: a helmet, a sword and a dented round shield."""
    c, R = np.array([11.6, -14.2, H + 0.95]), rot_matrix(14, 20, -20)
    P = lambda q: c + R @ np.asarray(q, float)  # noqa: E731
    f.add(Ellipsoid(c, (2.8, 3.0, config.fdm_pick(0.6, 0.95)), R), k=0.05)  # brim
    f.add(Ellipsoid(P((0, 0, 0.1)), (1.85, 2.05, 2.2), R), k=0.25)  # skull
    comb = [P((0, 2.05 * math.cos(t), 0.1 + 2.25 * math.sin(t))) for t in np.linspace(0.35, math.pi - 0.35, 9)]
    for p, q in zip(comb[:-1], comb[1:]):
        f.add(Cone(p, q, 0.42), k=0.08)
    for t in np.radians((20, 55, 125, 160, 200, 235, 305, 340)):  # rivets round the band
        f.add(Ellipsoid(P((1.85 * math.cos(t), 2.05 * math.sin(t), 0.75)), (0.32, 0.32, 0.32)), k=0.05)
    # sword lying across the floor
    a, d = np.array([3.4, -18.8, H + 0.55]), _n((0.98, -0.12, 0))
    n = np.array([-d[1], d[0], 0])
    Q = np.column_stack([d, n, (0, 0, 1)])
    f.add(Box(a + d * 4.6, (4.0, 0.75, config.fdm_pick(0.42, 0.65)), 0.15, Q), k=0.05)
    f.add(Cone(a + d * 8.4, a + d * 9.7, 0.55, 0.35), k=0.2)
    f.add(Box(a + d * 0.6, (0.42, 1.9, 0.5), 0.2, Q), k=0.05)
    f.add(Cone(a + d * 0.6, a - d * 1.8, 0.48), k=0.05)
    f.add(Ellipsoid(a - d * 2.1, (0.72, 0.72, 0.6)), k=0.05)
    # shield leaning on a stone
    c, n = np.array([17.2, -8.2, H + 1.7]), _n((0.45, -0.5, 0.75))
    u = _n(np.cross(n, (0, 0, 1.0)))
    B = np.column_stack([u, np.cross(n, u), n])
    f.add(Ellipsoid(c - n * 1.7, (2.4, 2.4, 1.5), B), k=0.3)
    L = lambda X, Y, Z: [(X - c[0]) * B[0, i] + (Y - c[1]) * B[1, i] + (Z - c[2]) * B[2, i] for i in range(3)]  # noqa: E731

    def disc(X, Y, Z):
        x, y, z = L(X, Y, Z)
        rho = np.sqrt(x * x + y * y)
        rim = 0.25 * np.exp(-((rho - 2.75) / 0.3) ** 2)
        planks = -0.12 * np.exp(-((np.abs((x / 1.1) % 1 - 0.5)) / 0.09) ** 2) * (rho < 2.4)
        return np.maximum(rho - 3.05, np.abs(z) - config.fdm_pick(0.5, 0.7) - rim - planks) * 0.85

    f.add(Func(disc, c - 3.6, c + 3.6), k=0.05)
    f.add(Ellipsoid(c + n * 0.5, (0.85, 0.85, 0.7), B), k=0.08)


def stalagmites(f, H, seed):
    n = Noise3(0.9, seed)
    for x, y, r, h in ((-9.6, 9.0, 1.5, 6.2), (-7.8, 11.2, 1.1, 3.8), (-11.2, 6.6, 1.0, 2.8), (10.6, 14.2, 1.4, 5.0),
                       (13.0, 12.2, 1.0, 3.0), (-17.4, -11.6, 1.3, 3.6), (-15.4, -13.6, 0.95, 2.2)):
        f.add(Displace(Cone((x, y, H), (x + 0.1, y, H + h), r, 0.45), lambda X, Y, Z: 0.22 * n(X, Y, Z * 1.6), 0.25), k=0.6)


def build(seed=1104):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    pts, rad, dors = spine()
    sw = Sweep([(x, y, z + H) for x, y, z in pts], rad, dors)
    f = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 41.0), config.vox(config.fdm_pick(0.14, 0.15)))
    # ---- the beast
    f.apply_ops([("add", tb, 0.1) for tb in tube_chunks(sw.P, list(sw.r), 12, exact=True)])
    relief(f, sw, seed)
    hR = rot_matrix(14, 0, 14)
    hb, hd, info = head_ops(sw.P[0] + np.array([0.3, -2.4, 0.5]), hR)
    lb, ld = legs(sw, H)
    g = Field(f.lo, f.lo + f.h * (f.n - 1) - 1e-6, f.h)
    g.apply_ops(hb + lb)
    # fine pebbly scales on the head and limbs
    near = np.nonzero(np.abs(g.d) < 0.5)
    X = g.lo + g.h * np.stack(near, 1)
    c = np.unique(np.round(X / 0.62), axis=0) * 0.62
    c += rng.uniform(-0.22, 0.22, c.shape)
    d2, _ = cKDTree(c).query(X, k=2, workers=-1)
    g.d[near] -= (0.11 * _smoothstep(0.0, 0.2, d2[:, 1] - d2[:, 0]) - 0.06).astype(np.float32)
    k = 0.5
    h = np.clip(0.5 + 0.5 * (g.d - f.d) / k, 0, 1)
    f.d = (g.d * (1 - h) + f.d * h - k * h * (1 - h)).astype(np.float32)
    del g, h
    for op, p, k in crest(sw) + hd + ld:
        f.apply(p, op, k)
    eye_details(f, info)
    top = f.surface_point(info["top"], (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(top[2] - H) if top is not None else None
    # ---- the cave
    f.add(column(H, seed + 3), k=0.15)
    stalagmites(f, H, seed + 5)
    fulgurite(f, H, np.random.default_rng(seed + 9))
    relics(f, H)
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - Z).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    base, _ = textured_base(D, "rocky", seed=seed)
    parts = sorted((base + f.to_manifold()).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only sub-millimetre crumbs cut off by the rim may be dropped
        if q.volume() > 0.5:
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3 at {q.bounding_box()}")
    return parts[0]


def measure_height(m):
    """Crown of the skull above the base top (horns excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/behir.py",
#  "items": [
#   {"id": "detail:behir", "name": "Behir", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/behir.jpg", "hp": 168, "armor_class": 17, "challenge": 11.0, "stat_block": "Behir (SRD 5.1)", "engraved": "HP 168",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["monstrosity"],
#     "damage": ["acid", "bludgeoning", "lightning", "piercing", "slashing"],
#     "environment": ["caves", "underdark"],
#     "features": ["back spines", "crocodilian head", "fulgurite", "serpent body", "stone column", "swept horns", "twelve legs"],
#     "gear": ["helmet", "shield", "sword"],
#     "immunity": ["lightning"],
#     "pose": ["wound up a stone column, head thrust out with jaws open"],
#     "race": ["behir"],
#     "role": ["lightning-breathing ambusher"],
#     "weapons": ["bite", "claws", "lightning breath"]}}
#  ]}
# ///

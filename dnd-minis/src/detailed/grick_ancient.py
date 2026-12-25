"""Grick Ancient, Large, 50 mm base: a huge old cave worm wound round a broken pillar, rearing over its top with
four long thorned tentacles thrown wide and its hooked beak agape.

Body: one seamless tube (`grick.Worm`). The tail lies on the floor at the front left, runs round the back, then
climbs the pillar in a rising coil and arches forward over the broken top. Age shows on it: jagged crags of stone
grown out of the back, wide wrinkles, and the weapons of those who tried before, still stuck in the hide (a
sword, a spear stump and two arrows).

Head: a rolled neck fold, an eyeless crown of lapped stony plates with a crest of horns, thick creased lips and a
two-part hooked beak. Tentacles: four in an X, wrinkled on the back, with hooked thorns down the grasping face and a
barbed tip; the lower right one is coiled round a spear it has torn from its last victim.

Base (flagstone): a fluted pillar on a square plinth, a fallen drum, broken stones, and the victim's skull, ribs,
helm and sword.

No SRD stat block, so the base is engraved with the name only. The pose and scene are original.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, frame, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.grick import Worm, helm_ops, sword_ops
from detailed.magma_mephit import crust_fn
from detailed.parts import bone_ops
from detailed.undead import Tube, rf, ribcage_ops, skull_ops, spline
from village.vkit import fill_voids

META = {"name": "Grick Ancient", "diam": 50.0, "size": "L", "height": 43.3, "color": (146, 148, 128)}
TAGS = {"category": "monster", "race": "grick", "creature_type": "aberration", "role": "hunter",
        "weapons": ["tentacles", "beak"], "gear": ["spear", "sword", "helm"], "armor": "none",
        "features": ["worm body", "tentacles", "beak", "stony crags", "horn crest", "embedded weapons", "broken pillar", "skeleton"],
        "pose": "wound round a broken pillar, rearing over its top with tentacles spread"}
HEAD_TOP = None
UP = np.array([0, 0, 1.0])
COL = np.array([0.0, 2.5])  # pillar axis
COL_R, COL_H = 4.5, 25.0

# (azimuth round the pillar, 0 = front, + = toward its left; distance; height above the floor; radius)
COIL = [(48, 20.6, 0.6, 0.65), (62, 19.8, 1.1, 1.2), (82, 18.6, 1.7, 1.85), (108, 17.6, 2.2, 2.4), (140, 16.6, 2.7, 2.9),
        (172, 15.8, 3.1, 3.3), (205, 14.6, 3.4, 3.55), (240, 12.2, 3.8, 3.7), (278, 9.2, 5.4, 3.75), (318, 8.0, 8.3, 3.7),
        (360, 7.8, 11.2, 3.65), (405, 7.8, 14.4, 3.55), (450, 7.8, 17.8, 3.5), (495, 8.0, 21.6, 3.4), (535, 8.6, 26.4, 3.3)]
NECK = [(0.2, 11.2, 31.6, 3.2), (0.2, 9.4, 36.6, 3.15), (0.0, 4.6, 39.4, 3.2), (-0.2, -0.6, 39.0, 3.3)]


def worm_line(H):
    """Dense centreline, radii, dorsal vectors and tangents."""
    P = []
    for az, d, z, r in COIL:
        a = math.radians(az)
        P.append((COL[0] + d * math.sin(a), COL[1] - d * math.cos(a), z, r))
    pts = np.array(spline([np.array(p) for p in P + NECK], 110))
    Q, r = pts[:, :3] + (0, 0, H), pts[:, 3]
    T = np.gradient(Q, axis=0)
    T /= np.linalg.norm(T, axis=1, keepdims=True)
    z = Q[:, 2] - H
    climb = np.clip((z - 3.4) / 4.0, 0, 1)[:, None]
    over = np.clip((z - 24.0) / 6.0, 0, 1)[:, None]
    away = np.c_[Q[:, :2] - COL, np.zeros(len(Q))]
    away /= np.linalg.norm(away, axis=1, keepdims=True)
    hint = (1 - climb) * UP + climb * (away + 0.35 * UP)
    hint = (1 - over) * hint + over * np.array([0, 0.75, 0.65])
    dor = hint - T * np.einsum("ij,ij->i", hint, T)[:, None]
    dor /= np.linalg.norm(dor, axis=1, keepdims=True)
    return Q, r, dor, T


def crag_ops(worm, T, seed):
    """Stone grown out of the hide: leaning crags along the spine, lapped plates beside them, knobs on the flanks."""
    rng = np.random.default_rng(seed)
    rock = crust_fn(seed, amp=0.2, crack=0.07, cell=1.1)
    ops = []
    for m in range(5, int(worm.phase[-1]) - 1):
        i = int(np.searchsorted(worm.phase, m + 0.5))
        r, d, t, c0 = worm.r[i], worm.dorsal[i], T[i], worm.Q[i]
        s = np.cross(t, d)
        for a, q in ((-30, 0.34), (30, 0.34)) + (((-66, 0.2), (66, 0.2)) if m % 2 else ((-48, 0.16), (52, 0.18))):
            a = math.radians(a + rng.uniform(-5, 5))
            n = d * math.cos(a) + s * math.sin(a)
            w = max(q * r * rng.uniform(0.85, 1.15), 0.4)
            R = np.stack([np.cross(n, t), t, n], 1) @ rot_matrix(-12, 0, rng.uniform(-15, 15))
            ops.append(("add", Displace(Ellipsoid(c0 + n * (r - 0.05), (w, w * 1.05, 0.35 + 0.35 * w), R), rock, 0.2), 0.08))
        # a crag: a faceted cone raked back toward the tail, tallest on the raised body
        h = r * rng.uniform(0.42, 0.62) * (1.0 if m % 2 else 0.72)
        p = c0 + d * (r - 0.6)
        tip = p + d * (h + 0.6) - t * h * 0.55 + s * rng.uniform(-0.25, 0.25)
        ops.append(("add", Displace(Cone(p, tip, 0.36 * r, rf(0.36)), rock, 0.2), 0.12))
        ops.append(("add", Displace(Cone(p + s * 0.25 * r, p + s * 0.3 * r + d * h * 0.75 - t * h * 0.2, 0.24 * r, rf(0.34)), rock, 0.2), 0.1))
    return ops


def tentacle_ops(L, a, pts, seed, r0=1.75, grip=None):
    """A tentacle in the head frame L (x side, y forward, z up) at angle a (deg) round the mouth, through pts
    (outward, forward, sideways). grip: world points appended at the end (a coil round something)."""
    rng = np.random.default_rng(seed)
    a = math.radians(a)
    out, tan = np.array([math.cos(a), 0, math.sin(a)]), np.array([-math.sin(a), 0, math.cos(a)])
    fw = np.array([0, 1.0, 0])
    C = [L.p(o * out + y * fw + z * tan) for o, y, z in pts] + list(grip or [])
    Q = np.array(spline(C, 60))
    ds = np.linalg.norm(np.diff(Q, axis=0), axis=1)
    arc = np.r_[0.0, np.cumsum(ds)]
    even = np.linspace(0, arc[-1], int(arc[-1] / 0.05))  # even spacing along the tentacle
    Q = np.stack([np.interp(even, arc, Q[:, k]) for k in range(3)], 1)
    u = even / arc[-1]
    r = r0 * (1 - u) ** 0.8 + 0.62 * u + 0.18 * np.exp(-((u - 0.3) / 0.14) ** 2)
    T = np.gradient(Q, axis=0)
    T /= np.linalg.norm(T, axis=1, keepdims=True)
    # grasping face: the inside of the curl, smoothed along the length
    K = np.gradient(T, axis=0)
    ker = np.hanning(121)
    K = np.stack([np.convolve(np.pad(K[:, k], 60, mode="edge"), ker / ker.sum(), "valid") for k in range(3)], 1)
    ref = L.R @ (fw * 0.8 - out)
    inner = K / (np.linalg.norm(K, axis=1, keepdims=True) + 1e-9) + 0.35 * ref
    inner -= T * np.einsum("ij,ij->i", inner, T)[:, None]
    inner /= np.linalg.norm(inner, axis=1, keepdims=True)
    ops = [("add", Worm(Q, r, -inner, 0.42 + 0.4 * r, seed, relief=1.25), 0.7)]
    end = int(len(Q) * (0.55 if grip else 0.9))
    for i in range(int(3.4 / 0.05), end, int(config.fdm_pick(1.75, 2.3) / 0.05)):  # hooked thorns
        n, t = inner[i], T[i]
        side = np.cross(n, t)
        ln = 1.0 + 0.75 * r[i]
        for g in (-1, 1) if r[i] > 1.05 else (0,):
            n2 = _n(n + side * 0.55 * g)
            p = Q[i] + n2 * r[i] * 0.6
            ops.append(("add", Tube([p, p + n2 * (r[i] * 0.4 + ln * 0.5), p + n2 * (r[i] * 0.4 + ln * 0.85) - t * ln * 0.55],
                                    [0.3 + 0.26 * r[i], rf(0.42), rf(0.3)]), 0.1))
    for w in (0.2, 0.36, 0.52, 0.68):  # stony spurs on the back
        i = int(w * (len(Q) - 1))
        if grip and w > 0.55:
            continue
        n, t = -inner[i], T[i]
        p = Q[i] + n * r[i] * 0.5
        h = 1.5 * (1 - 0.35 * w) + rng.uniform(-0.1, 0.2)
        ops.append(("add", Tube([p, p + n * (r[i] * 0.5 + h * 0.5), p + n * (r[i] * 0.5 + h) - t * h * 0.6], [0.8 * r[i], rf(0.5), rf(0.32)]), 0.15))
    if not grip:
        k = int(1.1 / 0.05)
        ops.append(("add", Cone(Q[-k], Q[-k] - inner[-k] * 1.6 - T[-k] * 1.1, rf(0.5), rf(0.32)), 0.1))
        ops.append(("add", Cone(Q[-1], Q[-1] + T[-1] * 1.5 + inner[-1] * 0.5, rf(0.55), rf(0.32)), 0.05))
    return ops


def head_ops(L, seed):
    rock = crust_fn(seed, amp=0.18, crack=0.08, cell=1.2)
    soft = Noise3(1.5, seed + 3)
    fwd = L.R[:, 1]
    ops = [("add", Displace(Torus(L.p((0, -3.0, 0)), fwd, 3.3, 1.05), lambda X, Y, Z: 0.25 * soft(X, Y, Z), 0.27), 0.5),
           ("add", Displace(Torus(L.p((0, -4.6, -0.1)), fwd, 2.95, 0.8), lambda X, Y, Z: 0.22 * soft(X, Y, Z), 0.24), 0.4),
           ("add", Displace(L.ell((0, -0.2, 0), (4.1, 4.3, 3.85)), rock, 0.2), 0.4)]
    # crown: three rows of lapped plates, each lying over the one in front of it
    for y, z, w, l, tilt in ((2.3, 3.05, 2.1, 1.7, -20), (0.3, 3.65, 2.5, 1.8, -6), (-1.8, 3.75, 2.3, 1.7, 8)):
        ops.append(("add", Displace(L.ell((0, y, z), (w, l, 0.85), rot_matrix(tilt)), rock, 0.2), 0.08))
        for sx in (-1, 1):
            ops.append(("add", Displace(L.ell((sx * 2.65, y - 0.2, z - 1.25), (1.3, l * 0.85, 0.8), rot_matrix(tilt, sx * 48)), rock, 0.2), 0.08))
    for x, y, z, h in ((0, 1.7, 3.7, 1.9), (0, -0.7, 4.2, 2.6), (0, -3.0, 4.0, 2.4), (2.4, -1.9, 3.3, 3.0), (-2.4, -1.9, 3.3, 3.0),
                       (3.5, -2.2, 1.4, 2.4), (-3.5, -2.2, 1.4, 2.4)):  # horns swept back
        o = _n(np.array([x * 0.75, 0, z]))
        p = np.array([x, y, z]) - o * 0.5
        ops.append(("add", Tube([L.p(p), L.p(p + o * h * 0.5 + (0, -0.35 * h, 0)), L.p(p + o * h * 0.8 + (0, -1.05 * h, 0))], [0.95, 0.68, rf(0.34)]), 0.18))
    return ops


def mouth_ops(L, seed):
    """Lips, throat and beak; after the tentacles, so their roots do not fill the mouth."""
    soft = Noise3(1.0, seed + 5)
    fwd = L.R[:, 1]
    ops = [("add", Displace(Torus(L.p((0, 3.5, 0)), fwd, 2.95, 0.85), lambda X, Y, Z: 0.18 * soft(X, Y, Z), 0.2), 0.25),
           ("sub", L.ell((0, 4.2, 0), (2.55, 3.2, 2.6)), 0.15)]
    for j in range(config.fdm_pick(18, 12)):  # creases across the lips
        a = 2 * math.pi * (j + 0.5) / config.fdm_pick(18, 12)
        e = np.array([math.cos(a), 0, math.sin(a)])
        ops.append(("sub", Cone(L.p(e * 2.5 + (0, 4.6, 0)), L.p(e * 3.9 + (0, 4.0, 0)), 0.16), 0.1))
    # beak: broad at the root, each half a stack of ellipsoids narrowing to its hook
    up = [(0, 1.0, 1.6), (0, 3.4, 2.6), (0, 5.8, 3.0), (0, 7.8, 2.3), (0, 8.7, 0.9), (0, 8.6, -0.1)]
    lo = [(0, 1.0, -1.7), (0, 3.2, -2.75), (0, 5.0, -3.35), (0, 6.4, -3.2), (0, 7.1, -2.4)]
    ops.append(("add", Tube([L.p(q) for q in up], [1.3, 1.25, 1.0, 0.72, 0.48, rf(0.3)], exact=True), 0.1))
    ops.append(("add", Tube([L.p(q) for q in lo], [1.1, 1.05, 0.82, 0.55, rf(0.3)], exact=True), 0.1))
    for sx in (-1, 1):
        ops.append(("add", Tube([L.p((sx * 1.6, 1.0, 1.0)), L.p((sx * 1.4, 3.8, 1.75)), L.p((sx * 0.9, 6.0, 2.1)), L.p((sx * 0.2, 7.8, 1.6))], [0.6, 0.55, 0.5, 0.45]), 0.3))
        ops.append(("add", Tube([L.p((sx * 1.5, 1.0, -1.7)), L.p((sx * 1.2, 3.6, -2.4)), L.p((sx * 0.6, 5.6, -2.8)), L.p((0, 6.7, -2.7))], [0.55, 0.5, 0.45, 0.4]), 0.3))
    ops.append(("add", Tube([L.p((0, 2.6, 3.6)), L.p((0, 4.6, 3.95)), L.p((0, 6.8, 3.75)), L.p((0, 8.5, 2.2))], [rf(0.45)] * 4), 0.25))  # keel
    ops.append(("add", Tube([L.p((0, 0.5, -0.9)), L.p((0, 3.2, -1.2)), L.p((0, 5.0, -0.9)), L.p((0, 6.2, 0.0))], [0.9, 0.75, 0.6, 0.45]), 0.2))  # tongue
    return ops


def pillar_ops(H, seed):
    """Fluted pillar of three drums, broken off at the top, on a square plinth."""
    n = Noise3(2.6, seed)
    fine = Noise3(0.7, seed + 1)
    cx, cy = COL

    def col(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = X - cx, Y - cy, Z - H
        r, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        drum = np.floor((z - 2.6) / 7.8)
        flute = 0.42 * np.abs(np.sin(7 * (a + 0.12 * drum))) ** 0.7
        joint = 0.5 * np.clip(1 - np.abs((z - 2.6) - 7.8 * np.round((z - 2.6) / 7.8)) / 0.38, 0, 1)
        side = r - (COL_R - 0.35 + flute - joint) - 0.22 * np.clip(n(X, Y, Z) - 0.35, 0, 1) * 3 + 0.05 * fine(X, Y, Z)
        top = (z - (COL_H - 1.2 + 0.32 * x - 0.28 * y + 1.5 * n(X, Y, Z * 0.2) + 0.25 * fine(X, Y, Z))) * 0.8
        return np.maximum(np.maximum(side * 0.8, top), -0.5 - z)
    chip = lambda X, Y, Z: 0.2 * n(X, Y, Z) + 0.06 * fine(X, Y, Z)  # noqa: E731
    return [("add", Func(col, (cx - 5.2, cy - 5.2, H - 0.5), (cx + 5.2, cy + 5.2, H + COL_H + 5)), 0.0),
            ("add", Displace(Box((cx, cy, H + 0.6), (5.6, 5.6, 0.9), 0.25, rot_matrix(0, 0, 8)), chip, 0.27), 0.1),
            ("add", Displace(Torus((cx, cy, H + 1.9), UP, 4.4, 0.75), chip, 0.27), 0.1)]


def drum_ops(c, axis, L, r, seed):
    """A fallen, fluted drum lying on its side, one end broken."""
    u, v, w = frame(axis)
    n = Noise3(1.8, seed)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = [X - c[0], Y - c[1], Z - c[2]]
        a, b, t = (sum(e[k] * d[k] for k in range(3)) for e in (u, v, w))
        rad, ang = np.sqrt(a * a + b * b), np.arctan2(b, a)
        side = rad - (r - 0.35 + 0.42 * np.abs(np.sin(7 * ang)) ** 0.7)
        ends = np.maximum(-t - L, t - L - 0.35 * a - 0.9 * n(X, Y, Z))
        pin = 0.6 - np.maximum(np.maximum(np.abs(a), np.abs(b)) - 0.5, np.abs(t + L) - 0.1)  # dowel hole
        return np.maximum(np.maximum(side, ends) * 0.8, pin - 0.6)
    e = L + r + 1.5
    return [("add", Func(fn, np.asarray(c) - e, np.asarray(c) + e), 0.05)]


def spear_ops(p, q, head=True):
    """Spear haft from the splintered butt p to the head at q."""
    p, q = np.asarray(p, float), np.asarray(q, float)
    d = _n(q - p)
    u, v, _ = frame(d)
    r = config.fdm_pick(0.58, 0.68)
    ops = [("add", Cone(p, q, r, r), 0.05)]
    for a in (0.3, 2.4, 4.4):  # splinters
        e = u * math.cos(a) + v * math.sin(a)
        ops.append(("add", Cone(p + e * 0.22, p + e * 0.3 - d * (0.8 + 0.25 * a), 0.4, rf(0.3)), 0.05))
    if head:
        M = np.stack([u, v, d], 1)
        ops += [("add", Cone(q - d * 0.3, q + d * 1.0, 0.85, 0.7), 0.1),
                ("add", Torus(q - d * 0.3, d, 0.65, 0.28), 0.05),
                ("add", Ellipsoid(q + d * 2.4, (1.5, 0.6, 2.1), M), 0.15),
                ("add", Cone(q + d * 2.6, q + d * 5.0, 0.75, rf(0.32)), 0.25)]
    return ops


def stuck_ops(worm, T, H):
    """Weapons left in the hide: a sword hilt, a spear stump and two arrows."""
    ops = []

    def at(az_t, side, lean):
        i = int(az_t * (len(worm.Q) - 1))
        d, t = worm.dorsal[i], T[i]
        s = np.cross(t, d)
        a = math.radians(side)
        n = d * math.cos(a) + s * math.sin(a)
        return worm.Q[i] + n * (worm.r[i] - 0.8), _n(n + t * lean[0] + UP * lean[1])
    p, d = at(0.60, 12, (0.1, 0.45))  # sword, buried to half its blade
    u, v, _ = frame(d)
    M = np.stack([u, v, d], 1)
    G = Local(p, M)
    ops += [("add", G.box((0, 0, 1.9), (1.0, 0.5, 2.3), 0.2), 0.1), ("add", G.box((0, 0, 4.4), (2.3, 0.55, 0.5), 0.2), 0.05),
            ("add", G.cone((0, 0, 4.4), (0, 0, 7.2), 0.55, 0.55), 0.05), ("add", G.sphere((0, 0, 7.6), 0.85), 0.05)]
    ops += [("add", Torus(G.p((0, 0, z)), d, 0.5, 0.2), 0.03) for z in (5.3, 5.9, 6.5)]
    p, d = at(0.40, -34, (-0.3, 0.3))
    ops += spear_ops(p + d * 6.5, p, head=False)
    for t_, side, lean in ((0.875, 48, (-0.35, 0.25)), (0.83, -44, (-0.3, 0.35))):
        p, d = at(t_, side, lean)
        u, v, _ = frame(d)
        r = config.fdm_pick(0.45, 0.58)
        ops.append(("add", Cone(p, p + d * 5.6, r, r), 0.1))
        for k in range(3):  # fletching
            a = 2 * math.pi * k / 3
            e = u * math.cos(a) + v * math.sin(a)
            M = np.stack([e, np.cross(d, e), d], 1)
            ops.append(("add", Box(p + d * 4.7 + e * 0.5, (0.65, config.fdm_pick(0.34, 0.52), 1.05), 0.1, M), 0.05))
    return ops


def build(seed=1136):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    V = lambda *p: np.array([p[0], p[1], p[2] + H], float)  # noqa: E731
    f = Field((-R, -R, H - 0.7), (R, R, H + 56.0), config.vox(0.18))
    rng = np.random.default_rng(seed)
    rock = crust_fn(seed, amp=0.25, crack=0.08, cell=1.3)
    # ---- pillar, rubble and the last victim
    ops = pillar_ops(H, seed)
    ops += drum_ops(V(-14.6, -10.4, 3.3), (0.75, -0.62, 0), 2.7, 3.7, seed + 4)
    for x, y, s in ((-19.0, -4.0, 1.5), (-9.4, -16.6, 1.3), (-8.0, -13.2, 0.9), (19.6, -9.5, 1.2), (-20.8, 1.2, 0.9), (20.4, 7.6, 0.8),
                    (5.0, 21.4, 1.1), (-13.0, 18.6, 1.0), (21.6, -3.6, 0.9), (-2.8, -21.2, 0.8)):
        ops.append(("add", Displace(Box(V(x, y, s * 0.4), (s * 1.2, s, s * 0.75), 0.15, rot_matrix(*rng.uniform(-18, 18, 2), rng.uniform(0, 90))), rock, 0.25), 0.1))
    Rl = np.array([[0, 0, -1.0], [1.0, 0, 0], [0, -1.0, 0]])  # chest up, head toward -x
    turn = rot_matrix(0, 0, -168)
    rc = V(5.4, -13.6, 1.9)
    o, _ = ribcage_ops(rc, turn @ Rl, 1.25, r=0.44, droop=0.3)
    ops += o
    ops.append(("add", Tube([rc + turn @ np.array([-5.4, 0, -1.3]), rc + turn @ np.array([0, 0, -1.7]), rc + turn @ np.array([6.0, 0.4, -1.4])], [0.75, 0.9, 0.7]), 0.1))
    o, _ = skull_ops(V(12.6, -15.6, 2.1), rot_matrix(0, 10, 12), 1.12, jaw_open=20)
    ops += o
    ops += helm_ops(V(18.2, -12.6, 1.3), 55, -38, 14)
    ops += sword_ops(V(-5.6, -20.8, 0.6), V(6.4, -20.2, 0.5))
    for a, b in (((-0.6, -16.4), (-5.2, -13.0)), ((8.4, -9.4), (14.6, -9.6)), ((-16.6, 14.0), (-20.4, 9.2))):
        ops += bone_ops(V(*a, 0.5), V(*b, 0.5), r=0.55, knob=0.95)
    f.apply_ops(ops)
    # ---- the worm
    Q, r, dor, T = worm_line(H)
    worm = Worm(Q, r, dor, 0.4 + 0.45 * r, seed, relief=1.6)
    f.add(worm, 0.0)
    f.apply_ops(crag_ops(worm, T, seed + 7) + stuck_ops(worm, T, H))
    fw = _n(np.array([-0.1, -1.0, -0.1]))
    s = _n(np.cross(fw, UP))
    L = Local(Q[-1] + fw * 2.6, np.stack([s, fw, np.cross(s, fw)], 1))
    # L.x points to world -X (its right side), so angles under 90 and over 270 are on its right
    ops = head_ops(L, seed + 11)
    ops += tentacle_ops(L, 38, [(2.2, 1.0, 0), (6.0, 0.4, 0.3), (10.8, 1.0, 1.2), (14.6, 4.0, 1.8), (15.2, 8.2, 1.0), (12.4, 10.6, -0.4), (10.0, 9.0, -0.8)], seed + 20)
    ops += tentacle_ops(L, 145, [(2.2, 1.0, 0), (6.2, 0.2, -0.4), (11.6, 0.0, -1.8), (16.0, 2.0, -2.0), (17.6, 6.0, 0.2), (15.2, 9.0, 1.8), (12.4, 8.2, 1.6)], seed + 21, 1.8)
    ops += tentacle_ops(L, 208, [(2.2, 1.0, 0), (6.6, 1.0, 0.4), (11.4, 2.2, 1.4), (14.4, 5.8, 1.8), (13.2, 9.6, 0.4), (10.0, 10.2, -0.8), (8.4, 8.0, -0.8)], seed + 22)
    # the fourth winds round a torn-away spear
    a4 = 322
    sp0, sp1 = V(-13.6, -11.0, 17.5), V(-15.4, -14.2, 37.0)
    sd = _n(sp1 - sp0)
    u, v, _ = frame(sd)
    coil = []
    for k in range(11):
        t = k / 10
        b = 0.6 + 2 * math.pi * 1.55 * t
        coil.append(sp0 + sd * (10.5 - 6.2 * t) + (u * math.cos(b) + v * math.sin(b)) * (1.5 - 0.35 * t))
    ops += tentacle_ops(L, a4, [(2.2, 1.0, 0), (5.6, 1.0, 0.2), (8.6, 2.6, 0.6)], seed + 23, 1.75, grip=coil)
    ops += spear_ops(sp0, sp1)
    f.apply_ops(ops + mouth_ops(L, seed + 11))
    HEAD_TOP = float(L.p((0, 0, 4.6))[2] - H)
    if config.FDM:
        f.d -= 0.1
    # ---- trim to the base
    X, Y, Zg = f.grid()
    rad = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, (H - 0.6) - Zg).astype(np.float32)
    k = int(np.ceil((H + 3.0 - f.lo[2]) / f.h))
    f.d[:, :, :k] = np.maximum(f.d[:, :, :k], rad - (R_top - 0.15))
    f.d = np.maximum(f.d, rad - (R - 0.05)).astype(np.float32)
    f.fill_voids()
    base, _ = textured_base(D, "flagstone", seed=seed)
    parts = (base + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return fill_voids(max(parts, key=lambda q: q.volume()))


def measure_height(m):
    """Top of the crown plates above the base top (horns and tentacles excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/grick_ancient.py",
#  "items": [
#   {"id": "detail:grick_ancient", "name": "Grick Ancient", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 43.3, "preview": "dnd-minis/previews/detail/grick_ancient.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["caves", "forest", "ruins", "underdark"],
#     "features": ["beak", "broken pillar", "embedded weapons", "horn crest", "skeleton", "stony crags", "tentacles", "worm body"],
#     "gear": ["helm", "spear", "sword"],
#     "pose": ["wound round a broken pillar, rearing over its top with tentacles spread"],
#     "race": ["grick"],
#     "role": ["hunter"],
#     "weapons": ["beak", "tentacles"]}}
#  ]}
# ///

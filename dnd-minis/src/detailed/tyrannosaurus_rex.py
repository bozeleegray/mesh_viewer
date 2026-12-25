"""Tyrannosaurus Rex (#1091), Huge in the SRD, on the 50 mm Large base like the other Huge figures: an old hunter
striding over the bones of an earlier meal, one foot coming down on the frill of a horned skull, head swung to its left
with the jaws open.

- Body: deep, narrow chest and heavy hips balanced over two long, muscled legs; the tail sweeps round to its left and
  stays inside the base. Short arms with two claws each.
- Head: broad behind and narrow in front, so that both eyes look forward under horned brows; a rough ridge along the
  snout, nostrils, uneven teeth in both jaws, a tongue, and skin stretched across the corners of the mouth. Three old
  scars cross the left side of the snout.
- Skin: a mosaic of small scales with scattered larger ones, folds at the neck and hips, cross bands on the belly, and
  a mane of coarse bristles from the nape to the root of the tail.
- Ground: the horned skull (one horn snapped, holes through the frill), ribs standing out of the earth, ferns, stones.

Statistics: name, size and hit points (HP 136) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork, film or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Local, Noise3, Sphere, frame, rot_matrix
from detailed.canine import _n
from detailed.purple_worm import Sweep
from detailed.triceratops import fern
from detailed.undead import Tube, spline, tube_chunks

META = {"name": "Tyrannosaurus Rex", "diam": 50.0, "size": "L", "height": 30.0, "color": (142, 112, 84)}
TAGS = {"category": "monster", "race": "tyrannosaurus rex", "creature_type": "beast", "role": "apex predator",
        "weapons": ["bite", "tail"], "gear": [], "armor": "none",
        "features": ["huge jaws", "tiny two-clawed arms", "horned brows", "scarred snout", "bristle mane", "scaly hide",
                     "tail", "horned skull", "rib bones", "ferns"],
        "pose": "striding, one foot on a horned skull, head turned to its left with open jaws"}
TOP = None
GAPE = 31.0  # degrees


def head(L):
    """Returns (skin parts, hard parts added after the skin texture). L: x side, y up, z forward."""
    M, H = [], []
    m = lambda p, k: M.append(("add", p, k))  # noqa: E731
    a = lambda p, k: H.append(("add", p, k))  # noqa: E731
    cut = lambda p, k: H.append(("sub", p, k))  # noqa: E731
    pick = config.fdm_pick
    lo = pick(0.25, 0.5)
    # ---- upper skull; the palate is cut flat before the lower jaw goes on
    m(L.ell((0, 0.9, 0.2), (3.35, 2.9, 3.0)), 1.2)
    m(L.ell((0, 1.2, 4.2), (2.45, 2.6, 4.6)), 0.9)
    m(L.ell((0, 0.95, 8.4), (2.05, 2.35, 3.8)), 0.9)
    m(L.ell((0, 0.8, 10.3), (1.85, 2.05, 2.0)), 0.6)
    for sg in (-1, 1):
        m(L.ell((sg * 2.1, 0.3, 1.8), (1.35, 1.7, 2.3)), 0.7)  # jaw muscle and cheekbone
        m(L.cone((sg * 1.55, 0.1, 3.4), (sg * 1.25, 0.0, 10.6), 0.75, 0.7), 0.5)  # lip
    M.append(("sub", L.box((0, -3.55, 8.3), (5.0, 3.0, 6.0), 0.3), 0.3))
    M.append(("sub", L.ell((0, -0.5, 6.6), (1.0, 0.8, 4.6)), 0.3))  # vault of the palate
    # ---- lower jaw, swung down about the hinge
    J = Local(L.p((0, -1.0, 0.4)), L.R @ rot_matrix(GAPE, 0, 0), L.s)
    for sg in (-1, 1):
        q = [J.p(p) for p in spline([(sg * 2.35, 0.0, -0.4), (sg * 2.1, -0.45, 3.0), (sg * 1.6, -0.5, 6.4), (sg * 0.75, -0.3, 9.3)], 5)]
        M.append(("add", Tube(q, list(np.linspace(1.3, 0.85, len(q)) * L.s), True), 0.5))
    m(J.ell((0, -1.05, 4.4), (1.85, 1.15, 5.0)), 0.6)
    m(J.ell((0, -0.7, 8.9), (1.4, 1.25, 1.35)), 0.5)
    m(L.ell((0, -1.7, -0.6), (2.5, 2.2, 1.9)), 0.9)  # throat
    for sg in (-1, 1):  # skin across the corner of the mouth
        m(L.ell((sg * 1.95, -1.15, 1.9), (0.62, 1.35, 1.5), rot_matrix(GAPE / 2, 0, 0)), 0.5)
    q = [J.p(p) for p in spline([(0, 0.0, 1.0), (0, 0.25, 3.6), (0, 0.35, 6.0), (0, 0.75, 7.6)], 5)]
    a(Tube(q, list(np.linspace(1.0, 0.62, len(q)) * L.s), True), 0.2)  # tongue
    # ---- teeth: uneven, raked back
    rng = np.random.default_rng(5)
    n = pick(9, 6)
    for sg in (-1, 1):
        for i, t in enumerate(np.linspace(0, 1, n)):
            z = 3.1 + 8.2 * t
            x = np.interp(z, (3.0, 9.5, 11.3), (1.75, 1.42, 0.72))
            ln = (1.0 + 0.95 * math.sin(math.pi * min(1, 0.25 + 0.8 * t))) * rng.uniform(0.78, 1.12)
            b = np.array([sg * x, -0.35, z])
            a(L.cone(b, b + (sg * 0.05, -ln, -0.25), pick(0.54, 0.62), lo), 0.06)
        for t in np.linspace(0, 1, n - 1):
            z = 3.0 + 6.0 * t
            x = np.interp(z, (3.0, 6.4, 9.0), (1.95, 1.5, 0.75))
            ln = (0.85 + 0.45 * t) * rng.uniform(0.8, 1.15)
            b = np.array([sg * x, 0.2, z])
            a(J.cone(b, b + (0, ln, -0.15), pick(0.52, 0.6), lo), 0.06)
    # ---- eyes, brows, nostrils, snout ridge
    for sg in (-1, 1):
        e = np.array([sg * 2.3, 1.85, 3.5])
        cut(L.ell(e + (sg * 0.45, 0.0, 0.45), (0.95, 0.72, 1.15), rot_matrix(0, sg * -30, 0)), 0.15)
        a(L.sphere(e + (-sg * 0.05, 0, 0.15), 0.9), 0.03)
        cut(L.sphere(e + (sg * 0.6, 0.0, 0.8), 0.26), 0.04)
        q = [L.p(p) for p in spline([e + (-sg * 0.45, 0.85, 1.7), e + (sg * 0.15, 1.12, 0.4), e + (sg * 0.2, 1.2, -0.7), e + (sg * 0.05, 1.35, -1.7)], 5)]
        a(Tube(q, list(np.linspace(0.55, 0.6, len(q)) * L.s + 0.22 * np.sin(np.linspace(0, math.pi, len(q)))), True), 0.25)
        a(L.cone(e + (sg * 0.2, 1.0, -0.5), e + (sg * 0.55, 1.9, -1.0), 0.75, pick(0.34, 0.52)), 0.35)  # blunt brow horn
        a(L.ell(e + (sg * 0.1, -0.78, 0.0), (0.5, 0.26, 1.1)), 0.18)
        cut(L.ell((sg * 1.5, 1.35, 11.2), (0.55, 0.45, 0.65), rot_matrix(-25, 0, 0)), 0.12)
        cut(L.ell((sg * 2.35, 1.0, 6.1), (0.6, 0.62, 1.2)), 0.5)  # hollow in front of the eye
    for z in np.linspace(4.9, 10.6, 7):
        y = np.interp(z, (4.9, 7.5, 10.6), (3.5, 3.15, 2.65))
        for sg in (-1, 1):
            a(L.ell((sg * 0.5 + rng.uniform(-0.12, 0.12), y, z), (0.55, 0.42, 0.52)), 0.2)
    for k in range(3):  # scars
        z = 7.0 + 0.95 * k
        cut(L.cone((1.5, 2.6, z - 0.5), (2.2, 0.6, z + 0.35), 0.2, 0.24), 0.08)
    return M, H


def leg(hip, knee, ankle, ball, yaw, drop):
    """Hind leg and three-toed foot. drop: how far the toe tips lie below the ball of the foot."""
    M, H = [], []
    m = lambda p, k: M.append(("add", p, k))  # noqa: E731
    hip, knee, ankle, ball = (np.asarray(p, float) for p in (hip, knee, ankle, ball))
    u, v, w = frame(knee - hip)
    R = np.column_stack([np.array([1.0, 0, 0]), np.cross(w, (1.0, 0, 0)), w])
    R = np.linalg.qr(R)[0]
    m(Ellipsoid(hip + (knee - hip) * 0.36, (3.0, 4.9, 6.4), R), 0.7)
    m(Cone(hip + (knee - hip) * 0.5, knee, 3.2, 2.15), 0.8)
    m(Sphere(knee + _n(knee - ankle) * 0.1, 1.95), 0.5)
    d = ankle - knee
    m(Cone(knee, ankle, 1.9, 1.15), 0.7)
    back = _n(np.array([0, 1.0, 0.25]))
    ca, cb, cw = frame(d)
    m(Ellipsoid(knee + d * 0.34 + back * 0.95, (1.95, 2.25, 3.3), np.column_stack([ca, cb, cw])), 0.8)  # calf
    m(Sphere(ankle, 1.3), 0.4)
    m(Cone(ankle, ball, 1.15, 1.25), 0.5)
    m(Cone(ankle + back * 0.5, knee + d * 0.5 + back * 1.4, 0.5, 0.7), 0.5)  # tendon
    tip = config.fdm_pick(0.3, 0.5)
    for ang, ln in ((-33, 3.5), (0, 4.4), (33, 3.5)):
        t = math.radians(ang + yaw)
        o = np.array([math.sin(t), -math.cos(t), 0])
        P = [ball + o * ln * s - (0, 0, drop * s * s + 0.15) + (0, 0, 0.35 * math.sin(math.pi * s)) for s in (0, 0.4, 0.72, 1.0)]
        for i, r in enumerate((1.05, 0.98, 0.88)):
            m(Cone(P[i], P[i + 1], r, r * 0.9), 0.3)
            m(Sphere(P[i + 1] - (0, 0, 0.12), r * 1.02), 0.2)
        q = spline([P[3] + (0, 0, 0.25), P[3] + o * 1.1 + (0, 0, 0.3), P[3] + o * 2.1 - (0, 0, 0.5)], 5)
        H.append(("add", Tube(q, list(np.linspace(0.72, tip, len(q))), True), 0.08))
    t = math.radians(yaw)
    o = np.array([math.sin(t), -math.cos(t), 0])
    s = np.array([-o[1], o[0], 0]) * (-1 if hip[0] > 0 else 1)
    b = ball - o * 0.7 + (0, 0, 0.7)
    q = spline([b, b - o * 0.9 + s * 0.9 - (0, 0, 0.2), b - o * 1.5 + s * 1.5 - (0, 0, 1.0)], 4)
    H.append(("add", Tube(q, list(np.linspace(0.75, max(tip, 0.25), len(q))), True), 0.2))
    return M, H


def arm(sh, sg):
    """Short arm, folded, with two hooked claws."""
    M, H = [], []
    sh = np.asarray(sh, float)
    el = sh + (sg * 0.9, 1.0, -2.6)
    wr = el + (sg * 0.1, -2.6, -0.3)
    M += [("add", Ellipsoid(sh + (0, 0.1, -0.4), (1.3, 1.7, 1.9)), 0.8), ("add", Cone(sh, el, 1.15, 0.85), 0.5),
          ("add", Cone(el, wr, 0.88, 0.66), 0.35), ("add", Sphere(wr, 0.8), 0.3)]
    tip = config.fdm_pick(0.28, 0.5)
    for k in (-1, 1):
        f = wr + (k * 0.62, -1.15, -0.25)
        M.append(("add", Cone(wr + (k * 0.25, -0.2, 0), f, 0.55, 0.5), 0.15))
        q = spline([f, f + (k * 0.1, -0.75, -0.35), f + (k * 0.1, -0.85, -1.35)], 5)
        H.append(("add", Tube(q, list(np.linspace(0.5, tip, len(q))), True), 0.06))
    return M, H


def relic(L):
    """Weathered skull of a horned grazer. L: x side, y up, z toward its beak; the frill lies behind it."""
    pick = config.fdm_pick
    ops = []
    a = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    cut = lambda p, k: ops.append(("sub", p, k))  # noqa: E731
    F = rot_matrix(66, 0, 0)  # frill leans back on the ground
    c = np.array([0, 1.6, -4.0])
    a(L.ell(c, (5.6, 4.9, 0.95), F), 0.0)
    for sg in (-1, 1):
        cut(L.ell(c + F @ np.array([sg * 2.75, 0.7, 0]), (1.25, 1.6, 2.2), F), 0.25)
    for t in np.radians(np.linspace(-8, 188, 11)):
        p = c + F @ np.array([5.2 * math.cos(t), 4.55 * math.sin(t), 0])
        q = c + F @ np.array([6.3 * math.cos(t), 5.5 * math.sin(t), 0])
        a(L.cone(p, q, 0.85, pick(0.42, 0.55)), 0.25)
    a(L.ell((0, 0.9, 0), (2.3, 2.1, 3.0)), 0.7)
    a(L.ell((0, 0.2, 3.4), (1.45, 1.6, 2.7)), 0.6)
    q = [L.p(p) for p in spline([(0, 0.9, 4.4), (0, 0.6, 5.9), (0, -0.7, 6.7)], 5)]
    a(Tube(q, list(np.linspace(1.15, pick(0.35, 0.55), len(q))), True), 0.35)
    a(L.cone((0, 1.4, 4.0), (0, 2.9, 4.6), 0.85, pick(0.35, 0.55)), 0.3)
    for sg in (-1, 1):
        a(L.cone((sg * 1.9, -0.4, 0.3), (sg * 3.1, -1.1, -0.6), 0.9, 0.5), 0.4)
        cut(L.sphere((sg * 2.15, 0.9, 1.0), 0.95), 0.12)  # orbit
        cut(L.ell((sg * 1.35, 0.4, 3.9), (0.6, 0.6, 1.0)), 0.12)
        W = spline([(sg * 1.3, 2.1, 0.2), (sg * 1.8, 3.8, 0.9), (sg * 2.2, 5.0, 2.4), (sg * 2.1, 5.8, 4.2)], 6)
        r = np.linspace(1.05, pick(0.3, 0.52), len(W))
        if sg > 0:  # snapped horn
            W, r = W[:8], r[:8]
        a(Tube([L.p(p) for p in W], list(r), True), 0.25)
        if sg > 0:
            e, d = L.p(W[-1]), _n(L.R @ (W[-1] - W[-2]))
            cut(Box(e + d * 1.0, (1.6, 1.6, 0.95), 0.05, np.column_stack(frame(d + (0.25, 0.1, 0.0)))), 0.05)
    for p, q in (((0.4, 2.9, -0.5), (-0.7, 2.5, -2.2)), ((-0.7, 2.5, -2.2), (0.3, 3.0, -3.6)), ((0.2, 1.8, 2.0), (0.9, 1.6, 3.4))):
        cut(L.cone(p, q, pick(0.2, 0.26)), 0.05)  # cracks
    return ops


def skin(f, seed, H, L):
    """Scale mosaic, feature scales, folds and belly bands, set into the field near its surface."""
    near = np.nonzero(np.abs(f.d) < 0.9)
    ax = f.axes()
    P = np.stack([ax[k][near[k]] for k in range(3)], 1)
    rng = np.random.default_rng(seed)

    def lattice(a, jit=0.38):
        g = [np.arange(f.lo[k] - a, f.lo[k] + f.h * f.n[k] + a, a) for k in range(3)]
        q = np.stack(np.meshgrid(*g, indexing="ij"), -1).reshape(-1, 3)
        return q + rng.uniform(-jit, jit, q.shape) * a

    a = config.fdm_pick(0.82, 1.35)
    d, _ = cKDTree(lattice(a)).query(P, k=2, workers=-1)
    gap = np.clip((d[:, 1] - d[:, 0]) / (0.36 * a), 0, 1)
    mosaic = 0.15 * gap * (2 - gap) - 0.08
    b = cKDTree(lattice(4.0, 0.45)).query(P, workers=-1)[0]
    big = 0.24 * np.clip(1 - (b / 1.0) ** 2, 0, 1) ** 0.7
    n = Noise3(3.0, seed + 3)(*P.T)
    x, y, z = P[:, 0], P[:, 1], P[:, 2] - H
    G = np.stack(np.gradient(f.d), -1)[near]
    nz = G[:, 2] / (np.linalg.norm(G, axis=1) + 1e-9)
    belly = np.clip((-nz - 0.55) / 0.25, 0, 1) * (np.abs(x) < 4.5) * (z > 10) * (y > -7) * (y < 14)
    band = 0.24 * (np.abs(np.sin(y * 2.6 + 0.3 * n)) ** 0.5 - 0.7)
    disp = (mosaic + big) * (1 - belly) + band * belly
    fold = np.zeros(len(P))
    for y0, lean, dep in ((-5.6, 0.75, 0.26), (-3.9, 0.7, 0.24), (-2.2, 0.6, 0.18)):
        u = y - (y0 - lean * (z - 20) + 0.7 * n)
        fold += dep * (0.6 * np.exp(-((u + 0.75) / 0.5) ** 2) - np.exp(-(u / 0.28) ** 2))
    q = (P - L.c) @ L.R / L.s
    face = np.clip((q[:, 2] + 0.6) / 1.6, 0, 1) * (np.linalg.norm(q - (0, 0, 5), axis=1) < 9)
    disp += fold * np.clip((z - 18.5) / 3.0, 0, 1) * (1 - face)
    ring = np.clip(np.sin(z * 4.4 + 2.0 * n), 0, 1) ** 3  # scutes and creases on the shins
    disp -= 0.13 * ring * np.clip((8.5 - z) / 1.5, 0, 1)
    disp *= 1 - 0.4 * face
    f.d[near] -= disp.astype(np.float32)


def bristles(f, spine, rng):
    """Mane of coarse tapering bristles down the nape and back, lying toward the tail."""
    ops = []
    tip = config.fdm_pick(0.29, 0.5)
    step = config.fdm_pick(1.0, 1.5)
    end = spine.L * 0.62
    s, row = 0.8, 0
    while s < end:
        p, t, d, sd, r = spine.at(s)
        k = 1 - 0.65 * s / end
        for j in ((-34, -11, 11, 34) if row % 2 else (-46, -23, 0, 23, 46)):
            j = math.radians(j * (0.55 + 0.45 * k) + rng.uniform(-4, 4))
            o = _n(d * math.cos(j) + sd * math.sin(j))
            q = f.surface_point(p, o, t_max=9.0)
            if q is None:
                continue
            ln = (1.5 + 1.5 * k) * rng.uniform(0.8, 1.15) * (1 - 0.25 * abs(j))
            v = _n(t + o * rng.uniform(0.42, 0.62) + sd * rng.uniform(-0.12, 0.12))
            W = spline([q - o * 0.35, q + v * ln * 0.5 + o * 0.12, q + v * ln - o * 0.12 * ln], 4)
            ops.append(("add", Tube(W, list(np.linspace(config.fdm_pick(0.54, 0.62), tip, len(W))), True), 0.08))
        s += step
        row += 1
    return ops


def build(seed=1093):
    global TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    pick = config.fdm_pick
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 35.0), config.vox(pick(0.15, 0.16)))
    ops, hard = [], []
    m = lambda p, k: ops.append(("add", p, k))  # noqa: E731

    U = lambda x, y, z: V(x, y, z + 1.6)  # noqa: E731  body, lifted
    # ---- trunk, neck and tail
    m(Ellipsoid(U(0, 6.5, 16.6), (3.7, 6.2, 4.7), rot_matrix(4, 0, 0)), 0)
    m(Ellipsoid(U(0, 0.2, 16.6), (4.2, 6.0, 5.1), rot_matrix(-14, 0, 0)), 1.8)
    m(Ellipsoid(U(0, -3.2, 17.6), (4.0, 4.0, 4.7), rot_matrix(-25, 0, 0)), 1.5)
    neck = Sweep([U(0, -1.5, 19.0), U(0, -5.2, 21.0), U(0.3, -7.6, 23.8), U(0.8, -8.4, 26.4)], [4.2, 3.7, 3.1, 2.8], [(0, 0.5, 1)] * 4)
    for q in tube_chunks(neck.P, list(neck.r), 12, exact=True):
        m(q, 1.0)
    for sg in (-1, 1):  # neck muscles
        m(Cone(U(sg * 2.2 + 0.4, -7.2, 25.8), U(sg * 2.6, -1.8, 19.4), 1.2, 1.7), 0.7)
    tail = Sweep([U(0, 8.0, 17.0), U(0.6, 13.0, 16.8), U(4.4, 17.6, 16.0), U(10.4, 18.6, 15.2), U(15.8, 14.8, 15.4), U(18.8, 9.0, 16.8),
                  U(18.6, 3.6, 18.6)], [4.3, 3.5, 2.7, 2.05, 1.5, 1.05, pick(0.45, 0.6)], [(0, 0, 1)] * 7)
    for q in tube_chunks(tail.P, list(tail.r), 12, exact=True):
        m(q, 0.8)
    # ---- limbs
    for M_, H_ in (leg(U(3.7, 6.6, 16.0), V(6.6, 0.6, 11.8), V(6.8, 8.0, 6.4), V(7.2, 5.0, 1.35), 14, 0.35),
                   leg(U(-3.7, 5.2, 16.0), V(-6.8, -3.4, 14.0), V(-7.0, 0.4, 9.0), V(-7.2, -5.6, 6.0), -8, 0.5),
                   arm(U(3.2, -5.0, 15.6), 1), arm(U(-3.2, -5.0, 15.6), -1)):
        ops += M_
        hard += H_
    u, v, w = frame(_n((0.62, -1.0, -0.2)))
    R = np.column_stack([u, v, w]) @ rot_matrix(0, 0, -7)
    L = Local(U(1.0, -8.6, 26.6), R, 0.98)
    M_, H_ = head(L)
    ops += M_
    f.apply_ops(ops)
    skin(f, seed, H, L)
    spine = Sweep([L.p((0, 0.6, -0.8)), U(0.3, -5.6, 22.6), U(0, -1.0, 18.6), U(0, 6.5, 16.8), U(0.6, 13.0, 16.8), U(4.4, 17.6, 16.0),
                   U(10.4, 18.6, 15.2)], [3] * 7, [(0, 0.8, 1), (0, 0.6, 1)] + [(0, 0, 1)] * 5)
    hard += bristles(f, spine, rng)
    hard += H_

    # ---- horned skull under the raised foot
    u, v, w = frame(_n((-0.42, -1.0, -0.1)))
    bones = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 35.0), f.h)  # its own field: the cuts must not reach the foot
    bones.apply_ops(relic(Local(V(-9.2, -11.6, 1.5), np.column_stack([u, v, w]))))
    # ---- ribs of the same carcass
    for i in range(5):
        c = np.array([5.0 + 2.9 * i, -14.6 + 1.5 * i + 0.12 * i * i])
        k = (0.8, 1.0, 1.05, 0.9, 0.62)[i]
        o = _n((0.42, -0.9, 0))
        q = spline([V(*c, -0.4), V(*c, 2.2 * k) + o * 1.1 * k, V(*c, 4.6 * k) + o * 0.5 * k, V(*c, 5.9 * k) - o * 1.5 * k], 6)
        if i == 3:
            q = q[:10]  # bitten off
        hard.append(("add", Tube(q, list(np.linspace(pick(0.68, 0.8), pick(0.42, 0.56), len(q))), True), 0.15))
        hard.append(("add", Ellipsoid(V(*c, 0.2), (1.1, 1.0, 0.6)), 0.4))
    # ---- ground
    for c_, n, ln in (((-15.6, 5.0), 7, 4.4), ((-10.8, 15.0), 7, 4.0), ((16.6, 1.6), 6, 3.6)):
        hard += fern(c_, H, n, ln, rng.uniform(0, 1), rng)
    for x, y, g in ((-1.4, 17.6, 2.1), (1.4, 19.2, 1.3), (13.6, 11.4, 1.7), (-19.4, -3.2, 1.5)):
        hard.append(("add", Box(V(x, y, 0.3), (g, 0.8 * g, 0.65 * g), 0.3, rot_matrix(rng.uniform(-18, 18), rng.uniform(-18, 18), rng.uniform(0, 180))), 0.15))
    for _ in range(30):
        t, q = rng.uniform(0, 2 * math.pi), rng.uniform(6, 21.5)
        g = rng.uniform(0.45, 0.95)
        hard.append(("add", Ellipsoid(V(q * math.cos(t), q * math.sin(t), 0.25), (g, 0.8 * g, 0.7 * g), rot_matrix(0, 0, rng.uniform(0, 180))), 0.12))
    f.apply_ops(hard)
    f.d = np.minimum(f.d, bones.d)

    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2), f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    TOP = float(L.p((0, 3.8, 0.2))[2] - H)
    man = f.to_manifold()
    base, _ = textured_base(D, "earth", seed=seed)
    parts = sorted((base + man).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only sub-millimetre crumbs cut off by the rim may be dropped
        if q.volume() > 0.5:
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3 at {q.bounding_box()}")
    return parts[0]


def measure_height(m):
    """Top of the skull above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tyrannosaurus_rex.py",
#  "items": [
#   {"id": "detail:tyrannosaurus_rex", "name": "Tyrannosaurus Rex", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/tyrannosaurus_rex.jpg", "hp": 136, "armor_class": 13, "challenge": 8.0, "stat_block": "Tyrannosaurus Rex (SRD 5.1)", "engraved": "HP 136",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["grassland", "jungle"],
#     "features": ["bristle mane", "ferns", "horned brows", "horned skull", "huge jaws", "rib bones", "scaly hide", "scarred snout", "tail", "tiny two-clawed arms"],
#     "pose": ["striding, one foot on a horned skull, head turned to its left with open jaws"],
#     "race": ["tyrannosaurus rex"],
#     "role": ["apex predator"],
#     "weapons": ["bite", "tail"]}}
#  ]}
# ///

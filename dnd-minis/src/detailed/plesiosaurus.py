"""Plesiosaurus (#1091), Large, 50 mm base: a long-necked sea reptile surfacing in a swell with a fish across its jaws.

- Body: a broad, flattened barrel half out of the water, on four long wing-like flippers; the left fore flipper is
  lifted clear at the top of its stroke. A short tail with a low fin trails in the wake.
- Neck and head: a thick-rooted neck rises in an S-curve and turns to its right; the small flat head has interlocking
  needle teeth that hold a struggling fish crosswise.
- Skin: smooth and finely pebbled, with creases round the neck, a pale-belly line of low folds, ribs showing faintly on
  the flanks and finger bones showing through the flippers.
- Base: a swell with ripples and a bow wave where the body breaks the surface, foam behind it, and a rock with a ribbed
  ammonite shell resting against it.

Statistics: name, size and hit points (HP 68) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.interpolate import RegularGridInterpolator
from scipy.ndimage import distance_transform_edt, gaussian_filter
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, frame, rot_matrix, smax
from detailed.canine import _n
from detailed.purple_worm import Sweep
from detailed.undead import tube_chunks
from detailed.young_dragon import catmull

META = {"name": "Plesiosaurus", "diam": 50.0, "size": "L", "height": 29.0, "color": (92, 122, 132)}
TAGS = {"category": "monster", "race": "plesiosaurus", "creature_type": "beast", "role": "sea hunter",
        "weapons": ["bite"], "gear": [], "armor": "none",
        "features": ["marine reptile", "long neck", "flippers", "needle teeth", "fish in jaws", "tail", "waves", "foam",
                     "rock", "ammonite shell"],
        "pose": "surfacing in a swell, neck arched high, a fish held across its jaws"}
HEAD_TOP = None
BODY = np.array([1.0, 5.6, 5.0])  # centre of the barrel above the base top


def water(f, H, R, seed):
    """Swell with ripples, a bow wave where the figure in field f breaks the surface, and foam in the wake."""
    ax = f.axes()
    ax = [np.ravel(a) for a in ax]
    k = int(np.argmin(np.abs(ax[2] - (H + 2.2))))
    far = gaussian_filter(distance_transform_edt(f.d[:, :, k] > 0) * f.h, 0.4 / f.h)
    hull = RegularGridInterpolator((ax[0], ax[1]), far, bounds_error=False, fill_value=20.0)
    n1, n2 = Noise2(5.0, seed), Noise2(1.3, seed + 1)

    def top(X, Y):
        z = 1.9 + 0.7 * np.sin(0.42 * Y + 0.16 * X + 1.3 * n1(X, Y)) + 0.16 * n2(X, Y)
        s = hull(np.stack(np.broadcast_arrays(X, Y), -1))  # distance from the figure at the waterline
        z = z + 1.0 * np.exp(-((s - 0.5) / 1.2) ** 2) + 0.3 * np.cos((s - 0.5) * 1.9) * np.exp(-s / 4.5)
        wake = np.exp(-((X - 1.5) / 6.0) ** 2) * np.clip((Y - 14.0) / 4.0, 0, 1)
        z += wake * 0.5 * np.abs(n2(1.4 * X, 1.4 * Y))
        return z * np.clip((R - np.hypot(X, Y)) / 1.6, 0.25, 1) ** 0.5

    def fn(X, Y, Z):
        return np.maximum((Z - H - top(X, Y)) * 0.72, np.hypot(X, Y) - R)

    return Func(fn, (-R, -R, H - 0.8), (R, R, H + 5.0)), top


def flipper(root, tip, chord, normal, bend, w):
    """Wing-shaped paddle from root to tip. chord: direction of the trailing edge, bend: droop of the tip, w: half width."""
    root, tip = np.asarray(root, float), np.asarray(tip, float)
    ln = float(np.linalg.norm(tip - root))
    e = (tip - root) / ln
    n = np.asarray(normal, float)
    n = _n(n - e * (n @ e))
    c = np.cross(n, e)
    if c @ np.asarray(chord, float) < 0:
        c = -c
    th = config.fdm_pick(0.55, 0.66)

    def fn(X, Y, Z):
        d = (X - root[0], Y - root[1], Z - root[2])
        x, y, z = (d[0] * k[0] + d[1] * k[1] + d[2] * k[2] for k in (e, c, n))
        t = np.clip(x / ln, 0, 1)
        half = w * (0.62 + 1.25 * t * (1 - t) * 1.6) * np.sqrt(np.clip(1 - t ** 5, 0.02, 1))
        y = y - 1.9 * t ** 2 * w / 2.6  # swept back
        z = z - bend * t ** 2
        u = np.clip(np.abs(y) / half, 0, 1.3)
        bones = 0.15 * np.clip(np.cos(y / half * 3.2 * math.pi), 0, 1) ** 2 * np.clip((t - 0.22) / 0.15, 0, 1) * np.clip((0.93 - t) / 0.1, 0, 1) \
            * (0.6 + 0.4 * np.cos(x * 4.2))
        thick = th + (1.25 - th) * (1 - t) ** 1.5 * np.clip(1 - u ** 2, 0, 1) + 0.22 * np.clip(1 - u ** 2, 0, 1) + bones * (u < 1)
        plan = np.maximum(np.abs(y) - half, np.maximum(x - ln, -x - 1.0))
        return smax(np.abs(z) - thick, plan, 0.45) * 0.7

    r = w * 1.6 + abs(bend) + 1.5
    return Func(fn, np.minimum(root, tip) - r, np.maximum(root, tip) + r)


def head(L):
    """Small flat skull in frame L (x side, y up, z forward), jaws closed on a fish."""
    M, H = [], []
    m = lambda p, k: M.append(("add", p, k))  # noqa: E731
    a = lambda p, k: H.append(("add", p, k))  # noqa: E731
    cut = lambda p, k: H.append(("sub", p, k))  # noqa: E731
    m(L.ell((0, 0.25, 0.4), (2.0, 1.6, 2.3)), 0.8)
    m(L.ell((0, 0.35, 3.0), (1.55, 1.05, 2.9)), 0.6)
    m(L.ell((0, 0.25, 5.3), (1.05, 0.8, 1.35)), 0.5)
    J = Local(L.p((0, -0.65, 0.6)), L.R @ rot_matrix(21, 0, 0), L.s)
    M.append(("sub", L.cone((0, -0.75, 2.2), (0, -1.6, 8.0), 0.25, 1.1), 0.15))
    m(J.ell((0, -0.55, 2.6), (1.4, 0.72, 3.0)), 0.4)
    m(J.ell((0, -0.5, 4.9), (0.95, 0.65, 1.25)), 0.4)
    for sg in (-1, 1):
        a(L.cone((sg * 1.1, 1.25, 1.0), (sg * 0.95, 1.05, 2.9), 0.5, 0.38), 0.3)  # brow
        e = np.array([sg * 1.45, 0.62, 2.0])
        cut(L.ell(e + (sg * 0.3, 0.05, 0.05), (0.6, 0.62, 0.75)), 0.12)
        a(L.sphere(e, 0.62), 0.0)
        cut(L.sphere(e + (sg * 0.62, 0.02, 0.08), 0.22), 0.04)
        cut(L.ell((sg * 0.72, 0.95, 4.6), (0.26, 0.28, 0.5)), 0.08)  # nostril
        r0, r1 = config.fdm_pick(0.34, 0.5), config.fdm_pick(0.17, 0.34)
        for i in range(config.fdm_pick(6, 4)):  # splayed needle teeth, upper and lower alternating
            z = 2.7 + config.fdm_pick(0.62, 0.95) * i
            x = sg * (1.28 - 0.045 * (z - 2.4) ** 2)
            a(L.cone((x, -0.35, z), (x * 1.18, -1.5, z + 0.15), r0, r1), 0.08)
            a(J.cone((x * 0.9, -0.25, z), (x * 1.1, 0.85, z + 0.2), r0, r1), 0.08)
    # fish across the mouth, tail thrown up
    F = [L.p(p) for p in ((-4.4, -0.9, 4.3), (-2.4, -1.4, 4.4), (0, -1.45, 4.4), (2.4, -1.2, 4.4), (4.0, -0.2, 4.5), (4.8, 0.7, 4.6))]
    F = catmull(F, 5)
    t = np.linspace(0, 1, len(F))
    r = np.interp(t, [0, 0.12, 0.35, 0.6, 0.85, 1], [0.5, 0.92, 1.18, 0.98, 0.55, 0.45])
    for q in tube_chunks(F, list(r * L.s), 12, exact=True):
        a(q, 0.1)
    e, lo = F[-1], config.fdm_pick(0.34, 0.5)
    for tl, k in ((62, 1.75), (8, 1.55)):  # two broad lobes of the tail fin
        d = np.array([math.cos(math.radians(tl)), math.sin(math.radians(tl)), 0.05])
        c = np.array([4.8, 0.7, 4.6]) + d * k * 0.75
        a(L.ell(c, (k, 0.72, lo), rot_matrix(0, 0, tl)), 0.3)
    a(L.cone((-1.9, -0.5, 4.4), (-1.0, 0.2, 4.5), 0.5, lo), 0.2)
    a(L.cone((-2.2, -2.3, 4.6), (-1.5, -3.1, 4.8), 0.45, lo), 0.2)
    for o in (-1, 1):
        cut(L.sphere((-3.7, -0.75, 4.35 + o * 0.85), 0.25), 0.03)  # eye
    cut(L.cone((-4.9, -1.15, 4.3), (-4.2, -1.1, 4.3), 0.2), 0.05)  # mouth
    return M, H


def skin(f, seed, H, sw, L):
    """Fine pebbling, neck creases, faint ribs and throat folds."""
    near = np.nonzero(np.abs(f.d) < 0.7)
    ax = f.axes()
    P = np.stack([ax[k][near[k]] for k in range(3)], 1)
    rng = np.random.default_rng(seed)
    a = config.fdm_pick(0.72, 1.2)
    g = [np.arange(f.lo[k] - a, f.lo[k] + f.h * f.n[k] + a, a) for k in range(3)]
    q = np.stack(np.meshgrid(*g, indexing="ij"), -1).reshape(-1, 3)
    d = cKDTree(q + rng.uniform(-0.38, 0.38, q.shape) * a).query(P, k=2, workers=-1)[0]
    gap = np.clip((d[:, 1] - d[:, 0]) / (0.4 * a), 0, 1)
    disp = 0.10 * gap * (2 - gap) - 0.05
    n = Noise3(3.0, seed + 3)(*P.T)
    fine = np.linspace(0, sw.L, int(sw.L / 0.1) + 2)
    C, D = (np.stack([np.interp(fine, sw.s, A[:, k]) for k in range(3)], 1) for A in (sw.P, sw.D))
    dist, i = cKDTree(C).query(P, workers=-1)
    s = fine[i]
    neck = np.clip((np.interp(s, sw.s, sw.r) + 1.0 - dist) / 0.5, 0, 1) * (s > 1.5) * (s < 24)
    disp += neck * (0.13 * np.abs(np.sin(s * math.pi / 1.7 + 0.8 * n)) ** 0.5 - 0.09)  # rings of loose skin
    x, y, z = P[:, 0] - BODY[0], P[:, 1] - BODY[1], P[:, 2] - H
    flank = np.clip((np.abs(x) - 3.0) / 1.5, 0, 1) * np.clip((5.5 - np.abs(y)) / 1.5, 0, 1) * np.clip((9.0 - z) / 1.5, 0, 1) * (np.abs(x) < 7.4)
    disp += 0.17 * flank * (np.abs(np.sin((y - 0.35 * z + 0.4 * n) * math.pi / 1.9)) ** 0.7 - 0.5)  # ribs
    disp *= 1 - 0.75 * np.clip((np.abs(x) - 7.0) / 1.5, 0, 1) * (z < 14)  # smooth paddles
    k = (P - L.c) @ L.R / L.s
    disp *= 1 - 0.7 * np.clip((k[:, 2] - 0.5) / 1.5, 0, 1) * (np.linalg.norm(k, axis=1) < 9)
    f.d[near] -= disp.astype(np.float32)


def rock(c, H, seed):
    """Sea-worn rock breaking the surface, with a ribbed ammonite shell resting against it."""
    nz = Noise3(2.0, seed)
    c = np.array([c[0], c[1], H])
    rough = lambda X, Y, Z: 0.6 * nz(X, Y, Z) + 0.2 * np.abs(np.sin(2.2 * Z + 0.7 * X + 2.0 * nz(0.5 * X, 0.5 * Y, 0.5 * Z)))  # noqa: E731
    O = [("add", Displace(Ellipsoid(c + (-0.9, 1.3, 2.2), (3.9, 3.0, 4.3), rot_matrix(-14, 10, 30)), rough, 0.9), 0.3),
         ("add", Displace(Ellipsoid(c + (2.6, 1.6, 1.4), (2.6, 2.3, 3.0), rot_matrix(0, -12, 0)), rough, 0.9), 0.3)]
    # ammonite: a flat coil seen face on, leaning back on the rock
    u, v, w = frame(_n((0.12, -1.0, 0.62)))
    o = c + (0.6, -2.1, 4.1)
    N = 150
    t = np.linspace(0, 1, N)
    g = t * 2 * math.pi * 2.6 + 0.6
    q = 0.25 * np.exp(math.log(2.75 / 0.25) * t)
    W = np.array([o + u * q[i] * math.cos(g[i]) + v * q[i] * math.sin(g[i]) for i in range(N)])
    r = 0.30 + 0.36 * q + 0.11 * np.sin(g * 11) * np.clip((q - 0.7) / 0.5, 0, 1)
    O.append(("add", Ellipsoid(o - w * 0.7, (2.9, 2.9, 1.0), np.column_stack([u, v, w])), 0.2))
    O += [("add", p, 0.03) for p in tube_chunks(W, list(r), 10, exact=True)]
    e = _n(W[-1] - W[-3])
    O.append(("sub", Sphere(W[-1] + e * 1.15, 0.95), 0.06))  # mouth of the shell
    return O


def build(seed=2091):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    h = config.vox(config.fdm_pick(0.145, 0.155))
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 33.0), h)
    ops, hard = [], []
    m = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    B = V(*BODY)
    m(Ellipsoid(B, (7.2, 10.4, 5.0), rot_matrix(-9, 0, 0)), 0)
    m(Ellipsoid(B + (0, -5.0, 0.9), (5.8, 5.4, 4.5), rot_matrix(-20, 0, 0)), 2.0)  # shoulders
    m(Ellipsoid(B + (0, 6.0, -0.6), (5.0, 5.0, 3.6)), 2.0)  # hips
    neck = Sweep([V(1.0, 0.5, 7.2), V(0.8, -5.0, 9.2), V(0.4, -9.4, 12.6), V(0.9, -10.6, 17.0), V(1.4, -8.6, 21.4), V(0.6, -8.6, 25.4),
                  V(-1.9, -10.8, 27.0)], [4.7, 4.0, 3.0, 2.45, 2.15, 1.95, 1.8], [(1, 0, 0)] * 7)
    for q in tube_chunks(neck.P, list(neck.r), 12, exact=True):
        m(q, 1.0)
    tail = catmull([V(1.0, 11.0, 5.0), V(0.4, 15.0, 4.6), V(-1.6, 18.2, 4.9), V(-5.0, 20.2, 6.2)], 8)
    for q in tube_chunks(tail, list(np.linspace(3.6, 0.8, len(tail))), 12, exact=True):
        m(q, 1.0)
    e = _n(tail[-1] - tail[-5])
    u, v, w = frame(e)
    m(Ellipsoid(tail[-1] - e * 1.4 + v * 0.5, (config.fdm_pick(0.6, 0.72), 1.75, 2.6), np.column_stack([u, v, w])), 0.5)  # tail fin
    for root, tip, chord, nrm, bend, w in (
        (V(6.0, -1.2, 5.6), V(18.6, -5.4, 11.4), (0.2, 1, 0), (-0.45, 0.25, 1), -1.8, 2.9),  # lifted
        (V(-4.0, -1.2, 5.2), V(-17.2, -4.6, 3.3), (-0.2, 1, 0), (0.05, 0.1, 1), -0.3, 2.9),
        (V(5.0, 11.0, 4.6), V(16.0, 14.8, 2.9), (0, 1, 0), (0.1, 0.1, 1), -0.2, 2.4),
        (V(-3.0, 11.0, 4.6), V(-15.0, 13.6, 3.2), (0, 1, 0), (-0.1, 0.1, 1), -0.2, 2.4)):
        m(flipper(root, tip, chord, nrm, bend, w), 1.0)
    u, v, w = frame(_n((-0.80, -0.58, -0.16)))
    L = Local(V(-2.6, -11.2, 27.0), np.column_stack([u, v, w]), 1.0)
    M_, H_ = head(L)
    ops += M_
    hard += H_
    f.apply_ops(ops)
    skin(f, seed, H, neck, L)
    sea, top = water(f, H, R_top - 0.2, seed)
    hard.append(("add", sea, 0.35))
    hard += rock((-13.2, -13.0), H, seed)
    for _ in range(70):  # foam: beads along the hull, in the wake and round the rock
        k = rng.integers(3)
        t = rng.uniform(0, 2 * math.pi)
        if k == 0:
            x, y = BODY[0] + 8.0 * math.cos(t), BODY[1] + 10.6 * math.sin(t)
        elif k == 1:
            x, y = rng.normal(1.5, 4.0), rng.uniform(17.5, 21.5)
        else:
            x, y = -13.0 + 5.0 * math.cos(t), -13.0 + 4.6 * math.sin(t)
        if math.hypot(x, y) > R_top - 1.6:
            continue
        x, y = x + rng.normal(0, 0.35), y + rng.normal(0, 0.35)
        r = rng.uniform(0.35, 0.7)
        hard.append(("add", Sphere((x, y, H + float(np.squeeze(top(np.array([x]), np.array([y])))) + 0.05), r), 0.12))
    f.apply_ops(hard)

    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2), f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    man = f.to_manifold()
    HEAD_TOP = float(man.bounding_box()[5] - H)
    base, _ = textured_base(D, "earth", seed=seed)
    parts = sorted((base + man).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only sub-millimetre crumbs may be dropped
        if q.volume() > 0.5:
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3 at {q.bounding_box()}")
    return parts[0]


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/plesiosaurus.py",
#  "items": [
#   {"id": "detail:plesiosaurus", "name": "Plesiosaurus", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 29.0, "preview": "dnd-minis/previews/detail/plesiosaurus.jpg", "hp": 68, "armor_class": 13, "challenge": 2.0, "stat_block": "Plesiosaurus (SRD 5.1)", "engraved": "HP 68",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["coast", "water"],
#     "features": ["ammonite shell", "fish in jaws", "flippers", "foam", "long neck", "marine reptile", "needle teeth", "rock", "tail", "waves"],
#     "pose": ["surfacing in a swell, neck arched high, a fish held across its jaws"],
#     "race": ["plesiosaurus"],
#     "role": ["sea hunter"],
#     "weapons": ["bite"]}}
#  ]}
# ///

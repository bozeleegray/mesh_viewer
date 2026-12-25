"""Ankylosaurus (#1091), Huge in the SRD, on the 50 mm Large base like the other Huge figures: a living fortress at the
end of its swing, the tail club buried in a dead tree that it has just snapped in two.

- Body: very broad and low, a flattened barrel on four short, bent, wide-set legs.
- Armour: rows of keeled oval plates across the back (`plate`), growing toward the flanks, where they become flat
  triangular spikes; two half-rings of larger keeled plates over the neck; pairs of spikes down the tail.
- Head: broad and triangular, tiled with bony plates, with two horns at the back corners of the skull and two at the
  cheeks, hooded eyes, nostrils at the sides and a blunt, toothless beak; it is turned toward its left.
- Tail: thick at the root, then a stiff handle grooved by tendons, ending in a club of two great lobes and a
  smaller end knob. The club leans on the tree, which also holds it up in the print.
- Ground: the splintered stump, the top of the trunk where it fell, wood chips, ferns and a predator's tracks.

Statistics: name, size and hit points (HP 68) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, Sphere, frame, rot_matrix, smax
from detailed.canine import _n
from detailed.purple_worm import Sweep
from detailed.triceratops import fern, leg, log, mud, track
from detailed.undead import tube_chunks

META = {"name": "Ankylosaurus", "diam": 50.0, "size": "L", "height": 17.0, "color": (134, 112, 84)}
TAGS = {"category": "monster", "race": "ankylosaurus", "creature_type": "beast", "role": "armored grazer",
        "weapons": ["tail club"], "gear": [], "armor": "none",
        "features": ["tail club", "keeled armor plates", "flank spikes", "horned skull", "beak", "scaly hide",
                     "snapped tree", "fallen log", "ferns", "predator tracks"],
        "pose": "low and braced, head turned to its left, tail club smashed into a dead tree"}
TOP = None


def normal(f, p, e=0.7):
    """Outward surface normal of the field at p, averaged over a distance e."""
    q = np.array([p + s * e * a for a in np.eye(3) for s in (1, -1)])
    v = f.sample(q)
    return _n(v[::2] - v[1::2])


def plate(p, n, back, w, ln, keel):
    """Keeled oval armour plate at p on a surface with normal n. w, ln: half width and half length along `back`;
    keel: height of the ridge, whose peak lies toward the rear."""
    n = _n(n)
    t = _n(np.asarray(back, float) - n * float(np.dot(back, n)))
    s = np.cross(t, n)
    p = np.asarray(p, float)

    def fn(X, Y, Z):
        d = (X - p[0], Y - p[1], Z - p[2])
        a, b, c = (d[0] * k[0] + d[1] * k[1] + d[2] * k[2] for k in (s, t, n))
        a, b = a / w, b / ln
        q = np.sqrt(a * a + b * b)
        rise = np.clip(1 - np.abs(b - 0.35) / np.where(b > 0.35, 0.7, 1.4), 0, 1)
        top = 0.42 * np.sqrt(np.clip(1.15 - q * q, 0, 1)) + keel * rise * np.clip(1 - np.abs(a) / 0.8, 0, 1) ** 1.25
        return smax(smax((c - top) * 0.62, (q - 1) * min(w, ln) * 0.9, 0.25), -c - 1.0, 0.1)

    r = max(w, ln, keel + 0.6) + 0.5
    return Func(fn, p - r, p + r)


def spike(p, out, back, w, ln, thick, tip=None):
    """Flat triangular spike from p along `out`, broad (2 w) along `back`, with a sharp fore and aft edge."""
    o = _n(out)
    b = _n(np.asarray(back, float) - o * float(np.dot(back, o)))
    u = np.cross(o, b)
    p = np.asarray(p, float)
    tip = config.fdm_pick(0.36, 0.55) if tip is None else tip

    def fn(X, Y, Z):
        d = (X - p[0], Y - p[1], Z - p[2])
        l, m, c = (d[0] * k[0] + d[1] * k[1] + d[2] * k[2] for k in (o, b, u))
        t = np.clip(l / ln, 0, 1)
        m = m - 0.55 * w * t ** 1.4  # raked back
        hw, ht = w * (1 - t) + tip, thick * (1 - t) + tip
        q = np.sqrt((m / hw) ** 2 + (c / ht) ** 2)
        side = (q - 1) * np.minimum(hw, ht) * 0.9
        return smax(smax(side, l - ln, 0.3), -l - 1.2, 0.1)

    r = max(ln, w) + 1.6
    return Func(fn, p - r, p + r)


def head(L):
    """Returns (skin parts, hard parts added after the skin texture)."""
    M, H = [], []
    m = lambda p, k: M.append(("add", p, k))  # noqa: E731
    a = lambda p, k: H.append(("add", p, k))  # noqa: E731
    cut = lambda p, k: H.append(("sub", p, k))  # noqa: E731
    lo = config.fdm_pick(0.42, 0.56)
    m(L.ell((0, 0.5, 0.6), (4.1, 2.5, 3.4)), 1.2)
    m(L.ell((0, 0.5, 3.8), (3.2, 2.1, 3.3)), 1.0)
    m(L.ell((0, 0.0, 6.4), (2.3, 1.75, 2.0)), 0.9)
    m(L.ell((0, -1.9, 2.8), (2.5, 1.25, 4.2), rot_matrix(6, 0, 0)), 0.6)  # lower jaw
    for sg in (-1, 1):
        m(L.ell((sg * 2.7, -0.7, 1.6), (1.4, 1.4, 2.2)), 0.7)  # cheek
        # horns at the back corners of the skull, and below them at the cheeks
        a(L.cone((sg * 2.9, 1.3, -0.3), (sg * 5.7, 2.9, -2.5), 1.6, lo), 0.55)
        a(L.cone((sg * 3.0, -1.0, 1.0), (sg * 5.1, -2.7, -0.3), 1.4, lo), 0.5)
        # mouth line, dropping at the corner
        cut(L.cone((sg * 2.75, -1.55, 2.8), (sg * 2.35, -1.2, 5.4), 0.24, 0.27), 0.12)
        cut(L.cone((sg * 2.35, -1.2, 5.4), (sg * 0.9, -1.35, 8.4), 0.27, 0.27), 0.12)
        cut(L.ell((sg * 1.75, 0.35, 7.2), (0.5, 0.45, 0.62)), 0.15)  # nostril
        # eye under a bony hood
        e = np.array([sg * 3.1, 0.5, 3.9])
        cut(L.ell(e + (sg * 0.45, 0, 0.1), (1.1, 0.95, 1.25)), 0.2)
        a(L.sphere(e, 0.92), 0.04)
        cut(L.sphere(e + (sg * 0.9, 0.0, 0.25), 0.3), 0.05)
        a(L.ell(e + (sg * 0.1, 0.95, 0.0), (1.15, 0.42, 1.5), rot_matrix(0, 0, -sg * 22)), 0.2)
        a(L.ell(e + (sg * 0.0, -0.98, 0.0), (0.85, 0.34, 1.2)), 0.2)
    # beak: a broad cropping edge above, overlapping the lower one
    a(L.ell((0, -0.55, 7.7), (1.9, 1.15, 1.05), rot_matrix(24, 0, 0)), 0.4)
    a(L.ell((0, -2.0, 6.4), (1.6, 0.75, 1.1)), 0.35)
    return M, H


def skin(f, seed, H, L):
    """Pebbled scales in three sizes, bony tiles on the skull and folds above the feet, set into the field surface."""
    near = np.nonzero(np.abs(f.d) < 0.9)
    ax = f.axes()
    P = np.stack([ax[k][near[k]] for k in range(3)], 1)
    rng = np.random.default_rng(seed)

    def tiles(a, w, depth):
        g = [np.arange(f.lo[k] - a, f.lo[k] + f.h * f.n[k] + a, a) for k in range(3)]
        q = np.stack(np.meshgrid(*g, indexing="ij"), -1).reshape(-1, 3)
        d, _ = cKDTree(q + rng.uniform(-0.38, 0.38, q.shape) * a).query(P, k=2, workers=-1)
        gap = np.clip((d[:, 1] - d[:, 0]) / (w * a), 0, 1)
        return depth * (gap * (2 - gap) - 0.5)

    small = tiles(config.fdm_pick(0.95, 1.4), 0.36, 0.18)
    skull = tiles(1.9, 0.2, config.fdm_pick(0.34, 0.28))
    q = (P - L.c) @ L.R / L.s
    on = np.clip((q[:, 2] + 2.4) / 0.8, 0, 1) * np.clip((q[:, 1] + 0.6) / 0.6, 0, 1) * (np.abs(q[:, 0]) < 7)
    disp = small * (1 - on) + skull * on
    disp *= 1 - 0.6 * np.clip((q[:, 2] - 5.4) / 1.0, 0, 1)
    n, z = Noise3(3.0, seed + 3)(*P.T), P[:, 2] - H
    ring = np.clip(np.sin(z * 4.0 + 2.2 * n), 0, 1) ** 3
    disp -= 0.18 * ring * np.clip((5.2 - z) / 1.2, 0, 1) * np.clip((z - 1.5) / 0.6, 0, 1)
    f.d[near] -= disp.astype(np.float32)


def stump(c, H, r, ht, hit, seed):
    """Dead tree snapped off at height ht: furrowed bark, flaring roots, and long splinters standing round the break.
    hit: direction in which the club drove through it."""
    nz = Noise3(1.8, seed)
    rng = np.random.default_rng(seed)
    b, t = np.array([c[0], c[1], H - 0.5]), np.array([c[0], c[1], H + ht])

    def bark(X, Y, Z):
        a = np.arctan2(Y - c[1], X - c[0])
        return 0.3 * np.abs(np.sin(5 * a + 1.5 * nz(0.5 * X, 0.5 * Y, 0.5 * Z))) ** 0.6 - 0.1 + 0.12 * nz(X, Y, Z)

    ops = [("add", Displace(Cone(b, t, r * 1.15, r), bark, 0.45), 0.2)]
    for j in range(5):  # roots
        a = 2 * math.pi * j / 5 + 0.4
        d = np.array([math.cos(a), math.sin(a), 0])
        ops.append(("add", Cone(b + d * r * 0.6 + (0, 0, 2.6), b + d * (r + 2.0) + (0, 0, 0.5), 0.95, 0.6), 0.6))
    ops.append(("sub", Box(t + (0, 0, r), (r * 2, r * 2, r), 0.1), 0.1))
    hit = _n(hit)
    for j in range(9):  # splinters: short where the club came in, long on the far side
        a = 2 * math.pi * j / 9
        d = np.array([math.cos(a), math.sin(a), 0])
        k = 2.2 + 1.7 * (1 + float(d @ hit)) * rng.uniform(0.3, 1.0)
        o = t + d * r * 0.62 - (0, 0, 0.3)
        up = _n(np.array([0, 0, 1.0]) + hit * 0.25 + d * rng.uniform(-0.15, 0.3))
        ops.append(("add", spike(o, up, np.cross(up, d), rng.uniform(0.85, 1.15), k, 0.75, config.fdm_pick(0.2, 0.42)), 0.12))
    return ops


def build(seed=1092):
    global TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    pick = config.fdm_pick
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 21.0), config.vox(pick(0.15, 0.16)))

    ops, hard = [], []
    m = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    a = lambda p, k: hard.append(("add", p, k))  # noqa: E731
    # ---- trunk
    m(Ellipsoid(V(-1.0, 6.6, 9.9), (8.3, 6.6, 5.5)), 0)
    m(Ellipsoid(V(-1.2, 0.4, 9.2), (8.9, 7.6, 5.6)), 2.0)
    m(Ellipsoid(V(-1.0, -5.0, 8.6), (7.0, 5.0, 4.8)), 2.0)
    m(Cone(V(-0.9, -6.6, 9.0), V(-0.3, -11.0, 9.0), 4.3, 3.2), 1.4)
    # ---- tail: heavy root, stiff handle
    tail = Sweep([V(-0.8, 9.6, 10.2), V(1.0, 14.0, 9.6), V(5.6, 17.2, 8.4), V(11.6, 16.6, 7.2), V(16.2, 12.0, 6.6),
                  V(18.2, 6.0, 6.4), V(18.4, 0.6, 6.4)], [5.4, 4.5, 3.4, 2.5, 1.9, 1.55, 1.5], [(0, 0, 1)] * 7)
    for q in tube_chunks(tail.P, list(tail.r), 12, exact=True):
        m(q, 0.8)
    # ---- legs
    for M_, H_ in (
        leg([V(4.0, -5.0, 7.6), V(7.2, -3.4, 5.6), V(6.9, -6.0, 2.6), V(7.2, -6.8, 1.0)], [2.8, 2.2, 1.75, 1.8], 20,
            Ellipsoid(V(4.4, -4.4, 7.8), (2.8, 3.2, 3.4)), (-60, -20, 20, 60)),
        leg([V(-6.0, -5.4, 7.6), V(-9.2, -5.0, 5.6), V(-9.2, -8.2, 2.7), V(-9.6, -9.2, 1.0)], [2.8, 2.2, 1.75, 1.8], -22,
            Ellipsoid(V(-6.4, -4.9, 7.8), (2.8, 3.2, 3.4)), (-60, -20, 20, 60)),
        leg([V(4.2, 7.2, 8.6), V(7.0, 4.6, 6.0), V(6.8, 8.2, 3.0), V(7.0, 7.4, 1.0)], [3.6, 2.7, 1.9, 2.0], 12,
            Ellipsoid(V(4.2, 7.0, 8.2), (3.0, 4.2, 4.4)), (-40, 0, 40)),
        leg([V(-6.0, 7.2, 8.6), V(-8.8, 5.8, 6.0), V(-8.9, 9.8, 3.0), V(-9.2, 9.2, 1.0)], [3.6, 2.7, 1.9, 2.0], -14,
            Ellipsoid(V(-6.0, 7.0, 8.2), (3.0, 4.2, 4.4)), (-40, 0, 40)),
    ):
        ops += M_
        hard += H_
    u, v, w = frame(_n((0.34, -1.0, -0.16)))
    L = Local(V(-0.1, -12.2, 9.3), np.column_stack([u, v, w]), 1.0)
    M_, H_ = head(L)
    ops += M_
    f.apply_ops(ops)

    # ---- armour, placed on the smooth body before the skin is textured
    back = np.array([0, 1.0, 0.0])
    armour = []
    rows = [(-6.4, 7.0, 4.8, 8.6), (-3.2, 8.2, 5.2, 8.9), (0.0, 8.9, 5.6, 9.2), (3.2, 8.7, 5.6, 9.5), (6.4, 8.2, 5.5, 9.8), (9.4, 6.8, 5.0, 9.8)]
    for i, (y, rx, rz, zc) in enumerate(rows):
        stag = 0.0 if i % 2 else 0.5
        for sg in (-1, 1):
            for j, ph in enumerate((13, 36, 58)):
                o = V(-1.0, y + stag * (j - 1) * 0.6, zc)
                d = np.array([sg * rx * math.sin(math.radians(ph)), 0, rz * math.cos(math.radians(ph))])
                p = f.surface_point(o, d, t_max=14.0)
                if p is None:
                    continue
                s = (1.0, 1.12, 1.2)[j] * (0.88 if i in (0, 5) else 1.0)
                armour.append(("add", plate(p, normal(f, p), back, 1.12 * s, 1.38 * s, (0.75, 0.95, 1.3)[j]), 0.12))
            o = V(-1.0, y, zc - 0.3)  # flank spikes
            d = np.array([sg, 0.0, 0.10])
            p = f.surface_point(o, d, t_max=14.0)
            if p is not None:
                k = (3.0, 3.5, 3.6, 3.5, 3.2, 2.6)[i]
                armour.append(("add", spike(p, d + 0.22 * back + (0, 0, 0.08), back, 1.45, k, 0.85), 0.3))
    for y, zc, r in ((-10.0, 9.0, 1.15), (-7.9, 9.0, 1.3)):  # neck half-rings
        for ph in (-68, -23, 23, 68):
            o = V(-0.5, y, zc)
            p = f.surface_point(o, (math.sin(math.radians(ph)), 0.25, math.cos(math.radians(ph))), t_max=10.0)
            if p is not None:
                armour.append(("add", plate(p, normal(f, p), back, r * 1.05, r * 0.95, 1.2), 0.15))
    for s in np.linspace(4.0, tail.L * 0.68, 7):  # tail: spikes at the sides, plates on top
        p, t, d, sd, r = tail.at(s)
        d = _n(np.array([0, 0, 1.0]) - t * t[2])
        sd = np.cross(t, d)
        k = 0.55 + 0.12 * r
        for sg in (-1, 1):
            armour.append(("add", spike(p + sd * sg * r * 0.85, sd * sg + 0.4 * t + 0.1 * d, t, 1.25 * k + 0.2, 1.5 * k + 1.0, 0.75), 0.25))
            if r > 2.6:
                nn = _n(d + sd * sg * 0.45)
                armour.append(("add", plate(p + nn * r, nn, t, k, 1.25 * k, 0.8), 0.12))
        if r <= 2.6:
            armour.append(("add", plate(p + d * r, d, t, k + 0.1, 1.3 * k, 0.7), 0.12))
    skin(f, seed, H, L)
    f.apply_ops(armour)
    hard += H_

    # ---- club: tendons along the handle, two great lobes and a knob at the end
    for ph in np.radians((35, 90, 145, 215, 325)):
        pts = []
        for s in np.linspace(tail.L * 0.70, tail.L - 2.2, 9):
            p, t, d, sd, r = tail.at(s)
            pts.append(p + (np.cross(t, (0, 0, 1.0)) * math.cos(ph) + np.array([0, 0, 1.0]) * math.sin(ph)) * r * 0.93)
        for q in tube_chunks(pts, [pick(0.38, 0.5)] * len(pts), 9, exact=True):
            a(q, 0.12)
    c, t = tail.P[-1], _n(tail.P[-1] - tail.P[-4])
    C = Local(c + t * 2.2, np.column_stack([np.cross((0, 0, 1.0), t), t, (0, 0, 1.0)]))
    grit, dent = Noise3(1.3, seed + 8), Noise3(0.6, seed + 9)
    bone = lambda X, Y, Z: 0.22 * grit(X, Y, Z) + 0.08 * dent(X, Y, Z)  # noqa: E731
    for sg in (-1, 1):
        a(Displace(C.ell((sg * 1.9, 0, 0), (2.6, 3.5, 2.45), rot_matrix(0, sg * 14, 0)), bone, 0.3), 0.5)
    a(Displace(C.ell((0, 2.7, 0), (2.3, 1.9, 1.9)), bone, 0.3), 0.7)

    # ---- the tree
    tc = np.array([17.0, -8.6])
    hard += stump(tc, H, 2.35, 7.6, (-0.35, -1.0, 0), seed)
    for _ in range(9):  # chips thrown out of the break
        x, y = tc + rng.normal(0, 1, 2) * (3.4, 2.6) + (-3.6, -2.0)
        if math.hypot(x, y) < 21.5:
            a(Box(V(x, y, 0.45), (rng.uniform(0.8, 1.4), 0.5, 0.42), 0.12, rot_matrix(rng.uniform(-15, 15), rng.uniform(-18, 18), rng.uniform(0, 180))), 0.08)
    hard += log(V(11.4, -15.8, 1.7), V(-1.6, -20.0, 1.6), 1.95, seed)

    # ---- ground
    for c_, n, ln in (((-17.6, -3.2), 7, 4.4), ((-13.4, 13.6), 7, 4.2), ((11.6, 1.6), 6, 3.0), ((7.2, 11.6), 6, 2.6)):
        hard += fern(c_, H, n, ln, rng.uniform(0, 1), rng)
    hard += mud(np.array([-16.0, -9.6]), np.array([-10.0, -15.4]), 4.0, H)
    hard += track((-16.6, -9.8), -35, H) + track((-10.6, -15.8), -50, H)
    for _ in range(26):
        t_, q = rng.uniform(0, 2 * math.pi), rng.uniform(10, 21.5)
        x, y, g = q * math.cos(t_), q * math.sin(t_), rng.uniform(0.45, 1.0)
        if x < -5 and y < -5:
            continue
        a(Ellipsoid((x, y, H + 0.25), (g, 0.8 * g, 0.7 * g), rot_matrix(0, 0, rng.uniform(0, 180))), 0.12)
    f.apply_ops(hard)

    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2), f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    man = f.to_manifold()
    p = f.surface_point(V(-1.0 + 1.9, 6.4, 10.0), (0, 0, 1), t_max=10.0)
    TOP = float(p[2] - H)
    base, _ = textured_base(D, "earth", seed=seed)
    parts = sorted((base + man).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only sub-millimetre crumbs cut off by the rim may be dropped
        if q.volume() > 0.5:
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3 at {q.bounding_box()}")
    return parts[0]


def measure_height(m):
    """Top of the armour over the hips above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ankylosaurus.py",
#  "items": [
#   {"id": "detail:ankylosaurus", "name": "Ankylosaurus", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/ankylosaurus.jpg", "hp": 68, "armor_class": 15, "challenge": 3.0, "stat_block": "Ankylosaurus (SRD 5.2)", "engraved": "HP 68",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest", "jungle"],
#     "features": ["beak", "fallen log", "ferns", "flank spikes", "horned skull", "keeled armor plates", "predator tracks", "scaly hide", "snapped tree", "tail club"],
#     "pose": ["low and braced, head turned to its left, tail club smashed into a dead tree"],
#     "race": ["ankylosaurus"],
#     "role": ["armored grazer"],
#     "weapons": ["tail club"]}}
#  ]}
# ///

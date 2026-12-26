"""Amphisbaena, Medium, 25 mm base: the two-headed serpent of Greek myth, with a head at each end of its
body. It winds up the stump of a ruined column: one head strikes forward from the ground with its fangs
bared, the other rears above the broken top and hisses to the side.

Detail pass:
- Pose: one long body that circles the column twice, instead of lying over a drum that it hid.
- Skin: overlapping, keeled diamond scales, larger along the back, with raised saddle marks; broad belly scutes
  on the underside of the reared necks. The scales point away from the nearer head, so they reverse half-way along.
  The old body was a tube with rings and flat discs.
- Heads: the Giant Snake's viper heads (`giant_snake.head_ops`), one gaping wide, one half open with its tongue
  out, each now flowing out of a tapered neck, with scaled crowns and lips.

Base (rocky): a fluted column stump on its square plinth, broken off at a slant, with a fallen fluted chunk; a
Corinthian helmet half buried in rippled sand.

Mythological creature (no SRD statistics).

Conventions: millimetres, Z up, the forward head faces -Y, x > 0 is the left side seen from the front.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _basis, _n
from detailed.folk import Torus
from detailed.giant_snake import head_ops
from detailed.undead import Tube, spline

META = {"name": "Amphisbaena", "diam": 25.0, "size": "M", "height": 16.0, "color": (150, 132, 88)}
TAGS = {"category": "monster", "race": "amphisbaena", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bites", "venom"], "gear": [], "armor": "none",
        "features": ["two heads", "serpent body", "fangs", "scales"], "pose": "wound round a column, both heads rearing"}
HEAD_TOP = None
COL = np.array([0.3, 1.2])  # column axis
CR = 2.75  # column radius

# (x, y, z above the base top, dorsal direction, radius); x and y are from the column axis
PATH = [((-2.9, -8.2, 8.6), (0, 0.5, 1.0), 0.95), ((-3.1, -7.6, 7.2), (0, 1.0, 0.7), 0.95), ((-3.8, -6.6, 4.6), (0, 1.0, 0.45), 1.05),
        ((-5.0, -4.9, 1.9), (0, 0.8, 1.0), 1.2), ((-6.2, -1.8, 1.15), (-0.3, 0, 1.0), 1.3), ((-5.5, 2.6, 1.2), (-0.4, 0.2, 1.0), 1.35),
        ((-2.0, 5.2, 1.3), (-0.2, 0.6, 1.0), 1.35), ((2.6, 4.7, 1.8), (0.4, 0.6, 1.0), 1.35), ((4.7, 1.0, 2.9), (0.9, 0.1, 0.8), 1.35),
        ((3.5, -2.6, 4.1), (0.7, -0.6, 0.7), 1.32), ((-0.4, -4.1, 5.2), (0, -1.0, 0.7), 1.3), ((-3.8, -1.7, 6.3), (-0.9, -0.4, 0.7), 1.28),
        ((-3.6, 1.9, 7.4), (-0.8, 0.5, 0.7), 1.25), ((-0.4, 3.9, 8.6), (0, 1.0, 0.7), 1.2), ((2.9, 2.6, 10.2), (0.5, 0.9, 0.5), 1.15),
        ((3.9, 0.2, 12.4), (-0.1, 1.0, 0.3), 1.05), ((4.0, -1.6, 14.4), (-0.5, 0.9, 0.5), 0.95), ((4.5, -2.6, 15.4), (-0.4, 0.4, 1.0), 0.95)]


def _limb(pts, rs, n=6):
    Q = np.array(spline(pts, n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


def _path(H):
    off = np.array([COL[0], COL[1], H])
    P = np.array(spline([np.array(p) + off for p, _u, _r in PATH], 14))
    t = np.linspace(0, len(PATH) - 1, len(P))
    k = np.arange(len(PATH))
    U = np.stack([np.interp(t, k, [u[i] for _p, u, _r in PATH]) for i in range(3)], 1)
    r = np.interp(t, k, [r for _p, _u, r in PATH])
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1, keepdims=True)
    U -= T * np.einsum("ij,ij->i", U, T)[:, None]
    U /= np.linalg.norm(U, axis=1, keepdims=True)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    return P, T, U, np.cross(T, U), r, s


def _step(a, b, x):
    q = np.clip((x - a) / (b - a), 0, 1)
    return q * q * (3 - 2 * q)


def _scales(f, P, T, U, S, r, s, band=0.45):
    """Overlapping keeled scales on an offset lattice, saddle marks, belly scutes."""
    idx = np.nonzero(np.abs(f.d) < band)
    X = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    dist, j = cKDTree(P).query(X)
    v = X - P[j]
    sv = s[j] + np.einsum("ij,ij->i", v, T[j])
    L = s[-1]
    phi = np.arctan2(np.einsum("ij,ij->i", v, S[j]), np.einsum("ij,ij->i", v, U[j]))
    rr = r[j]
    ps = config.fdm_pick(0.95, 1.2)
    n_around = np.maximum(np.round(2 * np.pi * rr.max() / config.fdm_pick(0.86, 1.1)), 6)
    sgn = np.where(sv < L / 2, 1.0, -1.0)  # free edges point away from the nearer head
    u, w = sv / ps, phi / (2 * np.pi) * n_around
    best = np.full(len(X), 9.0)
    second = np.full(len(X), 9.0)
    lip, keel = np.zeros(len(X)), np.zeros(len(X))
    r0 = np.floor(u)
    for dr in (-1, 0, 1, 2):
        row = r0 + dr
        off = 0.5 * (row % 2)
        col = np.round(w - off)
        for dc in (-1, 0, 1):
            du, dv = u - row - 0.5, w - (col + dc + off)
            d = np.abs(du) + np.abs(dv)
            b = d < best
            second = np.where(b, best, np.minimum(second, d))
            lip, keel = np.where(b, du * sgn, lip), np.where(b, np.abs(dv), keel)
            best = np.where(b, d, best)
    gap = np.clip((second - best) / 0.42, 0, 1)
    amp = config.fdm_pick(0.12, 0.1)
    dorsal = amp * (0.5 - gap ** 0.6) - 0.09 * lip - 0.05 * np.clip(1 - keel / 0.16, 0, 1) * gap
    saddle = np.abs(((sv / 4.2) % 1.0) - 0.5) * 2 + np.abs(phi) / 1.15
    dorsal -= 0.075 * _step(1.05, 0.9, saddle)
    ph = (sv * sgn / config.fdm_pick(0.85, 1.1)) % 1.0
    scute = 0.14 * (0.5 - ph) + 0.05
    scute = np.where(ph > 0.88, scute + 0.14 * (ph - 0.88) / 0.12, scute)
    wb = _step(2.1, 2.3, np.abs(phi))
    disp = dorsal * (1 - wb) + scute * wb
    disp *= (dist < rr + 0.6) * _step(0.2, 1.4, sv) * _step(0.2, 1.4, L - sv)
    f.d[idx] = (f.d[idx] + disp).astype(np.float32)


def _head(f, end, fwd, up, gape, tongue):
    fwd = _n(fwd)
    up = _n(np.asarray(up, float) - fwd * (np.asarray(up, float) @ fwd))
    side = np.cross(up, fwd)
    c = end + fwd * 0.5
    hb, hd, info = head_ops(c, fwd, up, side, gape)
    f.apply_ops([("add", Sphere(end, 0.9), 0.4)] + [(o, p, max(k, 0.45) if i == 0 else k) for i, (o, p, k) in enumerate(hb)])
    f.apply_ops(hd)
    Uq, Lw, uu, Ru = info["U"], info["L"], info["uu"], info["Ru"]
    for j, b in enumerate(np.linspace(-0.7, 2.5, 7)):  # crown scales, sunk so that they read as skin
        for a in np.linspace(-0.62, 0.62, 5 if j < 4 else 3) * (1.35 if j < 2 else 1.0) + (0.15 if j % 2 else 0):
            q = f.surface_point(Uq((a, 0.0, b)), uu, 2.5)
            if q is not None:
                f.add(Ellipsoid(q - uu * 0.07, (0.2, 0.15, 0.27), Ru), k=0.05)
    for sx in (-1, 1):  # lip scales
        for zz in np.linspace(0.2, 3.0, 7):
            q = f.surface_point(Uq((0, -0.12, zz)), side * sx, 2.5)
            if q is not None:
                f.add(Ellipsoid(q - side * sx * 0.06, (0.13, 0.2, 0.22), Ru), k=0.05)
    if tongue:
        rt = config.fdm_pick(0.31, 0.54)
        a = Lw((0, -0.05, 1.8))
        m = Lw((0, 0.22, 3.9))
        f.add(_limb([a, (a + m) / 2 + uu * 0.12, m], [rt * 1.25, rt * 1.1, rt]), k=0.08)
        for sx in (-1, 1):
            f.add(_limb([m, m + fwd * 0.8 + side * sx * 0.16 + uu * 0.12, m + fwd * 1.7 + side * sx * 0.55 + uu * 0.45], [rt, rt, rt], 3), k=0.05)


def _column(H, seed):
    """Fluted stump on a torus and a square plinth, broken off at a slant."""
    nz, nf = Noise3(1.3, seed), Noise3(0.5, seed + 1)
    cx, cy = COL

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = X - cx, Y - cy, Z - H
        a, r = np.arctan2(y, x), np.sqrt(x * x + y * y)
        R = CR - 0.035 * z
        flute = 0.24 * np.abs(np.cos(a * 8)) ** 0.7
        crk = 0.25 * np.clip(1 - np.abs(nz(X * 0.7, Y * 0.7, Z * 0.7)) / 0.07, 0, 1)
        shaft = r - R + flute + crk + 0.05 * nf(X, Y, Z)
        top = 10.6 + 0.42 * x + 0.25 * y + config.fdm_pick(0.25, 0.15) * nz(X, Y, Z * 0) + config.fdm_pick(0.2, 0.05) * nf(X, Y, Z * 0)
        return smax(shaft, z - top, 0.3) * 0.75
    c = np.array([cx, cy, H])
    ops = [("add", Func(fn, c + (-3.3, -3.3, -0.5), c + (3.3, 3.3, 13.2)), 0.0),
           ("add", Torus(c + (0, 0, 0.95), (0, 0, 1.0), CR + 0.05, 0.42), 0.08),
           ("add", Box(c + (0, 0, 0.2), np.array([3.5, 3.5, 0.45]), 0.12, rot_matrix(0, 0, 12)), 0.05)]
    # the fallen chunk
    M = _basis(_n(np.array([0.85, 0.5, 0.06])), (0, 0, 1))
    q = np.array([-7.0, 6.6, H + 1.05])

    def chunk(X, Y, Z):
        d = [X - q[0], Y - q[1], Z - q[2]]
        u, v, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        a, r = np.arctan2(v, u), np.sqrt(u * u + v * v)
        side = r - 1.75 + 0.2 * np.abs(np.cos(a * 6)) ** 0.7 + 0.05 * nf(X, Y, Z)
        return smax(side, np.abs(w + 0.3 * nz(X, Y, Z)) - 1.7, 0.12) * 0.75
    ops.append(("add", Func(chunk, q - 2.9, q + 2.9), 0.0))
    return ops


def _helmet(c, M):
    """Corinthian helmet: dome, cheek plates, nose guard and almond eye openings."""
    L = lambda x, y, z: c + M @ np.array([x, y, z])  # noqa: E731
    E = lambda x, y, z, r, R=None: Ellipsoid(L(x, y, z), r, M if R is None else M @ R)  # noqa: E731
    ops = [("add", E(0, 0.1, 0.4, (1.75, 2.1, 1.9)), 0.0), ("add", E(0, -0.25, -1.2, (1.55, 1.8, 1.7)), 0.5),
           ("add", E(0, 1.7, -1.5, (1.3, 0.8, 0.9)), 0.4),  # neck flare
           ("sub", E(0, -2.2, -2.0, (0.42, 1.2, 1.9)), 0.12)]  # the slot between the cheek plates
    for sx in (-1, 1):
        ops += [("sub", E(sx * 0.78, -1.75, 0.0, (0.62, 0.75, 0.36), rot_matrix(0, sx * 14, -sx * 10)), 0.08),
                ("add", _limb([L(sx * 0.15, -2.0, 0.75), L(sx * 0.85, -1.85, 0.62), L(sx * 1.55, -1.1, 0.25)], [0.24, 0.24, 0.18]), 0.08)]  # brow ridge
    ops.append(("add", _limb([L(0, -2.0, 0.6), L(0, -2.12, -0.2), L(0, -1.98, -1.0)], [config.fdm_pick(0.36, 0.56)] * 3), 0.08))  # nose guard
    ops.append(("add", _limb([L(0, -1.5, 1.75), L(0, 0.0, 2.4), L(0, 1.5, 1.9), L(0, 2.2, 0.7)], [0.26, 0.32, 0.3, 0.26]), 0.1))  # crest holder
    ops.append(("sub", _limb([L(1.2, 0.2, 1.9), L(1.5, 0.6, 1.2), L(1.9, 0.4, 0.5)], [0.12, 0.16, 0.1]), 0.05))  # a cut
    return ops


def _sand(H, R_top, seed):
    nz = Noise3(3.2, seed + 5)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        n = nz(X, Y, Z * 0)
        a = np.arctan2(Y, X)
        side = np.clip(0.35 + 0.8 * np.cos(a + 0.95), 0, 1)  # deepest at the front right of the base (its left)
        h = side * (0.95 + 0.35 * n) - 0.05
        h = h + 0.12 * np.sin(4.6 * (0.55 * X + 0.85 * Y + 0.7 * n)) * np.clip(h * 2, 0, 1)
        h *= np.clip((R_top - 0.3 - np.sqrt(X * X + Y * Y)) / 1.4, 0, 1) ** 0.7
        return (Z - H - h - 0.3 * np.clip(h * 3, 0, 1) + 0.12) * 0.8
    return Func(fn, (-R_top, -R_top, H - 0.5), (R_top, R_top, H + 1.9))


def build(seed=331):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    P, T, U, S, r, s = _path(H)
    f = Field((-11.2, -14.0, H - 0.3), (11.5, 9.5, H + 20.0), config.vox(0.085))
    for i in range(0, len(P) - 1, 6):  # short pieces, each over its own small window: one long tube takes two minutes
        f.add(Tube(P[i:i + 7], r[i:i + 7], exact=True))
    _scales(f, P, T, U, S, r, s)
    _head(f, P[0], (-0.05, -1.0, -0.1), (0, 0, 1.0), 74.0, False)
    _head(f, P[-1], (0.62, -0.8, 0.12), (0, 0, 1.0), 42.0, True)
    if config.FDM:  # jaws, tongue and fangs over 1 mm
        f.d -= 0.05
    HEAD_TOP = float(P[-1][2] + 1.1 - H)
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.2) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    m = f.to_manifold()
    # ---- column, chunk, sand, helmet
    g = Field((-R_top, -R_top, H - 0.6), (R_top, R_top, H + 13.5), config.vox(0.09))
    g.apply_ops(_column(H, seed))
    g.add(_sand(H, R_top, seed), k=0.15)
    g.apply_ops(_helmet(np.array([6.6, -5.6, H + 2.0]), rot_matrix(-14, 16, 38)))
    for x, y, q in ((-8.9, -0.8, 0.7), (-9.4, 2.4, 0.5), (0.8, -8.8, 0.6), (8.8, 4.6, 0.75), (5.4, 8.4, 0.55)):
        g.add(Box((x, y, H + 0.4), np.array([q, q * 0.8, q * 0.6]), 0.12, rot_matrix(14, 20, 50 * x)), k=0.05)
    X, Y, Z = g.grid()
    g.d = np.maximum(g.d, (H - 0.5) - np.broadcast_to(Z, g.d.shape)).astype(np.float32)
    g.d = np.maximum(g.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + g.to_manifold() + m


def measure_height(m):
    """Top of the higher head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/amphisbaena.py",
#  "items": [
#   {"id": "detail:amphisbaena", "name": "Amphisbaena", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 16.0, "preview": "dnd-minis/previews/detail/amphisbaena.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["desert", "ruins"],
#     "features": ["fangs", "scales", "serpent body", "two heads"],
#     "origin": ["greek", "roman"],
#     "pose": ["wound round a column, both heads rearing"],
#     "race": ["amphisbaena"],
#     "role": ["ambusher"],
#     "weapons": ["bites", "venom"]}}
#  ]}
# ///

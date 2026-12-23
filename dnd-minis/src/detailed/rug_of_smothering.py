"""Rug of Smothering (new monster), Large, 50 mm base: an animated carpet rearing up off a manor
floor like a cobra, its back end still lying flat, the body rising in an S-curve and the front end
curling over at the top into a hood that leans forward to drop over a victim.

The rug: a woven sheet about 22 mm wide and 1.2 mm thick (1.5 mm FDM) swept along an S-shaped
path, built from rows of small rounded tiles so it can ripple: soft waves run across its width,
stronger where it rears and on the hood, and the long edges roll slightly. Both faces carry the
pattern in low relief: a raised border band inset from each long edge, a row of stepped diamond
medallions down the middle, and cross bars at the ends. Both short ends are fringed with knotted
tassel cords.

Base (flagstone, a manor hall): an overturned goblet with a spilled pool of wine, a dropped
dagger, and scattered coins in front of the rug.

Engraved HP 33 (SRD 5.1 Rug of Smothering).

Conventions: millimetres, Z up, the rug rears toward -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.imp import _Cyl

META = {"name": "Rug of Smothering", "diam": 50.0, "size": "L", "height": 34.0, "color": (150, 112, 98)}
TAGS = {"category": "monster", "race": "rug of smothering", "creature_type": "construct", "role": "ambusher",
        "weapons": [], "gear": ["goblet", "dagger", "coins"], "armor": "none",
        "features": ["animated object", "woven pattern", "fringe", "rearing"], "pose": "rearing"}
# the rug's centreline in the YZ plane (y, z above the base top), back end first
PATH = [(19.0, 0.75), (12.0, 0.75), (6.0, 0.9), (2.0, 2.6), (0.2, 7.0), (0.0, 13.0), (0.8, 19.0),
        (1.6, 24.5), (0.0, 29.0), (-4.0, 31.2), (-8.6, 30.0), (-11.6, 26.4), (-12.6, 22.4)]
WIDTH = 22.0


def _smooth_path(H, n=240):
    """Dense, evenly spaced points on a Catmull-Rom spline through PATH (x = 0)."""
    P = np.array([[0.0, y, H + z] for y, z in PATH])
    C = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    pts = []
    for i in range(1, len(C) - 2):
        p0, p1, p2, p3 = C[i - 1], C[i], C[i + 1], C[i + 2]
        for t in np.linspace(0, 1, 20, endpoint=False):
            t2, t3 = t * t, t * t * t
            pts.append(0.5 * (2 * p1 + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    pts.append(P[-1])
    pts = np.array(pts)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))])
    si = np.linspace(0, s[-1], n)
    out = np.stack([np.interp(si, s, pts[:, k]) for k in range(3)], 1)
    return out, s[-1]


def pattern(sv, xv, L, rel):
    """Woven pattern height (0..rel) at arc length sv along the rug and lateral xv: a border band
    inset from each long edge, a row of stepped diamond medallions down the middle with a small
    diamond either side, and cross bars near both ends. Embossed on both faces."""
    inset = WIDTH / 2 - 2.0
    ax_ = np.abs(xv)
    h = np.where(np.abs(ax_ - inset) < 0.45, 1.0, 0.0)  # border bands
    for sb in (1.6, 3.0, L - 3.0, L - 1.6):  # cross bars at the ends
        h = np.maximum(h, np.where((np.abs(sv - sb) < 0.4) & (ax_ < inset), 1.0, 0.0))
    for k in range(1, 9):
        sc = L * k / 9.0
        dd = np.abs(sv - sc) + ax_  # diamond (L1) distance from the medallion centre
        med = np.where(dd < 2.6, 1.0, 0.0)
        if not config.FDM:  # stepped: a recessed ring and a raised centre
            med = np.where((dd < 1.7) & (dd >= 0.8), 0.35, med)
        h = np.maximum(h, med)
        for xo in (-5.5, 5.5):
            h = np.maximum(h, np.where(np.abs(sv - sc) + np.abs(xv - xo) < 0.9, 1.0, 0.0))
    return rel * h


def build(seed=33):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.13, 0.14))
    th = config.fdm_pick(1.2, 1.5)
    rel = config.fdm_pick(0.22, 0.4)  # pattern relief
    pts, L = _smooth_path(H, n=320)
    n = len(pts)
    tang = np.gradient(pts, axis=0)
    tang /= np.linalg.norm(tang, axis=1)[:, None]
    xh = np.array([1.0, 0, 0])
    nrm = np.cross(xh, tang)
    nrm /= np.linalg.norm(nrm, axis=1)[:, None]
    s_of = np.linspace(0, L, n)
    rear = np.clip((s_of - 10.0) / 8.0, 0.0, 1.0)  # 0 on the floor, 1 once it rears
    hood = np.clip((s_of - (L - 22.0)) / 8.0, 0.0, 1.0)
    NX = 9  # tiles across the width
    xs = np.linspace(-WIDTH / 2, WIDTH / 2, NX + 1)
    xc = (xs[:-1] + xs[1:]) / 2
    step = 3
    ops = []

    def surf(i, x):
        """Point on the rug's mid-surface at path index i, lateral x: waves across the width and a
        slight roll of the long edges, stronger where it rears and on the hood."""
        a = 0.35 * rear[i] + 0.55 * hood[i]
        wave = a * math.sin(2 * math.pi * x / 9.0 + 0.35 * s_of[i])
        roll = (0.25 + 0.9 * hood[i]) * (2 * x / WIDTH) ** 4
        return pts[i] + xh * x + nrm[i] * (wave + roll)

    for i in range(0, n - step, step):
        j = i + step
        for x in xc:
            p0, p1 = surf(i, x), surf(j, x)
            c = (p0 + p1) / 2
            ty = _n(p1 - p0)
            nz = _n(np.cross(xh, ty))
            Rm = np.stack([np.cross(ty, nz), ty, nz], 1)
            ops.append(("add", Box(c, (WIDTH / NX / 2 + 0.25, np.linalg.norm(p1 - p0) / 2 + 0.2, th / 2), 0.25, Rm), 0.35))
    f = field_from_ops(ops, h, pad=2.5)
    # exact thick-sheet distance: distance to a dense sampling of the mid-surface minus half the
    # thickness, in the narrow band (the tiles above only set the grid and a first estimate)
    from scipy.spatial import cKDTree
    xl = np.linspace(-WIDTH / 2, WIDTH / 2, 100)
    S = np.array([surf(i, x) for i in range(n) for x in xl])
    tree = cKDTree(S)
    band = np.abs(f.d) < 2.2
    idx = np.nonzero(band)
    P = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    dist, nearest = tree.query(P, distance_upper_bound=3.0, workers=-1)
    ok = np.isfinite(dist)
    dist[~ok] = 3.0
    nearest[~ok] = 0
    pat = pattern(s_of[nearest // len(xl)], xl[nearest % len(xl)], L, rel) * ok
    f.d[idx] = (dist - th / 2 - pat).astype(np.float32)
    f.d[(~band) & (f.d < 0)] = -th / 2  # (none expected: the sheet is thinner than the band)

    # ---- knotted fringe at both ends
    rc = config.fdm_pick(0.32, 0.5)
    for end, i, sgn in (("back", 0, -1), ("front", n - 1, 1)):
        d = tang[i] * sgn
        for x in np.linspace(-WIDTH / 2 + 0.8, WIDTH / 2 - 0.8, 14):
            p = surf(i, x)
            knot = p + d * 1.1
            f.add(Sphere(knot, rc * 1.5), k=0.1)
            droop = np.array([0, 0, -1.0]) if end == "front" else np.zeros(3)
            tip = knot + d * 1.9 + droop * 0.9 + xh * 0.15 * math.sin(3 * x)
            if end == "back":
                tip[2] = max(tip[2], H + rc + 0.05)
            f.add(Cone(p, knot, rc * 1.2, rc), k=0.15)
            f.add(Cone(knot, tip, rc, config.r_haft(0.3) if not config.FDM else rc), k=0.1)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    # ---- floor: overturned goblet with spilled wine, a dropped dagger, coins
    T = H + 0.1
    gops = []
    gc = np.array([-9.0, -14.0, T + 1.3])
    ga = _n((1.0, -0.4, 0.15))  # goblet lying on its side, mouth toward +x
    gops.append(("add", Cone(gc, gc + ga * 3.2, 1.2, 1.8), 0.0))  # bowl
    if not config.FDM:  # FDM: a solid bowl (a hollow mouth leaves walls under 1 mm)
        gops.append(("sub", Cone(gc + ga * 0.9, gc + ga * 3.4, 0.55, 1.05), 0.05))
    gops.append(("add", Cone(gc - ga * 2.2, gc, config.fdm_pick(0.4, 0.55), config.fdm_pick(0.45, 0.6)), 0.1))  # stem
    gops.append(("add", Sphere(gc - ga * 1.1, 0.6), 0.1))  # knop
    gops.append(("add", Cone(gc - ga * 2.6, gc - ga * 2.1, 1.5, 0.4), 0.05))  # foot
    gops.append(("add", Ellipsoid((-4.8, -15.4, T - config.fdm_pick(0.0, 0.25)), (4.2, 2.6, config.fdm_pick(0.45, 0.75)), rot_matrix(0, 0, -15)), 0.4))  # wine pool
    d0, d1 = np.array([7.0, -17.5, T + 0.55]), np.array([14.0, -12.6, T + 0.55])  # dagger
    dd = _n(d1 - d0)
    side = np.cross((0, 0, 1.0), dd)
    gops.append(("add", Box((d0 + d0 + dd * 5.0) / 2, (0.75, 2.5, config.fdm_pick(0.3, 0.5)), 0.1,
                            np.stack([side, dd, (0, 0, 1.0)], 1)), 0.0))  # blade
    gops.append(("add", Cone(d0 + dd * 5.0 + side * 1.6, d0 + dd * 5.0 - side * 1.6, config.fdm_pick(0.35, 0.5)), 0.05))  # guard
    gops.append(("add", Cone(d0 + dd * 5.2, d1, 0.5, 0.45), 0.05))  # grip
    gops.append(("add", Sphere(d1, 0.7), 0.05))  # pommel
    ct = config.fdm_pick(0.3, 0.5)
    for (x, y) in ((-14.0, -8.0), (-12.6, -6.4), (3.0, -20.0), (16.0, -4.0), (-17.0, 4.0)):
        gops.append(("add", _Cyl(np.array([x, y, T + ct]), np.array([0, 0, 1.0]), 0.95, ct, 0.06), 0.03))
    gf = field_from_ops(gops, config.vox(0.1), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + gf.to_manifold() + m_body


def measure_height(m):
    """Top of the hood above the base top."""
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)

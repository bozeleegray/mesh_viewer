"""Rug of Smothering (new monster), Large, 50 mm base: an animated carpet rearing up off a manor
floor like a cobra, its back end still lying flat, the body rising in an S-curve and the front end
curling over at the top into a hood that leans forward to drop over a victim.

The rug: a woven sheet 22 mm wide and 1.25 mm thick (1.6 mm FDM) along an S-shaped path. Its cross-section is flat on
the floor and bends to an arc toward the front, so the hood cups forward and down with a deep fold over the crown, and
the body turns 17 degrees about the vertical as it rises. The lying end follows the smoothed tops of the flagstones and
sinks into them a little. The surface is an exact thick-sheet distance to a dense sampling of the mid-surface, each
voxel read in the tangent plane of its nearest sample, which also gives it smooth coordinates along and across the
cloth for the pile.

Pile (`pattern`, both faces): a main border of diamonds between two guard stripes, a diagonal lattice with a bud in each
cell, a stepped central medallion with two pendants, a smaller medallion on the lying end and on the hood, and corner
spandrels; a warp-and-weft texture (resin). Wear: patches trodden flat, a moth hole, a scorch mark, one corner of the
hood frayed to loose threads. Fringe: knotted two-strand cords (plain on FDM) of uneven length and splay, two pairs
tangled.

Base (flagstone, a manor hall): an overturned goblet, its wine running off along the joints between the stones (paths of
least height over the base's own height field), a victim's dropped lantern and dagger, scattered coins. Engraved HP 33
(SRD 5.1 Rug of Smothering).

Conventions: millimetres, Z up, the rug rears toward -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import gaussian_filter, map_coordinates
from scipy.spatial import cKDTree
from skimage.graph import route_through_array

from detailkit import config
from detailkit.bases import base_dims, heightfield, textured_base
from detailkit.sdf import FAR, Box, Cone, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.arthro import Podomere
from detailed.canine import _n
from detailed.imp import _Cyl
from detailed.undead import Tube, spline

META = {"name": "Rug of Smothering", "diam": 50.0, "size": "L", "height": 34.0, "color": (150, 112, 98)}
TAGS = {"category": "monster", "race": "rug of smothering", "creature_type": "construct", "role": "ambusher",
        "weapons": [], "gear": ["goblet", "lantern", "dagger", "coins"], "armor": "none",
        "features": ["animated object", "woven pattern", "fringe", "rearing"], "pose": "rearing"}
# the rug's centreline in the YZ plane (y, z above the base top), back end first
PATH = [(17.6, 0.6), (11.5, 0.6), (6.0, 0.75), (2.2, 2.5), (0.5, 7.0), (0.3, 13.0), (1.2, 19.0),
        (1.9, 24.8), (0.2, 29.8), (-4.0, 32.2), (-8.8, 31.0), (-12.0, 27.4), (-13.4, 23.0)]
WIDTH = 22.0
TWIST = 17.0  # degrees the rearing body turns about the vertical between the floor and the crown


def _smooth_path(H, n=240):
    """Dense, evenly spaced points on a Catmull-Rom spline through PATH (x = 0)."""
    pts = np.array(spline([(0.0, y, H + z) for y, z in PATH], 20))
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))])
    si = np.linspace(0, s[-1], n)
    return np.stack([np.interp(si, s, pts[:, k]) for k in range(3)], 1), s[-1]


def _step(d, w=0.14):
    """1 inside (d < 0), 0 outside, over a bevel w wide: the slope of a woven step."""
    t = np.clip(0.5 - d / w, 0.0, 1.0)
    return t * t * (3 - 2 * t)


def pattern(sv, xv, L, rel):
    """Carpet design as a pile height (0..rel) at arc length sv along the rug and lateral xv, the same on both
    faces. A main border of diamonds between two guard stripes; inside it a diagonal lattice with a bud in each
    cell; over the lattice a stepped central medallion with a pendant at either end, a smaller medallion on the
    lying end and on the hood, and quarter-medallion spandrels in the corners. FDM: fewer, broader motifs."""
    fdm = config.FDM
    ax_ = np.abs(xv)
    se = np.minimum(sv, L - sv)  # from the nearer end
    g = np.minimum(WIDTH / 2 - ax_, se)  # distance in from the edge of the rug
    lw = 0.5 if fdm else 0.26  # half width of a line
    field = _step(3.85 - g)  # 1 in the field
    h = np.maximum(_step(np.abs(g - 0.95) - lw), _step(np.abs(g - 3.5) - lw))  # guard stripes
    along = np.where(WIDTH / 2 - ax_ < se, sv - L / 2, xv)  # position along the border
    pitch = 3.2 if fdm else 2.4
    da = np.abs((along / pitch + 0.5) % 1.0 - 0.5) * pitch
    dia = da * 0.95 + np.abs(g - 2.22)
    h = np.maximum(h, _step(dia - 0.78) * (1.0 if fdm else 1.0 - 0.8 * _step(dia - 0.32)))
    if not fdm:
        h = np.maximum(h, 0.7 * _step((np.abs(da - pitch / 2) + np.abs(g - 2.22)) - 0.3))
    p = 4.4  # lattice
    u = np.abs(((sv - L / 2 + xv) / p + 0.5) % 1.0 - 0.5) * p * 0.707
    v = np.abs(((sv - L / 2 - xv) / p + 0.5) % 1.0 - 0.5) * p * 0.707
    lat = _step(np.minimum(u, v) - (0.42 if fdm else 0.16)) * 0.75
    if not fdm:
        lat = np.maximum(lat, 0.75 * _step(np.maximum(p * 0.3535 - u, p * 0.3535 - v) - 0.42))  # bud in each cell

    def medallion(ds, dx, r, k):
        """(mask, height): stepped lozenge with lobed sides, half axes r * k along the rug and r across."""
        q = np.abs(ds) / k + np.abs(dx)
        q = q - 0.22 * np.cos(math.pi * 4 * np.abs(dx) / r)
        hh = _step(q - r) * (1.0 - 0.9 * _step(q - r + 0.75) + 0.9 * _step(q - 0.62 * r) - 0.9 * _step(q - 0.62 * r + 0.7)
                             + 0.9 * _step(q - 0.28 * r))
        return _step(q - r - 0.45), hh
    motifs = [medallion(sv - L / 2, xv, 6.1, 1.35), medallion(sv - 0.17 * L, xv, 4.6, 1.1), medallion(sv - 0.86 * L, xv, 4.6, 1.1)]
    for sg in (-1, 1):
        motifs.append(medallion(sv - L / 2 - sg * 10.6, xv, 2.0, 1.0))  # pendants
    motifs.append(medallion(se - 3.85, ax_ - (WIDTH / 2 - 3.85), 3.4, 1.2))  # spandrels
    fh = lat
    for mask, hh in motifs:
        fh = np.maximum(fh * (1 - mask), hh)
    h = np.maximum(h, field * fh)
    # wear: the pile trodden flat in patches
    for s0, x0, rs, rx in ((0.36 * L, 4.5, 4.0, 2.6), (0.66 * L, -5.5, 3.2, 3.0), (0.2 * L, -6.5, 2.6, 3.4), (0.9 * L, 6.5, 2.4, 2.6)):
        h = h * (1.0 - 0.85 * np.exp(-((sv - s0) / rs) ** 2 - ((xv - x0) / rx) ** 2))
    return rel * h


def _damage(sv, xv, L):
    """(cut, dish): cut > 0 where the cloth is gone (a moth hole, a corner frayed away), as a distance; dish: the
    depth of the scorch mark eaten into the pile (resin)."""
    th = np.arctan2(sv - 0.79 * L, xv - 6.0)
    hole = 1.15 + 0.22 * np.sin(3 * th + 1.0) + 0.12 * np.sin(5 * th) - np.hypot(sv - 0.79 * L, xv - 6.0)
    q = (L - sv) + (WIDTH / 2 + xv)  # front right corner
    fray = 3.0 + 0.55 * np.sin(2.4 * (xv - L + sv)) + 0.3 * np.sin(5.1 * xv + 1.0) - q
    th = np.arctan2(sv - 0.57 * L, xv + 4.6)
    r = np.hypot(sv - 0.57 * L, (xv + 4.6) * 1.15)
    R = 2.5 + 0.35 * np.sin(3 * th + 0.5) + 0.25 * np.sin(7 * th)
    dish = 0.17 * _step(r - R, 0.5) + 0.1 * _step(np.abs(r - R + 0.5) - 0.12, 0.2) - 0.12 * _step(np.abs(r - R - 0.3) - 0.2, 0.25)
    return np.maximum(hole, fray * 0.707), dish


def _tassel(f, p, d, down, L, rng, twist=True, floor=None):
    """Knotted tassel from the rug's edge at p along d: a knot, then a cord of two strands laid round each other
    (one plain cord on FDM), bending toward `down`, its end free. Returns the cord's axis."""
    r = config.fdm_pick(0.36, 0.5)
    k0 = p + d * 0.85
    side = _n(np.cross(d, down) if np.linalg.norm(np.cross(d, down)) > 0.2 else np.array([1.0, 0, 0]))
    sway = rng.uniform(-0.45, 0.45)
    c1 = k0 + d * 0.5 * L + side * sway * 0.4 * L
    c2 = k0 + d * 0.62 * L + down * 0.42 * L + side * sway * L
    ax = np.array([(1 - t) ** 2 * k0 + 2 * t * (1 - t) * c1 + t * t * c2 for t in np.linspace(0, 1, 15)])
    if floor is not None:
        ax[:, 2] = np.maximum(ax[:, 2], floor)
        rr = np.hypot(ax[:, 0], ax[:, 1])
        ax[:, :2] *= np.minimum(1.0, 23.6 / rr)[:, None]
    f.add(Cone(p - d * 0.5, k0, r * 1.15), k=0.2)
    f.add(Sphere(k0, r * 1.7), k=0.12)
    if config.FDM or not twist:
        f.add(Tube(ax, [r * 1.1] * 15), k=0.1)
    else:
        t_ = _n(ax[-1] - ax[0])
        e1 = _n(np.cross(t_, side + 0.01))
        e2 = np.cross(t_, e1)
        Q = np.array([np.interp(np.linspace(0, 14, 43), np.arange(15), ax[:, j]) for j in range(3)]).T
        ph = np.linspace(0, 1, 43) * L * 2.3 + rng.uniform(0, 3)
        for off in (0.0, math.pi):
            f.add(Tube(Q + 0.24 * (np.cos(ph + off)[:, None] * e1 + np.sin(ph + off)[:, None] * e2), [0.33] * 43), k=0.04)
        f.add(Sphere(ax[-1], 0.46), k=0.1)
    return ax


def _joint_runs(D, H, seed, start, goals):
    """Paths of spilled wine from start to each goal along the low joints between the flagstones: the cheapest way
    over the base's height field."""
    g = 0.2
    xs = np.arange(-24.0, 24.0 + g, g)
    X, Y = np.meshgrid(xs, xs, indexing="ij")
    hf = heightfield("flagstone", X, Y, seed)
    cost = 0.02 + np.clip(hf + 0.05, 0, None) ** 2 * 12 + 50.0 * (np.hypot(X, Y) > 22.6)
    ij = lambda p: tuple(int(round((q + 24.0) / g)) for q in p)  # noqa: E731
    out = []
    for e in goals:
        path, _c = route_through_array(cost, ij(start), ij(e), fully_connected=True, geometric=True)
        P = np.array([(xs[i], xs[j]) for i, j in path])
        for _ in range(6):
            P[1:-1] = (P[:-2] + 2 * P[1:-1] + P[2:]) / 4
        out.append(P)
    return out


def _lantern(gops, c, yaw):
    """A dropped lantern on its side: base and cap plates, a glass with a flame's bulge between four bars, a vent
    cone and a bail."""
    R = rot_matrix(0, 0, yaw)
    ax, sd, up = R @ np.array([1.0, 0, 0]), R @ np.array([0, 1.0, 0]), np.array([0, 0, 1.0])
    c = np.asarray(c, float)
    fp = config.fdm_pick
    gops.append(("add", _Cyl(c - ax * 2.4, ax, 1.75, fp(0.36, 0.55), 0.12), 0.0))
    gops.append(("add", _Cyl(c - ax * 1.9, ax, 1.35, 0.4, 0.12), 0.05))
    gops.append(("add", _Cyl(c + ax * 1.9, ax, 1.7, fp(0.36, 0.55), 0.12), 0.0))
    gops.append(("add", Ellipsoid(c - ax * 0.1, (2.1, 1.15, 1.15), R), 0.05))  # glass
    for t in np.arange(math.pi / 4, 2 * math.pi, math.pi / 2):
        o = (sd * math.cos(t) + up * math.sin(t)) * 1.4
        gops.append(("add", Cone(c - ax * 2.3 + o, c + ax * 1.8 + o, fp(0.32, 0.5)), 0.04))
    gops.append(("add", Podomere(c + ax * 2.0, c + ax * 3.4, 1.45, 1.05, 0.62, neck=1.0, rim=1.0), 0.05))  # vent cone
    gops.append(("add", Cone(c + ax * 3.3, c + ax * 3.7, 0.55), 0.05))
    bail = [c + ax * 1.9 + (sd * math.cos(t) * 1.75) + (ax * 0.75 - up * 0.25) * 2.9 * math.sin(t) for t in np.linspace(0, math.pi, 21)]
    bail = [np.array([q[0], q[1], max(q[2], c[2] - 1.35)]) for q in bail]
    gops.append(("add", Tube(bail, [fp(0.34, 0.5)] * 21), 0.05))


def build(seed=33):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.13, 0.14))
    th = config.fdm_pick(1.25, 1.6)
    rel = config.fdm_pick(0.24, 0.4)  # pattern relief
    n, nx = 340, 100
    pts, L = _smooth_path(H, n=n)
    s_of = np.linspace(0, L, n)
    xl = np.linspace(-WIDTH / 2, WIDTH / 2, nx)
    smooth = lambda a, b, t: (lambda q: q * q * (3 - 2 * q))(np.clip((t - a) / (b - a), 0.0, 1.0))  # noqa: E731
    rear = smooth(9.0, 22.0, s_of)  # 0 on the floor, 1 once it rears
    crown = np.exp(-((s_of - (L - 19.0)) / 6.0) ** 2)
    hood = smooth(L - 30.0, L - 9.0, s_of)
    tang = np.gradient(pts, axis=0)
    tang /= np.linalg.norm(tang, axis=1)[:, None]
    nrm = np.cross(np.array([1.0, 0, 0]), tang)  # toward the smothering face: forward, then down under the hood
    nrm /= np.linalg.norm(nrm, axis=1)[:, None]
    # the cross-section, bent to an arc of curvature kap (the hood cups forward and down), with waves across the
    # cloth, a deep fold along the crown and rolled edges
    kap = (0.012 * rear + 0.108 * hood)[:, None]
    x = xl[None, :]
    k_ = np.maximum(kap, 1e-4)
    lat = np.sin(k_ * x) / k_
    dep = (1 - np.cos(k_ * x)) / k_
    wave = (0.42 * rear + 0.12 * hood)[:, None] * np.sin(2 * math.pi * x / 9.5 + 0.3 * s_of[:, None]) * (1 - 0.55 * hood[:, None])
    fold = -1.5 * crown[:, None] * (np.exp(-((x - 0.6) / 1.9) ** 2) - 0.45 * np.exp(-((x - 4.6) / 2.0) ** 2) - 0.45 * np.exp(-((x + 3.6) / 2.0) ** 2))
    roll = 0.3 * rear[:, None] * (2 * x / WIDTH) ** 6
    S = pts[:, None, :] + lat[..., None] * np.array([1.0, 0, 0]) + (dep + wave + fold + roll)[..., None] * nrm[:, None, :]
    # the lying end settles onto the stones: it follows their smoothed tops and sinks into them a little
    gx = np.arange(-25.0, 25.01, 0.25)
    hfm = gaussian_filter(heightfield("flagstone", *np.meshgrid(gx, gx, indexing="ij"), seed), 3.2)
    drape = map_coordinates(hfm, [(S[..., 0] + 25.0) / 0.25, (S[..., 1] + 25.0) / 0.25], order=1, mode="nearest")
    lie = (1 - smooth(7.0, 16.0, s_of))[:, None]
    S[..., 2] += lie * (1.5 * (drape - 0.3) - 0.12)
    # twist: the body turns about the vertical as it rises
    tw = np.radians(TWIST) * smooth(8.0, L - 16.0, s_of)[:, None]
    X0, Y0 = S[..., 0].copy(), S[..., 1] - 1.0
    S[..., 0], S[..., 1] = X0 * np.cos(tw) - Y0 * np.sin(tw), X0 * np.sin(tw) + Y0 * np.cos(tw) + 1.0
    # local frame at each sample: unit vectors along the rug and across it
    Ts = np.gradient(S, axis=0)
    ls = np.linalg.norm(Ts, axis=2, keepdims=True)
    Ts /= ls
    Tx = np.gradient(S, axis=1)
    Tx -= Ts * np.sum(Tx * Ts, axis=2, keepdims=True)
    lx = np.linalg.norm(Tx, axis=2, keepdims=True)
    Tx /= lx
    ls, lx = np.maximum(ls[..., 0], 1e-6), np.maximum(lx[..., 0], 1e-6)  # mm per sample step, folds included

    # ---- the cloth: exact thick-sheet distance to the mid-surface (nearest sample, then its tangent plane)
    lo, hi = S.reshape(-1, 3).min(0) - 1.6, S.reshape(-1, 3).max(0) + 1.6
    lo = np.minimum(lo, (-13.0, -18.0, H - 1.0))
    lo[2], hi[1] = H - 1.0, 24.6
    lo[2] = min(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    tree = cKDTree(S.reshape(-1, 3))
    nz = f.n[2]
    ax3 = f.axes()
    XY = np.stack(np.meshgrid(ax3[0], ax3[1], indexing="ij"), -1).reshape(-1, 2)
    ds, dx = L / (n - 1), WIDTH / (nx - 1)
    for kz in range(nz):
        P = np.column_stack([XY, np.full(len(XY), ax3[2][kz])])
        dist, near = tree.query(P, distance_upper_bound=1.9, workers=-1)
        ok = np.nonzero(np.isfinite(dist))[0]
        if not len(ok):
            continue
        i, j = np.divmod(near[ok], nx)
        r = P[ok] - S[i, j]
        a = np.einsum("ij,ij->i", r, Ts[i, j])
        b = np.einsum("ij,ij->i", r, Tx[i, j])
        a_in = np.clip(a, np.where(i == 0, 0.0, -1.0) * ls[i, j], np.where(i == n - 1, 0.0, 1.0) * ls[i, j])  # past an end or edge: real distance
        b_in = np.clip(b, np.where(j == 0, 0.0, -1.0) * lx[i, j], np.where(j == nx - 1, 0.0, 1.0) * lx[i, j])
        d = np.linalg.norm(r - a_in[:, None] * Ts[i, j] - b_in[:, None] * Tx[i, j], axis=1)
        sv, xv = s_of[i] + a_in * ds / ls[i, j], xl[j] + b_in * dx / lx[i, j]
        cut, dish = _damage(sv, xv, L)
        pile = pattern(sv, xv, L, rel)
        if not config.FDM:
            pile = pile * (1 - np.clip(dish / 0.17, 0, 1)) - dish
            pile = pile + 0.04 * np.cos(2 * math.pi * sv / 0.62) * np.cos(2 * math.pi * xv / 0.62)  # warp and weft
        layer = np.full(len(XY), FAR, np.float32)
        layer[ok] = np.maximum(d - th / 2 - pile, cut)
        f.d[:, :, kz] = layer.reshape(f.n[0], f.n[1])
    m_ok = f.d < FAR / 2
    f.d[~m_ok] = 1.5  # outside the narrow band

    # ---- fringe: knotted tassels, uneven, splayed, a few tangled; loose threads at the frayed corner
    rng = np.random.default_rng(seed)
    down = np.array([0, 0, -1.0])
    tips = []
    for end, i, sg in (("back", 0, -1.0), ("front", n - 1, 1.0)):
        for u in np.linspace(-WIDTH / 2 + 0.8, WIDTH / 2 - 0.8, 13):
            j = int(round((u + WIDTH / 2) / dx))
            if end == "front" and u < -WIDTH / 2 + 3.3:  # the frayed corner has lost its tassels
                continue
            d = _n(Ts[i, j] * sg + Tx[i, j] * 0.03 * u)
            if end == "back":
                _tassel(f, S[i, j], d, _n(d + (0, 0, -0.2)), rng.uniform(1.8, 3.4), rng, floor=H + 0.62)
            else:
                tips.append(_tassel(f, S[i, j], d, down, rng.uniform(2.3, 4.6), rng))
    for a_, b_ in ((2, 3), (7, 8)):  # tangled pairs, a loop of cord wound round both
        q = (tips[a_][8] + tips[b_][8]) / 2
        w = _n(tips[b_][8] - tips[a_][8])
        gap = np.linalg.norm(tips[b_][8] - tips[a_][8]) / 2 + 0.25
        f.add(Tube([q + w * gap * math.cos(t) + np.cross(w, down) * 0.55 * math.sin(t) + down * 0.25 * math.sin(t + 1) for t in np.linspace(0, 2 * math.pi, 21)],
                   [config.fdm_pick(0.32, 0.5)] * 21), k=0.12)
    for (sb, xb, ln) in ((2.7, 0.7, 2.3), (1.6, 1.7, 1.7), (0.6, 2.6, 2.6)):  # threads
        i, j = int(round((L - sb) / ds)), int(round(xb / dx))
        p = S[i, j]
        o = _n(Ts[i, j] - Tx[i, j])
        f.add(Tube([p, p + o * 0.8, p + o * 1.2 + down * 0.5 * ln, p + o * 1.3 + down * ln], [config.fdm_pick(0.36, 0.55)] * 4), k=0.15)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()

    # ---- floor: an overturned goblet, wine running off along the joints, a dropped lantern, a dagger, coins
    T = H + 0.25
    fp = config.fdm_pick
    gops = []
    gc = np.array([-9.6, -14.2, T + 1.5])
    ga = _n((1.0, -0.35, -0.1))  # goblet lying on its side, mouth toward +x
    gops.append(("add", Podomere(gc, gc + ga * 3.6, 1.25, 1.85, 1.6, neck=0.45, rim=1.03), 0.0))  # bowl
    gops.append(("add", Tube([gc + ga * 2.75 + 1.68 * (np.array([-ga[1], ga[0], 0]) * math.cos(t) + np.cross(ga, [-ga[1], ga[0], 0]) * math.sin(t))
                              for t in np.linspace(0, 2 * math.pi, 31)], [fp(0.3, 0.45)] * 31), 0.08))  # moulding
    gops.append(("sub", Podomere(gc + ga * fp(0.9, 2.6), gc + ga * 4.4, 0.7, fp(1.2, 0.9), fp(1.15, 0.95), neck=0.7, rim=1.0), 0.05))
    gops.append(("add", Cone(gc - ga * 2.6, gc + ga * 0.2, fp(0.42, 0.55), fp(0.5, 0.65)), 0.25))  # stem
    gops.append(("add", Sphere(gc - ga * 1.2, 0.8), 0.12))  # knop
    gops.append(("add", _Cyl(gc - ga * 2.8, ga, 1.6, fp(0.34, 0.5), 0.15), 0.2))  # foot
    mouth = gc + ga * 4.6
    gops.append(("add", Ellipsoid((mouth[0] + 0.6, mouth[1] - 0.2, H + 0.15), (3.2, 2.2, 0.75), rot_matrix(0, 0, -15)), 0.0))  # pool
    for P in _joint_runs(D, H, seed, (mouth[0] + 0.6, mouth[1] - 0.2), ((6.5, -15.5), (-2.0, -21.4), (1.5, -6.5))):
        m = len(P)
        rs = [0.85 - 0.3 * i / m for i in range(m)]
        rs[-1] = 0.8  # a bead at the end of each run
        gops.append(("add", Tube([np.array([q[0], q[1], H - 0.12]) for q in P[::2]], rs[::2]), 0.25))
    _lantern(gops, (13.6, -9.4, T + 1.65), 118.0)
    d0, d1 = np.array([8.2, -20.0, T + 0.55]), np.array([15.6, -15.4, T + 0.6])  # dagger
    dd = _n(d1 - d0)
    side = np.cross((0, 0, 1.0), dd)
    gops.append(("add", Box(d0 + dd * 2.6, (0.8, 2.7, fp(0.32, 0.55)), 0.12, np.stack([side, dd, np.cross(side, dd)], 1)), 0.0))  # blade
    gops.append(("add", Cone(d0 + dd * 5.2 + side * 1.7, d0 + dd * 5.2 - side * 1.7, fp(0.4, 0.55)), 0.05))  # guard
    gops.append(("add", Cone(d0 + dd * 5.2, d1, 0.55), 0.05))  # grip
    gops.append(("add", Sphere(d1, 0.8), 0.05))  # pommel
    ct = fp(0.32, 0.5)
    for (x_, y_) in ((-16.4, -9.0), (-14.9, -7.6), (-19.0, 3.0), (18.6, 2.0)):
        gops.append(("add", _Cyl(np.array([x_, y_, T + ct]), _n((0.1, 0.06, 1.0)), 1.0, ct, 0.06), 0.03))
    gf = field_from_ops(gops, config.vox(0.11), pad=0.6)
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


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/rug_of_smothering.py",
#  "items": [
#   {"id": "detail:rug_of_smothering", "name": "Rug of Smothering", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/rug_of_smothering.jpg", "hp": 33, "armor_class": 12, "challenge": 2.0, "stat_block": "Rug of Smothering (SRD 5.1)", "engraved": "HP 33",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "environment": ["laboratory", "ruins"],
#     "features": ["animated object", "fringe", "rearing", "woven pattern"],
#     "gear": ["coins", "dagger", "goblet", "lantern"],
#     "immunity": ["poison", "psychic"],
#     "pose": ["rearing"],
#     "race": ["rug of smothering"],
#     "role": ["ambusher"]}}
#  ]}
# ///

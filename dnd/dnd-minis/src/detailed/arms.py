"""Arms and armour kit for the guard detail passes (#41 Town Guard (halberd), #42 Guard Captain).

- `Plate`: a flat 2-D polygon plate (local u, v plane) with a thickness that can taper to a bevelled
  edge: axe blades, spikes, langets, sword blades (a diamond section), crests.
- `halberd`: shaft, langets with rivets, socket collar, axe blade (crescent edge, beard, a pierced
  heart-shaped hole), back spike (fluke) and a four-sided top spike; a butt cap.
- `longsword`: bevelled blade with a fuller, cross-guard with flared quillons, a wrapped grip, a
  wheel pommel.
- `rivet_grid`: rows of rivet heads laid on the field surface over a region.

Conventions: millimetres, Z up.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Prim, Sphere
from detailed.biped import lerp, tube
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import grip_wrap


class Plate(Prim):
    """Polygon (pts, in local u/v coordinates) in the plane through c spanned by u and v (unit,
    orthogonal). Half thickness t/2 in the interior; with `bevel` > 0 it thins to te/2 at the edge over
    the distance `bevel` (a cutting edge). `edge_mask`: per-edge flags, True where the edge is bevelled
    (default all)."""

    def __init__(self, c, u, v, pts, t, te=None, bevel=0.0, edge_mask=None, rr=0.05):
        self.c, self.u, self.v = np.asarray(c, float), _n(u), _n(v)
        self.n = np.cross(self.u, self.v)
        self.p = np.asarray(pts, float)
        self.t, self.te = float(t), float(t if te is None else te)
        self.bevel, self.rr = float(bevel), float(rr)
        m = len(self.p)
        self.mask = np.ones(m, bool) if edge_mask is None else np.asarray(edge_mask, bool)

    def bbox(self):
        corners = [self.c + self.u * a + self.v * b for a, b in self.p]
        lo, hi = np.min(corners, 0), np.max(corners, 0)
        e = 0.5 * self.t + 0.1
        return lo - e, hi + e

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        pu = dx * self.u[0] + dy * self.u[1] + dz * self.u[2]
        pv = dx * self.v[0] + dy * self.v[1] + dz * self.v[2]
        pw = dx * self.n[0] + dy * self.n[1] + dz * self.n[2]
        d2 = np.full(X.shape, 1e3)
        dbev = np.full(X.shape, 1e3)  # distance to the nearest bevelled edge
        inside = np.zeros(X.shape, bool)
        P = self.p
        for i in range(len(P)):
            a, b = P[i], P[(i + 1) % len(P)]
            e = b - a
            wx, wy = pu - a[0], pv - a[1]
            tt = np.clip((wx * e[0] + wy * e[1]) / float(e @ e), 0.0, 1.0)
            qx, qy = wx - e[0] * tt, wy - e[1] * tt
            di = np.sqrt(qx * qx + qy * qy)
            d2 = np.minimum(d2, di)
            if self.mask[i]:
                dbev = np.minimum(dbev, di)
            c1 = pv >= a[1]
            c2 = pv < b[1]
            c3 = e[0] * wy - e[1] * wx > 0
            flip = (c1 & c2 & c3) | (~c1 & ~c2 & ~c3)
            inside ^= flip
        d2 = np.where(inside, -d2, d2)
        half = 0.5 * self.t
        if self.bevel > 0:
            half = np.minimum(half, 0.5 * self.te + (0.5 * self.t - 0.5 * self.te) * np.clip(dbev / self.bevel, 0.0, 1.0))
        dw = np.abs(pw) - half
        rr = self.rr
        q0, q1 = d2 + rr, dw + rr
        return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - rr


def halberd(f, B, ax, blade_dir, length, rs):
    """Halberd standing on its butt at B, shaft along ax for `length`, axe blade toward blade_dir.
    Returns the socket top point."""
    ax = _n(ax)
    bd = _n(np.asarray(blade_dir, float) - ax * (np.asarray(blade_dir, float) @ ax))
    side = np.cross(ax, bd)  # blade face normal
    T = B + ax * length
    rf = config.r_feature
    pts = [B + ax * t for t in np.linspace(0, length, 8)]
    tube(f, pts, rs, k=0.0)
    f.add(Cone(B - ax * 0.05, B + ax * 1.1, rs * 1.25, rs * 1.15), k=0.08)  # iron butt cap
    f.add(Torus(B + ax * 1.15, ax, rs * 1.1, rf(0.2)), k=0.05)
    sock0 = T - ax * 6.0  # socket and langets start here
    t_te = config.fdm_pick(0.5, 1.1)
    t_body = config.fdm_pick(0.85, 1.4)
    # langets: two iron strips down the shaft on the blade-side and back-side faces, riveted
    for sg in (-1, 1):
        lc = lerp(sock0, T, 0.0) - ax * 2.6 + bd * sg * (rs * 0.7)
        pl = Plate(lc, ax, side, [(-3.2, -0.42), (3.2, -0.35), (3.2, 0.35), (-3.2, 0.42)], config.fdm_min(0.36, 1.05), rr=0.08)
        f.add(pl, k=0.04)
        if not config.FDM:
            for z in (-2.4, -0.6, 1.2):
                f.add(Sphere(lc + ax * z + bd * sg * 0.22, 0.2), k=0.03)
    f.add(Cone(sock0 - ax * 0.4, T + ax * 0.2, rs * 1.2, rs * 1.1), k=0.06)  # socket
    for z in (0.0, 5.5):
        f.add(Torus(sock0 + ax * z, ax, rs * 1.22, rf(0.22)), k=0.04)  # collars
    # axe blade: a plate on the blade side, a crescent cutting edge, a beard below
    c = sock0 + ax * 2.6
    ax_u, bd_v = ax, bd
    # sample the crescent on the far edge for a smooth curve
    arc = [(lerp(np.array([3.2, 4.0]), np.array([-3.8, 4.0]), t)[0], 4.0 + 1.75 * math.sin(math.pi * t) ** 0.8)
           for t in np.linspace(0, 1, 9)]
    poly = [(-0.9, 0.3), (3.0, 0.3), (4.2, 2.0), (3.6, 3.6)] + arc[1:-1] + [(-3.8, 4.0), (-2.6, 3.0), (-1.4, 1.5)]
    mask = [False, False, False, True] + [True] * (len(arc) - 2) + [True, False, False]
    f.add(Plate(c, ax_u, bd_v, poly, t_body, te=t_te, bevel=1.4, edge_mask=mask), k=0.08)
    if not config.FDM:  # a pierced heart-shaped hole near the socket, as on period halberds
        hc = c + ax * 0.6 + bd * 2.0
        f.sub(Cone(hc - side * 1.0 + ax * 0.25, hc + side * 1.0 + ax * 0.25, 0.42), k=0.03)
        f.sub(Cone(hc - side * 1.0 - ax * 0.35, hc + side * 1.0 - ax * 0.35, 0.3), k=0.03)
    # back spike (fluke): tapered, curving down
    bp = c + ax * 1.0
    fluke = [(-0.6, -0.2), (0.8, -0.2), (0.4, -2.1), (-0.5, -3.5), (-0.9, -1.9)]
    f.add(Plate(bp, ax_u, bd_v, fluke, t_body, te=t_te, bevel=0.9, edge_mask=[False, True, True, True, False]), k=0.08)
    # top spike: two crossed bevelled plates (a four-sided section), long and tapering
    sp0 = T + ax * 0.1
    spike = [(-0.1, -0.55), (5.5, -0.32), (8.2, 0.0), (5.5, 0.32), (-0.1, 0.55)] if not config.FDM else \
        [(-0.1, -0.6), (5.5, -0.5), (8.0, -0.25), (8.0, 0.25), (5.5, 0.5), (-0.1, 0.6)]
    for nrm in (side, bd):
        vv = np.cross(nrm, ax)
        f.add(Plate(sp0, ax, vv, spike, config.fdm_pick(0.9, 1.3), te=config.fdm_pick(0.5, 1.0), bevel=0.45,
                    edge_mask=[True] * (len(spike) - 1) + [False]), k=0.05)
    f.add(Cone(T - ax * 0.2, T + ax * 0.9, rs * 1.15, rs * 0.75), k=0.06)
    return T


def longsword(f, tip, ax, flat, blade=14.0, grip=3.0, t=None, te=None):
    """Longsword with its point at `tip`, the blade running from the point back along +ax to the guard.
    t, te: optional blade and edge thickness (default: the print target's). Returns (guard centre,
    grip centre, pommel centre)."""
    ax = _n(ax)
    nn = _n(np.asarray(flat, float) - ax * (np.asarray(flat, float) @ ax))
    wd = np.cross(nn, ax)
    g = tip + ax * blade
    hw = config.fdm_pick(0.68, 0.75)
    t = config.fdm_pick(0.66, 1.15) if t is None else t
    te = config.fdm_pick(0.22, 0.75) if te is None else te
    poly = [(0.0, 0.0), (2.6, -hw * 0.75), (blade * 0.5, -hw * 0.88), (blade, -hw), (blade, hw), (blade * 0.5, hw * 0.88), (2.6, hw * 0.75)]
    f.add(Plate(tip, ax, wd, poly, t, te=te, bevel=0.55, edge_mask=[True, True, True, False, True, True, True], rr=0.04), k=0.0)
    if not config.FDM:  # fuller down both faces
        for sg in (-1, 1):
            f.sub(Cone(g - ax * 0.5 + nn * sg * (t * 0.5 + 0.06), g - ax * blade * 0.62 + nn * sg * (t * 0.5 + 0.06), 0.15, 0.1), k=0.04)
    f.add(Box(g + ax * 0.25, (0.8, 0.45, 0.32), 0.14, np.stack([wd, nn, ax], 1)), k=0.05)  # ricasso block
    # cross-guard: a bar with quillons flaring and dipping toward the blade
    rq = config.r_feature(0.33)
    q = [g + ax * 0.55 + wd * x - ax * 0.08 * x * x for x in np.linspace(-2.8, 2.8, 9)]
    tube(f, q, [rq * 1.25] + [rq] * 7 + [rq * 1.25], k=0.05)
    for e in (q[0], q[-1]):
        f.add(Sphere(e, rq * 1.35), k=0.05)
    f.add(Box(g + ax * 0.6, (0.55, 0.42, 0.35), 0.15, np.stack([wd, nn, ax], 1)), k=0.06)  # écusson
    gc = g + ax * (0.9 + grip / 2)
    rg = config.r_haft(0.45)
    f.add(Cone(g + ax * 0.8, g + ax * (0.9 + grip), rg * 1.05, rg * 0.95), k=0.04)
    if not config.FDM:
        grip_wrap(f, gc, ax, grip * 0.9, rg, turns=5, s=1.0)
    pc = g + ax * (1.6 + grip)
    # wheel pommel: a disc with a raised boss on each face
    f.add(Cone(pc - nn * 0.45, pc + nn * 0.45, 0.85), k=0.1)
    f.add(Torus(pc, nn, 0.82, config.r_feature(0.3)), k=0.05)
    for sg in (-1, 1):
        f.add(Sphere(pc + nn * sg * 0.35, 0.42), k=0.08)
    f.add(Cone(g + ax * (0.9 + grip), pc, rg * 0.9, rg * 0.8), k=0.05)
    f.add(Sphere(pc + ax * 0.9, config.r_feature(0.3)), k=0.06)  # peen
    return g, gc, pc


def first_hit(f, o, d, t_max=8.0):
    """First zero crossing of the field walking from o (inside) along d, or None."""
    d = _n(d)
    o = np.asarray(o, float)
    ts = np.arange(0.0, t_max, f.h * 0.5)
    vals = f.sample(o + ts[:, None] * d)
    idx = np.nonzero((vals[:-1] < 0) & (vals[1:] >= 0))[0]
    if len(idx) == 0:
        return None
    i = idx[0]
    t = ts[i] + (ts[i + 1] - ts[i]) * vals[i] / (vals[i] - vals[i + 1])
    return o + t * d


def rivet_grid(f, pts_dirs, r=0.17, t_max=8.0, sink=0.04):
    """Rivet heads at the first surface crossing along each (origin, direction)."""
    n = 0
    for o, d in pts_dirs:
        q = first_hit(f, o, d, t_max=t_max)
        if q is not None:
            f.add(Sphere(q - _n(d) * sink, r), k=0.04)
            n += 1
    return n

"""Garment and surface kit for the Innkeeper (#34), Human Fighter (#20) and Elf Wizard (#21) detail passes.

- `shell_panel`: a garment layer (waistcoat, surcoat, bib) grown `t` out of the current field surface
  inside a region; its borders stand proud of the body by `t`, like the edges of real cloth.
- `strip_along`: a cloth strip (towel, sash, strap) of width w and thickness t laid through surface
  points, its width turned across the path.
- `surface_path`: surface points found by casting rays from a list of (origin, direction) pairs.
- `mail_texture`: riveted-mail relief, staggered rows of rings round an axis (body or limb), on the
  surface voxels inside a region.
- `streak_texture`: directional noise (hair on a forearm, wood grain on a shaft) on the surface voxels
  inside a capsule, stretched along the capsule axis.

Conventions: millimetres, Z up, figures face -Y.
"""
import math

import numpy as np

from detailkit.sdf import Cone, Func
from detailed.biped import grad
from detailed.canine import _n


def _sample(f, X, Y, Z):
    X, Y, Z = np.broadcast_arrays(X, Y, Z)
    P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
    return f.sample(P).reshape(X.shape)


def shell_panel(f, t, region, lo, hi, k=0.06, taper=None):
    """Grow the field by t inside region(X, Y, Z) <= 0 (a signed distance, negative inside).
    taper(X, Y, Z) in [0, 1], if given, scales the thickness (a feathered edge instead of a step)."""
    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        tt = t if taper is None else t * taper(X, Y, Z)
        return np.maximum(_sample(f, X, Y, Z) - tt, region(X, Y, Z))
    f.add(Func(fn, np.asarray(lo, float), np.asarray(hi, float)), k=k)


def surface_path(f, rays, t_max=8.0, out=0.0):
    """[(origin, direction), ...] -> surface points (pushed out by `out` along the field normal)."""
    pts = []
    for o, d in rays:
        q = f.surface_point(np.asarray(o, float), _n(d), t_max=t_max)
        if q is not None:
            pts.append(q + grad(f, q) * out if out else q)
    return pts


def mail_texture(f, where, c, axis, ref, pitch, amp, width=None, band=0.3):
    """Rings of mail on the surface voxels P with where(P) true: rows along `axis` through c, each row
    offset by half a ring; rings are measured in arc length round the axis (seam toward -ref)."""
    idx = np.nonzero(np.abs(f.d) < band)
    P = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    keep = where(P)
    idx = tuple(i[keep] for i in idx)
    P = P[keep]
    if len(P) == 0:
        return 0
    ax = _n(axis)
    u = _n(np.asarray(ref, float) - ax * (np.asarray(ref, float) @ ax))
    v = np.cross(ax, u)
    q = P - np.asarray(c, float)
    z = q @ ax
    x, y = q @ u, q @ v
    r = np.sqrt(x * x + y * y)
    th = np.arctan2(y, x)
    arc = th * np.maximum(r, 0.5)
    rowh = 0.82 * pitch
    row = np.floor(z / rowh)
    du = (arc / pitch + 0.5 * (row % 2)) % 1.0 - 0.5
    dv = (z / rowh) % 1.0 - 0.5
    rho = np.sqrt((du * pitch) ** 2 + (dv * rowh) ** 2)
    r0 = 0.3 * pitch
    w = 0.13 * pitch if width is None else width
    bump = np.exp(-((rho - r0) / w) ** 2)
    f.d[idx] = (f.d[idx] - amp * bump + 0.5 * amp).astype(np.float32)
    return len(P)


def groove_line(f, pts, r=0.07, k=0.03, sink=0.03, max_gap=1.6):
    """Engraved line through surface points."""
    q = [p - grad(f, p) * sink for p in pts]
    for a, b in zip(q[:-1], q[1:]):
        if np.linalg.norm(b - a) < max_gap:
            f.sub(Cone(a, b, r), k=k)


def ridge_line(f, pts, r, k=0.06, max_gap=1.8):
    """Raised bead through surface points."""
    for a, b in zip(pts[:-1], pts[1:]):
        if np.linalg.norm(b - a) < max_gap:
            f.add(Cone(a, b, r), k=k)


def ring_dirs(ax, ref, a0, a1, n):
    """Unit directions perpendicular to ax, from angle a0 to a1 (0 = ref)."""
    ax = _n(ax)
    u = _n(np.asarray(ref, float) - ax * (np.asarray(ref, float) @ ax))
    v = np.cross(ax, u)
    return [math.cos(a) * u + math.sin(a) * v for a in np.linspace(a0, a1, n)]


__all__ = ["shell_panel", "surface_path", "mail_texture", "groove_line", "ridge_line", "ring_dirs"]


def band_panel(f, pts, w, t, k=0.08, square_ends=True):
    """A cloth band (towel, sash tail, strap) of width w grown t out of the current field surface along
    the surface points pts: the shell is kept within w/2 of the polyline, its ends cut square."""
    P0 = np.asarray(pts, float)
    A, B = P0[:-1], P0[1:]
    AB = B - A
    L2 = np.maximum((AB * AB).sum(1), 1e-9)
    d_first = _n(P0[0] - P0[1])
    d_last = _n(P0[-1] - P0[-2])

    def region(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = np.full(X.shape, 1e3)
        for a, ab, l2 in zip(A, AB, L2):
            tt = np.clip(((X - a[0]) * ab[0] + (Y - a[1]) * ab[1] + (Z - a[2]) * ab[2]) / l2, 0.0, 1.0)
            d = np.minimum(d, np.sqrt((X - a[0] - ab[0] * tt) ** 2 + (Y - a[1] - ab[1] * tt) ** 2 + (Z - a[2] - ab[2] * tt) ** 2))
        d = d - 0.5 * w
        if square_ends:
            for p, dn in ((P0[0], d_first), (P0[-1], d_last)):
                d = np.maximum(d, (X - p[0]) * dn[0] + (Y - p[1]) * dn[1] + (Z - p[2]) * dn[2])
        return d

    lo, hi = P0.min(0) - w - t - 0.5, P0.max(0) + w + t + 0.5
    shell_panel(f, t, region, lo, hi, k=k)

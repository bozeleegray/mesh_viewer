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

import numpy as np

from detailkit.sdf import Func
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

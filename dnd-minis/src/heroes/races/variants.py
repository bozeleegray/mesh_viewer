"""Shared feature builders for the human-headed species variants (#1320)."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.biped import lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Torus


def pointed_ear_ops(hero, P, length=1.0, up=0.55, back=0.55, width=0.5):
    """Leaf-pointed ears from the ear root, swept up and back. Returns ops."""
    hs, Rh = hero.hs, hero.Rh
    rf = config.r_feature
    ops = []
    for sx in (-1, 1):
        root = P((sx * 1.92, 0.25, -0.3))
        tip = root + Rh @ np.array([sx * 0.95 * length, back * length, up * length]) * hs
        nr = _n(Rh @ np.array([sx * 0.4, -1.0, 0.1]))
        ops.append(("add", Ellipsoid(lerp(root, tip, 0.4), (width * hs, config.fdm_pick(0.34, 0.5), 0.72 * length * hs), _basis(tip - root, nr)), 0.12))
        ops.append(("add", Cone(lerp(root, tip, 0.5), tip, rf(0.3), rf(0.2)), 0.1))
    return ops


def stitch_seam(f, pts, s=1.0):
    """A sunken seam along surface points with raised cross-stitches every 0.45 mm."""
    rf = config.r_feature
    from detailed.biped import grad
    for a, b in zip(pts[:-1], pts[1:]):
        if np.linalg.norm(b - a) > 1.5:
            continue
        f.sub(Cone(a, b, 0.08), k=0.03)
        d = _n(b - a)
        n_ = grad(f, (a + b) / 2)
        side = _n(np.cross(d, n_))
        L = float(np.linalg.norm(b - a))
        for t in np.arange(0.2, L, 0.45):
            c = a + d * t
            if not config.FDM:
                f.add(Cone(c - side * 0.28 * s, c + side * 0.28 * s, rf(0.07)), k=0.02)


def surface_line(f, origin, dirs, t_max):
    out = []
    for d in dirs:
        q = f.surface_point(origin, d, t_max=t_max)
        if q is not None:
            out.append(q)
    return out


def head_line(f, hero, P, locs, t_max=5.0):
    """Surface points of the head along rays from the head centre toward local points."""
    c = P((0, 0.1, -0.2))
    return surface_line(f, c, [_n(P(q) - c) for q in locs], t_max * hero.hs)

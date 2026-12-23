"""Shared humanoid parts for the Cultist (#59), Orc Warrior (#60) and Bugbear (#61): limbs, hands
gripping a haft, boots and bare feet, flat straps laid on a surface, and surface helpers.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere, frame
from detailed.canine import _basis, _n


def grad(f, p):
    """Outward normal of field f at p (central differences)."""
    p = np.asarray(p, float)
    o = np.eye(3) * f.h
    g = np.array([f.sample([p + o[k]])[0] - f.sample([p - o[k]])[0] for k in range(3)])
    return _n(g) if np.linalg.norm(g) > 1e-9 else np.array([0, -1.0, 0])


def limb_ops(joints, radii, k=0.4, knuckle=1.04):
    """Tapered segments through joints, with a joint sphere at each inner joint."""
    ops = []
    for i in range(len(joints) - 1):
        ops.append(("add", Cone(joints[i], joints[i + 1], radii[i], radii[i + 1]), k))
        if 0 < i + 1 < len(joints) - 1:
            ops.append(("add", Sphere(joints[i + 1], radii[i + 1] * knuckle), k * 0.6))
    return ops


def lerp(a, b, t):
    a, b = np.asarray(a, float), np.asarray(b, float)
    return a + (b - a) * t


def grip_ops(c, axis, out, rh, s=1.0, n_fingers=4, spacing=None):
    """Hand gripping a haft of radius rh at c: fingers wrapped round the haft, back of the hand toward
    `out`, thumb over the fingers. s: hand scale (1.0 is a 3.2 mm long human hand)."""
    c = np.asarray(c, float)
    u, v, w = frame(axis, up=out)
    sp = 0.62 * s if spacing is None else spacing
    rf = config.fdm_pick(0.34 * s, max(0.34 * s, 0.5))
    ops = [("add", Ellipsoid(c + v * (rh + 0.55 * s), np.array([0.95, 0.7, 1.35]) * s, np.stack([u, v, w], 1)), 0.3 * s)]
    z0 = -sp * (n_fingers - 1) / 2
    for kf in range(n_fingers):
        z = z0 + sp * kf
        rr = rh + rf * 0.9
        pts = [c + w * z + rr * (math.cos(a) * v + math.sin(a) * u) for a in np.radians(np.linspace(-30, 250, 7))]
        for a, b in zip(pts[:-1], pts[1:]):
            ops.append(("add", Cone(a, b, rf), 0.1 * s))
    ops.append(("add", Cone(c + v * rh + u * (rh + 0.2 * s) + w * (z0 - 0.3 * s),
                            c - u * (rh + 0.25 * s) + w * (z0 + 0.35 * s), 0.36 * s), 0.15 * s))  # thumb over the fingers
    return ops


def fist_ops(c, fwd, up, s=1.0):
    """Clenched fist, knuckles toward fwd, back of the hand toward up (1.0: human hand)."""
    M = _basis(fwd, up)  # columns: side, up, fwd
    P = lambda q: np.asarray(c, float) + s * (M @ np.asarray(q, float))
    ops = [("add", Ellipsoid(P((0, 0, 0)), np.array([0.95, 0.85, 1.0]) * s, M), 0.2 * s)]
    for k in range(4):
        x = -0.62 + 0.41 * k
        ops.append(("add", Sphere(P((x, 0.3, 0.78)), 0.31 * s), 0.12 * s))
        ops.append(("add", Cone(P((x, 0.2, 0.95)), P((x, -0.45, 0.88)), 0.3 * s), 0.1 * s))
    ops.append(("add", Cone(P((-0.95, -0.1, -0.2)), P((-0.5, -0.65, 0.6)), 0.31 * s), 0.12 * s))
    return ops


def boot_ops(ankle, fwd, s=1.0, ground=None, cuff=True):
    """Boot: foot, toe cap and a shaft rising from the ankle; sole on `ground`. Returns (ops, det)."""
    a = np.asarray(ankle, float)
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.cross(f, (0, 0, 1))
    g = a[2] - 1.5 * s if ground is None else ground
    M = _basis((0, 0, 1), f)
    ops = [("add", Ellipsoid(np.array([*(a[:2] + f[:2] * 0.9 * s), g + 0.85 * s]), np.array([1.15, 2.2, 0.9]) * s, M), 0.5 * s),
           ("add", Ellipsoid(np.array([*(a[:2] + f[:2] * 2.3 * s), g + 0.6 * s]), np.array([1.05, 1.0, 0.62]) * s, M), 0.4 * s),
           ("add", Cone(a + np.array([0, 0, -0.6 * s]), a + np.array([0, 0, 2.6 * s]), 1.15 * s, 1.2 * s), 0.4 * s)]
    det = [("add", Box(np.array([*(a[:2] + f[:2] * 1.1 * s), g + 0.25 * s]), np.array([1.05, 2.3, 0.25]) * s, 0.15 * s, M), 0.15 * s)]  # sole
    if cuff:
        det.append(("add", Cone(a + np.array([0, 0, 2.3 * s]), a + np.array([0, 0, 2.85 * s]), 1.35 * s), 0.12 * s))
    return ops, det


def ring_points(f, center, radius_dirs, z, t_max=15.0, off=0.0):
    """Surface points of f on a horizontal ring at height z around center (x, y), one per direction
    angle in radius_dirs (degrees), offset off along the outward normal."""
    pts = []
    for a in np.radians(radius_dirs):
        d = np.array([math.cos(a), math.sin(a), 0.0])
        p = f.surface_point((center[0], center[1], z), d, t_max=t_max)
        if p is not None:
            pts.append(p + grad(f, p) * off)
    return pts


def rays_points(f, rays, off=0.0, t_max=15.0):
    """Surface points of f for rays [(origin, direction)], offset off along the outward normal."""
    pts = []
    for o, d in rays:
        p = f.surface_point(o, d, t_max=t_max)
        if p is not None:
            pts.append((p + grad(f, p) * off, grad(f, p)))
    return pts


def strap(f, pts_n, width, thick, k=0.08, closed=False, rivets=0, rivet_r=0.28):
    """Flat strap through surface points [(p, n)]: one rounded box per segment, its thickness along the
    surface normal. rivets: number of studs per segment (0 for none)."""
    seq = list(pts_n) + (list(pts_n[:1]) if closed else [])
    thick = config.fdm_min(thick)
    width = config.fdm_min(width, 1.05)
    for (a, na), (b, nb) in zip(seq[:-1], seq[1:]):
        L = float(np.linalg.norm(b - a))
        if L < 1e-6:
            continue
        n = _n(na + nb)
        M = _basis(b - a, n)  # columns: width, normal, length
        emb = 0.8  # the strap reaches this far below the surface, so it never stands off as a thin plate
        f.add(Box((a + b) / 2 + n * (thick * 0.75 - emb) / 2, (width / 2, (thick * 0.75 + emb) / 2, L / 2 + width * 0.35),
                  min(0.2, thick * 0.45), M), k=k)
        for j in range(rivets):
            t = (j + 0.5) / rivets
            f.add(Sphere(lerp(a, b, t) + n * (thick * 0.75), config.r_feature(rivet_r)), k=0.04)


def tube(f, pts, r, k=0.08, op="add"):
    """Tube (round cones) through a polyline of points; r may be a scalar or one radius per point."""
    rs = np.broadcast_to(np.asarray(r, float), (len(pts),))
    for i in range(len(pts) - 1):
        f.apply(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), op, k)


def rope_ops(pts, r, twist=3.2):
    """Two-strand twisted rope along a polyline: two helical strands of spheres of radius r around the
    centre line (pitch `twist` strand diameters). Returns ops."""
    P = np.asarray(pts, float)
    seg = np.linalg.norm(np.diff(P, axis=0), axis=1)
    L = np.r_[0.0, np.cumsum(seg)]
    n = max(4, int(L[-1] / (r * 0.55)))
    ops = []
    for i in range(n + 1):
        t = L[-1] * i / n
        j = min(int(np.searchsorted(L, t, side="right")) - 1, len(P) - 2)
        q = P[j] + (P[j + 1] - P[j]) * ((t - L[j]) / max(seg[j], 1e-9))
        u, v, w = frame(P[j + 1] - P[j])
        a = 2 * math.pi * t / (twist * 2 * r)
        for s in (0.0, math.pi):
            ops.append(("add", Sphere(q + 0.62 * r * (math.cos(a + s) * u + math.sin(a + s) * v), r * 0.78), 0.05))
    return ops

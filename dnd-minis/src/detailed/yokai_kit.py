"""Shared parts of the robed Japanese figures of the second detail pass (tenome, kuchisake_onna, yamauba): a leaning robe
with folds, hanging cloth, bare legs, wind-blown hair, the ground, and the final trim to the base.

Conventions: millimetres, Z up, figures face -Y, z = 0 at the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import bevel_base, heightfield, base_dims
from detailkit.sdf import Ellipsoid, Field, Func, Sphere, smax
from detailed.canine import _n
from detailed.folk import bare_foot_ops
from detailed.rusalka import _limb
from detailed.tengu import Sheet

A = lambda *v: np.asarray(v[0] if len(v) == 1 else v, float)  # noqa: E731


def rod(pts, rs, n=6):
    """Free-standing cord, stem or lock: _limb with its radii kept printable."""
    return _limb(pts, [max(r, config.fdm_pick(0.31, 0.57)) for r in rs], n)


def axes(d, up=(0.31, 0.9, 0.2)):
    """Rotation whose third column is d."""
    d = _n(d)
    u = _n(np.cross(d, up))
    return np.stack([u, np.cross(d, u), d], 1)


def robe(st, n=11, amp=((0, 0.3), (30, 0.1)), rag=0.0, seed=0, twist=0.0):
    """Cloth round a leaning trunk. st: stations (z, cx, cy, rx, ry), rising. n folds of depth amp(z); rag: depth of the torn hem."""
    st = sorted(st)
    z0, z1 = st[0][0], st[-1][0]
    P = [PchipInterpolator([s[0] for s in st], [s[i] for s in st]) for i in (1, 2, 3, 4)]
    az, av = zip(*amp)

    def fn(X, Y, Z):
        z = np.clip(Z, z0, z1)
        cx, cy, rx, ry = (p(z) for p in P)
        x, y = (X - cx) / rx, (Y - cy) / ry
        a = np.arctan2(y, x) + twist * (Z - z0)
        w = np.abs(np.sin(0.5 * n * a + 0.7 * np.sin(2 * a + seed) + 0.25 * np.sin(0.6 * Z + seed)))
        d = (np.sqrt(x * x + y * y) - 1) * np.minimum(rx, ry) + np.interp(z, az, av) * (0.8 - 1.5 * w ** 0.8)
        hem = z0 + rag * (0.5 + 0.5 * np.sin(7 * a + seed) * np.sin(11 * a + 2 * seed))
        return smax(smax(d, hem - Z, 0.25), Z - z1, 0.4) * 0.72
    r = max(max(s[3], s[4]) for s in st) + max(av)
    c = A([[s[1], s[2]] for s in st])
    return Func(fn, (*(c.min(0) - r), z0 - 0.1), (*(c.max(0) + r), z1 + 0.1))


def cloth(top, bot, wave=0.35, n=4, half=None, rag=0.5, seed=0.0, belly=0.0, out=(0, 1, 0), size=12.0):
    """Hanging or flying panel between the polylines top and bot; it waves and billows along `out` and has a torn lower edge."""
    k = np.linspace(0, 1, len(top))
    T, B = PchipInterpolator(k, A(top)), PchipInterpolator(np.linspace(0, 1, len(bot)), A(bot))
    o = _n(out)

    def fn(u, v):
        v = v * (1 - rag * 0.16 * (1 + np.sin(17 * u + seed) * np.sin(7 * u + 2 * seed)))
        p = T(u) * (1 - v)[..., None] + B(u) * v[..., None]
        q = wave * v * np.sin(2 * math.pi * n * u + seed + 1.2 * v) + belly * np.sin(math.pi * v)
        p = p + o * q[..., None]
        return p[..., 0], p[..., 1], p[..., 2]
    return Sheet(fn, half or config.fdm_pick(0.38, 0.58), size)


def on(f, c, d, lift=0.0, reach=9.0):
    """Outermost surface point of the field from c along d."""
    d = _n(d)
    p = f.surface_point(A(c), d, reach)
    return (A(c) if p is None else p) + d * lift


def seam(f, pts, r, k=0.08, lift=0.0, n=6):
    """Cord, hem or lapel laid on the surface through [(centre, direction), ...]."""
    f.add(_limb([on(f, c, d, lift) for c, d in pts], [r] * 2, n), k=k)


def leg(f, hip, kn, an, fwd, ground, s=1.0, thin=1.0):
    """Bare, sinewy leg with a kneecap, shin, calf and toes."""
    d = _n(an - kn)
    back = _n(-A([fwd[0], fwd[1], 0.0]))
    f.add(_limb([hip, (hip + kn) / 2, kn], [1.5 * thin, 1.25 * thin, 0.92 * thin], 7), k=0.4)
    f.add(Ellipsoid(kn - back * 0.3, (0.72 * thin, 0.72 * thin, 0.85 * thin)), k=0.2)
    f.add(_limb([kn, kn * 0.6 + an * 0.4 + back * 0.25, an], [0.88 * thin, 0.95 * thin, 0.56], 7), k=0.2)
    f.add(_limb([kn - back * 0.55 + d * 0.8, an - back * 0.4 - d * 0.6], [0.36, 0.3], 3), k=0.2)  # shin
    body, det = bare_foot_ops(an, fwd, ground, s)
    f.apply_ops(body + ([] if config.FDM else det))
    if config.FDM:
        F = _n(A([fwd[0], fwd[1], 0.0]))
        S = np.cross(F, (0, 0, 1.0))
        for x in (-0.55, 0.1, 0.65):
            p = A([an[0], an[1], ground + 0.5 * s]) + F * 2.4 * s + S * x * s
            f.add(_limb([p, p + F * 1.0 * s], [0.5, 0.48], 3), k=0.1)


def arm(f, sh, el, wr, s=1.0):
    """Bony arm: elbow knob, forearm with two tendons."""
    f.add(_limb([sh, (sh + el) / 2, el], [0.98 * s, 0.82 * s, 0.68 * s], 6), k=0.3)
    f.add(Sphere(el, 0.74 * s), k=0.15)
    f.add(_limb([el, el * 0.65 + wr * 0.35, wr], [0.7 * s, 0.84 * s, 0.52 * s], 6), k=0.15)
    M = axes(wr - el)
    for i in (0, 1):
        o = M[:, 0] * (0.42 if i else -0.42) * s
        f.add(_limb([el * 0.7 + wr * 0.3 + o, wr + o * 0.7], [0.36 * s, 0.3 * s], 3), k=0.12)


def ground(R, style, seed, h=0.0, relief=1.0):
    """Relief of the base top."""
    def fn(X, Y, Z):
        hf = heightfield(style, X[:, :, :1], Y[:, :, :1], seed) * relief + h
        q = np.clip((R - 0.2 - np.sqrt(X * X + Y * Y)) / 0.9, 0, 1)
        return (Z - hf * q) * 0.7
    return Func(fn, (-R, -R, -0.7), (R, R, 1.4 + h))


def lay(f, x, y, lift=0.0, top=9.0):
    """Topmost point of the ground at (x, y)."""
    p = f.surface_point(A(x, y, -0.5), (0, 0, 1.0), top)
    return (A(x, y, 0.2) if p is None else p) + A(0, 0, lift)


def merge(f, g, k=0.08):
    s = (slice(None), slice(None), slice(0, g.d.shape[2]))
    f.d[s] = -smax(-f.d[s], -g.d, k)


def finish(f, diam, tol=0.0):
    """Trim to the base, close voids, join with the bevelled base. tol: how far the mesh of the figure may be simplified (mm)."""
    R, H, R_top = base_dims(diam)
    X, Y, Z = f.grid()
    q = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = smax(f.d, q - (R_top - 0.12 + (R - R_top) * np.clip((Z - 0.4) / 2.0, 0, 1)), 0.12).astype(np.float32)
    f.fill_voids()
    m = f.to_manifold()
    if tol:
        m = m.simplify(tol)
    m = bevel_base(diam) + m.translate((0, 0, H))
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), [(round(p.volume(), 2), tuple(round(v, 1) for v in p.bounding_box())) for p in parts if p.volume() < 300][:8])
        m = max(parts, key=lambda p: p.volume())
    return m.simplify(config.vox(0.006))


def new_field(diam, top, h=0.088):
    R = base_dims(diam)[0]
    return Field((-R, -R, -0.7), (R, R, top), config.vox(h))


def open_end(f, p, d, r, depth=1.1, rag=0.55, seed=0, wall=None):
    """Cuts the rounded end of a cloth tube off at p (torn) and, on resin, hollows its mouth. r: radius of the tube there."""
    d = _n(d)
    M = axes(d)
    wall = wall or config.fdm_pick(0.75, 1.15)
    e = r + 1.6
    pick = config.fdm_pick

    def loc(X, Y, Z):
        q = (X - p[0], Y - p[1], Z - p[2])
        return [M[0, i] * q[0] + M[1, i] * q[1] + M[2, i] * q[2] for i in range(3)]

    def cut(X, Y, Z):
        x, y, z = loc(X, Y, Z)
        a = np.arctan2(y, x)
        edge = rag * pick(1.0, 0.45) * np.sin(5 * a + seed) * np.sin(3 * a + 2 * seed) + pick(0.12, 0.0) * np.sin(13 * a)
        return np.maximum((edge - z) * 0.75, np.maximum(np.sqrt(x * x + y * y) - e, z - r - 2.0))

    def hollow(X, Y, Z):
        x, y, z = loc(X, Y, Z)
        return np.maximum(np.sqrt(x * x + y * y) - (r - wall) + 0.25 * np.clip(-z, 0, 3), -z - depth) * 0.9
    b = e + 1.8
    f.sub(Func(cut, p - b, p + b), k=pick(0.08, 0.3))
    if not config.FDM:
        f.sub(Func(hollow, p - b, p + b), k=0.12)

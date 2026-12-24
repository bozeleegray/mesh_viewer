"""Confectionery kit (#481) for the figures of the candy realm (`candy_*.py`): an original setting, not based on any
board game or candy brand.

- `Cookie`: a flat biscuit cut from a 2-D outline (round strokes, bites taken out of it), bent out of its plane by
  `warp`; `icing` pipes a bead along the outline, `pipe` one along any path on its face.
- `TwistTube`: a rope of n strands twisted along a curve (candy cane, licorice, barley sugar); `twist_pass` cuts the
  same strands into a large body already in a field.
- `coat`: a poured layer (icing, chocolate, caramel) over any primitive, ending in drips.
- `Crystal`: a six-sided sugar crystal with a pointed end. `Marshmallow`: a soft upright cylinder.
- Scenery: `gumdrop`, `corn_ops` (candy corn), `wrapped_ops`, `mint_ops`, `sprinkle_ops`, and `ground_ops`, a pool of
  piped frosting with sprinkles that covers the base.

Conventions: millimetres, Z up, figures face -Y, x > 0 is the figure's left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, Prim, Sphere, field_from_ops, smax, smin
from detailed.canine import FlatCone, _basis, _n
from detailed.human import Blade
from detailed.undead import Tube

UP = np.array([0, 0, 1.0])


def V(*q):
    return np.array(q, float)


# ------------------------------------------------------------------ biscuit
class Cookie(Prim):
    """Flat biscuit in the local x-z plane through c (R: local to world), half thickness t, rounded edges.
    strokes: [((x0, z0), (x1, z1), r0, r1)]; bites: [((x, z), r)]; warp(x, z): offset of the sheet along local y."""

    def __init__(self, c, R, strokes, t=1.5, rr=0.8, k=1.2, bites=(), warp=None, crumb=0.05, seed=0):
        self.c, self.R = np.asarray(c, float), np.asarray(R, float)
        self.st, self.t, self.rr, self.k, self.bites = strokes, t, rr, k, bites
        self.warp = warp or (lambda x, z: 0.0 * x)
        self.crumb, self.n = crumb, Noise3(0.55, seed)
        P = np.array([[p[0] + sx * r, p[1] + sz * r] for a, b, ra, rb in strokes for p, r in ((a, ra), (b, rb))
                      for sx in (-1, 1) for sz in (-1, 1)])
        self.lo2, self.hi2 = P.min(0), P.max(0)
        gx, gz = np.meshgrid(np.linspace(self.lo2[0], self.hi2[0], 25), np.linspace(self.lo2[1], self.hi2[1], 25))
        w = np.asarray(self.warp(gx, gz)) + 0.0 * gx
        self.y0, self.y1 = float(w.min()) - t - 0.7, float(w.max()) + t + 0.7

    def bbox(self):
        C = np.array([self.c + self.R @ V(x, y, z) for x in (self.lo2[0], self.hi2[0]) for y in (self.y0, self.y1)
                      for z in (self.lo2[1], self.hi2[1])])
        return C.min(0) - 0.4, C.max(0) + 0.4

    def local(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        R = self.R
        x, y, z = (R[0, i] * dx + R[1, i] * dy + R[2, i] * dz for i in range(3))
        return x, y - self.warp(x, z), z

    def d2(self, x, z):
        d = None
        for a, b, ra, rb in self.st:
            ux, uz = b[0] - a[0], b[1] - a[1]
            t = np.clip(((x - a[0]) * ux + (z - a[1]) * uz) / (ux * ux + uz * uz + 1e-9), 0, 1)
            v = np.sqrt((x - a[0] - ux * t) ** 2 + (z - a[1] - uz * t) ** 2) - (ra + (rb - ra) * t)
            d = v if d is None else smin(d, v, self.k)
        for (bx, bz), r in self.bites:
            d = smax(d, r - np.sqrt((x - bx) ** 2 + (z - bz) ** 2), 0.15)
        return d

    def __call__(self, X, Y, Z):
        x, y, z = self.local(X, Y, Z)
        a, b = self.d2(x, z) + self.rr, np.abs(y) - self.t + self.rr
        d = np.sqrt(np.maximum(a, 0) ** 2 + np.maximum(b, 0) ** 2) + np.minimum(np.maximum(a, b), 0) - self.rr
        return 0.9 * d + self.crumb * self.n(X, Y, Z)

    def pt(self, x, z, out=0.0, face=-1):
        """World point on the front (face=-1) or back face, `out` above it."""
        w = float(np.asarray(self.warp(np.float64(x), np.float64(z))))
        return self.c + self.R @ V(x, w + face * (self.t + out), z)

    def icing(self, inset=1.0, r=0.36, face=-1):
        """Bead of icing along the outline, `inset` inside it."""
        def fn(X, Y, Z):
            x, y, z = self.local(X, Y, Z)
            return np.sqrt((self.d2(x, z) + inset) ** 2 + (y - face * self.t) ** 2) - r
        return Func(fn, *self.bbox())

    def pipe(self, path, r=0.34, face=-1):
        P = [self.pt(x, z, 0.05, face) for x, z in path]
        return Tube(P, [config.r_feature(r)] * len(P))


# ------------------------------------------------------------------ twisted ropes
def dense(ctrl, step=0.16):
    """Catmull-Rom curve through ctrl resampled to an even step."""
    from detailed.young_dragon import catmull
    Q = catmull(ctrl, 24)
    s = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))]
    u = np.linspace(0, s[-1], max(3, int(s[-1] / step)))
    return np.stack([np.interp(u, s, Q[:, i]) for i in range(3)], 1), u


def frames(P):
    """Tangents and a rotation-minimizing normal pair along P."""
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    n = _n(np.cross(T[0], (0.31, 0.52, 0.8)))
    N = []
    for t in T:
        n = _n(n - t * (n @ t))
        N.append(n)
    N = np.asarray(N)
    return T, N, np.cross(T, N)


def _strand(rel, j, s, T, N, B, n, pitch):
    """|sin| profile of n strands at the offsets rel from the curve samples j. The arc length is carried on past the
    sample along the tangent: with the sample's own, every sample would leave a step in the groove."""
    a = np.arctan2((rel * B[j]).sum(-1), (rel * N[j]).sum(-1))
    return np.abs(np.sin(0.5 * n * (a - 2 * math.pi * (s[j] + (rel * T[j]).sum(-1)) / pitch)))


class TwistTube(Func):
    """Rope of n round strands along the curve through ctrl; radii: one value or one per control point."""

    def __init__(self, ctrl, radii, n=4, amp=0.22, pitch=5.0):
        P, s = dense(ctrl)
        rs = np.broadcast_to(np.asarray(radii, float), (len(ctrl),)) if np.ndim(radii) == 0 else np.asarray(radii, float)
        r = np.interp(np.linspace(0, 1, len(P)), np.linspace(0, 1, len(rs)), rs)
        T, N, B = frames(P)
        tree = cKDTree(P)

        def fn(X, Y, Z):
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            q = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
            d, j = tree.query(q)
            w = _strand(q - P[j], j, s, T, N, B, n, pitch)
            return (d - r[j] - amp * (np.sqrt(w) - 0.6) * np.minimum(1.0, r[j])).reshape(X.shape) * 0.85
        m = r.max() + amp + 0.1
        super().__init__(fn, P.min(0) - m, P.max(0) + m)


def twist_pass(f, P, s, r, n=5, amp=0.5, pitch=14.0, band=1.2, limit=1.35, fade=None):
    """Cut n twisted strands into the body around the spine P (radii r) in the field f. fade: arc length over which
    the strands start at the head."""
    T, N, B = frames(P)
    idx = np.nonzero(np.abs(f.d) < band)
    X = f.lo + f.h * np.stack(idx, 1)
    d, j = cKDTree(P).query(X)
    w = np.clip((limit - d / r[j]) / 0.2, 0, 1)
    if fade:
        w = w * np.clip((s[j] - fade[0]) / (fade[1] - fade[0]), 0, 1)
    v = np.sqrt(_strand(X - P[j], j, s, T, N, B, n, pitch))
    f.d[idx] = (f.d[idx] - w * amp * (v - 0.7) * np.minimum(1, r[j] / r.max() + 0.2)).astype(np.float32)


# ------------------------------------------------------------------ poured layers
def coat(prim, t, z0, drip=1.6, n=9, seed=0, c=(0, 0), z1=None):
    """Layer of thickness t poured over prim: it covers everything above z0 and runs down in n uneven drips of up
    to `drip` mm round the vertical axis through c."""
    rng = np.random.default_rng(seed)
    ph, am = rng.uniform(0, 2 * math.pi, 3), rng.uniform(0.45, 1.0, n)

    def fn(X, Y, Z):
        a = np.arctan2(Y - c[1], X - c[0]) % (2 * math.pi)
        u = a / (2 * math.pi) * n
        i = np.floor(u).astype(int) % n
        w = np.sin(math.pi * (u % 1.0)) ** 2
        z = z0 - drip * (am[i] * w ** 1.5) + 0.12 * np.sin(3 * a + ph[0])
        return smax(prim(X, Y, Z) - t, z - Z, 0.35)
    lo, hi = prim.bbox()
    lo, hi = np.asarray(lo, float) - t - 0.3, np.asarray(hi, float) + t + 0.3
    lo[2] = max(lo[2], z0 - drip - 0.8)
    return Func(fn, lo, hi)


# ------------------------------------------------------------------ pieces
class Crystal(Prim):
    """Six-sided crystal from a along d: radius r, length L, the last `tip` of it a six-sided point."""

    def __init__(self, a, d, r, L, tip=0.35, spin=0.0):
        self.a, self.r, self.L, self.tip = np.asarray(a, float), float(r), float(L), float(tip) * L
        self.M = _basis(d, (0.2, 0.3, 0.9) if abs(_n(d)[2]) < 0.9 else (0.3, 1.0, 0.1))
        self.ang = [spin + i * math.pi / 3 for i in range(6)]

    def bbox(self):
        b = self.a + self.M[:, 2] * self.L
        return np.minimum(self.a, b) - self.r * 1.16, np.maximum(self.a, b) + self.r * 1.16

    def __call__(self, X, Y, Z):
        dx, dy, dz = X - self.a[0], Y - self.a[1], Z - self.a[2]
        x, y, z = (self.M[0, i] * dx + self.M[1, i] * dy + self.M[2, i] * dz for i in range(3))
        h = None
        for t in self.ang:
            v = x * math.cos(t) + y * math.sin(t)
            h = v if h is None else np.maximum(h, v)
        s = self.r / self.tip
        cap = (h - (self.L - z) * s) / math.sqrt(1 + s * s)
        return np.maximum(np.maximum(h - self.r, cap), -z)


class Ring(Prim):
    """Torus of radius R and tube radius r round the axis n through c, for grooves and beads."""

    def __init__(self, c, n, R, r):
        self.c, self.n, self.R, self.r = np.asarray(c, float), _n(n), float(R), float(r)

    def bbox(self):
        return self.c - self.R - self.r, self.c + self.R + self.r

    def __call__(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        a = dx * self.n[0] + dy * self.n[1] + dz * self.n[2]
        q = np.sqrt(np.maximum(dx * dx + dy * dy + dz * dz - a * a, 0))
        return np.sqrt((q - self.R) ** 2 + a * a) - self.r


class Marshmallow(Prim):
    """Soft cylinder: centre c, axis, radius r, half height hh, edge rounding rr, slightly pinched ends."""

    def __init__(self, c, axis, r, hh, rr=None):
        self.c, self.ax, self.r, self.hh = np.asarray(c, float), _n(axis), float(r), float(hh)
        self.rr = 0.55 * min(r, hh) if rr is None else rr

    def bbox(self):
        e = np.sqrt(np.maximum(1 - self.ax ** 2, 0)) * self.r + np.abs(self.ax) * self.hh + 0.1
        return self.c - e, self.c + e

    def __call__(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        a = dx * self.ax[0] + dy * self.ax[1] + dz * self.ax[2]
        rad = np.sqrt(np.maximum(dx * dx + dy * dy + dz * dz - a * a, 0))
        p, q = rad - self.r + self.rr, np.abs(a) - self.hh + self.rr
        return np.sqrt(np.maximum(p, 0) ** 2 + np.maximum(q, 0) ** 2) + np.minimum(np.maximum(p, q), 0) - self.rr


def sugar(prim, seed=0, amp=0.09, cell=0.42):
    """Coarse sugar grains over a primitive."""
    n = Noise3(cell, seed)
    return Displace(prim, lambda X, Y, Z: -amp * np.abs(n(X, Y, Z)) * 1.6 + amp * 0.5, amp * 1.7)


def gumdrop(c, r, h=None, seed=0):
    c = np.asarray(c, float)
    h = 1.5 * r if h is None else h
    return ("add", sugar(Cone(c, c + UP * (h - 0.6 * r), r, 0.62 * r), seed), 0.05)


def corn_ops(a, d, L, r, k=0.06, groove=0.09):
    """Candy corn from the middle of its broad end a along d: a plump tapering kernel, its three colors parted by
    grooves."""
    a, d = np.asarray(a, float), _n(d)
    t = config.r_feature(0.26 * r)
    ops = [("add", Cone(a + d * 0.6 * r, a + d * (L - t), r, t), k)]
    for u in (0.4, 0.7):
        rad = r + (t - r) * (u * L - 0.6 * r) / (L - t - 0.6 * r)
        ops.append(("sub", Ring(a + d * u * L, d, rad * 1.04, groove), 0.06))
    return ops


def wrapped_ops(c, ax, r, seed=0):
    """Wrapped sweet: a round centre and a pleated fan of paper at both ends."""
    c, ax = np.asarray(c, float), _n(ax)
    M = _basis(ax, UP if abs(ax[2]) < 0.9 else (0, 1, 0))
    ops = [("add", Ellipsoid(c, (r, r, 1.15 * r), M), 0.0)]
    for sg in (-1, 1):
        a = c + ax * sg * r * 1.0
        ops.append(("add", Cone(a, a + ax * sg * 0.35 * r, 0.42 * r), 0.1))
        for t in np.linspace(-0.9, 0.9, 5):
            e = a + (ax * sg * math.cos(t) + M[:, 1] * math.sin(t)) * 1.25 * r
            ops.append(("add", Cone(a, e, config.r_feature(0.22 * r), config.r_feature(0.3 * r)), 0.08))
    return ops


class Mint(Func):
    """Round peppermint: disc with a swirl of n raised arms on both faces."""

    def __init__(self, c, nrm, r, t, n=8, twist=1.1, relief=0.16):
        c = np.asarray(c, float)
        M = _basis(nrm, (0, 0, 1) if abs(_n(nrm)[2]) < 0.9 else (0, 1, 0))

        def fn(X, Y, Z):
            dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
            x, y, z = (M[0, i] * dx + M[1, i] * dy + M[2, i] * dz for i in range(3))
            q = np.sqrt(x * x + y * y)
            w = np.clip(1.6 * np.sin(n * (np.arctan2(y, x) + twist * q / r)), -1, 1) * np.clip(q / (0.3 * r), 0, 1)
            p, b = q - r + 0.5 * t, np.abs(z) - 0.5 * t - relief * w * 0.5
            return (np.sqrt(np.maximum(p, 0) ** 2 + np.maximum(b, 0) ** 2) + np.minimum(np.maximum(p, b), 0) - 0.5 * t) * 0.85
        super().__init__(fn, c - r - t, c + r + t)


def cane_ops(ctrl, r=0.78, n=3, pitch=4.2):
    return [("add", TwistTube(ctrl, max(r, config.r_haft(0.5)), n=n, amp=0.2, pitch=pitch), 0.05)]


def stout(ops, r=0.58):
    """FDM build: added rods, claws, blades and ears at least 2 r thick. No change on resin."""
    if not config.FDM:
        return ops
    for op, p, _k in ops:
        if op != "add":
            continue
        if isinstance(p, Tube):
            for c in p.segs:
                c.ra, c.rb = max(c.ra, r), max(c.rb, r)
            p.lo, p.hi = (g([getattr(c, "bbox")()[i] for c in p.segs], 0) for i, g in enumerate((np.min, np.max)))
        elif isinstance(p, Cone):
            p.ra, p.rb = max(p.ra, r), max(p.rb, r)
        elif isinstance(p, Ring):
            p.r = max(p.r, 0.9 * r)
        elif isinstance(p, FlatCone):
            p.t, p.r1 = max(p.t, 2 * r), max(p.r1, r)
        elif isinstance(p, Blade):
            p.t, p.hw = max(p.t, 2 * r), np.maximum(p.hw, r)
    return ops


# ------------------------------------------------------------------ ground
def frosting(H, R_top, seed=0, height=0.6, swirl=1.0):
    """Pool of piped frosting over the base top, with a scalloped edge and spiral ridges."""
    ph = np.random.default_rng(seed).uniform(0, 6.28, 4)

    def fn(X, Y, Z):
        q, a = np.sqrt(X * X + Y * Y), np.arctan2(Y, X)
        edge = R_top - 0.9 + 0.35 * np.sin(7 * a + ph[0]) + 0.3 * np.sin(11 * a + ph[1])
        top = H + height + 0.17 * swirl * np.sin(2.3 * q + a + 0.5 * np.sin(3 * a + ph[2])) + 0.1 * np.sin(0.7 * X + ph[3])
        return smax((Z - top) * 0.85, q - edge, 0.9)
    return ("add", Func(fn, (-R_top, -R_top, H - 1.0), (R_top, R_top, H + height + 0.4)), 0.0)


def sprinkle_ops(H, R_top, n, seed=0, avoid=(), height=0.6):
    """n sprinkles scattered on the frosting, clear of the discs avoid = [(x, y, r)]."""
    rng, ops, tries = np.random.default_rng(seed), [], 0
    pts = []
    while len(ops) < n and tries < 60 * n:
        tries += 1
        q, a = (R_top - 1.9) * math.sqrt(rng.uniform()), rng.uniform(0, 6.283)
        x, y = q * math.cos(a), q * math.sin(a)
        if any((x - u) ** 2 + (y - v) ** 2 < r * r for u, v, r in avoid) or any((x - u) ** 2 + (y - v) ** 2 < 2.0 for u, v in pts):
            continue
        pts.append((x, y))
        t = rng.uniform(0, math.pi)
        d = V(math.cos(t), math.sin(t), 0) * 0.6
        c = V(x, y, H + height + 0.12)
        ops.append(("add", Cone(c - d, c + d, config.r_feature(0.34)), 0.04))
    return ops


def clip_base(f, H, R_top):
    """Cut the field off just inside the base top."""
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)


def assemble(D, seed, bodies, ground, vox=0.1):
    """Base, ground and figure as one solid. bodies: Fields; ground: ops."""
    _, H, R_top = base_dims(D)
    m, _ = textured_base(D, "earth", seed=seed)
    g = field_from_ops(ground, config.vox(vox), pad=0.6)
    for f in [g] + list(bodies):
        clip_base(f, H, R_top)
        m = m + f.to_manifold()
    parts = sorted(m.decompose(), key=lambda q: -q.volume())
    loose = sum(q.volume() for q in parts[1:])
    if loose > 1.0:  # a crumb may go, a floating limb is a mistake in the figure
        raise RuntimeError(f"{len(parts) - 1} loose parts, {loose:.1f} mm3")
    return parts[0]


def figure_field(ops, H, v, pad=0.6, ground=False):
    """Field over the bounding box of the added parts, cut at the base top; ground: reach down to it in any case,
    for parts added later."""
    los, his = zip(*[p.bbox() for op, p, _k in ops if op == "add"])
    lo, hi = np.min(los, 0) - pad, np.max(his, 0) + pad
    lo[2] = H - 0.8 if ground else max(lo[2], H - 0.8)
    f = Field(lo, hi, config.vox(v))
    f.apply_ops(ops)
    return f


def arc(c, r, a0, a1, n=12):
    """Points (x, z) on a circle, angles in degrees."""
    return [(c[0] + r * math.cos(math.radians(a)), c[1] + r * math.sin(math.radians(a))) for a in np.linspace(a0, a1, n)]


def zigzag(a, b, amp, n):
    """Wavy icing line (x, z) from a to b."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = (b - a) / np.linalg.norm(b - a)
    m = np.array([-d[1], d[0]])
    return [tuple(a + (b - a) * t + m * amp * math.sin(t * n * math.pi)) for t in np.linspace(0, 1, 6 * n + 1)]

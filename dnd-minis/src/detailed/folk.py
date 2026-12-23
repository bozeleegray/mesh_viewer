"""Village-folk kit for the NPC detail passes (#47 Village Child, #48 Herbalist, #49 Hunter).

Builds on the clothed human kit (`human.py`: pose frames, two-bone IK, torso / arm / leg skins, head,
fists and open hands). Adds what the villagers need and the bandits did not:

- `Dress`: a solid, closed skirt (dress, tunic, smock) with tubular folds that deepen toward the hem,
  a wavy or ragged hem and a rolled hem bead; `apron_ops` lays a raised panel on its front.
- `Torus`: a ring (spectacle rims, basket rim, belt loops).
- `hair_clumps`: tousled hair as tapered strand clumps that flow away from a crown whorl.
- `bare_foot_ops`: a bare foot with toes, toenail dents, ankle bones and an arch.
- `basket_ops`: a woven basket (over-under weave texture, rolled rim, arched handle).
- `mushroom_ops`, `herb_bundle_ops`: basket contents and dried-herb bundles tied with twine.
- `bow_ops`, `arrow_ops`, `quiver_ops`: a strung shortbow, crude arrows and a quiver of them.
- `rabbit_ops`: a dead rabbit hanging by its hind feet (for a brace on a belt).
- `fur_region_pass`: directional fur clumps limited to a set of capsules (a fur mantle).

Conventions: millimetres, Z up, figures face -Y, x > 0 is the figure's left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Noise3, Prim, Sphere
from detailed.canine import FlatCone, FurRegion, _basis, _n, _tip, capsule_weight
from detailed.membrane import Slab

BIG = 1.0e3


# ------------------------------------------------------------------ primitives
class Dress(Prim):
    """Solid closed skirt round the vertical axis through c: elliptical radius rx/ry at z_top, growing
    by `flare` per mm downward; tubular folds (amp, count) that deepen toward the hem; hem height
    z_bot + hem_amp * wave (+ ragged noise); a rolled hem bead of radius `bead`; optional hollow under
    the hem (`hollow` mm of the skirt's radius is carved out from below up to `hollow_h`)."""

    def __init__(self, c, rx, ry, z_top, z_bot, flare=0.3, folds=(0.25, 10), hem_amp=0.25, bead=0.25,
                 ragged=0.0, seed=0, yaw=0.0, hollow=0.0, hollow_h=0.0, back_bulge=0.0):
        self.c = np.asarray(c, float)
        self.rx, self.ry, self.zt, self.zb = float(rx), float(ry), float(z_top), float(z_bot)
        self.flare, self.folds, self.hem_amp, self.bead = flare, folds, hem_amp, bead
        self.ragged, self.noise = ragged, Noise3(0.9, seed)
        self.yaw, self.hollow, self.hollow_h, self.back_bulge = math.radians(yaw), hollow, hollow_h, back_bulge

    def bbox(self):
        r = max(self.rx, self.ry) + self.flare * (self.zt - self.zb) + self.folds[0] + self.bead + self.back_bulge + 0.5
        return (np.array([self.c[0] - r, self.c[1] - r, self.zb - self.hem_amp - self.ragged - self.bead - 0.2]),
                np.array([self.c[0] + r, self.c[1] + r, self.zt + 0.2]))

    def rc(self, th, depth):
        amp, nf = self.folds
        ramp = np.clip(depth / max(self.zt - self.zb, 1e-6), 0.0, 1.0)
        r0 = 1.0 / np.sqrt((np.sin(th) / self.rx) ** 2 + (np.cos(th) / self.ry) ** 2)
        # tubular folds: rounded crests, narrow valleys (|sin| shaped), deepening with depth
        ripple = (np.abs(np.sin(0.5 * nf * th + 0.35)) - 0.64) * ramp ** 0.7
        back = self.back_bulge * np.clip(-np.cos(th), 0, 1) ** 2 * ramp
        return r0 + self.flare * depth + 2.0 * amp * ripple + back

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X - self.c[0], Y - self.c[1]
        th = np.arctan2(x, -y) - self.yaw
        depth = np.clip(self.zt - Z, 0.0, None)
        rc = self.rc(th, depth)
        r = np.sqrt(x * x + y * y)
        nf = self.folds[1]
        zb = self.zb + self.hem_amp * np.sin(round(nf / 2) * th + 1.3)
        if self.ragged:
            zb = zb + self.ragged * self.noise(np.cos(th) * 3.0, np.sin(th) * 3.0, 0.0 * th)
        d_side = (r - rc) * 0.85
        d = np.maximum(np.maximum(d_side, zb - Z), Z - self.zt)  # flat hem underside, flush with the bead bottom
        # rolled hem bead
        bead = np.sqrt((r - rc + 0.15 * self.bead) ** 2 + (Z - zb - self.bead) ** 2) - self.bead
        d = np.minimum(d, np.maximum(bead, Z - self.zt))
        if self.hollow > 0:
            inner = np.maximum(r - (rc - self.hollow), Z - (zb + self.hollow_h))
            d = np.maximum(d, -inner)
        return d


class Torus(Prim):
    """Ring of major radius R and tube radius r round axis n through c."""

    def __init__(self, c, n, R, r):
        self.c, self.n, self.R, self.r = np.asarray(c, float), _n(n), float(R), float(r)

    def bbox(self):
        e = self.R + self.r
        return self.c - e, self.c + e

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        a = dx * self.n[0] + dy * self.n[1] + dz * self.n[2]
        rr = np.sqrt(np.maximum(dx * dx + dy * dy + dz * dz - a * a, 0.0))
        return np.sqrt((rr - self.R) ** 2 + a * a) - self.r


class Inside(Prim):
    """Restrict prim a to the region where b < 0 (hard intersection); the box is a's."""

    def __init__(self, a, b, k=0.0):
        self.a, self.b, self.k = a, b, k

    def bbox(self):
        return self.a.bbox()

    def __call__(self, X, Y, Z):
        from detailkit.sdf import smax
        return smax(self.a(X, Y, Z), self.b(X, Y, Z), self.k)


def tube_ops(pts, r, k=0.05):
    rs = np.broadcast_to(np.asarray(r, float), (len(pts),))
    return [("add", Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), k) for i in range(len(pts) - 1)]


def bezier(p0, p1, p2, n=8):
    p0, p1, p2 = (np.asarray(p, float) for p in (p0, p1, p2))
    return [(1 - t) ** 2 * p0 + 2 * (1 - t) * t * p1 + t * t * p2 for t in np.linspace(0, 1, n)]


# ------------------------------------------------------------------ clothing
def apron_ops(dress, x_half, z_top, z_bot, front_y, t=0.32, k=0.06):
    """Raised apron panel on the front of a Dress: the dress grown by t, kept inside |x - cx| < x_half,
    in front of the plane y = front_y and between z_bot and z_top (rounded corners)."""
    cx = dress.c[0]

    def fn(X, Y, Z):
        d = dress(X, Y, Z) - t
        box = np.maximum(np.maximum(np.abs(X - cx) - x_half, Y - front_y), np.maximum(Z - z_top, z_bot - Z))
        return np.maximum(d, box)

    lo, hi = dress.bbox()
    return [("add", Func(fn, lo, hi), k)]


# ------------------------------------------------------------------ head
def hair_clumps(P, s, rng, n=46, whorl=(0.35, 0.7, 2.2), fringe=True, length=(1.3, 2.1), r0=0.36, lift=0.25,
                cranium=((0, 0.2, 0.1), (1.95, 2.25, 2.25))):
    """Tousled hair: n tapered strand clumps rooted on the cranium (local head frame, P maps local ->
    world, s = head scale), each flowing away from the crown whorl, falling under gravity and lifting
    at the tip. Returns ops; also a cap ellipsoid under the clumps."""
    cc, cr = np.asarray(cranium[0], float), np.asarray(cranium[1], float)
    W = np.asarray(whorl, float)
    rf = config.r_feature
    ops = [("add", Ellipsoid(P(cc + np.array([0, 0.18, 0.18])), cr * 1.04 * s), 0.25 * s)]
    k = 0
    tries = 0
    while k < n and tries < 20 * n:
        tries += 1
        u = rng.normal(size=3)
        u /= np.linalg.norm(u)
        if u[2] < -0.15:
            continue
        if u[1] < -0.45 and u[2] < 0.55 and not fringe:
            continue
        if u[1] < -0.55 and u[2] < 0.35:  # keep the face clear
            continue
        if abs(u[0]) > 0.82 and u[2] < 0.2:  # leave the ears
            continue
        root = cc + u * cr * 1.0
        dirv = root - W
        nrm = u / cr
        nrm /= np.linalg.norm(nrm)
        dirv = dirv - nrm * (dirv @ nrm)
        if np.linalg.norm(dirv) < 1e-3:
            dirv = np.array([0, 1.0, 0])
        dirv = _n(dirv) + np.array([0, 0, -0.2]) + rng.normal(0, 0.3, 3)
        dirv = dirv - nrm * (dirv @ nrm)
        dirv = _n(dirv)
        L = rng.uniform(*length)
        if u[1] < -0.3 and u[2] < 0.75 and not fringe:
            continue
        if u[1] < -0.3 and u[2] > 0.2:  # fringe: shorter, swept to one side
            L *= 0.75
            dirv = _n(dirv + np.array([0.5, -0.2, -0.3]))
        pts = []
        for j, t in enumerate(np.linspace(0.0, 1.0, 5)):
            q = root + dirv * L * t
            # keep the strand on the scalp, lifting toward the tip
            v = (q - cc) / cr
            q = cc + (q - cc) / max(np.linalg.norm(v), 1e-6) * (1.02 + lift * t ** 2)
            pts.append(P(q))
        rr = [rf(r0 * s * (1 - 0.55 * t)) for t in np.linspace(0, 1, 5)]
        ops += tube_ops(pts, rr, k=config.fdm_pick(0.12 * s, 0.3))
        k += 1
    return ops


def bare_foot_ops(ankle, fwd, ground, s=1.0, toe_spread=1.0):
    """Bare foot: heel, sole with an arch, ball, five toes with nail dents, ankle bones. Returns
    (body, detail) ops."""
    an = np.asarray(ankle, float)
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.cross(f, (0, 0, 1))  # toward the figure's right for a forward foot... sign handled by use
    M = _basis((0, 0, 1), f)  # columns: side, forward, up
    g = float(ground)
    rf = config.r_feature
    body = [("add", Cone(an + np.array([0, 0, 1.3 * s]), an, 0.72 * s, 0.68 * s), 0.25 * s),
            ("add", Ellipsoid(np.array([an[0], an[1], g + 0.62 * s]) - f * 0.2 * s, np.array([0.7, 0.85, 0.62]) * s, M), 0.35 * s),  # heel
            ("add", Ellipsoid(np.array([an[0], an[1], g + 0.55 * s]) + f * 1.25 * s, np.array([0.78, 1.65, 0.5]) * s, M), 0.45 * s),  # sole
            ("add", Ellipsoid(np.array([an[0], an[1], g + 0.5 * s]) + f * 2.3 * s, np.array([0.95, 0.65, 0.45]) * s, M), 0.3 * s)]  # ball
    det = []
    tip0 = np.array([an[0], an[1], g + 0.33 * s]) + f * 2.95 * s
    for i, (x, l, r) in enumerate(((-0.62, 0.62, 0.3), (-0.22, 0.55, 0.24), (0.12, 0.5, 0.22), (0.42, 0.44, 0.2), (0.7, 0.36, 0.19))):
        x *= toe_spread
        a = tip0 + sd * x * s - f * 0.25 * s
        b = a + f * l * s + sd * x * 0.12 * s - np.array([0, 0, 0.05 * s])
        det.append(("add", Cone(a, b, rf(r * s), rf(r * 0.92 * s)), 0.1 * s))
        det.append(("add", Sphere(b, rf(r * 0.95 * s)), 0.06 * s))
        det.append(("sub", Sphere(b + np.array([0, 0, r * s * 0.95]) + f * 0.05 * s, r * 0.42 * s), 0.04 * s))  # nail
    for sg in (-1, 1):  # ankle bones
        det.append(("add", Sphere(an + sd * sg * 0.58 * s + np.array([0, 0, 0.15 * s]), 0.26 * s), 0.18 * s))
    return body, det


def foot_wrap_ops(ankle, fwd, ground, s=1.0, turns=3):
    """Cloth strips wound round a bare foot's instep and ankle (beggar-style wraps)."""
    an = np.asarray(ankle, float)
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    M = _basis((0, 0, 1), f)
    ops = []
    for i in range(turns):
        c = np.array([an[0], an[1], ground + 0.75 * s]) + f * (0.4 + 0.55 * i) * s
        ops.append(("add", Torus(c + np.array([0, 0, 0.1 * s * i]), _n(f + np.array([0, 0, 0.5])), 0.78 * s, config.r_feature(0.18 * s)), 0.08 * s))
    return ops


# ------------------------------------------------------------------ props
def basket_ops(c, axis, side, r_top, r_bot, height, t=0.5, handle=True, seed=0):
    """Woven basket: an open shell from radius r_bot at the bottom to r_top at the rim (height along
    axis from c, the bottom centre), over-under weave texture (vertical stakes and horizontal weavers),
    a rolled rim and an arched handle across the `side` direction. Returns (body ops, rim top centre)."""
    c, ax = np.asarray(c, float), _n(axis)
    M = _basis(ax, side)  # columns: a, b, axis
    t = config.fdm_min(t, 1.05)

    def fn(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        qa = M[0, 0] * dx + M[1, 0] * dy + M[2, 0] * dz
        qb = M[0, 1] * dx + M[1, 1] * dy + M[2, 1] * dz
        qz = M[0, 2] * dx + M[1, 2] * dy + M[2, 2] * dz
        r = np.sqrt(qa * qa + qb * qb)
        th = np.arctan2(qb, qa)
        hz = np.clip(qz / height, 0, 1)
        rw = r_bot + (r_top - r_bot) * hz
        # weave: rows of weavers that pass over and under the stakes (alternating per row)
        row = qz / 0.55
        stake = th * (14 / math.pi)
        par = np.floor(row) + np.floor(stake)
        bump = (np.sin(np.pi * (row % 1.0)) ** 0.6) * (0.5 + 0.5 * np.cos(np.pi * (stake % 1.0) * 2.0 + np.pi * (par % 2)))
        texture = 0.09 * bump - 0.04
        outer = r - rw - texture
        wall = np.maximum(outer, (rw - t) - r)
        floor = np.maximum(r - rw - texture, np.abs(qz - t / 2) - t / 2)
        d = np.minimum(wall, floor)
        return np.maximum(d, np.maximum(-qz, qz - height))

    rmax = max(r_top, r_bot) + 0.4
    e = np.abs(M) @ np.array([rmax, rmax, height])
    mid = c + ax * height / 2
    ops = [("add", Func(fn, mid - e - 0.3, mid + e + 0.3), 0.0)]
    top = c + ax * height
    ops.append(("add", Torus(top, ax, r_top - t * 0.45, config.r_feature(t * 0.62)), 0.1))  # rolled rim
    ops.append(("add", Torus(c + ax * t * 0.6, ax, r_bot - t * 0.3, config.r_feature(t * 0.45)), 0.08))  # foot ring
    if handle:
        hb = M[:, 1]
        pts = []
        for a in np.linspace(0, math.pi, 13):
            pts.append(top + hb * math.cos(a) * (r_top - 0.3) + ax * math.sin(a) * r_top * 1.1)
        ops += tube_ops(pts, config.r_haft(0.4), k=0.08)
        # twisted wrap on the handle
        for i, a in enumerate(np.linspace(0.2, math.pi - 0.2, 11)):
            p = top + hb * math.cos(a) * (r_top - 0.3) + ax * math.sin(a) * r_top * 1.1
            ops.append(("add", Sphere(p + M[:, 0] * 0.22 * (1 if i % 2 else -1), config.r_feature(0.3)), 0.05))
    return ops, top


def mushroom_ops(base, up, s=1.0, cap=0.9, stem=1.0, tilt_side=(1, 0, 0)):
    """Mushroom: a stem with a skirt ring and a domed cap with gills underneath."""
    b, u = np.asarray(base, float), _n(up)
    rf = config.r_feature
    top = b + u * stem * s
    ops = [("add", Cone(b, top, rf(0.32 * s), rf(0.26 * s)), 0.05),
           ("add", Ellipsoid(top + u * 0.12 * s, np.array([cap, cap, max(0.48 * cap, 0.42)]) * s, _basis(u, tilt_side)[:, [0, 1, 2]]), 0.1)]
    ops.append(("sub", Ellipsoid(top - u * 0.32 * s, np.array([cap * 0.62, cap * 0.62, 0.16 * cap]) * s, _basis(u, tilt_side)), 0.05))
    ops.append(("add", Cone(top - u * 0.35 * s, top + u * 0.05 * s, rf(0.26 * s)), 0.05))
    return ops


def herb_bundle_ops(top, down, s=1.0, n=6, length=2.6, seed=0, spread=0.45, leaves=True):
    """Dried-herb bundle hanging from `top` along `down`: stems tied with a twine band, fanning out to
    leafy heads. Returns ops."""
    rng = np.random.default_rng(seed)
    t0, d = np.asarray(top, float), _n(down)
    u = _n(np.cross(d, (0.3, 0.7, 0.2)))
    v = np.cross(d, u)
    rf = config.r_feature
    ops = [("add", Cone(t0 - d * 0.2 * s, t0 + d * 0.55 * s, rf(0.42 * s), rf(0.38 * s)), 0.06)]  # tie
    ops.append(("add", Torus(t0 + d * 0.3 * s, d, 0.38 * s, rf(0.14 * s)), 0.04))  # twine wrap
    for i in range(n):
        a = 2 * math.pi * i / n + rng.uniform(-0.3, 0.3)
        o = (u * math.cos(a) + v * math.sin(a))
        end = t0 + d * length * s * rng.uniform(0.85, 1.05) + o * spread * s
        ops.append(("add", Cone(t0 + d * 0.3 * s + o * 0.15 * s, end, rf(0.17 * s), rf(0.15 * s)), 0.05))
        if leaves:
            ops.append(("add", Ellipsoid(end - d * 0.2 * s, np.array([0.42, 0.3, 0.68]) * s, _basis(d, o)[:, [1, 0, 2]]), 0.08))
            mid = t0 + (end - t0) * 0.6
            ops.append(("add", Ellipsoid(mid + o * 0.25 * s, np.array([0.32, 0.26, 0.5]) * s, _basis(_n(d + o), o)[:, [1, 0, 2]]), 0.08))
    return ops


def arrow_ops(nock, d, length, s=1.0, crude=True, seed=0, head=True, fletch=True):
    """Arrow: shaft, a knapped (crude) or forged head, and two or three ragged vanes."""
    rng = np.random.default_rng(seed)
    nock, d = np.asarray(nock, float), _n(d)
    r = config.r_haft(0.45 * s)
    tipb = nock + d * length
    up = np.array([0, 0, 1.0]) if abs(d[2]) < 0.9 else np.array([1.0, 0, 0])
    side = _n(np.cross(d, up))
    th = config.fdm_pick(0.7, 1.05)
    ops = [("add", Cone(nock, tipb, r), 0.04), ("add", Sphere(nock - d * 0.05, r * 1.12), 0.04)]
    if head:
        w = 0.55 * s * (rng.uniform(0.85, 1.15) if crude else 1.0)
        ops.append(("add", FlatCone(tipb - d * 0.15, tipb + d * 1.3 * s, w, _tip(0.12), th, side=side, rr=0.2), 0.06))
        if crude:  # binding wraps behind the head
            ops.append(("add", Cone(tipb - d * 0.5 * s, tipb, r * 1.25), 0.04))
    if fletch:
        uu = _n(np.cross(side, d))
        for k in range(3):
            a = math.radians(90 + 120 * k) + (rng.uniform(-0.2, 0.2) if crude else 0)
            rad = math.cos(a) * uu + math.sin(a) * side
            p0 = nock + d * 0.45 * s + rad * r * 0.7
            p1 = nock + d * 1.9 * s + rad * r * 0.7
            p2 = nock + d * 0.6 * s + rad * (r + 0.75 * s * (rng.uniform(0.8, 1.1) if crude else 1.0))
            ops.append(("add", Slab(p0, p1, p2, th), 0.04))
    return ops


def bow_ops(grip, up, back, length, s=1.0, draw=0.0, string_to=None):
    """Strung shortbow (self bow with recurved tips): grip centre, limb axis `up`, `back` points from
    the belly toward the string. draw: string pulled back this far at its middle (0 = braced).
    Returns (ops, (top tip, bottom tip, string middle))."""
    G, u = np.asarray(grip, float), _n(up)
    bk = _n(np.asarray(back, float) - u * (np.asarray(back, float) @ u))
    half = length / 2
    rf = config.r_feature
    ops = [("add", Cone(G - u * 1.3 * s, G + u * 1.3 * s, 0.62 * s, 0.62 * s), 0.1)]  # grip
    for i in range(5):  # leather grip wrap
        z = (-1.0 + 0.5 * i) * s
        ops.append(("add", Torus(G + u * z, u, 0.58 * s, rf(0.12 * s)), 0.04))
    tips = []
    for sg in (1, -1):
        pts = []
        for t in np.linspace(0.0, 1.0, 9):
            z = sg * (1.1 * s + (half - 1.1 * s) * t)
            # belly bends away from the string, tips recurve toward it
            off = -1.2 * s * math.sin(math.pi * 0.85 * t) * (1 - t) - 1.0 * s * t ** 2 + 1.6 * s * max(t - 0.82, 0) ** 1.2 * 3
            pts.append(G + u * z + bk * off)
        rr = [config.r_haft(0.62 * s * (1 - 0.4 * t)) for t in np.linspace(0, 1, 9)]
        ops += tube_ops(pts, rr, k=0.1)
        ops.append(("add", Sphere(pts[-1], rf(0.38 * s)), 0.06))  # horn nock
        tips.append(pts[-1])
    mid = G + bk * (0.2 * s + draw) if string_to is None else np.asarray(string_to, float)
    rs = config.fdm_pick(0.34, 0.54)
    for tp in tips:
        ops.append(("add", Cone(tp, mid, rs), 0.04))
    return ops, (tips[0], tips[1], mid)


def quiver_ops(bottom, top, r=1.0, n_arrows=6, s=1.0, seed=0):
    """Leather quiver from `bottom` to `top` (open mouth) with arrows standing in it (nocks and vanes
    showing), stitched seam, rim and bottom bands. Returns ops."""
    rng = np.random.default_rng(seed)
    b, t = np.asarray(bottom, float), np.asarray(top, float)
    qa = _n(t - b)
    qu = _n(np.cross(qa, (0.2, 0.3, 1.0)))
    qv = np.cross(qa, qu)
    ops = [("add", Cone(b, t, r * 0.85, r), 0.0),
           ("add", Sphere(b, r * 0.85), 0.1),
           ("add", Cone(t - qa * 0.35, t + qa * 0.05, r + 0.18), 0.08),  # rim band
           ("add", Cone(b + qa * 0.5, b + qa * 0.85, r * 0.85 + 0.15), 0.08),  # bottom band
           ("sub", Cone(t - qa * 1.2, t + qa * 0.5, r - 0.42), 0.05)]  # open mouth
    for i in range(8):  # stitched seam down the back
        p = b + (t - b) * (0.15 + 0.1 * i) + qv * (r * (0.86 + 0.14 * (0.15 + 0.1 * i)))
        ops.append(("sub", Sphere(p, 0.1 * s), 0.03))
    for k in range(n_arrows):
        ang = 2 * math.pi * k / n_arrows + rng.uniform(-0.3, 0.3)
        off = (qu * math.cos(ang) + qv * math.sin(ang)) * (r - 0.62) * rng.uniform(0.5, 1.0)
        d = _n(qa + off * 0.12 + rng.normal(0, 0.05, 3))
        end = t - qa * 0.8 + off + d * rng.uniform(2.6, 3.6) * s
        ops.append(("add", Cone(t - qa * 1.0 + off, end, config.r_haft(0.45 * s)), 0.05))
        ops += arrow_ops(end, -d, 0.01, s=s, head=False, seed=seed + k)
    return ops


def rabbit_ops(tie, down, face, s=1.0, seed=0):
    """Dead rabbit hanging by its hind feet from `tie`, body along `down`, belly toward `face`:
    hind legs, haunches, body, forelegs dangling, head with eye, nose and ears hanging, scut tail."""
    rng = np.random.default_rng(seed)
    T, d = np.asarray(tie, float), _n(down)
    fc = _n(np.asarray(face, float) - d * (np.asarray(face, float) @ d))
    sd = np.cross(d, fc)
    rf = config.r_feature
    ops = []
    for sg in (-1, 1):  # hind legs from the tie down to the haunches
        foot = T + sd * sg * 0.25 * s
        hock = T + d * 1.0 * s + sd * sg * 0.45 * s + fc * 0.15 * s
        ops.append(("add", Cone(foot - d * 0.25 * s, hock, rf(0.3 * s), rf(0.38 * s)), 0.08))
        ops.append(("add", Ellipsoid(hock + d * 0.7 * s - fc * 0.1 * s, np.array([0.55, 0.7, 0.85]) * s, _basis(d, fc)), 0.2))  # haunch
    body_c = T + d * 2.8 * s
    ops.append(("add", Ellipsoid(body_c, np.array([0.95, 0.85, 1.7]) * s, _basis(d, fc)[:, [1, 0, 2]]), 0.3))
    ops.append(("add", Ellipsoid(T + d * 1.4 * s - fc * 0.55 * s, np.array([0.45, 0.4, 0.45]) * s), 0.15))  # scut tail
    chest = T + d * 4.1 * s
    ops.append(("add", Ellipsoid(chest, np.array([0.75, 0.7, 0.75]) * s), 0.25))
    for sg in (-1, 1):  # forelegs dangling past the head
        a = chest + fc * 0.45 * s + sd * sg * 0.35 * s
        ops.append(("add", Cone(a, a + d * 1.6 * s + fc * 0.25 * s + sd * sg * 0.1 * s, rf(0.34 * s), rf(0.32 * s)), 0.1))
    head = T + d * 5.15 * s + fc * 0.15 * s
    ops.append(("add", Ellipsoid(head, np.array([0.62, 0.68, 0.82]) * s, _basis(d, fc)), 0.25))
    ops.append(("add", Sphere(head + d * 0.75 * s + fc * 0.25 * s, 0.33 * s), 0.15))  # muzzle
    for sg in (-1, 1):
        ops.append(("sub", Sphere(head + sd * sg * 0.55 * s + fc * 0.1 * s + d * 0.05 * s, 0.13 * s), 0.04))  # closed eye
        ep = head - d * 0.3 * s - fc * 0.35 * s + sd * sg * 0.25 * s
        ops.append(("add", FlatCone(ep, ep + d * 2.2 * s - fc * 0.35 * s + sd * sg * 0.12 * s, config.fdm_pick(0.36 * s, 0.55), config.fdm_pick(0.24 * s, 0.46),
                                    config.fdm_pick(0.8, 1.05), side=sd, rr=0.25), 0.12))  # ears hanging down the back
    return ops


def fur_region_pass(f, caps, flow, seed, cell=0.42, stretch=3.2, amp=0.12, band=0.6, quiet=()):
    """Fur clumps (ridged noise grooves) on the field surface near the capsules, fading out elsewhere."""
    reg = FurRegion(caps, flow, cell, stretch, amp, seed)
    idx = np.nonzero(np.abs(f.d) < band)
    P = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    w = capsule_weight(P, caps)
    if quiet:
        w *= 1.0 - capsule_weight(P, quiet)
    sel = w > 1e-3
    vals = np.zeros(len(P))
    vals[sel] = w[sel] * reg.value(P[sel])
    f.d[idx] = (f.d[idx] + vals).astype(np.float32)


def cloth_noise(f, J, seed, amp=0.05, cell=1.4, keep_clear=()):
    """Soft low-frequency undulation of cloth in a band round the surface, faded near (point, radius)
    pairs in keep_clear (face, hands)."""
    idx = np.nonzero(np.abs(f.d) < 0.5)
    Pk = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    nA = Noise3(cell, seed)
    w = np.ones(len(Pk))
    for c, r in keep_clear:
        w *= np.clip((np.linalg.norm(Pk - np.asarray(c, float), axis=1) - r) / 0.8, 0.0, 1.0)
    f.d[idx] = (f.d[idx] + amp * w * nA(Pk[:, 0], Pk[:, 1], Pk[:, 2])).astype(np.float32)

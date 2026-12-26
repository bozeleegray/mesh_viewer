"""Thri-kreen Psion (#1082), Medium, 25 mm base: a four-armed mantis-folk mystic of the deep desert, holding a storm of
thought in a crystal.

- Pose: on backward-hocked legs, the left foot up on a sandstone ledge, each pair of arms at its own task: the upper left
  plants a gythka, the upper right lifts a turning helix of psionic force, the lower two hold a focus crystal at the chest.
- Head: a mantis's triangle with faceted compound eyes, three ocelli, a gem set in the brow, open mandibles, palps and long
  beaded antennae swept back.
- Body: a plated thorax on a wasp waist, a segmented abdomen carried behind, keeled limb plates, spined raptorial forearms.
- Dress: a wound desert scarf with its tail on the wind, a harness strap set with shards, a sash and a fringed loincloth.
- Base: wind-rippled sand, the layered ledge, a cluster of crystals, a half-buried skull.

FDM: thicker antennae, spines, cloth and helix; facets, keels and the finest grooves left out.

No SRD stat block, so the base carries the name only. The sculpt is an original design.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is the left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise2, Sphere, rot_matrix
from detailed.arthro import Podomere, bead_chain
from detailed.assassin import Sheet
from detailed.canine import _basis, _n
from detailed.folk import Torus
from detailed.undead import HardUnion, Tube, skull_ops, spline, strap_ops

META = {"name": "Thri-kreen Psion", "diam": 25.0, "size": "M", "height": 30.0, "color": (150, 132, 92)}
TAGS = {"category": "monster", "race": "thri-kreen", "creature_type": "monstrosity", "role": "psion",
        "weapons": ["gythka"],
        "gear": ["focus crystal", "desert scarf", "harness", "sash", "loincloth"],
        "armor": "none",
        "features": ["four arms", "compound eyes", "mandibles", "antennae", "chitin", "segmented abdomen", "psionic helix",
                     "crystal cluster", "half-buried skull"],
        "pose": "one foot on a ledge, raising a psionic helix, gythka planted, focus crystal at the chest"}
INFO = {}
UP = np.array([0, 0, 1.0])
V = lambda *a: np.array(a, float)  # noqa: E731
LEDGE = 2.6  # top of the sandstone ledge above the base


class Crystal(Func):
    """Six-sided crystal along ax through c: half length L of the prism, radius r, tip pyramids of length tip."""

    def __init__(self, c, ax, r, L, tip, spin=0.0, tip2=None):
        self.c, self.M = np.asarray(c, float), _basis(ax, V(0.3, -1, 0.1))
        self.r, self.L, self.t = float(r), float(L), (float(tip2 if tip2 is not None else tip), float(tip))
        self.sp = spin
        e = np.abs(self.M) @ V(r * 1.2, r * 1.2, L + max(self.t))
        super().__init__(self._d, self.c - e, self.c + e)

    def _d(self, X, Y, Z):
        d = (X - self.c[0], Y - self.c[1], Z - self.c[2])
        x, y, z = (d[0] * self.M[0, i] + d[1] * self.M[1, i] + d[2] * self.M[2, i] for i in range(3))
        side = None
        for i in range(6):
            a = self.sp + i * math.pi / 3
            q = x * math.cos(a) + y * math.sin(a)
            side = q if side is None else np.maximum(side, q)
        out = side - self.r
        for sg, t in ((-1, self.t[0]), (1, self.t[1])):
            n = math.hypot(self.r, t)
            out = np.maximum(out, (side * t + (sg * z - self.L) * self.r - self.r * t) / n)
        return out


def plates(pts, radii, n, lip=0.12, per=9, flat=1.0):
    """Body of n overlapping rings along a spline: each ring flares to its rear edge and steps in under the next."""
    Q = np.array(spline(pts, 40))
    u = np.linspace(0, 1, len(Q))
    ts = np.linspace(0, 1, n * per + 1)
    P = np.stack([np.interp(ts, u, Q[:, i]) for i in range(3)], 1)
    r = np.interp(ts, np.linspace(0, 1, len(radii)), radii)
    saw = (np.arange(len(ts)) % per) / (per - 1)
    return Tube(list(P), list(r * (1 - lip + lip * saw ** 0.7)))


def limb(f, pts, prof, up, k0=0.3, keels=4):
    """Chitin limb: one podomere per segment, a joint ball narrower than the rims between them."""
    fp = config.fdm_pick
    segs = [Podomere(pts[i], pts[i + 1], *prof[i], up=up, flat=0.9, neck=0.8, rim=1.1, keels=fp(keels, 0), keel_amp=0.1)
            for i in range(len(pts) - 1)]
    f.add(segs[0], k=k0)
    f.add(Sphere(pts[0], prof[0][0] * 1.02), k=k0)
    rest = segs[1:] + [Sphere(pts[i], max(0.88 * min(prof[i - 1][2], prof[i][0]), 0.5)) for i in range(1, len(pts) - 1)]
    f.add(HardUnion(rest), k=0.06)


def spines(f, a, b, out, r, ts, ln):
    fp = config.fdm_pick
    ax = _n(b - a)
    for t in ts:
        p = a + (b - a) * t + out * r * 0.7
        f.add(Cone(p, p + _n(out + ax * 0.55) * (ln + 0.3 * r), fp(0.46, 0.66), fp(0.24, 0.56)), k=0.06)


def open_hand(f, w, fw, pn, curl=0.5, s=1.0, spread=0.5):
    """Three long two-jointed fingers and a thumb; w the wrist, fw toward the fingers, pn out of the palm."""
    fp = config.fdm_pick
    fw = _n(fw)
    pn = _n(pn - fw * (pn @ fw))
    sd = np.cross(fw, pn)
    c = w + fw * 0.85 * s
    f.add(Ellipsoid(c, V(0.95, 0.62, 1.15) * s, _basis(fw, pn)), k=0.2)
    dirs = [(j * 0.6, fw * 1.0 + sd * j * spread) for j in (-1, 0, 1)] + [(-0.75, -sd * 1.0 + fw * 0.35)]
    for i, (o, d) in enumerate(dirs):
        d = _n(d)
        a = c + sd * o * s + fw * (0.75 if i < 3 else 0.0) * s
        ln = (1.25 if i < 3 else 0.95) * s
        b = a + _n(d + pn * curl * 0.5) * ln
        e = b + _n(d + pn * curl * 2.2) * ln
        f.add(Tube([a, b], [0.48 * s, fp(0.42, 0.52)]), k=0.1)
        f.add(Tube([b, b + (e - b) * 0.35, e], [fp(0.46, 0.54), fp(0.4, 0.58), fp(0.24, 0.56)]), k=0.03)


def grip_hand(f, c, ax, w, r):
    """Hand closed on a shaft of radius r through c along ax; w is the wrist."""
    fp = config.fdm_pick
    ax = _n(ax)
    o = w - c
    o = _n(o - ax * (o @ ax))
    t = np.cross(ax, o)
    f.add(Tube([w, c + o * (r + 0.55)], [0.72, 0.85]), k=0.2)
    f.add(Ellipsoid(c + o * (r + 0.4), V(0.75, 0.6, 1.35), _basis(ax, o)), k=0.15)
    R = r + fp(0.36, 0.42)
    for j in (-1, 0, 1):
        q = [c + ax * (j * 0.9 - 0.35 * (a - 0.3) / 4) + (o * math.cos(a) + t * math.sin(a)) * R for a in np.radians(np.linspace(20, 235, 14))]
        f.add(Tube(q, list(np.interp(np.linspace(0, 1, 14), [0, 0.25, 0.4, 0.5, 0.62, 1], [0.44, 0.44, 0.52, 0.44, 0.46, 0.26] if not config.FDM else [0.55] * 6))), k=0.03)
    q = [c + ax * 1.5 + (o * math.cos(a) - t * math.sin(a)) * (R + 0.1) + ax * 0.2 for a in np.radians(np.linspace(10, 130, 8))]
    f.add(Tube(q, list(np.linspace(0.52, fp(0.36, 0.56), 8))), k=0.04)


def head(f, C, Rh):
    """Mantis head, its local frame at C facing -y."""
    fp = config.fdm_pick
    P = lambda *q: C + Rh @ V(*q)  # noqa: E731
    f.add(Ellipsoid(P(0, 0.1, 0.75), V(2.0, 1.5, 1.35), Rh), k=0.3)
    f.add(Cone(P(0, -0.25, 0.5), P(0, -1.15, -2.3), 1.6, 0.8), k=0.35)
    f.add(Ellipsoid(P(0, -1.2, -0.7), V(0.8, 0.75, 1.15), Rh @ rot_matrix(-18, 0, 0)), k=0.12)  # frons shield
    f.add(Ellipsoid(P(0, -1.6, -2.15), V(0.72, 0.5, 0.42), Rh), k=0.06)  # labrum
    for sx in (-1, 1):
        f.add(Tube([P(sx * 0.35, -1.3, 0.6), P(sx * 1.05, -1.25, -0.4), P(sx * 0.95, -1.45, -1.5)],
                   [fp(0.34, 0.56), fp(0.3, 0.56), fp(0.26, 0.56)]), k=0.1)  # facial ridge
        c, Re = P(sx * 2.05, -0.35, 1.0), Rh @ rot_matrix(12, sx * 24, 0)
        rad = V(1.28, 1.42, 1.85)
        f.add(Ellipsoid(c - Re @ V(sx * 0.6, -0.25, 0), rad * V(0.85, 0.97, 0.97), Re), k=0.25)  # orbit rim
        n = 150
        i = np.arange(n) + 0.5
        z, a = 1 - 2 * i / n, i * math.pi * (3 - math.sqrt(5))
        tree = cKDTree(np.stack([np.sqrt(1 - z * z) * np.cos(a), np.sqrt(1 - z * z) * np.sin(a), z], 1))
        ell = Ellipsoid(c, rad, Re)

        def eye(X, Y, Z, c=c, Re=Re, ell=ell, tree=tree, rad=rad):
            d = ell(X, Y, Z)
            if config.FDM:
                return d
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            q = (np.stack([X.ravel() - c[0], Y.ravel() - c[1], Z.ravel() - c[2]], 1) @ Re) / rad
            q /= np.linalg.norm(q, axis=1, keepdims=True) + 1e-9
            dd = tree.query(q)[0].reshape(X.shape)
            return d + 0.13 * np.clip(dd / 0.17, 0, 1.3) ** 2
        lo, hi = ell.bbox()
        f.add(Func(eye, lo, hi), k=0.03)
        # mandible, open, with a tooth; palp beside it
        q = spline([P(sx * 0.75, -1.05, -2.0), P(sx * 1.15, -1.75, -2.5), P(sx * 1.1, -2.35, -3.0), P(sx * 0.55, -2.8, -3.25)], 5)
        f.add(Tube(q, list(np.linspace(0.72, fp(0.28, 0.56), len(q)))), k=0.1)
        q = spline([P(sx * 0.6, -0.5, -2.2), P(sx * 0.8, -0.75, -3.0), P(sx * 0.75, -1.3, -3.6)], 3)
        f.add(Tube(q, list(np.linspace(0.45, fp(0.32, 0.56), len(q)))), k=0.1)
        # antenna
        q = spline([P(sx * 0.62, -1.0, 1.6), P(sx * 1.1, -1.5, 3.2), P(sx * 1.9, -0.4, 4.9), P(sx * 2.7, 2.0, 5.5), P(sx * 3.3, 4.6, 4.7)], 4)
        f.add(Sphere(q[0], 0.62), k=0.1)
        f.add(Sphere(q[-1], fp(0.46, 0.53)), k=0.0)
        f.add(bead_chain(q, list(np.linspace(0.5, fp(0.45, 0.52), len(q) - 1))), k=0.05)
        f.add(Sphere(P(sx * 0.42, -0.85, 1.95), fp(0.3, 0.45)), k=0.03)  # ocelli
    f.add(Torus(P(0, -1.42, 0.95), Rh @ _n(V(0, -1, 0.35)), 0.72, fp(0.24, 0.32)), k=0.04)
    f.add(Crystal(P(0, -1.6, 0.95), Rh @ _n(V(0, 0.35, 1)), 0.52, 0.25, 0.65), k=0.0)


def gythka(f, foot, top):
    """Double-bladed polearm; the lower blade is driven into the sand."""
    fp = config.fdm_pick
    ax = _n(top - foot)
    L = np.linalg.norm(top - foot)
    r = fp(0.52, 0.62)
    f.add(Cone(foot, top, r), k=0.0)
    for z in np.arange(4.0, L - 3.5, 0.75):
        if not config.FDM and (z < 11 or z > 23):
            f.add(Torus(foot + ax * z, _n(ax + V(0.25, 0, 0)), r, 0.14), k=0.04)  # cord wrap
    M = _basis(ax, V(0, -1, 0))  # columns: across the blade, blade normal, axis
    for sg, at, ln in ((1, L - 1.6, 6.6), (-1, 3.2, 5.0)):
        c = foot + ax * at

        def blade(X, Y, Z, c=c, sg=sg, ln=ln):
            d = (X - c[0], Y - c[1], Z - c[2])
            x, y, z = (d[0] * M[0, i] + d[1] * M[1, i] + d[2] * M[2, i] for i in range(3))
            z = z * sg
            t = np.clip(z / ln, 0, 1)
            cx = 1.35 * t ** 2 - 0.25 * np.sin(math.pi * t)  # swept to one side
            w = 1.4 * np.minimum(1, 0.62 + 1.3 * t) * np.sqrt(np.clip((1 - t) / 0.55, 0, 1)) + 0.05
            u = np.abs(x - cx) - w
            w = np.maximum(w, 0.5)
            th = fp(0.46, 0.7) * np.clip(1.15 - fp(0.62, 0.4) * np.abs(x - cx) / w, 0.3, 1)
            return np.maximum(np.maximum(u * 0.8, (np.abs(y) - th) * 0.9), np.maximum(-z, z - ln))
        e = 3.2 + ln
        f.add(Func(blade, c - V(3.2, 3.2, 0) - UP * (0.3 if sg > 0 else e - 3), c + V(3.2, 3.2, 0) + UP * (e - 2 if sg > 0 else 0.3)), k=0.06)
        for o in (-0.1, 0.65):
            f.add(Torus(c + ax * sg * -o, ax, r + 0.05, fp(0.34, 0.4)), k=0.05)
    f.add(Sphere(foot + ax * (L - 1.7), 0.85), k=0.1)
    c = foot + ax * (L - 2.6)  # tassels and shards tied below the upper blade
    for a, ln in ((0.3, 3.0), (2.4, 2.4)):
        o = V(math.cos(a), math.sin(a), 0)
        q = [c + o * 0.5, c + o * 0.95 - UP * ln * 0.45, c + o * 0.8 - UP * ln]
        f.add(Tube(q, [0.36, 0.42, 0.55] if not config.FDM else [0.5, 0.52, 0.6]), k=0.08)
        f.add(Crystal(q[-1] - UP * 0.35, UP, 0.52, 0.3, 0.7), k=0.0)


def helix(f, c, h):
    """Psionic force over the palm: a crystal carried by two counter-wound ribbons with shards on them."""
    fp = config.fdm_pick
    f.add(Crystal(c + UP * 3.7, V(0.12, 0.05, 1), 1.12, 1.2, 1.9, spin=0.3), k=0.0)
    f.add(Tube([c - UP * 0.3, c + UP * 1.4], [0.72, 0.62]), k=0.2)
    for j in range(2):
        t = np.linspace(0, 1, 34)
        a = j * math.pi + 2 * math.pi * 0.95 * t
        rr = 0.5 + 1.85 * np.sin(math.pi * t) ** 0.75
        q = [c + V(r * math.cos(x), r * math.sin(x), h * s_) for r, x, s_ in zip(rr, a, t)]
        f.add(Tube(q, list(np.interp(t, [0, 0.5, 1], [0.55, 0.52, fp(0.42, 0.52)]))), k=0.12)
        for i in (12, 22):
            o = _n((q[i] - c) * V(1, 1, 0))
            f.add(Crystal(q[i] + o * 0.3, _n(o * 0.4 + UP), 0.62, 0.3, 0.95), k=0.0)
            f.add(Cone(q[i], V(c[0], c[1], q[i][2]) + o * 0.5, fp(0.42, 0.55)), k=0.1)  # bridge to the crystal


def sand(H, Rw, seed):
    """Wind ripples running across the base, fading out near the ledge."""
    n1, n2 = Noise2(6.0, seed), Noise2(0.7, seed + 1)
    fp = config.fdm_pick

    def fn(X, Y, Z):
        X, Y = np.broadcast_arrays(X, Y)
        w = n1(X, Y)
        ph = (Y * 0.92 + X * 0.38 + 1.5 * w) / 1.75
        t = ph - np.floor(ph)
        rip = np.where(t < 0.68, t / 0.68, (1 - t) / 0.32)
        top = H + 0.1 + 0.42 * rip * rip * (3 - 2 * rip) + 0.22 * w + fp(0.03, 0.0) * n2(X, Y)
        return np.maximum((Z - top) * 0.75, np.sqrt(X * X + Y * Y) - Rw)
    return Func(fn, V(-Rw, -Rw, H - 0.7), V(Rw, Rw, H + 1.2))


def ledge(H, c, seed):
    """Layered sandstone: strata set back unevenly, a few joints down the face."""
    n1 = Noise2(1.9, seed + 7)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X - c[0], Y - c[1]
        a = np.arctan2(y, x)
        z = Z - H
        lay = np.floor(np.clip(z, 0, LEDGE - 0.01) / 0.65)
        r = np.sqrt((x / 1.0) ** 2 + (y / 1.18) ** 2)
        R = 3.75 - 0.26 * lay + 0.2 * np.sin(lay * 2.4) + 0.3 * np.sin(3 * a + lay * 0.7) + 0.22 * np.sin(5 * a + 1.3)
        f_ = z / 0.65 - np.floor(z / 0.65)
        R = R - 0.16 * np.clip(1 - np.minimum(f_, 1 - f_) / 0.2, 0, 1)
        return np.maximum((r - R) * 0.7, z - LEDGE - 0.1 * n1(X, Y))
    return Func(fn, V(c[0] - 4.8, c[1] - 5.4, H - 0.7), V(c[0] + 4.8, c[1] + 5.4, H + LEDGE + 0.3))


def leg(f, H, sx, hip, knee, hock, foot, g):
    fp = config.fdm_pick
    out = V(sx, 0, 0)
    limb(f, [hip, knee, hock, foot], [(1.45, 1.6, 1.0, 0.35), (1.0, 1.08, 0.78, 0.35), (0.76, 0.74, 0.7, 0.4)], up=V(sx, -0.4, 0.2), k0=0.5)
    f.add(Ellipsoid(knee + V(0, -0.35, 0.25), V(0.85, 0.75, 1.05)), k=0.08)  # knee cap
    f.add(Cone(knee + V(0, -0.5, 0.6), knee + V(sx * 0.2, -1.2, 1.75), 0.6, fp(0.28, 0.56)), k=0.08)
    f.add(Cone(hock + V(0, 0.2, 0), hock + V(sx * 0.1, 1.5, 0.75), 0.6, fp(0.28, 0.56)), k=0.1)  # hock spur
    spines(f, knee, hock, _n(V(sx * 0.5, 1, 0.2)), 0.95, fp((0.35, 0.6), (0.45,)), 0.7)
    fd = _n((foot - hock) * V(0.3, 1, 0) + V(sx * 0.25, -0.6, 0))
    sd = np.cross(fd, UP)
    f.add(Ellipsoid(foot + fd * 0.1, V(0.95, 1.0, 0.7), _basis(UP, fd)), k=0.25)
    for a, ln in ((-0.62, 2.3), (0.0, 2.7), (0.62, 2.3), (math.pi, 1.5)):  # three toes forward, one back
        d = fd * math.cos(a) + sd * math.sin(a)
        p = V(foot[0], foot[1], g + 0.55)
        f.add(Tube([p, p + d * ln * 0.5 + UP * 0.3, p + d * ln * 0.78 - UP * 0.05, p + d * ln - UP * 0.4],
                   [0.62, fp(0.58, 0.64), fp(0.5, 0.62), fp(0.26, 0.56)]), k=0.12)
    return out


def loincloth(f, wc, H):
    """Front panel of heavy cloth hanging from the sash, swung to one side, with a border and a fringe."""
    fp = config.fdm_pick
    nu, nv = 60, 120
    u, v = np.meshgrid(np.linspace(-1, 1, nu), np.linspace(0, 1, nv), indexing="ij")
    w = 1.55 + 0.75 * v
    x = u * w - 1.0 * v ** 1.6
    z = wc[2] + 0.1 - 7.6 * v - 0.25 * np.cos(3 * u) * v
    y = wc[1] - 2.35 - 0.9 * np.sin(math.pi * np.clip(v, 0, 1) * 0.6) + 0.35 * u * u + 0.42 * v * np.sin(5.2 * u + 1.5 * v)
    S = np.stack([wc[0] + x, y, z], -1)
    f.add(Sheet(S, fp(0.8, 1.25)), k=0.15)
    n = _n(V(0, -1, 0.1))
    for e in (S[2, 6:], S[-3, 6:], S[2:-2, -14]):
        f.add(Tube(list(e[::5] + n * 0.3), [fp(0.24, 0.4)] * len(e[::5])), k=0.05)
    for i in np.linspace(3, nu - 4, fp(8, 5)).astype(int):
        p = S[i, -1]
        f.add(Tube([p, p - UP * 0.7, p - UP * 1.35 + V(-0.2, 0, 0)], [fp(0.42, 0.6), fp(0.42, 0.6), fp(0.32, 0.56)]), k=0.05)
    c = S[nu // 2, 74]  # sewn sign: an eye, laid on the folds
    on = lambda dx, dz: f.surface_point(V(c[0] + dx, c[1] + 0.8, c[2] + dz), V(0, -1, 0), t_max=2.6)  # noqa: E731
    ring = [on(1.05 * math.cos(a), 0.75 * math.sin(a)) for a in np.linspace(0, 2 * math.pi, 25)]
    if all(q is not None for q in ring):
        f.add(Tube(ring, [fp(0.24, 0.36)] * 25), k=0.04)
    f.add(Sphere(on(0, 0), fp(0.38, 0.46)), k=0.04)


def scarf(f, nb, ax, seed):
    """Loose turns of cloth round the neck and the tail blown back over the right shoulder."""
    fp = config.fdm_pick
    M = _basis(ax, V(0, -1, 0))
    for i, (z, rx, ry, tilt) in enumerate(((-0.55, 2.55, 2.15, 0.35), (0.15, 2.2, 1.95, -0.25), (0.8, 1.8, 1.65, 0.2))):
        q = [nb + M @ V(rx * math.cos(a), ry * math.sin(a) + 0.15, z + tilt * math.sin(a + i) - 0.35 * math.sin(a))
             for a in np.linspace(0, 2 * math.pi, 41)]
        r = [0.68 + 0.09 * math.sin(4 * a + 2 * i) for a in np.linspace(0, 2 * math.pi, 41)]
        f.add(Tube(q, r), k=0.03)
    nu, nv = 40, 130
    v = np.linspace(0, 1, nv)
    mid = np.array(spline([nb + V(-1.6, 1.5, 0.1), nb + V(-2.6, 3.6, 0.5), nb + V(-3.6, 6.0, -0.7), nb + V(-4.0, 8.3, -0.3), nb + V(-5.4, 10.0, -1.5)], 40))
    mid = mid[np.linspace(0, len(mid) - 1, nv).astype(int)]
    wd = 0.75 + 0.85 * np.clip(v * 2.5, 0, 1)
    u = np.linspace(-1, 1, nu)
    S = mid[None] + (u[:, None] * wd)[..., None] * _n(V(0.25, 0.15, 1.0)) + (0.38 * np.sin(4.5 * u[:, None] + 7 * v) * np.clip(3 * v, 0, 1))[..., None] * V(1, 0.3, 0)
    f.add(Sheet(S, fp(0.8, 1.25)), k=0.2)
    for i in np.linspace(3, nu - 4, fp(5, 3)).astype(int):
        d = _n(S[i, -1] - S[i, -12])
        f.add(Tube([S[i, -1], S[i, -1] + d * 1.3 - UP * 0.3], [fp(0.42, 0.6), fp(0.32, 0.56)]), k=0.05)


def build(seed=1082):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp, fdm = config.fdm_pick, config.FDM
    A = lambda x, y, z: V(x, y, H + z)  # noqa: E731
    f = Field((-R - 0.6, -R - 0.6, H - 0.7), (R + 0.6, R + 0.6, H + 39.0), config.vox(fp(0.118, 0.123)))

    # ---- legs, abdomen, waist, thorax
    pel = A(0, 1.2, 13.4)
    leg(f, H, -1, A(-1.7, 1.2, 13.0), A(-3.9, -1.4, 9.4), A(-4.1, 3.0, 5.2), A(-4.5, 0.6, 0.75), H + 0.35)
    leg(f, H, 1, A(1.7, 0.9, 13.0), A(3.7, -3.0, 11.0), A(3.6, -0.2, 6.6), A(3.9, -2.9, LEDGE + 0.6), H + LEDGE)
    f.add(plates([A(0, 1.0, 14.0), A(0, 3.4, 13.4), A(0, 6.0, 11.6), A(0, 7.9, 8.6), A(0.1, 8.5, 5.9)], [1.5, 2.45, 2.75, 2.35, 1.6, 0.75], 7, lip=0.16), k=0.25)
    ab = np.array(spline([A(0, 3.4, 13.4), A(0, 6.0, 11.6), A(0, 7.9, 8.6)], 12))
    for i in range(3, len(ab) - 2, 4):  # studs down the back of the abdomen, spiracles along its sides
        d = _n(ab[i + 1] - ab[i - 1])
        dors = _n(np.cross(V(1, 0, 0), d) * (1 if np.cross(V(1, 0, 0), d)[2] > 0 else -1))
        p = f.surface_point(ab[i], dors, t_max=4)
        f.add(Cone(p - dors * 0.2, p + dors * 0.55 + d * 0.35, fp(0.55, 0.75), fp(0.28, 0.6)), k=0.12)
        for sx in fp((-1, 1), ()):
            o = _n(V(sx, 0, 0) - dors * 0.1)
            p = f.surface_point(ab[i], o, t_max=4)
            f.add(Torus(p, o, 0.36, fp(0.2, 0.3)), k=0.05)
    for sx in (-1, 1):  # cerci
        f.add(Tube([A(sx * 0.35, 8.4, 6.0), A(sx * 0.75, 8.9, 4.9), A(sx * 1.0, 8.9, 3.9)], [fp(0.52, 0.7), fp(0.48, 0.66), fp(0.3, 0.6)]), k=0.1)
    f.add(Ellipsoid(pel, V(2.25, 1.75, 1.55)), k=0.5)
    f.add(plates([A(0, 0.9, 13.8), A(0, 0.35, 16.0), A(0, -0.1, 18.0)], [1.55, 1.6, 2.2], 3, lip=0.1), k=0.2)
    f.add(Ellipsoid(A(0, -0.1, 18.3), V(2.75, 1.95, 1.75)), k=0.25)          # lower thorax: carries the second arms
    f.add(Ellipsoid(A(0, 0.0, 21.0), V(3.3, 2.2, 2.0), rot_matrix(6, 0, 0)), k=0.12)  # upper thorax
    for sx in (-1, 1):  # breastplates, wing-case stubs on the back
        f.add(Ellipsoid(A(sx * 1.3, -1.35, 20.7), V(1.35, 0.95, 1.6), rot_matrix(8, 0, sx * 18)), k=0.05)
        f.add(Ellipsoid(A(sx * 1.05, -1.25, 18.0), V(1.1, 0.85, 1.1), rot_matrix(4, 0, sx * 15)), k=0.05)
        q = V(sx * 1.35, 2.15, 0)
        f.add(Ellipsoid(A(q[0], q[1], 18.6), V(1.25, fp(0.62, 0.85), 3.7), rot_matrix(16, sx * -9, sx * -14)), k=0.06)
        if not fdm:  # veins of the wing cases
            for x0, x1 in ((0.75, 0.9), (1.35, 1.6), (1.95, 2.1)):
                q = [f.surface_point(A(sx * (x0 + (x1 - x0) * t), 1.0, 21.0 - 5.0 * t), V(0, 1, 0), t_max=4) for t in np.linspace(0, 1, 12)]
                q = [a for a in q if a is not None]
                f.sub(Tube(q, [0.13] * len(q)), k=0.06)
        f.add(Ellipsoid(A(sx * 3.35, -0.1, 21.9), V(1.45, 1.6, 1.15), rot_matrix(0, sx * 26, 0)), k=0.07)  # pauldron plate
    nb, C = A(0, -0.4, 22.8), A(0.1, -1.7, 27.6)
    f.add(plates([nb, A(0, -0.55, 24.6), C + V(0, 0.7, -0.3)], [1.35, 1.1, 1.05], 4, lip=0.14), k=0.2)

    # ---- sash, loincloth, harness strap
    wc = A(0, 1.0, 14.2)
    for z, r in ((0.35, 0.5), (-0.4, 0.55)):
        q = []
        for a in np.linspace(0, 2 * math.pi, 41):
            o = V(math.sin(a), -math.cos(a), 0)
            p = f.surface_point(wc + UP * z, o, t_max=2.6)
            q.append(wc + UP * z + o * np.clip(np.linalg.norm(p - wc - UP * z) if p is not None else 2.3, 1.6, 2.5))
        f.add(Tube(q, [fp(r, r + 0.08)] * 41), k=0.08)
    loincloth(f, wc, H)
    c = wc + V(0, -2.35, 0)
    f.add(Ellipsoid(c, V(1.0, 0.62, 0.95)), k=0.06)
    f.add(Crystal(c + V(0, -0.45, 0), UP, 0.55, 0.15, 0.6), k=0.0)
    pts = []
    for t in np.linspace(0, 1, 12):
        o = A(2.4 - 4.5 * t, 0.2, 22.3 - 7.0 * t)
        p = f.surface_point(o * V(0.8, 1, 1), V(0, -1, 0), t_max=5)
        if p is not None:
            pts.append(p + V(0, -0.05, 0))
    f.apply_ops(strap_ops(pts, A(0, 2, 18.5), 1.15, fp(0.7, 1.1), k=0.06))
    for i in (3, 5, 7):
        f.add(Crystal(pts[i] + V(0, -0.5, 0), V(0.35, 0, 1), 0.5, 0.35, 0.55), k=0.03)

    # ---- arms
    su, sl = {s: A(s * 3.5, 0.0, 21.3) for s in (-1, 1)}, {s: A(s * 2.7, -0.4, 17.9) for s in (-1, 1)}
    pr_u = [(1.05, 1.12, 0.78, 0.35), (0.8, 1.02, 0.66, 0.35)]
    pr_l = [(0.9, 0.92, 0.66, 0.35), (0.68, 0.82, 0.58, 0.35)]
    e, w = A(-7.0, 0.4, 20.6), A(-7.9, -2.5, 24.6)  # upper right, raised
    limb(f, [su[-1], e, w], pr_u, up=V(-0.3, 1, 0.3))
    spines(f, e, w, _n(V(-0.7, -0.6, -0.5)), 0.95, fp((0.2, 0.42, 0.64), (0.25, 0.6)), 1.0)
    open_hand(f, w, V(0.05, -0.4, 1.0), V(0.35, -0.6, 0.7), curl=0.35, spread=0.75)
    helix(f, w + V(0.1, -0.9, 2.2), 6.9)
    e = A(7.1, 0.7, 18.7)  # upper left, on the gythka
    foot, top = A(8.0, -5.3, 0.3), A(8.6, -4.6, 31.0)
    g = foot + (top - foot) * ((20.6) / 31.0)
    o = _n((e - g) * V(1, 1, 0.0))
    w = g + o * 1.7 - UP * 0.3
    limb(f, [su[1], e, w], pr_u, up=V(0.3, 1, 0.3))
    spines(f, e, w, _n(V(0.7, -0.1, -0.8)), 0.95, fp((0.2, 0.42, 0.64), (0.25, 0.6)), 1.0)
    gythka(f, foot, top)
    grip_hand(f, g, top - foot, w, fp(0.52, 0.62))
    fc = A(0.0, -6.0, 18.3)  # lower pair and the focus crystal
    for sx in (-1, 1):
        e, w = A(sx * 5.4, -2.2, 14.9), A(sx * 2.55, -5.2, 16.4)
        limb(f, [sl[sx], e, w], pr_l, up=V(sx, 0.3, 0.2))
        spines(f, e, w, _n(V(sx * 0.4, 0.2, -1)), 0.75, fp((0.3, 0.6), (0.45,)), 0.6)
        open_hand(f, w, V(-sx * 0.55, -0.35, 0.8), V(-sx, -0.15, -0.1), curl=0.3, s=0.92, spread=0.45)
    f.add(Crystal(fc, V(0.08, 0.0, 1), 1.35, 1.1, 1.7, spin=0.2), k=0.0)

    # ---- scarf, head
    scarf(f, nb + V(0, 0.0, 0.35), _n(V(0, -0.12, 1)), seed)
    Rh = rot_matrix(4, 0, -14)
    head(f, C, Rh)
    INFO["crown"] = float((C + Rh @ V(0, 0.1, 2.1))[2] - H)

    # ---- ground
    f.add(sand(H, R_top - 0.05, seed), k=0.0)
    f.add(ledge(H, V(3.9, -3.7), seed), k=0.15)
    for (x, y), tl, r, ln in (((-6.6, 6.0), (-0.25, 0.2), 1.15, 3.4), ((-4.7, 7.6), (0.2, 0.3), 0.85, 2.3), ((-8.2, 4.1), (-0.35, -0.2), 0.8, 1.9),
                              ((-7.9, 7.0), (-0.5, 0.45), 0.7, 1.5), ((-5.2, 5.1), (0.35, -0.3), 0.7, 1.3), ((7.6, 5.2), (0.2, 0.2), 0.8, 1.7), ((6.4, 6.5), (-0.3, 0.3), 0.65, 1.0)):
        f.add(Crystal(A(x, y, ln * 0.45), V(tl[0], tl[1], 1), r, ln * 0.6, r * 1.6, spin=x), k=0.05)
    sk = skull_ops(A(-4.6, -7.0, 1.5), rot_matrix(-14, 16, -28), 0.92, jaw_open=4.0, teeth=not fdm)
    f.apply_ops(sk[0] if isinstance(sk, tuple) else sk)
    f.add(Ellipsoid(A(-4.4, -6.1, 0.0), V(3.0, 2.6, 1.0)), k=0.4)  # sand drifted round it

    # ---- clip and join
    X, Y, Zg = f.grid()
    r_ = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, (H - 0.6) - Zg).astype(np.float32)
    f.d = np.maximum(f.d, r_ - (R_top - 0.05) - 0.8 * np.clip((Zg - H - 1.0) / 3.0, 0, 1)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    INFO["voids filled"] = f.fill_voids()
    parts = sorted(f.to_manifold().decompose(), key=lambda q_: -q_.volume())
    INFO["dropped"] = [(round(q_.volume(), 3), [round(x, 1) for x in q_.bounding_box()]) for q_ in parts[1:]]
    print(INFO)
    return bevel_base(D) + parts[0]


def measure_height(m):
    """Crown of the head above the base top (the antennae, the blade and the helix rise above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/thri_kreen_psion.py",
#  "items": [
#   {"id": "detail:thri_kreen_psion", "name": "Thri-kreen Psion", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/thri_kreen_psion.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["desert", "grassland"],
#     "features": ["antennae", "chitin", "compound eyes", "crystal cluster", "four arms", "half-buried skull", "mandibles", "psionic helix", "segmented abdomen"],
#     "gear": ["desert scarf", "focus crystal", "harness", "loincloth", "sash"],
#     "pose": ["one foot on a ledge, raising a psionic helix, gythka planted, focus crystal at the chest"],
#     "race": ["thri-kreen"],
#     "role": ["psion"],
#     "weapons": ["gythka"]}}
#  ]}
# ///

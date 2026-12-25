"""Vodyanoy, Medium, 25 mm base: the old man of the water from Slavic folklore, enthroned on a sunken log in his
mill-pond, one webbed palm pressing down the upturned pot in which he keeps a drowned soul.

Detail pass: sculpted from scratch, no longer the human kit with tubes for hair.
- Body: fat and sagging: a belly hanging over a rope belt, heavy breasts, hunched shoulders, frog's thighs and calves
  in trousers rolled at the knee, long webbed feet awash (`_web`).
- Head: a frog's: broad and flat, a wide down-turned mouth with rolled lips, bulging eyes under heavy lids with slit
  pupils, a swollen throat, warts; a long curved clay pipe.
- Beard, moustache and hair: overlapping locks of waterweed that run over whatever is under them (`_drape`), some with
  bladders; a water-lily behind the ear.
- Coat: a cloth shell offset from the body, open over the belly, with sleeves, turned cuffs, a rolled edge, buttons,
  folds and a ragged hem. Water always drips from its left skirt; that is how he is known when he walks on land.

Base: one height field of rippled water and mud bank; the log with bark, end rings and a frog; a catfish, his mount,
surfacing between his feet; lily pads, reedmace, two more soul pots and part of a wrecked mill-wheel.

Folklore spirit (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import label

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise2, Noise3, Sphere, rot_matrix, smax, smin
from detailed.canine import _basis, _n, _smoothstep
from detailed.nemean_lion import _limb
from detailed.undead import Tube

META = {"name": "Vodyanoy", "diam": 25.0, "size": "M", "height": 18.1, "color": (96, 116, 90)}
TAGS = {"category": "monster", "race": "vodyanoy", "creature_type": "fey", "role": "lure",
        "weapons": ["drowning grasp"], "gear": ["coat", "pipe", "soul pots"], "armor": "none",
        "features": ["frog face", "weed beard", "webbed hands", "webbed feet", "warts", "catfish", "mill-wheel"],
        "pose": "seated on a sunken log, a hand on a soul pot"}
HEAD_TOP = None
WATER = 1.0  # pond level above the base top
LOG = (np.array([-9.5, 3.3, 1.7]), np.array([9.3, 2.0, 2.1]), 2.15)  # ends (above the base top), radius


def _web(c, M, L, n=4, spread=0.75, web=0.3, bone=0.42, heel=0.7, curl=0.0, under=0.35):
    """A webbed hand or foot. c: heel; M columns: forward, side, normal; fingers fanned over +-spread radians, the
    sheet bending down by curl * r^2. Finger bones stand on a web whose edge is scalloped between them."""
    web, bone, under = config.fdm_pick(web, web + 0.2), config.fdm_pick(bone, bone + 0.1), config.fdm_pick(under, under + 0.2)
    th = np.linspace(-spread, spread, n)
    ln = L * (1.0 - 0.14 * np.abs(np.linspace(-1, 1, n)) ** 1.5)
    wd = 0.085 * L + 0.1

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        u, v, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        r, t = np.sqrt(u * u + v * v) + 1e-6, np.arctan2(v, u)
        ridge, edge = 0.0, 0.74 * L
        for ti, li in zip(th, ln):
            off = r * np.abs(np.sin(np.clip(t - ti, -1.5, 1.5)))
            knuckle = 1 + 0.35 * np.exp(-((r / li - 0.5) / 0.08) ** 2) + 0.35 * np.exp(-((r / li - 0.93) / 0.08) ** 2)
            ridge = np.maximum(ridge, np.exp(-(off / wd) ** 2) * bone * knuckle)
            edge = np.maximum(edge, 0.74 * L + (li - 0.74 * L) * np.exp(-(off / (1.5 * wd)) ** 2))
        h = w + curl * r * r
        side = np.where(np.abs(t) > spread, r * np.sin(np.clip(np.abs(t) - spread, 0, 1.57)) - wd, -wd)
        side = np.where(np.abs(t) > spread + 1.57, r - wd, side)
        top = h - web - ridge - heel * np.exp(-(r / (0.36 * L)) ** 2)
        return smax(smax(smax(top, r - edge, 0.25), side, 0.2), -h - under, 0.2) * 0.7
    e = L + 0.8
    return Func(fn, c - e, c + e)


def _drape(f, p, d, ln, lift, sag=0.35, n=9, wave=0.0, phase=0.0):
    """Points of a strand of length ln from p along d, falling under its weight and lying on the surface of field f."""
    p, d = np.asarray(p, float), _n(d)
    side = _n(np.cross(d, (0.03, 0.02, 1.0)))
    pts, st, e = [p], ln / n, 0.12
    for i in range(n):
        d = _n(d + np.array([0, 0, -sag]) + side * wave * math.cos(phase + 1.5 * i))
        q = pts[-1] + d * st
        for _ in range(4):
            v = float(f.sample(q[None])[0])
            if v >= lift:
                break
            g = np.array([np.diff(np.clip(f.sample(np.array([q - a, q + a])), -3, 3))[0] for a in np.eye(3) * e])
            if np.linalg.norm(g) < 1e-6:
                break
            q = q + _n(g) * min(lift - v, 0.6)
        d = _n(q - pts[-1])
        pts.append(q)
    return pts


def _strand(pts, r, tip):
    """A weed lock: full in the middle, pointed at the end."""
    Q = [pts[0]] + pts[1:]
    q = np.linspace(0, 1, len(Q))
    return _limb(Q, list(tip + (r - tip) * np.clip(1.15 * (1 - q ** 2.2), 0, 1)), 3)


class _Land:
    """Water, ripples and mud bank as one height field above the base top."""

    def __init__(self, R_top, seed):
        self.R = R_top - 0.25
        self.n1, self.n2, self.n3 = Noise2(3.0, seed), Noise2(0.9, seed + 1), Noise2(2.0, seed + 2)

    def top(self, x, y):
        r = np.sqrt(x * x + y * y)
        w = WATER + 0.04 * self.n3(x, 2.2 * y)
        for cx, cy, a, k, m in ((4.4, -5.6, 0.12, 1.15, 2.6), (-4.4, -5.6, 0.12, 1.15, 2.6), (0.2, -8.0, 0.1, 1.0, 2.2), (4.9, 5.4, 0.1, 0.9, 1.6)):
            s = np.sqrt((x - cx) ** 2 + (y - cy) ** 2)
            w = w + a * np.cos(2 * np.pi * s / k) * np.exp(-s / m)
        q = y - 6.6 + 0.02 * x * x + 0.9 * self.n1(x, y) + 0.12 * x  # the bank rises behind him, highest on his right
        bank = _smoothstep(-0.4, 1.6, q) * (0.75 + 0.22 * self.n1(x + 5, y) + 0.13 * self.n2(x, y))
        e = _smoothstep(self.R + 0.1, self.R - 1.5, r) ** 0.7
        return (w + bank + 0.3) * e - 0.3

    def at(self, x, y):
        return float(self.top(np.array([float(x)]), np.array([float(y)]))[0])


def _log(H, seed):
    """Sunken trunk: furrowed bark, sawn ends with growth rings."""
    a, b, R0 = LOG[0] + (0, 0, H), LOG[1] + (0, 0, H), LOG[2]
    M, L = _basis(b - a, (0, 0, 1)), float(np.linalg.norm(b - a))
    n3 = Noise3(1.0, seed)

    def fn(X, Y, Z):
        d = [X - a[0], Y - a[1], Z - a[2]]
        u, v, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        r, t = np.sqrt(u * u + v * v), np.arctan2(v, u)
        wob = n3(1.3 * u, 1.3 * v, 0.45 * w)
        furrow = np.abs(np.sin(5 * t + 1.3 * wob + 0.25 * np.sin(1.1 * w)))
        plate = np.abs(np.sin(1.5 * w + 1.6 * np.sin(4 * t) + 1.2 * wob))
        bark = config.fdm_pick(0.28, 0.22) * _smoothstep(0.75, 0.0, furrow) + 0.13 * _smoothstep(0.45, 0.0, plate)
        knot = 0.45 * np.exp(-(((w - 13.9) / 0.9) ** 2 + ((t - 0.6) / 0.35) ** 2))
        ring = 0.08 * np.cos(2 * np.pi * r / 0.52 + 0.6 * wob) * _smoothstep(R0 - 0.2, R0 - 0.5, r)
        crack = 0.25 * _smoothstep(0.3, 0.0, np.abs(r * np.sin(t - 0.9))) * _smoothstep(-0.1, 0.3, r * np.cos(t - 0.9))
        end = np.maximum(-w, w - L) + ring + crack - 0.08 * _smoothstep(R0 - 0.5, R0 - 0.2, r)
        return smax(r - R0 - 0.12 * wob + bark - knot, end, 0.35) * 0.75
    e = R0 + 0.8
    return Func(fn, np.minimum(a, b) - e, np.maximum(a, b) + e)


def _pot(c, M, s=1.0, r=1.62, h=2.7):
    """An upturned glazed pot: c the centre of its mouth, M[:, 2] toward its foot."""
    wall = 0.25 * s

    def fn(X, Y, Z):
        d = [(X - c[0]) / s, (Y - c[1]) / s, (Z - c[2]) / s]
        u, v, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        q, t = np.sqrt(u * u + v * v), np.arctan2(v, u)
        prof = r * (0.9 + 0.14 * np.sin(np.pi * np.clip(w / h, 0, 1) ** 0.8) - 0.4 * _smoothstep(0.55 * h, h, w))
        prof = prof + 0.2 * np.exp(-((w - 0.18) / 0.2) ** 2) - 0.1 * np.exp(-((w - 0.62) / 0.14) ** 2)  # lip and neck
        prof = prof + 0.09 * np.abs(np.cos(4 * t)) * np.exp(-((w - 1.35) / 0.28) ** 2) + 0.07 * np.exp(-((w - 1.85) / 0.1) ** 2)
        foot = 0.16 * np.exp(-((q - 0.72 * r * 0.72) / 0.16) ** 2)
        return smax(q - prof, np.maximum(w - h - foot, -w - wall), 0.18) * 0.8 * s
    e = (h + r) * s
    return Func(fn, c - e, c + e)


def _wheel(H):
    """Part of a wrecked undershot mill-wheel standing in the mud: the rim, spokes and paddle boards."""
    c, nr = np.array([4.3, 8.1, H + 1.5]), _n(np.array([0.46, 0.88, 0.05]))
    M = _basis(nr, (0, 0, 1))
    R0, t = 4.1, config.fdm_pick(0.4, 0.56)
    ops = []

    def rim(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        u, v, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        r, a = np.sqrt(u * u + v * v), np.arctan2(v, u)
        a = np.where(a < -1.5, a + 2 * np.pi, a)
        grain = 0.04 * np.sin(2 * np.pi * r / 0.42 + 0.6 * np.sin(5 * a))
        side = np.abs(w) - 1.12
        groove = 0.22 * _smoothstep(0.42, 0.18, np.abs(w))  # two felloes bolted face to face
        ring = np.maximum(np.abs(r - R0) - 0.58, side)
        brk = (a - 2.2 + 0.05 * np.sin(4 * r + 1.5 * w)) * r * 0.8  # snapped short of the far end
        joint = 0.12 * _smoothstep(0.09, 0.0, np.abs(((a / 0.785) % 1.0) - 0.5) * 0.785 * r)
        return smax(ring + joint + grain + groove, np.where(a > 0, brk, -1.0), 0.25) * 0.8
    ops.append(("add", Func(rim, c - 5.2, c + 5.2), 0.0))
    for a in (0.42, 1.18, 1.92):
        d = M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a)
        ops.append(("add", Box(c + d * 2.1, (1.0, config.fdm_pick(0.4, 0.56), 2.05), 0.08, _basis(d, M[:, 0] * -math.sin(a) + M[:, 1] * math.cos(a))), 0.04))
        ops.append(("add", Box(c + d * (R0 + 0.35), (1.3, t, 0.95), 0.08, _basis(d, M[:, 0] * -math.sin(a) + M[:, 1] * math.cos(a))), 0.04))
        for s in (-1, 1):
            ops.append(("add", Sphere(c + d * R0 + nr * s * 1.08, 0.24), 0.04))
    ops.append(("add", Cone(c - nr * 1.25, c + nr * 1.25, 1.05, 1.05), 0.05))
    ops.append(("sub", Cone(c + nr * 1.2, c + nr * 2.6, 0.42, 0.42), 0.05))
    return ops


def _catfish(g, H):
    """Broad flat head, barbels and dorsal fin breaking the surface."""
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = lambda q: P(q[0], q[1], q[2])  # noqa: E731
    rf = config.r_feature
    g.add(_limb([P(-0.5, -4.4, 0.2), P(-0.3, -5.8, 0.95), P(0.1, -7.4, 1.1), P(0.3, -8.6, 1.1)], [0.8, 1.15, 1.3, 1.1], 4), k=0.1)
    g.add(Ellipsoid(P(0.3, -8.7, 1.25), (1.6, 1.5, 0.78), rot_matrix(9, 0, 5)), k=0.4)
    g.sub(Tube([f((-1.3, -8.9, 1.12)), f((-0.75, -9.85, 1.12)), f((0.45, -10.35, 1.18)), f((1.4, -9.75, 1.12)), f((1.8, -8.75, 1.12))], [0.15] * 5), k=0.12)
    for sx in (-1, 1):
        g.add(Sphere(P(0.32 + sx * 0.95, -9.05, 1.86), 0.3), k=0.08)
        g.sub(Sphere(P(0.32 + sx * 1.05, -9.2, 2.1), 0.1), k=0.04)
        g.add(_limb([P(0.3 + sx * 1.1, -9.6, 1.45), P(0.3 + sx * 1.9, -9.6, 1.65), P(0.3 + sx * 2.7, -9.0, 1.35), P(0.3 + sx * 3.0, -8.3, 1.1)], [0.3, rf(0.3), rf(0.3), rf(0.3)], 4), k=0.1)
        g.add(Ellipsoid(P(sx * 1.55 - 0.1, -6.9, 1.1), (0.95, 0.5, 0.3), rot_matrix(0, sx * 12, sx * 30)), k=0.12)
    for i in range(4):  # dorsal fin
        g.add(_limb([P(-0.28, -5.5 - 0.36 * i, 1.7), P(-0.3, -5.1 - 0.36 * i, 2.9 - 0.12 * (i - 2) ** 2)], [0.34, rf(0.3)], 2), k=0.16)


def _scene(g, H, R_top, seed):
    rng = np.random.default_rng(seed)
    land = _Land(R_top, seed)
    rh = config.r_haft
    g.add(Func(lambda X, Y, Z: (Z - H - land.top(X, Y)) * 0.85, (-R_top, -R_top, H - 0.7), (R_top, R_top, H + 3.5)))
    P = lambda x, y, z=0.0: np.array([x, y, H + land.at(x, y) + z], float)  # noqa: E731
    g.add(_log(H, seed + 3), k=0.15)
    g.add(_limb([(8.0, 0.9, H + 2.6), (8.5, -0.5, H + 3.3), (8.7, -1.3, H + 4.4)], [0.75, 0.6, 0.45], 4), k=0.3)  # branch stub
    for op, p, k in _wheel(H):
        g.apply(p, op, k)
    _catfish(g, H)
    for x, y, s in ((-9.0, 5.8, 0.8), (-1.2, 10.0, 0.9), (0.2, 10.4, 0.6), (9.6, 4.6, 0.7), (-9.8, -2.4, 0.75), (-10.2, -1.2, 0.5), (10.1, -1.7, 0.6)):
        g.add(Ellipsoid(P(x, y, 0.05), np.array([1.0, 0.8, 0.6]) * s, rot_matrix(*rng.uniform(-15, 15, 2), rng.uniform(0, 180))), k=0.15)
    # reedmace on the bank
    for x, y, top, lean in ((-6.0, 8.2, 11.0, -0.5), (-7.4, 7.1, 8.8, -1.0), (-4.6, 9.2, 8.2, 0.4)):
        c = P(x, y, -0.2)
        tip = c + (lean, 0.3, top)
        mid = (c + tip) / 2 + (0.25 * lean, 0, 0)
        g.add(_limb([c, mid, tip], [rh(0.48), rh(0.46), config.fdm_pick(0.36, 0.52)], 5), k=0.1)
        a, e = mid + (tip - mid) * 0.3, mid + (tip - mid) * 0.78
        g.add(_limb([a, a + (e - a) * 0.12, a + (e - a) * 0.88, e], [0.42, 0.72, 0.7, 0.4], 3), k=0.05)
        for j in range(5):
            q = 2 * math.pi * j / 5 + x
            d = np.array([math.cos(q), math.sin(q), 0]) * (1.0 if j % 2 else 0.7)
            if np.linalg.norm((c + d * 2.6)[:2]) > R_top - 0.8 or (c + d * 2.6)[1] < 6.6:
                d = d * 0.35
            h = top * rng.uniform(0.45, 0.75)
            s = _n(np.cross(d, (0, 0, 1.0))) * 0.26
            for o in (-1, 1):  # a strap leaf: two strands side by side
                g.add(_limb([c + d * 0.4 + s * o, c + d * 0.9 + s * o * 1.1 + (0, 0, h * 0.55), c + d * 2.3 + (0, 0, h)], [config.fdm_pick(0.38, 0.55), config.fdm_pick(0.37, 0.53), config.fdm_pick(0.34, 0.5)], 5), k=0.12)
    # lily pads
    for x, y, r, a in ((-7.7, -4.2, 1.6, 0.7), (7.8, -3.9, 1.6, 2.6), (6.9, -1.5, 0.95, 4.2), (-6.6, -1.6, 0.95, 3.6)):
        z = H + WATER

        def pad(X, Y, Z, x=x, y=y, r=r, a=a, z=z):
            q, t = np.sqrt((X - x) ** 2 + (Y - y) ** 2), np.arctan2(Y - y, X - x) - a
            t = (t + np.pi) % (2 * np.pi) - np.pi
            vein = 0.12 * np.exp(-(q * np.sin(4 * t) / 4 / 0.13) ** 2) * _smoothstep(0.9 * r, 0.6 * r, q)
            rim = 0.15 * _smoothstep(0.65 * r, r, q)
            notch = 0.32 * q + 0.04 - q * np.abs(np.sin(np.clip(t, -1.5, 1.5)))
            return np.maximum(smax(np.where(np.abs(t) < 1.5, np.maximum(q - r, notch), q - r), Z - z - 0.34 - vein - rim, 0.1), z - 0.6 - Z) * 0.7
        g.add(Func(pad, (x - r - 0.2, y - r - 0.2, z - 0.7), (x + r + 0.2, y + r + 0.2, z + 0.9)))
    _lily(g, np.array([-7.6, -4.3, H + WATER + 0.4]), np.eye(3), 1.0)
    # two more soul pots on the mud
    g.add(_pot(P(-2.4, 8.6, 0.0), rot_matrix(8, -6, 20), 0.68), k=0.05)
    g.add(_pot(P(-9.0, -0.3, -0.1), rot_matrix(-14, 10, 0), 0.6), k=0.05)
    # frog on the log
    c, M, s = np.array([7.3, 2.2, H + 4.65]), rot_matrix(0, 0, 18), config.fdm_pick(1.0, 1.15)
    L = lambda x, y, z: c + s * (M @ np.array([x, y, z], float))  # noqa: E731
    g.add(Ellipsoid(L(0, 0.25, 0.1), np.array([0.75, 1.15, 0.62]) * s, M @ rot_matrix(-28, 0, 0)), k=0.1)
    g.add(Ellipsoid(L(0, -0.75, 0.52), np.array([0.74, 0.7, 0.4]) * s, M @ rot_matrix(-10, 0, 0)), k=0.2)
    for sx in (-1, 1):
        g.add(Sphere(L(sx * 0.44, -0.62, 0.9), 0.3 * s), k=0.05)
        g.add(_limb([L(sx * 0.5, 0.95, -0.2), L(sx * 1.15, 0.1, 0.05), L(sx * 0.98, 1.0, -0.5), L(sx * 1.35, 0.5, -0.65)], [0.54, 0.5, 0.42, 0.4], 3), k=0.05)
        g.add(_limb([L(sx * 0.55, -0.4, 0.1), L(sx * 0.85, -0.55, -0.55), L(sx * 0.95, -0.9, -0.62)], [0.42, 0.4, 0.4], 2), k=0.06)
    return land


def _lily(f, c, M, s):
    """A water-lily: two whorls of pointed petals round a boss."""
    tip = config.fdm_pick(0.36, 0.52)
    for ring, (n, el, ln) in enumerate(((6, 0.32, 1.65), (4, 0.95, 1.3))):
        for j in range(n):
            q = 2 * math.pi * (j + 0.5 * ring) / n
            d = M @ np.array([math.cos(q) * math.cos(el), math.sin(q) * math.cos(el), math.sin(el)])
            B = _basis(d, M[:, 2])
            f.add(Ellipsoid(c + d * ln * 0.56 * s, (0.52 * s, tip, ln * 0.6 * s), B), k=0.03)
    f.add(Sphere(c + M[:, 2] * 0.45 * s, 0.36 * s), k=0.05)


def _head(f, c, M, s, rng):
    """Frog face. Local frame: -y forward, z up. Returns the local-to-world map."""
    P = lambda x, y, z: c + s * (M @ np.array([x, y, z], float))  # noqa: E731
    E = lambda q, r, R=None: Ellipsoid(P(*q), np.array(r) * s, M if R is None else M @ R)  # noqa: E731
    ops = [("add", E((0, 0.1, 0.25), (2.55, 2.3, 1.55)), 0.6),
           ("add", E((0, -1.15, -0.1), (2.2, 1.75, 1.0), rot_matrix(6, 0, 0)), 0.7),  # snout
           ("add", E((0, -0.75, -1.05), (2.45, 1.75, 0.85), rot_matrix(-6, 0, 0)), 0.45),  # lower jaw
           ("add", E((0, -0.35, -1.95), (1.9, 1.5, 1.0)), 0.7)]  # throat sac
    for sx in (-1, 1):
        ops += [("add", E((sx * 2.0, -0.1, -0.95), (0.85, 1.2, 0.95), rot_matrix(0, sx * 10, 0)), 0.5),  # jowl
                ("add", E((sx * 1.35, -0.85, 1.2), (0.95, 0.95, 0.85)), 0.4)]  # eye mound
    f.apply_ops(ops)
    # mouth, following the face from corner to corner, drooping at the ends
    line = []
    for a in np.linspace(-1.12, 1.12, 21):
        z = -0.42 - 0.42 * abs(a / 1.12) ** 2.2
        p = f.surface_point(P(0, -0.1, z), M @ np.array([math.sin(a), -math.cos(a), 0]), t_max=3.6 * s)
        if p is not None:
            line.append(p)
    up = M[:, 2] * s
    n = len(line)
    prof = np.sin(np.linspace(0.35, math.pi - 0.35, n))
    f.add(Tube([p + up * 0.24 for p in line], 0.2 * s * prof + 0.05), k=0.22)
    f.add(Tube([p - up * 0.27 for p in line], 0.27 * s * prof + 0.05), k=0.22)
    f.sub(Tube([p + _n(p - c) * 0.1 for p in line], [0.15 * s] * n), k=0.2)
    for sx in (-1, 1):
        q = line[-1 if sx > 0 else 0]
        f.sub(Tube([q, q + M @ np.array([sx * 0.05, 0.1, -0.55]) * s, q + M @ np.array([-sx * 0.12, -0.1, -0.95]) * s], [0.15 * s, 0.13 * s, 0.06 * s]), k=0.15)  # crease
        for i in range(2):  # bags under the eye
            pts = [f.surface_point(P(sx * 1.2, -0.7, 0.3), M @ np.array([sx * (0.75 * math.sin(t) + 0.25), -math.cos(t), 0.12 - 0.26 * i - 0.12 * math.cos(2 * t)]), t_max=2.6 * s) for t in np.linspace(-0.7, 1.0, 8)]
            pts = [p for p in pts if p is not None]
            if len(pts) > 3:
                f.sub(Tube(pts, [0.1 * s] * len(pts)), k=0.18)
        # nostril: raised rim and slit
        q = f.surface_point(P(sx * 0.42, -1.2, 0.35), M @ np.array([sx * 0.08, -1.0, 0.18]), t_max=3 * s)
        f.add(Sphere(q, 0.27 * s), k=0.2)
        f.sub(_limb([q + M @ np.array([sx * 0.2, -0.22, 0.17]) * s, q + M @ np.array([-sx * 0.04, -0.27, -0.03]) * s], [0.12 * s, 0.1 * s], 2), k=0.05)
        # eye: ball, slit pupil, heavy upper lid, lower lid
        eo, r = P(sx * 1.4, -1.25, 1.35), 0.74 * s
        ax = _n(M @ np.array([sx * 0.42, -1.0, 0.12]))
        f.sub(Sphere(eo + ax * 0.45 * r, 0.92 * r), k=0.12)
        f.add(Sphere(eo, r), k=0.0)
        B = _basis(ax, M[:, 2])
        pl = _n(M[:, 2] * 1.0 - ax * 0.12 + M[:, 0] * sx * 0.2)  # plane of the drooping lid

        def lid(X, Y, Z, eo=eo, r=r, pl=pl, ax=ax):
            d = [X - eo[0], Y - eo[1], Z - eo[2]]
            q = np.sqrt(d[0] ** 2 + d[1] ** 2 + d[2] ** 2)
            hgt, dep = (sum(v[i] * d[i] for i in range(3)) for v in (pl, ax))
            fold = 0.07 * np.exp(-((hgt - 0.62 * r) / 0.1) ** 2)
            return smax(smax(q - r - 0.24 + fold, 0.24 * r - hgt, 0.12), -dep - 0.6 * r, 0.1)
        f.add(Func(lid, eo - r - 0.4, eo + r + 0.4), k=0.05)
        low = [eo + (r + 0.03) * _n(ax * 0.42 + 0.9 * (B[:, 0] * math.cos(t) + B[:, 1] * math.sin(t))) for t in np.linspace(math.pi + 0.15, 2 * math.pi - 0.15, 10)]
        f.add(Tube(low, [0.17 * s] * 10), k=0.08)
        f.sub(Ellipsoid(eo + ax * r - B[:, 1] * 0.1 * r, (0.4 * s, 0.16 * s, 0.3 * s), B), k=0.03)  # slit pupil
    # warts: clusters on the brow, cheeks and jowls
    done = [f.surface_point(P(sx * 0.42, -1.2, 0.35), M @ np.array([sx * 0.08, -1.0, 0.18]), t_max=3 * s) for sx in (-1, 1)]  # keep off the nostrils
    n0 = len(done)
    for _ in range(260):
        d = _n(rng.normal(size=3) + np.array([0, -0.5, 0.25]))
        if len(done) > 34 + n0:
            break
        if d[1] < -0.55 and -0.62 < d[2] < 0.1 or d[1] > 0.45 or d[2] < -0.75:
            continue
        p = f.surface_point(P(0, -0.3, 0), M @ d, t_max=4.0 * s)
        if p is None or min((np.linalg.norm(p - P(sx * 1.4, -1.35, 1.3)) for sx in (-1, 1))) < 1.2 * s or any(np.linalg.norm(p - q) < (0.75 if i < n0 else 0.6) for i, q in enumerate(done)):
            continue
        done.append(p)
        f.add(Sphere(p - M @ d * 0.06, rng.uniform(0.16, 0.36)), k=0.09)
    # pipe: long clay stem from the left corner, bowl with a rim
    a = P(1.15, -2.25, -0.55)
    st = [a, P(1.6, -3.1, -0.72), P(2.0, -3.75, -1.2), P(2.3, -4.2, -1.55)]
    f.add(_limb(st, [config.fdm_pick(0.36, 0.56)] * 3 + [config.fdm_pick(0.44, 0.6)], 5), k=0.05)
    b, u = st[-1], _n(M @ np.array([0.12, -0.25, 1.0]))
    f.add(_limb([b - u * 0.15, b + u * 0.5, b + u * 1.35, b + u * 1.6], [0.55, 0.82, 0.9, 0.95], 3), k=0.08)
    f.sub(Cone(b + u * 2.15, b + u * 3.6, 0.34, 0.5), k=0.05)
    return P


def build(seed=1702):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    box = ((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.5), config.vox(0.085))
    # ---- torso
    f = Field(*box)
    torso = [("add", Ellipsoid(P(0, 2.7, 5.9), (3.9, 3.0, 2.3)), 0.0),
             ("add", Ellipsoid(P(0, 0.9, 7.5), (4.1, 3.7, 3.2), rot_matrix(12, 0, 0)), 0.9),  # belly
             ("add", Ellipsoid(P(0, 2.0, 11.0), (3.7, 2.7, 3.2), rot_matrix(14, 0, 0)), 1.4),
             ("add", Ellipsoid(P(0, 1.7, 13.0), (2.9, 2.2, 2.0)), 1.2)]  # hump
    for sx in (-1, 1):
        torso += [("add", Ellipsoid(P(sx * 1.65, -0.35, 10.3), (1.6, 1.3, 1.35), rot_matrix(-10, 0, sx * 12)), 0.5),
                  ("add", Ellipsoid(P(sx * 3.4, 1.9, 12.2), (1.8, 1.8, 1.7)), 0.9)]
    f.apply_ops(torso)
    f.sub(Tube([f.surface_point(P(0, 1.2, 9.3), (math.sin(a), -math.cos(a), -0.05), t_max=6) for a in np.linspace(-1.1, 1.1, 15)], 0.22 * np.sin(np.linspace(0.2, 2.94, 15))), k=0.4)  # fold under the breasts
    p = f.surface_point(P(0.9, 0.5, 7.2), (0.12, -1, -0.1), t_max=6)
    f.sub(Sphere(p, 0.34), k=0.25)  # navel
    # ---- coat: a shell over the torso, with a skirt and sleeves
    X, Y, Z = f.grid()
    n1, n2 = Noise3(1.7, seed + 5), Noise3(0.8, seed + 6)
    sho = {-1: [P(-3.7, 1.9, 12.2), P(-7.0, 3.9, 10.6), P(-7.3, 3.2, 8.5), P(-7.25, 2.75, 7.9)],
           1: [P(3.7, 1.9, 12.2), P(6.5, 1.6, 9.3), P(5.6, -0.9, 8.75), P(5.1, -2.1, 8.55)]}
    cf = Field(*box)
    cf.d = f.d - config.fdm_pick(0.5, 0.6)
    sc = P(0, 2.3, 0)

    def skirt(X, Y, Z):
        z = Z - H
        x, y = X - sc[0], Y - sc[1]
        t = np.arctan2(x, y)  # 0 at the back
        q = np.clip((8.2 - z) / 6.5, 0, 1.2)
        rr = 1.0 / np.sqrt((np.sin(t) / (4.2 + 1.25 * q)) ** 2 + (np.cos(t) / (3.6 + 1.1 * q)) ** 2)
        rr = rr + (0.12 + 0.36 * q) * np.sin(8 * t + 0.9 * np.sin(2 * t) + 0.5 * q) + 0.12 * q * np.sin(17 * t + 1)
        hem = 0.85 + 0.4 * np.abs(np.sin(5.3 * t + 0.7)) + 0.25 * np.abs(np.sin(9.1 * t))
        return smax(smax(np.sqrt(x * x + y * y) - rr, z - 8.6, 0.8), np.maximum(hem - z, -y - 0.6), 0.12) * 0.75
    cf.add(Func(skirt, P(-6.6, 1.5, 0.9), P(6.6, 8.6, 8.8)), k=0.9)
    for sx in (-1, 1):
        cf.add(_limb(sho[sx][:3], [2.15, 1.75, 1.7], 6), k=0.8)
    folds = 0.3 * np.abs(n1(X + 0.35 * Z, Y, 0.5 * Z)) + 0.07 * n2(X, Y, 0.6 * Z)
    near = np.abs(cf.d) < 1.0
    cf.d = np.where(near, cf.d + 1.25 * np.broadcast_to(folds, cf.d.shape) - 0.12, cf.d).astype(np.float32)
    for sx in (-1, 1):  # drawn folds at the inside of the elbow and across the shoulder
        a, b, w = sho[sx][:3]
        for i in range(4):
            ax = _n((b - a) * (1 - i / 3) + (w - b) * (i / 3))
            o = b + (a - b) * (0.45 - 0.17 * i) * (i < 3) + (w - b) * (0.35 if i == 3 else 0)
            B = _basis(ax, (0, 0, 1))
            pts = [cf.surface_point(o + ax * 0.35 * math.sin(2 * t), B[:, 0] * math.cos(t) + B[:, 1] * math.sin(t), t_max=2.8) for t in np.linspace(0.6 * i, 0.6 * i + 3.4, 12)]
            pts = [p for p in pts if p is not None]
            if len(pts) > 5:
                cf.sub(Tube(pts, 0.2 * np.sin(np.linspace(0.2, 2.94, len(pts)))), k=0.35)
    for sx in (-1, 1):  # the cloth hangs in folds from the shoulders down the front and back
        for x0, x1, z1, fy in ((2.5, 2.75, 6.6, -1), (3.0, 3.5, 7.4, -1), (3.6, 3.9, 9.0, -1), (0.7, 0.9, 5.2, 1), (2.0, 2.7, 4.6, 1)):
            pts = [cf.surface_point(P(sx * (x0 + (x1 - x0) * q + 0.15 * math.sin(5 * q)), 1.9, 12.9 + (z1 - 12.9) * q), (0, fy, 0), t_max=5) for q in np.linspace(0, 1, 14)]
            pts = [q for q in pts if q is not None]
            if len(pts) > 5:
                cf.sub(Tube(pts, 0.3 * np.sin(np.linspace(0.25, 2.8, len(pts)))), k=0.45)
    # opening over the belly
    z = np.broadcast_to(Z - H, cf.d.shape)
    half = 0.9 + 1.95 * _smoothstep(12.8, 8.4, z) + 0.12 * np.sin(1.9 * z)
    opening = smax((np.abs(X) - half) * 0.85, Y - 1.9, 0.3)
    cf.d = smax(cf.d, -opening, 0.18).astype(np.float32)
    # rolled edge down both sides of the opening, buttons, a patch
    for sx in (-1, 1):
        edge = []
        for zz in np.linspace(5.9, 13.2, 26):
            hw = 0.9 + 1.95 * float(_smoothstep(12.8, 8.4, np.array([zz]))[0]) + 0.12 * math.sin(1.9 * zz)
            q = cf.surface_point(P(sx * (hw + 0.28), 1.9, zz), (0, -1, 0), t_max=6)
            if q is not None and (not edge or np.linalg.norm(q - edge[-1]) < 1.1):
                edge.append(q)
        cf.add(Tube(edge, [0.36] * len(edge)), k=0.12)
        if sx > 0:
            for q in edge[5:24:5]:  # wooden toggles on cord loops
                b = cf.surface_point(q + (0.75, 1.4, 0), (0.1, -1, 0), t_max=4)
                if b is not None:
                    cf.add(_limb([b + (-1.3, 0.0, 0.0), b + (0, -0.12, 0.1)], [0.3, 0.3], 2), k=0.08)
                    cf.add(_limb([b + (-0.12, -0.2, -0.62), b + (0, -0.28, 0), b + (0.12, -0.2, 0.62)], [0.3, 0.36, 0.3], 3), k=0.03)
    # ---- legs, over the torso field
    legs = []
    for sx in (-1, 1):
        hip, kn, an = P(sx * 1.9, 1.6, 5.3), P(sx * 4.7, -3.5, 6.3), P(sx * 4.2, -5.0, 1.7)
        legs += [("add", _limb([hip, (hip + kn) / 2 + (sx * 0.3, 0, 0.35), kn], [2.0, 2.05, 1.5], 5), 0.7),
                 ("add", _limb([kn + (0, 0.1, -0.2), P(sx * 4.75, -3.9, 4.6), an], [1.25, 1.15, 0.72], 5), 0.4),
                 ("add", Ellipsoid(P(sx * 4.75, -3.1, 4.3), (0.95, 0.95, 1.6), rot_matrix(12, 0, 0)), 0.5)]  # calf
    f.apply_ops(legs)
    for sx in (-1, 1):
        hip, kn = P(sx * 1.9, 1.6, 5.3), P(sx * 4.7, -3.5, 6.3)
        B = _basis(P(sx * 4.75, -3.9, 4.6) - kn, (0, 1, 0))
        c = kn + B[:, 2] * 0.95
        f.add(Tube([c + 1.42 * (B[:, 0] * math.cos(t) + B[:, 1] * math.sin(t)) + B[:, 2] * 0.1 * math.sin(3 * t) for t in np.linspace(0, 2 * math.pi, 25)], [0.42] * 25), k=0.12)  # rolled trouser
        for i in range(4):  # creases of the trouser
            o = hip + (kn - hip) * (0.45 + 0.17 * i)
            C = _basis(kn - hip, (0, 0, 1))
            pts = [f.surface_point(o + _n(kn - hip) * 0.4 * math.sin(2 * t + i), C[:, 0] * math.cos(t) + C[:, 1] * math.sin(t), t_max=2.8) for t in np.linspace(0.1 + 0.3 * i, 2.7 + 0.2 * i, 11)]
            pts = [p for p in pts if p is not None]
            if len(pts) > 5:
                f.sub(Tube(pts, 0.17 * np.sin(np.linspace(0.2, 2.94, len(pts)))), k=0.3)
        ang = -math.pi / 2 + sx * 0.38
        u = np.array([math.cos(ang), math.sin(ang), -0.1])
        M = np.stack([_n(u), np.cross((0, 0, 1.0), _n(u * (1, 1, 0))), _n(np.cross(u, np.cross((0, 0, 1.0), u)))], 1)
        f.add(_web(P(sx * 4.2, -5.1, 1.25), M, 3.9, n=4, spread=0.62, heel=0.6, under=1.0), k=0.3)
        for j in range(6):  # warts on the shins
            q = f.surface_point(P(sx * 4.6, -4.2, 2.6 + 0.4 * j), (math.sin(2.4 * j), -math.cos(2.4 * j) - 0.4, 0), t_max=2)
            if q is not None:
                f.add(Sphere(q, 0.2 + 0.03 * (j % 3)), k=0.1)
    kc = P(-4.7, -3.5, 6.3)
    B = _basis(_n(np.array([-0.35, -0.8, 0.75])), (0, 0.5, 1.0))
    for i in range(-3, 4):  # a square patch sewn on the right knee: raised cloth and stitches round it
        for j in range(-3, 4):
            q = f.surface_point(kc, B[:, 2] + 0.22 * i * B[:, 0] + 0.22 * j * B[:, 1], t_max=3)
            if q is not None:
                f.add(Sphere(q - 0.16 * _n(q - kc), 0.3), k=0.12)
                if max(abs(i), abs(j)) == 3 and (i + j) % 2 == 0 and not config.FDM:
                    e = B[:, 0] * i + B[:, 1] * j
                    f.add(_limb([q, q + 0.3 * _n(e)], [0.24, 0.22], 2), k=0.04)
    # rope belt under the belly, knotted, with hanging ends
    rope = [f.surface_point(P(0, 1.8, 6.1), (math.sin(a), -math.cos(a), -0.22), t_max=7) for a in np.linspace(-0.75, 0.75, 27)]
    rope = [q for q in rope if q is not None]
    f.add(Tube(rope, [0.36] * len(rope)), k=0.06)
    # ---- join, then hands and forearms
    f.d = smin(f.d, cf.d, 0.06).astype(np.float32)
    del cf, z, half, opening, near
    for sx in (-1, 1):
        a, b, w0, w1 = sho[sx]
        d = _n(w1 - w0)
        f.add(Tube([w0 + 1.62 * (B0[0] * math.cos(t) + B0[1] * math.sin(t)) for B0 in [_basis(d, (0, 0, 1)).T] for t in np.linspace(0, 2 * math.pi, 21)], [0.42] * 21), k=0.12)  # turned cuff
        f.sub(Ellipsoid(w0 + d * 0.75, (1.12, 1.12, 0.7), _basis(d, (0, 0, 1))), k=0.25)
        f.add(_limb([w0 - d * 1.2, w0 + d * 0.3, w1 + d * 0.5], [0.95, 0.85, 0.75], 3), k=0.1)
    pot = P(-7.3, 1.9, 3.75)
    f.add(_pot(pot, rot_matrix(0, 0, 10), 1.0), k=0.05)
    Mh = np.stack([_n(np.array([0.05, -1, -0.06])), np.array([1.0, 0.05, 0]), _n(np.array([0, -0.06, 1.0]))], 1)
    f.add(_web(P(-7.25, 3.2, 7.0), Mh, 3.5, n=4, spread=0.6, heel=0.75, curl=0.075, web=0.36, bone=0.46, under=0.6), k=0.15)
    f.add(_limb([P(-6.4, 2.9, 7.1), P(-5.75, 2.2, 6.8), P(-5.55, 1.5, 6.2)], [0.58, 0.5, 0.45], 4), k=0.12)  # thumb
    Mk = np.stack([_n(np.array([-0.1, -1, -0.18])), _n(np.array([1.0, -0.1, 0])), _n(np.array([0, -0.18, 1.0]))], 1)
    f.add(_web(P(4.95, -2.2, 8.15), Mk, 3.6, n=4, spread=0.6, heel=0.65, curl=0.13, web=0.36, bone=0.46, under=0.6), k=0.12)
    f.add(_limb([P(4.3, -2.4, 8.1), P(3.5, -3.0, 7.7), P(3.15, -3.6, 7.0)], [0.58, 0.5, 0.45], 4), k=0.12)
    for c, B in ((P(-7.25, 3.0, 7.35), Mh), (P(4.95, -2.4, 8.35), Mk)):  # back of the hand, into the wrist
        f.add(Ellipsoid(c + B[:, 0] * 0.7, (1.5, 1.1, 0.72), B), k=0.4)
    # collar standing round the neck
    f.add(Tube([P(2.75 * math.sin(t), 1.5 + 2.3 * math.cos(t), 13.5 + 0.35 * math.cos(t)) for t in np.linspace(-2.2, 2.2, 21)], [0.55] * 21), k=0.2)
    # water running down the left skirt and dripping off its hem
    for t in (0.75, 1.05, 1.35):
        d = np.array([math.sin(t), math.cos(t), 0])
        run = [f.surface_point(sc + (0, 0, zz), d, t_max=7.5) for zz in (4.6, 3.6, 2.6)]
        if all(q is not None for q in run):
            q = run[-1]
            f.add(_limb(run + [np.array([q[0], q[1], H + 1.7]) + d * 0.1, np.array([q[0], q[1], H + 1.0]) + d * 0.1], [0.2, 0.3, 0.36, 0.46, 0.6], 3), k=0.15)
    # ---- the pond
    g = Field(*box)
    _scene(g, H, R_top, seed)
    f.d = smin(f.d, g.d, 0.08).astype(np.float32)
    del g
    # ---- head
    s, hc, HM = 1.2, P(0, -0.9, 15.6), rot_matrix(4, 0, -9)
    f.add(_limb([P(0, 1.2, 12.8), P(0, 0.2, 14.6)], [2.1, 2.0], 3), k=0.7)
    L = _head(f, hc, HM, s, rng)
    HEAD_TOP = float(L(0, -0.85, 2.15)[2] - H)
    # ---- weed: hair, beard, moustache, brows. Lower rows first, so the upper ones overlap them
    tip = config.fdm_pick(0.33, 0.52)
    fat = config.fdm_pick(1.0, 1.25)
    base_f = Field(*box)
    base_f.d = f.d.copy()

    def lock(p, d, ln, r, lift=0.25, **kw):
        pts = _drape(base_f, p, d, ln, lift, phase=rng.uniform(0, 6.3), **kw)
        f.add(_strand(pts, r * fat, tip), k=0.07)
        return pts
    for row, (el, n, ln) in enumerate(((-0.05, 12, 8.6), (0.42, 11, 7.6), (0.85, 9, 5.6), (1.2, 6, 3.8))):
        for j in range(n):
            a = (-1.4 + 2.8 * (j + 0.25 + 0.5 * (row % 2)) / n) * (1.0 if row < 3 else 0.75)
            d = np.array([math.sin(a) * math.cos(el), math.cos(a) * math.cos(el), math.sin(el)])
            p = base_f.surface_point(L(0, 0.1, 0.1), HM @ d, t_max=4.5)
            if p is None:
                continue
            q = lock(p - HM @ d * 0.15, HM @ np.array([math.sin(a) * 0.8, math.cos(a) * 0.8 + 0.25, -0.25 + 0.3 * row]), ln * rng.uniform(0.75, 1.12), rng.uniform(0.42, 0.6), lift=0.26 + 0.1 * row, wave=0.25, sag=0.6)
            if j % 3 == row % 3:
                f.add(Sphere(q[5], 0.5), k=0.08)
    for row, (z0, y0, n, wdt, ln) in enumerate(((-2.15, -1.35, 7, 1.5, 7.8), (-1.75, -2.0, 7, 1.75, 6.4), (-1.35, -2.35, 6, 1.6, 4.4))):
        for j in range(n):
            x = wdt * (2 * (j + 0.5) / n - 1)
            o = L(x, y0 + 0.28 * x * x, z0 + 0.12 * x * x)
            ll = ln * (1.0 - 0.22 * abs(x / wdt) ** 2) * rng.uniform(0.85, 1.1)
            q = lock(o, HM @ np.array([0.16 * x, -0.55, -0.8]), ll, rng.uniform(0.42, 0.58), lift=0.3 + 0.22 * row, wave=0.22, sag=0.3)
            if (j + row) % 3 == 0:
                f.add(Sphere(q[6], 0.48), k=0.08)
    for sx in (-1, 1):
        for i, (x, y, ln) in enumerate(((2.2, -0.75, 5.4), (1.95, -1.45, 6.2))):  # whiskers from the mouth corners, under the lip
            lock(L(sx * x, y, -1.25), HM @ np.array([sx * 0.35, -0.35, -0.8]), ln, 0.46, lift=0.3 + 0.12 * i, sag=0.45, wave=0.2)
        for i in range(4):  # brows: tufts swept out over the lids
            o = L(sx * (0.72 + 0.4 * i), -1.45 + 0.2 * i, 2.2 - 0.05 * i * i)
            e = 1.0 - 0.12 * i
            f.add(_limb([o - HM[:, 2] * 0.15, o + HM @ np.array([sx * 0.4, -0.3, 0.3]) * e, o + HM @ np.array([sx * 1.0, -0.3, 0.38]) * e, o + HM @ np.array([sx * 1.65, -0.05, -0.05]) * e], [max(0.36, tip), max(0.37, tip), max(0.35, tip), tip], 4), k=0.04)
    del base_f
    p = f.surface_point(L(0.2, 0.2, 0.2), HM @ _n(np.array([-1.0, 0.1, 0.55])), t_max=5)
    _lily(f, p + HM @ np.array([-0.05, 0, 0.05]), _basis(HM @ np.array([-0.85, -0.45, 0.55]), (0, 0, 1)), 1.05)
    lim = np.maximum((H - 0.5) - np.broadcast_to(Z, f.d.shape), np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25))
    f.d = np.maximum(f.d, lim).astype(np.float32)
    f.d -= config.fdm_pick(0.055, 0.125)
    f.d = np.maximum(f.d, lim).astype(np.float32)
    air, n = label(f.d >= 0)  # fill air pockets sealed between overlapping locks
    if n > 1:
        size = np.bincount(air.ravel())
        size[0] = 0
        f.d[(air > 0) & (air != size.argmax())] = -0.02
    base, _ = textured_base(D, "earth", seed=seed)
    m = base + f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", [(round(q.volume(), 2), [round(b, 1) for b in q.bounding_box()]) for q in parts])
        m = max(parts, key=lambda q: q.volume())
    return m.simplify(0.004) if config.QUALITY == "print" else m


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/vodyanoy.py",
#  "items": [
#   {"id": "detail:vodyanoy", "name": "Vodyanoy", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.1, "preview": "dnd-minis/previews/detail/vodyanoy.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["swamp", "water"],
#     "features": ["catfish", "frog face", "mill-wheel", "warts", "webbed feet", "webbed hands", "weed beard"],
#     "gear": ["coat", "pipe", "soul pots"],
#     "origin": ["slavic"],
#     "pose": ["seated on a sunken log, a hand on a soul pot"],
#     "race": ["vodyanoy"],
#     "role": ["lure"],
#     "weapons": ["drowning grasp"]}}
#  ]}
# ///

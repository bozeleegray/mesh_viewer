"""Death Knight, Medium, 25 mm base: a fallen knight risen in blackened plate. It has broken out of its own
tomb and stands with one boot on the broken slab, a rune-cut greatsword planted point-down in its right hand
and a globe of hellfire gathering over its raised left.

Detail pass (modelled from scratch; it was a stock human body with a bucket for a helm and a slab for a cape):
- Head: a bare skull with embers in the sockets, in an open helm with a brow peak, comb, long cheek pieces,
  a laminated neck guard and a crown of iron spikes that grow toward the sides.
- Harness: fluted breastplate with a medial ridge and a rolled edge, split over the ribs by the blow that
  killed it; plackart, belt with a skull buckle, fauld of four lames, two tassets, mail between them and a
  torn tabard; laminated pauldrons with haute-pieces and spikes; fluted couters, vambraces, poleyns with side
  wings, ridged greaves, sabatons with pointed toes, gauntlets with flared cuffs.
- Sword: long hexagonal blade with a fuller and runes, nicked edges, drooping guard with claw ends, ring-turned
  grip and a spiked pommel.
- Cape: blown back and to its left in deep folds, with a slit, holes and a hem in tatters.
- Base (flagstone): the broken end of the tomb slab with its carved cross and rubble, a leaning gothic headstone, a skeletal hand
  clawing out of the floor, and a skull.

Generic undead (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. All heights are above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, bevel_base, heightfield
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise3, Sphere, frame, rot_matrix, smax, smin
from detailed.canine import _n, _smoothstep
from detailed.loft import no_specks
from detailed.parts import skull_ops
from detailed.rusalka import _limb

META = {"name": "Death Knight", "diam": 25.0, "size": "M", "height": 24.0, "color": (112, 116, 130)}
TAGS = {"category": "monster", "race": "death knight", "creature_type": "undead", "role": "warrior",
        "weapons": ["greatsword", "hellfire orb"], "gear": ["cape", "crowned helm", "tabard"], "armor": "plate",
        "features": ["skull face", "burning eyes", "spiked helm", "tattered cape", "rent breastplate", "broken tomb"],
        "pose": "boot on a broken tomb slab, greatsword planted, hellfire in the raised hand"}
HEAD_TOP = None
A = np.array
pick = config.fdm_pick


def _pc(*kv):
    return PchipInterpolator(*zip(*kv))


def _local(X, Y, Z, c, R):
    """Coordinates in the frame whose axes are the columns of R, origin c."""
    X, Y, Z = np.broadcast_arrays(X - c[0], Y - c[1], Z - c[2])
    return [X * R[0, i] + Y * R[1, i] + Z * R[2, i] for i in range(3)]


def _axes(w, front):
    """Frame (side, front, along) for a limb running along w with its outer face toward `front`."""
    w = _n(w)
    v = _n(np.asarray(front, float) - np.dot(front, w) * w)
    return np.stack([np.cross(v, w), v, w], 1)


def shell(a, b, front, rows, relief=None, keel=0.0, keel_w=0.28, amp=0.5, edge=0.12):
    """Plate turned round the line a-b. rows: (t, half width, front depth, back depth), t in 0..1 from a to b.
    keel raises a ridge down the front; relief(t, angle, mm from a) adds to the radius."""
    a, b = A(a, float), A(b, float)
    L = np.linalg.norm(b - a)
    R = _axes(b - a, front)
    T, rx, rf, rb = zip(*rows)
    rx, rf, rb = (PchipInterpolator(T, q) for q in (rx, rf, rb))
    m = max(rx(T).max(), rf(T).max(), rb(T).max()) + keel + amp

    def fn(X, Y, Z):
        u, v, w = _local(X, Y, Z, a, R)
        t = np.clip(w / L, T[0], T[-1])
        g, r = np.arctan2(u, v), np.hypot(u, v)
        rad = 1 / np.sqrt((np.sin(g) / rx(t)) ** 2 + (np.cos(g) / np.where(v > 0, rf(t), rb(t))) ** 2)
        rad = rad + keel * np.exp(-(g / keel_w) ** 2)
        if relief is not None:
            rad = rad + relief(t, g, w)
        return smax((r - rad) * 0.8, np.maximum(T[0] * L - w, w - T[-1] * L), edge)
    e0, e1 = a + (b - a) * T[0], a + (b - a) * T[-1]
    return Func(fn, np.minimum(e0, e1) - m, np.maximum(e0, e1) + m)


def rim(t, t0, w, h):
    """Rolled edge: a round bead of width w and height h at t0."""
    return h * np.sqrt(np.clip(1 - ((t - t0) / w) ** 2, 0, 1))


def lap(fr):
    """Profile of overlapping plates over one plate, fr 0..1: rises to the lower edge, then a steep sloped return
    (an undercut lip would print as a knife edge)."""
    return np.where(fr < 0.66, fr / 0.66 - 0.5, 0.5 - (fr - 0.66) / 0.34)


def dome(c, w, front, radii, lames=4, step=0.3, th0=0.55, th1=1.9, ridge=0.2):
    """Laminated dome (pauldron, couter): a cap round the axis w, then `lames` overlapping plates down to the
    polar angle th1. radii: side, front, height along w."""
    R = _axes(w, front)

    def fn(X, Y, Z):
        u, v, q = _local(X, Y, Z, c, R)
        k = np.sqrt((u / radii[0]) ** 2 + (v / radii[1]) ** 2 + (q / radii[2]) ** 2)
        th, g = np.arctan2(np.hypot(u / radii[0], v / radii[1]), q / radii[2]), np.arctan2(u, v)
        s = np.clip((th - th0) / (th1 - th0) * lames, 0, lames)
        fr = s - np.floor(s)
        rel = step * lap(fr) * (s > 0)  # each plate rises to its lower edge
        rel = rel + 0.5 * step * _smoothstep(th0 - 0.3, th0 - 0.06, th) * (th < th0)
        rel = rel + ridge * np.exp(-((np.abs(g) - math.pi / 2) * np.clip(th, 0.2, 9) / 0.22) ** 2)
        mr = min(radii)
        return smax((k - 1) * mr * 0.85 - rel, (th - th1) * mr * 0.8, 0.12)
    m = max(radii) + step + ridge + 0.2
    return Func(fn, A(c) - m, A(c) + m)


# ------------------------------------------------------------------ rig
HIP = {-1: A([-1.6, 0.7, 12.0]), 1: A([1.6, 0.6, 12.1])}
KNEE = {-1: A([-2.75, -0.35, 6.7]), 1: A([3.35, -3.3, 8.5])}
ANK = {-1: A([-2.9, 1.5, 1.35]), 1: A([3.75, -2.9, 3.55])}
TOE = {-1: _n((-0.42, -1.0, 0)), 1: _n((0.3, -1.0, 0))}
SH = {-1: A([-3.85, 0.55, 18.5]), 1: A([3.95, 0.5, 18.7])}
EL = {-1: A([-6.5, 0.9, 15.1]), 1: A([7.0, -0.9, 15.5])}
HAND = {-1: A([-6.0, -3.2, 13.2]), 1: A([7.7, -5.0, 17.3])}
TIP = A([-8.3, -6.0, -0.1])
HC, HR = A([-0.1, -0.75, 22.35]), rot_matrix(0, 0, -10) @ rot_matrix(10, 0, 0)
SLAB = 2.35  # top of the tomb slab under the left boot


# ------------------------------------------------------------------ body
_CX = _pc((10, 0.0), (13, 0.0), (16, 0.0), (20, 0.0))
_CY = _pc((9, 0.5), (13, 0.45), (15, 0.3), (17.5, 0.2), (20.5, 0.15))
_BX = _pc((13.6, 2.3), (14.6, 2.4), (16, 3.0), (17.4, 3.35), (18.6, 3.0), (19.4, 2.1), (20.0, 1.5))
_BF = _pc((13.6, 1.75), (14.6, 1.95), (16, 2.65), (17.0, 2.75), (18.2, 2.3), (19.3, 1.55), (20.0, 1.3))
_BB = _pc((13.6, 1.6), (14.6, 1.7), (16, 2.0), (17.6, 2.25), (18.8, 1.9), (19.4, 1.5), (20.0, 1.3))
_FX = _pc((9.6, 4.0), (11, 3.6), (12.5, 3.05), (13.7, 2.5), (14.2, 2.4))
_FF = _pc((9.6, 2.9), (11, 2.6), (12.5, 2.25), (13.7, 1.95), (14.2, 1.9))
_FB = _pc((9.6, 3.0), (11, 2.75), (12.5, 2.3), (13.7, 1.8), (14.2, 1.7))


def _polar(X, Y, Z, z0, z1, rx, rf, rb):
    zz = np.clip(Z, z0, z1)
    dx, dy = X - _CX(zz), Y - _CY(zz)
    a, r = np.arctan2(dx, -dy), np.hypot(dx, dy)
    return zz, a, r, 1 / np.sqrt((np.sin(a) / rx(zz)) ** 2 + (np.cos(a) / np.where(dy < 0, rf(zz), rb(zz))) ** 2)


def bsurf(a, z, lift=0.0):
    r = 1 / math.sqrt((math.sin(a) / _BX(z)) ** 2 + (math.cos(a) / (_BF if math.cos(a) > 0 else _BB)(z)) ** 2) + lift
    return A([float(_CX(z)) + r * math.sin(a), float(_CY(z)) - r * math.cos(a), z])


def fsurf(a, z, lift=0.0):
    r = 1 / math.sqrt((math.sin(a) / _FX(z)) ** 2 + (math.cos(a) / (_FF if math.cos(a) > 0 else _FB)(z)) ** 2) + lift
    return A([float(_CX(z)) + r * math.sin(a), float(_CY(z)) - r * math.cos(a), z])


def _cuirass():
    def fn(X, Y, Z):
        zz, a, r, rad = _polar(X, Y, Z, 13.6, 20.0, _BX, _BF, _BB)
        fr = np.cos(a) > 0
        rel = pick(0.42, 0.36) * np.exp(-(a * rad / 0.42) ** 2) * _smoothstep(19.4, 18.4, zz)  # medial ridge
        # flutes fanning up from the waist over the breast, and down the back plate
        fan = np.abs(np.sin(4.6 * a * (1.0 + 0.05 * (zz - 15)))) ** 0.7
        rel = rel - pick(0.2, 0.12) * (1 - fan) * _smoothstep(14.9, 15.9, zz) * _smoothstep(18.5, 17.6, zz) * (np.abs(a) > 0.3)
        # plackart: a second plate rising to a cusp at the middle, lapped over the breastplate
        top = 15.35 + 1.0 * np.exp(-(a / 0.42) ** 2)
        rel = rel + 0.24 * _smoothstep(0.08, -0.08, zz - top) * fr
        # rolled edge at the neck
        nz = 18.95 - 0.35 * np.cos(a)
        rel = rel + pick(0.3, 0.3) * np.sqrt(np.clip(1 - ((zz - nz) / 0.32) ** 2, 0, 1))
        return smax((r - rad - rel) * 0.8, np.maximum(13.6 - Z, Z - 19.9), 0.15)
    return Func(fn, (-4.2, -3.6, 13.4), (4.2, 3.4, 20.1))


def _fauld():
    """Four lames below the waist, each lapping out over the next, cut up in an arch in front."""
    def fn(X, Y, Z):
        zz, a, r, rad = _polar(X, Y, Z, 9.6, 14.2, _FX, _FF, _FB)
        s = (14.0 - zz + 0.25 * np.cos(2 * a)) / 0.92
        fr = s - np.floor(s)
        rel = pick(0.3, 0.26) * lap(fr)
        rel = rel + 0.16 * np.exp(-(a * rad / 0.3) ** 2)
        low = 10.35 + 0.75 * np.exp(-(a / 0.5) ** 2)
        return smax((r - rad - rel) * 0.75, np.maximum(low - Z, Z - 14.1), 0.28)
    return Func(fn, (-4.6, -3.4, 9.6), (4.6, 4.2, 14.3))


def _mail(X, Y, Z, a, rad):
    """Rows of mail: staggered studs."""
    p = pick(0.62, 0.95)
    row = np.floor(Z / (p * 0.8))
    u = a * rad / p + 0.5 * (row % 2)
    return pick(0.15, 0.08) * np.cos(math.pi * (u - np.round(u))) * np.cos(math.pi * (Z / (p * 0.8) - row - 0.5))


def _skirt():
    """Mail skirt under the fauld, ending in a ragged edge."""
    def fn(X, Y, Z):
        zz, a, r, rad = _polar(X, Y, Z, 9.6, 14.2, _FX, _FF, _FB)
        rad = rad * 0.93 - 0.05
        low = 8.7 + 0.5 * np.sin(3 * a + 1)
        return smax((r - rad - _mail(X, Y, Z, a, rad)) * 0.75, np.maximum(low - Z, Z - 12), 0.5)
    return Func(fn, (-4.4, -3.4, 7.6), (4.4, 4.2, 12.2))


def _legs(f):
    for s in (-1, 1):
        h, k, a, t = HIP[s], KNEE[s], ANK[s], TOE[s]
        fr = _n(t + A([0, 0, 0.15]))
        # cuisse, fluted, with a stop-rib above the knee
        def cu(q, g, w):
            return rim(q, 0.72, 0.045, 0.24) - pick(0.12, 0.06) * (1 - np.abs(np.sin(3 * g))) * _smoothstep(0.75, 0.65, q)
        f.add(shell(h, k, fr, ((0, 1.75, 1.7, 1.9), (0.35, 1.6, 1.6, 1.7), (0.7, 1.28, 1.3, 1.3), (1.0, 1.12, 1.15, 1.1)), cu, keel=0.22), k=0.12)
        # greave: calf swell behind, sharp shin ridge
        def gr(q, g, w):
            return rim(q, 0.2, 0.045, 0.2) + rim(q, 0.92, 0.05, 0.22) - 0.14 * np.exp(-((np.abs(g) - 1.6) / 0.09) ** 2)
        f.add(shell(k, a, fr, ((0, 1.05, 1.05, 1.05), (0.2, 1.22, 1.15, 1.35), (0.42, 1.28, 1.15, 1.55), (0.75, 0.98, 0.95, 1.05), (1.0, 1.02, 1.0, 0.98)), gr, keel=0.34, keel_w=0.22), k=0.08)
        # poleyn: pointed cap with two lames and a fluted wing on the outer side
        d = _n(_n(k - h) - _n(a - k)) if s > 0 else _n(fr + (0, 0, 0.1))
        ax = _n(fr + 0.5 * d)
        f.add(dome(k + ax * 0.2, ax, (0, 0, 1.0), (1.35, 1.6, 1.45), lames=2, step=0.26, th0=0.7, th1=1.7, ridge=0.1), k=0.06)
        f.add(Cone(k + ax * 1.2, k + ax * 2.15, 0.55, pick(0.31, 0.53)), k=0.2)
        o = _n(np.cross((0, 0, 1.0), fr)) * (1 if np.cross((0, 0, 1.0), fr)[0] * s > 0 else -1)
        for g in (-0.75, 0, 0.75):
            p = k + o * 1.15 - fr * 0.1
            e = _n(-fr * math.cos(g) + A([0, 0, math.sin(g)]))
            f.add(Cone(p, p + e * 1.45 + o * 0.3, pick(0.42, 0.52), pick(0.31, 0.53)), k=0.22)
        # sabaton: lapped plates along the foot to a pointed toe
        g0 = SLAB if s > 0 else 0.0
        sd = A([t[1], -t[0], 0])
        def sab(X, Y, Z, a=a, t=t, sd=sd, g0=g0):
            X, Y, Z = np.broadcast_arrays(X - a[0], Y - a[1], Z - g0)
            q, u = X * t[0] + Y * t[1], X * sd[0] + Y * sd[1]
            w = np.interp(q, (-1.3, -0.6, 0.6, 1.9, 2.9, 3.9), (0.6, 0.95, 1.0, 1.12, 0.8, 0.12))
            hh = np.interp(q, (-1.3, -0.4, 0.8, 1.8, 2.8, 3.9), (1.2, 1.55, 1.45, 0.98, 0.72, 0.42))
            saw = (q / 0.62) % 1
            hh = hh + pick(0.18, 0.14) * lap(1 - saw) * _smoothstep(0.3, 0.7, q) * _smoothstep(3.4, 3.1, q)
            kk = np.sqrt((u / np.maximum(w, 0.1)) ** 2 + np.maximum(Z, 0) ** 2 / hh ** 2)
            dd = (kk - 1) * np.minimum(w, hh) * 0.8
            return smax(smax(dd, -1.35 - q, 0.3), -0.35 - Z, 0.1)
        f.add(Func(sab, a + (-4.4, -4.4, -a[2] + g0 - 0.4), a + (4.4, 3.0, -a[2] + g0 + 2.0)), k=0.08)


def _tassets(f):
    """Two hinged plates hanging from the fauld over the thighs."""
    for s in (-1, 1):
        n = _n(KNEE[s] - HIP[s])
        for j in range(4):
            top = fsurf(s * 0.86, 10.9, 0.05) if s < 0 else HIP[s] + n * 0.9 + _n((0.55, -0.6, 0.75)) * 1.75
            dn = _n(n + (s * 0.12, -0.12, 0)) if s < 0 else _n(n + (0.05, 0, -0.08))
            o = A([s * 0.75, -1.0, 0.0]) if s < 0 else A([0.6, -0.6, 0.8])  # the raised thigh carries its tasset on top
            fr = _n(o - dn * np.dot(o, dn))
            sd = np.cross(dn, fr)
            c = top + dn * (0.35 + 0.88 * j) + fr * (0.25 - 0.02 * j) + (-0.25 if s < 0 else 0, 0, 0)
            R = np.stack([sd, fr, dn], 1) @ rot_matrix(-7, 0, 0)
            w = (1.3 if s < 0 else 1.55) - 0.05 * j - (0.25 if j == 3 else 0)

            def plate(X, Y, Z, c=c, R=R, w=w, j=j):
                u, v, q = _local(X, Y, Z, c, R)
                bow = v + 0.16 * u * u - 0.2 * np.exp(-(u / 0.3) ** 2)  # wraps the thigh, with a crease
                lo = 0.58 - (0.24 * u * u if j == 3 else 0)
                d = smax(np.abs(bow) * 0.93 - pick(0.42, 0.56), smax(np.abs(u) - w, np.abs(q) - lo, 0.25), 0.12)
                rv = np.hypot(np.abs(u) - w + 0.45, q - 0.1) - pick(0.34, 0.36)
                return d * 0.85 if config.FDM else smin(d * 0.85, np.maximum(rv, bow - 0.56), 0.05)
            f.add(Func(plate, c - 2.3, c + 2.3), k=0.05)


def _belt(f):
    def fn(X, Y, Z):
        zz, a, r, rad = _polar(X, Y, Z, 9.6, 14.2, _FX, _FF, _FB)
        z0 = 13.75 - 0.12 * np.cos(a)
        st = 0.1 * np.sqrt(np.clip(1 - ((((a * 7 / math.pi) % 1) - 0.5) / 0.22) ** 2, 0, 1)) * (np.abs(Z - z0) < 0.3)
        return smax((r - rad - 0.42 - st) * 0.8, np.abs(Z - z0) - 0.48, 0.14)
    f.add(Func(fn, (-3.4, -3.0, 13.0), (3.4, 2.9, 14.6)), k=0.04)
    f.apply_ops([(o, p, k * 0.3) for o, p, k in skull_ops(fsurf(0, 13.75, 0.45), scale=0.46, pitch=6)])
    # torn tabard strip under the buckle
    def ty(X, Z):
        z = np.clip(Z, 4.0, 13.4)
        u, g = X - 0.12 * (13.2 - z) - 0.25 * np.sin(0.55 * z), (13.4 - z) / 9
        return np.interp(z, (4, 7, 10.0, 11.5, 13.4), (-3.5, -3.35, -3.1, -2.75, -2.15)) - 0.32 * g * np.cos(3.0 * u + 0.6 * z), u, g

    def tab(X, Y, Z):
        X, Z = np.broadcast_arrays(X, Z)
        y, u, g = ty(X, Z)
        gx = (ty(X + 0.05, Z)[0] - y) / 0.05
        n2 = 1 / (1 + gx * gx)
        _, u, g = ty(X + gx * np.clip(Y - y, -2, 2) * n2, Z)  # edges cut square to the cloth
        w = 1.15 + 0.35 * g
        low = 5.1 + pick(1.7, 0.0) * _smoothstep(0.42, 0.18, np.abs(u - 0.1)) + 0.6 * (u > 0.1)  # torn up the middle
        return smax(np.abs(Y - y) * np.sqrt(n2) - pick(0.44, 0.66), np.maximum(np.abs(u) - w, (low - Z) * 0.6), pick(0.2, 0.3))
    f.add(Func(tab, (-2.4, -4.6, 4.4), (3.8, -1.4, 13.5)), k=0.08)


def _rent(f):
    """The death wound: the breastplate split over the heart side, ribs showing in it."""
    c = bsurf(0.72, 17.3, 0.0)
    nrm = _n(c - (0, 0.2, 17.3))
    u, v, w = frame(nrm)
    d = _n(-u * 0.55 + v * 0.85)
    e = np.cross(w, d)
    R = np.stack([e, w, d], 1)
    ln = pick(2.05, 1.8)
    f.sub(Ellipsoid(c + w * 0.35, (0.78, 1.0, ln), R), k=0.04)
    for q in ((-1.05, -0.35, 0.35, 1.05) if not config.FDM else (-0.7, 0.55)):  # ribs, sunk below the plate
        p = c + d * q - w * 0.42
        f.add(_limb([p - e * 0.95 + d * 0.25 - w * 0.1, p + w * 0.1, p + e * 0.95 - d * 0.25 - w * 0.1], [pick(0.24, 0.36)] * 3, 4), k=0.02)
    for s in (-1, 1):  # torn lips, turned outward in jags
        pts = []
        for i, t in enumerate(np.linspace(-1, 1, 9)):
            q = c + d * t * (ln + 0.05) + e * s * (0.86 * math.sqrt(max(0, 1 - t * t)) + 0.12 * (i % 2))
            nq = _n(q - (0, 0.2, q[2]))
            a = math.atan2(nq[0], -nq[1])
            pts.append(bsurf(a, q[2], 0.0 + 0.2 * (i % 2) * (1 - t * t)))
        f.add(_limb(pts, [pick(0.4, 0.58)] * 9, 3), k=0.06)


def _pauldrons(f):
    for s in (-1, 1):
        up = _n((s * 0.75, -0.12, 0.8)) if s < 0 else _n((s * 0.7, -0.15, 0.85))
        c = SH[s] + (s * 0.15, -0.05, 0.1)
        f.add(dome(c, up, (0, -1.0, 0), (2.1, 2.25, 1.75), lames=pick(3, 2), step=0.25, th0=0.55, th1=1.95), k=0.05)
        # haute-piece: an upstanding guard beside the neck, scalloped and spiked
        q = [c + up * 1.25 + (-s * 0.55, y, 0.25 + 0.25 * math.cos(y)) for y in (-1.5, -0.8, 0.0, 0.8, 1.5)]
        f.add(_limb(q, [pick(0.38, 0.5)] * 5, 5), k=0.12)
        for i, (g, ln) in enumerate(((-0.75, 1.5), (0.0, 2.2), (0.75, 1.6))):  # spikes along the crest
            d = _n(up + (s * 0.35, math.sin(g) * 0.9, 0.1))
            p = c + _n(up + (s * 0.25, math.sin(g) * 1.1, 0)) * 1.6
            f.add(Cone(p, p + d * 0.35, 0.72, 0.62), k=0.08)
            f.add(_limb([p, p + d * ln * 0.6, p + d * ln + (0, 0, 0.35)], [0.55, 0.45, pick(0.31, 0.53)], 4), k=0.05)


def _arms(f):
    for s in (-1, 1):
        sh, e, h = SH[s], EL[s], HAND[s]
        wr = e + (h - e) * 0.8
        out = _n((s, -0.2, 0.1))
        f.add(Cone(sh, e, 1.15, 1.0), k=0.2)
        def mail(q, g, w):
            p = pick(0.62, 0.95)
            return pick(0.13, 0.08) * np.cos(2 * math.pi * w / p) * np.cos(np.round(7.5 / p) * g + math.pi * np.floor(w / p))
        f.add(shell(sh, e, out, ((0.2, 1.2, 1.2, 1.2), (1.0, 1.05, 1.05, 1.05)), mail), k=0.05)
        f.add(shell(sh, e, out, ((0.5, 1.3, 1.3, 1.3), (0.8, 1.16, 1.16, 1.16)), lambda q, g, w: rim(q, 0.55, 0.05, 0.16) + rim(q, 0.76, 0.05, 0.16), keel=0.15), k=0.04)
        # couter: a pointed cup at the elbow with a shell-shaped wing over the inner bend
        bk = _n(_n(e - sh) - _n(h - e))
        f.add(dome(e + bk * 0.1, bk, (0, 0, 1.0), (1.3, 1.3, 1.35), lames=1, step=0.18, th0=0.85, th1=1.75, ridge=0.12), k=0.06)
        f.add(Cone(e + bk * 1.0, e + bk * 2.1, 0.55, pick(0.31, 0.53)), k=0.15)
        # vambrace, then the flared cuff of the gauntlet
        def va(q, g, w):
            return rim(q, 0.3, 0.05, 0.18) - pick(0.1, 0.05) * (1 - np.abs(np.sin(2.5 * g)))
        f.add(shell(e, wr, out, ((0.1, 1.0, 1.0, 1.0), (0.4, 1.08, 1.08, 1.05), (1.0, 0.75, 0.75, 0.75)), va, keel=0.2), k=0.06)

        def cuff(q, g, w):
            return rim(q, 0.54, 0.06, 0.14) - pick(0.12, 0.06) * (1 - np.abs(np.sin(4 * g))) * _smoothstep(1.0, 0.8, q)
        f.add(shell(e, wr, out, ((0.48, 1.38, 1.38, 1.3), (0.75, 1.0, 1.0, 0.98), (1.0, 0.82, 0.82, 0.82)), cuff, keel=0.12, edge=0.3), k=0.04)


# ------------------------------------------------------------------ sword and hands
def _finger(P, r):
    """Armoured finger: lapped plates, one over each bone."""
    ops = []
    for i in range(len(P) - 1):
        ops.append(("add", Cone(P[i], P[i + 1], r * 1.08, r * 0.92), 0.03))
        ops.append(("add", Sphere(P[i], r * 1.17), 0.04))
    return ops


def _sword(f):
    h = HAND[-1]
    w = _n(h - TIP)  # up the sword
    L = np.linalg.norm(h - TIP)
    e = _n(A([1.0, -0.25, 0]) - w * np.dot((1.0, -0.25, 0), w))  # broad direction
    n = np.cross(w, e)
    R = np.stack([e, n, w], 1)
    g0 = L - 1.75  # guard
    P = lambda u, v, q: TIP + R @ A([u, v, q], float)  # noqa: E731
    rng = np.random.default_rng(8)
    nick = [(s, rng.uniform(2.2, g0 - 2.5), rng.uniform(0.18, 0.32)) for s in (-1, 1, -1, 1, 1)]

    def blade(X, Y, Z):
        u, v, q = _local(X, Y, Z, TIP, R)
        au = np.abs(u)
        W = np.interp(q, (0, 1.6, 2.6, g0 - 1.2, g0), (0.25, 0.92, 1.02, 1.2, 1.2))
        T = np.interp(q, (0, 1.6, g0), pick((0.45, 0.6, 0.66), (0.6, 0.72, 0.76)))
        th = T * (1 - 0.48 * np.clip((au / W - 0.35) / 0.65, 0, 1.2))
        ful = pick(0.2, 0.14) * _smoothstep(0.4, 0.3, au) * _smoothstep(3.6, 4.2, q)
        d = smax((np.abs(v) - th + ful) * 0.9, (au - W) * 0.95, 0.1)
        for s, z0, r in nick:
            d = np.maximum(d, r * 1.3 - np.hypot(u - s * (W + 0.35 * r), (q - z0) * 0.8))
        return np.maximum(d, q - g0)
    lo, hi = np.minimum(TIP, P(0, 0, g0)) - 1.5, np.maximum(TIP, P(0, 0, g0)) + 1.5
    f.add(Func(blade, lo, hi), k=0.02)
    # runes, raised in the fuller
    if not config.FDM:
        marks = (((-.3, -.45, -.3, .45), (-.3, .45, .3, .1)), ((0, -.45, 0, .45), (0, .1, .3, .45), (0, .1, -.3, .45)), ((-.3, -.45, .3, .45), (-.3, .45, .3, -.45)),
                 ((.3, -.45, .3, .45), (.3, .0, -.3, -.4)), ((-.3, .0, 0, .45), (.3, .0, 0, .45), (0, .45, 0, -.45)))
        for i, m in enumerate(marks):
            z0 = 4.9 + 1.32 * i
            for s in (-1, 1):
                for x0, a0, x1, a1 in m:
                    f.sub(Cone(P(x0 * 0.9, s * 0.55, z0 + a0), P(x1 * 0.9, s * 0.55, z0 + a1), 0.13), k=0.02)
    # guard: arms drooping toward the blade, ending in claws; a boss in the middle
    r = pick(0.42, 0.55)
    for s in (-1, 1):
        f.add(_limb([P(0, 0, g0), P(s * 1.3, 0, g0 + 0.1), P(s * 2.3, 0, g0 - 0.25), P(s * 2.9, 0, g0 - 1.05)], [0.55, r, r, pick(0.31, 0.53)], 6), k=0.08)
        f.add(Sphere(P(s * 2.3, 0, g0 - 0.2), pick(0.56, 0.66)), k=0.08)
    f.add(Ellipsoid(P(0, 0, g0 - 0.1), (0.8, 0.75, 0.8), R), k=0.1)
    # grip with turns of wire, spiked wheel pommel
    top = g0 + 4.3
    f.add(shell(P(0, 0, g0), P(0, 0, top), n, ((0, 0.45, 0.45, 0.45), (0.5, 0.52, 0.52, 0.52), (1, 0.45, 0.45, 0.45)), lambda q, g, w: pick(0.07, 0.04) * np.cos(2 * math.pi * w / 0.6 + g)), k=0.03)
    f.add(Ellipsoid(P(0, 0, top + 0.35), (0.85, 0.7, 0.72), R), k=0.06)
    f.add(Cone(P(0, 0, top + 0.6), P(0, 0, top + 1.7), 0.5, pick(0.31, 0.53)), k=0.1)
    # right gauntlet: knuckles outward and forward, fingers wrapped round the grip
    fo = _n(h - EL[-1])
    bk = _n(A([-1.0, -0.25, 0.1]) - w * np.dot((-1.0, -0.25, 0.1), w))  # back of the hand
    ft = np.cross(w, bk)
    ft = ft if np.dot(ft, fo) > 0 else -ft
    c = h + bk * 0.35
    f.add(Ellipsoid(c + bk * 0.45 - ft * 0.45, (0.55, 1.05, 1.15), np.stack([bk, ft, w], 1)), k=0.15)
    f.add(Cone(EL[-1] + (h - EL[-1]) * 0.75, c + bk * 0.4 - ft * 0.6, 0.72, 0.7), k=0.2)
    for i in range(4):
        z = 0.95 - 0.6 * i
        q = [h + w * z + bk * (0.85 * math.cos(g)) + ft * (0.92 * math.sin(g)) for g in (0.35, 1.3, 2.3, 3.2)]
        f.apply_ops(_finger(q, pick(0.33, 0.42)))
    f.apply_ops(_finger([h + w * 0.9 - ft * 0.7 + bk * 0.3, h + w * 1.0 - ft * 0.85 - bk * 0.5, h + w * 0.6 + ft * 0.0 - bk * 1.05], pick(0.36, 0.52)))


def _fire_hand(f):
    h = HAND[1]
    fo = _n(h - EL[1])
    up = _n(A([0.05, -0.1, 1.0]) - 0.35 * fo)
    sd = _n(np.cross(fo, up))  # toward the figure's right
    fo = np.cross(up, sd)
    f.add(Ellipsoid(h, (0.95, 1.05, 0.5), np.stack([sd, fo, up], 1)), k=0.15)
    f.add(Cone(EL[1] + (h - EL[1]) * 0.75, h - fo * 0.5, 0.74, 0.66), k=0.2)
    r = pick(0.34, 0.52)
    for i, x in enumerate((-0.95, -0.33, 0.33, 0.95)):
        b = h + sd * x * 0.85 + fo * (0.75 - 0.12 * abs(x))
        d = _n(fo + sd * x * 0.45)
        ln = (0.95, 1.1, 1.05, 0.85)[i]
        f.apply_ops(_finger([b, b + d * 0.75 * ln + up * 0.12, b + d * 1.25 * ln + up * 0.65, b + d * 1.25 * ln + up * 1.3], r))
    f.apply_ops(_finger([h + sd * 0.8 - fo * 0.3, h + sd * 1.45 + fo * 0.05 + up * 0.35, h + sd * 1.55 + fo * 0.35 + up * 1.05], r * 1.05))
    # hellfire: a rolling globe, tongues spiralling up off it to a point
    c = h + fo * 0.35 + up * 2.05
    f.add(Sphere(c, 1.38), k=0.12)
    f.add(Cone(h, c, 0.75, 0.9), k=0.3)
    n = pick(7, 5)
    for i in range(n):
        a0 = 2 * math.pi * i / n
        top = 3.3 + 0.9 * math.sin(2.4 * i)
        P, r = [], []
        for t in np.linspace(0, 1, 8):
            g = a0 + 2.1 * t
            z = -1.0 + top * t
            rr = 1.42 * math.sin(math.pi * min(1, 0.2 + 0.62 * t)) ** 0.8 * (1 - 0.42 * t * t) + 0.35 * t ** 4 * (i % 2)
            P.append(c + A([rr * math.cos(g), rr * math.sin(g), z]) + (0.25 * t, 0.7 * t * t, 0))
            r.append(max(pick(0.31, 0.53), pick(0.5, 0.56) * math.sin(math.pi * (0.22 + 0.72 * t))))
        f.add(_limb(P, r, 5), k=0.08)


# ------------------------------------------------------------------ head
def _head(f):
    L = Local(HC, HR, 1.0)
    # skull: narrow, brow scowling, open jaw
    sk = [("add", L.ell((0, 0.2, 0.1), (1.45, 1.75, 1.6)), 0),
          ("add", L.ell((0, -1.15, -0.7), (0.98, 0.8, 0.95)), 0.35)]
    for s in (-1, 1):
        sk += [("add", L.ell((s * 1.0, -1.05, -0.42), (0.42, 0.55, 0.28)), 0.15),  # cheekbone
               ("add", L.cone((s * 0.12, -1.62, 0.2), (s * 1.1, -1.25, 0.52), 0.26, 0.24), 0.12)]  # scowling brow
    for s in (-1, 1):
        sk += [("sub", L.ell((s * 0.55, -1.72, -0.12), (0.42, 0.55, 0.34), rot_matrix(0, -s * 16, 0)), 0.05)]
    sk += [("sub", L.cone((0, -1.98, -0.5), (0, -1.98, -0.85), 0.1, 0.2), 0.05),
           ("add", L.ell((0, -1.0, -2.0), (0.82, 0.78, 0.42)), 0.12),  # jaw
           ("sub", L.ell((0, -1.8, -1.55), (0.62, 0.55, 0.13)), 0.04)]
    if not config.FDM:
        for i in range(6):
            g = (i - 2.5) * 0.3
            for z, zz in ((-1.18, -1.48), (-1.95, -1.66)):
                sk.append(("add", L.cone((0.88 * math.sin(g), -1.05 - 0.82 * math.cos(g), z), (0.88 * math.sin(g), -1.08 - 0.82 * math.cos(g), zz), 0.13, 0.1), 0.02))
    for s in (-1, 1):  # embers
        sk.append(("add", L.sphere((s * 0.55, -1.42, -0.12), 0.23), 0.02))
    f.apply_ops(sk)

    # helm: a bowl with comb and brow peak, open over the face, cheek pieces running down to points
    def helm(X, Y, Z):
        x, y, z = _local(X, Y, Z, L.c, L.R)
        zz = np.clip(z, -3.2, 3)
        rx = np.interp(zz, (-3.2, -2.2, -0.8, 0.4), (2.25, 1.95, 1.85, 1.95))
        ryb = np.interp(zz, (-3.2, -2.2, -0.8, 0.4), (2.9, 2.35, 2.1, 2.25))
        up = np.maximum(z - 0.4, 0) / 1.85
        ry = np.where(y < 0, 1.95, ryb)
        k = np.sqrt((x / rx) ** 2 + (y / ry) ** 2 + up ** 2)
        d = (k - 1) * 1.8
        d = d - 0.36 * np.exp(-(x / 0.26) ** 2) * _smoothstep(0.2, 0.9, z)  # comb
        d = d + pick(0.1, 0.05) * np.exp(-((np.abs(x) - 0.85) / 0.12) ** 2) * _smoothstep(0.9, 1.3, z)
        saw = lap(((-z - 0.9) / 0.7) % 1)
        d = d - 0.2 * saw * _smoothstep(-0.9, -1.1, z) * _smoothstep(0.1, 0.7, y)  # neck lames
        ax = 1.9 * np.arctan2(np.abs(x), -y)  # measured round the bowl, so that the edges are cut square to it
        # opening: Y-shaped, brow edge dipping to the nose, cheek edges closing toward the chin
        side = np.interp(z, (-2.6, -1.5, -0.6, 0.2, 0.7), pick((0.64, 0.75, 1.06, 1.46, 1.44), (0.55, 0.66, 0.95, 1.4, 1.4)))
        brow = 0.32 + 0.38 * ax
        op = smax(ax - side, z - brow, 0.1)
        edge = np.exp(-(np.abs(op - 0.16) / 0.17) ** 2) * (y < -0.2)
        d = d - pick(0.17, 0.1) * edge
        d = np.maximum(d, -np.maximum(op, y + 0.1))
        low = np.where(y < -0.2, -2.35 - pick(0.7, 0.45) * np.exp(-((ax - 1.15) / 0.55) ** 2), -2.75 - 0.15 * y)
        return smax(d * 0.8, low - z, 0.22)
    f.add(Func(helm, L.c - 3.9, L.c + 3.9), k=0.03)
    # crown: a jewelled band with spikes, tallest at the sides
    def band(X, Y, Z):
        x, y, z = _local(X, Y, Z, L.c, L.R)
        g = np.arctan2(x, -y)
        z0 = 0.98 + 0.12 * np.cos(2 * g)
        up = np.maximum(z - 0.4, 0) / 1.85
        d = (np.sqrt((x / 1.95) ** 2 + (y / np.where(y < 0, 1.95, 2.25)) ** 2 + up ** 2) - 1) * 1.8
        return smax(d - 0.36, np.abs(z - z0) - 0.36, 0.1) * 0.85
    f.add(Func(band, L.c - 2.9, L.c + 2.9), k=0.03)
    n = 9
    for i in range(n):
        g = 2 * math.pi * i / n
        ln = 0.95 + 1.3 * abs(math.sin(g)) ** 3 + (0.75 if i == 0 else 0)
        ry = 1.95 if math.cos(g) > 0 else 2.25
        p = A([1.98 * math.sin(g), -(ry + 0.03) * math.cos(g), 1.05])
        o = A([math.sin(g), -math.cos(g), 0])
        f.add(_limb([L.p(p), L.p(p + o * 0.5 + (0, 0, ln * 0.55)), L.p(p + o * 0.75 + (0, 0, ln + 0.3))], [pick(0.46, 0.58), pick(0.36, 0.52), pick(0.31, 0.53)], 5), k=0.05)
        if not config.FDM:
            f.add(Sphere(L.p(p + o * 0.3), 0.26), k=0.03)
    return L


# ------------------------------------------------------------------ cape
# lower edge of the cape: (across the cloth -6..6, height); tatters with blunt ends, as points print as slivers
HEM = ((-6.0, 3.2), (-4.9, 2.9), (-4.4, 4.8), (-3.9, 4.8), (-3.3, 1.0), (-2.2, 0.8), (-1.75, 3.4), (-1.3, 3.4), (-0.8, 0.2), (0.5, 0.0),
       (1.7, -0.3), (2.9, -0.3), (3.3, 2.7), (3.7, 2.7), (4.1, 0.4), (5.4, 0.7), (6.0, 1.6))


def _cape(f):
    """A sheet y = S(u, z), u the coordinate across the cloth, blown toward +x as it falls."""
    hx, hz = zip(*HEM)

    def S(x, z):
        g = np.clip((18.8 - z) / 18.0, 0, 1)
        u = x - 3.0 * g ** 1.6 + 0.9 * np.sin(3.2 * g)
        half = 3.0 + 2.9 * g
        y = 2.35 + 4.1 * g ** 1.25 + 0.5 * np.sin(2.8 * g + 0.4)
        y = y - pick(0.055, 0.04) * (1 - 0.5 * g) * u * u
        am = pick(0.95, 0.85) * np.clip(g * 2.2, 0.12, 1)
        y = y + am * pick(0.85, 0.62) * np.sin(1.75 * u * (3.7 / half) + 0.9 * np.sin(2.2 * g) + 0.5) + pick(0.14, 0.0) * am * np.sin(4.1 * u * 3.7 / half + 2.0 * g + 1)
        return y, u, half

    def fn(X, Y, Z):
        # nearest point (x, z) of the sheet, by projecting on its tangent plane: edges, holes and tears
        # are then cut square to the cloth, and it keeps its thickness in the folds
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, z = X, Z
        e = 0.05
        for _ in range(pick(1, 3)):  # the thicker FDM sheet needs more than the first-order step
            y0 = S(x, z)[0]
            gx, gz = (S(x + e, z)[0] - y0) / e, (S(x, z + e)[0] - y0) / e
            nf = 1 / np.sqrt(1 + gx * gx + gz * gz)
            dist = (Y - y0 - gx * (X - x) - gz * (Z - z)) * nf  # signed, positive behind
            dl = np.clip(dist, -2.5, 2.5) * nf
            x, z = X + gx * dl, Z + gz * dl
        _, u, half = S(x, z)
        v = u * 6.0 / half  # -6..6 across the cloth
        t = pick(0.45, 0.68) + 0.08 * _smoothstep(6, 16, z)
        hem = np.interp(v, hx, hz)
        ed = np.maximum((np.abs(u) - half) * 0.9, (hem - z) * 0.42)
        slit = 0.05 + 0.12 * (8.5 - z) - np.abs(v - 1.0 - 0.1 * z)  # long tear
        ed = np.maximum(ed, np.where(z < 8.5, slit * 0.8, -9))
        for v0, z0, a, b in ((-3.0, 7.2, 0.55, 1.05), (3.6, 6.0, 0.5, 0.95), (-1.3, 5.4, 0.4, 0.7))[:pick(3, 2)]:
            ed = np.maximum(ed, (1 - np.hypot((v - v0) / a, (z - z0 - 0.3 * (v - v0)) / b)) * a * 0.9)
        d = np.abs(dist) - t
        # raised on the outer face: a border down each side and a black sun, the knight's old arms
        rel = pick(0.14, 0.0) * _smoothstep(0.1, 0.0, np.abs(half - 0.62 - np.abs(u)) - 0.13)
        a, b = u - 0.1, z - 13.2
        q, g = np.hypot(a, b), np.arctan2(a, b)
        ray = np.abs(((g / (2 * math.pi) * 10) % 1) - 0.5) * 2 * math.pi * q / 10
        sun = np.minimum(np.abs(q - 1.2) - 0.19, np.maximum(ray - 0.42 * np.clip((2.35 - q) / 1.0, 0, 1), np.maximum(1.15 - q, q - 2.35)))
        rel = np.maximum(rel, pick(0.26, 0.24) * _smoothstep(0.09, -0.05, sun))
        wear = pick(0.07, 0.0) * np.sin(9.0 * u * 3.7 / half + 3 * np.sin(0.8 * z)) * _smoothstep(9.5, 6.0, z)
        d = d - (rel + wear) * (dist > 0)
        return smax(d, ed, 0.2) * 0.9
    f.add(Func(fn, (-7.6, 0.6, -0.4), (10.4, 10.9, 19.0)), k=0.05)
    # rolled collar of the cape across the shoulders
    f.add(_limb([SH[-1] + (0.2, 1.2, 0.8), A([-1.9, 2.3, 18.9]), A([0, 2.5, 18.9]), A([1.9, 2.3, 18.9]), SH[1] + (-0.2, 1.2, 0.8)], [0.6, 0.72, 0.75, 0.72, 0.6], 6), k=0.25)


# ------------------------------------------------------------------ base
def _ground(f, seed):
    def fl(X, Y, Z):
        X, Y = np.broadcast_arrays(X, Y)
        r = np.hypot(X, Y)
        return Z - heightfield("flagstone", X, Y, seed) * np.clip((11.3 - r) / 0.9, 0, 1)
    f.add(Func(fl, (-12, -12, -0.7), (12, 12, 0.8)), k=0.06)
    # tomb slab, split across: the near half under the boot, the far half slipped and tilted
    ns = Noise3(1.3, seed)
    def slab(c, R, e, cut):
        def fn(X, Y, Z):
            u, v, w = _local(X, Y, Z, c, R)
            d = smax(np.maximum(np.abs(u) - e[0], np.abs(v) - e[1]), np.abs(w) - e[2], 0.12)
            top = _smoothstep(e[2] - 0.35, e[2] - 0.1, w)
            bev = np.maximum(np.abs(u) - e[0] + 0.5, np.abs(v) - e[1] + 0.5)
            d = d + pick(0.13, 0.0) * np.exp(-(bev / 0.12) ** 2) * top  # sunk border
            d = d + 0.05 * ns(X, Y, Z)
            return np.maximum(d, cut(u, v)) * 0.85
        m = float(np.linalg.norm(e)) + 0.2
        return Func(fn, A(c) - m, A(c) + m)
    R1 = rot_matrix(0, 0, 14)
    c1 = A([4.6, -4.6, 1.0])
    f.add(slab(c1, R1, (3.3, 4.3, 1.32), lambda u, v: v - 2.9 - 0.45 * np.sin(2.2 * u) - 0.25 * np.sin(5 * u)), k=0.06)
    # cross carved on the near half
    P = lambda u, v, z=1.36: c1 + R1 @ A([u, v, z])  # noqa: E731
    for a, b in (((1.75, -3.2), (1.75, 1.6)), ((0.75, -2.0), (2.6, -2.0))):
        f.add(Box((P(*a) + P(*b)) / 2, (abs(a[0] - b[0]) / 2 + pick(0.36, 0.55), abs(a[1] - b[1]) / 2 + pick(0.36, 0.7), pick(0.3, 0.22)), 0.08, R1), k=pick(0.03, 0.2))
    # headstone: gothic arch, leaning
    R2 = rot_matrix(-9, 7, 24)
    c2 = A([-7.6, 5.0, 0.0])
    def stone(X, Y, Z):
        u, v, w = _local(X, Y, Z, c2, R2)
        au = np.abs(u)
        arch = np.hypot(au + 2.1, np.maximum(w - 3.9, 0)) - 4.1  # two arcs meeting in a point
        d = smax(np.where(w > 3.9, arch, au - 2.0), np.abs(v) - 0.72, 0.12)
        fr = _smoothstep(-0.45, -0.62, np.where(w > 3.9, arch, au - 2.0)) * (w > 1.0) * _smoothstep(0.5, 0.62, np.abs(v))
        d = d + pick(0.2, 0.0) * fr
        d = np.maximum(d, 0.75 - np.hypot(u - 2.0, (w - 5.0)))  # broken shoulder
        ck = np.abs(u + 0.5 - 0.35 * np.sin(1.7 * w) + 0.3 * (w - 3)) - 0.1
        d = d + 0.18 * _smoothstep(0.08, 0, ck) * (w < 4.4) * (w > 0.8)
        return np.maximum(d + pick(0.05, 0.03) * ns(X, Y, Z), -0.8 - w) * 0.85
    f.add(Func(stone, c2 - (3.6, 3.2, 0.7), c2 + (3.6, 3.4, 8.2)), k=0.1)
    q = lambda u, w, v=-0.62: c2 + R2 @ A([u, v, w])  # noqa: E731
    for a, b in (((0, 2.6), (0, 5.2)), ((-0.75, 4.3), (0.75, 4.3))):
        f.add(Cone(q(*a), q(*b), pick(0.33, 0.6)), k=0.05)
    # rubble
    for x, y, r in ((-4.8, 3.3, 0.7), (-10.0, 2.6, 0.6), (0.2, -8.7, 0.7), (-0.3, -7.6, 0.5), (9.3, 1.6, 0.8), (8.2, 2.4, 0.55), (-9.6, -1.2, 0.6)):
        f.add(Box((x, y, r * 0.45), (r, r * 0.8, r * 0.7), 0.12, rot_matrix(12 * x, 9 * y, 40 * x)), k=0.06)
    # skull by the slab, and a dead hand clawing out of a broken flagstone
    f.apply_ops([(o, p, k * pick(0.5, 1.0)) for o, p, k in skull_ops(A([-9.0, 0.8, 1.0]), yaw=-35, pitch=-14, scale=0.74)])
    b = A([-3.0, -7.6, 0.0])
    f.add(Ellipsoid(b, (1.9, 1.7, 0.75)), k=0.3)
    for i in range(6):
        g = i * 1.05 + 0.3
        f.add(Box(b + (1.6 * math.cos(g), 1.5 * math.sin(g), 0.45), (0.62, 0.5, 0.4), 0.1, rot_matrix(25 * math.sin(g), -25 * math.cos(g), 57 * g)), k=0.05)
    r = pick(0.34, 0.5)
    w0 = b + (0.1, 0.1, 2.5)
    for s in (-1, 1):
        f.add(Cone(b + (s * 0.42, 0, 0), w0 + (s * 0.3, 0, 0), r, r), k=0.05)
    f.add(Ellipsoid(w0 + (0, -0.05, 0.1), (0.62, 0.42, 0.42)), k=0.1)  # wrist bones
    def bones(P, r):
        for i in range(len(P) - 1):
            f.add(Cone(P[i], P[i + 1], r, r), k=0.03)
            f.add(Sphere(P[i + 1], r * (1.18 if i < len(P) - 2 else 1.0)), k=0.04)
    for x in (-1, -0.36, 0.36, 1):  # hand bones fanned with gaps between them
        p0 = w0 + (x * 0.4, -0.05, 0.2)
        p1 = p0 + (x * 0.75, -0.2, 1.15 - 0.15 * abs(x))
        p2 = p1 + (x * 0.4, -0.35, 1.05 - 0.2 * abs(x))
        p3 = p2 + (x * 0.05, -0.85, 0.15)
        bones([p0, p1, p2, p3, p3 + (0, -0.4, -0.7)], pick(0.31, 0.53))
    p0 = w0 + (0.4, -0.2, 0.1)
    bones([p0, p0 + (1.0, -0.4, 0.25), p0 + (1.45, -1.1, 0.75), p0 + (1.3, -1.6, 0.9)], pick(0.31, 0.53))


# ------------------------------------------------------------------ build
def build(seed=4013):
    global HEAD_TOP
    _, H, R_top = base_dims(META["diam"])
    f = Field((-R_top, -R_top, -0.7), (R_top, R_top, 27.6), config.vox(0.08))
    _ground(f, seed)
    f.add(Ellipsoid((0, 0.6, 12), (2.9, 2.1, 2.4)))
    _legs(f)
    f.add(_skirt(), k=0.05)
    f.add(_fauld(), k=0.03)
    _tassets(f)
    f.add(_cuirass(), k=0.04)
    _belt(f)
    _rent(f)
    _cape(f)
    _arms(f)
    _pauldrons(f)
    f.add(Cone((0, 0.2, 19.2), HC - (0, -0.2, 1.4), 1.15, 1.1), k=0.2)
    f.add(shell((0, 0.25, 19.2), (0, 0.0, 21.0), (0, -1, 0), ((0, 1.75, 1.6, 1.75), (1, 1.35, 1.3, 1.4)), lambda q, g, w: 0.18 * lap(1 - (w / 0.6) % 1)), k=0.05)  # gorget
    L = _head(f)
    _sword(f)
    _fire_hand(f)
    if config.FDM:
        f.d -= 0.07  # grow every surface a little, as the roster's FDM_GROW does
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.12)).astype(np.float32)
    f.fill_voids()
    m = f.to_manifold()
    HEAD_TOP = float(L.p((0, 0, 2.3))[2])
    m = bevel_base(META["diam"]) + m.translate((0, 0, H))
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-5:])
        m = max(parts, key=lambda q: q.volume())
    return no_specks(m.simplify(config.vox(0.004)))


def measure_height(m):
    """Top of the helm's bowl above the base top (crown spikes excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/death_knight.py",
#  "items": [
#   {"id": "detail:death_knight", "name": "Death Knight", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/death_knight.jpg", "hp_note": "Undead knight", "engraved": "Undead knight",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["undead"],
#     "environment": ["ruins", "tomb"],
#     "features": ["broken tomb", "burning eyes", "rent breastplate", "skull face", "spiked helm", "tattered cape"],
#     "gear": ["cape", "crowned helm", "tabard"],
#     "pose": ["boot on a broken tomb slab, greatsword planted, hellfire in the raised hand"],
#     "race": ["death knight"],
#     "role": ["warrior"],
#     "weapons": ["greatsword", "hellfire orb"]}}
#  ]}
# ///

"""Hone-onna, Medium, 25 mm base: the bone woman of Japanese folklore (the Botan Doro peony-lantern tale), the ghost
of a woman who returns each night to her lover, who sees a beautiful woman; anyone else sees only a skeleton in a fine
kimono.

Second detail pass, sculpted from scratch:
- Pose: stepping down from her own grave, lantern held out before her in the right hand, the left stretched out palm up
  to beckon the next lover.
- Body: the kimono has slipped off her left shoulder and shows the ribs, breastbone, collarbones, spine and shoulder
  blade; the skirt falls open over the shin bones and a bony foot on a high clog.
- Head: a skull with deep sockets, cheekbones and parted teeth under a full court hairdo of combed strands, with a comb,
  peony pins and locks that have come loose.
- Dress: a long-sleeved kimono with doubled collars, deep folds, peonies on skirt and sleeves, a broad obi with a cord,
  a great bow behind and a train that spills off the grave.
- Lantern: a ribbed paper lantern crowned with a peony, with two paper streamers.
- Base: the stone grave platform with a cracked, leaning headstone, three grave tablets, an incense bowl and fallen
  peonies. Her last lover, already bones, claws out of the earth and holds on to her hem.
In FDM there are fewer, thicker ribs, fingers and strands, and the small relief is left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base, heightfield
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.gray_ooze import _curve
from detailed.rusalka import _limb
from detailed.tengu import Sheet, _fist, _folded

META = {"name": "Hone-onna", "diam": 25.0, "size": "M", "height": 27.7, "color": (200, 190, 175)}
TAGS = {"category": "monster", "race": "hone_onna", "creature_type": "undead", "role": "ghost",
        "weapons": [], "gear": ["peony lantern", "geta"], "armor": "none",
        "features": ["skeleton", "bare ribs", "fine kimono", "hair ornaments", "peony lantern", "gravestone", "clutching skeleton"],
        "pose": "stepping down from her grave, lantern held out, one bony hand beckoning"}
HEAD_TOP = None
A = np.array
PLINTH = 2.3  # top of the grave platform
PELVIS = A([0.0, 0.9, 13.0])
TORSO = Local((0.15, 0.1, 17.9), rot_matrix(9, 5, 8))
HEAD = Local((-0.25, -1.0, 23.3), rot_matrix(8, -9, -10))
HAND_R = A([-4.9, -3.7, 18.7])
POLE = _n(A([-0.42, -0.55, 0.62]))
HAND_L = A([5.6, -5.3, 16.4])
RIB = A([2.05, 1.5, 2.6])
CLOTH = A([2.55, 2.0, 3.1])
CUT_N, CUT_O = _n(A([0.7, -0.3, 0.62])), 0.1  # the kimono is gone on the positive side of this plane


# ------------------------------------------------------------------ parts
def _bone(f, a, b, r, k=0.04, knob=1.35):
    """Long bone: a shaft with flared ends."""
    a, b = A(a, float), A(b, float)
    r = max(r, config.fdm_pick(0.32, 0.5))
    e = r * (knob if not config.FDM else 1.15)
    f.add(_limb([a, a * 0.8 + b * 0.2, a * 0.2 + b * 0.8, b], [e, r, r, e], 4), k=k)


def _peony(f, c, n, r, full=True):
    """Peony: rings of cupped petals round a heart, facing n. full=False is low relief on cloth."""
    pick = config.fdm_pick
    n = _n(n)
    u = _n(np.cross(n, (0.21, 0.35, 0.9)))
    v = np.cross(n, u)
    c = A(c, float)
    t = pick(0.31, 0.48) if full else pick(0.3, 0.46)
    rings = ((7, 0.68, 0.42, 0.05, 25), (5, 0.36, 0.36, 0.3, 52)) if full else ((6, 0.62, 0.4, 0.0, 8),)
    if full:
        f.add(Ellipsoid(c, (r * 0.75, r * 0.75, r * 0.4), np.stack([u, v, n], 1)), k=0.05)
    for j, (m, d, w, z, tilt) in enumerate(rings):
        for i in range(m):
            a = 2 * math.pi * (i + 0.5 * j) / m
            o, s = u * math.cos(a) + v * math.sin(a), v * math.cos(a) - u * math.sin(a)
            q = math.radians(tilt)
            d1, n1 = o * math.cos(q) + n * math.sin(q), n * math.cos(q) - o * math.sin(q)
            f.add(Ellipsoid(c + o * r * d + n * r * z, (r * 0.44, max(r * w, t), t), np.stack([d1, s, n1], 1)), k=0.02)
    f.add(Sphere(c + n * (r * 0.42 if full else 0.08), max(r * 0.27, pick(0.27, 0.4))), k=0.03)


def _hand(f, wr, d, pn, r, spread=1.0, curl=0.5, L=1.0, side=1):
    """Open skeletal hand from the wrist wr along d; pn is the way the palm faces, side the thumb side."""
    pick = config.fdm_pick
    d = _n(d)
    pn = _n(A(pn, float) - d * float(np.dot(pn, d)))
    s = np.cross(pn, d) * side
    f.add(Ellipsoid(wr + d * 0.3, (0.62, 0.7, 0.45), np.stack([d, s, pn], 1)), k=0.06)
    m = pick(4, 3)
    for i in range(m):
        q = (i / (m - 1) - 0.5) * 2
        o = _n(d + s * q * 0.34 * spread)
        l1 = L * (1.0 - 0.13 * q * q)
        k1 = wr + d * 0.4 + s * q * 0.5 + o * 1.45 * l1
        c = curl * (1.0 + 0.35 * q)
        o2 = _n(o + pn * 0.5 * c)
        o3 = _n(o + pn * 1.5 * c)
        k2 = k1 + o2 * 1.15 * l1
        k3 = k2 + o3 * 0.9 * l1
        k4 = k3 + _n(o + pn * 2.4 * c) * 0.65 * l1
        f.add(_limb([wr + d * 0.3 + s * q * 0.42, k1, k2, k3, k4], [r, r, r * 0.97, r * 0.95, pick(0.29, 0.5)], 4), k=0.03)
        if not config.FDM:
            for p in (k1, k2, k3):
                f.add(Sphere(p, r * 1.24), k=0.05)
    p = wr + d * 0.4 + s * 0.5
    f.add(_limb([p, p + d * 0.7 + s * 0.8 + pn * 0.15, p + d * 1.55 + s * 1.05 + pn * 0.45, p + d * 2.2 + s * 1.0 + pn * 0.9], [r * 1.05, r * 1.1, r, pick(0.29, 0.5)], 4), k=0.04)


# ------------------------------------------------------------------ skeleton
def _ribs(f, L, rad, m, lo=-0.75, hi=0.8, core=0.8):
    """Rib cage in the frame L: m pairs of ribs sloping down to the breastbone over a recessed core."""
    pick = config.fdm_pick
    r = pick(0.32, 0.52)
    f.add(L.ell((0, 0.05, 0), rad * core), k=0.0)
    for i in range(m):
        z = rad[2] * (hi + (lo - hi) * i / (m - 1))
        w = math.sqrt(max(1 - (z / rad[2]) ** 2, 0.1))
        w = max(w, 0.62)
        for s in (-1, 1):
            P = []
            stop = 0.12 if i < m - 1 else 0.75
            for t in np.linspace(0, 1, 9):
                a = math.pi * (1 - t) + stop * t  # back to front
                P.append(L.p((s * rad[0] * w * math.sin(a), -rad[1] * w * math.cos(a), z - rad[2] * 0.2 * t ** 1.3 + 0.12 * math.sin(math.pi * t))))
            f.add(_limb(P, [r] * 9, 3), k=0.05)
    f.add(_limb([L.p((0, -rad[1] * 0.72, rad[2] * 0.68)), L.p((0, -rad[1] * 0.98, rad[2] * 0.25)), L.p((0, -rad[1] * 0.98, -rad[2] * 0.35))], [pick(0.44, 0.58), pick(0.4, 0.56), pick(0.38, 0.55)], 5), k=0.06)


def _body(f):
    pick = config.fdm_pick
    T = TORSO
    _ribs(f, T, RIB, pick(6, 4))
    # spine up to the skull
    P = [T.p((0, 1.35, -2.6)), T.p((0, 1.5, 0)), T.p((0, 1.05, 2.2)), T.p((0, 0.2, 3.3)), HEAD.p((0, 0.7, -0.9))]
    Q = _curve(P, 40)
    f.add(_limb(P, [pick(0.5, 0.6)] * 5), k=0.06)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))])
    for q in np.arange(0.4, s[-1] - 0.3, 0.8):
        i = int(np.searchsorted(s, q))
        t = _n(Q[min(i + 1, len(Q) - 1)] - Q[max(i - 1, 0)])
        f.add(Ellipsoid(Q[i], (0.68, 0.62, 0.3), np.stack([_n(np.cross((0, 1.0, 0.01), t)), np.cross(t, _n(np.cross((0, 1.0, 0.01), t))), t], 1)), k=0.06)
        if q < s[-1] * 0.62 and not config.FDM:
            f.add(Cone(Q[i], Q[i] + T.R @ A([0, 0.75, -0.3]), 0.36, 0.3), k=0.05)
    for s in (-1, 1):  # collarbones, shoulder blade, shoulder
        f.add(_limb([T.p((s * 0.3, -1.15, 1.95)), T.p((s * 1.2, -1.2, 2.35)), T.p((s * 2.0, -0.55, 2.3)), T.p((s * 2.65, -0.1, 2.35))], [pick(0.38, 0.5), pick(0.32, 0.48), pick(0.32, 0.48), pick(0.4, 0.5)], 5), k=0.05)
        f.add(T.ell((s * 1.35, 1.35, 1.0), (0.85, 0.34, 1.3), rot_matrix(-8, s * 14, -s * 24)), k=0.06)
        f.add(_limb([T.p((s * 0.75, 1.75, 1.35)), T.p((s * 1.6, 1.45, 1.9)), T.p((s * 2.6, 0.35, 2.4))], [pick(0.3, 0.44), pick(0.32, 0.46), pick(0.42, 0.5)], 5), k=0.05)
        f.add(T.sphere((s * 2.65, 0.05, 2.05), 0.62), k=0.08)


# ------------------------------------------------------------------ kimono
def _skirt_r(a, z):
    """Half widths of the skirt at azimuth a (0 = front, positive toward its left)."""
    zs = (PLINTH - 1, PLINTH + 0.6, 4.5, 7.5, 10.5, 12.6, 14.6, 16.0)
    rx = np.interp(z, zs, (5.0, 4.5, 3.75, 3.05, 2.85, 2.8, 2.2, 2.3))
    ry = np.interp(z, zs, (4.6, 4.1, 3.4, 2.75, 2.4, 2.25, 1.8, 1.85))
    return 1 / np.sqrt((np.sin(a) / rx) ** 2 + (np.cos(a) / ry) ** 2)


def _skirt_c(z):
    t = np.clip((z - PLINTH) / 11.0, 0, 1)
    return 0.0 + 0.35 * np.sin(math.pi * t), 1.25 - 0.4 * t - 0.55 * np.sin(math.pi * t)


def _skirt_folds(a, z):
    """Relief of the skirt: deep folds that fall from the hips and drift round toward the forward knee."""
    pick = config.fdm_pick
    g = np.clip((13.6 - z) / 9.0, 0, 1)
    aw = a + 0.16 * np.sin(2 * a + 0.6) + 0.12 * np.sin(5 * a) + 0.12 * np.sin(0.45 * z + 2 * a) + 0.05 * (z - 8) * np.sin(a)
    main = np.sqrt(np.sin(6.5 * aw + 0.5) ** 2 + 0.03) - 0.62
    fine = np.sin(19 * aw + 1.6 * np.sin(0.6 * z))
    hem = pick(0.2, 0.0) * np.exp(-((z - PLINTH - 0.75) / 0.42) ** 2)
    return pick(1.0, 0.7) * g ** 0.7 * 1.3 * main + pick(0.09, 0.0) * fine * g ** 0.5 + hem


SLIT = -0.3


def _slit(z):
    return SLIT + 0.018 * (z - PLINTH), 0.8 * np.clip((9.6 - z) / 7.0, 0, 1) ** 1.25


def _skirt(f):
    pick = config.fdm_pick

    def fn(X, Y, Z):
        cx, cy = _skirt_c(Z)
        x, y = X - cx, Y - cy
        r, a = np.sqrt(x * x + y * y), np.arctan2(x, -y)
        w = np.exp(-((r / 1.6) ** 4))  # keep the axis clean
        return smax((r - _skirt_r(a, Z) - _skirt_folds(a, Z) * (1 - w)) * 0.65, Z - 15.6, 0.2)
    f.add(Func(fn, (-6.6, -5.5, 0.6), (6.8, 7.6, 15.8)), k=0.1)
    # the skirt falls open over the forward leg

    def gap(X, Y, Z):
        cx, cy = _skirt_c(Z)
        x, y = X - cx, Y - cy
        r, a = np.sqrt(x * x + y * y), np.arctan2(x, -y)
        a0, w = _slit(Z)
        return smax(smax((np.abs(a - a0) - w) * np.maximum(r, 0.6) * 0.8, 0.9 - r, 0.3), np.maximum(Z - 9.5, PLINTH + 0.1 - Z), 0.2)
    f.sub(Func(gap, (-6.6, -5.5, PLINTH), (5, 2.0, 9.6)), k=0.25)
    for s in (-1, 1):  # turned edges of the opening
        P = []
        for z in np.linspace(9.6, PLINTH + 0.45, 7):
            a0, w = _slit(z)
            a = a0 + s * (w + 0.06)
            cx, cy = _skirt_c(z)
            r = max(_skirt_r(a, z) + float(_skirt_folds(a, z)) * 0.6 - 0.15, 1.5)
            P.append(A([cx + r * math.sin(a), cy - r * math.cos(a), z]))
        f.add(_limb(P, [pick(0.4, 0.55)] + [pick(0.42, 0.56)] * 6, 5), k=0.3)


def _train(f):
    """The hem trails behind her, over the edge of the platform and onto the ground."""
    def fn(u, v):
        b = 2 * v - 1
        w = 3.3 + 1.9 * u
        L = 7.6 * u
        z = np.interp(L, (0, 1.2, 2.6, 3.6, 4.6, 7.6), (5.4, 3.5, 2.75, 2.35, 1.0, 0.65))
        x = -0.4 - 1.5 * u + b * w
        y = 3.2 + L * (1 - 0.13 * b * b)
        return x, y, z + 0.42 * np.sin(8.2 * b + 1.4 * u + 0.4) * (0.35 + 0.65 * u) + 0.1 * np.sin(3 * L)
    f.add(Sheet(fn, config.fdm_pick(0.46, 0.6), 11.0), k=0.3)
    P = [A([float(q) for q in fn(A(1.0), A(v))]) for v in np.linspace(0.0, 1, 14)]
    f.add(_limb(P, [config.fdm_pick(0.58, 0.68)] * 14, 4), k=0.1)  # padded hem


def _legs(f):
    pick = config.fdm_pick
    for (kn, an, yaw) in ((A([-1.35, -0.9, 8.6]), A([-1.75, -2.0, 4.35]), -12), (A([0.7, 0.2, 8.6]), A([0.55, -0.4, 4.3]), 8)):
        d = _n(np.cross(an - kn, (0, 1.0, 0)))
        _bone(f, kn, an, 0.42)
        if not config.FDM:
            _bone(f, kn + d * 0.62 - A([0, 0, 0.5]), an + d * 0.42, 0.3)
        r = math.radians(yaw)
        F = Local((an[0] + 0.55 * math.sin(r), an[1] - 0.55 * math.cos(r), PLINTH - 0.05), rot_matrix(0, 0, yaw))
        f.add(F.box((0, 0, 1.12), (0.88, 1.75, pick(0.34, 0.5)), 0.15), k=0.0)
        for y in (-0.8, 0.8):
            f.add(F.box((0, y, 0.45), (0.82, pick(0.34, 0.5), 0.75), 0.08), k=0.05)
        f.add(_limb([an, F.p((0, 0.75, 1.7))], [0.55, 0.5]), k=0.1)  # heel
        m = pick(4, 3)
        for i in range(m):
            q = (i / (m - 1) - 0.5) * 2
            f.add(_limb([an + A([0, -0.1, -0.1]), F.p((q * 0.42, -0.5, 1.95)), F.p((q * 0.62, -1.25, 1.65)), F.p((q * 0.66, -1.85, 1.5))], [0.36, pick(0.3, 0.42), pick(0.3, 0.42), pick(0.29, 0.42)], 4), k=0.03)


def _bodice(f):
    """Upper kimono, slipped off the left shoulder, with its doubled collar along the edge."""
    pick, T = config.fdm_pick, TORSO
    noise = Noise3(1.3, 5)

    def fn(X, Y, Z):
        q = (X - T.c[0], Y - T.c[1], Z - T.c[2])
        x, y, z = (T.R[0, i] * q[0] + T.R[1, i] * q[1] + T.R[2, i] * q[2] for i in range(3))
        e = np.sqrt((x / CLOTH[0]) ** 2 + (y / CLOTH[1]) ** 2 + (z / CLOTH[2]) ** 2)
        g = (e - 1) * 1.9
        fold = np.abs(np.sin(2.1 * (x * 0.55 + z * 0.9) + 0.5 * noise(X, Y, Z)))
        g = g + pick(0.24, 0.1) * (np.sqrt(fold) - 0.6) * np.clip((e - 0.7) * 5, 0, 1)
        return smax(g, x * CUT_N[0] + y * CUT_N[1] + z * CUT_N[2] - CUT_O, 0.1) * 0.85
    f.add(Func(fn, T.c - 3.7, T.c + 3.7), k=0.08)
    for j, (sc, o, r) in enumerate(((1.0, CUT_O - 0.1, pick(0.46, 0.55)), (0.9, CUT_O + 0.4, pick(0.34, 0.5)))):
        D = CLOTH * sc
        m = D * CUT_N
        h = o / np.linalg.norm(m)
        m = _n(m)
        u = _n(np.cross(m, (0, 1.0, 0.0)))
        v = np.cross(m, u)
        P = [T.p(D * (h * m + math.sqrt(1 - h * h) * (u * math.cos(t) + v * math.sin(t)))) for t in np.linspace(0, 2 * math.pi, 25)]
        f.add(_limb(P, [r] * 25, 3), k=0.05)


def _obi(f):
    pick = config.fdm_pick
    c, R = A([0.18, 0.72, 14.75]), rot_matrix(5, 3, 6)
    L = Local(c, R)

    def fn(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        x, y, z = (R[0, i] * q[0] + R[1, i] * q[1] + R[2, i] * q[2] for i in range(3))
        e = np.sqrt((x / 2.6) ** 2 + (y / 2.2) ** 2)
        band = pick(0.1, 0.0) * np.sin(2 * math.pi * z / 0.75 + 0.6 * np.sin(3 * np.arctan2(x, y)))
        return smax((e - 1) * 2.2 - band, np.abs(z) - 1.35, 0.25) * 0.85
    f.add(Func(fn, c - 3.1, c + 3.1), k=0.06)
    ring = [L.p((2.68 * math.sin(a), -2.28 * math.cos(a), 0.12 * math.sin(a))) for a in np.linspace(0, 2 * math.pi, 33)]
    f.add(_limb(ring, [pick(0.33, 0.45)] * 33, 2), k=0.04)  # cord
    f.add(L.ell((0.25, -2.42, 0), (0.55, 0.42, 0.5)), k=0.05)
    for s in (-1, 1):  # its tassels
        f.add(_limb([L.p((0.25, -2.4, -0.1)), L.p((0.25 + s * 0.4, -2.55, -1.2)), L.p((0.25 + s * 0.5, -2.65, -2.5))], [pick(0.33, 0.48), pick(0.33, 0.5), pick(0.42, 0.55)], 4), k=0.04)
    # great bow behind: two drooping loops, a knot and two long ends
    for s in (-1, 1):
        K = Local(L.p((s * 2.0, 2.75, 0.2)), R @ rot_matrix(0, s * 24, s * 14))

        def loop(X, Y, Z, K=K, s=s):
            q = (X - K.c[0], Y - K.c[1], Z - K.c[2])
            x, y, z = (K.R[0, i] * q[0] + K.R[1, i] * q[1] + K.R[2, i] * q[2] for i in range(3))
            t = np.clip((x * s + 2.0) / 4.0, 0, 1)
            h = 0.65 + 1.35 * np.sin(math.pi / 2 * t)
            g = smax(np.abs(z) - h, np.abs(x) - 2.0, 0.5)
            pl = pick(0.1, 0.0) * np.abs(np.sin(2.6 * z / (0.45 + 0.55 * t)))
            return smax(g, np.abs(y) - 0.55 - 0.45 * np.sin(math.pi * np.clip(t, 0.05, 1) ** 0.8) + pl, 0.3) * 0.8
        f.add(Func(loop, K.c - 2.9, K.c + 2.9), k=0.08)
        if not config.FDM:  # the open mouth of the loop
            f.sub(K.ell((s * 2.0, 0, 0), (0.5, 0.2, 0.8)), k=0.25)
    for s, ln in ((-1, 7.2), (1, 6.2)):
        p0 = L.p((s * 0.5, 2.5, 0))

        def tail(u, v, p0=p0, s=s, ln=ln):
            b = (2 * v - 1) * (0.75 + 0.45 * u)
            return p0[0] + s * (0.3 + 1.0 * u) + b, p0[1] + 0.3 + 1.7 * u + 0.35 * np.sin(5 * u + s) + 0.12 * np.cos(4 * b), p0[2] - ln * u + 0.3 * b * u * s
        f.add(Sheet(tail, pick(0.36, 0.54), 7.5), k=0.1)
    f.add(L.box((0, 2.95, 0.15), (0.72, 0.68, 1.05), 0.3), k=0.08)


def _sleeve(f, el, cuff, ln, blow, seed):
    """Long hanging sleeve (furisode) below the forearm el-cuff; returns its surface function."""
    pick = config.fdm_pick
    d = _n(cuff - el)
    side = _n(np.cross(d, (0, 0, -1.0)))

    def fn(u, v):
        h = ln * (0.86 + 0.14 * u) * v
        w = (0.5 * np.sin(6.5 * u + 1.6 * v + seed) + 0.15 * np.sin(13 * u + seed)) * v ** 0.7
        sq = 1 - 0.12 * v
        return tuple(el[k] + (cuff[k] - el[k]) * (0.5 + (u - 0.5) * sq) + (-h if k == 2 else 0) + blow[k] * v ** 1.5 + side[k] * w for k in range(3))
    f.add(Sheet(fn, pick(0.5, 0.62), 9.0), k=0.25)
    E = [(1, v) for v in np.linspace(0.0, 1, 7)] + [(u, 1) for u in (0.75, 0.5, 0.25, 0.0)]
    f.add(_limb([A([float(q) for q in fn(A(float(u)), A(float(v)))]) for u, v in E], [pick(0.6, 0.68)] * len(E), 4), k=0.08)
    return fn, side


def _arms(f):
    pick, T = config.fdm_pick, TORSO
    # right: sleeved, lantern pole held out in front
    sh, el = T.p((-2.45, 0.1, 1.9)), A([-5.0, -0.6, 16.4])
    d = _n(HAND_R - el)
    cuff = el + d * 2.3
    f.add(_folded([sh, sh * 0.5 + el * 0.5, el], [1.25, 1.2, 1.15], [0.05, 0.16, 0.2], 7, 1.0, 1), k=0.4)
    f.add(_folded([el, cuff], [1.15, 1.3], [0.2, 0.08], 7, -0.8, 2), k=0.3)
    sl = [_sleeve(f, el + A([0.3, 0.5, -0.2]), cuff, 8.6, A([0.6, 1.4, 0]), 0.4)]
    f.sub(Cone(cuff - d * 0.3, cuff + d * 1.5, pick(0.6, 0.45), pick(0.75, 0.5)), k=0.2)
    x = _n(np.cross(d, (0, 0, 1.0)))
    wr = HAND_R - d * 0.75
    for s in ((-1, 1) if not config.FDM else (0,)):
        _bone(f, el + x * s * 0.35, wr + x * s * 0.33, pick(0.32, 0.55))
    # left: bare to the elbow, where the slipped sleeve has caught; palm up
    sh, el = T.p((2.7, 0.0, 2.0)), A([5.0, -0.5, 15.1])
    d = _n(HAND_L - el)
    _bone(f, sh, el, 0.42)
    x = _n(np.cross(d, (0, 0, 1.0)))
    for s in ((-1, 1) if not config.FDM else (0,)):
        _bone(f, el + x * s * 0.35, HAND_L + x * s * 0.33, pick(0.32, 0.55))
    hang = el + A([0.0, 0.4, -0.2])
    P = [T.p((2.1, 0.9, -1.4)), T.p((2.7, 0.9, -1.2)), hang + A([-0.6, 0.6, 0.4]), hang + d * 1.0]
    f.add(_folded(P, [0.95, 0.9, 1.0, 1.05], [0.1, 0.2, 0.22, 0.1], 7, 1.5, 3), k=0.3)
    sl.append(_sleeve(f, hang + A([0, 0.2, 0]), hang + d * 1.9, 8.8, A([1.2, 1.2, 0]), 2.1))
    for q in (-0.35, 0.45, 1.2):  # rucked cloth
        f.add(Torus(hang + d * q, _n(d + A([0.1, 0.2 * q, 0.2])), pick(0.95, 0.9), pick(0.34, 0.5)), k=0.15)
    _hand(f, HAND_L, d + A([0, 0, 0.12]), A([0.0, 0.25, 1.0]), pick(0.32, 0.54), 1.15, 0.45, 1.05, -1)
    return sl


# ------------------------------------------------------------------ head
def _skull(f, L, lod=1.0):
    """Skull facing -y in L, about 3.6 wide and 4.5 tall, jaw parted."""
    pick = config.fdm_pick
    fr = lambda q: max(q * L.s, pick(0.34, 0.6))  # noqa: E731
    ops = [("add", L.ell((0, 0.35, 0.55), (1.72, 1.95, 1.65)), 0.0), ("add", L.ell((0, -0.75, -0.45), (1.12, 1.0, 1.15)), 0.35),
           ("add", L.ell((0, -1.35, -1.05), (0.72, 0.6, 0.5)), 0.2)]
    for s in (-1, 1):
        ops += [("add", _limb([L.p((s * 0.7, -1.3, -0.62)), L.p((s * 1.25, -1.05, -0.5)), L.p((s * 1.6, -0.3, -0.25)), L.p((s * 1.62, 0.4, -0.15))], [fr(0.36), fr(0.38), fr(0.32), fr(0.32)], 5), 0.1),
                ("add", _limb([L.p((s * 0.22, -1.6, 0.62)), L.p((s * 0.8, -1.5, 0.92)), L.p((s * 1.35, -0.95, 0.5))], [fr(0.24), fr(0.26), fr(0.24)], 5), 0.2),
                ("sub", L.ell((s * 0.68, -1.6, 0.2), (0.54, 0.75, 0.52), rot_matrix(0, s * 12, 0)), 0.05),
                ("sub", L.cone((s * 0.66, -1.5, 0.2), (s * 0.5, -0.15, -0.5), 0.46, 0.3), 0.05),
                ("sub", L.ell((s * 1.55, -0.45, 0.1), (0.25, 0.4, 0.4)), 0.12),
                ("sub", L.cone((s * 0.13, -2.0, -0.62), (s * 0.05, -1.75, -0.28), 0.17, 0.13), 0.03),
                ("add", _limb([L.p((s * 1.32, 0.05, -0.9)), L.p((s * 1.2, -0.3, -1.85)), L.p((s * 0.75, -1.1, -2.2)), L.p((0, -1.5, -2.3))], [fr(0.36), fr(0.4), fr(0.42), fr(0.46)], 6), 0.12)]
    if not config.FDM:
        ops.append(("sub", L.ell((0, -1.6, -1.62), (0.75, 0.9, 0.2)), 0.05))
    m = pick(6, 3)
    w = pick(0.17, 0.33)
    for i in range(m if L.s >= 1 or not config.FDM else 0):  # teeth
        b = (i - (m - 1) / 2) * pick(0.3, 0.6)
        y = -1.93 + 0.5 * b * b
        ops += [("add", L.box((b, y, -1.33), (w, 0.3, 0.26), 0.06), pick(0.02, 0.12)), ("add", L.box((b * 0.95, y + 0.1, -1.96), (w, 0.3, 0.24), 0.06), pick(0.02, 0.12))]
    f.apply_ops(ops)


def _hair(f, rng):
    L, pick = HEAD, config.fdm_pick
    r = pick(0.33, 0.52)
    lk = lambda P, rr=r, k=0.04, e=None: f.add(_limb([L.p(q) for q in P], [rr] * (len(P) - 1) + [e or rr], 6), k=k)  # noqa: E731
    # padding under the strands, then the skull, so that it leaves the sockets clear
    f.add(L.ell((0, 0.75, 1.35), (1.75, 1.75, 1.4)), k=0.1)
    for s in (-1, 1):
        f.add(L.ell((s * 1.7, 0.45, 0.45), (0.7, 1.35, 0.95)), k=0.15)
    f.add(L.ell((0, 2.0, 0.2), (1.35, 0.9, 1.35)), k=0.15)
    _skull(f, L)
    n = pick(11, 7)
    for i in range(n):  # swept up from the brow
        b = -1 + 2 * i / (n - 1)
        lk([(1.5 * b, -0.95 + 0.75 * b * b, 1.75 - 0.6 * b * b), (1.75 * b, -0.95 + 0.6 * b * b, 2.35 - 0.5 * b * b), (1.45 * b, 0.0, 2.75 - 0.4 * b * b), (0.55 * b, 1.1, 2.7)])
    m = pick(7, 4)
    for s in (-1, 1):  # wings over the ears
        for i in range(m):
            q = i / (m - 1)
            z = 1.35 - 1.75 * q
            lk([(s * 1.5, -0.6 + 0.2 * q, z * 0.8 + 0.2), (s * (2.15 + 0.3 * math.sin(math.pi * q)), 0.1, z), (s * (2.2 + 0.3 * math.sin(math.pi * q)), 1.0, z), (s * 1.35, 1.95, z + 0.1), (s * 0.5, 2.3, z * 0.5 + 0.9)])
    m = pick(8, 5)
    for i in range(m):  # drawn up from the nape
        b = -1 + 2 * i / (m - 1)
        lk([(1.0 * b, 1.3, -1.2), (1.25 * b, 2.5 - 0.3 * b * b, -0.85), (1.3 * b, 2.95 - 0.5 * b * b, 0.2), (0.95 * b, 2.35, 1.5), (0.4 * b, 1.4, 2.5)])
    # topknot: a tied loop folded forward
    f.add(L.ell((0, 0.85, 3.3), (0.95, 1.55, 0.7)), k=0.1)
    m = pick(6, 4)
    for i in range(m):
        b = -1 + 2 * i / (m - 1)
        lk([(0.5 * b, 1.5, 2.6), (1.05 * b, 2.35, 3.2), (1.15 * b, 1.6, 3.95 - 0.35 * b * b), (0.95 * b, 0.3, 4.05 - 0.35 * b * b), (0.8 * b, -0.6, 3.4), (0.4 * b, -0.35, 2.8)])
    f.add(_limb([L.p((0.95 * math.sin(a) * 1.25, 0.75, 3.35 + 0.95 * math.cos(a))) for a in np.linspace(0, 2 * math.pi, 17)], [pick(0.33, 0.46)] * 17, 3), k=0.05)
    # comb: a half-moon with teeth lines
    C = Local(L.p((0, -0.95, 2.75)), L.R @ rot_matrix(-22, 0, 0))

    def comb(X, Y, Z):
        q = (X - C.c[0], Y - C.c[1], Z - C.c[2])
        x, y, z = (C.R[0, i] * q[0] + C.R[1, i] * q[1] + C.R[2, i] * q[2] for i in range(3))
        cut = pick(0.09, 0.0) * np.sin(2 * math.pi * x / 0.6) * np.clip(1 - z, 0, 1)
        return smax(np.sqrt((x / 1.15) ** 2 + (z / 0.8) ** 2) * 0.9 - 0.9, np.abs(y) - pick(0.46, 0.6) + cut, 0.12) * 0.9
    f.add(Func(comb, C.c - 1.6, C.c + 1.6), k=0.03)
    # pins with peonies and falls of beads
    for s, z in ((-1, 2.35), (1, 2.5)):
        c = L.p((s * 2.0, -0.2, z - 0.45))
        _peony(f, c, L.R @ A([s * 0.8, -0.75, 0.35]), pick(0.98, 1.1))
        for a in ((18, 40) if not config.FDM else (28,)):
            t = math.radians(a)
            p, q = L.p((s * 1.0, 0.5, 2.6)), L.p((s * (1.0 + 2.9 * math.cos(t)), 0.35, 2.6 + 2.9 * math.sin(t)))
            f.add(Cone(p, q, pick(0.3, 0.5)), k=0.03)
            f.add(Ellipsoid(q, (0.42, pick(0.36, 0.5), 0.5), L.R), k=0.04)
        f.add(_limb([c + A([s * 0.45, -0.1, -0.5]), c + A([s * 0.7, -0.1, -1.4]), c + A([s * 0.65, 0.0, -2.4])], [pick(0.28, 0.46)] * 3, 5), k=0.03)
        for i in range(pick(3, 0)):
            f.add(Sphere(c + A([s * (0.68 - 0.02 * i), -0.08, -1.0 - 0.7 * i]), 0.36), k=0.03)
    # locks come loose
    for P, e in ((((1.75, -0.4, 0.4), (2.25, -0.45, -0.8), (2.0, -0.7, -1.9), (2.5, -0.9, -3.0)), 0.3),
                 (((1.6, 1.2, -0.2), (2.2, 1.6, -1.6), (1.9, 1.7, -3.2), (2.6, 2.2, -5.0)), 0.3),
                 (((-1.75, -0.4, 0.4), (-2.2, -0.5, -0.9), (-1.95, -0.7, -2.2), (-2.4, -1.0, -3.4)), 0.3),
                 (((0.6, 2.3, -0.8), (0.9, 2.9, -2.2), (0.4, 2.6, -4.0), (0.8, 3.0, -5.8), (0.5, 2.7, -7.2)), 0.3),
                 (((-0.5, 2.3, -0.8), (-0.5, 2.8, -2.4), (-1.0, 2.5, -4.2), (-0.6, 2.8, -5.6)), 0.3),
                 (((0.1, 2.3, -0.9), (0.3, 3.0, -2.6), (-0.2, 2.9, -4.4), (0.2, 3.3, -6.6)), 0.3)):
        P = [L.p(q) for q in P]
        f.add(_limb(P, [pick(0.42, 0.56)] * (len(P) - 1) + [pick(e + 0.04, 0.54)], 6), k=0.06)


# ------------------------------------------------------------------ lantern
def _lantern(f):
    pick = config.fdm_pick
    rh = config.r_haft(0.4)
    a, b = HAND_R - POLE * 2.2, HAND_R + POLE * 4.2
    tip = b + A([-0.25, -0.75, -0.15])
    f.add(_limb([a, b], [rh, rh]), k=0.03)
    f.add(_limb([b, b + A([-0.15, -0.45, 0.25]), tip, tip + A([0, 0, -0.7])], [rh, pick(0.42, 0.5), pick(0.4, 0.5), pick(0.4, 0.5)], 5), k=0.05)
    f.add(Sphere(a, rh + 0.18), k=0.05)
    c = tip + A([0, 0, -5.3])
    top = c + A([0, 0, 2.55])
    f.add(_limb([tip, top], [pick(0.45, 0.55)] * 2), k=0.05)

    def body(X, Y, Z):
        r, z = np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2), Z - c[2]
        w = 1.95 * np.sqrt(np.clip(1 - (z / 2.9) ** 2, 0.02, 1)) + pick(0.13, 0.0) * (np.abs(np.sin(math.pi * z / 0.62)) - 0.5)
        return smax((r - w) * 0.85, np.abs(z) - 2.0, 0.1)
    f.add(Func(body, c - 2.4, c + 2.4), k=0.02)
    for s in (-1, 1):  # lacquered caps
        z = c + A([0, 0, 2.05 * s])
        f.add(Torus(z, (0, 0, 1), 1.18, pick(0.36, 0.5)), k=0.03)
        f.add(Ellipsoid(z, (1.25, 1.25, 0.45)), k=0.03)
    _peony(f, top + A([0, 0, 0.35]), (0, -0.25, 1.0), 1.55)
    for i in range(3):  # leaves
        t = -1.6 + 2.1 * i
        o = A([math.cos(t), math.sin(t), -0.35])
        f.add(_limb([top + A([0, 0, 0.1]), top + o * 1.2, top + o * 1.95], [0.4, pick(0.5, 0.55), pick(0.29, 0.48)], 4), k=0.04)
    for t in (-90, 15, 160):  # peonies painted on the paper
        q = math.radians(t)
        o = A([math.cos(q), math.sin(q), 0])
        _peony(f, c + o * 1.93 + A([0, 0, 0.1 if t != 15 else -0.4]), o, 0.95, False)
    for s in (-1, 1):  # paper streamers
        def st(u, v, s=s):
            w = (2 * v - 1) * 0.42
            return c[0] + s * 0.75 + w + 0.35 * np.sin(4.5 * u + s) * u, c[1] + 0.1 + 0.9 * u ** 1.4 + 0.25 * np.sin(6 * u + 2 * s), c[2] - 2.1 - (4.4 + 0.7 * s) * u
        f.add(Sheet(st, pick(0.33, 0.52), 5.5), k=0.06)


# ------------------------------------------------------------------ grave
def _ground(R, seed):
    def fn(X, Y, Z):
        h = heightfield("earth", X, Y, seed)
        q = np.clip((R - 0.25 - np.sqrt(X * X + Y * Y)) / 0.8, 0, 1)
        return (Z - 0.05 - h * q) * 0.8
    return Func(fn, (-R, -R, -0.7), (R, R, 1.0))


def _stone(c, e, R, seed, r=0.12, rough=0.09):
    """Dressed stone block with a weathered skin and chipped edges."""
    b = Box(c, e, r, R)
    n1, n2 = Noise3(1.1, seed), Noise3(0.45, seed + 1)

    def fn(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        p = [np.abs(R[0, i] * q[0] + R[1, i] * q[1] + R[2, i] * q[2]) - e[i] for i in range(3)]
        s = np.sort(np.stack(np.broadcast_arrays(*p)), 0)
        edge = np.clip((s[1] + s[2] + 0.7) / 0.7, 0, 1)
        nz = n1(X, Y, Z)
        return (b(X, Y, Z) + rough * nz + 0.04 * n2(X, Y, Z) + 0.45 * edge * np.clip(nz - 0.25, 0, 1)) * 0.85
    lo, hi = b.bbox()
    return Func(fn, lo - 0.2, hi + 0.2)


def _grave(g, seed):
    pick = config.fdm_pick
    I = np.eye(3)
    # platform of four slabs round the filled middle
    g.add(_stone(A([0.2, 1.7, 0.4]), A([6.9, 6.1, 0.75]), rot_matrix(0, 0, 3), seed), k=0.05)
    for i, (x, y, ex, ey) in enumerate(((-2.95, -0.95, 2.85, 2.55), (2.85, -0.95, 3.05, 2.55), (-3.4, 4.3, 2.35, 2.6), (2.6, 4.3, 3.3, 2.6))):
        g.add(_stone(A([x, y, 1.6]), A([ex, ey, PLINTH - 1.6]), rot_matrix(0, 0, 3), seed + 2 + i), k=0.03)
    # leaning headstone with a cracked corner
    R = rot_matrix(-7, 9, -6)
    L = Local((5.0, 6.3, PLINTH), R)
    g.add(_stone(L.p((0, 0, 0.3)), A([2.2, 1.75, 0.75]), R, seed + 9), k=0.05)
    g.add(_stone(L.p((0, 0, 5.0)), A([1.5, 1.15, 4.3]), R, seed + 10), k=0.05)
    g.add(_stone(L.p((0, 0, 9.1)), A([1.2, 0.9, 0.6]), R, seed + 11, 0.4), k=0.4)
    if not config.FDM:
        for i, z in enumerate((7.7, 6.2, 4.7, 3.2)):  # worn characters (they spell nothing)
            for (x0, z0, x1, z1) in ((-0.6, 0.35, 0.6, 0.42), (0, 0.6, 0.05, -0.55), (-0.55, -0.45, -0.1, 0.1), (0.1, 0.05, 0.6, -0.5))[i % 2:]:
                g.sub(Cone(L.p((x0, -1.2, z + z0)), L.p((x1, -1.2, z + z1)), 0.13), k=0.04)
    P = [L.p(q) for q in ((1.7, -1.3, 7.0), (0.9, -1.25, 6.4), (1.0, -1.25, 5.6), (0.2, -1.25, 5.3))]
    g.sub(_limb(P, [pick(0.26, 0.3), 0.2, 0.18, 0.1], 3), k=0.05)
    g.sub(L.cone((1.9, -1.5, 9.4), (1.9, 1.5, 9.1), 0.75, 0.65), k=0.1)  # broken corner
    # grave tablets with notched tops
    for i, (x, y, h, tl) in enumerate(((-8.7, 4.7, 9.0, -7), (-7.2, 6.7, 11.0, 3), (-5.0, 8.7, 9.6, 9))):
        S = Local((x, y, 0.0), rot_matrix(-3, tl, 38))
        w, t = pick(0.72, 0.8), pick(0.36, 0.52)
        g.add(S.box((0, 0, h / 2 - 0.4), (w, t, h / 2 + 0.6), 0.06), k=0.04)
        g.add(S.cone((0, 0, h), (0, 0, h + 0.75), w * 0.8, pick(0.4, 0.55)), k=0.05)
        for z in (h - 0.5, h - 1.4):
            for s in (-1, 1):
                g.sub(S.cone((s * (w + 0.1), -1, z), (s * (w + 0.1), 1, z), 0.26), k=0.03)
        for j in range(pick(6, 0)):
            g.sub(S.cone((-0.25 + 0.15 * (j % 2), -t - 0.03, h - 2.3 - 0.85 * j), (0.3, -t - 0.03, h - 2.55 - 0.85 * j), 0.12), k=0.03)
    # incense bowl
    c = A([-3.9, -8.3, 0.2])
    g.add(Ellipsoid(c + A([0, 0, 0.75]), (1.25, 1.25, 0.95)), k=0.05)
    g.add(Torus(c + A([0, 0, 1.45]), (0, 0, 1), 0.98, pick(0.35, 0.56)), k=0.05)
    g.sub(Ellipsoid(c + A([0, 0, 1.95]), (0.85, 0.85, 0.6)), k=0.05)
    for i, (x, y) in enumerate(((-0.25, 0.1), (0.3, -0.05), (0.0, 0.35))[:pick(3, 1)]):
        g.add(Cone(c + A([x, y, 0.8]), c + A([x * 2.0, y * 1.6, 3.2 + 0.4 * i]), pick(0.32, 0.6)), k=0.03)
    # fallen peonies and petals
    for x, y, n, r in ((-0.6, -8.6, (0.2, -0.5, 1), 1.35), (-8.4, -4.6, (-0.3, -0.3, 1), 1.3), (1.6, -10.0, (0.3, -0.3, 1), 0.95)):
        q = g.surface_point(A([x, y, -0.4]), (0, 0, 1.0), 4.0)
        if q is not None:
            _peony(g, q + A([0, 0, 0.35]), n, r)
    rng = np.random.default_rng(seed)
    for i in range(pick(12, 6)):
        a, r = rng.uniform(0, 6.28), rng.uniform(7.0, 10.8)
        q = g.surface_point(A([r * math.cos(a), r * math.sin(a), -0.4]), (0, 0, 1.0), 2.4)
        if q is not None:
            g.add(Ellipsoid(q + A([0, 0, 0.1]), (0.62, 0.42, pick(0.3, 0.45)), rot_matrix(rng.uniform(-15, 15), rng.uniform(-15, 15), rng.uniform(0, 360))), k=0.03)


def _lover(f, seed):
    """Her last lover: a skeleton to the ribs in the earth, one hand in her hem, the other dragging at the ground."""
    pick = config.fdm_pick
    noise = Noise3(0.8, seed)

    def mound(X, Y, Z):
        q = np.sqrt(((X - 6.3) / 3.7) ** 2 + ((Y + 5.2) / 3.4) ** 2 + ((Z - 0.0) / 1.15) ** 2)
        return ((q - 1) * 1.2 + 0.16 * noise(X, Y, Z)) * 0.8
    f.add(Func(mound, (2.2, -9.0, -0.6), (10.4, -1.4, 1.6)), k=0.25)
    for i in range(11):  # clods
        a = 0.57 * i
        f.add(Sphere(A([6.3 + 3.1 * math.cos(a), -5.2 + 2.8 * math.sin(a), 0.45]), 0.42 + 0.14 * (i % 3)), k=0.08)
    T = Local((6.5, -5.4, 2.3), rot_matrix(16, -14, 42))
    _ribs(f, T, A([1.75, 1.25, 2.1]), pick(5, 3), -0.6, 0.8, 0.86)
    H = Local(T.p((-0.1, -0.7, 3.7)), rot_matrix(0, 0, -78) @ rot_matrix(-30, 8, 0), 0.85)
    f.add(_limb([T.p((0, 1.0, 0.5)), T.p((0, 0.6, 2.0)), H.p((0, 0.6, -0.6))], [pick(0.5, 0.6)] * 3), k=0.06)
    _skull(f, H)
    for i in range(pick(6, 4)):  # what is left of his hair
        b = -1 + 2 * i / (pick(6, 4) - 1)
        f.add(_limb([H.p((1.1 * b, 0.6, 2.0 - 0.4 * b * b)), H.p((1.5 * b, 2.2, 1.2)), H.p((1.6 * b, 2.6, -0.6 - 0.5 * (i % 2)))], [pick(0.38, 0.58), pick(0.38, 0.58), pick(0.34, 0.56)], 5), k=0.08)
    for s in (-1, 1):
        f.add(_limb([T.p((s * 0.25, -0.95, 1.5)), T.p((s * 1.1, -0.9, 1.85)), T.p((s * 2.1, -0.05, 1.7))], [pick(0.32, 0.48)] * 3, 5), k=0.05)
    sh1, sh2 = T.p((2.1, 0, 1.6)), T.p((-2.1, 0, 1.6))
    if sh1[1] < sh2[1]:
        sh1, sh2 = sh2, sh1
    # hand in the hem
    el, wr = A([7.6, -1.7, 3.9]), A([5.6, -1.0, 4.4])
    _bone(f, sh1, el, 0.38)
    _bone(f, el, wr, 0.38)
    _hand(f, wr, A([-1.0, 0.45, -0.1]), A([-0.2, 0.3, -1.0]), pick(0.31, 0.54), 0.9, 0.75, 0.85, 1)
    # hand on the ground
    el, wr = A([5.2, -8.0, 2.9]), A([3.6, -8.2, 1.2])
    _bone(f, sh2, el, 0.38)
    _bone(f, el, wr, 0.38)
    _hand(f, wr, A([-1.0, -0.05, -0.12]), A([0, 0, -1.0]), pick(0.31, 0.54), 1.2, 0.3, 0.85, 1)


def _pattern(f, sleeves):
    """Peonies woven into skirt and sleeves."""
    if config.FDM:
        return
    for a, z, r in ((0.75, 4.6, 1.0), (1.45, 6.4, 0.9), (-1.65, 5.0, 1.0), (0.45, 8.0, 0.8), (-1.25, 8.6, 0.8), (2.1, 8.4, 0.85), (-2.3, 7.4, 0.9), (1.2, 10.4, 0.7), (-0.6, 11.0, 0.65), (2.0, 4.6, 0.9)):
        cx, cy = _skirt_c(z)
        d = A([math.sin(a), -math.cos(a), 0])
        q = f.surface_point(A([cx, cy, z]) + d * 1.2, d, 4.6)
        if q is not None:
            _peony(f, q - d * 0.13, d + A([0, 0, 0.12]), r, False)
    for fn, side in sleeves:
        for u, v, r in ((0.6, 0.86, 0.85), (0.35, 0.62, 0.7), (0.72, 0.42, 0.65)):
            p = A([float(q) for q in fn(A(u), A(v))])
            for s in (-1, 1):
                _peony(f, p + side * s * 0.4, side * s, r, False)


def build(seed=5757):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    f = Field((-R, -R, -0.7), (R, R, 30.0), config.vox(0.088))
    g = Field((-R, -R, -0.7), (R, R, 15.0), f.h)
    g.add(_ground(R_top, seed))
    _grave(g, seed)
    _legs(f)
    _skirt(f)
    _legs(f)
    _train(f)
    _body(f)
    _bodice(f)
    _obi(f)
    sl = _arms(f)
    _pattern(f, sl)
    _hair(f, rng)
    _lantern(f)
    _fist(f, HAND_R, POLE, A([-0.2, 0.75, 0.5]), config.r_haft(0.4), 1)
    _lover(f, seed)
    s = (slice(None), slice(None), slice(0, g.d.shape[2]))
    f.d[s] = -smax(-f.d[s], -g.d, 0.08)
    # ---- trim to the base
    X, Y, Z = f.grid()
    q = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = smax(f.d, q - (R_top - 0.12 + (R - R_top) * np.clip((Z - 0.4) / 2.0, 0, 1)), 0.12).astype(np.float32)
    f.fill_voids()
    m = bevel_base(META["diam"]) + f.to_manifold().translate((0, 0, H))
    HEAD_TOP = float(HEAD.p((0, 1.0, 4.4))[2])
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-5:])
        m = max(parts, key=lambda p: p.volume())
    return m.simplify(config.vox(0.006))


def measure_height(m):
    """Top of the hairdo above the base top (pins and lantern pole excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hone_onna.py",
#  "items": [
#   {"id": "detail:hone_onna", "name": "Hone-onna", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.7, "preview": "dnd-minis/previews/detail/hone_onna.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["tomb"],
#     "features": ["bare ribs", "clutching skeleton", "fine kimono", "gravestone", "hair ornaments", "peony lantern", "skeleton"],
#     "gear": ["geta", "peony lantern"],
#     "origin": ["japanese"],
#     "pose": ["stepping down from her grave, lantern held out, one bony hand beckoning"],
#     "race": ["hone_onna"],
#     "role": ["ghost"]}}
#  ]}
# ///

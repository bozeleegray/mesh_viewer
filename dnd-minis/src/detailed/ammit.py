"""Ammit, Large, 50 mm base: the Devourer of the Dead of Egyptian myth, who waits beside the scales of judgment to eat
the hearts of the unworthy. Head of a crocodile, maned forequarters of a lion, hindquarters of a hippopotamus.

Detail pass: a body of its own. It was the Lion (`lion.py`) with a small snout on a ball of a head and a swollen rump.
- Head: long crocodile jaws gaping wide, teeth standing outside the lips, tongue, raised lidded eyes and nostrils, keeled
  scutes. It rises out of a striped headcloth with two lappets on the chest.
- Forequarters of a lion: a mane of separate locks over neck and shoulders, a short coat, clawed paws. The left paw
  pins a heart that has failed the weighing.
- Hindquarters of a hippopotamus: barrel rump and sagging belly in creased bare hide, pillar legs with four broad
  toenails, a short flat tail with a bristle tip.

Base: the Hall of Two Truths. Squared paving inside a ring of incised hieroglyphs. The balance stands on a stepped plinth
with Thoth's baboon on top; the heart sinks, the feather of Maat rises. Four canopic jars with the heads of the sons of
Horus (man, baboon, jackal, falcon), the stump of a papyrus-bundle column and one of its fallen drums.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import gaussian_filter, label

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise2, Noise3, Sphere, rot_matrix, smax
from detailed.bodyfur import LockFur
from detailed.canine import FurRegion, _n, fur_pass, paw_ops
from detailed.folk import Torus
from detailed.sobek import Flat
from detailed.thunderbird import _feather, _grad, _limb

META = {"name": "Ammit", "diam": 50.0, "size": "L", "height": 24.0, "color": (150, 120, 80)}
TAGS = {"category": "monster", "race": "ammit", "creature_type": "monstrosity", "role": "devourer",
        "weapons": ["bite", "claws"], "gear": ["scales of judgment", "canopic jars"], "armor": "none",
        "features": ["crocodile head", "mane", "hippo hindquarters", "teeth", "headcloth", "hieroglyphs"],
        "pose": "jaws agape beside the scales, a paw on a condemned heart"}
HEAD_TOP = None
BAND = 22.0  # radius of the middle of the hieroglyph ring


# ------------------------------------------------------------------ hieroglyphs: plan distances in a cell of about 2.4 mm
def _seg(u, v, a, b, r):
    bx, by = b[0] - a[0], b[1] - a[1]
    t = np.clip(((u - a[0]) * bx + (v - a[1]) * by) / (bx * bx + by * by + 1e-9), 0, 1)
    return np.hypot(u - a[0] - bx * t, v - a[1] - by * t) - r


def _lines(u, v, pts, r=0.17):
    d = None
    for a, b in zip(pts[:-1], pts[1:]):
        q = _seg(u, v, a, b, r)
        d = q if d is None else np.minimum(d, q)
    return d


def _ring(u, v, c, a, b, r=0.16):
    q = np.hypot((u - c[0]) / a, (v - c[1]) / b)
    return np.abs(q - 1) * min(a, b) - r


def _glyph(i, u, v):
    m = np.minimum
    if i == 0:  # water
        return m(_lines(u, v, [(-1.2, 0.3), (-0.8, 0.75), (-0.4, 0.3), (0, 0.75), (0.4, 0.3), (0.8, 0.75), (1.2, 0.3)]),
                 _lines(u, v, [(-1.2, -0.7), (-0.8, -0.25), (-0.4, -0.7), (0, -0.25), (0.4, -0.7), (0.8, -0.25), (1.2, -0.7)]))
    if i == 1:  # sun
        return m(_ring(u, v, (0, 0), 0.85, 0.85), np.hypot(u, v) - 0.26)
    if i == 2:  # feather of Maat
        return m(_ring(u, v, (0.1, 0.25), 0.45, 0.9), _seg(u, v, (-0.1, -1.15), (0.1, 0.9), 0.14))
    if i == 3:  # ankh
        return m(_ring(u, v, (0, 0.62), 0.4, 0.52), m(_seg(u, v, (0, 0.1), (0, -1.15), 0.18), _seg(u, v, (-0.7, -0.1), (0.7, -0.1), 0.18)))
    if i == 4:  # eye of Horus
        return m(_ring(u, v, (0, 0.2), 0.95, 0.5), m(np.hypot(u, v - 0.2) - 0.25, m(_lines(u, v, [(-1.0, 0.95), (0, 1.1), (1.1, 0.8)]), _lines(u, v, [(0.1, -0.3), (0.0, -1.1)]))))
    if i == 5:  # loaf over a stool
        return m(np.maximum(np.hypot(u, v - 0.35) - 0.62, 0.35 - v), np.maximum(np.maximum(np.abs(u) - 0.65, np.abs(v + 0.6) - 0.42), -np.maximum(np.abs(u) - 0.3, np.abs(v + 0.6) - 0.1)))
    if i == 6:  # horned viper
        return m(_lines(u, v, [(1.2, -0.6), (0.7, -0.25), (0.2, -0.6), (-0.3, -0.25), (-0.7, 0.3), (-1.1, 0.35)]), _lines(u, v, [(-0.75, 0.35), (-0.6, 0.9)], 0.14))
    if i == 7:  # djed pillar
        return m(_seg(u, v, (0, -1.1), (0, 1.1), 0.22), m(m(_seg(u, v, (-0.6, 1.0), (0.6, 1.0), 0.14), _seg(u, v, (-0.6, 0.5), (0.6, 0.5), 0.14)), _seg(u, v, (-0.6, 0.0), (0.6, 0.0), 0.14)))
    return m(_seg(u, v, (-0.35, -1.0), (-0.35, 0.6), 0.16), m(_ring(u, v, (-0.35, 0.75), 0.28, 0.35, 0.14), _seg(u, v, (0.55, -1.0), (0.55, 1.0), 0.18)))  # reed and stroke


def _glyph_row(s, v, pitch, order):
    """Distance to a row of hieroglyphs: s runs along the row."""
    k = np.floor(s / pitch).astype(int)
    u = s - (k + 0.5) * pitch
    d = np.full(np.broadcast(s, v).shape, 9.0)
    pick = np.asarray(order)[k % len(order)]
    pick, u, v = np.broadcast_arrays(pick, u, v)
    for i in range(9):
        w = pick == i
        if w.any():
            d[w] = _glyph(i, u[w], v[w])
    return d


# ------------------------------------------------------------------ the hall
def _floor(H, R_top, seed):
    n1, n2, n3 = Noise2(3.0, seed), Noise2(0.7, seed + 1), Noise2(8.0, seed + 2)
    rng = np.random.default_rng(seed)
    lift, order = rng.uniform(-0.07, 0.07, (24, 24)), rng.integers(0, 9, 41)
    order[1:][order[1:] == order[:-1]] = (order[1:][order[1:] == order[:-1]] + 4) % 9
    a = math.radians(9)
    n = 40
    pitch = 2 * math.pi * BAND / n

    def fn(X, Y, Z):
        x, y = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
        r = np.hypot(x, y)
        u, v = x * math.cos(a) + y * math.sin(a), -x * math.sin(a) + y * math.cos(a)
        j = np.floor(v / 6.4).astype(int)
        q = u + 3.4 * (j % 2)
        i = np.floor(q / 6.8).astype(int)
        e = np.minimum(np.minimum(q - i * 6.8, (i + 1) * 6.8 - q), np.minimum(v - j * 6.4, (j + 1) * 6.4 - v)) + 0.1 * n1(x, y)
        slab = 0.75 + lift[i % 24, j % 24] - 0.42 * np.clip(1 - (e - 0.12) / 0.3, 0, 1) - 0.25 * np.clip(1 - np.abs(n3(x, y)) / 0.03, 0, 1)
        s = np.arctan2(y, x) * BAND + pitch * n / 2
        g = np.minimum(_glyph_row(np.clip(s, 0, pitch * n - 1e-6), BAND - r, pitch, order[:n]), np.minimum(np.abs(r - 20.3), np.abs(r - 23.5)) - 0.14)
        q = np.clip(0.5 - g / 0.42, 0, 1)
        ring = 0.95 - 0.42 * q * q * (3 - 2 * q)  # eased walls: steeper ones mesh into ragged lips
        w = np.clip((r - 19.75) / 0.4, 0, 1)
        top = slab * (1 - w) + ring * w + 0.035 * n2(x, y)
        top = top * np.clip((R_top - 0.2 - r) / 0.55, 0, 1)
        return np.maximum((Z - H - top) * 0.75, r - (R_top - 0.2))
    return Func(fn, (-R_top, -R_top, H - 0.6), (R_top, R_top, H + 1.4))


def _heart(f, c, R, s, k=0.05):
    """The heart, drawn as in the hieroglyph: a jar-shaped body with the stumps of the vessels."""
    G = lambda *q: c + R @ np.array(q, float) * s  # noqa: E731
    f.add(Ellipsoid(G(0, 0, 0.1), np.array([1.1, 0.85, 0.95]) * s, R), k=k)
    f.add(Ellipsoid(G(0.1, 0, -0.5), np.array([0.75, 0.65, 0.95]) * s, R), k=0.4 * s)
    f.add(_limb([G(0, 0, 0.6), G(0, 0, 1.5)], [0.48 * s, 0.42 * s], 2), k=0.15)
    f.sub(Sphere(G(0, 0, 1.75), 0.24 * s), k=0.04)
    for sx in (-1, 1):
        f.add(_limb([G(sx * 0.6, 0, 0.65), G(sx * 1.1, 0, 0.95), G(sx * 1.2, 0, 1.45)], [0.36 * s, 0.32 * s, 0.32 * s], 3), k=0.12)
    f.sub(_limb([G(0.45, -0.95, 0.75), G(0.05, -0.95, 0.0), G(0.3, -0.75, -0.9)], [0.12 * s] * 3, 4), k=0.1)


def _scales(f, H, x0, y0):
    fp = config.fdm_pick
    P = lambda x, y, z: np.array([x0 + x, y0 + y, H + z], float)  # noqa: E731
    for e, z in ((3.5, 0.9), (2.7, 1.8), (1.9, 2.7)):
        f.add(Box(P(0, 0, z), (e, e, 0.62), 0.1), k=0.0)
    n = np.arange(-1.8, 1.81, 0.9)
    for q in n:  # torus-and-reed moulding on the top block
        for dx, dy in ((q, -1.95), (q, 1.95), (-1.95, q), (1.95, q)):
            f.add(_limb([P(dx, dy, 2.45), P(dx, dy, 3.2)], [0.26, 0.26], 1), k=0.03)
    f.add(_limb([P(0, 0, 3.0), P(0, 0, 11.0), P(0, 0, 19.6)], [0.95, 0.74, 0.7], 4), k=0.15)
    f.add(_limb([P(0, 0, 15.2), P(0, 0, 16.0), P(0, 0, 16.6)], [0.75, 0.95, 1.25], 3), k=0.1)  # papyrus capital
    for z, r in ((4.0, 1.0), (4.8, 0.95), (14.2, 0.78), (14.9, 0.78)):
        f.add(Torus(P(0, 0, z), (0, 0, 1.0), r - 0.12, 0.3), k=0.04)
    # Thoth's baboon, squatting on the top
    f.add(Box(P(0, 0, 19.7), (1.25, 1.25, 0.4), 0.08), k=0.0)
    f.add(Ellipsoid(P(0, 0.25, 21.3), (1.0, 0.95, 1.4)), k=0.1)
    f.add(Ellipsoid(P(0, 0.05, 22.3), (1.15, 0.95, 0.85)), k=0.2)  # cape of hair
    f.add(Sphere(P(0, -0.35, 23.1), 0.72), k=0.15)
    f.add(_limb([P(0, -0.7, 23.0), P(0, -1.4, 22.8)], [0.48, 0.4], 2), k=0.12)
    f.add(_limb([P(-0.5, -0.92, 23.36), P(0.5, -0.92, 23.36)], [0.2, 0.2], 1), k=0.06)
    for sx in (-1, 1):
        f.add(_limb([P(sx * 0.7, 0.4, 20.5), P(sx * 0.85, -0.7, 21.3), P(sx * 0.7, -0.85, 20.2)], [0.55, 0.42, 0.4], 3), k=0.08)
        f.add(_limb([P(sx * 0.95, -0.1, 22.0), P(sx * 0.95, -0.8, 21.6), P(sx * 0.6, -1.0, 21.1)], [0.4, 0.34, 0.34], 3), k=0.06)
    # beam, tipped by the weight of the heart
    ends = {-1: P(-4.9, 0, 17.0), 1: P(4.9, 0, 18.6)}
    f.add(_limb([ends[-1], P(0, 0, 17.9), ends[1]], [0.5, 0.68, 0.5], 4), k=0.1)
    f.add(Sphere(P(0, -0.75, 17.8), 0.5), k=0.08)
    t = fp(0.36, 0.52)
    for sx, e in ends.items():
        f.add(Sphere(e, 0.68), k=0.05)
        c = e - (0, 0, 8.4)
        f.add(Ellipsoid(c, (2.25, 2.25, 1.15)), k=0.0)
        f.sub(Ellipsoid(c + (0, 0, 0.75), (2.0, 2.0, 1.05)), k=0.05)
        f.sub(Box(c + (0, 0, 1.4), (2.6, 2.6, 1.0)), k=0.0)
        f.add(Torus(c + (0, 0, 0.3), (0, 0, 1.0), 2.1, fp(0.33, 0.5)), k=0.05)
        for a in (90, 210, 330):  # beaded cords
            q = c + (2.1 * math.cos(math.radians(a)), 2.1 * math.sin(math.radians(a)), 0.4)
            f.add(_limb([e, q], [t, t], 1), k=0.05)
            for w in np.linspace(0.12, 0.95, 9):
                f.add(Sphere(e + (q - e) * w, t + 0.13), k=0.03)
        if sx < 0:
            _heart(f, c + (0, 0, 0.75), rot_matrix(0, 8, 10), 1.15)
        else:
            f.add(_limb([c + (0, 0, -0.4), c + (0, 0, 1.4)], [0.5, 0.42], 2), k=0.1)
            f.add(_feather(c + (0, 0, 0.3), (0.05, 0, 1.0), (0, -1.0, 0), 5.8, 1.05, fp(0.34, 0.5), lift=0.7, barbs=0.13, point=3.0), k=0.05)


def _jar(f, H, x, y, turn, kind):
    """Canopic jar with the head of one of the sons of Horus as its stopper."""
    M = rot_matrix(0, 0, turn)
    s = 1.18
    P = lambda *q: np.array([x, y, H + 0.5]) + M @ np.array(q, float) * s  # noqa: E731
    E = lambda q, r, R=np.eye(3): Ellipsoid(P(*q), np.array(r) * s, M @ R)  # noqa: E731
    lim = lambda pts, rs, n=4: _limb([P(*q) for q in pts], [r * s for r in rs], n)  # noqa: E731
    f.add(lim([(0, 0, 0.5), (0, 0, 1.9), (0, 0, 3.0), (0, 0, 3.7)], [0.98, 1.28, 1.46, 1.05], 5), k=0.0)
    f.add(Torus(P(0, 0, 4.25), (0, 0, 1.0), 0.95 * s, 0.26 * s), k=0.06)
    for z in (0.9, 2.95):  # incised panel
        f.sub(Torus(P(0, 0, z), (0, 0, 1.0), (1.14 if z < 1 else 1.5) * s, 0.12), k=0.04)
    for u in (-0.55, 0, 0.55):
        f.sub(lim([(u, -1.35 + 0.12 * abs(u), 1.3), (u, -1.5 + 0.12 * abs(u), 2.6)], [0.1, 0.1], 1), k=0.04)
    f.add(E((0, 0, 5.0), (0.98, 0.95, 0.95)), k=0.1)
    if kind in ("man", "jackal", "falcon"):  # headcloth
        f.add(E((0, 0.35, 5.05), (1.25, 0.85, 1.05)), k=0.1)
        for sx in (-1, 1):
            f.add(lim([(sx * 0.95, 0.1, 5.2), (sx * 1.0, -0.35, 4.5), (sx * 0.8, -0.7, 3.8)], [0.4, 0.36, 0.32]), k=0.08)
    if kind == "man":
        f.add(E((0, -0.62, 5.05), (0.62, 0.5, 0.78)), k=0.08)
        f.add(lim([(0, -1.05, 5.2), (0, -1.22, 4.95)], [0.14, 0.2], 1), k=0.06)
        f.add(lim([(0, -0.95, 4.4), (0, -1.1, 3.7)], [0.26, 0.28], 1), k=0.06)
        for sx in (-1, 1):
            f.add(E((sx * 0.3, -1.03, 5.25), (0.19, 0.12, 0.12)), k=0.03)
        f.add(lim([(-0.24, -1.08, 4.66), (0.24, -1.08, 4.66)], [0.11, 0.11], 1), k=0.03)
    elif kind == "baboon":
        f.add(E((0, 0.25, 4.9), (1.35, 1.0, 1.05)), k=0.15)
        f.add(lim([(0, -0.6, 4.95), (0, -1.65, 4.75)], [0.6, 0.48], 2), k=0.12)
        f.add(lim([(-0.6, -0.85, 5.5), (0.6, -0.85, 5.5)], [0.24, 0.24], 1), k=0.08)
        f.sub(lim([(-0.5, -1.85, 4.6), (0, -2.2, 4.6), (0.5, -1.85, 4.6)], [0.1] * 3, 3), k=0.04)
        for sx in (-1, 1):
            f.sub(lim([(sx * 0.32, -1.02, 5.24), (sx * 0.36, -1.3, 5.2)], [0.12, 0.1], 1), k=0.04)
            for j in range(3):
                f.sub(lim([(sx * (0.85 + 0.15 * j), -0.75 + 0.5 * j, 5.6), (sx * (1.15 + 0.1 * j), -0.6 + 0.45 * j, 4.4)], [0.1, 0.1], 1), k=0.06)
    elif kind == "jackal":
        f.add(lim([(0, -0.5, 5.15), (0, -1.5, 4.9), (0, -2.15, 4.8)], [0.62, 0.42, 0.34], 3), k=0.12)
        for sx in (-1, 1):
            f.add(lim([(sx * 0.5, 0.0, 5.7), (sx * 0.62, 0.05, 6.5), (sx * 0.6, 0.1, 7.2)], [0.42, 0.36, config.fdm_pick(0.24, 0.42)], 3), k=0.08)
            f.sub(Sphere(P(sx * 0.42, -0.98, 5.4), 0.16), k=0.04)
    else:
        f.add(lim([(0, -0.75, 5.2), (0, -1.3, 5.05), (0, -1.45, 4.55)], [0.5, 0.36, config.fdm_pick(0.22, 0.4)], 4), k=0.08)
        for sx in (-1, 1):
            f.add(E((sx * 0.55, -0.68, 5.3), (0.24, 0.26, 0.26)), k=0.03)
            f.sub(lim([(sx * 0.72, -0.85, 5.05), (sx * 0.72, -0.8, 4.5)], [0.1, 0.1], 1), k=0.04)


def _shaft(c, R, r, h, seed, foot, bands):
    """A drum of a papyrus-bundle column, axis along R's z from c, broken across the top."""
    n, n2 = Noise3(2.2, seed), Noise3(0.6, seed + 1)
    order = [3, 7, 1, 2, 0, 4, 8, 6, 5]

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        x, y, z = (sum(R[a, i] * d[a] for a in range(3)) for i in range(3))
        x, y, z = np.broadcast_arrays(x, y, z)
        a, rr = np.arctan2(y, x), np.hypot(x, y)
        prof = r * (1 - 0.05 * np.clip(1 - z / 3.0, 0, 1) * foot)
        lobes = 0.3 * (1 - np.abs(np.cos(4 * a))) ** 2
        out = rr - prof + lobes
        for z0 in bands:  # smooth band cut with hieroglyphs between two cords
            m = np.clip((1.75 - np.abs(z - z0)) / 0.2, 0, 1)
            g = _glyph_row((a + math.pi) * r * 1.0001 % (2 * math.pi * r), z - z0, 2 * math.pi * r / round(2 * math.pi * r / 3.0), order)
            out = out * (1 - m) + m * (rr - prof - 0.02 + 0.32 * np.clip(0.5 - g / 0.24, 0, 1))
            out = np.minimum(out, np.hypot(rr - prof, np.abs(z - z0) - 1.85) - 0.3)
        q = n(X, Y, Z)
        top = z - h - 1.5 * q - 0.16 * x * r * 0.6 - 0.2 * n2(X, Y, Z)
        return smax(smax(out + 0.05 * n2(X, Y, Z), top, 0.12), -z, 0.1) * 0.75
    e = np.abs(R) @ np.array([r + 0.5, r + 0.5, h / 2 + 2.6])
    m = c + R @ np.array([0, 0, h / 2])
    return Func(fn, m - e, m + e)


# ------------------------------------------------------------------ the head
def _head(f, c, M, s):
    """Crocodile head after `sobek.head`, with the jaws wide open. Local -Y is forward."""
    fp, rf = config.fdm_pick, config.r_feature
    L = lambda x, y, z: c + M @ (np.array([x, y, z]) * s)  # noqa: E731
    E = lambda q, r, R=np.eye(3): Ellipsoid(L(*q), np.array(r) * s, M @ R)  # noqa: E731
    G = M @ rot_matrix(27, 0, 0)  # the lower jaw, hinged behind the eyes
    hinge = L(0, 0.7, -0.75)
    J = lambda x, y, z: hinge + G @ (np.array([x, y, z]) * s)  # noqa: E731
    lim = lambda T, pts, rs, n=4: _limb([T(*q) for q in pts], [r * s for r in rs], n)  # noqa: E731

    def snout(pts, rs, wide, k, o, MM):
        f.add(Flat(_limb([np.array(p) * s for p in pts], [r * s for r in rs]), o, MM, (wide, 1, 1)), k)
    f.add(E((0, 0.4, 0.1), (1.6, 1.8, 1.2)), 0.4)
    f.add(Box(L(0, 0.25, 0.85), np.array([1.15, 1.35, 0.42]) * s, 0.35 * s, M), 0.35)  # flat skull table
    snout([(0, -0.6, 0.42), (0, -2.2, 0.28), (0, -3.9, 0.16), (0, -5.4, 0.2), (0, -6.1, 0.22)], [0.88, 0.62, 0.5, 0.56, 0.42], 1.5, 0.35, c, M)
    snout([(0, 0.3, 0.0), (0, -1.6, 0.0), (0, -3.6, 0.06), (0, -5.4, 0.16), (0, -6.0, 0.2)], [0.72, 0.52, 0.4, 0.42, 0.34], 1.55, 0.2, hinge, G)
    for sx in (-1, 1):
        f.add(E((sx * 0.62, -3.2, 0.1), (0.34, 0.65, 0.4)), 0.25)  # bulge that carries the big upper teeth
        f.add(E((sx * 1.05, 0.75, -0.4), (0.72, 1.2, 0.95)), 0.35)  # jaw muscle
        f.add(lim(L, [(sx * 1.1, -0.3, -0.15), (sx * 1.18, -0.75, -0.7), (sx * 0.98, -0.75, -1.35)], [0.3, 0.2, 0.26]), 0.2)  # skin at the corner of the mouth
    f.sub(Flat(_limb([np.array(p) * s for p in [(0, -1.6, 0.62), (0, -3.6, 0.6), (0, -5.5, 0.68)]], [0.3 * s, 0.24 * s, 0.22 * s]), hinge, G, (1.7, 1, 1)), 0.12)  # trough of the lower jaw
    f.add(Flat(_limb([np.array(p) * s for p in [(0, -0.5, 0.3), (0, -2.2, 0.55), (0, -3.6, 0.62), (0, -4.4, 0.85)]], [0.5 * s, 0.36 * s, 0.32 * s, 0.26 * s]), hinge, G, (1.7, 1, 1)), 0.1)  # tongue
    for y in np.arange(-5.2, -1.6, 0.6):  # ridges of the palate
        f.sub(lim(L, [(-0.45, y, -0.36), (0, y - 0.15, -0.3), (0.45, y, -0.36)], [0.09] * 3), 0.05)
    tip = fp(0.17, 0.3)
    for sx in (-1, 1):  # teeth
        for y, ln in ((-5.75, 0.7), (-5.1, 0.95), (-4.45, 0.6), (-3.8, 0.8), (-3.15, 1.1), (-2.5, 0.75), (-1.9, 0.6), (-1.35, 0.5)):
            q = f.surface_point(L(0, y, 0.05), M @ _n(np.array([sx, 0, -0.45])), t_max=3)
            if q is not None:
                T = lambda x, y_, z: q + M @ (np.array([sx * x, y_, z]) * s)  # noqa: E731,B023
                f.add(_limb([T(-0.14, 0, 0.12), T(0.06, -0.04, -0.45 * ln), T(0.0, 0.02, -ln)], [rf(0.25 * s), rf(0.215 * s), tip], 3), k=0.05)
        for y, ln in ((-5.6, 0.85), (-4.9, 0.6), (-4.2, 0.95), (-3.5, 0.6), (-2.8, 0.7), (-2.15, 0.5)):
            q = f.surface_point(J(0, y, 0.12), G @ _n(np.array([sx, 0, 0.35])), t_max=3)
            if q is not None:
                T = lambda x, y_, z: q + G @ (np.array([sx * x, y_, z]) * s)  # noqa: E731,B023
                f.add(_limb([T(-0.14, 0, -0.1), T(0.07, 0, 0.42 * ln), T(0.02, 0.02, ln)], [rf(0.24 * s), rf(0.21 * s), tip], 3), k=0.05)
        Q = rot_matrix(0, 0, sx * 12)
        e = L(sx * 0.98, -0.85, 1.08)  # raised eye: slit pupil in a lidded dome
        f.add(Ellipsoid(e, np.array([0.52, 0.72, 0.54]) * s, M @ Q), 0.15)
        o = M @ _n(np.array([sx * 0.95, -0.5, 0.05]))
        f.sub(Ellipsoid(e + o * 0.5 * s, np.array([0.24, 0.48, 0.32]) * s, M @ Q), 0.05)
        f.add(Ellipsoid(e + o * 0.2 * s, np.array([0.32, 0.38, 0.27]) * s, M @ Q), 0.02)
        f.sub(_limb([e + o * 0.53 * s + M @ np.array([0, 0, z * s]) for z in (-0.17, 0.17)], [0.1, 0.1], 1), 0.02)
        f.add(_limb([e + M @ np.array([sx * a, y, z]) * s for a, y, z in ((0.2, -0.75, -0.08), (0.5, -0.45, 0.17), (0.6, 0.1, 0.3), (0.42, 0.6, 0.28))], [0.13 * s, 0.17 * s, 0.17 * s, 0.13 * s], 4), 0.06)  # heavy lid
        f.add(lim(L, [(sx * 0.5, -1.55, 0.95), (sx * 0.95, -1.05, 1.55), (sx * 1.2, 0.0, 1.38), (sx * 1.15, 1.2, 1.2)], [0.18, 0.24, 0.2, 0.2]), 0.15)
        f.add(E((sx * 0.32, -5.8, 0.68), (0.3, 0.38, 0.26)), 0.12)  # nostril
        f.sub(lim(L, [(sx * 0.42, -5.95, 0.92), (sx * 0.28, -5.7, 0.95)], [0.12, 0.1], 2), 0.05)
    up = M @ np.array([0, 0, 1.0])
    for y in np.arange(-5.0, -1.2, 0.55):  # keeled scutes
        for sx in (-1, 1):
            q = f.surface_point(L(sx * 0.3, y, 0.2), up, t_max=2 * s)
            if q is not None:
                f.add(Ellipsoid(q, np.array([0.23, 0.29, 0.15]) * s, M), 0.05)
    for y in (-0.4, 0.2, 0.8):
        for x in (-0.55, 0, 0.55):
            q = f.surface_point(L(x, y, 0.4), up, t_max=2 * s)
            if q is not None:
                f.add(Ellipsoid(q, np.array([0.26, 0.3, 0.16]) * s, M), 0.05)
    for y in np.arange(-5.2, -0.6, 0.62):  # scales along the side of the lower jaw
        for sx in (-1, 1):
            q = f.surface_point(J(0, y, -0.05), G @ _n(np.array([sx, 0, -0.35])), t_max=2 * s)
            if q is not None:
                f.add(Ellipsoid(q, np.array([0.13, 0.27, 0.2]) * s, G), 0.05)


def build(seed=4141):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp = config.fdm_pick
    rng = np.random.default_rng(seed)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-24.8, -24.8, H - 0.6), (24.8, 24.8, H + 28.5), config.vox(0.145))
    f.add(_floor(H, R_top, seed + 1))

    # ---- body, also kept in a field of its own as the form that the mane follows
    g = 0.75
    chest, belly, rump = P(0, -4.2, 13.4), P(0, 1.6, 11.6), P(0, 7.6, 12.2)
    hc, HM, hs = P(0.5, -10.0, 22.0), rot_matrix(4, 0, 13), 1.5
    neck = [chest + (0, 0.4, 1.4), P(0, -5.6, 17.6), P(0.1, -7.4, 20.2), hc + (0, 1.2, -0.2)]
    ops = [("add", Ellipsoid(chest, (4.5, 5.0, 5.0), rot_matrix(-18, 0, 0)), 0.0), ("add", Ellipsoid(belly, (5.5, 7.4, 5.5)), 2.0), ("add", Ellipsoid(rump, (6.3, 6.5, 6.1)), 2.0),
           ("add", Ellipsoid(P(0, 3.0, 8.4), (4.5, 5.4, 3.4)), 1.5), ("add", _limb(neck, [4.2, 3.7, 3.0, 2.5]), 1.6)]
    fore = {-1: (P(-3.5, -4.8, 14.2), P(-4.4, -4.2, 8.8), P(-4.3, -6.6, 3.4)), 1: (P(3.5, -5.2, 14.2), P(4.7, -6.6, 9.4), P(4.2, -11.2, 6.2))}
    for sx, (sh, el, wr) in fore.items():
        ops += [("add", Ellipsoid(sh + (0, 0.2, -0.6), (2.0, 3.0, 4.2), rot_matrix(-12, 0, 0)), 1.0), ("add", _limb([sh, (sh + el) / 2 + (sx * 0.2, 0, 0), el], [2.7, 2.4, 1.8]), 0.8),
                ("add", _limb([el, el + (wr - el) * 0.35 + (sx * 0.15, 0, 0), wr], [1.75, 1.75, 1.25]), 0.4)]
    hind = {sx: (P(sx * 3.5, 7.4, 10.0), P(sx * 4.8, 5.2, 6.2), P(sx * 4.9, 7.0, 2.4)) for sx in (-1, 1)}
    for sx, (hp, kn, an) in hind.items():
        ops += [("add", _limb([hp, kn], [4.2, 3.0], 3), 1.2), ("add", _limb([kn, (kn + an) / 2 + (0, 0.2, 0), an], [2.9, 2.35, 2.1]), 0.8),
                ("add", Ellipsoid(P(sx * 4.9, 6.5, g + 0.9), (2.35, 2.7, 1.25)), 0.5)]
    b = Field((-10.5, -16.0, H + 0.3), (10.5, 16.0, H + 27.0), config.vox(0.18))
    b.apply_ops(ops)
    f.apply_ops(ops)

    # ---- lion's coat in front, creased hide behind
    regs = [LockFur([(chest + (0, 1.5, 0), chest - (0, 2.0, 0), 5.6)], (0, 0.9, -0.5), 0.62, 1.9, 0.17, seed + 20)]
    for i, (sh, el, wr) in enumerate(fore.values()):
        regs += [LockFur([(sh, el, 3.2)], _n(el - sh), 0.62, 1.9, 0.18, seed + 22 + i), LockFur([(el, wr, 2.0)], _n(wr - el), 0.55, 1.7, 0.16, seed + 25 + i)]
    hide = FurRegion([], (0, 0.25, 1.0), 0.95, 1.3, 0.15, seed + 30)
    fur_pass(f, regs, hide, quiet=[(P(-25, y, 0.3), P(25, y, 0.3), 1.0) for y in np.arange(-25, 26, 1.4)], band=0.5)
    crease = lambda pts, r=0.26, k=0.35: f.sub(_limb(pts, [r * 0.5] + [r] * (len(pts) - 2) + [r * 0.5], 6), k=k)  # noqa: E731

    def on(o, d):
        q = b.surface_point(o, d, t_max=14)
        return q if q is not None else np.asarray(o, float)
    for sx in (-1, 1):
        hp, kn, an = hind[sx]
        for y0, bow in ((1.0, 0.0), (-0.3, 0.5)):  # folds where the thigh meets the belly
            crease([on(P(0, y0 + 1.6 * t - bow * math.sin(math.pi * t), 6.8 + 8.0 * t), (sx, -0.15, 0)) for t in np.linspace(0, 1, 6)], 0.3)
        for z, rr in ((3.5, 2.55), (4.4, 2.85)):  # rolls above the foot
            crease([P(sx * 4.9 + rr * math.cos(a), 6.6 + rr * math.sin(a), z + 0.1 * math.sin(3 * a)) for a in np.linspace(-math.pi * 0.95, math.pi * 0.95, 15)], 0.24, 0.3)
        for k, z in enumerate((9.0, 10.6)):  # buttock folds
            crease([on(P(sx * 2.0, 8.0, z), (sx * math.sin(a), math.cos(a), -0.1 * k)) for a in np.linspace(0.05, 1.2, 6)], 0.26)
        for j, a in enumerate((-52, -18, 18, 52)):  # broad toes and nails
            d = np.array([math.sin(math.radians(a)), -math.cos(math.radians(a)), 0])
            c = P(sx * 4.9, 6.2, g + 0.62) + d * np.array([1.95, 2.35, 0])
            f.add(Ellipsoid(c, (0.78, 0.8, 0.75), rot_matrix(0, 0, a)), k=0.2)
            f.add(Ellipsoid(c + d * 0.52 + (0, 0, -0.02), (0.56, 0.42, 0.55), rot_matrix(0, 0, a)), k=0.02)
    crease([on(P(0, 3 + 7 * t, 11.0), (math.sin(3 * t) * 0.15, 0.02, -1.0)) for t in np.linspace(0, 1, 5)], 0.25)
    # tail
    f.add(Flat(_limb([(0, 13.1, 14.6), (0, 14.9, 13.2), (0, 15.7, 10.8), (0, 15.6, 8.9)], [1.1, 0.85, 0.66, 0.6]), P(0, 0, 0), np.eye(3), (1.25, 1, 1)), k=0.4)
    for j in range(9):
        a = 2 * math.pi * j / 9
        d = np.array([math.cos(a), math.sin(a) * 0.7, 0])
        f.add(_limb([P(0, 15.6, 9.6) + d * 0.5, P(0, 15.7, 8.4) + d * 0.85, P(0, 15.6, 7.0 - 0.4 * (j % 2)) + d * 0.6], [0.42, 0.42, fp(0.3, 0.48)], 3), k=0.06)

    # ---- forepaws; the left one pins a heart
    heart = P(4.2, -13.0, 2.4)
    _heart(f, heart, rot_matrix(82, 0, 24), 1.85)
    det = []
    for sx, c, fw, up in ((-1, P(-4.3, -7.4, g), (-0.08, -1, 0), (0, 0, 1.0)), (1, P(4.2, -12.3, 3.7), (0.02, -1, -0.3), (0, -0.3, 1.0))):
        pb, pd = paw_ops(c, np.array(fw, float), np.array(up), 1.85, side=sx)
        for op, q, k in pb:
            f.apply(q, op, max(k, 0.35), reach=0.4)
        det += pd
    f.apply_ops(det)

    # ---- headcloth
    Lh = lambda x, y, z: hc + HM @ (np.array([x, y, z], float) * hs)  # noqa: E731
    wo = [("add", Ellipsoid(Lh(0, 1.75, -0.35), np.array([2.15, 1.35, 2.05]) * hs, HM), 0.0),
          ("add", Flat(_limb([(0, -5.6, 22.0), (0, -4.0, 19.4), (0, -2.6, 16.6)], [2.1, 1.6, 0.9]), P(0, 0, 0), np.eye(3), (1.6, 1, 1)), 0.6)]
    for sx in (-1, 1):
        wo.append(("add", _limb([Lh(sx * 1.75, 1.4, 0.0), Lh(sx * 2.0, 0.9, -1.8), P(sx * 3.1 + 0.2, -9.9, 16.0), P(sx * 2.7, -10.2, 12.6)], [1.45, 1.35, 1.2, 1.05]), 0.5))
    wf = Field((-10.5, -16.0, H + 8.0), (10.5, 2.0, H + 28.0), f.h)
    wf.apply_ops(wo)
    f.apply_ops(wo)
    i0 = np.round((wf.lo - f.lo) / f.h).astype(int)
    f0 = f.lo + i0 * f.h
    i1 = np.minimum(i0 + np.array(wf.d.shape), f.d.shape)
    sl = tuple(slice(a, z) for a, z in zip(i0, i1))
    X, Y, Z = f.grid(i0, i1)
    shape = tuple(i1 - i0)
    pts = np.stack([np.broadcast_to(q, shape).ravel() for q in (X, Y, Z)], 1)
    del f0
    w = wf.sample(pts).reshape(shape)
    near = np.clip((f.d[sl] + 0.25 - w) / 0.2, 0, 1) * (np.abs(f.d[sl]) < 0.8)  # only where the cloth is the surface
    per = fp(1.15, 1.7)
    t = (Z + 0.22 * np.abs(X) - 0.12 * Y) / per  # stripes sag to the sides
    t = np.broadcast_to(t - np.floor(t), shape)
    band = np.clip((np.abs(t - 0.5) - 0.2) / 0.22, 0, 1)
    f.d[sl] += (0.3 * band * near).astype(np.float32)
    f.add(_limb([Lh(sx, y, z) for sx, y, z in ((-1.75, 0.55, 0.35), (-1.35, 0.7, 1.2), (0, 0.75, 1.62), (1.35, 0.7, 1.2), (1.75, 0.55, 0.35))], [0.42] * 5, 5), k=0.08)  # brow band

    # ---- mane: tiers of locks behind and below the headcloth
    def lock(q, d, n, L, w_):
        side = np.cross(d, n) * rng.uniform(-0.4, 0.4)
        path, c = [q - n * 0.3], q
        for t, up in ((0.4, 0.42), (0.35, 0.45), (0.25, 0.6)):  # follow the form, so that the lock lies on it
            c = c + (d + side * (1.0 if t > 0.3 else -0.6)) * L * t
            gr = _grad(b, c, 0.3)
            c = c - gr * float(np.clip(b.sample([c])[0], -1.0, 1.0))
            d = _n(d - gr * float(d @ gr))
            path.append(c + gr * up)
        f.add(_limb(path, [w_ * 0.8, w_ * 1.1, w_ * 0.85, fp(0.31, 0.48)], 4), k=0.06)
    tiers = [(P(0, -0.9 - 0.95 * i, 14.3 + 0.75 * i), 3.9 - 0.12 * i) for i in range(7)]
    axis = _n(np.array([0, -0.72, 0.62]))
    u = np.array([1.0, 0, 0])
    v = np.cross(axis, u)
    for i, (o, L) in enumerate(tiers):
        n = 40 - 2 * i
        for j in range(n):
            a = 2 * math.pi * (j + 0.5 * (i % 2) + rng.uniform(-0.15, 0.15)) / n
            q = b.surface_point(o, u * math.cos(a) + v * math.sin(a), t_max=9)
            if q is None or q[2] < H + 9.0 or wf.sample([q])[0] < 0.12:
                continue
            nn = _grad(b, q, 0.3)
            fl = -axis * 0.8 + np.array([0, 0, -0.75])
            fl = fl - nn * float(fl @ nn)
            if np.linalg.norm(fl) > 0.15:
                lock(q, _n(fl), nn, L * rng.uniform(0.85, 1.12), rng.uniform(0.46, 0.62))
    for i, z in enumerate((12.0, 14.0, 16.0)):  # beard of the chest between the lappets
        for x in np.linspace(-1.3, 1.3, 4) + 0.3 * (i % 2):
            q = b.surface_point(P(x, -5.0, z), (0, -1, 0), t_max=9)
            if q is not None:
                lock(q, _n(np.array([x * 0.1, -0.1, -1.0])), _grad(b, q, 0.3), 3.4, 0.6)

    _head(f, hc, HM, hs)

    # ---- the hall
    _scales(f, H, -15.2, -6.0)
    for kind, a in (("man", -56), ("baboon", -38), ("jackal", -20), ("falcon", -2)):
        x, y = 17.4 * math.cos(math.radians(a)), 17.4 * math.sin(math.radians(a))
        _jar(f, H, x, y, 0.35 * (a + 90) - 8, kind)
    f.add(Flat(_limb([(0, 0, 0), (0, 0, 0.7)], [3.9, 3.7], 1), P(-12.6, 12.4, 0.5), np.eye(3), (1, 1, 0.24)), k=0.05)
    f.add(_shaft(P(-12.6, 12.4, 0.9), np.eye(3), 3.1, 9.4, seed + 60, 1.0, [4.4]), k=0.1)
    f.add(_shaft(P(8.4, 18.0, 3.0), rot_matrix(90, 0, 58) @ np.diag([1.0, 1.0, 1.0]), 2.6, 6.4, seed + 70, 0.0, [2.6]), k=0.1)
    for _ in range(22):  # chips from the column
        x, y = rng.uniform(-19, 19), rng.uniform(4, 19)
        if math.hypot(x, y) < 19.4 and abs(x) > 8.2:
            s = rng.uniform(0.45, 1.0)
            f.add(Box(P(x, y, 0.75 + s * 0.35), (s, s * rng.uniform(0.6, 1), s * 0.7), 0.05, rot_matrix(*rng.uniform(-35, 35, 2), rng.uniform(0, 180))), k=0.04)

    if config.FDM:  # round the knife edges that a 0.4 mm nozzle cannot draw, and thicken everything
        f.d = gaussian_filter(np.clip(f.d, -1.0, 1.0), 0.8) - 0.12
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 0.4, R_top - 0.2, R - 0.1)).astype(np.float32)
    air, _ = label(f.d >= 0)  # fill the air pockets sealed in between overlapping locks
    f.d[(air > 0) & (air != air[0, 0, -1])] = -0.02
    f.d[f.d == 0] = 1e-4
    HEAD_TOP = float((hc + HM @ np.array([0, 0, 1.6 * hs]))[2] - H)
    out = bevel_base(D)
    for q in f.to_manifold().decompose():
        if q.bounding_box()[2] < H - 0.05:
            out = out + q
        elif q.volume() > 0.05:
            print("loose piece", round(q.volume(), 2), [round(float(v), 1) for v in q.bounding_box()])
    return out


def measure_height(m):
    """Top of the head above the base top (the scales stand a little higher)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ammit.py",
#  "items": [
#   {"id": "detail:ammit", "name": "Ammit", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/ammit.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["temple", "tomb"],
#     "features": ["crocodile head", "headcloth", "hieroglyphs", "hippo hindquarters", "mane", "teeth"],
#     "gear": ["canopic jars", "scales of judgment"],
#     "origin": ["egyptian"],
#     "pose": ["jaws agape beside the scales, a paw on a condemned heart"],
#     "race": ["ammit"],
#     "role": ["devourer"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///

"""Biwa-bokuboku, Medium, 25 mm base: the biwa lute spirit of Japanese folklore (Toriyama Sekien), a tsukumogami born
of an old biwa: a figure in the robes of a blind travelling biwa-hoshi monk-musician whose head is the lute itself,
the pear-shaped body with its sound holes and bridge for a face and the bent pegbox rising like a topknot. It sits
on a rush mat playing a second, smaller biwa with a large plectrum, its sleeves spread, a straw hat and a staff laid
beside it.

Built directly as one signed-distance field in the 25 mm frame: a seated figure in layered monk's robes with wide
sleeves, a kesa stole and crossed legs; a biwa head: a pear-shaped lute body with a raised bridge, two crescent
sound holes, four strings and frets running up the neck to a bent-back pegbox with pegs; hands holding a small
biwa across the lap and a fan-shaped bachi plectrum; a rush mat, a straw hat, a staff and an offering bowl.

Base (flagstone): a temple veranda.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Biwa-bokuboku", "diam": 25.0, "size": "M", "height": 17.0, "color": (140, 95, 60)}
TAGS = {"category": "monster", "race": "biwa_bokuboku", "creature_type": "construct", "role": "tsukumogami",
        "weapons": [], "gear": ["biwa", "plectrum", "straw hat", "staff"], "armor": "none",
        "features": ["lute head", "monk's robes", "musician"],
        "pose": "seated on a mat playing a biwa"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _pear(c, u, n, L, W, T):
    """Pear-shaped lute body centred c, long axis u (toward the neck), face normal n; length L, width W, depth T."""
    u, n = _n(u), _n(n)
    s = _n(np.cross(u, n))

    def fn(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        a = dx * u[0] + dy * u[1] + dz * u[2]
        b = dx * s[0] + dy * s[1] + dz * s[2]
        h = dx * n[0] + dy * n[1] + dz * n[2]
        t = np.clip(a / L + 0.5, 0, 1)
        w = W * (0.35 + 0.65 * np.sqrt(np.clip(1 - (2 * t - 0.75) ** 2 / 1.6, 0, 1)))
        return np.maximum(np.sqrt((b / w) ** 2 + (a / (L / 2)) ** 2) - 1.0, np.abs(h) - T) * min(W, L / 2) * 0.8

    e = max(L, W) + T
    return Func(fn, c - e, c + e)


def build(seed=4949):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 18.0), config.vox(0.07))
    G = H + 0.2
    # ---- rush mat
    f.add(Box(np.array([0, 0.5, G + 0.2]), (5.5, 4.5, 0.4), 0.1), k=0.05)
    for j in range(10):
        f.sub(Box(np.array([0, -3.5 + 0.9 * j, G + 0.62]), (5.4, 0.12 if rf(0.12) == 0.12 else 0.15, 0.12), 0.02), k=0.01)
    T = G + 0.6
    # ---- seated figure: crossed legs, robes
    f.add(Ellipsoid(np.array([0, -0.2, T + 1.1]), (3.6, 2.6, 1.3)), k=0.6)  # crossed legs under the robe
    for sx in (-1, 1):
        f.add(Ellipsoid(np.array([sx * 1.8, -1.5, T + 0.7]), (1.6, 1.3, 0.8), rot_matrix(0, 0, sx * 30)), k=0.4)
    tc = np.array([0, 0.6, T + 4.6])
    f.add(Ellipsoid(tc, (2.3, 1.7, 2.8)), k=0.8)  # robed torso
    for sx in (-1, 1):
        f.add(Tube([tc + np.array([sx * 0.8, -1.2, 2.4]), tc + np.array([-sx * 0.3, -1.7, 0.4]), tc + np.array([-sx * 0.5, -1.7, -1.4])], [0.3, 0.3, 0.3]), k=0.12)  # crossed collar
    f.add(Tube([tc + np.array([-1.6, -0.9, 2.0]), tc + np.array([0.2, -1.8, 0.2]), tc + np.array([1.8, -1.0, -1.6])], [0.45, 0.45, 0.45]), k=0.15)  # kesa stole
    # ---- the small biwa across its lap
    bc = np.array([0.4, -2.0, T + 3.0])
    bu = _n(np.array([-1.0, -0.2, 0.75]))  # toward its neck, held diagonally up to the left
    bn = _n(np.array([0.1, -1.0, 0.2]))
    f.add(_pear(bc, bu, bn, 3.6, 1.5, 0.6), k=0.05)
    nk0 = bc + bu * 1.6
    nk1 = nk0 + bu * 2.6
    f.add(Tube([nk0, nk1], [0.35, 0.32]), k=0.05)  # neck
    f.add(Tube([nk1, nk1 + _n(bu - bn * 1.2) * 1.0], [0.34, 0.3]), k=0.04)  # bent pegbox
    # ---- arms in wide sleeves: right holds the plectrum at the strings, left at the neck
    for sx in (-1, 1):
        sh = tc + np.array([sx * 2.1, 0, 1.6])
        if sx > 0:
            hd = bc + bn * -0.2 + np.array([0.9, -0.3, -0.2])
            el = sh + np.array([0.8, -1.0, -2.0])
        else:
            hd = nk0 + bu * 1.6 + np.array([0, 0.3, 0])
            el = sh + np.array([-0.9, -1.2, -1.6])
        f.add(Tube([sh, el], [0.9, 0.85]), k=0.4)
        f.add(Ellipsoid(el + np.array([sx * 0.2, 0.3, -0.7]), (0.95, 1.3, 1.3)), k=0.4)  # hanging sleeve
        f.add(Tube([el, hd], [0.75, 0.4]), k=0.25)
        f.add(Sphere(hd, 0.42), k=0.12)
        if sx > 0:  # fan-shaped bachi plectrum
            pb = hd + np.array([-0.3, -0.4, 0.3])
            f.add(Func(lambda X, Y, Z, pb=pb: np.maximum(np.maximum(np.abs(Y - pb[1]) - 0.3, np.abs(X - pb[0]) - 0.25 - 0.45 * np.clip(Z - pb[2], 0, 1.6) / 1.6),
                                                       np.maximum(pb[2] - Z, Z - pb[2] - 1.6)),
                       pb - 1.2, pb + 2.0), k=0.03)
    # ---- the biwa head: pear-shaped lute body for a face, bent pegbox topknot
    nb = tc + np.array([0, -0.3, 2.6])
    f.add(Tube([tc + np.array([0, 0, 2.2]), nb + np.array([0, 0, 0.4])], [0.8, 0.7]), k=0.3)
    hc = nb + np.array([0, -0.3, 2.7])
    hu = _n(np.array([0, 0.25, 1.0]))
    hn = _n(np.array([0, -1.0, 0.25]))
    f.add(_pear(hc, hu, hn, 5.0, 2.0, 0.9), k=0.2)
    hs = _n(np.cross(hu, hn))
    f.add(Box(hc - hu * 1.3 + hn * 0.95, (1.0, 0.25, 0.22), 0.08, np.stack([hs, hn, hu], 1)), k=0.03)  # bridge (a mouth)
    for sx in (-1, 1):  # crescent sound holes (eyes)
        f.sub(Ellipsoid(hc + hs * sx * 0.75 + hu * 0.4 + hn * 0.95, (0.45, 0.25, 0.2), np.stack([hs, hn, hu], 1)), k=0.03)
    for j in range(4):  # strings from the bridge up the face and the neck
        x = (j - 1.5) * 0.28
        p0 = hc - hu * 1.3 + hn * 1.05 + hs * x
        p1 = hc + hu * 5.0 + hn * 0.45 + hs * x * 0.5
        f.add(Tube([p0, p1], [0.15 if rf(0.15) == 0.15 else 0.18] * 2), k=0.01)
    hk0 = hc + hu * 2.3
    hk1 = hk0 + hu * 2.8
    f.add(Tube([hk0, hk1], [0.55, 0.5]), k=0.1)  # neck
    for t in (0.2, 0.45, 0.7):
        f.add(Box(hk0 + (hk1 - hk0) * t + hn * 0.45, (0.55, 0.2, 0.15 if rf(0.15) == 0.15 else 0.2), 0.04, np.stack([hs, hn, hu], 1)), k=0.02)  # frets
    pg = hk1 + _n(hu * 0.3 - hn * 1.0) * 1.6
    f.add(Tube([hk1, pg], [0.5, 0.45]), k=0.1)  # pegbox bent back like a topknot
    for t in (0.3, 0.7):
        q = hk1 + (pg - hk1) * t
        for sx in (-1, 1):
            f.add(Tube([q + hs * sx * 0.3, q + hs * sx * 1.1], [0.22, 0.3]), k=0.03)  # pegs
    HEAD_TOP = float(max(hk1[2], pg[2]) + 0.6 - H)
    # ---- straw hat, staff and an offering bowl beside it
    hat = np.array([5.8, -4.5, T])
    f.add(Cone(hat + np.array([0, 0, 0.0]), hat + np.array([0, 0, 1.6]), 2.4, 0.45), k=0.1)
    for r in (0.9, 1.7):
        f.sub(Torus(hat + np.array([0, 0, 1.4 - 0.6 * r]), (0, 0, 1), r * 1.05 + 0.1, 0.1), k=0.01)
    f.add(Tube([np.array([-6.5, -6.0, G + 0.35]), np.array([-4.0, 7.0, G + 0.35])], [0.35, 0.35]), k=0.03)  # staff laid down
    bw = np.array([-5.2, 3.0, G])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - bw[0]) ** 2 + (Y - bw[1]) ** 2 + (Z - bw[2] - 1.0) ** 2) - 1.1, Z - (bw[2] + 1.0)),
               bw - 1.5, bw + 1.5), k=0.05)
    f.sub(Sphere(bw + np.array([0, 0, 1.3]), 0.85), k=0.03)
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the lute head's pegbox above the base top."""
    return HEAD_TOP

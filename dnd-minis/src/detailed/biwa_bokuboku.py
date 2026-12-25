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


def _pear(c, u, n, L, W, T, back=None):
    """Pear-shaped lute body centred c, long axis u (toward the neck), face normal n; length L, width W; flat face at
    +T, and behind it either a flat back at -T or, with `back`, a rounded, domed back that deep at the middle."""
    u, n = _n(u), _n(n)
    s = _n(np.cross(u, n))

    def fn(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        a = dx * u[0] + dy * u[1] + dz * u[2]
        b = dx * s[0] + dy * s[1] + dz * s[2]
        h = dx * n[0] + dy * n[1] + dz * n[2]
        t = np.clip(a / L + 0.5, 0, 1)
        w = W * (0.35 + 0.65 * np.sqrt(np.clip(1 - (2 * t - 0.75) ** 2 / 1.6, 0, 1)))
        rho = np.sqrt((b / w) ** 2 + (a / (L / 2)) ** 2)
        if back is None:
            return np.maximum(rho - 1.0, np.abs(h) - T) * min(W, L / 2) * 0.8
        hb = -(0.25 * T + back * np.sqrt(np.clip(1 - rho ** 2, 0, 1)))
        return np.maximum(np.maximum(rho - 1.0, h - T), hb - h) * min(W, L / 2) * 0.6

    e = max(L, W) + T + (back or 0)
    return Func(fn, c - e, c + e)


def build(seed=4949):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 18.0), config.vox(0.07))
    G = H + 0.2
    # ---- rush mat
    f.add(Box(np.array([0, 0.5, G + 0.2]), (5.5, 4.5, 0.4), 0.1), k=0.05)
    for j in range(10):
        f.sub(Box(np.array([0, -3.5 + 0.9 * j, G + 0.62]), (5.4, fp(0.12, 0.15), 0.12), 0.02), k=0.01)
    T = G + 0.6
    # ---- seated figure: crossed legs, robes
    f.add(Ellipsoid(np.array([0, -0.2, T + 1.1]), (3.6, 2.6, 1.3)), k=0.6)  # crossed legs under the robe
    for sx in (-1, 1):
        f.add(Ellipsoid(np.array([sx * 1.8, -1.5, T + 0.7]), (1.6, 1.3, 0.8), rot_matrix(0, 0, sx * 30)), k=0.4)
    tc = np.array([0, 0.6, T + 4.6])
    f.add(Ellipsoid(tc, (2.3, 1.7, 2.8)), k=0.8)  # robed torso
    for sx in (-1, 1):
        f.add(Tube([tc + np.array([sx * 0.8, -1.2, 2.4]), tc + np.array([-sx * 0.3, -1.7, 0.4]), tc + np.array([-sx * 0.5, -1.7, -1.4])], [fp(0.3, 0.47)] * 3), k=0.12)  # crossed collar
    KS = spline([tc + np.array([-1.6, -0.9, 2.0]), tc + np.array([0.2, -1.8, 0.2]), tc + np.array([1.8, -1.0, -1.6])], 6)
    for i in range(0, len(KS) - 1):  # kesa: a stole sewn of rectangular patches
        q = (KS[i] + KS[i + 1]) / 2
        g = _n(np.array([(q[0] - tc[0]) / 2.3 ** 2, (q[1] - tc[1]) / 1.7 ** 2, (q[2] - tc[2]) / 2.8 ** 2]))
        t = _n(KS[i + 1] - KS[i])
        w = _n(np.cross(g, t))
        t = np.cross(w, g)
        L_ = np.linalg.norm(KS[i + 1] - KS[i]) / 2 - fp(0.06, -0.08)
        f.add(Box(q - g * 0.05, (L_, 0.62, fp(0.3, 0.46)), 0.05, np.column_stack([t, w, g])), k=0.04)
        if not config.FDM and i % 2 == 0:
            f.sub(Box(q + g * 0.25, (L_ * 0.95, 0.04, 0.06), 0.01, np.column_stack([t, w, g])), k=0.01)  # seam down the patch
    nkc = tc + np.array([0, -0.15, 2.3])
    for jb in range(18):  # rosary hung round the neck, falling over the chest
        a = jb * 2 * math.pi / 18
        pb = nkc + np.array([1.05 * math.cos(a), 0.75 * math.sin(a) - 0.25 * (1 - math.sin(a)), 0.95 * math.sin(a) - 0.45])
        f.add(Sphere(pb, fp(0.26, 0.42)), k=0.05)
    f.add(Sphere(nkc + np.array([0, -1.35, -1.55]), fp(0.34, 0.47)), k=0.05)  # parent bead
    f.add(Tube([nkc + np.array([0, -1.4, -1.85]), nkc + np.array([0, -1.45, -2.6])], [fp(0.22, 0.46), fp(0.28, 0.48)]), k=0.04)  # tassel
    # ---- the small biwa held in the playing position: body on the right knee, neck rising over the left shoulder
    bc = np.array([-0.7, -2.45, T + 2.7])
    bu = _n(np.array([0.75, 0.2, 1.0]))
    bn = np.array([0, -1.0, 0.0])
    bn = _n(bn - np.dot(bn, bu) * bu)
    bs = _n(np.cross(bu, bn))
    f.add(_pear(bc, bu, bn, 3.6, 1.5, 0.3, back=0.75), k=0.05)
    nk0 = bc + bu * 1.6
    nk1 = nk0 + bu * 2.6
    f.add(Tube([nk0, nk1], [fp(0.35, 0.48), fp(0.32, 0.47)]), k=0.05)  # neck
    pgx = nk1 + _n(bu - bn * 1.2) * 1.0
    f.add(Tube([nk1, pgx], [fp(0.34, 0.48), fp(0.3, 0.47)]), k=0.04)  # bent pegbox
    for t in (0.35, 0.75):
        q = nk1 + (pgx - nk1) * t
        for sg in (-1, 1):
            f.add(Tube([q, q + bs * sg * 0.7], [fp(0.27, 0.46)] * 2), k=0.03)  # pegs
    f.add(Box(bc - bu * 1.0 + bn * 0.3, (0.6, 0.22, fp(0.18, 0.46)), 0.05, np.column_stack([bs, bu, bn])), k=0.03)  # bridge
    for jx in range(4):  # strings, half sunk into the face
        x = (jx - 1.5) * 0.2
        f.add(Tube([bc - bu * 1.0 + bn * 0.3 + bs * x, nk1 + bn * 0.3 + bs * x * 0.6], [fp(0.14, 0.26)] * 2), k=0.01)
    for t in (0.25, 0.5, 0.75):
        f.add(Box(nk0 + (nk1 - nk0) * t + bn * 0.3, (0.42, 0.12, fp(0.14, 0.25)), 0.03, np.column_stack([bs, bu, bn])), k=0.02)  # frets
    # ---- arms in wide sleeves: the right strikes with the bachi, the left stops the strings on the neck
    for sx in (-1, 1):
        sh = tc + np.array([sx * 2.1, 0, 1.6])
        if sx < 0:
            hd = bc + bn * 0.55 + bs * 0.2 - bu * 0.2 + np.array([-0.3, 0, 0])
            el = sh + np.array([-0.9, -1.0, -2.1])
        else:
            hd = nk0 + bu * 1.4
            el = sh + np.array([0.9, -1.2, -1.4])
        f.add(Tube([sh, el], [0.9, 0.85]), k=0.4)
        sv = el + np.array([sx * 0.2, 0.3, -0.7])
        f.add(Ellipsoid(sv, (0.95, 1.3, 1.3)), k=0.4)  # hanging sleeve
        for o in (-0.45, 0.0, 0.45):  # sleeve folds
            f.add(Tube([sv + np.array([sx * 0.72, o * 1.5, 0.6]), sv + np.array([sx * 0.8, o * 1.7, -0.9])], [fp(0.29, 0.47), fp(0.3, 0.48)]), k=0.2)
        f.add(Tube([el, hd - _n(hd - el) * 0.4], [0.75, fp(0.4, 0.5)]), k=0.25)
        if sx > 0:  # left hand: fingers curled over the neck, pressing the strings, thumb behind
            f.add(Ellipsoid(hd - bn * 0.45 + bs * 0.1, (0.4, 0.45, 0.32), np.column_stack([bs, bu, bn])), k=0.1)
            if config.FDM:
                f.add(Sphere(hd, 0.55), k=0.12)
            else:
                for k_ in range(4):
                    q = hd + bu * (0.25 * (k_ - 1.5))
                    F = spline([q - bn * 0.3 - bs * 0.45, q + bn * 0.05 - bs * 0.55, q + bn * 0.45 - bs * 0.1, q + bn * 0.42 + bs * 0.15], 2)
                    f.add(Tube(F, [0.27] * len(F)), k=0.04)
        else:  # right hand gripping the fan-shaped bachi against the strings
            f.add(Sphere(hd, fp(0.45, 0.55)), k=0.12)
            if not config.FDM:
                for k_ in range(4):
                    q = hd + np.array([0, 0, 0.22 * (k_ - 1.5)])
                    f.add(Tube(spline([q + np.array([0.15, 0.2, 0]), q + np.array([0.45, -0.15, 0]), q + np.array([0.25, -0.45, 0])], 2), [0.27] * 5), k=0.04)
            pb = hd + np.array([0.35, -0.3, 0.15])
            bd = _n(np.array([0.9, 0.1, 0.45]))
            bw_ = _n(np.cross(bd, bn))
            f.add(Tube([hd + np.array([0.0, 0, -0.1]), pb], [fp(0.25, 0.47)] * 2), k=0.04)  # bachi grip

            def bachi(X, Y, Z, pb=pb, bd=bd, bw_=bw_):
                PX, PY, PZ = X - pb[0], Y - pb[1], Z - pb[2]
                t = PX * bd[0] + PY * bd[1] + PZ * bd[2]
                v = PX * bw_[0] + PY * bw_[1] + PZ * bw_[2]
                h = PX * bn[0] + PY * bn[1] + PZ * bn[2]
                return np.maximum(np.maximum(np.abs(h) - fp(0.28, 0.47), np.abs(v) - (0.2 + 0.55 * np.clip(t / 1.5, 0, 1))), np.maximum(-t, t - 1.5))

            f.add(Func(bachi, pb - 2.0, pb + 2.0), k=0.03)  # the fan blade of the bachi
    # ---- the biwa head: pear-shaped lute body for a face, bent pegbox topknot
    nb = tc + np.array([0, -0.3, 2.6])
    f.add(Tube([tc + np.array([0, 0, 2.2]), nb + np.array([0, 0, 0.4])], [0.8, 0.7]), k=0.3)
    hc = nb + np.array([0, -0.3, 2.7])
    hu = _n(np.array([0, -0.18, 1.0]))  # tilted a little forward
    hn = _n(np.array([0, -1.0, -0.18]))
    f.add(_pear(hc, hu, hn, 5.0, 2.0, 0.45, back=1.3), k=0.2)  # domed, rounded back
    hs = _n(np.cross(hu, hn))
    f.add(Box(hc - hu * 1.3 + hn * 0.45, (1.0, 0.25, fp(0.25, 0.46)), 0.08, np.stack([hs, hn, hu], 1)), k=0.03)  # bridge (a mouth)
    for sx in (-1, 1):  # crescent sound holes (eyes)
        f.sub(Ellipsoid(hc + hs * sx * 0.75 + hu * 0.4 + hn * 0.45, (0.45, 0.25, 0.2), np.stack([hs, hn, hu], 1)), k=0.03)
    for j in range(4):  # strings from the bridge up the face and the neck
        x = (j - 1.5) * 0.28
        p0 = hc - hu * 1.3 + hn * 0.5 + hs * x
        p1 = hc + hu * 5.0 + hn * 0.45 + hs * x * 0.5
        f.add(Tube([p0, p1], [fp(0.15, 0.3)] * 2), k=0.01)
    hk0 = hc + hu * 2.3
    hk1 = hk0 + hu * 2.8
    f.add(Tube([hk0, hk1], [0.55, 0.5]), k=0.1)  # neck
    for t in (0.2, 0.45, 0.7):
        f.add(Box(hk0 + (hk1 - hk0) * t + hn * 0.45, (0.55, 0.2, fp(0.15, 0.3)), 0.04, np.stack([hs, hn, hu], 1)), k=0.02)  # frets
    pg = hk1 + _n(hu * 0.3 - hn * 1.0) * 1.6
    f.add(Tube([hk1, pg], [0.5, 0.45]), k=0.1)  # pegbox bent back like a topknot
    for t in (0.3, 0.7):
        q = hk1 + (pg - hk1) * t
        for sx in (-1, 1):
            f.add(Tube([q + hs * sx * 0.3, q + hs * sx * 1.1], [fp(0.27, 0.46), fp(0.32, 0.48)]), k=0.03)  # pegs
    HEAD_TOP = float(max(hk1[2], pg[2]) + 0.6 - H)
    # ---- straw hat, staff and an offering bowl beside it
    hat = np.array([5.8, -4.5, T])
    f.add(Cone(hat + np.array([0, 0, fp(0.0, -0.45)]), hat + np.array([0, 0, 1.6]), 2.4, 0.45), k=0.1)
    for r in (0.9, 1.7):
        f.sub(Torus(hat + np.array([0, 0, 1.4 - 0.6 * r]), (0, 0, 1), r * 1.05 + 0.1, fp(0.1, 0.14)), k=0.01)
    f.add(Tube([np.array([-6.5, -6.0, G + 0.35]), np.array([-4.0, 7.0, G + 0.35])], [fp(0.35, 0.5)] * 2), k=0.03)  # staff laid down
    bw = np.array([-5.2, 3.0, G])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - bw[0]) ** 2 + (Y - bw[1]) ** 2 + (Z - bw[2] - 1.0) ** 2) - 1.1, Z - (bw[2] + 1.0)),
               bw - 1.5, bw + 1.5), k=0.05)
    f.sub(Sphere(bw + np.array([0, 0, 1.3]), fp(0.75, 0.6)), k=0.03)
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


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/biwa_bokuboku.py",
#  "items": [
#   {"id": "detail:biwa_bokuboku", "name": "Biwa-bokuboku", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/biwa_bokuboku.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "environment": ["temple"],
#     "features": ["lute head", "monk's robes", "musician"],
#     "gear": ["biwa", "plectrum", "staff", "straw hat"],
#     "origin": ["japanese"],
#     "pose": ["seated on a mat playing a biwa"],
#     "race": ["biwa_bokuboku"],
#     "role": ["tsukumogami"]}}
#  ]}
# ///

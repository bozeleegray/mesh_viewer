"""Shiro-uneri, Medium, 25 mm base: the white undulator of Japanese folklore (Toriyama Sekien), a tsukumogami born
from an old, worn-out mosquito net or dust rag, which becomes a dragon of tattered cloth that flies about and
wraps itself round people's faces with its damp, musty fabric. It rises out of a wooden cleaning bucket in a
kitchen corner, a ragged cloth dragon coiling up into the air, its body a long twisting strip of torn rag with frayed
edges and stitched patches, its head a knotted bunch of rag with button eyes and a gaping mouth, a broom and a
dustpan beside the bucket.

Built directly as one signed-distance field in the 25 mm frame: a wooden bucket with hoops; a long,
twisting, ribbon-like cloth body whose width and twist vary along its length, frayed tassels along both edges,
stitched patches and knots; a head of knotted rag with a fringe mane, two button eyes, a gaping mouth and two
whisker tails; a broom and a dustpan on the floorboards.

Base (flagstone): a kitchen floor.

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

META = {"name": "Shiro-uneri", "diam": 25.0, "size": "M", "height": 18.0, "color": (225, 220, 205)}
TAGS = {"category": "monster", "race": "shiro_uneri", "creature_type": "construct", "role": "tsukumogami",
        "weapons": [], "gear": ["bucket", "broom", "dustpan"], "armor": "none",
        "features": ["cloth dragon", "frayed rag", "button eyes"],
        "pose": "coiling up out of a cleaning bucket"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=5959):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 19.0), config.vox(0.07))
    G = H + 0.2
    # ---- wooden bucket with staves and hoops
    bc = np.array([2.5, 3.5, G])
    BR, BH = 3.0, 4.2

    def bucket(X, Y, Z):
        r = np.sqrt((X - bc[0]) ** 2 + (Y - bc[1]) ** 2)
        rad = BR + 0.12 * (Z - bc[2])
        outer = np.maximum(r - rad, np.maximum(Z - (bc[2] + BH), (bc[2] - 0.5) - Z))
        inner = np.maximum(r - (rad - 1.0), (bc[2] + 0.8) - Z)
        return np.maximum(outer, -inner)

    f.add(Func(bucket, (bc[0] - 4, bc[1] - 4, G - 0.6), (bc[0] + 4, bc[1] + 4, G + BH + 0.2)), k=0.05)
    for z in (1.0, 3.2):
        f.add(Torus(bc + np.array([0, 0, z]), (0, 0, 1), BR + 0.12 * z + 0.05, 0.25), k=0.03)  # hoops
    # ---- the long, twisting cloth body coiling up out of the bucket
    path = spline([bc + np.array([0, 0, 1.0]), bc + np.array([0.6, -0.5, 6.0]), bc + np.array([-2.8, -2.0, 8.5]), bc + np.array([-5.5, 0.5, 10.5]),
                   bc + np.array([-4.5, 3.5, 12.5]), bc + np.array([-1.5, 1.5, 14.0]), bc + np.array([-1.8, -2.5, 14.4])], 6)
    P = np.array(path)
    seg = np.linalg.norm(np.diff(P, axis=0), axis=1)
    cum = np.concatenate([[0], np.cumsum(seg)])
    S = [np.array([np.interp(s, cum, P[:, k]) for k in range(3)]) for s in np.arange(0, cum[-1], 0.35)]
    n = len(S)
    for i in range(n):
        p = S[i]
        d = _n(S[min(i + 1, n - 1)] - S[max(i - 1, 0)])
        ref = _n(np.cross(d, np.array([0.3, 0.2, 1.0])))
        tw = 2.2 * i / n * math.pi
        w = _n(ref * math.cos(tw) + np.cross(d, ref) * math.sin(tw))  # width direction, twisting
        t_ = _n(np.cross(d, w))
        width = 1.1 + 0.5 * math.sin(i / n * math.pi) + 0.15 * math.sin(i * 0.9)
        rot = np.stack([w, d, t_], 1)
        f.add(Ellipsoid(p, (width, 0.5, 0.46), rot), k=0.12)  # ribbon of cloth
        if i % 3 == 0 and 3 < i < n - 6:  # frayed tassels along both edges
            for s in (-1, 1):
                e = p + w * s * width * 0.95
                f.add(Cone(e, e + w * s * 0.6 + np.array([0, 0, -0.45]), 0.32, rf(0.22)), k=0.04)
        if i % 11 == 5:  # stitched patches
            f.add(Box(p + t_ * 0.3, (0.55, 0.5, 0.12), 0.05, rot), k=0.03)
            for k_ in (-1, 1):
                f.add(Tube([p + t_ * 0.42 + w * k_ * 0.55 - d * 0.45, p + t_ * 0.42 + w * k_ * 0.55 + d * 0.45], [0.12 if rf(0.12) == 0.12 else 0.16] * 2), k=0.01)
    knot = S[n // 2]
    f.add(Sphere(knot, 0.95), k=0.2)  # a knot in the rag
    # ---- head: a knotted bunch of rag with button eyes and a gaping mouth
    hd_dir = _n(S[-1] - S[-4])
    hc = S[-1] + hd_dir * 0.6
    fwd = _n(np.array([hd_dir[0], hd_dir[1], -0.2]))
    up = _n(np.cross(np.cross(fwd, np.array([0, 0, 1.0])), fwd))
    side = _n(np.cross(fwd, up))
    rot = np.stack([side, fwd, up], 1)
    f.add(Ellipsoid(hc, (1.3, 1.6, 1.1), rot), k=0.3)
    f.add(Ellipsoid(hc + fwd * 1.3 + up * 0.25, (0.95, 0.9, 0.5), rot), k=0.2)  # upper jaw flap
    f.add(Ellipsoid(hc + fwd * 1.2 - up * 0.65, (0.85, 0.85, 0.35), rot), k=0.2)  # lower jaw flap
    f.sub(Ellipsoid(hc + fwd * 1.6 - up * 0.2, (0.6, 0.7, 0.25), rot), k=0.05)  # gaping mouth
    for s in (-1, 1):
        e = hc + side * s * 0.75 + fwd * 0.6 + up * 0.6
        f.add(Ellipsoid(e, (0.42, 0.25, 0.42), rot), k=0.03)  # button eye
        for k_ in (-1, 1):
            f.sub(Sphere(e + fwd * 0.22 + side * 0.12 * k_, 0.08 if rf(0.08) == 0.08 else 0.12), k=0.01)  # thread holes
        w0 = hc + side * s * 0.7 + fwd * 1.5
        f.add(Tube(spline([w0, w0 + side * s * 1.0 + fwd * 0.6, w0 + side * s * 1.8 + fwd * 0.4 - up * 0.6], 2), [0.35, 0.32, 0.3, 0.28, rf(0.25)]), k=0.05)  # whisker tails
    for j in range(7):  # fringe mane
        a = math.radians(-90 + 30 * j)
        b = hc - fwd * 0.4 + side * 0.95 * math.sin(a) + up * 0.95 * math.cos(a) * 0.9
        f.add(Cone(b, b - fwd * 1.2 + (side * math.sin(a) + up * math.cos(a)) * 0.5, 0.38, rf(0.22)), k=0.06)
    HEAD_TOP = float(max(p[2] for p in S) + 1.4 - H)
    # ---- broom and dustpan
    bb = np.array([-6.5, -4.0, G + 0.35])
    bd = _n(np.array([1.0, 0.3, 0]))
    f.add(Tube([bb - bd * 3.0, bb + bd * 2.2], [0.3, 0.3]), k=0.03)  # handle
    f.add(Func(lambda X, Y, Z: np.maximum(np.maximum(np.abs((X - bb[0]) * bd[1] - (Y - bb[1]) * bd[0]) - 0.6 - 0.35 * np.clip(((X - bb[0]) * bd[0] + (Y - bb[1]) * bd[1] - 2.2) / 2.0, 0, 1),
                                                     np.abs(Z - bb[2]) - 0.32),
                                          np.maximum(2.2 - ((X - bb[0]) * bd[0] + (Y - bb[1]) * bd[1]), ((X - bb[0]) * bd[0] + (Y - bb[1]) * bd[1]) - 4.4)),
               bb - 5, bb + 5), k=0.05)  # straw head
    dp = np.array([5.5, -5.5, G + 0.25])
    f.add(Box(dp, (1.5, 1.2, 0.3), 0.08, rot_matrix(0, 0, -25)), k=0.03)
    f.add(Box(dp + np.array([0.45, 0.95, 0.5]), (1.5, 0.3, 0.6), 0.08, rot_matrix(0, 0, -25)), k=0.03)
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
    """Top of the cloth dragon's coil above the base top."""
    return HEAD_TOP

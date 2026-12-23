"""Kosode-no-te, Medium, 25 mm base: the kimono hands of Japanese folklore (Toriyama Sekien), a tsukumogami born of a
courtesan's kosode kimono sold on after her death; at night, pale, skeletal hands reach out of its sleeves, still
longing to wear it. The empty kimono hangs spread on its lacquered ikō rack in a dark room, and from both sleeves
long, thin, grasping hands reach out, a third pale hand creeping out of the hem.

Built directly as one signed-distance field in the 25 mm frame: an ikō kimono rack of two posts on feet and a
crossbar with upturned ends; the kosode hanging over it, spread like a screen, with folds, a collar band, wide
sleeves with open cuffs and a hem band; three pale, bony hands with long fingers reaching from the sleeve cuffs and
the hem; a lacquered clothes chest and a mirror stand.

Base (flagstone): a dark room floor.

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

META = {"name": "Kosode-no-te", "diam": 25.0, "size": "M", "height": 16.0, "color": (150, 60, 80)}
TAGS = {"category": "monster", "race": "kosode_no_te", "creature_type": "undead", "role": "tsukumogami",
        "weapons": [], "gear": ["kimono rack"], "armor": "none",
        "features": ["haunted kimono", "skeletal hands", "kimono rack"],
        "pose": "hanging spread on its rack, hands reaching from the sleeves"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _hand(f, wrist, d, up, rf, spread=1.0):
    """A long bony hand from wrist pointing along d, palm normal `up`."""
    d, up = _n(d), _n(up)
    side = _n(np.cross(d, up))
    palm = wrist + d * 0.7
    f.add(Ellipsoid(palm, (0.55, 0.65, 0.28), np.stack([side, d, up], 1)), k=0.1)
    for k_ in range(4):
        b = palm + side * (k_ - 1.5) * 0.28 + d * 0.45
        fd = _n(d + side * (k_ - 1.5) * 0.15 * spread)
        F = spline([b, b + fd * 0.8 + up * 0.15, b + fd * 1.4 - up * 0.2, b + fd * 1.7 - up * 0.6], 2)
        f.add(Tube(F, [0.3] * len(F)), k=0.04)
    t = palm - side * 0.5
    f.add(Tube(spline([t, t - side * 0.5 + d * 0.4, t - side * 0.6 + d * 0.9], 2), [0.3] * 5), k=0.04)  # thumb


def build(seed=4747):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 17.0), config.vox(0.07))
    G = H + 0.2
    # ---- ikō rack: two posts on feet, crossbar with upturned ends
    yb = 2.5
    for sx in (-1, 1):
        x = sx * 6.0
        f.add(Box(np.array([x, yb, G + 0.3]), (0.45, 2.2, 0.35), 0.1), k=0.03)  # foot
        f.add(Box(np.array([x, yb, G + 7.0]), (0.35, 0.35, 7.0), 0.05), k=0.03)  # post
    f.add(Box(np.array([0, yb, G + 13.6]), (6.2, 0.38, 0.38), 0.05), k=0.03)  # crossbar
    for sx in (-1, 1):
        f.add(Tube(spline([np.array([sx * 6.0, yb, G + 13.6]), np.array([sx * 7.3, yb, G + 13.8]), np.array([sx * 8.0, yb, G + 14.6])], 2), [0.38] * 5), k=0.05)  # upturned ends
    f.add(Box(np.array([0, yb, G + 11.0]), (6.0, 0.3, 0.3), 0.05), k=0.03)  # lower bar
    # ---- the kosode hanging spread over the bar
    yk = yb - 0.55

    def kimono(X, Y, Z):
        # body panel: from bar down to the hem, slightly flared, with vertical folds
        u = np.clip((G + 13.3 - Z) / 11.0, 0, 1)
        half = 2.6 + 0.6 * u
        fold = 0.18 * np.sin(X * 2.4) * u
        d_body = np.maximum(np.maximum(np.abs(X) - half, np.abs(Y - yk - fold) - 0.4),
                            np.maximum(Z - (G + 13.3), (G + 2.3 - 0.25 * np.sin(X * 1.3)) - Z))
        # sleeves: wide panels hanging from the bar out to each side
        d_sl = np.maximum(np.maximum(np.abs(np.abs(X) - 4.6) - 2.0, np.abs(Y - yk - 0.1 * np.sin(Z * 2)) - 0.4),
                          np.maximum(Z - (G + 13.3), (G + 8.0) - Z))
        return np.minimum(d_body, d_sl)

    f.add(Func(kimono, (-7.0, yk - 1.0, G + 1.5), (7.0, yk + 1.0, G + 13.6)), k=0.1)
    f.add(Tube([np.array([-1.0, yk - 0.35, G + 13.3]), np.array([-0.2, yk - 0.4, G + 7.5]), np.array([0.6, yk - 0.4, G + 2.4])], [0.35, 0.35, 0.35]), k=0.08)  # collar band / front edge
    f.add(Box(np.array([0, yk - 0.05, G + 2.4]), (3.2, 0.5, 0.35), 0.1), k=0.05)  # hem band
    for z in (G + 6.5, G + 10.5):  # a scattered crest pattern
        for x in (-1.6, 1.6):
            f.add(Torus(np.array([x, yk - 0.42, z]), (0, 1, 0), 0.5, 0.14 if rf(0.14) == 0.14 else 0.18), k=0.02)
    for sx in (-1, 1):  # sleeve cuff openings, rolled
        f.add(Tube([np.array([sx * 4.3, yk - 0.4, G + 9.0]), np.array([sx * 5.8, yk - 0.4, G + 8.4])], [0.45, 0.45]), k=0.08)
    # ---- the pale, bony hands reaching out
    for sx in (-1, 1):
        cuff = np.array([sx * 5.0, yk - 0.7, G + 8.8])
        el = cuff + np.array([sx * 0.4, -1.6, -0.3])
        wr = el + np.array([sx * 0.3, -1.8, 0.6])
        f.add(Tube(spline([cuff, el, wr], 2), [0.38, 0.33, 0.3, 0.28, 0.27]), k=0.1)  # thin forearm
        _hand(f, wr, np.array([sx * 0.25, -1.0, 0.35]), np.array([0, 0.3, 1.0]), rf)
    hm = np.array([1.0, yk - 0.6, G + 2.4])  # a third hand creeping from the hem toward the floor
    wr = hm + np.array([0.3, -1.6, -1.4])
    f.add(Tube(spline([hm, hm + np.array([0.1, -0.9, -0.3]), wr], 2), [0.36, 0.32, 0.3, 0.28, 0.27]), k=0.1)
    _hand(f, wr, np.array([0.2, -1.0, -0.15]), np.array([0, 0.1, 1.0]), rf, spread=1.6)
    HEAD_TOP = float(G + 14.8 - H)
    # ---- lacquered clothes chest and a mirror stand
    ch = np.array([-6.0, -5.0, G])
    f.add(Box(ch + np.array([0, 0, 1.3]), (2.0, 1.4, 1.3), 0.15, rot_matrix(0, 0, 20)), k=0.03)
    f.add(Box(ch + np.array([0, 0, 2.7]), (2.15, 1.55, 0.2), 0.1, rot_matrix(0, 0, 20)), k=0.03)
    for z in (0.8, 1.8):
        f.sub(Box(ch + np.array([0.48 * 0.3, -1.4 * 0.95, z]), (1.6, 0.12, 0.08 if rf(0.08) == 0.08 else 0.15), 0.02, rot_matrix(0, 0, 20)), k=0.01)
    ms = np.array([6.3, -5.0, G])
    f.add(Box(ms + np.array([0, 0, 0.4]), (1.2, 0.9, 0.4), 0.1), k=0.03)
    f.add(Tube([ms + np.array([0, 0, 0.8]), ms + np.array([0, 0, 3.0])], [0.3, 0.3]), k=0.03)
    f.add(Ellipsoid(ms + np.array([0, 0, 4.0]), (1.1, 0.45, 1.1)), k=0.05)  # round mirror
    f.add(Torus(ms + np.array([0, -0.2, 4.0]), (0, 1, 0), 1.05, 0.15 if rf(0.15) == 0.15 else 0.18), k=0.02)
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
    """Top of the rack's upturned ends above the base top."""
    return HEAD_TOP

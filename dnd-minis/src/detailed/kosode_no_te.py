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
    """A long, bony hand from wrist pointing along d, palm normal `up`: wrist bones, knuckles, long nails."""
    fp = config.fdm_pick
    d, up = _n(d), _n(up)
    side = _n(np.cross(d, up))
    palm = wrist + d * 0.7
    f.add(Ellipsoid(palm, (0.55, 0.65, fp(0.28, 0.42)), np.stack([side, d, up], 1)), k=0.1)
    for o in (-0.25, 0.25):
        f.add(Sphere(wrist + side * o + up * 0.12, fp(0.24, 0.36)), k=0.06)  # wrist bones
    fr = fp(0.28, 0.46)
    for k_ in range(4):
        b = palm + side * (k_ - 1.5) * 0.28 + d * 0.45
        fd = _n(d + side * (k_ - 1.5) * 0.15 * spread)
        F = spline([b, b + fd * 0.8 + up * 0.15, b + fd * 1.4 - up * 0.2, b + fd * 1.7 - up * 0.6], 2)
        f.add(Tube(F, [fr] * len(F)), k=0.04)
        for q in (b, F[2], F[4]):
            f.add(Sphere(q + up * 0.05, fr * 1.25), k=0.04)  # knuckles
        tip = F[-1]
        f.add(Cone(tip, tip + _n(F[-1] - F[-2]) * 0.45, fr, rf(0.2)), k=0.03)  # long nail
    t = palm - side * 0.5
    T = spline([t, t - side * 0.5 + d * 0.4, t - side * 0.6 + d * 0.9], 2)
    f.add(Tube(T, [fr] * 5), k=0.04)  # thumb
    f.add(Cone(T[-1], T[-1] + _n(T[-1] - T[-2]) * 0.45, fr, rf(0.12)), k=0.03)


def build(seed=4747):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 17.0), config.vox(0.07))
    G = H + 0.2
    # ---- ikō rack: two posts on feet, crossbar with upturned ends
    yb = 2.5
    for sx in (-1, 1):
        x = sx * 6.0
        f.add(Box(np.array([x, yb, G + 0.3]), (0.45, 2.2, fp(0.35, 0.47)), 0.1), k=0.03)  # foot
        f.add(Box(np.array([x, yb, G + 7.0]), (fp(0.35, 0.47), fp(0.35, 0.47), 7.0), 0.05), k=0.03)  # post
    f.add(Box(np.array([0, yb, G + 13.6]), (6.2, fp(0.38, 0.48), fp(0.38, 0.48)), 0.05), k=0.03)  # crossbar
    for sx in (-1, 1):
        f.add(Tube(spline([np.array([sx * 6.0, yb, G + 13.6]), np.array([sx * 7.3, yb, G + 13.8]), np.array([sx * 8.0, yb, G + 14.6])], 2), [fp(0.38, 0.48)] * 5), k=0.05)  # upturned ends
    f.add(Box(np.array([0, yb, G + 11.0]), (6.0, fp(0.3, 0.47), fp(0.3, 0.47)), 0.05), k=0.03)  # lower bar
    # ---- the kosode hanging spread over the bar
    yk = yb - 0.55

    kth = fp(0.38, 0.56)
    ZT = G + 13.3

    def fold_y(X, Z):
        u = np.clip((ZT - Z) / 11.0, 0, 1)
        return 0.3 * np.sin(X * 2.1 + 0.6 * np.sin(Z * 0.7)) * u + 0.25 * np.sin(X * 0.9 + 1.0) * u * u

    def sleeve_y(X, Z):
        ax_ = np.abs(X)
        twist = -1.1 * np.exp(-((ax_ - 5.0) ** 2 / 1.4 + (Z - (G + 8.9)) ** 2 / 1.2))  # dragged forward where the arms come out
        return 0.18 * np.sin(Z * 1.8 + ax_) + twist - 0.3 * np.clip((G + 11.0 - Z) / 3.0, 0, 1)

    def kimono(X, Y, Z):
        # body panel: hanging from the bar to the hem, flaring, in deep, uneven folds
        u = np.clip((ZT - Z) / 11.0, 0, 1)
        half = 2.6 + 0.6 * u
        d_body = np.maximum(np.maximum(np.abs(X) - half, np.abs(Y - yk - fold_y(X, Z)) - kth),
                            np.maximum(Z - ZT, (G + 2.3 - 0.3 * np.sin(X * 1.3)) - Z))
        # sleeves: wide panels sagging from the bar, their lower edges dipping, twisted forward at the cuffs
        ax_ = np.abs(X)
        zb = G + 8.0 - 0.7 * np.sin(np.clip((ax_ - 2.6) / 4.0, 0, 1) * np.pi)
        d_sl = np.maximum(np.maximum(np.abs(ax_ - 4.6) - 2.0, np.abs(Y - yk - sleeve_y(X, Z)) - kth),
                          np.maximum(Z - ZT, zb - Z))
        return np.minimum(d_body, d_sl) * 0.8

    f.add(Func(kimono, (-7.0, yk - 2.4, G + 1.5), (7.0, yk + 1.2, G + 13.6)), k=0.1)
    for sx in (-1, 1):  # rolled hems down the body's side edges and along the sleeves' sagging lower edges
        E = []
        for z in np.linspace(G + 2.5, G + 11.0, 10):
            u = (ZT - z) / 11.0
            x = sx * (2.6 + 0.6 * u - 0.05)
            E.append(np.array([x, yk + float(fold_y(np.array(x), np.array(z))), z]))
        f.add(Tube(E, [kth + 0.06] * len(E)), k=0.1)
        E = []
        for ax_ in np.linspace(2.8, 6.5, 9):
            z = G + 8.0 - 0.7 * math.sin(min(max((ax_ - 2.6) / 4.0, 0), 1) * math.pi) + 0.05
            E.append(np.array([sx * ax_, yk + float(sleeve_y(np.array(sx * ax_), np.array(z))), z]))
        f.add(Tube(E, [kth + 0.06] * len(E)), k=0.1)
    f.add(Tube([np.array([-6.6, yb, G + 13.45]), np.array([6.6, yb, G + 13.45])], [fp(0.62, 0.66)] * 2), k=0.15)  # cloth folded over the bar
    f.add(Tube([np.array([-1.0, yk - 0.35, G + 13.3]), np.array([-0.2, yk - 0.45, G + 7.5]), np.array([0.6, yk - 0.45, G + 2.4])], [fp(0.35, 0.5)] * 3), k=0.08)  # collar band / front edge
    f.add(Box(np.array([0, yk - 0.05, G + 2.4]), (3.2, fp(0.5, 0.6), 0.35), 0.1), k=0.05)  # hem band
    # a raised cherry-blossom pattern scattered over the kosode, with a branch
    blossoms = [(-1.9, 11.4), (-0.6, 9.8), (1.7, 10.8), (2.2, 7.6), (-2.0, 6.2), (0.9, 5.0), (-0.8, 3.6), (2.4, 3.4), (-4.4, 11.6), (4.0, 11.9), (5.6, 10.4), (-5.4, 9.7)]
    for (bx, bz) in blossoms:
        z = G + bz
        sl = abs(bx) > 2.9
        yy = yk + (float(sleeve_y(np.array(bx), np.array(z))) if sl else float(fold_y(np.array(bx), np.array(z)))) - kth
        c0 = np.array([bx, yy, z])
        for k_ in range(5):
            a = k_ * 2 * math.pi / 5 + bx
            f.add(Ellipsoid(c0 + np.array([0.3 * math.cos(a), 0, 0.3 * math.sin(a)]), (fp(0.24, 0.3), fp(0.14, 0.22), fp(0.18, 0.26)),
                            rot_matrix(0, -math.degrees(a), 0)), k=0.04)  # petals
        f.add(Sphere(c0 + np.array([0, -0.08, 0]), fp(0.13, 0.22)), k=0.03)
    BR = []
    for t in np.linspace(0, 1, 9):
        x = -2.6 + 4.8 * t
        z = G + 4.0 + 6.0 * t + 0.6 * math.sin(t * 6)
        BR.append(np.array([x, yk + float(fold_y(np.array(x), np.array(z))) - kth + 0.05, z]))
    f.add(Tube(BR, [fp(0.14, 0.4)] * len(BR)), k=0.05)  # branch
    for sx in (-1, 1):  # sleeve cuff openings, rolled and twisted toward the reaching arms
        q0 = np.array([sx * 4.3, yk - 0.6, G + 9.0])
        f.add(Tube([q0, q0 + np.array([sx * 0.8, -0.7, -0.4]), np.array([sx * 5.8, yk - 0.9, G + 8.4])], [fp(0.45, 0.5)] * 3), k=0.08)
    # ---- the pale, bony hands reaching out
    for sx in (-1, 1):
        cuff = np.array([sx * 5.0, yk - 0.7, G + 8.8])
        el = cuff + np.array([sx * 0.4, -1.6, -0.3])
        wr = el + np.array([sx * 0.3, -1.8, 0.6])
        f.add(Tube(spline([cuff, el, wr], 2), [fp(0.38, 0.5), fp(0.33, 0.48), fp(0.3, 0.47), fp(0.28, 0.47), fp(0.27, 0.47)]), k=0.1)  # thin forearm
        _hand(f, wr, np.array([sx * 0.25, -1.0, 0.35]), np.array([0, 0.3, 1.0]), rf)
    hm = np.array([1.0, yk - 0.6, G + 2.4])  # a third hand creeping from the hem toward the floor
    wr = hm + np.array([0.3, -1.6, -1.4])
    f.add(Tube(spline([hm, hm + np.array([0.1, -0.9, -0.3]), wr], 2), [fp(0.36, 0.5), fp(0.32, 0.48), fp(0.3, 0.47), fp(0.28, 0.47), fp(0.27, 0.47)]), k=0.1)
    _hand(f, wr, np.array([0.2, -1.0, -0.15]), np.array([0, 0.1, 1.0]), rf, spread=1.6)
    HEAD_TOP = float(G + 14.8 - H)
    # ---- lacquered clothes chest and a mirror stand
    ch = np.array([-6.0, -5.0, G])
    f.add(Box(ch + np.array([0, 0, 1.3]), (2.0, 1.4, 1.3), 0.15, rot_matrix(0, 0, 20)), k=0.03)
    f.add(Box(ch + np.array([0, 0, 2.7]), (2.15, 1.55, fp(0.2, 0.47)), 0.1, rot_matrix(0, 0, 20)), k=0.03)
    for z in (0.8, 1.8):
        f.sub(Box(ch + np.array([0.48 * 0.3, -1.4 * 0.95, z]), (1.6, 0.12, fp(0.08, 0.15)), 0.02, rot_matrix(0, 0, 20)), k=0.01)
    ms = np.array([6.3, -5.0, G])
    f.add(Box(ms + np.array([0, 0, 0.4]), (1.2, 0.9, fp(0.4, 0.47)), 0.1), k=0.03)
    f.add(Tube([ms + np.array([0, 0, 0.8]), ms + np.array([0, 0, 3.0])], [fp(0.3, 0.48)] * 2), k=0.03)
    f.add(Ellipsoid(ms + np.array([0, 0, 4.0]), (1.1, fp(0.45, 0.6), 1.1)), k=0.05)  # round mirror
    f.add(Torus(ms + np.array([0, -0.2, 4.0]), (0, 1, 0), 1.05, fp(0.28, 0.45)), k=0.02)
    # ---- a candle stand (shokudai) lighting the scene
    cs = np.array([-1.8, -7.2, G])
    for a in (90, 210, 330):
        r_ = math.radians(a)
        f.add(Tube([cs + np.array([0, 0, 0.9]), cs + np.array([1.0 * math.cos(r_), 1.0 * math.sin(r_), 0.15])], [fp(0.29, 0.47)] * 2), k=0.05)  # tripod feet
    f.add(Tube([cs + np.array([0, 0, 0.8]), cs + np.array([0, 0, 5.2])], [fp(0.3, 0.47)] * 2), k=0.04)  # stem
    f.add(Sphere(cs + np.array([0, 0, 2.6]), 0.4), k=0.08)  # knop
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - cs[0]) ** 2 + (Y - cs[1]) ** 2) - 0.9, np.abs(Z - cs[2] - 5.3) - fp(0.28, 0.46)),
               cs + np.array([-1.1, -1.1, 4.5]), cs + np.array([1.1, 1.1, 6.0])), k=0.05)  # drip pan
    f.add(Tube([cs + np.array([0, 0, 5.4]), cs + np.array([0, 0, 6.6])], [fp(0.32, 0.5), fp(0.3, 0.5)]), k=0.05)  # candle
    f.add(Tube([cs + np.array([0.25, -0.2, 6.4]), cs + np.array([0.33, -0.27, 5.7])], [fp(0.2, 0.3), fp(0.18, 0.3)]), k=0.05)  # drip of wax
    f.add(Cone(cs + np.array([0, 0, 6.85]), cs + np.array([0, 0, 7.6]), fp(0.3, 0.5), rf(0.1)), k=0.1)  # flame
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


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kosode_no_te.py",
#  "items": [
#   {"id": "detail:kosode_no_te", "name": "Kosode-no-te", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 16.0, "preview": "dnd-minis/previews/detail/kosode_no_te.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["haunted kimono", "kimono rack", "skeletal hands"],
#     "gear": ["kimono rack"],
#     "origin": ["japanese"],
#     "pose": ["hanging spread on its rack, hands reaching from the sleeves"],
#     "race": ["kosode_no_te"],
#     "role": ["tsukumogami"]}}
#  ]}
# ///

"""Yamabiko, Small, 25 mm base: the mountain echo of Japanese folklore, a shaggy little ape-like spirit of
the mountains that answers back whenever someone shouts in the valleys; the echo is its voice. It squats on
the lip of a mountain crag, leaning out with both hands cupped round its wide mouth as it hollers back
across the valley, its shaggy coat blowing, long arms and a short tail, a twisted pine clinging to the rock
beside it.

Built directly as one signed-distance field in the 25 mm frame: a stepped crag of rock ledges; a squat
ape-like body with a shaggy coat (locks of fur), long arms bent up to the face, hands cupped round a wide
open mouth, a round face with a broad nose, big round ears and bright eyes under a fringe, short bowed legs
with gripping feet on the ledge, a short tail; a little twisted pine growing from a crack.

Base (rocky): a mountain crag.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.undead import Tube, spline

META = {"name": "Yamabiko", "diam": 25.0, "size": "S", "height": 15.0, "color": (150, 120, 90)}
TAGS = {"category": "monster", "race": "yamabiko", "creature_type": "fey", "role": "echo",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["echo spirit", "shaggy coat", "cupped hands", "big ears"],
        "pose": "squatting on a crag, hands cupped to its mouth, hollering"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=8484):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 17.0), config.vox(0.076))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    fp = config.fdm_pick
    rock = lambda X, Y, Z: 0.1 * nz(X * 1.4, Y * 1.4, Z * 0.5)
    # ---- a crag of layered rock strata: sharp-faced slabs, a sheer drop-off at the front, stepped behind
    lrng = np.random.default_rng(seed + 7)
    for k_ in range(5):  # irregular strata: flush at the front for a sheer drop, ragged and stepped at the sides and back
        zt = G + 1.22 * (k_ + 1)
        a_ = 7.2 - 0.7 * k_ + lrng.uniform(-0.6, 0.6)
        b_ = 5.8 - 0.55 * k_ + lrng.uniform(-0.4, 0.4)
        yf = -3.25 + lrng.uniform(-0.18, 0.18)
        rz = lrng.uniform(-9, 9)
        c = np.array([0.4 - 0.3 * k_ + lrng.uniform(-0.8, 0.8), yf + b_, zt - 0.62 - (0.6 if k_ == 0 else 0.0)])
        f.add(Displace(Box(c, np.array([a_, b_, 0.62 + (0.6 if k_ == 0 else 0.0)]), 0.14, rot_matrix(0, 0, rz)), rock, 0.12), k=0.22)
    for (x, y, r_) in ((-3.2, -5.0, 0.9), (-1.8, -5.6, 0.6), (2.6, -4.9, 0.75), (4.0, -4.2, 0.5)):  # rubble fallen from the face
        r_ = r_ * fp(1.0, 1.4)
        f.add(Displace(Box(np.array([x, y, G + r_ * 0.5]), np.array([r_, r_ * 0.8, r_ * 0.6]), 0.15, rot_matrix(0, 0, x * 20)), rock, 0.12), k=0.15)
    L = G + 6.1  # ledge top
    # ---- the yamabiko squatting on the lip
    fur = lambda X, Y, Z: 0.05 * nz(X * 3, Y * 3, Z * 3)
    pel = np.array([-0.4, 0.6, L + 1.4])
    f.add(Displace(Ellipsoid(pel, (1.7, 1.5, 1.4)), fur, 0.06), k=0.5)  # squat haunches
    ch = pel + np.array([0, -0.9, 2.2])
    f.add(Displace(Ellipsoid(ch, (1.7, 1.5, 1.7), rot_matrix(-25, 0, 0)), fur, 0.06), k=0.7)  # chest leaning out
    wind = np.array([1.0, 0.25, 0.0])  # the wind off the valley, blowing its coat to its left
    tt = fp(0.34, 0.47)
    rows = ((-1.3, 9, 1.75), (-0.2, 9, 1.75), (0.9, 8, 1.6), (1.8, 7, 1.35)) if not config.FDM else ((-0.9, 7, 1.75), (0.8, 7, 1.6))
    for row, (zr, nrow, rr) in enumerate(rows):  # soft, layered tufts of fur
        for j in range(nrow):
            a_ = (j + 0.5 * (row % 2)) * 2 * math.pi / nrow
            if math.sin(a_) < -0.55 and zr > 0.0:
                continue  # keep the front of the chest clear for the arms
            o = np.array([math.cos(a_), math.sin(a_), 0])
            root = ch + np.array([o[0] * rr, o[1] * rr * 0.9, zr])
            d1 = _n(o * 0.6 + wind * 0.7 + np.array([0, 0, -0.5]))
            d2 = _n(o * 0.2 + wind * 1.0 + np.array([0, 0, -0.05]))
            m1 = root + d1 * 0.6
            tip = m1 + d2 * 0.95
            for (p0, p1, w) in ((root, m1, fp(0.5, 0.62)), (m1, tip, fp(0.36, 0.52))):  # a broad root lifting into a long, wind-drawn point
                u = _n(p1 - p0)
                v = _n(np.cross(u, o) + 1e-6)
                f.add(Displace(Ellipsoid((p0 + p1) / 2, (float(np.linalg.norm(p1 - p0)) * 0.72 + 0.12, w, tt), np.column_stack([u, v, np.cross(u, v)])), fur, 0.06), k=fp(0.15, 0.3))
    for sx in (-1, 1):  # short bowed legs, gripping feet on the ledge
        kn = pel + np.array([sx * 1.4, -1.2, 0.6])
        ft = np.array([pel[0] + sx * 1.3, pel[1] - 1.0, L + 0.3])
        f.add(Tube([pel + np.array([sx * 0.9, 0, -0.3]), kn, ft], [0.75, 0.6, 0.5]), k=0.3)
        f.add(Ellipsoid(ft + np.array([0, -0.4, 0]), (0.55, 0.85, 0.32)), k=0.15)
        for j in range(4):
            f.add(Cone(ft + np.array([-0.35 + 0.23 * j, -1.1, 0.05]), ft + np.array([-0.38 + 0.25 * j, -1.6, -0.25]), rf(0.2), rf(0.18)), k=0.04)  # toes over the lip
    f.add(Cone(pel + np.array([0, 1.3, -0.2]), pel + np.array([0.6, 2.6, 0.8]), 0.5, rf(0.3)), k=0.2)  # short tail
    # ---- round head with big ears; a short fringe and open hands either side of the hollering mouth, so the face reads
    hc = ch + np.array([0, -1.2, 2.4])
    f.add(Cone(ch + np.array([0, -0.4, 1.2]), hc + np.array([0, 0.4, -0.8]), 0.8, 0.8), k=0.3)
    f.add(Displace(Ellipsoid(hc, (1.6, 1.5, 1.5)), fur, 0.06), k=0.3)
    fy = hc[1] - 1.45
    mc = np.array([hc[0], fy - 0.2, hc[2] - 0.5])
    f.add(Ellipsoid(mc + np.array([0, 0.3, 0]), (1.0, 0.7, 0.8)), k=0.3)  # pushed-out muzzle
    f.sub(Ellipsoid(mc + np.array([0, -0.4, -0.05]), (fp(0.62, 0.52), fp(0.55, 0.45), fp(0.55, 0.45))), k=0.08)  # wide open hollering mouth
    f.add(Ellipsoid(np.array([hc[0], fy - 0.2, hc[2] + 0.2]), (0.45, 0.35, 0.3)), k=0.12)  # broad nose
    for sx in (-1, 1):
        e = np.array([hc[0] + sx * 0.6, fy + 0.15, hc[2] + 0.55])
        f.add(Sphere(e, 0.33), k=0.04)  # bright eye
        f.sub(Sphere(e + np.array([0, -0.3, 0]), 0.17), k=0.02)
        f.add(Ellipsoid(e + np.array([sx * 0.1, 0.05, 0.42]), (0.4, fp(0.2, 0.3), fp(0.16, 0.28)), rot_matrix(0, sx * 20, 0)), k=0.06)  # raised brow
        f.add(Ellipsoid(hc + np.array([sx * 1.65, 0.2, 0.4]), (fp(0.3, 0.46), 0.85, 0.95), rot_matrix(0, 0, sx * 20)), k=0.15)  # big round ear
    for j in range(7):  # a short fringe high on the brow
        x = -0.9 + 0.3 * j
        p0 = hc + np.array([x, -0.75, 1.3])
        f.add(Cone(p0, p0 + np.array([x * 0.15 + 0.15, -0.35, -0.2]), fp(0.3, 0.45), rf(0.22)), k=0.08)
    HEAD_TOP = float(hc[2] + 1.6 - H)
    for sx in (-1, 1):  # long arms up, hands held open beside the mouth like a megaphone
        sh = ch + np.array([sx * 1.6, 0, 0.9])
        el = sh + np.array([sx * 1.3, -1.2, -1.1])
        hd = mc + np.array([sx * 1.45, -0.35, 0.15])
        f.add(Displace(Tube([sh, el, hd], [0.65, 0.55, 0.45]), fur, 0.06), k=0.3)
        pn = _n(np.array([-sx * 0.8, -0.6, 0]))  # palm facing in and forward
        pu = np.array([0, 0, 1.0])
        pv = np.cross(pn, pu)
        f.add(Ellipsoid(hd, (0.6, 0.62, 0.3), np.column_stack([pu, pv, pn])), k=0.12)  # open palm
        for j in range(4):
            p0 = hd + pu * (0.45 - 0.3 * j) - pv * 0.15 * sx
            f.add(Cone(p0, p0 + _n(-pv * sx * 0.2 + np.array([0, -1.0, 0]) + pu * (0.25 - 0.15 * j)) * 0.75, rf(0.2), rf(0.18)), k=0.04)  # fingers spread forward
        f.add(Cone(hd - pu * 0.35, hd - pu * 0.5 + np.array([0, -0.6, -0.2]), rf(0.22), rf(0.19)), k=0.04)  # thumb
    # ---- a gnarled pine with flat cloud-like foliage pads, a startled bird bursting from it
    pb = np.array([4.4, 4.6, G + 4.6])
    bark = lambda X, Y, Z: 0.1 * nz(X * 2.5, Y * 2.5, Z * 1.2)
    tr = spline([pb, pb + np.array([1.0, 0.2, 1.4]), pb + np.array([-0.4, 0.6, 2.8]), pb + np.array([0.9, 0.1, 4.0]), pb + np.array([0.2, 0.4, 5.2])], 4)
    f.add(Displace(Tube(tr, [max(0.85 - 0.4 * i / (len(tr) - 1), fp(0.3, 0.55)) for i in range(len(tr))]), bark, 0.12), k=0.25)  # twisting trunk
    for i in (3, 8, 12):
        f.add(Sphere(tr[i] + np.array([0.3, -0.25, 0]), 0.45), k=0.2)  # burls
    pads = []
    for (i, d, L_) in ((5, (-1.0, -0.4, 0.25), 2.4), (9, (1.0, 0.2, 0.2), 2.0), (len(tr) - 1, (-0.3, -0.6, 0.3), 1.4)):
        b0 = tr[i]
        bd = _n(np.array(d))
        bend = b0 + bd * L_ * 0.55 + np.array([0, 0, 0.35])
        tipb = b0 + bd * L_ + np.array([0, 0, 0.3])
        f.add(Displace(Tube([b0, bend, tipb], [fp(0.4, 0.52), fp(0.32, 0.5), fp(0.28, 0.48)]), bark, 0.1), k=0.15)  # branch
        pads.append(tipb)
    pads.append(tr[-1] + np.array([0, 0, 0.4]))
    tuft = lambda X, Y, Z: fp(0.12, 0.06) * nz(X * 3, Y * 3, Z * 3)
    for c in pads:  # flat cloud pads of needles
        f.add(Displace(Ellipsoid(c + np.array([0, 0, 0.35]), (1.5, 1.2, fp(0.5, 0.62))), tuft, 0.14), k=0.2)
        for k_ in range(4):
            a_ = k_ * math.pi / 2 + 0.4
            f.add(Displace(Ellipsoid(c + np.array([0.9 * math.cos(a_), 0.75 * math.sin(a_), 0.3]), (0.8, 0.7, fp(0.42, 0.56))), tuft, 0.14), k=0.2)
    # the bird: taking off from the top pad, wings raised, one foot still on the needles
    bp = pads[-1] + np.array([-0.4, -0.6, 1.5])
    f.add(Ellipsoid(bp, (0.42, 0.65, 0.42), rot_matrix(25, 0, 0)), k=0.1)  # body
    f.add(Sphere(bp + np.array([0, -0.6, 0.35]), 0.32), k=0.08)  # head
    f.add(Cone(bp + np.array([0, -0.9, 0.35]), bp + np.array([0, -1.25, 0.3]), rf(0.15), rf(0.12)), k=0.03)  # beak
    for sx in (-1, 1):
        wr = bp + np.array([sx * 0.3, 0.05, 0.2])
        wd = _n(np.array([sx * 1.0, 0.25, 0.9]))
        wv = _n(np.cross(wd, np.array([0, 1.0, 0])))
        f.add(Ellipsoid(wr + wd * 0.9, (1.0, fp(0.42, 0.55), fp(tt, 0.52)), np.column_stack([wd, _n(np.cross(wv, wd)), wv])), k=0.08)  # raised wing
    f.add(Ellipsoid(bp + np.array([0, 0.75, -0.2]), (fp(0.3, 0.5), 0.55, fp(tt, 0.5)), rot_matrix(-30, 0, 0)), k=0.06)  # tail
    f.add(Cone(bp + np.array([0, 0.1, -0.35]), pads[-1] + np.array([0, -0.4, 0.75]), rf(0.15), rf(0.15)), k=0.05)  # leg still on the pad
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
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yamabiko.py",
#  "items": [
#   {"id": "detail:yamabiko", "name": "Yamabiko", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/yamabiko.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["mountain"],
#     "features": ["big ears", "cupped hands", "echo spirit", "shaggy coat"],
#     "origin": ["japanese"],
#     "pose": ["squatting on a crag, hands cupped to its mouth, hollering"],
#     "race": ["yamabiko"],
#     "role": ["echo"]}}
#  ]}
# ///

"""Omukade, Medium, 25 mm base: the giant centipede of Japanese folklore, the monstrous centipede of Mount Mikami
that coiled seven and a half times round the mountain and preyed on the dragon folk of Lake Biwa until the hero
Fujiwara no Hidesato shot it through the head with an arrow wetted with his spit. Here it coils round and over a
mossy crag, its armoured segments glinting, dozens of legs gripping the rock, its head reared high with venomous
forcipules spread and long antennae sweeping, a broken arrow lodged in a plate by its head.

Built directly as one signed-distance field in the 25 mm frame: a craggy rock outcrop; a long body of overlapping
armoured tergite plates spiralling up and around it, each segment with a pair of jointed legs ending in hooked
claws gripping the rock; a reared, flattened head with a ridged head shield, clusters of eyes, long segmented
antennae, mandibles and great curved forcipules; twin tail appendages; an arrow shaft with fletching stuck in a
plate.

Base (rocky): a mountainside.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Omukade", "diam": 25.0, "size": "M", "height": 17.0, "color": (120, 50, 35)}
TAGS = {"category": "monster", "race": "omukade", "creature_type": "monstrosity", "role": "giant centipede",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["giant centipede", "carapace", "armoured segments", "venomous forcipules", "arrow wound"],
        "pose": "coiled round a crag, head reared high"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=5151):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 18.0), config.vox(config.fdm_pick(0.075, 0.08)))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- craggy rock outcrop
    rc = np.array([0.5, 1.5, G])
    f.add(Displace(Ellipsoid(rc + np.array([0, 0, 2.5]), (3.4, 3.0, 4.4)), lambda X, Y, Z: 0.4 * nz(X * 0.8, Y * 0.8, Z * 0.8), 0.6), k=0.3)
    f.add(Displace(Ellipsoid(rc + np.array([1.2, 0.8, 6.5]), (2.0, 1.8, 2.8)), lambda X, Y, Z: 0.3 * nz(X, Y, Z), 0.5), k=0.8)
    # ---- the spiralling body: a helix round the crag rising to the reared head
    N = 26
    pts = []
    for i in range(N):
        t = i / (N - 1)
        a = -0.8 + 2.0 * math.pi * 1.15 * t
        r = 5.2 - 1.8 * t
        z = G + 0.9 + 6.8 * t
        pts.append(np.array([rc[0] + r * math.cos(a), rc[1] + r * math.sin(a), z]))
    # rear up from the last coil to the head, which faces -Y
    last = pts[-1]
    rear = [last + np.array([0.0, -1.2, 2.0]), last + np.array([0.2, -2.4, 4.2]), np.array([0.6, -3.8, G + 13.0])]
    Q = np.array(spline(pts + rear, 6))
    seg = np.linalg.norm(np.diff(Q, axis=0), axis=1)
    cum = np.concatenate([[0], np.cumsum(seg)])
    P = [np.array([np.interp(s_, cum, Q[:, k]) for k in range(3)]) for s_ in np.arange(0, cum[-1], 0.6)]
    n = len(P)
    for i in range(n):
        p = P[i]
        d = _n(P[min(i + 1, n - 1)] - P[max(i - 1, 0)])
        up = _n(np.array([0, 0, 1.0]) - d * d[2])
        side = _n(np.cross(d, up))
        w = 1.2 + 0.3 * math.sin(math.pi * min(i / (n - 1) * 1.3, 1.0))
        rot = np.stack([side, d, up], 1)
        f.add(Ellipsoid(p, (w * 1.2, 0.68, w * 0.72), rot), k=0.18)  # segment
        f.add(Ellipsoid(p + up * (w * 0.42) - d * 0.12, (w * 1.25, 0.5, 0.4), rot), k=0.05)  # broad, smooth tergite plate, overlapping
        if i % 4 == 0 and 2 < i < n - 5:  # legs, bent down to grip the rock with hooked claws
            for s in (-1, 1):
                hip = p + side * s * w * 1.1 - up * 0.15
                knee = hip + side * s * 0.85 + up * 0.45 + d * 0.15
                foot = hip + side * s * 0.75 - up * 1.35 + d * 0.35
                f.add(Tube(spline([hip, knee, foot], 2), [fp(0.4, 0.52), fp(0.38, 0.5), fp(0.36, 0.5), fp(0.34, 0.48), fp(0.32, 0.47)]), k=0.06)
                f.add(Cone(foot, foot - up * 0.3 - side * s * 0.4, fp(0.32, 0.47), rf(0.2)), k=0.03)  # claw hooked in under
    # twin tail appendages trailing from the first segment
    t0, t1 = P[0], P[2]
    dt = _n(t0 - t1)
    sd = _n(np.cross(dt, np.array([0, 0, 1.0])))
    for s in (-1, 1):
        f.add(Tube(spline([t0, t0 + dt * 1.2 + sd * s * 0.4, t0 + dt * 2.2 + sd * s * 0.9 + np.array([0, 0, -0.3])], 2), [fp(0.36, 0.5), fp(0.34, 0.5), fp(0.32, 0.48), fp(0.3, 0.47), fp(0.28, 0.47)]), k=0.06)
    # ---- the reared head, enlarged, with great venom claws reading from the front
    hs_ = 1.4
    hp = P[-1]
    hd = _n(P[-1] - P[-3])
    fwd = _n(np.array([hd[0], hd[1], 0]) + np.array([0, -1.0, -0.2]))
    hc = hp + fwd * 0.7
    up = _n(np.cross(np.cross(fwd, np.array([0, 0, 1.0])), fwd))
    side = _n(np.cross(fwd, up))
    rot = np.stack([side, fwd, up], 1)
    f.add(Ellipsoid(hc, (1.45 * hs_, 1.2 * hs_, 0.75 * hs_), rot), k=0.25)  # flattened head shield
    for t in (-0.4, 0.2):
        f.add(Ellipsoid(hc + up * 0.62 * hs_ + fwd * t * hs_, (1.15 * hs_, fp(0.22, 0.3), fp(0.2, 0.3)), rot), k=0.06)  # ridges
    for s in (-1, 1):
        for k_ in range(3):
            f.add(Sphere(hc + side * s * (0.95 + 0.15 * k_) * hs_ + fwd * (0.5 - 0.2 * k_) * hs_ + up * 0.35 * hs_, fp(0.24, 0.32)), k=0.02)  # eye clusters
        b = hc + side * s * 0.7 * hs_ + fwd * 0.9 * hs_ + up * 0.3 * hs_
        A = spline([b, b + fwd * 1.4 + side * s * 0.8 + up * 1.4, b + fwd * 2.2 + side * s * 2.0 + up * 1.6, b + fwd * 2.6 + side * s * 3.0 + up * 0.8], 2)
        f.add(Tube(A, np.linspace(fp(0.34, 0.5), fp(0.3, 0.47), len(A)).tolist()), k=0.04)  # antennae
        for q in A[2::2]:
            f.add(Sphere(q, fp(0.36, 0.52)), k=0.02)  # antenna segments
        m0 = hc + side * s * 0.5 * hs_ + fwd * 1.05 * hs_ - up * 0.35 * hs_
        f.add(Tube(spline([m0, m0 + fwd * 0.6 + side * s * 0.4, m0 + fwd * 1.0 - side * s * 0.2], 2), [fp(0.34, 0.5), fp(0.32, 0.5), fp(0.3, 0.48), fp(0.28, 0.47), rf(0.2)]), k=0.04)  # mandible
        fc = hc + side * s * 0.95 * hs_ + fwd * 0.35 * hs_ - up * 0.55 * hs_
        FQ = spline([fc, fc + side * s * 1.1 + fwd * 0.9 - up * 0.35, fc + side * s * 0.8 + fwd * 2.2 - up * 0.4, fc + side * s * 0.1 + fwd * 2.8 - up * 0.2], 3)
        f.add(Tube(FQ, np.linspace(0.62, fp(0.3, 0.47), len(FQ)).tolist()), k=0.06)  # great curved forcipule
        f.add(Cone(FQ[-1], FQ[-1] + _n(FQ[-1] - FQ[-2]) * 0.7 - up * 0.2, fp(0.3, 0.47), rf(0.15)), k=0.04)  # venom fang
        f.add(Sphere(fc + side * s * 0.2, 0.62), k=0.15)  # forcipule base
    HEAD_TOP = float(hc[2] + 2.6 - H)
    # ---- the hero's arrow lodged in a plate near the head
    ap = P[-6] + np.array([0, 0, 0.5])
    ad = _n(np.array([0.7, -0.5, 0.6]))
    f.add(Tube([ap - ad * 0.4, ap + ad * 3.4], [fp(0.3, 0.47)] * 2), k=0.03)
    for j in range(3):
        a = j * 2 * math.pi / 3
        v = _n(np.cross(ad, np.array([math.cos(a), math.sin(a), 0.3])))
        f.add(Cone(ap + ad * 2.6 + v * 0.2, ap + ad * 3.4 + v * 0.45, fp(0.3, 0.47), fp(0.3, 0.47)), k=0.03)  # fletching
    # ---- the lake shore of Biwa: a sheet of rippled water lapping at a pebbly edge
    def lake(X, Y, Z):
        edge = Y + 5.0 + 0.6 * np.sin(X * 0.9) - 0.25 * X
        top = G + 0.08 + 0.05 * np.sin(X * 2.5 + Y * 1.3) * np.sin(Y * 2.0 - X * 0.5)
        return np.maximum(np.maximum(Z - top, (G - 0.6) - Z), edge)

    f.add(Func(lake, (-R_top, -R_top, G - 0.7), (R_top, 0.0, G + 0.3)), k=0.1)
    rngl = np.random.default_rng(seed + 3)
    for xx in np.linspace(-9.0, 9.0, 16):
        yy = -5.0 - 0.6 * math.sin(xx * 0.9) + 0.25 * xx + rngl.uniform(-0.3, 0.3)
        if math.hypot(xx, yy) > R_top - 0.9:
            continue
        f.add(Displace(Ellipsoid(np.array([xx, yy, G + 0.05]), (0.55, 0.45, 0.32)), lambda X, Y, Z: 0.06 * nz(X * 6, Y * 6, Z * 6), 0.08), k=0.08)  # shore pebbles
    for (cx, cy, r) in ((-4.5, -8.0, 0.8), (-4.5, -8.0, 1.5)):  # ripples
        f.add(Torus(np.array([cx, cy, G + 0.08]), (0, 0, 1), r, fp(0.12, 0.25)), k=0.05)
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
    """Top of the reared head's antennae above the base top."""
    return HEAD_TOP

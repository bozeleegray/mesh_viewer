"""Tsuchinoko, Small, 25 mm base: the fat snake cryptid of Japanese folklore, a short, stout serpent shaped like
the mallet-head it is named for, with a thick, barrel body and a thin rat-like tail, said to leap a metre into the
air, roll down slopes by biting its own tail, snore, chirp, and drink sake. It sits coiled on a mossy stump in a
mountain meadow, body puffed fat, head raised and grinning, tongue flicking, a toppled sake bottle and cup beside
it and a villager's reward poster nailed to a post.

Built directly as one signed-distance field in the 25 mm frame: a barrel-fat snake body with a sharply narrowing
thin tail, overlapping belly scutes and diamond back scales, a broad, flat, viperish head with brow ridges,
slit-pupilled eyes, a grinning mouth and a forked tongue; a mossy tree stump with roots, a sake tokkuri bottle and
choko cup, a post with a reward poster, grass tufts.

Base (earth): a mountain meadow.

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

META = {"name": "Tsuchinoko", "diam": 25.0, "size": "S", "height": 11.0, "color": (120, 110, 70)}
TAGS = {"category": "monster", "race": "tsuchinoko", "creature_type": "beast", "role": "cryptid",
        "weapons": [], "gear": ["sake bottle"], "armor": "none",
        "features": ["fat snake", "thin tail", "grinning head"],
        "pose": "coiled on a stump, head raised"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=6161):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 13.0), config.vox(0.065))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- mossy stump with roots
    sc = np.array([0.0, 1.0])
    ST = G + 3.2
    f.add(Displace(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - sc[0]) ** 2 + (Y - sc[1]) ** 2) - (3.6 + 0.6 * np.exp(-(Z - G) / 0.8)), np.maximum(Z - ST, (G - 0.6) - Z)),
                        (sc[0] - 5, sc[1] - 5, G - 0.7), (sc[0] + 5, sc[1] + 5, ST + 0.2)),
                   lambda X, Y, Z: 0.12 * nz(X * 2, Y * 2, Z * 0.6), 0.15), k=0.1)
    for r in (1.2, 2.2, 3.0):
        f.sub(Torus(np.array([sc[0], sc[1], ST]), (0, 0, 1), r, fp(0.1, 0.15)), k=0.01)  # growth rings
    for a in (-150, -80, -10, 60, 130):
        rr = math.radians(a)
        d = np.array([math.cos(rr), math.sin(rr), 0])
        b = np.array([sc[0], sc[1], G + 1.0]) + d * 3.4
        f.add(Tube(spline([b, b + d * 1.4 + np.array([0, 0, -0.8]), b + d * 2.4 + np.array([0, 0, -1.3])], 2), [0.8, 0.65, fp(0.5, 0.55), fp(0.45, 0.5), fp(0.4, 0.48)]), k=0.3)
    for (x, y, s) in ((-1.8, 2.6, 1.0), (2.0, 2.8, 0.8)):  # moss
        f.add(Displace(Ellipsoid(np.array([sc[0] + x, sc[1] + y, ST]), (s * 1.2, s, 0.35)), lambda X, Y, Z: 0.1 * nz(X * 5, Y * 5, Z * 5), 0.12), k=0.15)
    # ---- the tsuchinoko: barrel-fat body coiled on the stump, thin tail, raised head
    T = ST + 0.6
    body = spline([np.array([2.0, 2.8, T]), np.array([2.6, 0.5, T + 0.2]), np.array([1.0, -1.4, T + 0.3]), np.array([-1.0, -0.8, T + 0.6]),
                   np.array([-0.4, -1.2, T + 2.4]), np.array([-0.2, -2.4, T + 4.0])], 4)
    n = len(body)
    radii = []
    for i in range(n):
        t = i / (n - 1)
        radii.append(0.9 + 1.0 * math.sin(math.pi * min(t * 1.25, 1.0)) if t < 0.8 else 1.1 - 0.4 * (t - 0.8) / 0.2)
    sa = fp(0.07, 0.1)
    f.add(Displace(Tube(body, radii), lambda X, Y, Z: sa * (np.abs(np.sin(X * 5.0 + Y * 3.0 + Z * 2.0)) + np.abs(np.sin(X * 3.0 - Y * 5.0 + Z * 2.5))) - sa, sa * 1.2), k=0.4)  # overlapping scale texture
    for i in range(1, n - 3, 2):  # belly scutes
        d = _n(body[i + 1] - body[i - 1])
        f.add(Torus(body[i] - np.array([0, 0, radii[i] * 0.55]), d, radii[i] * 0.75, fp(0.14, 0.22)), k=0.03)
    for i in range(1, n - 2):  # a clear chain of diamonds down the back
        d = _n(body[i + 1] - body[i - 1])
        sd = _n(np.cross(d, (0, 0, 1)))
        upv = np.cross(sd, d)
        Rd = np.column_stack([sd, d, upv]) @ rot_matrix(0, 0, 45)
        q = body[i] + upv * (radii[i] * 0.92)
        sz = 0.35 + 0.25 * radii[i] / max(radii)
        f.add(Box(q, (sz, sz, fp(0.16, 0.24)), 0.06, Rd), k=0.06)
        if not config.FDM:
            f.sub(Box(q + upv * 0.17, (sz * 0.55, sz * 0.55, 0.06), 0.03, Rd), k=0.02)  # each diamond's darker centre, sunk
    # thin rat-like tail trailing off the stump
    tail = spline([body[0], np.array([3.4, 4.2, T - 0.4]), np.array([4.8, 4.8, G + 1.6]), np.array([5.6, 4.0, G + 0.4])], 3)
    f.add(Tube(tail, np.linspace(0.85, fp(0.35, 0.47), len(tail)).tolist()), k=0.2)
    # broad, flat, viperish head, grinning
    hd = _n(body[-1] - body[-3])
    fwd = _n(np.array([hd[0], hd[1], 0]) + np.array([0, -0.4, 0]))
    hc = body[-1] + fwd * 0.9 + np.array([0, 0, 0.1])
    side = _n(np.cross(fwd, np.array([0, 0, 1.0])))
    rot = np.stack([side, fwd, np.array([0, 0, 1.0])], 1)
    f.add(Ellipsoid(hc, (1.85, 1.65, 0.8), rot), k=0.3)  # broad, mallet-shaped head
    for s_ in (-1, 1):
        f.add(Ellipsoid(hc + side * s_ * 1.35 - fwd * 0.4 - np.array([0, 0, 0.1]), (0.75, 0.85, 0.6), rot), k=0.3)  # swollen jaw corners
    f.add(Ellipsoid(hc + fwd * 1.05, (1.15, 0.8, 0.58), rot), k=0.25)  # wide snout
    for s_ in (-1, 1):
        f.add(Ellipsoid(hc + side * s_ * 0.9 + fwd * 0.35 + np.array([0, 0, 0.58]), (0.55, 0.7, fp(0.2, 0.42)), rot), k=0.08)  # brow ridges
        e = hc + side * s_ * 1.05 + fwd * 0.6 + np.array([0, 0, 0.36])
        f.add(Sphere(e, 0.32), k=0.03)  # eyes
        f.sub(Box(e + side * s_ * 0.28, (fp(0.06, 0.12), 0.12, 0.22), 0.02, rot), k=0.01)  # slit pupils
        f.sub(Sphere(hc + fwd * 1.75 + side * s_ * 0.3 + np.array([0, 0, 0.22]), fp(0.1, 0.13)), k=0.01)  # nostrils
    gr = [hc + fwd * (1.65 - 0.7 * abs(t)) + side * t * 1.6 + np.array([0, 0, -0.18 + 0.15 * abs(t)]) for t in np.linspace(-1, 1, 9)]
    f.sub(Tube(gr, [fp(0.12, 0.15)] * 9), k=0.02)  # wide grinning mouth line
    tg = hc + fwd * 1.8 + np.array([0, 0, -0.22])
    fk = tg + fwd * 0.75
    f.add(Tube([tg - fwd * 0.4, fk], [fp(0.28, 0.5), fp(0.27, 0.48)]), k=0.02)  # thin tongue
    for s_ in (-1, 1):
        f.add(Tube([fk, fk + fwd * 0.5 + side * s_ * 0.3 + np.array([0, 0, 0.05])], [fp(0.27, 0.48), fp(0.27, 0.47)]), k=0.02)  # forked tips
    HEAD_TOP = float(hc[2] + 0.9 - H)
    # ---- toppled sake bottle and cup, reward poster on a post, grass
    sb = np.array([-5.0, -3.5, G + 0.7])
    ax = _n(np.array([1.0, 0.5, 0.05]))
    f.add(Tube(spline([sb - ax * 1.4, sb, sb + ax * 1.0, sb + ax * 1.8], 2), [0.75, 0.85, 0.7, fp(0.4, 0.5), fp(0.35, 0.48), fp(0.4, 0.5), fp(0.42, 0.52)]), k=0.2)  # tokkuri
    f.add(Cone(np.array([-3.2, -6.2, G]), np.array([-3.2, -6.2, G + 0.8]), fp(0.45, 0.55), 0.6), k=0.03)  # choko cup
    pp = np.array([-6.5, 4.5, G])
    f.add(Box(pp + np.array([0, 0, 4.0]), (fp(0.4, 0.5), fp(0.4, 0.5), 4.2), 0.06), k=0.03)  # post
    f.add(Box(pp + np.array([0, -0.6, 6.0]), (1.3, fp(0.3, 0.47), 1.6), 0.06), k=0.02)  # reward poster
    py = pp[1] - 0.6 - fp(0.3, 0.47)
    for (x, zt, L) in ((0.95, 7.3, 1.3), (0.7, 7.3, 1.6), (0.45, 7.3, 1.1)):  # columns of written characters
        for zz in np.arange(G + zt, G + zt - L, -0.32):
            f.add(Box(np.array([pp[0] + x, py, zz]), (fp(0.1, 0.16), fp(0.08, 0.14), fp(0.08, 0.12)), 0.02), k=0.01)
    f.add(Box(np.array([pp[0] - 0.4, py, G + 7.25]), (0.7, fp(0.08, 0.14), 0.15), 0.03), k=0.01)  # headline
    SN = [np.array([pp[0] - 1.0 + 0.9 * t, py, G + 5.6 + 0.35 * math.sin(t * 5.5)]) for t in np.linspace(0, 1, 8)]
    f.add(Tube(SN, [fp(0.14, 0.2), 0.24, 0.3, 0.32, 0.3, 0.26, 0.2, fp(0.14, 0.2)]), k=0.04)  # the little fat-snake drawing
    f.add(Sphere(np.array([pp[0] - 0.05, py, G + 5.6 + 0.35 * math.sin(5.5)]) + np.array([0.05, 0, 0.05]), 0.24), k=0.03)
    for (x, y) in ((5.5, -4.0), (6.5, -1.0), (-2.5, 6.5), (3.5, -7.0)):
        for k_ in range(4):
            a = k_ * math.pi / 2 + 0.4
            b = np.array([x, y, G - 0.2])
            f.add(Cone(b, b + np.array([0.6 * math.cos(a), 0.6 * math.sin(a), 1.6 + 0.3 * (k_ % 2)]), fp(0.32, 0.47), rf(0.2)), k=0.04)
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
    base, _ = textured_base(META["diam"], "earth", seed=seed)
    return base + m


def measure_height(m):
    """Top of the raised head above the base top."""
    return HEAD_TOP

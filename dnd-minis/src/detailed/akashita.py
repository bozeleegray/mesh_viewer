"""Akashita, Medium, 25 mm base: the red tongue of Japanese folklore (Toriyama Sekien), a hairy, clawed beast's face
that looms out of a black storm cloud over a farm's water sluice gate, its long red tongue lolling down; the tale
tells of a quarrel over irrigation water, and the akashita that came to guard the gate. A dark billowing cloud rises
behind a wooden sluice gate in an irrigation channel, and out of the cloud leans a shaggy, fanged face with a great
lolling tongue and a clawed hand gripping the gate's top beam.

Built directly as one signed-distance field in the 25 mm frame: two flooded paddies (flat, glassy water with a
rounded, sloping edge inside the base bevel, ripple rings round the seedlings and a few wavelets) inside low, rounded
earth dykes, with leafy rice-seedling tufts of flat arching blades; an irrigation channel with stone-lined banks and
water that swells and ripples out under the raised gate; a wooden sluice gate (two posts, a crossbeam, a raised board
gate with a handle); a broad, flattened thundercloud with Japanese scroll-curl swirls at both ends, a swirl on its flat
top, trailing wisps, a twisting funnel column down into the channel and a jagged forked lightning bolt striking the
left paddy; the akashita's face emerging from the cloud with a heavy brow, glaring eyes, a wide fanged mouth, a shaggy,
matted mane of clumped locks swept back into the cloud, a ragged fringe and cheek whiskers, and a flat, wide tongue
with a central groove lolling down over the gate, and a hairy clawed hand on the beam.

Base (earth): a rice-paddy field.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix, smax
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Akashita", "diam": 25.0, "size": "M", "height": 19.0, "color": (90, 85, 95)}
TAGS = {"category": "monster", "race": "akashita", "creature_type": "fey", "role": "sluice guardian",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["storm cloud", "thundercloud swirls", "lightning bolt", "red tongue", "shaggy face",
                     "matted mane", "sluice gate", "flooded rice paddies", "rice seedlings"],
        "pose": "looming from a cloud over a sluice gate, tongue lolling"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _tr(r):
    """Radius of a thin strand: at least 0.34 mm (FDM adds its 0.2 mm growth on top)."""
    return max(r, 0.34)


def _paddy_region(sx, Rp):
    """Plan-view region of one paddy (negative inside): the half-disc beside the channel, corners rounded."""
    def reg(X, Y):
        return smax(np.sqrt(X * X + Y * Y) - Rp, 3.0 - sx * X, 1.4)
    return reg


def _paddy(sx, Rp, z_bot, W, s=0.5):
    """Flooded paddy: a flat sheet of water at W with a rounded shoulder and a sloping earth edge."""
    reg = _paddy_region(sx, Rp)
    cs = 1.0 / math.sqrt(1 + s * s)

    def fn(X, Y, Z):
        a = (reg(X, Y) - s * (W - Z)) * cs
        b = Z - W
        kk = 0.4
        h = np.clip(0.5 + 0.5 * (a - b) / kk, 0, 1)
        return a * h + b * (1 - h) + kk * h * (1 - h)
    x0, x1 = sorted((sx * 2.0, sx * (Rp + 2.0)))
    return Func(fn, (x0, -Rp - 2.0, z_bot - 0.3), (x1, Rp + 2.0, W + 0.4))


def _dyke(sx, Rp, W, nz):
    """Low, rounded earth bank running round the paddy's edge (crest about 0.5 mm above the water)."""
    reg = _paddy_region(sx, Rp)

    def fn(X, Y, Z):
        d = np.sqrt((reg(X, Y) + 0.8) ** 2 + (1.7 * (Z - W + 0.1)) ** 2) - 1.0
        return d / 1.5 + 0.06 * nz(X * 1.5, Y * 1.5, Z * 1.5)
    x0, x1 = sorted((sx * 2.0, sx * (Rp + 1.0)))
    return Func(fn, (x0, -Rp - 1.0, W - 0.8), (x1, Rp + 1.0, W + 0.8))


def _seedling(f, b, rng):
    """A rice seedling: a leafy tuft of narrow, arching blades (two strands side by side) round an upright one."""
    a0 = rng.uniform(0, 2 * math.pi)
    n_leaf = 5
    for j in range(n_leaf + 1):
        if j < n_leaf:
            a = a0 + j * 2 * math.pi / n_leaf + rng.uniform(-0.3, 0.3)
            d = np.array([math.cos(a), math.sin(a), 0])
            L = rng.uniform(0.75, 1.0)
            P = spline([b, b + d * 0.1 * L + [0, 0, 1.0 * L], b + d * 0.35 * L + [0, 0, 1.9 * L],
                        b + d * 0.75 * L + [0, 0, 2.5 * L], b + d * 1.15 * L + [0, 0, 2.6 * L]], 5)  # arching over at the tip
        else:  # the central blade, almost upright
            d = np.array([math.cos(a0 + 0.5), math.sin(a0 + 0.5), 0])
            P = spline([b, b + d * 0.05 + [0, 0, 1.3], b + d * 0.2 + [0, 0, 2.5], b + d * 0.45 + [0, 0, 3.0]], 5)
        sd = np.array([-d[1], d[0], 0])
        n = len(P)
        wd = [0.4 - 0.08 * (i / (n - 1)) ** 1.5 for i in range(n)]
        _ribbon(f, P, wd, config.fdm_pick(0.33, 0.3), k=0.05, across=sd, ext=0.02, over=1.0)


def _ribbon(f, P, widths, thick, k=0.2, across=(1.0, 0, 0), ext=0.35, over=0.5):
    """Flat, wide ribbon along P: a chain of flattened ellipsoids, width across world X, thickness along the
    normal n = tangent x X (or x `across`). Returns the per-sample normals."""
    ns = []
    for i in range(len(P) - 1):
        t = P[i + 1] - P[i]
        L = float(np.linalg.norm(t))
        t = t / L
        ac = np.asarray(across, float)
        ex = _n(ac - (ac @ t) * t)
        nn = np.cross(t, ex)
        ns.append(nn)
        R = np.stack([ex, t, nn], axis=1)
        w = 0.5 * (widths[i] + widths[i + 1])
        f.add(Ellipsoid(0.5 * (P[i] + P[i + 1]), (w, over * L + ext, thick), R), k=k)
    ns.append(ns[-1])
    return ns


def _spiral(c, u, v, r0, r1, turns, th0, n=40):
    """Points of a flat spiral in the plane (u, v) round c, radius r0 -> r1."""
    out = []
    for i in range(n):
        t = i / (n - 1)
        th = th0 + 2 * math.pi * turns * t
        r = r0 + (r1 - r0) * t
        out.append(c + r * (math.cos(th) * u + math.sin(th) * v))
    return out


def build(seed=7979):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.0), config.vox(config.fdm_pick(0.088, 0.09)))
    nz = Noise3(0.8, seed)
    nc, ns_ = Noise3(1.0, seed + 3), Noise3(1.0, seed + 4)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    W = G + 0.8   # water level in the paddies
    Wc = G + 0.5  # water level in the channel
    Rp = R_top - 1.7
    # ---- two flooded paddies either side of the channel (the channel runs along Y down the middle)
    for sx in (-1, 1):
        f.add(_paddy(sx, Rp, H - 0.6, W), k=0.05)
        f.add(_dyke(sx, Rp, W, nz), k=0.3)
        for j in range(6):  # stone-lined bank
            f.add(Ellipsoid(np.array([sx * 2.7, -8.5 + 3.3 * j, G + 0.45]), (0.5, 1.4, 0.65)), k=0.1)
    # water in the channel: flat, its ends rounded down inside the base bevel
    def chan(X, Y, Z):
        a = smax(np.abs(X) - 2.45, Z - Wc, 0.25)
        return smax(a, np.sqrt(X * X + Y * Y) - (R_top - 1.0) - 0.5 * (Wc - Z), 0.3)
    f.add(Func(chan, (-2.8, -R_top, H - 0.9), (2.8, R_top, Wc + 0.3)), k=0.05)
    yg = 1.0
    for j in range(4):  # water spilling out under the raised gate: a swell and chevron ripples downstream
        y = yg - 0.9 - 1.6 * j
        for sx in (-1, 1):
            f.add(Cone(np.array([0, y, Wc]), np.array([sx * 2.0, y + 0.7, Wc]), 0.13, 0.08), k=0.08)
    f.add(Ellipsoid(np.array([0, yg - 0.6, Wc]), (2.1, 0.5, 0.18)), k=0.2)
    # reflections: the paddy water is glassy and flat, broken only by rings round the seedlings and a few wavelets
    rows = [(x, y) for x in (5.0, 7.3) for y in (-6.6, -3.6, -0.6, 2.4)]
    strike = np.array([-6.4, 4.3])
    for sx in (-1, 1):
        for (x, y) in rows:
            b = np.array([sx * x, y + (0.4 if x > 6 else 0.0), W - 0.2])
            if math.hypot(b[0], b[1]) > Rp - 1.6 or math.hypot(b[0] - strike[0], b[1] - strike[1]) < 2.4:
                continue
            _seedling(f, b, rng)
            f.add(Torus(np.array([b[0], b[1], W]), (0, 0, 1), 0.95, 0.09), k=0.06)
            f.add(Torus(np.array([b[0], b[1], W]), (0, 0, 1), 1.45, 0.07), k=0.05)
        for (x, y, a) in ((6.2, -8.0, 10), (4.2, 4.8, -20), (8.6, -1.9, 80)):
            r = math.radians(a)
            f.add(Ellipsoid(np.array([sx * x, y, W]), (1.3, 0.12, 0.06), rot_matrix(rz=sx * r)), k=0.06)  # wavelets
    # ---- wooden sluice gate across the channel
    for sx in (-1, 1):
        f.add(Box(np.array([sx * 2.6, yg, G + 3.6]), (0.45, 0.45, 3.6), 0.05), k=0.03)
    f.add(Box(np.array([0, yg, G + 7.1]), (3.4, 0.5, 0.45), 0.05), k=0.03)  # top beam
    f.add(Box(np.array([0, yg, G + 2.2]), (2.2, 0.35, 1.8), 0.05), k=0.03)  # gate board, raised
    for z in (G + 1.2, G + 2.4, G + 3.4):
        f.add(Box(np.array([0, yg - 0.35, z]), (2.2, 0.12 if rf(0.12) == 0.12 else 0.2, 0.12 if rf(0.12) == 0.12 else 0.2), 0.03), k=0.01)
    f.add(Tube([np.array([0, yg, G + 4.0]), np.array([0, yg, G + 6.7])], [0.3, 0.3]), k=0.03)  # handle rod
    f.add(Torus(np.array([0, yg, G + 5.6]), (0, 1, 0), 0.5, 0.18), k=0.02)
    # ---- the thundercloud: a broad, flattened mass with scroll-curl swirls at both ends, wisps and a lightning bolt
    CY = 5.6
    cl = lambda X, Y, Z: 0.22 * nc(X * 0.55, Y * 0.55, Z * 0.8) + 0.07 * ns_(X * 0.35, Y * 1.6, Z * 2.4)
    puffs = [((-4.4, 0.0, 11.0), (2.7, 2.2, 1.6)), ((-1.5, 0.3, 11.3), (2.8, 2.4, 1.8)), ((1.5, 0.3, 11.3), (2.8, 2.4, 1.8)),
             ((4.4, 0.0, 11.0), (2.7, 2.2, 1.6)), ((-2.6, 0.6, 13.0), (2.6, 2.0, 1.3)), ((0.0, 0.8, 13.3), (2.6, 2.0, 1.3)),
             ((2.6, 0.6, 13.0), (2.6, 2.0, 1.3)), ((-3.3, -1.6, 10.6), (1.8, 1.4, 1.4)), ((3.3, -1.6, 10.6), (1.8, 1.4, 1.4)),
             ((0.0, 1.6, 9.8), (3.4, 1.8, 1.2))]
    for (x, y, z), rad in puffs:
        f.add(Displace(Ellipsoid(np.array([x, CY + y, G + z]), rad), cl, 0.3), k=0.7)
    ux, uz = np.array([1.0, 0, 0]), np.array([0, 0, 1.0])
    for sx in (-1, 1):  # scroll curls (the Japanese cloud swirl) at both ends, raised on the front of an end lobe
        C = np.array([sx * 6.3, CY - 0.4, G + 11.4])
        lob = (2.2, 1.7, 2.1)
        f.add(Displace(Ellipsoid(C, lob), cl, 0.3), k=0.6)
        S = _spiral(C, sx * ux, uz, 1.75, 0.35, 1.3, math.pi, 44)
        S = [p + np.array([0, -lob[1] * math.sqrt(max(0.0, 1 - ((p[0] - C[0]) / lob[0]) ** 2 - ((p[2] - C[2]) / lob[2]) ** 2)) + 0.15, 0]) for p in S]
        f.add(Tube(S, [0.5 - 0.15 * i / (len(S) - 1) for i in range(len(S))]), k=0.1)
        # wisps trailing off the curl and the cloud's flanks
        for (p0, dv, L, r0) in (((sx * 7.9, CY + 0.2, G + 10.0), (sx * 0.5, 1.0, -0.35), 3.2, 0.6),
                                ((sx * 7.8, CY + 1.2, G + 12.6), (sx * 0.8, 0.8, 0.15), 2.6, 0.55),
                                ((sx * 6.9, CY - 1.1, G + 9.8), (sx * 1.0, -0.35, -0.2), 2.0, 0.5)):
            p0, dv = np.array(p0), _n(np.array(dv))
            Q = spline([p0, p0 + dv * L * 0.45 + [0, 0, 0.25], p0 + dv * L + [0, 0, -0.1],
                        p0 + dv * L * 1.15 + [0, 0, 0.45] - sx * np.array([0.35, 0, 0])], 4)  # tip curls up
            Q = [q for q in Q if math.hypot(q[0], q[1]) < R_top - 1.0]
            if len(Q) < 3:
                continue
            f.add(Tube(Q, [max(rf(0.3), r0 * (1 - 0.5 * i / (len(Q) - 1))) for i in range(len(Q))]), k=0.4)
    # a swirl on the cloud's flat top, seen from above
    St = _spiral(np.array([0.0, CY + 0.6, G + 14.45]), ux, np.array([0, 1.0, 0]), 2.6, 0.4, 1.4, 0.3, 44)
    f.add(Tube(St, [0.45 - 0.1 * i / 43 for i in range(44)]), k=0.25)
    # the cloud column: a twisting funnel down to the channel, with helical bands
    f.add(Tube(spline([np.array([0, CY, H - 0.5]), np.array([0.15, CY, G + 4.5]), np.array([0, CY, G + 9.6])], 4),
               [1.6 + 0.9 * (i / 8) ** 2 for i in range(9)]), k=0.8)
    for hh in range(3):
        Q = []
        for i in range(30):
            t = i / 29
            z = G + 0.6 + 8.6 * t
            th = 2 * math.pi * (hh / 3 + 1.2 * t)
            rr = 1.6 + 0.9 * t * t - 0.05
            Q.append(np.array([rr * math.cos(th), CY + rr * math.sin(th), z]))
        f.add(Tube(Q, [0.38] * 30), k=0.15)
    f.add(Torus(np.array([0, CY, Wc]), (0, 0, 1), 2.0, 0.22), k=0.2)  # the water swirling round its foot
    # lightning bolt: a jagged zigzag from the left curl's underside down into the left paddy, with a splash ring
    B = [np.array([-5.6, CY - 0.6, G + 9.6]), np.array([-6.9, CY - 0.9, G + 7.6]), np.array([-5.7, CY - 1.0, G + 6.5]),
         np.array([-7.0, CY - 1.1, G + 4.3]), np.array([-6.0, CY - 1.2, G + 3.2]), np.array([strike[0], strike[1], W])]
    f.add(Tube(B, [config.fdm_pick(0.5, 0.45), 0.46, 0.44, 0.42, 0.4, 0.42]), k=0.05)
    Fk = [B[2], B[2] + np.array([0.9, -0.2, -0.9]), B[2] + np.array([0.7, -0.3, -1.8])]
    f.add(Tube(Fk, [0.36, rf(0.34), rf(0.32)]), k=0.05)  # a short forked branch
    f.add(Torus(np.array([strike[0], strike[1], W]), (0, 0, 1), 0.9, 0.14), k=0.08)
    f.add(Torus(np.array([strike[0], strike[1], W]), (0, 0, 1), 1.5, 0.09), k=0.06)
    # ---- the shaggy face leaning out of the cloud
    hc = np.array([0.0, CY - 3.6, G + 11.5])
    fur = lambda X, Y, Z: 0.07 * nz(X * 2.4, Y * 1.2, Z * 0.7)
    f.add(Displace(Ellipsoid(hc, (2.3, 1.8, 2.2)), fur, 0.08), k=0.6)
    f.add(Ellipsoid(hc + np.array([0, -1.5, 0.9]), (2.0, 0.6, 0.45)), k=0.2)  # heavy brow
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.85, -1.6, 0.45])
        f.sub(Sphere(e, 0.5), k=0.06)
        f.add(Sphere(e + np.array([0, 0.05, 0]), 0.42), k=0.03)  # glaring eyes
        f.sub(Sphere(e + np.array([0, -0.38, 0]), 0.18), k=0.02)
    f.add(Cone(hc + np.array([0, -1.6, 0.4]), hc + np.array([0, -2.2, -0.2]), 0.45, 0.6), k=0.15)  # nose
    mo = hc + np.array([0, -1.5, -0.9])
    f.sub(Ellipsoid(mo, (1.4, 0.8, 0.65)), k=0.08)  # wide mouth
    for sx in (-1, 1):
        f.add(Cone(mo + np.array([sx * 1.0, -0.4, 0.55]), mo + np.array([sx * 0.9, -0.45, -0.3]), 0.3, rf(0.15)), k=0.03)  # fangs
    # the enormous lolling tongue: flat and wide, with a groove down its middle
    T = spline([mo + np.array([0, -0.2, -0.2]), mo + np.array([0, -1.2, -0.8]), mo + np.array([0, -1.6, -2.2]),
                np.array([0.2, yg - 0.8, G + 6.0]), np.array([0.3, yg - 0.8, G + 4.6])], 4)
    nT = len(T)
    wd = [0.85 + 0.45 * math.sin(math.pi * min(1.0, 1.3 * i / (nT - 1))) for i in range(nT)]
    th = 0.42
    nrm = _ribbon(f, T, wd, th)
    f.add(Ellipsoid(T[-1] + np.array([0, 0, -0.1]), (1.05, th, 0.6)), k=0.2)  # rounded tip
    gr = config.fdm_pick(0.17, 0.32)
    G1 = [p + nn * (th + gr * 0.2) for p, nn in zip(T[1:-1], nrm[1:-1])]
    f.sub(Tube(G1, [gr] * len(G1)), k=0.05)  # central groove
    # shaggy, matted mane: short clumped locks (three strands each) swept back and down from round the face,
    # melting into the cloud behind
    for ring, (nl, rad, Lr, kk, r0) in enumerate(((34, 0.88, (0.9, 1.35), 0.35, 0.5), (22, 0.72, (0.6, 0.9), 0.3, 0.42))):
        for j in range(nl):
            a = math.radians(-165 + 330 * (j + rng.uniform(-0.35, 0.35)) / (nl - 1))
            d = np.array([math.sin(a), 0, math.cos(a)])
            root = hc + np.array([2.3 * rad * d[0], -0.3 - 0.5 * ring + rng.uniform(-0.2, 0.5), 2.2 * rad * d[2]])
            L = rng.uniform(*Lr)
            back = np.array([0, 1.6, 0]) if ring == 0 else np.array([0, 0.5, 0])
            droop = np.array([0, 0, -0.5 - 0.6 * (1 - abs(d[2]))])
            wig = rng.uniform(-0.3, 0.3, 3)
            P = spline([root, root + L * (0.8 * d + 0.4 * back + 0.3 * droop), root + L * (1.3 * d + 0.9 * back + 0.8 * droop) + wig,
                        root + L * (1.5 * d + 1.2 * back + 1.4 * droop) + 1.3 * wig], 3)
            side = _n(np.cross(d, [0, 1, 0]) + 1e-6)
            up = np.cross(side, d)
            n = len(P)
            rs = [max(rf(0.3), r0 * (1 - 0.4 * i / (n - 1))) for i in range(n)]
            for (o1, o2) in ((0.3, 0.0), (-0.3, 0.0), (0.0, 0.28)):  # matted: strands merge toward the tip
                Q = [p + (side * o1 + up * o2) * (1 - 0.8 * i / (n - 1)) for i, p in enumerate(P)]
                f.add(Displace(Tube(Q, rs), fur, 0.08), k=kk)
    # a matted fringe falling over the brow and shaggy whiskers hanging from the cheeks and jaw, beside the tongue
    for j, (x, L) in enumerate(((-1.9, 0.9), (-1.35, 1.35), (-0.75, 0.8), (-0.2, 1.2), (0.35, 0.7), (0.9, 1.4), (1.45, 0.85), (1.95, 1.1))):
        x += rng.uniform(-0.12, 0.12)
        root = hc + np.array([x, -0.5, 1.95 - 0.25 * abs(x)])
        sw = 0.35 * (1 if x > 0.1 else -1) + rng.uniform(-0.25, 0.25)  # parted in the middle, locks splaying
        tip = root + np.array([sw * L, -0.9 * L, -0.7 * L])
        P = spline([root, root + np.array([0.3 * sw, -0.55, 0.15]), tip], 3)
        f.add(Displace(Tube(P, [max(rf(0.3), 0.5 - 0.2 * i / (len(P) - 1)) for i in range(len(P))]), fur, 0.08), k=0.2)
    for sx in (-1, 1):
        for j in range(6):
            a = math.radians(95 + 13 * j + rng.uniform(-4, 4))
            root = hc + np.array([sx * 2.05 * math.sin(a), -0.9 - 0.15 * j, 2.0 * math.cos(a)])
            L = rng.uniform(1.8, 2.5) * (1.0 - 0.06 * j)
            out = sx * (0.5 - 0.06 * j)
            P = spline([root, root + np.array([out * 0.6, -0.25, -0.5 * L]), root + np.array([out, 0.05, -0.85 * L]) + rng.uniform(-0.15, 0.15, 3),
                        root + np.array([out * 0.8, 0.35, -L])], 3)
            n = len(P)
            rs = [max(rf(0.3), 0.5 * (1 - 0.4 * i / (n - 1))) for i in range(n)]
            for o in (-0.22, 0.22):
                Q = [p + np.array([0, o, 0]) * (1 - 0.85 * i / (n - 1)) for i, p in enumerate(P)]
                f.add(Displace(Tube(Q, rs), fur, 0.08), k=0.25)
    # a hairy clawed hand gripping the gate's top beam
    sh = hc + np.array([2.6, 0.5, -1.0])
    hd = np.array([2.0, yg - 0.2, G + 7.7])
    arm = spline([sh, (sh + hd) / 2 + np.array([0.6, 0, 0.6]), hd], 2)
    f.add(Tube(arm, [0.9, 0.75, 0.6, 0.55, 0.5]), k=0.3)
    for i in range(3):  # tufts of hair on the forearm
        p = arm[1] + (arm[3] - arm[1]) * (i / 2.0)
        f.add(Cone(p + np.array([0.2, 0.1, 0.35]), p + np.array([0.9, 0.5, -0.15]), 0.32, rf(0.3)), k=0.2)
    f.add(Sphere(hd, 0.6), k=0.12)
    for k_ in range(4):
        b = hd + np.array([-0.5 + 0.33 * k_, -0.5, 0])
        f.add(Tube(spline([b, b + np.array([0, -0.3, -0.6]), b + np.array([0, 0.0, -1.1])], 2), [0.28, 0.27, 0.26, 0.25, rf(0.2)]), k=0.03)  # claws over the beam
    if config.FDM:
        f.d = (f.d - 0.2).astype(np.float32)
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    zs = f.axes()[2][np.any(f.d < 0, axis=(0, 1))]
    HEAD_TOP = float(zs.max() - H) if len(zs) else 0.0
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
    """Top of the storm cloud above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/akashita.py",
#  "items": [
#   {"id": "detail:akashita", "name": "Akashita", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/akashita.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["grassland", "water"],
#     "features": ["flooded rice paddies", "lightning bolt", "matted mane", "red tongue", "rice seedlings", "shaggy face", "sluice gate", "storm cloud", "thundercloud swirls"],
#     "origin": ["japanese"],
#     "pose": ["looming from a cloud over a sluice gate, tongue lolling"],
#     "race": ["akashita"],
#     "role": ["sluice guardian"]}}
#  ]}
# ///

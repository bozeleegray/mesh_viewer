"""Swarm of Insects (#1095), Medium, 25 mm base: scarabs pouring out of a stone pharaoh. The head of a fallen colossus lies
tilted in the desert sand, and something has woken the nest inside it.

- Head: a striped nemes with flared sides and lappets, brow band, broken cobra, long kohl-rimmed eyes, ears and full lips
  round a mouth that is stretched open. One eye is a hollow socket and a crack runs down from the brow.
- Scarabs: each has a domed, grooved pair of wing cases with a seam, a neck shield, a rake-edged head, and six jointed legs
  whose feet are set on whatever is under them. They crawl out of the mouth and the eye, down the chin, over the headcloth
  and out across the sand; one on the crown has thrown its wing cases open and spreads its wings.
- Ground: rippled sand drifted up behind the head, and the skull of the last visitor with a scarab on top.

The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise2, Noise3, OpList, Sphere, rot_matrix, smax, smin
from detailed.canine import _n
from detailed.undead import Tube, spline

META = {"name": "Swarm of Insects", "diam": 25.0, "size": "M", "height": 22.0, "color": (196, 170, 118)}
TAGS = {"category": "monster", "race": "scarab beetle", "creature_type": "beast", "role": "swarm",
        "weapons": ["bite"], "gear": [], "armor": "none",
        "features": ["swarm", "wings", "wing cases", "statue head", "nemes", "skull", "sand"],
        "pose": "pouring out of the mouth of a fallen stone pharaoh"}
FIG_TOP = None
VOX = 0.125
UP = np.array([0, 0, 1.0])

# nemes: half width, half depth and middle (y) by height
NZ = [-3.0, 0.0, 3.0, 6.0, 9.0, 11.5, 13.5, 15.0, 16.0]
NW = [9.0, 9.0, 8.9, 8.2, 7.0, 6.3, 5.7, 4.5, 2.0]
ND = [4.6, 4.6, 4.7, 5.0, 5.3, 5.3, 4.7, 3.5, 1.5]
NY = [2.2, 2.2, 2.0, 1.6, 1.2, 0.9, 0.8, 0.9, 1.0]


def pharaoh(o, c, R, seed):
    """Head with its chin line at local z = 1; returns the local-to-world map."""
    fp = config.fdm_pick
    P = lambda *q: c + R @ np.array(q, float)  # noqa: E731
    n3 = Noise3(1.6, seed)

    def loc(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        D = (X - c[0], Y - c[1], Z - c[2])
        return (R[0, i] * D[0] + R[1, i] * D[1] + R[2, i] * D[2] for i in range(3))

    def nemes(X, Y, Z):
        x, y, z = loc(X, Y, Z)
        q = np.clip(z, NZ[0], NZ[-1])
        w, d, m = (np.interp(q, NZ, p) for p in (NW, ND, NY))
        k = (np.abs(x / w) ** 1.75 + np.abs((y - m) / d) ** 1.75) ** (1 / 1.75)
        b = (k - 1) * np.minimum(w, d)
        b = np.where(z == q, b, np.hypot(np.maximum(b, 0), np.abs(z - q)))
        g = np.sqrt(sum(a * a for a in np.gradient(b, config.vox(VOX))))  # true distance near the surface, so all grooves are equally deep
        b = b / np.clip(g, 0.35, 3.0)
        pitch = fp(1.35, 1.8)
        st = np.sin(2 * math.pi * (z + 0.42 * np.abs(x)) / pitch)
        band = np.clip((0.75 - np.abs(z - 11.3 + 0.05 * y)) / 0.15, 0, 1)
        b = b + fp(0.15, 0.2) * np.clip(1.25 * st, -1, 1) * (1 - band) - 0.5 * band
        return (b + 0.05 * n3(X, Y, Z)) * 0.8

    e = 13.5
    o.add(Func(nemes, P(0, 1, 6.5) - e, P(0, 1, 6.5) + e), 0.0)
    for sx in (-1, 1):  # lappets over the chest
        def lap(X, Y, Z, sx=sx):
            x, y, z = loc(X, Y, Z)
            q = [np.abs(x - sx * (5.0 + 0.10 * (3 - z))) - 1.55, np.abs(y + 2.6) - 1.5, np.abs(z - 0.6) - 4.6]
            b = np.hypot(np.hypot(np.maximum(q[0], 0), np.maximum(q[1], 0)), np.maximum(q[2], 0)) + np.minimum(np.maximum(np.maximum(q[0], q[1]), q[2]), 0) - 0.4
            return (b + 0.17 * np.clip(1.6 * np.sin(2 * math.pi * z / fp(1.2, 1.8)), -1, 1)) * 0.85
        o.add(Func(lap, P(sx * 5, -2.6, 0.6) - 6.5, P(sx * 5, -2.6, 0.6) + 6.5), 0.25)
    # face
    o.add(Ellipsoid(P(0, -1.6, 7.6), (4.55, 4.5, 5.6), R), 0.15)
    o.add(Ellipsoid(P(0, -2.6, 3.6), (3.2, 3.1, 2.9), R), 1.4)
    for sx in (-1, 1):
        o.add(Ellipsoid(P(sx * 2.5, -4.3, 6.4), (1.5, 1.3, 1.5), R), 1.0)  # cheek
        o.add(Ellipsoid(P(sx * 4.9, -2.9, 8.0), (0.8, 1.15, 1.7), R @ rot_matrix(0, 0, sx * 35)), 0.2)  # ear
        o.sub(Ellipsoid(P(sx * 5.25, -3.5, 8.2), (0.35, 0.45, 0.9), R @ rot_matrix(0, 0, sx * 35)), 0.1)
        o.sub(Ellipsoid(P(sx * 2.0, -6.3, 8.9), (1.55, 0.95, 0.85), R @ rot_matrix(0, 0, sx * 22)), 0.35)  # orbit
    o.add(Cone(P(0, -5.6, 9.3), P(0, -6.45, 7.1), 0.45, 0.72), 0.5)  # nose
    for sx in (-1, 1):
        o.add(Sphere(P(sx * 0.7, -6.0, 6.95), 0.5), 0.3)
        o.add(Tube([P(sx * 0.8, -5.95, 9.9), P(sx * 2.1, -5.55, 10.35), P(sx * 3.7, -4.35, 9.9)], [0.36, 0.42, 0.34]), 0.12)  # eyebrow
    # left eye: ball, lids, line of kohl
    o.add(Ellipsoid(P(1.95, -5.2, 8.75), (1.35, 0.85, 0.75), R @ rot_matrix(0, 0, 22)), 0.08)
    lid = fp(0.3, 0.38)
    for zz in (0.72, -0.62):
        o.add(Tube([P(0.75, -5.75, 8.65), P(1.9, -5.8, 8.75 + zz), P(3.3, -4.95, 8.75), P(4.35, -3.7, 8.8)], [lid] * 4), 0.08)
    o.sub(Sphere(P(1.95, -6.1, 8.75), 0.3), 0.05)
    # right eye: empty socket
    o.sub(Cone(P(-1.95, -6.8, 8.7), P(-1.75, -3.0, 8.6), 1.35, 1.1), 0.25)
    # mouth
    ring = [P(1.95 * math.cos(a), -5.45 + 0.32 * abs(math.cos(a)) * 2, 3.95 + 1.85 * math.sin(a)) for a in np.linspace(0, 2 * math.pi, 25)]
    o.add(Tube(ring, [0.62] * 25), 0.35)
    o.sub(Ellipsoid(P(0, -5.0, 3.95), (1.75, 3.6, 1.65), R), 0.2)
    # stump of the cobra
    o.add(Tube([P(0, -5.0, 11.4), P(0, -6.2, 12.2), P(0, -5.9, 13.5)], [0.75, 0.95, 0.8]), 0.25)
    o.sub(Box(P(0.2, -6.0, 14.4), (1.6, 1.6, 0.8), 0.0, R @ rot_matrix(12, 24, 0)), 0.08)
    # crack from the brow over the empty eye
    pts = [P(-3.3, -4.0, 13.6), P(-2.5, -5.4, 12.4), P(-3.0, -5.3, 11.2), P(-2.1, -5.9, 10.2), P(-2.4, -5.9, 9.2)]
    o.sub(Tube(pts, [0.32, 0.4, 0.36, 0.42, 0.4]), 0.05)
    o.sub(Tube([P(-2.6, -5.8, 7.8), P(-3.3, -5.2, 6.9), P(-2.8, -5.4, 5.9), P(-3.5, -4.6, 5.0)], [0.4, 0.34, 0.32, 0.26]), 0.05)
    return P


def surface(f, p, d, a, b):
    """First point going from p + d a to p + d b where the field turns solid, or None."""
    ts = np.linspace(a, b, 60)
    q = np.asarray(p)[None] + ts[:, None] * np.asarray(d)[None]
    hit = np.nonzero(f.sample(q) < 0)[0]
    return None if len(hit) == 0 or hit[0] == 0 else q[hit[0]]


def normal(f, p, e=0.9):
    """Smoothed outward direction of the surface at p."""
    g = np.zeros(3)
    for i in range(3):
        d = np.zeros(3)
        d[i] = e
        g[i] = np.clip(f.sample([p + d])[0], -2, 2) - np.clip(f.sample([p - d])[0], -2, 2)
    return _n(g)


def scarab(f, c, fwd, up, s, wings=False, phase=0, legs=(0, 1, 2)):
    """One beetle, 10 s long, standing on point c of field f. wings: wing cases thrown open over spread wings."""
    fp = config.fdm_pick
    z = _n(up)
    x = _n(np.asarray(fwd, float) - z * (np.asarray(fwd, float) @ z))
    R = np.stack([x, np.cross(z, x), z], 1)
    P = lambda *q: c + s * (R @ np.array(q, float))  # noqa: E731
    o = OpList()
    gr = fp(0.3, 0.0)

    def loc(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        D = (X - c[0], Y - c[1], Z - c[2])
        return ((R[0, i] * D[0] + R[1, i] * D[1] + R[2, i] * D[2]) / s for i in range(3))

    def ell(x, y, z, q, r):
        a, b, e = (x - q[0]) / r[0], (y - q[1]) / r[1], (z - q[2]) / r[2]
        k0 = np.sqrt(a * a + b * b + e * e)
        return k0 * (k0 - 1) / (np.sqrt((a / r[0]) ** 2 + (b / r[1]) ** 2 + (e / r[2]) ** 2) + 1e-6)

    def body(X, Y, Z):
        x, y, z = loc(X, Y, Z)
        case = ell(x, y, z, (-1.6, 0, 1.3), (3.5, 2.85, 2.35))
        if wings:  # bare, ringed abdomen
            case = case + 0.18 * np.cos(2 * math.pi * x / 1.3) + 0.25
        else:
            seam = 0.42 * np.exp(-(y / fp(0.26, 0.42)) ** 2)
            lines = gr * 0.4 * (0.5 - 0.5 * np.cos(2 * math.pi * np.abs(y) / 0.95)) * np.clip((z - 0.9) / 0.6, 0, 1)
            case = case + (seam + lines) * np.clip((z - 0.8) / 0.5, 0, 1)
        neck = ell(x, y, z, (2.0, 0, 1.45), (1.8, 2.7, 1.95))
        joint = 0.35 * np.exp(-((x - 0.85 + 0.09 * y * y) / 0.3) ** 2)
        out = smin(case, neck, 0.15) + joint * (z > 0.6)
        hd = ell(x, y, z, (3.85, 0, 1.0), (1.35, 1.6, 0.95))
        th = np.arctan2(y, x - 3.2)
        hd = hd + 0.2 * np.cos(th * fp(9, 5)) * np.clip((x - 4.0) / 0.5, 0, 1)  # rake along the front edge
        out = smin(out, hd, 0.15)
        return smax(out, -z - 0.7, 0.2) * s * 0.8

    o.add(Func(body, c - 6.2 * s, c + 6.2 * s), 0.08)
    for sd in (-1, 1):
        o.add(Sphere(P(3.6, sd * 1.35, 1.35), 0.5 * s), 0.04)
    rl = fp(0.37, 0.54)
    plan = [((2.4, 1.7, 1.2), (3.6, 3.3, 1.6), (5.2, 3.2, 0)), ((0.4, 2.2, 1.0), (0.5, 3.9, 1.6), (-0.4, 4.9, 0)), ((-1.4, 2.1, 0.9), (-2.9, 3.6, 1.5), (-4.7, 4.1, 0))]
    for sd in (-1, 1):
        for i in legs:
            a, b, e = (np.array(q, float) for q in plan[i])
            swing = 0.65 * (1 if (i + (sd > 0) + phase) % 2 else -1)  # alternating tripod gait
            b[0] += 0.5 * swing
            e[0] += swing
            a, b = P(a[0], sd * a[1], a[2]), P(b[0], sd * b[1], b[2])
            t = surface(f, P(e[0], sd * e[1], 0), z, 1.6 * s, -2.4 * s)
            t = P(e[0], sd * e[1], -0.5) if t is None else t - 0.15 * z
            o.add(Cone(a, b, rl * 1.25, rl * 1.1), 0.08)
            o.add(Cone(b, t, rl * 1.12, rl), 0.05)
            if i == 0:  # digging spurs
                m = (b + t) / 2
                o.add(Cone(m, m + s * (R @ np.array([0.5, sd * 0.95, 0.1])), rl, rl * 0.8), 0.05)
    if wings:
        for sd in (-1, 1):
            # wing case, lifted and turned out
            Q = R @ rot_matrix(sd * 38, 34, sd * -28)
            hinge = P(0.5, sd * 1.2, 2.7)
            o.add(Ellipsoid(hinge + s * (Q @ np.array([-2.9, sd * 0.9, 0.2])), np.array([3.4, 1.7, fp(0.75, 0.95)]) * s, Q), 0.1)
            # wing: a fan with veins
            W = R @ rot_matrix(sd * 24, 0, 0)
            root = P(-0.1, sd * 1.3, 2.2)
            th_ = fp(0.86, 1.25)

            def wing(X, Y, Z, W=W, root=root, sd=sd):
                X, Y, Z = np.broadcast_arrays(X, Y, Z)
                D = (X - root[0], Y - root[1], Z - root[2])
                a, b, e = ((W[0, i] * D[0] + W[1, i] * D[1] + W[2, i] * D[2]) for i in range(3))
                b = b * sd
                L = 8.6 * s / 0.62 * 0.72
                t = np.clip(b / L, 0, 1)
                front = 0.9 + 1.4 * np.sin(math.pi * t * 0.8)
                back = -(0.9 + 3.6 * np.sin(math.pi * np.clip(t * 0.82 + 0.06, 0, 1)))
                wid, mid = (front - back) / 2, (front + back) / 2
                pl = np.hypot((a - mid) / wid, np.clip((b - 0.62 * L) / (0.38 * L), 0, 3)) - 1
                pl = np.maximum(pl * np.minimum(wid, 0.38 * L), -b - 0.4)
                an = np.arctan2(a - 0.4, b + 1.2)
                vein = 0.17 * np.clip(1.5 * np.cos(an * 13), -1, 1)
                ed = np.abs(e - 0.045 * b ** 2 * 0.4) - th_ / 2 - vein * 0.6
                q1, q2 = pl + 0.3, ed + 0.3
                return (np.hypot(np.maximum(q1, 0), np.maximum(q2, 0)) + np.minimum(np.maximum(q1, q2), 0) - 0.3) * 0.75

            o.add(Func(wing, root - 10.5, root + 10.5), 0.2)
    f.apply_ops(o.ops)


def skull(o, c, R, s):
    P = lambda *q: c + s * (R @ np.array(q, float))  # noqa: E731
    o.add(Ellipsoid(P(0, 0.5, 1.6), np.array([1.75, 2.15, 1.75]) * s, R), 0.0)
    o.add(Box(P(0, -1.15, 0.5), np.array([1.1, 0.85, 1.0]) * s, 0.4 * s, R), 0.4)
    for sx in (-1, 1):
        o.add(Ellipsoid(P(sx * 1.25, -0.9, 0.85), np.array([0.5, 0.75, 0.4]) * s, R), 0.2)
        o.sub(Sphere(P(sx * 0.75, -1.75, 1.35), 0.56 * s), 0.08)
    o.sub(Cone(P(0, -2.2, 0.75), P(0, -1.5, 0.55), 0.24 * s, 0.32 * s), 0.05)
    for i in range(-1, 2):
        o.sub(Cone(P(i * 0.55, -2.4, -0.05), P(i * 0.55, -2.0, -0.6), 0.12 * s), 0.03)


def build(seed=1095):
    global FIG_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp = config.fdm_pick
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R - 0.3, -R - 0.3, H - 0.7), (R + 0.3, R + 0.3, H + 31.0), config.vox(VOX))

    # ---- sand
    n2 = Noise2(4.0, seed)

    def sand(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[:, :, 0], Y[:, :, 0]
        r = np.hypot(x, y)
        h = 1.0 + 0.3 * n2(x, y) + 2.6 * np.exp(-(((x + 2.0) / 7.5) ** 2 + ((y - 6.0) / 4.5) ** 2))
        h = h + 1.2 * np.exp(-(((x - 0.5) / 4.0) ** 2 + ((y + 4.5) / 3.0) ** 2))  # spilled out of the mouth
        h = h + 0.17 * np.sin(2 * math.pi * (y * 0.9 + 0.35 * x + 0.8 * n2(x * 0.6, y * 0.6)) / 1.7)
        h = h * np.clip((R_top - r) / 1.8, 0, 1) ** 0.6 + 0.25
        return np.maximum((Z - H - h[:, :, None]) * 0.75, r[:, :, None] - R_top + 0.05)

    o = OpList()
    o.add(Func(sand, (-R_top, -R_top, H - 0.7), (R_top, R_top, H + 5.5)), 0.0)
    M = rot_matrix(-7, 10, 10)
    P = pharaoh(o, V(-0.4, 1.7, 1.7), M, seed)
    skull(o, V(7.0, -6.6, 1.1), rot_matrix(8, -10, 28), 0.95)
    f.apply_ops(o.ops)

    # ---- scarabs
    def on(origin, d, fwd, s, **kw):
        p = f.surface_point(origin, d)
        if p is None:
            raise RuntimeError(f"no surface from {origin} along {d}")
        scarab(f, p, fwd, normal(f, p), s, **kw)

    L = lambda *q: M @ np.array(q, float)  # noqa: E731  direction in the frame of the head
    head = lambda *q: P(*q)  # noqa: E731
    # out of the mouth and down the chin
    scarab(f, head(0.0, -5.9, 3.0), L(0.1, -1, -0.35), L(0, -0.35, 1), 0.50, legs=(0,))
    on(head(0.6, -2.6, 1.6), L(0.1, -1, -0.15), L(0.1, 0, -1), 0.46, phase=1)
    # out of the eye socket
    scarab(f, head(-1.9, -5.0, 7.95), L(-0.1, -1, 0.05), L(0, 0.05, 1), 0.42, legs=())
    # over the sand
    ground = [(0.2, -9.3, (-0.15, -1, 0), 0.52, 0), (-4.3, -8.0, (-0.6, -0.8, 0), 0.52, 1), (3.3, -6.9, (0.5, -0.8, 0), 0.46, 1),
              (-8.4, -4.4, (-0.8, -0.6, 0), 0.5, 0), (9.0, -1.6, (0.4, -0.9, 0), 0.48, 0), (8.6, 5.2, (0.5, 0.85, 0), 0.5, 0),
              (-7.6, 6.4, (-0.6, 0.8, 0), 0.52, 1), (0.6, 9.2, (-0.9, 0.3, 0), 0.52, 0)]
    for x, y, d, s, ph in ground:
        on(V(x, y, -0.4), UP, d, s, phase=ph)
    on(V(7.0, -6.2, 1.5), UP, (-0.3, 0.9, 0), 0.42, phase=1)  # on the skull
    # over the headcloth, clear of the face
    on(head(-5.8, 1.5, 3.6), L(-0.15, -1, 0), L(-0.1, 0, -1), 0.50, phase=1)
    on(head(5.4, 1.5, 5.6), L(0.25, -1, 0), L(-0.35, 0, 1), 0.50)
    on(head(-3.8, 1.2, 8.0), L(-0.8, -0.5, 0.35), L(0.35, 0.1, 1), 0.50, phase=1)
    on(head(2.0, 2.0, 11.0), L(0.45, 1, 0.3), L(-0.2, 0, 1), 0.50)
    on(head(-2.6, 2.0, 6.0), L(-0.15, 1, 0), L(-0.6, 0, 1), 0.54, phase=1)
    on(head(4.0, 2.0, 4.6), L(0.2, 1, 0), L(0.4, 0, -1), 0.54)
    # the one on the crown
    p = f.surface_point(head(0.2, 0.0, 12.0), L(0.0, 0.0, 1.0))
    scarab(f, p - 0.25 * UP, (-0.05, -1.0, 0.1), (0.0, 0.1, 1.0), 0.66, wings=True)

    if config.FDM:
        f.d -= 0.06  # everything grows a little
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    rq = np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.05) - 0.85 * np.clip((Zg - H - 0.4) / 1.5, 0, 1)
    f.d = np.maximum(f.d, np.broadcast_to(rq, f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    print("voids filled", f.fill_voids())
    zz = np.nonzero((f.d < 0).any(axis=(0, 1)))[0]
    FIG_TOP = float(f.lo[2] + f.h * zz[-1] - H)
    base, _ = textured_base(D, "rocky", seed=seed)
    parts = sorted((base + f.to_manifold()).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only sub-millimetre crumbs may be dropped
        if q.volume() > 0.05:
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3 at {q.bounding_box()}")
    return parts[0]


def measure_height(m):
    """Highest point above the base top."""
    return FIG_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/swarm_of_insects.py",
#  "items": [
#   {"id": "detail:swarm_of_insects", "name": "Swarm of Insects", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/swarm_of_insects.jpg", "hp": 19, "armor_class": 11, "challenge": 0.5, "stat_block": "Swarm of Insects (SRD 5.2)", "engraved": "HP 19",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["poison"],
#     "environment": ["desert", "ruins", "tomb"],
#     "features": ["nemes", "sand", "skull", "statue head", "swarm", "wing cases", "wings"],
#     "pose": ["pouring out of the mouth of a fallen stone pharaoh"],
#     "race": ["scarab beetle"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["swarm"],
#     "weapons": ["bite"]}}
#  ]}
# ///

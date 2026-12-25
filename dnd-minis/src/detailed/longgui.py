"""Longgui, Large, 50 mm base: the dragon-headed turtle of Chinese folklore, a dragon's head on the body and shell of
a turtle. In Chinese tradition it is an auspicious beast; the scene here is this figure's own, a wild longgui
disturbed at sea: it surges up over a fishing boat, one webbed forefoot on the boat's stern, which goes under while
the bow lifts, with the neck reared back and the jaws open.

Built here:
- Shell: a domed carapace of 5 vertebral and 8 costal scutes, each a low pyramid with growth rings
  (`scutes`, Voronoi cells on the dome), a flared rim of 26 marginal plates, three keels of hooked
  spines, and barnacle clusters where the sea has got at it.
- Head: a blunt, hook-beaked skull with a heavy brow, forked antlers, cheek spikes, two long barbels and a beard.
- Neck and tail: seamless tubes with the Young Dragon's scales and belly plates (`young_dragon.scale_pass`), a
  swept-back crest down the neck and a finned tail.
- Limbs: scaled forelegs ending in broad webbed, clawed feet.
- Sea: swell over the whole base with a bow wave heaped up in front of the shell, foam and ripples.
- The boat: a planked, open boat with ribs, two benches and a snapped mast; an oar and a cask float beside it.

FDM: thicker antler tips, crest, barbels, claws and planks; no growth rings.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix
from detailed import young_dragon as yd
from detailed.canine import FlatCone, _n, _smoothstep, _tip
from detailed.undead import Tube, spline, tube_chunks

META = {"name": "Longgui", "diam": 50.0, "size": "L", "height": 28.0, "color": (74, 122, 108)}
TAGS = {"category": "monster", "race": "longgui", "creature_type": "dragon", "role": "sea beast",
        "weapons": ["bite", "claws", "tail"], "gear": [], "armor": "plate",
        "features": ["shell", "scutes", "shell spines", "antlers", "beak", "barbels", "beard", "webbed feet", "scales",
                     "barnacles", "sea", "bow wave", "fishing boat"],
        "pose": "surging out of the sea with one foot on a fishing boat, neck reared, jaws open"}
HEAD_TOP = None
WATER = 2.0  # mean sea level above the base top
SHELL = np.array([12.6, 14.2, 11.0])  # carapace radii


def scutes(f, K):
    """Cut the carapace pattern into the bare dome: Voronoi cells round hand-placed centres in an azimuthal map of
    the dome (the pole at the top), raised to low pyramids with growth rings. Returns the peaks (point, normal)."""
    mid = [(0, y) for y in (-0.78, -0.40, 0.0, 0.40, 0.78)]
    cost = [(sx * x, y) for sx in (-1, 1) for x, y in ((0.55, -0.56), (0.64, -0.19), (0.64, 0.19), (0.55, 0.56))]
    marg = [(1.12 * math.sin(a), 1.12 * math.cos(a)) for a in np.linspace(0, 2 * math.pi, 26, endpoint=False)]
    G = np.array(mid + cost + marg) * 16.5
    idx = np.nonzero(np.abs(f.d) < 1.3)
    X = (f.lo + f.h * np.stack(idx, 1) - K.c) @ K.R / SHELL
    r = np.linalg.norm(X, axis=1) + 1e-9
    th = np.arccos(np.clip(X[:, 2] / r, -1, 1)) / (math.pi / 2)
    hz = np.hypot(X[:, 0], X[:, 1]) + 1e-9
    U = X[:, :2] / hz[:, None] * th[:, None] * 16.5
    d2 = ((U[:, None, :] - G[None]) ** 2).sum(2)
    i = d2.argmin(1)
    n = np.arange(len(U))
    sep = np.sqrt(((G[i][:, None, :] - G[None]) ** 2).sum(2))
    sep[n, i] = 1e9
    e = (d2 - d2[n, i][:, None]) / (2 * sep)
    e[n, i] = 1e9
    e = e.min(1)  # distance to the cell's edge
    w = _smoothstep(1.12, 0.98, th)
    lift = 0.75 * _smoothstep(0.0, 0.55, e) + 0.16 * np.minimum(e, 4.5)
    if not config.FDM:
        lift -= 0.13 * np.clip(np.cos(2 * math.pi * e / 0.8), 0, 1) ** 2 * _smoothstep(0.5, 1.0, e) * _smoothstep(4.2, 3.0, e)
    f.d[idx] -= (lift * w).astype(np.float32)
    out = []
    for g in mid + cost:
        t = math.hypot(*g)
        a = np.array([g[0] / t, g[1] / t]) if t else np.zeros(2)
        q = np.array([*(a * math.sin(t * math.pi / 2)), math.cos(t * math.pi / 2)])
        out.append((K.p((0, 0, 0)), K.R @ _n(q * SHELL), K.R @ _n(q / SHELL), g))
    return out


def shell(W, h, rng):
    fp = config.fdm_pick
    K = Local((0.6, 6.0, W + 3.0), rot_matrix(-11, 4, 0))
    f = Field((-17.5, -11.5, W - 3.4), (18.5, 23.6, W + 21.5), h)
    f.add(Func(lambda X, Y, Z: np.maximum(Ellipsoid(K.c, SHELL, K.R)(X, Y, Z),
                                         -((X - K.c[0]) * K.R[0, 2] + (Y - K.c[1]) * K.R[1, 2] + (Z - K.c[2]) * K.R[2, 2]) - 0.6),
               K.c - 15.5, K.c + 15.5))
    f.add(K.ell((0, 0, -0.4), (11.4, 12.8, 5.0)), 0.5)  # plastron and bridge
    peaks = scutes(f, K)
    # marginal plates, each lapping the next toward the tail
    N = 26
    for j in range(N):
        a = 2 * math.pi * (j + 0.5) / N
        ca, sa = math.cos(a), math.sin(a)
        o = _n([sa / SHELL[0], -ca / SHELL[1], 0])
        t = np.array([-o[1], o[0], 0])
        p = np.array([sa * SHELL[0], -ca * SHELL[1], 0.15])
        back = np.array([0, 1.0, 0]) * 0.55 * abs(sa)
        tip = p + o * (2.0 + 0.4 * max(ca, 0)) + back + [0, 0, 0.5]
        f.add(FlatCone(K.p(p - o * 1.2), K.p(tip), 1.9, 1.35, fp(1.3, 1.45), K.R @ t, rr=0.35), 0.15)
    # three keels of hooked spines on the scute peaks
    back = K.R @ np.array([0, 1.0, 0])
    for o, d, nr, g in peaks:
        s = f.surface_point(o, d, t_max=18.0)
        if s is None:
            continue
        L = (3.0 if g[0] == 0 else 2.1) * (0.38 if g[1] > 0.7 else 1 - 0.25 * abs(g[1]))
        q = [s - nr * 0.7, s + nr * L * 0.45, s + nr * L * 0.85 + back * L * 0.22, s + nr * L + back * L * 0.6]
        f.add(Tube(spline(q, 5), np.interp(np.linspace(0, 1, 16), [0, 0.35, 1], [1.35, 0.95, _tip(0.28)]), exact=True), 0.5)
    # barnacles: truncated cones with a pit, in three clusters
    for cx, cy, n in ((0.75, 0.3, fp(8, 5)), (-0.8, -0.2, fp(7, 4)), (0.3, -0.62, fp(5, 3)), (-0.4, 0.72, fp(6, 4))):
        for _ in range(n):
            x, y = cx + rng.normal(0, 0.09), cy + rng.normal(0, 0.09)
            d = K.R @ _n(np.array([x, y, math.sqrt(max(1 - x * x - y * y, 0.06))]) * SHELL)
            s = f.surface_point(K.c, d, t_max=18.0)
            if s is None:
                continue
            q = rng.uniform(0.5, 0.8)
            f.add(Cone(s - d * 0.3, s + d * q * 0.7, q, q * 0.68), 0.08)
            f.sub(Sphere(s + d * (q * 1.4), q * 0.44), 0.05)
    return f, K


def head(K, jaw=30.0):
    """The head in its local frame (faces -Y). Returns (body ops, detail ops, eye frames)."""
    fp, rf = config.fdm_pick, config.r_feature
    body, det = [], []
    hinge = np.array([0, 0.9, -1.0])
    Rj = rot_matrix(jaw, 0, 0)
    J = Local(K.p(hinge - Rj @ hinge), K.R @ Rj, K.s)
    body += [("add", K.ell((0, 0.7, 0.5), (2.6, 2.7, 2.1)), 0.0),
             ("add", K.ell((0, -2.6, 0.25), (1.95, 2.8, 1.35)), 0.9),  # broad blunt muzzle
             ("add", K.cone((0, -4.7, 0.5), (0, -5.5, -0.75), 0.85, 0.42), 0.5),  # hooked beak
             ("add", K.cone((0, -4.4, 1.05), (0, -0.6, 2.0), 0.5, 0.7), 0.5),
             ("add", K.ell((0, 1.8, -1.2), (1.8, 1.7, 1.4)), 0.8),
             ("add", J.ell((0, -2.0, -1.75), (1.7, 3.1, 0.75)), 0.35),
             ("add", J.cone((0, -4.4, -1.7), (0, -4.9, -1.1), 0.75, 0.4), 0.3),
             ("add", J.ell((0, -1.6, -1.1), (0.85, 2.3, 0.4), rot_matrix(-7, 0, 0)), 0.15)]
    for sx in (-1, 1):
        body += [("add", K.ell((sx * 1.55, -1.35, 1.35), (0.85, 1.75, 0.6), rot_matrix(0, sx * 14, sx * 12)), 0.35),  # brow
                 ("add", K.ell((sx * 1.9, -0.3, -0.5), (0.95, 1.6, 1.15)), 0.5),
                 ("add", K.ell((sx * 0.8, -4.35, 0.95), (0.5, 0.6, 0.42)), 0.3)]
        det.append(("sub", K.ell((sx * 0.95, -4.85, 1.05), (0.27, 0.32, 0.24)), 0.06))
        # tomia: a saw edge of blunt teeth along both beaks
        for i in range(fp(6, 4)):
            u = i / (fp(6, 4) - 1)
            x = sx * (0.75 + 0.75 * math.sqrt(u))
            det.append(("add", K.cone((x, -4.6 + 3.5 * u, -0.6), (x, -4.65 + 3.5 * u, -1.55 + 0.25 * u), fp(0.34, 0.42), _tip(0.17)), 0.06))
            det.append(("add", J.cone((x * 0.9, -4.0 + 3.0 * u, -1.35), (x * 0.9, -4.05 + 3.0 * u, -0.5 - 0.2 * u), fp(0.32, 0.42), _tip(0.17)), 0.06))
        # forked antler: a ringed beam with two tines
        q = [(sx * 1.3, 1.2, 1.9), (sx * 2.2, 2.6, 3.8), (sx * 3.2, 4.6, 5.2), (sx * 3.3, 6.9, 6.1)]
        Q = spline([K.p(v) for v in q], 7)
        rs = np.interp(np.linspace(0, 1, len(Q)), [0, 0.6, 1], [0.95, 0.68, _tip(0.32)])
        det.append(("add", Tube(Q, rs, exact=True), 0.3))
        for i, d, L in ((8, (sx * 0.5, -0.75, 1.0), 2.3), (14, (sx * 0.5, -0.1, 1.0), 2.2)):
            a, d = Q[i], K.R @ _n(d)
            det.append(("add", Tube(spline([a, a + d * L * 0.6, a + d * L + K.R @ np.array([0, 0.45, 0.1])], 5), np.linspace(0.62, _tip(0.32), 11), exact=True), 0.25))
        # cheek spikes, swept back
        for j, (y, z, L) in enumerate(((1.0, 0.7, 2.0), (1.2, -0.4, 2.4), (1.0, -1.4, 1.9))):
            a = K.p((sx * 2.0, y, z))
            det.append(("add", K.cone((sx * 1.9, y, z), (sx * (2.5 + 0.35 * L), y + L, z + 0.25 - 0.3 * j), 0.62, _tip(0.28)), 0.25))
        # barbels from the snout and a beard from the chin
        q = [(sx * 1.2, -4.0, 0.2), (sx * 2.5, -4.6, 0.1), (sx * 3.7, -3.6, -0.9), (sx * 4.2, -1.8, -1.0), (sx * 4.9, -0.4, 0.1)]
        Q = spline([K.p(v) for v in q], 6)
        det.append(("add", Tube(Q, np.linspace(fp(0.48, 0.62), fp(0.36, 0.55), len(Q)), exact=True), 0.15))
    for i, (x, y, L) in enumerate(((0, -3.9, 2.6), (-0.7, -3.0, 2.2), (0.7, -3.0, 2.2), (-0.55, -1.8, 1.8), (0.55, -1.8, 1.8))):
        a = np.array([x, y, -2.0])
        Q = spline([J.p(a), J.p(a + [x * 0.2, 0.2, -L * 0.5]), J.p(a + [x * 0.3, 0.9, -L])], 5)
        det.append(("add", Tube(Q, np.linspace(0.72, _tip(0.3), len(Q)), exact=True), 0.2))
    eyes = [(K.p((sx * 0.6, -1.7, 0.6)), K.R @ _n((sx * 0.9, -0.4, 0.12))) for sx in (-1, 1)]
    return body, det, eyes


def webfoot(wrist, fwd, up, s=1.0, spread=26.0):
    """Broad webbed foot: four fingers with a web between them and stout claws."""
    fp = config.fdm_pick
    f = _n(fwd)
    up = _n(np.asarray(up, float) - f * float(np.dot(up, f)))
    sd = np.cross(f, up)
    ops, claws, tips = [("add", Ellipsoid(wrist + f * 0.8 * s, np.array([2.0, 2.1, 1.1]) * s, np.stack([sd, f, up], 1)), 0.7)], [], []
    for j in range(4):
        a = math.radians(spread * (j - 1.5))
        d = f * math.cos(a) + sd * math.sin(a)
        L = (4.4 - 0.35 * abs(j - 1.5)) * s
        b, k, e = wrist + d * 0.8 * s, wrist + d * L * 0.62 + up * 0.55 * s, wrist + d * L - up * 0.15 * s
        ops.append(("add", Tube(spline([b, k, e], 5), np.linspace(0.95, 0.68, 11) * s, exact=True), 0.25))
        q = [e - d * 0.2 * s, e + d * 0.9 * s + up * 0.2 * s, e + d * 1.7 * s - up * 0.6 * s]
        claws.append(("add", Tube(spline(q, 5), np.linspace(0.6 * s, _tip(0.28), 11), exact=True), 0.08))
        tips.append((k, e))
    for (k0, e0), (k1, e1) in zip(tips, tips[1:]):  # web: a membrane plate sagging between neighbours
        m0, m1 = wrist + f * 1.0 * s, (k0 + e0 + k1 + e1) / 4 - up * 0.25 * s
        ops.append(("add", FlatCone(m0, m1 - _n(m1 - m0) * 0.5, 0.9 * s, 1.15 * s, fp(0.8, 1.1), sd, rr=0.3), 0.3))
    return ops, claws


def boat_field(W, h, H, R_top):
    """Open fishing boat, bow to the front right and lifted. Returns (field, frame)."""
    fp = config.fdm_pick
    B = Local((-9.6, -15.0, W + 2.3), rot_matrix(0, 0, -48) @ rot_matrix(-14, -10, 0))  # local -Y: bow
    f = Field((-24, -24, H - 0.4), (2, -4, W + 15), h)
    hl, hw, hd, t = 7.0, 2.9, 2.5, fp(0.75, 1.1)

    def hull(X, Y, Z, off=0.0):
        dx, dy, dz = X - B.c[0], Y - B.c[1], Z - B.c[2]
        x, y, z = (dx * B.R[0, i] + dy * B.R[1, i] + dz * B.R[2, i] for i in range(3))
        z = z - 0.9 * (y / hl) ** 2  # sheer
        w = hw * np.sqrt(np.clip(1 - np.abs(y / (hl - off)) ** 2.4, 0.0, 1)) - off
        prof = np.abs(x) - w * np.sqrt(np.clip(1 - np.clip(-z / (hd - off), 0, 1) ** 2.6, 0, 1))
        d = np.maximum(np.maximum(prof * 0.8, -z - (hd - off)), (np.abs(y) - (hl - off)) * 0.7)
        if off == 0:  # lapped planks
            d = d + fp(0.16, 0.12) * ((z / 0.8) % 1.0 - 0.5)
        return np.maximum(d, z - (0.0 if off == 0 else 5.0))
    f.add(Func(hull, B.c - 8.5, B.c + 8.5))
    f.sub(Func(lambda X, Y, Z: hull(X, Y, Z, t), B.c - 8.5, B.c + 8.5), 0.08)
    for sx in (-1, 1):  # gunwales
        q = [B.p((sx * (hw * math.sqrt(max(1 - abs(y / hl) ** 2.4, 0)) - 0.3), y, 0.9 * (y / hl) ** 2)) for y in np.linspace(-hl * 0.98, hl * 0.98, 21)]
        f.add(Tube(q, [fp(0.42, 0.56)] * 21, exact=True), 0.08)
    for y in (-4.2, -1.9, 0.6):  # ribs and benches
        w = hw * math.sqrt(1 - abs(y / hl) ** 2.4) - 0.5
        f.add(Tube([B.p((w * math.sin(a), y + 0.9, -(hd - 0.55) * math.cos(a))) for a in np.linspace(-1.35, 1.35, 11)], [fp(0.34, 0.5)] * 11), 0.08)
    for y in (-3.4, 0.0):
        w = hw * math.sqrt(1 - abs(y / hl) ** 2.4) - 0.3
        f.add(B.box((0, y, -0.55), (w, 0.62, fp(0.36, 0.5)), 0.1), 0.08)
    f.add(B.cone((0, -hl * 0.93, -0.8), (0, -hl - 0.5, 1.9), 0.55, 0.5), 0.15)  # stem post
    m1 = B.p((0.1, -1.9, 4.6))  # snapped mast: a splintered stump
    f.add(Cone(B.p((0, -1.9, -2.1)), m1, 0.72, 0.62), 0.12)
    for a, L in ((0.4, 1.3), (2.3, 0.8), (4.3, 1.7)):
        e = B.R @ np.array([math.cos(a), math.sin(a), 0]) * 0.3
        f.add(Cone(m1 + e - [0, 0, 0.4], m1 + e * 1.4 + B.R @ np.array([0, 0, L]), 0.42, _tip(0.27)), 0.06)
    return f, B


def sea(W, H, R_top, h, seed, K, B, feet):
    f = Field((-R_top - 0.3, -R_top - 0.3, H - 0.9), (R_top + 0.3, R_top + 0.3, W + 6.5), h)
    big, small = Noise3(5.0, seed + 3), Noise3(1.5, seed + 4)
    ax = B.R @ np.array([0, 1.0, 0])

    def height(X, Y):
        z0 = 0 * X + 0 * Y
        z = 0.38 * np.sin(0.62 * Y + 0.25 * X + 0.8 * big(X, Y, z0)) + 0.35 * big(X, Y, z0 + 2) + 0.1 * small(X, Y, z0)
        # bow wave along the front of the shell, falling away to the sides, with a rippled wake
        ex, ey = (X - K.c[0]) / (SHELL[0] + 1.2), (Y - K.c[1]) / (SHELL[1] + 1.2)
        rr = np.sqrt(ex ** 2 + ey ** 2) + 1e-6
        q = (rr - 1) * 14.0
        front = np.clip(0.35 - ey / rr, 0, 1.2)
        z = z + (0.7 + 1.5 * front) * np.exp(-((q - 0.4) / 1.5) ** 2) + 0.28 * np.cos(q * 1.9) * np.exp(-np.maximum(q, 0) / 4.0)
        for p, r, a in feet:
            dd = np.sqrt((X - p[0]) ** 2 + (Y - p[1]) ** 2) - r
            z = z + a * np.exp(-(dd / 1.0) ** 2)
        u = (X - B.c[0]) * ax[0] + (Y - B.c[1]) * ax[1]
        v = -(X - B.c[0]) * ax[1] + (Y - B.c[1]) * ax[0]
        db = (np.sqrt((u / 7.4) ** 2 + (v / 3.5) ** 2) - 1) * 4.0
        z = z + (0.45 + 0.4 * np.clip(u / 7, -1, 1)) * np.exp(-(db / 0.9) ** 2)
        rim = np.sqrt(X ** 2 + Y ** 2)
        return z * _smoothstep(R_top + 0.4, R_top - 3.5, rim) - 1.0 * _smoothstep(R_top - 2.2, R_top, rim)

    X, Y, Z = f.grid()
    hf = height(X[:, :, :1], Y[:, :, :1])
    rad = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(np.maximum((Z - W - hf) * 0.8, H - 0.6 - Z), rad - (R_top - 0.15)).astype(np.float32)
    # foam: beads heaped along the crest of the bow wave
    rng = np.random.default_rng(seed + 9)
    for _ in range(config.fdm_pick(260, 170)):
        a = rng.uniform(-1.9, 1.9)
        q = 1.0 + (0.4 + abs(rng.normal(0, 0.9))) / 14.0
        x, y = K.c[0] + (SHELL[0] + 1.2) * q * math.sin(a), K.c[1] - (SHELL[1] + 1.2) * q * math.cos(a)
        z = W + float(height(np.array([[x]]), np.array([[y]]))[0, 0])
        r = rng.uniform(0.4, 0.95)
        if math.hypot(x, y) < R_top - 1.5:
            f.add(Ellipsoid((x, y, z - 0.05), (r * 1.25, r, r * 0.6), rot_matrix(0, 0, math.degrees(a))), 0.4)
    # an oar and a cask adrift
    fp = config.fdm_pick
    a, b = np.array([6.5, -20.8, W + 0.55]), np.array([13.0, -17.6, W + 0.75])
    f.add(Cone(a, b, fp(0.46, 0.56)), 0.12)
    f.add(FlatCone(a - (b - a) * 0.28, a, 0.95, 0.6, fp(0.7, 1.1), (0.4, -0.9, 0), rr=0.25), 0.12)
    C = Local((19.0, 3.0, W + 0.9), rot_matrix(0, 74, -20))

    def cask(X, Y, Z):
        x, y, z = ((X - C.c[0]) * C.R[0, i] + (Y - C.c[1]) * C.R[1, i] + (Z - C.c[2]) * C.R[2, i] for i in range(3))
        q = np.hypot(x, y)
        end = np.abs(z) - 1.9 + 0.3 * _smoothstep(0.95, 0.8, q)  # heads sunk below the rim of the staves
        return np.maximum((q - 1.4 + 0.1 * z * z) * 0.9, end)
    f.add(Func(cask, C.c - 2.6, C.c + 2.6))
    for sg in (-1, 1):
        q = [C.p((1.3 * math.cos(t), 1.3 * math.sin(t), sg * 0.75)) for t in np.linspace(0, 2 * math.pi, 25)]
        f.add(Tube(q, [fp(0.26, 0.4)] * 25), 0.05)
    return f


def frames(ctrl, hint, n=8):
    P = yd.catmull(ctrl, n)
    s = yd.arclen(P)
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    D = np.array([_n(hint(p) - t * float(hint(p) @ t)) for p, t in zip(P, T)])
    return P, s, T, D


def build(seed=1124):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    W = H + WATER
    fp = config.fdm_pick
    h = config.vox(fp(0.14, 0.14))
    rng = np.random.default_rng(seed)
    P = lambda x, y, z: np.array([x, y, W + z], float)  # noqa: E731
    fs, K = shell(W, h, rng)
    fb, B = boat_field(W, h, H, R_top)
    # ---- neck, head, tail
    f = Field((-R_b, -R_b, H - 0.4), (R_b, R_b, W + 33.0), h)
    HK = Local(P(0.4, -13.6, 19.6), rot_matrix(20, -5, -24), 1.22)
    hb, hd, eyes = head(HK)
    nk = [HK.p((0, 0.6, -0.1)), HK.p((0, 2.6, -0.5)), P(2.6, -7.6, 16.6), P(3.0, -8.4, 12.2), P(1.8, -9.0, 8.2), P(0.9, -6.0, 4.6), P(0.6, 0, 3.0)]
    Pn, sn, Tn, Dn = frames(nk, lambda p: _n([0.15, 0.85, 0.5]))
    rn = np.interp(sn / sn[-1], [0, 0.12, 0.45, 0.75, 1], [2.3, 2.35, 2.75, 3.5, 4.2])
    tl = [P(0.6, 16.0, 0.2), P(-4.0, 20.0, -0.2), P(-9.5, 19.4, 1.6), P(-14.6, 15.6, 4.2), P(-18.0, 10.4, 6.6), P(-19.2, 5.4, 9.6), P(-17.8, 2.2, 13.0)]
    Pt, st, Tt, Dt = frames(tl, lambda p: _n([-0.5, 0.25, 0.9]))
    rt = np.interp(st / st[-1], [0, 0.4, 0.8, 1], [3.0, 2.1, 1.15, 0.7])
    f.apply_ops(hb + [("add", t, 0.5) for t in tube_chunks(Pn, list(rn), 20, True)] + [("add", t, 0.2) for t in tube_chunks(Pt, list(rt), 20, True)])
    # ---- limbs
    stern = B.p((0.2, 2.9, 0.75))
    limbs = [([P(-7.5, -3.0, 2.6), P(-13.0, -5.6, 5.4), stern + [-0.3, 2.6, 2.6], stern + [0, 0.6, 1.1]], [3.0, 2.3, 1.75, 1.5],
              B.R @ np.array([-0.05, -1.0, -0.05]), B.R @ np.array([0, 0, 1.0]), 1.0),
             ([P(8.5, -3.0, 2.6), P(14.4, -5.2, 5.2), P(16.0, -8.8, 3.4), P(16.4, -10.8, 1.9)], [3.0, 2.3, 1.75, 1.5],
              np.array([0.18, -1.0, -0.22]), np.array([0, -0.1, 1.0]), 1.02),
             ([P(8.0, 11.5, 0.8), P(14.0, 11.6, 2.6), P(16.2, 12.2, 1.3)], [2.6, 2.0, 1.4], np.array([0.75, 0.45, -0.22]), np.array([0, 0, 1.0]), 0.66)]
    claws = []
    for J, rs, fw, up, s in limbs:
        f.add(yd.limb_tube(J, rs), 0.6)
        o, c = webfoot(np.asarray(J[-1]), fw, up, s)
        f.apply_ops(o)
        claws += c
    n_n = len(Pn)
    yd.scale_pass(f, Pn, rn, sn, Tn, Dn, [(HK.p((0, -0.8, -1.2)), HK.p((0, -4.6, -1.6)), 1.3)], seed=seed)
    for op, p, k in hd + claws:
        f.apply(p, op, k)
    for o, d in eyes:
        p = f.surface_point(o, d, t_max=6)
        if p is None:
            continue
        u = _n(np.cross(d, (0, 0, 1.0)))
        M = np.stack([d, u, np.cross(u, d)], 1)
        f.sub(Ellipsoid(p, (0.55, 0.85, 0.62), M), 0.12)
        f.add(Ellipsoid(p - d * 0.3, (0.62, 0.74, 0.55), M), 0.03)
        f.sub(Ellipsoid(p + d * 0.32, (0.25, 0.16, 0.44), M), 0.04)
    # crest down the neck, spines and a fin on the tail
    tf = fp(0.75, 1.15)
    for sv in np.arange(3.6, sn[-1] * 0.74, 1.5):
        i = int(np.searchsorted(sn, sv))
        L = 2.3 - 0.7 * abs(sv / sn[-1] - 0.3)
        a = Pn[i] + Dn[i] * (rn[i] - 0.5)
        f.add(FlatCone(a, a + Dn[i] * L + Tn[i] * L * 0.75, 1.0, _tip(0.32), tf, Tn[i], rr=0.3), 0.2)
    for sv in np.arange(7.0, st[-1] - 4.5, 1.7):
        i = int(np.searchsorted(st, sv))
        L = 1.7 - 0.6 * sv / st[-1]
        a = Pt[i] + Dt[i] * (rt[i] - 0.4)
        f.add(FlatCone(a, a + Dt[i] * L + Tt[i] * L * 0.7, 0.85, _tip(0.32), tf, Tt[i], rr=0.3), 0.2)
    e, t = Pt[-1], Tt[-1]
    v = _n(np.array([0.2, -1.0, 0.2]) - t * float(np.dot([0.2, -1.0, 0.2], t)))
    for a, L in ((-62, 3.2), (-32, 4.2), (0, 4.8), (32, 4.2), (62, 3.2)):  # fan of fin rays with a web
        d = t * math.cos(math.radians(a)) + v * math.sin(math.radians(a))
        f.add(Cone(e - t * 0.6, e + d * L, fp(0.55, 0.62), fp(0.36, 0.52)), 0.1)
        f.add(FlatCone(e - t * 0.4, e + d * L * 0.68, 0.5, 1.15, fp(0.7, 1.05), v, rr=0.25), 0.12)
    # ---- the sea, and trimming everything to the base
    fw = sea(W, H, R_top, h, seed, K, B, [(np.array([16.6, -12.6]), 3.2, 0.5), (np.array([17.4, 12.8]), 2.4, 0.5), (Pt[int(len(Pt) * 0.33)][:2], 2.4, 0.5)])
    base, _ = textured_base(D, "rocky", seed=seed)
    out = base
    for q in (fw, fs, fb, f):
        X, Y, Z = q.grid()
        rad = np.sqrt(X ** 2 + Y ** 2)
        lim = np.where(Z < W + 1.0, R_top - 0.2, R_b - 0.05)
        q.d = np.maximum(np.maximum(q.d, rad - lim), H - 0.5 - Z).astype(np.float32)
        q.d[q.d == 0] = 1e-4
        out = out + q.to_manifold()
    HEAD_TOP = float(HK.p((0, 0.6, 2.6))[2] - H)
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda p: p.volume())


def measure_height(m):
    """Crown of the skull, without the antlers, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/longgui.py",
#  "items": [
#   {"id": "detail:longgui", "name": "Longgui", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/longgui.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["dragon"],
#     "environment": ["coast", "water"],
#     "features": ["antlers", "barbels", "barnacles", "beak", "beard", "bow wave", "fishing boat", "scales", "scutes", "sea", "shell", "shell spines", "webbed feet"],
#     "origin": ["chinese"],
#     "pose": ["surging out of the sea with one foot on a fishing boat, neck reared, jaws open"],
#     "race": ["longgui"],
#     "role": ["sea beast"],
#     "weapons": ["bite", "claws", "tail"]}}
#  ]}
# ///

"""Spectator, Medium, 25 mm base: a small eye tyrant bound to guard a treasure, hovering watchfully over a locked chest.

Body: a squat globe of soft, warty hide with creases running back from the eye (no chitin plates: kept distinct from
the Beholder), a heavy-lidded central eye with a round pupil, a wide shut mouth with an underbite of blunt tusks,
barbels under the chin, a frilled fin on each side and a low crest of spines down the back. Four eyestalks only, each
with a lidded eye, turned to four different quarters so nothing gets past it.

Support: the belly rests on the stump of a fluted column scored with tally marks, one for each year of the watch.

Base (flagstone): a vault floor with an iron-bound chest, padlocked and chained, spilled coins, a goblet and the
dropped dagger of the last thief.

Spectator has no stat block in SRD 5.1 or 5.2, so the base carries the name only. The sculpt is original.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold, OpType

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Local, Noise3, Sphere, field_from_ops, frame, rot_matrix

META = {"name": "Spectator", "diam": 25.0, "size": "M", "height": 29.8, "color": (150, 134, 96)}
TAGS = {"category": "monster", "race": "beholder", "creature_type": "aberration", "role": "guardian",
        "weapons": ["eye rays", "bite"], "gear": ["treasure chest", "coins", "goblet", "dagger"], "armor": "none",
        "features": ["central eye", "four eyestalks", "underbite tusks", "side fins", "barbels", "floating"],
        "pose": "hovering over a locked chest, eyes turned to every quarter"}
HEAD_TOP = None

RAD = np.array([7.5, 7.0, 6.7])         # body semi-axes
EYE = np.array([0.0, -5.0, 1.5])        # central eyeball
EYE_R = 3.35


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _dir(az, el):
    """Unit direction from degrees: az from the front (-Y) toward its left (+X), el up."""
    a, e = math.radians(az), math.radians(el)
    return np.array([math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e)])


def _chain(pts, rs, k):
    """Round cones through pts with radii rs (or one radius)."""
    rs = [rs] * len(pts) if np.isscalar(rs) else rs
    return [("add", Cone(a, b, ra, rb), k) for a, b, ra, rb in zip(pts[:-1], pts[1:], rs[:-1], rs[1:])]


def _curve(p0, p1, p2, n):
    t = np.linspace(0, 1, n)[:, None]
    p0, p1, p2 = (np.asarray(p, float) for p in (p0, p1, p2))
    return (1 - t) ** 2 * p0 + 2 * t * (1 - t) * p1 + t * t * p2


def _eye(c, look, r, up, open_up, open_lo, lid):
    """Lidded eyeball: iris ring, cut round pupil, and two lid shells whose edges stand at the given elevations (deg)."""
    u, v, w = frame(look, up)
    if v @ np.asarray(up, float) < 0:
        u, v = -u, -v
    ops = [("add", Sphere(c, r), 0.0)]

    def shell(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        a, b, d = (dx * q[0] + dy * q[1] + dz * q[2] for q in (u, v, w))
        rad = np.sqrt(dx * dx + dy * dy + dz * dz)
        # the opening is an almond: the lid edges meet at the corners
        s = np.clip(1 - (a / (r * 0.96)) ** 2, 0, 1)
        hi, lo = r * math.sin(math.radians(open_up)) * s, -r * math.sin(math.radians(open_lo)) * s
        gap = np.maximum(np.maximum(b - hi, lo - b), -d)        # < 0 inside the opening
        return np.maximum(rad - (r + lid), -gap * 0.9)
    e = r + lid + 0.2
    ops.append(("add", Func(shell, c - e, c + e), 0.05))
    for s, op in ((1, open_up), (-1, open_lo)):                 # rolled lid margins
        pts = []
        for x in np.linspace(-0.93, 0.93, 15):
            y = s * math.sin(math.radians(op)) * (1 - (x / 0.96) ** 2)
            pts.append(c + (r + lid * 0.55) * (u * x + v * y + w * math.sqrt(max(0.0, 1 - x * x - y * y))))
        ops += _chain(pts, max(config.fdm_pick(0.3, 0.45), lid * 0.62), 0.08)
    ir = r * 0.5
    ring = [c + w * math.sqrt(r * r - ir * ir) + (u * math.cos(a) + v * math.sin(a)) * ir for a in np.linspace(0, 2 * math.pi, 25)]
    ops += [("sub", Cone(a, b, max(0.13, r * 0.045)), 0.03) for a, b in zip(ring[:-1], ring[1:])]
    if r > 2:
        for a in np.linspace(0, 2 * math.pi, 19)[:-1]:          # iris rays
            q = [c + w * math.sqrt(r * r - m * m) + (u * math.cos(a) + v * math.sin(a)) * m for m in (r * 0.27, r * 0.45)]
            ops.append(("sub", Cone(q[0], q[1], 0.08, 0.13), 0.03))
    ops.append(("sub", Sphere(c + w * r * 1.03, r * 0.24), 0.04))
    return ops


def _stalk(root, d, end, look, r_eye, rng):
    """Ringed fleshy stalk from root (leaving along d) to a lidded eye at end."""
    Q = _curve(root - d * 0.7, root + d * np.linalg.norm(end - root) * 0.62, end, 40)
    rs = np.linspace(1.15, 0.78, 40)
    ops = [("add", Cone(root - d * 0.8, root + d * 0.5, 1.9, 1.2), 0.6)] + _chain(Q, rs, 0.0)
    n = int(np.linalg.norm(np.diff(Q, axis=0), axis=1).sum() / 0.85)
    for i in range(1, n):                                       # soft folds
        j = int(i * 39 / n)
        t = _n(Q[min(j + 1, 39)] - Q[max(j - 1, 0)])
        u, v, w = frame(t)
        r = rs[j] + 0.17
        ops.append(("add", Ellipsoid(Q[j], (r, r, 0.34), np.stack([u, v, w], 1)), 0.12))
    look = _n(look)
    c = end + look * 0.35
    ops.append(("add", Sphere(end - look * 0.15, r_eye * 0.98), 0.4))
    return ops + _eye(c, look, r_eye, (0, 0, 1), 42, 34, config.fdm_pick(0.32, 0.5))


def build(seed=1160):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    pick, vox = config.fdm_pick, config.vox
    M = rot_matrix(7.0, 0.0, 8.0) @ rot_matrix(0, 5, 0)         # peering down past the chest, head cocked
    L = Local(np.array([0.3, 1.3, H + 14.0]), M)
    P = L.p

    # ---- body
    ops = [("add", L.ell((0, 0, 0), RAD), 0.0), ("add", L.ell((0, -2.6, -3.2), (6.2, 4.9, 3.7)), 1.6),   # globe, jowls
           ("add", L.ell((0, 0.8, -4.6), (4.4, 4.4, 3.0)), 1.5)]                                       # sagging belly
    ops.append(("add", L.sphere(EYE + (0, 1.0, 0), EYE_R + 0.75), 1.4))                                # orbit
    f = field_from_ops(ops, vox(pick(0.125, 0.13)), pad=2.6)
    X, Y, Z = f.grid()
    near = np.abs(f.d) < 2
    lo = [M.T[i, 0] * (X - L.c[0]) + M.T[i, 1] * (Y - L.c[1]) + M.T[i, 2] * (Z - L.c[2]) for i in range(3)]
    # creases: rings about the eye axis, warped, fading at the face, plus soft lumps
    dist = np.sqrt(lo[0] ** 2 + (lo[1] - EYE[1]) ** 2 + (lo[2] - EYE[2]) ** 2)
    warp = Noise3(3.4, seed)(X, Y, Z) * 1.1
    fold = np.abs(np.sin((dist + warp) * math.pi / 2.1)) ** 0.7
    fade = np.clip((dist - 5.2) / 2.0, 0, 1)
    f.d = np.where(near, f.d + fade * (0.42 - 0.5 * fold) + 0.07 * Noise3(1.1, seed + 1)(X, Y, Z), f.d).astype(np.float32)
    det = []
    for _ in range(95):                                         # warts, thicker over the crown and flanks
        d = _dir(rng.uniform(35, 325), rng.uniform(-35, 75))
        p = f.surface_point(L.c, M @ d)
        if p is not None:
            r = rng.uniform(0.28, 0.62)
            det.append(("add", Sphere(p - M @ d * r * 0.35, r), 0.14))
    # ---- mouth: a long shut line curling up at the corners, with swollen lips
    line = []
    for a in np.linspace(-68, 68, 25):
        w = abs(a) / 68
        p = f.surface_point(L.c, M @ _dir(a, -35 + 20 * w ** 2.2))
        line.append(p)
    out = [_n(p - L.c) for p in line]
    up = M @ np.array([0, 0, 1.0])
    det += _chain([p + up * 0.62 - o * 0.1 for p, o in zip(line, out)], 0.62, 0.35)
    det += _chain([p - up * 0.66 + o * 0.1 for p, o in zip(line, out)], 0.72, 0.35)
    det += [("sub", Cone(a + p * 0.35, b + q * 0.35, 0.34), 0.08) for a, b, p, q in zip(line[:-1], line[1:], out[:-1], out[1:])]
    for i in (0, -1):                                           # dimpled corners
        det.append(("add", Sphere(line[i] - out[i] * 0.2, 0.85), 0.5))
    for i, ln in ((3, 1.3), (6, 2.2), (9, 1.2), (11, 1.0), (13, 1.1), (15, 1.25), (18, 2.3), (21, 1.2)):   # underbite
        p, o = line[i], out[i]
        a = p - up * 0.6 + o * 0.25
        r = 0.62 if ln > 2 else pick(0.5, 0.6)
        det += _chain([a, a + up * (0.45 + ln * 0.4) + o * 0.4, a + up * (0.5 + ln) + o * 0.12],
                      (r, r * 0.92, pick(0.24, 0.5)), 0.05)
    # ---- barbels under the chin
    for x, y, l, sw in ((-2.6, -4.6, 2.2, -0.8), (-0.9, -5.2, 3.0, 0.5), (1.0, -5.1, 2.5, 0.9), (2.8, -4.4, 2.0, 0.9)):
        q = _curve(P((x, y, -5.0)), P((x * 1.05, y - 0.5, -6.0 - l * 0.6)), P((x + sw * 0.6, y - 0.9, -5.8 - l)), 9)
        det += _chain(q, np.linspace(0.75, pick(0.36, 0.5), 9), 0.3)
        det.append(("add", Sphere(q[-1], pick(0.45, 0.56)), 0.15))
    # ---- side fins: three rays with a web between them
    for sx in (-1, 1):
        o = P((sx * 6.5, 1.0, 0.2))
        tips = [P((sx * 9.6, 1.9, 4.2)), P((sx * 10.4, 3.2, 1.0)), P((sx * 9.4, 3.6, -2.2))]
        for t in tips:
            mid = (o + t) / 2 + M @ np.array([0, -0.5, 0])
            det += _chain(_curve(o, mid, t, 8), np.linspace(0.8, pick(0.42, 0.55), 8), 0.25)
        for a, b in zip(tips[:-1], tips[1:]):                   # web: fan of round struts merged into a membrane
            m0 = o + ((a + b) / 2 - o) * 0.76                   # scalloped edge
            edge = _curve(a, 2 * m0 - (a + b) / 2, b, 13)
            det += [("add", Cone(o, o + (e - o) * 0.97, 0.6, pick(0.36, 0.52)), 0.12) for e in edge]
    # ---- crest down the back
    for i, el in enumerate((66, 48, 30, 12, -6, -22)):
        d = M @ _dir(180, el)
        p = f.surface_point(L.c, d)
        h = 1.9 - 0.2 * i
        det.append(("add", Cone(p - d * 0.6, p + d * h + (0, 0, 0.5), 0.95, pick(0.28, 0.5)), 0.3))
    # ---- brow roll over the central eye
    brow = [EYE + (EYE_R + 0.55) * np.array([math.sin(a) * 1.05, -0.3 + 0.12 * math.cos(a), math.cos(a) * 0.9]) for a in np.radians(np.linspace(-72, 72, 15))]
    brow = [P(q) for q in brow]
    det += _chain(brow, [0.45 + 0.4 * math.sin(math.pi * i / 14) for i in range(15)], 0.9)
    f = _merge(f, det)
    top = f.surface_point(L.c, (0, 0, 1))
    HEAD_TOP = float(top[2] - H)
    f.apply_ops(_eye(P(EYE), M @ _n((0.0, -1, -0.1)), EYE_R, up, 36, 40, 0.5))

    # ---- four eyestalks: root azimuth/elevation, tip offset (body frame), look, eye radius
    sops = []
    for az, el, off, (la, le), re in ((-48, 54, (-3.8, -2.3, 5.8), (-28, -12), 1.55), (46, 58, (3.0, -2.2, 7.6), (22, 6), 1.55),
                                      (-122, 52, (-3.4, 2.4, 7.4), (-105, 4), 1.45), (128, 50, (3.6, 2.9, 5.2), (142, 2), 1.45)):
        d = M @ _dir(az, el)
        root = f.surface_point(L.c, d)
        sops += _stalk(root, _n(d + (0, 0, 0.35)), root + M @ np.array(off), M @ _dir(la, le), re, rng)
    stalks = field_from_ops(sops, vox(pick(0.12, 0.128)), pad=0.6)

    # ---- the column stump
    cx, cy = 0.6, 3.0
    ztop = H + 8.8

    def shaft(X, Y, Z):
        dx, dy = X - cx, Y - cy
        r, th = np.sqrt(dx * dx + dy * dy), np.arctan2(dy, dx)
        rr = 3.1 - 0.3 * np.clip(np.cos(12 * th), 0, 1) ** 0.7
        brk = ztop - 0.35 * np.sin(3 * th + 1) - 0.25 * np.sin(7 * th)
        return np.maximum((r - rr) * 0.8, np.maximum(Z - brk, H - 0.5 - Z))
    g = [("add", Func(shaft, (cx - 3.6, cy - 3.6, H - 0.6), (cx + 3.6, cy + 3.6, ztop + 0.8)), 0.0),
         ("add", Box((cx, cy, H + 0.5), (4.3, 4.3, 0.8), 0.15), 0.05)]
    for z, r in ((1.75, 3.55), (2.65, 3.25)):                   # torus mouldings
        fn = lambda X, Y, Z, z=H + z, r=r - 0.2: np.sqrt(np.maximum(np.sqrt((X - cx) ** 2 + (Y - cy) ** 2) - r, 0) ** 2 + (Z - z) ** 2) - 0.55  # noqa: E731
        g.append(("add", Func(fn, (cx - 4.4, cy - 4.4, H + z - 0.7), (cx + 4.4, cy + 4.4, H + z + 0.7)), 0.12))
    for az, y0 in ((62, 0), (-70, 1), (180, 0)):                # smoothed panels carrying the tally marks
        d = _dir(az, 0)
        s = np.array([-d[1], d[0], 0.0])
        c = np.array([cx, cy, H + 5.6]) + d * 2.45
        g.append(("add", Box(c, (0.85, 1.75, 1.75), 0.2, np.stack([d, s, (0, 0, 1.0)], 1)), 0.08))
        face = c + d * 0.87
        for j, x in enumerate((-1.05, -0.35, 0.35, 1.05)):
            g.append(("sub", Cone(face + s * x + (0, 0, -1.05), face + s * x + (0, 0, 1.05), pick(0.19, 0.24)), 0.03))
        if az != -70:                                           # a five; the watch is still counting on the right side
            g.append(("sub", Cone(face - s * 1.35 + (0, 0, -0.75), face + s * 1.35 + (0, 0, 0.75), pick(0.19, 0.24)), 0.03))
    # ---- iron-bound chest
    C = Local(np.array([-1.6, -6.4, H + 0.1]), rot_matrix(0, 0, -14))
    hx, hy = 3.5, 2.2
    g.append(("add", C.box((0, 0, 1.3), (hx, hy, 1.5), 0.12), 0.0))

    def lid(X, Y, Z, grow=0.0, x0=-hx, x1=hx):
        d = [X - C.c[0], Y - C.c[1], Z - C.c[2]]
        x, y, z = (sum(C.R[i, j] * d[i] for i in range(3)) for j in range(3))
        z = z - 2.75
        r = np.sqrt((y / (hy + 0.12)) ** 2 + (z / 1.75) ** 2)
        return np.maximum(np.maximum((r - 1) * 1.75 - grow, -z - 0.1), np.maximum(x0 - x, x - x1))
    q = C.p((0, 0, 2.7))
    g.append(("add", Func(lid, q - 5, q + 5), 0.02))
    for x in np.linspace(-1.5, 1.5, 3) * 1.45:                  # iron bands over lid and front
        fn = lambda X, Y, Z, x=x: lid(X, Y, Z, 0.24, x - 0.45, x + 0.45)  # noqa: E731
        g += [("add", Func(fn, q - 5, q + 5), 0.0), ("add", C.box((x, 0, 1.3), (0.45, hy + 0.24, 1.5), 0.08), 0.0)]
        for z in (0.6, 1.9):
            for sy in (-1, 1):
                g.append(("add", C.sphere((x, sy * (hy + 0.2), z), 0.26), 0.04))
    for z in (0.75, 1.7):                                       # plank seams
        for sy in (-1, 1):
            g.append(("sub", C.cone((-hx, sy * (hy + 0.05), z), (-2.75, sy * (hy + 0.05), z), 0.13), 0.02))
            for x0, x1 in ((-1.6, -0.6), (0.6, 1.6), (2.75, hx)):
                g.append(("sub", C.cone((x0, sy * (hy + 0.05), z), (x1, sy * (hy + 0.05), z), 0.13), 0.02))
    for sx in (-1, 1):                                          # drop handles and seams on the ends
        g.append(("sub", C.cone((sx * (hx + 0.05), -1.9, 2.75), (sx * (hx + 0.05), 1.9, 2.75), 0.14), 0.02))
        h = [C.p((sx * (hx + 0.12), 0.95 * math.cos(a), 2.0 - 0.8 * math.sin(a))) for a in np.linspace(0, math.pi, 9)]
        g += _chain(h, pick(0.32, 0.45), 0.03) + [("add", Sphere(q, pick(0.42, 0.52)), 0.03) for q in (h[0], h[-1])]
    # padlock with a keyhole
    g += [("add", C.box((0, -hy - 0.45, 1.75), (0.85, 0.5, 0.8), 0.2), 0.03)]
    g += _chain([C.p((0.55 * math.cos(a), -hy - 0.4, 2.5 + 0.65 * math.sin(a))) for a in np.linspace(0, math.pi, 9)], pick(0.3, 0.42), 0.03)
    g += [("sub", C.sphere((0, -hy - 0.98, 1.95), 0.24), 0.02), ("sub", C.cone((0, -hy - 0.98, 1.9), (0, -hy - 0.98, 1.4), 0.15), 0.02)]
    # chain over the lid from floor to floor
    path = []
    for t in np.linspace(0, math.pi, 13):
        path.append(C.p((2.95, -(hy + 0.35) * math.cos(t), 2.75 + 1.95 * math.sin(t))))
    path = [C.p((2.95, -hy - 0.35, z)) for z in (0.3, 1.1, 1.9)] + path + [C.p((2.95, hy + 0.35, z)) for z in (1.9, 1.1, 0.3)]
    seg = np.r_[0, np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))]
    n = int(seg[-1] / 0.95)
    pts = np.stack([np.interp(np.linspace(0, seg[-1], n), seg, np.array(path)[:, j]) for j in range(3)], 1)
    ax = C.R @ np.array([1.0, 0, 0])
    for i in range(n - 1):                                      # alternating flat and edge-on links
        t = _n(pts[i + 1] - pts[i])
        nr = np.cross(t, ax)
        m = (pts[i] + pts[i + 1]) / 2
        wide, thin = (ax, nr) if i % 2 == 0 else (nr, ax)
        g.append(("add", Ellipsoid(m, (0.52, pick(0.36, 0.5), 0.72), np.stack([wide, np.cross(t, wide), t], 1)), 0.03))
        if i % 2 == 0 and not config.FDM:
            for s in (1, -1):
                g.append(("sub", Sphere(m + thin * s * 0.36, 0.17), 0.02))
    # ---- coins, goblet, dagger
    def coin(x, y, z, rx=0.0, ry=0.0, r=0.85):
        R = rot_matrix(rx, ry, rng.uniform(0, 90))
        c = np.array([x, y, H + z])
        return [("add", Func(lambda X, Y, Z: _disc(c, R, X, Y, Z, r, pick(0.36, 0.52)), c - r - 0.3, c + r + 0.3), 0.02),
                ("sub", Func(lambda X, Y, Z: _disc(c + R[:, 2] * pick(0.4, 0.56), R, X, Y, Z, r * 0.62, 0.13), c - r - 0.4, c + r + 0.4), 0.02)]
    for x, y, z, rx, ry in ((4.4, -7.2, 0.45, 5, 0), (5.3, -6.3, 0.45, 0, 6), (4.6, -6.2, 0.95, 8, -6), (5.0, -7.0, 1.35, -6, 10),
                            (6.4, -7.4, 0.4, 0, -5), (3.4, -9.0, 0.45, 6, 3), (6.9, -5.4, 0.45, -5, 8), (-7.4, -4.6, 0.45, 4, 4),
                            (-7.9, -3.4, 0.5, -8, 10), (-6.4, -8.0, 0.4, 0, 5), (1.2, -10.2, 0.4, 5, 0)):
        g += coin(x, y, z, rx, ry)
    G = Local(np.array([8.3, -2.2, H + 1.35]), rot_matrix(0, 0, 25) @ rot_matrix(96, 0, 0), 1.0)       # goblet on its side
    g += [("add", G.ell((0, 0, 1.2), (1.5, 1.5, 1.8)), 0.05), ("sub", G.box((0, 0, 3.0), (2, 2, 0.9)), 0.05),
          ("sub", G.ell((0, 0, 2.2), (pick(0.75, 0.45), pick(0.75, 0.45), 1.1)), 0.05),
          ("add", G.cone((0, 0, -1.7), (0, 0, 0.2), 0.45), 0.2), ("add", G.sphere((0, 0, -0.8), 0.68), 0.1),
          ("add", G.ell((0, 0, -1.9), (1.25, 1.25, pick(0.5, 0.68))), 0.1)]
    K = Local(np.array([-8.4, 2.4, H + 0.62]), rot_matrix(0, 0, 74))                                   # dagger
    g += [("add", K.ell((2.4, 0, 0), (3.0, 0.8, pick(0.45, 0.6))), 0.03), ("add", K.cone((-0.3, -1.15, 0), (-0.3, 1.15, 0), 0.42), 0.03),
          ("add", K.cone((-0.3, 0, 0), (-2.1, 0, 0), 0.42), 0.03), ("add", K.sphere((-2.4, 0, 0), 0.62), 0.05)]
    for _ in range(16):                                         # chips fallen from the column
        a, r = rng.uniform(0.0, math.pi), rng.uniform(6.4, R_top - 1.1)
        s = max(rng.uniform(0.4, 0.85), pick(0.4, 0.7))
        g.append(("add", Box((r * math.cos(a), r * math.sin(a), H + 0.25), (s, s * 0.8, s * 0.75), 0.12,
                             rot_matrix(*rng.uniform(-30, 30, 2), rng.uniform(0, 90))), 0.03))
    ground = field_from_ops(g, vox(pick(0.125, 0.13)), pad=0.5)
    X, Y, Z = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Z, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.15)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return Manifold.batch_boolean([base, ground.to_manifold(), f.to_manifold(), stalks.to_manifold()], OpType.Add)


def _merge(f, ops):
    """Apply ops to f, enlarging its box first so that parts reaching outside are not clipped."""
    los, his = zip(*[p.bbox() for op, p, _k in ops if op == "add"])
    lo0, hi0 = f.lo, f.lo + f.h * (f.n - 1)
    a = np.maximum(np.ceil((lo0 - np.min(los, 0) + 0.8) / f.h).astype(int), 0)
    b = np.maximum(np.ceil((np.max(his, 0) + 0.8 - hi0) / f.h).astype(int), 0)
    f.d = np.pad(f.d, list(zip(a, b)), constant_values=float(f.d.max()))
    f.lo = f.lo - a * f.h
    f.n = np.array(f.d.shape)
    f.apply_ops(ops)
    return f


def _disc(c, R, X, Y, Z, r, hz):
    """Disc of radius r and half thickness hz, axis R[:, 2]."""
    d = [X - c[0], Y - c[1], Z - c[2]]
    x, y, z = (sum(R[i, j] * d[i] for i in range(3)) for j in range(3))
    return np.maximum(np.sqrt(x * x + y * y) - r, np.abs(z) - hz)


def measure_height(m):
    """Top of the body above the base top (eyestalks excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/spectator.py",
#  "items": [
#   {"id": "detail:spectator", "name": "Spectator", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.8, "preview": "dnd-minis/previews/detail/spectator.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["ruins", "underdark"],
#     "features": ["barbels", "central eye", "floating", "four eyestalks", "side fins", "underbite tusks"],
#     "gear": ["coins", "dagger", "goblet", "treasure chest"],
#     "pose": ["hovering over a locked chest, eyes turned to every quarter"],
#     "race": ["beholder"],
#     "role": ["guardian"],
#     "weapons": ["bite", "eye rays"]}}
#  ]}
# ///

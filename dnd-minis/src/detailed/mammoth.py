"""Mammoth (#1088), Huge in the SRD, on the 50 mm Large base like the other Huge figures: an old woolly bull that has
walked through a hunting party, trunk flung up to trumpet, one forefoot coming down through the hunters' sled and
their spears still standing in his coat.

- Body: the woolly mammoth's outline, not an elephant's: a high domed crown, a dip at the neck, a tall shoulder hump
  and a back that slopes down to low hips, on four pillar legs with broad, nailed feet. Small ears, a short tail.
- Head: long, steep face with small lidded eyes under a heavy brow; the trunk leaves it in one line, dips and rises in
  an S, ringed with wrinkles, to a two-fingered tip. The tusks sweep down, out, forward and back in, with growth rings.
- Coat: some hundreds of separate guard-hair locks. Each starts on the skin, is walked down it step by step with the
  lie of the hair, and hangs free once the body curves away under it, so belly and throat carry a ragged skirt. A
  topknot falls over the brow. Fine strands are cut over the locks on resin.
- Ground: wind-packed snow banked round the feet, the broken sled, a dropped spear, ice crystals and rocks.

Statistics: name, size and hit points (HP 126) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, frame, rot_matrix
from detailed.canine import _n, capsule_weight
from detailed.frost_giant import _crystal, _hull
from detailed.undead import Tube, tube_chunks
from detailed.young_dragon import catmull

META = {"name": "Mammoth", "diam": 50.0, "size": "L", "height": 34.0, "color": (134, 104, 78)}
TAGS = {"category": "monster", "race": "mammoth", "creature_type": "beast", "role": "trampling bull",
        "weapons": ["gore", "tusks", "trample"], "gear": [], "armor": "none",
        "features": ["woolly coat", "curved tusks", "raised trunk", "domed head", "shoulder hump", "spears in its hide",
                     "crushed sled", "snow", "ice crystals"],
        "pose": "striding and trumpeting, trunk raised, one forefoot through a hunter's sled"}
HEAD_TOP = None


def grad(f, P):
    """Outward unit normals of field f at points P."""
    e = 0.35
    g = np.stack([f.sample(P + e * a) - f.sample(P - e * a) for a in np.eye(3)], 1)
    return g / (np.linalg.norm(g, axis=1)[:, None] + 1e-9)


def seeds(f, rng, n, lo, hi, gap):
    """Points spread over the skin of f inside the box lo..hi, at least gap apart."""
    idx = np.stack(np.nonzero(np.abs(f.d) < 0.6 * f.h), 1)
    P = f.lo + f.h * idx
    P = P[((P > lo) & (P < hi)).all(1)]
    P = P[rng.permutation(len(P))[:n * 30]]
    keep = []
    for p in P:
        if not keep or np.min(np.sum((np.array(keep) - p) ** 2, 1)) > gap * gap:
            keep.append(p)
            if len(keep) >= n:
                break
    return np.array(keep)


def locks(f, P, lie, length, r, rng, floor, steps=9):
    """Guard-hair locks from the skin points P. lie(P): direction of the hair; length, r: (N,) arrays.

    Each lock is walked down the skin; it is pushed back out to its own height over the skin at every step, and once
    the skin turns under it, it hangs."""
    path = [P - 0.35 * grad(f, P)]
    Q = P.copy()
    bend = rng.normal(size=P.shape) * 0.16
    for i in range(steps):
        t = (i + 1) / steps
        N = grad(f, Q)
        d = lie(Q) + bend * (1 + t)
        into = (d * N).sum(1)
        near = f.sample(Q) < 1.2
        d = d - np.where(near & (N[:, 2] > -0.45), into, 0)[:, None] * N
        d /= np.linalg.norm(d, axis=1)[:, None] + 1e-9
        Q = Q + d * (length / steps)[:, None]
        s = f.sample(Q)
        want = r * (0.15 + 0.75 * t)
        N = grad(f, Q)
        fix = np.where(s < want, want - s, np.where((s < 1.0) & (N[:, 2] > -0.3), 0.6 * (want - s), 0))
        Q = Q + N * fix[:, None]
        path.append(Q.copy())
    path = np.stack(path, 1)
    t = np.linspace(0, 1, steps + 1)
    tip = config.fdm_pick(0.35, 0.52)
    ops = []
    for p, rr in zip(path, r):
        w = np.maximum(rr * np.interp(t, [0, 0.25, 0.6, 1], [0.8, 1.0, 0.72, 0.2]), tip)
        p = p[: max(3, int(np.argmax(np.append(p[:, 2] < floor(p), True))))]
        ops.append(("add", Tube(p, list(w[-len(p):]), exact=True), 0.10))
    return ops


def strands(f, seed, quiet):
    """Fine hair over the locks: grooves drawn out along the vertical, fading on bare skin."""
    if config.FDM:
        return
    idx = np.nonzero(np.abs(f.d) < 0.7)
    P = f.lo + f.h * np.stack(idx, 1).astype(float)
    a, b = Noise3(1.0, seed, n=96), Noise3(1.0, seed + 9, n=96)
    x, y, z = P.T
    y = y - 0.25 * z
    v = 0.17 * np.clip(1 - np.abs(a(x / 0.85, y / 0.85, z / 7.0)) / 0.4, 0, 1) + 0.03 * b(x / 0.5, y / 0.5, z / 5.0) - 0.06
    f.d[idx] += (v * (1 - 0.75 * capsule_weight(P, quiet))).astype(np.float32)


def head(L):
    """Returns (skin, details after the coat, trunk path in world space, trunk radii)."""
    M, D = [], []
    m = lambda p, k: M.append(("add", p, k))  # noqa: E731
    a = lambda p, k: D.append(("add", p, k))  # noqa: E731
    cut = lambda p, k: D.append(("sub", p, k))  # noqa: E731
    fp = config.fdm_pick
    m(L.ell((0, 0.3, 0.6), (4.3, 4.3, 4.6)), 1.5)  # skull
    m(L.ell((0, 0.9, 4.6), (3.0, 3.1, 3.4)), 1.6)  # crown
    m(L.ell((0, -2.2, -1.8), (3.1, 2.9, 4.2), rot_matrix(-10, 0, 0)), 1.4)  # face
    m(L.ell((0, 0.2, -4.2), (2.3, 2.8, 2.2)), 1.2)  # jaw
    m(L.cone((0, -1.2, -5.0), (0, -3.2, -6.4), 1.3, 0.65), 0.6)  # lower lip
    for sg in (-1, 1):
        m(L.ell((sg * 2.5, -3.1, 1.3), (1.3, 1.2, 0.95), rot_matrix(0, sg * 14, 0)), 0.7)  # brow
        m(L.cone((sg * 1.9, -2.2, -2.6), (sg * 2.7, -4.6, -5.2), 1.75, 1.55), 0.7)  # tusk sheath
        # ear: a small thick leaf lying back along the neck
        R = rot_matrix(8, sg * 16, sg * 28)
        e = np.array([sg * 5.0, 1.0, -0.2])
        a(L.ell(e, (fp(0.8, 1.0), 2.1, 3.0), R), 0.35)
        cut(L.ell(e + (sg * fp(0.9, 1.25), -0.3, 0.1), (0.62, fp(1.25, 1.1), fp(2.1, 1.8)), R), 0.25)
        e = np.array([sg * 3.05, -3.0, 0.15])
        o, tg = _n((sg * 0.75, -0.66, 0.0)), _n((sg * 0.66, 0.75, 0.0))  # out of the head, along the eye
        a(L.sphere(e, 1.0), 0.5)
        a(L.sphere(e + o * 0.42, 0.92), 0.0)
        cut(L.sphere(e + o * 1.4, 0.3), 0.04)
        for zz, rr in ((0.72, 0.3), (-0.72, 0.25)):  # upper and lower lid
            Q = [L.p(e + tg * 1.05 * math.sin(b) + o * (0.12 + 0.72 * math.cos(b)) + (0, 0, zz * math.cos(b))) for b in np.linspace(-1.5, 1.5, 11)]
            a(Tube(Q, [rr] * len(Q)), 0.06)
        W = catmull([(sg * 2.4, -3.6, -4.2), (sg * 3.7, -5.9, -7.4), (sg * 5.7, -8.2, -9.6), (sg * 7.0, -10.6, -9.6),
                     (sg * 6.6, -12.2, -7.2), (sg * 5.2, -12.4, -4.4)], 9)
        t = np.linspace(0, 1, len(W))
        r = 1.22 * (1 - t ** 2.2) + fp(0.36, 0.54) * t ** 2.2 + 0.045 * np.sin(t * 95) * (t < 0.75)
        for q in tube_chunks([L.p(p) for p in W], list(r), 12, exact=True):
            a(q, 0.06)
    T = catmull([(0, -2.6, -1.0), (0, -4.9, -3.8), (0.2, -7.4, -5.0), (0.6, -9.9, -3.0), (0.7, -10.4, 1.0), (0.4, -10.0, 4.6),
                 (0.1, -11.3, 7.4), (0, -13.0, 8.3)], 24)
    t = np.linspace(0, 1, len(T))
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(T, axis=0), axis=1))])
    r = np.interp(t, [0, 0.2, 0.5, 0.9, 1], [2.5, 2.1, 1.55, 1.02, 1.12])
    r = r + 0.05 - 0.24 * np.clip(np.sin(s * 2 * math.pi / fp(1.15, 1.5)), 0, 1) ** 4 * np.clip((t - 0.12) / 0.1, 0, 1)
    P = [L.p(p) for p in T]
    for q in tube_chunks(P, list(r), 20, exact=True):
        a(q, 0.12)
    e, d = P[-1], _n(P[-1] - P[-6])  # nostrils and the two fingers of the tip
    u, v, w = frame(d)
    up = v if v[2] > 0 else -v
    a(Cone(e + up * 0.6, e + up * 0.85 + d * 1.6, 0.62, fp(0.42, 0.55)), 0.25)
    a(Cone(e - up * 0.6, e - up * 0.7 + d * 1.2, 0.6, fp(0.42, 0.55)), 0.25)
    for sg in (-1, 1):
        cut(Ellipsoid(e + d * 1.15 + u * sg * 0.4, (0.27, 0.36, 0.75), np.column_stack([u, v, w])), 0.05)
    return M, D, P


def leg(J, r, belly, yaw):
    """Pillar leg through joints J with radii r; the last joint is the ankle over a broad nailed foot."""
    J = [np.asarray(p, float) for p in J]
    M = [("add", belly, 1.6)] + [("add", Cone(J[i], J[i + 1], r[i], r[i + 1]), 0.9) for i in range(len(J) - 1)]
    f, q = J[-1], r[-1]
    M.append(("add", Ellipsoid(f + (0, 0, -0.55), (q * 1.22, q * 1.25, 1.35)), 0.6))
    N = []
    for t in (-64, -32, 0, 32, 64):
        a = math.radians(t + yaw)
        d = np.array([math.sin(a), -math.cos(a), 0.0])
        N.append(("add", Ellipsoid(f + d * q * 1.12 + (0, 0, -0.85), (0.62, 0.55, 0.78), np.column_stack(frame(d))), 0.1))
    return M, N


def spear(tip, d, L, broken=True):
    """Hunter's spear standing in the hide at tip, shaft along d, lashed, snapped or with a butt."""
    fp = config.fdm_pick
    d = _n(d)
    u, v, _ = frame(d)
    e = tip + d * L
    r = fp(0.48, 0.56)
    ops = [("add", Cone(tip - d * 1.6, e, r, r), 0.08)]
    for s in (0.9, 1.5, 2.1):  # sinew lashing
        ops.append(("add", Cone(tip + d * s, tip + d * (s + 0.12), r + 0.2, r + 0.2), 0.04))
    if broken:
        ops.append(("add", Cone(e - d * 0.4, e + d * 1.0 + u * 0.3, r * 0.95, fp(0.32, 0.5)), 0.05))
        ops.append(("sub", Ellipsoid(e + d * 0.7 - u * 0.75, (0.6, 0.6, 1.0), np.column_stack(frame(d))), 0.05))
    return ops


def sled(c, yaw, H):
    """A small wooden sled snapped in two under the forefoot at c; the halves tip up on either side of it."""
    fp = config.fdm_pick
    ops = []
    r = fp(0.5, 0.6)
    for sg, tilt, twist, n in ((1, 20, 8, 3), (-1, 15, -10, 2)):
        R = rot_matrix(0, 0, yaw + twist) @ rot_matrix(0, -sg * tilt, 0)
        L = Local(np.array([c[0], c[1], H + 0.5]), R)
        ln = 8.6 if sg > 0 else 5.6
        for y in (-2.3, 2.3):
            W = [(sg * 0.8, y, 0.0), (sg * ln * 0.5, y, 0.05), (sg * ln * 0.85, y, 0.3)]
            if sg > 0:
                W += [(ln + 0.9, y, 1.7), (ln + 0.5, y, 3.1)]  # the curled front
            else:
                W += [(-ln, y, 0.4)]
            Q = [L.p(p) for p in catmull(W, 6)]
            ops.append(("add", Tube(Q, [r] * len(Q)), 0.08))
            for i in range(n):
                x = sg * (2.6 + i * 2.2)
                if abs(x) < ln:
                    ops.append(("add", L.cone((x, y, 0.0), (x, y, 1.25), 0.45, 0.45), 0.08))
        for i in range(n):
            x = sg * (2.6 + i * 2.2)
            ops.append(("add", L.box((x, 0.25 * (-1) ** i, 1.35), (0.85, 3.2, fp(0.38, 0.52)), 0.12, rot_matrix(0, 0, 4 * (-1) ** i)), 0.04))
            for y in (-2.3, 2.3):
                ops.append(("add", L.sphere((x, y, 1.72), fp(0.32, 0.42)), 0.04))
    return ops


def build(seed=1088):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    fp = config.fdm_pick
    h = config.vox(0.16)
    G = 0.6  # snow level over the base top
    V = lambda x, y, z: np.array([x, y, H + G + z], float)  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 38.0), h)

    # ---- body
    ops, nails = [], []
    m = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    m(Ellipsoid(V(0, 11.0, 14.6), (5.7, 5.8, 6.4)), 0)  # hips
    m(Ellipsoid(V(0, 5.0, 14.9), (6.7, 8.6, 7.0)), 2.0)  # barrel
    m(Ellipsoid(V(0, 0.2, 17.2), (6.1, 6.0, 7.2)), 2.0)  # shoulders
    m(Ellipsoid(V(0, 1.2, 21.6), (3.7, 4.8, 3.9)), 2.2)  # hump
    m(Cone(V(0, -1.0, 19.0), V(0.3, -6.0, 20.0), 5.0, 3.9), 1.6)  # neck
    SL = 2.0  # the sled lifts the left forefoot
    for J, r, belly, yaw in (
        ([V(4.0, -2.4, 13.0), V(5.0, -4.8, 8.6), V(5.3, -6.6, 5.0), V(5.4, -7.4, SL + 1.7)], [3.1, 2.7, 2.2, 2.3],
         Ellipsoid(V(4.0, -1.6, 14.0), (2.6, 3.6, 5.0), rot_matrix(-14, 0, 0)), 8),
        ([V(-4.0, 0.2, 13.0), V(-4.6, 0.6, 8.0), V(-4.6, 1.6, 4.2), V(-4.7, 1.6, 1.9)], [3.1, 2.7, 2.2, 2.35],
         Ellipsoid(V(-4.0, 0.2, 14.0), (2.6, 3.6, 5.0), rot_matrix(6, 0, 0)), -8),
        ([V(3.4, 11.6, 12.4), V(4.4, 11.0, 7.6), V(4.4, 13.6, 4.2), V(4.5, 13.4, 1.9)], [3.5, 2.8, 2.1, 2.25],
         Ellipsoid(V(3.4, 11.4, 12.8), (2.8, 4.2, 5.2), rot_matrix(8, 0, 0)), 6),
        ([V(-3.4, 9.8, 12.4), V(-4.4, 7.6, 7.6), V(-4.4, 9.0, 4.2), V(-4.5, 8.4, 1.9)], [3.5, 2.8, 2.1, 2.25],
         Ellipsoid(V(-3.4, 10.2, 12.8), (2.8, 4.2, 5.2), rot_matrix(-8, 0, 0)), -6),
    ):
        M_, N_ = leg(J, r, belly, yaw)
        ops += M_
        nails += N_
    HR = rot_matrix(-10, 0, 0) @ rot_matrix(0, 4, 10)  # chin up, turned a little to its left
    L = Local(V(0.3, -7.8, 21.0), HR, 1.0)
    M_, H_, trunk = head(L)
    tail = catmull([V(0, 15.6, 17.0), V(0.4, 17.6, 15.6), V(1.0, 18.4, 12.6), V(1.6, 18.6, 9.6)], 6)
    m(Tube(tail, list(np.linspace(1.1, 0.75, len(tail)))), 0.7)
    ops += M_
    f.apply_ops(ops)
    HEAD_TOP = float(L.p((0, 0.9, 8.3))[2] - H)

    # ---- coat: locks laid from a copy of the bare skin
    def lie(P):
        q = (P - L.c) @ L.R
        d = np.tile([0.0, 0.22, -1.0], (len(P), 1))
        back = np.clip((P[:, 2] - (H + 18)) / 4, 0, 1) * (P[:, 1] > -3)
        d[:, 1] += 0.9 * back
        d[:, 0] += 0.45 * back * np.sign(P[:, 0])
        hd = (np.linalg.norm(q, axis=1) < 8.8) & (P[:, 1] < -4)
        d[hd] = (np.stack([0.06 * q[:, 0], np.full(len(q), 0.12), np.full(len(q), -1.0)], 1) @ L.R.T)[hd]
        return d

    def hem(z):
        return lambda p: top + z + 2.0 * (p[:, 0] > 0) * (p[:, 1] < -2.5)  # clear of the nails, and of the sled

    W = fp(1.0, 1.25)
    top = H + G
    sets = [(seeds(f, rng, 330, V(-9, -5.0, 10.5), V(9, 17.5, 27), 1.35 * W), (4.0, 6.5), 0.72, hem(4.2)),  # body
            (seeds(f, rng, 120, V(-9, -5.0, 9.2), V(9, 17.0, 14.0), 1.1 * W), (5.0, 7.5), 0.75, hem(4.0)),  # skirt
            (seeds(f, rng, 150, V(-9, -11, 4.6), V(9, 18, 10.5), 1.2 * W), (2.4, 4.0), 0.62, hem(2.7))]  # legs
    P = seeds(f, rng, 260, V(-6.5, -14.0, 14.0), V(6.5, -4.0, 32.0), 1.05 * W)  # head: crown, cheeks and throat
    q = (P - L.c) @ L.R
    bare = (q[:, 1] < -1.7) & (q[:, 2] < 3.2) & (np.abs(q[:, 0]) < 4.4)
    ear = (np.abs(q[:, 0]) > 2.6) & (np.abs(q[:, 1] - 1.0) < 2.6) & (q[:, 2] > -4.0) & (q[:, 2] < 4.4)
    sets.append((P[~bare & ~ear], (2.6, 4.2), 0.55, hem(9.0)))
    coat = []
    for P, (l0, l1), r, fl in sets:
        q = (P - L.c) @ L.R  # keep the ears clear
        P = P[~((np.abs(q[:, 0]) > 2.6) & (np.abs(q[:, 1] - 1.0) < 2.4) & (np.abs(q[:, 2] - 0.8) < 3.6))]
        coat += locks(f, P, lie, rng.uniform(l0, l1, len(P)), r * W * rng.uniform(0.85, 1.15, len(P)), rng, fl)
    e = tail[-1]
    for i in range(9):  # tail tuft
        a = 2 * math.pi * i / 9
        o = np.array([math.cos(a), math.sin(a), 0])
        coat.append(("add", Tube(catmull([tail[-4] + o * 0.3, e + o * 0.75 - (0, 0, 0.8), e + o * 0.45 - (0, 0, 2.6 + 0.6 * (i % 3))], 5),
                                 list(np.interp(np.arange(11), [0, 5, 10], [0.35, 0.6, fp(0.34, 0.52)])), exact=True), 0.08))
    spear_at = [(V(1.6, 3.4, 20.5), (0.62, 0.25, 0.75), 7.6, True), (V(2.0, 9.6, 17.0), (0.85, 0.45, 0.55), 5.6, True)]
    shafts = []
    for o, d, ln, br in spear_at:
        p = f.surface_point(o, d, t_max=9.0)
        shafts += spear(p, d, ln, br)
    f.apply_ops(coat)
    quiet = [(L.p((0, -3.0, 0.4)), L.p((0, -4.6, -4.0)), 2.9)]
    strands(f, seed, quiet)
    f.apply_ops(nails + H_ + shafts)

    # ---- ground
    gnd = []
    gnd += sled(V(5.6, -7.2, 0), -28, H + G)
    nz = Noise3(1.0, seed + 3)
    crag = lambda X, Y, Z: 0.16 * nz(X * 0.8, Y * 0.8, Z * 0.8) + 0.05 * nz(X * 2.4, Y * 2.4, Z * 2.4)  # noqa: E731
    for x, y, rr, zt in ((-14.2, -6.5, 3.6, 3.4), (-17.4, -2.6, 2.4, 2.1), (13.4, 13.4, 3.0, 2.7), (-9.6, -16.6, 1.9, 1.7)):
        ns = [np.array([0, 0, 1.0]) + 0.2 * rng.normal(size=3)]
        ns += [(math.cos(a), math.sin(a), rng.uniform(0.1, 0.7)) for a in np.arange(0, 6.2, 0.9) + rng.uniform(0, 1)]
        gnd.append(("add", Displace(_hull((x, y, H), ns, [zt] + [rr * rng.uniform(0.85, 1.1) for _ in ns[1:]], rr * 2), crag, 0.25), 0.12))
    for i, (x, y, dx, dy, ln, r) in enumerate(((-14.6, 8.4, -0.18, 0.05, 9.5, 1.6), (-16.8, 5.4, -0.32, -0.15, 6.5, 1.3),
                                               (-13.6, 11.8, -0.1, 0.35, 6.0, 1.25), (-17.4, 9.2, -0.45, 0.15, 4.8, 1.1))):
        gnd.append(("add", _crystal((x, y, H + 0.3), (dx, dy, 1.0), ln, r, 0.4 + i), 0.05))
    a, b = V(-13.6, -13.4, 1.2), V(0.6, -17.6, 1.0)  # a dropped spear with a flint head
    d = _n(b - a)
    gnd.append(("add", Cone(a, b, fp(0.5, 0.58), fp(0.5, 0.58)), 0.05))
    s = np.cross(d, (0, 0, 1))
    gnd.append(("add", Ellipsoid(b + d * 1.5 + (0, 0, 0.1), (0.95, fp(0.5, 0.62), 2.1), np.column_stack([s, np.cross(d, s), d])), 0.05))
    for t in (0.4, 0.9, 1.4):
        gnd.append(("add", Cone(b - d * t, b - d * (t + 0.12), 0.72, 0.72), 0.04))
    f.apply_ops(gnd)

    n2, n3 = Noise2(7.0, seed + 5), Noise2(2.2, seed + 6)
    feet = ((-4.7, 1.6), (4.5, 13.4), (-4.5, 8.4))
    prints = [(-9.4, -10.6), (-1.6, -13.2), (12.6, 4.4), (11.0, -0.6)]  # hunters' boot prints, leaving in a hurry

    def snow(X, Y, Z):
        v = 0.30 + 0.8 * n2(X, Y) + 0.15 * n3(X, Y)
        for x, y in feet:
            v = v + 0.35 * np.exp(-((np.hypot(X - x, Y - y) - 4.2) / 1.2) ** 2)
        for x, y, r, w in ((-14, -5, 5, 0.7), (-15, 8, 5, 0.6), (13, 13, 5, 0.6), (13, -12, 4, 0.4)):
            v = v + w * np.exp(-((X - x) ** 2 + (Y - y) ** 2) / (r * r))
        q = np.clip(v, 0, 1)
        t = 0.45 + 1.15 * np.sqrt(1 - (1 - q) ** 2) * (1 + 0.12 * n3(X, Y))
        for i, (x, y) in enumerate(prints):
            c, s = math.cos(0.5 + 0.3 * i), math.sin(0.5 + 0.3 * i)
            u, w = (X - x) * c + (Y - y) * s, -(X - x) * s + (Y - y) * c
            t = t - 0.55 * np.clip((1 - np.sqrt((u / 0.8) ** 2 + (w / 1.5) ** 2)) / 0.35, 0, 1)
        r = np.sqrt(X * X + Y * Y)
        return (Z - H - t + 2.4 * np.clip((r - R_top + 3.4) / 3.0, 0, 1) ** 2) * 0.8

    f.add(Func(snow, (-R, -R, H - 0.8), (R, R, H + 2.6)), k=0.4)

    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2), f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    man = f.to_manifold()
    base, _ = textured_base(D, "rocky", seed=seed)
    parts = sorted((base + man).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only sub-millimetre crumbs may be dropped
        if q.volume() > 0.5:
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3 at {q.bounding_box()}")
    return parts[0]


def measure_height(m):
    """Top of the crown above the base top (the raised trunk is higher)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mammoth.py",
#  "items": [
#   {"id": "detail:mammoth", "name": "Mammoth", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/mammoth.jpg", "hp": 126, "armor_class": 13, "challenge": 6.0, "stat_block": "Mammoth (SRD 5.1)", "engraved": "HP 126",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["arctic", "grassland"],
#     "features": ["crushed sled", "curved tusks", "domed head", "ice crystals", "raised trunk", "shoulder hump", "snow", "spears in its hide", "woolly coat"],
#     "pose": ["striding and trumpeting, trunk raised, one forefoot through a hunter's sled"],
#     "race": ["mammoth"],
#     "role": ["trampling bull"],
#     "weapons": ["gore", "trample", "tusks"]}}
#  ]}
# ///

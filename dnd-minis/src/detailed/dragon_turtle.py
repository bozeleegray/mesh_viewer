"""Dragon Turtle, Gargantuan, on the 50 mm Large base: it surfaces under a ship and breaks its back.

The shell heaves out of the sea, front rim high and tail rim awash. The neck rears up in front of it, the beaked jaws
gape, the right forepaw presses the snapped-off bow of the ship under and the left one slaps down on the swell. The
tail breaks the surface along its left side and lifts a finned tip.

Shell: one field of scutes (5 along the back, 4 pairs beside them, a ring round the flared rim), each a low pyramid
with growth rings (resin) and a back-raked spike, parted by deep seams; barnacles near the rim. Head: a broad skull
with a hooked beak, serrated jaw edges, heavy brows, ringed horns, cheek spikes and a beard of barbels. Neck, limbs
and tail are scaled; a sail of low fins runs down the nape and the tail.

Base: the sea, with wavelets and a line of foam that follows whatever breaks the surface (`_sea` reads the outline
of the finished creature at the waterline); the bow with planking, deck, rail and bowsprit; a broken mast with its
yard and torn sail, a barrel and loose planks.

Name, size and hit points (356) are from SRD 5.2 (CC-BY-4.0). The sculpt and the scene are original.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import distance_transform_edt
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Sphere, rot_matrix, smax, smin
from detailed.canine import _n, _smoothstep, _tip
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Dragon Turtle", "diam": 50.0, "size": "L", "height": 32.0, "color": (70, 112, 104)}
TAGS = {"category": "monster", "race": "dragon turtle", "creature_type": "dragon", "role": "ship breaker",
        "weapons": ["bite", "claws", "steam breath"], "gear": ["shipwreck", "mast", "barrel"], "armor": "none",
        "features": ["spiked shell", "hooked beak", "horns", "barbels", "webbed claws", "finned tail", "scales"],
        "pose": "surfacing through a broken ship, head reared, one forepaw on the bow"}
HEAD_TOP = None
SH = np.array([14.3, 15.3, 10.8])  # radii of the shell dome


def _limb(pts, rs, n=6):
    """Seamless limb through its joints, the radius eased between them."""
    Q = spline(pts, n)
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


def _spike(a, d, back, ln, r):
    """Thick thorn from a along d, raked toward `back`."""
    q = [a - d * 0.5, a + d * ln * 0.45 + back * ln * 0.08, a + d * ln * 0.8 + back * ln * 0.35, a + d * ln + back * ln * 0.75]
    Q = spline(q, 5)
    t = np.linspace(0, 1, len(Q))
    return Tube(Q, r + (_tip(0.24) - r) * t ** 1.25, exact=True)


def _paw(wr, fwd, up, s=1.0):
    """Broad webbed forepaw: palm, four knuckled toes with webs between them and hooked claws. (body, claws)"""
    fp = config.fdm_pick
    up = _n(up)
    f = _n(np.asarray(fwd, float) - up * float(np.dot(fwd, up)))
    sd = np.cross(f, up)
    M = np.stack([sd, f, up], 1)
    c = wr + f * 1.6 * s
    body, claws, ends = [("add", Ellipsoid(c, np.array([2.3, 2.2, 1.15]) * s, M), 0.7)], [], []
    for a in (-0.72, -0.25, 0.25, 0.72):
        d = _n(f * math.cos(a) + sd * math.sin(a))
        p = c + d * 1.2 * s
        k = c + d * (3.0 - 0.5 * abs(a)) * s + up * 0.4 * s
        e = c + d * (4.4 - 0.8 * abs(a)) * s - up * 0.35 * s
        ends.append((p, k, e))
        body.append(("add", Tube(spline([p, k, e], 5), np.linspace(0.95, 0.66, 11) * s, exact=True), 0.2))
        q = [e - d * 0.2, e + d * 0.9 * s + up * 0.12, e + d * 1.6 * s - up * 0.35, e + d * 1.95 * s - up * 1.05 * s]
        claws.append(("add", Tube(spline(q, 5), np.linspace(1, 0, 16) ** 0.8 * (fp(0.6, 0.68) - _tip(0.2)) + _tip(0.2)), 0.08))
    for (p0, k0, e0), (p1, k1, e1) in zip(ends, ends[1:]):  # webs
        for t in np.linspace(0, 0.72, 5):
            a, b = k0 + (e0 - k0) * t, k1 + (e1 - k1) * t
            sag = f * -0.45 * math.sin(math.pi * 0.5) * t
            body.append(("add", Tube([a, (a + b) / 2 + sag - up * 0.15, b], [fp(0.42, 0.56)] * 3), 0.2))
    return body, claws


def _fins(path, dirs, hs, t):
    """Row of separate back-raked triangular fins; path points, unit directions, heights."""
    ops = []
    for i in range(len(path) - 1):
        T, h = _n(path[i + 1] - path[i]), hs[i]
        d = dirs[i]
        for u in np.linspace(0, 1, 5):  # a fan of rods from the root to one raked tip: a solid thin triangle
            a = path[i] + T * (u - 0.35) * 1.5 * h * 0.8 - d * 0.35
            ops.append(("add", Cone(a, path[i] + d * h + T * h * 0.95, t, max(t * 0.75, _tip(0.24))), 0.05))
    return ops


def _scales(f, seed, axis_pts, flow, lo_z):
    """Overlapping hide scales: 3-D Voronoi cells with a raised rear lip. axis_pts/flow: samples of the body lines."""
    idx = np.nonzero((np.abs(f.d) < 0.5))
    X = f.lo + f.h * np.stack(idx, 1)
    keep = X[:, 2] > lo_z
    idx, X = tuple(q[keep] for q in idx), X[keep]
    fl = flow[cKDTree(axis_pts).query(X)[1]]
    out = np.zeros(len(X))
    head = _smoothstep(24.0, 26.0, X[:, 2] - lo_z)  # finer on the head
    for sp, amp, w, salt in ((1.25, 0.16, 1 - head, 1), (0.8, 0.09, head, 2)):
        g = [np.arange(X[:, k].min() - sp, X[:, k].max() + sp, sp) for k in range(3)]
        G = np.stack(np.meshgrid(*g, indexing="ij"), -1).reshape(-1, 3)
        G += np.random.default_rng(seed + salt).uniform(-0.36, 0.36, G.shape) * sp
        d, i = cKDTree(G).query(X, k=2)
        edge = 1.0 - _smoothstep(0.0, 0.26 * sp, d[:, 1] - d[:, 0])
        lip = ((X - G[i[:, 0]]) * fl).sum(1) / sp
        out += w * (amp * edge - 0.6 * amp * lip)
    f.d[idx] += out.astype(np.float32)


def _shell(S, seed):
    """Carapace in the frame S. Returns (prim, spikes, rim samples)."""
    seeds, kinds = [], []

    def put(x, y, kind):
        z = math.sqrt(max(1 - (x / SH[0]) ** 2 - (y / SH[1]) ** 2, 0.0))
        seeds.append((x, y, z * SH[2]))
        kinds.append(kind)
    for y in (-11.6, -6.0, 0.0, 6.0, 11.6):
        put(0, y, "v")
    for y, x in ((-8.6, 7.4), (-2.9, 8.9), (3.1, 8.9), (8.8, 7.2)):
        put(x, y, "c")
        put(-x, y, "c")
    for i in range(22):
        a = 2 * math.pi * (i + 0.5) / 22
        put(0.985 * SH[0] * math.sin(a), -0.985 * SH[1] * math.cos(a), "m")
    seeds = np.asarray(seeds)
    tree = cKDTree(seeds)
    size = np.array([{"v": 3.9, "c": 4.0, "m": 2.6}[k] for k in kinds])
    dome = Ellipsoid((0, 0, 0), SH)
    rim = Ellipsoid((0, 0, -0.1), (SH[0] + 2.0, SH[1] + 1.8, 1.75))
    under = Ellipsoid((0, 0, -0.6), (SH[0] - 1.4, SH[1] - 1.4, 4.2))
    R = S.R

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - S.c[0], Y - S.c[1], Z - S.c[2])
        x, y, z = (R[0, i] * X + R[1, i] * Y + R[2, i] * Z for i in range(3))
        d = smin(smin(smax(dome(x, y, z), -z - 0.8, 0.5), rim(x, y, z), 1.6), under(x, y, z), 0.5)
        m = (np.abs(d) < 1.6) & (z > -0.9)
        q = np.stack([x[m], y[m], np.maximum(z[m], 0.0)], 1)
        q *= 1 / (np.linalg.norm(q / SH, axis=1)[:, None] + 1e-9)
        (d1, d2), i = (lambda r: (r[0].T, r[1][:, 0]))(tree.query(q, k=2))
        gap = d2 - d1
        up = _smoothstep(-0.8, 0.3, z[m])
        pyr = np.clip(1 - d1 / size[i], 0, 1)
        disp = -0.95 * pyr + 0.5 * (1 - _smoothstep(0.0, config.fdm_pick(0.75, 0.95), gap))
        ring = 0.075 * np.cos(2 * math.pi * gap / 0.95) * _smoothstep(0.6, 1.1, gap) * _smoothstep(0.75, 0.4, pyr)
        if not config.FDM:
            disp += ring
        d = np.array(d)
        d[m] += disp * up
        return d * 0.9
    e = float(max(SH) + 3.4)
    prim = Func(fn, S.c - e, S.c + e)
    prim.lo, prim.hi = S.c - (e, e, e * 0.6), S.c + (e, e, e * 0.95)
    spikes = []
    for p, k in zip(seeds, kinds):
        n = _n(p / SH ** 2)
        if k == "m":
            o = _n([p[0] / SH[0], p[1] / SH[1], 0.12])
            back = np.array([0, 1.0, 0]) * (0.7 if p[1] < 11 else 0.0)
            spikes.append(("add", _spike(S.p(p + o * 1.5 + [0, 0, 0.1]), R @ o, R @ back, 1.7, 0.95), 0.35))
        else:
            ln, r = (3.3, 1.35) if k == "v" else (2.4, 1.15)
            spikes.append(("add", _spike(S.p(p + n * 0.6), R @ n, R @ np.array([0, 1.0, -0.1]), ln, r), 0.45))
    return prim, spikes, seeds


def _head(K):
    """Skull, jaws and ornaments in the frame K (front -Y). Returns (body, crisp details)."""
    fp = config.fdm_pick
    hinge = np.array([0, 0.9, -1.2])
    Rj = rot_matrix(27, 0, 0)
    J = Local(K.p(hinge - Rj @ hinge), K.R @ Rj, K.s)
    body = [("add", K.ell((0, 0.6, 0.3), (2.45, 2.7, 1.95)), 0.8),
            ("add", K.ell((0, -2.2, 0.15), (2.0, 2.7, 1.4)), 0.9),
            ("add", K.ell((0, 1.5, -1.3), (2.0, 1.9, 1.5)), 0.8),
            ("add", J.ell((0, -1.6, -2.0), (1.85, 3.3, 0.8)), 0.5)]
    for sx in (-1, 1):
        body += [("add", K.ell((sx * 1.45, -1.0, 1.45), (0.8, 1.7, 0.55), rot_matrix(12, sx * 12, sx * 14)), 0.35),  # brow
                 ("add", K.ell((sx * 1.9, 0.4, -0.75), (0.9, 1.7, 1.2)), 0.5),  # jaw muscle
                 ("add", K.ell((sx * 0.75, -4.0, 0.75), (0.42, 0.55, 0.36)), 0.3)]
    det = []
    # beak: a horny sheath over both jaws, the upper one hooked
    det.append(("add", Tube([K.p(q) for q in spline([(0, -2.2, 1.35), (0, -3.9, 1.0), (0, -5.0, 0.1), (0, -5.25, -1.0), (0, -5.0, -1.9)], 5)],
                            np.interp(np.linspace(0, 1, 21), [0, 0.5, 0.75, 1], [0.6, 0.95, 0.75, _tip(0.25)]) * K.s, exact=True), 0.3))
    det.append(("add", Tube([J.p(q) for q in spline([(0, -2.6, -2.1), (0, -4.2, -1.9), (0, -4.9, -1.2), (0, -5.0, -0.5)], 5)],
                            np.interp(np.linspace(0, 1, 16), [0, 0.5, 1], [0.7, 0.75, _tip(0.25)]) * K.s, exact=True), 0.3))
    det.append(("sub", K.ell((0, -2.3, -1.15), (1.35, 2.3, 0.45)), 0.15))
    nt = fp(6, 4)
    for sx in (-1, 1):
        up = [(sx * 0.75, -4.4, -0.75), (sx * 1.45, -3.3, -0.85), (sx * 1.85, -1.8, -0.85), (sx * 2.0, -0.4, -0.95)]
        lo = [(sx * 0.7, -4.2, -1.55), (sx * 1.35, -3.1, -1.5), (sx * 1.7, -1.6, -1.5), (sx * 1.8, -0.2, -1.4)]
        for L, row, dz in ((K, up, -1), (J, lo, 1)):
            Q = np.array(spline(row, 6))
            det.append(("add", Tube([L.p(q) for q in Q], [fp(0.42, 0.5) * K.s] * len(Q)), 0.12))  # jaw edge
            for j in range(nt):  # serrations
                q = Q[int(round((j + 0.4) / nt * (len(Q) - 1)))]
                ln = (0.95 if j % 2 else 0.65) * (1 - 0.35 * j / nt)
                det.append(("add", L.cone(q, q + [0, 0.12, dz * (ln + 0.25)], fp(0.36, 0.42), _tip(0.2) / K.s), 0.06))
        # eye: socket, ball, slit
        e, d = np.array([sx * 1.72, -1.35, 0.55]), _n([sx, -0.42, 0.15])
        det += [("sub", K.ell(e + d * 0.35, (0.7, 0.85, 0.62)), 0.12), ("add", K.ell(e + d * 0.02, (0.56, 0.7, 0.54)), 0.03),
                ("sub", K.cone(e + d * 0.66 + [0, 0, 0.36], e + d * 0.66 - [0, 0, 0.36], 0.14), 0.03),
                ("sub", K.ell((sx * 0.8, -4.45, 0.85), (0.2, 0.3, 0.17)), 0.05)]
        # horns: a long ringed pair and a short pair below it
        Q = spline([(sx * 1.3, 1.2, 1.4), (sx * 2.3, 3.2, 2.7), (sx * 3.0, 5.2, 3.0), (sx * 3.3, 6.9, 4.2)], 7)
        r = np.interp(np.linspace(0, 1, len(Q)), [0, 0.6, 1], [0.95, 0.62, _tip(0.25)]) * K.s
        det.append(("add", Tube([K.p(q) for q in Q], r, exact=True), 0.25))
        for j in range(3, 14, 2):
            det.append(("add", Torus(K.p(Q[j]), K.R @ _n(Q[j + 1] - Q[j]), r[j], fp(0.17, 0.24)), 0.12))
        Q = spline([(sx * 1.9, 1.3, 0.3), (sx * 3.0, 2.7, 0.6), (sx * 3.7, 4.3, 1.3)], 6)
        det.append(("add", Tube([K.p(q) for q in Q], np.linspace(0.72, _tip(0.25), len(Q)) * K.s, exact=True), 0.25))
        for y, z, ln in ((0.7, -1.2, 1.7), (1.7, -1.7, 1.4)):  # cheek spikes
            det.append(("add", K.cone((sx * 2.2, y, z), (sx * (2.4 + 0.55 * ln), y + ln, z - 0.1), 0.52, _tip(0.24)), 0.2))
        # barbels hanging from the jaw
        for y, ln in ((-3.3, 1.9), (-1.6, 2.6)):
            q = [(sx * 1.0, y, -2.3), (sx * 1.25, y + 0.25, -2.3 - ln * 0.5), (sx * 1.2, y + 1.1, -2.3 - ln)]
            det.append(("add", Tube([J.p(v) for v in spline(q, 5)], np.linspace(fp(0.42, 0.52), fp(0.28, 0.44), 11) * K.s), 0.15))
    det.append(("add", Tube([J.p(q) for q in spline([(0, 0.2, -1.4), (0, -1.6, -0.95), (0, -3.2, -0.85), (0, -4.0, -0.35)], 5)],
                            np.linspace(0.75, 0.42, 16) * K.s), 0.12))  # tongue
    return body, det


def _bow(B, seed):
    """Snapped-off bow of a ship in the frame B: u = +X toward the stem, v = Y across, w = Z up; broken off at u = -5."""
    n = Noise2(1.1, seed)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - B.c[0], Y - B.c[1], Z - B.c[2])
        u, v, w = (B.R[0, i] * X + B.R[1, i] * Y + B.R[2, i] * Z for i in range(3))
        t = np.clip((u + 5) / 11.5, 0, 1)
        half = 3.1 * np.sqrt(np.clip(1 - t ** 2.6, 0, 1))
        keel, top = -3.0 + 2.6 * t ** 3, 1.3 + 1.3 * t ** 2
        q = np.clip((w - keel) / (top - keel), 0, 1)
        lap = 0.17 * (1 - np.mod(q * 5, 1.0))  # overlapping strakes
        hb = half * (0.3 + 0.7 * q ** 0.55)
        side = np.abs(v) - hb
        out = smax(smax(side - lap, keel - w, 0.2), w - top, 0.08)
        wall = config.fdm_pick(0.75, 1.15)
        well = np.maximum(side + wall, top - 0.95 - w)  # deck below the rail
        seam = 0.12 * (np.abs(np.mod(v + 0.5, 1.0) - 0.5) < 0.12) * (np.abs(side + wall) > 0.1)
        well = np.maximum(side + wall, top - 0.95 - seam - w)
        snap = -5.0 + 1.0 * n(v * 1.3, w * 1.3) + 0.9 * np.abs(np.mod(v * 0.9 + w * 0.5, 1.0) - 0.5)
        hold = smax(smax(side + 1.15, keel + 1.3 - w, 0.1), np.maximum(w - (top - 2.0), u + 2.6), 0.1)
        d = np.maximum(np.maximum(out, snap - u), u - 6.3)  # the strakes end at the stem
        return smax(smax(d, -well, 0.05), -hold, 0.05) * 0.72
    r = config.r_feature
    ops = [("add", Func(fn, B.c - 7.6, B.c + 7.6), 0.0),
           ("add", Tube([B.p(q) for q in spline([(4.0, 0, -2.1), (6.0, 0, -0.4), (6.6, 0, 1.5), (6.7, 0, 3.4)], 4)], [config.fdm_pick(0.5, 0.62)] * 13), 0.12),
           ("add", B.cone((3.6, 0, 1.9), (9.0, 0, 4.1), 0.52, config.fdm_pick(0.4, 0.52)), 0.12)]  # stem and bowsprit
    for sx in (-1, 1):
        ops.append(("add", B.cone((3.3, sx * 1.6, 2.0), (3.3, sx * 1.6, 2.9), r(0.42)), 0.08))  # bitts
    return ops


def _wreck(H, W, seed):
    """Mast, yard, torn sail, barrel and planks adrift on the left of the head."""
    fp = config.fdm_pick
    P = lambda x, y, z: np.array([x, y, W + z], float)  # noqa: E731
    a, b = P(3.2, -19.6, -0.4), P(10.4, -15.0, 7.4)
    ops = [("add", Cone(a, b, 0.68, 0.6), 0.0)]
    for dx, dy, dz in ((0.55, 0.1, 1.3), (0.1, 0.5, 1.0), (0.35, -0.3, 0.8)):  # splinters
        ops.append(("add", Cone(b - [0, 0, 0.1], b + [dx, dy, dz], fp(0.36, 0.5), _tip(0.2)), 0.05))
    m = a + (b - a) * 0.62
    yd = _n(np.array([0.55, -0.62, -0.5]))
    y0, y1 = m - yd * 2.6, m + yd * 4.2
    ops.append(("add", Cone(y0, y1, fp(0.46, 0.56), fp(0.42, 0.54)), 0.08))
    dn = np.array([0.18, 0.1, -1.0])
    th = fp(0.38, 0.55)
    for i, t in enumerate(np.linspace(0.08, 0.95, 19)):  # torn sail hanging off the yard into the water
        p = y0 + (y1 - y0) * t
        bulge = 0.5 * math.sin(3 * math.pi * t)
        s = np.array([0.7, 0.55, 0.0])
        Q = [p, p + dn * 1.8 + s * bulge, p + dn * 3.8 + s * bulge * 1.5, p + dn * 6.0 + s * bulge]
        ops.append(("add", Tube(spline(Q, 3), [th] * 10), 0.25))
    for q in (m, m + yd * 0.0 + (b - a) * 0.05):
        ops.append(("add", Torus(q, _n(b - a), 0.68, fp(0.24, 0.32)), 0.05))
    bc, bd = P(19.4, -9.6, 0.6), _n(np.array([0.75, 0.6, 0.35]))  # barrel
    M = Local(bc, np.stack([_n(np.cross([0, 0, 1.0], bd)), np.cross(bd, _n(np.cross([0, 0, 1.0], bd))), bd], 1))
    ops.append(("add", M.ell((0, 0, 0), (1.35, 1.35, 3.4)), 0.0))
    for sg in (-1, 1):
        ops.append(("sub", M.box((0, 0, sg * 2.8), (2, 2, 1.1)), 0.05))
        for z in (0.55, 1.35):
            ops.append(("add", Torus(M.p((0, 0, sg * z)), bd, 1.36 - 0.13 * z, fp(0.22, 0.3)), 0.05))
    for x, y, ang, ln, tilt in ((-19.4, -11.6, 60, 2.2, 6), (-20.6, -3.6, 78, 2.7, -8), (-19.6, 6.6, 112, 1.9, 10)):
        ops.append(("add", Box(P(x, y, 0.45), (ln, 0.75, fp(0.36, 0.55)), 0.1, rot_matrix(6, tilt, ang)), 0.1))
    return ops


def _sea(f, W, seed):
    """Water with crossing wavelets, heaped and foaming along the outline of what already breaks its surface."""
    X, Y, Z = f.grid()
    iz = int(round((W - f.lo[2]) / f.h))
    out = distance_transform_edt(f.d[:, :, iz] > 0) * f.h
    n1, n2, n3 = Noise2(7.5, seed), Noise2(2.3, seed + 1), Noise2(0.8, seed + 2)
    x, y = X[:, :, 0], Y[:, :, 0]
    w = 2.4 * n1(x, y)
    c1 = 1 - np.abs(np.sin(0.31 * x - 0.2 * y + w))
    c2 = 1 - np.abs(np.sin(0.2 * x + 0.42 * y + 0.8 * w + 1.0))
    rim = np.clip((np.sqrt(x * x + y * y) - 19.5) / 4.0, 0, 1)
    foam = np.exp(-((out - 0.85 - 0.45 * n2(x, y)) / 0.5) ** 2)
    z = W - 0.55 + (0.95 * c1 ** 2 + 0.6 * c2 ** 2 + 0.15 * n2(x, y)) * (1 - 0.5 * rim) \
        + 0.35 * np.exp(-out / 1.4) + foam * (0.3 + 0.5 * np.abs(n3(x, y))) - 0.45 * rim
    d = ((Z - z[:, :, None]) * 0.8).astype(np.float32)
    f.d = smin(f.d, d, 0.35).astype(np.float32)
    return out, z


def build(seed=1124):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    fp = config.fdm_pick
    W = H + 2.3
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_b, -R_b, H - 0.7), (R_b, R_b, H + 38.0), config.vox(fp(0.143, 0.143)))
    S = Local(P(0, 5.6, 7.0), rot_matrix(-15, 0, 0))
    K = Local(P(-1.6, -13.4, 25.6), rot_matrix(7, 0, -13), 1.28)
    # ---- neck, tail and limbs
    neck = [P(0, 0, 9.0), P(0, -8.0, 11.2), P(0.5, -12.6, 14.6), P(0.4, -12.8, 19.6), P(-0.7, -11.2, 23.6), K.p((0, 0.8, -0.2))]
    tail = [P(0, 17, 4.0), P(3.5, 21.0, 2.6), P(11.0, 19.6, 2.2), P(17.6, 13.8, 2.4), P(20.8, 6.6, 3.2), P(21.6, 1.6, 6.0), P(20.9, -0.6, 9.4)]
    NQ, TQ = np.array(spline(neck, 8)), np.array(spline(tail, 8))
    ops = [("add", _limb(neck, [5.6, 5.0, 4.1, 3.3, 2.85, 2.7], 8), 0.0), ("add", _limb(tail, [3.4, 2.9, 2.4, 2.0, 1.6, 1.15, 0.7], 8), 0.5)]
    wr = {-1: P(-10.6, -12.2, 9.4), 1: P(14.4, -11.2, 5.0)}
    limbs = {-1: [P(-7.5, -4.0, 8.5), P(-13.6, -6.4, 11.8), wr[-1]], 1: [P(7.5, -4.0, 8.5), P(14.4, -5.4, 9.2), wr[1]]}
    claws = []
    for sx in (-1, 1):
        ops += [("add", _limb(limbs[sx], [3.5, 2.7, 1.75], 8), 1.2), ("add", Sphere(limbs[sx][1] + [sx * 0.5, 0.6, 0.2], 2.6), 0.8)]
        b, c = _paw(wr[sx], np.array([0.12, -1.0, -0.5]) if sx < 0 else np.array([0.42, -1.0, -0.42]),
                    np.array([0, -0.35, 1.0]), 1.08)
        ops += b
        claws += c
        hip, knee, foot = P(sx * 9, 13.0, 4.5), P(sx * 15.0, 14.6, 3.0), P(sx * 16.6, 11.6 if sx > 0 else 16.4, 1.6)
        ops += [("add", _limb([hip, knee], [3.2, 2.5]), 1.0)]
        if sx < 0:
            ops += [("add", _limb([knee, foot], [2.4, 1.6]), 0.8)]
    hb, hd = _head(K)
    ops += hb
    f.apply_ops(ops)
    lines = [NQ, TQ] + [np.array(spline(limbs[s], 6)) for s in (-1, 1)]
    flow = np.vstack([np.gradient(q, axis=0) * (-1 if i == 0 else 1) for i, q in enumerate(lines)])
    _scales(f, seed, np.vstack(lines), flow / np.linalg.norm(flow, axis=1)[:, None], H)
    # throat scutes: broad plates across the front of the neck
    for i in range(9, 37, 3):
        t = _n(NQ[i + 1] - NQ[i - 1])
        fr = _n(np.array([-0.1, -1.0, -0.15]) - t * float(np.dot([-0.1, -1.0, -0.15], t)))
        rr = np.interp(i / 40, [0, 0.2, 0.4, 0.6, 0.8, 1], [5.6, 5.0, 4.1, 3.3, 2.85, 2.7])
        sd = np.cross(t, fr)
        f.add(Ellipsoid(NQ[i] + fr * (rr - 0.55), (rr * 0.78, 0.85, 1.3), np.stack([sd, fr, t], 1) @ rot_matrix(14, 0, 0)), k=0.12)
    for op, p, k in claws + hd:
        f.apply(p, op, k)
    # nape and tail fins
    ft = fp(0.4, 0.56)
    ii = list(range(17, 39, 4))
    nd = [_n(np.array([0, 1.0, 0.35]) - (t := _n(NQ[i + 1] - NQ[i - 1])) * float(np.dot([0, 1.0, 0.35], t))) for i in ii]
    rr = [np.interp(i / 40, [0, 0.2, 0.4, 0.6, 0.8, 1], [5.6, 5.0, 4.1, 3.3, 2.85, 2.7]) for i in ii]
    path = [NQ[i] + d * r for i, d, r in zip(ii, nd, rr)]
    fins = _fins(path[::-1], nd[::-1], [1.7, 2.0, 2.3, 2.3, 2.0, 1.6], ft)
    ii = list(range(10, 44, 4))
    td = [_n(np.array([0.1, 0.1, 1.0]) - (t := _n(TQ[i + 1] - TQ[i - 1])) * float(np.dot([0.1, 0.1, 1.0], t))) for i in ii]
    rt = [np.interp(i / 48, np.linspace(0, 1, 7), [3.4, 2.9, 2.4, 2.0, 1.6, 1.15, 0.7]) for i in ii]
    fins += _fins([TQ[i] + d * r for i, d, r in zip(ii, td, rt)], td, [1.6] * 6 + [1.4, 1.2, 1.0], ft)
    te, tt = TQ[-1], _n(TQ[-1] - TQ[-4])  # fluke: a fan of rays with a web between them
    fan = [te - tt * 1.2 + _n(tt * math.cos(a) + np.array([0, 1.0, 0.15]) * math.sin(a)) * ln
           for a, ln in zip(np.linspace(-1.0, 1.0, 15), np.interp(np.linspace(0, 6, 15), range(7), [4.4, 3.5, 4.9, 4.2, 5.3, 3.7, 4.6]))]
    fins += [("add", Tube([te - tt * 1.2, e], [fp(0.45, 0.6), fp(0.36, 0.54)]), 0.12) for e in fan]
    fins += [("add", Tube([te - tt * 1.2, e], [0.62, fp(0.42, 0.56)]), 0.1) for e in (fan[0], fan[5], fan[10], fan[14])]
    f.apply_ops(fins)
    # ---- shell
    prim, spikes, seeds = _shell(S, seed)
    f.add(prim, k=0.15)
    f.apply_ops(spikes)
    rng = np.random.default_rng(seed)
    for cx, cy, n in ((-11.5, -5.5, 6), (10.5, 7.0, 7), (-9.5, 9.0, 5), (5.0, -12.0, 4)):  # barnacle clusters
        for _ in range(fp(n, n // 2)):
            x, y = cx + rng.normal() * 1.1, cy + rng.normal() * 1.1
            nn = _n([x / SH[0] ** 2, y / SH[1] ** 2, max(1 - (x / SH[0]) ** 2 - (y / SH[1]) ** 2, 0.02) ** 0.5 / SH[2]])
            s = f.surface_point(S.p((x * 0.6, y * 0.6, 1.0)), S.R @ nn, t_max=12.0)
            if s is not None:
                w, r = S.R @ nn, rng.uniform(0.5, 0.75)
                f.add(Cone(s - w * 0.2, s + w * r * 0.8, r, r * 0.7), k=0.1)
                f.sub(Sphere(s + w * r * 1.55, r * 0.55), k=0.05)
    # ---- the ship, driven under by the right paw
    u = _n(np.array([-0.9, -0.12, 0.40]))
    v = _n(np.cross([0.0, -0.3, 1.0], u))  # heeled to show the deck
    f.apply_ops(_bow(Local(P(-7.6, -18.0, 4.0), np.stack([u, v, np.cross(u, v)], 1), 0.92), seed + 3))
    f.apply_ops(_wreck(H, W, seed))
    out, z = _sea(f, W, seed + 9)
    for _ in range(fp(34, 20)):  # spray thrown up along the waterline
        i, j = (int(rng.integers(0, n)) for n in out.shape)
        x, y = f.lo[0] + i * f.h, f.lo[1] + j * f.h
        if not 0.5 < out[i, j] < 1.6 or math.hypot(x, y) > R_top - 2:
            continue
        d = np.array([rng.normal() * 0.3, rng.normal() * 0.3, 1.0]) * rng.uniform(0.8, 1.7)
        b = np.array([x, y, z[i, j] - 0.3])
        f.add(Tube([b, b + d * 0.6, b + d], [0.8, fp(0.5, 0.65), fp(0.36, 0.56)]), k=0.35)
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    rad = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.where(np.broadcast_to(Z, f.d.shape) < W + 0.6, np.maximum(f.d, rad - (R_top - 0.2)), f.d)
    f.d = np.maximum(f.d, rad - (R_b - 0.1)).astype(np.float32)
    HEAD_TOP = float(K.p((0, 0.6, 2.25))[2] - H)
    base, _ = textured_base(D, "rocky", seed=seed)
    parts = (base + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


def measure_height(m):
    """Crown of the skull, without the horns, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dragon_turtle.py",
#  "items": [
#   {"id": "detail:dragon_turtle", "name": "Dragon Turtle", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/dragon_turtle.jpg", "hp": 356, "armor_class": 20, "challenge": 17.0, "stat_block": "Dragon Turtle (SRD 5.2)", "engraved": "HP 356",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["bludgeoning", "fire", "piercing"],
#     "environment": ["coast", "water"],
#     "features": ["barbels", "finned tail", "hooked beak", "horns", "scales", "spiked shell", "webbed claws"],
#     "gear": ["barrel", "mast", "shipwreck"],
#     "pose": ["surfacing through a broken ship, head reared, one forepaw on the bow"],
#     "race": ["dragon turtle"],
#     "resistance": ["fire"],
#     "role": ["ship breaker"],
#     "weapons": ["bite", "claws", "steam breath"]}}
#  ]}
# ///

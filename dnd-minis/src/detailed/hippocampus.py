"""Hippocampus, Large, 50 mm base: the sea-horse of Greek myth, a horse in front and a great fish behind. It
bursts up through the crest of a breaking wave with both forelegs striking, neighing, its webbed crest raised,
while its scaled tail sweeps round the base through the surf and lifts a broad forked fluke beside it.

Built here (detail pass):
- Body: one swept form from the poll to the tail tip (`Sweep`): every voxel is given its place along the spine,
  round the section and out from it, so horse and fish are a single skin with no seam. Overlapping scales grow
  out of the hide behind the shoulder and shrink with the tail; the belly carries transverse plates.
- Fins: webbed membranes on raked rays with scalloped edges. The mane crest and the tail's dorsal fin are keyed
  to the sweep; the fluke, cheek, fetlock and hip fins are cupped fans (`fan`).
- Head: open jaws with teeth and tongue, flared nostrils, lidded eyes, facial crests, cupped ears.
- Forelegs: separate shoulder, forearm and cannon masses, knees and hooves with a coronet and a flat sole.
- Sea: a swell that heaps up into a breaking wave under the chest, with a ragged lip of foam spilling off its crest.
- Props: a barnacled amphora adrift in the surf, and a rock with a starfish.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import label
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise2, Noise3, Sphere, frame, rot_matrix, smin
from detailed.canine import _n
from detailed.undead import Tube
from detailed.unicorn import _curve, _tube

META = {"name": "Hippocampus", "diam": 50.0, "size": "L", "height": 33.0, "color": (70, 120, 130)}
TAGS = {"category": "monster", "race": "hippocampus", "creature_type": "beast", "role": "steed",
        "weapons": ["hooves", "bite"], "gear": [], "armor": "none",
        "features": ["fish tail", "webbed fin crest", "scales", "waves", "forked fluke", "amphora", "starfish"],
        "pose": "rearing out of a breaking wave, forelegs striking, tail swept round the base"}
HEAD_TOP = None

# spine: x, y, z above the base top, half width, half depth, dorsal hint
SPINE = [(0.0, -9.0, 28.6, 1.45, 1.9, (0, 1, 0.9)),
         (0.0, -6.5, 26.9, 1.65, 2.4, (0, 1, 1.0)),
         (0.0, -4.2, 22.9, 2.1, 3.2, (0, 1, 0.35)),
         (0.0, -3.0, 17.6, 3.5, 4.5, (0, 1, 0.35)),
         (0.0, 0.2, 12.4, 4.1, 4.7, (0, 1, 0.7)),
         (0.6, 5.4, 7.9, 3.8, 4.0, (0, 0.8, 1)),
         (3.6, 11.8, 5.4, 3.2, 3.2, (0, 0.2, 1)),
         (9.4, 14.9, 3.9, 2.7, 2.7, (0, 0, 1)),
         (15.2, 11.6, 3.6, 2.3, 2.3, (0, 0, 1)),
         (18.0, 4.8, 4.0, 1.95, 1.95, (0, 0.1, 1)),
         (17.8, -1.6, 6.2, 1.6, 1.6, (0, 0.7, 1)),
         (16.4, -5.0, 10.0, 1.2, 1.25, (0, 1, 0.5)),
         (15.4, -6.0, 13.6, 0.85, 0.95, (0, 1, 0.2))]


def _step(e0, e1, x):
    t = np.clip((x - e0) / (e1 - e0), 0, 1)
    return t * t * (3 - 2 * t)


class Sweep:
    """The spine as a dense curve with frames; coords() maps voxels to (s, u lateral, v dorsal, w beyond the ends)."""

    def __init__(self, H):
        n = 24
        self.P = _curve([(a[0], a[1], a[2] + H) for a in SPINE], n)
        k = np.arange(len(self.P)) / n
        col = lambda j: _curve([(a[j], 0, 0) for a in SPINE], n)[:, 0]  # noqa: E731
        self.a, self.b = col(3), col(4)
        self.s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(self.P, axis=0), axis=1))])
        self.T = np.gradient(self.P, axis=0)
        self.T /= np.linalg.norm(self.T, axis=1)[:, None]
        hint = np.stack([np.interp(k, range(len(SPINE)), [a[5][j] for a in SPINE]) for j in range(3)], 1)
        D = hint - self.T * (hint * self.T).sum(1)[:, None]
        self.D = D / np.linalg.norm(D, axis=1)[:, None]
        self.U = np.cross(self.D, self.T)
        self.sigma = np.concatenate([[0], np.cumsum(np.diff(self.s) * 2 / (self.a[1:] + self.b[1:]))])
        self.knot = self.s[::n]
        self.tree = cKDTree(self.P)

    def coords(self, Q, reach):
        dist, i = self.tree.query(Q, distance_upper_bound=reach, workers=-1)
        ok = np.isfinite(dist)
        i, q = i[ok], Q[ok] - self.P[i[ok]]
        w = (q * self.T[i]).sum(1)
        s = np.clip(self.s[i] + w, 0, self.s[-1])
        over = w - (s - self.s[i])
        return ok, s, (q * self.U[i]).sum(1), (q * self.D[i]).sum(1), over


def _tri(ph):
    """1 on a ray, 0 midway between rays."""
    return np.abs(2 * (ph - np.floor(ph)) - 1)


def _edge(tri, depth):
    """Fin height factor: pointed ray tips on resin, shallow rounded ones on FDM."""
    if config.FDM:
        return 1 - 0.45 * depth * (0.5 + 0.5 * np.cos(math.pi * tri))
    return 1 - depth * (1 - tri ** 1.6)


def _scales(sig, th, n=16, pitch=0.31):
    """Relief 0..1 of overlapping scales, tips toward +sigma; n round the section, alternate rows offset."""
    k0 = np.floor(sig / pitch)
    out = np.zeros_like(sig)
    for j in range(3):
        k = k0 - j
        b = sig / pitch - k  # 0 at the root of the scale, tip at 2
        a = th * n / (2 * math.pi) + 0.5 * np.mod(k, 2)
        a = 2 * (a - np.floor(a)) - 1
        tip = 0.85 + 1.15 * np.sqrt(np.clip(1 - a * a, 0, 1))
        keel = 0.14 * np.clip(1 - np.abs(a) / 0.3, 0, 1)
        out = np.maximum(out, np.where(b < tip, 0.2 + 0.4 * b * (1 - 0.35 * a * a) + keel, 0))
    return out


def sweep_field(f, sw):
    """Write the body, its scales and the fins keyed to it into the field."""
    t_fin = config.fdm_pick(0.37, 0.6)
    k_scale = config.fdm_pick(0.34, 0.26)
    kn = sw.knot
    ax = f.axes()
    reach = 9.4
    lo, hi = sw.P.min(0) - reach, sw.P.max(0) + reach
    J = (ax[1] > lo[1]) & (ax[1] < hi[1])
    K = (ax[2] > lo[2]) & (ax[2] < hi[2])
    yy, zz = np.meshgrid(ax[1][J], ax[2][K], indexing="ij")
    jj, kk = np.meshgrid(np.nonzero(J)[0], np.nonzero(K)[0], indexing="ij")
    for i0 in range(0, len(ax[0]), 24):
        xs = ax[0][i0:i0 + 24]
        if xs[-1] < lo[0] or xs[0] > hi[0]:
            continue
        Q = np.stack([np.repeat(xs, yy.size), np.tile(yy.ravel(), len(xs)), np.tile(zz.ravel(), len(xs))], 1)
        ok, s, u, v, w = sw.coords(Q, reach)
        if not ok.any():
            continue
        a, b = np.interp(s, sw.s, sw.a), np.interp(s, sw.s, sw.b)
        k0 = np.sqrt((u / a) ** 2 + (v / b) ** 2 + (w / a) ** 2)
        k1 = np.sqrt((u / a ** 2) ** 2 + (v / b ** 2) ** 2 + (w / a ** 2) ** 2) + 1e-6
        d = k0 * (k0 - 1) / k1
        th = np.arctan2(u / a, v / b)  # 0 on the back
        near = d < 1.5
        sig = np.interp(s, sw.s, sw.sigma)
        side = np.abs(th)
        # the hide breaks up into scales behind the shoulder, sooner on the back than on the belly
        wt = _step(kn[3] + 1.0, kn[4] + 0.5, s - 1.2 * np.cos(th)) * (1 - 0.6 * _step(kn[-2], kn[-1], s))
        belly = _step(2.25, 2.4, side)
        rel = np.zeros_like(d)
        r = 0.5 * (a + b)
        ph = sig[near] / 0.27 + 0.25 * np.cos(2.2 * (math.pi - side[near]))
        plate = 0.25 + 0.6 * (ph - np.floor(ph))
        rel[near] = (1 - belly[near]) * _scales(sig[near], th[near]) + belly[near] * plate
        d = d - k_scale * wt * rel * np.clip(r / 3.0, 0.5, 1.15)
        # fins: height along the spine, on raked rays
        for s0, s1, hmax, pitch, rake, skew in ((kn[0] - 0.2, kn[3] + 0.6, 4.1, 1.75, 0.75, 0.75),
                                                (kn[6] - 1.5, kn[10] + 0.5, 2.3, 1.6, 0.9, 1.0)):
            t = np.clip((s - s0) / (s1 - s0), 0, 1)
            e = v - 0.9 * b
            ph = (s - rake * np.maximum(e, 0)) / pitch
            tri = _tri(ph)
            hgt = hmax * np.sin(math.pi * t ** skew) ** 0.65 * _edge(tri, 0.28)
            ray = np.exp(-(((1 - tri) * pitch / 2) / 0.24) ** 2)
            th_ = t_fin + 0.2 * np.clip(1 - e / 2.0, 0, 1) + 0.17 * ray
            fin = np.maximum(np.maximum(np.abs(u) - th_, (e - hgt) * 0.8), np.maximum(-v, np.abs(w) - 0.3))
            fin = np.where((t > 0) & (t < 1), fin, 9.0)
            d = smin(d, fin, 0.3)
        ii = np.repeat(np.arange(i0, i0 + len(xs)), yy.size)[ok]
        jo, ko = np.tile(jj.ravel(), len(xs))[ok], np.tile(kk.ravel(), len(xs))[ok]
        f.d[ii, jo, ko] = np.minimum(f.d[ii, jo, ko], d)


def fan(c, axis, nrm, L, spread, rays, cup=0.0, fork=0.0, root=0.5):
    """Webbed fan fin: apex c, opening along axis to +-spread (rad); fork > 0 shortens the middle."""
    c = np.asarray(c, float)
    ax = _n(np.asarray(axis, float))
    nn = np.asarray(nrm, float)
    nn = _n(nn - ax * (nn @ ax))
    sd = np.cross(nn, ax)
    t = config.fdm_pick(0.38, 0.6)
    rays = config.fdm_pick(rays, 3 + (rays - 1) // 2)

    def fn(X, Y, Z):
        q = [X - c[0], Y - c[1], Z - c[2]]
        p, o, m = (q[0] * e[0] + q[1] * e[1] + q[2] * e[2] for e in (ax, sd, nn))
        r = np.sqrt(p * p + o * o) + 1e-6
        phi = np.arctan2(o, p)
        x = np.clip(phi / spread, -1, 1)
        tri = _tri((x + 1) * (rays - 1) / 2)
        out = L * (1 - fork * (1 - np.abs(x) ** 1.3)) * _edge(tri, 0.2)
        dr = (1 - tri) * spread / (rays - 1) * r
        th = t + root * np.clip(1 - r / (0.45 * L), 0, 1) + config.fdm_pick(0.18, 0.12) * np.exp(-(dr / 0.24) ** 2)
        edge = (np.abs(phi) - spread) * np.minimum(r, 2.0) - 0.25
        return np.maximum(np.maximum(np.abs(m - cup * r * r / L) - th, (r - out) * 0.85), edge) * 0.85
    e = L + abs(cup) * L * 0.3 + 0.6
    return Func(fn, c - e, c + e)


def head_ops(poll, R, s):
    """Neighing horse head; local x left, y forward along the face, z up from the face."""
    rf = config.r_feature
    T = lambda x, y, z: poll + R @ np.array([x, y, z], float) * s  # noqa: E731
    E = lambda q, r, M=np.eye(3): Ellipsoid(T(*q), np.array(r, float) * s, R @ M)  # noqa: E731
    C = lambda a, b, r0, r1: Cone(T(*a), T(*b), r0 * s, r1 * s)  # noqa: E731
    ops = [("add", E((0, 0.8, 0.1), (1.4, 1.8, 1.45)), 0.8),
           ("add", C((0, 1.6, 0.45), (0, 6.0, 0.1), 1.1, 0.8), 0.5),
           ("add", C((0, 2.4, -0.3), (0, 6.3, -0.3), 1.05, 0.85), 0.4),
           ("add", E((0, 6.8, -0.15), (1.0, 1.05, 0.98)), 0.4),
           ("add", C((0, 1.6, -1.6), (0, 5.8, -3.1), 0.95, 0.6), 0.5),
           ("add", E((0, 5.9, -3.15), (0.78, 0.85, 0.62)), 0.25)]
    for x in (-1, 1):
        ops += [("add", E((x * 0.72, 1.8, -0.95), (0.72, 1.6, 1.45), rot_matrix(-18, 0, 0)), 0.3),  # cheek
                ("add", C((x * 0.92, 2.9, -0.15), (x * 0.72, 4.9, -0.2), 0.24, 0.16), 0.25),  # facial crest
                ("add", E((x * 0.98, 2.2, 0.55), (0.45, 0.8, 0.6)), 0.3),  # orbit
                ("sub", E((x * 1.45, 2.35, 0.5), (0.3, 0.6, 0.42)), 0.1),
                ("add", Sphere(T(x * 1.16, 2.35, 0.5), 0.4 * s), 0.03),
                ("add", Tube([T(x * 1.12, 1.6, 0.6), T(x * 1.42, 2.1, 0.95), T(x * 1.38, 2.6, 0.92), T(x * 1.1, 3.1, 0.55)],
                             [rf(0.24)] * 4), 0.1),  # upper lid
                ("add", E((x * 0.62, 7.35, 0.25), (0.42, 0.6, 0.52)), 0.2),  # nostril
                ("sub", E((x * 0.92, 7.6, 0.28), (0.32, 0.34, 0.3)), 0.08)]
        # ear: leaf, cupped forward and out
        M = R @ rot_matrix(28, x * 20, -x * 25)
        ec = T(x * 0.8, -0.1, 2.35)
        t = config.fdm_pick(0.42, 0.62)
        ops += [("add", Ellipsoid(ec, np.array([0.62, t, 1.6]) * s, M), 0.25),
                ("sub", Ellipsoid(ec + M @ np.array([0, t * 1.05, 0.15]) * s, np.array([0.36, t * 0.7, 1.0]) * s, M), 0.08)]
    w = config.fdm_pick(0.0, 0.06)
    ops += [("add", Tube([T(0, 3.2, -2.0), T(0, 4.8, -2.15), T(0, 6.0, -2.35)], [0.55 * s, 0.5 * s, 0.38 * s]), 0.1),  # tongue
            ("add", Box(T(0, 7.15, -1.0), np.array([0.52 + w, 0.32 + w, 0.36]) * s, 0.1, R), 0.05),  # incisors
            ("add", Box(T(0, 6.45, -2.72), np.array([0.44 + w, 0.28 + w, 0.36]) * s, 0.1, R), 0.05)]
    for x in (-0.25, 0.0, 0.25):
        ops.append(("sub", Box(T(x, 7.6, -1.15), np.array([0.05, 0.3, 0.25]) * s, 0.0, R), 0.02))
    return ops, T


def leg_ops(el, kn, fl, ho, sx):
    """Foreleg from the elbow; hoof tip at ho."""
    el, kn, fl, ho = (np.asarray(q, float) for q in (el, kn, fl, ho))
    fa, ca = _n(kn - el), _n(fl - kn)
    M = lambda d: np.stack(frame(d), 1)  # noqa: E731
    ax = _n(ho - fl)
    side = np.array([1.0, 0, 0])
    front = _n(np.cross(side, ax))
    if front @ (kn - el) < 0 and front @ (el - fl) > 0:
        front = -front
    MH = np.stack([_n(np.cross(front, ax)), front, ax], 1)
    ops = [("add", Cone(el, kn, 1.5, 0.95), 0.8),
           ("add", Ellipsoid(el + fa * 1.9 + np.array([sx * 0.35, 0, 0.2]), (1.35, 1.5, 2.8), M(fa)), 0.7),
           ("add", Ellipsoid(kn, (0.98, 1.05, 1.15), M(fa + ca)), 0.25),
           ("add", Cone(kn, fl, 0.76, 0.66), 0.3),
           ("add", Tube([kn + ca * 0.9 - front * 0.45, fl - ca * 0.4 - front * 0.45], [0.42, 0.45]), 0.2),  # tendon
           ("add", Ellipsoid(fl, (0.86, 0.92, 0.9), M(ca)), 0.25),
           ("add", Cone(fl, ho - ax * 1.3, 0.7, 0.72), 0.25),
           ("add", Ellipsoid(ho - ax * 1.35, (0.98, 1.02, 0.34), MH), 0.12),  # coronet
           ("add", Cone(ho - ax * 1.2, ho + ax * 0.5, 0.88, 1.28), 0.08),
           ("sub", Box(ho + ax * 2.0, (3, 3, 2.0), 0, MH), 0.08),
           ("sub", Sphere(ho + ax * 0.55, 0.75), 0.1)]
    back = -front
    ops.append(("add", fan(fl + back * 0.3, _n(back * 1.0 - ca * 0.35), side, 3.0, 0.75, 5, cup=0.12 * sx, root=0.35), 0.2))
    return ops


def sea_height(H, seed):
    """Sea surface z(x, y): a swell that heaps into a wave breaking forward under the chest."""
    n1, n2, n3 = Noise2(5.0, seed), Noise2(1.6, seed + 1), Noise2(3.0, seed + 2)

    def z(X, Y):
        X, Y = np.broadcast_arrays(np.asarray(X, float), np.asarray(Y, float))
        r = np.sqrt(X ** 2 + Y ** 2)
        warp = 1.3 * n3(X, Y)
        y0 = -3.6 + 0.045 * X ** 2 + 0.5 * n1(X, Y)  # crest line, horns trailing back
        e = Y - y0
        prof = np.where(e < 0, np.exp(-(e / 2.0) ** 2), np.exp(-(e / 6.5) ** 2))
        wave = 4.6 * prof * np.exp(-(X / 10.5) ** 2)
        streak = 0.2 * np.sin(2.6 * X + 1.6 * warp + 0.25 * Y) * np.clip(wave / 2.0, 0, 1)
        calm = 1 - 0.75 * _step(16.0, 23.0, r)
        chop = 0.42 * np.sin(0.62 * Y + 0.28 * X + warp) + 0.2 * np.sin(1.35 * Y - 0.7 * X + 1.5 * warp)
        sharp = -0.3 * np.abs(n2(X, Y)) + 0.1
        rim = 1.2 * _step(18.5, 23.8, r)
        return H + 1.75 + wave + streak + (chop + sharp) * calm - rim
    return z


def sea_ops(H, sea, sw, rng):
    """Foam: lips and fingers along the crest, collars where the body breaks the surface, drops."""
    ops = []
    rf = config.r_feature
    at = lambda x, y, dz=0.0: np.array([x, y, float(sea(x, y)) + dz])  # noqa: E731
    lip = []
    for x in np.linspace(-12.5, 12.5, 26):  # the curling lip, one ragged roll along the crest
        k = math.exp(-(x / 9.0) ** 2)
        lip.append(at(x, -4.1 + 0.045 * x * x - 1.0 * k + rng.normal() * 0.18, 0) * (1, 1, 0)
                   + (0, 0, float(sea(x, -3.4 + 0.045 * x * x)) + 0.1 * rng.normal() - 0.15 + 0.35 * k))
    L = _curve(lip, 3)
    q = np.linspace(-1, 1, len(L))
    ops.append(("add", Tube(L, 0.55 + 0.65 * np.exp(-(q / 0.6) ** 2) + 0.1 * np.sin(23 * q)), 0.9))
    for i in range(len(lip)):  # short tongues of foam spilling off it, uneven in width and reach
        x = -12.5 + i
        k = math.exp(-(x / 9.0) ** 2)
        w = rng.uniform(0.45, 0.95)
        a = lip[i] + (rng.normal() * 0.25, -0.3, 0.15)
        b = a + (rng.normal() * 0.35, -(0.6 + 1.0 * k) * rng.uniform(0.6, 1.3), -0.35)
        c = b + (rng.normal() * 0.2, -0.25, -rng.uniform(0.3, 1.2) * (0.5 + k))
        ops.append(("add", _tube([a, b, c], w, max(0.55 * w, rf(0.36)), 4), 0.45))
    # collars along the submerged tail, both sides of the waterline
    for k in range(6 * 24, len(sw.P) - 30, 9):
        for sg in (-1, 1):
            P, r = sw.P[k], sw.a[k]
            q = P + sw.U[k] * sg * r * 0.98
            z = float(sea(q[0], q[1]))
            hgt = abs(z - P[2])
            if hgt > r or math.hypot(q[0], q[1]) > 21.6:
                continue
            q = P + _n(sw.U[k] * (1, 1, 0)) * sg * (math.sqrt(r * r - hgt * hgt) + 0.25)
            R = rng.uniform(0.5, 0.85)
            ops.append(("add", Ellipsoid((q[0], q[1], z + 0.05), (R * 1.25, R, R * 0.75), rot_matrix(0, 0, rng.uniform(0, 180))), 0.35))
    # burst of water where the fluke lifts out
    k = int(np.argmin(np.abs(sw.P[:, 2] - sw.b * 0.6 - np.array([float(sea(*p[:2])) for p in sw.P]) - 0.0)[9 * 24:])) + 9 * 24
    c = sw.P[k]
    for j in range(9):
        t = 2 * math.pi * j / 9 + rng.uniform(-0.2, 0.2)
        o = np.array([math.cos(t), math.sin(t), 0])
        b = c + o * 1.75
        if math.hypot(b[0], b[1]) > 21.4:
            continue
        b[2] = float(sea(b[0], b[1])) - 0.2
        L = rng.uniform(1.1, 2.3)
        ops.append(("add", _tube([b, b + o * 0.3 + (0, 0, L * 0.6), b + o * 0.9 + (0, 0, L), b + o * 1.4 + (0, 0, L * 0.85)], 0.8, rf(0.38), 4), 0.4))
    return ops


def prop_ops(H, sea, seed):
    """A barnacled amphora adrift, and a rock with a starfish."""
    rf = config.r_feature
    ops = []
    c = np.array([-12.4, -12.0, H + 2.7])
    d = _n(np.array([-0.62, 0.55, 0.62]))  # neck of the jar
    e1, e2, _ = frame(d)
    prof_h = np.array([-4.6, -4.0, -2.4, 0.0, 1.6, 2.5, 3.1, 4.6, 4.8, 5.3, 5.45])
    prof_r = np.array([0.45, 0.8, 1.9, 2.7, 2.45, 1.55, 1.0, 0.95, 1.35, 1.35, 1.2])

    def jar(X, Y, Z):
        q = [X - c[0], Y - c[1], Z - c[2]]
        h, a, b = (q[0] * e[0] + q[1] * e[1] + q[2] * e[2] for e in (d, e1, e2))
        r = np.sqrt(a * a + b * b)
        R = np.interp(h, prof_h, prof_r)
        for g in (1.25, 0.75, -0.75, -1.25):  # painted bands, incised
            R = R - 0.13 * np.exp(-((h - g) / 0.13) ** 2)
        th = np.arctan2(b, a)
        zig = np.abs(h - 0.32 * (2 * np.abs(2 * ((th * 9 / (2 * math.pi)) % 1) - 1) - 1))
        R = R - 0.14 * np.clip(1 - zig / 0.17, 0, 1) * (np.abs(h) < 0.62)
        return np.maximum((r - R) * 0.7, np.maximum(h - 5.45, -4.7 - h))
    ops.append(("add", Func(jar, c - 6.0, c + 6.0), 0.1))
    ops.append(("sub", Cone(c + d * 4.0, c + d * 6.2, config.fdm_pick(0.6, 0.4), config.fdm_pick(0.85, 0.65)), 0.05))
    for sg in (-1, 1):
        o = e1 * sg
        ops.append(("add", _tube([c + d * 4.3 + o * 0.8, c + d * 4.5 + o * 1.9, c + d * 3.4 + o * 2.3, c + d * 1.7 + o * 2.1],
                                 config.fdm_pick(0.36, 0.58), config.fdm_pick(0.36, 0.58), 5), 0.1))
    for a, h, r in ((1.9, 1.8, 0.55), (2.5, 1.1, 0.7), (2.2, -1.7, 0.6), (3.0, 1.9, 0.5), (1.3, -0.3, 0.5)):
        n = e1 * math.cos(a) + e2 * math.sin(a)
        q = c + d * h + n * np.interp(h, prof_h, prof_r)
        ops += [("add", Cone(q - n * 0.2, q + n * 0.42, r, r * 0.62), 0.05), ("sub", Sphere(q + n * config.fdm_pick(0.62, 0.72), r * config.fdm_pick(0.45, 0.4)), 0.03)]
    # rock
    nz = Noise3(1.7, seed + 9)
    k = np.array([-15.2, 6.4, H + 1.9])
    rot = rot_matrix(12, -10, 25)

    def rock(X, Y, Z):
        q = [X - k[0], Y - k[1], Z - k[2]]
        L = [q[0] * rot[0, i] + q[1] * rot[1, i] + q[2] * rot[2, i] for i in range(3)]
        dd = None
        for n_, o in (((1, .2, .3), 3.5), ((-1, .1, .5), 3.2), ((.2, 1, .4), 3.6), ((-.1, -1, .5), 3.3), ((.1, -.1, 1), 2.5),
                      ((.8, .7, .8), 3.5), ((-.7, .8, .7), 3.3), ((.7, -.8, .7), 3.2), ((-.8, -.7, .8), 3.1)):
            n_ = _n(np.array(n_, float))
            v = L[0] * n_[0] + L[1] * n_[1] + L[2] * n_[2] - o
            dd = v if dd is None else np.maximum(dd, v)
        return (dd + 0.3 * nz(X, Y, Z)) * 0.8
    ops.append(("add", Func(rock, k - 5.0, k + 5.0), 0.15))
    n = _n(rot @ np.array([0.1, -0.1, 1.0]))
    q = k + n * 2.45
    u, v, _ = frame(n)
    for j in range(5):  # starfish, one arm curled
        a = 2 * math.pi * j / 5 + 0.3
        o, p = u * math.cos(a) + v * math.sin(a), -u * math.sin(a) + v * math.cos(a)
        ops.append(("add", _tube([q + n * 0.1, q + o * 1.1 + n * 0.1, q + o * 2.1 + p * 0.45 - n * 0.2], 0.62, rf(0.34), 4), 0.12))
        for m in (0.5, 1.0, 1.5):
            ops.append(("add", Sphere(q + o * m + n * (0.62 - 0.16 * m), 0.17), 0.04))
    return ops


def build(seed=6161):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.125, 0.128))
    rng = np.random.default_rng(seed)
    f = Field((-R_top, -R_top, H - 0.7), (R_top + 0.4, R_top, H + 36.0), h)
    sw = Sweep(H)
    sweep_field(f, sw)
    W = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    ops = []
    # ---- shoulder, breast and neck muscles
    ops += [("add", Ellipsoid(W(0, -6.2, 15.6), (2.6, 2.0, 3.2), rot_matrix(-25, 0, 0)), 1.2)]
    for x in (-1, 1):
        up = 1.0 if x > 0 else 0.0
        ops += [("add", Ellipsoid(W(x * 2.75, -2.9, 16.6), (1.35, 2.2, 4.2), rot_matrix(30, 0, 0)), 0.8),  # shoulder blade
                ("add", Ellipsoid(W(x * 1.35, -7.0, 15.4), (1.5, 1.6, 2.4), rot_matrix(-15, 0, x * 12)), 0.5),  # breast
                ("add", Ellipsoid(W(x * 2.9, -4.6, 13.9 + 0.4 * up), (1.4, 2.2, 1.9), rot_matrix(20, 0, 0)), 0.6),  # upper arm
                ("add", _tube([W(x * 0.7, -8.0, 25.8), W(x * 1.65, -7.0, 21.4), W(x * 1.7, -6.6, 17.4)], 0.55, 0.8), 0.7)]  # neck strap
    # ---- forelegs: left striking high, right folded
    ops += leg_ops(W(3.1, -6.4, 13.8), W(3.3, -12.4, 16.0), W(3.3, -15.7, 12.4), W(3.3, -16.9, 9.9), 1)
    ops += leg_ops(W(-3.1, -6.2, 13.2), W(-3.4, -11.9, 12.4), W(-3.3, -11.8, 7.6), W(-3.3, -10.4, 5.4), -1)
    # ---- head, turned a little to its right
    poll = W(0, -9.3, 28.7)
    yaw, pitch = math.radians(-14), math.radians(-30)
    fy = np.array([math.sin(yaw) * math.cos(pitch), -math.cos(yaw) * math.cos(pitch), math.sin(pitch)])
    lx = _n(np.cross(fy, (0, 0, 1.0)))
    lx = lx if lx[0] > 0 else -lx
    uz = np.cross(lx, fy)
    if uz[2] < 0:
        uz = -uz
    hR = np.stack([lx, fy, uz], 1)
    hops, T = head_ops(poll, hR, 1.2)
    ops += hops
    for x in (-1, 1):
        ops.append(("add", fan(T(x * 1.15, 0.7, -0.9), hR @ np.array([x * 0.75, -1.0, 0.05]), hR @ np.array([x * 1.0, 0.75, 0.0]), 3.5, 0.8, 5, cup=0.1, root=0.4), 0.2))
    # ---- hip fins and fluke
    i = int(4.75 * 24)
    for x in (-1, 1):
        n_out = _n(sw.U[i] * (1 if sw.U[i][0] * x > 0 else -1) - sw.D[i] * 0.25)
        c = sw.P[i] + n_out * (sw.a[i] - 0.3)
        ops.append(("add", fan(c, _n(n_out * 0.75 + sw.T[i] * 0.6 + (0, 0, 0.75)), _n(np.cross(n_out, sw.T[i]) * 0.5 + n_out - sw.T[i] * 0.4), 5.2, 0.62, 6, cup=0.12, root=0.6), 0.35))
    tp, tt = sw.P[-1], sw.T[-1]
    ops.append(("add", fan(tp - tt * 1.0, _n(tt + (-0.05, 0, 0.3)), (-0.5, -0.86, 0.1), 8.6, 1.02, 11, cup=0.12, fork=0.45, root=0.6), 0.4))
    # ---- sea and props
    sea = sea_height(H, seed)
    X, Y, _ = f.grid()
    zs = sea(X[:, :, 0], Y[:, :, 0]).astype(np.float32)
    pops = prop_ops(H, sea, seed)
    f.apply_ops(ops)
    f.apply_ops(pops)
    Z = f.axes()[2]
    for k, z in enumerate(Z):
        f.d[:, :, k] = smin(f.d[:, :, k], (z - zs) * 0.75, 0.25)
    f.apply_ops(sea_ops(H, sea, sw, rng))
    rr = np.sqrt(X ** 2 + Y ** 2)[:, :, 0]
    for k, z in enumerate(Z):
        lim = rr - (R_top - 0.25)
        f.d[:, :, k] = np.maximum(np.maximum(f.d[:, :, k], (H - 0.6) - z), lim)
    f.d[f.d == 0] = 1e-4
    air, n_air = label(f.d >= 0)  # fill the specks of air sealed in where foam, scales and body meet
    if n_air > 1:
        f.d[(air > 0) & (air != air[0, 0, -1])] = -0.02
    HEAD_TOP = float(T(0, 0.5, 1.5)[2] - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-6:])
        m = max(parts, key=lambda q: q.volume())
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the poll above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hippocampus.py",
#  "items": [
#   {"id": "detail:hippocampus", "name": "Hippocampus", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/hippocampus.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "environment": ["water"],
#     "features": ["amphora", "fish tail", "forked fluke", "scales", "starfish", "waves", "webbed fin crest"],
#     "origin": ["greek", "roman"],
#     "pose": ["rearing out of a breaking wave, forelegs striking, tail swept round the base"],
#     "race": ["hippocampus"],
#     "role": ["steed"],
#     "weapons": ["bite", "hooves"]}}
#  ]}
# ///

"""Purple Worm, Gargantuan in the SRD, on the 50 mm Large base like the other Huge and larger figures: a
tunnelling giant erupting through the floor of an abandoned mine, its head arched over the prey below.

Built here:
- Body: one swept tube with relief in body coordinates (arc length, angle round the body): overlapping ring
  segments, thick armour bands over the back, soft doubled wrinkles on the belly, a row of breathing pores along
  each flank and a keel of blunt knobs down the spine.
- Head: eyeless; a collar of backswept digging spikes, then three armoured jaw lobes opening round a throat
  ringed with inward-pointing teeth.
- A loop of the body arching back out of the ground behind, and the tail rising beside it with a venom bulb
  and a hooked stinger.
- Mine floor: heaved slabs and rubble round each breach, a broken track (rails and sleepers) snapped upward by
  the eruption, a dropped pickaxe and a few crystals.

Statistics: name, size and hit points (HP 247) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is
an original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, frame, rot_matrix, smax
from detailed.canine import _n
from detailed.undead import tube_chunks
from detailed.young_dragon import arclen, catmull

META = {"name": "Purple Worm", "diam": 50.0, "size": "L", "height": 44.0, "color": (124, 88, 142)}
TAGS = {"category": "monster", "race": "purple worm", "creature_type": "monstrosity", "role": "burrowing devourer",
        "weapons": ["bite", "tail stinger"], "gear": ["mine track", "pickaxe"], "armor": "none",
        "features": ["segmented body", "three-lobed jaws", "rings of teeth", "collar spikes", "venom stinger",
                     "eyeless"],
        "pose": "erupting through a mine floor, jaws spread over its prey"}
HEAD_TOP = None
LOBES = np.radians([90.0, 210.0, 330.0])  # jaw lobes round the head axis: one on top, two below


class Sweep:
    """A spline body: points, radii, arc length and a frame (tangent T, dorsal D, side S) at each point."""

    def __init__(self, ctrl, radii, dorsal, n=12):
        self.P = catmull(ctrl, n)
        self.s = arclen(self.P)
        u = np.linspace(0, len(ctrl) - 1, len(self.P))
        self.r = np.interp(u, np.arange(len(ctrl)), radii)
        T = np.gradient(self.P, axis=0)
        self.T = T / np.linalg.norm(T, axis=1)[:, None]
        hint = np.array([np.interp(u, np.arange(len(ctrl)), np.asarray(dorsal, float)[:, k]) for k in range(3)]).T
        D = hint - self.T * (hint * self.T).sum(1)[:, None]
        self.D = D / np.linalg.norm(D, axis=1)[:, None]
        self.S = np.cross(self.D, self.T)
        self.L = self.s[-1]

    def at(self, s):
        return tuple(np.array([np.interp(s, self.s, A[:, k]) for k in range(3)]) for A in (self.P, self.T, self.D, self.S)) \
            + (float(np.interp(s, self.s, self.r)),)

    def rings(self, pitch):
        """Arc lengths of the segment joints: each segment is `pitch` body radii long."""
        out, s = [0.0], 0.0
        while s < self.L:
            s += max(pitch * float(np.interp(s, self.s, self.r)), 1.3)
            out.append(s)
        return np.array(out)


def relief(f, sw, joints, seed, fade=None):
    """Displace the skin of field f near sweep sw: ring segments, dorsal bands, belly wrinkles and pores."""
    fdm = config.FDM
    near = np.nonzero(np.abs(f.d) < 1.6)
    ax = f.axes()
    X = np.stack([ax[k][near[k]] for k in range(3)], 1)
    fine = np.linspace(0, sw.L, int(sw.L / 0.1) + 2)
    C = np.stack([np.interp(fine, sw.s, sw.P[:, k]) for k in range(3)], 1)
    dist, i = cKDTree(C).query(X, workers=-1)
    s = fine[i]
    rr = np.interp(s, sw.s, sw.r)
    T, D, S = (np.stack([np.interp(s, sw.s, A[:, k]) for k in range(3)], 1) for A in (sw.T, sw.D, sw.S))
    v = X - C[i]
    s = np.clip(s + (v * T).sum(1), 0, sw.L)
    a = np.arctan2((v * S).sum(1), (v * D).sum(1))  # 0 on the spine, +-pi on the belly
    j = np.clip(np.searchsorted(joints, s, side="right") - 1, 0, len(joints) - 2)
    ln = joints[j + 1] - joints[j]
    u = (s - joints[j]) / ln
    back = 1.0 / (1.0 + np.exp((np.abs(a) - 1.75) / 0.09))  # armour bands over the back and flanks
    amp = np.clip(rr / 5.5, 0.35, 1.0)
    # every segment swells toward its rear edge, then drops into the joint in front of the next one
    band = 0.75 * np.clip(u / 0.78, 0, 1) ** 0.7 * np.clip((1.0 - u) / 0.14, 0, 1) ** 0.6
    groove = np.exp(-((np.minimum(u, 1 - u) * ln) / 0.32) ** 2)
    belly = 0.24 * np.abs(np.sin(2 * math.pi * u)) ** 0.7 - 0.1
    if fdm:  # rounder rear lips: a sharp step leaves thin ridges where the rings crowd on an inner bend
        band *= 0.8
    disp = amp * (back * band + (1 - back) * belly - 0.22 * groove)
    n1, n2 = Noise3(2.6, seed), Noise3(0.75, seed + 1)
    disp += amp * (0.16 * n1(*X.T) + (0.05 if fdm else 0.09) * n2(*X.T))
    # growth lines along the plates: shallow and resin only
    if not fdm:
        disp += -0.07 * amp * back * np.clip(np.cos(a * 26 + 3 * n1(*X.T)), 0, 1) ** 6 * np.clip(u * 3, 0, 1)
    # breathing pore on each flank: raised rim round a pit
    q = np.sqrt((rr * (np.abs(a) - 1.98)) ** 2 + ((u - 0.5) * ln) ** 2)
    pr = 0.55 * amp + 0.12
    disp += amp * np.where((rr > config.fdm_pick(2.2, 4.8)) & (s > config.fdm_pick(0.0, 22.0)), 0.38 * np.exp(-((q - pr) / 0.22) ** 2) - 0.35 * np.exp(-(q / (0.6 * pr)) ** 2), 0)
    w = np.clip((1.6 - np.abs(dist - rr)) / 0.6, 0, 1)
    if fade is not None:
        w = w * np.clip((s - fade[0]) / (fade[1] - fade[0]), 0, 1)
    f.d[near] -= (disp * w).astype(np.float32)


def spike(base, d, length, r0, r1, bend=None):
    """A slightly curved horn as cone primitives, bending toward `bend`."""
    d = _n(d)
    b = np.zeros(3) if bend is None else np.asarray(bend, float)
    pts = [base + d * length * t + b * length * t * t for t in (0, 0.35, 0.7, 1.0)]
    rs = np.interp((0, 0.35, 0.7, 1.0), (0, 1), (r0, r1))
    return tube_chunks(pts, list(rs), 6, exact=True)


def lobe_profile(t):
    """Outer radius of the jaw lobes at distance t in front of the mouth rim: flaring, then hooking inward."""
    return 6.0 + 0.62 * t - 0.066 * t ** 2


def head(f, C, a, up):
    """Three jaw lobes and the toothed throat at the mouth centre C, opening along the unit vector a."""
    rf = config.r_feature
    U = _n(up - a * (up @ a))
    S = np.cross(a, U)
    Lb = 9.2
    wall = config.fdm_pick(1.5, 1.7)
    nz = Noise3(1.0, 77)

    def local(X, Y, Z):
        dx, dy, dz = X - C[0], Y - C[1], Z - C[2]
        t = dx * a[0] + dy * a[1] + dz * a[2]
        x = dx * S[0] + dy * S[1] + dz * S[2]
        y = dx * U[0] + dy * U[1] + dz * U[2]
        return t, np.sqrt(x * x + y * y), np.arctan2(y, x)

    def skull(X, Y, Z):  # swollen gum ring the lobes grow from
        t, rho, ph = local(X, Y, Z)
        folds = 0.3 * np.abs(np.sin(10.5 * ph + 0.35 * t)) ** 0.6 + 0.12 * nz(X, Y, Z)
        return np.sqrt(((t + 1.6) / 1.4) ** 2 + np.maximum(rho - 4.0, 0) ** 2) - 2.15 - folds

    def lobes(X, Y, Z):
        t, rho, ph = local(X, Y, Z)
        k = np.round((ph - LOBES[0]) / (2 * math.pi / 3))
        dp = ph - LOBES[0] - k * 2 * math.pi / 3
        tc = np.clip(t, -2.0, Lb)
        out = lobe_profile(tc)
        # armour ridges across the lobe and a keel down its middle
        rid = 0.3 * np.clip(np.sin(2 * math.pi * tc / 2.1), -0.4, 1) + 0.55 * np.exp(-(dp * rho / 0.75) ** 2)
        side = (np.abs(dp) - math.radians(57) * np.sqrt(np.clip(1 - (np.maximum(tc, 0) / Lb) ** 1.7, 0, 1))) * rho
        th = wall + 0.5 * np.clip(1 - tc / 5.0, 0, 1)
        shell = smax(rho - out - rid * np.clip((tc + 1) / 2, 0, 1), out - th - rho, 0.3)
        return smax(smax(shell, side * 0.9, 0.7), np.maximum(-2.0 - t, t - Lb), 0.5) * 0.9

    def cap(X, Y, Z):  # the rounded end of the body tube, which would plug the mouth
        t, rho, _ = local(X, Y, Z)
        return np.maximum(-0.6 - t, rho - 7.5)

    f.sub(Func(cap, C - 8.5, C + 8.5))
    ext = 11.5
    f.add(Func(skull, C - 8.5, C + 8.5), k=1.2)
    f.add(Func(lobes, C - ext, C + ext), k=0.8)

    def gullet(X, Y, Z):  # funnel with swallowing ribs
        t, rho, _ = local(X, Y, Z)
        r = np.interp(np.clip(t, -10, 2), [-10, -7, -3, 0, 2], [1.4, 2.3, 3.5, 4.4, 4.7])
        return np.maximum(rho - r + 0.28 * np.sin(2 * math.pi * t / 2.0), np.maximum(t - 1.6, -10 - t)) * 0.93

    f.sub(Func(gullet, C - 11.0, C + 11.0), k=0.35)
    tip = config.fdm_pick(0.3, 0.6)
    for t0, r0, n, ln, off in ((0.3, 4.75, 15, 2.5, 0.0), (-2.3, 4.0, 12, 2.1, 0.5), (-4.9, 3.3, 9, 1.7, 0.0))[:config.fdm_pick(3, 2)]:
        n = config.fdm_pick(n, n - 4)
        for i in range(n):
            p = 2 * math.pi * (i + off) / n + 0.1
            e = S * math.cos(p) + U * math.sin(p)
            b = C + a * t0 + e * r0
            for c in spike(b, -e * 0.8 + a * 0.62, ln, config.fdm_pick(0.52, 0.75), tip, bend=-e * 0.2 - a * 0.1):
                f.add(c, k=0.12)
    for p0 in LOBES:
        # hooked fang on the tip of each lobe
        e = S * math.cos(p0) + U * math.sin(p0)
        b = C + a * (Lb - 1.0) + e * (lobe_profile(Lb - 1.0) - 0.75)
        for c in spike(b, a - e * 0.35, 3.2, 1.0, tip, bend=-e * 0.38):
            f.add(c, k=0.35)
        # teeth along both margins of the lobe
        for sg in (-1, 1):
            for t in config.fdm_pick((1.6, 3.2, 4.8, 6.3), (2.0, 4.8)):
                p = p0 + sg * (math.radians(57) * math.sqrt(1 - (t / Lb) ** 1.7) - 0.11)
                e = S * math.cos(p) + U * math.sin(p)
                b = C + a * t + e * (lobe_profile(t) - wall + 0.2)
                for c in spike(b, -e + a * 0.45, 1.9 - 0.08 * t, config.fdm_pick(0.5, 0.75), tip):
                    f.add(c, k=0.15)


def breach(f, c, r_hole, H, rng, n, size):
    """Heaved slabs leaning outward round a hole of radius r_hole at c, over a skirt of spoil and rubble."""
    nz = Noise3(1.5, int(rng.integers(1 << 30)))
    f.add(Displace(Ellipsoid((c[0], c[1], H - 0.2), (r_hole + 3.0, r_hole + 3.0, 2.3 * size)),
                   lambda X, Y, Z: 0.5 * nz(X, Y, Z), 0.5), k=0.6)
    for i in range(n):
        p = 2 * math.pi * (i + rng.uniform(-0.25, 0.25)) / n
        e = np.array([math.cos(p), math.sin(p), 0])
        w, l = size * rng.uniform(1.5, 2.4), size * rng.uniform(2.0, 3.1)
        lean = rng.uniform(35, 60)
        R = rot_matrix(0, 0, math.degrees(p)) @ rot_matrix(rng.uniform(-14, 14), -lean, rng.uniform(-20, 20))
        q = np.array([c[0], c[1], H + 1.3 * size]) + e * (r_hole + 1.5 * size)
        f.add(Displace(Box(q, (l, w, 0.75 * size), 0.15, R), lambda X, Y, Z: 0.18 * nz(2 * X, 2 * Y, 2 * Z), 0.2), k=0.1)
    for _ in range(3 * n):
        p, d = rng.uniform(0, 2 * math.pi), r_hole + rng.uniform(2.2, 6.0) * size
        g = rng.uniform(0.6, 1.25) * size
        f.add(Box((c[0] + d * math.cos(p), c[1] + d * math.sin(p), H + 0.45 * g), (g, g * 0.8, g * 0.75), 0.15,
                  rot_matrix(*rng.uniform(0, 90, 3))), k=0.1)


def mine_track(f, H):
    """A track crossing the front of the base, its far end wrenched up by the worm."""
    o, d = np.array([-15.5, -14.5, H]), _n((1.0, 0.18, 0.0))
    n = np.array([-d[1], d[0], 0.0])
    lift = lambda t: 0.034 * max(t - 15.0, 0.0) ** 2  # noqa: E731
    gauge, z0 = 2.5, 1.0
    nz = Noise3(1.1, 5)
    for t in (1.0, 5.2, 9.4, 13.6, 17.8, 22.0):
        c = o + d * t + np.array([0, 0, 0.45 + lift(t)])
        yaw = math.degrees(math.atan2(n[1], n[0])) + {13.6: 5, 22.0: -9}.get(t, 0)
        R = rot_matrix(0, 0, yaw) @ rot_matrix(3.9 * max(t - 15.0, 0.0), 0, 0)
        f.add(Box(c, (3.9, 1.0, 0.65), 0.15, R), k=0.05)
        if lift(t) > 0.1:  # spoil heaved up under the lifted end
            f.add(Displace(Ellipsoid(c - np.array([0, 0, lift(t) + 0.6]), (3.4, 2.6, lift(t) + 0.7)),
                           lambda X, Y, Z: 0.45 * nz(X, Y, Z), 0.45), k=0.2)
    for sg, end in ((-1, 26.5), (1, 23.0)):
        ts = np.arange(-1.5, end, 1.0)
        pts = [o + d * t + n * sg * gauge + np.array([0, 0, z0 + lift(t) + 0.45]) for t in ts]
        for p, q in zip(pts[:-1], pts[1:]):
            m, ax = (p + q) / 2, q - p
            R = np.column_stack([_n(ax), n, np.cross(_n(ax), n)])
            f.add(Box(m, (np.linalg.norm(ax) / 2 + 0.15, 0.55, 0.75), 0.12, R))
            f.add(Box(m + R[:, 2] * 0.55, (np.linalg.norm(ax) / 2 + 0.15, 0.8, config.fdm_pick(0.33, 0.5)), 0.12, R))


def pickaxe(f, p, yaw, H):
    R = rot_matrix(0, 0, yaw)
    Q = lambda x, y, z: np.array([p[0], p[1], H]) + R @ np.array([x, y, z], float)  # noqa: E731
    f.add(Cone(Q(0, 0, 0.75), Q(9.0, 0, 0.75), config.r_haft(0.55), config.r_haft(0.62)))
    f.add(Box(Q(0, 0, 0.8), (0.9, 0.9, 0.85), 0.2, R), k=0.1)
    for sg in (-1, 1):
        f.add(Cone(Q(0, 0, 0.8), Q(0.35, sg * 2.2, 0.75), 0.8, 0.65), k=0.1)
        f.add(Cone(Q(0.35, sg * 2.2, 0.75), Q(1.2, sg * 4.0, 0.6), 0.65, config.r_feature(0.35)), k=0.1)


def crystal(f, c, d, length, r):
    """Hexagonal crystal with a pointed end, rooted at c along d."""
    u, v, w = frame(d)

    def fn(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        x, y, t = (dx * k[0] + dy * k[1] + dz * k[2] for k in (u, v, w))
        hexa = np.maximum(np.abs(x), np.maximum(np.abs(0.5 * x + 0.866 * y), np.abs(0.5 * x - 0.866 * y)))
        return np.maximum(np.maximum(hexa - r, -1.0 - t), (hexa * 1.3 + t - length) / 1.64)

    e = length + r + 1.0
    f.add(Func(fn, np.asarray(c) - e, np.asarray(c) + e), k=0.05)


def build(seed=1154):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    h = config.vox(config.fdm_pick(0.165, 0.17))
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    # ---- main body, from the mouth back and down into the ground
    aim = _n((-0.14, -0.93, -0.30))
    mouth = V(-1.4, -7.6, 33.0)
    main = Sweep([mouth - aim * 1.0, mouth - aim * 5.0, V(-0.2, 1.6, 36.2), V(1.2, 6.6, 33.2), V(2.6, 9.6, 26.8),
                  V(2.8, 9.4, 19.5), V(1.6, 7.0, 12.5), V(0.6, 4.6, 6.0), V(0.4, 3.6, -3.0)],
                 [5.6, 5.4, 5.2, 5.3, 5.6, 6.0, 6.4, 6.7, 6.9],
                 [(0, 0, 1), (0, 0.2, 1), (0, 0.6, 1), (0, 1, 0.6), (0, 1, 0), (0, 1, 0), (0, 1, 0), (0, 1, 0), (0, 1, 0)])
    f = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 46.0), h)
    f.apply_ops([("add", tb, 0.2) for tb in tube_chunks(main.P, list(main.r), 12, exact=True)])
    jm = main.rings(0.46)
    relief(f, main, jm, seed, fade=(1.5, 4.0))
    # ---- keel of blunt knobs down the spine
    for j0, j1 in zip(jm[2:-1], jm[3:]):
        p, t, d, _s, r = main.at(j0 + 0.62 * (j1 - j0))
        if p[2] > H + 3:
            for c in spike(p + d * (r - 0.1), d + t * 0.7, 1.9, 0.95, config.fdm_pick(0.5, 0.65)):
                f.add(c, k=0.5)
    # ---- loop of the body and the tail
    loop = Sweep([V(14.8, 11.6, -4.0), V(15.2, 10.0, 1.5), V(16.2, 6.8, 6.2), V(16.9, 2.4, 7.6), V(16.8, -2.0, 5.4),
                  V(16.0, -5.0, 0.6), V(15.4, -6.0, -4.0)],
                 [4.4, 4.3, 4.1, 3.9, 3.7, 3.5, 3.4], [(0, 1, 0.3), (0, 1, 0.5), (0, 0.4, 1), (0, 0, 1), (0, -0.4, 1),
                                                       (0, -1, 0.5), (0, -1, 0.3)])
    tail = Sweep([V(-14.4, 5.0, -4.0), V(-14.8, 5.6, 2.0), V(-15.8, 7.6, 8.0), V(-16.0, 8.6, 13.5), V(-15.2, 6.8, 18.6),
                  V(-14.2, 3.0, 21.0), V(-13.8, -0.6, 20.2)],
                 [3.3, 3.1, 2.7, 2.3, 1.9, 1.6, 1.4], [(0, 1, 0), (0, 1, 0), (0, 1, 0), (0, 1, 0.3), (0, 0.8, 1), (0, 0, 1),
                                                       (0, -0.3, 1)])
    for sw in (loop, tail):
        g = Field(np.maximum(sw.P.min(0) - 6.5, f.lo), np.minimum(sw.P.max(0) + 6.5, (R_top, R_top, H + 46.0)), h)
        g.lo = f.lo + np.round((g.lo - f.lo) / h) * h  # same lattice as f
        i0 = np.round((g.lo - f.lo) / h).astype(int)
        g.d = g.d[tuple(slice(0, int(n)) for n in np.minimum(g.n, f.n - i0))]
        g.n = np.array(g.d.shape)
        g.apply_ops([("add", tb, 0.15) for tb in tube_chunks(sw.P, list(sw.r), 12, exact=True)])
        relief(g, sw, sw.rings(0.55), seed + 7)
        sl = tuple(slice(a, a + b) for a, b in zip(i0, g.n))
        f.d[sl] = np.minimum(f.d[sl], g.d)
    # ---- venom bulb and hooked stinger
    p, t = tail.P[-1], tail.T[-1]
    u, v, w = frame(t)
    f.add(Ellipsoid(p + t * 1.6, (2.2, 2.2, 3.0), np.column_stack([u, v, w])), k=0.5)
    for sg in (-1, 0, 1):
        e = _n(np.array([sg * 1.0, 0, 0.55 if sg else 1.0]))
        for c in spike(p + t * 0.6 + e * 1.8, e - t * 0.5, 1.9, 0.75, config.fdm_pick(0.45, 0.6)):
            f.add(c, k=0.3)
    for c in spike(p + t * 3.6, t, 6.0, 1.15, config.fdm_pick(0.32, 0.5), bend=np.array([0, 0.12, -0.42])):
        f.add(c, k=0.5)
    # ---- head
    up = main.D[0]
    head(f, mouth, aim, up)
    # collar of backswept digging spikes
    pc, tc, dc, sc, rc = main.at(4.6)
    for i in range(9):
        a = 2 * math.pi * i / 9
        e = dc * math.cos(a) + sc * math.sin(a)
        ln = 5.2 + 1.2 * math.cos(a)
        for c in spike(pc + e * (rc - 0.2), e * 0.75 + tc * 0.8, ln, 1.25, config.fdm_pick(0.35, 0.65), bend=tc * 0.25 - e * 0.12):
            f.add(c, k=0.6)
    # ---- the mine floor
    breach(f, (0.5, 4.2), 6.8, H, rng, 11, 1.15)
    breach(f, (15.0, 10.4), 3.4, H, rng, 6, 0.7)
    breach(f, (15.9, -5.2), 3.2, H, rng, 6, 0.7)
    breach(f, (-14.6, 5.4), 3.2, H, rng, 7, 0.75)
    mine_track(f, H)
    pickaxe(f, (12.6, -16.2), 198, H)
    for c, d, ln, r in (((-9.0, 17.5), (-0.2, 0.2, 1), 6.2, 1.35), ((-7.0, 18.6), (0.5, 0.3, 1), 4.4, 1.05),
                        ((-11.2, 17.2), (-0.7, 0.1, 1), 4.0, 1.0), ((-8.6, 15.4), (0.1, -0.6, 1), 3.2, 0.9)):
        crystal(f, V(c[0], c[1], 0.2), d, ln, r)
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2), f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    top = f.surface_point(main.at(8.0)[0], (0, 0, 1), t_max=9.0)
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m = f.to_manifold()
    base, _ = textured_base(D, "rocky", seed=seed)
    parts = sorted((base + m).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only sub-millimetre crumbs cut off by the rim may be dropped
        if q.volume() > 0.5:
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3 at {q.bounding_box()}")
    return parts[0]


def measure_height(m):
    """Top of the arched neck above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/purple_worm.py",
#  "items": [
#   {"id": "detail:purple_worm", "name": "Purple Worm", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/purple_worm.jpg", "hp": 247, "armor_class": 18, "challenge": 15.0, "stat_block": "Purple Worm (SRD 5.1)", "engraved": "HP 247",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["caves", "underdark"],
#     "features": ["collar spikes", "eyeless", "rings of teeth", "segmented body", "three-lobed jaws", "venom stinger"],
#     "gear": ["mine track", "pickaxe"],
#     "pose": ["erupting through a mine floor, jaws spread over its prey"],
#     "race": ["purple worm"],
#     "role": ["burrowing devourer"],
#     "weapons": ["bite", "tail stinger"]}}
#  ]}
# ///

"""Abominable Yeti, Huge, on the 50 mm Large base like the other Huge figures: the giant of the yetis, wading forward
over an ice shelf with a block torn from the glacier hoisted over one shoulder, its breath frozen in spikes before it.

Kept distinct from the Yeti (an ape-faced beast rearing to roar on a snowfield): twice the bulk, stooped so the head hangs
in front of the shoulders, walking on the knuckles of the left fist, horned, and about to throw.

Body: lofts and muscles (`loft.Loft`, `loft.muscle`), a barrel chest over a narrow rump, long arms and short legs.
Coat: flat overlapping locks (`loft.lock`), a cape over the shoulders, fringes under the forearms, breeches, a beard;
the face, chest, hands and feet are bare and creased. Icicles hang from the forearms and the beard.
Head: heavy brow with two ram-like horns ringed with growth ridges, small deep eyes, a flat nose, a wide gape with four
tusks and a tongue. Hands: four thick fingers with hooked claws (`_hand`), closed round the block and knuckled under.

Base: a shelf of split ice with a crack through it, a fan of ice spikes leaning away from the mouth, and, caught in
them, a helmet and an upright sword.

No SRD stat block, so the base carries the name only. The size (Huge) is as listed on aidedd.org for
the 2024 rules; it was not checked against the book.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n, _smoothstep
from detailed.dire_worg import _helmet
from detailed.loft import Loft, cord, lock, muscle

META = {"name": "Abominable Yeti", "diam": 50.0, "size": "L", "height": 46.0, "color": (214, 220, 228)}
TAGS = {"category": "monster", "race": "yeti", "creature_type": "monstrosity", "role": "brute",
        "weapons": ["claws", "cold breath", "ice block"], "gear": [], "armor": "none",
        "features": ["shaggy fur", "horns", "tusks", "claws", "icicles", "frozen breath", "ice shelf", "helmet", "sword"],
        "pose": "stooped on one fist, an ice block raised to throw"}
HEAD_TOP = None


def _ice(c, r, seed, squash=(1.0, 1.0, 1.0), n=15):
    """A block of ice: a convex lump of flat faces with chipped edges."""
    rng = np.random.default_rng(seed)
    N = []
    for i in range(n):      # directions spread evenly over a sphere
        z = 1 - 2 * (i + 0.5) / n
        a = 2.399963 * i + rng.uniform(-0.25, 0.25)
        N.append(_n(np.array([math.sqrt(1 - z * z) * math.cos(a), math.sqrt(1 - z * z) * math.sin(a), z]) + rng.normal(size=3) * 0.12))
    off = r * rng.uniform(0.82, 1.0, n)
    n1 = Noise3(1.7, seed)
    q = np.asarray(squash, float)

    def fn(X, Y, Z):
        x, y, z = (X - c[0]) / q[0], (Y - c[1]) / q[1], (Z - c[2]) / q[2]
        d = None
        for v, o in zip(N, off):
            e = x * v[0] + y * v[1] + z * v[2] - o
            d = e if d is None else smax(d, e, 0.12)
        return (d + 0.10 * n1(X, Y, Z)) * 0.8 * q.min()
    e = 1.45 * r * q + 0.5
    return Func(fn, np.asarray(c) - e, np.asarray(c) + e)


def _shelf(f, H, R_top, seed, level):
    """Split ice: flat plates at slightly different heights with a deep crack between two of them and drifted snow."""
    rng = np.random.default_rng(seed)
    n1, n2 = Noise2(4.5, seed), Noise2(1.2, seed + 1)
    pts = rng.uniform(-24, 24, (26, 2))
    ht = rng.uniform(0.5, 1.7, 26)
    tilt = rng.uniform(-0.05, 0.05, (26, 2))
    R = R_top - 0.2

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[:, :, 0], Y[:, :, 0]
        wx, wy = x + 0.7 * n2(x, y), y + 0.7 * n2(y + 9, x)
        d = np.sqrt((wx[..., None] - pts[:, 0]) ** 2 + (wy[..., None] - pts[:, 1]) ** 2)
        o = np.argsort(d, -1)
        a, b = np.take_along_axis(d, o[..., :1], -1)[..., 0], np.take_along_axis(d, o[..., 1:2], -1)[..., 0]
        i = o[..., 0]
        h = ht[i] + tilt[i, 0] * (x - pts[i, 0]) + tilt[i, 1] * (y - pts[i, 1])
        h = h - 0.6 * np.clip(1 - (b - a) / 0.7, 0, 1)                       # joints between the plates
        snow = 0.9 + 0.75 * n1(x, y) + 0.05 * n2(x * 2, y * 2)
        h = np.maximum(h, snow)
        for px, py, pr, pz in level:
            w = _smoothstep(pr + 1.2, pr, np.hypot(x - px, y - py))
            h = h * (1 - w) + pz * w
        w = _smoothstep(R + 0.1, R - 1.0, np.hypot(x, y)) ** 0.6
        return (Z - H - (h * w - 0.15 * (1 - w))[..., None]) * 0.75
    f.add(Func(fn, (-R_top, -R_top, H - 0.6), (R_top, R_top, H + 3.2)), k=0.1)


def _hand(f, wr, c, fwd, palm, s, curl, spread=0.28, thumb=1):
    """A heavy hand: c the middle of the palm, fwd toward the fingers, palm the way it faces. curl: bend (degrees) of
    each of the three finger joints. thumb: side (+1 or -1) of the thumb along palm x fwd."""
    fwd = _n(fwd)
    pn = _n(np.asarray(palm, float) - fwd * float(np.dot(palm, fwd)))
    sd = np.cross(pn, fwd)
    M = np.stack([sd, pn, fwd], 1)
    rt = config.fdm_pick(0.22, 0.46)
    f.add(Cone(wr, c, 1.5 * s, 1.5 * s), k=0.6)
    f.add(Ellipsoid(c, np.array([2.1, 1.15, 1.9]) * s, M), k=0.6)

    def finger(o, d, seg, r, cu, k0=0.3):
        P, a = [o], 0.0
        for L, b in zip(seg, cu):
            a += math.radians(b)
            P.append(P[-1] + (d * math.cos(a) + pn * math.sin(a)) * L * s)
        for i, (p, q) in enumerate(zip(P, P[1:])):
            f.add(Cone(p, q, r * s * (1 - 0.07 * i), r * s * (0.93 - 0.07 * i)), k=k0 if i == 0 else 0.12)
            f.add(Ellipsoid(q - pn * 0.12 * s, np.full(3, r * s * 1.05)), k=0.1)
        e, t = P[-1], d * math.cos(a) + pn * math.sin(a)
        f.add(cord([e + t * 0.2 * s - pn * 0.1 * s, e + t * 1.2 * s, e + _n(t + pn * 0.7) * 2.1 * s], [0.56 * s, 0.46 * s, rt]), k=0.08)
    for i in range(4):
        u = i - 1.5
        d = _n(fwd + sd * spread * u)
        finger(c + sd * u * 1.02 * s + fwd * 1.2 * s, d, (1.7, 1.35, 1.0) if i in (1, 2) else (1.45, 1.15, 0.9), 0.78, curl)
    finger(c + sd * thumb * 1.6 * s - fwd * 0.4 * s, _n(fwd * 0.6 + sd * thumb), (1.5, 1.2), 0.82, (curl[0] * 0.6, curl[1] * 0.8), 0.4)


def _foot(f, an, c, yaw, s):
    """Broad bare foot, c the middle of the sole."""
    a = math.radians(yaw)
    F, S = np.array([math.sin(a), -math.cos(a), 0]), np.array([math.cos(a), math.sin(a), 0])
    up = np.array([0, 0, 1.0])
    f.add(Cone(an, c + up * 1.4 * s - F * 1.4 * s, 1.9 * s, 1.6 * s), k=0.6)
    f.add(Cone(an - up * 0.6 * s, c + up * 1.0 * s + F * 1.6 * s, 1.7 * s, 1.15 * s), k=0.6)
    f.add(Ellipsoid(c + up * 0.7 * s + F * 0.8 * s, (2.3 * s, 3.0 * s, 0.95 * s), rot_matrix(0, 0, yaw)), k=0.5)
    for i in range(4):
        u = i - 1.5
        d = _n(F + S * 0.16 * u)
        q = c + S * u * 1.08 * s + F * (3.2 - 0.18 * u * u) * s + up * 0.8 * s
        f.add(Ellipsoid(q, (0.72 * s, 0.95 * s, 0.75 * s), rot_matrix(0, 0, yaw)), k=0.2)
        f.add(cord([q + d * 0.5 * s + up * 0.1, q + d * 1.3 * s + up * 0.05, q + d * 2.0 * s - up * 0.45 * s], [0.5 * s, 0.42 * s, config.fdm_pick(0.22, 0.46)]), k=0.08)


def _head(f, K):
    """The face, horns and tusks. K: head frame, -y forward."""
    fp = config.fdm_pick
    E, C, S_ = K.ell, K.cone, K.sphere
    f.add(E((0, 0.6, 0.6), (2.9, 3.1, 2.8)), k=1.2)
    f.add(E((0, -1.7, -0.9), (2.3, 1.7, 1.7)), k=0.7)         # muzzle
    f.add(E((0, -1.2, -3.5), (2.0, 2.0, 0.95), rot_matrix(14, 0, 0)), k=0.6)     # dropped jaw
    f.sub(E((0, -2.9, -2.35), (1.65, 2.1, 0.95), rot_matrix(6, 0, 0)), k=0.2)    # gape
    f.add(E((0, -1.7, -2.95), (0.85, 1.5, 0.42), rot_matrix(12, 0, 0)), k=0.15)  # tongue
    f.sub(C((0, -2.9, -2.72), (0, -1.0, -2.45), 0.13), k=0.05)
    f.add(E((0, -3.15, -0.55), (0.98, 0.6, 0.62)), k=0.3)     # flat nose
    f.add(C((0, -2.6, 0.6), (0, -3.1, -0.3), 0.5, 0.6), k=0.3)
    for sx in (-1, 1):
        f.sub(E((sx * 0.45, -3.7, -0.62), (0.26, 0.4, 0.22)), k=0.06)
        f.sub(E((sx * 1.22, -2.75, 0.62), (0.78, 0.7, 0.5)), k=0.15)              # eye sockets
        f.add(S_((sx * 1.18, -2.3, 0.6), 0.5), k=0.03)
        f.sub(S_((sx * 1.2, -2.82, 0.58), 0.16), k=0.02)
        f.add(cord([K.p(q) for q in ((sx * 0.25, -2.95, 0.85), (sx * 1.2, -2.95, 1.35), (sx * 2.2, -2.1, 1.45), (sx * 2.7, -0.9, 1.0))], [0.6 * K.s, 0.72 * K.s, 0.65 * K.s, 0.4 * K.s]), k=0.3)
        f.add(E((sx * 1.75, -2.0, -0.35), (0.85, 0.85, 0.6)), k=0.35)             # cheekbone
        for j in range(3):      # creases beside the nose
            f.sub(cord([K.p((sx * (0.95 + 0.3 * j), -3.3 + 0.25 * j, -0.2 - 0.1 * j)), K.p((sx * (1.35 + 0.35 * j), -3.0 + 0.4 * j, -0.9 - 0.1 * j))], [0.1, 0.13]), k=0.06)
        # tusks up from the jaw, fangs down from the lip, small teeth between
        f.add(cord([K.p(q) for q in ((sx * 1.4, -2.5, -3.3), (sx * 1.62, -3.05, -2.4), (sx * 1.6, -3.1, -1.3))], [0.52 * K.s, 0.42 * K.s, fp(0.22, 0.46)]), k=0.1)
        f.add(C((sx * 1.0, -2.95, -1.55), (sx * 0.98, -3.1, -2.6), 0.4, fp(0.2, 0.4)), k=0.08)
        for x in (0.22, 0.62):
            f.add(C((sx * x, -3.1, -1.5), (sx * x, -3.15, -1.98), fp(0.24, 0.36), fp(0.2, 0.34)), k=0.05)
            f.add(C((sx * (x + 0.1), -2.85, -3.25), (sx * (x + 0.1), -2.95, -2.75), fp(0.24, 0.36), fp(0.2, 0.34)), k=0.05)
        # horn: out of the temple, back, down and forward again, ringed
        pts = [K.p(q) for q in ((sx * 1.9, 0.1, 2.2), (sx * 3.4, 0.9, 3.5), (sx * 5.0, 1.7, 3.0), (sx * 5.7, 1.2, 1.1), (sx * 5.7, -0.4, -0.2), (sx * 5.9, -2.0, -0.1))]
        hl = Loft([(*p, r, r, r) for p, r in zip(pts, np.array([1.25, 1.15, 1.0, 0.82, 0.58, 0.26]) * K.s)], None, n=30, cap=1.0)
        f.add(hl, k=0.2)
        for t in np.linspace(0.06, 0.74, 12):
            c, T, U, V_, r = hl.at(t)
            f.add(cord([c + (U * math.cos(a) + V_ * math.sin(a)) * r[0] * 0.98 for a in np.linspace(0, 2 * math.pi, 11)], [fp(0.2, 0.26)] * 11), k=0.12)


def build(seed=6096):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    fp = config.fdm_pick
    h = config.vox(fp(0.17, 0.175))
    rng = np.random.default_rng(seed)
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_b, -R_b, H - 0.6), (R_b, R_b, H + 56.0), h)
    # ---- trunk of the body, stooped forward
    up = _n(np.array([0, 0.75, 0.65]))
    body = Loft([(*V(0, 9.6, 13.4), 3.6, 3.0, 3.0), (*V(0, 8.0, 17.0), 5.8, 4.4, 4.6), (*V(0, 5.2, 22.0), 6.4, 4.8, 5.4), (*V(0, 1.6, 27.4), 8.4, 6.0, 6.6),
                 (*V(0, -2.0, 32.0), 8.6, 5.6, 6.2), (*V(0, -4.6, 34.6), 5.6, 4.0, 4.6)], up, n=30)
    f.add(body)
    K = Local(V(0.7, -11.4, 34.0), rot_matrix(0, 0, 10) @ rot_matrix(4, 0, 0) @ rot_matrix(0, 6, 0), 1.3)
    f.add(Cone(V(0, -4.0, 33.4), K.p((0, 1.2, 0.4)), 5.0, 3.8), k=1.6)
    # ---- limbs. sh, el, wr per side; hp, kn, an, sole per side
    arm = {1: (V(8.4, -3.0, 31.2), V(14.2, -3.4, 20.2), V(13.0, -10.6, 8.6)), -1: (V(-8.4, -1.0, 33.0), V(-17.2, 1.8, 32.4), V(-15.6, -2.4, 42.4))}
    leg = {1: (V(4.0, 7.6, 15.4), V(7.2, 1.6, 10.2), V(6.8, 6.4, 4.4), V(7.0, 4.4, 1.0), 14), -1: (V(-4.0, 8.4, 15.4), V(-8.0, 5.8, 9.4), V(-7.4, 12.0, 4.6), V(-7.8, 10.6, 1.0), -16)}
    for sx in (-1, 1):
        sh, el, wr = arm[sx]
        f.add(Ellipsoid(sh, (4.3, 4.2, 4.3)), k=1.4)
        f.add(Cone(sh, el, 3.5, 2.7), k=1.0)
        f.add(muscle(sh + (el - sh) * 0.15 + [0, -1.0, 0], sh + (el - sh) * 0.95 + [0, -0.8, 0], 2.5, 2.7, 0.6), k=0.8)
        f.add(Sphere(el, 2.8), k=0.7)
        f.add(Cone(el, wr, 3.0, 2.0), k=0.7)
        f.add(muscle(el, el + (wr - el) * 0.8, 3.1, 3.3, 0.55), k=0.7)
        hp, kn, an, so, yaw = leg[sx]
        f.add(Ellipsoid(hp + [sx * 0.6, 0.6, 0.4], (4.0, 4.2, 4.2)), k=1.2)
        f.add(Cone(hp, kn, 4.0, 3.0), k=1.0)
        f.add(Cone(kn, an, 3.0, 2.0), k=0.8)
        f.add(Ellipsoid(kn + (an - kn) * 0.35 + [0, 0.8, 0], (2.7, 2.7, 3.2)), k=0.8)
        _foot(f, an, so, yaw, 1.25)
        f.add(Ellipsoid(V(sx * 3.3, -5.4, 27.6), (3.6, 2.4, 3.0), rot_matrix(-30, 0, sx * 14)), k=0.9)    # pectorals
    for i in range(3):      # creases under the chest
        z = 23.6 - 2.0 * i
        pts = [f.surface_point(V(x, 3.0 + 1.0 * i, z), (0, -1.0, -0.35), t_max=14) for x in (-2.6, -1.3, 0, 1.3, 2.6)]
        if all(p is not None for p in pts):
            f.sub(cord(pts, [0.16, 0.3, 0.34, 0.3, 0.16]), k=0.3)
    X, Y, Zg = f.grid()     # short coat between the locks
    band = (np.abs(f.d) < 0.5) & np.broadcast_to(Zg > H + 3.0, f.d.shape)
    Q = [np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg)]
    f.d[band] += (fp(0.16, 0.08) * Noise3(0.7, seed)(Q[0], Q[1], 0.24 * Q[2]) + 0.08 * Noise3(2.0, seed + 5)(*Q)).astype(np.float32)
    # ---- the coat, on a copy of the bare surface so that locks are never rooted on other locks
    bare = Field(f.lo, f.lo + (f.n - 1) * h, h)
    bare.d = f.d.copy()
    down = np.array([0, 0, -1.0])

    def tuft(o, d, flow, L, w, lift=0.4, t=0.44, droop=0.4, t_max=9.0):
        """A lock rooted where the ray o + t d leaves the body, lying along `flow`."""
        q = bare.surface_point(o, d, t_max=t_max)
        if q is None or q[2] < H + 3.4:
            return
        nr = _n([float(bare.sample([q + 0.35 * e])[0] - bare.sample([q - 0.35 * e])[0]) for e in np.eye(3)])
        fl = np.asarray(flow, float)
        fl = fl - nr * float(fl @ nr)
        if np.linalg.norm(fl) < 0.15:
            return
        fl = _n(fl)
        d0 = _n(fl + nr * lift + rng.uniform(-0.1, 0.1, 3))
        b = _n(fl - nr * 0.1 + down * droop + rng.uniform(-0.12, 0.12, 3))
        f.add(lock(q - nr * 0.3, d0, L * rng.uniform(0.85, 1.15), w * rng.uniform(0.85, 1.15), np.cross(d0, nr), b, t=t, n=9,
                   wob=rng.uniform(0.04, 0.1) * rng.choice((-1, 1))), k=0.18)

    def limb(a, b, rows, n, L, w, flow=None, lift=0.35, skip=None, droop=0.4):
        ax = _n(b - a)
        e1 = _n(np.cross(ax, (0.3, 1.0, 0.2)))
        e2 = np.cross(ax, e1)
        for i, u in enumerate(rows):
            for j in range(n):
                g = 2 * math.pi * (j + 0.5 * (i % 2)) / n + rng.uniform(-0.15, 0.15)
                d = e1 * math.cos(g) + e2 * math.sin(g)
                if skip is None or not skip(d):
                    tuft(a + (b - a) * u, d, (ax if flow is None else flow) + down * 0.35, L, w, lift, droop=droop, t_max=5.5)
    for i, t in enumerate(np.linspace(0.05, 0.95, 13)):     # back, flanks and shoulders; the chest stays bare
        c, T, U, S, r = body.at(t)
        for a in np.arange(-128, 129, 16) + 8 * (i % 2):
            g = math.radians(a)
            if abs(a) > 132:
                continue
            L = 4.4 + 2.2 * _smoothstep(0.45, 0.8, t)
            tuft(c, U * math.cos(g) + S * math.sin(g), -T + down * 0.45, L, 1.25, 0.4, t_max=13.0)
    for sx in (-1, 1):
        sh, el, wr = arm[sx]
        limb(sh, el, (0.0, 0.18, 0.36, 0.54, 0.72, 0.9), 11, 4.4, 1.2, droop=0.6)
        limb(el, wr, (0.05, 0.22, 0.39, 0.56, 0.73, 0.88), 10, 4.2 if sx > 0 else 3.6, 1.1, flow=None if sx > 0 else down + [0, 0.3, 0], droop=0.6)
        hp, kn, an, _so, _y = leg[sx]
        limb(hp, kn, (0.1, 0.3, 0.5, 0.7, 0.9), 11, 4.0, 1.15, flow=down + (kn - hp) * 0.05, skip=lambda d, sx=sx: d[0] * sx < -0.6)
        limb(kn, an, (0.1, 0.3, 0.5, 0.7, 0.9), 11, 3.5, 1.05, flow=down)
    # ---- head
    _head(f, K)
    HEAD_TOP = float(K.p((0, 0.6, 3.4))[2] - H)
    bare.d = f.d.copy()
    for sx in (-1, 1):      # ruff from the temples to the jaw
        for i in range(7):
            u = i / 6
            o = K.p((sx * (1.6 - 0.5 * u), 0.8, 1.2 - 4.4 * u))
            tuft(o, K.R @ _n([sx * 1.0, -0.15, -0.35 * u]), K.R @ np.array([sx * 0.3, 0.7, -0.9]), 4.2, 1.05, 0.45, t_max=5.0)
    for i, x in enumerate((-1.5, -0.75, 0, 0.75, 1.5)):     # beard
        f.add(lock(K.p((x, -1.8 - 0.35 * (2 - abs(i - 2)), -3.9)), K.R @ np.array([0.12 * x, -0.25, -1.0]), 4.8 - 0.9 * abs(x), 0.95, K.R @ np.array([1.0, 0, 0]), down, n=9, t=0.44), k=0.18)
    for x, y in ((0, -1.6), (-0.9, -1.0), (0.9, -1.0), (-0.45, 0.2), (0.45, 0.2), (0, 1.4), (-1.3, 0.6), (1.3, 0.6)):         # crown
        tuft(K.p((x * 0.6, y * 0.5 + 0.3, 0.6)), K.R @ _n([x, y, 3.0]), K.R @ np.array([0.25 * x, 1.0, -0.1]), 4.2, 1.0, 0.6, droop=0.1, t_max=6.0)
    # ---- the block, and the hands: one round it from below, one knuckled on the ice
    ic = V(-14.6, -4.0, 49.0)
    f.add(_ice(ic, 5.4, seed + 3, (1.05, 0.95, 0.9)), k=0.1)
    sh, el, wr = arm[-1]
    pc = wr + _n(np.array([0.15, 0.2, 1.0])) * 1.6
    f.add(Cone(wr, pc, 2.0, 2.0), k=0.5)
    for d_, L in (((-1.0, -0.25, 0.0), 1.0), ((-0.45, -0.9, 0), 1.0), ((0.35, -1.0, 0), 1.0), ((0.95, -0.55, 0), 1.0), ((0.35, 1.0, 0), 0.95)):       # fingers up over its faces
        d_ = _n(d_)
        P = [pc + d_ * 1.2]
        for z in (45.0, 47.4, 49.6):
            o = V(ic[0], ic[1], z)
            q = Field.surface_point(f, o, d_, t_max=9.0)
            P.append((q if q is not None else o + d_ * 4.8) + d_ * 0.25)
        for i, (a, b) in enumerate(zip(P, P[1:])):
            f.add(Cone(a, b, 1.05 - 0.08 * i, 0.98 - 0.08 * i), k=0.25 if i == 0 else 0.1)
            f.add(Sphere(b + d_ * 0.1, 1.02 - 0.08 * i), k=0.1)
        e = P[-1]
        f.add(cord([e + d_ * 0.2, e + d_ * 0.25 + [0, 0, 1.4], e - d_ * 0.55 + [0, 0, 2.6]], [0.7, 0.55, fp(0.25, 0.46)]), k=0.08)
    sh, el, wr = arm[1]
    kc = V(12.8, -12.4, 4.6)
    f.add(Cone(wr, kc, 2.0, 1.9), k=0.6)
    _hand(f, wr, kc, (-0.1, -0.75, -0.75), (0, 0.75, -0.75), 1.3, (18, 78, 62), 0.12, thumb=1)
    # ---- the ice shelf, its spikes and what they caught
    _helmet(f, V(-4.2, -18.2, 3.0), rot_matrix(0, 0, -20) @ rot_matrix(-16, 22, 0))
    _shelf(f, H, R_top, seed + 1, [(leg[1][3][0], leg[1][3][1] - 0.8, 3.6, 1.0), (leg[-1][3][0], leg[-1][3][1] - 0.8, 3.6, 1.0), (12.8, -13.6, 3.0, 1.3)])
    sw = V(4.4, -17.2, 0.6)     # sword, point down in the ice
    ax = _n(np.array([0.16, -0.05, 1.0]))
    Ms = np.stack([_n(np.cross((0, 1.0, 0.05), ax)), np.cross(ax, _n(np.cross((0, 1.0, 0.05), ax))), ax], 1)
    S = Local(sw, Ms)
    f.add(S.box((0, 0, 3.6), (0.85, fp(0.34, 0.5), 3.8), 0.12), k=0.04)
    f.sub(S.box((0, -fp(0.42, 0.62), 3.6), (0.2, 0.16, 3.4), 0.05), k=0.04)
    f.add(S.cone((-1.9, 0, 7.5), (1.9, 0, 7.5), 0.48), k=0.06)
    f.add(S.cone((0, 0, 7.5), (0, 0, 10.0), 0.52, 0.48), k=0.05)
    for z in (8.2, 8.8, 9.4):
        f.add(S.ell((0, 0, z), (0.62, 0.62, 0.22)), k=0.05)
    f.add(S.sphere((0, 0, 10.4), 0.75), k=0.06)
    src = np.array([0.0, -8.0])     # the spikes lean away from under the mouth
    for i in range(34):
        a = math.radians(rng.uniform(-158, -22)) if i > 10 else math.radians(-155 + 13.0 * i)
        r = rng.uniform(4.5, 14.5)
        x, y = src[0] + r * math.cos(a), src[1] + r * math.sin(a)
        if np.hypot(x, y) > R_top - 1.6 or np.hypot(x - 12.8, y + 13.6) < 4.2 or np.hypot(x + 4.2, y + 18.2) < 1.6:
            continue
        d = _n(np.array([math.cos(a) * 0.62, math.sin(a) * 0.62, 1.0]) + rng.normal(size=3) * 0.1)
        L = rng.uniform(2.4, 5.0) * (0.75 + 0.03 * r)
        w = 0.55 + 0.13 * L
        e = V(x, y, 0.4) + d * L
        e[:2] *= min(1.0, (R_b - 0.6) / np.hypot(e[0], e[1]))
        f.add(_spike(V(x, y, 0.3), e, w, fp(0.2, 0.46), rng.uniform(0, 1.0)), k=0.08)
    for x, y, r, k_ in ((17.6, 7.6, 3.2, 1), (20.0, 3.0, 1.9, 2), (15.0, 13.0, 2.0, 3), (-18.6, 3.4, 2.4, 4), (-19.4, -3.4, 1.7, 5), (1.0, 19.4, 2.2, 6), (-2.6, 21.0, 1.4, 7)):
        f.add(_ice(V(x, y, 0.9 + 0.3 * r), r, seed + 20 + k_, (1.0, 0.9, 1.15), n=11), k=0.1)
    # ---- icicles from the left forearm, the right elbow, the beard
    bare.d = f.d
    for a, b, n in ((arm[1][1], arm[1][2], 5), (arm[-1][0], arm[-1][1], 6)):
        for u in np.linspace(0.12, 0.8, n):
            o = a + (b - a) * u
            q = bare.surface_point(o + np.array([rng.uniform(-0.5, 0.5), 0.6, 0]), down, t_max=6.0)
            if q is not None:
                f.add(Cone(q + [0, 0, 0.5], q + down * rng.uniform(1.8, 3.6), 0.62, fp(0.24, 0.46)), k=0.15)
    # ---- keep to the base
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.55) - Z).astype(np.float32)
    rad = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, np.where(Z < H + 0.4, rad - (R_top - 0.2), rad - (R_b - 0.15))).astype(np.float32)
    f.d -= fp(0.02, 0.05)
    f.fill_voids()
    parts = (bevel_base(D) + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


def _spike(a, b, r, tip, spin):
    """Six-sided spike of ice from a to b."""
    ax = _n(b - a)
    e1 = _n(np.cross(ax, (0.3, 1.0, 0.1)))
    e2 = np.cross(ax, e1)
    L = float(np.linalg.norm(b - a))

    def fn(X, Y, Z):
        d = [X - a[0], Y - a[1], Z - a[2]]
        t, x, y = (sum(e[i] * d[i] for i in range(3)) for e in (ax, e1, e2))
        g = np.max([x * math.cos(spin + k * math.pi / 3) + y * math.sin(spin + k * math.pi / 3) for k in range(6)], 0)
        w = r + (tip - r) * np.clip(t / L, 0, 1) ** 1.2
        return smax(g - w, np.maximum(-t, t - L), 0.12) * 0.85
    return Func(fn, np.minimum(a, b) - r - 0.2, np.maximum(a, b) + r + 0.2)


def measure_height(m):
    """Top of the skull between the horns above the base top (raised arm and block excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/abominable_yeti.py",
#  "items": [
#   {"id": "detail:abominable_yeti", "name": "Abominable Yeti", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 46.0, "preview": "dnd-minis/previews/detail/abominable_yeti.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["arctic", "mountain"],
#     "features": ["claws", "frozen breath", "helmet", "horns", "ice shelf", "icicles", "shaggy fur", "sword", "tusks"],
#     "pose": ["stooped on one fist, an ice block raised to throw"],
#     "race": ["yeti"],
#     "role": ["brute"],
#     "weapons": ["claws", "cold breath", "ice block"]}}
#  ]}
# ///

"""Crawling Claw (#1051), Tiny, 25 mm base: a hanged murderer's hand prowling over the desk of whoever woke it.

- Hand: a right hand standing on three hooked fingers and the thumb on a closed spellbook, forefinger lifted and feeling
  toward the viewer. Tendons and veins stand out over the back, the joints are creased, the nails have grown long, a
  sewn-up gash crosses the back of it, and a signet ring is still on the ring finger.
- Stump: a torn cuff of skin round the two bones of the forearm.
- Manacle: still riveted round the wrist, its broken chain trailing off the book and over the desk.
- Base: desk boards, the spellbook (raised bands, metal corners, clasps, page edges), a guttering candle, a spilt inkpot.

The hand is about three times life size, so that it fills a 25 mm base and every finger prints; the props are made to
its scale. The swarm (`swarm_of_crawling_claws`) shows the creature smaller. There is no SRD stat block. Original design.

Conventions: millimetres, Z up above the base top, the fingers point to -Y, the thumb is at +X.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smax, smin
from detailed.beacon_keeper import _cyl, _ring
from detailed.canine import _n
from detailed.loft import Loft, cord, no_specks
from detailed.undead import Tube

META = {"name": "Crawling Claw", "diam": 25.0, "size": "S", "height": 12.5, "color": (150, 160, 140)}
TAGS = {"category": "monster", "race": "crawling claw", "creature_type": "undead", "role": "necromancer's servant",
        "weapons": ["claws"], "gear": ["manacle", "signet ring", "spellbook", "candle", "inkpot"], "armor": "none",
        "features": ["severed hand", "wrist stump", "exposed bone", "stitched scar", "long nails", "broken chain"],
        "pose": "prowling over a spellbook on its fingertips, forefinger raised"}
INFO = {}
BOOK = 3.3  # top of the spellbook


def V(*p):
    return np.array(p, float)


def _finger(f, Q, r, sag=0.12):
    """Three bones through the joints Q (root, middle joint, last joint, tip); creased joints and a long nail."""
    fp = config.fdm_pick
    Q = [np.asarray(q, float) for q in Q]
    R = [r * 1.12, r * 1.04, r * 0.9, r * 0.72]
    for i in range(3):
        a, b = Q[i], Q[i + 1]
        f.add(Cone(a, b, R[i] * 0.95, R[i + 1] * 0.95), k=0.3)
    bend = _n(np.cross(Q[1] - Q[0], Q[2] - Q[1]))
    for i in (1, 2):
        a, b = _n(Q[i] - Q[i - 1]), _n(Q[i + 1] - Q[i])
        out = _n(a - b)
        f.add(Ellipsoid(Q[i] + out * 0.12, V(1.13, 1.05, 1.1) * R[i], np.stack([bend, out, np.cross(bend, out)], 1)), k=0.2)
        ax = _n(a + b)
        for t in (-0.42, 0.0, 0.42):  # creases over the joint
            c = Q[i] + ax * t * R[i]
            ps = [f.surface_point(c, _n(out + bend * e), t_max=2 * r) for e in (-0.9, -0.45, 0, 0.45, 0.9)]
            if all(p is not None for p in ps):
                f.sub(cord(ps, V(0.06, 0.13, 0.16, 0.13, 0.06) * fp(1, 0.8)), k=0.12)
    d = _n(Q[3] - Q[2])
    up = _n(_n(Q[2] - Q[1]) - d * (_n(Q[2] - Q[1]) @ d))
    N = Local(Q[3] + up * R[3] * 0.55 + d * 0.3, np.stack([np.cross(up, d), up, d], 1))
    f.sub(N.ell((0, 0.3, -0.55), (R[3] * 0.72, 0.2, 0.75)), k=0.1)  # nail bed
    f.add(N.ell((0, -0.02, 0.2), (R[3] * 0.68, fp(0.42, 0.55), 1.35), rot_matrix(10, 0, 0)), k=0.05)


def _hand(f, rng):
    fp = config.fdm_pick
    roots = [V(2.75, -2.5, 9.1), V(0.9, -3.3, 9.55), V(-1.15, -3.0, 9.3), V(-2.95, -1.9, 8.6)]  # fore, middle, ring, little
    wrist = V(0, 5.2, 9.3)
    # ---- palm: a lofted slab arched across, heel and ball of the thumb
    f.add(Loft([(0, 5.6, 9.35, 2.1, 1.5, 1.4), (0, 3.6, 9.0, 2.7, 1.45, 1.6), (0, 1.0, 8.9, 3.5, 1.4, 1.6), (0, -1.6, 8.9, 3.75, 1.35, 1.35), (0, -2.9, 8.9, 3.4, 1.1, 1.1)], V(0, 0, 1), n=20), k=0.2)
    f.add(Ellipsoid(V(2.5, 1.7, 7.7), (1.6, 2.7, 1.35), rot_matrix(0, 12, 22)), k=0.6)
    f.add(Ellipsoid(V(-2.3, 2.0, 7.8), (1.2, 2.8, 1.2), rot_matrix(0, 0, -8)), k=0.6)
    f.sub(Ellipsoid(V(0, 0.6, 6.4), (1.5, 2.6, 1.0)), k=0.6)
    fingers = [(roots[0], V(3.5, -6.3, 11.3), V(3.7, -8.3, 11.0), V(3.6, -9.6, 9.5)), (roots[1], V(1.0, -6.9, 9.4), V(0.9, -7.8, 6.3), V(0.7, -6.5, 4.15)),
               (roots[2], V(-1.7, -6.4, 9.0), V(-2.0, -7.1, 6.1), V(-1.9, -5.8, 4.1)), (roots[3], V(-4.2, -4.4, 8.0), V(-4.7, -5.2, 5.7), V(-4.3, -4.0, 4.0))]
    for Q, r in zip(fingers, (1.12, 1.15, 1.1, 0.95)):
        f.add(Sphere(Q[0], r * 1.25), k=0.45)
        f.add(Ellipsoid(Q[0] + (0, 0.1, 0.6), (r * 0.8, r, r * 0.75)), k=0.3)
        _finger(f, Q, r)
    f.add(Cone(V(2.2, 2.4, 7.9), V(5.2, -0.2, 7.5), 1.5, 1.3), k=0.5)
    _finger(f, (V(3.4, 1.4, 7.9), V(5.6, -0.6, 7.6), V(6.3, -2.9, 6.2), V(4.9, -4.3, 4.2)), 1.18)
    # ---- wrist and stump
    f.add(Loft([(0, 4.6, 9.3, 2.25, 1.55, 1.5), (0, 6.6, 9.7, 2.1, 1.6, 1.6), (0, 8.4, 10.2, 2.25, 1.85, 1.8), (0, 9.6, 10.5, 2.3, 1.95, 1.9)], V(0, 0, 1), n=16, cap=0.15), k=0.4)
    f.add(Sphere(V(-1.75, 5.1, 10.2), 0.85), k=0.35)  # knob of the ulna
    ax = _n(V(0, 1.2, 0.33))
    B = Local(V(0, 9.7, 10.55), np.stack([V(1, 0, 0), np.cross(ax, V(1, 0, 0)), ax], 1))
    f.sub(B.ell((0, 0, 0.5), (1.65, 1.3, 0.75)), k=0.15)
    n = fp(9, 6)
    for i in range(n):  # torn skin
        a = 2 * math.pi * i / n + 0.2
        c = V(1.95 * math.cos(a), 1.6 * math.sin(a), -0.6)
        f.add(B.cone(c, c * (1.06, 1.06, 0) + (0, 0, rng.uniform(0.0, 0.75)), fp(0.62, 0.75), fp(0.42, 0.65)), k=0.2)
    for x, y, l, r in ((-0.85, 0.05, 1.35, 0.66), (0.8, -0.1, 0.85, 0.74)):  # ulna and radius, sawn off
        f.add(B.cone((x, y, -1.5), (x, y, l - r * 0.6), r), k=0.05)
        f.add(_cyl(Local(B.p((x, y, 0)), B.R), -1.0, l, r * 1.05), k=0.05)
        if not config.FDM:
            f.sub(B.sphere((x, y, l + 0.05), r * 0.55), k=0.04)  # marrow
    # ---- tendons and veins over the back
    on = lambda x, y, d=0.0: (lambda p: None if p is None else p + (0, 0, d))(f.surface_point(V(x, y, 8.6), V(0, 0, 1), t_max=5))  # noqa: E731
    for q in roots:
        ps = [on(q[0] * k, y) for k, y in ((0.98, q[1] + 0.6), (0.75, -0.2), (0.5, 2.2), (0.3, 4.6))]
        if all(p is not None for p in ps):
            f.add(cord(ps, [0.4, 0.3, 0.26, 0.24]), k=0.35)
    for pts in (((2.6, 3.6), (2.5, 1.9), (1.9, 0.4), (1.9, -1.4)), ((1.95, 0.6), (0.9, -0.5), (-0.1, -1.7)), ((-1.8, 4.2), (-2.3, 2.6), (-1.9, 0.9), (-2.2, -0.8))):
        ps = [on(*p, -0.02) for p in pts]
        if all(p is not None for p in ps):
            f.add(cord(ps, [fp(0.24, 0.32)] * len(ps)), k=0.12)
    # ---- sewn-up gash across the back
    ps = [on(x, y) for x, y in ((-3.0, 1.7), (-2.0, 1.2), (-0.8, 1.15), (0.5, 0.7), (1.7, 0.75))]
    if all(p is not None for p in ps):
        f.sub(cord(ps, [0.16, 0.36, 0.4, 0.36, 0.16]), k=0.1)
        c = Loft([(*p, 1, 1, 1) for p in ps], None, n=30).c
        for i in (5, 12, 18, 25):
            t = _n(c[i + 1] - c[i - 1])
            w = _n(np.cross(V(0, 0, 1), t))
            a, b = on(*(c[i] + w * 0.75)[:2]), on(*(c[i] - w * 0.75)[:2])
            if a is not None and b is not None:
                f.add(cord([a, (a + b) / 2 + (0, 0, 0.12), b], [fp(0.23, 0.38)] * 3), k=0.05)
    # ---- signet ring
    q0, q1 = fingers[2][0], fingers[2][1]
    d = _n(q1 - q0)
    side = _n(np.cross(d, V(0, 0, 1)))
    R = Local(q0 * 0.4 + q1 * 0.6, np.stack([side, np.cross(d, side), d], 1))
    f.add(_ring(R, 0, 1.12, fp(0.36, 0.5)), k=0.04)
    s = 1 if R.R[2, 1] > 0 else -1
    f.add(R.ell((0, s * 1.4, 0), (0.85, 0.42, 0.75)), k=0.05)
    f.sub(R.ell((0, s * 1.88, 0), (0.45, 0.2, 0.38)), k=0.04)
    INFO["top"] = 11.3 + 1.2
    return wrist


def _link(f, c, d, n, L, w, r):
    """One oval chain link centred on c, long along d, lying in the plane with normal n."""
    d = _n(d)
    n = _n(n - d * float(n @ d))
    s = np.cross(n, d)
    ps = [c + d * L * math.cos(t) + s * w * math.sin(t) for t in np.linspace(0, 2 * math.pi, 21)]
    f.add(Tube(ps, [r] * 21), k=0.03)


def _manacle(f):
    fp = config.fdm_pick
    ax = _n(V(0, 1.0, 0.24))
    K = Local(V(0, 7.2, 9.85), np.stack([V(1, 0, 0), np.cross(ax, V(1, 0, 0)), ax], 1))

    def band(X, Y, Z):
        x, y, z = X - K.c[0], Y - K.c[1], Z - K.c[2]
        q = [K.R[0, i] * x + K.R[1, i] * y + K.R[2, i] * z for i in range(3)]
        rim = 0.2 * np.clip((np.abs(q[2]) - 0.45) / 0.15, 0, 1)
        r = (np.hypot(q[0] / 2.62, q[1] / 2.2) - 1) * 2.3
        return smax(r - rim, np.abs(q[2]) - 1.05, 0.3) * 0.9
    f.add(Func(band, K.c - 3.4, K.c + 3.4), k=0.03)
    for x in (-1, 1):  # hinge and riveted lug
        f.add(Cone(K.p((x * 2.85, 0, -0.95)), K.p((x * 2.85, 0, 0.95)), 0.55), k=0.06)
    for a in (35, 90, 145):
        a = math.radians(a)
        f.add(K.sphere((2.68 * math.cos(a), 2.26 * math.sin(a), 0), fp(0.36, 0.48)), k=0.04)
        f.add(K.sphere((2.68 * math.cos(a), -2.26 * math.sin(a), 0), fp(0.36, 0.48)), k=0.04)
    # chain: from the lug down behind the book, along the desk, ending in a broken link
    path = [K.p((2.95, 0, 0)), V(4.9, 7.6, 8.4), V(5.9, 7.7, 6.0), V(6.4, 7.4, 3.4), V(7.2, 6.4, 1.35), V(8.7, 4.4, 0.95), V(9.5, 2.0, 0.95), V(9.2, -0.4, 0.95), V(8.1, -2.2, 0.95)]
    c = Loft([(*p, 1, 1, 1) for p in path], None, n=120).c
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(c, axis=0), axis=1))]
    at = lambda t: V(*[np.interp(t, L, c[:, i]) for i in range(3)])  # noqa: E731
    step = 1.62
    n = int(L[-1] / step)
    for i in range(n):
        t = 0.6 + i * step
        d = _n(at(t + 0.4) - at(t - 0.4))
        flat = V(0, 0, 1) if abs(d[2]) < 0.75 else V(0, 1, 0)
        nrm = flat if i % 2 else np.cross(d, flat)
        _link(f, at(t), d, nrm + d * 0.01, 1.12, 0.68, fp(0.36, 0.5))


def _book(f, n3):
    """Closed spellbook lying on the desk: spine on its right (-x), clasps at +x."""
    fp = config.fdm_pick
    K = Local(V(0.1, 0.2, 0.0), rot_matrix(0, 0, -7))
    hx, hy = 5.6, 7.3
    leather = lambda p: Displace(p, lambda X, Y, Z: 0.05 * n3(X, Y, Z), 0.06)  # noqa: E731
    f.add(leather(K.box((0, 0, 0.45), (hx, hy, 0.4), 0.2)), k=0.02)
    f.add(leather(K.box((0, 0, BOOK - 0.4), (hx, hy, 0.4), 0.2)), k=0.02)

    def pages(X, Y, Z):
        x, y = X - K.c[0], Y - K.c[1]
        u, v = K.R[0, 0] * x + K.R[1, 0] * y, K.R[0, 1] * x + K.R[1, 1] * y
        d = np.maximum(np.maximum(np.abs(u) - hx + 0.5, np.abs(v) - hy + 0.55), np.maximum(0.5 - Z, Z - BOOK + 0.5))
        return d + fp(0.06, 0.05) * np.cos(Z * 2 * math.pi / fp(0.5, 0.65) + 0.5 * n3(X, Y, 0 * Z))
    f.add(Func(pages, K.c - (10, 10, 0.2), K.c + (10, 10, BOOK)), k=0.0)
    f.add(Loft([(*K.p((-hx, -hy, BOOK / 2)), 0.75, 1.6, 1.6), (*K.p((-hx, 0, BOOK / 2)), 0.75, 1.6, 1.6), (*K.p((-hx, hy, BOOK / 2)), 0.75, 1.6, 1.6)], V(0, 0, 1), n=8, cap=0.15), k=0.05)
    for y in (-5.0, -1.7, 1.7, 5.0):  # raised bands
        f.add(Loft([(*K.p((-hx, y - 0.42, BOOK / 2)), 0.98, 1.72, 1.6), (*K.p((-hx, y + 0.42, BOOK / 2)), 0.98, 1.72, 1.6)], V(0, 0, 1), n=4, cap=0.2), k=0.05)
    for y in (-1, 1):  # metal corners with a stud
        f.add(K.box((hx - 0.85, y * (hy - 0.85), BOOK - 0.35), (1.0, 1.0, 0.52), 0.12), k=0.02)
        f.add(K.box((hx - 0.85, y * (hy - 0.85), 0.5), (1.0, 1.0, 0.5), 0.12), k=0.02)
        f.add(K.sphere((hx - 0.85, y * (hy - 0.85), BOOK + 0.12), 0.42), k=0.05)
        f.add(K.box((-hx + 1.0, y * (hy - 0.85), BOOK - 0.35), (0.9, 1.0, 0.52), 0.12), k=0.02)
        f.add(K.sphere((-hx + 1.0, y * (hy - 0.85), BOOK + 0.12), 0.42), k=0.05)
        f.add(K.box((hx, y * 3.4, BOOK / 2), (0.45, 0.75, BOOK / 2 + 0.1), 0.15), k=0.02)  # clasps
        f.add(K.sphere((hx + 0.45, y * 3.4, BOOK / 2), 0.4), k=0.05)
    r = fp(0.16, 0.22)  # circle and seven-pointed star tooled in the cover, under the hand
    ps = [K.p((4.0 * math.sin(a), 0.2 + 5.2 * math.cos(a), BOOK)) for a in np.linspace(0, 2 * math.pi, 49)]
    f.sub(Tube(ps, [r] * 49), k=0.03)
    st = [K.p((3.8 * math.sin(3 * i * 2 * math.pi / 7), 0.2 + 5.0 * math.cos(3 * i * 2 * math.pi / 7), BOOK)) for i in range(8)]
    f.sub(Tube(st, [r] * 8), k=0.03)


def _candle(f, x, y, rng):
    fp = config.fdm_pick
    K = Local(V(x, y, 0.2), np.eye(3))
    f.add(_cyl(K, 0, 0.75, 2.0, 1.85), k=0.05)
    f.add(_ring(K, 0.75, 1.85, fp(0.32, 0.5)), k=fp(0.04, 0.2))
    f.add(_cyl(K, 0.3, 9.0, 1.25, 1.15), k=0.15)
    f.add(_ring(K, 9.0, 0.88, 0.42), k=0.15)
    for i in range(8):  # wax running down
        a = 2 * math.pi * i / 8 + rng.uniform(-0.2, 0.2)
        L = rng.uniform(2.5, 7.6)
        d = V(math.cos(a), math.sin(a), 0)
        f.add(cord([K.p(d * 1.0 + (0, 0, 9.2)), K.p(d * 1.25 + (0, 0, 8.4)), K.p(d * 1.3 + (0, 0, 9 - L * 0.6)), K.p(d * 1.32 + (0, 0, 9 - L))], [0.36, 0.36, 0.36, 0.5]), k=0.12)
    rows = [(0, 0, 9.0, 0.42), (0, 0, 10.0, 0.6), (0.1, -0.05, 10.8, 0.72), (0.3, -0.1, 11.9, 0.48), (0.15, 0, 13.0, fp(0.28, 0.48))]
    f.add(Loft([(*K.p(q[:3]), q[3], q[3], q[3]) for q in rows], V(0, 1, 0), n=14, cap=1.0), k=0.1)


def _inkpot(f):
    fp = config.fdm_pick
    K = Local(V(-7.5, -6.2, 1.55), rot_matrix(0, 0, 38) @ rot_matrix(90, 0, 0))  # on its side, mouth to the viewer
    f.add(_cyl(K, -1.5, 0.7, 1.45, rnd=0.3), k=0.05)
    f.add(_cyl(K, 0.3, 1.7, 1.2, 0.75), k=0.15)
    f.add(_ring(K, 1.8, 0.72, 0.36), k=0.05)
    f.sub(_cyl(K, 1.75, 2.6, fp(0.5, 0.42)), k=0.05)
    m = K.p((0, -0.9, 2.2))
    for dx, dy, a, b in ((0.0, -0.1, 1.2, 0.95), (1.3, -0.9, 1.7, 0.9), (3.2, -1.3, 1.6, 0.8), (4.9, -1.0, 0.85, 0.6)):  # the spill
        f.add(Ellipsoid(V(m[0] + dx, m[1] + dy, 0.35), (a, b, fp(0.42, 0.5))), k=0.4)


def _desk(f, R_top, seed):
    """Desk boards with grain, two joints and pegs."""
    n1 = Noise2(1.0, seed)

    def fn(X, Y, Z):
        X, Y = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
        b = X / 5.8 + 0.42
        e = (0.5 - np.abs(b - np.floor(b) - 0.5)) * 5.8
        h = 0.42 - 0.34 * np.clip(1 - (e - 0.12) / 0.2, 0, 1) + 0.05 * (np.floor(b) % 2)
        w = X * 5.2 + 1.6 * n1(X * 0.45, Y * 0.12) + np.floor(b) * 2
        h = h + 0.055 * np.sin(w) + 0.04 * np.sin(2.3 * w + 1)
        return (Z - (h * np.clip((R_top - 0.2 - np.hypot(X, Y)) / 0.6, 0, 1) - 0.12)) * 0.8
    f.add(Func(fn, (-R_top, -R_top, -0.6), (R_top, R_top, 1.0)))


def build(seed=1051):
    INFO.clear()
    fp = config.fdm_pick
    rng = np.random.default_rng(seed)
    R_b, H, R_top = base_dims(META["diam"])
    f = Field((-R_b, -R_b, -0.6), (R_b, R_b, 15.5), config.vox(0.085))
    n3 = Noise3(0.7, seed)
    _hand(f, rng)
    skin = np.abs(f.d) < 0.7  # dead, dry skin
    X, Y, Z = f.grid()
    P = [np.broadcast_to(A, f.d.shape)[skin] for A in (X, Y, Z)]
    f.d[skin] += (fp(0.035, 0.02) * n3(*P)).astype(np.float32)
    _manacle(f)
    g = Field(f.lo, f.lo + (f.n - 1) * f.h, f.h)
    _desk(g, R_top, seed)
    _book(g, n3)
    _candle(g, -8.3, 4.9, rng)
    _inkpot(g)
    f.d = smin(f.d, g.d, 0.08).astype(np.float32)
    f.d -= fp(0.02, 0.08)
    rad = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - Z)
    f.d = np.maximum(f.d, np.where(Z < 0.4, rad - (R_top - 0.15), rad - (R_b - 0.15))).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    INFO["voids"] = f.fill_voids()
    m = bevel_base(META["diam"]) + f.to_manifold().translate((0, 0, H))
    parts = sorted(m.decompose(), key=lambda q: -q.volume())
    INFO["dropped"] = [(round(q.volume(), 3), [round(c, 1) for c in q.bounding_box()]) for q in parts[1:]]
    print(INFO)
    if parts[1:] and parts[1].volume() > 0.1 and config.QUALITY == "print":
        raise RuntimeError("detached piece")
    return no_specks(parts[0].simplify(config.vox(0.004)))


def measure_height(m):
    """Top of the raised forefinger's knuckle above the base top (the candle excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/crawling_claw.py",
#  "items": [
#   {"id": "detail:crawling_claw", "name": "Crawling Claw", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 12.5, "preview": "dnd-minis/previews/detail/crawling_claw.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["laboratory", "ruins", "shadowfell", "tomb", "urban"],
#     "features": ["broken chain", "exposed bone", "long nails", "severed hand", "stitched scar", "wrist stump"],
#     "gear": ["candle", "inkpot", "manacle", "signet ring", "spellbook"],
#     "pose": ["prowling over a spellbook on its fingertips, forefinger raised"],
#     "race": ["crawling claw"],
#     "role": ["necromancer's servant"],
#     "weapons": ["claws"]}}
#  ]}
# ///

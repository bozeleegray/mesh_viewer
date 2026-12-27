"""Court Herald (#1723), Medium NPC, 25 mm base: a half-elf herald sounding a guest's arrival on the long trumpet.

- Pose: weight on the left leg, head turned and tipped back, cheeks full, the trumpet raised in the left hand, the right
  fist on the hip.
- Dress: a tabard open at the sides, quartered with lilies and towers in relief front and back; hose, soft pointed
  shoes, puffed sleeves with tight cuffs; a soft cap with a long plume over swept-back hair and pointed ears.
- Gear: long trumpet with a swallow-tailed banner, a scroll case on the hip.
- Base: palace paving with inlaid lozenges, a banner pole with a hanging pennant, a rose thrown from the crowd.

No Court Herald in the SRD: hit points of the Noble, the stand-in named in the issue.
Conventions: millimetres, Z up above the base top, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Sphere, rot_matrix, smax
from detailed.beacon_keeper import _cyl, _hand, _ring
from detailed.canine import _n
from detailed.loft import Loft, cord, lock, no_specks

META = {"name": "Court Herald", "diam": 25.0, "size": "M", "height": 26.4, "color": (92, 108, 150)}
TAGS = {"category": "npc", "race": "half-elf", "creature_type": "humanoid", "role": "herald",
        "weapons": [], "gear": ["long trumpet", "scroll case"], "armor": "none",
        "features": ["tabard", "heraldry", "feathered cap", "pointed ears", "trumpet banner", "banner pole", "rose"],
        "pose": "sounding a raised trumpet, fist on the hip"}
INFO = {}


def V(*p):
    return np.array(p, float)


def axes(w, hint):
    """Rotation matrix whose third column is w and whose second is as near to `hint` as it can be."""
    w = _n(w)
    v = _n(np.asarray(hint, float) - w * float(np.dot(hint, w)))
    return np.stack([np.cross(v, w), v, w], 1)


HEAD = Local(V(0.15, 0.0, 23.3), rot_matrix(0, 0, 44) @ rot_matrix(-25, 0, 0), 1.0)
LIPS = HEAD.p((0, -2.2, -1.2))
AIM = _n(V(0.55, -0.48, 0.68))                                                                            # the trumpet points along this
FLAT = _n(np.cross(AIM, V(0, 0, 1)))                                                                      # across the hanging banner


# ------------------------------------------------------------------ relief on cloth
def lily(f, at, n, s):
    """Fleur-de-lis; at(x, z) gives the point on the cloth, n(x) is which way is out."""
    fp = config.fdm_pick
    t, r = fp(0.26, 0.36), fp(0.3, 0.42)
    f.add(Loft([(*at(0, z * s), t, w * s, w * s) for z, w in ((-0.55, 0.3), (0.35, 0.62), (1.0, 0.45), (1.6, 0.16))], V(1, 0, 0), n=12, blade=True), k=0.04)
    for x in (-1, 1):
        f.add(cord([at(x * u * s, z * s) for u, z in ((0.22, -0.5), (0.55, 0.35), (1.05, 0.75), (1.35, 0.3))], [r * 0.9, r, r, r]), k=0.04)
        f.add(cord([at(x * u * s, z * s) for u, z in ((0.1, -0.6), (0.4, -1.05), (0.75, -1.2))], [r, r, r * 0.9]), k=0.04)
    f.add(cord([at(0, -0.6 * s), at(0, -1.5 * s)], [r, r]), k=0.04)
    f.add(cord([at(-0.75 * s, -0.58 * s), at(0, -0.58 * s), at(0.75 * s, -0.58 * s)], [r] * 3), k=0.03)


def tower(f, at, n, s):
    """Castle tower with three merlons, a door and a wider foot."""
    h = config.fdm_pick(0.3, 0.42)

    def block(x, z, w, t, op=f.add, d=h):
        q = n(x)
        op(Box(at(x * s, z * s), (w * s, d, t * s), 0.06, np.stack([np.cross(q, V(0, 0, 1)), q, V(0, 0, 1)], 1)), k=0.03)
    block(0, -0.2, 0.72, 1.05)
    block(0, -1.2, 1.0, 0.28)
    block(0, 0.75, 1.0, 0.28)
    for x in (-0.76, 0, 0.76):
        block(x, 1.25, 0.24, 0.3)
    q = n(0)
    f.sub(Cone(at(0, -1.0 * s) + q * h, at(0, -0.45 * s) + q * h, config.fdm_pick(0.24, 0.26)), k=0.03)


# ------------------------------------------------------------------ body
Z_T = (6.0, 9.0, 12.4, 15.0, 17.2, 18.8, 19.8)                                                            # tabard: depth in front and behind
T_F = PchipInterpolator(Z_T, (4.3, 3.7, 3.05, 3.35, 3.2, 2.35, 1.5))
T_B = PchipInterpolator(Z_T, (4.6, 4.0, 3.35, 3.2, 3.2, 2.6, 1.8))
T_Y = 0.5
T_W = PchipInterpolator(Z_T, (4.0, 3.55, 3.1, 3.2, 3.2, 2.9, 2.3))                                        # half width of a panel


def cloth_y(x, z, sg):
    """Outer face of the tabard; sg = -1 in front, 1 behind. Soft folds deepen toward the hem."""
    zz = np.clip(z, Z_T[0], Z_T[-1])
    dep = (T_F if sg < 0 else T_B)(zz)
    fold = 0.24 * np.cos(2.35 * x + 0.5 * sg) * np.clip((11.5 - zz) / 5, 0, 1)
    return T_Y + sg * (dep * np.sqrt(np.clip(1 - (x / 7.0) ** 2, 0.05, 1)) + fold)


def legs(f):
    for hp, kn, an, yaw in ((V(-1.5, 0.5, 11.4), V(-2.6, -1.3, 6.6), V(-3.1, -1.2, 1.5), -30), (V(1.6, 0.5, 11.4), V(1.9, 0.0, 6.5), V(1.8, 1.2, 1.5), 16)):
        f.add(cord([hp, (hp + kn) / 2 + V(0, -0.15, 0), kn], [2.0, 1.72, 1.28]), k=0.3)
        ax = _n(an - kn)
        f.add(cord([kn, kn + ax * 1.7 + V(0, 0.35, 0), an], [1.25, 1.3, 0.86]), k=0.2)
        f.add(Ellipsoid(kn + V(0, -0.55, 0), (0.85, 0.75, 0.95)), k=0.35)
        S = Local(V(an[0], an[1], 0.25), rot_matrix(0, 0, yaw))
        f.add(S.ell((0, -1.2, 0.75), (1.1, 2.0, 0.85)), k=0.35)                                           # soft shoe, drawn out to a point
        f.add(cord([S.p(p) for p in ((0, -2.2, 0.55), (0, -3.2, 0.6), (0, -3.9, 1.05))], [0.75, 0.55, config.fdm_pick(0.38, 0.52)]), k=0.25)
        f.add(S.ell((0, 0.3, 0.8), (1.0, 1.1, 1.05)), k=0.3)
        f.add(S.box((0, -0.9, 0.05), (1.05, 2.1, 0.25), 0.22), k=0.08)
        B = Local(an + V(0, 0, 0.45), axes(ax, (0, -1, 0)))
        f.add(_ring(B, 0, 0.95, 0.3), k=0.08)                                                             # turned-down top
        f.add(B.sphere((0, 1.2, 0), 0.36), k=0.05)


def clothes(f):
    fp = config.fdm_pick
    f.add(Loft([(0, 0.5, 9.8, 2.9, 2.4, 2.5), (0, 0.4, 12.4, 2.6, 2.3, 2.3), (0, 0.4, 15.0, 3.2, 2.8, 2.5), (0, 0.5, 17.2, 3.6, 2.7, 2.6),
                (0, 0.7, 18.7, 3.0, 1.9, 2.0), (0, 0.7, 19.9, 1.7, 1.5, 1.5)], V(0, -1, 0), n=24, cap=0.3), k=0.25)
    # doublet skirt under the open sides
    f.add(Loft([(0, 0.5, 8.6, 3.3, 2.7, 2.9), (0, 0.5, 11.6, 2.8, 2.4, 2.4)], V(0, -1, 0), n=8, cap=0.15), k=0.2)
    th = fp(1.1, 1.45)
    for sg in (-1, 1):
        def panel(X, Y, Z, sg=sg):
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            d = sg * (Y - cloth_y(X, Z, sg))
            d = np.maximum(d, -d - th / np.sqrt(np.clip(1 - (X / 7.0) ** 2, 0.3, 1))) * 0.85         # as thick at the slanting sides
            d = smax(d, np.abs(X) - T_W(np.clip(Z, Z_T[0], Z_T[-1])), 0.5)
            return smax(smax(d, 6.0 - Z, 0.2), Z - 19.4, 0.3)
        lo = V(-4.6, -5.4 if sg < 0 else 0.4, 5.6)
        f.add(Func(panel, lo, V(4.6, 0.4 if sg < 0 else 6.2, 19.8)), k=0.08)
        P = lambda x, z, sg=sg: V(x, float(cloth_y(x, z, sg)), z)  # noqa: E731
        edge = [P(-(float(T_W(z)) - 0.25), z) for z in np.linspace(18.6, 6.35, 12)] + [P(x, 6.3) for x in np.linspace(-3.2, 3.2, 9)]
        edge += [P(float(T_W(z)) - 0.25, z) for z in np.linspace(6.35, 18.6, 12)]
        f.add(cord(edge, [fp(0.34, 0.48)] * len(edge)), k=0.06)                                           # braid round the edge
        f.add(cord([P(0, z) for z in np.linspace(6.4, 17.6, 14)], [fp(0.22, 0.32)] * 14), k=0.05)         # the quarters
        f.add(cord([P(x, 12.2) for x in np.linspace(-2.9, 2.9, 11)], [fp(0.22, 0.32)] * 11), k=0.05)
        out = lambda x, sg=sg: V(0, sg, 0)  # noqa: E731
        for cx, cz, fig, s in ((-1.62, 15.2, lily, 0.98), (1.62, 15.2, tower, 1.05), (-1.8, 9.3, tower, 1.12), (1.8, 9.3, lily, 1.08)):
            if sg > 0:
                cx = -cx
            fig(f, lambda x, z, cx=cx, cz=cz: P(cx + x, cz + z), out, s)
    # collar with a chain and badge of office
    M = Local(V(0, 0.65, 19.7), rot_matrix(8, 0, 0))
    f.add(_ring(M, 0.1, 1.75, 0.55), k=0.12)
    f.add(_ring(M, 0.85, 1.6, 0.42), k=0.08)
    # scroll case at the right hip, on a strap from under the tabard
    a, b = V(-4.3, -1.9, 8.2), V(-3.9, 1.9, 9.6)
    K = Local(a, axes(b - a, (0, 0, 1)))
    L = float(np.linalg.norm(b - a))
    f.add(_cyl(K, -1.0, L + 1.0, 0.92), k=0.05)
    for z in (-0.6, 0.6, L - 0.4, L + 0.6):
        f.add(_ring(K, z, 0.88, 0.26), k=0.04)
    f.add(K.sphere((0, 0, -1.1), 0.62), k=0.15)
    f.add(K.sphere((0, 0, L + 1.1), 0.62), k=0.15)
    for z in (0.6, L - 0.4):
        p = K.p((0, 0, z))
        f.add(cord([p + V(0, 0, 0.6), p + V(0.5, 0.1, 1.9), V(-2.6, p[1] * 0.7, 11.8)], [fp(0.36, 0.52)] * 3), k=0.1)


def grip(f, g, axis, fwd, palm, s):
    """Fist round a bar through g along `axis`; returns the wrist."""
    axis = _n(axis)
    fw = _n(fwd - axis * float(fwd @ axis))
    pn = np.cross(axis, fw)
    pn = pn if float(pn @ palm) > 0 else -pn
    c = g - fw * 0.5 - pn * 0.98
    wr = c - fw * 1.35
    _hand(f, wr, c, fw, pn, s, (25, 75, 75), 0.02, 1 if float(np.cross(pn, fw) @ axis) > 0 else -1, (45, 40))
    return wr


def arms(f):
    fp = config.fdm_pick
    g = LIPS + AIM * 3.4
    wl = grip(f, g, AIM, V(-0.35, -0.25, 1.0), V(0.2, -0.5, 0.2), 0.62)
    hr = V(-3.95, 0.0, 12.9)
    wr = V(-4.95, 0.75, 13.35)
    _hand(f, wr, hr, V(0.75, -0.6, -0.35), V(0.25, 0.7, -0.6), 0.62, (30, 70, 70), 0.02, 1, (35, 30))
    for sh, el, w in ((V(3.3, 0.7, 18.2), V(6.6, -0.9, 19.0), wl), (V(-3.3, 0.7, 18.2), V(-7.3, 2.0, 15.6), wr)):
        ax, up = _n(w - el), _n(el - sh)
        f.add(Sphere(sh, 1.75), k=0.5)
        f.add(Cone(sh, el, 1.5, 1.3), k=0.3)
        m = sh + (el - sh) * 0.52                                                                         # puffed and slashed upper sleeve
        B = Local(m, axes(up, (0, 0, 1)))

        def puff(X, Y, Z, B=B):
            q = [sum(B.R[j, i] * d for j, d in enumerate((X - B.c[0], Y - B.c[1], Z - B.c[2]))) for i in range(3)]
            r = np.sqrt((q[0] / 1.95) ** 2 + (q[1] / 1.95) ** 2 + (q[2] / 1.85) ** 2)
            return (r - 1) * 1.6 + fp(0.2, 0.17) * np.cos(9 * np.arctan2(q[1], q[0])) * np.clip(1.2 - np.abs(q[2]) / 1.6, 0, 1)
        f.add(Func(puff, m - 2.4, m + 2.4), k=0.15)
        f.add(_ring(Local(m + up * 1.55, B.R), 0, 1.3, 0.32), k=0.06)
        f.add(Sphere(el, 1.32), k=0.2)
        f.add(Cone(el, w - ax * 0.4, 1.3, 0.98), k=0.2)
        C = Local(w, axes(ax, up))
        f.add(_cyl(C, -1.7, -0.35, 1.12, 1.4, 0.15), k=0.06)                                              # cuff
        f.add(_ring(C, -0.45, 1.25, 0.3), k=0.05)
        for z in (-2.2, -3.0):
            f.add(C.sphere((0, -1.05, z), fp(0.3, 0.46)), k=0.05)
        inn = _n(-up + ax)
        side = _n(np.cross(ax, up))
        for j in (-1, 1):
            p = [f.surface_point(el - inn * 0.1 + ax * (0.9 + 0.5 * j), _n(inn + side * e), t_max=3.0) for e in (-0.9, -0.45, 0, 0.45, 0.9)]
            if all(o is not None for o in p):
                f.sub(cord(p, [0.08, 0.16, 0.2, 0.16, 0.08]), k=0.15)


def trumpet(f):
    fp = config.fdm_pick
    K = Local(LIPS, axes(AIM, (0, 0, 1)))
    f.add(_cyl(K, -0.4, 0.5, 0.62, 0.8, 0.1), k=0.05)                                                     # mouthpiece
    f.add(_cyl(K, 0.4, 1.3, 0.75, 0.45, 0.1), k=0.05)
    r = fp(0.5, 0.58)
    f.add(cord([K.p((0, 0, z)) for z in (0.8, 3.5, 6.0, 8.0)], [r, r, r * 1.05, r * 1.25]), k=0.05)
    for z in (1.8, 8.3):
        f.add(_ring(K, z, r, 0.32), k=0.05)
    z = np.array([7.7, 8.7, 9.5, 10.2, 10.7])
    p = PchipInterpolator(z, (r * 1.15, 0.85, 1.15, 1.6, 2.05))

    def fn(X, Y, Z):
        q = [sum(K.R[j, i] * d for j, d in enumerate((X - K.c[0], Y - K.c[1], Z - K.c[2]))) for i in range(3)]
        rr, pr = np.hypot(q[0], q[1]), p(np.clip(q[2], z[0], z[-1]))
        d = smax((rr - pr) * 0.75, np.maximum(z[0] - q[2], q[2] - z[-1]), 0.1)
        return smax(d, -np.maximum((rr - pr + fp(0.66, 0.84)) * 0.75, 9.4 - q[2]), 0.35)
    c = K.p((0, 0, 9.5))
    f.add(Func(fn, c - 3, c + 3), k=0.05)
    f.add(_ring(K, 10.55, 1.95, fp(0.36, 0.5)), k=0.08)
    # banner: hangs plumb from the tube, swallow-tailed, swinging a little
    u = _n(V(AIM[0], AIM[1], 0))
    slope = AIM[2] / math.hypot(AIM[0], AIM[1])
    o = K.p((0, 0, 5.0))
    w, drop, t = 3.0, 8.2, fp(0.9, 1.25)

    def sway(a, h):
        return 0.4 * np.sin(1.25 * a + 0.35 * h) * np.clip(h / 5, 0, 1) + 0.03 * h

    def sheet(X, Y, Z):
        a = (X - o[0]) * u[0] + (Y - o[1]) * u[1]
        n = (X - o[0]) * FLAT[0] + (Y - o[1]) * FLAT[1]
        h = o[2] + a * slope - Z                                                                          # below the tube
        d = (np.abs(n - sway(a, h)) - t / 2) * 0.85
        d = smax(d, np.abs(a - w / 2) - w / 2, 0.15)
        tail = h - drop + 2.2 * (1 - np.abs(a - w / 2) / (w / 2))
        return smax(d, np.maximum(tail * 0.65, 0.1 - h), 0.15)
    f.add(Func(sheet, o + V(-1.5, -4.6, -9.5), o + V(4.6, 1.6, 4.2)), k=0.05)

    def at(a, h, side):
        return o + u * a + V(0, 0, a * slope - h) + FLAT * (float(sway(a, h)) + side * t / 2)
    for side in (-1, 1):
        mid = lambda x, zz, side=side: at(w / 2 + x, 3.5 - zz + 0.8 * x, side)  # noqa: E731
        f.add(Loft([(*mid(0, zz), fp(0.26, 0.36), q, q) for zz, q in ((-0.5, 0.25), (0.3, 0.5), (0.85, 0.38), (1.35, 0.16))], u, n=12, blade=True), k=0.04)
        lily_n = lambda x, side=side: FLAT * side  # noqa: E731
        lily(f, mid, lily_n, 0.84)
        e = [at(0.25, h, side) for h in (0.6, 3, 5, 7.6)] + [at(w / 2, 5.9, side)] + [at(w - 0.25, h, side) for h in (7.6, 5, 3, 0.6)]
        for a, b in zip(e[:-1], e[1:]):
            f.add(Cone(a, b, fp(0.28, 0.42)), k=0.05)
    for a in (0.5, w - 0.5):                                                                              # ties
        q = o + u * a + V(0, 0, a * slope)
        f.add(_ring(Local(q, K.R), 0, r, 0.36), k=0.08)
    for a in (0.2, w - 0.2):                                                                              # tassels
        q = at(a, drop - 0.1, 0)
        f.add(Sphere(q, fp(0.42, 0.52)), k=0.1)
        f.add(Cone(q, q - V(0, 0, 1.0), fp(0.36, 0.5), fp(0.5, 0.58)), k=0.06)


def head(f):
    fp = config.fdm_pick
    K = HEAD
    E, C = K.ell, K.cone
    f.add(Cone(V(0, 0.7, 19.0), K.p((0, 0.5, -1.6)), 1.35, 1.3), k=0.3)
    f.add(E((0, 0.25, 0.5), (1.95, 2.2, 2.3)), k=0.35)
    f.add(E((0, -0.65, -1.2), (1.45, 1.4, 1.4)), k=0.45)
    f.add(E((0, -1.65, -2.15), (0.62, 0.55, 0.5)), k=0.35)
    for x in (-1, 1):
        f.add(E((x * 1.1, -1.35, -1.0), (0.78, 0.8, 0.8)), k=0.45)                                      # cheeks full of air
        f.sub(E((x * 0.82, -2.1, 0.42), (0.55, 0.42, 0.34)), k=0.12)
        f.add(K.sphere((x * 0.78, -1.68, 0.4), 0.42), k=0.02)
        f.add(cord([K.p(p) for p in ((x * 0.3, -2.1, 0.86), (x * 0.85, -2.12, 1.18), (x * 1.5, -1.6, 0.98))], [0.2, 0.26, 0.18]), k=0.08)
        f.add(cord([K.p(p) for p in ((x * 0.4, -1.98, 0.6), (x * 0.82, -2.02, 0.74), (x * 1.3, -1.6, 0.55))], [0.13, 0.16, 0.13]), k=0.06)
        # pointed ear
        f.add(Loft([(*K.p(p), t, w, w) for p, t, w in (((x * 1.8, -0.1, -0.6), 0.34, 0.45), ((x * 2.15, 0.15, 0.15), 0.38, 0.72), ((x * 2.6, 0.65, 1.0), 0.36, 0.55), ((x * 3.05, 1.2, 1.9), fp(0.3, 0.46), fp(0.3, 0.46)))],
                   K.R @ V(0, 1, -0.4), n=12, blade=True), k=0.1)
        f.sub(cord([K.p(p) for p in ((x * 2.3, -0.35, 0.0), (x * 2.65, 0.15, 0.75))], [0.22, 0.12]), k=0.08)
    f.add(C((0, -2.0, 0.6), (0, -2.65, -0.3), 0.26, 0.38), k=0.14)
    f.add(E((0, -2.2, -0.42), (0.52, 0.38, 0.25)), k=0.1)
    f.add(E((0, -2.0, -1.2), (0.7, 0.45, 0.42)), k=0.12)
    # hair, swept back over the ears to the collar
    f.add(E((0, 0.7, 0.4), (2.1, 2.05, 2.2)), k=0.1)
    for j, (z, n, L) in enumerate(((-0.7, 8, 2.8), (0.5, 9, 3.4))):
        for i in range(n):
            a = math.radians(-88 + 176 * i / (n - 1))
            d = V(math.sin(a), 0.35 + math.cos(a), 0)
            p = K.p((2.0 * math.sin(a), 0.7 + 1.95 * math.cos(a), z + 0.3 * abs(math.sin(a))))
            f.add(lock(p, K.R @ _n(V(0.5 * d[0], 0.6, -0.9)), L, 0.55, K.R @ V(math.cos(a), -math.sin(a), 0), _n(K.R @ V(0.35 * d[0], 0.55 * d[1], 0) + V(0, 0, -0.9)), t=0.4, wob=0.1 * (-1) ** i), k=0.1)
    # soft cap, pulled down to his right, with a badge and a long plume
    M = Local(K.p((0.0, 0.35, 1.45)), K.R @ rot_matrix(-8, -9, 0))
    f.add(M.ell((-0.35, 0.15, 0.85), (2.95, 2.95, 1.25)), k=0.05)
    for i in range(12):
        a = 2 * math.pi * i / 12
        f.sub(cord([M.p((-0.35 + r * math.cos(a), 0.15 + r * math.sin(a), z)) for r, z in ((2.9, 0.75), (2.45, 1.65), (1.3, 2.1))], [0.17, 0.15, 0.06]), k=0.12)
    f.add(M.sphere((-0.35, 0.15, 2.1), 0.45), k=0.1)
    f.add(_ring(M, 0.1, 2.1, 0.45, sq=1.06), k=0.05)
    b = M.p((1.75, -1.75, 0.35))
    f.add(Sphere(b, 0.68), k=0.05)
    Q = [b] + [M.p(p) for p in ((2.5, -0.6, 2.2), (2.6, 1.3, 3.3), (2.1, 3.5, 3.2), (1.3, 5.2, 1.7), (0.8, 5.6, 0.2))]
    up = M.R @ V(1, 0, 0.35)
    A = Loft([(*p, fp(0.42, 0.56), w, w) for p, w in zip(Q, (0.45, 0.6, 0.75, 0.8, 0.7, 0.45))], up, n=22, blade=True)
    f.add(A, k=0.06)
    f.add(cord(Q, [fp(0.5, 0.62), 0.55, 0.55, 0.52, 0.5, 0.5]), k=0.05)
    for t in np.linspace(0.12, 0.97, fp(12, 7)):                                                          # vane: overlapping barbs, longest in the middle
        c, T, U, _S, _r = A.at(t)
        L = 1.5 + 1.2 * math.sin(math.pi * t)
        for sg in (-1, 1):
            f.add(lock(c - T * 0.3, _n(U * sg * 0.9 + T * 0.55), L, fp(0.46, 0.7), T - U * sg * 0.5, _n(T + U * sg * 0.25 + V(0, 0, -0.35)), t=0.4, wob=0.04), k=0.08)
    INFO["top"] = float(M.p((-0.35, 0.15, 2.5))[2])


# ------------------------------------------------------------------ base
def floor(f, R_top, seed):
    """Square slabs laid cornerwise, every other one with an inlaid lozenge."""
    n1 = Noise2(1.1, seed)
    q = 4.6

    def fn(X, Y, Z):
        X, Y = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
        a, b = (X + Y) / math.sqrt(2) + 2.3, (X - Y) / math.sqrt(2) + 2.3
        i, j = np.floor(a / q), np.floor(b / q)
        u, v = np.abs(a / q - i - 0.5) * q, np.abs(b / q - j - 0.5) * q
        e = np.clip((q / 2 - np.maximum(u, v) - 0.12) / 0.22, 0, 1)
        h = 0.05 + 0.36 * e
        loz = np.abs(u + v - 1.55)
        h = h - np.where((i + j) % 2 == 0, 0.24 * np.clip(1 - (loz - 0.1) / 0.16, 0, 1), 0) + 0.02 * n1(X, Y)
        fade = np.clip((R_top - 0.2 - np.hypot(X, Y)) / 0.6, 0, 1)
        return (Z - (h * fade - 0.12)) * 0.8
    f.add(Func(fn, (-R_top, -R_top, -0.6), (R_top, R_top, 0.9)), k=0.0)


def pole(f):
    """Banner pole with a stepped foot, a crossbar and a long pennant."""
    fp = config.fdm_pick
    L = Local(V(-6.9, 6.3, 0), rot_matrix(0, 0, -24))
    f.add(_cyl(L, 0.1, 1.0, 1.9, 1.8, 0.15), k=0.0)
    f.add(_cyl(L, 0.9, 1.7, 1.35, 1.2, 0.15), k=0.05)
    f.add(_cyl(L, 1.5, 25.0, 0.66), k=0.15)
    f.add(_ring(L, 2.2, 0.66, 0.32), k=0.08)
    f.add(_ring(L, 23.4, 0.66, 0.36), k=0.08)
    f.add(L.sphere((0, 0, 25.3), 1.0), k=0.08)
    f.add(L.cone((0, 0, 26.0), (0, 0, 27.3), 0.6, fp(0.34, 0.52)), k=0.1)
    f.add(L.cone((-2.6, -0.7, 22.3), (2.6, -0.7, 22.3), 0.52), k=0.1)
    for x in (-1, 1):
        f.add(L.sphere((x * 2.8, -0.7, 22.3), 0.72), k=0.05)
    t = fp(0.9, 1.25)

    def y0(x, z):
        return -0.95 - 0.28 * np.cos(2.1 * x + 0.25 * z) * np.clip((22 - z) / 6, 0, 1)

    def sheet(X, Y, Z):
        q = [sum(L.R[j, i] * d for j, d in enumerate((X - L.c[0], Y - L.c[1], Z))) for i in range(3)]
        d = (np.abs(q[1] - y0(q[0], q[2])) - t / 2) * 0.85
        w = np.where(q[2] > 11, 2.3, 2.3 * np.clip((q[2] - 5.6) / 5.4, 0, 1))
        return smax(d, np.maximum((np.abs(q[0]) - w) * 0.9, q[2] - 22.3), 0.15)
    f.add(Func(sheet, L.c + V(-3, -3, 5.4), L.c + V(3, 2.4, 22.6)), k=0.08)
    P = lambda x, z: L.p((x, float(y0(x, z)) - t / 2, z))  # noqa: E731
    P2 = lambda x, z: L.p((x, float(y0(x, z)) + t / 2, z))  # noqa: E731
    for A in (P, P2):
        e = [A(-2.05, z) for z in np.linspace(21.8, 11.2, 9)] + [A(-1.0, 8.6), A(0, 6.4), A(1.0, 8.6)] + [A(2.05, z) for z in np.linspace(11.2, 21.8, 9)]
        for a, b in zip(e[:-1], e[1:]):
            f.add(Cone(a, b, fp(0.28, 0.42)), k=0.05)
    tower(f, lambda x, z: P(x, 18.2 + z), lambda x: L.R @ V(0, -1, 0), 1.25)
    lily(f, lambda x, z: P(x, 13.0 + z), lambda x: L.R @ V(0, -1, 0), 1.2)
    f.add(Sphere(L.p((0, float(y0(0, 5.6)), 5.7)), 0.65), k=0.12)
    f.add(L.cone((0, float(y0(0, 5.6)), 5.3), (0, float(y0(0, 5.6)), 4.0), fp(0.42, 0.5), 0.62), k=0.05)


def rose(f):
    """A rose thrown from the crowd, and two loose petals."""
    fp = config.fdm_pick
    a = V(-1.0, -9.0, 0.75)
    b = V(-6.3, -7.0, 0.7)
    f.add(cord([a, (a + b) / 2 + V(-0.3, -0.5, 0), b], [fp(0.38, 0.52)] * 3), k=0.05)
    L = Local(a + V(1.2, -0.05, 0.75), rot_matrix(0, 0, -15) @ rot_matrix(0, 62, 0), 1.0)
    f.add(L.ell((0, 0, -0.7), (0.85, 0.85, 0.7)), k=0.15)
    f.add(L.ell((0, 0, 0.4), (1.0, 1.0, 1.1)), k=0.1)
    for ring, (n, r, z, s) in enumerate(((5, 0.95, 0.35, 0.95), (3, 0.5, 0.85, 0.7))):
        for i in range(n):
            q = 2 * math.pi * (i + 0.5 * ring) / n
            f.add(L.ell((r * math.cos(q), r * math.sin(q), z), (0.42, s, 0.95), rot_matrix(0, 0, math.degrees(q)) @ rot_matrix(0, 20, 0)), k=0.03)
    f.sub(L.cone((0, 0, 1.3), (0, 0, 2.2), 0.24), k=0.08)
    d = _n(b - a)
    for t, sg in ((1.6, 1), (3.1, -1)):
        p = a + d * t + V(0, -0.2, 0)
        q = _n(d * 0.5 + np.cross(V(0, 0, 1), d) * sg)
        f.add(Loft([(*(p + q * u + V(0, 0, 0.12 * u)), fp(0.36, 0.5), w, w) for u, w in ((0, 0.4), (0.8, 0.8), (1.5, 0.65), (2.1, 0.3))], np.cross(q, V(0, 0, 1)), n=9, blade=True), k=0.06)
    for x, y, r in ((3.4, -8.6, 30), (5.0, -6.6, 110)):
        f.add(Ellipsoid(V(x, y, 0.5), (0.95, 0.65, 0.36), rot_matrix(12, 0, r)), k=0.05)


def build(seed=1723):
    INFO.clear()
    fp = config.fdm_pick
    R_b, H, R_top = base_dims(META["diam"])
    f = Field((-R_b, -R_b, -0.6), (R_b, R_b, 32.5), config.vox(0.092))
    legs(f)
    clothes(f)
    arms(f)
    head(f)
    # ---- trumpet and base stand in a grid of their own, so that they cut nothing
    g = Field(f.lo, f.lo + (f.n - 1) * f.h, f.h)
    floor(g, R_top, seed)
    trumpet(g)
    pole(g)
    rose(g)
    f.d = np.minimum(f.d, g.d)
    X, Y, Z = f.grid()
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
    """Crown of the cap above the base top (the trumpet, plume and pole excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/court_herald.py",
#  "items": [
#   {"id": "detail:court_herald", "name": "Court Herald", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 26.4, "preview": "dnd-minis/previews/detail/court_herald.jpg", "hp": 9, "armor_class": 15, "challenge": 0.125, "stat_block": "Noble (SRD 5.1)", "engraved": "HP 9 (Noble)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["urban"],
#     "features": ["banner pole", "feathered cap", "heraldry", "pointed ears", "rose", "tabard", "trumpet banner"],
#     "gear": ["long trumpet", "scroll case"],
#     "pose": ["sounding a raised trumpet, fist on the hip"],
#     "race": ["half-elf"],
#     "role": ["herald"]}}
#  ]}
# ///

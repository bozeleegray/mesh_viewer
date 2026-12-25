"""Hippopotamus (#1088), Large, 50 mm base: a river bull that has just gone through a fishing canoe and is telling
the rest of the crew, jaws thrown wide, whose stretch of water this is.

- Body: a barrel slung so low that the belly nearly skims the water, on four short pillar legs, each with four nailed
  toes. Thick smooth hide with rolls at the neck and throat, sagging creases on the flanks, bends of the legs and
  rump, and battle scars from other bulls. The tail is a short flat paddle.
- Head: thrown back, the upper jaw lifted and the lower dropped. Broad whiskered muzzle with slit nostrils on top, eyes
  on raised knobs, small round ears. Inside: ridged palate, tongue, cheek teeth, two forward-pointing lower incisors
  and the long curved lower canines. Folds of cheek stretch between the jaws at the corner of the mouth.
- Ground: river shallows with rings round every leg, a dugout canoe broken across the left forefoot, a paddle,
  lily pads with a flower, and a mud bank with bulrushes. A terrapin is still basking on its back.

Statistics: name, size and hit points (HP 82) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design from the living animal's anatomy: no published artwork or miniature was used as a reference.

FDM: surfaces grow by 0.1 mm, rushes, ears and tooth tips are thicker, the canoe rim is rounded, and the hide grain is left off.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, frame, rot_matrix, smax
from detailed.canine import _n
from detailed.undead import Tube, spline

META = {"name": "Hippopotamus", "diam": 50.0, "size": "L", "height": 24.0, "color": (138, 116, 122)}
TAGS = {"category": "monster", "race": "hippopotamus", "creature_type": "beast", "role": "territorial bull",
        "weapons": ["bite", "tusks", "trample"], "gear": [], "armor": "none",
        "features": ["gaping jaws", "tusks", "barrel body", "thick hide", "scars", "terrapin on its back",
                     "broken canoe", "bulrushes", "lily pads", "water"],
        "pose": "charging through the shallows with its jaws wide open, one forefoot through a canoe"}
HEAD_TOP = None
WATER = 1.0  # water level over the base top


def _leg(ops, late, J, r, yaw):
    """Pillar leg through joints J with radii r, ending in a broad foot with four nailed toes."""
    for i in range(len(J) - 1):
        ops.append(("add", Cone(J[i], J[i + 1], r[i], r[i + 1]), 1.3))
    f, q = J[-1], r[-1]
    ops.append(("add", Ellipsoid(f + (0, 0, -0.7), (q * 1.12, q * 1.18, 1.3)), 0.6))
    for t in (-60, -20, 20, 60):
        a = math.radians(t + yaw)
        d = np.array([math.sin(a), -math.cos(a), 0.0])
        c = f + d * q * 1.05 + (0, 0, -0.75)
        late.append(("add", Ellipsoid(c, (0.95, 0.95, 0.95)), 0.35))
        late.append(("add", Ellipsoid(c + d * 0.7 + (0, 0, -0.05), (0.62, 0.5, 0.62), np.column_stack(frame(d))), 0.05))


def _head(U, J):
    """Skull and upper jaw in frame U, lower jaw in frame J; both have their origin at the jaw hinge."""
    M, D = [], []
    m = lambda p, k: M.append(("add", p, k))  # noqa: E731
    a = lambda p, k: D.append(("add", p, k))  # noqa: E731
    cut = lambda p, k: D.append(("sub", p, k))  # noqa: E731
    fp = config.fdm_pick
    # ---- skull and upper jaw
    m(U.ell((0, 0.4, 2.6), (4.5, 4.4, 3.6)), 1.6)
    m(U.cone((0, -1.5, 3.0), (0, -9.0, 2.9), 3.3, 2.7), 1.2)
    m(U.ell((0, -11.0, 2.7), (4.7, 3.1, 2.5)), 1.3)
    for s in (-1, 1):
        m(U.ell((s * 3.1, -11.2, 1.9), (2.3, 2.6, 2.1)), 0.7)  # lip lobes over the tusks
        m(U.cone((s * 3.0, -0.5, 1.6), (s * 2.6, -8.0, 1.7), 1.9, 1.7), 0.9)  # cheek line
        m(U.ell((s * 2.8, -2.0, 5.3), (1.5, 1.8, 1.5)), 0.7)  # eye knob
        m(U.ell((s * 1.9, -12.0, 4.6), (1.25, 1.5, 0.9), rot_matrix(12, 0, s * 18)), 0.5)  # nostril mound
    # ---- lower jaw
    m(J.ell((0, -10.3, -2.0), (4.7, 3.2, 2.0)), 1.2)
    m(J.ell((0, -4.5, -2.3), (3.9, 6.0, 1.9)), 1.2)
    for s in (-1, 1):
        m(J.cone((s * 2.9, 0.3, -1.4), (s * 3.3, -9.0, -1.7), 2.1, 1.7), 0.8)
        m(J.ell((s * 3.5, -10.3, -1.3), (1.7, 1.9, 1.7)), 0.6)  # tusk socket
        # ---- cheek stretched between the jaws, in folds
        for y0, r in ((-1.4, 1.6), (-3.0, 1.0)):
            m(Tube(spline([U.p((s * 3.1, y0 - 0.4, 1.2)), (U.p((s * 3.2, y0 + 0.5, 0)) + J.p((s * 3.2, y0 + 0.5, 0))) / 2,
                           J.p((s * 3.1, y0 - 0.4, -1.2))], 6), np.full(13, r)), 0.8)
    # ---- mouth
    cut(U.ell((0, -6.6, 0.0), (2.5, 6.4, 1.3)), 0.4)  # palate vault
    cut(J.ell((0, -6.6, -0.3), (2.6, 6.2, 1.2)), 0.4)
    for y in np.arange(-10.6, -3.5, 1.25):  # palate ridges
        a(U.cone((-1.9, y + 0.35, 1.02), (0, y, 1.35), 0.33, 0.33), 0.15)
        a(U.cone((1.9, y + 0.35, 1.02), (0, y, 1.35), 0.33, 0.33), 0.15)
    a(J.ell((0, -4.6, -1.0), (1.75, 5.0, 0.95), rot_matrix(4, 0, 0)), 0.25)  # tongue
    cut(J.cone((0, -8.6, -0.1), (0, -2.5, 0.25), 0.22, 0.22), 0.2)
    for s in (-1, 1):
        for i in range(4):  # cheek teeth: low square crowns with two cusps each
            y = -3.6 - 1.45 * i
            for F, x, z in ((U, 2.75, -1), (J, 2.85, 1)):
                a(F.box((s * x, y, 0.2 * z), (0.6, 0.66, 0.65), 0.25), 0.06)
                for g in (-1, 1):
                    a(F.sphere((s * x, y + g * 0.32, 0.72 * z), 0.33), 0.12)
        # lower canines: long, curved out, then up and back
        T = spline([J.p(p) for p in ((s * 3.5, -10.4, -0.8), (s * 3.95, -11.0, 1.2), (s * 4.1, -10.9, 3.2), (s * 3.8, -10.1, 5.0))], 8)
        a(Tube(T, list(np.interp(np.linspace(0, 1, len(T)), [0, 0.5, 1], [1.05, 0.9, fp(0.38, 0.55)])), exact=True), 0.12)
        a(J.cone((s * 1.15, -11.6, -0.9), (s * 1.25, -14.6, 0.5), 0.72, fp(0.42, 0.55)), 0.12)  # lower incisors, thrust forward
        a(U.cone((s * 3.2, -11.6, 0.6), (s * 3.3, -11.9, -1.5), 0.85, fp(0.42, 0.55)), 0.12)  # upper canines
        a(U.cone((s * 1.2, -12.2, 0.9), (s * 1.2, -12.8, -0.8), 0.62, fp(0.4, 0.52)), 0.12)
        # ---- nostril slit, eye, ear
        cut(U.ell((s * 1.95, -12.2, 5.35), (0.36, 0.95, 0.6), rot_matrix(12, 0, s * 32)), 0.12)
        o = _n((s * 0.88, -0.42, 0.25))
        e = np.array([s * 3.3, -2.4, 5.5])
        a(U.sphere(e + o * 0.35, 0.92), 0.05)
        cut(U.sphere(e + o * 1.33, 0.26), 0.04)
        tg = _n(np.cross((0, 0, 1), o))
        up = np.cross(o, tg)
        for g, rr in ((1, 0.36), (-1, 0.3)):  # lids
            Q = [U.p(e + tg * 1.1 * math.sin(b) + o * (0.05 + 0.85 * math.cos(b)) + up * g * 0.72 * math.cos(b)) for b in np.linspace(-1.5, 1.5, 11)]
            a(Tube(Q, [rr] * 11), 0.08)
        a(U.cone((s * 2.9, 1.7, 5.0), (s * 3.5, 1.9, 6.4), 0.8, 0.7), 0.4)  # ear stalk
        R = rot_matrix(-8, s * 24, s * 30)
        a(U.ell((s * 3.8, 1.9, 7.2), (1.15, fp(0.62, 0.75), 1.35), R), 0.25)
        cut(U.ell(np.array([s * 3.8, 1.9, 7.25]) + R @ (0, -0.75, 0), (0.62, 0.5, 0.82), R), 0.12)
    return M, D


def _canoe(H):
    """Dugout snapped across the left forefoot: two half hulls tipped up, with splintered ends."""
    fp = config.fdm_pick
    nz = Noise3(0.8, 41)
    out = []
    for c, yaw, pitch, ln in (((3.2, -14.6), 186, 13, 15.5), ((8.4, -10.6), 32, 17, 10.5)):
        L = Local((c[0], c[1], H + 1.9), rot_matrix(0, 0, yaw) @ rot_matrix(0, -pitch, 0) @ rot_matrix(12, 0, 0))
        t = fp(0.85, 1.3)

        def hull(X, Y, Z, L=L, ln=ln, t=t):
            dx, dy, dz = X - L.c[0], Y - L.c[1], Z - L.c[2]
            x, y, z = (L.R[0, i] * dx + L.R[1, i] * dy + L.R[2, i] * dz for i in range(3))
            u = np.clip(x / ln, 0, 1)
            w = 3.0 * np.sqrt(np.clip(1 - u ** 2.6, 0.0, 1)) + 0.05
            k = np.sqrt(y * y + (z * 1.1) ** 2)
            shell = np.maximum(k - w, np.minimum(w - t - k, (ln - 2.6) - x))  # solid prow
            rim = z - 0.9 * u ** 3  # sheer rises toward the prow
            splint = 0.5 + 1.0 * np.abs(np.sin(2.3 * y + 1.7 * z)) + 0.8 * np.abs(np.sin(5.1 * y - 1.1 * z)) - x
            grain = 0.09 * np.sin(5.5 * np.arctan2(z, y) * 2 + 0.7 * nz(X, Y, Z)) * (not config.FDM)
            r = fp(0.05, 0.8)  # rounded rim and blunter splinters on FDM
            return smax(smax(shell + grain, np.maximum(rim, x - ln), r), splint * fp(1.0, 0.7), r) * 0.75
        P = np.array([L.p((x, y, z)) for x in (0, ln) for y in (-3.1, 3.1) for z in (-3, 1)])
        out.append(("add", Func(hull, P.min(0), P.max(0)), 0.06))
        for x in ((0.42,) if ln > 12 else ()):  # thwart
            out.append(("add", L.cone((ln * x, -2.4, -0.45), (ln * x, 2.4, -0.45), 0.55, 0.55), 0.1))
    return out


def _terrapin(L):
    fp = config.fdm_pick
    o = [("add", L.ell((0, 0, 0.5), (2.0, 2.4, 1.35)), 0.1), ("add", L.ell((0, 0, 0.1), (2.35, 2.75, 0.55)), 0.15)]
    for x, y in ((0, -1.2), (0, 0.1), (0, 1.4)):  # shell seams
        o.append(("sub", L.cone((-1.7, y - 0.6, 1.35), (0, y - 0.6, 1.88), 0.13, 0.13), 0.06))
        o.append(("sub", L.cone((1.7, y - 0.6, 1.35), (0, y - 0.6, 1.88), 0.13, 0.13), 0.06))
    for s in (-1, 1):
        o.append(("sub", Tube([L.p(p) for p in ((s * 0.8, -1.9, 1.3), (s * 0.95, 0, 1.75), (s * 0.8, 1.9, 1.3))], [0.13] * 3), 0.06))
        o.append(("add", L.cone((s * 1.5, -1.5, 0.1), (s * 2.6, -2.5, -0.4), 0.55, fp(0.42, 0.52)), 0.15))
        o.append(("add", L.cone((s * 1.5, 1.6, 0.1), (s * 2.5, 2.7, -0.4), 0.55, fp(0.42, 0.52)), 0.15))
    o.append(("add", L.cone((0, -2.0, 0.4), (0.2, -3.3, 1.2), 0.6, 0.55), 0.15))
    o.append(("add", L.ell((0.25, -3.7, 1.4), (0.7, 0.95, 0.65)), 0.12))
    return o


def build(seed=1088):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 33.0), config.vox(0.155))
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731

    # ---- body
    ops, late = [], []
    m = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    m(Ellipsoid(V(0, 13.0, 11.6), (7.0, 6.6, 6.9)), 0)  # rump
    m(Ellipsoid(V(0, 6.4, 10.9), (8.2, 9.6, 7.7)), 2.0)  # barrel
    m(Ellipsoid(V(0, -0.6, 12.6), (7.0, 6.6, 7.2)), 2.0)  # shoulders
    m(Cone(V(0, -1.6, 13.4), V(0.4, -6.6, 15.2), 6.2, 5.0), 1.6)  # neck
    m(Ellipsoid(V(0.3, -5.8, 11.6), (4.3, 3.6, 3.6)), 1.4)  # throat
    for J, r, yaw in (
        ([V(4.4, -2.0, 9.6), V(5.8, -5.4, 6.2), V(6.2, -8.2, 3.7)], [3.6, 2.9, 2.35], 12),
        ([V(-4.4, 0.2, 9.0), V(-5.6, 0.6, 5.2), V(-5.8, 1.6, 2.0)], [3.6, 2.9, 2.4], -10),
        ([V(4.0, 14.0, 9.4), V(5.4, 14.6, 5.6), V(5.5, 16.2, 2.0)], [4.2, 3.0, 2.35], 8),
        ([V(-4.0, 11.6, 9.4), V(-5.6, 9.2, 5.6), V(-5.7, 9.6, 2.0)], [4.2, 3.0, 2.35], -8),
    ):
        _leg(ops, late, J, r, yaw)
    m(Ellipsoid(V(5.0, 13.0, 10.0), (3.4, 4.6, 5.0)), 1.6)  # haunches
    m(Ellipsoid(V(-5.0, 12.0, 10.0), (3.4, 4.6, 5.0)), 1.6)
    hinge = V(0.4, -7.6, 14.8)
    turn = rot_matrix(0, 0, 9) @ rot_matrix(0, 5, 0)
    U, J = Local(hinge, turn @ rot_matrix(-38, 0, 0)), Local(hinge, turn @ rot_matrix(27, 0, 0))
    M_, mouth = _head(U, J)
    ops += M_
    tail = spline([V(0, 18.6, 14.0), V(0.4, 20.0, 12.4), V(0.9, 20.5, 9.8)], 6)
    m(Tube(tail, list(np.linspace(1.3, 0.75, len(tail)))), 0.7)
    f.apply_ops(ops)
    HEAD_TOP = float(U.p((0, 0, 6.0))[2] - H)

    # ---- hide: folds, creases, scars
    def ring(c, u, v, a0, a1, n=26, wob=0.0, ph=0.0):
        """Points on the skin where rays from c in the plane (u, v) leave it."""
        P = []
        for i, a in enumerate(np.radians(np.linspace(a0, a1, n))):
            cc = c + np.cross(u, v) * wob * math.sin(3.1 * a + ph)
            p = f.surface_point(cc, np.asarray(u) * math.cos(a) + np.asarray(v) * math.sin(a), 16.0)
            if p is not None:
                P.append(p)
        return P

    def crease(P, w):
        e = np.sin(math.pi * np.linspace(0.02, 0.98, len(P))) ** 0.5
        f.sub(Tube(P, list(w * e)), 0.3)

    def fold(w, lip, *ray):
        """A roll of hide with a crease along its front edge; the crease is laid on the skin after the roll is there."""
        P = ring(*ray)
        e = np.sin(math.pi * np.linspace(0.02, 0.98, len(P))) ** 0.5
        f.add(Tube([p + np.array([0, 1.4 * lip, 0]) - 0.55 * lip * _n(p - ray[0]) for p in P], list(np.maximum(lip * 0.95 * e, 0.1))), 1.9)
        crease(ring(*ray), w)
    ex, ez = np.array([1.0, 0, 0]), np.array([0, 0, 1.0])
    for y, z, tl, a0, a1, lip in ((-2.7, 13.6, 0.35, 2, 178, 0.8), (-0.4, 13.4, 0.25, 14, 166, 0.65), (-5.6, 14.0, 0.45, -140, -40, 0.8), (-4.2, 13.4, 0.5, -132, -48, 0.8)):
        fold(0.36, lip, V(0.2, y, z), ex, _n(ez + np.array([0, tl, 0])), a0, a1, 40, 0.3, y)
    for s in (-1, 1):  # sagging creases on flank, rump and behind the elbow
        for y, a0, a1, w in ((3.4, -46, 22, 0.3), (5.0, -60, -14, 0.24), (8.6, -40, 26, 0.28), (16.6, -24, 36, 0.26)):
            fold(w, 0.6, V(0, y, 11.5), ex * s, ez, a0, a1, 30, 0.55, y * s)
    legs = ((5.6, -5.0, 6.6), (6.1, -7.4, 4.9), (-5.5, 0.6, 5.6), (-5.7, 1.2, 3.8), (5.3, 14.6, 5.9), (5.5, 15.6, 4.0), (-5.5, 9.3, 5.9), (-5.6, 9.5, 4.0))
    for i, (x, y, z) in enumerate(legs):  # wrinkles at the bends of the legs, on the outer half
        s = 1 if x > 0 else -1
        P = []
        for a in np.radians(np.linspace(-120, 120, 20)):
            d = np.array([s * math.cos(a), math.sin(a), 0.12 * math.sin(2 * a + i)])
            p = V(x, y, z) + d * 1.0
            for _ in range(60):
                g = float(f.sample(p[None])[0])
                if g > -0.02:
                    break
                p = p + _n(d) * max(-g * 0.8, 0.04)
            P.append(p)
        crease(P, 0.26)
    for s, y, z, dy, dz in ((1, 5.8, 15.2, 4.2, -2.0), (1, 6.6, 16.2, 3.6, -1.7), (1, 5.0, 14.0, 3.4, -1.6), (-1, 7.6, 14.6, -3.8, -2.6), (-1, 9.0, 14.4, -3.6, -2.5), (-1, 1.0, 16.0, 2.0, -3.0)):
        P = [f.surface_point(V(0, y + dy * t, z + dz * t), (s, 0, 0.15), 14.0) for t in np.linspace(0, 1, 9)]
        crease([p for p in P if p is not None], 0.3)  # tusk scars
    if not config.FDM:  # fine cracked grain of the hide
        idx = np.nonzero(np.abs(f.d) < 0.6)
        P = f.lo + f.h * np.stack(idx, 1).astype(float)
        a, b = Noise3(0.75, seed, n=96), Noise3(1.1, seed + 9, n=64)
        x, y, z = P.T
        v = 0.06 * np.clip(1 - np.abs(a(x, y * 0.8, z)) / 0.2, 0, 1) + 0.035 * b(x, y, z)
        f.d[idx] += v.astype(np.float32)
    f.apply_ops(late + mouth)

    # ---- whisker pits on the muzzle
    dots = []
    for s in (-1, 1):
        for x, z in ((1.0, 2.6), (2.1, 3.1), (3.3, 2.9), (1.6, 1.7), (2.8, 1.8), (4.0, 1.8)):
            p = f.surface_point(U.p((s * x * 0.7, -10.5, 2.4)), U.R @ _n((s * x * 0.22, -1, (z - 2.4) * 0.35)), 8.0)
            if p is not None:
                dots.append(("sub", Sphere(p, fp(0.24, 0.32)), 0.1))  # whisker pits
    # ---- tail paddle with its fringe
    e = tail[-1]
    dots.append(("add", Ellipsoid(e + (0, 0, -0.4), (1.15, fp(0.6, 0.7), 1.5)), 0.3))
    for i in (-1, 0, 1):
        dots.append(("add", Cone(e + (i * 0.6, 0, -1.2), e + (i * 0.55, 0.1, -2.6 + 0.4 * abs(i)), 0.5, fp(0.36, 0.5)), 0.2))
    # ---- terrapin on the back
    p = f.surface_point(V(-1.0, 7.6, 12), (0, 0, 1), 14.0)
    dots += _terrapin(Local(p + (0, 0, 0.05), rot_matrix(3, -7, 38)))
    f.apply_ops(dots)

    # ---- canoe, paddle
    gnd = _canoe(H)
    a, b = V(-17.6, -9.6, 1.5), V(-9.6, -4.2, 1.6)
    d = _n(b - a)
    s = np.cross(d, ez)
    gnd.append(("add", Cone(a, b, fp(0.5, 0.58), fp(0.5, 0.58)), 0.05))
    gnd.append(("add", Cone(b - s * 0.9, b + s * 0.9, 0.55, 0.55), 0.1))
    bl = np.column_stack([s, d, ez])
    gnd.append(("add", Ellipsoid(a - d * 0.4, (1.5, 2.8, 0.55), bl), 0.15))
    # ---- mud bank, stones, bulrushes
    nz = Noise3(1.6, seed + 3)
    rough = lambda X, Y, Z: 0.22 * nz(X, Y, Z)  # noqa: E731
    gnd.append(("add", Displace(Ellipsoid(V(-14.2, 10.8, 0.2), (4.6, 6.6, 2.4), rot_matrix(0, 0, 32)), rough, 0.3), 0.5))
    for x, y, r in ((-18.6, 3.6, 1.7), (-12.0, 17.0, 1.9), (15.0, 13.4, 2.2), (17.6, 9.8, 1.4), (-19.6, -4.4, 1.1), (13.2, 17.0, 1.3)):
        gnd.append(("add", Displace(Ellipsoid(V(x, y, 0.8), (r * 1.15, r, r * 0.75), rot_matrix(5, 8, 47 * x)), rough, 0.3), 0.2))
    rush = fp(0.46, 0.58)
    for x, y, lx, ly, h, head in ((-14.8, 9.4, -1.6, -1.2, 15.5, 1), (-16.6, 11.0, -1.4, 0.8, 12.0, 1), (-13.8, 13.0, 0.8, 2.0, 17.0, 1),
                                  (-15.6, 12.6, -1.6, 2.6, 9.0, 0), (-17.4, 8.2, -1.8, -2.4, 8.0, 0), (-13.2, 11.2, 1.0, -1.0, 9.5, 0),
                                  (-15.0, 15.0, -2.2, 1.6, 10.5, 0), (-17.6, 12.6, -1.8, 1.0, 7.0, 0)):
        Q = spline([V(x, y, 1.4), V(x + lx * 0.25, y + ly * 0.25, h * 0.55), V(x + lx, y + ly, h)], 7)
        w = [rush] * len(Q) if head else list(np.interp(np.linspace(0, 1, len(Q)), [0, 0.4, 1], [0.6, 0.72, fp(0.34, 0.5)]))
        gnd.append(("add", Tube(Q, w), 0.15))
        if head:
            e, d = Q[-1], _n(Q[-1] - Q[-3])
            gnd.append(("add", Cone(e - d * 2.6, e + d * 0.2, 0.95, 0.95), 0.08))
            gnd.append(("add", Cone(e, e + d * 2.0, fp(0.42, 0.52), fp(0.34, 0.5)), 0.08))
    # ---- lily pads and a flower
    for x, y, r, a in ((16.0, 2.6, 2.6, 0.4), (18.4, -1.8, 1.9, 2.0), (12.8, -0.2, 1.7, 3.6), (0.5, 20.2, 2.0, 5.0), (-13.4, -15.0, 1.9, 1.0)):
        c = V(x, y, WATER + 0.35)
        gnd.append(("add", Ellipsoid(c, (r, r, 0.42)), 0.05))
        n = np.array([math.cos(a), math.sin(a), 0])
        gnd.append(("sub", Cone(c + n * 0.5 + ez * 0.35, c + n * (r + 0.5) + ez * 0.35, 0.18, 0.6), 0.05))
        for j in range(1, 6):
            q = a + j * math.pi / 3
            gnd.append(("sub", Cone(c + ez * 0.55, c + np.array([math.cos(q), math.sin(q), 0]) * r * 0.85 + ez * 0.42, 0.16, 0.16), 0.05))
    c = V(16.0, 2.6, WATER + 0.8)
    for k, (n, tilt, ln) in enumerate(((7, 0.95, 1.9), (5, 0.45, 1.8))):
        for j in range(n):
            q = 2 * math.pi * (j + 0.5 * k) / n
            d = np.array([math.cos(q) * math.sin(tilt), math.sin(q) * math.sin(tilt), math.cos(tilt)])
            gnd.append(("add", Cone(c, c + d * ln, 0.55, fp(0.34, 0.5)), 0.05))
    # ---- splash: ragged crowns of water thrown up round the striding feet
    for x, y, r, n, hh in ((-5.8, 1.6, 3.6, 15, 2.0), (6.0, -9.4, 3.9, 15, 2.2), (5.5, 16.0, 3.5, 13, 1.3)):
        for j in range(n):
            q = 2 * math.pi * j / n + rng.uniform(-0.2, 0.2)
            o = np.array([math.cos(q), math.sin(q), 0])
            if o[0] * x < -0.5 * abs(x):
                continue
            g = hh * rng.uniform(0.55, 1.2)
            Q = spline([V(x, y, WATER - 0.4) + o * r, V(x, y, WATER + g * 0.6) + o * (r + 0.25), V(x, y, WATER + g) + o * (r + 1.0)], 5)
            gnd.append(("add", Tube(Q, list(np.linspace(0.8, fp(0.34, 0.5), len(Q))), exact=True), 0.6))
    f.apply_ops(gnd)

    # ---- water
    n2, n3 = Noise2(5.0, seed + 5), Noise2(1.8, seed + 6)
    feet = ((6.0, -9.4, 3.4), (-5.8, 1.6, 2.9), (5.5, 16.0, 2.9), (-5.7, 9.4, 2.9))

    def water(X, Y, Z):
        t = WATER + 0.16 * n2(X, Y) + 0.05 * n3(X, Y)
        for x, y, r in feet:
            q = np.hypot(X - x, Y - y) - r
            t = t + 0.34 * np.cos(2 * math.pi * q / 2.1) * np.exp(-np.abs(q) / 3.6)
        r = np.sqrt(X * X + Y * Y)
        return (Z - H - t + 1.6 * np.clip((r - R_top + 2.0) / 2.0, 0, 1) ** 2) * 0.85
    f.add(Func(water, (-R, -R, H - 0.8), (R, R, H + 2.4)), k=0.35)

    if config.FDM:
        f.d -= 0.1
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2), f.d.shape)).astype(np.float32)
    f.fill_voids()
    f.d[f.d == 0] = 1e-4
    base, _ = textured_base(D, "earth", seed=seed)
    parts = sorted((base + f.to_manifold()).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only sub-millimetre crumbs may be dropped
        print("detached", round(q.volume(), 3), [round(c, 1) for c in q.bounding_box()])
        if q.volume() > 0.5:
            raise RuntimeError("detached piece")
    return parts[0]


def measure_height(m):
    """Top of the skull between the ears, above the base top (the lifted muzzle is higher)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hippopotamus.py",
#  "items": [
#   {"id": "detail:hippopotamus", "name": "Hippopotamus", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/hippopotamus.jpg", "hp": 82, "armor_class": 14, "challenge": 4.0, "stat_block": "Hippopotamus (SRD 5.2)", "engraved": "HP 82",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["grassland", "swamp", "water"],
#     "features": ["barrel body", "broken canoe", "bulrushes", "gaping jaws", "lily pads", "scars", "terrapin on its back", "thick hide", "tusks", "water"],
#     "pose": ["charging through the shallows with its jaws wide open, one forefoot through a canoe"],
#     "race": ["hippopotamus"],
#     "role": ["territorial bull"],
#     "weapons": ["bite", "trample", "tusks"]}}
#  ]}
# ///

"""Akaname, Small, 25 mm base: the "filth-licker" of Japanese folklore, a red, sticky imp that creeps into neglected
bathhouses at night to lick the scum off the tubs.

Detail pass, sculpted from scratch:
- Pose: a frog squat on the rim of a bathtub, long toes hooked over the staves, hunched forward over the water. One
  hand grips the rim, the other is flung up with its claws spread.
- Head: bulging eyes under heavy lids, a snub nose, bat ears, a gaping mouth with crooked teeth, and a shock of greasy
  hair swept up and back in separate locks.
- Tongue: broad, grooved and pimpled; it pours out over the front rim and down the outside of the tub, its tip curling
  through the grime. It rests on the staves, so it needs no support of its own.
- Body: starved ribs, a pot belly, a knobbled spine, a knotted loincloth (fundoshi) with its tail hanging behind.
- Tub: separate staves of uneven height, two twisted bamboo hoops, scummy water with rings and froth, slime running
  down from the rim.
- Base: wet bathhouse flagstones, a slatted duckboard, a tipped wash pail with its puddle, a ladle leaning on the tub and
  toadstools growing at its foot.
In FDM the fingers, teeth, locks and slime are thicker and the skin texture is left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix, smax, smin
from detailed.canine import _n
from detailed.folk import Torus
from detailed.gray_ooze import _curve
from detailed.rusalka import _limb

META = {"name": "Akaname", "diam": 25.0, "size": "S", "height": 16.7, "color": (176, 70, 56)}
TAGS = {"category": "monster", "race": "akaname", "creature_type": "fey", "role": "pest",
        "weapons": ["claws", "tongue"], "gear": ["bathtub", "wash pail", "ladle", "loincloth"], "armor": "none",
        "features": ["long tongue", "wild hair", "claws", "big eyes", "slime", "duckboard", "toadstools"],
        "pose": "squatting on a tub rim, licking the grime off its side"}
HEAD_TOP = None
A = np.array
TC = A([0.0, -1.7])  # axis of the tub
TH = 5.0  # height of its rim
WATER = 3.9
WALL = 1.0
HEAD = Local((0.15, -4.1, 14.3), rot_matrix(4, 7, 12), 1.0)


def _ro(z):
    """Outer radius of the tub at height z."""
    return 4.75 + 0.07 * z


def _rim(az, r=0.0, z=TH):
    """Point on the tub wall: azimuth az (degrees, 0 = front, positive toward its left), r beyond the outer face."""
    a = math.radians(az)
    q = _ro(min(z, TH)) + r
    return A([TC[0] + q * math.sin(a), TC[1] - q * math.cos(a), z])


# ------------------------------------------------------------------ tub
def _tub(seed):
    n = config.fdm_pick(24, 18)
    rng = np.random.default_rng(seed)
    jr, jz = rng.uniform(-0.07, 0.07, n), rng.uniform(-0.16, 0.08, n)
    wood, scum = Noise3(0.55, seed), Noise3(0.8, seed + 1)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        dx, dy = X - TC[0], Y - TC[1]
        r = np.sqrt(dx * dx + dy * dy)
        u = (np.arctan2(dx, -dy) / (2 * math.pi) + 1.0) * n
        i = np.floor(u).astype(int) % n
        e = (0.5 - np.abs(u - np.floor(u) - 0.5)) * 2 * math.pi * 5.0 / n  # distance to the nearest joint
        joint = np.exp(-(e / 0.13) ** 2)
        grain = 0.05 * wood(u * 2.2, i * 3.7, Z * 0.16)
        out = r - (_ro(Z) + jr[i] - 0.2 * joint + grain)
        top = Z - (TH + jz[i] - 0.14 * joint)
        inner = (_ro(Z) - WALL) - r
        rings = 0.07 * np.sin(r * 4.2) * np.exp(-((r - 1.7) / 1.6) ** 2)
        froth = 0.24 * np.clip(scum(X, Y, 0 * Z) - 0.12, 0, 0.5) / 0.5
        wall = smax(smax(out, top, 0.12), inner, 0.12)
        fill = np.maximum(r - (_ro(Z) - 0.4), Z - (WATER + rings + froth))
        return np.maximum(smin(wall, fill, 0.15), -0.7 - Z) * 0.85
    R = 5.6
    return Func(fn, (TC[0] - R, TC[1] - R, -0.7), (TC[0] + R, TC[1] + R, TH + 0.3))


def _hoop(z, turns):
    """Two bamboo strands twisted round each other."""
    rs, off = config.fdm_pick(0.27, 0.42), config.fdm_pick(0.2, 0.16)
    R0 = _ro(z) + 0.1

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        dx, dy = X - TC[0], Y - TC[1]
        r, a = np.sqrt(dx * dx + dy * dy) - R0, np.arctan2(dx, -dy)
        c, s = off * np.cos(turns * a), off * np.sin(turns * a)
        z1 = Z - z
        return np.minimum(np.sqrt((r - c) ** 2 + (z1 - s) ** 2), np.sqrt((r + c) ** 2 + (z1 + s) ** 2)) * 0.9 - rs * 0.9
    e = R0 + 0.7
    return Func(fn, (TC[0] - e, TC[1] - e, z - 0.7), (TC[0] + e, TC[1] + e, z + 0.7))


def _slime(f, rng):
    """Grime hanging over the rim and running down the staves; bare where the tongue has been."""
    pick = config.fdm_pick
    for az, L in ((-38, 2.6), (-52, 1.5), (-64, 3.4), (22, 1.7), (60, 2.2), (118, 2.8), (131, 1.4), (150, 3.3), (176, 2.0), (-128, 2.9), (-143, 1.6), (-165, 2.6)):
        r = pick(0.36, 0.52) * rng.uniform(0.9, 1.15)
        w = rng.uniform(-3, 3)
        P = [_rim(az, -0.8, TH + 0.02), _rim(az, -0.15, TH + 0.05), _rim(az + w * 0.4, 0.1, TH - 0.6), _rim(az + w, 0.08, TH - L)]
        f.add(_limb(P, [r * 1.15, r * 1.35, r, r * 0.85], 6), k=0.3)
        f.add(Ellipsoid(_rim(az + w, 0.1, TH - L), (r * 1.2, r * 1.2, r * 1.55)), k=0.15)


# ------------------------------------------------------------------ limbs
def _digit(f, P, r0, r1, claw, k=0.12):
    """Finger or toe through P, with swollen joints and a hooked claw along `claw` (offset from its tip)."""
    P = [A(p, float) for p in P]
    m = len(P)
    f.add(_limb(P, [r0 + (r1 - r0) * i / (m - 1) for i in range(m)], 6), k=k)
    for p in P[1:-1]:
        f.add(Sphere(p, r0 * 1.14), k=0.1)
    c = A(claw, float)
    b = _n(P[-1] - P[-2])
    L = float(np.linalg.norm(c))
    f.add(_limb([P[-1] - b * 0.1, P[-1] + 0.5 * (b * L * 0.6 + c * 0.45), P[-1] + c], [r1 * 0.98, config.fdm_pick(0.34, 0.57), config.fdm_pick(0.31, 0.54)], 5), k=0.04)


def _bone(f, a, b, ra, rb, belly=None, k=0.3):
    """Skinny limb segment; belly = (offset vector, radius, position along it) adds a muscle."""
    a, b = A(a, float), A(b, float)
    ra, rb = (max(r, config.fdm_pick(0.0, 0.54)) for r in (ra, rb))
    f.add(Cone(a, b, ra, rb), k=k)
    if belly is not None:
        off, r, t = belly
        d = _n(b - a)
        u = _n(np.cross(d, (0.3, 0.2, 1.0)))
        f.add(Ellipsoid(a + (b - a) * t + A(off, float), (r, r, np.linalg.norm(b - a) * 0.34), np.stack([u, np.cross(d, u), d], 1)), k=0.35)


def _legs(f):
    pick = config.fdm_pick
    for s, az in ((-1, -86), (1, 84)):
        hip, knee = A([s * 1.15, 1.1, 8.3]), A([s * 5.0, -2.1, 10.5])
        ank = _rim(az, -0.45, TH + 0.95)
        _bone(f, hip, knee, 1.05, 0.66, ((0, 0, -0.3), 0.98, 0.42), k=0.5)
        f.add(Sphere(knee + A([s * 0.12, -0.15, 0.1]), 0.76), k=0.2)  # knobbly knee
        _bone(f, knee, ank, 0.6, 0.46, ((0, 0.42, 0.1), 0.62, 0.36))
        f.add(Sphere(ank, 0.56), k=0.2)
        heel = _rim(az + s * 9, -1.15, TH + 0.5)
        f.add(Cone(ank, heel, 0.5, 0.46), k=0.25)
        for j, d in enumerate((-21, -8, 5)):  # toes fan forward and hook over the rim
            t = az + s * d
            r = pick(0.36, 0.56)
            _digit(f, [_rim(az + s * d * 0.35, -0.55, TH + 0.5), _rim(az + s * d * 0.8, -0.05, TH + 0.62), _rim(t, 0.42, TH + 0.05), _rim(t, 0.38, TH - 0.65)],
                   r * 1.1, r * 0.92, _rim(t, 0.02, TH - 1.35) - _rim(t, 0.38, TH - 0.65))


def _arms(f):
    pick = config.fdm_pick
    r = pick(0.34, 0.57)
    # its left hand grips the front rim
    sh, el, wr = A([2.1, -1.5, 12.5]), A([4.0, -4.4, 9.9]), _rim(38, -0.55, TH + 1.35)
    f.add(Sphere(sh, 0.92), k=0.4)
    _bone(f, sh, el, 0.62, 0.48, ((0.1, -0.2, 0.1), 0.66, 0.45))
    f.add(Sphere(el + A([0.2, 0.1, 0]), 0.58), k=0.15)
    _bone(f, el, wr, 0.5, 0.4, ((0.15, 0, 0), 0.56, 0.3))
    pm = _rim(38, -0.4, TH + 0.6)
    f.add(Ellipsoid(pm, (0.85, 0.7, 0.55), rot_matrix(0, 0, 38)), k=0.25)
    for d in (-13, -1, 11):
        _digit(f, [_rim(38 + d * 0.6, -0.3, TH + 0.6), _rim(38 + d, 0.2, TH + 0.6), _rim(38 + d * 1.05, 0.44, TH - 0.1), _rim(38 + d * 1.05, 0.36, TH - 0.8)],
               r * 1.08, r * 0.92, _rim(38 + d * 1.05, 0.1, TH - 1.5) - _rim(38 + d * 1.05, 0.36, TH - 0.8))
    _digit(f, [pm, _rim(54, -0.95, TH + 0.25), _rim(55, -1.2, TH - 0.35)], r * 1.1, r, _rim(54, -1.0, TH - 1.0) - _rim(55, -1.2, TH - 0.35))
    # its right hand is flung up
    sh, el, wr = A([-2.1, -1.4, 12.6]), A([-5.3, -0.9, 12.7]), A([-7.0, -2.7, 15.2])
    f.add(Sphere(sh, 0.92), k=0.4)
    _bone(f, sh, el, 0.62, 0.5, ((0, 0, 0.18), 0.66, 0.45))
    f.add(Sphere(el + A([-0.12, 0.2, -0.12]), 0.6), k=0.15)
    _bone(f, el, wr, 0.52, 0.42, ((-0.1, 0.15, 0), 0.6, 0.3))
    H = Local(wr, rot_matrix(24, -14, 14))
    f.add(H.ell((0, 0, 0.75), (0.86, 0.46, 0.85)), k=0.25)
    for x, tilt, L in ((-0.62, -26, 0.95), (-0.02, -4, 1.1), (0.58, 18, 1.0)):
        c, q = math.sin(math.radians(tilt)), math.cos(math.radians(tilt))
        P = [H.p((x * 0.8, 0, 0.9)), H.p((x + c * L, -0.05, 1.3 + q * L)), H.p((x + c * L * 1.8, -0.5, 1.25 + q * L * 1.75)), H.p((x + c * L * 2.2, -1.15, 1.2 + q * L * 2.0))]
        _digit(f, P, r * 1.05, r * 0.9, H.R @ A([c * 0.2, -0.85, -0.25]))
    _digit(f, [H.p((0.5, 0, 0.45)), H.p((1.35, -0.3, 0.85)), H.p((1.75, -0.85, 1.35))], r * 1.1, r * 0.9, H.R @ A([-0.05, -0.65, 0.35]))


# ------------------------------------------------------------------ trunk
SPINE = [(0, 1.9, 7.7), (0, 1.75, 9.4), (0, 1.15, 11.2), (0, -0.05, 12.75), (0, -1.6, 13.6), (0, -2.9, 14.0)]


def _trunk(f):
    pick = config.fdm_pick
    f.add(Ellipsoid((0, 1.0, 8.3), (1.75, 1.35, 1.35)), k=0.3)
    f.add(Ellipsoid((0, 0.15, 9.6), (1.75, 1.6, 1.5), rot_matrix(20, 0, 0)), k=0.5)  # pot belly
    f.add(Ellipsoid((0, -0.35, 11.7), (2.0, 1.45, 1.85), rot_matrix(38, 0, 0)), k=0.5)  # rib cage
    f.add(Cone((-1.9, -1.2, 12.6), (1.9, -1.2, 12.6), 0.72), k=0.5)
    f.add(_limb([(0, -0.8, 12.9), (0, -2.0, 13.5), (0, -3.4, 14.0)], [1.05, 0.9, 0.95], 5), k=0.4)
    for s in (-1, 1):
        f.add(Ellipsoid((s * 1.1, 0.72, 12.3), (0.72, 0.45, 1.05), rot_matrix(42, 0, s * -18)), k=0.45)  # shoulder blade
        f.add(Ellipsoid((s * 0.85, 1.75, 7.9), (0.95, 0.85, 0.85)), k=0.25)  # buttock
        for j in range(4):  # ribs, laid on the measured flank
            c = A([0, 0.35 - 0.36 * j, 10.6 + 0.6 * j])
            P = []
            for a, dz in ((150, 0.3), (118, 0.15), (88, -0.1), (60, -0.4), (36, -0.7)):
                o, d = c + A([0, 0, dz]), A([s * math.sin(math.radians(a)), -math.cos(math.radians(a)), 0])
                sp = f.surface_point(o, d, 2.6)
                if sp is not None:
                    P.append(sp - d * 0.12)
            if len(P) > 2:
                f.add(_limb(P, [0.2] + [0.27] * (len(P) - 2) + [0.2], 6), k=0.16)
    S = _curve(SPINE, 10)
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(S, axis=0), axis=1))]
    for q in np.arange(1.7, L[-1] - 1.3, 0.72):  # vertebrae, set on the measured back
        p, p2 = (A([np.interp(v, L, S[:, i]) for i in range(3)]) for v in (q, q + 0.1))
        t = _n(p2 - p)
        b = _n(A([0, 1.0, 0.0]) - t * t[1])
        sp = f.surface_point(p - b * 0.8, b, 4.0)
        if sp is not None:
            f.add(Ellipsoid(sp - b * 0.08, (pick(0.36, 0.5), 0.36, 0.3), np.stack([np.cross(b, t), b, t], 1)), k=0.12)
    f.sub(Sphere((0, -1.5, 9.5), 0.17), k=0.1)


def _fundoshi(f):
    pick = config.fdm_pick
    t = pick(0.34, 0.55)
    c = A([0, 0.95, 8.75])
    ring = [c + A([1.98 * math.sin(a), -1.62 * math.cos(a), 0.28 * math.cos(a)]) for a in np.linspace(0, 2 * math.pi, 17)]
    for dz in (-0.2, 0.2):
        f.add(_limb([p + A([0, 0, dz]) for p in ring], [t] * 17, 3), k=0.05)
    # front apron, folded over the band
    f.add(Box((0, -0.85, 7.75), (0.95, pick(0.44, 0.62), 1.15), 0.25, rot_matrix(-16, 0, 3)), k=0.12)
    for x in (-0.42, 0.05, 0.5) if not config.FDM else ():
        f.add(Cone((x, -1.2, 8.7), (x * 1.3, -0.82, 6.9), 0.17), k=0.12)
    # knot at the back with two tails
    kn = A([0, 2.72, 8.6])
    f.add(Ellipsoid(kn, (0.62, 0.45, 0.48)), k=0.08)
    for s, L in ((-1, 2.3), (1, 1.7)):
        P = [kn, kn + A([s * 0.45, 0.42, -0.5]), kn + A([s * 0.6, 0.25, -0.6 * L]), kn + A([s * 0.95, 0.42, -L])]
        f.add(_limb(P, [t, t * 1.1, t * 1.15, t * 1.2], 6), k=0.08)


# ------------------------------------------------------------------ head
def _head(f, rng):
    pick, rf = config.fdm_pick, config.r_feature
    H = HEAD
    f.add(H.ell((0, 0.3, 0.55), (2.05, 2.15, 1.85)), k=0.4)
    f.add(H.ell((0, -1.05, -0.35), (1.75, 1.35, 1.1)), k=0.4)  # muzzle
    f.add(H.ell((0, -0.95, -1.75), (1.5, 1.45, 0.72), rot_matrix(16, 0, 0)), k=0.3)  # dropped jaw
    for s in (-1, 1):
        f.add(H.ell((s * 1.4, -1.25, -0.15), (0.6, 0.7, 0.5)), k=0.25)  # cheekbone
    # mouth
    f.sub(H.ell((0, -2.2, -1.05), (1.4, 1.75, 0.74), rot_matrix(9, 0, 0)), k=0.12)
    lip = [(-1.72, -1.15, -0.35), (-1.15, -2.02, -0.52), (0, -2.45, -0.42), (1.15, -2.02, -0.52), (1.72, -1.15, -0.35)]
    f.add(_limb([H.p(p) for p in lip], [pick(q, 0.42) for q in (0.26, 0.3, 0.32, 0.3, 0.26)], 6), k=0.12)
    low = [(-1.72, -1.15, -0.35), (-1.3, -1.92, -1.6), (0, -2.4, -2.1), (1.3, -1.92, -1.6), (1.72, -1.15, -0.35)]
    f.add(_limb([H.p(p) for p in low], [pick(q, 0.44) for q in (0.26, 0.33, 0.36, 0.33, 0.26)], 6), k=0.12)
    for x, L in pick(((-1.05, 0.62), (-0.55, 0.42), (0.5, 0.45), (1.0, 0.7)), ((-1.0, 0.6), (1.0, 0.6))):  # crooked upper teeth
        q = A([x, -2.4 + 0.32 * x * x, -0.55])
        f.add(H.cone(q, q + A([x * 0.08, 0.05, -L]), rf(0.3), pick(0.3, 0.52)), k=0.03)
    for x in (-1.12, 1.12):  # lower tusks
        q = A([x, -2.05, -1.7])
        f.add(H.cone(q, q + A([x * 0.12, -0.05, 0.62]), rf(0.31), pick(0.3, 0.54)), k=0.03)
    # snub nose
    f.add(H.ell((0, -2.3, 0.3), (0.5, 0.5, 0.42)), k=0.15)
    for s in (-1, 1):
        f.add(H.sphere((s * 0.42, -2.2, 0.16), 0.3), k=0.1)
        if config.FDM:
            continue
        f.sub(H.sphere((s * 0.27, -2.66, 0.1), 0.15), k=0.04)
    # bulging eyes: ball, pupil, upper lid and pouch
    for s in (-1, 1):
        e = A([s * 1.0, -1.72, 1.02])
        f.sub(H.sphere(e, 0.95), k=0.1)
        f.add(H.sphere(e, 0.84), k=0.02)
        g = _n(A([s * 0.12, -1.0, -0.22]))
        f.sub(H.sphere(e + g * 0.9, 0.29), k=0.03)
        for zz, r0, sg in ((0.6, pick(0.2, 0.3), 1), (-0.62, pick(0.17, 0.28), -1)):
            P = [e + A([dx * 0.95, -math.sqrt(max(0.0, 0.84 ** 2 - (dx * 0.72) ** 2 - zz * zz)) - 0.02, zz - sg * 0.45 * dx * dx]) for dx in (-0.9, -0.5, 0, 0.5, 0.9)]
            f.add(_limb([H.p(p) for p in P], [r0] * 5, 5), k=0.08)
        f.add(_limb([H.p(p) for p in ((s * 0.25, -2.15, 1.45), (s * 0.7, -1.9, 2.1), (s * 1.45, -1.45, 2.3), (s * 2.05, -0.75, 1.8))], [pick(q, 0.52) for q in (0.28, 0.32, 0.3, 0.26)], 6), k=0.15)  # raised brow
        # bat ear with a cupped front
        r, u = A([s * 1.75, 0.15, 0.5]), rot_matrix(0, s * 62, s * 16)
        f.add(H.ell(r + u @ A([0, 0, 1.0]), (0.95, pick(0.45, 0.72), 1.75), u), k=0.2)
        tip = r + u @ A([0, 0.1, pick(3.15, 2.5)])
        f.add(H.cone(r + u @ A([0, 0, 1.7]), tip, 0.55, pick(0.31, 0.54)), k=0.25)
        f.sub(H.ell(r + u @ A([0, pick(-0.45, -0.78), 1.25]), (0.55, 0.3, 1.25), u), k=0.1)
    # greasy hair
    pts = []
    for i in range(400):  # roots: a spiral over the scalp, behind the hairline
        t = i / 399
        z = 1 - 1.25 * t
        q = math.sqrt(max(0.0, 1 - z * z))
        a = i * 2.39996
        p = A([q * math.cos(a), q * math.sin(a), z])
        if p[1] > -0.42 + 0.9 * max(0.0, 0.75 - p[2]) and all(np.linalg.norm(p - o) > pick(0.36, 0.5) for o in pts):
            pts.append(p)
    for p in pts:
        root = A([0, 0.35, 0.6]) + p * A([1.85, 1.95, 1.7])
        d = _n(p + A([0, 0.35, 0.55]) + rng.normal(size=3) * 0.2)
        L = rng.uniform(2.0, 3.3) * (1.0 + 0.35 * max(0.0, p[2]))
        side = _n(np.cross(d, rng.normal(size=3)))
        bend = A([0, 0.55, -0.35 - 0.5 * (1 - p[2])]) + side * rng.uniform(-0.5, 0.5)
        P = [root - p * 0.25, root + d * L * 0.4, root + d * L * 0.75 + bend * 0.35 * L * 0.5, root + d * L * 0.95 + bend * L * 0.55]
        if config.FDM:
            f.add(_limb([H.p(q) for q in P], [0.68, 0.66, 0.62, 0.56], 6), k=0.06)
            continue
        t0, u2 = rng.uniform(0, 2 * math.pi), np.cross(d, side)
        for j in range(3):  # three strands, wound a little and meeting at the tip
            Q = [q + (side * math.cos(t0 + 2.094 * j + 0.45 * i) + u2 * math.sin(t0 + 2.094 * j + 0.45 * i)) * o for i, (q, o) in enumerate(zip(P, (0.24, 0.27, 0.2, 0.05)))]
            f.add(_limb([H.p(q) for q in Q], [0.33, 0.33, 0.32, 0.3], 6), k=0.05)


def _tongue(f, seed):
    """Broad flat tongue out of the mouth, over the front rim and down the staves."""
    pick = config.fdm_pick
    H = HEAD
    P = [H.p((0, -0.6, -1.35)), H.p((0, -2.2, -1.42)), H.p((-0.1, -3.7, -1.85)), A([-0.75, -8.6, 9.8]), A([-1.0, -8.15, 7.4]),
         _rim(-10, 0.42, TH + 0.35), _rim(-9, 0.42, 3.4), _rim(-14, 0.52, 2.0), _rim(-24, 0.55, 1.35), _rim(-33, 0.65, 1.95)]
    C = _curve(P, 9)
    n = len(C)
    W = np.interp(np.linspace(0, 1, n), [0, 0.2, 0.55, 0.8, 0.93, 1], [1.05, 1.25, 1.6, 1.5, 1.0, 0.5])
    th = pick(0.42, 0.56)
    ops = []
    for i in range(0, n - 1):
        c, t = (C[i] + C[i + 1]) / 2, _n(C[i + 1] - C[i])
        w = float(np.clip((i / n - 0.12) / 0.25, 0, 1))  # its upper side turns outward as it falls
        up = (1 - w) * A([0, -0.2, 1.0]) + w * _n(A([c[0] - TC[0], c[1] - TC[1], 0.0]))
        v = _n(up - t * (up @ t))
        ops.append((c, np.stack([np.cross(v, t), v, t], 1), W[i], float(np.linalg.norm(C[i + 1] - C[i]))))
    for c, R, w, L in ops:
        f.add(Ellipsoid(c, (w, th * 1.12, max(L * 1.6, 0.62)), R), k=0.12)
    # centre groove and taste buds on the outer face
    top = [c + R[:, 1] * (th * 1.12 + 0.02) for c, R, w, L in ops]
    a, b = int(n * 0.2), n - 6
    f.sub(_limb(top[a:b:4], [0.15] * len(top[a:b:4]), 4), k=0.14)
    if not config.FDM:
        rng = np.random.default_rng(seed)
        for i in range(a, b):
            c, R, w, L = ops[i]
            for x in rng.uniform(0.2, 0.75, 1) * w * rng.choice((-1, 1), 1):
                q = c + R[:, 0] * x + R[:, 1] * (th * 1.12 * math.sqrt(1 - (x / w) ** 2) - 0.05) + R[:, 2] * rng.uniform(-0.2, 0.2)
                f.add(Sphere(q, 0.12), k=0.08)


# ------------------------------------------------------------------ floor
def _floor(f, seed):
    pick = config.fdm_pick
    # duckboard: three slats on two battens
    B = Local((6.3, -6.0, 0.0), rot_matrix(0, 0, 44))
    for y in (-1.6, 1.6):
        f.add(B.box((0, y, 0.25), (2.25, pick(0.45, 0.6), pick(0.45, 0.6)), 0.06))
    wn = Noise3(0.5, seed + 5)
    for x, dy in ((-1.55, 0.15), (0, -0.2), (1.55, 0.05)):
        g = Local(B.p((x, dy, 0.85)), B.R)

        def grain(X, Y, Z, g=g):
            q = [(X - g.c[0]) * g.R[0, i] + (Y - g.c[1]) * g.R[1, i] for i in range(2)]
            return 0.06 * wn(q[0] * 2.2, q[1] * 0.25, 0 * X + g.c[0])
        f.add(Displace(g.box((0, 0, 0), (pick(0.6, 0.64), 2.5, pick(0.4, 0.56)), 0.1), grain, 0.07))
        for y in (-1.6, 1.6):
            f.add(g.sphere((0, y - dy, pick(0.34, 0.45)), pick(0.2, 0.3)))  # peg
    # wash pail on its side, mouth to the front, and the puddle it spilled
    K = Local((-7.1, -4.4, 1.5), rot_matrix(0, 0, 24) @ rot_matrix(90, 0, 0))  # local z points out of its mouth
    R0, Lp = 1.62, 1.6
    ns = 13

    def pail(X, Y, Z):
        q = [(X - K.c[0]) * K.R[0, i] + (Y - K.c[1]) * K.R[1, i] + (Z - K.c[2]) * K.R[2, i] for i in range(3)]
        r = np.sqrt(q[0] ** 2 + q[1] ** 2)
        e = np.abs(np.sin(np.arctan2(q[0], q[1]) * ns / 2)) * 2 / ns * R0
        o = r - (R0 + 0.06 * q[2] - pick(0.13, 0.06) * np.exp(-(e / 0.11) ** 2))
        o = smin(o, np.sqrt((r - R0 - 0.02) ** 2 + (np.abs(q[2] - 0.05) - 0.85) ** 2) - pick(0.26, 0.34), 0.03)
        cup = np.maximum(r - (R0 - pick(0.62, 1.12)), -(q[2] + Lp - 0.7))
        return np.maximum(np.maximum(o, np.abs(q[2]) - Lp), -cup) * 0.9
    f.add(Func(pail, K.c - 2.6, K.c + 2.6))
    m = K.p((0, 0, Lp))
    for dx, dy, a, b in ((-0.1, -0.3, 1.2, 0.9), (0.6, -1.2, 1.5, 0.9), (2.2, -1.8, 1.3, 0.7)):
        f.add(Ellipsoid((m[0] + dx, m[1] + dy, 0.28), (a, b, 0.34)), k=0.35)
    # long-handled dipper leaning on the back of the tub, its cup tipped on the flagstones
    end = _rim(133, 0.3, 6.6)
    Q = Local((6.3, 5.9, 1.12), rot_matrix(0, 0, 40) @ rot_matrix(24, 0, 0))

    def cup(X, Y, Z):
        q = [(X - Q.c[0]) * Q.R[0, i] + (Y - Q.c[1]) * Q.R[1, i] + (Z - Q.c[2]) * Q.R[2, i] for i in range(3)]
        r = np.sqrt(q[0] ** 2 + q[1] ** 2)
        o = smin(np.maximum(r - 1.3, np.abs(q[2]) - 1.05), np.sqrt((r - 1.27) ** 2 + (q[2] - 0.35) ** 2) - pick(0.24, 0.32), 0.04)
        return smax(o, -np.maximum(r - pick(0.68, 0.46), pick(-0.35, 0.3) - q[2]), 0.05)
    f.add(Func(cup, Q.c - 1.9, Q.c + 1.9))
    side = Q.c + _n(A([end[0], end[1], Q.c[2]]) - Q.c) * 1.1
    f.add(Cone(side, end, pick(0.4, 0.54), pick(0.4, 0.54)))
    # toadstools at the back of the tub
    for x, y, h, r, lean in ((-2.6, 4.9, 2.3, 1.1, -0.25), (-4.3, 4.3, 1.5, 0.85, -0.2), (-3.5, 6.2, 1.1, 0.7, 0.1), (-0.9, 5.2, 1.2, 0.75, 0.15)):
        c = A([x + lean, y + 0.15, h])
        f.add(Cone((x, y, -0.2), c, pick(0.42, 0.55), pick(0.36, 0.55)), k=0.05)
        f.add(Func(lambda X, Y, Z, c=c, r=r: smax(np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2 + ((Z - c[2]) * 1.15) ** 2) - r, c[2] - pick(0.12, 0.4) - Z, 0.2), c - r - 0.2, c + r + 0.2), k=0.12)


def build(seed=1942):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.085, 0.086))
    hb = config.vox(0.11)  # tub and floor
    rng = np.random.default_rng(seed)

    def clip(f):
        X, Y, Z = f.grid()
        f.d = np.maximum(f.d, np.maximum(np.sqrt(X * X + Y * Y) - (R_top - 0.2), -0.6 - Z)).astype(np.float32)
        return f.to_manifold()

    # ---- tub
    t = Field((-6.3, TC[1] - 6.3, -0.8), (6.3, TC[1] + 6.3, TH + 1.0), hb)
    t.add(_tub(seed))
    for z, n in ((1.05, 26), (3.05, 27)):
        t.add(_hoop(z, n), k=0.05)
    _slime(t, rng)
    # ---- imp
    f = Field((-10.5, -10.8, 1.0), (8.5, 6.0, 21.5), h)
    _trunk(f)
    _legs(f)
    _arms(f)
    if not config.FDM:  # pebbled, wrinkled skin
        b = np.abs(f.d) < 0.3
        g = [np.broadcast_to(q, f.d.shape)[b] for q in f.grid()]
        f.d[b] += (0.055 * Noise3(0.42, seed + 7)(*g) + 0.03 * Noise3(0.9, seed + 8)(*g)).astype(np.float32)
    _fundoshi(f)
    _head(f, rng)
    _tongue(f, seed + 9)
    # ---- floor
    g = Field((-R_top, -R_top, -0.7), (R_top, R_top, 7.4), hb)
    _floor(g, seed)
    global HEAD_TOP
    HEAD_TOP = float(HEAD.p((0, 0.3, 2.4))[2])
    m = clip(t) + f.to_manifold() + clip(g)
    base, _ = textured_base(D, "flagstone", seed=seed)
    m = base + m.translate((0, 0, H))
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", sorted(((round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in parts), key=lambda q: q[0])[:-1])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the scalp above the base top (hair excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/akaname.py",
#  "items": [
#   {"id": "detail:akaname", "name": "Akaname", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 16.7, "preview": "dnd-minis/previews/detail/akaname.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["big eyes", "claws", "duckboard", "long tongue", "slime", "toadstools", "wild hair"],
#     "gear": ["bathtub", "ladle", "loincloth", "wash pail"],
#     "origin": ["japanese"],
#     "pose": ["squatting on a tub rim, licking the grime off its side"],
#     "race": ["akaname"],
#     "role": ["pest"],
#     "weapons": ["claws", "tongue"]}}
#  ]}
# ///

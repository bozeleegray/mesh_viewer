"""Umber Hulk, Large, 50 mm base: a burrowing horror of the Underdark, part ape and part beetle, with four eyes whose
gaze scrambles the mind.

It has just broken through into a mine: it wades out of the rubble with the right claws raised, the left claws raking
low, and the mandibles spread wide.

Head: broad and flat, sunk between the shoulders, with plates swept back over the neck; a pair of great faceted eyes at
the sides and a pair of small lidded ones between them; a gaping maw with teeth in both jaws, two mouth feelers and
two serrated, hooked mandibles.
Body: a domed shell of overlapping plates over the back, chest plates and a banded belly (`_Plates`, an ellipsoid
whose surface steps at each plate edge). Limbs: huge plated arms with three digging claws and a thumb claw, and short
thick legs with three-toed feet.

Base (rocky): heaps of burst rock, an ore vein of crystals, and what the miners dropped: a pickaxe with its haft
snapped, a helmet and a lantern.

No SRD stat block, so the base is engraved with the name only. Size (Large) and habitat (Underdark) are from the
stat block summary at https://www.aidedd.org/monster/umber-hulk; the pose and the scene are original.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Umber Hulk", "diam": 50.0, "size": "L", "height": 38.0, "color": (128, 106, 84)}
TAGS = {"category": "monster", "race": "umber hulk", "creature_type": "monstrosity", "role": "burrower",
        "weapons": ["claws", "mandibles", "gaze"], "gear": [], "armor": "none",
        "features": ["four eyes", "hooked mandibles", "domed shell", "digging claws", "plated limbs", "mouth feelers"],
        "pose": "wading out of burst rock, right claws raised, left claws raking low"}
HEAD_TOP = None


def _taper(r0, r1, n, p=1.6):
    return r0 + (r1 - r0) * np.linspace(0, 1, n) ** p


def _step(t):
    """Rises 0 to 1 over each unit of t and falls back over the last eighth: one overlapping plate."""
    q = t - np.floor(t)
    return np.where(q < 0.87, q / 0.87, (1 - q) / 0.13)


class _Plates(Displace):
    """Ellipsoid in overlapping plates along its local -Z; `bow` curves the plate edges across local X."""

    def __init__(self, c, radii, R, pitch, lift, bow=0.0, phase=0.0):
        c, R = np.asarray(c, float), np.asarray(R, float)

        def fn(X, Y, Z):
            d = (X - c[0], Y - c[1], Z - c[2])
            x, z = (sum(R[i, j] * d[i] for i in range(3)) for j in (0, 2))
            return -lift * _step((-z - bow * x * x) / pitch + phase)

        super().__init__(Ellipsoid(c, radii, R), fn, lift)


def _sleeve(a, b, ra, rb, n, lift):
    """Limb segment in n overlapping rings, each flaring toward b."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    v = (b - a) / float((b - a) @ (b - a)) * n
    return Displace(Cone(a, b, ra, rb), lambda X, Y, Z: -lift * _step((X - a[0]) * v[0] + (Y - a[1]) * v[1] + (Z - a[2]) * v[2]), lift)


def _claw(f, base, d, bend, ln, r, k=0.15):
    """Digging claw: a thick tapered blade curving toward `bend`, with a ridge along the outer curve."""
    d = _n(d)
    b = np.asarray(bend, float)
    b = _n(b - d * float(b @ d))
    q = spline([base - d * r * 0.5, base + d * ln * 0.35 - b * ln * 0.03, base + d * ln * 0.7 + b * ln * 0.08,
                base + d * ln * 0.97 + b * ln * 0.34], 6)
    rs = _taper(r, _tip(0.34), len(q), 1.7)
    f.add(Tube(q, rs), k)
    f.add(Tube([p - b * w * 0.8 for p, w in zip(q[2:-4], rs[2:-4])], rs[2:-4] * 0.42), 0.15)


def _paw(f, wr, d, palm, s, side):
    """Heavy digging hand: a plated back, three knuckled fingers ending in claws and a thumb claw.
    d is the pointing direction, palm the way the palm faces, side the way the thumb lies."""
    d = _n(d)
    pm = np.asarray(palm, float)
    pm = _n(pm - d * float(pm @ d))
    sd = np.cross(d, pm)
    sd = sd * (1 if float(sd @ np.asarray(side, float)) > 0 else -1)
    R = np.stack([np.cross(d, pm), d, pm], 1)
    c = wr + d * 2.2 * s
    f.add(Ellipsoid(c, np.array([3.3, 3.1, 2.1]) * s, R), 0.7)
    f.add(Ellipsoid(c - pm * 0.95 * s, np.array([2.8, 2.6, 1.6]) * s, R), 0.12)  # plate on the back
    for a in (-1, 0, 1):
        dd = _n(d + sd * a * 0.36)
        k0 = c + sd * a * 2.0 * s + d * (1.7 - 0.35 * abs(a)) * s
        k1 = k0 + dd * 2.5 * s + pm * 0.2 * s
        f.add(Cone(k0, k1, 1.35 * s, 1.2 * s), 0.25)
        f.add(Sphere(k0 - pm * 0.55 * s, 1.15 * s), 0.12)
        f.add(Sphere(k1 - pm * 0.2 * s, 1.35 * s), 0.12)
        _claw(f, k1 + dd * 0.4 * s, dd + pm * 0.35, pm, (6.6 - 0.7 * abs(a)) * s, 1.12 * s)
    t0 = c + sd * 2.5 * s - d * 0.8 * s
    td = _n(sd * 0.9 + d * 0.5 + pm * 0.5)
    f.add(Cone(t0, t0 + td * 2.2 * s, 1.3 * s, 1.15 * s), 0.35)
    _claw(f, t0 + td * 2.4 * s, td, d + pm * 0.6, 4.6 * s, 1.0 * s)


def _spur(f, o, d, r, ln, k=0.3):
    """Short blunt spur on the surface met from o along d."""
    d = _n(d)
    s = f.surface_point(o, d, t_max=14.0)
    if s is not None:
        f.add(Cone(s - d * r * 0.7, s + d * ln, r, _tip(0.4)), k)


def _foot(f, ankle, ball, fwd):
    fd = _n([fwd[0], fwd[1], 0])
    sd, up = np.array([-fd[1], fd[0], 0.0]), np.array([0, 0, 1.0])
    f.add(Cone(ankle, ball + up * 0.6, 2.9, 2.5), 0.6)
    f.add(Ellipsoid(ball, (3.8, 3.4, 2.0), np.stack([sd, fd, up], 1)), 0.6)
    f.add(Ellipsoid(ball + up * 0.9 - fd * 0.4, (3.1, 2.8, 1.6), np.stack([sd, fd, up], 1)), 0.12)
    for a in (-1, 0, 1):
        d = _n(fd + sd * a * 0.5)
        k = ball + sd * a * 2.1 + d * 3.0 - up * 0.1
        f.add(Cone(ball + sd * a * 1.8, k, 1.55, 1.4), 0.25)
        f.add(Sphere(k + up * 0.25, 1.45), 0.12)
        q = spline([k + up * 0.1, k + d * 1.8 + up * 0.35, k + d * 3.0 - up * 0.3, k + d * 3.6 - up * 1.1], 5)
        f.add(Tube(q, _taper(1.15, _tip(0.34), len(q))), 0.1)


def _facets(f, c, n, r, rings):
    """Compound eye: a ball with rings of small domes on the side facing n."""
    n = _n(n)
    u = _n(np.cross(n, (0, 0, 1.0)))
    v = np.cross(u, n)
    f.add(Sphere(c, r), 0.05)
    for th, m in rings:
        for j in range(m):
            a = 2 * math.pi * (j + 0.5 * (m > 6)) / m
            f.add(Sphere(c + (n * math.cos(th) + (u * math.cos(a) + v * math.sin(a)) * math.sin(th)) * r * 0.86, r * 0.255), 0.04)
    f.add(Torus(c + n * r * 0.22, n, r * 1.06, r * 0.26), 0.2)


def _head(f, K, Mh):
    fp = config.fdm_pick
    f.add(K.ell((0, 0.8, 0), (6.0, 5.2, 3.9)), 1.0)
    f.add(K.ell((0, -2.6, -0.2), (4.9, 3.4, 3.0)), 0.8)
    f.add(K.ell((0, -1.2, -3.6), (4.2, 3.9, 1.9)), 0.7)  # lower jaw
    for y, z, w, t in ((-2.2, 2.75, 2.7, 8), (0.6, 3.3, 4.3, 14), (3.4, 3.6, 5.4, 20)):  # brow and crown plates, each over the next
        f.add(K.ell((0, y, z), (w, 2.7, 0.95), rot_matrix(t, 0, 0)), 0.15)
    # maw
    f.sub(K.ell((0, -4.6, -2.25), (3.3, 3.2, 1.35)), 0.25)
    n = fp(9, 5)
    for row, z0, dz, w in ((0, -1.2, -1, 2.75), (1, -3.5, 1, 2.55)):
        for j in range(n - row):
            a = (j - (n - row - 1) / 2) / ((n - 1) / 2) * 1.05
            b = np.array([w * math.sin(a), -2.1 - (3.0 if row == 0 else 2.3) * math.cos(a), z0])
            ln = 1.0 if (j + row) % 2 else 1.35
            f.add(K.cone(b - [0, 0, dz * 0.3], b + [0, -0.15, dz * ln], fp(0.5, 0.62), _tip(0.27)), 0.08)
    # eyes: big faceted pair outside, small lidded pair inside
    rings = ((0.0, 1), (0.5, 6), (0.98, 12))
    for sx in (-1, 1):
        _facets(f, K.p((sx * 4.7, -3.7, 1.5)), Mh @ np.array([sx * 0.6, -1, 0.3]), 2.05, rings)
        e, en = K.p((sx * 1.4, -5.55, 0.75)), _n(Mh @ np.array([sx * 0.15, -1, 0.12]))
        f.add(Sphere(e, 1.05), 0.05)
        f.add(Torus(e + en * 0.3, en, 1.08, 0.32), 0.12)
        f.sub(Sphere(e + en * 1.12, 0.42), 0.05)
        f.add(K.cone((sx * 0.3, -5.7, 1.75), (sx * 2.5, -5.2, 2.75), 0.6, 0.5), 0.2)  # scowling brow
        # mandible: out from the cheek, sweeping forward and in
        m = [K.p(p) for p in ((sx * 3.6, -1.6, -2.3), (sx * 6.4, -4.0, -2.7), (sx * 7.6, -8.2, -2.9), (sx * 6.3, -11.6, -2.7), (sx * 3.6, -13.4, -2.2))]
        q = spline(m, 7)
        rs = _taper(1.75, _tip(0.36), len(q), 1.5)
        f.add(K.ell((sx * 4.4, -1.8, -2.2), (2.1, 2.3, 1.9)), 0.4)
        f.add(Tube(q, rs), 0.25)
        f.add(Tube([p + Mh @ np.array([sx * 0.2, 0, 1.0]) * w * 0.75 for p, w in zip(q[4:-6], rs[4:-6])], rs[4:-6] * 0.5), 0.2)
        for i, ln in ((12, 1.5), (16, 1.7), (20, 1.4)):  # teeth along the inner edge
            t = _n(q[i + 1] - q[i - 1])
            inn = _n(np.cross(t, Mh @ np.array([0, 0, 1.0])) * -sx)
            inn = inn if float(inn @ (K.p((0, -7, -2.5)) - q[i])) > 0 else -inn
            f.add(Cone(q[i] + inn * rs[i] * 0.3, q[i] + inn * (rs[i] + ln) + t * 0.4, 0.75, _tip(0.32)), 0.15)
        q = spline([K.p(p) for p in ((sx * 1.6, -3.6, -4.1), (sx * 2.0, -5.4, -5.2), (sx * 1.7, -6.0, -7.2), (sx * 2.1, -5.6, -8.6))], 5)  # feelers
        f.add(Tube(q, _taper(0.85, fp(0.42, 0.56), len(q), 1.0)), 0.2)


def build(seed=1171):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    fp = config.fdm_pick
    f = Field((-R_b - 1.5, -R_b - 1.5, H - 0.7), (R_b + 0.5, R_b + 0.5, H + 48.0), config.vox(0.17))
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    coarse, grit = Noise3(3.2, seed), Noise3(1.0, seed + 1)
    stone = lambda X, Y, Z: 0.5 * coarse(X, Y, Z) + 0.16 * grit(X, Y, Z)  # noqa: E731
    # ---- trunk
    pel, chest = P(0, 5.5, 13.5), P(0, 2.2, 23.5)
    Mc = rot_matrix(24, 0, 0)
    C = Local(chest, Mc)
    f.add(Ellipsoid(pel, (7.4, 6.0, 5.4), rot_matrix(12, 0, 0)))
    f.add(_Plates(C.p((0, -1.6, -3.6)), (7.4, 6.0, 9.6), Mc, 2.4, 0.6, bow=-0.02), 0.6)  # banded belly
    f.add(C.ell((0, 0.4, 3.2), (10.2, 6.6, 6.0)), 1.2)
    for sx in (-1, 1):  # chest plates
        f.add(C.ell((sx * 3.7, -4.3, 2.6), (4.2, 2.6, 3.5), rot_matrix(0, sx * 12, sx * 16)), 0.2)
    f.add(_Plates(C.p((0, 3.0, -0.8)), (10.6, 6.9, 11.8), Mc, 4.0, 1.1, bow=0.03, phase=0.35), 0.2)  # shell
    f.add(_Plates(pel + [0, 0.8, 0.4], (7.7, 6.6, 6.0), rot_matrix(6, 0, 0), 3.0, 0.8, bow=0.03, phase=0.5), 0.3)  # rump plates
    # ---- legs, left foot forward
    for hip, knee, ankle, ball, fwd, sx in (
            (P(-4.8, 6.0, 12.6), P(-9.8, 3.2, 9.6), P(-9.6, 8.0, 3.8), P(-10.2, 5.4, 1.6), (-0.4, -1), -1),
            (P(4.8, 4.6, 12.6), P(9.4, -2.8, 10.6), P(8.8, -0.2, 4.0), P(9.2, -3.4, 1.6), (0.25, -1), 1)):
        f.add(Cone(hip, knee, 5.0, 3.5), 1.0)
        f.add(_sleeve(hip * 0.6 + knee * 0.4 + [sx * 0.8, -0.3, 0.6], knee + [sx * 0.2, 0, 0.2], 4.3, 3.3, 2, 0.7), 0.25)
        f.add(_sleeve(knee, ankle, 3.2, 2.7, 3, 0.6), 0.3)
        out = _n(knee - (hip + ankle) / 2)
        f.add(Ellipsoid(knee + out * 0.9, (2.7, 2.7, 2.9)), 0.2)
        _spur(f, knee, out + [0, 0, 0.4], 1.2, 1.9)
        _foot(f, ankle, ball, fwd)
    # ---- arms
    arms = {-1: (C.p((-9.4, -0.4, 5.2)), P(-16.8, -0.8, 26.6), P(-16.0, -7.2, 34.0), (0.1, -0.35, 1.0), (0.35, -1.0, -0.35), (1, 0, 0)),
            1: (C.p((9.4, -0.4, 5.2)), P(16.8, 0.6, 21.0), P(15.6, -9.2, 14.6), (-0.3, -0.75, -0.55), (-0.45, 0.35, -0.7), (-1, 0, 0.3))}
    for sx, (sh, el, wr, d, palm, side) in arms.items():
        f.add(Ellipsoid(sh, (4.9, 4.6, 4.7)), 1.0)
        f.add(_Plates(sh + [sx * 0.9, 0.3, 0.9], (5.0, 5.0, 4.6), rot_matrix(0, -sx * 40, 0), 2.6, 0.75, phase=0.2), 0.15)
        f.add(_sleeve(sh, el, 3.6, 3.0, 3, 0.55), 0.35)
        f.add(Sphere(el, 3.2), 0.25)
        mid = el * 0.6 + wr * 0.4
        f.add(Cone(el, mid, 3.0, 3.7), 0.4)
        f.add(_sleeve(mid, wr, 3.6, 2.7, 3, 0.65), 0.3)
        out = _n(el - (sh + wr) / 2)
        _spur(f, el, out, 1.5, 2.4)
        _spur(f, mid, out, 1.15, 2.0)
        _paw(f, wr, d, palm, 1.0, side)
    # ---- head
    hc = P(0.4, -8.6, 30.6)
    Mh = rot_matrix(-7, 0, 10)
    K = Local(hc, Mh)
    f.add(Cone(C.p((0, -0.6, 4.6)), K.p((0, 2.4, -0.4)), 5.6, 4.6), 1.0)
    _head(f, K, Mh)
    # ---- chitin: shallow swells, grain and pits
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = (np.broadcast_to(q, f.d.shape)[band] for q in (X, Y, Z))
    n1, n2 = Noise3(1.5, seed + 3), Noise3(0.55, seed + 4)
    f.d[band] += (0.09 * n1(Xb, Yb, Zb) + 0.045 * n2(Xb, Yb, Zb)
                  + 0.25 * np.clip(n1(Yb + 9, Zb, Xb) - 0.4, 0, 0.4)).astype(np.float32)
    # ---- blunt knobs along the shell's plates
    for z, ln in ((6.6, 1.5), (3.0, 2.0), (-1.0, 2.0), (-5.0, 1.6), (-8.6, 1.1)):
        for x in (-0.75, 0.0, 0.75):
            _spur(f, C.p((0, 2.0, z)), Mc @ np.array([x, 1.0, 0.1]), 1.15 - 0.25 * abs(x), ln * (1 - 0.35 * abs(x)))
    # ---- burst rock, piled behind and round the feet
    rng = np.random.default_rng(seed)
    rocks = [(-13.5, 14.0, 4.2, 3.4), (-7.5, 18.0, 3.6, 2.6), (0.0, 18.6, 4.4, 3.6), (7.6, 17.0, 3.8, 3.0), (14.0, 12.4, 4.0, 3.2),
             (18.6, 6.4, 2.6, 1.6), (-18.6, 7.6, 2.8, 1.8), (-10.6, 16.6, 2.6, 6.2), (3.6, 17.4, 2.8, 6.4), (11.2, 14.8, 2.3, 5.8)]
    rocks += [(-19.6, -4.6, 1.8, 0.7), (-16.8, -9.0, 1.3, 0.4), (19.6, -5.2, 1.9, 0.8), (17.4, -9.6, 1.2, 0.4), (0.4, 1.0, 1.7, 0.4),
              (-2.6, -5.6, 1.1, 0.3), (6.8, -19.2, 1.3, 0.3), (-20.6, 1.8, 1.2, 0.4)]
    for x, y, r, z in rocks:
        e = np.array([r, r * 0.8, r * 0.75]) * rng.uniform(0.85, 1.1, 3)
        f.add(Displace(Box(P(x, y, z - 0.4), e, 0.35, rot_matrix(*rng.uniform(-28, 28, 2), rng.uniform(0, 180))), stone, 0.7), 0.25)
    for x, y, tilt, az, ln, r in ((-15.8, 10.4, 25, 200, 6.6, 1.3), (-17.4, 11.8, 42, 170, 5.0, 1.0), (-14.2, 9.2, 48, 260, 4.4, 0.95)):  # crystals
        a, t = math.radians(az), math.radians(tilt)
        w = np.array([math.sin(t) * math.cos(a), math.sin(t) * math.sin(a), math.cos(t)])
        u = _n(np.cross(w, (0.3, 1, 0)))
        v, c0 = np.cross(w, u), P(x, y, 2.2)

        def crystal(X, Y, Z, c0=c0, u=u, v=v, w=w, ln=ln, r=r):
            q = [(X - c0[0]) * e[0] + (Y - c0[1]) * e[1] + (Z - c0[2]) * e[2] for e in (u, v, w)]
            hx = np.max([q[0] * math.cos(b) + q[1] * math.sin(b) for b in np.arange(6) * math.pi / 3], axis=0)
            return np.maximum(np.maximum(hx - r, (hx + 0.62 * (q[2] - ln)) * 0.85), -q[2] - 1.5)

        f.add(Func(crystal, c0 - ln - r - 1, c0 + ln + r + 1), 0.05)
    # ---- what the miners dropped
    a, b = P(-12.6, -12.0, 0.8), P(-5.0, -17.4, 0.8)  # pickaxe, snapped haft
    f.add(Cone(a, b, 0.75), 0.05)
    ax = _n(b - a)
    sd = np.cross((0, 0, 1.0), ax)
    f.add(Box(b, (1.15, 1.25, 0.95), 0.15, np.stack([ax, sd, (0, 0, 1.0)], 1)), 0.05)
    for sg in (-1, 1):
        q = spline([b, b + sd * sg * 2.6 - ax * 0.15, b + sd * sg * 4.9 - ax * 1.0], 5)
        f.add(Tube(q, _taper(0.95, _tip(0.42), len(q))), 0.08)
    for t in (-0.45, 0.4):  # splinters
        f.add(Cone(a, a - ax * 1.3 + sd * t, fp(0.4, 0.5), _tip(0.25)), 0.1)
    f.add(Cone(a - ax * 2.2 - sd * 2.4, a - ax * 4.6 - sd * 0.6, 0.72), 0.05)
    L = Local(P(10.6, -15.0, 0.2), rot_matrix(-10, 8, 25))  # helmet
    f.add(L.ell((0, 0, 0.2), (3.7, 4.2, fp(0.62, 0.95))), 0.05)
    f.add(L.ell((0, 0, 0.6), (2.7, 3.1, 2.5)), 0.2)
    f.add(Tube([L.p((0, 3.1 * math.cos(s), 0.7 + 2.5 * math.sin(s))) for s in np.linspace(0.25, 2.9, 14)], [0.42] * 14), 0.12)
    f.add(L.cone((0, -2.3, 1.7), (0, -3.5, 1.9), 0.95, 1.0), 0.1)  # lamp on the front
    f.sub(L.ell((0, -4.4, 2.0), (0.6, 0.5, 0.6)), 0.05)
    G = Local(P(2.8, -20.0, 1.55), rot_matrix(0, 90, 24))  # lantern on its side
    for z, r in ((-2.0, 1.55), (1.5, 1.5)):
        f.add(G.cone((0, 0, z), (0, 0, z + 0.35), r - 0.35), 0.02)
        f.add(Torus(G.p((0, 0, z + 0.15)), G.R[:, 2], r - 0.3, 0.42), 0.05)
    f.add(G.cone((0, 0, -1.8), (0, 0, 1.6), fp(1.05, 1.3)), 0.05)
    for j in range(fp(6, 0)):
        s = j * math.pi / 3
        f.add(G.cone((1.2 * math.cos(s), 1.2 * math.sin(s), -1.9), (1.2 * math.cos(s), 1.2 * math.sin(s), 1.6), fp(0.24, 0.42)), 0.05)
    f.add(G.cone((0, 0, 1.6), (0, 0, 3.0), 1.1, 0.6), 0.1)
    # ---- trim to the base
    Zf = np.broadcast_to(Z, f.d.shape)
    rad = np.broadcast_to(np.sqrt(X ** 2 + Y ** 2), f.d.shape)
    f.d = np.maximum(f.d, (H - 0.6) - Zf).astype(np.float32)
    f.d = np.where(Zf < H + 0.4, np.maximum(f.d, rad - (R_top - 0.2)), f.d).astype(np.float32)
    f.d = np.where(Zf < H + 14, np.maximum(f.d, rad - (R_b - 0.05)), f.d).astype(np.float32)
    HEAD_TOP = float(K.p((0, 1.0, 4.4))[2] - H)
    base, _ = textured_base(D, "rocky", seed=seed)
    parts = (base + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


def measure_height(m):
    """Top of the head plates, without the raised claws, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/umber_hulk.py",
#  "items": [
#   {"id": "detail:umber_hulk", "name": "Umber Hulk", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 38.0, "preview": "dnd-minis/previews/detail/umber_hulk.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["caves", "underdark"],
#     "features": ["digging claws", "domed shell", "four eyes", "hooked mandibles", "mouth feelers", "plated limbs"],
#     "pose": ["wading out of burst rock, right claws raised, left claws raking low"],
#     "race": ["umber hulk"],
#     "role": ["burrower"],
#     "weapons": ["claws", "gaze", "mandibles"]}}
#  ]}
# ///

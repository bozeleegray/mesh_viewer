"""Pazuzu, Medium, 25 mm base: the king of the wind demons of Mesopotamian myth (Assyria and Babylonia), who brings the
burning wind and the locusts, and whose image was hung up to drive off the demoness Lamashtu. He stands as the bronze
statuette in the Louvre does: right hand raised, left hand down, two pairs of wings spread, the scorpion's tail up.

Detail pass: sculpted from scratch (it was the shared human figure with paddle wings and horns like strings of beads).
- Head: a snarling, square-muzzled dog's face with bulging eyes under flaring brows, wrinkled cheeks, human ears, a
  beard of locks, and two ridged gazelle horns.
- Body: starved and sinewy, ribs and belly muscles showing, with overlapping scales on the back, flanks and limbs; a
  rolled girdle with a fringed cloth blown to one side.
- Wings: two pairs, the arm under real plumage: flight feathers with shaft and barbs under coverts on both faces.
- Feet: an eagle's, scaled shanks and hooked talons closed on the bricks.
- Tail: a scorpion's, six keeled segments and a sting.

Base: a ruined mud-brick wall drowning in rippled sand, with locusts and a clay amulet tablet.

The feathers are the Thunderbird's (`thunderbird._feather`).

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold, Mesh
from scipy.ndimage import gaussian_filter

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Displace, Ellipsoid, Field, Func, Noise2, Noise3, Sphere, rot_matrix
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.thunderbird import _feather, _grad, _limb
from detailed.undead import Tube, spline

META = {"name": "Pazuzu", "diam": 25.0, "size": "M", "height": 29.0, "color": (150, 112, 70)}
TAGS = {"category": "monster", "race": "pazuzu", "creature_type": "fiend", "role": "king of the wind demons",
        "weapons": ["claws", "bite", "sting"], "gear": ["girdle", "amulet tablet"], "armor": "scale",
        "features": ["gazelle horns", "dog muzzle", "bulging eyes", "beard", "four wings", "talons", "scorpion tail", "scales",
                     "locusts", "ruined wall"],
        "pose": "standing on a ruined wall, right hand raised, left hand down, wings spread"}
HEAD_TOP = None
BRICK = 1.3  # height of a course
R_MAX = 12.15  # nothing reaches past this


# ------------------------------------------------------------------ base
def _ground(f, H, R_top, seed):
    """Sand in wind ripples, banked against the wall, and the courses of brick standing out of it."""
    rng = np.random.default_rng(seed)
    n1, n2 = Noise2(4.5, seed), Noise2(0.5, seed + 1)

    def sand(X, Y, Z):
        r = np.sqrt(X ** 2 + Y ** 2)
        s = (0.55 * X + 0.95 * Y + 0.9 * n1(X, Y)) / 1.45  # ripples: long windward slope, short lee slope
        s = s - np.floor(s)
        rip = np.where(s < 0.68, s / 0.68, (1 - s) / 0.32)
        bank = 1.15 * np.exp(-((X + 0.5) ** 2 / 38 + (Y - 3.5) ** 2 / 22))
        h = 0.3 + 0.34 * rip * rip * (3 - 2 * rip) + bank + 0.14 * n1(X, Y) + 0.03 * n2(X, Y)
        h = h * np.clip((R_top + 0.1 - r) / 1.6, 0, 1) ** 0.7
        return np.maximum((Z - H - h) * 0.75, r - R_top + 0.1)
    f.add(Func(sand, (-R_top, -R_top, H - 1), (R_top, R_top, H + 3)))
    nz = Noise3(0.8, seed + 2)
    A = math.radians(-14)
    ux, uy = np.array([math.cos(A), math.sin(A), 0]), np.array([-math.sin(A), math.cos(A), 0])
    # courses, bottom up: (row offset, [(position along the wall, across the wall)])
    rows = ((0, [(-6.9, 0), (-3.7, 0), (-0.5, 0), (2.7, 0), (5.9, 0), (-5.3, 1.9), (-2.1, 1.9), (1.1, 1.9), (4.3, 1.9),
                 (-3.8, -1.9), (-0.6, -1.9), (2.6, -1.9), (5.8, -1.9), (3.4, -3.7), (0.3, -3.7)]),
            (1, [(1.2, 0), (4.4, 0), (2.7, 1.9), (5.8, 1.9), (2.6, -1.9), (5.4, -1.9), (3.0, -3.6)]),
            (2, [(2.7, 0.1), (5.6, 0.2), (3.9, -1.75), (3.1, -3.3)]))
    for lev, items in rows:
        for u, v in items:
            c = ux * u + uy * (v - 0.7) + np.array([*rng.uniform(-0.1, 0.1, 2), H + BRICK * (lev + 0.5) - 0.02])
            M = rot_matrix(*rng.uniform(-2.0, 2.0, 2), math.degrees(A) + rng.uniform(-3.5, 3.5))
            e = np.array([1.52, 0.88, BRICK / 2 + 0.03])
            if np.hypot(c[0], c[1]) > 9.3:
                continue
            f.add(Displace(Box(c, e, 0.2, M), lambda X, Y, Z: 0.1 * nz(X, Y, Z), 0.1), k=0.05)
    for x, y, z, a, b in ((-7.9, -4.6, 0.45, 40, 16), (8.6, -4.2, 0.4, -65, -14), (-1.6, 9.3, 0.6, 15, 20)):  # fallen bricks
        f.add(Displace(Box((x, y, H + z), (1.45, 0.86, 0.62), 0.2, rot_matrix(b, 8, a)), lambda X, Y, Z: 0.1 * nz(X, Y, Z), 0.1), k=0.08)


def _tablet(f, c, M):
    """A small clay amulet tablet, ruled and pressed with wedges. M: across, up, out."""
    hw, hh, ht = 1.7, 2.2, config.fdm_pick(0.5, 0.6)
    W = lambda u, v, w=0.0: np.asarray(c) + M @ np.array([u, v, w])  # noqa: E731
    f.add(Box(c, (hw, hh, ht), 0.35, M), k=0.05)
    f.add(_limb([W(-0.55, hh, 0), W(0, hh + 0.5, 0), W(0.55, hh, 0)], [0.42, 0.45, 0.42], 4), k=0.1)  # its hanging lug
    if config.FDM:
        for v in (-1.2, -0.3, 0.6, 1.4):
            f.sub(_limb([W(-hw + 0.4, v, ht + 0.05), W(hw - 0.4, v, ht + 0.05)], [0.18, 0.18], 2), k=0.05)
        return
    rng = np.random.default_rng(5)
    for v in np.linspace(-1.65, 1.65, 5):
        f.sub(_limb([W(-hw + 0.3, v, ht + 0.03), W(hw - 0.3, v, ht + 0.03)], [0.1, 0.1], 2), k=0.03)
    for v in np.linspace(-1.65, 1.65, 5)[:-1] + 0.41:
        for u in np.arange(-1.15, 1.2, 0.55):
            a = rng.choice([-math.pi / 2, 0.0, -math.pi / 4])
            e = 0.2 * np.array([math.cos(a), math.sin(a)])
            f.sub(_limb([W(u - e[0], v - e[1], ht + 0.06), W(u + e[0], v + e[1], ht + 0.1)], [0.2, 0.09], 2), k=0.02)


def _locust(f, x, y, az, s=1.0):
    """A locust settled on whatever is at (x, y), heading az degrees from straight ahead."""
    fp = config.fdm_pick
    tp = f.surface_point((x, y, 2.4), (0, 0, 1), t_max=12)
    if tp is None:
        return
    M = rot_matrix(0, 0, az)
    L = lambda a, b, c: tp + s * (M @ np.array([a, b, c], float))  # noqa: E731
    ops = [("add", _limb([L(0, -1.25, 0.72), L(0, -0.4, 0.75), L(0, 0.9, 0.5), L(0, 2.0, 0.38)], [0.5 * s, 0.58 * s, 0.48 * s, 0.34 * s], 4), 0.05),
           ("add", Ellipsoid(L(0, -1.5, 0.62), np.array([0.42, 0.36, 0.56]) * s, M), 0.06),
           ("add", Box(L(0, 0.1, 0.1), np.array([0.34, 1.0, 0.5]) * s, 0.1, M), 0.15)]
    for o in (-1, 1):
        ops += [("add", Ellipsoid(L(o * 0.2, 0.75, 0.8), np.array([0.26, 1.5, 0.34]) * s, M @ rot_matrix(-6, 0, o * 3)), 0.04),  # wing case
                ("add", Sphere(L(o * 0.36, -1.6, 0.8), 0.2 * s), 0.02),
                ("add", _limb([L(o * 0.45, -0.1, 0.5), L(o * 0.85, 1.2, 1.35)], [0.34 * s, fp(0.32, 0.42)], 2), 0.05),  # leaping leg
                ("add", _limb([L(o * 0.85, 1.2, 1.35), L(o * 0.8, 1.5, 0.0)], [fp(0.33, 0.42), fp(0.32, 0.42)], 2), 0.03),
                ("add", _limb([L(o * 0.35, -0.8, 0.5), L(o * 0.8, -1.1, 0.0)], [0.32, 0.32], 2), 0.05)]
    f.apply_ops(ops)
    if not config.FDM:
        f.sub(_limb([L(-0.6, -0.95, 0.8), L(0, -0.85, 1.4), L(0.6, -0.95, 0.8)], [0.08] * 3, 4), k=0.03)  # collar


# ------------------------------------------------------------------ wings
# stations: shoulder, elbow, wrist, end of the hand (left side), then direction and length of the flight feathers
WS = np.array([0.0, 0.30, 0.66, 1.0])
UPPER = {"P": [(1.9, 2.0, 21.6), (5.2, 3.9, 23.6), (6.7, 3.5, 28.0), (8.0, 2.8, 31.0)],
         "S": [0.0, 0.15, 0.30, 0.5, 0.66, 0.78, 0.9, 1.0],
         "V": [(0.45, 0.1, -0.9), (0.55, 0.1, -0.85), (0.72, 0.05, -0.7), (0.93, 0, -0.38), (1.0, 0, 0.12), (0.88, 0, 0.45), (0.66, 0, 0.75), (0.3, 0, 0.95)],
         "L": [4.6, 5.2, 6.4, 6.6, 6.4, 6.6, 6.8, 6.6], "r": [1.15, 0.95, 0.72, 0.5]}
LOWER = {"P": [(1.5, 2.1, 17.6), (4.7, 4.0, 18.2), (7.6, 3.9, 16.0), (9.4, 3.2, 13.2)],
         "S": [0.0, 0.15, 0.30, 0.5, 0.66, 0.78, 0.9, 1.0],
         "V": [(0.02, 0.22, -1.0), (0.02, 0.2, -1.0), (0.04, 0.16, -1.0), (0.1, 0.1, -1.0), (0.16, 0.05, -1.0), (0.2, 0, -1.0), (0.28, 0, -0.95), (0.42, 0, -0.9)],
         "L": [5.2, 6.0, 7.0, 7.8, 7.8, 7.4, 6.6, 5.4], "r": [1.0, 0.85, 0.66, 0.48]}


def _wing(f, sx, H, W, rng):
    fp = config.fdm_pick
    M = np.array([sx, 1.0, 1.0])
    line = np.array(spline(W["P"], 12))
    ls = np.interp(np.linspace(0, 1, len(line)), [0, 1 / 3, 2 / 3, 1], WS)
    at = lambda T, s, S: np.array([np.interp(s, S, np.asarray(T)[:, i]) for i in range(3)])  # noqa: E731
    rad = lambda s: float(np.interp(s, WS, W["r"]))  # noqa: E731

    def frame_at(s):
        p = at(line, s, ls)
        N = _n((1 - s) * np.array([0.1, -1.0, 0.0]) + s * np.array([-0.32, -0.95, 0.0]))  # front face, cupped forward
        d = at(W["V"], s, W["S"])
        d = _n(d - N * float(d @ N))
        L = float(np.interp(s, W["S"], W["L"]))
        while np.hypot(*(p + d * L)[:2]) > R_MAX - 0.35 and L > 1.5:
            L -= 0.1
        return (p + (0, 0, H)) * M, d * M, N * M, L
    t = fp(0.36, 0.5)
    fine = np.linspace(0, 1, 40)
    ops = [("add", Tube([frame_at(s)[0] for s in fine], [rad(s) for s in fine], exact=True), 0.4)]
    ss = list(np.linspace(0.06, 0.64, 9)) + list(np.linspace(0.7, 1.0, 7))
    for i, s in enumerate(ss):  # secondaries, then slotted primaries
        p, d, N, L = frame_at(s)
        prim = i >= 9
        side = np.cross(d, N) * sx
        ops.append(("add", _feather(p, d, N + side * 0.18, L * (1 - rng.uniform(0, 0.04)), 0.78, t, lift=0.45 if prim else 0.25,
                                    barbs=0.1, point=3.2 if prim else 5.0), 0.03))
    for face in (1, -1):  # coverts, two rows on each face, then small ones laid round the leading edge
        for frac, off, n, w in ((0.55, 0.3, 14, 0.7), (0.32, 0.52, 16, 0.6)):
            for j in range(n):
                s = 0.03 + 0.95 * (j + 0.5 * (n == 16)) / n
                p, d, N, L = frame_at(s)
                side = np.cross(d, N) * sx
                ops.append(("add", _feather(p + N * face * off - d * 0.1, d - N * face * 0.04, N * face + side * 0.14 * face, L * frac * rng.uniform(0.92, 1.05), w,
                                            fp(0.32, 0.36), lift=0.1, barbs=0.07, point=4.0), 0.04))
        for u, n in ((-0.4, 11), (0.3, 12), (0.85, 11)):
            for j in range(n):
                s = 0.03 + 0.95 * (j + 0.5 * (n == 12)) / n
                p, d, N, L = frame_at(s)
                o = _n(N * face * math.sqrt(1 - u * u) - d * u)
                ops.append(("add", _feather(p + o * (rad(s) - 0.12), d - o * float(d @ o) + o * 0.06, o, 1.45, 0.58, 0.26, lift=-0.12, point=2.6), 0.05))
    f.apply_ops(ops)


# ------------------------------------------------------------------ hands, feet, tail
def _hand(f, w, fwd, nrm, side, s=1.0, curl=0.25):
    """An open clawed hand from the wrist w. fwd: along the fingers, nrm: out of the palm, side: +1 if the thumb lies along fwd x nrm."""
    fp = config.fdm_pick
    fwd = _n(fwd)
    nrm = _n(np.asarray(nrm, float) - fwd * float(np.dot(nrm, fwd)))
    lat = np.cross(fwd, nrm) * side
    Q = lambda a, b, c: w + s * (fwd * a + lat * b + nrm * c)  # noqa: E731
    r = fp(0.36, 0.46)
    ops = [("add", Ellipsoid(Q(1.0, 0, 0), np.array([1.15, 0.52, 1.25]) * s, np.stack([lat, nrm, fwd], 1)), 0.35),
           ("add", _limb([Q(0.3, 0.5, 0.1), Q(0.95, 1.15, 0.25)], [0.52 * s, 0.46 * s], 2), 0.25)]
    for i, (b, a0, ln, sp) in enumerate(((0.86, 1.75, 1.0, 0.34), (0.3, 1.95, 1.12, 0.1), (-0.3, 1.9, 1.06, -0.14), (-0.84, 1.65, 0.9, -0.4))):
        k = curl * (0.8 + 0.25 * i)
        p0, p1 = Q(a0, b, 0), Q(a0 + 0.85 * ln, b + sp * 0.7, 0.02 - 0.12 * k)
        p2, p3 = Q(a0 + 1.55 * ln, b + sp * 1.15, 0.5 * k), Q(a0 + 2.05 * ln, b + sp * 1.35, 1.25 * k)
        ops += [("add", _limb([p0, p1, p2, p3], [r * 1.12, r * 1.02, r * 0.95, r * 0.85], 4), 0.1), ("add", Sphere(p1, r * 1.16), 0.08),
                ("add", _limb([p3, Q(a0 + 2.6 * ln, b + sp * 1.45, 1.75 * k), Q(a0 + 2.85 * ln, b + sp * 1.5, 2.6 * k)], [r * 0.85, fp(0.31, 0.44), fp(0.25, 0.4)], 4), 0.03)]
    t = [Q(0.95, 1.15, 0.25), Q(1.6, 1.75, 0.4), Q(2.15, 2.0, 0.6)]
    ops += [("add", _limb(t, [r * 1.2, r * 1.05, r * 0.9], 4), 0.12),
            ("add", _limb([t[2], Q(2.6, 2.1, 0.95), Q(2.8, 2.1, 1.3)], [r * 0.85, fp(0.31, 0.44), fp(0.25, 0.4)], 4), 0.03)]
    f.apply_ops(ops)


def _foot(f, hk, an, turn):
    """An eagle's foot under the ankle an, the toes laid over whatever they stand on."""
    fp = config.fdm_pick
    g = f.surface_point((an[0], an[1] - 0.4, 2.4), (0, 0, 1), t_max=an[2] - 2.0)
    c = np.array([an[0], an[1] - 0.4, g[2] + 0.55])
    ops = [("add", _limb([an, (an + c) / 2 + (0, 0.1, 0), c], [0.72, 0.7, 0.85], 4), 0.2)]
    if not config.FDM:  # broad scutes down the shank
        ax = _n(an - hk)
        for q in np.linspace(0.05, 1.0, 6):
            m = hk + (an - hk) * q
            ops.append(("sub", _limb([m + np.array([math.sin(b) * 0.78, -math.cos(b) * 0.78, 0]) + ax * 0.2 * math.cos(b) for b in np.linspace(-1.5, 1.5, 7)], [0.1] * 7, 2), 0.06))
    for a, L in ((-42, 2.1), (-4, 2.5), (34, 2.2), (178, 1.35)):
        b = math.radians(a + turn)
        d = np.array([math.sin(b), -math.cos(b), 0])
        path = []
        for q in (0.0, 0.5, 1.0):
            xy = c + d * L * q
            tp = f.surface_point((xy[0], xy[1], 2.4), (0, 0, 1), t_max=c[2] - 1.6)
            z = tp[2] if tp is not None else c[2] - 1.2
            path.append(np.array([xy[0], xy[1], max(z, c[2] - 1.3) + (0.5, 0.52, 0.36)[int(q * 2)]]))
        e = path[-1]
        ops += [("add", _limb(path, [0.66, 0.56, 0.48], 4), 0.1), ("add", Sphere(path[1], 0.64), 0.12), ("add", Sphere(e, 0.55), 0.08),
                ("add", _limb([e + (0, 0, 0.05), e + d * 0.65 + (0, 0, 0.25), e + d * 1.2 + (0, 0, -0.12), e + d * 1.35 + (0, 0, -0.6)],
                              [0.42, 0.38, fp(0.33, 0.45), fp(0.26, 0.42)], 4), 0.03)]
        if not config.FDM:
            for q in np.linspace(0.2, 0.85, 4):  # scutes
                m = path[0] + (path[2] - path[0]) * q
                m[2] = np.interp(q, [0, 0.5, 1], [p[2] for p in path]) + np.interp(q, [0, 0.5, 1], [0.66, 0.6, 0.48])
                lt = np.array([d[1], -d[0], 0])
                ops.append(("sub", _limb([m + lt * 0.45 - (0, 0, 0.18), m + (0, 0, 0.03), m - lt * 0.45 - (0, 0, 0.18)], [0.07] * 3, 3), 0.05))
    f.apply_ops(ops)


def _tail(f, P):
    fp = config.fdm_pick
    pts = np.array(spline([P(0, 1.8, 14.6), P(-0.2, 4.6, 12.6), P(-0.7, 7.9, 13.2), P(-1.1, 9.6, 16.4), P(-1.1, 9.3, 20.2), P(-0.6, 7.6, 23.2)], 10))
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))]
    at = lambda q: np.array([np.interp(q * s[-1], s, pts[:, i]) for i in range(3)])  # noqa: E731
    f.add(_limb([P(0, 1.0, 15.2), at(0.0), at(0.1)], [1.1, 1.05, 0.9], 4), k=0.4)
    n = 6
    ops, cuts = [], []
    for i in range(n):  # each segment narrow at its base, swelling to a flared rim
        a, b = at(0.06 + 0.94 * i / n), at(0.06 + 0.94 * (i + 0.93) / n)
        r = 1.12 - 0.05 * i
        m = at(0.06 + 0.94 * (i + 0.55) / n)
        ops.append(("add", _limb([a, m, b], [r * 0.66, r * 0.92, r * 0.98], 4), 0.06))
        d = _n(b - a)
        lat = np.array([1.0, 0, 0]) - d * d[0]
        lat = _n(lat)
        dor = np.cross(d, lat)
        dor = dor if dor @ (m - P(0, 4.5, 19)) > 0 else -dor
        for u, v in ((0.62, 0.78), (-0.62, 0.78), (1.0, 0.0), (-1.0, 0.0)):  # keels
            o = (lat * u + dor * v) * r * 0.86
            ops.append(("add", _limb([a + o * 0.75, m + o, b + o * 1.06], [0.16, 0.2, fp(0.24, 0.3)], 3), 0.08))
        cuts.append(("sub", _limb([a * 0.45 + b * 0.55 + dor * r * 1.08, b * 0.9 + a * 0.1 + dor * r * 1.08], [0.16, 0.16], 2), 0.12))
    e, d = at(1.0), _n(at(1.0) - at(0.95))
    v = e + d * 1.25 + np.array([0, -0.15, 0.0])
    ops += [("add", Ellipsoid(v, (1.05, 1.1, 1.45), rot_matrix(math.degrees(math.atan2(-d[1], d[2])), 0, 0)), 0.15),
            ("add", _limb([v + d * 0.7, v + d * 1.7 + (0, -0.3, -0.1), v + d * 2.0 + (0, -1.3, -0.9), v + d * 1.6 + (0, -1.9, -1.9)],
                          [0.75, 0.5, fp(0.34, 0.48), fp(0.28, 0.42)], 6), 0.12)]
    f.apply_ops(ops + cuts)


# ------------------------------------------------------------------ head
def _head(f, hc, HM, s, rng):
    fp = config.fdm_pick
    L = lambda x, y, z: hc + s * (HM @ np.array([x, y, z], float))  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(L(*q), np.asarray(rad, float) * s, HM if rr is None else HM @ rr)  # noqa: E731
    T = lambda pts, rs, n=4: _limb([L(*q) for q in pts], [r * s for r in rs], n)  # noqa: E731
    piv = np.array([0, -0.1, -0.55])
    Rj = rot_matrix(27, 0, 0)
    J = lambda x, y, z: tuple(piv + Rj @ (np.array([x, y, z], float) - piv))  # noqa: E731
    ops = [("add", E((0, 0.25, 0.3), (1.3, 1.35, 1.25)), 0.4), ("add", E((0, -0.65, 0.75), (1.05, 0.6, 0.55)), 0.4),
           ("add", E((0, -1.35, -0.02), (0.72, 1.05, 0.62)), 0.35),
           ("sub", E((0, -1.6, -0.98), (0.72, 1.25, 0.42), rot_matrix(12, 0, 0)), 0.12),
           ("add", E(J(0, -1.0, -0.98), (0.8, 1.15, 0.34), Rj), 0.3), ("add", E(J(0, -1.8, -0.95), (0.52, 0.42, 0.4), Rj), 0.2),
           ("sub", E(J(0, -1.2, -0.58), (0.5, 1.0, 0.24), Rj), 0.1),
           ("add", T([J(0, -0.3, -0.66), J(0, -1.1, -0.62), J(0, -1.7, -0.52)], [0.34, 0.32, 0.24]), 0.05)]  # tongue
    for x in (-1, 1):
        ops += [("add", E((x * 0.9, -0.55, -0.3), (0.5, 0.75, 0.55)), 0.4),  # cheek
                ("add", E((x * 0.45, -1.95, -0.26), (0.52, 0.55, 0.42)), 0.15),  # square flews
                ("add", E((x * 0.3, -2.4, 0.2), (0.34, 0.24, 0.26)), 0.1)]
    ops += [("add", E((0, -2.45, 0.28), (0.34, 0.26, 0.26)), 0.1), ("sub", T([(0, -2.66, 0.05), (0, -2.55, -0.45)], [0.06, 0.06], 2), 0.04)]
    for x in (-1, 1):
        ops += [("sub", E((x * 0.34, -2.66, 0.16), (0.15, 0.14, 0.11)), 0.04),
                ("sub", E((x * 0.72, -1.2, 0.55), (0.52, 0.42, 0.42)), 0.12),
                ("add", Sphere(L(x * 0.7, -0.98, 0.52), 0.47 * s), 0.02),  # the bulging eye and its lids
                ("add", T([(x * 0.22, -1.38, 0.5), (x * 0.45, -1.42, 0.86), (x * 0.95, -1.2, 0.86), (x * 1.22, -0.8, 0.5)], [0.12, 0.13, 0.13, 0.12]), 0.05),
                ("add", T([(x * 0.22, -1.38, 0.46), (x * 0.5, -1.42, 0.16), (x * 0.95, -1.2, 0.14), (x * 1.22, -0.8, 0.46)], [0.12, 0.13, 0.13, 0.12]), 0.05),
                ("add", T([(x * 0.14, -1.52, 0.72), (x * 0.5, -1.36, 1.02), (x * 1.0, -1.05, 1.2), (x * 1.38, -0.6, 1.34)], [0.17, 0.27, 0.27, fp(0.16, 0.26)]), 0.3),  # brow, flaring
                ("add", T([(x * 0.62, -2.2, -0.42), (x * 0.86, -1.6, -0.52), (x * 0.96, -0.95, -0.6), (x * 0.86, -0.7, -1.05)], [0.15, 0.16, 0.16, 0.14]), 0.06),  # lips
                ("add", T([J(x * 0.62, -0.8, -0.68), J(x * 0.55, -1.45, -0.66), J(x * 0.3, -1.98, -0.68)], [0.15, 0.15, 0.14]), 0.06),
                ("add", T([(x * 0.42, -2.12, -0.5), (x * 0.42, -2.2, -0.88), (x * 0.38, -2.12, -1.14)], [0.21, 0.2, fp(0.15, 0.24)]), 0.03),  # fangs
                ("add", T([J(x * 0.38, -1.86, -0.72), J(x * 0.4, -1.95, -0.36), J(x * 0.37, -1.9, -0.1)], [0.21, 0.2, fp(0.15, 0.24)]), 0.03)]
        if not config.FDM:
            for j in range(3):
                ops.append(("add", T([(x * 0.56, -1.8 + 0.3 * j, -0.5), (x * 0.56, -1.8 + 0.3 * j, -0.8)], [0.14, 0.09], 2), 0.02))
    for j in range(4):
        ops.append(("add", Sphere(L((j - 1.5) * 0.16, -2.24, -0.6), 0.13 * s), 0.02))
    f.apply_ops(ops)
    det = []
    if not config.FDM:  # folds of the snarl, laid on the surface: three round each cheek, three over the muzzle
        def fold(o, dirs, r):
            q = [f.surface_point(L(*o), HM @ np.array(d, float), t_max=2.2 * s) for d in dirs]
            q = [p for p in q if p is not None]
            if len(q) > 2:
                det.append(("sub", _limb(q, [r * 0.6] + [r] * (len(q) - 2) + [r * 0.6], 4), 0.1))
        for x in (-1, 1):
            for j in range(3):
                fold((0, -0.75 + 0.3 * j, -0.1), [(x, -0.55 + 0.12 * j, 0.12), (x, -0.42 + 0.12 * j, -0.05), (x, -0.36 + 0.12 * j, -0.25), (x, -0.36 + 0.12 * j, -0.42)], 0.13)
        for j in range(3):
            fold((0, -1.5 - 0.25 * j, 0.0), [(-0.8, -0.1, 0.8), (-0.4, -0.15, 1), (0, -0.2, 1), (0.4, -0.15, 1), (0.8, -0.1, 0.8)], 0.12)
    for x in (-1, 1):
        det.append(("sub", Sphere(L(x * 0.8, -1.44, 0.54), 0.14 * s), 0.02))  # pupil
        b0, tip = L(x * 1.2, 0.1, 0.05), L(x * 1.62, 0.45, 0.72)  # a man's ear, standing out
        opn = HM @ _n(np.array([x * 0.55, -0.85, 0.0]))
        t = fp(0.62, 1.05)
        det += [("add", FlatCone(b0, tip, 0.42 * s, 0.52 * s, t, side=np.cross(opn, tip - b0), rr=0.25), 0.15),
                ("sub", Ellipsoid(tip - (tip - b0) * 0.2 + opn * (t * 0.5 + 0.08), (0.42, 0.42, 0.42)), 0.08), ("add", Sphere(b0 + opn * 0.2, 0.36), 0.1)]
        # gazelle horns: up, back and out, then forward at the tip, ringed with growth ridges
        h = np.array(spline([L(x * 0.52, -0.1, 1.25), L(x * 0.72, 0.15, 2.4), L(x * 1.05, 0.85, 3.7), L(x * 1.1, 1.35, 4.9), L(x * 0.9, 1.25, 5.8)], 8))
        rr = np.interp(np.linspace(0, 1, len(h)), [0, 0.7, 1], [0.66, 0.46, fp(0.31, 0.45)])
        det += [("add", Tube(h, rr, exact=True), 0.1), ("add", Sphere(h[0], 0.82), 0.25)]
        for i in range(3, 25, 2 if not config.FDM else 4):
            det.append(("add", Torus(h[i], h[i + 1] - h[i - 1], rr[i] - 0.02, fp(0.15, 0.22)), 0.06))
    lock = lambda p, d, b, ln, r: _limb([p - d * 0.4, p + d * ln * 0.35 + b * 0.1, p + d * ln * 0.72 + b * 0.5, p + d * ln + b], [r, r * 1.05, r * 0.8, fp(0.32, 0.45)], 4)  # noqa: E731
    for row, (y, z, ln, n) in enumerate(((-0.75, -1.1, 2.0, 5), (-1.25, -1.15, 2.3, 5), (-1.75, -1.15, 2.1, 4))):  # beard
        for j in range(n):
            q = (j - (n - 1) / 2) / ((n - 1) / 2)
            p = L(*J(q * (0.78 - 0.14 * row), y + 0.1 * abs(q), z))
            det.append(("add", lock(p, _n(HM @ np.array([0.25 * q, -0.05 - 0.12 * row, -1.0])), np.array([0.35, 0.1, 0.0]), ln - 0.5 * abs(q), 0.44), 0.05))
    for i, (z, ln) in enumerate(((-0.75, 2.0), (-0.1, 2.0), (0.6, 2.0), (1.15, 2.0))):  # hair swept back off the skull
        for j in range(9):
            a = math.radians(-76 + 19 * j + (9 if i % 2 else 0))
            rho = math.sqrt(max(0.05, 1 - ((z - 0.3) / 1.3) ** 2)) * 1.3
            p = L(rho * math.sin(a), 0.25 + rho * math.cos(a), z)
            if a > 1.45:
                continue
            det.append(("add", lock(p, _n(HM @ np.array([0.45 * math.sin(a), 0.5, -0.85])), np.array([0.25, 0.45, 0.1]), ln * rng.uniform(0.85, 1.1), 0.44), 0.06))
    f.apply_ops(det)


# ------------------------------------------------------------------ figure
def _body_ops(P):
    ops = [("add", Ellipsoid(P(0, 0.2, 20.6), (2.9, 2.05, 3.0), rot_matrix(6, 0, 0)), 0.0),  # rib cage
           ("add", _limb([P(0, 0.5, 14.9), P(0, 0.45, 16.6), P(0, 0.2, 18.4)], [1.95, 1.62, 1.8]), 0.8),
           ("add", Ellipsoid(P(0, 0.7, 14.9), (2.45, 1.75, 1.6)), 0.7),
           ("add", _limb([P(0, 0.6, 22.6), P(0, 0.1, 24.0), P(0, -0.6, 25.4)], [1.5, 1.25, 1.2]), 0.7)]
    for x in (-1, 1):
        ops += [("add", _limb([P(x * 0.9, 1.0, 23.8), P(x * 2.6, 0.8, 23.1), P(x * 3.5, 0.3, 22.6)], [0.8, 0.95, 1.1]), 0.6),  # trapezius
                ("add", Ellipsoid(P(x * 1.4, -1.45, 21.6), (1.65, 0.6, 1.0), rot_matrix(14, 0, x * -14)), 0.6),  # breast
                ("add", _limb([P(x * 0.35, -1.65, 22.9), P(x * 1.8, -1.35, 23.15), P(x * 3.2, -0.3, 23.3)], [0.32, 0.32, 0.32]), 0.2),  # collarbone
                ("add", Ellipsoid(P(x * 2.1, 1.5, 21.0), (1.3, 0.8, 2.0), rot_matrix(0, x * 14, 0)), 0.5),  # latissimus
                ("add", Ellipsoid(P(x * 1.15, 2.05, 14.4), (1.25, 1.1, 1.35)), 0.4)]
        for i in range(3):  # belly
            ops.append(("add", Ellipsoid(P(x * 0.58, -1.42 + 0.12 * i, 18.6 - 1.15 * i), (0.62, 0.3, 0.62)), 0.35))
        for i in range(4):  # ribs
            z = 19.9 - 0.72 * i
            k = (1.0, 0.97, 0.9, 0.8)[i]  # the cage narrows to the waist: keep the ribs seated in it
            ops.append(("add", _limb([P(x * (1.0 + 0.12 * i) * k, (-1.62 + 0.1 * i) * k, z - 0.15), P(x * 2.05 * k, -1.15 * k, z + 0.1), P(x * 2.6 * k, -0.1, z + 0.75)], [0.2, 0.3, 0.24]), 0.45))
    return ops


def _leg_ops(hp, kn, hk, an, sx):
    d = _n(kn - hp)
    fw = _n(np.array([0, -1.0, 0]) + d * d[1])
    c = _n(hk - kn)
    bk = _n(np.array([0, 1.0, 0]) - c * c[1])
    ot = np.array([sx * 1.0, 0, 0])
    return [("add", _limb([hp, (hp + kn) / 2, kn], [1.95, 1.65, 1.1]), 0.7),
            ("add", _limb([hp + fw * 0.7 + ot * 0.4, (hp + kn) / 2 + fw * 0.75 + ot * 0.45, kn + fw * 0.2 - d * 0.7 + ot * 0.4], [0.9, 1.0, 0.55]), 0.3),
            ("add", _limb([(hp + kn) / 2 + fw * 0.5 - ot * 0.4, kn - d * 0.8 - ot * 0.55 + fw * 0.1], [0.75, 0.6], 3), 0.25),
            ("add", Ellipsoid(kn + fw * 0.6, (0.75, 0.6, 0.8)), 0.25),
            ("add", _limb([kn, (kn + hk) / 2, hk], [1.05, 0.92, 0.68]), 0.35),
            ("add", _limb([kn + c * 0.6 + bk * 0.4, kn + c * 1.8 + bk * 0.65, hk - c * 0.9 + bk * 0.15], [0.7, 0.88, 0.4]), 0.3),
            ("add", Sphere(hk + bk * 0.12, 0.76), 0.15), ("add", _limb([hk, an], [0.68, 0.7], 2), 0.15)]


def _arm_ops(sh, el, wr, sx):
    u, v = _n(el - sh), _n(wr - el)
    b = _n(v - u * float(u @ v))  # toward the inside of the elbow
    return [("add", Ellipsoid(sh + (sx * 0.25, 0, -0.2), (1.35, 1.3, 1.5), rot_matrix(0, sx * -15, 0)), 0.5),
            ("add", _limb([sh, (sh + el) / 2, el], [1.05, 0.9, 0.78]), 0.35),
            ("add", _limb([sh + u * 1.0 + b * 0.35, (sh + el) / 2 + u * 0.3 + b * 0.55, el - u * 0.4 + b * 0.2], [0.55, 0.78, 0.45]), 0.2),
            ("add", _limb([sh + u * 0.8 - b * 0.4, (sh + el) / 2 - b * 0.42, el - b * 0.15], [0.6, 0.66, 0.42]), 0.2),
            ("add", Sphere(el - b * 0.25 - v * 0.15, 0.68), 0.15),
            ("add", _limb([el, el + v * 1.3, wr], [0.8, 0.98, 0.58]), 0.25)]


def _girdle(f, b, P):
    """A rolled girdle low on the hips and a fringed cloth, blown to his left."""
    fp = config.fdm_pick
    ring = []
    for a in np.linspace(0, 2 * math.pi, 33):
        z = 16.2 + 0.4 * math.sin(a)  # lower in front
        p = b.surface_point(P(0, 0.5, z), (math.cos(a), math.sin(a), 0), t_max=3.1)
        ring.append(p if p is not None else P(2.3 * math.cos(a), 0.5 + 1.8 * math.sin(a), z))
    ring = np.array(ring)
    ring[:, :2] = P(0, 0.5, 0)[:2] + (ring[:, :2] - P(0, 0.5, 0)[:2]) * 0.98
    f.add(Tube(ring, [0.5] * len(ring), exact=True), k=0.06)
    if not config.FDM:
        for i in range(0, 32):  # its twist
            t, o = _n(ring[(i + 1) % 32] - ring[i]), _n((ring[i] - P(0, 0.5, 15.7)) * (1, 1, 0))
            f.sub(_limb([ring[i] + o * 0.42 + (0, 0, 0.42) - t * 0.2, ring[i] + o * 0.6, ring[i] + o * 0.42 - (0, 0, 0.42) + t * 0.2], [0.08] * 3, 3), k=0.05)
    y0, n = -1.75, 7
    for j in range(n):  # the cloth: strips side by side, a hem, a fringe
        u = (j - (n - 1) / 2) * 0.52
        sw = 0.3 * math.sin(j * 1.9)
        q = [P(u, y0 + 0.3 + 0.05 * u * u, 15.7), P(u * 1.05 + 0.15, y0 - 0.55 + sw * 0.3, 13.6), P(u * 1.12 + 0.7, y0 - 0.65 + sw, 11.9), P(u * 1.2 + 1.55, y0 - 1.2 + sw, 10.5)]
        f.add(_limb(q, [0.42, 0.45, 0.46, 0.46], 5), k=0.12)
        f.add(Sphere(q[-1], 0.54), k=0.05)
        f.add(_limb([q[-1], q[-1] + (0.35, -0.1, -0.7), q[-1] + (0.85, -0.2, -1.3)], [0.36, 0.38, fp(0.33, 0.42)], 3), k=0.04)
    f.add(Sphere(P(0.1, -1.75, 15.8), 0.7), k=0.08)  # knot


def _scales(f, b, segs, rng):
    """Overlapping scales laid over the form b: segs = [(a, b, radius, flow, keep)]."""
    fp = config.fdm_pick
    L, w = fp(1.05, 1.4), fp(0.48, 0.66)
    for a0, a1, rad, flow, keep in segs:
        A = _n(a1 - a0)
        u = _n(np.cross(A, (0.31, 0.2, 0.93) if abs(A[2]) < 0.9 else (1.0, 0, 0)))
        v = np.cross(A, u)
        n = max(1, int(np.linalg.norm(a1 - a0) / (L * 0.62)))
        m = max(6, int(2 * math.pi * rad / (w * 1.75)))
        for i in range(n, -1, -1):
            o = a0 + (a1 - a0) * i / n
            for j in range(m):
                t = 2 * math.pi * (j + 0.5 * (i % 2)) / m
                p = b.surface_point(o, u * math.cos(t) + v * math.sin(t), t_max=rad * 1.7)
                if p is None or not keep(p):
                    continue
                g = _grad(b, p)
                fl = np.asarray(flow, float) - g * float(np.dot(flow, g))
                if np.linalg.norm(fl) < 0.3:
                    continue
                d = _n(_n(fl) + g * 0.16)  # a thick-lipped scale, its free edge standing off the hide
                n_ = _n(g - d * float(g @ d))
                f.add(Ellipsoid(p + d * L * 0.1 - n_ * 0.05, (w, L * 0.56 * rng.uniform(0.94, 1.06), 0.2), np.stack([np.cross(d, n_), d, n_], 1)), k=0.03)


def _lighten(m, tol=0.01):
    """Drop triangles that change the surface by less than tol. Collapsing can leave two vertices on one spot, which an
    STL welds into an edge shared by four faces: each twin is moved a hair toward its own neighbours."""
    mesh = m.simplify(tol).to_mesh()
    v, t = np.array(mesh.vert_properties)[:, :3], np.array(mesh.tri_verts)
    _, inv, cnt = np.unique(v, axis=0, return_inverse=True, return_counts=True)
    src = v.copy()
    for i in np.nonzero(cnt[inv.ravel()] > 1)[0]:
        nb = np.unique(t[(t == i).any(1)])
        d = src[nb[nb != i]].mean(0) - src[i]
        v[i] = src[i] + d * min(0.5, 0.01 / (np.linalg.norm(d) + 1e-9))
    return Manifold(Mesh(vert_properties=v.astype(np.float32), tri_verts=t.astype(np.uint32)))


def build(seed=9191):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    fp = config.fdm_pick
    rng = np.random.default_rng(seed)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    h = config.vox(fp(0.086, 0.1))
    f = Field((-R, -R, H - 0.6), (R, R, H + 39.0), h)
    _ground(f, H, R_top, seed)
    out = _n(np.array([-0.35, -0.8, 0.55]))
    up = _n(np.array([0, 0, 1.0]) - out * out[2])
    a, acr = math.radians(12), np.cross(up, out)
    _tablet(f, P(-4.6, -6.3, 1.75), np.stack([acr * math.cos(a) + up * math.sin(a), up * math.cos(a) - acr * math.sin(a), out], 1))
    # ---- the body, also alone in b, on which scales and girdle are laid
    b = Field((-9.5, -7.0, H + 2.0), (9.5, 5.0, H + 27.0), config.vox(0.2))
    legs = ((-1, P(-1.45, 0.7, 14.3), P(-2.9, -0.9, 9.2), P(-3.0, 1.9, 5.0), P(-3.2, 0.6, 2.7)),
            (1, P(1.45, 0.5, 14.3), P(3.3, -3.5, 11.3), P(3.6, -1.7, 7.4), P(3.8, -2.9, 5.2)))
    arms = ((-1, P(-3.6, 0.2, 22.5), P(-6.5, -1.9, 20.0), P(-7.5, -4.2, 23.6)), (1, P(3.6, 0.2, 22.5), P(5.9, 0.0, 18.4), P(6.9, -2.9, 16.0)))
    ops = _body_ops(P)
    for sx, *j in legs:
        ops += _leg_ops(*j, sx)
    for sx, *j in arms:
        ops += _arm_ops(*j, sx)
    b.apply_ops(ops)
    f.apply_ops(ops)
    for sx, hp, kn, hk, an in legs:
        _foot(f, hk, an, -6 if sx < 0 else 10)
    for W in (LOWER, UPPER):
        for sx in (-1, 1):
            _wing(f, sx, H, W, rng)
    _tail(f, P)
    dn = np.array([0, 0, -1.0])
    segs = [(P(0, 0.4, 16.2), P(0, 0.3, 23.0), 2.9, dn, lambda q: q[1] > -0.1 or q[1] > 0.55 * (2.6 - abs(q[0])) - 1.0 and abs(q[0]) > 2.5)]
    for sx, hp, kn, hk, an in legs:
        o = _n(kn - hp)
        segs += [(hp - o * 0.4, kn - o * 0.6, 1.9, o, lambda q, sx=sx: q[2] < H + 15.2 and q[0] * sx > 0.2), (kn + _n(hk - kn) * 0.8, hk, 1.2, _n(hk - kn), lambda q, hk=hk: q[2] > hk[2] + 0.5)]
    for sx, sh, el, wr in arms:
        segs += [(sh - (0, 0, 0.2), el - _n(el - sh) * 0.4, 1.35, _n(el - sh), lambda q, sx=sx: q[0] * sx > 3.2 or q[1] > 0.4), (el + _n(wr - el) * 0.5, wr - _n(wr - el) * 0.3, 0.95, _n(wr - el), lambda q: True)]
    _scales(f, b, segs, rng)
    _girdle(f, b, P)
    _hand(f, arms[0][3], (-0.05, -0.2, 1.0), (0.1, -1.0, -0.1), 1, s=0.98, curl=0.35)  # raised, palm out
    _hand(f, arms[1][3], (0.15, -0.45, -1.0), (-0.3, 0.9, -0.3), 1, s=0.98, curl=0.45)  # held down
    hc, s = P(0, -1.0, 26.6), 1.5
    HM = rot_matrix(5, 0, -10)
    _head(f, hc, HM, s, rng)
    for x, y, az, q in ((6.3, -7.0, 35, 1.05), (-7.6, 1.4, -120, 1.0), (5.9, 6.9, 160, 1.0)):
        _locust(f, x, y, az, q)
    if config.FDM:
        f.d = gaussian_filter(np.clip(f.d, -1.0, 1.0), 0.9) - 0.09  # round the knife edges a 0.4 mm nozzle cannot draw
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 2.5, R_top - 0.1, R - 0.05)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    f.fill_voids()
    HEAD_TOP = float(hc[2] + 1.55 * s - H)
    res = bevel_base(META["diam"])
    for q in _lighten(f.to_manifold()).decompose():
        if q.bounding_box()[2] < H - 0.05:
            res = res + q
        elif q.volume() > 0.05:
            print("loose piece", round(q.volume(), 2), [round(float(t), 1) for t in q.bounding_box()])
    return res


def measure_height(m):
    """Top of the skull above the base top (horns excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/pazuzu.py",
#  "items": [
#   {"id": "detail:pazuzu", "name": "Pazuzu", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.0, "preview": "dnd-minis/previews/detail/pazuzu.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["fiend"],
#     "environment": ["desert"],
#     "features": ["beard", "bulging eyes", "dog muzzle", "four wings", "gazelle horns", "locusts", "ruined wall", "scales", "scorpion tail", "talons"],
#     "gear": ["amulet tablet", "girdle"],
#     "origin": ["mesopotamian"],
#     "pose": ["standing on a ruined wall, right hand raised, left hand down, wings spread"],
#     "race": ["pazuzu"],
#     "role": ["king of the wind demons"],
#     "weapons": ["bite", "claws", "sting"]}}
#  ]}
# ///

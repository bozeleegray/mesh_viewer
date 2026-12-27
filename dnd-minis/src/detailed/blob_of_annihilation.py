"""Blob of Annihilation (#1106), 50 mm base (Gargantuan, at the library's usual reduced scale): a tide of slime that
carries the skull of a dead god, rolling through a town.

- Skull: horned brow, deep sockets, cracked vault, its jaw hanging open; slime closes over it from behind, runs down the
  forehead and pours out of the mouth into the slick.
- Halo: the god's broken sun disc, a notched ring with rays, stands out of the slime behind the skull.
- Hand: a bone hand reaches out of the flank and claws at the paving.
- Pseudopods: one has torn off the top of a watchtower and holds it up, one lashes behind.
- Town: a cottage half swallowed at the front, one townsman running from it, dissolved paving.

There is no SRD stat block. The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise3, OpList, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Blob of Annihilation", "diam": 50.0, "size": "L", "height": 40.0, "color": (112, 136, 104)}
TAGS = {"category": "monster", "race": "blob of annihilation", "creature_type": "ooze", "role": "world ender",
        "weapons": ["pseudopod", "acid"], "gear": ["broken halo"], "armor": "none",
        "features": ["dead god's skull", "horns", "sun-disc halo", "bone hand", "corrosive slime", "pseudopods", "torn-off tower",
                     "swallowed cottage", "fleeing townsman"],
        "pose": "rolling over a town, jaw hanging open, a torn-off tower held aloft"}
TOP = None
UP = np.array([0, 0, 1.0])


def _limb(pts, rs, n=6):
    Q = np.array(spline(pts, n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


def _slick(H, seed):
    """A solid sheet of slime with a lobed, rounded edge."""
    nz = Noise3(4.0, seed)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        a, r = np.arctan2(Y - 2.0, X), np.sqrt(X * X + (Y - 2.0) ** 2)
        edge = 18.6 + 1.3 * np.sin(3 * a + 0.4) + 1.1 * np.sin(5 * a + 1.4) + 0.7 * np.sin(9 * a + 0.3)
        q = np.clip(1 - r / edge, 0, 1)
        top = H + 0.4 + 2.4 * q ** 0.45 + 0.35 * nz(X, Y, Z * 0) * np.minimum(1, q * 5)
        return smax((Z - top) * 0.7, (r - edge) * 0.7, 0.7)
    return Func(fn, (-23.5, -23.5, H - 0.8), (23.5, 23.5, H + 4.4))


def _local(fn, c, M, e):
    """fn(u, v, w) in the frame M (columns) at c, inside a cube of half edge e."""
    def g(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        return fn(*(M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3)))
    return Func(g, np.asarray(c) - e, np.asarray(c) + e)


def _halo(c, M, seed):
    """Broken sun disc in the plane u, w: a ring with a bead moulding and rays, a bite out of the upper left."""
    nz = Noise3(1.5, seed)
    n = 16

    def fn(u, v, w):
        u, v, w = np.broadcast_arrays(u, v, w)
        r, a = np.hypot(u, w), np.arctan2(w, u)
        s = (a / (2 * math.pi) * n) % 1 - 0.5
        k = np.floor(a / (2 * math.pi) * n) % 2
        ramp = lambda x: np.clip(x / 0.3 + 0.5, 0, 1)  # noqa: E731  (relief with sloped flanks: a step meshes as a saw edge)
        e = np.abs(r - 13.0)
        ring = np.maximum(e - 1.6, np.abs(v) - config.fdm_pick(0.75, 0.9) - config.fdm_pick(0.35, 0.2) * ramp(e - 0.95) + config.fdm_pick(0.25, 0.15) * ramp(0.5 - e) * ramp((0.3 - np.abs(s)) * 5.1))
        ln = 3.0 + 1.8 * k
        q = np.clip((r - 14.0) / ln, 0, 1)
        ray = np.maximum(np.maximum(np.abs(s) * 2 * math.pi / n * r - 1.5 * (1 - q) - 0.42, r - 14.0 - ln), np.maximum(14.0 - r, np.abs(v) - config.fdm_pick(0.7, 0.85) + 0.12 * q))
        d = np.minimum(ring, ray)
        for ca, half in ((2.2, 0.27), (0.72, 0.06)):  # the bite, and a crack nearly through one side
            gap = (np.abs(a - ca) - half) * 13.0 + 0.8 * nz(u, v, w)
            if half < 0.1:
                gap = np.maximum(gap, 12.6 - r)
            d = smax(d, -gap, 0.1)
        return d * 0.75
    return _local(fn, c, M, 20.5)


def _tower(c, M):
    """Top of a round watchtower: parapet with merlons, corbels, coursed stone, windows, a ragged break below."""
    nz = Noise3(1.3, 77)

    def fn(u, v, w):
        u, v, w = np.broadcast_arrays(u, v, w)
        r, a = np.hypot(u, v), np.arctan2(v, u)
        row = np.floor(w / 1.15)
        joint = np.minimum(np.abs(w / 1.15 - row - 0.5) * -1 + 0.5, 0.5) * 1.15
        vert = np.abs(((a / (2 * math.pi) * 11 + 0.5 * (row % 2)) % 1) - 0.5)
        vert = (0.5 - vert) * 2 * math.pi / 11 * 3.4
        groove = 0.16 * np.clip(1 - np.minimum(joint, vert) / 0.17, 0, 1)
        shaft = np.maximum(r - 3.4 + groove, np.maximum(w - 5.4, -4.6 - w + 1.1 * nz(u, v, w * 0)))
        corb = np.maximum(r - 3.4 - 0.95 * np.clip((w - 3.4) / 1.2, 0, 1), np.maximum(3.4 - w, w - 5.6))
        corb = np.maximum(corb, np.where(w < 4.5, (np.abs(((a / (2 * math.pi) * 12) % 1) - 0.5) - 0.27) * 1.8, -9))
        mer = (np.abs(((a / (2 * math.pi) * 7) % 1) - 0.5) - 0.3) * 3.6
        par = np.maximum(np.maximum(r - 4.35, 3.15 - r), np.maximum(5.0 - w, np.maximum(w - 8.0, np.minimum(w - 6.5, mer))))
        d = np.minimum(np.minimum(shaft, corb), par)
        for k in range(3):  # arched windows
            b = 2 * math.pi * k / 3 - 1.75
            x, y = u * math.cos(b) + v * math.sin(b), -u * math.sin(b) + v * math.cos(b)
            win = np.maximum(np.where(w > 1.0, np.hypot(y, w - 1.0) - 0.62, np.maximum(np.abs(y) - 0.62, -1.1 - w)), 2.5 - x)
            d = np.maximum(d, -win)
        return d * 0.8
    return _local(fn, c, M, 9.6)


def _cottage(o, c, M):
    """Timber-framed cottage with a shingled roof, sinking at a tilt. Local x along the ridge, front at -y."""
    L = Local(c, M)
    ex, ey, hw, hr = 4.0, 3.1, 4.6, 4.0

    def body(u, v, w):
        gable = (w - hw) + np.abs(v) * hr / ey
        return np.maximum(np.maximum(np.abs(u) - ex, np.abs(v) - ey), np.maximum(gable * 0.62, -2.5 - w))

    def roof(u, v, w):
        n = hr / (ey + 0.7)
        t = (w - hw - hr - 0.35 + np.abs(v) * n) / math.sqrt(1 + n * n)
        s = np.abs(v) / 0.95
        t = t + config.fdm_pick(0.32, 0.2) * (1 - s % 1) + config.fdm_pick(0.12, 0.0) * (np.abs(((u / 0.95 + 0.5 * (np.floor(s) % 2)) % 1) - 0.5) > 0.4)
        return np.maximum(np.maximum(t, -t - 1.15), np.maximum(np.abs(u) - ex - 0.6, np.abs(v) - ey - 0.75)) * 0.8
    o.add(_local(body, c, M, 11), 0.0)
    o.add(_local(roof, c, M, 11), 0.0)
    r = 0.33
    for x in (-ex, -1.2, 1.3, ex):
        o.add(L.box((x, -ey, 1.2), (r, r, 3.4), 0.05), 0.0)
    for z in (0.1, 2.5, hw - 0.2):
        o.add(L.box((0 if z > 2 else 2.4, -ey, z), (ex if z > 2 else 1.5, r, r * 0.9), 0.05), 0.0)
    for sx in (-1, 1):  # gable ends
        o.add(L.box((sx * ex, 0, hw - 0.2), (r, ey, r), 0.05), 0.0)
        o.add(L.box((sx * ex, 0, 3.5), (r, r, 4.4), 0.05), 0.0)
        o.sub(L.box((sx * ex, -1.6, 2.6), (0.5, 0.7, 0.8), 0.05), 0.0)
    o.sub(L.box((0.05, -ey, 1.2), (0.85, 0.5, 2.3), 0.1), 0.0)  # door
    o.sub(L.box((2.65, -ey, 3.4), (0.75, 0.5, 0.55), 0.05), 0.0)
    o.sub(L.box((-2.6, -ey, 3.4), (0.75, 0.5, 0.55), 0.05), 0.0)
    o.add(L.box((2.4, 1.0, 8.2), (0.8, 0.8, 2.6), 0.1), 0.0)
    o.add(L.box((2.4, 1.0, 10.4), (1.05, 1.05, 0.35), 0.1), 0.0)
    o.sub(L.box((2.4, 1.0, 11.0), (0.45, 0.45, 0.6), 0.05), 0.0)


def _runner(o, g, yaw):
    """Townsman, 5.5 mm, running with both arms thrown up."""
    fp = config.fdm_pick
    L = Local(g, rot_matrix(0, 0, yaw))
    r = fp(0.45, 0.58)
    o.add(L.cone((0, 0, 2.5), (0, -0.55, 4.0), 0.62, 0.8), 0.0)
    o.add(L.sphere((0, -0.8, 5.35), 0.78), 0.1)
    for a, b, c in (((0.35, 0, 2.5), (0.5, -1.2, 1.7), (0.5, -1.1, 0.2)), ((-0.35, 0, 2.5), (-0.45, 0.4, 1.3), (-0.45, 1.6, 0.6)),
                    ((0.75, -0.5, 4.1), (1.6, -0.6, 4.6), (1.75, -0.8, 6.0)), ((-0.75, -0.5, 4.1), (-1.6, -0.6, 4.6), (-1.85, -0.5, 5.9))):
        o.add(L.cone(a, b, r), 0.12)
        o.add(L.cone(b, c, r), 0.08)
    o.add(L.cone((0, 0.1, 2.9), (0, 0.5, 1.8), 0.75, 1.0), 0.1)  # tunic skirt
    o.add(L.ell((-0.45, 1.6, 0.3), (0.5, 0.6, 0.6)), 0.1)


def _bone_hand(o, W, f, u):
    """Colossal bone hand from the wrist W, palm along f, back of the hand along u, fingertips on the ground."""
    f = _n(np.asarray(f, float))
    u = _n(np.asarray(u, float) - f * (f @ np.asarray(u, float)))
    s = np.cross(f, u)
    for a, b in ((-0.7, 0), (0.7, 0), (0, 0.9), (-0.9, 1.0), (0.95, 1.0)):  # carpals
        o.add(Ellipsoid(W + s * a + f * b, (0.95, 0.8, 0.95)), 0.15)
    H = o.H
    for i, x in enumerate((-1.95, -0.65, 0.65, 1.95)):
        k = W + f * (4.6 - 0.25 * abs(i - 1.4)) + s * x * 1.12 + u * 0.4
        d = _n(f + s * x * 0.17)
        m = k + d * (2.9 - 0.3 * abs(i - 1.4)) + u * 0.7
        t = m + d * 2.0 - u * 1.7
        e = np.array([t[0] + d[0] * 0.5, t[1] + d[1] * 0.5, H + 0.15])
        for a, b, ra in ((W + f * 1.0 + s * x * 0.6, k, 0.6), (k, m, 0.56), (m, t, 0.52)):
            o.add(Tube([a, a * 0.7 + b * 0.3, a * 0.3 + b * 0.7, b], [ra * 1.2, ra * 0.88, ra * 0.88, ra * 1.25]), 0.08)
            o.add(Sphere(b, ra * 1.42), 0.12)
        o.add(Cone(t, e, 0.58, 0.45), 0.08)
    k = W + f * 1.6 - s * 2.6
    t = k + f * 2.2 - s * 1.0
    o.add(Tube([W - s * 0.8 + f * 0.4, k], [0.7, 0.62]), 0.1)
    o.add(Sphere(k, 0.85), 0.12)
    o.add(Tube([k, t], [0.6, 0.6]), 0.08)
    o.add(Sphere(t, 0.78), 0.1)
    o.add(Cone(t, np.array([t[0], t[1], H + 0.15]) + f * 0.7, 0.58, 0.46), 0.08)


JAW = 24.0


def _jaw(q):
    """A point of the closed mandible, turned down JAW degrees about the jaw joints (skull units)."""
    c, s_ = math.cos(math.radians(JAW)), math.sin(math.radians(JAW))
    h = np.array([0.0, -0.05, -1.1])
    return h + np.array([[1, 0, 0], [0, c, -s_], [0, s_, c]]) @ (np.asarray(q, float) - h)


def _skull(c, R, s, seed):
    """The god's skull, facing local -Y, cranium half width 1.85 units. Built for this size: `undead.skull_ops` is
    proportioned for a 4 mm skull, with a jaw at the minimum feature size."""
    ops, L = [], Local(c, R, s)
    A = lambda p, k: ops.append(("add", p, k * s))  # noqa: E731
    S = lambda p, k: ops.append(("sub", p, k * s))  # noqa: E731
    A(L.ell((0, 0.3, 0.3), (1.85, 2.2, 1.9)), 0.0)
    A(L.ell((0, -1.1, 0.55), (1.55, 1.1, 1.3)), 0.12)
    A(L.ell((0, -1.45, -1.35), (0.98, 0.98, 0.72)), 0.1)  # maxilla
    for sx in (-1, 1):
        A(L.cone((sx * 0.98, -1.9, -1.12), (sx * 1.62, -1.2, -0.82), 0.3, 0.27), 0.12)  # cheekbone and arch
        A(L.cone((sx * 1.4, -1.5, -0.9), (sx * 1.5, -1.5, 0.25), 0.27, 0.24), 0.12)  # outer rim of the socket
        A(L.cone((sx * 1.62, -1.2, -0.82), (sx * 1.85, 0.1, -0.6), 0.22, 0.2), 0.04)
        S(L.ell((sx * 1.95, -0.7, -0.15), (0.35, 0.75, 0.6)), 0.08)  # temple
        S(L.ell((sx * 0.82, -2.15, -0.5), (0.56, 1.0, 0.5), rot_matrix(0, sx * 16, 0)), 0.03)  # socket
        S(L.ell((sx * 0.95, -2.3, -1.42), (0.22, 0.32, 0.2)), 0.08)  # under the cheekbone
        A(L.cone((sx * 0.2, -2.12, -0.02), (sx * 1.42, -1.66, 0.34), 0.25, 0.22), 0.1)  # scowling brow
    A(L.cone((0, -2.05, -0.05), (0, -2.3, -0.58), 0.22, 0.15), 0.06)  # nasal bones
    w = config.fdm_pick(0.0, 0.055)  # the FDM build grows the bone
    for sx in (-1, 1):  # nasal aperture: a tall inverted heart
        S(L.cone((sx * 0.05, -2.55, -0.82), (sx * 0.19, -2.5, -1.2), 0.12 + w, 0.17 + w), 0.015)
        S(L.cone((sx * 0.05, -2.2, -0.9), (sx * 0.17, -2.2, -1.2), 0.1 + w, 0.15 + w), 0.015)
    # mandible: a deep plate, two stacked tubes
    half = [(1.6, 0.0, -1.0), (1.56, -0.2, -1.7), (1.46, -0.45, -2.4), (1.12, -1.35, -2.72), (0.62, -2.05, -2.8), (0, -2.32, -2.82)]
    U = half + [(-x, y, z) for x, y, z in half[-2::-1]]
    rr = [0.2, 0.25, 0.3, 0.27, 0.28, 0.34]
    A(_limb([L.p(_jaw(q)) for q in U], [r * s for r in rr + rr[-2::-1]], 4), 0.05)
    U2 = [(x * 0.96, y + 0.04, z + 0.3) for x, y, z in U[3:-3]]
    A(_limb([L.p(_jaw(q)) for q in U2], [0.2 * s] * len(U2), 4), 0.05)
    for i in range(8):  # teeth
        a = math.radians(-70 + i * 20)
        eye = i in (2, 5)
        q = np.array([0.86 * math.sin(a), -1.55 - 0.8 * math.cos(a), -1.82])
        A(L.cone(q, q + (0, -0.03, -(0.6 if eye else 0.36)), 0.175, 0.09 if eye else 0.135), 0.015)
        q = np.array([0.88 * math.sin(a), -1.42 - 0.84 * math.cos(a), -2.4])
        A(L.cone(_jaw(q), _jaw(q + (0, 0, 0.5 if eye else 0.32)), 0.17, 0.09 if eye else 0.13), 0.015)
    for sx in (-1, 1):
        horn = [(1.3, -0.75, 1.2), (2.2, -0.95, 1.75), (2.75, -1.5, 2.6), (2.5, -2.0, 3.6)]
        Q = np.array(spline([L.p((sx * x, y, z)) for x, y, z in horn], 14))
        t = np.linspace(0, 1, len(Q))
        if sx < 0:  # the right one is snapped off
            Q, t = Q[:24], t[:24]
        r = s * (0.44 * (1 - t) ** 0.8 + 0.11) * (1 + 0.06 * np.sin(t * 60))
        A(Tube(Q, r.tolist()), 0.06)
        if sx < 0:
            S(Sphere(Q[-1] + _n(Q[-1] - Q[-3]) * r[-1] * 0.9, r[-1] * 0.95), 0.02)
    rng = np.random.default_rng(seed)
    for st, d in (((0.5, 0.9), (0.25, -1)), ((-0.7, 1.3), (-0.5, -0.8))):  # cracks over the forehead
        q, pts = np.array(st, float), []
        for _ in range(6):
            pts.append(q.copy())
            q = q + _n(np.array(d, float) + rng.normal(0, 0.75, 2)) * 0.3
        P = []
        for x, z in pts:
            y = -1.12 - 1.1 * math.sqrt(max(0.05, 1 - (x / 1.55) ** 2 - ((z - 0.55) / 1.3) ** 2))
            P.append(L.p((x, y, z)))
        S(Tube(P, np.linspace(0.42, 0.22, len(P)).tolist()), 0.01)
    return ops, L


def build(seed=1106):
    global TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    sc, sR, ss = P(0, -3.4, 20.0), rot_matrix(-6, 5, 8), 4.0
    skull, L = _skull(sc, sR, ss, seed)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 36.0), config.vox(config.fdm_pick(0.165, 0.175)))
    # ---- slime: slick, mound and the wave that carries the skull
    ops = [("add", _slick(H, seed), 0.0),
           ("add", Ellipsoid(P(0, 5.0, 3.0), (15.5, 13.0, 8.5)), 3.0),
           ("add", Ellipsoid(P(0.5, 6.0, 11.0), (12.0, 9.5, 11.0)), 3.0),
           ("add", Ellipsoid(P(0, 5.4, 20.5), (9.4, 7.8, 8.6)), 3.0),
           ("add", Ellipsoid(P(-9.5, 9.0, 7.5), (6.0, 6.0, 7.0)), 2.5),
           ("add", Ellipsoid(P(9.6, 7.5, 8.5), (6.0, 6.5, 7.0)), 2.5)]
    # collar of slime climbing round the cheeks
    for sx in (-1, 1):
        ops.append(("add", _limb([P(sx * 9, 0, 6), P(sx * 9.8, -2.2, 12), P(sx * 8.9, -1.6, 18), P(sx * 7.6, 0.8, 25)], [4.6, 3.0, 2.3, 2.6]), 2.2))
    # pseudopods
    ops += [("add", _limb([P(-10, 5, 9), P(-15.6, 3.4, 13), P(-18.0, 0.0, 18.5), P(-16.6, -2.4, 23.5)], [4.6, 3.1, 2.4, 2.3]), 2.2),
            ("add", _limb([P(9, 11, 11), P(13.6, 13.0, 16), P(15.6, 12.0, 21.5), P(13.6, 9.6, 25.6), P(10.8, 9.6, 25.4)], [4.2, 2.8, 2.0, 1.5, 1.2]), 2.2),
            ("add", _limb([P(8, 1, 6), P(12.5, -3.5, 7.0), P(11.7, -7.0, 4.2)], [4.4, 3.3, 2.5]), 2.0)]
    f.apply_ops(ops)
    n1, n2, wp = Noise3(1.0, seed + 1, n=64), Noise3(1.0, seed + 2, n=64), Noise3(7.0, seed + 3)
    band = np.nonzero(np.abs(f.d) < 1.2)
    X, Y, Z = (f.lo + f.h * np.stack(band, 1).astype(np.float32)).T
    w = wp(X, Y, Z)
    r1 = 0.5 - np.abs(n1((X + 1.6 * w) / 2.6, (Y + 1.6 * w) / 2.6, Z / 11.0))
    r2 = 0.5 - np.abs(n2((X + w) / 1.2, (Y + w) / 1.2, Z / 6.0))
    f.d[band] -= (np.clip((Z - H - 1.0) / 2.5, 0.1, 1) * (0.95 * (r1 - 0.28) + 0.3 * (r2 - 0.28))).astype(np.float32)
    # ---- over the skull: runs down the forehead, the flood from the mouth, drips
    o = OpList()
    # a sheet over the vault, torn into runs of different lengths
    o.add(Ellipsoid(L.p((0, 1.0, 0.75)), (7.9, 7.6, 7.2), sR), 2.0)
    for x, ys, zs, w0 in ((-1.25, (-0.3, -1.05, -1.4), (1.6, 1.2, 0.85), 1.5), (-0.62, (-0.4, -1.6, -2.02), (2.0, 1.35, 0.35), 1.6),
                          (0.02, (-0.4, -1.45, -1.72), (2.05, 1.55, 1.2), 1.7), (0.55, (-0.4, -1.55, -1.92), (2.0, 1.45, 0.75), 1.4),
                          (1.2, (-0.3, -0.95, -1.3), (1.65, 1.35, 1.05), 1.5)):
        q = [L.p((x * 0.9, 0.7, 2.0))] + [L.p((x, y, z)) for y, z in zip(ys, zs)]
        o.add(_limb(q, [2.4, w0, w0 * 0.62, w0 * 0.55]), 1.5)
        o.add(Ellipsoid(q[-1], (w0 * 0.62, w0 * 0.62, w0 * 0.85)), 0.5)
    lip = L.p(_jaw((0.1, -2.2, -2.25)))
    o.add(_limb([L.p((0, 0.6, -1.9)), L.p(_jaw((0, -1.2, -2.2))), lip, lip + (0.2, -2.0, -1.2), lip + (0.3, -2.9, -4.2), P(0.6, -14.6, 0.4)],
                [2.6, 2.3, 1.45, 1.3, 1.5, 3.0]), 0.6)
    for sx in (-1, 1):
        q = L.p(_jaw((sx * 0.75, -1.9, -2.5)))
        o.add(_limb([q + (0, 1.0, 0.6), q + (0, -1.1, 0.2), q + (0, -1.5, -2.2), np.array([q[0], q[1] - 1.6, H + 2.0])], [1.0, 0.8, 0.62, 1.1]), 0.6)
        up, dn = L.p((sx * 0.55, -1.75, -1.75)), L.p(_jaw((sx * 0.6, -1.5, -2.5)))  # strings across the mouth
        o.add(_limb([up + (0, 1.0, 0.8), (up + dn) / 2, dn], [1.2, 0.55, 0.9]), 0.5)
    o.add(Ellipsoid(P(0.6, -14.8, 0.4), (5.6, 4.6, 1.8)), 1.2)
    o.add(Ellipsoid(P(0, -9.5, 1.5), (7.5, 7.0, 3.6)), 2.0)
    for x, y, z, ln in ((-16.4, 1.6, 13.5, 4.2), (-18.4, -0.8, 17.6, 4.6), (15.8, 11.6, 20.5, 4.6), (12.4, 9.4, 24.8, 4.4), (14.6, 13.0, 16.2, 3.4)):
        q = P(x, y, z)
        o.add(_limb([q, q - UP * ln * 0.45, q - UP * ln * 0.8], [1.3, 0.66, 0.6]), 0.8)
        o.add(Ellipsoid(q - UP * ln * 0.95, (0.9, 0.9, 1.2)), 0.4)
    f.apply_ops(o.ops)
    rng = np.random.default_rng(seed)
    for i in range(60):  # blisters and burst craters, clear of the skull
        a = rng.uniform(-0.35, math.pi + 0.35)
        d = _n(np.array([math.cos(a), math.sin(a), rng.uniform(-0.3, 0.6)]))
        tp = f.surface_point(P(0, 5.0, 10.0), d, t_max=17.0)
        if tp is None or tp[2] < H + 1.8:
            continue
        r = rng.uniform(0.5, 1.4)
        if i % 5 == 0:
            r = max(r, 1.0)
            f.add(Torus(tp - d * 0.1, d, r, 0.48), k=0.5)
            f.sub(Ellipsoid(tp + d * 0.3, (r * 0.75,) * 3), k=0.25)
        else:
            f.add(Sphere(tp - d * r * 0.35, r), k=0.4)
    # ---- bone, stone and timber
    g = Field((-R_top, -R_top, H - 0.4), (R_top, R_top, H + 43.0), config.vox(config.fdm_pick(0.15, 0.16)))
    g.apply_ops(skull)
    HM = rot_matrix(-8, 8, 6)
    o = OpList()
    o.H = H
    hc = P(0, 4.6, 22.5)
    o.add(_halo(hc, HM, seed + 5), 0.0)
    tc = P(-15.4, -3.0, 27.0)
    o.add(_tower(tc, rot_matrix(14, 13, 20)), 0.0)
    _bone_hand(o, P(11.6, -8.4, 3.7), (0.12, -1.0, -0.1), (0, 0, 1))
    _cottage(o, P(-13.2, -11.6, 0.2), rot_matrix(-3, 9, -24))
    _runner(o, P(-4.6, -20.6, 0.2), 62)
    g.apply_ops(o.ops)
    if config.FDM:
        g.d -= 0.17
    # ---- slime taking hold of them
    o = OpList()
    T = Local(tc, rot_matrix(14, 13, 20))
    o.add(_limb([T.p((4.0 * math.cos(a), 4.0 * math.sin(a), -2.7 + 0.42 * a)) for a in np.linspace(0.4, 6.0, 11)], [2.0, 1.7, 1.5, 1.2, 0.8]), 0.4)
    o.add(Ellipsoid(T.p((0, 0, -4.0)), (3.3, 3.3, 2.4)), 1.0)
    o.add(_limb([P(-9, -2, 5), P(-10.6, -7.0, 7.6), P(-11.4, -9.8, 9.2), P(-12.4, -12.4, 7.2), P(-13.0, -14.2, 5.8)], [4.2, 3.0, 1.9, 1.3, 1.0]), 1.0)
    o.add(_limb([P(-13, -2, 2), P(-17.2, -7.0, 4.6), P(-18.2, -9.8, 4.0), P(-18.6, -12.4, 1.2)], [3.6, 2.2, 1.5, 1.3]), 1.0)
    o.add(Ellipsoid(P(-13.4, -8.6, 0.8), (7.2, 5.4, 2.4)), 1.2)
    f.apply_ops(o.ops)
    for q in (f, g):
        X, Y, Zg = q.grid()
        q.d = np.maximum(q.d, np.maximum((H - 0.5) - np.broadcast_to(Zg, q.d.shape), np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2) - 1.0 * np.clip((Zg - H - 1.0) / 3.0, 0, 1))).astype(np.float32)
        q.d[q.d == 0] = 1e-4
    print("voids filled", f.fill_voids(), g.fill_voids())
    zz = np.nonzero((g.d < 0).any(axis=(0, 1)))[0]
    TOP = float(g.lo[2] + g.h * zz[-1] - H)
    base, _ = textured_base(D, "cobblestone", seed=seed)
    pits = Field((-R_top, -R_top, H - 0.35), (R_top, R_top, H + 1.2), config.vox(0.16))
    for x, y, a, s in ((6.5, -20.6, 20, 1.0), (20.6, -7.0, 70, 1.0), (19.0, 11.5, 40, 1.0), (-20.8, 6.0, 80, 0.9)):
        pits.add(Ellipsoid(P(x, y, 0.45), np.array([1.9, 1.3, 0.75]) * s, rot_matrix(0, 0, a)), k=0.3)
        for j in range(3):
            pits.add(Ellipsoid(P(x + 1.6 * math.cos(a + 2 * j), y + 1.6 * math.sin(a + 2 * j), 0.45), np.array([0.8, 0.7, 0.6]) * s), k=0.3)
    m = (base - pits.to_manifold()) + f.to_manifold() + g.to_manifold()
    parts = sorted(m.decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only crumbs may be dropped
        print("piece", round(q.volume(), 3), [round(b, 1) for b in q.bounding_box()])
        if q.volume() > 0.05 and config.QUALITY == "print":
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3")
    return parts[0]


def measure_height(m):
    """Top of the halo above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/blob_of_annihilation.py",
#  "items": [
#   {"id": "detail:blob_of_annihilation", "name": "Blob of Annihilation", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 40.0, "preview": "dnd-minis/previews/detail/blob_of_annihilation.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["ooze"],
#     "environment": ["ruins", "urban"],
#     "features": ["bone hand", "corrosive slime", "dead god's skull", "fleeing townsman", "horns", "pseudopods", "sun-disc halo", "swallowed cottage", "torn-off tower"],
#     "gear": ["broken halo"],
#     "pose": ["rolling over a town, jaw hanging open, a torn-off tower held aloft"],
#     "race": ["blob of annihilation"],
#     "role": ["world ender"],
#     "weapons": ["acid", "pseudopod"]}}
#  ]}
# ///

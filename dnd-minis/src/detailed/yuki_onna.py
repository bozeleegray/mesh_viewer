"""Yuki-onna, Medium, 25 mm base: the snow woman of Japanese folklore, a pale spirit who appears to
travellers lost in a blizzard and breathes on them a frost that freezes them where they stand. She
stoops here over a man who sat down in the snow to rest, and blows her breath to him off her open palm.

Detail pass (modelled from scratch; she was a stock human body in a plain tube of a robe):
- Pose: gliding, leaning over her victim, the whole figure one curve from the train of the robe to the brow.
- Face: young, smooth and still, with lowered lids and pursed lips.
- Robe: a burial kimono, closed right over left as for the dead, with folds sweeping back into a train and
  snow crystals worked into the cloth; wide sash with cord and knot; long furisode sleeves, open at the wrist.
  There are no feet: the hem goes to pieces in whirling snow.
- Hair: centre parting, a lock before each shoulder, the rest streaming off down the wind to her left.
- Breath: strands of frost twisting down round one another from her lips over her fingers to the
  man's hat, with six-armed snow crystals riding on it.
- Traveller: huddled in a straw cape (mino) under a snow-laden straw hat (kasa) hung with icicles, his staff
  frozen in beside him.
- Base: wind-carved drifts, and a snow-viewing lantern (yukimi-doro) with three legs under a cap of snow.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. All heights are above the base top.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Sphere, frame, rot_matrix, smax
from detailed.canine import _n, _smoothstep
from detailed.loft import Loft, no_specks
from detailed.rusalka import _hand, _limb, _sleeve

META = {"name": "Yuki-onna", "diam": 25.0, "size": "M", "height": 24.0, "color": (214, 222, 232)}
TAGS = {"category": "monster", "race": "yuki-onna", "creature_type": "fey", "role": "spirit",
        "weapons": ["frost breath"], "gear": ["kimono", "obi"], "armor": "none",
        "features": ["long hair", "frost breath", "ice crystals", "snowdrift", "frozen traveller", "stone lantern"],
        "pose": "gliding, stooping over a frozen traveller, blowing frost off her palm"}
HEAD_TOP = None
A = np.array


def _pc(*kv):
    return PchipInterpolator(*zip(*kv))


# ------------------------------------------------------------------ robe
_RX = _pc((0, 4.5), (1.5, 3.95), (4, 3.15), (7, 2.75), (9.6, 2.65), (12.6, 1.95), (15, 2.2), (16.6, 2.15), (17.6, 1.35), (19, 0.9))
_RYF = _pc((0, 3.3), (1.5, 2.9), (4, 2.4), (7, 2.1), (9.6, 1.95), (12.6, 1.55), (15, 1.75), (16.6, 1.35), (17.6, 1.05), (19, 0.9))
_RYB = _pc((0, 6.1), (1.5, 4.7), (4, 3.2), (7, 2.4), (9.6, 2.2), (12.6, 1.5), (15, 1.6), (16.6, 1.4), (17.6, 1.1), (19, 0.9))
_CX = _pc((0, 2.3), (4, 1.95), (9, 1.6), (13, 0.95), (16.6, 0.4), (19, 0.0))
_CY = _pc((0, 3.1), (4, 3.0), (9, 2.6), (13, 1.55), (16.6, 0.45), (19, -0.4))


def _rad(a, z):
    ry = np.where(np.cos(a) > 0, _RYF(z), _RYB(z))
    return 1 / np.sqrt((np.sin(a) / _RX(z)) ** 2 + (np.cos(a) / ry) ** 2)


def _edge(z):
    """Azimuth of the front edge of the outer panel (0 = front, positive toward her left): from the neck across
    the breast to her left hip, then down."""
    return np.interp(z, (0, 6, 11, 14.2, 17.6), (0.95, 0.72, 0.62, 0.42, -0.75))


def _folds(a, z):
    """Relief of the cloth at azimuth a and height z: folds that swing backward as they fall."""
    g = np.clip((10.8 - z) / 10.0, 0, 1)
    aw = a + 0.42 * g * np.sin(a) + 0.12 * np.sin(2 * a + 1.3) + 0.07 * np.sin(5 * a + 0.35 * z)
    main = 1.0 - np.sqrt(np.sin(4.5 * aw + 0.5) ** 2 + config.fdm_pick(0.05, 0.12))
    out = config.fdm_pick(1.15, 0.9) * g ** 1.15 * (main - 0.35)
    out = out + config.fdm_pick(0.07, 0.02) * g * np.cos(17 * aw + 1.5 * np.sin(0.5 * z))
    b = np.clip((z - 14.2) / 1.0, 0, 1) * np.clip((17.4 - z) / 1.0, 0, 1)
    return out + 0.1 * b * np.sin(6 * a + 1.8 * z)


def _panel(a, z):
    """Outer panel lying on the inner one."""
    return config.fdm_pick(0.26, 0.4) * _smoothstep(0.05, -0.02, (a - _edge(z)) * 0.9) * (a > -2.6) * _smoothstep(-2.6, -1.2, a)


def surf(a, z, lift=0.0, folds=1.0):
    r = float(_rad(a, z)) + folds * float(_folds(np.float64(a), np.float64(z))) + lift
    return A([float(_CX(z)) + r * math.sin(a), float(_CY(z)) - r * math.cos(a), z])


def _flake(u, v, R):
    """Distance-like pattern of a six-armed snow crystal of radius R in the plane."""
    r, t = np.hypot(u, v), np.arctan2(v, u)
    t = np.abs((t + math.pi / 6) % (math.pi / 3) - math.pi / 6)
    x, y = r * np.cos(t), r * np.sin(t)
    d = np.hypot(np.maximum(x - R, 0), y)
    for q, ln in ((0.52, 0.36),):  # side barbs
        px, py = x - q * R, y
        w = np.clip(px * 0.5 + py * 0.866, 0, ln * R)
        d = np.minimum(d, np.hypot(px - 0.5 * w, py - 0.866 * w))
    return d


# snow crystals in the cloth: azimuth, height, radius
MOTIFS = ((-0.3, 7.9, 1.25), (-1.3, 5.4, 1.4), (1.6, 4.6, 1.5), (2.55, 5.6, 1.45), (-2.2, 4.0, 1.5))


def _robe():
    def fn(X, Y, Z):
        zz = np.clip(Z, 0, 19)
        dx, dy = X - _CX(zz), Y - _CY(zz)
        a, r = np.arctan2(dx, -dy), np.hypot(dx, dy)
        rad = _rad(a, zz)
        d = r - rad - _folds(a, zz) - _panel(a, zz)
        hem = 0.13 * np.exp(-((a - _edge(zz) + 0.13) * rad / 0.1) ** 2) * (zz < 11.5)  # stitched edge
        if not config.FDM:
            for a0, z0, R in MOTIFS:
                q = _flake((a - a0) * rad, Z - z0, R)
                hem = np.maximum(hem, 0.24 * _smoothstep(0.26, 0.06, q))
        return smax((d + hem) * 0.72, Z - 18.4, 0.2)
    return Func(fn, (-4.6, -3.4, -0.7), (8.4, 11.2, 18.6))


def _robe_trim(f):
    pick = config.fdm_pick
    # collar: a flat band from the nape down both sides, right over left
    for s, lift in ((1, 0.12), (-1, 0.3)):
        rows = []
        for t in np.linspace(0, 1, 9):
            z = 17.75 - 3.6 * t ** 1.15
            a = s * (2.7 * (1 - t) ** 1.7 + 0.12) - s * 0.66 * t ** 1.5
            p = surf(a, z, lift, 0)
            rows.append((*p, pick(0.3, 0.5), pick(0.55, 0.62), pick(0.55, 0.62)))
        f.add(Loft(rows, (0.1, 0.35, 1.0), n=26, blade=True), k=0.04)
    # sash with its cord, knotted in front
    zs = lambda a: 12.75 - 0.35 * math.cos(a) + 0.12 * math.sin(a)  # noqa: E731
    ring = lambda o, lift, r: _limb([surf(a, zs(a) + o, lift, 0) for a in np.linspace(0, 2 * math.pi, 41)], [r] * 41, 2)  # noqa: E731

    def sash(X, Y, Z):
        zz = np.clip(Z, 0, 19)
        dx, dy = X - _CX(zz), Y - _CY(zz)
        a, r = np.arctan2(dx, -dy), np.hypot(dx, dy)
        o = Z - (12.75 - 0.35 * np.cos(a) + 0.12 * np.sin(a))
        rad = _rad(a, zz)
        wv = 0.0 if config.FDM else 0.06 * np.sin(rad * a * 4.6 + 3 * o) * np.sin(rad * a * 4.6 - 3 * o)
        return smax((r - rad - 0.62 + wv) * 0.8, np.abs(o) - 1.35, 0.2)
    f.add(Func(sash, (-2.6, -2.0, 10.8), (4.4, 5.2, 14.8)), k=0.05)
    for o in (-0.2, 0.22):
        f.add(ring(o, 0.68, pick(0.27, 0.4)), k=0.03)
    kn = surf(0.1, zs(0.1), 0.95, 0)
    f.add(Ellipsoid(kn, (0.6, 0.45, 0.5)), k=0.06)
    for s, z1, w in ((-1, 7.6, 0.25), (1, 8.4, 0.3)):  # cord ends with tassels, blown a little to her left
        P = [kn] + [surf(0.1 + (s * 0.16 + w) * t, zs(0.1) + (z1 - zs(0.1)) * t, 0.5 + 0.15 * (1 - t), 0.9) for t in (0.25, 0.5, 0.75, 1.0)]
        f.add(_limb(P, [pick(0.32, 0.5)] * 5), k=0.05)
        f.add(Cone(P[-1], P[-1] + (0.12, 0, -1.0), pick(0.38, 0.5), pick(0.52, 0.6)), k=0.05)
    # bow at the back
    c = surf(math.pi, 12.9, 0.75, 0)
    for s in (-1, 1):
        f.add(Ellipsoid(c + (s * 1.15, 0.15, 0.25), (1.25, 0.55, 0.85), rot_matrix(0, s * -14, 0)), k=0.12)
        f.sub(_limb([c + (s * 0.6, 0.8, 0.2), c + (s * 1.9, 0.75, 0.5)], [0.12, 0.16]), k=0.08)
        f.add(Loft([(*(c + (s * 0.3, 0.1, -0.2)), 0.4, 0.5, 0.5), (*(surf(math.pi - s * 0.25, 10.6, 0.5, 0)), 0.42, 0.75, 0.75), (*surf(math.pi - s * 0.34, 8.4, 0.45, 0.8), 0.4, 0.85, 0.85)], (1.0, 0, 0), n=10, blade=True), k=0.08)
    f.add(Ellipsoid(c + (0, 0.3, 0.2), (0.5, 0.5, 0.62)), k=0.06)


# ------------------------------------------------------------------ head
HC, HR = A([-0.75, -1.6, 20.9]), rot_matrix(0, 0, -24) @ rot_matrix(15, 5, 0)


def _face(L):
    pick = config.fdm_pick
    ops = [("add", L.ell((0, 0.3, 0.45), (1.5, 1.75, 1.6)), 0.0),
           ("add", L.ell((0, -0.42, -0.5), (1.22, 1.2, 1.45)), 0.4),
           ("add", L.sphere((0, -1.05, -1.72), 0.4), 0.5)]
    for s in (-1, 1):
        ops += [("add", L.ell((s * 0.72, -1.02, -0.6), (0.46, 0.4, 0.42)), 0.35),  # soft cheek
                ("sub", L.ell((s * 0.58, -1.75, 0.02), (0.44, 0.4, 0.27)), 0.16)]
    ops += [("add", L.cone((0, -1.46, 0.22), (0, -1.78, -0.5), 0.15, 0.2), 0.16),
            ("add", L.ell((0, -1.64, -0.58), (0.29, 0.22, 0.13)), 0.1)]
    for s in (-1, 1):
        ops += [("add", L.sphere((s * 0.57, -1.17, -0.02), 0.36), 0.03),
                # lowered lid: a smooth dome closed by a lash line that turns up at the outer end
                ("sub", _limb([L.p((s * 0.24, -1.62, -0.08)), L.p((s * 0.56, -1.62, -0.2)), L.p((s * 0.98, -1.34, -0.02))], [pick(0.09, 0.12)] * 3, 4), 0.03),
                ("add", _limb([L.p((s * 0.24, -1.5, 0.2)), L.p((s * 0.58, -1.52, 0.27)), L.p((s * 1.0, -1.24, 0.14))], [0.09, 0.12, 0.09], 4), 0.1),
                ("add", _limb([L.p((s * 0.3, -1.42, 0.66)), L.p((s * 0.6, -1.36, 0.76)), L.p((s * 0.9, -1.16, 0.7))], [0.1, 0.12, 0.08], 4), 0.2)]
    # pursed lips, blowing
    ops += [("add", L.ell((0, -1.5, -1.13), (0.36, 0.32, 0.27)), 0.12),
            ("sub", L.ell((0, -1.86, -1.13), (0.15, 0.2, pick(0.1, 0.12))), 0.05)]
    return ops


def _hair(f, L, rng):
    pick = config.fdm_pick
    # cap with a centre parting and combed strands
    def cap(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - L.c[0], Y - L.c[1], Z - L.c[2])
        x, y, z = (X * L.R[0, i] + Y * L.R[1, i] + Z * L.R[2, i] for i in range(3))
        k = np.sqrt((x / 1.85) ** 2 + ((y - 0.45) / 2.1) ** 2 + ((z - 0.5) / 1.95) ** 2)
        d = (k - 1) * 1.85
        ang = np.arctan2(np.abs(x), z - 0.2)
        d = d - pick(0.06, 0.02) * np.cos(6.0 * (y + 0.5 * ang)) * np.clip(ang * 1.5, 0, 1)
        d = d + pick(0.22, 0.25) * np.exp(-(x / 0.16) ** 2) * (z > 0.3)
        # hairline: open in front of the face
        face = np.sqrt((x / 1.4) ** 2 + ((z + 0.36) / 1.86) ** 2) - 1
        return smax(d, -np.maximum(face * 1.3, y + 0.35), 0.12) * 0.8
    f.add(Func(cap, L.c - 3.0, L.c + 3.0), k=0.03)
    # locks before the ears, one down each breast
    for s in (-1, 1):
        n = pick(3, 2)
        for j in range(n):
            o = (j - (n - 1) / 2) * 0.42
            P = [L.p((s * 0.75, -0.75 + 0.3 * j, 1.75)), L.p((s * 1.52, -0.75 + 0.35 * j, 0.5)), L.p((s * 1.62, -0.65 + 0.35 * j, -1.2))]
            P += [surf(s * 0.62 + o * 0.45 + 0.06 * math.sin(2.1 * z + j), z, 0.75, 0) for z in (16.7, 15.2)]
            P += [surf(s * (0.66 if s < 0 else 0.7) + o * 0.45 + 0.1 * i, z, 1.02 - 0.12 * i, 0.4) for i, z in enumerate((13.4, 11.4, 9.6 + 0.8 * j))]
            f.add(_limb(P, [pick(0.4, 0.56)] * 6 + [pick(0.36, 0.54), pick(0.3, 0.5)], 5), k=0.07)
    # the mass streaming off to her left and behind on the wind
    def path(b, lift, dz, ln):
        """b: -1 (her right / lower) .. 1 (her left / upper)."""
        p0 = L.p((1.3 * b, 0.9, 1.75 - 0.35 * abs(b)))
        p1 = L.p((1.62 * b, 2.0 + 0.5 * (1 - b * b) + lift, 0.2))
        e = A([5.0 + 1.0 * b + 0.4 * ln, 6.3 - 1.7 * b, 0])
        q = [p0, p1]
        for t in (0.25, 0.45, 0.65, 0.83, 1.0):
            u = t * ln
            c = p1 * (1 - u) + A([e[0], e[1], 0]) * u
            z = p1[2] - (9.8 - 1.3 * b) * u ** 0.85 + 0.75 * math.sin(6.0 * u + 0.5 * b) * u + dz * u
            w = 0.55 * math.sin(5.0 * u + 1.2 + 0.6 * b)
            q.append(A([c[0] + w * 0.75 + b * 0.75 * (1 - u), c[1] - w * 0.6 + lift * 0.8 + 0.6 * math.sin(math.pi * u), z]))
        return q
    for b in np.linspace(-0.9, 0.9, 6):
        f.add(_limb(path(b, -0.25, 0, 0.92), [0.6, 0.7, 0.75, 0.75, 0.7, 0.58, 0.45], 4), k=0.45)
    n = pick(17, 10)
    for i, b in enumerate(np.linspace(-1, 1, n)):
        r = pick(rng.uniform(0.36, 0.47), 0.58)
        P = path(b + rng.uniform(-0.04, 0.04), 0.22 + 0.22 * (i % 2), rng.uniform(-0.9, 0.9), rng.uniform(0.9, 1.12))
        f.add(_limb(P, [r, r * 1.1, r * 1.1, r, r, r * 0.9, pick(0.3, 0.5)], 6), k=0.06)


# ------------------------------------------------------------------ breath
MAN = A([-5.6, -4.9, 0.0])


def _crystal(c, nrm, R, spin=0.0):
    """Snow crystal: six barbed arms and a hub."""
    u, v, w = frame(nrm)
    r, t = config.fdm_pick(0.31, 0.52), config.fdm_pick(0.3, 0.5)
    ops = [("add", Ellipsoid(c, (0.48, 0.48, 0.42), np.stack([u, v, w], 1)), 0.05)]
    for k in range(6):
        g = spin + k * math.pi / 3
        d, e = u * math.cos(g) + v * math.sin(g), -u * math.sin(g) + v * math.cos(g)
        ops.append(("add", Cone(c, c + d * R, r, t), 0.04))
        if not config.FDM:
            for s in (-1, 1):
                b = c + d * R * 0.58
                ops.append(("add", Cone(b, b + (d * 0.55 + e * s * 0.83) * R * 0.36, 0.29, 0.29), 0.03))
    return ops


def _breath(L, hat):
    pick = config.fdm_pick
    m = L.p((0, -1.75, -1.13))
    P = [m, m + (-0.55, -0.95, -0.2), m + (-1.75, -1.85, -1.3), m + (-3.3, -2.15, -3.5), m + (-4.3, -1.55, -6.3), m + (-4.25, -1.5, -9.0), hat]
    core = Loft([(*p, r, r, r) for p, r in zip(P, (0.3, 0.42, 0.6, 0.85, 1.0, 1.1, 1.5))], None, n=40, cap=1.0)
    ops = [("add", core, 0.12)]
    ns = pick(5, 4)
    for ph in range(ns):  # strands winding round it, half sunk in it
        rows = []
        for q in np.linspace(0.1, 1.0, 30):
            c, _T, U, S, r = core.at(q)
            g = 2 * math.pi * (ph / ns + 1.35 * q ** 0.8)
            o = r[0] * (0.95 + 0.3 * math.sin(3 * math.pi * q + 2.4 * ph))
            rr = pick(0.3, 0.45) + 0.14 * q
            rows.append((*(c + (U * math.cos(g) + S * math.sin(g)) * o), rr, rr, rr))
        ops.append(("add", Loft(rows, None, n=70), 0.1))
    for q, g, s in ((0.4, 2.2, 0.9), (0.56, 5.0, 1.0), (0.74, 1.0, 1.0)):  # wisps peeling off
        c, T, U, S, r = core.at(q)
        o, e = U * math.cos(g) + S * math.sin(g), -U * math.sin(g) + S * math.cos(g)
        pts = [c + o * r[0] * 0.8 - e * 0.6, c + o * (r[0] + 0.35) + e * 0.3, c + (o * (r[0] + 0.95) + e * 0.9 - T * 0.4) * s, c + (o * (r[0] + 1.25) + e * 0.9 - T * 1.3) * s]
        ops.append(("add", _limb(pts, [0.55, 0.5, 0.4, pick(0.3, 0.5)], 5), 0.2))
    for q, g, R in ((0.47, 0.6, 1.15), (0.63, 3.6, 1.05), (0.8, -0.8, 1.2)):
        c, T, U, S, r = core.at(q)
        o = U * math.cos(g) + S * math.sin(g)
        ops += _crystal(c + o * (r[0] + 0.75), (-0.35, -1.0, 0.25), R * 1.1, g)
    return ops


# ------------------------------------------------------------------ traveller
def _traveller(f, hat, tilt):
    pick = config.fdm_pick
    x, y = MAN[:2]
    face = _n((0.12, -1.0, 0))  # looks out of the scene, head sunk
    side = A([-face[1], face[0], 0])
    # straw cape: a hunched bell, layered, combed into straws
    def cape(X, Y, Z):
        X, Y = np.broadcast_arrays(X - x, Y - y, Z)[:2]
        u, v = X * side[0] + Y * side[1], X * face[0] + Y * face[1]
        zz = np.clip(Z, 0, 6)
        rx, ry = np.interp(zz, (0, 1.4, 3.0, 4.3, 5.2, 6), (3.0, 2.95, 2.5, 1.9, 1.2, 0.9)), np.interp(zz, (0, 1.4, 3.0, 4.3, 5.2, 6), (3.0, 2.9, 2.2, 1.6, 1.1, 0.9))
        a, r = np.arctan2(u / rx, v / ry), np.hypot(u, v)
        rad = r / np.maximum(np.sqrt((u / rx) ** 2 + (v / ry) ** 2), 1e-3)
        st = pick(0.11, 0.05) * np.cos(pick(30, 16) * a + 1.4 * np.sin(3 * a + zz)) + 0.1 * np.sin(5 * a + 1)
        tier = pick(0.2, 0.14) * ((zz + 0.3 * np.sin(7 * a) + 0.2 * np.sin(17 * a)) / 1.75 % 1) - 0.1  # tiers of thatch, each flaring at its foot
        d = r - rad - st + tier
        gap = np.abs(a - 0.1) * rad - (0.75 - 0.1 * zz) + 3 * _smoothstep(3.6, 4.4, zz)  # hangs open down the front
        d = np.maximum(d, -np.maximum(gap, rad - 0.7 - r))
        return 0.65 * np.maximum(d, Z - 5.6)
    f.add(Func(cape, (x - 3.6, y - 3.6, -0.7), (x + 3.6, y + 3.6, 5.8)), k=0.08)
    W = lambda u, v, z: A([x, y, 0]) + side * u + face * v + (0, 0, z)  # noqa: E731
    # knees drawn up, forearms crossed over them, mittened hands
    for s in (-1, 1):
        f.add(_limb([W(s * 0.7, 0.6, 1.2), W(s * 0.78, 2.35, 2.5), W(s * 0.75, 2.75, 0.4)], [0.8, 0.78, 0.65], 5), k=0.1)
    f.add(_limb([W(-2.0, 0.9, 3.4), W(-1.3, 2.4, 2.65), W(0.6, 2.95, 2.5)], [0.62, 0.58, 0.45], 5), k=0.08)
    f.add(_limb([W(2.0, 0.9, 3.3), W(1.3, 2.5, 2.85), W(-0.5, 2.8, 3.0)], [0.62, 0.58, 0.45], 5), k=0.08)
    for u, z in ((0.85, 2.45), (-0.75, 3.05)):
        f.add(Ellipsoid(W(u, 2.9, z), (0.52, 0.42, 0.4)), k=0.08)
    f.add(Cone(W(0, -0.1, 4.6), hat - (0, 0, 1.2), 1.5, 1.6), k=0.3)  # head and hood, filling the hat
    # face under the brim
    h = Local(W(0.1, 1.45, 5.35), np.stack([side, -face, A([0, 0, 1.0])], 1) @ rot_matrix(4, 0, 0), 0.92)
    f.add(h.ell((0, 0, 0), (1.25, 1.4, 1.65)), k=0.2)
    for s in (-1, 1):
        f.sub(h.ell((s * 0.5, -1.38, 0.1), (0.36, 0.3, 0.2)), k=0.08)
    f.add(h.cone((0, -1.25, 0.2), (0, -1.55, -0.4), 0.18, 0.26), k=0.1)
    f.sub(h.ell((0, -1.45, -0.95), (0.4, 0.3, 0.16)), k=0.05)
    for i in range(pick(5, 3)):  # frozen beard
        u = (i / (pick(5, 3) - 1) - 0.5) * 1.4
        f.add(h.cone((u, -1.0 - 0.2 * (1 - abs(u)), -1.2), (u * 0.8, -1.25, -2.3 + 0.5 * abs(u)), 0.36, pick(0.3, 0.5)), k=0.05)
    # hat: a cone of straw with ribs and stitched rings, snow heaped on it
    M = rot_matrix(*tilt)
    def kasa(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - hat[0], Y - hat[1], Z - hat[2])
        p, q, w = (X * M[0, i] + Y * M[1, i] + Z * M[2, i] for i in range(3))
        r, t = np.hypot(p, q), np.arctan2(q, p)
        top = -0.62 * r + 0.18 * np.exp(-(r / 0.5) ** 2)
        rel = pick(0.05, 0.02) * np.cos(24 * t) * _smoothstep(0.5, 1.6, r) - 0.09 * np.exp(-(((r / 0.75 + 0.5) % 1 - 0.5) * 0.75 / 0.09) ** 2)
        return 0.75 * np.maximum(np.maximum(w - top - rel, top - pick(1.1, 1.6) - w), r - 3.05 - 0.05 * np.cos(24 * t))
    f.add(Func(kasa, hat - (3.6, 3.6, 3.2), hat + (3.6, 3.6, 1.2)), k=0.05)
    nz = Noise2(1.1, 77)
    def snow(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - hat[0], Y - hat[1], Z - hat[2])
        p, q, w = (X * M[0, i] + Y * M[1, i] + Z * M[2, i] for i in range(3))
        r, t = np.hypot(p, q), np.arctan2(q, p)
        lim = 2.15 + 0.4 * np.sin(3 * t + 0.7) + 0.2 * np.sin(7 * t)
        th = 0.8 * np.sqrt(np.clip(1 - (r / lim) ** 2, 0, 1)) + 0.12 * nz(p, q) * (r < lim)
        return 0.7 * np.maximum(np.maximum(w + 0.62 * r - th, -0.62 * r - 0.5 - w), r - lim)
    f.add(Func(snow, hat - (3.2, 3.2, 2.6), hat + (3.2, 3.2, 1.3)), k=0.1)
    for i, t in enumerate(np.radians((180, 208, 226, 318, 336, 5, 150))):  # icicles on the brim
        p = hat + M @ A([2.8 * math.cos(t), 2.8 * math.sin(t), -0.62 * 2.8 - 0.35])
        f.add(Cone(p, p - (0, 0, (0.9, 1.5, 0.8, 1.3, 0.9, 1.4, 1.1)[i]), pick(0.36, 0.52), pick(0.29, 0.5)), k=0.1)
    for u, v, z, r in ((-1.75, 0.2, 3.9, 0.95), (1.75, 0.1, 3.85, 0.9), (0.8, 2.6, 2.85, 0.0)):  # snow on the shoulders
        if r:
            f.add(Ellipsoid(W(u, v, z), (r, r * 1.1, 0.5)), k=0.25)
    # staff
    f.add(_limb([W(-3.0, 1.2, -0.3), W(-2.95, 0.9, 3.0), W(-2.6, 0.2, 7.4)], [pick(0.4, 0.55), pick(0.38, 0.55), pick(0.4, 0.55)], 5), k=0.12)


# ------------------------------------------------------------------ lantern and snow
def _lantern(f):
    """Yukimi-doro: three curved legs, a hexagonal light box, a broad roof under snow."""
    pick = config.fdm_pick
    c = A([7.3, -4.4, 0.4])
    hexa = lambda x, y: np.maximum(np.maximum(np.abs(x), np.abs(x * 0.5 + y * 0.866)), np.abs(x * 0.5 - y * 0.866))  # noqa: E731
    for k in range(3):
        g = math.radians(30 + 120 * k)
        o = A([math.cos(g), math.sin(g), 0])
        f.add(_limb([c + o * 0.7 + (0, 0, 2.0), c + o * 1.75 + (0, 0, 1.55), c + o * 2.0 + (0, 0, -0.6)], [0.5, 0.5, 0.45], 5), k=0.08)

    def body(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - c[0], Y - c[1], Z - c[2])
        h = hexa(X, Y)
        d = np.maximum(h - 1.55, np.abs(Z - 2.05) - 0.36)
        box = np.maximum(h - 1.15, np.abs(Z - 3.0) - 0.95)
        t = (np.arctan2(Y, X) + math.pi / 6) % (math.pi / 3) - math.pi / 6
        win = np.maximum(np.maximum(np.abs(np.hypot(X, Y) * np.sin(t)) - 0.36, np.abs(Z - 3.02) - 0.42), 0.85 - h)
        d = np.minimum(d, np.maximum(box, -win))
        roof = np.maximum(h - 2.55, np.maximum(Z - 4.95 + 0.27 * h, pick(3.4, 3.0) + 0.04 * h - Z))
        return 0.8 * np.minimum(d, roof) - 0.05
    f.add(Func(body, c + (-3.0, -3.0, 1.4), c + (3.0, 3.0, 4.8)), k=0.03)
    nz = Noise2(1.2, 91)

    def cap(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - c[0], Y - c[1], Z - c[2])
        r, t = np.hypot(X, Y), np.arctan2(Y, X)
        lim = 2.45 + 0.13 * np.cos(6 * t) + 0.12 * np.sin(2 * t + 1)
        th = 1.15 * np.sqrt(np.clip(1 - (r / lim) ** 2.6, 0, 1)) + 0.1 * nz(X, Y)
        return 0.75 * np.maximum(np.maximum(Z - 4.45 + 0.1 * r - th, 3.8 - Z), r - lim)
    f.add(Func(cap, c + (-2.9, -2.9, 3.8), c + (2.9, 2.9, 5.9)), k=0.1)
    f.add(Sphere(c + (0, 0, 5.6), 0.62), k=0.25)
    for i, t in enumerate(np.radians((190, 225, 258, 290, 325))):
        p = c + (2.25 * math.cos(t), 2.25 * math.sin(t), 3.7)
        f.add(Cone(p, p - (0, 0, (1.0, 1.4, 0.8, 1.3, 1.0)[i]), pick(0.34, 0.52), pick(0.29, 0.5)), k=0.1)


def _ground(seed):
    n1, n2 = Noise2(4.2, seed), Noise2(1.3, seed + 1)
    lx, ly = 7.3, -4.4

    def height(x, y):
        r = np.hypot(x, y)
        s = (x * 0.8 + y * 0.6) + 0.9 * n1(x * 0.6, y * 0.6)  # wind from her right front
        c = (s / 3.1) % 1.0  # wind-carved crests: long back, short lee
        crest = np.where(c < 0.72, _smoothstep(0, 0.72, c), 1 - _smoothstep(0.72, 1.0, c))
        g = 0.55 + 0.6 * crest * (0.6 + 0.4 * n1(x + 7, y)) + 0.18 * n1(x, y) + 0.04 * n2(x, y)
        g = g + 1.1 * np.exp(-(np.abs(np.hypot((x - 2.3) / 4.5, (y - 4.3) / 4.7) - 1.0) / 0.28) ** 2)  # banked on the hem
        g = g + 0.75 * np.exp(-(np.abs(np.hypot(x - MAN[0], y - MAN[1]) - 3.0) / 0.9) ** 2)  # and on the man
        g = g + 0.45 * np.exp(-(np.hypot(x - lx, y - ly) / 2.2) ** 4)
        w = _smoothstep(11.75, 9.8, r)
        return -0.25 + (g + 0.25) * w

    def fn(X, Y, Z):
        XX, YY = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
        return 0.8 * (Z - height(XX, YY))
    return Func(fn, (-12, -12, -0.7), (12, 12, 3.6))


def _whirl(f):
    """Snow blown up out of the hem: crests that sweep up round the robe and thin out to a point."""
    pick = config.fdm_pick
    for a0, da, z1 in ((-2.5, 1.7, 5.2), (-1.0, 1.5, 3.2), (0.3, 1.6, 4.4), (1.6, 1.5, 3.4), (2.6, 1.7, 6.0)):
        for dz, d0, d2 in ((0.0, 0.0, 0.0), (-1.3, 0.25, -0.1), (-2.2, 0.55, -0.45)):
            rows = []
            for t in np.linspace(0, 1, 9):
                a = (a0 + d0 + (da + d2 - d0) * t + math.pi) % (2 * math.pi) - math.pi
                z = 0.5 + max(z1 + dz - 0.5, 0.7) * t ** 1.8
                w = max(pick(0.3, 0.5), 0.95 * (1 - t) ** 0.8)
                rows.append((*surf(a, z, 0.12 + 0.3 * math.sin(math.pi * t), 0.8), max(pick(0.3, 0.5), 0.5 * (1 - 0.4 * t)), w, w))
            f.add(Loft(rows, (0, 0, 1.0), n=26, blade=True), k=0.3)


# ------------------------------------------------------------------ build
def build(seed=1212):
    global HEAD_TOP
    _, H, R_top = base_dims(META["diam"])
    pick = config.fdm_pick
    rng = np.random.default_rng(seed)
    f = Field((-R_top, -R_top, -0.7), (R_top, R_top, 25.5), config.vox(0.08))
    f.add(_robe())
    # ---- shoulders, arms, sleeves
    sh = {-1: A([-1.55, 0.75, 16.5]), 1: A([2.3, 0.75, 16.4])}
    el = {-1: A([-3.9, -0.6, 13.9]), 1: A([5.0, 1.3, 13.6])}
    wr = {-1: A([-2.5, -4.0, 17.2]), 1: A([7.3, -1.6, 13.2])}
    for s in (-1, 1):
        f.add(_limb([sh[s], (sh[s] + el[s]) / 2 + (s * 0.15, 0.1, 0.15), el[s]], [1.15, 1.08, 1.0]), k=0.6)
        f.add(_limb([el[s], (el[s] + wr[s]) / 2, wr[s]], [0.95, 0.82, 0.6]), k=0.3)
        m = el[s] + (wr[s] - el[s]) * 0.78
        dr = (1.4, 3.0, 5.4, 7.6) if s < 0 else (1.4, 3.4, 5.6, 7.4)
        f.add(_sleeve([sh[s] * 0.35 + el[s] * 0.65, el[s], el[s] * 0.5 + m * 0.5, m], dr, 1.0 + s), k=0.35)
        ax = _n((wr[s] - el[s]) * (1, 1, 0))
        f.sub(Ellipsoid(m + ax * 0.85 - (0, 0, dr[-1] * 0.52), (pick(0.62, 0.45), pick(0.2, 0.13), dr[-1] * 0.3), np.stack([ax, np.cross((0, 0, 1.0), ax), (0, 0, 1.0)], 1)), k=0.12)
    _robe_trim(f)
    # ---- head
    L = Local(HC, HR, 1.0)
    f.add(Cone(surf(0, 17.4, -0.95, 0), L.p((0, 0.5, -0.9)), 0.85, 0.8), k=0.35)
    hf = Field(L.c - 3.2, L.c + 3.2, f.h)
    hf.apply_ops(_face(L))
    f.apply(Func(lambda X, Y, Z: hf.sample(np.stack([q.ravel() for q in np.broadcast_arrays(X, Y, Z)], 1)).reshape(np.broadcast_shapes(X.shape, Y.shape, Z.shape)), L.c - 2.9, L.c + 2.9), k=0.12)
    _hair(f, L, rng)
    # ---- hands
    f.apply_ops(_hand(wr[-1], (0.1, -0.9, 0.5), (0.1, 0.45, 1.0), (22, 26, 34, 46), spread=0.12, thumb=-1, s=1.0))
    f.apply_ops(_hand(wr[1], (0.6, -0.8, -0.1), (-0.2, 0.1, -1.0), (50, 36, 30, 26), spread=0.17, thumb=1, s=1.0))
    # ---- ground, victim, lantern
    f.add(_ground(seed), k=0.35)
    _whirl(f)
    hat = MAN + A([0.1, 0.1, 8.1])
    _traveller(f, hat, (-17, 5, 0))
    f.apply_ops(_breath(L, hat + (0, 0, 0.35)))
    _lantern(f)
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.12)).astype(np.float32)
    f.fill_voids()
    m = f.to_manifold()
    HEAD_TOP = float(L.p((0, 0.45, 2.45))[2])
    m = bevel_base(META["diam"]) + m.translate((0, 0, H))
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-5:])
        m = max(parts, key=lambda q: q.volume())
    return no_specks(m.simplify(config.vox(0.004)))


def measure_height(m):
    """Crown of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yuki_onna.py",
#  "items": [
#   {"id": "detail:yuki_onna", "name": "Yuki-onna", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/yuki_onna.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["arctic"],
#     "features": ["frost breath", "frozen traveller", "ice crystals", "long hair", "snowdrift", "stone lantern"],
#     "gear": ["kimono", "obi"],
#     "origin": ["japanese"],
#     "pose": ["gliding, stooping over a frozen traveller, blowing frost off her palm"],
#     "race": ["yuki-onna"],
#     "role": ["spirit"],
#     "weapons": ["frost breath"]}}
#  ]}
# ///

"""Manananggal, Medium, 25 mm base: the self-segmenting night vampire of Philippine (Visayan) folklore. By night she
parts at the waist; the upper half grows bat wings and flies off to hunt, and the lower half is left standing where
it was, helpless until dawn.

Detail pass, sculpted from scratch:
- Upper half: swooping forward off her own hips, in a torn blouse with puffed sleeves. One clawed hand is raised to
  strike, the other gropes below. Below the ragged hem hang the wound, a trailing spine and loops of gut.
- Head: jaw dropped wide on long fangs, bulging eyes under a scowl, pointed ears, a long thin tongue curling down,
  and hair streaming back between the wings in separate locks.
- Wings: arm, wrist and three fingers with a thumb claw, billowing membranes with tension ridges, scalloped and notched
  trailing edges.
- Lower half: bare feet in mid-step under a checked wrap skirt (tapis) with a folded-over edge and a knotted sash; a
  hollow stump with a torn rim, the end of the spine standing in it and a loop of gut slipping down the skirt.
- Base: the edge of a banana grove: a young plant with split leaves, and what the villagers brought against her: a
  clay pot of salt, tipped over before it reached the stump, and a string of garlic.
The spine and the gut join the two halves, so the model prints as one body. In FDM the fingers, locks, membranes and
leaves are thicker, and the check of the skirt is left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.gray_ooze import _curve
from detailed.membrane import Slab, membrane_ops, polyline
from detailed.rusalka import _limb, _pc

META = {"name": "Manananggal", "diam": 25.0, "size": "M", "height": 25.0, "color": (120, 98, 96)}
TAGS = {"category": "monster", "race": "manananggal", "creature_type": "monstrosity", "role": "predator",
        "weapons": ["claws", "tongue"], "gear": ["wrap skirt", "torn blouse"], "armor": "none",
        "features": ["bat wings", "severed torso", "entrails", "long hair", "long tongue", "standing lower half",
                     "banana plant", "salt pot", "garlic"],
        "pose": "swooping off her own severed legs, wings raised, claws reaching"}
HEAD_TOP = None
A = np.array
HIP = A([-0.6, 3.0])  # axis of the lower half
CUT = 10.3  # height of the stump
UP = Local((0.2, 1.6, 15.2), rot_matrix(34, 5, 6))  # frame of the upper half: origin in the wound, z to the neck
HEAD = Local((0.35, -3.1, 22.7), rot_matrix(6, 6, 14), 1.08)


# ------------------------------------------------------------------ lower half
_SX = _pc((1.6, 3.05), (2.6, 2.95), (4.6, 2.65), (6.5, 2.75), (7.8, 2.75), (9.2, 2.05), (10.6, 1.75))
_SY = _pc((1.6, 2.75), (2.6, 2.6), (4.6, 2.25), (6.5, 2.2), (7.8, 2.1), (9.2, 1.55), (10.6, 1.35))


def _skirt_r(a, z):
    """Radius of the skirt at azimuth a (0 = front, positive toward its left) and height z."""
    r = 1 / np.sqrt((np.sin(a) / _SX(z)) ** 2 + (np.cos(a) / _SY(z)) ** 2)
    g = np.clip((9.0 - z) / 6.5, 0, 1)
    aw = a + 0.12 * np.sin(2 * a + 0.6) + 0.05 * np.sin(0.8 * z)
    r = r + g * config.fdm_pick(0.62, 0.5) * (0.6 - np.sqrt(np.sin(4.5 * aw + 0.4) ** 2 + 0.05))
    r = r + 0.75 * np.exp(-((a + 0.5) / 0.42) ** 2 - ((z - 5.4) / 1.9) ** 2)  # the knee of the forward leg
    edge = 0.62 - 0.10 * (z - 2)  # the wrap's free edge, folded over toward the left
    r = r + config.fdm_pick(0.3, 0.34) / (1 + np.exp(-(edge - a) * 14)) * np.clip((a + 1.6) / 1.2, 0, 1)
    if not config.FDM:  # woven check
        ln = np.minimum(np.abs(np.sin(8 * a)) / 8 * 2.5, np.abs(np.sin(np.pi * z / 1.25)) / np.pi * 1.25)
        r = r - 0.08 * np.exp(-(ln / 0.1) ** 2)
    return r


def _skirt():
    def fn(X, Y, Z):
        zz = np.clip(Z, 1.6, 10.6)
        dx, dy = X - HIP[0], Y - HIP[1]
        a = np.arctan2(dx, -dy)
        d = (np.sqrt(dx * dx + dy * dy) - _skirt_r(a, zz)) * 0.75
        hem = 2.15 + 0.18 * np.sin(3 * a + 1) + 0.25 * np.cos(a)
        return smax(smax(d, Z - CUT, 0.15), hem - Z, 0.25)
    return Func(fn, (HIP[0] - 4.2, HIP[1] - 4.0, 1.5), (HIP[0] + 4.2, HIP[1] + 4.0, CUT + 0.2))


def _on_skirt(a, z, lift=0.0):
    r = float(_skirt_r(np.float64(a), np.float64(z))) + lift
    return A([HIP[0] + r * math.sin(a), HIP[1] - r * math.cos(a), z])


def _legs(f):
    pick = config.fdm_pick
    for s, y, yaw, heel in ((-1, 0.6, -10, 0.0), (1, 3.9, 14, 0.75)):  # right foot forward, left heel lifting
        R = rot_matrix(0, 0, yaw)
        L = Local((HIP[0] + s * 1.3, y, 0.25), R)
        an = L.p((0, 0.9, 1.0 + heel))
        f.add(Cone(an, A([HIP[0] + s * 1.2, HIP[1] - (0.8 if s < 0 else 0), 3.6]), 0.62, 0.95), k=0.1)
        f.add(L.ell((0, 0.95, 0.45 + heel), (0.55, 0.62, 0.55)), k=0.3)
        f.add(L.cone((0, 0.8, 0.6 + heel), (0, -0.75, 0.42), 0.6, 0.62), k=0.3)
        for e in (-1, 1):
            f.add(Sphere(an + R @ A([e * 0.5, 0.05, 0.05]), 0.26), k=0.12)
        for i in range(5):  # toes, the big one on the inner side
            o = -s * (0.58 - 0.29 * i)
            f.add(L.cone((o * 0.9, -0.9, 0.36), (o * 1.12, -1.55 + 0.11 * i, 0.26), pick(0.3, 0.36) - 0.015 * i), k=0.05)


# ------------------------------------------------------------------ upper half
_TX = _pc((-0.8, 1.3), (0.4, 1.6), (1.6, 1.75), (3.0, 2.15), (4.4, 2.45), (5.4, 2.2), (6.1, 1.35), (6.8, 0.85), (9, 0.8))
_TY = _pc((-0.8, 1.05), (0.4, 1.25), (1.6, 1.4), (3.0, 1.65), (4.4, 1.7), (5.4, 1.4), (6.1, 1.05), (6.8, 0.85), (9, 0.8))


def _torso(cloth):
    c, R = UP.c, UP.R

    def fn(X, Y, Z):
        X, Y, Z = X - c[0], Y - c[1], Z - c[2]
        x, y, z = (R[0, i] * X + R[1, i] * Y + R[2, i] * Z for i in range(3))
        zz = np.clip(z, -0.8, 8)
        a = np.arctan2(x, -y)
        r = np.sqrt(x * x + y * y)
        q = 1 / np.sqrt((np.sin(a) / _TX(zz)) ** 2 + (np.cos(a) / _TY(zz)) ** 2)
        if not cloth:
            return smax(smax((r - q) * 0.8, -0.5 - z, 0.3), z - 7.4, 0.2)
        low = np.clip((3.2 - zz) / 2.6, 0, 1)
        q = q + 0.2 + 0.42 * low ** 1.5
        q = q + (0.12 + 0.2 * low) * np.sin(8 * a + 0.9 * zz + 0.8 * np.sin(2 * a)) * np.clip((5.8 - zz) / 2, 0, 1)
        q = q + 0.09 * np.sin(2.6 * zz + 3 * np.sin(a)) * np.clip((zz - 1.5), 0, 1) * np.clip(5.4 - zz, 0, 1)
        rag = 0.95 + 0.6 * np.abs(((a * 11 / (2 * np.pi)) % 1) * 2 - 1) + 0.35 * np.sin(3 * a + 1)  # torn points
        neck = 5.75 - 0.75 * np.cos(a)  # neckline, lower in front
        return smax(smax((r - q) * 0.75, (rag - z) * 0.7, 0.12), z - neck, 0.12)
    e = 9.5
    return Func(fn, c + A([-5, -7.5, -2.2]), c + A([5, 3.5, e]))


def _on_torso(a, z, lift):
    q = 1 / math.sqrt((math.sin(a) / float(_TX(z))) ** 2 + (math.cos(a) / float(_TY(z))) ** 2) + lift
    return UP.p((q * math.sin(a), -q * math.cos(a), z))


def _head_ops():
    L, pick = HEAD, config.fdm_pick
    ops = [("add", L.ell((0, 0.3, 0.45), (1.5, 1.75, 1.55)), 0.0),
           ("add", L.ell((0, -0.5, -0.4), (1.22, 1.15, 1.2)), 0.4),
           ("add", L.cone((-0.95, 0.0, -1.1), (-0.5, -1.05, -2.45), 0.42, 0.4), 0.3),  # dropped jaw
           ("add", L.cone((0.95, 0.0, -1.1), (0.5, -1.05, -2.45), 0.42, 0.4), 0.3),
           ("add", L.ell((0, -1.15, -2.55), (0.62, 0.5, 0.42)), 0.25),
           ("add", L.ell((0, 0.1, -1.6), (1.05, 0.9, 1.0)), 0.3)]
    for s in (-1, 1):
        ops += [("add", L.ell((s * 0.88, -1.08, -0.42), (0.42, 0.4, 0.28), rot_matrix(0, s * 20, 0)), 0.2),
                ("sub", L.ell((s * 1.12, -0.95, -1.2), (0.24, 0.5, 0.5)), 0.3),
                ("sub", L.ell((s * 0.6, -1.66, 0.1), (0.48, 0.42, 0.38)), 0.12)]
    ops += [("sub", L.ell((0, -1.5, -1.5), (0.66, 0.95, 0.74)), 0.12),
            ("add", L.cone((0, -1.45, 0.2), (0, -1.78, -0.42), 0.2, 0.27), 0.14)]
    for s in (-1, 1):
        ops += [("add", L.sphere((s * 0.23, -1.68, -0.48), 0.2), 0.1),
                ("sub", L.sphere((s * 0.17, -1.9, -0.62), 0.1), 0.04),
                ("add", L.sphere((s * 0.6, -1.32, 0.06), 0.43), 0.0),
                ("sub", L.sphere((s * 0.56, -1.79, 0.02), pick(0.17, 0.19)), 0.02),
                ("add", L.cone((s * 0.2, -1.58, 0.42), (s * 1.02, -1.2, 0.82), 0.25, 0.19), 0.18),  # scowl
                ("add", L.cone((s * 0.32, -1.5, -0.26), (s * 0.95, -1.25, -0.22), 0.15), 0.08),
                ("add", L.cone((s * 0.42, -1.5, -0.85), (s * 0.4, -1.58, -1.55), pick(0.25, 0.32), pick(0.15, 0.25)), 0.05),  # fangs
                ("add", L.cone((s * 0.36, -1.42, -2.3), (s * 0.36, -1.52, -1.8), pick(0.23, 0.3), pick(0.15, 0.25)), 0.05),
                ("add", L.cone((s * 1.4, 0.2, -0.15), (s * 3.0, 0.5, 1.15), 0.52, pick(0.3, 0.46)), 0.12),  # ear
                ("sub", L.cone((s * 1.75, -0.32, 0.0), (s * 2.3, -0.08, 0.5), 0.2, 0.12), 0.08)]
    ops += [("add", L.cone((-0.5, -1.5, -0.84), (0.5, -1.5, -0.84), 0.2), 0.08)]
    return ops


def _claw_hand(wr, d, palm, curl, spread, s, thumb):
    """Long gaunt hand with knuckles and talons. curl: total bend of the fingers in degrees; thumb: +1 if it lies on
    the side cross(palm, d)."""
    d = _n(d)
    pn = _n(A(palm, float) - d * float(np.dot(palm, d)))
    sd = np.cross(pn, d) * thumb
    r = config.fdm_pick(0.35, 0.57)
    M = np.stack([sd, pn, d], 1)
    c = wr + d * 0.95 * s
    ops = [("add", Ellipsoid(c, (0.95 * s, config.fdm_pick(0.45, 0.6), 1.05 * s), M), 0.25)]

    def finger(p, f, ln, bend):
        pts = [p]
        for k in range(3):
            b = math.radians(bend) * (-0.1, 0.5, 1.0)[k]
            pts.append(pts[-1] + (f * math.cos(b) + pn * math.sin(b)) * ln * (1.0, 0.8, 0.95)[k] * s)
        for i in range(2):
            ops.append(("add", Cone(pts[i], pts[i + 1], r, r * 0.95), 0.05))
            ops.append(("add", Sphere(pts[i + 1], r * 1.2), 0.05))
        ops.append(("add", Cone(pts[2], pts[3], r * 1.05, config.fdm_pick(0.27, 0.48)), 0.05))
    for i in range(4):
        o = (0.72 - 0.48 * i) * s
        finger(c + sd * o + d * (0.7 - 0.07 * abs(i - 1)) * s, _n(d + sd * spread * (1.5 - i)), (0.98, 1.08, 1.0, 0.82)[i], curl + 6 * i)
    finger(wr + d * 0.5 * s + sd * 0.6 * s, _n(sd + d * 0.45 + pn * 0.25), 0.8, curl * 0.6)
    return ops


def _sheet(a, b, t, edge, sag, nu=14, nv=24):
    """Wing membrane between the fingers a and b (u -> point, both from the wrist); edge(v) is the u at which it ends,
    so the scallops and tears are part of the outline and keep the full thickness. Returns its ops and its surface."""
    n = _n(np.cross(a(0.6) - a(0), b(0.6) - a(0)))
    n = n if n[1] > 0 else -n

    def at(u, v):
        return (1 - v) * a(u) + v * b(u) + n * sag * math.sin(math.pi * v) * math.sin(0.5 * math.pi * min(1.0, u * 1.3))
    Q = [[at(edge(j / nv) * i / nu, j / nv) for j in range(nv + 1)] for i in range(nu + 1)]
    ops = []
    for i in range(nu):
        for j in range(nv):
            for tri in ((Q[i][j], Q[i + 1][j], Q[i + 1][j + 1]), (Q[i][j], Q[i + 1][j + 1], Q[i][j + 1])):
                if np.linalg.norm(np.cross(tri[1] - tri[0], tri[2] - tri[0])) > 1e-4:
                    ops.append(("add", Slab(*tri, t), 0.015))
    return ops, at


def _wing(s, lift):
    """Raised bat wing on side s: arm, wrist, thumb claw, three fingers, membranes with tension ridges and tears."""
    pick = config.fdm_pick
    v = lambda x, y, z: A([s * x + 0.2, y, z + lift])  # noqa: E731
    root = UP.p((s * 1.1, 1.0, 4.7))
    el, wr = v(4.9, 3.2, 24.2), v(6.3, 3.0, 28.6)
    tips = [v(11.0, 0.4, 25.8), v(11.0, 2.0, 19.6), v(8.5, 5.2, 14.9)]
    low = UP.p((s * 1.25, 0.9, 1.6))
    bow = [A([s * 0.9, 0.4, 1.3]), A([s * 1.0, 1.0, 1.0]), A([s * 0.6, 1.2, 0.4])]
    fing = [_curve([wr, (wr + t) / 2 + b, t], 8) for t, b in zip(tips, bow)]
    arm = _curve([wr, el, root, low], 6)
    ops = [("add", _limb([root, (root + el) / 2 + A([0, 0.4, -0.3]), el], [0.95, 0.72, 0.6]), 0.3),
           ("add", _limb([el, (el + wr) / 2 + A([s * 0.3, 0.2, 0]), wr], [0.6, 0.56, 0.5]), 0.1),
           ("add", Sphere(el, 0.68), 0.15), ("add", Sphere(wr, 0.66), 0.15),
           ("add", _limb([wr, wr + A([-s * 0.1, -0.7, 0.8]), wr + A([s * 0.2, -1.5, 0.8])], [0.42, pick(0.38, 0.5), pick(0.3, 0.48)]), 0.1)]
    for F in fing:
        ops.append(("add", _limb(F[::4], [0.48, 0.44, 0.42, pick(0.32, 0.5)], 4), 0.1))
        ops.append(("add", Sphere(F[len(F) // 2], pick(0.52, 0.6)), 0.1))
    t = pick(0.74, 1.22)
    E = [polyline(F) for F in fing] + [polyline(arm)]
    tears = {(1, 0): (0.4, 0.26), (1, 1): (0.62, 0.3), (1, 2): (0.68, 0.28), (-1, 0): (0.6, 0.3), (-1, 1): (0.38, 0.26), (-1, 2): (0.55, 0.32)}
    for i in range(3):
        depth, sag, (v0, dv) = (0.2, 0.22, 0.3)[i], (0.8, 0.9, 1.0)[i], tears[(s, i)]
        edge = lambda v: 1 - depth * math.sin(math.pi * v) - dv * max(0.0, 1 - abs(v - v0) / 0.2)  # noqa: E731
        sh, at = _sheet(E[i], E[i + 1], t, edge, sag)
        ops += sh
        for q in ((0.33, 0.67) if i < 2 else (0.25, 0.5, 0.78)):  # tension ridges on both faces
            ops.append(("add", _limb([at(u, q) for u in np.linspace(0.3, edge(q) - 0.02, 9)], [t * 0.5] + [t * 0.66] * 7 + [t * 0.55], 2), 0.12))
    # skin in front of the elbow
    sh = polyline([root, (root + wr) / 2 + A([-s * 0.1, -0.5, 0.2]), wr])
    ops += membrane_ops(sh, polyline([root, el, wr]), t, nu=10, nv=3, sag=0.15, hint=(0, 1, 0), closed=True, k=0.03)
    return ops


def _hair(f, rng):
    pick = config.fdm_pick
    L = HEAD
    f.add(L.ell((0, 0.5, 0.5), (1.6, 1.8, 1.55)), k=0.1)
    for row, n in enumerate((pick(13, 8), pick(12, 7), pick(9, 5))):  # over the crown, then two rows lower at the back
        for i in range(n):
            t = i / (n - 1)
            b = (t - 0.5) * (2.9, 2.6, 2.3)[row] + rng.uniform(-0.06, 0.06)
            sb, cb = math.sin(b), math.cos(b)
            ph, ln = rng.uniform(0, 6.28), rng.uniform(*((5.0, 7.4), (4.4, 6.4), (3.4, 5.2))[row])
            if row == 0:
                P = [L.p((1.4 * sb, -1.15 + 0.5 * abs(b), 1.3 * cb + 0.42)), L.p((1.72 * sb, -0.2 + 0.2 * abs(b), 1.72 * cb + 0.45)), L.p((1.85 * sb, 1.2, 1.6 * cb + 0.4))]
            else:
                q = (1.35, 0.8)[row - 1]
                P = [L.p((1.3 * sb, 0.7, q * cb + 0.2)), L.p((1.55 * sb, 1.8, q * cb - 0.1 * row))]
            up, fan = (1.7, 0.5, -0.6)[row] * (1 - 0.35 * abs(b)), (1.1, 1.3, 1.2)[row]
            am = rng.uniform(0.35, 0.65)
            e = P[-1]
            for k in (0.3, 0.6, 0.85, 1.0):
                P.append(e + A([fan * b * k + am * math.sin(5 * k + ph) * k ** 0.5, ln * k, up * k * 1.6 - 2.0 * k * k + am * math.cos(5 * k + ph) * k ** 0.5]))
            rr = pick(rng.uniform(0.4, 0.52), 0.6)
            f.add(_limb(P, [pick(0.3, 0.45)] + [rr] * (len(P) - 3) + [pick(0.38, 0.55), pick(0.32, 0.54)], 5), k=0.05)
    for s in (-1, 1):  # loose locks whipping past the cheeks
        P = [L.p((s * 1.1, -0.7, 1.4)), L.p((s * 1.72, -0.2, 0.3)), L.p((s * 1.75, 0.5, -1.2)), L.p((s * 2.3, 1.2, -2.6)), L.p((s * 2.2, 0.9, -4.0))]
        f.add(_limb(P, [pick(0.36, 0.5), 0.48, 0.48, pick(0.4, 0.52), pick(0.33, 0.54)], 5), k=0.08)


def _gore(f):
    """Wound, trailing spine and gut between the two halves."""
    pick = config.fdm_pick
    w = UP.p((0, 0, -0.3))
    st = A([HIP[0], HIP[1], CUT])
    f.add(Torus(UP.p((0, 0, -0.35)), UP.R[:, 2], 1.05, 0.32), k=0.12)
    S = _curve([UP.p((0, 0.45, 0.6)), w + A([0.1, 0.9, -0.9]), (w + st) / 2 + A([0.25, 0.8, 0.1]), st + A([0.1, 0.3, 0.6]), st + A([0, 0.3, -1.0])], 8)
    f.add(_limb(S[::4], [0.55] * len(S[::4]), 4), k=0.1)
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(S, axis=0), axis=1))]
    for q in np.arange(0.8, L[-1] - 0.5, 0.95):  # vertebrae with spinous and side processes
        p = A([np.interp(q, L, S[:, k]) for k in range(3)])
        t = _n(A([np.interp(q + 0.1, L, S[:, k]) for k in range(3)]) - p)
        b = _n(A([0, 1.0, 0]) - t * t[1])
        f.add(Ellipsoid(p, (0.74, 0.7, 0.36), np.stack([np.cross(b, t), b, t], 1)), k=0.06)
        f.add(Cone(p, p + b * 1.15 + t * 0.3, 0.32, pick(0.33, 0.52)), k=0.06)
        for s in (-1, 1):
            f.add(Cone(p, p + np.cross(b, t) * s * 0.95, 0.32, pick(0.33, 0.52)), k=0.06)
    g = pick(0.46, 0.64)
    top = lambda x, y: UP.p((x, y, -0.1))  # noqa: E731
    guts = [[top(-0.6, -0.5), w + A([-1.2, -0.7, -1.4]), w + A([-0.2, -1.1, -2.3]), st + A([-1.0, -0.7, 1.2]), st + A([-0.5, -0.4, -0.5])],
            [top(0.7, -0.4), w + A([1.5, -0.3, -1.2]), w + A([0.7, -0.8, -2.0]), w + A([1.2, 0.2, -3.0]), st + A([0.9, 0.0, 0.7]), st + A([0.5, -0.2, -0.6])],
            [top(0.1, -0.8), w + A([0.4, -1.5, -0.9]), w + A([-0.5, -1.8, -1.9]), w + A([-1.2, -1.0, -1.1]), top(-0.8, 0.0)],
            [top(-0.7, 0.3), w + A([-1.4, 0.7, -1.5]), w + A([-1.6, 0.6, -2.9]), w + A([-0.7, 0.4, -3.3]), st + A([-0.9, 0.4, -0.4])],
            [st + A([0.6, -0.5, -0.4]), st + A([0.9, -1.0, 0.5]), _on_skirt(0.35, 9.7, 0.35), _on_skirt(0.2, 8.5, 0.3), _on_skirt(-0.1, 7.7, 0.3), _on_skirt(-0.35, 8.4, 0.3), _on_skirt(-0.45, 9.5, 0.3), st + A([-0.7, -0.8, 0.35]), st + A([-0.4, -0.3, -0.5])]]
    for i, P in enumerate(guts):
        n = 13 * len(P)
        rs = [g * (1 + 0.1 * math.sin(2.1 * k + i)) for k in range(n)]
        f.add(_limb(P, rs, 7), k=0.05)


# ------------------------------------------------------------------ base
def _ground(R, seed):
    n1, n2 = Noise2(3.0, seed), Noise2(0.9, seed + 1)

    def fn(X, Y, Z):
        q = np.sqrt(X * X + Y * Y)
        fade = np.clip((R - q) / 1.6, 0, 1)
        h = 0.12 + (0.28 * n1(X, Y) + 0.09 * n2(X, Y)) * fade
        for x, y, a in ((-1.6, -3.4, 10), (1.5, -6.4, -14), (-2.2, -8.8, 4)):  # her footprints up to where she stopped
            c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
            u, w = (X - x) * c + (Y - y) * s, -(X - x) * s + (Y - y) * c
            h = h - 0.28 * np.exp(-((u / 0.62) ** 2 + (w / 1.25) ** 2) ** 2)
        return (Z - np.maximum(h, -0.25)) * 0.75
    return Func(fn, (-R, -R, -0.7), (R, R, 1.0))


def _leaf(p0, p1, p2, w, slits, rng):
    """Banana leaf: midrib p0-p1-p2 and two drooping blades, split along the side veins."""
    pick = config.fdm_pick
    mid = _curve([p0, p1, p2], 12)
    t = pick(0.74, 1.2)
    ops = []
    at = np.linspace(0.3, 0.82, slits)
    U = np.linspace(0, 1, 57)
    m = polyline(mid)
    for s in (-1, 1):
        cut = at + rng.uniform(-0.05, 0.05, slits)
        E = []
        for u in U:
            p, d = m(u), m(min(u + 0.03, 1)) - m(max(u - 0.03, 0))
            sd = _n(np.cross(d, (0, 0, 1.0))) * s
            k = w * max(math.sin(math.pi * u ** 0.75), 0) ** 0.5
            k *= 1 - 0.6 * max(np.clip(1 - np.abs(u - cut) / 0.05, 0, 1))
            E.append(p + sd * k + A([0, 0, 0.1 - 0.4 * k]))
        ops += [("add", q, 0.05) for _, q, _ in membrane_ops(lambda u: m(u), lambda u, E=A(E): A([np.interp(u, U, E[:, c]) for c in range(3)]), t, nu=40, nv=2, closed=True)]
    ops.append(("add", _limb(mid[::6], [pick(0.5, 0.58), 0.46, 0.42, 0.4, pick(0.3, 0.5)], 4), 0.1))
    return ops


def _banana(rng):
    c = A([6.9, 5.2, 0])
    ops = [("add", _limb([c - (0, 0, 0.4), c + A([0.1, 0.0, 3.0]), c + A([-0.1, 0.1, 6.4])], [1.35, 1.0, 0.72]), 0.2)]
    for i, a in enumerate((0.3, 2.3, 4.3)):  # overlapping leaf sheaths
        o = A([math.cos(a), math.sin(a), 0])
        ops.append(("add", _limb([c + o * 0.75 - (0, 0, 0.2), c + o * 0.6 + (0, 0, 2.4), c + o * 0.35 + (0, 0, 4.4 + i * 0.5)], [0.75, 0.55, 0.42]), 0.08))
    top = c + A([-0.1, 0.1, 6.0])
    for a, r, z, dz, w in ((-0.95, 5.4, 3.3, -0.6, 1.5), (1.15, 3.3, 4.0, 1.2, 1.35), (2.75, 6.2, 3.8, 1.2, 1.55), (-2.2, 4.4, 2.4, -1.8, 1.35)):
        o = A([math.cos(a), math.sin(a), 0])
        ops += _leaf(top, top + o * r * 0.45 + A([0, 0, z]), top + o * r + A([0, 0, dz]), w, 3, rng)
    ops.append(("add", Cone(top, top + A([0.1, -0.1, 3.6]), 0.55, 0.36), 0.15))  # furled new leaf
    return ops


def _pot(seed):
    """Tipped clay pot with a flared rim, and the salt run out of it."""
    pick = config.fdm_pick
    L = Local((6.4, -5.0, 1.75), rot_matrix(68, 0, -38) @ rot_matrix(0, 0, 0), 1.0)  # mouth down toward the front left
    ops = [("add", L.ell((0, 0, 0), (2.05, 2.05, 1.8)), 0.0), ("add", L.cone((0, 0, 1.3), (0, 0, 2.0), 1.35), 0.25),
           ("add", Torus(L.p((0, 0, 2.15)), L.R[:, 2], 1.25, pick(0.42, 0.55)), 0.12),
           ("sub", L.cone((0, 0, 3.4), (0, 0, pick(1.2, 1.7)), 0.82, pick(0.7, 0.55)), 0.1)]
    for z in (0.45, 0.85):
        r = 2.05 * math.sqrt(1 - (z / 1.8) ** 2)
        ops.append(("sub" if not config.FDM else "add", Torus(L.p((0, 0, z)), L.R[:, 2], r + 0.05, pick(0.1, 0.12)), 0.05))
    m = L.p((0, 0, 1.9))
    fl = _n(L.R[:, 2] * (1, 1, 0))
    nz = Noise3(0.55, seed)
    for q, rx, rz in ((0.0, 1.0, 0.95), (1.3, 1.6, 0.75), (2.5, 1.35, 0.5)):
        e = Ellipsoid(A([m[0], m[1], 0.12]) + fl * q, (rx, rx * 0.85, rz))
        lo, hi = e.bbox()
        ops.append(("add", Func(lambda X, Y, Z, e=e: e(X, Y, Z) + 0.09 * nz(X, Y, Z), lo - 0.1, hi + 0.1), 0.35))
    return ops


def _garlic():
    """String of garlic: bulbs of fat cloves on a plaited stem."""
    pick = config.fdm_pick
    P = _curve([A([-9.4, -2.6, 0.5]), A([-7.9, -4.4, 0.55]), A([-6.6, -6.4, 0.5]), A([-4.4, -7.7, 0.5])], 6)
    ops = []
    for h in (0, math.pi):
        ops.append(("add", _limb([p + 0.22 * A([math.cos(1.6 * i + h), 0.6 * math.cos(1.6 * i + h), math.sin(1.6 * i + h)]) for i, p in enumerate(P)], [pick(0.3, 0.42)] * len(P), 3), 0.05))
    for i, (x, y, a) in enumerate(((-8.6, -4.9, 200), (-7.7, -2.9, 40), (-7.6, -6.6, 220), (-5.7, -5.4, 50), (-5.4, -8.3, 250), (-3.6, -6.8, 60))):
        d = _n(A([math.cos(math.radians(a)), math.sin(math.radians(a)), 0.25]))
        c = A([x, y, 0.72])
        u, w = _n(np.cross(d, (0, 0, 1.0))), None
        w = np.cross(d, u)
        ops.append(("add", Sphere(c, 0.66), 0.0))
        for j in range(6):
            o = u * math.cos(j * math.pi / 3) + w * math.sin(j * math.pi / 3)
            ops.append(("add", Ellipsoid(c + o * 0.42, (0.46, 0.46, 0.74), np.stack([u, w, -d], 1)), 0.04))
        ops.append(("add", Cone(c - d * 0.4, c - d * 1.25, 0.42, pick(0.3, 0.4)), 0.12))
    return ops


def _grass(rng):
    r = config.fdm_pick(0.38, 0.62)
    ops = []
    for x, y in ((-8.0, 5.4), (-6.2, 7.6), (3.8, 8.9), (9.7, 0.6), (-9.9, 1.4), (-1.6, 9.8)):
        for j in range(config.fdm_pick(6, 4)):
            a = 2 * math.pi * j / 6 + rng.uniform(-0.3, 0.3)
            o = A([math.cos(a), math.sin(a), 0])
            z = rng.uniform(1.5, 2.9)
            p = A([x, y, 0.0]) + o * 0.3
            ops.append(("add", _limb([p, p + o * 0.25 + (0, 0, z * 0.6), p + o * rng.uniform(0.6, 1.0) + (0, 0, z)], [r * 1.25, r * 1.1, r * 0.8], 3), 0.1))
    return ops


def build(seed=2207):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    pick = config.fdm_pick
    rng = np.random.default_rng(seed)
    f = Field((-R, -R, -0.7), (R, R, 32.0), config.vox(0.08))
    # ---- lower half
    f.add(_skirt())
    _legs(f)
    f.sub(Ellipsoid((HIP[0], HIP[1], CUT + 0.15), (1.2, 0.85, 0.75)), k=0.15)
    ring = [A([HIP[0] + 1.5 * math.sin(a), HIP[1] - 1.12 * math.cos(a), CUT + 0.05 + 0.2 * math.sin(5 * a) + 0.12 * math.sin(8 * a)]) for a in np.linspace(0, 2 * math.pi, 41)]
    f.add(_limb(ring, [0.36] * 41, 2), k=0.12)
    for o in (0.0, 0.62):  # sash, two turns, and its knot and ends on her left hip
        f.add(_limb([_on_skirt(a, 8.95 + o + 0.1 * math.sin(4 * a + 3 * o), 0.05) for a in np.linspace(-math.pi, math.pi, 49)], [pick(0.36, 0.46)] * 49, 2), k=0.05)
    kn = _on_skirt(1.0, 9.2, 0.4)
    f.add(Ellipsoid(kn, (0.6, 0.55, 0.58)), k=0.08)
    for da, z1 in ((-0.12, 5.6), (0.3, 6.5)):
        f.add(_limb([kn] + [_on_skirt(1.0 + da * t, 9.2 + (z1 - 9.2) * t, 0.3) for t in (0.3, 0.65, 1.0)], [0.36, 0.42, 0.46, pick(0.55, 0.6)]), k=0.05)
    # ---- upper half
    f.add(_torso(False))
    _gore(f)
    f.add(_torso(True), k=0.05)
    for s in (-1, 1):
        f.add(UP.ell((s * 1.0, -1.15, 3.7), (0.95, 0.8, 1.0)), k=0.6)
    f.add(_limb([_on_torso(a, 5.75 - 0.75 * math.cos(a), 0.2) for a in np.linspace(0, 2 * math.pi, 41)], [pick(0.32, 0.45)] * 41, 2), k=0.06)
    # arms: gaunt, with a puffed sleeve torn off above the elbow
    sh = {s: UP.p((s * 2.3, 0.0, 5.0)) for s in (-1, 1)}
    el = {-1: A([-5.4, -2.2, 21.3]), 1: A([5.2, -2.2, 16.9])}
    wr = {-1: A([-5.9, -5.7, 23.9]), 1: A([4.9, -6.0, 15.3])}
    for s in (-1, 1):
        a, b = sh[s], el[s]
        ax = _n(b - a)
        f.add(_limb([a, a * 0.5 + b * 0.5, b], [0.95, 0.82, 0.62]), k=0.4)
        f.add(_limb([b, b * 0.65 + wr[s] * 0.35, wr[s]], [0.62, 0.74, 0.46]), k=0.15)
        f.add(Sphere(b + _n(b - (a + wr[s]) / 2) * 0.25, 0.5), k=0.15)
        u = _n(np.cross(ax, (0, 0, 1.0)))
        v = np.cross(ax, u)
        c = a + ax * 0.75

        def puff(X, Y, Z, c=c, ax=ax, u=u, v=v):
            D = (X - c[0], Y - c[1], Z - c[2])
            p, q, w = (e[0] * D[0] + e[1] * D[1] + e[2] * D[2] for e in (u, v, ax))
            an = np.arctan2(q, p)
            r = np.sqrt(p * p + q * q)
            rr = 1.5 * np.sqrt(np.clip(1 - (w / 1.9) ** 2, 0.02, 1)) + 0.12 * np.sin(9 * an + 0.6 * w)
            return smax((r - rr) * 0.7, w - 1.35 - 0.28 * np.sin(5 * an), 0.15)
        f.add(Func(puff, c - 2.1, c + 2.1), k=0.25)
    f.apply_ops(_claw_hand(wr[-1], (0.1, -0.4, 0.9), (0.2, -0.95, -0.35), 66, 0.32, 1.08, 1))
    f.apply_ops(_claw_hand(wr[1], (-0.1, -0.95, -0.2), (-0.15, 0.1, -1.0), 58, 0.3, 1.0, 1))
    # ---- wings, then the head over them
    for s, lift in ((-1, 0.5), (1, 0.0)):
        f.apply_ops(_wing(s, lift))
    f.add(Cone(UP.p((0, 0.1, 5.6)), HEAD.p((0, 0.6, -0.7)), 0.95, 0.9), k=0.35)
    _hair(f, rng)
    hf = Field(HEAD.c - 3.9, HEAD.c + 3.9, f.h)
    hf.apply_ops(_head_ops())
    f.apply(Func(lambda X, Y, Z: hf.sample(np.stack([q.ravel() for q in np.broadcast_arrays(X, Y, Z)], 1)).reshape(np.broadcast_shapes(X.shape, Y.shape, Z.shape)), HEAD.c - 3.7, HEAD.c + 3.7), k=0.08)
    T = [HEAD.p((0, -0.5, -1.75)), HEAD.p((0, -1.5, -1.75)), HEAD.p((0.1, -2.3, -2.6)), HEAD.p((0.35, -2.2, -4.0)), HEAD.p((-0.2, -2.0, -5.4)), HEAD.p((-0.7, -2.5, -6.7)), HEAD.p((-0.2, -3.2, -7.5)), HEAD.p((0.4, -3.6, -7.0))]
    f.add(_limb(T, [0.5, 0.48, 0.43, 0.4, 0.38, 0.37, 0.35, pick(0.28, 0.45)] if not config.FDM else [0.55] * 8, 6), k=0.08)
    # ---- base
    f.add(_ground(R_top, seed), k=0.1)
    for ops in (_banana(rng), _pot(seed), _garlic(), _grass(rng)):
        g = Field((-R, -R, -0.7), (R, R, 17.0), f.h)
        g.apply_ops(ops)
        sl = (slice(None), slice(None), slice(0, g.d.shape[2]))
        f.d[sl] = -smax(-f.d[sl], -g.d, 0.08)
    X, Y, Z = f.grid()
    q = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, q - np.where(Z < 1.2, R_top - 0.12, R - 0.1)).astype(np.float32)
    f.fill_voids()
    m = f.to_manifold()
    HEAD_TOP = float(HEAD.p((0, 0, 2.2))[2])
    m = bevel_base(META["diam"]) + m.translate((0, 0, H))
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-5:])
        m = max(parts, key=lambda p: p.volume())
    return m.simplify(config.vox(0.004))


def measure_height(m):
    """Crown of the flying head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/manananggal.py",
#  "items": [
#   {"id": "detail:manananggal", "name": "Manananggal", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/manananggal.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["grassland"],
#     "features": ["banana plant", "bat wings", "entrails", "garlic", "long hair", "long tongue", "salt pot", "severed torso", "standing lower half"],
#     "gear": ["torn blouse", "wrap skirt"],
#     "origin": ["philippine"],
#     "pose": ["swooping off her own severed legs, wings raised, claws reaching"],
#     "race": ["manananggal"],
#     "role": ["predator"],
#     "weapons": ["claws", "tongue"]}}
#  ]}
# ///

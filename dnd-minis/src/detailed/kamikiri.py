"""Kamikiri, Small, 25 mm base: the hair-cutter of Japanese folklore. It slips into a house at night and shears off a
sleeper's hair, who notices nothing until morning. The old picture scrolls draw it with a long beak and scissors for hands.

Second detail pass, sculpted from scratch:
- Pose: hunched astride a sleeping woman, one clawed foot on the tatami and one on her quilt. The right shears close on
  a tress it has drawn up from her head; the left shears are thrown up, wide open.
- Head: long hooked beak, parted, with a cut lock hanging from it, bulging eyes under heavy lids, nostril slits, and a
  shock of stiff hair streaming back over the neck.
- Body: gaunt, with ribs, a knobbed spine, hollow belly, spurred elbows and a ragged loincloth; tufted plumage on the
  upper arms and thighs; scaled bird legs with long hooked toes.
- Shears: each hand is two curved blades with bevelled edges, crossing at a rivet and rooted in a horny wrist.
- Base: tatami with a cloth border; futon, flowered quilt and wooden box pillow; the sleeper's hair, one side of it
  already cropped; a paper lantern (andon), a bronze mirror on its stand, a comb and clipped locks.
The tress joins the right shears to the sleeper's head. In FDM the blades and toes are thicker, the locks and tufts thicker and
fewer, the weave coarser, and the nostrils, the lash lines and the pattern on the mirror's back are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.gray_ooze import _curve
from detailed.rusalka import _limb

META = {"name": "Kamikiri", "diam": 25.0, "size": "S", "height": 17.5, "color": (134, 124, 142)}
TAGS = {"category": "monster", "race": "kamikiri", "creature_type": "monstrosity", "role": "thief",
        "weapons": ["scissor-blade hands"], "gear": ["loincloth"], "armor": "none",
        "features": ["bird beak", "scissor hands", "thin body", "cuts hair", "clawed bird feet", "plumage", "sleeping victim",
                     "paper lantern", "bronze mirror"],
        "pose": "hunched astride a sleeper, one pair of shears closing on her hair, the other raised open"}
HEAD_TOP = None
A = np.array
MAT = 0.35  # top of the tatami
HEAD = Local((-0.5, -2.9, 15.6), rot_matrix(12, 0, -40), 1.0)  # face toward -y local, turned to its right
FACE = Local((-3.6, -5.6, 3.55), np.stack([_n(A([0.0, -0.84, -0.54])), _n(A([0.0, -0.54, 0.84])) * -1, A([-1.0, 0, 0])], 1), 1.0)
CHEST = A([-0.1, 0.4, 12.0])
PELVIS = A([0.0, 3.6, 8.7])


# ------------------------------------------------------------------ shears
def _blade(pv, d, n, edge, L, off):
    """Curved scissor blade from the rivet pv along d in the plane with normal n. edge = +1/-1: side of its cutting edge
    along cross(n, d). off: shift along n, so that the two blades pass each other."""
    d, n = _n(d), _n(n)
    v = np.cross(n, d) * edge
    th = config.fdm_pick(0.42, 0.62)
    the = config.fdm_pick(0.34, 0.56)
    c = pv + n * off

    def fn(X, Y, Z):
        q = (X - c[0], Y - c[1], Z - c[2])
        a, b, w = (e[0] * q[0] + e[1] * q[1] + e[2] * q[2] for e in (d, v, n))
        t = np.clip(a / L, 0, 1)
        spine = -0.85 - 0.5 * np.sin(math.pi * np.clip(t * 1.05, 0, 1)) + 1.35 * t ** 3  # back, bowed and swept in to the tip
        cut = 0.62 + 0.1 * np.sin(math.pi * t) - 0.02 * t
        mid = 0.45 * cut + 0.55 * spine
        bev = np.clip((b - mid) / np.maximum(cut - mid, 0.05), 0, 1)
        half = th - (th - the) * bev
        g = smax(smax(b - cut, spine - b, 0.1), a - L * config.fdm_pick(0.97, 0.9), 0.15)
        g = np.maximum(g, -a - 1.2)
        return smax(g * 0.85, np.abs(w) - half, 0.08)
    m = L + 1.0
    return Func(fn, np.minimum(c - 2.6, c + d * m - 1.9), np.maximum(c + 2.6, c + d * m + 1.9))


def _shears(pv, d, n, half, L, wrist):
    """Two blades crossing at a rivet, their tangs running back into a horny knuckled wrist."""
    pick = config.fdm_pick
    d = _n(d)
    n = _n(A(n, float) - d * float(np.dot(n, d)))
    s = np.cross(n, d)
    h = math.radians(half)
    o = pick(0.36, 0.52)
    ops = []
    for e in (-1, 1):
        dd = d * math.cos(h) + s * e * math.sin(h)
        ops.append(("add", _blade(pv, dd, n, -e, L, e * o), 0.0))
        tang = [pv + n * e * o - dd * 0.4, pv - dd * 1.5 + n * e * o * 0.8 - s * e * 0.25, wrist + s * -e * 0.35]
        ops.append(("add", _limb(tang, [0.72, 0.62, 0.62], 5), 0.12))
    for e in (-1, 1):
        ops.append(("add", Cone(pv, pv + n * e * (o + pick(0.62, 0.85)), 0.58, 0.5), 0.03))
        ops.append(("sub", Sphere(pv + n * e * (o + pick(0.62, 0.85) + 0.5), 0.3), 0.03))
    return ops


# ------------------------------------------------------------------ body
def _body(f):
    pick = config.fdm_pick
    P = [PELVIS + A([0, 0.5, -0.5]), PELVIS, PELVIS + A([0, -0.4, 1.6]), CHEST + A([0, 0.5, -0.4]), CHEST + A([0, -0.9, 1.3]), HEAD.p((0, 0.9, -0.6))]
    f.add(Ellipsoid(PELVIS, (1.75, 1.3, 1.2), rot_matrix(30, 0, 0)), k=0.0)
    f.add(_limb(P[1:4], [1.15, 1.0, 1.3]), k=0.4)  # hollow belly
    R = rot_matrix(38, 0, 0)
    T = Local(CHEST, R)
    f.add(T.ell((0, 0, 0), (2.05, 1.6, 2.2)), k=0.5)
    for s in (-1, 1):
        f.add(T.ell((s * 1.35, 0.75, 1.0), (0.95, 0.6, 1.2), rot_matrix(0, s * 18, 0)), k=0.25)  # shoulder blade
        f.add(T.cone((s * 0.2, -1.35, 1.35), (s * 2.1, -0.5, 1.75), pick(0.32, 0.46)), k=0.2)  # collar bone
        for i in range(4):  # ribs, sloping down to the front
            z = 0.95 - 0.55 * i
            pts = []
            for a in np.linspace(0.35, 2.7, 9):
                q = 1.98 * math.sqrt(max(1 - (z / 2.3) ** 2, 0.05))
                pts.append(T.p((s * q * math.sin(a), -0.79 * q * math.cos(a), z - 0.28 * math.cos(a) - 0.1)))
            f.add(_limb(pts, [0.2] + [pick(0.24, 0.28)] * 5 + [0.2], 3), k=0.12)
    # neck, with two tendons
    f.add(_limb(P[3:], [1.2, 0.95, 0.82]), k=0.4)
    # spine: knobs from the neck to the short tail
    S = _curve([CHEST + A([0, 0.5, 2.0]), T.p((0, 1.5, 0.6)), T.p((0, 1.45, -1.0)), PELVIS + A([0, 1.0, 1.4]), PELVIS + A([0, 1.35, 0.3]), PELVIS + A([0, 1.8, -0.7])], 8)
    ln = np.r_[0, np.cumsum(np.linalg.norm(np.diff(S, axis=0), axis=1))]
    for q in np.arange(0.2, ln[-1], 0.92):
        p = A([np.interp(q, ln, S[:, k]) for k in range(3)])
        t = _n(A([np.interp(q + 0.1, ln, S[:, k]) for k in range(3)]) - p + 1e-9)
        b = _n(np.cross(A([1.0, 0, 0]), t))
        b = b if b[1] > 0 else -b
        f.add(Cone(p - b * 0.2, p + b * 0.45 - t * 0.0 + (0, 0, -0.05), 0.42, pick(0.3, 0.5)), k=0.1)
    f.add(_limb([PELVIS + A([0, 0.9, -0.2]), PELVIS + A([0.2, 2.6, -1.4]), PELVIS + A([0.6, 3.9, -1.2])], [0.85, 0.6, pick(0.36, 0.55)]), k=0.25)  # tail stub


def _plumes(f, pts, rs, ln, step, n, q0=0.0, q1=1.0, away=None, lift=0.3):
    """Coat of overlapping pointed tufts lying along a limb, each row staggered against the one above."""
    pick = config.fdm_pick
    Q = _curve(pts, 10)
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))]
    rad = np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs)
    at = lambda q: A([np.interp(q, L, Q[:, k]) for k in range(3)])  # noqa: E731
    for j, q in enumerate(np.arange(q1 * L[-1], q0 * L[-1], -step)):
        c, d = at(q), _n(at(q + 0.1) - at(q - 0.1))
        u = _n(np.cross(d, (0.1, 0.2, 1.0) if abs(d[2]) < 0.9 else (1.0, 0, 0)))
        v = np.cross(d, u)
        r = float(np.interp(q, L, rad))
        for i in range(n):
            a = 2 * math.pi * (i + 0.5 * (j % 2)) / n
            o = u * math.cos(a) + v * math.sin(a)
            if away is not None and float(np.dot(o, away)) > 0.55:
                continue
            l1 = ln * (1 + 0.2 * math.sin(2.3 * i + 1.7 * j))
            b = c + o * (r - 0.12)
            f.add(_limb([b, b + d * l1 * 0.55 + o * lift * 0.7, b + d * l1 + o * lift * 0.75], [0.36, pick(0.42, 0.52), pick(0.3, 0.5)], 3), k=0.05)


def _arm(f, s, el, wr):
    pick = config.fdm_pick
    sh = CHEST + A([s * 2.15, -0.35, 1.35])
    f.add(Sphere(sh, 0.95), k=0.35)
    ax = _n(el - sh)
    f.add(_limb([sh, sh * 0.6 + el * 0.4 + A([0, -0.1, 0.12]), el], [0.82, 0.74, 0.5]), k=0.25)
    f.add(_limb([el, el * 0.68 + wr * 0.32, wr], [0.55, 0.74, pick(0.44, 0.56)]), k=0.12)
    _plumes(f, [sh, sh * 0.6 + el * 0.4, el], [0.85, 0.76, 0.52], 1.9, 0.95, pick(6, 4), 0.0, 0.72, lift=0.1)
    out = _n(ax - _n(wr - el))
    f.add(Cone(el, el + out * 1.5, 0.48, pick(0.3, 0.5)), k=0.12)  # elbow spur
    f.add(Sphere(wr, 0.78), k=0.15)
    d = _n(wr - el)
    for q in (0.72, 0.84):  # horny rings above the wrist
        f.add(Torus(el + (wr - el) * q, d, pick(0.5, 0.52), pick(0.2, 0.24)), k=0.06)


def _leg(f, s, hip, kn, hk, ft, yaw, slope=0.0):
    """Bird leg: lean thigh, knee, scaled shank and three long hooked toes with a spur behind."""
    pick = config.fdm_pick
    f.add(_limb([hip, hip * 0.55 + kn * 0.45 + A([0, 0.1, 0.25]), kn], [1.15, 1.05, 0.62]), k=0.35)
    _plumes(f, [hip, hip * 0.55 + kn * 0.45 + A([0, 0.1, 0.25]), kn], [1.15, 1.05, 0.62], 2.3, 1.05, pick(8, 5), 0.0, 0.72, lift=0.1)
    f.add(Sphere(kn, 0.7), k=0.15)
    f.add(_limb([kn, kn * 0.6 + hk * 0.4 + A([0, 0.25, 0]), hk], [0.62, 0.68, pick(0.44, 0.56)]), k=0.12)
    f.add(Sphere(hk, 0.62), k=0.12)
    f.add(_limb([hk, ft], [pick(0.44, 0.58), pick(0.46, 0.58)]), k=0.1)
    d = _n(ft - hk)
    for q in np.arange(0.2, 0.95, pick(0.15, 0.24)):  # overlapping scutes on the shank
        p = hk + (ft - hk) * q
        f.add(Cone(p + A([0, -0.12, 0]), p + d * 0.34 + A([0, -0.17, 0]), 0.4, 0.52), k=0.02)
    f.add(Sphere(ft, 0.68), k=0.12)
    for a, ln in ((-34, 2.3), (0, 2.75), (34, 2.3), (180, 1.2)):
        r = math.radians(a + yaw)
        u = A([math.sin(r), -math.cos(r), 0])
        g = lambda t, z: ft + u * t + A([0, 0, z + slope * u[1] * t])  # noqa: E731
        w = pick(0.4, 0.56)
        f.add(_limb([ft, g(ln * 0.45, 0.22), g(ln * 0.85, -0.22)], [w * 1.1, w, w], 4), k=0.06)
        for q in ((0.35, 0.6, 0.85) if ln > 2 else (0.7,)):
            f.add(Sphere(g(ln * q, 0.16 - 0.35 * max(q - 0.5, 0)), w * 1.12), k=0.05)
        f.add(_limb([g(ln * 0.85, -0.1), g(ln + 0.35, 0.0), g(ln + 0.95, -0.42)], [w, w * 0.85, pick(0.28, 0.48)], 4), k=0.04)


def _cloth(f):
    """Ragged loincloth: a rolled waist cord and a flap front and back."""
    pick = config.fdm_pick
    R = rot_matrix(-22, 0, 0)
    c = PELVIS + A([0, -0.1, 0.55])
    ring = [c + R @ A([1.72 * math.sin(a), -1.32 * math.cos(a), 0.12 * math.sin(3 * a)]) for a in np.linspace(0, 2 * math.pi, 33)]
    f.add(_limb(ring, [pick(0.34, 0.46)] * 33, 2), k=0.06)
    for y0, y1, z1, w in ((-1.45, -2.0, 4.7, 1.25), (1.35, 1.5, 5.2, 1.2)):
        zt = c[2] - y0 * 0.38

        def fn(X, Y, Z, y0=y0, y1=y1, z1=z1, w=w, zt=zt):
            t = np.clip((zt - Z) / (zt - z1), 0, 1)
            x = X - c[0] - 0.25 * t
            yy = c[1] + y0 + (y1 - y0) * t + config.fdm_pick(1.0, 0.6) * (0.1 + 0.18 * t) * np.sin(3.3 * x + 1.5 * t)
            hem = z1 + 0.5 * np.abs(((x * 0.9 + 0.2) % 1) * 2 - 1)
            g = smax(np.abs(x) - w * (0.8 + 0.35 * t), smax(hem - Z, Z - zt, 0.1), 0.45)
            return smax(g * 0.8, (np.abs(Y - yy) - config.fdm_pick(0.48, 0.78)) * 0.75, 0.1)
        f.add(Func(fn, (-2.1, c[1] + min(y0, y1) - 1, z1 - 0.2), (2.4, c[1] + max(y0, y1) + 1, zt + 0.1)), k=0.1)


def _head_ops():
    L, pick = HEAD, config.fdm_pick
    ops = [("add", L.ell((0, 0.35, 0.3), (1.45, 1.75, 1.4)), 0.0),
           ("add", L.ell((0, -0.75, -0.1), (1.12, 1.1, 1.0)), 0.35)]
    # beak: upper bill arched and hooked, lower bill dropped, a ridge along the top
    up = [L.p(q) for q in ((0, -1.2, 0.15), (0, -2.8, 0.32), (0, -4.6, 0.05), (0, -6.1, -0.65), (0, -6.75, -1.45))]
    lo = [L.p(q) for q in ((0, -1.0, -0.75), (0, -2.6, -1.35), (0, -4.2, -1.85), (0, -5.5, -2.2))]
    ops += [("add", _limb(up, [0.98, 0.76, 0.6, 0.48, pick(0.3, 0.5)]), 0.2),
            ("add", _limb(lo, [0.72, 0.56, 0.46, pick(0.33, 0.5)]), 0.15)]
    ops += [("add", _limb([q + L.R @ A([0, 0, z]) for q, z in zip(up, (0.8, 0.62, 0.45, 0.3, 0.05))], [pick(0.3, 0.4), pick(0.24, 0.36), pick(0.24, 0.36), pick(0.24, 0.36), pick(0.2, 0.34)]), 0.1)]
    for s in (-1, 1):
        ops += [("add", _limb([L.p((s * 0.95, -0.9, -0.35)), L.p((s * 0.62, -2.7, -0.18)), L.p((s * 0.45, -4.6, -0.36)), L.p((s * 0.25, -6.0, -0.98))], [0.26, 0.25, 0.24, 0.2]), 0.08),  # bill edge
                ("sub", L.ell((s * 0.78, -2.35, 0.42), (0.26, 0.48, 0.17), rot_matrix(-8, 0, s * -6)) if not config.FDM else Sphere((0, 0, -50), 0.1), 0.05),  # nostril
                ("sub", L.ell((s * 1.25, -0.85, 0.42), (0.5, 0.72, 0.68)), 0.12),
                ("add", L.sphere((s * 1.12, -0.78, 0.42), 0.74), 0.03),  # eye
                ("sub", L.sphere((s * 1.72, -1.28, 0.42), pick(0.27, 0.3)), 0.03),
                ("add", _limb([L.p((s * 0.55, -1.6, 0.85)), L.p((s * 1.05, -1.3, 1.2)), L.p((s * 1.6, -0.6, 1.2)), L.p((s * 1.65, 0.25, 0.6))], [pick(0.27, 0.4), pick(0.31, 0.46), pick(0.33, 0.46), pick(0.26, 0.4)]), 0.08),  # heavy lid
                ("add", _limb([L.p((s * 0.85, -1.5, -0.12)), L.p((s * 1.45, -1.05, -0.32)), L.p((s * 1.62, -0.2, -0.2))], [pick(0.2, 0.34), pick(0.24, 0.38), pick(0.2, 0.34)]), 0.08)]
        for i in range(3):  # wrinkles from the gape over the cheek
            ops.append(("sub", _limb([L.p((s * 1.0, -0.75, -0.5 - 0.2 * i)), L.p((s * 1.38, 0.1, -0.35 - 0.3 * i)), L.p((s * 1.3, 0.8, -0.2 - 0.35 * i))], [0.09, 0.1, 0.07]), 0.05))
    return ops


def _mane(f, rng):
    """Stiff hair in separate pointed locks, swept back from the brow over the neck."""
    pick = config.fdm_pick
    L = HEAD
    f.add(L.ell((0, 0.75, 0.55), (1.45, 1.55, 1.4)), k=0.15)
    for row, n in enumerate((pick(9, 6), pick(10, 6), pick(8, 5))):
        for i in range(n):
            b = (i / (n - 1) - 0.5) * (2.4, 2.9, 2.5)[row] + rng.uniform(-0.07, 0.07)
            sb, cb = math.sin(b), math.cos(b)
            y0 = (-0.6, 0.6, 1.5)[row] + 0.4 * abs(b)
            ln = rng.uniform(*((3.6, 4.8), (3.8, 5.2), (3.8, 5.4))[row]) * (1 - 0.12 * abs(b))
            rise = (0.95, 0.15, -0.7)[row]
            z0 = (1.35, 1.2, 0.5)[row]
            p0 = A([1.25 * sb, y0, z0 * cb + 0.25])
            u = _n(A([0.55 * sb, 1.0, rise * cb]))
            am = rng.uniform(-0.25, 0.25)
            P = [p0, p0 + u * ln * 0.35 + A([0.15 * sb, 0, 0.3 * cb]), p0 + u * ln * 0.7 + A([am, 0, 0.12 * cb]), p0 + u * ln + A([am * 2, 0, -0.55])]
            f.add(_limb([L.p(q) for q in P], [0.42, pick(0.52, 0.62), pick(0.44, 0.58), pick(0.31, 0.5)], 5), k=0.05)


# ------------------------------------------------------------------ the sleeper
_QY = -5.5


def _quilt_h(X, Y):
    """Top of the quilt over the futon: her body under it, creases and quilted flowers."""
    v = (Y - _QY) / 3.95
    prof = np.sqrt(np.clip(1 - np.abs(v) ** 2.6, 0, 1))
    body = np.exp(-((Y - _QY) / 2.1) ** 2)
    h = 0.55 + prof * (1.05 + body * (1.55 - 0.05 * X + 0.25 * np.sin(0.7 * X + 0.4)))
    h = h + prof * 0.17 * np.sin(1.5 * X + 0.9 * Y + 1.2 * np.sin(0.8 * Y)) * np.clip((X - 0.6) / 2, 0, 1)
    h = h + prof * 0.12 * np.sin(2.6 * (X * 0.5 - Y)) * np.clip((X - 0.6) / 2, 0, 1)
    h = h + 0.3 / (1 + np.exp((X - 1.55 - 0.12 * np.sin(1.7 * Y)) / 0.07))  # border folded back at her chest
    q = np.clip((11.45 - np.sqrt(X * X + Y * Y)) / 2.6, 0, 1)
    h = 0.2 + (h - 0.2) * np.sqrt(1 - (1 - q) ** 2)  # hanging over the edge of the bed
    fx, fy = 3.0, -2.7  # sinking under the foot
    r = np.sqrt((X - fx) ** 2 + (Y - fy) ** 2)
    return h - 0.3 * np.exp(-(r / 1.6) ** 2) + 0.12 * np.exp(-((r - 2.6) / 0.5) ** 2) * np.cos(5 * np.arctan2(Y - fy, X - fx))


def _quilt(R):
    pick = config.fdm_pick
    fl = [(3.3, -7.1), (6.5, -5.4), (5.6, -8.2), (8.6, -3.4), (5.9, -2.9), (3.6, -4.9), (8.5, -5.9)]

    def fn(X, Y, Z):
        h = _quilt_h(X, Y)
        for i, (x, y) in enumerate(fl):  # five-petalled blossoms, printed on the cloth
            r = np.sqrt((X - x) ** 2 + (Y - y) ** 2)
            a = np.arctan2(Y - y, X - x)
            q = 0.62 + 0.3 * np.abs(np.cos(2.5 * a + i))
            h = h + 0.16 * np.clip((q - r) / 0.12, 0, 1) - 0.2 * np.exp(-(r / pick(0.17, 0.25)) ** 2)
        side = np.abs(Y - _QY) - 3.95 - 0.12 * np.sin(1.9 * X)
        return smax(smax((Z + 0.0 - h) * 0.62, side * 0.8, 0.3), -0.1 - X, 0.25)
    return Func(fn, (-0.3, _QY - 4.2, -0.6), (R, _QY + 4.2, 4.2))


def _sleeper(f, rng):
    pick = config.fdm_pick
    # futon and box pillow
    f.add(Box((-1.6, _QY, 0.5), (5.8, 3.5, 0.5), 0.4), k=0.0)
    for x in np.arange(-6.8, 0, pick(1.1, 1.6)):
        f.sub(Cone(A([x, _QY - 4, 1.06]), A([x, _QY + 4, 1.06]), 0.1), k=0.08)
    f.add(Box((-3.9, _QY, 1.25), (0.95, 2.1, 0.65), 0.12), k=0.0)
    for y in (-1.2, 0.0, 1.2):  # lattice panels on the box
        f.sub(Box((-4.9, _QY + y, 1.35), (0.12, 0.42, 0.26), 0.03), k=0.0)
    f.add(_limb([A([-3.8, _QY - 1.9, 2.1]), A([-3.8, _QY, 2.0]), A([-3.8, _QY + 1.9, 2.1])], [0.62, 0.68, 0.62]), k=0.08)
    # neck, shoulders under the collar, the face asleep
    L = FACE
    f.add(Cone(L.p((0, 0.3, -1.2)), A([-0.3, _QY, 2.6]), 0.68, 0.85), k=0.1)
    f.add(Ellipsoid((0.3, _QY, 2.15), (1.15, 2.3, 1.05)), k=0.35)  # shoulders
    for s in (-1, 1):  # crossed collar of her night robe
        f.add(_limb([A([-0.95, _QY + s * 1.0, 2.6]), A([-0.75, _QY + s * 0.75, 3.15]), A([0.0, _QY + s * 0.1, 3.4]), A([0.5, _QY - s * 0.4, 3.3])], [0.34, 0.36, 0.36, 0.36], 4), k=0.05)
    ops = [("add", L.ell((0, 0.35, 0.25), (1.42, 1.6, 1.5)), 0.0), ("add", L.ell((0, -0.3, -0.55), (1.15, 1.12, 1.25)), 0.4),
           ("add", L.cone((0, -1.28, 0.15), (0, -1.62, -0.42), 0.16, 0.24), 0.14),
           ("add", L.ell((0, -1.27, -1.0), (0.42, 0.2, 0.13)), 0.04), ("add", L.ell((0, -1.2, -1.27), (0.34, 0.2, 0.14)), 0.04),
           ("add", L.ell((0, -0.95, -1.6), (0.42, 0.35, 0.3)), 0.2)]
    for s in (-1, 1):
        ops += [("sub", L.ell((s * 0.58, -1.6, 0.1), (0.45, 0.3, 0.28)), 0.15), ("add", L.ell((s * 0.58, -1.08, -0.02), (0.42, 0.3, 0.27)), 0.06)]
        if not config.FDM:  # lash line of the closed eye
            ops.append(("sub", _limb([L.p((s * 0.2, -1.38, -0.05)), L.p((s * 0.58, -1.42, -0.2)), L.p((s * 0.98, -1.2, -0.06))], [0.09] * 3), 0.02))
    f.apply_ops(ops)
    # hair: parted in the middle, long on the far side and spread over the mat, cropped blunt on the near side
    f.add(L.ell((0, 0.75, 0.4), (1.42, 1.4, 1.5)), k=0.04)
    for s in (-1, 1):
        n = pick(11, 6) if s < 0 else pick(6, 5)
        for i in range(n):
            t = i / (n - 1)
            ph = 0.42 + 1.85 * t
            top = L.p((s * 0.13, 0.35 - 1.62 * math.cos(ph), 0.25 + 1.55 * math.sin(ph)))
            mid = L.p((s * 1.05, 0.3 - 1.3 * math.cos(ph), 0.35 + 1.15 * math.sin(ph)))
            side = L.p((s * 1.55, 0.45 - 0.9 * math.cos(ph), -0.55 + 0.75 * math.sin(ph) + 0.25 * t))
            r = pick(0.27 if s < 0 else 0.3, 0.4)
            if s < 0:
                e = A([-5.7 - 0.5 * t, _QY + 2.5 - 0.7 * t, 1.75 - 0.3 * t])
                g = A([-7.0 - 0.9 * t, _QY + 3.2 - 1.6 * t, 0.62])
                P = [top, mid, side, e, g, g + A([-1.1 - rng.uniform(0, 0.8), 1.3 - 1.6 * t + rng.uniform(-0.3, 0.3), -0.05])]
                f.add(_limb(P, [0.27, r, r * 1.1, r * 1.25, r * 1.25, pick(0.27, 0.43)], 5), k=0.04)
            else:
                e = A([-3.35 - 2.0 * t, _QY - 1.72 - 0.3 * math.sin(math.pi * t), 2.75])
                f.add(_limb([top, mid, e, e + A([-0.12 * t, -0.38, -0.95])], [0.27, r, r * 1.1, r * 1.15], 5), k=0.04)
    hd = A([0.9, _QY - 1.7, float(_quilt_h(A(0.9), A(_QY - 1.7))) + 0.55])
    f.add(Ellipsoid(hd + A([0.35, 0, 0.05]), (0.75, 0.62, pick(0.38, 0.55)), rot_matrix(18, 0, 0)), k=0.1)
    for i in range(4):
        o = (i - 1.5) * pick(0.33, 0.36)
        f.add(_limb([hd + A([0, o, 0.1]), hd + A([-0.75, o * 1.1, 0.02]), hd + A([-1.05, o * 1.1, -0.4])], [pick(0.29, 0.4), pick(0.28, 0.42), pick(0.29, 0.45)], 4), k=0.03)


def _bundle(f, path, n, sp, r, twist=0.13, tip=0.75, tail=False):
    """Hank of hair: n strands twisted round a path, drawn to a point where it ends (and also where it starts if tail)."""
    pick = config.fdm_pick
    Q = _curve(path, 6)
    N = len(Q) - 1
    for j in range(n):
        end = N - (j * 2 % 3) * (2 if N > 24 else 1)
        pts = []
        for i in range(end + 1):
            u, v = i / end, twist * i + 2 * math.pi * j / n
            w = sp * (1 - (max(u - tip, 0) / (1 - tip)) ** 2 * 0.65) * ((0.4 + 0.6 * min(u / 0.25, 1)) if tail else 1)
            t = _n(Q[min(i + 1, N)] - Q[max(i - 1, 0)])
            a = _n(np.cross(t, (0.3, 1.0, 0.2)))
            pts.append(Q[i] + (a * math.cos(v) + np.cross(t, a) * math.sin(v)) * w)
        rs = [r if not tail else pick(0.28, 0.46)] + [r] * 5 + [pick(0.3, 0.46)]
        f.add(_limb(pts[::2] + ([pts[-1]] if end % 2 else []), rs, 3), k=0.04)


def _tress(f, top):
    """Lock drawn up from her crown through the right shears, its loose end curling over."""
    pick = config.fdm_pick
    root = FACE.p((0.1, 0.1, 1.35))
    P = [root, root + A([-0.75, 0.05, 1.0]), top + A([0.15, 0, -1.1]), top, top + A([-0.35, -0.15, 1.6]), top + A([0.3, -0.7, 2.5]), top + A([1.15, -1.3, 2.0]), top + A([1.6, -1.5, 1.0])]
    _bundle(f, P, pick(6, 4), pick(0.42, 0.44), pick(0.31, 0.44))


def _beak_lock(f):
    """A severed lock gripped in the beak and tied with a paper cord, both ends hanging."""
    pick = config.fdm_pick
    L = HEAD
    c = L.p((0, -4.0, -0.9))
    s = L.R[:, 0]
    dn = A([0, 0, -1.0])
    P = [c + s * -1.9 + dn * 3.0, c + s * -1.5 + dn * 1.6, c + s * -1.0 + dn * 0.3, c, c + s * 1.0 + dn * 0.3, c + s * 1.5 + dn * 1.8, c + s * 1.25 + dn * 3.4, c + s * 1.8 + dn * 5.0]
    _bundle(f, P, pick(6, 4), pick(0.44, 0.46), pick(0.32, 0.46), tail=True)
    f.add(Ellipsoid(c + s * 1.42 + dn * 1.35, (0.95, 0.95, 0.36), rot_matrix(0, 14, 0)), k=0.04)


# ------------------------------------------------------------------ room
def _tatami(R):
    pick = config.fdm_pick

    def fn(X, Y, Z):
        h = np.zeros(np.broadcast_shapes(X.shape, Y.shape))
        seam = Y - 1.6
        if not config.FDM:  # rush weave: fine ribs broken by the warp
            h = h + 0.05 * np.sin(2 * math.pi * Y / 0.62) + 0.05 * (np.abs(np.sin(math.pi * X / 1.9)) < 0.12)
        else:
            h = h + 0.05 * np.sin(2 * math.pi * Y / 1.5)
        b = np.abs(np.abs(seam) - 0.75) < 0.66  # cloth borders of the two mats
        pat = (np.abs(((X / 1.3) % 1) - 0.5) * 1.3 + np.abs(np.abs(seam) - 0.75)) < 0.4
        h = np.where(b, 0.1 + pick(0.12, 0.14) * pat, h)
        h = h - 0.4 * np.exp(-(seam / 0.11) ** 2)
        h = MAT + h * np.clip((R - 0.25 - np.sqrt(X * X + Y * Y)) / 0.4, 0, 1)
        return (Z - h) * 0.75
    return Func(fn, (-R, -R, -0.7), (R, R, 0.9))


def _andon():
    """Standing paper lantern: lacquered frame, bellied paper, drawer in the foot and a carrying loop."""
    pick = config.fdm_pick
    L = Local((5.6, 5.9, MAT), rot_matrix(0, 0, -22), 0.88)
    w, p = 1.75, pick(0.38, 0.62)
    ops = [("add", L.box((0, 0, 0.55), (2.1, 2.1, 0.75), 0.12), 0.0), ("add", L.box((0, 0, 1.35), (2.3, 2.3, 0.2 if not config.FDM else 0.35), 0.08), 0.0),
           ("sub", L.box((0, -2.15, 0.62), (1.35, 0.16, 0.42), 0.02), 0.0), ("add", L.box((0, -1.99, 0.62), (1.22, 0.14, 0.32), 0.03), 0.0),
           ("add", L.sphere((0, -2.14, 0.62), pick(0.26, 0.34)), 0.03),
           ("add", L.box((0, 0, 4.7), (1.6, 1.6, 3.3), 0.1), 0.0)]
    for sx in (-1, 1):
        for sy in (-1, 1):
            ops.append(("add", L.box((sx * w, sy * w, 4.8), (p, p, 3.6), 0.05), 0.0))
    for z in (1.75, 4.05, 6.1, 8.1):
        for q in ((0, -w), (0, w), (-w, 0), (w, 0)):
            t = pick(0.34, 0.58) if z in (4.05, 6.1) else p
            ops.append(("add", L.box((q[0], q[1], z), (w if q[0] == 0 else t, w if q[1] == 0 else t, t), 0.04), 0.0))
    for q in ((0, -w), (0, w), (-w, 0), (w, 0)):
        ops.append(("add", L.box((q[0], q[1], 5.0), ((pick(0.34, 0.56),) * 2) + (3.2,), 0.04), 0.0))
    ops.append(("add", L.box((0, 0, 8.05), (1.7, 1.7, 0.25), 0.05), 0.0))
    ops.append(("sub", L.cone((0, 0, 7.6), (0, 0, 9.5), 1.05), 0.05))
    ops.append(("add", _limb([L.p(q) for q in ((-w, 0, 8.0), (-1.55, 0, 9.5), (0, 0, 10.4), (1.55, 0, 9.5), (w, 0, 8.0))], [pick(0.36, 0.52)] * 5, 6), 0.05))
    return ops


def _mirror():
    """Round bronze mirror leaning on a lacquer stand; cranes' roundel and rim on its back."""
    pick = config.fdm_pick
    L = Local((-6.4, 6.3, MAT), rot_matrix(0, 0, 26))
    M = Local(L.p((0, 0.1, 3.75)), L.R @ rot_matrix(-14, 0, 0))
    ops = [("add", L.box((0, 0.3, 0.3), (1.9, 1.35, 0.4), 0.1), 0.0),
           ]

    def disc(X, Y, Z):
        q = (X - M.c[0], Y - M.c[1], Z - M.c[2])
        x, y, z = (M.R[0, i] * q[0] + M.R[1, i] * q[1] + M.R[2, i] * q[2] for i in range(3))
        r = np.sqrt(x * x + z * z)
        a = np.arctan2(z, x)
        half = np.where(r > 1.85, pick(0.56, 0.74), pick(0.44, 0.74))
        back = pick(0.15, 0.0) * (np.abs(r - 1.15 - 0.22 * np.cos(6 * a)) < 0.17) + 0.18 * (r < 0.36)
        return smax((r - 2.25) * 0.9, np.maximum(y - half - back, -y - half) * 0.75, 0.08)
    ops.append(("add", Func(disc, M.c - 2.6, M.c + 2.6), 0.0))
    ops.append(("add", M.cone((0, 0, -2.0), (0, 0, -3.5), pick(0.5, 0.6)), 0.05))  # handle
    for s in (-1, 1):  # stand: two curled arms
        ops.append(("add", _limb([L.p((s * 1.45, 0.9, 0.4)), L.p((s * 1.3, 0.85, 1.6)), L.p((s * 1.5, 0.35, 2.6)), L.p((s * 1.75, -0.35, 2.5))], [0.42, pick(0.38, 0.6), pick(0.38, 0.6), pick(0.38, 0.6)]), 0.05))
    ops.append(("add", L.cone((-1.35, 0.85, 1.5), (1.35, 0.85, 1.5), pick(0.36, 0.52)), 0.05))
    return ops


def _litter(f, rng):
    """Comb and clipped locks on the mats."""
    pick = config.fdm_pick
    L = Local((-1.2, 8.6, MAT + 0.12), rot_matrix(0, 0, 14))
    f.add(L.ell((0, 0.35, 0), (1.75, 0.85, 0.42)), k=0.0)
    f.sub(L.box((0, -0.55, 0.6), (2.0, 0.5, 0.6)), k=0.0)  # above the mat only
    f.add(L.box((0, -0.42, -0.06), (1.62, 0.68, 0.3), 0.06), k=0.0)
    n = pick(7, 2)
    for i in range(n):  # gaps between the teeth
        x = pick(1.35, 0.66) * (2 * i / (n - 1) - 1)
        f.sub(L.box((x, -0.7, 0.36), (pick(0.09, 0.14), 0.62, 0.24), 0.02), k=0.0)
    f.add(Cone(L.p((-1.55, 0.02, 0)), L.p((1.55, 0.02, 0)), 0.3), k=0.03)
    for x, y, a, ln in ((-8.3, -1.0, 40, 1.5), (-1.7, 5.7, 200, 1.4), (2.3, 6.6, 100, 1.2), (-9.3, 2.2, 95, 1.2), (8.8, 0.6, 100, 1.2), (2.6, 9.4, 170, 1.3)):
        t = math.radians(a)
        u, v = A([math.cos(t), math.sin(t), 0]), A([-math.sin(t), math.cos(t), 0])
        c = A([x, y, MAT + 0.12])
        c = c + A([0, 0, 0.14])
        _bundle(f, [c - u * ln * 1.2, c - u * ln * 0.4 + v * 0.45, c + u * ln * 0.4 - v * 0.1, c + u * ln * 1.3 + v * 0.55], pick(4, 3), pick(0.3, 0.36), pick(0.29, 0.42), tail=True)


def build(seed=6464):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    f = Field((-R, -R, -0.7), (R, R, 27.0), config.vox(0.085))
    # ---- the creature
    _body(f)
    zf = float(_quilt_h(A(3.2), A(-2.5)))
    _leg(f, -1, PELVIS + A([-1.1, 0, -0.2]), A([-4.9, 0.6, 7.7]), A([-4.6, 4.0, 3.9]), A([-5.0, 2.1, MAT + 0.5]), -14)
    _leg(f, 1, PELVIS + A([1.1, 0, -0.2]), A([4.7, -0.4, 9.0]), A([4.2, 2.0, 5.6]), A([3.2, -1.9, zf + 0.42]), 12, 0.0)
    _cloth(f)
    elr, wrr = A([-7.1, 2.6, 12.6]), A([-9.1, -0.2, 10.4])
    ell, wrl = A([6.7, 1.2, 13.4]), A([7.0, -0.8, 17.0])
    _arm(f, -1, elr, wrr)
    _arm(f, 1, ell, wrl)
    _mane(f, rng)
    f.apply_ops(_head_ops())
    # ---- the sleeper and the room
    g = Field((-R, -R, -0.7), (R, R, 12.0), f.h)
    g.add(_tatami(R_top))
    g.apply_ops(_andon())
    g.apply_ops(_mirror())
    _litter(g, rng)
    _sleeper(g, rng)
    g.add(_quilt(R), k=0.05)
    sl = (slice(None), slice(None), slice(0, g.d.shape[2]))
    f.d[sl] = -smax(-f.d[sl], -g.d, 0.1)
    # ---- shears, and the hair they cut
    dr = _n(A([0.62, -0.72, -0.42]))
    pr = wrr + dr * 2.0
    f.apply_ops(_shears(pr, dr, (0.1, -0.45, 0.9), 17, 6.0, wrr))
    dl = _n(A([0.0, -0.22, 1.0]))
    f.apply_ops(_shears(wrl + dl * 2.0, dl, (0.1, -1.0, -0.1), 27, 6.4, wrl))
    _tress(f, pr + dr * 2.7)
    _beak_lock(f)
    # ---- trim to the base
    X, Y, Z = f.grid()
    q = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = smax(f.d, q - np.where(Z < 4.5, R_top - 0.12, R - 0.1), 0.12).astype(np.float32)
    f.fill_voids()
    m = bevel_base(META["diam"]) + f.to_manifold().translate((0, 0, H))
    HEAD_TOP = float(HEAD.p((0, 0.3, 1.75))[2])
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-5:])
        m = max(parts, key=lambda p: p.volume())
    return m.simplify(config.vox(0.004))


def measure_height(m):
    """Crown of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kamikiri.py",
#  "items": [
#   {"id": "detail:kamikiri", "name": "Kamikiri", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 17.5, "preview": "dnd-minis/previews/detail/kamikiri.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["urban"],
#     "features": ["bird beak", "bronze mirror", "clawed bird feet", "cuts hair", "paper lantern", "plumage", "scissor hands", "sleeping victim", "thin body"],
#     "gear": ["loincloth"],
#     "origin": ["japanese"],
#     "pose": ["hunched astride a sleeper, one pair of shears closing on her hair, the other raised open"],
#     "race": ["kamikiri"],
#     "role": ["thief"],
#     "weapons": ["scissor-blade hands"]}}
#  ]}
# ///

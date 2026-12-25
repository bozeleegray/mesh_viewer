"""Barlgura, Large, 50 mm base (#1103): a six-fingered ape demon of the Abyss coming over a fallen tree.

It has just landed from a leap. The left hand is clamped on the trunk, claws through the bark; the right arm is flung
up and back for a blow, all six fingers spread. The head is thrust forward between the shoulders, roaring.

Head: low skull with a crest of hair, a heavy scowling brow over small deep eyes, broad cheek pads, a flat nose with
flared nostrils, wrinkles up the muzzle, and a gaping mouth with two boar-like tusks, fangs, a tooth row and a tongue.
Body: barrel chest with bare pectorals and belly, arms longer than the legs, short bowed legs with grasping feet. Every
hand has five fingers and a thumb, every foot five toes and a thumb-like big toe.
Fur: overlapping locks combed down the back, shoulders, arms, flanks and thighs, longest on the forearms and nape.

Base (earth): the trunk with furrowed bark, a splintered end, a broken branch and claw furrows; an adventurer's
stoved-in kettle hat, a snapped spear, stones and toadstools.

No SRD stat block, so the base is engraved with the name only. Size (Large), type and home plane (Abyss), climbing and
the leap are from the summary at https://www.aidedd.org/monster/barlgura; the pose and scene are original.

FDM: surfaces grow by 0.12 mm, lock tips, claws and teeth are blunter, the claw furrows are wider, the splinters of
the trunk are shorter, and the tendons and pupils are left out.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, OpList, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed import loft
from detailed.loft import cord, muscle
from detailed.undead import Tube, ik, spline

META = {"name": "Barlgura", "diam": 50.0, "size": "L", "height": 33.0, "color": (186, 112, 74)}
TAGS = {"category": "monster", "race": "barlgura", "creature_type": "fiend", "role": "brute",
        "weapons": ["claws", "tusks"], "gear": ["kettle hat", "broken spear"], "armor": "none",
        "features": ["shaggy fur", "tusks", "six fingers", "long arms", "claws", "roaring", "fallen tree"],
        "pose": "one hand clamped on a fallen tree, the other arm flung up to strike"}
HEAD_TOP = None
GROW = 0.12  # the FDM field grows by this much (mm)
UP = np.array([0, 0, 1.0])


def _tip(r):
    return config.fdm_pick(r, max(r, 0.5 - GROW))


def lock(*a, **k):
    """loft.lock with a tip thick enough for the resin limit."""
    q = loft.lock(*a, **k)
    q.r = np.maximum(q.r, config.fdm_pick(0.33, 0.47))
    return q


def _horn(f, pts, r0, r1, k=0.1, p=1.8, n=6):
    """Claw, tusk or tooth: a smooth taper through pts."""
    q = spline(pts, n)
    f.add(Tube(q, r0 + (_tip(r1) - r0) * np.linspace(0, 1, len(q)) ** p, exact=True), k)


def _digit(f, b, d, n, ln, r, curl):
    """Finger from the knuckle b along d, bending toward n by `curl` radians at each of its joints, then a claw."""
    p, a = np.asarray(b, float), 0.0
    pts = [p]
    for c, l_ in zip(curl, (0.46, 0.32, 0.22)):
        a += c
        p = p + (d * math.cos(a) + n * math.sin(a)) * ln * l_
        pts.append(p)
    rs = [r * 1.05, r, r * 0.92, r * 0.86]
    for i in range(3):
        f.add(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), 0.12)
        f.add(Sphere(pts[i] - n * r * 0.12, rs[i] * 1.1), 0.12)  # knuckle
    e = d * math.cos(a) + n * math.sin(a)
    e2 = d * math.cos(a + 0.9) + n * math.sin(a + 0.9)
    o = d * -math.sin(a) + n * math.cos(a)
    f.add(Sphere(pts[3], rs[3] * 1.04), 0.1)
    _horn(f, [pts[3] - o * r * 0.2, pts[3] + e * r * 2.0 - o * r * 0.1, pts[3] + e * r * 2.9 + e2 * r * 1.4], r * 0.72, 0.34, 0.03, 1.9)


def _hand(f, wr, d, n, inner, s, curl, spread, thumb):
    """Hand of five fingers and a thumb. d: finger direction, n: palm side, inner: the thumb's side."""
    d = _n(d)
    n = _n(np.asarray(n, float) - d * float(np.dot(n, d)))
    w = _n(np.cross(d, n))
    w = w if w @ np.asarray(inner, float) > 0 else -w
    M = np.stack([w, n, d], 1)
    M[:, 0] *= np.sign(np.linalg.det(M))
    f.add(Ellipsoid(wr + d * 1.7 * s, (2.45 * s, 1.15 * s, 2.3 * s), M), 0.7)
    f.add(Ellipsoid(wr + d * 1.0 * s + w * 1.5 * s + n * 0.5 * s, (0.95 * s, 0.9 * s, 1.5 * s), M), 0.4)  # ball of the thumb
    for i in range(5):
        u = (i - 2) / 2.0  # +1 is the finger next to the thumb
        b = wr + (d * (3.15 - 0.45 * u * u) + w * 2.15 * u) * s
        e = _n(d + w * spread * u)
        nn = _n(n - e * float(n @ e))
        ln = (4.9 - 0.75 * u * u) * s
        if n @ n and not config.FDM:  # tendon over the back of the hand
            f.add(Cone(wr + d * 0.5 * s + w * 0.6 * u * s - n * 0.8 * s, b - n * 0.35 * s, 0.34 * s, 0.42 * s), 0.3)
        _digit(f, b, e, nn, ln, 0.74 * s, [c * (1 + 0.12 * math.sin(3.0 * i + 1)) for c in curl])
    e = _n(w * thumb[0] + d * thumb[1] + n * thumb[2])
    nn = _n(n * 0.6 + d * 0.8 - e * float((n * 0.6 + d * 0.8) @ e))
    _digit(f, wr + (d * 1.0 + w * 2.0 + n * 0.3) * s, e, nn, 3.6 * s, 0.84 * s, (0.05, 0.3, 0.35))


def _bark(a, b, r, nz, seed):
    """Fallen trunk from a to b: furrowed bark, a splintered end at b."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    ax, L = _n(b - a), float(np.linalg.norm(b - a))
    e1 = _n(np.cross(ax, UP))
    e2 = np.cross(e1, ax)
    rng = np.random.default_rng(seed)
    ph = rng.uniform(0, 6.28, 5)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        q = [X - a[0], Y - a[1], Z - a[2]]
        t = sum(q[i] * ax[i] for i in range(3))
        u, v = (sum(q[i] * e[i] for i in range(3)) for e in (e1, e2))
        rr, th = np.sqrt(u * u + v * v), np.arctan2(v, u)
        wob = 0.9 * nz(X * 0.55, Y * 0.55, Z * 0.55)
        ridge = np.abs(np.sin(7.5 * th + wob * 1.7 + 0.22 * t))
        cross = np.clip(1 - np.abs(np.sin(0.62 * t + 2.0 * np.sin(3 * th + ph[0]) + wob)) / 0.16, 0, 1)
        rad = r * (1 + 0.05 * np.sin(0.4 * t + ph[1])) + 0.42 * np.minimum(ridge * 1.6, 1) - 0.25 * cross
        side = (rr - rad) * 0.72
        jag = config.fdm_pick(1.9, 0.4) * nz(u * 0.85 + ph[2], v * 0.85, t * 0.06) + config.fdm_pick(0.8, 0.0) * nz(u * 1.9, v * 1.9 + ph[3], t * 0.06) + 0.25 * u
        end = (t - (L - 1.6 + jag)) * 0.55
        rings = 0.13 * np.sin(rr * 5.2)
        return np.maximum(np.maximum(side, end), -t + 0.0 + rings)
    m = r + 1.3
    return Func(fn, np.minimum(a, b) - m, np.maximum(a, b) + m)


def _coat(f, snap, rng, a, b, rows, n, flow, L, w, rmax, skip=None, droop=0.5, lift=0.3):
    """Locks over a limb or trunk along a-b. Each root is found by walking out from the axis on the snapshot field."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    ax = _n(b - a)
    e1 = _n(np.cross(ax, [0.31, 0.9, 0.2]))
    e2 = np.cross(ax, e1)
    for i in range(rows):
        for j in range(n):
            t = (i + 0.5 + rng.uniform(-0.28, 0.28)) / rows
            th = 2 * math.pi * (j + 0.5 * (i % 2) + rng.uniform(-0.2, 0.2)) / n
            d = e1 * math.cos(th) + e2 * math.sin(th)
            o = a + (b - a) * t
            if skip is not None and skip(t, d):
                continue
            p = snap.surface_point(o, d, t_max=rmax)
            if p is None:
                continue
            g = np.array([snap.sample([p + v * 0.35])[0] - snap.sample([p - v * 0.35])[0] for v in np.eye(3)])
            nr = _n(g)
            fl = np.asarray(flow, float)
            if nr @ d < 0.35:  # the ray came out through another part of the body
                continue
            tg = _n(fl) - nr * float(_n(fl) @ nr)
            if np.linalg.norm(tg) < 0.5:  # the coat would stand on end here: let it hang instead
                tg = tg - (UP - nr * nr[2]) * 0.8
            tg = _n(tg + 1e-6)
            if snap.sample([p + nr * 1.0 + tg * 1.0])[0] < 0.2:  # no room: the root is in a fold
                continue
            ln = L * rng.uniform(0.8, 1.2)
            bend = _n(tg - UP * droop - nr * 0.12 + rng.normal(0, 0.12, 3))
            f.add(lock(p - nr * 0.3, tg + nr * lift, ln, w * rng.uniform(0.85, 1.15), np.cross(nr, tg), bend, t=0.4, wob=rng.uniform(-0.09, 0.09)), 0.08)


def build(seed=1103):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    f = Field((-R_b - 0.4, -R_b - 0.4, H - 0.7), (R_b + 0.4, R_b + 0.4, H + 53.0), config.vox(config.fdm_pick(0.18, 0.18)))
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    rng = np.random.default_rng(seed)
    nz = Noise3(1.0, seed)
    stone = lambda X, Y, Z: 0.22 * nz(X * 0.5, Y * 0.5, Z * 0.5) + 0.09 * nz(X * 1.5, Y * 1.5, Z * 1.5)  # noqa: E731

    # ---- trunk: a barrel chest over a narrow pelvis, leaning forward
    pelvis, belly, chest = P(0.3, 6.6, 13.6), P(0.2, 3.6, 17.6), P(-0.3, 0.0, 23.2)
    Mc = rot_matrix(28, -7, -9)
    C = Local(chest, Mc)
    ops = OpList()
    ops.add(Ellipsoid(pelvis, (4.8, 4.2, 4.0)))
    ops.add(Ellipsoid(belly, (5.6, 5.2, 5.2)), 1.6)
    ops.add(C.ell((0, 0, 0), (7.4, 5.6, 6.0)), 1.8)
    ops.add(C.ell((0, 2.2, 3.0), (6.4, 4.0, 3.6)), 1.4)  # hump of the shoulders
    for sx in (-1, 1):
        ops.add(C.ell((sx * 2.75, -4.1, 1.5), (3.0, 1.9, 2.35), rot_matrix(0, sx * 14, 0)), 0.45)  # pectorals
        ops.add(C.ell((sx * 6.2, 1.4, -0.4), (2.0, 3.4, 4.6)), 1.0)
        for i in range(3):
            ops.add(C.ell((sx * 1.35, -5.0 + 0.3 * i, -2.2 - 2.0 * i), (1.4, 1.2, 1.05)), 0.45)
        for i in range(3):  # ribs showing at the flank
            ops.add(Tube(spline([C.p((sx * 7.2, -0.6, -0.6 - 1.4 * i)), C.p((sx * 5.6, -3.7, -1.5 - 1.4 * i)), C.p((sx * 3.4, -4.7, -1.1 - 1.5 * i))], 5), [0.5] * 11), 0.5)

    # ---- legs: short and bowed
    feet = {-1: (P(-9.3, 4.2, 2.5), (-0.55, -1.0, 0)), 1: (P(9.6, 2.4, 2.5), (0.5, -1.0, 0))}
    legs = {}
    for sx in (-1, 1):
        an, toe = feet[sx]
        hip = pelvis + [sx * 3.4, -0.4, -0.6]
        kn = P(sx * 11.0, -0.6 + 1.0 * (sx < 0), 10.4)
        legs[sx] = (hip, kn, an)
        ops.add(muscle(hip - _n(kn - hip) * 1.5, kn + _n(kn - hip) * 0.6, 3.4, 3.1), 1.0)
        ops.add(Cone(hip, kn, 3.1, 2.1), 0.8)
        ops.add(Sphere(kn, 2.15), 0.5)
        ops.add(Cone(kn, an, 1.9, 1.45), 0.4)
        ops.add(muscle(kn + [0, 0.8, -0.2], an + [0, 0.7, 1.5], 1.9, 2.0), 0.5)

    # ---- arms, longer than the legs
    wrL, wrR = P(11.4, -6.6, 8.9), P(-17.2, -3.2, 37.2)
    shL, shR = C.p((8.0, -0.2, 2.6)), C.p((-7.9, 0.0, 3.4))
    arms = {}
    for sx, sh, wr, pole in ((1, shL, wrL, (1.0, 0.5, 0.15)), (-1, shR, wrR, (-1.0, 0.9, -0.5))):
        el = ik(sh, wr, 10.4, 10.6, pole)
        arms[sx] = (sh, el, wr)
        u, v = _n(el - sh), _n(wr - el)
        ops.add(Sphere(sh, 3.5), 1.2)
        ops.add(muscle(sh - u * 2.6, sh + u * 5.4, 3.3, 3.2), 0.6)
        ops.add(Cone(sh, el, 2.7, 1.9), 0.6)
        fr = _n(v - u * (v @ u))
        ops.add(muscle(sh + u * 2.5 + fr * 1.1, el - u * 0.6 + fr * 0.8, 1.9, 1.8), 0.35)  # biceps
        ops.add(muscle(sh + u * 2.5 - fr * 1.2, el - u * 0.4 - fr * 0.7, 2.0, 1.8), 0.35)  # triceps
        ops.add(Sphere(el - fr * 0.4, 2.05), 0.4)
        ops.add(Cone(el, wr, 2.1, 1.45), 0.5)
        ops.add(muscle(el - v * 0.4, el + v * 7.0, 2.6, 2.5), 0.5)
    # neck
    hc = P(-0.6, -9.2, 27.6)
    ops.add(Cone(C.p((0, 0.4, 3.6)), hc + [0, 2.0, 0.2], 4.4, 3.3), 1.2)
    f.apply_ops(ops.ops)
    snap = Field(f.lo, f.lo + f.h * (f.n - 1), f.h)
    snap.d = f.d.copy()

    # ---- fur
    front = lambda d: float((Mc.T @ d)[1])  # noqa: E731
    down = C.R @ np.array([0, 0.15, -1.0])
    _coat(f, snap, rng, C.p((0, 0.8, 5.0)), belly + [0, 1.2, 0], 8, 24, down, 4.8, 0.78, 9.5, lambda t, d: front(d) < -0.05)
    _coat(f, snap, rng, belly + [0, 0.8, 1.0], pelvis + [0, 0.4, -1.5], 5, 20, (0, 0.2, -1), 4.2, 0.75, 7.0, lambda t, d: d[1] < -0.35)
    for sx in (-1, 1):
        sh, el, wr = arms[sx]
        u, v = _n(el - sh), _n(wr - el)
        inn = np.array([-sx, 0, 0.0])
        _coat(f, snap, rng, sh - u * 0.6, el - u * 0.5, 5, 13, u, 4.6, 0.75, 4.6, lambda t, d: d @ inn > 0.6)
        for i in range(44):  # cap of the shoulder
            d = _n(np.array([0.7, -0.15, 0.8] if sx > 0 else [-0.25, -0.75, 0.55]) + rng.normal(0, 0.45, 3))
            p = snap.surface_point(sh, d, t_max=7.5)
            if p is not None:
                tg = _n(u - UP * 0.3 + d * 0.1 - d * float((u - UP * 0.3) @ d))
                f.add(lock(p - d * 0.3, tg + d * 0.3, rng.uniform(3.6, 4.8), 0.75, np.cross(d, tg), _n(tg - UP * 0.4 - d * 0.2), t=0.4), 0.08)
        # the ape's forearm hair: long, and hanging where the arm is raised
        _coat(f, snap, rng, el - v * 0.8, wr - v * 1.2, 6, 12, v if sx > 0 else -v * 0.4 - UP * 0.6, 4.6, 0.75, 3.9, droop=0.6 if sx > 0 else 1.0, lift=0.3)
        hip, kn, an = legs[sx]
        _coat(f, snap, rng, hip + _n(kn - hip) * 1.0, kn, 4, 13, _n(kn - hip) * 0.5 - UP * 0.7, 4.0, 0.72, 4.3, lambda t, d: d @ inn > 0.75)
        _coat(f, snap, rng, kn + (an - kn) * 0.12, an - (an - kn) * 0.12, 3, 11, an - kn, 3.6, 0.7, 3.4)
    # nape and mane, standing up a little
    _coat(f, snap, rng, hc + [0, 2.6, 0.6], C.p((0, 1.6, 4.2)), 4, 17, (0, 1.0, -0.15), 5.2, 0.85, 7.0, lambda t, d: d[2] < -0.35, droop=0.35, lift=0.55)

    # ---- hands
    _hand(f, wrL, (0.12, -1.0, -0.12), (0, -0.1, -1.0), (-1.0, 0, 0), 1.0, (0.2, 0.55, 0.5), 0.3, (1.0, 0.45, 0.35))
    vR = _n(arms[-1][2] - arms[-1][1])
    _hand(f, wrR, _n(vR * 0.5 + [0.1, 0.25, 1.0]), (0.2, -1.0, 0.1), (1.0, 0, 0), 1.06, (0.05, 0.38, 0.42), 0.55, (1.0, 0.55, 0.35))

    # ---- feet: five toes and an opposed big toe
    for sx in (-1, 1):
        an, toe = feet[sx]
        d = _n(toe)
        w = _n(np.cross(UP, d))
        w = w if w[0] * sx < 0 else -w  # inner side
        g = an - UP * (an[2] - H - 1.15)
        f.add(Ellipsoid(g - d * 0.6 + UP * 0.35, (1.75, 1.75, 1.35)), 0.6)
        M = np.stack([np.cross(d, UP), d, UP], 1)
        f.add(Ellipsoid(g + d * 1.7, (2.25, 2.7, 1.05), M), 0.6)
        for i in range(5):
            q = (i - 2) / 2.0
            e = _n(d + w * 0.28 * q)
            _digit(f, g + d * (3.6 - 0.4 * q * q) + w * 1.9 * q + UP * 0.05, e, -UP, 3.1 - 0.4 * q * q, 0.72, (-0.12, 0.3, 0.2))
        e = _n(w + d * 0.45)
        _digit(f, g + w * 1.5 + d * 0.5, e, -UP, 3.2, 0.85, (-0.05, 0.2, 0.2))

    # ---- head
    Mh = rot_matrix(4, 6, -10)
    K = Local(hc, Mh, 1.12)
    h = OpList()
    h.add(K.ell((0, 0.6, 0.9), (3.5, 3.7, 3.2)))
    h.add(K.cone((0, -0.8, 3.2), (0, 2.6, 3.6), 1.0, 1.3), 0.9)  # sagittal crest
    for sx in (-1, 1):
        h.add(K.ell((sx * 3.3, -0.9, -0.7), (1.0, 0.85, 2.2), rot_matrix(0, sx * -10, sx * 24)), 0.5)  # cheek pads
    h.add(K.ell((0, -2.7, -0.7), (2.45, 2.3, 1.65)), 0.6)  # upper muzzle
    jaw = rot_matrix(27, 0, 0)
    h.add(K.ell((0, -1.9, -4.15), (2.5, 2.9, 1.15), jaw), 0.4)  # dropped lower jaw
    h.add(K.ell((0, -3.6, -5.0), (1.7, 1.1, 1.0), jaw), 0.4)  # chin
    for sx in (-1, 1):
        h.add(K.cone((sx * 2.5, 0.2, -1.0), (sx * 2.2, -0.9, -3.8), 1.15, 1.0), 0.4)
    h.sub(K.ell((0, -3.6, -2.7), (1.95, 3.0, 1.25), rot_matrix(13, 0, 0)), 0.2)  # mouth
    h.add(K.ell((0, -2.7, -3.55), (0.95, 1.9, 0.42), jaw), 0.15)  # tongue
    f.apply_ops(h.ops)
    # lips, brow, eyes, nose
    f.add(Tube(spline([K.p((-2.05, -2.7, -1.75)), K.p((-1.45, -4.3, -1.3)), K.p((0, -4.95, -1.1)), K.p((1.45, -4.3, -1.3)), K.p((2.05, -2.7, -1.75))], 6), [0.42] * 25), 0.2)
    f.add(Tube(spline([K.p((-2.05, -2.4, -3.2)), K.p((-1.75, -4.1, -4.1)), K.p((0, -4.75, -4.4)), K.p((1.75, -4.1, -4.1)), K.p((2.05, -2.4, -3.2))], 6), [0.45] * 25), 0.2)
    for sx in (-1, 1):
        f.sub(K.ell((sx * 1.4, -3.05, 1.35), (0.95, 0.8, 0.62), rot_matrix(0, sx * -14, 0)), 0.15)
        f.add(K.sphere((sx * 1.4, -2.95, 1.22), 0.62), 0.04)
        f.add(K.ell((sx * 1.42, -3.15, 0.66), (0.8, 0.45, 0.24), rot_matrix(0, sx * -8, 0)), 0.1)  # lower lid
        f.add(Tube(spline([K.p((sx * 0.2, -3.3, 1.8)), K.p((sx * 1.35, -3.1, 2.4)), K.p((sx * 2.7, -1.95, 2.6))], 6), np.linspace(0.8, 0.75, 13)), 0.9)  # brow
        if not config.FDM:
            f.sub(K.sphere((sx * 1.33, -3.62, 1.2), 0.2), 0.03)  # pupil
        f.add(K.ell((sx * 0.72, -4.3, 0.1), (0.72, 0.62, 0.55)), 0.25)  # nostril wings
        f.sub(K.ell((sx * 0.68, -4.95, 0.02), (0.34, 0.45, 0.26), rot_matrix(0, sx * 20, 0)), 0.1)
        for i in range(3):  # snarl wrinkles
            f.add(Tube(spline([K.p((sx * 0.55, -4.05 + 0.22 * i, 0.72 + 0.32 * i - 0.1)), K.p((sx * 1.25, -3.95 + 0.25 * i, 0.32 + 0.2 * i)), K.p((sx * 2.0, -3.25 + 0.1 * i, -0.45 - 0.05 * i))], 5), [0.27] * 11), 0.12)
        e = K.p((sx * 3.5, 1.5, 0.9))  # ear: a small cup
        ed = _n(Mh @ np.array([sx * 1.0, 0.1, 0.35]))
        f.add(Ellipsoid(e + ed * 0.7, (1.35, 0.75, 1.5), Mh @ rot_matrix(0, sx * 20, sx * 25)), 0.2)
        f.sub(Ellipsoid(e + ed * 0.8 + Mh @ np.array([0, -0.75, 0]), (0.75, 0.5, 0.9), Mh @ rot_matrix(0, sx * 20, sx * 25)), 0.12)
        # tusks up from the lower jaw, fangs down from the upper
        _horn(f, [K.p((sx * 1.75, -3.7, -4.2)), K.p((sx * 2.35, -4.75, -3.0)), K.p((sx * 2.6, -4.95, -1.4)), K.p((sx * 2.3, -4.7, 0.3))], 0.82, 0.28, 0.12, 1.9)
        _horn(f, [K.p((sx * 1.45, -4.05, -1.4)), K.p((sx * 1.5, -4.3, -2.3)), K.p((sx * 1.45, -4.2, -3.2))], 0.6, 0.26, 0.06)
        for x, y in ((0.35, -4.6), (0.95, -4.4)):  # incisors
            f.add(K.cone((sx * x, y, -1.4), (sx * x, y - 0.05, -2.05), 0.34, _tip(0.31)), 0.04)
            f.add(K.cone((sx * x, y + 0.25, -4.3), (sx * x, y + 0.1, -3.5), 0.34, _tip(0.31)), 0.04)
        for y in (-3.2, -2.5):  # side teeth
            f.add(K.cone((sx * 1.8, y, -1.6), (sx * 1.75, y - 0.05, -2.35), 0.38, _tip(0.31)), 0.04)
            f.add(K.cone((sx * 1.85, y + 0.2, -3.6), (sx * 1.8, y, -2.95), 0.38, _tip(0.31)), 0.04)
    # hair of the head: a crest swept back, and a beard along the jaw
    for i in range(5):
        for j in range(-2, 3):
            q = np.array([j * 0.95 + rng.uniform(-0.15, 0.15), -1.5 + 1.15 * i + 0.25 * abs(j), 4.0 - 0.38 * j * j - 0.05 * i * i])
            f.add(lock(K.p(q), Mh @ np.array([j * 0.22, 0.75, 0.85 - 0.1 * i]), rng.uniform(3.6, 4.6), 0.72, Mh @ np.array([1.0, 0, -0.35 * j]), Mh @ np.array([j * 0.2, 1.0, -0.35]), wob=rng.uniform(-0.1, 0.1)), 0.1)
    for sx in (-1, 1):
        for i in range(5):
            q = (sx * (3.55 - 0.1 * i), 0.7 - 0.55 * i, -1.6 - 0.75 * i)
            f.add(lock(K.p(q), Mh @ np.array([sx * 0.7, 0.35, -0.7]), rng.uniform(3.2, 4.2), 0.7, Mh @ np.array([0.2, 1.0, 0]), Mh @ np.array([sx * 0.05, 0.3, -1.0])), 0.12)
    for j in range(-2, 3):
        f.add(lock(K.p((j * 0.65, -3.5 + 0.2 * abs(j), -5.6)), Mh @ np.array([j * 0.15, -0.35, -1.0]), 3.4 - 0.35 * abs(j), 0.62, Mh @ np.array([1.0, 0, 0]), Mh @ np.array([0, 0.3, -1.0])), 0.12)
    HEAD_TOP = float(K.p((0, 1, 4.6))[2] - H)

    # ---- hide: fine grain on the bare skin
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.4
    Xb, Yb, Zb = (np.broadcast_to(q, f.d.shape)[band] for q in (X, Y, Z))
    f.d[band] += (0.05 * nz(Xb * 1.1, Yb * 1.1, Zb * 1.1)).astype(np.float32)

    # ---- the fallen tree
    ta, tb = P(-17.6, -13.6, 2.6), P(18.6, -9.6, 3.1)
    tax = _n(tb - ta)
    f.add(_bark(ta, tb, 3.35, nz, seed), 0.05)
    br = ta + tax * 4.5
    f.add(Displace(cord([br, br + [0.4, -0.6, 3.6], br + [-0.8, -1.0, 6.6], br + [-0.5, -1.4, 9.0]], [1.5, 1.05, 0.85, 0.6]), lambda X, Y, Z: 0.12 * np.sin(5 * np.arctan2(Y - br[1], X - br[0])), 0.15), 0.5)
    f.add(cord([br + [-0.6, -0.95, 6.0], br + [-2.2, -1.2, 7.6], br + [-2.7, -1.0, 9.4]], [0.75, 0.6, 0.45]), 0.2)
    for i in range(4):  # furrows clawed in the bark
        a = ta + tax * (14.2 + 1.35 * i)
        pts = [a + rot_matrix(t, 0, 0) @ np.array([0, 0, 3.7]) + tax * (t - 60) * 0.012 for t in np.linspace(12, 92, 12)]
        f.sub(Tube(pts, np.interp(np.linspace(0, 1, 12), [0, 0.3, 1], [0.12, config.fdm_pick(0.36, 0.5), 0.15])), 0.08)

    # ---- kettle hat, stoved in
    S = Local(P(-14.8, 9.6, 1.5), rot_matrix(-24, 14, 20))
    f.add(S.ell((0, 0, 0.3), (2.9, 2.9, 3.0)), 0.0)
    f.add(Displace(S.ell((0, 0, 0), (4.5, 4.5, 0.62)), lambda X, Y, Z: 0.1 * nz(X * 0.4, Y * 0.4, Z * 0.4), 0.12), 0.2)
    f.add(Tube([S.p((4.35 * math.cos(a), 4.35 * math.sin(a), 0)) for a in np.linspace(0, 2 * math.pi, 41)], [config.fdm_pick(0.42, 0.5)] * 41), 0.08)
    f.add(Tube([S.p((0, 3.0 * math.cos(a), 0.3 + 3.1 * math.sin(a))) for a in np.linspace(0, math.pi, 21)], [0.42] * 21), 0.1)
    for i in range(10):
        a = 2 * math.pi * i / 10
        f.add(S.sphere((2.95 * math.cos(a), 2.95 * math.sin(a), 0.95), 0.36), 0.04)
    f.sub(S.ell((2.0, -1.2, 3.1), (1.7, 1.5, 1.3)), 0.25)
    # ---- snapped spear
    r = config.fdm_pick(0.52, 0.6)
    a, b = P(3.0, 18.6, 0.75), P(14.6, 14.2, 0.85)
    d = _n(b - a)
    f.add(Cone(a, b, r), 0.12)
    for g in (-1, 0, 1):
        f.add(Cone(a, a - d * (1.6 + 0.5 * g) + [0, 0.3 * g, 0.2 * g], 0.36, _tip(0.26)), 0.1)
    s = np.cross(d, UP)
    M = np.stack([d, s, np.cross(d, s)], 1)
    f.add(Ellipsoid(b + d * 2.6, (3.2, 1.35, 0.55), M), 0.05)
    f.add(Cone(b + d * 0.2, b + d * 5.2, 0.55, 0.36), 0.1)
    for i in range(3):
        f.add(Torus(b - d * (0.2 + 0.75 * i), d, r + 0.08, 0.3), 0.05)
    # ---- stones and toadstools
    for x, y, q in ((17.5, 6.0, 2.0), (19.8, 2.6, 1.2), (-19.6, 1.4, 1.5), (-3.0, 17.2, 1.8), (-6.2, 19.4, 1.1), (0.5, -19.8, 1.4), (12.5, -17.4, 1.1), (15.8, 9.4, 1.0)):
        f.add(Displace(Ellipsoid(P(x, y, 0.2), (q * 1.25, q, q * 0.85), rot_matrix(9, 12, 57 * x)), stone, 0.35), 0.25)
    for x, y, q in ((-9.2, -18.6, 1.3), (-7.0, -19.6, 0.95), (-11.6, -18.0, 0.85), (7.6, 19.4, 1.1), (5.6, 20.4, 0.8)):
        t = P(x, y, 1.6 * q + 0.5)
        f.add(Cone(P(x, y, -0.2), t, 0.5 * q ** 0.5 + 0.05, 0.42 * q ** 0.5 + 0.05), 0.2)
        f.add(Ellipsoid(t, (1.25 * q, 1.25 * q, 0.85 * q), rot_matrix(8, -6, 0)), 0.1)

    if config.FDM:
        f.d -= GROW
    # ---- trim to the base
    Zf = np.broadcast_to(Z, f.d.shape)
    rad = np.broadcast_to(np.sqrt(X ** 2 + Y ** 2), f.d.shape)
    f.d = np.maximum(f.d, (H - 0.6) - Zf).astype(np.float32)
    f.d = np.where(Zf < H + 0.4, np.maximum(f.d, rad - (R_top - 0.2)), f.d).astype(np.float32)
    f.d = np.maximum(f.d, rad - (R_b - 0.05)).astype(np.float32)
    f.fill_voids()
    base, _ = textured_base(D, "earth", seed=seed)
    parts = (base + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


def measure_height(m):
    """Top of the crest of hair on the head above the base top; the raised hand is higher."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/barlgura.py",
#  "items": [
#   {"id": "detail:barlgura", "name": "Barlgura", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/barlgura.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["abyss"],
#     "features": ["claws", "fallen tree", "long arms", "roaring", "shaggy fur", "six fingers", "tusks"],
#     "gear": ["broken spear", "kettle hat"],
#     "pose": ["one hand clamped on a fallen tree, the other arm flung up to strike"],
#     "race": ["barlgura"],
#     "role": ["brute"],
#     "weapons": ["claws", "tusks"]}}
#  ]}
# ///

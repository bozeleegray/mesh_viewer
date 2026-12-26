"""Piercer, Medium, 25 mm base: a roper's young, which hides on cave ceilings in a shell with the look of a stalactite,
waits for something to walk beneath it and lets go.

Detail pass, sculpted from scratch:
- Pose: it has just landed on a goblin. The point has gone through the shield slung on the goblin's back and broken it in
  two; the goblin lies flat on its face underneath, tongue out, fingers dug into the floor, one leg kicked up.
- Shell: flowstone. Tiers of drips run down it and part into free points, over a fluted, pitted core.
- Face: the stone has split open round one big eye under a heavy brow and a gaping maw with rows of fangs and a long
  tongue that is already tasting the goblin's shield.
- Foot: the soft foot that held it to the ceiling has come away and unfurled: a ruffled skirt that hangs over the rim, a
  wrinkled sole and six arms with suckers, groping for a hold. One has taken the goblin's spear.
- Base: cave floor cracked and thrown up by the blow, stalagmites, and a smaller piercer that dropped too and missed.
In FDM there are fewer drips, fangs and suckers, and the arms and cloth are thicker.

No SRD stat block, so the base is engraved with the name only. Size, ceiling-climbing and the drop attack are from
the stat block summary at https://www.aidedd.org/monster/piercer.

Conventions: millimetres, Z up, the eye faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Inside, Torus
from detailed.loft import curve
from detailed.rusalka import _limb
from detailed.yokai_kit import A, axes, finish, ground, merge, new_field, rod

META = {"name": "Piercer", "diam": 25.0, "size": "M", "height": 20.8, "color": (186, 176, 160)}
TAGS = {"category": "monster", "race": "piercer", "creature_type": "aberration", "role": "ambusher",
        "weapons": ["bite", "drop"], "gear": ["shield", "spear"], "armor": "none",
        "features": ["stalactite shell", "single eye", "fanged mouth", "tentacles", "crushed goblin", "cave base"],
        "pose": "driven point-first through a goblin's shield, arms groping for a hold"}
HEAD_TOP = None

P = Local((0.0, 1.0, 1.6), rot_matrix(7, 8, 0))  # w = 0 at the point, in the goblin's back
RIM = 17.6
_W = A(-2.0, 0.0, 2.0, 5.0, 8.0, 11.0, 14.0, 17.0, 19.0)
_R = A(0.8, 0.9, 1.5, 2.8, 3.85, 4.5, 4.95, 5.3, 5.3)
EYE_W, MAW_W = 13.7, 8.0


def _rad(w):
    return np.interp(w, _W, _R)


def _at(a, w, r):
    return P.p((r * math.cos(a), r * math.sin(a), w))


def _shell(f, rng, seed):
    """Fluted core under tiers of drips."""
    pick = config.fdm_pick
    n1, n2, n3 = Noise3(3.0, seed), Noise3(1.0, seed + 1), Noise3(0.45, seed + 2)

    def core(X, Y, Z):
        q = (X - P.c[0], Y - P.c[1], Z - P.c[2])
        u, v, w = (P.R[0, i] * q[0] + P.R[1, i] * q[1] + P.R[2, i] * q[2] for i in range(3))
        a, r = np.arctan2(v, u), np.sqrt(u * u + v * v)
        lo = n1(u, v, w)
        d = r - _rad(w) + 0.16 * np.abs(np.sin(5.5 * a + 0.8 * lo)) * np.clip(w / 5, 0.2, 1)
        d = d - 0.25 * lo - 0.12 * n2(u, v, w) + pick(0.09, 0.0) * np.clip(n3(u, v, w) - 0.25, 0, 1) * 2
        return smax(d * 0.85, w - RIM, 0.9)
    c = P.p((0, 0, 8.5))
    f.add(Func(core, c - A(8, 8, 12.5), c + A(8, 8, 12.5)))
    front = -math.pi / 2
    #        from  count          length      stands out
    for w0, n, l0, l1, out in ((4.6, pick(8, 6), 2.2, 3.4, 0.0), (8.4, pick(12, 8), 2.6, 4.6, 0.1), (12.4, pick(15, 10), 2.6, 5.0, 0.2),
                               (17.0, pick(19, 13), 2.4, 6.0, 0.3)):
        for j in range(n):
            a = 2 * math.pi * (j + rng.uniform(-0.3, 0.3)) / n + w0
            off = abs((a - front + math.pi) % (2 * math.pi) - math.pi)
            ln = rng.uniform(l0, l1)
            if off < 0.62 and w0 > 14:
                ln = min(ln, 1.7)  # the brow
            elif off < 0.75 and w0 > 6:
                continue
            w1 = w0 - ln
            r0 = rng.uniform(0.75, 1.15) * (0.75 + 0.02 * w0)
            sway = rng.uniform(-0.06, 0.06)
            tip = rng.uniform(0.2, 0.6) + out
            pts = [_at(a, w0 + 1.0, _rad(w0) - 0.75), _at(a, w0, _rad(w0) - 0.2), _at(a + sway, w0 - 0.5 * ln, _rad(w0 - 0.5 * ln) + 0.15 + 0.4 * out),
                   _at(a + 1.5 * sway, w1, _rad(w1) + tip * pick(1.0, 0.4))]
            bead = lambda X, Y, Z: 0.09 * n2(1.6 * X, 1.6 * Y, 0.8 * Z)  # noqa: E731
            f.add(Displace(_limb(pts, [r0 * 0.8, r0, r0 * 0.72, pick(0.36, 0.58)], 8), bead, 0.1), k=0.22)


def _on(f, u, w):
    """Shell surface seen from the front at local x = u, height w."""
    q = f.surface_point(P.p((u * 0.9, 0.6, w)), P.R @ A(0, -1.0, 0), 9.0)
    return P.p((u, -_rad(w), w)) if q is None else q


def _face(f, rng):
    pick = config.fdm_pick
    fwd = P.R @ A(0, -1.0, 0)
    up, sx = P.R[:, 2], P.R[:, 0]
    # ---- the eye
    c = _on(f, 0.0, EYE_W) - fwd * 0.35
    E = Local(c, P.R @ rot_matrix(10, 0, 0))
    f.sub(E.ell((0, -0.9, 0), (2.6, 1.7, 1.9)), k=0.4)
    f.add(E.sphere((0, 0, 0), 1.72), k=0.05)
    for s, z, h in ((1, 1.5, 0.5), (-1, -1.45, 0.48)):  # lids: fleshy folds drawn round the ball, with a crease in each
        for k, (rr, t) in enumerate(((1.0, h), (1.42, h * 0.9))):
            pts = [E.p((x * 2.15 * (1 + 0.12 * k), -1.72 * math.sqrt(max(0.0, 1 - (0.78 * x) ** 2)) + 0.12 + 0.25 * k, s * (0.15 + (abs(z) * rr - 0.15) * (1 - x * x) ** 0.6)))
                   for x in np.linspace(-1, 1, 9)]
            f.add(rod(pts, [0.36, t, t, 0.36], 3), k=0.12)
    look = _n(E.R @ A(-0.10, -1.0, -0.36))  # down at the goblin
    M = axes(look)
    f.add(Ellipsoid(E.c + look * 1.62, (0.98, 0.98, 0.3), M), k=0.05)  # iris, with a slit pupil cut into it
    f.sub(Ellipsoid(E.c + look * 2.0, (pick(0.3, 0.36), 0.72, 0.5), np.stack([_n(np.cross(up, look)), _n(up - look * float(up @ look)), look], 1)), k=0.05)
    nb = Noise3(0.9, 77)
    # stone brow: two slabs that meet in a scowl
    for s in (-1, 1):
        f.add(Displace(E.box((s * 1.45, -0.95, 2.6), (1.8, 1.1, 0.68), 0.3, rot_matrix(-12, s * -18, s * 14)), lambda X, Y, Z: 0.22 * nb(X, Y, Z), 0.25), k=0.3)
    # ---- the maw
    aw, ah = 3.0, 2.8
    mc = P.p((0, -_rad(MAW_W) + 0.2, MAW_W))
    n = pick(14, 7)
    ring = []
    for t in np.linspace(0, 2 * math.pi, 41):
        x, z = aw * math.cos(t), ah * math.sin(t) * (1.0 if math.sin(t) > 0 else 0.85)
        ring.append(_on(f, x * 1.02, MAW_W + z))
    ring = A(ring)
    ring[-1] = ring[0]
    sm = sum(np.roll(ring[:-1], i, axis=0) for i in range(-2, 3)) / 5
    ring = np.vstack([sm, sm[:1]])
    f.sub(Ellipsoid(mc + fwd * 0.4, (aw * 1.0, 3.3, ah * 0.95), P.R), k=0.3)
    f.add(_limb(list(ring), [0.7, 0.58, 0.78, 0.55, 0.72, 0.6, 0.7], 2), k=0.3)  # gum
    for row, (m, l0, inn, dep) in enumerate(((n, 1.25, 0.0, 0.1), (pick(6, 0), 0.9, 0.7, -1.2))):  # fangs
        for j in range(m):
            t = (j + 0.5 * row) / m
            i = 40 * t
            q = ring[int(i)] + (ring[min(int(i) + 1, 40)] - ring[int(i)]) * (i % 1)
            d = _n(mc - q - fwd * float((mc - q) @ fwd))
            if row == 0 and abs(math.cos(2 * math.pi * t)) < 0.35 and math.sin(2 * math.pi * t) < 0:
                continue  # the tongue comes out here
            ln = l0 * (1.25 if j % 2 else 0.8) * rng.uniform(0.9, 1.1)
            a = q + d * inn + fwd * dep
            f.add(_limb([a - d * 0.2, a + d * 0.45 * ln + fwd * 0.45, a + d * ln + fwd * 0.4], [pick(0.5, 0.62), pick(0.42, 0.56), pick(0.25, 0.5)], 4), k=0.06)
    # tongue: over the lower gum, down the shell, its tip curling up off the shield
    q = ring[30]
    T = [mc - fwd * 2.2 - up * 0.6, mc - fwd * 0.6 - up * 0.9, q + fwd * 0.75 + up * 0.35, q + fwd * 1.25 - up * 1.3 + sx * 0.25, q + fwd * 1.2 - up * 2.9 + sx * 0.9,
         q + fwd * 2.0 - up * 3.7 + sx * 1.7, q + fwd * 2.9 - up * 3.3 + sx * 2.1]
    f.add(rod(T, [0.9, 0.95, 0.88, 0.8, 0.68, pick(0.55, 0.62), pick(0.38, 0.56)], 6), k=0.1)
    if not config.FDM:
        C = curve(T[1:], 40)
        for i in range(8, 29, 3):  # papillae down both sides
            tn = _n(C[i + 1] - C[i - 1])
            o = _n(np.cross(tn, fwd))
            for s in (-1, 1):
                r = np.interp(i, (0, 40), (1.0, 0.45))
                f.add(Cone(C[i] + o * s * r * 0.55 + fwd * r * 0.6, C[i] + o * s * r * 0.85 + fwd * r * 1.1 + tn * 0.15, 0.26, 0.2), k=0.08)


#            root angle, then control points (mm, local to the shell: along the root direction, sideways, up from the rim)
ARMS = ((200, ((3.2, 0, 0.2), (5.4, 0.4, 2.8), (6.4, 1.5, 5.8), (5.0, 2.8, 7.8), (3.2, 2.6, 7.0), (3.6, 1.6, 5.9))),
        (262, ((3.0, 0, 0.2), (4.4, -0.6, 3.0), (4.1, -1.7, 6.4), (5.6, -2.4, 8.6), (7.3, -1.6, 8.3), (7.0, -0.6, 7.2))),
        (304, ((3.2, 0, 0.2), (5.2, 0.5, 1.6), (7.0, 0.9, 2.7), (7.6, 0.4, 4.9), (6.2, -0.3, 5.7), (5.5, -0.2, 4.5))),
        (85, ((3.0, 0, 0.2), (4.6, 0.8, 3.0), (4.4, 2.0, 6.2), (2.6, 2.8, 8.4), (0.9, 2.0, 8.8), (0.7, 0.8, 7.9))),
        (140, ((3.2, 0, 0.2), (5.8, -0.4, 1.8), (7.6, -0.9, 0.2), (8.4, -0.8, -2.6), (7.6, 0.4, -4.4), (6.7, 0.9, -3.4))))


def _arm(f, pts, r0, r1, axis_pt):
    pick = config.fdm_pick
    m = 60
    C = curve(pts, m)
    rr = np.interp(np.linspace(0, 1, m), (0, 0.15, 1), (r0 * 1.25, r0, pick(r1, 0.6)))
    f.add(_limb([C[i] for i in range(0, m, 4)] + [C[-1]], list(rr[::4]) + [rr[-1]], 2), k=0.35)
    if config.FDM:
        return
    s, last = 0.0, -9.0
    for i in range(6, m - 2):
        s += np.linalg.norm(C[i] - C[i - 1])
        if s - last < 1.75 * rr[i] + 0.25:
            continue
        last = s
        tn = _n(C[i + 1] - C[i - 1])
        d = axis_pt - C[i]
        d = _n(d - tn * float(d @ tn))
        b = np.cross(tn, d)
        for o in (-1, 1):
            n = _n(d + b * 0.62 * o)
            q = C[i] + n * rr[i] * 0.98
            f.add(Torus(q, n, rr[i] * 0.42, 0.2), k=0.12)
            f.sub(Sphere(q + n * 0.2, rr[i] * 0.3), k=0.04)


def _foot(f, seed):
    """The foot: a ruffled skirt over the rim, the wrinkled sole, and the arms."""
    pick = config.fdm_pick
    n1 = Noise3(1.3, seed + 7)
    half = pick(0.56, 0.86)

    def skirt(X, Y, Z):
        q = (X - P.c[0], Y - P.c[1], Z - P.c[2])
        u, v, w = (P.R[0, i] * q[0] + P.R[1, i] * q[1] + P.R[2, i] * q[2] for i in range(3))
        a, r = np.arctan2(v, u), np.sqrt(u * u + v * v)
        k = np.clip((r - 3.4) / 3.0, 0, 1.2)
        wave = np.sin(8 * a + 0.9 * np.sin(2 * a)) + 0.35 * np.sin(13 * a + 1.0)
        mid = RIM + 0.75 - 1.5 * k ** 2 + 0.6 * k ** 1.6 * wave
        edge = 6.5 + 0.3 * np.sin(5 * a + 2) + 0.2 * np.sin(8 * a)
        rad = pick(0.05, 0.0) * np.sin(34 * a) * np.clip(k, 0, 1)
        d = np.sqrt((np.maximum(r - edge, 0)) ** 2 + (w - mid) ** 2) - half * (1 + pick(0.3, 0.4) * np.clip(k, 0, 1)) + rad
        return d * 0.62
    c = P.p((0, 0, RIM))
    f.add(Func(skirt, c - A(8.2, 8.2, 4.0), c + A(8.2, 8.2, 4.0)), k=0.25)
    f.add(Displace(P.ell((0, 0, RIM + 0.4), (4.4, 4.4, 1.7)), lambda X, Y, Z: 0.22 * np.abs(n1(X, Y, Z)) - 0.05, 0.25), k=0.5)
    if not config.FDM:  # sole: rings of suckers
        for m_, r in ((1, 0.0), (6, 1.55), (10, 2.85)):
            for j in range(m_):
                t = 2 * math.pi * j / m_ + r
                q = f.surface_point(P.p((r * math.cos(t), r * math.sin(t), RIM - 1)), P.R[:, 2], 6.0)
                if q is None:
                    continue
                f.add(Torus(q, P.R[:, 2], 0.5, 0.2), k=0.12)
                f.sub(Sphere(q + P.R[:, 2] * 0.2, 0.32), k=0.06)
    for a, pts in ARMS:
        t = math.radians(a)
        o, s = A(math.cos(t), math.sin(t), 0), A(-math.sin(t), math.cos(t), 0)
        Q = [P.p(o * x + s * y + A(0, 0, RIM + z)) for x, y, z in pts]
        _arm(f, Q, 0.92, 0.36, (Q[2] + Q[4]) / 2)


def _spear_arm(f):
    """The sixth arm has wound itself round the goblin's spear."""
    pick = config.fdm_pick
    a, b = A(9.0, 2.6, 7.0), A(10.0, -0.6, 21.0)
    d = _n(b - a)
    r = pick(0.45, 0.58)
    f.add(rod([a, a * 0.5 + b * 0.5 + A(0.12, 0, 0), b], [r, r, r], 6), k=0.0)
    M = axes(d)
    f.add(Cone(a, a - d * 0.7 + M[:, 0] * 0.2, r * 0.9, pick(0.3, 0.5)), k=0.05)
    S = Local(b + d * 1.9, np.stack([_n(np.cross(d, (0, -1.0, 0.1))), np.cross(d, _n(np.cross(d, (0, -1.0, 0.1)))), d], 1))
    S.R = np.stack([S.R[:, 0], np.cross(d, S.R[:, 0]), d], 1)

    def blade(X, Y, Z):  # knapped leaf-shaped head
        q = (X - S.c[0], Y - S.c[1], Z - S.c[2])
        x, y, z = (S.R[0, i] * q[0] + S.R[1, i] * q[1] + S.R[2, i] * q[2] for i in range(3))
        w = np.interp(z, (-2.2, -1.2, -0.6, 2.3), (0.55, 1.2, 1.3, pick(0.3, 0.5))) + pick(0.06, 0.0) * np.sin(6.5 * z)
        t = pick(0.74, 0.95)
        return np.maximum((np.abs(x) * 0.42 + np.abs(y) - t * np.clip(w, 0.7, 1.0)) * 0.9, np.maximum(np.abs(x) - w, np.abs(z) - 2.4)) * 0.85
    f.add(Func(blade, S.c - 3.0, S.c + 3.0), k=0.05)
    for z in (-0.1, 0.45, 1.0):  # lashing
        f.add(Torus(b - d * (0.6 - z * 0.7), _n(d + M[:, 0] * 0.15), r + 0.05, pick(0.24, 0.3)), k=0.04)
    pts = [P.p((3.2, 0.6, RIM + 0.2)), P.p((6.0, 1.2, RIM + 1.0))]
    m = a + d * 6.4
    for i in range(12):
        t = math.radians(150 - 58 * i)
        pts.append(m + d * (1.6 - 0.42 * i) + (M[:, 0] * math.cos(t) + M[:, 1] * math.sin(t)) * (r + pick(0.5, 0.52) - 0.015 * i))
    pts = [pts[0], pts[1]] + pts[2:]
    C = curve(pts, 90)
    f.add(_limb([C[i] for i in range(0, 90, 2)], list(np.interp(np.linspace(0, 1, 45), (0, 0.09, 0.2, 1), (1.1, 0.95, 0.72, pick(0.4, 0.58)))), 1), k=0.06)


# ------------------------------------------------------------------ the goblin
def _hand(f, wr, d, s=1.0):
    """Hand flat on the floor, fingers hooked into it."""
    pick = config.fdm_pick
    d = _n(A(d[0], d[1], 0))
    sd = A(-d[1], d[0], 0)
    c = wr + d * 0.8
    f.add(Ellipsoid(c, (0.95, 0.85, 0.52), np.stack([d, sd, A(0, 0, 1.0)], 1)), k=0.2)
    for i in range(4):
        o = (i - 1.5)
        q = _n(d + sd * o * 0.26 * (1 if s > 0 else 1))
        b = c + d * 0.45 + sd * o * 0.5
        ln = (0.85, 1.1, 1.1, 0.8)[i]
        f.add(rod([b, b + q * 0.75 * ln + A(0, 0, 0.5), b + q * 1.5 * ln + A(0, 0, 0.1), b + q * 1.75 * ln - A(0, 0, 0.45)], [pick(0.38, 0.54), pick(0.38, 0.54), 0.36, 0.33], 5), k=0.05)
    b = c - sd * s * 0.6
    f.add(rod([b, b - sd * s * 0.7 + d * 0.3 + A(0, 0, 0.2), b - sd * s * 1.0 + d * 0.9 - A(0, 0, 0.3)], [0.38, 0.36, 0.3], 4), k=0.08)


def _goblin(f):
    pick = config.fdm_pick
    f.add(Ellipsoid((0, 0.6, 1.1), (3.4, 5.2, 1.5)), k=0.3)
    f.add(Ellipsoid((-0.9, -3.8, 1.3), (3.3, 1.7, 1.4)), k=0.4)  # shoulders
    # ragged tunic hem
    for i, x in enumerate(np.linspace(-3.0, 3.0, 7)):
        f.add(Cone(A(x * 0.8, 4.6, 1.0), A(x * 1.1, 6.6 + 0.5 * (i % 2), 0.45), 0.75, pick(0.4, 0.5)), k=0.15)
    # arms
    for sh, el, wr, d, s in ((A(-3.4, -3.9, 1.4), A(-7.3, -2.6, 2.0), A(-7.3, -5.0, 0.9), (0.0, -1, 0), 1), (A(1.7, -4.1, 1.4), A(4.5, -5.0, 2.1), A(3.6, -7.1, 0.9), (-0.05, -1, 0), -1)):
        f.add(_limb([sh, sh * 0.5 + el * 0.5 + A(0, 0, 0.1), el], [1.1, 0.95, 0.72], 6), k=0.3)
        f.add(_limb([el, el * 0.6 + wr * 0.4, wr], [0.74, 0.84, 0.52], 6), k=0.1)
        v = _n(wr - el)
        for t in (0.45, 0.62, 0.8):  # rag wound round the forearm
            f.add(Torus(el + (wr - el) * t, _n(v + A(0.2, 0.1, 0.25 * (-1) ** int(t * 10))), 0.66 - 0.18 * (t - 0.45), pick(0.24, 0.32)), k=0.1)
        _hand(f, wr, d, s)
    # legs: one flat on the floor, one kicked up
    for hip, kn, an, toe in ((A(-1.7, 4.2, 1.1), A(-4.6, 6.4, 1.0), A(-2.7, 8.2, 0.8), A(-4.6, 9.6, 0.6)), (A(1.7, 4.2, 1.1), A(3.4, 8.2, 1.0), A(4.3, 8.7, 4.6), A(4.9, 10.8, 5.4))):
        f.add(_limb([hip, hip * 0.5 + kn * 0.5 + A(0, 0, 0.2), kn], [1.45, 1.25, 0.95], 6), k=0.3)
        f.add(_limb([kn, kn * 0.6 + an * 0.4, an], [0.92, 0.98, 0.6], 6), k=0.15)
        f.add(Torus(kn * 0.35 + an * 0.65, _n(an - kn), 0.72, pick(0.26, 0.34)), k=0.12)  # trouser cuff
        d = _n(toe - an)
        sd = _n(np.cross(d, an - kn))
        f.add(_limb([an - d * 0.45, an + d * 0.9, an + d * 1.6], [0.62, 0.68, 0.72], 4), k=0.15)
        for i in range(3):
            o = (i - 1) * 0.55
            f.add(rod([an + d * 1.5 + sd * o, an + d * 2.3 + sd * o * 1.35, an + d * 2.7 + sd * o * 1.4 - _n(an - kn) * 0.25], [0.4, 0.42, 0.3], 4), k=0.06)


def _goblin_head(f):
    """Chin on the floor, face to the front: eyes popping, tongue out."""
    pick = config.fdm_pick
    G = Local((-2.3, -6.9, 2.15), rot_matrix(6, -10, -8), 1.12)
    ops = []
    ad = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    cut = lambda p, k: ops.append(("sub", p, k))  # noqa: E731
    lm = lambda q, r, n=5: _limb([G.p(x) for x in q], [max(x * G.s, pick(0.0, 0.46)) for x in r], n)  # noqa: E731
    ad(G.ell((0, 0.3, 0.35), (1.75, 1.7, 1.35)), 0.3)
    ad(G.ell((0, -0.7, -0.6), (1.35, 1.15, 0.8)), 0.35)  # jaw, squashed against the floor
    ad(lm([(0, 1.2, 0), (0.5, 3.0, -0.4)], [1.1, 1.3], 3), 0.4)
    cut(G.ell((0, -1.7, -0.62), (0.95, 0.9, 0.42)), 0.12)
    for s in (-1, 1):
        cut(G.ell((s * 0.72, -1.35, 0.5), (0.62, 0.45, 0.5)), 0.12)
        ad(G.sphere((s * 0.72, -1.12, 0.5), 0.56), 0.03)
        ad(G.sphere((s * 0.5, -1.62, 0.55), 0.17), 0.03)  # crossed pupils
        ad(lm([(s * 0.1, -1.6, 1.0), (s * 0.75, -1.55, 1.35), (s * 1.45, -0.95, 0.95)], [0.27, 0.34, 0.27]), 0.12)  # brows up
        ad(lm([(s * 0.35, -1.65, -0.05), (s * 1.05, -1.35, -0.05), (s * 1.45, -0.7, -0.5)], [0.25, 0.32, 0.3]), 0.15)
        # ears, flung out
        E = Local(G.p((s * 1.5, 0.1, 0.5)), G.R @ rot_matrix(0, s * -14, s * 10))
        ad(_limb([E.p((0, 0, 0)), E.p((s * 1.5, 0.1, 0.25)), E.p((s * 3.4, 0.6, 0.2))], [0.8, 0.82, pick(0.42, 0.6)], 6), 0.15)
        if not config.FDM:
            cut(_limb([E.p((s * 0.4, -0.62, 0.05)), E.p((s * 1.5, -0.72, 0.25)), E.p((s * 2.5, -0.4, 0.25))], [0.26, 0.3, 0.1], 5), 0.08)
        ad(lm([(s * 0.62, -1.62, -0.95), (s * 0.66, -1.75, -0.4)], [pick(0.24, 0.36), pick(0.16, 0.34)], 2), 0.04)  # lower tusks
    ad(lm([(0, -1.35, 0.55), (0, -2.15, 0.2), (0.02, -2.65, -0.12)], [0.34, 0.42, 0.42]), 0.12)  # nose
    for s in (-1, 1):
        ad(G.sphere((s * 0.36, -2.25, -0.08), 0.28), 0.1)
    ad(lm([(0.1, -0.9, -0.75), (0.2, -1.9, -0.8), (0.5, -2.7, -1.35), (0.75, -3.3, -1.6)], [0.45, 0.48, pick(0.5, 0.56), pick(0.42, 0.54)]), 0.04)
    # leather cap with a seam and a strap, knocked back
    ad(Inside(G.ell((0, 0.55, 0.55), (1.95, 1.75, 1.5)), G.box((0, 2.6, 2.6), (4, 3.0, 2.0), 0.1, rot_matrix(28, 0, 0))), 0.04)
    ad(lm([(-1.75, 0.0, 0.95), (-1.0, -0.95, 1.42), (0, -1.2, 1.6), (1.0, -0.95, 1.42), (1.75, 0.0, 0.95)], [0.27] * 5), 0.06)
    if not config.FDM:
        ad(lm([(0, -1.1, 1.65), (0, 0.3, 2.08), (0, 1.6, 1.75)], [0.2] * 3), 0.05)
    f.apply_ops(ops)


def _shield(f, rng):
    """Round shield broken along a plank by the point, its halves tipped up either side."""
    pick = config.fdm_pick
    c = A(0.1, 1.0, 2.55)
    half = pick(0.5, 0.72)
    Rr = 5.7
    for s in (-1, 1):
        L = Local(c, rot_matrix(-5, 0, 0) @ rot_matrix(0, -s * 17, 0) @ rot_matrix(0, 0, 9))

        def loc(X, Y, Z, L=L):
            q = (X - L.c[0], Y - L.c[1], Z - L.c[2])
            return [L.R[0, i] * q[0] + L.R[1, i] * q[1] + L.R[2, i] * q[2] for i in range(3)]

        def split(X, Y, Z, s=s):  # jagged break
            x, y, _z = loc(X, Y, Z)
            return -s * x + 0.45 + pick(0.35, 0.2) * np.abs(((1.3 * y + s) % 2.0) - 1.0) + 0.2 * np.sin(4.1 * y + s)

        def board(X, Y, Z):
            x, y, z = loc(X, Y, Z)
            r = np.sqrt(x * x + y * y)
            g = np.abs(((x + 0.9) % 1.8) - 0.9)  # planks and their grain
            gr = pick(0.05, 0.0) * np.sin(9 * x + 1.2 * np.sin(0.7 * y + 2 * np.floor((x + 0.9) / 1.8)))
            top = 0.22 * np.clip(1 - g / pick(0.16, 0.22), 0, 1) + gr
            dz = np.abs(z - 0.035 * (Rr ** 2 - r * r) * 0.5) - half + np.where(z > 0, top, 0.0)
            return np.maximum(np.maximum(dz, r - Rr), split(X, Y, Z) * 0.8) * 0.8
        f.add(Func(board, c - A(6.4, 6.4, 3.6), c + A(6.4, 6.4, 3.6)), k=0.0)
        f.add(Inside(Torus(c, L.R[:, 2], Rr - 0.05, pick(0.52, 0.66)), split), k=0.05)
        for t in np.linspace(-70, 70, 5):  # rivets
            a = math.radians(t if s > 0 else 180 + t)
            f.add(Sphere(L.p((Rr * math.cos(a), Rr * math.sin(a), 0.5)), pick(0.3, 0.42)), k=0.05)
        # iron strap across the planks
        for y in (-2.6, 2.7):
            f.add(L.box((s * 3.05, y, half + 0.3), (1.95, 0.42, 0.24), 0.08), k=0.05)
            for x in (1.7, 3.0, 4.2):
                f.add(L.sphere((s * x, y, half + 0.55), pick(0.22, 0.32)), k=0.03)
        # splinters standing round the point
        for y, ln in ((-3.6, 1.2), (-2.0, 1.9), (0.2, 1.4), (2.0, 2.1), (3.7, 1.3)):
            a = L.p((s * 1.0, y, 0.0))
            f.add(Cone(a, a + L.R @ A(-s * 0.35 * ln, rng.uniform(-0.4, 0.4), 0.95 * ln), pick(0.45, 0.6), pick(0.32, 0.54)), k=0.1)


# ------------------------------------------------------------------ the cave floor
def _floor(g, rng, seed):
    pick = config.fdm_pick
    R_top = base_dims(META["diam"])[2]
    g.add(ground(R_top, "rocky", seed, 0.0, 1.0))
    n2 = Noise3(1.0, seed + 11)
    rough = lambda X, Y, Z: 0.13 * n2(X, Y, Z)  # noqa: E731
    # slabs heaved up round the blow
    for t, r, s in ((-163, 10.2, 0.95), (175, 9.0, 1.6), (150, 9.7, 1.2), (88, 10.3, 1.0), (12, 8.7, 1.7), (-12, 10.0, 1.1), (38, 9.8, 1.4)):
        a = math.radians(t)
        R = rot_matrix(0, 0, t) @ rot_matrix(rng.uniform(-10, 10), -24, rng.uniform(-22, 22))
        c = A(r * math.cos(a), r * math.sin(a), 0.35)
        g.add(Displace(Box(c, (s, s * 1.15, 0.5), 0.08, R), rough, 0.14), k=0.08)
        g.add(Displace(Box(c + R @ A(0.25, 0.1, 0.55), (s * 0.7, s * 0.75, 0.35), 0.06, R @ rot_matrix(4, 0, 14)), rough, 0.14), k=0.05)
    for t in (-170, -122, -58, -28, 25, 100, 130):  # cracks running out from it
        a = math.radians(t)
        pts = [A((q * math.cos(a) - w * math.sin(a)), (q * math.sin(a) + w * math.cos(a)), 0.32) for q, w in ((3, 0), (5.5, 0.5), (7.5, -0.3), (9.3, 0.5), (11.2, 0.0))]
        g.sub(_limb(pts, [0.42, 0.36, 0.3, 0.2], 3), k=0.05)
    # stalagmites at the back left, ringed by the drip that made them
    for x, y, h, r in ((-8.3, 3.6, 6.4, 1.55), (-9.6, 1.2, 3.2, 1.1), (-7.4, 6.2, 3.6, 1.15)):
        p = A(x, y, -0.3)
        g.add(Displace(_limb([p, p + A(0.1, 0, h * 0.35), p + A(0.25, 0.1, h * 0.75), p + A(0.2, 0.1, h)], [r * 1.15, r * 0.85, r * 0.55, pick(0.36, 0.5)], 6),
                       lambda X, Y, Z: 0.16 * n2(X, Y, Z) - 0.12 * np.abs(np.sin(2.6 * Z + 0.8 * n2(X, Y, Z))), 0.3), k=0.3)
        g.add(Ellipsoid(p + A(0, 0, 0.35), (r * 1.6, r * 1.5, 0.4)), k=0.4)


def _young(g, rng):
    """A smaller piercer that dropped as well and hit nothing: on its side, point chipped, looking put out."""
    pick = config.fdm_pick
    L = Local((7.9, -5.6, 1.75), axes(_n(A(0.62, 0.72, 0.16)), (0, 0, 1)))
    if L.R[2, 1] < 0:  # local y is up
        L.R = L.R @ np.diag([-1.0, -1.0, 1.0])
    g.add(_limb([L.p((0, 0, z)) for z in (-3.6, -1.8, 0.2, 1.9)], [pick(0.4, 0.5), 0.95, 1.5, 1.75], 5), k=0.1)
    m = pick(9, 7)
    for w0, ln in ((1.6, 2.2), (-0.1, 1.7)):
        for j in range(m):
            a = 2 * math.pi * (j + rng.uniform(-0.2, 0.2)) / m + w0
            r = np.interp(w0, (-1.8, 0.2, 1.9), (0.95, 1.5, 1.75))
            r1 = np.interp(w0 - ln, (-3.6, -1.8, 0.2), (0.4, 0.95, 1.5))
            if math.sin(a) > 0.35 and w0 > 1:
                ln2 = 0.9
            else:
                ln2 = ln
            o = L.R @ A(math.cos(a), math.sin(a), 0)
            z = L.R[:, 2]
            g.add(_limb([L.c + z * w0 + o * (r - 0.1), L.c + z * (w0 - ln2 * 0.5) + o * (r * 0.5 + r1 * 0.5 + 0.1), L.c + z * (w0 - ln2) + o * (r1 + 0.2)], [0.52, 0.46, pick(0.3, 0.45)], 4), k=0.12)
    d = L.R @ _n(A(-0.55, 0.75, -0.15))
    if d[1] > 0:
        d = L.R @ _n(A(0.55, 0.75, -0.15))
    q = g.surface_point(L.p((0, 0, -0.2)), d, 4.0)
    q = L.c + d * 1.6 if q is None else q
    g.add(Sphere(q - d * 0.2, 0.82), k=0.05)
    g.add(Torus(q + d * 0.05, d, 0.85, pick(0.26, 0.36)), k=0.12)
    g.sub(Sphere(q + d * 0.78, 0.3), k=0.04)
    c = L.p((0, 0, 2.1))
    g.add(L.ell((0, 0, 2.0), (1.9, 1.9, 0.6)), k=0.15)
    for j in range(6):  # its own foot, curled in
        a = 2 * math.pi * j / 6 + 0.3
        o = L.R @ A(math.cos(a), math.sin(a), 0)
        z = L.R[:, 2]
        if (c + o * 2.4)[2] < 0.2:
            continue
        g.add(rod([c + o * 1.2, c + o * 2.0 + z * 0.5, c + o * 1.9 + z * 1.4, c + o * 1.0 + z * 1.6], [0.5, 0.48, 0.42, 0.33], 5), k=0.1)


def build(seed=1150):
    global HEAD_TOP
    rng = np.random.default_rng(seed)
    f = new_field(META["diam"], 30.0)
    g = new_field(META["diam"], 9.0)
    _floor(g, rng, seed)
    _young(g, rng)
    _goblin(g)
    _shield(g, rng)
    _goblin_head(g)
    _shell(f, rng, seed)
    _face(f, rng)
    _foot(f, seed)
    _spear_arm(f)
    merge(f, g)
    m = finish(f, META["diam"])
    HEAD_TOP = float(P.p((0, 0, RIM + 1.9))[2])
    return m


def measure_height(m):
    """Sole of the foot above the base top (arms and spear excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/piercer.py",
#  "items": [
#   {"id": "detail:piercer", "name": "Piercer", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.8, "preview": "dnd-minis/previews/detail/piercer.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["caves", "underdark"],
#     "features": ["cave base", "crushed goblin", "fanged mouth", "single eye", "stalactite shell", "tentacles"],
#     "gear": ["shield", "spear"],
#     "pose": ["driven point-first through a goblin's shield, arms groping for a hold"],
#     "race": ["piercer"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "drop"]}}
#  ]}
# ///

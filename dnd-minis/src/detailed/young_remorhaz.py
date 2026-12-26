"""Young Remorhaz, Large, 50 mm base: it has come up through the ice of a frozen lake under a loaded sled.

Detail pass, sculpted from scratch:
- Pose: one long body stitched through the ice. The front bursts out of the largest hole and bends over to strike, a hump of the
  back arches out behind it, and the tail whips up through a third hole at its left side.
- Body: a flattened centipede. Every segment has a back plate that overlaps the next one, with a raised rim, a keel and two
  sutures; soft, wrinkled flanks with a breathing pore; and a belly plate. Two rows of ribbed heat plates stand along the back.
- Legs: a long, jointed, dagger-tipped pair on every segment, moving in a wave; those near the ice are planted on it.
- Head: a broad shield with budding frill spines, faceted eyes under hooded brows, saw-edged sickle mandibles thrown wide, a gaping
  mouth with teeth in three rows, feelers under the jaw and long beaded antennae.
- Base: a sheet of ice with real thickness, broken through to rippled water, slabs heaved up round the holes, cracks and snow. A
  sled stands on end in a crack with its load still lashed on, and the driver's boot prints run off the edge.
The FDM build has thicker plates, legs, teeth and antennae, and leaves out the finest relief.

Engraved HP 93 (Young Remorhaz, Monster Manual 2014). The adult is in remorhaz.py; no geometry is shared.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Cone, Ellipsoid, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smax, smin
from detailed.canine import _n
from detailed.purple_worm import Sweep
from detailed.rusalka import _limb
from detailed.yokai_kit import A, axes, finish, lay, new_field

META = {"name": "Young Remorhaz", "diam": 50.0, "size": "L", "height": 33.2, "color": (190, 110, 70)}
TAGS = {"category": "monster", "race": "remorhaz", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bite", "mandibles"], "gear": ["sled"], "armor": "none",
        "features": ["segmented body", "many legs", "heat plates", "mandibles", "antennae", "broken ice"],
        "pose": "breaching through lake ice in three places, bending down to strike"}
HEAD_TOP = None

ICE = 1.7     # top of the ice sheet
WATER = 0.35
HD = Local((-1.6, -10.6, 28.6), rot_matrix(24, 5, -12))
# tail tip first: (point, radius, direction of the back)
SPINE = [((14.6, -13.4, 12.4), 0.8, (0.6, -0.5, 0.6)), ((17.4, -10.8, 9.2), 1.35, (0.8, -0.5, 0.4)), ((17.6, -6.4, 4.6), 1.9, (0.8, -0.6, 0.2)),
         ((16.8, -0.4, -2.0), 2.4, (0.8, -0.4, 0.2)), ((14.6, 8.0, -5.6), 2.9, (0.6, 0.2, 1)), ((10.4, 13.6, -1.0), 3.3, (0.4, 0.5, 1)),
         ((4.0, 16.4, 6.6), 3.6, (0.0, 0.5, 1)), ((-5.0, 16.0, 8.2), 3.8, (-0.2, 0.5, 1)), ((-12.0, 11.4, 1.6), 4.0, (-0.6, 0.4, 0.8)),
         ((-11.0, 4.0, -7.0), 4.2, (-0.8, 0.4, 0.2)), ((-3.0, 0.4, -9.0), 4.4, (-0.3, 1, -0.3)), ((2.6, 1.2, -2.0), 4.6, (0, 1, 0)),
         ((4.0, 3.6, 7.0), 4.7, (0.05, 1, 0.1)), ((3.4, 5.0, 15.6), 4.7, (0, 1, 0.2)), ((1.6, 3.2, 23.4), 4.4, (0, 0.9, 0.6)),
         ((0.0, -2.0, 28.6), 4.0, (0, 0.4, 1)), ((-1.0, -7.4, 29.4), 3.6, (0, 0, 1))]


# ------------------------------------------------------------------ body
def _spine():
    P, r, d = zip(*SPINE)
    return Sweep(np.array(P, float), list(r), list(d), n=14)


def _joints(sw):
    out, s = [0.0], 0.0
    while s < sw.L:
        s += max(0.86 * float(np.interp(s, sw.s, sw.r)), 2.15)
        out.append(s)
    return np.array(out)


def _body(f, sw, J, seed):
    """The armoured skin, evaluated in body coordinates: s along the spine, a round it (0 = back, pi = belly)."""
    fdm = config.FDM
    fine = np.linspace(0, sw.L, int(sw.L / 0.08))
    at = lambda M: np.stack([np.interp(fine, sw.s, M[:, k]) for k in range(3)], 1)  # noqa: E731
    C, T, D, S = at(sw.P), at(sw.T), at(sw.D), at(sw.S)
    tree = cKDTree(C)
    n1, n2 = Noise3(2.2, seed), Noise3(0.6, seed + 1)
    bump = lambda x, w: np.exp(-(x / w) ** 2)  # noqa: E731
    step = lambda x: 1 / (1 + np.exp(-np.clip(x, -40, 40)))  # noqa: E731

    def skin(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        q = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        dist, i = tree.query(q, distance_upper_bound=8.0, workers=-1)
        out = np.full(len(q), 9.0)
        m = np.isfinite(dist)
        q, i, dist = q[m], i[m], dist[m]
        v = q - C[i]
        r = np.interp(fine[i], sw.s, sw.r)
        s = np.clip(fine[i] + (v * T[i]).sum(1), 0, sw.L - 1e-3)
        a = np.arctan2((v * S[i]).sum(1), (v * D[i]).sum(1))
        b = np.abs(a)
        amp = np.clip(r / 4.2, 0.42, 1.0)
        base = r / np.sqrt((np.cos(a) / 0.86) ** 2 + (np.sin(a) / 1.06) ** 2)
        # back plates: the rear edge (u = 0) is the high one and bows toward the tail over the spine
        sb = np.clip(s + 0.5 * amp * np.cos(np.minimum(b, 1.6)) - 0.2, 0, sw.L - 1e-3)
        j = np.clip(np.searchsorted(J, sb, side="right") - 1, 0, len(J) - 2)
        ln = J[j + 1] - J[j]
        u = (sb - J[j]) / ln
        lat = b * r
        plate = 0.95 * (1 - u) ** 0.8 * np.clip(u * ln / 0.22, 0, 1) ** 0.5 + 0.1
        plate += 0.2 * bump((u * ln - 0.42), 0.24)                                   # rolled rim
        plate += 0.26 * bump(lat, 0.45) * np.clip((1 - u) * 3, 0, 1)                  # keel
        plate += 0.32 * bump(b - 1.42, 0.12)                                          # side margin
        plate -= (0.0 if fdm else 0.2) * bump(np.abs(lat - 0.62 * r), 0.17) * np.clip(u * ln / 0.7 - 0.6, 0, 1)  # sutures
        # belly plates and flanks
        jb = np.clip(np.searchsorted(J, s, side="right") - 1, 0, len(J) - 2)
        ub = (s - J[jb]) / (J[jb + 1] - J[jb])
        lb = J[jb + 1] - J[jb]
        belly = 0.42 * np.clip(np.minimum(ub, 1 - ub) * lb / 0.45, 0, 1) ** 0.5 - 0.35 * bump(b - 2.45, 0.09) - 0.12
        belly -= 0.18 * bump((np.pi - b) * r, 0.2)
        flank = -0.34 + (0.08 if fdm else 0.15) * np.sin(s * 2 * math.pi / 0.85 + 1.6 * n1(*q.T))
        pr = np.sqrt((r * (b - 1.68)) ** 2 + ((ub - 0.5) * lb) ** 2)
        flank += np.where(r > 2.6, 0.35 * bump(pr - 0.62, 0.2) - 0.3 * bump(pr, 0.36), 0)
        w1, w2 = step((1.55 - b) / 0.022), step((b - 2.35) / 0.06)
        disp = w1 * plate + (1 - w1) * (w2 * belly + (1 - w2) * flank)
        n = n1(*q.T)
        disp = disp + 0.07 * n + (0.02 if fdm else 0.05) * n2(*q.T)
        if not fdm:  # heat cracks at the front of the plates
            disp -= 0.13 * w1 * bump(np.sin(4.2 * a + 2.4 * n + 1.7 * j), 0.13) * np.clip((u - 0.3) * 4, 0, 1)
        end = np.maximum(-(v * T[i]).sum(1) - 0.3 * r, 0) * (i == 0)
        out[m] = (dist + end - base - amp * disp) * 0.72
        return out.reshape(X.shape).astype(np.float32)
    n = int(sw.L / 5) + 1
    for k in range(n):  # in windows along the spine
        P = sw.P[(sw.s >= sw.L * k / n - 0.5) & (sw.s <= sw.L * (k + 1) / n + 0.5)]
        lo, hi = P.min(0) - 6.4, P.max(0) + 6.4
        if hi[2] > -0.6:
            f.add(Func(skin, lo, hi))


class Leaf(Func):
    """Heat plate: a leaf-shaped blade from p along e, leaning toward `back`, with a midrib and veins."""

    def __init__(self, p, e, back, L, w):
        e = _n(e)
        back = _n(back - e * (back @ e))
        side = np.cross(e, back)
        th = config.fdm_pick(0.34, 0.56)

        def fn(X, Y, Z):
            x, y, z = ((X - p[0]) * q[0] + (Y - p[1]) * q[1] + (Z - p[2]) * q[2] for q in (side, back, e))
            t = np.clip(z / L, 0, 1)
            y = y - 0.55 * L * t ** 1.6
            half = 0.5 * w * (0.72 + 1.1 * t - 1.75 * t ** 2.4) + 0.05
            half = np.maximum(half, config.fdm_pick(0.3, 0.5))
            k = np.abs(y) / half
            rib = 0.2 * np.exp(-(y / 0.26) ** 2)
            if not config.FDM:
                rib = rib + 0.1 * np.cos(2 * math.pi * (z - 0.8 * np.abs(y)) / 0.85) * np.clip(k * 3, 0, 1)
            thick = th * (1.25 - 0.4 * t) + rib * np.clip(1.3 - k, 0, 1)
            return smax(smax(np.abs(x) - thick, (np.abs(y) - half) * 0.7, 0.22), np.maximum(z - L, -1.2 - z), 0.25) * 0.85
        super().__init__(fn, p - L - w, p + L + w)


def _on_body(f, sw, s, a, reach=8.0):
    p, t, d, sd, r = sw.at(s)
    e = _n(d * math.cos(a) + sd * math.sin(a))
    q = f.surface_point(p, e, r + 1.8)
    return (p + e * r if q is None else q), e, t, d, sd, r


def _plates(f, sw, J):
    for j in range(2, len(J) - 2):
        s = J[j] + 0.32 * (J[j + 1] - J[j])
        p, *_, r = sw.at(s)
        if p[2] < 0.5 or s > sw.L - 5.5 or (config.FDM and r < 1.7):
            continue
        k = r / 4.6
        up = math.exp(-((p[2] - 17) / 13) ** 2)
        for sg in (-1, 1):
            q, e, t, d, sd, r = _on_body(f, sw, s, sg * 0.5)
            f.add(Leaf(q - e * 0.35, e + sd * sg * 0.15, -t, (2.7 + 2.0 * up) * k ** 0.8 + 0.4, (2.5 + 0.7 * up) * k ** 0.8 + 0.3), k=0.22)


def _leg(f, P, r0, k):
    """Jointed leg through P: each piece widens to a collared joint with a spur; the last is a curved dagger."""
    lo = config.fdm_pick(0.36, 0.58)
    R = [r0, r0 * 0.78, r0 * 0.6]
    for i in range(3):
        a, b = P[i], P[i + 1]
        d = _n(b - a)
        ra = max(R[i] * 0.78, lo)
        if i < 2:
            spur = k > 0.75
            f.add(_limb([a, a * 0.55 + b * 0.45, b - d * 0.2], [ra, ra * 1.06, max(R[i] * 1.05, lo)], 4), k=0.25 if i == 0 else 0.07)
            f.add(Sphere(b, max(R[i] * 0.88, lo)), k=0.05)
            o = _n(_n(b - a) - _n(P[i + 2] - b))  # spur on the outside of the bend
            if spur:
                f.add(Cone(b - d * 0.35 + o * R[i] * 0.5, b + d * 0.35 * k + o * (R[i] + 0.55 * k), config.fdm_pick(0.44, 0.58), config.fdm_pick(0.24, 0.52)), k=0.12)
        else:
            f.add(_limb([a, a * 0.5 + b * 0.5 + _n(a - P[1]) * 0.35 * k, b], [max(R[i], lo), max(R[i] * 0.8, lo), config.fdm_pick(0.25, 0.53)], 6), k=0.06)


def _legs(f, sw, J):
    for j in range(1, len(J) - 1):
        s = 0.5 * (J[j] + J[j + 1])
        p, t, d, sd, r = sw.at(s)
        if s > sw.L - 7.0 or s < 2.5 or p[2] < ICE + 0.6:
            continue
        k = min(r / 4.3, 1.0) ** 0.8
        if r < 2.6:  # short legs on every other segment of the tail
            k *= 0.9
            if j % 2:
                continue
        for sg in (-1, 1):
            e = sd * sg
            root = p + _n(e - d * 0.32) * r * 0.86
            w = math.sin(j * 1.15 + 0.7 * sg)
            if r > 3.0 and p[1] > 8.0:  # hump: planted on the ice, or groping for it
                out = _n(A(e[0], e[1], 0))
                fw = A(t[0], t[1], 0)
                foot = root * (1, 1, 0) + out * 3.4 + fw * 1.5 * w
                q = math.hypot(foot[0], foot[1])
                foot *= min(1.0, 21.4 / q)
                hang = root[2] - ICE > 7.0
                foot[2] = root[2] - 7.2 if hang else max(ICE - 0.2, root[2] - 7.4)
                knee = root + out * 2.6 + A(0, 0, 1.0) + fw * 0.5 * w
                q = math.hypot(knee[0], knee[1])
                knee[:2] *= min(1.0, 22.2 / q)
                mid = knee * 0.45 + foot * 0.55 + out * 0.9
                q = math.hypot(mid[0], mid[1])
                mid[:2] *= min(1.0, 22.4 / q)
                P = [root, knee, mid, foot]
            else:
                P = [root]
                for v, L in ((e * 1.0 + d * 0.25 + t * 0.45 * w, 4.5), (e * 0.55 - d * 0.75 + t * (0.25 + 0.5 * w), 4.2), (-d * 0.95 - e * 0.32 + t * (0.35 + 0.4 * w), 5.0)):
                    P.append(P[-1] + _n(v) * L * k)
            _leg(f, P, 1.12 * k, k)


def _tail(f, sw):
    """Last pair of legs, long and trailing, as on a centipede."""
    p, t, d, sd, r = sw.at(0.3)
    for sg in (-1, 1):
        q = [p + sd * sg * 0.4, p - t * 2.4 + sd * sg * 1.7 + d * 0.3, p - t * 4.4 + sd * sg * 2.6 + d * 1.2, p - t * 6.0 + sd * sg * 2.3 + d * 2.6]
        f.add(_limb(q, [0.75, 0.62, 0.5, config.fdm_pick(0.24, 0.5)], 7), k=0.15)
        for i in (1, 2):
            f.add(Sphere(q[i], config.fdm_pick(0.68, 0.75)), k=0.12)


# ------------------------------------------------------------------ head
def _head(f):
    L, pick = HD, config.fdm_pick
    lb = lambda P, q, n=6: _limb([L.p(v) for v in P], q, n)  # noqa: E731
    jaw = rot_matrix(30, 0, 0)
    K = lambda x, y, z: A(0, -0.4, -2.2) + jaw @ A(x, y, z)  # noqa: E731
    ops = [("add", L.ell((0, 1.6, -0.4), (4.3, 4.8, 3.5)), 0.5),
           ("add", L.ell((0, -3.4, 0.7), (3.7, 4.2, 1.9), rot_matrix(6, 0, 0)), 0.6),   # upper jaw
           ("add", L.ell(K(0, -3.2, -0.7), (3.1, 4.6, 1.35), jaw), 0.6),                 # dropped lower jaw
           ("sub", L.ell((0, -5.0, -2.5), (2.75, 5.2, 2.2), rot_matrix(16, 0, 0)), 0.35),
           ("sub", L.ell((0, -0.9, -1.7), (1.8, 2.8, 1.5)), 0.4),
           ("add", L.ell((0, 0.9, 1.5), (5.7, 5.0, 2.0), rot_matrix(4, 0, 0)), 0.15)]    # head shield
    for s in (-1, 1):
        ops += [("add", L.ell((s * 3.9, -0.2, -1.9), (1.8, 2.7, 1.9)), 0.5),             # cheek, root of the mandible
                ("sub", L.ell((s * 1.7, -0.9, 3.75), (0.42, 3.8, 0.5), rot_matrix(9, 0, s * 14)), 0.3),   # grooves of the shield
                ("add", lb([(s * 0.9, -6.3, 2.0), (s * 2.6, -4.3, 2.9), (s * 4.7, -1.6, 2.9), (s * 5.6, 1.6, 2.2)], [0.5, 0.8, 0.95, 0.6]), 0.25)]  # hooded brow
    ops += [("add", lb([(0, -6.6, 2.0), (0, -3.0, 3.1), (0, 1.0, 3.9), (0, 5.2, 3.0)], [0.4, 0.55, 0.75, 0.5]), 0.35)]
    f.apply_ops(ops)
    for s in (-1, 1):
        for i in range(8):  # knobs along the back rim of the shield, and a scatter over its lobes
            w = math.radians(12 + 13 * i)
            c = f.surface_point(L.p((s * 5.1 * math.sin(w), 0.9 + 4.4 * math.cos(w), 1.5)), L.R[:, 2], 4.0)
            if c is not None:
                f.add(Sphere(c - L.R[:, 2] * 0.12, 0.5 + 0.08 * (i % 2)), k=0.12)
        for x, y, q in ((1.0, 2.6, 0.42), (2.9, 1.9, 0.5), (3.5, 0.2, 0.42), (2.7, -0.6, 0.36), (1.0, 0.4, 0.36), (3.0, 3.4, 0.4), (4.4, 1.3, 0.38)):
            c = f.surface_point(L.p((s * x, y, 1.5)), L.R[:, 2], 4.0)
            if c is not None:
                f.add(Sphere(c - L.R[:, 2] * 0.1, q), k=0.12)
        for (x, y, z), r in (((4.35, -2.6, 1.55), 1.5), ((2.75, -5.3, 1.75), 0.95)):  # faceted eyes
            c, w = L.p((s * x, y, z)), 0.5
            f.sub(Sphere(c + L.R @ A(s * 0.25, -0.2, -0.05), r * 1.1), k=0.15)

            def eye(X, Y, Z, c=c, r=r, w=w):
                q = [(L.R[0, i] * (X - c[0]) + L.R[1, i] * (Y - c[1]) + L.R[2, i] * (Z - c[2])) for i in range(3)]
                g = np.cos(2 * math.pi * q[1] / w) + np.cos(math.pi * (q[1] + 1.732 * q[2]) / w) + np.cos(math.pi * (q[1] - 1.732 * q[2]) / w)
                return np.sqrt(q[0] ** 2 + q[1] ** 2 + q[2] ** 2) - r - (0.0 if config.FDM else 0.035) * g
            f.add(Func(eye, c - r - 0.2, c + r + 0.2), k=0.03)
        # budding frill: a fan of short spines behind the shield
        for (x, y, z), (dx, dy, dz), n, r in (((4.9, 1.8, 0.4), (1.0, 0.45, -0.25), 3.6, 0.8), ((5.0, 3.0, 1.4), (0.9, 0.75, 0.15), 4.8, 0.95),
                                              ((4.0, 4.4, 2.3), (0.7, 0.95, 0.5), 5.4, 1.0), ((2.2, 5.1, 3.0), (0.32, 1.0, 0.75), 4.8, 0.9)):
            a, d = A(s * x, y, z), _n(A(s * dx, dy, dz))
            f.add(lb([a - d * 0.8, a + d * n * 0.5, a + d * n + A(0, 0, 0.5)], [r, r * 0.68, pick(0.2, 0.5)], 6), k=0.35)
        # mandible: ringed root, sickle blade, saw teeth inside
        M = [(s * 4.4, -1.6, -2.1), (s * 7.5, -4.4, -2.5), (s * 8.3, -8.6, -3.0), (s * 6.2, -12.2, -3.4), (s * 2.7, -14.0, -3.5)]
        f.add(lb(M, [1.75, 1.6, 1.3, 0.95, pick(0.28, 0.5)], 9), k=0.3)
        f.add(lb([A(q) + A(s * 0.35, 0, 0.55) for q in M[1:4]], [0.75, 0.8, 0.45], 8), k=0.3)  # upper ridge
        for t in (0.35, 0.62, 0.89):
            c = A(M[0]) * (1 - t) + A(M[1]) * t
            n = _n(A(M[1]) - A(M[0]))
            f.sub(_limb([L.p(c + axes(n) @ A(1.95 * math.cos(w), 1.95 * math.sin(w), 0)) for w in np.linspace(0, 2 * math.pi, 13)], [0.3] * 2, 2), k=0.12)
        Q = [A(q) for q in M]
        for i, t in enumerate(np.linspace(1.45, 3.45, pick(7, 5))):
            j = int(t)
            c = Q[j] * (1 - t + j) + Q[j + 1] * (t - j)
            d = _n(Q[j + 1] - Q[j])
            inn = A(0, -7.5, -3.0) - c
            inn = _n(inn - d * (inn @ d))
            w = np.interp(t, range(5), (1.75, 1.6, 1.3, 0.95, 0.4))
            f.add(L.cone(c + inn * w * 0.6, c + inn * (w + 1.15 - 0.07 * i) + d * 0.4, pick(0.62, 0.7), pick(0.22, 0.5)), k=0.12)
        # feelers under the jaw
        f.add(lb([K(s * 2.4, -1.6, -1.2), K(s * 3.6, -3.6, -2.6), K(s * 3.0, -6.6, -2.4), K(s * 1.7, -8.0, -0.8)], [0.75, 0.6, 0.5, pick(0.32, 0.5)], 7), k=0.2)
        for q in ((3.6, -3.6, -2.6), (3.0, -6.6, -2.4)):
            f.add(L.sphere(K(s * q[0], q[1], q[2]), 0.72), k=0.12)
        # antennae, beaded
        W = [(s * 1.7, -5.2, 2.6), (s * 3.2, -7.2, 6.2), (s * 6.6, -4.6, 10.4), (s * 10.2, 1.8, 11.4), (s * 11.8, 8.2, 8.6), (s * 11.0, 11.6, 5.6)]
        f.add(L.sphere(W[0], 1.0), k=0.25)
        ant = _limb([L.p(q) for q in W], [0.62, 0.56, 0.5, 0.44, 0.38, 0.32] if not config.FDM else [0.68, 0.62, 0.6, 0.58, 0.55, 0.52], 12)
        f.add(ant, k=0.12)
        for i, c in enumerate(ant.segs[3::2]):
            f.add(Sphere(c.bbox()[0] * 0.5 + c.bbox()[1] * 0.5, (0.72 if config.FDM else 0.7 - 0.009 * i)), k=0.08)
    # teeth: outer rows of both jaws, a shorter row inside
    r = pick(0.36, 0.52)
    for t in np.radians(pick((-84, -63, -44, -26, -9, 9, 26, 44, 63, 84), (-80, -48, -17, 17, 48, 80))):
        n = 2.3 * (0.6 + 0.4 * math.cos(t)) * (1.25 if 0.2 < abs(t) < 0.6 else 1.0)
        b = A(2.85 * math.sin(t), -3.7 - 3.5 * math.cos(t), -0.35)
        f.add(lb([b, b + A(0, 0.1, -0.6 * n), b + A(-0.1 * math.sin(t), 0.6, -n)], [r * 1.25, r, pick(0.15, 0.45)], 4), k=0.1)
        b = K(2.55 * math.sin(t * 0.95), -3.3 - 4.1 * math.cos(t * 0.95), 0.0)
        u = jaw @ A(0, 0.12, 1.0)
        f.add(lb([b, b + u * 0.6 * n, b + u * n + A(0, 0.4, 0)], [r * 1.25, r, pick(0.15, 0.45)], 4), k=0.1)
    if not config.FDM:
        for t in np.radians((-60, -30, 0, 30, 60)):
            b = A(1.9 * math.sin(t), -2.4 - 2.3 * math.cos(t), -0.35)
            f.add(L.cone(b, b + A(0, 0.4, -1.3), 0.36, 0.16), k=0.08)
    f.add(lb([K(0, -0.4, 0.2), K(0, -3.0, 0.75), K(0.2, -5.6, 0.9), K(0.6, -7.4, 2.2)], [1.1, 1.0, 0.75, pick(0.34, 0.52)], 6), k=0.25)  # tongue


# ------------------------------------------------------------------ ice
def _slab(c, R, rx, ry, t, seed):
    """Broken plate of ice: an irregular polygon with layered edges."""
    rng = np.random.default_rng(seed)
    n = 6
    w = np.linspace(0, 2 * math.pi, n, endpoint=False) + rng.uniform(-0.3, 0.3, n)
    N = np.stack([np.cos(w), np.sin(w)], 1)
    h = np.sqrt((rx * N[:, 0]) ** 2 + (ry * N[:, 1]) ** 2) * rng.uniform(0.78, 1.0, n)
    tilt = rng.uniform(-0.25, 0.25, n)
    nz = Noise2(1.5, seed)
    c = A(c)

    def fn(X, Y, Z):
        x, y, z = (R[0, i] * (X - c[0]) + R[1, i] * (Y - c[1]) + R[2, i] * (Z - c[2]) for i in range(3))
        e = np.max([x * a + y * b - q + z * k for (a, b), q, k in zip(N, h, tilt)], 0)
        layer = config.fdm_pick(0.06, 0.03) * np.cos(2 * math.pi * z / 0.62)
        return smax(np.abs(z) - t + 0.08 * nz(x, y), e + layer, 0.1) * 0.85
    b = max(rx, ry) + t
    return Func(fn, c - b, c + b)


def _ice(f, sw, R, seed):
    """Ice sheet with holes where the body passes through, water, cracks, snow. Returns the holes [(x, y, r)]."""
    rng = np.random.default_rng(seed)
    z = sw.P[:, 2] - 1.0
    holes = []
    for i in np.nonzero(z[:-1] * z[1:] < 0)[0]:
        slope = abs(sw.T[i][2])
        holes.append((*sw.P[i][:2], sw.r[i] * (1.0 + 0.35 * (1 - slope)) + 1.5))
    holes[-1] = (holes[-1][0], holes[-1][1] - 0.6, 7.7)
    n1, n2, n3 = Noise2(2.6, seed), Noise2(0.8, seed + 1), Noise2(6.0, seed + 2)
    sides = [np.sort(rng.uniform(0, 2 * math.pi, 9)) for _ in holes]

    def sheet(X, Y, Z):
        x, y = X[:, :, 0], Y[:, :, 0]
        x, y = np.broadcast_arrays(x, y)
        hole = np.full(x.shape, 99.0)
        rip = np.zeros(x.shape)
        for (hx, hy, r), w in zip(holes, sides):
            q = np.hypot(x - hx, y - hy)
            poly = np.max([(x - hx) * math.cos(v) + (y - hy) * math.sin(v) - r * (0.9 + 0.1 * math.sin(5 * v)) for v in w], 0)
            hole = np.minimum(hole, np.maximum(poly, q - r * 1.25))
            rip += 0.14 * np.cos(2 * math.pi * q / 1.35) * np.exp(-((q - r * 0.8) / 2.6) ** 2)
        hole = hole + 0.45 * n1(x, y) + 0.1 * n2(x, y)
        snow = np.clip((n3(x, y) - 0.1) * 2.2, 0, 1) * np.clip((hole - 1.2) / 2.0, 0, 1)
        top = ICE + 0.05 * n1(x, y) + snow * (0.42 + 0.1 * n1(1.4 * x, 1.4 * y))
        edge = np.hypot(x, y) - (R - 1.5) + 0.35 * n1(x + 9, y) + 0.1 * n2(x, y)
        hole, edge, top, rip = (q[:, :, None] for q in (hole, edge, top, rip))
        lay_ = config.fdm_pick(0.06, 0.03) * np.cos(2 * math.pi * Z / 0.6)
        ice = smax(smax((Z - top) * 0.9, (-hole + lay_) * 0.8, 0.12), (edge + lay_) * 0.8, 0.12)
        return smin(ice, Z - WATER - rip, 0.1)
    f.add(Func(sheet, (-R, -R, -0.7), (R, R, ICE + 1.4)))
    # cracks running out from the holes
    for (hx, hy, r), n in zip(holes, (4, 4, 5, 9)):
        for i in range(n):
            a = 2 * math.pi * (i + rng.uniform(-0.25, 0.25)) / n
            p, P, wd = A(hx + r * 0.8 * math.cos(a), hy + r * 0.8 * math.sin(a), ICE + 0.12), [], 0.42
            for m in range(rng.integers(5, 9)):
                P.append(p)
                a += rng.uniform(-0.55, 0.55)
                p = p + A(math.cos(a), math.sin(a), 0) * rng.uniform(1.4, 2.4)
            f.sub(_limb(P, np.linspace(wd, 0.16, len(P)), 1), k=0.05)
            q = P[len(P) // 2]
            f.sub(_limb([q, q + A(math.cos(a + 0.9), math.sin(a + 0.9), 0) * 2.4], [0.28, 0.12], 1), k=0.05)
    return holes


def _slabs(f, holes, sw, seed):
    """Plates heaved up round the holes, leaning outward, and lumps thrown clear."""
    rng = np.random.default_rng(seed + 5)
    low = sw.P[(sw.P[:, 2] > -3) & (sw.P[:, 2] < 9)]
    done = []
    for (hx, hy, r), n in zip(holes, (4, 5, 6, 9)):
        big = r > 7
        for i in range(n):
            a = 2 * math.pi * (i + rng.uniform(-0.2, 0.2)) / n + (0.2 if big else 0.9)
            o = A(math.cos(a), math.sin(a), 0)
            rx, ry = (rng.uniform(2.6, 3.9), rng.uniform(2.3, 3.4)) if big else (rng.uniform(1.6, 2.3), rng.uniform(1.4, 2.2))
            tilt = rng.uniform(28, 62)
            c = A(hx, hy, 0) + o * (r + rx * 0.45) + A(0, 0, ICE + 0.62 * rx * math.sin(math.radians(tilt)))
            if math.hypot(c[0], c[1]) + rx * 0.5 > 22.6 or np.hypot(*(np.array([-13.0, -11.4]) - c[:2])) < 5.2:
                continue
            if np.min(np.linalg.norm(low - c, axis=1)) < (5.0 if big else 3.4) or any(np.linalg.norm(c - q) < 2.9 for q in done):
                continue
            done.append(c)
            Rm = rot_matrix(0, 0, math.degrees(a)) @ rot_matrix(rng.uniform(-14, 14), tilt, 0)
            t = config.fdm_pick(0.72, 0.85)
            f.add(_slab(c, Rm, rx, ry, t, seed + 31 * len(done)), k=0.06)
            foot = c - Rm[:, 2] * 0.9 + o * 0.8  # packed snow and brash under it
            f.add(Ellipsoid(foot * (1, 1, 0) + A(0, 0, ICE), (rx * 0.75, rx * 0.75, max(c[2] - ICE, 0.7) * 0.85)), k=0.3)
    for i in range(34):
        a, q = rng.uniform(0, 2 * math.pi), rng.uniform(7, 21.5)
        x, y = q * math.cos(a), q * math.sin(a)
        if min(math.hypot(x - h[0], y - h[1]) - h[2] for h in holes) < 0.5:
            continue
        p = lay(f, x, y, 0.15, 3.2)
        e = rng.uniform(0.45, 1.05)
        if p[2] < 2.6:
            f.add(_slab(p, rot_matrix(*rng.uniform(-28, 28, 2), rng.uniform(0, 180)), e, e * 0.8, max(e * 0.6, config.fdm_pick(0.45, 0.6)), seed + 700 + i), k=0.05)


def _sled(f):
    """Sled standing on end in a crack: two runners curled at the front, cross slats, a chest and a bedroll lashed on."""
    pick = config.fdm_pick
    # local frame: +y toward the front of the sled, +z out of its deck
    y = _n(A(-0.30, -0.34, 1.0))
    z = _n(A(0.66, -0.62, 0.0) - y * (A(0.66, -0.62, 0.0) @ y))
    L = Local((-14.6, -10.4, ICE), np.stack([np.cross(y, z), y, z], 1))
    r = pick(0.42, 0.58)
    f.sub(Ellipsoid(A(-14.4, -10.6, ICE), (3.8, 2.6, 1.0), rot_matrix(0, 0, 45)), k=0.15)
    for s in (-1, 1):
        f.add(_limb([L.p(q) for q in ((s * 2.5, -2.4, -1.2), (s * 2.5, 4.0, -1.2), (s * 2.5, 9.6, -1.2), (s * 2.5, 12.2, -0.3), (s * 2.4, 12.6, 1.4), (s * 2.3, 11.2, 1.9))], [r * pick(1.15, 1.25)] * 6, 8), k=0.05)
        f.add(_limb([L.p((s * 2.3, -2.4, 0.2)), L.p((s * 2.3, 10.8, 0.2))], [r, r], 2), k=0.05)
        for q in (0.8, 4.4, 8.0):
            f.add(L.cone((s * 2.5, q, -1.2), (s * 2.3, q, 0.2), r), k=0.08)
    f.add(L.box((0, 4.4, 0.05), (2.35, 5.9, pick(0.3, 0.45)), 0.1), k=0.05)
    for i in range(8):  # slats
        f.add(L.box((0.12 * (-1) ** i, -1.0 + 1.55 * i, 0.4), (2.95 + 0.15 * math.sin(3 * i), 0.62, pick(0.34, 0.5)), 0.12, rot_matrix(0, 0, 3 * math.sin(5 * i))), k=0.03)
    f.add(_limb([L.p((-2.3, 11.9, 0.9)), L.p((2.3, 11.9, 0.9))], [r * pick(1.05, 1.2)] * 2, 2), k=0.05)
    # chest
    f.add(L.box((0.1, 2.6, 2.1), (1.95, 2.1, 1.5), 0.15), k=0.04)
    f.add(L.ell((0.1, 2.6, 3.5), (2.05, 2.2, 0.75)), k=0.1)
    for q in (1.2, 4.0):
        f.add(L.box((0.1, q, 2.35), (2.12, 0.3, 1.75), 0.12), k=0.05)
    f.add(L.box((0.1, 0.45, 3.0), (0.42, 0.22, 0.5), 0.1), k=0.05)
    # bedroll across, its end a spiral
    a, b = A(-2.7, 6.9, 2.1), A(2.8, 6.9, 2.1)
    f.add(L.cone(a, b, 1.5), k=0.05)
    f.sub(L.box((-4.55, 6.9, 2.1), (1.3, 2, 2)), k=0.1)
    f.sub(L.box((4.65, 6.9, 2.1), (1.3, 2, 2)), k=0.1)
    if not config.FDM:
        for x in (-3.25, 3.35):
            f.sub(_limb([L.p((x, 6.9 + (0.2 + 0.085 * w) * math.cos(w), 2.1 + (0.2 + 0.085 * w) * math.sin(w))) for w in np.linspace(0, 13, 40)], [0.13] * 2, 1), k=0.03)
    for x in (-1.6, 1.7):  # straps
        P = [L.p((x, 6.9 + 1.55 * math.cos(w), 2.1 + 1.55 * math.sin(w))) for w in np.linspace(-0.9, math.pi + 0.9, 14)]
        f.add(_limb(P, [pick(0.3, 0.42)] * 2, 2), k=0.05)
    for s in (-1, 1):  # lashing crossed over the chest
        f.add(_limb([L.p(q) for q in ((-s * 2.7, 0.2, 0.6), (-s * 2.05, 0.7, 3.2), (0.1, 2.6, 4.3), (s * 2.2, 4.6, 3.2), (s * 2.7, 5.0, 0.6))], [pick(0.28, 0.42)] * 2, 6), k=0.06)
    # snapped trace, trailing over the ice
    P = [L.p((0, 12.0, 0.9)), L.p((0.2, 11.0, 3.2)), L.p((0.5, 7.0, 5.2))]
    f.add(_limb(P, [pick(0.34, 0.5)] * 3, 7), k=0.08)
    f.add(_limb([P[-1], L.p((0.4, 5.6, 4.6)), L.p((0.1, 4.6, 4.0))], [pick(0.34, 0.5)] * 3, 5), k=0.08)
    f.add(Ellipsoid(A(-14.8, -10.6, 0.6), (4.2, 3.4, 1.6), rot_matrix(0, 0, 45)), k=0.5)  # slush it stands in


def _tracks(f):
    """Boot prints from the sled over the edge."""
    p, a = A(-9.6, -13.4, 0), math.radians(-52)
    for i in range(5):
        d = A(math.cos(a), math.sin(a), 0)
        n = A(-d[1], d[0], 0)
        q = p + n * (0.85 if i % 2 else -0.85)
        if math.hypot(q[0], q[1]) < 21.6:
            z = lay(f, q[0], q[1], 0.0, 3.0)[2]
            R = np.stack([d, n, A(0, 0, 1.0)], 1)
            for o, s in ((0.62, (1.0, 0.66, 0.62)), (-0.85, (0.58, 0.55, 0.62))):
                f.add(Ellipsoid(q * (1, 1, 0) + d * o + A(0, 0, z - 0.1), (s[0] + 0.5, s[1] + 0.5, 0.42), R), k=0.15)
            for o, s in ((0.62, (1.0, 0.66, 0.62)), (-0.85, (0.58, 0.55, 0.62))):
                f.sub(Ellipsoid(q * (1, 1, 0) + d * o + A(0, 0, z + 0.12), s, R), k=0.05)
        p = p + d * 3.0
        a += 0.13


def build(seed=1093):
    global HEAD_TOP
    D = META["diam"]
    R = base_dims(D)[0]
    f = new_field(D, 46.0, config.fdm_pick(0.115, 0.13))
    sw = _spine()
    J = _joints(sw)
    holes = _ice(f, sw, R, seed)
    _tracks(f)
    _slabs(f, holes, sw, seed)
    _sled(f)
    _body(f, sw, J, seed)
    _plates(f, sw, J)
    _legs(f, sw, J)
    _tail(f, sw)
    _head(f)
    f.d -= config.fdm_pick(0.035, 0.065)  # a little thicker all over: claws, spurs, rims and lashings
    HEAD_TOP = float(HD.p((0, 1.0, 4.6))[2])
    return finish(f, D, config.vox(0.0155))


def measure_height(m):
    """Top of the head shield above the base top (antennae excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/young_remorhaz.py",
#  "items": [
#   {"id": "detail:young_remorhaz", "name": "Young Remorhaz", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.2, "preview": "dnd-minis/previews/detail/young_remorhaz.jpg", "hp": 93, "armor_class": 14, "challenge": 5.0, "stat_block": "Young Remorhaz (Monster Manual 2014)", "engraved": "HP 93",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["fire", "piercing"],
#     "environment": ["arctic", "mountain"],
#     "features": ["antennae", "broken ice", "heat plates", "mandibles", "many legs", "segmented body"],
#     "gear": ["sled"],
#     "immunity": ["cold", "fire"],
#     "pose": ["breaching through lake ice in three places, bending down to strike"],
#     "race": ["remorhaz"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "mandibles"]}}
#  ]}
# ///

"""Ankheg, Large, 50 mm base: reared out of the king's road, spitting acid on a dwarf's shield.

Detail pass, sculpted from scratch:
- Pose: the body stands up out of a crater in the paving and hooks over at the neck; the forelegs are raised to strike,
  the other two pairs are braced on the road. The dwarf kneels under the jaws, shield up, axe drawn back.
- Shell: overlapping tergites with a lifted, scalloped rear edge, a keel, side ridges, warts and pits; a spine at each
  end; folded plates on the belly. Three crossbow bolts stuck in it have not slowed it down.
- Head: wedge-shaped, under a flared neck shield with ribs and a spiked rim; faceted compound eyes, sickle mandibles
  with inner teeth, two pairs of palps, beaded antennae swept back.
- Acid: a ropy jet that bursts on the shield, eats holes through its rim, and runs off into a bubbling pool.
- Base: cobbled road with verges, paving heaved up in slabs round the crater, a milestone, a broken cart wheel, grass.
In FDM the thin parts are thicker and the facets, mail, pits and wood grain are left out.

Engraved HP 39 (SRD 5.1 Ankheg).

Conventions: millimetres, Z up, x > 0 is its left side. The scene is built in the frame F, turned so that the ankheg
strikes toward -X, -Y (front left in the front view); z = 0 at the base top.
"""
import math

import numpy as np
from scipy.interpolate import CubicSpline
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, heightfield
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Func, Local, Noise3, Sphere, rot_matrix, smax
from detailed.bulette import _in
from detailed.canine import FlatCone, _n, _smoothstep
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.yokai_kit import A, axes, cloth, finish, lay, new_field

META = {"name": "Ankheg", "diam": 50.0, "size": "L", "height": 28.1, "color": (158, 142, 108)}
TAGS = {"category": "monster", "race": "ankheg", "creature_type": "monstrosity", "role": "burrower",
        "weapons": ["mandibles", "acid"], "gear": ["dwarf's shield", "battleaxe", "cart wheel", "milestone"], "armor": "none",
        "features": ["carapace", "mandibles", "antennae", "compound eyes", "burrowing", "six legs", "acid spray"],
        "pose": "reared out of a paved road, spitting acid on a kneeling dwarf's shield"}
TOP = None

F = Local((0, 0, 0), rot_matrix(0, 0, -37))
HOLE = A(0.5, 10.6)
SPINE = [(0, -0.6, 22.6), (0, 3.6, 22.0), (0.2, 7.6, 17.4), (0.5, 9.8, 11.0), (0.6, 10.6, 4.0), (0.6, 10.8, -3.0)]
HD = Local(F.p((0, -2.4, 22.6)), F.R @ rot_matrix(27, 0, 0) @ rot_matrix(0, 5, 0))
DW = Local(F.p((0.4, -16.4, 0.35)), F.R @ rot_matrix(0, 0, 180))                    # the dwarf faces the ankheg
ROW = 4.3


# ------------------------------------------------------------------ the ankheg
class Shell:
    """Segmented trunk along SPINE."""
    TS = (0, 0.14, 0.36, 0.65, 1.0)
    W = (3.9, 5.2, 6.1, 5.7, 6.2)
    U = (3.4, 4.6, 5.3, 5.0, 5.4)
    V = (3.0, 3.9, 4.7, 4.6, 5.0)

    def __init__(self):
        P = A([F.p(p) for p in SPINE])
        u = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
        S = CubicSpline(u / u[-1], P)
        T = np.linspace(0, 1, 600)
        self.C, D = S(T), S(T, 1)
        self.D = D / np.linalg.norm(D, axis=1, keepdims=True)
        dor = F.R @ A(0, 0.72, 0.7)
        N = dor - self.D * (self.D @ dor)[:, None]
        self.N = N / np.linalg.norm(N, axis=1, keepdims=True)
        self.B = np.cross(self.D, self.N)
        self.s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(self.C, axis=0), axis=1))])
        self.w, self.u, self.v = (np.interp(T, self.TS, q) for q in (self.W, self.U, self.V))
        self.tree = cKDTree(self.C)

    def at(self, s, deg, lift=0.0):
        """Point of the smooth trunk at arc length s and angle deg from the dorsal line, and the outward direction."""
        i = int(np.argmin(np.abs(self.s - s)))
        a = math.radians(deg)
        o = self.B[i] * math.sin(a) * self.w[i] + self.N[i] * math.cos(a) * (self.u[i] if abs(deg) < 90 else self.v[i])
        return self.C[i] + o + _n(o) * lift, _n(o), self.D[i]

    def prim(self):
        pick = config.fdm_pick
        pits = Noise3(0.6, 77)
        m = 8.6

        def fn(X, Y, Z):
            XX, YY, ZZ = np.broadcast_arrays(X, Y, Z)
            Q = np.stack([XX.ravel(), YY.ravel(), ZZ.ravel()], 1)
            dist, i = self.tree.query(Q, workers=-1, distance_upper_bound=m)
            ok = np.isfinite(dist)
            out = np.full(len(Q), 3.0)
            q, i = Q[ok], i[ok]
            r = q - self.C[i]
            a, b, g = (np.einsum("ij,ij->i", r, M[i]) for M in (self.B, self.N, self.D))
            hh = np.where(b > 0, self.u[i], self.v[i])
            w = self.w[i]
            d = (np.sqrt((a / w) ** 2 + (b / hh) ** 2) - 1) * np.minimum(w, hh)
            th = np.degrees(np.arctan2(a / w, b / hh))
            at = np.abs(th)
            s = self.s[i] + np.clip(g, -0.2, 0.2)
            # tergites: rear edge drawn out over the keel and at the sides
            e = s - 0.7 * np.exp(-(th / 16) ** 2) - 0.8 * np.exp(-((at - 88) / 16) ** 2) - pick(0.12, 0.0) * np.sin(np.radians(th) * 14)
            v = e / ROW + 0.5
            t = v - np.floor(v)
            rise = 1.35 * (0.06 + 0.94 * t ** 0.9)
            rim = 0.28 * np.clip(1 - np.abs((1 - t) * ROW - 0.55) / 0.35, 0, 1) - pick(0.2, 0) * np.clip(1 - np.abs((1 - t) * ROW - 1.15) / 0.22, 0, 1)
            keel = 0.55 * np.clip(1 - at / 7.5, 0, 1) + 0.42 * np.clip(1 - np.abs(at - 48) / 6, 0, 1)
            wart = 0
            for c, tc, rr in ((22, 0.52, 0.85), (68, 0.5, 0.8), (35, 0.28, 0.5), (11, 0.3, 0.45)):
                x2 = (np.radians(at - c) * w) ** 2 + ((t - tc) * ROW) ** 2
                wart = wart + 0.6 * rr * np.sqrt(np.clip(1 - x2 / rr ** 2, 0, 1))
            h = rise + (rim + keel * np.sin(math.pi * np.clip(t, 0.05, 0.85)) + pick(1, 0.7) * wart)
            h = h - pick(0.3, 0.0) * np.clip(pits(q[:, 0], q[:, 1], q[:, 2]) - 0.5, 0, 1)
            h = h * _smoothstep(0, pick(0.8, 1.0), (1 - t) * ROW)
            # belly: narrow plates with folds between them
            vb = 2 * s / ROW
            fold = 0.75 * np.abs(np.sin(math.pi * vb + 0.25 * np.cos(np.radians(th) * 4))) ** 0.55
            fold = fold + 0.2 * np.clip(1 - np.abs(at - 150) / 7, 0, 1)
            k = np.clip((at - 103) / 8 + 0.5, 0, 1)
            d = np.maximum(d - h * (1 - k) - fold * k, np.abs(g) - 0.35)
            out[ok] = d * 0.7
            return out.reshape(XX.shape)
        return Func(fn, self.C.min(0) - m, self.C.max(0) + m)


def _trunk(f):
    pick = config.fdm_pick
    S = Shell()
    f.add(S.prim())
    j = 0
    s = ROW * 0.5
    while s < S.s[-1] - 7:                                                      # side spines on every plate
        for sd in (-1, 1):
            p, o, d = S.at(s - 0.2, sd * 88, 0.4)
            f.add(_limb([p, p + o * 1.7 + d * 0.8, p + o * 2.5 + d * 2.3], [1.0, 0.75, pick(0.3, 0.5)], 5), k=0.3)
        s += ROW
        j += 1
    for s, deg, tilt in ((10.4, -28, 0.5), (12.6, 24, -0.3), (17.5, -60, 0.2)):  # crossbow bolts
        p, o, d = S.at(s, deg, 0.0)
        u = _n(o + d * tilt - S.D[0] * 0.1)
        q = p + u * 5.4
        f.add(Cone(p, q, pick(0.36, 0.56)), k=0.1)
        M = axes(u)
        for i in range(3):
            a = 2 * math.pi * i / 3
            w = M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a)
            f.add(FlatCone(q - u * 1.9 + w * 0.35, q - u * 0.1 + w * 0.55, 0.45, 0.42, pick(0.62, 0.95), side=w, rr=0.15), k=0.06)
    return S


def _leg(f, pts, r, claws=2, spines=5, claw=None):
    """Jointed leg through root, knee, ankle and foot: flattened segments with a ridge, knobbed joints, spines, claws."""
    pick = config.fdm_pick
    P = [A(F.p(p)) for p in pts]
    root, kn, an, ft = P
    up = _n(kn - (root + an) / 2)
    f.add(Ellipsoid(root, (r * 1.7, r * 1.7, r * 1.35), axes(kn - root)), k=0.5)
    # femur: spindle with a ridge along the outer edge
    d = _n(kn - root)
    f.add(_limb([root, root * 0.6 + kn * 0.4 + up * 0.25, kn], [r * 0.95, r * 1.3, r * 0.8], 7), k=0.3)
    e = _n(up - d * float(up @ d))
    f.add(_limb([root * 0.8 + kn * 0.2 + e * r, root * 0.45 + kn * 0.55 + e * r * 1.3, kn + e * r * 0.7], [0.42, 0.5, 0.42], 6), k=0.12)
    f.add(Sphere(kn, r * 1.02), k=0.12)
    f.add(Cone(kn, kn + e * r * 1.3 + d * r * 1.1, r * 0.6, pick(0.3, 0.5)), k=0.2)
    # tibia with a double row of spines on the inside
    t = _n(an - kn)
    f.add(_limb([kn, kn * 0.65 + an * 0.35, an], [r * 0.72, r * 0.92, r * 0.58], 7), k=0.1)
    inn = -_n(up - t * float(up @ t))
    sd = np.cross(t, inn)
    for i in range(spines):
        c = kn + (an - kn) * (0.25 + 0.7 * i / spines)
        for s in (-1, 1):
            o = _n(inn * 0.8 + sd * s * 0.7 + t * 0.6)
            f.add(Cone(c + o * r * 0.4, c + o * (r * 0.75 + 1.0), pick(0.46, 0.58), pick(0.34, 0.52)), k=0.1)
    f.add(Sphere(an, r * 0.78), k=0.1)
    # tarsus: three beads, then the claws
    for i in range(3):
        a, b = an + (ft - an) * i / 3, an + (ft - an) * (i + 1) / 3
        f.add(Cone(a, b, r * 0.5, r * 0.62), k=0.05)
    g = _n(ft - an)
    cd = _n(A(F.R @ A(claw))) if claw is not None else _n(A(g[0], g[1], 0) - A(0, 0, 0.12))
    w = _n(np.cross(cd, (0, 0, 1.0)))
    for s in ((-1, 1) if claws == 2 else (0,)):
        q = ft + w * s * 0.45
        c2 = _n(cd + w * s * 0.45)
        drop = A(0, 0, -1) if claw is None else _n(F.R @ A(0, -0.2, -1))
        n = 1.0 if claw is None else 1.7
        f.add(_limb([q, q + c2 * 1.4 * n - drop * 0.25, q + c2 * 2.5 * n + drop * 0.35 * n], [r * 0.6, r * 0.46, pick(0.28, 0.5)], 6), k=0.08)


def _legs(f):
    for s in (-1, 1):
        # raised to strike; the right one is higher
        h = 1.8 if s < 0 else 0.0
        _leg(f, [(s * 4.4, 3.8, 18.2), (s * 11.2, 1.2, 22.8 + h), (s * 13.0, -6.2, 18.6 + 1.5 * h), (s * 11.8, -9.0, 15.8 + 1.5 * h)], 1.15, claw=(-s * 0.35, -0.75, -0.55))
        for pts in ([(s * 5.0, 6.6, 12.8), (s * 13.0, 3.6, 15.6), (s * 14.8, -1.8, 4.8), (s * 15.6, -3.8, 0)],
                    [(s * 5.2, 9.0, 7.6), (s * 12.2, 11.6, 13.0), (s * 16.6, 9.0, 4.4), (s * 18.2, 7.4, 0)]):
            g = lay(f, *F.p(pts[3])[:2], 0.55)
            pts[3] = (pts[3][0], pts[3][1], g[2])
            _leg(f, pts, 1.12)


def _facets(e, rad, R):
    """Compound eye: hexagonal bosses."""
    amp = config.fdm_pick(0.11, 0.0)

    def fn(X, Y, Z):
        q = [X - e[0], Y - e[1], Z - e[2]]
        x, y, z = (R[0, i] * q[0] + R[1, i] * q[1] + R[2, i] * q[2] for i in range(3))
        k = 2 * math.pi / 0.72
        return -amp * (np.cos(k * y) + np.cos(k * (0.5 * y + 0.866 * z)) + np.cos(k * (0.5 * y - 0.866 * z))) / 1.5
    return Displace(Ellipsoid(e, rad, R), fn, 0.3)


def _collar(x, y, z):
    """Flared neck shield behind the head: a ribbed, arched plate with a scalloped rim."""
    pick = config.fdm_pick
    u, v = x, y - 2.7
    a = np.arctan2(u, v)
    rho = np.sqrt((u / 7.6) ** 2 + (v / 5.6) ** 2)
    zc = 4.5 - 0.052 * u * u - 0.028 * v * v + 1.5 * _smoothstep(0.55, 1.05, rho) * np.clip(v / 3 + 0.6, 0, 1)
    sc = np.abs(np.sin(4.5 * a))
    rib = np.clip(rho * 1.6 - 0.4, 0, 1) * (0.42 * sc ** 0.6 - 0.2) + 0.5 * np.exp(-(u / 0.6) ** 2)
    edge = (rho - 1 + 0.07 * (1 - sc)) * 6.6
    rim = 0.3 * np.clip(1 - np.abs(edge + 0.55) / 0.45, 0, 1)
    top = z - zc - 0.55 - rib - rim
    return smax(smax(top, zc - pick(0.55, 0.7) - z, 0.25), edge, 0.35) * 0.66


def _head(f, rng):
    pick = config.fdm_pick
    H = HD
    hb = lambda P, r, n=6: _limb([H.p(q) for q in P], r, n)  # noqa: E731
    f.add(H.ell((0, 0.6, 0.2), (4.4, 5.0, 3.6)), k=0.8)
    f.add(H.ell((0, -3.2, -0.1), (3.6, 3.2, 2.7)), k=0.7)
    f.add(_in(H, _collar, (-8.4, -5.4, -1), (8.4, 8.8, 7.5)), k=0.25)
    for i in range(9):                                                          # rim spikes
        a = math.radians(-112 + 28 * i)
        p = A(7.4 * math.sin(a), 2.7 + 5.4 * math.cos(a), 0)
        v = p[1] - 2.7
        z = 4.5 - 0.052 * p[0] ** 2 - 0.028 * v * v + 1.5 * min(max(v / 3 + 0.6, 0), 1) * 0.95
        o = A(math.sin(a), math.cos(a), 0.18)
        q = A(p[0], p[1], z)
        f.add(Cone(H.p(q - o * 0.6), H.p(q + o * 1.7), 0.8, pick(0.28, 0.5)), k=0.2)
    # brow, frons and clypeus
    for s in (-1, 1):
        f.add(hb([(s * 1.0, -5.0, 1.7), (s * 2.6, -4.4, 2.6), (s * 4.5, -2.6, 3.3), (s * 5.6, -0.2, 3.1)], [0.5, 0.7, 0.8, 0.6], 7), k=0.2)
        f.add(_facets(H.p((s * 4.2, -2.5, 0.85)), (2.1, 2.5, 2.2), H.R @ rot_matrix(0, 0, s * 28)), k=0.05)
        f.add(hb([(s * 2.9, -5.0, 0.0), (s * 4.7, -3.4, -0.95), (s * 5.2, -0.8, -0.8)], [0.45, 0.55, 0.5], 6), k=0.2)
        for y in (-0.2, 1.1, 2.4):                                              # creases of the cheek
            f.sub(hb([(s * 4.7, y, 0.8), (s * 4.5, y + 0.3, -1.0), (s * 3.4, y + 0.5, -2.6)], [0.28] * 3, 5), k=0.2)
    f.add(hb([(0, -2.6, 3.0), (0, -4.6, 2.3), (0, -6.0, 0.9)], [0.6, 0.75, 0.7], 6), k=0.35)
    f.add(H.ell((0, -6.0, 0.35), (1.9, 0.9, 0.75)), k=0.25)                      # upper lip over the mouth
    f.sub(H.ell((0, -6.4, -1.25), (1.5, 2.0, 0.95)), k=0.3)
    f.add(hb([(-1.5, -4.8, -2.3), (0, -6.0, -2.6), (1.5, -4.8, -2.3)], [0.6, 0.7, 0.6], 6), k=0.25)
    for s in (-1, 1):
        # sickle mandibles: swollen root, ridge along the outside, three teeth and a hooked tip
        f.add(H.sphere((s * 3.5, -4.6, -1.3), 1.55), k=0.3)
        P = [(s * 3.4, -4.6, -1.3), (s * 5.6, -7.2, -1.3), (s * 5.7, -10.0, -1.3), (s * 4.1, -12.3, -1.5), (s * 1.9, -13.2, -1.8)]
        f.add(hb(P, [1.35, 1.35, 1.12, 0.8, pick(0.32, 0.5)], 9), k=0.15)
        f.add(hb([(s * 4.6, -5.2, -0.7), (s * 6.4, -7.6, -0.5), (s * 6.3, -10.1, -0.6), (s * 4.6, -12.5, -1.1)], [0.45, 0.45, 0.4, 0.3], 8), k=0.15)
        for q, l in (((5.0, -7.3, -1.3), 1.5), ((5.0, -8.9, -1.3), 1.9), ((4.7, -10.5, -1.35), 1.5)):
            f.add(H.cone((s * q[0], q[1], q[2]), (s * (q[0] - l), q[1] - 0.5, q[2] - 0.1), 0.7, pick(0.3, 0.5)), k=0.12)
        # palps
        f.add(hb([(s * 1.7, -5.0, -2.3), (s * 2.5, -6.6, -3.2), (s * 2.4, -8.0, -3.0), (s * 1.8, -9.0, -3.6)], [pick(0.55, 0.65), 0.55, pick(0.46, 0.55), pick(0.5, 0.6)], 5), k=0.12)
        f.add(hb([(s * 2.7, -4.0, -2.6), (s * 3.9, -5.0, -4.1), (s * 3.9, -6.2, -4.9)], [0.6, pick(0.5, 0.58), pick(0.55, 0.62)], 5), k=0.12)
        # antennae: beaded, swept up and back
        w = 0.4 if s < 0 else -0.6
        P = A([H.p(q) for q in ((s * 1.5, -4.6, 2.3), (s * 2.5, -6.0, 5.0), (s * 4.4, -4.2, 8.2 + w), (s * 7.2, 0.4, 10.2 + w), (s * 9.6, 5.4, 9.8 + 2 * w))])
        S = CubicSpline(np.linspace(0, 1, 5), P)
        n = 17
        f.add(H.sphere((s * 1.5, -4.5, 2.2), 0.85), k=0.15)
        for i in range(n):
            a, b = S(i / n), S((i + 1) / n)
            r = 0.62 - 0.2 * i / n
            f.add(Cone(a, b, pick(r - 0.12, 0.53), pick(r, 0.6)), k=0.03)


def _acid(f, sh, nrm, rng):
    """Jet from the mouth to the point sh of the shield, whose outward normal is nrm."""
    pick = config.fdm_pick
    a = HD.p((0, -5.0, -1.2))
    b = A(sh)
    x = F.R @ A(1.0, 0, 0)
    c = a * 0.5 + b * 0.5 + F.R @ A(0, -0.9, 0.9)
    f.add(_limb([a, c, b], [1.0, 1.0, 1.5], 9), k=0.3)
    for ph, r in ((0, 0.6), (2.1, 0.55), (4.2, 0.55)):                            # strands twisted round it
        P = []
        for t in np.linspace(0, 1, 9):
            q = a * (1 - t) ** 2 + 2 * t * (1 - t) * c + b * t * t
            w = 0.55 + 0.9 * t
            P.append(q + x * w * math.cos(ph + 5 * t) + np.cross(_n(b - a), x) * w * math.sin(ph + 5 * t))
        f.add(_limb(P, [r, r * 0.8, r, r * 1.15, r * 0.8, r * 1.2, r, r * 1.2, r], 16), k=0.2)
    M = axes(nrm)
    f.add(Ellipsoid(b + nrm * 0.2, (2.7, 2.5, 0.9), M), k=0.4)
    for i in range(pick(13, 9)):                                                  # burst
        t = 2 * math.pi * (i + rng.uniform(-0.25, 0.25)) / pick(13, 9)
        o = M[:, 0] * math.cos(t) + M[:, 1] * math.sin(t)
        l = rng.uniform(2.6, 4.4)
        up = rng.uniform(0.3, 1.0)
        e = b + o * l + nrm * (0.4 + up * 1.7)
        f.add(_limb([b + o * 1.4 + nrm * 0.3, b + o * l * 0.7 + nrm * (0.4 + up * 0.7), e], [0.75, pick(0.42, 0.55), pick(0.36, 0.55)], 5), k=0.2)
        f.add(Sphere(e, rng.uniform(0.52, 0.75)), k=0.12)


# ------------------------------------------------------------------ the dwarf
SH_C, SH_N = A(0.5, -5.0, 8.4), _n(A(0.06, -0.84, 0.54))
SH_R = 4.9


def _shield(f):
    pick = config.fdm_pick
    M = axes(SH_N)
    L = Local(DW.p(SH_C), DW.R @ M)
    bites = ((4.6, 1.2, 1.25), (-2.2, 4.4, 1.15), (-4.8, -1.8, 1.0), (3.0, -4.3, 1.0))
    grain = pick(0.09, 0.0)

    def fn(x, y, z):
        r = np.sqrt(x * x + y * y)
        zz = z + 0.035 * r * r
        rim = np.clip(1 - np.abs(r - SH_R + 0.55) / 0.6, 0, 1) ** 0.5
        seam_ = np.clip(1 - np.abs(np.mod(x + 0.8, 1.6) - 0.8) / 0.18, 0, 1)
        th = pick(0.5, 0.65) + 0.28 * rim - pick(0.2, 0.12) * seam_ * (1 - rim) + grain * np.sin(9 * x + 1.5 * np.sin(1.3 * y)) * (1 - rim)
        d = smax(np.abs(zz) - th, r - SH_R, 0.2)
        for bx, by, br in bites:                                                  # eaten through
            a = np.arctan2(y - by, x - bx)
            q = np.sqrt((x - bx) ** 2 + (y - by) ** 2)
            d = smax(d, br * (1 + 0.16 * np.sin(5 * a)) - q, 0.25)
        return d * 0.8
    f.add(_in(L, fn, (-5.2, -5.2, -2.2), (5.2, 5.2, 1.2)), k=0.05)
    for i in range(12):
        a = 2 * math.pi * i / 12 + 0.2
        x, y = (SH_R - 0.55) * math.cos(a), (SH_R - 0.55) * math.sin(a)
        if min(math.hypot(x - q[0], y - q[1]) - q[2] for q in bites) > 0.5:
            f.add(L.sphere((x, y, -0.035 * (SH_R - 0.5) ** 2 + 0.75), pick(0.36, 0.45)), k=0.05)
    # acid running down the face and off the lower rim
    down = _n(M.T @ A(0, 0, -1.0) * A(1, 1, 0))
    sid = A(-down[1], down[0], 0)
    for o, l0, l1 in ((-1.6, 1.0, 4.5), (0.2, 1.5, 4.9), (1.9, 1.0, 4.4)):
        P = [L.p(down * t + sid * (o + 0.25 * math.sin(3 * t)) + A(0, 0, 0.75 - 0.035 * (t * t + o * o))) for t in np.linspace(l0, l1, 5)]
        e = P[-1] + A(0, 0, -1.7 - 0.5 * abs(o))
        f.add(_limb(P + [e], [0.6, 0.5, 0.55, 0.6, 0.55, pick(0.5, 0.6)], 10), k=0.15)
        f.add(Sphere(e, 0.68), k=0.15)
    return L


def _dwarf(f, rng):
    pick = config.fdm_pick
    L = DW
    lb = lambda P, r, n=6: _limb([L.p(q) for q in P], [max(v, pick(0.3, 0.5)) for v in r], n)  # noqa: E731
    hip, ch = A(0, 0.9, 4.7), A(0.1, 0.0, 8.0)
    # legs: right knee on the road, left foot forward
    f.add(L.ell(hip, (2.35, 2.0, 1.7)), k=0.2)
    for P, r in (([(-1.2, 0.8, 4.2), (-1.9, -1.0, 1.1)], (1.65, 1.35)), ([(-1.9, -0.9, 1.0), (-2.0, 3.0, 1.0)], (1.2, 1.1)),
                 ([(1.2, 0.4, 4.3), (2.1, -2.7, 4.5)], (1.65, 1.35)), ([(2.1, -2.7, 4.4), (2.2, -2.2, 1.0)], (1.25, 1.1))):
        f.add(lb(P, r, 4), k=0.2)
    f.add(L.ell((2.2, -3.2, 0.75), (1.15, 2.0, 0.95)), k=0.2)                      # boots
    f.add(L.ell((-2.0, 3.7, 0.8), (1.05, 1.0, 1.35)), k=0.2)
    for c, d in (((2.2, -2.3, 2.5), (0, 0.1, 1)), ((-2.0, 1.7, 1.0), (0, 1, 0))):   # fur cuffs
        M = axes(L.R @ A(d))
        for i in range(10):
            a = 2 * math.pi * i / 10
            o = M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a)
            f.add(Ellipsoid(L.p(c) + o * 1.1, (0.55, 0.55, 0.85), M), k=0.08)
    f.add(L.ell((2.15, -3.75, 4.8), (1.05, 0.7, 1.15)), k=0.1)                      # knee plate
    # mail coat with a skirt
    ring = pick(0.13, 0.0)

    def mail(X, Y, Z):
        return -ring * np.sin(X * 6.2 + 0.4 * np.sin(Z * 8.5)) * np.sin(Z * 8.5) * 1.3
    f.add(Displace(_limb([L.p(hip + A(0, 0, -0.4)), L.p(hip * 0.5 + ch * 0.5), L.p(ch), L.p(ch + A(0, -0.1, 1.2))], [2.35, 2.55, 2.7, 1.9], 7), mail, 0.2), k=0.2)
    for i in range(9):                                                              # skirt of leather tabs
        a = math.radians(-160 + 40 * i)
        o = A(math.sin(a), math.cos(a), 0)
        p = hip + o * A(2.2, 1.9, 0) + A(0, 0, 0.3)
        f.add(FlatCone(L.p(p), L.p(p + o * 0.75 + A(0, 0, -2.2)), 0.85, 0.8, pick(0.7, 0.95), side=L.R @ A(o[1], -o[0], 0), rr=0.2), k=0.08)
    f.add(Torus(L.p(hip + A(0, -0.1, 0.75)), L.R @ _n(ch - hip), 2.3, 0.5), k=0.08)
    f.add(L.box(hip + A(0, -2.5, 0.55), (0.75, 0.35, 0.7), 0.15), k=0.05)
    # head tucked behind the shield, looking up
    H = Local(L.p((-0.5, -0.9, 11.4)), L.R @ rot_matrix(-20, 6, 8), 1.0)
    hb = lambda P, r, n=6: _limb([H.p(q) for q in P], [max(v, pick(0.28, 0.5)) for v in r], n)  # noqa: E731
    f.add(H.ell((0, 0, 0), (1.9, 1.9, 2.0)), k=0.2)
    for s in (-1, 1):
        f.sub(H.sphere((s * 0.75, -1.8, 0.3), 0.5), k=0.12)
        f.add(H.sphere((s * 0.75, -1.45, 0.3), 0.48), k=0.03)
        f.add(hb([(s * 0.25, -1.9, 0.75), (s * 0.85, -1.85, 1.0), (s * 1.5, -1.3, 0.75)], [0.32, 0.38, 0.3], 4), k=0.08)
        f.add(H.ell((s * 1.0, -1.5, -0.45), (0.55, 0.45, 0.42)), k=0.12)
    f.add(H.ell((0, -2.1, -0.15), (0.55, 0.65, 0.6)), k=0.1)
    f.add(H.ell((0, -1.2, -1.8), (1.5, 1.1, 1.3)), k=0.25)
    f.sub(H.ell((0, -2.1, -1.2), (0.7, 0.7, 0.4)), k=0.1)                           # gritted mouth
    for s in (-1, 1):                                                              # moustache
        f.add(hb([(s * 0.15, -2.2, -0.75), (s * 1.0, -2.1, -1.1), (s * 1.8, -1.7, -2.0), (s * 2.3, -1.6, -2.3)], [0.45, 0.5, 0.42, 0.3], 7), k=0.08)
    for i in range(7):                                                             # beard in locks
        x = (i - 3) * 0.55
        w = rng.uniform(-0.2, 0.2)
        f.add(hb([(x, -1.6 + 0.12 * x * x, -1.9), (x * 1.1 + w, -2.0 + 0.1 * x * x, -3.2), (x * 0.8 - w, -1.7 + 0.1 * x * x, -4.5 - rng.uniform(0, 0.8))], [0.62, 0.62, 0.36], 7), k=0.06)
    # helm: ribbed dome, brow band, nose guard, wings
    f.add(H.ell((0, 0.15, 0.95), (2.25, 2.25, 1.95)), k=0.05)
    f.add(Torus(H.p((0, 0.1, 0.95)), H.R[:, 2], 2.15, pick(0.4, 0.5)), k=0.06)
    f.add(hb([(0, -2.2, 1.1), (0, -1.6, 2.3), (0, 0.2, 2.95), (0, 1.8, 2.3), (0, 2.35, 1.1)], [0.42] * 5, 9), k=0.08)
    f.add(hb([(-2.2, 0.1, 1.1), (-1.6, 0.1, 2.3), (0, 0.2, 2.95), (1.6, 0.1, 2.3), (2.2, 0.1, 1.1)], [0.42] * 5, 9), k=0.08)
    f.add(hb([(0, -2.35, 1.0), (0, -2.6, 0.2)], [0.42, 0.36], 3), k=0.06)
    f.add(H.cone((0, 0.2, 2.9), (0, 0.3, 4.2), 0.6, pick(0.32, 0.5)), k=0.15)
    for s in (-1, 1):                                                              # horns
        f.add(hb([(s * 1.9, 0.3, 1.5), (s * 3.1, 0.4, 1.8), (s * 3.7, 0.2, 2.9), (s * 3.6, -0.2, 3.9)], [0.8, 0.7, 0.52, 0.3], 8), k=0.12)
        f.add(Torus(H.p((s * 2.25, 0.3, 1.55)), H.R @ _n(A(s, 0.1, 0.25)), 0.72, pick(0.28, 0.4)), k=0.05)
    # shoulder plates and arms
    sl, sr = ch + A(2.6, -0.1, 0.9), ch + A(-2.6, 0.2, 0.9)
    el, hl = A(3.9, -1.9, 7.6), A(1.0, -3.7, 8.0)
    er, hr = A(-5.2, 1.4, 8.2), A(-5.6, 0.0, 11.0)
    for sh, e, h in ((sl, el, hl), (sr, er, hr)):
        f.add(lb([sh, e], [1.4, 1.15], 4), k=0.2)
        f.add(lb([e, h], [1.15, 0.85], 4), k=0.12)
        f.add(L.sphere(h, 0.95), k=0.1)
        d = _n(h - e)
        for t in (0.35, 0.6, 0.85):                                                 # bracer
            f.add(Torus(L.p(e + (h - e) * t), L.R @ d, 1.0 - 0.12 * t, pick(0.27, 0.4)), k=0.06)
        o = _n((sh + e) / 2 - ch + A(0, 0, 1.2))
        for i in range(3):                                                          # lames over the shoulder
            c = sh + _n(e - sh) * (0.95 * i - 0.2) + o * 0.45
            f.add(Ellipsoid(L.p(c), (1.75 - 0.12 * i, 1.75 - 0.12 * i, 0.95), axes(L.R @ _n(o * (1 - 0.18 * i) + _n(e - sh) * 0.1))), k=0.05)
    # axe drawn back over the shoulder
    ax = _n(A(-0.22, 0.42, 0.9))
    a0, a1 = hr - ax * 3.2, hr + ax * 5.6
    f.add(L.cone(a0, a1, pick(0.5, 0.6)), k=0.05)
    f.add(L.sphere(a0, 0.8), k=0.08)
    f.add(L.sphere(a1, 0.62), k=0.08)
    for i in range(4):                                                              # fingers
        f.add(Torus(L.p(hr + ax * (0.5 * i - 0.75)), L.R @ ax, pick(0.6, 0.68), pick(0.36, 0.4)), k=0.05)
    bl = _n(np.cross(ax, A(1.0, 0.25, 0)))
    M = np.stack([bl, np.cross(ax, bl), ax], 1)
    B = Local(L.p(a1 - ax * 1.5), L.R @ M)

    def blade(x, y, z):
        q = np.abs(x)
        w = 0.75 + 0.115 * q ** 2.0
        edge = np.sqrt(q * q + z * z * 0.55) - 3.9
        th = np.interp(q, (0, 1.2, 3.0, 3.9), (0.85, 0.6, 0.5, pick(0.3, 0.48)))
        th = th - pick(0.14, 0) * np.clip(1 - np.abs(np.sqrt((q - 2.0) ** 2 + z * z) - 0.7) / 0.18, 0, 1)
        return smax(smax(np.abs(z) - w, np.abs(y) - th, 0.12), edge, 0.12) * 0.75
    f.add(_in(B, blade, (-4.1, -1, -3), (4.1, 1, 3)), k=0.06)
    # cloak dragged back by the wind of the blast
    top = [L.p(q) for q in ((-2.7, 1.5, 9.6), (-1.2, 2.4, 9.9), (0.8, 2.4, 9.9), (2.6, 1.4, 9.7))]
    bot = [L.p(q) for q in ((-3.4, 4.6, 0.7), (-0.8, 6.4, 1.5), (2.0, 6.2, 0.9), (4.6, 3.8, 0.6))]
    f.add(cloth(top, bot, wave=0.5, n=4, half=pick(0.42, 0.6), rag=0.5, seed=1.3, belly=-0.4, out=L.R @ A(0, 1, 0.2), size=14), k=0.15)
    f.add(lb([(-2.6, 1.2, 9.7), (-1.0, 2.0, 10.0), (1.0, 2.0, 10.0), (2.6, 1.1, 9.8)], [0.8, 0.75, 0.75, 0.8], 7), k=0.2)
    return lb([el, SH_C - SH_N * 0.6], [1.0, 1.0], 3)


# ------------------------------------------------------------------ the road
def _road(f, R, seed):
    nz, fine = Noise3(1.7, seed), Noise3(0.6, seed + 1)
    pick = config.fdm_pick

    def fn(X, Y, Z):
        wx, wy = X[:, :, :1], Y[:, :, :1]
        x, y = F.R[0, 0] * wx + F.R[1, 0] * wy, F.R[0, 1] * wx + F.R[1, 1] * wy
        z0 = 0 * x
        px, py = x - HOLE[0], y - HOLE[1]
        a = np.arctan2(py, px)
        q = np.sqrt(px * px + py * py) - 8.2 - 0.6 * np.sin(5 * a + 1) - 0.35 * np.sin(8 * a)
        way = np.clip((9.0 + 0.8 * nz(z0, y * 0.6, z0) - np.abs(x)) / 0.8, 0, 1) * np.clip((q - 1.8) / 1.2, 0, 1)
        h = heightfield("earth", wx, wy, seed) * 0.9 + 0.35 * nz(x, y, z0)
        v = y / 2.15 + 0.12 * np.sin(0.8 * x)
        k = np.floor(v)
        u = x / 2.5 + 0.5 * np.mod(k, 2) + 0.22 * np.sin(7.3 * k) + 0.1 * np.sin(1.3 * x + 5 * k)
        m = np.floor(u)
        r = np.modf(np.abs(np.sin(m * 12.9898 + k * 78.233) * 43758.5453))[0]
        eu, ev = np.abs(u - m - 0.5) * 2, np.abs(v - k - 0.5) * 2
        cob = 0.75 * np.sqrt(np.clip(1 - (eu ** 4 + ev ** 4), 0, 1)) * (0.8 + 0.4 * r) + 0.1 + pick(0.12, 0) * fine(x, y, z0)
        h = h * (1 - way) + cob * way
        h = h + 2.7 * np.exp(-(np.where(q > 0, q / 2.4, q / 3.0)) ** 2)
        crack = np.clip(1 - np.abs(np.sin(4.5 * a + 0.7 * np.sin(0.9 * q))) * (q + 10) / 0.9, 0, 1) * np.clip(1 - np.abs(q - 3.0) / 4.0, 0, 1)
        lump = np.exp(-(q / 3.2) ** 2)
        h = h - pick(0.8, 0.45) * crack + lump * (0.7 * nz(1.2 * x, 1.2 * y, z0) + pick(0.25, 0.1) * fine(x, y, z0))
        edge = np.clip((R - 0.2 - np.sqrt(wx * wx + wy * wy)) / 1.5, 0, 1) ** 0.7
        return (Z - h * edge) * 0.55
    f.add(Func(fn, (-R, -R, -0.7), (R, R, 5.5)), k=0.3)


def _slabs(f, rng):
    """Pieces of the paving, thrown up with their cobbles on."""
    pick = config.fdm_pick
    for i, deg in enumerate((-160, -128, -100, -72, -46, -14, 28, 62, 96, 130, 164)):
        a = math.radians(deg)
        rr = 8.3 + rng.uniform(-0.2, 0.8)
        x, y = HOLE + A(math.cos(a), math.sin(a)) * rr
        if math.hypot(x, y) > 19.6:
            continue
        o = A(math.cos(a), math.sin(a), 0)
        t = math.radians(rng.uniform(25, 50))
        up = _n(-o * math.sin(t) * -1 + A(0, 0, math.cos(t)) + np.cross((0, 0, 1.0), o) * rng.uniform(-0.3, 0.3))
        n = _n(o - up * float(o @ up))                                              # paved side faces out
        M = np.stack([np.cross(n, up), n, up], 1)
        w, l = rng.uniform(1.7, 2.5), rng.uniform(2.3, 3.1)
        ph = rng.uniform(0, 6)

        def slab(a, b, c, w=w, l=l, ph=ph):
            u = c / 1.45 + ph
            k = np.floor(u)
            v = a / 1.6 + 0.5 * np.mod(k, 2) + 0.2 * ph
            e = np.minimum(np.minimum(u - k, 1 - (u - k)), np.minimum(v - np.floor(v), 1 - (v - np.floor(v))))
            cob = 0.45 * np.sqrt(np.clip(1 - (1 - np.clip(e / 0.35, 0, 1)) ** 2, 0, 1)) * _smoothstep(-0.4, 0.1, b)
            j = pick(1.0, 0.3) * (0.35 * np.sin(2.3 * a + ph) + 0.2 * np.sin(5 * a + ph))
            back = pick(0.15, 0.05) * np.sin(4 * c + ph) * np.sin(3 * a)
            return smax(smax(np.abs(a) - w - 0.25 * np.sin(2.1 * c + ph), np.maximum(b - 0.35 - cob, -1.05 - b - back), 0.3), np.abs(c) - l - j, pick(0.35, 0.7)) * 0.7
        f.add(_in(Local(F.p((x, y, 2.7)), F.R @ M), slab, (-3, -1.5, -3.8), (3, 1.2, 3.8)), k=0.12)
    for i in range(pick(28, 15)):                                                    # loose cobbles and clods
        a = rng.uniform(0, 2 * math.pi)
        rr = 10.8 + abs(rng.normal(0, 2.6))
        x, y = HOLE + A(math.cos(a), math.sin(a)) * rr
        if math.hypot(x, y) > 22.0 or (abs(x) < 5 and y < -9):
            continue
        s = rng.uniform(0.55, 1.05)
        p = lay(f, *F.p((x, y, 0))[:2], s * 0.3)
        f.add(Ellipsoid(p, s * rng.uniform(0.75, 1.2, 3), rot_matrix(*rng.uniform(-60, 60, 3))), k=0.1)


def _tuft(f, x, y, rng, s=1.0):
    pick = config.fdm_pick
    p = lay(f, *F.p((x, y, 0))[:2], 0.1)
    for i in range(pick(8, 5)):
        a = rng.uniform(0, 2 * math.pi)
        o = A(math.cos(a), math.sin(a), 0)
        l = s * rng.uniform(2.2, 4.0)
        q = p + o * rng.uniform(0.2, 0.9)
        f.add(_limb([q - A(0, 0, 0.2), q + o * 0.25 * l + A(0, 0, 0.65 * l), q + o * 0.75 * l + A(0, 0, l * 0.95)], [pick(0.5, 0.65), pick(0.44, 0.58), pick(0.34, 0.53)], 5), k=0.12)


def _milestone(f, x, y):
    pick = config.fdm_pick
    p = lay(f, *F.p((x, y, 0))[:2])
    L = Local(p, rot_matrix(0, 0, 14) @ rot_matrix(-6, 11, 0))
    nz = Noise3(1.1, 5)

    def fn(x, y, z):
        w = 1.9 - 0.03 * z
        top = np.sqrt(x * x + np.maximum(z - 5.2, 0) ** 2) - w
        chip = 0.9 - (np.sqrt((x - 1.9) ** 2 + (z - 6.3) ** 2 + y * y))
        d = smax(smax(top, np.abs(y) - 1.05, 0.25), chip, 0.15) + pick(0.12, 0.06) * nz(x, y, z)
        panel = smax(np.sqrt(x * x + np.maximum(z - 5.0, 0) ** 2) - w + 0.5, -y - 5, 0.1)
        d = d + 0.22 * np.clip(-panel / 0.2, 0, 1) * (y < 0)
        return np.maximum(d, -1 - z) * 0.8
    f.add(_in(L, fn, (-2.3, -1.4, -1), (2.3, 1.4, 7.6)), k=0.15)
    for a, b in (((-0.9, 5.4), (-0.5, 3.4)), ((-0.1, 5.4), (-0.5, 3.4)), ((0.45, 5.4), (0.45, 3.4)), ((1.0, 5.4), (1.0, 3.4)), ((-0.8, 2.4), (0.9, 2.4))):  # VII over a line
        f.add(L.cone((a[0], -0.95, a[1]), (b[0], -0.95, b[1]), pick(0.26, 0.34)), k=0.05)


def _wheel(f, x, y):
    """Cart wheel, half its rim gone, leaning on the verge."""
    pick = config.fdm_pick
    r = 4.4
    p = lay(f, *F.p((x, y, 0))[:2])
    n = _n(A(0.55, -0.35, 0.95))
    M = axes(n)
    c = p + A(0, 0, 2.6)
    a0 = math.atan2(M[2, 1], M[2, 0])                                               # highest point of the rim
    P = [c + r * (M[:, 0] * math.cos(t) + M[:, 1] * math.sin(t)) for t in np.linspace(a0 + 0.75, a0 + 2 * math.pi - 0.3, 26)]
    f.add(_limb(P, [pick(0.62, 0.72)] * 26, 50), k=0.08)
    f.add(_limb([q + n * 0.45 for q in P], [pick(0.35, 0.5)] * 26, 50), k=0.08)
    f.add(Cone(c - n * 0.9, c + n * 1.1, 1.05, 0.85), k=0.1)
    f.add(Torus(c + n * 0.7, n, 0.95, pick(0.28, 0.4)), k=0.05)
    for i in range(8):
        t = a0 + 0.4 + 2 * math.pi * i / 8
        l = r if i not in (0, 7) else (2.6 if i == 0 else r)
        o = M[:, 0] * math.cos(t) + M[:, 1] * math.sin(t)
        f.add(Cone(c, c + o * l, pick(0.52, 0.62), pick(0.42, 0.55)), k=0.08)


def _pool(f, x, y, rng):
    pick = config.fdm_pick
    p = lay(f, *F.p((x, y, 0))[:2])

    def fn(a, b, c):
        t = np.arctan2(b, a)
        r = np.sqrt((a / 1.25) ** 2 + b * b) - 2.9 - 0.45 * np.sin(3 * t + 1) - 0.25 * np.sin(7 * t)
        return smax(r, np.abs(c) - 0.55, 0.5) * 0.7
    f.add(_in(Local(F.p((x, y, 0)) * A(1, 1, 0) + A(0, 0, p[2] + 0.1), F.R), fn, (-5, -4.2, -0.6), (5, 4.2, 0.6)), k=0.25)
    for i in range(pick(15, 8)):
        a, q = rng.uniform(0, 2 * math.pi), math.sqrt(rng.uniform(0, 1))
        c = F.p((x + 3.3 * q * math.cos(a), y + 2.5 * q * math.sin(a), 0))
        s = rng.uniform(0.4, 0.95)
        f.add(Sphere((c[0], c[1], p[2] + 0.55), s), k=0.06)
        if not config.FDM and s > 0.75:                                              # burst bubble
            f.sub(Sphere((c[0], c[1], p[2] + 0.65 + s), s * 0.55), k=0.05)


def build(seed=3939):
    global TOP
    pick = config.fdm_pick
    D = META["diam"]
    R = base_dims(D)[2]
    rng = np.random.default_rng(seed)
    f = new_field(D, 38.0, pick(0.12, 0.14))
    _road(f, R, seed)
    _slabs(f, rng)
    _milestone(f, 15.8, -10.2)
    _wheel(f, -14.6, -12.0)
    for x, y in ((12.6, -15.8), (18.6, -8.2), (13.0, -8.2), (-19.8, -6.6), (-10.6, -18.2), (-20.6, 2.6), (20.6, 2.4), (15.4, 14.2), (-15.2, 14.6), (-11.4, 18.2), (11.0, 18.6), (17.6, -12.6)):
        _tuft(f, x, y, rng, 0.95)
    _trunk(f)
    _legs(f)
    _head(f, rng)
    _pool(f, -0.2, -9.6, rng)
    fore = _dwarf(f, rng)
    L = _shield(f)
    f.add(fore, k=0.1)
    _acid(f, L.p((0, 0.4, 0.3)), L.R[:, 2], rng)
    TOP = float(HD.p((0, 1.6, 5.4))[2])
    return finish(f, D)


def measure_height(m):
    """Top of the neck shield above the base top (antennae and bolts excluded)."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ankheg.py",
#  "items": [
#   {"id": "detail:ankheg", "name": "Ankheg", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 28.1, "preview": "dnd-minis/previews/detail/ankheg.jpg", "hp": 39, "armor_class": 14, "challenge": 2.0, "stat_block": "Ankheg (SRD 5.1)", "engraved": "HP 39",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["acid", "slashing"],
#     "environment": ["desert", "forest", "grassland", "hills", "urban"],
#     "features": ["acid spray", "antennae", "burrowing", "carapace", "compound eyes", "mandibles", "six legs"],
#     "gear": ["battleaxe", "cart wheel", "dwarf's shield", "milestone"],
#     "pose": ["reared out of a paved road, spitting acid on a kneeling dwarf's shield"],
#     "race": ["ankheg"],
#     "role": ["burrower"],
#     "weapons": ["acid", "mandibles"]}}
#  ]}
# ///

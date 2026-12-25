"""Girtablilu (Scorpion-man), Large, 50 mm base: the scorpion-man of Mesopotamian myth, guardian of the
mountain gate of the sun. In the Epic of Gilgamesh the scorpion-men keep the gate of Mount Mashu, where the sun
goes in and out; on seals and boundary stones they are bearded archers with a scorpion's tail. Here the
guardian has climbed the rocks before its gate and draws on whoever is coming up the road, the sting poised
over its horned cap.

Detail pass (modelled from scratch; it was tube legs, a bare bow and a blank box for a gate):
- Torso: a muscular archer turned side-on to his target, a full draw with the elbow high; crossed straps with a
  rosette, a quiver with a tassel, arm rings, rosette wristlets, a studded belt and a two-tiered fringed kilt.
- Head: joined brows, large rimmed eyes, a curled moustache and a long squared beard of ringlet rows and
  waves; long hair ending in curls; earrings; the cap of divinity with three pairs of bull's horns.
- Scorpion: seven overlapping back plates with beaded keels over a soft belly, a keeled, five-segment tail
  with a granular bulb and a hooked sting, two big toothed pincers, and eight jointed, keeled, clawed legs.
- Base: a terraced crag; the broken pier of the gate in coursed brick with a stepped battlement and a
  recessed niche; the sun god's disc (a four-pointed star and wavy rays) propped among the rocks behind; the skull,
  broken spear and shield of an earlier traveller.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise2, Noise3, Prim, Sphere, frame, rot_matrix
from detailed.canine import _n, _smoothstep
from detailed.chuul import Cyl
from detailed.folk import Torus
from detailed.human import fist_ops, two_bone
from detailed.loft import Loft, lock, muscle, no_specks
from detailed.loft import cord as _cord

META = {"name": "Girtablilu", "diam": 50.0, "size": "L", "height": 30.0, "color": (150, 118, 80)}
TAGS = {"category": "monster", "race": "scorpion-man", "creature_type": "monstrosity", "role": "guardian",
        "weapons": ["bow", "sting", "pincers"], "gear": ["horned cap", "belt", "arm bands", "quiver"], "armor": "none",
        "features": ["scorpion body", "beard", "sting", "horned cap", "segmented tail", "eight legs", "pincers",
                     "ruined gate", "sun disc"],
        "pose": "drawing a bow from a crag, tail arched to strike"}
TOP = None
ZB = 8.2  # height of the scorpion's body line above the base top
UP = np.array([0, 0, 1.0])


def cord(pts, rs):
    """`loft.cord`, never thinner than 1.1 mm on FDM."""
    return _cord(pts, [config.fdm_pick(r, max(r, 0.55)) for r in rs])


# ------------------------------------------------------------------ ground
class Crag:
    """Terraced rock: height above the base top at (x, y)."""

    def __init__(self, seed):
        self.a, self.b, self.c = Noise2(7.0, seed), Noise2(2.2, seed + 1), Noise2(0.7, seed + 2)

    def __call__(self, x, y):
        x, y = np.broadcast_arrays(np.asarray(x, float), np.asarray(y, float))
        r = np.hypot(x, y)
        h = 3.6 * np.exp(-((x / 13.0) ** 2 + ((y + 1.0) / 14.0) ** 2) ** 1.5) + 0.9 * self.a(x, y) + 0.45 * self.b(x, y)
        h = np.clip(h, 0.0, 5.0)
        q = h / 1.15
        k = np.floor(q)
        h = 1.15 * (k + _smoothstep(0.72, 0.98, q - k)) + 0.18 * (q - k)
        h = h + 0.10 * self.b(x * 1.7, y * 1.7) + 0.06 * self.c(x, y) + 0.12
        return np.where(r > 21.5, h * np.clip((23.7 - r) / 2.2, 0, 1), h)


# ------------------------------------------------------------------ scorpion
class Plates(Prim):
    """Back of the body: a flattened tube along -Y..+Y whose upper half is cut into overlapping plates, each
    rising to a beaded rear lip, with three beaded keels. rows: (y, z, half width, height, depth)."""

    pad = 0.6

    def __init__(self, rows, edges):
        self.r, self.e = np.asarray(rows, float), np.asarray(edges, float)

    def bbox(self):
        r = self.r
        return (np.array([-r[:, 2].max(), r[0, 0] - 1.5, (r[:, 1] - r[:, 4]).min()]) - 0.6,
                np.array([r[:, 2].max(), r[-1, 0] + 1.5, (r[:, 1] + r[:, 3]).max()]) + 0.6)

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        R = self.r
        yc = np.clip(Y, R[0, 0], R[-1, 0])
        zc, w, a, b = (np.interp(yc, R[:, 0], R[:, k]) for k in (1, 2, 3, 4))
        u = Z - zc
        v = np.where(u > 0, a, b)
        k0 = np.sqrt((X / w) ** 2 + (u / v) ** 2 + ((Y - yc) / 1.3) ** 2)
        k1 = np.sqrt((X / w ** 2) ** 2 + (u / v ** 2) ** 2 + ((Y - yc) / 1.69) ** 2) + 1e-6
        d = np.where(k0 < 0.25, -0.75 * np.minimum(w, v), k0 * (k0 - 1) / k1)
        i = np.clip(np.searchsorted(self.e, Y.ravel(), side="right").reshape(Y.shape) - 1, 0, len(self.e) - 2)
        L = self.e[i + 1] - self.e[i]
        f = np.clip((Y - self.e[i]) / L, 0, 1)
        th = np.arctan2(X / w, u / v)
        back = _smoothstep(-0.32, 0.02, u / v)
        rise = (0.10 + 0.36 * f ** 1.6) * (1 - _smoothstep(0.90, 1.0, f))
        fold = 0.12 * np.cos(2 * math.pi * f)  # soft belly folds
        rel = rise * back - fold * (1 - back)
        if not config.FDM:
            bead = np.abs(np.cos(th * 13)) ** 0.8 * np.exp(-((f - 0.80) / 0.09) ** 2)
            rel = rel + 0.16 * bead * back
            for t0 in (0.0, 0.42, -0.42):
                rel = rel + 0.22 * np.exp(-(((th - t0) * w) / 0.28) ** 2) * (0.55 + 0.45 * np.cos(f * 6 * math.pi)) * back * (1 - _smoothstep(0.84, 0.96, f))
        return d - rel * _smoothstep(R[0, 0] - 0.2, R[0, 0] + 2.2, Y)


class Keeled(Prim):
    """Rounded-square segment from a to b: radii (base, middle, end), beaded keels along its four corners."""

    pad = 0.3

    def __init__(self, a, b, r, up, flat=0.9, keel=0.2, beads=5, q=3.0, n=4):
        self.a, self.b, self.r = np.asarray(a, float), np.asarray(b, float), r
        self.L = np.linalg.norm(self.b - self.a)
        self.d = (self.b - self.a) / self.L
        self.u = _n(np.asarray(up, float) - self.d * (np.asarray(up, float) @ self.d))
        self.s = np.cross(self.u, self.d)
        self.flat, self.keel, self.beads, self.q, self.n = flat, keel, beads, q, n

    def bbox(self):
        m = max(self.r) * 1.25 + self.keel
        return np.minimum(self.a, self.b) - m, np.maximum(self.a, self.b) + m

    def __call__(self, X, Y, Z):
        p = [X - self.a[0], Y - self.a[1], Z - self.a[2]]
        w, u, s = (sum(p[k] * v[k] for k in range(3)) for v in (self.d, self.u, self.s))
        t = np.clip(w / self.L, 0, 1)
        r0, rm, r1 = self.r
        r = np.where(t < 0.5, r0 + (rm - r0) * np.sin(math.pi * t), r1 + (rm - r1) * np.sin(math.pi * np.minimum(t, 1.0)))
        r = r + 0.14 * np.exp(-((t - 0.95) / 0.05) ** 2) * (r0 > 0.9)
        e = (np.abs(s) ** self.q + np.abs(u / self.flat) ** self.q) ** (1 / self.q)
        th = np.arctan2(s, u / self.flat)
        ph = 0.0 if self.n != 4 else math.pi / 4
        k = np.maximum(np.cos(self.n * (th - ph)), 0) ** 5 if self.n != 4 else np.maximum(np.cos(4 * (th - ph)), 0) ** 7
        win = _smoothstep(0.04, 0.2, t) * (1 - _smoothstep(0.82, 0.96, t))
        k = k * win * (0.6 + 0.4 * np.cos(2 * math.pi * self.beads * t)) * self.keel
        dr = (e - r - k) * 0.9
        ax = np.maximum(-w, w - self.L)
        return np.minimum(np.maximum(dr, ax), 0) + np.sqrt(np.maximum(dr, 0) ** 2 + np.maximum(ax, 0) ** 2)


def leg_ops(H, crag):
    """Eight jointed legs; each foot stands on the rock under it."""
    ops = []
    kl = config.fdm_pick(0.12, 0.0)
    # yaw from sideways (+ back), reach of the foot, knee height, y of the hip
    for sx in (-1, 1):
        for i, (yaw, reach, knee, yh) in enumerate(((-34, 14.4, 13.4, -4.6), (-9, 14.8, 13.0, -2.6), (17, 15.2, 12.6, -0.6), (40, 16.4, 12.2, 1.4))):
            yaw = yaw + (3 if sx > 0 else -3) * (1 if i % 2 else -1)
            o = np.array([sx * math.cos(math.radians(yaw)), math.sin(math.radians(yaw)), 0.0])
            hip = np.array([sx * 3.6, yh, H + ZB - 0.9])
            at = lambda r, z: hip * (1, 1, 0) + o * r + (0, 0, H + z)  # noqa: E731,B023
            foot = at(reach, 0)
            if np.hypot(*foot[:2]) > 21.8:
                foot = foot * (*(foot[:2] / foot[:2] * 21.8 / np.hypot(*foot[:2])), 1)
            g = float(crag(foot[0], foot[1]))
            foot[2] = H + g + 0.45
            kn = at(reach * 0.40, knee)
            pa = at(reach * 0.66, 0.58 * knee + 0.42 * g + 1.5)
            ti = at(reach * 0.86, 0.22 * knee + 0.78 * g + 1.5)
            pts = [hip, at(1.9, ZB - 0.1), kn, pa, ti, foot]
            rr = [(1.45, 1.4, 1.2), (1.1, 1.5, 1.05), (0.95, 1.2, 0.85), (0.8, 0.95, 0.68), (0.62, 0.68, 0.55)]
            for j in range(5):
                a, b = pts[j], pts[j + 1]
                ops.append(("add", Keeled(a, b, rr[j], np.cross(np.cross(b - a, UP), b - a), flat=0.84 if j in (1, 2) else 0.95, keel=kl, beads=0, q=2.4), 0.35 if j == 0 else 0.1))
                if j:
                    ops.append(("add", Sphere(a, rr[j][0] * 0.98), 0.12))
            if not config.FDM:  # condyles at the knee, bristles under the shank
                for e in (-1, 1):
                    ops.append(("add", Sphere(kn + np.cross(o, UP) * e * 0.85, 0.42), 0.12))
                for t in (0.3, 0.55, 0.8):
                    q = pa + (ti - pa) * t
                    ops.append(("add", Cone(q + o * 0.4, q + o * 1.25 - (0, 0, 0.75), 0.36, 0.3), 0.08))
            d = _n(foot - ti)
            for e in (-1, 1):  # paired claws
                c = _n(o * 0.9 + np.cross(o, UP) * e * 0.55)
                ops.append(("add", cord([foot, foot + c * 0.75 + (0, 0, 0.15), foot + c * 1.35 - (0, 0, 0.35)], [0.45, 0.36, 0.3]), 0.08))
            ops.append(("add", Cone(foot - d * 1.0 - o * 0.3, foot - o * 0.9, 0.38, 0.3), 0.08))
    return ops


def pincer_ops(H, sx, pts, aim, gape, k=0.8):
    """Pedipalp and chela: keeled arm, swollen hand, a fixed finger and a hinged one with teeth."""
    P = [np.asarray(p, float) + (0, 0, H) for p in pts]
    kl = config.fdm_pick(0.2, 0.0)
    ops = []
    for j, r in enumerate(((1.2, 1.3, 1.1), (1.15, 1.5, 1.2), (1.1, 1.55, 1.15))):
        ops.append(("add", Keeled(P[j], P[j + 1], r, UP, flat=0.9, keel=kl, beads=4, q=2.6), 0.2))
        ops.append(("add", Sphere(P[j + 1], 1.1), 0.15))
    w = _n(aim)
    out = _n(np.cross(w, UP)) * sx * -1
    out = out if out[0] * sx > 0 else -out
    up = _n(np.cross(w, out))
    up = up if up[2] > 0 else -up
    M = lambda a, b, c: P[3] + (out * a + up * b + w * c) * k  # noqa: E731
    R = np.stack([out, up, w], 1)
    if np.linalg.det(R) < 0:
        R = np.stack([-out, up, w], 1)
    hand = Loft([(*M(0, 0, -0.2), 1.0, 0.95, 0.95), (*M(0.15, 0, 1.3), 2.0, 1.55, 1.4), (*M(0.1, 0, 3.2), 2.2, 1.7, 1.5), (*M(-0.1, 0, 5.0), 1.75, 1.25, 1.15), (*M(-0.2, 0, 6.0), 1.3, 0.95, 0.9)], up)
    ops.append(("add", hand, 0.25))
    for e in (-1, 0, 1):  # beaded keels over the hand
        for c in np.linspace(0.9, 4.9, config.fdm_pick(8, 5)):
            t = np.clip((c + 0.2) / 6.2, 0, 1)
            ops.append(("add", Sphere(hand.surf(t, 38 * abs(e), e or 1), config.fdm_pick(0.3, 0.5)), 0.12))
    fix = [M(-1.0, 0, 5.0), M(-1.75, 0.05, 7.0), M(-1.65, 0.0, 9.0), M(-0.7, -0.1, 10.7)]
    g = gape
    mov = [M(1.0, 0, 4.9), M(1.7 + 1.1 * g, 0.05, 6.8), M(1.7 + 2.2 * g, 0, 8.8), M(0.6 + 2.4 * g, -0.1, 10.5)]
    for q, s in ((fix, 1), (mov, -1)):
        c = cord(q, [0.95, 0.85, 0.68, 0.36])
        ops.append(("add", c, 0.15))
        for t in np.linspace(0.28, 0.85, config.fdm_pick(6, 4)):
            p, r = c.at(t)[0], c.at(t)[4][0]
            i = out * s
            ops.append(("add", Cone(p + i * r * 0.7, p + i * (r + 0.42), config.fdm_pick(0.34, 0.5), config.fdm_pick(0.28, 0.45)), 0.05))
    ops.append(("add", Sphere(M(1.25, 0.75, 4.9), 0.75), 0.2))  # hinge
    return ops


TAIL = [(0, 13.4, 7.6), (0.7, 17.0, 9.0), (1.8, 19.3, 13.0), (2.8, 19.6, 18.2), (3.4, 17.6, 23.6), (3.2, 13.0, 28.2)]


def tail_ops(H):
    P = [np.array(p) + (0, 0, H) for p in TAIL]
    rr = [(2.0, 2.3, 1.95), (1.85, 2.15, 1.85), (1.8, 2.05, 1.75), (1.7, 1.95, 1.65), (1.6, 1.85, 1.5)]
    ops = []
    mid = np.array([1.5, 6.0, H + 14.0])
    for i in range(5):
        a, b = P[i], P[i + 1]
        g = _n(b - a) * 0.22
        up = (a + b) / 2 - mid
        ops.append(("add", Keeled(a + g, b - g, rr[i], up, flat=0.92, keel=config.fdm_pick(0.42, 0.25), beads=config.fdm_pick(5, 0), q=2.7), 0.4 if i == 0 else 0.06))
        ops.append(("add", Sphere(b, rr[i][2] * 0.93), 0.1))
        for k in ((-0.45, 0.45) if not config.FDM else ()):  # spur at the rear end of each dorsal keel
            u, s = _n(up - _n(b - a) * (up @ _n(b - a))), _n(np.cross(b - a, up))
            q = b - _n(b - a) * 0.75 + u * rr[i][2] * 0.82 + s * k * 2.4
            ops.append(("add", Cone(q, q + u * 0.65 + _n(b - a) * 0.45, 0.42, 0.3), 0.12))
    # bulb and sting
    e = P[-1]
    d = _n((-0.25, -1.0, 0.28))
    c = e + d * 2.5
    ops.append(("add", Loft([(*(e - d * 0.1), 1.25, 1.25, 1.25), (*(e + d * 1.4), 2.15, 2.0, 2.0), (*(c + d * 0.6), 2.35, 2.1, 2.3), (*(c + d * 2.1 - (0, 0, 0.35)), 1.6, 1.4, 1.6)], UP), 0.12))
    rng = np.random.default_rng(3)
    for _ in range(config.fdm_pick(46, 0)):
        v = _n(rng.normal(size=3))
        ops.append(("add", Sphere(c + v * (2.25, 2.5, 2.05), rng.uniform(0.3, 0.42)), 0.15))
    s0 = c + d * 1.9 - (0, 0, 0.3)
    ops.append(("add", cord([s0, s0 + d * 2.0 - (0, 0, 0.35), s0 + d * 3.5 - (0, 0, 1.7), s0 + d * 4.1 - (0, 0, 3.9)], [1.3, 0.95, 0.66, 0.32]), 0.3))
    ops.append(("add", Cone(s0 - (0, 0, 0.9), s0 + d * 0.7 - (0, 0, 1.9), 0.6, 0.32), 0.2))
    return ops


def scorpion_ops(H):
    z = H + ZB
    rows = [(-10.6, z - 0.3, 3.4, 1.5, 1.7), (-8.0, z - 0.1, 4.7, 2.0, 2.1), (-5.0, z, 5.0, 2.5, 2.4), (-1.0, z, 5.2, 2.6, 2.6), (3.0, z - 0.1, 5.5, 2.6, 2.7), (7.0, z - 0.2, 5.2, 2.5, 2.6), (10.5, z - 0.4, 4.1, 2.2, 2.3), (13.4, z - 0.6, 2.6, 1.9, 1.9)]
    ops = [("add", Plates(rows, [-12.2, -0.8, 1.3, 3.4, 5.5, 7.6, 9.6, 11.6, 13.8]), 0.0)]
    for s in (-1, 1):
        ops.append(("add", Ellipsoid((s * 1.4, -11.6, z - 1.0), (1.1, 1.5, 0.95)), 0.35))  # chelicerae
        ops.append(("add", Cone((s * 1.4, -12.7, z - 1.2), (s * 0.7, -13.8, z - 1.9), 0.5, 0.32), 0.12))
        ops.append(("add", Ellipsoid((s * 3.4, -1.6, z - 1.5), (1.9, 4.6, 1.5)), 0.7))
    return ops


# ------------------------------------------------------------------ archer
def rosette(c, n, r, petals=8, k=0.05):
    """Raised rosette: petals round a boss."""
    u, v, w = frame(n)
    ops = [("add", Ellipsoid(c, (r, r, r * 0.42), np.stack([u, v, w], 1)), k)]
    if not config.FDM:
        for i in range(petals):
            a = 2 * math.pi * i / petals
            ops.append(("add", Sphere(c + (u * math.cos(a) + v * math.sin(a)) * r * 0.78 + w * r * 0.22, max(0.24, r * 0.27)), 0.04))
    ops.append(("add", Sphere(c + w * r * 0.4, config.fdm_pick(r * 0.34, 0.5)), 0.04))
    return ops


SHOULDER = _n((0.93, -0.36, 0.0))  # toward his left
FRONT = _n((-0.36, -0.93, 0.0))
AIM = _n((0.85, -0.53, 0.05))
RIGHT = _n((-0.53, -0.85, 0.0))
WAIST = np.array([0.0, -5.4, 12.3])
CHEST = np.array([0.1, -6.2, 19.2])
HEAD = np.array([0.0, -7.1, 27.6])


def torso_ops(H):
    """(masses, details, joints)."""
    Z = lambda q: np.asarray(q, float) + (0, 0, H)  # noqa: E731
    W, C = Z(WAIST), Z(CHEST)
    T = lambda a, b, c: C + SHOULDER * a + FRONT * b + UP * c  # noqa: E731
    b = [("add", Loft([(*(W - (0, 0, 2.6)), 3.9, 3.0, 3.0), (*W, 3.5, 2.6, 2.6), (*(W * 0.55 + C * 0.45), 3.8, 2.7, 2.8), (*C, 4.9, 3.0, 3.1), (*(C + UP * 2.6), 4.3, 2.4, 2.7), (*(C + UP * 4.3), 2.3, 1.7, 1.9)], FRONT), 0.0)]
    b.append(("add", Cone(T(0, -0.3, 3.4), Z(HEAD) - (0, 0, 1.8), 1.75, 1.6), 0.7))
    sl, sr = T(5.3, 0.1, 2.3), T(-5.2, -0.5, 2.5)
    hand = Z(HEAD) * (1, 1, 0) + RIGHT * 3.9 + UP * (H + 22.9) - AIM * 0.4
    grip = hand + AIM * 14.0
    d = []
    for s in (-1, 1):
        b += [("add", muscle(T(s * 0.7, 2.2, 0.0), T(s * 4.2, 1.6, 1.7), 1.5, 1.05), 0.35),  # pectoral
              ("add", muscle(T(s * 0.9, -0.6, 4.6), T(s * 4.6, -0.5, 2.9), 1.2, 1.1), 0.5),  # trapezius
              ("add", Ellipsoid(T(s * 3.3, -1.2, -1.2), (1.35, 1.7, 3.2), rot_matrix(0, s * 9, 0)), 0.7),  # lat
              ("add", Ellipsoid(T(s * 2.1, -2.3, 0.9), (1.7, 0.95, 2.2)), 0.4)]  # shoulder blade
        for i in range(3):  # abdominals and serratus
            d.append(("add", Ellipsoid(T(s * 0.95, 2.35 - 0.12 * i, -2.1 - 1.55 * i), (0.95, 0.62, 0.78)), 0.22))
            d.append(("add", muscle(T(s * 3.0, 1.7, -2.6 - 0.95 * i), T(s * 4.2, 0.5, -1.7 - 0.95 * i), 0.42, 0.42, 0.55), 0.2))
    d.append(("sub", Cone(T(0, 3.1, 1.6), T(0, 2.95, -5.6), 0.2), 0.3))
    d.append(("sub", Cone(T(0, -3.3, 2.0), T(0, -2.9, -6.0), 0.32), 0.45))
    # ---- arms
    el, wl = two_bone(sl, grip - _n(grip - sl) * 0.9, 5.4, 5.0, (0.7, 0.2, -0.8))
    er, wr = two_bone(sr, hand - AIM * 0.9 + RIGHT * 0.3, 5.3, 5.0, (-1.0, 0.1, 0.55))
    arms = []
    for s, sh, e, w in ((1, sl, el, wl), (-1, sr, er, wr)):
        f, g = _n(e - sh), _n(w - e)
        bend = _n(np.cross(np.cross(f, g), f)) if np.linalg.norm(np.cross(f, g)) > 0.05 else UP
        arms += [("add", Ellipsoid(sh + f * 0.7, (1.95, 1.95, 2.35), np.stack(frame(f), 1)), 0.6),
                 ("add", cord([sh, (sh + e) / 2, e], [1.6, 1.42, 1.15]), 0.4),
                 ("add", muscle(sh + f * 1.6 + bend * 0.55, e - f * 0.5 + bend * 0.45, 1.0, 1.05), 0.3),
                 ("add", muscle(sh + f * 1.2 - bend * 0.55, e - f * 1.2 - bend * 0.5, 1.05, 1.0), 0.3),
                 ("add", Loft([(*e, 1.12, 1.12, 1.12), (*(e + g * 1.4), 1.36, 1.3, 1.3), (*(e + g * 3.3), 1.0, 0.95, 0.95), (*w, 0.78, 0.72, 0.72)], None), 0.3)]
        d.append(("add", Torus(sh + f * 2.9, f, 1.62, config.fdm_pick(0.34, 0.5)), 0.05))  # arm ring with ram's-head ends
        d.append(("add", Torus(sh + f * 3.45, f, 1.6, config.fdm_pick(0.26, 0.45)), 0.05))
        d.append(("add", Cyl(w - g * 1.1, w - g * 0.1, 1.08, 1.02), 0.05))
        o = _n(np.cross(g, np.cross((0.2, -1.0, 0.3), g)))
        d += rosette(w - g * 0.6 + o * 1.05, o, 0.72)
    return b, arms, d, (T, sl, sr, hand, grip, W)


def dress_ops(H, T, W):
    """Straps, quiver, belt, kilt."""
    ops = []
    fp = config.fdm_pick
    for s in (-1, 1):  # crossed straps, front and back
        for q in ([(s * 3.9, 0.9, 3.4), (s * 2.6, 2.75, 1.7), (0.0, 3.2, -0.4), (-s * 2.3, 2.75, -2.8), (-s * 3.6, 1.0, -5.0)],
                  [(s * 3.9, 0.9, 3.4), (s * 3.2, -2.4, 3.0), (0.6 * s, -3.15, 0.4), (-s * 2.2, -2.9, -2.6), (-s * 3.6, -0.8, -5.0)]):
            ops.append(("add", Loft([(*T(*p), fp(0.42, 0.55), 0.85, 0.85) for p in q], np.cross(T(*q[4]) - T(*q[0]), T(0, q[2][1], 0) - T(0, 0, 0)), n=18, blade=True), 0.06))
    ops += rosette(T(0, 3.55, -0.4), FRONT, 1.15, 10)
    # broad belt with rosettes between two mouldings
    ops.append(("add", Loft([(*(W + (0, 0, z)), 3.95, 3.05, 3.05) for z in (-1.6, -0.5, 0.6)], FRONT, cap=0.2), 0.05))
    for z in (-1.7, 0.75):
        n = 28
        ring = [W + (0, 0, z) + SHOULDER * 4.0 * math.sin(2 * math.pi * i / n) + FRONT * 3.1 * math.cos(2 * math.pi * i / n) for i in range(n + 1)]
        ops += [("add", Cone(a, b, fp(0.34, 0.5)), 0.03) for a, b in zip(ring, ring[1:])]
    for i in range(fp(12, 9)):
        a = 2 * math.pi * i / fp(12, 9)
        o = SHOULDER * 4.0 * math.sin(a) + FRONT * 3.1 * math.cos(a)
        ops += rosette(W + o + (0, 0, -0.45), _n(SHOULDER * math.sin(a) / 4.0 + FRONT * math.cos(a) / 3.1), 0.72, 6)
    # kilt: a flared cloth, two tiers of fringe that spill over the shell
    ops.append(("add", Loft([(*(W - (0, 0, 1.6)), 3.9, 3.0, 3.0), (*(W - (0, 0, 2.8)), 4.5, 3.6, 3.7), (*(W - (0, 0, 3.8)), 4.9, 4.0, 4.0)], FRONT, cap=0.2), 0.1))
    for z, L, ra, rb, n in ((-2.6, 1.9, 4.6, 3.7, fp(30, 20)), (-1.8, 1.7, 4.1, 3.2, fp(26, 17))):
        for i in range(n):
            a = 2 * math.pi * (i + 0.5 * (z < -3)) / n
            o = SHOULDER * math.sin(a) + FRONT * math.cos(a)
            t = SHOULDER * math.cos(a) - FRONT * math.sin(a)
            p = W + SHOULDER * ra * math.sin(a) + FRONT * rb * math.cos(a) + (0, 0, z)
            ops.append(("add", lock(p, _n(o * 0.45 - UP), L, fp(0.42, 0.55), t, o * 0.35 - UP, t=0.4, wob=0.05 * (-1) ** i), 0.05))
    # quiver on the back, arrows, tassel
    a, b = T(1.6, -4.2, -5.6), T(-2.6, -4.6, 3.8)
    u = _n(b - a)
    ops += [("add", Cyl(a, b, 1.25, 1.6), 0.08), ("add", Sphere(a, 1.25), 0.05)]
    for t in (0.0, 0.33, 0.66, 1.0):
        ops.append(("add", Torus(a + (b - a) * t, u, 1.25 + 0.35 * t, fp(0.3, 0.45)), 0.05))
    m, n, _ = frame(u)
    for i in range(fp(5, 3)):
        q = b + (m * math.cos(i * 2.3) + n * math.sin(i * 2.3)) * 0.85
        e = q + _n(u + (m * math.cos(i * 2.3) + n * math.sin(i * 2.3)) * 0.14) * (2.2 + 0.4 * (i % 3))
        ops.append(("add", Cone(q - u, e, fp(0.42, 0.55)), 0.04))
        for k in range(3):
            v = _n(np.cross(u, m * math.cos(k * 2.1 + i) + n * math.sin(k * 2.1 + i)))
            ops.append(("add", Cone(e - u * 1.0 + v * 0.35, e - u * 0.2 + v * 0.55, fp(0.32, 0.45)), 0.04))
    ops.append(("add", Sphere(a - u * 1.3, 0.62), 0.1))
    for k in range(fp(5, 3)):
        v = m * math.cos(k * 1.3) + n * math.sin(k * 1.3)
        ops.append(("add", lock(a - u * 1.5 + v * 0.25, _n(v * 0.3 - u), 2.4, 0.42, np.cross(u, v), -UP - u * 0.4, t=0.4), 0.06))
    return ops


def spiral(c, n, r, s=1, turns=1.6, t=0.24):
    """Flat spiral curl on a surface with normal n."""
    u, v, w = frame(n)
    pts = [c + (u * math.cos(s * 2 * math.pi * turns * q) + v * math.sin(s * 2 * math.pi * turns * q)) * r * (0.1 + 0.9 * q) + w * 0.1 * (1 - q) for q in np.linspace(0, 1, 12)]
    return _cord(pts, [t] * 12)


def head_ops(H):
    """Bearded head and horned cap; local frame faces -Y."""
    C = HEAD + (0, 0, H)
    R = np.stack([_n((0.83, 0.56, 0.0)), -_n((0.56, -0.83, 0.0)), UP], 1)
    P = lambda *q: C + R @ np.asarray(q, float)  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(*q), rad, R if rr is None else R @ rr)  # noqa: E731
    N = lambda *q: R @ _n(q)  # noqa: E731
    K = lambda pts, rs, k: ("add", cord([P(*p) for p in pts], rs), k)  # noqa: E731
    fp, rf = config.fdm_pick, config.r_feature
    ops = [("add", E((0, 0.3, 0.8), (2.35, 2.75, 2.6)), 0.0), ("add", E((0, -0.7, -0.9), (2.0, 2.0, 2.2)), 0.6)]
    det = []
    for s in (-1, 1):
        ops.append(("add", E((s * 1.25, -1.75, -0.35), (0.85, 0.75, 0.7)), 0.4))  # cheekbone
        det += [("sub", E((s * 1.02, -2.75, 0.62), (0.78, 0.55, 0.46)), 0.15), ("add", E((s * 1.02, -2.12, 0.6), (0.66, 0.5, 0.48)), 0.03),
                K([(s * 0.3, -2.55, 0.5), (s * 1.0, -2.72, 1.02), (s * 1.95, -2.05, 0.55)], [0.2, 0.25, 0.2], 0.06),
                K([(s * 0.3, -2.55, 0.5), (s * 1.0, -2.68, 0.12), (s * 1.95, -2.05, 0.55)], [0.2, 0.23, 0.2], 0.06),
                K([(0, -2.85, 1.45), (s * 0.9, -2.8, 1.85), (s * 1.9, -2.15, 1.6), (s * 2.3, -1.4, 1.0)], [0.38, 0.42, 0.36, 0.26], 0.12),
                ("add", E((s * 0.5, -3.05, -0.72), (0.36, 0.42, 0.34)), 0.12)]
        if not config.FDM:
            det.append(("sub", Sphere(P(s * 0.98, -2.66, 0.58), 0.2), 0.03))
        # moustache, curling out over the beard
        det.append(K([(s * 0.1, -3.15, -1.2), (s * 0.95, -3.0, -1.35), (s * 1.8, -2.45, -1.75), (s * 2.3, -2.0, -1.45), (s * 2.1, -2.2, -1.0)], [0.36, 0.46, 0.4, 0.32, 0.28], 0.08))
        # ear and ring
        det += [("add", E((s * 2.5, 0.2, 0.3), (0.4, 0.62, 0.95), rot_matrix(10, 0, s * -20)), 0.15), ("sub", E((s * 2.85, -0.05, 0.4), (0.25, 0.32, 0.5)), 0.08),
                ("add", Torus(P(s * 2.75, 0.1, -1.25), N(0.15 * s, 1, 0), 0.5, fp(0.26, 0.42)), 0.08), ("add", Sphere(P(s * 2.75, 0.05, -2.0), fp(0.42, 0.55)), 0.08)]
    det += [K([(0, -2.65, 1.3), (0, -3.15, 0.3), (0, -3.6, -0.55)], [0.42, 0.44, 0.52], 0.12), K([(-0.55, -3.0, -1.75), (0, -3.2, -1.85), (0.55, -3.0, -1.75)], [0.26, 0.34, 0.26], 0.05)]
    # beard: a squared slab, rows of ringlets between bands of waves
    slab = Loft([(*P(0, -1.2, -1.6), 2.4, 1.6, 1.6), (*P(0, -2.0, -3.4), 2.3, 1.25, 1.4), (*P(0, -2.5, -5.6), 2.1, 1.0, 1.3), (*P(0, -2.7, -7.7), 1.95, 0.85, 1.1)], R @ np.array([0, -1.0, 0]), cap=0.25)
    ops.append(("add", slab, 0.2))
    rad = fp(0.46, 0.62)
    for z, kind in ((-2.5, 1), (-3.4, 1), (-4.75, 0), (-6.05, 1), (-7.45, 1)):
        q = (-z - 1.6) / 6.1
        yf = float(np.interp(-z, [1.6, 3.4, 5.6, 7.7], [2.8, 3.25, 3.5, 3.55]))
        w = float(np.interp(-z, [1.6, 3.4, 5.6, 7.7], [2.4, 2.3, 2.1, 1.95]))
        n = fp(6, 4)
        for i in range(n):
            x = (2 * (i + 0.5) / n - 1) * 0.94
            y = -yf + (yf - 2.0) * (1 - math.sqrt(max(0, 1 - x * x)))
            if kind:
                c, nn = P(x * w, y - 0.02, z), N(x * 0.8, -1.0, 0)
                det.append(("add", Ellipsoid(c, (rad, rad, 0.32), np.stack(frame(nn), 1)), 0.03))
                if not config.FDM:
                    det.append(("add", spiral(c + nn * 0.26, nn, 0.36, s=1 if x > 0 else -1, turns=1.3, t=0.17), 0.02))
            else:
                det.append(K([(x * w, y + 0.05, z + 0.75), (x * w + 0.14, y - 0.12, z + 0.25), (x * w - 0.14, y - 0.12, z - 0.25), (x * w, y + 0.02, z - 0.75)], [0.28, 0.33, 0.33, 0.28], 0.04))
    for s in (-1, 1):  # side whiskers up to the ear
        for z, y in ((-1.7, -1.5), (-0.8, -0.95), (0.0, -0.75)):
            c = P(s * (2.2 + 0.05 * z), y, z)
            det.append(("add", Ellipsoid(c, (0.45, 0.45, 0.38), np.stack(frame(N(s, -0.6, 0)), 1)), 0.05))
    # long hair: waves down the nape to a roll of curls on the shoulders
    ops.append(("add", Loft([(*P(0, 1.0, 1.0), 2.55, 1.9, 1.5), (*P(0, 1.6, -1.6), 2.8, 1.7, 1.2), (*P(0, 2.1, -4.2), 3.3, 1.5, 0.9)], R @ np.array([0, 1.0, 0]), cap=0.3), 0.15))
    n = fp(11, 7)
    for i in range(n):
        a = (2 * i / (n - 1) - 1) * 1.45
        sx, cy = math.sin(a), math.cos(a)
        pt = lambda r, z, w=0.0: P(sx * (r[0]) + w * cy, 1.0 + (r[2]) + cy * r[1] - w * sx, z)  # noqa: E731,B023
        det.append(("add", cord([pt((2.5, 1.9, 0), 1.6), pt((2.75, 1.9, 0.2), 0.2, 0.15), pt((2.85, 1.85, 0.5), -1.4, -0.15), pt((3.05, 1.7, 0.8), -3.0, 0.15), pt((3.3, 1.65, 1.0), -4.0)], [0.36, 0.42, 0.42, 0.42, 0.42]), 0.06))
        det.append(("add", Sphere(pt((3.45, 1.7, 1.05), -4.5), fp(0.66, 0.72)), 0.05))
        if not config.FDM:
            det.append(("add", spiral(pt((3.45, 1.7, 1.05), -4.5) + N(sx, cy, 0) * 0.55, N(sx, cy, 0), 0.42, t=0.18), 0.03))
    # cap of divinity: domed cylinder, brim, three pairs of horns meeting over the brow, a rosette and a knob
    prof = [(1.9, 2.65, 2.95), (3.2, 2.6, 2.85), (4.4, 2.3, 2.5), (5.3, 1.7, 1.85), (5.8, 0.9, 1.0)]
    det.append(("add", Loft([(*P(0, 0.25 + 0.05 * z, z), a, b, b) for z, a, b in prof], R @ np.array([0, -1.0, 0]), cap=0.25), 0.08))
    n = 28
    ring = [P(2.72 * math.sin(2 * math.pi * i / n), 0.35 - 3.02 * math.cos(2 * math.pi * i / n), 1.95) for i in range(n + 1)]
    det += [("add", Cone(a, b, fp(0.38, 0.5)), 0.04) for a, b in zip(ring, ring[1:])]
    for j, (z, a, b) in enumerate(((2.65, 2.75, 3.0), (3.7, 2.66, 2.85), (4.7, 2.3, 2.45))):
        for s in (-1, 1):
            pts = []
            for q, dz in zip((165, 125, 85, 48, 20, 8), (0.0, -0.05, -0.05, 0.1, 0.55, 1.25)):
                t = math.radians(q)
                pts.append((s * (a * math.sin(t) + (0.12 if q < 25 else 0)), 0.45 - b * math.cos(t) - (0.2 if q < 50 else 0), z + dz))
            det.append(K(pts, [0.4, 0.48, 0.5, 0.46, 0.4, 0.32], 0.05))
    det.append(("add", Sphere(P(0, 0.6, 6.3), 0.8), 0.12))
    det.append(("add", Torus(P(0, 0.6, 5.85), UP, 0.85, fp(0.28, 0.45)), 0.05))
    return ops, det


def bow_ops(hand, grip):
    """Recurved composite bow at full draw, its string, and an arrow nocked."""
    fp = config.fdm_pick
    B = lambda a, z: grip + AIM * a + UP * z  # noqa: E731
    ops = []
    for s in (-1, 1):
        ops.append(("add", cord([B(0, 0), B(-0.1, s * 1.6), B(-0.9, s * 4.2), B(-2.9, s * 6.7), B(-4.1, s * 8.0), B(-3.9, s * 9.3), B(-2.9, s * 10.2)], [0.62, 0.66, 0.72, 0.64, 0.52, 0.5, 0.55]), 0.0))
        for q in ((-0.45, 3.0), (-0.9, 4.2), (-1.7, 5.4)):
            ops.append(("add", Torus(B(q[0], s * q[1]), _n(AIM * -0.35 + UP * s), 0.66, fp(0.22, 0.32)), 0.04))
        ops.append(("add", Sphere(B(-2.7, s * 10.3), 0.72), 0.1))  # duck's-head tips
        ops.append(("add", Cone(B(-2.7, s * 10.35), B(-1.7, s * 10.2), 0.45, 0.32), 0.1))
        ops.append(("add", Cone(B(-3.95, s * 9.0), hand + UP * s * 0.3, fp(0.36, 0.5)), 0.0))
    a = hand - AIM * 0.5
    tip = grip + AIM * 1.8
    up = UP * 0.0
    ops.append(("add", Cone(a + up, tip, fp(0.42, 0.52)), 0.0))
    M = np.stack([np.cross(UP, AIM), np.cross(AIM, np.cross(UP, AIM)), AIM], 1)
    ops.append(("add", Loft([(*(tip - AIM * 0.3), 0.3, 0.45, 0.45), (*(tip + AIM * 0.5), 0.4, 1.0, 1.0), (*(tip + AIM * 1.5), 0.36, 0.62, 0.62), (*(tip + AIM * 2.5), 0.28, 0.3, 0.3)], M[:, 1], blade=True), 0.06))
    for i in range(3):  # fletching
        v = M[:, 0] * math.cos(i * 2.094 + 0.5) + M[:, 1] * math.sin(i * 2.094 + 0.5)
        ops.append(("add", Loft([(*(a - AIM * 0.9 + v * 0.45), fp(0.26, 0.42), 0.5, 0.5), (*(a - AIM * 1.6 + v * 0.55), fp(0.26, 0.42), 0.55, 0.55), (*(a - AIM * 2.6 + v * 0.45), fp(0.26, 0.42), 0.35, 0.35)], v, blade=True), 0.06))
    ops.append(("add", Cone(a, a - AIM * 2.6, fp(0.42, 0.52)), 0.03))
    return ops


# ------------------------------------------------------------------ base
def gate_ops(H, g):
    """Broken pier of the gate of the sun: brick courses, stepped battlement, niche."""
    fp = config.fdm_pick
    R = rot_matrix(0, 0, -38)
    c = np.array([-12.6, 15.2, H])
    P = lambda *q: c + R @ np.asarray(q, float)  # noqa: E731
    ops = [("add", Box(P(0, 0, 0.6), (4.1, 3.2, 2.2), 0.2, R), 0.0)]
    rng = np.random.default_rng(8)
    n3 = Noise3(1.6, 12)
    course, brick, gw = 1.3, 2.4, fp(0.13, 0.22)

    def bricks(b):
        """Box with mortar joints cut into it, the courses in running bond."""
        def fn(X, Y, Z):
            d = b(X, Y, Z) + 0.14 * n3(X, Y, Z)
            dx, dy, z = X - c[0], Y - c[1], Z - H - 2.6
            u, v = dx * R[0, 0] + dy * R[1, 0], dx * R[0, 1] + dy * R[1, 1]
            row = np.floor(z / course)
            off = 0.5 * brick * np.mod(row, 2)
            near = lambda q, p: np.abs(q / p - np.round(q / p)) * p  # noqa: E731
            face = np.abs(np.abs(u) / 3.1) > np.abs(np.abs(v) / 2.3)  # end walls run along v
            j = np.minimum(near(z, course), np.where(face, near(v + off, brick), near(u + off, brick)))
            return d + 0.26 * (1 - _smoothstep(gw, gw + 0.16, j))
        lo, hi = b.bbox()
        return Func(fn, lo - 0.2, hi + 0.2)
    ops.append(("add", bricks(Box(P(0, 0, 7.6), (3.1, 2.3, 5.6), 0.12, R)), 0.0))
    # stepped battlement, its right half fallen
    for x, w, zt in ((-0.9, 2.2, 14.5), (-1.45, 1.65, 15.8), (-1.45, 0.85, 17.1)):
        ops.append(("add", bricks(Box(P(x, 0, (zt + 12.6) / 2), (w, 2.3, (zt - 12.6) / 2), 0.12, R)), 0.0))
    ops.append(("add", Box(P(1.9, 0.5, 13.4), (1.0, 0.8, 0.6), 0.14, R @ rot_matrix(8, 12, 25)), 0.05))
    # niche of three steps with a standing sun standard in it
    for k, (w, zt) in enumerate(((1.75, 11.4), (1.25, 10.8))):
        ops.append(("sub", Box(P(0, -3.1 + 0.42 * k, (zt + 3.0) / 2), (w, 0.62, (zt - 3.0) / 2), 0.05, R), 0.03))
    ops.append(("add", Cone(P(0, -2.0, 3.2), P(0, -2.0, 7.6), fp(0.4, 0.5)), 0.1))
    ops.append(("add", Torus(P(0, -2.05, 8.7), R @ np.array([0, 1.0, 0]), 0.85, fp(0.32, 0.45)), 0.06))
    ops.append(("add", Sphere(P(0, -2.05, 8.7), 0.55), 0.05))
    # moulding above the foot
    ops.append(("add", Box(P(0, 0, 2.55), (3.75, 2.95, 0.4), 0.2, R), 0.05))
    # fallen bricks
    for x, y, a in ((-18.6, 8.4, 20), (-16.6, 9.6, 65), (-6.6, 20.4, -15), (-9.0, 21.2, 40), (-19.6, 10.2, -40)):
        zz = H + float(g(x, y)) + 0.35
        ops.append(("add", Box((x, y, zz), (1.0, 0.75, 0.6), 0.14, rot_matrix(rng.uniform(-14, 14), rng.uniform(-14, 14), a)), 0.05))
    return ops


def sun_ops(H, g):
    """Disc of the sun god leaning on the rocks: rim, four-pointed star, wavy rays between the points."""
    fp = config.fdm_pick
    n = _n((0.34, 0.72, 0.62))
    c = np.array([8.2, 15.4, H + float(g(8.2, 15.4)) + 3.7])
    u, v, w = frame(n)
    M = np.stack([u, v, w], 1)
    D = lambda a, r, h=0.0: c + (u * math.cos(a) + v * math.sin(a)) * r + w * h  # noqa: E731
    ops = [("add", Cyl(c - w * 0.75, c + w * 0.35, 4.9, 4.9), 0.0), ("add", Torus(c + w * 0.35, w, 4.6, fp(0.42, 0.55)), 0.05)]
    for i in range(4):
        a = math.pi / 2 * i + 0.25
        pts = [D(a, 0.4, 0.4), D(a, 1.6, 0.45), D(a, 4.0, 0.35)]
        ops.append(("add", Loft([(*pts[0], 0.35, 0.8, 0.8), (*pts[1], 0.4, 0.75, 0.75), (*pts[2], 0.3, fp(0.2, 0.4), fp(0.2, 0.4))], np.cross(w, D(a, 1) - c), blade=True), 0.04))
        for k in ((-0.28, 0.0, 0.28) if not config.FDM else (0.0,)):
            b = a + math.pi / 4 + k
            q = [D(b + 0.12 * (-1) ** j / (0.6 + 0.4 * r), r, 0.35) for j, r in enumerate((1.5, 2.2, 2.9, 3.5, 4.1))]
            ops.append(("add", _cord(q, [fp(0.23, 0.42)] * 5), 0.03))
    ops += [("add", Sphere(c + w * 0.3, 1.05), 0.05), ("add", Torus(c + w * 0.5, w, 1.35, fp(0.24, 0.4)), 0.03)]
    # the rock it leans on
    n3 = Noise3(2.2, 77)
    for q, r in (((6.4, 11.4, 0.6), (3.0, 2.0, 4.2)), ((10.6, 12.6, 0.0), (1.8, 1.7, 3.0)), ((13.6, 16.0, 0.0), (1.7, 1.4, 1.7)), ((2.6, 15.6, 0.0), (1.6, 1.3, 1.6))):
        b = Box(np.array(q) + (0, 0, H), r, 0.9, rot_matrix(10, -8, q[0] * 40))
        ops.append(("add", Func(lambda X, Y, Z, b=b: b(X, Y, Z) + 0.8 * n3(X, Y, Z) + 0.25 * np.abs(n3(X * 2.3, Y * 2.3, Z * 2.3)), *(v + o for v, o in zip(b.bbox(), (-0.8, 0.8)))), 0.15))
    return ops


def traveller_ops(H, g):
    """What is left of the last one who came up the road."""
    fp, rf = config.fdm_pick, config.r_feature
    Z = lambda x, y, dz=0.0: np.array([x, y, H + float(g(x, y)) + dz])  # noqa: E731
    # skull
    C, R = Z(-3.8, -18.6, 1.25), rot_matrix(-8, 14, -24)
    P = lambda *q: C + R @ np.asarray(q, float)  # noqa: E731
    ops = [("add", Ellipsoid(P(0, 0.35, 0.3), (1.45, 1.75, 1.45), R), 0.0), ("add", Ellipsoid(P(0, -1.0, -0.75), (0.95, 0.85, 0.75), R), 0.3)]
    for s in (-1, 1):
        ops += [("sub", Ellipsoid(P(s * 0.58, -1.45, 0.0), (0.42, 0.7, 0.42), R), 0.06), ("add", cord([P(s * 0.5, -1.35, -0.55), P(s * 1.25, -0.75, -0.5), P(s * 1.4, 0.1, -0.35)], [0.28, 0.32, 0.28]), 0.08)]
    ops.append(("sub", Ellipsoid(P(0, -1.75, -0.5), (0.2, 0.4, 0.32), R), 0.05))
    for x in ((-0.6, -0.2, 0.2, 0.6) if not config.FDM else ()):
        ops.append(("add", Cone(P(x, -1.62, -1.2), P(x, -1.62, -1.6), 0.22), 0.03))
    # round wicker-and-boss shield, an arrow through it
    c, n = Z(4.0, -20.0, 0.75), _n((0.1, -0.35, 0.95))
    u, v, w = frame(n)
    M = np.stack([u, v, w], 1)
    ops += [("add", Ellipsoid(c, (2.9, 2.9, fp(0.75, 0.9)), M), 0.0), ("add", Torus(c, w, 2.75, fp(0.36, 0.52)), 0.05), ("add", Sphere(c + w * 0.45, 0.8), 0.08)]
    if not config.FDM:
        ops += [("add", Torus(c + w * h, w, r, 0.24), 0.04) for r, h in ((1.35, 0.62), (2.05, 0.45))]
    d = _n((0.35, 0.25, 0.9))
    a = c + u * 1.5
    ops += [("add", Cone(a, a + d * 4.4, fp(0.42, 0.52)), 0.05)]
    for i in range(3):
        k = _n(np.cross(d, frame(d)[0] * math.cos(i * 2.09) + frame(d)[1] * math.sin(i * 2.09)))
        ops.append(("add", Cone(a + d * 3.1 + k * 0.42, a + d * 4.4 + k * 0.6, fp(0.32, 0.45)), 0.05))
    # broken spear
    r = config.r_haft(0.48)
    p, q = Z(-14.8, -13.8, 0.55), Z(-8.2, -17.6, 0.5)
    e = _n(p - q)
    ops += [("add", Cone(q, p, r), 0.0), ("add", Loft([(*(p - e * 0.2), 0.42, 0.5, 0.5), (*(p + e * 1.0), 0.48, 0.95, 0.95), (*(p + e * 3.4), 0.3, rf(0.25), rf(0.25))], np.cross(UP, e), blade=True), 0.08), ("add", Torus(p - e * 0.4, e, r, 0.24), 0.05),
            ("add", Cone(q, q - e * 0.7 + (0.2, 0.3, 0.1), r * 0.8, rf(0.3)), 0.05)]
    p, q = Z(-9.4, -20.0, 0.5), Z(-6.6, -21.0, 0.5)
    ops.append(("add", Cone(p, q, r), 0.05))
    return ops


def build(seed=5353):
    global TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.12, 0.128))
    crag = Crag(seed)
    lo, hi = (-24.4, -24.4, H - 0.9), (24.4, 24.4, H + 38.0)
    f = Field(lo, hi, h)
    X, Y, Z = f.grid()
    g = crag(X[:, :, 0], Y[:, :, 0])[:, :, None]
    f.d = ((Z - H - g) * 0.72).astype(np.float32)
    f.apply_ops(gate_ops(H, crag) + sun_ops(H, crag) + traveller_ops(H, crag))
    fig = Field(lo, hi, h)
    pinch = pincer_ops(H, 1, [(2.8, -7.4, 7.2), (5.6, -9.2, 7.8), (9.6, -6.9, 9.0), (12.4, -9.6, 7.4)], (-0.02, -1.0, -0.2), 0.7)
    pinch += pincer_ops(H, -1, [(-2.8, -7.4, 7.2), (-5.6, -9.6, 8.0), (-9.8, -8.0, 10.2), (-11.6, -10.8, 10.4)], (0.16, -1.0, 0.32), 1.0)
    fig.apply_ops(scorpion_ops(H) + leg_ops(H, crag) + pinch + tail_ops(H))
    if not config.FDM:  # granular carapace
        rng = np.random.default_rng(21)
        for _ in range(70):
            x, y = rng.uniform(-4.2, 4.2), rng.uniform(-11.0, -1.4)
            q = fig.surface_point((x, y, H + ZB), UP, t_max=4.0)
            if q is not None:
                fig.add(Sphere(q - (0, 0, 0.08), rng.uniform(0.26, 0.42)), 0.12)
    for s in (-1, 1):  # median eyes on their ridge, three small ones at each front corner
        q = fig.surface_point((s * 0.62, -10.2, H + ZB), UP, t_max=4.0)
        if q is not None:
            fig.add(Ellipsoid(q, (0.62, 0.85, 0.45)), 0.25)
            fig.add(Sphere(q + (s * 0.12, -0.15, 0.4), config.fdm_pick(0.42, 0.55)), 0.04)
        for k in range(config.fdm_pick(3, 0)):
            q = fig.surface_point((s * (2.2 + 0.42 * k), -11.0 + 0.55 * k, H + ZB), UP, t_max=4.0)
            if q is not None:
                fig.add(Sphere(q, 0.33), 0.04)
    mass, arms, det, (T, sl, sr, hand, grip, W) = torso_ops(H)
    man = Field(lo, hi, h)
    man.apply_ops(mass + arms + det)
    man.apply_ops(dress_ops(H, T, W))
    hm, hd = head_ops(H)
    head = Field(lo, hi, h)
    head.apply_ops(hm)
    head.apply_ops(hd)
    man.d = np.minimum(man.d, head.d)
    del head
    fists = fist_ops(grip, UP, -AIM * 0.7 + SHOULDER * 0.5, s=1.15, rh=0.6), fist_ops(hand, UP, RIGHT * 0.8 - AIM * 0.7, s=1.12, rh=0.4)
    bow = bow_ops(hand, grip)
    for b, d in fists:
        bow += b + d
    man.apply_ops(bow)
    f.d = np.minimum(np.minimum(f.d, fig.d), man.d)
    f.d -= config.fdm_pick(0.0, 0.06)  # carry fringe, fingers and claw tips over the minimum wall
    del fig, man
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25), f.d.shape)).astype(np.float32)
    f.fill_voids()
    TOP = float(HEAD[2] + 3.4)
    m = f.to_manifold()
    if config.QUALITY == "print":  # merge the flat runs of voxel facets, far below print resolution
        m = m.simplify(0.01)
    out = no_specks(bevel_base(D) + m, n=400)
    parts = out.decompose()
    if len(parts) > 1:
        print("girtablilu: loose parts", [(round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in sorted(parts, key=lambda p: -p.volume())[1:8]])
    return max(parts, key=lambda q: q.volume()) if len(parts) > 1 else out


def measure_height(m):
    """Crown of the head above the base top (cap and horns excluded)."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/girtablilu.py",
#  "items": [
#   {"id": "detail:girtablilu", "name": "Girtablilu", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/girtablilu.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["desert", "mountain"],
#     "features": ["beard", "eight legs", "horned cap", "pincers", "ruined gate", "scorpion body", "segmented tail", "sting", "sun disc"],
#     "gear": ["arm bands", "belt", "horned cap", "quiver"],
#     "origin": ["mesopotamian"],
#     "pose": ["drawing a bow from a crag, tail arched to strike"],
#     "race": ["scorpion-man"],
#     "role": ["guardian"],
#     "weapons": ["bow", "pincers", "sting"]}}
#  ]}
# ///

"""Clockwork Soldier, Medium, 25 mm base: a wind-up guardsman on the march, a halberd leaning on its
shoulder, one boot planted on the head of another automaton, its winding key turning in its back.

Detail pass: sculpted from scratch as a machine (it was a barrel with round-ended tubes for limbs and a
box for an axe). Two primitives give it hard edges: `Lathe` (a turned profile about any axis) and `Plate`
(a cut outline with holes and an optional ground edge).

Torso: a turned cuirass with a rolled waist and collar and riveted bands, a bolted round window in the
chest onto a meshing gear train, a pressure gauge for a belt buckle and a fauld of two lames. Head: a
nutcracker's face on a drum helm: ringed lens eyes under a riveted brow band, a nasal, a brass moustache,
and a hinged jaw with a row of teeth, below a bristle crest. Limbs: turned sleeves on pinned hinge joints
with slotted bolts, three-lame pauldrons, domed knee cops, a piston behind each shin, and laminated boots
with a sole and heel. Hands: a palm block, three jointed fingers and a thumb. Back: a toothed ratchet
wheel with its pawl, the two-bowed key turned part way round, and vent slots.

Halberd: a crescent blade with a ground edge, a beaked fluke, a long spike, a socket, langets and a shod butt.

Base (flagstone): the fallen automaton's head with its neck spring sprung out, loose gears, a spanner,
a hex nut and a screw.

Generic construct (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is laid out with z = 0
at the floor and lifted onto the base at the end.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Prim, Sphere, frame, rot_matrix
from detailed.undead import Tube

META = {"name": "Clockwork Soldier", "diam": 25.0, "size": "M", "height": 25.0, "color": (168, 140, 88)}
TAGS = {"category": "monster", "race": "clockwork", "creature_type": "construct", "role": "guardian",
        "weapons": ["halberd"], "gear": ["winding key", "gears"], "armor": "plate",
        "features": ["gears", "rivets", "hinge joints", "winding key"], "pose": "marching, halberd shouldered"}
HELM_TOP = 25.7  # top of the helmet dome above the floor (crest and halberd excluded)


# ------------------------------------------------------------------ hard-surface primitives
def _poly(P, x, y):
    """Signed distance to the closed polygon P (negative inside)."""
    d = np.full(np.broadcast(x, y).shape, 1e9)
    s = np.ones(d.shape)
    for i in range(len(P)):
        (ax, ay), (bx, by) = P[i], P[i - 1]
        ex, ey = bx - ax, by - ay
        wx, wy = x - ax, y - ay
        t = np.clip((wx * ex + wy * ey) / (ex * ex + ey * ey + 1e-12), 0.0, 1.0)
        d = np.minimum(d, (wx - ex * t) ** 2 + (wy - ey * t) ** 2)
        c1, c2, c3 = y >= ay, y < by, ex * wy > ey * wx
        s = np.where((c1 & c2 & c3) | (~c1 & ~c2 & ~c3), -s, s)
    return s * np.sqrt(d)


class _Framed(Prim):
    def __init__(self, c, R, lo, hi):
        self.c, self.R = np.asarray(c, float), np.asarray(R, float)
        q = np.array([[x, y, z] for x in (lo[0], hi[0]) for y in (lo[1], hi[1]) for z in (lo[2], hi[2])]) @ self.R.T + self.c
        self.box = q.min(0), q.max(0)

    def bbox(self):
        return self.box

    def local(self, X, Y, Z):
        d = (X - self.c[0], Y - self.c[1], Z - self.c[2])
        return [sum(self.R[i, j] * d[i] for i in range(3)) for j in range(3)]


def _ease(prof):
    """Slope the square steps of a turned profile to 45 degrees, so a band is not a thin free ridge."""
    k = 1.0
    P = [list(q) for q in prof]
    for i in range(1, len(prof)):
        (r0, z0), (r1, z1) = prof[i - 1], prof[i]
        dr = abs(r1 - r0)
        if dr < 0.05 or dr > 0.5 or z1 - z0 < 0 or z1 - z0 >= k * dr:
            continue
        j, o, sgn = (i - 1, i - 2, -1) if r0 < r1 else (i, i + 1, 1)  # move the lower point away from the ridge
        if 0 <= o < len(prof):
            P[j][1] += sgn * min(k * dr - (z1 - z0), 0.7 * abs(prof[o][1] - prof[j][1]))
    return [tuple(q) for q in P]


class Lathe(_Framed):
    """The profile [(radius, height), ...] turned about local z; `oval` = (x, y) scale of the section."""

    def __init__(self, c, R, prof, oval=(1.0, 1.0)):
        prof = _ease(prof)
        r = max(p[0] for p in prof)
        self.P = [(-r, prof[0][1])] + list(prof) + [(-r, prof[-1][1])]
        self.oval = oval
        super().__init__(c, R, (-r * oval[0], -r * oval[1], min(p[1] for p in prof)), (r * oval[0], r * oval[1], max(p[1] for p in prof)))

    def __call__(self, X, Y, Z):
        x, y, z = self.local(X, Y, Z)
        return _poly(self.P, np.sqrt((x / self.oval[0]) ** 2 + (y / self.oval[1]) ** 2), z) * min(self.oval)


class Plate(_Framed):
    """The outline P (local x, y) cut from a plate of half-thickness t, with `holes`. A `bevel` > 0
    grinds both faces down to the half-thickness `edge` at the outline over a slope of `bevel`."""

    def __init__(self, c, R, P, t, holes=(), bevel=0.0, edge=0.3):
        P = np.asarray(P, float)
        self.P, self.t, self.holes, self.bevel, self.edge = P, t, holes, bevel, edge
        super().__init__(c, R, (*P.min(0), -t), (*P.max(0), t))

    def __call__(self, X, Y, Z):
        x, y, z = self.local(X, Y, Z)
        d = _poly(self.P, x, y)
        t = np.minimum(self.t, self.edge - d * self.bevel) if self.bevel else self.t
        for hx, hy, hr in self.holes:
            d = np.maximum(d, hr - np.sqrt((x - hx) ** 2 + (y - hy) ** 2))
        return np.maximum(d, np.abs(z) - t)


def _axis(w, up=(0, 0, 1)):
    return np.stack(frame(w, up), 1)


def _arc(cx, cy, r, a0, a1, n=12):
    return [(cx + r * math.cos(math.radians(a)), cy + r * math.sin(math.radians(a))) for a in np.linspace(a0, a1, n)]


def _smooth(P, n=5):
    """A Catmull-Rom curve through the profile points P."""
    Q = np.array([P[0], *P, P[-1]], float)
    t = np.linspace(0, 1, n, endpoint=False)[:, None]
    out = [0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t ** 2 + (3 * b - a - 3 * c + d) * t ** 3) for a, b, c, d in zip(Q, Q[1:], Q[2:], Q[3:])]
    return [tuple(q) for q in np.concatenate(out)] + [tuple(P[-1])]


def _gear_outline(r, n, depth, phase=0.0):
    out = []
    for i in range(n):
        for da, q in ((-0.32, r - depth), (-0.2, r), (0.2, r), (0.32, r - depth)):
            a = 2 * math.pi * (i + da + phase) / n
            out.append((q * math.cos(a), q * math.sin(a)))
    return out


def _gear(f, c, R, r, n, t, phase=0.0, spokes=0, hub=0.4):
    """A toothed wheel: rim, lightening holes between the spokes, a raised hub with a pin."""
    depth = config.fdm_pick(0.34, 0.42)
    rr = (r - depth + hub) / 2
    holes = [(rr * math.cos(a), rr * math.sin(a), 0.27 * (r - depth - hub)) for a in 2 * math.pi * np.arange(spokes) / max(spokes, 1)] if not config.FDM else []
    f.add(Plate(c, R, _gear_outline(r, n, depth, phase), t, holes), k=0.0)
    f.add(Lathe(c, R, [(hub, -t), (hub, t + 0.16), (hub * 0.55, t + 0.16), (hub * 0.55, t + 0.32)]), k=0.0)


def _rivets(f, c, R, r, n, z=0.0, oval=(1.0, 1.0), a0=0.0, skip=None):
    r -= 0.13  # low domes: a wide sphere sunk below the surface
    for i in range(n):
        a = a0 + 2 * math.pi * i / n
        if skip and skip(math.degrees(a) % 360):
            continue
        q = np.array([r * oval[0] * math.cos(a), r * oval[1] * math.sin(a), z])
        f.add(Sphere(np.asarray(c) + R @ q, config.fdm_pick(0.31, 0.36)), k=0.02)


def _hinge(f, c, ax, r, w):
    """A pinned joint: a drum across the limb with a rim and a slotted bolt head on each end."""
    ax = np.asarray(ax, float) / np.linalg.norm(ax)
    R = _axis(ax)
    f.add(Lathe(c, R, [(r - 0.14, -w), (r, -w + 0.14), (r, -w + 0.4), (r - 0.2, -w + 0.5), (r - 0.2, w - 0.5),
                       (r, w - 0.4), (r, w - 0.14), (r - 0.14, w)]), k=0.0)
    for s in (-1, 1):
        e = np.asarray(c) + ax * s * w
        f.add(Lathe(e, _axis(ax * s), [(r * 0.55, -0.3), (r * 0.55, 0.14), (r * 0.4, 0.26)]), k=0.0)
        f.sub(Box(e + ax * s * 0.3, np.array([r * 0.7, 0.11, 0.18]), 0.0, _axis(ax * s) @ rot_matrix(0, 0, 35)), k=0.0)


def _limb(f, a, b, prof, up=(1, 0, 0), oval=(1.0, 1.0)):
    """A turned sleeve between two joints; the profile heights are fractions of the length."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = np.linalg.norm(b - a)
    f.add(Lathe(a, _axis(b - a, up), [(r, t * L) for r, t in prof], oval), k=0.0)


# ------------------------------------------------------------------ parts
def _helm(f, c, R, crest):
    """The head: c is the middle of the lower rim, local z up the helm, local -y the face."""
    P = lambda x, y, z: np.asarray(c) + R @ np.array([x, y, z], float)  # noqa: E731
    dome = [(1.98 * math.cos(t), 3.15 + 1.55 * math.sin(t)) for t in np.linspace(0.0, 1.5, 12)]
    f.add(Lathe(c, R, [(1.6, 0.0), (2.12, 0.05), (2.12, 0.42), (1.9, 0.6), (1.9, 2.75), (2.14, 2.82), (2.14, 3.3), (1.98, 3.38)] + dome[2:]), k=0.0)
    _rivets(f, c, R, 2.14, 14, 3.06, a0=math.pi / 14)
    # face: a shallow plate recess, ringed lenses, nasal, moustache, hinged jaw with teeth
    Rf = R @ rot_matrix(90, 0, 0)  # local z out of the face (-y), local y up
    for s in (-1, 1):
        e = P(s * 0.86, -1.7, 2.12)
        Re = R @ rot_matrix(0, 0, s * 24) @ rot_matrix(90, 0, 0)
        f.add(Lathe(e, Re, [(0.84, -0.8), (0.8, 0.3), (0.66, 0.46), (0.56, 0.46), (0.42, 0.18)]), k=0.0)
        f.add(Ellipsoid(e + Re @ np.array([0, 0, 0.1]), (0.46, 0.46, 0.28), Re), k=0.0)
        # moustache: two tapering lobes that turn up at the tips
        m = [P(s * 0.05, -2.12, 1.28), P(s * 0.6, -2.12, 1.1), P(s * 1.2, -1.86, 1.08), P(s * 1.72, -1.5, 1.42), P(s * 1.9, -1.4, 1.78)]
        f.add(Tube(m, [0.3, 0.38, 0.34, 0.3, 0.26]), k=0.06)
        # jaw hinge
        f.add(Lathe(P(s * 1.8, -0.1, 1.1), _axis(R @ np.array([s, 0, 0.0])), [(0.62, -0.4), (0.62, 0.3), (0.48, 0.42), (0.24, 0.42), (0.24, 0.56)]), k=0.0)
    f.add(Cone(P(0, -2.0, 2.8), P(0, -2.3, 1.55), 0.24, 0.34), k=0.05)  # nasal
    f.add(Box(P(0, -1.72, 0.45), (1.0, 0.62, 0.5), 0.12, R), k=0.0)  # jaw block
    f.sub(Box(P(0, -2.36, 0.72), (0.82, 0.2, 0.2), 0.0, R), k=0.0)
    for i in range(4):
        f.add(Box(P(-0.6 + 0.4 * i, -2.12, 0.72), (0.14, 0.18, 0.22), 0.04, R), k=0.0)  # teeth, proud of the slot's floor
    # breaths punched in the side of the helm
    for s in (-1, 1):
        for i in range(3):
            a = math.radians(s * (112 + 15 * i) - 90)
            f.sub(Cone(P(1.75 * math.cos(a), 1.75 * math.sin(a), 1.2), P(2.3 * math.cos(a), 2.3 * math.sin(a), 1.2), 0.13), k=0.0)
    if crest:
        Rc = R @ np.array([[0, 0, 1.0], [1, 0, 0], [0, 1, 0]])  # local x = +y (back), local y = up
        out = _arc(0.15, 2.9, 3.55, 122, 2, 26) + [(3.0, 2.2), (2.1, 2.6)] + _arc(0, 3.1, 1.7, 10, 118, 12)
        t = config.fdm_pick(0.42, 0.55)
        f.add(Plate(c, Rc, out, t), k=0.0)
        for i in range(17):  # bristle grooves
            a = math.radians(6 + 7.0 * i)
            d = np.array([math.cos(a), math.sin(a)])
            for s in (-1, 1):
                p = [P(s * (t + 0.05), 0.15 + d[0] * q, 2.9 + d[1] * q) for q in (2.45, 3.7)]
                f.sub(Cone(p[0], p[1], 0.12), k=0.0)
        f.add(Plate(c, Rc, _arc(0, 3.1, 2.12, 6, 120, 14) + _arc(0, 3.1, 1.4, 120, 6, 14), t + 0.2), k=0.0)  # crest holder


def _boot(f, an, Rb):
    """A laminated boot on a sole with a heel; `an` the ankle, 1.75 above the ground, local -y the toe."""
    P = lambda x, y, z: np.asarray(an) + Rb @ np.array([x, y, z], float)  # noqa: E731
    Rs = Rb @ np.array([[0, 0, 1.0], [1, 0, 0], [0, 1, 0]])
    f.add(Plate(P(0, 0, 0), Rs, [(1.05, -1.45), (1.05, -0.2), (0.7, 0.3), (-0.6, 0.3), (-1.1, -0.15), (-2.0, -0.55), (-2.7, -0.85), (-3.0, -1.2), (-3.0, -1.45)], 0.92), k=0.0)
    f.add(Ellipsoid(P(0, -1.9, -1.25), (1.16, 1.3, 0.72), Rb), k=0.12)
    f.sub(Box(P(0, -1.0, -2.55), (3, 4, 0.8), 0.0, Rb), k=0.0)  # flat underside
    for y, z in ((-0.95, -0.02), (-1.55, -0.3), (-2.15, -0.52)):
        q = [P(-1.3, y - 0.1, z - 1.0), P(-0.8, y, z - 0.05), P(0, y, z + 0.08), P(0.8, y, z - 0.05), P(1.3, y - 0.1, z - 1.0)]
        f.sub(Tube(q, [0.12] * 5), k=0.0)  # lame edges
    sole = [(-0.95, 1.25), (0.95, 1.25), (1.0, -0.4)] + [(1.22 * math.cos(t), -1.9 - 1.4 * math.sin(t)) for t in np.linspace(0, math.pi, 12)] + [(-1.0, -0.4)]
    f.add(Plate(P(0, 0, -1.55), Rb, sole, config.fdm_pick(0.22, 0.3)), k=0.0)
    f.add(Box(P(0, 0.65, -1.5), (0.9, 0.6, 0.3), 0.05, Rb), k=0.0)  # heel


def _leg(f, hip, kn, an, Rb):
    hip, kn, an = (np.asarray(p, float) for p in (hip, kn, an))
    _limb(f, hip, kn, [(0.7, 0.0), (0.7, 0.16), (1.18, 0.2), (1.24, 0.28), (1.24, 0.34), (1.12, 0.38), (1.02, 0.66), (1.14, 0.7), (1.14, 0.8), (0.7, 0.86), (0.7, 1.0)])
    _hinge(f, kn, (1, 0, 0), 0.98, 1.12)
    # knee cop: a dome over the front of the hinge
    d1, d2 = (kn - hip) / np.linalg.norm(kn - hip), (kn - an) / np.linalg.norm(kn - an)
    out = (d1 + d2) / np.linalg.norm(d1 + d2)
    if out[1] > 0:
        out = -out
    f.add(Lathe(kn, _axis(out, (1, 0, 0)), [(0.92, 0.35), (1.0, 0.75), (0.84, 1.1), (0.42, 1.36), (0.2, 1.4)]), k=0.0)
    f.add(Sphere(kn + out * 1.38, 0.3), k=0.03)
    # greave: a turned shin that flares to the knee, and a piston behind it
    _limb(f, kn, an, [(0.66, 0.0), (0.66, 0.18), (1.22, 0.2), (1.3, 0.26), (1.18, 0.33), (1.12, 0.5), (0.86, 0.8), (1.02, 0.84), (1.02, 0.93), (0.7, 0.96), (0.7, 1.0)])
    w = (an - kn) / np.linalg.norm(an - kn)
    back = np.array([0, 1.0, 0]) - w * w[1]
    back /= np.linalg.norm(back)
    a, b = kn + w * 1.2 + back * 1.35, an - w * 0.1 + back * 0.95
    f.add(Cone(a, b, config.r_feature(0.3)), k=0.0)
    _limb(f, a - w * 0.2, a + (b - a) * 0.55, [(0.44, 0.0), (0.52, 0.06), (0.52, 0.16), (0.44, 0.2), (0.44, 0.82), (0.52, 0.86), (0.52, 1.0)])
    _hinge(f, an, Rb @ np.array([1.0, 0, 0]), 0.78, 1.0)
    _boot(f, an, Rb)


def _arm(f, sh, el, wr, pin):
    _limb(f, sh, el, [(0.6, 0.0), (0.6, 0.3), (0.92, 0.36), (0.98, 0.42), (0.98, 0.5), (0.86, 0.54), (0.82, 0.76), (0.58, 0.8), (0.58, 1.0)])
    _hinge(f, el, pin, 0.82, 0.9)
    _limb(f, el, wr, [(0.55, 0.0), (0.55, 0.2), (0.74, 0.24), (0.8, 0.5), (0.92, 0.72), (1.1, 0.84), (1.1, 0.92), (0.6, 0.94), (0.6, 1.05)])


def _pauldron(f, sh, s):
    ax = np.array([s * 0.62, 0.0, 0.78])
    R = _axis(ax, (0, 1, 0))
    c = np.asarray(sh, float)
    f.add(Sphere(c, 1.05), k=0.0)
    f.add(Lathe(c, R, [(1.3, -0.75), (1.86, -0.75), (1.94, -0.6), (1.78, 0.0), (1.55, 0.0), (1.66, 0.05), (1.62, 0.2), (1.4, 0.62), (1.24, 0.62), (1.3, 0.68), (1.24, 0.85), (0.8, 1.2), (0.3, 1.32)]), k=0.0)
    f.add(Lathe(c, R, [(0.46, 1.0), (0.46, 1.42), (0.3, 1.56)]), k=0.0)
    _rivets(f, c, R, 1.86, 12, -0.42)


def _hand(f, wr, fd, pal, side, grip=None):
    """A palm block, three jointed fingers and a thumb. fd: along the forearm; pal: out of the palm; side: to the
    thumb. With `grip` (a point and an axis) the fingers wrap the shaft."""
    fd, pal, side = (np.asarray(v, float) / np.linalg.norm(v) for v in (fd, pal, side))
    rr = config.r_feature(0.3)
    if grip is not None:
        g, ax = np.asarray(grip[0], float), np.asarray(grip[1], float)
        b = fd - ax * float(fd @ ax)  # from the wrist to the shaft
        b /= np.linalg.norm(b)
        o = np.cross(ax, b)
        f.add(Box(g - b * 0.78, (0.8, 0.45, 1.05), 0.14, np.stack([o, b, ax], 1)), k=0.0)
        for i in range(3):
            q = g + ax * (0.72 - 0.72 * i)
            pts = [q + o * (0.82 * math.cos(t)) + b * (0.82 * math.sin(t)) for t in np.radians([-40, 5, 50, 95, 140, 175])]
            f.add(Tube(pts, [rr] * 6), k=0.0)
            for j in (1, 3):
                f.add(Sphere(pts[j], rr + 0.09), k=0.0)
        t0 = g - o * 0.8 - b * 0.6 + ax * 0.5
        f.add(Tube([t0, g - o * 0.86 + ax * 0.95, g - o * 0.3 + b * 0.7 + ax * 1.3], [rr + 0.05, rr, rr]), k=0.0)
        return
    M = np.stack([side, pal, fd], 1)
    f.add(Box(wr + fd * 0.55, (0.85, 0.42, 0.62), 0.14, M), k=0.0)
    for i in range(3):
        k0 = wr + fd * 1.15 + side * (0.62 - 0.62 * i)
        k1 = k0 + fd * 0.8 + pal * 0.25
        k2 = k1 + fd * 0.45 + pal * 0.65
        f.add(Tube([k0, k1, k2], [rr, rr, rr]), k=0.0)
        f.add(Sphere(k0, rr + 0.09), k=0.0)
        f.add(Sphere(k1, rr + 0.07), k=0.0)
    t0 = wr + fd * 0.35 + side * 0.85
    f.add(Tube([t0, t0 + fd * 0.6 + side * 0.45 + pal * 0.3, t0 + fd * 1.2 + side * 0.3 + pal * 0.75], [rr + 0.05, rr, rr]), k=0.0)


def _torso(f, c):
    """The cuirass, gear window, gauge, fauld, hips, ratchet and key. c: the axis at the floor."""
    I = np.eye(3)
    ov = (1.0, 0.88)
    P = lambda x, y, z: np.asarray(c) + np.array([x, y, z], float)  # noqa: E731
    chest = _smooth([(2.38, 13.5), (2.55, 14.1), (2.95, 15.0), (3.22, 16.0), (3.34, 17.0), (3.3, 17.94)])
    yoke = _smooth([(3.24, 18.48), (3.12, 18.85), (2.75, 19.35), (2.2, 19.75), (1.9, 19.88)])
    f.add(Lathe(c, I, [(2.3, 12.9), (2.62, 13.0), (2.62, 13.35), (2.38, 13.5)] + chest + [(3.42, 17.95), (3.4, 18.45)] + yoke + [(1.75, 19.92), (1.75, 20.35), (1.5, 20.45), (1.0, 20.45)], ov), k=0.0)
    _rivets(f, c, I, 3.42, 20, 18.2, ov, a0=math.pi / 20)
    _rivets(f, c, I, 2.62, 16, 13.18, ov, skip=lambda a: 235 < a < 305)
    for s in (-1, 1):  # side seams
        f.sub(Tube([P(s * math.sin(math.radians(68)) * r, -math.cos(math.radians(68)) * r * 0.88, z) for r, z in ((2.4, 13.7), (2.95, 15.0), (3.22, 16.0), (3.36, 17.0), (3.34, 17.8))], [0.12] * 5), k=0.0)
    f.add(Lathe(P(0, 0, 0), I, [(1.0, 20.2), (1.0, 20.5), (1.3, 20.65), (1.0, 20.8), (1.3, 20.95), (1.0, 21.1), (1.0, 21.6)]), k=0.0)  # neck bellows
    # gear window: bezel, bolts, a well cut through it and the train on its floor
    w = P(0, -2.72, 16.1)
    Rw = rot_matrix(90 - 8, 0, 0)
    deep = config.fdm_pick(0.6, 0.4)
    f.add(Lathe(w, Rw, [(2.45, -1.0), (2.3, 0.3), (2.14, 0.46), (1.0, 0.46)]), k=0.0)
    f.sub(Lathe(w, Rw, [(1.62, -deep), (1.62, 0.0), (1.74, 1.0)]), k=0.0)
    for i in range(8):  # bezel bolts
        a = math.pi * (i + 0.5) / 4
        f.add(Sphere(w + Rw @ np.array([1.95 * math.cos(a), 1.95 * math.sin(a), 0.33]), config.fdm_pick(0.31, 0.36)), k=0.0)
    # the wheels are solid down to the floor of the well: a big one, its pinion, and a small one behind their mesh
    for x, y, r, n, ph, top in ((-0.4, 0.34, 1.12, 9, 0.0, 0.0), (0.82, -0.7, 0.74, 6, 0.3, 0.0), (-0.6, -1.14, 0.48, 5, 0.2, -0.25))[:config.fdm_pick(3, 2)]:
        _gear(f, w + Rw @ np.array([x, y, top - 0.5]), Rw, r, n, 0.5, ph, hub=0.36 if r > 0.6 else 0.22)
    # belt-buckle gauge
    g = P(0, -2.25, 13.15)
    f.add(Lathe(g, rot_matrix(90, 0, 0), [(0.86, -0.5), (0.9, 0.34), (0.78, 0.46), (0.68, 0.46), (0.54, 0.28)]), k=0.0)
    f.add(Cone(g + np.array([-0.12, -0.24, -0.12]), g + np.array([0.3, -0.24, 0.3]), 0.13), k=0.0)  # needle
    # fauld of two lames, pelvis block, hip drums
    f.add(Lathe(c, I, [(2.0, 11.6), (2.86, 11.72), (2.94, 11.85), (2.72, 12.38), (2.55, 12.38), (2.78, 12.42), (2.76, 12.55), (2.5, 13.0)], ov), k=0.0)
    f.add(Box(P(0, 0, 11.0), (1.15, 1.2, 1.1), 0.3), k=0.0)
    # vents under the ratchet
    for i in range(2):
        f.sub(Box(P(0, 2.45, 13.95 + 0.8 * i), (1.0, 0.6, 0.12), 0.0), k=0.0)
    # ratchet wheel, pawl, winding key turned part way round
    b = P(0, 2.7, 17.0)
    Rk = np.array([[-1.0, 0, 0], [0, 0, 1.0], [0, 1.0, 0]])  # local z = +y (out of the back)
    f.add(Lathe(b, Rk, [(1.95, -0.8), (1.95, 0.12), (1.8, 0.24), (0.5, 0.24)]), k=0.0)
    n, saw = 14, []
    for i in range(n):
        a = 2 * math.pi * i / n
        saw += [(1.3 * math.cos(a), 1.3 * math.sin(a)), (1.68 * math.cos(a + 0.05), 1.68 * math.sin(a + 0.05))]
    f.add(Plate(b + np.array([0, 0.45, 0]), Rk, saw, 0.3), k=0.0)
    f.add(Tube([b + np.array([1.75, 0.5, 1.35]), b + np.array([1.25, 0.5, 1.4]), b + np.array([0.75, 0.5, 1.42])], [0.42, 0.32, 0.26]), k=0.0)
    f.add(Lathe(b, Rk, [(0.8, 0.5), (0.8, 1.05), (0.62, 1.2), (0.5, 1.2), (0.5, 2.0), (0.72, 2.1), (0.72, 2.35), (0.5, 2.45), (0.5, 3.2)]), k=0.0)
    bow, hole = [], config.fdm_pick(0.7, 0.55)
    for s in (0, 1):
        bow += [(x if not s else -x, y if not s else -y) for x, y in [(0.55, -0.62)] + _arc(1.95, 0.0, 1.35, 215, 505, 22) + [(0.55, 0.62)]]
    Rb = Rk @ rot_matrix(0, 0, 28)
    f.add(Plate(b + np.array([0, 3.2, 0]), Rb, bow, config.fdm_pick(0.42, 0.55), [(1.98, 0, hole), (-1.98, 0, hole)]), k=0.0)
    f.add(Lathe(b + np.array([0, 3.2, 0]), Rk, [(0.62, -0.6), (0.62, 0.52), (0.4, 0.68)]), k=0.0)


def _halberd(f, g, ax, L0, L1):
    """g: the grip; ax: up the haft; the blade faces -x."""
    ax = np.asarray(ax, float) / np.linalg.norm(ax)
    r = config.r_haft(0.45)
    R = np.stack([np.array([1.0, 0, 0]) - ax * ax[0], np.zeros(3), ax], 1)
    R[:, 0] /= np.linalg.norm(R[:, 0])
    R[:, 1] = np.cross(ax, R[:, 0])
    top = g + ax * L1
    f.add(Lathe(g, R, [(0.3, -L0 - 0.55), (r + 0.16, -L0 + 0.1), (r + 0.16, -L0 + 0.9), (r, -L0 + 1.0), (r, L1 - 2.6), (r + 0.17, L1 - 2.5), (r + 0.17, L1 - 2.2), (r + 0.06, L1 - 2.1),
                       (r + 0.06, L1 + 1.0), (r + 0.2, L1 + 1.1), (r + 0.2, L1 + 1.35), (r, L1 + 1.45)]), k=0.0)
    # local x is away from the blade: blade on -x, fluke on +x, y up the haft
    Rp = np.stack([R[:, 0], ax, -R[:, 1]], 1)
    e, t = config.fdm_pick(0.29, 0.48), config.fdm_pick(0.44, 0.58)
    blade = [(0.2, 0.75), (-0.9, 0.62), (-1.7, 1.0), (-2.2, 1.75)] + _arc(-0.55, -0.1, 2.75, 134, 232, 14) + [(-1.55, -1.35), (-0.9, -0.85), (0.2, -0.85)]
    f.add(Plate(top, Rp, blade, t, [(-1.35, -0.08, 0.27)], bevel=0.28, edge=e), k=0.0)
    fluke = [(-0.2, 0.62), (0.8, 0.55), (1.6, 0.2), (2.25, -0.75), (1.5, -0.42), (0.85, -0.5), (-0.2, -0.75)]
    f.add(Plate(top, Rp, fluke, t + 0.05, bevel=0.35, edge=e), k=0.0)
    tip = config.fdm_pick(0.3, 0.42)
    f.add(Lathe(top + ax * 1.3, R, _smooth([(0.45, 0.0), (0.66, 0.9), (0.52, 2.0), (tip, 3.2)]) + [(tip * 0.6, 3.45)], (1.0, 0.85)), k=0.0)
    for s in (-1, 1):  # langets
        f.add(Box(top - ax * 2.9 + R[:, 1] * s * (r + 0.02), (0.22, 0.13, 1.5), 0.03, R), k=0.0)
        for q in (-3.9, -3.2):
            f.add(Sphere(top + ax * q + R[:, 1] * s * (r + 0.14), 0.16), k=0.0)


def build(seed=1885):
    D = META["diam"]
    _, H, R_top = base_dims(D)
    f = Field((-R_top, -R_top, -0.7), (R_top, R_top, 34.0), config.vox(0.08))
    c = np.array([0.0, 0.4, 0.0])
    # the trailing leg is planted flat; the leading boot stands on the fallen head
    for s in (-1, 1):
        f.add(Lathe((s * 1.1, 0.4, 11.15), _axis((s, 0, 0)), [(1.25, -0.3), (1.25, 0.2), (1.05, 0.3), (0.5, 0.3)]), k=0.0)
    _leg(f, (-1.95, 0.4, 11.0), (-2.15, -0.15, 6.5), (-2.3, 1.5, 1.95), rot_matrix(0, 0, -8))
    _leg(f, (1.95, 0.2, 11.1), (2.25, -4.0, 9.9), (2.4, -4.6, 5.65), rot_matrix(3, 0, 8))
    for s, y in ((-1, 0.4), (1, 0.3)):
        _hinge(f, np.array([s * 1.95, y, 11.05]), (1, 0, 0), 1.15, 1.1)
    _torso(f, c)
    # the head turns a little to its left
    _helm(f, c + np.array([0, -0.1, 21.05]), rot_matrix(0, 0, 14), True)
    # right arm: elbow back, the hand in front holding the halberd against the pauldron
    shr, elr = np.array([-4.15, 0.4, 18.5]), np.array([-5.4, 1.3, 14.4])
    grip, hax = np.array([-4.75, -3.2, 15.4]), np.array([0.0, 0.445, 0.896])
    fd = (grip - elr) / np.linalg.norm(grip - elr)
    wrr = grip - fd * 1.15
    _arm(f, shr, elr, wrr, (1, 0.25, 0.1))
    _pauldron(f, shr, -1)
    _halberd(f, grip, hax, 5.4, 12.2)
    _hand(f, wrr, fd, (1, 0, 0), (0, 0, 1), (grip, hax / np.linalg.norm(hax)))
    # left arm swings back
    shl, ell, wrl = np.array([4.15, 0.4, 18.5]), np.array([5.35, 2.0, 14.6]), np.array([6.0, 0.9, 11.1])
    _arm(f, shl, ell, wrl, (1, 0.1, 0.3))
    _pauldron(f, shl, 1)
    _hand(f, wrl, wrl - ell, (-0.9, -0.25, -0.1), (-0.25, -0.95, 0.1))
    # the fallen head: on its side under the boot, face to the front and a little up
    Rh = np.stack([(0, 0, 1.0), (0, 1.0, 0), (-1.0, 0, 0)], 1)  # local z -> -x, local x -> up
    Rh = rot_matrix(0, 0, 10) @ rot_matrix(-22, 0, 0) @ Rh
    n0 = np.array([4.6, -5.0, 1.98])
    _helm(f, n0, Rh, False)
    ax = -Rh[:, 2]
    u, v = Rh[:, 0], Rh[:, 1]
    f.add(Lathe(n0, _axis(ax), [(1.2, -0.3), (1.2, 0.35), (1.0, 0.5), (0.4, 0.5)]), k=0.0)
    T = np.linspace(0, 5 * math.pi, 50)  # neck spring, drooping to the floor
    rs = config.r_feature(0.3)
    sp = [n0 + ax * (0.3 + 0.2 * t) + (u * math.cos(t) + v * math.sin(t)) * 0.8 - np.array([0, 0, 0.045 * t]) for t in T]
    sp = [np.array([p[0], p[1], max(p[2], 0.2)]) for p in sp if np.hypot(p[0], p[1]) < R_top - 0.7]
    f.add(Tube(sp, [rs] * len(sp)), k=0.0)
    # workshop litter, bedded into the flags
    lay = lambda x, y, z=0.45: np.array([x, y, z])  # noqa: E731
    _gear(f, lay(-6.6, -5.4), rot_matrix(4, -5, 0), 2.2, 10, 0.48, 0.2, 5, hub=0.62)
    _gear(f, lay(-3.7, -8.2, 0.5), rot_matrix(-5, 6, 0), 1.3, 6, 0.48, 0.0, 0, hub=0.4)
    _gear(f, lay(6.2, 6.0, 0.8), rot_matrix(14, -12, 0), 1.9, 9, 0.48, 0.0, 4, hub=0.5)
    Rn = rot_matrix(0, 0, 20)
    f.add(Plate(lay(8.6, 2.6, 0.45), Rn, _arc(0, 0, 1.25, 0, 300, 6), 0.45, [(0, 0, 0.44)]), k=0.0)  # hex nut
    # open-ended spanner
    jaw = _arc(0, 0, 1.35, 48, 312, 20) + [(0.3, -0.52), (-0.35, -0.52), (-0.35, 0.52), (0.3, 0.52)]
    a, Rj = lay(-8.0, 4.0, 0.5), rot_matrix(0, 0, 222)
    f.add(Plate(a, Rj, jaw, 0.4), k=0.0)
    e = a + Rj @ np.array([-5.6, 0, 0])
    f.add(Box((a + e) / 2 + Rj @ np.array([-0.35, 0, 0]), (2.2, 0.44, 0.3), 0.08, Rj), k=0.0)
    f.add(Plate(e, Rj, _arc(0, 0, 1.12, 0, 345, 24), 0.4, [(0, 0, 0.42)]), k=0.0)
    # slotted screw
    s0, sd = np.array([1.5, 8.6, 0.5]), np.array([0.9, -0.42, 0.0])
    Rq = _axis(sd)
    f.add(Lathe(s0, Rq, [(0.72, -0.45), (0.72, 0.0), (0.36, 0.2)] + [(0.34 + 0.13 * (i % 2), 0.35 + 0.2 * i) for i in range(11)] + [(0.1, 2.9)]), k=0.0)
    f.sub(Box(s0 - Rq[:, 2] * 0.5, (0.8, 0.12, 0.2), 0.0, Rq), k=0.0)

    f.d -= config.fdm_pick(0.045, 0.13)  # the whole figure a little fuller
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, -0.6 - Zg).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    f.fill_voids()
    fig = f.to_manifold().translate((0, 0, H))
    base, _ = textured_base(D, "flagstone", seed=seed)
    m = base + fig
    parts = m.decompose()
    if len(parts) > 1:
        print("loose pieces:", [(round(p.volume(), 2), [round(x, 1) for x in p.bounding_box()]) for p in sorted(parts, key=lambda q: -q.volume())[1:]])
    return m


def measure_height(m):
    """Top of the helmet dome above the base top (crest and halberd excluded)."""
    return HELM_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/clockwork_soldier.py",
#  "items": [
#   {"id": "detail:clockwork_soldier", "name": "Clockwork Soldier", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/clockwork_soldier.jpg", "hp_note": "Construct", "engraved": "Construct",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "environment": ["laboratory"],
#     "features": ["gears", "hinge joints", "rivets", "winding key"],
#     "gear": ["gears", "winding key"],
#     "pose": ["marching, halberd shouldered"],
#     "race": ["clockwork"],
#     "role": ["guardian"],
#     "weapons": ["halberd"]}}
#  ]}
# ///

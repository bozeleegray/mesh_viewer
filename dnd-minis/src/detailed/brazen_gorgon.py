"""Brazen Gorgon, Large, 50 mm base: a hollow bull of brass, a walking furnace built by the followers of Moloch,
charging with its ribs thrown open and a victim caught in the fire inside.

Body: no flesh anywhere. The forequarters and the haunches are two shells of overlapping brass lames (`Lame`, a short
elliptical drum with a rolled edge), joined only by a spine beam above and a fire trough below. Between them stands
the cage: the ribs on the right are shut, with the fire showing between the bars; the ribs on the left have swung up
on their hinges like a jaw. The legs are plated columns turning on bolted hinge discs.

Head: a bull mask of plate with hollow slanted eyes, a ring in the nose, fire in the open mouth, a flame sigil on
the brow and long banded horns. Two flues on the hump burn off the smoke.

Victim: a human who has got head, shoulders and one arm out over the trough, one hand clutching at the air and
the other braced on the rim. Sword and shield lie on the floor where they fell.

Base (flagstone): the floor of a temple, with burning hoofprints, a skull and broken stone.

No SRD stat block, so the name only is engraved. Size (Large), type (construct) and the opening ribs come from online
listings of the 2024 stat block.

Conventions: millimetres, Z up, the gorgon faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Local, Noise3, Prim, Sphere, frame, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus

META = {"name": "Brazen Gorgon", "diam": 50.0, "size": "L", "height": 35.5, "color": (176, 134, 66)}
TAGS = {"category": "monster", "race": "gorgon", "creature_type": "construct", "role": "brute",
        "weapons": ["gore", "hooves", "burning rib cage"], "gear": ["trapped victim", "fallen sword", "fallen shield"],
        "armor": "plate",
        "features": ["hollow brass body", "open ribs", "inner fire", "horns", "nose ring", "cloven hooves", "flues"],
        "pose": "charging, ribs open on a trapped victim"}
TOP = None


class Lame(Prim):
    """Elliptical drum from a to b: radii ra = (across, up) at a, rb at b; `up` fixes the second axis; edge rounding r."""

    def __init__(self, a, b, ra, rb=None, up=(0, 0, 1), r=0.2):
        self.a, self.b = np.asarray(a, float), np.asarray(b, float)
        self.ra = np.broadcast_to(np.asarray(ra, float), 2)
        self.rb = self.ra if rb is None else np.broadcast_to(np.asarray(rb, float), 2)
        self.u, self.v, self.w = frame(self.b - self.a, up)
        self.L, self.r = float(np.linalg.norm(self.b - self.a)), r

    def bbox(self):
        m = np.maximum(self.ra, self.rb)
        e = np.abs(self.u) * m[0] + np.abs(self.v) * m[1]
        return np.minimum(self.a, self.b) - e, np.maximum(self.a, self.b) + e

    def __call__(self, X, Y, Z):
        p = (X - self.a[0], Y - self.a[1], Z - self.a[2])
        x, y, t = (p[0] * k[0] + p[1] * k[1] + p[2] * k[2] for k in (self.u, self.v, self.w))
        s = np.clip(t / self.L, 0, 1)
        rx = self.ra[0] + (self.rb[0] - self.ra[0]) * s
        ry = self.ra[1] + (self.rb[1] - self.ra[1]) * s
        k0 = np.sqrt((x / rx) ** 2 + (y / ry) ** 2)
        k1 = np.sqrt((x / rx ** 2) ** 2 + (y / ry ** 2) ** 2) + 1e-6
        side = np.where(k0 < 1e-3, -np.minimum(rx, ry), k0 * (k0 - 1) / k1) + self.r
        cap = np.abs(t - self.L / 2) - self.L / 2 + self.r
        return np.sqrt(np.maximum(side, 0) ** 2 + np.maximum(cap, 0) ** 2) + np.minimum(np.maximum(side, cap), 0) - self.r


def curve(P, n=14):
    """Points on the Bezier curve with control points P."""
    P = np.asarray(P, float)
    m = len(P) - 1
    return np.array([sum(math.comb(m, i) * (1 - t) ** (m - i) * t ** i * P[i] for i in range(m + 1))
                     for t in np.linspace(0, 1, n)])


def tube(f, pts, r0, r1, k=0.0, op="add"):
    rs = np.linspace(r0, r1, len(pts))
    for i in range(len(pts) - 1):
        f.apply(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), op, k if i == 0 else 0.05)


def flame(f, p, h, r, lean, rng, k=0.3):
    """One tongue of fire: a fat root drawn up into an S-bent point."""
    p, lean = np.asarray(p, float), np.asarray(lean, float)
    side = _n(np.array([rng.normal(), rng.normal(), 0.0])) * 0.22 * h
    pts = curve([p, p + np.array([0, 0, 0.4 * h]) + side, p + np.array([0, 0, 0.7 * h]) + lean * 0.5 - side,
                 p + np.array([0, 0, h]) + lean], 9)
    rs = r * np.array([0.85, 1.0, 0.98, 0.88, 0.74, 0.6, 0.45, 0.3, 0.0])
    tip = _tip(config.fdm_pick(0.28, 0.45))
    for i in range(8):
        f.add(Cone(pts[i], pts[i + 1], max(rs[i], tip), max(rs[i + 1], tip)), k=k if i == 0 else 0.15)


def fire(f, p, h, r, lean, rng, k=0.3):
    """A clump of fire: one tall tongue with two shorter ones licking off its root at different heights."""
    p = np.asarray(p, float)
    flame(f, p, h, r, lean, rng, k)
    a0 = rng.uniform(0, 2 * math.pi)
    for a, q in ((a0, 0.68), (a0 + rng.uniform(1.9, 2.9), 0.48)):
        o = np.array([math.cos(a), math.sin(a), 0.0])
        flame(f, p + o * r * 0.75, h * q, r * 0.75, np.asarray(lean, float) * q + o * r * 0.7, rng, k=0.45)


def build(seed=1108):
    D = META["diam"]
    _R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    rf, pick = config.r_feature, config.fdm_pick
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 37.0), config.vox(0.145))
    rivet = lambda p, r=0.34: f.add(Sphere(p, rf(r)), k=0.05)  # noqa: E731

    # ---- body shells: lames overlapping toward the tail, each wider at its rear lip
    def shell(keys, n, flare=0.5, riv=9):
        """keys: rows (y, centre z, half width, half height)."""
        K = np.asarray(keys, float)
        ys = np.linspace(K[0, 0], K[-1, 0], n + 1)
        at = lambda y: [float(np.interp(y, K[:, 0], K[:, j])) for j in (1, 2, 3)]  # noqa: E731
        for y0, y1 in zip(ys[:-1], ys[1:]):
            (z0, w0, h0), (z1, w1, h1) = at(y0), at(y1)
            f.add(Lame(V(0, y0 - 0.3, z0), V(0, y1 + 0.35, z1), (w0 - 0.05, h0 - 0.05), (w1 + flare, h1 + flare), r=0.25))
            for a in np.radians(np.linspace(-115, 115, riv)):
                q = 0.62
                z, w, h = ((1 - q) * s + q * e for s, e in zip((z0, w0, h0), (z1, w1, h1)))
                rivet(V((w + flare * q) * math.sin(a), y0 + (y1 - y0) * q, z + (h + flare * q) * math.cos(a)))

    shell([(-12.0, 21.0, 4.3, 5.0), (-9.5, 20.8, 5.9, 6.8), (-6.5, 20.3, 6.8, 7.7), (-3.4, 19.6, 6.9, 7.5)], 4)
    shell([(7.4, 19.0, 6.7, 6.8), (10.0, 19.0, 6.6, 6.7), (13.0, 18.8, 5.6, 6.0), (15.6, 18.6, 3.7, 4.5)], 4)
    f.add(Ellipsoid(V(0, 15.0, 18.6), (3.8, 2.6, 4.6)), k=0.15)  # domed rump plate
    for y, z, w, h in ((-3.2, 19.6, 7.4, 8.0), (7.2, 19.0, 7.2, 7.4)):  # the hoops framing the cage
        f.add(Lame(V(0, y - 0.75, z), V(0, y + 0.75, z), (w, h), r=0.35))
        for a in np.linspace(0, 2 * math.pi, 16, endpoint=False):
            for s in (-1, 1):
                rivet(V((w - 0.9) * math.sin(a), y + s * 0.72, z + (h - 0.9) * math.cos(a)))
    # spine beam and its hinge knuckles
    f.add(Box(V(0, 2.0, 26.0), (1.5, 6.5, 1.0), 0.3), k=0.1)
    for y in np.linspace(-10.5, 13.0, 11):  # ridge of keeled plates from the withers to the rump
        z = float(np.interp(y, (-11, -6.5, -3, 7, 13.5), (26.2, 28.0, 27.3, 26.4, 24.6)))
        f.add(Box(V(0, y, z), (pick(0.6, 0.75), 1.05, 1.5), 0.3, rot_matrix(-24, 0, 0)), k=0.15)
    # fire trough under the cage: a half drum, hollowed, with a rolled rim
    f.add(Lame(V(0, -3.6, 17.5), V(0, 7.6, 17.0), (6.5, 6.2), r=0.2))
    f.sub(Box(V(0, 2.0, 21.9), (9.0, 4.55, 7.0), 0.3))
    f.sub(Lame(V(0, -2.4, 17.6), V(0, 6.4, 17.1), (5.1, 4.8), r=0.6))
    f.add(Box(V(0, 2.0, 26.0), (1.5, 6.5, 1.0), 0.3), k=0.05)  # the beam again, past the cut
    for s in (-1, 1):
        f.add(Cone(V(s * 6.0, -3.0, 15.2), V(s * 6.0, 7.0, 15.2), 0.85), k=0.15)
    for y in (-1.6, 2.0, 5.6):  # straps round the trough
        for a in np.radians(np.arange(100, 261, 8)):
            f.add(Box(V(6.5 * math.sin(a), y, 17.2 + 6.2 * math.cos(a)), (0.75, 0.55, 0.35), 0.15,
                      rot_matrix(0, math.degrees(a), 0)), k=0.05)
    # ---- ribs
    rr = pick(0.72, 0.8)
    for i, y in enumerate((-1.3, 0.9, 3.1, 5.3)):
        for s in (-1, 1):  # hinge barrels
            f.add(Lame(V(s * 1.9, y - 0.8, 26.3), V(s * 1.9, y + 0.8, 26.3), 1.05, r=0.2), k=0.08)
        a = curve([V(-1.9, y, 26.3), V(-7.6, y, 27.2), V(-9.0, y, 19.5), V(-6.1, y, 15.0)], 16)  # right: shut
        tube(f, a, rr, rr)
        fan = (i - 1.5) * 0.55  # left: swung up and out, spreading like fingers
        tip = 0.8 * (1.5 - abs(i - 1.5))
        b = curve([V(1.9, y, 26.3), V(5.0, y + 0.3 * fan, 33.0), V(12.5 + tip, y + fan, 33.5), V(13.6 + tip, y + 1.5 * fan, 25.6)], 18)
        tube(f, b[:12], rr, rr)
        tube(f, b[11:], rr, _tip(pick(0.3, 0.45)))
        for q in (b[5], b[9]):  # collars
            f.add(Sphere(q, rr + 0.27), k=0.1)
        for q in (a[5], a[10]):
            f.add(Sphere(q, rr + 0.27), k=0.1)

    # ---- the fire in the trough
    n2 = Noise3(1.3, seed + 3)
    f.add(Displace(Ellipsoid(V(0, 2.0, 14.0), (5.6, 5.0, 1.9)), lambda X, Y, Z: 0.45 * n2(X, Y, Z), 0.5), k=0.3)
    for x, y, h, r, lx in ((-3.9, -1.0, 8.0, 1.25, -0.6), (-4.3, 2.0, 9.5, 1.4, -0.4), (-3.9, 5.0, 8.2, 1.3, -0.8),
                           (-1.6, 0.0, 10.5, 1.4, 0.2), (-1.4, 4.2, 10.0, 1.5, -0.3), (2.0, 5.3, 8.5, 1.3, 1.2),
                           (4.4, 5.2, 5.6, 1.1, 1.4), (4.6, -1.6, 4.8, 1.0, 1.4), (1.5, -1.5, 7.0, 1.2, 0.3)):
        fire(f, V(x, y, 13.6), h, r, (lx, 0.9, 0), rng)

    # ---- neck and head
    neck = curve([V(0, -10.5, 21.6), V(0, -13.0, 21.8), V(0, -15.0, 19.6)], 5)
    for i in range(4):
        r0, r1 = 4.5 - 0.42 * i, 4.35 - 0.42 * i
        d = _n(neck[i + 1] - neck[i])
        f.add(Lame(neck[i] - d * 0.5, neck[i + 1] + d * 0.3, (r0 - 0.25, r0 + 0.3), (r1 + 0.25, r1 + 0.75), r=0.25))
    hd = Local(V(0.0, -16.0, 19.3), rot_matrix(24, 0, 0) @ rot_matrix(0, 6, 8), 0.98)
    A = lambda prim, k=0.0: f.add(prim, k)  # noqa: E731
    A(hd.ell((0, 0, 0), (3.1, 3.0, 2.9)), 0.3)
    A(hd.cone((0, -1.0, 0.0), (0, -5.3, -0.8), 2.45, 1.85), 0.5)
    A(hd.ell((0, -5.7, -0.9), (2.2, 1.5, 1.65)), 0.35)  # muzzle
    f.sub(hd.box((0, -4.8, -2.7), (3.2, 3.2, 0.75), 0.2, rot_matrix(12, 0, 0)))  # the mouth
    A(hd.cone((0, 0.2, -2.6), (0, -5.0, -4.7), 1.85, 1.35), 0.2)  # jaw
    A(hd.cone((0, -1.0, -2.0), (0, -3.6, -3.0), 1.5, 0.9), 0.3)  # fire in the mouth
    for s in (-1, 1):
        A(hd.cone((s * 0.7, -3.4, -3.0), (s * 0.95, -6.4, -3.1), 0.75, rf(0.35)), 0.3)
        A(hd.cone((s * 2.45, 0.3, -1.6), (s * 1.6, -2.6, -3.3), 0.75, 0.6), 0.2)  # jaw strut
        A(hd.ell((s * 2.65, 0.4, -1.5), (0.6, 1.25, 1.25)), 0.05)  # jaw hinge disc
        A(hd.sphere((s * 3.2, 0.4, -1.5), rf(0.45)), 0.05)
        f.sub(hd.ell((s * 2.15, -2.9, 0.3), (0.95, 1.25, 0.75), rot_matrix(24, 0, s * 14)), 0.1)  # hollow slanted eye
        A(hd.sphere((s * 1.6, -2.95, 0.25), rf(0.48)), 0.05)  # ember in it
        A(hd.box((s * 1.7, -2.3, 1.75), (0.9, 1.35, pick(0.34, 0.5)), 0.3, rot_matrix(20, s * 24, s * 20)), 0.1)  # brow plate
        f.sub(hd.ell((s * 1.15, -6.95, -0.6), (0.55, 0.75, 0.5)), 0.12)  # nostril
        for j in range(3):  # cheek rivets
            q = hd.p((s * 0.2, -3.9 - 0.9 * j, -0.9))
            p = f.surface_point(q, hd.R @ np.array([s, 0, 0.0]), t_max=4.0)
            if p is not None:
                rivet(p, 0.3)
        A(hd.cone((s * 2.6, 0.8, 0.6), (s * 5.0, 1.8, -0.5), 0.85, rf(0.4)), 0.2)  # ear
        # horns: out, then hard forward and up
        hp = np.array([hd.p(q) for q in curve([(s * 2.0, 0.3, 1.7), (s * 7.6, 1.6, 0.8), (s * 10.0, -2.6, 3.8), (s * 6.2, 0.2, 9.6)], 20)])
        rs = np.interp(np.linspace(0, 1, 20), (0, 0.5, 1), (1.6, 1.15, _tip(pick(0.32, 0.48))))
        for i in range(19):
            f.add(Cone(hp[i], hp[i + 1], rs[i], rs[i + 1]), k=0.2 if i == 0 else 0.03)
        for i in (3, 6, 9):  # bands
            f.add(Lame(hp[i] - _n(hp[i + 1] - hp[i]) * 0.4, hp[i] + _n(hp[i + 1] - hp[i]) * 0.4, rs[i] + 0.32, r=0.15))
    # flame sigil on the forehead: a tall tongue between two short ones
    for x, z0, l in ((0, 0, 2.5), (-0.95, 0, 1.4), (0.95, 0, 1.4)):
        q0, q1 = hd.p((x * 0.5, -2.9, 2.0)), hd.p((x * 1.5, -2.9 + l, 2.85))
        A(Cone(q0, q1, rf(0.5), rf(0.3)), 0.12)
    A(Torus(hd.p((0, -7.35, -2.0)), hd.R @ _n((0, -0.75, 0.5)), 1.25, pick(0.38, 0.52)), 0.08)  # nose ring

    # ---- flues on the hump
    for s in (-1, 1):
        a, b = V(s * 3.3, -6.6, 25.5), V(s * 4.6, -4.6, 31.0)
        d = _n(b - a)
        f.add(Lame(a, b, 1.25, 1.15, r=0.15), k=0.2)
        f.add(Lame(b - d * 0.9, b, 1.6, r=0.2))
        f.add(Lame(a + d * 1.9, a + d * 2.6, 1.55, r=0.2))
        f.sub(Lame(b - d * 0.9, b + d * 0.5, 0.95, r=0.1))
        fire(f, b - d * 1.0, 5.2, 0.95, (s * 0.5, 2.8, 0), rng, k=0.1)

    # ---- legs: plated columns on hinge discs
    def disc(p, r, s, w=1.3):
        f.add(Lame(p - np.array([w, 0, 0]), p + np.array([w, 0, 0]), r, r=0.3))
        f.add(Lame(p, p + np.array([s * (w + 0.35), 0, 0]), r * 0.62, r=0.2))
        f.add(Sphere(p + np.array([s * (w + 0.25), 0, 0]), rf(r * 0.3)), k=0.05)

    def segment(a, b, r0, r1, n, up=(0, -1, 0)):
        """n lames from a to b, each flaring at its lower lip."""
        P = np.linspace(a, b, n + 1)
        r = np.linspace(r0, r1, n + 1)
        d = _n(b - a)
        for i in range(n):
            f.add(Lame(P[i] - d * 0.25, P[i + 1] + d * 0.25, (r[i] - 0.1, r[i] * 1.15 - 0.1),
                       (r[i + 1] + 0.32, r[i + 1] * 1.15 + 0.32), up=up, r=0.22))

    def hoof(c, down, fwd):
        """Cloven hoof below the fetlock c."""
        down = _n(down)
        fwd = _n(np.asarray(fwd, float) - down * float(np.dot(fwd, down)))
        sd = np.cross(down, fwd)
        f.add(Lame(c - down * 0.6, c + down * 0.5, 1.85, r=0.25))
        f.add(Lame(c + down * 0.2, c + down * 3.0 + fwd * 0.5, (1.55, 1.75), (2.2, 2.6), up=fwd, r=0.3), k=0.1)
        f.sub(Box(c + down * 2.0 + fwd * 2.7, (pick(0.3, 0.38), 1.7, 2.4), 0.1, np.stack([sd, fwd, np.cross(sd, fwd)], 1)), k=0.1)

    z3 = 3.0  # fetlock height of a hoof standing flat
    fwd = np.array([0, -1.0, 0])
    legs = [  # side, shoulder / hip, (stifle), knee / hock, fetlock, hoof direction
        (-1, [V(-6.0, -7.4, 18.5), V(-6.5, -9.6, 10.6), V(-6.5, -8.8, z3)], (0, 0, -1)),
        (1, [V(6.0, -7.4, 18.5), V(6.5, -13.2, 13.2), V(6.5, -11.3, 7.2)], (0, 0.72, -0.7)),
        (-1, [V(-5.6, 11.2, 18.6), V(-6.4, 9.0, 12.2), V(-6.2, 15.4, 8.6), V(-6.2, 14.4, z3)], (0, 0, -1)),
        (1, [V(5.6, 11.2, 18.6), V(6.4, 7.4, 12.4), V(6.2, 12.6, 8.0), V(6.2, 10.6, z3)], (0, 0, -1))]
    for s, J, dn in legs:
        f.add(Ellipsoid(J[0], (2.6, 3.8, 4.6), rot_matrix(12, 0, 0)), k=0.25)  # shoulder / haunch plate
        f.add(Ellipsoid(J[0] + np.array([s * 0.7, 0, 0.6]), (2.5, 2.8, 3.4), rot_matrix(12, 0, 0)), k=0.0)
        for a in np.linspace(0, 2 * math.pi, 10, endpoint=False):
            q = J[0] + np.array([0, 3.25 * math.cos(a), 0.4 + 4.0 * math.sin(a)])
            p = f.surface_point(q - np.array([s * 1.0, 0, 0]), (s, 0, 0), t_max=6.0)
            if p is not None:
                rivet(p)
        rads = [2.7, 2.0, 1.45] if len(J) == 3 else [2.9, 2.2, 1.6, 1.4]
        for i in range(len(J) - 1):
            segment(J[i], J[i + 1], rads[i], rads[i + 1], 3 if i == 0 or len(J) == 3 else 2)
        for i in range(1, len(J) - 1):
            disc(J[i], rads[i] + 0.45, s, 1.75)
        hoof(J[-1], np.asarray(dn, float), fwd)
        if dn[1] == 0:  # burning hoofprints
            c = J[-1]
            for a in np.radians((35, 95, 160, 215)):  # trailing behind the hoof
                q = np.array([c[0] + 2.5 * math.cos(a), c[1] + 2.6 * math.sin(a), H + 0.1])
                fire(f, q, rng.uniform(2.6, 4.4), 0.8, (0.0, 1.5, 0), rng, k=0.5)

    # ---- tail: a chain of brass drums ending in a flame-shaped blade
    tl = curve([V(0, 15.0, 20.5), V(0.5, 20.5, 23.0), V(7.5, 21.0, 21.5), V(10.6, 17.6, 15.0)], 10)
    for i in range(9):
        r = 1.35 - 0.055 * i
        d = _n(tl[i + 1] - tl[i])
        f.add(Lame(tl[i] - d * 0.35, tl[i + 1] + d * 0.3, r - 0.2, r + 0.15, r=0.2))
    e = _n(tl[-1] - tl[-2])
    for off, l in ((0.0, 4.4), (0.9, 3.0), (-0.9, 3.0)):
        o = np.array([-0.3, 1.0, 0.0]) * off
        f.add(Cone(tl[-1], tl[-1] + e * l * 0.45 + o * 1.3, 0.8, 0.85), k=0.2)
        f.add(Cone(tl[-1] + e * l * 0.45 + o * 1.3, tl[-1] + e * l + o * 0.9, 0.85, _tip(pick(0.3, 0.45))), k=0.1)

    # ---- the victim, half out over the rim
    pel, chest, hc = V(2.2, 1.6, 15.6), V(6.6, 1.2, 19.2), V(9.5, 0.7, 22.1)
    ax = _n(chest - pel)
    M = np.stack([np.cross((0, 1.0, 0), ax), (0, 1.0, 0), ax], 1)
    f.add(Cone(pel, chest - ax * 1.2, 1.9, 1.7), k=0.3)
    f.add(Ellipsoid(chest - ax * 0.4, (1.55, 2.6, 2.5), M), k=0.6)
    for s in (-1, 1):  # thighs vanish into the coals
        f.add(Cone(pel + np.array([0, s * 1.0, 0]), V(-0.6, 1.6 + s * 1.7, 14.2), 1.25, 1.0), k=0.3)
    for t in (-1.6, -0.6, 0.4):  # folds of the shirt
        f.sub(Torus(chest + ax * (t - 1.6), _n(ax + np.array([0, 0.25 * t, 0])), 2.0, 0.16), k=0.1)
    f.add(Cone(chest + ax * 1.4, hc - ax * 0.8, 0.95, 0.85), k=0.3)
    hR = rot_matrix(0, 0, 78) @ rot_matrix(-14, 0, 0)  # face toward +x, thrown back
    h = Local(hc + np.array([0.3, 0, 0.4]), hR, 1.0)
    A(h.ell((0, 0.15, 0.35), (1.42, 1.65, 1.6)), 0.2)
    A(h.ell((0, -0.4, -0.85), (1.05, 1.1, 1.25)), 0.35)
    f.sub(h.ell((0, -1.6, -1.15), (0.48, 0.75, 0.62)), 0.08)  # the scream
    A(h.cone((0, -1.4, 0.35), (0, -1.68, -0.15), 0.24, 0.3), 0.15)
    for s in (-1, 1):
        f.sub(h.ell((s * 0.6, -1.6, 0.3), (0.42, 0.42, 0.26)), 0.1)
        A(h.cone((s * 0.2, -1.4, 0.72), (s * 1.05, -1.15, 0.85), 0.24, 0.24), 0.12)
        A(h.ell((s * 1.42, 0.2, -0.05), (0.32, 0.4, 0.55)), 0.1)
    for a in np.radians(np.arange(0, 360, 40)):  # hair blown back by the heat
        q = np.array([math.cos(a) * 0.95, 0.75, 0.75 + 0.85 * math.sin(a)])
        A(h.cone(q, q + np.array([0.2 * math.cos(a), 0.95, 0.3 + 0.2 * math.sin(a)]), 0.65, 0.42), 0.15)
    # arms: the left claws at the air, the right is braced on the rim
    sh = [chest + ax * 0.9 + np.array([0, s * 2.3, 0]) for s in (-1, 1)]
    el, ha = V(12.0, -2.8, 18.6), V(14.6, -4.4, 22.2)
    f.add(Sphere(sh[0], 1.2), k=0.4)
    f.add(Cone(sh[0], el, 1.1, 0.85), k=0.3)
    f.add(Cone(el, ha, 0.85, 0.62), k=0.15)
    u, v, w = frame(ha - el)
    f.add(Ellipsoid(ha + w * 0.5, (0.95, 0.5, 0.95), np.stack([u, v, w], 1)), k=0.2)
    for j, a in enumerate(np.radians((-42, -14, 14, 42))):
        q = ha + w * 0.9 + u * 0.75 * math.sin(a) * 1.4
        m = q + (w * math.cos(a) + u * math.sin(a)) * 0.95
        f.add(Cone(q, m, rf(0.33), rf(0.32)), k=0.1)
        f.add(Cone(m, m + (w * 0.6 + u * math.sin(a) * 0.6 + v * 0.55) * 0.9, rf(0.32), rf(0.3)), k=0.05)
    f.add(Cone(ha + w * 0.3 - u * 0.5, ha + w * 0.8 - u * 1.5 + v * 0.5, rf(0.36), rf(0.3)), k=0.1)
    el2, ha2 = V(9.6, 4.9, 17.6), V(6.6, 4.4, 16.1)
    f.add(Sphere(sh[1], 1.2), k=0.4)
    f.add(Cone(sh[1], el2, 1.1, 0.85), k=0.3)
    f.add(Cone(el2, ha2, 0.85, 0.65), k=0.15)
    f.add(Ellipsoid(ha2, (0.9, 1.15, 0.6)), k=0.2)

    # ---- on the floor: sword, shield, skull, broken stone
    g = 0.35
    c = V(15.6, -5.6, g + 0.45)  # shield, lying on a stone
    SR = rot_matrix(14, -10, 30)
    ez = SR[:, 2]
    f.add(Lame(c - ez * 0.5, c + ez * 0.4, 4.0, r=0.25))
    f.add(Torus(c + ez * 0.4, ez, 3.65, 0.4), k=0.05)
    f.add(Ellipsoid(c + ez * 0.4, (1.25, 1.25, 1.0), SR), k=0.1)
    for a in np.linspace(0, 2 * math.pi, 8, endpoint=False):
        rivet(c + SR @ np.array([2.4 * math.cos(a), 2.4 * math.sin(a), 0.45]))
    f.add(Displace(Ellipsoid(c - np.array([0, 0, 0.9]), (3.2, 3.2, 1.0)), lambda X, Y, Z: 0.2 * n2(X, Y, Z), 0.2), k=0.1)
    a, b = V(13.0, 4.0, g + 0.35), V(19.4, 11.6, g + 0.35)  # sword
    d = _n(b - a)
    BR = np.stack([np.cross(d, (0, 0, 1.0)), d, (0, 0, 1.0)], 1)
    f.add(Box((a + b) / 2, (0.85, np.linalg.norm(b - a) / 2, 0.45), 0.2, BR))
    f.add(Cone(b - d * 0.4, b + d * 1.2, 0.75, 0.35), k=0.1)
    f.add(Box(a, (2.1, 0.5, 0.6), 0.25, BR))
    f.add(Cone(a, a - d * 2.4, 0.55))
    f.add(Sphere(a - d * 2.7, 0.8), k=0.05)
    s = Local(V(-13.5, -13.2, 1.55), rot_matrix(0, 0, -35) @ rot_matrix(14, 8, 0), 1.0)  # skull
    A(s.ell((0, 0.4, 0.3), (1.55, 1.9, 1.55)))
    A(s.box((0, -1.0, -0.9), (0.95, 0.85, 0.9), 0.35), 0.3)
    for q in (-1, 1):
        f.sub(s.ell((q * 0.65, -1.5, 0.05), (0.48, 0.6, 0.45)), 0.08)
        A(s.ell((q * 1.15, -0.8, -0.45), (0.4, 0.85, 0.3)), 0.12)
    f.sub(s.ell((0, -1.85, -0.6), (0.24, 0.5, 0.32)), 0.05)
    for q in (-0.4, 0.0, 0.4):
        f.sub(s.cone((q, -2.0, -1.3), (q, -2.0, -2.0), 0.11))
    for x, y, r in ((-16.5, 2.0, 2.0), (-19.0, 5.2, 1.3), (-15.8, -2.2, 1.2), (1.0, 20.2, 1.6), (10.5, -18.0, 1.5), (-1.5, -20.0, 1.1)):
        Rr = rot_matrix(*rng.uniform(-22, 22, 2), rng.uniform(0, 90))
        f.add(Displace(Box(V(x, y, 0.35 * r), (r, 0.75 * r, 0.7 * r), 0.2, Rr), lambda X, Y, Z: 0.12 * n2(X, Y, Z), 0.15), k=0.05)

    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - Z).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3)).astype(np.float32)
    f.fill_voids()
    fig = f.to_manifold()
    global TOP
    TOP = float(fig.bounding_box()[5] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + fig


def measure_height(m):
    """Top of the open ribs / flue fire above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/brazen_gorgon.py",
#  "items": [
#   {"id": "detail:brazen_gorgon", "name": "Brazen Gorgon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 35.5, "preview": "dnd-minis/previews/detail/brazen_gorgon.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "environment": ["forest", "grassland", "hills", "nine-hells", "temple"],
#     "features": ["cloven hooves", "flues", "hollow brass body", "horns", "inner fire", "nose ring", "open ribs"],
#     "gear": ["fallen shield", "fallen sword", "trapped victim"],
#     "pose": ["charging, ribs open on a trapped victim"],
#     "race": ["gorgon"],
#     "role": ["brute"],
#     "weapons": ["burning rib cage", "gore", "hooves"]}}
#  ]}
# ///

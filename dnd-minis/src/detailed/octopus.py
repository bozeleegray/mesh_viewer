"""Octopus (#1093), Small, 25 mm base: an octopus that has moved into a sunken strongbox and will not share it.

It bulges out of the open chest with its mantle slumped against the lid and somebody's crown on top. One arm has wound itself
round a dagger, one lifts a goblet, two hang over the front of the chest, one holds down a crab by the claw, one rounds the
corner of the chest and one hooks over the lid; the eighth is out of sight in the hoard.

Arms: `Arm` is a spline with a sucker-side normal at every control point; `curl` and `coil` append a spiral tip or turns round a
handle, and the suckers follow the normals. Chest: a shell of planks with iron bands, filled with coins.

Engraved HP 3 (SRD 5.1 Octopus). The size is the one listed in SRD 5.1 (Small).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. V(x, y, z) takes z above the base top.
"""
import math

import numpy as np
from manifold3d import ManifoldError

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Local, Noise2, Sphere, frame, rot_matrix, smax
from detailed.biped import grad
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import Union
from detailed.lighthouse_keeper import Disc
from detailed.undead import Tube, spline

META = {"name": "Octopus", "diam": 25.0, "size": "S", "height": 18.5, "color": (176, 104, 92)}
TAGS = {"category": "monster", "race": "octopus", "creature_type": "beast", "role": "hoarder", "armor": "none",
        "weapons": ["dagger"], "gear": ["strongbox", "crown", "goblet", "coins", "padlock"],
        "features": ["tentacles", "suckers", "slit pupils", "papillae", "crab", "starfish", "kelp"],
        "pose": "bulging out of a sunken strongbox, crowned, a dagger and a goblet held up, one arm pinning a crab"}
H = base_dims(META["diam"])[1]
UP = np.array([0, 0, 1.0])
SAND = 0.4
CROWN = None


def V(x, y, z):
    return np.array([x, y, H + z], float)


def D(x, y, z):
    return np.array([x, y, z], float)


# ------------------------------------------------------------------ chest
CH = Local(V(0.2, 2.5, SAND - 0.5), rot_matrix(0, 0, -5))  # origin: middle of the bottom
CX, CY, CZ = 6.0, 4.0, 6.0  # half width, half depth, height of the box
LID = Local(CH.p((0, CY - 0.2, CZ + 0.1)), CH.R @ rot_matrix(-104, 0, 0))  # hinge line; the closed lid would lie toward local -y


def local(L, X, Y, Z):
    d = [A - c for A, c in zip((X, Y, Z), L.c)]
    return tuple(sum(L.R[i, k] * d[i] for i in range(3)) for k in range(3))


def planks(u, n, w):
    """Groove depth between boards of width w along coordinate u."""
    e = np.abs((u / w + n) % 1 - 0.5) * w
    return (0.0 if config.FDM else 0.15) * np.clip(1 - (w / 2 - e) / 0.16, 0, 1)


def box_d(X, Y, Z):
    x, y, z = local(CH, *np.broadcast_arrays(X, Y, Z))
    grain = 0.0 if config.FDM else 0.05 * np.sin(9 * z + 1.3 * np.sin(0.9 * x) + 1.1 * np.sin(1.1 * y))
    o = np.maximum(np.abs(x) - CX, np.abs(y) - CY) + planks(z, 0.5, CZ / 3) + grain
    out = smax(o, np.maximum(z - CZ, -z), 0.2)
    t = config.fdm_pick(0.9, 1.2)
    inn = np.maximum(np.maximum(np.abs(x) - CX + t, np.abs(y) - CY + t), 4.9 - z)  # hoard level
    return smax(out, -inn, 0.12)


def lid_d(X, Y, Z):
    """Barrel lid: half an elliptic cylinder, open below. Local -y runs from the hinge to the lock, z is the outside."""
    x, y, z = local(LID, *np.broadcast_arrays(X, Y, Z))
    v = y + CY
    ang = np.arctan2(z, v * 0.75)
    r = np.sqrt((v / CY) ** 2 + (np.maximum(z, 0) / 2.7) ** 2)
    out = smax((r - 1) * 2.8 + planks(ang, 0.5, math.pi / 7), np.maximum(np.abs(x) - CX, -z), 0.2)
    t = config.fdm_pick(1.45, 1.4)
    r2 = np.sqrt((v / (CY - t)) ** 2 + (np.maximum(z, 0) / (2.7 - t)) ** 2)
    inn = np.maximum(np.maximum((r2 - 1) * 1.8, np.abs(x) - CX + t), -z - 1)
    return smax(out, -inn, 0.12)


def disc(c, n, r, t):
    n = _n(n)
    return Disc(c - n * t, c + n * t, r)


def coin(f, c, n, r=None, rim=True):
    r = r or config.fdm_pick(0.85, 1.0)
    t = config.fdm_pick(0.38, 0.6)
    f.add(disc(c, n, r, t), k=0.1)
    if rim and not config.FDM:
        f.sub(Torus(c + _n(n) * t, n, r * 0.6, 0.1), k=0.05)


def chest(f):
    c = CH.p((0, 0, CZ / 2))
    f.add(Func(box_d, c - 8.5, c + 8.5))
    c = LID.p((0, -CY, 1))
    f.add(Func(lid_d, c - 8.5, c + 8.5), k=0.05)
    b, t = 0.6, config.fdm_pick(0.3, 0.45)
    for x in (-3.7, 3.7):  # iron bands with rivets
        for y0 in (-1, 1):
            f.add(CH.box((x, y0 * CY, CZ / 2), (b, t, CZ / 2), 0.12), k=0.04)
            for z in (1.0, 3.0, 5.0):
                f.add(CH.sphere((x, y0 * (CY + t), z), config.fdm_pick(0.27, 0.4)), k=0.04)
        A = np.linspace(0, math.pi, 13)
        P = [LID.p((x, -CY + (CY - 0.05) * math.cos(a), 2.65 * math.sin(a))) for a in A]
        for dx in (-0.35, 0, 0.35):
            f.add(Tube([p + CH.R[:, 0] * dx for p in P], [t + 0.12] * 13), k=0.05)
        for i in (3, 6, 9):
            n = LID.R @ _n((0, math.cos(A[i]) * 2.7, math.sin(A[i]) * CY))
            f.add(Sphere(P[i] + n * (t + 0.12), config.fdm_pick(0.27, 0.4)), k=0.04)
    for sx in (-1, 1):  # corner straps and side handles
        for sy in (-1, 1):
            f.add(CH.box((sx * (CX - 0.1), sy * (CY - 0.1), CZ / 2), (0.42, 0.42, CZ / 2), 0.15), k=0.04)
        if sx > 0:  # an arm hides the other handle
            continue
        A = np.linspace(0, math.pi, 11)
        f.add(Tube([CH.p((sx * (CX + 0.35 + 0.35 * math.sin(a)), 1.3 * math.cos(a), 3.9 - 1.2 * math.sin(a))) for a in A], [config.fdm_pick(0.4, 0.56)] * 11), k=0.08)
    # lock plate; the padlock was picked and hangs open
    f.add(CH.box((0, -CY, 4.4), (1.15, t + 0.05, 1.25), 0.2), k=0.04)
    if not config.FDM:
        for x in (-0.8, 0.8):
            for z in (3.5, 5.3):
                f.add(CH.sphere((x, -CY - t, z), 0.2), k=0.03)
    A = np.linspace(-0.3, math.pi, 10)
    f.add(Tube([CH.p((0.75 * math.cos(a) * 0.9, -CY - 0.55, 3.55 + 0.95 * math.sin(a))) for a in A], [config.fdm_pick(0.32, 0.5)] * 10), k=0.04)
    f.add(CH.box((0, -CY - 0.55, 2.75), (0.98, 0.6, 0.85), 0.25), k=0.05)
    f.sub(CH.sphere((0, -CY - 1.2, 2.9), 0.27), k=0.03)
    if not config.FDM:
        f.sub(CH.cone((0, -CY - 1.2, 2.9), (0, -CY - 1.2, 2.45), 0.14), k=0.03)
    # hoard
    f.add(Ellipsoid(CH.p((0, 0, 4.7)), (5.0, 3.0, 1.15), CH.R), k=0.3)
    rng = np.random.default_rng(12)
    for i in range(config.fdm_pick(34, 20)):
        x, y = rng.uniform(-4.8, 4.8), rng.uniform(-2.8, 2.6)
        z = 4.8 + 0.9 * math.exp(-(x / 3.5) ** 2) + rng.uniform(-0.25, 0.1)
        coin(f, CH.p((x, y, z)), D(rng.normal() * 0.12, rng.normal() * 0.12, 1), rng.uniform(0.9, 1.15), False)


# ------------------------------------------------------------------ arms
class Arm:
    def __init__(self, pts, nrm, r0=1.2, r1=0.42):
        self.p, self.n, self.r0, self.r1 = [np.asarray(p, float) for p in pts], [np.asarray(n, float) for n in nrm], r0, r1

    def curl(self, n, R=1.3, turns=1.35, shrink=0.3, rise=(0, 0, 0)):
        """Spiral tip turning toward n, the sucker side inside."""
        d = _n(self.p[-1] - self.p[-2])
        n = _n(np.asarray(n, float) - d * (np.asarray(n, float) @ d))
        c = self.p[-1] + n * R
        for t in np.linspace(0, 1, int(8 * turns) + 1)[1:]:
            a, q = 2 * math.pi * turns * t, R * (1 - (1 - shrink) * t)
            u = d * math.sin(a) - n * math.cos(a)
            self.p.append(c + u * q + np.asarray(rise, float) * t)
            self.n.append(-u)
        return self

    def coil(self, c, axis, R, turns, pitch, start):
        """Turns round a handle whose axis passes through c, starting beside direction start."""
        u, v, w = frame(axis, up=start)
        sg = 1 if turns > 0 else -1
        for t in np.linspace(0, 1, int(8 * abs(turns)) + 1):
            a = 2 * math.pi * turns * t
            e = v * math.cos(a) + u * math.sin(a) * sg * sg
            self.p.append(np.asarray(c, float) + e * R + w * pitch * abs(turns) * t)
            self.n.append(-e)
        return self

    def add(self, f, suckers=True, power=0.85):
        Q, N = np.array(spline(self.p, 6)), np.array(spline(self.n, 6))
        s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))]
        u = s / s[-1]
        r1 = config.fdm_pick(self.r1, max(self.r1, 0.58))
        rr = r1 + (self.r0 - r1) * (1 - u) ** power
        for i in range(0, len(Q) - 1, 18):
            j = min(i + 19, len(Q))
            f.add(Tube(Q[i:j], rr[i:j]), k=0.12)
        if not suckers:
            return
        x, side = 1.6, 1
        while x < s[-1] - 1.2:
            q = np.array([np.interp(x, s, Q[:, k]) for k in range(3)])
            r = float(np.interp(x, s, rr))
            i = int(np.clip(np.searchsorted(s, x), 1, len(Q) - 2))
            d = _n(Q[i + 1] - Q[i - 1])
            n = np.array([np.interp(x, s, N[:, k]) for k in range(3)])
            n = _n(n - d * (n @ d))
            m = _n(n + np.cross(d, n) * 0.62 * side)
            b = config.fdm_pick(max(0.27, 0.42 * r), max(0.5, 0.5 * r))
            c = q + m * (r + 0.02)
            f.add(Ellipsoid(c, (b, b, b * 0.72), np.stack(frame(m), 1)), k=0.05)
            f.sub(Sphere(c + m * b * 0.85, b * config.fdm_pick(0.62, 0.5)), k=0.04)
            x += b * config.fdm_pick(1.25, 1.5)
            side = -side


DAG, DAG_A = V(-7.0, -3.6, 15.2), _n((-0.16, -0.2, 1))
GOB, GOB_A = V(7.1, -3.3, 13.4), _n((0.22, -0.1, 1))
CRAB = Local(V(-5.7, -5.6, SAND + 0.95), rot_matrix(0, 0, 14))


def arm_list():
    fl = SAND
    pin = CRAB.p((-1.9, -2.0, 0.55))
    A = []
    # 1, 2: hanging over the front of the chest
    A.append(Arm([V(1.6, -0.6, 7.6), V(3.0, -2.3, 7.5), V(3.4, -3.2, 5.6), V(3.8, -3.4, 3.1), V(4.6, -4.6, fl + 1.0), V(5.7, -6.4, fl + 0.65)],
                 [(0, 0, -1), (0, 0.5, -1), (0, 1, 0), (0, 1, -0.2), (0, 0.3, -1), (0, 0, 1)], 1.3).curl((-0.8, -0.2, 0.9), 1.45, 1.3))
    A.append(Arm([V(-1.5, -0.7, 7.6), V(-2.4, -2.5, 7.4), V(-2.4, -3.3, 5.4), V(-2.1, -3.7, 3.0), V(-1.6, -5.2, fl + 0.95), V(0.0, -7.0, fl + 0.7), V(1.6, -8.2, fl + 0.6)],
                 [(0, 0, -1), (0, 0.5, -1), (0, 1, 0), (0, 1, -0.2), (0, 0.3, -1), (0, 0.3, 0.6), (0, 0, 1)], 1.3).curl((0, 0.5, 1), 1.25, 1.35))
    # 3: dagger
    A.append(Arm([V(-1.9, -0.2, 8.1), V(-4.2, -1.5, 8.5), V(-6.6, -2.8, 9.2), V(-8.2, -3.5, 11.0), V(-8.3, -3.6, 13.0)],
                 [(0, -0.5, -1), (0, -1, -0.6), (0.4, -1, 0.3), (1, -0.6, 0.2), (1, 0, 0)], 1.25).coil(DAG - DAG_A * 0.9, DAG_A, 1.0, 1.7, 1.15, (-1, 0, 0)))
    # 4: goblet
    A.append(Arm([V(1.9, -0.2, 8.1), V(4.3, -1.6, 8.0), V(6.6, -2.6, 8.4), V(8.1, -3.2, 10.0), V(8.1, -3.3, 11.9)],
                 [(0, -0.5, -1), (0, -1, -0.6), (-0.4, -1, 0.3), (-1, -0.6, 0.2), (-1, 0, 0)], 1.25).coil(GOB - GOB_A * 1.0, GOB_A, 0.98, -1.6, 1.1, (1, 0, 0)))
    # 5: round the left side of the chest, along the sand to the back
    A.append(Arm([V(2.0, 0.8, 7.7), V(4.7, 1.0, 7.6), V(6.9, 1.4, 6.6), V(7.7, 1.9, 4.0), V(8.6, 3.2, fl + 1.0), V(8.7, 5.6, fl + 0.65)],
                 [(0, 0, -1), (0, 0, -1), (-1, 0, -0.3), (-1, 0, 0), (-0.3, 0, -1), (0, 0, 1)], 1.25).curl((-0.5, 0.2, 1), 1.3, 1.3))
    # 6: over the right side, down to the crab
    A.append(Arm([V(-2.0, 0.6, 7.7), V(-4.7, 0.2, 7.5), V(-6.9, -0.4, 6.4), V(-7.8, -1.6, 4.2), V(-8.7, -3.8, 2.5), pin + D(-0.7, 1.1, 1.0), pin + D(0.2, -0.2, 0.95), pin + D(1.0, -1.0, 0.2)],
                 [(0, 0, -1), (0, 0, -1), (1, 0, -0.3), (1, 0, -0.4), (0.6, 0, -1), (0.3, 0, -1), (0, 0, -1), (-1, 0, -0.5)], 1.2, 0.46))
    # 7: hooked over the edge of the lid
    e = LID.p((3.4, -2 * CY, 0.2))
    A.append(Arm([V(2.2, 2.6, 8.6), V(4.3, 3.6, 10.0), e + D(0.9, -1.7, -2.6), e + D(0.5, -1.0, -0.2), e + D(-0.1, 0.1, 0.9), e + D(-0.5, 1.4, 0.1), e + D(-0.6, 1.9, -1.8)],
                 [(0, 0, -1), (0, 1, 0), (0, 1, 0), (0, 1, -0.3), (0, 0, -1), (0, -1, -0.4), (0, -1, 0)], 1.15).curl((-0.9, 0, 0.1), 0.95, 1.1))
    return A


# ------------------------------------------------------------------ body
MC, MR = V(-0.2, 2.5, 13.2), rot_matrix(-16, -7, 0)


def body(f):
    fd = config.FDM
    f.add(Union([Ellipsoid(V(0, 0.4, 8.2), (3.3, 2.5, 2.0)), Ellipsoid(V(0, 0.4, 10.2), (2.6, 2.3, 2.2)), Ellipsoid(MC, (3.45, 3.3, 4.4), MR)], 1.6), k=0.25)
    # web between the arm roots
    f.add(Ellipsoid(V(0, -0.4, 7.4), (4.0, 2.5, 1.1)), k=0.8)
    # fold where the mantle meets the head, and the siphon
    P = []
    for a in np.linspace(math.radians(95), math.radians(265), 19):
        q = f.surface_point(V(0, 0.8, 10.6 - 0.5 * math.cos(a)), D(math.sin(a), -math.cos(a), 0), t_max=6)
        P.append(q)
    f.sub(Tube(P, [0.35] * len(P)), k=0.35)
    f.add(Tube(spline([V(2.3, 0.4, 9.9), V(3.4, -0.4, 10.2), V(4.1, -1.2, 10.7)], 5), np.linspace(1.05, 0.88, 11)), k=0.3)
    f.sub(Sphere(V(4.5, -1.75, 11.05), 0.5), k=0.12)
    # eyes on turrets
    for sx in (-1, 1):
        n = _n((sx * 0.62, -1, 0.16))
        c = V(sx * 2.0, -1.35, 10.95)
        f.add(Ellipsoid(c - n * 0.3, (1.5, 1.5, 1.35), np.stack(frame(n), 1)), k=0.55)
        f.add(Sphere(c + n * 0.45, 1.02), k=0.05)
        u, v, w = frame(n)
        for s, r, dz in ((1, 0.36, 0.62), (-1, 0.32, 0.68)):  # lids: the upper one low, a scowl
            tilt = 0.32 * sx
            L = [c + n * (0.62 + 0.45 * math.cos(a)) + u * 1.05 * math.sin(a) + v * s * (dz * math.cos(a) + 0.12) + v * tilt * math.sin(a) * (s > 0) for a in np.linspace(-1.45, 1.45, 11)]
            f.add(Tube(L, [config.fdm_pick(r, r + 0.12)] * 11), k=0.1)
        q = c + n * 1.5
        f.sub(Tube([q - u * 0.5 - v * 0.05, q, q + u * 0.5 - v * 0.05], [config.fdm_pick(0.2, 0.24)] * 3), k=0.04)  # slit pupil
        for d, ln in ((0.0, 1.15), (0.6, 0.7), (-0.6, 0.6)):  # horn papillae over the eye
            a = c - n * 0.2 + UP * 1.35 + u * d
            f.add(Cone(a, a + UP * ln - n * 0.25 * ln + u * d * 0.4, config.fdm_pick(0.42, 0.62), config.fdm_pick(0.2, 0.5)), k=0.18)
    # wrinkles between the eyes
    for z, r in ((11.7, 0.16), (12.3, 0.15), (11.1, 0.15)):
        L = [f.surface_point(V(x, 1.0, z - 0.35 * abs(x)), D(0, -1, 0), t_max=6) for x in np.linspace(-0.8, 0.8, 7)]
        f.sub(Tube([q + D(0, -0.02, 0) for q in L if q is not None], [r] * len(L)), k=0.12)
    # warts and papillae, thick on the crown and back
    rng = np.random.default_rng(93)
    for i in range(config.fdm_pick(110, 34)):
        z = rng.uniform(-0.55, 0.9)
        a = 2.39996 * i
        d = MR @ D(math.sqrt(1 - z * z) * math.cos(a), math.sqrt(1 - z * z) * math.sin(a), z)
        q = f.surface_point(MC, d, t_max=5.2)
        if q is None or (q[1] < -0.2 and q[2] < H + 12.4):
            continue
        n = grad(f, q)
        r = rng.uniform(0.22, 0.45) + config.fdm_pick(0, 0.2)
        if i % 4 == 0:
            f.add(Cone(q - n * 0.2, q + n * r * 1.5, r * 1.1, config.fdm_pick(0.2, 0.5)), k=0.15)
        else:
            f.add(Ellipsoid(q, (r * 1.2, r * 1.2, r * 0.75), np.stack(frame(n), 1)), k=0.12)


def crown(f):
    global CROWN
    ax = _n(MR @ D(0.1, -0.24, 1))
    c = MC + ax * 3.75
    K = Local(c, np.stack(frame(ax, up=(0, 1, 0)), 1))
    R, t = 2.1, config.fdm_pick(0.5, 0.62)

    def fn(X, Y, Z):
        x, y, z = local(K, *np.broadcast_arrays(X, Y, Z))
        a, r = np.arctan2(y, x), np.hypot(x, y)
        s = np.abs(((a * 5 / (2 * math.pi)) % 1) - 0.5) * 2
        top = 0.65 + 1.25 * s ** 1.3
        return smax(np.abs(r - R - 0.14 * z) - t, np.maximum((z - top) * 0.72, -0.75 - z), 0.12)
    f.add(Func(fn, c - 3.6, c + 3.6), k=0.03)
    f.add(Torus(c - ax * 0.55, ax, R + 0.12, t + 0.08), k=0.04)
    top = 0
    for i in range(5):
        a = 2 * math.pi * i / 5
        p = K.p(((R + 0.28) * math.cos(a), (R + 0.28) * math.sin(a), 2.0))
        f.add(Sphere(p, config.fdm_pick(0.42, 0.58)), k=0.06)
        top = max(top, p[2] + 0.42)
        b = a + math.pi / 5
        if not config.FDM:
            f.add(K.sphere(((R + 0.45) * math.cos(b), (R + 0.45) * math.sin(b), 0.1), 0.34), k=0.03)  # stones
    CROWN = float(top - H)


# ------------------------------------------------------------------ loot in the arms
def dagger(f):
    u, v, w = frame(DAG_A, up=(0.3, -1, 0))
    f.add(Cone(DAG - w * 1.4, DAG + w * 1.6, config.fdm_pick(0.45, 0.58)), k=0.03)
    f.add(Sphere(DAG - w * 1.7, 0.72), k=0.05)
    g = DAG + w * 1.75
    f.add(Tube([g - u * 1.55 + w * 0.25, g - u * 0.7, g + u * 0.7, g + u * 1.55 + w * 0.25], [config.fdm_pick(0.42, 0.56)] * 4), k=0.05)
    M = Local(g, np.stack([u, v, w], 1))
    ln, hw, t = 5.6, config.fdm_pick(0.85, 1.0), config.fdm_pick(0.46, 0.66)

    def blade(X, Y, Z):
        x, y, z = local(M, *np.broadcast_arrays(X, Y, Z))
        half = hw * np.clip((ln - z) / 2.2, 0.0, 1.0) ** 0.6
        th = t * (1 - 0.45 * np.abs(x) / hw)
        return smax(np.maximum(np.abs(x) - half, np.abs(y) - th), np.maximum(-z, (z - ln) * 0.8), 0.18)
    f.add(Func(blade, g - 6.2, g + 6.2), k=0.05)


def goblet(f):
    G = Local(GOB, np.stack(frame(GOB_A), 1))
    f.add(G.cone((0, 0, -1.5), (0, 0, 1.5), config.fdm_pick(0.42, 0.56)), k=0.03)
    f.add(G.sphere((0, 0, -1.7), 0.75), k=0.2)  # what shows of the foot between the coils
    c = G.p((0, 0, 3.1))

    def cup(X, Y, Z):
        x, y, z = local(G, *np.broadcast_arrays(X, Y, Z))
        r, q = np.hypot(x, y), z - 3.0
        prof = 1.72 - 1.2 * np.clip(-q / 1.6, 0, 1) ** 2.2
        o = smax((r - prof) * 0.85, np.maximum(q - 1.5, -1.65 - q), 0.15)
        i = np.maximum(r - (prof - config.fdm_pick(0.62, 0.85)), 0.1 - q)
        return smax(o, -i, 0.1)
    f.add(Func(cup, c - 2.8, c + 2.8), k=0.05)
    f.add(Torus(G.p((0, 0, 4.35)), GOB_A, 1.6, config.fdm_pick(0.3, 0.42)), k=0.04)
    if not config.FDM:
        for i in range(7):
            a = 2 * math.pi * i / 7
            f.add(G.sphere((1.68 * math.cos(a), 1.68 * math.sin(a), 3.2), 0.27), k=0.05)


# ------------------------------------------------------------------ sea floor
def crab(f):
    L = CRAB
    f.add(L.ell((0, 0, 0), (1.9, 1.35, 0.85)), k=0.05)
    f.add(L.ell((0, 0.15, 0.3), (1.6, 1.1, 0.8)), k=0.2)
    f.add(L.ell((0, -0.2, -0.6), (1.3, 1.1, 0.7)), k=0.2)
    if not config.FDM:
        for x, y in ((-0.7, 0.2), (0.7, 0.2), (0, 0.55), (0, -0.25)):
            f.add(L.sphere((x, y, 0.95), 0.27), k=0.1)
    r = config.fdm_pick(0.36, 0.52)
    for sx in (-1, 1):
        f.add(Tube([L.p((sx * 0.5, -1.0, 0.4)), L.p((sx * 0.6, -1.35, 1.15))], [config.fdm_pick(0.3, 0.5), config.fdm_pick(0.36, 0.52)]), k=0.05)  # eye stalks
        for i in range(config.fdm_pick(4, 3)):
            y = -0.6 + i * config.fdm_pick(0.6, 0.9)
            f.add(Tube([L.p((sx * 1.4, y * 0.7, 0)), L.p((sx * 2.3, y * 1.35, 0.55)), L.p((sx * 2.75, y * 1.8, -0.7))], [r, r, r * 0.95]), k=0.08)
        z = 0.1 if sx < 0 else 1.5  # the free claw is up, the other one is held down
        a, b = L.p((sx * 1.4, -0.8, 0)), L.p((sx * 2.2, -1.4, z * 0.6))
        c = L.p((sx * 1.9, -2.1, z))
        f.add(Union([Cone(a, b, 0.42), Cone(b, c, 0.45, 0.6)], 0.1), k=0.08)
        f.add(L.ell((sx * 1.85, -2.35, z + 0.1), (0.68, 0.85, 0.6)), k=0.1)
        if sx > 0:
            for e in (-1, 1):
                f.add(Tube([L.p((sx * 1.85, -2.7, z + 0.2)), L.p((sx * 1.85 + e * 0.55, -3.2, z + 0.65)), L.p((sx * 1.85 + e * 0.2, -3.6, z + 1.05))], [0.42, config.fdm_pick(0.36, 0.5), config.fdm_pick(0.3, 0.5)]), k=0.06)


def floor(f, R_top):
    n1, n2 = Noise2(3.2, 4), Noise2(1.1, 9)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[..., :1], Y[..., :1]
        r = np.hypot(x, y)
        w = 0.5 + 0.5 * np.sin(3.3 * (y * 0.85 + x * 0.35) + 1.7 * n1(x, y))
        top = SAND + 0.2 * w ** 1.5 + 0.12 * n1(x, y) + 0.03 * n2(x, y)
        a, b = np.abs(x - 0.2) - CX, np.abs(y - 2.5) - CY  # sand banked up against the chest
        e = np.hypot(np.maximum(a, 0), np.maximum(b, 0))
        top = top + 0.7 * np.exp(-(e / 0.9) ** 2)
        top = top - 0.55 * np.clip((r - R_top + 1.0) / 0.9, 0, 1) ** 2
        return np.maximum(0.7 * (Z - H - top), r - R_top - 1)
    f.add(Func(fn, V(-R_top - 1, -R_top - 1, -0.7), V(R_top + 1, R_top + 1, 1.8)))
    rng = np.random.default_rng(31)
    for x, y in ((2.6, -5.6), (3.4, -9.6), (8.6, -5.4), (-1.8, -9.4), (-3.6, -5.8), (7.6, -8.0), (-9.4, 1.6), (9.9, -1.6), (-8.4, 7.0))[:config.fdm_pick(9, 5)]:
        coin(f, V(x, y, SAND + 0.32), D(rng.normal() * 0.18, rng.normal() * 0.18, 1))
    # starfish
    c = V(-8.3, 3.7, SAND + 0.35)
    for i in range(5):
        a = 2 * math.pi * i / 5 + 0.3
        d = D(math.cos(a), math.sin(a), 0)
        f.add(Tube([c, c + d * 0.9 + UP * 0.05, c + d * 1.9 - UP * 0.1], [0.62, 0.55, config.fdm_pick(0.35, 0.52)]), k=0.15)
        if not config.FDM:
            for t in (0.5, 1.0, 1.45):
                f.add(Sphere(c + d * t + UP * 0.5, 0.16), k=0.06)
    # kelp growing up beside and behind the lid
    r = config.fdm_pick(0.5, 0.66)
    for x, y, h, ph in ((-5.2, 9.2, 13.5, 0.3), (-3.2, 9.9, 9.6, 1.7), (-7.0, 8.3, 7.4, 2.9)):
        P = [V(x + 0.55 * math.sin(0.62 * z + ph) * min(1, z / 3), y - 0.07 * z + 0.25 * math.cos(0.5 * z + ph), z) for z in np.linspace(0.1, h, 14)]
        f.add(Tube(spline(P, 3), np.interp(np.linspace(0, 1, 40), [0, 0.7, 1], [r * 1.15, r, r * 0.95])), k=0.1)
        for j in range(1, 12, config.fdm_pick(1, 2)):
            s = 1 if j % 2 else -1
            d = _n(D(s, 0.12, 0.85))
            q = P[j]
            f.add(Ellipsoid(q + d * 0.95, (0.5, config.fdm_pick(0.42, 0.6), 1.35), np.stack(frame(d, up=(0, 1, 0)), 1)), k=0.12)


def finish(f, diam):
    """Trim the field to the base, fill its voids, mesh it and set it on a bevelled base. A field value that falls exactly on zero
    can leave marching cubes with a non-manifold edge; the surface is then moved by 0.4 micron and meshed again."""
    R, _, R_top = base_dims(diam)
    X, Y, Z = f.grid()
    rim = np.sqrt(X ** 2 + Y ** 2) - np.where(Z < H + 1.0, R_top - 0.1, R - 0.1)
    f.d = np.maximum(np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)), rim).astype(np.float32)
    f.fill_voids()
    for i in range(6):
        try:
            m = f.to_manifold()
            break
        except ManifoldError:
            if i == 5:
                raise
            f.d += 4e-4
    out = bevel_base(diam) + m
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 3), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
        out = max(parts, key=lambda q: q.volume())
    return out


def build(seed=1093):
    R, _, R_top = base_dims(META["diam"])
    f = Field(V(-R, -R, -0.7), V(R, R, 25.5), config.vox(0.12))
    floor(f, R_top)
    chest(f)
    body(f)
    for a in arm_list():
        a.add(f)
    crown(f)
    dagger(f)
    goblet(f)
    crab(f)
    return finish(f, META["diam"])


def measure_height(m):
    """Top of the crown above the base top."""
    return CROWN


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/octopus.py",
#  "items": [
#   {"id": "detail:octopus", "name": "Octopus", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.5, "preview": "dnd-minis/previews/detail/octopus.jpg", "hp": 3, "armor_class": 12, "challenge": 0.0, "stat_block": "Octopus (SRD 5.1)", "engraved": "HP 3",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["water"],
#     "features": ["crab", "kelp", "papillae", "slit pupils", "starfish", "suckers", "tentacles"],
#     "gear": ["coins", "crown", "goblet", "padlock", "strongbox"],
#     "pose": ["bulging out of a sunken strongbox, crowned, a dagger and a goblet held up, one arm pinning a crab"],
#     "race": ["octopus"],
#     "role": ["hoarder"],
#     "weapons": ["dagger"]}}
#  ]}
# ///

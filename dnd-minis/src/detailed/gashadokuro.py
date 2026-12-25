"""Gashadokuro, Large, 50 mm base: the "starving skeleton" of Japanese folklore, a giant made from the
gathered bones of those who died unburied. It bursts waist-deep out of a mass grave, leaning over the
viewer: the left hand is planted with its fingers dug into the soil, the right swings down over its head,
and the jaw gapes. The human skulls on the mound are about a third of the width of its own.

Figure (every bone is modelled here, in one field):
- Skull (`_skull`): cranium with pinched temples, brow ridges, slanted sockets, pear-shaped nose opening,
  cheek arches, separate teeth, zigzag sutures, a hole broken in the crown, and a hinged lower jaw.
- Spine: a vertebra every 1.75 mm with a body, a spinous process and transverse processes.
- Ribcage: nine pairs of flattened ribs, five of them meeting the sternum; two ribs are snapped off.
- Shoulders: scapulae with a raised spine, S-curved collarbones.
- Arms (`_arm`) and hands (`_hand`): a separate radius and ulna, wrist bones, and jointed fingers with claws.
- Hip bones breaking through the mound.

Ground (`Ground`, a height function that also seats every prop): plates of soil heaved up and tilted round
the hole, radial cracks, and furrows behind the planted fingers.
Props: human skulls and long bones, a toppled five-ring gravestone (gorinto), wooden grave slats (sotoba),
a samurai helmet, a sword stuck in the ground and broken stones.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise2, Noise3, Sphere, rot_matrix
from detailed.canine import _basis, _n, _tip
from detailed.undead import Tube, spline

META = {"name": "Gashadokuro", "diam": 50.0, "size": "L", "height": 38.5, "color": (206, 198, 176)}
TAGS = {"category": "monster", "race": "gashadokuro", "creature_type": "undead", "role": "brute",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["giant skeleton", "skull", "ribcage", "bone hands", "emerging from earth"],
        "pose": "rising from the earth, reaching"}
HEAD_TOP = None
PIT = np.array([0.0, 9.5])  # where the spine leaves the ground


def V(*p):
    return np.array(p, float)


# ------------------------------------------------------------------ ground
class Ground:
    """Height of the soil above the base top (H) at (x, y)."""

    def __init__(self, seed, r_out, furrows):
        rng = np.random.default_rng(seed)
        self.r_out, self.furrows = r_out, furrows
        self.n1, self.n2, self.n3 = Noise2(4.5, seed), Noise2(1.3, seed + 1), Noise2(0.55, seed + 2)
        g = np.arange(-26, 26.1, 4.6)
        P = np.array([(x, y) for x in g for y in g]) + rng.uniform(-1.6, 1.6, (len(g) ** 2, 2))
        self.P = P
        d = np.linalg.norm(P - PIT, axis=1)
        self.near = np.clip(1.0 - (d - 6.0) / 15.0, 0.0, 1.0)
        out = (P - PIT) / np.maximum(d, 1e-6)[:, None]
        self.lift = self.near * rng.uniform(0.2, 1.5, len(P))
        # the inner edge of each plate is thrown up, so it slopes away from the hole
        self.tilt = -out * (self.near * rng.uniform(0.12, 0.42, len(P)))[:, None] + rng.normal(0, 0.07, P.shape) * self.near[:, None]

    def __call__(self, x, y):
        x, y = np.broadcast_arrays(np.asarray(x, float), np.asarray(y, float))
        sh = x.shape
        q = np.stack([x.ravel(), y.ravel()], 1)
        w = q + 0.45 * np.stack([self.n2(q[:, 0], q[:, 1]), self.n2(q[:, 1] + 9, q[:, 0])], 1)
        D = np.sqrt(((w[:, None, :] - self.P[None]) ** 2).sum(2)) if len(q) < 5000 else np.concatenate(
            [np.sqrt(((c[:, None, :] - self.P[None]) ** 2).sum(2)) for c in np.array_split(w, len(w) // 4000 + 1)])
        o = np.argpartition(D, 1, axis=1)[:, :2]
        a, b = np.take_along_axis(D, o, 1).T
        i = np.where(a < b, o[:, 0], o[:, 1])
        edge = np.abs(a - b)
        near = self.near[i]
        h = self.lift[i] + ((q - self.P[i]) * self.tilt[i]).sum(1)
        h -= (0.25 + 1.1 * near) * np.clip(1.0 - edge / (0.55 + 0.9 * near), 0.0, 1.0) * np.clip(near * 6 + 0.35, 0, 1)
        rp = np.linalg.norm(q - PIT, axis=1)
        h += 2.6 * np.exp(-(rp / 6.6) ** 4)  # the mound pushed up round the waist
        h += 0.3 + 0.2 * self.n1(q[:, 0], q[:, 1]) + 0.12 * self.n2(q[:, 0], q[:, 1]) + 0.05 * self.n3(q[:, 0], q[:, 1])
        for (p0, p1) in self.furrows:  # soil dragged up by the fingers
            e = p1 - p0
            t = np.clip(((q - p0) @ e) / (e @ e), 0, 1)
            dd = np.linalg.norm(q - (p0 + t[:, None] * e), axis=1)
            h += -0.75 * np.exp(-(dd / 0.5) ** 2) * t + 0.4 * np.exp(-((dd - 1.05) / 0.4) ** 2)
        r = np.linalg.norm(q, axis=1)
        fade = np.clip((self.r_out - r) / 1.4, 0.0, 1.0)
        return (np.maximum(h, -0.35) * fade - 0.15 * (1 - fade)).reshape(sh)

    def z(self, x, y):
        return float(self(np.array([x]), np.array([y]))[0])


# ------------------------------------------------------------------ bones
def _long_bone(a, b, r, bow=(0, 0, 0), ends=1.7, k=0.25):
    """Shaft with a waist, slightly bowed, and a pair of condyles at each end."""
    a, b, bow = V(*a), V(*b), V(*bow)
    t = np.linspace(0, 1, 13)
    Q = [a + (b - a) * u + bow * math.sin(math.pi * u) for u in t]
    rs = [r * (1.0 + 0.55 * abs(2 * u - 1) ** 5) for u in t]
    ops = [("add", Tube(Q, rs), k)]
    M = _basis(b - a, (0.3, 0.2, 1.0))
    for c, sg in ((a, 1), (b, -1)):
        for sx in (-1, 1):
            ops.append(("add", Sphere(c + M @ V(sx * r * 0.75, 0, sg * r * 0.3), r * ends * 0.72), k))
    return ops


def _ell_pt(c, rad, u, v):
    """Point on an ellipsoid: u = azimuth from the face (deg), v = elevation (deg)."""
    u, v = math.radians(u), math.radians(v)
    return V(c[0] + rad[0] * math.sin(u) * math.cos(v), c[1] - rad[1] * math.cos(u) * math.cos(v), c[2] + rad[2] * math.sin(v))


def _skull(c, M, gape=30.0):
    """The giant's skull, about 11 mm wide. Local frame: face towards -y, z up."""
    c = V(*c)
    P = lambda *p: c + M @ V(*p)
    E = lambda p, r, R=None: Ellipsoid(P(*p), r, M if R is None else M @ R)
    T = lambda pts, rs, n=5: Tube([P(*q) for q in spline(pts, n)], np.interp(np.linspace(0, 1, n * (len(pts) - 1) + 1), np.linspace(0, 1, len(rs)), rs))
    cc, cr = (0, 1.4, 1.6), (5.3, 6.6, 5.2)
    ops = [("add", E(cc, cr), 0), ("add", E((0, 5.0, 0.4), (3.8, 3.2, 3.4)), 1.5),
           ("add", E((0, -3.6, -2.6), (3.2, 2.7, 3.4)), 1.0)]
    for s in (-1, 1):
        ops.append(("sub", E((s * 6.7, -2.6, 0.4), (2.0, 3.2, 2.7)), 1.0))  # temple
    # bone behind the sockets and the forehead down to the brows
    ops += [("add", E((0, -1.7, -1.2), (4.5, 2.6, 2.8)), 0.6), ("add", E((0, -2.9, 1.6), (4.3, 2.75, 1.9)), 0.8)]
    for s in (-1, 1):
        ops += [("add", T([(s * 0.5, -5.7, 0.7), (s * 2.2, -5.9, 1.45), (s * 4.0, -4.7, 1.1), (s * 4.6, -3.5, -0.3)], [0.6, 0.75, 0.75, 0.65]), 0.9),
                ("add", T([(s * 4.6, -3.5, -0.3), (s * 4.3, -4.3, -1.8), (s * 2.9, -5.3, -2.7)], [0.65, 0.8, 0.9]), 0.8),
                ("add", T([(s * 4.2, -4.3, -2.0), (s * 5.3, -2.6, -2.2), (s * 5.5, -0.6, -1.9), (s * 4.9, 1.2, -1.4)], [0.8, 0.62, 0.6, 0.85]), 0.3),
                ("add", E((s * 4.1, 2.6, -2.6), (1.1, 1.3, 1.8)), 0.6)]
    ops.append(("add", Cone(P(0, -5.5, 0.3), P(0, -6.9, -1.5), 0.62, 0.5), 0.4))  # nasal bones
    for s in (-1, 1):
        ops.append(("sub", E((s * 2.25, -5.7, -0.75), (1.5, 2.8, 1.3), rot_matrix(0, s * 16, s * 12)), 0.25))
        ops.append(("sub", E((s * 0.42, -6.5, -2.75), (0.6, 1.9, 1.05), rot_matrix(0, s * 16, 0)), 0.15))
        ops.append(("sub", E((s * 2.9, -5.4, -4.1), (0.9, 0.9, 0.7)), 0.5))  # hollow cheek under the arch
    # sutures and a hole broken in the crown, with cracks running from it
    grooves = [[_ell_pt(cc, cr, u, 52 + 5 * (i % 2) - 0.012 * u * u * 0.4) for i, u in enumerate(range(-100, 101, 8))],
               [_ell_pt(cc, cr, 180 if v < 90 else 0, v if v < 90 else 180 - v) + V(0.35 * (-1) ** i, 0, 0) for i, v in enumerate(range(20, 122, 5))]]
    hc = _ell_pt(cc, cr, -42, 48)
    for (du, dv) in ((-34, -20), (22, -24), (38, 14), (-20, 28)):
        grooves.append([_ell_pt(cc, cr, -42 + du * t + (4 if i % 2 else -4), 48 + dv * t) for i, t in enumerate(np.linspace(0, 1, 6))])
    for g in grooves:
        ops.append(("sub", Tube([P(*q) for q in g], [0.2] * (len(g) - 1) + [0.12]), 0.05))
    for (dx, dy, dz, r) in ((0, 0, 0, 1.25), (0.9, 0.5, -0.1, 0.85), (-0.7, -0.8, -0.2, 0.8), (0.1, 1.2, 0.2, 0.7)):
        ops.append(("sub", Sphere(P(*(hc + V(dx, dy, dz))), r), 0.0))
    # upper teeth on a gum arch (fewer, thicker teeth in FDM mode)
    nt, tr = config.fdm_pick(10, 8), config.fdm_pick(0.43, 0.56)
    arch = lambda a, w, d, y: (w * math.sin(a), y - d * math.cos(a))
    ops.append(("add", T([(*arch(a, 2.6, 2.9, -3.3), -4.6) for a in np.linspace(-1.5, 1.5, 7)], [0.7, 0.7]), 0.8))
    for i in range(nt):
        a = (i - (nt - 1) / 2) * (3.0 / nt)
        x, y = arch(a, 2.8, 3.15, -3.5)
        L = 1.25 if i in (nt // 2 - 2, nt // 2 + 1) else 0.95  # the eye teeth are longer
        ops.append(("add", Ellipsoid(P(x, y, -5.7), (tr, tr, L + 0.15), M @ rot_matrix(0, 0, math.degrees(a))), 0.08))
    # lower jaw, hinged behind the cheek arch
    piv = V(0, 0.9, -2.2)
    Rj = rot_matrix(gape, 0, 0)
    J = lambda *p: P(*(piv + Rj @ (V(*p) - piv)))
    TJ = lambda pts, rs, n=5: Tube([J(*q) for q in spline(pts, n)], np.interp(np.linspace(0, 1, n * (len(pts) - 1) + 1), np.linspace(0, 1, len(rs)), rs))
    for s in (-1, 1):
        ops += [("add", TJ([(s * 4.6, 0.9, -2.0), (s * 4.5, 0.6, -4.2), (s * 4.2, -0.2, -6.4)], [0.8, 0.8, 1.0]), 0.3),
                ("add", TJ([(s * 4.4, -0.9, -3.0), (s * 4.3, -0.7, -5.0), (s * 4.1, -0.8, -6.6)], [0.55, 0.75, 1.0]), 0.4),
                ("add", TJ([(s * 4.2, -0.2, -6.5), (s * 3.6, -3.0, -7.2), (s * 2.2, -5.6, -7.6), (0, -6.6, -7.7)], [1.0, 0.95, 0.95, 1.05]), 0.3),
                ("add", TJ([(s * 3.7, -1.8, -6.6), (s * 2.9, -4.4, -6.7), (0, -6.2, -6.7)], [0.65, 0.7, 0.7]), 0.4)]
    ops.append(("add", Ellipsoid(J(0, -6.9, -8.2), (1.5, 0.9, 0.9), M @ Rj), 0.5))
    for i in range(nt):
        a = (i - (nt - 1) / 2) * (3.0 / nt)
        x, y = arch(a, 2.65, 3.0, -3.2)
        ops.append(("add", Ellipsoid(J(x, y, -5.8), (tr, tr, 1.15 if i in (nt // 2 - 2, nt // 2 + 1) else 0.9), M @ Rj @ rot_matrix(0, 0, math.degrees(a))), 0.08))
    return ops


def _small_skull(c, M, s=1.0):
    """A human skull, about 3.6 mm wide."""
    c = V(*c)
    P = lambda *p: c + M @ (s * V(*p))
    E = lambda p, r: Ellipsoid(P(*p), s * V(*r), M)
    ops = [("add", E((0, 0.4, 0.4), (1.75, 2.15, 1.7)), 0.15), ("add", E((0, -1.2, -0.9), (1.15, 0.95, 1.15)), 0.35)]
    for sx in (-1, 1):
        ops.append(("add", Cone(P(sx * 1.0, -1.65, -0.75), P(sx * 1.55, -0.3, -0.65), 0.42 * s, 0.42 * s), 0.2))
    for sx in (-1, 1):
        ops.append(("sub", E((sx * 0.72, -1.75, -0.15), (0.52, 1.0, 0.48)), 0.08))
    ops.append(("sub", E((0, -2.1, -0.95), (0.28, 0.6, 0.4)), 0.05))
    for x in (-0.6, -0.2, 0.2, 0.6):  # gaps between the teeth
        ops.append(("sub", Cone(P(x, -2.15, -1.45), P(x, -2.0, -2.2), 0.1 * s, 0.1 * s), 0.0))
    return ops


def _arm(sh, el, wr, fold):
    """Humerus, radius and ulna. fold: direction the point of the elbow faces."""
    fold = _n(fold)
    ops = [("add", Sphere(sh, 1.75), 0.3)]
    ops += _long_bone(sh, el, 1.0, bow=fold * 0.5, ends=1.75)
    M = _basis(wr - el, fold)
    side = M[:, 0] * 1.05
    ops += [("add", Cone(el + fold * 0.6, el + fold * 1.5 - _n(wr - el) * 0.7, 1.1, 0.85), 0.3)]  # point of the elbow
    ops += _long_bone(el + side * 0.8, wr + side * 0.75, 0.68, bow=side * 0.75, ends=1.55)
    ops += _long_bone(el - side * 0.8, wr - side * 0.75, 0.68, bow=-side * 0.5, ends=1.55)
    return ops


def _hand(wr, fwd, palm, side, curls, spread, thumb, s=1.0):
    """Bony hand. palm: direction the palm faces; side = +-1 puts the thumb on +-(fwd x palm).
    curls: per finger, bend (deg) towards the palm at the knuckle and the two finger joints.
    Returns the ops and the finger tips."""
    M = _basis(fwd, palm)  # columns: across, palm, forward
    A = M[:, 0] * side
    N, F = M[:, 1], M[:, 2]
    ops, tips = [], []
    for i, (u, v) in enumerate(((-1.35, 0.5), (0, 0.4), (1.35, 0.5), (-1.7, 1.75), (-0.6, 1.7), (0.6, 1.7), (1.7, 1.75))):
        ops.append(("add", Ellipsoid(wr + s * (A * u + F * v), s * V(0.95, 0.9, 0.85), M), 0.12))
    k = 0.12
    r0 = config.r_feature(0.6 * s)
    for i in range(4):
        x = 1.5 - i  # index finger first, beside the thumb
        ang = math.radians(spread * x / 1.5)
        d = F * math.cos(ang) + A * math.sin(ang)
        L = s * V(4.9, 3.7, 2.6, 2.2) * (0.95, 1.05, 0.98, 0.8)[i]
        p = wr + s * (A * x * 1.15 + F * 2.2 - N * 0.25)
        bend = 0.0
        for j in range(4):
            if j:
                bend += math.radians(curls[i][j - 1])
            q = p + L[j] * (d * math.cos(bend) + N * math.sin(bend))
            if j < 3:
                r = r0 * (1.0, 0.98, 0.92)[j]
                t = np.linspace(0, 1, 7)
                ops.append(("add", Tube([p + (q - p) * z for z in t], [r * (0.98 + 0.35 * abs(2 * z - 1) ** 3) for z in t]), k))
                ops.append(("add", Sphere(q, r * 1.36), k))
            else:
                ops.append(("add", Cone(p, q, r0 * 1.05, _tip(0.2)), k))  # claw
                tips.append(q)
            p = q
    ta, tb = thumb
    d = _n(F * math.cos(ta) + A * math.sin(ta) + N * 0.35)
    p = wr + s * (A * 1.9 + F * 1.2)
    for j, L in enumerate((3.6, 3.0, 2.4)):
        q = p + d * L * s
        if j < 2:
            ops += [("add", Cone(p, q, r0 * 1.1, r0), k), ("add", Sphere(q, r0 * 1.4), k)]
        else:
            ops.append(("add", Cone(p, q, r0 * 1.05, _tip(0.2)), k))
        p = q
        d = _n(d + tb * N * 0.6 + F * 0.35)
    tips.append(p)
    return ops, tips


def _torso(H):
    """Spine, ribcage and shoulder girdle. Returns ops and the shoulder joints."""
    ops = []
    dense = spline([V(0, 9.5, H - 0.5), V(0, 10.9, H + 5), V(0, 10.8, H + 10.5), V(0, 9.0, H + 16), V(0, 5.2, H + 20.6), V(0, 0.6, H + 22.6), V(0, -2.6, H + 23.6)], 24)
    dense = np.array(dense)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(dense, axis=0), axis=1))])
    at = lambda u: np.array([np.interp(u, s, dense[:, i]) for i in range(3)])
    pitch = 1.75
    n = int(s[-1] / pitch)
    vert = []
    for i in range(n + 1):
        q = at(i * pitch)
        t = _n(at(i * pitch + 0.4) - at(i * pitch - 0.4))
        fwd = _n(np.cross(V(1, 0, 0), t))
        if fwd[1] > 0:
            fwd = -fwd
        vert.append((q, t, fwd))
    ops.append(("add", Tube(list(dense[::3]), [0.95] * len(dense[::3])), 0.1))
    top = n - 4  # last vertebra that carries ribs; the rest are the neck
    for i, (q, t, fwd) in enumerate(vert):
        M = np.stack([V(1, 0, 0), np.cross(t, V(1, 0, 0)), t], 1)
        r = 1.75 - 0.6 * i / n
        ops.append(("add", Ellipsoid(q + fwd * 0.3, (r, r * 0.9, 0.78), M), 0.08))
        L = 2.5 if i <= top else 1.7
        ops.append(("add", Cone(q - fwd * 0.7, q - fwd * (0.8 + L) - t * 0.9, 0.62, config.r_feature(0.42)), 0.15))
        for sx in (-1, 1):
            ops.append(("add", Cone(q, q + V(sx * (r + 0.9), 0, 0) - fwd * 0.6, 0.6, config.r_feature(0.48)), 0.15))
    # sternum
    S0, S1 = V(0, -2.6, H + 17.4), V(0, -0.9, H + 9.0)
    st = [S0 + (S1 - S0) * u - V(0, 0.8 * math.sin(math.pi * u), 0) for u in np.linspace(0, 1, 9)]
    for dx in (-0.55, 0.55):
        ops.append(("add", Tube([p + V(dx, 0, 0) for p in st], [0.95, 0.85, 0.65, 0.7, 0.75, 0.75, 0.7, 0.6, 0.5]), 0.25))
    ops.append(("add", Cone(st[-1], st[-1] + V(0, 0.4, -1.5), 0.6, config.r_feature(0.4)), 0.2))
    W = (4.6, 6.3, 7.5, 8.3, 8.7, 8.8, 8.5, 7.9, 7.0)
    snapped = {(-1, 3): 0.66, (1, 6): 0.6}
    for sx in (-1, 1):
        for j, w in enumerate(W):
            q, t, fwd = vert[top - j]
            fwd = _n(0.3 * fwd + 0.7 * V(0, -0.94, -0.34))  # near-parallel, so the ribs stay apart in front
            t = np.cross(fwd, V(1, 0, 0))
            loc = lambda x, f, u: q + V(sx * x, 0, 0) + fwd * f + t * u
            free = j > 4  # the lower ribs end short of the breastbone
            e = st[min(int(round(0.4 + j * 1.85)), 8)] + V(sx * 0.9, 0, 0)
            D = float((e - q) @ fwd) if not free else 9.6 - 0.9 * (j - 5)
            if free:
                e = loc(w * (0.42 + 0.08 * (j - 5)), D * 0.98, -1.6)
            a = loc(w * 0.99, D * 0.5, -1.0)
            b = loc(w * 0.80, D * 0.84, -1.7)
            if not free:
                b[2] = 0.45 * b[2] + 0.55 * (e[2] - 0.5)
            Q = spline([loc(0.5, -0.3, 0), loc(w * 0.48, -1.35, 0.1), loc(w * 0.88, D * 0.12, -0.45), a, b, e], 7)
            f = snapped.get((sx, j))
            if f:
                Q = Q[:int(len(Q) * f)]
            r = config.r_feature(0.5)
            rs = [r] * len(Q)
            if f:
                rs[-1] = _tip(0.25)
            up = [t * 0.24 * (1 - 0.7 * u ** 2) for u in np.linspace(0, 1, len(Q))]
            ops.append(("add", Tube([p + d for p, d in zip(Q, up)], rs), 0.1))
            ops.append(("add", Tube([p - d for p, d in zip(Q, up)], rs), 0.1))
            ops.append(("add", Sphere(Q[8], r * 1.35), 0.2))  # angle of the rib
    # shoulder blades and collarbones
    sh = {1: V(10.2, 2.4, H + 19.2), -1: V(-10.2, 3.2, H + 21.6)}
    for sx in (-1, 1):
        g = sh[sx] + V(-sx * 1.3, 0.8, 0.2)
        p1 = V(sx * 3.4, 9.2, H + 19.8 + (0.8 if sx < 0 else 0))
        p2 = V(sx * 5.4, 12.9, H + 11.8 + (0.8 if sx < 0 else 0))
        rr = config.r_feature(0.5)
        for a, b, c in ((g, p1, p2),):
            for u in np.linspace(0, 1, 11):  # plate: a fan of overlapping rods
                ops.append(("add", Cone(a, b + (c - b) * u, rr * 1.2, rr), 0.25))
            ops.append(("add", Tube([a, b, c, a], [rr * 1.5, rr * 1.35, rr * 1.35, rr * 1.5]), 0.2))
        out = V(0, 1.1, 0.7)
        acr = sh[sx] + V(sx * 0.3, 0.4, 1.9)
        ops.append(("add", Tube(spline([p1 + (p2 - p1) * 0.22, (g + p1) / 2 + out, acr], 6), np.linspace(0.6, 0.85, 13)), 0.3))
        ops.append(("add", Tube(spline([S0 + V(sx * 1.0, 0, 0.5), S0 + V(sx * 4.2, -0.9, 1.8), (S0 + acr) / 2 + V(sx * 2.2, 0.6, 1.4), acr], 7), [0.95] * 4 + [0.75] * 13 + [0.9] * 5), 0.3))
        ops.append(("add", Sphere(g, 1.3), 0.4))
    # hip bones breaking through the mound
    for sx in (-1, 1):
        ops.append(("add", Tube(spline([V(sx * 1.6, 11.6, H + 3.0), V(sx * 4.4, 12.4, H + 5.6), V(sx * 6.9, 9.8, H + 5.9), V(sx * 7.3, 6.6, H + 4.6), V(sx * 6.3, 5.0, H + 2.4)], 7), [0.8] * 5 + [0.95] * 20 + [0.8] * 4), 0.3))
        for u in np.linspace(0, 1, 9):
            p = V(sx * 4.4, 12.4, H + 5.6) * (1 - u) + V(sx * 7.3, 6.6, H + 4.9) * u + V(sx * 1.2, 0.3, 0) * math.sin(math.pi * u)
            ops.append(("add", Cone(p, V(sx * 3.2, 9.4, H + 0.8), 0.65, 0.8), 0.4))
    return ops, sh


# ------------------------------------------------------------------ props
def _props(G, H, rng):
    ops = []
    zz = lambda x, y: H + G.z(x, y)
    # human skulls: on the mound, and rolled down from it
    for (x, y, yaw, pit, rol, s) in ((-4.6, 3.6, -20, 10, 14, 1.05), (4.4, 3.2, 28, -6, -12, 1.0), (-0.2, 1.2, 4, 14, 8, 1.1),
                                     (-9.4, 6.4, -58, 0, 20, 1.0), (9.6, 7.4, 64, 8, -10, 1.05), (-7.4, 15.2, 215, 6, 0, 1.0),
                                     (2.4, 17.2, 172, 10, 12, 1.05), (8.4, 14.6, 130, 0, -14, 1.0), (-8.6, -2.6, -36, -12, 34, 1.0),
                                     (5.0, -4.6, 18, -4, -24, 1.05), (19.0, 4.2, 40, 0, 26, 1.0)):
        ops += _small_skull((x, y, zz(x, y) + 1.25), rot_matrix(pit, rol, yaw), s)
    # long bones, half sunk
    r = config.r_feature(0.44)
    for (x, y, a, L, lift) in ((-2.6, 4.8, 60, 5.4, 1.5), (2.4, 4.4, -50, 5.6, 1.4), (-7.0, 9.0, 100, 5.0, 1.0), (7.2, 10.4, 75, 5.2, 0.9),
                               (0.4, 14.4, 10, 6.0, 1.0), (-4.6, 13.8, -40, 5.2, 0.8), (5.0, 15.8, 35, 5.0, 0.4), (-12.6, 2.2, 28, 5.4, 0.2),
                               (0.8, -2.8, 15, 5.6, 0.2), (13.6, 11.6, -28, 5.4, 0.2), (-3.8, -7.6, -32, 5.4, 0.1), (-1.8, 19.2, 8, 5.2, 0.1),
                               (17.6, -1.0, 80, 4.8, 0.1)):
        d = V(math.cos(math.radians(a)), math.sin(math.radians(a)), 0) * L / 2
        p, q = V(x, y, 0) - d, V(x, y, 0) + d
        p[2], q[2] = zz(p[0], p[1]) + 0.25 + lift * 0.3, zz(q[0], q[1]) + 0.25
        ops += _long_bone(p, q, r, ends=1.65, k=0.1)
    # rib bones standing in the mound
    for (x, y, a) in ((-6.0, 5.6, 200), (6.4, 5.2, -20), (-6.8, 12.6, 150)):
        c = V(x, y, zz(x, y) - 0.4)
        d = V(math.cos(math.radians(a)), math.sin(math.radians(a)), 0)
        ops.append(("add", Tube([c + d * 1.8 * math.sin(u) * 0.8 + V(0, 0, 3.0 * u / 1.2) for u in np.linspace(0, 1.5, 9)], np.linspace(0.62, r, 9)), 0.1))
    # five-ring gravestone, toppled at the front right
    gx, gy = -14.6, -11.6
    z0 = zz(gx, gy)
    B = lambda c, e, R, rr=0.18: ("add", Box(c, e, rr, R), 0.05)
    R0 = rot_matrix(5, -7, 24)
    c0 = V(gx, gy, z0 + 0.9)
    ops += [B(c0 + R0 @ V(0, 0, -0.6), (3.0, 3.0, 1.0), R0), B(c0 + R0 @ V(0, 0, 1.7), (2.2, 2.2, 1.6), R0)]
    for k in range(4):  # a character cut in each face of the cube (decorative)
        Rk = R0 @ rot_matrix(0, 0, 90 * k)
        for (a, b) in (((-0.7, 2.5), (0.7, 2.5)), ((0, 2.8), (0, 0.8)), ((-0.8, 1.7), (0.8, 1.7)), ((-0.15, 1.6), (-0.8, 0.8)), ((0.15, 1.6), (0.8, 0.8))):
            ops.append(("sub", Cone(c0 + Rk @ V(a[0], -2.25, a[1]), c0 + Rk @ V(b[0], -2.25, b[1]), 0.2, 0.2), 0.0))
    ops.append(("add", Ellipsoid(c0 + R0 @ V(0.2, 0.1, 4.6), (2.05, 2.05, 1.7), R0), 0.05))
    # its fallen roof and finial
    rx, ry = -19.0, -4.8
    R1 = rot_matrix(28, 14, 70)
    c1 = V(rx, ry, zz(rx, ry) + 0.9)
    for u in np.linspace(0, 1, 24):
        e = 2.5 - 1.5 * u ** 0.6
        ops.append(B(c1 + R1 @ V(0, 0, -0.5 + 1.9 * u), (e, e, 0.42), R1, 0.12))
    for a in (45, 135, 225, 315):  # upturned corners
        d = V(math.cos(math.radians(a)), math.sin(math.radians(a)), 0)
        ops.append(("add", Cone(c1 + R1 @ (d * 2.2 + V(0, 0, -0.4)), c1 + R1 @ (d * 3.1 + V(0, 0, 0.35)), 0.6, 0.5), 0.3))
    fx, fy = -10.0, -17.6
    zf = zz(fx, fy)
    ops += [("add", Ellipsoid(V(fx, fy, zf + 0.7), (1.35, 1.35, 1.1), rot_matrix(70, 0, 40)), 0.1),
            ("add", Cone(V(fx - 0.6, fy - 0.5, zf + 0.8), V(fx - 1.7, fy - 1.3, zf + 0.9), 0.95, 0.35), 0.2)]
    # wooden grave slats behind, notched like a small pagoda
    for (x, y, hgt, rx_, ry_, rz_, brk) in ((-15.4, 12.6, 13.0, -6, -9, 26, 0), (-11.8, 16.2, 10.6, 7, 6, 14, 0), (15.6, 14.4, 9.0, -9, 12, -34, 1)):
        M = rot_matrix(rx_, ry_, rz_)
        o = V(x, y, H - 0.8)
        th = config.fdm_pick(0.5, 0.62)
        ops.append(("add", Box(o + M @ V(0, 0, hgt / 2), (1.25, th, hgt / 2), 0.12, M), 0.05))
        if brk:
            for (dx, L) in ((-0.8, 1.7), (0.0, 0.7), (0.75, 1.2)):
                ops.append(("add", Cone(o + M @ V(dx, 0, hgt - 0.4), o + M @ V(dx, 0, hgt + L), th * 0.95, _tip(0.25)), 0.1))
        else:
            ops.append(("add", Cone(o + M @ V(0, 0, hgt - 0.3), o + M @ V(0, 0, hgt + 1.0), th * 1.3, th * 0.9), 0.3))
            for q in (0.9, 2.0, 3.1):
                for sx in (-1, 1):
                    ops.append(("sub", Box(o + M @ V(sx * 1.4, 0, hgt - q), (0.42, 1.0, 0.2), 0.0, M @ rot_matrix(0, sx * 18, 0)), 0.0))
        for q in np.arange(4.6, hgt - 1.6, 1.5):  # brushed characters (decorative)
            for (a, b) in (((-0.5, 0.35), (0.5, 0.35)), ((0, 0.6), (0, -0.45)), ((-0.45, -0.25), (0.45, -0.1))):
                for sy in (-1, 1):
                    ops.append(("sub", Cone(o + M @ V(a[0], sy * (th + 0.05), hgt - q + a[1]), o + M @ V(b[0], sy * (th + 0.05), hgt - q + b[1]), 0.15, 0.15), 0.0))
        for dx in (-0.45, 0.4):
            ops.append(("add", Cone(o + M @ V(dx, 0, 0.6), o + V(dx * 2.6, 0, 0.6), 0.9, 1.1), 0.5))
    # samurai helmet lying at the front
    hx, hy = -2.6, -17.0
    M = rot_matrix(-14, 10, -8)
    c = V(hx, hy, zz(hx, hy) + 0.95)
    ops.append(("add", Ellipsoid(c + M @ V(0, 0, 0.3), (2.1, 2.4, 2.1), M), 0.0))
    for a in range(0, 180, 30):  # ribs of the bowl
        d = V(math.cos(math.radians(a)), math.sin(math.radians(a)), 0)
        ops.append(("add", Tube([c + M @ (V(0, 0, 0.3) + V(2.1, 2.4, 0) * d * math.cos(t) + V(0, 0, 2.1 * math.sin(t))) for t in np.linspace(0.2, math.pi - 0.2, 13)], [0.2] * 13), 0.08))
    ops.append(("add", Sphere(c + M @ V(0, 0, 2.45), 0.5), 0.15))
    for j in range(3):  # neck guard: three flaring lames, open at the face
        rr = 2.3 + 0.42 * j
        ops.append(("add", Tube([c + M @ V(rr * math.sin(t), rr * 1.1 * math.cos(t), 0.2 - 0.55 * j) for t in np.linspace(-2.15, 2.15, 19)], [config.fdm_pick(0.42, 0.52)] * 19), 0.04))
    ops.append(("add", Tube([c + M @ V(2.2 * math.sin(t), -2.75 * math.cos(t), 0.35) for t in np.linspace(-0.9, 0.9, 9)], [0.42] * 9), 0.1))  # peak
    rh = config.r_feature(0.36)
    for sx in (-1, 1):  # crescent crest
        ops.append(("add", Tube(spline([c + M @ V(0, -2.5, 0.9), c + M @ V(sx * 1.6, -2.7, 1.5), c + M @ V(sx * 2.7, -2.6, 2.9), c + M @ V(sx * 3.0, -2.4, 4.8)], 5), np.linspace(0.55, rh, 16)), 0.1))
    # sword stuck in the ground
    sx_, sy_ = -9.6, -7.8
    d = _n(V(-0.22, 0.1, 1.0))
    o = V(sx_, sy_, zz(sx_, sy_) - 0.7)
    Mb = _basis(d, (1.0, 0.45, 0))
    w = config.fdm_pick(0.36, 0.55)
    pts = [o + d * u + Mb[:, 1] * 0.012 * (u - 4) ** 2 for u in np.linspace(0, 8.4, 10)]
    for e in (-0.35, 0.0, 0.35):
        ops.append(("add", Tube([p + Mb[:, 1] * e for p in pts], [w * (0.85 if e else 1.0)] * 10), 0.05))
    g = pts[-1]
    ops += [("add", Ellipsoid(g, (1.25, 1.25, 0.42), Mb), 0.1), ("add", Cone(g, g + d * 4.4 + Mb[:, 1] * 0.35, 0.62, 0.58), 0.1)]
    for u in np.linspace(0.8, 4.0, 6):  # cord wrapping
        ops.append(("add", Ellipsoid(g + d * u + Mb[:, 1] * 0.08 * u, (0.74, 0.74, 0.26), Mb), 0.08))
    # broken stones
    for (x, y, e) in ((-20.6, 3.0, 1.2), (20.2, -4.2, 1.3), (6.0, 20.4, 1.2), (19.6, 9.2, 1.1), (-18.6, 8.0, 0.9), (18.6, -6.4, 0.8), (3.4, 21.2, 0.8), (-5.8, -12.2, 0.8)):
        Rs = rot_matrix(*rng.uniform(-35, 35, 2), rng.uniform(0, 180))
        c = V(x, y, zz(x, y) + 0.25 * e)
        ops.append(("add", Box(c, e * rng.uniform(0.6, 1.0, 3), 0.15, Rs), 0.05))
        ops.append(("add", Box(c + Rs @ V(0.5 * e, 0.2 * e, -0.2 * e), e * rng.uniform(0.5, 0.75, 3), 0.15, Rs @ rot_matrix(25, 20, 35)), 0.05))
    return ops


def build(seed=1810):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    r_out = R_top - 0.2
    ops, sh = _torso(H)
    # left arm: weight on the planted hand; right arm: swinging down over the head
    el, wr = V(17.6, 0.4, H + 11.8), V(13.2, -7.8, H + 4.2)
    ops += _arm(sh[1], el, wr, (0.75, 0.5, 0.0))
    h1, tips = _hand(wr, V(-0.50, -0.86, 0.10), V(0, 0, -1), 1, [(28, 32, 26), (24, 32, 28), (26, 32, 26), (32, 32, 22)], 22.0, (0.6, 0.75))
    ops += h1
    el2, wr2 = V(-18.0, 0.0, H + 27.2), V(-13.4, -7.4, H + 33.6)
    ops += _arm(sh[-1], el2, wr2, (-0.45, 0.5, 0.75))
    h2, _ = _hand(wr2, V(0.12, -0.80, 0.45), V(0.1, -0.35, -1), -1, [(30, 38, 30), (24, 36, 32), (28, 38, 30), (36, 40, 30)], 32.0, (1.05, 0.7))
    ops += h2
    sc = V(0.0, -5.4, H + 26.4)
    Ms = rot_matrix(0, 0, 10) @ rot_matrix(0, -9, 0) @ rot_matrix(-5, 0, 0)
    ops += _skull(sc, Ms)

    G = Ground(seed, r_out, [(t[:2] + 0.5 * (wr[:2] - t[:2]) * 0.5, t[:2]) for t in tips[:4]])
    ops += _props(G, H, rng)

    h = config.vox(0.115)
    f = Field((-R, -R, H - 0.7), (R, R, H + 41.0), h)
    f.apply_ops(ops)
    # weathered bone: fine pitting, only evaluated near the surface
    near = np.nonzero(np.abs(f.d) < 0.35)
    P = [f.lo[k] + f.h * near[k] for k in range(3)]
    f.d[near] += (0.055 * Noise3(0.75, seed + 7)(*P) + 0.05 * Noise3(2.2, seed + 8)(*P)).astype(np.float32)
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - Z).astype(np.float32)
    f.d = np.maximum(f.d, np.where(Z < H + 3.0, np.sqrt(X ** 2 + Y ** 2) - r_out, -1e3)).astype(np.float32)
    # flat stretches of bone need far fewer triangles than the voxel grid gives them
    fig = f.to_manifold().simplify(config.vox(0.008))

    g = Field((-r_out - 0.4, -r_out - 0.4, H - 0.6), (r_out + 0.4, r_out + 0.4, H + 6.5), config.vox(0.16))
    X, Y, Z = g.grid()
    top = H + G(X[:, :, 0], Y[:, :, 0])[:, :, None]
    g.d = np.maximum(np.maximum((Z - top) * 0.8, (H - 0.5) - Z), np.sqrt(X ** 2 + Y ** 2) - r_out).astype(np.float32)
    m = bevel_base(D) + g.to_manifold().simplify(config.vox(0.008)) + fig
    global HEAD_TOP
    HEAD_TOP = float(sc[2] + 6.8 - H)
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), [(round(p.volume(), 2), [round(x, 1) for x in p.bounding_box()]) for p in sorted(parts, key=lambda q: -q.volume())[1:6]])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the skull above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gashadokuro.py",
#  "items": [
#   {"id": "detail:gashadokuro", "name": "Gashadokuro", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 38.5, "preview": "dnd-minis/previews/detail/gashadokuro.jpg", "hp_note": "Undead", "engraved": "Undead",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["grassland", "tomb"],
#     "features": ["bone hands", "emerging from earth", "giant skeleton", "ribcage", "skull"],
#     "origin": ["japanese"],
#     "pose": ["rising from the earth, reaching"],
#     "race": ["gashadokuro"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///

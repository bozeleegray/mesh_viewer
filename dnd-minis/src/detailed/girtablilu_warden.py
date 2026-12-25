"""Girtablilu Warden, Large, 50 mm base: the scorpion-man of Mesopotamian myth, who with his mate guards
the gate of Mount Mashu, where the sun goes in and out; in the Epic of Gilgamesh their glance is death. On the
Babylonian boundary stones he is an archer. Here he mounts the threshold of the gate at full draw, the sting
arched over his cap, with the last man who would not turn back lying under him.

Detail pass (modelled from scratch; it was the townsfolk body on a ball-jointed scorpion with a plain box behind it):
- Scorpion: one swept body (`Plated`) of lapped, granular tergites with three keels over a pleated side membrane;
  legs of keeled podomeres that radiate, the front pair up on the rocks; a square-sectioned keeled tail with
  membrane rings, a pear-shaped vesicle and a hooked sting.
- Archer: a muscled torso turned side-on to the shot, the string drawn to the cheek; a recurved composite bow
  with bound limbs; a quiver on a baldric; armlets, rosette wristlets, and a belt over a kilt of tufted fleece.
- Head: joined brows, wide lidded eyes, hooked nose, a square-cut beard in tiers of ringlets, hair rolled at the
  nape, earrings, and the tall cap of divinity with four pairs of bull's horns.
- Base (rocky): threshold rocks, a boundary stone with the star, moon and sun over lines of cuneiform, a
  bronze-banded cedar gatepost, and the skeleton of an intruder with his shield and an arrow standing in it.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, Sphere, frame, rot_matrix
from detailed.arthro import jointed_ops
from detailed.canine import _n, _smoothstep
from detailed.chuul import Cyl
from detailed.folk import Torus
from detailed.loft import Loft, lock, muscle, no_specks
from detailed.loft import cord as _cord
from detailed.mushhushshu import Swept

META = {"name": "Girtablilu Warden", "diam": 50.0, "size": "L", "height": 30.0, "color": (150, 118, 80)}
TAGS = {"category": "monster", "race": "scorpion-man", "creature_type": "monstrosity", "role": "guardian",
        "weapons": ["bow", "sting"], "gear": ["horned cap", "belt", "arm bands", "quiver", "boundary stone"], "armor": "none",
        "features": ["scorpion body", "beard", "sting", "horned cap", "segmented tail", "fleece kilt"],
        "pose": "mounting a rock at full draw, tail arched to strike"}
TOP = None

# scorpion body, front to back: x, y, z above the base, half width, height above and depth below the line
BODY = [(0, -8.2, 9.6, 3.0, 1.5, 1.5), (0, -6.4, 9.5, 4.3, 2.1, 2.2), (0, -3.6, 9.0, 5.0, 2.4, 2.6), (0, -0.4, 8.3, 5.4, 2.5, 2.8),
        (0, 3.0, 7.7, 5.7, 2.6, 2.9), (0, 6.4, 7.2, 5.4, 2.5, 2.7), (0, 9.4, 7.0, 4.3, 2.3, 2.3), (0, 11.8, 7.1, 2.9, 2.0, 1.9)]
TAIL = [(0, 11.6, 7.2), (0.2, 15.4, 8.9), (0.7, 18.7, 12.7), (1.5, 20.2, 18.0), (2.4, 18.9, 24.0), (3.2, 14.3, 29.6)]
VES, STING = (3.6, 10.5, 32.6), [(3.8, 8.0, 33.6), (3.9, 5.2, 33.7), (3.9, 2.9, 32.3), (3.8, 1.9, 29.8)]
# legs: coxa, then knee, end of the patella, ankle and foot
LEGS = {-1: [((-3.2, -6.6, 8.4), (-8.6, -10.8, 14.6), (-11.6, -13.4, 12.2), (-13.0, -15.0, 6.6), (-13.3, -15.2, 3.75)),
             ((-4.0, -3.8, 7.6), (-11.4, -5.0, 13.4), (-15.2, -5.7, 10.0), (-18.4, -6.4, 2.6), (-20.0, -6.7, 0.25)),
             ((-4.4, -1.0, 7.0), (-11.6, 1.7, 12.6), (-15.4, 3.2, 9.2), (-18.6, 4.4, 2.4), (-20.2, 5.0, 0.25)),
             ((-4.4, 1.6, 6.6), (-10.0, 7.4, 11.6), (-12.8, 9.9, 8.2), (-15.6, 12.2, 2.3), (-16.8, 13.2, 0.25))],
        1: [((3.2, -6.6, 8.4), (9.0, -9.4, 15.0), (12.4, -11.2, 12.8), (14.4, -12.6, 7.6), (15.0, -13.0, 5.1)),
            ((4.0, -3.8, 7.6), (11.6, -4.0, 13.2), (15.4, -4.3, 9.8), (18.7, -4.6, 2.6), (20.4, -4.8, 0.25)),
            ((4.4, -1.0, 7.0), (11.2, 2.9, 12.8), (14.8, 5.0, 9.4), (17.9, 6.9, 2.4), (19.3, 7.7, 0.25)),
            ((4.4, 1.6, 6.6), (8.8, 8.3, 11.8), (11.2, 11.6, 8.4), (13.7, 14.7, 2.3), (14.6, 15.9, 0.25))]}
# archer: the shot runs from the nock N to the grip G
NOCK, GRIP = np.array([-2.5, -6.0, 25.1]), np.array([1.7, -18.2, 24.4])
AIM = _n(GRIP - NOCK)
CHEST_YAW, HEAD_C = 42.0, np.array([-0.1, -5.6, 27.7])


def cord(pts, rs):
    """`loft.cord`, never thinner than 1.1 mm on FDM."""
    return _cord(pts, [config.fdm_pick(r, max(r, 0.55)) for r in rs])


def yaw_of(d):
    """Yaw (degrees) that turns -Y to the horizontal direction d."""
    return math.degrees(math.atan2(d[0], -d[1]))


def limb(ops, *a, **kw):
    """`arthro.jointed_ops` with the radius of each segment on a smooth curve, not straight between five knots."""
    for g in jointed_ops(ops, *a, **kw):
        t = np.linspace(0, 1, 33)
        g.ts, g.rs = t, PchipInterpolator(g.ts, g.rs)(t)


class Plated(Swept):
    """The scorpion's trunk: a carapace, then n lapped tergites, granular and keeled, over pleated flanks."""

    def __init__(self, rows, n, seed):
        super().__init__(rows, (0, 0, 1.0))
        self.n, self.pad, self.noise = n, 0.9, Noise3(0.6, seed)
        self.s0 = 6.0  # the carapace's rear edge

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        d, j, th = self.coords(P)
        near = np.abs(d) < 1.5
        j, th, P = j[near], np.abs(th[near]), P[near]
        s = self.s[j] + ((P - self.c[j]) * self.T[j]).sum(1)
        pitch = (self.s[-1] - self.s0) / self.n
        q = (s - self.s0) / pitch
        p = np.where(q < 0, np.clip(1 + q * 0.35, 0, 1), np.mod(q, 1.0))  # 0 at the front of a plate, 1 at its lip
        lip = p ** 1.5 * (1 - _smoothstep(0.93, 1.0, p))
        back = 1 - _smoothstep(1.32, 1.42, th)  # the plates end in a free edge on the flank
        x = np.abs(P[:, 0])
        keel = sum(np.clip(1 - np.abs(x - c) / 0.3, 0, 1) for c in (0.0, 1.9)) * _smoothstep(0.1, 0.35, p)
        gran = _smoothstep(0.15, 0.5, self.noise(P[:, 0], P[:, 1], P[:, 2]))
        gran *= np.clip(1.6 - 1.6 * p, 0, 1)  # smooth toward the lip
        h = back * (0.1 + 0.62 * lip + config.fdm_pick(0.2, 0.26) * keel + config.fdm_pick(0.12, 0.0) * gran)
        side = _smoothstep(1.4, 1.5, th) * (1 - _smoothstep(2.0, 2.2, th))
        h = h + side * 0.13 * np.sin(q * 6 * math.pi)  # pleats of the membrane
        belly = _smoothstep(2.1, 2.25, th)
        h = h + belly * 0.3 * lip
        d[near] -= h
        return d.reshape(X.shape)


class Rough(Func):
    """prim with a low noise relief."""

    def __init__(self, prim, cell, amp, seed):
        n = Noise3(cell, seed)
        lo, hi = prim.bbox()
        super().__init__(lambda X, Y, Z: prim(X, Y, Z) - amp * n(X, Y, Z), np.asarray(lo) - amp, np.asarray(hi) + amp)


def rock(c, rad, seed, n=15):
    """Faceted boulder: an ellipsoid cut by random planes, strata showing on its sides."""
    c, rad = np.asarray(c, float), np.asarray(rad, float)
    rng = np.random.default_rng(seed)
    N = np.array([_n(v) for v in rng.normal(size=(n, 3))] + [(0, 0, 1.0)])
    off = np.linalg.norm(N * rad, axis=1) * np.r_[rng.uniform(0.7, 0.88, n), 0.8]
    ns = Noise3(1.7, seed + 1)

    def fn(X, Y, Z):
        d = np.full(np.broadcast(X, Y, Z).shape, -99.0)
        for a, o in zip(N, off):
            d = np.maximum(d, a[0] * (X - c[0]) + a[1] * (Y - c[1]) + a[2] * (Z - c[2]) - o)
        w = ns(X, Y, Z)
        return d + 0.16 * w + 0.12 * np.clip(np.sin((Z + 0.25 * X + 0.5 * w) * 3.6) - 0.5, 0, 1)
    return Func(fn, c - rad, c + rad)


# ------------------------------------------------------------------ the scorpion
def scorpion_ops(H):
    Z = lambda q: np.asarray(q, float) + (0, 0, H)  # noqa: E731
    rf, fp = config.r_feature, config.fdm_pick
    ops = [("add", Plated([(x, y, z + H, *r) for x, y, z, *r in BODY], 7, 71), 0.0)]
    for s in (-1, 1):  # side eyes in a row on the carapace's front corner; stubs of the palps
        for k in range(3):
            ops.append(("add", Sphere(Z((s * (3.3 + 0.35 * k), -7.7 + 0.75 * k, 10.7 + 0.05 * k)), 0.36), 0.05))
        ops.append(("add", cord([Z((s * 1.3, -8.2, 8.9)), Z((s * 1.6, -9.8, 8.8)), Z((s * 1.5, -10.8, 8.3))], [1.05, 1.1, 0.85]), 0.25))
        for dx, dz in ((0.45, 0.15), (-0.4, -0.35)):  # two short fingers to each jaw
            ops.append(("add", cord([Z((s * 1.5, -10.6, 8.3)), Z((s * (1.5 + dx), -11.6, 7.9 + dz)), Z((s * (1.45 + dx * 0.4), -12.2, 7.1 + dz))], [0.6, 0.48, 0.32]), 0.08))
        # comb organs under the body
        ops.append(("add", cord([Z((s * 0.8, 2.0, 5.0)), Z((s * 3.0, 3.4, 4.4)), Z((s * 5.0, 5.4, 4.2))], [0.6, 0.6, 0.5]), 0.2))
    # legs
    for s, legs in LEGS.items():
        for i, leg in enumerate(legs):
            a, k, p, t, f = (Z(q) for q in leg)
            c = a + (k - a) * 0.27 + (0, 0, -0.7)
            out = _n(((k - a)[0], (k - a)[1], 0))
            m = f + (t - f) * 0.45
            limb(ops, [a, c, k, p, t, m, f], [(1.35, 1.4, 1.15, 0.5), (1.0, 1.5, 1.05, 0.42), (0.95, 1.2, 0.92, 0.45), (0.8, 0.95, 0.72, 0.35), (0.62, 0.66, 0.58, 0.5), (0.52, 0.56, 0.48, 0.5)],
                        up=(0, 0, 1.0), flat=[1.0, 0.8, 0.82, 0.85, 0.95, 1.0], k_base=0.5, keels=fp([0, 4, 4, 2, 0, 0], 0), keel_amp=0.2)
            si = np.cross(out, (0, 0, 1.0))
            for q0, u in ((k, 0.75), (p, 0.6)):  # spurs over the knee and shin joints
                ops.append(("add", Cone(q0 + (0, 0, u * 0.6), q0 + out * 0.8 + (0, 0, u * 1.75), 0.45, rf(0.28)), 0.12))
            for w in (-1, 1):  # paired claws
                ops.append(("add", cord([f + (0, 0, 0.15), f + out * 0.75 + si * w * 0.5 + (0, 0, 0.2), f + out * 1.3 + si * w * 0.75 - (0, 0, 0.45)], [0.45, 0.4, rf(0.28)]), 0.08))
            if not config.FDM:  # bristles down the shin
                for u in (0.25, 0.5, 0.75):
                    q = p + (t - p) * u + out * 0.55
                    ops.append(("add", Cone(q, q + out * 0.8 - (0, 0, 0.35), 0.32, 0.26), 0.05))
    # tail
    T = [Z(q) for q in TAIL]
    dors = lambda i: np.cross((1.0, 0, 0), T[i + 1] - T[i]) * 1.0  # noqa: E731
    prof = [(2.0, 2.25, 2.0, 0.55), (1.9, 2.15, 1.95, 0.55), (1.85, 2.1, 1.85, 0.55), (1.75, 2.0, 1.75, 0.55), (1.65, 1.95, 1.6, 0.5)]
    limb(ops, T, prof, up=dors, flat=0.94, k_base=0.6, k_rest=0.05, keels=4, keel_amp=fp(0.24, 0.26), square=3.2, keel_phase=math.pi, membrane=0.95)
    for i in range(5):
        a, b = T[i], T[i + 1]
        d = _n(b - a)
        o = _n(dors(i))
        si = np.cross(d, o)
        if i:
            ops.append(("add", Torus(a, _n(d + _n(a - T[i - 1])), prof[i][0] * 0.8, 0.42), 0.15))
        L, r = np.linalg.norm(b - a), prof[i][1]
        for sg in (-1, 1):  # teeth along the two upper keels, the last the largest
            for u, h in ((0.24, 0.35), (0.42, 0.45), (0.6, 0.55), (0.79, 0.85)):
                q = a + d * L * u + (o * 0.72 + si * sg * 0.72) * r * 0.98
                ops.append(("add", Cone(q, q + (o * 0.8 + si * sg * 0.45) * h + d * h * 0.7, fp(0.4, 0.55), rf(0.28)), 0.1))
        for sg in (-1, 1):  # granules along the two lower keels
            for u in np.linspace(0.2, 0.84, fp(7, 4)):
                q = a + d * L * u + (-o * 0.76 + si * sg * 0.76) * r * (0.9 + 0.12 * math.sin(math.pi * u))
                ops.append(("add", Sphere(q, fp(0.36, 0.55)), 0.08))
        if not config.FDM:
            q = [a + d * L * u - o * r * 0.94 * (0.9 + 0.1 * math.sin(math.pi * u)) for u in (0.18, 0.5, 0.84)]
            ops.append(("add", cord(q, [0.28, 0.34, 0.28]), 0.1))
    # sting
    V, S = Z(VES), [Z(q) for q in STING]
    d5 = _n(V - T[-1])
    ops += [("add", Loft([(*T[-1], 1.0, 1.0, 1.0), (*(T[-1] + d5 * 1.6), 1.9, 1.8, 1.9), (*V, 2.45, 2.3, 2.5), (*S[0], 1.6, 1.5, 1.7), (*S[1], 0.95, 0.9, 0.95), (*S[2], 0.68, 0.65, 0.65), (*S[3], rf(0.28), rf(0.28), rf(0.28))], (0, 0, 1.0), n=26, cap=0.8), 0.25),
            ("add", Cone(V + (0, -2.2, -1.3), V + (0, -3.4, -2.6), 0.7, rf(0.3)), 0.3)]  # tooth under the sting
    if not config.FDM:
        rng = np.random.default_rng(3)
        for q in rng.normal(size=(46, 3)):
            q = _n(q)
            ops.append(("add", Sphere(V + (0, 0.4, 0) + q * (2.35, 2.2, 2.3), 0.3), 0.1))
    return ops


# ------------------------------------------------------------------ the archer
def chest_frame(yaw=CHEST_YAW):
    """Columns: his left, his back, up; the chest faces his right of the line of the body."""
    return rot_matrix(0, 0, -yaw)


def arm(sh, el, wr, bulge):
    """Deltoid, upper arm and forearm as muscles over a tapered core."""
    u, f = _n(el - sh), _n(wr - el)
    n = _n(np.cross(np.cross(u, f), u)) if np.linalg.norm(np.cross(u, f)) > 0.15 else np.array([0, 0, 1.0])
    L, M = np.linalg.norm(el - sh), np.linalg.norm(wr - el)
    return [("add", cord([sh, sh + u * L * 0.5, el], [1.35, 1.2, 1.0]), 0.5),
            ("add", muscle(sh - u * 1.1 + (0, 0, 0.35), sh + u * L * 0.52 + (0, 0, 0.25), 1.75, 1.7), 0.4),
            ("add", muscle(sh + u * L * 0.3 + n * 0.5, el + n * 0.3, 1.05 * bulge, 1.0 * bulge), 0.25),
            ("add", muscle(sh + u * L * 0.25 - n * 0.6, el - u * 0.4 - n * 0.3, 1.1, 1.0), 0.25),
            ("add", cord([el, el + f * M * 0.3, wr], [1.0, 1.15, 0.72]), 0.3),
            ("add", muscle(el - u * 0.4 + n * 0.25, el + f * M * 0.62 + n * 0.2, 0.85, 0.85), 0.25),
            ("add", muscle(el + f * 0.1 - n * 0.3, el + f * M * 0.6 - n * 0.3, 0.85, 0.75), 0.25)]


def bracelets(sh, el, wr):
    rf = config.r_feature
    u, f = _n(el - sh), _n(wr - el)
    q = sh + (el - sh) * 0.66
    ops = [("add", Torus(q + u * k, u, 1.28, rf(0.32)), 0.08) for k in (-0.35, 0.35)]
    w = wr - f * 0.5
    ops += [("add", Torus(w + f * k, f, 0.85, rf(0.32)), 0.08) for k in (-0.4, 0.35)]
    side = _n(np.cross(f, (0, 0, 1.0)))
    for sg in (-1, 1):  # rosette
        c = w + side * sg * 1.1
        ops.append(("add", Ellipsoid(c, (0.75, 0.75, 0.35), np.stack(frame(side), 1)), 0.05))
        ops.append(("add", Sphere(c + side * sg * 0.3, 0.32), 0.03))
    return ops


def torso_ops(H):
    R = chest_frame()
    Rw = chest_frame(20)
    C = np.array([0.0, -4.0, 19.6 + H])
    P = lambda *q: C + R @ np.asarray(q, float)  # noqa: E731
    W = lambda *q: np.array([0, -4.2, 14.2 + H]) + Rw @ np.asarray(q, float)  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(*q), rad, R if rr is None else R @ rr)  # noqa: E731
    fp = config.fdm_pick
    ops = [("add", Ellipsoid(W(0, 0.2, -2.0), (3.3, 2.7, 2.8), Rw), 0.0), ("add", Ellipsoid(W(0, 0, 1.0), (2.8, 2.1, 3.4), Rw), 0.8),
           ("add", E((0, 0, 0.2), (3.6, 2.35, 3.4)), 0.9), ("add", E((0, 0.3, 2.2), (4.0, 1.8, 1.4)), 0.8),
           ("add", Cone(P(0, 0.2, 2.6), HEAD_C + (0.2, 0.7, H - 1.5), 1.55, 1.3), 0.5)]
    for s in (-1, 1):
        ops += [("add", E((s * 1.8, -1.75, 1.3), (1.95, 0.95, 1.35), rot_matrix(12, 0, s * 14)), 0.18),  # pectorals
                ("add", E((s * 2.95, 0.7, -0.6), (1.1, 1.6, 2.9), rot_matrix(0, s * 14, 0)), 0.4),  # flank of the back
                ("add", E((s * 1.9, 1.75, 1.2), (1.3, 0.75, 1.5), rot_matrix(0, 0, s * -12)), 0.2),  # shoulder blade
                ("add", cord([P(s * 0.55, 1.95, -4.4), P(s * 0.6, 2.2, -1.6), P(s * 0.6, 2.0, 1.4)], [0.65, 0.65, 0.5]), 0.25),
                ("add", cord([HEAD_C + (0, 0.8, H - 1.8), P(s * 1.5, 0.5, 3.2), P(s * 3.7, 0.4, 2.7)], [0.95, 0.95, 0.6]), 0.4),  # trapezius
                ("add", cord([P(s * 0.4, -1.5, 2.75), P(s * 2.0, -1.55, 3.05), P(s * 3.6, -0.6, 2.9)], [0.42, 0.4, 0.38]), 0.2),  # collarbone
                ("sub", Sphere(P(s * 2.1, -2.75, 0.75), fp(0.12, 0.05)), 0.03), ("add", Sphere(P(s * 2.1, -2.62, 0.75), 0.24), 0.05)]
        for k in range(3):  # ribs under the arm, belly
            ops.append(("add", cord([P(s * (3.3 - 0.15 * k), -0.6, -0.7 - 0.85 * k), P(s * (2.7 - 0.2 * k), -1.65, -1.25 - 0.85 * k)], [0.3, 0.26]), 0.4))
            ops.append(("add", Ellipsoid(P(s * 0.78, -2.0 + 0.1 * k, -0.9 - 1.2 * k), (0.78, 0.5, 0.58), R), 0.14))
    # baldric from his right shoulder to the left hip, plaque on the chest
    path = [(-2.6, 0.6, 3.75), (-2.3, -1.3, 3.1), (-1.2, -2.75, 1.5), (0.6, -2.7, -0.7), (2.3, -1.75, -3.0), (3.0, 0.2, -3.6), (2.0, 2.2, -2.0), (0.0, 2.75, 0.8), (-1.8, 2.1, 3.0), (-2.6, 0.6, 3.75)]
    ops.append(("add", Loft([(*P(*q), 0.38, 0.72, 0.72) for q in path], R @ _n((1.0, 0.0, 1.1)), n=44, blade=True), 0.06))
    return ops, P, R


def quiver_ops(P, R):
    rf, fp = config.r_feature, config.fdm_pick
    a, b = P(1.6, 4.0, -4.2), P(-2.4, 4.1, 3.6)
    d = _n(b - a)
    u, v, _ = frame(d)
    ops = [("add", Cyl(a, b, 1.15, 1.5), 0.1), ("add", Ellipsoid(a, (1.2, 1.2, 0.8), np.stack([u, v, d], 1)), 0.1),
           ("add", Cone(P(0, 1.6, 0), P(-0.3, 3.4, 0), 1.0), 0.3)]
    for t in (0.06, 0.3, 0.7, 0.97):
        ops.append(("add", Torus(a + (b - a) * t, d, 1.15 + 0.35 * t, rf(0.3)), 0.08))
    for i in range(6):  # bosses round the middle
        g = 2 * math.pi * i / 6
        ops.append(("add", Sphere(a + (b - a) * 0.5 + (u * math.cos(g) + v * math.sin(g)) * 1.3, 0.5), 0.05))
    for i in range(4):
        g = 2 * math.pi * i / 4 + 0.4
        o = u * math.cos(g) + v * math.sin(g)
        s0 = b + o * 0.75 - d
        t0 = b + o * 1.0 + d * (2.6 + 0.35 * (i % 2))
        ops.append(("add", Cone(s0, t0, rf(0.34)), 0.05))
        for k in range(3):
            w = _n(np.cross(d, o)) * math.cos(2 * math.pi * k / 3) + o * math.sin(2 * math.pi * k / 3)
            m = t0 - d * 0.75
            ops.append(("add", Loft([(*(m - d * 0.8 + w * 0.2), fp(0.28, 0.5), 0.3, 0.3), (*(m + w * 0.45), fp(0.28, 0.5), 0.55, 0.55), (*(m + d * 0.8 + w * 0.5), fp(0.28, 0.5), 0.35, 0.35)], w, blade=True), 0.04))
    return ops


def kilt_ops(H):
    """Studded belt over four tiers of fleece tufts, falling over the front of the carapace."""
    C = np.array([0, -4.1, H])
    rf = config.r_feature
    ops = [("add", Loft([(0, -4.1, H + 13.4, 3.0, 2.5, 2.5), (0, -4.1, H + 11.8, 3.5, 3.2, 3.1), (0, -4.0, H + 9.8, 4.0, 3.9, 3.9)], (0, 1.0, 0), cap=0.3), 0.5)]
    for tier, (z, a, b, n, L) in enumerate(((9.9, 4.2, 4.1, 18, 2.3), (10.95, 3.95, 3.8, 17, 2.3), (12.0, 3.65, 3.4, 16, 2.3), (13.0, 3.3, 2.9, 15, 2.2))):
        for i in range(n):
            g = 2 * math.pi * (i + 0.5 * (tier % 2)) / n
            o = np.array([math.sin(g), -math.cos(g), 0])
            q = C + (o[0] * a, o[1] * b, z)
            side = np.array([math.cos(g), math.sin(g), 0])
            ops.append(("add", lock(q, _n(o * 0.6 - (0, 0, 1.0)), L, 0.7, side, _n(o * 0.75 - (0, 0, 0.8)), t=0.55, wob=0.0), 0.03))
    B = lambda g, z, k=0.0: C + (math.sin(g) * (3.3 + k), -math.cos(g) * (2.75 + k), z)  # noqa: E731
    for z in (13.3, 14.7):
        ops.append(("add", cord([B(g, z) for g in np.linspace(0, 2 * math.pi, 21)], [0.36] * 21), 0.08))
    ops.append(("add", Loft([(0, -4.1, H + 13.2, 3.25, 2.7, 2.7), (0, -4.1, H + 14.8, 3.2, 2.65, 2.65)], (0, 1.0, 0), cap=0.1), 0.1))
    for i in range(14):
        ops.append(("add", Sphere(B(2 * math.pi * i / 14, 14.0, 0.25), 0.55), 0.05))
    # sash end hanging in front, fringed
    ops.append(("add", Loft([(0.6, -7.0, H + 13.6, 0.4, 0.8, 0.8), (0.8, -8.1, H + 11.6, 0.42, 0.95, 0.95), (0.9, -9.0, H + 9.0, 0.42, 1.1, 1.1)], (1.0, 0, 0), blade=True), 0.1))
    for k in (-0.75, 0.0, 0.75):
        ops.append(("add", Cone((0.9 + k, -9.0, H + 9.0), (0.9 + k * 1.15, -9.25, H + 7.4), 0.42, 0.36), 0.05))
    return ops


def head_ops(H):
    s = 1.17
    R = rot_matrix(3, 0, yaw_of(AIM))
    C = HEAD_C + (0, 0, H)
    P = lambda *q: C + s * (R @ np.asarray(q, float))  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(*q), np.asarray(rad, float) * s, R if rr is None else R @ rr)  # noqa: E731
    K = lambda pts, rs: cord([P(*p) for p in pts], [r * s for r in rs])  # noqa: E731
    rf, fp = config.r_feature, config.fdm_pick
    ops = [("add", E((0, 0.1, 0.5), (1.6, 1.85, 1.75)), 0.0), ("add", E((0, -0.75, -0.75), (1.25, 1.1, 1.35)), 0.4)]
    for x in (-1, 1):
        ops += [("sub", E((x * 0.68, -1.75, 0.22), (0.55, 0.42, 0.36)), 0.12),
                ("add", E((x * 0.68, -1.32, 0.2), (0.45, 0.36, 0.32)), 0.03), ("sub", Sphere(P(x * 0.66, -1.72, 0.2), fp(0.12, 0.1)), 0.02),
                ("add", K([(x * 0.18, -1.68, 0.12), (x * 0.65, -1.72, 0.5), (x * 1.22, -1.3, 0.2)], [0.13, 0.17, 0.13]), 0.05),
                ("add", K([(x * 0.18, -1.68, 0.1), (x * 0.68, -1.66, -0.12), (x * 1.22, -1.3, 0.18)], [0.12, 0.14, 0.12]), 0.05),
                ("add", K([(0, -1.95, 0.72), (x * 0.6, -1.88, 1.0), (x * 1.3, -1.35, 0.8), (x * 1.6, -0.9, 0.35)], [0.22, 0.27, 0.23, 0.16]), 0.06),  # joined brows
                ("add", E((x * 0.9, -1.2, -0.45), (0.5, 0.45, 0.4)), 0.2), ("add", E((x * 0.3, -2.0, -0.45), (0.24, 0.3, 0.22)), 0.08),
                ("add", E((x * 1.62, 0.15, 0.1), (0.26, 0.45, 0.62)), 0.08), ("add", Torus(P(x * 1.72, 0.05, -0.95), R[:, 1], 0.42 * s, rf(0.27)), 0.04),
                ("add", K([(0.0, -2.12, -0.75), (x * 0.6, -1.98, -0.88), (x * 1.15, -1.6, -1.15), (x * 1.35, -1.35, -0.95)], [0.24, 0.27, 0.22, 0.17]), 0.06)]
    ops += [("add", K([(0, -1.7, 0.75), (0, -2.15, 0.05), (0, -2.42, -0.4)], [0.24, 0.3, 0.33]), 0.1), ("add", E((0, -1.95, -1.2), (0.45, 0.25, 0.18)), 0.05)]
    # beard: tiers of ringlets, the bottom one cut square
    ops += [("add", Box(P(0, -1.35, -2.9), np.array([1.35, 0.62, 1.75]) * s, 0.35 * s, R @ rot_matrix(-9, 0, 0)), 0.3), ("add", E((0, -0.8, -1.4), (1.6, 1.15, 0.9)), 0.3)]
    r = fp(0.29, 0.36)
    for i in range(5):
        n = fp(6, 5)
        z = -1.62 - 0.68 * i
        for k in np.linspace(-1, 1, n):
            y = -1.95 + 0.42 * k * k - 0.05 * i
            ops.append(("add", Sphere(P(k * 1.3, y, z), r * s), 0.03))
            if not config.FDM:
                ops.append(("sub", Sphere(P(k * 1.3, y - 0.3, z), 0.1), 0.02))
        for x in (-1, 1):
            ops.append(("add", Sphere(P(x * 1.42, -1.05 + 0.05 * i, z + 0.1), r * s), 0.03))
            if i < 2:
                ops.append(("add", Sphere(P(x * (1.5 + 0.08 * i), -0.75, z + 1.2 - i * 0.05), r * s), 0.03))
    # hair combed back into a roll at the nape
    for g in np.linspace(-75, 75, fp(11, 8)):
        a = math.radians(g)
        sx, cy = math.sin(a), math.cos(a)
        ops.append(("add", K([(1.55 * sx, 0.3 + 1.6 * cy, 1.2), (1.75 * sx, 0.35 + 1.75 * cy, 0.0), (1.7 * sx, 0.5 + 1.75 * cy, -1.2)], [0.3, 0.34, 0.3]), 0.1))
    ops.append(("add", K([(-1.9, 0.6, -1.5), (-1.2, 2.0, -1.7), (0, 2.45, -1.75), (1.2, 2.0, -1.7), (1.9, 0.6, -1.5)], [0.55, 0.8, 0.85, 0.8, 0.55]), 0.15))
    for x in np.linspace(-1.7, 1.7, fp(7, 5)):
        ops.append(("add", Sphere(P(x, 2.95 - 0.42 * x * x, -1.75), 0.42 * s), 0.06))
    # cap of divinity: a tall cap, four pairs of horns meeting over the brow
    ops += [("add", Loft([(*P(0, 0.25, 1.1), 1.85 * s, 1.95 * s, 1.95 * s), (*P(0, 0.3, 2.6), 1.7 * s, 1.75 * s, 1.75 * s), (*P(0, 0.35, 4.3), 1.35 * s, 1.35 * s, 1.35 * s), (*P(0, 0.4, 5.3), 0.9 * s, 0.9 * s, 0.9 * s)], R @ np.array([0, -1.0, 0]), cap=0.5), 0.1),
            ("add", Sphere(P(0, 0.42, 6.1), 0.62 * s), 0.15), ("add", Torus(P(0, 0.4, 5.6), R[:, 2], 0.6 * s, rf(0.28)), 0.06), ("add", Torus(P(0, 0.22, 1.25), R[:, 2], 1.88 * s, 0.36), 0.08)]
    for lv in range(4):
        z, rad = 1.95 + 0.86 * lv, 1.88 - 0.17 * lv
        for x in (-1, 1):
            pts = []
            for u in np.linspace(0, 1, 7):
                g = math.radians(150 - 136 * u)
                bul = rad + 0.12 + 0.28 * math.sin(math.pi * u)
                pts.append((x * bul * math.sin(g), 0.3 - bul * math.cos(g), z - 0.3 * math.sin(math.pi * u) + 0.75 * u ** 4))
            ops.append(("add", K(pts, [0.3, 0.36, 0.38, 0.36, 0.33, 0.29, 0.25]), 0.05))
    return ops, P(0, 0.2, 2.2)[2]


def hand_ops(c, axis, back, wrist, s=1.0):
    """Fist closed round `axis` through c; `back`: from the axis toward the wrist."""
    ax = _n(axis)
    b = _n(back - (back @ ax) * ax)
    n = np.cross(ax, b)
    ops = [("add", Ellipsoid(c + b * 0.55, (0.8 * s, 0.95 * s, 1.25 * s), np.stack([n, b, ax], 1)), 0.2), ("add", Cone(wrist, c + b * 0.6, 0.72, 0.75), 0.3)]
    for k in range(4):
        z = ax * (k - 1.5) * 0.6
        pts = [c + z + b * 0.5 + n * 0.8, c + z - b * 0.35 + n * 0.72, c + z - b * 0.72 - n * 0.05, c + z - b * 0.25 - n * 0.7]
        ops.append(("add", cord(pts, [0.33, 0.35, 0.34, 0.3]), 0.05))
    ops.append(("add", cord([c + b * 0.5 - n * 0.8 + ax * 0.6, c - n * 0.95 + ax * 0.95, c - b * 0.6 - n * 0.5 + ax * 1.05], [0.36, 0.36, 0.3]), 0.08))
    return ops


def bow_ops(H):
    rf, fp = config.r_feature, config.fdm_pick
    N, G = NOCK + (0, 0, H), GRIP + (0, 0, H)
    up = _n(np.array([0.16, 0, 1.0]) - AIM * (AIM @ np.array([0.16, 0, 1.0])))
    B = lambda u, w: G + up * u + AIM * w  # noqa: E731
    ops = []
    for s in (-1, 1):
        prof = [(0, 0.0, 0.62), (1.5, 0.25, 0.6), (3.0, 0.35, 0.62), (4.7, -0.5, 0.6), (6.0, -1.9, 0.52), (6.9, -2.9, 0.46), (7.9, -3.0, 0.42), (8.5, -2.3, 0.4)]
        ops.append(("add", cord([B(s * u, w) for u, w, _ in prof], [r for _, _, r in prof]), 0.08))
        for u, w, t in ((1.75, 0.27, 0.62), (2.2, 0.32, 0.62), (4.5, -0.38, 0.62), (6.5, -2.5, 0.5)):  # sinew bindings
            ops.append(("add", Torus(B(s * u, w), _n(up * s - AIM * (0.0 if u < 3 else 0.9)), t, rf(0.27)), 0.05))
        ops.append(("add", Cone(B(s * 7.4, -3.2), N, fp(0.3, 0.52)), 0.03))
        ops.append(("add", Sphere(B(s * 7.4, -3.1), 0.6), 0.08))
    # arrow, resting on the grip
    ops.append(("add", Cone(N - AIM * 0.5, G + AIM * 2.0, fp(0.34, 0.52)), 0.03))
    ti = G + AIM * 2.0
    u, v, _ = frame(AIM)
    ops.append(("add", Loft([(*(ti - AIM * 0.3), 0.4, 0.5, 0.5), (*(ti + AIM * 0.7), 0.42, 0.95, 0.95), (*(ti + AIM * 2.2), rf(0.28), rf(0.28), rf(0.28))], up, blade=True), 0.05))
    for k in range(3):
        g = 2 * math.pi * k / 3 + 0.5
        w = u * math.cos(g) + v * math.sin(g)
        q = N + AIM * 1.7
        ops.append(("add", Loft([(*(q - AIM * 0.9 + w * 0.5), fp(0.28, 0.5), 0.5, 0.5), (*(q + w * 0.5), fp(0.28, 0.5), 0.55, 0.55), (*(q + AIM * 1.2 + w * 0.25), fp(0.28, 0.5), 0.25, 0.25)], w, blade=True), 0.04))
    return ops, up


def archer_ops(H):
    """Returns (body masses, details)."""
    body, P, R = torso_ops(H)
    fine = quiver_ops(P, R)
    N, G = NOCK + (0, 0, H), GRIP + (0, 0, H)
    bow, up = bow_ops(H)
    shL, shR = P(4.5, 0.1, 2.0), P(-4.4, 0.4, 2.1)
    wrL = G - AIM * 1.7 + (0.25, 0, -0.15)
    elL = (shL + wrL) / 2 + (0.45, 0, -0.55)
    wrR = N - AIM * 1.35 + (-0.35, 0, 0.0)
    m = (shR + wrR) / 2
    d = wrR - shR
    o = np.array([-1.0, 0.25, 0.12])
    o = _n(o - d * (o @ d) / (d @ d))
    elR = m + o * math.sqrt(max(1.0, 5.3 ** 2 - (d @ d) / 4))
    body += arm(shL, elL, wrL, 1.0) + arm(shR, elR, wrR, 1.25)
    fine += bracelets(shL, elL, wrL) + bracelets(shR, elR, wrR)
    fine += bow + hand_ops(G, up, -AIM, wrL)
    # drawing hand: fingers hooked round the string at the nock
    side = _n(np.cross(AIM, up))
    fine += [("add", Ellipsoid(N - AIM * 0.75 - side * 0.15, (0.75, 1.0, 1.1), np.stack([side, AIM, up], 1)), 0.2), ("add", Cone(wrR, N - AIM * 0.8, 0.72, 0.72), 0.3)]
    for k in (-1.05, -0.4, 0.45, 1.05):
        q = N + up * k * 0.85
        fine.append(("add", cord([q - AIM * 0.7 - side * 0.7, q + AIM * 0.25 - side * 0.65, q + AIM * 0.45 + side * 0.05, q - AIM * 0.15 + side * 0.4], [0.34, 0.34, 0.33, 0.3]), 0.05))
    h, top = head_ops(H)
    return body, kilt_ops(H) + h + fine, top


# ------------------------------------------------------------------ the gate of Mashu
def stele_ops(c, yaw):
    """Boundary stone: rounded top, star, moon and sun over ruled lines of cuneiform, on both faces."""
    M = rot_matrix(0, 0, yaw)
    P = lambda *q: np.asarray(c, float) + M @ np.asarray(q, float)  # noqa: E731
    rf, fp = config.r_feature, config.fdm_pick
    w, t = 3.0, 1.35
    ops = [("add", Rough(Box(P(0, 0, 5.4), (w, t, 5.8), 0.45, M), 1.4, 0.12, 9), 0.0), ("add", Rough(Ellipsoid(P(0, 0, 10.6), (w, t, 2.9), M), 1.4, 0.12, 9), 0.25), ("add", rock(P(0, 0, 0.2), (4.2, 2.6, 1.6), 31), 0.2)]
    rng = np.random.default_rng(4)
    for f in (-1, 1):
        y = f * (t + 0.02)
        nrm = M @ np.array([0, f, 0.0])
        for zc in (8.3, 5.6):  # register lines
            ops.append(("add", Cone(P(-w + 0.4, y, zc), P(w - 0.4, y, zc), rf(0.3)), 0.05))
        # star of Ishtar, crescent of Sin, sun of Shamash
        y1 = f * (t - 0.1)
        for k in range(8):
            a = math.pi * k / 4
            ops.append(("add", Cone(P(0, y1, 11.9), P(0.95 * math.sin(a), y1, 11.9 + 0.95 * math.cos(a)), fp(0.36, 0.42), rf(0.28)), 0.03))
        ops.append(("add", cord([P(-1.6 + 0.95 * math.sin(a), y1 + f * 0.1, 10.1 - 0.95 * math.cos(a)) for a in np.linspace(-1.9, 1.9, 7)], [0.28, 0.36, 0.42, 0.45, 0.42, 0.36, 0.28]), 0.04))
        ops += [("add", Torus(P(1.5, y, 9.9), nrm, 0.95, rf(0.28)), 0.04), ("add", Sphere(P(1.5, y1, 9.9), 0.5), 0.03)]
        for k in range(4):
            a = math.pi * k / 2
            ops.append(("add", Cone(P(1.5, y, 9.9), P(1.5 + 0.9 * math.sin(a), y, 9.9 + 0.9 * math.cos(a)), 0.3), 0.03))
        # middle register: altar with the spade of Marduk, and the stylus of Nabu
        for x in (-1.45, 1.45):
            ops += [("add", Box(P(x, y, 6.35), (0.85, 0.3, 0.45), 0.08, M), 0.03), ("add", Cone(P(x, y, 6.6), P(x, y, 7.8), rf(0.32)), 0.03)]
        ops.append(("add", Loft([(*P(-1.45, y, 7.2), 0.3, 0.3, 0.3), (*P(-1.45, y, 7.8), 0.3, 0.6, 0.6)], M[:, 0], blade=True), 0.03))
        ops.append(("add", Box(P(1.45, y, 7.6), (0.7, 0.3, 0.25), 0.08, M), 0.03))
        for zc in (4.7, 3.7, 2.7):  # wedges
            x = -w + 0.75
            while x < w - 0.6:
                tilt = rng.choice([0.0, 0.0, 0.9])
                dx, dz = 0.55 * math.sin(tilt), 0.55 * math.cos(tilt)
                ops.append(("sub", Cone(P(x, y, zc + dz * 0.6), P(x + dx, y + f * 0.12, zc - dz * 0.6), fp(0.26, 0.32), 0.1), 0.02))
                x += fp(0.72, 0.95)
    ops.append(("sub", rock(P(3.5, 0, 12.3), (1.5, 2.6, 1.6), 5), 0.1))  # broken corner
    return ops


def post_ops(a, b):
    """Fallen cedar gatepost bound in bronze, snapped at the near end."""
    d = _n(b - a)
    u, v, _ = frame(d)
    L = np.linalg.norm(b - a)
    r = 1.45

    def wood(X, Y, Z):
        q = [X - a[0], Y - a[1], Z - a[2]]
        s = sum(q[k] * d[k] for k in range(3))
        x, y = sum(q[k] * u[k] for k in range(3)), sum(q[k] * v[k] for k in range(3))
        th = np.arctan2(y, x)
        rr = np.sqrt(x * x + y * y)
        frac = 0.9 * np.abs(np.mod(th * 9 / (2 * math.pi) + 0.5, 1.0) * 2 - 1) * (0.8 + 0.3 * np.sin(2 * th)) * np.clip(rr / 0.8, 0, 1)
        return np.maximum(rr - r - 0.09 * np.sin(9 * th + 0.5 * np.sin(s * 0.9)), np.maximum((frac * 1.8 - s) * 0.5, s - L))
    lo, hi = np.minimum(a, b) - r - 0.2, np.maximum(a, b) + r + 0.2
    ops = [("add", Func(wood, lo, hi), 0.0), ("add", Sphere(b, 0.9), 0.2)]
    for s, w in ((0.36, 1.0), (0.82, 0.8)):
        q = a + d * L * s
        ops.append(("add", Cyl(q - d * w, q + d * w, r + 0.22, r + 0.22), 0.05))
        ops += [("add", Torus(q + d * w * e, d, r + 0.2, 0.3), 0.05) for e in (-1, 1)]
        for k in range(8):
            g = 2 * math.pi * k / 8
            ops.append(("add", Sphere(q + (u * math.cos(g) + v * math.sin(g)) * (r + 0.2), 0.42), 0.04))
    return ops


def victim_ops(H):
    """Skeleton on its back under the forelegs, round shield beside it with an arrow standing in the boards."""
    Z = lambda *q: np.array([q[0], q[1], q[2] + H], float)  # noqa: E731
    rf, rh, fp = config.r_feature, config.r_haft, config.fdm_pick
    ops = []
    # skull, thrown back, jaw open
    c, R = Z(-6.6, -20.0, 1.5), rot_matrix(-48, 0, 24)
    P = lambda *q: c + R @ np.asarray(q, float)  # noqa: E731
    E = lambda q, rad: Ellipsoid(P(*q), rad, R)  # noqa: E731
    ops += [("add", E((0, 0.2, 0.4), (1.35, 1.6, 1.4)), 0.0), ("add", E((0, -0.9, -0.5), (0.9, 0.75, 0.8)), 0.25), ("add", cord([P(-1.1, 0.0, -0.9), P(-0.6, -1.1, -1.9), P(0.6, -1.1, -1.9), P(1.1, 0, -0.9)], [0.34, 0.4, 0.4, 0.34]), 0.1)]
    for s in (-1, 1):
        ops += [("sub", E((s * 0.55, -1.5, 0.1), (0.42, 0.55, 0.42)), 0.06), ("add", E((s * 1.0, -0.85, -0.3), (0.35, 0.6, 0.25)), 0.12)]
    ops.append(("sub", E((0, -1.7, -0.45), (0.22, 0.4, 0.3)), 0.04))
    # spine, ribs, arm bones
    sp = [Z(-5.6, -18.4, 0.7), Z(-4.4, -16.4, 0.9), Z(-3.0, -14.2, 1.0), Z(-1.8, -12.0, 0.8)]
    ops.append(("add", cord(sp, [0.55] * 4), 0.1))
    d = _n(sp[2] - sp[0])
    n = np.array([-d[1], d[0], 0])
    for i in range(5):
        q = sp[0] + d * (1.0 + 1.05 * i) + (0, 0, 0.25)
        w = 1.9 - 0.12 * abs(i - 2)
        for s in (-1, 1):
            if (i, s) == (3, 1):
                continue  # broken away
            ops.append(("add", cord([q, q + n * s * w * 0.75 + (0, 0, 0.45), q + n * s * w - d * 0.1 + (0, 0, 1.3), q + n * s * w * 0.62 - d * 0.35 + (0, 0, 2.0)], [rh(0.45), rh(0.45), rh(0.42), rh(0.42)]), 0.08))
    for a, b in (((-8.4, -16.0, 0.7), (-9.6, -12.2, 0.55)), ((-3.2, -18.6, 0.6), (0.4, -19.9, 0.55)), ((-0.4, -11.6, 0.6), (2.6, -9.4, 0.5))):
        a, b = Z(*a), Z(*b)
        e = _n(b - a)
        m = np.array([-e[1], e[0], 0])
        ops.append(("add", Cone(a, b, rh(0.45)), 0.0))
        ops += [("add", Sphere(q + m * s * 0.36, 0.55), 0.1) for q in (a, b) for s in (-1, 1)]
    # shield: bronze-faced, ringed, tipped on a stone
    c, ax = Z(5.0, -17.6, 1.7), _n((0.12, -0.42, 1.0))
    M = np.stack(frame(ax), 1)
    S = lambda *q: c + M @ np.asarray(q, float)  # noqa: E731
    dome = Func(lambda X, Y, Z_: np.maximum(np.sqrt((X - S(0, 0, -8.6)[0]) ** 2 + (Y - S(0, 0, -8.6)[1]) ** 2 + (Z_ - S(0, 0, -8.6)[2]) ** 2) - 9.3,
                                          -((X - S(0, 0, -2.4)[0]) * ax[0] + (Y - S(0, 0, -2.4)[1]) * ax[1] + (Z_ - S(0, 0, -2.4)[2]) * ax[2])), c - 5.6, c + 5.6)
    cyl = Cyl(S(0, 0, -2.4), S(0, 0, 1.4), 3.7, 3.7)
    ops.append(("add", Func(lambda X, Y, Z_: np.maximum(dome(X, Y, Z_), cyl(X, Y, Z_)), c - 5.0, c + 5.0), 0.05))
    zr = lambda r: math.sqrt(9.3 ** 2 - r * r) - 8.6  # noqa: E731
    ops += [("add", Torus(S(0, 0, zr(r) - 0.05), ax, r, q), 0.05) for r, q in ((3.55, 0.42), (2.3, fp(0.3, 0.34)))]
    ops += [("add", Sphere(S(0, 0, 0.6), 0.85), 0.1)]
    ops += [("add", Sphere(S(2.95 * math.cos(g), 2.95 * math.sin(g), zr(2.95)), 0.42), 0.04) for g in np.arange(9) * 2 * math.pi / 9]
    # the arrow in it
    q, e = S(1.4, 0.9, 0.4), _n((0.1, 0.5, 1.0))
    ops.append(("add", Cone(q, q + e * 5.4, fp(0.36, 0.52)), 0.08))
    for k in range(3):
        g = 2 * math.pi * k / 3
        uu, vv, _ = frame(e)
        w = uu * math.cos(g) + vv * math.sin(g)
        t = q + e * 4.6
        ops.append(("add", Loft([(*(t - e * 0.8 + w * 0.25), fp(0.28, 0.5), 0.25, 0.25), (*(t + w * 0.45), fp(0.28, 0.5), 0.55, 0.55), (*(t + e * 0.9 + w * 0.5), fp(0.28, 0.5), 0.45, 0.45)], w, blade=True), 0.04))
    return ops


def ground_ops(H):
    Z = lambda *q: np.array([q[0], q[1], q[2] + H], float)  # noqa: E731
    ops = [("add", rock(Z(-12.6, -14.3, 1.2), (4.4, 3.9, 3.7), 21), 0.0), ("add", rock(Z(14.0, -12.0, 1.8), (4.2, 4.3, 4.5), 22), 0.0),
           ("add", rock(Z(11.4, -16.9, 0.4), (2.4, 2.0, 1.7), 23), 0.1), ("add", rock(Z(-17.6, -11.4, 0.4), (2.0, 2.6, 1.8), 24), 0.1),
           ("add", rock(Z(4.4, -13.9, 0.3), (2.0, 1.8, 1.4), 25), 0.1), ("add", rock(Z(21.2, 1.6, 0.1), (1.4, 1.6, 1.1), 26), 0.1),
           ("add", rock(Z(-21.0, -0.8, 0.1), (1.3, 1.6, 1.0), 27), 0.1), ("add", rock(Z(5.6, 21.0, 0.2), (2.0, 1.6, 1.3), 28), 0.1),
           ("add", rock(Z(-5.0, 21.6, 0.1), (1.4, 1.2, 1.0), 29), 0.1)]
    ops += stele_ops(Z(-10.2, 17.6, 0.0), -24)
    ops += post_ops(Z(5.2, 13.2, 1.5), Z(16.8, 10.0, 1.5))
    return ops + victim_ops(H)


def build(seed=5353):
    global TOP
    D = META["diam"]
    _, H, _ = base_dims(D)
    lo, hi = (-24.4, -24.4, H - 0.9), (24.4, 24.4, H + 37.5)
    f = Field(lo, hi, config.vox(0.125))
    f.apply_ops(ground_ops(H))
    g = Field(lo, hi, f.h)
    g.apply_ops(scorpion_ops(H))
    f.d = np.minimum(f.d, g.d)
    body, fine, top = archer_ops(H)
    g = Field(lo, hi, f.h)
    g.apply_ops(body)
    g.apply_ops(fine)
    f.d = np.minimum(f.d, g.d)
    del g
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - 23.8, f.d.shape)).astype(np.float32)
    f.fill_voids()
    TOP = float(top - H)
    m = f.to_manifold()
    if config.QUALITY == "print":  # merge the flat runs of voxel facets, far below print resolution
        m = m.simplify(0.01)
    base, _ = textured_base(D, "rocky", seed=seed)
    out = no_specks(base + m, n=400)
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-5:])
    return max(parts, key=lambda q: q.volume()) if len(parts) > 1 else out


def measure_height(m):
    """Crown of the head above the base top (cap excluded)."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/girtablilu_warden.py",
#  "items": [
#   {"id": "detail:girtablilu_warden", "name": "Girtablilu Warden", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/girtablilu_warden.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["desert", "mountain"],
#     "features": ["beard", "fleece kilt", "horned cap", "scorpion body", "segmented tail", "sting"],
#     "gear": ["arm bands", "belt", "boundary stone", "horned cap", "quiver"],
#     "origin": ["mesopotamian"],
#     "pose": ["mounting a rock at full draw, tail arched to strike"],
#     "race": ["scorpion-man"],
#     "role": ["guardian"],
#     "weapons": ["bow", "sting"]}}
#  ]}
# ///

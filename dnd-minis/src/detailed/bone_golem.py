"""Bone Golem, Large, 50 mm base: the dead of a whole catacomb, raised as one body, tearing itself out of the wall they were stacked in.

Detail pass, sculpted from scratch:
- Pose: hunched forward on a fist the size of a man, the other arm thrown up with its claw open; the trailing leg is still
  half in the heap of bones that pours out of the burst wall.
- Body: every limb is a thick sheaf of thigh and shin bones round a core, each with its own knuckle ends, bound with rope at
  the wrists, thigh and shin. A beast's rib cage is packed with skulls that look out between the ribs; skulls make up the
  shoulders, the leading knee and the whole of the planted fist. A bare backbone with tall spines runs from the pelvis to the neck.
- Head: one great skull with ringed bull's horns, the jaw dropped open.
- Relics of those who tried before: a sword driven into its back, a shield split under its fist.
- Base: flagstones cracked round the fist, and an ossuary wall stacked as in the Paris catacombs, thigh-bone ends in courses
  with a row of skulls between them, in a broken stone frame.
In FDM the bones are thicker and fewer, and the ribs are closed by a deeper core.

Generic construct (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Local, Sphere, rot_matrix
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.rusalka import _limb
from detailed.skeleton_mage import _skull
from detailed.yokai_kit import A, axes, finish, ground, lay, new_field, on

META = {"name": "Bone Golem", "diam": 50.0, "size": "L", "height": 36.4, "color": (196, 186, 160)}
TAGS = {"category": "monster", "race": "bone golem", "creature_type": "construct", "role": "brute",
        "weapons": ["fists", "claws"], "gear": [], "armor": "none",
        "features": ["bones", "skulls", "horns", "rib cage"],
        "pose": "tearing itself out of an ossuary wall, one fist planted, one claw raised"}
HEAD_TOP = None

PEL = Local((0.6, 5.0, 17.6), rot_matrix(16, 0, 10))
CH = Local((-0.4, -0.4, 27.2), rot_matrix(34, -5, -4))
HD = Local((-0.7, -10.6, 32.2), rot_matrix(12, 6, -8), 1.75)
SH_R, EL_R, WR_R = CH.p((-9.2, 0.6, 5.2)), A(-17.8, 3.2, 34.6), A(-16.6, -4.0, 42.4)
SH_L, EL_L, WR_L = CH.p((9.2, 0.6, 5.0)), A(17.0, -3.6, 20.6), A(13.8, -10.6, 10.4)
FIST = A(13.0, -12.4, 4.6)
HIP_R, KN_R, AN_R = PEL.p((-4.2, -0.6, -0.8)), A(-9.6, -5.6, 13.2), A(-9.4, -2.6, 3.4)
HIP_L, KN_L, AN_L = PEL.p((4.2, 0.0, -0.8)), A(8.6, 3.0, 10.6), A(8.6, 12.0, 4.6)


def _facing(c, n, s, up=(0, 0, 1.0), roll=0.0):
    """Frame of a skull at c that looks along n."""
    n = _n(A(n))
    up = A(up) if abs(n @ _n(A(up))) < 0.95 else A(0, -1.0, 0.1)
    z = _n(up - n * (up @ n))
    R = np.stack([np.cross(-n, z), -n, z], 1)
    return Local(c, R @ rot_matrix(0, roll, 0), s)


def _long_bone(f, a, b, r, k=0.06, claw=False):
    """A thigh or shin bone: waisted shaft with a pair of knuckles at each end (or a claw at b)."""
    r = max(r, config.fdm_pick(0.36, 0.62))
    d = b - a
    L = float(np.linalg.norm(d))
    M = axes(d)
    f.add(_limb([a, a + d * 0.25, a + d * 0.75, b], [r * 1.2, r * 0.92, r * 0.92, 0.3 if claw else r * 1.2], 4), k=k)
    for e, s in ((a, 1), (b, -1)):
        if claw and s < 0:
            continue
        for q in (-1, 1):
            f.add(Ellipsoid(e + M[:, 0] * q * r * 0.8 + M[:, 2] * s * min(0.2 * r, L / 9), (r * 1.05, r * 1.25, r * 1.2), M), k=0.08)


def _sheaf(f, a, b, r0, r1, rng, n, r, twist=0.35, core=0.86):
    """Limb of n long bones laid round a core from a (radius r0) to b (r1), with shorter ones wedged on top."""
    M = axes(b - a)
    if config.FDM:
        n, r = max(5, int(n * 0.72)), r * 1.12
    f.add(_limb([a, b], [r0 * core, r1 * core], 3), k=0.3)

    def at(t, w, lift):
        q = (r0 + (r1 - r0) * t) * (1 + 0.1 * math.sin(math.pi * t)) + lift
        return a + (b - a) * t + (M[:, 0] * math.cos(w) + M[:, 1] * math.sin(w)) * q
    for i in range(n):
        w = 2 * math.pi * i / n + rng.uniform(-0.12, 0.12)
        t0, t1 = rng.uniform(-0.06, 0.12), rng.uniform(0.88, 1.06)
        _long_bone(f, at(t0, w, 0), at(t1, w + twist * rng.uniform(0.5, 1.3), 0), r * rng.uniform(0.85, 1.1))
    for i in range(n // 2):
        w = 2 * math.pi * (i + 0.5) / (n // 2) + rng.uniform(-0.3, 0.3)
        t0 = rng.uniform(0.05, 0.45)
        _long_bone(f, at(t0, w, 0.45), at(t0 + rng.uniform(0.38, 0.5), w - 0.5, 0.45), r * 0.75)


def _rope(f, a, b, t, r, turns=3):
    """Rope wound round a limb at t, laid on its surface."""
    d = _n(b - a)
    M = axes(d)
    q = config.fdm_pick(0.36, 0.55)
    for j in range(turns):
        o = a + (b - a) * t + d * (j - (turns - 1) / 2) * q * 1.75
        P = []
        for w in np.linspace(0, 2 * math.pi, 25):
            u = M[:, 0] * math.cos(w) + M[:, 1] * math.sin(w)
            p = f.surface_point(o + d * 0.12 * math.sin(w + j), u, r + 2.2)
            P.append(r if p is None else float((p - o) @ u))
        P = np.array(P)
        P = P[:-1]
        for _ in range(12):  # a taut rope spans the hollows
            P = np.maximum(P, 0.5 * (np.roll(P, 1) + np.roll(P, -1)))
        P = np.append(P, P[0])
        f.add(_limb([o + (M[:, 0] * math.cos(w) + M[:, 1] * math.sin(w)) * (p + 0.1) for w, p in zip(np.linspace(0, 2 * math.pi, 25), P)], [q] * 25, 2), k=0.06)


def _skulls(f, c, r, dirs, s, rng, core=0.9):
    """Skulls packed round c, looking outward."""
    f.add(Sphere(c, r * core), k=0.3)
    for n in dirs:
        n = _n(A(n))
        _skull(f, _facing(c + n * r, n, s * rng.uniform(0.94, 1.06), roll=rng.uniform(-22, 22)))


# ------------------------------------------------------------------ body
def _pelvis(f):
    f.add(PEL.ell((0, 1.0, 0.0), (3.4, 2.4, 2.6)), k=0.3)
    for s in (-1, 1):
        f.add(PEL.ell((s * 3.6, 0.6, 1.8), (3.3, 1.0, 3.2), rot_matrix(-12, s * 28, s * 34)), k=0.5)  # wing
        f.sub(PEL.ell((s * 3.6, -1.1, 2.3), (2.2, 1.1, 2.1), rot_matrix(-12, s * 28, s * 34)), k=0.3)
        f.add(_limb([PEL.p(q) for q in ((s * 0.9, 1.6, 3.4), (s * 3.2, 1.5, 4.9), (s * 5.6, 0.0, 4.3), (s * 6.4, -1.9, 2.4))], [0.6, 0.75, 0.8, 0.7], 6), k=0.25)  # crest
        f.add(_limb([PEL.p(q) for q in ((s * 4.6, -1.2, -0.4), (s * 2.3, -2.6, -1.6), (0, -2.9, -1.9))], [1.1, 0.8, 0.8], 5), k=0.3)  # pubic arch
        f.add(_limb([PEL.p(q) for q in ((s * 4.2, 0.4, -1.2), (s * 2.6, 0.3, -3.6), (s * 1.0, -2.2, -2.4))], [1.0, 0.85, 0.7], 5), k=0.3)
        f.add(PEL.sphere((s * 4.2, -0.3, -0.8), 2.3), k=0.4)
        for z in (2.2, 0.9, -0.4):  # holes of the sacrum
            f.sub(PEL.sphere((s * 1.25, 3.35 - 0.12 * z * z, z), 0.42), k=0.2)
        for a in (-20, 12, 40):  # flutes of the wing, behind
            u = math.radians(a)
            f.sub(_limb([PEL.p((s * 2.9, 2.35, 0.9)), PEL.p((s * (2.9 + 2.4 * math.cos(u)), 1.6, 1.6 + 2.4 * math.sin(u) + 0.8))], [0.15, 0.32], 3), k=0.3)


def _backbone(f):
    P = np.array([PEL.p((0, 1.4, 0.0)), PEL.p((0, 1.6, 3.4)), CH.p((0, 3.6, -5.6)), CH.p((0, 5.2, 0.0)), CH.p((0, 4.6, 5.0)), HD.p((0, 1.9, 0.2))])
    from scipy.interpolate import CubicSpline
    u = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    S = CubicSpline(u, P)
    f.add(_limb(list(P), [1.7] * 6, 6), k=0.3)
    n = config.fdm_pick(15, 11)
    for i in range(n):
        q = u[-1] * (0.06 + 0.86 * i / (n - 1))
        c, t = S(q), _n(S(q, 1))
        back = _n(np.cross(A(1.0, 0, 0), t))
        back = back if back[1] + back[2] > 0 else -back
        side = np.cross(back, t)
        M = np.stack([side, back, t], 1)
        f.add(Ellipsoid(c, (2.15, 1.9, 0.78), M), k=0.1)
        h = 2.6 + 2.2 * math.sin(math.pi * min(1.0, i / (n - 1) * 1.05)) ** 1.3
        f.add(FlatCone(c + back * 1.2, c + back * (1.6 + h) - t * 1.1, 0.95, 0.5, config.fdm_pick(0.8, 1.3), side=t, rr=0.25), k=0.2)
        for s in (-1, 1):
            f.add(Cone(c + side * s * 1.2, c + side * s * 3.0 + back * 0.7, 0.75, config.r_feature(0.45)), k=0.15)


def _chest(f, rng):
    pick = config.fdm_pick
    f.add(CH.ell((0, 1.4, -0.2), pick((4.9, 3.9, 6.0), (5.7, 4.8, 6.4))), k=0.3)
    for x, y, z, n, s in ((-2.6, -2.2, 3.0, (-0.5, -1, 0.1), 1.0), (1.7, -2.6, 3.2, (0.25, -1, 0.0), 1.0), (-0.6, -3.0, -0.4, (-0.1, -1, -0.1), 1.05),
                          (3.8, -1.2, -0.2, (0.9, -0.8, 0), 0.95), (-4.2, -1.0, -0.8, (-1, -0.7, 0), 0.95), (1.9, -2.0, -3.7, (0.3, -1, -0.2), 0.95), (-2.2, -1.8, -4.0, (-0.4, -1, -0.2), 0.95)):
        _skull(f, _facing(CH.p((x, y, z)), CH.R @ A(n), s, CH.R @ A(0, 0, 1.0), rng.uniform(-18, 18)))
    n = pick(6, 5)
    for i in range(n):
        z = 5.4 - 10.6 * i / (n - 1)
        w = 7.6 - 0.07 * (z - 0.6) ** 2
        for s in (-1, 1):
            P = [(s * 0.8, 5.0, z + 1.0), (s * w * 0.62, 4.6, z + 0.9), (s * w, 1.2, z - 0.2), (s * w * 0.92, -2.8, z - 1.4), (s * w * 0.55, -5.6, z - 1.9)]
            P += [(s * 0.7, -6.5, z - 1.4)] if i < n - 2 else []
            r = pick(0.72, 0.85)
            f.add(_limb([CH.p(q) for q in P], [r * 1.2, r * 1.1, r, r, r * 0.95, r * 1.1][:len(P)], 8), k=0.12)
    f.add(_limb([CH.p((0, -6.3, 5.4)), CH.p((0, -6.8, 1.0)), CH.p((0, -6.2, -3.6))], [1.25, 0.95, 0.75], 5), k=0.15)  # breastbone
    for z in (4.6, 2.4, 0.2, -2.0):
        f.add(CH.ell((0, -6.9, z), (1.15, 0.6, 0.75)), k=0.12)
    for s, sh in ((-1, SH_R), (1, SH_L)):
        _long_bone(f, CH.p((s * 1.2, -6.0, 6.0)), sh + CH.R @ A(-s * 1.0, -2.6, 0.6), 1.0)
        f.add(CH.ell((s * 5.6, 4.7, 3.0), (2.9, 0.8, 4.2), rot_matrix(6, s * 16, -s * 22)), k=0.3)  # shoulder blade
        f.add(_limb([CH.p(q) for q in ((s * 3.4, 5.7, 6.4), (s * 3.3, 6.0, 3.0), (s * 4.4, 5.4, -0.8), (s * 6.6, 4.4, 0.6), (s * 8.2, 3.4, 4.6))], [0.55, 0.6, 0.65, 0.6, 0.7], 7), k=0.25)
        for q in ((4.6, 5.7, 1.2), (5.6, 5.2, 2.4)):  # grooves of old muscle
            f.sub(_limb([CH.p((s * q[0], q[1] + 0.35, q[2])), CH.p((s * (q[0] + 1.6), q[1] - 0.3, q[2] + 1.5))], [0.35, 0.2], 3), k=0.2)
        for i, (x, y, z) in enumerate(((3.4, 1.6, 6.8), (4.6, -0.8, 6.9), (3.4, -2.6, 6.6))):  # bones bridging neck and shoulder
            _long_bone(f, CH.p((s * 1.2, y + 0.9, z)), sh + CH.R @ A(-s * 0.6, y * 0.7, 1.6), 0.72)
        f.add(_limb([CH.p((s * 2.8, 5.4, 3.4)), CH.p((s * 5.8, 5.9, 5.0)), CH.p((s * 8.6, 3.0, 6.2))], [0.6, 0.85, 1.0], 5), k=0.25)
        f.add(_limb([CH.p((s * 3.0, 2.0, 3.8)), sh], [2.8, 2.6], 3), k=0.5)


def _head(f):
    """The great skull: jaw hinged wide open, tusks, a split brow and ringed horns."""
    L, pick = HD, config.fdm_pick
    lb = lambda P, q, n=6: _limb([L.p(v) for v in P], [v * L.s for v in q], n)  # noqa: E731
    ops = [("add", L.ell((0, 0.4, 0.75), (1.68, 1.95, 1.6)), 0.3), ("add", L.ell((0, -0.7, 0.35), (1.3, 1.05, 1.05)), 0.4),
           ("add", L.ell((0, -1.25, -0.75), (0.88, 0.8, 0.62)), 0.3), ("add", L.ell((0, 0.5, -0.9), (0.95, 0.9, 1.0)), 0.5)]
    for s in (-1, 1):
        ops += [("sub", L.ell((s * 1.8, -0.6, 0.4), (0.42, 0.7, 0.75)), 0.25),
                ("add", lb([(s * 0.12, -1.72, 0.42), (s * 0.7, -1.68, 0.78), (s * 1.35, -1.0, 0.98)], [0.24, 0.3, 0.24]), 0.2),  # scowling brow
                ("add", lb([(s * 0.7, -1.62, -0.45), (s * 1.25, -1.2, -0.42), (s * 1.62, -0.35, -0.22), (s * 1.6, 0.5, -0.1)], [0.27, 0.33, 0.25, 0.25]), 0.15),
                ("add", lb([(s * 1.42, 0.35, -0.45), (s * 1.38, 0.3, -1.7), (s * 1.12, -0.35, -2.75), (s * 0.7, -1.35, -3.3), (0, -1.75, -3.42)], [0.34, 0.42, 0.42, 0.4, 0.46]), 0.2)]  # jaw
    ops += [("add", L.ell((0, -0.2, -2.7), (0.95, 1.0, 0.45), rot_matrix(28, 0, 0)), 0.25), ("add", lb([(0, 0.9, -0.6), (0, 0.6, -2.4)], [0.85, 0.7]), 0.3)]
    for s in (-1, 1):
        ops += [("sub", L.ell((s * 0.72, -1.65, 0.12), (0.5, 0.75, 0.46), rot_matrix(0, s * 16, 0)), 0.12),
                ("sub", L.cone((s * 0.7, -1.4, 0.1), (s * 0.6, -0.4, 0.1), 0.4, 0.26), 0.08),
                ("sub", L.cone((s * 0.18, -2.15, -0.62), (s * 0.04, -1.5, -0.16), 0.2, 0.13), 0.05)]
    f.apply_ops(ops)
    r = pick(0.17, 0.27)
    for x in pick((-0.75, -0.45, -0.15, 0.15, 0.45, 0.75), (-0.66, -0.22, 0.22, 0.66)):
        big = abs(x) > 0.6
        y = -1.98 + 0.55 * x * x
        f.add(L.cone((x, y, -1.05), (x * 1.02, y - 0.05, -1.95 if big else -1.55), r * (1.35 if big else 1.0), r * (0.75 if big else 0.9)), k=0.04)
        yl = -1.78 + 0.6 * x * x
        f.add(L.cone((x * 0.95, yl, -3.15), (x, yl - 0.06, -2.35 if big else -2.75), r * (1.35 if big else 1.0), r * (0.75 if big else 0.9)), k=0.04)
    cr = lambda P, w: f.sub(_limb([on(f, L.p((0, 0.4, 0.75)), L.R @ A(q), 0.0, 6.0) for q in P], w, 3), k=0.05)  # noqa: E731
    cr(((-0.5, -1, 0.42), (-0.56, -1, 0.6), (-0.4, -1, 0.72), (-0.46, -1, 0.95), (-0.2, -0.8, 1.05), (-0.14, -0.5, 1.2)), [0.26, 0.24, 0.24, 0.2, 0.18, 0.08])
    cr(((-0.46, -1, 0.95), (-0.75, -0.8, 1.05), (-0.95, -0.7, 1.0)), [0.18, 0.14, 0.08])
    if not config.FDM:  # suture over the crown
        cr([(0.09 * (-1) ** i, 0.1 + 0.12 * i, 1.2 - 0.1 * i) for i in range(12)], [0.1] * 12)
    for s in (-1, 1):
        P = [L.p(q) for q in ((s * 1.2, 0.3, 1.5), (s * 2.7, 0.4, 1.9), (s * 3.9, -0.3, 2.5), (s * 4.3, -1.6, 3.5), (s * 3.7, -2.6, 4.7))]
        f.add(_limb(P, [1.45, 1.3, 1.0, 0.75, pick(0.32, 0.55)], 8), k=0.3)
        for t in np.linspace(0.2, 1.9, pick(7, 4)):  # growth rings
            i = min(int(t), 3)
            c = P[i] + (P[i + 1] - P[i]) * (t - i)
            f.add(Torus(c, _n(P[i + 1] - P[i]), np.interp(t, range(5), [1.45, 1.3, 1.0, 0.75, 0.4]) - 0.05, 0.27), k=0.12)


# ------------------------------------------------------------------ limbs
def _claw_hand(f, wr, d, palm):
    """Open claw of long bones: d runs from the wrist to the fingers, palm is the way the palm looks."""
    d = _n(d)
    palm = _n(palm - d * (palm @ d))
    side = np.cross(d, palm)
    f.add(Ellipsoid(wr + d * 1.6, (3.0, 1.6, 2.6), np.stack([side, palm, d], 1)), k=0.4)
    for i in range(4):
        x = i - 1.5
        q = wr + side * x * 1.15 + d * 0.6
        out = _n(d + side * x * 0.24)
        p, a = q, math.radians(-8)
        for j, (L, r) in enumerate(((4.2, 0.82), (3.9, 0.74), (3.4, 0.66), (3.0, 0.6))):
            v = out * math.cos(a) + palm * math.sin(a)
            _long_bone(f, p, p + v * L, r, claw=j == 3)
            p = p + v * (L + 0.1)
            a += math.radians((26, 34, 30, 0)[j] + 4 * abs(x))
    p, v = wr + side * 2.0 + d * 0.4, _n(side * 1.0 + d * 0.45 + palm * 0.45)
    for j, (L, r) in enumerate(((3.6, 0.85), (3.2, 0.74), (2.9, 0.62))):
        _long_bone(f, p, p + v * L, r, claw=j == 2)
        p = p + v * (L + 0.1)
        v = _n(v + d * 0.45 + palm * 0.3)


def _foot(f, an, yaw, n=4):
    F = rot_matrix(0, 0, yaw) @ A(0, -1.0, 0)
    f.add(_limb([an, A(an[0], an[1], 1.6) + F * 0.6], [2.0, 2.0], 3), k=0.4)
    f.add(Ellipsoid(A(an[0], an[1], 1.2) - F * 2.0, (1.7, 1.9, 1.6)), k=0.4)
    for i in range(n):
        w = rot_matrix(0, 0, yaw + (i - (n - 1) / 2) * 19) @ A(0, -1.0, 0)
        c = A(an[0], an[1], 0)
        _long_bone(f, c + w * 1.2 + A(0, 0, 2.0), c + w * 4.6 + A(0, 0, 1.25), 0.85)
        _long_bone(f, c + w * 4.8 + A(0, 0, 1.2), c + w * 7.4 + A(0, 0, 0.45), 0.72, claw=True)


def _limbs(f, rng):
    # raised arm
    _sheaf(f, SH_R, EL_R, 2.6, 2.1, rng, 9, 0.72)
    _sheaf(f, EL_R, WR_R, 2.2, 2.7, rng, 10, 0.68)
    f.add(Sphere(EL_R, 2.4), k=0.3)
    # planted arm
    _sheaf(f, SH_L, EL_L, 2.7, 2.3, rng, 9, 0.74)
    _sheaf(f, EL_L, WR_L, 2.4, 3.1, rng, 11, 0.7)
    f.add(Sphere(EL_L, 2.5), k=0.3)
    # legs
    _sheaf(f, HIP_R, KN_R, 3.0, 2.3, rng, 10, 0.78)
    _sheaf(f, KN_R, AN_R, 2.3, 1.8, rng, 9, 0.7)
    _sheaf(f, HIP_L, KN_L, 3.0, 2.3, rng, 10, 0.78)
    _sheaf(f, KN_L, AN_L, 2.3, 2.2, rng, 9, 0.7)
    f.add(Sphere(KN_L, 2.4), k=0.3)
    f.add(Sphere(KN_R, 2.2), k=0.3)
    for e, u in ((EL_R, (-0.5, 0.8, -0.5)), (EL_L, (0.7, 0.7, -0.1))):  # elbow knobs
        f.add(Ellipsoid(e + _n(A(u)) * 1.8, (1.3, 1.3, 1.3)), k=0.3)
    _rope(f, EL_R, WR_R, 0.72, 3.3)
    _rope(f, EL_L, WR_L, 0.55, 3.4)
    _rope(f, HIP_R, KN_R, 0.62, 3.2)
    _rope(f, KN_R, AN_R, 0.62, 2.8, 2)
    _skull(f, _facing(KN_R + A(-0.3, -2.1, 0.5), (-0.25, -1, 0.15), 1.15))
    _skull(f, _facing(KN_L + A(1.6, -1.6, 0.5), (0.7, -1, 0.1), 1.05, roll=12))
    _foot(f, AN_R, -14)
    d = _n(WR_R - EL_R)
    _claw_hand(f, WR_R, d + A(0.1, -0.35, 0), A(0.25, -1.0, -0.55))
    # shoulders and fist
    _skulls(f, SH_R + A(-0.6, 0, 0.6), 2.7, ((-0.2, -1, 0.15), (-0.75, -0.35, 1.0), (0.1, 1, 0.75)), 1.3, rng)
    _skulls(f, SH_L + A(0.8, 0, 0.6), 2.8, ((0.1, -1, 0.1), (1, -0.05, 0.15), (0.15, -0.3, 1.0), (0.45, 1, 0.45)), 1.3, rng)
    f.add(_limb([WR_L, FIST], [2.7, 3.5], 3), k=0.4)
    M = axes(FIST - WR_L)
    for i in range(config.fdm_pick(11, 7)):  # wrist bones
        w = 2 * math.pi * i / config.fdm_pick(11, 7)
        o = M[:, 0] * math.cos(w) + M[:, 1] * math.sin(w)
        _long_bone(f, WR_L - M[:, 2] * 0.8 + o * 2.8, WR_L + M[:, 2] * 3.4 + o * 3.5, 0.7)
    f.add(Sphere(FIST, 3.9), k=0.3)
    for i in range(6):  # a ring of skulls for knuckles
        w = math.radians(-118 + 60 * i)
        n = A(math.cos(w), math.sin(w), 0.02)
        _skull(f, _facing(FIST + n * 3.5 + A(0, 0, -0.9 + 0.5 * (i % 2)), n + A(0, 0, 0.12), 1.28, roll=rng.uniform(-12, 12)))


# ------------------------------------------------------------------ ossuary
def _wall(f, rng):
    """Stacked bones in a broken stone frame along the back edge, burst open where the golem came out."""
    pick = config.fdm_pick
    top = lambda x: 13.5 - 8.0 * math.exp(-((x - 5.0) / 4.4) ** 2) - 0.10 * (x + 12) - (2.5 if x > 9 else 0)  # noqa: E731
    y0 = 17.7
    for i in range(12):  # rubble core
        x = -11.0 + 2.0 * i
        h = max(top(x) - 2.2, 1.0)
        f.add(Box(A(x, y0 + 0.8, h / 2 - 0.3), (1.15, 1.7, h / 2 + 0.3), 0.2), k=0.25)
    # courses, from the floor up
    z, row = 1.0, 0
    p = pick(2.0, 2.5)
    while z < 14.5:
        sk = row in pick((2, 5), (2, 5))
        dz = 3.5 if sk else pick(1.75, 2.1)
        w = 3.4 if sk else p * 1.15
        x = -11.0 + (0.5 * w if row % 2 else 0.0)
        while x < 12.0:
            if z + dz * 0.5 < top(x):
                for sy in (-1, 1):
                    y = y0 + 0.8 + sy * 1.55
                    if math.hypot(x, y) > 23.4:
                        continue
                    if sk:
                        _skull(f, _facing(A(x, y + sy * 0.1, z + 1.0), (rng.uniform(-0.12, 0.12), sy, 0), 1.0, roll=rng.uniform(-9, 9)))
                    else:  # end of a thigh bone: ball and knuckle
                        r = p * 0.36
                        t = rng.uniform(-0.5, 0.5)
                        for q in (-1, 1):
                            f.add(Ellipsoid(A(x + q * r * 0.72 * math.cos(t), y + sy * rng.uniform(0.1, 0.5), z + q * r * 0.72 * math.sin(t)), (r * 0.95, 1.0, r * 1.1)), k=0.08)
            x += w
        z += dz
        row += 1
    for i in range(pick(16, 9)):  # loose bones along the broken top
        x = -10.0 + 20.0 * i / (pick(16, 9) - 1)
        a = rng.uniform(-0.6, 0.6)
        c = lay(f, x, y0 + 0.8 + rng.uniform(-0.8, 0.8), 0.2, 16.0)
        d = A(math.sin(a), math.cos(a), rng.uniform(-0.15, 0.15)) * rng.uniform(1.5, 2.1)
        _long_bone(f, c - d, c + d, 0.68)
    # stone jamb with a bracket at its head
    for i, (h, dx) in enumerate(((3.6, 0.0), (3.4, 0.15), (3.5, -0.1), (3.0, 0.1))):
        zc = sum((3.6, 3.4, 3.5, 3.0)[:i]) + h / 2
        f.add(Box(A(-12.4 + dx, 17.9, zc), (1.7, 2.3, h / 2 - 0.08), 0.25, rot_matrix(0, 0, 32)), k=0.05)
    for h, zc in ((3.2, 1.6), (2.6, 4.5)):  # what is left of the other jamb
        f.add(Box(A(13.0, 17.2, zc), (1.5, 2.2, h / 2 - 0.08), 0.25, rot_matrix(0, 0 if zc < 2 else 7, -34)), k=0.05)
    f.add(Box(A(-12.2, 17.8, 14.2), (2.2, 2.7, 0.8), 0.3, rot_matrix(4, -5, 32)), k=0.05)


def _heap(f, rng):
    """Bones pouring from the breach, over the trailing foot."""
    f.add(Ellipsoid(A(8.0, 14.4, 0.0), (5.8, 4.8, 3.6)), k=0.5)
    f.add(Ellipsoid(A(2.0, 13.6, 0.0), (5.0, 4.0, 2.2)), k=0.6)
    for i in range(config.fdm_pick(80, 40)):
        w, q = rng.uniform(0, 2 * math.pi), math.sqrt(rng.uniform(0, 1))
        x, y = 6.4 + 8.2 * q * math.cos(w), 13.2 + 5.2 * q * math.sin(w)
        a = rng.uniform(0, math.pi)
        d = A(math.cos(a), math.sin(a), 0) * rng.uniform(1.6, 2.9)
        if max(math.hypot(x + d[0], y + d[1]), math.hypot(x - d[0], y - d[1])) > 22.6:
            continue
        P = [lay(f, x + s * d[0], y + s * d[1], 0.15, 7.0) for s in (-1, 1)]
        if max(P[0][2], P[1][2]) > 6.4:
            continue
        _long_bone(f, P[0], P[1], rng.uniform(0.45, 0.7))
    for x, y, n in ((13.4, 11.6, (0.8, -0.6, 0.25)), (3.4, 10.6, (-0.3, -1, 0.3)), (-1.6, 13.6, (-0.6, -0.8, 0.4)), (13.6, 15.4, (1, 0.1, 0.4))):
        p = lay(f, x, y, 0.55, 7.0)
        _skull(f, _facing(p, n, 1.0, roll=rng.uniform(-35, 35)))


def _floor_things(f, rng):
    pick = config.fdm_pick
    for w in (-172, -140, -112, -84, -50, -20, 160):  # cracks round the fist
        P, a, p = [], math.radians(w), FIST * (1, 1, 0)
        for j in range(6):
            P.append(A(p[0], p[1], 0.22))
            a += rng.uniform(-0.5, 0.5)
            p = p + A(math.cos(a), math.sin(a), 0) * 2.3
        f.sub(_limb(P, [0.5, 0.42, 0.36, 0.3, 0.24, 0.12], 2), k=0.06)
    # split shield, one edge propped on a paving slab
    L = Local(A(2.6, -16.4, 1.7), rot_matrix(24, -14, 25))
    t = pick(0.45, 0.62)

    def disc(X, Y, Z):
        q = [L.R[0, i] * (X - L.c[0]) + L.R[1, i] * (Y - L.c[1]) + L.R[2, i] * (Z - L.c[2]) for i in range(3)]
        r = np.sqrt(q[0] ** 2 + q[1] ** 2)
        plank = 0.12 * np.exp(-((q[0] + 0.7) % 1.4 - 0.7) ** 2 / 0.012)
        return np.maximum(np.maximum(r - 4.5, np.abs(q[2] + 0.02 * r * r) - t + plank), -6.0) * 0.8
    f.add(Ellipsoid(L.c + A(0.2, 0.9, -1.2), (3.4, 2.6, 1.3)), k=0.2)
    f.add(Func(disc, L.c - 4.9, L.c + 4.9), k=0.05)
    f.add(Torus(L.p((0, 0, -0.4)), L.R[:, 2], 4.45, pick(0.45, 0.62)), k=0.05)
    f.add(L.ell((0, 0, 0.35), (1.35, 1.35, 1.0)), k=0.06)
    f.add(Torus(L.p((0, 0, 0.45)), L.R[:, 2], 1.45, 0.28), k=0.05)
    for i in range(8):
        w = 2 * math.pi * (i + 0.5) / 8
        f.add(L.ell((4.4 * math.cos(w), 4.4 * math.sin(w), 0.0), (0.4, 0.4, 0.38)), k=0.04)
    f.sub(_limb([L.p(q) for q in ((5.2, 1.0, 0.0), (3.2, 0.7, 0.2), (2.4, 1.5, 0.3), (1.3, 1.6, 0.4), (0.3, 2.5, 0.4), (-1.2, 3.0, 0.4))], [0.75, 0.55, 0.5, 0.42, 0.35, 0.15], 2), k=0.05)
    # stray bones
    for x, y, a, s in ((-17.5, -9.5, 40, 2.6), (-3.6, -19.6, 160, 2.3), (-18.6, 4.4, 100, 2.6), (19.6, 2.0, 75, 2.4), (-3.0, 4.6, 20, 2.4)):
        d = A(math.cos(math.radians(a)), math.sin(math.radians(a)), 0) * s
        _long_bone(f, A(x, y, 0.75) + d, A(x, y, 0.75) - d, 0.62)
    _skull(f, _facing(A(-16.6, -13.0, 1.7), (-0.5, -1, 0.15), 1.05, roll=24))
    _skull(f, _facing(A(-18.6, 9.4, 1.6), (-1, -0.2, 0.2), 1.0, roll=-30))


def _sword(f):
    """An old sword driven into the back beside the spine."""
    a, d = CH.p((-3.6, 2.6, -2.4)), _n(CH.R @ A(-0.42, 1.0, -0.22))
    pick = config.fdm_pick
    s = _n(np.cross(d, A(0.2, 0.1, 1.0)))
    g = a + d * 9.6
    f.add(FlatCone(a, g, 0.95, 1.05, pick(0.75, 1.2), side=s, rr=0.2), k=0.05)
    f.add(_limb([g - s * 2.4 - d * 0.4, g, g + s * 2.4 - d * 0.4], [pick(0.5, 0.65), pick(0.55, 0.65), pick(0.5, 0.65)], 4), k=0.08)
    f.add(Cone(g, g + d * 3.0, pick(0.5, 0.62)), k=0.06)
    f.add(Sphere(g + d * 3.5, 0.95), k=0.08)


def build(seed=6661):
    global HEAD_TOP
    D = META["diam"]
    R = base_dims(D)[0]
    rng = np.random.default_rng(seed)
    f = new_field(D, 56.0, config.fdm_pick(0.115, 0.13))
    f.add(ground(R, "flagstone", seed), k=0.0)
    _wall(f, rng)
    _pelvis(f)
    _backbone(f)
    _chest(f, rng)
    _limbs(f, rng)
    _heap(f, rng)
    _floor_things(f, rng)
    _sword(f)
    _head(f)
    f.d -= config.fdm_pick(0.05, 0.075)  # a little thicker all over: cheekbones, teeth and brows of the small skulls
    HEAD_TOP = float(HD.p((0, 0.4, 2.35))[2])
    return finish(f, D, config.vox(0.0155))


def measure_height(m):
    """Top of the skull above the base top (horns and the raised claw excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bone_golem.py",
#  "items": [
#   {"id": "detail:bone_golem", "name": "Bone Golem", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.4, "preview": "dnd-minis/previews/detail/bone_golem.jpg", "hp_note": "Construct", "engraved": "Construct",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "environment": ["tomb"],
#     "features": ["bones", "horns", "rib cage", "skulls"],
#     "pose": ["tearing itself out of an ossuary wall, one fist planted, one claw raised"],
#     "race": ["bone golem"],
#     "role": ["brute"],
#     "weapons": ["claws", "fists"]}}
#  ]}
# ///

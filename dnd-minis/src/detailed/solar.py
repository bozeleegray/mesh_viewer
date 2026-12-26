"""Solar, Large, 50 mm base: the greatest of the angels, treading a fiend back into the crack it climbed out of.

Detail pass, sculpted from scratch:
- Pose: one sandalled foot on the fiend's back, the other braced on the temple floor; the greatsword is swung back over the
  head for the stroke, and the left fist hauls the fiend's chain tight.
- Solar: calm face, wind-blown hair, a sun-disc of straight and waved rays behind the head; a muscled cuirass with a sun on
  the breast, layered pauldrons, a skirt of leather straps over a wind-caught tunic, vambraces, greaves with knee-cops.
- Wings: every primary, secondary and covert is a feather of its own, front and back, on a bent arm.
- Fiend: ram's horns, a tusked roar, a spiked spine, an iron collar, claws raking the paving, one torn wing.
- Base: a flagged floor split by cracks that run out from the pit, slabs heaved up round it, tongues of hellfire.
In FDM the feathers, fingers, chain and rays are thicker, the chain has fewer links, and there are fewer straps, feathers and spikes.

Engraved HP 243 (SRD 5.1 Solar).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Local, Sphere, rot_matrix, smax
from detailed.canine import FlatCone, _basis, _n
from detailed.folk import Torus, bare_foot_ops
from detailed.rusalka import _curve, _limb
from detailed.tengu import _feather
from detailed.yokai_kit import cloth, finish, ground, lay, new_field, on

META = {"name": "Solar", "diam": 50.0, "size": "L", "height": 38.9, "color": (226, 206, 150)}
TAGS = {"category": "monster", "race": "solar", "creature_type": "celestial", "role": "champion",
        "weapons": ["greatsword"], "gear": ["greatsword", "halo", "chain"], "armor": "plate",
        "features": ["feathered wings", "halo", "long hair", "breastplate", "greatsword", "chained fiend"],
        "pose": "treading down a chained fiend, greatsword swung back over its head"}
HEAD_TOP = None


def A(*v):
    return np.array(v, float)


pick = config.fdm_pick

# ---- the solar's skeleton
PEL = Local((0.2, 0.6, 19.9), rot_matrix(8, -4, 6), 1.5)
CH = Local((-0.3, -0.7, 27.0), rot_matrix(9, 5, -20), 1.5)
HD = Local((0.1, -2.6, 36.0), rot_matrix(16, 4, 16), 1.26)
HIP = {-1: PEL.p((-1.45, 0.1, -0.4)), 1: PEL.p((1.45, -0.1, -0.4))}
KNEE = {-1: A(-4.6, 0.7, 10.6), 1: A(4.4, -8.9, 17.6)}
ANK = {-1: A(-5.6, 5.4, 2.7), 1: A(3.6, -6.9, 8.9)}
FOOT = {-1: A(-0.55, -1.0, 0), 1: A(0.1, -1.0, 0)}
SOLE = {-1: 0.95, 1: 7.2}
SH = {-1: CH.p((-3.35, 0.2, 2.35)), 1: CH.p((3.35, 0.0, 2.2))}
ELB = {-1: A(-11.3, 1.4, 34.6), 1: A(9.3, -4.6, 25.0)}
WR = {-1: A(-8.6, -2.6, 40.6), 1: A(8.9, -11.0, 27.2)}
GRIP = A(-7.6, -3.0, 42.6)
SWORD = _n(A(0.62, 0.16, 0.77))
FIST = A(8.7, -12.9, 27.8)
# ---- the fiend
FH = Local((4.6, -14.6, 5.2), rot_matrix(-24, 6, 10), 1.55)
COLLAR = A(4.4, -11.4, 5.0)


# ------------------------------------------------------------------ the fiend, its pit and the floor
def _floor(f, rng):
    f.add(ground(25.0, "flagstone", 1611, h=0.6), k=0.0)
    # cracks running out from the pit
    c = A(4.0, -6.0, 0)
    for j, a in enumerate(np.radians((-160, -128, -62, -12, 34, 78, 122, 172))):
        d, s = A(math.cos(a), math.sin(a), 0), A(-math.sin(a), math.cos(a), 0)
        L = min(24.0, 9.0 + rng.uniform(8, 13))
        P = [c + d * (6 + (L - 6) * t) + s * (rng.uniform(-1.1, 1.1) if t else 0) + A(0, 0, 0.55 + 0.3 * t) for t in np.linspace(0, 1, 7)]
        for i in range(6):
            f.sub(Cone(P[i], P[i + 1], 0.72 - 0.07 * i, 0.65 - 0.07 * i), k=pick(0.08, 0.35))
    # paving slabs heaved up round the rim
    for j, (a, r, tilt, w) in enumerate(((-172, 10.4, 26, 2.7), (150, 10.0, 34, 2.4), (104, 7.6, 30, 2.8), (62, 9.4, 38, 2.5), (22, 11.2, 28, 2.9), (-14, 13.0, 24, 2.3))):
        q = math.radians(a)
        p = c + A(math.cos(q), math.sin(q), 0) * r
        if (abs(p[0] - ANK[-1][0]) < 3.4 and abs(p[1] - 4.0) < 4.0) or math.hypot(p[0], p[1]) > 21:
            continue
        M = rot_matrix(0, 0, a) @ rot_matrix(0, tilt, 0) @ rot_matrix(0, 0, rng.uniform(-18, 18))
        f.add(Box(p + A(0, 0, 1.45), (2.1, w, 0.62), 0.12, M), k=0.06)
        if not config.FDM:
            f.sub(Cone(p + A(0, 0, 0.7) + M @ A(-2.2, -0.6, 0.72), p + A(0, 0, 0.7) + M @ A(2.2, 0.8, 0.72), 0.2), k=0.06)
    for _ in range(26):  # rubble
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(7, 20)
        p = c + A(math.cos(a), math.sin(a), 0) * r
        if math.hypot(p[0], p[1]) < 21.5:
            e = rng.uniform(0.45, 1.0)
            f.add(Box(lay(f, p[0], p[1], 0.05, 1.6), (e, e * 0.8, e * 0.6), 0.1, rot_matrix(*rng.uniform(0, 90, 3))), k=0.05)


def _flames(f):
    """Tongues of hellfire licking up round the fiend's flanks: broad leaves of fire with a twisting point and a lesser tongue."""
    for x, y, h, a, w in ((-4.9, -5.6, 9.5, 200, 1.7), (-2.2, -1.6, 7.0, 130, 1.5), (3.0, 0.9, 8.6, 95, 1.8), (8.6, -0.6, 10.5, 60, 1.8), (12.0, -4.4, 7.0, 15, 1.5)):
        q = math.radians(a)
        o, e, t = A(x, y, 0.4), A(math.cos(q), math.sin(q), 0), A(-math.sin(q), math.cos(q), 0)
        for sg, hh, ww in ((1, 1.0, 1.0), (-1, 0.58, 0.72)):
            C = np.array(_curve([o + t * sg * 0.3 * w, o + t * sg * 1.05 * w + A(0, 0, 0.3 * h * hh) + e * 0.7,
                                 o + t * sg * 0.45 * w + A(0, 0, 0.66 * h * hh) + e * 0.4, o + t * sg * 1.25 * w + A(0, 0, h * hh) + e * 1.3], 5))
            for i in range(len(C) - 1):
                u = i / (len(C) - 2)
                r = max(w * ww * (0.75 + 0.35 * math.sin(math.pi * min(1, 1.5 * u))) * (1 - u) ** 0.5, pick(0.36, 0.6))
                g = C[i + 1] - C[i]
                f.add(Ellipsoid((C[i] + C[i + 1]) / 2, (max(0.55 * r, pick(0.38, 0.62)), r, np.linalg.norm(g) * 0.8 + 0.3), _basis(g, t)), k=0.2)


def _fiend(f, rng):
    L = FH
    # back and shoulders heaving out of the pit
    ops = [("add", Ellipsoid((3.8, -5.4, 1.8), (6.2, 5.6, 4.6)), 0.3),
           ("add", Ellipsoid((3.8, -7.6, 3.2), (6.9, 3.4, 3.1), rot_matrix(0, 0, 4)), 0.8),
           ("add", _limb([A(3.9, -8.0, 4.4), A(4.3, -11.0, 4.9), L.p((0, 0.7, -0.1))], [3.1, 2.7, 2.2]), 0.7)]
    for sx in (-1, 1):
        ops += [("add", Ellipsoid((3.8 + sx * 3.0, -5.0, 4.0), (2.0, 3.0, 2.2), rot_matrix(12, sx * 22, sx * 14)), 0.35),  # shoulder blades
                ("add", _limb([A(3.9 + sx * 1.2, -9.8, 5.9), A(3.8 + sx * 3.6, -8.4, 5.2), A(3.8 + sx * 6.0, -8.0, 3.8)], [1.2, 1.5, 1.4]), 0.4)]
    # arms: the right flung forward, claws raking the floor; the left doubled up, heaving at the rim
    arms = ((A(-2.4, -8.2, 3.5), A(-8.2, -8.6, 5.3), A(-10.4, -13.6, 2.0), A(-0.35, -0.94, 0)),
            (A(10.0, -8.2, 3.6), A(15.6, -5.6, 5.9), A(16.6, -10.4, 2.1), A(0.1, -1.0, 0)))
    for sh, el, wr, fw in arms:
        u, v = _n(el - sh), _n(wr - el)
        up = A(0, 0, 1)
        ops += [("add", Ellipsoid(sh + u * 0.6, (2.0, 2.1, 2.6), _basis(u, up)), 0.6),
                ("add", _limb([sh, el], [1.6, 1.15]), 0.4),
                ("add", Ellipsoid(sh * 0.45 + el * 0.55 + up * 0.55, (1.15, 1.1, 2.1), _basis(u, up)), 0.25),
                ("add", Ellipsoid(sh * 0.45 + el * 0.55 - up * 0.6, (1.1, 1.0, 2.2), _basis(u, up)), 0.25),
                ("add", _limb([el, el * 0.65 + wr * 0.35, wr], [1.2, 1.45, 0.85]), 0.35),
                ("add", Cone(el, el - v * 1.9 + up * 0.5, 0.75, pick(0.32, 0.55)), 0.15)]  # elbow spur
        sd = np.cross(fw, up)
        ops.append(("add", Ellipsoid(wr + fw * 1.1 - up * 0.35, (1.35, 1.4, 0.72), _basis(up, fw)), 0.4))
        for i in range(4):  # knuckled fingers and claws dug into the stone
            q = (i - 1.5)
            b = wr + fw * 1.9 + sd * q * 0.8 - up * 0.2
            g = _n(fw + sd * q * 0.24)
            ops += [("add", _limb([b, b + g * 1.2 + up * 0.55, b + g * 2.3 - up * 0.35], [0.56, 0.6, 0.5], 4), 0.12),
                    ("add", Cone(b + g * 2.2 - up * 0.3, b + g * 3.3 - up * 1.05, 0.42, pick(0.3, 0.5)), 0.05)]
        t = -1 if sh[0] > 4 else 1
        b = wr + fw * 0.7 - sd * t * 1.0
        ops += [("add", _limb([b, b - sd * t * 0.9 + fw * 0.8 + up * 0.1, b - sd * t * 1.2 + fw * 1.8 - up * 0.7], [0.6, 0.55, pick(0.32, 0.5)], 4), 0.12)]
    before = f.d.copy()
    f.apply_ops(ops)
    _hide(f, before, 7)
    del before
    for i in range(5):  # ribs through the hide
        for sx in (-1, 1):
            P = [f.surface_point(A(3.8, -4.6 + 1.1 * i - 1.4, 1.2), _n(A(sx * math.sin(t), 0.12 * i, math.cos(t))), 9) for t in np.radians((40, 55, 70, 85))]
            if all(p is not None for p in P):
                f.add(_limb(P, [0.3, 0.34, 0.3], 3), k=0.3)
    # torn wing: arm, fingers and a ragged membrane folded down on the floor behind
    r0, w1 = A(8.4, -3.2, 5.2), A(14.4, 3.4, 9.2)
    tips = [A(18.8, 9.2, 1.0), A(13.8, 14.4, 0.7), A(8.8, 11.4, 0.7)]
    f.add(_limb([r0, r0 * 0.45 + w1 * 0.55 + A(0.6, -0.6, 0.6), w1], [1.15, 0.8, 0.75]), k=0.4)
    f.add(Cone(w1, w1 + A(0.5, -0.8, 1.9), 0.55, pick(0.32, 0.55)), k=0.15)
    prev = None
    for i, t in enumerate(tips):
        mid = (w1 + t) / 2 + A(0.5, 0.7, 1.3)
        f.add(_limb([w1, mid, t], [0.62, 0.52, pick(0.42, 0.55)], 6), k=0.15)
        if prev is not None:
            f.add(cloth([w1 + (prev[1] - w1) * 0.02, (w1 + prev[0]) / 2, prev[0], (prev[0] + prev[1]) / 2, prev[1]],
                        [w1 + (t - w1) * 0.02, (w1 + mid) / 2, mid, (mid + t) / 2, t], wave=0.25, n=2, rag=0.0, half=pick(0.4, 0.58), belly=-0.7, out=(-0.6, 0.6, -0.3), size=13), k=0.12)
        prev = (mid, t)
    for q, a in ((A(15.6, 8.6, 2.6), 40), (A(12.2, 9.6, 3.4), 10), (A(11.2, 12.8, 0.7), 60)):  # rents
        f.sub(Ellipsoid(q, (0.55, 2.4, 1.7), rot_matrix(0, 0, a)), k=0.1)
    # head: snarling, ram-horned
    E = lambda c, r, R=None: L.ell(c, r, R)  # noqa: E731
    lim = lambda P, r, n=6: _limb([L.p(p) for p in P], [q * L.s for q in r], n)  # noqa: E731
    h = [("add", E((0, 0.2, 0.3), (1.6, 1.75, 1.45)), 0.3), ("add", E((0, -1.2, 0.0), (1.12, 1.3, 0.8)), 0.4),
         ("add", E((0, -0.75, -1.75), (1.0, 1.45, 0.42), rot_matrix(26, 0, 0)), 0.3)]
    for sx in (-1, 1):
        h += [("add", E((sx * 1.05, -0.75, -0.15), (0.6, 0.7, 0.5)), 0.25),  # cheekbone
              ("add", lim([(sx * 1.25, 0.3, -0.2), (sx * 1.15, -0.1, -1.2), (sx * 0.8, -1.1, -1.95)], [0.55, 0.5, 0.4]), 0.25),  # jaw
              ("sub", E((sx * 0.66, -1.55, 0.52), (0.42, 0.4, 0.27), rot_matrix(0, sx * 24, 0)), 0.08),
              ("add", E((sx * 0.64, -1.3, 0.5), (0.34, 0.34, 0.27)), 0.03),
              ("add", lim([(sx * 0.12, -1.95, 0.55), (sx * 0.7, -1.75, 0.95), (sx * 1.4, -0.95, 1.15)], [0.3, 0.34, 0.24]), 0.1)]
    h += [("sub", E((0, -1.75, -1.05), (0.85, 1.3, 0.62), rot_matrix(14, 0, 0)), 0.1),
          ("add", E((0, -1.15, -1.5), (0.42, 1.05, 0.22), rot_matrix(20, 0, 0)), 0.05),  # tongue
          ("add", E((0, -2.3, 0.12), (0.5, 0.35, 0.33)), 0.15)]
    for sx in (-1, 1):
        h += [("sub", L.sphere((sx * 0.24, -2.62, 0.06), 0.13), 0.04),
              ("add", lim([(sx * 0.2, -2.35, 0.36), (sx * 0.62, -1.95, 0.12), (sx * 1.0, -1.35, -0.3)], [0.13, 0.16, 0.14]), 0.05),  # snarl fold
              ("add", L.cone((sx * 0.72, -1.75, -2.1), (sx * 0.95, -2.15, -0.9), 0.27, pick(0.2, 0.34)), 0.04),  # tusks
              ("add", L.cone((sx * 0.52, -2.1, -0.3), (sx * 0.5, -2.16, -1.0), 0.23, pick(0.2, 0.32)), 0.03)]
        if not config.FDM:
            h += [("add", L.cone((sx * x, y, -0.35), (sx * x, y, -0.7), 0.2, 0.19), 0.03) for x, y in ((0.17, -2.2), (0.78, -1.6))]
            h += [("add", L.cone((sx * x, y, -2.15), (sx * x, y - 0.05, -1.8), 0.2, 0.19), 0.03) for x, y in ((0.22, -1.85),)]
        H = [(sx * 0.95, -0.1, 1.2), (sx * 1.9, 0.6, 2.1), (sx * 2.9, 1.1, 1.7), (sx * 3.2, 0.7, 0.4), (sx * 2.9, -0.4, -0.3), (sx * 2.75, -1.35, 0.25)]
        h.append(("add", lim(H, [0.72, 0.68, 0.6, 0.5, 0.38, pick(0.22, 0.36)], 7), 0.12))
        h += [("add", FlatCone(L.p((sx * 1.4, 0.1, 0.1)), L.p((sx * 2.4, 0.5, -0.9)), 0.62, 0.3, pick(0.9, 1.2), side=L.R @ A(0, 0.6, 1), rr=0.25), 0.12)]
    f.apply_ops(h)
    for sx in (-1, 1):  # growth rings on the horns
        H = [L.p(q) for q in ((sx * 0.95, -0.1, 1.2), (sx * 1.9, 0.6, 2.1), (sx * 2.9, 1.1, 1.7), (sx * 3.2, 0.7, 0.4), (sx * 2.9, -0.4, -0.3), (sx * 2.75, -1.35, 0.25))]
        Q = np.array(_curve(H, 7))
        r = np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, 6), [0.72, 0.68, 0.6, 0.5, 0.38, 0.25]) * L.s
        for i in range(3, len(Q) - 9, 2):
            f.add(Torus(Q[i], Q[i + 1] - Q[i - 1], r[i] - 0.1, 0.24), k=0.08)
    # spikes down the nape and spine, beside the foot
    for i in range(pick(6, 4)):
        t = i / pick(5, 3)
        p = on(f, A(3.9, -12.2 + 10.6 * t, 2.0), (0.0, 0.1, 1), -0.3)
        if abs(p[1] - ANK[1][1] + 1.2) > 3.4:
            f.add(Cone(p, p + A(0, 0.8, 1.7), 0.75, pick(0.32, 0.55)), k=0.15)
    n = _n(A(0.0, -1.0, 0.25))
    f.add(Torus(COLLAR, n, 2.75, pick(0.62, 0.7)), k=0.05)  # iron collar
    for a in np.linspace(0, 2 * math.pi, 9)[:-1]:
        M = _basis(n, (0, 0, 1))
        f.add(Sphere(COLLAR + M @ A(math.cos(a), math.sin(a), 0) * 3.3, 0.45), k=0.05)


def _hide(f, before, seed):
    """Scaly hide over what the fiend added to the field: cells of a random lattice with creases between them."""
    I = np.argwhere((f.d < before - 0.02) & (np.abs(f.d) < 0.45))
    P = f.lo + I * f.h
    rng = np.random.default_rng(seed)
    lo, hi = P.min(0) - 1, P.max(0) + 1
    n = int(np.prod(hi - lo) / 1.15 ** 3)
    d, _ = cKDTree(rng.uniform(lo, hi, (n, 3))).query(P, k=2, workers=-1)
    q = np.clip((d[:, 1] - d[:, 0]) / 0.42, 0, 1)
    f.d[tuple(I.T)] += (pick(0.17, 0.12) * (1 - q * q * (3 - 2 * q)) - 0.05).astype(np.float32)


def _chain(f):
    """From the collar to the solar's fist, and a loose end swinging below the fist."""
    def run(P, first=0):
        P = np.array(P)
        s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
        pitch, r = pick(1.75, 2.9), pick(0.4, 0.52)
        n = int(round(s[-1] / pitch))
        for i in range(n):
            q = [np.interp((i + t) * s[-1] / n, s, P[:, k]) for t in (0.0, 0.5, 1.0) for k in range(3)]
            a, c, b = A(*q[:3]), A(*q[3:6]), A(*q[6:])
            d = _n(b - a)
            u = np.cross(d, (0.55, 0.83, 0.05))
            w = _n(u if (i + first) % 2 else np.cross(d, u))
            hl, hw = pitch * 0.5, pick(0.58, 0.92)
            for sg in (-1, 1):
                f.add(Cone(c - d * hl * 0.55 + w * hw * sg, c + d * hl * 0.55 + w * hw * sg, r), k=0.0)
                f.add(Cone(c + d * hl * 1.0 * sg - w * hw * 0.35, c + d * hl * 0.98 * sg + w * hw * 0.35, r), k=0.12)
    a = COLLAR + A(2.6, -0.8, 2.2)
    run([a, (a + FIST) / 2 + A(0.2, -0.1, -0.25), FIST + A(0, 0, -0.6)])
    run([FIST + A(0.3, 0, 0.6), FIST + A(1.5, 0.2, 1.3), FIST + A(2.7, 0.5, 0.0), FIST + A(3.1, 0.7, -2.6), FIST + A(2.9, 0.9, -5.0)], 1)


# ------------------------------------------------------------------ the solar
def _trunk():
    ops = []

    def E(L, c, r, k, R=None):
        ops.append(("add", L.ell(c, r, R), k))
    E(PEL, (0, 0.2, 0.0), (2.3, 1.85, 1.8), 0.0)
    ops.append(("add", _limb([PEL.p((0, 0, 0.6)), PEL.p((0, -0.1, 2.2)), CH.p((0, 0.1, -1.4))], [2.9, 2.65, 2.9]), 1.2))
    E(CH, (0, 0.1, 0.3), (2.75, 1.8, 2.6), 1.2)
    E(CH, (0, 0.4, 2.2), (3.05, 1.3, 1.2), 1.0)
    ops.append(("add", _limb([CH.p((0, 0.5, 2.4)), CH.p((0, 0.0, 4.0)), HD.p((0, 0.5, -0.9))], [2.2, 1.55, 1.5]), 0.6))
    for sx in (-1, 1):
        ops.append(("add", _limb([CH.p((sx * 0.6, 0.5, 4.0)), CH.p((sx * 1.9, 0.4, 3.15)), CH.p((sx * 3.1, 0.2, 2.6))], [0.95, 1.2, 1.1]), 0.5))
    return ops


def _cuirass(f):
    """Muscled plate: breast, belly, shoulder blades; rims at neck, arms and waist; a sun on the breast."""
    ops = []
    for sx in (-1, 1):
        ops += [("add", CH.ell((sx * 1.4, -1.2, 1.35), (1.55, 0.92, 1.2), rot_matrix(-12, sx * 14, 0)), 0.22),
                ("add", CH.ell((sx * 1.5, 1.35, 1.0), (1.2, 0.7, 1.7), rot_matrix(0, sx * 18, 0)), 0.35),
                ("add", CH.ell((sx * 2.1, 0.2, -0.7), (0.9, 1.35, 2.2), rot_matrix(0, sx * 13, 0)), 0.6)]
    f.apply_ops(ops)
    for sx in (-1, 1):
        for z, w in ((-0.55, 0.78), (-1.55, 0.76), (-2.5, 0.7)):
            p = on(f, CH.p((sx * 0.72, 0, z)), CH.R @ A(0, -1, 0))
            f.add(Ellipsoid(p + CH.R @ A(0, 0.35, 0), A(w, 0.55, 0.5) * 1.5, CH.R), k=0.18)
        for i in range(3):
            p = on(f, CH.p((sx * 0.3, 0, -0.2 - 0.8 * i)), CH.R @ A(sx, -0.75, 0))
            f.add(_limb([p + CH.R @ A(sx * 0.7, 0.5, 0.45), p + CH.R @ A(-sx * 0.6, -0.1, -0.3)], [0.38, 0.45], 3), k=0.25)
    # neck rim and waist rim
    for o, L, rad, n in ((CH.p((0, 0.1, 3.05)), CH, 0.42, 30), (PEL.p((0, 0, 1.55)), PEL, 0.62, 36), (PEL.p((0, 0, 0.95)), PEL, 0.5, 36)):
        P = [on(f, o, L.R @ A(math.cos(t), math.sin(t), 0), 0.02, 7) for t in np.linspace(0, 2 * math.pi, n + 1)]
        f.add(_limb(P, [max(rad, pick(0.3, 0.55))] * 2, 2), k=0.08)
    # sun on the breast
    fw = CH.R @ _n(A(0, -1, 0.08))
    top = max((on(f, CH.p((x, 0, 1.45)), fw) - CH.c) @ fw for x in (-1.2, 1.2))
    c = CH.p((0, 0, 1.45))
    c = c + fw * (top - (c - CH.c) @ fw)  # level with the fullest part of the breast
    M = _basis(fw, CH.R @ A(0, 0, 1))
    f.add(Cone(c - fw * 1.6, c - fw * 0.5, 1.5), k=0.15)
    for i in range(12):
        d = M @ A(math.cos(i * math.pi / 6), math.sin(i * math.pi / 6), 0)
        e = c + d * (3.1 if i % 2 == 0 else 2.3)
        g = on(f, e - fw * 3.0, fw, 0.05, 5.0)
        f.add(Cone(c + d * 1.1, g if (c - g) @ fw < 1.6 else e - fw * 0.8, 0.45, pick(0.32, 0.45)), k=0.06)
    f.add(Ellipsoid(c, (1.45, 1.45, 0.6), M), k=0.05)
    f.add(Torus(c + fw * 0.25, fw, 1.3, pick(0.27, 0.36)), k=0.05)
    # buckle
    b = on(f, PEL.p((0, 0, 1.25)), PEL.R @ A(0, -1, 0))
    f.add(Ellipsoid(b, (1.05, 0.55, 0.95), PEL.R), k=0.06)
    f.sub(Torus(b + PEL.R @ A(0, -0.5, 0), PEL.R @ A(0, 1, 0), 0.6, 0.16), k=0.05)


def _legs(f):
    for sx in (-1, 1):
        h, k, a, F = HIP[sx], KNEE[sx], ANK[sx], _n(FOOT[sx])
        u, v = _n(k - h), _n(a - k)
        fr = _n(F - u * (F @ u)) if sx < 0 else _n(A(0.1, -0.6, 0.8))
        fv = _n(F - v * (F @ v))
        s = 1.4
        ops = [("add", _limb([h, (h + k) / 2, k], [2.75, 2.35, 1.6]), 0.8),
               ("add", Ellipsoid(h * 0.45 + k * 0.55 + fr * 0.75, (1.35, 1.2, 3.4), _basis(u, fr)), 0.5),
               ("add", _limb([k, k * 0.65 + a * 0.35 - fv * 0.55, a], [1.5, 1.75, 0.98]), 0.4),
               ("add", Ellipsoid(k * 0.68 + a * 0.32 - fv * 0.95, (1.3, 1.1, 2.3), _basis(v, fv)), 0.4)]
        body, det = bare_foot_ops(a, F, SOLE[sx], s * 1.08)
        f.apply_ops(ops + body + det)
        # greave: shell over the shin with a ridge, rims, and a knee-cop with a sun boss
        f.add(_limb([k + v * 1.5 + fv * 0.28, k * 0.6 + a * 0.4 + fv * 0.32, a - v * 0.9 + fv * 0.22], [1.72, 1.65, 1.22]), k=0.05)
        f.add(_limb([k + v * 1.6 + fv * 1.75, k * 0.5 + a * 0.5 + fv * 1.68, a - v * 1.0 + fv * 1.2], [0.42, 0.42, 0.36]), k=0.2)
        for o, r in ((k + v * 1.7, 1.75), (a - v * 0.95, 1.25)):
            f.add(Torus(o + fv * 0.2, v, r, pick(0.36, 0.5)), k=0.06)
        kc = k + _n(fr + fv) * 0.75
        kn = _n(fr + fv)
        f.add(Ellipsoid(kc, (1.75, 1.75, 1.15), _basis(kn, v)), k=0.1)
        f.add(Torus(kc + kn * 0.35, kn, 1.5, pick(0.3, 0.45)), k=0.08)
        f.add(Sphere(kc + kn * 1.05, 0.62), k=0.08)
        # sandal: sole and straps
        up = A(0, 0, 1)
        g = A(a[0], a[1], SOLE[sx])
        f.add(Box(g + F * 1.55 * s + up * 0.05, (1.15 * s, 2.55 * s, 0.36), 0.33, _basis(up, F)), k=0.1)
        for q, rr in ((0.75, 1.15), (1.75, 1.2)):
            f.add(Torus(g + F * q * s + up * 0.55, _n(F + up * 0.35), rr, pick(0.34, 0.5)), k=0.08)


def _skirt(f, rng):
    """Tunic blown back between the legs, two tiers of studded leather straps over it."""
    def ring(t, r, z):
        return PEL.p((r * 1.12 * math.sin(t), -r * math.cos(t), z))
    # the tunic: panels hanging from the belt, out over the raised thigh, streaming to the back
    def panel(t0, t1, ln, blow, seed, flare=1.0):
        T = np.linspace(t0, t1, 7)
        top = [ring(t, 1.75, 0.6) for t in T]
        bot = [ring(t, 1.75 + 1.55 * flare, 0.6 - ln) + A(*blow) for t in T]
        f.add(cloth(top, bot, wave=0.62, n=2.6, half=pick(0.42, 0.6), rag=0.35, seed=seed, belly=0.5, out=PEL.R @ A(math.sin((t0 + t1) / 2), -math.cos((t0 + t1) / 2), 0), size=13), k=0.12)
    panel(math.radians(78), math.radians(182), 5.6, (2.3, 2.2, 0.6), 0.4, 1.25)
    panel(math.radians(168), math.radians(262), 5.9, (1.4, 2.4, 0.0), 2.2, 1.1)
    panel(math.radians(-104), math.radians(-28), 5.4, (0.2, -0.6, 0.0), 3.9, 0.9)
    n = pick(17, 13)
    for tier, (ln, w, off) in enumerate(((3.9, 0.98, 0.0), (2.2, 0.95, 0.5))):
        for i in range(n):
            t = 2 * math.pi * (i + off) / n
            o = PEL.p((0, 0, 0.75))
            d = PEL.R @ A(math.sin(t), -math.cos(t), 0)
            p = on(f, o, d, 0.0, 6)
            P = [p]
            for q in (0.35, 0.7, 1.0):  # each strap follows whatever lies under it
                e = o - A(0, 0, ln * 1.5 * q) * (0.75 if d[1] < -0.3 and d[0] > -0.35 else 1.0)
                g = f.surface_point(e, _n(d + A(0, 0, 0.12)), 9.0)
                r = 2.6 + 1.9 * q
                far = e + d * r * 1.5 if g is None or (g - e) @ d < r else g
                P.append(far + d * (0.15 + 0.12 * tier))
            for a, b in zip(P[:-1], P[1:]):
                f.add(FlatCone(a, b, w * pick(0.78, 0.86), w * pick(0.78, 0.86), pick(0.85, 1.15), side=np.cross(b - a, d), rr=0.2), k=0.05)
            f.add(Sphere(P[-1] - _n(P[-1] - P[-2]) * 0.1 + d * pick(0.35, 0.5), 0.45), k=0.05)


def _fist(f, c, axis, palm, r, wr, s=1.3):
    """A fist round a bar of radius r at c. palm: from the palm toward the bar."""
    axis = _n(axis)
    palm = _n(palm - axis * (palm @ axis))
    side = np.cross(axis, palm)
    q = lambda v: max(v * s, pick(0.31, 0.52))  # noqa: E731
    o = c - palm * (r + 0.4 * s)
    f.add(_limb([wr, o], [0.72 * s, 0.75 * s], 2), k=0.25)
    f.add(Ellipsoid(o, A(0.58, 1.12, 0.98) * s, np.stack([palm, axis, np.cross(palm, axis)], 1)), k=0.25)
    at = lambda a, h, e: c + (-palm * math.cos(a) + side * math.sin(a)) * (r + e * s) + axis * h * s  # noqa: E731
    for i in range(4):
        h = (i - 1.5) * 0.56
        f.add(_limb([at(math.radians(a), h, e) for a, e in ((15, 0.2), (55, 0.34), (95, 0.22), (130, 0.3), (175, 0.14))], [q(0.34), q(0.35), q(0.31), q(0.32), q(0.27)], 4), k=0.05)
    f.add(_limb([at(math.radians(-a), h, e) for a, h, e in ((5, 0.75, 0.1), (50, 1.0, 0.25), (105, 0.8, 0.2))], [q(0.42), q(0.37), q(0.3)], 4), k=0.08)


def _arms(f):
    for sx in (-1, 1):
        sh, el, wr = SH[sx], ELB[sx], WR[sx]
        u, v = _n(el - sh), _n(wr - el)
        out = _n(np.cross(u, v))
        fr = _n(np.cross(out, u))
        s = 1.42
        f.apply_ops([("add", Ellipsoid(sh + u * 0.6, A(1.35, 1.4, 1.85) * s, _basis(u, fr)), 0.5),
                     ("add", _limb([sh, el], [1.05 * s, 0.76 * s]), 0.5),
                     ("add", Ellipsoid(sh + (el - sh) * 0.62 + fr * 0.6, A(0.84, 0.84, 1.5) * s, _basis(u, fr)), 0.22),
                     ("add", Ellipsoid(sh + (el - sh) * 0.56 - fr * 0.6, A(0.8, 0.72, 1.7) * s, _basis(u, fr)), 0.25),
                     ("add", Sphere(el - fr * 0.15, 0.76 * s), 0.25),
                     ("add", _limb([el, el * 0.65 + wr * 0.35, wr], [0.82 * s, 0.98 * s, 0.6 * s]), 0.4)])
        # vambrace with rims and a ridge
        a, b = el * 0.72 + wr * 0.28, el * 0.08 + wr * 0.92
        f.add(_limb([a, (a + b) / 2, b], [1.55, 1.42, 1.1], 4), k=0.05)
        f.add(_limb([a - out * 1.42 * sx, b - out * 1.0 * sx], [0.4, 0.35], 2), k=0.18)
        for p, r in ((a, 1.5), (b, 1.08)):
            f.add(Torus(p, v, r, pick(0.34, 0.5)), k=0.06)
        # arm ring
        f.add(Torus(sh + (el - sh) * 0.66, u, pick(1.5, 1.45), pick(0.34, 0.5)), k=0.06)
        # pauldron: three lames over a cap, each with a rim
        ax = _n(u * 0.75 + _n(sh - CH.p((0, 0, 1.6))) * 0.5)
        up = _n(A(0, 0, 1) - ax * ax[2] + A(0, 0, 0.001))
        M = _basis(ax, up)
        for j, (q, r) in enumerate(((2.55, 1.95), (1.45, 2.25), (0.3, 2.45))):
            c = sh + ax * q * 0.85 + up * 0.35
            f.add(Ellipsoid(c, (r, r, 1.25), M), k=0.04)
            f.add(Torus(c + ax * 0.25, ax, r - 0.12, pick(0.3, 0.42)), k=0.06)
        b = on(f, sh + up * 0.3, _n(up + ax * 0.2), 0.0, 5)
        f.add(Sphere(b, 0.7), k=0.1)
    _fist(f, GRIP, SWORD, _n(GRIP - WR[-1]) + A(0.25, -0.4, 0.2), 0.62, WR[-1])
    _fist(f, FIST, A(-0.1, 0.05, 1), _n(FIST - WR[1]), 0.6, WR[1])


def _sword(f):
    d = SWORD
    flat = _n(np.cross(d, (0.25, 1.0, 0.0)))  # edge direction: the flat of the blade faces the front
    n = np.cross(d, flat)
    f.add(Cone(GRIP - d * 3.6, GRIP + d * 2.0, 0.62), k=0.0)
    for i in range(8):
        f.add(Torus(GRIP + d * (-3.0 + 0.62 * i), d, 0.6, 0.2), k=0.06)
    f.add(Sphere(GRIP - d * 4.2, 1.05), k=0.1)
    f.add(Torus(GRIP - d * 4.2, n, 1.0, 0.26), k=0.06)
    g = GRIP + d * 2.3
    for sg in (-1, 1):  # guard: two small wings
        f.add(_limb([g, g + flat * sg * 2.0 + d * 0.1, g + flat * sg * 3.7 + d * 1.1], [0.72, 0.62, pick(0.42, 0.55)]), k=0.1)
        f.add(_limb([g + flat * sg * 0.8 + d * 0.3, g + flat * sg * 2.4 + d * 1.3], [0.45, pick(0.34, 0.52)], 3), k=0.1)
    f.add(Ellipsoid(g, (1.2, 1.2, 0.85), _basis(n, d)), k=0.08)
    L, w0, w1, th = 22.5, 1.55, 1.15, pick(0.55, 0.7)
    b = g + d * 0.4

    def blade(X, Y, Z):
        q = (X - b[0], Y - b[1], Z - b[2])
        a, s, t = (e[0] * q[0] + e[1] * q[1] + e[2] * q[2] for e in (d, flat, n))
        u = np.clip(a / L, 0, 1)
        W = w0 + (w1 - w0) * u
        W = np.minimum(W, np.clip((L - a) * 0.3, 0, 9) + 0.12)
        W = W + 0.28 * np.exp(-((a - 1.2) / 0.8) ** 2)
        s = np.abs(s)
        half = th * (1.0 - 0.42 * np.clip(s / np.maximum(W, 0.3), 0, 1)) - 0.24 * np.exp(-(s / 0.36) ** 4) * (a < L * 0.62) * (a > 0.8)
        return smax((s - W) * 0.85, smax(np.abs(t) - half, np.maximum(-a, a - L), 0.05), 0.12) * 0.85
    e = b + d * L
    f.add(Func(blade, np.minimum(b, e) - 2.2, np.maximum(b, e) + 2.2), k=0.05)


def _head(f, rng):
    L = HD
    E = lambda c, r, R=None: L.ell(c, r, R)  # noqa: E731
    lim = lambda P, r, n=6: _limb([L.p(p) for p in P], [q * L.s for q in r], n)  # noqa: E731
    ops = [("add", E((0, 0.3, 0.35), (1.55, 1.75, 1.75)), 0.3), ("add", E((0, -0.62, -0.75), (1.16, 1.1, 1.4)), 0.35),
           ("add", E((0, -1.42, -1.72), (0.5, 0.4, 0.38)), 0.25)]
    for sx in (-1, 1):
        ops += [("add", E((sx * 0.78, -1.28, -0.5), (0.46, 0.42, 0.42)), 0.25),
                ("add", lim([(sx * 1.2, -0.2, -0.9), (sx * 0.9, -0.85, -1.55), (sx * 0.35, -1.35, -1.85)], [0.35, 0.34, 0.3]), 0.25),
                ("sub", E((sx * 0.6, -1.8, 0.1), (0.46, 0.32, 0.27)), 0.12)]
    ops += [("add", lim([(0, -1.62, 0.5), (0, -1.93, -0.1), (0, -2.12, -0.48)], [0.22, 0.22, 0.27]), 0.1)]
    for sx in (-1, 1):
        ops += [("add", E((sx * 0.24, -1.88, -0.55), (0.19, 0.22, 0.17)), 0.06),
                ("add", E((sx * 0.6, -1.48, 0.08), (0.4, 0.33, 0.26)), 0.02),
                ("add", lim([(sx * 0.22, -1.7, 0.04), (sx * 0.6, -1.84, 0.26), (sx * 1.04, -1.48, 0.1)], [0.14, 0.15, 0.12]), 0.04),
                ("add", lim([(sx * 0.12, -1.8, 0.42), (sx * 0.58, -1.82, 0.62), (sx * 1.2, -1.36, 0.42)], [0.2, 0.21, 0.15]), 0.1)]
    ops += [("add", lim([(-0.45, -1.68, -1.06), (0, -1.86, -0.98), (0.45, -1.68, -1.06)], [0.13, 0.18, 0.13]), 0.05),
            ("add", lim([(-0.38, -1.66, -1.3), (0, -1.82, -1.34), (0.38, -1.66, -1.3)], [0.14, 0.2, 0.14]), 0.05)]
    f.apply_ops(ops)
    # halo: ring and a crown of straight and waved rays, square to the head, bedded in the hair
    n = L.R @ _n(A(0, 1, -0.12))
    c = L.p((0, 1.75, 0.55))
    M = _basis(n, L.R @ A(0, 0, 1))
    f.add(Torus(c, n, 3.55, pick(0.55, 0.65)), k=0.1)
    f.add(Torus(c, n, 2.7, pick(0.4, 0.55)), k=0.1)
    m = 16
    for i in range(m):
        t = 2 * math.pi * (i + 0.5) / m
        d, s = M @ A(math.cos(t), math.sin(t), 0), M @ A(-math.sin(t), math.cos(t), 0)
        if d[2] < -0.62:  # the neck and the wings are there
            continue
        f.add(Cone(c + d * 2.6, c + d * 3.6, pick(0.42, 0.55)), k=0.08)
        if i % 2:
            f.add(FlatCone(c + d * 3.6, c + d * 6.1, 0.72, pick(0.3, 0.52), pick(0.85, 1.15), side=s, rr=0.25), k=0.08)
        else:
            f.add(_limb([c + d * 3.6, c + d * 4.3 + s * 0.28, c + d * 5.0 - s * 0.25, c + d * 5.5], [0.52, 0.45, 0.42, pick(0.32, 0.53)], 5), k=0.08)
    f.add(L.cone((0, 1.0, 0.5), (0, 1.65, 0.55), 1.2), k=0.2)
    f.add(Ellipsoid(c, (1.75, 1.75, 0.95), M), k=0.08)  # boss at the back, tied to the ring by spokes
    f.add(Torus(c + n * 0.55, n, 1.25, pick(0.28, 0.4)), k=0.06)
    for i in range(8):
        d = M @ A(math.cos(i * math.pi / 4), math.sin(i * math.pi / 4), 0)
        f.add(Cone(c + d * 1.5, c + d * 2.8, pick(0.4, 0.55)), k=0.08)
    # hair: parted, swept back from the brow and streaming to its left
    f.add(E((0, 0.5, 0.6), (1.7, 1.75, 1.68)), k=0.1)
    for sx in (-1, 1):
        f.add(lim([(sx * 0.9, 0.7, 0.4), (sx * 1.05, 1.1, -1.2), (sx * 0.9 + 0.4, 1.7, -2.6)], [0.9, 0.75, 0.5]), k=0.3)
        for i in range(7):
            q = i / 6
            z = 1.95 - 2.1 * q
            y0 = -1.25 + 1.0 * q
            P = [(sx * (0.12 + 1.15 * q), y0, z + 0.28), (sx * (0.95 + 0.85 * q), y0 + 0.65, z + 0.38 - 0.3 * q), (sx * (1.75 + 0.25 * q), 0.6, z - 0.75),
                 (sx * 2.0 + 0.2, 1.2, z - 1.9 - 0.25 * q), (sx * 2.1 + 0.6 + 0.25 * (i % 3), 1.9 + 0.3 * (i % 2), z - 2.7 - 0.3 * (i % 2))]
            f.add(lim(P, [0.26, 0.33, 0.36, 0.36, pick(0.25, 0.42)]), k=0.03)
    for i in range(-4, 5):  # over the crown and down the back, in front of and below the halo
        x = 0.36 * i
        P = [(x * 1.2, 1.5, -0.9), (x * 1.5 + 0.1, 2.5, -2.1), (x * 1.7 + 0.3, 3.0 - 0.1 * abs(i), -3.6), (x * 1.6 + 0.9 + 0.2 * (i % 2), 3.7 - 0.12 * abs(i), -5.2), (x * 1.9 + 2.0, 4.0 + 0.4 * (i % 2), -6.6 - 0.8 * (i % 2))]
        f.add(lim(P, [0.42, 0.5, 0.5, 0.42, pick(0.25, 0.42)]), k=0.06)
    # circlet with a sun
    P = [on(f, L.p((0, 0.35, 1.2)), L.R @ A(math.cos(t), math.sin(t), 0.02), 0.0, 4) for t in np.linspace(-math.pi, 0, 19)]
    f.add(_limb(P, [pick(0.34, 0.5)] * 2, 2), k=0.05)
    f.add(Sphere(P[9], 0.6), k=0.05)


def _wing(f, sx, root, R, s=1.0):
    """Feathered wing on a bent arm. Local frame: x out from the body, y back, z up; three layers in front, two behind."""
    P = lambda a, z, y=0.0: root + R @ (A(sx * a, y + 0.012 * a * a, z) * s)  # noqa: E731
    D = lambda ang, y=0.0: R @ A(sx * math.cos(math.radians(ang)), y, math.sin(math.radians(ang)))  # noqa: E731
    N = R @ A(0, -1, 0)
    sh, el, wr, tip = (0.0, 0.0), (5.6, 5.0), (9.4, 14.6), (12.2, 19.4)
    lerp = lambda p, q, t: (p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t)  # noqa: E731

    def fit(p, d, ln):  # keep the tips inside the base
        while ln > 3 and math.hypot(*(p + d * ln)[:2]) > 24.0:
            ln -= 0.25
        return ln
    # stations along the trailing side: (point on the arm, angle, primary length)
    st = []
    for i in range(pick(10, 9)):  # primaries, from the leading one inward
        t = i / pick(9, 8)
        st.append((lerp(tip, wr, t), 74 - 88 * t, 13.5 - 1.2 * t, 1.42))
    for i in range(pick(10, 8)):  # secondaries
        t = (i + 0.6) / pick(10, 8)
        st.append((lerp(wr, el, t), -18 - 36 * t, 12.6 - 3.0 * t, 1.55))
    for i in range(pick(5, 4)):  # tertials
        t = (i + 0.6) / pick(5, 4)
        st.append((lerp(el, sh, t), -56 - 24 * t, 9.4 - 2.4 * t, 1.5))
    m = len(st)
    th = pick(0.42, 0.58)
    for j, (p, a, ln, w) in enumerate(st):
        d = D(a, 0.05)
        q = P(p[0], p[1], 0.45 + 0.35 * (j % 2))
        f.add(_feather(q, d, N, fit(q, d, ln * s), w * s, th, bend=-1.1, ridge=pick(0.16, 0.08), barb=0.05), k=0.05)
    for row, (frac, w, y, off, step) in enumerate(((0.56, 1.3, 1.0, 0.0, 1), (0.36, 1.15, 1.5, 0.5, 1), (0.2, 1.05, 1.9, 0.0, 1))):  # coverts, front and back
        for j in range(m - (off > 0)):
            (p, a, ln, _), nx = st[j], st[min(j + 1, m - 1)]
            if off:
                p, a, ln = lerp(p, nx[0], 0.5), (a + nx[1]) / 2, (ln + nx[2]) / 2
            for face in (-1, 1):
                if face > 0 and row == 1 and config.FDM:
                    continue
                q = P(p[0], p[1], 0.6 + face * y * 0.62)
                d = D(a, -0.02 * face)
                l2 = fit(q, d, max(2.4, ln * frac) * s)
                f.add(_feather(q, d, N * -face, l2, w * s, th + 0.04, bend=-0.35, ridge=pick(0.14, 0.07)), k=0.05)
    # the arm itself, and a scale of small feathers along its leading edge
    arm = [P(*p, 0.6) for p in (sh, lerp(sh, el, 0.6), el, lerp(el, wr, 0.5), wr, lerp(wr, tip, 0.6), tip)]
    f.add(_limb(arm, [2.0 * s, 1.75 * s, 1.6 * s, 1.5 * s, 1.4 * s, 1.1 * s, 0.7 * s], 6), k=0.25)
    Q = np.array(_curve(arm, 6))
    for i in range(1, len(Q) - 3, 1):
        tg = _n(Q[i + 1] - Q[i - 1])
        o = _n(np.cross(tg, N)) * -sx  # to the trailing side
        r = float(np.interp(i / (len(Q) - 1), np.linspace(0, 1, 7), [2.0, 1.75, 1.6, 1.5, 1.4, 1.1, 0.7])) * s
        for face in (-1, 1):
            for v in ((-0.1, 0.75) if i % 2 else (-0.55, 0.35)):
                e = _n(N * -face * math.cos(v) + o * math.sin(v))
                c = Q[i] + e * (r - 0.05)
                f.add(Ellipsoid(c, (0.75 * s, 1.15 * s, 0.38), _basis(e, o - tg * 0.35)), k=0.05)


def build(seed=1611):
    global HEAD_TOP
    D = META["diam"]
    rng = np.random.default_rng(seed)
    f = new_field(D, 66.0, pick(0.125, 0.135))
    _floor(f, rng)
    _flames(f)
    _fiend(f, rng)
    f.apply_ops(_trunk())
    _cuirass(f)
    _legs(f)
    _skirt(f, rng)
    _wing(f, 1, CH.p((1.2, 1.7, 1.7)), rot_matrix(0, 0, -20) @ rot_matrix(-8, 0, 0) @ rot_matrix(0, 6, 0), 1.0)
    _wing(f, -1, CH.p((-1.2, 1.7, 1.7)), rot_matrix(0, 0, 4) @ rot_matrix(-14, 0, 0) @ rot_matrix(0, -14, 0), 1.0)
    _arms(f)
    _sword(f)
    _head(f, rng)
    _chain(f)
    f.d -= pick(0.02, 0.075)
    HEAD_TOP = float(HD.p((0, 0.4, 2.3))[2])
    return finish(f, D, config.vox(0.0155))


def measure_height(m):
    """Top of the head above the base top (halo, sword and wings excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/solar.py",
#  "items": [
#   {"id": "detail:solar", "name": "Solar", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 38.9, "preview": "dnd-minis/previews/detail/solar.jpg", "hp": 243, "armor_class": 21, "challenge": 21.0, "stat_block": "Solar (SRD 5.1)", "engraved": "HP 243",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["celestial"],
#     "damage": ["fire", "piercing", "radiant", "slashing"],
#     "environment": ["astral-plane", "temple"],
#     "features": ["breastplate", "chained fiend", "feathered wings", "greatsword", "halo", "long hair"],
#     "gear": ["chain", "greatsword", "halo"],
#     "immunity": ["necrotic", "poison"],
#     "pose": ["treading down a chained fiend, greatsword swung back over its head"],
#     "race": ["solar"],
#     "resistance": ["bludgeoning", "piercing", "radiant", "slashing"],
#     "role": ["champion"],
#     "weapons": ["greatsword"]}}
#  ]}
# ///

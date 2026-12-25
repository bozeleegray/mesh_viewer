"""Skeleton Warrior (#63), Medium, 25 mm base: on guard in a fencer's crouch, left foot forward and flat, right
foot back on the ball with the heel raised, knees flexed, pelvis turned a little to the left and the chest
counter-turned, a rusty notched arming sword raised in the right hand and a broken round shield held across the
body on the left forearm.

Anatomy (realism pass, #63 follow-up): skull, spine, pelvis and shoulder girdle from the undead kit, with the ribs
sloping down from the spine so the costal cartilage climbs back to the sternum (`ribcage_ops(droop=...)`); long
bones modelled here with waisted diaphyses that flare into their joint ends: femur with head, waisted neck,
greater and lesser trochanters, a forward bow, linea aspera and two rear-bulging condyles; patella; tibia with a
split plateau, tuberosity, a sharp anterior crest and medial malleolus; slender fibula with head and lateral
malleolus; humerus with head, greater tubercle, deltoid tuberosity and a flattened distal end with epicondyles,
trochlea and capitulum; ulna with an olecranon hook tapering to the wrist, radius with a disc head widening to a
broad distal end; arched skeletal feet (talus, calcaneus with heel tuber, navicular, cuneiforms, five metatarsals
on their heads, phalanges), the rear foot rolled up on the ball. Finger bones grip the sword and the shield handle.

Gear: an arming sword with a lenticular, distally tapered blade (bevelled edges, fuller, ogival point), edge
notches and rust pits, a curved cross-guard with knobbed quillons, a wrapped grip and a peened wheel pommel; a
broken planked round shield with wood grain, iron rim, boss and rivets, built in its own field so the bone
texture never reaches it. A tattered loincloth scrap hangs from a cord round the pelvis. Flagstone crypt floor.

Second realism pass: bone shafts, ribs and the shield rim are single seamless tubes (`undead.Tube`) rather than
chains of separately blended segments, which left a bead-like ring at every joint; curved shoulder blades wrapping
the thorax with a spine, acromion and coracoid (`ribcage_ops(curved_scapula=True)`); regional vertebrae
(`spine_ops(anatomical=True)`).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, Sphere, frame, rot_matrix
from detailed.canine import _basis, _n
from detailed.membrane import membrane_ops, polyline
from detailed.undead import (Tube, bone_grip_ops, ik, pelvis_ops, rf, ribcage_ops, skull_ops, spine_ops,
                             tube_ops)

META = {"name": "Skeleton Warrior", "diam": 25.0, "size": "M", "height": 31.0, "color": (214, 204, 182)}
TAGS = {"category": "monster", "race": "skeleton", "creature_type": "undead", "role": "warrior",
        "weapons": ["arming sword"], "gear": ["round shield"], "armor": "none", "features": ["loincloth", "bones"], "pose": "guard stance"}
HEAD_TOP = None
BLADE = 10.0
UP = np.array([0.0, 0.0, 1.0])


class Disc(Func):
    """Round shield board: centre c, front normal n, radius R, thickness t, front face domed by `dome`."""

    def __init__(self, c, n, R, t, dome=0.0, up=(0, 0, 1)):
        self.c, self.R, self.t, self.dome = np.asarray(c, float), float(R), float(t), float(dome)
        self.M = _basis(n, up)  # columns: a, b, n
        r = self.R + self.t + self.dome
        super().__init__(self._d, self.c - r, self.c + r)

    def _d(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        M = self.M
        qa = M[0, 0] * dx + M[1, 0] * dy + M[2, 0] * dz
        qb = M[0, 1] * dx + M[1, 1] * dy + M[2, 1] * dz
        qn = M[0, 2] * dx + M[1, 2] * dy + M[2, 2] * dz
        rad = np.sqrt(qa * qa + qb * qb)
        qn = qn - self.dome * np.clip(1.0 - (rad / self.R) ** 2, 0.0, 1.0)
        rr = min(0.3, self.t * 0.4)
        q0 = rad - self.R + rr
        q1 = np.abs(qn) - self.t / 2 + rr
        return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - rr


def shield_ops(Cs, n, fdir, seed, R=5.0):
    """Broken round shield: planked board, iron rim, boss with rivets, a jagged missing chunk and a crack;
    handle bar and arm strap behind. Returns (ops, info)."""
    t = config.fdm_pick(0.9, 1.15)
    dome = 0.45
    up = np.cross(n, fdir)  # the handle runs across the forearm
    M = _basis(n, fdir)  # columns: a (along the handle), b (along the forearm), n
    a_, b_ = M[:, 0], M[:, 1]
    P = lambda qa, qb, qn=0.0: Cs + a_ * qa + b_ * qb + n * qn
    front = lambda qa, qb: P(qa, qb, t / 2 + dome * max(0.0, 1 - (qa * qa + qb * qb) / R ** 2))
    ops = [("add", Disc(Cs, n, R, t, dome, up=fdir), 0.0)]
    brk0, brk1 = math.radians(-92), math.radians(-28)  # the missing chunk spans these rim angles

    def broken(ang):
        a = (ang + math.pi) % (2 * math.pi) - math.pi
        return brk0 - 0.4 <= a <= brk1 + 0.4  # the rim stops short of the bites
    # planks: grooves across the face
    for qa in (-3.0, -1.5, 1.5, 3.0):
        span = math.sqrt(max(R * R - qa * qa, 0.0)) - 0.4
        pts = [front(qa, qb) for qb in np.linspace(-span, span, 7)]
        for p0, p1 in zip(pts[:-1], pts[1:]):
            ops.append(("sub", Cone(p0 + n * 0.06, p1 + n * 0.06, 0.17), 0.05))
    # boss, flange and rivets
    ops.append(("add", Ellipsoid(front(0, 0) - n * 0.1, (1.45, 1.45, 0.85), M), 0.2))
    ops.append(("add", Ellipsoid(front(0, 0) - n * 0.2, (2.0, 2.0, 0.42), M), 0.15))
    for k in range(6):
        ang = 2 * math.pi * k / 6 + 0.3
        ops.append(("add", Sphere(front(1.75 * math.cos(ang), 1.75 * math.sin(ang)) + n * 0.12, rf(0.26)), 0.05))
    # the jagged missing chunk: rotated blocks bitten out of the rim, splintering the plank ends
    rng = np.random.default_rng(seed)
    nb = Noise3(0.9, seed + 7)
    jag = lambda X, Y, Z_: 0.35 * nb(X, Y, Z_)
    for k in range(3):
        ang = brk0 + (brk1 - brk0) * (k + 0.5) / 3
        rr = R + 0.6 - rng.uniform(0.0, 0.5)
        c = P(rr * math.cos(ang), rr * math.sin(ang))
        Rb = M @ rot_matrix(0, 0, math.degrees(ang) + rng.uniform(-20, 20))
        ops.append(("sub", Displace(Ellipsoid(c, (2.2, 1.7, t + dome + 1.0), Rb), jag, 0.35), 0.0))
    # iron rim, interrupted where the shield is broken
    rim = [ang for ang in np.radians(np.arange(0, 360, 7.5)) if not broken(ang)]
    rim_r = max(0.55, t / 2 + 0.12)
    runs, cur = [], []
    for ang in np.radians(np.arange(0, 360 + 7.5, 7.5)):
        if broken(ang):
            if cur:
                runs.append(cur)
            cur = []
        else:
            cur.append(ang)
    if cur:
        runs.append(cur)
    for run in runs:
        pts = [P(R * math.cos(a), R * math.sin(a), dome * 0.1) for a in run]
        if len(pts) > 1:
            ops.append(("add", Tube(pts, [rim_r] * len(pts)), 0.1))
    for ang in rim[::5]:
        ops.append(("add", Sphere(P(R * math.cos(ang), R * math.sin(ang), dome * 0.1) + n * rim_r * 0.85, rf(0.24)), 0.04))
    # crack running in from the break
    pts = [front(R * 0.55 * math.cos(-1.0), R * 0.55 * math.sin(-1.0)), front(2.0, -1.5), front(1.7, -0.5)]
    for p0, p1 in zip(pts[:-1], pts[1:]):
        ops.append(("sub", Cone(p0 + n * 0.05, p1 + n * 0.05, 0.14, 0.11), 0.03))
    # handle bar behind the boss
    back = Cs - n * (t / 2)
    hb = back - n * 0.85
    for s_ in (-1, 1):
        ops.append(("add", Cone(back + a_ * s_ * 1.3, hb + a_ * s_ * 1.3, 0.42), 0.15))
    ops.append(("add", Cone(hb - a_ * 1.4, hb + a_ * 1.4, config.r_haft(0.42)), 0.1))
    return ops, {"handle": hb, "handle_axis": a_, "back": back, "t": t}


# ------------------------------------------------------------------ long bones
def _rb(r):
    """Bone radius kept above the print target's minimum feature (with a small margin)."""
    return max(r, config.min_feature() / 2 + 0.06)


def shaft_ops(a, b, radii, bow=None, n=10, k=0.0):
    """Bone shaft from a to b whose radius follows `radii` (evenly spaced along the shaft, linearly interpolated),
    bowed by the vector `bow` at mid-length."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    bow = np.zeros(3) if bow is None else np.asarray(bow, float)
    ts = np.linspace(0.0, 1.0, n + 1)
    xs = np.linspace(0.0, 1.0, len(radii))
    pts = [a + (b - a) * t + bow * math.sin(math.pi * t) for t in ts]
    rs = [_rb(float(np.interp(t, xs, radii))) for t in ts]
    return [("add", Tube(pts, rs), k)]  # one seamless primitive: no blend ring at each segment joint


def femur_ops(Hp, K, lat, fwd):
    """Femur: head in the acetabulum, waisted neck, greater and lesser trochanters, a shaft bowed forward with the
    linea aspera down its back, and two condyles bulging behind the knee. Returns (ops, knee_front)."""
    Hp, K = np.asarray(Hp, float), np.asarray(K, float)
    lat, fwd = _n(lat), _n(fwd)
    ops = [("add", Sphere(Hp, 0.56), 0.0)]
    nb = Hp + lat * 0.95 - UP * 0.5  # base of the neck
    ops.append(("add", Cone(Hp + lat * 0.2, nb, _rb(0.34), _rb(0.46)), 0.12))
    ops.append(("add", Ellipsoid(nb + lat * 0.38 + UP * 0.3 - fwd * 0.05, (0.42, 0.45, 0.62)), 0.2))  # greater trochanter
    top = nb + lat * 0.12 - UP * 0.25
    d = _n(K - top)
    back = _n(-fwd - d * (-fwd @ d))
    ops.append(("add", Sphere(top + d * 1.1 - lat * 0.35 + back * 0.25, _rb(0.3)), 0.12))  # lesser trochanter
    L = float(np.linalg.norm(K - top))
    end = K - d * 0.55
    ops += shaft_ops(top, end, [0.66, 0.5, 0.44, 0.42, 0.46, 0.6], bow=-back * 0.28, k=0.06)
    # linea aspera: a ridge down the back of the middle shaft
    p0, p1 = top + d * L * 0.3 + back * 0.33 - back * 0.28 * 0.8, top + d * L * 0.75 + back * 0.36 - back * 0.28 * 0.7
    ops.append(("add", Cone(p0, p1, _rb(0.2), _rb(0.2)), 0.12))
    side = _n(np.cross(d, back))
    for s_ in (-1, 1):  # condyles: rounded behind and below, the medial one a little lower
        c = K + side * s_ * 0.4 + back * 0.12 + d * (0.05 if s_ * (side @ lat) < 0 else -0.02)
        ops.append(("add", Ellipsoid(c, (0.4, 0.58, 0.5), _basis(d, back)), 0.18))
        ops.append(("add", Sphere(K + side * s_ * 0.62 - d * 0.45, _rb(0.3)), 0.15))  # epicondyles
    return ops, -back


def patella_ops(K, d_fem, front):
    """Kneecap riding on the front of the knee."""
    R = _basis(d_fem, front)
    return [("add", Ellipsoid(K + front * 0.62 - d_fem * 0.25, (0.4, 0.24, 0.5), R), 0.1)]


def tibia_ops(K, A, lat, front):
    """Tibia (split plateau, tuberosity, sharp anterior crest, medial malleolus) and fibula (head under the lateral
    plateau, slender shaft, lateral malleolus lower than the medial)."""
    K, A = np.asarray(K, float), np.asarray(A, float)
    d = _n(A - K)
    front = _n(front - d * (front @ d))
    lat = _n(lat - d * (lat @ d) - front * (lat @ front))
    top = K + d * 0.42
    ops = [("add", Ellipsoid(top + d * 0.1, (0.98, 0.72, 0.36), _basis(d, front)), 0.12)]  # plateau
    for s_ in (-1, 1):
        ops.append(("add", Ellipsoid(top + lat * s_ * 0.45 + d * 0.3, (0.48, 0.55, 0.45), _basis(d, front)), 0.15))
    ops.append(("add", Ellipsoid(top + d * 1.2 + front * 0.42, (0.3, 0.3, 0.55), _basis(d, front)), 0.15))  # tuberosity
    bot = A - d * 0.45
    ops += shaft_ops(top + d * 0.4, bot, [0.62, 0.46, 0.4, 0.38, 0.42, 0.54], k=0.08)
    L = float(np.linalg.norm(bot - top))
    ops.append(("add", Cone(top + d * 1.5 + front * 0.3, top + d * L * 0.8 + front * 0.2, _rb(0.22), _rb(0.2)), 0.12))  # crest
    ops.append(("add", Ellipsoid(A - lat * 0.4 - d * 0.05, (0.3, 0.36, 0.5), _basis(d, front)), 0.15))  # medial malleolus
    fh = K + d * 0.75 + lat * 0.78 - front * 0.18
    fm = A + lat * 0.6 + d * 0.2 - front * 0.05
    ops.append(("add", Sphere(fh, 0.36), 0.12))
    ops += shaft_ops(fh, fm, [0.3, 0.28, 0.3, 0.32], k=0.04)
    ops.append(("add", Ellipsoid(fm, (0.32, 0.34, 0.5), _basis(d, front)), 0.12))
    return ops


def humerus_ops(S, E, lat, out):
    """Humerus: head, greater tubercle, deltoid tuberosity, flattened distal end with epicondyles, trochlea and
    capitulum. out: the back of the elbow."""
    S, E = np.asarray(S, float), np.asarray(E, float)
    d = _n(E - S)
    out = _n(out - d * (out @ d))
    side = _n(np.cross(d, out))
    if side @ lat < 0:
        side = -side  # side: lateral across the elbow
    ops = [("add", Sphere(S - side * 0.1 + out * 0.1, 0.58), 0.0)]
    ops.append(("add", Sphere(S + side * 0.38 - out * 0.15 + d * 0.25, _rb(0.36)), 0.15))  # greater tubercle
    a, b = S + d * 0.45, E - d * 0.45
    ops += shaft_ops(a, b, [0.5, 0.42, 0.38, 0.36, 0.42, 0.52], k=0.06)
    L = float(np.linalg.norm(b - a))
    ops.append(("add", Ellipsoid(a + d * L * 0.4 + side * 0.25, (0.24, 0.24, 0.6), _basis(d, side)), 0.12))  # deltoid
    ops.append(("add", Ellipsoid(E - d * 0.2, (0.72, 0.36, 0.35), _basis(d, side)), 0.15))  # flattened distal end
    ops.append(("add", Sphere(E - side * 0.68 - d * 0.15, _rb(0.3)), 0.12))  # medial epicondyle
    ops.append(("add", Sphere(E + side * 0.58 - d * 0.2, _rb(0.26)), 0.12))  # lateral epicondyle
    ops.append(("add", Sphere(E - side * 0.25 + d * 0.05, 0.38), 0.1))  # trochlea
    ops.append(("add", Sphere(E + side * 0.3 + d * 0.05 - out * 0.1, 0.34), 0.1))  # capitulum
    return ops, side


def forearm_ops(E, W, out, side):
    """Ulna (olecranon hook, coronoid, tapering to a small head and styloid) and radius (disc head, widening to a
    broad distal end)."""
    E, W = np.asarray(E, float), np.asarray(W, float)
    fd = _n(W - E)
    out = _n(out - fd * (out @ fd))
    side = _n(side - fd * (side @ fd) - out * (side @ out))
    ops = []
    ua, ub = E - side * 0.22 + out * 0.08, W - side * 0.32
    ops.append(("add", Ellipsoid(E + out * 0.45 - fd * 0.12 - side * 0.2, (0.34, 0.38, 0.5), _basis(fd, out)), 0.15))  # olecranon
    ops += shaft_ops(ua, ub, [0.42, 0.34, 0.3, 0.28, 0.27, 0.3], k=0.04)
    ops.append(("add", Sphere(ub - out * 0.05, _rb(0.34)), 0.1))
    ra, rb_ = E + side * 0.34 - out * 0.08, W + side * 0.2
    ops.append(("add", Ellipsoid(ra + fd * 0.2, (0.36, 0.36, 0.22), _basis(fd, out)), 0.1))  # radial head
    ops += shaft_ops(ra + fd * 0.3, rb_, [0.3, 0.29, 0.31, 0.34, 0.42], k=0.04)
    ops.append(("add", Ellipsoid(rb_ - fd * 0.05, (0.48, 0.58, 0.34), _basis(fd, out)), 0.12))  # broad distal radius
    return ops


# ------------------------------------------------------------------ feet
def foot_ops(B, fwd, ground, medial, heel_lift=0.0):
    """Arched skeletal foot standing on the metatarsal heads at B (on the ground) and pointing along fwd; the heel
    rolls up about the line of the heads by heel_lift degrees. Returns (ops, ankle)."""
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    md = np.asarray(medial, float)
    md = _n(md - f * (md @ f) - UP * md[2])
    B = np.array([B[0], B[1], ground], float)
    th = math.radians(heel_lift)
    sc = 0.92

    def at(fw, sd, z):
        """Foot-frame point; behind the heads (fw < 0) it is rolled up about the head line by heel_lift."""
        fw = fw * sc
        if fw < 0:
            z = 0.3 + (z - 0.3) * math.cos(th) - fw * math.sin(th)
            fw = fw * math.cos(th)
        return B + f * fw + md * sd + UP * z
    ops = []
    A = at(-3.35, 0.05, 1.62)  # talus / ankle
    ops.append(("add", Ellipsoid(A, (0.5, 0.62, 0.45), _basis(UP, f)), 0.0))  # talus
    ops.append(("add", Cone(at(-3.45, -0.05, 1.05), at(-4.7, -0.05, 0.5), 0.55, 0.46), 0.2))  # calcaneus
    ops.append(("add", Ellipsoid(at(-4.75, -0.05, 0.48), (0.48, 0.42, 0.45), _basis(UP, f)), 0.15))  # heel tuber
    ops.append(("add", Ellipsoid(at(-2.75, 0.42, 1.28), (0.42, 0.36, 0.36), _basis(UP, f)), 0.15))  # navicular
    ops.append(("add", Ellipsoid(at(-2.6, -0.55, 0.95), (0.4, 0.42, 0.38), _basis(UP, f)), 0.15))  # cuboid
    for sd in (0.55, 0.12, -0.25):
        ops.append(("add", Ellipsoid(at(-2.05, sd, 1.05), (0.24, 0.36, 0.34), _basis(UP, f)), 0.1))  # cuneiforms
    sds = (0.78, 0.38, 0.0, -0.38, -0.74)
    for k, sd in enumerate(sds):
        rr = rf(0.36 if k == 0 else 0.29)
        base = at(-1.75 + 0.1 * k, sd * 0.72, 0.98 - 0.08 * k)
        head = at(-0.08 * k, sd, 0.3)
        ops.append(("add", Cone(base, head, rr * 1.1, rr * 0.92), 0.06))  # metatarsal
        ops.append(("add", Sphere(head, rr * 1.12), 0.06))
        p1 = at(1.0 - 0.1 * k, sd * 1.05, 0.3)
        ops.append(("add", Cone(head, p1, rr * 0.95, rr * 0.86), 0.05))  # proximal phalanx
        ops.append(("add", Sphere(p1, rr * 0.98), 0.04))
        if k == 0:
            p2 = at(1.75, sd * 1.06, 0.26)
        else:
            p2 = at(1.55 - 0.14 * k, sd * 1.08, 0.3)
            p3 = at(1.95 - 0.2 * k, sd * 1.1, 0.24)  # middle and distal phalanx, toe tip curling down
            ops.append(("add", Cone(p2, p3, rr * 0.8, rf(rr * 0.72)), 0.04))
            ops.append(("add", Sphere(p2, rr * 0.86), 0.04))
        ops.append(("add", Cone(p1, p2, rr * 0.86, rr * 0.8), 0.04))
    return ops, A


# ------------------------------------------------------------------ sword
class Blade(Func):
    """Lenticular blade in the sword frame (x across, y through, z from the tip toward the guard): flat faces
    with bevelled edges, half-width tapering from the guard to an ogival point."""

    def __init__(self, L, Lb, T, te, bev):
        self.L, self.Lb, self.T, self.te, self.bev = L, float(Lb), float(T), float(te), float(bev)
        lo, hi = L.p((0, 0, 0)), L.p((0, 0, Lb))
        e = 1.4
        super().__init__(self._d, np.minimum(lo, hi) - e, np.maximum(lo, hi) + e)

    def hw(self, z):
        Lb = self.Lb
        body = 1.05 - 0.22 * np.clip((Lb - z) / (Lb - 2.2), 0, 1)
        tip = config.fdm_pick(0.32, 0.5) + (0.83 - config.fdm_pick(0.32, 0.5)) * np.sqrt(np.clip(z / 2.2, 0, 1))
        return np.where(z < 2.2, np.minimum(tip, body), body)

    def _d(self, X, Y, Z):
        L = self.L
        dx, dy, dz = X - L.c[0], Y - L.c[1], Z - L.c[2]
        R = L.R
        x = np.abs(R[0, 0] * dx + R[1, 0] * dy + R[2, 0] * dz)
        y = np.abs(R[0, 1] * dx + R[1, 1] * dy + R[2, 1] * dz)
        z = R[0, 2] * dx + R[1, 2] * dy + R[2, 2] * dz
        hw = self.hw(z)
        T = self.T - 0.1 * np.clip(1 - z / self.Lb, 0, 1)
        T = np.maximum(T, self.te + 0.05)
        nx, ny = T - self.te, self.bev
        nn = np.sqrt(nx * nx + ny * ny)
        d_bev = ((x - hw) * nx + (y - self.te) * ny) / nn
        d = np.maximum(np.maximum(y - T, d_bev), x - hw)
        return np.maximum(d, np.maximum(-z, z - self.Lb))


def arming_sword_ops(tip, direction, seed, Lb=BLADE, spin=0.0):
    """Arming sword from its tip toward the pommel: lenticular blade with a fuller, edge notches and rust pits,
    a curved cross-guard with knobbed quillons, a wrapped grip and a peened wheel pommel. Returns (ops, grip_c)."""
    u, v, w = frame(direction)
    Rm = np.stack([u, v, w], 1) @ rot_matrix(0, 0, spin)
    L = Local(tip, Rm)
    T = config.fdm_pick(0.5, 0.62)
    te = config.fdm_pick(0.24, 0.5)
    bl = Blade(L, Lb, T, te, 0.5)
    ops = [("add", bl, 0.0)]
    for s in (-1, 1):  # fuller on both faces
        ops.append(("sub", L.cone((0, s * (T + 0.12), 2.4), (0, s * (T + 0.12), Lb - 0.5), 0.24, 0.27), 0.06))
    rng = np.random.default_rng(seed)
    for z in rng.uniform(2.2, Lb - 1.2, 5):  # edge notches
        s = rng.choice([-1, 1])
        hw = float(bl.hw(np.array(z)))
        ops.append(("sub", L.sphere((s * (hw + 0.12), 0, z), rng.uniform(0.28, 0.38)), 0.03))
    for _ in range(12):  # rust pits on the faces
        z = rng.uniform(0.9, Lb - 0.4)
        hw = float(bl.hw(np.array(z)))
        x = rng.uniform(-0.65, 0.65) * hw
        s = rng.choice([-1, 1])
        ops.append(("sub", L.sphere((x, s * (T + 0.13), z), rng.uniform(0.15, 0.22)), 0.04))
    # cross-guard: a block over the blade root and quillons curving toward the blade, ending in knobs
    rq = config.fdm_pick(0.36, 0.52)
    ops.append(("add", L.box((0, 0, Lb + 0.3), (0.75, config.fdm_pick(0.5, 0.6), 0.38), 0.15), 0.08))
    for s in (-1, 1):
        q = [(s * 0.6, 0, Lb + 0.35), (s * 1.5, 0, Lb + 0.3), (s * 2.3, 0, Lb + 0.05)]
        ops.append(("add", L.cone(q[0], q[1], rq + 0.04, rq), 0.08))
        ops.append(("add", L.cone(q[1], q[2], rq, rq * 0.95), 0.06))
        ops.append(("add", L.sphere((s * 2.45, 0, Lb - 0.02), max(0.44, rq + 0.06)), 0.1))
    g0, g1 = Lb + 0.65, Lb + 3.7
    rg = config.r_haft(0.45)
    ops.append(("add", L.cone((0, 0, g0), (0, 0, g1), rg, rg * 0.94), 0.0))
    n = 80
    for i in range(n):
        t = i / (n - 1)
        a = t * 2 * math.pi * 6.0
        ops.append(("add", L.sphere((rg * math.cos(a), rg * math.sin(a), g0 + 0.15 + t * 2.75), 0.18), 0.06))
    ops.append(("add", L.cone((0, 0, g1 - 0.1), (0, 0, g1 + 0.3), rg * 0.9, 0.55), 0.08))  # pommel neck
    ops.append(("add", L.ell((0, 0, g1 + 0.95), (0.9, config.fdm_pick(0.45, 0.55), 0.85)), 0.12))  # wheel pommel
    for s in (-1, 1):
        ops.append(("add", L.ell((0, s * 0.35, g1 + 0.95), (0.5, 0.18, 0.5)), 0.06))  # raised centre boss
    ops.append(("add", L.sphere((0, 0, g1 + 1.85), max(0.36, rf(0.34))), 0.08))  # peened tang
    return ops, L.p((0, 0, Lb + 2.2))


# ------------------------------------------------------------------ build
def build(seed=63):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.09)
    Z = lambda z: H + z
    ground = H - 0.05
    # trunk: pelvis turned left-forward, the chest leaning in and counter-turned toward the sword arm
    pel_c, pel_R, pel_s = np.array([0.0, 0.55, Z(14.85)]), rot_matrix(-4, 0, -9), 1.05
    chest_c, chest_R, chest_s = np.array([0.0, -0.55, Z(21.2)]), rot_matrix(9, -2, 7), 1.1
    skull_c = np.array([0.0, -1.35, Z(27.85)])
    pv, pinfo = pelvis_ops(pel_c, pel_R, pel_s)
    rc, cinfo = ribcage_ops(chest_c, chest_R, chest_s, droop=1.0, curved_scapula=True)
    sk, sinfo = skull_ops(skull_c, rot_matrix(-9, 4, 10), 0.95, 14.0)
    ops = pv + rc + sk
    back = _n(chest_R @ np.array([0, 1.0, 0]))
    sp = [pinfo["sacrum_top"]] + cinfo["spine"] + [sinfo["base"]]
    sp.insert(1, (pinfo["sacrum_top"] + cinfo["spine"][0]) / 2 + back * 0.2)
    ops += spine_ops(sp, back, anatomical=True)
    # legs: left foot forward flat, right foot back on the ball
    feet = {1: ((2.9, -4.3), (0.12, -1.0), 0.0), -1: ((-2.8, 4.0), (-0.3, -1.0), 26.0)}
    knees = {}
    for sx, (ball, fw, lift) in feet.items():
        fo, A = foot_ops(ball, fw, ground, np.array([-sx, 0, 0.0]), heel_lift=lift)
        Hp = pinfo["hips"][sx]
        pole = np.array([sx * 0.25, -1.0, 0.15])
        K = ik(Hp, A, 7.05, 6.75, pole)
        knees[sx] = K
        lat = np.array([sx, 0, 0.0])
        fe, kfront = femur_ops(Hp, K, lat, (0, -1, 0))
        ops += fe + patella_ops(K, _n(K - Hp), kfront)
        ops += tibia_ops(K, A, lat, kfront)
        ops += fo
    # arms: humerus from the shoulder, elbow by IK toward the wrist target
    targets = {-1: (np.array([-4.55, -4.35, Z(20.1)]), np.array([-0.55, 0.35, -1.0])),
               1: (np.array([1.05, -4.25, Z(19.35)]), np.array([1.0, 0.35, -0.7]))}
    arms = {}
    for sx, (W, pole) in targets.items():
        S = cinfo["shoulders"][sx]
        E = ik(S, W, 4.9, 4.2, pole)
        arms[sx] = (E, W)
        lat = np.array([sx, 0, 0.0])
        out = _n((E - S) / np.linalg.norm(E - S) + (E - W) / np.linalg.norm(E - W))
        hu, side = humerus_ops(S, E, lat, out)
        ops += hu + forearm_ops(E, W, out, side)
    # ---- sword in the right hand: blade raised up and forward
    E, W = arms[-1]
    fdir = _n(W - E)
    grip_c = W + fdir * 1.15
    wv = _n((0.12, -0.45, 0.9))
    tip = grip_c + wv * (BLADE + 2.2)
    sword, _gc = arming_sword_ops(tip, -wv, seed, spin=20.0)
    hand_r = bone_grip_ops(grip_c, wv, W, config.r_haft(0.45) + 0.12)
    # ---- shield on the left forearm, held across the body
    E, W = arms[1]
    fdir = _n(W - E)
    want = np.array([0.2, -1.0, 0.1])
    n = _n(want - fdir * (want @ fdir))
    t_sh = config.fdm_pick(0.9, 1.15)
    hc = W + fdir * 1.0 + n * 0.45  # handle centre, in the fist
    Cs = hc + n * (t_sh / 2 + 0.85)
    sh, shinfo = shield_ops(Cs, n, fdir, seed)
    hand_l = bone_grip_ops(shinfo["handle"], shinfo["handle_axis"], W, config.r_haft(0.42))
    ps = E + fdir * 1.0
    u1 = _n(np.cross(fdir, n))
    loop = [ps + 0.82 * (math.cos(a) * n + math.sin(a) * u1) for a in np.radians(np.arange(0, 361, 30))]
    strap = [("add", Cone(a, b, rf(0.34)), 0.08) for a, b in zip(loop[:-1], loop[1:])]
    pb = ps + n * ((shinfo["back"] - ps) @ n)
    strap.append(("add", Cone(ps + n * 0.78, pb, 0.45), 0.15))
    # ---- fields: bones in one, the shield and sword in another (their cuts and grain stay off the bones)
    allops = ops + sword + hand_r + sh + hand_l + strap
    los, his = zip(*[p.bbox() for op, p, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.0, np.max(his, 0) + 1.0
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    f.apply_ops(ops)
    # bone surface: faint pitting
    idx = np.nonzero(np.abs(f.d) < 0.3)
    Pk = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    nA = Noise3(0.45, seed)
    f.d[idx] = (f.d[idx] + 0.025 * nA(Pk[:, 0], Pk[:, 1], Pk[:, 2])).astype(np.float32)
    g = Field(lo, hi, h)
    for op, p, k in sh:
        g.apply(p, op, k)
    # wood grain on the shield board: streaks along the planks, kept off the boss and the iron rim
    idx = np.nonzero(np.abs(g.d) < 0.25)
    Pk = g.lo + g.h * np.stack(idx, 1).astype(np.float64)
    M = _basis(n, fdir)
    q = (Pk - Cs) @ M
    rad = np.hypot(q[:, 0], q[:, 1])
    wgt = np.clip((rad - 2.2) / 0.4, 0, 1) * np.clip((5.0 - 0.75 - rad) / 0.4, 0, 1)
    nG = Noise3(1.0, seed + 3)
    grain = nG(q[:, 0] * 5.0, q[:, 1] * 0.45, q[:, 2] * 2.0) + 0.5 * nG(q[:, 0] * 11.0 + 7, q[:, 1] * 0.9, q[:, 2] * 3.0)
    g.d[idx] = (g.d[idx] + 0.045 * wgt * grain).astype(np.float32)
    for op, p, k in sword:
        g.apply(p, op, k)
    f.d = np.minimum(f.d, g.d)
    for op, p, k in hand_r + hand_l + strap:
        f.apply(p, op, k)
    # ---- loincloth scrap on a cord round the pelvis (laid out in the pelvis frame of the original pose)
    c0 = np.array([0.0, 0.4, Z(15.7)])
    T = lambda p: pel_c + pel_R @ (np.asarray(p, float) - c0)
    Tv = lambda v: pel_R @ np.asarray(v, float)
    al, ar = pinfo["asis"][1], pinfo["asis"][-1]
    cl, cr = pinfo["crest"][1], pinfo["crest"][-1]
    cord_pts = [al + Tv((0.15, -0.3, 0.1)), T((0.0, -1.85, Z(15.95))), ar + Tv((-0.15, -0.3, 0.1)),
                cr + Tv((-0.35, 0.1, 0.05)), T((0.0, 2.15, Z(16.7))), cl + Tv((0.35, 0.1, 0.05)), al + Tv((0.15, -0.3, 0.1))]
    for op, p, k in tube_ops(cord_pts, config.r_haft(0.42), k=0.1, n_per=6):
        f.apply(p, op, k)
    th = config.fdm_pick(0.85, 1.1)
    TP = lambda pts: polyline([T(p) for p in pts])
    flap = membrane_ops(TP([(-1.25, -1.9, Z(15.9)), (-1.15, -2.15, Z(14.2)), (-0.95, -2.05, Z(12.5))]),
                        TP([(1.2, -1.95, Z(15.9)), (1.35, -2.25, Z(14.0)), (1.55, -2.0, Z(12.9))]),
                        th, nu=10, nv=6, scallop=0.12, sag=0.3, hint=Tv((0, -1, 0)))
    bk = membrane_ops(TP([(-0.9, 2.2, Z(16.6)), (-1.0, 2.55, Z(15.0)), (-0.8, 2.6, Z(13.9))]),
                      TP([(0.9, 2.2, Z(16.6)), (1.05, 2.5, Z(15.1)), (0.85, 2.45, Z(14.4))]),
                      th, nu=8, nv=5, scallop=0.15, sag=0.25, hint=Tv((0, 1, 0)))
    for op, p, k in flap + bk:
        f.apply(p, op, k)
    for c, r, ny in (((-0.5, -2.1, Z(12.45)), 0.65, -1), ((0.75, -2.2, Z(12.85)), 0.6, -1), ((0.3, 2.6, Z(13.9)), 0.6, 1),
                     ((-1.2, -2.0, Z(12.45)), 0.62, -1)):
        c = np.asarray(c, float)  # ragged hem: bites cut square through the cloth
        f.sub(Cone(T(c - np.array([0, ny * 1.2, 0])), T(c + np.array([0, ny * 1.2, 0])), r), k=0.0)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    global HEAD_TOP
    top = f.surface_point(skull_c, (0, 0, 1))
    HEAD_TOP = float(top[2] - H) if top is not None else None
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the skull above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/skeleton_warrior.py",
#  "items": [
#   {"id": "detail:skeleton_warrior", "name": "Skeleton Warrior", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/skeleton_warrior.jpg", "hp": 13, "armor_class": 13, "challenge": 0.25, "stat_block": "Skeleton (SRD 5.1)", "engraved": "HP 13 (Skeleton)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["piercing"],
#     "environment": ["ruins", "shadowfell", "temple", "tomb", "urban"],
#     "features": ["bones", "loincloth"],
#     "gear": ["round shield"],
#     "immunity": ["poison"],
#     "pose": ["guard stance"],
#     "race": ["skeleton"],
#     "role": ["warrior"],
#     "vulnerability": ["bludgeoning"],
#     "weapons": ["arming sword"]}}
#  ]}
# ///

"""Mummy, Medium, 25 mm base: a withered, linen-wrapped corpse lurching out of its tomb, the left foot
stepping forward and the right dragging on its toes, the right arm reaching out with clawed fingers
bursting through the wraps and the left arm hanging, a long loose bandage trailing from the wrist to
the floor. The head is bound tight with crossing turns; one eye glares from a torn gap and the
wrappings over the mouth have rotted away from a gaping, lipless jaw.

Wrapping: every limb and the trunk are a gaunt core covered by overlapping bands of linen, each band a
short elliptic cylinder (`Band`) tilted a few degrees off the limb axis, alternately left and right,
so neighbouring turns overlap at an angle and their edges step and cross like real wrapping; frayed,
loose ends hang from the waist, the knee and the back of the skull. Burial goods: a broad bead collar
(three rows) over the shoulders with a scarab pectoral on the breast.

Detail pass: the bandage from the left wrist is a membrane sheet with soft folds and a twist, a
larger floor loop and a frayed end of three tails; turns of uneven width, diagonal crossing turns over
the chest, belly and thighs, the shoulder caps wrapped; torn gaps in the wrapping showing ribs and
dried sinew (resin); the bead collar standing proud of the wraps; a thick rolled rim on the canopic
jar's deep mouth. FDM: wider turns, thicker loose strips and head turns, and no gaps or broken lid
edge, so the FDM build passes.

Base (flagstone): the tomb floor with a toppled canopic jar (jackal-head lid rolled beside it), the
cracked corner of a sarcophagus lid and drifted sand.

Engraved HP 58 (SRD 5.1 Mummy).

Conventions: millimetres, Z up, the mummy faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, OpList, Prim, Sphere, field_from_ops, frame, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.membrane import membrane_ops, polyline
from detailed.parts import bezier_tube_ops

META = {"name": "Mummy", "diam": 25.0, "size": "M", "height": 30.0, "color": (188, 172, 140)}
TAGS = {"category": "monster", "race": "mummy", "creature_type": "undead", "role": "tomb guardian",
        "weapons": ["claws"], "gear": ["bead collar", "scarab amulet", "canopic jar"], "armor": "none",
        "features": ["bandages", "glowing eye", "exposed jaw", "claws", "trailing wraps"],
        "pose": "lurching forward, reaching"}
HEAD_TOP = None


class Band(Prim):
    """Elliptic cylinder slab: centre c, axis n (unit), half height hh, radii (a, b) along u, v (the
    frame of n with u toward `side`), with a small edge rounding."""

    def __init__(self, c, n, a, b, hh, side=None, rr=0.06):
        self.c, self.n = np.asarray(c, float), _n(n)
        s = np.asarray(side if side is not None else frame(self.n)[0], float)
        self.u = _n(s - self.n * (s @ self.n))
        self.v = np.cross(self.n, self.u)
        self.a, self.b, self.hh, self.rr = float(a), float(b), float(hh), rr

    def bbox(self):
        e = max(self.a, self.b, self.hh) + 0.2
        return self.c - e, self.c + e

    def __call__(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        pu = dx * self.u[0] + dy * self.u[1] + dz * self.u[2]
        pv = dx * self.v[0] + dy * self.v[1] + dz * self.v[2]
        pw = dx * self.n[0] + dy * self.n[1] + dz * self.n[2]
        de = (np.sqrt((pu / self.a) ** 2 + (pv / self.b) ** 2) - 1.0) * min(self.a, self.b)
        dh = np.abs(pw) - self.hh
        rr = self.rr
        q0, q1 = de + rr, dh + rr
        return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - rr


def tilt(n, deg, about):
    """Rotate unit vector n by deg degrees about the axis `about`."""
    k = _n(about)
    a = math.radians(deg)
    return n * math.cos(a) + np.cross(k, n) * math.sin(a) + k * (k @ n) * (1 - math.cos(a))


def wrap_ops(path, radii, rng, side=(1, 0, 0), w=0.8, step=0.62, lift=0.2, tilt_deg=13.0, t0=0.0, t1=1.0):
    """Overlapping linen bands along a polyline `path` with cross-section radii [(a, b)] per point."""
    P = [np.asarray(p, float) for p in path]
    seg = [float(np.linalg.norm(b - a)) for a, b in zip(P[:-1], P[1:])]
    L = sum(seg)
    cum = np.concatenate([[0], np.cumsum(seg)])
    ops = []
    n_b = max(2, int(L * (t1 - t0) / step))
    for i in range(n_b + 1):
        s = L * (t0 + (t1 - t0) * i / n_b)
        j = min(int(np.searchsorted(cum, s, side="right") - 1), len(seg) - 1)
        u = (s - cum[j]) / max(seg[j], 1e-6)
        c = P[j] + (P[j + 1] - P[j]) * u
        ax = _n(P[j + 1] - P[j])
        a = radii[j][0] + (radii[j + 1][0] - radii[j][0]) * u + lift
        b = radii[j][1] + (radii[j + 1][1] - radii[j][1]) * u + lift
        about = _n(np.cross(ax, rng.normal(0, 1, 3)))
        n = tilt(ax, (tilt_deg if i % 2 else -tilt_deg) + rng.uniform(-4, 4), about)
        ops.append(("add", Band(c, n, a, b, w / 2 * rng.uniform(0.75, 1.3) * config.fdm_pick(1.0, 1.35), side=side), 0.04))  # turns of uneven width
    return ops


def strip_ops(pts, width, thick, normal_hint=(0, -1, 0), k=0.06):
    """A loose strip of linen along a polyline: thin boxes, slightly overlapping."""
    ops = []
    P = [np.asarray(p, float) for p in pts]
    for a, b in zip(P[:-1], P[1:]):
        d = b - a
        L = float(np.linalg.norm(d))
        t = _n(d)
        nh = np.asarray(normal_hint, float)
        nn = _n(nh - t * (nh @ t))
        sd = np.cross(t, nn)
        R = np.stack([sd, nn, t], 1)
        ops.append(("add", Box((a + b) / 2, (width / 2, thick / 2, L / 2 + 0.12), 0.05, R), k))
    return ops


def curve(p0, p1, p2, n=8):
    p0, p1, p2 = (np.asarray(p, float) for p in (p0, p1, p2))
    return [(1 - t) ** 2 * p0 + 2 * (1 - t) * t * p1 + t * t * p2 for t in np.linspace(0, 1, n)]


# ------------------------------------------------------------------ build
def build(seed=1922):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.075)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    th = config.fdm_pick(0.8, 1.05)  # loose-strip thickness
    ops = []
    # ---- skeleton of the pose (lurching forward)
    pel = np.array([0, 0.4, Z(14.6)])
    waist = np.array([0, -0.1, Z(17.6)])
    chest = np.array([0, -0.9, Z(21.4)])
    neck = np.array([0, -1.9, Z(24.6)])
    head_c = np.array([0.1, -2.8, Z(26.9)])
    head_R = rot_matrix(14, 0, -10)
    sh = {-1: np.array([-3.4, -0.9, Z(23.4)]), 1: np.array([3.4, -0.7, Z(23.2)])}
    arm = {-1: [sh[-1], np.array([-4.3, -4.3, Z(22.3)]), np.array([-3.9, -7.9, Z(22.4)])],  # reaching
           1: [sh[1], np.array([4.4, 0.1, Z(19.2)]), np.array([4.7, -0.9, Z(15.4)])]}  # hanging
    leg = {1: [np.array([1.7, 0.2, Z(13.8)]), np.array([2.1, -2.7, Z(8.0)]), np.array([2.2, -2.9, Z(1.9)])],
           -1: [np.array([-1.7, 0.6, Z(13.8)]), np.array([-2.0, 1.4, Z(7.7)]), np.array([-2.2, 3.7, Z(2.2)])]}
    # ---- gaunt core
    trunk = [pel, waist, chest, neck]
    trunk_r = [(2.55, 1.75), (2.05, 1.45), (2.8, 1.85), (0.95, 0.95)]
    for (a, ra), (b, rb) in zip(zip(trunk[:-1], trunk_r[:-1]), zip(trunk[1:], trunk_r[1:])):
        ops.append(("add", Cone(a, b, min(ra) * 0.95, min(rb) * 0.95), 0.6))
    ops.append(("add", Ellipsoid(chest, (2.7, 1.7, 2.3), rot_matrix(12, 0, 0)), 0.6))
    ops.append(("add", Ellipsoid(pel, (2.5, 1.7, 1.6)), 0.6))
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(sh[sx] + np.array([-sx * 0.3, 0.2, 0.1]), (1.2, 1.0, 0.9)), 0.6))  # shoulder
        A = arm[sx]
        ops.append(("add", Cone(A[0], A[1], 0.72, 0.58), 0.25))
        ops.append(("add", Cone(A[1], A[2], 0.58, 0.42), 0.2))
        Lg = leg[sx]
        ops.append(("add", Cone(Lg[0], Lg[1], 1.15, 0.82), 0.3))
        ops.append(("add", Cone(Lg[1], Lg[2], 0.82, 0.52), 0.25))
    # head core: cranium, brow, cheekbones; the jaw shows through the rotted wraps
    P = lambda q: head_c + head_R @ np.asarray(q, float)  # noqa: E731
    ops.append(("add", Ellipsoid(head_c, (1.55, 1.75, 1.85), head_R), 0.0))
    ops.append(("add", Ellipsoid(P((0, -0.9, -1.2)), (1.15, 1.0, 1.0), head_R), 0.5))  # face, gaunt
    # ---- feet: wrapped, the left flat, the right on its toes
    feet = {1: (leg[1][2], np.array([0.1, -1.0, 0]), Z(0.55), 0.0),
            -1: (leg[-1][2], np.array([-0.1, -0.7, -0.7]), Z(0.6), 1.0)}
    for sx, (A, fd, gz, on_toes) in feet.items():
        fd = _n(fd)
        toe = A + fd * 2.6 if on_toes else np.array([A[0], A[1] - 2.5, gz + 0.1])
        heel = A + np.array([0, 0.35, -0.9]) if not on_toes else A + np.array([0, 0.4, -0.2])
        ops.append(("add", Cone(heel, toe, 0.85, 0.62), 0.4))
        ops.append(("add", Ellipsoid(lerp3(heel, toe, 0.65) + np.array([0, 0, -0.1]), (0.95, 1.2, 0.55),
                                     rot_matrix(0, 0, 0)), 0.3))
    # ---- linen wraps
    wr = []
    wr += wrap_ops(trunk, [(a + 0.05, b + 0.05) for a, b in trunk_r], rng, side=(1, 0, 0), w=0.95, step=0.72,
                   tilt_deg=11.0)
    for sx in (-1, 1):
        A = arm[sx]
        wr += wrap_ops(A[:2], [(0.72, 0.72), (0.58, 0.58)], rng, w=0.7, step=0.55, t0=0.05)
        wr += wrap_ops(A[1:], [(0.58, 0.58), (0.44, 0.44)], rng, w=0.65, step=0.5, t1=0.9 if sx < 0 else 0.95)
        Lg = leg[sx]
        wr += wrap_ops(Lg[:2], [(1.15, 1.15), (0.85, 0.85)], rng, w=0.85, step=0.66, t0=0.04)
        wr += wrap_ops(Lg[1:], [(0.85, 0.85), (0.54, 0.54)], rng, w=0.75, step=0.58)
        A_, fd, gz, on_toes = feet[sx]
        fd = _n(fd)
        toe = A_ + fd * 2.6 if on_toes else np.array([A_[0], A_[1] - 2.5, gz + 0.1])
        heel = A_ + np.array([0, 0.35, -0.9]) if not on_toes else A_ + np.array([0, 0.4, -0.2])
        wr += wrap_ops([heel, toe], [(0.9, 0.62), (0.68, 0.48)], rng, side=(1, 0, 0), w=0.7, step=0.55, t1=0.85)
    for sx in (-1, 1):  # the shoulder caps wrapped too, the turns running over the joint
        c0 = sh[sx] + np.array([-sx * 0.5, 0.15, 0.15])
        c1 = sh[sx] + np.array([sx * 0.55, 0.1, -0.55])
        wr += wrap_ops([c0, c1], [(0.95, 0.85), (0.78, 0.72)], rng, side=(0, 1, 0), w=0.6, step=0.5, lift=0.05, tilt_deg=18.0)
    # a few diagonal crossing turns over the chest, belly and thighs, laid over the ring bands
    for c, ax, a_, b_ in ((chest + np.array([0, -0.1, 0.3]), (0.55, 0.15, 1.0), 2.95, 2.05),
                          (waist + np.array([0, 0, -0.4]), (-0.6, 0.1, 1.0), 2.3, 1.7),
                          (lerp3(leg[1][0], leg[1][1], 0.5), _n(leg[1][1] - leg[1][0]) + np.array([0.7, 0, 0]), 1.15, 1.1),
                          (lerp3(leg[-1][0], leg[-1][1], 0.45), _n(leg[-1][1] - leg[-1][0]) + np.array([-0.7, 0, 0]), 1.2, 1.15)):
        wr.append(("add", Band(c, _n(ax), a_, b_, 0.36), 0.04))
    # head: turns crossing at different angles
    for i, (ax, n_b) in enumerate((((0, 0.25, 1.0), 7), ((0.9, 0.0, 0.45), 5), ((-0.9, 0.0, 0.45), 5))):
        axw = head_R @ _n(ax)
        for j in range(n_b):
            o = (j - (n_b - 1) / 2) * 0.62
            c = head_c + axw * o
            r_ = math.sqrt(max(1.9 ** 2 - o ** 2, 0.4)) + 0.15
            n = tilt(axw, (9 if j % 2 else -9) + rng.uniform(-3, 3), np.cross(axw, rng.normal(0, 1, 3)))
            wr.append(("add", Band(c, n, r_ * 0.92, r_, config.fdm_pick(0.33, 0.52)), 0.04))
    f = field_from_ops(ops + wr, h, pad=1.2)
    # ---- torn gaps in the wrapping showing the desiccated body beneath: ribs on the chest, withered
    # sinew on the right thigh and the hanging forearm
    gaps = [(np.array([1.2, -2.6, Z(20.6)]), (0, -1, 0), (1.1, 0.7, 0.9)),
            (lerp3(leg[1][0], leg[1][1], 0.3) + np.array([0.6, -0.7, 0]), (0.5, -1, 0), (0.7, 0.5, 0.95)),
            (lerp3(arm[1][1], arm[1][2], 0.5) + np.array([0.3, -0.25, 0]), (0.6, -1, 0), (0.45, 0.4, 0.75))]
    for gi, (gc_, gd, grad) in enumerate(gaps if not config.FDM else []):  # (resin: too fine for FDM)
        hit = f.surface_point(gc_ - _n(gd) * 1.5, _n(gd), t_max=5.0)
        if hit is None:
            continue
        f.sub(Ellipsoid(hit + _n(gd) * 0.15, grad), k=0.08)
        if gi == 0:  # ribs across the chest gap
            for dz in (-0.45, 0.0, 0.45):
                f.add(Cone(hit + np.array([-0.85, 0.2, dz - 0.1]), hit + np.array([0.85, 0.3, dz + 0.15]), rf(0.2)), k=0.08)
        else:  # dried sinew strands along the limb
            ax_ = _n(np.array(grad) * np.array([0, 0, 1.0]) + np.array([0, 0, 1.0]))
            for o in (-0.18, 0.18):
                f.add(Cone(hit + np.array([o, 0.25, -grad[2] * 0.8]), hit + np.array([o * 0.7, 0.25, grad[2] * 0.8]), rf(0.17)), k=0.06)
    # ---- the head: torn eye gap with a glaring eye, rotted mouth with a lipless jaw
    f.sub(Ellipsoid(P((0.62, -1.75, -0.05)), (0.62, 0.55, 0.36), head_R @ rot_matrix(0, -12, 0)), k=0.1)  # torn gap
    f.add(Sphere(P((0.62, -1.42, -0.05)), rf(0.33)), k=0.06)  # the eye, deep in the gap
    f.add(Ellipsoid(P((-0.65, -1.62, 0.25)), (0.5, 0.35, 0.22), head_R), k=0.15)  # bandaged-over eye, bulging
    f.sub(Ellipsoid(P((0, -1.9, -1.45)), (0.85, 0.7, 0.5), head_R), k=0.12)  # rotted mouth
    for k_ in range(6):  # teeth, upper and lower
        x = -0.5 + 0.2 * k_
        f.add(Cone(P((x, -1.2, -1.05)), P((x, -1.7, -1.38)), rf(0.15), rf(0.12)), k=0.03)  # rooted in the jaw
        f.add(Cone(P((x * 0.9, -1.15, -2.0)), P((x * 0.9, -1.6, -1.6)), rf(0.15), rf(0.12)), k=0.03)
    # ---- hands: clawed fingers bursting from the wraps
    hops = OpList()
    _hand(hops, arm[-1][2] + np.array([0, -0.2, 0]), np.array([0.05, -1.0, -0.1]), np.array([0.1, 0.0, -1.0]),
          s=1.05, spread=16.0, curl=18.0, talon=0.6)
    _hand(hops, arm[1][2] + np.array([0, 0, -0.2]), np.array([0.05, -0.15, -1.0]), np.array([-1.0, 0.0, 0.1]),
          s=1.0, spread=8.0, curl=34.0, talon=0.6)
    for op, p, k_ in hops.ops:
        f.apply(p, op, k_)
    # ---- loose ends of linen
    loose = []
    wr_pt = arm[1][2] + np.array([0.2, 0.1, 0.1])
    drop = [wr_pt + np.array([0.15 * math.sin(2.2 * t), 0.35 * math.sin(3.1 * t), 0]) * 1.0
            + np.array([0.5 * t, 0.6 * t, -(wr_pt[2] - Z(0.9)) * t]) for t in np.linspace(0, 1, 11)]
    # the bandage falling from the wrist: a sheet of linen with soft folds, twisting as it falls, then
    # lying in a loose loop on the floor and ending in a frayed edge of separate tails
    pool = [drop[-1] + np.array([0.5, 0.6, -0.5]), drop[-1] + np.array([1.7, 1.3, -0.55]),
            drop[-1] + np.array([3.0, 0.9, -0.55]), drop[-1] + np.array([3.6, -0.4, -0.55]),
            drop[-1] + np.array([2.8, -1.5, -0.55])]
    path = drop + pool
    A_, B_ = [], []
    for i, q in enumerate(path):
        t = i / (len(path) - 1)
        tg = _n(path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)])
        on_floor = i >= len(drop)
        base_n = np.array([0, 0, 1.0]) if on_floor else np.array([math.cos(1.6 * t), math.sin(1.6 * t), 0])
        wv = _n(np.cross(tg, base_n))
        fold = 0.25 * math.sin(i * 1.9)  # soft folds: the width direction rocks back and forth
        wv = _n(wv + np.cross(tg, wv) * fold)
        hw = 0.7 - 0.12 * t
        A_.append(q - wv * hw)
        B_.append(q + wv * hw)
    for op, p_, k_ in membrane_ops(polyline(A_), polyline(B_), th, nu=60, nv=2, sag=0.12, hint=(0, -1, 0.3), k=0.06):
        f.apply(p_, op, k_)
    end = path[-1]
    tg_end = _n(path[-1] - path[-2])
    w_end = _n(np.cross(tg_end, (0, 0, 1.0)))
    for o, ln in ((-0.42, 1.0), (0.0, 1.4), (0.42, 0.8)):  # the frayed end
        q0 = end + w_end * o
        loose += strip_ops([q0, q0 + tg_end * ln * 0.5 + w_end * o * 0.4, q0 + tg_end * ln + w_end * o * 0.9],
                           config.fdm_pick(0.36, 0.5), th, normal_hint=(0, 0, 1))
    for p0, d in ((np.array([1.9, -1.45, Z(17.0)]), np.array([0.4, -0.5, -3.2])),
                  (np.array([-2.0, -0.9, Z(15.4)]), np.array([-0.3, -0.2, -2.6])),
                  (np.array([2.3, -3.4, Z(8.6)]), np.array([0.3, -0.3, -2.2]))):
        loose += strip_ops(curve(p0, p0 + d * 0.5 + np.array([0, -0.4, 0]), p0 + d, n=6), config.fdm_pick(0.7, 1.1), th,
                           normal_hint=(0, -1, 0))
    nape = P((0.0, 1.7, -0.3))
    loose += strip_ops(curve(nape, nape + np.array([0.3, 1.6, -1.2]), nape + np.array([0.7, 2.2, -4.0]), n=7),
                       config.fdm_pick(0.75, 1.1), th, normal_hint=(0, 1, 0))
    for op, p, k_ in loose:
        f.apply(p, op, k_)
    # ---- burial goods: broad bead collar and a scarab pectoral
    for row, dz in enumerate((-0.6, -0.95, -1.35)):
        for a in np.radians(np.arange(-95, 96, 11 - row * 2.5)):
            d = _n(np.array([math.sin(a) * 0.9, -math.cos(a), dz]))
            p = f.surface_point(np.array([0, -1.3, Z(24.4)]), d, t_max=6.0)
            if p is not None:
                f.add(Sphere(p + d * config.fdm_pick(0.18, 0.0), rf(0.32)), k=config.fdm_pick(0.05, 0.12))  # standing proud of the wrap
    sp = f.surface_point(np.array([0, -0.8, Z(21.4)]), (0, -1, 0), t_max=6.0)
    if sp is not None:
        sR = rot_matrix(-75, 0, 0)
        f.add(Ellipsoid(sp + np.array([0, -0.2, 0]), (0.75, 0.38, 0.95), sR), k=0.12)  # scarab body
        f.add(Ellipsoid(sp + np.array([0, -0.35, 0.95]), (0.45, 0.3, 0.32)), k=0.08)  # head
        f.sub(Cone(sp + np.array([0, -0.62, -0.7]), sp + np.array([0, -0.62, 0.6]), 0.07), k=0.02)  # wing seam
        for sx in (-1, 1):  # outspread wings
            f.add(Ellipsoid(sp + np.array([sx * 1.3, -0.1, 0.2]), (1.0, 0.25, 0.5), rot_matrix(0, sx * 18, 0)), k=0.12)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(head_c, (0, 0, 1))
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:  # drop stray flecks (a tooth or bead pinched off on FDM)
        from manifold3d import Manifold, OpType
        m_fig = Manifold.batch_boolean([q for q in parts if q.volume() > 0.5], OpType.Add)
    # ---- tomb floor
    gops = []
    jc = np.array([-6.4, -5.4, Z(1.15)])  # toppled canopic jar, mouth toward the front-left
    ja = _n(np.array([-0.8, -0.6, 0.05]))
    gops.append(("add", Cone(jc - ja * 1.6, jc + ja * 1.3, 0.95, 1.25), 0.6))
    gops.append(("add", Ellipsoid(jc, (1.3, 1.3, 1.3)), 0.6))
    gops.append(("add", Torus(jc + ja * 1.3, ja, 0.82, config.fdm_pick(0.24, 0.36)), 0.08))  # a thick rolled rim round the mouth
    gops.append(("sub", Cone(jc + ja * config.fdm_pick(0.6, 1.0), jc + ja * 2.0, config.fdm_pick(0.6, 0.28)), 0.1))  # open mouth, deep
    for z_ in (-0.9, 0.2):
        gops.append(("sub", Torus(jc + ja * z_, ja, 1.28 + 0.1 * z_, 0.12), 0.02))
    lc = np.array([-8.4, -1.4, Z(0.9)])  # jackal-head lid, rolled aside
    gops.append(("add", Ellipsoid(lc, (0.9, 0.9, 0.75)), 0.0))
    gops.append(("add", Cone(lc + np.array([0, -0.3, 0.2]), lc + np.array([0.3, -1.7, 0.1]), 0.55, 0.22), 0.3))  # snout
    for sx in (-1, 1):
        gops.append(("add", Cone(lc + np.array([sx * 0.45, 0.1, 0.5]), lc + np.array([sx * 0.6, 0.2, 1.6]), config.fdm_pick(0.3, 0.5), config.fdm_pick(_tip(0.12), 0.45)), 0.1))
    # cracked corner of a sarcophagus lid with carved bands
    sc = np.array([5.8, 7.2, Z(0.55)])
    sR = rot_matrix(0, 0, -28)
    gops.append(("add", Box(sc, (3.4, 2.0, 0.6), 0.2, sR), 0.0))
    for k_ in range(3):
        gops.append(("sub", Box(sc + sR @ np.array([-2.2 + 1.6 * k_, 0, 0.6]), (0.12, 2.1, 0.12), 0.0, sR), 0.03))
    if not config.FDM:  # (on FDM the break leaves a sliver)
        gops.append(("sub", Cone(sc + sR @ np.array([3.6, -2.4, 0.3]), sc + sR @ np.array([1.6, 2.4, 0.3]), 0.45), 0.1))  # broken edge
    for c, r in (((-3.8, 7.6), 1.6), ((7.6, -4.6), 1.3), ((-8.0, 3.6), 1.1)):  # drifted sand
        gops.append(("add", Ellipsoid((c[0], c[1], Z(0.0)), (r * 1.4, r, 0.5)), 0.4))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def lerp3(a, b, t):
    return np.asarray(a, float) + (np.asarray(b, float) - np.asarray(a, float)) * t


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mummy.py",
#  "items": [
#   {"id": "detail:mummy", "name": "Mummy", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/mummy.jpg", "hp": 58, "armor_class": 11, "challenge": 3.0, "stat_block": "Mummy (SRD 5.1)", "engraved": "HP 58",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["bludgeoning", "necrotic"],
#     "environment": ["desert", "ruins", "shadowfell", "temple", "tomb"],
#     "features": ["bandages", "claws", "exposed jaw", "glowing eye", "trailing wraps"],
#     "gear": ["bead collar", "canopic jar", "scarab amulet"],
#     "immunity": ["necrotic", "poison"],
#     "origin": ["egyptian"],
#     "pose": ["lurching forward, reaching"],
#     "race": ["mummy"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["tomb guardian"],
#     "vulnerability": ["fire"],
#     "weapons": ["claws"]}}
#  ]}
# ///

"""Shared dwarf kit for the Dwarf Cleric (#22) and the Dwarf Fighter (#23), Medium, 25 mm base.

Proportions: a short, broad figure (torso x0.84, legs x0.58, arms x0.8, shoulder and hip span x1.22, a large
head) that stands about 23 mm from sole to crown. Parts: a dwarven face (heavy brow ridge, deep-set eyes, a big
bulbous nose with nostril wings, broad cheekbones, bushy eyebrows), drooping moustache wings with hair
grooves, a bearded jaw mass with strand grooves, a braid with metal beard rings, heavy boots with a
reinforced toe cap and an instep strap, a rounded riveted skull cap (no nasal bar: the face stays fully
visible) and a wide belt with a large buckle.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere
from detailed.arms import Plate
from detailed.biped import grad, lerp
from detailed.canine import _basis, _n
from detailed.folk import Torus
from detailed.human import Inter, Plane, Union, add_strap, surface_ring

DWARF = {"scale": 1.0, "head_scale": 1.16, "torso_mul": 0.84, "leg_mul": 0.58, "arm_mul": 0.8, "span_mul": 1.22}
LEG_LEN = (7.3 + 7.1) * 0.58


# ------------------------------------------------------------------ face
def dwarf_face_ops(J, P):
    """Dwarven face: heavy brow, deep-set eyes, bulbous nose, broad cheekbones, bushy brows. Returns ops."""
    hs, R = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, R)
    ops = [("add", E((0, -1.3, 0.9), (1.65, 1.0, 0.95)), 0.6),  # forehead into the brow
           ("add", E((0, -1.95, 0.45), (1.45, 0.5, 0.4)), 0.3),  # heavy brow ridge
           ("add", E((0, -1.3, -1.6), (1.7, 1.15, 0.95)), 0.4),  # broad jaw
           ("add", Cone(P((0, -2.2, 0.2)), P((0, -2.75, -0.7)), 0.28 * hs, 0.42 * hs), 0.15),  # nose bridge
           ("add", Sphere(P((0, -2.8, -0.75)), 0.5 * hs), 0.15)]  # bulbous nose tip
    for sx in (-1, 1):
        ops.append(("add", Sphere(P((sx * 0.38, -2.6, -0.85)), 0.28 * hs), 0.1))  # nostril wings
        ops.append(("add", E((sx * 1.1, -1.75, -0.45), (0.7, 0.55, 0.5)), 0.3))  # broad cheekbones
        ops.append(("add", E((sx * 0.62, -2.12, 0.27), (0.5, 0.25, 0.17)), 0.1))  # brow shelf over the eye
        ops.append(("sub", Sphere(P((sx * 0.6, -2.3, -0.1)), 0.3 * hs), 0.1))  # deep-set eye socket
        ops.append(("add", Sphere(P((sx * 0.6, -2.0, -0.07)), 0.26 * hs), 0.04))  # eyeball, set back
        ops.append(("add", E((sx * 1.15, -1.1, -1.8), (0.5, 0.8, 0.5)), 0.3))  # jaw angle
        for j in range(4):  # bushy eyebrow: strands fanning out and up
            a = P((sx * 0.25, -2.15, 0.55 + 0.03 * j))
            b = P((sx * (1.15 - 0.08 * j), -1.95 - 0.04 * j, 0.75 + 0.05 * (j - 1.5)))
            ops.append(("add", Cone(a, b, rf(0.14 * hs)), 0.05))
    return ops


def moustache_ops(P, hs):
    """Two thick drooping moustache wings, each with hair grooves. Returns ops."""
    rf = config.r_feature
    ops = []
    for sx in (-1, 1):
        p0, p1, p2 = (sx * 0.1, -2.62, -1.3), (sx * 0.85, -2.45, -1.55), (sx * 1.25, -2.2, -2.6)
        ops.append(("add", Cone(P(p0), P(p1), 0.36 * hs, 0.34 * hs), 0.12))
        ops.append(("add", Cone(P(p1), P(p2), 0.34 * hs, rf(0.2 * hs)), 0.1))
        a0, a1 = np.asarray(p1, float), np.asarray(p2, float)
        for o in ((0.0, -0.3, 0.0), (sx * 0.22, -0.22, 0.0), (-sx * 0.22, -0.22, 0.0)):
            o = np.asarray(o, float)
            ops.append(("sub", Cone(P(lerp(a0, a1, 0.08) + o), P(lerp(a0, a1, 0.95) + o * 0.55), 0.05), 0.03))
    return ops


def beard_mass(f, P, E, hs, seed=0):
    """Beard over the jaw and chin, with strand grooves running down its front. Applied to f."""
    f.add(E((0, -1.75, -1.95), (1.8, 0.95, 1.05)), k=0.4)
    f.add(E((0, -1.95, -3.0), (1.6, 0.9, 1.25)), k=0.4)
    for sx in (-1, 1):
        f.add(E((sx * 1.3, -1.3, -1.5), (0.65, 0.8, 1.2)), k=0.4)
    rng = np.random.default_rng(seed + 11)
    out = _n(P((0, -1, 0)) - P((0, 0, 0)))
    for _ in range(26):
        x = rng.uniform(-1.45, 1.45)
        z0 = rng.uniform(-3.4, -2.0)
        o0, o1 = P((x, -1.2, z0)), P((x * 0.96, -1.2, z0 - rng.uniform(0.6, 1.1)))
        q0 = f.surface_point(o0, out, t_max=3.5)
        q1 = f.surface_point(o1, out, t_max=3.5)
        if q0 is not None and q1 is not None and np.linalg.norm(q1 - q0) < 1.8:
            f.sub(Cone(q0, q1, 0.06), k=0.03)


def braid(f, pts, rb, fwd, rings=()):
    """Alternating-lobe braid along the polyline pts, with a two-band metal ring at each t in rings."""
    pts = [np.asarray(p, float) for p in pts]
    for i in range(len(pts) - 1):
        a_, b_ = pts[i], pts[i + 1]
        L = float(np.linalg.norm(b_ - a_))
        nlob = max(2, int(L / 0.7))
        for j in range(nlob):
            c = lerp(a_, b_, (j + 0.5) / nlob)
            tilt = (1 if (i * 7 + j) % 2 else -1)
            dd = _n(b_ - a_)
            side_ = _n(np.cross(dd, fwd))
            f.add(Ellipsoid(c + side_ * tilt * 0.12, (rb * 0.85, rb * 0.62, rb * 0.95),
                            _basis(_n(dd + side_ * tilt * 0.6), fwd)), k=0.08)
    seg = [float(np.linalg.norm(b - a)) for a, b in zip(pts[:-1], pts[1:])]
    total = sum(seg)
    for t in rings:
        s_, i = t * total, 0
        while i < len(seg) - 1 and s_ > seg[i]:
            s_ -= seg[i]
            i += 1
        q = lerp(pts[i], pts[i + 1], min(s_ / seg[i], 1.0))
        ax = _n(pts[i + 1] - pts[i])
        f.add(Torus(q, ax, rb * 1.05, config.r_feature(0.22)), k=0.04)
        f.add(Torus(q + ax * 0.3, ax, rb * 1.05, config.r_feature(0.22)), k=0.04)


# ------------------------------------------------------------------ boots
def heavy_boot(f, J, sx, g):
    """Reinforced toe cap and an instep strap on a boot built with boot_ops (ground Z g)."""
    s = J["s"]
    an = J[("ankle", sx)]
    fd = J[("toe", sx)]
    fd = _n(np.array([fd[0], fd[1], 0.0]))
    M = _basis((0, 0, 1), fd)
    foot_c = np.array([an[0], an[1], g]) + fd * 1.05 * s
    tc = foot_c + fd * 1.55 * s + np.array([0, 0, 0.5 * s])
    f.add(Ellipsoid(tc, np.array([0.92, 0.95, 0.55]) * s * 1.15, M), k=0.1)
    f.add(Torus(foot_c + fd * 0.35 * s + np.array([0, 0, 0.78 * s]), fd, 0.92 * s, config.r_feature(0.2)), k=0.05)


# ------------------------------------------------------------------ helm skull
def skull_cap(J, P):
    """Rounded riveted skull cap with a brow band; the face stays open. Returns ops."""
    s, R = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    skull = Union([E((0, 0.25, 0.6), (2.55, 2.75, 2.5))])
    cut = Plane(P((0, 0, 0.45)), R @ -_n(np.array([0, 0.15, 1.0])))
    ops = [("add", Inter(skull, cut, config.fdm_pick(0.06, 0.25) * s), 0.08)]
    band = []
    for a in np.linspace(-math.pi, math.pi, 33):
        y = 0.25 - 2.75 * math.cos(a)
        band.append(P((2.55 * math.sin(a), y, 0.45 - 0.15 * y + 0.12)))
    ops += [("add", Cone(a, b, rf(0.36 * s)), 0.08) for a, b in zip(band[:-1], band[1:])]
    for i in range(0, 32, 4):
        q = band[i]
        ops.append(("add", Sphere(q + _n(q - P((0, 0.25, 0.62))) * 0.3 * s, rf(0.22 * s)), 0.04))
    return ops


# ------------------------------------------------------------------ belt
def belt_top(J, width):
    s, pel = J["s"], J["pelvis"]
    return pel[2] + 1.45 * s + 0.5 * width


def wide_belt(f, J):
    """Wide belt with a large buckle (tongue across the hole), laid on the current surface. Returns the
    belt points."""
    s, pel, Rp = J["s"], J["pelvis"], J["Rp"]
    width = config.fdm_min(1.15, 1.5)
    wc = np.array([pel[0], pel[1], pel[2] + 1.45 * s])
    belt = surface_ring(f, wc, Rp @ np.array([0, 0.12, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.4, n=48, out=0.1, t_max=7.0)
    add_strap(f, belt, wc, width, config.fdm_min(0.45, 1.0), k=0.1)
    if belt:
        front = min(belt, key=lambda q: q @ (Rp @ np.array([0, 1.0, 0])))
        nq = grad(f, front)
        uu = _n(np.cross((0, 0, 1.0), nq))
        Mb = np.stack([uu, np.cross(nq, uu), nq], 1)
        f.add(Box(front + nq * 0.3, (1.0, 0.85, config.fdm_min(0.25, 0.5)), 0.12, Mb), k=0.05)
        f.sub(Box(front + nq * 0.5, (0.6, 0.45, 0.25), 0.06, Mb), k=0.03)
        f.add(Cone(front + nq * 0.35 - uu * 0.7, front + nq * 0.35 + uu * 0.7, config.r_feature(0.14)), k=0.03)
    return belt


# ------------------------------------------------------------------ cheek guard
def cheek_guard(J, P, sx, z_bot=-1.9):
    """Plate hinged at the brow band, hanging beside the cheek (outward-facing), to local height z_bot."""
    top = np.array(P((sx * 2.25, -0.6, 0.35)))
    bot = np.array(P((sx * (2.0 + 0.1 * (-1.9 - z_bot) / 0.7 * 0.0), -1.1 if z_bot <= -1.9 else -0.9, z_bot)))
    v = _n(bot - top)
    out = np.array(J["Rh"] @ np.array([sx * 1.0, 0, 0]))
    u = _n(np.cross(v, out))
    L = float(np.linalg.norm(bot - top))
    poly = [(-0.75, 0.0), (0.75, 0.0), (0.62, L * 0.7), (0.5, L - 0.25), (0.2, L), (-0.2, L), (-0.5, L - 0.25), (-0.62, L * 0.7)]
    return ("add", Plate(top, u, v, poly, config.fdm_pick(0.6, 1.0), rr=0.12), 0.06)

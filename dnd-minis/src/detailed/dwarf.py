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
from detailed.biped import grad
from detailed.canine import _basis, _n
from detailed.folk import Torus
from detailed.human import Inter, Plane, Union, add_strap, surface_ring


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

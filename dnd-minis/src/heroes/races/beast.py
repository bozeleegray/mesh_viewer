"""Shared builders for beast-like species (#1320): tails, scale skin, claws."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Sphere
from detailed.biped import lerp, tube
from detailed.canine import _n, _tip, capsule_weight
from detailed.dragonborn_paladin import scale_skin


def tail_path(hero, length=14.0, side=-1.0, lift=1.0, n=9, root=(0.0, 2.0, -0.2)):
    """Tail centreline from the small of the back, out behind and round to one side, its last third lying
    on the base (kept inside the base disk). length in units of s."""
    J, s = hero.J, hero.s
    pel, Rp = J["pelvis"], hero.Rp
    t0 = pel + Rp @ (np.asarray(root, float) * s)
    z0 = t0[2]
    zb = hero.H + 0.5
    pts = []
    for i in range(n):
        u = i / (n - 1)
        ang = math.radians(90 + side * 110 * u ** 1.2)  # starts straight back (+y), swings round to the side
        r = 1.0 * s + length * s * 0.55 * u
        z = zb + (z0 - zb) * max(0.0, 1 - u * 1.5) ** (1.6 * lift)
        p = np.array([pel[0] + r * math.cos(ang) * 0.9, pel[1] + 1.0 * s + r * math.sin(ang), z])
        if i == 0:
            p = t0
        pts.append(p)
    lim = hero.R_top - 1.4
    out = []
    for p in pts:
        rr = math.hypot(p[0], p[1])
        if rr > lim:
            p = np.array([p[0] * lim / rr, p[1] * lim / rr, p[2]])
        out.append(p)
    return out


def add_tail(f, pts, r0, r1, k=0.12):
    n = len(pts)
    rr = [max(r0 + (r1 - r0) * (i / (n - 1)) ** 0.9, config.r_haft(0.45)) for i in range(n)]
    tube(f, pts, rr, k=k)
    f.add(Sphere(pts[-1], rr[-1]), k=0.08)
    return rr


def scales(f, hero, big_caps, fine_caps, seed):
    """Graded scales on bare skin inside the capsules (shingled on big_caps, granules on fine_caps)."""
    scale_skin(f, lambda X: capsule_weight(X, big_caps), lambda X: capsule_weight(X, fine_caps), seed)


def claws(f, hero, c, axis, back, length=0.6):
    """Short hooked claws at the fingertips of a gripping fist (frame of `fist_ops`)."""
    s = hero.s * 1.05
    ax = _n(axis)
    bk = _n(np.asarray(back, float) - ax * (np.asarray(back, float) @ ax))
    fw = np.cross(ax, bk)
    c = np.asarray(c, float)
    rf = config.r_feature
    for i in range(4):
        z = (-0.68 + 0.45 * i) * s
        tip = c + ax * z + fw * 0.55 * s - bk * 0.6 * s
        d = _n(-bk * 0.7 - fw * 0.5)
        f.add(Cone(tip, tip + d * length * s, rf(0.22 * s), _tip(0.07)), k=0.04)


def clawed_feet(f, hero, sf=1.0, toes=3):
    """Bare reptilian feet: the bare-foot kit's foot with long clawed toes splayed forward."""
    from detailed.folk import bare_foot_ops
    J, g = hero.J, hero.g
    rf = config.r_feature
    for sx in (-1, 1):
        an = J[("ankle", sx)]
        fw = _n(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]))
        b, d = bare_foot_ops(an, fw, g + 0.05, s=hero.s * sf, toe_spread=1.4)
        for op, q, k in b:
            f.apply(q, op, k)
        side = np.cross(fw, (0, 0, 1.0))
        base = np.array([an[0], an[1], g + 0.35 * hero.s]) + fw * 1.4 * hero.s * sf
        for j in range(toes):
            x = (j - (toes - 1) / 2) * 0.55 * hero.s * sf
            t0 = base + side * x
            t1 = t0 + _n(fw + side * x * 0.25) * 1.3 * hero.s * sf
            f.add(Cone(t0, t1, rf(0.32 * hero.s * sf), rf(0.24 * hero.s * sf)), k=0.12)
            f.add(Cone(t1, t1 + _n(fw - np.array([0, 0, 0.6])) * 0.45 * hero.s * sf, rf(0.2), _tip(0.08)), k=0.04)

"""Kamikiri, Small, 25 mm base: the hair-cutter of Japanese folklore, a creature that sneaks up at night
and snips off people's topknots and hair without their noticing. It is pictured with a bird's beak, a thin
body and arms ending in scissor blades. It stands on tatami in a mid-snip pose, blades open, a severed
topknot with its paper tie lying at its feet among clipped locks, a comb and a fallen hairpin beside it.

Built directly as one signed-distance field in the 25 mm frame: digitigrade bird-like legs with clawed
feet, a thin segmented insect-like body with a crest of spines, a long neck and a head with a long pointed
beak, round eyes and a crest, two arms ending in pairs of open scissor blades (flat tapered blades with a
pivot), a short stiff tail; on the tatami (grain, border) a severed topknot (a bound lock with a paper tie),
scattered locks, a comb and a hairpin.

Base (flagstone): tatami laid over the base top.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Kamikiri", "diam": 25.0, "size": "S", "height": 15.0, "color": (90, 80, 70)}
TAGS = {"category": "monster", "race": "kamikiri", "creature_type": "monstrosity", "role": "thief",
        "weapons": ["scissor-blade hands"], "gear": [], "armor": "none",
        "features": ["bird beak", "scissor hands", "thin body", "cuts hair"],
        "pose": "standing mid-snip over a severed topknot"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _blade(f, pivot, d, up, L, rf):
    """A flat, tapered scissor blade from the pivot along d, flat face normal `up`."""
    side = _n(np.cross(d, up))
    for i in range(4):
        t0, t1 = i / 4, (i + 1) / 4
        c = pivot + d * L * (t0 + t1) / 2
        w = 0.55 * (1 - 0.8 * (t0 + t1) / 2)
        f.add(Box(c, np.array([max(w, 0.36), L / 8 + 0.05, 0.36]), 0.1, np.column_stack([side, d, up])), k=0.04)


def build(seed=6464):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 17.0), config.vox(0.058))
    nz = Noise3(0.5, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.15
    TT = G + 0.6
    # ---- tatami (solid into the base), border, grain
    f.add(Box(np.array([0, 0, (TT + H - 0.5) / 2]), np.array([12.5, 12.5, (TT - H + 0.5) / 2]), 0.05), k=0.0)
    for x in np.arange(-12.0, 12.0, 0.8):
        f.sub(Box(np.array([x, 0, TT + 0.02]), np.array([0.07, 12.5, 0.07]), 0.0), k=0.0)
    # ---- digitigrade bird legs and clawed feet
    hip = np.array([0, 1.0, TT + 5.8])
    for sx in (-1, 1):
        kn = hip + np.array([sx * 1.1, -1.6, -1.8])
        hk = np.array([sx * 1.2, 1.8, TT + 1.8])
        ft = np.array([sx * 1.3, 0.6, TT + 0.3])
        f.add(Tube([hip + np.array([sx * 0.7, 0, 0]), kn, hk, ft], [0.7, 0.5, 0.36, 0.32]), k=0.2)
        f.add(Sphere(kn, 0.5), k=0.1)
        for a in (-30, 0, 30):
            r = math.radians(a)
            d = np.array([math.sin(r), -math.cos(r), 0])
            f.add(Tube(spline([ft, ft + d * 0.9, ft + d * 1.4 + np.array([0, 0, -0.25])], 2), [0.33, 0.31, 0.3, 0.3, 0.3]), k=0.06)  # claws
        f.add(Cone(ft, ft + np.array([0, 0.9, -0.2]), 0.26, rf(0.2)), k=0.05)  # back toe
    # ---- thin segmented body with a crest of spines, short stiff tail
    sp = spline([hip, hip + np.array([0, -0.6, 2.2]), hip + np.array([0, -1.4, 4.2])], 4)
    for i, p in enumerate(sp):
        f.add(Ellipsoid(p, (1.05 - 0.03 * i, 0.9, 0.55)), k=0.25)  # body segments
    for i in range(1, len(sp) - 1, 2):
        f.add(Cone(sp[i] + np.array([0, 0.7, 0.2]), sp[i] + np.array([0, 1.6, 0.9]), 0.28, rf(0.2)), k=0.06)  # back spines
    f.add(Cone(hip + np.array([0, 0.7, -0.2]), hip + np.array([0, 2.8, -1.2]), 0.5, rf(0.25)), k=0.15)  # stiff tail
    # ---- long neck, beaked head
    hc = sp[-1] + np.array([0, -1.0, 2.0])
    f.add(Cone(sp[-1], hc + np.array([0, 0.5, -0.6]), 0.55, 0.45), k=0.2)
    f.add(Ellipsoid(hc, (0.95, 1.05, 0.95)), k=0.2)
    f.add(Cone(hc + np.array([0, -0.8, 0.0]), hc + np.array([0, -3.0, -0.6]), 0.55, 0.3), k=0.12)  # long pointed beak
    f.sub(Cone(hc + np.array([0, -0.9, -0.15]), hc + np.array([0, -2.6, -0.55]), 0.1 if rf(0.1) == 0.1 else 0.12), k=0.02)  # beak line
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.7, -0.4, 0.25])
        f.add(Sphere(e, 0.32), k=0.04)  # round eye
        f.sub(Sphere(e + np.array([sx * 0.2, -0.12, 0]), 0.17), k=0.02)
    for j in range(4):  # crest
        f.add(Cone(hc + np.array([0, 0.2 + 0.25 * j, 0.7]), hc + np.array([0, 0.9 + 0.35 * j, 2.0 - 0.25 * j]), 0.25, rf(0.2)), k=0.06)
    HEAD_TOP = float(hc[2] + 2.0 - H)
    # ---- arms ending in open scissor blades, mid-snip
    for sx in (-1, 1):
        sh = sp[-2] + np.array([sx * 0.9, 0, 0.2])
        el = sh + np.array([sx * 1.6, -0.6, -1.0])
        pv = el + np.array([sx * 0.2, -1.8, 0.6])  # blade pivot
        f.add(Tube([sh, el, pv], [0.4, 0.34, 0.32]), k=0.15)
        f.add(Sphere(el, 0.38), k=0.08)
        f.add(Torus(pv, (1.0, 0, 0), 0.35, 0.16), k=0.03)  # pivot rivet
        d1 = _n(np.array([-sx * 0.25, -1.0, 0.45]))
        d2 = _n(np.array([-sx * 0.25, -1.0, -0.35]))
        _blade(f, pv, d1, np.array([1.0, 0, 0]), 2.6, rf)
        _blade(f, pv, d2, np.array([1.0, 0, 0]), 2.6, rf)
        f.add(Torus(pv + _n(-d1 - d2) * 0.7, (1.0, 0, 0), 0.4, 0.16), k=0.04)  # finger loop behind the pivot
    # ---- the severed topknot, clipped locks, a comb and a hairpin on the tatami
    tk = np.array([1.8, -5.2, TT + 0.45])
    td = _n(np.array([1.0, 0.3, 0]))
    f.add(Tube(spline([tk - td * 1.6, tk, tk + td * 1.2 + np.array([0, 0.3, 0.2])], 3), [0.5, 0.55, 0.55, 0.5, 0.45, 0.42, 0.4]), k=0.1)  # bound lock
    f.add(Torus(tk - td * 0.5, td, 0.6, 0.16), k=0.04)  # paper tie
    f.add(Torus(tk - td * 0.2, td, 0.6, 0.16), k=0.04)
    for j in range(7):  # scattered locks
        p = np.array([rng.uniform(-6, 6), rng.uniform(-7.5, -3.5), TT + 0.15])
        a = rng.uniform(0, math.pi)
        d = np.array([math.cos(a), math.sin(a), 0])
        f.add(Tube(spline([p - d, p + np.array([0.2, 0.2, 0.1]), p + d], 2), [rf(0.22)] * 5), k=0.04)
    cb = np.array([-5.2, -2.8, TT + 0.3])
    f.add(Box(cb, np.array([1.4, 0.4, 0.25]), 0.12, rot_matrix(0, 0, 20)), k=0.05)  # comb spine
    for j in range(-4, 5):
        p = cb + rot_matrix(0, 0, 20) @ np.array([j * 0.3, -0.55, 0])
        f.add(Box(p, np.array([0.15, 0.35, 0.28]), 0.05, rot_matrix(0, 0, 20)), k=0.02)  # teeth
    f.add(Cone(np.array([4.0, 3.6, TT + 0.3]), np.array([7.0, 2.6, TT + 0.3]), 0.3, 0.3), k=0.05)  # hairpin
    f.add(Sphere(np.array([4.0, 3.6, TT + 0.45]), 0.5), k=0.05)  # its bead
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the head crest above the base top."""
    return HEAD_TOP

"""Grootslang, Large, 50 mm base: the primordial elephant-serpent of South African legend that lairs in a
bottomless cave in the Richtersveld, hoarding diamonds and luring the greedy to their deaths. A vast
serpent body lies in heavy coils over a pile of cut gems at the mouth of its cave, and from the coils
rears a great elephant head with flared ears, long curving tusks and a raised, trumpeting trunk.

Built directly as one signed-distance field in the 50 mm frame: a Catmull-Rom spline tube body coiled
in a rising spiral with wrinkled-hide noise and belly ridges; an elephant head with a domed brow,
cheeks, flat flared ears, tusks, a ringed trunk curling up and small deep eyes; cave rock walls at the
back; and a heap of faceted gems (octahedra) spilling over the ground.

Base (rocky): the swapped-in 50 mm ground.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Grootslang", "diam": 50.0, "size": "L", "height": 27.0, "color": (92, 84, 74)}
TAGS = {"category": "monster", "race": "grootslang", "creature_type": "monstrosity", "role": "hoard guardian",
        "weapons": ["tusks", "bite", "constrict"], "gear": [], "armor": "none",
        "features": ["elephant head", "serpent body", "tusks", "trunk", "gems", "cave"],
        "pose": "coiled over a gem hoard, trunk raised trumpeting"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


class _Gem(Func):
    """Octahedron (a cut diamond) of radius r about c, rotated by M."""

    def __init__(self, c, r, M):
        c = np.asarray(c, float)
        Mi = np.asarray(M, float).T

        def fn(X, Y, Z):
            px, py, pz = X - c[0], Y - c[1], Z - c[2]
            q = [px * Mi[k, 0] + py * Mi[k, 1] + pz * Mi[k, 2] for k in range(3)]
            return ((np.abs(q[0]) + np.abs(q[1]) + np.abs(q[2]) * 0.8) - r) * 0.577

        super().__init__(fn, c - r * 1.4, c + r * 1.4)


def build(seed=2047):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 28.0), config.vox(0.118))
    nz = Noise3(1.2, seed)
    fine = Noise3(0.35, seed + 1)
    hide = lambda X, Y, Z: 0.22 * nz(X, Y, Z) + 0.1 * fine(X, Y, Z)
    # cave wall arc behind
    rock = lambda X, Y, Z: 0.6 * nz(X * 0.7, Y * 0.7, Z * 0.7)
    for (x, y, a, b, c) in ((-12.0, 12.5, 5.5, 4.0, 10.0), (0.0, 15.5, 7.5, 3.5, 12.0), (12.0, 12.5, 5.5, 4.0, 9.0),
                            (-6.0, 15.0, 4.5, 3.5, 8.0), (7.0, 15.0, 4.5, 3.5, 9.0)):
        f.add(Displace(Ellipsoid(np.array([x, y, H]), (a, b, c)), rock, 0.8), k=1.5)
    # coiled serpent body: spiral of the tail round the hoard, rising into the neck
    ctrl = []
    for i in range(14):
        t = i / 13
        a = math.radians(110 + 560 * t)
        r = 12.5 - 7.0 * t
        ctrl.append((math.cos(a) * r, 2.0 + math.sin(a) * r, H + 1.2 + 4.2 * t))
    ctrl += [(0.0, 0.5, H + 8.5), (0.0, -1.8, H + 13.5), (0.0, -3.4, H + 17.5)]
    P = spline(ctrl, 6)
    n = len(P)
    rs = [0.6 + 2.6 * min(1.0, i / (n * 0.55)) for i in range(n)]
    rs = [r if i < n * 0.8 else r * (1.0 - 0.15 * (i - n * 0.8) / (n * 0.2)) for i, r in enumerate(rs)]
    f.add(Displace(Tube(P, rs), hide, 0.35), k=0.0)
    for i in range(2, n - 2, 2):  # belly ridges
        p = np.asarray(P[i])
        t = _n(np.asarray(P[i + 1]) - np.asarray(P[i - 1]))
        f.add(Torus(p, t, rs[i] * 0.9, 0.22), k=0.15)
    # elephant head
    hc = np.array([0.0, -5.2, H + 19.5])
    f.add(Displace(Ellipsoid(hc, (3.6, 3.4, 3.6), rot_matrix(-10, 0, 0)), hide, 0.3), k=1.0)
    f.add(Sphere(hc + np.array([0, -1.8, 1.8]), 2.4), k=0.8)  # domed brow
    for s in (-1, 1):
        f.add(Ellipsoid(hc + np.array([s * 1.9, -2.2, -1.2]), (1.5, 1.6, 1.9)), k=0.6)  # cheek
        e = hc + np.array([s * 2.6, -2.6, 0.6])
        f.sub(Sphere(e, 0.55), k=0.15)
        f.add(Sphere(e + np.array([-s * 0.1, 0.1, 0]), 0.42), k=0.05)  # small deep eye
        ec = hc + np.array([s * 4.2, 0.6, 0.0])
        f.add(Displace(_FlatEllipse(ec, _n((0.25 * s, -1.0, 0)), np.array([0, 0, 1.0]), _n((1.0, 0.25 * s, 0)), 3.6, 4.0, 0.8),
                       hide, 0.3), k=0.8)  # flared ear
        f.add(Torus(ec + np.array([s * 0.2, -0.3, 0]), _n((1.0, 0.25 * s, 0)), 3.1, 0.35), k=0.2)  # ear rim fold
        t0 = hc + np.array([s * 1.3, -3.6, -2.4])
        f.add(Tube([t0, t0 + np.array([s * 0.8, -2.4, -2.2]), t0 + np.array([s * 1.6, -5.2, -2.0]), t0 + np.array([s * 1.6, -7.0, 0.2])],
                   [0.75, 0.68, 0.55, 0.4]), k=0.15)  # tusk
    # trunk: down from the face then curling up, trumpeting
    tp = [hc + np.array([0, -3.6, 0.6]), hc + np.array([0, -5.2, -2.6]), hc + np.array([0, -6.6, -5.0]),
          hc + np.array([0, -8.8, -5.2]), hc + np.array([0, -10.4, -3.2]), hc + np.array([0, -11.2, -0.4]),
          hc + np.array([0, -11.4, 1.8])]
    TP = spline(tp, 6)
    trs = [1.5 - 0.85 * i / (len(TP) - 1) for i in range(len(TP))]
    f.add(Tube(TP, trs), k=0.4)
    for i in range(2, len(TP) - 2, 2):
        p = np.asarray(TP[i])
        t = _n(np.asarray(TP[i + 1]) - np.asarray(TP[i - 1]))
        f.add(Torus(p, t, trs[i] * 0.95, 0.12), k=0.05)  # trunk wrinkle ring
    tip = np.asarray(TP[-1])
    f.add(Torus(tip, _n(np.asarray(TP[-1]) - np.asarray(TP[-2])), 0.6, 0.25), k=0.1)
    f.sub(Sphere(tip + np.array([0, 0, 0.3]), 0.35), k=0.05)  # nostril
    HEAD_TOP = float(hc[2] + 3.6 - H)
    # gem hoard spilling out of the coils
    rng = np.random.default_rng(seed)
    f.add(Displace(Ellipsoid(np.array([0.0, -13.5, H]), (9.0, 5.0, 1.6)), rock, 0.5), k=0.6)
    for j in range(22):
        a = rng.uniform(0, 2 * math.pi)
        r = rng.uniform(0, 1) ** 0.6
        c = np.array([math.cos(a) * r * 8.0, -13.5 + math.sin(a) * r * 4.2, H + 1.2 + (1 - r) * 1.2])
        f.add(_Gem(c, rng.uniform(1.0, 1.6), rot_matrix(*rng.uniform(0, 180, 3))), k=0.05)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.4)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 2.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Crown of the head above the base top."""
    return HEAD_TOP

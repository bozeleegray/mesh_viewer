"""Bakunawa, Large, 50 mm base: the great moon-eating sea serpent of Philippine mythology, said to rise
from the sea and swallow the moon, causing eclipses. A long, finned serpent-dragon loops in and out
of a heaving sea in great coils, its neck reared high and its horned, whiskered head clamping the
rim of a cratered full moon in its jaws.

Built directly as one signed-distance field in the 50 mm frame: a Catmull-Rom spline tube body that
dives through the sea surface in three humps, with a fine scale texture, a dorsal fin crest and paired
side fins; a long dragon head with an upper snout, dropped lower jaw, teeth, horns, eyes, gill frills and
barbels; a moon disc with craters held edge-on in the jaws; a sea slab with wave crests and foam rings
where the coils break the surface.

Base (rocky): the swapped-in 50 mm ground.

Mythological creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Bakunawa", "diam": 50.0, "size": "L", "height": 30.0, "color": (40, 70, 80)}
TAGS = {"category": "monster", "race": "bakunawa", "creature_type": "dragon", "role": "devourer",
        "weapons": ["bite"], "gear": [], "armor": "scale",
        "features": ["sea serpent", "moon", "fins", "horns", "waves"],
        "pose": "coiled through the sea, rearing with the moon in its jaws"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=2043):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 31.0), config.vox(0.1))
    nz = Noise3(0.9, seed)
    fine = Noise3(0.3, seed + 1)
    W = H + 1.4  # sea surface
    # heaving sea
    f.add(Ellipsoid(np.array([0.0, 2.0, H - 0.3]), (22.0, 21.0, 1.7)), k=0.8)
    wave = lambda X, Y, Z: 0.35 * nz(X, Y, Z)
    rng = np.random.default_rng(seed)
    for j in range(9):
        a = rng.uniform(0, 2 * math.pi)
        r = rng.uniform(9.0, 17.0)
        c = np.array([math.cos(a) * r, 2.0 + math.sin(a) * r, W - 0.1])
        f.add(Displace(Ellipsoid(c, (3.2, 1.2, 0.8), rot_matrix(0, 0, math.degrees(a) + 90)), wave, 0.4), k=0.6)  # wave crest
    # serpent body: tail curling up at the back, three humps through the surface, neck reared at the front
    ctrl = [(14.5, 13.0, W + 6.5), (13.0, 9.5, W + 2.5), (10.0, 6.5, W - 2.6), (7.0, 10.0, W + 6.0),
            (2.5, 12.5, W - 2.6), (-3.0, 11.0, W + 6.5), (-8.0, 6.0, W - 2.6), (-7.0, 0.5, W + 3.5),
            (-3.5, -2.0, W + 9.0), (-0.8, -3.2, W + 14.5), (0.0, -4.4, W + 19.0)]
    P = spline(ctrl, 7)
    n = len(P)
    rs = [0.55 + 2.0 * min(1.0, i / (n * 0.45)) - 0.35 * max(0.0, (i - n * 0.7) / (n * 0.3)) for i in range(n)]
    scale = lambda X, Y, Z: 0.12 * fine(X, Y, Z)
    f.add(Displace(Tube(P, rs), scale, 0.2), k=0.0)
    # dorsal crest and side fins along the coils above the water
    for i in range(3, n - 3, 3):
        p = np.asarray(P[i])
        if p[2] < W + 1.8:
            continue
        t = _n(np.asarray(P[i + 1]) - np.asarray(P[i - 1]))
        side = _n(np.cross(t, (0, 0, 1.0)))
        up = _n(np.cross(side, t))
        r = rs[i]
        f.add(Cone(p + up * (r * 0.7), p + up * (r + 1.6) - t * 0.8, 0.55, 0.3), k=0.25)  # dorsal spine
        if i % 6 == 0:
            for s in (-1, 1):
                b = p + side * s * r * 0.8
                f.add(_FlatEllipse(b + side * s * 1.2 - up * 0.3, side * s, t, up, 1.5, 1.0, 0.55), k=0.3)  # side fin
    # head: long dragon head, jaws gaping round the moon's rim
    hc = np.array([0.0, -6.6, W + 20.0])
    f.add(Displace(Ellipsoid(hc, (2.6, 3.3, 2.3), rot_matrix(-10, 0, 0)), scale, 0.2), k=0.8)
    up_tip = hc + np.array([0, -6.2, 0.4])
    f.add(Cone(hc + np.array([0, -1.6, 0.6]), up_tip, 1.9, 1.05), k=0.5)  # upper snout
    f.add(Sphere(up_tip, 1.15), k=0.3)
    lo_tip = hc + np.array([0, -5.0, -4.4])
    f.add(Cone(hc + np.array([0, -1.2, -1.6]), lo_tip, 1.5, 0.85), k=0.4)  # dropped lower jaw
    for t in np.linspace(0.25, 0.95, 5):
        for s in (-1, 1):
            q = hc + np.array([0, -1.6, 0.6]) + (up_tip - hc - np.array([0, -1.6, 0.6])) * t + np.array([s * 1.0, 0, -1.2])
            f.add(Cone(q, q + np.array([0, 0, -0.9]), 0.32, 0.2), k=0.05)  # upper teeth
            q = hc + np.array([0, -1.2, -1.6]) + (lo_tip - hc - np.array([0, -1.2, -1.6])) * t + np.array([s * 0.8, 0, 0.6])
            f.add(Cone(q, q + np.array([0, 0.2, 0.8]), 0.3, 0.2), k=0.05)  # lower teeth
    for s in (-1, 1):
        e = hc + np.array([s * 1.9, -1.8, 1.0])
        f.add(Sphere(e, 0.7), k=0.15)  # eye
        f.add(Cone(e + np.array([-s * 0.3, -0.4, 0.5]), e + np.array([s * 0.5, 0.6, 1.1]), 0.5, 0.35), k=0.15)  # brow ridge
        hb = hc + np.array([s * 1.3, 1.4, 1.6])
        f.add(Tube([hb, hb + np.array([s * 0.8, 1.6, 1.6]), hb + np.array([s * 1.0, 3.6, 2.2])], [0.7, 0.5, 0.35]), k=0.2)  # horn
        g = hc + np.array([s * 2.2, 1.2, -0.6])
        f.add(_FlatEllipse(g + np.array([s * 0.8, 0.8, 0]), _n((s, 0.4, 0)), _n((0, 1.0, 0.3)), _n((-0.4 * s, 0, 1.0)),
                           1.9, 1.4, 0.55), k=0.3)  # gill frill
        b0 = up_tip + np.array([s * 0.9, 0.6, -0.2])
        f.add(Tube([b0, b0 + np.array([s * 1.8, 0.8, -1.0]), b0 + np.array([s * 2.6, 2.2, -2.6])], [0.42, 0.38, 0.34]), k=0.1)  # barbel
    HEAD_TOP = float(hc[2] + 2.3 - H)
    # the moon, held edge-on between the jaws
    mc = hc + np.array([0, -4.8, -4.8])
    f.add(_FlatEllipse(mc, np.array([1.0, 0, 0]), np.array([0, 0, 1.0]), np.array([0, 1.0, 0]), 3.8, 3.8, 0.9), k=0.3)
    for sy, cr in ((-1, ((-1.5, 0.9, 0.85), (1.3, -1.2, 0.6), (0.6, 1.9, 0.35), (-0.4, -2.3, 0.4), (2.4, 0.6, 0.3), (-2.5, -0.9, 0.3))),
                   (1, ((1.1, 1.3, 0.7), (-1.6, -1.0, 0.5), (0.2, -2.4, 0.35), (2.3, -0.6, 0.3)))):
        for (u, v, r) in cr:
            f.sub(Sphere(mc + np.array([u, sy * (0.9 + r * 0.6), v]), r), k=0.15)  # shallow crater
            f.add(Torus(mc + np.array([u, sy * 0.8, v]), np.array([0, 1.0, 0]), r * 0.95, 0.12 + r * 0.05), k=0.05)  # crater rim
    # foam rings where the coils break the surface
    for i in range(1, n):
        a, b = np.asarray(P[i - 1]), np.asarray(P[i])
        if (a[2] - W) * (b[2] - W) < 0:
            q = a + (b - a) * (W - a[2]) / (b[2] - a[2])
            f.add(Displace(Torus(q, np.array([0, 0, 1.0]), rs[i] + 0.6, 0.55), wave, 0.4), k=0.3)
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
    """Crown of the head above the base top (horns excluded)."""
    return HEAD_TOP

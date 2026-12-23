"""Ningyo, Medium, 25 mm base: the human fish of Japanese folklore, not a beautiful mermaid but a great
carp-like fish with a human face (sometimes a monkey's mouth and a few teeth), whose flesh grants long life
and whose capture brings storms and misfortune. It lies half-beached on the rocks of a cove, caught in a
fisherman's line, its body arched, tail fin raised, its pale, unsettlingly human face turned toward the
viewer with a wide, toothy mouth; a fishing basket and the net's cork floats lie on the stones.

Built directly as one signed-distance field in the 25 mm frame: a carp-like body (deep belly, tapering tail
stock, overlapping scale rows, lateral line, dorsal, pectoral, pelvic and anal fins with rays, a forked tail
fin), a human face on the front of the head (brow, closed-lipped wide mouth with teeth, nose, eyes with lids,
ears like gill flaps, a few strands of hair), barbels; a coiled net rope and cork floats;
wet cove rocks and a basket.

Base (rocky): a cove.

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

META = {"name": "Ningyo", "diam": 25.0, "size": "M", "height": 12.0, "color": (190, 170, 150)}
TAGS = {"category": "monster", "race": "ningyo", "creature_type": "monstrosity", "role": "omen",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["carp body", "human face", "scales", "caught by fishermen"],
        "pose": "half-beached on cove rocks, tail raised"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=3636):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 14.0), config.vox(0.07))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- cove rocks
    for (x, y, a, b, c) in ((-3.5, 2.0, 5.0, 3.5, 1.6), (4.0, 1.0, 4.0, 3.2, 1.3), (0.0, 5.0, 6.0, 3.0, 1.2), (-6.0, -4.5, 2.2, 1.8, 0.9)):
        f.add(Displace(Ellipsoid(np.array([x, y, G]), (a, b, c)), lambda X, Y, Z: 0.25 * nz(X, Y, Z), 0.28), k=0.8)
    # ---- the carp-like body along a curved spine, arched, tail raised
    sp = spline([np.array([-1.5, -3.6, G + 2.6]), np.array([-1.0, -0.5, G + 3.3]), np.array([0.5, 2.5, G + 3.4]),
                 np.array([2.2, 4.8, G + 4.6]), np.array([3.6, 6.2, G + 6.6])], 5)
    n = len(sp)
    prof = [2.1 * math.sin(math.pi * min(0.98, 0.12 + i / (n - 1) * 0.86)) ** 0.8 + 0.45 for i in range(n)]
    for i in range(n - 1):  # deep, laterally flattened body as ellipsoid slices
        c = (sp[i] + sp[i + 1]) / 2
        d = _n(sp[i + 1] - sp[i])
        side = _n(np.cross(d, np.array([0, 0, 1.0])))
        up = _n(np.cross(side, d))
        r = 0.5 * (prof[i] + prof[i + 1])
        f.add(Ellipsoid(c, (r * 0.72, np.linalg.norm(sp[i + 1] - sp[i]) * 0.7 + 0.3, r), np.column_stack([side, d, up])), k=0.6)
    for i in range(2, n - 4, 2):  # overlapping scale rows
        d = _n(sp[i + 1] - sp[i - 1])
        side = _n(np.cross(d, np.array([0, 0, 1.0])))
        up = _n(np.cross(side, d))
        r = prof[i]
        for k_ in range(-2, 3):
            ang = k_ * 0.45
            for sx in (-1, 1):
                p = sp[i] + side * sx * r * 0.72 * math.cos(ang) * 0.98 + up * r * math.sin(ang) * 0.98
                nrm = _n(side * sx * math.cos(ang) + up * math.sin(ang))
                tng = _n(np.cross(nrm, d))
                f.add(Ellipsoid(p - d * 0.1 + nrm * 0.05, (0.55, 0.45, 0.2), np.column_stack([d, tng, nrm])), k=0.1)
    for sx in (-1, 1):  # lateral line
        f.sub(Tube([sp[i] + _n(np.cross(_n(sp[min(i + 1, n - 1)] - sp[max(i - 1, 0)]), np.array([0, 0, 1.0]))) * sx * prof[i] * 0.72 for i in range(2, n - 3)],
                   [0.1] * (n - 5)), k=0.03)
    # fins
    def fin(root, d, up, L, W, rays=5):
        f.add(_FlatEllipse(root + d * L * 0.5, d, up, _n(np.cross(d, up)), L * 0.5, W * 0.6, 0.4), k=0.15)
        for j in range(rays if L > 2.4 else 0):
            a = (j - (rays - 1) / 2) / rays
            f.add(Cone(root, root + d * L * 0.95 + up * a * W * 1.4, 0.28, 0.26), k=0.04)
    mid = sp[n // 2]
    fin(mid + np.array([0, 0, prof[n // 2] * 0.95]), _n(np.array([0, 0.6, 1.0])), _n(np.array([0, 1.0, -0.4])), 2.8, 1.4, 6)  # dorsal
    for sx in (-1, 1):
        fin(sp[4] + np.array([sx * 1.2, 0, -0.9]), _n(np.array([sx * 1.0, 0.5, -0.6])), np.array([0, 1.0, 0]), 2.0, 0.8)  # pectoral
    fin(sp[n - 6] + np.array([0, 0, -prof[n - 6] * 0.9]), _n(np.array([0, 0.6, -1.0])), np.array([0, 1.0, 0]), 1.5, 0.6)  # anal
    tail_root = sp[-1]
    td = _n(sp[-1] - sp[-3])
    for s in (-1, 1):  # forked tail fin raised
        fin(tail_root, _n(td + np.array([0, 0, 0.8 * s]) + np.array([0, 0, 0.3])), np.array([1.0, 0, 0]), 3.2, 1.2, 5)
    # ---- the human face on the front of the head
    hc = sp[0] + np.array([0, -0.3, 0.1])
    f.add(Ellipsoid(hc, (1.6, 1.4, 1.75)), k=0.5)
    fy = hc[1] - 1.35
    f.add(Ellipsoid(np.array([hc[0], fy + 0.3, hc[2] + 0.75]), (1.1, 0.3, 0.3)), k=0.15)  # brow
    for sx in (-1, 1):
        e = np.array([hc[0] + sx * 0.55, fy + 0.25, hc[2] + 0.35])
        f.sub(Ellipsoid(e, (0.36, 0.25, 0.24)), k=0.05)
        f.add(Sphere(e + np.array([0, 0.12, 0]), 0.24), k=0.02)  # human eye
        f.add(Ellipsoid(e + np.array([0, -0.02, 0.24]), (0.4, 0.2, 0.14)), k=0.04)  # lid
        f.add(_FlatEllipse(hc + np.array([sx * 1.45, 0.4, -0.1]), np.array([0, 1.0, 0]), np.array([0, 0, 1.0]), np.array([sx * 1.0, 0, 0]), 0.6, 0.9, 0.3), k=0.1)  # gill-flap ear
        f.add(Tube(spline([hc + np.array([sx * 0.6, -1.2, -0.75]), hc + np.array([sx * 1.2, -1.4, -1.3]), hc + np.array([sx * 1.4, -1.0, -1.9])], 2), [0.32, 0.3, 0.3, 0.3, 0.3]), k=0.06)  # barbel
    f.add(Cone(np.array([0, fy + 0.2, hc[2] + 0.2]), np.array([0, fy - 0.15, hc[2] - 0.25]), 0.16, 0.24), k=0.08)  # nose
    mc = np.array([0, fy + 0.25, hc[2] - 0.75])
    mouth = [mc + np.array([x, 0.05 * abs(x), 0.15 * (x / 0.9) ** 2]) for x in (-0.9, -0.45, 0.0, 0.45, 0.9)]
    f.sub(Tube(mouth, [0.14, 0.22, 0.24, 0.22, 0.14]), k=0.03)  # wide mouth
    for x in (-0.45, -0.15, 0.15, 0.45):
        f.add(Box(mc + np.array([x, 0.12, 0.06]), np.array([0.14, 0.26, 0.28]), 0.05), k=0.03)  # a row of teeth
    for j in range(5):  # a few strands of hair on the crown
        p0 = hc + np.array([-0.6 + 0.3 * j, 0.3, 1.6])
        f.add(Tube(spline([p0, p0 + np.array([0.1, 0.9, 0.2]), p0 + np.array([0.2, 1.8, -0.4])], 2), [rf(0.2)] * 5), k=0.05)
    HEAD_TOP = float(max(p[2] for p in sp) + 3.2 - H)
    # ---- the net draped over it, with cork floats
    rope = [np.array([-6.0 + 1.0 * math.cos(t), -1.0 + 1.0 * math.sin(t), G + 0.35 + 0.12 * t]) for t in np.linspace(0, 4 * math.pi, 40)]
    f.add(Tube(rope, [0.36] * 40), k=0.08)  # coiled net rope on the rocks
    for (x, y) in ((-6.8, -2.5), (6.2, 3.4), (-5.4, -6.0), (3.6, 7.6)):
        f.add(Ellipsoid(np.array([x, y, G + 0.5]), (0.7, 0.5, 0.45)), k=0.15)  # cork floats
    # ---- fishing basket
    bk = np.array([6.6, -4.8, G + 1.2])
    f.add(Cone(bk - np.array([0, 0, 1.2]), bk + np.array([0, 0, 0.8]), 1.3, 1.0), k=0.15)
    f.add(Torus(bk + np.array([0, 0, 0.85]), (0, 0, 1.0), 0.9, 0.2), k=0.05)
    for z in (-0.6, 0.0, 0.5):
        f.sub(Torus(bk + np.array([0, 0, z]), (0, 0, 1.0), 1.25 - 0.12 * z, 0.12), k=0.03)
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
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the raised tail fin above the base top."""
    return HEAD_TOP

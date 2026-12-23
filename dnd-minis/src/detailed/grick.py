"""Grick, Medium, 25 mm base: a rubbery, segmented cave worm coiled round a rock, its front reared up
and its head parted into four barbed tentacles spread wide around a hooked beak, ready to snatch.

Body: one long tube along a spline, tapering from a thick reared neck to a thin tail, with raised
segment bands, and a ridge of small dorsal knobs. It coils once round a boulder and rears. Head: a
blunt head capsule, four tentacles splaying out from the rim (each tapering and curling at the tip, with
a row of hooked barbs on the inner face), and in the middle a parrot-like hooked beak, upper and lower
mandibles parted.

Base (rocky): a boulder for the coil, a scatter of gnawed bones and cave pebbles.

Engraved HP 27 (SRD 5.1 Grick).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Sphere, field_from_ops
from detailed.canine import _n
from detailed.folk import Torus
from detailed.magma_mephit import crust_fn
from detailed.parts import bone_ops
from detailed.undead import Tube, spline

META = {"name": "Grick", "diam": 25.0, "size": "M", "height": 18.0, "color": (110, 112, 96)}
TAGS = {"category": "monster", "race": "grick", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["tentacles", "beak"], "gear": [], "armor": "none",
        "features": ["worm body", "tentacles", "beak", "segments"], "pose": "coiled round a rock, reared to strike"}
HEAD_TOP = None


def build(seed=2711):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.08)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    rock = crust_fn(seed, amp=0.2, crack=0.08, cell=1.4)
    rc = np.array([2.0, 3.0, H + 1.8])
    ground_ops = [("add", Displace(Ellipsoid(rc, (4.2, 3.6, 2.8)), rock, 0.3), 0.0)]
    # ---- the body: tail tip by the rock, a coil round it, rearing up at the front
    ctrl = [np.array([7.8, 0.0, H + 0.6]), np.array([6.6, 6.4, H + 1.0]), np.array([1.0, 8.2, H + 1.4]),
            np.array([-4.0, 4.6, H + 1.4]), np.array([-3.8, -1.6, H + 1.4]), np.array([0.8, -4.0, H + 1.8]),
            np.array([3.0, -2.6, H + 5.6]), np.array([1.2, -2.8, H + 10.0]), np.array([-0.4, -4.2, H + 13.2])]
    Q = spline(ctrl, 8)
    n = len(Q)
    rr = [0.55 + 1.65 * (i / (n - 1)) ** 0.6 for i in range(n)]
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.0), h)
    f.add(Displace(Tube(Q, rr), lambda X, Y, Z: 0.04 * rock(X, Y, Z), 0.05), k=0.0)
    # segment bands and dorsal knobs
    for i in range(3, n - 2, 3):
        d = _n(Q[i + 1] - Q[i - 1])
        f.add(Torus(Q[i], d, rr[i] * 0.98, rf(max(0.22, 0.12 * rr[i]))), k=0.08)
        up = _n(np.array([0, 0, 1.0]) - d * d[2])
        f.add(Sphere(Q[i] + up * rr[i] * 0.95, rf(0.3 + 0.12 * rr[i])), k=0.08)
    # ---- head: capsule, four tentacles splaying from the rim, a hooked beak
    hd = _n(Q[-1] - Q[-4])
    hc = Q[-1] + hd * 0.6
    f.add(Ellipsoid(hc, (2.3, 2.3, 2.3)), k=0.5)
    sd = _n(np.cross(hd, (0, 0, 1.0)))
    up = np.cross(sd, hd)
    rim = hc + hd * 1.6
    for j in range(4):
        a = math.pi / 4 + j * math.pi / 2
        out = sd * math.cos(a) + up * math.sin(a)
        c = [rim + out * 1.4, rim + out * 3.2 + hd * 1.4, rim + out * 5.0 + hd * 1.6, rim + out * 5.8 + hd * 0.4,
             rim + out * 5.2 - hd * 0.4]
        T = spline(c, 5)
        tr = [max(0.95 * (1 - k / (len(T) - 1)) ** 0.8, rf(0.22)) for k in range(len(T))]
        f.add(Tube(T, tr), k=0.3)
        for k in range(2, len(T) - 4, 3):  # barbs on the inner face
            dd = _n(T[k + 1] - T[k - 1])
            inner = _n(-out - dd * (-out @ dd))
            f.add(Cone(T[k] + inner * tr[k] * 0.7, T[k] + inner * (tr[k] + 0.5) + dd * 0.15, rf(0.26), rf(0.18)), k=0.03)
    # beak: upper and lower hooked mandibles, parted
    bc = rim + hd * 0.2
    for sg, ln in ((1, 1.0), (-1, 0.8)):
        b0 = bc + up * sg * 0.45
        b1 = bc + hd * 1.4 * ln + up * sg * 0.35
        b2 = bc + hd * 1.8 * ln - up * sg * 0.25
        f.add(Tube([b0, b1, b2], [0.75, 0.48, rf(0.22)]), k=0.15)
    f.sub(Ellipsoid(bc + hd * 0.4, (0.55, 0.55, 0.55)), k=0.1)  # gape
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    HEAD_TOP = float(hc[2] + 2.3 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- boulder, bones, pebbles
    ground_ops += bone_ops(np.array([-8.4, -3.0, H + 0.35]), np.array([-5.6, -6.8, H + 0.35]), r=0.42, knob=0.7)
    ground_ops += bone_ops(np.array([5.6, -7.4, H + 0.35]), np.array([8.6, -4.6, H + 0.35]), r=0.38, knob=0.62)
    for c, r in (((-7.0, 6.6), 0.8), ((-2.0, 10.0), 0.6), ((9.6, 3.4), 0.7), ((-9.6, 1.4), 0.5)):
        ground_ops.append(("add", Displace(Ellipsoid((c[0], c[1], H + 0.15), (r * 1.2, r, r * 0.7)), rock, 0.1), 0.15))
    ground = field_from_ops(ground_ops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head capsule above the base top (tentacles excluded)."""
    return HEAD_TOP

"""Bake-kujira, Large, 50 mm base: the ghost whale of Japanese folklore, the bleached skeleton of a great
whale that swims up near the shore on rainy nights, trailing eerie birds and fish, and brings plague and
fire to the villages that see it. It breaches out of the sea in a great arc of bone, its huge jaws
gaping, its ribcage open to the sky and its flipper bones spread.

Built from bone primitives (`parts.bone_ops`, knobbed vertebrae as in the Gashadokuro):
- Skull: a huge, long whale skull with a broad, flat rostrum, the twin lower jawbones dropped open, and
  eye sockets under the cranial crest.
- Spine: an arching column of big knobbed vertebrae with dorsal processes, rising from the water and
  curving back down into it.
- Ribs: twelve pairs of long curved ribs hanging from the forward spine.
- Flippers: the finger-bones of both flippers spread like hands.
- Sea: a solid swell slab to the waterline with foam rings and splash spurs where the bones break the
  surface (as for the Umibozu).

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.parts import bone_ops
from detailed.undead import Tube, spline

META = {"name": "Bake-kujira", "diam": 50.0, "size": "L", "height": 26.0, "color": (214, 208, 190)}
TAGS = {"category": "monster", "race": "bake-kujira", "creature_type": "undead", "role": "omen",
        "weapons": ["bite", "slam"], "gear": [], "armor": "none",
        "features": ["whale skeleton", "ribcage", "gaping jaws", "sea"],
        "pose": "breaching from the sea"}
HEAD_TOP = None


def build(seed=1838):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.11)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    W = H + 3.0
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 30.0), h)
    ops = []
    # spine: arching from the water behind up and over, the skull at the front end
    sp = spline([np.array(p, float) for p in ((0, 18.0, W - 1.0), (0, 13.0, W + 9.0), (0, 5.0, W + 17.0), (0, -4.0, W + 18.0), (0, -10.0, W + 14.0))], 8)
    n = len(sp)
    for i, q in enumerate(sp):
        r = 1.5 - 0.6 * abs(i / (n - 1) - 0.6)
        ops.append(("add", Ellipsoid(q, (r, r * 0.9, r * 0.9)), 0.2))  # vertebral bodies
        if i % 2 == 0 and i < n - 2:
            tg = _n(sp[min(i + 1, n - 1)] - sp[max(i - 1, 0)])
            up = _n(np.cross(tg, (1.0, 0, 0)))
            if up[2] < 0:
                up = -up
            ops.append(("add", Cone(q, q + up * 2.2 - tg * 0.6, 0.6, rf(0.35)), 0.1))  # dorsal processes
    ops.append(("add", Tube(sp, [0.9] * n), 0.3))
    # ribs from the forward spine, hanging down and around
    for j in range(12):
        q = sp[int(n * (0.4 + 0.035 * j))]
        L = 8.0 - 0.25 * abs(j - 4)
        for sx in (-1, 1):
            pts = [q + np.array([sx * 1.0, 0, -0.4]), q + np.array([sx * L * 0.5, 0.6, -L * 0.2]),
                   q + np.array([sx * L * 0.62, 1.2, -L * 0.62]), q + np.array([sx * L * 0.34, 1.6, -L * 0.92])]
            ops.append(("add", Tube(pts, [0.55, 0.48, 0.42, 0.36]), 0.1))
    # skull: broad flat rostrum and dropped twin jawbones
    sc = sp[-1] + np.array([0, -2.6, -0.6])
    fwd = _n(np.array([0, -1.0, -0.35]))
    ops.append(("add", Ellipsoid(sc, (3.4, 3.0, 2.2)), 0.6))  # cranium
    ops.append(("add", Cone(sc + fwd * 1.6, sc + fwd * 9.0 + np.array([0, 0, -0.4]), 2.4, 0.9), 0.5))  # rostrum
    ops.append(("add", Ellipsoid(sc + fwd * 5.0, (2.4, 4.2, 0.6), rot_matrix(-20, 0, 0)), 0.4))  # flat rostrum plate
    ops.append(("add", Ellipsoid(sc + np.array([0, 1.0, 1.8]), (1.6, 1.8, 0.8)), 0.3))  # cranial crest
    jaw_d = _n(np.array([0, -1.0, -1.2]))
    for sx in (-1, 1):
        j0 = sc + np.array([sx * 2.6, 0.4, -1.2])
        j1 = j0 + jaw_d * 4.5 + np.array([-sx * 0.4, 0, 0])
        j2 = j1 + _n(np.array([-sx * 0.25, -1.0, -0.3])) * 4.0
        ops.append(("add", Tube([j0, j1, j2], [0.9, 0.75, 0.6]), 0.2))  # jawbones dropped open
    # flippers: finger-bones spread
    fq = sp[int(n * 0.55)]
    for sx in (-1, 1):
        sh = fq + np.array([sx * 4.0, -0.6, -3.0])
        el = sh + np.array([sx * 3.0, -1.6, -1.6])
        ops += bone_ops(sh, el, r=0.7, knob=1.1)
        for k in range(4):
            a = math.radians(-30 + 20 * k)
            d = _n(np.array([sx * math.cos(a), -math.sin(a) - 0.4, -0.4]))
            p = el
            for seg in range(3):
                q2 = p + d * (1.6 - 0.3 * seg)
                ops.append(("add", Cone(p, q2, 0.42 - 0.06 * seg, 0.38 - 0.06 * seg), 0.06))
                ops.append(("add", Sphere(q2, 0.45 - 0.06 * seg), 0.06))
                p = q2
    f.apply_ops(ops)
    # eye sockets
    for sx in (-1, 1):
        f.sub(Sphere(sc + np.array([sx * 2.8, -0.6, 0.6]), 1.0), k=0.2)
    # ---- sea slab, foam, spurs
    wn = Noise3(2.4, seed + 3)
    wave = lambda X, Y, Z: -0.5 * np.sin(X * 0.4 + Y * 0.2) - 0.35 * wn(X, Y, Z)  # noqa: E731
    f.add(Displace(Box(np.array([0, 0, (H - 0.6 + W) / 2]), np.array([R_top, R_top, (W - H + 0.6) / 2]), 0.3), wave, 0.9), k=0.6)
    fn = Noise3(0.6, seed + 6)
    for c, r in ((np.array([0.0, 17.0, W + 0.2]), 3.2),):
        f.add(Displace(Torus(c, (0, 0, 1.0), r, 0.6), lambda X, Y, Z: 0.2 * fn(X, Y, Z), 0.25), k=0.4)
        for j in range(9):
            a = 2 * math.pi * j / 9 + rng.uniform(0, 0.4)
            b = c + np.array([math.cos(a) * r, math.sin(a) * r, -0.2])
            if np.hypot(b[0], b[1]) > R_top - 1.8:
                continue
            f.add(Cone(b, b + np.array([math.cos(a) * 1.0, math.sin(a) * 1.0, rng.uniform(1.2, 2.6)]), 0.5, rf(0.3)), k=0.2)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(max(q[2] for q in sp) + 1.5 - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the spine arch above the base top."""
    return HEAD_TOP

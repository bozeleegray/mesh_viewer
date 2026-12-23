"""Ochre Jelly, Large, 50 mm base: a broad, low amoeboid mass of yellow-brown jelly flowing down a flight
of worn dungeon stairs, pulling itself apart into two lobes as it divides. Pseudopods grope over the
step edges, and thick drips hang down the risers. A half-dissolved skeletal arm and a rusted shield
are being drawn into it, and a lantern lies tipped over on the landing.

Body: two overlapping low lobes of noise-displaced ellipsoids, one on the upper landing and one sliding
onto the lower steps, joined by a necking bridge of jelly. Three pseudopods reach out with swollen tips.
Drips: teardrop chains hanging from the step edges. Surface: rounded blisters and burst craters with
rolled rims. Victims: bones of an arm and hand (`parts.bone_ops`) and a round shield half sunk in the mass.

Base (flagstone): three broad, worn stone steps down to a flagstone landing, with a tipped lantern.

Engraved HP 45 (SRD 5.1 Ochre Jelly).

Conventions: millimetres, Z up, the stairs descend toward -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.parts import bone_ops

META = {"name": "Ochre Jelly", "diam": 50.0, "size": "L", "height": 14.0, "color": (196, 150, 70)}
TAGS = {"category": "monster", "race": "ochre jelly", "creature_type": "ooze", "role": "lurker",
        "weapons": ["pseudopod", "acid"], "gear": ["dissolved shield", "bones", "lantern"], "armor": "none",
        "features": ["amoeboid", "splitting", "pseudopods", "drips", "blisters"], "pose": "flowing down stairs, dividing"}
TOP = None
STEPS = [(14.0, 4.6), (4.0, 3.0), (-6.0, 1.5)]  # (y of the riser edge, top z) for each step, highest first


def build(seed=1721):
    global TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.12)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    n1 = Noise3(1.8, seed)
    wob = lambda X, Y, Z: 0.5 * n1(X, Y, Z)  # noqa: E731
    # ---- stairs: three broad steps down to the landing
    gops = []
    for i, (y, z) in enumerate(STEPS):
        y_back = 25.0
        gops.append(("add", Box(np.array([0.0, (y + y_back) / 2, H + z / 2 - 0.2]), np.array([24.0, (y_back - y) / 2, z / 2 + 0.2]), 0.4), 0.0))
    for j in range(3):  # worn hollows in the treads
        y, z = STEPS[j]
        gops.append(("sub", Ellipsoid((rng.uniform(-8, 8), y + 3.5, H + z + 0.4), (4.0, 2.4, 0.6)), 0.5))
    lc = np.array([12.0, -14.0, H + 1.6])  # tipped lantern on the landing
    gops.append(("add", Cone(lc - np.array([1.8, 0.4, 0]), lc + np.array([1.8, 0.4, 0]), 1.3, 1.1), 0.1))
    gops.append(("add", Torus(lc + np.array([2.0, 0.45, 0]), np.array([1.0, 0.2, 0]), 1.1, 0.35), 0.05))
    gops.append(("add", Torus(lc - np.array([2.2, 0.5, 0]) + np.array([0, 0, 0.6]), np.array([0, 1.0, 0]), 0.9, 0.3), 0.05))  # handle
    stairs = field_from_ops(gops, config.vox(0.12), pad=0.8)
    Xs, Ys, Zs = stairs.grid()
    stairs.d = np.maximum(stairs.d, (H - 0.6) - np.broadcast_to(Zs, stairs.d.shape)).astype(np.float32)
    stairs.d = np.maximum(stairs.d, np.sqrt(Xs ** 2 + Ys ** 2) - (R_top - 0.4)).astype(np.float32)
    # ---- jelly: an upper lobe on the top step, a lower lobe sliding onto the lower steps, a necking bridge
    ops = []
    up = np.array([-3.0, 13.0, H + 4.6])
    lo_ = np.array([4.0, -2.0, H + 1.5])
    ops.append(("add", Displace(Ellipsoid(up + np.array([0, 0, 2.2]), (9.0, 7.0, 3.4)), wob, 0.6), 0.0))
    ops.append(("add", Displace(Ellipsoid(lo_ + np.array([0, 0, 2.4]), (9.4, 8.0, 3.6)), wob, 0.6), 1.6))
    ops.append(("add", Displace(Ellipsoid(lo_ + np.array([0, -4.0, 1.0]), (7.0, 5.0, 2.0)), wob, 0.6), 1.6))  # spreading front
    br = (up + lo_) / 2 + np.array([0, 0, 2.2])
    ops.append(("add", Displace(Ellipsoid(br, (3.4, 5.0, 2.6)), wob, 0.6), 2.0))  # necking bridge
    for a, ln in ((-0.7, 9.0), (0.4, 8.0), (2.6, 7.0)):  # pseudopods
        base = lo_ + np.array([math.sin(a) * 6.0, -math.cos(a) * 6.0, 2.0])
        d = np.array([math.sin(a), -math.cos(a), -0.15])
        tip = base + d * ln
        tip[2] = max(tip[2], H + 1.6 if tip[1] < -6 else tip[2])
        ops.append(("add", Displace(Cone(base, tip, 2.0, 1.0), wob, 0.5), 1.0))
        ops.append(("add", Sphere(tip + d * 0.3, 1.5), 0.6))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 16.0), h)
    f.apply_ops(ops)
    # drips hanging from the step edges
    for (y, z) in STEPS[:2]:
        for x in np.linspace(-6, 10, 5) + rng.uniform(-1, 1, 5):
            o = np.array([x, y + 0.5, H + z + 0.4])
            if f.surface_point(o + np.array([0, 0, 3.0]), (0, 0, -1.0), t_max=4.0) is None:
                continue
            ln = rng.uniform(1.4, z - 1.0) if z > 2.5 else 0.8
            f.add(Cone(o, o - np.array([0, 0.4, ln]), 0.75, 0.55), k=0.3)
            f.add(Sphere(o - np.array([0, 0.4, ln + 0.2]), 0.8), k=0.2)
    # blisters and burst craters
    for _ in range(16):
        a = rng.uniform(0, 2 * math.pi)
        c = up if rng.uniform() < 0.4 else lo_
        o = c + np.array([math.cos(a) * rng.uniform(0, 6), math.sin(a) * rng.uniform(0, 5), 10.0])
        tp = f.surface_point(o, (0, 0, -1.0), t_max=12.0)
        if tp is None:
            continue
        if rng.uniform() < 0.6:
            f.add(Sphere(tp, rng.uniform(0.8, 1.3)), k=0.3)
        else:
            f.add(Torus(tp, (0, 0, 1.0), 0.9, 0.45), k=0.2)
            f.sub(Sphere(tp + np.array([0, 0, 0.3]), 0.7), k=0.1)
    # victims: a skeletal arm reaching out of the lower lobe, a round shield half sunk in the upper lobe
    bops = []
    sh = lo_ + np.array([-5.0, -3.0, 2.4])
    el = sh + np.array([-3.2, -2.0, 1.2])
    wr = el + np.array([-2.6, -1.6, -0.6])
    bops += bone_ops(sh, el, r=0.55, knob=0.9)
    bops += bone_ops(el, wr, r=0.45, knob=0.8)
    for k_ in range(4):
        a0 = wr + np.array([-0.3 * k_ + 0.4, -0.6, 0])
        bops += bone_ops(a0, a0 + np.array([-0.6, -1.4, -0.5]), r=0.36, knob=0.5)
    for op, q, k in bops:
        f.apply(q, op, k)
    sc = up + np.array([5.0, -1.0, 3.6])
    f.add(Ellipsoid(sc, (3.4, 3.4, 0.6), rot_matrix(30, -20, 0)), k=0.3)
    f.add(Sphere(sc + rot_matrix(30, -20, 0) @ np.array([0, 0, 0.6]), 0.9), k=0.15)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.4)).astype(np.float32)
    tp = f.surface_point(lo_ + np.array([0, 0, 12.0]), (0, 0, -1.0), t_max=14.0)
    TOP = float(tp[2] - H) if tp is not None else float(lo_[2] + 6.0 - H)
    m = f.to_manifold() + stairs.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        m = max(parts, key=lambda q: q.volume())
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the jelly above the base top."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)

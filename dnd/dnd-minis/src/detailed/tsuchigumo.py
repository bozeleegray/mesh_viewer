"""Tsuchigumo, Large, 50 mm base: the giant earth-spider yokai of Japanese legend that lairs in mountain
caves. It has a huge spider's body and long striped legs, and the snarling face of an oni on the front of
its cephalothorax. It rears its front legs to strike above a cave floor strung with webs, with a
cocooned victim and a fallen samurai's helmet nearby.

Body and legs from the Phase Spider (`phase_spider.py`: a cephalothorax, a long ridged abdomen and eight
legs posed by forward kinematics as tapering podomere tubes with swollen knees and spines, the front pair
raised). The rift is removed and the legs carry tiger-stripe bands. Head: the spider's eye cluster and
fangs are replaced with an oni's face. It has a heavy brow over two big glaring eyes, a broad flat nose,
a wide snarling mouth with upward tusks, two curved horns, and a wild shaggy mane round the face. It
keeps short chelicerae and fangs below the jaw.

Base (rocky): cave floor rocks with web strands, the cocooned victim, and a fallen kabuto helmet with
its crest.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Displace, Noise3, Box, Cone, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.bone_devil import _frame_z
from detailed.canine import _n
from detailed.folk import Torus
from detailed.giant_spider import _limb_points
from detailed.parts import bezier_tube_ops
from detailed.undead import Tube

META = {"name": "Tsuchigumo", "diam": 50.0, "size": "L", "height": 22.0, "color": (96, 78, 60)}
TAGS = {"category": "monster", "race": "tsuchigumo", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bite", "legs", "tusks"], "gear": ["kabuto"], "armor": "none",
        "features": ["spider body", "oni face", "horns", "tusks", "mane", "striped legs", "webs"],
        "pose": "rearing, front legs raised"}
TOP = None


def build(seed=1032):
    global TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.13)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    rh = config.r_haft
    ceph = np.array([0.0, -2.0, Z(10.0)])
    abd = np.array([0.0, 8.5, Z(12.0)])
    rift_c = np.array([0.0, 7.0, Z(13.0)])
    ops = [("add", Ellipsoid(ceph, (4.0, 4.8, 2.6)), 0.0),
           ("add", Cone(ceph + np.array([0, 3.6, 0.3]), abd - np.array([0, 4.6, 0.4]), 1.4, 1.6), 0.6),
           ("add", Ellipsoid(abd, (4.6, 7.2, 4.2), rot_matrix(-10, 0, 0)), 0.8)]
    # ---- legs
    hips = ((-3.0, -58.0, -6.0, 0.95), (-1.0, -25.0, -3.0, 0.9), (1.0, 18.0, 3.0, 0.88), (3.0, 52.0, 4.0, 1.0))
    lens0 = [1.2, 0.8, 8.0, 2.6, 6.6, 7.0, 2.8]
    elevs = [-10.0, 24.0, 54.0, 6.0, -30.0]
    ground = H + 0.45
    for s in (-1, 1):
        for i, (hy, yaw, ystep, sc) in enumerate(hips):
            hip = ceph + np.array([s * 3.2, hy, -0.9])
            if i == 0:  # front legs raised to strike
                pts = _limb_points(hip, s, -70.0, -8.0, [1.2, 0.8, 7.0, 2.4, 6.0, 4.0], [-10.0, 40.0, 70.0, 30.0, -10.0, -40.0], None)
            else:
                k = sc
                while True:
                    lens = [L * k for L in lens0]
                    lens[0], lens[1] = lens0[0], lens0[1]
                    pts = _limb_points(hip, s, yaw, ystep, lens, elevs, ground)
                    if max(np.hypot(*p[:2]) for p in pts) <= R_top - 1.6:
                        break
                    k *= 0.97
            rj = [1.25, 1.1, 1.0, 1.05, 0.9, 0.72, 0.56, rh(0.45)]
            for j in range(len(pts) - 1):
                ops.append(("add", Cone(pts[j], pts[j + 1], rj[j], rj[j + 1]), 0.25 if j < 2 else 0.12))
            ops.append(("add", Sphere(pts[3], 1.2), 0.2))
            for jj in (2, 4, 5):  # tiger-stripe bands
                for t in (0.3, 0.65):
                    q = pts[jj] + (pts[jj + 1] - pts[jj]) * t
                    ops.append(("add", Torus(q, _n(pts[jj + 1] - pts[jj]), rj[jj] * 0.95, rf(0.22)), 0.05))
            ops.append(("add", Ellipsoid(hip, (1.2, 1.2, 1.0)), 0.45))
            for j, t in ((4, 0.4), (4, 0.75), (5, 0.5)):
                q = pts[j] + (pts[j + 1] - pts[j]) * t
                d = _n(np.cross(pts[j + 1] - pts[j], (0, 0, 1)) * -s + np.array([0, 0, -0.4]))
                ops.append(("add", Cone(q, q + d * 1.0 + _n(pts[j + 1] - pts[j]) * 0.4, 0.38, rf(0.28)), 0.06))
    # ---- head: eye cluster, chelicerae, fangs, pedipalps
    fr = ceph + np.array([0, -4.4, 0.2])
    for sx in (-1, 1):
        cc = fr + np.array([sx * 1.0, -0.6, -1.4])
        ops += [("add", Ellipsoid(cc, (1.0, 1.1, 1.6), rot_matrix(-20, 0, 0)), 0.3)]
        f0 = cc + np.array([sx * 0.2, -0.6, -1.4])
        ops += bezier_tube_ops(f0, f0 + np.array([0, -0.9, -0.9]), f0 + np.array([-sx * 0.7, -0.3, -1.6]), 0.55, rh(0.32), n=8, k=0.05)
        p0 = fr + np.array([sx * 1.8, -0.4, -0.8])
        ops += bezier_tube_ops(p0, p0 + np.array([sx * 0.6, -2.0, 0.6]), p0 + np.array([sx * 0.4, -3.4, -0.6]), 0.6, 0.45, n=8, k=0.1)  # pedipalps
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(34.0)), h)
    f.apply_ops(ops)
    # ---- oni face on the front of the cephalothorax
    fc = ceph + np.array([0, -4.2, 0.8])
    f.add(Ellipsoid(fc, (2.8, 1.6, 2.4)), k=0.6)  # face mass
    f.add(Ellipsoid(fc + np.array([0, -1.3, 1.2]), (2.4, 0.7, 0.55)), k=0.3)  # heavy brow
    f.add(Ellipsoid(fc + np.array([0, -1.7, 0.0]), (0.9, 0.7, 0.8)), k=0.3)  # broad flat nose
    for sx in (-1, 1):
        f.add(Ellipsoid(fc + np.array([sx * 0.4, -2.3, -0.2]), (0.35, 0.25, 0.25)), k=0.05)  # nostril wings
        f.sub(Sphere(fc + np.array([sx * 1.15, -1.55, 0.65]), 0.65), k=0.08)
        f.add(Sphere(fc + np.array([sx * 1.15, -1.45, 0.65]), 0.55), k=0.03)  # big glaring eyes
        h0 = fc + np.array([sx * 1.6, -0.4, 1.8])
        f.add(Tube([h0, h0 + np.array([sx * 1.4, 0.4, 1.6]), h0 + np.array([sx * 1.8, 1.4, 3.2]), h0 + np.array([sx * 1.4, 2.4, 3.8])],
                   [0.7, 0.55, 0.4, rf(0.26)]), k=0.15)  # curved horns
        f.add(Cone(fc + np.array([sx * 1.1, -1.6, -1.4]), fc + np.array([sx * 1.2, -1.8, -0.4]), 0.36, rf(0.2)), k=0.04)  # upward tusks
    f.sub(Ellipsoid(fc + np.array([0, -1.6, -1.4]), (1.6, 0.6, 0.4)), k=0.06)  # snarling mouth
    for j in range(6):
        x = -1.0 + 0.4 * j
        f.add(Cone(fc + np.array([x, -1.8, -1.05]), fc + np.array([x, -1.8, -1.4]), rf(0.2), rf(0.16)), k=0.02)  # teeth
    mn = Noise3(0.4, seed + 6)
    for j in range(16):  # wild mane round the face
        a = math.pi * (-0.1 + 1.2 * j / 15)
        d = np.array([math.cos(a), 0.4, math.sin(a)])
        q = fc + np.array([math.cos(a) * 2.6, 0.6, math.sin(a) * 2.2])
        f.add(Displace(Cone(q, q + d * 2.2 + np.array([0, 1.4, -0.6]), 0.6, rf(0.3)), lambda X, Y, Z: 0.1 * mn(X, Y, Z), 0.12), k=0.2)
    for j in range(5):  # ridges across the abdomen
        y = 4.0 + 2.2 * j
        f.add(Ellipsoid(abd + np.array([0, y - 8.5, 3.4 - 0.12 * (j - 2) ** 2]), (2.4 - 0.2 * abs(j - 2), 0.45, 0.6)), k=0.2)
    X, Y, Zg = f.grid()
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    tp = f.surface_point(ceph, (0, 0, 1), t_max=6.0)
    TOP = float(tp[2] - H) if tp is not None else float(ceph[2] + 2.6 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- cavern floor: rocks, webs, a cocoon
    gops = []
    rocks = [np.array([-16.0, -12.0, Z(0.5)]), np.array([17.0, -9.0, Z(0.5)]), np.array([-16.0, 13.0, Z(0.5)])]
    for c in rocks:
        gops.append(("add", Ellipsoid(c, (2.6, 2.2, 2.4)), 0.3))
    for a, b in ((0, 1), (2, 0)):
        p0, p1 = rocks[a] + np.array([0, 0, 1.8]), rocks[b] + np.array([0, 0, 1.8])
        gops += bezier_tube_ops(p0, (p0 + p1) / 2 + np.array([0, 0, -1.6]), p1, rf(0.45), rf(0.45), n=12, k=0.05)
    cc = np.array([15.0, 8.0, Z(1.2)])
    gops.append(("add", Ellipsoid(cc, (2.0, 4.0, 1.6), rot_matrix(0, 0, -30)), 0.2))
    for j in range(7):
        q = cc + rot_matrix(0, 0, -30) @ np.array([0, -3.2 + 1.05 * j, 0])
        gops.append(("add", Torus(q, rot_matrix(0, 0, -30) @ np.array([0, 1.0, 0]), 1.6 - 0.25 * abs(j - 3) ** 1.2 * 0.6, 0.3), 0.05))
    kb = np.array([-6.0, -17.0, Z(1.2)])
    gops.append(("add", Ellipsoid(kb, (2.2, 2.2, 1.6)), 0.0))  # kabuto bowl
    gops.append(("add", Torus(kb + np.array([0, 0, -0.9]), (0.2, 0, 1.0), 2.4, 0.35), 0.1))  # neck guard rim
    gops.append(("add", Torus(kb + np.array([0, 0, -1.2]), (0.2, 0, 1.0), 2.7, 0.32), 0.05))  # lower lame
    for sx in (-1, 1):
        gops.append(("add", Tube([kb + np.array([sx * 0.4, -1.6, 0.8]), kb + np.array([sx * 1.2, -2.2, 2.0]), kb + np.array([sx * 1.6, -2.0, 3.0])], [0.3, 0.26, 0.24]), 0.05))  # kuwagata crest
    gf = field_from_ops(gops, config.vox(0.12), pad=0.8)
    Xg, Yg, Zg = gf.grid()
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(Zg, gf.d.shape)).astype(np.float32)
    gf.d = np.maximum(gf.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + gf.to_manifold() + m_fig


def measure_height(m):
    """Top of the cephalothorax above the base top (legs and rift excluded)."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)

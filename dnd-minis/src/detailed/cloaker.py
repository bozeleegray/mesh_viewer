"""Cloaker, Large, 50 mm base: a lurker of the deep caves in the shape of a great dark cloak, swooping low
over a cavern floor, its front edge tilted up to show the toothed maw and red eyes on its underside, the long
whip tail lashing down to the rock.

Body: a thick central body ridge with a mantle each side built as a draped surface (`membrane.Slab` triangles
over a parametric drape): arching up off the body, the outer edge drooping, folds running out to a ragged hem
with a rolled bead, the leading edge rolling under; irregular fin rays ridge it, the front ones ending in ivory
claws. Collar: two big eyes in petalled settings joined by a chain, like cloak clasps, and a row of button
eyes. Underside: a mouth slit lined with teeth and two big eyes. Tail: long, whiplike and segmented, curving
down to the floor and coiling there, which carries the figure; a fan of flukes at its root.

Base (rocky): cave floor with stalagmites, a fallen adventurer's lantern and a still pool ringed with rocks.

Engraved HP 78 (SRD 5.1 Cloaker).

Conventions: millimetres, Z up, the cloaker faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.membrane import Slab, membrane_ops, polyline
from detailkit.sdf import Noise3

META = {"name": "Cloaker", "diam": 50.0, "size": "L", "height": 34.0, "color": (58, 56, 64)}
TAGS = {"category": "monster", "race": "cloaker", "creature_type": "aberration", "role": "ambusher",
        "weapons": ["bite", "tail"], "gear": ["lantern"], "armor": "none",
        "features": ["cloak body", "whip tail", "eyes", "claws", "fins"], "pose": "swooping low"}
HEAD_TOP = None


def _cubic(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


def build(seed=7878):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.14)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    T = config.fdm_pick(1.0, 1.1)
    c0 = np.array([0.0, -1.0, Z(19.0)])  # centre of the body ridge
    Rb = rot_matrix(-14, 0, 0)  # the front edge tilted up, showing the maw underneath
    P = lambda q: c0 + Rb @ np.asarray(q, float)  # noqa: E731
    ops = [("add", Ellipsoid(P((0, 0, 0)), (3.2, 9.0, 1.9), Rb), 0.0),  # the central body ridge
           ("add", Ellipsoid(P((0, -7.0, -0.6)), (4.2, 2.8, 1.8), Rb), 0.8)]  # the head end, folded down
    # ---- mantle: a draped, billowing cloak surface each side: arching up off the body, its outer edge drooping,
    # undulating in folds towards a ragged hem, the leading edge rolling under; irregular fin rays ridging it
    nh = Noise3(0.25, seed + 3)
    rays = []
    hem = {}
    for sx in (-1, 1):
        def Q(u, v, sx=sx):
            L = 14.0 * math.sin(math.pi * (0.12 + 0.72 * v)) ** 0.8 + 3.5
            x = sx * (2.3 + L * u)
            y = -7.2 + 15.5 * v + 3.0 * u * (v - 0.25)
            z = 2.4 * math.sin(math.pi * min(u * 1.15, 1.0)) * (1.0 - 0.25 * v) - 3.2 * u * u
            z += 1.1 * math.sin(3.2 * math.pi * v + 1.8 * u + sx) * u  # folds running out to the hem
            if v < 0.16:  # the leading edge rolling under
                w = (1.0 - v / 0.16) ** 2
                z -= 2.4 * w * u
                y -= 0.8 * w * u
            return P((x, y, z))
        nu, nv = 13, 34
        vs = np.linspace(0, 1, nv + 1)
        umax = [0.84 + 0.12 * abs(math.sin(5.5 * math.pi * v + sx)) + 0.06 * nh.__call__(np.array([v * 9.0]), np.array([sx * 3.0]), np.array([0.0]))[0]
                for v in vs]  # a ragged hem: torn lobes of uneven depth
        G = np.array([[Q(umax[j] * i / nu, vs[j]) for j in range(nv + 1)] for i in range(nu + 1)])
        for i in range(nu):
            for j in range(nv):
                ops.append(("add", Slab(G[i, j], G[i + 1, j], G[i + 1, j + 1], T), 0.05))
                ops.append(("add", Slab(G[i, j], G[i + 1, j + 1], G[i, j + 1], T), 0.05))
        hem[sx] = [G[nu, j] for j in range(nv + 1)]
        for a_, b_ in zip(hem[sx][:-1], hem[sx][1:]):  # a rolled hem bead along the edge
            ops.append(("add", Cone(a_, b_, rf(0.55)), 0.1))
        for v0 in (0.06, 0.21, 0.33, 0.47, 0.62, 0.78, 0.93):  # irregular fin rays ridging the mantle
            v_ = float(np.clip(v0 + rng.uniform(-0.035, 0.035), 0, 1))
            j = int(round(v_ * nv))
            pts = [Q(umax[j] * t, vs[j]) for t in np.linspace(0.0, 1.0, 9)]
            r0 = rf(rng.uniform(0.6, 0.8))
            for k, (a_, b_) in enumerate(zip(pts[:-1], pts[1:])):
                up = Rb @ np.array([0, 0, 0.25])
                ops.append(("add", Cone(a_ + up, b_ + up, r0 * (1 - 0.06 * k), r0 * (1 - 0.06 * (k + 1))), 0.25))
            rays.append((sx, j, pts[0], pts[4], pts[-1]))
    # ---- the tail: whipping down to the floor and coiling there, which carries the figure
    tc = [P((0, 8.5, -0.4)), P((0, 14.0, -6.0)), np.array([-6.0, 12.0, Z(2.0)]), np.array([-8.5, 4.0, Z(1.0)])]
    tpts = [_cubic(tc, t) for t in np.linspace(0, 1, 36)]
    for i in range(35):
        r0, r1 = 1.6 - 0.7 * i / 35, 1.6 - 0.7 * (i + 1) / 35
        ops.append(("add", Cone(tpts[i], tpts[i + 1], r0, r1), 0.3))
    for j in range(10):  # the coil on the floor
        a = math.radians(200 + 32 * j)
        ops.append(("add", Sphere(np.array([-8.5 + 2.4 * math.cos(a), 4.0 + 2.4 * math.sin(a), Z(0.9)]), 0.9 - 0.02 * j), 0.6))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(30.0)), h)
    f.apply_ops(ops)
    # ---- cloak clasps on the collar: two big eyes in petalled, rimmed settings joined by a chain, a row of button eyes
    cl = []
    for sx in (-1, 1):
        q = P((sx * 1.7, -6.6, 1.35))
        nq = Rb @ _n(np.array([sx * 0.3, -0.3, 1.0]))
        f.add(Ellipsoid(q, (1.05, 1.05, 0.55), Rb), k=0.15)  # the setting
        f.add(Torus(q + nq * 0.35, nq, 0.9, rf(0.22)), k=0.04)  # its rim
        for k_ in range(8):  # petals round the rim
            a = 2 * math.pi * k_ / 8
            e = _n(np.cross(nq, (1, 0, 0))) * math.cos(a) + _n(np.cross(nq, np.cross(nq, (1, 0, 0)))) * math.sin(a)
            f.add(Sphere(q + nq * 0.25 + e * 1.15, rf(0.3)), k=0.05)
        f.add(Sphere(q + nq * 0.45, 0.6), k=0.03)  # the eye
        cl.append(q + nq * 0.55)
    for t in np.linspace(0.15, 0.85, 4):  # the chain across the collar
        c_ = cl[0] + (cl[1] - cl[0]) * t + Rb @ np.array([0, 0, 0.25 - 0.6 * (t - 0.5) ** 2])
        f.add(Torus(c_, Rb @ np.array([0, 1.0, 0]) if int(t * 10) % 2 else Rb @ np.array([0, 0, 1.0]), 0.42, rf(0.2)), k=0.03)
    for sx in (-1, 1):
        for j in range(3):
            q = P((sx * (3.3 + 0.9 * j), -6.3 + 0.5 * j, 0.95 - 0.15 * j))
            f.add(Sphere(q, 0.45), k=0.1)
            f.add(Torus(q, Rb @ np.array([0, 0, 1.0]), 0.5, rf(0.18)), k=0.05)
    # ---- underside: mouth slit lined with teeth and two big eyes in the folded front edge
    f.sub(Ellipsoid(P((0, -7.6, -2.0)), (2.4, 0.9, 0.5), Rb), k=0.15)
    for j in range(9):
        x = -1.8 + 0.45 * j
        f.add(Cone(P((x, -7.6, -1.55)), P((x * 0.95, -7.7, -2.1)), rf(0.25), _tip(0.12)), k=0.03)
        f.add(Cone(P((x, -7.4, -2.45)), P((x * 0.95, -7.5, -1.9)), rf(0.25), _tip(0.12)), k=0.03)
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 2.2, -8.6, -0.9)), 0.8), k=0.1)
        f.add(Sphere(P((sx * 2.2, -8.35, -0.9)), 0.65), k=0.05)
    # ---- ivory claws hooking from the wingtips, flukes at the tail root
    for n_, (sx, j, root, mid, tip) in enumerate(rays):
        if n_ % 7 in (2, 3):
            d = _n(tip - mid)
            f.add(Cone(tip, tip + d * 1.2 + np.array([0, 0, -1.4]), rf(0.5), _tip(0.16)), k=0.08)
    tr = P((0, 8.0, 0))
    for sx in (-1, 1):
        A = polyline([tr, tr + np.array([sx * 3.0, 3.0, 0.8])])
        B = polyline([tr + np.array([0, 2.2, -0.6]), tr + np.array([sx * 1.4, 4.6, -0.4])])
        f.apply_ops(membrane_ops(A, B, T, nu=4, nv=2, hint=(0, 0, 1)))
    for i in range(3, 33, 3):  # tail segment rings
        tg = _n(tpts[i + 1] - tpts[i - 1])
        f.add(Torus(tpts[i], tg, 1.6 - 0.7 * i / 35, rf(0.22)), k=0.08)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(c0 + np.array([0, 0, -0.5]), (0, 0, 1), t_max=6.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- cave floor: stalagmites, a fallen lantern
    gops = []
    for c, hgt in (((12.0, -10.0), 6.0), ((14.6, -6.6), 3.6), ((-14.0, -10.5), 4.6), ((9.0, 14.0), 5.0)):
        gops.append(("add", Cone(np.array([c[0], c[1], Z(-0.3)]), np.array([c[0], c[1], Z(hgt)]), 1.8, rf(0.4)), 0.3))
    pc = np.array([-6.5, -12.0, Z(0.0)])  # a still cave pool ringed with rocks, a drip ring on its surface
    gops.append(("add", Ellipsoid(pc + np.array([0, 0, 0.1]), (4.6, 3.4, 0.35)), 0.2))
    gops.append(("add", Torus(pc + np.array([1.2, 0.6, 0.45]), (0, 0, 1), 0.9, 0.1), 0.05))
    gops.append(("add", Torus(pc + np.array([1.2, 0.6, 0.45]), (0, 0, 1), 1.7, 0.09), 0.05))
    for k_ in range(13):
        a = 2 * math.pi * k_ / 13 + rng.uniform(-0.1, 0.1)
        q = pc + np.array([4.9 * math.cos(a), 3.7 * math.sin(a), 0.4])
        gops.append(("add", Ellipsoid(q, np.array([0.9, 0.7, 0.55]) * rng.uniform(0.8, 1.3), rot_matrix(0, 0, rng.uniform(0, 180))), 0.15))
    lc = np.array([4.0, -13.0, Z(1.2)])
    la = _n(np.array([1.0, 0.3, 0.0]))
    gops += [("add", Cone(lc - la * 1.2, lc + la * 1.2, 1.1, 1.1), 0.1),
             ("sub", Cone(lc - la * 0.8, lc + la * 0.8, config.fdm_pick(0.8, 0.45), config.fdm_pick(0.8, 0.45)), 0.05),
             ("add", Cone(lc + la * 1.2, lc + la * 1.9, 0.7, 0.3), 0.1),
             ("add", Torus(lc + la * 2.1, (0, 0, 1), 0.5, config.fdm_pick(0.18, 0.45)), 0.05)]
    for j in range(4):
        a = 2 * math.pi * j / 4
        o = np.array([0, math.cos(a), math.sin(a)]) * 1.05
        o = rot_matrix(0, 0, math.degrees(math.atan2(la[1], la[0]))) @ o
        gops.append(("add", Cone(lc - la * 1.2 + o, lc + la * 1.2 + o, config.fdm_pick(0.16, 0.5)), 0.03))  # cage bars
    ground = field_from_ops(gops, config.vox(0.1), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the body ridge above the base top (billowing mantle excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)

"""Gibbering Mouther, Medium, 25 mm base: a heaving, slumped mass of flesh crawling over a cracked
floor that has turned to sucking muck around it, its surface crowded with mouths and eyes. A dozen
mouths of every size gape and gibber all over it, each a recessed throat ringed by thick puckered lips
and a crooked row of teeth, two with a lolling tongue; a score of eyes stare in every direction, some
sunk in fleshy lids, some pushed out on short stalks. Three pseudopods drag across the ground, each
ending in a small snapping mouth.

The mass is a cluster of sagging lobes under a two-scale noise displacement, with fold creases between
them. Features are placed by rays from the centre with a minimum spacing, all roots found before any
feature is added, so no ray lands on a mouth or eye already placed.

Base (flagstone): the floor around the mouther softened to a slimy puddle with bubbles and burst
blisters, a few flagstone fragments tilting into it, and a dropped dagger.

Engraved HP 67 (SRD 5.1 Gibbering Mouther).

Conventions: millimetres, Z up, x > 0 is the figure's left side (it faces -Y, as much as it faces anywhere).

Detail pass: the eyes are a raised iris under a domed cornea between lids drawn wide (they read as
knobs with a hole); the mouths vary (rings, slits, a fat upper lip slumped over the lower, drool strings
ending in drops); wrinkle ridges and pores over the flesh (resin) and blisters; a rolled edge on the
slime puddle; voxel 0.085 -> 0.095 (it sat at the 500k cap).
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed.biped import grad
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.parts import bezier_tube_ops

META = {"name": "Gibbering Mouther", "diam": 25.0, "size": "M", "height": 12.0, "color": (170, 122, 116)}
TAGS = {"category": "monster", "race": "gibbering mouther", "creature_type": "aberration", "role": "horror",
        "weapons": ["bites", "blinding spittle"], "gear": ["dropped dagger"], "armor": "none",
        "features": ["mouths", "eyes", "eye stalks", "teeth", "tongues", "pseudopods", "slime puddle"],
        "pose": "slumped mass crawling forward"}
HEAD_TOP = None


def mouth(f, p, n, r, rng, tongue=False, kind="ring"):
    """A gaping mouth at surface point p facing n: recessed throat, puckered lips, crooked teeth."""
    rf = config.r_feature
    u, v, _w = frame(n)
    a0 = rng.uniform(0, math.pi)
    U = math.cos(a0) * u + math.sin(a0) * v
    V = np.cross(n, U)
    ell = rng.uniform(0.55, 0.85)  # mouths are wider than tall
    if kind == "slit":
        ell = rng.uniform(0.22, 0.3)  # a thin, lipless slit
    Rm = np.stack([U, V, n], 1)
    nl = 16
    lips = []
    for i in range(nl + 1):  # lip line projected onto the surface, so the ring follows the curve
        t = 2 * math.pi * i / nl
        rd = U * math.cos(t) + V * math.sin(t) * ell
        q = f.surface_point(p - n * r * 0.8, _n(rd * r * 1.05 + n * r * 0.8), t_max=3.0 * r + 2.0)
        lips.append(q if q is not None else p + rd * r * 1.05)
    f.sub(Ellipsoid(p - n * r * 0.3, (r * 0.95, r * ell * 0.95, r * 1.1), Rm), k=0.2)  # deep throat
    lr = rf(max(0.36, 0.34 * r)) * (0.75 if kind == "slit" else 1.0)
    for i, (q0, q1) in enumerate(zip(lips[:-1], lips[1:])):
        f.add(Cone(q0, q1, lr * (1 + 0.2 * math.sin(3 * i)), lr * (1 + 0.2 * math.sin(3 * i + 3))), k=0.25)  # puckered lips
    nt = max(6, int(10 * r)) if kind != "slit" else 4
    for i in range(nt):  # crooked teeth on the inner rim, pointing into the throat
        t = 2 * math.pi * (i + rng.uniform(-0.2, 0.2)) / nt
        rim = p + (U * math.cos(t) * r + V * math.sin(t) * r * ell) * 0.9 - n * 0.1
        inward = _n(p - n * r * 0.4 - rim)
        ln = r * rng.uniform(0.4, 0.65)
        f.add(Cone(rim, rim + inward * ln, rf(0.2 + 0.08 * r), _tip(0.08)), k=0.04)
    if kind == "overlap":  # a fat upper lip slumped over the lower
        f.add(Ellipsoid(p + V * r * ell * 0.75 + n * r * 0.15, (r * 1.05, r * 0.45, r * 0.42), Rm), k=0.2)
    if kind in ("drool", "overlap") or tongue:  # strings of drool from the lower lip, each ending in a drop
        low = min(lips, key=lambda q: q[2])
        for j, o in enumerate((-0.35, 0.3)):
            s0 = low + U * o * r
            ln = r * rng.uniform(0.9, 1.6)
            e = s0 + np.array([0, 0, -ln]) + n * 0.25
            f.apply_ops(bezier_tube_ops(s0, s0 + n * 0.3 - np.array([0, 0, ln * 0.4]), e, rf(0.2), rf(0.18), n=6, k=0.08))
            f.add(Sphere(e - np.array([0, 0, 0.1]), rf(0.3)), k=0.08)
    if tongue:
        t0 = p - n * r * 0.5
        t1 = p + n * r * 0.4 - V * r * 0.7
        t2 = t1 + n * 0.2 - V * r * 1.4 - np.array([0, 0, 0.6])
        f.apply_ops(bezier_tube_ops(t0, t1, t2, rf(0.38 * r + 0.15), rf(0.3), n=8, k=0.15))


def eye(f, p, n, r, rng, stalk=0.0):
    """A staring eye at p facing n, sunk in fleshy lids or pushed out on a stalk."""
    rf = config.r_feature
    if stalk > 0:
        bend = _n(n + rng.normal(0, 0.35, 3))
        tip = p + bend * stalk
        f.apply_ops(bezier_tube_ops(p - n * 0.3, p + n * stalk * 0.5, tip, rf(r * 0.95), rf(r * 0.8), n=6, k=0.25))
        p, n = tip, bend
    r = r * 1.3
    c = p + n * (r * 0.2)
    f.add(Sphere(c, r), k=0.12)  # eyeball
    u, v, _w = frame(n)
    up = _n(np.array([0, 0, 1.0]) - n * n[2]) if abs(n[2]) < 0.95 else u
    lid = np.stack([np.cross(up, n), up, n], 1)
    f.add(Ellipsoid(c + up * r * 0.78 - n * r * 0.1, (r * 1.08, r * 0.5, r * 0.8), lid), k=0.18)  # upper lid, drawn back wide
    f.add(Ellipsoid(c - up * r * 0.88 - n * r * 0.1, (r * 1.0, r * 0.4, r * 0.7), lid), k=0.18)  # lower lid
    look = _n(n + rng.normal(0, 0.25, 3) - up * 0.15)
    lu, lv, _ = frame(look)
    f.add(Ellipsoid(c + look * r * 0.93, (r * 0.55, r * 0.55, r * 0.16), np.stack([lu, lv, look], 1)), k=0.04)  # raised iris
    f.add(Sphere(c + look * r * 0.9, r * 0.34), k=0.05)  # domed cornea over it


def build(seed=6767):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.095)  # (0.085 sat at the 500k cap)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    nA, nB = Noise3(2.4, seed), Noise3(0.8, seed + 1)
    flesh = lambda X, Y, Z: 0.45 * nA(X, Y, Z) + 0.12 * nB(X, Y, Z)  # noqa: E731
    lobes = [((0.0, 0.5, 4.6), (7.4, 6.6, 4.4)), ((-3.6, 1.6, 6.8), (4.0, 3.8, 3.6)), ((3.2, 2.0, 6.4), (4.2, 3.8, 3.4)),
             ((0.4, -2.4, 7.6), (3.8, 3.4, 3.4)), ((0.2, 1.0, 9.8), (3.0, 3.0, 2.6)), ((-5.2, -2.2, 3.4), (3.0, 3.2, 2.8)),
             ((5.4, -2.6, 3.2), (3.0, 3.0, 2.6)), ((0.0, 5.6, 3.6), (4.0, 2.8, 2.8))]
    ops = [("add", Displace(Ellipsoid((x, y, H + z), r, rot_matrix(rng.uniform(-10, 10), rng.uniform(-10, 10), 0)), flesh, 0.6), 1.3)
           for (x, y, z), r in lobes]
    # pseudopods dragging across the ground, each with a small mouth at the tip
    pods = []
    for a, ln in ((-2.2, 8.6), (-0.9, 9.0), (1.9, 8.4)):
        d = np.array([math.cos(a), math.sin(a), 0.0])
        p0 = np.array([0, 0.5, H + 2.4]) + d * 4.0
        p2 = np.array([0, 0.5, H + 0.8]) + d * min(ln, R_top - 1.8)
        p1 = (p0 + p2) / 2 + np.array([0, 0, 0.9])
        ops += bezier_tube_ops(p0, p1, p2, 1.5, 0.95, n=10, k=0.5)
        pods.append((p2 + d * 0.5, _n(d + np.array([0, 0, 0.35]))))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 15.0), h)
    f.apply_ops(ops)
    # fold creases between the lobes
    for i in range(10):
        a = rng.uniform(0, 2 * math.pi)
        z0 = rng.uniform(2.0, 9.0)
        pts = []
        for t in np.linspace(0, 1, 6):
            d = np.array([math.cos(a + 0.5 * t), math.sin(a + 0.5 * t), 0.15 * math.sin(3 * t)])
            q = f.surface_point(np.array([0, 0.5, H + z0 + 1.5 * t]), d, t_max=12.0)
            if q is not None:
                pts.append(q)
        for q0, q1 in zip(pts[:-1], pts[1:]):
            f.sub(Cone(q0, q1, 0.22), k=0.15)
    # wrinkled, pored flesh: ridged wrinkle noise over the mass (resin), blisters swelling here and there
    if not config.FDM:
        band = np.abs(f.d) < 0.4
        idx = np.nonzero(band)
        P = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
        nw = Noise3(0.9, seed + 11)
        wr = 0.5 - np.abs(nw(P[:, 0] * 0.8, P[:, 1] * 0.8, P[:, 2] * 1.6))  # ridges along the noise zero set
        np_ = Noise3(0.25, seed + 12)
        pore = np.clip(np_(P[:, 0], P[:, 1], P[:, 2]) - 0.68, 0, 1)
        f.d[idx] = (f.d[idx] - 0.07 * wr + 0.25 * pore).astype(np.float32)
    cen0 = np.array([0, 0.5, H + 5.0])
    for _ in range(16):
        a, el = rng.uniform(0, 2 * math.pi), rng.uniform(-0.1, 1.2)
        d = np.array([math.cos(a) * math.cos(el), math.sin(a) * math.cos(el), math.sin(el)])
        q = f.surface_point(cen0, d, t_max=14.0)
        if q is not None and q[2] > H + 1.5:
            f.add(Sphere(q, rng.uniform(0.35, 0.6)), k=0.15)  # blister
    # ---- place mouths and eyes: rays from the centre, a minimum spacing, all roots first
    cen = np.array([0, 0.5, H + 5.0])
    placed = []
    feats = []
    tries = 0
    want = [("mouth", r) for r in (1.9, 1.6, 1.4, 1.3, 1.1, 1.0, 0.95, 0.85, 0.8, 0.75, 0.7, 0.65)] + \
           [("eye", r) for r in (0.9, 0.8, 0.75, 0.7, 0.65, 0.6, 0.6, 0.55, 0.55, 0.5, 0.5, 0.48, 0.45, 0.45, 0.42, 0.4, 0.4, 0.38, 0.36, 0.35)]
    for kind, r in want:
        for _ in range(200):
            tries += 1
            a = rng.uniform(0, 2 * math.pi)
            el = rng.uniform(-0.15, 1.35)
            d = np.array([math.cos(a) * math.cos(el), math.sin(a) * math.cos(el), math.sin(el)])
            p = f.surface_point(cen, d, t_max=14.0)
            if p is None or p[2] < H + 1.6:
                continue
            gap = (r + 0.5) if kind == "mouth" else (r + 0.35)
            if any(np.linalg.norm(p - q) < gap + qr for q, qr in placed):
                continue
            placed.append((p, r + (0.4 if kind == "mouth" else 0.2)))
            feats.append((kind, p, _n(grad(f, p)), r))
            break
    for i, (kind, p, n, r) in enumerate(feats):
        if kind == "mouth":
            mouth(f, p, n, r, rng, tongue=i in (0, 3), kind=("ring", "slit", "overlap", "ring", "drool", "slit")[i % 6])
        else:
            eye(f, p, n, r, rng, stalk=(rng.uniform(1.0, 2.0) if i % 5 == 0 else 0.0))
    for p, n in pods:
        mouth(f, p, n, 0.75, rng)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(cen, (0, 0, 1), t_max=14.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- the floor gone to muck: a slimy puddle with bubbles and burst blisters, tilted flagstones
    gops = [("add", Displace(Ellipsoid((0.0, 0.0, H - 0.05), (10.8, 10.2, 0.55)), lambda X, Y, Z: 0.05 * nB(X, Y, Z), 0.08), 0.0)]
    for a in np.linspace(0, 2 * math.pi, 40, endpoint=False):  # a rolled, glistening edge where the slime spreads
        rr_ = 10.0 + 0.4 * math.sin(5 * a)
        gops.append(("add", Ellipsoid((rr_ * math.cos(a) * 1.0, rr_ * math.sin(a) * 0.95, H + 0.25), (1.0, 0.55, 0.4),
                                      rot_matrix(0, 0, math.degrees(a) + 90)), 0.3))
    for _ in range(14):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(7.0, 10.0)
        c = np.array([r * math.cos(a), r * math.sin(a), H + 0.35])
        rb = rng.uniform(0.3, 0.6)
        gops.append(("add", Sphere(c, rb), 0.15))
        if rng.uniform() < 0.4:
            gops.append(("sub", Sphere(c + np.array([0, 0, rb * 0.6]), rb * 0.6), 0.05))  # burst blister
    for c, rot in (((-8.0, 6.6), (12, -8, 30)), ((8.4, 5.2), (-10, 14, -20))):
        gops.append(("add", Box((c[0], c[1], H + 0.45), (1.8, 1.4, 0.4), 0.1, rot_matrix(*rot)), 0.0))
    dp = np.array([6.6, -7.0, H + 0.45])  # dropped dagger
    dd = _n(np.array([1.0, -0.4, 0.0]))
    sd = np.array([-dd[1], dd[0], 0.0])
    gops.append(("add", Box(dp, (2.2, 0.45, 0.22), 0.05, np.stack([dd, sd, np.array([0, 0, 1.0])], 1)), 0.0))  # blade
    gops.append(("add", Cone(dp + dd * 2.2 - sd * 1.0, dp + dd * 2.2 + sd * 1.0, 0.26), 0.05))  # guard
    gops.append(("add", Cone(dp + dd * 2.3, dp + dd * 3.6, 0.3, 0.28), 0.05))  # grip
    gops.append(("add", Sphere(dp + dd * 3.8, 0.42), 0.05))  # pommel
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the mass above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gibbering_mouther.py",
#  "items": [
#   {"id": "detail:gibbering_mouther", "name": "Gibbering Mouther", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 12.0, "preview": "dnd-minis/previews/detail/gibbering_mouther.jpg", "hp": 67, "armor_class": 9, "challenge": 2.0, "stat_block": "Gibbering Mouther (SRD 5.1)", "engraved": "HP 67",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["piercing"],
#     "environment": ["astral-plane", "caves", "laboratory", "sewer", "underdark"],
#     "features": ["eye stalks", "eyes", "mouths", "pseudopods", "slime puddle", "teeth", "tongues"],
#     "gear": ["dropped dagger"],
#     "pose": ["slumped mass crawling forward"],
#     "race": ["gibbering mouther"],
#     "role": ["horror"],
#     "weapons": ["bites", "blinding spittle"]}}
#  ]}
# ///

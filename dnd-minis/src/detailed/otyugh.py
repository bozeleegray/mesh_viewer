"""Otyugh, Large, 50 mm base: a bloated, three-legged scavenger squatting in a heap of refuse, its huge
maw gaping across the front of its body ringed with jagged teeth, an eye stalk curling up out of its
back with three eyes, and two long tentacles lashing out, each ending in a leaf-shaped pad studded with
thorny spikes; one is raised to strike, the other drags through the garbage.

Body: a lumpy, warty bag of hide (overlapping ellipsoids under a large-scale noise), rough with
knobbed warts, on three thick, elephantine legs (two in front, one behind) with toenails. The maw is
a wide crescent cut across the front, its rim thick and rubbery, set with two rows of irregular fangs;
a fat tongue lolls in it. The eye stalk rises from the top in an S, ends in a bulb with three eyes in
lids. Tentacles: a tapered tube along a curve, ringed with folds, flattening into a pad with a double
row of spikes on its face.

Base (earth): a midden of refuse: a broken barrel stave hoop, a cracked pot, gnawed bones and a skull,
a fish skeleton, slops and lumps of muck.

Engraved HP 114 (SRD 5.1 Otyugh).

Conventions: millimetres, Z up, the otyugh faces -Y, x > 0 is its left side.

Detail pass: varied warts (clusters, flat lumps, cratered domes), hide folds and sagging skin bagging
under the body; the rear leg bent back at a hock; the lower fangs jutting past the lip and a broad,
flat, grooved tongue; the eye stalk a true S in two bends; tentacle folds unevenly spaced and of
uneven depth, with a double row of suckers underneath (resin); the midden piled into refuse heaps with
the pot, barrel and bones half buried in them.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.gibbering_mouther import eye
from detailed.parts import bezier_tube_ops, bone_ops, skull_ops

META = {"name": "Otyugh", "diam": 50.0, "size": "L", "height": 30.0, "color": (128, 118, 90)}
TAGS = {"category": "monster", "race": "otyugh", "creature_type": "aberration", "role": "scavenger",
        "weapons": ["bite", "tentacles"], "gear": ["refuse", "bones", "skull"], "armor": "none",
        "features": ["maw", "teeth", "eye stalk", "spiked tentacles", "three legs", "warts"],
        "pose": "squatting in refuse, tentacle raised"}
HEAD_TOP = None


def bezier(ctrl, t):
    P = [np.asarray(p, float) for p in ctrl]
    while len(P) > 1:
        P = [a + (b - a) * t for a, b in zip(P[:-1], P[1:])]
    return P[0]


def tentacle(f, ctrl, r0, r1, pad_len, rng):
    """Tapered tentacle along a Bezier curve, ringed with folds, ending in a spiked leaf-shaped pad."""
    rf = config.r_feature
    ts = np.linspace(0, 1, 36)
    C = [bezier(ctrl, t) for t in ts]
    rs = [r0 + (r1 - r0) * t for t in ts]
    for i in range(len(C) - 1):
        f.add(Cone(C[i], C[i + 1], rs[i], rs[i + 1]), k=0.3 if i == 0 else 0.1)
    i = 9
    while i < len(C) - 2:  # ring folds of uneven spacing and depth (clear of the root, where they would cut slivers)
        tg = _n(C[i + 1] - C[i - 1])
        f.sub(Torus(C[i], tg, rs[i] + 0.05, rng.uniform(0.12, 0.2)), k=0.06)
        i += int(rng.integers(2, 5))
    if not config.FDM:
        for i in range(6, len(C) - 3, 2):  # a double row of suckers along the underside
            tg = _n(C[i + 1] - C[i - 1])
            dn = _n(np.array([0, 0, -1.0]) - tg * tg[2])
            sd = np.cross(tg, dn)
            for e in (-1, 1):
                q = f.surface_point(C[i] + sd * e * rs[i] * 0.4, dn, t_max=rs[i] + 1.0)
                if q is not None:
                    f.add(Torus(q, dn, max(0.28, rs[i] * 0.22), 0.1), k=0.04)
    end = C[-1]
    d = _n(C[-1] - C[-4])
    u, v, _w = frame(d)
    face = v  # the pad's spiked face
    M = np.stack([u, face, d], 1)
    c = end + d * pad_len * 0.45
    f.add(Ellipsoid(c, (r1 * 2.1, r1 * 0.9, pad_len * 0.55), M), k=0.4)  # leaf-shaped pad
    f.add(Cone(c + d * pad_len * 0.3, c + d * pad_len * 0.75, r1 * 0.9, _tip(0.15)), k=0.2)  # pointed tip
    for side in (-1, 1):
        for j in range(4):  # a double row of thorny spikes on both faces
            q = c + d * (-0.35 + 0.25 * j) * pad_len + u * side * r1 * 0.95
            for fs in (-1, 1):
                if float(np.ravel(f.sample((q + face * fs * r1 * 0.5)[None, :]))[0]) > -0.1:
                    continue
                f.add(Cone(q + face * fs * r1 * 0.5, q + face * fs * (r1 * 0.5 + 1.0) + u * side * 0.3 + d * 0.3,
                           rf(0.38), _tip(0.12)), k=0.06)
    return C


def build(seed=1140):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.13)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    nA, nB = Noise3(4.0, seed), Noise3(1.2, seed + 1)
    hide = lambda X, Y, Z_: 0.6 * nA(X, Y, Z_) + 0.15 * nB(X, Y, Z_)  # noqa: E731
    # ---- the bag of a body, squatting low
    body = [Ellipsoid((0, 0.5, Z(12.5)), (10.5, 9.5, 8.0)), Ellipsoid((0, 2.5, Z(16.5)), (8.0, 7.5, 6.0)),
            Ellipsoid((0, -4.5, Z(11.0)), (8.6, 4.6, 6.0)), Ellipsoid((-6.0, 3.0, Z(10.0)), (4.5, 5.0, 5.0)),
            Ellipsoid((6.0, 3.6, Z(10.4)), (4.6, 5.0, 5.0))]
    ops = [("add", Displace(p, hide, 0.8), 2.0) for p in body]
    # ---- three thick legs: two in front, one behind
    legs = [(np.array([-6.0, -3.0, Z(7.0)]), np.array([-8.2, -5.2, Z(0.0)])),
            (np.array([6.0, -3.0, Z(7.0)]), np.array([8.2, -5.0, Z(0.0)])),
            (np.array([0.0, 6.5, Z(7.0)]), np.array([0.4, 10.0, Z(0.0)]))]
    for li, (top, foot) in enumerate(legs):
        knee = (top + foot) / 2 + np.array([0, 0, 0.8]) + _n(np.array([foot[0], foot[1], 0])) * 0.8
        if li == 2:  # the rear leg: bent back at a hock, not a straight column
            knee = (top + foot) / 2 + np.array([0, 2.2, 0.6])
        ops.append(("add", Cone(top, knee, 3.6, 3.0), 1.4))
        ops.append(("add", Cone(knee, foot + np.array([0, 0, 1.6]), 3.0, 3.2), 0.8))
        ops.append(("add", Ellipsoid(foot + np.array([0, 0, 1.1]), (3.4, 3.4, 1.4)), 0.8))  # broad round foot
    for c, r_ in (((0, 1.0, Z(5.6)), (5.6, 5.0, 2.6)), ((-3.5, -1.5, Z(6.2)), (2.6, 2.4, 1.8)), ((3.8, 3.4, Z(6.0)), (2.4, 2.6, 1.7))):
        ops.append(("add", Displace(Ellipsoid(c, r_), hide, 0.6), 1.4))  # sagging skin bagging under the body
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(42.0)), h)
    f.apply_ops(ops)
    for top, foot in legs:  # toenails round the front of each foot
        out = _n(np.array([foot[0], foot[1] - 2.0, 0]))
        for k in range(3):
            a = math.atan2(out[1], out[0]) + (k - 1) * 0.55
            d = np.array([math.cos(a), math.sin(a), 0])
            q = foot + d * 3.1 + np.array([0, 0, 0.7])
            f.add(Ellipsoid(q, (0.9, 0.9, 0.65), rot_matrix(0, 0, math.degrees(a))), k=0.2)
    for j in range(8):  # heavy hide folds sweeping round the lower body
        a0 = rng.uniform(0, 2 * math.pi)
        z0 = rng.uniform(6.5, 11.0)
        pts = []
        for t in np.linspace(0, 1, 7):
            d = np.array([math.cos(a0 + 0.7 * t), math.sin(a0 + 0.7 * t), -0.1 + 0.2 * math.sin(3 * t)])
            q = f.surface_point(np.array([0, 0.5, Z(z0)]), d, t_max=20.0)
            if q is not None:
                pts.append(q)
        for q0, q1 in zip(pts[:-1], pts[1:]):
            if np.linalg.norm(q1 - q0) < 4.0:
                f.sub(Cone(q0, q1, config.fdm_pick(0.35, 0.5)), k=0.3)
    # ---- warts over the hide (roots found first)
    cen = np.array([0, 0.5, Z(13.0)])
    warts = []
    for _ in range(90):
        a, el = rng.uniform(0, 2 * math.pi), rng.uniform(-0.2, 1.4)
        d = np.array([math.cos(a) * math.cos(el), math.sin(a) * math.cos(el), math.sin(el)])
        p = f.surface_point(cen, d, t_max=20.0)
        if p is not None and p[2] > Z(6.0):
            warts.append((p, d))
    # ---- the maw: a wide crescent across the front, thick rubbery rim, two rows of fangs, a tongue
    mc = np.array([0, -9.4, Z(11.6)])
    f.sub(Ellipsoid(mc + np.array([0, 0.4, 0]), (6.0, 4.0, 2.6), rot_matrix(-8, 0, 0)), k=0.8)
    rim = []
    for t in np.linspace(0, 2 * math.pi, 33):
        q = f.surface_point(mc + np.array([0, 4.0, 0]), _n(np.array([6.2 * math.cos(t), -3.2, 2.8 * math.sin(t)])), t_max=12.0)
        if q is not None:
            rim.append(q)
    for q0, q1 in zip(rim[:-1], rim[1:]):
        if np.linalg.norm(q1 - q0) < 3.0:
            f.add(Cone(q0, q1, 0.75, 0.75), k=0.4)  # rubbery lips
    for row, (scale, ln) in enumerate(((0.92, 2.4), (0.78, 1.7))):
        for j in range(22):
            t = 2 * math.pi * (j + rng.uniform(-0.25, 0.25)) / 22
            up = math.sin(t) > 0
            d = np.array([-0.15 * math.cos(t), -0.25, -1.0 if up else 1.0])
            q = None
            for sc in np.linspace(scale, 1.45, 14):  # walk out from the gape to solid gum
                qq = mc + np.array([6.0 * sc * math.cos(t), 0.3 + 0.9 * row, 2.6 * sc * math.sin(t)])
                if float(np.ravel(f.sample(qq[None, :]))[0]) < -0.25:
                    q = qq
                    break
            if q is None:
                continue
            ln_ = ln * (1.0 if up else 1.45)  # the lower fangs jut up past the lip
            f.add(Cone(q, q + _n(d) * ln_ * rng.uniform(0.75, 1.2), rf(0.48 - 0.1 * row), _tip(0.12)), k=0.08)
    # a broad, flat tongue lolling out over the lower lip, with a groove down its middle
    tq = [bezier([mc + np.array([0, 2.6, -1.2]), mc + np.array([0.4, -0.8, -1.6]), mc + np.array([1.2, -4.0, -3.8])], t) for t in np.linspace(0, 1, 12)]
    for j, (q0, q1) in enumerate(zip(tq[:-1], tq[1:])):
        tg = _n(q1 - q0)
        sd = _n(np.cross(tg, (0, 0, 1.0)))
        w = 1.7 - 0.6 * j / 11
        f.add(Ellipsoid((q0 + q1) / 2, (w, np.linalg.norm(q1 - q0) * 0.8 + 0.3, 0.6), np.stack([sd, tg, np.cross(sd, tg)], 1)), k=0.3)
    for q0, q1 in zip(tq[2:-1], tq[3:]):
        f.sub(Cone(q0 + np.array([0, 0, 0.6]), q1 + np.array([0, 0, 0.6]), config.fdm_pick(0.22, 0.3)), k=0.1)
    for p, d in warts:
        if np.linalg.norm(p - mc) < 7.5:
            continue
        kind = rng.uniform()
        if kind < 0.25:  # a cluster of small ones
            for _ in range(3):
                q = p + rng.normal(0, 0.6, 3)
                f.add(Sphere(q - d * 0.1, rng.uniform(0.3, 0.45)), k=0.15)
        elif kind < 0.55:  # a flat, spreading lump
            r = rng.uniform(0.8, 1.3)
            u_, v_, _w = frame(d)
            f.add(Ellipsoid(p - d * 0.3, (r, r * 0.8, r * 0.38), np.stack([u_, v_, d], 1)), k=0.3)
        else:
            r = rng.uniform(0.4, 1.1)
            f.add(Sphere(p - d * r * 0.3, r), k=0.25)
            if r > 0.8 and not config.FDM:
                f.sub(Sphere(p + d * r * 0.75, r * 0.35), k=0.05)  # a cratered top
    # ---- the eye stalk: an S out of the back, a bulb with three eyes
    s0 = f.surface_point(cen, (0, 0.3, 1.0), t_max=20.0)
    s0 = s0 - np.array([0, 0, 0.6])
    mid = s0 + np.array([0.4, 1.2, 5.0])
    tip = s0 + np.array([1.6, -4.6, 9.6])
    f.apply_ops(bezier_tube_ops(s0, s0 + np.array([-0.4, 3.6, 2.2]), mid, 1.6, 1.4, n=10, k=0.5))  # back, then...
    f.apply_ops(bezier_tube_ops(mid, mid + np.array([0.4, -1.2, 3.6]), tip, 1.4, 1.15, n=10, k=0.4))  # ...forward: an S
    bulb = tip + np.array([0, -0.9, 0.6])
    f.add(Ellipsoid(bulb, (2.3, 2.0, 1.9)), k=0.5)
    for a in (-0.9, 0.0, 0.9):
        d = _n(np.array([math.sin(a), -1.0, 0.25 + 0.15 * abs(a)]))
        p = f.surface_point(bulb, d, t_max=5.0)
        if p is not None:
            eye(f, p, d, 0.85, rng)
    # ---- tentacles: right raised to strike, left dragging through the refuse
    tR = tentacle(f, [np.array([-7.5, 1.5, Z(18.5)]), np.array([-14.0, 0.0, Z(24.0)]), np.array([-17.0, -8.0, Z(31.0)]),
                      np.array([-11.0, -13.0, Z(33.0)])], 1.9, 0.85, 5.0, rng)
    tL = tentacle(f, [np.array([7.6, 1.0, Z(17.0)]), np.array([15.0, 2.0, Z(15.0)]), np.array([18.0, -6.0, Z(3.0)]),
                      np.array([12.0, -14.0, Z(1.8)])], 2.0, 1.0, 5.0, rng)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(cen, (0, 0, 1), t_max=20.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = max(f.to_manifold().decompose(), key=lambda m: m.volume())  # safeguard against stray slivers
    # ---- the midden
    gops = []
    for c, r in (((-15.0, 8.0), 2.6), ((14.0, 9.0), 2.2), ((-3.0, 17.0), 2.4), ((16.0, -3.0), 1.6), ((-18.0, -6.0), 1.8)):
        gops.append(("add", Displace(Ellipsoid((c[0], c[1], Z(0.2)), (r * 1.4, r, r * 0.55)), hide, 0.8), 0.5))  # muck heaps
    gops.append(("add", Displace(Ellipsoid((-11.0, 14.0, Z(0.4)), (6.0, 4.6, 2.0)), hide, 0.8), 0.6))  # the refuse heap
    pc = np.array([-10.0, 15.0, Z(1.0)])  # cracked pot lying on its side in the heap, half buried
    pa = _n(np.array([1.0, 0.4, 0.15]))
    gops.append(("add", Ellipsoid(pc, (2.4, 2.4, 2.4)), 0.0))
    gops.append(("add", Cone(pc + pa * 1.8, pc + pa * 3.0, 1.4, 1.25), 0.5))  # neck
    if not config.FDM:  # (on FDM the hollow neck is a fragile tube)
        gops.append(("sub", Cone(pc + pa * 1.0, pc + pa * 3.4, 0.85), 0.1))  # mouth
    gops.append(("sub", Cone(pc + np.array([-2.0, -1.0, 1.6]), pc + np.array([0.4, -2.6, 0.2]), 0.35), 0.06))  # crack
    gops.append(("add", Displace(Ellipsoid((11.0, 12.0, Z(0.2)), (5.0, 4.0, 1.4)), hide, 0.8), 0.6))  # a second heap
    hc = np.array([12.0, 13.0, Z(0.9)])  # barrel hoop and staves, sunk into the heap
    gops.append(("add", Torus(hc, _n(np.array([0.2, -0.3, 1.0])), 3.6, rf(0.42)), 0.05))
    for k in range(3):
        a = 0.6 + 0.7 * k
        q = hc + np.array([math.cos(a) * 1.6, math.sin(a) * 1.6, 0.3])
        gops.append(("add", Box(q - np.array([0, 0, config.fdm_pick(0.0, 0.3)]), (0.9, 3.2, config.fdm_pick(0.32, 0.55)), 0.15, rot_matrix(0, 6, math.degrees(a) + 80)), 0.05))
    gops += bone_ops((-14.0, 10.5, Z(1.4)), (-9.6, 11.0, Z(1.9)), r=0.55, knob=0.95)  # bones sticking out of the heap
    gops += bone_ops((-17.0, 0.5, Z(0.6)), (-13.0, -4.0, Z(0.6)), r=0.55, knob=0.95)
    gops += bone_ops((3.0, -18.0, Z(0.6)), (8.0, -16.0, Z(0.6)), r=0.5, knob=0.9)
    gops += skull_ops((-6.0, -17.0, Z(1.8)), yaw=30, pitch=10, scale=1.1)
    fc = np.array([17.0, 1.0, Z(0.45)])  # fish skeleton: spine, ribs, head
    fa = _n(np.array([-0.3, 1.0, 0]))
    fs = np.array([-fa[1], fa[0], 0])
    gops.append(("add", Cone(fc - fa * 3.0, fc + fa * 2.6, rf(0.3)), 0.05))
    for k in range(7):
        q = fc + fa * (-2.4 + 0.75 * k)
        for e in (-1, 1):
            gops.append(("add", Cone(q, q + fs * e * 1.2 - fa * 0.4, rf(0.24), rf(0.2)), 0.04))
    gops.append(("add", Ellipsoid(fc + fa * 3.4, (1.0, 1.4, 0.7), rot_matrix(0, 0, -17)), 0.2))
    ground = field_from_ops(gops, config.vox(0.11), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the body (eye stalk excluded) above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/otyugh.py",
#  "items": [
#   {"id": "detail:otyugh", "name": "Otyugh", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/otyugh.jpg", "hp": 114, "armor_class": 14, "challenge": 5.0, "stat_block": "Otyugh (SRD 5.1)", "engraved": "HP 114",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["caves", "laboratory", "ruins", "sewer", "swamp", "underdark"],
#     "features": ["eye stalk", "maw", "spiked tentacles", "teeth", "three legs", "warts"],
#     "gear": ["bones", "refuse", "skull"],
#     "pose": ["squatting in refuse, tentacle raised"],
#     "race": ["otyugh"],
#     "role": ["scavenger"],
#     "weapons": ["bite", "tentacles"]}}
#  ]}
# ///

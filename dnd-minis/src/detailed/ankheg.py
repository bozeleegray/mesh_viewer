"""Ankheg (new monster), Large, 50 mm base: a burrowing insectoid bursting up out of a farm field,
its front half reared out of a crater of churned earth, mandibles spread, forelegs clawing at the
rim, the rest of its body still under the ground.

Body: a long segmented insect body rising at a steep angle out of the crater: a broad head under a
smooth shield-like carapace plate with a notched front edge, large compound eyes, two long jointed
antennae swept back, and a pair of heavy serrated mandibles opened wide around a mouth that drips
acid; behind it a thorax of overlapping armour plates (each with a raised rear rim and a keel),
the last of them sinking into the earth. Legs: three pairs, the front two clawing forward over the
crater rim, the third braced in the churned soil, each a jointed tube (coxa, femur, tibia, tarsus)
with spines along the tibia and a hooked claw.

Crater: a raised ring of broken earth and clods thrown up round the hole, with furrows radiating
out and a broken fence post and some wheat stalks knocked flat.

Engraved HP 39 (SRD 5.1 Ankheg).

Conventions: millimetres, Z up, the ankheg faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n

META = {"name": "Ankheg", "diam": 50.0, "size": "L", "height": 26.0, "color": (138, 118, 86)}
TAGS = {"category": "monster", "race": "ankheg", "creature_type": "monstrosity", "role": "burrower",
        "weapons": ["mandibles", "acid"], "gear": ["fence post", "pitchfork"], "armor": "none",
        "features": ["carapace", "mandibles", "antennae", "compound eyes", "burrowing", "six legs"],
        "pose": "bursting from the ground"}
HOLE = np.array([1.0, 6.0])
TOP = None


def _frame(ax, up=(0, 0, 1.0)):
    ax = _n(ax)
    u = np.asarray(up, float)
    if abs(ax @ _n(u)) > 0.95:
        u = np.array([0, 1.0, 0])
    x = _n(np.cross(u, ax))
    return np.stack([x, np.cross(ax, x), ax], 1)


def seg(ops, a, b, r0, r1, k=0.15):
    rh = config.r_haft
    ops.append(("add", Cone(a, b, rh(r0), rh(r1)), k))
    ops.append(("add", Sphere(a, rh(r0) * 1.12), k))


def _cone_chain(ops, pts, r, k=0.1, op="add"):
    for p0, p1 in zip(pts[:-1], pts[1:]):
        ops.append((op, Cone(p0, p1, r), k))


def build(seed=39):
    global TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.12, 0.13))
    rh, rf = config.r_haft, config.r_feature
    hx, hy = HOLE
    rng = np.random.default_rng(seed)
    # body axis: from under the ground at the hole, rising steeply forward
    root = np.array([hx, hy + 2.0, H - 2.0])
    ax = _n(np.array([0.0, -0.75, 1.0]))
    Rm = _frame(ax, up=(0, 1.0, 0.4))  # columns: x (left), y (dorsal), z (forward, toward the head)
    bx, by = Rm[:, 0], Rm[:, 1]
    ops = []
    cs = [root + ax * (2.2 + 2.6 * i) for i in range(6)]
    # soft segmented core (the underside and the pleural membrane between the plates)
    core = [root - ax * 1.0] + cs + [root + ax * 16.4]
    for i, (p0, p1) in enumerate(zip(core[:-1], core[1:])):
        ops.append(("add", Cone(p0 - by * 0.5, p1 - by * 0.5, 3.3 - 0.08 * i, 3.25 - 0.08 * i), 0.5))
    # dorsal tergites: shell plates overlapping toward the tail (each rear edge lifted over the next)
    zt = _n(ax - by * 0.24)
    Rt = np.stack([bx, np.cross(zt, bx), zt], 1)
    plates = []
    for i, c in enumerate(cs):
        w = 4.9 - 0.12 * i
        pc = c + by * 0.55 - ax * 0.45
        ops.append(("add", Ellipsoid(pc, (w, 3.0 - 0.06 * i, 1.95), Rt), 0.12))
        plates.append((pc, w))
    neck = root + ax * 17.6
    hd = _n(np.array([0.0, -1.0, 0.25]))  # head looks forward, slightly up
    hc = neck + hd * 2.8
    Rh = _frame(hd, up=(0, 0, 1.0))  # columns: x, up, forward
    hu = Rh[:, 1]
    ops.append(("add", Ellipsoid(hc, (4.9, 3.9, 3.5), Rh), 0.8))  # head
    shield_c = hc + hu * 1.9 - hd * 1.3
    Rs = _frame(_n(hd - hu * 0.35), up=hu)  # the shield slopes down to its front edge over the head
    ops.append(("add", Ellipsoid(shield_c, (5.9, 1.0, 4.6), Rs), 0.9))  # wide shield plate
    for sx in (-1, 1):  # antennae swept back (in the initial ops so the field box holds their tips)
        a0 = hc + hd * 1.8 + hu * 2.6 + Rh[:, 0] * sx * 1.4
        a1 = a0 + hu * 3.0 + Rh[:, 0] * sx * 1.8 - hd * 1.0
        a2 = a1 + hu * 2.2 + Rh[:, 0] * sx * 1.6 - hd * 3.4
        ops.append(("add", Cone(a0, a1, rh(0.4), rh(0.35)), 0.1))
        ops.append(("add", Sphere(a1, rh(0.4)), 0.05))
        ops.append(("add", Cone(a1, a2, rh(0.35), rh(0.28)), 0.05))
    # mandibles: heavy, long, curved, spread wide, with a hooked tip and serrated inner edge
    mand = []
    for sx in (-1, 1):
        m0 = hc + hd * 2.6 + Rh[:, 0] * sx * 1.8 - hu * 0.9
        m1 = m0 + hd * 2.8 + Rh[:, 0] * sx * 3.0 + hu * 0.2
        m2 = m1 + hd * 2.9 - Rh[:, 0] * sx * 1.4
        m3 = m2 + hd * 0.6 - Rh[:, 0] * sx * 1.5 - hu * 0.4  # hook
        ops.append(("add", Cone(m0, m1, 1.35, 1.0), 0.35))
        ops.append(("add", Cone(m1, m2, 1.0, 0.7), 0.2))
        ops.append(("add", Cone(m2, m3, 0.7, rh(0.32)), 0.15))
        mand.append((m0, m1, m2, sx))
    # legs: two pairs clawing wide over the rim, one braced in the soil; coxae socketed under the body
    legs = []
    for sx in (-1, 1):
        for j, (t, kn_out, foot) in enumerate(((0.86, (8.8, -5.0, 5.6), (12.2, -12.0, 1.4)),
                                                (0.62, (9.0, -1.8, 4.6), (12.6, -5.4, 0.9)),
                                                (0.36, (7.2, 1.0, 2.6), (10.0, 2.2, 0.7)))):
            c0 = root + ax * (2.2 + 2.6 * 5 * t) + bx * sx * 2.4 - by * 1.6
            kn = np.array([hx + sx * kn_out[0], hy + kn_out[1], H + kn_out[2] + 3.0 * t])
            ft = np.array([hx + sx * foot[0], hy + foot[1], H + foot[2]])
            mid = (kn + ft) / 2 + np.array([sx * 0.6, 0, 1.0])
            ops.append(("add", Ellipsoid(c0, (1.7, 1.5, 1.7), Rm), 0.3))  # coxa socket
            for a, b, r0, r1 in ((c0, kn, 1.2, 1.0), (kn, mid, 0.95, 0.8), (mid, ft, 0.75, 0.55)):
                ops.append(("add", Cone(a, b, rh(r0), rh(r1)), 0.2))
                ops.append(("add", Sphere(a, rh(r0) * 1.1), 0.2))
                d = _n(b - a)
                up = _n(np.array([0, 0, 1.0]) - d * d[2])  # keel along the top of the flattened segment
                ops.append(("add", Cone(a + up * rh(r0) * 0.75, b + up * rh(r1) * 0.75, rh(r0 * 0.42), rh(r1 * 0.42)), 0.12))
            legs.append((kn, mid, ft, sx))
    f = field_from_ops(ops, h, pad=1.8)
    # tergite keel, pits and side margins
    keel = [f.surface_point(pc, by, t_max=5.0) for pc, w in plates]
    keel = [p for p in keel if p is not None]
    for p0, p1 in zip(keel[:-1], keel[1:]):
        f.add(Cone(p0, p1, config.fdm_pick(0.3, 0.58)), k=0.2)
    for pc, w in plates:
        for sx in (-1, 1):  # raised side margin along each plate's flank
            arc = [pc + Rt @ np.array([sx * w * 0.97 * math.cos(a), 3.0 * math.sin(a) * 0.55, -1.6 * math.sin(a) * 0.4])
                   for a in np.linspace(0.15, 1.1, 5)]
            for p0, p1 in zip(arc[:-1], arc[1:]):
                f.add(Cone(p0, p1, config.fdm_pick(0.3, 0.55)), k=0.15)
        for k in range(14 if not config.FDM else 6):  # pitted texture
            dv = _n(by + bx * rng.uniform(-1.1, 1.1) + ax * rng.uniform(-0.3, 0.3))
            p = f.surface_point(pc, dv, t_max=6.0)
            if p is not None:
                f.sub(Sphere(p + dv * config.fdm_pick(0.12, 0.25), config.fdm_pick(0.22, 0.45)), k=0.04)
    for i in range(len(cs) - 1):  # soft segmented underside: creases between the ventral segments
        cb = (cs[i] + cs[i + 1]) / 2 - by * 3.6
        f.sub(Ellipsoid(cb, (2.4, 0.9, config.fdm_pick(0.3, 0.45)), Rm), k=0.15)
    # shield: serrated front edge
    for a in np.linspace(-1.25, 1.25, 11):
        q = shield_c + Rs @ np.array([5.6 * math.sin(a), 0.0, 4.3 * math.cos(a)])
        d = _n(Rs @ np.array([math.sin(a) / 5.6, 0.0, math.cos(a) / 4.3]))
        f.add(Cone(q - d * 0.2, q + d * 0.8, rf(0.38), rf(0.12)), k=0.06)
    for sx in (-1, 1):
        e = hc + Rh[:, 0] * sx * 3.5 + hd * 1.4 + hu * 0.8
        f.add(Ellipsoid(e, (1.2, 1.1, 1.5), Rh), k=0.2)  # compound eye
        if not config.FDM:
            for i in range(14):
                th, ph = (i % 5) * 0.4 - 0.8, (i // 5) * 0.45 - 0.45
                dv = _n(Rh @ np.array([sx * math.cos(th) * math.cos(ph), math.sin(ph), math.sin(th) * math.cos(ph) + 0.3]))
                p = f.surface_point(e, dv, t_max=2.0)
                if p is not None:
                    f.sub(Sphere(p + dv * 0.08, 0.13), k=0.02)
        p0 = hc + hd * 3.0 - hu * 1.6 + Rh[:, 0] * sx * 0.8  # palps between the mandibles
        p1 = p0 + hd * 1.5 - hu * 0.7 + Rh[:, 0] * sx * 0.4
        p2 = p1 + hd * 0.5 - hu * 1.1 - Rh[:, 0] * sx * 0.2
        f.add(Cone(p0, p1, rh(0.42), rh(0.36)), k=0.1)
        f.add(Sphere(p1, rh(0.4)), k=0.05)
        f.add(Cone(p1, p2, rh(0.36), rh(0.32)), k=0.05)
    for m0, m1, m2, sx in mand:  # serrations on the inner edge
        for t in np.linspace(0.15, 0.9, 7):
            q = m1 + (m2 - m1) * (t - 0.5) * 2 if t > 0.5 else m0 + (m1 - m0) * (t * 2)
            inward = -Rh[:, 0] * sx
            f.add(Cone(q + inward * 0.5, q + inward * 1.15, rf(0.28), rf(0.1)), k=0.03)
    mouth = hc + hd * 3.2 - hu * 1.0
    f.sub(Ellipsoid(mouth, (1.4, 0.9, 1.0), Rh), k=0.2)
    f.add(Cone(mouth - np.array([0, 0, 0.6]), mouth - np.array([0, 0, 2.4]), 0.45, rh(0.3)), k=0.2)  # acid drool
    f.add(Sphere(mouth - np.array([0, 0, 2.6]), 0.55), k=0.15)
    for kn, mid, ft, sx in legs:
        for t in (0.3, 0.6):  # tibial spines
            q = kn + (mid - kn) * t
            f.add(Cone(q, q + np.array([0, 0.3, 0.7]), rf(0.22), rf(0.1)), k=0.03)
        d = _n(ft - mid)
        f.add(Cone(ft, ft + d * 0.9 + np.array([0, 0, -0.35]), rh(0.4), rf(0.12)), k=0.05)  # claw
    for k in range(9):  # soil falling off the body: clods stuck on the low plates and femurs
        if k < 6:
            pc, w = plates[k % 3]
            dv = _n(by + bx * rng.uniform(-0.9, 0.9))
            p = f.surface_point(pc, dv, t_max=6.0)
        else:
            kn, mid, ft, sx = legs[(k - 6) * 2]
            p = kn + (mid - kn) * 0.5 + np.array([0, 0, 0.6])
        if p is not None:
            f.add(Displace(Sphere(p, rng.uniform(0.55, 0.85)), (lambda n: lambda X, Y, Z: 0.2 * n(X, Y, Z))(Noise3(0.5, 90 + k)), 0.2), k=0.25)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point(hc, (0, 0, 1), t_max=8.0)
    TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- crater: heaved slabs with grass and roots, clods, cracks, furrowed rows, post, wheat, pitchfork
    T = H + 0.1
    gops = []
    crag = lambda n: (lambda X, Y, Z: 0.6 * n(X, Y, Z))
    gops.append(("add", Displace(Ellipsoid((hx, hy + 1.0, H - 0.6), (10.4, 9.4, 4.6)), crag(Noise3(1.6, seed)), 0.7), 0.0))  # ring mound
    gops.append(("sub", Ellipsoid((hx, hy + 1.6, H + 4.2), (6.0, 5.4, 3.4)), 0.8))  # the hole
    for k in range(9):  # slabs of earth heaved up and tilted outward
        a = 2 * math.pi * k / 9 + rng.uniform(-0.2, 0.2)
        r = rng.uniform(7.6, 9.0)
        c = np.array([hx + r * math.cos(a), hy + r * math.sin(a) * 0.95, H + rng.uniform(2.6, 3.4)])
        tilt = rng.uniform(28, 48)
        R = rot_matrix(0, 0, math.degrees(a)) @ rot_matrix(0, tilt, 0)  # local x = outward, tilted up
        e = (rng.uniform(1.4, 1.9), rng.uniform(1.6, 2.3), 0.75)
        gops.append(("add", Displace(Box(c, e, 0.3, R), (lambda n: lambda X, Y, Z: 0.25 * n(X, Y, Z))(Noise3(0.7, 30 + k)), 0.3), 0.15))
        tn = R[:, 2]
        for g in range(3):  # grass tufts on the slab tops
            gp = c + R[:, 0] * rng.uniform(-0.8, 0.8) + R[:, 1] * rng.uniform(-1.2, 1.2) + tn * 0.65
            for b in range(4):
                bd = _n(tn + np.array([math.cos(b * 1.6 + g), math.sin(b * 1.6 + g), 0.0]) * 0.8)
                gops.append(("add", Cone(gp, gp + bd * rng.uniform(1.8, 2.6), rh(0.32), rh(0.26)), 0.03))
        for g in range(2):  # roots dangling from the torn inner edge
            rp = c - R[:, 0] * e[0] * 0.9 + R[:, 1] * rng.uniform(-1.2, 1.2) - tn * 0.4
            r1 = rp + np.array([-math.cos(a) * 0.5, -math.sin(a) * 0.5, -1.3])
            gops.append(("add", Cone(rp, r1, rh(0.4), rh(0.3)), 0.1))
            gops.append(("add", Cone(r1, r1 + np.array([0.3, 0.2, -0.9]), rh(0.3), rh(0.28)), 0.05))
    for k in range(16):  # clods thrown up round the rim
        a = rng.uniform(0, 2 * math.pi)
        r = rng.uniform(10.0, 13.5)
        c = np.array([hx + r * math.cos(a), hy + r * math.sin(a) * 0.9, H + rng.uniform(0.3, 1.0)])
        if np.hypot(c[0], c[1]) > 21.5:
            continue
        gops.append(("add", Displace(Ellipsoid(c, (rng.uniform(0.7, 1.3),) * 2 + (rng.uniform(0.5, 0.9),)), (lambda n: lambda X, Y, Z: 0.3 * n(X, Y, Z))(Noise3(0.8, k)), 0.35), 0.2))
    for yy in np.arange(-21.0, 22.0, 3.4):  # furrowed field rows (ridges), broken by the crater
        row = []
        for xx in np.linspace(-22, 22, 23):
            ok = math.hypot(xx, yy) < 21.6 and math.hypot(xx - hx, (yy - hy) / 0.9) > 12.0
            if ok:
                row.append(np.array([xx, yy + 0.25 * math.sin(xx * 0.4), T - 0.45]))
            elif len(row) > 1:
                _cone_chain(gops, row, 0.75, k=0.3)
                row = []
            else:
                row = []
        if len(row) > 1:
            _cone_chain(gops, row, 0.75, k=0.3)
    pc = np.array([-15.0, -8.0, T + 0.9])  # broken fence post lying down
    gops.append(("add", Box(pc, (0.9, 4.2, 0.9), 0.2, rot_matrix(0, 0, 35)), 0.0))
    gops.append(("sub", Box(pc + rot_matrix(0, 0, 35) @ np.array([0, 4.6, 0.5]), (1.2, 0.8, 1.2), 0.0, rot_matrix(30, 0, 35)), 0.1))  # splintered end
    for k in range(7):  # flattened wheat stalks
        a = math.radians(-20 + 8 * k)
        b = np.array([13.0 + 0.5 * k, -12.0 + 0.6 * k, T + 0.4])
        gops.append(("add", Cone(b, b + np.array([5.0 * math.cos(a), 5.0 * math.sin(a), 0.1]), rh(0.4), rh(0.3)), 0.05))
        gops.append(("add", Ellipsoid(b + np.array([5.6 * math.cos(a), 5.6 * math.sin(a), 0.2]), (0.9, 0.45, 0.45), rot_matrix(0, 0, math.degrees(a))), 0.1))
    # a dropped pitchfork: shaft, crosspiece, three tines
    s0, s1 = np.array([-15.2, -13.2, T + 0.55]), np.array([-4.6, -18.4, T + 0.55])
    gops.append(("add", Cone(s0, s1, rh(0.6)), 0.05))
    sd = _n(s1 - s0)
    sp = np.array([-sd[1], sd[0], 0.0])
    cross_c = s1 + sd * 0.4
    gops.append(("add", Cone(cross_c - sp * 1.5, cross_c + sp * 1.5, rh(0.5)), 0.1))
    for t in (-1.4, 0.0, 1.4):
        b = cross_c + sp * t
        gops.append(("add", Cone(b, b + sd * 3.4 + np.array([0, 0, 0.15]), rh(0.45), rh(0.4)), 0.1))
    gf = field_from_ops(gops, config.vox(0.11), pad=0.8)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    # cracks radiating out through the field from the crater
    cops = []
    for k in range(8):
        a = 2 * math.pi * k / 8 + rng.uniform(-0.25, 0.25)
        p = np.array([hx + 11.0 * math.cos(a), hy + 10.0 * math.sin(a), T])
        crack = [p]
        for s in range(6):
            a += rng.uniform(-0.45, 0.45)
            p = p + np.array([1.5 * math.cos(a), 1.5 * math.sin(a), 0.0])
            if math.hypot(p[0], p[1]) > 21.0:
                break
            crack.append(p)
        for i, (p0, p1) in enumerate(zip(crack[:-1], crack[1:])):
            w0 = config.fdm_pick(0.45, 0.6) * (1 - 0.1 * i)
            cops.append(("add", Cone(p0, p1, w0, w0 * 0.92), 0.1))
    cf = field_from_ops(cops, config.vox(0.11), pad=0.6)
    base, _ = textured_base(D, "earth", seed=seed)
    return (base - cf.to_manifold()) + gf.to_manifold() + m_body


def measure_height(m):
    """Top of the head above the base top (antennae excluded)."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ankheg.py",
#  "items": [
#   {"id": "detail:ankheg", "name": "Ankheg", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/ankheg.jpg", "hp": 39, "armor_class": 14, "challenge": 2.0, "stat_block": "Ankheg (SRD 5.1)", "engraved": "HP 39",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["acid", "slashing"],
#     "environment": ["desert", "forest", "grassland", "hills", "urban"],
#     "features": ["antennae", "burrowing", "carapace", "compound eyes", "mandibles", "six legs"],
#     "gear": ["fence post", "pitchfork"],
#     "pose": ["bursting from the ground"],
#     "race": ["ankheg"],
#     "role": ["burrower"],
#     "weapons": ["acid", "mandibles"]}}
#  ]}
# ///

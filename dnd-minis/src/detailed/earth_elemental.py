"""Earth Elemental (new monster, #661), Large, 50 mm base. A hulking giant of living rock surging
up out of the ground: the body rises from the waist out of a heaving mound of broken earth and
boulders, hunched forward with massive shoulders. Every part is built of cragged boulders laid in
strata, joined by deep crevices. A small head sits low between the shoulders under a slab brow,
with gem eyes in deep sockets and a cracked slit mouth. The right arm is raised high, the fist a
great clenched boulder; the left arm hammers down, its fist driven into the ground, which cracks
and throws up shards round it. Clusters of hexagonal crystals grow from the shoulders and the back.
Base: rocky with rubble and the broken ground. Engraved HP 126 (SRD 5.1 Earth Elemental).

Detail pass: the arms are a few large, angular slabs (`slab`: rounded boxes with cragged faces, each
twisted on its axis, with a thinner plate split off one face) stopping short of the joints, and
smaller set-back joint stones leave clear clefts at the shoulder, elbow and wrist; a deeper slab brow
and a slab jaw thrust forward, with bigger faceted gem eyes; strata partings traced round the trunk
where the boulders meet; a stronger impact: a bowl sunk into the ground round the planted fist, a
taller rim of tilted clods and larger shards thrown further out."""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Sphere, field_from_ops, rot_matrix
from detailed.elemental import Octa, _n, crystal_cluster, groove_cutter, ground_manifold, rock, tube_ops

META = {"name": "Earth Elemental", "diam": 50.0, "size": "L", "height": 44.0, "color": (150, 138, 122)}
TAGS = {"category": "monster", "race": "earth elemental", "creature_type": "elemental", "role": "brute",
        "weapons": ["fists"], "gear": [], "armor": "none",
        "features": ["rock body", "crystals", "gem eyes", "no legs"], "pose": "smashing"}


def strata(seed, cell=2.4):
    """Crag noise plus horizontal bedding layers."""
    from detailed.elemental import crag
    c = crag(seed, cell)
    return lambda X, Y, Z: c(X, Y, Z) + 0.12 * np.sin(Z * 1.5 + 0.8 * np.sin(X * 0.5 + Y * 0.4))


def boulder(c, radii, R=None, seed=1, amp=0.9):
    from detailkit.sdf import Displace
    return Displace(Ellipsoid(c, radii, R), strata(seed), amp)


def slab(c, half, R, seed, amp=0.45, rr=0.9):
    """A great angular slab of rock: a rounded box with broken, cragged faces."""
    from detailed.elemental import crag
    return Displace(Box(c, half, rr, R), crag(seed, 2.2), amp)


def limb_ops(pts, radii, seed, k=0.12):
    """A limb of a few large, distinct slabs (one per segment, each a little twisted on its axis and
    stopping short of the joint), with a smaller, set-back joint stone at the shoulder, elbow and
    wrist, so the joints read as clefts between the slabs instead of a stack of similar rocks."""
    ops = []
    for i in range(len(pts) - 1):
        a, b = np.asarray(pts[i], float), np.asarray(pts[i + 1], float)
        d = b - a
        L = np.linalg.norm(d)
        w = d / L
        yaw = math.degrees(math.atan2(w[1], w[0]))
        pitch = math.degrees(math.asin(np.clip(w[2], -1, 1)))
        R = rot_matrix(0, 0, yaw) @ rot_matrix(0, -pitch, 0) @ rot_matrix(18 + 25 * i, 0, 0)  # local x along the segment
        r = radii[i]
        ops.append(("add", slab((a + b) / 2, (L / 2 - r * 0.32, r * 0.98, r * 0.84), R, seed + i), k))
        # a second, thinner plate split off one face, for a broken, layered look
        ops.append(("add", slab((a + b) / 2 + R @ np.array([0.0, 0.0, r * 0.62]), (L / 2 - r * 0.6, r * 0.7, r * 0.42), R, seed + 20 + i, amp=0.3, rr=0.5), 0.15))
    for i, p in enumerate(pts):  # joint stones, smaller and set back, leaving a cleft round them
        rj = radii[min(i, len(radii) - 1)] * (0.66 if 0 < i < len(pts) - 1 else 0.6)
        ops.append(("add", rock(p, (rj, rj, rj * 0.95), seed=seed + 50 + i, amp=0.35, cell=1.2), 0.2))
    return ops


def build(seed=62):
    D = META["diam"]
    R, H, _ = base_dims(D)
    h = config.vox(0.147)
    g = H + 0.1
    ops = []
    # ---- the mound of broken earth the body rises from
    ops.append(("add", boulder((0, 1.0, g + 1.0), (14.0, 12.0, 5.0), seed=seed), 0.0))
    for i, (x, y, z, rx, ry, rz) in enumerate([(-10.5, 7.0, g + 2.0, 4.2, 3.6, 3.0), (9.0, 9.0, g + 2.4, 4.6, 3.8, 3.2),
                                              (-12.0, -4.0, g + 1.6, 3.4, 3.0, 2.6), (3.0, 12.5, g + 1.4, 3.6, 2.8, 2.4),
                                              (-4.0, -9.5, g + 1.4, 3.0, 2.6, 2.2), (6.0, -8.5, g + 1.2, 2.8, 2.4, 2.0)]):
        ops.append(("add", rock((x, y, z), (rx, ry, rz), rot_matrix(0, 0, 25 * i), seed=seed + 10 + i, amp=0.7), 0.4))
    # ---- waist, belly, chest: hunched forward
    ops.append(("add", boulder((0, 0.8, g + 9.5), (8.2, 6.6, 5.5), seed=seed + 1), 1.2))
    ops.append(("add", boulder((0, -0.4, g + 17.0), (9.4, 7.0, 5.8), rot_matrix(-10, 0, 0), seed=seed + 2), 1.0))
    ops.append(("add", boulder((0, -1.8, g + 24.5), (11.0, 7.6, 6.4), rot_matrix(-16, 0, 0), seed=seed + 3), 1.0))
    ops.append(("add", boulder((0, 2.6, g + 28.0), (8.0, 5.6, 4.6), rot_matrix(-25, 0, 0), seed=seed + 4), 1.0))  # hump
    # shoulders: big boulders above the chest
    sh = {-1: np.array([-10.6, -1.6, g + 28.6]), 1: np.array([10.6, -0.6, g + 27.2])}
    for sx, c in sh.items():
        ops.append(("add", boulder(c, (5.6, 5.4, 4.8), rot_matrix(0, sx * 18, 0), seed=seed + 5 + sx), 0.9))
    # ---- head, low and forward between the shoulders
    hc = np.array([0.0, -7.2, g + 30.4])
    ops.append(("add", boulder(hc, (3.6, 3.4, 3.6), seed=seed + 7, amp=0.45), 0.9))
    ops.append(("add", slab(hc + (0, -2.9, 2.1), (4.8, 2.3, 1.15), rot_matrix(22, 0, 0), seed + 8, amp=0.3, rr=0.5), 0.25))  # slab brow, jutting deep over the eyes
    ops.append(("add", slab(hc + (0, -3.6, -2.8), (3.8, 3.0, config.fdm_pick(1.55, 2.0)), rot_matrix(-12, 0, 0), seed + 9, amp=0.3, rr=0.55), 0.25))  # jutting slab jaw, thrust forward
    for sx in (-1, 1):
        ops.append(("add", rock(hc + (sx * 2.6, -2.2, -1.6), (1.1, 1.5, 1.4), seed=seed + 10 + sx, amp=0.25), 0.3))  # jaw hinges
    # ---- right arm raised high, fist clenched overhead
    arm_r = [sh[-1] + (-1.5, 0, 0.8), (-16.5, -3.0, g + 34.0), (-17.0, -6.0, g + 41.0)]
    ops += limb_ops(arm_r, [3.6, 3.2], seed + 20)
    fr = np.array([-16.0, -7.0, g + 44.6])
    ops.append(("add", boulder(fr, (4.4, 4.2, 4.0), rot_matrix(0, -10, 20), seed=seed + 23), 0.9))
    for i in range(4):  # knuckles across the front of the fist
        ops.append(("add", rock(fr + (-2.4 + 1.6 * i, -3.4, 1.2 - 0.3 * abs(i - 1.5)), (1.0, 1.0, 1.1), seed=seed + 30 + i, amp=0.2), 0.35))
    # ---- left arm hammering down, the fist driven into the ground
    arm_l = [sh[1] + (1.5, 0, 0.5), (17.0, -2.0, g + 20.0), (18.0, -6.5, g + 10.5)]
    ops += limb_ops(arm_l, [3.4, 3.1], seed + 40)
    fl = np.array([18.0, -8.5, g + 4.4])
    ops.append(("add", boulder(fl, (4.3, 4.3, 4.0), rot_matrix(0, 10, -20), seed=seed + 43), 0.9))
    for i in range(4):
        ops.append(("add", rock(fl + (2.6 - 1.6 * i, -3.2, -0.6 - 0.3 * abs(i - 1.5)), (1.0, 1.0, 1.1), seed=seed + 50 + i, amp=0.2), 0.35))
    f = field_from_ops(ops, h, pad=2.0)
    # ---- face: deep sockets with gem eyes, cracked slit mouth
    for sx in (-1, 1):
        e = hc + (sx * 1.65, -3.9, 0.5)
        f.sub(Ellipsoid(e, (1.55, 2.2, 1.15)), k=0.25)
        f.add(Octa(e + (0, 1.0, 0), 1.5, rot_matrix(20, 35, 10 * sx)), k=0.15)  # big faceted gem eye, set into the back of the socket
    my = config.fdm_pick(0.0, 0.5)  # FDM: the slit sits further back, so no thin lip is left on the jaw slab
    f.sub(Cone(hc + (-2.2, -5.6 + my, -1.3), hc + (2.2, -5.4 + my, -1.6), config.fdm_pick(0.5, 0.6)), k=0.2)  # slit mouth above the jutting jaw
    # ---- crevices: a few deep cracks across the chest and arms
    for a, b in [((-6.0, -9.5, g + 26.0), (-1.0, -9.0, g + 20.5)), ((2.0, -9.2, g + 25.5), (6.5, -8.2, g + 19.5)),
                 ((-3.0, -8.0, g + 15.0), (4.0, -8.2, g + 13.5)), ((-17.5, -6.6, g + 37.0), (-16.0, -6.0, g + 34.5))]:
        a, b = np.asarray(a), np.asarray(b)
        m = (a + b) / 2 + np.array([0.6, 0, 0.4])
        for p0, p1 in ((a, m), (m, b)):
            s0 = f.surface_point(p0 + (0, 6.0, 0), (0, -1, 0), t_max=12.0)
            s1 = f.surface_point(p1 + (0, 6.0, 0), (0, -1, 0), t_max=12.0)
            if s0 is not None and s1 is not None:
                f.sub(Cone(s0, s1, config.fdm_pick(0.35, 0.45)), k=0.15)
    # ---- strata breaks: clear horizontal partings where the belly, chest and hump boulders meet,
    # traced round the trunk on its surface
    for zb, yc in ((g + 13.0, 0.4), (g + 20.8, -1.0)):
        ring = []
        for a in np.linspace(0, 2 * math.pi, 37):
            dv = np.array([math.cos(a), math.sin(a), 0.03 * math.sin(3 * a)])
            q = f.surface_point(np.array([0.0, yc, zb]), dv, t_max=14.0)
            if q is not None and abs(q[0]) < 9.5:
                ring.append(q)
            else:
                ring.append(None)
        for q0, q1 in zip(ring[:-1], ring[1:]):
            if q0 is not None and q1 is not None and np.linalg.norm(q1 - q0) < 3.0:
                f.sub(Cone(q0, q1, config.fdm_pick(0.42, 0.5)), k=0.15)
    # ---- crystal clusters on the shoulders and the back
    rng = np.random.default_rng(seed)
    for c, nrm in [(sh[-1] + (-1.0, 2.0, 4.0), (-0.4, 0.3, 1.0)), (sh[1] + (1.4, 2.4, 3.8), (0.5, 0.4, 1.0)),
                   ((0, 4.8, g + 31.0), (0, 0.7, 1.0)), ((-4.5, 6.0, g + 24.0), (-0.4, 1.0, 0.5))]:
        top = f.surface_point(np.asarray(c, float) - _n(nrm) * 4.0, _n(nrm), t_max=12.0)
        if top is None:
            continue
        for op, p, k in crystal_cluster(top, nrm, rng, n=4, L=(3.2, 5.6), r=(0.85, 1.2)):
            f.apply(p, op, k)
    def project(pts, toward):
        """Points pulled onto the surface along -toward (cast from outside, inward)."""
        out = []
        for q in pts:
            o = np.asarray(q, float) - _n(toward) * 5.0
            s_ = f.surface_point(o, _n(toward), t_max=12.0)
            if s_ is not None:
                out.append(s_)
        return out

    def surf_path(pts, normal_fn):
        out = []
        for q in pts:
            nv = _n(normal_fn(np.asarray(q, float)))
            hit = f.surface_point(np.asarray(q, float) - nv * 6.0, nv, t_max=14.0)
            if hit is not None:
                out.append(hit)
        return out
    radial = lambda q: np.array([q[0], q[1], 0.0]) + np.array([0, 0, 0.001])
    # ore veins: raised mineral seams running across the chest, belly and right arm
    for path in ([(-7.0, -8.0, g + 25.5), (-3.0, -9.0, g + 22.5), (1.5, -8.5, g + 23.5), (6.0, -7.0, g + 21.0)],
                 [(-5.0, -7.5, g + 14.0), (0.0, -8.0, g + 16.5), (4.5, -7.0, g + 13.5)],
                 [(-16.0, -4.5, g + 31.0), (-17.5, -6.0, g + 35.0), (-17.4, -7.0, g + 38.5)]):
        pts = surf_path(path, radial)
        if len(pts) >= 2:
            for op, p_, k in tube_ops(pts, config.fdm_pick(0.38, 0.55), config.fdm_pick(0.32, 0.5), n=5, k=0.1):
                f.apply(p_, op, k)
    # moss in the crevices: cushions of small lumps where boulders meet
    rng2 = np.random.default_rng(seed + 7)
    for c in [(-8.0, -5.5, g + 21.0), (8.0, -5.0, g + 20.0), (-6.0, -4.5, g + 13.0), (6.5, -3.0, g + 12.5),
              (-12.5, -2.0, g + 24.5), (12.0, -1.0, g + 23.5), (0.0, 7.5, g + 19.0), (-9.0, 4.0, g + 6.0)]:
        hit = surf_path([c], radial)
        if not hit:
            continue
        for _ in range(16):
            q = hit[0] + rng2.normal(0, 0.6, 3) * np.array([1, 1, 0.6])
            f.add(Sphere(q, rng2.uniform(0.45, 0.65) if not config.FDM else rng2.uniform(0.55, 0.75)), k=0.3)
    # roots: torn from the earth, clinging to the waist and trailing down over the mound
    for a0 in (-2.4, -0.9, 0.6, 2.2):
        pts = []
        for t in np.linspace(0, 1, 12):
            z = g + 12.5 - 10.5 * t
            a = a0 + 0.5 * t + 0.12 * math.sin(7 * t)
            hit = f.surface_point(np.array([0.0, 0.0, z]), (math.cos(a), math.sin(a), 0.0), t_max=22.0)
            if hit is not None:
                pts.append(hit + np.array([math.cos(a), math.sin(a), 0.0]) * 0.15)
        steps = [np.linalg.norm(q1 - q0) for q0, q1 in zip(pts[:-1], pts[1:])]
        keep = [pts[0]] + [q1 for q0, q1 in zip(pts[:-1], pts[1:]) if np.linalg.norm(q1 - q0) < 4.0]
        pts = keep
        if len(pts) >= 5:
            for op, p_, k in tube_ops(pts, config.r_haft(0.6), config.r_haft(0.45), n=3, k=0.2):
                f.apply(p_, op, k)
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    # ---- ground: shards thrown up round the impact, rubble
    gops = []
    for i, a in enumerate(np.linspace(0, 2 * math.pi, 7, endpoint=False)):
        c = fl[:2] + 7.4 * np.array([math.cos(a), math.sin(a)])
        if np.hypot(*c) > 21.5:
            c = c * 21.5 / np.hypot(*c)
        d = _n((math.cos(a), math.sin(a), 1.4))
        gops.append(("add", rock((c[0], c[1], H + 0.9) + d * 1.2, (2.2, 1.1, 1.9),
                                 rot_matrix(0, 0, math.degrees(a)) @ rot_matrix(0, -35, 0), seed=seed + 60 + i, amp=0.35), 0.2))
    crater = []
    for a in np.linspace(0, 2 * math.pi, 22, endpoint=False):
        q = np.array([fl[0] + 5.6 * math.cos(a), fl[1] + 5.6 * math.sin(a)])
        if np.hypot(*q) < 22.4:
            crater.append((q, a))
    for i, (q, a) in enumerate(crater):  # raised rim of heaved earth and clods round the impact
        gops.append(("add", rock((q[0], q[1], H + 0.4), (1.8, 1.4, 1.7), rot_matrix(0, 0, math.degrees(a)) @ rot_matrix(0, -20, 0), seed=seed + 80 + i, amp=0.4, cell=1.0), 0.6))
    for (x, y, rx, ry, rz) in [(-17.0, 12.0, 2.2, 1.8, 1.4), (-18.5, -8.0, 1.6, 1.4, 1.1), (8.0, 19.0, 1.8, 1.5, 1.1),
                               (-6.0, -18.0, 1.4, 1.2, 0.9), (17.0, 11.0, 1.3, 1.1, 0.8)]:
        gops.append(("add", rock((x, y, H - 0.3), (rx, ry, rz), seed=abs(int(x * 7 + y)) + 5), 0.3))
    base, _ = textured_base(D, "rocky", seed=seed)
    # cracks radiating from the impact, cut into the base top
    cops = []
    for a in np.linspace(0.3, 2 * math.pi + 0.3, 6, endpoint=False):
        p0 = np.array([fl[0], fl[1], H + 0.2])
        p1 = p0 + np.array([math.cos(a), math.sin(a), 0]) * 9.0
        if np.hypot(*p1[:2]) > 22.0:
            p1[:2] *= 22.0 / np.hypot(*p1[:2])
        cops.append((p0, p1, 0.55, 0.25))
    cracks = groove_cutter(cops)
    # the impact bowl, sunk into the ground round the planted fist
    bowl = field_from_ops([("add", Ellipsoid((fl[0], fl[1], H + 0.3), (5.0, 5.0, 1.1)), 0.0)], config.vox(0.15), pad=0.5)
    base = base - bowl.to_manifold()
    m = (base - cracks) + ground_manifold(gops, config.vox(0.12), H - 0.7) + m_body
    parts = m.decompose()
    if len(parts) > 1:  # drop zero-volume slivers the crack cutter can leave on the rocky top
        from manifold3d import Manifold, OpType
        m = Manifold.batch_boolean([q for q in parts if q.volume() > 0.05], OpType.Add)
    return m


def measure_height(m):
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/earth_elemental.py",
#  "items": [
#   {"id": "detail:earth_elemental", "name": "Earth Elemental", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/earth_elemental.jpg", "hp": 126, "armor_class": 17, "challenge": 5.0, "stat_block": "Earth Elemental (SRD 5.1)", "engraved": "HP 126",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["bludgeoning"],
#     "environment": ["laboratory", "plane-of-earth", "underdark"],
#     "features": ["crystals", "gem eyes", "no legs", "rock body"],
#     "immunity": ["poison"],
#     "pose": ["smashing"],
#     "race": ["earth elemental"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["brute"],
#     "vulnerability": ["thunder"],
#     "weapons": ["fists"]}}
#  ]}
# ///

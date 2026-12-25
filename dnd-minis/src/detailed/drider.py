"""Drider, Large, 50 mm base: a cursed elf fused at the waist to the body of a giant spider, rearing up on
its eight legs over a web-strung cavern floor. The upper body is lean and armoured, a curved blade drawn
back in the right hand, a ball of shadow-fire raised in the left.
Long hair streams back from a narrow, sharp-featured face with pointed ears.

Spider body: a domed cephalothorax with an eye cluster at the front edge under the waist, a narrow
pedicel and a large ovoid abdomen carrying the giant spider's dorsal relief (`giant_spider._abdomen_relief`:
a raised heart mark, sigilla dimples and chevron ridges, deepened here) under a pile of combed hair
(`_abdomen_hair`), with spinnerets. Eight legs posed by forward kinematics (`giant_spider._limb_points`,
the tips solved onto the floor) built with the giant spider's leg kit (`_limb_ops`): seamless podomeres
pinched into hinge joints, carrying combed setae, with raked macrosetae rows (`_spines`). Upper body on
the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`, no legs) at 1.5x scale so the elf
torso dominates, its hips flaring smoothly down into the front of the cephalothorax; a studded leather
jerkin, bracers, a fist on the scimitar (`bandit_captain.scimitar_ops`), and the left hand raised with an
orb of shadow-fire balanced on its fingertips, flame tongues curling off it. Face: sharp elf features:
angled brows, high cheekbones, a narrow pointed chin and long ears swept back; hair with a centre
parting, swept down either side and streaming back in 13 locks.

Base (rocky): a cavern floor with an orb-and-sheet web slung between two rocks (radial and spiral
threads round a raised hub, matted silk filling its inner panels), guy lines between the other rocks
and a wrapped victim cocoon.

Engraved HP 123 (SRD 5.1 Drider).

Conventions: millimetres, Z up, the drider faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops
from detailed.bandit_captain import scimitar_ops
from detailed.canine import _n
from detailed.giant_spider import _abdomen_hair, _abdomen_relief, _limb_ops, _limb_points, _spines
from detailed.human import arm_ops, fist_ops, head_ops, open_hand_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops

META = {"name": "Drider", "diam": 50.0, "size": "L", "height": 50.0, "color": (70, 64, 80)}
TAGS = {"category": "monster", "race": "drider", "creature_type": "monstrosity", "role": "skirmisher",
        "weapons": ["scimitar", "bite"], "gear": ["scimitar"], "armor": "leather",
        "features": ["spider body", "eight legs", "pointed ears", "long hair", "webs"], "pose": "rearing, blade drawn back"}
HEAD_TOP = None


def build(seed=1123):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.13)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    rh = config.r_haft
    ceph = np.array([0.0, 1.0, Z(9.5)])
    abd = np.array([0.0, 10.5, Z(10.5)])
    amp = config.fdm_pick(0.07, 0.06)  # setae groove depth
    hair = Noise3(0.7, seed + 3)
    rel = _abdomen_relief(abd)
    ahair = _abdomen_hair(abd, Noise3(0.9, seed + 7), amp * 1.3)
    ops = [("add", Ellipsoid(ceph, (4.4, 5.0, 2.8)), 0.0),
           ("add", Cone(ceph + np.array([0, 3.8, 0.4]), abd - np.array([0, 5.0, 0.6]), 1.6, 1.8), 0.6),  # pedicel
           ("add", Displace(Ellipsoid(abd, (5.6, 7.0, 5.0)), lambda X, Y, Z: 1.25 * rel(X, Y, Z) + ahair(X, Y, Z), 0.5), 0.8)]  # hairy abdomen: heart mark, sigilla, chevrons
    # spinnerets
    for sx in (-1, 1):
        ops.append(("add", Cone(abd + np.array([sx * 0.6, 6.4, -1.6]), abd + np.array([sx * 0.9, 7.8, -2.4]), 0.6, rf(0.4)), 0.2))
    # ---- legs
    hips = ((-3.0, -55.0, -5.0, 0.95), (-1.0, -22.0, -3.0, 0.9), (1.0, 16.0, 3.0, 0.86), (3.0, 48.0, 4.0, 1.0))
    lens0 = [1.2, 0.8, 7.4, 2.4, 6.0, 6.4, 2.6]
    elevs = [-10.0, 22.0, 52.0, 6.0, -30.0]
    ground = H + 0.45
    feet = []
    for s in (-1, 1):
        for i, (hy, yaw, ystep, sc) in enumerate(hips):
            hip = ceph + np.array([s * 3.4, hy, -0.9])
            k = sc
            while True:
                lens = [L * k for L in lens0]
                lens[0], lens[1] = lens0[0], lens0[1]
                pts = _limb_points(hip, s, yaw, ystep, lens, elevs, ground)
                if max(np.hypot(*p[:2]) for p in pts) <= R_top - 1.6:
                    break
                k *= 0.97
            fr = 1.0 if i < 2 else 0.95
            # podomeres pinched at hinge joints, carrying combed setae (the giant spider's leg kit)
            rj = [1.3 * fr, 1.15 * fr, 1.02 * fr, 1.04 * fr, 0.98 * fr, 0.78 * fr, 0.58, rh(0.45)]
            mids = [(1.38 * fr, 0.5), (1.1 * fr, 0.5), (1.32 * fr, 0.38), (1.14 * fr, 0.5), (1.02 * fr, 0.35),
                    (0.72 * fr, 0.3), (0.56, 0.25)]
            _limb_ops(ops, pts, rj, mids, hair, amp)
            ops.append(("add", Ellipsoid(hip, (1.3, 1.3, 1.0)), 0.45))

            def r_of(j, rj=rj, mids=mids):
                return lambda t: rj[j] + (rj[j + 1] - rj[j]) * t + (mids[j][0] - rj[j]) * math.sin(math.pi * t) * 0.6
            if not config.FDM:  # macrosetae: a dorsal femoral spine, ventro-lateral rows on tibia and metatarsus
                _spines(ops, pts[2], pts[3], r_of(2), rng, (0.0,), 1, 0.8, 0.45, 0.6, rake=0.25)
                _spines(ops, pts[4], pts[5], r_of(4), rng, (-2.2, 2.2), 3, 0.9, 0.25, 0.85)
                _spines(ops, pts[5], pts[6], r_of(5), rng, (-2.2, 2.2), 2, 0.75, 0.15, 0.6)
            else:
                _spines(ops, pts[4], pts[5], r_of(4), rng, (-1.8, 1.8), 2, 1.1)
            ops.append(("add", Ellipsoid(pts[-1] + np.array([0, 0, -0.05]), (0.65, 0.65, 0.45)), 0.1))
            feet.append(pts[-1])
    # ---- the upper body rising from the front of the cephalothorax
    pose = {"scale": 1.5, "pelvis": (0.0, -2.4, Z(14.0)), "pelvis_rot": (-8, 0, 0), "chest_rot": (-6, 0, -14),
            "head_rot": (4, 0, 12), "span_mul": 0.92, "head_scale": 1.0,
            "ankle": {-1: (-1.0, -2.6, Z(5.0)), 1: (1.0, -2.6, Z(5.0))},
            "hand": {-1: (-10.0, 3.5, Z(37.5)), 1: (5.8, -14.5, Z(28.5))},
            "elbow_pole": {-1: (-1.0, 0.6, -0.3), 1: (0.6, 0.0, -1.0)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    ops += torso_ops(J, belly=-0.5, chest_mul=0.95)
    ops.append(("add", Ellipsoid(J["pelvis"] + np.array([0, 0.6, -1.4]), np.array([2.6, 2.4, 2.4]) * s, Rp), 1.2))  # waist into the body
    for t in (0.35, 0.7):  # a smooth flare from the hips down into the cephalothorax
        q = J["pelvis"] * (1 - t) + (ceph + np.array([0, -1.5, 1.2])) * t
        ops.append(("add", Ellipsoid(q, np.array([3.2 + 1.2 * t, 3.0 + 1.0 * t, 2.2]), np.eye(3)), 1.4))
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.0, bare_forearm=False)
    hb, hd, P = head_ops(J, ears=True, hair=None, jaw=0.9)
    ops += hb
    det += hd
    # scimitar drawn back in the right fist, open left hand thrust forward
    hc = J[("hand", -1)]
    bax = _n(np.array([0.5, 0.6, 0.6]))
    fb, fd = fist_ops(hc, bax, _n(np.array([-1.0, 0.2, 0.1])), s=s * 0.95, rh=0.5)
    ops += fb
    det += fd
    ops += scimitar_ops(hc, bax, np.array([0.0, -1.0, 0.3]), 11.0, s * 0.95)
    lh = J[("hand", 1)]
    fwd_l = _n(lh - J[("elbow", 1)])
    ops += open_hand_ops(lh, fwd_l, np.array([0, 0.0, 1.0]), s=s, spread=1.5)  # palm up, cupping a spell
    orb = lh + fwd_l * 3.2 + np.array([0, -0.6, 1.4])
    ops.append(("add", Sphere(orb, 2.1), 0.3))  # an orb of shadow-fire balanced on the fingertips
    ops.append(("add", Cone(lh + fwd_l * 1.6, orb, 0.8, 1.2), 0.5))
    for j in range(5):  # short flame tongues licking up off it, curling one way
        a0 = j * 2 * math.pi / 5 + 0.3
        b0 = orb + np.array([math.cos(a0) * 1.3, math.sin(a0) * 1.3, 1.4])
        b1 = b0 + np.array([math.cos(a0 + 1.2) * 0.6, math.sin(a0 + 1.2) * 0.6, 0.9])
        b2 = b1 + np.array([math.cos(a0 + 2.2) * 0.4, math.sin(a0 + 2.2) * 0.4, 0.6])
        ops += bezier_tube_ops(b0, b1, b2, 0.8, rf(0.3), n=6, k=0.2)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(52.0)), h)
    f.apply_ops(ops)
    for op, p, k in det:
        f.apply(p, op, k)
    hs, Rh = J["hs"], J["Rh"]
    # ---- jerkin, studs, bracers, belt over the waist seam
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    f.add(Ellipsoid(Pc((0, -0.3, 0.2)), np.array([3.0, 2.2, 3.0]) * s, Rc), k=0.4)
    for zz in (1.6, 0.4, -0.8, -2.0):
        for xx in (-1.8, -0.6, 0.6, 1.8):
            tp = f.surface_point(Pc((xx, 0, zz)), _n(Rc @ np.array([0, -1.0, 0])), t_max=6.0)
            if tp is not None:
                f.add(Sphere(tp, rf(0.3)), k=0.05)
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        f.add(Cone(el + (wr - el) * 0.4, wr, 0.75 * s, 0.68 * s), k=0.12)
    # ---- face: sharp elf features (angled brows, high cheekbones, narrow pointed chin, long swept ears)
    for sx in (-1, 1):
        f.add(Cone(P((sx * 0.2, -2.05, 0.38)), P((sx * 1.15, -1.85, 0.62)), 0.2 * hs, 0.14 * hs), k=0.12)  # brow, angled up
        f.add(Ellipsoid(P((sx * 1.0, -1.7, -0.3)), np.array([0.42, 0.32, 0.24]) * hs, Rh), k=0.2)  # high cheekbones
        e0 = P((sx * 1.95, 0.3, -0.1))
        f.add(Cone(e0, P((sx * 2.6, 1.7, 0.85)), rf(0.36), rf(0.3)), k=0.15)  # long ear tip swept back
    f.add(Ellipsoid(P((0, -1.95, -2.05)), np.array([0.45, 0.4, 0.4]) * hs, Rh), k=0.2)  # narrow pointed chin
    f.add(Ellipsoid(P((0, 0.45, 0.6)), np.array([2.05, 2.3, 2.0]) * hs, Rh), k=0.3)  # hair cap
    f.sub(Cone(P((0, -1.6, 2.4)), P((0, 1.3, 2.4)), 0.22 * hs, 0.16 * hs), k=0.08)  # a centre parting
    for sx in (-1, 1):  # the hair swept down from it either side in two soft waves
        f.add(Ellipsoid(P((sx * 0.9, -0.6, 2.0)), np.array([0.7, 1.4, 0.35]) * hs, Rh @ _ry(sx * 30)), k=0.3)
        f.add(Ellipsoid(P((sx * 1.6, -0.2, 1.3)), np.array([0.5, 1.4, 0.4]) * hs, Rh @ _ry(sx * 55)), k=0.3)
    for j in range(13):
        a = -1.3 + 2.6 * j / 12
        root = P((1.65 * math.sin(a), 1.0, 0.95 - 0.3 * abs(a)))
        flow = np.array([1.0 * math.sin(a) + 1.0, 6.0 + rng.uniform(0, 1.4), -3.0 - rng.uniform(0, 1.8)])
        f.apply_ops(bezier_tube_ops(root, root + flow * 0.5 + np.array([0, 0, 0.8]), root + flow, rf(0.45), rf(0.3), n=10, k=0.2))
    # ---- spider details: eye cluster under the waist
    for j, (x, z) in enumerate(((-1.4, 0.4), (1.4, 0.4), (-0.6, 0.9), (0.6, 0.9), (-2.2, 0.0), (2.2, 0.0))):
        q = f.surface_point(ceph + np.array([x, -2.0, z + 0.4]), np.array([0, -1.0, 0.2]), t_max=6.0)
        if q is not None:
            f.add(Sphere(q, 0.45 if j < 4 else 0.35), k=0.05)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=6.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    # ---- cavern floor: rocks, web strands anchored between them, a wrapped cocoon
    gops = []
    rocks = [np.array([-16.0, -12.0, Z(0.5)]), np.array([17.0, -9.0, Z(0.5)]), np.array([-15.0, 14.0, Z(0.5)]), np.array([14.0, 16.0, Z(0.5)])]
    for c in rocks:
        gops.append(("add", Ellipsoid(c, (2.6, 2.2, 2.4)), 0.3))
    t_web = rf(config.fdm_pick(0.34, 0.5))
    for a, b in ((0, 1), (1, 3)):  # sagging guy lines between rocks
        p0, p1 = rocks[a] + np.array([0, 0, 1.8]), rocks[b] + np.array([0, 0, 1.8])
        mid = (p0 + p1) / 2 + np.array([0, 0, -1.6])
        gops += bezier_tube_ops(p0, mid, p1, t_web, t_web, n=12, k=0.05)
    # an orb-and-sheet web slung between the two left-hand rocks, its hub raised, anchored to the floor
    hub = np.array([-18.2, 1.0, Z(3.6)])
    anchors = [rocks[0] + np.array([0.4, 1.4, 1.6]), np.array([-15.0, -3.5, Z(0.2)]), np.array([-19.6, -5.5, Z(0.2)]),
               np.array([-21.0, 0.5, Z(0.2)]), np.array([-19.8, 7.0, Z(0.2)]), rocks[2] + np.array([0.0, -1.5, 1.6]),
               np.array([-15.5, 5.5, Z(0.2)])]
    order = [0, 2, 3, 4, 5, 6, 1]  # around the hub
    for an in anchors:  # radial threads
        mid = (hub + an) / 2 + np.array([0, 0, -0.5])
        gops += bezier_tube_ops(hub, mid, an, t_web, t_web, n=8, k=0.06)
    for fr_ in (0.25, 0.45, 0.65, 0.85):  # spiral threads joining the radials
        ring = [hub + (anchors[i] - hub) * fr_ + np.array([0, 0, -0.5 * 4 * fr_ * (1 - fr_)]) for i in order]
        for q0, q1 in zip(ring, ring[1:] + ring[:1]):
            gops.append(("add", Cone(q0, q1, t_web * 0.95, t_web * 0.95), 0.05))
    gops.append(("add", Ellipsoid(hub, (0.9, 0.9, 0.6)), 0.15))  # dense silk at the hub
    for i0, i1 in zip(order, order[1:] + order[:1]):  # a sheet of matted silk filling the web's inner panels
        a0, a1 = hub + (anchors[i0] - hub) * 0.25, hub + (anchors[i1] - hub) * 0.25
        c = (hub + a0 + a1) / 3
        nrm = _n(np.cross(a0 - hub, a1 - hub))
        x = _n(((a0 + a1) / 2) - hub)
        y = _n(np.cross(nrm, x))
        w = np.linalg.norm(a1 - a0) * 0.33
        L = np.linalg.norm((a0 + a1) / 2 - hub) * 0.55
        gops.append(("add", Box(c, (L, w, t_web * 0.9), t_web * 0.85, np.stack([x, y, nrm], 1)), 0.1))
    cc = np.array([19.3, 3.0, Z(1.2)])
    gops.append(("add", Ellipsoid(cc, (2.0, 4.0, 1.6), _rz(9)), 0.2))  # a wrapped victim cocoon
    for j in range(7):
        q = cc + _rz(9) @ np.array([0, -3.2 + 1.05 * j, 0])
        gops.append(("add", _torus(q, _rz(9) @ np.array([0, 1.0, 0]), 1.65 - 0.25 * abs(j - 3) ** 1.2 * 0.6, 0.3), 0.05))
    ground_f = field_from_ops(gops, config.vox(0.12), pad=0.8)
    Xg, Yg, Zg = ground_f.grid()
    ground_f.d = np.maximum(ground_f.d, (H - 0.6) - np.broadcast_to(Zg, ground_f.d.shape)).astype(np.float32)
    ground_f.d = np.maximum(ground_f.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground_f.to_manifold() + m_fig


def _torus(c, n, R, r):
    from detailed.folk import Torus
    return Torus(c, n, R, r)


def _ry(deg):
    a = math.radians(deg)
    return np.array([[math.cos(a), 0, math.sin(a)], [0, 1.0, 0], [-math.sin(a), 0, math.cos(a)]])


def _rz(deg):
    a = math.radians(deg)
    return np.array([[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1.0]])


def measure_height(m):
    """Crown of the head above the base top (blade and hair excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/drider.py",
#  "items": [
#   {"id": "detail:drider", "name": "Drider", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/drider.jpg", "hp": 123, "armor_class": 19, "challenge": 6.0, "stat_block": "Drider (SRD 5.1)", "engraved": "HP 123",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "poison", "slashing"],
#     "environment": ["feywild", "ruins", "underdark"],
#     "features": ["eight legs", "long hair", "pointed ears", "spider body", "webs"],
#     "gear": ["scimitar"],
#     "pose": ["rearing, blade drawn back"],
#     "race": ["drider"],
#     "role": ["skirmisher"],
#     "weapons": ["bite", "scimitar"]}}
#  ]}
# ///

"""Barbed Devil, Medium, 25 mm base: a wiry fiend bristling with hooked thorns, stalking forward with a
ball of hellfire flaring off its raised right palm and its left claw raking low.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), sinewy, with pectorals,
abdominal blocks, ribs and forearm tendons (resin), three-clawed feet. Barbs: hooked wedge thorns (`thorn`:
a wide flat base tapering in three curving segments to a printable point) down the spine, over the back and
on the limbs. Head: slanted eyes, a hooked nose, a grin of long needle teeth, swept-back horns, pointed ears,
a crest of spines. Tail: thorns alternating side, top and side, and a flat barbed arrowhead. Hellfire: a
roiling ball with tongues of flame (`flameskull.lick`).

Base (rocky): hellstone with glowing fissures, brimstone lumps and a jet of flame from a crack.

Engraved HP 110 (SRD 5.1 Barbed Devil).

Conventions: millimetres, Z up, the devil faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import FlatCone
from detailed.membrane import Slab
from detailed.canine import _n, _tip
from detailed.flameskull import lick
from detailed.ghoul import _hand
from detailed.human import arm_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops

META = {"name": "Barbed Devil", "diam": 25.0, "size": "M", "height": 25.0, "color": (150, 58, 46)}
TAGS = {"category": "monster", "race": "barbed devil", "creature_type": "fiend", "role": "skirmisher",
        "weapons": ["claws", "tail", "hellfire"], "gear": [], "armor": "none",
        "features": ["barbs", "spines", "horns", "barbed tail", "needle teeth", "hellfire"], "pose": "crouched stalk, claw raised"}
HEAD_TOP = None


def _cubic(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


def build(seed=6606):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.085, 0.092))  # coarser on FDM, whose 1 mm floor hides nothing finer
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.95, "pelvis": (0.0, 1.6, Z(11.2)), "pelvis_rot": (14, 0, 6), "chest_rot": (24, 0, 10),
            "head_rot": (-30, 0, -10), "span_mul": 0.95, "head_scale": 1.02,
            "ankle": {-1: (-2.6, 4.6, Z(2.0)), 1: (2.6, -2.6, Z(2.0))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "knee_pole": {-1: (-0.3, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "hand": {-1: (-6.6, -3.0, Z(22.0)), 1: (5.0, -8.0, Z(9.0))},
            "elbow_pole": {-1: (-1.0, 0.4, -0.6), 1: (0.8, 0.3, 0.0)}}
    J = solve_pose(pose)
    s = J["s"]
    ops = torso_ops(J, belly=-0.6, chest_mul=0.92)
    det = []
    Rc0 = J["Rc"]
    Pc = lambda q: J["chest"] + Rc0 @ (np.asarray(q, float) * s)  # noqa: E731
    for sx in (-1, 1):  # wiry musculature: pectorals, abdominal blocks, serratus
        ops.append(("add", Ellipsoid(Pc((sx * 1.4, -1.35, 0.75)), np.array([1.3, 0.62, 0.9]) * s, Rc0), 0.35))
        for r_ in range(3):
            ops.append(("add", Ellipsoid(Pc((sx * 0.52, -1.55, -1.0 - 0.78 * r_)), np.array([0.46, 0.3, 0.36]) * s, Rc0), 0.18))
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.88, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.88)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        g = Z(0.0)
        heel = an + np.array([0, 0, -0.6])
        ball = np.array([an[0], an[1], g + 0.55]) + tf * 2.2
        ops += [("add", Cone(heel, ball, 0.7, 0.6), 0.3), ("add", Sphere(heel - tf * 0.3, 0.6), 0.2)]
        for a in (-1, 0, 1):
            d = _n(tf + np.cross(tf, (0, 0, 1)) * a * 0.35)
            ops += [("add", Cone(ball, ball + d * 1.0, 0.36, 0.3), 0.12),
                    ("add", Cone(ball + d * 1.0, ball + d * 1.7 + np.array([0, 0, -0.45]), 0.28, rf(0.27)), 0.05)]  # toe claws
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.88)
    ops += hb
    det += hd
    hops = OpList()
    for sx in (-1, 1):
        wr = J[("wrist", sx)]
        palm = np.array([0.0, -0.3, 1.0]) if sx == -1 else np.array([0, -0.2, -1.0])
        _hand(hops, wr, _n(J[("hand", sx)] - J[("elbow", sx)]), palm, s=1.05, spread=24.0, curl=34.0, talon=0.85)
    # ---- the tail: whipping out behind, ending in an arrow-headed hooked barb
    tc = [J["pelvis"] + J["Rp"] @ np.array([0, 2.0, -0.8]), np.array([-1.0, 9.0, Z(5.0)]), np.array([6.0, 10.5, Z(2.0)]),
          np.array([8.6, 4.0, Z(5.5)])]
    tpts = [_cubic(tc, t) for t in np.linspace(0, 1, 30)]
    for i in range(29):
        r0, r1 = 0.75 - 0.42 * i / 29, 0.75 - 0.42 * (i + 1) / 29
        ops.append(("add", Cone(tpts[i], tpts[i + 1], max(r0, rf(0.34)), max(r1, rf(0.34))), 0.15 if i else 0.5))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(27.0)), h)
    f.apply_ops(ops)
    for op, p, k in det + hops.ops:
        f.apply(p, op, k)
    hs = J["hs"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, J["Rh"])  # noqa: E731
    # ---- the devil's face: long chin, heavy brow, hooked nose, needle-tooth grin, horns, spine crest
    f.add(E((0, -1.75, -2.25), (0.55, 0.55, 0.6)), k=0.3)  # long pointed chin
    f.add(E((0, -1.95, 0.5), (1.35, 0.42, 0.35)), k=0.3)  # heavy brow
    f.add(Cone(P((0, -2.3, 0.2)), P((0, -2.75, -0.85)), rf(0.3), rf(0.2)), k=0.15)  # hooked nose
    f.sub(E((0, -2.15, -1.45), (1.05, 0.38, 0.3)), k=0.08)  # a wide grin, the corners pulled up
    for sx in (-1, 1):
        f.sub(Cone(P((sx * 0.9, -2.0, -1.4)), P((sx * 1.15, -1.8, -1.1)), 0.09 * hs * 1.5), k=0.04)
    for j in range(11):  # needle teeth, long and sharp, upper and lower
        x = -0.85 + 0.17 * j
        f.add(Cone(P((x, -2.12, -1.2)), P((x * 0.97, -2.2, -1.66)), rf(0.15), _tip(0.07)), k=0.02)
        if 0 < j < 10:
            f.add(Cone(P((x * 0.95, -2.08, -1.72)), P((x * 0.93, -2.16, -1.32)), rf(0.14), _tip(0.07)), k=0.02)
    for sx in (-1, 1):  # slanted eyes, the outer corners swept up, under a sharp brow
        sl = J["Rh"] @ rot_matrix(0, -sx * 28, 0)
        ec = P((sx * 0.55, -2.0, 0.15))
        f.sub(Ellipsoid(ec + J["Rh"] @ np.array([0, -0.1, 0]) * hs, np.array([0.42, 0.22, 0.16]) * hs, sl), k=0.05)
        f.add(Ellipsoid(ec, np.array([0.32, 0.2, 0.13]) * hs, sl), k=0.02)
        f.add(Ellipsoid(P((sx * 0.6, -2.1, 0.42)), np.array([0.55, 0.22, 0.14]) * hs, sl), k=0.12)  # the brow over it
    for sx in (-1, 1):
        f.apply_ops(bezier_tube_ops(P((sx * 0.9, -0.8, 1.6)), P((sx * 1.9, 0.5, 2.6)), P((sx * 2.0, 2.6, 2.5)),
                                    rf(0.5), rf(0.28), n=9, k=0.15))  # swept-back horns
        f.add(Cone(P((sx * 1.85, 0.1, -0.2)), P((sx * 2.9, 0.9, 0.5)), rf(0.36), rf(0.27)), k=0.15)  # pointed ears
    for j in range(5):
        q = P((0, -0.4 + 0.75 * j, 2.15 - 0.2 * j * j * 0.2))
        f.add(Cone(q, q + J["Rh"] @ np.array([0, 0.6, 0.9]) * (1.0 - 0.1 * j), rf(0.36), rf(0.27)), k=0.1)  # crest spines
    # ---- barbs
    Tb = config.fdm_pick(0.66, 1.0)

    def thorn(p0, d, back, ln, w):
        """A hooked thorn: a wide flat wedge base tapering in three curving segments to a printable point,
        swept back."""
        side = _n(np.cross(d, back)) if np.linalg.norm(np.cross(d, back)) > 1e-3 else np.array([1.0, 0, 0])
        pts = [p0]
        for k_, bend in enumerate((0.05, 0.4, 1.1)):
            pts.append(pts[-1] + _n(d + back * bend) * ln / 3)
        lo_ = config.fdm_pick(0.0, 0.52)  # on FDM every section stays at the 1 mm floor
        ws = [max(w, lo_ + 0.15), max(w * 0.55, 0.34, lo_), max(w * 0.4, 0.3, lo_), config.fdm_pick(0.26, 0.52)]
        for k_ in range(3):
            f.add(FlatCone(pts[k_], pts[k_ + 1], ws[k_], ws[k_ + 1], Tb, side=np.cross(side, pts[k_ + 1] - pts[k_]), rr=0.12), k=0.06 if k_ else 0.15)

    def barb(origin, d, ln, r=0.36):
        tp = f.surface_point(origin, d, t_max=5.0)
        if tp is None:
            return
        back = _n(np.array([0, 0.6, 0.6]) - d * (d @ np.array([0, 0.6, 0.6])))
        thorn(tp - d * 0.2, d, back, ln * 1.8, max(0.6, r * 1.5))
    Rc = J["Rc"]
    for j in range(8):  # down the spine
        q = J["chest"] + Rc @ (np.array([0, 0.5, 2.6 - 0.9 * j]) * s)
        barb(q, _n(Rc @ np.array([0, 1.0, 0.2])), 1.1 - 0.06 * j, r=0.42)
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        out = _n(np.cross(wr - el, (0, 0, 1)) * -sx)
        for t in (0.25, 0.5, 0.75):
            barb(el + (wr - el) * t, out, 0.8)
        barb(J[("sh", sx)], _n(np.array([sx * 1.0, 0.2, 0.8])), 1.0, r=0.45)
        barb(el, _n(el - J[("sh", sx)] + (el - wr) * 0.5), 0.9)
        kn, an = J[("knee", sx)], J[("ankle", sx)]
        for t in (0.3, 0.6):
            barb(kn + (an - kn) * t, np.array([0, -1.0, 0.1]), 0.75)
        barb(kn, np.array([0, -1.0, 0.3]), 0.9, r=0.42)
        for t in (0.3, 0.6):
            hp = J[("hip", sx)]
            barb(hp + (kn - hp) * t, _n(np.array([sx * 1.0, 0.3, 0.2])), 0.7)
    for _ in range(10):  # scatter over the back
        q = J["chest"] + Rc @ (np.array([rng.uniform(-2.2, 2.2), 0.3, rng.uniform(-2.0, 1.8)]) * s)
        barb(q, _n(Rc @ np.array([rng.uniform(-0.6, 0.6), 1.0, rng.uniform(0, 0.4)])), 0.6, r=0.3)
    for n_, i in enumerate(range(3, 27, 2)):  # thorns down the tail, alternating side, top, side, raked back
        tg = _n(tpts[i + 1] - tpts[i - 1])
        sd = _n(np.cross(tg, (0, 0, 1)))
        up = _n(np.cross(sd, tg))
        d = (sd, up, -sd)[n_ % 3]
        q = tpts[i] + d * (0.72 - 0.4 * i / 29) * 0.8
        thorn(q, d, -tg, 1.2 - 0.015 * i, 0.62)
    end = tpts[-1]
    td = _n(tpts[-1] - tpts[-3])
    sd = _n(np.cross(td, (0, 0, 1)))
    A = lambda a_, b_: end + td * a_ + sd * b_  # noqa: E731  the arrowhead's plane
    head = [(0.0, 0.35), (0.6, 1.25), (0.2, 1.35), (2.3, 0.0), (0.2, -1.35), (0.6, -1.25), (0.0, -0.35)]  # barbed back corners
    cen = A(0.7, 0.0)
    for (a0, b0), (a1, b1) in zip(head, head[1:] + head[:1]):
        f.add(Slab(cen, A(a0, b0), A(a1, b1), config.fdm_pick(0.65, 1.0)), k=0.02)
    f.add(Cone(A(-0.2, 0), A(1.7, 0), rf(0.36), rf(0.3)), k=0.06)  # its mid-rib
    if not config.FDM:  # ribs showing down the flanks, tendons standing on the forearms
        for sx in (-1, 1):
            for r_ in range(4):
                z = 0.6 - 0.65 * r_
                g0 = f.surface_point(Pc((0, 0, z)), Rc @ _n(np.array([sx * 0.9, -0.5, -0.1])), t_max=6.0)
                g1 = f.surface_point(Pc((0, 0, z - 0.35)), Rc @ _n(np.array([sx * 1.0, 0.25, -0.15])), t_max=6.0)
                if g0 is not None and g1 is not None:
                    f.sub(Cone(g0, g1, 0.12), k=0.08)
            el, wr = J[("elbow", sx)], J[("wrist", sx)]
            for o_ in (-0.3, 0.3):
                pts = []
                for t in np.linspace(0.3, 0.95, 5):
                    q = el + (wr - el) * t
                    dd = _n(np.cross(wr - el, (0, 0, 1)) * o_ + np.array([0, 0, 1.0]))
                    tp = f.surface_point(q, dd, t_max=3.0)
                    if tp is not None:
                        pts.append(tp)
                for a_, b_ in zip(pts[:-1], pts[1:]):
                    f.add(Cone(a_, b_, 0.12), k=0.04)
    # ---- hellfire flaring off the raised right palm
    fops = []
    hc_ = J[("hand", -1)] + np.array([0, -0.2, 1.4])
    nfb = Noise3(0.7, seed + 5)
    f.add(Displace(Sphere(hc_, 1.35), lambda X, Y, Z_: 0.3 * nfb(X, Y, Z_), 0.3), k=0.35)  # a roiling ball of hellfire
    nfl = 8 if not config.FDM else 5  # (fewer, fatter tongues on FDM)
    for j in range(nfl):
        a = 2 * math.pi * j / nfl
        lick(fops, hc_ + np.array([0.9 * math.cos(a), 0.9 * math.sin(a), 0.5]), (0.35 * math.cos(a), 0.35 * math.sin(a), 1.0),
             rng.uniform(2.4, 3.8) * config.fdm_pick(1.0, 0.8), config.fdm_pick(rf(0.75), 1.0), rng, curl=(-math.sin(a), math.cos(a), 1.0),
             fork=j % 2 == 0 and not config.FDM, n=8)
    f.apply_ops(fops)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=5.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- hellstone: brimstone lumps, a jet of flame from a crack
    gops = []
    for c, r in (((-7.6, -5.0), 0.9), ((8.4, -4.4), 0.7), ((-8.6, 3.4), 0.8), ((-3.6, -9.2), 0.6), ((3.0, -10.0), 0.55)):
        gops.append(("add", Ellipsoid((c[0], c[1], Z(0.1)), (r * 1.3, r, r * 0.8)), 0.2))
    for j in range(5):  # glowing fissures: branching cracks with molten beads welling in them
        a = 2 * math.pi * j / 5 + 0.9
        pts = [np.array([2.6 * math.cos(a), 2.6 * math.sin(a), Z(0.05)])]
        for _ in range(5):
            a += rng.uniform(-0.45, 0.45)
            pts.append(pts[-1] + np.array([math.cos(a), math.sin(a), 0.0]) * rng.uniform(1.2, 1.8))
        for q0, q1 in zip(pts[:-1], pts[1:]):
            if np.linalg.norm(q1[:2]) < R_top - 1.0:
                gops.append(("add", Cone(q0 - np.array([0, 0, 0.1]), q1 - np.array([0, 0, 0.1]), 0.42, 0.36), 0.2))
                gops.append(("sub", Cone(q0 + np.array([0, 0, 0.3]), q1 + np.array([0, 0, 0.3]), 0.25, 0.2), 0.05))
                gops.append(("add", Cone(q0, q1, rf(0.3) * 0.6, rf(0.3) * 0.55), 0.03))
    jet = np.array([-6.0, 7.4, Z(0.0)])
    gops.append(("sub", Cone(jet - np.array([2.5, 0.8, 0]), jet + np.array([2.5, 0.8, 0]), 0.35), 0.05))
    fl = []
    njt = 7 if not config.FDM else 5
    for j in range(njt):  # a larger jet of flame roaring from the crack
        a = 2 * math.pi * j / njt
        lick(fl, jet + np.array([0.6 * math.cos(a), 0.6 * math.sin(a), -0.2]), (0.18 * math.cos(a), 0.18 * math.sin(a), 1.0),
             rng.uniform(3.6, 5.6) * config.fdm_pick(1.0, 0.8), config.fdm_pick(rf(0.8), 1.0), rng, curl=(-math.sin(a), math.cos(a), 1.0),
             fork=j % 2 == 0 and not config.FDM, n=8)
    gops += fl
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (horns and raised claw excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/barbed_devil.py",
#  "items": [
#   {"id": "detail:barbed_devil", "name": "Barbed Devil", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/barbed_devil.jpg", "hp": 110, "armor_class": 15, "challenge": 5.0, "stat_block": "Barbed Devil (SRD 5.1)", "engraved": "HP 110",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["fire", "piercing"],
#     "environment": ["nine-hells"],
#     "features": ["barbed tail", "barbs", "hellfire", "horns", "needle teeth", "spines"],
#     "immunity": ["fire", "poison"],
#     "pose": ["crouched stalk, claw raised"],
#     "race": ["barbed devil"],
#     "resistance": ["bludgeoning", "cold", "piercing", "slashing"],
#     "role": ["skirmisher"],
#     "weapons": ["claws", "hellfire", "tail"]}}
#  ]}
# ///

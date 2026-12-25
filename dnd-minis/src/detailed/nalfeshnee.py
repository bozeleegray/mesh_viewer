"""Nalfeshnee, Large, 50 mm base: a hulking, obese demon of the Abyss with the head of a great boar,
lumbering forward on hooves with its clawed hands raised to cast, a pair of absurdly small feathered
wings fluttering on its humped back, a halo of unholy light flickering behind its head.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`) scaled to Large: an
enormous sagging belly with two soft fat rolls over creases and bristles over belly and chest, an
ape-like hunch, thick short legs on cloven hooves, long arms with clawed hands (`ghoul._hand`). Head: the
Boar's wedge head (`boar.head_ops`, `boar.ear_ops`, `boar.eye_details`) scaled up, snarling: the snout
wrinkled, the lips curled up off two great tusks that curl out, up and back over the snout (growth
rings at their roots), deeper flared nostrils in the snout disc, a bristly mane from the poll down the
nape to the shoulders. Wings: the Griffon's feathered wings (`griffon.feather_wing_ops`), still
comically small, on fleshy roots at the shoulder blades. Halo: a jagged ring of unholy light,
sawtoothed in and out, with flame-like rays of uneven length (some forked), resting on the hunch by a
short thin root. Hide: coarse and pitted, with a ridge of bristles down the spine.

Base (rocky): a broken gibbet cage (fourteen bars curving to a crown, two crossbands, four bars broken
short) with a chained prisoner's bones slumped in it (skull, spine, ribs, pelvis, legs, an arm hanging
from a shackle); a fragment of the judgment seat (a stepped dais, a seat with armrests, a carved back
broken off on a slant, fallen chunks); a boulder and a bone.

Engraved HP 184 (SRD 5.1 Nalfeshnee).

Conventions: millimetres, Z up, the nalfeshnee faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops, frame, rot_matrix
from detailed.boar import ear_ops, eye_details, head_ops as boar_head_ops
from detailed.canine import _n, _tip
from detailed.couatl import _Grown
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.griffon import feather_wing_ops
from detailed.human import arm_ops, leg_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops, bone_ops, skull_ops

META = {"name": "Nalfeshnee", "diam": 50.0, "size": "L", "height": 50.0, "color": (120, 96, 80)}
TAGS = {"category": "monster", "race": "nalfeshnee", "creature_type": "fiend", "role": "spellcaster",
        "weapons": ["tusks", "claws", "spells"], "gear": ["broken cage", "judgment seat", "prisoner bones"], "armor": "none",
        "features": ["boar head", "tusks", "mane", "small wings", "obese", "hooves", "halo of light", "bristles"], "pose": "lumbering, claws raised"}
HEAD_TOP = None


def build(seed=1844):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.7, "pelvis": (0.0, 2.0, Z(16.0)), "pelvis_rot": (8, 0, 6), "chest_rot": (22, 0, 4),
            "head_rot": (-10, 0, -8), "span_mul": 1.2, "leg_mul": 0.8, "arm_mul": 1.15,
            "ankle": {-1: (-6.0, 4.6, Z(2.8)), 1: (5.6, -1.8, Z(2.8))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "knee_pole": {-1: (-0.6, -1.0, 0.0), 1: (0.6, -1.0, 0.0)},
            "hand": {-1: (-12.0, -6.0, Z(32.0)), 1: (12.0, -8.0, Z(30.0))},
            "elbow_pole": {-1: (-0.8, 0.5, -0.6), 1: (0.8, 0.5, -0.6)}}
    J = solve_pose(pose)
    s = J["s"]
    ops = torso_ops(J, belly=1.6, chest_mul=1.25)
    Pp = lambda q: J["pelvis"] + J["Rp"] @ (np.asarray(q, float) * s)  # noqa: E731
    Pc = lambda q: J["chest"] + J["Rc"] @ (np.asarray(q, float) * s)  # noqa: E731
    ops.append(("add", Ellipsoid(Pp((0, -1.6, 1.8)), np.array([4.4, 3.8, 3.6]) * s, J["Rp"]), 1.2))  # enormous belly
    ops.append(("add", Ellipsoid(Pc((0, 1.4, 1.4)), np.array([4.0, 2.4, 2.6]) * s, J["Rc"]), 1.2))  # ape-like hunch
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.2)
        ops += leg_ops(J, sx, trouser=1.3)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        sd = np.cross(tf, (0, 0, 1))
        fc = np.array([an[0], an[1], Z(1.0)]) + tf * 1.2
        ops.append(("add", Cone(an, fc, 1.4, 1.3), 0.5))
        for a in (-1, 1):  # cloven hooves
            d = _n(tf + sd * a * 0.25)
            ops.append(("add", Ellipsoid(fc + d * 1.0 + sd * a * 0.6, (0.9, 1.3, 0.9), np.stack([np.cross(d, (0, 0, 1)), d, np.array([0, 0, 1.0])], 1)), 0.3))
    # ---- the boar head, scaled up
    Rh = J["Rh"]
    hs_ = 1.65
    hc = J["head"] + Rh @ np.array([0, -1.0, -0.6])
    hb, hd, info = boar_head_ops(hc, Rh, s=hs_)
    ops += hb
    hops = OpList()
    for sx in (-1, 1):
        wr = J[("wrist", sx)]
        _hand(hops, wr, _n(J[("hand", sx)] - J[("elbow", sx)]), np.array([0, -0.4, 0.8]), s=s * 1.15, spread=26.0, curl=30.0, talon=0.95)
    wings = []
    for sx in (-1, 1):
        root = Pc((sx * 2.0, 2.3, 3.0))
        wings += [(op, _Grown(p, 1.05, root, config.fdm_pick(0.2, 0.36)), kk * 1.05) for op, p, kk in feather_wing_ops(sx, np.zeros(3))]
        wings.append(("add", Ellipsoid(root + np.array([-sx * 0.6, -0.4, -0.3]), (1.6, 1.3, 1.4)), 0.9))  # a fleshy root on the shoulder blade
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(52.0)), h)
    f.apply_ops(ops + wings)
    # ---- coarse bristly hide
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.6
    n1 = Noise3(0.7, seed)
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    n2 = Noise3(0.3, seed + 1)
    f.d[band] = (f.d[band] + 0.1 * n1(Xb, Yb, Zb) + 0.05 * np.abs(n2(Xb, Yb, Zb))).astype(np.float32)
    for op, p, k in list(hd) + hops.ops + ear_ops(info, Rh):
        f.apply(p, op, k)
    eye_details(f, info)
    P = info["P"]
    for sx in (-1, 1):  # great curling boar tusks: out of the lip, out and up, curling back over the snout
        p0, p1, p2 = P((sx * 0.85, -4.6, -1.15)), P((sx * 2.5, -5.5, -0.4)), P((sx * 2.7, -4.7, 1.4))
        p3, p4 = P((sx * 2.5, -3.6, 2.5)), P((sx * 1.8, -3.3, 2.0))
        f.apply_ops(bezier_tube_ops(p0, p1, p2, 0.95, 0.62, n=12, k=0.15))
        f.apply_ops(bezier_tube_ops(p2, p3, p4, 0.62, _tip(0.2), n=8, k=0.06))
        for t in (0.1, 0.22, 0.34):  # growth rings at the root
            c = (1 - t) ** 2 * p0 + 2 * (1 - t) * t * p1 + t * t * p2
            dv = _n(2 * (1 - t) * (p1 - p0) + 2 * t * (p2 - p1))
            f.add(Torus(c, dv, 0.95 - 0.3 * t, rf(0.16)), k=0.03)
        f.add(Ellipsoid(P((sx * 0.95, -4.3, -0.95)), np.array([0.45, 1.0, 0.45]) * 1.65, Rh), k=0.3)  # lip curled up off the tusk
        f.sub(Ellipsoid(P((sx * 0.3, -6.0, -0.72)), np.array([0.22, 0.45, 0.34]) * 1.65, Rh), k=0.05)  # deeper, flared nostrils
    for j in range(4):  # the snarl: skin wrinkled up across the snout
        y = -3.4 - 0.55 * j
        f.add(Cone(P((-0.85, y, 0.25 - 0.08 * j)), P((0.85, y - 0.1, 0.25 - 0.08 * j)), rf(0.32), rf(0.32)), k=0.15)
    for j in range(14):  # a bristly mane from the poll down the nape to the shoulders
        t = j / 13
        q0 = P((0, 0.4 + 2.4 * t, 1.7 - 1.6 * t)) if t < 0.6 else Pc((0, 1.8 + 1.0 * (t - 0.6), 3.6 - 3.0 * (t - 0.6)))
        for k_ in (-1, 0, 1):
            d = _n(Rh @ np.array([0.45 * k_, 0.6, 1.0]))
            f.add(Cone(q0 + Rh @ np.array([0.6 * k_, 0, 0]), q0 + Rh @ np.array([0.6 * k_, 0, 0]) + d * (2.2 - 0.6 * abs(k_)) + Rh @ np.array([0.25 * k_, 0.2, 0]), rf(0.48), _tip(0.2)), k=0.12)
    # fat folds across the belly, and bristles over belly and chest
    fwdp = _n(J["Rp"] @ np.array([0, -1.0, 0.0]))
    sdp = J["Rp"][:, 0]
    for zf in (0.2, 2.6):
        o = Pp((0, -1.0, zf))
        crease = []
        for a in np.linspace(-70, 70, 15):
            ar = math.radians(a)
            q = f.surface_point(o, _n(fwdp * math.cos(ar) + sdp * math.sin(ar) - J["Rp"][:, 2] * 0.15), t_max=14.0)
            if q is not None:
                crease.append(q)
        for q0, q1 in zip(crease, crease[1:]):
            f.add(Cone(q0 + J["Rp"][:, 2] * 0.9 - fwdp * 0.3, q1 + J["Rp"][:, 2] * 0.9 - fwdp * 0.3, 0.95), k=0.9)  # the soft roll above
            f.sub(Cone(q0, q1, 0.32), k=0.35)  # the crease under it
    for _ in range(46):
        a = math.radians(rng.uniform(-75, 75))
        o = Pp((0, -1.0, rng.uniform(-1.5, 5.5)))
        q = f.surface_point(o, _n(fwdp * math.cos(a) + sdp * math.sin(a)), t_max=14.0)
        if q is not None:
            d = _n(q - o + J["Rp"][:, 2] * rng.uniform(-0.5, 0.2))
            f.add(Cone(q - d * 0.2, q + d * rng.uniform(0.7, 1.1) + np.array([0, 0, -0.3]), rf(0.42), _tip(0.2)), k=0.08)
    # bristle ridge down the spine
    Rc = J["Rc"]
    for j in range(10):
        q = J["chest"] + Rc @ (np.array([0, 0.9, 3.4 - 0.85 * j]) * s)
        tp = f.surface_point(q, _n(Rc @ np.array([0, 1.0, 0.3])), t_max=10.0)
        if tp is not None:
            for k_ in range(3):
                d = _n(Rc @ np.array([0.4 * (k_ - 1), 1.0, 1.0]))
                f.add(Cone(tp - d * 0.2, tp + d * 1.2, rf(0.42), rf(0.27)), k=0.08)
    # ---- the jagged halo of unholy light behind the head, on a stalk from the hunch
    hcen = hc + Rh @ np.array([0, 3.2, 3.4])
    hn = _n(Rh @ np.array([0, 1.0, 0.25]))
    hu = _n(np.cross(hn, (1, 0, 0)))
    hv = np.cross(hn, hu)
    ring = []
    for j in range(28):  # a jagged, crackling ring of unholy light, sawtoothed in and out
        a = 2 * math.pi * j / 28
        rr = 4.0 + (0.45 if j % 2 else -0.35) + rng.uniform(-0.2, 0.2)
        ring.append(hcen + (hu * math.cos(a) + hv * math.sin(a)) * rr + hn * rng.uniform(-0.25, 0.25))
    for q0, q1 in zip(ring, ring[1:] + ring[:1]):
        f.add(Cone(q0, q1, rf(0.45)), k=0.08)
    for j in range(13):  # flame-like rays of uneven length, some forked
        a = 2 * math.pi * (j + 0.3) / 13
        if math.sin(a) < -0.75:
            continue  # none below, where the ring rests on the hunch
        d = hu * math.cos(a) + hv * math.sin(a)
        ln = rng.uniform(1.2, 2.6)
        q0 = hcen + d * 4.2
        q1 = q0 + d * ln + hn * rng.uniform(-0.3, 0.3) + (hu * -math.sin(a) + hv * math.cos(a)) * rng.uniform(-0.5, 0.5)
        f.add(Cone(q0, q1, rf(0.5), _tip(0.22)), k=0.08)
        if j % 3 == 0:
            f.add(Cone(q0 + (q1 - q0) * 0.45, q1 + (hu * -math.sin(a) + hv * math.cos(a)) * 0.9, rf(0.42), _tip(0.2)), k=0.05)
    bot = hcen - hv * 3.65
    tgt = f.surface_point(bot + hn * 0.0, _n(Pc((0, 2.0, 2.4)) - bot), t_max=12.0)
    if tgt is not None and np.linalg.norm(tgt - bot) > 0.4:
        f.add(Cone(bot, tgt, rf(0.42), rf(0.5)), k=0.3)  # a short, thin root where the light meets the hunch
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc, (0, 0, 1), t_max=6.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- Abyssal rock, a broken iron cage, bones
    gops = []
    cc = np.array([-14.0, -9.0, Z(0.0)])
    cr = 3.6
    gops.append(("add", Torus(cc + np.array([0, 0, 0.35]), (0, 0, 1), cr, 0.5), 0.05))
    for j in range(14):
        a = 2 * math.pi * j / 14
        b0 = cc + np.array([cr * math.cos(a), cr * math.sin(a), 0.3])
        broken = j in (2, 3, 7, 11)
        hgt = rng.uniform(1.8, 3.4) if broken else 8.0
        lean = np.array([math.cos(a), math.sin(a), 0]) * (rng.uniform(0.3, 0.9) if broken else -0.9)
        top = b0 + np.array([0, 0, hgt]) + lean
        gops.append(("add", Cone(b0, top, config.fdm_pick(0.42, 0.56)), 0.05))
        if not broken:
            gops.append(("add", Cone(top, cc + np.array([0, 0, 10.4]), config.fdm_pick(0.42, 0.56)), 0.05))  # bars curving in to the crown
    for zc, rc in ((4.0, cr - 0.35), (7.0, cr - 0.75)):  # crossbands, broken where the bars are
        for j in range(14):
            if j in (2, 3, 7, 11) or (j + 1) % 14 in (2, 3, 7, 11):
                continue
            a0, a1 = 2 * math.pi * j / 14, 2 * math.pi * (j + 1) / 14
            gops.append(("add", Cone(cc + np.array([rc * math.cos(a0), rc * math.sin(a0), zc]), cc + np.array([rc * math.cos(a1), rc * math.sin(a1), zc]), config.fdm_pick(0.36, 0.52)), 0.04))
    gops.append(("add", Sphere(cc + np.array([0, 0, 10.4]), 0.9), 0.2))  # crown boss
    # the chained prisoner's bones slumped in the cage: skull, spine, ribs, a shackled arm
    pc = cc + np.array([0.6, 0.8, 0.0])
    gops += skull_ops(pc + np.array([-0.6, -0.4, 3.9]), yaw=30, pitch=35, scale=0.75)
    sp0, sp1 = pc + np.array([0.2, 0.6, 0.8]), pc + np.array([-0.4, 0.0, 3.0])
    gops.append(("add", Cone(sp0, sp1, config.fdm_pick(0.45, 0.56)), 0.1))
    for j in range(4):
        q = sp0 + (sp1 - sp0) * (0.35 + 0.17 * j)
        for sx in (-1, 1):
            gops += bezier_tube_ops(q, q + np.array([sx * 1.3, -0.5, -0.1]), q + np.array([sx * 1.2, -1.3, -0.4]), config.fdm_pick(0.34, 0.52), config.fdm_pick(0.32, 0.5), n=5, k=0.05)
    gops.append(("add", Ellipsoid(pc + np.array([0.2, 0.6, 0.6]), (1.3, 0.8, 0.6)), 0.2))  # pelvis
    gops += bone_ops(pc + np.array([0.6, 0.0, 0.5]), pc + np.array([2.2, -2.4, 0.4]), r=0.45, knob=0.75)
    gops += bone_ops(pc + np.array([-0.4, 0.2, 0.5]), pc + np.array([-0.4, -2.8, 0.4]), r=0.45, knob=0.75)
    arm_t = pc + np.array([-1.0, 0.9, 6.0])  # the arm hanging from a shackle on the bars
    gops += bone_ops(sp1 + np.array([-0.6, 0, 0.2]), arm_t + np.array([0, 0, -0.6]), r=0.38, knob=0.6)
    gops.append(("add", Torus(arm_t, (0, 1.0, 0.3), 0.6, config.fdm_pick(0.32, 0.5)), 0.05))
    for j in range(3):  # a few chain links up to the bar
        gops.append(("add", Torus(arm_t + np.array([-0.3 * (j + 1), 0.35 * (j + 1), 0.55 * (j + 1)]), (1.0, 0, 0) if j % 2 else (0, 1.0, 0), 0.45, config.fdm_pick(0.3, 0.5)), 0.03))
    # a fragment of the judgment seat: a broken stone throne on a stepped dais
    tc = np.array([13.0, 9.5, Z(0.0)])
    tR = rot_matrix(0, 0, -145)
    tl = lambda q: tc + tR @ np.asarray(q, float)  # noqa: E731
    gops += [("add", Box(tl((0, 0, 0.5)), (4.2, 3.4, 0.5), 0.1, tR), 0.05), ("add", Box(tl((0, 0.5, 1.3)), (3.4, 2.7, 0.4), 0.1, tR), 0.05),
             ("add", Box(tl((0, 0.8, 2.6)), (2.6, 1.7, 0.95), 0.15, tR), 0.05)]  # dais steps and seat
    back = Box(tl((0, 2.3, 6.0)), (2.6, 0.5, 4.2), 0.15, tR)
    gops.append(("add", back, 0.05))
    gops.append(("sub", Box(tl((2.4, 2.3, 9.6)), (3.0, 1.0, 2.0), 0.0, tR @ rot_matrix(0, 28, 0)), 0.05))  # broken off on a slant
    for sx in (-1, 1):
        gops.append(("add", Box(tl((sx * 2.4, 0.9, 3.9)), (0.4, 1.6, 0.4), 0.12, tR), 0.05))  # armrests
    gops.append(("sub", Box(tl((-0.4, 1.78, 5.2)), (0.9, 0.12, 1.4), 0.1, tR), 0.03))  # a carved panel on the back
    gops.append(("add", Ellipsoid(tl((0, 1.85, 6.9)), (0.7, 0.25, 0.7), tR), 0.05))  # a sigil boss
    for k_ in range(3):  # fallen chunks
        gops.append(("add", Box(tl((3.4 + 0.9 * k_, 4.0 - k_ * 1.3, 0.5)), (0.7, 0.55, 0.5), 0.12, rot_matrix(rng.uniform(-20, 20), rng.uniform(-20, 20), rng.uniform(0, 90))), 0.05))
    gops += bone_ops((10.0, -13.0, Z(0.6)), (14.6, -9.0, Z(0.6)), r=0.7, knob=1.2)
    gops.append(("add", Ellipsoid((-15.0, 8.0, Z(0.6)), (2.9, 2.4, 1.9)), 0.3))
    ground = field_from_ops(gops, config.vox(0.12), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (halo, ears and raised hands excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nalfeshnee.py",
#  "items": [
#   {"id": "detail:nalfeshnee", "name": "Nalfeshnee", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/nalfeshnee.jpg", "hp": 184, "armor_class": 18, "challenge": 13.0, "stat_block": "Nalfeshnee (SRD 5.1)", "engraved": "HP 184",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["abyss"],
#     "features": ["boar head", "bristles", "halo of light", "hooves", "mane", "obese", "small wings", "tusks"],
#     "gear": ["broken cage", "judgment seat", "prisoner bones"],
#     "immunity": ["poison"],
#     "pose": ["lumbering, claws raised"],
#     "race": ["nalfeshnee"],
#     "resistance": ["bludgeoning", "cold", "fire", "lightning", "piercing", "slashing"],
#     "role": ["spellcaster"],
#     "weapons": ["claws", "spells", "tusks"]}}
#  ]}
# ///

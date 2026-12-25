"""Lich, Medium, 25 mm base: an undead archmage standing tall in the centre of a ritual circle, the
left hand raised palm-up conjuring a crackling orb of necrotic power wound with bands of energy, the right
hand gripping a tall staff topped with a horned skull and a caged gem.

Body on the human kit (`human.solve_pose`, `arm_ops`, `leg_ops`): a gaunt frame under heavy robes. Head:
an enlarged bare skull (`parts.skull_ops`) with ember points burning in the orbits, each trailing a wisp
of flame, and a slack jaw, crowned with a spiked iron circlet. Robes: a high stiff collar of ribs with a
web between them (`membrane.membrane_ops`), a rolled hem and gems at the rib tips; a bodice with a V
neckline and drape folds; a mantle over the shoulders with a rolled hem; a long robe falling in pipe
folds to a pooled hem torn with rents, a band of embroidered runes round the skirt; a sash with hanging
tails; and drooping bell sleeves with folds and a ragged edge, hanging open over skeletal forearms. Bony,
clawed hands (`ghoul._hand`). The phylactery, a small reliquary box with a gem, hangs on a chain at the
chest; a ribcage shows through a rent in the robe front. The conjured orb crackles with jagged, forked
lightning.

Base (flagstone): a ritual circle (a raised double ring with rune bars), three candle stubs with
drips, a tome lying open and a scatter of bones and a skull.

Detail pass: the conjured orb is larger and pushed out in front of the bodice so it reads from the front and
3/4 views, with its energy bands and forked lightning scaled to match.

Engraved HP 135 (SRD 5.1 Lich).

Conventions: millimetres, Z up, the lich faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, solve_pose
from detailed.membrane import membrane_ops, polyline
from detailed.parts import bezier_tube_ops, bone_ops, skull_ops

META = {"name": "Lich", "diam": 25.0, "size": "M", "height": 25.0, "color": (120, 110, 132)}
TAGS = {"category": "monster", "race": "lich", "creature_type": "undead", "role": "spellcaster",
        "weapons": ["staff", "spells"], "gear": ["phylactery", "crown", "robes", "staff", "tome", "candles"],
        "armor": "none", "features": ["skull", "glowing eyes", "skeletal hands", "high collar", "ritual circle"],
        "pose": "conjuring an orb, staff in hand"}
HEAD_TOP = None


def build(seed=1351):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.097)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    rr = lambda r: max(rf(r), config.fdm_pick(0.0, 0.56))  # noqa: E731  FDM: clear of the 1 mm wall
    pose = {"scale": 0.95, "pelvis": (0.0, 0.8, Z(14.6)), "pelvis_rot": (0, 0, 0), "chest_rot": (3, 0, 4),
            "head_rot": (-6, 0, -8), "span_mul": 0.9, "head_scale": 1.0,
            "ankle": {-1: (-2.0, 1.4, Z(1.5)), 1: (2.0, -0.4, Z(1.5))},
            "hand": {-1: (-6.0, -2.6, Z(14.4)), 1: (5.2, -4.6, Z(19.6))},
            "elbow_pole": {-1: (-1.0, 0.4, -0.6), 1: (1.0, 0.3, -0.8)}}
    J = solve_pose(pose)
    s = J["s"]
    Pp = lambda q: J["pelvis"] + J["Rp"] @ (np.asarray(q, float) * s)  # noqa: E731
    Pc = lambda q: J["chest"] + J["Rc"] @ (np.asarray(q, float) * s)  # noqa: E731
    Ec = lambda q, r, k: ("add", Ellipsoid(Pc(q), np.asarray(r, float) * s, J["Rc"]), k)  # noqa: E731
    ops = [Ec((0, 0.1, 0.0), (2.9, 2.0, 3.0), 0.0), Ec((0, 0.3, 1.9), (3.7, 1.9, 1.5), 1.0),  # gaunt chest, shoulders
           Ec((0, 0.05, 0.4), (3.15, 2.25, 3.2), 0.6),  # the robe bodice, hiding the frame
           Ec((0, 0.35, 2.0), (4.3, 2.55, 1.75), 0.5),  # the mantle over the shoulders
           ("add", Ellipsoid(Pp((0, 0.0, 1.4)), np.array([2.5, 1.9, 2.6]) * s, J["Rp"]), 1.0),
           ("add", Cone(Pc((0, 0.3, 2.4)), J["neck"] + np.array([0, 0, 0.8]), 0.85 * s, 0.75 * s), 0.4)]
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.85, bare_forearm=True)
        ops.append(("add", Sphere(J[("sh", sx)], 1.35 * s), 0.8))  # mantle over the shoulder
    # ---- long robe: a flared skirt in pipe folds pooling on the floor
    for j in range(16):
        a = 2 * math.pi * j / 16
        top = Pp((2.4 * math.cos(a), 1.8 * math.sin(a), 1.0))
        bot = np.array([4.3 * math.cos(a), 0.6 + 4.1 * math.sin(a), Z(1.0)])
        ops.append(("add", Cone(top, bot, 0.7 * s, 1.05), 0.3))
    ops.append(("add", Cone(Pp((0, 0, 1.4)), np.array([0.0, 0.6, Z(1.2)]), 2.4 * s, 3.9), 0.5))
    ops.append(("add", Ellipsoid(np.array([0.0, 0.8, Z(0.6)]), np.array([4.9, 4.7, 0.9])), 0.6))  # pooled hem
    # ---- staff in the right hand
    hR = J[("hand", -1)]
    butt = np.array([-6.8, -3.2, Z(0.3)])
    ax = _n(hR - butt)
    stop = hR + ax * 9.0
    staff = bezier_tube_ops(butt, (butt + stop) / 2 + np.array([0.2, 0.2, 0]), stop, max(config.r_haft(0.45), config.fdm_pick(0, 0.58)), max(config.r_haft(0.4), config.fdm_pick(0, 0.58)), n=10, k=0.05)
    hops = OpList()
    # right hand wrapped round the staff (fingers curled hard), left hand palm-up under the orb
    _hand(hops, J[("wrist", -1)], _n(hR - J[("wrist", -1)] + np.array([0.0, -0.5, 0.0])), np.array([1.0, 0.0, 0.2]),
          s=1.1, spread=6.0, curl=70.0, talon=0.6)
    wl = J[("wrist", 1)]
    _hand(hops, wl, _n(J[("hand", 1)] - J[("elbow", 1)] + np.array([0, 0, 0.3])), np.array([0.0, 0.0, 1.0]),
          s=1.1, spread=22.0, curl=34.0, talon=0.7)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(31.0)), h)
    f.apply_ops(ops + staff)
    for op, p, k in det + hops.ops:
        f.apply(p, op, k)
    # ---- bell sleeves hanging open over the bony forearms
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        cuff = wr - (wr - el) * 0.12
        f.add(Cone(el, cuff + np.array([0, 0, -0.6]), 1.1 * s, 1.55), k=0.4)
        f.add(Ellipsoid(el + (cuff - el) * 0.65 + np.array([0, 0, -1.1]), (1.25, 1.25, 1.35)), k=0.6)  # the sleeve drooping below the arm
        fa_ = _n(wr - el)
        for o_ in (0.0, 2.1, 4.2):  # folds down the sleeve
            rd = _n(np.cross(fa_, np.array([math.cos(o_), math.sin(o_), 0.4])))
            f.add(Cone(el + rd * 1.0 * s, cuff + rd * 1.4 + np.array([0, 0, -0.5]), rf(0.32), rf(0.36)), k=0.25)
        f.sub(Cone(cuff - (wr - el) * 0.3 + np.array([0, 0, -0.5]), cuff + (wr - el) * 0.2 + np.array([0, 0, -0.6]), 0.45, config.fdm_pick(0.8, 0.6)), k=0.15)
        e1 = _n(np.cross(fa_, np.array([0, 0, 1.0])))
        e2 = np.cross(fa_, e1)
        for j in range(8):  # a ragged edge: bites out of the cuff rim
            a = 2 * math.pi * j / 8 + 0.3
            rim = cuff + np.array([0, 0, -0.6]) + (e1 * math.cos(a) + e2 * math.sin(a)) * 1.5 + fa_ * 0.3
            if not config.FDM:
                f.sub(Sphere(rim + fa_ * 0.15, 0.28 + 0.08 * (j % 2)), k=0.05)
        f.add(Cone(el + (wr - el) * 0.2, wr, rf(0.45), rf(0.4)), k=0.2)  # radius/ulna inside the cuff
    # ---- skull head with ember eyes, slack jaw and a spiked circlet
    hc = J["head"]
    pitch, yaw = -3.0, -4.0
    ssc = J["hs"] * 1.1  # the skull larger under the crown
    sk = skull_ops(hc, yaw=yaw, pitch=pitch, scale=ssc, jaw=True)
    for op, p, k in sk:
        f.apply(p, op, k)
    Rs = rot_matrix(pitch, 0, yaw)
    Ps = lambda q: hc + Rs @ (np.asarray(q, float) * ssc)  # noqa: E731
    for sx in (-1, 1):
        f.add(Sphere(Ps((sx * 0.72, -1.82, -0.3)), rf(0.38)), k=0.04)  # ember points, rooted on the orbit back
        f.add(Cone(Ps((sx * 0.72, -1.9, -0.15)), Ps((sx * 0.85, -1.7, 0.55)), rf(0.35), rf(0.34)), k=0.04)  # a wisp of flame rising from each
    cz = Ps((0, 0.2, 1.05))
    up = Rs @ np.array([0, 0, 1.0])
    f.add(Torus(cz, up, 1.85 * ssc, rr(0.46)), k=0.15)
    for j in range(7):
        a = math.radians(-90 + (j - 3) * 26)
        b = cz + Rs @ np.array([1.85 * math.cos(a), 1.85 * math.sin(a), 0]) * ssc
        f.add(Cone(b, b + up * (1.6 - 0.25 * abs(j - 3)), rr(0.5), rr(0.28)), k=0.08)
    # ---- the high flared collar standing up behind the skull
    ribs = []
    for j in range(9):
        a = math.radians(30 + 120 * j / 8)
        b0 = Pc((3.0 * math.cos(a), 1.0 + 1.6 * math.sin(a), 2.5))
        b1 = b0 + np.array([1.6 * math.cos(a), 1.2 * math.sin(a), 4.0])
        f.add(Cone(b0, b1, rr(0.42), rr(0.34)), k=0.2)
        ribs.append((b0, b1))
    for (a0, a1), (c0, c1) in zip(ribs[:-1], ribs[1:]):  # the stiff web between the ribs
        f.apply_ops(membrane_ops(polyline([a0, (a0 + a1) / 2, a1]), polyline([c0, (c0 + c1) / 2, c1]), config.fdm_pick(0.74, 1.05), nu=5, nv=2, sag=0.15, hint=(0, 1.0, 0)))
    for (a0, a1), (c0, c1) in zip(ribs[:-1], ribs[1:]):  # a rolled hem along the top
        f.add(Cone(a1, c1, rr(0.36), rr(0.36)), k=0.08)
    for j, (b0, b1) in enumerate(ribs):  # gems tipping the ribs, and a jewel at the centre
        f.add(Sphere(b1, rf(0.46 if j == 4 else 0.36)), k=0.04)
    # ---- sash with tails, phylactery on its chain, ribs through a rent in the robe
    f.add(Torus(Pp((0, 0, 2.6)), J["Rp"] @ np.array([0, 0, 1.0]), 2.45 * s, rf(0.42)), k=0.15)
    for dx in (-0.6, 0.5):
        q = Pp((dx, -2.1, 2.5))
        f.add(Cone(q, q + np.array([dx * 0.3, -0.3, -4.8]), rf(0.45), rf(0.38)), k=0.15)
    for j in range(10):  # the chain over the shoulders
        t = j / 9
        a = math.radians(-160 + 140 * t)
        q = Pc((2.2 * math.cos(a), -2.0 * abs(math.sin(a)) - 0.1, 2.2 - 1.6 * math.sin(math.pi * t)))
        f.add(Sphere(q, rr(0.24)), k=0.08)
    for sx in (-1, 1):  # the V neckline's edge
        f.add(Cone(Pc((sx * 1.25, -1.95, 2.55)), Pc((0, -2.4, 0.95)), rf(0.34), rf(0.34)), k=0.08)
    for x_ in (-1.7, -0.8, 0.9, 1.8):  # drape folds down the bodice
        f.add(Cone(Pc((x_, -2.05, 1.0)), Pp((x_ * 0.85, -2.05, 2.7)), rf(0.3), rf(0.34)), k=0.3)
    prev = None
    for j in range(25):  # the mantle's hem round the shoulders
        a = 2 * math.pi * j / 24
        q = Pc((4.3 * 0.83 * math.cos(a), 0.35 + 2.55 * 0.83 * math.sin(a), 2.0 - 1.75 * 0.56))
        if prev is not None:
            f.add(Cone(prev, q, rr(0.36), rr(0.36)), k=0.1)
        prev = q
    ph = Pc((0, -2.35, 0.3))
    f.add(Box(ph, np.array([0.75, 0.35, 0.95]), 0.15, J["Rc"]), k=0.08)
    f.add(Sphere(ph + J["Rc"] @ np.array([0, -0.35, 0.0]), rf(0.4)), k=0.04)  # the gem
    f.sub(Ellipsoid(Pc((0.9, -2.1, -1.4)), np.array([0.8, 0.5, 1.1]) * s, J["Rc"]), k=0.15)  # rent in the robe
    for j in range(3):
        a = Pc((0.4, -1.75, -0.9 - 0.55 * j))
        f.add(Cone(a, a + J["Rc"] @ np.array([1.0, 0.25, 0.1]), rf(0.22)), k=0.05)
    # ---- robe: a band of embroidered runes round the skirt, and a tattered hem
    for j in range(26):
        a = 2 * math.pi * j / 26
        dv = np.array([math.cos(a), math.sin(a), 0.0])
        tp = f.surface_point(np.array([0.0, 0.6, Z(4.2)]), dv, t_max=7.0)
        if tp is not None:
            rot_ = rot_matrix(0, 0, math.degrees(a) + 90)
            f.add(Box(tp - dv * 0.08, np.array(config.fdm_pick((0.34, 0.36, 0.42), (0.5, 0.52, 0.55))), 0.08, rot_ @ rot_matrix(0, (25 if j % 2 else -25), 0)), k=0.04)  # rune
            f.add(Box(tp - dv * 0.08 + np.array([0, 0, 0.8]), np.array(config.fdm_pick((0.42, 0.36, 0.32), (0.5, 0.52, 0.52))), 0.06, rot_), k=0.04)  # band edge above
            f.add(Box(tp - dv * 0.08 - np.array([0, 0, 0.8]), np.array(config.fdm_pick((0.42, 0.36, 0.32), (0.5, 0.52, 0.52))), 0.06, rot_), k=0.04)  # and below
    for j in range(18):  # bites and rents along the pooled hem
        a = 2 * math.pi * j / 18 + rng.uniform(-0.1, 0.1)
        dv = np.array([math.cos(a), math.sin(a), 0.0])
        tp = f.surface_point(np.array([0.0, 0.8, Z(0.9)]), dv, t_max=8.0)
        if tp is not None:
            if not config.FDM:
                f.sub(Ellipsoid(tp + dv * 0.25 + np.array([0, 0, 0.15]), (0.45, 0.45, 0.6), rot_matrix(0, 0, math.degrees(a))), k=0.08)
    # ---- staff head: a horned skull and a caged gem
    sk2 = skull_ops(stop + ax * 1.2, yaw=-15, pitch=-8, scale=0.5)
    for op, p, k in sk2:
        f.apply(p, op, k)
    for sx in (-1, 1):
        b = stop + ax * 1.6 + np.array([sx * 0.9, 0.2, 0])
        f.apply_ops(bezier_tube_ops(b, b + np.array([sx * 1.3, 0.3, 0.6]), b + np.array([sx * 1.0, 0.4, 2.2]), rf(0.38), rf(0.22), n=6, k=0.06))
    gem = stop + ax * 3.6
    f.add(Sphere(gem, 0.7), k=0.05)
    for j in range(4):
        a = math.pi / 2 * j
        d = np.array([math.cos(a), math.sin(a), 0])
        f.apply_ops(bezier_tube_ops(stop + ax * 2.2 + d * 0.4, gem + d * 1.0, gem + ax * 1.0, rf(0.24), rf(0.24), n=6, k=0.03))
    # ---- the conjured orb wound with bands of energy, cupped over the left palm
    # Detail pass: the orb is pushed out in front of the bodice and enlarged so it reads from the front
    # and 3/4 views; the bands and the lightning are scaled to match.
    oc = J[("hand", 1)] + np.array([0.6, -1.4, 2.4])
    f.add(Sphere(oc, 1.6), k=0.3)
    for j in range(3):
        n = _n(rng.normal(size=3))
        f.add(Torus(oc, n, 2.0, rr(0.34)), k=0.15)
    for j in range(7):  # jagged, forked lightning crackling off the orb
        d = _n(rng.normal(size=3) + np.array([0, 0, 0.6]))
        p_ = oc + d * 1.4
        for k_ in range(4):
            q_ = p_ + d * 0.7 + _n(np.cross(d, rng.normal(size=3))) * 0.45
            f.add(Cone(p_, q_, rr(0.38), rr(0.36)), k=0.03)
            if k_ == 1:  # a fork
                fq = q_ + _n(d + _n(rng.normal(size=3)) * 0.9) * 0.9
                f.add(Cone(q_, fq, rr(0.36), rr(0.34)), k=0.03)
            p_ = q_
    f.add(Cone(oc, J[("hand", 1)], rr(0.4)), k=0.2)  # the stalk of power from the palm
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc, (0, 0, 1), t_max=5.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- ritual circle, candles, a tome, bones
    gops = []
    for j in range(3):
        a = math.radians(40 + 120 * j)
        c = np.array([9.0 * math.cos(a), 9.0 * math.sin(a), Z(0.0)])
        hgt = 1.6 + 0.5 * j
        gops += [("add", Cone(c, c + np.array([0, 0, hgt]), 0.7, 0.6), 0.1),
                 ("add", Ellipsoid(c + np.array([0, 0, 0.2]), (1.1, 1.1, 0.35)), 0.2),  # wax pool
                 ("add", Cone(c + np.array([0.55, 0, hgt - 0.2]), c + np.array([0.62, 0, hgt - 1.1]), 0.24, 0.22), 0.1),  # drip
                 ("add", Cone(c + np.array([0, 0, hgt]), c + np.array([0, 0, hgt + 0.5]), rr(0.2)), 0.05)]  # wick
    bc = np.array([-7.6, -6.0, Z(0.5)])
    Rb = rot_matrix(0, 0, 30)
    for sx in (-1, 1):  # open tome: two splayed boards with page blocks
        gops.append(("add", Box(bc + Rb @ np.array([sx * 1.15, 0, 0.1 + 0.25]), np.array([1.1, 1.5, config.fdm_pick(0.3, 0.52)]), 0.1, Rb @ rot_matrix(0, sx * 8, 0)), 0.1))
    gops += bone_ops((7.0, -6.2, Z(0.45)), (3.5, -9.0, Z(0.45)), r=0.38, knob=0.65)
    gops += skull_ops((-8.4, 4.8, Z(1.3)), yaw=60, pitch=-10, scale=0.62)
    for rr in (9.6, 10.6):  # the ritual circle: a raised double ring inlaid in the floor, with rune bars
        gops.append(("add", Torus((0, 0.5, Z(-0.1)), (0, 0, 1), rr, 0.36), 0.0))
    for j in range(16):
        a = 2 * math.pi * j / 16
        c = np.array([10.1 * math.cos(a), 0.5 + 10.1 * math.sin(a), Z(-0.05)])
        gops.append(("add", Box(c, np.array([0.3, 0.55, 0.3]), 0.1, rot_matrix(0, 0, math.degrees(a) + (30 if j % 2 else -20))), 0.05))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the skull above the base top (circlet spikes, collar and staff excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lich.py",
#  "items": [
#   {"id": "detail:lich", "name": "Lich", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/lich.jpg", "hp": 135, "armor_class": 17, "challenge": 21.0, "stat_block": "Lich (SRD 5.1)", "engraved": "HP 135",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["cold", "necrotic"],
#     "environment": ["laboratory", "ruins", "shadowfell", "tomb"],
#     "features": ["glowing eyes", "high collar", "ritual circle", "skeletal hands", "skull"],
#     "gear": ["candles", "crown", "phylactery", "robes", "staff", "tome"],
#     "immunity": ["bludgeoning", "piercing", "poison", "slashing"],
#     "pose": ["conjuring an orb, staff in hand"],
#     "race": ["lich"],
#     "resistance": ["cold", "lightning", "necrotic"],
#     "role": ["spellcaster"],
#     "weapons": ["spells", "staff"]}}
#  ]}
# ///

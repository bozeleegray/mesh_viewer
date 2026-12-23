"""Girtablilu (Scorpion-man), Large, 50 mm base: the scorpion-man of Mesopotamian myth, guardian of the
mountain gate of the sun. It has a bearded warrior's torso rising from the body of a giant scorpion and
draws a great recurved bow, with the segmented tail arched over its head to strike.

Lower body from the Giant Scorpion (`giant_scorpion.py`: carapace, seven tergites, the five-segment
tail with keels, telson and sting, and four legs a side). The pincers are dropped. A human torso rises
from the front of the carapace on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`).
- Torso: bare and muscular, with a broad belt of studded plates and a fringed kilt hanging over the
  join to the carapace.
- Head: a long, squared beard in rows of tight ringlets, a curled moustache, and long hair in a curled
  bun at the nape. It wears a tall horned cap of divinity: a domed cap ringed with stacked pairs of horns
  and topped with a knob.
- Bow: the left arm extends a recurved composite bow, and the right hand draws the string to the cheek
  with an arrow nocked.
- Arm bands and wristlets.

Base (earth): the Scorpion's desert ground with a broken gate-pillar stump carved with a winged sun
disc, and pebbles.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.giant_scorpion import _frame
from detailed.human import arm_ops, head_ops, solve_pose, torso_ops
from detailed.undead import Tube

META = {"name": "Girtablilu", "diam": 50.0, "size": "L", "height": 30.0, "color": (150, 118, 80)}
TAGS = {"category": "monster", "race": "scorpion-man", "creature_type": "monstrosity", "role": "guardian",
        "weapons": ["bow", "sting"], "gear": ["horned cap", "belt", "arm bands"], "armor": "none",
        "features": ["scorpion body", "beard", "sting", "horned cap", "segmented tail"],
        "pose": "drawing a bow, tail arched to strike"}
TOP = None


def seg(ops, a, b, r0, r1, k=0.15, swell=1.0):
    """Limb segment a->b with a joint swelling at a (the Giant Scorpion's helper before its realism pass)."""
    rh = config.r_haft
    ops.append(("add", Cone(a, b, rh(r0), rh(r1)), k))
    ops.append(("add", Sphere(a, rh(r0) * 1.12 * swell), k))


def build(seed=5353):
    global TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.11)
    rf = config.r_feature
    z0 = H + 5.6
    ops = []
    # ---- scorpion body (as the Giant Scorpion, no pincers)
    ops.append(("add", Ellipsoid((0, -5.2, z0), (5.0, 5.6, 2.2)), 0.0))
    ops.append(("add", Ellipsoid((0, -5.4, z0 + 1.0), (4.6, 5.0, 1.6)), 0.6))
    for i in range(7):
        y = -0.6 + i * 2.05
        w = 5.4 - 0.12 * i if i < 5 else 5.0 - 0.55 * (i - 4)
        ops.append(("add", Ellipsoid((0, y, z0 + 0.1 - 0.06 * i), (w, 1.55, 1.9)), 0.5))
    tail = [np.array(p, float) for p in [(0, 12.6, z0 + 0.2), (0, 15.6, z0 + 2.4), (0, 17.4, z0 + 6.2), (0, 17.6, z0 + 11.0),
                                           (0, 15.6, z0 + 15.4), (0, 12.0, z0 + 18.0)]]
    radii = [2.1, 1.95, 1.85, 1.75, 1.7]
    for i in range(5):
        a, b = tail[i], tail[i + 1]
        L = np.linalg.norm(b - a)
        ops.append(("add", Ellipsoid((a + b) / 2, (radii[i] * 0.95, radii[i] * 0.9, L / 2 + 0.95), _frame(b - a)), 0.45))
    tc = tail[-1] + _n(tail[-1] - tail[-2]) * 2.0 + np.array([0, 0, -0.4])
    ops.append(("add", Ellipsoid(tc, (1.9, 2.3, 1.8), _frame(tail[-1] - tail[-2])), 0.4))
    st = [tc + np.array([0, -1.8, -0.6]), tc + np.array([0, -3.2, -1.8]), tc + np.array([0, -3.7, -3.4])]
    ops.append(("add", Cone(st[0], st[1], 1.0, 0.6), 0.2))
    ops.append(("add", Cone(st[1], st[2], 0.6, config.r_haft(0.3)), 0.1))
    for sx in (-1, 1):
        for j, (y0, ya) in enumerate(((-6.6, -10.4), (-4.6, -5.6), (-2.6, -0.4), (-0.6, 4.6))):
            spread = 1.0 + 0.04 * j
            c0 = np.array([sx * 3.4, y0, z0 - 1.0])
            c1 = np.array([sx * 5.8, y0 + (ya - y0) * 0.25, z0 + 0.2])
            kn = np.array([sx * 10.2 * spread, y0 + (ya - y0) * 0.6, z0 + 3.4])
            ti = np.array([sx * 14.2 * spread, ya, H + 3.0])
            ft = np.array([sx * 16.0 * spread, ya + (ya - y0) * 0.12, H + 0.55])
            seg(ops, c0, c1, 0.9, 0.85, k=0.3)
            seg(ops, c1, kn, 1.0, 0.82)
            seg(ops, kn, ti, 0.82, 0.66)
            seg(ops, ti, ft, 0.55, 0.45)
            for cs in (-1, 1):
                ops.append(("add", Cone(ft, ft + np.array([sx * 0.6, cs * 0.45, -0.25]), config.r_haft(0.3)), 0.05))
    # ---- the human torso rising from the front of the carapace
    pose = {"scale": 0.95, "pelvis": (0.0, -7.6, z0 + 2.2), "pelvis_rot": (0, 0, 0), "chest_rot": (2, 0, -14),
            "head_rot": (0, 0, 16), "span_mul": 1.05, "head_scale": 1.05, "arm_mul": 1.0,
            "ankle": {-1: (-1.6, -7.6, z0 - 1.0), 1: (1.6, -7.6, z0 - 1.0)},
            "hand": {-1: (-2.2, -7.8, z0 + 13.0), 1: (3.0, -16.4, z0 + 12.4)},
            "elbow_pole": {-1: (-1.0, 0.6, 0.0), 1: (0.6, 0.0, -1.0)}}
    J = solve_pose(pose)
    s, Rc, Rh = J["s"], J["Rc"], J["Rh"]
    ops += torso_ops(J, belly=-0.2, chest_mul=1.12)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.92, bare_forearm=True)
    hb, hd, P = head_ops(J, ears=True, hair=None, jaw=1.0)
    ops += hb
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, z0 + 26.0), h)
    f.apply_ops(ops)
    for op, q, k in hd:
        f.apply(q, op, k)
    # tail keels, eyes on the carapace
    for i in range(5):
        a, b = tail[i], tail[i + 1]
        Rm = _frame(b - a)
        back = Rm[:, 1] if Rm[:, 1] @ np.array([0, 1.0, 0.3]) > 0 else -Rm[:, 1]
        for sx in (-0.6, 0.6):
            off = back * radii[i] * 0.85 + np.array([sx, 0, 0])
            f.add(Cone(a + off + (b - a) * 0.12, b + off - (b - a) * 0.12, config.fdm_pick(0.22, 0.35)), k=0.12)
    for sx in (-1, 1):
        for k in range(3):
            f.add(Sphere((sx * (3.0 + 0.45 * k), -9.4 + 0.35 * k, z0 + 1.1), 0.26), k=0.04)
    # ---- belt and fringed kilt over the join
    pel = J["pelvis"]
    f.add(Torus(pel + np.array([0, 0, 1.2]), (0, 0, 1.0), 3.0 * s, rf(0.55)), k=0.2)
    for j in range(14):
        a = 2 * math.pi * j / 14
        d = np.array([math.cos(a), math.sin(a), 0])
        f.add(Sphere(pel + np.array([0, 0, 1.2]) + d * (3.0 * s + 0.4), rf(0.32)), k=0.03)  # studs
        f.add(Cone(pel + np.array([0, 0, 0.9]) + d * 2.9 * s, pel + np.array([0, 0, -1.6]) + d * 3.9 * s, 0.6, 0.45), k=0.35)  # kilt
    # ---- beard, moustache, hair bun
    hs = J["hs"]
    fwd_h, up_h, sd_h = Rh @ np.array([0, -1.0, 0]), Rh @ np.array([0, 0, 1.0]), Rh @ np.array([1.0, 0, 0])
    bc = P((0, -1.6, -2.6))
    f.add(Box(bc, np.array([1.25, 0.55, 1.5]) * hs, 0.35, Rh), k=0.35)  # squared beard
    for r_ in range(4):
        for c_ in range(5):
            q = bc + fwd_h * 0.62 * hs + sd_h * (c_ - 2) * 0.5 * hs + up_h * (1.0 - r_ * 0.7) * hs
            f.add(Sphere(q, rf(0.3)), k=0.04)  # ringlets
    for sx in (-1, 1):
        f.add(Tube([P((0, -2.45, -1.0)), P((sx * 0.7, -2.4, -1.1)), P((sx * 1.1, -2.2, -0.85))], [rf(0.24)] * 3), k=0.05)  # moustache
    f.add(Ellipsoid(P((0, 0.4, 0.2)), np.array([2.05, 2.3, 2.15]) * hs, Rh), k=0.2)  # hair
    f.add(Ellipsoid(P((0, 2.2, -1.2)), np.array([1.3, 0.9, 0.9]) * hs, Rh), k=0.3)  # bun
    # ---- horned cap of divinity
    cap0 = P((0, 0.2, 1.4))
    f.add(Ellipsoid(cap0 + up_h * 1.2 * hs, np.array([1.95, 2.0, 2.3]) * hs, Rh), k=0.3)
    for lvl in range(3):
        c = cap0 + up_h * (0.3 + 1.1 * lvl) * hs
        rr = (2.05 - 0.35 * lvl) * hs
        f.add(Torus(c, up_h, rr, rf(0.32)), k=0.06)  # horn bands
        for sx in (-1, 1):
            hb0 = c + sd_h * sx * rr * 0.9
            f.add(Tube([hb0, hb0 + fwd_h * 1.0 + up_h * 0.2, hb0 + fwd_h * 1.4 - sd_h * sx * 0.6 + up_h * 0.7],
                       [rf(0.36), rf(0.3), rf(0.24)]), k=0.05)  # horns curling to the front
    f.add(Sphere(cap0 + up_h * 3.6 * hs, 0.5), k=0.15)  # knob
    # ---- arm bands, wristlets, hands, bow and arrow
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        f.add(Torus(sh + (el - sh) * 0.55, _n(el - sh), 0.95 * s, rf(0.3)), k=0.05)
        f.add(Torus(wr - (wr - el) * 0.1, _n(wr - el), 0.7 * s, rf(0.38)), k=0.05)
        f.add(Ellipsoid(J[("hand", sx)], np.array([0.6, 0.6, 0.75]) * s), k=0.3)  # fist
    hl, hr = J[("hand", 1)], J[("hand", -1)]
    b_out = _n(hl - hr)  # the bow bends away from the archer
    bow = [hl + np.array([0, 0, 6.0]) + b_out * 0.4, hl + np.array([0, 0, 3.2]) + b_out * 1.0, hl,
           hl + np.array([0, 0, -3.2]) + b_out * 1.0, hl + np.array([0, 0, -6.0]) + b_out * 0.4]
    f.add(Tube(bow, [rf(0.36), rf(0.42), 0.5, rf(0.42), rf(0.36)]), k=0.08)
    for tip in (bow[0], bow[-1]):
        f.add(Cone(tip, tip + np.array([0, 0, 0.6 * np.sign(tip[2] - hl[2])]) + b_out * 0.7, rf(0.3), rf(0.26)), k=0.04)  # recurved ears
        f.add(Cone(tip, hr, rf(0.2), rf(0.2)), k=0.02)  # string
    arrow_tip = hl + b_out * 2.6
    f.add(Cone(hr - b_out * 0.6, arrow_tip, rf(0.22), rf(0.22)), k=0.03)
    f.add(Cone(arrow_tip, arrow_tip + b_out * 1.0, rf(0.36), rf(0.2)), k=0.03)  # head
    for sg in (-1, 1):
        f.add(Cone(hr - b_out * 0.2, hr - b_out * 1.0 + np.array([0, 0, sg * 0.4]), rf(0.22), rf(0.2)), k=0.02)  # fletching
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    TOP = float(J["crown"][2] - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    # ---- ground: a broken gate-pillar stump with a winged sun disc, pebbles
    gops = []
    pc = np.array([-15.0, 12.0, H])
    gops.append(("add", Box(pc + np.array([0, 0, 3.4]), np.array([2.6, 2.6, 3.4]), 0.4, rot_matrix(0, 0, 20)), 0.1))
    gops.append(("sub", Box(pc + np.array([0.8, 0.0, 7.6]), np.array([3.4, 3.4, 1.6]), 0.3, rot_matrix(14, -10, 20)), 0.2))  # broken top
    M = rot_matrix(0, 0, 20)
    fc = pc + M @ np.array([0, -2.65, 3.4])
    gops.append(("add", Sphere(fc, 0.8), 0.05))  # sun disc
    for sg in (-1, 1):
        for k_ in range(3):
            gops.append(("add", Cone(fc + M @ np.array([sg * 0.6, 0, 0.1 - 0.2 * k_]),
                                     fc + M @ np.array([sg * (2.0 - 0.3 * k_), 0, 0.5 - 0.35 * k_]), rf(0.28), rf(0.2)), 0.03))  # wings
    for (x, y, r) in [(-18.0, -8.0, 0.9), (4.0, 20.0, 0.7), (19.0, 2.0, 0.8), (-6.0, -20.0, 0.6), (12.0, -17.0, 1.1)]:
        gops.append(("add", Ellipsoid((x, y, H), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    gf = field_from_ops(gops, config.vox(0.1), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + gf.to_manifold() + m


def measure_height(m):
    """Top of the head above the base top (cap excluded)."""
    return TOP

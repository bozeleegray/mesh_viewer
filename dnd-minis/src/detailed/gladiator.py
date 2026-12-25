"""Gladiator, Medium, 25 mm base: an arena champion in a low fighting lunge, left foot forward, a round
shield braced high on the left arm and a spear drawn back overhand at head height in the right fist, the
point levelled forward over the shield rim for the thrust.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `boot_ops`, `head_ops`),
heavy in the chest and shoulders. Armour (studded leather, SRD 5.1): a moulded leather cuirass over the
ribcage with a rolled lower edge and rows of domed studs front and back; a broad belt with a square plate;
a skirt of leather strips (pteruges) hanging from the belt, each with a stud near its tip. The spear arm
is sheathed in a manica of overlapping bands from the shoulder to the wrist, under a tall, curved
shoulder guard that rises beside the head. The forward (left) leg wears a greave with a knee disc and a
rolled top edge; the other shin is bound in cloth wraps. Low laced sandal-boots.

Head: an open-faced helmet (rounded skull, a broad flat brim, cheek-guard lobes, a tall crest fin from brow
to nape with a forward-curling front and grooved sides) over a short-bearded face set in a scowl.

Spear: an ash shaft with a leaf-shaped blade (midrib, socket and two binding rings) and a butt spike.
Shield: a round parma with a domed boss, a raised inner ring, a rolled rim and a ring of rivets.

Base (earth, as arena sand): a dropped wooden practice sword, scuffed drag marks and a few stones.

SRD 5.1 Gladiator (HP 112).

Conventions: millimetres, Z up, the gladiator faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _basis, _n
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.human import (Blade, add_strap, arm_ops, boot_ops, fist_ops, head_ops, leg_ops, solve_pose,
                            surface_ring, torso_ops)

META = {"name": "Gladiator", "diam": 25.0, "size": "M", "height": 30.0, "color": (150, 128, 104)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "gladiator",
        "weapons": ["spear", "shield"], "gear": ["crested helmet", "manica", "greave", "shoulder guard", "belt",
        "practice sword"], "armor": "leather", "features": ["beard", "studs", "pteruges", "sandals", "muscular"],
        "pose": "lunging, spear drawn back"}
INFO = {}


def pose(H):
    Z = lambda z: H + z  # noqa: E731
    return {"scale": 1.0, "pelvis": (0.2, 0.9, Z(12.6)), "pelvis_rot": (4, 0, -16), "chest_rot": (10, 0, -10),
            "head_rot": (-12, 0, 20), "head_scale": 1.12,
            "ankle": {-1: (-2.6, 5.0, Z(1.35)), 1: (2.7, -3.6, Z(1.35))},
            "toe": {-1: (-0.55, -0.85, 0.0), 1: (0.15, -1.0, 0.0)},
            "knee_pole": {-1: (-0.3, -1.0, -0.2), 1: (0.25, -1.0, 0.0)},
            "hand": {-1: (-6.0, 2.4, Z(25.0)), 1: (3.9, -4.6, Z(18.6))},
            "elbow_pole": {-1: (-1.0, 0.5, -0.4), 1: (1.0, -0.1, -0.7)}}


# ------------------------------------------------------------------ weapons
def spear_ops(hand, ax, s):
    """Spear gripped at `hand`, shaft along ax (the point toward +ax). Returns (ops, tip)."""
    rh = config.r_haft(0.4)
    rf = config.r_feature
    butt, sock = hand - ax * 8.2, hand + ax * 9.6
    ops = [("add", Cone(butt, sock, rh * 1.05, rh), 0.0)]
    ops.append(("add", Cone(butt - ax * 1.1, butt + ax * 0.3, rf(0.16), rh + 0.08), 0.06))  # butt spike
    ops.append(("add", Cone(sock - ax * 0.2, sock + ax * 1.3, rh + 0.18, rh + 0.05), 0.05))  # socket
    for t in (0.0, 0.75):
        ops.append(("add", Torus(sock + ax * t, ax, rh + 0.16, rf(0.15)), 0.03))  # binding rings
    nrm = _n(np.cross(ax, (0, 0, 1.0)))  # blade flat, facing sideways
    pts = [sock + ax * (1.2 + 4.0 * u) for u in np.linspace(0, 1, 9)]
    hw = [max(config.fdm_pick(0.3, 0.5), 0.9 * math.sin(math.pi * min(1.0, 0.15 + u * 1.05)) ** 0.7 * (1 - u ** 3))
          for u in np.linspace(0, 1, 9)]
    t = config.fdm_pick(0.62, 1.05)
    ops.append(("add", Blade(pts, hw, t, nrm), 0.05))
    for sg in (-1, 1):  # midrib
        ops.append(("add", Cone(pts[0] + nrm * sg * 0.25 * t, pts[-2] + nrm * sg * 0.25 * t, rf(0.2), rf(0.12)), 0.05))
    return ops, pts[-1]


def shield_ops(c, nrm, up, R=4.6):
    """Round parma centred on c facing nrm. Returns (ops, det)."""
    rf = config.r_feature
    u = _n(np.cross(up, nrm))
    v = np.cross(nrm, u)
    t = config.fdm_pick(0.42, 0.55)
    ops = [("add", _FlatEllipse(c, u, v, nrm, R, R, t), 0.0),
           ("add", Ellipsoid(c + nrm * 0.1, np.array([R * 0.98, R * 0.98, 0.55]), np.stack([u, v, nrm], 1)), 0.2)]  # dished face
    det = [("add", Torus(c + nrm * 0.25, nrm, R - 0.15, rf(0.42)), 0.06),  # rolled rim
           ("add", Torus(c + nrm * 0.62, nrm, R * 0.52, rf(0.22)), 0.05),  # raised inner ring
           ("add", Ellipsoid(c + nrm * 0.55, (1.25, 1.25, 0.95), np.stack([u, v, nrm], 1)), 0.12),  # boss
           ("add", Torus(c + nrm * 0.6, nrm, 1.35, rf(0.2)), 0.05)]  # boss flange
    for a in np.linspace(0, 2 * math.pi, 16, endpoint=False):  # rivets
        p = c + nrm * 0.62 + (math.cos(a) * u + math.sin(a) * v) * (R - 0.85)
        det.append(("add", Sphere(p, config.fdm_pick(0.22, 0.5)), 0.03))
    for a in np.linspace(0, 2 * math.pi, 4, endpoint=False):  # four bolts on the boss flange
        p = c + nrm * 0.75 + (math.cos(a + 0.4) * u + math.sin(a + 0.4) * v) * 1.35
        det.append(("add", Sphere(p, config.fdm_pick(0.2, 0.5)), 0.03))
    return ops, det


def practice_sword_ops(c, d, H):
    """Wooden rudis lying flat on the sand: blade along d, grip and round pommel."""
    d = _n(np.array([d[0], d[1], 0.0]))
    side = np.cross((0, 0, 1.0), d)
    z = H + 0.25
    t = config.fdm_pick(0.7, 1.05)
    pts = [c + d * (1.5 + 4.6 * u) + np.array([0, 0, z - c[2]]) for u in np.linspace(0, 1, 5)]
    hw = [0.55, 0.52, 0.5, 0.45, 0.32]
    ops = [("add", Blade(pts, hw, t, (0, 0, 1.0)), 0.05)]
    g0 = c + np.array([0, 0, z - c[2]])
    ops.append(("add", Box(g0 + d * 1.35, (0.95, 0.28, 0.38), 0.1, np.stack([side, d, (0, 0, 1.0)], 1)), 0.05))  # guard
    ops.append(("add", Cone(g0 + d * 1.2, g0 - d * 0.9, 0.36, 0.33), 0.05))  # grip
    ops.append(("add", Sphere(g0 - d * 1.15, 0.5), 0.05))  # pommel
    return ops


# ------------------------------------------------------------------ model
def build(seed=1112):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.092)
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    p = pose(H)
    J = solve_pose(p)
    s, Rc, Rp, Rh, hs = J["s"], J["Rc"], J["Rp"], J["Rh"], J["hs"]
    upc, fwdc, sidec = Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0]), Rc @ np.array([1.0, 0, 0])
    upp, fwdp = Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0])
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=-0.2, chest_mul=1.08)
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.0, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.97)
        bb, bd = boot_ops(J, sx, cuff=False, top=0.22, ground=H)
        ops += bb
        det += bd
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=1.08)
    ops += hb
    det += hd
    # cuirass: moulded leather over the ribcage, rolled lower edge
    ops.append(("add", Ellipsoid(Pc((0, 0.05, 0.1)), np.array([3.55, 2.5, 3.05]) * s, Rc), 0.5))
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(Pc((sx * 1.5, -1.45, 0.65)), np.array([1.6, 1.05, 1.3]) * s, Rc), 0.6))  # moulded pectorals
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 34.0), h)
    f.apply_ops(ops)
    idx = np.nonzero(np.abs(f.d) < 0.5)  # faint skin texture
    Pk = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    nA = Noise3(1.3, seed)
    f.d[idx] = (f.d[idx] + 0.035 * nA(Pk[:, 0], Pk[:, 1], Pk[:, 2])).astype(np.float32)
    for op, q, k in det:
        f.apply(q, op, k)
    # ---- cuirass details: lower edge roll, sternal groove, studs
    edge = surface_ring(f, Pc((0, 0.05, -2.55)), upc, fwdc, 0.0, n=36, out=0.05, t_max=8.0)
    for a, b in zip(edge, edge[1:] + edge[:1]):
        if np.linalg.norm(b - a) < 2.0:
            f.add(Cone(a, b, rf(0.3)), k=0.1)
    f.sub(Cone(Pc((0, -2.62, 1.4)), Pc((0, -2.55, -1.6)), 0.1 * s), k=0.06)  # sternal groove
    for zz in (-1.8, -0.9, 0.0):
        for a in np.linspace(-2.6, 2.6, 10):
            if abs(a) < 0.25:
                continue
            d = math.cos(a) * fwdc + math.sin(a) * sidec
            q = f.surface_point(Pc((0, 0.05, zz)), d, t_max=8.0)
            if q is not None:
                f.add(Sphere(q, config.fdm_pick(0.23, 0.5)), k=0.03)
    # ---- belt with a square plate
    wc = J["pelvis"] + Rp @ (np.array([0, 0, 1.55]) * s)
    belt = surface_ring(f, wc, upp, fwdp, 0.0, n=40, out=0.08)
    add_strap(f, belt, wc, 1.3 * s, config.fdm_min(0.5 * s, 1.0), k=0.1)
    q = f.surface_point(wc, fwdp, t_max=6.0)
    if q is not None:
        M = np.stack([Rp @ np.array([1.0, 0, 0]), fwdp, upp], 1)
        f.add(Box(q + fwdp * 0.35, (0.9, config.fdm_min(0.25, 0.5), 0.75), 0.12, M), k=0.05)
        f.sub(Box(q + fwdp * 0.68, (0.55, 0.12, 0.42), 0.06, M), k=0.03)
    # ---- pteruges: leather strips hanging from the belt, studded near the tips
    tst = config.fdm_pick(0.6, 1.0)
    for j in range(16):
        a = 2 * math.pi * (j + 0.5) / 16
        dirp = Rp @ np.array([math.sin(a), -math.cos(a), 0.0])
        top = f.surface_point(wc - upp * 0.7 * s, dirp, t_max=7.0)
        if top is None:
            continue
        L = 4.2 * s if abs(math.sin(a)) < 0.6 else 3.0 * s  # shorter over the hips so the legs can stride
        bot = top - upp * L + dirp * 0.75 * s
        side = np.cross(upp, dirp)
        mid = (top + bot) / 2 + dirp * 0.1
        ax = _n(bot - top)
        M = np.stack([side, _n(np.cross(ax, side)), ax], 1)
        f.add(Box(mid, (0.62 * s, 0.5 * tst, 0.5 * L), 0.2, M), k=0.08)
        f.add(Sphere(bot - ax * 0.55 + M[:, 1] * 0.5 * tst, config.fdm_pick(0.2, 0.5)), k=0.03)
    # ---- manica on the spear arm: overlapping bands, wider at their lower edge
    sh, el, wr = J[("sh", -1)], J[("elbow", -1)], J[("wrist", -1)]
    segs = [(sh, el, 1.18, 0.98, 5), (el, wr, 0.98, 0.78, 5)]
    for a, b, r0, r1, n in segs:
        for i in range(n):
            t0, t1 = i / n, (i + 1) / n
            p0, p1 = a + (b - a) * (t0 - 0.02), a + (b - a) * t1
            r = r0 + (r1 - r0) * t0
            f.add(Cone(p0, p1, r * s * 0.96, r * s * 1.07), k=0.04)
    f.add(Sphere(el, 1.08 * s), k=0.25)  # elbow cop
    # tall curved shoulder guard (galerus) rising beside the head on the spear side
    so = sh + sidec * -0.9 * s + upc * 1.0 * s
    gn = _n(-sidec * 1.0 + upc * 0.25)
    gu = _n(np.cross(gn, fwdc))
    gv = np.cross(gn, gu)
    tg = config.fdm_pick(0.38, 0.55)
    f.add(_FlatEllipse(so + gu * 1.3 * s, gu, gv, gn, 2.6 * s, 2.0 * s, tg), k=0.25)
    f.add(Ellipsoid(sh - sidec * 0.4 * s + upc * 0.2 * s, np.array([1.55, 1.6, 1.25]) * s, Rc), k=0.3)  # shoulder cap
    for i in range(3):  # stepped ridges on the guard
        f.add(Torus(so + gu * 1.3 * s + gn * tg, gn, (0.8 + 0.55 * i) * s, rf(0.16)), k=0.03)
    # ---- forward-leg greave with a knee disc; cloth wraps on the rear shin
    kn, an = J[("knee", 1)], J[("ankle", 1)]
    f.add(Cone(kn + (an - kn) * 0.12, an + (kn - an) * 0.2, 1.22 * s, 0.98 * s), k=0.12)
    f.add(Torus(kn + (an - kn) * 0.12, an - kn, 1.18 * s, rf(0.26)), k=0.06)  # rolled top
    f.add(Ellipsoid(kn + fwdp * 0.75 * s, np.array([0.95, 0.4, 0.95]) * s, _basis(fwdp, (0, 0, 1))), k=0.15)  # knee disc
    shin_f = f.surface_point(kn + (an - kn) * 0.5, -_n(np.cross(an - kn, (1.0, 0, 0))), t_max=4.0)
    if shin_f is not None:  # a raised spine down the front of the greave
        f.add(Cone(kn + (an - kn) * 0.18 + (shin_f - (kn + (an - kn) * 0.5)), shin_f + (an - kn) * 0.35, rf(0.2)), k=0.08)
    kr, ar = J[("knee", -1)], J[("ankle", -1)]
    for t in np.linspace(0.18, 0.72, 5):
        q = kr + (ar - kr) * t
        f.add(Torus(q, ar - kr, (1.02 - 0.22 * t) * s, rf(0.22)), k=0.06)
    for sx in (-1, 1):  # sandal lacing over the low boots
        a2 = J[("ankle", sx)]
        for zz in (0.25, 0.85):
            f.add(Torus(a2 + np.array([0, 0, zz]), (0, 0, 1.0), 0.98 * s, rf(0.18)), k=0.04)
    # ---- helmet: skull, broad brim, cheek guards, crest
    up_h, fwd_h = Rh @ np.array([0, 0, 1.0]), Rh @ np.array([0, -1.0, 0])
    f.add(Ellipsoid(P((0, 0.25, 0.55)), np.array([2.2, 2.45, 2.15]) * hs, Rh), k=0.12)
    f.add(_FlatEllipse(P((0, 0.25, -0.05)), Rh @ np.array([1.0, 0, 0]), Rh @ np.array([0, 1.0, 0]), up_h,
                       3.1 * hs, 3.35 * hs, config.fdm_pick(0.32, 0.5)), k=0.15)  # brim
    f.add(Torus(P((0, 0.25, -0.05)), up_h, 3.0 * hs, rf(0.24)), k=0.05)  # brim edge roll
    for sx in (-1, 1):
        f.add(Ellipsoid(P((sx * 1.85, -0.6, -1.0)), np.array([0.5, 1.05, 1.15]) * hs, Rh), k=0.2)  # cheek guards
    cr0 = P((0, -2.3, 2.0))
    crest = [P((0, -2.75, 1.45)), P((0, -2.55, 2.65)), P((0, -1.4, 3.55)), P((0, 0.4, 3.95)), P((0, 2.0, 3.45)), P((0, 2.85, 2.1))]
    hw_c = [0.45, 0.85, 1.05, 1.1, 0.95, 0.5]
    crest_in = [q - up_h * 0.55 * hs for q in crest]  # centreline pushed down into the dome
    f.add(Blade(crest_in, [w * hs for w in hw_c], config.fdm_pick(0.85, 1.1), Rh @ np.array([1.0, 0, 0])), k=0.15)
    if not config.FDM:
        for i in range(1, len(crest) - 1):  # grooves down the crest sides
            for sx in (-1, 1):
                o = Rh @ np.array([sx * 0.5 * config.fdm_pick(0.85, 1.1) + sx * 0.03, 0, 0])
                f.sub(Cone(crest[i] + o, crest[i] - up_h * 0.9 * hs + o, 0.07), k=0.02)
    f.add(Sphere(cr0 + fwd_h * 0.4 * hs, 0.45 * hs), k=0.1)  # curled front of the crest
    # face: short beard, scowl
    f.add(Ellipsoid(P((0, -1.35, -1.7)), np.array([1.35, 1.0, 0.85]) * hs, Rh), k=0.25)
    for x in np.linspace(-1.0, 1.0, 7):
        f.sub(Cone(P((x * 1.1, -1.95 + 0.45 * abs(x), -1.25)), P((x * 0.9, -2.15 + 0.35 * abs(x), -2.15)), 0.06 * hs), k=0.03)
    for sx in (-1, 1):
        f.add(Cone(P((sx * 0.15, -2.25, 0.42)), P((sx * 0.95, -2.1, 0.32)), rf(0.16 * hs)), k=0.08)  # knitted brows
    # ---- spear (right fist, overhand)
    hr = J[("hand", -1)]
    tgt = np.array([-2.6, -10.0, H + 22.6])
    ax = _n(tgt - hr)
    for op, q, k in sum(fist_ops(hr, -ax, (-0.6, 0.3, 1.0), s=s, rh=config.r_haft(0.4)), []):
        f.apply(q, op, k)
    sp, tip = spear_ops(hr, ax, s)
    for op, q, k in sp:
        f.apply(q, op, k)
    INFO["spear_tip_r"] = float(np.hypot(tip[0], tip[1]))
    # ---- shield on the left forearm, fist on the grip behind the boss
    hl, ell = J[("hand", 1)], J[("elbow", 1)]
    for op, q, k in sum(fist_ops(hl, (0, 0, 1.0), _n(ell - hl) * -1 + np.array([0, -0.3, 0]), s=s, rh=0.45), []):
        f.apply(q, op, k)
    sn = _n(np.array([0.3, -1.0, 0.05]))
    sc = hl + sn * 1.2 + np.array([0.0, 0.0, 0.6])
    so_, sd_ = shield_ops(sc, sn, (0, 0, 1.0))
    for op, q, k in so_ + sd_:
        f.apply(q, op, k)
    f.add(Cone(hl, (ell + hl) / 2 + sn * 0.6, 0.7 * s), k=0.3)  # forearm strap to the shield back
    # trim to the base footprint, flatten the soles
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2)
                     - (R_top - 0.25)).astype(np.float32)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        INFO["dropped_pieces"] = sorted(round(q.volume(), 3) for q in parts)[:-1]
        m_fig = max(parts, key=lambda q: q.volume())
    INFO["crown"] = float(J["crown"][2] - H)
    top = f.surface_point(P((0, 0.25, 0.5)), up_h, t_max=6.0)
    INFO["helmet_top"] = float(top[2] - H) if top is not None else None
    # ---- arena sand: dropped practice sword, drag scuffs, stones
    gops = practice_sword_ops(np.array([4.4, 4.6, H]), (0.35, 1.0, 0), H)
    for j in range(5):
        c = np.array([rng.uniform(-8, 8), rng.uniform(-8, 8), H + 0.05])
        if np.hypot(*c[:2]) > 9.5 or np.hypot(c[0] - 4.4, c[1] - 6.5) < 3.0 or min(
                np.hypot(c[0] - J[("ankle", sx)][0], c[1] - J[("ankle", sx)][1]) for sx in (-1, 1)) < 3.0:
            continue
        gops.append(("add", Ellipsoid(c, (rng.uniform(0.5, 0.9), rng.uniform(0.4, 0.7), 0.4), rot_matrix(0, 0, rng.uniform(0, 180))), 0.1))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg2 = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg2, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    for a, b in (((-2.6, 7.6), (-2.4, 5.8)), ((-1.6, 7.9), (-1.7, 6.0))):  # drag marks behind the rear foot
        g = Field((min(a[0], b[0]) - 1, min(a[1], b[1]) - 1, H - 1.0), (max(a[0], b[0]) + 1, max(a[1], b[1]) + 1, H + 0.6), config.vox(0.08))
        g.add(Cone((a[0], a[1], H + 0.1), (b[0], b[1], H + 0.1), 0.25), k=0.05)
        base = base - g.to_manifold()
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the helmet crest above the base top (the spear excluded)."""
    return INFO.get("helmet_top")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gladiator.py",
#  "items": [
#   {"id": "detail:gladiator", "name": "Gladiator", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/gladiator.jpg", "hp": 112, "armor_class": 16, "challenge": 5.0, "stat_block": "Gladiator (SRD 5.1)", "engraved": "HP 112",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["desert", "urban"],
#     "features": ["beard", "muscular", "pteruges", "sandals", "studs"],
#     "gear": ["belt", "crested helmet", "greave", "manica", "practice sword", "shoulder guard"],
#     "pose": ["lunging, spear drawn back"],
#     "race": ["human"],
#     "role": ["gladiator"],
#     "weapons": ["shield", "spear"]}}
#  ]}
# ///

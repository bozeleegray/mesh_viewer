"""Minotaur Skeleton, Large, 50 mm base: the towering bones of a minotaur risen from a labyrinth floor,
a huge notched double-bit greataxe gripped two-handed in a ready stance with its head raised out to the right,
its great horned bull skull lowered to charge, tattered hide and a rusted chain hanging from its pelvis.

Skeleton on the undead kit, given a minotaur's frame (built in the 25 mm frame, like the Skeleton Warrior,
and scaled x1.75 onto the 50 mm base, like the Androsphinx): a massive barrel ribcage and broad shoulders
(`undead.ribcage_ops` at s 1.62), a heavy pelvis, an anatomical spine and a bull's neck of thick cervical
vertebrae with tall spinous processes. The Skeleton Warrior's long bones are inflated (`thick`) to massive
proportions. The legs end in digitigrade hind feet (`hoof_ops`): a raised hock, a fused cannon bone, a
fetlock, pasterns and cloven, hoof-like toe bones. Finger bones grip the haft (`undead.bone_grip_ops`).
Skull: a long bull skull with a broad, flat brow, deep eye sockets, zygomatic arches, a hinged jaw with its
condyle and ramus, a long snout with nasal openings, two rows of grinding teeth, and two great horns rising
from bosses ringed with growth rings, sweeping out, forward and up, one with a broken tip. Greataxe: a long
haft with a socket block, a top spike, bindings and two broad, bearded crescent bits notched along the edge.
Hide: strips that hug the hips, then hang and flare, with torn edges and rotted holes.

Base (flagstone): a labyrinth floor with a stepped, broken wall of staggered masonry courses round a solid
core (the joints never cut through it), fallen blocks and rubble, scattered bones and a horn shard.

Engraved HP 67 (SRD 5.1 Minotaur Skeleton).

Conventions: millimetres, Z up, the skeleton faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.parts import bezier_tube_ops, bone_ops
from detailed.skeleton_warrior import femur_ops, forearm_ops, humerus_ops, patella_ops, tibia_ops
from detailed.undead import bone_grip_ops, ik, pelvis_ops, ribcage_ops, spine_ops, tube_ops

SCALE = 1.75
META = {"name": "Minotaur Skeleton", "diam": 50.0, "size": "L", "height": 50.0, "color": (214, 204, 182)}
TAGS = {"category": "monster", "race": "minotaur skeleton", "creature_type": "undead", "role": "brute",
        "weapons": ["greataxe", "gore"], "gear": ["greataxe", "chain"], "armor": "none",
        "features": ["bull skull", "horns", "bones", "notched axe"], "pose": "wide stance, axe across body"}
TOP = None


def thick(ops, dr):
    """Inflate every added primitive by dr: the Skeleton Warrior's long bones made massive for a minotaur."""
    return [(op, Displace(p, lambda X, Y, Z: -dr, dr), k) if op == "add" else (op, p, k) for op, p, k in ops]


def hoof_ops(ball, fwd, ground, rf):
    """A bull's hind foot bones: digitigrade, the heel (hock) raised high, a single fused cannon bone down to the
    fetlock, two short pasterns and a cloven pair of hoof-like toe bones splayed slightly on the ground.
    Returns (ops, ankle)."""
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = _n(np.cross(f, (0, 0, 1.0)))
    up = np.array([0, 0, 1.0])
    B = np.array([ball[0], ball[1], ground], float)
    A = B - f * 1.9 + up * 3.4  # hock / ankle
    fet = B - f * 0.35 + up * 1.05  # fetlock
    ops = [("add", Ellipsoid(A, (0.7, 0.75, 0.6), np.stack([sd, f, up], 1)), 0.0),  # tarsus knot
           ("add", Cone(A - f * 0.55 + up * 0.1, A - f * 1.3 + up * 0.6, 0.5, 0.42), 0.15),  # calcaneal point of the hock
           ("add", Cone(A, fet, 0.52, 0.46), 0.12),  # cannon bone
           ("add", Ellipsoid(fet, (0.72, 0.55, 0.5), np.stack([sd, f, up], 1)), 0.15)]  # fetlock
    for s_ in (-1, 1):
        dv = _n(f + sd * s_ * 0.18)
        pa = fet + sd * s_ * 0.3 + up * -0.1
        pb = B + sd * s_ * 0.42 + f * 0.35 + up * 0.5
        ops += [("add", Cone(pa, pb, 0.34, 0.32), 0.06),  # pastern
                ("add", Sphere(pb, 0.36), 0.05)]
        hc = B + sd * s_ * 0.48 + dv * 0.95 + up * 0.38
        ops.append(("add", Ellipsoid(hc, (0.4, 0.78, 0.4), np.stack([_n(np.cross(dv, up)), dv, up], 1)), 0.08))  # hoof-like distal bone
        ops.append(("add", Cone(hc + dv * 0.5 - up * 0.05, hc + dv * 0.95 - up * 0.2, 0.3, rf(0.24)), 0.06))  # its pointed toe
    return ops, A


def bull_skull_ops(c, R, rf):
    """Long bull skull facing local -Y. Returns (add ops, sub ops, horn tips)."""
    P = lambda q: c + R @ np.asarray(q, float)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), r, R)  # noqa: E731
    adds = [("add", E((0, 0.2, 0.3), (1.9, 1.8, 1.5)), 0.0),  # cranium
            ("add", E((0, -1.2, 0.9), (2.0, 0.9, 0.6)), 0.4),  # broad flat brow
            ("add", E((0, -3.0, -0.6), (1.15, 2.4, 0.9)), 0.6),  # long snout
            ("add", E((0, -4.8, -1.0), (1.0, 0.8, 0.75)), 0.4),  # muzzle tip
            ("add", E((0, -2.6, -2.0), (0.9, 2.2, 0.4)), 0.3)]  # lower jaw, slightly open
    for sx in (-1, 1):
        adds.append(("add", E((sx * 1.35, -1.4, 0.2), (0.6, 0.7, 0.6)), 0.3))  # orbit rims
        adds += [("add", Cone(P((sx * 1.4, -1.9, -0.35)), P((sx * 1.3, -0.4, -0.9)), 0.3, 0.3), 0.15),  # zygomatic arch
                 ("add", E((sx * 1.05, -0.35, -1.25), (0.42, 0.45, 0.55)), 0.15),  # jaw hinge: the condyle in its socket
                 ("add", Cone(P((sx * 1.0, -0.4, -1.35)), P((sx * 0.85, -1.5, -2.15)), 0.36, 0.34), 0.12),  # jaw ramus
                 ("add", E((sx * 1.55, -0.55, 0.95), (0.75, 0.75, 0.7)), 0.3)]  # horn boss (the pedicle)
    subs = []
    for sx in (-1, 1):
        subs.append(("sub", E((sx * 1.35, -1.75, 0.25), (0.48, 0.5, 0.5)), 0.12))  # eye sockets
        subs.append(("sub", E((sx * 0.4, -5.3, -0.8), (0.28, 0.3, 0.4)), 0.06))  # nostrils
        subs.append(("sub", E((sx * 1.1, -3.0, -0.6), (0.3, 1.2, 0.35)), 0.1))  # cheek fenestrae
    tips = []
    for sx in (-1, 1):
        r0 = P((sx * 1.6, -0.6, 1.0))
        r1 = P((sx * 4.4, -0.6, 1.6))
        r2 = P((sx * 5.4, -3.2, 3.6))
        hp = bezier_tube_ops(r0, r1, r2, 0.9, rf(0.34), n=14, k=0.2)
        adds += hp[:1] + [(op, pr, 0.05) for op, pr, _k in hp[1:]]
        for j, u in enumerate((0.08, 0.16, 0.24)):  # growth rings at the horn base
            q = (1 - u) ** 2 * r0 + 2 * (1 - u) * u * r1 + u * u * r2
            tg = _n(2 * (1 - u) * (r1 - r0) + 2 * u * (r2 - r1))
            adds.append(("add", Torus(q, tg, 0.84 - 0.04 * j, 0.14), 0.06))
        tips.append(r2)
    for j in range(5):  # grinding teeth
        for sx in (-1, 1):
            q = P((sx * 0.65, -2.0 - 0.6 * j, -1.45))
            adds.append(("add", Box(q, np.array([0.18, 0.25, 0.25]), 0.05, R), 0.04))
            adds.append(("add", Box(P((sx * 0.62, -2.0 - 0.6 * j, -1.75)), np.array([0.17, 0.24, 0.22]), 0.05, R), 0.04))  # lower row
    return adds, subs, tips


def build(seed=1067):
    global TOP
    D = 25.0
    R_b, H, R_top = base_dims(D)
    R50, H50, R_top50 = base_dims(META["diam"])
    h = config.vox(0.085)
    Z = lambda z: H + z  # noqa: E731
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    ground = H - 0.05
    pel_c, pel_R = np.array([0.0, 0.8, Z(13.4)]), rot_matrix(6, 0, 8)
    chest_c, chest_R = np.array([0.0, -0.2, Z(20.2)]), rot_matrix(16, 0, 8)
    pv, pinfo = pelvis_ops(pel_c, pel_R, 1.38)
    rc, cinfo = ribcage_ops(chest_c, chest_R, 1.62, r=0.38, droop=1.0, curved_scapula=True)  # a massive barrel chest
    ops = pv + rc
    back = _n(chest_R @ np.array([0, 1.0, 0]))
    skull_c = chest_c + chest_R @ np.array([0, -2.6, 6.4])
    skull_R = rot_matrix(-6, 0, 6)  # lowered to charge but raised enough that the face reads
    neck_top = skull_c + skull_R @ np.array([0, 1.4, -1.4])
    sp = [pinfo["sacrum_top"]] + cinfo["spine"] + [neck_top]
    sp.insert(1, (pinfo["sacrum_top"] + cinfo["spine"][0]) / 2 + back * 0.2)
    ops += spine_ops(sp, back, anatomical=True)
    # a bull's heavy neck: thick cervical vertebrae with tall spines for the hump muscles, from the thorax to the skull
    n0 = cinfo["spine"][-1]
    for j in range(5):
        u = (j + 0.5) / 5
        q = n0 + (neck_top - n0) * u + back * 0.5 * math.sin(math.pi * u)
        tg = _n(neck_top - n0)
        ops.append(("add", Ellipsoid(q, (0.95, 0.7, 0.42), np.stack([_n(np.cross(tg, back)), _n(np.cross(np.cross(tg, back), tg)), tg], 1)), 0.08))
        ops.append(("add", Cone(q + back * 0.4, q + back * (1.7 - 0.25 * j) + tg * -0.3, 0.32, rf(0.26)), 0.08))  # spinous process
        for sx in (-1, 1):
            ops.append(("add", Sphere(q + _n(np.cross(tg, back)) * sx * 0.85 + back * 0.2, 0.3), 0.08))  # transverse processes
    # legs: a wide, low stance
    feet = {1: ((4.4, -3.8), (0.25, -1.0)), -1: ((-4.2, 3.2), (-0.3, -1.0))}
    for sx, (ball, fw) in feet.items():
        fo, A = hoof_ops(ball, fw, ground, rf)
        Hp = pinfo["hips"][sx]
        K = ik(Hp, A, 6.2, 5.6, np.array([sx * 0.4, -1.0, 0.1]))
        lat = np.array([sx, 0, 0.0])
        fe, kfront = femur_ops(Hp, K, lat, (0, -1, 0))
        ops += thick(fe + patella_ops(K, _n(K - Hp), kfront) + tibia_ops(K, A, lat, kfront), 0.16) + fo
    # arms: both hands on the axe haft, held across the body
    hax = _n(np.array([-1.05, -0.25, 1.0]))  # haft axis, butt low on the left, head high out to the right
    hc = chest_c + np.array([0.2, -5.0, -2.4])
    grips = {1: hc - hax * 1.9, -1: hc + hax * 1.9}
    arms = {}
    for sx in (-1, 1):
        S = cinfo["shoulders"][sx]
        W = grips[sx] + np.array([sx * 0.2, 0.8, -0.2])
        E = ik(S, W, 5.2, 4.6, np.array([sx * 1.0, 0.4, -0.6]))
        arms[sx] = (E, W)
        lat = np.array([sx, 0, 0.0])
        out = _n((E - S) / np.linalg.norm(E - S) + (E - W) / np.linalg.norm(E - W))
        hu, side = humerus_ops(S, E, lat, out)
        ops += thick(hu + forearm_ops(E, W, out, side), 0.12)
    rhh = config.r_haft(0.5)
    hands = []
    for sx in (-1, 1):
        hands += bone_grip_ops(grips[sx], hax, arms[sx][1], rhh + 0.12)
    # ---- greataxe
    butt, top = hc - hax * 6.0, hc + hax * 10.5
    axe = [("add", Cone(butt, top, rhh, rhh), 0.0), ("add", Sphere(butt, rhh * 1.5), 0.15)]
    for t in (0.3, 0.45):  # grip wraps
        q = butt + (top - butt) * t
        axe.append(("add", Torus(q, hax, rhh + 0.05, 0.22), 0.04))
    blade_dir = _n(np.cross(hax, np.array([0, 1.0, 0])))  # the bit faces out to the right side
    if blade_dir[0] > 0:
        blade_dir = -blade_dir
    flat = _n(np.cross(hax, blade_dir))
    Ra = np.stack([blade_dir, hax, flat], 1)
    bh = top - hax * 2.0
    tb = config.fdm_pick(0.42, 0.5)
    axe += [("add", Box(bh, np.array([1.1, 1.5, 0.75]), 0.25, Ra), 0.1),  # socket block round the haft
            ("add", Cone(top - hax * 0.4, top + hax * 1.6, 0.55, rf(0.32)), 0.1)]  # top spike
    for sb in (-1, 1):  # a double bit: two broad, bearded crescent blades, the right one a touch larger
        sc = 1.0 if sb > 0 else 0.85
        axe += [("add", Box(bh + blade_dir * sb * 1.9 * sc, np.array([1.2 * sc, 1.25 * sc, tb]), tb * 0.95, Ra), 0.15),  # cheek
                ("add", Ellipsoid(bh + blade_dir * sb * 3.5 * sc, (1.2 * sc, 4.0 * sc, tb), Ra), 0.35),  # crescent bit
                ("sub", Ellipsoid(bh + blade_dir * sb * 2.0 * sc - hax * 3.6 * sc, (1.4, 1.5, 1.2), Ra), 0.2),  # beard hollow
                ("sub", Ellipsoid(bh + blade_dir * sb * 2.0 * sc + hax * 3.6 * sc, (1.3, 1.3, 1.2), Ra), 0.2),  # upper horn hollow
                ("add", Cone(bh + blade_dir * sb * 1.0, bh + blade_dir * sb * 4.4 * sc, rf(0.3), rf(0.3)), 0.1)]  # spine rib
        for j in range(4):  # edge notches
            q = bh + blade_dir * sb * 4.75 * sc + hax * (-2.4 + 1.6 * j) * sc
            axe.append(("sub", Sphere(q, 0.38), 0.03))
    for t_ in (0.62, 0.7):  # langets binding the head to the haft
        axe.append(("add", Torus(butt + (top - butt) * t_, hax, rhh + 0.06, 0.2), 0.04))
    sk_add, sk_sub, tips = bull_skull_ops(skull_c, skull_R, rf)
    allops = ops + axe + hands + sk_add
    los, his = zip(*[p.bbox() for op, p, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.0, np.max(his, 0) + 1.0
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    f.apply_ops(ops + sk_add)
    for op, p, k in sk_sub:
        f.apply(p, op, k)
    # bone surface: faint pitting
    idx = np.nonzero(np.abs(f.d) < 0.3)
    Pk = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    nA = Noise3(0.45, seed)
    f.d[idx] = (f.d[idx] + 0.025 * nA(Pk[:, 0], Pk[:, 1], Pk[:, 2])).astype(np.float32)
    f.apply_ops(axe + hands)
    # broken tip on the left horn
    f.sub(Sphere(tips[1] + np.array([0.2, -0.2, 0.3]), 0.55), k=0.05)
    # ---- rotted hide kilt scraps and a rusted chain round the pelvis
    pu = pel_R @ np.array([0, 0, 1.0])
    th = config.fdm_pick(0.2, 0.3)
    for j in range(9):  # tattered hide: strips that hug the hips, then hang and flare, with ragged ends and holes
        a = -math.pi * 0.85 + j * math.pi * 1.7 / 8 + rng.uniform(-0.08, 0.08)
        d = pel_R @ np.array([math.sin(a), -math.cos(a), 0])
        tg = _n(np.cross(pu, d))
        top_ = pel_c + pu * 0.7 + d * 2.75
        ln = rng.uniform(2.4, 3.6)
        w = rng.uniform(0.55, 0.85)
        mid = top_ - pu * ln * 0.45 + d * 0.15
        bot = mid - pu * ln * 0.55 + d * rng.uniform(0.4, 0.7) + tg * rng.uniform(-0.3, 0.3)
        for a_, b_, ww, kk in ((top_, mid, w, 0.12), (mid, bot, w * 0.85, 0.06)):
            zz = _n(b_ - a_)
            xx = _n(tg - zz * (tg @ zz))
            Rk = np.stack([xx, np.cross(zz, xx), zz], 1)
            f.add(Box((a_ + b_) / 2, np.array([ww, th, np.linalg.norm(b_ - a_) / 2 + 0.15]), th * 0.95, Rk), k=kk)
        zz = _n(bot - mid)
        xx = _n(tg - zz * (tg @ zz))
        for q_ in (-0.55, 0.05, 0.5):  # ragged, torn lower edge
            f.sub(Sphere(bot + zz * 0.3 + xx * q_ * w + zz * rng.uniform(-0.25, 0.1), rng.uniform(0.25, 0.38)), k=0.04)
        if j % 3 == 1:  # a rotted hole
            f.sub(Ellipsoid(mid + zz * 0.3 + xx * rng.uniform(-0.2, 0.2), (0.22, 0.6, 0.28), Rk), k=0.04)
    links = [pel_c + pu * 0.9 + pel_R @ np.array([2.6 * math.cos(a), 2.4 * math.sin(a), -0.6 * math.sin(a) ** 2]) for a in np.linspace(-0.3, math.pi + 0.3, 14)]
    for i, q in enumerate(links):
        tg = _n(links[min(i + 1, len(links) - 1)] - links[max(i - 1, 0)])
        nrm = _n(np.cross(tg, (0, 0, 1))) if i % 2 else np.array([0, 0, 1.0])
        f.add(Torus(q, nrm, 0.42, 0.2), k=0.03)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top50 - 0.4) / SCALE).astype(np.float32)
    tp = f.surface_point(skull_c, (0, 0, 1), t_max=4.0)
    TOP = float((tp[2] - H) * SCALE) if tp is not None else float((skull_c[2] + 1.8 - H) * SCALE)
    m_body = f.to_manifold()
    parts = m_body.decompose()
    if len(parts) > 1:
        m_body = max(parts, key=lambda q: q.volume())
    # ---- labyrinth floor: a broken wall stub, scattered bones, a horn shard
    # labyrinth wall stub: dressed blocks laid in staggered courses round a solid core (the joints never cut
    # through), broken off in steps, with fallen blocks and rubble at its foot
    Rw = rot_matrix(0, 0, 30)
    wc = np.array([-7.4, 6.4, H])
    W = lambda q: wc + Rw @ np.asarray(q, float)  # noqa: E731
    ch = 0.95  # course height
    tops = {-3: 5, -2: 5, -1: 4, 0: 4, 1: 3, 2: 2}  # courses standing at each block slot: a stepped break
    gops = [("add", Box(W((0, -0.2, 1.6)), np.array([1.0, 3.2, 1.6]), 0.1, Rw), 0.0)]  # core (under course 4)
    for cidx in range(5):
        off = 0.0 if cidx % 2 == 0 else 0.7
        for slot in range(-3, 3):
            if cidx >= tops[slot] or (cidx == tops[slot] - 1 and (slot + cidx) % 3 == 0 and cidx > 1):
                continue
            y0 = slot * 1.4 + off
            if y0 + 0.7 > 3.4 or y0 - 0.7 < -3.8:
                continue
            jit = rng.uniform(-0.04, 0.04)
            gops.append(("add", Box(W((jit, y0, ch * (cidx + 0.5))), np.array([1.18, 0.64, ch / 2 - 0.06]), 0.12, Rw), 0.02))
        if cidx < 4:  # inner core grows with the courses so the joints stay shallow
            gops.append(("add", Box(W((0, -1.2 + 0.0 * cidx, ch * (cidx + 0.5))), np.array([1.02, max(0.5, 2.7 - 0.55 * cidx), ch / 2]), 0.05, Rw), 0.0))
    for q, rot, sz in (((1.9, 1.6, 0.42), (8, 4, 20), (0.62, 0.66, 0.42)), ((2.3, 3.2, 0.4), (-6, 10, 65), (0.55, 0.6, 0.4)),
                       ((0.4, 4.4, 0.36), (14, -8, 40), (0.5, 0.52, 0.36))):
        gops.append(("add", Box(W(q), np.array(sz), 0.1, Rw @ rot_matrix(*rot)), 0.05))  # fallen blocks
    for _ in range(9):  # rubble
        q = W((rng.uniform(1.3, 3.0), rng.uniform(-2.5, 4.2), 0.18))
        gops.append(("add", Ellipsoid(q, rng.uniform(0.28, 0.45, 3), rot_matrix(*rng.uniform(-30, 30, 3))), 0.06))
    gops += bone_ops(np.array([6.0, 6.0, H + 0.4]), np.array([9.0, 2.5, H + 0.4]), r=0.45, knob=0.8)
    gops += bone_ops(np.array([-8.6, -3.0, H + 0.4]), np.array([-6.0, -6.5, H + 0.4]), r=0.4, knob=0.7)
    gops += bezier_tube_ops(np.array([7.0, -6.0, H + 0.4]), np.array([8.4, -6.6, H + 0.6]), np.array([9.2, -5.2, H + 0.8]), 0.6, rf(0.3), n=8)
    gf = field_from_ops(gops, config.vox(0.08), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    Xg, Yg, _ = gf.grid()
    gf.d = np.maximum(gf.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top50 - 0.6) / SCALE).astype(np.float32)
    fig = (gf.to_manifold() + m_body).scale((SCALE, SCALE, SCALE))
    fig = fig.translate((0.0, 0.0, H50 - SCALE * H))
    base, _ = textured_base(META["diam"], "flagstone", seed=seed)
    return base + fig


def measure_height(m):
    """Top of the skull above the base top (horns and axe excluded)."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/minotaur_skeleton.py",
#  "items": [
#   {"id": "detail:minotaur_skeleton", "name": "Minotaur Skeleton", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/minotaur_skeleton.jpg", "hp": 67, "armor_class": 12, "challenge": 2.0, "stat_block": "Minotaur Skeleton (SRD 5.1)", "engraved": "HP 67",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["underdark"],
#     "features": ["bones", "bull skull", "horns", "notched axe"],
#     "gear": ["chain", "greataxe"],
#     "immunity": ["poison"],
#     "origin": ["greek", "roman"],
#     "pose": ["wide stance, axe across body"],
#     "race": ["minotaur skeleton"],
#     "role": ["brute"],
#     "vulnerability": ["bludgeoning"],
#     "weapons": ["gore", "greataxe"]}}
#  ]}
# ///

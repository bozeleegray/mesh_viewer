"""Wight, Medium, 25 mm base: a barrow-lord risen from its tomb, striding forward with its longsword raised
overhead to strike, the left hand thrust out, clawed fingers spread to drain the life from its victim.
It wears the corroded war gear it was buried in: a rust-pitted breastplate with riveted pauldrons over
a mail skirt, a tarnished circlet on its brow, and a long burial cloak that hangs from its shoulders
in tatters to the ground behind it.

Body on the clothed human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `boot_ops`,
`head_ops`, `fist_ops`), wasted: narrow sleeves and legs, the face drawn tight over the skull, with
hollow cheeks, deep sockets and a burning point of light in each, a lipless mouth bared on long teeth,
and a few long straggling locks. The free hand is bony, fingers hooked into claws (`ghoul._hand`).
The sword is the arming sword from the parts kit (`parts.sword_ops`) with notches and rust pits
(`undead.notch_and_rust_ops`). The cloak is a membrane panel (`membrane.membrane_ops`) between the two
shoulder-to-hem edges, its hem scalloped and torn into tongues that trail on the floor.

Detail pass (#753): the kit's abdomen, hips and buttocks are pulled in for a wasted corpse, and the mail
skirt is an A-line from a narrow, belted waist; the skirt carries real mail rings (`tailor.mail_texture`,
confined to a cylinder round the skirt so none land on the cloak); the breastplate has a rolled rim round
its lower edge and arm-holes, and a two-lame gorget; the cloak hangs in deep vertical folds (smoothed
lines sampled on its outer face) with rents torn through its lower part. FDM: no teeth or rents, and a
narrower urn mouth.

Base (flagstone): the barrow floor, a cracked burial urn, scattered bones and a toppled grave marker.

Engraved HP 45 (SRD 5.1 Wight).

Conventions: millimetres, Z up, the wight faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, boot_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.membrane import membrane_ops, polyline
from detailed.parts import bezier_tube_ops, bone_ops, sword_ops
from detailed.undead import notch_and_rust_ops
from detailed.tailor import mail_texture

META = {"name": "Wight", "diam": 25.0, "size": "M", "height": 31.0, "color": (128, 124, 116)}
TAGS = {"category": "monster", "race": "wight", "creature_type": "undead", "role": "barrow lord",
        "weapons": ["longsword", "life drain"], "gear": ["circlet", "cloak", "burial urn"], "armor": "mixed",
        "features": ["glowing eyes", "gaunt face", "breastplate", "mail skirt", "tattered cloak", "claws"],
        "pose": "striding, sword raised overhead, hand clawing forward"}
HEAD_TOP = None


def build(seed=4545):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.108)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.0, "pelvis": (0.0, 0.6, Z(15.6)), "pelvis_rot": (4, 0, -6), "chest_rot": (10, 0, 10),
            "head_rot": (-6, 0, -6), "span_mul": 0.9,
            "ankle": {-1: (-1.9, 3.6, Z(1.9)), 1: (2.2, -3.0, Z(1.9))},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.15, -1.0, 0.0)},
            "knee_pole": {-1: (-0.1, -1.0, 0.0), 1: (0.1, -1.0, 0.1)},
            "hand": {-1: (-3.0, 0.6, Z(31.0)), 1: (3.6, -7.6, Z(21.2))},
            "elbow_pole": {-1: (-1.0, 0.3, 0.0), 1: (0.6, 0.2, -1.0)}}
    J = solve_pose(pose)
    s = J["s"]
    ops, det = [], []
    # a wasted corpse: the kit's abdomen, hips and buttocks pulled in so nothing bellies under the armour
    for op, pr, k_ in torso_ops(J, belly=-1.0, chest_mul=0.92):
        if isinstance(pr, Ellipsoid):
            if np.allclose(pr.rad, np.array([3.05, 2.15, 2.0]) * s):
                pr.rad = np.array([2.2, 1.5, 1.9]) * s  # hips
            elif np.allclose(pr.rad, np.array([1.55, 1.25, 1.5]) * s):
                pr.rad = np.array([1.1, 0.8, 1.15]) * s  # buttocks
                pr.c = pr.c - J["Rp"] @ np.array([0, 0.35, 0]) * s
        ops.append((op, pr, k_))
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.95, bare_forearm=(sx == 1))
        ops += leg_ops(J, sx, trouser=0.98)
        b, d = boot_ops(J, sx, cuff=False, top=0.48, ground=Z(0.15))
        ops += b
        det += d
    hb, hd, P = head_ops(J, ears=True, hair=None, jaw=0.95)
    ops += hb
    det += hd
    # ---- armour: breastplate, pauldrons, mail skirt
    Pc = lambda q: J["chest"] + J["Rc"] @ (np.asarray(q, float) * s)  # noqa: E731
    Pp = lambda q: J["pelvis"] + J["Rp"] @ (np.asarray(q, float) * s)  # noqa: E731
    ops.append(("add", Ellipsoid(Pc((0, -0.3, 0.1)), np.array([3.3, 2.35, 3.3]) * s, J["Rc"]), 0.4))  # breastplate
    ops.append(("add", Cone(Pp((0, 0.1, 0.2)), Pp((0, 0.3, -4.4)), 2.25 * s, 3.05 * s), 0.3))  # mail skirt, A-line, to mid-thigh
    for sx in (-1, 1):
        sh = J[("sh", sx)]
        ops.append(("add", Ellipsoid(sh + J["Rc"] @ np.array([sx * 0.3, 0.1, 0.4]), np.array([1.8, 1.7, 1.2]) * s, J["Rc"]), 0.3))  # pauldron
    # ---- the free hand: bony, clawed, reaching
    hops = OpList()
    wr = J[("wrist", 1)]
    _hand(hops, wr, _n(J[("hand", 1)] - J[("elbow", 1)]), np.array([0.2, -0.2, -1.0]), s=1.0, spread=18.0, curl=30.0, talon=0.7)
    # ---- sword raised overhead in the right fist
    handR = J[("hand", -1)]
    blade_up = _n(np.array([0.25, 0.75, 0.6]))  # held back over the shoulder, ready to strike
    bl = 12.0
    tip = handR + blade_up * (bl + 1.6)
    sword = sword_ops(tip, -blade_up, blade_len=bl, spin=80.0) + notch_and_rust_ops(tip, -blade_up, bl, seed, spin=80.0)
    fb, fd = fist_ops(handR, -blade_up, _n(np.array([-1.0, 0.2, 0.3])), s=1.0, rh=config.r_haft(0.45))
    ops += fb
    det += fd
    # ---- the burial cloak: a panel between the two shoulder-to-hem edges, the hem torn
    back = J["Rc"] @ np.array([0, 1.0, 0])
    shL, shR = J[("sh", 1)] + back * 1.3, J[("sh", -1)] + back * 1.3
    hemL = np.array([4.6, 7.2, Z(0.6)])
    hemR = np.array([-4.2, 8.0, Z(0.6)])
    A = polyline([shL, shL + np.array([1.2, 2.4, -6.0]), hemL])
    B = polyline([shR, shR + np.array([-1.2, 2.8, -6.0]), hemR])
    cloak = membrane_ops(A, B, config.fdm_pick(0.85, 1.1), nu=18, nv=8, scallop=0.12, sag=2.2, hint=(0, 1.0, 0.2))
    f = field_from_ops(ops + hops.ops + sword + cloak, h, pad=1.2)
    # ---- withered skin over the face, then the details
    for op, p, k in det:
        f.apply(p, op, k)
    for sx in (-1, 1):
        f.sub(Ellipsoid(P((sx * 1.3, -1.6, -0.95)), np.array([0.42, 0.5, 0.6]) * J["hs"]), k=0.25)  # hollow cheeks
        f.sub(Sphere(P((sx * 0.6, -2.25, -0.02)), 0.44 * J["hs"]), k=0.15)  # deeper sockets
        f.add(Sphere(P((sx * 0.6, -2.0, -0.04)), rf(0.24)), k=0.04)  # a burning point in each
    f.sub(Ellipsoid(P((0, -2.3, -1.5)), np.array([0.6, 0.3, 0.24]) * J["hs"]), k=0.08)  # lipless mouth
    for j in range(config.fdm_pick(6, 0)):  # long teeth (resin only: below the nozzle)
        x = -0.45 + 0.18 * j
        f.add(Cone(P((x, -2.0, -1.28)), P((x, -2.25, -1.62)), rf(0.18), rf(0.15)), k=0.03)
    for j in range(7):  # long straggling locks from the crown
        a = math.radians(-120 + 40 * j)
        q0 = P((1.6 * math.sin(a), 0.6 + 1.2 * math.cos(a) * 0.5, 1.4))
        q2 = q0 + np.array([0.5 * math.sin(a), 0.8, -rng.uniform(3.5, 5.0)])
        f.apply_ops(bezier_tube_ops(q0, q0 + np.array([0.6 * math.sin(a), 0.6, -1.0]), q2, rf(0.46), _tip(0.26), n=7, k=0.1))
    # circlet on the brow
    f.add(Torus(P((0, 0.15, 0.95)), J["Rh"] @ np.array([0, 0.18, 1.0]), 2.05 * J["hs"], rf(0.36)), k=0.06)
    f.add(Cone(P((0, -2.1, 1.0)), P((0, -2.25, 1.7)), rf(0.32), _tip(0.12)), k=0.05)  # its peak
    for op, p, k in hops.ops:
        f.apply(p, op, k)
    for op, p, k in sword:
        f.apply(p, op, k)
    for op, p, k in cloak:
        f.apply(p, op, k)
    # the breastplate's rolled rim round its lower edge and arm-holes, and a gorget round the throat
    f.add(Torus(Pc((0, -0.35, -2.75)), J["Rc"] @ np.array([0, 0.25, 1.0]), 2.85 * s, rf(0.32)), k=0.08)
    for sx in (-1, 1):
        f.add(Torus(Pc((sx * 2.75, -0.1, 1.2)), _n(J["Rc"] @ np.array([sx * 1.0, 0, 0.35])), 1.35 * s, rf(0.3)), k=0.08)
    g0 = Pc((0, 0.15, 2.5))
    gax = _n(J["neck"] - g0)
    for j, (r_, dz) in enumerate(((1.75, 0.0), (1.55, 0.55))):  # two overlapping lames
        f.add(Cone(g0 + gax * (dz - 0.1), g0 + gax * (dz + 0.5), (r_ + 0.15) * s, r_ * s), k=0.12)
    f.add(Torus(g0 + gax * 1.05, gax, 1.45 * s, rf(0.28)), k=0.06)  # rolled top edge
    f.add(Torus(Pp((0, 0.05, 0.75)), J["Rp"] @ np.array([0, 0, 1.0]), 2.3 * s, rf(0.42)), k=0.1)  # sword belt at the waist
    # burial cloak: deep vertical folds and a few rents, so it hangs as cloth, not a board
    rng_c = np.random.default_rng(seed + 31)
    for u_ in np.linspace(0.1, 0.9, 7):
        line = []
        for t in np.linspace(0.12, 0.92, 15):
            a_, b_ = A(t), B(t)
            q0 = a_ + (b_ - a_) * u_
            o = np.array([q0[0], q0[1] - 4.0, q0[2]])
            q = f.surface_point(o, (0, 1, 0), t_max=8.0)  # the cloak's outer face
            if q is not None:
                line.append(q)
        if len(line) < 4:
            continue
        line = np.asarray(line)
        sm = line.copy()  # smooth the sampled line so the fold runs clean, not beaded
        for _ in range(3):
            sm[1:-1] = 0.25 * sm[:-2] + 0.5 * sm[1:-1] + 0.25 * sm[2:]
        ridge = True  # troughs are left between the ridges: cutting them would thin the 0.85 mm panel
        for i_ in range(len(sm) - 1):
            r0_, r1_ = 0.45 + 0.25 * i_ / len(sm), 0.45 + 0.25 * (i_ + 1) / len(sm)  # folds deepen toward the hem
            if ridge:
                f.add(Cone(sm[i_] - np.array([0, 0.22, 0]), sm[i_ + 1] - np.array([0, 0.22, 0]), r0_, r1_), k=0.3)
            else:
                f.sub(Cone(sm[i_] + np.array([0, 0.28, 0]), sm[i_ + 1] + np.array([0, 0.28, 0]), r0_ * 0.6, r1_ * 0.6), k=0.25)
    for _ in range(config.fdm_pick(3, 0)):  # rents torn through the lower cloak (resin only)
        u_, t = rng_c.uniform(0.25, 0.75), rng_c.uniform(0.6, 0.85)
        a_, b_ = A(t), B(t)
        q0 = a_ + (b_ - a_) * u_
        q = f.surface_point(np.array([q0[0], q0[1] - 4.0, q0[2]]), (0, 1, 0), t_max=8.0)
        if q is not None:
            f.sub(Ellipsoid(q, (0.45, 1.6, 1.3), rot_matrix(0, rng_c.uniform(-15, 15), 0)), k=0.1)
    # rust pits and rivets on the breastplate, rivets on the pauldrons, mail rings on the skirt
    for j in range(16):
        q = f.surface_point(J["chest"], _n(J["Rc"] @ np.array([rng.uniform(-0.9, 0.9), -1.0, rng.uniform(-0.6, 0.7)])), t_max=6.0)
        if q is not None:
            f.sub(Sphere(q, rng.uniform(0.16, 0.26)), k=0.05)
    for sx in (-1, 1):
        for a in (-0.6, 0.0, 0.6):
            q = f.surface_point(J[("sh", sx)], _n(J["Rc"] @ np.array([sx * 0.6 + a * 0.2, -0.6 + a, 0.8])), t_max=5.0)
            if q is not None:
                f.add(Sphere(q, rf(0.22)), k=0.03)
    # mail on the skirt only: a ring texture confined to a cylinder round the skirt's axis (it used to land on the cloak)
    sk0, sk1 = Pp((0, 0.15, -0.3)), Pp((0, 0.25, -4.6))
    skax = _n(sk1 - sk0)

    def _skirt(P_):
        w_ = P_ - sk0
        z_ = w_ @ skax
        rr_ = np.linalg.norm(w_ - np.outer(z_, skax), axis=1)
        return (z_ > 0) & (z_ < np.linalg.norm(sk1 - sk0)) & (rr_ < 3.6 * s)
    mail_texture(f, _skirt, sk0, -skax, J["Rp"] @ np.array([0, -1.0, 0]), config.fdm_pick(0.55, 0.8), config.fdm_pick(0.08, 0.1))
    # the cloak's hem torn into tongues trailing on the floor
    for t in np.linspace(0.05, 0.95, 7):
        q = hemL + (hemR - hemL) * t + np.array([0, 0.3 * math.sin(9 * t), 0.2])
        ln = rng.uniform(1.0, 2.2)
        f.add(Cone(q, q + np.array([rng.uniform(-0.4, 0.4), ln, -0.25]), rf(0.48), rf(0.3)), k=0.15)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=6.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- barrow floor: a cracked burial urn, bones, a toppled grave marker
    gops = []
    uc = np.array([-7.0, -6.0, Z(1.6)])
    gops += [("add", Ellipsoid(uc, (1.6, 1.6, 1.8)), 0.0), ("add", Cone(uc + np.array([0, 0, 1.4]), uc + np.array([0, 0, 2.4]), 1.0, 1.15), 0.4)]
    gops.append(("sub", Cone(uc + np.array([0, 0, 1.6]), uc + np.array([0, 0, 2.8]), config.fdm_pick(0.42, 0.28)), 0.1))  # mouth, walls kept thick
    gops.append(("sub", Cone(uc + np.array([-1.8, -0.6, 2.0]), uc + np.array([-0.6, -1.6, -0.6]), 0.14), 0.03))  # crack
    gops += bone_ops((5.0, -8.0, Z(0.45)), (8.4, -5.4, Z(0.45)), r=0.42, knob=0.75)
    gops += bone_ops((-2.0, -9.2, Z(0.4)), (0.8, -10.0, Z(0.4)), r=0.36, knob=0.62)
    gops.append(("add", Box((6.6, 4.6, Z(0.65)), (1.6, 2.6, 0.6), 0.2, rot_matrix(0, 8, 30)), 0.0))  # toppled grave marker
    gops.append(("sub", Cone((5.9, 3.4, Z(1.35)), (7.3, 5.8, Z(1.35)), 0.14), 0.03))  # its worn inscription line
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (circlet peak excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wight.py",
#  "items": [
#   {"id": "detail:wight", "name": "Wight", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/wight.jpg", "hp": 45, "armor_class": 14, "challenge": 3.0, "stat_block": "Wight (SRD 5.1)", "engraved": "HP 45",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["undead"],
#     "damage": ["necrotic", "piercing", "slashing"],
#     "environment": ["swamp", "underdark", "urban"],
#     "features": ["breastplate", "claws", "gaunt face", "glowing eyes", "mail skirt", "tattered cloak"],
#     "gear": ["burial urn", "circlet", "cloak"],
#     "immunity": ["poison"],
#     "origin": ["norse"],
#     "pose": ["striding, sword raised overhead, hand clawing forward"],
#     "race": ["wight"],
#     "resistance": ["bludgeoning", "necrotic", "piercing", "slashing"],
#     "role": ["barrow lord"],
#     "weapons": ["life drain", "longsword"]}}
#  ]}
# ///

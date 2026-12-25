"""Tzitzimitl, Medium, 25 mm base: one of the Tzitzimimeh, the star deities of Aztec (Latin American)
mythology, depicted as skeletal female figures wearing skirts, often with skull-and-crossbones designs.
They were linked with the stars seen round the sun in a solar eclipse, when they were believed to attack
the sun and descend to the earth; and if the bow fire of the New Fire ceremony could not be lit at the
end of a 52-year calendar round, they would descend to devour the last of men. Here one strides down
onto a temple floor, skull jaws gaping, clawed hands raised, beside the fire-drill bow of the ceremony.

Skeleton from the undead kit (`undead.pelvis_ops`, `ribcage_ops` with sloping ribs and curved shoulder
blades, `skull_ops`, `spine_ops`) and the Skeleton Warrior's long bones and feet (`skeleton_warrior.py`:
femur, patella, tibia and fibula, humerus, ulna and radius, arched feet), striding: the left foot
forward and flat, the right back on its ball.
- Skirt: a wrap skirt from the waist to the shins in falling folds, swinging with the stride, tied with
  a cord; a ring of skull-and-crossbones designs in low relief round it and a border at the hem.
- Hands: clawed finger bones, spread, ending in hooked points.
- Skull: the jaw dropped wide.

Base (flagstone): the temple floor, with a fire board, its spindle and the bow (the bow drill for the new
fire) and a little heap of tinder.

FDM: the whole figure grows 0.12 mm (finger bones, ribs, the relief on the skirt).

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.skeleton_warrior import femur_ops, foot_ops, forearm_ops, humerus_ops, patella_ops, tibia_ops
from detailed.undead import Tube, ik, pelvis_ops, ribcage_ops, skull_ops, spine_ops

META = {"name": "Tzitzimitl", "diam": 25.0, "size": "M", "height": 26.0, "color": (206, 198, 182)}
TAGS = {"category": "monster", "race": "tzitzimitl", "creature_type": "undead", "role": "star demon",
        "weapons": ["claws"], "gear": ["skirt"], "armor": "none",
        "features": ["skeleton", "skirt", "skull and crossbones", "claws", "fire drill"],
        "pose": "striding, clawed hands raised, jaws gaping"}
HEAD_TOP = None


def claw_hand(W, fdir, palm, rng, spread=1.0):
    """Spread finger bones from the wrist W (forearm direction fdir, palm facing `palm`), curling a little
    toward the palm and ending in hooked claws. Returns ops."""
    fp = config.fdm_pick
    f = _n(fdir)
    pn = _n(np.asarray(palm, float) - f * (np.asarray(palm, float) @ f))
    sd = np.cross(pn, f)
    ops = [("add", Ellipsoid(W + f * 0.55, (0.7, 0.35, 0.6), np.stack([sd, pn, f], 1)), 0.15)]  # carpals
    r = fp(0.3, 0.46)
    for i in range(4):
        x = (-0.66 + 0.44 * i)
        d = _n(f + sd * x * 0.35 * spread)
        b = W + f * 0.7 + sd * x * 0.75
        k1 = b + d * 1.25
        d2 = _n(d + pn * 0.45)
        k2 = k1 + d2 * 0.85
        d3 = _n(d2 + pn * 0.7)
        tip = k2 + d3 * 0.7
        ops.append(("add", Tube([b, k1, k2, tip], [r * 1.05, r, r * 0.95, r * 0.9]), 0.05))
        for q in (k1, k2):
            ops.append(("add", Sphere(q, r * 1.18), 0.04))  # knuckles
        ops.append(("add", Cone(tip, tip + _n(d3 + pn * 0.6) * 0.65, r * 0.85, config.r_feature(0.08)), 0.03))  # claw
    tb = W + f * 0.45 - sd * 0.75
    td = _n(f * 0.6 - sd * 0.8 + pn * 0.3)
    ops.append(("add", Tube([tb, tb + td * 0.9, tb + td * 1.6 + pn * 0.3], [r * 1.05, r, r * 0.9]), 0.05))  # thumb
    ops.append(("add", Cone(tb + td * 1.6 + pn * 0.3, tb + td * 2.1 + pn * 0.75, r * 0.85, config.r_feature(0.08)), 0.03))
    return ops


def motif(f, p, n, s=1.0):
    """Skull and crossbones in low relief on the surface at p (outward normal n)."""
    fp = config.fdm_pick
    n = _n(n)
    sd = _n(np.cross((0, 0, 1.0), n))
    up = np.cross(n, sd)
    M = np.stack([sd, n, up], 1)
    c = p + up * 0.55 * s - n * 0.15
    f.add(Ellipsoid(c, np.array([0.55, 0.32, 0.6]) * s, M), k=0.08)  # skull
    f.add(Ellipsoid(c - up * 0.55 * s + n * 0.02, np.array([0.36, 0.26, 0.24]) * s, M), k=0.08)  # jaw
    for sx in (-1, 1):
        f.sub(Sphere(c + (sd * sx * 0.22 + up * 0.08) * s + n * 0.3 * s, fp(0.15, 0.2) * s), k=0.03)  # eye holes
    cb = p - up * 0.75 * s
    rb = fp(0.3, 0.42)
    for sx in (-1, 1):  # crossbones
        d = _n(sd * sx + up * 0.75)
        a, b = cb - d * 1.05 * s - n * 0.12, cb + d * 1.05 * s - n * 0.12
        f.add(Cone(a, b, rb, rb), k=0.05)
        for q in (a, b):
            for o in (-1, 1):
                f.add(Sphere(q + np.cross(n, d) * o * 0.18 * s, rb * 1.05), k=0.03)  # knobbed ends


def build(seed=1507):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.095, 0.1))
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    fp = config.fdm_pick
    ground = H - 0.05
    # ---- trunk: pelvis turned a little, the chest leaning forward and counter-turned, the skull thrust out
    pel_c, pel_R = np.array([0.0, 0.8, Z(14.4)]), rot_matrix(-4, 0, 8)
    chest_c, chest_R = np.array([0.0, -0.4, Z(20.6)]), rot_matrix(14, 0, -8)
    skull_c, skull_R = np.array([0.0, -2.0, Z(26.8)]), rot_matrix(-16, 0, 6)
    pv, pinfo = pelvis_ops(pel_c, pel_R, 1.0)
    rc, cinfo = ribcage_ops(chest_c, chest_R, 1.05, droop=1.0, curved_scapula=True)
    sk, sinfo = skull_ops(skull_c, skull_R, 0.95, 30.0)
    ops = pv + rc + sk
    back = _n(chest_R @ np.array([0, 1.0, 0]))
    sp = [pinfo["sacrum_top"]] + cinfo["spine"] + [sinfo["base"]]
    sp.insert(1, (pinfo["sacrum_top"] + cinfo["spine"][0]) / 2 + back * 0.2)
    ops += spine_ops(sp, back, anatomical=True)
    # ---- legs: the left foot forward and flat, the right back on its ball
    feet = {1: ((2.4, -4.4), (0.15, -1.0), 0.0), -1: ((-2.4, 4.4), (-0.25, -1.0), 28.0)}
    for sx, (ball, fw, lift) in feet.items():
        fo, A = foot_ops(ball, fw, ground, np.array([-sx, 0, 0.0]), heel_lift=lift)
        Hp = pinfo["hips"][sx]
        K = ik(Hp, A, 6.9, 6.6, np.array([sx * 0.25, -1.0, 0.15]))
        lat = np.array([sx, 0, 0.0])
        fe, kfront = femur_ops(Hp, K, lat, (0, -1, 0))
        ops += fe + patella_ops(K, _n(K - Hp), kfront) + tibia_ops(K, A, lat, kfront) + fo
    # ---- arms raised, clawed hands spread
    targets = {-1: (np.array([-6.6, -3.2, Z(28.0)]), np.array([-1.0, 0.4, -0.6])),
               1: (np.array([7.0, -3.8, Z(26.2)]), np.array([1.0, 0.3, -0.8]))}
    hands = []
    for sx, (W, pole) in targets.items():
        S = cinfo["shoulders"][sx]
        E = ik(S, W, 4.8, 4.2, pole)
        lat = np.array([sx, 0, 0.0])
        out = _n((E - S) / np.linalg.norm(E - S) + (E - W) / np.linalg.norm(E - W))
        hu, side = humerus_ops(S, E, lat, out)
        ops += hu + forearm_ops(E, W, out, side)
        fdir = _n(W - E)
        hands += claw_hand(W, _n(fdir + np.array([0, -0.3, 0.3])), np.array([0, 1.0, 0.0]) + np.array([-sx * 0.3, 0, -0.3]), rng)
    allops = ops + hands
    los, his = zip(*[p.bbox() for op, p, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 2.0, np.max(his, 0) + 1.0
    lo[:2] = np.maximum(lo[:2], -R_top)
    hi[:2] = np.minimum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    f.apply_ops(ops)
    idx = np.nonzero(np.abs(f.d) < 0.3)  # bone surface: faint pitting
    Pk = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    nA = Noise3(0.45, seed)
    f.d[idx] = (f.d[idx] + 0.025 * nA(Pk[:, 0], Pk[:, 1], Pk[:, 2])).astype(np.float32)
    f.apply_ops(hands)
    # ---- skirt: falling folds from the waist to the shins, swinging back with the stride
    wc = pel_c + pel_R @ np.array([0, 0.1, 0.9])
    hem_c = np.array([0.2, 0.9, Z(5.4)])
    nfold = 22
    for j in range(nfold):
        a = 2 * math.pi * j / nfold
        d = np.array([math.cos(a), math.sin(a), 0])
        top = wc + pel_R @ (d * np.array([2.55, 2.1, 0]))
        mid = np.array([pel_c[0] + d[0] * 3.4, pel_c[1] + d[1] * 3.1 - 1.5 * max(-d[1], 0.0) + 0.2, Z(10.0)])
        bot = hem_c + d * np.array([3.9, 3.7, 0]) + np.array([0, 0.6 * max(d[1], 0.0) - 1.6 * max(-d[1], 0.0), -0.4 * max(-d[1], 0.0) + 0.2 * math.sin(3 * a)])
        f.add(Tube([top, mid, bot], [0.5, 0.68, 0.78 + 0.12 * math.sin(j * 1.9)]), k=0.4)
    f.add(Torus(wc, pel_R @ np.array([0, 0, 1.0]), 2.75, rf(0.3)), k=0.08)  # cord
    for sx in (-1, 1):  # its tied ends hanging in front
        a = wc + pel_R @ np.array([sx * 0.45, -2.55, 0.0])
        f.add(Tube([a, a + np.array([sx * 0.25, -0.35, -1.4]), a + np.array([sx * 0.15, -0.3, -2.6])], [rf(0.26)] * 3), k=0.05)
    # skull-and-crossbones designs round the skirt, and a border at the hem
    for j in range(7):
        a = -math.pi / 2 + 2 * math.pi * j / 7
        d = np.array([math.cos(a), math.sin(a), 0.0])
        o = np.array([pel_c[0], pel_c[1] + 0.3, Z(9.0)])
        p = f.surface_point(o, d)
        if p is not None:
            motif(f, p, d, s=1.15)
    for j in range(36):
        a = 2 * math.pi * j / 36
        d = np.array([math.cos(a), math.sin(a), 0.0])
        o = np.array([hem_c[0], hem_c[1], Z(6.4)])
        p = f.surface_point(o, d)
        if p is not None:
            f.add(Sphere(p - d * 0.1, fp(0.3, 0.42)), k=0.06)  # beaded border
    f.d -= config.fdm_pick(0.0, 0.12)  # FDM: the whole figure grows 0.12 mm (finger bones, ribs, relief)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point(skull_c, (0, 0, 1))
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    parts = m_body.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_body = max(parts, key=lambda q: q.volume())
    # ---- the bow drill: fire board, spindle, bow, tinder
    G = H + 0.05
    bc = np.array([6.6, -4.8, G + 0.32])
    bR = rot_matrix(0, 0, 25)
    gops = [("add", Box(bc, (2.4, 0.75, 0.35), 0.12, bR), 0.08)]
    for i in range(3):  # charred sockets along the board's edge
        gops.append(("sub", Sphere(bc + bR @ np.array([-1.4 + 1.2 * i, -0.15, 0.4]), 0.36), 0.05))
    sc = bc + bR @ np.array([0.0, -2.0, 0.1])
    gops.append(("add", Cone(sc + bR @ np.array([-2.6, -0.3, 0.3]), sc + bR @ np.array([2.4, 0.4, 0.3]), fp(0.36, 0.52), fp(0.32, 0.5)), 0.05))  # spindle
    bow = [np.array([-7.6, -4.4, G + 0.4]), np.array([-6.2, -6.6, G + 0.45]), np.array([-3.8, -8.0, G + 0.45]), np.array([-1.4, -8.4, G + 0.4])]
    gops.append(("add", Tube(bow, [fp(0.42, 0.55)] * 4), 0.05))  # the bow stave
    gops.append(("add", Cone(bow[0] + np.array([0, 0, -0.1]), bow[-1] + np.array([0, 0, -0.1]), fp(0.3, 0.5), fp(0.3, 0.5)), 0.05))  # its cord
    for i in range(9):  # tinder
        q = np.array([4.6, -7.6, G + 0.3]) + rng.normal(0, 0.45, 3) * np.array([1, 1, 0.3])
        d = _n(rng.normal(size=3) * np.array([1, 1, 0.2]))
        gops.append(("add", Cone(q - d * 0.6, q + d * 0.6, fp(0.3, 0.5), fp(0.3, 0.5)), 0.08))
    gf = field_from_ops(gops, config.vox(0.07), pad=0.5)
    Xg, Yg, Zg2 = gf.grid()
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(Zg2, gf.d.shape)).astype(np.float32)
    gf.d = np.maximum(gf.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + gf.to_manifold() + m_body


def measure_height(m):
    """Top of the skull above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tzitzimitl.py",
#  "items": [
#   {"id": "detail:tzitzimitl", "name": "Tzitzimitl", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/tzitzimitl.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["temple"],
#     "features": ["claws", "fire drill", "skeleton", "skirt", "skull and crossbones"],
#     "gear": ["skirt"],
#     "origin": ["latin american"],
#     "pose": ["striding, clawed hands raised, jaws gaping"],
#     "race": ["tzitzimitl"],
#     "region": ["aztec"],
#     "role": ["star demon"],
#     "weapons": ["claws"]}}
#  ]}
# ///

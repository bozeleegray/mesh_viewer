"""Flaming Skeleton, Medium, 25 mm base: a burning dead man striding out of its crypt, a flame scepter swung up in
the right fist, a ball of fire swelling in the open left hand and about to be thrown, jaw wide.

Bones: skull, spine, ribs, pelvis and limbs from the undead kit and the Skeleton Warrior, scored with heat cracks.
Fire (`_fire`, `_blaze`): solid tongues with an even taper and an S-curve, rooted inside the bones. A furnace burns in
the rib cage and licks out between the ribs, flames stream back off the skull and the shoulders, and a lick rises
from each heel. All tongues lean the same way (`WIND`), away from the stride.

Scepter: a ribbed iron haft with a knobbed foot and a cage of four hooked prongs holding a flame. A charred kilt hangs
from a rope belt. Base (flagstone): a cracked, scorched floor, burning footprints, a charred skull and bones.

No SRD stat block, so the base is engraved with the name only. Size, the Flame Scepter and the Hurl Flame attack are from
https://www.aidedd.org/monster/flaming-skeleton. The sculpt is an original design.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Local, Noise3, Sphere, frame, rot_matrix
from detailed.canine import _basis, _n
from detailed.galeb_duhr import Facet
from detailed.parts import bone_ops
from detailed.skeleton_archer import carpal_ops, curtain_ops
from detailed.skeleton_warrior import femur_ops, foot_ops, forearm_ops, humerus_ops, patella_ops, tibia_ops
from detailed.undead import (Tube, bone_grip_ops, ik, pelvis_ops, rf, ribcage_ops, skull_ops, spine_ops, spline,
                             tube_ops)

META = {"name": "Flaming Skeleton", "diam": 25.0, "size": "M", "height": 31.0, "color": (206, 148, 96)}
TAGS = {"category": "monster", "race": "skeleton", "creature_type": "undead", "role": "fire thrower",
        "weapons": ["flame scepter", "hurled flame"], "gear": ["rope belt", "charred kilt"], "armor": "none",
        "features": ["burning bones", "flaming skull", "furnace rib cage", "fireball"], "pose": "striding, scepter raised, about to hurl a fireball"}
HEAD_TOP = None
WIND = np.array([0.10, 0.75, 0.0])  # the tongues trail back from the stride
UP = np.array([0.0, 0.0, 1.0])


def _fire(root, d, L, r0, rng, sway=0.16, tip=None):
    """One tongue of flame: swells a little above its root, then tapers evenly to a point along an S-curve."""
    tip = config.fdm_pick(0.3, 0.54) if tip is None else tip
    root, d = np.asarray(root, float), _n(d)
    s = _n(np.cross(d, (0.35, 0.2, 1.0)) + 1e-3)
    s = _n(s * math.cos(a := rng.uniform(0, 6.28)) + np.cross(d, s) * math.sin(a))
    P = [root, root + d * 0.33 * L + s * sway * 0.7 * L, root + d * 0.68 * L - s * sway * 0.6 * L, root + d * L + s * sway * 0.5 * L]
    Q = spline(P, 6)
    m = len(Q) - 1
    rs = [max(tip, r0 * (1 + 0.22 * math.sin(math.pi * min(1, 1.7 * i / m))) * (1 - i / m) ** 0.72) for i in range(m + 1)]
    return ("add", Tube(Q, rs, exact=True), 0.14)


def _blaze(root, d, L, r0, rng, n=3, spread=0.4):
    """A tongue with n - 1 shorter ones splitting off round its root."""
    ops = [_fire(root, d, L, r0, rng)]
    u, v, w = frame(d)
    a0 = rng.uniform(0, 6.28)
    for i in range(n - 1):
        a = a0 + 2 * math.pi * i / (n - 1)
        q = u * math.cos(a) + v * math.sin(a)
        ops.append(_fire(np.asarray(root) + q * r0 * 0.5, w + q * spread, L * rng.uniform(0.45, 0.72), r0 * 0.75, rng))
    return ops


def _open_hand(W, fd, nrm, thumb):
    """Bones of an open hand from the wrist W: fingers along fd, spread and curling toward the palm normal nrm."""
    fd = _n(fd)
    nrm = _n(nrm - fd * (nrm @ fd))
    a = np.cross(fd, nrm) * thumb  # toward the thumb
    ops = carpal_ops(W, a, fd)
    for i, t in enumerate((-1.0, -0.35, 0.33, 1.0)):
        g = _n(fd + a * t * 0.42)
        K = W + fd * 1.45 + a * t * 0.85
        ln = (0.82, 0.98, 1.03, 0.93)[i]
        P = [K, K + (g * 0.88 + nrm * 0.42) * ln, K + (g * 1.25 + nrm * 1.2) * ln, K + (g * 1.2 + nrm * 1.95) * ln]
        ops.append(("add", Cone(W + a * t * 0.4, K, rf(0.26), rf(0.3)), 0.08))
        for j, (p, q) in enumerate(zip(P[:-1], P[1:])):
            ops += [("add", Sphere(p, rf(0.37) - 0.02 * j), 0.06), ("add", Cone(p, q, rf(0.3), rf(0.25)), 0.05)]
    T = [W + a * 0.5, W + a * 1.35 + fd * 0.55 + nrm * 0.35, W + a * 1.85 + fd * 0.95 + nrm * 1.15]
    for p, q in zip(T[:-1], T[1:]):
        ops += [("add", Sphere(q, rf(0.34)), 0.06), ("add", Cone(p, q, rf(0.31), rf(0.28)), 0.05)]
    return ops


def build(seed=1127):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.104, 0.109))
    Z = lambda z: H + z  # noqa: E731
    ground = H + 0.1
    rng = np.random.default_rng(seed)
    # ---- trunk: leaning into the stride, chest opened toward the raised scepter
    pel_c, pel_R, pel_s = np.array([0.0, 0.9, Z(15.2)]), rot_matrix(-3, 2, 10), 1.05
    chest_c, chest_R, chest_s = np.array([0.1, -0.2, Z(21.6)]), rot_matrix(8, 5, -14), 1.1
    skull_c, skull_R, skull_s = np.array([0.35, -1.0, Z(28.2)]), rot_matrix(-4, 5, 8), 1.0
    pv, pinfo = pelvis_ops(pel_c, pel_R, pel_s)
    rc, cinfo = ribcage_ops(chest_c, chest_R, chest_s, droop=1.0, curved_scapula=True)
    sk, sinfo = skull_ops(skull_c, skull_R, skull_s, 30.0)
    ops = pv + rc + sk
    back = _n(chest_R @ np.array([0, 1.0, 0]))
    sp = [pinfo["sacrum_top"]] + cinfo["spine"] + [sinfo["base"]]
    sp.insert(1, (pinfo["sacrum_top"] + cinfo["spine"][0]) / 2 + back * 0.2)
    ops += spine_ops(sp, back, anatomical=True)
    # ---- legs: a long stride, right foot forward, left foot pushing off on the ball
    heels = []
    for sx, (ball, fw, lift) in {-1: ((-2.6, -5.3), (-0.1, -1.0), 0.0), 1: ((2.5, 4.6), (0.22, -1.0), 30.0)}.items():
        fo, A = foot_ops(ball, fw, ground, np.array([-sx, 0, 0.0]), heel_lift=lift)
        Hp = pinfo["hips"][sx]
        K = ik(Hp, A, 7.05, 6.75, np.array([sx * 0.25, -1.0, 0.15]))
        lat = np.array([sx, 0, 0.0])
        fe, kfront = femur_ops(Hp, K, lat, (0, -1, 0))
        ops += fe + patella_ops(K, _n(K - Hp), kfront) + tibia_ops(K, A, lat, kfront) + fo
        heels.append(A)
    # ---- arms: right swung up with the scepter, left low and forward with the fireball
    arms = {}
    for sx, W, pole in ((-1, np.array([-7.3, -1.7, Z(28.0)]), (-1.0, 0.4, -0.9)), (1, np.array([5.0, -5.6, Z(20.6)]), (0.9, 0.7, -0.8))):
        S = cinfo["shoulders"][sx]
        L = 4.9 + 4.2
        if np.linalg.norm(W - S) > 0.96 * L:
            W = S + _n(W - S) * 0.96 * L
        E = ik(S, W, 4.9, 4.2, np.array(pole))
        out = _n(_n(E - S) + _n(E - W))
        hu, sd = humerus_ops(S, E, np.array([sx, 0, 0.0]), out)
        ops += hu + forearm_ops(E, W, out, sd)
        arms[sx] = (S, E, W)
    f = Field((-R_b, -R_b, H - 0.8), (R_b, R_b, Z(44.0)), h)
    f.apply_ops(ops)
    # ---- heat cracks scored into the bone
    I = np.nonzero(np.abs(f.d) < 0.3)
    p = [f.lo[k] + f.h * I[k] for k in range(3)]
    crk = np.abs(Noise3(1.5, seed + 1)(*p)) + 1.0 * (np.linalg.norm(np.stack(p, 1) - (skull_c + skull_R @ np.array([0, -1.8, -0.9])), axis=1) < 2.4)  # not on the face
    f.d[I] += (0.025 * Noise3(0.45, seed)(*p) + config.fdm_pick(0.13, 0.05) * np.clip(1 - crk / 0.055, 0, 1)).astype(np.float32)
    # ---- scepter
    S, E, W = arms[-1]
    fdir = _n(W - E)
    G = W + fdir * 1.15
    ax = _n((-0.16, -0.30, 1.0))
    rh = config.r_haft(0.46)
    foot, top = G - ax * 3.6, G + ax * 5.0
    g = [("add", Cone(foot, top, rh, rh), 0.0), ("add", Sphere(foot, 0.78), 0.12), ("add", Cone(foot - ax * 0.4, foot - ax * 1.15, 0.5, _r(0.24)), 0.12)]
    for t in (0.32, 0.36, 0.72, 0.84, 0.88):
        q = foot + (top - foot) * t
        if np.linalg.norm(q - G) > 1.6:
            g.append(("add", Cone(q - ax * 0.1, q + ax * 0.1, rh + 0.2), 0.08))
    g += [("add", Cone(top - ax * 0.5, top + ax * 0.45, 0.62, 1.05), 0.12), ("add", Cone(top + ax * 0.3, top + ax * 0.55, 1.12), 0.08)]
    u, v, _w = frame(ax)
    for i in range(4):  # hooked prongs of the cage
        a = math.pi / 4 + math.pi / 2 * i
        o = u * math.cos(a) + v * math.sin(a)
        P = [top + ax * 0.4 + o * 0.8, top + ax * 1.1 + o * 1.65, top + ax * 2.3 + o * 1.75, top + ax * 3.3 + o * 1.15, top + ax * 3.9 + o * 1.45]
        Q = spline(P, 5)
        g.append(("add", Tube(Q, list(np.linspace(0.44, _r(0.32), len(Q)))), 0.12))
    g += bone_grip_ops(G, ax, W, rh + 0.12)
    f.apply_ops(g)
    fire = [("add", Ellipsoid(top + ax * 1.6, (1.15, 1.15, 1.45), _basis(ax, u)), 0.2)]
    lean = _n(UP + WIND * 0.35)
    fire += _blaze(top + ax * 2.0, lean, 6.6, 1.0, rng, n=5, spread=0.35)
    # ---- the fireball, cradled in the left hand, its flames streaming back over the wrist
    S, E, W = arms[1]
    fd = _n(np.array([0.05, -1.0, 0.12]))
    nr = _n(np.array([0.0, 0.15, 1.0]))
    f.apply_ops(_open_hand(W, fd, nr, -1))
    B = W + fd * 1.7 + nr * 2.1
    nb = Noise3(0.9, seed + 4)
    fire.append(("add", Displace(Sphere(B, 1.5), lambda X, Y, Z_: 0.22 * nb(X, Y, Z_), 0.25), 0.1))
    for i in range(9):  # tongues swirl round the ball, then stream up and back
        a = 2 * math.pi * i / 9
        o = np.array([math.cos(a), 0.15, math.sin(a)])
        if o[2] < -0.5:
            continue
        fire.append(_fire(B + o * 0.9, o * 0.55 + WIND * 0.7 + UP * 0.75, 2.6 + 1.6 * max(o[2], 0) + rng.uniform(0, 0.8), 0.62, rng, 0.2))
    # ---- the furnace in the rib cage, licking out between the ribs
    Lc = Local(chest_c, chest_R, chest_s)
    nf = Noise3(1.0, seed + 5)
    fire.append(("add", Displace(Lc.ell((0, 0.0, -0.4), (1.75, 1.35, 2.6)), lambda X, Y, Z_: 0.35 * nf(X, Y, Z_), 0.4), 0.1))
    for x, y, z, dx, dy, L in ((1.4, -0.6, -1.6, 0.8, -0.35, 2.7), (-1.4, -0.7, -0.6, -0.8, -0.4, 2.6), (0.5, -1.1, -2.3, 0.2, -0.9, 2.6),
                               (1.5, 0.5, 0.3, 0.9, 0.5, 3.0), (-1.5, 0.5, -1.9, -0.9, 0.5, 3.0), (-0.4, -1.0, 0.0, -0.2, -0.8, 2.2)):
        fire.append(_fire(Lc.p((x, y, z)), chest_R @ np.array([dx, dy, 0]) + UP * 0.95 + WIND * 0.3, L, 0.62, rng))
    for x, y, z, L in ((2.6, 1.5, 2.7, 4.2), (-2.6, 1.6, 2.7, 3.7), (0.9, 2.2, 1.6, 4.2), (-0.9, 2.2, 0.4, 3.8), (0.3, 2.3, -1.2, 3.4)):  # off the shoulders and spine
        fire.append(_fire(Lc.p((x, y, z)), UP + WIND * 1.1, L, 0.66, rng))
    fire.append(_fire(pinfo["sacrum_top"] + back * 0.3, UP * 0.8 + WIND * 1.3, 3.4, 0.62, rng))
    # ---- the skull ablaze: a mane of fire from the crown and the back of the head
    Ls = Local(skull_c, skull_R, skull_s)
    for az, el, L, r in ((0, 88, 7.2, 0.95), (35, 62, 5.6, 0.85), (-35, 62, 5.9, 0.85), (90, 52, 4.3, 0.75), (-90, 52, 4.0, 0.75), (0, 38, 5.6, 0.9),
                         (50, 20, 4.4, 0.75), (-50, 20, 4.6, 0.75), (180, 66, 4.6, 0.75), (140, 58, 3.7, 0.65), (-140, 58, 3.9, 0.65), (0, -5, 3.6, 0.7)):
        a, e = math.radians(az), math.radians(el)
        o = np.array([math.sin(a) * math.cos(e), math.cos(a) * math.cos(e), math.sin(e)])
        q = Ls.p(o * (1.6, 2.0, 1.75) + (0, 0.3, 0.1))
        fire.append(_fire(q, skull_R @ o * 0.45 + UP * 0.95 + WIND * 0.6, L, r, rng, 0.12))
    # ---- licks from joints and heels
    for q, L in ((heels[0] + (0, 0.7, -0.4), 3.2), (heels[1] + (0, 0.6, 0.0), 3.4), (arms[-1][1], 2.8), (arms[1][1], 2.9)):
        fire.append(_fire(q, UP * 0.9 + WIND, L, 0.6, rng))
    f.apply_ops(fire)
    # ---- rope belt and charred kilt
    P = Local(pel_c, pel_R, pel_s)
    al, ar, cl, cr = pinfo["asis"][1], pinfo["asis"][-1], pinfo["crest"][1], pinfo["crest"][-1]
    cord = [al + (0.1, -0.3, 0.1), P.p((0, -1.8, 0.4)), ar + (-0.1, -0.3, 0.1), cr + (-0.35, 0.1, 0), P.p((0, 1.6, 1.0)), cl + (0.35, 0.1, 0), al + (0.1, -0.3, 0.1)]
    f.apply_ops(tube_ops(cord, config.r_haft(0.42), k=0.1, n_per=6))
    th = config.fdm_pick(0.8, 1.12)
    for s, z0, L, sd in ((-1, 0.35, 5.6, 1), (1, 0.95, 6.2, 2)):  # hanging in folds, the hem burnt away
        edge = [P.p((x * s, s * (1.95 - 0.13 * x * x), z0)) for x in (1.5, 0.5, -0.5, -1.5)]
        f.apply_ops(curtain_ops(edge, pel_c, L, th, seed + sd, folds=2.5, amp=0.34, flare=0.7, nu=14, nv=7, rag=0.4))
    HEAD_TOP = float(skull_c[2] + 2.15 - H)
    # ---- base: burning footprints, charred skull and bones, heaved flagstone chips
    gops = []
    for x, y, L in ((-3.9, -3.0, 2.6), (-1.4, -2.4, 2.1), (4.2, 5.4, 2.8), (1.2, 6.2, 2.2), (-5.2, 5.6, 3.2), (-6.0, 6.5, 2.3), (-4.3, 6.8, 2.2), (6.8, 0.6, 2.4)):
        gops += [_fire((x, y, H), UP + WIND * 0.35, L, 0.68, rng), ("add", Ellipsoid((x, y, H + 0.1), (1.2, 1.0, 0.45)), 0.25)]
    s2, _ = skull_ops(np.array([5.9, -5.9, Z(1.35)]), rot_matrix(-12, 12, 28), 0.85, 0.0)
    gops += s2
    gops += bone_ops((1.6, -8.9, Z(0.65)), (-2.2, -9.6, Z(0.65)), r=0.42, knob=0.75) + bone_ops((7.9, -2.6, Z(0.6)), (9.3, 0.9, Z(0.6)), r=0.4, knob=0.7)
    gops += bone_ops((-8.7, -2.4, Z(0.6)), (-9.2, 1.6, Z(0.6)), r=0.4, knob=0.7)
    for i, (x, y, s) in enumerate(((-7.4, -6.4, 1.0), (-6.3, -7.3, 0.7), (8.6, 4.2, 1.1), (7.5, 5.5, 0.7), (-9.3, 3.6, 0.7), (0.5, 9.7, 0.9), (3.6, -9.0, 0.55))):
        gops.append(("add", Facet((x, y, H + 0.35 * s), (s, 0.8 * s, 0.65 * s), rot_matrix(12, -10, 50 * i), seed + i, n=12, k=0.12), 0.08))
    f.apply_ops(gops)
    X, Y, Zg = f.grid()
    rr = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, np.where(Zg < H + 1.5, np.maximum((H - 0.6) - Zg, rr - (R_top - 0.1)), rr - (R_b - 0.1))).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + f.to_manifold()


def _r(r):
    return config.fdm_pick(r, max(r, 0.54))


def measure_height(m):
    """Crown of the skull, without the flames, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/flaming_skeleton.py",
#  "items": [
#   {"id": "detail:flaming_skeleton", "name": "Flaming Skeleton", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/flaming_skeleton.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["shadowfell", "tomb", "underdark", "urban"],
#     "features": ["burning bones", "fireball", "flaming skull", "furnace rib cage"],
#     "gear": ["charred kilt", "rope belt"],
#     "pose": ["striding, scepter raised, about to hurl a fireball"],
#     "race": ["skeleton"],
#     "role": ["fire thrower"],
#     "weapons": ["flame scepter", "hurled flame"]}}
#  ]}
# ///

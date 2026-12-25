"""Kuchisake-onna, Medium, 25 mm base: the slit-mouthed woman of Japanese folklore, the vengeful ghost of a woman
whose mouth was slashed from ear to ear, who wanders at dusk with her face hidden behind a mask, stopping lone
passers-by to ask "Am I pretty?", then pulling the mask away to reveal her ruined grin. She stands under a street
lamp in a long coat with a mask pulled down off one ear, her mouth split to her ears in a terrible smile, long
black hair falling to her waist, a huge pair of shears in her hand.

Built directly as one signed-distance field in the 25 mm frame: a tall, slender woman in a long belted trench
coat with lapels, a turned-up collar, buttons and a flared hem over heeled shoes; long straight hair with a
fringe; a pale face with wide staring eyes and a mouth slashed open from ear to ear in a grin full of teeth; a
gauze mask hanging from one ear by its loop; one hand holding out huge tailor's shears, the other at the mask; an
old street lamp on an iron post and a utility pole sign.

Base (cobblestone): a dusk street corner.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Kuchisake-onna", "diam": 25.0, "size": "M", "height": 19.0, "color": (150, 130, 120)}
TAGS = {"category": "monster", "race": "kuchisake_onna", "creature_type": "undead", "role": "vengeful ghost",
        "weapons": ["shears"], "gear": ["surgical mask"], "armor": "none",
        "features": ["slit mouth", "long coat", "long black hair"],
        "pose": "standing under a street lamp, mask pulled down, shears held out"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=4343):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.0), config.vox(0.07))
    G = H + 0.2
    # ---- old street lamp on an iron post
    lp = np.array([-6.5, 5.0])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - lp[0]) ** 2 + (Y - lp[1]) ** 2) - (1.1 - 0.4 * np.clip((Z - G) / 1.2, 0, 1)), np.maximum(Z - (G + 1.2), (G - 0.5) - Z)),
               (lp[0] - 1.3, lp[1] - 1.3, G - 0.6), (lp[0] + 1.3, lp[1] + 1.3, G + 1.3)), k=0.1)  # post foot
    top = np.array([lp[0], lp[1], G + 17.0])
    f.add(Tube([np.array([lp[0], lp[1], G + 1.0]), top], [fp(0.5, 0.55), fp(0.4, 0.5)]), k=0.1)  # post
    arm = spline([top, top + np.array([1.2, -0.6, 0.9]), top + np.array([2.6, -1.6, 0.4])], 3)
    f.add(Tube(arm, [fp(0.4, 0.5)] * len(arm)), k=0.05)
    lh = arm[-1] + np.array([0, 0, -1.0])
    f.add(Tube([arm[-1], lh + np.array([0, 0, 0.5])], [fp(0.3, 0.47)] * 2), k=0.03)
    f.add(Cone(lh + np.array([0, 0, 0.3]), lh + np.array([0, 0, -0.7]), 0.4, 1.4), k=0.05)  # lamp shade
    f.add(Sphere(lh + np.array([0, 0, -0.8]), 0.55), k=0.05)  # bulb
    f.add(Box(np.array([lp[0] + 0.5, lp[1], G + 9.0]), (fp(0.28, 0.47), 1.0, 1.8), 0.05), k=0.03)  # sign plate
    # ---- the woman in a long coat
    c = np.array([0.8, -0.5])
    for sx in (-1, 1):  # legs and heeled shoes
        ft = np.array([c[0] + sx * 0.6, c[1] - 0.2 * sx, G])
        f.add(Tube([ft + np.array([0, 0.1, 0.6]), ft + np.array([0, 0.1, 4.0])], [fp(0.38, 0.48), fp(0.45, 0.5)]), k=0.15)
        f.add(Ellipsoid(ft + np.array([0, -0.5, 0.35]), (fp(0.42, 0.5), 0.9, fp(0.35, 0.48))), k=0.1)
        f.add(Tube([ft + np.array([0, 0.25, 0.0]), ft + np.array([0, 0.25, 0.6])], [fp(0.28, 0.47)] * 2), k=0.05)  # heel
    f.add(Dress((c[0], c[1], G), 1.35, 1.15, G + 9.5, G + 2.6, flare=0.18, folds=(0.22, 9), hem_amp=0.15, bead=fp(0.3, 0.46), seed=seed, back_bulge=0.35), k=0.2)  # coat skirt, blown back
    tc = np.array([c[0], c[1], G + 11.0])
    f.add(Ellipsoid(tc, (1.45, 1.05, 2.0)), k=0.6)  # torso
    f.add(Torus(np.array([c[0], c[1], G + 9.6]), (0, 0, 1), 1.35, fp(0.3, 0.47)), k=0.15)  # belt
    f.add(Box(np.array([c[0] + 0.3, c[1] - 1.35, G + 9.6]), (0.4, fp(0.2, 0.3), 0.35), 0.05), k=0.03)  # buckle
    for sx in (-1, 1):  # lapels
        f.add(Tube([tc + np.array([sx * 0.9, -0.85, 1.6]), tc + np.array([sx * 0.25, -1.05, -0.3]), tc + np.array([sx * 0.2, -1.0, -1.2])], [fp(0.3, 0.47), fp(0.28, 0.47), fp(0.26, 0.47)]), k=0.1)
    for z in (-0.4, 0.6):
        f.add(Sphere(tc + np.array([0.5, -1.05, z]), 0.22), k=0.03)  # buttons
    for sx in (-1, 1):  # pocket flaps on the coat skirt
        f.add(Box(np.array([c[0] + sx * 1.05, c[1] - 0.95, G + 8.4]), (0.5, fp(0.16, 0.3), 0.28), 0.06, rot_matrix(0, sx * 8, sx * 38)), k=0.06)
    if not config.FDM:
        f.sub(Box(np.array([c[0], c[1] + 1.55, G + 4.2]), (0.07, 0.5, 1.6), 0.03), k=0.02)  # back vent
    f.add(Box(np.array([c[0] + 0.12, c[1] + 1.5, G + 4.2]), (0.12, 0.25, 1.55), 0.06), k=0.08)  # vent overlap
    for (a, z0) in ((40, 8.8), (70, 8.6), (110, 8.7), (150, 8.9)):  # wind-blown folds sweeping back on one side
        r_ = math.radians(a)
        d = np.array([math.cos(r_), math.sin(r_), 0])
        f.add(Tube(spline([np.array([c[0], c[1], G + z0]) + d * 1.25, np.array([c[0], c[1], G + 5.5]) + d * 1.75 + np.array([0.2, 0.25, 0]),
                           np.array([c[0], c[1], G + 2.9]) + d * 2.25 + np.array([0.45, 0.55, 0])], 2), [fp(0.22, 0.45), fp(0.28, 0.48), fp(0.32, 0.5), fp(0.32, 0.5), fp(0.3, 0.5)]), k=0.25)
    for sx in (-1, 1):  # turned-up collar
        f.add(Ellipsoid(tc + np.array([sx * 0.7, -0.2, 2.1]), (0.4, 0.7, 0.55)), k=0.15)
    # arms: right holds out huge shears, left hand at the hanging mask
    hands = []
    for sx in (-1, 1):
        sh = tc + np.array([sx * 1.45, 0, 1.4])
        if sx < 0:
            el = sh + np.array([-0.6, -0.9, -1.6])
            hd = el + np.array([-0.2, -1.9, 0.3])
        else:
            el = sh + np.array([0.6, -0.6, -1.4])
            hd = el + np.array([-0.6, -0.8, 1.5])
        f.add(Tube([sh, el, hd], [0.55, fp(0.48, 0.5), fp(0.38, 0.48)]), k=0.25)
        f.add(Torus(el + (hd - el) * 0.75, _n(hd - el), 0.45, fp(0.15, 0.3)), k=0.05)  # cuff
        f.add(Sphere(hd, 0.33), k=0.1)
        hands.append(hd)
    # huge tailor's shears, open: tapered, bevelled blades on a pivot screw, shanks back to the finger loops
    sp = hands[0]
    piv = sp + np.array([0, -1.3, 0.1])
    ts_, te_ = fp(0.38, 0.5), fp(0.32, 0.48)
    for s_ in (-1, 1):
        d = _n(np.array([0.2 * s_, -1.0, 0.0]))
        u = _n(np.array([s_ * 1.0, 0.2, 0.0]))

        def blade(X, Y, Z, d=d, u=u):
            PX, PY, PZ = X - piv[0], Y - piv[1], Z - piv[2]
            t = PX * d[0] + PY * d[1]
            v = PX * u[0] + PY * u[1]
            w = fp(0.65, 0.95) - fp(0.3, 0.3) * np.clip(t / 3.2, 0, 1)
            half = te_ + (ts_ - te_) * np.clip((v + 0.12) / np.maximum(w, 0.1), 0, 1)
            return np.maximum(np.maximum(np.abs(PZ) - half, np.maximum(-0.12 - v, v - w)), np.maximum(-t - 0.2, t - 3.2))

        f.add(Func(blade, piv - np.array([2.0, 3.8, 1.0]), piv + np.array([2.0, 0.6, 1.0])), k=0.03)  # blade
        lo = piv + np.array([0.55 * s_, 1.0, 0.0])
        f.add(Tube([piv, lo + np.array([0, -0.3, 0])], [fp(0.24, 0.47), fp(0.24, 0.47)]), k=0.04)  # shank
        f.add(Torus(lo + np.array([0.15 * s_, 0.2, 0]), (0, 0, 1), 0.48, fp(0.2, 0.3)), k=0.04)  # finger loop
    f.add(Tube([piv + np.array([0, 0, -0.5]), piv + np.array([0, 0, 0.5])], [0.32, 0.32]), k=0.03)  # pivot screw
    if not config.FDM:
        f.sub(Box(piv + np.array([0, 0, 0.55]), (0.3, 0.05, 0.08), 0.01), k=0.01)  # screw slot
    # ---- the head: long hair with a fringe, pale face, slit mouth
    hc = tc + np.array([0, -0.3, 3.4])
    f.add(Tube([tc + np.array([0, 0, 1.8]), hc + np.array([0, 0.2, -0.8])], [0.5, 0.45]), k=0.2)
    f.add(Ellipsoid(hc, (1.0, 1.1, 1.3)), k=0.2)
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.38, -0.95, 0.2])
        f.add(Sphere(e, 0.25), k=0.03)  # staring eyes
        f.sub(Sphere(e + np.array([0, -0.2, 0]), fp(0.13, 0.15)), k=0.02)
    f.add(Cone(hc + np.array([0, -1.0, 0.1]), hc + np.array([0, -1.2, -0.25]), 0.18, rf(0.2)), k=0.06)
    # the slit grin from ear to ear: deep and wide, lips peeled back along the cut, teeth bared
    gr = lambda t: hc + np.array([0.98 * math.sin(t), -1.07 * math.cos(t) + 0.05, -0.55 + 0.38 * abs(math.sin(t)) ** 1.5])
    G_ = [gr(t) for t in np.linspace(-1.45, 1.45, 11)]
    f.sub(Tube(G_, [0.2, 0.24, 0.27, 0.3, 0.32, 0.34, 0.32, 0.3, 0.27, 0.24, 0.2]), k=0.04)
    for (dz, rr) in ((0.3, 1.0), (-0.32, 1.0)):  # peeled-back lips along both edges of the cut
        LQ = [gr(t) + np.array([0, -0.06, dz * (0.6 + 0.4 * math.cos(t))]) for t in np.linspace(-1.4, 1.4, 11)]
        f.add(Tube(LQ, [fp(0.12, 0.38)] * len(LQ)), k=0.05)
    for t in np.linspace(-1.0, 1.0, 9):
        p = gr(t)
        f.add(Cone(p + np.array([0, 0.02, 0.28]), p + np.array([0, -0.06, 0.0]), fp(0.13, 0.2), rf(0.1)), k=0.01)  # upper teeth
        f.add(Cone(p + np.array([0, 0.02, -0.28]), p + np.array([0, -0.06, -0.02]), fp(0.12, 0.2), rf(0.1)), k=0.01)  # lower teeth
    # the gauze mask, unhooked from one ear, hanging in front of her left shoulder
    ear = hc + np.array([1.0, 0, 0])
    mk = tc + np.array([0.95, -1.3, 0.25])
    Rm = rot_matrix(-12, 0, 18)
    f.add(Box(mk, (0.7, fp(0.3, 0.46), 0.5), 0.2, Rm), k=0.2)  # mask pad lying against the coat
    if not config.FDM:
        for zz in (-0.18, 0.0, 0.18):
            f.sub(Box(mk + Rm @ np.array([0, -0.3, zz]), (0.55, 0.04, 0.025), 0.01, Rm), k=0.01)  # pleats
    LQ = spline([ear + np.array([0, -0.1, 0.1]), ear + np.array([0.25, -0.6, -1.2]), mk + Rm @ np.array([0.62, -0.05, 0.3])], 3)
    f.add(Tube(LQ, [fp(0.17, 0.42)] * len(LQ)), k=0.03)  # loop still over the ear
    LQ2 = spline([mk + Rm @ np.array([-0.62, -0.05, 0.3]), mk + Rm @ np.array([-0.95, -0.1, -0.2]), mk + Rm @ np.array([-0.75, -0.1, -0.7])], 2)
    f.add(Tube(LQ2, [fp(0.17, 0.42)] * len(LQ2)), k=0.03)  # the other loop dangling
    # long straight black hair with a fringe
    for j in range(15):
        a = math.radians(-155 + 310 * j / 14)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = hc + d * 0.85 + np.array([0, 0.1, 0.7])
        front = abs(a) > math.radians(115)
        if front:
            continue
        drop = 5.5 if abs(a) < math.radians(80) else 3.8
        Q = spline([p, p + d * 0.5 + np.array([0, 0.15, -1.3]), p + d * 0.7 + np.array([0, 0.3, -drop])], 2)
        f.add(Tube(Q, [fp(0.42, 0.5), fp(0.42, 0.5), fp(0.4, 0.48), fp(0.38, 0.48), fp(0.35, 0.47)]), k=0.2)
    f.add(Ellipsoid(hc + np.array([0, -0.6, 0.85]), (1.05, 0.55, 0.4)), k=0.15)  # straight-cut fringe
    # ---- what a fleeing victim dropped: a closed umbrella and a school satchel
    ub = np.array([-2.6, -5.2, G + 0.25])
    ud = _n(np.array([1.0, -0.35, 0.0]))
    f.add(Tube([ub - ud * 2.6, ub + ud * 2.4], [fp(0.28, 0.46)] * 2), k=0.04)  # shaft
    f.add(Cone(ub - ud * 1.6, ub + ud * 1.6, 0.6, fp(0.3, 0.46)), k=0.08)  # furled canopy
    f.add(Torus(ub - ud * 0.3, ud, 0.42, fp(0.12, 0.25)), k=0.05)  # tie strap round the furled canopy
    f.add(Tube(spline([ub - ud * 2.6, ub - ud * 3.2 + np.array([0, 0, 0.05]), ub - ud * 3.25 + np.array([0.3, 0.6, 0.0]), ub - ud * 2.9 + np.array([0.3, 0.75, 0])], 2),
               [fp(0.28, 0.46)] * 7), k=0.04)  # crook handle
    sb = np.array([4.2, -3.6, G + 0.6])
    Rb = rot_matrix(0, 0, 25)
    f.add(Box(sb, (1.0, 0.7, 0.75), 0.2, Rb), k=0.06)  # satchel
    f.add(Box(sb + Rb @ np.array([0, -0.45, 0.3]), (1.05, 0.35, fp(0.28, 0.46)), 0.12, Rb @ rot_matrix(-30, 0, 0)), k=0.04)  # flap
    f.add(Sphere(sb + Rb @ np.array([0, -0.72, 0.05]), 0.2), k=0.03)  # clasp
    f.add(Tube(spline([sb + Rb @ np.array([-0.7, 0.3, 0.7]), sb + Rb @ np.array([-1.4, 1.2, -0.4]), sb + Rb @ np.array([-0.5, 1.9, -0.55]),
                       sb + Rb @ np.array([0.6, 1.3, -0.55])], 2), [fp(0.28, 0.46)] * 7), k=0.05)  # strap trailing on the street
    HEAD_TOP = float(top[2] + 1.0 - H)
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "cobblestone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the street lamp above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kuchisake_onna.py",
#  "items": [
#   {"id": "detail:kuchisake_onna", "name": "Kuchisake-onna", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/kuchisake_onna.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["long black hair", "long coat", "slit mouth"],
#     "gear": ["surgical mask"],
#     "origin": ["japanese"],
#     "pose": ["standing under a street lamp, mask pulled down, shears held out"],
#     "race": ["kuchisake_onna"],
#     "role": ["vengeful ghost"],
#     "weapons": ["shears"]}}
#  ]}
# ///

"""Huli jing, Medium, 25 mm base: the fox spirit of Chinese mythology, a shapeshifter that may be benevolent or
malevolent. The Shanhaijing tells of a fox with nine tails; older depictions branch the other eight tails out
of the main one. A Tang story says a fox could become human by wearing a skull and worshipping the Big Dipper,
trying skull after skull until one fitted without falling off. Here a nine-tailed fox stands up on its hind
legs in a graveyard, a human skull balanced on its head, its forepaws pressed together and its face raised to
the sky; two skulls that did not fit lie at its feet, and the seven stars of the Dipper are cut on a grave stele.

Body on the Wolf kit (`wolf.py`: legs, paws and head, as for the Kitsune), stood upright: the hind legs bent
under a vertical trunk, the forelegs raised with the paws together before the chest, the head tipped back.
- Head: the narrow fox head of the Kitsune (`wolf.head_ops` with a short, light muzzle), the ears laid back
  under the skull. The skull (`_skull`) sits over the crown like a cap, its face turned up with the fox's.
- Tails: one thick main tail from the croup down to the ground, with the other eight branching out of it in
  pairs and fanning across the back of the base, each a bushy brush with a swollen tip.
- Coat: directional lock fur (`bugbear.LockFur` through `canine.fur_pass`), a ruff on the chest.

Ground (earth): a grave stele with a rounded head and the Big Dipper's seven stars (raised studs joined by cut
lines), two fallen skulls (one with its jaw), pebbles and grass tufts.

FDM: shallower fur tiers, no star lines on the stele.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere, field_from_ops, rot_matrix
from detailed.bugbear import LockFur
from detailed.canine import FlatCone, _n, fur_pass, surface_details
from detailed.parts import bezier_tube_ops
from detailed.wolf import foreleg_ops, head_ops, hindleg_ops, lerp, paw_ops

META = {"name": "Huli jing", "diam": 25.0, "size": "M", "height": 18.0, "color": (208, 146, 82)}
TAGS = {"category": "monster", "race": "huli jing", "creature_type": "fey", "role": "shapeshifter",
        "weapons": ["bite", "claws"], "gear": ["skull"], "armor": "none",
        "features": ["nine tails", "branching tails", "fox", "skull", "pointed ears", "grave stele", "big dipper"],
        "pose": "standing on hind legs, skull on head, paws together, face to the sky"}
HEAD_TOP = None
DIPPER = [(-0.75, 0.55), (-0.3, 0.45), (0.05, 0.25), (0.35, 0.0), (0.38, -0.5), (0.85, -0.6), (0.85, -0.05)]  # star chart, unit square


def skeleton(g):
    S = {}
    S["head_c"] = np.array([0.0, -1.0, g + 15.2])
    S["head_R"] = rot_matrix(-36.0, 0.0, 6.0)  # face raised to the sky, a little to its left
    # hind: hip, stifle, hock, paw (bent under the upright trunk); fore: shoulder, elbow, carpus, paw (raised)
    S["lh"] = [(1.25, 1.5, g + 7.6), (1.6, -0.5, g + 5.0), (1.5, 1.7, g + 2.3), (1.5, 0.4, g + 0.85)]
    S["rh"] = [(-1.25, 1.5, g + 7.6), (-1.6, -0.5, g + 5.0), (-1.5, 1.7, g + 2.3), (-1.5, 0.4, g + 0.85)]
    S["lf"] = [(1.3, 0.1, g + 12.6), (1.55, -1.25, g + 10.7), (0.6, -2.45, g + 12.0), (0.32, -2.75, g + 12.8)]
    S["rf"] = [(-1.3, 0.1, g + 12.6), (-1.55, -1.25, g + 10.7), (-0.6, -2.45, g + 12.0), (-0.32, -2.75, g + 12.8)]
    S["croup"] = np.array([0.0, 2.7, g + 7.8])
    return S


def _skull(ops, c, R, k, jaw=False):
    """A human skull, face toward local -Y, crown up: vault, brow, cheekbones, orbits, nose, teeth."""
    C = np.asarray(c, float)
    P = lambda q: C + k * (R @ np.asarray(q, float))  # noqa: E731
    E = lambda q, rad: Ellipsoid(P(q), np.asarray(rad, float) * k, R)  # noqa: E731
    rf = config.r_feature
    ops += [("add", E((0, 0.3, 0.5), (1.0, 1.25, 0.95)), 0.0),  # vault
            ("add", E((0, -0.55, 0.5), (0.86, 0.52, 0.72)), 0.3 * k),  # forehead
            ("add", E((0, -0.92, 0.6), (0.82, 0.3, 0.22)), 0.12 * k),  # brow ridge
            ("add", E((0, -0.95, -0.28), (0.5, 0.36, 0.38)), 0.2 * k)]  # upper jaw
    for sx in (-1, 1):
        ops.append(("add", E((sx * 0.62, -0.82, 0.0), (0.3, 0.34, 0.26)), 0.15 * k))  # cheekbones
        ops.append(("sub", E((sx * 0.38, -1.12, 0.26), (0.26, 0.24, 0.23)), 0.06 * k))  # orbits
        ops.append(("sub", E((sx * 1.12, 0.05, 0.05), (0.2, 0.55, 0.35)), 0.25 * k))  # temples
    ops.append(("sub", E((0, -1.22, -0.08), (0.12, 0.2, 0.19)), 0.04 * k))  # nasal cavity
    for j in range(6):  # upper teeth
        x = -0.32 + 0.128 * j
        ops.append(("add", Sphere(P((x, -1.18 + 0.12 * abs(x), -0.6)), rf(0.12 * k)), 0.03 * k))
    if jaw:
        ops.append(("add", E((0, -0.78, -0.9), (0.5, 0.42, 0.2)), 0.12 * k))  # mandible
        for sx in (-1, 1):
            ops.append(("add", Cone(P((sx * 0.42, -0.62, -0.9)), P((sx * 0.62, -0.15, -0.35)), 0.16 * k, 0.12 * k), 0.08 * k))  # ramus
        for j in range(6):
            x = -0.28 + 0.112 * j
            ops.append(("add", Sphere(P((x, -1.08 + 0.12 * abs(x), -0.74)), rf(0.09 * k)), 0.02 * k))


def build(seed=4242):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.085, 0.095))
    rf = config.r_feature
    g = H + 0.15
    S = skeleton(g)
    rng = np.random.default_rng(seed)
    ops, det = [], []
    # ---- upright trunk: haunches, belly, a deep ribcage and a narrow chest
    ops += [("add", Ellipsoid((0, 1.5, g + 8.2), (1.5, 1.4, 1.6)), 0.0),  # pelvis
            ("add", Ellipsoid((0, 0.95, g + 9.8), (1.35, 1.3, 1.6)), 0.8),  # belly
            ("add", Ellipsoid((0, 0.65, g + 11.6), (1.6, 1.5, 2.0), rot_matrix(10, 0, 0)), 0.8),  # ribcage
            ("add", Ellipsoid((0, -0.45, g + 11.9), (1.2, 0.85, 1.45)), 0.7)]  # chest
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 1.2, 1.8, g + 7.3), (0.95, 1.5, 1.8), rot_matrix(-25, 0, 0)), 0.7))  # haunch
        ops.append(("add", Ellipsoid((sx * 1.2, 0.5, g + 12.6), (0.7, 1.0, 1.3), rot_matrix(15, 0, 0)), 0.6))  # shoulder
    # ---- neck: up from the shoulders to the back of the tipped-back head
    hc, hR = S["head_c"], S["head_R"]
    nape = hc + hR @ np.array([0, 1.3, -0.1]) * 0.9
    root = np.array([0, 0.35, g + 12.8])
    ops += bezier_tube_ops(root, lerp(root, nape, 0.5) + np.array([0, 0.25, 0]), nape, 1.45, 1.05, n=6, k=0.6)
    ops.append(("add", Ellipsoid(lerp(root, nape, 0.4) + np.array([0, -0.7, 0]), (1.05, 0.9, 1.2)), 0.6))  # throat
    # ---- legs
    for key in ("lh", "rh"):
        ops += hindleg_ops(S[key])
        hp, st = np.asarray(S[key][0], float), np.asarray(S[key][1], float)
        ops.append(("add", Ellipsoid(lerp(hp, st, 0.4) + np.array([0, 0.5, 0]), (0.7, 0.75, 1.5), rot_matrix(30, 0, 0)), 0.5))
    for key in ("lf", "rf"):
        ops += foreleg_ops(S[key])
    for key, side in (("lh", 1), ("rh", -1)):
        foot = np.array(S[key][-1], float)
        b, d = paw_ops(np.array([foot[0], foot[1] - 0.25, g - 0.1]), _n((side * 0.15, -1.0, 0.0)), (0, 0, 1), s=0.85,
                       front=False, side=side)
        ops += b
        det += d
    for key, side in (("lf", 1), ("rf", -1)):  # forepaws raised and pressed together, toes up
        foot = np.array(S[key][-1], float)
        b, d = paw_ops(foot + np.array([0, -0.1, 0.35]), _n((0, -0.2, 1.0)), (side * 1.0, 0, 0), s=0.78, front=True, side=side)
        ops += b
        det += d
    # ---- tails: the main tail down to the ground, eight more branching out of it in pairs
    cr = S["croup"]
    main = [cr, cr + np.array([0, 1.4, -1.2]), cr + np.array([0.2, 3.0, -3.6]), cr + np.array([0.3, 4.4, -5.4]),
            cr + np.array([0.2, 5.6, -6.2])]
    tail_r = [1.05, 1.15, 1.15, 1.05, 0.95]
    for i in range(len(main) - 1):
        ops += bezier_tube_ops(main[i], (main[i] + main[i + 1]) / 2 + np.array([0, 0.25, 0.1]), main[i + 1],
                               tail_r[i], tail_r[i + 1], n=5, k=0.45 if i else 0.7)
    ops.append(("add", Ellipsoid(main[-1] + np.array([0, 0.6, 0.15]), (0.95, 1.3, 0.85)), 0.4))  # its tip
    tail_caps = [(main[i], main[i + 1], 1.4) for i in range(len(main) - 1)]
    tips = [(-7.3, 3.2), (7.3, 3.2), (-7.6, 6.4), (7.6, 6.4), (-5.6, 8.6), (5.6, 8.6), (-2.9, 9.6), (2.9, 9.6)]
    for j, (tx, ty) in enumerate(tips):
        a = lerp(main[1], main[3], (j // 2) / 3.0)  # branch roots in pairs down the main tail
        tip = np.array([tx, ty, g + 3.4 + 0.6 * (j % 3)])  # the brush tips curl up off the ground
        low = lerp(a, tip, 0.55)
        low[2] = g + 1.3
        mid = lerp(a, low, 0.5) + np.array([0, 0, -0.4])
        ops += bezier_tube_ops(a, mid, low, 0.55, 1.0, n=6, k=0.4)  # narrow at the root, swelling
        ops += bezier_tube_ops(low, lerp(low, tip, 0.5) + np.array([0, 0, -0.5]), tip, 1.0, 0.78, n=6, k=0.4)
        d = _n(tip - lerp(low, tip, 0.5))
        ops.append(("add", Cone(tip, tip + d * 1.5, 0.78, rf(0.25)), 0.35))  # drawn to a point
        tail_caps.append((a, low, 1.3))
        tail_caps.append((low, tip + d * 1.5, 1.3))
    # ---- head: narrow fox head, face raised
    hb, hd, info = head_ops(hc, hR, s=0.9, w=0.82, mh=0.78, jaw_open=14.0, stretch=0.24)
    ops += hb
    det += hd
    f = field_from_ops(ops, h, pad=2.0)
    # ---- coat
    Jn = {k: [np.asarray(p, float) for p in S[k]] for k in ("lf", "rf", "lh", "rh")}
    a = config.fdm_pick(1.0, 0.7)
    regions = [
        LockFur([(info["muzzle0"], info["muzzle1"], 1.0)], hR @ np.array([0, 1.0, 0.3]), 0.18, 0.3, 0.025 * a, seed),
        LockFur([(hc, info["skull"], 1.6), (info["brow"], info["muzzle0"], 0.9)], hR @ np.array([0, 1.0, 0.2]),
                0.22, 0.4, 0.05 * a, seed + 1),
        LockFur([(root, nape, 1.8)], (0, 0.3, -1.0), 0.3, 0.7, 0.1 * a, seed + 2),  # neck
        LockFur([(np.array([0, -0.6, g + 12.8]), np.array([0, -0.4, g + 10.2]), 1.5)], (0, -0.1, -1.0), 0.34, 0.9,
                0.16 * a, seed + 3),  # chest ruff
        LockFur([(lerp(Jn[k][1], Jn[k][2], 0.5), Jn[k][3], 0.9) for k in Jn], _n((0, 0.15, -1.0)), 0.2, 0.34, 0.03 * a,
                seed + 4),  # lower legs: close
        LockFur(tail_caps, (0, 0.6, -0.8), 0.4, 1.0, 0.15 * a, seed + 5),  # tails: bushy
    ]
    body_fur = LockFur([], (0, 0.3, -0.95), 0.3, 0.6, 0.08 * a, seed + 6)
    quiet = [(info["muzzle1"], info["nose"], 0.6), (info["jaw0"], info["jaw1"], 0.6)]
    fur_pass(f, regions, body_fur, quiet=quiet, band=0.8)
    for op, p, k in det:
        f.apply(p, op, k)
    surface_details(f, info)
    # ---- ears laid back under the skull, then the skull itself set over the crown
    Pe = lambda q: hc + hR @ (np.asarray(q, float) * 0.9)  # noqa: E731
    sk = []
    for sx in (-1, 1):
        b0, tip = Pe((sx * 0.95, 0.5, 0.75)), Pe((sx * 2.0, 1.2, 2.5))  # pricked up and out from under the skull
        opening = hR @ _n((sx * 0.35, -1.0, 0.1))
        sk.append(("add", FlatCone(b0, tip, 0.75, rf(0.2), config.fdm_pick(0.8, 1.1), side=np.cross(opening, tip - b0), rr=0.25), 0.25))
    skull_c = Pe((0, -0.9, 1.45))
    _skull(sk, skull_c, hR @ rot_matrix(12, 0, 0), 1.1)
    for op, p, k in sk:
        f.apply(p, op, k)
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    top = f.surface_point(skull_c, (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- graveyard: a stele cut with the Big Dipper, fallen skulls, pebbles, grass
    gops = []
    st_c = np.array([-7.4, -1.6, H])
    stR = rot_matrix(0, 0, -28)  # turned toward the front
    sw, sd, sh = 1.5, 0.55, 2.6
    gops.append(("add", Box(st_c + np.array([0, 0, sh]), (sw, sd, sh), 0.12, stR), 0.0))
    gops.append(("add", Ellipsoid(st_c + np.array([0, 0, 2 * sh]), (sw, sd, 0.75), stR), 0.1))  # rounded head
    gops.append(("add", Box(st_c + np.array([0, 0, 0.3]), (sw + 0.35, sd + 0.3, 0.4), 0.1, stR), 0.15))  # plinth
    face = stR @ np.array([0, -1.0, 0])
    lat = stR @ np.array([1.0, 0, 0])
    stars = [st_c + np.array([0, 0, sh * 1.25]) + lat * (x * 1.05) + np.array([0, 0, z * 2.0]) + face * (sd - 0.05)
             for x, z in DIPPER]
    for p in stars:
        gops.append(("add", Sphere(p, rf(0.2)), 0.04))
    if not config.FDM:
        for p0, p1 in zip(stars[:-1], stars[1:]):
            gops.append(("sub", Cone(p0 - face * 0.05, p1 - face * 0.05, 0.06), 0.02))
        gops.append(("sub", Cone(stars[3] - face * 0.05, stars[6] - face * 0.05, 0.06), 0.02))
    _skull(gops, np.array([-3.9, -7.4, H + 0.55]), rot_matrix(-18, 12, 35), 0.62, jaw=True)  # fallen, on its side
    _skull(gops, np.array([5.6, -5.6, H + 0.5]), rot_matrix(160, 0, -40), 0.6)  # fallen, upside down
    for c, r in (((-9.4, -6.0), 0.5), ((8.8, -2.8), 0.45), ((1.2, -9.8), 0.42), ((-2.6, -10.4), 0.36)):
        gops.append(("add", Ellipsoid((c[0], c[1], H + 0.1), (r * 1.2, r, r * 0.7), rot_matrix(0, 0, rng.uniform(0, 180))), 0.12))
    for cx, cy in ((-6.8, -7.4), (8.2, -6.4)):
        for _ in range(8):
            ang, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 0.7)
            p0 = np.array([cx + r * math.cos(ang), cy + r * math.sin(ang), H - 0.2])
            lean = rng.uniform(25, 50)
            ln = rng.uniform(1.0, 1.7)
            d = np.array([math.cos(ang) * math.sin(math.radians(lean)), math.sin(ang) * math.sin(math.radians(lean)),
                          math.cos(math.radians(lean))])
            gops += bezier_tube_ops(p0, p0 + np.array([0, 0, ln * 0.5]) + d * ln * 0.2, p0 + d * ln,
                                    rf(config.fdm_pick(0.3, 0.4)), rf(0.2), n=4, k=0.05)
    gf = field_from_ops(gops, config.vox(0.08), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    out = base + gf.to_manifold() + m_body
    parts = out.decompose()
    if len(parts) > 1:
        out = max(parts, key=lambda q: q.volume())
    return out


def _frame3(d):
    from detailkit.sdf import frame
    u, v, w = frame(d)
    return np.stack([u, v, w], 1)


def measure_height(m):
    """Top of the worn skull above the base top (the tails excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/huli_jing.py",
#  "items": [
#   {"id": "detail:huli_jing", "name": "Huli jing", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/huli_jing.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["tomb"],
#     "features": ["big dipper", "branching tails", "fox", "grave stele", "nine tails", "pointed ears", "skull"],
#     "gear": ["skull"],
#     "origin": ["chinese"],
#     "pose": ["standing on hind legs, skull on head, paws together, face to the sky"],
#     "race": ["huli jing"],
#     "role": ["shapeshifter"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///

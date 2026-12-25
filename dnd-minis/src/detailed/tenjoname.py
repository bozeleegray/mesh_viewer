"""Tenjoname, Medium, 25 mm base: the ceiling licker of Japanese folklore (Toriyama Sekien), a tall, gaunt, stooping
yokai that appears in cold, empty old houses at night and licks the ceilings with its enormous tongue, leaving the
dark stains found on old ceiling boards. It stands on spindly legs in a dim old room, stretched up to its full
height, its long tongue lolling up to lick a smoke-stained rafter beam, its wild hair bristling, its long arms
hanging down.

Built directly as one signed-distance field in the 25 mm frame: a tall, emaciated figure with a ribbed torso and a
loincloth, spindly legs with knobbly knees and long feet, long thin arms hanging down with long fingers; a head
tipped back with a wild bristly mane, bulging eyes, a big nose and a gaping mouth from which an enormous tongue
curls up to the rafter; an old house frame: two posts and a crossbeam rafter with stains, ceiling boards; a
toppled andon lamp.

Base (flagstone): an old house floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Tenjoname", "diam": 25.0, "size": "M", "height": 20.0, "color": (120, 100, 90)}
TAGS = {"category": "monster", "race": "tenjoname", "creature_type": "fey", "role": "house yokai",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["tall gaunt body", "enormous tongue", "wild hair"],
        "pose": "stretched up licking a rafter beam"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=6565):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.0), config.vox(0.075))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- old house frame: posts, a crossbeam rafter, ceiling boards
    yb = 3.5
    BZ = G + 18.0
    for sx in (-1, 1):
        f.add(Box(np.array([sx * 7.5, yb, G + 9.2]), (0.6, 0.6, 9.4), 0.08), k=0.03)
    f.add(Displace(Box(np.array([0, yb, BZ]), (8.2, 0.75, 0.6), 0.1), lambda X, Y, Z: 0.06 * nz(X * 2, Y * 2, Z * 2), 0.08), k=0.05)  # rafter beam
    f.add(Box(np.array([0, yb + 1.4, BZ + 0.75]), (8.2, 2.4, fp(0.3, 0.47)), 0.05), k=0.03)  # ceiling boards behind
    for x in ((-5.0, -2.5, 2.5, 5.0) if not config.FDM else ()):
        f.sub(Box(np.array([x, yb + 1.4, BZ + 0.45]), (0.1, 2.5, 0.1), 0.02), k=0.01)  # board joints
    for x in (-6.0, -2.0, 2.0, 6.0):  # rafters under the boards
        f.add(Box(np.array([x, yb + 2.1, BZ + 0.1]), (fp(0.4, 0.52), 1.7, fp(0.4, 0.52)), 0.06), k=0.04)
    rngs = np.random.default_rng(seed)
    for (x, y, s_) in ((-1.0, 0.9, 0.9), (0.6, 0.7, 0.7), (2.2, 0.5, 0.5)):  # licked stains on the beam
        f.add(Ellipsoid(np.array([x, yb - 0.7, BZ - 0.1]), (s_, fp(0.15, 0.3), s_ * 0.5)), k=0.05)
    for (x, y, s_) in ((-3.5, 2.0, 1.0), (0.8, 2.8, 1.3), (4.0, 1.6, 0.8), (-0.8, 3.6, 0.7)):  # stains spreading over the boards' underside
        for k_ in range(3):
            o = rngs.normal(0, 0.35, 2)
            f.add(Ellipsoid(np.array([x + o[0], yb - 1.0 + y + o[1], BZ + 0.45]), (s_ * rngs.uniform(0.6, 1.0), s_ * rngs.uniform(0.5, 0.9), 0.18)), k=0.1)
    cw = np.array([-6.9, yb - 0.6, BZ - 0.6])  # a cobweb in the corner of post and beam
    for a in (np.linspace(0, math.pi / 2, 5) if not config.FDM else ()):
        f.add(Tube([cw, cw + np.array([2.2 * math.cos(a), -0.05, -2.2 * math.sin(a)])], [fp(0.28, 0.42), fp(0.27, 0.4)]), k=0.03)
    for r in ((0.9, 1.6) if not config.FDM else ()):
        WQ = [cw + np.array([r * math.cos(a), -0.05, -r * math.sin(a)]) * np.array([1, 1, 1]) for a in np.linspace(0, math.pi / 2, 7)]
        f.add(Tube(WQ, [fp(0.27, 0.4)] * len(WQ)), k=0.03)
    # ---- the gaunt figure, stooped, stretched up onto its toes
    c = np.array([0.0, -0.5])
    hip = np.array([c[0], c[1], G + 7.6])
    for (sx, dy) in ((-1, -0.6), (1, 0.6)):
        toe = np.array([c[0] + sx * 1.3, c[1] + dy - 1.0, G + 0.3])
        ank = toe + np.array([0, 0.9, 1.4])  # heel raised high
        kn = (hip + ank) / 2 + np.array([sx * 0.4, -0.7, 0.2])
        f.add(Tube([hip + np.array([sx * 0.6, 0, 0]), kn, ank], [0.68, fp(0.45, 0.5), fp(0.4, 0.48)]), k=0.2)
        f.add(Sphere(kn, 0.55), k=0.12)  # knobbly knee
        f.add(Tube([ank, toe + np.array([0, 0.15, 0.15])], [fp(0.42, 0.5), fp(0.36, 0.48)]), k=0.15)  # long foot, arched
        for k_ in (-1, 0, 1):
            f.add(Tube([toe + np.array([k_ * 0.22, 0.1, 0.15]), toe + np.array([k_ * 0.3, -0.45, 0.0])], [fp(0.28, 0.46), fp(0.27, 0.45)]), k=0.05)  # toes gripping
    f.add(Ellipsoid(hip + np.array([0, 0, 0.3]), (1.2, 0.9, 0.8)), k=0.4)  # pelvis
    f.add(Box(hip + np.array([0, -0.75, -0.4]), (0.7, fp(0.25, 0.4), 1.0), 0.15), k=0.1)  # loincloth flap
    f.add(Torus(hip + np.array([0, 0, 0.55]), (0, 0, 1), 1.05, fp(0.25, 0.47)), k=0.1)
    SP = spline([hip + np.array([0, 0, 0.6]), hip + np.array([0, 0.75, 3.0]), hip + np.array([0, 0.45, 5.4]), hip + np.array([0, -0.45, 6.6])], 3)  # stooped spine
    f.add(Displace(Tube(SP, np.linspace(0.95, 1.2, len(SP)).tolist()), lambda X, Y, Z: 0.08 * nz(X * 3.5, Y * 3.5, Z * 1.5), 0.1), k=0.5)  # sinewy torso
    for q in SP[1:-1]:
        f.add(Sphere(q + np.array([0, 1.0, 0.1]), fp(0.3, 0.42)), k=0.12)  # knobs of the spine
    ch = SP[-3]
    for j in range(5):  # ribs
        z = -0.1 - 0.45 * j
        f.add(Tube([ch + np.array([-1.0, 0.2, z]), ch + np.array([0, -1.0, z - 0.3]), ch + np.array([1.0, 0.2, z])], [fp(0.28, 0.45)] * 3), k=0.06)
    for sx in (-1, 1):  # sinews down the belly
        f.add(Tube([ch + np.array([sx * 0.35, -0.95, -2.4]), hip + np.array([sx * 0.3, -0.75, 0.9])], [fp(0.28, 0.45)] * 2), k=0.1)
    sh = SP[-1]
    # one long arm reaching up to grip the rafter beam, the other hanging, long fingers
    for sx in (-1, 1):
        s0 = sh + np.array([sx * 1.4, 0, -0.2])
        if sx > 0:
            hd = np.array([2.6, yb - 0.85, BZ - 1.0])
            el = (s0 + hd) / 2 + np.array([0.9, -0.4, -0.3])
        else:
            el = s0 + np.array([sx * 0.6, -0.4, -3.0])
            hd = el + np.array([sx * 0.2, -0.6, -2.8])
        f.add(Tube([sh + np.array([sx * 0.6, 0, 0]), s0, el, hd], [0.7, 0.48, fp(0.38, 0.5), fp(0.34, 0.48)]), k=0.2)
        f.add(Sphere(el, 0.45), k=0.1)
        f.add(Sphere(hd, 0.42), k=0.08)
        for k_ in range(4):
            if sx > 0:
                q0 = hd + np.array([0.2 * (k_ - 1.5), 0, 0.2])
                F = [q0, q0 + np.array([0, 0.15, 0.55]), q0 + np.array([0, 0.75, 0.6])]  # fingers hooked over the beam
            else:
                F = [hd, hd + np.array([sx * 0.2 * (k_ - 1.5) * 0.4, -0.15 * (k_ - 1.5), -1.3])]
            f.add(Tube(F, [fp(0.27, 0.46)] * len(F)), k=0.03)
    # ---- head tipped right back, face to the ceiling, mouth open, the long tongue rising from it
    hc = sh + np.array([0, 0.35, 1.55])
    fn = _n(np.array([0, -0.3, 1.0]))
    fu = _n(np.array([0, 1.0, 0.3]))
    f.add(Tube([sh, hc - fn * 0.4], [0.55, 0.5]), k=0.3)
    f.add(Ellipsoid(hc, (1.1, 1.2, 1.15)), k=0.3)
    for sx in (-1, 1):
        e = hc + fn * 0.95 + fu * 0.4 + np.array([sx * 0.45, 0, 0])
        f.add(Sphere(e, 0.32), k=0.03)  # bulging eyes, rolled toward the beam
        f.sub(Sphere(e + fn * 0.22 + fu * 0.08, fp(0.14, 0.16)), k=0.02)
        f.add(Sphere(hc + fn * 0.75 - fu * 0.25 + np.array([sx * 0.7, 0, 0]), 0.3), k=0.1)  # gaunt cheekbones
    f.add(Cone(hc + fn * 1.0 + fu * 0.05, hc + fn * 1.45 - fu * 0.15, 0.35, rf(0.3)), k=0.1)  # big nose
    mo = hc + fn * 0.85 - fu * 0.6
    f.sub(Ellipsoid(mo, (0.6, 0.5, 0.45)), k=0.05)  # gaping mouth
    tip = np.array([-0.4, yb - 0.6, BZ - 0.65])
    T = spline([mo + fn * 0.05, mo + fn * 1.1 - fu * 0.2, mo + fn * 2.2 + np.array([0, 0.6, 0]), np.array([-0.1, yb - 1.4, BZ - 1.1]), tip], 4)
    nT = len(T)
    f.add(Tube(T, [0.5 + 0.22 * math.sin(math.pi * i / (nT - 1)) for i in range(nT)]), k=0.15)  # enormous tongue
    f.add(Ellipsoid(np.array([-0.5, yb - 0.6, BZ - 0.75]), (1.0, 0.5, fp(0.3, 0.45))), k=0.15)  # tongue tip flattened on the beam
    rngm = np.random.default_rng(seed + 2)
    for j in range(24):  # a wild, all-round shock of hair
        d = _n(rngm.normal(0, 1, 3))
        if np.dot(d, fn) > 0.15:
            d = _n(d - fn * (np.dot(d, fn) + 0.3))
        p = hc + d * 0.95
        L = rngm.uniform(1.2, 2.0)
        f.add(Tube(spline([p, p + d * L * 0.5 + rngm.normal(0, 0.2, 3), p + d * L + rngm.normal(0, 0.3, 3)], 2), np.linspace(fp(0.42, 0.52), fp(0.28, 0.47), 5).tolist()), k=0.12)
    HEAD_TOP = float(BZ + 0.9 - H)
    # ---- a toppled andon: frame, paper panels, and its spilt oil dish
    al = np.array([-5.0, -5.0, G + 0.95])
    Ra = rot_matrix(75, 0, 30)
    for (dx, dy) in ((-0.8, -0.8), (0.8, -0.8), (-0.8, 0.8), (0.8, 0.8)):
        f.add(Box(al + Ra @ np.array([dx, dy, 0.0]), (fp(0.28, 0.45), fp(0.28, 0.45), 1.75), 0.04, Ra), k=0.03)  # frame posts
    for zz in (-1.6, 1.6, 0.0):
        f.add(Box(al + Ra @ np.array([0, 0, zz]), (1.0, 1.0, fp(0.28, 0.45)), 0.04, Ra), k=0.03)  # frame rails
    f.add(Box(al + Ra @ np.array([0, 0, 0.8]), (0.75, 0.75, 0.75), 0.05, Ra), k=0.03)  # paper panels
    f.add(Box(al + Ra @ np.array([0, 0, -0.8]), (0.75, 0.75, 0.75), 0.05, Ra), k=0.03)
    od = np.array([-2.6, -6.6, G - 0.1])
    f.add(Cone(od, od + np.array([0, 0, 0.35]), 0.7, 0.95), k=0.05)  # oil dish, tipped
    f.sub(Cone(od + np.array([0, 0, 0.25]), od + np.array([0, 0, 0.55]), 0.35, fp(0.5, 0.4)), k=0.03)
    f.add(Displace(Ellipsoid(od + np.array([-0.9, 0.9, -0.25]), (1.6, 1.0, 0.45)), lambda X, Y, Z: 0.05 * nz(X * 4, Y * 4, Z), 0.06), k=0.15)  # spilt oil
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
    base, _ = textured_base(META["diam"], "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the ceiling boards above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tenjoname.py",
#  "items": [
#   {"id": "detail:tenjoname", "name": "Tenjoname", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/tenjoname.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["enormous tongue", "tall gaunt body", "wild hair"],
#     "origin": ["japanese"],
#     "pose": ["stretched up licking a rafter beam"],
#     "race": ["tenjoname"],
#     "role": ["house yokai"]}}
#  ]}
# ///

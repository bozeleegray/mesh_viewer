"""Uwan, Medium, 25 mm base: the shouting yokai of Japanese folklore (Toriyama Sekien), which lurks in old temples and
abandoned houses and bursts out with a deafening shout of "Uwan!" at anyone who passes. Here it bursts half out of a
crumbling earthen temple wall under a tiled coping, a hulking, wild-haired figure with blackened ohaguro teeth and
a mouth stretched in a roar, its clawed hands spread wide, plaster cracking and tumbling round it, a startled crow
flapping off the coping.

Built directly as one signed-distance field in the 25 mm frame: a thick earthen tsuijibei wall with horizontal
lines, a tiled roof coping with ridge and eaves, a broken hole bursting outward with plaster chunks; the uwan:
a hulking torso, huge shoulders, arms flung wide with clawed hands, a head thrown forward with wild hair, bulging
eyes, a broad nose, a huge roaring mouth lined with blackened teeth; fallen plaster and a crow on the coping.

Base (rocky): a temple lane.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Uwan", "diam": 25.0, "size": "M", "height": 15.0, "color": (150, 130, 110)}
TAGS = {"category": "monster", "race": "uwan", "creature_type": "fey", "role": "shouting yokai",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["bursting from a wall", "blackened teeth", "roaring mouth", "clawed hands"],
        "pose": "bursting half out of a temple wall, roaring"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=7373):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 16.0), config.vox(0.078))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- the earthen tsuijibei wall with a tiled coping, a timber post at one end and a broken end at the other
    yw = 4.0
    WT = G + 11.0
    WL = 9.6
    f.add(Displace(Box(np.array([0, yw, (G - 0.6 + WT) / 2]), (WL, 1.6, (WT - G + 0.6) / 2), 0.2),
                   lambda X, Y, Z: 0.08 * nz(X * 1.5, Y * 1.5, Z * 1.5), 0.1), k=0.05)
    for z in (G + 3.0, G + 6.0, G + 9.0):  # horizontal lines (sujibei)
        f.add(Box(np.array([0, yw - 1.6, z]), (WL, fp(0.2, 0.45), fp(0.2, 0.5)), 0.05), k=fp(0.02, 0.1))
    f.add(Box(np.array([0, yw, WT + 0.4]), (WL + 0.5, 2.4, fp(0.34, 0.5)), 0.1), k=0.03)  # coping eaves
    f.add(Box(np.array([0, yw, WT + 1.1]), (WL + 0.3, 1.2, 0.5), 0.1), k=0.05)  # coping
    for x in np.arange(-WL + 0.3, WL + 0.1, 1.2):  # tile rolls on the eaves
        f.add(Tube([np.array([x, yw - 2.4, WT + 0.75]), np.array([x, yw + 2.4, WT + 0.75])], [fp(0.33, 0.5)] * 2), k=0.03)
    f.add(Tube([np.array([-WL - 0.3, yw, WT + 1.7]), np.array([WL + 0.3, yw, WT + 1.7])], [0.5, 0.5]), k=0.05)  # ridge
    f.add(Box(np.array([WL - 0.1, yw, (G - 0.6 + WT) / 2]), (0.75, 1.9, (WT - G + 0.6) / 2), 0.1), k=0.05)  # timber corner post
    f.add(Sphere(np.array([WL + 0.3, yw, WT + 1.75]), 0.75), k=0.1)  # end tile on the ridge
    rngw = np.random.default_rng(seed + 9)
    f.sub(Box(np.array([-WL - 1.2, yw, G + 4.6]), (1.6, 2.5, 5.6), 0.1, rot_matrix(0, 18, 0)), k=0.1)  # the other end broken away on a slant
    for zz in (3.0, 7.5):
        f.sub(Sphere(np.array([-WL + 0.1, yw - 0.3, G + zz]), 1.0), k=0.25)  # bites out of the broken edge
    for k_ in range(5):  # rubble at its foot
        f.add(Box(np.array([-WL + rngw.uniform(-0.8, 1.0), yw - 2.2 + rngw.uniform(-0.8, 0.8), G + 0.3]), (0.6, 0.5, fp(0.35, 0.47)), 0.1,
                  rot_matrix(rngw.uniform(-15, 15), 0, rngw.uniform(0, 90))), k=0.05)
    # ---- the jagged hole it bursts out of: cracks radiating across the plaster, the straw-and-mud core exposed
    hc0 = np.array([0.5, yw - 1.6, G + 6.0])
    for k_ in range(8):
        o = np.array([rngw.uniform(-2.2, 2.2), 0, rngw.uniform(-2.2, 2.2)])
        f.sub(Box(hc0 + o + np.array([0, 0.2, 0]), (rngw.uniform(1.2, 2.0), 1.0, rngw.uniform(1.0, 1.8)), fp(0.25, 0.45), rot_matrix(0, rngw.uniform(-45, 45), 0)), k=fp(0.1, 0.3))
    f.add(Displace(Box(hc0 + np.array([0, 1.4, 0]), (4.0, 0.3, 3.8), 0.3), lambda X, Y, Z: 0.25 * nz(X * 3, Y * 3, Z * 3), 0.3), k=0.1)  # straw-and-mud core
    for k_ in range(fp(14, 6)):  # straw poking out of the broken core
        a = rngw.uniform(0, 2 * math.pi)
        rr = rngw.uniform(2.4, 3.4)
        p = hc0 + np.array([rr * math.cos(a), 0.4, rr * math.sin(a)])
        dd = _n(np.array([math.cos(a + rngw.uniform(-0.6, 0.6)), -0.5, math.sin(a + rngw.uniform(-0.6, 0.6))]))
        f.add(Tube([p, p + dd * rngw.uniform(0.6, 1.0)], [fp(0.29, 0.47), fp(0.28, 0.46)]), k=0.05)
    for k_ in range(9 if not config.FDM else 0):  # cracks radiating out across the plaster
        a = k_ * 2 * math.pi / 9 + rngw.uniform(-0.2, 0.2)
        p0 = hc0 + np.array([3.2 * math.cos(a), -0.05, 3.2 * math.sin(a)])
        CQ = [p0]
        for t in range(3):
            CQ.append(CQ[-1] + np.array([1.2 * math.cos(a + rngw.uniform(-0.5, 0.5)), 0, 1.2 * math.sin(a + rngw.uniform(-0.5, 0.5))]))
        f.sub(Tube(CQ, [fp(0.09, 0.14)] * len(CQ)), k=0.02)
    for j in range(12):  # broken plaster rim
        a = j * 2 * math.pi / 12
        p = hc0 + np.array([3.4 * math.cos(a), -0.6, 3.4 * math.sin(a)])
        f.add(Box(p, (0.6, fp(0.4, 0.5), fp(0.45, 0.5)), 0.1, rot_matrix(rng.uniform(-30, 30), rng.uniform(-30, 30), math.degrees(a))), k=fp(0.05, 0.15))
    # ---- the uwan bursting out
    tc = hc0 + np.array([0, -1.8, 0.3])
    f.add(Ellipsoid(tc, (2.6, 1.8, 2.6)), k=0.7)  # hulking torso
    for sx in (-1, 1):
        f.add(Sphere(tc + np.array([sx * 2.4, -0.2, 1.4]), 1.2), k=0.6)  # huge shoulders
    for sx in (-1, 1):  # arms flung wide, clawed hands spread
        sh = tc + np.array([sx * 2.8, -0.3, 1.4])
        el = sh + np.array([sx * 2.0, -1.4, 0.8])
        hd = el + np.array([sx * 1.2, -1.6, 1.4])
        f.add(Tube([sh, el, hd], [1.0, 0.75, 0.6]), k=0.35)
        f.add(Sphere(hd, 0.65), k=0.15)
        for k_ in range(4):
            a = math.radians(-40 + 27 * k_)
            d = _n(np.array([sx * math.cos(a) * 0.6, -0.7, math.sin(a) + 0.3]))
            f.add(Tube(spline([hd, hd + d * 0.9, hd + d * 1.4 - np.array([0, 0.3, 0.3])], 2), [fp(0.32, 0.5), fp(0.3, 0.48), fp(0.28, 0.47), fp(0.27, 0.47), rf(0.22)]), k=0.04)  # claws
    # head thrust forward, roaring
    hc = tc + np.array([0, -2.0, 2.0])
    f.add(Tube([tc + np.array([0, -0.8, 1.6]), hc + np.array([0, 0.6, -0.6])], [1.2, 1.0]), k=0.5)
    f.add(Ellipsoid(hc, (1.6, 1.5, 1.7)), k=0.4)
    f.add(Ellipsoid(hc + np.array([0, -1.2, 0.75]), (1.4, 0.45, 0.35)), k=0.2)  # heavy brow
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.6, -1.35, 0.35])
        f.add(Sphere(e, 0.42), k=0.04)  # bulging eyes
        f.sub(Sphere(e + np.array([0, -0.35, 0]), 0.18), k=0.02)
    f.add(Cone(hc + np.array([0, -1.5, 0.3]), hc + np.array([0, -2.0, -0.15]), 0.4, 0.5), k=0.15)  # broad nose
    mo = hc + np.array([0, -1.35, -0.9])
    f.sub(Ellipsoid(mo, (1.45, 0.9, 1.0)), k=0.08)  # huge roaring mouth
    f.add(Tube([mo + np.array([-1.45, -0.3, 0.1]), mo + np.array([0, -0.75, 0.95]), mo + np.array([1.45, -0.3, 0.1])], [fp(0.3, 0.46)] * 3), k=0.1)  # curled upper lip
    f.add(Tube([mo + np.array([-1.35, -0.3, -0.1]), mo + np.array([0, -0.75, -0.95]), mo + np.array([1.35, -0.3, -0.1])], [fp(0.3, 0.46)] * 3), k=0.1)  # lower lip
    for j in range(7):  # big blackened ohaguro teeth, top and bottom, the focal point
        x = -0.96 + 0.32 * j
        cz = 1.0 - 0.18 * abs(j - 3) / 3
        f.add(Box(mo + np.array([x, -0.62, 0.62 * cz]), (fp(0.2, 0.22), fp(0.22, 0.24), 0.3), 0.05), k=0.01)
        f.add(Box(mo + np.array([x, -0.62, -0.62 * cz]), (fp(0.2, 0.22), fp(0.22, 0.24), 0.3), 0.05), k=0.01)
    rngh = np.random.default_rng(seed + 11)
    for j in range(22):  # wild, tangled hair
        d = _n(rngh.normal(0, 1, 3) + np.array([0, 0.6, 0.8]))
        p = hc + d * np.array([1.4, 1.3, 1.5])
        L = rngh.uniform(1.4, 2.4)
        HQ = spline([p, p + d * L * 0.4 + rngh.normal(0, 0.35, 3), p + d * L * 0.75 + rngh.normal(0, 0.45, 3), p + d * L + rngh.normal(0, 0.5, 3) + np.array([0, 0, -0.3])], 3)
        f.add(Tube(HQ, np.linspace(fp(0.45, 0.55), fp(0.3, 0.47), len(HQ)).tolist()), k=0.15)
    HEAD_TOP = float(WT + 3.6 - H)
    # ---- fallen plaster on the lane
    for j in range(7):
        p = np.array([rng.uniform(-7, 7), rng.uniform(-8, -1), G + 0.3])
        f.add(Box(p, (rng.uniform(0.5, 0.9), rng.uniform(0.4, 0.8), fp(0.35, 0.47)), 0.1, rot_matrix(rng.uniform(-15, 15), rng.uniform(-15, 15), rng.uniform(0, 90))), k=0.03)
    # ---- a startled crow on the coping: beak, tail, wings spread into primaries
    cw = np.array([-6.0, yw, WT + 2.0])
    f.add(Ellipsoid(cw + np.array([0, 0, 0.5]), (0.6, 1.0, 0.6), rot_matrix(-25, 0, 0)), k=0.15)  # body
    f.add(Sphere(cw + np.array([0, -0.9, 1.05]), 0.45), k=0.12)  # head
    f.add(Cone(cw + np.array([0, -1.25, 1.05]), cw + np.array([0, -2.0, 0.9]), fp(0.25, 0.42), rf(0.15)), k=0.04)  # beak
    for sg in (-1, 1):
        f.add(Sphere(cw + np.array([sg * 0.3, -1.1, 1.2]), fp(0.12, 0.18)), k=0.02)  # eyes
    f.add(Box(cw + np.array([0, 1.2, 0.2]), (0.45, 0.6, fp(0.28, 0.52)), 0.1, rot_matrix(20, 0, 0)), k=0.08)  # fanned tail
    for sg in (-1, 1):
        sh = cw + np.array([sg * 0.45, -0.1, 0.8])
        wt = sh + np.array([sg * 1.6, 0.2, 1.2])
        f.add(Tube([sh, wt], [fp(0.35, 0.47), fp(0.28, 0.47)]), k=0.1)  # wing arm
        f.add(Ellipsoid((sh + wt) / 2 + np.array([0, 0.25, -0.05]), (0.9, 0.5, fp(0.29, 0.52)), rot_matrix(0, sg * -35, 0)), k=0.1)  # coverts
        for k_ in range(5 if not config.FDM else 3):  # spread primaries
            a = math.radians(-50 + fp(25, 45) * k_)
            dd = _n(np.array([sg * math.cos(a), 0.35, math.sin(a) + 0.3]))
            f.add(Tube([wt, wt + dd * 1.2], [fp(0.31, 0.52), fp(0.3, 0.5)]), k=0.06)
    for sg in (-1, 1):
        f.add(Tube([cw + np.array([sg * 0.25, 0.1, 0.1]), cw + np.array([sg * 0.3, -0.2, -0.45])], [fp(0.28, 0.45)] * 2), k=0.05)  # legs gripping the ridge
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
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the wall's ridge above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/uwan.py",
#  "items": [
#   {"id": "detail:uwan", "name": "Uwan", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/uwan.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["temple", "urban"],
#     "features": ["blackened teeth", "bursting from a wall", "clawed hands", "roaring mouth"],
#     "origin": ["japanese"],
#     "pose": ["bursting half out of a temple wall, roaring"],
#     "race": ["uwan"],
#     "role": ["shouting yokai"]}}
#  ]}
# ///

"""Kyokotsu, Medium, 25 mm base: the crazy bones of Japanese folklore (Toriyama Sekien), a skeletal ghost with
wild white hair and a tattered white burial robe that rises out of an old well, where its bones were thrown, to
curse with a terrible grudge. It hauls itself up out of the stone well-curb under the well's wooden frame and
pulley, bony hands gripping the rim, skull grinning, its hair and robe streaming, the well bucket dangling on its
rope beside it.

Built directly as one signed-distance field in the 25 mm frame: a round stone well-curb of fitted blocks with a
rim, a wooden frame of two posts and a crossbeam with a pulley wheel, a rope and a hanging bucket; the ghost
rising from the shaft: a ribcage with spine and collarbones under a ragged white robe with hanging sleeves, bony
arms with skeletal fingers clutching the rim, a skull with deep sockets, a nasal hole and grinning teeth, a
hitai-kakushi headband, and long, wild white hair streaming back.

Base (rocky): an overgrown yard.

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

META = {"name": "Kyokotsu", "diam": 25.0, "size": "M", "height": 18.0, "color": (200, 195, 180)}
TAGS = {"category": "monster", "race": "kyokotsu", "creature_type": "undead", "role": "skeletal ghost",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["skeleton", "wild white hair", "burial robe", "old well"],
        "pose": "hauling itself out of a well, hands on the rim"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=4545):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 19.0), config.vox(0.075))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    wc = np.array([0.0, 1.5])
    RW, TW = 4.6, G + 3.6  # well outer radius and rim top
    # ---- stone well-curb: a ring of fitted blocks with a rim
    def curb(X, Y, Z):
        r = np.sqrt((X - wc[0]) ** 2 + (Y - wc[1]) ** 2)
        return np.maximum(np.maximum(r - RW, (RW - 1.3) - r), np.maximum(Z - TW, (G - 0.5) - Z))

    f.add(Func(curb, (wc[0] - RW - 0.2, wc[1] - RW - 0.2, G - 0.6), (wc[0] + RW + 0.2, wc[1] + RW + 0.2, TW + 0.1)), k=0.05)
    for z in (G + 1.2, G + 2.4):  # block courses
        f.sub(Torus(np.array([wc[0], wc[1], z]), (0, 0, 1), RW + 0.05, fp(0.12, 0.18)), k=0.02)
    for j in range(12):
        a = j * 2 * math.pi / 12 + (0.26 if j % 2 else 0)
        p = np.array([wc[0] + (RW + 0.05) * math.cos(a), wc[1] + (RW + 0.05) * math.sin(a), G + 1.8])
        f.sub(Box(p, (0.18, 0.18, 1.9), 0.02, rot_matrix(0, 0, math.degrees(a))), k=0.02)  # vertical joints
    f.add(Torus(np.array([wc[0], wc[1], TW]), (0, 0, 1), RW - 0.65, 0.55), k=0.1)  # rim
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - wc[0]) ** 2 + (Y - wc[1]) ** 2) - (RW - 1.2), np.maximum(Z - (G + 1.6), (G - 0.5) - Z)),
               (wc[0] - RW, wc[1] - RW, G - 0.6), (wc[0] + RW, wc[1] + RW, G + 1.7)), k=0.05)  # the shaft's dark water plug
    # ---- wooden frame, pulley, rope and bucket
    for sx in (-1, 1):
        f.add(Box(np.array([wc[0] + sx * (RW + 0.1), wc[1] + 1.0, G + 7.0]), (fp(0.4, 0.5), fp(0.4, 0.5), 7.2), 0.05), k=0.03)
    beam = np.array([wc[0], wc[1] + 1.0, G + 13.8])
    f.add(Box(beam, (RW + 1.0, fp(0.45, 0.5), fp(0.4, 0.5)), 0.05), k=0.03)
    for sy in (-1, 1):  # a small gabled roof over the frame
        f.add(Box(beam + np.array([0, sy * 0.95, 1.0]), (RW + 1.4, 1.15, fp(0.3, 0.47)), 0.06, rot_matrix(sy * -38, 0, 0)), k=0.05)
    f.add(Tube([beam + np.array([-RW - 1.4, 0, 1.75]), beam + np.array([RW + 1.4, 0, 1.75])], [fp(0.3, 0.5)] * 2), k=0.05)  # ridge pole
    for sx in (-1, 1):
        f.add(Box(beam + np.array([sx * (RW + 0.1), 0, 0.7]), (fp(0.3, 0.47), 0.3, 0.75), 0.05), k=0.04)  # gable struts
    ax_ = np.array([wc[0], wc[1] + 1.0, G + 11.0])
    f.add(Tube([ax_ + np.array([-RW - 0.6, 0, 0]), ax_ + np.array([RW + 0.6, 0, 0])], [fp(0.3, 0.48)] * 2), k=0.04)  # windlass axle
    f.add(Tube([ax_ + np.array([-1.5, 0, 0]), ax_ + np.array([1.5, 0, 0])], [0.65, 0.65]), k=0.06)  # drum
    if not config.FDM:
        for x in np.linspace(-1.3, 1.3, 7):
            f.add(Torus(ax_ + np.array([x, 0, 0]), (1, 0, 0), 0.66, 0.16), k=0.02)  # coils of rope on the drum
    ce = ax_ + np.array([RW + 0.6, 0, 0])
    f.add(Tube([ce, ce + np.array([0, -0.2, -1.4])], [fp(0.28, 0.48)] * 2), k=0.04)  # crank arm
    f.add(Tube([ce + np.array([0, -0.2, -1.4]), ce + np.array([0.9, -0.2, -1.4])], [fp(0.3, 0.48)] * 2), k=0.04)  # crank handle

    pw = beam + np.array([1.2, 0, -1.0])
    f.add(Torus(pw, (0, 1, 0), 0.7, fp(0.28, 0.47)), k=0.03)  # pulley wheel
    f.add(Tube([pw + np.array([0, -0.4, 0]), pw + np.array([0, 0.4, 0])], [fp(0.28, 0.47)] * 2), k=0.02)
    f.add(Tube([beam + np.array([1.2, 0, -0.3]), pw], [fp(0.28, 0.47)] * 2), k=0.02)
    bk = pw + np.array([0.7, 0, -6.6])
    f.add(Tube([pw + np.array([0.7, 0, 0]), bk + np.array([0, 0, 1.0])], [fp(0.28, 0.47)] * 2), k=0.02)  # rope
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - bk[0]) ** 2 + (Y - bk[1]) ** 2) - (0.85 + 0.1 * (Z - bk[2])), np.abs(Z - bk[2]) - 0.8),
               bk - 1.3, bk + 1.3), k=0.03)  # bucket
    f.add(Torus(bk + np.array([0, 0, 0.3]), (0, 0, 1), 0.92, fp(0.15, 0.3)), k=0.02)
    # ---- the skeletal ghost rising from the shaft
    sp = np.array([wc[0] - 0.3, wc[1] - 0.6, G + 1.0])
    S = spline([sp, sp + np.array([0, -0.4, 3.0]), sp + np.array([0, -1.2, 6.0]), sp + np.array([0, -1.8, 8.0])], 4)
    f.add(Tube(S, [1.4, 1.4, 1.35, 1.3, 1.25, 1.2, 1.1, 1.0, 0.9, 0.8, 0.7, 0.6, 0.5]), k=0.4)  # robe column out of the shaft
    rc = sp + np.array([0, -1.3, 6.4])
    f.add(Ellipsoid(rc, (1.5, 1.1, 1.6), rot_matrix(20, 0, 0)), k=0.3)  # ribcage
    for j in range(5):  # ribs
        z = 0.9 - 0.45 * j
        w = 1.35 - 0.06 * j
        f.add(Tube(spline([rc + np.array([-w, 0.1, z]), rc + np.array([-w * 0.7, -1.0, z - 0.2]), rc + np.array([0, -1.2, z - 0.35]),
                           rc + np.array([w * 0.7, -1.0, z - 0.2]), rc + np.array([w, 0.1, z])], 2), [fp(0.28, 0.47)] * 9), k=0.05)
    f.add(Box(rc + np.array([0, -1.25, 0.1]), (fp(0.28, 0.47), fp(0.28, 0.47), 0.9), 0.05), k=0.04)  # sternum
    for sx in (-1, 1):  # collarbones
        f.add(Tube([rc + np.array([0, -1.0, 1.35]), rc + np.array([sx * 1.4, -0.4, 1.55])], [fp(0.28, 0.47)] * 2), k=0.05)
    # ragged robe draped from the shoulders
    for j in range(11):
        a = math.radians(-160 + 320 * j / 10)
        d = np.array([math.sin(a), math.cos(a), 0])
        if abs(a) > math.radians(130):
            continue
        p = rc + d * 1.35 + np.array([0, 0.2, 1.2])
        f.add(Cone(p, p + d * 0.5 + np.array([0, 0.3, -3.2 - 0.6 * (j % 3)]), 0.6, rf(0.3)), k=0.2)
    # tattered robe cloth spilling over the well rim
    for (a, L) in ((-110, 1.6), (-70, 2.2), (-30, 1.4), (25, 1.9), (70, 2.4), (115, 1.5), (160, 2.0), (-155, 1.8)):
        r_ = math.radians(a)
        d = np.array([math.cos(r_), math.sin(r_), 0])
        p0 = np.array([sp[0], sp[1], TW + 0.9]) + d * 1.1
        Q = spline([p0, np.array([wc[0], wc[1], TW + 0.6]) + d * (RW - 1.0), np.array([wc[0], wc[1], TW + 0.35]) + d * (RW - 0.2),
                    np.array([wc[0], wc[1], TW - 0.4]) + d * (RW + 0.25), np.array([wc[0], wc[1], TW - 0.4 - L]) + d * (RW + 0.3)], 3)
        f.add(Tube(Q, np.linspace(fp(0.55, 0.6), fp(0.3, 0.5), len(Q)).tolist()), k=0.15)
    # bony arms: humerus, paired radius and ulna, a knot of wrist bones, finger bones over the rim
    for sx in (-1, 1):
        sh = rc + np.array([sx * 1.5, -0.3, 1.3])
        hd = np.array([wc[0] + sx * 2.6, wc[1] - 2.9, TW + 0.55])
        el = (sh + hd) / 2 + np.array([sx * 0.9, -0.2, 0.9])
        f.add(Tube([sh, el], [fp(0.32, 0.5), fp(0.3, 0.48)]), k=0.08)  # humerus
        f.add(Sphere(sh, 0.42), k=0.08)
        f.add(Sphere(el, 0.4), k=0.05)
        fa = _n(hd - el)
        pe = _n(np.cross(fa, (0, 0, 1)))
        if config.FDM:
            f.add(Tube([el, hd], [0.5, 0.48]), k=0.08)
        else:
            for o in (-1, 1):
                f.add(Tube([el + pe * o * 0.12, (el + hd) / 2 + pe * o * 0.24, hd + pe * o * 0.12], [0.28, 0.27, 0.28]), k=0.04)  # radius and ulna
        for o in ((0.15, 0.1, 0.05), (-0.15, 0.05, 0.1), (0.0, -0.15, -0.05), (0.1, 0.2, -0.1)):
            f.add(Sphere(hd + np.array(o), fp(0.2, 0.35)), k=0.05)  # carpals
        f.add(Ellipsoid(sh + np.array([0, 0.2, -0.5]), (0.6, 0.6, 0.9)), k=0.2)  # tattered sleeve
        for k_ in range(4):
            a = math.radians(-35 + 23 * k_)
            d = np.array([math.sin(a) * 0.6 + sx * 0.1, -math.cos(a), 0])
            F = spline([hd, hd + d * 0.7 + np.array([0, 0, 0.1]), hd + d * 1.0 + np.array([0, 0, -0.5])], 2)
            f.add(Tube(F, [fp(0.28, 0.47)] * 5), k=0.03)  # finger bones over the rim
            for t in (0.45, 0.8):
                f.add(Sphere(F[int(t * (len(F) - 1))], fp(0.3, 0.5)), k=0.02)  # knuckles
    # skull, enlarged: cracked cranium, a jaw hanging dislocated, headband, wild white hair
    sk = 1.2
    hc = rc + np.array([0, -0.95, 2.9])
    f.add(Tube([rc + np.array([0, -0.4, 1.4]), hc + np.array([0, 0.3, -0.9])], [fp(0.38, 0.5)] * 2), k=0.1)  # neck vertebrae
    for t in (0.3, 0.65):
        f.add(Sphere(rc + np.array([0, -0.4, 1.4]) + (hc + np.array([0, 0.3, -0.9]) - rc - np.array([0, -0.4, 1.4])) * t, 0.45), k=0.06)
    f.add(Ellipsoid(hc, (1.05 * sk, 1.2 * sk, 1.15 * sk)), k=0.2)
    f.add(Ellipsoid(hc + np.array([0, -0.6, -0.7]) * sk, (0.85, 0.6, 0.45)), k=0.2)  # upper jaw / cheekbones
    jw = hc + np.array([0.25, -0.75, -1.45]) * sk
    f.add(Ellipsoid(jw, (0.72, 0.58, 0.3), rot_matrix(25, 14, 10)), k=0.08)  # jaw hanging open, knocked askew
    f.add(Tube([hc + np.array([0.8, -0.3, -0.7]) * sk, jw + np.array([0.6, 0.15, 0.1])], [fp(0.22, 0.48)] * 2), k=0.05)  # one hinge still holding
    for sx in (-1, 1):
        f.sub(Sphere(hc + np.array([sx * 0.45, -1.05, 0.0]) * sk, 0.4 * sk), k=0.06)  # deep sockets
    f.sub(Cone(hc + np.array([0, -1.2, -0.25]) * sk, hc + np.array([0, -1.1, -0.65]) * sk, fp(0.2, 0.24), 0.14), k=0.03)  # nasal hole
    for j in range(6):  # upper teeth
        x = -0.45 + 0.18 * j
        f.add(Box(hc + np.array([x, -1.15, -0.95]) * sk, (fp(0.1, 0.15), fp(0.13, 0.17), 0.18), 0.03), k=0.01)
    for j in range(5):  # lower teeth in the hanging jaw
        f.add(Box(jw + np.array([-0.36 + 0.18 * j, -0.38, 0.22]), (fp(0.1, 0.15), fp(0.12, 0.16), 0.15), 0.03, rot_matrix(25, 14, 10)), k=0.01)
    for (o, e) in (((0.3, -0.5, 1.05), (0.75, 0.2, 1.2)), ((0.75, 0.2, 1.2), (1.05, 0.6, 0.6)), ((-0.6, -0.2, 1.15), (-0.2, 0.4, 1.35))):
        if not config.FDM:
            f.sub(Tube([hc + np.array(o) * sk, hc + np.array(e) * sk], [0.07] * 2), k=0.02)  # cracks
    f.add(Func(lambda X, Y, Z: np.maximum(np.maximum(np.abs(Y - (hc[1] - 1.2)) - fp(0.3, 0.47), np.abs(X - hc[0]) + 0.8 * (Z - (hc[2] + 0.6)) - 0.55), (hc[2] + 0.35) - Z),
               hc - 1.8, hc + 1.8), k=0.06)  # hitai-kakushi
    rng = np.random.default_rng(seed)
    for j in range(13):  # long white hair falling and tangling round the shoulders and over the rim, the rest streaming back
        a = math.radians(-130 + 260 * j / 12)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = hc + d * 1.0 * sk + np.array([0, 0.1, 0.6])
        w = lambda: np.array([rng.normal(0, 0.25), rng.normal(0, 0.25), 0])
        if abs(a) < math.radians(60):  # behind: streaming back and down
            L = 2.6 + 0.8 * ((j * 5) % 4) / 3
            Q = spline([p, p + d * 0.6 + np.array([0, 0.9, 0.0]) + w(), p + d * 1.0 + np.array([0, L, -1.6]) + w(), p + d * 1.2 + np.array([0.3 * ((-1) ** j), L + 0.5, -3.2]) + w()], 3)
        else:  # sides: falling past the shoulders and spilling onto the rim
            q = np.array([wc[0], wc[1], TW + 0.55]) + np.array([math.sin(a), math.cos(a) * 0.4 - 0.6, 0]) * (RW - 0.65)
            Q = spline([p, p + d * 0.7 + np.array([0, 0, -1.2]) + w(), (p + q) / 2 + d * 0.9 + np.array([0, 0, -0.3]) + w(), q + w() * 0.5,
                        q + np.array([math.sin(a), 0, 0]) * 0.9 + np.array([0, 0, -1.0])], 3)
        f.add(Tube(Q, np.linspace(fp(0.42, 0.52), fp(0.32, 0.5), len(Q)).tolist()), k=0.12)
    HEAD_TOP = float(beam[2] + 2.0 - H)
    # ---- weeds round the well
    for j in range(9):
        a = j * 2 * math.pi / 9 + 0.4
        b = np.array([wc[0] + (RW + 0.8) * math.cos(a), wc[1] + (RW + 0.8) * math.sin(a), G - 0.2])
        if math.hypot(b[0], b[1]) > R_top - 0.8:
            continue
        f.add(Cone(b, b + np.array([0.4 * math.cos(a), 0.4 * math.sin(a), 1.8 + 0.5 * (j % 3)]), fp(0.38, 0.5), rf(0.25)), k=0.06)
    # ---- moss on the curb stones
    rngm = np.random.default_rng(seed + 7)
    for j in range(14):
        a = rngm.uniform(0, 2 * math.pi)
        z = rngm.choice([TW + 0.25, G + 0.6, G + 1.8, G + 3.0])
        rr = RW - 0.6 if z > TW else RW
        p = np.array([wc[0] + rr * math.cos(a), wc[1] + rr * math.sin(a), z])
        f.add(Displace(Ellipsoid(p, (0.75, 0.75, 0.35), rot_matrix(0, 0 if z > TW else 90, math.degrees(a))), lambda X, Y, Z: 0.08 * nz(X * 6, Y * 6, Z * 6), 0.1), k=0.15)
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
    """Top of the well frame above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kyokotsu.py",
#  "items": [
#   {"id": "detail:kyokotsu", "name": "Kyokotsu", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/kyokotsu.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["ruins", "urban"],
#     "features": ["burial robe", "old well", "skeleton", "wild white hair"],
#     "origin": ["japanese"],
#     "pose": ["hauling itself out of a well, hands on the rim"],
#     "race": ["kyokotsu"],
#     "role": ["skeletal ghost"]}}
#  ]}
# ///

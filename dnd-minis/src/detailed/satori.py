"""Satori, Medium, 25 mm base: the mind-reading mountain ape of Japanese folklore, a shaggy, man-sized ape-like yokai
of the deep mountains of Hida and Mino that reads the thoughts of woodcutters and speaks them aloud before they can,
mocking their fear, until a log splits by chance and a flying chip strikes it and it flees, unnerved by what it
could not foresee. It squats by a woodcutter's campfire on a mountain slope, leaning forward with a knowing grin,
one long finger tapping its temple, a hatchet and a split log by the fire.

Built directly as one signed-distance field in the 25 mm frame: a squatting ape-like body with shaggy fur clumps, long
arms (one tapping its temple, one resting a knuckle on the ground), bent legs with long feet; a head with a heavy
brow, large wise eyes, a flat nose, a wide knowing grin and long hair falling from the crown; a campfire of logs with
flames, a chopping stump with a hatchet, split logs and flying chips, mountain rocks.

Base (rocky): a mountain slope.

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

META = {"name": "Satori", "diam": 25.0, "size": "M", "height": 14.0, "color": (110, 95, 80)}
TAGS = {"category": "monster", "race": "satori", "creature_type": "fey", "role": "mind reader",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["shaggy ape", "knowing grin", "reads thoughts"],
        "pose": "squatting by a campfire, tapping its temple"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=7171):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 16.0), config.vox(0.07))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- mountain rocks behind
    for (x, y, sx_, sy_, sz_) in ((-5.5, 6.0, 3.2, 2.4, 2.6), (4.5, 7.0, 3.0, 2.2, 2.0)):
        f.add(Displace(Ellipsoid(np.array([x, y, G]), (sx_, sy_, sz_)), lambda X, Y, Z: 0.3 * nz(X * 1.2, Y * 1.2, Z * 1.2), 0.35), k=0.3)
    # ---- campfire
    fc = np.array([3.5, -5.5, G])
    for j in range(5):
        a = j * 2 * math.pi / 5
        b = fc + np.array([1.6 * math.cos(a), 1.6 * math.sin(a), 0.3])
        f.add(Tube([b, fc + np.array([0.3 * math.cos(a), 0.3 * math.sin(a), 1.6])], [fp(0.42, 0.5), fp(0.36, 0.48)]), k=0.08)
    for j in range(6):  # teardrop flames, fat at the base, wavering to points
        a = j * 2 * math.pi / 6 + 0.6
        b = fc + np.array([0.5 * math.cos(a), 0.5 * math.sin(a), 0.7])
        hgt = 2.2 + 0.6 * ((j * 5) % 3) / 2
        wv = 0.3 * math.sin(j * 2.1)
        FQ = spline([b, b + np.array([wv, 0.1, hgt * 0.35]), b + np.array([-0.6 * wv - 0.15 * math.cos(a), -0.15 * math.sin(a), hgt * 0.7]), b + np.array([wv - 0.3 * math.cos(a), -0.3 * math.sin(a), hgt])], 3)
        f.add(Tube(FQ, np.linspace(0.8, fp(0.28, 0.47), len(FQ)).tolist()), k=0.35)
    for (o, z) in (((0.4, -0.2), 4.0), ((-0.5, 0.4), 4.6), ((0.1, 0.6), 5.2)):  # sparks flying up on ember trails
        sp_ = fc + np.array([o[0], o[1], z])
        f.add(Tube([fc + np.array([o[0] * 0.3, o[1] * 0.3, 2.6]), sp_ - np.array([0, 0, 0.2])], [fp(0.27, 0.47), fp(0.27, 0.47)]), k=0.15)
        f.add(Sphere(sp_, fp(0.32, 0.5)), k=0.05)
    for j in range(8):  # ring stones
        a = j * 2 * math.pi / 8
        f.add(Ellipsoid(fc + np.array([2.3 * math.cos(a), 2.3 * math.sin(a), 0.2]), (0.6, 0.5, fp(0.4, 0.5))), k=0.1)
    # ---- chopping stump, hatchet, split logs and flying chips
    st = np.array([-5.5, -4.0, G])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - st[0]) ** 2 + (Y - st[1]) ** 2) - 1.5, np.maximum(Z - (st[2] + 1.8), (st[2] - 0.5) - Z)),
               st - np.array([1.7, 1.7, 0.6]), st + np.array([1.7, 1.7, 1.9])), k=0.05)
    f.add(Tube([st + np.array([0.3, 0.2, 1.8]), st + np.array([1.6, -1.0, 3.2])], [fp(0.3, 0.48)] * 2), k=0.03)  # hatchet haft
    f.add(Box(st + np.array([0.15, 0.35, 1.9]), (fp(0.27, 0.47), 0.7, 0.45), 0.05, rot_matrix(0, 0, 40)), k=0.03)  # blade bitten into the stump
    for (dx, dy, a) in ((-0.6, -2.4, 20), (1.6, -2.0, -40)):  # split log halves
        f.add(Func(lambda X, Y, Z, dx=dx, dy=dy, a=a: (lambda u, v, w: np.maximum(np.maximum(np.sqrt(v ** 2 + w ** 2) - 0.75, -w), np.abs(u) - 1.3))(
            (X - st[0] - dx) * math.cos(math.radians(a)) + (Y - st[1] - dy) * math.sin(math.radians(a)),
            -(X - st[0] - dx) * math.sin(math.radians(a)) + (Y - st[1] - dy) * math.cos(math.radians(a)),
            Z - (st[2] - 0.05)), st + np.array([dx - 2, dy - 2, -0.6]), st + np.array([dx + 2, dy + 2, 1.0])), k=0.05)
    # the story beat: a chip flying off the split log toward the satori, trailing embers
    chip = np.array([-3.0, -2.0, G + 6.2])
    CT = spline([st + np.array([0.6, 0.4, 1.9]), st + np.array([1.4, 1.0, 4.2]), chip + np.array([-0.6, -0.4, 0.2]), chip], 3)
    f.add(Tube(CT, np.linspace(fp(0.28, 0.5), fp(0.27, 0.47), len(CT)).tolist()), k=0.08)  # ember trail holding it in the air
    f.add(Box(chip, (0.55, fp(0.3, 0.47), 0.35), 0.08, rot_matrix(25, 35, 40)), k=0.05)  # the wood chip
    # ---- the satori, squatting, in a continuous coarse coat
    c = np.array([-0.5, 0.5])
    bc = np.array([c[0], c[1], G + 4.2])
    f.add(Displace(Ellipsoid(bc, (2.0, 1.7, 2.3), rot_matrix(20, 0, 0)), lambda X, Y, Z: 0.18 * nz(X * 2.5, Y * 2.5, Z * 2.5), 0.22), k=0.6)
    for row, el in enumerate((55, 25, -5, -35)):  # layered strokes of coarse fur
        nl = 14
        for j in range(nl):
            a = (j + 0.5 * (row % 2)) * 2 * math.pi / nl
            ce, se = math.cos(math.radians(el)), math.sin(math.radians(el))
            dr = np.array([ce * math.cos(a), ce * math.sin(a), se])
            p0 = bc + dr * np.array([2.0, 1.7, 2.3]) * 0.9
            outw = np.array([math.cos(a), math.sin(a), 0])
            L = 1.2 + 0.35 * ((j * 7 + row * 3) % 4) / 3
            f.add(Tube(spline([p0, p0 + outw * 0.3 + np.array([0, 0, -L * 0.55]), p0 + outw * 0.4 + np.array([0.1 * math.sin(j), 0.1, -L])], 2),
                       np.linspace(fp(0.38, 0.52), fp(0.28, 0.47), 5).tolist()), k=0.15)
    for sx in (-1, 1):  # bent legs, long feet
        hp = bc + np.array([sx * 1.1, 0.4, -1.6])
        kn = hp + np.array([sx * 0.9, -1.9, 0.8])
        ft = np.array([hp[0] + sx * 0.6, hp[1] - 1.1, G + 0.35])
        f.add(Tube([hp, kn, ft + np.array([0, 0, 0.4])], [1.0, 0.7, fp(0.5, 0.55)]), k=0.3)
        f.add(Ellipsoid(ft + np.array([0, -0.6, 0]), (0.6, 1.3, fp(0.35, 0.47))), k=0.15)
    # long arms: the right bent sharply at the elbow, a finger on its temple; the left rests a knuckle on the ground
    hc = bc + np.array([0, -1.2, 3.0])
    sh_r = bc + np.array([-1.7, -0.4, 1.5])
    el_r = sh_r + np.array([-1.7, -0.7, -1.3])
    hd_r = hc + np.array([-1.85, -0.65, 0.15])
    f.add(Tube([sh_r, el_r], [0.75, 0.55]), k=0.3)
    f.add(Tube([el_r, hd_r], [0.55, fp(0.42, 0.5)]), k=0.2)
    f.add(Sphere(el_r, 0.6), k=0.1)  # knobbly elbow
    f.add(Sphere(hd_r, 0.45), k=0.1)
    tip = hc + np.array([-1.2, -0.45, 0.45])
    f.add(Tube([hd_r, tip], [fp(0.28, 0.47), fp(0.27, 0.46)]), k=0.05)  # finger touching the temple
    for k_ in range(3):
        f.add(Tube([hd_r, hd_r + np.array([0.15, -0.35, -0.3 - 0.15 * k_])], [fp(0.27, 0.46)] * 2), k=0.05)  # curled fingers
    sh_l = bc + np.array([1.7, -0.4, 1.5])
    el_l = sh_l + np.array([1.0, -0.8, -2.0])
    hd_l = np.array([sh_l[0] + 1.3, sh_l[1] - 1.8, G + 0.5])
    f.add(Tube([sh_l, el_l, hd_l], [0.75, 0.55, 0.5]), k=0.3)
    f.add(Sphere(hd_l, 0.55), k=0.1)
    # ---- the head: heavy brow, wise eyes, flat nose, knowing grin, a shaggy mane over the shoulders
    f.add(Tube([bc + np.array([0, -0.5, 1.8]), hc + np.array([0, 0.4, -0.7])], [0.9, 0.8]), k=0.4)
    f.add(Ellipsoid(hc, (1.3, 1.25, 1.35)), k=0.3)
    f.add(Ellipsoid(hc + np.array([0, -1.0, 0.5]), (1.15, 0.45, fp(0.3, 0.4))), k=0.15)  # heavy brow
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.45, -1.05, 0.15])
        f.add(Sphere(e, 0.3), k=0.03)  # large wise eyes
        f.sub(Sphere(e + np.array([0, -0.22, 0]), fp(0.15, 0.17)), k=0.02)
        f.add(Ellipsoid(hc + np.array([sx * 1.3, 0.0, 0.1]), (fp(0.25, 0.4), 0.4, 0.5)), k=0.1)  # ears
    f.add(Ellipsoid(hc + np.array([0, -1.25, -0.25]), (0.35, 0.2, 0.25)), k=0.08)  # flat nose
    f.add(Ellipsoid(hc + np.array([0, -0.95, -0.7]), (0.85, 0.5, 0.45)), k=0.2)  # muzzle
    gr = [hc + np.array([0.7 * math.sin(t), -1.4 + 0.25 * (1 - math.cos(t)), -0.72 + 0.25 * abs(math.sin(t))]) for t in np.linspace(-1.2, 1.2, 7)]
    f.sub(Tube(gr, [fp(0.12, 0.15)] * 7), k=0.02)  # knowing grin
    rngh = np.random.default_rng(seed + 3)
    for j in range(20):  # shaggy mane flowing over the shoulders and down the back
        a = math.radians(-125 + 250 * j / 19)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = hc + d * 0.95 + np.array([0, 0.1, 0.85 - 0.25 * abs(math.sin(a))])
        side_fall = abs(math.sin(a)) > 0.6
        L = 3.0 + 0.8 * rngh.uniform()
        drop = np.array([d[0] * (1.6 if side_fall else 0.8), 0.6 + (0.0 if side_fall else 0.7), -L])
        Q = spline([p, p + d * 0.5 + np.array([0, 0.2, -0.3]) + rngh.normal(0, 0.12, 3), p + drop * 0.55 + rngh.normal(0, 0.18, 3), p + drop + rngh.normal(0, 0.2, 3)], 3)
        f.add(Tube(Q, np.linspace(fp(0.45, 0.55), fp(0.3, 0.47), len(Q)).tolist()), k=0.15)
    HEAD_TOP = float(hc[2] + 2.2 - H)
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
    """Top of its head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/satori.py",
#  "items": [
#   {"id": "detail:satori", "name": "Satori", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 14.0, "preview": "dnd-minis/previews/detail/satori.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest", "mountain"],
#     "features": ["knowing grin", "reads thoughts", "shaggy ape"],
#     "origin": ["japanese"],
#     "pose": ["squatting by a campfire, tapping its temple"],
#     "race": ["satori"],
#     "role": ["mind reader"]}}
#  ]}
# ///

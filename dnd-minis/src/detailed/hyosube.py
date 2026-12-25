"""Hyosube, Small, 25 mm base: the hairy river imp of Kyushu folklore, a kappa-kin that crosses the mountains in
autumn calling "hyo-hyo", covered in shaggy fur, bald-headed with a grinning, wrinkled face, that sneaks into eggplant
fields at night to gorge on the crop and bathes in the farmers' bathtubs; whoever sees it laugh catches a fever. It
crouches in an eggplant patch, a half-eaten eggplant in one long-fingered hand and another grabbed in the other,
laughing with its mouth wide open.

Built directly as one signed-distance field in the 25 mm frame: a small, crouching, pot-bellied body covered in
shaggy fur clumps, long gangly arms with knobbly elbows and long fingers, short bowed legs with big flat feet; a
bald, round head with a wrinkled brow, droopy ears, beady eyes, a big nose and a huge laughing mouth with teeth;
eggplant plants with leaves and hanging aubergines on bamboo stakes; a wooden bathtub (goemonburo) behind.

Base (earth): a farm field.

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

META = {"name": "Hyosube", "diam": 25.0, "size": "S", "height": 11.0, "color": (110, 85, 60)}
TAGS = {"category": "monster", "race": "hyosube", "creature_type": "fey", "role": "river imp",
        "weapons": [], "gear": ["eggplants"], "armor": "none",
        "features": ["shaggy fur", "bald head", "laughing mouth", "long arms"],
        "pose": "crouched in an eggplant patch, eating, laughing"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _eggplant(f, top, d, L, rf):
    """A hanging aubergine from `top` along d, with a calyx cap."""
    d = _n(d)
    fp = config.fdm_pick
    f.add(Tube(spline([top, top + d * L * 0.4, top + d * L], 2), [fp(0.45, 0.5), 0.6, 0.7, 0.65, fp(0.4, 0.5)]), k=0.2)
    for j in range(4):
        a = j * math.pi / 2
        s = _n(np.cross(d, np.array([math.cos(a), math.sin(a), 0.3])))
        f.add(Cone(top, top + d * 0.5 + s * 0.55, fp(0.3, 0.47), rf(0.2)), k=0.04)  # calyx


def build(seed=6363):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 15.0), config.vox(config.fdm_pick(0.065, 0.07)))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- field rows and eggplant plants on stakes
    for y in (-6.5, 5.0):  # tilled furrow ridges with rounded ends and raked soil
        xe = math.sqrt(max((R_top - 1.6) ** 2 - y * y, 1.0))
        f.add(Displace(Tube([np.array([-xe, y, G - 0.1]), np.array([xe, y, G - 0.1])], [1.2, 1.2]), lambda X, Y, Z: 0.12 * nz(X * 2.5, Y * 2.5, Z * 2.5) + 0.07 * np.sin(X * 4.0) * np.cos(Y * 3.0), 0.2), k=0.2)
    plants = ((-6.0, 5.0), (-2.2, 5.4), (7.2, -5.8), (-7.2, -5.6))  # thinned, kept clear of the figure
    for (x, y) in plants:
        b = np.array([x, y, G + 0.4])
        f.add(Tube([b, b + np.array([0, 0, 5.5])], [fp(0.32, 0.48), fp(0.3, 0.47)]), k=0.04)  # bamboo stake
        f.add(Tube([b + np.array([0.3, 0, 0]), b + np.array([0.5, 0.2, 4.5])], [fp(0.4, 0.5), fp(0.3, 0.47)]), k=0.1)  # stem
        for j in range(4):  # leaves
            a = j * 2 * math.pi / 4 + 0.5
            p = b + np.array([0.4, 0.1, 2.0 + 0.7 * j])
            d = np.array([math.cos(a), math.sin(a), 0.3])
            f.add(Ellipsoid(p + d * 0.9, (0.9, fp(0.5, 0.6), fp(0.4, 0.5)), rot_matrix(0, 0, math.degrees(a))), k=0.08)
        _eggplant(f, b + np.array([0.6, -0.2, 3.2]), np.array([0.2, -0.3, -1.0]), 1.8, rf)
    # ---- the goemonburo behind: a staved tub on a stone firebox, logs burning in the fire-hole, steam rising
    bt = np.array([7.0, 2.0, G])
    f.add(Box(bt + np.array([0, 0, 0.6]), (2.5, 2.5, 0.95), 0.25), k=0.05)  # stone firebox
    f.sub(Func(lambda X, Y, Z: np.maximum(np.maximum(np.sqrt((X - bt[0]) ** 2 + np.maximum(Z - bt[2] - 0.3, 0) ** 2) - 1.0, (bt[2] - 0.3) - Z), np.abs(Y - (bt[1] - 2.2)) - 0.9),
               bt + np.array([-1.3, -3.4, -0.5]), bt + np.array([1.3, -1.0, 1.5])), k=0.05)  # arched fire-hole
    for (o, yaw) in ((-0.3, 20), (0.35, -25)):
        f.add(Tube([bt + np.array([o - 0.6 * math.cos(math.radians(yaw)), -2.2 - 0.6 * math.sin(math.radians(yaw)), 0.0]),
                    bt + np.array([o + 0.6 * math.cos(math.radians(yaw)), -2.2 + 0.6 * math.sin(math.radians(yaw)), 0.0])], [fp(0.28, 0.47)] * 2), k=0.06)  # logs
    for (dx, h) in ((-0.3, 0.9), (0.2, 1.1), (0.0, 0.7)):
        f.add(Cone(bt + np.array([dx, -2.2, 0.15]), bt + np.array([dx * 1.3, -2.2, 0.15 + h]), fp(0.3, 0.47), rf(0.15)), k=0.12)  # flames
    TB = G + 1.55

    def tub(X, Y, Z):
        r = np.sqrt((X - bt[0]) ** 2 + (Y - bt[1]) ** 2)
        outer = np.maximum(r - 2.2, np.maximum(Z - (TB + 2.7), (TB - 0.1) - Z))
        inner = np.maximum(r - 1.3, (TB + 0.9) - Z)
        return np.maximum(outer, -inner)

    f.add(Func(tub, np.array([bt[0], bt[1], TB]) - np.array([2.6, 2.6, 0.3]), np.array([bt[0], bt[1], TB]) + np.array([2.6, 2.6, 2.9])), k=0.05)
    nst = fp(16, 10)
    for j in range(nst):  # stave ridges
        a = j * 2 * math.pi / nst
        dr = np.array([math.cos(a), math.sin(a), 0])
        f.add(Tube([np.array([bt[0], bt[1], TB]) + dr * 2.17, np.array([bt[0], bt[1], TB + 2.65]) + dr * 2.17], [fp(0.22, 0.36)] * 2), k=0.05)
    for z in (0.6, 2.2):
        f.add(Torus(np.array([bt[0], bt[1], TB + z]), (0, 0, 1), 2.3, fp(0.25, 0.47)), k=0.02)  # hoops
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - bt[0]) ** 2 + (Y - bt[1]) ** 2) - 1.35, np.maximum(Z - (TB + 2.2), (TB + 0.8) - Z)),
               np.array([bt[0] - 1.5, bt[1] - 1.5, TB + 1.8]), np.array([bt[0] + 1.5, bt[1] + 1.5, TB + 2.6])), k=0.05)  # hot water
    for (ph, hgt) in ((0.0, 3.6), (2.1, 3.0), (4.2, 3.3)):  # wisps of steam
        SQ = [np.array([bt[0] + 0.7 * math.cos(ph + t * 3.0) * (1 - 0.4 * t), bt[1] + 0.7 * math.sin(ph + t * 3.0) * (1 - 0.4 * t), TB + 2.2 + 0.6 * hgt * t]) for t in np.linspace(0, 1, 10)]
        f.add(Tube(SQ, np.linspace(0.6, fp(0.32, 0.5), 10).tolist()), k=0.3)
    # ---- the hyosube, crouching, enlarged, in a continuous shaggy coat
    c = np.array([-0.8, -0.8])
    bc = np.array([c[0], c[1], G + 3.4])
    BRX, BRY, BRZ = 2.3, 2.05, 2.4
    f.add(Displace(Ellipsoid(bc, (BRX, BRY, BRZ)), lambda X, Y, Z: 0.2 * nz(X * 2.5, Y * 2.5, Z * 2.5), 0.25), k=0.6)  # pot-bellied furry body
    for row, el in enumerate((60, 30, 0, -25)):  # layered rows of long hair hanging down over each other
        nl = 15
        for j in range(nl):
            a = (j + 0.5 * (row % 2)) * 2 * math.pi / nl
            ce, se = math.cos(math.radians(el)), math.sin(math.radians(el))
            dr = np.array([ce * math.cos(a), ce * math.sin(a), se])
            p0 = bc + dr * np.array([BRX, BRY, BRZ]) * 0.9
            outw = np.array([math.cos(a), math.sin(a), 0])
            L = 1.3 + 0.35 * ((j * 7 + row * 3) % 4) / 3
            p1 = p0 + outw * 0.35 + np.array([0, 0, -L * 0.55])
            p2 = p0 + outw * 0.45 + np.array([0.1 * math.sin(j), 0.1 * math.cos(j), -L])
            f.add(Tube(spline([p0, p1, p2], 2), np.linspace(fp(0.38, 0.52), fp(0.28, 0.47), 5).tolist()), k=0.15)
    for sx in (-1, 1):  # short bowed legs, big flat feet
        hp = bc + np.array([sx * 1.1, 0.2, -1.6])
        kn = hp + np.array([sx * 1.0, -0.8, -0.2])
        ft = np.array([hp[0] + sx * 0.8, hp[1] - 0.6, G + 0.35])
        f.add(Tube([hp, kn, ft + np.array([0, 0, 0.3])], [0.75, 0.55, 0.45]), k=0.25)
        f.add(Ellipsoid(ft + np.array([0, -0.5, 0]), (0.65, 1.1, 0.35)), k=0.15)
        for k_ in range(3):
            f.add(Sphere(ft + np.array([(k_ - 1) * 0.35, -1.45, 0]), fp(0.3, 0.47)), k=0.05)  # toes
    # long gangly arms: one to the mouth with a half-eaten eggplant, one grabbing another
    hands = []
    for sx in (-1, 1):
        sh = bc + np.array([sx * 1.95, -0.2, 1.4])
        if sx < 0:
            el = sh + np.array([-1.8, -0.6, -1.2])
            hd = el + np.array([1.2, -1.6, 1.8])
        else:
            el = sh + np.array([1.6, -1.0, -0.2])
            hd = el + np.array([0.6, -1.6, -1.6])
        f.add(Tube([sh, el, hd], [0.55, fp(0.4, 0.5), fp(0.36, 0.48)]), k=0.2)
        f.add(Sphere(el, 0.45), k=0.1)  # knobbly elbow
        f.add(Sphere(hd, 0.45), k=0.1)
        for k_ in range(4):
            d = _n(np.array([sx * 0.3 * (k_ - 1.5), -1.0, 0.3 if sx < 0 else -0.6]))
            f.add(Tube([hd, hd + d * 0.9], [fp(0.27, 0.47)] * 2), k=0.03)  # long fingers
        hands.append(hd)
    _eggplant(f, hands[0] + np.array([0.3, -0.3, 0.3]), np.array([0.4, -0.2, 1.0]), 1.4, rf)  # half-eaten, held up
    _eggplant(f, hands[1] + np.array([0.1, -0.4, -0.2]), np.array([0.2, -0.4, -1.0]), 1.8, rf)  # grabbed one
    # ---- bald round head, enlarged, roaring with laughter
    hc = bc + np.array([0, -0.6, 3.5])
    HR = 1.75
    f.add(Sphere(hc, HR), k=0.4)
    for z in (0.65, 0.95):  # wrinkled brow
        f.add(Tube([hc + np.array([-1.0, -1.38, z]), hc + np.array([0, -1.6, z + 0.05]), hc + np.array([1.0, -1.38, z])], [fp(0.15, 0.4)] * 3), k=0.05)
    for sx in (-1, 1):
        f.add(Ellipsoid(hc + np.array([sx * 1.75, 0, -0.2]), (fp(0.38, 0.47), 0.6, 0.85), rot_matrix(0, sx * 25, 0)), k=0.1)  # droopy ears
        e = hc + np.array([sx * 0.58, -1.55, 0.25])
        EQ = [e + np.array([sx * 0.3 * math.cos(t), -0.02, 0.12 * math.sin(t)]) for t in np.linspace(0.2, math.pi - 0.2, 6)]
        f.add(Tube(EQ, [fp(0.12, 0.38)] * len(EQ)), k=0.03)  # eyes squeezed shut into laughing crescents
        for k_ in range(3):  # crow's feet
            f.add(Tube([e + np.array([sx * 0.35, 0.05, 0.0]), e + np.array([sx * 0.8, 0.35, 0.25 * (k_ - 1)])], [fp(0.11, 0.36), fp(0.1, 0.34)]), k=0.04)
        f.add(Sphere(hc + np.array([sx * 0.85, -1.3, -0.45]), 0.42), k=0.12)  # bunched cheeks
        f.add(Tube(spline([hc + np.array([sx * 0.45, -1.7, -0.25]), hc + np.array([sx * 0.95, -1.45, -0.85]), hc + np.array([sx * 0.95, -1.25, -1.45])], 2), [fp(0.14, 0.4)] * 5), k=0.06)  # laugh lines
    f.add(Sphere(hc + np.array([0, -1.85, -0.05]), 0.5), k=0.1)  # big nose
    mo = hc + np.array([0, -1.45, -1.05])
    f.sub(Ellipsoid(mo, (1.15, 0.6, 0.55)), k=0.06)  # huge, wide laughing mouth
    for j in range(7):
        x = -0.75 + 0.25 * j
        f.add(Box(mo + np.array([x, -0.32, 0.38]), (fp(0.1, 0.15), fp(0.13, 0.16), 0.15), 0.03), k=0.01)  # teeth
    f.add(Ellipsoid(mo + np.array([0, -0.05, -0.3]), (0.6, 0.35, 0.15)), k=0.05)  # tongue
    HEAD_TOP = float(hc[2] + HR - H)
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
    base, _ = textured_base(META["diam"], "earth", seed=seed)
    return base + m


def measure_height(m):
    """Top of its bald head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hyosube.py",
#  "items": [
#   {"id": "detail:hyosube", "name": "Hyosube", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 11.0, "preview": "dnd-minis/previews/detail/hyosube.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["grassland", "water"],
#     "features": ["bald head", "laughing mouth", "long arms", "shaggy fur"],
#     "gear": ["eggplants"],
#     "origin": ["japanese"],
#     "pose": ["crouched in an eggplant patch, eating, laughing"],
#     "race": ["hyosube"],
#     "role": ["river imp"]}}
#  ]}
# ///

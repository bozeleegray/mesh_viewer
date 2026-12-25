"""Hone-onna, Medium, 25 mm base: the bone woman of Japanese folklore (the Botan Doro peony-lantern tale), the ghost
of a woman who died young and returns each night to her lover, who sees a beautiful woman; anyone else sees only a
skeleton in a fine kimono. She walks through a graveyard on high geta, carrying a peony-patterned paper lantern on a
pole, her skull face peering out from under elaborate hair ornaments, a skeletal hand holding her sleeve, her
kimono trailing.

Built directly as one signed-distance field in the 25 mm frame: a slender figure in a long kimono with a wide obi
and a bow, flowing sleeves and a trailing hem, walking on high geta; skeletal forearms and finger bones; a skull
with deep sockets, a nasal hole, cheekbones and grinning teeth, under an elaborate shimada hairstyle with combs and
kanzashi pins; a pole with a hanging round lantern patterned with peonies; a stone grave marker, a sotoba plank and
a stone lantern.

Base (rocky): a graveyard path.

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

META = {"name": "Hone-onna", "diam": 25.0, "size": "M", "height": 18.0, "color": (200, 190, 175)}
TAGS = {"category": "monster", "race": "hone_onna", "creature_type": "undead", "role": "ghost",
        "weapons": [], "gear": ["peony lantern"], "armor": "none",
        "features": ["skeleton", "fine kimono", "hair ornaments", "peony lantern"],
        "pose": "walking through a graveyard carrying a lantern on a pole"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=5757):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 19.0), config.vox(0.07))
    G = H + 0.2
    # ---- graveyard: a grave marker, sotoba planks, a stone lantern
    gm = np.array([-6.0, 5.0, G])
    f.add(Box(gm + np.array([0, 0, 0.5]), (1.6, 1.3, 0.55), 0.1), k=0.05)  # plinth
    f.add(Box(gm + np.array([0, 0, 3.4]), (0.9, 0.7, 2.4), 0.15), k=0.05)  # pillar
    f.add(Cone(gm + np.array([0, 0, 5.8]), gm + np.array([0, 0, 6.4]), 0.9, 0.5), k=0.05)
    for j, (x, y, h) in enumerate(((fp(-3.0, -3.4), 7.2, 6.0), (fp(-2.0, -2.1), 7.6, 5.2), (fp(-1.0, -0.8), 7.8, 5.6))):
        f.add(Box(np.array([x, y, G + h / 2 - 0.6]), (fp(0.35, 0.47), fp(0.28, 0.47), h / 2 + 0.6), 0.05, rot_matrix(0, 4 * (j - 1), 0)), k=0.02)  # sotoba
        f.add(Cone(np.array([x, y, G + h]), np.array([x, y, G + h + 0.5]), fp(0.35, 0.55), fp(0.15, 0.47)), k=0.02)
    sl = np.array([6.5, 5.5, G])  # a stone toro: base, pole, platform, firebox with windows, flared roof, jewel finial
    f.add(Box(sl + np.array([0, 0, 0.35]), (1.2, 1.2, 0.4), 0.15), k=0.05)  # kiso
    f.add(Tube([sl + np.array([0, 0, 0.7]), sl + np.array([0, 0, 2.7])], [0.55, 0.5]), k=0.08)  # sao
    for z in ((1.0, 2.4) if not config.FDM else ()):
        f.add(Torus(sl + np.array([0, 0, z]), (0, 0, 1), 0.55, 0.12), k=0.04)  # rings
    f.add(Box(sl + np.array([0, 0, 2.95]), (0.95, 0.95, fp(0.3, 0.47)), 0.1), k=0.05)  # chudai
    f.add(Box(sl + np.array([0, 0, 3.8]), (0.75, 0.75, 0.6), 0.08), k=0.05)  # hibukuro
    for d in (((0, -1), (0, 1), (-1, 0), (1, 0)) if not config.FDM else ()):
        f.sub(Box(sl + np.array([d[0] * fp(0.7, 0.8), d[1] * fp(0.7, 0.8), 3.85]), (0.35 if d[0] == 0 else 0.2, 0.2 if d[0] == 0 else 0.35, 0.33), 0.05), k=0.02)  # fire windows
    ez = fp(0.45, 0.95)

    def kasa(X, Y, Z):
        m = np.maximum(np.abs(X - sl[0]), np.abs(Y - sl[1]))
        corner = np.clip((np.minimum(np.abs(X - sl[0]), np.abs(Y - sl[1])) - 0.7) / 0.9, 0, 1)
        z0 = sl[2] + 4.35 + 0.3 * corner  # eaves turned up at the corners
        hw = 1.6 + 0.2 * corner - 0.95 * np.clip((Z - z0 - ez) / 0.7, 0, 1)
        return np.maximum(m - hw, np.maximum(Z - (sl[2] + 5.45), z0 - Z)) * 0.8

    f.add(Func(kasa, sl + np.array([-2.2, -2.2, 3.9]), sl + np.array([2.2, 2.2, 5.6])), k=0.05)  # kasa
    f.add(Sphere(sl + np.array([0, 0, 5.8]), fp(0.42, 0.52)), k=0.1)  # hoju
    f.add(Cone(sl + np.array([0, 0, 6.05]), sl + np.array([0, 0, 6.6]), fp(0.3, 0.47), rf(0.15)), k=0.06)
    # ---- the bone woman: kimono walking on high geta
    c = np.array([0.0, -0.5])
    for (sx, dy) in ((-1, -1.7), (1, 0.6)):  # mid-step: the right geta forward
        ft = np.array([c[0] + sx * 0.6, c[1] + dy, G])
        f.add(Box(ft + np.array([0, 0, 0.75]), (0.45, 0.85, fp(0.28, 0.47)), 0.08), k=0.03)  # geta platform
        for t in (-0.45, 0.45):
            f.add(Box(ft + np.array([0, t, 0.3]), (0.42, fp(0.28, 0.47), 0.3), 0.03), k=0.02)  # teeth
        f.add(Tube([ft + np.array([0, 0, 0.95]), ft + np.array([0, 0, 1.8])], [fp(0.3, 0.48)] * 2), k=0.05)  # bony ankle
    f.add(Dress((c[0], c[1] + 0.2, G + 1.0), 1.3, 1.1, G + 9.0, G + 1.0, flare=0.15, folds=(0.2, 10), hem_amp=0.15, bead=fp(0.3, 0.46),
                seed=seed, back_bulge=0.9), k=0.2)  # long kimono
    f.add(Ellipsoid(np.array([c[0] - 0.6, c[1] - 1.2, G + 3.3]), (0.7, 0.6, 1.5)), k=0.6)  # the stepping knee pushing the kimono forward
    TR = Func(lambda X, Y, Z: np.maximum(np.sqrt(((X - c[0]) / (1.6 - 0.15 * (Y - c[1]))) ** 2 + 0 * Y) - 1.0, np.maximum(np.maximum(Z - (G + 1.3 - 0.25 * (Y - c[1] - 1.0)), (G - 0.3) - Z), np.maximum(c[1] + 0.8 - Y, Y - (c[1] + 4.2)))),
              (c[0] - 2.5, c[1] + 0.5, G - 0.4), (c[0] + 2.5, c[1] + 4.4, G + 1.5))
    f.add(TR, k=0.4)  # train trailing on the ground behind
    for th_ in np.linspace(-0.7, 0.7, 5):  # folds in the train
        x0 = c[0] + 1.2 * math.sin(th_)
        f.add(Tube([np.array([x0, c[1] + 1.2, G + 0.9]), np.array([x0 * 1.25, c[1] + 4.0, G + 0.2])], [fp(0.25, 0.46), fp(0.22, 0.46)]), k=0.2)
    rngp = np.random.default_rng(seed)
    for (th, zz) in ((-0.3, 3.0), (0.5, 4.2), (-0.8, 5.6), (0.2, 6.8), (0.9, 2.6), (-0.1, 8.1), (1.3, 5.4), (-1.3, 3.8)):  # raised peony pattern
        dep = G + 9.0 - (G + zz)
        r0 = 1.0 / math.sqrt((math.sin(th) / 1.3) ** 2 + (math.cos(th) / 1.1) ** 2) + 0.15 * dep - 0.05
        q = np.array([c[0] + r0 * math.sin(th), c[1] + 0.2 - r0 * math.cos(th), G + zz])
        nn = _n(np.array([math.sin(th), -math.cos(th), 0]))
        tt = np.array([math.cos(th), math.sin(th), 0])
        for k_ in range(6):
            a = k_ * math.pi / 3 + rngp.uniform(0, 0.5)
            f.add(Ellipsoid(q + (tt * math.cos(a) + np.array([0, 0, 1.0]) * math.sin(a)) * 0.32, (0.24, fp(0.16, 0.26), 0.2), np.column_stack([tt, nn, (0, 0, 1)])), k=0.05)  # petals
        f.add(Sphere(q + nn * 0.08, fp(0.18, 0.26)), k=0.04)  # heart
        f.add(Ellipsoid(q + tt * 0.55 - np.array([0, 0, 0.35]), (0.32, fp(0.13, 0.24), 0.15), np.column_stack([tt, nn, (0, 0, 1)]) @ rot_matrix(0, 30, 0)), k=0.05)  # leaf
    tc = np.array([c[0], c[1], G + 10.4])
    f.add(Ellipsoid(tc, (1.2, 0.95, 1.7)), k=0.5)
    f.add(Torus(np.array([c[0], c[1], G + 8.9]), (0, 0, 1), 1.25, 0.55), k=0.25)  # wide obi
    for sx in (-1, 1):  # big obi bow at the back
        f.add(Ellipsoid(np.array([c[0] + sx * 1.0, c[1] + 1.4, G + 9.0]), (1.0, fp(0.4, 0.5), 0.75), rot_matrix(0, sx * 15, 0)), k=0.1)
    f.add(Box(np.array([c[0], c[1] + 1.3, G + 8.4]), (0.5, 0.3, 1.0), 0.1), k=0.05)
    for sx in (-1, 1):  # crossed collar
        f.add(Tube([tc + np.array([sx * 0.6, -0.7, 1.4]), tc + np.array([-sx * 0.15, -0.95, 0.0]), tc + np.array([-sx * 0.25, -0.95, -1.2])], [fp(0.22, 0.46)] * 3), k=0.08)
    # arms in flowing sleeves: right carries the lantern pole, left holds the sleeve to her face
    hands = []
    for sx in (-1, 1):
        sh = tc + np.array([sx * 1.2, 0, 1.0])
        if sx < 0:
            el = sh + np.array([-0.8, -0.8, -1.2])
            hd = el + np.array([0.0, -1.4, 0.4])
        else:
            el = sh + np.array([0.6, -0.9, -1.0])
            hd = el + np.array([-0.7, -0.8, 1.3])
        f.add(Tube([sh, el], [0.55, 0.5]), k=0.2)
        f.add(Ellipsoid(el + np.array([sx * 0.1, 0.3, -0.9]), (0.55, 0.85, 1.4)), k=0.3)  # long hanging sleeve
        wr = el + (hd - el) * 0.55
        f.add(Tube([el, wr], [0.5, 0.45]), k=0.15)  # sleeve to the wrist
        f.add(Tube([wr, hd], [fp(0.28, 0.47)] * 2), k=0.04)  # bare radius bone
        f.add(Sphere(hd, 0.3), k=0.05)
        for k_ in range(4):
            d = _n(np.array([0.2 * (k_ - 1.5), -0.6, 0.6 if sx > 0 else -0.3]))
            f.add(Tube([hd, hd + d * 0.7], [fp(0.27, 0.46)] * 2), k=0.02)  # finger bones
        hands.append(hd)
    # lantern pole and the hanging peony chochin
    hp = hands[0]
    pt = hp + np.array([-0.6, -2.6, 2.8])
    f.add(Tube([hp + np.array([0.15, 0.6, -0.7]), pt], [fp(0.3, 0.48)] * 2), k=0.04)
    lc = pt + np.array([0, -0.3, -2.1])
    f.add(Tube([pt, lc + np.array([0, 0, 1.4])], [fp(0.25, 0.46)] * 2), k=0.02)  # cord
    f.add(Ellipsoid(lc, (1.05, 1.05, 1.15)), k=0.03)  # round paper body
    if not config.FDM:
        for z in np.linspace(-0.85, 0.85, 7):
            f.sub(Torus(lc + np.array([0, 0, z]), (0, 0, 1), 1.05 * math.sqrt(max(1 - (z / 1.15) ** 2, 0.05)) + 0.03, 0.06), k=0.01)  # rib lines
    for sg in (-1, 1):
        f.add(Func(lambda X, Y, Z, sg=sg: np.maximum(np.sqrt((X - lc[0]) ** 2 + (Y - lc[1]) ** 2) - 0.62, np.abs(Z - lc[2] - sg * 1.1) - 0.2),
                   lc + np.array([-0.8, -0.8, sg * 1.1 - 0.4]), lc + np.array([0.8, 0.8, sg * 1.1 + 0.4])), k=0.05)  # lacquered caps
    for (a, z, sc) in ((-90, 0.15, 1.0), (-45, -0.35, 0.8), (-135, -0.3, 0.8)):  # peonies painted in relief
        r = math.radians(a)
        nn = np.array([math.cos(r), math.sin(r), 0])
        tt = np.array([-math.sin(r), math.cos(r), 0])
        rr = 1.05 * math.sqrt(max(1 - (z / 1.15) ** 2, 0.1))
        p = lc + nn * (rr - 0.05) + np.array([0, 0, z])
        for ring, (rad, pr) in enumerate(((0.38, 0.2), (0.2, 0.16))):
            for j in range(6 - ring):
                b = j * 2 * math.pi / (6 - ring) + ring * 0.4
                f.add(Ellipsoid(p + nn * (0.04 + 0.05 * ring) + (tt * math.cos(b) + np.array([0, 0, 1.0]) * math.sin(b)) * rad * sc,
                                (pr * sc, fp(0.14, 0.24), pr * sc * 0.8), np.column_stack([tt, nn, (0, 0, 1)])), k=0.04)
        f.add(Sphere(p + nn * 0.15, 0.13 * sc + 0.06), k=0.03)
    f.add(Torus(lc + np.array([0, 0, 1.55]), (1, 0, 0), 0.25, fp(0.1, 0.25)), k=0.03)  # hanging ring
    # ---- skull under an elaborate shimada hairstyle
    hc = tc + np.array([0, -0.2, 3.0])
    sk = 1.2
    f.add(Tube([tc + np.array([0, 0, 1.5]), hc + np.array([0, 0.2, -0.9])], [fp(0.32, 0.48)] * 2), k=0.08)  # neck vertebrae
    f.add(Ellipsoid(hc, (0.95 * sk, 1.05 * sk, 1.15 * sk)), k=0.2)
    f.add(Ellipsoid(hc + np.array([0, -0.65, -0.8]) * sk, (0.6 * sk, 0.45 * sk, 0.35 * sk)), k=0.12)  # jaw
    for sx in (-1, 1):
        f.sub(Sphere(hc + np.array([sx * 0.4, -0.95, 0.05]) * sk, 0.36 * sk), k=0.05)  # deep, shadowed sockets
        f.sub(Sphere(hc + np.array([sx * 0.4, -0.78, 0.05]) * sk, 0.24 * sk), k=0.04)
        f.add(Sphere(hc + np.array([sx * 0.62, -0.7, -0.3]) * sk, 0.25 * sk), k=0.08)  # cheekbones
    for (o, e) in (((0.45, -0.95, -0.15), (0.75, -0.6, -0.45)), ((0.75, -0.6, -0.45), (0.7, -0.45, -0.75)), ((0.55, -0.8, -0.3), (0.85, -0.55, -0.2))):
        if not config.FDM:
            f.sub(Tube([hc + np.array(o) * sk, hc + np.array(e) * sk], [0.06] * 2), k=0.02)  # crack across the cheek
    f.sub(Cone(hc + np.array([0, -1.05, -0.2]) * sk, hc + np.array([0, -0.95, -0.55]) * sk, fp(0.2, 0.24), 0.12), k=0.02)
    for j in range(5):
        x = -0.36 + 0.18 * j
        f.add(Box(hc + np.array([x * sk, -0.98 * sk, -0.78 * sk]), (fp(0.1, 0.15), fp(0.13, 0.16), 0.15), 0.03), k=0.01)
    # shimada hair: side wings, a bun and a front puff
    f.add(Ellipsoid(hc + np.array([0, 0.4, 0.85]), (1.3, 1.15, 0.85)), k=0.2)
    for sx in (-1, 1):
        f.add(Ellipsoid(hc + np.array([sx * 1.15, 0.3, 0.25]), (0.5, 0.9, 0.65)), k=0.15)  # side wings
    f.add(Ellipsoid(hc + np.array([0, 0.25, 1.8]), (1.0, 0.7, 0.6)), k=0.15)  # top bun
    f.add(Ellipsoid(hc + np.array([0, 1.45, 0.35]), (0.8, 0.6, 0.65)), k=0.15)  # back loop
    f.add(Box(hc + np.array([0, -0.35, 1.45]), (0.85, fp(0.28, 0.4), 0.32), 0.1), k=0.03)  # comb
    for sx in (-1, 1):  # kanzashi pins with dangles
        p0 = hc + np.array([sx * 0.4, 0.2, 1.8])
        p1 = p0 + np.array([sx * 1.3, -0.4, 0.5])
        f.add(Tube([p0, p1], [fp(0.27, 0.46)] * 2), k=0.02)
        f.add(Sphere(p1, 0.3), k=0.02)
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
    """Top of her hair ornaments above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hone_onna.py",
#  "items": [
#   {"id": "detail:hone_onna", "name": "Hone-onna", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/hone_onna.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["tomb"],
#     "features": ["fine kimono", "hair ornaments", "peony lantern", "skeleton"],
#     "gear": ["peony lantern"],
#     "origin": ["japanese"],
#     "pose": ["walking through a graveyard carrying a lantern on a pole"],
#     "race": ["hone_onna"],
#     "role": ["ghost"]}}
#  ]}
# ///

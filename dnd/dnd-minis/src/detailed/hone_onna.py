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
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 19.0), config.vox(0.07))
    G = H + 0.2
    # ---- graveyard: a grave marker, sotoba planks, a stone lantern
    gm = np.array([-6.0, 5.0, G])
    f.add(Box(gm + np.array([0, 0, 0.5]), (1.6, 1.3, 0.55), 0.1), k=0.05)  # plinth
    f.add(Box(gm + np.array([0, 0, 3.4]), (0.9, 0.7, 2.4), 0.15), k=0.05)  # pillar
    f.add(Cone(gm + np.array([0, 0, 5.8]), gm + np.array([0, 0, 6.4]), 0.9, 0.5), k=0.05)
    for j, (x, y, h) in enumerate(((-3.0, 7.2, 6.0), (-2.0, 7.6, 5.2), (-1.0, 7.8, 5.6))):
        f.add(Box(np.array([x, y, G + h / 2 - 0.6]), (0.35, 0.18 if rf(0.18) == 0.18 else 0.32, h / 2 + 0.6), 0.05, rot_matrix(0, 4 * (j - 1), 0)), k=0.02)  # sotoba
        f.add(Cone(np.array([x, y, G + h]), np.array([x, y, G + h + 0.5]), 0.35, 0.1), k=0.02)
    sl = np.array([6.5, 5.5, G])
    f.add(Box(sl + np.array([0, 0, 0.4]), (1.2, 1.2, 0.45), 0.1), k=0.05)
    f.add(Tube([sl + np.array([0, 0, 0.8]), sl + np.array([0, 0, 3.2])], [0.5, 0.45]), k=0.05)
    f.add(Box(sl + np.array([0, 0, 3.9]), (0.9, 0.9, 0.7), 0.1), k=0.05)  # firebox
    f.sub(Box(sl + np.array([0, -0.6, 3.9]), (0.45, 0.5, 0.4), 0.05), k=0.02)
    f.add(Cone(sl + np.array([0, 0, 4.5]), sl + np.array([0, 0, 5.6]), 1.5, 0.3), k=0.05)  # cap
    # ---- the bone woman: kimono walking on high geta
    c = np.array([0.0, -0.5])
    for (sx, dy) in ((-1, -0.7), (1, 0.6)):
        ft = np.array([c[0] + sx * 0.6, c[1] + dy, G])
        f.add(Box(ft + np.array([0, 0, 0.75]), (0.45, 0.85, 0.2), 0.08), k=0.03)  # geta platform
        for t in (-0.45, 0.45):
            f.add(Box(ft + np.array([0, t, 0.3]), (0.42, 0.15 if rf(0.15) == 0.15 else 0.3, 0.3), 0.03), k=0.02)  # teeth
        f.add(Tube([ft + np.array([0, 0, 0.95]), ft + np.array([0, 0, 1.8])], [0.3, 0.3]), k=0.05)  # bony ankle
    f.add(Dress((c[0], c[1] + 0.2, G + 1.0), 1.3, 1.1, G + 9.0, G + 1.0, flare=0.15, folds=(0.2, 10), hem_amp=0.15, bead=0.3,
                seed=seed, back_bulge=0.6), k=0.2)  # long kimono
    tc = np.array([c[0], c[1], G + 10.4])
    f.add(Ellipsoid(tc, (1.2, 0.95, 1.7)), k=0.5)
    f.add(Torus(np.array([c[0], c[1], G + 8.9]), (0, 0, 1), 1.25, 0.55), k=0.25)  # wide obi
    for sx in (-1, 1):  # big obi bow at the back
        f.add(Ellipsoid(np.array([c[0] + sx * 1.0, c[1] + 1.4, G + 9.0]), (1.0, 0.4, 0.75), rot_matrix(0, sx * 15, 0)), k=0.1)
    f.add(Box(np.array([c[0], c[1] + 1.3, G + 8.4]), (0.5, 0.3, 1.0), 0.1), k=0.05)
    for sx in (-1, 1):  # crossed collar
        f.add(Tube([tc + np.array([sx * 0.6, -0.7, 1.4]), tc + np.array([-sx * 0.15, -0.95, 0.0]), tc + np.array([-sx * 0.25, -0.95, -1.2])], [0.22] * 3), k=0.08)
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
        f.add(Tube([wr, hd], [0.2 if rf(0.2) == 0.2 else 0.24, 0.2 if rf(0.2) == 0.2 else 0.24]), k=0.04)  # bare radius bone
        f.add(Sphere(hd, 0.3), k=0.05)
        for k_ in range(4):
            d = _n(np.array([0.2 * (k_ - 1.5), -0.6, 0.6 if sx > 0 else -0.3]))
            f.add(Tube([hd, hd + d * 0.7], [0.15 if rf(0.15) == 0.15 else 0.2] * 2), k=0.02)  # finger bones
        hands.append(hd)
    # lantern pole and the hanging peony lantern
    hp = hands[0]
    pt = hp + np.array([-0.6, -2.6, 2.8])
    f.add(Tube([hp + np.array([0.15, 0.6, -0.7]), pt], [0.3, 0.3]), k=0.04)
    lc = pt + np.array([0, -0.3, -2.0])
    f.add(Tube([pt, lc + np.array([0, 0, 1.1])], [0.25 if rf(0.25) == 0.25 else 0.3] * 2), k=0.02)
    f.add(Sphere(lc, 1.05), k=0.03)  # round lantern
    for z in (-0.6, 0.0, 0.6):
        f.add(Torus(lc + np.array([0, 0, z]), (0, 0, 1), math.sqrt(max(1.05 ** 2 - z * z, 0.1)) + 0.02, 0.12 if rf(0.12) == 0.12 else 0.15), k=0.01)  # ribs
    for (a, z) in ((-90, 0.3), (-50, -0.3), (-130, -0.3)):  # raised peony flowers
        r = math.radians(a)
        p = lc + np.array([0.95 * math.cos(r), 0.95 * math.sin(r), z])
        f.add(Sphere(p, 0.3), k=0.05)
        for j in range(5):
            b = j * 2 * math.pi / 5
            f.add(Sphere(p + np.array([0.25 * math.cos(b) * -math.sin(r), 0.25 * math.cos(b) * math.cos(r), 0.25 * math.sin(b)]), 0.2), k=0.04)
    f.add(Box(lc + np.array([0, 0, 1.1]), (0.5, 0.5, 0.15), 0.05), k=0.02)
    f.add(Box(lc + np.array([0, 0, -1.1]), (0.5, 0.5, 0.15), 0.05), k=0.02)
    # ---- skull under an elaborate shimada hairstyle
    hc = tc + np.array([0, -0.2, 2.9])
    f.add(Tube([tc + np.array([0, 0, 1.5]), hc + np.array([0, 0.2, -0.8])], [0.3, 0.3]), k=0.08)  # neck vertebrae
    f.add(Ellipsoid(hc, (0.95, 1.05, 1.15)), k=0.2)
    f.add(Ellipsoid(hc + np.array([0, -0.65, -0.8]), (0.6, 0.45, 0.35)), k=0.12)  # jaw
    for sx in (-1, 1):
        f.sub(Sphere(hc + np.array([sx * 0.38, -0.92, 0.05]), 0.3), k=0.05)  # sockets
        f.add(Sphere(hc + np.array([sx * 0.62, -0.7, -0.3]), 0.25), k=0.08)  # cheekbones
    f.sub(Cone(hc + np.array([0, -1.05, -0.2]), hc + np.array([0, -0.95, -0.55]), 0.16 if rf(0.16) == 0.16 else 0.2, 0.1), k=0.02)
    for j in range(5):
        x = -0.36 + 0.18 * j
        f.add(Box(hc + np.array([x, -0.98, -0.78]), (0.08 if rf(0.08) == 0.08 else 0.15, 0.12 if rf(0.12) == 0.12 else 0.15, 0.14), 0.03), k=0.01)
    # shimada hair: side wings, a bun and a front puff
    f.add(Ellipsoid(hc + np.array([0, 0.35, 0.75]), (1.15, 1.0, 0.75)), k=0.2)
    for sx in (-1, 1):
        f.add(Ellipsoid(hc + np.array([sx * 1.0, 0.25, 0.2]), (0.45, 0.8, 0.6)), k=0.15)  # side wings
    f.add(Ellipsoid(hc + np.array([0, 0.2, 1.6]), (0.9, 0.65, 0.55)), k=0.15)  # top bun
    f.add(Ellipsoid(hc + np.array([0, 1.25, 0.3]), (0.75, 0.55, 0.6)), k=0.15)  # back loop
    f.add(Box(hc + np.array([0, -0.35, 1.25]), (0.85, 0.15 if rf(0.15) == 0.15 else 0.3, 0.32), 0.1), k=0.03)  # comb
    for sx in (-1, 1):  # kanzashi pins with dangles
        p0 = hc + np.array([sx * 0.4, 0.2, 1.6])
        p1 = p0 + np.array([sx * 1.3, -0.4, 0.5])
        f.add(Tube([p0, p1], [0.2 if rf(0.2) == 0.2 else 0.24] * 2), k=0.02)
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

"""Oboroguruma, Medium, 25 mm base: the hazy-moon ox-cart of Japanese folklore, the resentment of a noblewoman
who lost her place in a crowded festival cart-jam, returned as a phantom ox-cart (gissha) that creaks through
Kyoto's streets on misty, moonlit nights with a huge, grotesque, glaring face filling the front of its cab where
the blinds should be. It rolls on its great spoked wheels out of a bank of mist, with no ox between its shafts.

Built directly as one signed-distance field in the 25 mm frame: a lacquered gissha cab with panelled sides, a
curved, overhanging roof with upturned eaves and a ridge, a rear blind; two great spoked wheels with hubs and
rims; long shafts with a crossbar resting on a stand; and in the front opening an enormous face: a furrowed
brow, glaring eyes, a broad nose, puffed cheeks, a snarling mouth with teeth and blackened (ohaguro) brows, its
long hair streaming back over the roof; a bank of mist billowing under and behind the cart.

Base (cobblestone): a Kyoto street.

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

META = {"name": "Oboroguruma", "diam": 25.0, "size": "M", "height": 16.0, "color": (60, 45, 40)}
TAGS = {"category": "monster", "race": "oboroguruma", "creature_type": "undead", "role": "phantom cart",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["ox-cart", "giant face", "spoked wheels", "mist"],
        "pose": "rolling out of the mist, face glaring from the cab"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=2929):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 17.0), config.vox(config.fdm_pick(0.075, 0.08)))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    WR = 4.6  # wheel radius
    ax_z = G + WR - 0.15
    ax_y = 1.5
    # ---- cab (gissha box)
    cx0, cx1 = -3.2, 3.2
    cy0, cy1 = -2.6, 5.4
    cz0, cz1 = ax_z - 0.8, ax_z + 6.2
    cc = np.array([(cx0 + cx1) / 2, (cy0 + cy1) / 2, (cz0 + cz1) / 2])
    f.add(Box(cc, ((cx1 - cx0) / 2, (cy1 - cy0) / 2, (cz1 - cz0) / 2), 0.2), k=0.1)
    f.sub(Box(np.array([cc[0], cy0 + 0.6, cc[2] + 0.4]), ((cx1 - cx0) / 2 - fp(0.7, 0.98), 1.4, (cz1 - cz0) / 2 - 0.9), 0.2), k=0.1)  # front opening
    for sx in (-1, 1):  # panelled sides: raised frame strips
        x = cx0 if sx < 0 else cx1
        for y in np.linspace(cy0 + 0.3, cy1 - 0.3, 4):
            f.add(Box(np.array([x + sx * 0.1, y, cc[2]]), (0.3, fp(0.3, 0.47), (cz1 - cz0) / 2), 0.08), k=0.05)
        f.add(Box(np.array([x + sx * 0.1, cc[1], cz0 + 2.2]), (0.3, (cy1 - cy0) / 2, fp(0.3, 0.47)), 0.08), k=0.05)
        f.add(Box(np.array([x + sx * 0.1, cc[1], cz1 - 0.4]), (0.3, (cy1 - cy0) / 2, fp(0.3, 0.47)), 0.08), k=0.05)
    # curved overhanging roof with upturned eaves
    ry0, ry1 = cy0 - 1.6, cy1 + 1.2
    rz = cz1 + 0.1

    rth = fp(0.45, 0.6)

    def top_at(X, Y):
        u = np.clip(np.abs(X) / 4.4, 0, 1.2)
        return rz + 1.6 * (1 - u * u) + 0.5 * np.clip(np.abs(Y - (ry0 + ry1) / 2) - (ry1 - ry0) / 2 + 1.5, 0, None)

    def roof(X, Y, Z):
        top = top_at(X, Y)
        d1 = np.maximum(Z - (top + rth), (top - rth) - Z)
        d2 = np.maximum(np.abs(X) - 4.4, np.maximum(Y - ry1, ry0 - Y))
        return np.maximum(d1 * 0.7, d2)

    def roof2(X, Y, Z):  # upper layer of the shingled roof, stepped in from the edges
        top = top_at(X, Y) + rth + 0.25
        d1 = np.maximum(Z - (top + 0.3), (top - 0.6) - Z)
        d2 = np.maximum(np.abs(X) - 3.7, np.maximum(Y - (ry1 - fp(1.2, 1.6)), (ry0 + fp(1.2, 1.6)) - Y))
        return np.maximum(d1 * 0.7, d2)

    f.add(Func(roof, (-5, ry0 - 0.5, rz - 1), (5, ry1 + 0.5, rz + 3.5)), k=0.15)

    def fill(X, Y, Z):  # the cab's arched upper wall filling up to the roof
        return np.maximum(np.maximum(Z - (top_at(X, Y) - rth + 0.2), (cz1 - 0.3) - Z), np.maximum(np.abs(X) - cx1, np.maximum(Y - cy1, cy0 - Y)))

    f.add(Func(fill, (cx0 - 0.2, cy0 - 0.2, cz1 - 0.5), (cx1 + 0.2, cy1 + 0.2, rz + 2.0)), k=0.1)
    for sx in (-1, 1):  # rolled eave edges along both sides
        YS = np.linspace(ry0 + 0.1, ry1 - 0.1, 12)
        EP = [np.array([sx * 4.3, yy, float(top_at(np.array(4.3), np.array(yy)))]) for yy in YS]
        f.add(Tube(EP, [rth + 0.08] * len(EP)), k=0.1)
    f.add(Func(roof2, (-4.3, ry0, rz), (4.3, ry1, rz + 4.2)), k=0.1)
    for yb, sg in ((ry0, 1), (ry1, -1)):  # curved bargeboards across both ends of the roof

        def barge(X, Y, Z, yb=yb, sg=sg):
            top = top_at(X, np.full_like(Y, yb + sg * 0.3))
            d1 = np.maximum(Z - (top + 0.2), (top - 1.1) - Z)
            d2 = np.maximum(np.abs(X) - 4.3, np.abs(Y - (yb + sg * 0.3)) - fp(0.3, 0.46))
            return np.maximum(d1 * 0.7, d2)

        f.add(Func(barge, (-4.8, yb - 1, rz - 1.5), (4.8, yb + 1, rz + 4.0)), k=0.08)
        for x in np.linspace(-3.6, 3.6, 7):  # rafter ends under the eaves
            u = min(abs(x) / 4.4, 1.2)
            tz = rz + 1.6 * (1 - u * u) + 0.5 * 1.5
            f.add(Box(np.array([x, yb + sg * 1.1, tz - rth - 0.25]), (fp(0.22, 0.32), 0.85, fp(0.22, 0.3)), 0.06), k=0.06)
        for sx in (-1, 1):  # tassels hanging from the roof corners
            tz = rz + 1.6 * (1 - 1.0) + 0.5 * 1.5 - rth
            t0 = np.array([sx * 4.2, yb + sg * 0.35, tz])
            f.add(Tube([t0, t0 + np.array([0, 0, -1.2])], [fp(0.2, 0.5)] * 2), k=0.05)
            f.add(Sphere(t0 + np.array([0, 0, -1.25]), fp(0.32, 0.5)), k=0.05)
            f.add(Cone(t0 + np.array([0, 0, -1.4]), t0 + np.array([0, 0, -2.4]), fp(0.38, 0.52), fp(0.45, 0.6)), k=0.08)
    # rear blind (sudare) with slats
    for z in np.arange(cz0 + 0.8, cz1 - 0.4, fp(0.75, 1.25)):
        f.add(Box(np.array([0, cy1 + 0.15, z]), (cx1 - 0.6, 0.3, fp(0.3, 0.48)), 0.1), k=0.05)
    # ---- the great face in the front opening
    fc = np.array([0, cy0 - 0.2, cc[2] + 0.5])
    f.add(Ellipsoid(fc + np.array([0, 0.9, 0]), (2.9, 1.6, 3.1)), k=0.3)
    f.add(Ellipsoid(fc + np.array([0, -0.4, 1.3]), (2.5, 0.7, 0.55)), k=0.3)  # furrowed brow
    for z in (1.85, 2.3):
        f.add(Tube([fc + np.array([-1.5, -0.25, z]), fc + np.array([0, -0.45, z + 0.15]), fc + np.array([1.5, -0.25, z])], [fp(0.22, 0.45), fp(0.25, 0.48), fp(0.22, 0.45)]), k=0.15)
    for sx in (-1, 1):
        e = fc + np.array([sx * 1.1, -0.55, 0.6])
        f.sub(Sphere(e, 0.55), k=0.08)
        f.add(Sphere(e + np.array([0, 0.05, 0]), 0.48), k=0.04)  # glaring eyeballs
        f.sub(Sphere(e + np.array([sx * -0.1, -0.45, 0.0]), 0.2 if rf(0.2) == 0.2 else 0.22), k=0.02)  # pupils
        f.add(Ellipsoid(fc + np.array([sx * 1.55, -0.3, -0.6]), (0.75, 0.55, 0.65)), k=0.25)  # puffed cheeks
        f.add(Ellipsoid(fc + np.array([sx * 0.95, -0.8, 1.25]), (0.5, 0.3, 0.22), rot_matrix(0, sx * 15, 0)), k=0.08)  # ohaguro brow dots
    f.add(Cone(fc + np.array([0, -0.6, 0.6]), fc + np.array([0, -1.3, -0.3]), 0.45, 0.6), k=0.2)  # broad nose
    for sx in (-1, 1):
        f.add(Sphere(fc + np.array([sx * 0.5, -1.2, -0.45]), 0.5), k=0.15)  # flared nostril wings
        f.sub(Ellipsoid(fc + np.array([sx * 0.38, -1.55, -0.62]), (0.24, 0.3, 0.18)), k=0.05)  # nostrils
        for k_ in range(3):  # crow's-feet wrinkles at the eye corners
            w0 = fc + np.array([sx * 1.75, -0.45, 0.65])
            f.add(Tube([w0, w0 + np.array([sx * 0.7, 0.35, 0.35 * (k_ - 1)])], [fp(0.13, 0.42), fp(0.1, 0.4)]), k=0.06)
        f.add(Tube(spline([fc + np.array([sx * 0.75, -1.05, -0.3]), fc + np.array([sx * 1.15, -0.95, -1.0]), fc + np.array([sx * 1.35, -0.75, -1.7])], 2),
                   [fp(0.18, 0.45)] * 5), k=0.12)  # deep folds from nose to mouth
    mo = fc + np.array([0, -0.6, -1.55])
    f.sub(Ellipsoid(mo, (1.5, 0.6, 0.5)), k=0.1)  # snarling mouth
    for j in range(6):
        x = -1.0 + 0.4 * j
        f.add(Cone(mo + np.array([x, -0.35, 0.42]), mo + np.array([x, -0.35, 0.05]), fp(0.2, 0.3), rf(0.12)), k=0.02)
        f.add(Cone(mo + np.array([x + 0.2, -0.35, -0.42]), mo + np.array([x + 0.2, -0.35, -0.1]), fp(0.2, 0.3), rf(0.12)), k=0.02)
    f.add(Ellipsoid(fc + np.array([0, -0.3, -2.4]), (1.3, 0.6, 0.55)), k=0.2)  # heavy chin
    TQ = spline([mo + np.array([0.1, 0.1, -0.1]), mo + np.array([0.25, -0.9, -0.35]), mo + np.array([0.4, -1.3, -1.2]), mo + np.array([0.45, -1.15, -2.0])], 3)
    f.add(Tube(TQ, np.linspace(0.62, fp(0.45, 0.55), len(TQ)).tolist()), k=0.12)  # lolling tongue over the chin
    if not config.FDM:
        f.sub(Tube([q + np.array([0, -0.52, 0]) for q in TQ[3:]], [0.1] * len(TQ[3:])), k=0.05)  # tongue's central groove
    # long hair from the crown out through the front opening and streaming down the sides of the cab
    rng = np.random.default_rng(seed)
    for j in range(10):
        sx = -1 if j < 5 else 1
        k_ = j % 5
        x0 = sx * (0.3 + 0.45 * k_)
        c0 = fc + np.array([x0, 0.5, 2.55 - 0.08 * k_])
        Q = spline([c0, np.array([sx * (1.0 + 0.5 * k_), cy0 - 0.9, cz1 - 0.3 + 0.1 * rng.normal()]),
                    np.array([sx * (2.9 + 0.12 * k_), cy0 - 1.1 + 0.12 * k_, cz1 - 2.0 - 0.3 * k_]),
                    np.array([sx * (3.4 + 0.1 * k_), cy0 - 0.8 + 0.25 * k_, cz0 + 0.6 - 0.2 * k_]),
                    np.array([sx * (3.3 + 0.15 * k_), cy0 - 0.5 + 0.5 * k_ + rng.uniform(-0.3, 0.3), cz0 - 1.6 - 0.25 * k_])], 3)
        f.add(Tube(Q, np.linspace(fp(0.5, 0.56), fp(0.36, 0.5), len(Q)).tolist()), k=0.2)
    # ---- great spoked wheels
    for sx in (-1, 1):
        wc = np.array([sx * fp(3.9, 4.25), ax_y, ax_z])
        f.add(Torus(wc, (1, 0, 0), WR - 0.4, fp(0.45, 0.55)), k=0.05)  # rim
        f.add(Tube([wc + np.array([-sx * fp(0.6, 1.05), 0, 0]), wc + np.array([sx * 0.7, 0, 0])], [0.95, 0.75]), k=0.1)  # hub
        nsp = fp(10, 8)
        for j in range(nsp):
            a = j * 2 * math.pi / nsp + 0.15
            d = np.array([0, math.cos(a), math.sin(a)])
            f.add(Tube([wc + d * 0.7, wc + d * (WR - 0.6)], [fp(0.38, 0.52), fp(0.35, 0.5)]), k=0.05)  # spokes
    f.add(Tube([np.array([-4.3, ax_y, ax_z]), np.array([4.3, ax_y, ax_z])], [fp(0.42, 0.52)] * 2), k=0.05)  # axle
    # ---- shafts reaching forward to a stand, no ox between them
    for sx in (-1, 1):
        s0 = np.array([sx * 2.2, cy1 - 0.5, cz0 + 0.1])
        s1 = np.array([sx * 2.0, -10.2, G + 2.1])
        f.add(Tube(spline([s0, np.array([sx * 2.2, cy0 - 1.0, cz0 - 0.2]), s1], 3), [fp(0.45, 0.52)] * 7), k=0.05)
    f.add(Tube([np.array([-2.6, -9.6, G + 2.25]), np.array([2.6, -9.6, G + 2.25])], [fp(0.45, 0.52)] * 2), k=0.05)  # yoke bar
    for sx in (-1, 1):  # shaft stand (shiji)
        f.add(Tube([np.array([sx * 1.4, -9.4, G - 0.3]), np.array([sx * 1.6, -9.4, G + 2.0])], [fp(0.42, 0.52)] * 2), k=0.05)
    # ---- mist: a low bank under the cart with swirling wisps curling up out of it
    for (x, y, z, sz) in ((0, 5.5, 0.3, 2.2), (3.8, 7.6, 0.3, 1.6), (-3.8, 7.2, 0.3, 1.7), (0, 0.8, 0.2, 1.5)):
        f.add(Displace(Ellipsoid(np.array([x, y, G + z]), (sz * 1.4, sz, sz * 0.45)), lambda X, Y, Z: 0.2 * nz(X * 1.4, Y * 1.4, Z * 1.4), 0.25), k=0.6)
    for (x, y, ph, hgt, hand) in ((0.0, 7.8, 0.0, 6.0, 1), (3.8, 6.8, 1.5, 4.6, -1), (-3.8, 6.6, 3.0, 5.0, 1), (5.4, 2.6, 2.0, 3.0, -1),
                                  (-5.4, 2.8, 4.0, 3.2, 1)):  # wisps spiralling up out of the bank, curling over at the top
        n_ = 16
        P = []
        for i in range(n_):
            t = i / (n_ - 1)
            a = ph + hand * t * 1.6 * math.pi
            rr = 0.25 + 0.9 * t * t
            P.append(np.array([x + rr * math.cos(a), y + rr * math.sin(a), G + 0.3 + hgt * t]))
        RW = (1.5 * (1 - np.linspace(0, 1, n_)) ** 1.3 + fp(0.32, 0.48)).tolist()
        f.add(Displace(Tube(P, RW), lambda X, Y, Z: 0.12 * nz(X * 2.0, Y * 2.0, Z * 2.0), 0.15), k=0.5)
    HEAD_TOP = float(rz + 2.3 - H)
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
    """Top of the roof ridge above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/oboroguruma.py",
#  "items": [
#   {"id": "detail:oboroguruma", "name": "Oboroguruma", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 16.0, "preview": "dnd-minis/previews/detail/oboroguruma.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["giant face", "mist", "ox-cart", "spoked wheels"],
#     "origin": ["japanese"],
#     "pose": ["rolling out of the mist, face glaring from the cab"],
#     "race": ["oboroguruma"],
#     "role": ["phantom cart"]}}
#  ]}
# ///

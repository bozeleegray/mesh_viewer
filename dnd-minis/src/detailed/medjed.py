"""Medjed, Medium, 25 mm base: the obscure god of the Egyptian Book of the Dead (spell 17) "who shoots
with his eyes, yet is unseen". As the papyri draw him, he is a shroud with two great eyes, a knotted belt
below them and two human feet showing under the hem. His gaze has just struck the temple floor.

Detail pass:
- Shroud: heavy linen draped over an unseen body. Deep folds hang from the crown down the back and sides, the
  belt gathers them, and below it the skirt falls in uneven pleats to a wavering hem with a woven border.
- Eyes: large, lidded and bulging, with drilled pupils and the marks of the wedjat (the falcon's tear and curl).
- Belt: a twisted cord, knotted in front with two tasselled ends.
- Feet: two bare human feet (`folk.bare_foot_ops`), the left a step ahead.
- Base (flagstone): the spot his eyes have struck: a scorched crater with cracks running out of it and tongues of
  flame, and the oil jar beside it burst open, its shards on the floor and the oil spilling.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus, bare_foot_ops
from detailed.gray_ooze import _limb

META = {"name": "Medjed", "diam": 25.0, "size": "M", "height": 22.0, "color": (214, 206, 186)}
TAGS = {"category": "monster", "race": "medjed", "creature_type": "celestial", "role": "smiter",
        "weapons": ["gaze"], "gear": ["knotted belt", "broken oil jar"], "armor": "none",
        "features": ["dome body", "shroud", "two eyes", "human feet"], "pose": "standing, gaze striking the floor"}
HEAD_TOP = None
RD, ZC, HZ = 5.0, 11.4, 6.9  # dome radius, dome centre height above the base top, dome half height
ZB, HEM = 8.3, 2.9  # belt height, mean hem height


def _az(X, Y):
    return np.arctan2(X, -Y)  # 0 = front (-Y), positive toward its left


def _core(z):
    """Smooth body radius below the dome centre: drawn in at the belt, flaring to the hem."""
    skirt = 4.75 + 1.75 * np.clip((ZB - z) / (ZB - HEM), 0, 1.2) ** 0.8
    chest = RD - 0.35 * np.clip((ZC - z) / (ZC - ZB), 0, 1) ** 2
    w = np.clip((z - ZB + 0.5) / 1.0, 0, 1)
    return skirt * (1 - w) + chest * w


def _folds(a, z, rad=99.0):
    """Outward relief of the cloth at azimuth a and height z."""
    aw = a + 0.13 * np.sin(3 * a + 1.0) + 0.07 * np.sin(5 * a + 0.4 * z)
    low = np.clip((ZB - z) / 2.4, 0, 1)
    ridge = (0.5 + 0.5 * np.cos(15 * aw + 0.18 * z)) ** 1.5
    ridge2 = (0.5 + 0.5 * np.cos(8 * aw + 2.0)) ** 2
    skirt = low * (0.62 * ridge + 0.32 * ridge2 - 0.3)
    back = np.clip((np.abs(a) - 0.95) / 0.9, 0, 1)  # the face is kept clear
    hang = (0.5 + 0.5 * np.cos(11 * aw + 0.5 * np.sin(0.5 * z))) ** 1.8
    up = np.clip((z - ZB) / 1.2, 0, 1) * np.clip((rad - 0.7) / 2.8, 0, 1) ** 1.5 * back * (0.62 * hang - 0.16)
    gather = 0.16 * np.cos(30 * a) * np.exp(-((z - ZB - 0.9) / 0.7) ** 2)  # small gathers above the belt
    return skirt + up + gather


def _shroud(H):
    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = Z - H
        a, r = _az(X, Y), np.sqrt(X * X + Y * Y)
        zz = np.maximum(z - ZC, 0.0)
        k0 = np.sqrt((r / RD) ** 2 + (zz / HZ) ** 2) + 1e-6
        k1 = np.sqrt((r / RD ** 2) ** 2 + (zz / HZ ** 2) ** 2) + 1e-6
        d = np.where(z > ZC, k0 * (k0 - 1) / k1, r - _core(z)) - _folds(a, z, r)
        hem = HEM + 0.35 * np.sin(2 * a + 0.6) + 0.16 * np.sin(7 * a)
        border = config.fdm_pick(0.16, 0.2) * np.clip(1.6 - np.abs((z - hem - 0.8) / 0.55), 0, 1)  # rolled, woven border
        return smax((d - border) * 0.75, hem - z, 0.35)
    return Func(fn, (-8.2, -8.2, H + 1.6), (8.2, 8.2, H + ZC + HZ + 1.6))


def surf(a, z):
    """Point on the shroud at azimuth a and height z (above the base top), and the outward normal."""
    d = np.array([math.sin(a), -math.cos(a), 0.0])
    if z <= ZC:
        return d * float(_core(z) + _folds(np.float64(a), np.float64(z))) + (0, 0, z), d
    q = (z - ZC) / HZ
    r = RD * math.sqrt(max(0.0, 1 - q * q))
    return d * r + (0, 0, z), _n(d * r / RD ** 2 + np.array([0, 0, (z - ZC) / HZ ** 2]))


def _eye(f, sx, H):
    """One great painted eye: lids, bulging eyeball, drilled pupil, brow and wedjat marks. Local axes: out (away
    from the nose), n (outward), up."""
    pick, rf = config.fdm_pick, config.r_feature

    def on(u, v, lift=0.0):  # a point of the shroud's surface u outward and v up from the middle of the eye
        p, n = surf(sx * (0.45 + u / RD), 13.0 + v)
        return p + (0, 0, H) + n * lift
    c, n = on(0, 0), surf(sx * 0.45, 13.0)[1]
    out = _n(np.cross((0, 0, 1.0), n)) * sx
    up = np.cross(n, out) * sx
    M = np.stack([out, n, up], 1)
    if np.linalg.det(M) < 0:
        M[:, 0] *= -1
    f.add(Ellipsoid(c - n * 0.25, (1.75, 0.95, 1.15), M), k=0.15)  # eyeball
    f.add(Ellipsoid(c + n * 0.55, (0.85, 0.3, 0.85), M), k=0.05)  # iris
    f.sub(Ellipsoid(c + n * 0.95, (0.4, 0.55, 0.4), M), k=0.04)  # drilled pupil
    r = rf(pick(0.33, 0.5))
    upper = [on(-1.95, -0.35, 0.1), on(-1.2, 0.75, 0.42), on(0, 1.25, 0.5), on(1.2, 0.8, 0.42), on(2.0, 0.0, 0.15)]
    lower = [on(-1.95, -0.35, 0.1), on(-1.0, -0.95, 0.35), on(0.1, -1.15, 0.4), on(1.2, -0.75, 0.3), on(2.0, 0.0, 0.15)]
    f.add(_limb(upper, [r, r * 1.25, r * 1.35, r * 1.2, r]), k=0.08)
    f.add(_limb(lower, [r, r, r, r, r]), k=0.08)
    f.add(_limb([on(2.0, 0.0, 0.1), on(2.8, 0.05, 0.08), on(3.7, 0.2, 0.05)], [r, r * 0.95, r * 0.8]), k=0.06)  # cosmetic line
    f.add(_limb([on(-2.0, 1.45, 0.05), on(-0.8, 2.2, 0.1), on(0.8, 2.25, 0.1), on(2.3, 1.55, 0.05), on(3.3, 1.35, 0.0)],
                [r * 0.9, r * 1.25, r * 1.25, r, r * 0.8]), k=0.1)  # brow
    f.add(_limb([on(-0.35, -1.1, 0.1), on(-0.45, -1.9, 0.08), on(-0.3, -2.75, 0.02)], [r * 1.1, r, r * 0.8]), k=0.06)  # the tear
    curl = [on(0.5, -1.05, 0.1), on(1.2, -1.9, 0.08), on(2.2, -2.4, 0.06), on(2.95, -2.05, 0.06), on(2.75, -1.4, 0.06), on(2.2, -1.55, 0.06)]
    f.add(_limb(curl, [r, r * 0.95, r * 0.9, r * 0.9, r * 0.85, r * 0.95]), k=0.05)  # the curl


def build(seed=1717):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rf, pick = config.r_feature, config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.5), config.vox(0.08))
    f.add(_shroud(H))
    f.sub(Ellipsoid((0, 0, H + HEM - 1.0), (4.6, 4.6, 2.2)), k=0.4)  # hollow under the hem
    # ---- feet
    for sx, y in ((-1, 1.0), (1, -1.7)):
        an = np.array([sx * 1.75, y, H + 1.35])
        f.add(Cone(an, (sx * 1.7, y * 0.6, H + HEM + 2.4), 0.85, 1.15), k=0.35)
        fb, fd = bare_foot_ops(an, (sx * 0.14, -1.0, 0), H - 0.05, s=1.2)
        f.apply_ops(fb)
        for op, q, k in fd:
            f.apply(q, op, k)
    # ---- belt: a twisted cord
    ring = [surf(a, ZB)[0] * (1, 1, 0) for a in np.linspace(0, 2 * math.pi, 97)]
    rr = float(np.mean([np.hypot(*p[:2]) for p in ring])) + 0.15
    for ph in (0, math.pi):
        pts = []
        for a in np.linspace(0, 2 * math.pi, 145):
            w = 22 * a + ph
            pts.append((math.sin(a) * (rr + 0.24 * math.cos(w)), -math.cos(a) * (rr + 0.24 * math.cos(w)), H + ZB + 0.24 * math.sin(w)))
        for i in range(0, 144, 12):
            f.add(_limb(pts[i:i + 13], [rf(pick(0.36, 0.5))] * 13, 1), k=0.03)
    kc = np.array([0, -rr - 0.35, H + ZB])
    f.add(Ellipsoid(kc, (0.85, 0.65, 0.75)), k=0.1)
    for sx in (-1, 1):
        loop = [kc, kc + (sx * 0.9, -0.15, 0.65), kc + (sx * 1.75, 0.15, 0.35), kc + (sx * 1.6, 0.15, -0.35), kc + (sx * 0.4, 0, -0.15)]
        f.add(_limb(loop, [0.4, 0.42, 0.42, 0.4, 0.4]), k=0.06)
        e = kc + (sx * 1.05, -1.15, -3.3)
        f.add(_limb([kc, kc + (sx * 0.45, -0.35, -1.4), e], [0.42, 0.42, 0.42]), k=0.12)
        f.add(Torus(e, (0, 0, 1.0), 0.32, rf(0.24)), k=0.04)
        f.add(Cone(e, e + (sx * 0.05, -0.1, -0.95), 0.45, 0.62), k=0.05)  # tassel
    for sx in (-1, 1):
        _eye(f, sx, H)
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(f.grid()[2], f.d.shape)).astype(np.float32)
    HEAD_TOP = ZC + HZ
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    # ---- where the gaze struck: crater, cracks, flames; the burst jar
    g = Field((-R_top, -R_top, H - 0.7), (R_top, -3.0, H + 5.6), config.vox(0.08))
    rock = Noise3(0.9, seed)
    cc = np.array([-3.9, -7.6, H])

    def crater(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X - cc[0], Y - cc[1]
        r, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        rim = 1.75 + 0.22 * np.sin(5 * a) + 0.15 * np.sin(9 * a + 1)
        top = H + 0.15 + 0.75 * np.exp(-((r - rim) / 0.55) ** 2) + 0.12 * rock(X, Y, Z)
        top = top - 0.35 * np.clip(1 - np.abs(np.sin(3.5 * a + 0.8)) / 0.18, 0, 1) * np.clip(r / 1.5 - 0.6, 0, 1)
        return smax((Z - top) * 0.7, r - 3.0 - 0.3 * np.sin(4 * a), 0.3)
    g.add(Func(crater, cc - (3.6, 3.6, 0.7), cc + (3.6, 3.6, 1.6)))
    for dx, dy, ht, w, lean in ((0.0, 0.2, 4.6, 1.15, 0.7), (0.9, -0.3, 3.0, 0.85, -0.6), (-0.9, -0.2, 3.4, 0.9, 0.6), (0.1, -0.95, 2.2, 0.7, -0.5)):
        b = cc + (dx, dy, 0.1)
        g.add(_limb([b, b + (lean * 0.8, 0, ht * 0.35), b + (-lean * 0.5, 0, ht * 0.7), b + (lean * 0.6, 0, ht)],
                    [w, w * 0.8, w * 0.45, rf(pick(0.3, 0.5))]), k=0.25)
    jc = np.array([5.2, -6.9, H + 1.35])  # the jar on its side, its belly burst
    ax = _n(np.array([0.75, 0.62, 0.12]))
    g.add(Ellipsoid(jc, (2.05, 1.65, 1.65), np.stack([ax, _n(np.cross((0, 0, 1.0), ax)), np.cross(ax, _n(np.cross((0, 0, 1.0), ax)))], 1)))
    nk = jc + ax * 1.7
    g.add(Cone(nk, nk + ax * 0.75, 0.8, 0.75), k=0.2)
    g.add(Torus(nk + ax * 0.8, ax, 0.72, pick(0.32, 0.5)), k=0.06)
    g.sub(Ellipsoid(jc + (-0.75, -0.4, 1.0), (1.05, 0.95, 1.1)), k=0.1)  # the hole
    g.add(Torus(jc + ax * 0.95, ax, 1.42, rf(0.2)), k=0.05)  # moulded band
    g.add(Ellipsoid((2.7, -8.0, H + 0.1), (2.1, 1.1, 0.34)), k=0.3)  # spilt oil
    g.add(Ellipsoid((1.4, -8.8, H + 0.1), (1.2, 0.8, 0.3)), k=0.4)
    for x, y, rz, tl in ((3.0, -6.1, 20, 18), (1.2, -7.2, 80, -14), (3.2, -9.1, -35, 12), (0.4, -9.9, 10, -10)):
        g.add(Box((x, y, H + 0.45), (0.62, 0.5, pick(0.3, 0.5)), 0.12, rot_matrix(tl, 10, rz)), k=0.05)  # shards
    X, Y, Zg = g.grid()
    g.d = np.maximum(g.d, (H - 0.6) - np.broadcast_to(Zg, g.d.shape)).astype(np.float32)
    g.d = np.maximum(g.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + g.to_manifold() + m


def measure_height(m):
    """Top of the dome above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/medjed.py",
#  "items": [
#   {"id": "detail:medjed", "name": "Medjed", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/medjed.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["temple", "tomb"],
#     "features": ["dome body", "human feet", "shroud", "two eyes"],
#     "gear": ["broken oil jar", "knotted belt"],
#     "origin": ["egyptian"],
#     "pose": ["standing, gaze striking the floor"],
#     "race": ["medjed"],
#     "role": ["smiter"],
#     "weapons": ["gaze"]}}
#  ]}
# ///

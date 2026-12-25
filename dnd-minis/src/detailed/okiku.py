"""Okiku, Medium, 25 mm base: the plate-counting ghost of the Bancho Sarayashiki ghost story, a servant girl thrown
down a well after being falsely blamed for losing one of her master's ten precious plates, who rises from the well
each night counting "one... two..." up to nine, then shrieks at the missing tenth. She rises from the well mouth
waist-up, pale and drooping, long wet hair hanging over her face, one hand holding a stack of plates, the other
lifting a single plate to count it, nine plates scattered and stacked on the well curb.

Built directly as one signed-distance field in the 25 mm frame: a round stone well curb of staggered blocks under
capstones, a well frame with a pulley, rope and hanging bucket, a wooden lid pushed aside, a bucket; Okiku rising
from the shaft: a soaked kimono with an obi and long sleeves, loose wet strands of hair parted over a pale chin,
thin hands, a stack of rimmed plates on one forearm and one plate held up; plates on the curb, one cracked (detail
pass, #98).

Base (flagstone): a samurai mansion garden.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix, smin
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Okiku", "diam": 25.0, "size": "M", "height": 15.0, "color": (205, 205, 200)}
TAGS = {"category": "monster", "race": "okiku", "creature_type": "undead", "role": "ghost",
        "weapons": [], "gear": ["plates"], "armor": "none",
        "features": ["ghost", "well", "counting plates", "long wet hair"],
        "pose": "rising from a well counting plates"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _plate(f, c, n, r=1.0, crack=False):
    """A porcelain plate centred c with normal n: a disc with a rounded rim, a shallow well ringed by an engraved
    line, and a foot ring under it, so stacked plates show a groove between them. crack: a crack across it and a chip out of the rim."""
    n = _n(n)
    t = config.fdm_pick(0.3, 0.5)
    f.add(Func(lambda X, Y, Z, c=c, n=n: np.maximum(np.abs((X - c[0]) * n[0] + (Y - c[1]) * n[1] + (Z - c[2]) * n[2]) - t,
                                                   np.sqrt(np.maximum((X - c[0]) ** 2 + (Y - c[1]) ** 2 + (Z - c[2]) ** 2 - ((X - c[0]) * n[0] + (Y - c[1]) * n[1] + (Z - c[2]) * n[2]) ** 2, 0)) - (r - 0.15)),
               c - r - 0.4, c + r + 0.4), k=0.05)
    f.add(Torus(c, n, r - 0.15, t), k=0.06)  # rounded rim
    f.sub(Torus(c + n * t, n, r * 0.62, config.fdm_pick(0.07, 0.1)), k=0.02)  # line round the well of the plate
    if not config.FDM:
        f.sub(Ellipsoid(c + n * (t + 0.25), (r * 0.6, r * 0.6, 0.3), np.stack([_n(np.cross(n, [0.3, 0.7, 0.1])), np.cross(n, _n(np.cross(n, [0.3, 0.7, 0.1]))), n], 1)), k=0.05)  # shallow well
    f.add(Torus(c - n * t, n, r * 0.5, config.fdm_pick(0.3, 0.5)), k=0.05)  # foot ring
    if crack:
        u = _n(np.cross(n, np.array([0.3, 0.7, 0.1])))
        w = np.cross(n, u)
        g = config.fdm_pick(0.06, 0.1)
        f.sub(Tube([c + n * 0.3 - u * r * 1.1, c + n * 0.3 + w * 0.2 - u * 0.2, c + n * 0.3 + u * r * 1.1 - w * 0.15], [g, g, g]), k=0.01)
        if not config.FDM:
            f.sub(Sphere(c + n * 0.15 + w * (r - 0.1), 0.35), k=0.03)  # chip out of the rim


def _rope(f, a, b, r):
    """A two-strand twisted rope from a to b."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    ax = _n(b - a)
    u = _n(np.cross(ax, np.array([0.3, 0.2, 1.0]) if abs(ax[2]) < 0.9 else np.array([1.0, 0, 0])))
    v = np.cross(ax, u)
    L = float(np.linalg.norm(b - a))
    m = max(4, int(L / 0.25))
    for s in (0.0, math.pi):
        P = [a + ax * L * i / m + (u * math.cos(s + i * L / m * 4.0) + v * math.sin(s + i * L / m * 4.0)) * r * 0.45 for i in range(m + 1)]
        f.add(Tube(P, [r * 0.75] * (m + 1)), k=0.03)
    f.add(Tube([a, b], [r, r]), k=0.02)  # core


def build(seed=11717):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 16.0), config.vox(0.068))
    G = H + 0.2
    # ---- round stone well curb: two courses of fitted, staggered blocks under a ring of capstones
    wc = np.array([0.0, 1.5])
    RW, TW = 4.6, G + 3.2
    g = config.fdm_pick(0.08, 0.12)
    fm = lambda x: config.fdm_min(x, 0.55)  # half-thickness of 1.1 mm or more on FDM

    def curb(X, Y, Z):
        r = np.sqrt((X - wc[0]) ** 2 + (Y - wc[1]) ** 2)
        return np.maximum(np.maximum(r - RW, (RW - 1.3) - r), np.maximum(Z - TW, (G - 0.5) - Z))

    f.add(Func(curb, (wc[0] - RW - 0.2, wc[1] - RW - 0.2, G - 0.6), (wc[0] + RW + 0.2, wc[1] + RW + 0.2, TW + 0.1)), k=0.05)
    f.sub(Torus(np.array([wc[0], wc[1], G + 1.6]), (0, 0, 1), RW + 0.05, g * 1.6), k=0.02)  # bed joint between the courses
    for course, (z0, z1, off) in enumerate(((G - 0.5, G + 1.6, 0.0), (G + 1.6, TW, 0.5))):
        for j in range(11):  # vertical joints, staggered course to course
            a = 2 * math.pi * (j + off + 0.15 * rng.uniform(-1, 1)) / 11
            q = np.array([wc[0] + RW * math.cos(a), wc[1] + RW * math.sin(a), (z0 + z1) / 2])
            f.sub(Box(q, (0.25, g * 1.6, (z1 - z0) / 2), 0.0, rot_matrix(0, 0, math.degrees(a))), k=0.02)
    for j in range(14):  # capstones, each a separate dressed block with a slight tilt
        a = 2 * math.pi * j / 14
        q = np.array([wc[0] + (RW - 0.65) * math.cos(a), wc[1] + (RW - 0.65) * math.sin(a), TW + 0.05 + 0.05 * rng.uniform(-1, 1)])
        f.add(Box(q, (0.72, 0.8, 0.38), 0.12, rot_matrix(rng.uniform(-2, 2), rng.uniform(-2, 2), math.degrees(a))), k=0.02)
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - wc[0]) ** 2 + (Y - wc[1]) ** 2) - (RW - 1.2), np.maximum(Z - (G + 1.4), (G - 0.5) - Z)),
               (wc[0] - RW, wc[1] - RW, G - 0.6), (wc[0] + RW, wc[1] + RW, G + 1.5)), k=0.05)  # dark water plug
    # ---- the well frame: two posts, a crossbeam, a pulley and a rope down the shaft behind her
    yb = wc[1] + 1.6
    for sx in (-1, 1):
        f.add(Box(np.array([sx * 5.1, yb, G + 6.0]), (fm(0.38), fm(0.38), 6.0), 0.06), k=0.05)
        f.add(Box(np.array([sx * 5.1, yb, G + 0.2]), (0.6, 0.6, 0.3), 0.08), k=0.05)  # stone footing
        f.add(Box(np.array([sx * 4.4, yb, G + 11.4]), (0.75, fm(0.3), fm(0.3)), 0.04, rot_matrix(0, sx * 40, 0)), k=0.03)  # knee brace
    f.add(Box(np.array([0, yb, G + 12.2]), (5.8, fm(0.36), fm(0.36)), 0.06), k=0.04)  # crossbeam
    f.add(Box(np.array([0, yb, G + 11.45]), (0.32, fm(0.18), 0.5), 0.05, rot_matrix(0, 0, 90)), k=0.03)  # pulley block
    f.add(Torus(np.array([0, yb, G + 10.95]), (1, 0, 0), 0.45, rf(0.2)), k=0.03)  # pulley wheel
    f.add(Tube([np.array([-0.3, yb, G + 10.95]), np.array([0.3, yb, G + 10.95])], [0.25, 0.25]), k=0.03)  # hub
    rr = rf(0.3)
    _rope(f, np.array([0, yb + 0.5, G + 10.95]), np.array([0, yb + 0.5, G + 4.4]), rr)  # down the shaft
    _rope(f, np.array([0, yb - 0.5, G + 10.95]), np.array([4.75, yb, G + 6.8]), rr)  # tied off to the post
    for z in (6.6, 7.0):
        f.add(Torus(np.array([5.1, yb, G + z]), (0, 0, 1), 0.5, rr), k=0.03)  # lashing
    bh = np.array([0, yb + 0.5, G + 3.6])  # a bucket hanging in the shaft
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - bh[0]) ** 2 + (Y - bh[1]) ** 2) - (0.7 + 0.1 * (Z - bh[2])), np.maximum(Z - (bh[2] + 1.0), (bh[2] - 0.5) - Z)),
               bh - np.array([1.0, 1.0, 0.6]), bh + np.array([1.0, 1.0, 1.1])), k=0.05)
    f.add(Torus(bh + np.array([0, 0, 0.8]), (1, 0, 0), 0.7, rf(0.12)), k=0.02)  # bail handle
    # the lid pushed aside, on the ground at the front right
    lc = np.array([6.2, -3.8, G + 0.4])
    f.add(Box(lc, (2.2, 2.1, fm(0.4)), 0.08, rot_matrix(0, 0, -20)), k=0.03)
    for x in (-1.0, 0.0, 1.0):
        f.add(Box(lc + np.array([x * math.cos(-0.35), x * math.sin(-0.35), 0.45]), (fm(0.3), 2.0, 0.3), 0.05, rot_matrix(0, 0, -20)), k=0.02)  # lid battens
    bk = np.array([-6.0, -3.5, G])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - bk[0]) ** 2 + (Y - bk[1]) ** 2) - (1.1 + 0.12 * (Z - bk[2])), np.maximum(Z - (bk[2] + 2.0), (bk[2] - 0.4) - Z)),
               bk - np.array([1.5, 1.5, 0.5]), bk + np.array([1.5, 1.5, 2.1])), k=0.05)  # bucket
    for z in (0.5, 1.5):
        f.add(Torus(bk + np.array([0, 0, z]), (0, 0, 1), 1.2 + 0.12 * z, config.fdm_pick(0.18, 0.3)), k=0.04)  # hoops
    # ---- Okiku rising waist-up from the shaft: a slender body in a soaked kimono, hips, waist, bust and sloping
    # shoulders, the skirt clinging in long wet folds below a wide obi tied in a drum bow at the back
    c = np.array([wc[0] - 0.3, wc[1] - 0.8])
    tc = np.array([c[0], c[1] - 0.2, G + 7.2])
    E = [Ellipsoid(np.array([c[0], c[1], G + 3.0]), (1.45, 1.15, 2.2)),
         Ellipsoid(np.array([c[0], c[1] - 0.1, G + 5.1]), (1.2, 0.92, 1.1)),
         Ellipsoid(np.array([c[0], c[1] - 0.3, G + 6.5]), (1.35, 1.0, 1.0), rot_matrix(12, 0, 0)),
         Ellipsoid(np.array([c[0], c[1] - 0.45, G + 7.6]), (1.65, 0.9, 0.62), rot_matrix(15, 0, 0))]
    for sx in (-1, 1):
        E.append(Ellipsoid(np.array([c[0] + sx * 0.5, c[1] - 1.0, G + 6.45]), (0.45, 0.4, 0.42)))  # bust

    def body(X, Y, Z):
        d = E[0](X, Y, Z)
        for e in E[1:]:
            d = smin(d, e(X, Y, Z), 0.45)
        ang = np.arctan2(Y - c[1], X - c[0])
        skirt = np.clip((G + 4.7 - Z) / 0.8, 0, 1)
        return d - 0.11 * skirt * np.cos(7 * ang + 1.3 * np.sin(2 * ang) + 0.6 * (Z - G))

    f.add(Func(body, (c[0] - 2.1, c[1] - 2.0, G + 0.8), (c[0] + 2.1, c[1] + 1.7, G + 8.4)), k=0.3)

    def band(rx, ry, z0, hz, dy=-0.1):
        return lambda X, Y, Z: np.maximum((np.sqrt(((X - c[0]) / rx) ** 2 + ((Y - c[1] - dy) / ry) ** 2) - 1) * ry, np.abs(Z - z0) - hz)

    f.add(Func(band(1.3, 1.02, G + 5.0, 0.42), (c[0] - 1.5, c[1] - 1.3, G + 4.4), (c[0] + 1.5, c[1] + 1.1, G + 5.6)), k=0.06)  # obi
    f.add(Func(band(1.36, 1.08, G + 5.0, rf(0.1)), (c[0] - 1.6, c[1] - 1.4, G + 4.7), (c[0] + 1.6, c[1] + 1.2, G + 5.3)), k=0.03)  # obi cord
    f.add(Box(np.array([c[0], c[1] + 1.1, G + 4.95]), (0.85, 0.3, 0.6), 0.22), k=0.12)  # drum bow at the back
    f.add(Box(np.array([c[0], c[1] + 1.3, G + 4.2]), (0.6, fm(0.18), 0.45), 0.15, rot_matrix(-15, 0, 0)), k=0.1)  # its hanging end
    for sx in (-1, 1):  # crossed collar, wearer's left over right, with the under-collar showing
        f.add(Tube(spline([np.array([c[0] + sx * 0.5, c[1] - 0.6, G + 8.15]), np.array([c[0] + sx * 0.35, c[1] - 1.3, G + 7.2]), np.array([c[0] - sx * 0.25, c[1] - 1.2, G + 5.5])], 3),
                   [rf(0.2)] * 7), k=0.06)
        f.add(Tube(spline([np.array([c[0] + sx * 0.42, c[1] - 0.6, G + 8.2]), np.array([c[0] + sx * 0.22, c[1] - 1.32, G + 7.35]), np.array([c[0] - sx * 0.05, c[1] - 1.25, G + 6.5])], 3),
                   [rf(0.12)] * 7), k=0.04)
    # arms in drooping, sodden sleeves: left forearm carries a stack of plates, right lifts one plate
    sh_l = tc + np.array([1.4, -0.2, 0.75])
    el_l = sh_l + np.array([0.7, -0.9, -1.8])
    hd_l = el_l + np.array([-0.3, -1.2, 0.1])
    sh_r = tc + np.array([-1.4, -0.2, 0.75])
    el_r = sh_r + np.array([-0.7, -1.0, -0.6])
    hd_r = el_r + np.array([0.3, -0.8, 1.4])
    for sh, el, hd, sx in ((sh_l, el_l, hd_l, 1), (sh_r, el_r, hd_r, -1)):
        f.add(Tube([sh, el], [0.6, 0.55]), k=0.25)
        f.add(Tube([el, hd], [rf(0.32), rf(0.28)]), k=0.1)
        sl = el + np.array([sx * 0.1, 0.25, -1.1])
        f.add(Ellipsoid(sl, (fm(0.42), 0.85, 1.45)), k=0.3)  # long sleeve hanging heavy and wet
        for dy in (() if config.FDM else (-0.35, 0.3)):
            f.sub(Tube([sl + np.array([sx * 0.4, dy, 0.9]), sl + np.array([sx * 0.42, dy * 1.2, -1.0])], [g, g]), k=0.02)  # drape creases
        f.add(Ellipsoid(hd, (fm(0.3), 0.4, fm(0.2)), rot_matrix(0, 0, 20 * sx)), k=0.08)  # thin hand
    for j in range(4):  # stack of plates on the left forearm and hand
        _plate(f, hd_l + np.array([-0.1, -0.2, 0.6 + 0.72 * j]), (0, 0, 1), 1.05)
    _plate(f, hd_r + np.array([0.1, -0.45, 0.4]), (0, 1, 0.3), 1.1)  # the plate being counted
    for k in range(4):  # thumb and fingers curled over its rim
        f.add(Tube([hd_r + np.array([-0.25 + 0.17 * k, -0.15, 0.1]), hd_r + np.array([-0.25 + 0.17 * k, -0.55, 0.45])], [rf(0.1), rf(0.09)]), k=0.03)
    # bowed head: a pale face and chin glimpsed through a parting in a long fall of wet, clumped hair
    hc = tc + np.array([0, -0.6, 2.3])
    f.add(Tube([tc + np.array([0, -0.2, 1.1]), hc + np.array([0, 0.2, -0.6])], [0.42, 0.38]), k=0.2)
    f.add(Ellipsoid(hc, (0.9, 1.0, 1.12), rot_matrix(20, 0, 0)), k=0.2)
    f.add(Ellipsoid(hc + np.array([0, -0.72, -0.78]), (0.38, 0.3, 0.3)), k=0.12)  # chin
    f.add(Ellipsoid(hc + np.array([0, -0.98, -0.35]), (0.11, 0.12, 0.16)), k=0.05)  # nose tip
    f.sub(Ellipsoid(hc + np.array([0, -0.92, -0.58]), (0.2, 0.1, 0.05 if not config.FDM else 0.08)), k=0.02)  # parted lips
    f.add(Ellipsoid(hc + np.array([0, 0.12, 0.42]), (0.98, 0.98, 0.78), rot_matrix(20, 0, 0)), k=0.12)  # wet hair plastered to the scalp
    for j in range(34):
        a = math.radians(rng.uniform(-162, 162) if j > 3 else (-172, 172, -150, 150)[j])
        d = np.array([math.sin(a), math.cos(a), 0])
        front = math.cos(a) < -0.3
        p = hc + d * 0.88 + np.array([0, 0.05, 0.25 + rng.uniform(0, 0.5)])
        L = rng.uniform(3.2, 5.6) if not front else rng.uniform(2.6, 3.6)
        if front:  # the locks over the face part to either side of the chin
            d = _n(d + np.array([0.6 * np.sign(math.sin(a) + 1e-6), 0, 0]))
        wob = rng.uniform(0, 6)
        ctrl = [p,
                p + d * 0.45 + np.array([0, -0.25 if front else 0.15, -0.8]),
                p + d * (0.55 + 0.15 * math.sin(wob)) + np.array([0.12 * math.sin(wob), -0.35 if front else 0.3, -0.55 * L]),
                p + d * (0.5 + 0.2 * math.sin(wob + 1)) + np.array([0.15 * math.cos(wob), -0.45 if front else 0.4, -L])]
        Q = spline(ctrl, 3)
        r0 = rng.uniform(0.26, 0.38)
        f.add(Tube(Q, [max(rf(0.2), r0 * (1 - 0.55 * i / (len(Q) - 1))) for i in range(len(Q))]), k=0.1)
    HEAD_TOP = float(hc[2] + 1.4 - H)
    # ---- the plates on the curb: four laid on the capstones, one of them cracked
    for j, a in enumerate((-150, -110, -60, 150)):
        r = math.radians(a)
        p = np.array([wc[0] + (RW - 0.65) * math.cos(r), wc[1] + (RW - 0.65) * math.sin(r), TW + 0.95])
        _plate(f, p, (0.15 * math.cos(r), 0.15 * math.sin(r), 1.0), 0.95, crack=(a == -60))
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
    """Top of her head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/okiku.py",
#  "items": [
#   {"id": "detail:okiku", "name": "Okiku", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/okiku.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["counting plates", "ghost", "long wet hair", "well"],
#     "gear": ["plates"],
#     "origin": ["japanese"],
#     "pose": ["rising from a well counting plates"],
#     "race": ["okiku"],
#     "role": ["ghost"]}}
#  ]}
# ///

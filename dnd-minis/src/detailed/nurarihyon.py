"""Nurarihyon, Medium, 25 mm base: the slippery old gentleman of Japanese folklore, sometimes called the supreme
commander of the yokai, a dignified old man with an enormous, elongated, gourd-shaped bald head, in the fine
kimono and haori of a wealthy merchant, who slips into homes in the busy evening hours and sits drinking the
owner's tea and smoking his pipe as if he owned the place. He sits cross-legged on a cushion on the tatami, a
long kiseru pipe in one hand and a teacup in the other, a tea tray at his side.

Built directly as one signed-distance field in the 25 mm frame: a seated old man in a kimono with a crossed
collar, a haori jacket with wide sleeves and a tie cord, an obi, crossed legs under the kimono skirt and tabi
feet; a long, smooth, gourd-shaped bald skull with a wrinkled brow, heavy-lidded eyes, a long nose, a thin
smile, droopy jowls, long earlobes and a wispy beard; a long kiseru pipe with a smoke puff, a teacup; a zabuton
cushion, a tray with a teapot, and an andon lamp.

Base (flagstone): a tatami room floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Nurarihyon", "diam": 25.0, "size": "M", "height": 17.0, "color": (120, 90, 120)}
TAGS = {"category": "monster", "race": "nurarihyon", "creature_type": "fey", "role": "yokai lord",
        "weapons": [], "gear": ["kiseru pipe", "teacup", "teapot"], "armor": "none",
        "features": ["gourd-shaped head", "haori jacket", "old gentleman"],
        "pose": "seated cross-legged on a cushion, pipe and teacup in hand"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _fr(w, hint=(1.0, 0, 0)):
    """Rotation whose local z axis is along w, local x as close to hint as possible."""
    w = _n(w)
    u = np.asarray(hint, float) - np.dot(hint, w) * w
    u = _n(u)
    return np.column_stack([u, np.cross(w, u), w])


def _cyl(c, r, z0, z1):
    return Func(lambda X, Y, Z: np.maximum(np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2) - r, np.maximum(Z - z1, z0 - Z)),
                (c[0] - r - 0.1, c[1] - r - 0.1, z0 - 0.1), (c[0] + r + 0.1, c[1] + r + 0.1, z1 + 0.1))


def build(seed=3131):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 18.0), config.vox(0.075))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- tatami slab with mat borders
    f.add(_cyl((0, 0), R_top - 1.2, G - 0.7, G + 0.5), k=0.1)
    for x in (-3.5, 3.5):
        f.sub(Box(np.array([x, 0, G + 0.5]), (0.25, 11, 0.12 if rf(0.12) == 0.12 else 0.2), 0.05), k=0.03)
    T = G + 0.5
    # ---- zabuton cushion
    f.add(Box(np.array([0, 1.0, T + 0.5]), (3.6, 3.4, 0.55), 0.45), k=0.1)
    S = T + 1.05
    # ---- crossed legs under the kimono skirt, tabi feet
    f.add(Ellipsoid(np.array([0, -0.3, S + 1.0]), (3.6, 2.6, 1.3)), k=0.6)  # lap / crossed legs
    for sx in (-1, 1):
        f.add(Ellipsoid(np.array([sx * 1.6, -1.6, S + 0.6]), (1.6, 1.3, 0.75), rot_matrix(0, 0, sx * 30)), k=0.4)  # knees
        f.add(Ellipsoid(np.array([-sx * 0.9, -2.0, S + 0.5]), (0.95, 0.5, 0.45), rot_matrix(0, 0, sx * 70)), k=0.2)  # tabi foot
    for j in range(5):  # kimono folds over the lap
        x = -2.4 + 1.2 * j
        f.add(Tube([np.array([x, 0.5, S + 2.0]), np.array([x * 1.15, -2.1, S + 1.0])], [0.3, 0.32]), k=0.25)
    # ---- torso in kimono and haori
    tc = np.array([0, 0.8, S + 4.3])
    f.add(Ellipsoid(tc, (2.4, 1.8, 2.8)), k=0.8)
    f.add(Torus(np.array([0, 0.8, S + 2.5]), (0, 0, 1), 2.2, fp(0.45, 0.58)), k=0.3)  # obi
    for sx in (-1, 1):  # crossed kimono collar and haori lapels
        f.add(Tube([tc + np.array([sx * 0.8, -1.2, 2.4]), tc + np.array([-sx * 0.3, -1.85, 0.2]), tc + np.array([-sx * 0.6, -1.9, -1.4])], [0.3, 0.3, 0.3]), k=0.15)
        f.add(Tube([tc + np.array([sx * 1.3, -1.0, 2.3]), tc + np.array([sx * 1.0, -1.85, -0.2]), tc + np.array([sx * 1.1, -1.85, -1.8])], [0.35, 0.35, 0.35]), k=0.15)
    f.add(Tube([tc + np.array([-0.9, -1.95, -0.4]), tc + np.array([0, -2.15, -0.7]), tc + np.array([0.9, -1.95, -0.4])], [0.26, 0.3, 0.26]), k=0.06)  # haori tie cord
    f.add(Sphere(tc + np.array([0, -2.15, -0.75]), 0.33), k=0.05)
    # haori crest (mon) on the back: a raised roundel with a three-leaf device
    mc = tc + np.array([0, 1.66, 1.0])
    f.add(Ellipsoid(mc, (0.85, fp(0.22, 0.32), 0.85)), k=0.08)
    f.sub(Torus(mc + np.array([0, 0.2, 0]), (0, 1, 0), 0.62, fp(0.07, 0.1)), k=0.02)
    for a in (90, 210, 330):
        f.sub(Ellipsoid(mc + np.array([0.28 * math.cos(math.radians(a)), 0.25, 0.28 * math.sin(math.radians(a))]), (0.17, 0.12, 0.17)), k=0.03)
    # a closed folding fan tucked in the obi
    fb, ft = np.array([0.9, -1.45, S + 2.2]), np.array([1.5, -1.85, S + 4.3])
    Rf = _fr(ft - fb, (1.0, 0, 0))
    f.add(Box((fb + ft) / 2, (0.42, fp(0.28, 0.46), np.linalg.norm(ft - fb) / 2), 0.1, Rf), k=0.05)
    f.add(Box(ft - _n(ft - fb) * 0.25, (0.5, fp(0.3, 0.48), 0.25), 0.1, Rf), k=0.05)  # flared head of the closed fan
    if not config.FDM:
        for xo in (-0.18, 0.18):
            f.sub(Box((fb + ft) / 2 + Rf @ np.array([xo, -0.28, 0]), (0.03, 0.05, np.linalg.norm(ft - fb) / 2 - 0.1), 0.01, Rf), k=0.01)  # ribs
    f.add(Sphere(fb + _n(ft - fb) * 0.25 + Rf @ np.array([0, -0.26, 0]), fp(0.18, 0.3)), k=0.03)  # rivet
    # arms in wide haori sleeves hanging in deep folds
    hands = []
    for sx in (-1, 1):
        sh = tc + np.array([sx * 2.2, 0, 1.8])
        el = sh + np.array([sx * 0.9, -1.2, -2.4])
        hd = el + np.array([-sx * 0.5, -1.9, 0.9 if sx > 0 else 0.3])
        wr = hd + np.array([sx * 0.1, 0.5, -0.1])
        f.add(Tube([sh, el], [0.95, 0.85]), k=0.4)
        f.add(Tube([el, wr], [0.85, 0.72]), k=0.3)  # forearm in the sleeve
        fd = wr - el
        Rs = np.column_stack([_n(np.cross(fd, (0, 0, 1))), _n(fd), np.cross(_n(np.cross(fd, (0, 0, 1))), _n(fd))])
        pc = (el + wr) / 2 + np.array([0, 0.15, -0.95])
        f.add(Box(pc, (fp(0.5, 0.6), np.linalg.norm(fd) / 2 + 0.35, 1.0), 0.4, Rs), k=0.35)  # hanging sleeve pouch
        for t_ in (-0.45, 0.35):  # drape folds down the sleeve
            q = pc + Rs @ np.array([sx * 0.45, t_ * np.linalg.norm(fd), 0])
            f.add(Tube([q + np.array([0, 0, 0.85]), q + np.array([0, 0, -0.9])], [fp(0.18, 0.45), fp(0.22, 0.48)]), k=0.2)
        f.add(Torus(wr, _n(fd), 0.72, fp(0.16, 0.3)), k=0.08)  # sleeve opening hem
        hands.append(hd)
    # left hand round the long kiseru pipe
    hl = hands[1]
    dp = _n(np.array([2.0, -1.4, 2.5]))
    p0, p1 = hl - dp * 0.9, hl + dp * 2.4
    f.add(Tube([p0, p1], [fp(0.22, 0.46)] * 2), k=0.05)  # stem
    f.add(Sphere(p0 - dp * 0.1, fp(0.24, 0.46)), k=0.05)  # mouthpiece
    f.add(Tube([p1, p1 + np.array([0.15, -0.2, 0.45])], [0.42, 0.5]), k=0.05)  # bowl
    f.add(Ellipsoid(hl + np.array([0.15, 0.25, -0.05]), (0.45, 0.4, 0.5)), k=0.12)  # palm
    if config.FDM:
        f.add(Sphere(hl, 0.55), k=0.12)  # fist
    else:
        for k_ in range(3):  # fingers wrapped round the stem
            f.add(Torus(hl + dp * (0.42 * (k_ - 1.2)), dp, 0.4, 0.28), k=0.04)
        f.add(Tube([hl + np.array([0.2, 0.0, 0.25]), hl + dp * 0.55 + np.array([0, 0.1, 0.25])], [0.3, 0.29]), k=0.05)  # thumb
    sm = p1 + np.array([0.15, -0.2, 0.75])
    SQ = spline([sm, sm + np.array([0.5, -0.2, 0.8]), sm + np.array([-0.1, -0.3, 1.6]), sm + np.array([0.4, -0.2, 2.3]), sm + np.array([0.9, -0.1, 2.5])], 3)
    f.add(Tube(SQ, np.linspace(0.45, fp(0.3, 0.46), len(SQ)).tolist()), k=0.2)  # a curl of smoke
    # right hand cradling a teacup
    hr = hands[0]
    cb, ct = hr + np.array([0.2, -0.4, 0.3]), hr + np.array([0.25, -0.45, 1.0])
    f.add(Cone(cb, ct, 0.42, 0.55), k=0.05)
    if not config.FDM:
        f.sub(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - ct[0]) ** 2 + (Y - ct[1]) ** 2) - 0.4, np.maximum(Z - ct[2] - 1.0, ct[2] - 0.15 - Z)),
                   ct - 0.6, ct + 1.1), k=0.03)  # tea in the cup
    f.add(Ellipsoid(cb + np.array([-0.1, 0.05, -0.2]), (0.55, 0.5, 0.3)), k=0.1)  # palm under the cup
    if not config.FDM:
        for phi in (-35, 5, 45):
            dr = np.array([-math.cos(math.radians(phi)), math.sin(math.radians(phi)), 0])
            f.add(Tube([cb + dr * 0.45 + np.array([0, 0, -0.05]), cb + dr * 0.55 + np.array([0, 0, 0.45])], [0.29, 0.28]), k=0.04)  # fingers up the cup
        f.add(Tube([cb + np.array([0.45, -0.2, -0.05]), cb + np.array([0.6, -0.25, 0.4])], [0.3, 0.29]), k=0.04)  # thumb
    # ---- the great gourd-shaped bald head
    nb = tc + np.array([0, -0.6, 2.6])
    f.add(Tube([tc + np.array([0, -0.2, 2.0]), nb + np.array([0, 0, 0.5])], [0.9, 0.8]), k=0.4)
    fc = nb + np.array([0, -0.4, 1.4])
    f.add(Ellipsoid(fc, (1.55, 1.4, 1.55)), k=0.3)  # face
    dk = _n(np.array([0, 0.9, 1.6]))
    Rk = _fr(dk)
    f.add(Ellipsoid(fc + dk * 1.9 + np.array([0, 0.25, 0]), (1.8, 1.8, 2.1), Rk), k=0.5)  # lower bulb of the gourd skull
    up = fc + dk * 4.7
    f.add(Ellipsoid(up, (1.55, 1.55, 1.75), Rk), k=0.9)  # upper bulb, past a slight waist
    if not config.FDM:
        for z in (0.7, 0.98):  # wrinkled brow
            f.add(Tube([fc + np.array([-1.0, -0.95, z]), fc + np.array([0, -1.12, z + 0.1]), fc + np.array([1.0, -0.95, z])], [0.2] * 3), k=0.08)
    else:
        f.add(Tube([fc + np.array([-0.9, -1.0, 0.85]), fc + np.array([0, -1.2, 0.95]), fc + np.array([0.9, -1.0, 0.85])], [0.42] * 3), k=0.15)
    for sx in (-1, 1):
        e = fc + np.array([sx * 0.55, -1.27, 0.18])
        f.add(Ellipsoid(e, (0.4, 0.2, fp(0.15, 0.24)), rot_matrix(0, -sx * 10, 0)), k=0.05)  # heavy, half-closed lids
        if not config.FDM:
            f.sub(Ellipsoid(e + np.array([0, -0.12, -0.13]), (0.3, 0.1, 0.05), rot_matrix(0, -sx * 10, 0)), k=0.02)  # sly slit of an eye
        f.add(Tube([fc + np.array([sx * 0.2, -1.33, 0.48]), fc + np.array([sx * 0.8, -1.2, 0.52]), fc + np.array([sx * 1.45, -0.75, 0.05])],
                   [fp(0.18, 0.44), fp(0.18, 0.44), fp(0.13, 0.4)]), k=0.08)  # long drooping eyebrows
        f.add(Ellipsoid(fc + np.array([sx * 1.5, -0.1, -0.25]), (fp(0.3, 0.46), 0.45, 0.9)), k=0.12)  # long earlobes
        f.add(Ellipsoid(fc + np.array([sx * 0.8, -0.95, -0.8]), (0.5, 0.4, 0.55)), k=0.2)  # droopy jowls
        f.add(Sphere(fc + np.array([sx * 0.72, -1.18, -0.42]), 0.33), k=0.15)  # smiling cheeks
    f.add(Cone(fc + np.array([0, -1.32, 0.25]), fc + np.array([0, -1.95, -0.45]), 0.33, rf(0.3)), k=0.12)  # long nose
    f.add(Sphere(fc + np.array([0, -1.92, -0.42]), 0.34), k=0.08)
    sl = [fc + np.array([-0.62, -1.36, -0.88]), fc + np.array([-0.15, -1.52, -0.92]), fc + np.array([0.3, -1.5, -0.82]), fc + np.array([0.7, -1.38, -0.5])]
    f.add(Ellipsoid(fc + np.array([0.05, -1.3, -0.74]), (0.7, 0.3, 0.22)), k=0.12)  # upper lip
    f.add(Ellipsoid(fc + np.array([0.05, -1.28, -1.08]), (0.6, 0.28, 0.2)), k=0.12)  # lower lip
    f.sub(Tube(spline(sl, 3), [fp(0.1, 0.14)] * 10), k=0.03)  # a sly, lopsided smile, one corner hitched up
    f.add(Tube([fc + np.array([0.62, -1.3, -0.1]), fc + np.array([0.85, -1.25, -0.5]), fc + np.array([0.78, -1.22, -0.85])], [fp(0.13, 0.4)] * 3), k=0.08)  # smile crease
    for x in (-0.22, 0.22):  # thin wisps of beard from the chin
        f.add(Cone(fc + np.array([x, -1.05, -1.45]), fc + np.array([x * 1.4, -1.3, -2.7]), fp(0.28, 0.48), rf(0.22)), k=0.12)
    HEAD_TOP = float(up[2] + 1.75 - H)
    # ---- tea tray with a teapot, and an andon lamp
    tr = np.array([5.4, -3.6, T])
    f.add(Box(tr + np.array([0, 0, 0.35]), (2.0, 1.6, fp(0.35, 0.46)), 0.1), k=0.05)
    f.add(Ellipsoid(tr + np.array([0.2, 0.2, 1.5]), (0.95, 0.95, 0.85)), k=0.1)  # teapot
    f.add(Cone(tr + np.array([-0.6, 0.0, 1.5]), tr + np.array([-1.3, -0.3, 2.0]), fp(0.3, 0.46), rf(0.25)), k=0.05)  # spout
    f.add(Torus(tr + np.array([1.05, 0.2, 1.6]), (0, 1, 0), 0.4, fp(0.15, 0.46)), k=0.04)  # handle
    f.add(Sphere(tr + np.array([0.2, 0.2, 2.45]), 0.3), k=0.04)  # lid knob
    f.add(Cone(tr + np.array([-1.0, 0.8, 0.7]), tr + np.array([-1.0, 0.8, 1.35]), 0.42, 0.55), k=0.04)  # second cup
    ac = np.array([-6.0, 4.5])
    for (dx, dy) in ((-0.9, -0.9), (0.9, -0.9), (-0.9, 0.9), (0.9, 0.9)):
        f.add(Box(np.array([ac[0] + dx, ac[1] + dy, T + 3.4]), (fp(0.25, 0.46), fp(0.25, 0.46), 3.4), 0.05), k=0.03)  # lamp frame posts
    f.add(Box(np.array([ac[0], ac[1], T + 4.6]), (0.95, 0.95, 1.8), 0.08), k=0.05)  # paper box
    if not config.FDM:
        for ax_, sg in ((0, -1), (0, 1), (1, -1), (1, 1)):  # lattice (kumiko) over the paper panels: recessed panes
            n = np.zeros(3)
            n[ax_] = sg
            tdir = np.array([0, 1.0, 0]) if ax_ == 0 else np.array([1.0, 0, 0])
            pc = np.array([ac[0], ac[1], T + 4.6]) + n * 0.95
            f.sub(Box(pc, np.abs(n) * 0.09 + tdir * 0.05 + np.array([0, 0, 1.7]), 0.01), k=0.01)  # lattice lines grooved into the paper
            for zz in (-0.9, 0.0, 0.9):
                f.sub(Box(pc + np.array([0, 0, zz]), np.abs(n) * 0.09 + tdir * 0.85 + np.array([0, 0, 0.05]), 0.01), k=0.01)
    for z in (T + 2.7, T + 6.5):
        f.add(Box(np.array([ac[0], ac[1], z]), (1.15, 1.15, fp(0.25, 0.46)), 0.05), k=0.03)
    hq = [np.array([ac[0] - 0.95, ac[1], T + 6.6]), np.array([ac[0] - 0.75, ac[1], T + 7.6]), np.array([ac[0] + 0.75, ac[1], T + 7.6]), np.array([ac[0] + 0.95, ac[1], T + 6.6])]
    f.add(Tube(spline(hq, 3), [fp(0.18, 0.46)] * 10), k=0.05)  # carrying handle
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
    """Top of his gourd head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nurarihyon.py",
#  "items": [
#   {"id": "detail:nurarihyon", "name": "Nurarihyon", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/nurarihyon.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["gourd-shaped head", "haori jacket", "old gentleman"],
#     "gear": ["kiseru pipe", "teacup", "teapot"],
#     "origin": ["japanese"],
#     "pose": ["seated cross-legged on a cushion, pipe and teacup in hand"],
#     "race": ["nurarihyon"],
#     "role": ["yokai lord"]}}
#  ]}
# ///

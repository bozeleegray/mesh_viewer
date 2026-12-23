"""Okiku, Medium, 25 mm base: the plate-counting ghost of the Bancho Sarayashiki ghost story, a servant girl thrown
down a well after being falsely blamed for losing one of her master's ten precious plates, who rises from the well
each night counting "one... two..." up to nine, then shrieks at the missing tenth. She rises from the well mouth
waist-up, pale and drooping, long wet hair hanging over her face, one hand holding a stack of plates, the other
lifting a single plate to count it, nine plates scattered and stacked on the well curb.

Built directly as one signed-distance field in the 25 mm frame: a round stone well curb with fitted blocks and a
rim, a wooden lid pushed aside, a bucket; Okiku rising from the shaft: a drooping kimono with wide sleeves, a long
fall of wet hair over her bowed face, thin hands, a stack of plates on one forearm and one plate held up; plates on
the curb.

Base (flagstone): a samurai mansion garden.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, frame, rot_matrix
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


def _plate(f, c, n, r=1.0, gap=None, k=0.08):
    """A plate centred c with normal n: a 0.6 mm slab with a raised rim on top and a foot ring underneath. gap =
    (angle, half-width) in degrees cuts a missing wedge (the broken tenth plate)."""
    c = np.asarray(c, float)
    u, v, w = frame(n)

    def d(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        h = dx * w[0] + dy * w[1] + dz * w[2]
        a = dx * u[0] + dy * u[1] + dz * u[2]
        b = dx * v[0] + dy * v[1] + dz * v[2]
        rho = np.sqrt(a * a + b * b)
        slab = np.maximum(np.abs(h) - 0.36, rho - (r - 0.05))
        rim = np.sqrt((rho - (r - 0.24)) ** 2 + (h - 0.24) ** 2) - 0.25
        foot = np.maximum(rho - (0.55 * r + 0.1), np.abs(h + 0.36) - 0.18) - 0.06  # solid foot: no trapped pocket
        out = np.minimum(np.minimum(slab, rim), foot)
        if gap is not None:
            g0, gw = math.radians(gap[0]), math.radians(gap[1])
            th = np.arctan2(b, a) - g0
            th = np.abs((th + np.pi) % (2 * np.pi) - np.pi)
            jag = 0.12 * np.sin(rho * 9.0)  # broken edge, not a clean cut
            cut = (th - gw) * np.maximum(rho, 0.3) + jag
            out = np.maximum(out, -cut)
        return out

    f.add(Func(d, c - r - 0.6, c + r + 0.6), k=k)


def _shard(f, c, ang, r=0.75):
    """The missing wedge of the broken plate, lying flat."""
    c = np.asarray(c, float)
    a0 = math.radians(ang)

    def d(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        rho = np.sqrt(dx * dx + dy * dy)
        th = np.abs(((np.arctan2(dy, dx) - a0) + np.pi) % (2 * np.pi) - np.pi)
        wedge = np.maximum((th - 0.42) * np.maximum(rho, 0.3), 0.25 - rho)
        return np.maximum(np.maximum(np.abs(dz) - 0.36, rho - r), wedge)

    f.add(Func(d, c - r - 0.4, c + r + 0.4), k=0.05)


def build(seed=11717):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 16.0), config.vox(0.068))
    G = H + 0.2
    # ---- round well curb of fitted stone blocks in two staggered courses, capped by flat coping stones
    wc = np.array([0.0, 1.5])
    RW, TC = 4.6, G + 1.6            # outer radius, top of the lower course
    TW = G + 2.9                     # top of the upper course / underside of the coping
    TOP = TW + 0.7                   # top of the coping
    NB = 11
    bump = rng.uniform(-0.1, 0.1, (2, NB))

    def curb(X, Y, Z):
        dx, dy = X - wc[0], Y - wc[1]
        r = np.sqrt(dx * dx + dy * dy)
        th = np.arctan2(dy, dx) % (2 * np.pi)
        course = (Z > TC).astype(int)
        s = th / (2 * np.pi) * NB + 0.5 * course
        bi = np.floor(s).astype(int) % NB
        ro = RW + bump[course, bi]
        body = np.maximum(np.maximum(r - ro, (RW - 1.3) - r), np.maximum(Z - TW, (G - 0.5) - Z))
        fr = s - np.floor(s)
        joint = np.minimum(fr, 1 - fr) * (2 * np.pi * RW / NB)       # arc distance to the nearest vertical joint
        bed = np.abs(Z - TC)                                         # bed joint between the courses
        groove = np.minimum(joint, bed) - 0.14
        return np.maximum(body, -np.maximum(groove, (ro - 0.28) - r))

    f.add(Func(curb, (wc[0] - RW - 0.3, wc[1] - RW - 0.3, G - 0.6), (wc[0] + RW + 0.3, wc[1] + RW + 0.3, TW + 0.1)), k=0.0)
    NC = 8

    def coping(X, Y, Z):
        dx, dy = X - wc[0], Y - wc[1]
        r = np.sqrt(dx * dx + dy * dy)
        th = (np.arctan2(dy, dx) + 0.2) % (2 * np.pi)
        s = th / (2 * np.pi) * NC
        fr = s - np.floor(s)
        joint = np.minimum(fr, 1 - fr) * (2 * np.pi * (RW - 0.5) / NC) - 0.13
        slab = np.maximum(np.maximum(r - (RW + 0.2), (RW - 1.35) - r), np.maximum(Z - TOP, (TW - 0.05) - Z))
        return np.maximum(slab, -np.maximum(joint, (TOP - 0.25) - Z))

    f.add(Func(coping, (wc[0] - RW - 0.4, wc[1] - RW - 0.4, TW - 0.2), (wc[0] + RW + 0.4, wc[1] + RW + 0.4, TOP + 0.1)), k=0.0)
    WZ = G + 1.4
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - wc[0]) ** 2 + (Y - wc[1]) ** 2) - (RW - 1.2), np.maximum(Z - WZ, (G - 0.5) - Z)),
               (wc[0] - RW, wc[1] - RW, G - 0.6), (wc[0] + RW, wc[1] + RW, WZ + 0.1)), k=0.05)  # dark water
    # ---- well frame: two posts, a crossbeam with a pulley, the rope running down into the shaft
    PZ = G + 13.2
    for sx in (-1, 1):
        px = np.array([wc[0] + sx * 5.05, wc[1] + 0.4])
        f.add(Box(np.array([px[0], px[1], (G - 0.3 + PZ) / 2]), (0.48, 0.48, (PZ - G + 0.3) / 2), 0.1), k=0.05)
        for z in np.arange(G + 1.0, PZ - 0.5, 1.6):  # adze facets on the posts
            f.sub(Box(np.array([px[0] - sx * 0.5, px[1], z + rng.uniform(-0.2, 0.2)]), (0.07, 0.5, 0.45), 0.05), k=0.04)
        f.add(Box(np.array([px[0], px[1], G + 0.15]), (0.8, 0.8, 0.3), 0.1), k=0.08)  # foundation stone
    f.add(Box(np.array([wc[0], wc[1] + 0.4, PZ + 0.3]), (6.0, 0.45, 0.45), 0.12), k=0.06)  # crossbeam
    for sx in (-1, 1):  # beam ends cut on a slant
        f.sub(Box(np.array([wc[0] + sx * 6.3, wc[1] + 0.4, PZ + 0.9]), (0.6, 0.8, 0.5), 0.0, rot_matrix(0, -sx * 35, 0)), k=0.0)
    pc = np.array([wc[0] + 2.7, wc[1] + 0.4, PZ - 0.95])
    f.add(Box(np.array([pc[0], pc[1], PZ - 0.35]), (0.5, 0.4, 0.4), 0.08), k=0.05)  # pulley block
    f.add(Torus(pc, (0, 1, 0), 0.7, 0.3), k=0.05)  # pulley wheel
    f.add(Cone(pc - np.array([0, 0.33, 0]), pc + np.array([0, 0.33, 0]), 0.55), k=0.04)
    f.sub(Torus(pc, (0, 1, 0), 1.02, 0.13), k=0.02)  # rope groove
    rope_r = 0.3
    Qa = [pc + np.array([-0.98, 0, 0]), pc + np.array([-1.0, 0.05, -3.0]), np.array([pc[0] - 1.05, pc[1] + 0.1, G + 6.0]),
          np.array([pc[0] - 1.0, pc[1], WZ - 0.3])]
    f.add(Tube(spline(Qa, 4), [rope_r] * (3 * 4 + 1)), k=0.05)  # rope down into the water
    Qb = [pc + np.array([0.98, 0, 0]), pc + np.array([1.2, 0.05, -2.6]), np.array([wc[0] + 4.3, wc[1] + 0.05, G + 5.5]),
          np.array([wc[0] + 4.55, wc[1] + 0.25, G + 4.2])]
    f.add(Tube(spline(Qb, 4), [rope_r] * (3 * 4 + 1)), k=0.05)  # rope tied off at the right post
    lp = np.array([wc[0] + 5.05, wc[1] + 0.4, G + 4.2])
    f.add(Torus(lp, (0, 0, 1), 0.62, 0.22), k=0.05)  # lashing round the post
    f.add(Torus(lp + np.array([0, 0, 0.45]), (0, 0, 1), 0.62, 0.22), k=0.05)
    for j in range(5):  # rope twist
        z = WZ + 0.9 + 1.7 * j
        if z < PZ - 3.5:
            f.sub(Torus(np.array([pc[0] - 1.02, pc[1], z]), (0.25, 0, 1), rope_r + 0.06, 0.07), k=0.01)
    # ---- the pushed-aside well lid and a bucket with staves, hoops and a handle
    f.add(Box(np.array([wc[0] + 4.6, wc[1] - 4.6, G + 0.4]), (2.4, 2.2, 0.4), 0.08, rot_matrix(0, 0, -30)), k=0.03)
    for x in (-1.1, 0.0, 1.1):
        o = np.array([x * math.cos(math.radians(-30)), x * math.sin(math.radians(-30)), 0])
        f.sub(Box(np.array([wc[0] + 4.6, wc[1] - 4.6, G + 0.8]) + o * 0.5 + np.array([0.27, 0.47, 0]) * x, (0.06, 2.5, 0.12), 0.0,
                  rot_matrix(0, 0, -30)), k=0.0)  # board joints
    for y in (-1.2, 1.2):
        o = np.array([-y * math.sin(math.radians(-30)), y * math.cos(math.radians(-30)), 0])
        f.add(Box(np.array([wc[0] + 4.6, wc[1] - 4.6, G + 0.88]) + o, (2.2, 0.28, 0.16), 0.05, rot_matrix(0, 0, -30)), k=0.02)  # battens
    bk = np.array([-6.0, -3.5, G])

    def bucket(X, Y, Z):
        dx, dy = X - bk[0], Y - bk[1]
        r = np.sqrt(dx * dx + dy * dy)
        th = np.arctan2(dy, dx)
        stave = 0.05 * np.abs(np.sin(th * 7))
        rr = 1.1 + 0.12 * (Z - bk[2]) - stave
        return np.maximum(np.maximum(r - rr, np.maximum(Z - (bk[2] + 2.0), (bk[2] - 0.4) - Z)),
                          -np.maximum(r - (rr - 0.6), (bk[2] + 1.6) - Z))

    f.add(Func(bucket, bk - np.array([1.6, 1.6, 0.5]), bk + np.array([1.6, 1.6, 2.1])), k=0.03)
    for z in (0.45, 1.5):
        f.add(Torus(bk + np.array([0, 0, z]), (0, 0, 1), 1.12 + 0.12 * z, 0.17), k=0.02)
    hq = [bk + np.array([-1.3, 0, 1.75]), bk + np.array([-1.1, 0.3, 2.9]), bk + np.array([0, 0.45, 3.4]),
          bk + np.array([1.1, 0.3, 2.9]), bk + np.array([1.3, 0, 1.75])]
    f.add(Tube(spline(hq, 4), [0.26] * 17), k=0.04)  # rope handle
    # ---- Okiku rising waist-up from the shaft
    c = np.array([wc[0] - 0.3, wc[1] - 0.8])
    ZW, ZO = G + 6.0, G + 6.8        # waist (top of the obi), bottom of the obi

    def kimono(X, Y, Z):
        """The wet kimono below the obi: a slightly flaring elliptic column with irregular vertical folds that cling
        and drip, and a crossed front overlap (left over right)."""
        dx, dy = X - c[0], Y - c[1]
        t = np.clip((ZO - Z) / (ZO - WZ), 0, 1.2)
        ax, ay = 1.55 + 0.45 * t, 1.25 + 0.35 * t
        th = np.arctan2(dy / ay, dx / ax)
        rho = np.sqrt((dx / ax) ** 2 + (dy / ay) ** 2)
        fold = 0.07 * np.sin(7 * th + 0.6 * np.sin(3 * th) + 0.5 * Z) + 0.04 * np.sin(13 * th - 0.9 * Z)
        overlap = 0.05 * np.clip(np.sin(th + 1.2) * 4, 0, 1) * (th > -1.9)  # front panel edge
        d = (rho - 1.0 - fold - overlap) * min(1.25, 1.55)
        return np.maximum(d, np.maximum(Z - (ZO + 0.2), (WZ - 0.4) - Z))

    f.add(Func(kimono, (c[0] - 2.4, c[1] - 2.0, WZ - 0.5), (c[0] + 2.4, c[1] + 2.0, ZO + 0.3)), k=0.0)
    for j in range(3):  # ripples spreading from her in the water
        f.add(Torus(np.array([c[0], c[1], WZ - 0.05]), (0, 0, 1), 2.15 + 0.55 * j, 0.16 - 0.02 * j), k=0.06)
    # torso, shoulders and a stooped neck
    tc = np.array([c[0], c[1] - 0.15, ZO + 1.55])
    f.add(Ellipsoid(tc, (1.35, 0.95, 1.65), rot_matrix(12, 0, 0)), k=0.35)
    sh_l = tc + np.array([1.2, 0.05, 0.95])
    sh_r = tc + np.array([-1.2, 0.05, 0.95])
    for s in (sh_l, sh_r):
        f.add(Ellipsoid(s + np.array([0, 0, -0.1]), (0.7, 0.62, 0.55)), k=0.4)
    # obi: a broad sash band with an edge cord, tied in a drooping knot at her back
    def _obi_d(X, Y):
        dx, dy = X - c[0], Y - (c[1] - 0.1)
        return (np.sqrt((dx / 1.62) ** 2 + (dy / 1.3) ** 2) - 1.0) * 1.3

    def obi(X, Y, Z):
        return np.maximum(_obi_d(X, Y), np.abs(Z - (ZO - 0.3 + 0.75)) - 0.75)

    f.add(Func(obi, (c[0] - 2.2, c[1] - 1.9, ZO - 0.4), (c[0] + 2.2, c[1] + 1.9, ZO + 1.6)), k=0.12)
    for z in (ZO - 0.25, ZO + 1.15):
        f.sub(Func(lambda X, Y, Z, z=z: np.maximum(np.abs(Z - z) - 0.07, np.maximum(-0.12 - _obi_d(X, Y), _obi_d(X, Y) - 0.3)),
                   (c[0] - 2.3, c[1] - 2.0, z - 0.2), (c[0] + 2.3, c[1] + 2.0, z + 0.2)), k=0.02)  # edges of the sash
    f.add(Torus(np.array([c[0], c[1] - 0.1, ZO + 0.45]), (0, 0, 1), 1.48, 0.14), k=0.04)  # obijime cord
    kb = np.array([c[0], c[1] + 1.35, ZO + 0.6])
    f.add(Ellipsoid(kb, (0.55, 0.45, 0.5)), k=0.15)  # knot
    for sx in (-1, 1):
        f.add(Ellipsoid(kb + np.array([sx * 0.75, 0.05, 0.15]), (0.7, 0.3, 0.42), rot_matrix(0, sx * 20, 0)), k=0.12)  # loops
    f.add(Box(kb + np.array([0.1, 0.12, -1.0]), (0.42, 0.22, 0.85), 0.15, rot_matrix(-8, 0, 4)), k=0.12)  # hanging tail
    # crossed collar (left over right) with the under-collar showing
    for off, rr in ((0.0, 0.2), (0.12, 0.16)):
        for sx in (-1, 1):
            a = tc + np.array([sx * (0.55 - off), -0.55, 1.45])
            b = tc + np.array([-sx * 0.25, -1.08 + off * 0.3, -0.05 - off * 2])
            f.add(Tube([a, (a + b) / 2 + np.array([0, -0.18, 0]), b], [rr, rr, rr]), k=0.06)
    f.add(Tube([tc + np.array([-0.55, -0.45, 1.5]), tc + np.array([0, 0.35, 1.85]), tc + np.array([0.55, -0.45, 1.5])], [0.22, 0.24, 0.22]), k=0.08)  # collar back
    # arms in wide drooping sleeves: left forearm carries a stack of plates, right lifts one plate to count it
    el_l = sh_l + np.array([0.55, -1.0, -1.35])
    hd_l = el_l + np.array([-0.55, -1.25, 0.15])
    el_r = sh_r + np.array([-0.7, -1.0, -0.7])
    hd_r = el_r + np.array([0.3, -0.8, 1.5])
    for sh, el, hd, sx in ((sh_l, el_l, hd_l, 1), (sh_r, el_r, hd_r, -1)):
        f.add(Tube([sh, el], [0.55, 0.5]), k=0.25)
        f.add(Tube([el, el + 0.75 * (hd - el)], [0.5, 0.42]), k=0.12)  # sleeve over the forearm
        # tamoto: the sleeve bag hanging below the forearm, wet and clinging, with a soaked drip tip
        sb = el + 0.45 * (hd - el) + np.array([sx * 0.15, 0.35, -0.95])
        f.add(Box(sb, (0.42, 0.75, 1.05), 0.36, rot_matrix(8, -sx * 6, 0)), k=0.3)
        f.add(Cone(sb + np.array([0, 0.2, -0.9]), sb + np.array([0, 0.35, -1.6]), 0.34, 0.3), k=0.2)
        f.add(Torus(el + 0.75 * (hd - el), hd - el, 0.42, 0.12), k=0.05)  # cuff
        f.add(Tube([el + 0.72 * (hd - el), hd], [0.24, 0.22]), k=0.06)  # thin pale wrist
        f.add(Ellipsoid(hd, (0.32, 0.36, 0.22)), k=0.08)
    for i in range(4):  # left fingers curl up round the stack
        f.add(Tube([hd_l + np.array([-0.2 + 0.13 * i, -0.15, 0.05]), hd_l + np.array([-0.45 + 0.13 * i, -0.65, 0.35])], [config.fdm_pick(0.13, 0.2), config.fdm_pick(0.12, 0.2)]), k=0.05)
    for j in range(4):  # the stack of plates, clearly separated by their foot rings
        _plate(f, hd_l + np.array([-0.15 + 0.06 * (j % 2), -0.35, 0.6 + 0.84 * j]), (0.03 * (j % 2), 0, 1), 1.25, k=0.05)
    pr = hd_r + np.array([0.1, -0.45, 0.5])
    _plate(f, pr, (0, 1, 0.3), 1.3)  # the plate being counted
    for i in range(3):
        f.add(Tube([hd_r + np.array([-0.15 + 0.15 * i, -0.1, 0.1]), pr + np.array([-0.3 + 0.2 * i, 0.15, -0.6])], [config.fdm_pick(0.13, 0.2), config.fdm_pick(0.12, 0.2)]), k=0.05)
    f.add(Tube([hd_r + np.array([0.3, -0.1, 0.0]), pr + np.array([0.65, -0.35, -0.3])], [config.fdm_pick(0.14, 0.2), config.fdm_pick(0.13, 0.2)]), k=0.05)  # thumb on the front
    # bowed head: a pale chin and lips glimpsed through a parting in the long wet hair
    hc = tc + np.array([0, -0.75, 2.25])
    f.add(Tube([tc + np.array([0, -0.2, 1.4]), hc + np.array([0, 0.25, -0.65])], [0.36, 0.33]), k=0.2)
    f.add(Ellipsoid(hc, (0.86, 0.95, 1.08), rot_matrix(24, 0, 0)), k=0.2)
    f.add(Ellipsoid(hc + np.array([0, -0.62, -0.72]), (0.4, 0.34, 0.3)), k=0.25)  # chin
    f.sub(Ellipsoid(hc + np.array([0, -0.94, -0.42]), (0.26, 0.1, 0.06)), k=0.04)  # parted lips
    f.add(Ellipsoid(hc + np.array([0, 0.12, 0.42]), (1.0, 0.95, 0.8)), k=0.15)  # crown of hair
    f.sub(Tube([hc + np.array([0, -0.75, 0.75]), hc + np.array([0, 0.2, 1.25]), hc + np.array([0, 0.9, 0.85])], [0.07, 0.08, 0.07]), k=0.04)  # centre parting
    nstr = 34
    for j in range(nstr):
        a = math.radians(-172 + 344 * j / (nstr - 1)) + rng.uniform(-0.05, 0.05)
        if abs(a) > math.radians(162):
            continue  # the parting over her face
        d = np.array([math.sin(a), math.cos(a), 0])
        p = hc + d * 0.8 + np.array([0, 0.1, 0.62]) + rng.uniform(-0.08, 0.08, 3)
        front = abs(a) > math.radians(105)
        L = (3.6 if front else 4.6) + rng.uniform(-0.7, 0.9)
        out = 0.55 + rng.uniform(-0.1, 0.15)
        wav = rng.uniform(-0.25, 0.25, 3)
        Q = [p, p + d * out + np.array([0, -0.35 if front else 0.15, -0.9]),
             p + d * (out + 0.15) + np.array([wav[0], (-0.6 if front else 0.35) + wav[1], -0.45 * L]),
             p + d * (out + 0.05) + np.array([wav[2], (-0.55 if front else 0.45), -0.75 * L]),
             p + d * (out - 0.1) + np.array([-wav[0], (-0.45 if front else 0.5) - wav[1], -L])]
        Q = spline(Q, 3)
        rs = list(np.linspace(0.34, 0.3, len(Q)))
        f.add(Tube(Q, rs), k=0.09)
    HEAD_TOP = float(hc[2] + 1.4 - H)
    # ---- plates on the well curb: four whole, stacked two and two, and the broken tenth with its shard
    for a, n in ((-150, 1), (-112, 2), (-62, 1), (152, 2)):
        rr = math.radians(a)
        p = np.array([wc[0] + (RW - 0.7) * math.cos(rr), wc[1] + (RW - 0.7) * math.sin(rr), TOP + 0.56])
        for k in range(n):
            _plate(f, p + np.array([0.08 * k, -0.05 * k, 0.82 * k]), (0.08 * math.cos(rr), 0.08 * math.sin(rr), 1.0), 1.12, k=0.05)
    rr = math.radians(-20)
    pb = np.array([wc[0] + (RW - 0.7) * math.cos(rr), wc[1] + (RW - 0.7) * math.sin(rr), TOP + 0.56])
    _plate(f, pb, (0, 0, 1), 1.12, gap=(200, 28), k=0.05)
    _shard(f, np.array([wc[0] + 4.7, wc[1] - 1.9, G - 0.05]), 60, 0.8)  # the missing piece on the ground
    if config.FDM:
        # FDM (0.4 mm nozzle): grow every surface by 0.2 mm so the 0.6 mm rope, hair strands, plate slabs and rims
        # reach 1.0 mm; the joint grooves are 0.28 mm wide and close up, the blocks still read from their bumps.
        f.d = (f.d - 0.2).astype(np.float32)
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), [(round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in parts if p.volume() < 20])
        big = [p for p in parts if p.volume() > 1.0 or (p.volume() > 0.05 and p.bounding_box()[2] < H + 0.3)]  # keep the shard
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of her head above the base top."""
    return HEAD_TOP

"""Ao-andon, Medium, 25 mm base: the blue lantern spirit of Japanese folklore. At the end of a night of
telling a hundred ghost stories (hyakumonogatari), with a candle put out after each and the last lamp
shaded in blue paper, Ao-andon appears: a woman in a white kimono with long, wild black hair, horns, blackened
teeth and long nails, glowing blue. She stands beside the blue-papered andon lamp on the tatami, one
clawed hand reaching toward the viewer, her hair streaming, the burnt-out candles of the evening on a tray at
her feet.

Built directly as one signed-distance field in the 25 mm frame: a white kimono (Dress) with a dark obi, an
obi-jime cord and a drum knot at the back, a crossed collar (left over right) with the white under-collar showing
in the V; a wide sleeve on each arm with draped folds; the reaching arm's sleeve opening shows a thin, bony bare
forearm (ulna ridge, wrist knob), a wrist bent down and five splayed, clawed fingers with long nails; the other
hand hooks its fingers over the lamp's top rail. The gaunt face has sunken eyes, long eyebrows sweeping down the
temples, a wide gaping mouth with rows of blackened teeth, and short, thick, ringed oni horns rising from the
hairline; the hair is a full mass with long locks of tangled strands streaming down her back and strands framing
the face over the shoulders. The andon is a single tall paper box (hollow, open at the top) on four legs with a
low shelf, a fine lattice recessed into the paper and a torn panel at the front through which the oil dish, wick
and flame on the inner shelf show; a tray of snuffed candles; two tatami mats with cloth borders and a fine woven
grain that runs the other way on the second mat.

FDM: every surface grows by 0.2 mm before the fine cuts (eyes, mouth, teeth, lattice, tear, grain), which are
re-sized for FDM (a plain eye pit, four wider teeth, a 2 x 4 lattice of 1 mm bars, a 1.25 mm grain pitch, no slit
between the mats).

Base (flagstone): tatami floor laid over the base top.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Ao-andon", "diam": 25.0, "size": "M", "height": 18.0, "color": (170, 196, 214)}
TAGS = {"category": "monster", "race": "ao-andon", "creature_type": "undead", "role": "haunt",
        "weapons": [], "gear": ["andon lamp", "candles"], "armor": "none",
        "features": ["horns", "blackened teeth", "long nails", "wild hair", "white kimono"],
        "pose": "standing by an andon lamp, one clawed hand reaching out"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _grooves(f, a_lo, a_hi, pitch, o_lo, o_hi, along_y, z, gw, gd, keep_out):
    """Woven tatami grain: grooves across one mat, each split round the keep-out intervals (figure, lamp)."""
    for a in np.arange(a_lo, a_hi, pitch):
        segs = [(o_lo, o_hi)]
        for (c_a, c_o, r) in keep_out:
            if abs(a - c_a) < r:
                h = math.sqrt(r * r - (a - c_a) ** 2)
                nxt = []
                for (l0, l1) in segs:
                    if c_o - h > l0:
                        nxt.append((l0, min(l1, c_o - h)))
                    if c_o + h < l1:
                        nxt.append((max(l0, c_o + h), l1))
                segs = nxt
        for (l0, l1) in segs:
            if l1 - l0 < 0.3:
                continue
            m = (l0 + l1) / 2
            if along_y:
                f.sub(Box(np.array([a, m, z]), np.array([gw, (l1 - l0) / 2, gd]), 0.0), k=0.0)
            else:
                f.sub(Box(np.array([m, a, z]), np.array([(l1 - l0) / 2, gw, gd]), 0.0), k=0.0)


def _strand(rng, pts, r0, r1, wob=0.18, n=4):
    """A tangled hair strand: a spline through pts with a random wobble across it, tapering r0 -> r1."""
    pts = [np.asarray(p, float) for p in pts]
    out = [pts[0]] + [p + rng.uniform(-wob, wob, 3) for p in pts[1:-1]] + [pts[-1] + rng.uniform(-wob, wob, 3)]
    Q = spline(out, n)
    rs = list(np.linspace(r0, r1, len(Q)))
    return Tube(Q, rs)


def build(seed=1001):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 19.5), config.vox(0.07))
    nz = Noise3(0.6, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.15
    # ---- tatami floor: two mats with cloth borders (the woven grain is cut last)
    TT = G + 0.6
    for (cx, w) in ((-6.0, 6.0), (6.0, 6.0)):
        f.add(Box(np.array([cx, 0.0, (TT + H - 0.5) / 2]), np.array([w + 0.05, 12.0, (TT - H + 0.5) / 2]), 0.05), k=0.0)
        for sx in (-1, 1):
            f.add(Box(np.array([cx + sx * (w - 0.45), 0.0, TT]), np.array([0.4, 12.0, 0.12]), 0.05), k=0.02)  # cloth border
    # ---- the andon lamp to her left: four legs, a low shelf, one tall paper box (hollow, open at the top)
    ac = np.array([4.6, 2.4])
    A = 1.9
    z0, z1 = TT + 3.1, TT + 9.2
    for sx in (-1, 1):
        for sy in (-1, 1):
            f.add(Box(np.array([ac[0] + sx * A, ac[1] + sy * A, TT + 4.7]), np.array([0.36, 0.36, 4.7]), 0.08), k=0.05)  # corner posts
    for sy in (-1, 1):
        f.add(Box(np.array([ac[0], ac[1] + sy * A, TT + 1.2]), np.array([2.2, 0.32, 0.32]), 0.06), k=0.03)
    for sx in (-1, 1):
        f.add(Box(np.array([ac[0] + sx * A, ac[1], TT + 1.2]), np.array([0.32, 2.2, 0.32]), 0.06), k=0.03)
    f.add(Box(np.array([ac[0], ac[1], TT + 1.2]), np.array([1.7, 1.7, 0.3]), 0.05), k=0.03)  # low shelf
    f.add(Box(np.array([ac[0], ac[1], (z0 + z1) / 2]), np.array([A - 0.05, A - 0.05, (z1 - z0) / 2]), 0.05), k=0.03)  # paper box
    for z in (z0 + 0.15, z1 - 0.1):
        f.add(Box(np.array([ac[0], ac[1], z]), np.array([A + 0.2, A + 0.2, 0.32]), 0.06), k=0.03)  # top and bottom frame
    wall = fp(1.0, 0.8)
    f.sub(Box(np.array([ac[0], ac[1], (z0 + 0.45 + z1 + 1.0) / 2]), np.array([A - 0.05 - wall, A - 0.05 - wall, (z1 + 1.0 - z0 - 0.45) / 2]), 0.05), k=0.0)
    zs = TT + 4.5  # inner shelf with the lamp dish, wick and the blue flame
    f.add(Box(np.array([ac[0], ac[1], zs]), np.array([A - 0.2, A - 0.2, 0.4]), 0.03), k=0.03)
    dc = np.array([ac[0], ac[1], zs + 0.4])
    f.add(Cone(dc, dc + np.array([0, 0, 0.45]), 0.6, 0.85), k=0.05)  # oil dish
    f.sub(Ellipsoid(dc + np.array([0, 0, 0.55]), (0.32, 0.32, 0.16)), k=0.04)  # shallow oil well
    f.add(Cone(dc + np.array([0.0, 0.0, 0.15]), dc + np.array([0.0, -0.4, 0.6]), 0.3, 0.3), k=0.04)  # wick on the rim
    fl = dc + np.array([0.0, -0.45, 1.05])
    f.add(Ellipsoid(fl, (0.45, 0.45, 0.6)), k=0.05)  # flame
    f.add(Cone(fl + np.array([0, 0, 0.2]), fl + np.array([0.05, 0.0, 1.0]), 0.36, 0.3), k=0.15)
    f.add(Tube(spline([np.array([ac[0] - A, ac[1], z1 + 0.2]), np.array([ac[0], ac[1], z1 + 1.8]), np.array([ac[0] + A, ac[1], z1 + 0.2])], 4),
               [0.36] * 9), k=0.05)  # handle
    # ---- white kimono and dark obi
    bx, by = -1.4, -0.8
    f.add(Dress((bx, by), 1.9, 1.65, TT + 8.4, TT + 0.0, flare=0.16, folds=(0.2, 12), hem_amp=0.2, bead=0.3, ragged=0.15, seed=seed), k=0.2)
    f.add(Ellipsoid(np.array([bx, by, TT + 9.8]), (1.9, 1.5, 2.1)), k=0.6)
    f.add(Cone(np.array([bx, by, TT + 7.9]), np.array([bx, by, TT + 9.2]), 2.05, 1.95), k=0.2)  # obi
    f.add(Torus(np.array([bx, by, TT + 8.55]), (0, 0, 1), 2.02, 0.17), k=0.05)  # obi-jime cord
    f.add(Box(np.array([bx, by + 1.95, TT + 8.7]), np.array([1.1, 0.35, 0.85]), 0.25), k=0.15)  # drum knot at the back
    # crossed collar, left over right, and the white under-collar showing inside the V
    for sx, top_y in ((1, 0.0), (-1, 0.05)):
        col = [np.array([bx + sx * 0.75, by - 0.35 + top_y, TT + 11.8]), np.array([bx + sx * 0.45, by - 1.2, TT + 10.9]),
               np.array([bx - sx * 0.35, by - 1.55, TT + 9.7]), np.array([bx - sx * 0.85, by - 1.6, TT + 9.15])]
        f.add(Tube(spline(col, 3), [0.3] * 10), k=0.06)  # outer collar band
        und = [np.array([bx + sx * 0.5, by - 0.5, TT + 11.95]), np.array([bx + sx * 0.18, by - 1.12, TT + 11.05]),
               np.array([bx - sx * 0.2, by - 1.35, TT + 10.35])]
        f.add(Tube(spline(und, 3), [0.2] * 7), k=0.04)  # white under-collar
    f.add(Tube(spline([np.array([bx + 0.75, by - 0.35, TT + 11.8]), np.array([bx, by + 0.75, TT + 12.0]),
                       np.array([bx - 0.75, by - 0.3, TT + 11.8])], 4), [0.3] * 9), k=0.08)  # collar round the nape
    # right arm reaching toward the viewer: wide sleeve, bony bare forearm, bent wrist, splayed clawed fingers
    sh = np.array([bx - 1.8, by, TT + 11.0])
    el = np.array([bx - 2.6, by - 1.6, TT + 9.8])
    wr = np.array([bx - 2.45, by - 4.0, TT + 10.45])
    u = _n(wr - el)
    lat = _n(np.cross(u, [0, 0, 1]))
    f.add(Tube([sh, el + u * 0.25], [0.75, 0.82]), k=0.3)  # sleeve over the upper arm
    folds = lambda X, Y, Z: 0.07 * np.sin(X * 9.0 + Y * 2.0) + 0.04 * nz(X, Y, Z)
    f.add(Displace(Ellipsoid(el + np.array([0.0, -0.1, -1.3]), (0.75, 1.15, 1.6), rot_matrix(22, 0, 0)), folds, 0.12), k=0.3)  # hanging sleeve with drapes
    f.sub(Ellipsoid(el + u * 0.55, (0.62, 0.62, 0.62)), k=0.1)  # sleeve opening
    f.add(Tube([el - u * 0.4, el + u * 1.0, wr], [0.4, 0.36, 0.28]), k=0.12)  # thin forearm
    f.add(Tube([el + u * 0.2 + np.array([0, 0, 0.22]), wr + np.array([0, 0, 0.12]) + lat * 0.1], [0.2, 0.17]), k=0.12)  # ulna ridge
    f.add(Sphere(wr + lat * 0.24 + np.array([0, 0, 0.08]), 0.2), k=0.08)  # wrist bone knob
    pc = wr + u * 0.45 + np.array([0, 0, -0.32])  # palm bent down at the wrist
    f.add(Tube([wr, pc], [0.28, 0.3]), k=0.12)
    f.add(Ellipsoid(pc, (0.48, 0.5, 0.2), rot_matrix(-30, 0, 0)), k=0.1)
    fr = fp(0.31, 0.31)
    for j, a in enumerate((-48, -18, 0, 18, 38)):
        r = math.radians(a)
        d = _n(u * math.cos(r) + lat * math.sin(r) + np.array([0, 0, -0.45]))
        if j == 0:  # thumb: from the side of the palm, splayed inward
            kn = pc - lat * 0.35 + u * 0.05
            d = _n(u * 0.6 - lat * 0.8 + np.array([0, 0, -0.1]))
            L = 0.9
        else:
            kn = pc + u * 0.38 + lat * (0.32 * math.sin(r) * 2.2)
            L = 1.15 + 0.15 * (j == 2)
        mid = kn + d * L * 0.5 + np.array([0, 0, 0.12])  # knuckles raised: claw-like
        tip = kn + d * L + np.array([0, 0, -0.3])
        nail = tip + _n(d + np.array([0, 0, -0.6])) * 0.65
        f.add(Sphere(kn, fr + 0.03), k=0.05)  # knuckle
        f.add(Tube(spline([kn, mid, tip], 3), [fr] * 7), k=0.04)
        f.add(Tube([tip, nail], [fr * 0.95, rf(0.12)]), k=0.03)  # long nail
    # left arm resting on the lamp, its sleeve hanging
    sh2 = np.array([bx + 1.8, by, TT + 11.0])
    hd2 = np.array([ac[0] - A - 0.25, ac[1] - 1.3, z1 + 0.2])
    el2 = (sh2 + hd2) / 2 + np.array([0.3, -0.4, -0.8])
    f.add(Tube([sh2, el2], [0.75, 0.78]), k=0.3)
    f.add(Displace(Ellipsoid(el2 + np.array([0.1, 0.1, -1.0]), (0.6, 0.95, 1.25), rot_matrix(10, -10, 0)), folds, 0.12), k=0.25)
    f.add(Tube([el2, hd2], [0.36, 0.3]), k=0.15)
    f.add(Ellipsoid(hd2 + np.array([0.25, 0.0, 0.05]), (0.5, 0.45, 0.22)), k=0.1)
    for j, yy in enumerate((-0.3, -0.1, 0.1, 0.3)):  # fingers hooked over the lamp's top rail
        k0 = hd2 + np.array([0.6, yy, 0.05])
        f.add(Tube(spline([k0, k0 + np.array([0.45, yy * 0.2, 0.08]), k0 + np.array([0.8, yy * 0.3, -0.25])], 2), [fr] * 5), k=0.04)
    # ---- gaunt horned head, wild hair
    hc = np.array([bx, by - 0.1, TT + 13.6])
    f.add(Cone(np.array([bx, by, TT + 11.4]), hc + np.array([0, 0.2, -1.2]), 0.5, 0.5), k=0.25)
    f.add(Ellipsoid(hc, (1.35, 1.45, 1.75)), k=0.2)
    fy = hc[1] - 1.4
    for sx in (-1, 1):
        e = np.array([hc[0] + sx * 0.5, fy + 0.25, hc[2] + 0.25])
        f.add(Ellipsoid(np.array([hc[0] + sx * 0.75, fy + 0.45, hc[2] - 0.45]), (0.35, 0.3, 0.4)), k=0.15)  # gaunt cheekbone
        brow = [e + np.array([-sx * 0.3, -0.12, 0.35]), e + np.array([sx * 0.25, -0.05, 0.48]),
                e + np.array([sx * 0.8, 0.3, 0.5]), e + np.array([sx * 1.05, 0.75, 0.05])]
        f.add(Tube(spline(brow, 3), [0.32, 0.31, 0.3, 0.3, 0.3, 0.29, rf(0.11), rf(0.1), rf(0.1), rf(0.1)]), k=0.05)  # long eyebrow sweeping out and down the temple
        hp = [hc + np.array([sx * 0.5, -0.55, 1.15]), hc + np.array([sx * 0.75, -0.8, 1.85]),
              hc + np.array([sx * 1.15, -0.65, 2.35]), hc + np.array([sx * 1.3, -0.3, 2.75])]
        hr = [0.55, 0.53, 0.5, 0.46, 0.42, 0.37, 0.34, 0.32, 0.31, 0.3]
        f.add(Tube(spline(hp, 3), hr), k=0.1)  # short, thick, curved oni horn
        Qh = spline(hp, 3)
        for t in (2, 4, 6):  # growth rings
            f.sub(Torus(Qh[t], Qh[t + 1] - Qh[t - 1], hr[t] + 0.02, 0.06), k=0.02)
    HEAD_TOP = float(hc[2] + 2.75 + 0.2 - H)
    hair = lambda X, Y, Z: 0.07 * nz(X * 3, Y * 3, Z * 3)
    f.add(Displace(Ellipsoid(hc + np.array([0, 0.4, 0.3]), (1.6, 1.62, 1.82)), hair, 0.08), k=0.15)  # full hair mass
    f.add(Displace(Ellipsoid(hc + np.array([-0.2, 1.1, -1.2]), (1.7, 1.0, 2.0)), hair, 0.08), k=0.4)  # volume behind the neck
    for j in range(11):  # long wild locks down the back, blowing to her right, each a tangle of strands
        a = math.radians(-100 + 200 * j / 10 + 90)
        d = np.array([math.cos(a), math.sin(a), 0])
        if d[1] < -0.5:
            continue
        p0 = hc + np.array([d[0] * 1.15, 0.3 + d[1] * 1.15, 0.8])
        p1 = hc + np.array([d[0] * 1.8 - 0.4, 0.7 + d[1] * 1.7, -1.2])
        p2 = np.array([bx + d[0] * 2.3 - 1.7, by + 1.3 + d[1] * 1.8, TT + 8.0]) + rng.uniform(-0.3, 0.3, 3) * np.array([1, 1, 0])
        p3 = np.array([bx + d[0] * 2.5 - 3.2, by + 1.9 + d[1] * 1.8, TT + 4.4 + rng.uniform(-0.6, 0.6)])
        f.add(Tube(spline([p0, p1, p2, p3], 4), list(np.linspace(0.4, 0.3, 13))), k=0.15)  # lock core
        for s in range(2):
            off = rng.uniform(-0.35, 0.35, 3) * np.array([1, 1, 0.3])
            pts = [p0 + off * 0.3, p1 + off, p2 + off * 1.4, p3 + off * 1.8 + np.array([rng.uniform(-0.6, 0.2), 0, rng.uniform(-0.4, 0.8)])]
            f.add(_strand(rng, pts, 0.32, rf(0.17), 0.3), k=0.08)  # tangled strands round it
    for sx in (-1, 1):  # strands framing the face, falling over the shoulders
        for q in range(2):
            p0 = hc + np.array([sx * (1.0 + 0.2 * q), -0.7 + 0.25 * q, 0.9])
            p1 = hc + np.array([sx * (1.55 + 0.15 * q), -0.75 + 0.2 * q, -0.6])
            p2 = np.array([bx + sx * (1.6 + 0.1 * q), by - 1.0 + 0.3 * q, TT + 10.9])
            p3 = np.array([bx + sx * (1.45 + 0.2 * q), by - 1.3 + 0.4 * q, TT + 9.6 - 0.5 * q])
            f.add(_strand(rng, [p0, p1, p2, p3], 0.32, 0.3, 0.15), k=0.12)
    # ---- tray of snuffed candles at her feet
    tc = np.array([-5.6, -6.0, TT + 0.15])
    f.add(Box(tc, np.array([2.0, 1.4, 0.2]), 0.1), k=0.05)
    f.add(Box(tc + np.array([0, 0, 0.25]), np.array([2.0, 1.4, 0.1]), 0.05), k=0.0)
    for (x, y, h) in ((-1.2, -0.6, 1.0), (-0.3, 0.5, 0.6), (0.6, -0.4, 1.4), (1.3, 0.5, 0.4), (-1.1, 0.6, 0.8)):
        c = tc + np.array([x, y, 0.3])
        f.add(Cone(c, c + np.array([0, 0, h]), 0.32, 0.3), k=0.05)  # candle stub
        f.add(Ellipsoid(c + np.array([0.15, 0, 0.1]), (0.5, 0.4, 0.12)), k=0.05)  # wax pool
    if config.FDM:
        f.d = (f.d - 0.2).astype(np.float32)
    # ---- fine cuts last (after the FDM growth so they stay open)
    # sunken eyes, a wide gaping mouth with rows of blackened teeth
    for sx in (-1, 1):
        e = np.array([hc[0] + sx * 0.5, fy + 0.25, hc[2] + 0.25])
        if config.FDM:
            f.sub(Sphere(e + np.array([0, -0.1, 0]), 0.42), k=0.12)
            continue
        f.sub(Ellipsoid(e, (0.38, 0.3, 0.26)), k=0.08)  # sunken eye
        f.add(Sphere(e + np.array([0, 0.12, 0]), 0.2), k=0.02)
    mc = np.array([hc[0], fy + 0.2, hc[2] - 0.85])
    f.sub(Ellipsoid(mc, (0.78, 0.45, fp(0.42, 0.48))), k=0.06)  # wide gaping mouth
    tw = fp(0.085, 0.17)
    nt = fp(6, 4)
    for row, zt, hh in ((0, 0.26, 0.16), (1, -0.28, 0.14)):
        xs = np.linspace(-0.5, 0.5, nt - row)
        for x in xs:
            yb = mc[1] + 0.28 * math.sqrt(max(1 - (x / 0.78) ** 2, 0.0)) * 0.0 + 0.18 + 0.25 * (x / 0.78) ** 2
            f.add(Box(np.array([mc[0] + x, yb, mc[2] + zt * fp(1.0, 1.1)]), np.array([tw, 0.16, hh]), 0.03), k=0.015)  # blackened teeth
    # andon: fine lattice recessed into the paper and a torn panel showing the lamp dish
    bar = fp(0.15, 0.5)
    rd = fp(0.09, 0.1)
    inner = A - 0.5
    nc, nr = fp(3, 2), fp(5, 4)
    zl0, zl1 = z0 + 0.45, z1 - 0.4
    face_d = A - 0.05 + (0.2 if config.FDM else 0.0)  # the paper face (grown by 0.2 mm in FDM)
    pw = (2 * inner - (nc - 1) * 2 * bar) / nc
    ph = ((zl1 - zl0) - (nr - 1) * 2 * bar) / nr
    for face in range(4):
        for ci in range(nc):
            for ri in range(nr):
                t = -inner + pw / 2 + ci * (pw + 2 * bar)
                zc = zl0 + ph / 2 + ri * (ph + 2 * bar)
                if face < 2:
                    sy = (-1, 1)[face]
                    c = np.array([ac[0] + t, ac[1] + sy * (face_d + 0.25), zc])
                    e = np.array([pw / 2, rd + 0.25, ph / 2])
                else:
                    sx = (-1, 1)[face - 2]
                    c = np.array([ac[0] + sx * (face_d + 0.25), ac[1] + t, zc])
                    e = np.array([rd + 0.25, pw / 2, ph / 2])
                f.sub(Box(c, e, 0.0), k=0.0)
    tear = Displace(Ellipsoid(np.array([ac[0] + 0.2, ac[1] - A, zs + 1.15]), (0.95, 1.6, 1.05)),
                    lambda X, Y, Z: 0.2 * nz(X * 1.6, Y * 1.6, Z * 1.6), 0.22)
    f.sub(tear, k=0.12)  # torn panel
    if not config.FDM:  # FDM: the two cloth borders alone mark the joint (a slit leaves them under 1 mm)
        f.sub(Box(np.array([0, 0, TT + 0.05]), np.array([0.3, 12.0, 0.25]), 0.0), k=0.03)  # seam between the mats
    # finer tatami grain, running the other way on the second mat
    pitch, gw, gd = fp(0.42, 1.25), fp(0.06, 0.15), fp(0.07, 0.1)
    zg = TT + fp(0.03, 0.2)
    _grooves(f, -10.7, -1.3, pitch, -12.0, 12.0, True, zg, gw, gd, [(bx, by, 3.5), (-5.6, -6.0, 2.6)])  # first mat: along its length (Y)
    _grooves(f, -12.0, 12.0, pitch, 1.3, 10.7, False, zg, gw, gd, [(by, bx, 3.5)] + [(ac[1] + sy * A, ac[0] + sx * A, 0.6) for sx in (-1, 1) for sy in (-1, 1)])  # second mat: across (X)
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
        big = [p for p in parts if p.volume() > 0.05]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the horns above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ao_andon.py",
#  "items": [
#   {"id": "detail:ao_andon", "name": "Ao-andon", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/ao_andon.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["blackened teeth", "horns", "long nails", "white kimono", "wild hair"],
#     "gear": ["andon lamp", "candles"],
#     "origin": ["japanese"],
#     "pose": ["standing by an andon lamp, one clawed hand reaching out"],
#     "race": ["ao-andon"],
#     "role": ["haunt"]}}
#  ]}
# ///

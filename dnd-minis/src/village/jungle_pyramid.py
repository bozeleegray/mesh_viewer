"""Jungle Temple City (#120), batch 1: Step Pyramid (#121), Sun Altar Platform (#122), Star Observatory (#123).

Lift-off joints: the lower piece carries a kerb whose outer face slopes in at 45 degrees; the upper piece has a
matching hollow that keeps narrowing at 45 degrees, so it centers itself and prints upright without supports.
Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.jungle_kit import (Surface, bloom, bowl, brazier, broadleaf, corbel, corbel_frame, course_joints, fern, flags, frustum, garland,
                                hull, inset, jaguar_mask, jar, jungle_plate, litter, on_side, ring_joints, root, sag, serpent_band,
                                serpent_head, side_len, stair, step_fret, sun_disk, tier, vine)
from village.ud_kit import PH, ball, lathe, polar, turn
from village.vkit import CLEAR, D, U, box, cyl, cyl_x, cyl_y


def _between(m, z0, z1):
    return m ^ box(-200, 200, -200, 200, z0, z1)


# ------------------------------------------------------------------ Step Pyramid
def step_pyramid(seed=121):
    """Step Pyramid (#121), 3x3. Pieces: base (two steps round the burial chamber), upper (two steps), sanctum."""
    rng = np.random.default_rng(seed)
    H, ZB = 9.0, 20.0                                                 # step height; joint between base and upper
    R = [(-35.0, 35.0, -29.0, 35.0), (-29.4, 29.4, -23.4, 30.4), (-23.8, 23.8, -17.8, 25.8), (-18.2, 18.2, -12.2, 21.2)]
    ZT = PH + 4 * H                                                   # summit
    w = 12.0                                                          # stair
    sk = w / 2 + 2.4 + 1.2
    mot = ["fret", "stud", "mixed", "stud"]
    T = [tier(r, PH + i * H, PH + (i + 1) * H, mot[i], rng, skip={"front": (-sk, sk)}) for i, r in enumerate(R)]
    st = stair(0, w, -33.6, PH, -12.4, ZT, 18)
    plate = jungle_plate(3, 3, seed, flat=[inset(R[0], -0.4), (-10, 10, -39, -28)])
    # base: chamber, kerb
    inn = (-15.5, 15.5, -9.0, 18.0)
    k0, k1 = inset(inn, -3.0), inset(inn, -1.2)
    base = U([plate, T[0], T[1], _between(st, 0, ZB), frustum(k0, ZB - 0.3, inset(inn, -2.7), ZB), frustum(k0, ZB - 0.01, k1, ZB + 1.8)])
    cut = [box(*inn, PH, 60), flags(inn[0], inn[1], inn[2], inn[3], PH, rng, 6.5), flags(-10, 10, -38.4, -34.6, PH, rng, 5.0)]
    for s in ("front", "right", "back", "left"):                      # chamber walls: masonry seen from inside
        cut.append(on_side(course_joints(side_len(s, inn), PH, ZB + 2, rng, 4.6, 8.5).mirror((0, 1, 0)), s, inn))
    niche = []
    for s, us in (("left", (-7.0, 7.0)), ("right", (-7.0, 7.0))):
        for u in us:
            niche.append(on_side(corbel(u, PH + 5.0, 6.0, 9.0, -3.0, 0.5, top=2.4).mirror((0, 1, 0)), s, inn))
    base = D(base, cut + niche)
    x = []
    for s in (-1, 1):                                                 # a jar or a mask in each niche
        x += [jar(s * 17.0, 4.5 - 7.0, PH + 5.0, 1.5, 4.2), jar(s * 17.0, 4.5 + 7.0, PH + 5.0, 1.6, 3.8)]
        x += [cyl_y(0, 0, 2.2, 0, 1.4, 24).rotate((0, 0, s * 90)).translate((s * 15.8, 4.5, PH + 9.5))]
    x.append(sun_disk(0, 0, 4.4, 0, 1.6).translate((0, 17.0, PH + 11.0)))
    # carved sarcophagus with the ruler's figure on the lid, grave goods
    cx, cy = 0.0, 5.5
    x += [frustum((cx - 9.6, cx + 9.6, cy - 5.4, cy + 5.4), PH - 0.2, (cx - 9.0, cx + 9.0, cy - 4.8, cy + 4.8), PH + 1.4), box(cx - 8.4, cx + 8.4, cy - 4.2, cy + 4.2, PH + 1.3, PH + 5.4),
          box(cx - 9.2, cx + 9.2, cy - 5.0, cy + 5.0, PH + 5.3, PH + 6.8)]
    x += [on_side(step_fret(u, PH + 3.4, 1.35, -0.5, 0.3, 1 if u > 0 else -1), s, (cx - 8.4, cx + 8.4, cy - 4.2, cy + 4.2)) for s in ("front", "back") for u in (-6.2, -2.1, 2.1, 6.2)]
    z = PH + 6.7
    x += [ball(cx - 5.4, cy, z + 0.3, 1.5, (1.15, 1, 0.9)), hull([(cx + a, cy + b, z + c) for a, b, c in ((-4.2, -2.3, 0), (-4.2, 2.3, 0), (2.0, -1.7, 0), (2.0, 1.7, 0), (-3.6, -1.5, 1.3), (-3.6, 1.5, 1.3), (1.6, -1.1, 1.1), (1.6, 1.1, 1.1))])]
    x += [hull([(cx + a, cy + s * b, z + c) for a, b, c in ((1.4, 0.3, 0), (1.4, 1.7, 0), (6.6, 0.4, 0), (6.6, 1.5, 0), (1.6, 0.5, 1.1), (1.6, 1.4, 1.1), (6.4, 0.5, 1.0), (6.4, 1.4, 1.0))]) for s in (-1, 1)]
    x += [cyl(cx - 1.6, cy, z + 0.6, 1.2, 1.1, 20), cyl(cx - 5.4, cy, z, 2.6, 0.7, 24)] + [hull([(cx - 5.4 + q * math.cos(a) - e * math.sin(a), cy + q * math.sin(a) + e * math.cos(a), zz) for zz in (z - 0.1, z + 0.6) for q, e in ((2.0, 0.6), (2.0, -0.6), (3.2, 0.45), (3.2, -0.45))]) for a in np.radians((100, 130, 160, 180, 200, 230, 260))]
    x += [jar(-13.0, -6.6, PH, 1.9, 5.2), jar(-8.8, -7.0, PH, 1.5, 3.8), bowl(12.6, -6.4, PH, 2.0), bowl(8.0, -6.8, PH, 1.6, 1.4), jar(13.0, 15.4, PH, 1.8, 5.6), jar(-13.0, 15.4, PH, 1.8, 4.6)]
    x += [serpent_head(s * 7.2, -32.5, PH - 0.1, 0.95) for s in (-1, 1)]
    base = U([base] + x)
    # upper: two steps, hollow below with a 45-degree ceiling
    g = CLEAR + 0.1
    hollow = [frustum(inset(k0, -g), ZB, inset(k0, 13.0 - g), ZB + 13.0), frustum(inset(k0, -g - 0.6), ZB - 0.3, inset(k0, -g + 0.3), ZB + 0.6)]
    s0 = (-11.4, 11.4, -8.4, 14.6)                                    # sanctum, outside
    s1 = inset(s0, 3.0)
    up = U([T[2], T[3], _between(st, ZB, 200)])
    up = D(up, hollow + [flags(-16.6, 16.6, -10.8, 19.8, ZT, rng, 6.4)]) ^ box(-100, 100, -100, 100, ZB, 200)
    pad = inset(s1, g)
    up = U([up, box(*pad, ZT - 0.5, ZT + 1.4)])
    up = D(up, [flags(pad[0], pad[1], pad[2], pad[3], ZT + 1.4, rng, 5.5)])
    ax = [frustum((-5.4, 5.4, 6.0, 10.6), ZT + 1.3, (-4.8, 4.8, 6.4, 10.4), ZT + 4.4), box(-5.6, 5.6, 5.8, 10.8, ZT + 4.3, ZT + 5.7), bowl(-3.2, 8.2, ZT + 5.6, 1.5, 1.4), bowl(3.2, 8.2, ZT + 5.6, 1.5, 1.4),
          jaguar_mask(0, ZT + 3.0, 1.9, 5.0, 6.6), brazier(0, 8.4, ZT + 5.6, 2.6, 1.6), jar(-6.4, -2.6, ZT + 1.3, 1.4, 3.6), jar(6.4, -2.4, ZT + 1.3, 1.5, 4.0)]
    up = U([up] + ax)
    # sanctum
    ZW = ZT + 34.0
    b0 = inset(s0, -1.4)
    top = inset(s0, 5.6)
    san = [box(*s0, ZT, ZW), frustum(b0, ZT, b0, ZT + 2.2), frustum(b0, ZT + 2.19, s0, ZT + 3.4), frustum(s0, ZW - 4.4, inset(s0, -1.5), ZW - 2.9), box(*inset(s0, -1.5), ZW - 2.91, ZW), frustum(inset(s0, -1.5), ZW - 0.01, top, ZW + 7.0)]
    dw, dh, dz = 11.4, 30.0, ZT
    inside = [box(*s1, ZT - 1, ZW - 1.0), frustum(s1, ZW - 1.01, inset(s1, 6.0), ZW + 4.99)]
    fr = [on_side(corbel_frame(0, dz, dw, dh, 0, 1.0, 1.0, 2.2), "front", s0)]
    jo = [on_side(course_joints(side_len(s, s0), ZT + 3.4, ZW - 4.6, rng, 4.8, 7.5), s, s0) for s in ("front", "right", "back", "left")]
    jo += [on_side(course_joints(side_len(s, s1), ZT, ZW - 1, rng, 4.8, 7.5).mirror((0, 1, 0)), s, s1) for s in ("right", "back", "left")]
    win = [on_side(corbel(u, ZT + 14.0, 3.4, 9.0, -4, 6, top=1.6, n=fdm_pick(2, 1)), s, s0) for s in ("left", "right") for u in (0.0,)]
    wfr = [on_side(corbel_frame(0, ZT + 14.0, 3.4, 9.0, 0, 1.0, 0.8, 1.8, sill=True), s, s0) for s in ("left", "right")]
    dd = fdm_pick(0.45, 0.6)
    for z in (ZW + 1.8, ZW + 4.2):                                    # roof courses: a step cut into the slope, so no knife edge
        q = inset(s0, -1.5 + 7.1 * (z - ZW) / 7.0)
        jo.append(box(-30, 30, -30, 30, z, z + dd + 0.6) - box(*inset(q, dd * 7.1 / 7.0), z - 1, z + dd + 1))
    sanc = D(U([D(U(san), jo)] + fr + wfr), inside + win + [on_side(corbel(0, dz - 1, dw, dh + 1, -6, 6), "front", s0)])
    e0 = inset(s0, -1.5)
    zf = ZW - 1.45
    orn = [on_side(step_fret(u, zf, fdm_pick(1.3, 1.6), -0.7, 0.4, 1 if u > 0 else -1), s, e0) for s in ("front", "back", "left", "right") for u in (-10.2, -6.1, 6.1, 10.2)]
    orn += [on_side(jaguar_mask(0, zf + 0.3, 2.5, -1.4, 0.4), s, e0) for s in ("front", "back", "left", "right")]
    orn += [on_side(sun_disk(0, ZT + 17.0, 6.6, -1.1, 0.4), "back", s0)]
    orn += [on_side(serpent_band(-8.6, 8.6, ZT + 6.4, 4.0, -0.9, 0.4), s, s0) for s in ("left", "right")]
    orn += [on_side(serpent_band(-9.0, 9.0, ZT + 6.6, 4.2, -0.9, 0.4, -1), "back", s0)]
    # roof comb: pierced wall with a sun face
    yc = (s0[2] + s0[3]) / 2
    zc = ZW + 5.0
    comb = hull([(q, yc + y, z) for q, z in ((-8.4, ZW + 2.6), (8.4, ZW + 2.6), (-8.4, zc), (8.4, zc), (-8.4, zc + 9.0), (8.4, zc + 9.0), (-5.6, zc + 13.4), (5.6, zc + 13.4)) for y in (-1.9, 1.9)])
    pier = [corbel(q, zc + 2.6, 2.0, 5.4, yc - 5, yc + 5, top=0.8, n=1) for q in (-6.3, 6.3)]
    orn2 = [sun_disk(0, 0, 4.9, 0, 1.6).translate((0, yc - 2.7, zc + 7.4)), sun_disk(0, 0, 4.9, 0, 1.6).rotate((0, 0, 180)).translate((0, yc + 2.7, zc + 7.4))]
    orn2 += [hull([(q + a, yc + b, zz) for a, b, zz in ((-1.0, -1.6, zc + 8.4), (1.0, -1.6, zc + 8.4), (-1.0, 1.6, zc + 8.4), (1.0, 1.6, zc + 8.4), (-0.7, -1.2, zc + top_), (0.7, -1.2, zc + top_), (-0.7, 1.2, zc + top_), (0.7, 1.2, zc + top_))]) for q, top_ in ((-7.2, 11.4), (7.2, 11.4), (-4.2, 15.4), (4.2, 15.4), (0, 16.2))]
    sanc = U([sanc] + orn + [D(comb, pier)] + orn2)
    # overgrowth
    sb, su, ss = Surface(base), Surface(up), Surface(sanc)
    gr = [vine(sb, [(-31, 3), (-27, 8), (-29, 12), (-24, 19)], rng, 0), vine(sb, [(31, 3), (28, 9), (25.6, 14), (25, 19)], rng, 0),
          vine(sb, [(20, 3), (16, 9), (18, 13), (12, 19)], rng, 90), vine(sb, [(-24, 3), (-26, 9), (-21, 14), (-22, 19)], rng, -90),
          vine(sb, [(-8, 3), (-4, 9), (-9, 13), (-6, 19)], rng, 180), vine(sb, [(22, 3), (18, 9), (20, 13), (15, 19)], rng, 180),
          root(sb, [(4, 2.6), (7, 8), (5, 12), (9, 19)], 180, 1.9, 1.0), root(sb, [(5, 9), (2, 5), (-1, 2.6)], 180, 1.4, 0.8), root(sb, [(-6, 2.6), (-9, 8), (-6, 13), (-8, 19)], 90, 1.8, 1.0),
          broadleaf(-35.0, -34.0, PH + 0.3, 5.2, rng), fern(34.4, -34.4, PH + 0.3, 5.6, rng), fern(-28.0, -34.4, PH + 0.3, 4.6, rng), broadleaf(26.6, -34.6, PH + 0.3, 4.4, rng, 5),
          litter(sb, [(-37, -12, -37, -31), (12, 37, -37, -31), (-37.4, -36.4, -28, 34), (36.4, 37.4, -28, 34)], 26, rng)]
    base = U([base] + gr) ^ box(-37.9, 37.9, -37.9, 37.9, 0, 100)
    gu = [vine(su, [(-20, 21), (-17, 27), (-19, 31), (-14, 37)], rng, 0), vine(su, [(6, 21), (2, 27), (5, 31), (0, 37)], rng, 90), vine(su, [(-8, 21), (-12, 27), (-9, 32), (-12, 37)], rng, 180),
          vine(su, [(10, 21), (14, 26), (11, 31), (13, 37)], rng, -90), root(su, [(6, 21), (9, 27), (5, 32), (8, 37)], 180, 1.6, 0.9)]
    gs = [vine(ss, [(-9.6, ZT + 5), (-9.4, ZT + 12), (-8.8, ZT + 20), (-9.6, ZT + 28)], rng, 0), vine(ss, [(8, ZT + 5), (6, ZT + 13), (8.4, ZT + 20), (6, ZT + 29)], rng, 90),
          vine(ss, [(-7.6, ZT + 5), (-8.6, ZT + 12), (-7, ZT + 18), (-8, ZT + 28)], rng, -90), root(ss, [(9.4, ZT + 4), (9.0, ZT + 12), (9.6, ZT + 20), (8.4, ZT + 29)], 180, 1.3, 0.8)]
    return {"base": base, "upper": U([up] + gu) ^ box(-100, 100, -100, 100, ZB, 200), "sanctum": U([sanc] + gs) ^ box(-100, 100, -100, 100, ZT, 200)}


step_pyramid.open_view = (("sanctum",), ("upper", "sanctum"))


# ------------------------------------------------------------------ Sun Altar
def sun_altar(seed=122):
    """Sun Altar Platform (#122), 2x2. One piece: two steps, stairs front and back, sun disk altar, four braziers."""
    rng = np.random.default_rng(seed)
    R = [(-22.6, 22.6, -19.4, 19.4), (-17.4, 17.4, -14.6, 14.6)]
    Z1, Z2 = PH + 7.4, PH + 14.8
    w = 11.0
    sk = w / 2 + 2.4 + 1.0
    skip = {"front": (-sk, sk), "back": (-sk, sk)}
    plate = jungle_plate(2, 2, seed, flat=[inset(R[0], -0.3), (-9, 9, -26, 26)])
    st = stair(0, w, -24.0, PH, -14.4, Z2, 7, up=1.4)
    m = U([plate, tier(R[0], PH, Z1, "fret", rng, skip), tier(R[1], Z1, Z2, "stud", rng, skip), st, st.rotate((0, 0, 180))])
    # floor: flags round a carved ring
    g = fdm_pick(0.4, 0.55)
    ring = cyl(0, 0, Z2 - 0.4, 11.6 + g / 2, 2, 72) - cyl(0, 0, Z2 - 1, 11.6 - g / 2, 4, 72)
    rays = [turn(box(-g / 2, g / 2, -30, -11.6, Z2 - 0.4, Z2 + 1), 0, 0, a) ^ box(-15.4, 15.4, -12.6, 12.6, 0, 99) for a in range(0, 360, 30)]
    spot = [turn(hull([(q, y, z) for z in (Z2 - 0.45, Z2 + 1) for q, y in ((-1.3, -10.4), (1.3, -10.4), (0, -7.8))]), 0, 0, a) for a in range(0, 360, 30) if abs((a + 90) % 180 - 90) < 61]
    m = D(m, [ring] + rays + spot)
    # altar: stepped block with a cradle, the sun disk standing in it, faced on both sides
    x = [box(-8.0, 8.0, -4.6, 4.6, Z2 - 0.3, Z2 + 1.3), frustum((-7.0, 7.0, -3.8, 3.8), Z2 + 1.2, (-6.2, 6.2, -3.2, 3.2), Z2 + 4.6), box(-7.4, 7.4, -4.2, 4.2, Z2 + 4.5, Z2 + 6.0)]
    x += [on_side(step_fret(u, Z2 + 2.9, 1.25, -0.6, 0.7, 1 if u > 0 else -1), s, (-6.6, 6.6, -3.5, 3.5)) for s in ("front", "back") for u in (-4.6, 4.6)]
    x += [on_side(cyl_y(0, Z2 + 2.9, 1.2, -0.6, 0.7, 20), s, (-6.6, 6.6, -3.5, 3.5)) for s in ("front", "back", "left", "right")]
    zc = Z2 + 14.6
    x += [cyl_y(0, zc, 7.6, -1.2, 1.2, config.seg(64)), sun_disk(0, zc, 8.8, -2.0, 0, 20), sun_disk(0, zc, 8.8, -2.0, 0, 20).rotate((0, 0, 180))]
    x += [hull([(q, y, z) for q, z in ((-5.0, Z2 + 5.9), (5.0, Z2 + 5.9), (-6.2, Z2 + 9.4), (6.2, Z2 + 9.4)) for y in (-1.6, 1.6)])]
    x += [hull([(s * a, y, z) for a, y, z in ((5.0, -2.2, Z2 + 5.9), (5.0, 2.2, Z2 + 5.9), (7.2, -2.2, Z2 + 5.9), (7.2, 2.2, Z2 + 5.9), (7.6, -1.5, Z2 + 11.4), (7.6, 1.5, Z2 + 11.4), (6.0, -1.5, Z2 + 10.0), (6.0, 1.5, Z2 + 10.0))]) for s in (-1, 1)]
    # braziers, bowls, garlands
    bx, by = 14.0, 11.2
    x += [brazier(s * bx, t * by, Z2 - 0.1, 7.0, 2.4) for s in (-1, 1) for t in (-1, 1)]
    x += [bowl(s * 4.0, t * 3.0, Z2 + 5.9, 1.1, 1.2) for s in (-1, 1) for t in (-1, 1)]
    x += [bowl(s * 11.6, 0.0, Z2 - 0.1, 2.1, 1.8) for s in (-1, 1)] + [bowl(s * 9.8, t * 17.0, Z1 - 0.1, 1.7, 1.5) for s in (-1, 1) for t in (-1, 1)]
    m = U([m] + x)
    sf = Surface(m)
    ga = []
    for a, lim, z in ((0, None, 0), (90, 11.4, 0), (-90, 11.4, 0)):
        if lim:                                                       # swags on the upper step's side panels
            for c, d in ((-lim, 0.0), (0.0, lim)):
                pts = [(c + (d - c) * t, Z2 - 0.9 - 3.2 * 4 * t * (1 - t)) for t in np.linspace(0, 1, 7)]
                H = [h for h in sf.side(pts, a) if h]
                n = np.array(polar(0, 0, 1, a) + (0,))
                ga.append(garland([h[0] + n * 0.1 for h in H], n))
    for ang in (0, 180):
        for c, d in ((-16.6, -9.6), (9.6, 16.6)):
            pts = [(c + (d - c) * t, Z2 - 0.9 - 2.4 * 4 * t * (1 - t)) for t in np.linspace(0, 1, 5)]
            n = np.array(polar(0, 0, 1, ang) + (0,))
            ga.append(garland([h[0] + n * 0.1 for h in sf.side(pts, ang) if h], n))
    ga += [garland([(q, f * -4.25, Z2 + 5.3 - 2.6 * (1 - (q / 6.6) ** 2)) for q in np.linspace(-6.6, 6.6, 9)], (0, -f, 0)) for f in (1, -1)]
    gr = ga + [vine(sf, [(-21, 3), (-18, 7), (-19.6, 10), (-14, 13)], rng, 0), vine(sf, [(21, 3), (19, 8), (15, 12)], rng, 180), vine(sf, [(14, 3), (17, 8), (12, 11)], rng, 90), vine(sf, [(-15, 3), (-11, 8), (-13, 12)], rng, -90),
               root(sf, [(-4, 2.6), (-8, 6), (-6, 10), (-10, 13)], 90, 1.6, 0.9), root(sf, [(15, 2.6), (12, 7), (16, 10), (13.4, 14)], 0, 1.6, 0.9),
               broadleaf(-21.6, -22.4, PH + 0.2, 4.2, rng, 5), fern(21.4, 22.2, PH + 0.2, 4.4, rng), fern(20.6, -22.4, PH + 0.2, 3.8, rng, 7), broadleaf(-21.4, 22.4, PH + 0.2, 4.0, rng, 5),
               litter(sf, [(-24, -10, -24.2, -20.4), (10, 24, -24.2, -20.4), (-24, -10, 20.4, 24.2), (10, 24, 20.4, 24.2)], 18, rng)]
    return {"altar": U([m] + gr) ^ box(-25.2, 25.2, -25.2, 25.2, 0, 200)}


# ------------------------------------------------------------------ Star Observatory
def observatory(seed=123):
    """Star Observatory (#123), 2x2. Pieces: base (platform, tower, spiral stair), dome."""
    rng = np.random.default_rng(seed)
    RF = (-23.0, 23.0, -18.6, 23.6)
    ZF = PH + 7.0
    ro, ri = 17.4, 14.2
    cx, cy = 0.0, 4.0
    ZW = ZF + 40.0                                                    # wall top
    w = 11.0
    plate = jungle_plate(2, 2, seed, flat=[inset(RF, -0.3), (-9, 9, -26, -18)])
    m = [plate, tier(RF, PH, ZF, "mixed", rng, {"front": (-w / 2 - 3.6, w / 2 + 3.6)}), stair(0, w, -24.2, PH, -18.0, ZF, 4, up=1.3)]
    seg = config.seg(96)
    tower = [lathe([(0, ZF - 0.3), (ro + 1.6, ZF - 0.3), (ro + 1.6, ZF + 1.6), (ro, ZF + 3.2), (ro, ZF + 33.0), (ro + 1.3, ZF + 34.3), (ro + 1.3, ZF + 36.4), (ro + 0.4, ZF + 37.3), (ro + 0.4, ZW), (0, ZW)], cx, cy, 0, 96),
             lathe([(0, ZW - 0.5), (ro - 0.4, ZW - 0.5), (ro - 0.4, ZW), (ri + 1.2, ZW + 1.6), (0, ZW + 1.6)], cx, cy, 0, 96)]
    jo = [ring_joints(cx, cy, ro, ZF + 3.2, ZF + 32.6, rng, 4.9, 13)]
    ij = []                                                           # inner joints
    g = fdm_pick(0.35, 0.55)
    for i, z in enumerate(np.arange(ZF + 5.0, ZF + 38, 5.0)):
        ij.append(cyl(cx, cy, z - g / 2, ri + 0.35, g, seg))
        ij += [turn(box(-g / 2, g / 2, -ri - 0.35, -ri + 1, z - 5.0, z), cx, cy, 360 / 11 * (k + 0.5 * (i % 2))) for k in range(11)]
    bore = [cyl(cx, cy, ZF, ri, 80, seg)]
    # star chart: sky rings, a compass star and constellations sunk in the floor
    d = 0.5
    ch = [cyl(cx, cy, ZF - d, q + g / 2, 3, seg) - cyl(cx, cy, ZF - 2, q - g / 2, 6, seg) for q in (12.0, 9.2, 4.6)]
    ch += [turn(box(-g / 2, g / 2, -12.0, -9.2, ZF - d, ZF + 1), cx, cy, a) for a in range(0, 360, 20)]
    ch += [turn(hull([(q, y, z) for z in (ZF - d, ZF + 1) for q, y in ((-1.0, -1.2), (1.0, -1.2), (0.0, -3.9))]), cx, cy, a) for a in range(0, 360, 45)]
    stars = [[(-6.4, 4.4), (-4.0, 6.8), (-0.6, 6.0), (2.4, 7.4)], [(5.6, 3.6), (7.4, 0.2), (5.6, -2.8)], [(-7.2, 0.4), (-6.0, -3.0), (-3.0, -6.0), (0.8, -7.2), (3.4, -5.6)]]
    for c in stars:
        ch += [cyl(cx + a, cy + b, ZF - d, 0.85, 3, 14) for a, b in c]
        for p, q in zip(c[:-1], c[1:]):
            ch.append(Manifold.batch_hull([cyl(cx + a, cy + b, ZF - 0.4, g / 2, 3, 8) for a, b in (p, q)]))
    # door through the wall, sighting slots
    dw, dh = 11.0, 30.0
    yd = -math.sqrt(ro ** 2 - (dw / 2 + 2) ** 2)
    fr = [corbel_frame(0, ZF, dw, dh, yd, -ri + 1.0, 1.4, 2.2).translate((cx, cy, 0))]
    cu = [corbel(0, ZF, dw, dh, -40, -8).translate((cx, cy, 0)), flags(-9, 9, -25, -20, PH, rng, 5)]
    zs, sh = ZF + 23.4, 7.4
    az = (50, 90, 130, 180, 230, 270, 310)
    for a in az:
        fr.append(turn(corbel_frame(0, zs, 2.4, sh, -ro + 0.2, -ri + 0.6, 0.9, 1.6, sill=True), cx, cy, a))
        cu.append(turn(U([corbel(0, zs, 2.4, sh, -40, -8, top=1.0, n=1)]), cx, cy, a))
    # spiral stair inside, growing out of the wall; undersides 45 degrees
    N, da, rise = 15, 14.5, 1.34
    a0, sw = 32.0, 5.4
    st = []
    for k in range(N):
        a, z = a0 + da * k, ZF + rise * (k + 1)
        q = [polar(cx, cy, ri - sw, a + e * da * 0.62) for e in (-1, 1)]
        p = [polar(cx, cy, ri + 1.2, a + e * da * 0.66) for e in (-1, 1)]
        st.append(hull([(*c, zz) for c in q for zz in (max(ZF - 0.3, z - 1.5), z)] + [(*c, zz) for c in p for zz in (max(ZF - 0.3, z - 1.5 - sw - 1.2), z)]))
    al = a0 + da * (N - 0.2)
    zl = ZF + rise * N
    lnd = [hull([(*polar(cx, cy, ri - sw, e), zz) for e in (al + i * 13, al + (i + 1) * 13 + 0.5) for zz in (zl - 1.5, zl)] + [(*polar(cx, cy, ri + 1.2, e), zz) for e in (al + i * 13 - 1, al + (i + 1) * 13 + 1) for zz in (zl - 2.7 - sw, zl)]) for i in range(5)]
    core = D(U([D(U(tower), jo + ij)] + fr), bore + cu)
    base = D(U(m), [flags(-20.6, 20.6, -17.2, 22.0, ZF, rng, 6.5) - cyl(cx, cy, 0, ro, 50, 48)] + ch)
    inner = U(st + lnd) ^ cyl(cx, cy, 0, ri + 1.0, 200, seg)
    base = U([base, core, D(inner, [corbel(0, ZF, dw + 0.5, dh, -40, -10.4).translate((cx, cy, 0))])])
    # carved band: suns, serpents; figures beside the door
    zb = ZF + 35.35
    x = [turn(cyl_y(0, zb, 0.8, -ro - 1.9, -ro, 16), cx, cy, a) for a in range(0, 360, 15) if a % 45]
    x += [turn(sun_disk(0, zb, 2.6, -ro - 2.3, -ro, 12), cx, cy, a) for a in range(0, 360, 45)]
    x += [turn(jaguar_mask(0, ZF + 11.0, 3.0, -ro - 1.0, -ro + 1.2), cx, cy, a) for a in (70, -70, 180)]
    x += [turn(step_fret(0, ZF + 11.0, 2.2, -ro - 0.7, -ro + 1.0, 1 if a > 0 else -1), cx, cy, a) for a in (110, -110, 145, -145, 40, -40)]
    # sighting staff and a stool inside, jars outside
    x += [lathe([(0, 0), (2.2, 0), (2.2, 0.6), (1.0, 1.4), (0.9, 4.4), (2.0, 5.4), (2.0, 6.0), (0, 6.0)], cx, cy, ZF - 0.1, 20), sun_disk(0, 0, 2.6, -0.7, 0.7, 10).rotate((-35, 0, 0)).translate((cx, cy, ZF + 7.8))]
    x += [bowl(-20.2, -15.4, ZF - 0.1, 1.7, 1.5), jar(20.0, -15.2, ZF - 0.1, 1.8, 5.0), jar(16.2, -16.0, ZF - 0.1, 1.4, 3.4), brazier(20.0, 20.8, ZF - 0.1, 4.4, 1.9), jar(-20.2, 20.6, ZF - 0.1, 1.8, 4.4)]
    base = U([base] + x)
    sf = Surface(base)
    gr = [vine(sf, [(-13, ZF + 1), (-11.4, ZF + 9), (-14, ZF + 18), (-12, ZF + 30)], rng, 0), vine(sf, [(10, ZF + 1), (8, ZF + 8), (11, ZF + 16), (7, ZF + 24), (9, ZF + 33)], rng, 180), vine(sf, [(-5, ZF + 1), (-9, ZF + 7), (-8, ZF + 16), (-12, ZF + 22)], rng, 90),
          vine(sf, [(7, ZF + 1), (8, ZF + 9), (4, ZF + 17), (6, ZF + 21)], rng, -90), root(sf, [(-7, ZF + 0.5), (-9, ZF + 9), (-6, ZF + 18), (-9, ZF + 32)], 180, 1.9, 0.9), root(sf, [(-7, ZF + 9), (-3, ZF + 4), (-1, ZF + 0.5)], 180, 1.3, 0.8),
          root(sf, [(13, ZF + 0.6), (12, ZF + 9), (14, ZF + 18), (12, ZF + 31)], 0, 1.7, 0.9), vine(sf, [(-20, 3), (-17, 8)], rng, 0), vine(sf, [(17, 3), (20, 8)], rng, 90), vine(sf, [(-14, 3), (-18, 8)], rng, 180), vine(sf, [(4, 3), (0, 8)], rng, -90),
          fern(-21.4, -21.8, PH + 0.2, 4.4, rng), broadleaf(21.2, -22.0, PH + 0.2, 4.4, rng, 5), litter(sf, [(-24, -10, -24.4, -20), (10, 24, -24.4, -20)], 12, rng)]
    base = U([base] + gr)
    # dome: three corbelled courses, a viewing slit, knobbed crown; hollow is a 45-degree cone
    c = CLEAR + 0.1
    Rr = lambda a: ro - 0.4 + a
    dome = lathe([(0, ZW), (Rr(1.4), ZW), (Rr(2.0), ZW + 0.8), (Rr(2.0), ZW + 2.4), (Rr(0.6), ZW + 3.4), (Rr(0.1), ZW + 6.2), (Rr(-1.6), ZW + 9.2), (Rr(-2.4), ZW + 9.3), (Rr(-5.0), ZW + 13.0), (Rr(-6.0), ZW + 13.1), (Rr(-10.0), ZW + 16.6), (Rr(-11.6), ZW + 16.7),
                  (Rr(-12.4), ZW + 18.4), (Rr(-14.4), ZW + 19.4), (Rr(-14.0), ZW + 21.0), (Rr(-15.2), ZW + 22.6), (0, ZW + 23.0)], cx, cy, 0, 96)
    hol = cyl(cx, cy, ZW - 0.01, Rr(c), Rr(c) + 0.0, seg, r2=0.05)
    ribs = [turn(hull([(q, y, z) for q in (-0.8, 0.8) for y, z in ((-Rr(1.2), ZW + 3.0), (-Rr(0.9), ZW + 6.4), (-Rr(-1.0), ZW + 9.8), (-Rr(-4.4), ZW + 13.6), (-Rr(-9.6), ZW + 17.2), (-Rr(-11.0), ZW + 16.0), (-Rr(-2.0), ZW + 3.2))]), cx, cy, a) for a in range(30, 331, 30)]
    slit = [hull([(cx + s * q, y, z) for s in (-1, 1) for y in (cy - 30, cy - 2.0) for q, z in ((1.7, ZW + 4.6), (1.7, ZW + 11.0), (0.7, ZW + 12.6))])]
    sfr = [hull([(cx + s * q, y, z) for s in (-1, 1) for y, z, q in ((cy - Rr(1.0), ZW + 2.6, 3.4), (cy - Rr(1.0), ZW + 6.4, 3.4), (cy - Rr(-0.4), ZW + 10.6, 3.2), (cy - Rr(-3.6), ZW + 14.6, 2.2), (cy - Rr(-5), ZW + 2.6, 3.4), (cy - Rr(-8), ZW + 14.0, 2.2))])]
    stud = [turn(ball(0, -Rr(2.0), ZW + 1.6, 0.8, seg=12), cx, cy, a) for a in range(0, 360, 15)]
    dome = D(U([dome] + ribs + sfr + stud), [hol] + slit)
    sd = Surface(dome)
    dome = U([dome, vine(sd, [(6, ZW + 1.5), (8, ZW + 7), (5, ZW + 12), (7, ZW + 15)], rng, 180), vine(sd, [(-9, ZW + 1.5), (-6, ZW + 7), (-8, ZW + 12)], rng, 90), vine(sd, [(-8, ZW + 1.5), (-10, ZW + 6), (-7, ZW + 11)], rng, 0)])
    lim = box(-25.2, 25.2, -25.2, 25.2, 0, 200)
    return {"base": base ^ lim, "dome": dome ^ lim ^ box(-50, 50, -50, 50, ZW, 200)}


observatory.open_view = (("dome",),)


JUNGLE_PYRAMID = {
    "jungle_step_pyramid": ("Step Pyramid", (3, 3), step_pyramid),
    "jungle_sun_altar": ("Sun Altar Platform", (2, 2), sun_altar),
    "jungle_observatory": ("Star Observatory", (2, 2), observatory),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jungle_pyramid.py",
#  "items": [
#   {"id": "village:jungle_observatory", "name": "Star Observatory", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/jungle_observatory.jpg", "function": "observatory",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_step_pyramid", "name": "Step Pyramid", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/jungle_step_pyramid.jpg", "function": "step_pyramid",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_sun_altar", "name": "Sun Altar Platform", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/jungle_sun_altar.jpg", "function": "sun_altar",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}}
#  ]}
# ///

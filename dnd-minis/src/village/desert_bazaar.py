"""Desert Oasis Town (#272): Bazaar Stall Row (#275, `desert_bazaar_stalls`, 3x1), Covered Bazaar
(#276, `desert_bazaar_arcade`, 3x2) and Caravanserai (#277, `desert_caravanserai`, 4x4).

Shared desert vocabulary (village/desert_kit.py):
rounded-corner mud-brick walls (smooth plaster with patches where it has fallen away to show the
coursed bricks), protruding palm-trunk beams, pointed arches with raised frames, lattice screens,
wind-rippled sand plates, flat walkable roof lids with crenellated parapets, and small domes.
The shared helpers live in village/desert_kit.py (#466).

Roof lids locate on a vertical-sided lip that runs round the top of the wall ring (inner face flush
with the inner wall face) and a matching groove with a 45-degree peaked roof in the lid underside, so
every lid prints flat on its underside without supports.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, JoinType, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.desert_kit import (arch, basket, brick_patches, dome, FR, hatch, jar, lattice, lid_slab, lip,
                                lip_gap, open_sack, parapet, PH, prism_yz, PT, rbox, rug_roll, rug_stack,
                                sand_plate, shelf, spout, vigas, wall_lamp, wall_rug, xprism)
from village.forest_market import _lantern, _sack
from village.mtn_gatehouse import face_xf
from village.swamp_walks import _rope
from village.vkit import (G, T, D, U, bevel_plate, box, cyl, cyl_x, cyl_y, opening_cut, opening_dress,
                          pointed_shape, rod)
from village.vkit_fit import make_room


# ================================================================== #275 Bazaar Stall Row
SX, SY0, SY1 = 12.3, -4.5, 12.0     # stall wall block half-width and y range
ZW_S = 42.0


def _stall_awning(rng):
    t = fdm_pick(1.0, 1.2)
    tv = t * math.sqrt(2)
    ya, za, yb = SY0 + 0.1, 38.6, -11.0
    zb = za - (ya - yb)
    body = prism_yz([(ya, za), (yb, zb), (yb, zb - tv), (ya, za - tv)], -11.6, 11.6)
    n = np.array([-1.0, 1.0]) / math.sqrt(2)
    ribs = []
    for x in np.arange(-10.2, 10.3, 3.4):
        p = 0.3
        ribs.append(prism_yz([(ya, za - 0.1), (yb, zb - 0.1), (yb + n[0] * p, zb + n[1] * p), (ya + n[0] * p, za + n[1] * p)],
                             x - 0.8, x + 0.8))
    val = box(-11.6, 11.6, yb, yb + t, 29.6, zb)
    sc = [cyl_y(x, 29.4, 1.2, yb - 1, yb + t + 1, config.seg(24)) for x in np.arange(-10.1, 10.2, 3.37)]
    val = D(val, sc)
    poles = []
    for x in (-10.6, 10.6):
        yp = -9.6
        ztop = za - tv - (ya - yp) + 0.6
        poles.append(cyl(x, yp, PH - 0.2, 0.75, ztop - PH + 0.2, config.seg(20)))
        poles.append(Manifold.sphere(0.95, config.seg(16)).translate((x, yp, za - (ya - yp) + 0.5)))
    lamp_z = za - tv - (ya - (-7.5)) + 0.2
    lamp = _lantern(0.0, -7.5, lamp_z, r=1.2, h=3.2, cord=2.0)
    return U([body] + ribs + [val] + poles + [lamp])


def _stall_walls(rng):
    bx = (-SX, SX, SY0, SY1)
    sh = rbox(-SX, SX, SY0, SY1, PH - 0.3, ZW_S) - box(-SX + T, SX - T, SY0 + T, SY1 - T, PH - 0.1, ZW_S + 1)
    a = arch(0.0, PH, 17.0, 30.0)
    cuts = [face_xf(opening_cut(a), "front", *bx)]
    adds = [face_xf(opening_dress(a, "adobe"), "front", *bx),
            face_xf(vigas((-7.0, 0.0, 7.0), 40.5, 2.0), "front", *bx),
            face_xf(brick_patches(2 * SX - 4, PH + 2, ZW_S - 2, rng, n=3), "back", *bx),
            face_xf(vigas((-7.0, 0.0, 7.0), 40.5, 0.5), "back", *bx)]
    walls = D(U([sh] + adds), cuts)
    walls = walls + lip(-SX + T, SX - T, SY0 + T, SY1 - T, ZW_S)
    lamp = _lantern(0.0, SY0 + 1.2, PH + 30.3, r=1.3, h=3.4, cord=3.0)
    return U([walls, lamp])


def _stall_goods(kind, rng):
    yi1 = SY1 - T                        # back wall inner face
    g = []
    keep = [(-10.6, -9.6, 1.6), (10.6, -9.6, 1.6)]
    if kind == "rugs":
        g.append(wall_rug(0.0, yi1, PH + 9.0, 12.0, 16.0, sgn=-1))
        for x, y, h in ((-8.0, 7.8, 15.0), (-8.2, 4.6, 12.0), (-5.0, 8.0, 13.0)):
            g.append(rug_roll(x, y, PH - 0.1, 1.4, h))
        g.append(rug_stack(5.5, 5.8, PH - 0.1, 6.5, 4.4, 4))
        rug = box(-7.0, 5.0, -11.8, -6.0, PH - 0.2, PH + 0.5)
        brd = box(-7.0, 5.0, -11.8, -6.0, PH + 0.4, PH + 0.8) - box(-5.8, 3.8, -10.6, -7.2, PH, PH + 2)
        g += [rug, brd, rug_stack(8.0, -8.0, PH - 0.1, 4.0, 3.0, 2)]
        keep += [(-1.0, -8.9, 7.2), (8.0, -8.0, 3.2)]
    elif kind == "pots":
        g.append(shelf(-8.0, 8.0, yi1, PH + 15.0, sgn=-1))
        for x, R, h in ((-6.0, 1.2, 3.6), (-2.2, 1.0, 3.0), (1.6, 1.3, 4.0), (5.6, 1.1, 3.2)):
            g.append(jar(x, yi1 - 1.6, PH + 15.8, R, h))
        for x, y, R, h, hd in ((-6.5, 3.6, 2.2, 7.0, False), (-2.4, 6.8, 1.8, 6.0, False), (5.0, 5.0, 2.4, 8.0, True),
                               (6.6, 0.0, 1.5, 4.5, False)):
            g.append(jar(x, y, PH - 0.1, R, h, hd))
        out = ((-6.5, -8.6, 1.7, 5.0, False), (-2.6, -9.4, 2.0, 6.5, False), (1.4, -8.0, 1.5, 4.5, True),
               (6.0, -9.0, 1.8, 5.5, False))
        for x, y, R, h, hd in out:
            g.append(jar(x, y, PH - 0.1, R, h, hd))
            keep.append((x, y, R + 0.8))
    else:  # spices
        g.append(box(-8.5, 8.5, 5.6, yi1 + 0.3, PH - 0.1, PH + 9.0))
        g.append(box(-8.9, 8.9, 5.2, yi1 + 0.3, PH + 9.0, PH + 9.8))
        for x in (-6.0, -2.0, 2.0, 6.0):
            g.append(basket(x, 7.6, PH + 9.7, 1.7, 1.4))
        g.append(box(-8.0, 4.0, -10.6, -6.4, PH - 0.1, PH + 3.4))
        for x in fdm_pick((-5.8, -2.0, 1.8), (-6.0, -2.0, 2.0)):  # FDM baskets grow to r 1.9: keep 0.2 mm apart
            g.append(basket(x, -8.5, PH + 3.3, 1.6, 1.4))
        g += [open_sack(7.0, -7.4, PH - 0.1), open_sack(-6.0, 2.0, PH - 0.1, 1.8, 3.4), open_sack(-2.0, 3.2, PH - 0.1, 1.6, 3.0),
              _sack(5.5, 2.5, PH - 0.1)]
        # string of dried peppers hung across the arch head
        g.append(_rope((-6.5, SY0 + 1.2, PH + 24.0), (6.5, SY0 + 1.2, PH + 24.0), 2.0, config.r_haft(0.45)))
        for k in range(1, 6):
            tt = k / 6.0
            xx = -6.5 + 13.0 * tt
            zz = PH + 24.0 - 2.0 * 4 * tt * (1 - tt)
            g.append(Manifold.sphere(1.0, config.seg(12)).scale((0.7, 0.7, 1.4)).translate((xx, SY0 + 1.2, zz - 1.3)))
        keep += [(-2.0, -8.5, 7.0), (7.0, -7.4, 2.6)]
    return U(g), keep


def _stall_segment(kind, rng):
    goods, keep = _stall_goods(kind, rng)
    plate = sand_plate(-12.65, 12.65, -12.65, 12.65, rng, keep=keep, rip_boxes=[(-11.6, 11.6, -11.6, SY0 - 0.6)])
    seg_ = U([plate, _stall_walls(rng), _stall_awning(rng), goods])
    return seg_ ^ box(-12.65, 12.65, -12.65, 12.65, -1, 200)


def _stall_roof(rng, k):
    inner = (-SX + T, SX - T, SY0 + T, SY1 - T)
    slab = lid_slab(-SX, SX, SY0, SY1, ZW_S, inner)
    zt = ZW_S + FR
    par = parapet(-SX, SX, SY0, SY1, zt)
    parts = [slab, par, spout(4.0, SY0 + 0.4, zt + 0.3, -90.0)]
    if k == 1:
        parts.append(dome(0.0, 4.0, zt - 0.1, 5.0))
        # potter's stock set out on the roof beside the dome
        parts += [jar(-7.5, 0.0, zt - 0.1, 1.6, 4.6), jar(-7.5, 6.0, zt - 0.1, 1.4, 4.0, True),
                  jar(7.5, 1.0, zt - 0.1, 1.5, 4.4), _sack(7.5, 7.0, zt - 0.1)]
    elif k == 0:
        parts.append(hatch(-3.5, 4.0, zt))
        # rolled carpet, water jars and a sack stored on the roof
        parts.append(cyl_x(8.0, zt + 1.3, 1.3, 2.5, 8.5, config.seg(24)))
        # first jar at y -0.3: at y 0 its handle (FDM r 0.5) was tangent to the open hatch leaf (y 0.5) (#511)
        parts += [jar(4.0, -0.3, zt - 0.1, 1.5, 4.2, True), jar(7.6, 0.4, zt - 0.1, 1.3, 3.6), _sack(-7.0, -0.6, zt - 0.1)]
    else:
        parts.append(hatch(-3.5, 4.0, zt))
        # spices drying on a mat in the sun
        parts.append(box(1.5, 10.0, -1.6, 9.6, zt - 0.1, zt + 0.5))
        parts += [basket(x, y, zt + 0.4, 1.9, 1.2) for x, y in ((3.8, 0.6), (7.8, 0.6), (3.8, 4.6), (7.8, 4.6), (5.8, 8.0))]
    return U(parts)


def desert_bazaar_stalls(seed=275):
    """Bazaar Stall Row (3x1). Pieces: three interchangeable stall segments (rugs, pots, spices), each on
    its own 1x1 sand plate with identical plain party walls so they butt together in any order (or repeat),
    and a flat roof lid for each."""
    rng = np.random.default_rng(seed)
    out = {}
    for k, (kind, cx) in enumerate((("rugs", -G), ("pots", 0.0), ("spices", G))):
        out[f"stall_{kind}"] = _stall_segment(kind, rng).translate((cx, 0, 0))
        out[f"roof_{kind}"] = _stall_roof(rng, k).translate((cx, 0, 0))
    return out


desert_bazaar_stalls.open_view = (("roof_rugs", "roof_pots", "roof_spices"),)


# ================================================================== #276 Covered Bazaar
AX, AY = 37.3, 23.6          # outer wall half-sizes
AT = 2.4
SW = 13.4                    # street half-width (inner face of the arcade walls)
ZW_A = 44.0
SHOPS = ((-24.4, 21.0), (0.0, 23.0), (24.4, 21.0))   # shop centre x, width


def _vault_cs(s, grow=0.0):
    """Pointed vault section (y, z from the springing line): equilateral arcs up to their 45-degree points,
    then straight 45-degree lines to the apex, so every ceiling face is at least 45 degrees."""
    n = 24
    pts = [(-s, -6.0), (s, -6.0)]
    for k in range(n + 1):
        a = math.radians(45.0 * k / n)
        pts.append((-s + 2 * s * math.cos(a), 2 * s * math.sin(a)))
    pts.append((0.0, s * (math.sqrt(2) - 1) + s * math.sqrt(2)))
    for k in range(n, -1, -1):
        a = math.radians(45.0 * k / n)
        pts.append((s - 2 * s * math.cos(a), 2 * s * math.sin(a)))
    cs = CrossSection([pts])
    return cs.offset(grow, JoinType.Miter, 2.0) if grow else cs


def _arcade_base(rng):
    plate = bevel_plate(-38.05, 38.05, -25.35, 25.35, PH, 0.6)
    bx = (-AX, AX, -AY, AY)
    sh = rbox(-AX, AX, -AY, AY, PH - 0.3, ZW_A) - box(-AX + AT, AX - AT, -AY + AT, AY - AT, PH - 0.1, ZW_A + 1)
    inner = [box(-AX + 1, AX - 1, s * SW, s * (SW + AT), PH - 0.3, ZW_A) if s > 0 else
             box(-AX + 1, AX - 1, -SW - AT, -SW, PH - 0.3, ZW_A) for s in (-1, 1)]
    parts_x = []
    for px in (-12.7, 12.7):
        for s in (-1, 1):
            y0, y1 = sorted((s * (SW + 1), s * (AY - 1)))
            parts_x.append(box(px - 1.2, px + 1.2, y0, y1, PH - 0.3, ZW_A))
    cuts, adds = [], []
    # entrances: pointed arches through both end walls, rectangular raised frame (alfiz) round each
    for face in ("left", "right"):
        a = arch(0.0, PH, 24.0, 34.0)
        cuts.append(face_xf(opening_cut(a), face, *bx))
        adds.append(face_xf(opening_dress(a, "adobe"), face, *bx))
        fr = box(-15.6, 15.6, -0.6, 0.3, PH, PH + 39.4) - box(-14.2, 14.2, -1, 1, PH - 1, PH + 38.0)
        adds.append(face_xf(fr - opening_cut(arch(0.0, PH, 24.0, 34.0)), face, *bx))
        # inscription band above the frame
        band = box(-13.0, 13.0, -0.4, 0.3, PH + 40.2, PH + 41.4)
        notches = [box(u - 0.3, u + 0.3, -1, 1, PH + 40.5, PH + 41.1) for u in np.arange(-12.0, 12.1, 1.5)]
        adds.append(face_xf(D(band, notches), face, *bx))
        adds.append(face_xf(brick_patches(2 * AY - 4, PH + 2, ZW_A - 2, rng, n=2, avoid=[(-16.5, 16.5, 0, 50)]), face, *bx))
    for face in ("front", "back"):
        L = 2 * AX
        us = [-cx if face == "back" else cx for cx, _w in SHOPS]
        for u in us:
            c, a = lattice(u, PH + 20.0, 6.0, 8.0)
            cuts.append(face_xf(c, face, *bx))
            adds.append(face_xf(a, face, *bx))
        avoid = [(u - 6, u + 6, PH + 16, PH + 32) for u in us]
        adds.append(face_xf(brick_patches(L - 4, PH + 2, ZW_A - 4, rng, n=4, avoid=avoid), face, *bx))
        adds.append(face_xf(vigas(np.arange(-33.0, 33.1, 6.0), ZW_A - 2.5, 1.5), face, *bx))
    # shop arches in the arcade walls, facing the street
    arc_cuts, arc_adds = [], []
    for s, face in ((-1, "back"), (1, "front")):
        wb = (-AX, AX, -SW - AT, -SW) if s < 0 else (-AX, AX, SW, SW + AT)
        for cx, w in SHOPS:
            u = -cx if face == "back" else cx
            a = arch(u, PH, 15.0, 30.0)
            arc_cuts.append(face_xf(opening_cut(a), face, *wb))
            arc_adds.append(face_xf(opening_dress(a, "adobe"), face, *wb))
        # wall lamps between the shops
        for x in (-12.7, 12.7):
            arc_adds.append(wall_lamp(x, s * SW, PH + 32.0, sgn=-s))
    body = D(U([sh] + inner + parts_x), cuts + arc_cuts)
    # street paving with flag joints, entering through both arches
    pav = box(-AX - 0.6, AX + 0.6, -SW + 0.01, SW - 0.01, PH - 0.2, PH + 0.4)
    joints = [box(-AX - 1, AX + 1, y - 0.2, y + 0.2, PH + 0.1, PH + 1) for y in np.arange(-SW + 4.4, SW - 1, 4.4)]
    for k, y in enumerate(np.arange(-SW, SW, 4.4)):
        off = 2.6 if k % 2 else 0.0
        joints += [box(x - 0.2, x + 0.2, y, y + 4.4, PH + 0.1, PH + 1) for x in np.arange(-AX + off, AX, 5.2)]
    pav = D(pav, joints)
    goods = _arcade_goods(rng)
    base = U([plate, body] + adds + arc_adds + [pav, goods, lip(-AX + AT, AX - AT, -AY + AT, AY - AT, ZW_A)])
    return base ^ box(-38.05, 38.05, -25.35, 25.35, -1, 200)


def _arcade_goods(rng):
    g = []
    yb = AY - AT                  # back wall inner face (|y|)
    for s in (-1, 1):
        for i, (cx, w) in enumerate(SHOPS):
            yf = s * yb
            g.append(shelf(cx - w / 2 + 1.5, cx + w / 2 - 1.5, yf, PH + 16.0, sgn=-s, d=2.4))
            ymid = s * (SW + AT + (yb - SW - AT) / 2)
            kind = (i + (s > 0)) % 3
            if kind == 0:   # pottery
                for dx, R, h in ((-6.0, 0.9, 2.8), (-2.0, 1.0, 3.2), (2.0, 0.8, 2.6), (6.0, 1.0, 3.0)):
                    g.append(jar(cx + dx, yf - s * 1.3, PH + 16.8, R, h))
                for dx, R, h in ((-6.5, 1.6, 5.0), (6.0, 1.7, 5.5)):
                    g.append(jar(cx + dx, ymid, PH - 0.1, R, h, dx > 0))
            elif kind == 1:  # carpets
                g.append(wall_rug(cx, yf, PH + 18.6, 10.0, 12.0, sgn=-s))
                g.append(rug_stack(cx - 5.5, ymid, PH - 0.1, 5.0, 2.8, 3))
                g.append(rug_roll(cx + 6.0, ymid, PH - 0.1, 1.2, 12.0))
                g.append(rug_roll(cx + 3.6, ymid + 0.3 * s, PH - 0.1, 1.2, 10.0))
            else:            # spices and copper
                for dx in (-6.0, -2.0, 2.0, 6.0):
                    g.append(basket(cx + dx, yf - s * 1.4, PH + 16.8, 1.0, 1.0))
                g += [open_sack(cx - 5.5, ymid, PH - 0.1, 1.6, 3.2), open_sack(cx - 1.5, ymid, PH - 0.1, 1.5, 3.0),
                      jar(cx + 5.0, ymid, PH - 0.1, 1.8, 4.5, True)]
    # street traffic: a hand cart of sacks and a pile of baskets
    g.append(box(-6.0, 2.0, -3.5, 3.5, PH + 2.4, PH + 3.4))
    for x in (-4.6, 0.6):
        g.append(cyl_y(x, PH + 2.2, 2.0, -4.6, -3.6, config.seg(32)) + cyl_y(x, PH + 2.2, 2.0, 3.6, 4.6, config.seg(32)))
    g.append(cyl_y(-4.6, PH + 2.2, 0.6, -4.6, 4.6) + cyl_y(0.6, PH + 2.2, 0.6, -4.6, 4.6))
    g.append(rod((2.0, -2.5, PH + 3.0), (8.0, -2.5, PH + 0.5), 0.6) + rod((2.0, 2.5, PH + 3.0), (8.0, 2.5, PH + 0.5), 0.6))
    g += [_sack(-3.5, -1.5, PH + 3.3), _sack(-1.0, 1.4, PH + 3.3)]
    g += [basket(18.0, 6.0, PH + 0.3, 2.0, 1.8), basket(21.0, 7.5, PH + 0.3, 1.8, 1.6), basket(19.5, 9.5, PH + 2.0, 1.6, 1.4)]
    g.append(box(17.5, 22.5, 5.5, 10.5, PH + 0.3, PH + 2.1))
    return U(g)


def _arcade_roof(rng):
    inner = (-AX + AT, AX - AT, -AY + AT, AY - AT)
    slab = lid_slab(-AX, AX, -AY, AY, ZW_A, inner)
    vi = _vault_cs(SW)
    vo = _vault_cs(SW, AT)
    inner_v = xprism(vi, -AX + AT, AX - AT).translate((0, 0, ZW_A))
    outer_v = xprism(vo, -AX, AX).translate((0, 0, ZW_A))
    bands = [xprism(_vault_cs(SW, AT + 0.6), x - 1.0, x + 1.0).translate((0, 0, ZW_A)) for x in (-24.4, -12.7, 0.0, 12.7, 24.4)]
    vault = U([outer_v] + bands) ^ box(-AX, AX, -AY, AY, ZW_A, 200)
    apex_o = ZW_A + SW * (2 * math.sqrt(2) - 1) + AT * math.sqrt(2)
    zt = ZW_A + FR
    # light openings along the crown, each with a raised collar
    lights, collars = [], []
    for x in (-30.0, -18.0, -6.0, 6.0, 18.0, 30.0):
        lights.append(cyl(x, 0, ZW_A + 10.0, 2.0, 40.0, config.seg(32)))
        collars.append(cyl(x, 0, apex_o - 3.0, 3.4, 4.2, config.seg(32)))
    # small round windows in both end tympana
    tymp = [cyl_x(0.0, ZW_A + 11.0, 2.6, s * AX - 4, s * AX + 4, config.seg(32)) for s in (-1, 1)]
    tymp_bars = [box(min(s * AX, s * (AX - AT)), max(s * AX, s * (AX - AT)), -fdm_pick(0.4, 0.55), fdm_pick(0.4, 0.55), ZW_A + 8.4, ZW_A + 13.6) for s in (-1, 1)]
    roof = U([slab, vault] + collars)
    roof = D(roof, [inner_v] + lights + tymp)
    roof = U([roof] + [b ^ cyl_x(0.0, ZW_A + 11.0, 2.7, -AX - 1, AX + 1, config.seg(32)) for b in tymp_bars])
    par = parapet(-AX, AX, -AY, AY, zt)
    par = D(par, [outer_v.translate((0, 0, 0))])
    domes = [dome(0.0, s * 18.9, zt - 0.1, 3.8) for s in (-1, 1)]
    spouts = [spout(x, s * (AY - 0.4), zt + 0.3, 90.0 * s, L=1.6) for x in (-30.0, 30.0) for s in (-1, 1)]
    return U([roof, par, hatch(26.0, -18.6, zt, 5.0, 5.0)] + domes + spouts)


@make_room(("base", "roof"))
def desert_bazaar_arcade(seed=276):
    """Covered Bazaar (3x2). Pieces: base (sand plate, walls, arcades with six shops, paved street,
    entrances, goods) and roof (flat terraces with parapets and domes, pointed vault with light openings)."""
    rng = np.random.default_rng(seed)
    return {"base": _arcade_base(rng), "roof": _arcade_roof(rng)}


desert_bazaar_arcade.open_view = (("roof",),)


# ================================================================== #277 Caravanserai
CO, CT = 47.0, 3.0           # outer wall half-size and thickness
CI = CO - CT                 # 44.0 outer wall inner face
KI, KT = 24.0, 3.2           # courtyard half-size and court wall thickness
KO = KI + KT                 # 27.2
ZW_C = 40.0
TOW = (45.5, 5.2, 4.8)       # corner tower centre offset, base and top radius
GW = 12.6                    # half-width of the gate passage / back iwan
FX_C = 50.75


def _tower(x, y):
    c, r0, r1 = TOW
    sg = config.seg(64)
    zt = 48.0
    t = cyl(x, y, PH - 0.3, r0, zt - PH + 0.3, sg, r2=r1)
    bands = [cyl(x, y, z, r0 - (r0 - r1) * (z - PH) / (zt - PH) + 0.25, 1.0, sg) for z in (20.0, ZW_C - 1.0)]
    para = cyl(x, y, zt - 0.1, r1 + 0.2, 3.4, sg)
    notches = [box(-0.9, 0.9, 0, r1 + 2, zt + 2.0, zt + 4).rotate((0, 0, a)).translate((x, y, 0)) for a in range(0, 360, 45)]
    top = cyl(x, y, zt + 1.4, r1 - 1.0, 3, sg)
    slits = [box(-0.5, 0.5, r1 - 1.0, r1 + 2, z, z + 4.0).rotate((0, 0, a)).translate((x, y, 0))
             for a, z in ((math.degrees(math.atan2(y, x)) - 90 + 45, 28.0), (math.degrees(math.atan2(y, x)) - 90 - 45, 12.0))]
    return D(U([t, para] + bands), notches + [top] + slits)


def _carav_walls(rng):
    bo = (-CO, CO, -CO, CO)
    outer = rbox(-CO, CO, -CO, CO, PH - 0.3, ZW_C) - box(-CI, CI, -CI, CI, PH - 0.1, ZW_C + 1)
    court = box(-KO, KO, -KO, KO, PH - 0.3, ZW_C) - box(-KI, KI, -KI, KI, PH - 1, ZW_C + 1)
    walls = [outer, court]
    # corner partitions (continuing the court wall lines out to the outer wall on the left and right)
    for sx in (-1, 1):
        for sy in (-1, 1):
            x0, x1 = sorted((sx * KO, sx * (CI + 0.5)))
            y0, y1 = sorted((sy * KI, sy * KO))
            walls.append(box(x0, x1, y0, y1, PH - 0.3, ZW_C))
    # gate passage and iwan side walls; side-room partitions
    for sy in (-1, 1):
        for sx in (-1, 1):
            x0, x1 = sorted((sx * GW, sx * (GW + T)))
            y0, y1 = sorted((sy * (KO - 0.5), sy * (CI + 0.5)))
            walls.append(box(x0, x1, y0, y1, PH - 0.3, ZW_C))
        for sx in (-1, 1):
            for yy in (-8.0, 8.0):
                x0, x1 = sorted((sx * (KO - 0.5), sx * (CI + 0.5)))
                walls.append(box(x0, x1, yy - T / 2, yy + T / 2, PH - 0.3, ZW_C))
    cuts, adds = [], []
    # grand gate: arch through the outer wall, pishtaq in front of it
    ga = arch(0.0, PH, 24.0, 34.0)
    cuts.append(face_xf(opening_cut(ga, CT), "front", *bo))
    pish = box(-17.0, 17.0, -49.4, -CO + 0.3, PH - 0.3, 56.0)
    pcut = pointed_shape(0.0, PH, 24.0, 34.0, -49.4 - 1, -CO + 2)
    recess = box(-14.6, 14.6, -49.4 - 1, -48.4, PH, 52.0)
    merl = [box(x - 1.2, x + 1.2, -49.4 - 1, -CO + 1, 54.6, 57) for x in np.arange(-14.0, 14.1, 4.0)]
    pish = D(pish, [pcut, recess] + merl)
    band = box(-13.0, 13.0, -48.9, -48.3, PH + 41.0, PH + 43.0)
    band = D(band, [box(u - 0.3, u + 0.3, -50, -48.6, PH + 41.4, PH + 42.6) for u in np.arange(-12.0, 12.1, 1.5)])
    frame = pointed_shape(0.0, PH, 24.0, 34.0, -48.9, -48.3, grow=1.6) - pointed_shape(0.0, PH - 1, 24.0, 35.0, -50, -47)
    frame = frame ^ box(-14.6, 14.6, -50, -47, PH, 52.0)
    adds += [pish, band, frame]
    for x in (-15.8, 15.8):    # flanking engaged columns
        adds.append(cyl(x, -48.6, PH - 0.3, 1.2, 54.0, config.seg(24)))
        adds.append(Manifold.sphere(1.6, config.seg(24)).translate((x, -48.6, 54.0)))
    # gate passage: court-side arch; doors into the guard rooms; iwan arch on the back side
    cuts.append(pointed_shape(0.0, PH, 22.0, 32.0, -KO - 1, -KI + 1))
    adds.append(pointed_shape(0.0, PH, 22.0, 32.0, -KI - 0.3, -KI + 0.6, grow=1.4) - pointed_shape(0.0, PH - 1, 22.0, 33.0, -KI - 1, -KI + 1))
    cuts.append(pointed_shape(0.0, PH, 22.0, 34.0, KI - 1, KO + 1))
    adds.append(pointed_shape(0.0, PH, 22.0, 34.0, KI - 0.6, KI + 0.3, grow=1.4) - pointed_shape(0.0, PH - 1, 22.0, 35.0, KI - 1, KI + 1))
    for sy in (-1, 1):
        for sx in (-1, 1):
            # pointed doorway (9 x 30 mm) from the passage / iwan into each side room
            yc = sy * (KO + CI) / 2
            xa, xb = sorted((sx * (GW - 1), sx * (GW + T + 1)))
            cuts.append((box(xa, xb, yc - 4.5, yc + 4.5, PH, PH + 30.0 - 9.0 * math.sqrt(3) / 2)
                 + (cyl_x(yc - 4.5, PH + 30.0 - 9.0 * math.sqrt(3) / 2, 9.0, xa, xb)
                    ^ cyl_x(yc + 4.5, PH + 30.0 - 9.0 * math.sqrt(3) / 2, 9.0, xa, xb)
                    ^ box(xa, xb, yc - 4.5, yc + 4.5, PH, PH + 31))))
    # court-side arches for the rooms on the left and right; blind niches on the front and back runs
    for sx, face in ((-1, "right"), (1, "left")):
        wb = (-KO, -KI, -KI, KI) if sx < 0 else (KI, KO, -KI, KI)
        ops = [arch(u, PH, 10.0, 30.0) for u in (-16.6, 0.0, 16.6)]
        for o in ops:
            cuts.append(face_xf(opening_cut(o, KT), face, *wb))
            adds.append(face_xf(opening_dress(o, "adobe", KT), face, *wb))
    for sy, face in ((-1, "back"), (1, "front")):
        wb = (-KI, KI, -KO, -KI) if sy < 0 else (-KI, KI, KI, KO)
        for u in (-19.0, 19.0):
            n = pointed_shape(u, PH + 4.0, 6.0, 24.0, -1, 0.8)
            ring = pointed_shape(u, PH + 4.0, 6.0, 24.0, -0.5, 0.3, grow=1.0) - pointed_shape(u, PH + 3.0, 6.0, 25.0, -1, 1)
            cuts.append(face_xf(n, face, *wb))
            adds.append(face_xf(ring, face, *wb))
    # outer faces: brick patches, vigas, arrow slits, lattice windows on the back
    for face in ("front", "right", "back", "left"):
        L = 2 * CO
        us = [u for u in np.arange(-35.0, 35.1, 7.0) if not (face == "front" and abs(u) < 19.5)]
        adds.append(face_xf(vigas(us, ZW_C - 2.5, 2.5, CT), face, *bo))
        sl = [u for u in (-28.0, -14.0, 14.0, 28.0) if not (face == "front" and abs(u) < 19.5)]
        if face == "back" and config.FDM:  # the +-14 splays cut the iwan side-wall ends (x 12.6-15.0) to slivers (#507)
            sl = [math.copysign(18.0, u) if abs(u) == 14.0 else u for u in sl]
        for u in sl:
            cuts.append(face_xf(opening_cut({"kind": "slit", "u": u, "z0": PH + 18.0, "w": 1.4, "h": 9.0}, CT), face, *bo))
        avoid = [(u - 3, u + 3, PH + 15, PH + 29) for u in sl] + ([(-20, 20, 0, 60)] if face == "front" else [])
        if face == "back":
            for u in (-6.0, 6.0):
                c, a = lattice(u, PH + 22.0, 5.0, 7.0, CT)
                cuts.append(face_xf(c, face, *bo))
                adds.append(face_xf(a, face, *bo))
            avoid += [(-10, 10, PH + 18, PH + 32)]
        adds.append(face_xf(brick_patches(L - 16, PH + 2, ZW_C - 5, rng, n=5, avoid=avoid), face, *bo))
    body = D(U(walls), cuts)
    towers = [_tower(sx * TOW[0], sy * TOW[0]) for sx in (-1, 1) for sy in (-1, 1)]
    return U([body] + adds + towers)


def _well(rng):
    sg = config.seg(64)
    curb = cyl(0, 0, PH - 0.2, 5.6, 6.0, sg) - cyl(0, 0, PH + 1.0, 3.9, 8, sg)
    stones = []
    for k in range(16):
        a = 360.0 * k / 16
        stones.append(box(3.95, 5.9, -0.95, 0.95, PH + 0.6 + (k % 2) * 2.4, PH + 2.8 + (k % 2) * 2.4).rotate((0, 0, a + (k % 2) * 11.25)))
    rim = cyl(0, 0, PH + 5.6, 6.0, 1.0, sg) - cyl(0, 0, PH + 5, 3.6, 3, sg)
    water = cyl(0, 0, PH + 0.9, 3.95, 0.3, sg)
    posts = [box(x - 0.9, x + 0.9, -0.9, 0.9, PH + 6.0, PH + 21.0) for x in (-4.8, 4.8)]
    beam = box(-6.2, 6.2, -1.0, 1.0, PH + 20.0, PH + 22.0)
    wheel = cyl_y(0, PH + 18.0, 1.8, -0.6, 0.6, config.seg(32))
    hang = box(-0.4, 0.4, -0.6, 0.6, PH + 18.0, PH + 20.1)
    rope = rod((1.8, 0, PH + 18.0), (4.7, 0, PH + 9.6), config.r_haft(0.45), config.seg(12))
    bucket = cyl(4.7, 0, PH + 6.5, 1.5, 2.6, config.seg(24), r2=1.7) - cyl(4.7, 0, PH + 7.3, 1.1, 3, config.seg(24))
    bail = rod((3.3, 0, PH + 9.0), (4.7, 0, PH + 9.8), config.r_haft(0.4), config.seg(12)) + rod((6.1, 0, PH + 9.0), (4.7, 0, PH + 9.8), config.r_haft(0.4), config.seg(12))
    return U([curb] + stones + [rim, water] + posts + [beam, wheel, hang, rope, bucket, bail])


def _court(rng):
    g = [_well(rng)]
    # paving ring round the well and a path to the gate
    pav = cyl(0, 0, PH - 0.2, 10.5, 0.6, config.seg(64)) + box(-5.0, 5.0, -KI - 0.5, -8.0, PH - 0.2, PH + 0.4)
    joints = [box(-12, 12, y - 0.2, y + 0.2, PH + 0.1, PH + 1) for y in np.arange(-KI + 3.0, -8.0, 3.6)]
    joints += [box(-0.2, 0.2, -12, 12, PH + 0.1, PH + 1).rotate((0, 0, a)) ^ (cyl(0, 0, 0, 10.6, 5) - cyl(0, 0, 0, 6.0, 5))
               for a in range(0, 180, 30)]
    joints.append(cyl(0, 0, PH + 0.1, 8.4, 1, config.seg(64)) - cyl(0, 0, PH, 8.0, 2, config.seg(64)))
    g.append(D(pav, joints))
    # water trough, hitching rail, bales and sacks
    tr = box(11.0, 14.6, -9.0, 3.0, PH - 0.2, PH + 3.6) - box(11.9, 13.7, -8.1, 2.1, PH + 1.0, PH + 5)
    g.append(tr)
    g.append(box(11.9, 13.7, -8.1, 2.1, PH + 1.0, PH + 2.6))   # water in the trough
    for y in (-18.0, -12.0):
        g.append(cyl(-16.0, y, PH - 0.2, 0.9, 9.2, config.seg(20)))
    g.append(rod((-16.0, -18.6, PH + 8.6), (-16.0, -11.4, PH + 8.6), 0.8, config.seg(16)))
    for x, y in ((-18.0, 14.0), (-13.5, 15.2), (-16.0, 18.4)):
        g.append(_sack(x, y, PH - 0.1))
    g.append(box(14.0, 20.0, 14.0, 20.0, PH - 0.1, PH + 4.0))
    g.append(box(15.0, 19.0, 15.0, 19.0, PH + 3.9, PH + 6.5))
    g += [jar(19.0, 9.0, PH - 0.1, 1.8, 5.5, True), jar(16.4, 10.0, PH - 0.1, 1.5, 4.2)]
    # packed earth: shallow random cracks
    cr = []
    for _ in range(26):
        x, y = rng.uniform(-KI + 2, KI - 2), rng.uniform(-KI + 2, KI - 2)
        if math.hypot(x, y) < 12 or (abs(x) < 6 and y < -6) or (10 < x < 21 and -10 < y < 21) or (x < -11 and abs(y) > 9):
            continue
        L = rng.uniform(2.5, 5.0)
        cr.append(box(-L / 2, L / 2, -0.17, 0.17, PH - 0.3, PH + 1).rotate((0, 0, rng.uniform(0, 180))).translate((x, y, 0)))
    return U(g), cr


def _rooms(rng):
    """Room furnishings: bedrolls and saddle bags in the side rooms, stores in the guard rooms."""
    g = []
    for sx in (-1, 1):
        x = sx * (KO + CI) / 2
        for yc in (-16.6, 0.0, 16.6):
            g.append(cyl_y(x + sx * 4.0, PH + 1.3, 1.4, yc - 4.0, yc + 4.0, config.seg(24)))
            g.append(cyl_y(x + sx * 1.0, PH + 1.3, 1.4, yc - 4.0, yc + 4.0, config.seg(24)))
            g.append(_sack(x - sx * 3.5, yc + 4.0, PH - 0.1))
    for sy in (-1, 1):
        for sx in (-1, 1):
            yc = sy * (KO + CI) / 2
            g.append(box(sx * 30.0 - 3, sx * 30.0 + 3, yc - 3, yc + 3, PH - 0.1, PH + 6.0))
            g += [jar(sx * 22.0, yc + 3.5, PH - 0.1, 1.8, 5.5), jar(sx * 25.0, yc + 4.0, PH - 0.1, 1.5, 4.5, True),
                  _sack(sx * 36.0, yc - 3.0, PH - 0.1), _sack(sx * 38.0, yc + 2.0, PH - 0.1)]
    # gate leaves folded back against the passage walls
    for sx in (-1, 1):
        x0, x1 = sorted((sx * (GW - 1.2), sx * GW))
        leaf = box(x0, x1, -CI + 0.6, -CI + 12.6, PH, PH + 32.0)
        gr = [box(x0 - 1 if sx > 0 else x1 - 0.3, x0 + 0.3 if sx > 0 else x1 + 1, y - 0.17, y + 0.17, PH - 1, PH + 33)
              for y in np.arange(-CI + 2.6, -CI + 12.0, 2.6)]
        studs = [Manifold.sphere(0.55, config.seg(12)).translate(((x0 if sx > 0 else x1), y, z))
                 for y in (-CI + 3.9, -CI + 9.1) for z in np.arange(PH + 5, PH + 30, 6.0)]
        g.append(U([D(leaf, gr)] + studs))
    return U(g)


def _carav_base(rng):
    keep = []
    plate = sand_plate(-FX_C, FX_C, -FX_C, FX_C, rng, keep=[(sx * TOW[0], sy * TOW[0], TOW[1] + 1.0) for sx in (-1, 1) for sy in (-1, 1)],
                       rip_boxes=[(-FX_C + 1.1, FX_C - 1.1, -FX_C + 1.1, -CO - 2.8), (-FX_C + 1.1, FX_C - 1.1, CO + 0.4, FX_C - 1.1),
                                  (-FX_C + 1.1, -CO - 0.4, -CO, CO), (CO + 0.4, FX_C - 1.1, -CO, CO)])
    del keep
    court, cracks = _court(rng)
    walls = _carav_walls(rng)
    lips = [lip(-CI, CI, -CI, -KO, ZW_C), lip(-CI, CI, KO, CI, ZW_C),
            lip(-CI, -KO, -KI - 5, KI + 5, ZW_C) ^ box(-CO, 0, -KI, KI, 0, 99),
            lip(KO, CI, -KI - 5, KI + 5, ZW_C) ^ box(0, CO, -KI, KI, 0, 99)]
    base = U([D(plate, [c for c in cracks]), walls, court, _rooms(rng)] + lips)
    return base ^ box(-FX_C, FX_C, -FX_C, FX_C, -1, 200)


def _carav_roofs(rng):
    zt = ZW_C + FR
    split = KI      # the front and back lids cover the corner partitions; the side lids stop at their inner faces
    towers = [cyl(sx * TOW[0], sy * TOW[0], ZW_C - 2, TOW[1] + 0.45, 20, config.seg(64)) for sx in (-1, 1) for sy in (-1, 1)]
    out = {}
    specs = {
        "roof_front": ((-CO, CO, -CO, -split), (-CI, CI, -CI, -KO), ("front", "left", "right")),
        "roof_back": ((-CO, CO, split, CO), (-CI, CI, KO, CI), ("back", "left", "right")),
        "roof_left": ((-CO, -split, -split, split), (-CI, -KO, -KI - 5, KI + 5), ("left",)),
        "roof_right": ((split, CO, -split, split), (KO, CI, -KI - 5, KI + 5), ("right",)),
    }
    for name, (rect, inner, faces) in specs.items():
        x0, x1, y0, y1 = rect
        # side lids: the groove runs out through both ends (open-ended lip bars on the base)
        slab = box(x0, x1, y0, y1, ZW_C, zt) - lip(*inner, ZW_C, grow=lip_gap())
        # round only the outer corners
        slab = slab ^ rbox(-CO, CO, -CO, CO, ZW_C - 1, zt + 1)
        par = parapet(-CO, CO, -CO, CO, zt, faces=faces) ^ box(x0, x1, y0, y1, ZW_C, 80)
        # low curb along the court edge
        curb = []
        if name == "roof_front":
            curb.append(box(-KI, KI, -KI - PT, -KI, zt - 0.1, zt + 1.6))
        elif name == "roof_back":
            curb.append(box(-KI, KI, KI, KI + PT, zt - 0.1, zt + 1.6))
        elif name == "roof_left":
            curb.append(box(-KI - PT, -KI, -split, split, zt - 0.1, zt + 1.6))
        else:
            curb.append(box(KI, KI + PT, -split, split, zt - 0.1, zt + 1.6))
        parts = [slab, par] + curb
        if name == "roof_front":
            parts.append(dome(0.0, -(KO + CI) / 2, zt - 0.1, 6.5))
            # guards' post on the gate roof: water jars and a bedroll by the parapet
            parts += [jar(-30.0, -40.0, zt - 0.1, 1.8, 5.0, True), jar(-26.5, -41.0, zt - 0.1, 1.5, 4.2),
                      cyl_x(-40.0, zt + 1.3, 1.4, 26.0, 34.0, config.seg(24)), _sack(37.0, -34.0, zt - 0.1)]
            parts += [spout(x, -KI - 0.4, zt + 0.3, 90.0) for x in (-20.0, 20.0)]
        elif name == "roof_back":
            parts.append(dome(0.0, (KO + CI) / 2, zt - 0.1, 7.5))
            parts += [dome(sx * 30.0, (KO + CI) / 2, zt - 0.1, 3.6) for sx in (-1, 1)]
            parts += [spout(x, KI + 0.4, zt + 0.3, -90.0) for x in (-20.0, 20.0)]
        elif name == "roof_left":
            parts.append(hatch(-38.5, 12.0, zt, 5.0, 5.0))
            # bedroll, water jars and fodder sacks stored on the roof
            parts.append(cyl_y(-36.0, zt + 1.3, 1.4, -16.0, -8.0, config.seg(24)))
            parts += [jar(-32.0, -2.0, zt - 0.1, 1.8, 5.0, True), jar(-35.0, -1.0, zt - 0.1, 1.5, 4.2),
                      _sack(-40.0, 0.0, zt - 0.1), _sack(-38.5, 3.6, zt - 0.1)]
            parts.append(spout(-KI - 0.4, -8.0, zt + 0.3, 0.0))
        else:
            parts.append(spout(KI + 0.4, 8.0, zt + 0.3, 180.0))
            # awning of palm fronds over a roof sleeping place
            for y in (-14.0, -4.0):
                for x in (31.0, 40.0):
                    parts.append(cyl(x, y, zt - 0.1, 0.8, 10.0, config.seg(16)))
            parts.append(box(30.0, 41.0, -15.0, -3.0, zt + 9.8, zt + 11.0))
            parts.append(D(box(30.0, 41.0, -15.0, -3.0, zt + 10.9, zt + 11.5),
                           [box(x - 0.2, x + 0.2, -16, -2, zt + 11.1, zt + 12) for x in np.arange(31.0, 40.5, 1.4)]))
            parts.append(cyl_y(35.5, zt + 1.3, 1.4, -13.0, -6.0, config.seg(24)))
            parts += [jar(36.0, 6.0, zt - 0.1, 1.8, 5.0, True), _sack(39.5, 12.0, zt - 0.1), _sack(33.5, 14.0, zt - 0.1)]
        r = D(U(parts), towers)
        out[name] = r
    return out


@make_room(("roof_front", "base"))
def desert_caravanserai(seed=277):
    """Caravanserai (4x4). Pieces: base (walls, corner towers, gate with pishtaq, rooms, courtyard with
    well) and four removable roof sections (front, back, left, right)."""
    rng = np.random.default_rng(seed)
    out = {"base": _carav_base(rng)}
    out.update(_carav_roofs(rng))
    return out


desert_caravanserai.open_view = (("roof_front", "roof_back", "roof_left", "roof_right"),)

DESERT_BAZAAR = {
    "desert_bazaar_stalls": ("Bazaar Stall Row", (3, 1), desert_bazaar_stalls),
    "desert_bazaar_arcade": ("Covered Bazaar", (3, 2), desert_bazaar_arcade),
    "desert_caravanserai": ("Caravanserai", (4, 4), desert_caravanserai),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/desert_bazaar.py",
#  "items": [
#   {"id": "village:desert_bazaar_arcade", "name": "Covered Bazaar", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/desert_bazaar_arcade.jpg", "function": "desert_bazaar_arcade",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}},
#   {"id": "village:desert_bazaar_stalls", "name": "Bazaar Stall Row", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/desert_bazaar_stalls.jpg", "function": "desert_bazaar_stalls",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}},
#   {"id": "village:desert_caravanserai", "name": "Caravanserai", "kind": "building", "grid_w": 4, "grid_h": 4, "preview": "dnd-minis/previews/village/desert_caravanserai.jpg", "function": "desert_caravanserai",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}}
#  ]}
# ///

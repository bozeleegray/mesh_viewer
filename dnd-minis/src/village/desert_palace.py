"""Desert Oasis Town (#272): Governor's Palace (`desert_palace`, #289).

The governor's palace behind its garden, 4x3 squares (101.6 x 76.2 mm), two prints:

    base - sand plate. At the back, the audience hall: a rounded mud-brick shell (38 x 26 mm, 36 mm,
           coursed) with a 12 x 31 mm pointed doorway in a raised plaster frame, pointed lattice
           windows in the side walls, palm-trunk beam ends under the roof line and the lid's locating
           lip on the wall top. Inside: a dais with two steps, the governor's high-backed seat with a
           cushion under a pointed canopy back, two braziers on the dais, rugs and floor cushions for
           petitioners. Either side of the hall a round tower with coursed walls, a balcony on a
           45-degree corbel with a turned-post railing, a pointed door onto it, a crenellated top and
           a small dome. In front, the arcaded garden: a pointed arcade along each side and across
           the front, its middle bay a tall gateway; an eight-pointed star fountain with rippled
           water, a pedestal bowl and a jet, four water channels running out from it along the axes,
           a date palm in each quarter bed with low shrubs, and a flagstone terrace before the hall.
    roof - the removable audience-hall roof: a flat walkable lid with parapet, rain spouts and the
           groove that seats on the wall-top lip, carrying the great dome on a drum with blind niches
           and a finial (hollowed from below by a 45-degree cavity).

Detail pass (#52, Personal#614): a pishtaq frame round the hall doorway rising above the roof line,
with a recessed inscription band; battered tower bases; lattice screens in the balcony doors; wall
rugs and lamps in the hall.

Detail pass 2 (#52): the side arcades become covered walks (a second arcade on the garden side under a flat roof coved at
45 degrees); the gateway gains corner colonettes, an inscription band, spandrel rosettes and a merloned crest; the great
dome is ribbed; diamond tile bands on the towers and round the hall; three blind lattice arches in the hall's bare back
wall; a star-and-cross tiled hall floor; the channels end in round pools and coped ends; kerbed beds with flowering
bushes in place of plain balls; behind the towers a servants' yard with jars, a mat of drying dates and a resting camel.
The towers stay solid: their upper room would be 7 mm wide, too small for any figure's base.

Frame: front = -Y, z up; everything inside 101.6 x 76.2 mm.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.capital_fountain import ripples
from village.desert_civic import FL, PH, T, _adobe, _arcade_wall, _door, _roof_lid, _vigas
from village.desert_kit import (basket, cushion, date_palm, dates_mat, dome, dome_cavity, drum_dome, flagstones, jar, pointed_lattice, potted_palm,
                                rring_lip, rug, sand_plate, wall_lamp, wall_rug)
from village.jp_gate import _ball
from village.vkit import D, U, box, cyl, cyl_y, pointed_shape, prism

G = 25.4
XZ = [[1, 0, 0], [0, 0, -1], [0, 1, 0]]  # (a, b, e) -> (a, -e, b): an XZ profile extruded along Y
HX, HY = 2.0 * G, 1.5 * G
HC = (0.0, 19.0)                       # audience hall centre
H_HX, H_HY, H_R = 19.0, 13.0, 4.0
H_ZT = PH + 36.0
TW = ((-31.0, 6.0), (31.0, 6.0))       # towers
TR = 5.5
TZ = PH + 54.0
GY0, GY1 = -HY + 1.8, 2.0              # garden
FC = (0.0, -16.0)                      # fountain centre
ZFL = PH + FL


CW0, CW1 = 37.0, 38.8                  # garden-side arcade of the covered walks (|x|)
ZG = PH + 17.6                         # garden wall top = roof of the walks


# ------------------------------------------------------------------ ornament
def diamond(u, z, a, pr):
    """Face-local raised diamond tile (half-diagonal a) standing pr proud, its flanks sloped so it needs no support."""
    m = Manifold.cylinder(pr + 0.4, a * 1.25, a * 0.8, 4).rotate((90, 0, 0))
    return m.translate((u, 0.4, z))


def tile_row(u0, u1, z, a=1.3, pr=None):
    """Face-local row of diamond tiles between two fillets."""
    pr = pr or fdm_pick(0.6, 0.8)
    n = int((u1 - u0) // (2.7 * a))
    us = np.linspace(u0 + 1.4 * a, u1 - 1.4 * a, n)
    return U([diamond(u, z, a, pr) for u in us])


def blind_arch(u, z0, w, h):
    """Face-local blind pointed niche, 1 mm deep, with a lattice in relief on its back, a frame and a sloped sill."""
    dp = 1.0
    bw, sp = fdm_pick(0.7, 1.1), fdm_pick(2.4, 3.4)
    bars = [box(-h, h, dp - fdm_pick(0.6, 0.7), dp + 0.2, -bw / 2, bw / 2).rotate((0, a, 0)).translate((u + k, 0, z0 + h / 2))
            for k in np.arange(-h, h + 0.1, sp) for a in (45.0, -45.0)]
    frame = pointed_shape(u, z0, w, h, -fdm_pick(0.7, 1.1), 0.2, grow=1.2) - pointed_shape(u, z0 - 1, w, h + 1, -2, 1)
    sill = Manifold.batch_hull([box(u - w / 2 - 1.6, u + w / 2 + 1.6, -1.3, 0.2, z0 - 1.2, z0), box(u - w / 2 - 1.6, u + w / 2 + 1.6, 0.0, 0.2, z0 - 2.6, z0 - 2.5)])
    return pointed_shape(u, z0, w, h, -1, dp), U([U(bars) ^ pointed_shape(u, z0, w, h, -0.5, dp + 0.2, grow=0.1), frame, sill])


def script(u0, u1, zb0, zb1, y, rng):
    """Raised strokes, dots and loops of an invented script standing 0.5 mm off the face y (resin only)."""
    sw, h, u, marks = 0.6, zb1 - zb0, u0, []
    while u < u1 - 1.0:
        k = rng.integers(0, 3)
        if k == 0:
            marks.append(box(u, u + sw, y - 0.5, y + 0.2, zb0, zb1))
            u += sw + 0.6
        elif k == 1:
            marks += [box(u, u + 1.6, y - 0.5, y + 0.2, zb0, zb0 + sw), box(u + 0.5, u + 1.1, y - 0.5, y + 0.2, zb1 - sw, zb1)]
            u += 2.2
        else:
            q = min(h / 2, 1.1)
            ring = Manifold.cylinder(0.7, q, q, 20) - Manifold.cylinder(3, q - sw, q - sw, 20).translate((0, 0, -1))
            marks.append(ring.rotate((90, 0, 0)).translate((u + q, y + 0.2, zb0 + q)))
            u += 2 * q + 0.6
    return marks


# ------------------------------------------------------------------ audience hall
def hall(rng):
    zf = ZFL
    zb = H_ZT - 4.0
    front = [_door(0.0, zf, 12.0, 31.0), (None, _vigas([-14.8, 15.2], zb)), (None, pishtaq(zf))]
    side = [pointed_lattice(0.0, zf + 12.0, 6.0, 12.0), (None, _vigas([-8.8, -2.8, 3.2, 9.2], zb))]
    back = [(None, _vigas([-14.8, -8.8, -2.8, 3.2, 9.2, 15.2], zb))]
    # bands of diamond tiles above the beam ends, and three blind lattice arches in the bare back wall
    zd = H_ZT - 1.55
    front += [(None, tile_row(a, b, zd, a=0.95)) for a, b in ((-15.0, -10.6), (10.6, 15.0))]
    side.append((None, tile_row(-9.0, 9.0, zd, a=0.95)))
    back.append((None, tile_row(-15.0, 15.0, zd, a=0.95)))
    back += [blind_arch(u, zf + 6.0, 6.0, h) for u, h in ((-9.8, 17.0), (0.0, 20.0), (9.8, 17.0))]
    shell = _adobe(H_HX, H_HY, H_R, H_ZT, {"front": front, "left": side, "right": side, "back": back}, rng)
    lip = rring_lip(H_HX - T, H_HY - T, H_R - T, H_ZT)
    yi1 = H_HY - T
    # floor of eight-pointed star tiles: the outlines of two squares, one turned by 45 degrees, on a 7 mm grid
    if not config.FDM:
        g, q = 0.17, 2.55
        sq = box(-q - g, q + g, -q - g, q + g, zf - 0.3, zf + 1) - box(-q + g, q - g, -q + g, q - g, zf - 1, zf + 2)
        star8 = U([sq, sq.rotate((0, 0, 45))])
        stars = [star8.translate((x, y, 0)) for x in np.arange(-14.4, 14.5, 7.2) for y in (-7.0, 0.2, 7.4)]
        shell = D(shell, [U(stars) ^ box(-H_HX + T + 0.6, H_HX - T - 0.6, -H_HY + T + 0.6, yi1 - 0.6, zf - 1, zf + 3)])
    parts = [shell, lip]
    # dais with two steps across the back
    parts.append(box(-10.0, 10.0, yi1 - 8.0, yi1 + 0.01, zf - 0.01, zf + 2.4))
    parts.append(box(-7.0, 7.0, yi1 - 9.6, yi1 - 7.99, zf - 0.01, zf + 1.2))
    zd = zf + 2.4
    # the seat: block seat, a high back with a pointed top, a cushion and arm blocks
    seat = box(-2.6, 2.6, yi1 - 5.0, yi1 - 1.4, zd - 0.01, zd + 3.6)
    backrest = pointed_shape(0.0, zd + 3.5, 6.4, 13.0, -1.4, 0.0).rotate((0, 0, 180)).translate((0, yi1 - 0.01, 0))
    backrest = U([backrest, box(-3.2, 3.2, yi1 - 1.4, yi1 + 0.01, zd - 0.01, zd + 3.6)])
    arms = [box(s * 2.6 - 0.6, s * 2.6 + 0.6, yi1 - 5.0, yi1 - 1.4, zd + 3.59, zd + 5.4) for s in (-1, 1)]
    cush = Manifold.sphere(1.0, config.seg(16)).scale((2.2, 1.7, 0.6)).translate((0, yi1 - 3.2, zd + 3.8))
    parts += [seat, backrest, cush] + arms
    # braziers: a bowl on a short stem at each front corner of the dais, with coals
    for s in (-1, 1):
        x, y = s * 8.0, yi1 - 6.4
        parts.append(cyl(x, y, zd - 0.01, 0.8, 3.2, config.seg(16)))
        parts.append(cyl(x, y, zd + 3.0, 1.0, 1.6, config.seg(24), r2=2.0))
        parts.append(Manifold.sphere(1.6, config.seg(16)).scale((1, 1, 0.5)).translate((x, y, zd + 4.6)))
    # wall rugs flanking the seat and either side of the door, and wall lamps on the back wall
    yo = -H_HY + T
    if not config.FDM:  # (FDM: the kit rug's 0.4 mm border reads as a thin wall)
        parts += [wall_rug(s * 8.6, yi1, zf + 9.0, 5.0, 8.0, sgn=-1) for s in (-1, 1)]
        parts += [wall_rug(s * 12.6, yo, zf + 8.0, 4.6, 7.4, sgn=1) for s in (-1, 1)]
    parts += [wall_lamp(s * 13.6, yi1, zf + 15.0, sgn=-1) for s in (-1, 1)]
    # rugs and floor cushions for petitioners
    parts.append(rug(-5.0, 5.0, -H_HY + T + 2.0, yi1 - 10.5, zf))
    for s in (-1, 1):
        parts.append(rug(s * 10.5 - 3.5, s * 10.5 + 3.5, -6.0, 4.0, zf))
        for y in (-3.0, 1.5):
            parts.append(cushion(s * 10.5, y, zf + 0.3, sx=4.0, sy=3.0, h=1.6))
    return U(parts).translate((HC[0], HC[1], 0))


def pishtaq(zf):
    """Face-local raised frame (pishtaq) round the hall's doorway, matching the gateway, with a carved
    inscription band across its head: a recessed panel carrying a running line of raised strokes,
    dots and loops (an invented script)."""
    pr = fdm_pick(1.6, 2.0)  # (the slab above the wall top stays >= 0.8 mm / 1.2 mm behind the panel)
    # the frame rises 3.5 mm above the wall top, as a pishtaq stands above its roof line; above the
    # wall top it stands 0.3 mm off the face so the roof lid still drops straight into place
    z1 = H_ZT + 3.5
    outer = U([box(-10.0, 10.0, -pr, 0.2, zf - 0.01, H_ZT), box(-10.0, 10.0, -pr, -0.3, H_ZT - 0.01, z1)])
    frame = outer - box(-8.0, 8.0, -pr - 1, 1, zf - 1, zf + 32.6)
    zb0, zb1 = zf + fdm_pick(32.9, 34.0), z1 - fdm_pick(0.5, 1.0)
    panel = box(-9.2, 9.2, -pr - 1, -pr + fdm_pick(0.5, 0.5), zb0, zb1)
    frame = frame - panel
    rng = np.random.default_rng(458)
    sw = fdm_pick(0.6, 1.0)
    marks = []
    u = -8.6
    while u < 8.2 and not config.FDM:  # FDM: a plain recessed band
        k = rng.integers(0, 3)
        h = zb1 - zb0 - 0.4
        if k == 0:    # an upright stroke
            marks.append(box(u, u + sw, -pr + 0.1, -pr + 0.6, zb0 + 0.2, zb0 + 0.2 + h))
            u += sw + 0.5
        elif k == 1:  # a low stroke with a dot above
            marks.append(box(u, u + 1.6, -pr + 0.1, -pr + 0.6, zb0 + 0.2, zb0 + 0.2 + sw))
            if h > 2 * sw + 0.3:
                marks.append(box(u + 0.5, u + 0.5 + sw, -pr + 0.1, -pr + 0.6, zb1 - 0.2 - sw, zb1 - 0.2))
            u += 2.1
        else:         # a loop: a little ring
            r = min(h / 2, 0.9)
            ring = (Manifold.cylinder(0.5, r, r, config.seg(16)).rotate((90, 0, 0))
                    - Manifold.cylinder(0.6, max(r - sw, 0.05), max(r - sw, 0.05), config.seg(16)).rotate((90, 0, 0)).translate((0, 0.05, 0)))
            marks.append(ring.translate((u + r, -pr + 0.6, zb0 + 0.2 + r)) if r - sw > 0.1 else
                         box(u, u + sw, -pr + 0.1, -pr + 0.6, zb0 + 0.2, zb0 + 0.2 + h))
            u += 2 * r + 0.6
    return U([frame] + marks)


def hall_roof(rng):
    lid, z1 = _roof_lid(H_HX, H_HY, H_R, H_ZT, rng)
    big, _ = drum_dome(0.0, 0.0, z1, 10.0, 7.0, niches=8)
    # gadroons: raised ribs up the dome, gathered under a collar at the finial
    zd, R, n = z1 + 7.0, 10.0, 16
    rr = fdm_pick(0.6, 0.8)
    ribs = []
    for k in range(n):
        a = 2 * math.pi * k / n
        pts = [_ball((R + 0.05) * math.cos(t) * math.cos(a), (R + 0.05) * math.cos(t) * math.sin(a), zd + (R + 0.05) * math.sin(t),
                     rr * (1.0 - 0.35 * t / 1.25), seg=12) for t in np.linspace(0.04, 1.25, 9)]
        ribs += [Manifold.batch_hull([p, q]) for p, q in zip(pts[:-1], pts[1:])]
    ribs.append(cyl(0, 0, zd + R * math.sin(1.2) - 0.3, 3.9, 1.2, config.seg(48), r2=2.7))
    big = U([big] + ribs)
    roof = D(U([lid, big]), [dome_cavity(0.0, 0.0, H_ZT, 8.0)])
    return roof.translate((HC[0], HC[1], 0))


# ------------------------------------------------------------------ towers
def tower(x, y, rng):
    sg = config.seg(64)
    # a battered lower storey: the wall leans in from TR + 1.1 at the ground to TR at the first string course
    zbat = PH + 8.0
    rs = lambda z: TR + 1.1 * max(0.0, 1.0 - z / zbat)  # noqa: E731
    body = cyl(x, y, 0.0, TR + 1.1, zbat, sg, r2=TR) + cyl(x, y, zbat - 0.01, TR, TZ - zbat, sg)
    gw = fdm_pick(0.4, 0.6)
    gd = fdm_pick(0.3, 0.45)
    cuts = [cyl(x, y, z, rs(z) + 1, gw, sg) - cyl(x, y, z - 1, rs(z + gw) - gd, gw + 2, sg) for z in np.arange(PH + 3.2, TZ - 2.0, 3.2)
            if z >= zbat or not config.FDM]  # FDM: no courses on the batter (the sloped lip went thin)
    body = D(body, cuts)
    # arrow-slit windows on the three non-garden sides, two storeys
    sw = fdm_pick(0.8, 1.2)
    slits = [box(-sw / 2, sw / 2, -TR - 1.0, -TR + 1.4, z0, z0 + 5.0).rotate((0, 0, a)).translate((x, y, 0))
             for a in (90, 180, 270) for z0 in (PH + 12.0, PH + 24.0)]
    body = D(body, slits)
    # string courses: projecting bands above and below the balcony storey
    body = U([body] + [cyl(x, y, z, TR + 0.5, 0.9, sg) for z in (PH + 8.0, PH + 31.0)])
    # diamond tile bands below the corbel and under the parapet
    pr = fdm_pick(0.6, 0.8)
    body = U([body] + [diamond(0.0, z, 1.25, pr).translate((0, -TR, 0)).rotate((0, 0, 360.0 * k / 10)).translate((x, y, 0))
                       for z in (PH + 33.6, TZ - 2.6) for k in range(10)] + [cyl(x, y, TZ - 5.3, TR + 0.5, 0.9, sg)])
    # balcony on the garden side at z 40: a 45-degree corbel, a slab and a turned-post railing
    zb = PH + 38.0
    rb = TR + 2.8
    sector = box(                                          # garden (-y) half
        x - rb - 1, x + rb + 1, y - rb - 1, y + 0.01, zb - 4.0, zb + 8.0)
    corbel = cyl(x, y, zb - 2.8, TR, 2.8, sg, r2=rb) ^ sector
    slab = cyl(x, y, zb - 0.01, rb, 1.0, sg) ^ sector
    rail_h = 4.2
    pr = fdm_pick(0.5, 0.6)
    posts = []
    for k in range(9):
        a = math.pi + math.pi * k / 8.0
        px, py = x + (rb - 0.7) * math.cos(a), y + (rb - 0.7) * math.sin(a)
        posts.append(cyl(px, py, zb + 0.99, pr, rail_h - 0.98, config.seg(12)))
        posts.append(Manifold.sphere(pr + 0.25, config.seg(12)).translate((px, py, zb + 2.4)))
    rail = (cyl(x, y, zb + rail_h, rb - 0.1, fdm_pick(0.8, 1.1), sg) - cyl(x, y, zb + rail_h - 1, rb - 1.3, 3, sg)) ^ sector
    dcut, dadd = pointed_lattice(0.0, zb + 1.0, 3.4, 9.0)  # the balcony door, closed by a lattice screen
    door = dcut.translate((x, y - TR, 0))
    door_screen = dadd.translate((x, y - TR, 0))
    # top: crenellated parapet ring and a small dome
    zt = TZ
    par = cyl(x, y, zt - 0.01, TR + 0.6, 2.4, sg) - cyl(x, y, zt - 1, TR - 1.0, 5, sg)
    merl = [box(-1.2, 1.2, -TR - 0.7, -TR + 1.1, zt + 2.39, zt + 4.2).rotate((0, 0, 45 * k)).translate((x, y, 0)) for k in range(8)]
    top = dome(x, y, zt - 0.4, TR - 1.6, drum=1.2)
    return U([D(body, [door]), door_screen, corbel, slab, rail, par, top] + posts + merl)


# ------------------------------------------------------------------ garden
def star(cx, cy, r, z0, z1):
    sq = box(-r * 0.72, r * 0.72, -r * 0.72, r * 0.72, z0, z1)
    return U([sq, sq.rotate((0, 0, 45))]).translate((cx, cy, 0))


def fountain(rng):
    cx, cy = FC
    zr = PH + 2.6
    zw = PH + 1.8
    basin = D(star(cx, cy, 9.0, PH - 0.3, zr), [star(cx, cy, 7.6, zw, zr + 1)])
    basin = D(basin, [ripples(cx, cy, zw, 2.0, 6.4)])
    seg = config.seg(48)
    ped = U([cyl(cx, cy, zw - 0.01, 1.3, 5.6, seg), cyl(cx, cy, zw - 0.01, 2.0, 0.9, seg)])
    zl = zw + 7.6
    bowl = Manifold.cylinder(2.4, 1.3, 3.6, seg).translate((cx, cy, zl - 3.4))
    bowl = U([bowl, cyl(cx, cy, zl - 1.0, 3.9, 1.0, seg)]) - cyl(cx, cy, zl - 0.7, fdm_pick(2.9, 2.6), 5, seg)
    jet = U([cyl(cx, cy, zl - 1.0, 0.8, 3.0, config.seg(24)), Manifold.sphere(1.2, config.seg(24)).translate((cx, cy, zl + 2.2))])
    # four channels along the axes, water below their copings
    ch = []
    cw = 1.6
    ends = ((cx, cy - 9.0, cx, GY0 + 3.5), (cx, cy + 9.0, cx, GY1 - 4.0), (cx - 9.0, cy, -32.0, cy), (cx + 9.0, cy, 32.0, cy))
    for xa, ya, xb, yb in ends:
        x0, x1 = sorted((xa, xb))
        y0, y1 = sorted((ya, yb))
        if x0 == x1:
            x0, x1 = x0 - cw - 1.0, x1 + cw + 1.0
        else:
            y0, y1 = y0 - cw - 1.0, y1 + cw + 1.0
        outer = box(x0, x1, y0, y1, PH - 0.3, PH + 2.2)       # raised coping (#614)
        inner = box(x0 + 1.0 if x1 - x0 < 6 else x0 - 1, x1 - 1.0 if x1 - x0 < 6 else x1 + 1,
                    y0 + 1.0 if y1 - y0 < 6 else y0 - 1, y1 - 1.0 if y1 - y0 < 6 else y1 + 1, PH + 1.0, PH + 3)
        ch.append(D(outer, [inner]) - star(cx, cy, 8.0, PH - 1, PH + 5))
    # coped ends for the two short channels, round pools at the ends of the long ones, before the covered walks
    ch += [box(cx - 2.6, cx + 2.6, yy - 0.5, yy + 0.5, PH - 0.3, PH + 2.2) for yy in (GY0 + 4.0, GY1 - 4.5)]
    for s in (-1, 1):
        x = cx + s * 32.2
        ch = [D(c, [cyl(x, cy, PH - 1, 2.9, 5, 40)]) for c in ch]
        pool = cyl(x, cy, PH - 0.3, 3.9, 2.5, 40) - cyl(x, cy, PH + 1.0, 2.8, 3, 40)
        pool = D(pool, [box(*sorted((x - s * 5.0, x)), cy - 1.6, cy + 1.6, PH + 1.0, PH + 4)])
        ch += [pool, cyl(x, cy, PH + 0.9, fdm_pick(1.6, 1.7), 0.4, 32) - cyl(x, cy, PH, fdm_pick(0.9, 0.6), 3, 32)]
    # tile banding: a thin raised band round the basin rim
    band = D(star(cx, cy, 9.0, zr - 0.01, zr + 0.5), [star(cx, cy, fdm_pick(8.0, 7.6), zr - 1, zr + 1)])
    return U([basin, ped, bowl, jet, band] + ch)


def beds(rng):
    """Four planted beds with a tiled kerb, each with rounded bushes in flower (clumps of small balls set with buds)."""
    out = []
    kw, kh = fdm_pick(0.9, 1.2), 1.0
    for sx in (-1, 1):
        for y0, y1 in ((-31.6, -21.2), (-10.8, -2.6)):
            x0, x1 = sorted((sx * 12.6, sx * 34.6))
            soil = box(x0, x1, y0, y1, PH - 0.3, PH + 0.4)
            out.append(U([soil, box(x0, x1, y0, y1, PH - 0.3, PH + kh) - box(x0 + kw, x1 - kw, y0 + kw, y1 - kw, PH - 1, PH + 3)]))
            for f in (0.12, 0.32, 0.72, 0.9):
                bx, by = x0 + f * (x1 - x0), rng.uniform(y0 + 2.6, y1 - 2.6)
                q = rng.uniform(1.5, 1.95)
                out.append(_ball(bx, by, PH + 1.0, q, q, q * 0.95))
                for _ in range(9):
                    a, e = rng.uniform(0, 2 * math.pi), rng.uniform(0.0, 1.3)
                    v = np.array([math.cos(a) * math.cos(e), math.sin(a) * math.cos(e), math.sin(e)])
                    c = np.array([bx, by, PH + 1.1]) + v * q * 0.85
                    out.append(_ball(*c, rng.uniform(0.75, 1.05), seg=14))
                    if not config.FDM and rng.random() < 0.5:
                        out.append(_ball(*(c + v * 0.9), 0.4, seg=10))
    return U(out)


def covered_walk(s, rng):
    """Covered walk behind the side arcade (s = side): a second arcade on the garden side and a flat roof whose
    underside is coved at 45 degrees from both walls, so it prints without supports."""
    arches = [(v, 5.0, 11.0) for v in np.arange(GY0 + 5.5, GY1 - 3.0, 7.2)]
    x0, x1 = sorted((s * CW0, s * CW1))
    inner = _arcade_wall(x0, x1, GY0 + 1.0, GY1, ZG, arches, rng, axis="y", skip=[(-99, 99)])
    xo = HX - 1.8 - T
    xm, zc = (CW1 + xo) / 2, ZG - 5.0
    zp = zc + (xo - CW1) / 2
    prof = [(CW1 - 0.7, zc - 0.7), (CW1, zc), (xm, zp), (xo, zc), (xo + 0.7, zc - 0.7), (xo + 0.7, ZG), (CW1 - 0.7, ZG)]
    roof = prism([(s * a, b) for a, b in prof], -GY1, -GY0 - 1.0, A=XZ)
    # a cornice with a row of diamond tiles on the garden face; paving on the roof
    q = fdm_pick(0.7, 1.0)
    corn = prism([(s * (CW0 + 0.1), ZG - 0.9), (s * (CW0 - q), ZG - 0.9 + q), (s * (CW0 - q), ZG + 0.9), (s * CW1, ZG + 0.9), (s * CW1, ZG - 0.2),
                  (s * (CW0 + 0.1), ZG - 0.2)], -GY1, -GY0 - 1.0, A=XZ)
    row = tile_row(-GY1 + 1.0, -GY0 - 3.0, ZG - 2.6, a=1.0)
    row = row.rotate((0, 0, -90.0)) if s > 0 else row.rotate((0, 0, 90.0)).mirror((0, 1, 0))
    pave = flagstones(*sorted((s * (CW1 + 0.4), s * (xo - 0.4))), GY0 + T + 0.6, GY1 - 0.6, ZG, rng)
    return U([inner, roof, corn, pave, row.translate((s * CW0, 0, 0))])


def camel(x, y, rot, rng):
    """Dromedary resting with its legs folded, a saddle rug and a pack on its back, head up."""
    z = PH - 0.2
    b = [_ball(-4.2, 0, z + 3.0, 2.9, 2.7, 2.9), _ball(0, 0, z + 3.4, 3.2, 3.0, 3.3), _ball(4.0, 0, z + 3.3, 2.6, 2.4, 2.9)]
    parts = [Manifold.batch_hull(b[:2]), Manifold.batch_hull(b[1:])]
    parts.append(Manifold.batch_hull([_ball(-0.6, 0, z + 5.6, 2.6, 1.9, 1.0), _ball(-0.4, 0, z + 8.4, 0.9)]))              # hump
    neck = [_ball(5.4, 0, z + 3.6, 1.7), _ball(7.6, 0, z + 3.9, 1.35), _ball(8.9, 0, z + 6.0, 1.1), _ball(8.8, 0, z + 9.0, 0.95), _ball(9.0, 0, z + 10.6, 1.05)]
    parts += [Manifold.batch_hull([p, q]) for p, q in zip(neck[:-1], neck[1:])]
    parts.append(Manifold.batch_hull([_ball(9.2, 0, z + 10.9, 1.15, 1.0, 1.0), _ball(11.6, 0, z + 10.4, 0.8, 0.7, 0.75)]))
    parts += [_ball(8.6, k * 0.85, z + 11.8, fdm_pick(0.45, 0.6), 0.45, 0.75, seg=12) for k in (-1, 1)]
    lr = fdm_pick(0.7, 0.85)
    for k in (-1, 1):
        for xa, xb in ((4.6, 7.2), (-5.4, -1.6)):                                      # folded legs, knees forward
            parts.append(Manifold.batch_hull([_ball(xa, k * 2.0, z + 2.0, 1.4), _ball(xb, k * 2.6, z + 0.8, lr + 0.1)]))
            parts.append(Manifold.batch_hull([_ball(xb, k * 2.6, z + 0.8, lr + 0.1), _ball(xb - 3.4, k * 2.9, z + 0.6, lr)]))
        parts.append(Manifold.batch_hull([_ball(-1.6, k * 3.4, z + 4.4, 1.5, 1.1, 1.7), _ball(1.6, k * 3.3, z + 4.4, 1.5, 1.1, 1.7)]))   # packs
        parts.append(box(-0.5, 0.5, *sorted((k * 2.0, k * 4.85)), z + 2.6, z + 6.2) ^ Manifold.batch_hull(
            [_ball(-1.6, k * 3.6, z + 4.4, 1.6, 1.2, 1.9), _ball(1.6, k * 3.6, z + 4.4, 1.6, 1.2, 1.9)]))                    # strap
    tail = [_ball(-6.6, 0.0, z + 3.8, 0.7), _ball(-7.4, 0.5, z + 1.6, fdm_pick(0.55, 0.7)), _ball(-7.6, 0.8, z + 0.4, 0.75)]
    parts += [Manifold.batch_hull([p, q]) for p, q in zip(tail[:-1], tail[1:])]
    return U(parts).rotate((0, 0, rot)).translate((x, y, 0))


def yard(rng):
    """Servants' yard behind the towers: storage jars, baskets, dates drying on a mat, a potted palm, the camel."""
    parts = [jar(x, y, PH, q, h) for x, y, q, h in ((-46.0, 33.0, 2.6, 6.4), (-40.4, 34.0, 2.3, 5.6), (-46.4, 27.0, 2.2, 5.4), (-41.2, 29.0, 1.9, 4.6))]
    parts += [basket(-35.0, 34.0, PH - 0.1, r=2.2, h=2.0), dates_mat(-33.0, 23.5, PH, rng, w=11.0, d=7.0)]
    parts += [potted_palm(s * 25.0, 31.6, PH - 0.1, rng) for s in (-1, 1)]
    parts += [camel(38.0, 24.0, 118.0, rng), basket(44.6, 34.4, PH - 0.1, r=2.0, h=1.9)]
    return U(parts)


def garden(rng):
    parts = []
    zt = ZG
    # side arcades and the front arcade with the gateway in the middle
    side_arches = [(v, 5.0, 11.0) for v in np.arange(GY0 + 5.5, GY1 - 3.0, 7.2)]
    for s in (-1, 1):
        x0, x1 = sorted((s * (HX - 1.8), s * (HX - 1.8 - T)))
        parts.append(_arcade_wall(x0, x1, GY0, GY1, zt, side_arches, rng, axis="y"))
    front_arches = [(u, 5.0, 11.0) for u in (-42.0, -34.0, -26.0, -18.0, 18.0, 26.0, 34.0, 42.0)] + [(0.0, 11.0, 30.0)]
    parts.append(_arcade_wall(-HX + 1.8, HX - 1.8, GY0, GY0 + T, zt, front_arches, rng, axis="x", skip=[(-8.0, 8.0)]))
    parts += [covered_walk(s, rng) for s in (-1, 1)]
    # gateway: a raised pishtaq frame round the tall arch, colonettes on its corners, an inscription band over the
    # arch, a rosette in each spandrel and a crest of merlons
    ya, yb, zg = GY0 - 0.6, GY0 + T + 0.8, PH + 41.0
    gate = box(-8.0, 8.0, ya, yb, 0.0, zg)
    gate = D(gate, [pointed_shape(0.0, PH + 0.6, 11.0, 30.0, ya - 3, yb + 3), pointed_shape(0.0, PH + 0.6, 12.6, 31.4, ya - 3, ya + 0.4),
                    pointed_shape(0.0, PH + 0.6, 12.6, 31.4, yb - 0.4, yb + 3),
                    box(-6.8, 6.8, ya - 1, ya + 0.6, PH + 34.4, PH + 38.6), box(-6.8, 6.8, yb - 0.6, yb + 1, PH + 34.4, PH + 38.6)])
    parts.append(gate)
    if not config.FDM:
        parts += script(-6.4, 6.6, PH + 35.0, PH + 38.0, ya + 0.6, rng)
        parts += [m.rotate((0, 0, 180)) for m in script(-6.4, 6.6, PH + 35.0, PH + 38.0, -yb + 0.6, rng)]
    else:
        parts += [tile_row(-6.4, 6.4, PH + 36.5, a=1.2).translate((0, ya + 0.6, 0)), tile_row(-6.4, 6.4, PH + 36.5, a=1.2).rotate((0, 0, 180)).translate((0, yb - 0.6, 0))]
    sg = config.seg(24)
    for u in (-1, 1):
        for y in (ya + 0.4, yb - 0.4):
            cr = fdm_pick(0.9, 1.0)
            parts += [cyl(u * 7.6, y, PH - 0.2, cr, zg - PH + 0.2, sg), cyl(u * 7.6, y, PH - 0.2, cr + 0.5, 1.6, sg)]
            parts += [cyl(u * 7.6, y, z, cr, 0.6, sg, r2=cr + 0.5) + cyl(u * 7.6, y, z + 0.59, cr + 0.5, 0.7, sg) for z in (PH + 18.0, zg - 1.3)]
        for y, d in ((ya, 1), (yb, -1)):
            ros = U([diamond(0, 0, 1.3, 0.6), diamond(0, 0, 1.3, 0.6).rotate((0, 45, 0))])
            parts.append((ros if d > 0 else ros.rotate((0, 0, 180))).translate((u * 5.3, y, PH + 30.4)))
    parts += [U([box(u - 1.4, u + 1.4, ya, yb, zg - 0.1, zg + 1.6), cyl_y(u, zg + 1.6, 1.4, ya, yb, sg)]) for u in (-6.4, -2.15, 2.15, 6.4)]
    parts.append(fountain(rng))
    # palms and shrubs in the four quarter beds
    for sx in (-1, 1):
        for sy, yy in ((-1, -25.0), (1, -6.0)):
            parts.append(date_palm(sx * 24.0, yy, PH - 0.2, 30.0, rng, n=fdm_pick(9, 6), L=9.0, lip=fdm_pick(0.35, 0.15)))
    parts.append(beds(rng))
    # flagstone terrace before the hall
    parts.append(flagstones(-18.0, 18.0, GY1 - 1.0, HC[1] - H_HY + 0.5, PH, rng))
    return U(parts)


def palace(seed=289):
    rng = np.random.default_rng(seed)
    keep = [(t[0], t[1], TR + 2.0) for t in TW]
    plate = sand_plate(-HX, HX, -HY, HY, rng, keep=keep, rip_boxes=[(-HX + 1.6, -22.0, 14.0, HY - 1.6), (22.0, HX - 1.6, 14.0, HY - 1.6)])
    base = U([plate, hall(rng)] + [tower(x, y, rng) for x, y in TW] + [garden(rng), yard(rng)])
    return {"base": base, "roof": hall_roof(rng)}


palace.open_view = (("roof",),)
palace.open_el = 60.0

DESERT_PALACE = {
    "desert_palace": ("Governor's Palace", (4, 3), palace),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/desert_palace.py",
#  "items": [
#   {"id": "village:desert_palace", "name": "Governor's Palace", "kind": "building", "grid_w": 4, "grid_h": 3, "preview": "dnd-minis/previews/village/desert_palace.jpg", "function": "palace",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}}
#  ]}
# ///

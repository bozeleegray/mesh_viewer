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

Frame: front = -Y, z up; everything inside 101.6 x 76.2 mm.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.capital_fountain import ripples
from village.desert_civic import FL, PH, T, _adobe, _arcade_wall, _door, _roof_lid, _vigas
from village.desert_kit import (cushion, date_palm, dome, dome_cavity, drum_dome, flagstones, pointed_lattice,
                                rring_lip, rug, sand_plate)
from village.vkit import D, U, box, cyl, pointed_shape

G = 25.4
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


# ------------------------------------------------------------------ audience hall
def hall(rng):
    zf = ZFL
    zb = H_ZT - 4.0
    front = [_door(0.0, zf, 12.0, 31.0), (None, _vigas([-14.8, -8.8, 9.2, 15.2], zb))]
    side = [pointed_lattice(0.0, zf + 12.0, 6.0, 12.0), (None, _vigas([-8.8, -2.8, 3.2, 9.2], zb))]
    back = [(None, _vigas([-14.8, -8.8, -2.8, 3.2, 9.2, 15.2], zb))]
    shell = _adobe(H_HX, H_HY, H_R, H_ZT, {"front": front, "left": side, "right": side, "back": back}, rng)
    lip = rring_lip(H_HX - T, H_HY - T, H_R - T, H_ZT)
    parts = [shell, lip]
    yi1 = H_HY - T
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
    # rugs and floor cushions for petitioners
    parts.append(rug(-5.0, 5.0, -H_HY + T + 2.0, yi1 - 10.5, zf))
    for s in (-1, 1):
        parts.append(rug(s * 10.5 - 3.5, s * 10.5 + 3.5, -6.0, 4.0, zf))
        for y in (-3.0, 1.5):
            parts.append(cushion(s * 10.5, y, zf + 0.3, sx=4.0, sy=3.0, h=1.6))
    return U(parts).translate((HC[0], HC[1], 0))


def hall_roof(rng):
    lid, z1 = _roof_lid(H_HX, H_HY, H_R, H_ZT, rng)
    big, _ = drum_dome(0.0, 0.0, z1, 10.0, 7.0, niches=8)
    roof = D(U([lid, big]), [dome_cavity(0.0, 0.0, H_ZT, 8.0)])
    return roof.translate((HC[0], HC[1], 0))


# ------------------------------------------------------------------ towers
def tower(x, y, rng):
    sg = config.seg(64)
    body = cyl(x, y, 0.0, TR + 0.6, 2.0, sg, r2=TR) + cyl(x, y, 1.99, TR, TZ - 2.0, sg)
    gw = fdm_pick(0.4, 0.6)
    cuts = [cyl(x, y, z, TR + 1, gw, sg) - cyl(x, y, z - 1, TR - fdm_pick(0.3, 0.45), gw + 2, sg) for z in np.arange(PH + 3.2, TZ - 2.0, 3.2)]
    body = D(body, cuts)
    # arrow-slit windows on the three non-garden sides, two storeys
    sw = fdm_pick(0.8, 1.2)
    slits = [box(-sw / 2, sw / 2, -TR - 1.0, -TR + 1.4, z0, z0 + 5.0).rotate((0, 0, a)).translate((x, y, 0))
             for a in (90, 180, 270) for z0 in (PH + 12.0, PH + 24.0)]
    body = D(body, slits)
    # string courses: projecting bands above and below the balcony storey
    body = U([body] + [cyl(x, y, z, TR + 0.5, 0.9, sg) for z in (PH + 8.0, PH + 31.0)])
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
    door = pointed_shape(0.0, zb + 1.0, 3.4, 9.0, -1.0, 0.8).translate((0, -TR, 0)).translate((x, y, 0))
    # top: crenellated parapet ring and a small dome
    zt = TZ
    par = cyl(x, y, zt - 0.01, TR + 0.6, 2.4, sg) - cyl(x, y, zt - 1, TR - 1.0, 5, sg)
    merl = [box(-1.2, 1.2, -TR - 0.7, -TR + 1.1, zt + 2.39, zt + 4.2).rotate((0, 0, 45 * k)).translate((x, y, 0)) for k in range(8)]
    top = dome(x, y, zt - 0.4, TR - 1.6, drum=1.2)
    return U([D(body, [door]), corbel, slab, rail, par, top] + posts + merl)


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
    ends = ((cx, cy - 9.0, cx, GY0 + 3.5), (cx, cy + 9.0, cx, GY1 - 4.0), (cx - 9.0, cy, -38.0, cy), (cx + 9.0, cy, 38.0, cy))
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
    # tile banding: a thin raised band round the basin rim
    band = D(star(cx, cy, 9.0, zr - 0.01, zr + 0.5), [star(cx, cy, 8.0, zr - 1, zr + 1)])
    return U([basin, ped, bowl, jet, band] + ch)


def shrubs(rng, zones, n):
    out = []
    for x0, x1, y0, y1 in zones:
        for _ in range(n):
            x, y = rng.uniform(x0, x1), rng.uniform(y0, y1)
            r = rng.uniform(1.2, 1.9)
            out.append(Manifold.sphere(r, config.seg(16)).scale((1, 1, 0.8)).translate((x, y, PH + r * 0.5)))
    return U(out)


def garden(rng):
    parts = []
    zt = PH + 16.0
    # side arcades and the front arcade with the gateway in the middle
    side_arches = [(v, 5.0, 11.0) for v in np.arange(GY0 + 5.5, GY1 - 3.0, 7.2)]
    for s in (-1, 1):
        x0, x1 = sorted((s * (HX - 1.8), s * (HX - 1.8 - T)))
        parts.append(_arcade_wall(x0, x1, GY0, GY1, zt, side_arches, rng, axis="y"))
    front_arches = [(u, 5.0, 11.0) for u in (-42.0, -34.0, -26.0, -18.0, 18.0, 26.0, 34.0, 42.0)] + [(0.0, 11.0, 30.0)]
    parts.append(_arcade_wall(-HX + 1.8, HX - 1.8, GY0, GY0 + T, zt, front_arches, rng, axis="x", skip=[(-8.0, 8.0)]))
    # gateway: a raised pishtaq frame round the tall arch
    gate = box(-8.0, 8.0, GY0 - 0.6, GY0 + T + 0.8, 0.0, PH + 36.0)
    gate = D(gate, [pointed_shape(0.0, PH + 0.6, 11.0, 30.0, GY0 - 3, GY0 + T + 3),
                    pointed_shape(0.0, PH + 0.6, 13.0, 32.0, GY0 - 3, GY0 - 0.3)])
    parts.append(gate)
    parts.append(fountain(rng))
    # palms and shrubs in the four quarter beds
    for sx in (-1, 1):
        for sy, yy in ((-1, -25.0), (1, -6.0)):
            parts.append(date_palm(sx * 24.0, yy, PH - 0.2, 30.0, rng, n=fdm_pick(9, 6), L=9.0))
    parts.append(shrubs(rng, [(-40, -12, -32, -21), (12, 40, -32, -21), (-40, -12, -11, -3), (12, 40, -11, -3)], 5))
    # flagstone terrace before the hall
    parts.append(flagstones(-18.0, 18.0, GY1 - 1.0, HC[1] - H_HY + 0.5, PH, rng))
    return U(parts)


def palace(seed=289):
    rng = np.random.default_rng(seed)
    keep = [(t[0], t[1], TR + 2.0) for t in TW]
    plate = sand_plate(-HX, HX, -HY, HY, rng, keep=keep, rip_boxes=[(-HX + 1.6, -22.0, 8.0, HY - 1.6), (22.0, HX - 1.6, 14.0, HY - 1.6)])
    base = U([plate, hall(rng)] + [tower(x, y, rng) for x, y in TW] + [garden(rng)])
    return {"base": base, "roof": hall_roof(rng)}


palace.open_view = (("roof",),)
palace.open_el = 60.0

DESERT_PALACE = {
    "desert_palace": ("Governor's Palace", (4, 3), palace),
}

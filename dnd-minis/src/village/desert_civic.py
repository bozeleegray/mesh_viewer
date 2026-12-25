"""Desert Oasis Town (#272): Domed Bathhouse (#279, `desert_bathhouse`, 2x2), Domed Temple (#280,
`desert_temple`, 3x3) and Oasis Well (#281, `desert_oasis_well`, 2x2).

Built on the shared desert kit (village/desert_kit.py, #466, #480): the rounded-shell variants crbox,
rring_lip, ripple_plate, coursing_cuts, pointed_lattice, drum_dome, dome_cavity and star_skylights, and
the kit vigas, jar and bench. Module-local pieces:
  _adobe          rounded-corner mud-brick wall shell: coursing, a floor slab, and openings cut on
                  the four straight faces
  _door           pointed arched opening with a raised plaster frame band
  _roof_lid       flat walkable roof lid with the rring_lip groove, parapet (or merlons) and spouts
Lids (roof slab with parapet and domes) print in their assembled orientation, flat underside down;
the groove ceiling is the only bridge (1.8 mm). Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.desert_kit import (bench, coursing_cuts, crbox, dome_cavity, drum_dome, finial, jar, pointed_lattice,
                                ripple_plate, rring_lip, star_skylights, vigas)
from village.vkit import CLEAR, G, D, U, box, cyl, cyl_x, cyl_y, on_face, pointed_shape, rod

PH = 2.0              # sand plate top
T = 2.4               # wall thickness
FL = 1.6              # floor slab thickness above the plate
FR = 2.6              # roof slab thickness

PT = 1.6              # parapet thickness


def _vigas(us, z):
    """Palm-trunk beam ends (kit vigas, r 1.2 mm); FDM protrusion 1.6 mm, so no sub-millimetre end ring."""
    return vigas(us, z, fdm_pick(1.8, 1.6), r=1.2)


# ------------------------------------------------------------------ walls
def _adobe(hx, hy, r, zt, faces, rng):
    """Mud-brick shell, outer half-size hx x hy, corner radius r, floor slab PH..PH+FL, walls to zt.
    faces: {face: [(cut, adds)]} with cut / adds in face-local coordinates (vkit.on_face)."""
    s = crbox(hx, hy, r, 0.0, zt) - crbox(hx - T, hy - T, r - T, PH + FL, zt + 1)
    s = D(s, coursing_cuts(hx, hy, r, PH, zt, rng))
    cuts, adds = [], []
    for face, ops in faces.items():
        for c, a in ops:
            if c is not None:
                cuts.append(on_face(c, face, 2 * hx, 2 * hy))
            if a is not None:
                adds.append(on_face(a, face, 2 * hx, 2 * hy))
    return U([D(s, cuts)] + adds)


def _door(u, z0, w, h, band=1.4, proud=None):
    """Pointed arched opening with a raised plaster frame band. Face-local (cut, add)."""
    proud = proud or fdm_pick(0.8, 1.1)
    cut = pointed_shape(u, z0, w, h, -3, T + 3)
    frame = pointed_shape(u, z0, w, h, -proud, 0.2, grow=band) - pointed_shape(u, z0 - 1, w, h + 1, -2, 1)
    return cut, frame


def _roof_lid(hx, hy, r, zt, rng, merlons=False):
    """Flat walkable roof lid on an adobe shell: slab zt..zt+FR with a groove matching the wall-top lip,
    rounded parapet (or stepped merlons on the straight runs) and two side rain spouts."""
    hi_x, hi_y, ri = hx - T, hy - T, r - T
    z1 = zt + FR
    slab = crbox(hx, hy, r, zt, z1)
    par = crbox(hx, hy, r, z1 - 0.01, z1 + 2.6) - crbox(hx - PT, hy - PT, r - PT, z1 - 1, z1 + 4)
    # half-round coping on the parapet: a 45-degree chamfer on the inner top edge
    cham = Manifold.batch_hull([crbox(hx - PT, hy - PT, r - PT, z1 + 2.0, z1 + 2.01), crbox(hx - PT + 0.6, hy - PT + 0.6, r - PT + 0.6, z1 + 2.6, z1 + 2.61)])
    par = D(par, [cham]) if not config.FDM else par
    adds = [par]
    if merlons:
        mw, mh = 2.6, 2.4
        for u in np.arange(-hx + r + 2.0, hx - r - 1.0, 5.2):
            for sy in (-1, 1):
                adds.append(Manifold.batch_hull([box(u, u + mw, sy * hy - (PT if sy > 0 else 0), sy * hy + (0 if sy > 0 else PT), z1 + 2.5, z1 + 2.5 + mh - 0.9),
                                                 box(u + 0.6, u + mw - 0.6, sy * hy - (PT if sy > 0 else 0), sy * hy + (0 if sy > 0 else PT), z1 + 2.5 + mh - 0.01, z1 + 2.5 + mh)]))
        for v in np.arange(-hy + r + 2.0, hy - r - 1.0, 5.2):
            for sx in (-1, 1):
                adds.append(Manifold.batch_hull([box(sx * hx - (PT if sx > 0 else 0), sx * hx + (0 if sx > 0 else PT), v, v + mw, z1 + 2.5, z1 + 2.5 + mh - 0.9),
                                                 box(sx * hx - (PT if sx > 0 else 0), sx * hx + (0 if sx > 0 else PT), v + 0.6, v + mw - 0.6, z1 + 2.5 + mh - 0.01, z1 + 2.5 + mh)]))
    spouts, notches = [], []
    for sx in (-1, 1):   # rain spouts: open channels on a 45-degree bracket, through a notch in the parapet
        xa, xb = sorted((sx * (hx - 0.5), sx * (hx + 2.0)))
        sw = fdm_pick(1.0, 1.5)    # FDM: wider spout, so the channel sides stay at least 1 mm
        sp = Manifold.batch_hull([box(xa, xb, -sw, sw, z1 + 0.2, z1 + 1.6),
                                  box(sx * hx - 0.01, sx * hx + 0.01, -sw, sw, z1 - 2.6, z1 - 2.59)])
        ca, cb = sorted((sx * (hx - PT - 0.5), sx * (hx + 2.5)))
        ch = box(ca, cb, -0.45, 0.45, z1 + 0.9, z1 + 3.0)
        spouts.append(D(sp, [ch]))
        notches.append(ch)
    adds[0] = D(adds[0], notches)
    adds += spouts
    lid = U([slab] + adds)
    return D(lid, [rring_lip(hi_x, hi_y, ri, zt, grow=CLEAR, below=0.6)]), z1


# ------------------------------------------------------------------ water
def _water(x0, x1, y0, y1, z, rng, n=3):
    """Ripple rings for a water surface at z inside the given rectangle (raised round-topped rings)."""
    rw = fdm_pick(0.7, 1.1)
    out = []
    cx, cy = (x0 + x1) / 2 + rng.uniform(-1, 1), (y0 + y1) / 2 + rng.uniform(-1, 1)
    clip = box(x0 + 0.4, x1 - 0.4, y0 + 0.4, y1 - 0.4, z - 1, z + 1)
    for k in range(n):
        rr = 1.4 + 2.2 * k
        out.append((cyl(cx, cy, z - 0.1, rr + rw / 2, 0.35, config.seg(48)) - cyl(cx, cy, z - 1, rr - rw / 2, 3, config.seg(48))) ^ clip)
    return U(out)


# ================================================================== Domed Bathhouse (#279)
BH_HX, BH_HY, BH_R = 23.0, 22.0, 5.0
BH_ZT = 40.0
BH_YP = -4.0                  # partition centre line (cool room in front, hot room behind)


def _bath_interior(rng):
    zf = PH + FL
    hix, hiy = BH_HX - T, BH_HY - T
    parts = []
    # partition with a pointed doorway, tied into the side walls
    part = box(-hix - 0.4, hix + 0.4, BH_YP - T / 2, BH_YP + T / 2, zf - 0.1, BH_ZT - 0.3)
    part = D(part, [pointed_shape(0, zf - 0.3, 12.0, 30.3, BH_YP - 3, BH_YP + 3)])
    parts.append(part)
    # --- hot room (behind): plunge pool with steps, benches, hot-stone basin, floor tiles
    px0, px1, py0, py1 = 1.0, hix, 8.0, hiy
    pool_h = 5.0
    wt = 1.6
    pool = box(px0, px1 + 0.3, py0, py1 + 0.3, zf - 0.1, zf + pool_h) - box(px0 + wt, px1 - wt + 2, py0 + wt, py1 - wt + 2, zf + 0.6, zf + 9)
    water = box(px0 + wt - 0.05, px1, py0 + wt - 0.05, py1, zf + 0.5, zf + pool_h - 1.2)
    parts += [pool, water, _water(px0 + wt, px1, py0 + wt, py1, zf + pool_h - 1.2, rng)]
    for k, (h, dy) in enumerate(((1.8, 4.2), (3.6, 2.1))):
        parts.append(bench(7.0, 14.0, py0 - dy, py0 + 0.1, zf, h + 0.1))
    parts.append(bench(-hix - 0.2, -hix + 4.0, BH_YP + T / 2 - 0.2, hiy + 0.2, zf, 6.0))
    # hot-stone basin on a pedestal, heaped with rounded stones
    bx, by = -9.0, 6.0
    sg = config.seg(32)
    parts += [cyl(bx, by, zf - 0.1, 2.0, 4.0, sg, r2=1.4), cyl(bx, by, zf + 3.8, 1.6, 1.4, sg, r2=3.0)]
    parts.append(cyl(bx, by, zf + 5.2, 3.0, 1.2, sg) - cyl(bx, by, zf + 5.6, 2.2, 3, sg))
    for j in range(7):
        a = 2 * math.pi * j / 7
        rr = 1.0 if j else 0.0
        parts.append(Manifold.sphere(1.0, config.seg(12)).scale((1.0, 0.9, 0.75)).translate((bx + rr * 1.2 * math.cos(a), by + rr * 1.2 * math.sin(a), zf + 6.0 + (0.6 if not j else 0))))
    # water jug and a bucket by the pool
    parts.append(jar(-1.5, 15.5, zf - 0.1, 1.92, 5.44))
    b = cyl(-5.0, 16.5, zf - 0.1, 1.8, 2.6, sg, r2=2.0) - cyl(-5.0, 16.5, zf + 0.6, 2.0 - fdm_pick(0.7, 1.1), 3, sg)
    parts.append(b)
    # --- cool room (front): benches, fountain basin, folded towels, wall pegs
    parts.append(bench(-hix - 0.2, -hix + 4.0, -hiy - 0.2, BH_YP - T / 2 + 0.2, zf, 6.0))
    parts.append(bench(hix - 4.0, hix + 0.2, -hiy - 0.2, BH_YP - T / 2 + 0.2, zf, 6.0))
    fx, fy = -9.0, -12.0
    basin = cyl(fx, fy, zf - 0.1, 3.8, 3.6, sg) - cyl(fx, fy, zf + 0.6, 3.8 - fdm_pick(1.0, 1.2), 4, sg)
    spout = U([cyl(fx, fy, zf, 0.9, 6.0, sg), cyl(fx, fy, zf + 5.0, 0.9, 1.6, sg, r2=2.2), cyl(fx, fy, zf + 6.59, 2.2, 0.6, sg), Manifold.sphere(0.9, sg).translate((fx, fy, zf + 7.0))])
    parts += [basin, cyl(fx, fy, zf + 0.5, 3.0, 1.9, sg), spout]
    for k in range(3):     # folded towels on the right bench
        y = -17.0 + 4.0 * k
        parts.append(Manifold.batch_hull([box(hix - 3.6, hix - 0.6, y, y + 3.0, zf + 5.8, zf + 5.81),
                                          box(hix - 3.4, hix - 0.8, y + 0.2, y + 2.8, zf + 7.0 + 0.3 * (k % 2), zf + 7.01 + 0.3 * (k % 2))]))
    # floor tiles (hot room) and pavers (cool room): shallow grooves
    gw = fdm_pick(0.4, 0.6)
    tiles = []
    for v in np.arange(-hix + 4.0, hix, 4.0):
        tiles.append(box(v - gw / 2, v + gw / 2, -hiy, hiy, zf - 0.3, zf + 0.1))
    for v in np.arange(-hiy + 4.0, hiy, 4.0):
        tiles.append(box(-hix, hix, v - gw / 2, v + gw / 2, zf - 0.3, zf + 0.1))
    return U(parts), tiles


def desert_bathhouse(seed=279):
    """Domed Bathhouse (2x2). Pieces: base (plate, walls, rooms), roof (flat roof with the domes)."""
    rng = np.random.default_rng(seed)
    hp = G - 0.2
    zf = PH + FL
    zb = BH_ZT - 4.0
    hx, hy = BH_HX, BH_HY
    # beam ends 0.2 mm off the integer grid: at u = -18, -12 ... their flanks (r 1.2) were tangent to the
    # resin head-joint faces (u = j +- 0.2) at the beam axis height, leaving non-manifold edges (#511)
    front = [_door(0.0, zf, 14.0, 32.0), (None, _vigas([-17.8, -11.8, 12.2, 18.2], zb))]
    # cool room lattice windows on both sides (world y = -12): left face u = 12, right face u = -12
    left = [pointed_lattice(12.0, zf + 13.0, 7.0, 12.0), (None, _vigas([-15.8, -7.8, 0.2, 8.2, 16.2], zb))]
    right = [pointed_lattice(-12.0, zf + 13.0, 7.0, 12.0), (None, _vigas([-15.8, -7.8, 0.2, 8.2, 16.2], zb))]
    # back: blind furnace stoke hole with glowing coals; small round steam vent high up
    stoke = pointed_shape(-6.0, PH, 7.0, 9.0, -3, 1.2)
    coals = U([Manifold.sphere(1.0, config.seg(12)).scale((1.1, 0.8, 0.7)).translate((-6.0 + dx, 0.5, PH + 0.6 + dz))
               for dx, dz in ((-1.8, 0), (0, 0), (1.8, 0), (-0.9, 0.9), (0.9, 0.9))])
    stoke_frame = pointed_shape(-6.0, PH, 7.0, 9.0, -0.8, 0.2, grow=1.2) - pointed_shape(-6.0, PH - 1, 7.0, 10.0, -2, 1)
    vent = cyl_y(10.0, zb - 5.0, 1.6, -3, T + 3, config.seg(24))
    back = [(stoke, U([coals, stoke_frame])), (vent, _vigas([-15.8, -7.8, 0.2, 8.2, 16.2], zb))]
    shell = _adobe(hx, hy, BH_R, BH_ZT, {"front": front, "left": left, "right": right, "back": back}, rng)
    interior, tiles = _bath_interior(rng)
    lip = rring_lip(hx - T, hy - T, BH_R - T, BH_ZT)
    # woodpile against the back wall by the stoke hole (logs on a chocked stack)
    logs = []
    for row, n in enumerate((4, 3, 2)):
        for j in range(n):
            x = 8.0 + 2.1 * j + 1.05 * row
            logs.append(cyl_y(x, PH + 0.9 + 1.8 * row, 1.1, hy + 0.2, hy + 2.9, config.seg(16)))
    keep = crbox(hx + 1.6, hy + 1.6, BH_R + 1.6, 0, 10) + box(6.0, 18.0, hy, hp, 0, 10)
    plate = ripple_plate(hp, rng, keep)
    base = U([plate, D(shell, tiles), interior, lip] + logs)
    # roof: hollow hot-room dome with star skylights, small solid cool-room dome, chimney
    roof, z1 = _roof_lid(hx, hy, BH_R, BH_ZT, rng)
    hot_y = 7.0
    # R 12.2, so the 0.8 mm drum moulding clears the parapet (y 20.4) and the cool-room dome's moulding
    # (y -6.4) by 0.4 mm instead of touching both, which pinches the mesh there (#507, #511)
    big, _ = drum_dome(0.0, hot_y, z1, 12.2, 2.5)
    small, _ = drum_dome(0.0, -13.2, z1, 6.0, 1.8, fin=0.7)
    ch = U([crbox(3.0, 2.6, 1.2, z1, z1 + 8.0).translate((-17.5, 16.0, 0)),
            Manifold.batch_hull([crbox(3.0, 2.6, 1.2, z1 + 7.0, z1 + 7.01), crbox(3.8, 3.4, 1.6, z1 + 7.8, z1 + 8.8)]).translate((-17.5, 16.0, 0))])
    ch = D(ch, [crbox(1.4, 1.1, 0.5, z1 + 3.0, z1 + 12.0).translate((-17.5, 16.0, 0))])
    roof = U([roof, big, small, ch])
    roof = D(roof, [dome_cavity(0.0, hot_y, BH_ZT, 9.5)] + star_skylights(0.0, hot_y, BH_ZT, 35.0, 1.8, 5, 22.0, rot=0.3)
             )
    return {"base": base, "roof": roof}


desert_bathhouse.open_view = (("roof",),)
desert_bathhouse.open_el = 60.0


# ================================================================== Domed Temple (#280)
TP_HX, TP_HY, TP_R = 30.0, 19.0, 5.0
TP_CY = 13.0                   # prayer hall centre (hall y -6 .. 32)
TP_ZT = 42.0
CY_WALL = 24.0                 # courtyard arcade wall top
CY_Y0 = -36.0                  # courtyard front wall outer face
CY_X = 32.4                    # courtyard side walls outer face
MN = (-30.0, -30.0)            # minaret axis


def _arcade_wall(x0, x1, y0, y1, ztop, arches, rng, axis="x", skip=()):
    """Straight courtyard wall (box) with pointed arched openings (u positions along the wall) and
    rounded merlons on top; mud-brick coursing on both faces."""
    w = box(x0, x1, y0, y1, 0.0, ztop)
    cuts = []
    gw, gd = fdm_pick(0.4, 0.6), fdm_pick(0.3, 0.45)
    for z in np.arange(PH + 3.2, ztop - 1.0, 3.2):
        if axis == "x":
            cuts += [box(x0 - 1, x1 + 1, y0 - 1, y0 + gd, z, z + gw), box(x0 - 1, x1 + 1, y1 - gd, y1 + 1, z, z + gw)]
        else:
            cuts += [box(x0 - 1, x0 + gd, y0 - 1, y1 + 1, z, z + gw), box(x1 - gd, x1 + 1, y0 - 1, y1 + 1, z, z + gw)]
    adds = []
    for u, aw, ah in arches:
        if axis == "x":
            c = pointed_shape(u, PH + 0.6, aw, ah, y0 - 2, y1 + 2)
            pr = fdm_pick(0.6, 1.1)
            band = pointed_shape(u, PH + 0.6, aw, ah, y0 - pr, y1 + pr, grow=fdm_pick(1.0, 1.2)) - pointed_shape(u, PH, aw, ah + 1, y0 - 3, y1 + 3)
        else:
            c = pointed_shape(0, PH + 0.6, aw, ah, -x1 - 2, -x0 + 2).rotate((0, 0, 90)).translate((0, u, 0))
            pr = fdm_pick(0.6, 1.1)
            band = (pointed_shape(0, PH + 0.6, aw, ah, -x1 - pr, -x0 + pr, grow=fdm_pick(1.0, 1.2))
                    - pointed_shape(0, PH, aw, ah + 1, -x1 - 3, -x0 + 3)).rotate((0, 0, 90)).translate((0, u, 0))
        cuts.append(c)
        adds.append(band)
    w = D(w, cuts)
    # rounded merlons
    L = (x1 - x0) if axis == "x" else (y1 - y0)
    n = int(L // 4.4)
    for j in range(n):
        f = (j + 0.5) / n
        if axis == "x":
            u = x0 + f * (x1 - x0)
            if any(a <= u <= b for a, b in skip):
                continue
            adds.append(U([box(u - 1.3, u + 1.3, y0, y1, ztop - 0.01, ztop + 1.6), cyl_y(u, ztop + 1.6, 1.3, y0, y1, config.seg(16))]))
        else:
            v = y0 + f * (y1 - y0)
            adds.append(U([box(x0, x1, v - 1.3, v + 1.3, ztop - 0.01, ztop + 1.6), cyl_x(v, ztop + 1.6, 1.3, x0, x1, config.seg(16))]))
    return U([w] + adds)


def _minaret(rng):
    """Tall slender tower: square plinth to the wall top, round brick-banded shaft, a balcony on a
    45-degree corbel with a pierced railing, a slimmer upper shaft with a door, a small dome and finial."""
    x, y = MN
    sg = config.seg(48)
    z_pl = CY_WALL + 2.0
    plinth = Manifold.batch_hull([box(x - 5.6, x + 5.6, y - 5.6, y + 5.6, 0, z_pl - 1.2), box(x - 5.0, x + 5.0, y - 5.0, y + 5.0, z_pl - 0.01, z_pl)])
    r1, zb1 = 4.2, 62.0
    shaft = cyl(x, y, z_pl - 0.5, r1 + 0.4, 2.0, sg, r2=r1) + cyl(x, y, z_pl, r1, zb1 - z_pl, sg)
    gw, gd = fdm_pick(0.5, 0.7), fdm_pick(0.35, 0.5)
    bands = [cyl(x, y, z, r1 + 1, gw, sg) - cyl(x, y, z - 1, r1 - gd, gw + 2, sg) for z in np.arange(z_pl + 4.0, zb1 - 4.0, 4.0)]
    shaft = D(shaft, bands)
    # blind slit windows up the shaft, turned to the courtyard
    slits = []
    for z, a in ((36.0, 45.0), (47.0, 135.0), (55.0, 45.0)):
        s = Manifold.batch_hull([box(-0.6, 0.6, -1.0, 1.0, z, z + 4.0), box(-0.01, 0.01, -1.0, 1.0, z + 4.6, z + 4.61)])
        slits.append(s.translate((0, -r1, 0)).rotate((0, 0, a)).translate((x, y, 0)))
    shaft = D(shaft, slits)
    rb = 7.0
    corbel = cyl(x, y, zb1 - (rb - r1), r1, rb - r1, sg, r2=rb)
    floor = cyl(x, y, zb1 - 0.01, rb, 1.0, sg)
    rt = fdm_pick(1.0, 1.2)
    rail = cyl(x, y, zb1 + 0.9, rb, 3.2, sg) - cyl(x, y, zb1, rb - rt, 6, sg)
    holes = []
    for j in range(16):
        a = 360.0 * j / 16
        holes.append(pointed_shape(0, zb1 + 1.3, 1.4, 1.6, -2, 2).translate((0, -rb + rt / 2, 0)).rotate((0, 0, a)).translate((x, y, 0)))
    rail = D(rail, holes)
    cap_rail = cyl(x, y, zb1 + 4.0, rb + 0.3, 0.6, sg) - cyl(x, y, zb1, rb - rt - 0.3, 6, sg)
    r2, zt2 = 3.0, zb1 + 13.0
    upper = cyl(x, y, zb1 + 0.5, r2, zt2 - zb1 - 0.5, sg)
    door = pointed_shape(0, zb1 + 1.0, 2.2, 5.5, -1, 0.9).translate((0, -r2, 0)).rotate((0, 0, 45.0)).translate((x, y, 0))
    upper = D(upper, [door])
    mould = U([cyl(x, y, zt2 - 0.8, r2, 0.8, sg, r2=r2 + 0.8), cyl(x, y, zt2, r2 + 0.8, 0.6, sg)])
    dome = (Manifold.sphere(r2 + 0.4, sg).scale((1, 1, 1.25)) ^ box(-9, 9, -9, 9, 0, 9)).translate((x, y, zt2 + 0.5))
    fin = finial(x, y, zt2 + 0.5 + (r2 + 0.4) * 1.25 - 0.4, 0.7)
    return U([plinth, shaft, corbel, floor, rail, cap_rail, upper, mould, dome, fin])


def _temple_hall_interior(rng):
    """Prayer hall: rows of prayer rugs, a pulpit stair (minbar) beside the mihrab, hanging-lamp hooks."""
    zf = PH + FL
    hix, hiy = TP_HX - T, TP_HY - T
    parts = []
    rug_t = fdm_pick(0.5, 1.2)
    gw = fdm_pick(0.4, 0.6)
    for row, y in enumerate((-12.5, -4.5)):
        for x in np.arange(-21.0, 21.1, 7.0):
            if abs(x) < 4.0:
                continue
            rug = box(x - 2.6, x + 2.6, y - 3.4, y + 3.4, zf - 0.1, zf + rug_t)
            border = box(x - 2.6 + 0.8, x + 2.6 - 0.8, y - 3.4 + 0.8, y + 3.4 - 0.8, zf + rug_t - 0.25, zf + 2)
            inner = box(x - 2.6 + 0.8 + gw, x + 2.6 - 0.8 - gw, y - 3.4 + 0.8 + gw, y + 3.4 - 0.8 - gw, zf - 0.1, zf + rug_t)
            parts.append(rug if config.FDM else U([D(rug, [border]), inner]))
    # minbar: a stair of six steps rising towards the back wall, between solid triangular side walls,
    # with a small canopy-topped platform
    mx0, mx1 = 7.0, 11.0
    y0 = hiy - 14.0
    steps = [box(mx0, mx1, y0 + 2.0 * k, hiy + 0.2, zf - 0.1, zf + 2.2 * (k + 1)) for k in range(6)]
    sw = fdm_pick(1.0, 1.2)
    side = [Manifold.batch_hull([box(x, x + sw, y0, y0 + 0.01, zf - 0.1, zf + 2.2), box(x, x + sw, hiy - 0.01, hiy + 0.2, zf - 0.1, zf + 15.0)])
            for x in (mx0 - sw, mx1)]
    posts = [box(x, x + sw, hiy - 3.0, hiy - 3.0 + sw, zf + 13.0, zf + 20.0) for x in (mx0 - sw, mx1)]
    cap = Manifold.batch_hull([box(mx0 - sw, mx1 + sw, hiy - 3.4, hiy + 0.2, zf + 20.0, zf + 20.6),
                               box((mx0 + mx1) / 2 - 0.3, (mx0 + mx1) / 2 + 0.3, hiy - 1.8, hiy - 1.2, zf + 23.0, zf + 23.01)])
    parts += steps + side + posts + [cap]
    return U(parts)


def desert_temple(seed=280):
    """Domed Temple (3x3). Pieces: base (plate, courtyard, minaret, prayer hall), roof (hall roof and
    the great dome)."""
    rng = np.random.default_rng(seed)
    hp = 1.5 * G - 0.2
    zf = PH + FL
    hx, hy = TP_HX, TP_HY
    zb = TP_ZT - 4.0
    # hall faces (local frame centred on the hall)
    front = [_door(0.0, zf, 14.0, 32.0), pointed_lattice(-17.0, zf + 15.0, 7.0, 13.0), pointed_lattice(17.0, zf + 15.0, 7.0, 13.0)]
    sides = lambda: [pointed_lattice(0.0, zf + 15.0, 7.0, 13.0), (None, _vigas([-14, -7, 7, 14], zb))]
    back_beams = (None, _vigas([-24, -18, -12, 12, 18, 24], zb))
    shell = _adobe(hx, hy, TP_R, TP_ZT, {"front": front, "left": sides(), "right": sides(), "back": [back_beams]}, rng)
    # mihrab: a half-round bay standing out of the back wall, with a deep pointed niche inside
    sg = config.seg(48)
    rb = 5.0
    bay = U([cyl(0, hy - 0.5, 0, rb, 26.0, sg) ^ box(-rb, rb, hy - 0.5, hy + rb, -1, 40),
             (cyl(0, hy - 0.5, 26.0 - 0.01, rb, rb, sg, r2=0.0) ^ box(-rb, rb, hy - 0.5, hy + rb, -1, 40))])
    niche = pointed_shape(0, zf, 7.0, 21.0, -1.0, rb + 0.6).translate((0, hy - T - 0.5, 0))
    niche = niche ^ (cyl(0, hy - 0.5, 0, rb - 1.2, 40, sg) + box(-4, 4, hy - T - 1, hy - 0.4, 0, 40))
    nframe = pointed_shape(0, zf, 7.0, 21.0, hy - T - 0.8, hy - T + 0.1, grow=1.4) - pointed_shape(0, zf - 1, 7.0, 22.0, hy - T - 3, hy - T + 1)
    shell = D(U([shell, bay]), [niche])
    hall = U([shell, nframe, _temple_hall_interior(rng), rring_lip(hx - T, hy - T, TP_R - T, TP_ZT)]).translate((0, TP_CY, 0))
    # courtyard: front arcade wall with the gate portal, side arcade walls, flagstones, fountain
    yf0, yf1 = CY_Y0, CY_Y0 + T
    hall_front = TP_CY - hy
    wl = _arcade_wall(-CY_X, -CY_X + T, yf0, hall_front + 6.0, CY_WALL, [(-18.0, 6.0, 15.0), (-9.0, 6.0, 15.0)], rng, axis="y")
    wr = _arcade_wall(CY_X - T, CY_X, yf0, hall_front + 6.0, CY_WALL, [(-27.0, 6.0, 15.0), (-18.0, 6.0, 15.0), (-9.0, 6.0, 15.0)], rng, axis="y")
    wf = _arcade_wall(-CY_X, CY_X, yf0, yf1, CY_WALL, [(-14.0, 6.0, 15.0), (0.0, 14.0, 30.0), (14.0, 6.0, 15.0), (23.0, 6.0, 15.0)], rng, axis="x",
                        skip=[(-12.5, 12.5)])
    # gate portal (pishtaq): a raised rectangular frame rising above the wall around the main arch
    portal = box(-11.0, 11.0, yf0 - 1.2, yf1, 0.0, 38.0) - box(-9.0, 9.0, yf0 - 2.0, yf0 - 0.4, PH + 0.6, 36.0)
    portal = D(portal, [pointed_shape(0, PH + 0.6, 14.0, 30.0, yf0 - 3, yf1 + 3)])
    portal_cap = Manifold.batch_hull([box(-11.6, 11.6, yf0 - 1.8, yf1 + 0.4, 37.4, 38.0), box(-11.0, 11.0, yf0 - 1.2, yf1, 36.8, 36.81)])
    pmerl = [U([box(u - 1.1, u + 1.1, yf0 - 1.2, yf1, 38.0 - 0.01, 39.6), cyl_y(u, 39.6, 1.1, yf0 - 1.2, yf1, config.seg(16))])
             for u in np.arange(-9.9, 10.0, 3.3)]
    portal = U([portal, portal_cap] + pmerl)
    # courtyard paving: flagstones raised 0.4 mm with grooved joints
    cx0, cx1, cy0, cy1 = -CY_X + T, CY_X - T, yf1, hall_front
    pave = box(cx0, cx1, cy0, cy1 + 0.5, PH - 0.1, PH + 0.4)
    gw = fdm_pick(0.4, 0.6)
    joints = []
    for k, y in enumerate(np.arange(cy0 + 5.0, cy1, 5.0)):
        joints.append(box(cx0, cx1, y - gw / 2, y + gw / 2, PH + 0.1, PH + 1))
        off = 3.5 * (k % 2)
        for x in np.arange(cx0 + 3.0 + off, cx1, 7.0):
            joints.append(box(x - gw / 2, x + gw / 2, y - 5.0, y, PH + 0.1, PH + 1))
    pave = D(pave, joints)
    # ablution fountain: an octagonal basin with water, a pillar and a bowl
    fx, fy = 8.0, -20.0
    oct_ = lambda r, z0, h: Manifold.cylinder(h, r, r, 8).rotate((0, 0, 22.5)).translate((fx, fy, z0))
    basin = oct_(6.0, PH, 4.0) - oct_(6.0 - fdm_pick(1.3, 1.5), PH + 0.8, 5)
    water = oct_(6.0 - fdm_pick(1.3, 1.5) + 0.05, PH + 0.6, 2.2)
    pillar = U([cyl(fx, fy, PH, 1.3, 6.5, sg), cyl(fx, fy, PH + 6.5, 1.3, 1.8, sg, r2=3.1), cyl(fx, fy, PH + 8.3, 3.1, 0.6, sg)])
    pillar = D(pillar, [cyl(fx, fy, PH + 8.5, 2.3, 2, sg)])
    fountain = U([basin, water, _water(fx - 4, fx + 4, fy - 4, fy + 4, PH + 2.8, rng, 2), pillar])
    jars = [jar(-20.0, -14.0, PH + 0.3, 2.16, 6.12), jar(-16.5, -12.5, PH + 0.3, 1.80, 5.10)]
    minaret = _minaret(rng)
    keep = U([crbox(hx + 1.6, hy + 7.0, TP_R + 1.6, 0, 10).translate((0, TP_CY, 0)),
              box(-CY_X - 1.6, CY_X + 1.6, CY_Y0 - 1.6, hall_front + 2, 0, 10),
              cyl(MN[0], MN[1], 0, 8.5, 10)])
    plate = ripple_plate(hp, rng, keep)
    base = U([plate, hall, wl, wr, wf, portal, pave, fountain, minaret] + jars)
    base = base ^ box(-hp - 0.1, hp + 0.1, -hp - 0.1, hp + 0.1, -1, 200)
    # roof lid: flat roof with merlons, the great dome on a niche-cut drum, two small corner domes
    roof, z1 = _roof_lid(hx, hy, TP_R, TP_ZT, rng, merlons=True)
    great, _ = drum_dome(0.0, 0.0, z1, 16.0, 6.0, k=1.12, niches=16, fin=1.3)
    c1, _ = drum_dome(-22.0, 11.0, z1, 4.2, 1.6, fin=0.6)
    c2, _ = drum_dome(22.0, 11.0, z1, 4.2, 1.6, fin=0.6)
    roof = D(U([roof, great, c1, c2]), [dome_cavity(0.0, 0.0, TP_ZT, 13.0)])
    roof = roof.translate((0, TP_CY, 0))
    return {"base": base, "roof": roof}


desert_temple.open_view = (("roof",),)
desert_temple.open_el = 60.0


# ================================================================== Oasis Well (#281)
def _chain(pts, rs, seg=None):
    s = seg or config.seg(20)
    return U([Manifold.batch_hull([Manifold.sphere(ra, s).translate(tuple(p)), Manifold.sphere(rb, s).translate(tuple(q))])
              for p, q, ra, rb in zip(pts[:-1], pts[1:], rs[:-1], rs[1:])])


def _palm(x, y, h, lean, lean_deg, rng, n_fronds=8, L=8.5):
    """Date palm: a leaning, tapering trunk with leaf-scar rings, a crown of arching fronds (midrib
    with leaflet plates angled down either side) and a cluster of dates under the crown."""
    th = math.radians(lean_deg)
    dx, dy = math.cos(th), math.sin(th)
    pts, rs = [], []
    n = 12
    for k in range(n + 1):
        t = k / n
        off = lean * t ** 1.7
        pts.append((x + off * dx, y + off * dy, PH - 0.3 + h * t))
        rs.append(1.9 - 0.7 * t)
    parts = [_chain(pts, rs, config.seg(20)), cyl(x, y, PH - 0.3, 3.0, 2.2, config.seg(24), r2=1.9)]
    for k in range(1, n):
        p = pts[k]
        parts.append(Manifold.sphere(1.0, config.seg(16)).scale((rs[k] * 1.2, rs[k] * 1.2, 0.6)).translate(p))
    top = np.array(pts[-1])
    parts.append(Manifold.sphere(2.0, config.seg(20)).scale((1, 1, 0.8)).translate(tuple(top)))
    # dates: a bunch of small spheres hanging below the crown
    for j in range(9):
        a = rng.uniform(0, 2 * math.pi)
        rr = rng.uniform(0.7, 1.2)
        parts.append(Manifold.sphere(fdm_pick(0.7, 0.8), config.seg(12)).translate((top[0] + rr * math.cos(a), top[1] + rr * math.sin(a), top[2] - rng.uniform(1.8, 3.0))))
    lt = fdm_pick(1.0, 1.5)
    rib_r = config.r_haft(0.55)
    for j in range(n_fronds):
        a = 2 * math.pi * j / n_fronds + rng.uniform(-0.2, 0.2)
        ca, sa = math.cos(a), math.sin(a)
        Lj = L * rng.uniform(0.85, 1.05)
        fp = []
        for d in np.linspace(0, Lj, 7):
            f = d / Lj
            fp.append(tuple(top + np.array([d * ca, d * sa, 2.6 * math.sin(math.pi * f * 0.75) - 4.2 * f * f])))
        parts.append(_chain(fp, [rib_r] * len(fp), config.seg(12)))
        if config.FDM:
            # FDM: each frond is one continuous blade (1.5 mm plate, 3.6 mm tapering to 1.6 mm wide)
            # following the rib, instead of separate leaflets that leave sub-millimetre slivers
            segs = []
            for k in range(len(fp)):
                f = k / (len(fp) - 1)
                segs.append(Manifold.sphere(1.0, config.seg(12)).scale((0.9, 1.8 - 1.0 * f, 0.75)).rotate((0, 0, math.degrees(a))).translate(fp[k]))
            parts += [Manifold.batch_hull([p0, p1]) for p0, p1 in zip(segs[:-1], segs[1:])]
            continue
        for k in range(1, len(fp)):
            p = np.array(fp[k])
            f = k / (len(fp) - 1)
            ll = 3.4 * (1.0 - 0.55 * f)
            w = fdm_pick(1.3, 1.8) * (1.0 - 0.3 * f)
            for side in (-1, 1):
                leaf = Manifold.batch_hull([box(0, 0.1, -w / 2, w / 2, -lt / 2, lt / 2), box(ll - 0.1, ll, -max(w * 0.2, fdm_pick(0.4, 0.6)), max(w * 0.2, fdm_pick(0.4, 0.6)), -lt / 2, lt / 2)])
                ang = math.degrees(a) + side * 70.0
                parts.append(leaf.rotate((0, 35.0, 0)).rotate((0, 0, ang)).translate(tuple(p)))
    return U(parts)


def _trough(x0, x1, y0, y1, h, rng):
    """Stone water trough with water 1.3 mm below the rim, ripples and a worn lip."""
    wt = fdm_pick(1.4, 1.6)
    t = Manifold.batch_hull([box(x0, x1, y0, y1, PH - 0.1, PH + h - 0.5), box(x0 + 0.3, x1 - 0.3, y0 + 0.3, y1 - 0.3, PH + h - 0.01, PH + h)])
    t = t - box(x0 + wt, x1 - wt, y0 + wt, y1 - wt, PH + 1.0, PH + h + 1)
    zw = PH + h - 1.3
    water = box(x0 + wt - 0.05, x1 - wt + 0.05, y0 + wt - 0.05, y1 - wt + 0.05, PH + 0.9, zw)
    return U([t, water, _water(x0 + wt, x1 - wt, y0 + wt, y1 - wt, zw, rng, 2)])


def desert_oasis_well(seed=281):
    """Oasis Well (2x2). Pieces: base (one print; solid scenery)."""
    rng = np.random.default_rng(seed)
    hp = G - 0.2
    sg = config.seg(64)
    wx, wy = 0.0, 2.0
    parts = []
    # paved apron under the canopy: flagstones with grooved joints
    apron = cyl(wx, wy, PH - 0.1, 12.0, 0.6, sg)
    gw = fdm_pick(0.4, 0.6)
    joints = [cyl(wx, wy, PH + 0.2, rr + gw / 2, 1, sg) - cyl(wx, wy, PH, rr - gw / 2, 2, sg) for rr in (8.8,)]
    for j in range(10):
        a = 360.0 * j / 10 + 9.0
        joints.append(box(7.5, 12.5, -gw / 2, gw / 2, PH + 0.2, PH + 1).rotate((0, 0, a)).translate((wx, wy, 0)))
    parts.append(D(apron, joints))
    # well curb: coursed stone ring with a 45-degree coping
    ro, ri, hc = 7.2, 5.0, 6.0
    curb = cyl(wx, wy, PH - 0.1, ro, hc, sg) - cyl(wx, wy, PH + 0.5, ri, 20, sg)
    cuts = []
    for k, z in enumerate(np.arange(PH + 1.6, PH + hc - 1.0, 1.8)):
        cuts.append(cyl(wx, wy, z, ro + 1, gw, sg) - cyl(wx, wy, z - 1, ro - fdm_pick(0.3, 0.45), 3, sg))
        for j in range(9):
            a = 360.0 * (j + 0.5 * (k % 2)) / 9
            cuts.append(box(ro - 0.4, ro + 1, -gw / 2, gw / 2, z - 1.8 + gw, z).rotate((0, 0, a)).translate((wx, wy, 0)))
    curb = D(curb, cuts)
    coping = U([cyl(wx, wy, PH + hc - 0.1, ro, 0.4, sg, r2=ro + 0.4), cyl(wx, wy, PH + hc + 0.3, ro + 0.4, 0.9, sg)]) - cyl(wx, wy, PH, ri, 20, sg)
    dark = cyl(wx, wy, PH + 0.4, ri + 0.05, 1.0, sg)
    # FDM: one ripple ring; the outer ring (r 3.6) is sliced near-tangentially by the 7.2 mm clip square (#507)
    parts += [curb, coping, dark, _water(wx - 4, wx + 4, wy - 4, wy + 4, PH + 1.4, rng, fdm_pick(2, 1))]
    # pulley frame: two posts with 45-degree knee braces, a cross beam, a grooved wheel, rope and bucket
    zbm = PH + 26.0
    pw = 1.0
    for sx in (-1, 1):
        px = wx + sx * 8.6
        parts.append(box(px - pw, px + pw, wy - pw, wy + pw, PH - 0.1, zbm + 1.2))
        parts.append(rod((px, wy, zbm - 4.5), (px - sx * 4.0, wy, zbm - 0.5), config.r_haft(0.6)))
        pb = pw + 0.5  # overlap the curb (r 7.2) by 0.1 mm instead of touching it along a line
        parts.append(box(px - pb, px + pb, wy - pb, wy + pb, PH - 0.1, PH + 1.6))
    beam = Manifold.batch_hull([cyl_x(wy, zbm, 1.1, wx - 9.8, wx + 9.8, config.seg(16)),
                                box(wx - 9.8, wx + 9.8, wy - 0.05, wy + 0.05, zbm - 1.1 * 1.414, zbm - 1.1 * 1.414 + 0.01)])
    parts.append(beam)
    wr = 2.6
    hw = fdm_pick(0.8, 1.3)
    wheel = cyl_x(wy, zbm - wr - 0.6, wr, wx - hw, wx + hw, config.seg(32))
    wheel = D(wheel, [cyl_x(wy, zbm - wr - 0.6, wr + 1, wx - 0.3, wx + 0.3, config.seg(32)) - cyl_x(wy, zbm - wr - 0.6, wr - 0.5, wx - 1, wx + 1, config.seg(32))])
    hub = U([box(wx - hw - 0.8, wx - hw, wy - 0.6, wy + 0.6, zbm - wr - 1.4, zbm), box(wx + hw, wx + hw + 0.8, wy - 0.6, wy + 0.6, zbm - wr - 1.4, zbm),
             cyl_x(wy, zbm - wr - 0.6, 0.8, wx - hw - 1.0, wx + hw + 1.0, config.seg(16))])
    parts += [wheel, hub]
    rr = config.r_haft(0.45)
    zbk = PH + 11.0
    ry = wy - wr + 0.4
    parts.append(rod((wx, ry, zbm - wr - 0.6), (wx, ry, zbk + 3.0), rr))
    # bucket hanging on the rope (open top, bail handle)
    bt = fdm_pick(0.7, 1.1)
    bucket = cyl(wx, ry, zbk, 1.6, 2.6, config.seg(32), r2=2.0) - cyl(wx, ry, zbk + 0.7, 1.6 - bt + 0.11, 2.6, config.seg(32), r2=2.0 - bt + 0.11 + 0.31)
    bail = rod((wx - 1.9, ry, zbk + 2.4), (wx, ry, zbk + 3.4), rr) + rod((wx + 1.9, ry, zbk + 2.4), (wx, ry, zbk + 3.4), rr)
    parts += [bucket, bail]
    # the other rope end runs to a cleat on the right post
    parts.append(rod((wx, wy + wr - 0.4, zbm - wr - 0.6), (wx + 7.6, wy + 0.6, PH + 13.0), rr))
    parts.append(box(wx + 7.4, wx + 8.0, wy - 0.4, wy + 1.4, PH + 12.0, PH + 14.0))
    # shade canopy: a 45-degree pyramid of cloth (1.2 mm thick) on four posts, scalloped valance,
    # hip seams and a knob at the apex
    ca = 15.0
    z0c = PH + 28.0
    off = 1.2 * math.sqrt(2)

    def pyr(a, z):
        return Manifold.batch_hull([box(-a, a, -a, a, z, z + 0.001), box(-0.01, 0.01, -0.01, 0.01, z + a - 0.01, z + a)]).translate((wx, wy, 0))

    canopy = pyr(ca, z0c) - pyr(ca, z0c - off)
    vt = fdm_pick(1.0, 1.2)
    val = box(wx - ca, wx + ca, wy - ca, wy + ca, z0c - 2.6, z0c + 0.05) - box(wx - ca + vt, wx + ca - vt, wy - ca + vt, wy + ca - vt, z0c - 4, z0c + 1)
    sc = []
    for u in np.arange(-ca + 2.5, ca - 1.0, 5.0):
        sc += [cyl_y(wx + u, z0c - 2.6, 1.6, wy - ca - 1, wy + ca + 1, config.seg(24)),
               cyl_x(wy + u, z0c - 2.6, 1.6, wx - ca - 1, wx + ca + 1, config.seg(24))]
    val = D(val, sc)
    seams = [rod((wx + sx * ca * 0.98, wy + sy * ca * 0.98, z0c + 0.6), (wx, wy, z0c + ca - 0.2), config.r_haft(0.5), config.seg(12))
             for sx in (-1, 1) for sy in (-1, 1)]
    knob = Manifold.sphere(1.4, config.seg(16)).translate((wx, wy, z0c + ca - 0.3))
    parts += [canopy, val, knob] + seams
    cp = 12.6
    for sx in (-1, 1):
        for sy in (-1, 1):
            px, py = wx + sx * cp, wy + sy * cp
            parts.append(cyl(px, py, PH - 0.1, 1.1, z0c - PH + (ca - cp) - 0.2, config.seg(20)))
            parts.append(cyl(px, py, PH - 0.1, 1.8, 1.2, config.seg(20), r2=1.1))
    # water troughs, jars, palms
    parts.append(_trough(-9.0, 9.0, -22.0, -16.8, 4.4, rng))
    parts.append(_trough(18.6, 23.0, -9.0, 9.0, 4.0, rng))
    parts += [jar(-12.5, -20.0, PH - 0.1, 1.92, 5.44), jar(13.0, -20.5, PH - 0.1, 2.16, 6.12), jar(15.5, -18.0, PH - 0.1, 1.68, 4.76)]
    palms = [_palm(-18.5, 18.0, 44.0, 3.5, 315.0, rng, L=6.8), _palm(-16.5, -14.5, 34.0, 1.0, 200.0, rng, L=6.0),
             _palm(18.5, 18.0, 40.0, 3.0, 225.0, rng, L=7.5)]
    parts += palms
    keep = U([cyl(wx, wy, 0, 12.6, 10, sg), box(-10, 10, -23, -16, 0, 10), box(18, 24, -10, 10, 0, 10)]
             + [cyl(x, y, 0, 4.0, 10) for x, y in ((-18.5, 18.0), (-16.5, -14.5), (18.5, 18.0), (-12.5, -20.0), (13.0, -20.5), (15.5, -18.0))]
             + [cyl(wx + sx * cp, wy + sy * cp, 0, 2.6, 10) for sx in (-1, 1) for sy in (-1, 1)])
    plate = ripple_plate(hp, rng, keep, pebbles=16)
    base = U([plate] + parts) ^ box(-G + 0.05, G - 0.05, -G + 0.05, G - 0.05, 0, 200)
    return {"base": base}


DESERT_CIVIC = {
    "desert_bathhouse": ("Domed Bathhouse", (2, 2), desert_bathhouse),
    "desert_temple": ("Domed Temple", (3, 3), desert_temple),
    "desert_oasis_well": ("Oasis Well", (2, 2), desert_oasis_well),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/desert_civic.py",
#  "items": [
#   {"id": "village:desert_bathhouse", "name": "Domed Bathhouse", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/desert_bathhouse.jpg", "function": "desert_bathhouse",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}},
#   {"id": "village:desert_oasis_well", "name": "Oasis Well", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/desert_oasis_well.jpg", "function": "desert_oasis_well",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}},
#   {"id": "village:desert_temple", "name": "Domed Temple", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/desert_temple.jpg", "function": "desert_temple",
#    "tags": {
#     "environment": ["desert", "temple"],
#     "set": ["desert"]}}
#  ]}
# ///

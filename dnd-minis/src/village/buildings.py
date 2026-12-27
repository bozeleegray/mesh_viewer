"""Village buildings (#76). Each builder returns {piece_name: Manifold} in assembled position,
plus metadata. Footprints are whole 1 in (25.4 mm) grid squares; walls are inset 4 mm per side
so roof eaves stay inside the footprint."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import (CLEAR, FLOOR, G, T, D, U, _planks, _slope_xf, bevel_plate, box, clapboard_texture, cyl,
                          cyl_x, cyl_y, floor_flags, floorboards, gable_roof, lip_frame, on_face, opening_cut,
                          opening_dress, prism, rod, roof_rows, shell, stone_texture, walls)
from village.vkit_fit import make_room

INSET = 8.0


def W(n):
    return n * G - INSET


def door(u, w=15.0, h=31.0, leaf=None, kind="door"):
    return {"kind": kind, "u": u, "z0": FLOOR, "w": w, "h": h, "leaf": leaf}


def win(u, z0=14.0, w=9.0, h=11.0, kind="window", shutters=True):
    return {"kind": kind, "u": u, "z0": z0, "w": w, "h": h, "shutters": shutters}


# ------------------------------------------------------------------ cottage
def cottage(seed=1):
    rng = np.random.default_rng(seed)
    w = d = W(2)
    hw = 36.0
    faces = {"front": [door(6.0, leaf="left")], "right": [win(0)], "left": [win(0)],
             "back": [win(-10, w=8), win(10, w=8)]}
    body = walls(w, d, hw, faces, "timber", rng, plinth=6.0)
    body = body - floorboards(w, d, FLOOR)
    body = U([body] + _cottage_interior(w, d) + _cottage_flowers(w, d, rng))
    roof, _ = gable_roof(w, d, hw, rng, pitch=50, kind="thatch", gable="timber", chimney=(12.0, 7.0, 6.0))
    return {"walls": body, "roof": roof}


def _cottage_flowers(w, d, rng):
    """Flower troughs under the sills of the back and right windows, each with a row of blossom
    knobs (the cottage's bare walls were the plainest part of the set). The troughs overlap the
    wall by 0.6 mm so they fuse to it, and stay inside the 50.8 mm footprint."""
    h = w / 2
    parts = []
    for x in (-10.0, 10.0):  # back wall: troughs under the two back windows
        parts.append(box(x - 5.0, x + 5.0, h - 0.6, h + 2.0, 12.4, 14.0 - 0.2))
        parts += [cyl(x + dx, h + 1.0, 13.8, 0.9, 1.4, config.seg(12)) for dx in (-3.2, 0.0, 3.2)]
    # right wall: one trough under the side window (u = 0, centred on y = 0)
    parts.append(box(h - 0.6, h + 2.0, -5.0, 5.0, 12.4, 14.0 - 0.2))
    parts += [cyl(h + 1.0, dy, 13.8, 0.9, 1.4, config.seg(12)) for dy in (-3.2, 0.0, 3.2)]
    return parts


def _cottage_interior(w, d):
    """Fireplace on the back wall between the windows, a bed in the back-left corner with a chest at
    its foot, a table with two stools, a shelf of jars on the front wall, a water barrel by the door."""
    from village.capital_houses import bed, chest, hearth, jar, shelf, stool, table   # local: avoids an import cycle
    ix, iy = w / 2 - T, d / 2 - T
    z = FLOOR
    parts = [hearth(0.0, iy, z), bed(-ix, -ix + 8.0, 5.0, iy, z), chest(-ix + 0.6, -ix + 7.4, 1.0, 4.4, z, h=3.4)]
    parts += [table(-8.0, -9.0, z, 8.0, 5.0, 6.5), stool(-8.0, -14.0, z), stool(-8.0, -4.0, z)]
    parts.append(shelf(-ix + 1.0, -5.0, -iy, z + 16.0, side=-1))
    parts += [jar(x, -iy + 1.1, z + 17.0, r=0.9, h=2.2) for x in (-16.0, -12.6, -9.2, -6.6)]
    rb = 2.0
    keg = cyl(ix - 2.6, -iy + 2.8, z - 0.1, rb * 0.9, 2.6, config.seg(24), r2=rb)
    keg = U([keg, cyl(ix - 2.6, -iy + 2.8, z + 2.49, rb, 2.6, config.seg(24), r2=rb * 0.9)])
    keg = keg - cyl(ix - 2.6, -iy + 2.8, z + 4.5, rb * 0.9 - fdm_pick(0.6, 0.9), 1, config.seg(24))
    parts.append(keg)
    return parts


cottage.open_view = (("roof",),)


# ------------------------------------------------------------------ tavern
def _hanging_sign(x, z, rng):
    """Bracket arm off the front wall with a sign board hung perpendicular to the wall
    (stays inside the footprint: the arm reaches 7 mm out)."""
    rh = config.r_haft(0.5)
    arm = box(x - 0.6, x + 0.6, -7.2, 0.3, z - 0.6, z + 0.6)
    brace = rod((x, -0.2, z - 4.5), (x, -4.5, z - 0.3), rh)
    plate = box(x - 1.6, x + 1.6, -0.6, 0.3, z - 5.5, z + 1.2)
    hooks = [rod((x, y, z - 0.5), (x, y, z - 2.4), rh) for y in (-6.2, -2.4)]
    board = box(x - 0.6, x + 0.6, -6.9, -1.6, z - 8.6, z - 2.2)
    rim = D(box(x - 0.9, x + 0.9, -6.9, -1.6, z - 8.6, z - 2.2), [box(x - 2, x + 2, -6.3, -2.2, z - 8.0, z - 2.8)])
    mug = []
    for s in (-1, 1):  # tankard emblem in relief on both faces
        xa, xb = sorted((x + s * 0.6, x + s * 1.0))
        body = box(xa, xb, -5.2, -3.4, z - 7.2, z - 3.8)
        handle = box(xa, xb, -3.4, -2.6, z - 6.6, z - 4.4) - box(xa - 0.1, xb + 0.1, -3.2, -2.9, z - 6.0, z - 5.0)
        foam = box(xa, xb, -5.5, -3.1, z - 3.8, z - 3.2)
        mug += [body, handle, foam]
    return U([arm, brace, plate, board, rim] + hooks + mug)


def tavern(seed=2):
    rng = np.random.default_rng(seed)
    w, d = W(3), 2 * G - 15.0  # extra front inset leaves room for the hanging sign
    h1, h2 = 36.0, 30.0
    ch = 1.4
    faces1 = {"front": [door(-14.0, w=16, leaf="right"), win(24.0)], "right": [win(0)], "left": [win(0)],
              "back": [win(-15), win(15), door(4.0, w=15)]}
    ground = walls(w, d, h1, faces1, "timber", rng, plinth=8.0, chamfer=ch)
    ground = ground - floor_flags(w, d, FLOOR, rng)
    ground = ground + on_face(_hanging_sign(-27.0, 31.0, rng), "front", w, d)
    ground = U([ground] + _taproom(w, d))
    faces2 = {"front": [win(-20, z0=9), win(0, z0=9), win(20, z0=9)], "back": [win(-15, z0=9), win(15, z0=9)],
              "right": [win(0, z0=9)], "left": [win(0, z0=9)]}
    upper = walls(w, d, h2, faces2, "timber", rng)
    upper = upper - floorboards(w, d, FLOOR)
    upper = U([upper + lip_frame(w, d, 0.0, 3.0, chamfer=ch)] + _lodging(w, d)).translate((0, 0, h1))
    roof, _ = gable_roof(w, d, h1 + h2, rng, pitch=45, kind="shingle", gable="timber", chimney=(-20.0, 6.0, 6.5))
    return {"ground": ground, "upper": upper, "roof": roof}


def _taproom(w, d):
    """Taproom: a bar counter with tankards and barrels behind it, a fireplace on the back wall west
    of the back door, two tables with stools."""
    from village.capital_houses import hearth, stool, table   # local: avoids an import cycle
    ix, iy = w / 2 - T, d / 2 - T
    z = FLOOR
    parts = [box(8.0, 26.0, 3.0, 5.6, z - 0.1, z + 9.0), box(7.6, 26.4, 2.6, 6.0, z + 8.99, z + 10.0)]
    mr = fdm_pick(0.8, 0.9)
    parts += [cyl(x, 4.3, z + 9.99, mr, 1.9, 16) for x in (11.0, 17.0, 23.0)]
    for x in np.arange(12.0, 29.0, 4.4):
        if 10.0 < x < 20.0:
            continue                                         # leave the back window bay clear
        parts.append(U([cyl(x, iy - 2.2, z - 0.1, 1.8, 3.0, 24, r2=2.1), cyl(x, iy - 2.2, z + 2.89, 2.1, 3.0, 24, r2=1.8)]))
    parts.append(hearth(-24.0, iy, z))
    for tx, ty in ((-18.0, -4.0), (-2.0, -6.0)):
        parts += [table(tx, ty, z, 8.0, 5.0, 6.5), stool(tx - 2.4, ty - 4.6, z), stool(tx + 2.4, ty - 4.6, z),
                  stool(tx - 2.4, ty + 4.6, z), stool(tx + 2.4, ty + 4.6, z)]
        parts += [cyl(tx + dx, ty, z + 6.49, mr, 1.9, 16) for dx in (-1.6, 1.8)]
    return parts


def _lodging(w, d):
    """Upper floor (piece-local z, floor top at FLOOR): three beds along the back wall with a chest
    at each foot, and a washstand with a basin and jug on the east wall."""
    from village.capital_houses import bed, chest   # local: avoids an import cycle
    ix, iy = w / 2 - T, d / 2 - T
    z = FLOOR
    parts = []
    for x0 in (-ix + 1.0, -4.0, 22.0):
        parts.append(bed(x0, x0 + 8.0, iy - 14.0, iy, z))
        parts.append(chest(x0 + 1.0, x0 + 7.0, iy - 17.6, iy - 14.4, z, h=3.0))
    parts += [box(ix - 3.6, ix + 0.01, -8.0, -3.0, z - 0.1, z + 6.0),
              cyl(ix - 1.8, -6.0, z + 5.99, 1.2, 0.8, 24) - cyl(ix - 1.8, -6.0, z + 6.4, fdm_pick(0.55, 0.01), 1, 24),
              cyl(ix - 1.7, -4.0, z + 5.99, 0.6, 1.8, 16), cyl(ix - 1.7, -4.0, z + 7.0, 0.75, 0.9, 16)]
    return parts


tavern.open_view = (("roof",), ("upper", "roof"))


# ------------------------------------------------------------------ general store
def store(seed=3):
    rng = np.random.default_rng(seed)
    w, d = W(2), 2 * G - 14.0  # extra front inset leaves room for the awning
    hw = 46.0
    faces = {"front": [door(-9.0, w=15), win(10.0, z0=12, w=13, h=13, shutters=False)],
             "right": [win(0, z0=14), win(0, z0=34, w=8, h=8)], "left": [win(0, z0=14)],
             "back": [win(0, z0=14), win(0, z0=34, w=8, h=8)]}
    body = walls(w, d, hw, faces, "plank", rng, plinth=4.0)
    body = body - floorboards(w, d, FLOOR)
    # awning: wedge on the front wall, underside at 45 degrees, plank grooves on top
    prof = [(0.3, 45.4), (-6.0, 41.0), (-6.0, 39.8), (0.3, 33.5)]  # (y, z) face-local; 45-degree underside
    aw = prism(prof, -19.5, 19.5)
    grooves = [box(x - 0.17, x + 0.17, -7, 0.2, 40.6, 46) for x in np.arange(-19.5 + 2.6, 19.5, 2.6)]
    top_cut = prism([(0.4, 45.6), (-6.2, 40.9), (-6.2, 46.5), (0.4, 46.5)], -20, 20)
    aw = D(aw, [U(grooves) - top_cut.translate((0, 0, -0.3))])
    brackets = [prism([(0.3, 34.0), (0.3, 37.0), (-3.4, 37.0)], x - 0.6, x + 0.6) for x in (-18.0, 0.0, 18.0)]
    body = body + on_face(U([aw] + brackets), "front", w, d)
    body = U([body] + _store_interior(w, d))
    # gable front faces -Y: build with the ridge along X (w' = d), then rotate 90 degrees
    sign = []
    roof, info = gable_roof(d, w, hw, rng, pitch=45, kind="shingle", gable="plank")
    roof = roof.rotate((0, 0, 90))
    zc = hw + 7.5
    yg = -d / 2  # front gable face
    board = box(-10, 10, yg - 0.9, yg + 0.1, zc - 3, zc + 3)
    rb = fdm_pick(0.7, 1.1)  # sign rim width
    rim = box(-10, 10, yg - 1.3, yg - 0.8, zc - 3, zc + 3) - box(-10 + rb, 10 - rb, yg - 2, yg, zc - 3 + rb, zc + 3 - rb)
    sack = cyl_y(0, zc - 0.4, 1.6, yg - 1.4, yg - 0.8) + cyl_y(0, zc + 1.4, 0.7, yg - 1.4, yg - 0.8)
    coins = [cyl_y(x, zc - 0.8, 1.0, yg - 1.3, yg - 0.8) for x in (-5.5, 5.5)]
    roof = roof + U([board, rim, sack] + coins)
    return {"walls": body, "roof": roof}


def _store_interior(w, d):
    """Shop fittings: a counter with a balance scale and a ledger, two banks of shelves of goods on
    the back wall either side of the window, barrels under the shop window, sacks by the west wall."""
    from village.capital_houses import jar, shelf   # local: avoids an import cycle
    ix, iy = w / 2 - T, d / 2 - T
    z = FLOOR
    parts = [box(-6.0, 12.0, 1.4, 4.0, z - 0.1, z + 9.0), box(-6.4, 12.4, 1.0, 4.4, z + 8.99, z + 10.0)]   # counter
    zc = z + 10.0
    sp = fdm_pick(0.5, 0.65)
    parts += [cyl(8.0, 2.7, zc - 0.01, 1.0, fdm_pick(0.4, 0.8), 20), cyl(8.0, 2.7, zc + 0.3, sp, 3.6, 12),
              box(5.6, 10.4, 2.3 - fdm_pick(0, 0.15), 3.1 + fdm_pick(0, 0.15), zc + 3.8, zc + 3.8 + fdm_pick(0.6, 1.0)),
              cyl(6.0, 2.7, zc - 0.01, 1.1, fdm_pick(0.6, 0.9), 20), cyl(10.0, 2.7, zc - 0.01, 1.1, fdm_pick(0.6, 0.9), 20),
              box(-3.0, 0.4, 1.6, 3.8, zc - 0.01, zc + 0.7)]                                        # scale, ledger
    rng = np.random.default_rng(31)
    for x0, x1 in ((-ix, -6.0), (6.0, ix)):
        for k, zs in enumerate((z + 11.0, z + 18.0, z + 25.0)):
            parts.append(shelf(x0, x1, iy, zs))
            for x in np.arange(x0 + 1.4, x1 - 1.0, 2.6):
                if (k + int(x)) % 3 == 0:
                    parts.append(box(x - 1.0, x + 1.0, iy - 1.8, iy - 0.4, zs + 0.99, zs + 2.6))          # boxed goods
                elif (k + int(x)) % 3 == 1:
                    parts.append(jar(x, iy - 1.1, zs + 1.0, r=0.8, h=2.0))
                else:
                    parts.append(cyl_x(iy - 1.1, zs + 1.75, 0.9, x - 1.1, x + 1.1, 16))                    # bolt of cloth (let in)
    for x, y in ((14.0, -iy + 3.0), (9.6, -iy + 3.4)):
        b = cyl(x, y, z - 0.1, 1.8, 3.0, 24, r2=2.1)
        parts.append(U([b, cyl(x, y, z + 2.89, 2.1, 3.0, 24, r2=1.8)]))
    for x, y, r in ((-ix + 2.4, -3.0, 2.0), (-ix + 2.4, 1.4, 1.9), (-ix + 2.2, -0.8, 1.7)):
        zz = z - 0.1 if r > 1.8 else z + 1.6
        parts.append(Manifold.sphere(1.0, 20).scale((r * 0.85, r, r * 0.7)).translate((x, y, zz + r * 0.62)))
    return parts


store.open_view = (("roof",),)


# ------------------------------------------------------------------ blacksmith forge
def barrel(x, y, z, r=4.2, h=11.0, seg=None):
    seg = seg or config.seg(64)
    prof = [(0, 0), (r * 0.86, 0), (r, h * 0.5), (r * 0.86, h), (0, h)]
    from manifold3d import CrossSection
    b = Manifold.revolve(CrossSection([[(float(a), float(c)) for a, c in [(0, 0), (r * 0.86, 0), (r * 0.95, h * 0.25),
                                                                            (r, h * 0.5), (r * 0.95, h * 0.75),
                                                                            (r * 0.86, h), (0, h)]]]), seg)
    # V-grooves between staves (a diamond prism centred on the surface: no thin fins)
    staves = [box(-0.22, 0.22, -0.22, 0.22, 0.4, h - 0.4).rotate((0, 0, 45)).translate((0, r * 0.98, 0)).rotate((0, 0, a))
              for a in np.arange(0, 360, 360 / fdm_pick(16, 10))]
    b = D(b, staves)
    hoops = []
    for zz in (h * 0.14, h * 0.86, h * 0.38, h * 0.62):
        rr = r * (0.9 if zz in (h * 0.14, h * 0.86) else 0.99)
        hh = fdm_min(0.8, 1.2)  # hoop height
        hoops.append(cyl(0, 0, zz - hh / 2, rr + 0.3, hh, seg))
    ri = fdm_pick(r * 0.7, r * 0.86 - 1.2)  # head recess radius inside the chime (rim >= 1.2 mm in FDM)
    slats = [] if config.FDM else [box(-r, r, yy - 0.15, yy + 0.15, h - 0.6, h + 1) for yy in (-1.3, 0, 1.3)]
    lid = D(cyl(0, 0, h - 1.0, ri, 0.6, seg), slats)
    bung = cyl(ri * 0.5, 0, h - 0.6, fdm_min(0.55, 0.7), 0.5, 16)
    return (D(U([b] + hoops), [cyl(0, 0, h - 0.5, ri, 1.0, seg)]) + lid + bung).translate((x, y, z))


def anvil(x, y, z):
    body = box(-2.4, 2.4, -1.2, 1.2, 1.5, 3.4)
    waist = Manifold.batch_hull([box(-1.3, 1.3, -0.9, 0.9, 1.0, 1.1), box(-2.0, 2.0, -1.1, 1.1, 1.5, 1.6)])
    foot = Manifold.batch_hull([box(-2.2, 2.2, -1.5, 1.5, 0, 0.5), box(-1.3, 1.3, -0.9, 0.9, 1.0, 1.05)])
    horn = Manifold.batch_hull([box(2.3, 2.4, -1.0, 1.0, 2.2, 3.4), Manifold.sphere(0.35, 16).translate((5.0, 0, 3.1))])
    face = box(-2.4, 2.4, -1.2, 1.2, 3.3, 3.5)
    hardy = box(-1.9, -1.3, -0.3, 0.3, 3.0, 3.6)
    hammer = rod((-0.6, -0.4, 3.5), (1.8, -0.8, 3.6), config.r_haft(0.45)) + box(-1.7, -0.3, -1.0, 0.2, 3.5, 4.3)
    return D(U([body, waist, foot, horn, face, hammer]), [hardy]).translate((x, y, z))


@make_room(("roof", "forge"))
def forge(seed=4):
    rng = np.random.default_rng(seed)
    w = d = W(2)
    x0, x1, y0, y1 = -w / 2, w / 2, -d / 2, d / 2
    zf = 33.0  # front beam top at its front face
    slope = lambda y: zf + (y - y0)  # 45-degree roof underside
    flags = floor_flags(w + 2 * T, d + 2 * T, FLOOR, rng, size=4.0)  # always drawn: keeps the rng sequence
    floor = box(x0, x1, y0, y1, 0, FLOOR)
    if not config.FDM:  # FDM: the 0.4 mm joints are below one extrusion line
        floor = floor - flags
    parts = [floor]
    # back wall (stone), sloped top
    zb = slope(y1 - T)  # flat top; the roof rests on the inner edge of the back wall
    bw = box(x0, x1, y1 - T, y1, 0, zb)
    # quoins are clipped at the wall ends: this wall has no return wall for them to wrap around
    bw = bw + (stone_texture(w, 0, zb, rng).rotate((0, 0, 180)).translate((0, y1, 0)) ^ box(x0, x1, y1 - T, y1 + 2, -1, zb + 1))
    # posts, front beam, knee braces
    p = 3.0
    posts = [box(x - p / 2, x + p / 2, y0, y0 + p, 0, zf) for x in (x0 + p / 2, x1 - p / 2)]
    posts += [box(x - p / 2, x + p / 2, y1 - T - p, y1 - T, 0, zb) for x in (x0 + p / 2, x1 - p / 2)]
    beam = box(x0, x1, y0, y0 + p, zf - 3.2, zf)  # the roof rests on its front top edge
    braces = []
    for s in (-1, 1):  # knee braces from the front posts up to the beam, 45 degrees, 1.6 mm square
        xa, za = s * (w / 2 - p), zf - 10.0
        L = 7.0 * math.sqrt(2)
        br = box(0, L, y0 + 0.4, y0 + p - 0.4, -0.8, 0.8).rotate((0, -45, 0))
        if s > 0:
            br = br.mirror((1, 0, 0))
        braces.append(br.translate((xa, 0, za)))
    grain = [box(x0, x1, y0 - 0.1, y0 + 0.15, z, z + 0.25) for z in (zf - 2.2, zf - 1.0)]
    frame = D(U([bw] + posts + [beam] + braces), grain if not config.FDM else [])     # FDM: no 0.25 mm grain grooves
    # clip everything above the roof plane
    big = 300
    parts.append(frame)
    # hearth with fire pit, coals, hood and chimney (rises through a hole in the roof)
    hx0, hx1, hy0 = 5.0, 19.0, 8.0
    hearth = box(hx0, hx1, hy0, y1 - T, 0, 10) - box(hx0 + 2, hx1 - 2, hy0 + 2, y1 - T - 1, 8.5, 11)
    hearth = hearth + stone_texture(hx1 - hx0, 0, 10, rng, quoins=False).translate(((hx0 + hx1) / 2, hy0, 0))
    coals = [Manifold.sphere(rng.uniform(0.5, 0.9), 12).translate((rng.uniform(hx0 + 2.6, hx1 - 2.6), rng.uniform(hy0 + 2.6, y1 - T - 1.6), 8.6))
             for _ in range(18)]
    hood = Manifold.batch_hull([box(hx0, hx1, hy0, y1 - T, 20, 20.0 + fdm_pick(0.1, 1.0)), box(hx0 + 3, hx1 - 3, hy0 + 4, y1 - T, 27, 27.1)])  # FDM: 1 mm rim
    hood_posts = [box(x - 0.8, x + 0.8, hy0, hy0 + 1.6, 10, 20.05) for x in (hx0 + 0.8, hx1 - 0.8)]
    cx0, cx1, cy0 = hx0 + 3, hx1 - 3, hy0 + 4
    ztop = slope(y1) + 12
    chim = box(cx0, cx1, cy0, y1, 27, ztop) - box(cx0 + 1.6, cx1 - 1.6, cy0 + 1.6, y1 - 1.6, ztop - 4, ztop + 1)
    chim = chim + stone_texture(cx1 - cx0, 27, ztop, rng, quoins=False).translate(((cx0 + cx1) / 2, cy0, 0))
    parts += [hearth, hood] + coals + hood_posts + [chim]
    # anvil on a stump, quench barrel, tool rack
    stump = D(cyl(-6, -2, FLOOR, 3.2, 6.5), [cyl(-6, -2, FLOOR + 6.3, r, 0.3) - cyl(-6, -2, FLOOR + 6.2, r - 0.25, 0.5)
                                              for r in ((1.0, 1.9, 2.8) if not config.FDM else ())])   # FDM: no growth-ring grooves
    parts += [stump, anvil(-6, -2, FLOOR + 6.5), barrel(-15.0, 12.0, FLOOR, r=4.0, h=10.0)]
    rh = config.r_haft(0.45)
    rack = box(-12, 0, y1 - T - 0.8, y1 - T, 22, 23.2)
    tools = [rod((x, y1 - T - 0.6, 22), (x, y1 - T - 0.6, 14), rh) for x in (-10, -7, -4, -1)]
    parts += [rack] + tools
    parts += _smithy_kit(hx0, hy0, y1 - T, x0, y0)
    building = U(parts)
    # lean-to roof: 2.4 mm slab on the 45-degree plane, eaves overhang, shingles, rail behind the front beam
    tv = T / math.cos(math.radians(45))
    ye0, ye1 = y0 - 2.6, y1 + 1.0
    xe = w / 2 + 2.0
    sf = 0.9
    k = T * math.sqrt(0.5)  # the upper end face is perpendicular to the slope
    slab = prism([(ye0, slope(ye0) + sf), (ye0 + sf, slope(ye0) + sf), (ye1, slope(ye1)), (ye1 - k, slope(ye1) + k),
                  (ye0, slope(ye0) + tv)], -xe, xe)
    Dir = np.array([0, math.cos(math.radians(45)), math.sin(math.radians(45))])
    N = np.array([0, -math.sin(math.radians(45)), math.cos(math.radians(45))])
    X = np.cross(Dir, N)
    rows = roof_rows(2 * xe, (ye1 - ye0) / math.cos(math.radians(45)) - T, "shingle", rng)
    rows = _slope_xf(rows, np.array([0, ye0, slope(ye0) + tv]), X, Dir, N)
    rail = box(x0 + p + 0.5, x1 - p - 0.5, y0 + p + CLEAR, y0 + p + CLEAR + 1.6, zf - 3, slope(y0 + p + 2.5) + 1)
    rail = rail ^ prism([(y0 - 10, -10), (y1 + 10, -10), (y1 + 10, slope(y1 + 10) + tv), (y0 - 10, slope(y0 - 10) + tv)], -big, big)
    roof = U([slab, rows, rail]) - box(cx0 - CLEAR, cx1 + CLEAR, cy0 - CLEAR, y1 + 5, 0, 200)
    return {"forge": building, "roof": roof}


def _smithy_kit(hx0, hy0, yb, x0, y0):
    """Bellows beside the hearth (nozzle into its side), a grindstone on a frame with a crank and a
    trough, a coal bin, and horseshoes hung on nails on the back wall."""
    parts = []
    bt = fdm_pick(0.8, 1.1)
    # bellows: a lower board on two legs, a leather body tapering to the nozzle, an upper board with a handle
    bx0, bx1, by0, by1 = hx0 - 4.6, hx0 - 0.4, hy0 + 2.0, hy0 + 9.0
    parts.append(box(bx0, bx1, by0, by1, FLOOR + 3.0, FLOOR + 3.0 + bt))
    parts += [box(x - 0.6, x + 0.6, by0 + 0.6, by0 + 1.8, FLOOR - 0.1, FLOOR + 3.01) for x in (bx0 + 0.9, bx1 - 0.9)]
    parts.append(Manifold.batch_hull([box(bx0 + 0.3, bx1 - 0.3, by0 + 1.0, by1, FLOOR + 3.0 + bt - 0.01, FLOOR + 3.0 + bt),
                                      box(bx0 + 0.3, bx1 - 0.3, by0 + 1.0, by1, FLOOR + 5.6, FLOOR + 5.61),
                                      box(bx0 + 1.4, bx1 - 1.4, by0 - 0.01, by0, FLOOR + 3.6, FLOOR + 4.8)]))
    parts.append(Manifold.batch_hull([box(bx0, bx1, by0 + 1.0, by1, FLOOR + 5.6, FLOOR + 5.6 + bt),
                                      box(bx0 + 1.0, bx1 - 1.0, by1 - 0.01, by1 + 2.0, FLOOR + 6.0, FLOOR + 6.0 + bt)]))   # board and handle
    parts.append(rod(((bx0 + bx1) / 2, by0, FLOOR + 4.2), (hx0 + 0.4, by0 - 0.4, FLOOR + 4.2), config.r_haft(0.55)))  # nozzle
    # grindstone: wheel on an axle between two uprights over a trough, crank on one end
    gx, gy = x0 + 7.0, y0 + 9.0
    zc = FLOOR + 6.0
    ft = fdm_pick(1.0, 1.2)
    parts.append(cyl_x(gy, zc, 3.4, gx - 0.7, gx + 0.7, 32))
    parts.append(cyl_x(gy, zc, 0.6, gx - 3.0, gx + 3.6, 16))
    parts += [box(x - ft / 2, x + ft / 2, gy - 0.8, gy + 0.8, FLOOR - 0.1, zc + 0.4) for x in (gx - 2.4, gx + 2.4)]
    trough = box(gx - 2.0, gx + 2.0, gy - 2.6, gy + 2.6, FLOOR - 0.1, FLOOR + 2.0)
    tw = fdm_pick(0.8, 1.3)
    trough = D(trough, [box(gx - 2.0 + tw, gx + 2.0 - tw, gy - 2.6 + tw, gy + 2.6 - tw, FLOOR + 1.2, FLOOR + 3)])
    ca = fdm_pick(0.5, 0.7)
    parts += [trough, box(gx + 3.4, gx + 3.4 + ft, gy - ca, gy + ca, zc - 3.0, zc + 0.5),
              cyl_x(gy, zc - 3.0, fdm_pick(0.5, 0.7), gx + 3.4 + ft - 0.01, gx + 5.0, 12)]          # crank
    # coal bin by the front-right post
    cx, cy = 13.0, y0 + 6.0
    wt = fdm_pick(0.8, 1.2)
    bin_ = box(cx - 3.0, cx + 3.0, cy - 2.2, cy + 2.2, FLOOR - 0.1, FLOOR + 3.4) - box(cx - 3.0 + wt, cx + 3.0 - wt, cy - 2.2 + wt, cy + 2.2 - wt, FLOOR + 1.0, FLOOR + 4)
    parts.append(bin_)
    parts.append(Manifold.sphere(1.0, 16).scale((2.2, 1.4, 1.0)).translate((cx, cy, FLOOR + 1.8)))          # coal heap on the bin floor
    # horseshoes on nails, back wall left of the tool rack
    rt = config.r_haft(0.5)
    for x, z in (((-18.0, 20.0), (-15.0, 18.6), (-18.0, 15.0)) if not config.FDM else ()):          # FDM: no horseshoes
        shoe = Manifold.revolve(CrossSection.circle(rt, 10).translate((1.1, 0)), 20, 240).rotate((0, 0, -30)).rotate((90, 0, 0))
        parts.append(shoe.translate((x, yb - rt + 0.15, z)))
        parts.append(box(x - 0.3, x + 0.3, yb - 1.0, yb + 0.1, z + 0.8, z + 1.4))                  # nail
    return parts


# ------------------------------------------------------------------ temple
def cupola(cx, cy, z0, rng):
    s = 4.5
    plinth = box(cx - s, cx + s, cy - s, cy + s, z0 - 5, z0 + 1.2)
    posts = [box(cx + a * (s - 1.6) - 0.8, cx + a * (s - 1.6) + 0.8, cy + b * (s - 1.6) - 0.8, cy + b * (s - 1.6) + 0.8,
                 z0 + 1.2, z0 + 9.5) for a in (-1, 1) for b in (-1, 1)]
    cap = box(cx - s, cx + s, cy - s, cy + s, z0 + 9.5, z0 + 10.5)
    pyr = Manifold.batch_hull([box(cx - s - 0.6, cx + s + 0.6, cy - s - 0.6, cy + s + 0.6, z0 + 10.5, z0 + 10.6),
                               Manifold.sphere(0.4, 12).translate((cx, cy, z0 + 10.5 + s + 0.6))])
    finial = Manifold.sphere(0.9, 16).translate((cx, cy, z0 + 10.5 + s + 1.4))
    from manifold3d import CrossSection
    bell = Manifold.revolve(CrossSection([[(0, 0), (2.3, 0), (2.1, 0.5), (1.5, 1.4), (1.3, 3.2), (0.9, 3.8), (0, 3.9)]]),
                            config.seg(48)).translate((cx, cy, z0 + 4.6))
    hanger = cyl(cx, cy, z0 + 8.3, config.r_haft(0.5), 1.3, 16)
    yoke = box(cx - s + 1, cx + s - 1, cy - 0.6, cy + 0.6, z0 + 8.4, z0 + 9.5)
    return U([plinth, cap, pyr, finial, bell, hanger, yoke] + posts)


def temple(seed=5):
    rng = np.random.default_rng(seed)
    w, d = W(2), W(3)
    hw = 42.0
    lw = dict(kind="arch", z0=16.0, w=6.0, h=15.0)
    faces = {"front": [{"kind": "arch_door", "u": 0.0, "z0": FLOOR, "w": 16.0, "h": 36.0, "leaf": "both"}],
             "right": [dict(lw, u=u) for u in (-20, 0, 20)], "left": [dict(lw, u=u) for u in (-20, 0, 20)],
             "back": [dict(lw, u=0.0, z0=18.0, w=7.0)]}
    body = walls(w, d, hw, faces, "stone", rng)
    body = body - floor_flags(w, d, FLOOR, rng)
    altar = box(-6, 6, d / 2 - T - 7, d / 2 - T - 1, FLOOR, FLOOR + 8) + box(-7, 7, d / 2 - T - 7.6, d / 2 - T - 0.4, FLOOR + 8, FLOOR + 9)
    body = U([body + altar] + _nave(w, d))
    rw = {"kind": "round", "u": 0.0, "z0": hw + 4.0, "w": 9.0, "h": 9.0}
    roof, info = gable_roof(d, w, hw, rng, pitch=50, kind="slate", gable="stone", gable_ops=[rw])
    roof = roof.rotate((0, 0, 90))
    roof = roof + cupola(0.0, -8.0, info["ridge_top"], rng)
    return {"walls": body, "roof": roof}


def _pew(x0, x1, y, z, h=4.0, d=2.4):
    """Pew facing +y: a seat on two slab ends and a back board on the -y side."""
    st = fdm_pick(0.9, 1.2)
    bt = fdm_pick(0.8, 1.2)
    seat = box(x0, x1, y - d / 2, y + d / 2, z + h - st, z + h)
    ends = [box(x, x + fdm_pick(1.0, 1.2), y - d / 2, y + d / 2 - 0.2, z - 0.1, z + h - st + 0.01) for x in (x0 + 0.4, x1 - 1.6)]
    back = box(x0, x1, y - d / 2, y - d / 2 + bt, z + h - 0.01, z + h + 3.6)
    return U([seat, back] + ends)


def _nave(w, d):
    """Two banks of five pews with a centre aisle, altar cloth with candlesticks and a book, two
    floor candle stands, a lectern and an offering box by the door."""
    ix, iy = w / 2 - T, d / 2 - T
    z = FLOOR
    parts = []
    for y in (-20.0, -13.0, -6.0, 1.0, 8.0):
        parts += [_pew(-ix + 0.8, -4.0, y, z), _pew(4.0, ix - 0.8, y, z)]
    ya, yb = iy - 7.6, iy - 0.4                                   # altar top (z + 9) footprint
    ct = fdm_pick(0.4, 0.8)
    parts += [box(-5.0, 5.0, ya + 0.3, yb - 0.3, z + 8.99, z + 9.0 + ct),
              box(-3.0, 3.0, ya - ct, ya + 0.31, z + 5.0, z + 9.0 + ct)]                        # cloth and its fall
    cr = fdm_pick(0.45, 0.6)
    for x in (-4.0, 4.0):
        parts += [cyl(x, yb - 2.0, z + 9.0 + ct - 0.01, 0.9, 0.5, 16), cyl(x, yb - 2.0, z + 9.4 + ct, cr, 2.4, 12),
                  cyl(x, yb - 2.0, z + 11.7 + ct, 0.7, 0.4, 16), cyl(x, yb - 2.0, z + 12.0 + ct, cr, 1.6, 12)]
    parts.append(box(-1.6, 1.6, ya + 1.0, ya + 3.2, z + 9.0 + ct - 0.01, z + 9.7 + ct))           # open book
    sr = fdm_pick(0.5, 0.7)
    for x in (-9.0, 9.0):
        y = iy - 4.0
        parts += [cyl(x, y, z - 0.1, 1.5, 0.6, 24), cyl(x, y, z + 0.5, 1.0, 0.6, 24), cyl(x, y, z + 1.09, sr, 10.0, 12),
                  cyl(x, y, z + 10.5, 1.3, 0.6, 24), cyl(x, y, z + 11.09, fdm_pick(0.5, 0.7), 2.2, 12)]
    pw = fdm_pick(1.0, 1.2)
    lt = fdm_pick(0.6, 1.0)
    lx, ly = 8.5, iy - 13.0
    parts += [box(lx - 1.5, lx + 1.5, ly - 1.0, ly + 1.0, z - 0.1, z + 0.6), box(lx - pw / 2, lx + pw / 2, ly - pw / 2, ly + pw / 2, z + 0.59, z + 8.1),
              prism([(ly - 1.4, z + 8.0), (ly + 1.4, z + 8.0), (ly + 1.4, z + 9.6 + lt), (ly - 1.4, z + 8.0 + lt)], lx - 1.8, lx + 1.8)]
    ob = box(12.0, 15.0, -iy + 1.0, -iy + 3.2, z - 0.1, z + 3.0)
    ob = D(ob, [box(13.0, 14.0, -iy + 1.8, -iy + 2.4, z + 2.6, z + 3.5)])                       # coin slot
    parts.append(ob)
    return parts


temple.open_view = (("roof",),)


# ------------------------------------------------------------------ watchtower
def watchtower(seed=6):
    rng = np.random.default_rng(seed)
    w = d = 40.0
    hw = 58.0
    ch = 1.4
    sl = lambda u, z0: {"kind": "slit", "u": u, "z0": z0, "w": 2.0, "h": 9.0}
    faces = {"front": [door(0.0, w=15), sl(0, 42)], "right": [sl(0, 20), sl(-6, 44)], "left": [sl(0, 24), sl(6, 44)],
             "back": [sl(-8, 30), sl(8, 46)]}
    body = walls(w, d, hw, faces, "stone", rng, chamfer=ch)
    body = body - floorboards(w, d, FLOOR)
    # ladder on the inner back wall
    yi = d / 2 - T
    rails = [box(x - 0.6, x + 0.6, yi - 1.4, yi + 0.1, FLOOR, hw - 3.1) for x in (-4, 4)]           # up to the lip of the platform
    rungs = [rod((-4, yi - 0.8, z), (4, yi - 0.8, z), config.r_haft(0.5)) for z in np.arange(FLOOR + 4, hw - 3.8, 4.5)]
    body = body + U(rails + rungs)
    body = U([body] + _tower_floor(w, d))
    # the corbels of the platform reach 2 mm down, 0.2 mm off the wall: stones stand no more than 0.1 mm proud there (#1649)
    body = body ^ (box(-w, w, -d, d, -1, hw - 2.05) + box(-w / 2 - 0.1, w / 2 + 0.1, -d / 2 - 0.1, d / 2 + 0.1, hw - 2.1, hw + 1))
    # platform
    P = 22.0
    plate = box(-P, P, -P, P, 0, 2.4)
    cb = fdm_pick(1.0, 1.4)  # corbel band: wall at its foot = cb - 0.2
    corb = Manifold.batch_hull([box(-w / 2 - cb, w / 2 + cb, -d / 2 - cb, d / 2 + cb, -2.0, -1.99),
                                box(-P, P, -P, P, 0, 0.01)]) - box(-w / 2 - 0.2, w / 2 + 0.2, -d / 2 - 0.2, d / 2 + 0.2, -3, 1)
    corb = D(corb, [box(x - 0.25, x + 0.25, -P - 1, P + 1, -2.1, -0.4) for x in np.arange(-P + 2, P, 4.0)] +
             [box(-P - 1, P + 1, y - 0.25, y + 0.25, -2.1, -0.4) for y in np.arange(-P + 2, P, 4.0)])
    par = box(-P, P, -P, P, 2.4, 14.4) - box(-P + T, P - T, -P + T, P - T, 2.0, 15)
    crenels = []
    for x in np.arange(-P + 8, P - 4, 8.0):
        crenels += [box(x - 2, x + 2, -P - 1, P + 1, 9.4, 15), box(-P - 1, P + 1, x - 2, x + 2, 9.4, 15)]
    par = D(par, crenels)
    # stone courses break at the crenel sills (z = 9.4), so no sliver of a course is left under a crenel
    par = par + U([(stone_texture(2 * P, 2.4, 9.4, rng, quoins=False, proud=(0.1, 0.3)) +
                    stone_texture(2 * P, 9.4, 14.4, rng, quoins=False, proud=(0.1, 0.3))).rotate((0, 0, a)).translate(
        (P * math.sin(math.radians(-a)) * 0 + (P if a == 90 else -P if a == -90 else 0), (-P if a == 0 else P if a == 180 else 0), 0))
        for a in (0, 90, 180, -90)])
    par = D(par, crenels)
    planks = U([box(-P + T, P - T, y - 0.15, y + 0.15, 2.1, 2.6) for y in np.arange(-P + T + 3, P - T, 3.0)])
    trap = box(-12, -5, 5, 12, 2.4, 2.75) + box(-11.2, -10.2, 6, 11, 2.75, 3.0)
    lip = lip_frame(w, d, 0.0, 3.0, chamfer=ch)
    platform = U([D(U([plate, corb, par, trap, lip]), [planks])] + _platform_kit(P)).translate((0, 0, hw))
    return {"tower": body, "platform": platform}


def _tower_floor(w, d):
    """Guard's table and stool by the door and a weapon chest on the tower floor."""
    from village.capital_houses import chest, stool, table   # local: avoids an import cycle
    ix, iy = w / 2 - T, d / 2 - T
    z = FLOOR
    out = [table(-11.0, -8.0, z, 7.0, 4.6, 6.5)]
    if not config.FDM:                     # FDM: table only (the tower was already near the thin limit)
        out += [stool(-11.0, -3.6, z), chest(9.0, 16.0, iy - 9.0, iy - 5.6, z, h=3.6)]
    return out


def _platform_kit(P):
    """Platform-local (deck top at z = 2.4): a brazier with coals, a spear rack against the back
    parapet, a barrel of arrows and a bench, clear of the trap."""
    z = 2.4
    yi = P - T
    parts = []
    lr = config.r_haft(0.55)
    bx, by = 9.0, -9.0
    for a in (0.0, 120.0, 240.0):                                          # brazier legs, bowl, coals
        c, s_ = math.cos(math.radians(a)), math.sin(math.radians(a))
        parts.append(rod((bx + 3.0 * c, by + 3.0 * s_, z - 0.1), (bx + 1.8 * c, by + 1.8 * s_, z + 5.0), lr))
    bowl = cyl(bx, by, z + 4.8, 1.6, 2.0, 24, r2=2.6)
    if not config.FDM:                     # FDM: solid bowl under the coals
        bowl = bowl - cyl(bx, by, z + 5.8, 1.6, 2, 24, r2=2.0)
    parts.append(bowl)
    cs = fdm_pick(0.8, 1.0)
    parts += [Manifold.sphere(cs, 12).scale((1.1, 1.0, 0.75)).translate((bx + dx, by + dy, z + fdm_pick(6.0, 6.6))) for dx, dy in ((-0.8, 0), (0.8, 0.2), (0, 0.9), (0, -0.8))]
    # spear rack against the back parapet: two rails, four spears leaning in it
    rt = fdm_pick(0.9, 1.2)
    parts += [box(2.0, 14.0, yi - 1.6, yi + 0.01, z + zz, z + zz + rt) for zz in (2.0, 8.0)]
    parts += [box(x - 0.6, x + 0.6, yi - 1.6, yi + 0.01, z - 0.1, z + 8.0 + rt) for x in (2.6, 13.4)]
    sr = config.r_haft(0.45)
    for x in (4.6, 7.0, 9.4, 11.8):
        parts.append(rod((x, yi - 2.6, z - 0.1), (x, yi - 0.6, z + 13.0), sr))
        if not config.FDM:                 # spear heads (resin only: the points are below the FDM line)
            parts.append(Manifold.batch_hull([box(x - 0.15, x + 0.15, yi - 0.95, yi - 0.25, z + 12.9, z + 13.0),
                                              box(x - 0.05, x + 0.05, yi - 0.45, yi - 0.35, z + 15.2, z + 15.21)]))
    # barrel of arrows
    ax, ay = -10.0, -11.0
    keg = cyl(ax, ay, z - 0.1, 1.8, 4.6, 24)
    parts.append(keg if config.FDM else keg - cyl(ax, ay, z + 3.6, 1.3, 2, 24))      # FDM: solid, arrows in its top
    parts += [rod((ax + dx * 0.4, ay + dy * 0.4, z + 3.4), (ax + dx, ay + dy, z + 8.0), config.r_haft(0.4)) for dx, dy in ((0.6, 0), (-0.5, 0.5), (0, -0.7))]
    # bench along the west parapet
    st = fdm_pick(0.9, 1.2)
    parts += [box(-yi, -yi + 2.4, -6.0, 3.0, z + 3.4 - st, z + 3.4)] + \
             [box(-yi, -yi + 2.1, y, y + fdm_pick(1.0, 1.2), z - 0.1, z + 3.4 - st + 0.01) for y in (-5.4, 1.4)]
    return parts


watchtower.open_view = (("platform",),)


# ------------------------------------------------------------------ well (one piece)
def well(seed=7):
    rng = np.random.default_rng(seed)
    s = G - 1.8
    base = bevel_plate(-s / 2, s / 2, -s / 2, s / 2, 1.6)
    base = D(base, [box(-s, s, y - 0.18, y + 0.18, 1.3, 2) for y in np.arange(-s / 2 + 3, s / 2, 3.2)])
    ro, ri, z0, z1 = 8.0, 5.8, 1.6, 10.6
    ring = cyl(0, 0, z0, ro, z1 - z0) - cyl(0, 0, z0 - 1, ri, z1 - z0 + 2)
    cuts = []
    for k, zc in enumerate(np.arange(z0 + 3.0, z1, 3.0)):
        cuts.append(cyl(0, 0, zc - 0.18, ro + 1, 0.36) - cyl(0, 0, zc - 1, ro - 0.35, 2))
    for k in range(3):
        za, zb = z0 + 3.0 * k, z0 + 3.0 * (k + 1)
        for a in np.arange(0, 360, 360 / 9) + k * 20:
            cuts.append(box(-0.17, 0.17, ro - 0.35, ro + 1, za, zb).rotate((0, 0, a)))
    ring = D(ring, cuts)
    rim = cyl(0, 0, z1, ro + 0.4, 1.0) - cyl(0, 0, z1 - 1, ri - 0.2, 3)
    water = cyl(0, 0, z0, ri + 0.1, 4.4) + U([cyl(0, 0, z0 + 4.4, r + 0.4, 0.25) - cyl(0, 0, z0 + 4, r - 0.4, 1) for r in (1.8, 3.8)]) if not config.FDM else \
        cyl(0, 0, z0, ri + 0.1, 4.4) + U([cyl(0, 0, z0 + 4.4, r + 0.6, 0.25) - cyl(0, 0, z0 + 4, r - 0.6, 1) for r in (1.8, 3.8)])
    zt = 34.0
    posts = [box(x - 0.8, x + 0.8, -0.8, 0.8, z1, zt) for x in (-7.2, 7.2)]
    axle = cyl_x(0, 21.0, 0.8, -8.6, 8.6) + D(cyl_x(0, 21.0, 1.7, -3, 3), [cyl_x(0, 21.0, 2, x - 0.15, x + 0.15) - cyl_x(0, 21, 1.5, -4, 4)
                                                                         for x in np.arange(-2.5, 3, fdm_pick(0.8, 1.4))])
    rh = config.r_haft(0.45)
    crank = rod((8.6, 0, 21.0), (8.6, 0, 17.6), rh) + rod((8.6, 0, 17.6), (10.6, 0, 17.6), rh)
    bucket = cyl(0, -6.9, z1 + 1.0, 1.9, 3.0, 32, r2=2.2) + cyl(0, -6.9, z1 + 1.9, 2.15, 0.5, 32) - cyl(0, -6.9, z1 + 2.6, fdm_pick(1.6, 1.0), 2, 32)
    handle = rod((-2.0, -6.9, z1 + 3.9), (0, -6.9, z1 + 5.4), rh) + rod((2.0, -6.9, z1 + 3.9), (0, -6.9, z1 + 5.4), rh)
    rope = rod((0, -1.6, 21.0), (0, -6.9, z1 + 5.4), rh)
    # gable roof on the posts, 45 degrees, shingles
    ye, xe, t = 8.0, 10.5, 1.6
    tv = t / math.cos(math.radians(45))
    sf = 0.8
    slab = prism([(-ye, zt - ye + sf), (-ye + sf, zt - ye + sf), (0, zt), (ye - sf, zt - ye + sf), (ye, zt - ye + sf),
                  (ye, zt - ye + tv), (0, zt + tv), (-ye, zt - ye + tv)], -xe, xe)
    rows = []
    for sgn in (-1, 1):
        Dir = np.array([0, -sgn * math.cos(math.radians(45)), math.sin(math.radians(45))])
        N = np.array([0, sgn * math.sin(math.radians(45)), math.cos(math.radians(45))])
        X = np.cross(Dir, N)
        r = roof_rows(2 * xe, ye / math.cos(math.radians(45)), "shingle", rng, row=2.6)
        rows.append(_slope_xf(r, np.array([0, sgn * ye, zt - ye + tv]), X, Dir, N) ^
                    box(-xe, xe, *(sorted((0, sgn * ye))), 0, zt + 5))
    ridge = cyl_x(0, zt + tv - 0.2, 1.0, -xe, xe)
    return {"well": U([base, ring, rim, water, axle, crank, bucket, handle, rope, slab, ridge] + posts + rows)}


# ------------------------------------------------------------------ market stall (one piece)
def market_stall(seed=8):
    rng = np.random.default_rng(seed)
    sx, sy = 2 * G - 1.8, G - 1.8
    base = bevel_plate(-sx / 2, sx / 2, -sy / 2, sy / 2, 1.6)
    base = D(base, [box(x - 0.18, x + 0.18, -sy, sy, 1.3, 2) for x in np.arange(-sx / 2 + 3, sx / 2, 3.2)])
    z0 = 1.6
    yf, yb = -9.0, 9.0
    zf = 22.0
    line = lambda y: zf + (y - yf)  # canopy underside, 45 degrees
    p = 1.8
    posts = [box(x - p / 2, x + p / 2, yf - p / 2, yf + p / 2, z0, zf + 0.5) for x in (-21.5, 21.5)]
    posts += [box(x - p / 2, x + p / 2, yb - p / 2, yb + p / 2, z0, line(yb) + 0.5) for x in (-21.5, 21.5)]
    counter = _planks(-20, 20, z0, 13.0, -8.4, -3.4, pitch=2.4)
    counter = counter + box(-20.6, 20.6, -8.9, -3.0, 13.0, 13.0 + fdm_min(0.8, 1.2))
    goods = []
    for cx in (-14.0, -4.0):
        cw = fdm_pick(0.5, 1.2)  # crate wall
        crate = _planks(cx - 3.5, cx + 3.5, 13.8, 17.0, -8.0, -3.6, pitch=2.0) - box(cx - 3.5 + cw, cx + 3.5 - cw, -8.0 + cw,
                                                                                    -3.6 - cw, 15.0, 18)
        goods.append(crate)
        goods += [Manifold.sphere(0.95, 16).translate((cx + a, -5.8 + b, 15.8)) for a in (-2, 0, 2) for b in (-0.9, 0.9)]
    goods += [cyl_x(-6.0, 15.0 + 2.2 * k, 1.4, 4.0 + 1.0 * k, 12.0 + 1.0 * k) for k in range(2)]
    goods += [cyl_y(16.0, 15.5, 1.6, -8.0, -4.0), cyl(17.0, -6.0, 13.8, 1.5, 2.5, 24)]
    # canopy: 1.2 mm slab, 45-degree underside, raised stripes, scalloped valance
    tv = fdm_min(1.2, 1.5) * math.sqrt(2)
    ya, yb2 = yf - 2.2, yb + 1.0
    xs = 23.0
    # parallelogram section: both end faces perpendicular to the slope, so no 45-degree knife edges
    end = lambda y, dz: (y - dz / 2, line(y - dz / 2) + dz)  # point on the end face through (y, line(y)), dz above the underside
    slab = prism([(ya, line(ya)), (yb2, line(yb2)), end(yb2, tv), end(ya, tv)], -xs, xs)
    stripes = [prism([end(ya, tv - 0.1), end(yb2, tv - 0.1), end(yb2, tv + 0.35), end(ya, tv + 0.35)], x, x + 3.0)
               for x in np.arange(-xs, xs - 1, 6.0)]
    val = box(-xs, xs, ya - fdm_min(0.6, 1.1), ya + 0.1, line(ya) - 3.0, line(ya) + 0.6)
    val = D(val, [cyl_y(x, line(ya) - 3.0, 1.5, ya - 2, ya + 1) for x in np.arange(-xs + 3, xs, 6.0)])
    return {"stall": U([base, counter, slab, val] + posts + goods + stripes)}


BUILDINGS = {
    "cottage": ("Thatched Cottage", (2, 2), cottage),
    "tavern": ("Tavern / Inn", (3, 2), tavern),
    "general_store": ("General Store", (2, 2), store),
    "forge": ("Blacksmith Forge", (2, 2), forge),
    "temple": ("Temple / Shrine", (2, 3), temple),
    "watchtower": ("Watchtower", (2, 2), watchtower),
    "well": ("Well", (1, 1), well),
    "market_stall": ("Market Stall", (2, 1), market_stall),
}

# Rustic Town set (#146): registered here so build_village.py picks it up
from village.rustic import RUSTIC  # noqa: E402

BUILDINGS.update(RUSTIC)
from village.stable import STABLE  # noqa: E402

BUILDINGS.update(STABLE)
from village.tannery import TANNERY  # noqa: E402

BUILDINGS.update(TANNERY)
from village.bakery import BAKERY  # noqa: E402

BUILDINGS.update(BAKERY)
from village.butcher import BUTCHER  # noqa: E402

BUILDINGS.update(BUTCHER)
from village.carpenter import CARPENTER  # noqa: E402

BUILDINGS.update(CARPENTER)
from village.chapel import CHAPEL  # noqa: E402

BUILDINGS.update(CHAPEL)
from village.swamp import SWAMP  # noqa: E402

BUILDINGS.update(SWAMP)
from village.cooper import COOPER  # noqa: E402

BUILDINGS.update(COOPER)
from village.village_hall import VILLAGE_HALL  # noqa: E402

BUILDINGS.update(VILLAGE_HALL)
from village.healer import HEALER  # noqa: E402

BUILDINGS.update(HEALER)
from village.weaver import WEAVER  # noqa: E402

BUILDINGS.update(WEAVER)
from village.mountain import MOUNTAIN  # noqa: E402

BUILDINGS.update(MOUNTAIN)
from village.pottery import POTTERY  # noqa: E402

BUILDINGS.update(POTTERY)
from village.tollbridge import TOLL_BRIDGE  # noqa: E402

BUILDINGS.update(TOLL_BRIDGE)
from village.mtn_byre import MTN_BYRE  # noqa: E402

BUILDINGS.update(MTN_BYRE)
from village.mtn_beacon import MTN_BEACON  # noqa: E402

BUILDINGS.update(MTN_BEACON)
from village.farmyard import FARMYARD  # noqa: E402

BUILDINGS.update(FARMYARD)
from village.palisade import PALISADE  # noqa: E402

BUILDINGS.update(PALISADE)
from village.brewhouse import BREWHOUSE  # noqa: E402

BUILDINGS.update(BREWHOUSE)
from village.mtn_cliff import CLIFF  # noqa: E402

BUILDINGS.update(CLIFF)
from village.mtn_smelter import SMELTER  # noqa: E402

BUILDINGS.update(SMELTER)
from village.swamp_walks import WALKS  # noqa: E402

BUILDINGS.update(WALKS)
from village.mtn_mine import MINE  # noqa: E402

BUILDINGS.update(MINE)
from village.swamp_tower import TOWER  # noqa: E402

BUILDINGS.update(TOWER)
from village.swamp_trade import TRADE  # noqa: E402

BUILDINGS.update(TRADE)
from village.swamp_tree import TREE  # noqa: E402

BUILDINGS.update(TREE)
from village.mtn_bridge import MTN_BRIDGE  # noqa: E402

BUILDINGS.update(MTN_BRIDGE)
from village.mtn_forge_hall import FORGE_HALL  # noqa: E402

BUILDINGS.update(FORGE_HALL)
from village.mtn_shrine import SHRINE  # noqa: E402

BUILDINGS.update(SHRINE)
from village.swamp_water import SWAMP_WATER  # noqa: E402

BUILDINGS.update(SWAMP_WATER)

from village.mtn_gatehouse import MTN_GATEHOUSE  # noqa: E402

BUILDINGS.update(MTN_GATEHOUSE)
from village.mtn_mead_hall import MEAD_HALL  # noqa: E402

BUILDINGS.update(MEAD_HALL)

from village.mtn_guard_tower import MTN_GUARD_TOWER  # noqa: E402

BUILDINGS.update(MTN_GUARD_TOWER)

from village.swamp_witch import SWAMP_WITCH  # noqa: E402

BUILDINGS.update(SWAMP_WITCH)

from village.mtn_masons_yard import MTN_MASONS_YARD  # noqa: E402

BUILDINGS.update(MTN_MASONS_YARD)

from village.swamp_dock import SWAMP_DOCK  # noqa: E402

BUILDINGS.update(SWAMP_DOCK)

from village.swamp_palisade import SWAMP_PALISADE  # noqa: E402

BUILDINGS.update(SWAMP_PALISADE)

from village.swamp_tavern import SWAMP_TAVERN  # noqa: E402

BUILDINGS.update(SWAMP_TAVERN)

from village.forest_small import FOREST_SMALL  # noqa: E402

BUILDINGS.update(FOREST_SMALL)

from village.swamp_works import SWAMP_WORKS  # noqa: E402

BUILDINGS.update(SWAMP_WORKS)

from village.mtn_cliff_stair import MTN_CLIFF_STAIR  # noqa: E402

BUILDINGS.update(MTN_CLIFF_STAIR)

from village.mtn_terrace import MTN_TERRACE  # noqa: E402

BUILDINGS.update(MTN_TERRACE)

from village.forest_moonwell import FOREST_MOONWELL  # noqa: E402

BUILDINGS.update(FOREST_MOONWELL)

from village.forest_burrow import FOREST_BURROW  # noqa: E402

BUILDINGS.update(FOREST_BURROW)

from village.forest_woodcarver import FOREST_WOODCARVER  # noqa: E402

BUILDINGS.update(FOREST_WOODCARVER)

from village.forest_greenhouse import FOREST_GREENHOUSE  # noqa: E402

BUILDINGS.update(FOREST_GREENHOUSE)
from village.forest_grove import FOREST_GROVE  # noqa: E402

BUILDINGS.update(FOREST_GROVE)

from village.forest_library import FOREST_LIBRARY  # noqa: E402

BUILDINGS.update(FOREST_LIBRARY)

from village.forest_market import FOREST_MARKET  # noqa: E402

BUILDINGS.update(FOREST_MARKET)

from village.forest_gate import FOREST_GATE  # noqa: E402

BUILDINGS.update(FOREST_GATE)

from village.forest_tree import FOREST_TREE  # noqa: E402

BUILDINGS.update(FOREST_TREE)

# Desert Oasis Town (#272): Domed Bathhouse, Domed Temple, Oasis Well (#279, #280, #281)
from village.desert_civic import DESERT_CIVIC  # noqa: E402

BUILDINGS.update(DESERT_CIVIC)

from village.desert_homes import DESERT_HOMES  # noqa: E402

BUILDINGS.update(DESERT_HOMES)
from village.desert_bazaar import DESERT_BAZAAR  # noqa: E402

BUILDINGS.update(DESERT_BAZAAR)

from village.desert_towers import DESERT_TOWERS  # noqa: E402

BUILDINGS.update(DESERT_TOWERS)

from village.desert_gate import DESERT_GATE  # noqa: E402

BUILDINGS.update(DESERT_GATE)

from village.desert_water import DESERT_WATER  # noqa: E402

BUILDINGS.update(DESERT_WATER)

from village.desert_tent import DESERT_TENT  # noqa: E402

BUILDINGS.update(DESERT_TENT)

from village.forest_crafts import FOREST_CRAFTS  # noqa: E402

BUILDINGS.update(FOREST_CRAFTS)

# Desert Oasis Town (#272): Pottery Workshop, Dye Pits, Camel Stable (#287, #288, #290)
from village.desert_works import DESERT_WORKS  # noqa: E402

BUILDINGS.update(DESERT_WORKS)

from village.mtn_bathhouse import MTN_BATHHOUSE  # noqa: E402

BUILDINGS.update(MTN_BATHHOUSE)

from village.mtn_gemcutter import MTN_GEMCUTTER  # noqa: E402

BUILDINGS.update(MTN_GEMCUTTER)

from village.mtn_tomb import MTN_TOMB  # noqa: E402

BUILDINGS.update(MTN_TOMB)

from village.mtn_lift_station import MTN_LIFT_STATION  # noqa: E402

BUILDINGS.update(MTN_LIFT_STATION)

# Arctic Village (#188): Snow-Block Dome House (#189), Hide Tent (#192)
from village.arctic_dome import ARCTIC_DOME  # noqa: E402

BUILDINGS.update(ARCTIC_DOME)

# Arctic Village (#188): Communal Snow Dome (#190), Turf Longhouse (#191), Whalebone Hut (#193)
from village.arctic_halls import ARCTIC_HALLS  # noqa: E402

BUILDINGS.update(ARCTIC_HALLS)

# Arctic Village (#188): Raised Meat Cache (#194), Fish Drying Racks (#195), Ice-Fishing Shelter (#196)
from village.arctic_stores import ARCTIC_STORES  # noqa: E402

BUILDINGS.update(ARCTIC_STORES)

# Arctic Village (#188): Sled Kennel and Shed (#197), Smokehouse (#198), Trading Post (#199)
from village.arctic_logs import ARCTIC_LOGS  # noqa: E402

BUILDINGS.update(ARCTIC_LOGS)

# Arctic Village (#188): Log Cabin (#200), Ice and Stone Watchtower (#201), Shaman's Lodge (#202)
from village.arctic_lodges import ARCTIC_LODGES  # noqa: E402

BUILDINGS.update(ARCTIC_LODGES)

# Arctic Village (#188): Kayak Boathouse (#203), Ice Wall Gate and segment (#204), Sauna Hut (#205)
from village.arctic_works import ARCTIC_WORKS  # noqa: E402

BUILDINGS.update(ARCTIC_WORKS)

# Arctic Village (#188): Half-Buried Storehouse (#206), Cairn Shrine (#207), Frozen Harbor Jetty (#208)
from village.arctic_outer import ARCTIC_OUTER  # noqa: E402

BUILDINGS.update(ARCTIC_OUTER)

# Royal Capital (#209): Castle Gatehouse (#211), Curtain Wall and Wall Tower (#212)
from village.capital_walls import CAPITAL_WALLS  # noqa: E402

BUILDINGS.update(CAPITAL_WALLS)

# Royal Capital (#209): Royal Palace Keep (#210)
from village.capital_palace import CAPITAL_PALACE  # noqa: E402

BUILDINGS.update(CAPITAL_PALACE)

# Coastal Fishing Village (#251): Fisherman's Cottage (#252), Net Loft (#253), Smokehouse (#261)
from village.coastal import COASTAL  # noqa: E402

BUILDINGS.update(COASTAL)

# Coastal Fishing Village (#251): Harbor Master's Office (#254), Lighthouse (#255), Stone Quay (#256)
from village.coast_harbor import COAST_HARBOR  # noqa: E402

BUILDINGS.update(COAST_HARBOR)

# Coastal Fishing Village (#251): Wooden Dock (#257), Boathouse (#258), Shipwright's Slipway (#259)
from village.coast_yard import COAST_YARD  # noqa: E402

BUILDINGS.update(COAST_YARD)

# Coastal Fishing Village (#251): Fish Market (#260), Salt Works (#262), Harbor Tavern (#263)
from village.coast_market import COAST_MARKET  # noqa: E402

BUILDINGS.update(COAST_MARKET)

# Coastal Fishing Village (#251): Chandlery (#264), Customs House (#265), Ropewalk (#266)
from village.coast_trade import COAST_TRADE  # noqa: E402

BUILDINGS.update(COAST_TRADE)

# Coastal Fishing Village (#251): Breakwater Light (#270), Smugglers' Cave (#271)
from village.coast_rocks import COAST_ROCKS  # noqa: E402

BUILDINGS.update(COAST_ROCKS)

# Desert Oasis Town (#272): Fortified Tower House (#284)
from village.desert_kasbah import DESERT_KASBAH  # noqa: E402

BUILDINGS.update(DESERT_KASBAH)

# Coastal Fishing Village (#251): Sea Shrine (#267), Stilt House (#268), Harbor Warehouse (#269)
from village.coast_shore import COAST_SHORE  # noqa: E402

BUILDINGS.update(COAST_SHORE)

# Royal Capital (#209): Grand Townhouse (#214), Row-House Terrace (#215)
from village.capital_houses import CAPITAL_HOUSES  # noqa: E402

BUILDINGS.update(CAPITAL_HOUSES)

# Royal Capital (#209): Cathedral (#213)
from village.capital_cathedral import CAPITAL_CATHEDRAL  # noqa: E402

BUILDINGS.update(CAPITAL_CATHEDRAL)

# Royal Capital (#209): Guildhall (#216)
from village.capital_civic import CAPITAL_CIVIC  # noqa: E402

BUILDINGS.update(CAPITAL_CIVIC)

# Japan-Inspired Village (#230): Thatched Farmhouse (#231), on the curved hip-and-gable roof kit (#136)
from village.jp_farmhouse import JP_FARMHOUSE  # noqa: E402

BUILDINGS.update(JP_FARMHOUSE)

# Royal Capital (#209): Triumphal Arch (#226)
from village.capital_arch import CAPITAL_ARCH  # noqa: E402

BUILDINGS.update(CAPITAL_ARCH)

# Royal Capital (#209): Fountain Plaza (#225)
from village.capital_fountain import CAPITAL_FOUNTAIN  # noqa: E402

BUILDINGS.update(CAPITAL_FOUNTAIN)

# Royal Capital (#209): City Jail (#228)
from village.capital_jail import CAPITAL_JAIL  # noqa: E402

BUILDINGS.update(CAPITAL_JAIL)

# Royal Capital (#209): Academy Mage Tower (#223)
from village.capital_mage_tower import CAPITAL_MAGE_TOWER  # noqa: E402

BUILDINGS.update(CAPITAL_MAGE_TOWER)

# Royal Capital (#209): Market Hall (#224)
from village.capital_market_hall import CAPITAL_MARKET_HALL  # noqa: E402

BUILDINGS.update(CAPITAL_MARKET_HALL)

# Japan-Inspired Village (#230): Teahouse (#238)
from village.jp_teahouse import JP_TEAHOUSE  # noqa: E402

BUILDINGS.update(JP_TEAHOUSE)

# Japan-Inspired Village (#230): Temple Bell Tower (#243)
from village.jp_bell_tower import JP_BELL_TOWER  # noqa: E402

BUILDINGS.update(JP_BELL_TOWER)

# Japan-Inspired Village (#230): Fishing Hut and Net Racks (#248)
from village.jp_fishing_hut import JP_FISHING_HUT  # noqa: E402

BUILDINGS.update(JP_FISHING_HUT)

# Japan-Inspired Village (#230): Road Checkpoint (#250)
from village.jp_checkpoint import JP_CHECKPOINT  # noqa: E402

BUILDINGS.update(JP_CHECKPOINT)

# Japan-Inspired Village (#230): Shrine Gate (#234)
from village.jp_gate import JP_GATE  # noqa: E402

BUILDINGS.update(JP_GATE)

# Japan-Inspired Village (#230): Stone Lantern Garden (#249)
from village.jp_lantern_garden import JP_LANTERN_GARDEN  # noqa: E402

BUILDINGS.update(JP_LANTERN_GARDEN)

# Japan-Inspired Village (#230): Plastered Storehouse (#241)
from village.jp_storehouse import JP_STOREHOUSE  # noqa: E402

BUILDINGS.update(JP_STOREHOUSE)

# Japan-Inspired Village (#230): Shop with Curtains (#245)
from village.jp_shop import JP_SHOP  # noqa: E402

BUILDINGS.update(JP_SHOP)

# Japan-Inspired Village (#230): Arched Bridge (#244)
from village.jp_arched_bridge import JP_ARCHED_BRIDGE  # noqa: E402

BUILDINGS.update(JP_ARCHED_BRIDGE)

# Japan-Inspired Village (#230): Shrine (#233)
from village.jp_shrine import JP_SHRINE  # noqa: E402

BUILDINGS.update(JP_SHRINE)

# Japan-Inspired Village (#230): Merchant Townhouse (#232)
from village.jp_townhouse import JP_TOWNHOUSE  # noqa: E402

BUILDINGS.update(JP_TOWNHOUSE)

# Mountain Stone Town (#167): Stone Cistern (#187)
from village.mtn_cistern import MTN_CISTERN  # noqa: E402

BUILDINGS.update(MTN_CISTERN)

# Japan-Inspired Village (#230): Warrior's Residence (#246)
from village.jp_samurai_residence import JP_SAMURAI_RESIDENCE  # noqa: E402

BUILDINGS.update(JP_SAMURAI_RESIDENCE)

# Japan-Inspired Village (#230): Castle Keep (#237)
from village.jp_castle_keep import JP_CASTLE_KEEP  # noqa: E402

BUILDINGS.update(JP_CASTLE_KEEP)

# Japan-Inspired Village (#230): Rice-Wine Brewery (#242)
from village.jp_brewery import JP_BREWERY  # noqa: E402

BUILDINGS.update(JP_BREWERY)
# Japan-Inspired Village (#230): Bathhouse (#240)
from village.jp_bathhouse import JP_BATHHOUSE  # noqa: E402

BUILDINGS.update(JP_BATHHOUSE)
# Japan-Inspired Village (#230): Training Hall (#247)
from village.jp_dojo import JP_DOJO  # noqa: E402

BUILDINGS.update(JP_DOJO)
# Japan-Inspired Village (#230): Inn (#239)
from village.jp_inn import JP_INN  # noqa: E402

BUILDINGS.update(JP_INN)
# Japan-Inspired Village (#230): Temple Main Hall (#235)
from village.jp_temple_hall import JP_TEMPLE_HALL  # noqa: E402

BUILDINGS.update(JP_TEMPLE_HALL)
# Japan-Inspired Village (#230): Three-Storey Pagoda (#236)
from village.jp_pagoda import JP_PAGODA  # noqa: E402

BUILDINGS.update(JP_PAGODA)

# Royal Capital (#209): City Barracks (#220)
from village.capital_barracks import CAPITAL_BARRACKS  # noqa: E402

BUILDINGS.update(CAPITAL_BARRACKS)

# Royal Capital (#209): Grand Inn (#229)
from village.capital_grand_inn import CAPITAL_GRAND_INN  # noqa: E402

BUILDINGS.update(CAPITAL_GRAND_INN)

# Royal Capital (#209): Royal Stables (#227)
from village.capital_royal_stables import CAPITAL_ROYAL_STABLES  # noqa: E402

BUILDINGS.update(CAPITAL_ROYAL_STABLES)

# Royal Capital (#209): Playhouse (#222)
from village.capital_playhouse import CAPITAL_PLAYHOUSE  # noqa: E402

BUILDINGS.update(CAPITAL_PLAYHOUSE)

# Royal Capital (#209): Noble's Manor (#221)
from village.capital_manor import CAPITAL_MANOR  # noqa: E402

BUILDINGS.update(CAPITAL_MANOR)

# Desert Oasis Town (#272): Ruined Desert Temple (#291)
from village.desert_ruin import DESERT_RUIN  # noqa: E402

BUILDINGS.update(DESERT_RUIN)

# Forest Treetop Village (#314): Waterfall Bathhouse (#327)
from village.forest_waterfall import FOREST_WATERFALL  # noqa: E402

BUILDINGS.update(FOREST_WATERFALL)

# Desert Oasis Town (#272): Governor's Palace (#289)
from village.desert_palace import DESERT_PALACE  # noqa: E402

BUILDINGS.update(DESERT_PALACE)

# Fallen City and Sewers (#2619), batch 1: Ruined Townhouse (#2620), Burned-Out Shop (#2621), Shattered Tower (#2622)
from village.ruin_houses import RUIN_HOUSES  # noqa: E402

BUILDINGS.update(RUIN_HOUSES)

# Fallen City and Sewers (#211), batch 2: Broken Keep (#212), Sunken Library (#213), Drained Bathhouse (#214)
from village.ruin_civic import RUIN_CIVIC  # noqa: E402

BUILDINGS.update(RUIN_CIVIC)

# Fallen City and Sewers (#211), batch 3: Fallen Temple (#216), Broken Statue Plaza (#217), Plundered Tomb Row (#218)
from village.ruin_sacred import RUIN_SACRED  # noqa: E402

BUILDINGS.update(RUIN_SACRED)

# Underdark Cavern City (#99), batch 1: Stalagmite House (#100), Fungus Farm (#101), Noble House Spire (#102)
from village.ud_homes import UD_HOMES  # noqa: E402

BUILDINGS.update(UD_HOMES)

from village.ud_kit import filled  # noqa: E402

# Underdark Cavern City (#99), batch 2: Spider Temple (#103), Sorcerers' Academy (#104)
from village.ud_temple import UD_TEMPLE  # noqa: E402

BUILDINGS.update(filled(UD_TEMPLE))

# Underdark Cavern City (#99), batch 3: Cavern Bazaar (#105), Spider-Silk Weaver (#106), Glowcap Tavern (#107)
from village.ud_market import UD_MARKET  # noqa: E402

BUILDINGS.update(filled(UD_MARKET))

# Underdark Cavern City (#99), batch 4: Magma Forge (#108), Ore Lift and Crusher (#109), Deep-Dwarf Barracks (#110)
from village.ud_deepworks import UD_DEEPWORKS  # noqa: E402

BUILDINGS.update(filled(UD_DEEPWORKS))

# Underdark Cavern City (#99), batch 5: Cavern Gatehouse (#111), Cavern Wall (#112), Watch Spire (#113)
from village.ud_defense import UD_DEFENSE  # noqa: E402

BUILDINGS.update(filled(UD_DEFENSE))

# Underdark Cavern City (#99), batch 6: Chasm Web Bridge (#114), Natural Stone Span (#115), Underground Lake Dock (#116)
from village.ud_crossings import UD_CROSSINGS  # noqa: E402

BUILDINGS.update(filled(UD_CROSSINGS))

# Underdark Cavern City (#99), batch 7: Cave Lizard Stable (#117), Prison Pits (#118), Crystal Garden (#119)
from village.ud_outskirts import UD_OUTSKIRTS  # noqa: E402

BUILDINGS.update(filled(UD_OUTSKIRTS))

# Jungle Temple City (#120), batch 1: Step Pyramid (#121), Sun Altar Platform (#122), Star Observatory (#123)
from village.jungle_pyramid import JUNGLE_PYRAMID  # noqa: E402

BUILDINGS.update(filled(JUNGLE_PYRAMID))

# Jungle Temple City (#120), batch 2: Ball Court (#124), Ruler's Palace (#125), Trophy Skull Rack (#126)
from village.jungle_ceremonial import JUNGLE_CEREMONIAL  # noqa: E402

BUILDINGS.update(filled(JUNGLE_CEREMONIAL))

# Jungle Temple City (#120), batch 3: Thatched Pole House (#127), Clan Longhouse (#128), Canopy Shelter (#129)
from village.jungle_homes import JUNGLE_HOMES  # noqa: E402

BUILDINGS.update(filled(JUNGLE_HOMES))

# Jungle Temple City (#120), batch 4: Plaza Market (#130), Cacao House (#131), Featherworker's Workshop (#132)
from village.jungle_market import JUNGLE_MARKET  # noqa: E402

BUILDINGS.update(filled(JUNGLE_MARKET))

# Jungle Temple City (#120), batch 5: Sacred Sinkhole (#133), Liana Bridge (#134), River Canoe Landing (#135)
from village.jungle_water import JUNGLE_WATER  # noqa: E402

BUILDINGS.update(filled(JUNGLE_WATER))

# Jungle Temple City (#120), batch 6: Jaguar Gate (#136), Jungle Watch Platform (#137), Spirit-Healer's Hut (#138)
from village.jungle_defense import JUNGLE_DEFENSE  # noqa: E402

BUILDINGS.update(filled(JUNGLE_DEFENSE))

# Steppe Nomad Camp (#162), batch 1: Family Felt Tent (#163), Herder's Small Tent (#164), Khan's Great Tent (#165)
from village.steppe_tents import STEPPE_TENTS  # noqa: E402

BUILDINGS.update(filled(STEPPE_TENTS))

# Steppe Nomad Camp (#162), batch 2: Rolling Tent Wagon (#166), Supply Cart Circle (#167)
from village.steppe_wagons import STEPPE_WAGONS  # noqa: E402

BUILDINGS.update(filled(STEPPE_WAGONS))

# Jungle Temple City (#120), batch 7: Overgrown Lost Temple (#139), Colossal Stone Head (#140)
from village.jungle_ruins import JUNGLE_RUINS  # noqa: E402

BUILDINGS.update(filled(JUNGLE_RUINS))

# Steppe Nomad Camp (#162), batch 4: Horn-Bow Maker (#177), Field Forge (#178), Mare's Milk Dairy (#179), Felt-Making Yard (#180)
from village.steppe_crafts import STEPPE_CRAFTS  # noqa: E402

BUILDINGS.update(filled(STEPPE_CRAFTS))

# Steppe Nomad Camp (#162), batch 3: Horse Lines (#168), Horse Corral (#175), Saddler's Tent (#176)
from village.steppe_horses import STEPPE_HORSES  # noqa: E402

BUILDINGS.update(filled(STEPPE_HORSES))

# Steppe Nomad Camp (#162), batch 5: Sky Cairn Shrine (#181), Sky Shaman's Tent (#182), Chieftain's Burial Mound (#183)
from village.steppe_spirit import STEPPE_SPIRIT  # noqa: E402

BUILDINGS.update(filled(STEPPE_SPIRIT))

# Steppe Nomad Camp (#162), batch 6: Festival Ring (#184), Caravan Trade Tent (#185), Camp Kitchen (#186)
from village.steppe_gathering import STEPPE_GATHERING  # noqa: E402

BUILDINGS.update(filled(STEPPE_GATHERING))

# Steppe Nomad Camp (#162), batch 7: Eagle Lookout (#188)
from village.steppe_defense import STEPPE_DEFENSE  # noqa: E402

BUILDINGS.update(filled(STEPPE_DEFENSE))

# Infernal Citadel (#229), batch 1: Fanged Gatehouse (#230), Citadel Wall Segments (#231), Archdevil's Throne Hall (#232)
from village.hell_citadel import HELL_CITADEL  # noqa: E402

BUILDINGS.update(filled(HELL_CITADEL))

# Infernal Citadel (#229), batch 2: Bone Spire (#233), Summoning Tower (#235), Infernal Obelisk (#236)
from village.hell_towers import HELL_TOWERS  # noqa: E402

BUILDINGS.update(filled(HELL_TOWERS))

# Infernal Citadel (#229), batch 3: Soul Prison (#237), Hall of Torment (#238), Blood Arena (#239)
from village.hell_punishment import HELL_PUNISHMENT  # noqa: E402

BUILDINGS.update(filled(HELL_PUNISHMENT))

# Infernal Citadel (#229), batch 4: Soul Forge (#240), War Machine Yard (#241), Contract Archive (#242)
from village.hell_industry import HELL_INDUSTRY  # noqa: E402

BUILDINGS.update(filled(HELL_INDUSTRY))

# Infernal Citadel (#229), batch 5: Legion Barracks (#243), Brimstone Tavern (#244), Fiends' Bazaar (#245)
from village.hell_life import HELL_LIFE  # noqa: E402

BUILDINGS.update(filled(HELL_LIFE))

# Infernal Citadel (#229), batch 6: Altar of Flame (#246), Planar Gate (#247)
from village.hell_sacred import HELL_SACRED  # noqa: E402

BUILDINGS.update(filled(HELL_SACRED))

# Infernal Citadel (#229), batch 7: Chain Bridge over Lava (#248), Ash-Waste Hovels (#249), Lava Pool and Vents (#250)
from village.hell_terrain import HELL_TERRAIN  # noqa: E402

BUILDINGS.update(filled(HELL_TERRAIN))

# Fallen City and Sewers (#211), batch 4: Aqueduct (#219), Collapsed Bridge (#220), City Wall (#222)
from village.ruin_works import RUIN_WORKS  # noqa: E402

BUILDINGS.update(filled(RUIN_WORKS))

# Fallen City and Sewers (#211), batch 6: Sewer Tiles (#225, #226), Sewer Cistern Hall (#227)
from village.ruin_sewer import RUIN_SEWER  # noqa: E402

BUILDINGS.update(filled(RUIN_SEWER))

# Ethereal Mist Village (#1496), batch 1: Mist Cottage (#1497), Veil-Weaver's House (#1498), Fading Manor (#1499)
from village.eth_homes import ETH_HOMES  # noqa: E402

BUILDINGS.update(filled(ETH_HOMES))

# Ethereal Mist Village (#1496), batch 3: Spirit Well (#1505)
from village.eth_sacred import ETH_SACRED  # noqa: E402

BUILDINGS.update(filled(ETH_SACRED))

# Ethereal Mist Village (#1496), batch 2: Wayfinder Beacon (#1503)
from village.eth_spires import ETH_SPIRES  # noqa: E402

BUILDINGS.update(filled(ETH_SPIRES))

# Model key under every ground piece that does not carry one yet (#1240). Keep this last.
from village.vkit_terrain import engraved  # noqa: E402

BUILDINGS.update(engraved(BUILDINGS))


# /// mesh_viewer
# {"path": "dnd-minis/src/village/buildings.py",
#  "items": [
#   {"id": "village:cottage", "name": "Thatched Cottage", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/cottage.jpg", "function": "cottage",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:forge", "name": "Blacksmith Forge", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/forge.jpg", "function": "forge",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:general_store", "name": "General Store", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/general_store.jpg", "function": "store",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:market_stall", "name": "Market Stall", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/market_stall.jpg", "function": "market_stall",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:tavern", "name": "Tavern / Inn", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/tavern.jpg", "function": "tavern",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:temple", "name": "Temple / Shrine", "kind": "building", "grid_w": 2, "grid_h": 3, "preview": "dnd-minis/previews/village/temple.jpg", "function": "temple",
#    "tags": {
#     "environment": ["temple", "urban"],
#     "set": ["rustic"]}},
#   {"id": "village:watchtower", "name": "Watchtower", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/watchtower.jpg", "function": "watchtower",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:well", "name": "Well", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/well.jpg", "function": "well",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///

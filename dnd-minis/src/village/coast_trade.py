"""Coastal Fishing Village (#251): Chandlery (#264), Customs House (#265) and Ropewalk (#266).
Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Shingle plate and rope coils from coast_kit.py / swamp_walks.py; barrels from buildings.py; crates from
swamp_water.py; hanging lanterns from swamp_tavern.py; wall shells, openings and gable roofs from
vkit.py. Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.coast_kit import SH, glass_float, lobster_pot, shingle_plate
from village.desert_works import _bale
from village.swamp_tavern import _lantern
from village.swamp_walks import _coil, _rope
from village.swamp_water import _crate
from village.vkit import (FLOOR, G, T, D, U, bevel_plate, box, cyl, cyl_x, cyl_y, floor_flags, floorboards, gable_roof,
                          on_face, opening_cut, prism, rod, walls)


def _hull(*parts):
    return Manifold.batch_hull(list(parts))


def _barrel(x, y, z, r=3.6, h=9.5):
    from village.buildings import barrel        # late import: buildings.py imports this module
    return barrel(x, y, z, r=r, h=h)


# ------------------------------------------------------------------ shared small parts
def _wall_lantern(u, z):
    """Wall bracket in face-local coords (u along the face, y < 0 outward) with a lantern hanging
    from its arm: back plate, arm 4.4 mm out, a 45-degree brace under it."""
    rh = config.r_haft(0.45)
    aw = fdm_min(1.0, 1.1) / 2
    plate = box(u - 0.8, u + 0.8, -0.6, 0.3, z - 3.6, z + 1.0)
    arm = box(u - aw, u + aw, -4.6, 0.3, z - 0.5, z + 0.5)
    brace = rod((u, -0.2, z - 3.4), (u, -3.2, z - 0.4), rh, config.seg(12))
    lan = _lantern(0, 0, 0, drop=1.4).scale((fdm_pick(1.0, 1.25),) * 3).translate((u, -3.9, z - 0.4))   # FDM: 25% larger
    return U([plate, arm, brace, lan])


def _hanging_sign(u, z, emblem):
    """Bracket arm off a wall (face-local, reaching 7.2 mm out) with a sign board hung perpendicular
    to the wall; `emblem(xa, xb, yc, zc)` returns the relief for one board face between xa and xb."""
    rh = config.r_haft(0.5)
    arm = box(u - 0.6, u + 0.6, -7.2, 0.3, z - 0.6, z + 0.6)
    brace = rod((u, -0.2, z - 4.5), (u, -4.5, z - 0.3), rh)
    plate = box(u - 1.6, u + 1.6, -0.6, 0.3, z - 5.5, z + 1.2)
    hooks = [rod((u, y, z - 0.5), (u, y, z - 2.4), rh) for y in (-6.2, -2.4)]
    board = box(u - 0.6, u + 0.6, -6.9, -1.6, z - 8.6, z - 2.2)
    rim = D(box(u - 0.9, u + 0.9, -6.9, -1.6, z - 8.6, z - 2.2), [box(u - 2, u + 2, -6.3, -2.2, z - 8.0, z - 2.8)])
    rel = []
    for s in (-1, 1):
        xa, xb = sorted((u + s * 0.6, u + s * 1.0))
        rel.append(emblem(xa, xb, -4.25, z - 5.4))
    return U([arm, brace, plate, board, rim] + hooks + rel)


def _anchor_relief(xa, xb, yc, zc):
    """Stock anchor in relief on a sign face (plane YZ, relief between xa and xb): ring, stock,
    shank, and curved arms with flukes. About 4.4 x 5.2 mm."""
    sw = fdm_pick(0.7, 1.0)
    shank = box(xa, xb, yc - sw / 2, yc + sw / 2, zc - 2.2, zc + 1.9)
    stock = box(xa, xb, yc - 1.7, yc + 1.7, zc + 1.0, zc + 1.0 + sw)
    ring = cyl_x(yc, zc + 2.4, 0.75 + sw / 2, xa, xb, config.seg(16)) - cyl_x(yc, zc + 2.4, 0.45 if not config.FDM else 0.3, xa - 1, xb + 1, config.seg(16))
    ra = 1.9
    arms = (cyl_x(yc, zc - 0.3, ra, xa, xb, config.seg(32)) - cyl_x(yc, zc - 0.3, ra - sw, xa - 1, xb + 1, config.seg(32))) \
        ^ box(xa - 1, xb + 1, yc - 3, yc + 3, zc - 3, zc - 0.3)
    fl = [prism([(yc + s * (ra - sw - 0.2), zc - 0.5), (yc + s * (ra + 0.5), zc - 0.5), (yc + s * (ra - 0.2), zc + 0.7)], xa, xb)
          for s in (-1, 1)]
    return U([shank, stock, ring, arms] + fl)


def _seal_relief(xa, xb, yc, zc):
    """Customs seal: a raised ring with a crossed key and anchor shank inside (relief in plane YZ)."""
    sw = fdm_pick(0.6, 1.0)
    ring = cyl_x(yc, zc, 2.0, xa, xb, config.seg(32)) - cyl_x(yc, zc, 2.0 - sw, xa - 1, xb + 1, config.seg(32))
    bar = box(xa, xb, yc - sw / 2, yc + sw / 2, zc - 1.1, zc + 1.1)
    cross = box(xa, xb, yc - 0.9, yc + 0.9, zc + 0.2, zc + 0.2 + sw)
    return U([ring, bar, cross])


# ------------------------------------------------------------------ Chandlery (#264)
def _shelf_tiers(x0, x1, y_wall, z, rng):
    """Stepped shelving against a back wall (no overhangs): three tiers stepping back toward the wall,
    stocked with kegs, rope coils, lanterns and boxes. y_wall is the inner face of the wall (+Y side)."""
    tiers = [(5.2, 6.0), (3.6, 12.0), (2.0, 18.0)]          # (depth from the wall, top height)
    parts = []
    for dep, ht in tiers:
        parts.append(box(x0, x1, y_wall - dep, y_wall + 0.1, z - 0.1, z + ht))
    # goods on each step
    step_y = [(y_wall - 5.2, y_wall - 3.6), (y_wall - 3.6, y_wall - 2.0), (y_wall - 2.0, y_wall)]
    for k, ((ya, yb), (_, ht)) in enumerate(zip(step_y, tiers)):
        yc = (ya + yb) / 2
        zt = z + ht
        xx = x0 + 1.6
        while xx < x1 - 1.6:
            pick = (k + int(xx)) % 3
            if pick == 0:
                parts.append(cyl(xx, yc, zt - 0.1, 0.75 * fdm_pick(1.0, 1.2), 2.4, config.seg(16)))           # keg
                xx += 2.6
            elif pick == 1:
                hank = cyl(xx + 0.4, yc, zt - 0.1, 0.8, 1.4, config.seg(20))                          # rope hank
                if not config.FDM:
                    hank = hank - cyl(xx + 0.4, yc, zt + 0.8, 0.3, 1.0, config.seg(12))
                parts.append(hank)
                xx += 3.0
            else:
                parts.append(box(xx - 0.7, xx + 0.7, yc - 0.7, yc + 0.7, zt - 0.1, zt + 1.6))         # box
                xx += 2.2
    return U(parts)


def coast_chandlery(seed=264):
    """Ship chandlery, 2x2. A tarred clapboard shop on a rubble plinth, set back on a shingle plot with a
    plank walk to the door. Front: door, a wide shop window, a hanging sign with an anchor emblem on
    both faces, and two bracket lanterns. Outside: two barrels (one with a rope coil on it), a stack of
    rope coils, a crate with a glass float and a lobster pot. Inside: floorboards, a shop counter with a
    lantern and an open ledger, stepped shelving stocked with kegs, coils and boxes behind it, and a
    barrel, a big coil and an anchor on the customer side. Two pieces: shop and a removable 45-degree
    tarred-shingle gable roof with a stone chimney."""
    rng = np.random.default_rng(seed)
    w, d, hw = 38.0, 26.0, 38.0
    dy = 7.0
    yf = dy - d / 2                               # world y of the front wall face
    faces = {"front": [{"kind": "door", "u": -9.0, "z0": FLOOR, "w": 11.0, "h": 31.0},
                       {"kind": "window", "u": 9.0, "z0": 12.0, "w": 13.0, "h": 13.0, "shutters": False}],
             "left": [{"kind": "window", "u": -5.0, "z0": 15.0, "w": 7.0, "h": 9.0, "shutters": True}],
             "right": [{"kind": "window", "u": -2.0, "z0": 15.0, "w": 7.0, "h": 9.0, "shutters": True}],
             "back": [{"kind": "window", "u": 8.0, "z0": 17.0, "w": 6.0, "h": 8.0, "shutters": False}]}
    body = walls(w, d, hw, faces, "plank", rng, plinth=5.0) - floorboards(w, d, FLOOR, pitch=2.8)
    front = [_hanging_sign(17.8, 32.0, _anchor_relief), _wall_lantern(-0.5, 29.0), _wall_lantern(-17.6, 29.0)]
    body = U([body] + [on_face(f, "front", w, d) for f in front])

    F = FLOOR
    ix, iy = w / 2 - T, d / 2 - T
    tt = fdm_min(1.2, 1.4)
    inside = []
    # counter across the east half: solid front with plank grooves, an overhanging top on a 45-degree cove
    cx0, cx1, cy0, cy1 = -2.5, ix, -1.0, 2.6
    ch = F + 10.0
    ctr = box(cx0, cx1, cy0, cy1, F - 0.1, ch - 1.0)
    cove = _hull(box(cx0, cx1, cy0, cy1, ch - 1.8, ch - 1.0), box(cx0 - 0.8, cx1, cy0 - 0.8, cy1, ch - 1.0, ch - 0.99))
    top = box(cx0 - 0.8, cx1, cy0 - 0.8, cy1, ch - 1.0, ch - 1.0 + tt)
    if not config.FDM:
        ctr = D(ctr, [box(xg - 0.15, xg + 0.15, cy0 - 0.3, cy0 + 0.3, F + 0.5, ch - 2.2) for xg in np.arange(cx0 + 2.4, cx1 - 1.0, 2.4)])
    inside += [ctr, cove, top]
    zt = ch - 1.0 + tt
    inside.append(box(4.0, 8.4, -0.2, 2.2, zt - 0.1, zt + 0.6))                            # open ledger
    inside.append(box(6.1, 6.3, -0.2, 2.2, zt + 0.4, zt + 0.8))                            # its spine ridge
    inside.append(_lantern(12.5, 0.8, zt + 7.0, drop=0.2) + cyl(12.5, 0.8, zt - 0.1, 1.7, 0.4 + 0.1, config.seg(20)))
    # lantern on the counter: the hanging lantern's finial rests in a dish on the counter top
    # shelving along the back wall behind the counter
    inside.append(_shelf_tiers(-2.0, ix, iy, F, rng))
    # customer side: barrel, a big coil, a small anchor leaning in the corner
    inside.append(_barrel(-ix + 4.2, iy - 4.4, F - 0.1, r=3.4, h=9.0))
    inside.append(_coil(-5.5, 7.2, F - 0.1, 3.0, turns=4))
    ar = config.r_haft(0.6)
    ya = -1.5
    inside.append(rod((-ix + 1.2, ya, F + 13.0), (-ix + 2.4, ya, F + 0.6), ar, config.seg(12)))                 # shank
    inside.append(rod((-ix + 0.6, ya - 3.0, F + 11.5), (-ix + 0.6, ya + 3.0, F + 11.5), ar, config.seg(12)))     # stock
    inside.append(_hull(box(-ix + 2.0, -ix + 3.4, ya - 4.0, ya + 4.0, F - 0.1, F + 0.9),
                        box(-ix + 2.0, -ix + 2.8, ya - 0.6, ya + 0.6, F + 3.4, F + 3.5)))                    # crown and arms
    inside.append(box(-ix, -ix + 1.0, ya - 1.0, ya + 1.0, F + 10.0, F + 14.0))                               # wall cleat
    shop = U([body] + inside).translate((0, dy, 0))

    # plot: plank walk to the door, barrels, coils, a crate with a float, a lobster pot
    door_x = -9.0
    walk = box(door_x - 5.5, door_x + 5.5, -G + 1.0, yf + 0.3, 0.0, SH + 0.4)
    walk = D(walk, [box(x - 0.17, x + 0.17, -G, yf + 1, SH + 0.1, SH + 1) for x in np.arange(door_x - 5.5 + 2.75, door_x + 5.5, 2.75)]
             + [box(door_x - 6, door_x + 6, y - 0.17, y + 0.17, SH + 0.1, SH + 1) for y in (-19.0, -11.5)])
    hb = 9.5
    yard = [_barrel(12.0, -11.0, SH - 0.1, r=3.6, h=hb), _barrel(19.6, -14.0, SH - 0.1, r=3.6, h=hb),
            _coil(12.0, -11.0, SH - 0.1 + hb - 0.3, 3.5, turns=2),
            _coil(-19.6, -12.0, SH - 0.1, 3.8, turns=3), _coil(-19.6, -12.0, SH - 0.1 + 2.6, 3.0, turns=2),
            _coil(-19.0, -20.2, SH - 0.1, 3.2, turns=3),
            _crate(13.0, -20.8, SH - 0.1, 6.4, rot=8.0)]
    yard.append(glass_float(13.0, -20.8, SH - 0.1 + 6.4 * 0.85 - 0.2))
    yard.append(lobster_pot().rotate((0, 0, 90)).translate((5.0, -19.8, SH - 0.1)))
    yard = U(yard)
    keep = U([box(-w / 2 - 1, w / 2 + 1, yf - 1, 30, -1, 80), walk, yard,
              box(8.0, 24.0, -25.0, -7.0, -1, 30), box(-24.0, -14.5, -25.0, -7.0, -1, 30), box(1.5, 8.0, -24.0, -15.0, -1, 30)])
    plate = shingle_plate(G - 0.2, G - 0.2, rng, keep)
    roof, _ = gable_roof(w, d, hw, np.random.default_rng(seed + 1), pitch=45, kind="shingle", gable="plank",
                         chimney=(-12.0, 4.0, 5.0))
    return {"shop": U([plate, walk, shop, yard]), "roof": roof.translate((0, dy, 0))}


coast_chandlery.open_view = (("roof",),)
coast_chandlery.open_el = 72.0


# ------------------------------------------------------------------ Customs House (#265)
CH_FL = 5.0        # raised floor of the customs house (two steps up from the forecourt)


def _column(x, y, z0, z1):
    """Tuscan column from z0 to z1: square plinth, round base torus, plain shaft, capital flaring at
    45 degrees to a square abacus."""
    r = 1.9
    parts = [box(x - 2.8, x + 2.8, y - 2.8, y + 2.8, z0 - 0.1, z0 + 0.9),
             cyl(x, y, z0 + 0.8, 2.5, 0.8, config.seg(32), r2=2.0),
             cyl(x, y, z0 + 1.0, r, z1 - z0 - 3.0, config.seg(32)),
             cyl(x, y, z1 - 2.2, r, 1.2, config.seg(32), r2=r + 1.2),
             box(x - 3.2, x + 3.2, y - 3.2, y + 3.2, z1 - 1.05, z1)]
    if not config.FDM:      # an astragal ring under the capital
        parts.append(cyl(x, y, z1 - 3.2, r + 0.35, 0.6, config.seg(32)))
    return U(parts)


def _barred(o, t=T):
    """Two extra iron bars (with the dressing's mullion and transom they make a grille) in a window
    opening dict, face-local, clipped to the opening."""
    mf = max(1.0, config.min_feature())
    u, w = o["u"], o["w"]
    bars = [box(u + du - mf / 2, u + du + mf / 2, t / 2 - 0.5, t / 2 + 0.5, o["z0"], o["z0"] + o["h"]) for du in (-w / 4 - 0.2, w / 4 + 0.2)]
    return U(bars) ^ opening_cut(o, t)


def _scales(x, y, z):
    """Balance scales on a counter top at z: foot, pillar, beam and two pans on rods."""
    rr = fdm_min(0.45, 0.55)
    zb = z + 5.0
    parts = [box(x - 1.0, x + 1.0, y - 1.0, y + 1.0, z - 0.1, z + 0.9),
             rod((x, y, z + 0.8), (x, y, zb + 0.4), rr, config.seg(12)),
             rod((x - 3.2, y, zb), (x + 3.2, y, zb), rr, config.seg(12))]
    for s in (-1, 1):
        parts.append(cyl(x + s * 3.2, y, z - 0.1, 1.4, 0.7, config.seg(24)))
        parts.append(rod((x + s * 3.2, y, z + 0.5), (x + s * 3.2, y, zb + 0.1), rr, config.seg(12)))
    return U(parts)


def _strongbox(x, y, z):
    """Iron-bound strongbox with a rounded lid, two bands and a hasp."""
    body = box(x - 4.0, x + 4.0, y - 2.5, y + 2.5, z - 0.1, z + 4.0)
    lid = cyl_x(y, z + 4.0, 2.5, x - 4.0, x + 4.0, config.seg(32)) ^ box(x - 5, x + 5, y - 3, y + 3, z + 3.99, z + 8)
    parts = [body, lid]
    bw = fdm_min(0.9, 1.1)
    for dx in (-2.6, 2.6):
        parts.append(box(x + dx - bw / 2, x + dx + bw / 2, y - 2.8, y + 2.8, z - 0.1, z + 4.0))
        parts.append(cyl_x(y, z + 4.0, 2.8, x + dx - bw / 2, x + dx + bw / 2, config.seg(32)) ^ box(x - 5, x + 5, y - 3, y + 3, z + 3.99, z + 8))
    parts.append(box(x - 1.0, x + 1.0, y - 2.9, y - 2.3, z + 2.2, z + 4.6))
    return U(parts)


def _lying_barrel(x, y, z, r=3.2, h=8.6, yaw=0.0):
    """Barrel on its side, axis along X before `yaw`, sunk 0.3 mm into the surface at z."""
    return _barrel(0, 0, -h / 2, r=r, h=h).rotate((0, 90, 0)).rotate((0, 0, yaw)).translate((x, y, z + r - 0.3))


def coast_customs_house(seed=265):
    """Customs house, 2x2. An ashlar office raised on a 5 mm plinth above a flagged forecourt, entered
    up two steps through a portico: two Tuscan columns carry an entablature and a pediment with the
    customs seal in the tympanum, before a wide doorway. Barred windows on every face. On the
    forecourt, seized goods: a stack of three crates on the west and a pyramid of three barrels on
    the east. Inside: flagstones, a counter with balance
    scales and a ledger, an iron-bound strongbox, a desk and a stool, and more seized crates. Two
    pieces: house and a removable 40-degree slate gable roof with a stone chimney."""
    rng = np.random.default_rng(seed)
    w, d, hw = 40.0, 28.0, 44.0
    dy = 5.0
    yf = dy - d / 2                                # -9: world y of the front wall face
    fl = CH_FL
    win = lambda u, z0=18.0, ww=7.0, h=11.0: {"kind": "window", "u": u, "z0": z0, "w": ww, "h": h, "shutters": False}
    faces = {"front": [{"kind": "door", "u": 0.0, "z0": fl, "w": 12.0, "h": 30.0}, win(-14.5), win(14.5)],
             "back": [win(-10.0), win(10.0)], "left": [win(0.0)], "right": [win(0.0)]}
    body = walls(w, d, hw, faces, "stone", rng, floor=fl)
    bars = [on_face(_barred(o), face, w, d) for face, ops in faces.items() for o in ops if o["kind"] == "window"]
    body = U([body] + bars) - floor_flags(w, d, fl, rng)

    F = fl
    ix, iy = w / 2 - T, d / 2 - T
    tt = fdm_min(1.2, 1.4)
    inside = []
    # counter across the west half, facing the door, with scales and a ledger
    cx0, cx1, cy0, cy1 = -ix, -4.0, 0.0, 3.4
    ch = F + 10.0
    inside.append(box(cx0, cx1, cy0, cy1, F - 0.1, ch - 1.0))
    inside.append(_hull(box(cx0, cx1, cy0, cy1, ch - 1.8, ch - 1.0), box(cx0, cx1 + 0.8, cy0 - 0.8, cy1, ch - 1.0, ch - 0.99)))
    inside.append(box(cx0, cx1 + 0.8, cy0 - 0.8, cy1, ch - 1.0, ch - 1.0 + tt))
    zt = ch - 1.0 + tt
    inside.append(_scales(-12.0, 1.4, zt))
    inside.append(box(-7.6, -5.0, 0.0, 2.8, zt - 0.1, zt + 0.6))                           # ledger
    # strongbox and desk behind the counter
    inside.append(_strongbox(-ix + 5.0, iy - 3.0, F))
    inside.append(box(-4.0, 6.0, iy - 5.0, iy, F + 8.0 - tt, F + 8.0))                     # desk top
    for x in (-4.0, 4.8):
        inside.append(box(x, x + 1.2, iy - 5.0, iy, F - 0.1, F + 8.0))
    inside.append(box(-1.0, 2.6, iy - 4.0, iy - 1.0, F + 8.0 - 0.1, F + 8.6))              # papers
    inside.append(cyl(1.0, iy - 8.0, F - 0.1, 2.0, 5.2, config.seg(24)))                  # stool
    # seized crates in the east of the room
    inside.append(_crate(ix - 4.0, iy - 4.0, F - 0.1, 6.0, rot=0.0))
    inside.append(_crate(ix - 4.0, iy - 4.0, F - 0.1 + 5.1, 5.4, rot=12.0))
    inside.append(_crate(ix - 4.0, iy - 11.0, F - 0.1, 5.6, rot=-6.0))
    house = U([body] + inside).translate((0, dy, 0))

    # portico: platform with two steps, columns, entablature and pediment with the seal
    px, py0 = 13.0, yf - 11.0                                  # platform half-width, front edge
    plat = box(-px, px, py0, yf + 0.3, 0.0, fl)
    step = box(-px - 1.5, px + 1.5, py0 - 2.5, yf + 0.3, 0.0, (fl + SH) / 2 + 0.25)
    cuts = [box(x - 0.17, x + 0.17, py0 - 0.2, yf, fl - 0.3, fl + 1) for x in np.arange(-px + 4.33, px - 1, 4.33)]
    cuts += [box(-px - 0.2, px + 0.2, yf - 5.5 - 0.17, yf - 5.5 + 0.17, fl - 0.3, fl + 1)]
    plat = D(U([plat, step]), cuts)
    zE = 36.0
    ccy = yf - 7.5
    cols = [_column(s * 9.5, ccy, fl, zE) for s in (-1, 1)]
    eb = box(-px, px, py0 + 0.5, yf + 0.3, zE, zE + 3.4)                      # architrave and frieze
    cor = _hull(box(-px, px, py0 + 0.5, yf + 0.3, zE + 3.39, zE + 3.4),
                box(-px - 0.8, px + 0.8, py0 - 0.3, yf + 0.3, zE + 4.2, zE + 4.2))   # cornice, 45-degree under
    cor = cor + box(-px - 0.8, px + 0.8, py0 - 0.3, yf + 0.3, zE + 4.2, zE + 4.8)
    # pediment: stops short of the roof eave (2.6 mm overhang + clearance), so the roof seats freely
    yb = yf - 3.2
    ph = 7.5
    zp = zE + 4.8
    ped = prism([(-px - 0.8, zp), (px + 0.8, zp), (0.0, zp + ph)], py0 - 0.3, yb, A=np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float))
    tymp = prism([(-px + 1.6, zp + 0.8), (px - 1.6, zp + 0.8), (0.0, zp + ph - 1.6)], py0 - 1.0, py0 + 0.5,
                 A=np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float))
    ped = D(ped, [tymp])
    # seal in the tympanum: relief on the recessed face (plane XZ)
    seal = _seal_relief(-0.4, 0.4, 0.0, 0.0)          # built in plane YZ, turned to face -Y
    seal = seal.rotate((0, 0, 90)).translate((0, py0 + 0.5, zp + 2.8))
    if not config.FDM:      # guttae / dentils under the cornice
        cor = D(cor, [box(x - 0.4, x + 0.4, py0 - 0.4, py0 + 0.1, zE + 3.5, zE + 4.0) for x in np.arange(-px + 1.0, px, 1.6)])
    portico = U([plat] + cols + [eb, cor, ped, seal])

    # forecourt plate with flag joints, and the seized goods
    hx = G - 0.2
    plate = bevel_plate(-hx, hx, -hx, hx, SH)
    pj = []
    for k, y in enumerate(np.arange(-hx + 5.0, hx - 1.0, 5.0)):
        pj.append(box(-hx, hx, y - 0.17, y + 0.17, SH - 0.3, SH + 1))
        for x in np.arange(-hx + 3.0 + (k % 2) * 3.0, hx - 1.0, 6.0):
            pj.append(box(x - 0.17, x + 0.17, y - 5.0, y, SH - 0.3, SH + 1))
    plate = D(plate, pj)
    # west: a stack of three crates; east: a pyramid of three barrels on their sides
    goods = [_crate(-20.0, -20.5, SH - 0.1, 6.6, rot=4.0), _crate(-20.0, -13.8, SH - 0.1, 6.6, rot=-3.0),
             _crate(-20.0, -17.1, SH - 0.1 + 6.6 * 0.85, 6.0, rot=10.0),
             _lying_barrel(20.3, -21.5, SH), _lying_barrel(20.3, -15.1, SH),
             _lying_barrel(20.3, -18.3, SH + 5.0, r=3.0, h=8.0)]
    goods = U(goods)
    roof, _ = gable_roof(w, d, hw, np.random.default_rng(seed + 1), pitch=40, kind="slate", gable="stone",
                         chimney=(w / 2 - T - 5.0, 4.0, 5.0))
    return {"house": U([plate, portico, house, goods]), "roof": roof.translate((0, dy, 0))}


coast_customs_house.open_view = (("roof",),)
coast_customs_house.open_el = 72.0


# ------------------------------------------------------------------ Ropewalk (#266)
def _stake_head(x, z0, z_top):
    """Stake head along the walk: a post with a crossbar (45-degree braces under its arms) carrying
    the strands, with pegs between the strands."""
    pw = fdm_min(1.6, 1.6) / 2
    parts = [box(x - pw, x + pw, -pw, pw, z0 - 0.1, z_top - 1.5),
             box(x - 0.7, x + 0.7, -3.6, 3.6, z_top - 1.5, z_top),
             _hull(box(x - 0.7, x + 0.7, -pw, pw, z_top - 5.0, z_top - 4.99), box(x - 0.7, x + 0.7, -3.4, 3.4, z_top - 1.5, z_top - 1.49)),
             box(x - 1.6, x + 1.6, -1.6, 1.6, z0 - 0.1, z0 + 0.8)]
    pin = fdm_min(0.8, 1.0) / 2
    for y in (-1.2, 1.2):
        parts.append(box(x - pin, x + pin, y - pin, y + pin, z_top - 0.1, z_top + 1.3))
    return U(parts)


def _spinning_wheel(xc, F):
    """Great wheel turned by a crank: a spoked rim (axle along Y) between two uprights on a sole
    frame, and the whirl head east of it - a board on two posts with three hooks pointing down the
    walk. Returns (part, hook tips [(x, y, z)])."""
    R = 7.4
    zc = F + R + 0.9
    rw = fdm_min(1.2, 1.4)
    sg = config.seg(48)
    rim = cyl_y(xc, zc, R, -rw / 2, rw / 2, sg) - cyl_y(xc, zc, R - rw, -1, 1, sg)
    if not config.FDM:      # groove for the band
        rim = rim - (cyl_y(xc, zc, R + 1, -0.2, 0.2, sg) - cyl_y(xc, zc, R - 0.35, -1, 1, sg))
    sr = config.r_haft(0.5)
    spokes = [rod((xc, 0, zc), (xc + (R - 0.5) * math.cos(a), 0, zc + (R - 0.5) * math.sin(a)), sr, config.seg(12))
              for a in np.radians(np.arange(0, 360, 45))]
    hub = cyl_y(xc, zc, 1.4, -1.4, 1.4, config.seg(24))
    axle = cyl_y(xc, zc, 0.7 if not config.FDM else 0.8, -3.6, 3.6, config.seg(16))
    parts = [rim, hub, axle] + spokes
    pw = fdm_min(1.2, 1.3) / 2
    for y in (-2.4, 2.4):
        parts.append(_hull(box(xc - 3.0, xc + 3.0, y - pw, y + pw, F - 0.1, F + 1.0), box(xc - 0.8, xc + 0.8, y - pw, y + pw, zc + 0.8, zc + 1.6)))
    parts.append(box(xc - 4.0, xc + 4.0, -3.0, 3.0, F - 0.1, F + 0.8))                        # sole frame
    # crank on the -Y end of the axle
    parts.append(box(xc - 0.5, xc + 0.5, -4.1, -3.3, zc - 0.5, zc + 3.4))
    parts.append(cyl_y(xc, zc + 3.0, 0.55 if not config.FDM else 0.6, -6.2, -3.6, config.seg(12)))
    # whirl head
    xh = xc + 10.0
    zh = F + 14.0
    parts.append(box(xh - 0.8, xh + 0.8, -4.2, 4.2, zh - 2.4, zh + 2.4))                      # head board
    for y in (-3.4, 3.4):
        parts.append(box(xh - 0.8, xh + 0.8, y - 0.8, y + 0.8, F - 0.1, zh - 2.3))           # posts
        parts.append(_hull(box(xh - 2.4, xh + 2.4, y - 0.8, y + 0.8, F - 0.1, F + 0.6), box(xh - 0.8, xh + 0.8, y - 0.8, y + 0.8, F + 2.2, F + 2.3)))
    tips = []
    hr = config.r_haft(0.45)
    for y in (-2.4, 0.0, 2.4):
        parts.append(rod((xh - 1.0, y, zh), (xh + 2.6, y, zh), hr, config.seg(12)))         # whirl spindle
        parts.append(cyl_x(y, zh, 1.0, xh + 0.7, xh + 1.5, config.seg(16)))                  # whirl pulley
        parts.append(rod((xh + 2.6, y, zh), (xh + 2.6, y, zh + 1.1), hr, config.seg(12)))     # hook
        tips.append((xh + 2.6, y, zh))
    # band from the wheel rim over the whirls
    br = config.r_haft(0.45)
    parts.append(rod((xc + 0.6, 0, zc + R - 0.3), (xh - 0.6, 0, zh + 1.9), br, config.seg(12)))
    parts.append(rod((xc + 0.6, 0, zc - R + 0.6), (xh - 0.6, 0, zh - 1.9), br, config.seg(12)))
    return U(parts), tips


def _top_and_sledge(xt, xs, F, z):
    """Laying top (a grooved cone along X with a downward handle) where the strands meet, the laid
    rope running on to the hook of a weighted sledge. Returns (part, top entry points per strand)."""
    sg = config.seg(32)
    top = Manifold.cylinder(4.2, 2.4, 1.1, sg).rotate((0, 90, 0)).translate((xt, 0, z))
    if not config.FDM:
        top = D(top, [box(xt - 0.1, xt + 3.2, -0.22, 0.22, 0.6, 3.0).rotate((a, 0, 0)).translate((0, 0, z))
                      for a in (0.0, 120.0, 240.0)])
    handle = rod((xt + 1.4, 0, z - 1.6), (xt + 1.0, 0, F - 0.1), config.r_haft(0.6), config.seg(12))
    foot = box(xt - 0.4, xt + 2.8, -1.4, 1.4, F - 0.1, F + 0.8)
    lr = fdm_pick(0.75, 0.8)
    rope = rod((xt + 3.8, 0, z), (xs - 1.6, 0, z), lr, config.seg(16))
    # sledge: plank body on runners with stones for weight and a hook post
    sl = [box(xs - 4.0, xs + 4.0, -3.4, 3.4, F + 0.6, F + 2.2)]
    for y in (-2.8, 2.8):
        sl.append(_hull(box(xs - 4.0, xs + 4.6, y - 0.6, y + 0.6, F - 0.1, F + 0.7), box(xs - 4.0, xs + 5.4, y - 0.6, y + 0.6, F + 2.1, F + 2.2)))
    s = Manifold.sphere(1.0, config.seg(16))
    for (sx, sy, sr) in ((1.6, -1.6, 1.4), (2.0, 1.4, 1.2), (0.0, 0.3, 1.1)):
        sl.append(s.scale((sr * 1.2, sr, sr * 0.8)).translate((xs + sx, sy, F + 2.4)))
    sl.append(box(xs - 2.6, xs - 1.0, -0.8, 0.8, F + 2.1, z + 2.0))                          # hook post
    sl.append(rod((xs - 1.8, 0, z), (xs - 1.0, 0, z), lr, config.seg(12)))
    return U([top, handle, foot, rope] + sl)


def _hackle_bench(x0, x1, yw, z, rng, h=5.0, d=3.0):
    """Hackling bench against the wall y = yw (toward -y): a plank bench on two slab ends with a
    hackle block - a board set with rows of iron pins (a grooved block in FDM) - and a heap of combed
    hemp at the other end."""
    st = fdm_pick(0.9, 1.2)
    ya = yw - d
    seat = box(x0, x1, ya, yw + 0.01, z + h - st, z + h)
    ends = [box(x, x + fdm_pick(1.0, 1.3), ya + 0.3, yw + 0.01, z - 0.1, z + h - st + 0.01) for x in (x0 + 0.6, x1 - 1.9)]
    bx0, bx1 = x0 + 1.0, x0 + 4.0
    block = box(bx0, bx1, ya + 0.4, yw - 0.4, z + h - 0.01, z + h + 1.0)
    zt = z + h + 1.0
    if config.FDM:
        block = D(block, [box(xx - 0.25, xx + 0.25, ya, yw, zt - 0.4, zt + 1) for xx in np.arange(bx0 + 0.7, bx1 - 0.4, 0.8)])
        pins = []
    else:
        pins = [cyl(xx, yy, zt - 0.05, 0.3, 1.6, config.seg(8), r2=0.12) for xx in np.arange(bx0 + 0.5, bx1 - 0.3, 0.75)
                for yy in np.arange(ya + 0.9, yw - 0.7, 0.75)]
    heap = Manifold.sphere(1.0, config.seg(20)).scale((2.2, 1.2, 0.9)).translate((x1 - 3.0, yw - d / 2, z + h - 0.2))
    return U([seat, block, heap] + ends + pins)


def _tar_hearth(x, y, z):
    """Tar kettle on a low brick hearth: a block with a firebox mouth, embers, and a round kettle
    with a dished tar surface."""
    sg = config.seg(32)
    hearth = box(x - 2.6, x + 2.6, y - 2.6, y + 2.6, z - 0.1, z + 3.0)
    hearth = D(hearth, [box(x - 1.2, x + 1.2, y - 3.0, y - 1.0, z + 0.4, z + 2.0)])
    embers = [Manifold.sphere(0.5, config.seg(12)).translate((x + dx, y - 1.6, z + 0.6)) for dx in (-0.6, 0.6)]
    kettle = cyl(x, y, z + 2.99, 2.1, 2.6, sg, r2=2.3) - cyl(x, y, z + 4.6, 1.6, 2, sg)
    tar = cyl(x, y, z + 4.5, 1.65, 0.6, sg)
    lip = cyl(x, y, z + 5.39, 2.4, 0.4, sg) - cyl(x, y, z + 5.0, 1.9, 2, sg)
    return U([hearth, kettle, tar, lip] + embers)


def _hank_rail(x0, x1, yw, z):
    """Peg rail on the wall y = yw (toward -y) with hanks of hemp yarn hanging from its pegs: each
    hank a folded skein, narrow at the peg and full below, twisted at the bottom."""
    rail = box(x0, x1, yw - fdm_pick(0.9, 1.2), yw + 0.01, z, z + 1.2)
    ht = fdm_pick(1.2, 1.5)
    parts = [rail]
    for xc in np.arange(x0 + 1.5, x1 - 1.0, 2.6):
        parts.append(box(xc - 0.4, xc + 0.4, yw - 2.0, yw, z + 0.2, z + 1.0))
        parts.append(Manifold.batch_hull([box(xc - 0.5, xc + 0.5, yw - ht, yw + 0.01, z + 0.2, z + 0.6),
                                          box(xc - 1.0, xc + 1.0, yw - ht - 0.3, yw + 0.01, z - 5.0, z - 4.0),
                                          box(xc - 0.4, xc + 0.4, yw - ht, yw + 0.01, z - 7.0, z - 6.9)]))
    return U(parts)


def coast_ropewalk(seed=266):
    """Ropewalk, 4x1. A long, low tarred clapboard shed on a shingle strip, open along its front in four
    wide bays, with a door in each gable end and small windows high in the back wall. At the west end
    a great spinning wheel with a crank drives a whirl head of three hooks by a band; three strands
    run the length of the walk over three stake heads (crossbars with pegs and braced arms) into a
    laying top, and the laid rope runs on to a sledge weighted with stones by the east door. Along the
    back wall: a hackling bench with a pinned hackle block and combed hemp, a tar kettle on a brick
    hearth, and hanks of hemp yarn on two peg rails. Outside:
    a hemp bale and a coil at the west end, two coils and a lobster pot at the east end. Pieces: shed
    and two removable 40-degree tarred-shingle roof sections (west and east)."""
    rng = np.random.default_rng(seed)
    w, d, hw = 88.0, 19.0, 35.0
    F = FLOOR
    bay = lambda u: {"kind": "door", "u": u, "z0": F, "w": 15.0, "h": 30.0}
    hi = lambda u: {"kind": "window", "u": u, "z0": 22.0, "w": 7.0, "h": 6.0, "shutters": False}
    faces = {"front": [bay(-28.0), bay(-9.0), bay(9.0), bay(28.0)],
             "back": [hi(-30.0), hi(-10.0), hi(10.0), hi(30.0)],
             "left": [{"kind": "door", "u": 0.0, "z0": F, "w": 11.0, "h": 30.0}],
             "right": [{"kind": "door", "u": 0.0, "z0": F, "w": 11.0, "h": 30.0}]}
    body = walls(w, d, hw, faces, "plank", rng, plinth=4.0) - floorboards(w, d, F, pitch=3.0)
    ix = w / 2 - T
    wheel, tips = _spinning_wheel(-ix + 8.6, F)
    zs = F + 14.0
    stakes = [-6.0, 10.0, 24.0]
    xt, xs = 28.0, ix - 5.4
    lay = _top_and_sledge(xt, xs, F, zs)
    parts = [body, wheel, lay] + [_stake_head(x, F, zs - 0.35) for x in stakes]
    rr = config.r_haft(0.45)
    for k, (tx, ty, tz) in enumerate(tips):
        pts = [(tx, ty, tz)] + [(x, ty, zs) for x in stakes] + [(xt - 0.2, ty * 0.75, zs)]
        for a, b in zip(pts[:-1], pts[1:]):
            sag = 0.0 if abs(a[0] - b[0]) < 8.0 else 0.6
            parts.append(_rope(a, b, sag, rr, step=3.0))
    # a coil of finished rope on the floor by the sledge
    parts.append(_coil(ix - 12.5, 4.2, F - 0.1, 2.6, turns=3))
    # a hackling bench and a heap of combed hemp, a tar kettle on a brick hearth, hanks of yarn on the back wall
    iy = d / 2 - T
    parts.append(_hackle_bench(-22.0, -14.0, iy, F, rng))
    parts.append(_tar_hearth(-10.0, iy - 2.6, F))
    for x0, x1 in ((-4.0, 4.0), (16.0, 22.0)):
        parts.append(_hank_rail(x0, x1, iy, F + 17.0))
    shed = U(parts)
    # outside at the ends
    hx, hy = 2 * G - 0.2, 0.5 * G - 0.2
    yard = [_bale(-hx + 0.8, -w / 2 - 1.2, -8.0, -1.0, SH - 0.1, 5.0), _coil(-w / 2 - 3.6, 5.4, SH - 0.1, 2.6, turns=3),
            _coil(w / 2 + 3.4, -6.8, SH - 0.1, 2.7, turns=3), _coil(w / 2 + 3.4, -6.8, SH - 0.1 + 1.75, 2.1, turns=2),
            lobster_pot(5.6, 4.2, 4.0).rotate((0, 0, 90)).translate((w / 2 + 3.4, 6.6, SH - 0.1))]
    yard = U(yard)
    keep = U([box(-w / 2 - 1, w / 2 + 1, -d / 2 - 1.2, d / 2 + 1.2, -1, 80), yard,
              box(-hx, -w / 2, -9.0, 9.0, -1, 30), box(w / 2, hx, -10.0, 10.0, -1, 30)])
    plate = shingle_plate(hx, hy, rng, keep)
    roof, _ = gable_roof(w, d, hw, np.random.default_rng(seed + 1), pitch=40, kind="shingle", gable="plank",
                         oe=2.0, og=1.6)
    gap = 0.2
    big = 200.0
    roof_w = roof ^ box(-big, -gap / 2, -big, big, -big, big)
    roof_e = roof ^ box(gap / 2, big, -big, big, -big, big)
    return {"shed": U([plate, shed, yard]), "roof_w": roof_w, "roof_e": roof_e}


coast_ropewalk.open_view = (("roof_w", "roof_e"), ("roof_e",))
coast_ropewalk.open_el = 65.0


COAST_TRADE = {
    "coast_chandlery": ("Chandlery", (2, 2), coast_chandlery),
    "coast_customs_house": ("Customs House", (2, 2), coast_customs_house),
    "coast_ropewalk": ("Ropewalk", (4, 1), coast_ropewalk),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/coast_trade.py",
#  "items": [
#   {"id": "village:coast_chandlery", "name": "Chandlery", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/coast_chandlery.jpg", "function": "coast_chandlery",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_customs_house", "name": "Customs House", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/coast_customs_house.jpg", "function": "coast_customs_house",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_ropewalk", "name": "Ropewalk", "kind": "building", "grid_w": 4, "grid_h": 1, "preview": "dnd-minis/previews/village/coast_ropewalk.jpg", "function": "coast_ropewalk",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}}
#  ]}
# ///

"""Desert Oasis Town (#272): Fortified Tower House (#284, `desert_kasbah_tower`, 2x2), built on the shared
desert kit (village/desert_kit.py, #466).

A tall mud-brick tower house whose walls lean inwards as they rise (34 mm square at the sand, 29.2 mm at
the 74 mm wall top), with an engaged square turret on each corner that tapers faster than the walls and
rises 12 mm above them. The upper storey and the turret heads carry recessed brick patterns: a band of
lozenges with a saw-tooth course above it on each wall, columns of lozenges and blind pointed niches on
the turrets. Small windows with palm-log lintels, palm-trunk beam ends at the upper floor, patches of
bare brick, and a 31 mm pointed doorway at the front.

Three prints: base (sand plate and ground storey, open at the top), upper (the upper storey with its own
floor, which locates on a lip round the ground-storey wall top) and roof (flat walkable roof with a
stepped parapet, a hatch and the crenellated turret heads; it locates on a lip round the upper wall top).
Every lid prints flat on its underside; the lip grooves have 45-degree peaked roofs.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.desert_kit import (FR, PH, basket, batter_xf, brick_patches, cushion, frustum_rr, hatch, heap, jar, lip,
                                lip_gap, low_table, open_sack, palm_lintel, pebbles, rbox, rug, rug_stack, sand_plate,
                                shelf, vigas, wall_lamp, wall_rug)
from village.stilts import ladder
from village.vkit import G, T, D, U, box, cyl, opening_cut, opening_dress, prism, rod

FL = 1.6                       # ground floor slab thickness
FLU = 3.2                      # upper floor slab: thick enough to keep the lip groove in its underside closed
HB, HT = 17.0, 14.6            # outer half-size at the plate and at the wall top
ZT = 74.0                      # wall top (roof split)
Z1 = 40.0                      # storey split (base | upper)
K = (HB - HT) / (ZT - PH)      # wall batter, mm per mm
TT0, TT1 = 5.4, 4.2            # turret half-size at the plate and at the turret top
ZTT = 86.0                     # turret top
KT = (TT0 - TT1) / (ZTT - PH)  # turret's own batter
TOFF = 0.8                     # turret centre sits this far inside the wall's outer corner line
AXZ = np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float)     # prism (u, z) profile extruded along y


def _h(z):
    return HB - K * (z - PH)


def _tc(z):
    """Turret centre offset from the axis (both x and y) at height z."""
    return _h(z) - TOFF


def _tt(z):
    return TT0 - KT * (z - PH)


def _wall_xf(m, turn):
    return batter_xf(m, HB, K, PH, turn)


def _turret_xf(m, sx, sy, turn, zm):
    """Place a face-local part on the exposed face `turn` of the turret at corner (sx, sy); u = 0 is
    the turret's centre line at height zm."""
    du = {0: sx, 90: sy, 180: -sx, 270: -sy}[turn] * _tc(zm)
    return batter_xf(m.translate((du, 0, 0)), _tc(PH) + TT0, K + KT, PH, turn)


def _turret_faces(sx, sy):
    return [t for t, ok in ((0, sy < 0), (90, sx > 0), (180, sy > 0), (270, sx < 0)) if ok]


def _turret(sx, sy, z0, z1):
    """Solid turret shaft at corner (sx, sy) between z0 and z1."""
    def sec(z):
        c, t = _tc(z), _tt(z)
        return rbox(sx * c - t, sx * c + t, sy * c - t, sy * c + t, z, z + 0.01, 1.0)
    return Manifold.batch_hull([sec(z0), sec(z1 - 0.01)])


# ------------------------------------------------------------------ recessed brick patterns (face-local cuts)
def _depth():
    return fdm_pick(0.7, 0.9)


def _diamond(u, zc, a):
    d = _depth()
    return prism([(u - a, zc), (u, zc - a), (u + a, zc), (u, zc + a)], -1.0, d, A=AXZ)


def _teeth(u0, u1, z0, hgt, pitch):
    """Saw-tooth course: upward triangles recessed between u0 and u1, base on z0."""
    d = _depth()
    out = []
    n = max(1, int((u1 - u0) // pitch))
    w = (u1 - u0) / n
    for k in range(n):
        a = u0 + k * w
        out.append(prism([(a + 0.35, z0), (a + w - 0.35, z0), (a + w / 2, z0 + hgt)], -1.0, d, A=AXZ))
    return U(out)


def _fillet(u0, u1, z):
    """Recessed horizontal line bounding a pattern band."""
    hw = fdm_pick(0.35, 0.5)
    return box(u0, u1, -1.0, _depth(), z - hw, z + hw)


def _niche(u, z0, w, h):
    """Blind pointed niche: a rectangle under a 45-degree pointed head."""
    d = _depth()
    return prism([(u - w / 2, z0), (u + w / 2, z0), (u + w / 2, z0 + h - w / 2), (u, z0 + h), (u - w / 2, z0 + h - w / 2)],
                 -1.0, d, A=AXZ)


def _wall_band(half_u):
    """Upper-storey wall band between the turrets: fillets at 59 and 70.4, a row of lozenges and a
    saw-tooth course above it."""
    a, pitch = fdm_pick((1.5, 3.8), (1.5, 4.2))
    n = int((2 * half_u) // pitch)
    us = [(-(n - 1) / 2 + k) * pitch for k in range(n)]
    cuts = [_fillet(-half_u, half_u, 59.0), _fillet(-half_u, half_u, 70.4)]
    cuts += [_diamond(u, 62.0, a) for u in us]
    cuts.append(_teeth(-half_u, half_u, 64.6, 2.6, pitch))
    cuts += [_diamond(u + pitch / 2, 68.4, 0.9 if not config.FDM else 1.1) for u in us[:-1]]
    return U(cuts)


def _turret_band_upper():
    """Turret face on the upper storey: a column of three lozenges and a blind niche above."""
    a = 1.4
    cuts = [_diamond(0.0, z, a) for z in (50.0, 54.0, 58.0)]
    cuts.append(_niche(0.0, 61.5, 3.0, 8.4))
    cuts += [_fillet(-3.2, 3.2, 47.4), _fillet(-3.2, 3.2, 71.6)]
    return U(cuts)


def _turret_band_head():
    """Turret head (roof piece): saw-tooth course and an arrow slit."""
    cuts = [_teeth(-3.0, 3.0, 76.6, 2.2, 3.0)]
    sw = fdm_pick(0.9, 1.2)
    cuts.append(box(-sw / 2, sw / 2, -1.0, 2.0, 79.6, 84.0))
    return U(cuts)


# ------------------------------------------------------------------ openings
def _window(u, z0, w=2.8, h=4.6):
    """Small window: (cut, dressing) face-local - a palm-log lintel and a sill."""
    o = {"kind": "window", "u": u, "z0": z0, "w": w, "h": h}
    cut = box(u - w / 2, u + w / 2, -3.0, T + 3.0, z0, z0 + h)
    sill = box(u - w / 2 - 0.9, u + w / 2 + 0.9, -1.0, 0.6, z0 - 1.0, z0)
    lint = palm_lintel(u, z0 + h + 1.7, w - 3.0, None)
    return cut, U([sill, lint])


def _faces(rng, z0, z1, storey):
    """Openings, beam ends, brick patches and pattern cuts for one storey: (adds, cuts), world coords."""
    adds, cuts = [], []
    for turn in (0, 90, 180, 270):
        a, c = [], []
        avoid = []
        if storey == 0:
            if turn == 0:
                o = {"kind": "pointed_door", "u": 0.0, "z0": PH + FL, "w": 10.0, "h": 31.0}
                c.append(opening_cut(o))
                a += [opening_dress(o, "adobe"), box(-6.4, 6.4, -1.8, 0.5, PH - 0.1, PH + FL)]
                avoid.append((-7.5, 7.5, 0, PH + FL + 34.0))
            else:
                wc, wa = _window(-3.0 if turn != 180 else 4.0, 22.0)
                c.append(wc)
                a.append(wa)
                avoid.append((-6.5, 7.5, 19.0, 30.0))
            a.append(brick_patches(18.0, PH + 4.0, z1 - 4.0, rng, n=2, avoid=avoid))
        else:
            for u in (-4.6, 4.6):
                wc, wa = _window(u, 47.0)
                c.append(wc)
                a.append(wa)
            a.append(vigas((-7.5, 0.0, 7.5), Z1 + FLU + 1.6, 1.8))
            c.append(_wall_band(8.4))
        adds += [_wall_xf(m, turn) for m in a]
        cuts += [_wall_xf(m, turn) for m in c]
    return adds, cuts


def _cavity(z0, z1):
    return frustum_rr(_h(z0) - T, _h(z1) - T, 0.4, 0.4, z0, z1)


def _shell(z0, z1):
    """Wall shell (main body and turrets) between z0 and z1, before the cavity is cut."""
    body = frustum_rr(_h(z0), _h(z1), 1.6 - 0.6 * (z0 - PH) / (ZT - PH), 1.6 - 0.6 * (z1 - PH) / (ZT - PH), z0, z1)
    return U([body] + [_turret(sx, sy, z0, z1) for sx in (-1, 1) for sy in (-1, 1)])


# ------------------------------------------------------------------ pieces
def _base(rng):
    plate = sand_plate(-G + 0.2, G - 0.2, -G + 0.2, G - 0.2, rng, keep=[(0.0, 0.0, 23.5)],
                       rip_boxes=[(-24.6, 24.6, -24.6, -20.6), (-24.6, 24.6, 20.6, 24.6),
                                  (-24.6, -20.6, -20.0, 20.0), (20.6, 24.6, -20.0, 20.0)])
    peb = pebbles([(-24.0, -12.0, -24.0, -21.0, PH), (12.0, 24.0, -24.0, -21.0, PH), (-24.0, 24.0, 21.0, 24.0, PH)], rng, 10)
    shell = _shell(PH - 0.3, Z1)
    ih = _h(Z1) - T
    lipm = lip(-ih, ih, -ih, ih, Z1)
    adds, cuts = _faces(rng, PH, Z1, 0)
    tower = D(U([shell] + adds), cuts + [_cavity(PH + FL, Z1 + 1.0)])
    tower = U([tower, lipm])
    # ground-storey stores: jars, sacks, a grain heap and a ladder up to the hatch in the upper floor
    F = PH + FL
    ih0 = _h(F) - T
    inside = [jar(-ih0 + 5.0, ih0 - 6.0, F, 2.4, 6.4), jar(-ih0 + 4.6, ih0 - 11.0, F, 2.0, 5.4, handle=True),
              jar(-ih0 + 9.6, ih0 - 4.2, F, 2.2, 6.0),
              open_sack(ih0 - 5.6, -ih0 + 9.0, F), open_sack(ih0 - 5.0, -ih0 + 13.4, F, r=1.7, h=3.2),
              heap(-ih0 + 6.0, -ih0 + 10.0, F - 0.1, 3.2, 2.2)]
    hx, hy = _hatch_xy()
    inside.append(ladder((hx, hy - 6.0, F - 0.1), (hx, hy + 0.6, Z1 - 0.8), 4.6, rungs=8, extend=0.0))
    # wall shelf of pots on the back wall (placed on the wall face at the cleat foot: the batter
    # carries the wall inward above it, so the shelf stays let in), a hand quern, a filled basket
    zs = F + 14.0
    yb = _h(zs - 3.0) - T
    inside.append(shelf(-12.0, -2.0, yb, zs, sgn=-1, d=2.8))
    inside += [jar(x, yb - 1.4, zs + 0.9, 0.9, 2.2) for x in (-10.6, -8.0, -5.4, -3.2)]
    inside.append(_quern(10.4, 10.2, F))
    inside.append(basket(1.6, 11.4, F - 0.1, r=2.0, h=2.0))
    # the door leaf, swung in against the left jamb
    lt = fdm_pick(1.0, 1.3)
    yi = -ih0
    leaf = box(-5.5, -5.0 + lt, yi - 0.6, yi + 9.0, F - 0.1, F + 24.0)
    leaf = D(leaf, [box(-5.0 + lt - 0.01, -5.0 + lt + 0.5, y, y + fdm_pick(0.3, 0.45), F + 0.5, F + 23.5)
                    for y in np.arange(yi + 1.9, yi + 8.5, 2.2)])
    inside.append(leaf)
    return U([plate, peb, tower] + inside)


def _quern(x, y, z, r=2.4):
    """Hand quern: a lower millstone on a low block, an upper stone with an eye and an upright
    handle peg."""
    sg = config.seg(32)
    hr = fdm_pick(0.4, 0.55)
    return U([cyl(x, y, z - 0.1, r + 0.4, 1.6, sg), cyl(x, y, z + 1.49, r, 1.2, sg),
              cyl(x, y, z + 2.68, r, 1.2, sg) - cyl(x, y, z + 3.2, 0.6, 1, config.seg(16)),
              cyl(x + r - 0.7, y, z + 3.87, hr, 2.2, config.seg(12))])


def _hatch_xy():
    return 6.0, 5.4


def _upper(rng):
    shell = _shell(Z1, ZT)
    ihb = _h(Z1) - T
    iht = _h(ZT) - T
    groove = lip(-ihb, ihb, -ihb, ihb, Z1, grow=lip_gap())
    hx, hy = _hatch_xy()
    hole = box(hx - 3.0, hx + 3.0, hy - 3.6, hy + 3.6, Z1 - 1.0, Z1 + FLU + 1.0)
    adds, cuts = _faces(rng, Z1, ZT, 1)
    tcuts = []
    for sx in (-1, 1):
        for sy in (-1, 1):
            for turn in _turret_faces(sx, sy):
                tcuts.append(_turret_xf(_turret_band_upper(), sx, sy, turn, 60.0))
    tower = D(U([shell] + adds), cuts + tcuts + [_cavity(Z1 + FLU, ZT + 1.0), groove, hole])
    lipm = lip(-iht, iht, -iht, iht, ZT)
    # hatch rim on the upper floor round the ladder hole
    F = Z1 + FLU
    rim = box(hx - 4.0, hx + 4.0, hy - 4.6, hy + 4.6, F - 0.1, F + 0.6) - box(hx - 3.0, hx + 3.0, hy - 3.6, hy + 3.6, F - 1, F + 2)
    ih = _h(F) - T
    inside = [rim, rug(-ih + 2.0, 2.0, -ih + 3.0, ih - 9.0, F),
              cushion(-ih + 4.6, -2.0, F + 0.6, sx=6.0, sy=3.6), cushion(-6.0, -ih + 5.4, F + 0.6, sx=3.6, sy=5.0, rot=90.0),
              low_table(-5.0, -2.0, F + 0.6, r=2.8, h=3.0),
              jar(ih - 4.0, -ih + 4.6, F, 1.8, 5.0, handle=True)]
    # tea tray on the low table: tray, pot with a lid knob and spout, three cups
    zt = F + 3.6
    cr, ch = fdm_pick(0.45, 0.6), fdm_pick(0.7, 0.9)
    inside += [cyl(-5.0, -2.0, zt - 0.01, 2.1, 0.4, config.seg(32)),
               Manifold.sphere(0.9, config.seg(16)).scale((1.0, 1.0, 0.85)).translate((-5.4, -2.3, zt + 1.1)),
               cyl(-5.4, -2.3, zt + 1.7, 0.35 if not config.FDM else 0.5, 0.6, config.seg(12)),
               rod((-4.7, -2.3, zt + 0.9), (-3.9, -2.3, zt + 1.6), fdm_pick(0.3, 0.45), config.seg(12))]
    inside += [cyl(-5.0 + dx, -2.0 + dy, zt + 0.39, cr, ch, config.seg(12)) for dx, dy in ((0.9, 0.9), (-0.6, 1.1), (1.1, -0.8))]
    # a wall rug on the back wall and a lamp on the front wall, both between the windows
    yb = _h(F + 4.0) - T
    inside.append(wall_rug(0.0, yb, F + 4.0, 5.4, 9.0, sgn=-1))
    yf = -(_h(F + 6.0) - T)
    inside.append(wall_lamp(0.0, yf, F + 9.0, sgn=1, reach=3.0))
    # folded rugs stacked against the right wall, clear of the hatch rim
    inside.append(rug_stack(ih - 2.4, -2.2, F - 0.1, w=4.0, d=5.6, n=3))
    return U([tower, lipm] + inside)


def _roof(rng):
    z0 = ZT
    zs = z0 + FR
    hs = _h(zs)
    slab = Manifold.batch_hull([rbox(-_h(z0), _h(z0), -_h(z0), _h(z0), z0, z0 + 0.01, 1.0),
                                rbox(-hs, hs, -hs, hs, zs - 0.01, zs, 1.0)])
    zp = zs + 3.4
    hp = _h(zp)
    pt = fdm_pick(1.6, 2.0)
    outer = Manifold.batch_hull([rbox(-hs, hs, -hs, hs, zs - 0.1, zs - 0.09, 1.0), rbox(-hp, hp, -hp, hp, zp - 0.01, zp, 1.0)])
    par = outer - rbox(-hs + pt, hs - pt, -hs + pt, hs - pt, zs - 1, zp + 1, 0.6)
    # stepped merlons: two-step notches along each parapet run between the turrets
    notch = []
    for turn in (0, 90, 180, 270):
        for u in (-4.2, 0.0, 4.2):
            n = U([box(u - 1.1, u + 1.1, -30, 30, zp - 1.0, zp + 1), box(u - 0.5, u + 0.5, -30, 30, zp - 2.0, zp + 1)])
            notch.append(n.rotate((0, 0, turn)))
    par = D(par, [m ^ box(-30, 30, -30, -hs + pt + 0.2, zs, zp + 2) for m in notch[0:3]] +
            [m ^ box(hs - pt - 0.2, 30, -30, 30, zs, zp + 2) for m in notch[3:6]] +
            [m ^ box(-30, 30, hs - pt - 0.2, 30, zs, zp + 2) for m in notch[6:9]] +
            [m ^ box(-30, -hs + pt + 0.2, -30, 30, zs, zp + 2) for m in notch[9:12]])
    heads = []
    hcuts = []
    for sx in (-1, 1):
        for sy in (-1, 1):
            sh = _turret(sx, sy, z0, ZTT)
            c, t = _tc(ZTT), _tt(ZTT)
            cx, cy = sx * c, sy * c
            # crown: corner merlons, two steps high, round a sunken top
            crown = rbox(cx - t, cx + t, cy - t, cy + t, ZTT - 0.1, ZTT + 2.6, 0.8)
            crown = D(crown, [box(cx - t + 1.4, cx + t - 1.4, cy - t + 1.4, cy + t - 1.4, ZTT - 0.8, ZTT + 3),
                              box(cx - 1.0, cx + 1.0, cy - 10, cy + 10, ZTT + 1.0, ZTT + 3),
                              box(cx - 10, cx + 10, cy - 1.0, cy + 1.0, ZTT + 1.0, ZTT + 3)])
            heads += [sh, crown]
            for turn in _turret_faces(sx, sy):
                hcuts.append(_turret_xf(_turret_band_head(), sx, sy, turn, 80.0))
    iht = _h(ZT) - T
    groove = lip(-iht, iht, -iht, iht, ZT, grow=lip_gap())
    roof = D(U([slab, par] + heads), hcuts + [groove])
    # roof furniture: a hatch, two water jars and a drying mat of dates
    extras = [hatch(4.0, 3.0, zs, w=6.0, d=6.0), jar(-7.0, 7.0, zs, 1.8, 4.6), jar(-4.2, 8.2, zs, 1.5, 3.8, handle=True)]
    return U([roof] + extras)


def desert_kasbah_tower(seed=284):
    """Fortified tower house, 2x2, three prints: base (sand plate and ground storey with stores, a
    ladder, a door leaf, a shelf of pots, a quern and a basket), upper (upper storey with its floor, rug,
    cushions, table with a tea tray, wall rug, wall lamp and folded rugs) and roof (flat roof with a
    stepped parapet, a hatch and the four crenellated turret heads)."""
    rng = np.random.default_rng(seed)
    return {"base": _base(rng), "upper": _upper(rng), "roof": _roof(rng)}


desert_kasbah_tower.open_view = (("roof",), ("roof", "upper"))
desert_kasbah_tower.open_el = 62.0


DESERT_KASBAH = {
    "desert_kasbah_tower": ("Fortified Tower House", (2, 2), desert_kasbah_tower),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/desert_kasbah.py",
#  "items": [
#   {"id": "village:desert_kasbah_tower", "name": "Fortified Tower House", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/desert_kasbah_tower.jpg", "function": "desert_kasbah_tower",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}}
#  ]}
# ///

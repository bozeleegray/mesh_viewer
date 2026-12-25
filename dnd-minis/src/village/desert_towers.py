"""Desert Oasis Town (#272): Desert Watchtower (#292, `desert_watchtower`, 1x1) and Dovecote (#283,
`desert_dovecote`, 1x1), built on the shared desert kit (village/desert_kit.py, #466).

Both towers are battered: their walls lean inwards as they rise, and face details are placed with
desert_kit.batter_xf so they follow the lean. Each is a hollow mud-brick shell on a wind-rippled sand
plate, with a removable roof that locates on a lip round the wall top and prints flat on its
underside (45-degree flare, peaked groove ceiling).

Watchtower: a 20.4 mm square tower tapering to 16.4 mm at 58 mm, rounded adobe corners, palm-trunk
beam ends under the top, putlog holes, arrow slits and patches of bare brick; a 30 mm pointed door at
the back and a pole ladder up the front, tied to the wall, that rises through a well in the platform.
The platform lid corbels out at 45 degrees to the full 25.2 mm square; four stepped corner merlons
stand outside a 25.2 mm clear circle, so one 25 mm base stands on the deck between them.

Dovecote: a round tower tapering from 20.8 mm to 16.0 mm diameter at 50 mm on a plinth band, pierced
by five staggered rows of twelve pointed nest holes; rows 1, 3 and 5 sit on 45-degree perching
ledges, rows 2 and 4 have peg perches; a closed plank keeper's door (7 x 12 mm) in a framed pointed
recess. The roof lid flares out at 45 degrees to a crenellated parapet, with a small finialled dome in
the middle; five doves perch on the merlons and two on the roof.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.desert_kit import (PH, batter_xf, brick_patches, dome, frustum_rr, lip, lip_gap, pebbles, rbox,
                                ring_lip, sand_plate, vigas)
from village.stilts import ladder
from village.vkit import G, T, D, U, box, cyl, cyl_y, opening_cut, opening_dress, pointed_shape, rod

FL = 1.6                     # floor slab above the plate
HALF = G / 2


def _corners(z, a=9.8, b=10.8):
    return [(sx * a if sx > 0 else -b, sx * b if sx > 0 else -a, sy * a if sy > 0 else -b, sy * b if sy > 0 else -a, z)
            for sx in (-1, 1) for sy in (-1, 1)]


# ================================================================== #292 Desert Watchtower
WT_HB, WT_HT = 10.2, 8.2     # outer half-size at the plate and at the wall top
WT_RB, WT_RT = 1.6, 1.0      # corner radius at the plate and at the wall top
WT_ZT = 58.0                 # wall top
WT_K = (WT_HB - WT_HT) / (WT_ZT - PH)
WT_HP = 12.6                 # platform half-size
WT_CB = WT_HP - WT_HT        # 45-degree corbel height
WT_ZD = WT_ZT + WT_CB + 1.6  # deck top
WT_RIN = 12.6                # clear circle for a 25 mm base
WT_LAD = 1.5                 # ladder axis distance in front of the face
WT_LW = 5.2                  # ladder width between rail axes
WT_HOLE = (-3.9, 3.9, -13.0, -8.3)     # ladder well, open to the front edge


def _wt_h(z):
    return WT_HB - WT_K * (z - PH)


def _wt_xf(m, turn):
    return batter_xf(m, WT_HB, WT_K, PH, turn)


def _wt_lad_y(z):
    return -_wt_h(z) - WT_LAD


def _wt_faces(rng):
    adds, cuts = [], []
    pl = fdm_pick(1.0, 1.3)
    for turn in (0, 90, 180, 270):
        a, c = [], []
        avoid = []
        if turn == 0:
            avoid.append((-4.5, 4.5, 0, 99))
            us_v = (-4.6, 4.6)
        else:
            us_v = (-4.6, 0.0, 4.6)
        if turn == 180:
            o = {"kind": "pointed_door", "u": 0.0, "z0": PH + FL, "w": 9.0, "h": 30.0}
            c.append(opening_cut(o))
            a += [opening_dress(o, "adobe"), box(-5.6, 5.6, -1.6, 0.5, PH - 0.1, PH + FL)]
            avoid.append((-6.5, 6.5, 0, PH + FL + 33.0))
            zs = 46.0
        else:
            zs = 34.0 if turn in (90, 270) else None
        if zs is not None:
            o = {"kind": "slit", "u": 0.0, "z0": zs, "w": fdm_pick(1.4, 1.6), "h": 7.0}
            c.append(opening_cut(o))
            a.append(box(-1.8, 1.8, -1.0, 0.5, zs - 1.0, zs))
            avoid.append((-2.5, 2.5, zs - 2.5, zs + 9.0))
        a.append(brick_patches(14.0, PH + 5.0, WT_ZT - 7.0, rng, n=2, avoid=avoid))
        a.append(vigas(us_v, WT_ZT - 2.6, 2.0))
        for i, z in enumerate((13.0, 25.0, 37.0, 49.0)):
            for u in ((-4.0, 4.0) if i % 2 == 0 else (-1.6, 1.6)):
                if turn == 180 and z < PH + FL + 33.0:
                    continue
                if zs is not None and abs(u) < 3.0 and zs - 3.0 < z < zs + 9.0:
                    continue
                c.append(box(u - pl / 2, u + pl / 2, -1.0, 0.9, z, z + pl))
        adds += [_wt_xf(m, turn) for m in a]
        cuts += [_wt_xf(m, turn) for m in c]
    return adds, cuts


def _wt_shield():
    """Hide shield on the left face with two crossed spears behind it."""
    u, z = 0.0, 20.0
    rs = fdm_pick(0.5, 0.65)
    rt = fdm_pick(0.35, 0.6)
    a = [cyl_y(u, z, 3.0, -1.1, 0.3, config.seg(40)),
         cyl_y(u, z, 2.3, -1.4, -0.9, config.seg(40)),
         Manifold.sphere(0.9, config.seg(16)).scale((1, 0.7, 1)).translate((u, -1.5, z))]
    for s in (-1, 1):
        p0, p1 = (u - s * 5.0, -rs + 0.25, z - 5.0), (u + s * 4.4, -rs + 0.25, z + 4.4)
        a.append(rod(p0, p1, rs, config.seg(12)))
        tip = (u + s * 6.0, -rs + 0.25, z + 6.0)
        a.append(Manifold.batch_hull([Manifold.sphere(rs + 0.35, config.seg(12)).translate(p1),
                                      Manifold.sphere(rt, config.seg(10)).translate(tip)]))
    return _wt_xf(U(a), 270)


def _wt_waterskin():
    """Goatskin water bag hung from a peg on the right face."""
    u, z = -5.6, 23.0
    peg = cyl_y(u, z + 6.0, 0.6, -1.6, 0.5, config.seg(12))
    bag = Manifold.batch_hull([Manifold.sphere(2.1, config.seg(24)).scale((1, 0.6, 1)).translate((u, -0.6, z)),
                               Manifold.sphere(1.6, config.seg(24)).scale((1, 0.6, 1)).translate((u + 0.4, -0.6, z + 2.4))])
    neck = cyl(u + 0.6, -0.9, z + 3.4, 0.7, 1.3, config.seg(12))
    strap = rod((u + 0.6, -0.9, z + 4.5), (u, -1.2, z + 6.0), fdm_pick(0.4, 0.55), config.seg(10))
    return _wt_xf(U([peg, bag, neck, strap]), 90)


def _wt_flag():
    """Signal pole on the back-right merlon, with a pennant in the resin build."""
    x, y = 9.95, 9.95
    z0, zt = WT_ZD + 6.0, WT_ZD + 17.0
    pole = cyl(x, y, z0, fdm_pick(0.6, 0.85), zt - z0, config.seg(16))
    knob = Manifold.sphere(fdm_pick(0.9, 1.1), config.seg(16)).translate((x, y, zt))
    parts = [pole, knob]
    if not config.FDM:
        t = 0.8
        parts.append(Manifold.batch_hull([box(x - 0.8, x + 0.1, y - t / 2, y + t / 2, zt - 5.5, zt - 0.6),
                                          box(x - 7.0, x - 6.6, y - t / 2, y + t / 2, zt - 2.6, zt - 2.0)]))
    return U(parts)


def _wt_base(rng):
    plate = sand_plate(-HALF, HALF, -HALF, HALF, rng, keep=[(0.0, 0.0, WT_HB + 1.0)],
                       rip_boxes=[(-11.8, 11.8, -11.8, 11.8)])
    peb = pebbles(_corners(PH), rng, 8)
    body = frustum_rr(WT_HB, WT_HT, WT_RB, WT_RT, PH - 0.3, WT_ZT)
    cav = frustum_rr(_wt_h(PH + FL) - T, _wt_h(WT_ZT + 1) - T, 0.4, 0.4, PH + FL, WT_ZT + 1)
    ih = WT_HT - T
    lipm = lip(-ih, ih, -ih, ih, WT_ZT)
    adds, cuts = _wt_faces(rng)
    tower = D(U([body - cav, lipm] + adds), cuts)
    p0 = (0.0, _wt_lad_y(PH), PH - 0.2)
    p1 = (0.0, _wt_lad_y(WT_ZD), WT_ZD)
    lad = ladder(p0, p1, WT_LW, rungs=12, r_rail=0.65, r_rung=0.5, extend=2.5)
    ties = [rod((s * WT_LW / 2, _wt_lad_y(z), z), (s * WT_LW / 2, -_wt_h(z) + 0.8, z), 0.5)
            for z in (20.0, 42.0) for s in (-1, 1)]
    return U([plate, peb, tower, lad, _wt_shield(), _wt_waterskin()] + ties)


def _wt_wedges(span, z1):
    R = 20.0
    a0, a1 = math.radians(45 - span), math.radians(45 + span)
    cs = CrossSection([[(0.0, 0.0), (R * math.cos(a0), R * math.sin(a0)), (R * math.cos(a1), R * math.sin(a1))]])
    w = Manifold.extrude(cs, z1 - WT_ZD + 0.1).translate((0, 0, WT_ZD - 0.1))
    return U([w.rotate((0, 0, 90 * k)) for k in range(4)])


def _wt_top(rng):
    z0 = WT_ZT
    rp = WT_RT + WT_CB          # concentric corner radius keeps the corbel at 45 degrees all round
    corb = Manifold.batch_hull([rbox(-WT_HT, WT_HT, -WT_HT, WT_HT, z0, z0 + 0.01, WT_RT),
                                rbox(-WT_HP, WT_HP, -WT_HP, WT_HP, z0 + WT_CB - 0.01, z0 + WT_CB, rp)])
    slab = rbox(-WT_HP, WT_HP, -WT_HP, WT_HP, z0 + WT_CB - 0.01, WT_ZD, rp)
    band = rbox(-WT_HP, WT_HP, -WT_HP, WT_HP, WT_ZD - 0.1, WT_ZD + 8.0, rp) - cyl(0, 0, WT_ZD - 1, WT_RIN, 10.0, config.seg(192))
    merl = U([band ^ _wt_wedges(18, WT_ZD + 4.0), band ^ _wt_wedges(11, WT_ZD + 5.4), band ^ _wt_wedges(5, WT_ZD + 6.8)])
    # palm-trunk beam ends carrying the platform, out of the corbel (the front pair flank the ladder well)
    zb, rb = z0 + 2.2, 1.0
    beams = []
    for turn in (0, 90, 180, 270):
        for u in ((-6.4, 6.4) if turn == 0 else (-6.4, 0.0, 6.4)):
            b = cyl_y(u, zb, rb, -(WT_HT + 3.6), -(WT_HT - 1.0), config.seg(48))
            beams.append(b.rotate((0, 0, turn)))
    ih = WT_HT - T
    groove = lip(-ih, ih, -ih, ih, z0, grow=lip_gap())
    hx0, hx1, hy0, hy1 = WT_HOLE
    hole = box(hx0, hx1, hy0, hy1, z0 - 1.0, WT_ZD + 1.0)
    cw = fdm_pick(1.0, 1.4)
    coping = D(rbox(hx0 - cw, hx1 + cw, -WT_HP - 1.0, hy1 + cw, WT_ZD - 0.1, WT_ZD + 0.5, 0.6), [box(hx0, hx1, hy0, hy1, z0, WT_ZD + 2)]) \
        ^ rbox(-WT_HP, WT_HP, -WT_HP, WT_HP, z0, WT_ZD + 1, rp)
    return D(U([corb, slab, merl] + beams), [groove, hole]) + coping + _wt_flag()


def desert_watchtower(seed=292):
    rng = np.random.default_rng(seed)
    return {"base": _wt_base(rng), "platform": _wt_top(rng)}


# ================================================================== #283 Dovecote
DV_R0, DV_R1 = 10.4, 8.0     # outer radius at the plate and at the wall top
DV_ZT = 50.0
DV_K = (DV_R0 - DV_R1) / (DV_ZT - PH)
DV_RL = 9.8                  # roof rim radius
DV_ZD = DV_ZT + (DV_RL - DV_R1) + 1.4
DV_ROWS = (16.0, 22.5, 29.0, 35.5, 42.0)
DV_N = 12                    # nest holes per row
DV_PAR = 3.6                 # parapet height above the deck


def _dv_r(z):
    return DV_R0 - DV_K * (z - PH)


def _dv_xf(m, turn):
    return batter_xf(m, DV_R0, DV_K, PH, turn)


def _ring_ledge(z_top, out=1.2):
    """Perching ledge round the tower: flat top at z_top, a vertical edge band, 45-degree underside."""
    band = fdm_pick(0.6, 1.0)
    rw = _dv_r(z_top)
    ro = rw + out
    prof = [(rw - 0.6, z_top - band - out - 0.6), (ro, z_top - band), (ro, z_top), (rw - 0.6, z_top)]
    return Manifold.revolve(CrossSection([prof]), config.seg(96))


def _dove(s=1.0, turn=0.0, peck=False):
    """Pigeon about 4.4 mm long at s = 1, perched on z = 0 (belly sunk 0.3 s into it) facing +X; turn swings
    the head (deg)."""
    sg = config.seg(20)
    e = Manifold.sphere(1.0, sg)
    body = e.scale((1.55 * s, 0.82 * s, 0.85 * s)).translate((0, 0, 0.75 * s))
    t = math.radians(turn)
    d = np.array([math.cos(t), math.sin(t), 0.0])
    hz, hx = (1.0 * s, 1.75 * s) if peck else (1.75 * s, 1.2 * s)
    hc = np.array([0.9 * s, 0.0, 0.0]) + d * (hx - 0.9 * s) + np.array([0, 0, hz])
    head = e.scale(0.58 * s).translate(tuple(hc))
    neck = Manifold.batch_hull([e.scale(0.55 * s).translate((0.8 * s, 0, 1.2 * s)), head])
    tt = fdm_pick(0.75, 1.6)
    tl = fdm_pick(2.4, 2.1) * s
    tail = Manifold.batch_hull([e.scale((0.4 * s, 0.4 * s, 0.25 * s)).translate((-1.1 * s, 0, 1.1 * s)),
                                e.scale((0.3 * s, 0.65 * s, tt / 2)).translate((-tl + 0.3 * s, 0, 1.0 * s + tt / 2))])
    parts = [body, neck, head, tail]
    if not config.FDM:   # FDM: no beak (below the 1.0 mm minimum at this scale), shorter, thicker tail
        parts.append(rod(tuple(hc + d * 0.4 * s), tuple(hc + d * 1.0 * s - np.array([0, 0, 0.12 * s])), 0.36, 10))
    return U(parts).translate((0, 0, -0.3 * s))   # sunk, so the belly meets the perch steeply


def _dv_door():
    """Keeper's door on the front: a closed plank door in a pointed recess with a raised frame.
    Returns (adds, cuts, panel) in face-local coordinates."""
    w, h, z0 = 7.0, 12.0, PH
    cut = pointed_shape(0.0, z0, w, h, -3.0, 1.2)
    frame = pointed_shape(0.0, z0, w, h, -0.6, 2.0, grow=1.3) - pointed_shape(0.0, z0 - 1, w, h + 1, -1.0, 3.0)
    step = box(-4.6, 4.6, -1.5, 0.5, PH - 0.1, PH + fdm_pick(0.6, 1.2))
    panel = pointed_shape(0.0, z0, w, h, 0.7, 1.4)
    gw = 0.3
    panel = D(panel, [box(u - gw / 2, u + gw / 2, 0.6, 0.95, z0, z0 + h + 1) for u in (-1.75, 0.0, 1.75)])
    sh = fdm_pick(0.8, 1.1)
    straps = [box(-3.0, 3.0, 0.3, 0.95, z, z + sh) ^ pointed_shape(0.0, z0, w, h, 0, 1) for z in (z0 + 2.5, z0 + 7.5)]
    knob = cyl_y(2.2, z0 + 5.6, fdm_pick(0.5, 0.6), 0.2, 0.8, 16)
    return [frame, step], [cut], U([panel, knob] + straps)


def _dv_base(rng):
    sg = config.seg(96)
    plate = sand_plate(-HALF, HALF, -HALF, HALF, rng, keep=[(0.0, 0.0, DV_R0 + 0.5)],
                       rip_boxes=[(-11.8, 11.8, -11.8, 11.8)])
    peb = pebbles(_corners(PH, 9.0, 10.8), rng, 10)
    body = cyl(0, 0, PH - 0.3, _dv_r(PH - 0.3), DV_ZT - PH + 0.3, sg, r2=DV_R1)
    cav = cyl(0, 0, PH + FL, _dv_r(PH + FL) - T, DV_ZT + 1 - PH - FL, sg, r2=_dv_r(DV_ZT + 1) - T)
    pz = PH + 3.0                                   # mud-brick plinth band, 45-degree top
    plinth = U([cyl(0, 0, PH - 0.3, _dv_r(PH) + 0.8, pz - PH + 0.3, sg, r2=_dv_r(pz) + 0.8),
                cyl(0, 0, pz - 0.01, _dv_r(pz) + 0.8, 0.8, sg, r2=_dv_r(pz + 0.8))])
    lipm = ring_lip(DV_R1 - T, DV_ZT)
    adds, cuts, late = [plinth], [], []
    hw, hh = 1.8, fdm_pick(2.8, 3.0)
    pr = fdm_pick(0.45, 0.6)
    for i, z in enumerate(DV_ROWS):
        if i % 2 == 0:
            adds.append(_ring_ledge(z - 0.2))
        for k in range(DV_N):
            ang = 360.0 * (k + 0.5 * (i % 2)) / DV_N
            if i == 0 and min(ang, 360 - ang) < 28:
                continue                            # keep the door frame clear
            cuts.append(_dv_xf(pointed_shape(0.0, z, hw, hh, -3.0, T + 3.0), ang))
            if i % 2 == 1 and k % 2 == 0:
                adds.append(_dv_xf(cyl_y(0.0, z - 0.8, pr, -2.2, 1.2, 12), ang))
    da, dc, panel = _dv_door()
    adds += [_dv_xf(m, 0) for m in da]
    cuts += [_dv_xf(m, 0) for m in dc]
    late.append(_dv_xf(panel, 0))
    tower = U([D(U([body - cav, lipm] + adds), cuts)] + late)
    return U([plate, peb, tower])


def _dv_roof(rng):
    sg = config.seg(96)
    z0 = DV_ZT
    zf = z0 + DV_RL - DV_R1
    flare = cyl(0, 0, z0, DV_R1, DV_RL - DV_R1, sg, r2=DV_RL)
    slab = cyl(0, 0, zf - 0.01, DV_RL, DV_ZD - zf + 0.01, sg)
    groove = ring_lip(DV_R1 - T, z0, grow=lip_gap())
    pt = fdm_pick(1.6, 2.4)
    par = cyl(0, 0, DV_ZD - 0.1, DV_RL, DV_PAR + 0.1, sg) - cyl(0, 0, DV_ZD - 1, DV_RL - pt, DV_PAR + 2, sg)
    nc, cw = 8, fdm_pick(1.8, 2.0)
    crenels = [box(-cw / 2, cw / 2, -DV_RL - 1, -DV_RL + pt + 1, DV_ZD + DV_PAR - 1.4, DV_ZD + DV_PAR + 1)
               .rotate((0, 0, 360.0 * (k + 0.5) / nc)) for k in range(nc)]
    par = D(par, crenels)
    dr, drum = 3.0, 3.6
    cup = dome(0.0, 0.0, DV_ZD, dr, drum=drum)
    s = fdm_pick(1.15, 1.45)
    rm = DV_RL - pt / 2
    zt = DV_ZD + DV_PAR - 0.05
    doves = []
    # merlon doves face along the radius, so their bodies cross the parapet faces steeply (no thin wedges)
    for k, (head, face) in zip((1, 3, 4, 6, 7), ((0, -90), (25, 90), (-30, -90), (0, 90), (20, -90))):
        doves.append(_dove(s, head).rotate((0, 0, face)).translate((0, -rm, zt)).rotate((0, 0, 360.0 * k / nc)))
    for ang, face, peck in ((125.0, 40.0, True), (250.0, 200.0, False)):
        doves.append(_dove(s, 0.0, peck).rotate((0, 0, face)).translate((0, -5.8, DV_ZD - 0.05)).rotate((0, 0, ang)))
    return D(U([flare, slab, par, cup] + doves), [groove])


def desert_dovecote(seed=283):
    rng = np.random.default_rng(seed)
    return {"base": _dv_base(rng), "roof": _dv_roof(rng)}


DESERT_TOWERS = {
    "desert_watchtower": ("Desert Watchtower", (1, 1), desert_watchtower),
    "desert_dovecote": ("Dovecote", (1, 1), desert_dovecote),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/desert_towers.py",
#  "items": [
#   {"id": "village:desert_dovecote", "name": "Dovecote", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/desert_dovecote.jpg", "function": "desert_dovecote",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}},
#   {"id": "village:desert_watchtower", "name": "Desert Watchtower", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/desert_watchtower.jpg", "function": "desert_watchtower",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}}
#  ]}
# ///

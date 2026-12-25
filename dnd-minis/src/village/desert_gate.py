"""Desert Oasis Town (#272): City Gate (#285, `desert_city_gate`, 3x1), built on the shared desert kit
(village/desert_kit.py).

A mud-brick gate wall between two battered towers on a 76 x 25.2 mm sand plate. The gate wall is
16 mm deep and carries a 45-degree corbel out to the full 25.2 mm depth, topped by a walkway deck with
a crenellated parapet on the outer (front) side only, so a 25 mm base fits on the deck. Its passage
is a pointed horseshoe arch (16 mm between the jambs, 36 mm clear), framed by a raised alfiz on the
front, with flagstones through the passage. Two wooden gate leaves stand open against the town-side
(back) face. Each tower is 20.4 mm square at the plate, battering to 16.8 mm at 60 mm, with arrow
slits, putlog holes, brick patches and palm-trunk beam ends; its top corbels out at 45 degrees to a
25.2 mm platform with four stepped corner merlons outside a 25.2 mm clear circle.

One piece (solid scenery), printed plate down. Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.desert_kit import PH, batter_xf, brick_patches, flagstones, frustum_rr, rbox, sand_plate, vigas
from village.vkit import G, D, U, box, cyl, opening_cut, pointed_shape, rod
from village.desert_kit import jar

XT = 25.4                    # tower axis distance from the centre line
TB, TT = 10.2, 8.4           # tower outer half-size at the plate and at the tower top
TRB, TRT = 1.6, 1.0          # tower corner radius at the plate and at the top
ZT = 60.0                    # tower top (start of the platform corbel)
TK = (TB - TT) / (ZT - PH)   # batter: inward lean per mm of height
TP = 12.6                    # tower platform half-size
TCB = TP - TT                # 45-degree platform corbel height
TZD = ZT + TCB + 1.6         # tower platform deck top
RIN = 12.6                   # clear circle on a tower platform for a 25 mm base
WY = 8.0                     # gate wall half-depth
WX = 18.0                    # gate wall half-length (runs into the towers)
ZW = 44.0                    # gate wall top = start of the walkway corbel
DY = G / 2 - 0.1             # walkway deck half-depth (12.6)
ZD = ZW + (DY - WY) + 1.6    # walkway deck top
AW, AH = 16.0, 36.0          # arch width between the jambs and clear height


def _th(z):
    """Tower half-size at height z."""
    return TB - TK * (z - PH)


def horseshoe(w, z0, h, y0, y1, grow=0.0):
    """Pointed horseshoe arch solid (for cutting), axis along Y from y0 to y1. Jambs w apart from z0;
    above them a circle of radius R = 1.1547 * w / 2 (meeting the jambs 30 degrees below its centre, so
    the arch bulges past the jambs) hulled with an apex sqrt(2) * R above its centre, so every
    downward-facing surface is at least 45 degrees. grow offsets the outline outward."""
    a = w / 2
    R = 1.1547 * a
    zc = z0 + h - math.sqrt(2) * R
    sg = config.seg(64)
    circ = CrossSection.circle(R + grow, sg).translate((0, zc))
    apex = CrossSection.square((0.02, 0.02), True).translate((0, zc + math.sqrt(2) * R + grow))
    top = CrossSection.batch_hull([circ, apex])
    jamb = CrossSection.square((2 * (a + grow), zc - z0 + grow), False).translate((-(a + grow), z0 - grow))
    cs = top + jamb
    m = Manifold.extrude(cs, y1 - y0)            # extruded along +Z in (x, z') -> rotate into (x, z) with depth on Y
    return m.rotate((90, 0, 0)).translate((0, y1, 0))


def _wedges(span, z0, z1):
    R = 20.0
    a0, a1 = math.radians(45 - span), math.radians(45 + span)
    cs = CrossSection([[(0.0, 0.0), (R * math.cos(a0), R * math.sin(a0)), (R * math.cos(a1), R * math.sin(a1))]])
    w = Manifold.extrude(cs, z1 - z0).translate((0, 0, z0))
    return U([w.rotate((0, 0, 90 * k)) for k in range(4)])


def _tower(sx, rng):
    """Tower centred on the origin; the caller translates it to x = sx * XT."""
    parts, cuts = [], []
    body = frustum_rr(TB, TT, TRB, TRT, PH - 0.3, ZT + 0.01)
    rp = TRT + TCB
    corb = Manifold.batch_hull([rbox(-TT, TT, -TT, TT, ZT, ZT + 0.01, TRT),
                                rbox(-TP, TP, -TP, TP, ZT + TCB - 0.01, ZT + TCB, rp)])
    slab = rbox(-TP, TP, -TP, TP, ZT + TCB - 0.01, TZD, rp)
    band = rbox(-TP, TP, -TP, TP, TZD - 0.1, TZD + 8.0, rp) - cyl(0, 0, TZD - 1, RIN, 10.0, config.seg(192))
    merl = U([band ^ _wedges(18, TZD - 0.1, TZD + 4.0), band ^ _wedges(11, TZD - 0.1, TZD + 5.4),
              band ^ _wedges(5, TZD - 0.1, TZD + 6.8)])
    parts += [corb, slab, merl]
    inner = 90 if sx == -1 else 270
    for turn in (0, 90, 180, 270):
        a, c = [], []
        if turn == inner:
            a.append(vigas((-4.6, 4.6), ZT - 2.6, 2.0))
            c.append(pointed_shape(0.0, ZD, 7.0, 13.0, -1.0, 1.2))
        else:
            zs = 40.0
            o = {"kind": "slit", "u": 0.0, "z0": zs, "w": fdm_pick(1.4, 1.6), "h": 7.0}
            c.append(opening_cut(o))
            a.append(box(-1.8, 1.8, -1.0, 0.5, zs - 1.0, zs))
            a.append(brick_patches(14.0, PH + 5.0, ZT - 7.0, rng, n=2, avoid=[(-2.5, 2.5, zs - 2.5, zs + 9.0)]))
            a.append(vigas((-4.6, 0.0, 4.6), ZT - 2.6, 2.0))
            pl = fdm_pick(1.0, 1.3)
            for i, z in enumerate((13.0, 25.0, 49.0)):
                for u in ((-4.0, 4.0) if i % 2 == 0 else (-1.6, 1.6)):
                    c.append(box(u - pl / 2, u + pl / 2, -1.0, 0.9, z, z + pl))
        parts += [batter_xf(m, TB, TK, PH, turn) for m in a]
        cuts += [batter_xf(m, TB, TK, PH, turn) for m in c]
    return D(U([body] + parts), cuts)


def _gate(rng):
    """Gate wall, arch, corbel, walkway, parapet, gate leaves, passage paving."""
    wall = box(-WX, WX, -WY, WY, PH - 0.3, ZW + 0.01)
    corb = Manifold.batch_hull([box(-WX, WX, -WY, WY, ZW, ZW + 0.01),
                                box(-WX, WX, -DY, DY, ZW + (DY - WY) - 0.01, ZW + (DY - WY))])
    deck = box(-WX, WX, -DY, DY, ZW + (DY - WY) - 0.01, ZD)
    pt = fdm_pick(1.6, 2.0)
    par = box(-WX, WX, -DY, -DY + pt, ZD - 0.1, ZD + 5.0)
    par = D(par, [box(x - 1.3, x + 1.3, -DY - 1, -DY + pt + 1, ZD + 3.0, ZD + 6.0)
                  for x in np.arange(-13.0, 13.1, 5.2)])
    arch_cut = horseshoe(AW, PH, AH, -WY - 3.0, WY + 3.0)
    pr = fdm_pick(0.8, 1.1)
    band = horseshoe(AW, PH, AH, -WY - pr, -WY + 0.2, grow=1.4) - horseshoe(AW, PH - 1.0, AH + 1.0, -WY - 3.0, -WY + 3.0)
    R = 1.1547 * AW / 2
    xa = R + 3.4
    ztop = PH + AH + 2.6
    alfiz = (box(-xa, xa, -WY - pr, -WY + 0.2, PH - 0.1, ztop + 1.4)
             - box(-xa + 1.4, xa - 1.4, -WY - 3.0, -WY + 1.0, PH - 1.0, ztop))
    vf = vigas((-14.0, 14.0), ZW - 2.4, 2.0)
    vf_front = vf.translate((0, -WY, 0))
    vf_back = vf.rotate((0, 0, 180)).translate((0, WY, 0))
    lt = fdm_pick(1.6, 2.0)
    leaves = []
    for s in (-1, 1):
        x0, x1 = sorted((s * 9.2, s * 16.8))
        leaf = box(x0, x1, WY - 0.1, WY + lt, PH - 0.1, PH + 30.0)
        if not config.FDM:
            leaf = D(leaf, [box(x - 0.2, x + 0.2, WY + lt - 0.3, WY + lt + 1, PH, PH + 30.5)
                            for x in np.arange(x0 + 1.9, x1 - 0.5, 1.9)])
        leaves.append(leaf)
        for z in (PH + 6.0, PH + 23.0):
            leaves.append(box(x0, x1, WY + lt - 0.1, WY + lt + 0.5, z, z + 1.2))
            if not config.FDM:
                for x in np.arange(x0 + 1.0, x1 - 0.5, 1.9):
                    leaves.append(Manifold.sphere(0.45, config.seg(12)).translate((x, WY + lt + 0.5, z + 0.6)))
        leaves.append(Manifold.sphere(fdm_pick(0.8, 1.0), config.seg(16)).translate((s * 15.6, WY + lt + 0.4, PH + 15.0)))
        leaves.append(cyl(s * 9.0, WY + 0.6, PH - 0.1, fdm_pick(0.6, 0.8), 30.4, config.seg(16)))
    pave = flagstones(-AW / 2 + 0.2, AW / 2 - 0.2, -12.2, 12.2, PH, rng)
    return U([D(U([wall, corb, deck, par, band, alfiz]), [arch_cut]), vf_front, vf_back, pave] + leaves)


# ------------------------------------------------------------------ detail pass
def _gate_lantern(x, y_wall, z):
    """Pierced brass lantern hung from an iron bracket on the gate-wall front (face at y = y_wall): a
    plate, a scrolled arm, a short chain rod and a lantern body (panels recessed on resin) with a domed
    cap, a finial and a cone foot."""
    yl = y_wall - 2.6
    parts = [box(x - 0.7, x + 0.7, y_wall - 0.4, y_wall + 0.6, z - 1.6, z + 1.0),
             rod((x, y_wall - 0.2, z), (x, yl, z + 0.6), config.r_haft(0.5), config.seg(10)),
             rod((x, y_wall - 0.2, z - 1.4), (x, yl + 1.0, z + 0.5), fdm_pick(0.45, 0.6), config.seg(12)),
             rod((x, yl, z + 0.6), (x, yl, z - 1.0), fdm_pick(0.45, 0.6), config.seg(12))]
    zt = z - 1.0
    zb = zt - 3.0
    body = cyl(x, yl, zb, 1.15, 3.0, config.seg(8))
    if not config.FDM:
        body = D(body, [box(-0.35, 0.35, 0.85, 1.4, zb + 0.5, zt - 0.5).rotate((0, 0, a)).translate((x, yl, 0)) for a in range(0, 360, 45)])
    cap = Manifold.sphere(1.0, config.seg(16)).scale((1.3, 1.3, 1.0)).translate((x, yl, zt)) ^ box(x - 2, x + 2, yl - 2, yl + 2, zt, zt + 2)
    parts += [body, cap, Manifold.sphere(fdm_pick(0.4, 0.55), 10).translate((x, yl, zt + 1.3)),
              cyl(x, yl, zb - 0.9, fdm_pick(0.35, 0.55), 0.95, config.seg(12), r2=1.15)]
    return U(parts)


def desert_city_gate(seed=285):
    rng = np.random.default_rng(seed)
    hp_x, hp_y = 1.5 * G - 0.1, G / 2 - 0.1
    plate = sand_plate(-hp_x, hp_x, -hp_y, hp_y, rng,
                       rip_boxes=[(-14.4, -9.4, -12.0, -8.8), (9.4, 14.4, -12.0, -8.8)])
    towers = [_tower(sx, rng).translate((sx * XT, 0, 0)) for sx in (-1, 1)]
    # detail pass: hanging lanterns either side of the arch, water jars and a guard's brazier at the wall foot
    from village.desert_tent import _brazier
    extras = [_gate_lantern(sx * 13.9, -WY, PH + 30.0) for sx in (-1, 1)]
    extras += [jar(-12.4, -10.4, PH - 0.1, 1.5, 4.0, handle=True), jar(-10.4, -11.3, PH - 0.1, 1.2, 3.2),
               _brazier(12.2, -10.6, PH)]
    base = U([plate, _gate(rng)] + towers + extras)
    return {"base": base ^ box(-hp_x, hp_x, -hp_y, hp_y, -1, 200)}


DESERT_GATE = {
    "desert_city_gate": ("City Gate", (3, 1), desert_city_gate),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/desert_gate.py",
#  "items": [
#   {"id": "village:desert_city_gate", "name": "City Gate", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/desert_city_gate.jpg", "function": "desert_city_gate",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}}
#  ]}
# ///

"""Royal Capital (#209): Market Hall (`capital_market_hall`, #224).

A covered market raised on arches, 3x2 squares, three prints:

    arcade  - flagstone plate; a dressed-ashlar arcade 70 x 40 mm, 28 mm high: four round arches
              (13 mm wide, 24.5 mm to the crown) on each long face and two on each end, voussoir
              rings and keystones, columns with bases and capitals inside; under it four market stalls (trestle
              counters with produce, crates and barrels). A locating rail runs round the top.
    hall    - the enclosed upper hall (removable): a 3.4 mm floor with a groove over the arcade's
              rail, stone walls 20 mm high with arched windows along both long sides and the
              east end.
    roof    - removable slate gable roof with stone gables; the east gable carries the clock: a
              ringed dial with twelve hour marks and two hands.

Frame: front = -Y, z up; everything inside 76.2 x 50.8 mm.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.capital_trim import ashlar
from village.mtn_gatehouse import face_xf, flag_joints
from village.capital_houses import cornice
from village.vkit import CLEAR, D, U, box, cyl, cyl_x, cyl_y, gable_roof, prism, rod, walls
from village.vkit_arch import arch_shape, column, voussoirs

G = 25.4
HX, HY = 1.5 * G, G
ZG = 2.0
AX, AY = 35.0, 20.0          # arcade half-sizes
TW = 3.0                     # arcade wall thickness
ZA = 28.0                    # arcade top
ZS = 18.0                    # arch springing
HW = 20.0                    # hall wall height
FL = 3.4                     # hall floor thickness
BAYS_X = (-26.25, -8.75, 8.75, 26.25)
BAYS_Y = (-10.0, 10.0)


def arch_cut(u, w, y0, y1):
    """Round arch opening (vkit_arch.arch_shape, #143), sill below the plate top, springing at ZS."""
    return arch_shape("round", u, ZG - 0.5, w, ZS - (ZG - 0.5) + w / 2, y0, y1, seg=64)


def ring(u, w):
    """Face-local voussoir ring with keystone and imposts (vkit_arch.voussoirs, #143); neighbouring
    rings meet over the piers."""
    return voussoirs("round", u, ZG - 0.5, w, ZS - (ZG - 0.5) + w / 2, ring=2.4, y0=-0.6, y1=0.3, seg=64)


def stall(cx, cy, rng, side):
    """#1023: market stall: a plank counter on two A-frame trestles, a cloth awning on two poles at the
    back (side = +1/-1: the customers' side, toward the nearer long face), produce on the counter, a
    crate, a barrel, sacks and a basket; one stall also carries a balance scale."""
    zt = ZG + 6.0
    pt = fdm_pick(0.8, 1.2)
    rl = config.r_haft(0.5)
    parts = [box(cx - 4.5, cx + 4.5, cy - 1.6, cy + 1.6, zt - pt, zt)]
    for x in (cx - 3.6, cx + 3.6):
        if config.FDM:                                       # FDM: solid trestle boards (the A-frame rods read thin)
            parts.append(prism([(cy - 1.4, ZG - 0.01), (cy + 1.4, ZG - 0.01), (cy + 0.5, zt - pt + 0.05), (cy - 0.5, zt - pt + 0.05)], x - 0.6, x + 0.6))
        else:
            parts += [rod((x, cy - 1.3, ZG - 0.01), (x, cy, zt - pt + 0.05), rl, 8), rod((x, cy + 1.3, ZG - 0.01), (x, cy, zt - pt + 0.05), rl, 8)]
    sw_ = fdm_pick(0.4, 0.65)
    parts.append(box(cx - 3.6, cx + 3.6, cy - sw_, cy + sw_, ZG + 2.4, ZG + 2.4 + fdm_pick(0.8, 1.3)))       # stretcher
    # awning: two poles behind the counter carrying a sloped cloth that overhangs the customers' side
    yb = cy - side * 2.4
    for x in (cx - 4.3, cx + 4.3):
        parts.append(cyl(x, yb, ZG - 0.01, fdm_pick(rl, 0.65), 11.2, 12))
    ct = fdm_pick(0.7, 1.8)
    yf = cy + side * 2.6
    cloth = Manifold.batch_hull([box(cx - 4.9, cx + 4.9, min(yb, yb + 0.01), max(yb, yb + 0.01), ZG + 11.2 - ct, ZG + 11.2),
                                 box(cx - 4.9, cx + 4.9, min(yf, yf + 0.01), max(yf, yf + 0.01), ZG + 9.8 - ct, ZG + 9.8)])
    scal = [] if config.FDM else [Manifold.sphere(0.7, 10).scale((1, 0.6, 1)).translate((x, yf, ZG + 9.8 - ct / 2 - 0.3)) for x in np.arange(cx - 4.2, cx + 4.4, 1.4)]
    parts += [cloth] + scal
    for k in range(7 if not config.FDM else 4):
        x = cx - 3.6 + k * fdm_pick(1.2, 2.4)
        parts.append(Manifold.sphere(0.6, 12).translate((x, cy + rng.uniform(-0.6, 0.6), zt + 0.5)))
    parts.append(box(cx + 6.0, cx + 9.0, cy - 1.5, cy + 1.5, ZG - 0.01, ZG + 2.6))
    parts.append(cyl(cx - 6.8, cy, ZG - 0.01, 1.5, 4.2, 24))
    parts.append(cyl(cx - 6.8, cy, ZG + 1.0, 1.7, fdm_pick(0.6, 1.1), 24))
    # two sacks leaning together and a basket of produce
    for dx in (0.0, 1.6):
        sx, sy = cx + 6.6 + dx, cy - side * 2.6
        parts.append(Manifold.sphere(1.0, 14).scale((1.0, 0.9, 1.4)).translate((sx, sy, ZG + 1.2)))
        if not config.FDM:
            parts.append(cyl(sx, sy, ZG + 2.4, 0.4, 0.8, 10))           # tied neck (resin)
    bx_, by_ = cx - 6.6, cy - side * 3.0
    parts.append(cyl(bx_, by_, ZG - 0.01, 1.2, 1.6, 20, r2=1.5) - cyl(bx_, by_, ZG + 0.9, fdm_pick(0.75, 0.35), 2, 20))
    parts += [Manifold.sphere(0.55, 10).translate((bx_ + 0.5 * math.cos(a), by_ + 0.5 * math.sin(a), ZG + 1.7)) for a in (0.0, 2.1, 4.2)]
    if cx < -20 and not config.FDM:                           # a balance scale on the end stall (resin)
        parts += [cyl(cx + 3.0, cy, zt - 0.01, 0.9, 0.5, 16), cyl(cx + 3.0, cy, zt, fdm_pick(0.35, 0.55), 4.0, 12),
                  box(cx + 1.2, cx + 4.8, cy - fdm_pick(0.3, 0.5), cy + fdm_pick(0.3, 0.5), zt + 3.6, zt + 3.6 + fdm_pick(0.5, 1.0))]
        for x in (cx + 1.4, cx + 4.6):
            parts += [rod((x, cy, zt + 3.7), (x, cy, zt + 1.6), fdm_pick(0.25, 0.5), 6),
                      cyl(x, cy, zt + 1.1, 0.9, fdm_pick(0.5, 0.9), 16, r2=1.1)]
    return U(parts)


def arcade(rng):
    plate = Manifold.batch_hull([box(-HX, HX, -HY, HY, 0, ZG - 0.6), box(-HX + 0.6, HX - 0.6, -HY + 0.6, HY - 0.6, ZG - 0.01, ZG)])
    plate = D(plate, flag_joints(-HX + 0.8, HX - 0.8, -HY + 0.8, HY - 0.8, ZG, rng, size=5.4))
    shell = box(-AX, AX, -AY, AY, 0, ZA) - box(-AX + TW, AX - TW, -AY + TW, AY - TW, ZG, ZA + 1)
    cuts = [arch_cut(x, 13.0, -AY - 1, -AY + TW + 1) for x in BAYS_X] + [arch_cut(x, 13.0, AY - TW - 1, AY + 1) for x in BAYS_X]
    cuts += [arch_cut(y, 14.0, -2.5, 2.5).rotate((0, 0, 90)).translate((sx * (AX - TW / 2), 0, 0)) for y in BAYS_Y for sx in (-1, 1)]
    # face texture and rings
    tex = []
    for f, L, bays, w in (("front", 2 * AX, BAYS_X, 13.0), ("back", 2 * AX, BAYS_X, 13.0),
                          ("left", 2 * AY, BAYS_Y, 14.0), ("right", 2 * AY, BAYS_Y, 14.0)):
        t = ashlar(L, ZG + 0.01, ZA - 0.3, rng, course=3.4) if not config.FDM else Manifold()  # FDM: plain faces
        t = D(t, [box(u - w / 2 - 2.6, u + w / 2 + 2.6, -3, 3, -1, ZS) + cyl_y(u, ZS, w / 2 + 2.6, -3, 3, 64) for u in bays])
        rr = U([ring(u, w) for u in bays])
        tex.append(face_xf(U([t, rr]), f, -AX, AX, -AY, AY))
    m = D(U([shell] + tex), cuts)
    piers = [column(x, 0.0, ZG - 0.01, ZA, 1.6, cap_out=0.6) for x in (-17.5, 0.0, 17.5)]  # vkit_arch, #143
    lw = fdm_pick(1.4, 1.6)
    rail = box(-AX + 1.4, AX - 1.4, -AY + 1.4, AY - 1.4, ZA - 0.01, ZA + 1.6) - \
        box(-AX + 1.4 + lw, AX - 1.4 - lw, -AY + 1.4 + lw, AY - 1.4 - lw, ZA - 1, ZA + 3)
    stalls = [stall(x, y, rng, -1 if y < 0 else 1) for x, y in ((-26.0, -8.0), (-8.5, 8.0), (9.0, -8.0), (26.0, 8.0))]
    return U([plate, m, rail] + piers + stalls)


def hall(rng):
    faces = {"front": [{"kind": "arch", "u": u, "z0": 6.0, "w": 5.0, "h": 10.0} for u in (-24.0, -8.0, 8.0, 24.0)],
             "back": [{"kind": "arch", "u": u, "z0": 6.0, "w": 5.0, "h": 10.0} for u in (-24.0, -8.0, 8.0, 24.0)],
             "right": [{"kind": "arch", "u": u, "z0": 6.0, "w": 5.0, "h": 10.0} for u in (-8.0, 8.0)]}
    h = walls(2 * AX, 2 * AY, HW, faces, "stone", rng, floor=FL)
    lw = fdm_pick(1.4, 1.6)
    groove = box(-AX + 1.4 - CLEAR, AX - 1.4 + CLEAR, -AY + 1.4 - CLEAR, AY - 1.4 + CLEAR, -1, 1.9) - \
        box(-AX + 1.4 + lw + CLEAR, AX - 1.4 - lw - CLEAR, -AY + 1.4 + lw + CLEAR, AY - 1.4 - lw - CLEAR, -2, 3)
    # #1023: a string course at the hall's foot (marks the line over the arcade) and a cornice under
    # the eaves on the long faces
    trim = []
    for f, L in (("front", 2 * AX), ("back", 2 * AX), ("left", 2 * AY), ("right", 2 * AY)):
        band = U([box(-L / 2, L / 2, -0.8, 0.3, 0.0, 1.0), Manifold.batch_hull([box(-L / 2, L / 2, -0.8, 0.3, 0.99, 1.0),
                                                                              box(-L / 2, L / 2, -0.01, 0.3, 1.79, 1.8)])])
        trim.append(face_xf(band, f, -AX, AX, -AY, AY))
        if f in ("front", "back"):
            trim.append(face_xf(cornice(-L / 2, L / 2, HW, out=1.0, h=1.2), f, -AX, AX, -AY, AY))
    # #1023: the guild hall inside: a long table with benches, a ledger desk, grain sacks on a pallet
    zf = FL
    ins = [box(-12.0, 12.0, -2.4, 2.4, zf + 6.0 - fdm_pick(0.8, 1.2), zf + 6.0)]
    ins += [box(x - 0.6, x + 0.6, -1.8, 1.8, zf - 0.01, zf + 5.3) for x in (-10.5, 10.5)]
    for sy in (-1, 1):
        st_ = fdm_pick(0.7, 1.1)
        ins += [box(-11.0, 11.0, sy * 4.4 - 0.8, sy * 4.4 + 0.8, zf + 3.4 - st_, zf + 3.4)]
        ins += [box(x - 0.5, x + 0.5, sy * 4.4 - 0.6, sy * 4.4 + 0.6, zf - 0.01, zf + 3.45 - st_) for x in (-9.5, 9.5)]
    dx_, dy_ = 26.0, -11.0
    ins += [Manifold.batch_hull([box(dx_ - 2.5, dx_ + 2.5, dy_ - 1.8, dy_ - 1.7, zf + 6.4, zf + 7.0 + fdm_pick(0.0, 0.4)),
                                 box(dx_ - 2.5, dx_ + 2.5, dy_ + 1.7, dy_ + 1.8, zf + 5.4, zf + 6.0 + fdm_pick(0.0, 0.4))]),
            box(dx_ - 2.0, dx_ + 2.0, dy_ - 1.4, dy_ + 1.4, zf - 0.01, zf + 5.5),
            box(dx_ - 1.4, dx_ + 1.4, dy_ - 1.0, dy_ + 0.6, zf + 6.6, zf + 7.3)]                       # open ledger
    px, py = -26.0, 10.0
    ins.append(box(px - 3.6, px + 3.6, py - 2.6, py + 2.6, zf - 0.01, zf + 0.8))
    for k, (ox, oy, oz) in enumerate(((-1.8, -1.2, 0), (1.8, -1.2, 0), (0.0, 1.2, 0), (0.0, 0.0, 1.1))):
        ins.append(Manifold.sphere(1.0, 14).scale((1.6, 1.1, 0.9)).translate((px + ox, py + oy, zf + 1.6 + oz)))
    return U([h - groove] + trim + ins).translate((0, 0, ZA))


def clock(x_face, zc, r=4.2):
    """Clock dial on a gable face at x = x_face, facing -X."""
    dial = cyl_x(0, zc, r, x_face - 0.6, x_face + 0.3, 64)
    rim = cyl_x(0, zc, r + 0.8, x_face - 1.0, x_face + 0.3, 64) - cyl_x(0, zc, r, x_face - 2, x_face, 64)
    tw = fdm_pick(0.5, 0.7)
    ticks = [box(x_face - 1.0, x_face - 0.5, -tw / 2, tw / 2, r - 1.4, r - 0.3).rotate((360.0 / 12 * k, 0, 0)).translate((0, 0, zc))
             for k in range(12)]
    hands = [box(x_face - 1.2, x_face - 0.5, -tw / 2, tw / 2, 0, r * 0.55).rotate((-60, 0, 0)).translate((0, 0, zc)),
             box(x_face - 1.4, x_face - 0.5, -tw / 2, tw / 2, 0, r * 0.8).rotate((10, 0, 0)).translate((0, 0, zc)),
             cyl_x(0, zc, 0.6, x_face - 1.6, x_face - 0.5, 16)]
    return U([dial, rim] + ticks + hands)


def cupola(roof):
    """#1023: a bell cupola astride the ridge: a base set into the roof, four arched openings round a
    hanging bell, a pyramid cap and a ball finial."""
    zr = (roof ^ box(-1.0, 1.0, -0.3, 0.3, 0, 300)).bounding_box()[5]
    a = 3.2
    base = box(-a, a, -a, a, zr - 3.0, zr + 1.6)
    zb, zt = zr + 1.6, zr + 7.6
    body = box(-a + 0.4, a - 0.4, -a + 0.4, a - 0.4, zb - 0.01, zt)
    ow = 1.6
    opens = [box(-ow, ow, -a - 1, a + 1, zb + 1.0, zt - 2.4) + cyl_y(0, zt - 2.4, ow, -a - 1, a + 1, 24),
             (box(-ow, ow, -a - 1, a + 1, zb + 1.0, zt - 2.4) + cyl_y(0, zt - 2.4, ow, -a - 1, a + 1, 24)).rotate((0, 0, 90))]
    body = D(body, opens)
    bell = U([cyl(0, 0, zt - 1.4, 0.4, 1.0, 12), cyl(0, 0, zb + 2.2, 1.6, 2.6, 24, r2=0.8), cyl(0, 0, zb + 1.8, 1.8, 0.5, 24)])
    corn = Manifold.batch_hull([box(-a + 0.4, a - 0.4, -a + 0.4, a - 0.4, zt - 0.01, zt), box(-a - 0.3, a + 0.3, -a - 0.3, a + 0.3, zt + 0.7, zt + 1.2)])
    cap = Manifold.batch_hull([box(-a - 0.3, a + 0.3, -a - 0.3, a + 0.3, zt + 1.19, zt + 1.2), box(-0.3, 0.3, -0.3, 0.3, zt + 4.8, zt + 4.81)])
    ball = Manifold.sphere(0.9, 16).translate((0, 0, zt + 5.4))
    return U([base, body, bell, corn, cap, ball])


def market_hall(seed=224):
    rng = np.random.default_rng(seed)
    roof, info = gable_roof(2 * AX, 2 * AY, HW, np.random.default_rng(seed + 1), pitch=40, kind="slate", gable="stone")
    roof = roof.translate((0, 0, ZA))
    roof = U([roof, clock(-AX, ZA + HW + 6.0).mirror((1, 0, 0)), cupola(roof)])     # clock on the east gable, facing +X
    return {"arcade": arcade(rng), "hall": hall(np.random.default_rng(seed + 2)), "roof": roof}


market_hall.open_view = (("roof",), ("roof", "hall"))
market_hall.open_el = 58.0

CAPITAL_MARKET_HALL = {
    "capital_market_hall": ("Market Hall", (3, 2), market_hall),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_market_hall.py",
#  "items": [
#   {"id": "village:capital_market_hall", "name": "Market Hall", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_market_hall.jpg", "function": "market_hall",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///

"""Royal Capital (#209): Noble's Manor (`capital_manor`, #221).

A manor house behind a walled formal garden, 3x3 squares (76.2 x 76.2 mm), three prints:

    ground - flagstone plate. At the back, the dressed-ashlar ground storey of the manor (60 x 28 mm,
             39 mm, quoins) with a symmetrical front: a central arched doorway between engaged
             columns under a coved entablature, three entrance steps, and two tall windows each
             side. Inside: an entrance hall with a stair climbing the back wall, partition walls
             with doorways, a dining room (table, six chairs, sideboard, fireplace) on the left and a
             drawing room (settee, low table, fireplace, bookshelves) on the right. In front, the
             walled formal garden: a dressed-stone wall with chamfered coping round three sides,
             a gate between capped piers with ball finials under a wrought-iron arch, gravel walks
             in a cross, four box-hedged parterre beds with topiary cones and balls, and at the
             crossing a fountain: an octagonal basin with water ripples, a pedestal bowl and a
             spray finial. Two stone benches face the fountain.
    upper  - the removable upper storey: ashlar on a floor slab and locating lip, a string course
             and cornice, matching windows over the ground ones and a balconette under the centre
             window. Inside: floorboards, a stairwell with a railing, the master bedchamber
             (four-poster bed, chest, wardrobe) and a second bedchamber (bed, chest, writing table).
    roof   - removable 45-degree slate gable roof with stone gables, three gabled dormers on the
             front slope and two on the back, and a chimney stack with four flues at each end.

Frame: front = -Y, z up; everything inside 76.2 x 76.2 mm.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.capital_fountain import ripples
from village.capital_houses import (_balconette, _column_door, _pediment, bed, chest, cornice, cove, faced_shell,
                                    hearth, plate, shelf, stool, table)
from village.capital_kit import ZG
from village.mtn_gatehouse import face_xf
from village.vkit import FLOOR, T, D, U, box, cyl, floorboards, gable_roof, lip_frame, prism, rod
from village.vkit_fit import make_room
from village.vkit_masonry import masonry_walls

G = 25.4
HX = HY = 1.5 * G
W = 60.0
X0, X1 = -W / 2, W / 2
YF, YB = 8.0, 36.0
DP = YB - YF
YC = (YF + YB) / 2
XI0, XI1, YI0, YI1 = X0 + T, X1 - T, YF + T, YB - T
TZ1, TZ2 = ZG + 34.0, ZG + 59.0           # #608: 34 + 25 mm storeys (were 39 + 26): a lower house
XP = 9.0                                   # hall partitions at x = +/- XP
GW_Y0 = -36.4                              # garden wall front face
GW_X = 36.4                                # garden wall outer x
GW_H = ZG + 9.0
FX, FY = 0.0, -14.0                        # fountain centre


def win(kind, u, z0, w, h, **kw):
    o = {"kind": kind, "u": u, "z0": z0, "w": w, "h": h}
    o.update(kw)
    return o


WIN_U = (-23.5, -12.0, 12.0, 23.5)
GROUND_OPS = {
    "front": [win("arch_door", 0.0, ZG, 9.0, 27.0)] + [win("window", u, ZG + 9.0, 5.4, 16.0) for u in WIN_U],
    "back": [win("window", u, ZG + 9.0, 5.4, 13.0) for u in (-18.0, 18.0)],
    "left": [win("window", 0.0, ZG + 9.0, 5.4, 13.0)],
    "right": [win("window", 0.0, ZG + 9.0, 5.4, 13.0)],
}


# ------------------------------------------------------------------ ground storey interior
def chair(x, y, z, face):
    """Dining chair: seat, four legs filled to a block, and a back on the side away from `face`
    (+1: sitter faces +y)."""
    s = fdm_pick(1.0, 1.2)
    seat = box(x - 1.3, x + 1.3, y - 1.3, y + 1.3, z - 0.01, z + 3.0)
    yb = y - face * 1.3
    back = box(x - 1.3, x + 1.3, min(yb, yb - face * s), max(yb, yb - face * s), z + 2.99, z + 6.0)
    return U([seat, back])


def stair_hall():
    """Stair in the hall rising along the back wall toward +x into the upper stairwell."""
    y0, y1 = YI1 - 5.0, YI1 + 0.01
    xs, xe = -XP + 1.0, XP + 0.01
    n = 11
    rise = (TZ1 - ZG) / n
    run = (xe - xs) / n
    parts = [box(xs + k * run, xe, y0, y1, ZG - 0.01, ZG + (k + 1) * rise) for k in range(n)]
    hr = fdm_pick(0.55, 0.6)
    parts.append(box(xs - 1.0, xs + 0.4, y0 - 0.4, y0 + 1.0, ZG - 0.01, ZG + rise + 7.0))
    parts.append(Manifold.sphere(1.0, config.seg(16)).translate((xs - 0.3, y0 + 0.3, ZG + rise + 7.6)))
    parts.append(rod((xs - 0.3, y0 + 0.3, ZG + rise + 7.0), (xe - 3.0, y0 + 0.3, TZ1 - 1.0), hr, config.seg(12)))
    for k in range(2, n - 1, 3):
        parts.append(cyl(xs + (k + 0.5) * run, y0 + 0.3, ZG + (k + 1) * rise - 0.01, hr, 6.6, config.seg(12)))
    return U(parts)


def partitions():
    pw = 1.2
    parts = []
    for s in (-1, 1):
        x = s * XP
        p = box(x - pw / 2, x + pw / 2, YI0 - 0.01, YI1 + 0.01, ZG - 0.01, TZ1 - 0.6)
        p = D(p, [box(x - 2, x + 2, YI0 + 3.0, YI0 + 10.0, ZG, ZG + 24.0)])
        parts.append(p)
    return U(parts)


def rooms():
    parts = []
    # dining room (left): table, six chairs, sideboard, fireplace on the end wall
    xd = (XI0 + -XP) / 2
    parts.append(table(xd, 22.0, ZG, 10.0, 5.0, 6.4))
    for dx in (-3.2, 0.0, 3.2):
        parts.append(chair(xd + dx, 18.0, ZG, +1))
        parts.append(chair(xd + dx, 26.0, ZG, -1))
    parts.append(box(xd - 5.0, xd + 5.0, YI1 - 3.0, YI1 + 0.01, ZG - 0.01, ZG + 7.0))
    parts.append(box(xd - 5.4, xd + 5.4, YI1 - 3.4, YI1 + 0.01, ZG + 7.0, ZG + 7.8))
    parts.append(hearth(0.0, 0.0, ZG).rotate((0, 0, 90)).translate((XI0, 18.0, 0)))
    # drawing room (right): settee, low table, fireplace, bookshelves
    xr = (XI1 + XP) / 2
    settee = U([box(xr - 6.0, xr + 6.0, 24.0, 27.0, ZG - 0.01, ZG + 3.6),
                box(xr - 6.0, xr + 6.0, 26.0, 27.6, ZG - 0.01, ZG + 7.0),
                box(xr - 6.0, xr - 4.8, 24.0, 27.6, ZG - 0.01, ZG + 5.2),
                box(xr + 4.8, xr + 6.0, 24.0, 27.6, ZG - 0.01, ZG + 5.2)])
    parts.append(settee)
    parts.append(table(xr, 19.0, ZG, 7.0, 4.0, 3.6))
    parts.append(hearth(0.0, 0.0, ZG).rotate((0, 0, -90)).translate((XI1, 20.0, 0)))
    for z in (ZG + 10.0, ZG + 16.0, ZG + 22.0):
        parts.append(shelf(XP + 1.0, XI1 - 1.0, YI1, z))
        bw = fdm_pick(1.0, 1.4)
        for x in np.arange(XP + 2.0, XI1 - 2.0, bw + 0.4):                  # books
            parts.append(box(x, x + bw, YI1 - 1.8, YI1, z + 0.99, z + 1.0 + 2.2 + 0.4 * ((x * 7) % 1)))
    return U(parts)


def door_leaves():
    """#608: two panelled door leaves standing open inward against the hall, hinged at the reveal."""
    lt = fdm_pick(0.8, 1.1)
    parts = []
    hw_ = 4.5
    for s in (-1, 1):
        leaf = box(0, hw_ - 0.2, 0, lt, ZG + 0.1, ZG + 24.0)
        pan = [box(0.8, hw_ - 1.0, -0.3, 0.05, z0, z1) for z0, z1 in ((ZG + 2.0, ZG + 11.0), (ZG + 13.0, ZG + 22.0))]
        lf = U([leaf] + pan)
        lf = lf.rotate((0, 0, 90)) if s > 0 else lf.mirror((1, 0, 0)).rotate((0, 0, -90))
        parts.append(lf.translate((s * (hw_ + lt + 0.05), YF + T - 0.2, 0)))
    return U(parts)


def steps():
    """Two broad entrance steps before the door."""
    return U([box(-7.5, 7.5, YF - 3.4, YF + 0.01, ZG - 0.4, ZG + 0.4),
              box(-6.0, 6.0, YF - 1.7, YF + 0.01, ZG - 0.4, ZG + 0.8)])


# ------------------------------------------------------------------ garden
def coping(x0, x1, y0, y1, z):
    o = 0.5
    return U([Manifold.batch_hull([box(x0, x1, y0, y1, z - 0.01, z), box(x0 - o, x1 + o, y0 - o, y1 + o, z + o, z + o + 0.01)]),
              box(x0 - o, x1 + o, y0 - o, y1 + o, z + o, z + 1.3)])


def garden_wall(rng):
    t = 1.8
    gx = 5.0                                         # gate half width
    runs = [(-GW_X, -gx, GW_Y0, GW_Y0 + t), (gx, GW_X, GW_Y0, GW_Y0 + t),
            (-GW_X, -GW_X + t, GW_Y0, YF + 0.5), (GW_X - t, GW_X, GW_Y0, YF + 0.5)]
    parts = []
    for x0, x1, y0, y1 in runs:
        w = box(x0, x1, y0, y1, ZG - 0.4, GW_H)
        jg = fdm_pick(0.3, 0.55)
        cuts = []
        for z in np.arange(ZG + 2.6, GW_H - 0.5, 2.6):          # coursing lines on both faces
            cuts.append(box(x0 - 1, x1 + 1, y0 - 1, y1 + 1, z - jg / 2, z + jg / 2) - box(x0 + 0.3, x1 - 0.3, y0 + 0.3, y1 - 0.3, z - 1, z + 1))
        parts += [D(w, cuts), coping(x0, x1, y0, y1, GW_H)]
    # gate piers, ball finials and a wrought-iron arch
    for s in (-1, 1):
        px = s * (gx + 1.8)
        parts.append(box(px - 1.8, px + 1.8, GW_Y0 - 0.6, GW_Y0 + t + 0.6, ZG - 0.4, GW_H + 4.0))
        parts.append(Manifold.batch_hull([box(px - 2.2, px + 2.2, GW_Y0 - 1.0, GW_Y0 + t + 1.0, GW_H + 4.0, GW_H + 4.6),
                                          box(px - 1.0, px + 1.0, GW_Y0 + 0.1, GW_Y0 + t - 0.1, GW_H + 5.4, GW_H + 5.41)]))
        parts.append(Manifold.sphere(1.4, config.seg(24)).translate((px, GW_Y0 + t / 2, GW_H + 6.6)))
    ar = fdm_pick(0.5, 0.6)
    yc = GW_Y0 + t / 2
    za = GW_H + 6.0
    pts = [(gx * math.cos(a), za + 6.0 * math.sin(a)) for a in np.linspace(0, math.pi, 9)]
    for (xa, za_), (xb, zb_) in zip(pts[:-1], pts[1:]):
        parts.append(rod((xa, yc, za_), (xb, yc, zb_), ar, config.seg(12)))
    for s in (-1, 1):
        parts.append(rod((s * gx, yc, GW_H + 1.0), (s * gx, yc, za + 0.1), ar, config.seg(12)))
    parts.append(Manifold.sphere(0.9, config.seg(16)).translate((0, yc, za + 6.6)))
    # #608: piers along the runs with urns on their caps, and a wrought-iron gate standing open
    def urn(x, y, z):
        sg = config.seg(20)
        return U([cyl(x, y, z - 0.01, 0.9, 0.6, sg), cyl(x, y, z + 0.55, fdm_pick(0.45, 0.65), 0.6, sg),
                  Manifold.sphere(1.1, sg).scale((1, 1, 0.9)).translate((x, y, z + 1.9)), cyl(x, y, z + 2.6, 1.0, 0.5, sg)])
    pier_pts = [(x, GW_Y0 + t / 2) for x in (-29.0, -18.0, 18.0, 29.0)] + [(sx * (GW_X - t / 2), y) for sx in (-1, 1) for y in (-22.0, -6.0)]
    for x, y in pier_pts:
        parts.append(box(x - 1.4, x + 1.4, y - 1.4, y + 1.4, ZG - 0.4, GW_H + 1.6))
        parts.append(box(x - 1.8, x + 1.8, y - 1.8, y + 1.8, GW_H + 1.6, GW_H + 2.2))
        parts.append(urn(x, y, GW_H + 2.2))
    gb = fdm_pick(0.5, 1.0)
    for s in (-1, 1):
        lw = gx - 0.3
        leaf = [box(0, lw, -gb / 2, gb / 2, z, z + gb) for z in (ZG + 1.0, ZG + 4.5, GW_H + 1.4)]
        leaf += [box(x - gb / 2, x + gb / 2, -gb / 2, gb / 2, ZG + 1.0, GW_H + 2.4) for x in np.arange(0.2 + gb / 2, lw, fdm_pick(1.2, 1.8))]
        leaf += [Manifold.sphere(gb * 0.9, 10).translate((x, 0, GW_H + 2.6)) for x in np.arange(0.2 + gb / 2, lw, fdm_pick(1.2, 1.8))]
        lf = U(leaf)
        lf = lf.rotate((0, 0, 70)) if s < 0 else lf.mirror((1, 0, 0)).rotate((0, 0, -70))
        parts.append(lf.translate((s * (gx + 0.05) * 1.0 - s * 0.0, yc, 0)))
    return U(parts)


def hedge(x0, x1, y0, y1, h=2.6):
    """Clipped box hedge with a rounded top."""
    w = min(x1 - x0, y1 - y0)
    r = w / 2
    body = box(x0, x1, y0, y1, ZG - 0.2, ZG + h - r)
    if x1 - x0 > y1 - y0:
        top = Manifold.cylinder(x1 - x0, r, r, config.seg(16)).rotate((0, 90, 0)).translate((x0, (y0 + y1) / 2, ZG + h - r))
    else:
        top = Manifold.cylinder(y1 - y0, r, r, config.seg(16)).rotate((-90, 0, 0)).translate(((x0 + x1) / 2, y0, ZG + h - r))
    return U([body, top])


def parterre(rng):
    """Four box-hedged beds round the fountain crossing, a topiary cone at each bed's outer corner
    and a clipped ball at the inner one; gravel walks are the plain plate between them."""
    parts = []
    hw = 1.6                                        # hedge width
    walk = 4.0                                      # half width of the cross walks
    xa, xb = walk, GW_X - 1.8 - 2.6
    ya0, yb0 = FY + walk, YF - 3.6                  # back beds
    ya1, yb1 = GW_Y0 + 1.8 + 2.6, FY - walk         # front beds
    for s in (-1, 1):
        for (y0, y1) in ((ya0, yb0), (ya1, yb1)):
            x0, x1 = sorted((s * xa, s * xb))
            # hedge frame, trimmed round the fountain basin at the inner corner
            frame = [hedge(x0, x1, y0, y0 + hw), hedge(x0, x1, y1 - hw, y1), hedge(x0, x0 + hw, y0, y1), hedge(x1 - hw, x1, y0, y1)]
            fr = D(U(frame), [cyl(FX, FY, ZG - 1, 9.5, 10, config.seg(48))])
            parts.append(fr)
            # bed soil, raised a touch, with planting dots
            bz = fdm_pick(0.6, 1.1)
            bed = box(x0 + hw, x1 - hw, y0 + hw, y1 - hw, ZG - 0.2, ZG + bz)
            bed = D(bed, [cyl(FX, FY, ZG - 1, 9.5, 10, config.seg(48))])
            parts.append(bed)
            for _ in range(0 if config.FDM else 10):          # planting dots: resin only
                x, y = rng.uniform(x0 + hw + 1.0, x1 - hw - 1.0), rng.uniform(y0 + hw + 1.0, y1 - hw - 1.0)
                if math.hypot(x - FX, y - FY) > 10.5:
                    parts.append(Manifold.sphere(0.6, 10).scale((1, 1, 0.8)).translate((x, y, ZG + bz)))
            # #608: a knot pattern of low clipped box across the bed (a diamond and a cross), and gravel
            # stipple on the walks (resin)
            kr = fdm_pick(0.55, 0.7)
            bx0, bx1, by0, by1 = x0 + hw, x1 - hw, y0 + hw, y1 - hw
            mx, my = (bx0 + bx1) / 2, (by0 + by1) / 2
            knot = [rod((mx, by0, ZG + bz), (bx1, my, ZG + bz), kr, 8), rod((bx1, my, ZG + bz), (mx, by1, ZG + bz), kr, 8),
                    rod((mx, by1, ZG + bz), (bx0, my, ZG + bz), kr, 8), rod((bx0, my, ZG + bz), (mx, by0, ZG + bz), kr, 8),
                    rod((mx, by0, ZG + bz), (mx, by1, ZG + bz), kr, 8), rod((bx0, my, ZG + bz), (bx1, my, ZG + bz), kr, 8)]
            parts.append(D(U(knot), [cyl(FX, FY, ZG - 1, 9.5, 10, config.seg(48))]))
            # topiary cone at the outer corner, ball at the inner corner
            cx_o, cy_o = (x1 - 2.6 if s > 0 else x0 + 2.6), (y1 - 2.6 if y0 > FY else y0 + 2.6)
            parts.append(cyl(cx_o, cy_o, ZG + 0.5, 0.8, 1.2, config.seg(16)))
            parts.append(Manifold.cylinder(6.5, 2.0, 0.3, config.seg(24)).translate((cx_o, cy_o, ZG + 1.6)))
            cx_i, cy_i = (x0 + 3.0 if s > 0 else x1 - 3.0), (y0 + 3.0 if y0 > FY else y1 - 3.0)
            if math.hypot(cx_i - FX, cy_i - FY) > 11.5:
                parts.append(cyl(cx_i, cy_i, ZG + 0.5, 0.7, 1.4, config.seg(16)))
                parts.append(Manifold.sphere(1.8, config.seg(24)).translate((cx_i, cy_i, ZG + 3.4)))
    if not config.FDM:
        for _ in range(160):                                  # gravel stipple on the cross walks
            if rng.random() < 0.5:
                x, y = rng.uniform(-walk + 0.6, walk - 0.6), rng.uniform(GW_Y0 + 2.4, YF - 4.0)
            else:
                x, y = rng.uniform(-GW_X + 2.4, GW_X - 2.4), rng.uniform(FY - walk + 0.6, FY + walk - 0.6)
            if math.hypot(x - FX, y - FY) > 8.6:
                parts.append(Manifold.sphere(0.3, 6).scale((1, 1, 0.6)).translate((x, y, ZG)))
    return U(parts)


def fountain():
    """Octagonal basin with rippled water, a pedestal bowl and a spray finial."""
    r = 7.5
    seg8 = 8
    zb = ZG + 3.0
    basin = Manifold.cylinder(zb - ZG + 0.4, r, r, seg8).rotate((0, 0, 22.5)).translate((FX, FY, ZG - 0.4))
    inner = Manifold.cylinder(5, r - 1.4, r - 1.4, seg8).rotate((0, 0, 22.5)).translate((FX, FY, zb - 1.0))
    cap = Manifold.cylinder(0.8, r + 0.4, r + 0.4, seg8).rotate((0, 0, 22.5)).translate((FX, FY, zb - 0.01))
    cap = cap - Manifold.cylinder(5, r - 1.4, r - 1.4, seg8).rotate((0, 0, 22.5)).translate((FX, FY, zb - 1))
    water_z = zb - 1.0
    basin = D(basin, [inner, ripples(FX, FY, water_z, 2.2, r - 1.6)])
    seg = config.seg(48)
    ped = U([cyl(FX, FY, water_z - 0.01, 1.4, 6.0, seg), cyl(FX, FY, water_z - 0.01, 2.0, 1.0, seg)])
    zl = water_z + 8.4
    depth = 2.6
    bowl = Manifold.cylinder(depth, 1.4, 4.0, seg).translate((FX, FY, zl - 1.0 - depth))
    rim = cyl(FX, FY, zl - 1.0, 4.4, 1.0, seg)
    bowl = U([bowl, rim]) - cyl(FX, FY, zl - 0.8, fdm_pick(3.2, 2.8), 5, seg)
    jet = U([cyl(FX, FY, zl - 1.5, 0.9, 3.0, config.seg(24)), Manifold.sphere(1.3, config.seg(24)).translate((FX, FY, zl + 2.2)),
             Manifold.cylinder(1.6, 0.4, 1.6, config.seg(24)).translate((FX, FY, zl + 2.8))])
    return U([basin, cap, ped, bowl, jet])


def bench(cx, cy):
    """Stone bench along x: two end blocks and a seat slab with a 0.5 mm nosing."""
    parts = [box(cx + s * 3.0 - 0.8, cx + s * 3.0 + 0.8, cy - 1.0, cy + 1.0, ZG - 0.2, ZG + 3.0) for s in (-1, 1)]
    parts.append(box(cx - 4.2, cx + 4.2, cy - 1.5, cy + 1.5, ZG + 3.0, ZG + 4.0))
    return U(parts)


def ground(rng):
    # drafted ashlar without quoins: the stones stop 1.2 mm short of each angle, and plain
    # rusticated angle strips cover the corners (overlapping quoins left slivers in FDM)
    # #608: a rusticated ground storey (deep horizontal V-bands every 3.2 mm, stopped 1.2 mm clear of
    # each opening's dressing) separates it from the ashlar upper storey; it replaces the drafted ashlar
    shell = faced_shell(X0, X1, YF, YB, ZG - 0.4, TZ1, ZG, GROUND_OPS, lambda f, L, i: None)
    vb = fdm_pick(0.7, 0.9)
    bands = []
    for f, L in (("front", W), ("back", W), ("left", DP), ("right", DP)):
        g = []
        for z in np.arange(ZG + 3.2, TZ1 - 1.0, 3.2):
            g.append(Manifold.batch_hull([box(-L / 2 - 1, L / 2 + 1, -1.0, -0.99, z - vb, z + vb),
                                          box(-L / 2 - 1, L / 2 + 1, 0.0, fdm_pick(0.45, 0.5), z - 0.05, z + 0.05)]))   # V groove
        clr = [box(o["u"] - o["w"] / 2 - 2.8, o["u"] + o["w"] / 2 + 2.8, -3, 3, o["z0"] - 2.4, o["z0"] + o["h"] + 2.8) for o in GROUND_OPS.get(f, [])]
        if f == "front":
            clr.append(box(-10.2, 10.2, -3, 3, ZG - 1, TZ1 + 1))          # the column door surround
        bands.append(face_xf(D(U(g), clr), f, X0, X1, YF, YB))
    shell = D(shell, bands)
    angles = [box(x - 1.6, x + 1.6, y - 1.6, y + 1.6, ZG - 0.4, TZ1) for x in (X0 + 1.2, X1 - 1.2) for y in (YF + 1.2, YB - 1.2)]
    shell = U([shell] + angles)
    parts = [plate(HX, HY, rng, size=4.0), shell, box(XI0, XI1, YI0, YI1, ZG - 0.4, ZG),
             partitions(), stair_hall(), rooms(), steps(),
             face_xf(_column_door(0.0, ZG, 30.5), "front", X0, X1, YF, YB), door_leaves(),
             garden_wall(rng), parterre(rng), fountain(), bench(-14.0, FY - 0.5),
             bench(14.0, FY - 0.5)]
    return U(parts)


# ------------------------------------------------------------------ upper storey
def four_poster(x0, x1, y0, y1, z):
    pr = fdm_pick(0.6, 0.7)
    parts = [bed(x0, x1, y0, y1, z)]
    for x in (x0 + pr, x1 - pr):
        for y in (y0 + pr, y1 - pr):
            parts.append(box(x - pr, x + pr, y - pr, y + pr, z - 0.4, z + 13.0))
    parts.append(box(x0, x1, y0, y1, z + 12.6, z + 13.8) - box(x0 + 1.2, x1 - 1.2, y0 + 1.2, y1 - 1.2, z, z + 20))
    return U(parts)


def upper(rng):
    h = TZ2 - TZ1
    faces = {"front": [win("window", u, 7.0, 5.4, 12.0) for u in WIN_U + (0.0,)],
             "back": [win("window", u, 7.0, 5.4, 12.0) for u in (-18.0, 18.0)],
             "left": [win("window", 0.0, 7.0, 5.4, 12.0)], "right": [win("window", 0.0, 7.0, 5.4, 12.0)]}
    w = masonry_walls(W, DP, h, faces, "ashlar", rng).translate((0, YC, TZ1))
    zf = TZ1 + FLOOR
    well = box(XP - 8.0, XP + 0.3, YI1 - 5.3, YI1 + 0.01, TZ1 - 1, zf + 0.01)
    w = D(w, [floorboards(W, DP, FLOOR).translate((0, YC, TZ1)), well])
    lip = lip_frame(W, DP, TZ1 + 0.01, 3.01).translate((0, YC, 0))
    lip = D(lip, [box(XP - 8.5, XP + 3.0, YI1 - 6.0, YI1 + 3, TZ1 - 5, TZ1 + 1)])
    parts = [w, lip]
    pr = fdm_pick(0.6, 0.7)
    yr = YI1 - 5.8
    for x in np.linspace(XP - 8.0, XP, 4):
        parts.append(box(x - pr, x + pr, yr - pr, yr + pr, zf - 0.01, zf + 6.0))
    parts.append(box(XP - 8.6, XP + 0.6, yr - 0.7, yr + 0.7, zf + 5.0, zf + 6.2))
    for f, L in (("front", W), ("back", W), ("left", DP), ("right", DP)):
        parts.append(face_xf(cornice(-L / 2, L / 2, TZ2, out=1.2, h=1.4), f, X0, X1, YF, YB))
        sc = box(-L / 2, L / 2, -0.8, 0.3, TZ1 + 1.6, TZ1 + 2.8) + cove(-L / 2, L / 2, TZ1 + 1.6, 0.8)
        parts.append(face_xf(sc, f, X0, X1, YF, YB))
    parts.append(face_xf(_balconette(0.0, TZ1 + 6.0), "front", X0, X1, YF, YB))
    # #608: architraves and pediments over the upper windows
    af = fdm_pick(0.9, 1.2)
    for f, ops in faces.items():
        for o in ops:
            u, z0, ww, hh = o["u"], TZ1 + o["z0"], o["w"], o["h"]
            arch = box(u - ww / 2 - af, u + ww / 2 + af, -0.6, 0.3, z0 - 0.2, z0 + hh + af) - box(u - ww / 2, u + ww / 2, -1, 1, z0 - 1, z0 + hh)
            parts.append(face_xf(U([arch, _pediment(u, z0 + hh + af, ww + 2 * af + 1.2)]), f, X0, X1, YF, YB))
    # partitions: hall/landing in the middle
    for s in (-1, 1):
        x = s * (XP + 2.0)
        p = box(x - 0.6, x + 0.6, YI0 - 0.01, YI1 + 0.01, zf - 0.01, TZ2 - 0.6)
        parts.append(D(p, [box(x - 2, x + 2, YI0 + 3.0, YI0 + 10.0, zf, zf + 20.0)]))
    parts.append(four_poster(-24.0, -14.0, 22.0, YI1, zf))
    parts.append(chest(-24.0, -18.0, 17.0, 20.0, zf, h=3.2))
    parts.append(box(XI0, XI0 + 3.4, YI0 + 1.0, YI0 + 8.0, zf - 0.01, zf + 13.0))      # wardrobe
    parts.append(bed(16.0, 24.0, 24.0, YI1, zf))
    parts.append(chest(16.0, 21.0, 20.0, 23.0, zf, h=3.2))
    parts.append(table(23.0, 13.5, zf, 6.0, 3.6, 6.4))
    parts.append(stool(19.0, 13.5, zf))
    return U(parts)


# ------------------------------------------------------------------ roof
def chimney_stack(cx, cy, z0, z1, rng):
    """Stone chimney stack of four flues: a shaft with banded courses, an oversailing cap and four
    pots."""
    hx, hy = 3.6, 2.6
    shaft = box(cx - hx, cx + hx, cy - hy, cy + hy, z0, z1)
    g = fdm_pick(0.3, 0.5)
    bands = [box(cx - hx - 1, cx + hx + 1, cy - hy - 1, cy + hy + 1, z, z + g) - box(cx - hx + 0.3, cx + hx - 0.3, cy - hy + 0.3, cy + hy - 0.3, z - 1, z + 1)
             for z in np.arange(z0 + 4.0, z1 - 1.5, 2.4)]
    shaft = D(shaft, bands)
    cap = Manifold.batch_hull([box(cx - hx, cx + hx, cy - hy, cy + hy, z1 - 0.01, z1),
                               box(cx - hx - 0.6, cx + hx + 0.6, cy - hy - 0.6, cy + hy + 0.6, z1 + 0.6, z1 + 0.61)])
    cap = U([cap, box(cx - hx - 0.6, cx + hx + 0.6, cy - hy - 0.6, cy + hy + 0.6, z1 + 0.6, z1 + 1.4)])
    pots = []
    for dx in (-2.0, 2.0):
        for dy in (-1.2, 1.2):
            p = cyl(cx + dx, cy + dy, z1 + 1.39, 0.95, 2.4, config.seg(16))
            pots.append(p if config.FDM else p - cyl(cx + dx, cy + dy, z1 + 2.4, 0.45, 2, config.seg(12)))
    return U([shaft, cap] + pots)


def dormer(e, hw):
    """Small gabled dormer on the front (-y) slope of the 45-degree roof (ridge along x, shell depth
    DP): cheeks clipped to the slope, a gable under the ridge, a recessed window with one mullion
    and a sill. Roof-local, centred on x = e."""
    half = DP / 2
    yf = -(half - 1.2)
    keep = prism([(-half - 3, hw - 3), (0.0, hw + half), (0.0, hw + 80), (-half - 3, hw + 80)], -60, 60)
    zt = hw + 10.0
    body = box(e - 3.2, e + 3.2, yf, -2.0, hw + 1.0, zt) ^ keep
    XZ = [[1, 0, 0], [0, 0, -1], [0, 1, 0]]
    ev = fdm_pick(0.8, 1.2)                          # blunt eaves on the dormer roof
    gable = prism([(e - 3.8, zt - 0.01), (e + 3.8, zt - 0.01), (e + 3.8, zt + ev), (e, zt + ev + 3.8), (e - 3.8, zt + ev)],
                  2.0, -yf + 0.6, A=XZ)
    rec = box(e - 1.9, e + 1.9, yf - 1, yf + 1.0, hw + 5.6, zt - 1.0)
    m = fdm_pick(0.5, 0.5)
    bar = box(e - m, e + m, yf - 0.2, yf + 1.1, hw + 5.6, zt - 1.0)
    sill = box(e - 2.6, e + 2.6, yf - 0.8, yf + 0.01, hw + 5.0, hw + 5.7)
    return U([D(U([body, gable]), [rec]), bar, sill])


def roof(rng):
    r, info = gable_roof(W, DP, TZ2, rng, pitch=45.0, kind="slate", oe=1.6, gable="stone")
    dorm = [dormer(e, TZ2) for e in (-18.0, 18.0)]
    dorm += [dormer(e, TZ2).mirror((0, 1, 0)) for e in (-10.0, 10.0)]
    top = info["ridge_top"] + 5.0
    stacks = [chimney_stack(s * (W / 2 - T - 4.4), 0.0, TZ2 - 3.0, top, rng) for s in (-1, 1)]
    # #608: a pedimented centre gable on the front slope over the centre bay: a triangular front
    # with a raking cornice and an oculus, running back into the slope (the centre dormer moves aside)
    XZ = [[1, 0, 0], [0, 0, -1], [0, 1, 0]]
    yf, pw_, ph = -DP / 2 - 1.6, 10.5, 9.0
    ped = prism([(-pw_, TZ2), (pw_, TZ2), (pw_, TZ2 + 1.4), (0.0, TZ2 + ph), (-pw_, TZ2 + 1.4)], -(yf + 9.0), -yf, A=XZ)   # blunt ends
    rake = prism([(-pw_ - 0.8, TZ2 - 0.01), (pw_ + 0.8, TZ2 - 0.01), (pw_ + 0.8, TZ2 + 1.6), (0.0, TZ2 + ph + 0.9), (-pw_ - 0.8, TZ2 + 1.6)],
                 -(yf + 1.0), -(yf - 0.8), A=XZ) - prism([(-pw_ + 1.0, TZ2 + 1.0), (pw_ - 1.0, TZ2 + 1.0), (0.0, TZ2 + ph - 1.2)], -(yf + 2.0), -(yf - 1.0), A=XZ)
    ro, ri = fdm_pick((1.9, 1.2), (2.1, 1.1))
    ocu = Manifold.cylinder(1.2, ro, ro, config.seg(32)).rotate((90, 0, 0)).translate((0, yf + 0.2, TZ2 + 4.0)) - \
        Manifold.cylinder(2.0, ri, ri, config.seg(32)).rotate((90, 0, 0)).translate((0, yf + 0.4, TZ2 + 4.0))
    return U([r, ped, rake, ocu] + dorm + stacks).translate((0, YC, 0))


@make_room(("ground", "upper"), ("upper", "roof"))
def manor(seed=221):
    rng = np.random.default_rng(seed)
    return {"ground": ground(rng), "upper": upper(rng), "roof": roof(rng)}


manor.open_view = (("roof",), ("upper", "roof"))
manor.open_el = 60.0

CAPITAL_MANOR = {
    "capital_manor": ("Noble's Manor", (3, 3), manor),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_manor.py",
#  "items": [
#   {"id": "village:capital_manor", "name": "Noble's Manor", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/capital_manor.jpg", "function": "manor",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///

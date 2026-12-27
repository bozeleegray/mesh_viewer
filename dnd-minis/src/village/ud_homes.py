"""Underdark Cavern City (#99), batch 1: Stalagmite House (#100), Fungus Farm (#101), Noble House Spire (#102).

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from detailkit.sdf import Displace, Ellipsoid, Func, Noise3
from village.ud_kit import (PH, ball, basket, bed, bracket, cabinet, cave_plate, chest, crescent, crystals, emblem, foot, fungi,
                            glow_lamp, hearth, lancet, lathe, morel, polar, portal, puffball, rock, room, seat_cut, seat_plug,
                            small_spire, spider, spire, stool, table, toadstool, trumpet, turn, urn, web_panel)
from village.vkit import D, U, box, cyl, cyl_y, face_len, on_face, pointed_shape, rod, stone_texture
from village.vkit_fit import make_room
from village.vkit_arch import column


def paving(x, y, r, z, rng):
    """Joint grooves of a round flagged floor: two rings and staggered radial joints."""
    g = fdm_pick(0.3, 0.5)
    out = []
    rs = [r * 0.3, r * 0.65, r + 0.5]
    for q in rs[:2]:
        out.append(cyl(x, y, z - 0.35, q + g / 2, 1.0, config.seg(48)) - cyl(x, y, z - 1, q - g / 2, 3, config.seg(48)))
    for (a, b), n in zip(zip(rs[:-1], rs[1:]), (7, 13)):
        t0 = rng.uniform(0, 50)
        out += [turn(box(-g / 2, g / 2, -b, -a, z - 0.35, z + 0.6), x, y, t0 + 360 * k / n + rng.uniform(-4, 4)) for k in range(n)]
    return U(out)


def path(pts, rng, z=PH, r=(1.9, 2.7)):
    """Worn stepping slabs."""
    return U([Manifold.cylinder(1.0, float(q := rng.uniform(*r)), q - 0.4, 7).rotate((0, 0, float(rng.uniform(0, 50))))
              .translate((x, y, z - 0.25)) for x, y in pts])


# ------------------------------------------------------------------ Stalagmite House
@make_room(("upper", "cap"))
def stalagmite_house(seed=100):
    """Stalagmite House (#100), 2x2. Pieces: ground, upper, cap."""
    rng = np.random.default_rng(seed)
    cx, cy, Z1, Z2 = 0.0, 3.0, 40.0, 72.0
    prof = [(0, 21.0), (6, 19.6), (20, 18.4), (Z1, 16.8), (Z2, 12.4), (Z2 + 4, 12.1), (90, 8.0), (104, 3.8), (116, 0.7)]
    R = lambda z: float(np.interp(z, *zip(*prof)))
    S = lambda a, b: (R(a) - R(b)) / (b - a)
    ops = [("add", spire(cx, cy, prof, seed, 13, 1.1), 0.0)]
    for x, y, h, r in ((-17, 12, 46, 6.0), (15.5, 15, 34, 5.4), (17.5, -4.5, 22, 4.6), (-18.0, -7, 17, 4.2)):   # fused side growths
        ops.append(("add", spire(x, y, [(0, r + 1.6), (4, r), (h * 0.6, r * 0.6), (h, 0.7)], seed + int(h), 7, 0.7,
                                 lean=(-0.12 * x, -0.12 * (y - cy))), 3.0))
    body = rock(ops) ^ box(-25.2, 25.2, -25.2, 25.2, 0, 200)
    plate = cave_plate(2, 2, seed, flat=[(0, -20, 6)], puddles=[(15.5, -18.5, 5.2, 3.4), (-20.5, 21.0, 3.0, 2.6)],
                       spires=[(-21, -20.5, 9, 1.9), (-17.2, -22.2, 5, 1.4), (22.6, -12.5, 6, 1.5), (22.0, 21.5, 11, 2.0), (6, 23, 5, 1.4)])
    r0, r1, r2 = R(PH) - 3.4, R(Z1) - 3.0, R(Z2) - 3.0

    # ---- ground storey
    ps, pc = portal(12.0, 31.0, cy - R(2) - 1.4, cy - 11.0)
    rm = room(cx, cy, r0, PH, r1, Z1 + 1)
    fr, cu = [ps], [pc]
    for a, z in ((62, 15), (-62, 15), (118, 20), (-122, 20)):
        f, c = lancet(cx, cy, a, z, 3.2, 13.0, R(z) + 0.9, R(z) - 6, slope=S(z, z + 13))
        fr.append(f)
        cu.append(c)
    g = D(U([(body ^ box(-99, 99, -99, 99, 0, Z1)), plate, U(fr) ^ box(-99, 99, -99, 99, 0, Z1)]), [rm, seat_cut(cx, cy, r1, Z1)] + cu
          + [paving(cx, cy, r0, PH, rng)])
    inside = [hearth(6.4, 7.0, PH), table(-6.4, 1.6, PH), stool(-10.6, -4.4, PH), stool(-2.0, 7.0, PH),
              cabinet(cx, cy, 180, r0, PH, 12, 24), cabinet(cx, cy, 90, r0, PH, 9, 12, rows=1),
              urn(-11.3, 10.0, PH, 2.0, 5.4), urn(-8.0, 13.2, PH, 1.6, 4.0)]
    outer = [fungi(-10.5, -21.0, PH + 0.2, rng, 5, 0.85), crystals(20.2, 4.5, PH, 6, 10, rng, 1.4),
             crystals(-22.0, 3.5, PH, 5, 7, rng, 1.2), glow_lamp(9.6, -21.6, PH), path([(0, -20.6), (1.2, -23.0)], rng)]
    for a, z, r in ((38, 27, 2.6), (44, 22.5, 2.0), (33.5, 19, 1.6), (150, 14, 2.6), (158, 19, 2.1), (-150, 28, 2.4), (-95, 30, 2.6), (-88, 25.5, 1.8)):
        outer.append(bracket(*polar(cx, cy, R(z) + 0.2, a), z, r, a))
    g = U([g] + inside + outer)

    # ---- upper storey: sleeping loft
    up = body ^ box(-99, 99, -99, 99, Z1, Z2)
    up = max(up.decompose(), key=lambda m: m.volume()) 
    fr, cu = [], []
    for a, z, w, h in ((0, Z1 + 9, 5.6, 17), (90, Z1 + 12, 3.0, 12), (-90, Z1 + 12, 3.0, 12), (180, Z1 + 12, 3.0, 12)):
        f, c = lancet(cx, cy, a, z, w, h, R(z) + 0.9, R(z) - 6, slope=S(z, z + 13))
        fr.append(f)
        cu.append(c)
    fz = Z1 + 2.0
    u = D(U([up] + fr), [room(cx, cy, r1, fz, r2, Z2 + 1), seat_cut(cx, cy, r2, Z2)] + cu + [paving(cx, cy, r1, fz, rng)])
    u = U([u, seat_plug(cx, cy, r1, Z1), web_panel(5.6, 17, Z1 + 9, -1.0, 0.2, spokes=8, rings=3).rotate((0, 0, 0)).translate((0, cy - R(Z1 + 9) + 1.4, 0)),
           bed(-6.2, cy + 0.4, fz, 8.0, 16.0), chest(8.0, 7.6, fz, 90, 6.5), stool(6.0, -4.6, fz, 5.0, 2.0), urn(4.6, 12.4, fz, 1.5, 4.2),
           lathe([(0, -0.1), (0.6, -0.1), (0.6, 2.0), (0, 2.8)], 6.0, -4.6, fz + 5.0, 12)])
    for a, z, r in ((48, 60, 2.0), (54, 56.4, 1.6), (-45, 50, 2.2), (-140, 58, 2.2), (-134, 54, 1.7), (138, 49, 2.0)):
        u = u + bracket(*polar(cx, cy, R(z) + 0.2, a), z, r, a)

    # ---- cap
    cap = body ^ box(-99, 99, -99, 99, Z2, 200)
    bl = [lancet(cx, cy, a, Z2 + 4, 2.6, 10, R(Z2 + 4) + 0.7, R(Z2 + 4) - 3, slope=S(Z2 + 4, Z2 + 14), blind=1.4) for a in (0, 90, 180, 270)]
    cap = U([D(U([cap] + [f for f, _ in bl]), [c for _, c in bl])] + [seat_plug(cx, cy, r2, Z2, bore=r2 - 2.2)])
    return {"ground": g, "upper": foot(u, cx, cy, R(Z1), Z1), "cap": foot(cap, cx, cy, R(Z2), Z2)}


stalagmite_house.open_view = (("cap",), ("cap", "upper"))

# ------------------------------------------------------------------ Fungus Farm
def _soil(x0, x1, y0, y1, z0, z1, seed):
    """Raked growing bed: lumpy mulch in long furrows."""
    n1 = Noise3(2.4, seed)

    def fn(X, Y, Z):
        h = z1 + 0.45 * n1(X, Y, 0 * X + 0 * Y) + 0.45 * np.cos((Y - y0) * 2 * math.pi / 3.2)
        return (Z - h) * 0.7
    return rock([("add", Func(fn, (x0, y0, z0 - 1), (x1, y1, z1 + 1.2)), 0.0)], 0.35) ^ box(x0, x1, y0, y1, z0, z1 + 5)


def _drystone(x0, x1, y0, y1, z0, z1, rng, sides=("front", "left", "right")):
    """Bed block faced with dry-laid stones on the given sides."""
    w, d = x1 - x0, y1 - y0
    m = [box(x0, x1, y0, y1, z0, z1)]
    for f in sides:
        t = stone_texture(face_len(f, w, d), z0, z1, rng, quoins=False, course=fdm_pick((2.4, 3.2), (3.4, 4.2)), length=fdm_pick((3.2, 6.5), (5.0, 9.0)), proud=fdm_pick((0.25, 0.7), (0.3, 0.5)), gap=fdm_pick(0.35, 0.7), least=2.8)
        m.append(on_face(t, f, w, d).translate(((x0 + x1) / 2, (y0 + y1) / 2, 0)))
    return U(m)


def _tool(kind, a, b, ang=0.0):
    """Long-handled tool from its head at a to the end of the haft at b."""
    r = fdm_pick(0.5, 0.6)
    a, b = np.array(a, float), np.array(b, float)
    out = [rod(a, b, r, 12), ball(*b, r * 1.25, seg=12)]
    x, y, z = a
    if kind == "rake":
        out.append(box(x - 2.4, x + 2.4, y - 0.6, y + 0.6, z - 0.2, z + 1.0))
        out += [box(x - 2.4 + q, x - 1.4 + q, y - 1.5, y + 0.5, z - 0.2, z + 0.9) for q in (0, 1.9, 3.8)]
    elif kind == "hoe":
        out.append(Manifold.batch_hull([box(x - 0.8, x + 0.8, y - 0.6, y + 0.6, z + 0.6, z + 1.8), box(x - 1.7, x + 1.7, y - 2.6, y - 1.6, z - 0.3, z + 0.7)]))
    else:
        out.append(Manifold.batch_hull([box(x - 1.6, x + 1.6, y - 0.5, y + 0.5, z + 0.8, z + 4.0), box(x - 0.8, x + 0.8, y - 0.5, y + 0.5, z - 0.4, z + 5.4)]))
    return U(out)


def fungus_farm(seed=101):
    """Fungus Farm (#101), 3x2. Pieces: base, shed_roof."""
    rng = np.random.default_rng(seed)
    sx, sy, ZS = 21.8, 8.0, 40.0
    prof = [(0, 12.8), (6, 11.5), (22, 10.7), (ZS, 10.4)]
    plate = cave_plate(3, 2, seed, flat=[(sx, -8, 7)], puddles=[(27.5, -18.5, 6.5, 3.6)],
                       spires=[(35.6, -22.8, 10, 2.0), (35.8, -9.5, 7, 1.7), (36.0, 22.6, 13, 2.2), (13.0, 23.0, 8, 1.9), (18.5, -23.0, 5, 1.4)],
                       ops=[("add", spire(sx, sy, prof, seed, 15, 0.7), 1.5)])
    # ---- terraces: three stepped beds
    X0, X1 = -37.4, 0.4
    beds = [(-7.5, 3.5, 6.0), (3.5, 14.0, 11.0), (14.0, 24.9, 16.0)]
    out = [plate]
    for k, (y0, y1, z) in enumerate(beds):
        out.append(_drystone(X0, X1, y0, 24.9, PH - 0.4, z, rng, ("front", "left") + (("back",) if k == 2 else ())))
        out.append(_soil(X0 + 1.8, X1 - 0.6, y0 + 1.9, min(y1 + 0.2, 23.4), z - 0.4, z + 0.5, seed + k))
        xs = X0 - 0.2                                     # coping slabs
        while xs < X1 - 0.5:
            xe = min(xs + rng.uniform(*fdm_pick((4.5, 7.5), (6.5, 9.5))), X1)
            xe = X1 if X1 - xe < 3.5 else xe
            out.append(box(xs + 0.2, xe - 0.2, y0 - 0.9, y0 + 1.9, z - 0.3, z + 1.0 + rng.uniform(0, 0.4)))
            xs = xe
    B1, B2, B3 = [b[2] + 0.4 for b in beds]
    big = [toadstool(-29, 19.2, B3, 13.0, 6.6, 2.0, spots=rng, seg=48), toadstool(-13.5, 20.2, B3, 18.0, 5.0, 1.6, spots=rng, seg=48), toadstool(-20.2, 18.4, B3, 7.5, 3.6, spots=rng),
           toadstool(-4.8, 19.6, B3, 9.0, 4.2, spots=rng), toadstool(-34.2, 22.0, B3, 5.0, 2.2), toadstool(-9.0, 17.6, B3, 4.0, 1.9)]
    big += [trumpet(-31.5, 8.6, B2, 10.5, 4.2), trumpet(-23.0, 9.4, B2, 13.0, 4.8), trumpet(-14.5, 8.4, B2, 9.0, 3.8), trumpet(-6.5, 9.2, B2, 11.5, 4.2),
            trumpet(-27.0, 6.9, B2, 5.0, 2.0), trumpet(-18.6, 7.0, B2, 5.6, 2.2), trumpet(-10.4, 7.1, B2, 5.0, 2.0), trumpet(-2.2, 7.3, B2, 5.2, 2.0)]
    big += [puffball(-32.0, -1.5, B1, 3.2), puffball(-26.2, -2.6, B1, 2.2), puffball(-22.6, 0.4, B1, 2.7), morel(-16.6, -2.0, B1, 9.5, 2.9),
            morel(-11.6, 0.2, B1, 7.0, 2.3), morel(-8.0, -3.0, B1, 5.4, 1.9), puffball(-3.6, -0.8, B1, 2.6)]
    out += big
    # ---- irrigation: spring basin, stepped cascade, channel along the front, sluice
    cx0, cx1 = 0.4, 7.4
    cas = [_drystone(cx0, cx1, y0, 24.9, PH - 0.4, z + 1.6, rng, ("front", "right") + (("back",) if k == 2 else ())) for k, (y0, _, z) in enumerate(beds)]
    chan = _drystone(X0, cx1, -14.0, -7.4, PH - 0.4, PH + 3.4, rng, ("front", "left", "right"))
    cx = (cx0 + cx1) / 2
    cw = 1.9
    cut = [box(cx - cw, cx + cw, y0 - 2, min(y1 + 0.1, 22.4), z + 0.2, z + 9) for y0, y1, z in beds]
    cut += [box(X0 + 2.4, cx + cw, -12.4, -9.0, PH + 1.6, PH + 9), box(cx - cw, cx + cw, -12.4, -7.3, PH + 1.6, PH + 20),
            cyl(cx, 19.6, beds[2][2] + 0.2, 2.6, 9, config.seg(32))]
    water = [Manifold.batch_hull([box(cx - cw + 0.1, cx + cw - 0.1, y0 - 1.7, y0 + 0.4, z0, z0 + 0.1), box(cx - cw + 0.1, cx + cw - 0.1, y0 - 0.5, y0 + 0.4, z1 + 0.5, z1 + 0.6)])
             for (y0, z0, z1) in ((-7.5, PH + 1.4, 6.0), (3.5, 6.0, 11.0), (14.0, 11.0, 16.0))]
    water += [cyl_y(x, PH + 1.3, 0.55, -12.4, -9.0, 12) for x in np.arange(X0 + 5, cx1 - 6, 3.1)]   # ripples
    water += [cyl_y(cx + q, z + 0.05, 0.4, y0 + 0.5, min(y1, 22), 10) for y0, y1, z in beds for q in (-0.9, 0.7)]
    out += [D(U(cas + [chan]), cut)] + water
    gx = -6.0                                                       # sluice gate
    out += [box(gx - 0.9, gx + 0.9, y - 1.0, y + 1.0, PH, PH + 12.0) for y in (-13.0, -8.4)]
    out += [box(gx - 1.2, gx + 1.2, -14.4, -7.0, PH + 11.4, PH + 13.2), box(gx - 0.6, gx + 0.6, -12.6, -8.8, PH + 1.2, PH + 8.2)]
    out += [box(gx - 0.9, gx + 0.9, -12.6, -8.8, PH + q, PH + q + 1.1) for q in (3.0, 6.6)]
    out += [cyl(gx, -10.7, PH + 7.5, fdm_pick(0.7, 0.8), 8.4, 16), cyl_y(gx, PH + 15.4, fdm_pick(0.6, 0.75), -12.9, -8.5, 16)]
    out += [box(-20.5, -13.5, -14.6, -6.8, PH + 3.2, PH + 4.6) - box(-17.2, -16.8, -20, 0, PH + 4.2, PH + 9)]                  # slab bridge
    out += [box(-19.8, -14.2, -16.8, -14.2, PH - 0.3, PH + 2.2)]
    base = U(out)

    # ---- tool shed in a hollow stalk
    r0, r1 = 8.6, 7.5
    ps, pc = portal(11.0, 31.0, sy - 13.4, sy - 5.0, u=sx, crest="knob")
    ws = [lancet(sx, sy, a, 14, 3.0, 12.0, 11.4, 7.0) for a in (90, 180, -90)]
    base = D(U([base, ps] + [f for f, _ in ws]), [room(sx, sy, r0, PH, r1, ZS + 1, 10, 0.4), seat_cut(sx, sy, r1, ZS), pc, paving(sx, sy, r0, PH, rng)] + [c for _, c in ws])
    fur = [box(-r0 - 1, r0 + 1, 5.2, 9.5, 30.0, 31.6) ^ cyl(0, 0, 0, r0 + 0.8, 60, 48),
           Manifold.batch_hull([box(-6.4, 6.4, 7.0, 9.5, 27.0, 27.1), box(-6.4, 6.4, 5.2, 9.5, 30.0, 30.1)]) ^ cyl(0, 0, 0, r0 + 0.8, 60, 48)]
    fur += [urn(q, 6.6, 31.5, 1.2, 3.2) for q in (-3.0, 0.0, 3.0)]
    fur = [m.translate((sx, sy, 0)) for m in fur]
    fur += [_tool("rake", (sx - 5.2, sy + 1.0, PH + 0.1), (sx - 7.3, sy + 2.4, PH + 21)), _tool("hoe", (sx + 5.4, sy + 1.6, PH + 0.1), (sx + 7.4, sy + 2.8, PH + 19)),
            basket(sx + 2.6, sy + 4.6, PH, 2.4, 3.6, "fungi"), ball(sx - 2.8, sy + 5.0, PH + 1.7, 2.3, (1, 0.85, 1.1)), cyl(sx - 2.8, sy + 5.0, PH + 3.6, 0.8, 1.6, 16, r2=1.3)]
    # ---- yard: baskets, compost heap, lamp
    yard = [basket(1.4, -18.6, PH, 3.2, 4.6, "fungi"), basket(-5.0, -20.2, PH, 2.7, 4.0), basket(6.2, -22.2, PH, 2.2, 3.4, "fungi")]
    hx, hy = -28.5, -19.6
    bw = fdm_min(1.4, 1.5)
    bin_ = [box(hx - 7, hx + 7, hy + 4.2 - bw, hy + 4.2, PH - 0.4, PH + 6.0), box(hx - 7, hx - 7 + bw, hy - 4.4, hy + 4.2, PH - 0.4, PH + 5.0), box(hx + 7 - bw, hx + 7, hy - 4.4, hy + 4.2, PH - 0.4, PH + 5.0)]
    bin_ = [D(U(bin_), [box(hx - 9, hx + 9, hy - 9, hy + 9, PH + q, PH + q + 0.35) - box(hx - 6.75, hx + 6.75, hy - 4.2, hy + 3.95, 0, 20) for q in (1.7, 3.6)])]
    bin_ += [cyl(hx + sx_, hy + sy_, PH - 0.4, 1.0, 7.4, 12) for sx_ in (-6.4, 6.4) for sy_ in (-4.2, 3.6)]
    n = Noise3(1.8, seed + 9)
    heap = rock([("add", Displace(Ellipsoid((hx, hy - 0.2, PH + 0.4), (6.2, 4.4, 5.8)), lambda X, Y, Z: 0.7 * n(X, Y, Z), 0.7), 0.0)], 0.35) ^ box(-37, 37, -25, 25, PH - 0.4, 40)
    scraps = [ball(hx + a, hy + b, PH + c + 0.6, 1.3, (1, 1.2, 0.8)) if config.FDM else toadstool(hx + a, hy + b, PH + c, 1.2, 1.4, 0.5) for a, b, c in ((-3.4, -1.0, 4.4), (2.8, 0.8, 4.8), (0.4, -2.4, 4.7))]
    yard += bin_ + [heap] + scraps + [_tool("spade", (hx + 1.2, hy + 0.4, PH + 4.2), (hx + 3.6, hy + 1.6, PH + 19)),
                                      glow_lamp(10.6, -12.0, PH), path([(21.8, -8.2), (19.6, -13.0), (15.4, -16.4), (11.0, -19.4)], rng), fungi(33.0, -3.6, PH + 0.2, rng, 4, 1.1), crystals(33.6, 16.8, PH, 6, 9, rng, 1.3)]
    yard += [bracket(*polar(sx, sy, 10.9, a), z, r, a) for a, z, r in ((52, 24, 2.4), (60, 19.5, 1.9), (135, 29, 2.4), (142, 24, 2.0), (-50, 30, 2.2), (-140, 28, 2.2))]
    base = U([base] + fur + yard)

    # ---- mushroom-cap roof
    rc, zr = 14.6, ZS + 14.6 - 10.0
    cap = lathe([(0, ZS), (10.0, ZS), (rc, zr), (rc, zr + 1.2), (rc * 0.95, zr + 4.0), (rc * 0.82, zr + 7.2), (rc * 0.6, zr + 10.0), (rc * 0.34, zr + 11.9), (rc * 0.12, zr + 12.8), (0, zr + 13.0)], sx, sy, 0, 128)
    gills = [turn(box(-0.3, 0.3, -rc - 1, -10.6, ZS - 1, zr + 0.6), sx, sy, 360 * k / 40).translate((0, 0, 0)) ^
             lathe([(9.0, ZS - 2), (rc + 1, zr - 0.6 + 0.6), (rc + 1, zr + 0.8), (9.0, ZS + 0.4)], sx, sy, 0, 64) for k in range(40)] if not config.FDM else []
    dots = []
    for a, q in [(rng.uniform(0, 30) + 30 * k, (0.93, 0.7, 0.8, 0.45)[k % 4]) for k in range(12)]:
        z = zr + float(np.interp(q, [0.12, 0.34, 0.6, 0.82, 0.95], [12.8, 11.9, 10.0, 7.2, 4.0]))
        dots.append(ball(*polar(sx, sy, rc * q, a), z - 0.2, rng.uniform(1.1, 2.0), (1, 1, 0.75)))
    vent = [lathe([(0, 0), (1.9, 0), (1.5, 3.0), (2.4, 3.9), (2.4, 4.8), (0, 6.4)], sx, sy, zr + 12.4)]
    lim = box(-37.9, 37.9, -25.2, 25.2, 0, 200)
    roof = U([D(cap, gills)] + dots + vent + [seat_plug(sx, sy, r1, ZS, bore=5.4)]) ^ lim
    return {"base": base ^ lim, "shed_roof": roof}


fungus_farm.open_view = (("shed_roof",),)


# ------------------------------------------------------------------ Noble House Spire
def _throne(x, y, z):
    """High seat with a pointed web-carved back and scrolled arms, facing -Y."""
    back = pointed_shape(0, z - 0.3, 7.6, 15.5, 1.4, 2.8) - pointed_shape(0, z + 4.4, 5.6, 9.8, 0, 1.9)
    m = [back, box(-3.4, 3.4, -2.8, 2.8, z - 0.3, z + 4.0), box(-2.5, 2.5, -2.6, 1.6, z + 3.9, z + 4.8), spider(1.9, 1.3, 2.2).translate((0, 0, z + 9.0))]
    for s in (-1, 1):
        a, b = sorted((s * 2.4, s * 3.8))
        m += [box(a, b, -2.8, 2.0, z - 0.3, z + 6.6), cyl_y(s * 3.1, z + 6.6, 0.95, -3.1, 2.0, 20), cyl(s * 3.3, 2.0, z + 6, 0.8, 8.4, 6, r2=0.55)]
    return U(m).translate((x, y, 0))


def _rack(x, y, z, ang):
    """Wall rack with three pointed glaives and a round shield."""
    r = fdm_pick(0.55, 0.65)
    m = [box(-4.6, 4.6, -1.0, 0.6, z - 0.3, z + 1.6), box(-4.6, 4.6, -0.6, 0.6, z + 10.0, z + 11.2), box(-4.6, -3.4, -0.6, 0.6, z, z + 11.0), box(3.4, 4.6, -0.6, 0.6, z, z + 11.0)]
    for u in (-2.2, 0.0, 2.2):
        m += [cyl(u, -0.7, z + 1, r, 15, 12), Manifold.batch_hull([box(u - 0.5, u + 0.5, -1.2, -0.2, z + 14.5, z + 14.6), box(u - 1.0, u + 1.0, -1.25, -0.15, z + 17, z + 17.1), box(u - 0.5, u + 0.5, -1.25, -0.15, z + 21, z + 21.1)])]
    m += [cyl_y(0, z + 6.0, 2.4, -2.0, -0.6, 32), cyl_y(0, z + 6.0, 0.8, -2.6, -1.8, 16)]
    return turn(U(m), x, y, ang)


@make_room(("base", "east_cap"), ("great_chamber", "great_cap"))
def noble_house(seed=102):
    """Noble House Spire (#102), 3x3. Pieces: base, great_chamber, great_cap, west_cap, east_cap."""
    rng = np.random.default_rng(seed)
    Z1, Z2 = 48.0, 86.0
    A = (0.0, 10.0, [(0, 24.4), (8, 22.6), (Z1, 18.6), (Z2, 14.0), (Z2 + 4, 13.7), (106, 8.6), (122, 3.8), (136, 0.7)])
    B = (-26.0, -9.0, [(0, 11.0), (6, 10.2), (Z1, 8.6), (Z1 + 4, 8.3), (76, 4.6), (100, 0.7)])
    C = (26.4, -11.0, [(0, 10.6), (6, 9.8), (Z1, 8.2), (Z1 + 4, 7.9), (66, 4.6), (84, 0.7)])
    R = lambda s, z: float(np.interp(z, *zip(*s[2])))
    S = lambda s, a, b: (R(s, a) - R(s, b)) / (b - a)
    prim = lambda s, k, n, amp: ("add", spire(s[0], s[1], s[2], seed + k, n, amp), 0.0)
    pa, pb, pc_ = prim(A, 0, 15, 1.1), prim(B, 5, 9, 0.8), prim(C, 9, 9, 0.8)
    lim = box(-37.9, 37.9, -37.9, 37.9, 0, 300)
    body = rock([pa, (*pb[:2], 3.0), (*pc_[:2], 3.0)]) ^ box(-99, 99, -99, 99, 0, Z1)
    plate = cave_plate(3, 3, seed, flat=[(-15, 15, -38, -10)], puddles=[(27.5, 29.5, 6.5, 4.8), (-22.5, -30.0, 5.5, 4.0)],
                       spires=[(-34, 33, 16, 2.8), (-28.5, 35, 9, 2.0), (-35, 23, 8, 1.9), (35, 18, 14, 2.4), (35.6, 11, 7, 1.7), (-35, -34.8, 10, 2.0), (34.5, -34.5, 13, 2.4), (29.5, -36, 6, 1.6)])
    # ---- porch: cross-vaulted, its flat top is the balcony
    px, y0, y1 = 14.4, -37.6, A[1] - R(A, 30) + 2
    vy = -26.6
    porch = box(-px, px, y0, y1, 0, Z1)
    trim = []
    for g, d in ((3.4, 1.4), (2.2, 0.9), (1.1, 0.4)):          # stepped orders sunk behind the pier faces
        trim.append(pointed_shape(0, PH - 1, 14 + 2 * g, 32 + g, y0 - 3, y0 + 1.7 - d))
    cuts = [pointed_shape(0, PH, 14, 31, y0 - 5, A[1] - 13)] + trim
    side = pointed_shape(0, PH, 13, 28, -60, 60).rotate((0, 0, 90)).translate((0, vy, 0))
    cuts.append(side ^ box(-px - 0.6, px + 0.6, -60, -12, 0, Z1))
    for s in (-1, 1):
        for g, d in ((2.0, 1.0), (1.0, 0.5)):
            m = pointed_shape(0, PH - 1, 13 + 2 * g, 29 + g, -px - 3, -px + 1.4 - d)
            cuts.append(m.rotate((0, 0, 90 * s)).translate((0, vy, 0)))
    pan = lambda u, w, h: pointed_shape(u, PH + 4.5, w, h, -3, 0.55, seg=48)      # sunk panels on the piers
    pans = [pan(s * 12.4, fdm_pick(2.0, 1.5), 11).translate((0, y0, q)) for s in (-1, 1) for q in (0, 14)]
    pans += [] if config.FDM else [pan(u, 1.1, 11).rotate((0, 0, 90 * s)).translate((s * px, vy, q)) for s in (-1, 1) for u in (-9.75, 9.75) for q in (0, 14)]
    porch = D(porch, cuts + pans)
    rel = [emblem(4.0, -1.0, 0.4).translate((0, y0, Z1 - 7.2))]
    for s in (-1, 1):
        rel += [crescent(2.0, -0.7, 0.4).translate((s * 10.6, y0, Z1 - 6.0)), box(s * 12.0 - 2.7, s * 12.0 + 2.7, y0 - 0.0, y0 + 4.2, PH - 0.5, PH + 3.0) ^ lim]
        rel.append(turn(emblem(3.4, -0.9, 0.4), 0, 0, 90 * s).translate((s * px, vy, Z1 - 8.2)))
        rel.append(turn(crescent(1.8, -0.7, 0.4), 0, 0, 90 * s).translate((s * px, vy - 7.0, Z1 - 6)))
    cor = Manifold.batch_hull([box(-px, px, y0, y1, Z1 - 1.6, Z1 - 1.5), box(-px - 0.5, px + 0.5, y0 - 0.3, y1, Z1 - 1.0, Z1)])
    # balcony parapet: pointed openwork
    t, hp = 1.5, 9.5
    par = []
    fr_ = [box(-px, px, y0, y0 + t, Z1 - 0.1, Z1 + hp), box(-px - 0.4, px + 0.4, y0 - 0.2, y0 + t + 0.2, Z1 + hp - 0.4, Z1 + hp + 1.0)]
    par.append(D(U(fr_), [pointed_shape(u, Z1 + 1.6, 2.6, 6.0, y0 - 2, y0 + 4, seg=48) for u in np.linspace(-11.2, 11.2, 7)]))
    ye = A[1] - R(A, Z1) + 0.6
    ye = min(ye, -13.5)
    for s in (-1, 1):
        a, b = sorted((s * px, s * (px - t)))
        m = [box(a, b, y0, ye, Z1 - 0.1, Z1 + hp), box(a - 0.2, b + 0.2, y0, ye, Z1 + hp - 0.4, Z1 + hp + 1.0)]
        c = [pointed_shape(v, Z1 + 1.6, 2.6, 6.0, -60, 60, seg=48).rotate((0, 0, 90)) for v in np.linspace(y0 + 4.6, ye - 2.6, 5)]
        par.append(D(U(m), c))
        par += [lathe([(0, 0), (1.5, 0), (1.5, 1.2), (0.8, 2.4), (0.6, 5.4), (0, 5.8)], s * (px - 0.9), y, Z1 + hp + 0.9, 16) for y in (y0 + 0.95,)]
    deck = [box(-px + t, px - t, y - 0.2, y + 0.2, Z1 - 0.35, Z1 + 1) for y in np.arange(y0 + 5, -14, 4.4)]
    deck += [box(x - 0.2, x + 0.2, y0 + t, -13, Z1 - 0.35, Z1 + 1) for x in (-8.6, -2.9, 2.9, 8.6)]

    # ---- ground rooms
    ra0, ra1, rb0, rb1, rc0, rc1 = R(A, PH) - 3.6, R(A, Z1) - 3.0, R(B, PH) - 2.9, R(B, Z1) - 2.9, R(C, PH) - 2.9, R(C, Z1) - 2.9
    dps, dpc = portal(13.0, 31.0, A[1] - R(A, 2) - 0.6, A[1] - 14.0, crest="none")
    cu = [room(A[0], A[1], ra0, PH, ra1, Z1 + 1, 18, 0.6), room(B[0], B[1], rb0, PH, rb1, Z1 + 1, 9, 0.4), room(C[0], C[1], rc0, PH, rc1, Z1 + 1, 9, 0.4), dpc,
          seat_cut(A[0], A[1], ra1, Z1), seat_cut(B[0], B[1], rb1, Z1), seat_cut(C[0], C[1], rc1, Z1)]
    fr = [dps]
    for s in (B, C):                                              # passages from the hall to the side towers
        ang = math.degrees(math.atan2(s[0] - A[0], A[1] - s[1]))
        cu.append(turn(pointed_shape(0, PH, 8.0, 26.0, -30, -14, seg=64), A[0], A[1], ang))
    for s, a, z, h in ((A, 100, 18, 16), (A, -100, 18, 16), (A, 142, 18, 16), (A, -142, 18, 16), (B, -20, 14, 13), (B, -95, 14, 13), (C, 20, 14, 13), (C, 95, 14, 13), (B, -55, 33, 9), (C, 55, 33, 9)):
        f, c = lancet(s[0], s[1], a, z, 3.4, h, R(s, z) + 0.8, R(s, z) - 6, slope=S(s, z, z + h))
        fr.append(f)
        cu.append(c)
    base = D(U([body, plate, porch, cor] + [f ^ box(-99, 99, -99, 99, 0, Z1) for f in fr]), cu + [U(cuts) ^ box(-99, 99, y0 - 9, -14.5, PH, Z1 - 2)] + deck
             + [paving(A[0], A[1], ra0, PH, rng), paving(B[0], B[1], rb0, PH, rng), paving(C[0], C[1], rc0, PH, rng)])
    hall = [column(sx * 9.6, A[1] + dy, PH - 0.3, Z1 - 3.4, 1.5, cap_out=0.9) for sx in (-1, 1) for dy in (-6.0, 7.0)]
    hall += [cyl(0, 25.0, PH - 0.3, 9.0, 1.9, 64) ^ box(-9, 9, 10, 29.0, 0, 9), cyl(0, 25.0, PH, 6.8, 3.1, 64) ^ box(-9, 9, 10, 29.0, 0, 9), _throne(0, 23.6, PH + 3.0)]
    run = box(-2.8, 2.8, -4.0, 17.5, PH - 0.2, PH + 0.5)
    hall += [D(run, [box(s * 2.0 - 0.17, s * 2.0 + 0.17, -9, 18, PH + 0.2, 9) for s in (-1, 1)])]
    hall += [glow_lamp(s * 7.6, 22.0, PH, 9.0) for s in (-1, 1)]
    hall += [_rack(*polar(B[0], B[1], rb0 - 1.6, -150), PH, 30), chest(C[0] + 3.2, C[1] - 1.0, PH, 90, 5.6, 3.6, 3.2), urn(C[0] - 1.0, C[1] - 5.0, PH, 1.8, 5.0), urn(C[0] + 1.8, C[1] + 4.6, PH, 1.6, 4.4),
             stool(B[0] - 3.4, B[1] - 2.6, PH, 5.0, 1.8)]
    grow = [crystals(-34.4, 6.0, PH, 6, 12, rng, 1.5), crystals(17.5, 33.6, PH, 6, 9, rng, 1.3), fungi(-15.5, 34.2, PH + 0.2, rng, 6, 1.0), fungi(20.6, -26.6, PH + 0.2, rng, 6, 0.95),
            fungi(33.0, 2.6, PH + 0.2, rng, 5, 0.8), toadstool(-29.5, 27.0, PH, 9, 4.6, spots=rng), glow_lamp(20.5, -34.0, PH), glow_lamp(-19.5, -35.4, PH)]
    grow += [bracket(*polar(s[0], s[1], R(s, z) + 0.4, a), z, r, a) for s, a, z, r in ((A, 170, 14, 3.0), (A, 178, 20, 2.5), (A, 164, 25, 2.0), (A, -168, 34, 2.6), (A, 120, 38, 2.4), (A, -120, 40, 2.4),
                                                                                    (B, -140, 26, 2.2), (B, -132, 21, 1.8), (C, 140, 30, 2.2), (C, 130, 25, 1.8), (C, -20, 24, 1.8), (B, 18, 36, 1.8))]
    base = U([base] + hall + grow + rel + par) ^ lim

    # ---- great chamber
    ma = rock([pa])
    up = ma ^ box(-99, 99, -99, 99, Z1, Z2)
    fz = Z1 + 2.0
    ups, upc = portal(11.0, 30.5, A[1] - R(A, fz) - 0.6, A[1] - 8.0, z0=fz)
    ups = ups ^ box(-50, 50, -50, 50, Z1, Z2 - 0.0)
    fr, cu = [ups], [upc]
    for a in (75, -75, 128, -128, 180):
        z = Z1 + 11
        f, c = lancet(0, A[1], a, z, 3.4, 16, R(A, z) + 0.9, R(A, z) - 6, slope=S(A, z, z + 16))
        fr.append(f)
        cu.append(c)
    ra2 = R(A, Z2) - 3.0
    gc = D(U([up] + fr), [room(0, A[1], ra1, fz, ra2, Z2 + 1, 16, 0.5), seat_cut(0, A[1], ra2, Z2), paving(0, A[1], ra1, fz, rng)] + cu)
    gc = U([gc, seat_plug(0, A[1], ra1, Z1), bed(-6.4, 14.0, fz, 8.4, 16.0), table(7.0, 8.0, fz, 3.8, 8.0), stool(1.6, 5.6, fz, 5.0, 1.9), chest(8.6, 17.4, fz, 125, 6.0, 4.0), urn(1.6, 22.6, fz, 1.7, 4.8)])
    gc = U([gc] + [bracket(*polar(0, A[1], R(A, z) + 0.4, a), z, r, a) for a, z, r in ((44, 62, 2.4), (50, 57, 1.9), (-150, 60, 2.4), (-156, 55, 1.9), (155, 72, 2.2))])

    gc = foot(gc, 0, A[1], R(A, Z1), Z1)

    # ---- caps
    def cap(m, s, z, rr, angs, dz, w, h):
        b = [lancet(s[0], s[1], a, z + dz, w, h, R(s, z + dz) + 0.6, R(s, z + dz) - 3, slope=S(s, z + dz, z + dz + h), blind=1.3) for a in angs]
        top = s[2][-1][0]
        orn = [turn(crescent(3.0, -0.8, 0.8), 0, 0, 0).translate((s[0], s[1], top + 1.6))]
        return foot(U([D(U([m ^ box(-99, 99, -99, 99, z, 300)] + [f for f, _ in b]), [c for _, c in b]), seat_plug(s[0], s[1], rr, z, bore=max(0, rr - 2.2))] + orn), s[0], s[1], R(s, z), z)
    return {"base": base, "great_chamber": gc, "great_cap": cap(ma, A, Z2, ra2, (0, 60, 120, 180, 240, 300), 4, 2.8, 12),
            "west_cap": cap(rock([pb]), B, Z1, rb1, (0, 90, 180, 270), 5, 2.4, 11), "east_cap": cap(rock([pc_]), C, Z1, rc1, (0, 90, 180, 270), 4, 2.4, 9)}


noble_house.open_view = (("great_cap",), ("great_cap", "great_chamber", "west_cap", "east_cap"))


UD_HOMES = {
    "ud_stalagmite_house": ("Stalagmite House", (2, 2), stalagmite_house),
    "ud_fungus_farm": ("Fungus Farm", (3, 2), fungus_farm),
    "ud_noble_house": ("Noble House Spire", (3, 3), noble_house),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ud_homes.py",
#  "items": [
#   {"id": "village:ud_fungus_farm", "name": "Fungus Farm", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/ud_fungus_farm.jpg", "function": "fungus_farm",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"],
#     "theme": ["mushroom"]}},
#   {"id": "village:ud_noble_house", "name": "Noble House Spire", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/ud_noble_house.jpg", "function": "noble_house",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_stalagmite_house", "name": "Stalagmite House", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/ud_stalagmite_house.jpg", "function": "stalagmite_house",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}}
#  ]}
# ///

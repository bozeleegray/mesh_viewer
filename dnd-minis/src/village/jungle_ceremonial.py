"""Jungle Temple City (#120), batch 2: Ball Court (#124), Ruler's Palace (#125), Trophy Skull Rack (#126).

Built on the set kit (jungle_kit.py). The palace roof locates like the batch 1 pieces: the walls carry a kerb whose
outer face slopes in at 45 degrees, and the roof's corbel vault keeps narrowing at 45 degrees above it, so the roof
centers itself and prints upright without supports. Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.jungle_kit import (Surface, bowl, brazier, broadleaf, corbel, corbel_frame, course_joints, fern, flags, frustum, hull, inset,
                                jaguar_mask, jar, jungle_plate, litter, on_side, root, serpent_band, serpent_head, side_len, stair, step_fret,
                                sun_disk, tier, vine)
from village.ud_kit import PH, ball, lathe, polar
from village.vkit import CLEAR, D, U, box, cyl, cyl_x, cyl_y

SIDES = ("front", "right", "back", "left")
VIEW = {"front": 0, "right": 90, "back": 180, "left": -90}            # Surface.side angle that looks at each face


def _flat(m, x, y, z):
    """Face-local relief (outward -Y) laid flat on a floor, facing up, its face plane at height z."""
    return m.rotate((-90, 0, 0)).translate((x, y, z))


def _balls(pts, r, seg=10):
    """Rod through points, as hulls of consecutive balls."""
    b = [ball(*p, r, seg=seg) for p in pts]
    return U([Manifold.batch_hull([p, q]) for p, q in zip(b[:-1], b[1:])])


# ------------------------------------------------------------------ carved and built details
def skull_relief(u, z, s, y0, y1):
    """Carved skull in face-local relief, about 1.1 s wide and 1.3 s tall, centred on (u, z): domed cranium, deep
    eye sockets, a nose hole and a jaw."""
    rz = 0.55 * s
    m = [ball(u, y1, z + 0.18 * s, rz, (1.0, (y1 - y0) / rz, 0.95), 20) ^ box(u - s, u + s, y0 - 1, y1, z - s, z + s)]
    m += [hull([(u + a * s, y, z + b * s) for y in (y0 + 0.25 * (y1 - y0), y1) for a, b in ((-0.36, -0.2), (0.36, -0.2), (0.3, -0.62), (-0.3, -0.62))])]
    er = max(0.15 * s, fdm_pick(0.4, 0.45))
    cut = [ball(u + q * fdm_pick(0.24, 0.3) * s, y0 - 0.15, z + 0.08 * s, er, (1, 1, 1.1), 12) for q in (-1, 1)]
    if not config.FDM:                                                # nose hole (FDM: the bridge to the eyes would be too thin)
        cut += [hull([(u + a * s, y, z + b * s) for y in (y0 - 1, y0 + 0.45) for a, b in ((-0.08, -0.12), (0.08, -0.12), (0.0, 0.0))])]
    return D(U(m), cut)


def skull(x, y, z, s=3.4, ang=0.0):
    """Free-standing skull facing local -Y (turned by ang), cranium centred on (x, y, z): about 0.85 s wide. Cranium and
    jaw are ellipsoids; the eye sockets and nose hole are dimples centred on the cranium's surface."""
    rx, ry, rz = 0.425 * s, 0.5 * s, 0.46 * s
    m = [ball(0, 0, 0, 1.0, (rx, ry, rz), 24), ball(0, -0.24 * s, -0.36 * s, 1.0, (0.27 * s, 0.27 * s, 0.22 * s), 18)]
    er, xo = max(0.13 * s, fdm_pick(0.4, 0.5)), fdm_pick(0.24, 0.27) * s
    holes = [(-xo, -0.02 * s, er), (xo, -0.02 * s, er)] + ([] if config.FDM else [(0.0, -0.2 * s, max(0.08 * s, 0.3))])   # FDM: no nose hole
    cut = []
    for xe, ze, r in holes:
        ye = -ry * math.sqrt(max(0.0, 1 - (xe / rx) ** 2 - (ze / rz) ** 2))
        cut.append(ball(xe, ye - 0.1, ze, r, (1, 1, 1.1), 12))
    return D(U(m), cut).rotate((0, 0, ang)).translate((x, y, z))


def _feather(L, W, t):
    """Flat feather in the XZ plane rising from the origin along +Z: narrow quill, broad vane, blunt tip."""
    return hull([(a, q, b) for q in (-t / 2, t / 2) for a, b in ((-0.25 * W, 0), (0.25 * W, 0), (-0.5 * W, 0.6 * L), (0.5 * W, 0.6 * L), (-0.3 * W, L), (0.3 * W, L))])


def standard(x, y, z, h=30.0):
    """Feathered standard: stone socket, bound pole, a collar of plumes and a fan of feathers over a knob."""
    t = fdm_pick(1.15, 1.35)
    r = fdm_pick(0.95, 1.05)
    m = [lathe([(0, -0.3), (2.6, -0.3), (2.6, 1.0), (1.8, 2.2), (0, 2.2)], x, y, z, 24), cyl(x, y, z, r, h, 16)]
    m += [cyl(x, y, z + q, r + 0.35, 1.0, 16) for q in (6.0, 6.0 + 0.6 * h / 2, h * 0.62)]
    zc = z + h * 0.62 + 0.8                                           # plume collar, rising 25 degrees out
    m += [_feather(5.0, 1.8, t).rotate((25, 0, 0)).rotate((0, 0, a)).translate((x, y, zc - 0.6)) for a in range(0, 360, 60)]
    zt = z + h
    m.append(ball(x, y, zt, 1.4, (1, 1, 1.1), 14))
    m += [_feather(6.4 if abs(a) < 30 else 5.4, 2.0, t).rotate((0, a, 0)).translate((x, y, zt + 0.4)) for a in (-40, -26, -13, 0, 13, 26, 40)]
    m += [ball(*polar(x, y, 0.9, a), zt - 1.0, fdm_pick(0.55, 0.7), seg=10) for a in range(0, 360, 60)]
    return U(m)


def _cornice(L, z, p, h, bevel=False):
    """Face-local moulding u in (-L/2, L/2): projects p beyond the face, h tall above z, 45-degree soffit; bevel: its
    top slopes back to the face at 45 degrees too, so it has no thin ledge."""
    top = ((-p, z + h), (0.3, z + h + p + 0.3)) if bevel else ((-p, z + h), (0.3, z + h))
    return hull([(u, y, q) for u in (-L / 2, L / 2) for y, q in ((0.3, z - p), (-p, z)) + top])


# ------------------------------------------------------------------ Ball Court
def ball_court(seed=124):
    """Ball Court (#124), 3x2, one piece. Alley along X between two bench-and-slope walls; spectator steps at +X."""
    rng = np.random.default_rng(seed)
    XA, XB = -30.0, 24.0                                              # wall ends
    YA, YO = 13.0, 23.8                                               # alley half width (alley 26 mm), outer face (reliefs stay on the plate)
    ZB, ZS, ZT = PH + 4.5, PH + 12.0, PH + 26.0                       # bench top, slope top, wall top
    YS, YU = 15.5, 20.0                                               # slope foot, upper wall face
    plate = jungle_plate(3, 2, seed, flat=[(-37.9, 37.9, -24.0, 24.0)])
    # +Y wall, mirrored for -Y
    w = [box(XA, XB, YA, YO, PH - 0.3, ZB), hull([(x, y, z) for x in (XA, XB) for y, z in ((YS, ZB - 0.01), (YO, ZB - 0.01), (YU, ZS), (YO, ZS))]),
         box(XA, XB, YU, YO, ZS - 0.01, ZT)]
    cor = hull([(x, y, z) for x in (XA, XB) for y, z in ((YU, ZT - 3.6), (YU - 1.0, ZT - 2.6), (YU - 1.0, ZT), (YO, ZT), (YO, ZT - 3.6))])
    rb, ru, rs = (XA, XB, YA, YO), (XA, XB, YU, YO), (XA, XB, YS, YO)
    L = XB - XA
    cut = [on_side(course_joints(L, ZB + 0.01, ZS, rng, 99, 7.0, 0.35, (YU - YS) / (ZS - ZB)), "front", rs),
           on_side(course_joints(L, ZS, ZT - 3.6, rng, 4.6, 8.0), "front", ru),
           on_side(course_joints(L, PH, ZT, rng, 4.6, 8.0), "back", rb), on_side(course_joints(YO - YA, PH, ZB, rng, 4.5, 6.0), "left", rb),
           on_side(course_joints(YO - YU, ZS, ZT, rng, 4.6, 6.0), "left", ru), flags(XA + 0.6, XB - 0.6, YU + 0.6, YO - 0.6, ZT, rng, 5.0)]
    wall = D(U(w + [cor]), cut)
    xr, zr = (XA + XB) / 2, PH + 19.0                                 # stone ring on the upper wall
    yr = YU - 4.6
    ring = cyl_x(yr, zr, 4.2, xr - 1.1, xr + 1.1, config.seg(48)) - cyl_x(yr, zr, 2.3, xr - 2, xr + 2, config.seg(40))
    ring = U([ring] + [ball(xr + q * 1.1, *(np.array(polar(yr, zr, 3.25, a))), fdm_pick(0.55, 0.7), seg=10) for q in (-1, 1) for a in range(0, 360, 45)])
    ten = [box(xr - 1.1, xr + 1.1, yr + 3.4, YU + 0.5, zr - 2.2, zr + 2.2),
           hull([(x, y, z) for x in (xr - 1.1, xr + 1.1) for y, z in ((YU + 0.3, zr - 10.0), (YU + 0.3, zr - 2.0), (yr + 0.4, zr - 3.6))])]
    det = [ring] + ten
    det += [on_side(serpent_band(a, b, zr, 4.2, -0.9, 0.4, f), "front", (0, 0, YU, YO)) for a, b, f in ((XA + 3, xr - 6.0, 1), (xr + 6.0, XB - 3, -1))]
    det += [on_side(step_fret(u, ZB / 2 + PH / 2, fdm_pick(1.4, 1.6), -0.7, 0.4, 1 if (k % 2) else -1), "front", (0, 0, YA, YO)) for k, u in enumerate(np.arange(XA + 4, XB - 3, 6.0))]
    det += [on_side(step_fret(u, ZT - 1.4, fdm_pick(1.15, 1.35), -1.7, -0.6, 1 if (k % 2) else -1), "front", (0, 0, YU, YO)) for k, u in enumerate(np.arange(XA + 3, XB - 2, 4.5))]
    det += [on_side(step_fret(0, ZT - 7.0, 1.5, -0.7, 0.4), "left", ru), on_side(step_fret(0, ZB / 2 + PH / 2, 1.4, -0.7, 0.4, -1), "left", rb)]
    wall = U([wall] + det)
    walls = U([wall, wall.mirror((0, 1, 0))])
    # spectator steps across the +X end, up to the wall tops
    XE = 35.6                                                         # back of the steps, inside the plate edge
    n, dx = 4, (XE - XB) / 4
    dz = (ZT - PH) / n
    steps = []
    for k in range(n):
        r = (XB + k * dx, XE, -YO, YO)
        z0, z1 = PH + k * dz, PH + (k + 1) * dz
        b = box(*r, z0 - 0.3, z1)
        c = [on_side(course_joints(2 * YO, z0, z1 - 2.4, rng, 3.4, 7.0), "left", r), flags(r[0] + 0.6, r[0] + dx - 0.6, -YO + 0.6, YO - 0.6, z1, rng, 6.0)]
        steps.append(D(b, c))
        steps.append(on_side(_cornice(2 * YO, z1 - 1.6, 0.6, 1.6), "left", r))
        steps += [on_side(cyl_y(u, z1 - 0.8, fdm_pick(0.55, 0.65), -1.0, -0.4, 12), "left", r) for u in np.arange(-YO + 3, YO - 2, 4.0)]
    rs = (XB, XE, -YO, YO)
    steps = D(U(steps), [on_side(course_joints(XE - XB, PH, ZT, rng, 99, 6.5), s, rs) for s in ("back", "front")] +
              [on_side(course_joints(2 * YO, PH, ZT - 1.6, rng, 4.6, 8.0), "right", rs)])
    steps = U([steps, on_side(sun_disk(0, PH + 14.0, 6.4, -1.1, 0.4), "right", rs), on_side(_cornice(2 * YO, ZT - 1.6, 0.6, 1.6), "right", rs)] +
              [on_side(jaguar_mask(u, PH + 14.6, 3.6, -1.4, 0.4), "right", rs) for u in (-14.0, 14.0)] +
              [on_side(serpent_band(a, b, PH + 5.0, 4.2, -0.9, 0.4, f), "right", rs) for a, b, f in ((-22.0, -3.0, 1), (3.0, 22.0, -1))])
    m = U([plate, walls, steps])
    # floor: flags, three marker stones on the axis
    mk = [(-20.0, "jaguar"), (xr, "sun"), (14.0, "jaguar")]
    disc = [cyl(x, 0, PH - 0.6, 5.4, 1.0, config.seg(48)) for x, _ in mk]
    fl = flags(-37.4, XB - 0.4, -YA + 0.4, YA - 0.4, PH, rng, 6.5) - U([cyl(x, 0, 0, 6.0, 9, 40) for x, _ in mk])
    fl2 = flags(-37.4, XA - 0.4, -YO + 0.4, -YA, PH, rng, 6.0) + flags(-37.4, XA - 0.4, YA, YO - 0.4, PH, rng, 6.0)
    m = D(m, [fl, fl2])
    mark = []
    for x, kind in mk:
        rim = cyl(x, 0, PH - 0.3, 5.4, 0.9, config.seg(48)) - cyl(x, 0, PH + 0.3, 4.4, 1, config.seg(48))
        if kind == "sun":
            mark += [rim, _flat(sun_disk(0, 0, 4.0, -0.5, 0.5), x, 0, PH + 0.1)]
        else:
            mark += [rim, _flat(jaguar_mask(0, 0, 2.2, -0.4, 0.4), x, 0, PH + 0.2), cyl(x, 0, PH - 0.3, 4.6, 0.6, 40)]
    m = U([m] + disc + mark)
    sf = Surface(m)
    gr = [vine(sf, [(-26, PH + 1), (-23, PH + 8), (-25, PH + 15), (-21, PH + 24)], rng, 180), vine(sf, [(10, PH + 1), (13, PH + 9), (9, PH + 17), (12, PH + 25)], rng, 180),
          vine(sf, [(-14, PH + 1), (-17, PH + 9), (-13, PH + 18), (-16, PH + 25)], rng, 0), vine(sf, [(18, PH + 1), (15, PH + 10), (19, PH + 18)], rng, 0),
          root(sf, [(-4, PH + 0.5), (-1, PH + 9), (-5, PH + 17), (-2, PH + 26)], 180, 1.8, 0.9), root(sf, [(6, PH + 0.5), (3, PH + 10), (7, PH + 20)], 0, 1.7, 0.9),
          vine(sf, [(-23, PH + 1), (-21, PH + 9), (-24, PH + 16)], rng, -90), vine(sf, [(18, PH + 1), (16, PH + 7), (19, PH + 12)], rng, -90),
          root(sf, [(28, 30), (29, 20), (31, 10), (30, 0)], None, 1.6, 0.9), vine(sf, [(26, -20), (30, -14), (33, -6)], rng, None),
          vine(sf, [(-27, 22.6), (-20, 21.4), (-12, 23.2), (-6, 22.0)], rng, None), vine(sf, [(4, -22.0), (10, -23.2), (17, -21.4)], rng, None),
          vine(sf, [(-26, PH + 1), (-23, PH + 9), (-25.6, PH + 17), (-22, PH + 25)], rng, 90), vine(sf, [(14, PH + 1), (17, PH + 10), (13, PH + 19), (16, PH + 25)], rng, 90),
          root(sf, [(-2, PH + 0.5), (1, PH + 10), (-2, PH + 19), (1, PH + 26)], 90, 1.8, 0.9),
          fern(-34.0, 20.0, PH + 0.2, 3.8, rng), broadleaf(-34.0, -20.0, PH + 0.2, 3.8, rng, 5), broadleaf(-33.6, -14.8, PH + 0.2, 3.4, rng, 5), broadleaf(-33.8, 14.6, PH + 0.2, 3.4, rng, 5),
          litter(sf, [(-36.4, -31, -22.6, 22.6), (-29, XB - 1, -12.6, -10.6), (-29, XB - 1, 10.6, 12.6)], 22, rng)]
    return {"court": U([m] + gr) ^ box(-38.0, 38.0, -25.3, 25.3, 0, 200)}


ball_court.open_view = ((),)                                         # high views down into the alley (markers, steps)
ball_court.open_el = 62.0


# ------------------------------------------------------------------ Ruler's Palace
def palace(seed=125):
    """Ruler's Palace (#125), 3x2. Pieces: base (platform, three rooms, throne), roof (vault, frieze, roof comb)."""
    rng = np.random.default_rng(seed)
    R0 = (-36.8, 36.8, -20.0, 22.6)                                   # platform
    ZF = PH + 8.0                                                     # floor
    B = (-32.2, 32.2, -12.0, 18.0)                                    # walls, outside
    I = inset(B, 3.0)                                                 # 3 mm walls: room for the kerb and the roof's bearing rim
    ZW = ZF + 38.0                                                    # wall top
    ZR = ZW + 16.0                                                    # roof top
    xd = (-20.65, 0.0, 20.65)                                         # front doors
    xp = (-10.3, 10.3)                                                # partitions
    sk = 8.0 + 2.4 + 1.2
    plate = jungle_plate(3, 2, seed, flat=[inset(R0, -0.3), (-11, 11, -25.2, -18)])
    plat = tier(R0, PH, ZF, "stud", rng, {"front": (-sk, sk)})
    st = stair(0, 16.0, -24.2, PH, -16.6, ZF, 5, up=1.3)
    walls = [box(*B, ZF - 0.3, ZW)]
    KB = inset(I, -1.6)                                               # kerb: 1.6 wide, upright to 1.0, then a 45-degree chamfer
    kerb = U([box(*KB, ZW - 0.01, ZW + 1.0), frustum(KB, ZW + 0.99, inset(I, -1.2), ZW + 1.4)]) - box(*I, ZW - 1, ZW + 2)
    parts = [box(x - 1.2, x + 1.2, I[2] - 0.1, I[3] + 0.1, ZF - 0.3, ZW - 0.4) for x in xp]
    # joints outside and in each room, flags
    jo = [on_side(course_joints(side_len(s, B), ZF, ZW, rng, 4.75, 8.0), s, B) for s in SIDES]
    rooms = [(I[0], xp[0] - 1.2, I[2], I[3]), (xp[0] + 1.2, xp[1] - 1.2, I[2], I[3]), (xp[1] + 1.2, I[1], I[2], I[3])]
    for r in rooms:
        jo += [on_side(course_joints(side_len(s, r) - 2.0, ZF, ZW - 0.4, rng, 4.75, 7.5).mirror((0, 1, 0)), s, r) for s in SIDES]   # joints stop at the corners
        jo.append(flags(*inset(r, 0.3), ZF, rng, 6.0))
    jo.append(flags(-31.8, 31.8, -19.4, -12.4, ZF, rng, 6.0))
    jo += [flags(*q, ZF, rng, 5.5) for q in ((-36.2, -32.6, -19.4, 22.0), (32.6, 36.2, -19.4, 22.0), (-32.6, 32.6, 18.4, 22.0))]
    # doors and windows
    dw, dh = 11.4, 32.0
    fr = [on_side(corbel_frame(u, ZF, dw, dh, 0, 1.0, 1.0, 2.0), "front", B) for u in xd]
    cu = [on_side(corbel(u, ZF, dw, dh, -1.6, 3.4), "front", B) for u in xd]
    for x in xp:                                                      # inner doors through the partitions
        pr = (x - 1.2, x + 1.2, I[2], I[3])
        cu.append(on_side(corbel(0, ZF, 9.0, 30.0, -1, 4), "left", pr))
        fr.append(on_side(corbel_frame(0, ZF, 9.0, 30.0, 0, 2.4 + 0.6, 0.6, 1.4), "left", pr))     # raised surround on both faces
    for s, us in (("left", (0.0,)), ("right", (0.0,)), ("back", (-20.65, 20.65))):
        for u in us:
            fr.append(on_side(corbel_frame(u, ZF + 15.0, 4.0, 10.0, 0, 1.0, 0.8, 1.8, sill=True), s, B))
            cu.append(on_side(corbel(u, ZF + 15.0, 4.0, 10.0, -2, 4), s, B))
    base = D(U([plate, plat, st] + [D(U(walls + parts), jo)] + fr + [kerb]), cu + [box(*I, ZF, ZW + 2) - U(parts)])
    # carving on the walls: serpent bands over the doors, masks between them, back panels
    x = [on_side(jaguar_mask(u, ZF + 33.6, 2.8, -1.4, 0.4), "front", B) for u in (-10.3, 10.3)]
    x += [on_side(step_fret(u, ZF + 34.0, fdm_pick(1.6, 1.7), -0.8, 0.4, 1 if u > 0 else -1), "front", B) for u in (-30.0, -14.2, 14.2, 30.0)]
    x += [on_side(sun_disk(0, ZF + 32.4, 4.4, -1.0, 0.4), s, B) for s in ("left", "right")]
    x += [on_side(serpent_band(u - 7.0, u + 7.0, ZF + 32.0, 4.2, -0.9, 0.4, 1 if u > 0 else -1), "back", B) for u in (-20.65, 20.65)]
    x.append(on_side(jaguar_mask(0, ZF + 22.0, 3.6, -1.4, 0.4), "back", B))
    x += [on_side(step_fret(u, ZF + 22.0, 2.4, -0.8, 0.4, 1 if u > 0 else -1), "back", B) for u in (-6.4, 6.4)]
    # throne: bench with a jaguar head, forelegs, spots and tail
    tb = (-6.5, 6.5, 9.4, I[3])
    zs = ZF + 5.4
    th = [box(*tb, ZF - 0.2, zs), box(-7.0, 7.0, 9.0, I[3], zs - 0.1, zs + 1.0), cyl_x(I[3] - 1.5, zs + 2.0, 1.5, -5.6, 5.6, 24)]
    th += [on_side(jaguar_mask(0, ZF + 3.2, 2.8, -1.6, 0.4), "front", tb)]
    for q in (-1, 1):
        px = q * 5.0
        th += [Manifold.batch_hull([ball(px, 8.4, ZF + 0.8, 1.4, (1, 1.25, 0.6), 16), ball(px, 9.6, ZF + 4.4, 1.15, seg=14)])]
        th += [ball(px + d, 6.9, ZF + 0.5, fdm_pick(0.55, 0.7), (1, 1.2, 0.8), 10) for d in (-0.8, 0.0, 0.8)]
        th += [ball(q * 6.5, y, z, fdm_pick(0.5, 0.65), (0.6, 1, 1), 10) for y, z in ((11.0, ZF + 1.6), (13.2, ZF + 3.4), (14.6, ZF + 1.4), (12.0, ZF + 4.2))]
    th += [ball(u, 9.0 + 0.05, zs + 0.6 + 0.0, fdm_pick(0.5, 0.65), (1, 0.6, 1), 10) for u in (-5.6, -2.8, 2.8, 5.6)]
    th += [_balls([(6.9, 14.6, ZF + 0.9), (6.9, 12.6, ZF + 1.3), (6.9, 10.8, ZF + 2.4), (6.9, 10.6, ZF + 3.8), (6.9, 11.6, ZF + 4.6)], fdm_pick(0.6, 0.7))]
    th += [box(-5.0, 5.0, 1.6, 8.0, ZF - 0.2, ZF + 0.5), brazier(-6.6, -6.4, ZF - 0.1, 6.0, 2.2), brazier(6.6, -6.4, ZF - 0.1, 6.0, 2.2)]
    mat = [] if config.FDM else [box(-5.0 + 1.8 * k - 0.15, -5.0 + 1.8 * k + 0.15, 1.2, 8.4, ZF + 0.2, ZF + 1) for k in range(1, 6)]   # woven mat
    # left room: sleeping bench, jars, stool; right room: store
    lb = (I[0] + 0.0, xp[0] - 1.2, 10.4, I[3])
    fu = [box(*lb, ZF - 0.2, ZF + 5.0), on_side(_cornice(side_len("front", lb), ZF + 3.6, 0.5, 1.4), "front", lb), cyl_x(12.4, ZF + 6.0, 1.3, lb[0] + 1.5, lb[0] + 8.5, 20)]
    fu += [on_side(step_fret(u, ZF + 1.9, fdm_pick(1.4, 1.5), -0.6, 0.4, 1 if k % 2 else -1), "front", lb) for k, u in enumerate((-6.0, -2.0, 2.0, 6.0))]
    fu += [jar(-26.6, -6.4, ZF, 2.0, 5.4), jar(-22.6, -6.8, ZF, 1.9, 4.2), bowl(-14.4, -7.0, ZF, 1.8, 1.6), bowl(-18.0, 7.6, ZF, 1.6, 1.4),
           lathe([(0, -0.2), (1.8, -0.2), (1.2, 1.0), (1.2, 2.6), (2.0, 3.2), (2.0, 3.8), (0, 3.8)], -20.0, 1.0, ZF, 20)]
    fu += [jar(x0, 12.6, ZF, 2.0, 5.2) for x0 in (14.2, 18.6, 23.0, 26.8)] + [jar(26.6, 8.0, ZF, 1.9, 4.0), bowl(14.6, -7.0, ZF, 1.8, 1.6), bowl(18.6, -7.4, ZF, 1.6, 1.4),
                                                                             brazier(26.4, -6.4, ZF - 0.1, 5.6, 2.2)]
    fu += [cyl_x(y, ZF + 1.0 + 1.9 * k, 1.2, 20.0, 26.0, 20) for k, y in ((0, 6.4), (0, 3.8), (1, 5.1))]
    base = D(U([base] + th + fu + x), mat)
    # stair foot: serpent heads; overgrowth
    base = U([base] + [serpent_head(q * 9.2, -23.4, PH - 0.1, 0.8) for q in (-1, 1)])
    sb = Surface(base)
    gr = [vine(sb, [(-30.4, ZF + 1), (-29.6, ZF + 9), (-31.0, ZF + 18), (-29.8, ZF + 28)], rng, 0), vine(sb, [(30.2, ZF + 1), (31.0, ZF + 10), (29.6, ZF + 20), (30.6, ZF + 28)], rng, 0),
          vine(sb, [(-10.3, ZF + 1), (-11.2, ZF + 9), (-9.6, ZF + 18), (-10.8, ZF + 27)], rng, 0),
          root(sb, [(-6, ZF + 0.5), (-9.6, ZF + 10), (-7.0, ZF + 22), (-9.6, ZF + 37)], 180, 1.9, 0.9), vine(sb, [(12, ZF + 1), (8, ZF + 9), (11, ZF + 18), (7, ZF + 28), (10, ZF + 37)], rng, 180),
          vine(sb, [(-22, ZF + 1), (-26, ZF + 10), (-22, ZF + 22), (-26, ZF + 31)], rng, 180), vine(sb, [(8, ZF + 1), (11, ZF + 10), (7, ZF + 20), (10, ZF + 30)], rng, 90),
          vine(sb, [(-6, ZF + 1), (-10, ZF + 9), (-6, ZF + 20), (-9, ZF + 31)], rng, -90), root(sb, [(9, ZF + 0.5), (6.5, ZF + 12), (9.4, ZF + 26), (7, ZF + 37)], -90, 1.7, 0.9),
          vine(sb, [(-34, 3), (-30, 7), (-34, 10)], rng, 0), vine(sb, [(30, 3), (34, 6), (31, 10)], rng, 0), root(sb, [(26, 3), (22, 7), (25, 10)], 0, 1.5, 0.8),
          vine(sb, [(20, 3), (16, 7), (19, 10)], rng, 180), vine(sb, [(-15, 3), (-19, 7), (-14, 10)], rng, 180),
          fern(-33.6, -22.4, PH + 0.2, 3.4, rng), broadleaf(33.6, -22.4, PH + 0.2, 3.4, rng, 5), fern(-26.0, -22.6, PH + 0.2, 2.8, rng, 7), broadleaf(26.0, -22.6, PH + 0.2, 2.8, rng, 5),
          litter(sb, [(-36.4, -12, -24.4, -21), (12, 36.4, -24.4, -21)], 16, rng)]
    base = U([base] + gr) ^ box(-38.0, 38.0, -25.3, 25.3, 0, 200)
    # ------------------------------------------------ roof: vault, frieze, comb
    g = CLEAR + 0.1
    RB = inset(B, -1.2)
    roof = [frustum(B, ZW, RB, ZW + 1.2), box(*RB, ZW + 1.19, ZR - 2.0), frustum(RB, ZR - 2.01, inset(RB, -0.8), ZR - 1.2), box(*inset(RB, -0.8), ZR - 1.21, ZR)]
    h0 = inset(I, -1.6 - g)
    Dv = (h0[3] - h0[2]) / 2 - 0.6
    vault = [box(*h0, ZW - 1.0, ZW + 1.0), frustum(h0, ZW + 0.99, inset(h0, Dv), ZW + 1.0 + Dv)]
    yc = (B[2] + B[3]) / 2
    rj = [flags(RB[0] + 1.2, RB[1] - 1.2, RB[2] + 1.2, yc - 3.6, ZR, rng, 6.0), flags(RB[0] + 1.2, RB[1] - 1.2, yc + 3.6, RB[3] - 1.2, ZR, rng, 6.0)]
    roof = D(U(roof), vault + rj)
    fz = []
    zc = ZW + 8.6
    for s in SIDES:
        Ls = side_len(s, RB)
        fz += [on_side(_cornice(Ls, ZW + 3.0, 0.6, 1.0, True), s, RB), on_side(_cornice(Ls - 0.1, ZR - 3.9, 0.4, 0.6, True), s, RB)]
        n = max(2, int(round((Ls - 6) / 8.6)))
        us = np.linspace(-Ls / 2 + 3 + (Ls - 6) / n / 2, Ls / 2 - 3 - (Ls - 6) / n / 2, n)
        for k, u in enumerate(us):
            kind = k % 4 if s in ("front", "back") else (k + 1) % 4
            if kind == 0:
                fz.append(on_side(jaguar_mask(u, zc, 3.0, -0.9, 0.4), s, RB))
            elif kind == 2:
                fz.append(on_side(sun_disk(u, zc, 3.4, -0.9, 0.4), s, RB))
            else:
                fz.append(on_side(step_fret(u, zc, fdm_pick(2.4, 2.7), -0.8, 0.4, 1 if kind == 1 else -1), s, RB))
        fz += [on_side(cyl_y(u, ZR - 5.0, fdm_pick(0.55, 0.65), -0.6, 0.4, 12), s, RB) for u in np.arange(-Ls / 2 + 2.0, Ls / 2 - 1.5, 3.0)]
    # roof comb: pierced, stepped crest, a sun face on each side
    zb = ZR - 0.3
    comb = U([box(-20.0, 20.0, yc - 2.2, yc + 2.2, zb, ZR + 10.0), box(-16.0, 16.0, yc - 2.2, yc + 2.2, ZR + 9.9, ZR + 12.6), box(-9.0, 9.0, yc - 2.2, yc + 2.2, ZR + 12.5, ZR + 14.8),
              frustum((-21.4, 21.4, yc - 3.4, yc + 3.4), zb, (-20.0, 20.0, yc - 2.2, yc + 2.2), ZR + 1.4)])
    pier = [corbel(u, ZR + 2.0, 3.6, 7.4, yc - 6, yc + 6, top=1.2) for u in (-15.6, -8.4, 8.4, 15.6)]
    comb = D(comb, pier)
    co = [sun_disk(0, ZR + 5.8, 4.4, -0.8, 0.4).translate((0, yc - 2.2, 0)), sun_disk(0, ZR + 5.8, 4.4, -0.8, 0.4).rotate((0, 0, 180)).translate((0, yc + 2.2, 0))]
    co += [jaguar_mask(0, ZR + 12.9, 2.0, -0.6, 0.4).translate((0, yc - 2.2, 0)), jaguar_mask(0, ZR + 12.9, 2.0, -0.6, 0.4).rotate((0, 0, 180)).translate((0, yc + 2.2, 0))]
    co += [step_fret(u, ZR + 11.25, 1.5, -0.6, 0.4, 1 if u > 0 else -1).translate((0, yc - 2.2, 0)) for u in (-12.6, -5.6, 5.6, 12.6)]
    co += [step_fret(u, ZR + 11.25, 1.5, -0.6, 0.4, 1 if u > 0 else -1).rotate((0, 0, 180)).translate((0, yc + 2.2, 0)) for u in (-12.6, -5.6, 5.6, 12.6)]
    roof = U([roof] + fz + [comb] + co)
    sr = Surface(roof)
    gro = [vine(sr, [(-31.6, ZW + 2), (-30.4, ZW + 7), (-32.4, ZW + 12), (-31, ZR)], rng, 0), vine(sr, [(26, ZW + 2), (24, ZW + 8), (26.6, ZW + 14)], rng, 0),
           vine(sr, [(-10, ZW + 2), (-12, ZW + 8), (-9, ZW + 14)], rng, 90), vine(sr, [(4, ZW + 2), (7, ZW + 7), (3.6, ZW + 13)], rng, 180),
           root(sr, [(-16, ZW + 1.4), (-18, ZW + 8), (-15, ZR - 1)], 180, 1.5, 0.8), vine(sr, [(-28, 0), (-24, 6), (-26, 14)], rng, None)]
    roof = U([roof] + gro) ^ box(-38.0, 38.0, -25.3, 25.3, ZW, 200)
    return {"base": base, "roof": roof}


palace.open_view = (("roof",),)


# ------------------------------------------------------------------ Trophy Skull Rack
def skull_rack(seed=126):
    """Trophy Skull Rack (#126), 2x1, one piece (solid scenery): skull-frieze platform, timber rack, two standards."""
    rng = np.random.default_rng(seed)
    R0 = (-23.6, 23.6, -4.6, 11.8)
    ZP = PH + 12.0
    w = 9.0
    sk = w / 2 + 2.4 + 1.0
    plate = jungle_plate(2, 1, seed, flat=[inset(R0, -0.3), (-7, 7, -12.5, -4)])
    body = tier(R0, PH, ZP, "stud", rng, sides=())
    zt = PH + 0.4 * (ZP - PH)
    rt = inset(R0, 0.45 * (zt - PH) - 0.9)
    za, zb = zt + 2.0, ZP - 1.4                                       # borders of at least 1.1 mm round the sunk band
    cut, add = [], []
    hs = (zb - za) / 1.3 * 0.92                                       # skull size that fills the band
    for s in SIDES:
        L = side_len(s, rt)
        spans = [(-L / 2 + 1.5, -sk), (sk, L / 2 - 1.5)] if s == "front" else [(-L / 2 + 1.5, L / 2 - 1.5)]
        for c, d in spans:
            cut.append(on_side(box(c, d, -1, 0.7, za, zb), s, rt))
            k = max(1, int((d - c) // (hs * 1.25)))
            add += [on_side(skull_relief(c + (i + 0.5) * (d - c) / k, (za + zb) / 2 + 0.1, hs, -0.1, 1.0), s, rt) for i in range(k)]
    body = U([D(body, cut)] + add)
    st = stair(0, w, -12.2, PH, -2.6, ZP, 7, up=1.3)
    m = U([plate, body, st])
    m = D(m, [flags(R0[0] + 0.6, R0[1] - 0.6, R0[2] + 0.6, R0[3] - 0.6, ZP, rng, 5.5)])
    # rack: four posts, a top beam, three poles of skulls
    yr = 5.4
    pw = 1.25
    zr0 = ZP
    H = 27.0
    xs = (-18.0, -6.0, 6.0, 18.0)
    rk = [box(x - pw, x + pw, yr - pw, yr + pw, zr0 - 0.3, zr0 + H) for x in xs]
    rk += [lathe([(0, -0.2), (2.4, -0.2), (2.4, 0.8), (1.6, 1.6), (0, 1.6)], x, yr, zr0, 20) for x in xs]
    rk += [box(-20.6, 20.6, yr - 1.5, yr + 1.5, zr0 + H - 0.1, zr0 + H + 2.4)]
    rk += [hull([(x + a * e, yr + b * e, z0 + c) for a in (-1, 1) for b in (-1, 1) for e, c in ((pw, -0.4), (pw + 0.4, 0.0), (pw + 0.4, 1.1), (pw, 1.5))])
           for x in xs for z0 in (zr0 + 4.0, zr0 + 7.5, zr0 + 15.0, zr0 + 22.5)]                                   # cord bindings, 45-degree edges
    rk = [U(rk)]
    rp = fdm_pick(0.6, 0.65)
    sk_n = 0
    for zz in (zr0 + 8.0, zr0 + 15.5, zr0 + 23.0):
        rk.append(cyl_x(yr, zz, rp, -19.4, 19.4, 16))
        for x0, x1 in ((-16.75, -7.25), (-4.75, 4.75), (7.25, 16.75)):
            k = 2 if x1 - x0 < 10 else 3
            for i in range(k):
                xc = x0 + (i + 0.5) * (x1 - x0) / k
                rk.append(skull(xc, yr, zz - 0.2, 3.4 if k == 2 else 3.0, rng.uniform(-14, 14)))
                sk_n += 1
    assert sk_n >= 12
    # two feathered standards and offering bowls at the front
    fx = [standard(q * 20.4, -1.6, ZP - 0.1, 26.0) for q in (-1, 1)]
    fx += [jar(q * 12.0, -2.0, ZP - 0.1, 2.0, 5.0) for q in (-1, 1)]
    fx += [serpent_head(q * 6.2, -11.4, PH - 0.1, 0.62) for q in (-1, 1)]
    m = U([m] + rk + fx)
    sf = Surface(m)
    gr = [vine(sf, [(-22, PH + 1), (-19, PH + 5), (-21, PH + 10)], rng, 0), vine(sf, [(20, PH + 1), (17, PH + 6), (20, PH + 10)], rng, 0),
          root(sf, [(10, PH + 0.5), (13, PH + 6), (11, PH + 11)], 180, 1.6, 0.8), vine(sf, [(-8, PH + 1), (-12, PH + 6), (-9, PH + 10)], rng, 180),
          vine(sf, [(0, PH + 1), (3, PH + 6), (0.5, PH + 10)], rng, 90), root(sf, [(2, PH + 0.5), (-1, PH + 6), (2, PH + 11)], -90, 1.5, 0.8),
          broadleaf(-21.0, -9.4, PH + 0.2, 3.2, rng, 5), broadleaf(21.0, -9.4, PH + 0.2, 3.2, rng, 5), litter(sf, [(-24, -8, -12.2, -6), (8, 24, -12.2, -6)], 8, rng)]
    return {"rack": U([m] + gr) ^ box(-25.3, 25.3, -12.6, 12.6, 0, 200)}


JUNGLE_CEREMONIAL = {
    "jungle_ball_court": ("Ball Court", (3, 2), ball_court),
    "jungle_palace": ("Ruler's Palace", (3, 2), palace),
    "jungle_skull_rack": ("Trophy Skull Rack", (2, 1), skull_rack),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jungle_ceremonial.py",
#  "items": [
#   {"id": "village:jungle_ball_court", "name": "Ball Court", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/jungle_ball_court.jpg", "function": "ball_court",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_palace", "name": "Ruler's Palace", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/jungle_palace.jpg", "function": "palace",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_skull_rack", "name": "Trophy Skull Rack", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/jungle_skull_rack.jpg", "function": "skull_rack",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}}
#  ]}
# ///

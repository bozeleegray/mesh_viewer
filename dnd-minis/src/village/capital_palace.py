"""Royal Capital (#209): Royal Palace Keep (`capital_palace`, #210).

The royal keep of the capital, 4x4 squares (101.6 x 101.6 mm). Front = -Y. Seven prints:

    base           - a flagstone plate carrying a chamfered podium and the ground storey: a 68 mm
                     square ashlar hall, open at the top, with four round corner towers on battered
                     feet with string courses and blind arched windows. A six-step grand stair with
                     sloping balustrades, newel posts and ball finials climbs to a round-arched
                     entrance with an eleven-piece voussoir ring and keystone, flanked by two
                     engaged columns; eight arched windows with sills pierce the walls; the royal
                     crest (heater shield with a tower and a diamond in relief, under a crown)
                     is carved proud above the door. Inside, the throne room: a flagstone floor,
                     a carpet runner, a three-step dais with a throne (pointed back, ball finial,
                     armrests) and six columns with flared capitals.
    upper          - the removable upper storey: an ashlar shell on a flagstone floor slab with a
                     locating lip (cut back round the towers), four tower segments with blind
                     windows and slits, eight arched windows with sills, a balcony door opening on
                     a balcony with a balustrade on a 45-degree corbel wedge, and two hanging
                     banners (rod, bracket pins, swallowtail plate with a tower emblem). Inside, the
                     royal apartment: a canopy bed and chest, a fireplace, a wardrobe, a writing desk
                     and chair, a round table with two chairs and a bordered rug.
    roof           - the removable hip roof: 45-degree eave flare and fascia, slate courses with
                     45-degree steps, a lead top with roll seams, four gabled dormers with mullioned
                     windows, and a central octagonal spire with a ball and a swallowtail flag.
                     A lip drops into the upper storey; the roof is cut back round the towers.
    tower_roof_fl, - four removable conical slate roofs (capital_kit.conical_roof) with finials that
    tower_roof_fr,   plug into the bores in the tops of the upper tower segments.
    tower_roof_bl,
    tower_roof_br

Frame: x across, y deep (front -Y), z up; everything stays inside 101.6 x 101.6 mm."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.capital_kit import ZG, ashlar_face, conical_roof, round_ashlar as _kit_round_ashlar
from village.mtn_gatehouse import face_xf, flag_joints
from village.capital_houses import chest, hearth, stool
from village.vkit import CLEAR, FLOOR, T, D, U, box, cyl, cyl_x, cyl_y, lip_frame, prism, rod
from village.vkit_fit import make_room

HX = 50.8
Z1 = 8.0
Z2 = 54.0
Z3 = 90.0
BW = 34.0
TC = 36.0
RT = 12.5
RB = RT - T
ZTT = Z3 + 14.0
ZE = Z3 + 2.8
FACES = ("front", "right", "back", "left")
CORNERS = [(sx, sy) for sx in (-1, 1) for sy in (-1, 1)]
GZ = ZG - 0.4          # feet that sit on the plate go below its flagstone joints so no joint tunnels stay


def round_ashlar(cx, cy, r, z0, z1, rng):
    """Tower ashlar for the keep: larger blocks than the kit default (fewer joints, so the 0.25 mm
    grooves stay clear of the FDM thickness check)."""
    return _kit_round_ashlar(cx, cy, r, z0, z1, rng, course=fdm_pick(3.5, 4.0), block=fdm_pick(7.0, 10.0))


def xz_prism(poly, y0, y1):
    """Polygon (x, z) extruded along y over [y0, y1]."""
    A = [[1, 0, 0], [0, 0, -1], [0, 1, 0]]
    return prism(poly, -y1, -y0, A=A)


def arch_cut(u, w, z0, zs, y0, y1):
    """Face-local round-arched opening: straight to zs, then a semicircular head of radius w/2."""
    return box(u - w / 2, u + w / 2, y0, y1, z0, zs) + cyl_y(u, zs, w / 2, y0, y1)


def sill(u, w, z0):
    """Window sill, face-local: 0.8 proud, 45-degree underside."""
    poly = [(0.3, z0 - 1.6), (0.3, z0), (-0.8, z0), (-0.8, z0 - 0.8), (0.0, z0 - 1.6)]
    return prism(poly, u - w / 2 - 0.8, u + w / 2 + 0.8)


def mini_tower(cx, zc, y0, y1):
    """The small three-merlon tower emblem (crest, banners): x-centred on cx, 2.6 tall, in the xz plane."""
    m = fdm_pick(0.7, 1.0)
    n = fdm_pick(0.8, 1.0)
    w = 3 * m + 2 * n
    body = box(cx - w / 2, cx + w / 2, y0, y1, zc - 1.3, zc + 1.3)
    cuts = [box(cx - w / 2 + m + k * (m + n), cx - w / 2 + m + k * (m + n) + n, y0 - 1, y1 + 1, zc + 0.5, zc + 1.4)
            for k in range(2)]
    return D(body, cuts)


def ring_tower_cuts(sx, sy, z0, z1, ang_axes=True):
    """Blind arched window recesses (1.0 deep, 3.0 wide) at the tower's two outward axis directions."""
    cuts = []
    for ang in ((0 if sx > 0 else 180), (90 if sy > 0 else 270)):
        c = box(RT - 1.0, RT + 1, -1.5, 1.5, z0, z1) + cyl_x(0, z1, 1.5, RT - 1.0, RT + 1)
        cuts.append(c.rotate((0, 0, ang)).translate((sx * TC, sy * TC, 0)))
    return cuts


def tower_slits(sx, sy, z0, z1):
    cuts = []
    for ang in (0, 90, 180, 270):
        cuts.append(box(RT - 1.0, RT + 1, -1.0, 1.0, z0, z1).rotate((0, 0, ang)).translate((sx * TC, sy * TC, 0)))
    return cuts


def wall_faces(zb, zt, rng, openings, extra_clear, quoins=False):
    """Ashlar textures for the four faces (placed), with the area round each opening cleared, plus the
    through-wall cutters. openings: {face: [(u, w, z0, zs)]}; extra_clear: {face: [face-local boxes]}."""
    tex, cuts = [], []
    for i, f in enumerate(FACES):
        t = ashlar_face(2 * BW, zb, zt, rng, parity=i % 2, quoins=quoins)
        clears = list(extra_clear.get(f, []))
        local_cuts = []
        for (u, w, z0, zs) in openings.get(f, []):
            clears.append(arch_cut(u, w + 2.0, z0 - 2.6, zs, -2, 1.0))
            local_cuts.append(arch_cut(u, w, z0, zs, -3, T + 1))
        t = D(t, clears)
        tex.append(face_xf(t, f, -BW, BW, -BW, BW))
        cuts += [face_xf(c, f, -BW, BW, -BW, BW) for c in local_cuts]
    return tex, cuts


# ------------------------------------------------------------------ base
def _crest():
    p = 0.8
    ya, yb = -BW - p, -BW + 0.3
    zb = Z1 + 37.0
    right = [(4.5, Z2 - 3.4), (4.5, Z2 - 7.0)]
    for k in range(1, 8):
        s = k / 8.0
        right.append((4.5 * (1 - s ** 1.5), Z2 - 7.0 - (Z2 - 7.0 - zb) * s))
    pts = right + [(0.0, zb)] + [(-x, z) for x, z in reversed(right)]
    shield = xz_prism(pts, ya, yb)
    rel0, rel1 = ya - 0.3, ya + 0.01
    relief = [mini_tower(0.0, 47.3, rel0, rel1),
              xz_prism([(0, 48.9), (1.0, 49.9), (0, 50.9), (-1.0, 49.9)], rel0, rel1)]
    crown = [box(-3.5, 3.5, ya, yb, Z2 - 3.8, Z2 - 2.0)]
    for cx in (-2.2, 0.0, 2.2):
        crown.append(xz_prism([(cx - 0.8, Z2 - 2.1), (cx + 0.8, Z2 - 2.1), (cx, Z2 - 0.8)], ya, yb))
    return U([shield] + relief + crown)


def _entrance():
    zs = Z1 + 23.0
    ring = cyl_y(0, zs, 12.0, -BW - 0.6, -BW + 0.3) - cyl_y(0, zs, 8.0, -BW - 1, -BW + 1)
    ring = ring ^ box(-13, 13, -BW - 1, -BW + 1, zs, zs + 13)
    g = fdm_pick(0.35, 0.6)
    gaps = [box(7.5, 12.5, -BW - 1, -BW + 1, -g / 2, g / 2).rotate((0, -180.0 * k / 11, 0)).translate((0, 0, zs))
            for k in range(1, 11)]
    ring = D(ring, gaps)
    key = box(-1.8, 1.8, -BW - 1.0, -BW + 0.3, Z1 + 30.5, Z1 + 36.0)
    parts = [ring, key]
    for sx in (-1, 1):
        x = sx * 11.5
        parts.append(cyl(x, -BW, Z1 - 0.01, 1.8, 34.0 + 0.01, config.seg(32)))
        parts.append(box(x - 2.3, x + 2.3, -BW - 2.3, -BW + 0.3, Z1 - 0.01, Z1 + 1.2))
        parts.append(box(x - 2.3, x + 2.3, -BW - 2.3, -BW + 0.3, Z1 + 34.0, Z1 + 35.6))
    return U(parts)


def _stair():
    parts = []
    for i in range(6):
        parts.append(box(-14, 14, -BW - 2 - (6 - i) * 2.4, -BW - 1.0, GZ, ZG + (i + 1) * 1.0))
    poly = [(-50.4, GZ), (-33.9, GZ), (-33.9, Z1 + 4.0), (-50.4, ZG + 4.0)]
    parts += [prism(poly, 14, 15.6), prism(poly, -15.6, -14)]
    for sx in (-1, 1):
        x = sx * 14.8
        parts.append(box(x - 1.2, x + 1.2, -50.4, -48.0, GZ, ZG + 6.0))
        parts.append(Manifold.sphere(1.3, config.seg(24)).translate((x, -49.2, ZG + 6.0 + 0.9)))
    return U(parts)


def _throne():
    z0 = Z1 - 0.4
    parts = [box(-5, 5, -BW + T - 0.5, 19.5, z0, Z1 + 0.3)]
    for i in range(3):
        parts.append(box(-12, 12, 19.0 + 2.4 * i, BW - T + 0.3, z0, Z1 + 1.0 * (i + 1)))
    parts += [box(-4, 4, 25.0, 30.0, Z1 + 2.9, Z1 + 8), box(-4, 4, 29.0, 31.0, Z1 + 7.9, Z1 + 22.1)]
    for cx in (-2.7, 0.0, 2.7):
        parts.append(xz_prism([(cx - 1.2, Z1 + 22.0), (cx + 1.2, Z1 + 22.0), (cx, Z1 + 24.0)], 29.0, 31.0))
    parts.append(Manifold.sphere(0.9, config.seg(24)).translate((0, 30.0, Z1 + 24.4)))
    for sx in (-1, 1):
        a, b = sorted((sx * 3.9, sx * 4.9))
        parts.append(box(a, b, 25.0, 30.0, Z1 + 7.9, Z1 + 11))
    for sx in (-1, 1):
        for y in (-16, 0, 16):
            x = sx * 16.0
            parts.append(cyl(x, y, Z1 - 0.01, 2.0, Z2 - 2.0 - Z1 + 0.01, config.seg(32)))
            parts.append(box(x - 2.5, x + 2.5, y - 2.5, y + 2.5, z0, Z1 + 1.0))
            parts.append(Manifold.batch_hull([box(x - 2, x + 2, y - 2, y + 2, Z2 - 3.0, Z2 - 2.99),
                                              box(x - 2.5, x + 2.5, y - 2.5, y + 2.5, Z2 - 2.01, Z2 - 2.0)]))
    return U(parts)


def make_base(rng):
    seg = config.seg(96)
    plate = Manifold.batch_hull([box(-HX, HX, -HX, HX, 0, ZG - 0.6),
                                 box(-HX + 0.6, HX - 0.6, -HX + 0.6, HX - 0.6, ZG - 0.01, ZG)])
    plate = D(plate, flag_joints(-HX + 1, HX - 1, -HX + 1, HX - 1, ZG, rng, size=5.0))
    pod = Manifold.batch_hull([box(-BW - 2, BW + 2, -BW - 2, BW + 2, GZ, Z1 - 1.0),
                               box(-BW - 1, BW + 1, -BW - 1, BW + 1, Z1 - 0.01, Z1)])
    pod = D(pod, flag_joints(-BW + T, BW - T, -BW + T, BW - T, Z1, rng, size=5.0))
    walls = box(-BW, BW, -BW, BW, Z1, Z2) - box(-BW + T, BW - T, -BW + T, BW - T, Z1, Z2 + 1)
    win = lambda u, w: (u, w, Z1 + 14.0, Z1 + 28.0)
    openings = {"front": [win(-18, 7), win(18, 7), (0.0, 16.0, Z1, Z1 + 23.0)],
                "right": [win(-12, 7), win(12, 7)], "left": [win(-12, 7), win(12, 7)],
                "back": [win(-12, 7), win(12, 7)]}
    clear_front = [box(-14.5, 14.5, -2, 1, Z1 - 1, Z1 + 37.0), box(-5.5, 5.5, -2, 1, Z1 + 36.0, Z2 + 1)]
    # the front door is cut by its own opening above; its clear box is the larger one
    tex, cuts = wall_faces(Z1, Z2, rng, openings, {"front": clear_front})
    walls = U([walls] + tex)
    walls = D(walls, cuts)
    # the door's semicircular head: crown at Z1 + 31
    parts = [plate, pod, walls]
    for f in FACES:
        for (u, w, z0, zs) in openings[f]:
            if w == 7:
                parts.append(face_xf(sill(u, w + 0.8, z0), f, -BW, BW, -BW, BW))
    for sx, sy in CORNERS:
        cx, cy = sx * TC, sy * TC
        tw = cyl(cx, cy, GZ, RT, Z2 - GZ, seg)
        tw = D(tw, round_ashlar(cx, cy, RT, Z1, Z2, rng))
        tw = D(tw, ring_tower_cuts(sx, sy, Z1 + 14.0, Z1 + 22.0))
        foot = cyl(cx, cy, GZ, RT + 1.0, Z1 - 1.0 - GZ, seg)
        fr = Manifold.cylinder(1.0, RT + 1.0, RT, seg).translate((cx, cy, Z1 - 1.0))
        sc = Manifold.cylinder(0.8, RT, RT + 0.8, seg).translate((cx, cy, Z2 - 2.0)) + cyl(cx, cy, Z2 - 1.2, RT + 0.8, 1.2, seg)
        parts += [tw, foot, fr, sc]
    parts += [_stair(), _entrance(), _crest(), _throne()]
    # door opening is cut from the wall already; stair/entrance/podium added after
    return U(parts)


# ------------------------------------------------------------------ upper storey
def _balcony():
    zb = Z2 + FLOOR
    parts = [box(-10, 10, -40.5, -BW + 0.5, Z2, zb),
             prism([(-35.2, Z2 + 0.01), (-40.5, Z2 + 0.01), (-35.2, Z2 - 5.3)], -10, 10)]
    rail = 1.2
    rh = fdm_pick(0.5, 0.55)
    ztop = zb + 7.0
    runs = [(-10, 10, -40.5, -39.3), (-10, -8.8, -40.5, -BW + 0.5), (8.8, 10, -40.5, -BW + 0.5)]
    for (x0, x1, y0, y1) in runs:
        parts.append(box(x0, x1, y0, y1, zb - 0.01, zb + rail))
        parts.append(box(x0, x1, y0, y1, ztop, ztop + rail))
        xc, yc = (x0 + x1) / 2, (y0 + y1) / 2
        if x1 - x0 > y1 - y0:
            ts = np.arange(x0 + 1.4, x1 - 0.9, 2.0)
            pts = [(t, yc) for t in ts]
        else:
            ts = np.arange(y0 + 1.4, y1 - 0.9, 2.0)
            pts = [(xc, t) for t in ts]
        for (px, py) in pts:
            parts.append(cyl(px, py, zb + rail - 0.01, rh, ztop - zb - rail + 0.02, config.seg(16)))
    for sx in (-1, 1):
        parts.append(box(sx * 9.4 - 0.8, sx * 9.4 + 0.8, -40.5, -38.9, zb - 0.01, ztop + rail))
    return U(parts)


def _banner(u):
    rr = fdm_pick(0.6, 0.6)
    yr = -BW - 1.2
    zr = Z3 - 3.0
    bt = fdm_pick(1.0, 1.0)
    parts = [cyl_x(yr, zr, rr, u - 4, u + 4, config.seg(16))]
    bw = fdm_pick(1.2, 1.2)
    for du in (-3.0, 3.0):
        parts.append(box(u + du - bw / 2, u + du + bw / 2, yr - 0.6, -BW + 0.4, zr - 0.6, zr + 0.6))
    plate = box(u - 3, u + 3, -BW - 0.6 - bt, -BW - 0.6, Z3 - 21.0, zr)
    notch = xz_prism([(u - 1.5, Z3 - 21.1), (u + 1.5, Z3 - 21.1), (u, Z3 - 18.0)], -BW - 3, -BW)
    plate = plate - notch
    parts.append(plate)
    parts.append(mini_tower(u, Z3 - 12.0, -BW - 0.6 - bt - 0.4, -BW - 0.6 - bt + 0.01))
    return U(parts)


def _canopy_bed(x0, x1, y0, y1, z, hp=20.0):
    """Four-poster bed against the wall y = y1: base, mattress, coverlet, pillows, headboard, turned
    posts and a canopy frame with a valance round it."""
    pr = fdm_pick(0.7, 0.9)
    vt = fdm_pick(0.8, 1.2)
    parts = [box(x0, x1, y0, y1, z - 0.4, z + 3.0), box(x0 + 0.4, x1 - 0.4, y0 + 0.4, y1 - 0.6, z + 2.99, z + 4.4),
             box(x0, x1, y1 - 1.2, y1 + 0.01, z - 0.4, z + 9.0)]                                   # headboard
    xm = (x0 + x1) / 2
    parts += [Manifold.sphere(1.0, config.seg(16)).scale((2.2, 1.3, 0.7)).translate((xm + dx, y1 - 3.0, z + 4.6)) for dx in (-2.6, 2.6)]
    parts.append(box(x0 + 0.2, x1 - 0.2, y0 + 0.2, y1 - 5.6, z + 4.39, z + 5.0))                 # coverlet
    parts.append(box(x0 - 0.01, x1 + 0.01, y0 + 0.2, y0 + 0.2 + vt, z + 0.6, z + 4.2))          # coverlet fall at the foot
    for x in (x0 + pr, x1 - pr):
        for y in (y0 + pr, y1 - pr + 0.4):        # back posts let 0.4 mm into the wall (a tangent post is a line contact)
            parts.append(cyl(x, y, z - 0.4, pr, hp + 0.4, config.seg(16)))
            parts.append(Manifold.sphere(pr + 0.5, config.seg(16)).translate((x, y, z + 3.6)))
    zt = z + hp
    parts += [box(x0, x1, y0, y0 + vt, zt - 2.6, zt), box(x0, x1, y1 - vt, y1, zt - 2.6, zt),
              box(x0, x0 + vt, y0, y1, zt - 2.6, zt), box(x1 - vt, x1, y0, y1, zt - 2.6, zt)]         # valance
    sw = fdm_pick(0.9, 1.3)
    parts += [box(x0 + 0.5, x1 - 0.5, y, y + sw, zt - sw, zt) for y in np.arange(y0 + 3.0, y1 - 2.0, 3.6)]  # canopy slats
    return U(parts)


def _chair(x, y, z, facing=-1):
    """High-backed chair with arms; the back on the side away from `facing` (+1 faces +y)."""
    lg = fdm_pick(1.0, 1.2)
    parts = [box(x - 2.0, x + 2.0, y - 2.0, y + 2.0, z + 3.6, z + 4.6)]
    parts += [box(x + dx - lg / 2, x + dx + lg / 2, y + dy - lg / 2, y + dy + lg / 2, z - 0.4, z + 3.61)
              for dx in (-1.4, 1.4) for dy in (-1.4, 1.4)]
    yb0, yb1 = sorted((y - facing * 2.0, y - facing * (2.0 - fdm_pick(1.0, 1.4))))
    parts.append(box(x - 2.0, x + 2.0, yb0, yb1, z + 4.59, z + 11.0))
    parts += [Manifold.sphere(0.8, config.seg(16)).translate((x + dx, (yb0 + yb1) / 2, z + 11.4)) for dx in (-1.4, 1.4)]
    return U(parts)


def _apartment(zf):
    """Royal apartment on the upper floor: canopy bed and chest, fireplace, wardrobe, writing desk
    and chair, a round table with two chairs, a bordered rug. Kept clear of the tower bores (the
    interior corners within 12.5 mm of each tower axis) and of the balcony door."""
    yb, xi = BW - T, BW - T
    out = [_canopy_bed(-6.5, 6.5, yb - 16.0, yb, zf)]
    out.append(chest(-4.5, 4.5, yb - 19.6, yb - 16.4, zf, h=3.4))
    out.append(hearth(19.5, yb, zf))
    # wardrobe on the west wall between the windows
    wd = box(-xi - 0.01, -xi + 3.6, -6.0, 6.0, zf - 0.4, zf + 18.0)
    wd = D(wd, [box(-xi + 3.3, -xi + 4, y0 + 0.8, y0 + 5.2, zf + 1.2, zf + 16.0) for y0 in (-6.0, 0.0)])
    out += [wd, box(-xi - 0.01, -xi + 4.2, -6.6, 6.6, zf + 17.99, zf + 19.0)]
    # writing desk and chair on the east wall
    dt = fdm_pick(1.0, 1.2)
    lg = fdm_pick(1.0, 1.2)
    desk = [box(xi - 5.0, xi + 0.01, -5.0, 5.0, zf + 7.0 - dt, zf + 7.0)]
    desk += [box(x, x + lg, y, y + lg, zf - 0.4, zf + 7.0 - dt + 0.01) for x in (xi - 4.6, xi - 0.6 - lg + 0.6) for y in (-4.6, 4.6 - lg)]
    desk += [box(xi - 3.6, xi - 1.0, -2.6, 0.4, zf + 6.99, zf + 7.6), cyl(xi - 2.0, 2.6, zf + 6.99, 0.6, 1.2, config.seg(12))]
    out += desk
    out.append(_chair(xi - 8.0, 0.0, zf, facing=1).rotate((0, 0, 0)))
    # round table with two chairs, front-west quarter
    tx, ty = -15.0, -13.0
    out += [cyl(tx, ty, zf - 0.4, fdm_pick(0.9, 1.1), 7.0, config.seg(16)), cyl(tx, ty, zf - 0.4, 2.4, 0.9, config.seg(24)),
            cyl(tx, ty, zf + 6.0, 4.2, 1.0, config.seg(40)), cyl(tx, ty, zf + 3.4, 1.0, 2.7, config.seg(24), r2=4.2)]
    out += [cyl(tx - 1.2, ty + 1.0, zf + 6.99, 0.6, 1.8, config.seg(12)), cyl(tx + 1.4, ty - 0.6, zf + 6.99, 1.3, 0.5, config.seg(20))]
    out += [_chair(tx, ty - 7.0, zf, facing=1), _chair(tx, ty + 7.0, zf, facing=-1)]
    # bordered rug in the middle of the floor
    rt = fdm_pick(0.5, 1.1)
    rug = box(-11.0, 11.0, -12.0, 8.0, zf - 0.9, zf + rt)        # sunk below the flagstone joints (no closed tunnels)
    if not config.FDM:
        rug = D(rug, [box(-10.0, 10.0, -11.0, 7.0, zf + rt - 0.25, zf + 1) - box(-9.2, 9.2, -10.2, 6.2, zf, zf + 2)])
    out.append(rug)
    return out


def make_upper(rng):
    seg = config.seg(96)
    shell = box(-BW, BW, -BW, BW, Z2, Z3) - box(-BW + T, BW - T, -BW + T, BW - T, Z2 + FLOOR, Z3 + 1)
    zf = Z2 + FLOOR
    win = lambda u: (u, 6.0, Z2 + 12.0, Z2 + 24.0)
    openings = {"front": [win(-19.5), win(19.5), (0.0, 14.0, zf, zf + 23.0)],
                "right": [win(-12), win(12)], "left": [win(-12), win(12)], "back": [win(-12), win(12)]}
    extra = {"front": [box(-11.5, 11.5, -2, 1, Z2 - 1, Z2 + 12.0)]}
    tex, cuts = wall_faces(Z2, Z3, rng, openings, extra)
    shell = D(U([shell] + tex), cuts)
    joints = flag_joints(-BW + T, BW - T, -BW + T, BW - T, zf, rng, size=5.0)   # always drawn: keeps the rng sequence
    if not config.FDM:  # FDM: the joints are below one extrusion line and leave slivers beside the rug
        shell = D(shell, joints)
    lip = lip_frame(2 * BW, 2 * BW, Z2 + 0.01, 3.01)
    lip = D(lip, [cyl(sx * TC, sy * TC, Z2 - 5, RT + CLEAR, 10, seg) for sx, sy in CORNERS])
    parts = [shell, lip, _balcony(), _banner(-11.5), _banner(11.5)] + _apartment(zf)
    for f in FACES:
        for (u, w, z0, zs) in openings[f]:
            if w == 6.0:
                parts.append(face_xf(sill(u, w + 0.8, z0), f, -BW, BW, -BW, BW))
    for sx, sy in CORNERS:
        cx, cy = sx * TC, sy * TC
        tw = cyl(cx, cy, Z2, RT, ZTT - Z2, seg)
        tw = D(tw, round_ashlar(cx, cy, RT, Z2, ZTT - 4, rng))
        tw = D(tw, ring_tower_cuts(sx, sy, Z2 + 12.0, Z2 + 20.0))
        tw = D(tw, tower_slits(sx, sy, ZTT - 10.0, ZTT - 5.0))
        tw = D(tw, [cyl(cx, cy, ZTT - 4.0, RB, 5.0, seg)])
        parts.append(tw)
    return U(parts)


# ------------------------------------------------------------------ roof
def make_roof(rng):
    seg = config.seg(96)
    sq = lambda h, z: box(-h, h, -h, h, z, z + 0.01)
    flare = Manifold.batch_hull([box(-BW, BW, -BW, BW, Z3, Z3 + 0.01),
                                 box(-BW - 1.6, BW + 1.6, -BW - 1.6, BW + 1.6, Z3 + 1.6 - 0.01, Z3 + 1.6)])
    fascia = box(-BW - 1.6, BW + 1.6, -BW - 1.6, BW + 1.6, Z3 + 1.6 - 0.01, ZE)
    s = lambda z: BW + 1.6 - (z - ZE)
    dz = 2.6
    stepv = fdm_pick(0.4, 0.5)
    parts = [flare, fascia]
    z = ZE
    first = True
    while s(z) > 10.0 + dz:
        st = 0.0 if first else stepv
        first = False
        if st > 0:
            parts.append(Manifold.batch_hull([sq(s(z), z), sq(s(z) + st, z + st), sq(s(z + dz) + 2 * st, z + dz - 0.01),
                                              sq(s(z + dz), z + dz - 0.01)]))
        z += dz
    zl = z
    sl = s(zl)
    parts.append(Manifold.batch_hull([sq(s(ZE), ZE - 0.01), sq(sl, zl - 0.01)]).translate((0, 0, 0.0))
                 + box(-sl, sl, -sl, sl, zl - 0.01, zl + 0.6))
    # first course without a step is the core itself; seams across the lead top
    sw = fdm_pick(0.8, 1.0)
    for x in (-5.0, 0.0, 5.0):
        parts.append(box(x - sw / 2, x + sw / 2, -sl + 0.5, sl - 0.5, zl + 0.5, zl + 1.2))
    # spire
    z0 = zl + 0.6
    pr = fdm_pick(0.5, 0.55)
    zt = z0 + 20.0
    parts.append(Manifold.cylinder(20.0, 6.0, 0.8, 8).translate((0, 0, z0)))
    parts.append(Manifold.cylinder(1.6, 1.6, 1.0, config.seg(16)).translate((0, 0, zt - 1.0)))
    parts.append(Manifold.sphere(1.2, config.seg(24)).translate((0, 0, zt + 1.6)))
    ztip = zt + 1.6 + 10.0
    parts.append(cyl(0, 0, zt + 1.6, pr, 10.0, config.seg(16)))
    ft = fdm_pick(0.8, 1.0)
    flag = box(-0.3, 7.0, -ft / 2, ft / 2, ztip - 4.5, ztip)
    flag = flag - xz_prism([(7.1, ztip - 2.25 - 1.5), (7.1, ztip - 2.25 + 1.5), (5.0, ztip - 2.25)], -ft, ft)
    parts.append(flag)
    roof = U(parts)
    # dormers
    zd = ZE + 6.0
    m = fdm_pick(0.3, 0.5)
    body = box(-4.5, 4.5, -29.6, -16.0, zd - 1.0, zd + 8.0)
    gable = xz_prism([(-5.2, zd + 7.9), (5.2, zd + 7.9), (0, zd + 13.2)], -30.2, -16.0)
    dorm = body + gable
    dorm = dorm - box(-2.2, 2.2, -29.7, -28.6, zd + 1.5, zd + 7.0)
    dorm = U([dorm, box(-m, m, -29.1, -28.5, zd + 1.5, zd + 7.0), box(-2.2, 2.2, -29.1, -28.5, zd + 4.0 - m, zd + 4.0 + m)])
    roof = U([roof] + [dorm.rotate((0, 0, 90 * k)) for k in range(4)])
    roof = D(roof, [cyl(sx * TC, sy * TC, Z3 - 5, RT + CLEAR, 80, seg) for sx, sy in CORNERS])
    lip = lip_frame(2 * BW, 2 * BW, Z3 + 0.01, 3.01)
    lip = D(lip, [cyl(sx * TC, sy * TC, Z3 - 5, RT + CLEAR, 10, seg) for sx, sy in CORNERS])
    return roof + lip


@make_room(("base", "upper"))
def palace(seed=210):
    rng = np.random.default_rng(seed)
    out = {"base": make_base(rng), "upper": make_upper(rng), "roof": make_roof(rng)}
    for name, (sx, sy) in (("fl", (-1, -1)), ("fr", (1, -1)), ("bl", (-1, 1)), ("br", (1, 1))):
        out["tower_roof_" + name] = conical_roof(sx * TC, sy * TC, RT, ZTT, 26.0, RB)
    return out


palace.open_view = (("roof", "tower_roof_fl", "tower_roof_fr", "tower_roof_bl", "tower_roof_br"),
                    ("upper", "roof", "tower_roof_fl", "tower_roof_fr", "tower_roof_bl", "tower_roof_br"))
palace.open_el = 60.0

CAPITAL_PALACE = {"capital_palace": ("Royal Palace Keep", (4, 4), palace)}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_palace.py",
#  "items": [
#   {"id": "village:capital_palace", "name": "Royal Palace Keep", "kind": "building", "grid_w": 4, "grid_h": 4, "preview": "dnd-minis/previews/village/capital_palace.jpg", "function": "palace",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///

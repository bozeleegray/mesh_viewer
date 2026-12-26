"""Ethereal Mist Village (#1496), batch 1: homes, on the set kit (village/eth_kit.py).

  eth_mist_cottage   Mist Cottage (#1497, 2x2): a slate-roofed cottage on three columns of mist, one corner fading away.
  eth_veil_house     Veil-Weaver's House (#1498, 2x2): an eight-sided house under a spire, veils draped over its porch,
                     and a loom that draws threads out of a basin of mist.
  eth_fading_manor   Fading Manor (#1499, 3x3): a grand house whose east wing is half gone, with a stair into nowhere.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.eth_kit import (PH, SEAT, ashlar, ball, bank, buttress, constellation, courses, crystal, crystal_row, curl, door_leaf, doorway, drift,
                             fade, fade_gable, fade_spire, frustum, gable_hollow, gable_roof, hull, inset, lantern, lathe, length, mark, mist_column, mist_plate, moon_finial, pale_hearth,
                             polar, put, put_in, rose, seat_cut, spiral_stair, spire_roof, star, star_chart, star_disc, star_finial, string_course,
                             turn, upright, veil, window)
from village.ud_kit import bed, chest, stool
from village.vkit import D, T, U, box, cyl, cyl_x, cyl_y, floor_flags, pointed_shape, rod

C8, T8 = math.cos(math.pi / 8), math.tan(math.pi / 8)
LIM2, LIM3 = 25.3, 38.0                     # half size of a 2- and a 3-square plate, less a hair


# ------------------------------------------------------------------ shared
def walls(r, z0, z1, faces, rng, skip_inner=()):
    """Ashlar wall shell on the rectangle r from the floor z0 to z1. faces: {face: [(solid, cutter)]}. The outer
    blocks stop at the surrounds, the inner faces carry joints. Returns (shell, dress, cutters)."""
    inn = inset(r, T)
    m = box(*r, z0, z1) - box(*inn, z0 - 1, z1 + 1)
    dress, cuts, joints = [], [], []
    for f in ("front", "right", "back", "left"):
        ops = faces.get(f, [])
        cu = [put(c, f, r) for _, c in ops]
        cuts += cu
        so = [put(s, f, r) for s, _ in ops]
        dress.append(D(put(ashlar(length(f, r), z0, z1, rng), f, r), cu + so))
        dress += so
        if f not in skip_inner:
            joints.append(D(put_in(courses(length(f, inn), z0 + 0.4, z1 - 3.4, rng), f, inn), [c.translate((0, 0, -1.3)) for c in cu] + cu))      # no joint close under a sill
    return D(m, joints), dress, cuts


def steps(x0, x1, y0, y1, z0, z1, n):
    """Flight of n broad steps that rises towards +y, with rounded nosings."""
    out, h = [], fdm_pick(1.0, 1.35)
    for k in range(n):
        ya, z = y0 + (y1 - y0) * k / n, z0 + (z1 - z0) * (k + 1) / n
        out += [box(x0 + 0.3, x1 - 0.3, ya + 0.4, y1, z0 - 1.0, z), hull([(x, y, q) for x in (x0, x1) for y, q in ((ya + 0.4, z - h), (ya, z - h + 0.4), (ya, z), (y1, z), (y1, z - h))])]
    return U(out)


def round_table(x, y, z, r=3.6, h=8.0):
    top = fdm_min(1.0, 1.3)
    return lathe([(0, -0.3), (2.2, -0.3), (1.1, 1.4), (0.95, h - top - r + 1.0), (r, h - top), (r, h), (0, h)], x, y, z, 36)


def globe(x, y, z, r=1.7):
    """Globe of the planes in a ring stand."""
    w = fdm_pick(0.6, 0.8)
    ring = (cyl_y(0, 0, r + w + 0.15, -w, w, config.seg(32)) - cyl_y(0, 0, r - 0.25, -2, 2, config.seg(32))).translate((x, y, z + r + 2.0))
    return U([lathe([(0, -0.2), (1.5, -0.2), (0.7, 1.0), (0.7, 2.2), (0, 2.2)], x, y, z, 20), ball(x, y, z + r + 2.0, r, seg=28), ring])


def candles(x, y, z, h=4.6, s=1.5):
    r = fdm_pick(0.55, 0.8)
    out = [lathe([(0, -0.2), (1.3, -0.2), (0.6, 0.8), (0.6, h * 0.55), (0, h * 0.55)], x, y, z, 16), box(x - s - r, x + s + r, y - r, y + r, z + h * 0.5, z + h * 0.5 + 2 * r)]
    for q, e in ((-s, 0.0), (0, 0.9), (s, 0.0)):
        out += [cyl(x + q, y, z + h * 0.5, r, h * 0.42 + e, 14), ball(x + q, y, z + h * 0.92 + e + 0.3, r, (1, 1, 1.5), 12)]
    return U(out)


# ------------------------------------------------------------------ Mist Cottage
def mist_cottage(seed=1497):
    """Mist Cottage (#1497), 2x2. Pieces: cottage, roof."""
    rng = np.random.default_rng(seed)
    FZ, ZW = 14.0, 52.4                                                        # the star over the door ends below the roof
    r = (-17.4, 17.4, -8.8, 23.4)
    inn = inset(r, T)
    corner = (r[1], r[3])
    dx = -5.6                                                                   # door axis
    L = LIM2
    # ground: three columns of mist, billows round them, a star at the foot of the steps
    cl = inset(r, 0.7)
    ops = [mist_column(-10.4, -1.8, PH - 0.5, FZ - 1.6, 5.4, seed, clip=cl), mist_column(10.4, -1.8, PH - 0.5, FZ - 1.6, 5.4, seed + 1, twist=-9.0, clip=cl),
           mist_column(-2.4, 14.8, PH - 0.5, FZ - 1.6, 5.8, seed + 2, sx=1.9, sy=1.1, flutes=8, clip=cl)]
    for x, y, q, h in ((-21.0, -14.5, 4.6, 4.4), (-22.0, 6.0, 3.6, 3.0), (20.6, -12.0, 5.0, 4.8), (22.0, 6.0, 3.4, 3.2), (-20.5, 21.0, 4.6, 3.8), (16.5, 20.5, 5.4, 4.6), (9.0, -19.5, 4.4, 3.2)):
        ops += bank(x, y, q, h, rng)
    plate = mist_plate(2, 2, seed, flat=[(dx - 8.6, dx + 8.6, -26, -9)], eddies=[(15.0, -21.0, 5.0, 1), (-18.6, -21.4, 4.4, -1), (21.0, 14.0, 4.0, -1)], ops=ops)
    slab = U([frustum(inset(r, 2.6), FZ - 3.5, inset(r, -0.3), FZ - 0.65), box(*inset(r, -0.3), FZ - 0.66, FZ)])
    slab = slab - floor_flags(r[1] - r[0], r[3] - r[2], FZ, rng).translate(((r[0] + r[1]) / 2, (r[2] + r[3]) / 2, 0))
    st = steps(dx - 7.6, dx + 7.6, -24.6, r[2] + 0.6, PH, FZ, 5)
    # walls
    faces = {"front": [doorway(dx, FZ, 13.0, 30.4), window(10.2, FZ + 8.0, 6.0, 18.0)],
             "left": [window(-7.4, FZ + 8.0, 6.4, 19.0), window(7.4, FZ + 8.0, 6.4, 19.0)],
             "right": [window(-8.6, FZ + 9.0, 6.0, 18.0)],
             "back": [window(9.0, FZ + 8.0, 6.4, 19.0)]}
    shell_, dress, cuts = walls(r, FZ, ZW, faces, rng)
    dress += [string_course(r, FZ + 1.3, 0.8, 1.3) - box(dx - 9.6, dx + 9.6, -99, r[2] + 1, 0, FZ + 9)]
    dress += [put(buttress(30.0, 3.0, 2.3).translate((u, 0, FZ)), f, r) for f, u in (("left", -14.0), ("left", 0.0), ("left", 14.4), ("right", -14.2), ("right", -0.4), ("back", 15.4), ("back", 2.4))]
    dress += [put(mark(k, 1.9, -0.8, 0.3).translate((u, 0, ZW - 2.7)), f, r) for k, f, u in ((1, "front", 10.2), (0, "left", -7.4), (2, "left", 7.4), (2, "right", -8.6), (0, "back", 9.0))]
    dress.append(lantern(dx + 10.4, r[2], FZ + 23.5, 4.4))
    dress.append(U([hull([(10.2 + s * a, r[2] + y, z) for s in (-1, 1) for a, y, z in ((3.6, 0.4, FZ + 0.2), (3.6, -0.9, FZ + 0.2), (4.4, -3.0, FZ + 2.3), (4.4, -3.0, FZ + 3.8), (4.4, 0.4, FZ + 3.8))])]      # trough of crystals
                    + [crystal(10.2 + x, r[2] - 1.5, FZ + 3.7, 0.8, h, 6 * x, 90) for x, h in ((-3.0, 3.0), (-1.1, 4.4), (0.9, 3.6), (2.9, 2.6))]))
    m = D(U([shell_] + dress), cuts)
    m = U([m] + [put(s, f, r) for f, o in faces.items() for s, _ in o])         # tracery back into the cut openings
    m = U([D(m, [seat_cut(inn, ZW)]), slab])
    # the rear corner breaks up
    m = fade(m, corner, (FZ - 4, ZW), lambda z: 6.0 + 0.36 * (z - FZ), rng)
    # inside
    hx = inn[1]
    fit = [door_leaf(12.6, 29.6).rotate((0, 0, 90)).translate((dx - 6.3 + 1.0, inn[2] - 0.4, FZ)),
           bed(inn[0] + 4.7, inn[3] - 8.0, FZ, 8.4, 15.6), put_in(pale_hearth(11.0, 15.0, 3.6).translate((5.4, 0, FZ)), "right", inn),
           put_in(star_chart(10.5, 9.0).translate((-1.6, 0, FZ + 15.0)), "back", inn), round_table(hx - 5.2, inn[2] + 5.0, FZ, 3.4, 7.6), globe(hx - 5.6, inn[2] + 5.4, FZ + 7.5, 1.4),
           stool(hx - 10.6, inn[2] + 4.4, FZ, 4.8, 1.9), chest(-2.0, inn[3] - 2.6, FZ, 0, 6.4, 4.0, 3.2), box(inn[0] - 0.3, inn[0] + 2.4, 1.0, 4.6, FZ + 9.0, FZ + 10.2)]
    fit.append(hull([(inn[0] - 0.2, y, FZ + z) for y in (1.4, 4.2) for z in (6.8, 9.1)] + [(inn[0] + 2.2, y, FZ + 9.1) for y in (1.4, 4.2)]))
    fit += [cyl(inn[0] + 1.2, y, FZ + 10.0, 0.75, h, 16) for y, h in ((1.9, 2.6), (3.7, 1.9))]
    m = U([m, U(fit) ^ box(inn[0] - 0.4, inn[1] + 0.4, inn[2] - 0.6, inn[3] + 0.4, FZ - 0.4, ZW - 4)])
    # ribbons of mist carry the lost stones away
    dr = [drift([(17.0, 9.5, 26.0), (19.8, 12.6, 32.5), (20.6, 17.0, 39.0), (17.6, 20.6, 46.0)], rng, 4, 4.4, 2.4, 0.9, 5.0, 150),
          drift([(4.8, 22.4, 26.0), (9.0, 22.6, 31.5), (13.8, 21.4, 37.0), (17.0, 17.0, 43.0)], rng, 3, 3.8, 2.4, 0.85, 0),
          drift([(12.0, 17.4, 12.0), (16.4, 20.4, 16.5), (19.6, 21.0, 22.5), (18.4, 17.6, 29.0), (20.0, 14.4, 34.0)], rng, 3, 4.0, 2.6, 0.95, 0)]
    cu = [curl(-22.0, -10.0, PH + 0.2, 7.5, 100), curl(21.2, -16.0, PH + 0.6, 8.0, 80, 1.05), curl(-19.6, 23.2, PH + 1.0, 6.4, 0, 0.9), curl(-21.8, 10.4, PH, 5.6, -90, 0.85)]
    base = U([plate, st, m] + dr + cu) ^ box(-L, L, -L, L, 0, ZW + 14)
    # roof
    H, jt = 31.0, {}
    rf = gable_roof(r, ZW, H, rng, n=9, over=1.7, bow=1.3, joints=jt)
    zr = ZW + H + 1.7 + 0.6
    top = [crystal_row((0, r[2] + 2.0), (0, r[3] - 9.0), zr, rng, 6, (3.0, 7.4), peak=0.12), star_finial(0, r[2] - 0.1, zr, 2.7, 2.4)]
    ch = (-11.4, 7.6, 2.7)                                                      # chimney: x, y, half width
    zc = ZW + 27.0
    cr = (ch[0] - ch[2], ch[0] + ch[2], ch[1] - ch[2], ch[1] + ch[2])
    top += [D(box(*cr, ZW + 8.0, zc), [put(courses(2 * ch[2], ZW + 10.0, zc - 1.0, rng, size=(2.6, 4.0)), f, cr) for f in ("front", "right", "back", "left")]),
            frustum(inset(cr, 0.2), zc - 1.0, inset(cr, -0.9), zc), box(*inset(cr, -0.9), zc - 0.01, zc + 1.2), curl(ch[0] - 0.6, ch[1], zc + 0.8, 7.0, 180, 1.2)]
    rf = U([rf] + top)
    under = gable_hollow(r, ZW, H)
    rf = D(rf, [under ^ box(ch[0] - 4, ch[0] + 4, ch[1] - 4, ch[1] + 4, 0, 200)])
    rf = fade_gable(rf, r, ZW, H, rng, 9, 1.7, 1.3, (14.0, 4.0), 9.0, jt)
    rf = U([rf, drift([(3.8, 14.6, ZW + 23.0), (6.6, 18.4, ZW + 28.0), (5.4, 20.0, ZW + 33.0)], rng, 3, 3.4, 2.0, 0.9, 5.0, 180)])
    return {"cottage": base, "roof": rf ^ box(-L, L, -L, L, 0, 200)}


mist_cottage.open_view = (("roof",),)


# ------------------------------------------------------------------ Veil-Weaver's House
def _oct(x, y, a, z0, z1, a2=None):
    return Manifold.cylinder(z1 - z0, a / C8, (a2 or a) / C8, 8).rotate((0, 0, 22.5)).translate((x, y, z0))


def loom(x, y, z, w=15.0, h=25.0):
    """Upright loom behind a basin of mist: the warp rises out of the mist, the upper half is woven."""
    p = fdm_pick(1.1, 1.3)
    out = [box(x + s * w / 2 - p, x + s * w / 2 + p, y - p, y + p, z - 0.3, z + h) for s in (-1, 1)]
    out += [hull([(x + s * w / 2 + a, y + b, z + q) for a in (-p, p) for b, q in ((-3.0, -0.3), (3.0, -0.3), (-3.0, 1.0), (3.0, 1.0), (-p, 3.4), (p, 3.4))]) for s in (-1, 1)]
    out += [cyl_x(y, z + h - 2.0, 1.5, x - w / 2 - 1.6, x + w / 2 + 1.6, 24)] + [ball(x + s * (w / 2 + 1.8), y, z + h - 2.0, 1.7, seg=18) for s in (-1, 1)]
    out += [star_finial(x + s * w / 2, y, z + h - 0.2, 1.7, 0.6) for s in (-1, 1)]
    cw, zm, zt = w - 2 * p - 2.4, z + h * 0.48, z + h - 2.0
    yb, zb = y - 7.0, z + 3.4                                                   # threads gather towards the basin
    n = fdm_pick(7, 5)
    rr = fdm_pick(0.48, 0.62)
    cloth = box(x - cw / 2 - 0.3, x + cw / 2 + 0.3, y - fdm_pick(0.6, 0.7), y + fdm_pick(0.6, 0.7), zm, zt)
    out += [cloth, upright(star(cw * 0.3), -fdm_pick(1.05, 1.2), 0).translate((x, y, (zm + zt) / 2)), cyl_x(y, zm, fdm_pick(0.85, 1.0), x - w / 2, x + w / 2, 18)]
    for k in range(n):
        u = (k - (n - 1) / 2) / (n - 1)
        out.append(rod((x + u * 4.6, yb, zb - 1.0), (x + u * cw * 0.94, y, zm + 0.3), rr, 12))
    out += [box(x - cw / 2, x + cw / 2, y - 1.05, y + 1.05, zm + 0.9 + 2.4 * k, zm + 0.9 + 2.4 * k + 0.5) - box(x - cw * 0.34, x + cw * 0.34, y - 2, y, 0, 99) for k in range(int((zt - zm - 2) / 2.4))]
    basin = lathe([(0, -0.3), (3.2, -0.3), (2.6, 0.9), (4.4, 2.6), (4.9, 3.6), (4.9, 4.2), (4.0, 4.2), (3.7, 3.3), (0, 3.3)], x, yb, z, 40)
    out += [basin, ball(x, yb, z + 3.2, 2.9, (1.25, 1.25, 0.42), 24)] + [curl(*polar(x, yb, 2.6, a), z + 3.4, 3.2, b, fdm_pick(0.65, 0.75)) for a, b in ((-105, 180), (105, 0))]
    return U(out)


def veil_house(seed=1498):
    """Veil-Weaver's House (#1498), 2x2. Pieces: house, roof."""
    rng = np.random.default_rng(seed)
    FZ, ZW, A = 5.0, 50.0, 16.6
    cx, cy = 0.0, 6.4
    L = LIM2
    e = 2 * A * T8                                                              # side of the octagon
    ops = []
    for x, y, q, h in ((-21.0, -8.0, 4.4, 4.6), (21.4, -7.0, 4.2, 4.0), (-21.0, 19.6, 4.8, 5.0), (20.0, 20.0, 5.2, 4.4), (-22.4, 6.0, 3.0, 3.0), (17.6, -21.0, 4.4, 3.4), (-17.4, -21.6, 4.0, 3.0)):
        ops += bank(x, y, q, h, rng)
    plate = mist_plate(2, 2, seed, flat=[(-7.4, 7.4, -26, -8)], eddies=[(21.0, 1.0, 4.0, 1), (-20.8, -15.0, 4.2, -1), (-21.4, 13.0, 3.4, 1), (12.4, -17.6, 3.6, -1)], ops=ops)
    foot = [_oct(cx, cy, A + 1.6, PH - 0.4, PH + 1.6), _oct(cx, cy, A + 0.7, PH + 1.5, FZ)]
    porch = [box(-11.2, 11.2, -22.6, cy - A + 1, PH - 0.4, PH + 1.5), hull([(x, y, z) for x in (-11.2, 11.2) for y, z in ((-22.6, PH + 1.4), (-22.2, PH + 1.9), (-9, PH + 1.9), (-9, PH + 1.4))]),
             steps(-6.8, 6.8, cy - A - 3.6, cy - A + 1.6, PH + 1.8, FZ, 1), star_disc(0, -17.4, PH + 1.9, 4.6, 0.4)]
    # walls, face by face
    room = _oct(cx, cy, A - T, FZ, ZW + 1)
    m = _oct(cx, cy, A, FZ - 0.5, ZW) - room
    dress, cuts, back, inner_ = [], [], [], []
    for k in range(8):
        ang = 45.0 * k
        at = lambda q: turn(q.translate((0, -A, 0)), cx, cy, ang)
        ops_ = [doorway(0, FZ, 12.0, 30.4, crest=False)] if k == 0 else [window(0, FZ + 7.0, 6.6, 29.0)]
        cu = [at(c) for _, c in ops_]
        so = [at(s) for s, _ in ops_]
        w = e if k else e + 0.2
        dress.append(D(at(ashlar(w, FZ, ZW, rng, quoins=False)), cu + so))
        dress += so
        cuts += cu
        back += so
        if k:
            dress.append(at(mark(k, 2.0, -0.8, 0.3).translate((0, 0, ZW - 3.6))))
        inner_.append(turn(courses(e - 2.2, FZ + 0.4, ZW - 3.2, rng).translate((0, A - T, 0)), cx, cy, ang))
        # a slim shaft on every corner, with a crystal foot
        px, py = polar(cx, cy, A / C8 - 0.2, ang + 22.5)
        dress.append(lathe([(0, 0), (1.7, 0), (1.7, 1.2), (0.95, 2.2), (0.95, ZW - FZ - 2.6), (1.6, ZW - FZ - 1.6), (1.6, ZW - FZ - 0.2), (0, ZW - FZ - 0.2)], px, py, FZ, 20))
    m = D(m, [D(U(inner_), [c.translate((0, 0, -1.3)) for c in cuts])])
    m = U([D(U([m] + dress), cuts)] + back)
    m = D(m, [_oct(cx, cy, A - T, ZW - SEAT, ZW + 0.5, A - T + SEAT + 0.5)])
    gone = lambda z: 3.4 + 0.27 * (z - FZ)                                      # the face first, then the walls on both sides of it
    m = fade(m, polar(cx, cy, A, 135), (FZ, ZW), lambda z: min(gone(z), 4.8), rng, cell=(4.8, 4.8, 3.7), ang=45.0, sides=(-1, 0))
    for q in ((cx + A * T8, cy + A), (cx + A, cy + A * T8)):
        m = fade(m, q, (FZ, ZW), lambda z: gone(z) - 11.4, rng, cell=(4.8, 4.8, 3.7), rand=1.6, first=4.3)      # up to the window, no thin jamb
    fl = floor_flags(2 * A, 2 * A, FZ, rng, T + 0.4).translate((cx, cy, 0)) ^ _oct(cx, cy, A - T - 0.4, 0, ZW)
    m = U([m, foot[0], D(foot[1], [fl])])
    # inside
    fit = [loom(cx - 1.0, cy + 8.2, FZ)]
    for k, n_ in ((2, 3), (6, 2)):                                              # bolts of cloth on shelves under the side windows
        y0 = -(A - T) + 0.3
        q = [hull([(s * 5.0, y, FZ + z) for s in (-1, 1) for y, z in ((y0 - 0.6, 0 - 0.3), (y0 + 3.6, -0.3), (y0 - 0.6, 1.0), (y0 + 3.6, 1.0))])]
        q += [cyl_y(-3.2 + 3.2 * i, FZ + 2.4, 1.6, y0 - 0.5, y0 + 3.9, 22) for i in range(3)] + [cyl_y(-1.6 + 3.2 * i, FZ + 5.1, 1.55, y0 - 0.5, y0 + 3.5, 22) for i in range(n_ - 1)]
        q += [ball(-3.2 + 3.2 * i, y0 + 3.9, FZ + 2.4, 0.7, seg=12) for i in range(3)]
        fit.append(turn(U(q), cx, cy, 45.0 * k))
    fit += [stool(cx + 6.4, cy - 1.8, FZ, 5.0, 2.0), lathe([(0, -0.3), (1.9, -0.3), (2.2, 2.6), (1.8, 3.2), (0, 3.2)], cx - 8.0, cy - 6.6, FZ, 24)]
    fit += [ball(cx - 8.0 + a, cy - 6.6 + b, FZ + 3.4, 1.0, seg=14) for a, b in ((-0.8, 0.2), (0.7, 0.7), (0.3, -0.8))]
    fit.append(star_disc(cx, cy - 6.6, FZ, 4.2, 0.35, ring=False))
    m = U([m, U(fit) ^ U([_oct(cx, cy, A - T + 0.4, FZ - 0.6, ZW - 4)])])
    # porch: two slim columns, a cloth canopy that climbs to the wall at 45 degrees, veils tied back at the columns
    zc, yc = 35.5, -20.6
    X = 9.4
    por = []
    for s in (-1, 1):
        por += [lathe([(0, -0.4), (1.9, -0.4), (1.9, 0.8), (1.1, 1.8), (1.1, zc - PH - 5.2), (2.0, zc - PH - 4.0), (2.0, zc - PH - 2.4), (0, zc - PH - 2.4)], s * X, yc, PH + 1.8, 24),
                crystal(s * X, yc, zc - 1.4, 1.35, 8.6)]
    por.append(cyl_x(yc, zc, fdm_pick(0.9, 1.05), -X, X, 18))
    yw, zw = cy - A - 0.1, zc + (cy - A - yc) * 1.16
    u = np.linspace(-1, 1, 15)
    lo = [(q * X * 1.0, yc - 0.2, zc + 0.2 - 1.6 * (1 - q * q)) for q in u]
    hi = [(q * X * 0.78, yw + 0.6, zw + 0.4 - 1.0 * (1 - q * q)) for q in u]
    por.append(veil(hi, lo, 4, 0.55, sag=0.7, phase=0.6))
    por.append(cyl_x(yw, zw + 0.2, fdm_pick(1.0, 1.1), -X * 0.8, X * 0.8, 18))
    for s in (-1, 1):
        t_ = [(s * X, yc, zc), (s * X * 0.24, yc - 0.1, zc - 0.4)][::s]         # swept from the lintel to a tie on the column
        b_ = [(s * (X + 1.9), yc + 0.4, PH + 0.6), (s * X * 0.62, yc + 0.2, PH + 1.2)][::s]
        por.append(veil(t_, b_, fdm_pick(2, 1.5), 0.45, pinch=0.64, at=0.55, to=(s * X * 0.97, yc)))
        por.append(veil([(s * X, yc, zc - 0.2), (s * X * 0.80, yw + 0.4, zw - 1.0)][::s], [(s * (X + 1.0), yc + 0.4, PH + 0.6), (s * (X + 0.6), yw + 0.6, PH + 0.8)][::s], 2.5, 0.6, pinch=0.3, at=0.55))
        por.append(cyl(s * X * 0.93, yc, zc - 14.6, 2.1, 1.5, 24))
    dr = [drift([(15.8, 2.0, 19.0), (19.6, 6.4, 26.0), (20.8, 14.0, 34.0), (18.6, 18.0, 41.0)], rng, 4, 4.0, 2.2, 0.9, 5.0, 160),
          drift([(5.0, 22.4, 20.0), (8.6, 23.2, 27.0), (13.0, 21.6, 34.0), (16.4, 17.6, 39.0)], rng, 3, 3.6, 2.4, 0.85, 0),
          drift([(13.6, 17.4, 4.0), (17.4, 18.6, 10.0), (17.0, 17.4, 18.0), (18.4, 13.6, 25.0)], rng, 3, 3.8, 2.6, 0.95, 0)]
    cu = [curl(-21.6, -4.6, PH + 0.6, 7.6, 100, 1.0), curl(21.8, -10.4, PH + 0.6, 6.8, 90, 0.95), curl(-18.8, 23.0, PH + 1.6, 7.0, 0, 0.95), curl(18.0, -22.8, PH + 0.6, 5.6, 0, 0.85)]
    house = U([plate, m] + porch + por + dr + cu) ^ box(-L, L, -L, L, 0, ZW + 12)
    # roof
    H, jt = 41.0, {}
    rf = spire_roof(cx, cy, A, ZW, H, rng, n=11, over=1.6, joints=jt)
    rf = fade_spire(rf, cx, cy, A, ZW, H, rng, 11, 1.6, 1.45, 3, 6, jt)
    rf = U([rf, moon_finial(cx, cy, ZW + H + 1.5, 3.8, 2.6)])
    gx, gy = polar(cx, cy, 8.4, 135)
    rf = U([rf, drift([(gx - 0.6, gy - 0.6, ZW + 16.5), (gx + 2.2, gy + 1.6, ZW + 21.0), (gx + 2.6, gy + 2.6, ZW + 26.0)], rng, 3, 3.2, 1.9, 0.9, 5.0, 135)])
    return {"house": house, "roof": rf ^ box(-L, L, -L, L, 0, 200)}


veil_house.open_view = (("roof",),)


# ------------------------------------------------------------------ Fading Manor
def _key_ridge(r, z, g=0.0):
    """Ridge on the wall heads of r (45-degree flanks) that locates the storey above; g: clearance of its groove."""
    w, h = 0.45 + g, 0.8 + g
    c = inset(r, T / 2)
    out = []
    for a, b, ax in ((c[0], c[1], 0), (c[2], c[3], 1)):
        for q in (c[2:] if ax == 0 else c[:2]):
            e = 0.38 * (b - a)                                                  # the middle of every wall only
            p, k0, k1 = (a + e - g, b - e + g), a + e - g + h, b - e + g - h
            pts = [(p[0], q - w, z - 0.05), (p[0], q + w, z - 0.05), (p[1], q - w, z - 0.05), (p[1], q + w, z - 0.05), (k0, q, z + h), (k1, q, z + h)]
            out.append(hull([(x, y, k) if ax == 0 else (y, x, k) for x, y, k in pts]))
    return U(out)


def long_table(x, y, z, w=8.0, l=22.0, h=8.4):
    top = fdm_min(1.1, 1.3)
    out = [box(x - w / 2, x + w / 2, y - l / 2, y + l / 2, z + h - top, z + h)]
    for s in (-1, 1):
        yy = y + s * (l / 2 - 3.2)
        out.append(hull([(x + i * a, yy + j, z + q) for i in (-1, 1) for j in (-0.9, 0.9) for a, q in ((2.6, -0.3), (2.6, 0.8), (1.2, 2.0), (1.2, h - 3.6), (w / 2 - 0.4, h - top + 0.05))]))
    out.append(box(x - 0.7, x + 0.7, y - l / 2 + 3, y + l / 2 - 3, z + 2.0, z + 3.6))
    out.append(candles(x, y, z + h - 0.05, 5.0, 1.8))
    for s in (-1, 1):
        for q in (-7.6, 0.0, 7.6):
            out.append(lathe([(0, 0), (1.1, 0), (1.4, fdm_pick(0.5, 0.9)), (0, fdm_pick(0.5, 0.9))], x + s * 2.3, y + q, z + h - 0.05, 20))
    return U(out)


def chair(x, y, z, ang):
    """High-backed chair with a pointed back, facing local -y."""
    m = [box(-2.0, 2.0, -2.0, 2.0, z - 0.3, z + 4.6) - box(-1.1, 1.1, -3, 3, z - 1, z + 3.4), box(-2.2, 2.2, -2.2, 2.0, z + 4.4, z + 5.4), pointed_shape(0, z, 4.0, 13.0, 1.0, 2.2), upright(star(fdm_pick(1.2, 1.6)), 0.6, 1.4).translate((0, 0, z + 9.4))]
    return turn(U(m), x, y, ang)


def bookcase(w=10.0, h=20.0, dep=3.2, rng=None):
    """Bookcase for an inner wall, face-local, standing on z = 0, its books filling each shelf."""
    f = fdm_pick(0.8, 1.15)
    n = 4
    p = (h - 1.0) / n
    m = box(-w / 2, w / 2, -dep, 0.4, -0.3, h)
    cu, bk = [], []
    for k in range(n):
        z0, z1 = 0.6 + p * k, 0.6 + p * (k + 1) - f
        cu.append(box(-w / 2 + f, w / 2 - f, -dep - 1, -0.6, z0, z1))
        x = -w / 2 + f
        while x < w / 2 - f - 0.4:
            q, rest = rng.uniform(1.0, 1.6), w / 2 - f - x
            q = rest if rest - q < 1.0 else q
            bk.append(box(x, x + q + 0.01, -dep + rng.uniform(0.35, 1.0), 0, z0 - 0.05, z1 + 0.05 if config.FDM else z0 + (z1 - z0) * rng.uniform(0.72, 1.0)))
            x += q
    top = hull([(s * a, y, z) for s in (-1, 1) for a, y, z in ((w / 2, 0.4, h - 0.6), (w / 2, -dep, h - 0.6), (w / 2 + 0.7, 0.4, h + 0.2), (w / 2 + 0.7, -dep - 0.7, h + 0.2), (w / 2 + 0.7, 0.4, h + 1.0), (w / 2 + 0.7, -dep - 0.7, h + 1.0))])
    return U([D(m, cu), top, upright(star(2.2), -dep * 0.6, 0.4).translate((0, 0, h + 2.4))] + bk)


def turret(x, y, z0, z1, a, rng):
    """Solid eight-sided corner turret with a sunk lancet on every side."""
    m = _oct(x, y, a, z0, z1)
    w = 2 * a * T8
    h = z1 - z0
    n = max(1, int(h // 15))
    cu = [turn(pointed_shape(0, z0 + 2.6 + h * i / n, w * 0.46, h / n - 5.2, -a - 1, -a + 0.7), x, y, 45 * k) for k in range(8) for i in range(n)]
    out = [D(m, cu)]
    for i in range(n + 1):
        z = z0 + h * i / n
        if i < n:
            out += [_oct(x, y, a, z, z + 0.5, a + 0.5), _oct(x, y, a + 0.5, z + 0.49, z + 1.2)] if i else [_oct(x, y, a + 0.5, z, z + 1.2)]
    return U(out)


def fading_manor(seed=1499):
    """Fading Manor (#1499), 3x3. Pieces: manor, upper, roof."""
    rng = np.random.default_rng(seed)
    FZ, Z1, Z2, ZW = 6.0, 41.0, 44.0, 79.4                                     # hall floor, wall head, upper floor, upper wall head
    L = LIM3
    r = (-34.4, 9.6, -14.6, 33.0)
    inn = inset(r, T)
    mx = (r[0] + r[1]) / 2
    TA = 4.0
    tur = [(r[0] + 0.6, r[2] + 0.6), (r[1] - 0.6, r[2] + 0.6)]                  # corner turrets
    # ---------------- ground
    ops = []
    for x, y, q, h in ((-31.0, -29.0, 6.4, 6.0), (13.0, -27.0, 6.6, 6.4), (-35.6, -4.0, 3.6, 3.4), (-35.6, 20.0, 3.6, 3.6), (30.0, -16.0, 7.0, 6.8), (33.6, 2.0, 4.6, 4.2), (24.6, -30.4, 5.6, 4.6), (22.0, 5.0, 5.4, 4.2), (27.0, 16.0, 6.2, 5.0), (34.0, 14.0, 4.0, 3.2)):
        ops += bank(x, y, q, h, rng, n=7)
    plate = mist_plate(3, 3, seed, flat=[(mx - 13, mx + 13, -39, -14)], eddies=[(33.0, -30.6, 5.6, 1), (17.6, -17.0, 5.2, -1), (-28.6, -20.4, 4.6, 1), (34.0, -7.4, 4.2, -1), (15.6, -35.0, 3.6, 1)], ops=ops, h=0.34)
    terr = [frustum(inset(r, -2.6), PH - 0.4, inset(r, -1.8), PH + 1.6), frustum(inset(r, -1.5), PH + 1.5, inset(r, -0.8), FZ)]
    terr[1] = terr[1] - floor_flags(r[1] - r[0], r[3] - r[2], FZ, rng, size=6.0).translate((mx, (r[2] + r[3]) / 2, 0))
    # main block
    faces = {"front": [doorway(0, FZ, 14.0, 31.0, crest=False), window(-14.0, FZ + 8.0, 6.6, 22.0), window(14.0, FZ + 8.0, 6.6, 22.0)],
             "left": [window(u, FZ + 8.0, 7.0, 22.0) for u in (-14.4, 2.4, 15.6)], "back": [window(u, FZ + 8.0, 7.0, 22.0) for u in (-13.0, 0.0, 13.0)],
             "right": [doorway(-14.0, FZ, 11.0, 30.4, crest=False)]}
    sh, dress, cuts = walls(r, FZ, Z1, faces, rng)
    dress.append(string_course(r, FZ + 1.0, 0.9, 1.4) - U([box(mx - 10.6, mx + 10.6, -99, r[2] + 1, 0, FZ + 9), box(r[1] - 1, 99, r[2], 5.0, 0, FZ + 9)]))
    dress += [put(buttress(31.0, 3.2, 2.5).translate((u, 0, FZ)), f, r) for f, u in (("left", -6.0), ("left", 9.0), ("left", 22.0), ("back", -20.0), ("back", -6.5), ("back", 6.5), ("back", 20.0))]
    dress += [put(mark(k, 2.6, -0.8, 0.3).translate((u, 0, FZ + 31.7)), f, r) for k, f, u in ((0, "left", -14.4), (1, "left", 2.4), (2, "left", 15.6), (1, "back", -13.0), (0, "back", 0.0), (2, "back", 13.0))]
    m = U([D(U([sh] + dress), cuts)] + [put(s, f, r) for f, o in faces.items() for s, _ in o])
    m = U([m, _key_ridge(r, Z1)])
    # portico: three pointed arches, a balcony on top
    p = (mx - 13.2, mx + 13.2, -32.6, r[2] + 0.5)
    zt = 43.0                                                                   # the balcony lies level with the upper floor
    P0 = PH + 2.0
    por = box(*p, P0, zt) - U([box(*inset(p, 2.6), P0 - 1, 36.2), frustum(inset(p, 2.6), 36.19, inset(p, 8.1), 41.7)]) - box(p[0] + 2.6, p[1] - 2.6, -20, p[3] + 1, P0 - 1, 36.2)
    arch = [pointed_shape(0, P0 - 1, 9.6, 32.2, -9, 2.65), pointed_shape(-8.9, P0 - 1, 5.2, 27.5, -9, 2.65), pointed_shape(8.9, P0 - 1, 5.2, 27.5, -9, 2.65)]
    fr = [D(pointed_shape(u, P0, w, h, -0.8, 0.4, grow=1.1), [pointed_shape(u, P0 - 2, w, h + 2, -3, 3)]) for u, w, h in ((0, 9.6, 31.2), (-8.9, 5.2, 26.5), (8.9, 5.2, 26.5))]
    sd = [pointed_shape(0, P0 - 1, 9.4, 31.0, -9, 2.65)]
    fs = [D(pointed_shape(0, P0, 9.4, 30.0, -0.8, 0.4, grow=1.1), [pointed_shape(0, P0 - 2, 9.4, 32.0, -3, 3)])]
    blocks = [D(put(ashlar(length(f, p), P0, zt, rng), f, p), [put(c, f, p) for c in (arch if f == "front" else sd)]) for f in ("front", "left", "right")]
    por = U([D(por, [put(c, "front", p) for c in arch] + [put(c, f, p) for c in sd for f in ("left", "right")])] + blocks + [put(q, "front", p) for q in fr] + [put(q, f, p) for q in fs for f in ("left", "right")])
    bal = [string_course(p, zt - 1.2, 0.9, 1.4), D(box(*p, zt - 0.6, zt + 1.0), [floor_flags(p[1] - p[0], p[3] - p[2], zt + 1.0, rng, 1.6, 5.0).translate((mx, (p[2] + p[3]) / 2, 0))])]
    rail = box(p[0], p[1], p[2], p[3], zt + 0.9, zt + 7.0) - box(p[0] + 1.6, p[1] - 1.6, p[2] + 1.6, 99, zt, 99)
    holes = [put(pointed_shape(u, zt + 1.9, 2.4, 3.9, -2, 3), "front", p) for u in np.linspace(-10.4, 10.4, 6)] + [put(pointed_shape(u, zt + 1.9, 2.4, 3.9, -2, 3), f, p) for f in ("left", "right") for u in (-6.0, -2.0, 2.0, 6.0)]
    bal.append(D(rail, holes))
    for x in (p[0] + 0.8, p[1] - 0.8):
        bal += [box(x - 1.4, x + 1.4, p[2] - 0.6, p[2] + 2.2, zt, zt + 8.0), star_finial(x, p[2] + 0.8, zt + 7.8, 2.0, 1.0)]
    bal.append(put(U([upright(star(3.0), -1.3, 0.4), constellation([(-1, 0.1), (-0.62, -0.25), (0.62, -0.25), (1, 0.1)], ((0, 1), (2, 3)), 7.6, -0.9, 0.4, 1.1)]).translate((0, 0, zt - 3.6)), "front", p))
    por = D(U([por] + bal), [box(-99, 99, r[2] - 0.35, 99, Z1, 199)])            # clear of the upper storey
    st = [box(p[0] - 0.8, p[1] + 0.8, p[2] - 0.8, r[2], PH - 0.4, P0), steps(mx - 11.0, mx + 11.0, -37.4, p[2] + 0.4, PH, P0, 2), steps(mx - 7.4, mx + 7.4, r[2] - 4.8, r[2] + 0.4, P0, FZ, 2), star_disc(mx, -24.4, P0, 5.0, 0.4)]
    # ---------------- the lost wing: walls that sink towards the south-east, a floor in pieces
    w = (r[1] - 0.2, 35.4, -5.6, 33.0)
    far = (w[1], w[2])
    wf = {"front": [window(6.6, FZ + 7.0, 6.6, 20.0), window(-6.4, FZ + 7.0, 6.6, 20.0)], "right": [window(u, FZ + 7.0, 7.0, 20.0) for u in (-7.0, 6.0)] + [window(15.0, FZ + 7.0, 5.0, 20.0)], "back": [window(u, FZ + 7.0, 7.0, 22.0) for u in (-6.4, 6.4)]}
    ws, wd, wc = walls(w, FZ, Z1 - 2.0, wf, rng)
    wd += [string_course(w, FZ + 1.0, 0.9, 1.4)] + [put(buttress(28.0, 3.0, 2.2).translate((u, 0, FZ)), f, w) for f, u in (("back", 0.0), ("back", 11.4), ("right", 17.6 - 6.8), ("right", -0.6))]
    wing = U([D(U([ws] + wd), wc)] + [put(s, f, w) for f, o in wf.items() for s, _ in o])
    wing = D(wing, [box(-99, r[1] - 0.6, -99, 99, 0, 99), box(-99, w[0] + T + 0.02, w[2] + T, w[3] - T - 0.7, 0, 99), box(-99, w[0] + 7.0, -99, 3.0, FZ - 0.02, 99)])      # open towards the house and its side door
    wing = U([wing, frustum(inset(w, -1.2), PH - 0.4, inset(w, -0.6), FZ) - floor_flags(w[1] - w[0], w[3] - w[2], FZ, rng, size=6.0).translate(((w[0] + w[1]) / 2, (w[2] + w[3]) / 2, 0))])
    wing = fade(wing, far, (PH - 0.5, Z1 - 2.0), lambda z: 17.0 + 1.12 * max(0.0, z - FZ), rng, cell=(4.6, 4.6, 3.8), rand=3.6, sides=(-1, 1))
    # the stair along the main wall, its last treads adrift
    sx0, sx1, n = r[1] + 0.3, r[1] + 7.6, 13
    ys = lambda k: 3.6 + 1.92 * k
    zs = lambda k: FZ + 2.05 * (k + 1)
    stair = [hull([(x, y, z) for x in (sx0, sx1) for y, z in ((ys(k), zs(k)), (ys(k), zs(k) - 1.2), (ys(k + 1) + 0.3, zs(k)), (ys(k + 1) + 0.3, zs(k) - 1.2))]) for k in range(n)]
    body = [hull([(x, y, z) for x in (sx0, sx1 - 0.7) for y, z in ((ys(k) + 0.4, FZ - 0.4), (ys(k + 1) + 0.4, FZ - 0.4), (ys(k) + 0.4, zs(k) - 1.0), (ys(k + 1) + 0.4, zs(k) - 1.0))]) for k in range(n)]
    arches = ((9.4, ys(6.6)), (15.5, ys(10.5)))
    under = [pointed_shape(0, FZ - 0.2, 5.4, h, -9, 5.4).rotate((0, 0, 90)).translate((sx1 - 0.7, y, 0)) for h, y in arches]
    ring = [D(pointed_shape(0, FZ - 0.2, 5.4, h, -0.6, 0.5, grow=1.0), [pointed_shape(0, FZ - 2, 5.4, h + 1.8, -3, 3)]).rotate((0, 0, 90)).translate((sx1 - 0.7, y, 0)) for h, y in arches]
    side = turn(ashlar(n * 1.92, FZ, zs(n), rng, quoins=False), 0, 0, 90).translate((sx1 - 0.7, ys(n / 2) + 0.4, 0))
    prof = U([b.translate((0.3, 0, 0)) + b for b in body])
    stair_ = D(U([U(stair), U(body), side ^ prof.translate((0.4, 0, 0))]), under) + U(ring)
    top = (sx0 + 3.6, ys(n) + 0.4, zs(n - 1))
    dr = [drift([(top[0], top[1] - 1.0, top[2] - 1.0), (top[0] + 2.0, 30.6, top[2] + 3.6), (top[0] + 6.6, 30.4, top[2] + 7.4), (top[0] + 10.6, 27.4, top[2] + 11.0)], rng, 5, 5.0, 2.8, 1.15, 7.0, -30),
          drift([(31.0, 31.6, 24.0), (34.4, 29.6, 30.0), (35.2, 24.6, 36.0), (32.6, 20.0, 41.0)], rng, 4, 4.4, 2.4, 0.95, 5.0, 200),
          drift([(34.2, 13.0, 8.0), (35.0, 9.4, 15.0), (33.0, 4.6, 21.0), (29.0, 2.0, 26.0)], rng, 4, 4.6, 2.4, 0.95, 5.4, 180),
          drift([(17.4, -4.4, 9.0), (22.0, -5.6, 14.0), (26.4, -4.0, 19.5), (28.4, 0.6, 24.6)], rng, 4, 4.4, 2.6, 0.95, 0)]
    cu = [curl(-35.0, -24.0, PH + 1, 9.0, 90, 1.1), curl(16.4, -30.6, PH + 0.8, 8.4, 90, 1.05), curl(33.6, -19.0, PH + 1.6, 9.6, 180, 1.15), curl(24.0, -10.6, PH, 7.0, 0, 0.95), curl(35.0, 6.4, PH + 0.6, 7.0, 90, 0.95), curl(26.0, 12.4, FZ + 0.4, 7.6, 60, 1.0), curl(-27.0, -34.4, PH + 0.6, 6.4, 180, 0.9)]
    # ---------------- hall
    ix0, ix1, iy0, iy1 = inn
    sc = (ix0 + 8.1, iy1 - 8.1, 6.4)                                           # winding stair
    fit = [long_table(mx + 1.6, 9.6, FZ), put_in(pale_hearth(14.0, 18.0, 4.2).translate((1.0, 0, FZ)), "left", inn), put_in(bookcase(11.0, 20.0, 3.2, rng).translate((8.0, 0, FZ)), "right", inn)]
    fit += [chair(mx + 1.6 + s * 6.4, 9.6 + q, FZ, -s * 90) for s in (-1, 1) for q in (-6.4, 6.4)] + [chair(mx + 1.6, 9.6 + 14.2, FZ, 0)]
    fit += [spiral_stair(sc[0], sc[1], FZ, Z1 - 0.2, sc[2], 90, 24.0), star_disc(mx + 1.0, -6.0, FZ, 5.4, 0.35), chest(ix1 - 4.6, iy1 - 3.0, FZ, 0, 7.0, 4.2, 3.6), globe(ix0 + 4.0, iy0 + 9.6, FZ, 2.3)]
    fit += [door_leaf(6.8, 28.0).rotate((0, 0, 90)).translate((mx + s * 7.8 + 0.8, iy0 - 0.3, FZ)) for s in (-1, 1)]
    fit += [put_in(lantern(u, 0, FZ + 24.0, 4.0), f, inn) for f, u in (("back", 7.0), ("right", -5.4))]
    fit = U(fit) ^ box(ix0 - 0.4, ix1 + 0.4, iy0 - 0.4, iy1 + 0.4, FZ - 0.4, Z1 - 0.15)
    tg = [turret(x, y, PH, Z1, TA, rng) for x, y in tur]
    gm = U([m, wing, por, fit] + terr + st + tg)
    gm = D(gm, [box(-99, 99, -99, 99, Z1, 199) ^ U([_oct(x, y, TA + 1.0, Z1 - 1, 199) for x, y in tur])])
    ground = U([plate, gm, stair_] + dr + cu) ^ box(-L, L, -L, L, 0, 120)

    # ---------------- upper storey
    uf = {"front": [doorway(0, Z2, 9.0, 30.4, crest=False), window(-13.4, Z2 + 10.2, 6.6, 17.5), window(13.4, Z2 + 10.2, 6.6, 17.5)],
          "left": [window(u, Z2 + 5.0, 6.6, 22.5) for u in (-14.0, 0.0, 14.0)], "right": [window(u, Z2 + 5.0, 6.6, 22.5) for u in (-13.0, 0.0)], "back": [window(u, Z2 + 5.0, 6.6, 22.5) for u in (12.6, 0.0)]}
    us, ud, uc = walls(r, Z2, ZW, uf, rng)
    ud += [put(buttress(30.0, 2.8, 1.9, gem=False).translate((u, 0, Z2)), f, r) for f, u in (("left", -7.0), ("left", 7.0), ("left", 21.0), ("right", -6.5), ("back", 19.4), ("back", 6.3))]
    ud += [put(constellation([(-1.1, -0.2), (-0.5, 0.25), (0, -0.1), (0.55, 0.3), (1.1, 0.0)], ((0, 1), (1, 2), (2, 3), (3, 4)), 4.0, -0.8, 0.3, 0.85).translate((u, 0, ZW - 3.2)), f, r) for f, u in (("left", -14.0), ("left", 0.0), ("left", 14.0), ("right", -13.0), ("back", 12.6), ("back", 0.0))]
    up = U([D(U([us] + ud), uc)] + [put(s, f, r) for f, o in uf.items() for s, _ in o])
    slab = frustum(r, Z1, inset(r, -1.0), Z1 + 1.0) + box(*inset(r, -1.0), Z1 + 0.99, Z2 - 0.9) + frustum(inset(r, -1.0), Z2 - 0.91, inset(r, -0.1), Z2)
    fl = floor_flags(r[1] - r[0], r[3] - r[2], Z2, rng, size=6.0).translate((mx, (r[2] + r[3]) / 2, 0))
    slab = D(slab, [fl, cyl(sc[0], sc[1], Z1 - 1, sc[2] + 0.7, 9, config.seg(64)), _key_ridge(r, Z1, 0.3)])
    up = D(U([up, slab]), [seat_cut(inn, ZW), box(p[0] - 1.3, p[1] + 1.3, -60, r[2] - 0.05, Z1 - 1, zt + 1.15)] + [box(x - 0.4, x + 2.0, -60, r[2] - 0.05, Z1 - 1, zt + 7.4) for x in (p[0], p[1] - 1.6)])
    rs = [cyl(sc[0], sc[1], Z2 - 0.4, sc[2] + fdm_pick(2.0, 2.3), 7.4, config.seg(64)) - cyl(sc[0], sc[1], Z1, sc[2] + 0.7, 30, config.seg(64)) - turn(hull([(a, b, z) for a, b in ((0, 0), (-21, -30), (21, -30)) for z in (Z1, 99)]), sc[0], sc[1], 70)]      # rail round the stair head
    rs = [D(rs[0], [turn(pointed_shape(0, Z2 + 1.0, fdm_pick(2.6, 2.0), 4.6, -20, 0), sc[0], sc[1], 122.5 + 31.9 * k) for k in range(9)])]
    ufit = rs + [bed(ix1 - 9.2, 12.0, Z2, 10.0, 18.0, -90), put_in(pale_hearth(11.0, 14.0, 3.4).translate((1.0, 0, Z2)), "left", inn), round_table(mx - 4.0, 2.0, Z2, 4.2, 8.0), candles(mx - 4.0, 2.0, Z2 + 7.9, 4.6, 1.5), stool(mx + 2.6, 1.0, Z2, 5.0, 2.0), stool(mx - 10.0, 3.4, Z2, 5.0, 2.0), chest(ix1 - 10.4, 24.6, Z2, 0, 7.0, 4.2, 3.6), star_disc(mx, -6.4, Z2, 4.6, 0.35)]
    up = U([up, U(ufit) ^ box(ix0 - 0.4, ix1 + 0.4, iy0 - 0.4, iy1 + 0.4, Z1 + 0.6, ZW - 3.4)])
    corner = (r[1], r[3])
    up = fade(up, corner, (Z1, ZW), lambda z: 9.0 + 0.30 * (z - Z1), rng, cell=(4.9, 4.9, 3.8), rand=2.4)
    ZT = ZW + 9.0
    for x, y in tur:                                                            # turret tops with small spires
        up = up + U([turret(x, y, Z1, ZT, TA, rng), _oct(x, y, TA, ZT - 0.9, ZT, TA + 0.9)])
        pr = [(TA + 0.9, ZT), (TA + 0.9, ZT + 0.8), (TA * 0.62, ZT + 5.2), (TA * 0.34, ZT + 10.4), (TA * 0.17, ZT + 15.6)]
        up = up + U([_oct(x, y, a, za - 0.01, zb, b) for (a, za), (b, zb) in zip(pr[:-1], pr[1:])] + [star_finial(x, y, ZT + 15.4, 2.0, 1.2)]
                    + [crystal(*polar(x, y, (TA + 0.4) / C8 - 0.5, 45 * k + 22.5), ZT + 0.7, 0.75, 3.8) for k in range(8)])
    up = up + U([drift([(8.6, 20.6, Z1 + 11.0), (13.0, 24.0, Z1 + 16.0), (14.6, 29.0, Z1 + 21.0), (11.0, 32.6, Z1 + 26.0)], rng, 4, 4.4, 2.6, 0.95, 5.0, 180), drift([(-2.6, 32.0, Z1 + 12.0), (1.6, 33.8, Z1 + 17.0), (6.0, 32.0, Z1 + 21.6)], rng, 3, 4.0, 2.6, 0.95, 4.6, 0)])
    # ---------------- roof
    H, jt = 33.0, {}
    rf = gable_roof(r, ZW, H, rng, n=11, over=1.7, bow=1.22, plain=(4, 8.0), joints=jt)
    zr = ZW + H + 2.3
    hw = gable_hollow(r, ZW, H, bow=1.22)
    add = [crystal_row((mx, r[2] + 2.6), (mx, r[3] - 11.0), zr, rng, 9, (3.4, 9.0), (0.9, 1.45), 0.4), star_finial(mx, r[2] + 0.0, zr, 3.2, 3.0)]
    luc = []
    for s in (-1, 1):                                                           # star lucarnes
        for yy in ((-1.0, 13.6) if s > 0 else (1.6, 19.4)):
            q = [box(-3.7, 3.7, 0, 16.0, ZW + 4.0, ZW + 10.4)]
            for i in range(3):                                                  # three rows of slate
                za, zb, a = 9.6 + 2.1 * i, 17.4, 4.7 - 1.25 * i
                q.append(hull([(j * u, y, ZW + z) for j in (-1, 1) for y in (0.35 * i - 0.7, 16.0) for u, z in ((a - 0.9, za - 0.9), (a, za), (a, za + fdm_pick(0.6, 0.9)), (0.4, zb - 0.55 * (2 - i)))]))
            sol, c = rose(0, ZW + 9.0, 2.3, n=4)
            q = U([D(U(q), [c, box(-2.1, 2.1, T, 30, ZW + 4, ZW + 9.0), hull([(a, y, ZW + z) for y in (T, 30) for a, z in ((-2.1, 8.99), (2.1, 8.99), (0, 12.2))])]), sol, star_finial(0, 0.7, ZW + 17.0, 1.6, 0.6)])
            luc.append(turn(q.translate((0, -(r[1] - r[0]) / 2 + 0.4, 0)), mx, yy, 90 * s))
    ch = [box(-29.0, -22.4, 7.0, 13.6, ZW + 6.0, ZW + 31.0), frustum((-28.8, -22.6, 7.2, 13.4), ZW + 29.6, (-30.0, -21.4, 6.0, 14.6), ZW + 31.0), box(-30.0, -21.4, 6.0, 14.6, ZW + 30.99, ZW + 32.4), curl(-24.6, 10.4, ZW + 32.0, 9.0, 180, 1.35), curl(-26.6, 9.2, ZW + 32.0, 5.6, 100, 1.1)]
    ch[0] = D(ch[0], [put(courses(6.6, ZW + 8, ZW + 29, rng), f, (-29.0, -22.4, 7.0, 13.6)) for f in ("front", "back", "left", "right")])
    rf = U([rf] + add + [D(U(luc + ch), [hw])])
    rf = D(rf, [_oct(x, y, TA + 1.75, ZW - 9, 199) for x, y in tur] + [box(*sorted((mx + s * 15.7, mx + s * 60)), -60, tur[0][1] + TA + 1.75, ZW - 9, 199) for s in (-1, 1)])
    rf = fade_gable(rf, r, ZW, H, rng, 11, 1.7, 1.22, (15.0, 4.6), 11.8, jt)
    rf = U([rf, drift([(mx + 6.2, 22.4, ZW + 22.8), (mx + 9.6, 25.6, ZW + 28.4), (mx + 8.2, 28.0, ZW + 34.0)], rng, 3, 4.0, 2.4, 1.0, 6.0, 180)])
    lim = box(-L, L, -L, L, 0, 220)
    return {"manor": ground, "upper": up ^ lim, "roof": rf ^ lim}


fading_manor.open_view = (("roof",), ("upper", "roof"))


ETH_HOMES = {
    "eth_mist_cottage": ("Mist Cottage", (2, 2), mist_cottage),
    "eth_veil_house": ("Veil-Weaver's House", (2, 2), veil_house),
    "eth_fading_manor": ("Fading Manor", (3, 3), fading_manor),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/eth_homes.py",
#  "items": [
#   {"id": "village:eth_fading_manor", "name": "Fading Manor", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/eth_fading_manor.jpg", "function": "fading_manor",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}},
#   {"id": "village:eth_mist_cottage", "name": "Mist Cottage", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/eth_mist_cottage.jpg", "function": "mist_cottage",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}},
#   {"id": "village:eth_veil_house", "name": "Veil-Weaver's House", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/eth_veil_house.jpg", "function": "veil_house",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}}
#  ]}
# ///

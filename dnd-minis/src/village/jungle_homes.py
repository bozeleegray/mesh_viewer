"""Jungle Temple City (#120), batch 3: Thatched Pole House (#127), Clan Longhouse (#128), Canopy Shelter (#129).

The pole-and-thatch register of the set, built on the kit's palm_thatch, pole_daub_wall and rring helpers and on the
stilt kit (piles with locating pins, plank platforms with sockets). Roofs locate on a wall-top kerb and keep
narrowing at 45 degrees above it, so they print upright without supports. Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.forest_small import _bark_trunk, _chain, _roots
from village.jungle_kit import (Surface, bloom, bowl, broadleaf, fern, flags, hull, jar, jungle_plate, leaf, litter, metate, palm_thatch,
                                pole_daub_wall, root, rpath, rring, serpent_head, three_stone_hearth, vine)
from village.stilts import _pin, plank_platform, round_pile, lashing
from village.ud_kit import PH, ball, lathe, polar
from village.vkit import CLEAR, D, U, box, cyl, cyl_x, cyl_y, rod
from village.vkit_fit import make_room


def _slab(cx, cy, ax, ay, d, z0, z1):
    return hull(rring(cx, cy, ax, ay, d, z0) + rring(cx, cy, ax, ay, d, z1))


def _door_cut(x, y, w, h, y0, y1):
    """Door through a front wall (wall between y0 and y1): upright jambs and a 45-degree peaked head, apex at h."""
    a = w / 2
    zj = h - a
    return hull([(x + s * q, yy, z) for s in (-1, 1) for yy in (y0, y1) for q, z in ((a, -1.0), (a, zj), (0.01, h))])


def _door_frame(x, y_face, w, h, z0, p=0.9):
    """Pole door frame on a wall face at y_face (outward -Y): two jamb poles and a lintel pole over the peak's foot,
    lashed at the joints."""
    r = fdm_pick(0.85, 0.95)
    a = w / 2 + r
    zl = z0 + h - w / 2
    yf = y_face - p + r
    m = [cyl(x + s * a, yf, z0 - 0.2, r, h - w / 2 + 1.8, 14) for s in (-1, 1)]
    m.append(cyl_x(yf, zl + 0.2, r, x - a - 1.6, x + a + 1.6, 14))
    m += [lashing(x + s * a, yf, zl - 1.6, r, 1) for s in (-1, 1)]
    return U(m)


def hammock(p, q, sag, w=6.0):
    """Woven hammock slung between wall points p and q (3D), sagging `sag` mm at the middle: a cupped bed on cords."""
    p, q = np.asarray(p, float), np.asarray(q, float)
    t = np.linspace(0.18, 0.82, 9)
    d = q - p
    side = np.cross(d, (0, 0, 1.0))
    side = side / np.linalg.norm(side) * w / 2
    th = fdm_pick(1.2, 1.6)
    pts = [p + d * s - np.array([0, 0, 4 * sag * s * (1 - s)]) for s in t]
    bed = []
    for a, b in zip(pts[:-1], pts[1:]):
        bed.append(hull([tuple(c + side * e + np.array([0, 0, z])) for c in (a, b) for e in (-1, 1) for z in (0.0, th)]))
    rc = config.r_haft(0.5)
    cords = [rod(tuple(p), tuple(pts[0] + side * e + np.array([0, 0, th / 2])), rc) for e in (-0.8, 0.0, 0.8)]
    cords += [rod(tuple(q), tuple(pts[-1] + side * e + np.array([0, 0, th / 2])), rc) for e in (-0.8, 0.0, 0.8)]
    knots = [ball(*p, 0.9, seg=10), ball(*q, 0.9, seg=10)]
    return U(bed + cords + knots)


def notched_log(p0, p1, r=1.7, step=2.6):
    """Notched-log ladder from foot p0 to top p1: a log with a step notch cut into its front every `step` mm."""
    p0, p1 = np.asarray(p0, float), np.asarray(p1, float)
    L = float(np.linalg.norm(p1 - p0))
    log = cyl(0, 0, 0, r * 1.06, L, 18, r2=r * 0.95)
    cuts = [hull([(x, y, z) for x in (-r - 1, r + 1) for y, z in ((-r - 1, zk - 1.1), (-r - 1, zk), (-r * 0.35, zk), (-r * 0.35, zk - 0.2))])
            for zk in np.arange(step, L - 1.0, step)]
    m = D(log, cuts)
    d = (p1 - p0) / L
    tilt = math.degrees(math.acos(d[2]))
    az = math.degrees(math.atan2(d[0], -d[1]))                       # front of the log faces away from the lean
    return m.rotate((tilt, 0, 0)).rotate((0, 0, az)).translate(tuple(p0))


# ------------------------------------------------------------------ Thatched Pole House
def pole_house(seed=127):
    """Thatched Pole House (#127), 2x2. Pieces: base (plate, platform, walls, hearth, hammocks), roof."""
    rng = np.random.default_rng(seed)
    cx, cy, ax = 0.0, 1.5, 5.0
    ri, ro = 11.0, 14.0
    PZ = PH + 3.0                                                     # platform top = house floor
    ZW = PZ + 32.0
    plate = jungle_plate(2, 2, seed, flat=[(-23.4, 23.4, -17.5, 21.0)])
    # low stone platform: rounded like the house, rubble courses, a step at the door
    pr = 3.4
    plat = _slab(cx, cy, ax, 0, ro + pr, PH - 0.3, PZ)
    pc = [flags(-24, 24, -20, 22, PZ, rng, fdm_pick(6.5, 8.0)) - _slab(cx, cy, ax, 0, ro - 0.5, 0, 50)]
    for x, y, nx, ny in rpath(cx, cy, ax, 0, ro + pr, 4.2):
        g = fdm_pick(0.4, 0.55)
        pc.append(hull([(x + nx * e - ny * w, y + ny * e + nx * w, z) for e in (-0.4, 1) for w in (-g / 2, g / 2) for z in (PH - 0.5, PZ - 0.8)]))
    step = box(-6.5, 6.5, cy - ro - pr - 2.6, cy - ro - pr + 0.5, PH - 0.3, PH + 1.6)
    base = U([plate, D(plat, pc), step])
    # walls, door, kerb
    yf = cy - ro
    dw, dh = 11.0, 30.0
    wall = pole_daub_wall(cx, cy, ax, 0, ri, ro, PZ - 0.2, ZW, rng, keep=lambda x, y: not (y < cy and abs(x) < dw / 2 + 1.6))
    wall = D(wall, [_door_cut(0, yf, dw, dh, yf - 2, yf + 4).translate((0, 0, PZ))])
    roof, kerb, info = palm_thatch(cx, cy, ax, 0, ri, ZW, 30.0, rng, oe=4.0, fronds=fdm_pick(2.4, 3.0))
    base = U([base, wall, kerb, _door_frame(0, yf, dw, dh, PZ)])
    # inside: three-stone hearth, two hammocks, a mat, a jar and a bench
    zi = PZ
    ins = [three_stone_hearth(-7.5, cy - 2.0, zi, 3.0, rng)]
    a1, a2 = polar(cx - ax, cy, ri, 300), (2.0, cy + ri)              # wall points (polar: angle from -Y, clockwise)
    ins.append(hammock((a1[0], a1[1], zi + 13.0), (a2[0], a2[1] - 0.2, zi + 13.0), 8.5))
    b1, b2 = polar(cx + ax, cy, ri, 40), polar(cx + ax, cy, ri, 135)
    ins.append(hammock((b1[0], b1[1], zi + 12.0), (b2[0], b2[1], zi + 12.0), 7.5, 5.4))
    ins += [box(-4.0, 4.0, cy - 9.0, cy - 4.4, zi - 0.2, zi + 0.6), jar(-12.6, cy + 5.6, zi, 2.0, 5.0), jar(9.0, cy - 7.4, zi, 1.9, 4.4),
            box(10.0, 15.0, cy - 4.0, cy + 2.0, zi - 0.2, zi + 3.6), bowl(11.4, cy - 1.0, zi + 3.5, 1.5, 1.3), bowl(-4.0, cy - 2.4, zi, 1.6, 1.4)]
    if not config.FDM:                                                # woven mat
        ins = [D(U(ins), [box(-4.0 + 1.6 * k - 0.15, -4.0 + 1.6 * k + 0.15, cy - 9.5, cy - 4.0, zi + 0.3, zi + 1) for k in range(1, 5)])]
    # outside: water jars by the door, grinding stone, basket
    out = [jar(-9.6, yf - 4.6, PZ, 2.3, 6.0), jar(-13.0, yf - 2.8, PZ, 2.0, 5.0), bowl(-9.6, yf - 4.6, PZ + 6.0, 1.4, 1.2, "dough"),
           metate(10.2, yf - 3.6, PZ, -12.0), bowl(14.0, yf - 1.2, PZ, 1.8, 1.6)]
    base = U([base] + ins + out)
    sb = Surface(base)
    gr = [vine(sb, [(-18, PH + 0.6), (-15, PH + 2.4)], rng, 0), root(sb, [(17, PH + 0.4), (15, PH + 2.6)], 0, 1.3, 0.8),
          vine(sb, [(12, PH + 0.6), (16, PH + 2.6)], rng, 180), vine(sb, [(-6, PH + 0.6), (-9, PH + 2.6)], rng, 180),
          broadleaf(-21.6, -20.4, PH + 0.2, 3.6, rng, 5), broadleaf(21.4, -20.2, PH + 0.2, 3.4, rng, 5), broadleaf(21.8, 22.0, PH + 0.2, 3.0, rng, 5), fern(-21.8, 22.0, PH + 0.2, 3.0, rng),
          litter(sb, [(-24, -14, -24, -19), (14, 24, -24, -19), (-24, 24, 21.5, 24)], 14, rng)]
    base = U([base] + gr) ^ box(-25.3, 25.3, -25.3, 25.3, 0, 200)
    # roof: ridge roll with tied bundles at the ends
    zr = info["zr"]
    rr = [Manifold.batch_hull([ball(cx - ax - 0.6, cy, zr - 0.2, 1.5, seg=14), ball(cx + ax + 0.6, cy, zr - 0.2, 1.5, seg=14)])]
    rr += [ball(cx + s * (ax + 1.2), cy, zr + 0.2, 1.6, (1.0, 1.0, 1.2), 14) for s in (-1, 1)]
    rr += [cyl_x(cy, zr - 0.2, 1.75, cx + s * (ax - 1.6) - 0.6, cx + s * (ax - 1.6) + 0.6, 16) for s in (-1, 1)]
    roof = U([roof] + rr)
    return {"base": base, "roof": roof ^ box(-25.3, 25.3, -25.3, 25.3, ZW, 200)}


pole_house.open_view = (("roof",),)


# ------------------------------------------------------------------ Clan Longhouse
@make_room(("base", "house"))
def longhouse(seed=128):
    """Clan Longhouse (#128), 3x2. Pieces: base (plate, piles, ladders), house (plank platform, walls, four family
    bays with hearths, front gallery), roof (with carved, upswept ridge ends)."""
    rng = np.random.default_rng(seed)
    ZP = PH + 12.0                                                    # platform underside
    pc = (0.0, 1.0)
    xs, ys = (-27.0, -13.5, 0.0, 13.5, 27.0), (-15.0, 1.0, 17.0)
    rp = 1.8
    plate = jungle_plate(3, 2, seed, flat=[(x - 3, x + 3, y - 3, y + 3) for x in xs for y in ys])
    piles = [round_pile(x, y, PH - 0.6, ZP, rp, rng) for x in xs for y in ys]
    piles += [lashing(x, y, PH + 3.0, rp * 1.06) for x in xs for y in ys]
    piles += [rod((x0, ys[0], PH + 2.6), (x1, ys[0], ZP - 1.6), config.r_haft(0.65)) for x0, x1 in ((-27.0, -13.5), (27.0, 13.5))]
    ld = [notched_log((q * 21.0, -23.2, PH - 0.6), (q * 21.0, -19.6, ZP + 4.2)) for q in (-1, 1)]
    ground = [jar(-8.0, -21.6, PH, 2.0, 5.2), jar(-5.0, -22.4, PH, 1.8, 4.2), bowl(6.0, -21.8, PH, 1.8, 1.6), metate(-20.0, 8.0, PH, 20.0),
              U([cyl_x(y, PH + 0.7 + 1.6 * k, 0.9, 8.0, 18.0, 12) for k, y in ((0, 8.0), (0, 9.8), (0, 11.6), (1, 8.9), (1, 10.7))])]
    base = U([plate] + piles + ld + ground)
    sb = Surface(base)
    gr = [broadleaf(-34.0, -21.8, PH + 0.2, 3.4, rng, 5), fern(34.0, -21.8, PH + 0.2, 3.4, rng), broadleaf(34.0, 22.0, PH + 0.2, 3.0, rng, 5),
          fern(-34.0, 22.0, PH + 0.2, 3.0, rng), broadleaf(-20.0, -6.0, PH + 0.2, 3.2, rng, 5), fern(20.0, 9.0, PH + 0.2, 3.2, rng),
          vine(sb, [(-28, PH + 1), (-26.6, PH + 6), (-27.4, ZP - 1)], rng, 0), vine(sb, [(13.5, PH + 1), (14.6, PH + 6), (13.2, ZP - 1)], rng, 0),
          litter(sb, [(-36, 36, -24.6, -19), (-36, -30, -18, 22)], 18, rng)]
    base = U([base] + gr) ^ box(-38.0, 38.0, -25.3, 25.3, 0, 200)
    # house: plank platform on the piles
    deck, ZT = plank_platform(68.0, 39.0, ZP, rng, joist_ys=(ys[0] - pc[1], ys[1] - pc[1], ys[2] - pc[1]), sockets=[(x, y) for x in xs for y in ys], cx=pc[0], cy=pc[1])
    hx, hy, ax = 0.0, 8.6, 18.0
    ri, ro = 8.0, 11.0
    ZW = ZT + 31.0
    yf = hy - ro
    dw, dh = 9.0, 30.0
    doors = (-6.8, 6.8)
    wall = pole_daub_wall(hx, hy, ax, 0, ri, ro, ZT - 0.2, ZW, rng, band=6.0, keep=lambda x, y: not (y < hy and min(abs(x - d) for d in doors) < dw / 2 + 1.6))
    wall = D(wall, [_door_cut(x, yf, dw, dh, yf - 2, yf + 4).translate((0, 0, ZT)) for x in doors])
    roof, kerb, info = palm_thatch(hx, hy, ax, 0, ri, ZW, 24.0, rng, fronds=fdm_pick(2.4, 3.0))
    house = [deck, wall, kerb] + [_door_frame(x, yf, dw, dh, ZT) for x in doors]
    # four family bays: pole screens, a hearth, a sleeping mat and a jar in each
    bx = (-13.5, 0.0, 13.5)
    for x in bx:
        poles = [cyl(x, y, ZT - 0.2, fdm_pick(0.75, 0.85), 12.0, 12) for y in np.arange(hy - ri + 0.6, hy + ri - 0.4, fdm_pick(1.45, 1.65))]
        house += poles + [cyl_y(x, ZT + 11.6, fdm_pick(0.7, 0.8), hy - ri - 0.2, hy + ri + 0.2, 12)]
    cs = (-20.6, -6.75, 6.75, 20.6)
    for i, x in enumerate(cs):
        house.append(three_stone_hearth(x, hy - 1.6, ZT, 2.6, rng))
        house.append(box(x - 3.6, x + 3.6, hy + 3.4, hy + 7.6, ZT - 0.2, ZT + 0.7))
        house.append(jar(x + (3.4 if i % 2 else -3.4), hy - 4.8, ZT, 1.7, 4.2))
        house.append(cyl_x(hy + 6.4, ZT + 1.6, 1.1, x - 3.0, x + 3.0, 16))                # rolled blanket on the mat
    # gallery: railing along the front edge, open at the ladder tops
    yg = pc[1] - 39.0 / 2 + 1.2
    pr_ = config.r_haft(0.7)
    for xa, xb in ((-32.6, -23.4), (-18.6, 18.6), (23.4, 32.6)):
        n = max(1, int(round((xb - xa) / 6.0)))
        for k in range(n + 1):
            house.append(cyl(xa + (xb - xa) * k / n, yg, ZT - 0.2, pr_, 9.0, 12))
        house.append(cyl_x(yg, ZT + 8.4, pr_, xa - 0.5, xb + 0.5, 12))
        house.append(cyl_x(yg, ZT + 4.4, config.r_haft(0.55), xa, xb, 12))
    house += [jar(-28.0, yg + 4.0, ZT, 2.0, 5.0), bowl(28.0, yg + 3.4, ZT, 1.8, 1.6), U([cyl_x(yg + 3.0 + 1.5 * k, ZT + 0.7, 0.9, -4.0, 4.0, 12) for k in range(3)])]
    house = U(house)
    sh = Surface(house)
    house = U([house, vine(sh, [(-30.2, ZT + 1), (-29.4, ZT + 10), (-30.6, ZT + 20), (-29.8, ZW - 2)], rng, 0),
               vine(sh, [(16.0, ZT + 1), (15.0, ZT + 12), (16.4, ZT + 22)], rng, 0), vine(sh, [(-12, ZT + 1), (-14, ZT + 12), (-11, ZT + 24)], rng, 180)])
    # roof: ridge beam with upswept ends carved as serpent heads
    zr = info["zr"]
    rb = config.r_haft(1.1)
    ridge = [cyl_x(hy, zr + 0.5, rb + 0.2, -ax - 1.0, ax + 1.0, 16)]
    for s in (-1, 1):
        a, b = (s * (ax + 0.6), hy, zr + 0.5), (s * (ax + 4.0), hy, zr + 3.9)
        ridge.append(rod(a, b, rb + 0.2))
        ridge.append(serpent_head(0, 0, 0, 0.55, 90 * s).translate((b[0] - s * 1.2, hy, b[2] - 0.6)))
    ridge += [ball(x, hy, zr + 0.6, 1.7, (0.7, 1.0, 1.0), 12) for x in np.arange(-ax + 2.0, ax - 1.0, 6.0)]
    roof = U([roof] + ridge)
    sr = Surface(roof)
    roof = U([roof, vine(sr, [(-24, ZW + 4), (-22, ZW + 9), (-24, ZW + 14)], rng, 0), vine(sr, [(20, ZW + 4), (21, ZW + 9)], rng, 180)])
    return {"base": base, "house": house ^ box(-38.0, 38.0, -25.3, 25.3, ZP, 200), "roof": roof ^ box(-38.0, 38.0, -25.3, 25.3, ZW, 200)}


longhouse.open_view = (("roof",), ("roof", "house"))


# ------------------------------------------------------------------ Canopy Shelter
def canopy_shelter(seed=129):
    """Canopy Shelter (#129), 1x1. Pieces: tree (plate, buttressed trunk, knee braces, rung ladder, lianas, orchids),
    deck (plank platform, corner posts, rails, bedding), roof (square leaf thatch)."""
    rng = np.random.default_rng(seed)
    tx, ty = 0.0, 4.0
    ZD = 26.0                                                         # deck underside
    rz = lambda z: 4.3 - 1.0 * (z - PH) / (ZD - PH)
    plate = jungle_plate(1, 1, seed, flat=[(tx, ty, 6.5)])
    trunk = _bark_trunk(tx, ty, PH - 0.5, ZD, rz, rng, n_ridge=11, z_ridge=(PH + 6.0, ZD - 1.0))
    roots = _roots(tx, ty, 3.6, (25, 95, 160, 210, 330), rng, z_top=8.0, reach=4.2)
    bp = [(-8.6, -10.0), (8.6, -10.0), (-8.6, 10.0), (8.6, 10.0)]
    braces = []
    rb = config.r_haft(0.95)
    for x, y in bp:
        d = math.hypot(x - tx, y - ty)
        ux, uy = (x - tx) / d, (y - ty) / d
        r0 = rz(ZD - d)
        a = (tx + ux * (r0 - 0.6), ty + uy * (r0 - 0.6), ZD - (d - r0 + 0.6))
        braces.append((rod(a, (x, y, ZD + 1.0), rb) ^ box(-20, 20, -20, 20, 0, ZD)))
        braces += [_pin(x, y, ZD), cyl(x, y, ZD - 1.8, 1.5, 1.8, 16)]          # pad under the deck: no knife edge at the cut end
    # rung ladder up the trunk's front, through the deck hatch
    yl = ty - 3.6
    rr = config.r_haft(0.7)
    xl = 0.7                                                          # ladder and hatch between two plank seams
    lad = [cyl(xl + s * 2.4, yl + 0.3, PH - 0.3, rr, ZD - PH - 0.2, 12) for s in (-1, 1)]
    lad += [cyl_x(yl - 0.1, z, config.r_haft(0.55), xl - 3.0, xl + 3.0, 12) for z in np.arange(PH + 3.5, ZD - 1.0, 3.6)]
    # lianas hanging from the deck to the ground, orchids on the trunk
    lia = []
    for (x0, y0), (x1, y1) in (((-11.0, -6.0), (-11.6, -9.0)), ((11.4, 2.0), (11.8, -2.0)), ((-6.0, 11.6), (-2.0, 11.8))):
        pts = [(x0 + (x1 - x0) * t + 0.8 * math.sin(7 * t), y0 + (y1 - y0) * t, PH - 0.2 + (ZD - 0.5 - PH) * t) for t in np.linspace(0, 1, 9)]
        lia.append(_chain(pts, config.r_haft(0.75), config.seg(10)))
    tree = U([plate, trunk, roots] + braces + lad + lia + [_pin(tx, ty, ZD)])
    st = Surface(tree)
    orch = []
    for a, z in ((60, PH + 9.0), (200, PH + 13.0), (300, PH + 18.5), (140, PH + 20.0)):
        px, py = polar(tx, ty, rz(z) + 0.2, a)
        n = np.array([px - tx, py - ty, 0.0]) / max(1e-6, math.hypot(px - tx, py - ty))
        c = np.array([px, py, z])
        orch += [bloom(c + n * 0.4 + np.array([0, 0, 0.0]), n + np.array([0, 0, 0.4]), 1.5), bloom(c + n * 0.3 + np.array([0, 0, 2.0]), n + np.array([0, 0, 0.6]), 1.3)]
        orch += [leaf(c - np.array([0, 0, 1.6]), n, (n[1], -n[0], -0.4), 3.2, 1.6)]
    tree = U([tree] + orch + [vine(st, [(-1.5, PH + 2), (1.5, PH + 8), (-1.0, PH + 14), (1.5, ZD - 2)], rng, 180),
                              vine(st, [(1.0, PH + 2), (-1.4, PH + 9), (1.2, PH + 16)], rng, 90), root(st, [(-1.0, PH + 1), (0.6, PH + 8), (-0.8, PH + 16)], -90, 1.2, 0.8),
                              litter(st, [(-12, 12, -12, -7)], 8, rng)] +
                  ([] if config.FDM else [broadleaf(-9.4, -9.0, PH + 0.2, 2.8, rng, 5), broadleaf(9.4, -9.4, PH + 0.2, 2.6, rng, 5)]))   # FDM: too small
    tree = tree ^ box(-12.65, 12.65, -12.65, 12.65, 0, ZD + 5)
    # deck: plank platform with sockets, a hatch, corner posts, rails at the back and sides, bedding
    deck, ZT = plank_platform(22.6, 24.6, ZD, rng, joist_ys=(-10.0, 0.0, 10.0), sockets=[(tx, ty)] + bp, plank=fdm_pick(3.0, 3.75))
    if config.FDM:                                                    # fill the deck-layer seam line on the sides: too fine for FDM
        jh = ZT - ZD - 1.8
        deck = U([deck, box(-11.3, 11.3, -12.3, 12.3, ZD + jh - 0.35, ZD + jh + 0.35)])
    deck = D(deck, [box(xl - 3.0, xl + 3.0, yl - 2.6, yl + 1.2, ZD - 1, ZT + 1)])
    zw = ZT + 30.0
    pp = 9.0 + (-1.0 + 1.4 + CLEAR + 0.1) / math.sqrt(2)                # post tops sit at the edge of the roof's 45-degree hollow
    rpo = config.r_haft(0.95)
    po = [cyl(sx * pp, sy * pp, ZT - 0.2, rpo, zw - ZT + 0.2, 14) for sx in (-1, 1) for sy in (-1, 1)]
    po += [lashing(sx * pp, sy * pp, ZT + 6.4, rpo, 1) for sx in (-1, 1) for sy in (-1, 1)]
    rl = config.r_haft(0.7)
    po += [cyl_x(pp, ZT + 7.0, rl, -pp, pp, 12), cyl_y(-pp, ZT + 7.0, rl, -pp, pp, 12), cyl_y(pp, ZT + 7.0, rl, -pp, pp, 12)]
    bed = [box(-7.0, 6.0, 2.0, 10.0, ZT - 0.2, ZT + 0.7), cyl_x(8.8, ZT + 1.9, 1.3, -6.0, 5.0, 16), lathe([(0, -0.2), (1.6, -0.2), (2.0, 1.6), (1.3, 3.0), (0.6, 3.4), (0.7, 4.0), (0, 4.0)], 8.6, -7.6, ZT, 18)]
    deck = U([deck] + po + bed)
    # roof: square leaf thatch resting on the four post tops, which stand at the rim of its 45-degree hollow and centre it
    roof, _, info = palm_thatch(0.0, 0.0, 9.0, 9.0, -1.0, zw, 15.0, rng, wall=4.6, oe=0.0, course=2.8, fronds=fdm_pick(2.2, 3.0))
    roof = U([roof, ball(0, 0, info["zr"] - 0.6, 1.8, (1, 1, 1.3), 14)])
    return {"tree": tree, "deck": deck ^ box(-12.65, 12.65, -12.65, 12.65, ZD, 200), "roof": roof ^ box(-12.65, 12.65, -12.65, 12.65, zw, 200)}


canopy_shelter.open_view = (("roof",), ("roof", "deck"))


JUNGLE_HOMES = {
    "jungle_thatch_house": ("Thatched Pole House", (2, 2), pole_house),
    "jungle_long_house": ("Clan Longhouse", (3, 2), longhouse),
    "jungle_tree_shelter": ("Canopy Shelter", (1, 1), canopy_shelter),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jungle_homes.py",
#  "items": [
#   {"id": "village:jungle_long_house", "name": "Clan Longhouse", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/jungle_long_house.jpg", "function": "longhouse",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_thatch_house", "name": "Thatched Pole House", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/jungle_thatch_house.jpg", "function": "pole_house",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_tree_shelter", "name": "Canopy Shelter", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/jungle_tree_shelter.jpg", "function": "canopy_shelter",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}}
#  ]}
# ///

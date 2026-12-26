"""Jungle Temple City (#120), batch 6: Jaguar Gate (#136), Jungle Watch Platform (#137), Spirit-Healer's Hut (#138).

Units mm, Z up, front = -Y."""
import math

import numpy as np

from detailkit import config
from detailkit.config import fdm_pick
from manifold3d import Manifold

from village.jungle_homes import _door_cut, _door_frame, _slab
from village.jungle_kit import (CLEAR, Surface, bowl, brazier, broadleaf, corbel, corbel_frame, course_joints, fern, flags, hull, inset, jaguar_mask, jar,
                                jungle_plate, leaf, litter, on_side, palm_thatch, pole_daub_wall, root, rpath, serpent_band, side_len, step_fret, stone_head,
                                sun_disk, tier, vine)
from village.vkit_join import dogbone_clip, dogbone_socket
from village.stilts import cross_brace, lashing, plank_platform
from village.ud_kit import PH, ball, lathe, polar
from village.vkit import D, U, box, cyl, cyl_x, cyl_y, rod


def signal_drum(x, y, z, r=3.0, h=7.6):
    """Standing log drum: waisted body, a hide head pegged round its rim with zigzag lacing, two beaters on the deck."""
    m = [lathe([(0, -0.2), (r * 0.9, -0.2), (r * 0.78, h * 0.3), (r * 0.82, h * 0.7), (r, h - 0.6), (r, h), (0, h)], x, y, z, 32)]
    t = fdm_pick(0.3, 0.6)
    m.append(lathe([(0, h - t), (r + 0.35, h - t), (r + 0.35, h + t), (0, h + t)], x, y, z, 32))     # hide lapped over the rim
    rp = fdm_pick(0.5, 0.6)
    n = 10
    for k in range(n):
        a0, a1 = 360 * k / n, 360 * (k + 0.5) / n
        p = (*polar(x, y, r + 0.05, a0), z + h - 0.4)
        q = (*polar(x, y, r * 0.84, a1), z + h * 0.42)
        m += [rod(p, q, rp, 8), ball(*q, rp * 1.5, seg=10)]
        p2 = (*polar(x, y, r + 0.05, 360 * (k + 1) / n), z + h - 0.4)
        m.append(rod(q, p2, rp, 8))
    rs = config.r_haft(0.55)
    for (ax, ay), (bx, by) in (((x + r + 0.8, y - 2.4), (x + r + 1.2, y + 3.6)), ((x - 1.6, y - r - 1.2), (x + 3.6, y - r - 0.6))):
        m += [rod((ax, ay, z + rs), (bx, by, z + rs), rs, 10), ball(bx, by, z + rs + 0.15, rs * 2.0, seg=12)]
    return U(m)


def watch_platform(seed=137):
    """Jungle Watch Platform (#137), 1x1. Pieces: tower (plate, four poles with X braces and vine lashings, plank deck,
    railing, ladder, signal drum), roof (square palm thatch resting on the pole tops)."""
    rng = np.random.default_rng(seed)
    H = 12.65
    ZD = 24.0                                                         # deck underside
    plate = jungle_plate(1, 1, seed)
    pp = 9.0 + (-1.0 + 1.4 + CLEAR + 0.1) / math.sqrt(2)              # pole tops stand at the rim of the roof's 45-degree hollow
    rpo = config.r_haft(1.1)
    P = [(sx * pp, sy * pp) for sx in (-1, 1) for sy in (-1, 1)]
    deck, ZT = plank_platform(22.6, 22.6, ZD, rng, joist_ys=(-pp, 0.0, pp), plank=fdm_pick(3.0, 3.75))
    if config.FDM:                                                    # fill the deck-layer seam line on the sides: too fine for FDM
        jh = ZT - ZD - 1.8
        deck = U([deck, box(-11.3, 11.3, -11.3, 11.3, ZD + jh - 0.35, ZD + jh + 0.35)])
    zw = ZT + 28.0
    poles = [cyl(x, y, PH - 0.6, rpo, zw - PH + 0.6, 16) for x, y in P]
    br = [cross_brace(P[a], P[b], PH + 3.0, ZD - 1.4, rpo, rng) for a, b in ((0, 2), (1, 3), (0, 1), (2, 3))]
    lash = [lashing(x, y, z, rpo, 2) for x, y in P for z in (ZD - 2.6, ZT + 6.0)]
    # vine lashings: a leaf tucked into each lashing at the deck
    lv = []
    for x, y in P:
        n = np.array([x, y, 0.0]) / math.hypot(x, y)
        lv.append(leaf((x + n[0] * (rpo + 0.5), y + n[1] * (rpo + 0.5), ZD - 2.0), n, (-n[1], n[0], -0.5), 3.0, 1.8))
    # railing on the sides and back, split at the front for the ladder
    rl = config.r_haft(0.7)
    xl = 0.0
    rail = [cyl_y(s * pp, ZT + 6.6, rl, -pp, pp, 12) for s in (-1, 1)] + [cyl_x(pp, ZT + 6.6, rl, -pp, pp, 12)]
    rail += [cyl_x(-pp, ZT + 6.6, rl, -pp, xl - 3.4, 12), cyl_x(-pp, ZT + 6.6, rl, xl + 3.4, pp, 12)]
    rail += [cyl(x, -pp, ZT - 0.2, rl, 6.8, 12) for x in (xl - 3.4, xl + 3.4)] + [ball(x, -pp, ZT + 6.6, rl * 1.3, seg=12) for x in (xl - 3.4, xl + 3.4)]
    rail += [cyl_x(s * pp, ZT + 3.4, rl, -pp, pp, 12) for s in (1,)] + [cyl_y(s * pp, ZT + 3.4, rl, -pp, pp, 12) for s in (-1, 1)]
    # ladder in front of the deck, rails standing on the plate and rising past the deck edge as handholds
    yl = -11.9
    rr = config.r_haft(0.7)
    lad = [cyl(xl + s * 2.6, yl, PH - 0.3, rr, ZT + 4.0 - PH, 12) for s in (-1, 1)] + [ball(xl + s * 2.6, yl, ZT + 3.9, rr * 1.2, seg=12) for s in (-1, 1)]
    lad += [cyl_x(yl, z, config.r_haft(0.55), xl - 3.2, xl + 3.2, 12) for z in np.arange(PH + 3.2, ZD - 0.5, 3.4)]
    lad += [lashing(xl + s * 2.6, yl, ZD - 2.2, rr, 1) for s in (-1, 1)] + [box(xl - 3.0, xl + 3.0, yl, -10.9, ZD - 2.0, ZD + 0.4)]   # tied to the deck edge
    drum = signal_drum(4.0, 3.6, ZT - 0.2)
    gear = [lathe([(0, -0.2), (1.6, -0.2), (1.9, 1.6), (1.2, 3.0), (0.5, 3.4), (0.6, 4.0), (0, 4.0)], -6.4, 6.2, ZT, 18),      # water gourd
            rod((-7.6, -5.6, ZT + 0.6), (-7.0, 7.4, ZT + 0.9), config.r_haft(0.6), 12),                                          # spear
            box(-7.6 - 0.9, -7.6 + 0.9, -7.4, -5.2, ZT - 0.1, ZT + fdm_pick(0.5, 1.0))]                                 # spear rest
    tower = U([plate, deck] + poles + br + lash + lv + rail + lad + [drum] + gear)
    st = Surface(tower)
    ov = [vine(st, [(-pp + 0.6 * math.sin(z), z) for z in np.arange(PH + 1.5, ZD - 3.5, 2.6)], rng, 0, step=1.4),
          litter(st, [(-12, 12, -12, -9), (-12, 12, 9, 12), (-12, -9, -9, 9), (9, 12, -9, 9)], 10, rng)]
    ov += [fern(-4.6, 6.0, PH + 0.1, 3.4, rng), broadleaf(5.2, -5.4, PH + 0.1, 3.4, rng, 6)]
    if not config.FDM:
        ov += [broadleaf(-6.4, -6.2, PH + 0.1, 2.8, rng, 5), fern(6.0, 6.6, PH + 0.1, 3.0, rng)]
    tower = U([tower] + ov) ^ box(-H, H, -H, H, 0, zw + 0.01)
    roof, _, info = palm_thatch(0.0, 0.0, 9.0, 9.0, -1.0, zw, 14.0, rng, wall=4.6, oe=0.0, course=2.8, fronds=fdm_pick(2.2, 3.0))
    roof = U([roof, ball(0, 0, info["zr"] - 0.6, 1.8, (1, 1, 1.3), 14)])
    return {"tower": tower, "roof": roof ^ box(-H, H, -H, H, zw, 200)}


watch_platform.open_view = (("roof",),)



# ------------------------------------------------------------------ Spirit-Healer's Hut
def herb_bundle(x, y, z, L=4.4, r=1.1):
    """Bundle of drying herbs hung head down from a cord at z: a tied stem knot over a fan of leafy stalks."""
    m = [cyl(x, y, z - 1.4, config.r_haft(0.5), 1.5, 10), lathe([(0, -1.6), (0.75, -1.6), (0.75, -0.6), (0, -0.6)], x, y, z, 12)]
    m.append(lathe([(0, -L - 0.3), (r * 0.8, -L), (r, -L * 0.55), (r * 0.7, -1.2), (0, -0.9)], x, y, z, 14))
    rs = fdm_pick(0.45, 0.6)
    m += [ball(*polar(x, y, r * 0.9, a), z - L * (0.5 + 0.08 * k), rs * 1.4, seg=8) for k, a in enumerate(range(0, 360, 60))]
    return U(m)


def gourd(x, y, z, r=1.8):
    """Bottle gourd hung by its neck from a cord at z."""
    return U([cyl(x, y, z - 1.6, config.r_haft(0.5), 1.7, 10),
              lathe([(0, -8.8), (r * 0.5, -8.6), (r * 0.95, -7.6), (r, -6.0), (r * 0.5, -4.8), (r * 0.65, -4.2), (r * 0.6, -3.4), (0.7, -2.6), (0.6, -1.4), (0, -1.4)], x, y, z, 18)])


def smoke(x, y, z, h=9.0, r0=0.9, r1=1.8):
    """Column of curling smoke rising from (x, y, z): a chain of swelling puffs."""
    n = 7
    pts = [(x + 0.9 * math.sin(1.4 * k), y + 0.7 * math.cos(1.1 * k), z + h * k / (n - 1)) for k in range(n)]
    b = [ball(*p, r0 + (r1 - r0) * k / (n - 1), seg=14) for k, p in enumerate(pts)]
    return U([Manifold.batch_hull([p, q]) for p, q in zip(b[:-1], b[1:])])


def totem(x, y, z, h=26.0, ang=0.0):
    """Carved totem post: round trunk, two stacked guardian heads and a sun disk cap, facing local -Y turned by ang."""
    m = [cyl(x, y, z - 0.4, 2.0, h + 0.4, 20)]
    m += [stone_head(x, y, z + zz, fdm_pick(2.4, 3.0), ang) for zz in (h * 0.33, h * 0.62)]                 # FDM: larger heads
    m.append(lathe([(0, 0), (2.4, 0), (2.4, 0.8), (1.6, 1.6), (0, 1.6)], x, y, z + h, 20))
    m.append(sun_disk(0, 0, 2.6, -0.6, 1.2).rotate((0, 0, ang)).translate((x, y, z + h + 3.6)))
    return U(m)


def healer_hut(seed=138):
    """Spirit-Healer's Hut (#138), 2x2. Pieces: base (plate, platform, round pole-and-daub hut, totems, healing mat,
    smoking brazier, hanging herbs, gourds and masks), roof (conical palm thatch with a carved finial)."""
    rng = np.random.default_rng(seed)
    cx, cy = 0.0, 2.0
    ri, ro = 13.0, 16.0
    PZ = PH + 2.6
    ZW = PZ + 32.0
    plate = jungle_plate(2, 2, seed, flat=[(-23.4, 23.4, -23.4, 23.4)])
    pr = 3.0
    plat = _slab(cx, cy, 0, 0, ro + pr, PH - 0.3, PZ)
    pc = [flags(-24, 24, -24, 24, PZ, rng, fdm_pick(6.5, 8.0)) - _slab(cx, cy, 0, 0, ro - 0.5, 0, 50)]
    for x, y, nx, ny in rpath(cx, cy, 0, 0, ro + pr, 4.2):
        g = fdm_pick(0.4, 0.55)
        pc.append(hull([(x + nx * e - ny * w, y + ny * e + nx * w, z) for e in (-0.4, 1) for w in (-g / 2, g / 2) for z in (PH - 0.5, PZ - 0.8)]))
    yf = cy - ro
    step = box(-7.0, 7.0, yf - pr - 2.8, yf - pr + 0.5, PH - 0.3, PH + 1.4)
    base = U([plate, D(plat, pc), step])
    dw, dh = 11.0, 30.0
    wall = pole_daub_wall(cx, cy, 0, 0, ri, ro, PZ - 0.2, ZW, rng, keep=lambda x, y: not (y < cy and abs(x) < dw / 2 + 1.6))
    lw = 1.2                                                          # door lining: covers the cut ends of the wall poles and ribs
    wall = D(wall, [_door_cut(0, yf, dw + 2 * lw, dh + lw, yf - 2, yf + 6.5).translate((0, 0, PZ))])
    lining = (_door_cut(0, yf, dw + 2 * lw, dh + lw, yf - 0.6, cy - ri + 1.6) - _door_cut(0, yf, dw, dh, yf - 2, yf + 8)) ^ box(-20, 20, yf - 0.6, cy - ri + 1.6, PZ - 0.2 - PZ, 60)
    wall = U([wall, lining.translate((0, 0, PZ))])
    roof, kerb, info = palm_thatch(cx, cy, 0, 0, ri, ZW, 26.0, rng, oe=3.0, fronds=fdm_pick(2.4, 3.0))
    base = U([base, wall, kerb, _door_frame(0, yf, dw + 2 * lw, dh, PZ)])
    # totem posts beside the door, on the platform
    tp = [totem(s * 11.4, yf - 1.2, PH, 28.6) for s in (-1, 1)]               # standing in the ground by the platform
    # inside: healing mat by a smoking brazier, a herb rack with bundles and gourds, masks on the wall, jars and bowls
    zi = PZ
    mat = box(-5.0, 5.0, cy - 6.0, cy + 2.0, zi - 0.2, zi + 0.7)
    if not config.FDM:
        mat = D(mat, [box(-5.0 + 1.6 * k - 0.15, -5.0 + 1.6 * k + 0.15, cy - 6.5, cy + 2.5, zi + 0.4, zi + 1) for k in range(1, 7)])
    ins = [mat, box(-4.6, -1.4, cy - 0.4, cy + 1.8, zi + 0.6, zi + 1.8),                           # head rest
           brazier(7.6, cy - 4.0, zi, 6.0, 2.4), smoke(7.6, cy - 4.0, zi + 8.6, 10.0),
           bowl(-7.4, cy - 3.0, zi, 1.6, 1.4), jar(-8.6, cy + 6.4, zi, 1.9, 4.8), jar(-5.6, cy + 9.0, zi, 1.6, 4.0), bowl(3.6, cy + 5.6, zi, 1.4, 1.2)]
    # herb rack: a pole across the back of the hut on two forked uprights
    yr = cy + 6.0
    zr = zi + 22.0
    rp = config.r_haft(0.85)
    ins += [cyl(s * 8.0, yr, zi - 0.2, rp, zr - zi + 1.0, 14) for s in (-1, 1)] + [cyl_x(yr, zr, rp, -10.0, 10.0, 14)]
    ins += [lathe([(0, 0), (rp + 0.4, 0), (rp + 0.4, 1.0), (0, 1.0)], s * 8.0, yr, zr - 0.5, 14) for s in (-1, 1)]
    for i, x in enumerate(np.arange(-6.0, 6.1, 2.4)):
        ins.append(herb_bundle(x, yr, zr - rp + 0.3, 4.4 + 0.8 * (i % 2)) if i % 3 != 1 else gourd(x, yr, zr - rp + 0.3, 1.7))
    # masks hung on the inner wall, either side of the rack, and one over the door outside
    for a in (230, 130):
        px, py = polar(cx, cy, ri, a)
        ins.append(jaguar_mask(0, zi + 16.0, 2.6, -1.2, 0.6).rotate((0, 0, a + 180)).translate((px, py, 0)))
    ins.append(jaguar_mask(0, PZ + dh - 2.6, 2.6, -1.2, 0.6).translate((0, yf, 0)))                   # in the peak of the door, clear of the thatch (#1649)
    base = U([base] + tp + ins)
    sb = Surface(base)
    gr = [vine(sb, [(-18, PH + 0.4), (-15, PH + 2.4)], rng, 0), root(sb, [(17, PH + 0.4), (14, PH + 2.4)], 0, 1.3, 0.8),
          vine(sb, [(10, PH + 0.6), (14, PH + 2.6)], rng, 180), fern(21.6, -20.8, PH + 0.2, 3.2, rng), fern(-21.6, 21.8, PH + 0.2, 3.0, rng),
          litter(sb, [(-24, -15, -24, -19), (15, 24, -24, -19), (-24, 24, 21.5, 24)], 12, rng)]
    if not config.FDM:                                                # FDM: too fine at this size
        gr += [broadleaf(-21.6, -20.6, PH + 0.2, 3.6, rng, 5), broadleaf(21.4, 21.6, PH + 0.2, 3.2, rng, 5)]
    base = U([base] + gr) ^ box(-25.3, 25.3, -25.3, 25.3, 0, 200)
    # carved finial on the roof point: a post of turned rings and a bird-headed cap
    zt = info["zr"]
    fin = lathe([(0, -2.0), (1.6, -2.0), (1.6, 0.2), (1.2, 0.8), (1.5, 1.6), (1.1, 2.4), (1.4, 3.2), (0.9, 4.2), (1.2, 5.0), (0.7, 6.0), (1.1, 7.0), (0.8, 7.8), (0, 8.2)], cx, cy, zt, 20)
    fin = U([fin] + [hull([(cx + q * fdm_pick(0.4, 0.6), cy + b, zt + c) for q in (-1, 1) for b, c in ((-0.6, 6.3), (-2.6, fdm_pick(6.8, 6.9)), (-2.6, fdm_pick(6.8, 7.4)), (-0.4, 7.6))])])    # beak
    roof = U([roof, fin])
    return {"base": base, "roof": roof ^ box(-25.3, 25.3, -25.3, 25.3, ZW, 200)}


healer_hut.open_view = (("roof",),)
healer_hut.open_el = 72.0                                            # steep views over the tall wall



# ------------------------------------------------------------------ Jaguar Gate
def jaguar_gate(seed=136):
    """Jaguar Gate (#136), 3x1. Pieces: gate (plate, gate block whose front is a jaguar face with the corbelled passage
    as its open jaws, two guard ledges, wall sockets at both ends), clip (dog-bone clip for the wall joint)."""
    rng = np.random.default_rng(seed)
    hx, hy = 1.5 * 25.4 - 0.2, 0.5 * 25.4 - 0.2
    XG, YG, ZG = 17.0, 9.4, PH + 52.0                                 # gate block half length, half depth, top
    W, HP = 16.0, 34.0                                                # passage width and height
    ZL = PH + 16.0                                                    # guard ledge top
    plate = jungle_plate(3, 1, seed, flat=[(-hx, hx, -hy, hy)])
    R = (-XG, XG, -YG, YG)
    blk = box(*R, PH - 0.4, ZG)
    cut = [on_side(course_joints(side_len(q, R), PH + 0.5, ZG - 3.0, rng, 4.4, 7.0), q, R) for q in ("back",)]
    cut.append(corbel(0, PH, W, HP, -YG - 2, YG + 2, n=4))
    cut.append(flags(*inset(R, 0.6), ZG, rng, 5.0))
    frame = corbel_frame(0, PH, W, HP, YG, YG, 0.8, 2.0, rng).rotate((0, 0, 180))          # plain surround on the back
    cor = hull([(x, y, z) for z, e in ((ZG - 2.6, 0.0), (ZG - 1.6, -1.0), (ZG, -1.0)) for r in (inset(R, e),) for x in r[:2] for y in r[2:]])
    gate = D(U([blk, cor, frame]), cut + [corbel(0, PH, W, HP, -YG - 4, YG + 4, n=4)])
    # jaguar face on the front: brow over the jaws, eyes, ears on the top corners, muzzle, fangs at the jaw corners
    yf = -YG
    tip = fdm_pick(0.0, 0.55)                                         # FDM: blunt fang tips
    face = []
    face.append(hull([(x, y, z) for x in (-XG + 1.0, XG - 1.0) for y, z in ((yf + 0.2, PH + HP + 2.0), (yf - 1.6, PH + HP + 3.0), (yf - 1.6, PH + HP + 5.4), (yf + 0.2, PH + HP + 6.4))]))   # upper lip
    for q in (-1, 1):
        face.append(hull([(q * a, y, z) for y in (yf + 0.2, yf - 1.8) for a, z in ((2.0, ZG - 8.0), (13.0, ZG - 5.4), (13.0, ZG - 3.6), (2.0, ZG - 5.6))]))     # brows
        face.append(ball(q * 7.6, yf + 0.2, ZG - 9.6, 2.6, (1.2, 0.7, 0.8), 24))                                                       # eyes
        face.append(ball(q * 7.6, yf - 1.4, ZG - 9.6, 1.0, (1.0, 0.8, 1.3), 14))                                                       # pupils
        face.append(cyl_y(q * (XG - 3.4), ZG - 0.6, 3.6, yf - 0.8, YG - 2.0, 32) ^ box(-40, 40, -20, 20, ZG - 2.0, ZG + 4.0))         # ears
        face.append(cyl_y(q * (XG - 3.4), ZG - 0.4, 1.6, yf - 1.4, yf + 0.4, 24) ^ box(-40, 40, -20, 20, ZG - 1.0, ZG + 4.0))
        for k, (u, h) in enumerate(((W / 2 + 0.2, 7.0), (W / 2 - 1.6, 4.6))):                                                          # upper fangs on the jamb edges
            fw = 1.4 if k == 0 else 1.0
            face.append(hull([(q * (u + e), y, z) for y in (yf + 0.6, yf - 1.2) for e, z in ((-fw, PH + HP - 2.0 - 1.0 * k), (fw, PH + HP - 2.0 - 1.0 * k), (-tip, PH + HP - 2.0 - h), (tip, PH + HP - 2.0 - h))]))
        face.append(hull([(q * (W / 2 + 0.2 + e), y, z) for y in (yf + 0.6, yf - 1.2) for e, z in ((-1.4, PH + 1.2), (1.4, PH + 1.2), (-tip, PH + 6.6), (tip, PH + 6.6))]))   # lower fangs
        for x, z in ((12.4, PH + 22.0), (14.0, PH + 15.0), (12.0, PH + 9.0), (14.4, PH + 28.0), (11.6, PH + 32.0), (13.6, PH + 38.0)):                    # rosette spots on the cheeks
            face.append(D(cyl_y(q * x, z, 1.6, yf - 0.6, yf + 0.2, 24), [] if config.FDM else [cyl_y(q * x, z, 0.75, yf - 1.0, yf - 0.1, 16)]))   # FDM: solid spots
    face.append(hull([(a, y, z) for y in (yf + 0.2, yf - 2.6) for a, z in ((-3.4, PH + HP + 6.0), (3.4, PH + HP + 6.0), (2.0, PH + HP + 9.6), (-2.0, PH + HP + 9.6), (-1.2, ZG - 8.4), (1.2, ZG - 8.4))]))   # muzzle
    face.append(hull([(x, y, z) for x in (-W / 2 - 3.0, W / 2 + 3.0) for y, z in ((yf - 1.6, PH - 0.3), (yf - 1.6, PH + 0.9), (yf + 0.2, PH + 0.9), (yf + 0.2, PH - 0.3))]))           # lower lip sill
    # guard ledges either side: a sloped-and-panelled platform reached by a narrow stair at the back
    wings = []
    for q in (-1, 1):
        r = (XG - 0.4, hx, -hy, hy) if q > 0 else (-hx, -XG + 0.4, -hy, hy)
        wings.append(tier(r, PH - 0.4, ZL, "mixed", rng, sides=("front", "back", "right" if q > 0 else "left")))
        x0 = q * (XG + 2.0)
        wings.append(hull([(x0 + q * e, y, z) for e in (0.0, 4.0) for y, z in ((hy - 1.6, ZL + 3.4), (hy - 1.6, ZL + 0.0), (-hy + 1.6, ZL + 0.0), (-hy + 1.6, ZL + 3.4))]) ^ box(-40, 40, -20, 20, 0, 200))   # parapet against the gate
    socks = [dogbone_socket((hx + 0.2, 0.0, 0), ZL), dogbone_socket((-hx - 0.2, 0.0, 180), ZL)]
    m = D(U([plate, gate] + face + wings), socks + ([] if config.FDM else [flags(XG + 2.0 + 4.2, hx - 1.0, -hy + 1.4, hy - 1.4, ZL, rng, 4.4), flags(-hx + 1.0, -XG - 6.2, -hy + 1.4, hy - 1.4, ZL, rng, 4.4)]))
    # overgrowth
    sf = Surface(m)
    ov = [vine(sf, [(-XG + 2.0 + 0.8 * math.sin(z), z) for z in np.arange(ZG - 4.0, PH + 6.0, -2.4)], rng, 180),
          vine(sf, [(XG - 2.4 + 0.8 * math.sin(z), z) for z in np.arange(ZG - 3.0, PH + 8.0, -2.4)], rng, 180),
          root(sf, [(-XG + 3.0, ZG + 1.0), (-XG + 2.0, ZG - 6.0), (-XG + 3.2, ZG - 14.0)], 180, 1.4, 0.75),
          ]
    if not config.FDM:                                                # FDM: plants too fine on the narrow ledges
        ov += [fern(-hx + 3.4, -hy + 3.6, ZL, 3.2, rng), fern(hx - 3.4, hy - 3.6, ZL, 3.2, rng), broadleaf(XG + 3.0, -hy + 2.4, PH + 0.1, 2.6, rng, 5)]
    gate = U([m] + ov) ^ box(-hx, hx, -hy, hy, 0, 200)
    return {"gate": gate, "clip": dogbone_clip(27.6, 0.0, ZL + 0.01, 0)}                # spare clip shown lying on the ledge


jaguar_gate.loose = ("clip",)       # only laid there for the picture, and it overlaps the gate



JUNGLE_DEFENSE = {"jungle_stone_gate": ("Jaguar Gate", (3, 1), jaguar_gate),
                  "jungle_watch_platform": ("Jungle Watch Platform", (1, 1), watch_platform),
                  "jungle_shaman_hut": ("Spirit-Healer's Hut", (2, 2), healer_hut)}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jungle_defense.py",
#  "items": [
#   {"id": "village:jungle_shaman_hut", "name": "Spirit-Healer's Hut", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/jungle_shaman_hut.jpg", "function": "healer_hut",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_stone_gate", "name": "Jaguar Gate", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/jungle_stone_gate.jpg", "function": "jaguar_gate",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_watch_platform", "name": "Jungle Watch Platform", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/jungle_watch_platform.jpg", "function": "watch_platform",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}}
#  ]}
# ///

"""Steppe Nomad Camp (#162), batch 6: gathering places, built on the set kit (village/steppe_kit.py).

  steppe_wrestling_ring  Festival Ring (#184, 3x3): a wrestling circle marked by a twisted rope pegged to
                         the grass round a trampled bed (two 25 mm bases fit side by side), with starting
                         lines and a centre ring; behind it a row of three archery targets with a basket of
                         arrows, and the judges' stand under a hipped felt awning; a war drum with beaters,
                         banner stands and a feast table round the edge. Pieces: base, awning.
  steppe_trade_tent      Caravan Trade Tent (#185, 3x2): a long felt tent with rounded ends, its front open
                         under a valance with the felt rolled up; inside, bales, chests, spice sacks, a
                         weighing table with scales, weights and a ledger; in front, a display rug and a
                         banner; at the side two pack-camel frames on trestles, one loaded. Pieces: base, roof.
  steppe_cook_camp       Camp Kitchen (#186, 2x1): a large cauldron on a tripod, a carcass on a spit over a
                         long hearth, a domed bread griddle, a rack of water skins, a chopping log with an
                         axe, firewood and a table of bread. One piece.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.arctic_kit import stitch_seam
from village.coast_trade import _scales
from village.desert_kit import jar, lip_dims, lip_gap, open_sack, rug_stack
from village.steppe_horses import _bucket, _clip, _lashing, _post, _ring, _rope, _sag
from village.steppe_kit import (GP, bedroll, bowl, chest, cloud_scroll, eagle_relief, felt_rug, frame, grass_plate,
                                hearth_ring, horse_relief, low_table, roof_profile, rope_coil, saddle_blanket, standard)
from village.steppe_wagons import _arrow_basket, _sack, arrow
from village.vkit import CYC, G, T, U, box, cyl, cyl_x, cyl_y, rod

ZUP = (0, 0, 1)


def _ell(c, r, seg=24):
    """Ellipsoid of semi-axes r centred on c."""
    return Manifold.sphere(1.0, config.seg(seg)).scale(tuple(r)).translate(tuple(c))


# ================================================================== #184 Festival Ring
def _twist_ring(cx, cy, z, R, r):
    """Twisted rope laid in a circle on the ground: a core torus wrapped in slanting strand turns."""
    core = Manifold.revolve(CrossSection.circle(r * 0.85, 12).translate((R, 0)), config.seg(128)).translate((cx, cy, z))
    n = int(2 * math.pi * R / (r * 2.1))
    s = Manifold.sphere(1.0, 12).scale((r * 1.15, r * 0.62, r)).rotate((0, 0, 32.0))       # one strand turn, along +X
    turns = [s.rotate((0, 0, 360.0 * k / n + 90.0)).translate(
        (cx + R * math.cos(2 * math.pi * k / n), cy + R * math.sin(2 * math.pi * k / n), z + r * 0.12)) for k in range(n)]
    return U([core] + turns)


def _target(x, y, zc, R, rng, shots):
    """Coiled-straw archery target of radius R centred at height zc, leaning back 10 degrees on a
    three-legged stand and facing -Y: raised coil rings, a boss at the centre and arrows
    shots = [(u, v, side lean, rise)] sticking in it."""
    dep = 2.6
    sg = config.seg(40)
    parts = [cyl_y(0, 0, R, 0, dep, sg)]
    rw, rh = fdm_pick(0.7, 1.1), fdm_pick(0.35, 0.5)
    for r in (R, R * 0.68) if config.FDM else (R, R * 0.75, R * 0.5):                     # raised rings
        parts.append(cyl_y(0, 0, r, -rh, 0.1, sg) - cyl_y(0, 0, r - rw, -2, 1, sg))
    parts.append(_ell((0, -0.1, 0), (R * 0.22, 0.7, R * 0.22), 16))
    for k in range(4):                                                                       # binding straps over the rim
        a = 45.0 + 90.0 * k
        bw = fdm_pick(0.6, 0.8)
        parts.append(box(R - 1.2, R + fdm_pick(0.35, 0.45), -rh - 0.15, dep + 0.3, -bw, bw).rotate((0, a, 0)))
    for u, v, du, dv in shots:
        parts.append(arrow((u + du, -5.6, v + dv), (u, 0.0, v), embed=1.2))
    for u in (-R * 0.4, R * 0.4):                                                            # battens across the back
        parts.append(box(u - 0.6, u + 0.6, dep - 0.1, dep + 0.7, -R * 0.88, R * 0.88))
    disc = U(parts).rotate((-10.0, 0, 0)).translate((x, y, zc))
    lr = config.r_haft(0.6)
    zt = zc + R + 2.2
    yb = y + dep + 0.5
    legs = [rod((x + sx * (R * 0.95), y - 0.4, GP - 0.4), (x + sx * 0.5, yb + 1.2, zt), lr, 12) for sx in (-1, 1)]
    legs.append(rod((x, yb + 7.4, GP - 0.4), (x, yb + 1.0, zt), lr, 12))
    legs.append(_ell((x, yb + 1.1, zt - 0.5), (1.3, 1.1, 0.9), 16))                          # rope binding at the head
    zb = zc - R * 0.72
    legs.append(cyl_x(y + 1.4, zb, lr, x - R * 0.95, x + R * 0.95, 12))                      # ledge the straw rests on
    return U([disc] + legs)


def _war_drum(x, y, z, ang=0.0):
    """Barrel war drum on a four-legged stand: laced heads with rims, a zigzag of lacing and
    two beaters lying across the head."""
    sg = config.seg(48)
    r, h, zb = 4.6, 7.4, z + 4.2
    prof = [(0, 0), (r * 0.86, 0), (r, h * 0.33), (r, h * 0.67), (r * 0.86, h), (0, h)]
    parts = [Manifold.revolve(CrossSection([prof]), sg).translate((0, 0, zb))]
    rr = fdm_pick(0.42, 0.55)
    for zz in (zb + 0.6, zb + h - 0.6):                                                       # hoops holding the heads
        parts.append(cyl(0, 0, zz - fdm_pick(0.45, 0.6), r * 0.86 + 0.75, fdm_pick(0.9, 1.2), sg))
    n = fdm_pick(18, 12)
    pts = [((r + 0.1) * math.cos(2 * math.pi * k / n), (r + 0.1) * math.sin(2 * math.pi * k / n),
            zb + (h * 0.33 if k % 2 else h * 0.67)) for k in range(n)]
    parts.append(_rope(pts, rr, closed=True))                                                 # lacing round the waist
    for k in range(n):
        a = 2 * math.pi * k / n
        zz, ze = (zb + h * 0.33, zb + 0.6) if k % 2 else (zb + h * 0.67, zb + h - 0.6)
        parts.append(rod(((r + 0.1) * math.cos(a), (r + 0.1) * math.sin(a), zz),
                         (r * 0.9 * math.cos(a), r * 0.9 * math.sin(a), ze), rr, 8))
    lr = config.r_haft(fdm_pick(0.65, 0.75))
    for k in range(4):                                                                        # splayed legs and stretchers
        a, b = math.radians(45 + 90 * k), math.radians(135 + 90 * k)
        parts.append(rod((5.4 * math.cos(a), 5.4 * math.sin(a), z - 0.4), (3.6 * math.cos(a), 3.6 * math.sin(a), zb + 1.0), lr, 12))
        parts.append(rod((4.7 * math.cos(a), 4.7 * math.sin(a), z + 1.9), (4.7 * math.cos(b), 4.7 * math.sin(b), z + 1.9), lr * 0.85, 10))
    zt = zb + h
    br = fdm_pick(0.45, 0.6)
    for s in (-1, 1):                                                                         # beaters
        p, q = (-3.6, s * 1.3, zt + br * 0.6), (2.0, s * 0.9, zt + br * 0.6)
        parts += [rod(p, q, br, 10), _ell(q, (1.1, 0.9, 0.85), 14)]
    return U(parts).rotate((0, 0, ang)).translate((x, y, 0))


def _banner_back_eagle(x, y, zt, bw, bh):
    """Eagle on the back of a kit banner bw x bh whose pole at (x, y) ends at zt (the kit puts one on the front)."""
    bt = fdm_pick(0.9, 1.2)
    return eagle_relief(frame((x + 0.5 + bw / 2, y + bt / 2, zt - 7.0 - bh / 2 + 0.5), (-1, 0, 0), ZUP), bw - 1.2)


def _banner_stand(x, y, z, h, ang, rng):
    """Kit standard with an eagle banner on a cross-foot weighted with stones; the banner flies
    along ang degrees."""
    parts = [standard(0, 0, z, h, rng, banner=(9.0, 15.0)), _banner_back_eagle(0, 0, z + h, 9.0, 15.0), cyl(0, 0, z - 0.2, 1.7, 2.6, 20, r2=1.2)]
    if config.FDM:                                                                            # core that fuses the tassel strands
        parts.append(cyl(0, 0, z + h - 4.6, 2.15, 4.2, 20, r2=1.5))
    ft = fdm_pick(0.7, 0.8)
    for a in (45.0, 135.0):
        parts.append(box(-4.2, 4.2, -ft, ft, z - 0.2, z + 1.2).rotate((0, 0, a)))
    for k in range(4):
        a = math.radians(90.0 * k + rng.uniform(-8, 8))
        parts.append(_ell((2.7 * math.cos(a), 2.7 * math.sin(a), z + 0.35), (1.35, 1.2, 0.95), 12))
    return U(parts).rotate((0, 0, ang)).translate((x, y, 0))


def _hip(hx, hy, ze, d=0.0):
    """Hipped roof solid with 45-degree faces, eave half-sizes hx x hy at height ze, lowered by d."""
    rx = hx - hy
    return Manifold.batch_hull([box(-hx, hx, -hy, hy, ze - d - 0.01, ze - d), box(-rx, rx, -0.01, 0.01, ze + hy - d - 0.01, ze + hy - d)])


AW = dict(cx=-21.2, cy=26.4, hx=14.6, hy=9.6, ze=GP + 34.0)        # judges' awning
AW_VAL = 3.4


def _aw_t():
    return fdm_pick(1.3, 1.5)


def _aw_poles():
    """Four awning poles, their tops cut to the 45-degree underside of the awning, so it sits on them."""
    pr = fdm_pick(0.95, 1.1)
    ins = fdm_pick(1.1, 1.3) + pr + fdm_pick(0.3, 0.4)
    out = []
    seat = _hip(AW["hx"], AW["hy"], AW["ze"], _aw_t() * math.sqrt(2) + 0.05)
    below = box(-50, 50, -50, 50, -1, AW["ze"] - _aw_t() * math.sqrt(2) - 0.05)
    for sx in (-1, 1):
        for sy in (-1, 1):
            x, y = sx * (AW["hx"] - ins), sy * (AW["hy"] - ins)
            p = cyl(x, y, GP - 0.4, pr, 40, 20) ^ (seat + below)
            out += [p, cyl(x, y, GP - 0.2, pr + 0.9, 1.0, 20, r2=pr + 0.1)]
            for zz in (GP + 9.0, GP + 11.0, GP + 22.0):                                       # painted bands
                out.append(cyl(x, y, zz, pr + fdm_pick(0.3, 0.45), fdm_pick(0.8, 1.2), 20))
    return U(out)


def _awning():
    """Hipped felt awning: a 45-degree shell with seam ropes down the hips and slopes, cloud scrolls and
    an eagle on the slopes, a scalloped valance that drops round the poles, and two finials."""
    hx, hy, ze = AW["hx"], AW["hy"], AW["ze"]
    rx, zr = hx - hy, ze + hy
    d = _aw_t() * math.sqrt(2)
    parts = [_hip(hx, hy, ze)]
    rr = fdm_pick(0.5, 0.65)
    seams = [cyl_x(0, zr - 0.2, rr * 1.2, -rx, rx, 12)]
    for sx in (-1, 1):
        for sy in (-1, 1):
            seams += [rod((sx * rx, 0, zr - 0.2), (sx * hx, sy * hy, ze - 0.2), rr, 12), rod((sx * rx, 0, zr - 0.2), (sx * rx, sy * hy, ze - 0.2), rr, 12)]
    parts.append(U(seams))
    q = math.sqrt(0.5)
    for sy in (-1, 1):                                                                        # motifs on the long slopes
        u = (1, 0, 0) if sy < 0 else (-1, 0, 0)
        parts.append(eagle_relief(frame((0, sy * hy * 0.58, zr - hy * 0.58 - 0.05), u, (0, -sy * q, q)), 7.6))
        for sx in (-1, 1):
            parts.append(cloud_scroll(frame((sx * (rx + 3.1), sy * hy * 0.78, zr - hy * 0.78 - 0.05), u, (0, -sy * q, q)), 4.6, turns=fdm_pick(0.9, 0.6)))
    for sx in (-1, 1):                                                                        # and on the hip ends
        parts.append(cloud_scroll(frame((sx * (rx + hy * 0.66), 0, zr - hy * 0.66 - 0.05), (0, sx, 0), (-sx * q, 0, q)), 6.4, turns=fdm_pick(1.0, 0.7)))
    vt = fdm_pick(1.1, 1.3)
    val = box(-hx, hx, -hy, hy, ze - AW_VAL, ze + 0.05)
    n_x, n_y = 8, 5
    px, py = 2 * hx / n_x, 2 * hy / n_y
    cuts = [cyl_y(-hx + px * k, ze - AW_VAL, 1.15, -hy - 1, hy + 1, 24) for k in range(1, n_x)]
    cuts += [cyl_x(-hy + py * k, ze - AW_VAL, 1.15, -hx - 1, hx + 1, 24) for k in range(1, n_y)]
    parts.append(val - U(cuts))
    hb = fdm_pick(0.3, 0.45)                                                                  # border band along the eave
    parts.append(box(-hx - hb, hx + hb, -hy - hb, hy + hb, ze - 1.1, ze))
    m = U(parts)
    void = (_hip(hx, hy, ze, d) + box(-hx, hx, -hy, hy, ze - AW_VAL - 3, ze - d + 0.005)) ^ box(-hx + vt, hx - vt, -hy + vt, hy - vt, 0, 99)
    m = m - void
    fin = []
    for sx in (-1, 1):
        fin += [cyl(sx * rx, 0, zr - 1.2, 0.9, 2.6, 16), _ell((sx * rx, 0, zr + 2.0), (1.25, 1.25, 1.1), 20),
                cyl(sx * rx, 0, zr + 2.6, fdm_pick(0.6, 0.7), 2.0, 12, r2=fdm_pick(0.35, 0.5))]
        for sy in (-1, 1):                                                                    # corner tassels
            fin.append(_ell((sx * (hx - 0.6), sy * (hy - 0.6), ze - AW_VAL), (0.95, 0.95, 1.3), 14))
    m = m + (U(fin) - void)
    return m.translate((AW["cx"], AW["cy"], 0))


def _judges(rng):
    """Judges' stand under the awning (awning frame): a low plank dais with a rug, three seats (a
    high-backed one in the middle), and a table with the prize cup, bowls and a victor's belt."""
    zd = GP + 1.6
    dais = box(-10.6, 10.6, -5.2, 6.6, GP - 0.1, zd)
    if not config.FDM:
        dais = dais - U([box(-11, 11, y - 0.12, y + 0.12, zd - 0.25, zd + 1) for y in (-2.4, 0.4, 3.2)])
    parts = [dais]
    for x in (-7.2, 0.0, 7.2):                                                                # scrolls on the dais front
        parts.append(cloud_scroll(frame((x, -5.2, GP + 0.8), (1, 0, 0), ZUP), 3.6, turns=fdm_pick(0.7, 0.5)))
    parts.append(felt_rug(-9.6, 9.6, -4.6, 5.6, zd, motif=False))
    zf = zd + fdm_pick(0.6, 0.9)
    for x in (-6.4, 6.4):                                                                     # side stools with cushions
        parts += [box(x - 2.2, x + 2.2, 1.6, 5.2, zf - 0.1, zf + 3.0), box(x - 2.5, x + 2.5, 1.3, 5.5, zf + 2.6, zf + 3.6),
                  _ell((x, 3.4, zf + 3.7), (2.1, 1.7, 0.8))]
        parts.append(cloud_scroll(frame((x, 1.6, zf + 1.4), (1, 0, 0), ZUP), 3.4, turns=fdm_pick(0.7, 0.5)))
    parts += [box(-2.6, 2.6, 1.4, 6.4, zf - 0.1, zf + 3.8), _ell((0, 3.4, zf + 3.9), (2.3, 1.9, 0.8)),
              box(-2.9, 2.9, 5.2, 6.5, zf - 0.1, zf + 11.0), cyl_y(0, zf + 11.0, 2.9, 5.2, 6.5, config.seg(32))]
    parts.append(eagle_relief(frame((0, 5.2, zf + 9.6), (1, 0, 0), ZUP), 4.8))
    parts.append(eagle_relief(frame((0, 6.5, zf + 8.6), (-1, 0, 0), ZUP), 4.8))
    for sx in (-1, 1):
        parts.append(box(sx * 2.6 - 0.55, sx * 2.6 + 0.55, 1.6, 5.4, zf + 3.6, zf + 5.8))
    parts.append(low_table(0, -2.6, zf, 11.0, 3.4, H=3.6))
    zt = zf + 3.6
    cup = [(0, -0.1), (1.0, -0.1), (1.0, 0.4), (0.55, 0.9), (0.55, 1.4), (1.35, 2.4), (1.4, 3.6), (0, 3.6)]
    parts.append(Manifold.revolve(CrossSection([cup]), 24).translate((0, -2.6, zt)))
    for sx in (-1, 1):
        parts.append(_ring(0.75, fdm_pick(0.36, 0.52), "y").translate((sx * 1.55, -2.6, zt + 2.6)))
    parts += [bowl(-3.4, -2.8, zt, 1.0), bowl(-4.6, -1.7, zt, 0.75), jar(4.4, -2.2, zt, 0.9, 2.6)]
    parts.append(cyl(2.7, -3.0, zt - 0.1, 1.05, fdm_pick(0.7, 1.0) + 0.1, 20))                # rolled victor's belt
    return U(parts)


def wrestling_ring(seed=184):
    rng = np.random.default_rng(seed)
    h = 1.5 * G
    cx, cy, R = 0.0, -10.6, 26.0
    rr = fdm_pick(0.85, 1.0)
    tg = [(5.6, 24.6, 4.4, 9.4), (18.4, 25.6, 5.0, 11.2), (31.2, 24.6, 4.4, 9.4)]             # x, y, radius, centre height
    drum, ban1, ban2, ban3, feast = (-31.0, -31.0), (31.6, -31.6), (-33.4, 6.0), (-1.6, 33.2), (32.6, 7.6)
    keep = (cyl(cx, cy, -1, R + 2.4, 60, config.seg(64)) + box(AW["cx"] - 13.2, AW["cx"] + 13.2, AW["cy"] - 9.4, AW["cy"] + 9.4, -1, 60)
            + U([box(x - r - 1.2, x + r + 1.2, y - 1.6, y + 11.6, -1, 60) for x, y, r, _ in tg])
            + U([cyl(x, y, -1, 6.4, 60, 24) for x, y in (drum, ban1, ban2, ban3)]) + cyl(*feast, -1, 6.0, 60, 24) + cyl(12.0, 19.6, -1, 3.2, 60, 24))
    # the sunk ring bed is cut here rather than by grass_plate, to add its markings and scuffs
    plate = grass_plate(h, h, rng, keep, tufts=26, stones=4, trampled=[(AW["cx"], 14.2, 6.0, 1.9)], prints=[(13.0, 34.6, 26.0, 36.2)])
    bed = GP - 0.3
    sg = config.seg(128)
    cuts = [cyl(cx, cy, bed, R - 0.9, 2, sg)]
    gw, gd = fdm_pick(0.8, 1.1), fdm_pick(0.4, 0.5)
    cuts.append(cyl(cx, cy, bed - gd, 7.0 + gw / 2, 2, 64) - cyl(cx, cy, -1, 7.0 - gw / 2, 9, 64))      # centre ring
    for sx in (-1, 1):                                                                        # starting lines
        cuts.append(box(cx + sx * 11.0 - gw / 2, cx + sx * 11.0 + gw / 2, cy - 5.0, cy + 5.0, bed - gd, 9))
    for _ in range(26):                                                                       # heel scuffs in the earth
        a, f = rng.uniform(0, 2 * math.pi), rng.uniform(0.36, 0.86) * R
        x, y = cx + f * math.cos(a), cy + f * math.sin(a)
        if abs(abs(x - cx) - 11.0) < 2.6 and abs(y - cy) < 7.4 or f < 9.6:
            continue
        cuts.append(Manifold.sphere(1.0, 16).scale((rng.uniform(1.4, 2.2), 0.8, 0.45)).rotate((0, 0, rng.uniform(0, 180))).translate((x, y, bed + 0.05)))
    plate = plate - U(cuts)
    cutm = U(cuts[1:])
    adds = []
    for _ in range(90):                                                                       # clods, kept off the markings
        a, f = rng.uniform(0, 2 * math.pi), math.sqrt(rng.uniform(0.05, 0.86)) * R
        p = Manifold.sphere(fdm_pick(0.5, 0.65) * rng.uniform(1.0, 1.4), 10).scale((1, 1, 0.7)).translate((cx + f * math.cos(a), cy + f * math.sin(a), bed))
        if (p ^ cutm).is_empty():
            adds.append(p)
    parts = [plate] + adds + [_twist_ring(cx, cy, GP - 0.05, R, rr)]
    for k in range(12):                                                                       # pegs hold the rope down
        a = math.radians(15.0 + 30.0 * k)
        px, py = cx + (R + 0.1) * math.cos(a), cy + (R + 0.1) * math.sin(a)
        parts += [cyl(px, py, GP - 0.6, fdm_pick(0.75, 0.9), 2.6, 14), _ell((px, py, GP + 2.1), (1.15, 1.15, 0.75), 16)]
    shots = [[(0.5, 0.6, 0.6, 1.2), (-1.8, -1.2, -0.7, 0.8)], [(-0.7, 0.3, -0.5, 1.4), (2.3, 1.8, 0.8, 0.9), (0.9, -2.6, 0.6, 1.1)],
             [(-1.4, 1.6, -0.4, 1.0), (1.6, -0.8, 0.9, 0.9)]]
    for (x, y, r, zc), sh in zip(tg, shots):
        parts.append(_target(x, y, GP + zc, r, rng, sh))
    parts.append(_arrow_basket(12.0, 19.6, GP, rng))
    parts += [_aw_poles().translate((AW["cx"], AW["cy"], 0)), _judges(rng).translate((AW["cx"], AW["cy"], 0))]
    parts.append(_war_drum(*drum, GP, ang=-40.0))
    parts += [_banner_stand(*ban1, GP, 34.0, 180.0, rng), _banner_stand(*ban2, GP, 34.0, -90.0, rng)]
    # feast table on a rug beside the ring
    fx, fy = feast
    parts.append(felt_rug(fx - 4.6, fx + 4.6, fy - 4.8, fy + 4.8, GP, motif=False))
    zf = GP + fdm_pick(0.6, 0.9)
    parts.append(low_table(fx + 0.6, fy, zf, 4.6, 7.0, H=2.8))
    zt = zf + 2.8
    parts += [_ell((fx + 0.6, fy + 0.2, zt + 0.5), (1.5, 1.2, 0.9)), cyl(fx + 0.6, fy + 0.2, zt - 0.1, 1.9, fdm_pick(0.6, 0.9), 24),
              bowl(fx + 1.2, fy - 2.4, zt, 0.9), bowl(fx - 0.5, fy + 2.6, zt, 0.8), jar(fx + 1.6, fy + 2.5, zt, 0.8, 2.4)]
    parts.append(jar(fx - 3.2, fy - 3.2, zf, 1.1, 3.6, handle=False))
    parts.append(rope_coil(-2.0, 33.4, GP - 0.15, r=1.8))
    return {"base": _clip(U(parts), h, h), "awning": _awning()}


# ================================================================== #185 Caravan Trade Tent
TA, TR = 11.0, 17.2            # tent half-length between the end centres, outer end radius
THW = 38.0                    # wall height
TC = (-8.4, 6.2)              # tent centre
TY0 = -6.5                    # front opening: everything ahead of this line (tent frame)


def _stad(poly, a=TA):
    """Ring of section poly [(r, z)] swept round the tent outline: half turns at the ends (centres
    at x = +-a), straight runs along the front and back. poly may be a CrossSection."""
    cs = poly if isinstance(poly, CrossSection) else CrossSection([poly])
    m = Manifold.revolve(cs, config.seg(128))
    parts = [(m ^ box(-0.005, 200, -200, 200, -50, 200)).translate((a, 0, 0)), (m ^ box(-200, 0.005, -200, 200, -50, 200)).translate((-a, 0, 0))]
    st = Manifold.extrude(cs, 2 * a + 0.02).translate((0, 0, -a - 0.01)).transform(np.hstack([CYC, np.zeros((3, 1))]))
    return U(parts + [st, st.mirror((0, 1, 0))])


def _sq(r0, r1, z0, z1):
    return [(r0, z0), (r1, z0), (r1, z1), (r0, z1)]


def _outline(r, s):
    """Point and outward normal at arc length s along the outline of radius r; s = 0 is the middle of
    the back wall, positive towards +X."""
    sg, s = (1.0 if s >= 0 else -1.0), abs(s)
    if s <= TA:
        return np.array([sg * s, r]), np.array([0.0, 1.0])
    a = (s - TA) / r
    n = np.array([sg * math.sin(a), math.cos(a)])
    return np.array([sg * TA, 0.0]) + n * r, n


def _trade_walls():
    """Felt walls round the back and ends, front posts, valance, rolled front felt and lip (tent frame)."""
    R, ri, zt = TR, TR - T, GP + THW
    sk = 0.55
    zl, zv = GP + THW * 0.47, zt - 4.8
    wall = [_stad(_sq(ri, R, GP - 0.1, zt)), _stad([(ri + 0.5, GP - 0.1), (R + sk, GP - 0.1), (R + sk, GP + 2.4), (R, GP + 2.4 + sk), (ri + 0.5, GP + 2.4 + sk)]),
            _stad([(ri + 0.5, zl), (R, zl), (R + sk, zl + sk), (R + sk, zt), (ri + 0.5, zt)])]
    rr = fdm_pick(0.55, 0.7)
    for f in (0.24, 0.66):
        z = GP + THW * f
        wall.append(_stad(CrossSection.circle(rr, 12).translate((R + (sk if z > zl else 0) + rr * 0.5, z))))
    half = TA + math.pi / 2 * R
    for s in np.linspace(-half, half, 9):                                                     # stitched seams
        if abs(s) < 1.0:
            continue
        p, n = _outline(R + sk, s)
        wall.append(stitch_seam((p[0], p[1], GP + 3.2), (p[0], p[1], zv + 0.6), fdm_pick(0.5, 0.7), 8, normal=(n[0], n[1], 0)))
    lr = fdm_pick(0.5, 0.7)                                                                  # inner lattice of crossing laths
    rl, z0, z1 = ri - lr * 0.5, GP + 0.4, zt - 1.4
    run = (z1 - z0) / math.tan(math.radians(52.0))
    end = TA + rl * (math.pi / 2 + 0.6)
    m = 14
    lat = []
    for s0 in np.arange(-end - run, end, 3.9):
        for sgn in (1, -1):
            pts = []
            for i in range(m + 1):
                s = s0 + run * i / m
                if abs(s) <= end:
                    p, _ = _outline(rl, sgn * s)
                    pts.append((p[0], p[1], z0 + (z1 - z0) * i / m))
            if len(pts) > 1:
                lat.append(_rope(pts, lr))
    hb = fdm_pick(1.0, 1.3)
    wall += [U(lat), _stad(_sq(ri - hb, ri + 0.2, GP - 0.1, GP + 1.7))]
    walls = U(wall) - box(-60, 60, -60, TY0, GP - 5, zt + 5)
    parts = [walls]
    # valance round the whole top (45-degree underside), its rope band and the lip
    parts.append(_stad([(ri - 0.6, zt), (ri - 0.6, zt - 1.8), (ri, zt - 2.4), (R, zv), (R + sk, zv + sk), (R + sk, zt)]))
    parts.append(_stad(CrossSection.circle(rr, 12).translate((R + sk + rr * 0.5, zt - 2.0))))
    lw, lh = lip_dims()
    parts.append(_stad(_sq(ri, ri + lw, zt - 0.1, zt + lh)))
    # painted posts: two at the wall ends, two at the entrance
    rp = R - T / 2
    xe = TA + math.sqrt(rp * rp - TY0 * TY0)
    xm = 14.6
    ym = -math.sqrt(rp * rp - (xm - TA) ** 2)
    for sx in (-1, 1):
        for x, y, pr in ((sx * xe, TY0, 2.1), (sx * xm, ym, 1.35)):                           # the end posts cover the cut wall ends
            parts += [cyl(x, y, GP - 0.4, pr, zt - 1.2 - GP + 0.4, 20), box(x - pr - 0.55, x + pr + 0.55, y - pr - 0.55, y + pr + 0.55, GP - 0.2, GP + 1.0)]
            for zz in (GP + 3.0, GP + 4.8, GP + 15.0, zv - 5.4):
                parts.append(cyl(x, y, zz, pr + fdm_pick(0.3, 0.45), fdm_pick(0.8, 1.2), 20))
    # the front felt rolled up under the valance and tied
    roll = _stad(CrossSection.circle(1.4, 16).translate((R - 0.3, zv - 1.1))) ^ box(-60, 60, -60, TY0 + 0.6, 0, 90)
    parts.append(roll)
    tr = fdm_pick(0.36, 0.55)
    for x in (-9.6, -3.2, 3.2, 9.6):
        parts.append(_ring(1.6, tr, "x").translate((x, -(R - 0.3), zv - 1.1)))
        parts.append(rod((x, -(R - 0.3) - 1.6, zv - 1.1), (x, -(R - 0.3) - 1.4, zv - 2.5), tr, 8))
    # applied felt: a horse between two scrolls on the back, eagles on the ends, scrolls on the valance
    yb = R + sk
    zm = GP + THW * 0.56
    parts.append(horse_relief(frame((0, yb, zm + 0.6), (-1, 0, 0), ZUP), 8.6))
    for sx in (-1, 1):
        parts.append(cloud_scroll(frame((sx * 4.5, R, GP + 12.4), (-1, 0, 0), ZUP), 6.4, turns=fdm_pick(1.0, 0.7)))
        p, n = _outline(R + sk - 0.15, sx * (half - half / 8))                                # midway between two seams
        parts.append(eagle_relief(frame((p[0], p[1], zm + 0.6), (-n[1], n[0], 0), ZUP), 6.4, h=fdm_pick(0.7, 0.9)))
    for x in (-8.8, 0.0, 8.8):
        parts.append(cloud_scroll(frame((x, -(R + sk), zt - 3.3), (1, 0, 0), ZUP), 4.6, turns=fdm_pick(0.7, 0.5)))
    return U(parts)


def _bale(x, y, z, L, W, H, ang=0.0):
    """Square cloth bale: a pillowed body, a lapped wrapper edge and rope cords both ways."""
    s = Manifold.sphere(1.0, 16)
    b = Manifold.batch_hull([s.scale(0.8).translate((sx * (L / 2 - 0.9), sy * (W / 2 - 0.9), zz)) for sx in (-1, 1) for sy in (-1, 1) for zz in (0.75, H - 0.85)]
                            + [s.scale((L * 0.42, W * 0.42, H / 2)).translate((0, 0, H / 2)), s.scale((L / 2, W * 0.36, H * 0.36)).translate((0, 0, H / 2)),
                               s.scale((L * 0.36, W / 2, H * 0.36)).translate((0, 0, H / 2))])
    b = b ^ box(-L, L, -W, W, 0, H + 1)
    cw, ch = fdm_pick(0.42, 0.55), fdm_pick(0.35, 0.45)
    grown = b.scale(((L + 2 * ch) / L, (W + 2 * ch) / W, (H + ch) / H))
    cords = [grown ^ box(sx * L * 0.24 - cw, sx * L * 0.24 + cw, -W, W, 0, H + 2) for sx in (-1, 1)] + [grown ^ box(-L, L, -cw, cw, 0, H + 2)]
    knots = [_ell((sx * L * 0.24, 0, H + ch * 0.6), (0.95, 0.95, 0.6), 12) for sx in (-1, 1)]
    return U([b] + cords + knots).rotate((0, 0, ang)).translate((x, y, z - 0.15))


def _ledger(x, y, z, ang=0.0):
    """Open ledger: two page blocks rising to the gutter on a cover, ruled lines and a pen beside it."""
    parts = [box(-2.3, 2.3, -1.6, 1.6, z - 0.1, z + fdm_pick(0.4, 0.6))]
    for sx in (-1, 1):
        parts.append(Manifold.batch_hull([box(min(0, sx * 0.4), max(0, sx * 0.4), -1.4, 1.4, z, z + 1.2),
                                          box(min(sx * 1.7, sx * 2.1), max(sx * 1.7, sx * 2.1), -1.4, 1.4, z, z + 0.9)]))
    m = U(parts)
    if config.FDM:
        return m.rotate((0, 0, ang)).translate((x, y, 0))
    m = m - box(-0.14, 0.14, -2, 2, z + 0.85, z + 3)
    lines = [box(sx * 1.05 - 0.65, sx * 1.05 + 0.65, yy - 0.13, yy + 0.13, z + 0.8, z + 3) for sx in (-1, 1) for yy in (-0.9, -0.3, 0.3, 0.9)]
    m = m - (U(lines) - m.translate((0, 0, -0.18)))                                            # ruled lines 0.18 mm deep
    pen = rod((-2.0, -2.2, z + 0.3), (0.4, -2.4, z + 0.3), 0.4, 8)
    return U([m, pen]).rotate((0, 0, ang)).translate((x, y, 0))


def _weigh_table(x, y, z, ang=0.0):
    """Trader's weighing table: a painted table with a cloth over its front, balance scales, a row of
    weights, a ledger and a coin box."""
    H = 8.0
    parts = [low_table(0, 0, z, 15.6, 5.6, H=H)]
    ct = fdm_pick(0.7, 1.0)
    cl = box(-5.4, 5.4, -2.8 - ct, -2.7, z + H - 4.4, z + H + 0.3)
    cl = cl - U([box(-0.9, 0.9, -9, 9, -0.9, 0.9).rotate((0, 45, 0)).translate((-5.4 + 2.16 * k, 0, z + H - 4.4)) for k in range(6)])
    parts += [cl, box(-5.4, 5.4, -2.8 - ct, 2.6, z + H - 0.1, z + H + 0.3)]
    parts.append(cloud_scroll(frame((0, -2.8 - ct, z + H - 1.7), (1, 0, 0), ZUP), 6.4, turns=fdm_pick(0.8, 0.55)))
    zt = z + H + 0.3
    parts.append(_scales(-2.6, 0.5, zt))
    if config.FDM:                                                                            # deeper scale pans
        parts += [cyl(-2.6 + sx * 3.2, 0.5, zt - 0.1, 1.4, 1.2, 24) for sx in (-1, 1)]
    parts.append(_ledger(4.7, 0.2, zt - (0.3 if config.FDM else 0.0), ang=0.0))
    for xw, r in ((-4.4, 0.85), (-2.6, 0.7), (-1.0, 0.6)):
        parts.append(cyl(xw, -1.9, zt - 0.1, r, 0.6 + r, 16))
    return U(parts).rotate((0, 0, ang)).translate((x, y, 0))


def _pack_frame(x, y, z, zr, loaded, rng):
    """Pack-camel frame on a trestle, long axis along Y: two stuffed pads hung either side of the rail,
    crossed forks front and back lashed where they cross, side bars, a breast rope; loaded adds a roped bale
    on each side and a rolled felt on top."""
    lr = config.r_haft(fdm_pick(0.6, 0.7))
    parts = []
    for sy in (-1, 1):
        for sx in (-1, 1):
            parts.append(rod((sx * 3.0, sy * 5.4, z - 0.4), (0, sy * 5.0, zr), lr, 12))
        parts.append(cyl_x(sy * 5.25, z + 3.0, lr * 0.9, -2.2, 2.2, 10))
        parts.append(_ell((0, sy * 5.0, zr), (1.1, 0.9, 1.0), 14))
    parts.append(cyl_y(0, zr, lr * 1.1, -6.0, 6.0, 12))
    s = Manifold.sphere(1.0, 20)
    for sx in (-1, 1):
        pad = Manifold.batch_hull([s.scale((1.0, 1.0, 0.9)).translate((sx * 0.7, yy, zr + 0.7)) for yy in (-3.4, 3.4)]
                                  + [s.scale((0.95, 1.0, 0.9)).translate((sx * 2.5, yy, zr - 3.4)) for yy in (-2.9, 2.9)])
        parts.append(pad)
        for yy in (-1.2, 1.2):                                                                 # quilting ties
            parts.append(rod((sx * 1.55, yy, zr + 1.0), (sx * 3.35, yy, zr - 3.0), fdm_pick(0.4, 0.55), 8))
        parts.append(cyl_y(sx * 3.2, zr - 1.4, lr * 0.9, -4.0, 4.0, 10))                       # side bar
    for yy in (-2.9, 2.9):
        for sx in (-1, 1):
            parts.append(rod((sx * 3.7, yy, zr - 2.5), (-sx * 1.7, yy, zr + 4.6), lr, 12))
            parts.append(_ell((-sx * 1.75, yy, zr + 4.7), (0.85, 0.85, 0.85), 12))
        parts.append(_ell((0, yy, zr + 2.35), (1.0, 1.0, 0.9), 14))
    if loaded:
        for sx in (-1, 1):
            b = _bale(0, 0, 0, 8.2, 3.6, 6.2, ang=90.0)
            parts.append(b.translate((sx * 5.1, 0, zr - 5.0)))
            parts.append(_rope(_sag((sx * 6.0, 2.9, zr + 1.0), (-sx * 1.7, 2.9, zr + 4.3), 0.5, 6), fdm_pick(0.4, 0.55)))
        parts.append(bedroll(0, 0, zr + 2.3, 8.6, r=1.5, ang=90.0))
    else:
        parts.append(_rope(_sag((3.2, -3.9, zr - 1.4), (-3.2, -3.9, zr - 1.4), 3.4, 10), fdm_pick(0.45, 0.6)))    # breast rope
    return U(parts).translate((x, y, 0))


def _trade_roof():
    """Removable roof over the long tent: the hull of two domes on the end centres (eave 54 to 45 degrees
    at the ridge, inside), with roof poles inside, ropes and applied felt outside, two crown rings
    joined by a ridge pole, and the groove for the wall lip."""
    R, ri, zt = TR, TR - T, GP + THW
    re = R + 1.5
    ledge = lip_gap() + 1.0
    prof = roof_profile(ri - ledge, zt, 0.0, (54.0, 45.0))
    th = math.atan2(prof[1][1] - prof[0][1], prof[0][0] - prof[1][0])
    drip = 1.0
    t = math.cos(th) * (drip + (re - prof[0][0]) * math.tan(th))                               # outer slope reaches the drip edge
    sg = config.seg(128)

    def two(poly):
        m = Manifold.revolve(CrossSection([poly]), sg)
        return Manifold.batch_hull([m.translate((TA, 0, 0)), m.translate((-TA, 0, 0))])
    cavity = two([(0.0, zt - 1.0), (prof[0][0], zt - 1.0)] + prof[:-1] + [(0.0, prof[-1][1])])
    out = []
    for i in range(len(prof) - 1):                                                             # normal offset of the inner profile
        (r0, z0), (r1, z1) = prof[i], prof[i + 1]
        L = math.hypot(r1 - r0, z1 - z0)
        nr, nz = (z1 - z0) / L, (r0 - r1) / L
        out.append((r0 + nr * t, z0 + nz * t, nr, nz))
    out = [o for o in out if o[0] <= re + 0.01]
    ztop = out[-1][1]
    shell = two([(0.0, zt), (re, zt), (re, zt + drip)] + [(r, z) for r, z, _, _ in out if r < re - 0.05 and z > zt + drip] + [(0.0, ztop)])

    def on(f):
        """Outer surface (r, z, nr, nz) at fraction f of the slope from eave to ridge."""
        k = min(len(out) - 1, max(0, int(round(f * (len(out) - 1)))))
        return out[k]
    parts = [shell]
    rr = fdm_pick(0.5, 0.65)
    dirs = [(TA, a) for a in (-60.0, -30.0, 0.0, 30.0, 60.0)] + [(-TA, a) for a in (120.0, 150.0, 180.0, 210.0, 240.0)]
    dirs += [(x, a) for x, a in ((-TA, 90.0), (0.0, 90.0), (TA, 90.0), (-TA, -90.0), (TA, -90.0))]   # none behind the front eagle
    for x0, a in dirs:                                                                         # ropes from the crown to the eave
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        pts = [(x0 + c * (re + 0.1), s * (re + 0.1), zt + 0.65)] + [(x0 + c * (r - nr * rr * 0.4), s * (r - nr * rr * 0.4), z - nz * rr * 0.4)
                                                            for r, z, nr, nz in out[::2] if r < re - 0.3]
        parts.append(_rope(pts, rr))
    # scrolls between the ropes, an eagle at the middle of the front and back slopes
    r, z, nr, nz = on(0.30)
    for sy in (-1, 1):
        u = (1, 0, 0) if sy < 0 else (-1, 0, 0)
        v = (0, -sy * nz, nr)
        o = lambda x: (x, sy * (r - 0.05), z - 0.03)                                            # noqa: E731
        if sy < 0:
            parts.append(eagle_relief(frame(o(0.0), u, v), 11.0, h=fdm_pick(0.55, 0.7)))
            parts += [cloud_scroll(frame(o(sx * 8.4), u, v), 4.0, turns=fdm_pick(0.8, 0.55)) for sx in (-1, 1)]
        else:
            parts += [cloud_scroll(frame(o(sx * 5.5), u, v), 7.0) for sx in (-1, 1)]
    for x0, a0 in ((TA, 0.0), (-TA, 180.0)):
        for da in (-45.0, -15.0, 15.0, 45.0):
            c, s = math.cos(math.radians(a0 + da)), math.sin(math.radians(a0 + da))
            parts.append(cloud_scroll(frame((x0 + c * (r - 0.1), s * (r - 0.1), z - 0.05), (-s, c, 0), (-c * nz, -s * nz, nr)), 5.0, turns=fdm_pick(0.9, 0.6)))
    parts.append(cyl_x(0, ztop + 0.3, fdm_pick(1.0, 1.1), -TA, TA, 16))                        # ridge pole with lashings
    for x in (-3.0, 0.0, 3.0):
        parts.append(_ring(fdm_pick(1.15, 1.25), fdm_pick(0.42, 0.55), "x").translate((x, 0, ztop + 0.3)))
    roof = U(parts) - cavity
    lw, lh = lip_dims()
    g = lip_gap()
    roof = roof - _stad([(ri - g, zt - 1), (ri + lw + g, zt - 1), (ri + lw + g, zt + lh + g), (ri + lw / 2, zt + lh + g + lw / 2 + g), (ri - g, zt + lh + g)])
    # roof poles on the inner slope
    pr = fdm_pick(0.5, 0.65)
    poles = []
    pd = [(TA, a) for a in np.arange(-75.0, 76.0, 25.0)] + [(-TA, a) for a in np.arange(105.0, 256.0, 25.0)]
    pd += [(x, a) for x in (-8.25, -2.75, 2.75, 8.25) for a in (90.0, -90.0)]
    for x0, a in pd:
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        pts = [(x0 + c * (r0 - pr * 0.3), s * (r0 - pr * 0.3), z0 + 0.15) for r0, z0 in prof[1:-3:3]]
        poles.append(_rope(pts, pr))
    roof = roof + (U(poles) ^ two([(0, zt + 0.4), (re, zt + 0.4), (0, ztop)]))
    # two open crown rings
    rc = 3.6
    zc = ztop
    rows = []
    for sx in (-1, 1):
        ring = [(rc, prof[-1][1] - 5.4), (rc + 1.9, prof[-1][1] - 5.4), (rc + 1.9, zc + 1.4), (rc, zc + 1.4)]
        rows.append(Manifold.revolve(CrossSection([ring]), config.seg(64)).translate((sx * TA, 0, 0)))
        roof = roof - cyl(sx * TA, 0, zt + 2, rc, 60, config.seg(64))
        sr = fdm_pick(0.55, 0.7)
        for a in (45.0, 135.0):                                                                # crossed crown spokes
            c, s = math.cos(math.radians(a)) * (rc + 0.6), math.sin(math.radians(a)) * (rc + 0.6)
            rows.append(rod((sx * TA - c, -s, zc + 0.5), (sx * TA + c, s, zc + 0.5), sr, 12))
    return roof + U(rows)


def trade_tent(seed=185):
    rng = np.random.default_rng(seed)
    hx, hy = 1.5 * G, G
    z = GP
    tx, ty = TC
    fl = fdm_pick(0.6, 0.9)
    # contents (tent frame) leave 27 x 22 mm clear in the middle for a 25 mm base: sacks at the left front,
    # bales and chests round the back, the weighing table across the right end
    inside = [_trade_walls(), felt_rug(-6.6, 12.4, -11.6, 6.4, z),
              _weigh_table(19.4, 0.0, z, ang=-90.0),
              chest(5.2, 10.9, z, 8.0, 4.2, 5.0, motif="horse"), chest(-4.2, 11.0, z, 7.4, 4.0, 4.6, motif="scroll"),
              chest(5.0, 10.6, z + 5.4, 5.6, 3.2, 3.2, motif="scroll"),
              _bale(-13.0, 9.6, z, 8.4, 5.4, 5.2, ang=28.0), _bale(-13.2, 9.4, z + 5.2, 7.0, 4.8, 4.4, ang=36.0),
              _bale(-20.6, 2.4, z, 7.4, 5.0, 5.0, ang=80.0), _bale(-20.7, 2.4, z + 5.0, 6.2, 4.4, 4.2, ang=70.0),
              bedroll(-3.9, 11.0, z + 4.95, 7.0, r=1.4, ang=4.0),
              rug_stack(14.6, 10.2, z, 6.4, 4.2, 4, rng)]
    for x, y, r in ((-20.4, -4.4, 2.1), (-15.9, -5.6, 2.2), (-17.6, -9.6, 2.0), (-12.6, -9.6, 1.9)):
        inside.append(open_sack(x, y, z - 0.1, r=r, h=4.4))
        if config.FDM:                                                                        # deeper rolled mouth
            inside.append(cyl(x, y, z + 2.9, r * 0.8 + 0.4, 1.4, 24))
    inside.append(_sack(-14.6, -1.2, z, 160.0, 1.1))
    # outside (tent frame offset): display rug, banner, water jars
    tent = U(inside).translate((tx, ty, 0))
    front = [felt_rug(-33.4, -20.0, -22.6, -14.6, z, motif=False),
             jar(-31.4, -20.6, z + fl, 1.3, 4.4), jar(-28.4, -17.0, z + fl, 1.0, 3.2), jar(-31.4, -16.8, z + fl, 1.1, 3.6, handle=False),
             saddle_blanket(-24.0, -20.4, z + fl, w=4.6, d=3.2, ang=6.0), bowl(-28.2, -20.8, z + fl, 1.1), bowl(-25.6, -16.6, z + fl, 0.9), bowl(-22.6, -16.8, z + fl, 1.0),
             _banner_stand(18.4, -20.2, z, 33.0, 0.0, rng)]
    side = [_pack_frame(29.2, 12.8, z, z + 9.6, True, rng), _pack_frame(29.6, -8.6, z, z + 9.6, False, rng), rope_coil(24.4, 1.6, z - 0.15, r=1.7),
            _bucket(33.8, 1.6, z)]
    keep = (_stad(_sq(0.05, TR + 1.6, -1, 80)).translate((tx, ty, 0)) + box(tx - TA, tx + TA, ty - TR, ty + TR, -1, 80)
            + box(-34.6, -18.6, -23.8, -13.4, -1, 40) + cyl(18.4, -20.2, -1, 5.6, 60, 20) + box(20.8, 37.4, 4.6, 21.0, -1, 40) + box(24.6, 34.6, -16.0, 5.0, -1, 40)
            + cyl(24.4, 1.6, -1, 2.8, 20, 20))
    plate = grass_plate(hx, hy, rng, keep, tufts=18, stones=3, trampled=[(-4.6, -17.6, 9.0, 3.6)], prints=[(-4.6, -23.0, 10.0, -22.6)])
    base = _clip(U([plate, tent] + front + side), hx, hy)
    return {"base": base, "roof": _clip(_trade_roof().translate((tx, ty, 0)), hx, hy)}


# ================================================================== #186 Camp Kitchen
def _cauldron(x, y, z, rng):
    """Large cauldron hung on a chain hook from a three-legged pole tripod over a ring of hearth stones:
    a round-bellied pot with a rolled rim, rivet band, two ears, a bail, stew with lumps and a ladle."""
    parts = [hearth_ring(x, y, z, 4.2, rng, n=11)]
    lr = config.r_haft(fdm_pick(0.7, 0.8))
    apex = np.array([x, y, z + 20.0])
    for a in (90.0, 210.0, 330.0):
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        foot = apex + d * 7.6 - np.array([0, 0, 20.4])
        parts.append(rod(tuple(foot), tuple(apex + (apex - foot) * 0.09), lr, 12))
    parts.append(_ell(apex, (1.5, 1.5, 1.3), 16))
    for a in (15.0, 135.0, 255.0):                                                            # logs under the pot
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        parts.append(rod((x + 3.6 * c, y + 3.6 * s, z + 0.7), (x + 0.3 * c, y + 0.3 * s, z + 1.7), fdm_pick(0.7, 0.8), 10))
    for k in range(5):                                                                        # flames licking the pot
        a = 2 * math.pi * k / 5 + 0.3
        px, py = x + 1.5 * math.cos(a), y + 1.5 * math.sin(a)
        parts.append(Manifold.batch_hull([_ell((px, py, z + 0.8), (1.0, 1.0, 0.7), 12), _ell((px + 0.5 * math.cos(a), py + 0.5 * math.sin(a), z + 4.0), (0.5, 0.5, 0.6), 10)]))
    zc, rp = z + 6.6, 3.9
    sg = config.seg(48)
    pot = Manifold.sphere(rp, sg).scale((1, 1, 0.88)).translate((x, y, zc)) ^ box(x - 9, x + 9, y - 9, y + 9, 0, zc + 1.7)
    zrim = zc + 1.7
    ro = rp * math.sqrt(1 - (1.7 / (rp * 0.88)) ** 2)
    pot = pot + cyl(x, y, zrim - 0.1, ro + 0.05, 0.9, sg, r2=ro + 0.6) + cyl(x, y, zrim + 0.7, ro + 0.6, 0.6, sg)
    w = fdm_pick(0.9, 1.2)
    zs = zrim + 0.2
    pot = pot - cyl(x, y, zs, ro + 0.6 - w, 3, sg)
    parts += [pot, cyl(x, y, zc - 0.4, rp + 0.3, fdm_pick(0.8, 1.2), sg)]
    for k in range(8):
        a = 2 * math.pi * (k + 0.5) / 8
        parts.append(Manifold.sphere(fdm_pick(0.45, 0.6), 10).translate((x + (rp + 0.3) * math.cos(a), y + (rp + 0.3) * math.sin(a), zc)))
    for _ in range(6):                                                                        # lumps in the stew
        a, f = rng.uniform(0, 2 * math.pi), rng.uniform(0.2, 1.6)
        parts.append(_ell((x + f * math.cos(a), y + f * math.sin(a), zs), (0.65, 0.55, 0.5), 10))
    hr = config.r_haft(0.45)
    top = zrim + 5.6
    bail = [(x + (ro + 0.4) * math.cos(t), y, zrim + 0.8 + (top - zrim - 0.8) * math.sin(t)) for t in np.linspace(0, math.pi, 13)]
    parts.append(_rope(bail, hr))
    parts += [_ell((x + sx * (ro + 0.4), y, zrim + 0.8), (0.9, 0.9, 0.9), 12) for sx in (-1, 1)]
    parts.append(rod((x, y, top - 0.3), tuple(apex), hr, 10))                                 # hook rod and its links
    for zz in np.arange(top + 0.8, apex[2] - 1.4, 1.9):
        parts.append(_ell((x, y, zz), (0.8, 0.8, 0.95), 12))
    parts.append(rod((x - 0.9, y - 0.8, zs - 0.3), (x - 3.6, y - 3.0, zrim + 4.8), fdm_pick(0.45, 0.55), 10))          # ladle handle
    parts.append(_ell((x - 3.6, y - 3.0, zrim + 4.8), (0.7, 0.7, 0.7), 10))
    return U(parts)


def _spit(x0, x1, y, z, rng):
    """Spit on two forked posts over a long stone hearth: a trussed carcass with haunches, ribs and tied
    legs, and a crank handle."""
    zs = z + 9.6
    pr = config.r_haft(fdm_pick(0.7, 0.8))
    parts = []
    for x in (x0, x1):
        parts += [_post(x, y, z, zs - z - 0.9, pr, knob=False), _lashing(x, y, zs - 1.7, pr)]
        for sy in (-1, 1):
            parts.append(rod((x, y, zs - 1.3), (x, y + sy * 1.4, zs + 1.3), pr * 0.85, 10))
    sr = fdm_pick(0.5, 0.6)
    parts.append(cyl_x(y, zs, sr, x0 - 1.6, x1 + 1.4, 12))
    parts += [rod((x1 + 1.4, y, zs), (x1 + 1.4, y, zs - 2.6), sr, 10), rod((x1 + 1.4, y, zs - 2.6), (x1 + 3.0, y, zs - 2.6), sr, 10)]
    parts += [Manifold.sphere(sr, 10).translate((x1 + 1.4, y, zz)) for zz in (zs, zs - 2.6)]
    xc = (x0 + x1) / 2
    body = [_ell((xc - 1.8, y, zs - 0.1), (3.0, 2.0, 2.05), 32), _ell((xc + 0.9, y, zs - 0.1), (2.8, 1.7, 1.75), 32), _ell((xc + 3.0, y, zs - 0.1), (1.9, 2.0, 1.9), 28),
            _ell((xc - 4.6, y, zs + 0.1), (1.4, 1.0, 1.0), 20)]
    for k in range(4):                                                                        # ribs
        xr = xc - 3.0 + 1.25 * k
        rb = 2.02 * math.sqrt(max(0.1, 1 - ((xr - xc + 1.8) / 3.0) ** 2))
        body.append(_ring(rb, fdm_pick(0.35, 0.5), "x").translate((xr, y, zs - 0.1)))
    for sy in (-1, 1):                                                                        # haunches and forelegs drawn along the spit
        body += [_ell((xc + 3.0, y + sy * 1.2, zs - 0.5), (1.7, 1.1, 1.5), 20), _ell((xc - 3.0, y + sy * 1.3, zs - 0.6), (1.3, 0.9, 1.3), 20)]
        body.append(Manifold.batch_hull([_ell((xc + 4.0, y + sy * 1.2, zs - 0.6), (0.8, 0.7, 0.8), 12), _ell((xc + 6.0, y + sy * 0.55, zs - 0.3), (0.55, 0.5, 0.5), 12)]))
        body.append(Manifold.batch_hull([_ell((xc - 3.6, y + sy * 1.3, zs - 1.0), (0.7, 0.65, 0.7), 12), _ell((xc - 5.6, y + sy * 0.55, zs - 0.6), (0.52, 0.5, 0.5), 12)]))
    for xt in (xc + 5.5, xc - 5.1):                                                           # trussing cords
        body.append(_ring(1.05, fdm_pick(0.4, 0.55), "x").translate((xt, y, zs - 0.3)))
    parts += body
    # hearth: stones round a long bed of embers and burning logs
    hl, hw_ = (x1 - x0) / 2 - 1.9, 2.7
    parts.append(Manifold.batch_hull([cyl(xc + sx * (hl - hw_), y, z - 0.1, hw_ - 0.2, 0.6, 24) for sx in (-1, 1)]))
    n = 16
    per = 4 * (hl - hw_) + 2 * math.pi * hw_
    for k in range(n):
        s = per * k / n
        L = 2 * (hl - hw_)
        if s < L:
            p = (xc - L / 2 + s, y - hw_)
        elif s < L + math.pi * hw_:
            a = -math.pi / 2 + (s - L) / hw_
            p = (xc + L / 2 + hw_ * math.cos(a), y + hw_ * math.sin(a))
        elif s < 2 * L + math.pi * hw_:
            p = (xc + L / 2 - (s - L - math.pi * hw_), y + hw_)
        else:
            a = math.pi / 2 + (s - 2 * L - math.pi * hw_) / hw_
            p = (xc - L / 2 + hw_ * math.cos(a), y + hw_ * math.sin(a))
        r = rng.uniform(0.95, 1.2)
        parts.append(_ell((p[0], p[1], z + 0.25), (r, r * 0.9, r * 0.8), 12))
    for k in range(5):
        xx = xc - 4.4 + 2.2 * k
        parts.append(rod((xx - 1.4, y - 1.2, z + 0.7), (xx + 1.2, y + 1.2, z + 1.1), fdm_pick(0.6, 0.7), 10))
    for k in range(9):
        parts.append(_ell((xc + rng.uniform(-hl + 2.2, hl - 2.2), y + rng.uniform(-1.4, 1.4), z + 0.5), (0.8, 0.7, 0.7), 10))
    return U(parts)


def _griddle(x, y, z, rng):
    """Domed iron bread griddle on three stones over a small fire, with flatbreads baking on it."""
    parts = [cyl(x, y, z - 0.1, 2.6, 0.5, 24)]
    for a in (30.0, 150.0, 270.0):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        parts.append(_ell((x + 2.5 * c, y + 2.5 * s, z + 1.0), (1.25, 1.1, 1.7), 14))
    for a in (90.0, 210.0, 330.0):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        parts.append(rod((x + 3.6 * c, y + 3.6 * s, z + 0.45), (x, y, z + 0.9), fdm_pick(0.6, 0.7), 10))
    zg = z + 2.3
    sg = config.seg(40)
    parts.append(cyl(x, y, zg, 3.7, fdm_pick(0.7, 1.0), sg))
    dome = _ell((x, y, zg + 0.5), (3.4, 3.4, 1.5), 40) ^ box(x - 5, x + 5, y - 5, y + 5, zg + 0.3, zg + 5)
    parts.append(dome)
    for a, f in ((40.0, 1.5), (165.0, 1.55), (285.0, 1.5)):                                   # three flatbreads on the dome
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        parts.append(cyl(0, 0, 0, 1.3, fdm_pick(0.7, 1.0), 20).rotate((0, 14.0, a)).translate((x + f * c, y + f * s, zg + 1.5)))
    parts += [_ring(0.8, fdm_pick(0.4, 0.55), "z").translate((x + sx * 4.2, y, zg + 0.5)) for sx in (-1, 1)]
    return U(parts)


def _skin_rack(x0, x1, y, z, h):
    """Rack of two forked posts and a pole with two water skins hung by their legs and a drinking gourd."""
    pr = config.r_haft(fdm_pick(0.65, 0.75))
    zp = z + h
    parts = []
    for x in (x0, x1):
        parts += [_post(x, y, z, h - 0.6, pr, knob=False), _lashing(x, y, zp - 1.5, pr)]
        parts += [rod((x, y, zp - 1.1), (x, y + sy * 1.2, zp + 1.3), pr * 0.85, 10) for sy in (-1, 1)]
    parts.append(cyl_x(y, zp, pr, x0 - 1.4, x1 + 1.4, 12))
    cr = fdm_pick(0.42, 0.55)
    L = x1 - x0
    for f, s_ in ((0.29, 1.0), (0.72, 0.9)):
        x = x0 + f * L
        zb = zp - 5.6 * s_
        parts.append(_ell((x, y, zb), (2.1 * s_, 1.35 * s_, 2.7 * s_), 28))                    # belly
        parts.append(Manifold.batch_hull([_ell((x, y, zb - 2.0 * s_), (1.0, 0.9, 0.8), 14), _ell((x + 0.3, y, zb - 3.9 * s_), (0.6, 0.6, 0.5), 12)]))      # neck, tied off
        parts.append(_ring(0.75, cr, "z").translate((x + 0.2, y, zb - 3.2 * s_)))
        for sx in (-1, 1):                                                                    # leg stumps and cords
            q = (x + sx * 1.35 * s_, y, zb + 2.3 * s_)
            parts.append(Manifold.batch_hull([_ell((x + sx * 0.9 * s_, y, zb + 1.3 * s_), (0.8, 0.8, 0.8), 12), _ell(q, (0.55, 0.55, 0.55), 12)]))
            parts += [rod(q, (q[0], y, zp), cr, 8), _ring(pr + cr * 0.5, cr, "x").translate((q[0], y, zp))]
        if not config.FDM:                                                                    # belly seam
            for sy in (-1, 1):
                parts.append(_rope([(x, y + sy * 1.35 * s_ * math.cos(t), zb + 2.7 * s_ * math.sin(t)) for t in np.linspace(-1.1, 1.1, 9)], 0.36))
    return U(parts)


def _chop_log(x, y, z, rng):
    """Chopping log: a barked stump section with growth rings, an axe sunk in it, a joint of meat, and chips."""
    sg = config.seg(32)
    r, h = 2.9, 4.4
    parts = [cyl(x, y, z - 0.3, r, h + 0.3, sg)]
    for k in range(14):                                                                       # bark ribs
        a = 2 * math.pi * k / 14 + rng.uniform(-0.1, 0.1)
        parts.append(cyl(x + (r - 0.15) * math.cos(a), y + (r - 0.15) * math.sin(a), z - 0.3, fdm_pick(0.55, 0.65), h - rng.uniform(0.0, 0.5), 8))
    zt = z + h
    m = U(parts)
    gw = fdm_pick(0.3, 0.6)
    m = m - U([cyl(x, y, zt - 0.25, rr + gw / 2, 2, sg) - cyl(x, y, zt - 1, rr - gw / 2, 4, sg) for rr in fdm_pick((0.9, 1.7), (1.4,))])
    parts = [m]
    # axe: blade edge in the wood, haft rising toward -X
    e = np.array([x + 0.7, y + 0.5, zt])
    bt = fdm_pick(0.35, 0.5)
    blade = Manifold.batch_hull([box(e[0] - 1.3, e[0] + 1.3, e[1] - bt, e[1] + bt, zt - 0.5, zt - 0.3), box(e[0] - 0.6, e[0] + 0.6, e[1] - bt - 0.2, e[1] + bt + 0.2, zt + 2.0, zt + 2.8)])
    parts += [blade, box(e[0] - 0.8, e[0] + 0.8, e[1] - 0.85, e[1] + 0.85, zt + 2.0, zt + 3.4)]
    parts.append(rod((e[0] + 0.2, e[1] + 1.1, zt + 2.6), (e[0] - 0.2, e[1] - 6.6, zt + 4.6), config.r_haft(0.5), 12))
    parts += [_ell((x - 1.3, y + 0.9, zt + 0.55), (1.2, 0.95, 0.9), 16), rod((x - 1.3, y + 0.9, zt + 0.6), (x - 2.9, y + 1.9, zt + 1.0), fdm_pick(0.4, 0.55), 8),
              _ell((x - 2.9, y + 1.9, zt + 1.0), (0.65, 0.65, 0.6), 10)]
    for k in range(6):
        a = 2 * math.pi * (k + rng.uniform(0, 0.6)) / 6
        f = rng.uniform(3.9, 4.6)
        parts.append(box(-0.8, 0.8, -0.5, 0.5, 0, fdm_pick(0.6, 0.9)).rotate((0, 0, rng.uniform(0, 180))).translate((x + f * math.cos(a), y + f * math.sin(a), z - 0.1)))
    return U(parts)


def _firewood(x, y, z, L, rng, n=4):
    """Stack of split logs along Y: rows of n, n - 1, ... logs, each a round, half or quarter section."""
    r = 1.05
    parts = []
    for row in range(n - 1):
        for k in range(n - row):
            cx = x + (k - (n - row - 1) / 2) * r * 1.9
            cz = z + r * 0.85 + row * r * 1.62
            l_ = L * rng.uniform(0.9, 1.0)
            dy = rng.uniform(-0.3, 0.3)
            m = cyl(0, 0, -l_ / 2, r, l_, int(rng.choice([7, 9, 16]))).rotate((0, 0, rng.uniform(0, 90))).rotate((90, 0, 0)).translate((cx, y + dy, cz))
            parts.append(m)
    parts.append(box(x - 1.6, x + 1.6, y - L * 0.36, y + L * 0.36, z - 0.1, z + 2.4 * r))      # heart of the stack, hidden between the logs
    return U(parts)


def cook_camp(seed=186):
    rng = np.random.default_rng(seed)
    hx, hy = G, G / 2
    z = GP
    items = [_cauldron(-8.2, 1.6, z, rng), _spit(4.2, 20.0, 4.6, z, rng), _griddle(-19.7, -6.8, z, rng), _skin_rack(-23.2, -13.6, 9.6, z, 14.6),
             _chop_log(3.4, -7.2, z, rng), _firewood(11.4, -7.6, z, 6.4, rng)]
    items.append(low_table(20.2, -7.6, z, 6.6, 5.6, H=3.2))
    zt = z + 3.2
    bt = fdm_pick(0.75, 1.0)
    for k in range(4):                                                                        # stacked flatbreads
        items.append(cyl(18.9 + rng.uniform(-0.2, 0.2), -7.0 + rng.uniform(-0.2, 0.2), zt - 0.1 + k * bt, 1.5 - 0.06 * k, bt + 0.1, 20))
    items += [bowl(22.0, -8.8, zt, 1.0), bowl(21.9, -6.4, zt, 0.9)]
    items.append(_bucket(-12.6, -9.0, z, r=1.5, h=2.8))
    allm = U(items)
    # keep the tufts and stones off everything standing on the grass
    foot = Manifold.extrude(allm.slice(z + 0.3).offset(0.9) + allm.slice(z + 1.5).offset(0.6), 30.0).translate((0, 0, -1))
    plate = grass_plate(hx, hy, rng, foot, tufts=12, stones=1, trampled=[(-6.6, -8.8, 4.6, 2.4)], prints=[])
    return {"base": _clip(U([plate, allm]), hx, hy)}


STEPPE_GATHERING = {
    "steppe_wrestling_ring": ("Festival Ring", (3, 3), wrestling_ring),
    "steppe_trade_tent": ("Caravan Trade Tent", (3, 2), trade_tent),
    "steppe_cook_camp": ("Camp Kitchen", (2, 1), cook_camp),
}

wrestling_ring.open_view = (("awning",),)
trade_tent.open_view = (("roof",),)
cook_camp.open_view = ((),)
wrestling_ring.open_el = trade_tent.open_el = 62.0
cook_camp.open_el = 45.0


# /// mesh_viewer
# {"path": "dnd-minis/src/village/steppe_gathering.py",
#  "items": [
#   {"id": "village:steppe_cook_camp", "name": "Camp Kitchen", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/steppe_cook_camp.jpg", "function": "cook_camp",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_trade_tent", "name": "Caravan Trade Tent", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/steppe_trade_tent.jpg", "function": "trade_tent",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_wrestling_ring", "name": "Festival Ring", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/steppe_wrestling_ring.jpg", "function": "wrestling_ring",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}}
#  ]}
# ///

"""Jungle Temple City (#120), batch 6: Jungle Watch Platform (#137).

Units mm, Z up, front = -Y."""
import math

import numpy as np

from detailkit import config
from detailkit.config import fdm_pick
from village.jungle_kit import (CLEAR, Surface, broadleaf, fern, jungle_plate, leaf, litter, palm_thatch, vine)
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


JUNGLE_DEFENSE = {"jungle_watch_platform": ("Jungle Watch Platform", (1, 1), watch_platform)}

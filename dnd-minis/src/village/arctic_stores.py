"""Arctic Village (#188): three food-store pieces on snow and ice plates, built on the shared kit
(village/arctic_kit.py).

  arctic_meat_cache   Raised Meat Cache (#194, 1x1): four tall log posts with snow drifts at their feet,
                      side and back braces and a front cross bar carrying a pole ladder. The plank
                      cache box (vertical plank grooves, corner battens, a closed plank hatch with
                      hide hinges and a toggle latch) seats on locating pins on the post tops and
                      holds three cord-bound hide bundles and a round bundle. The low plank gable
                      roof carries a snow layer with drifts along the ridge and lifts off a
                      locating lip. Pieces: base, cache, roof.
  arctic_fish_racks   Fish Drying Racks (#195, 2x1): four forked log posts (raking props on both
                      sides) carry three rails; split fish hang in pairs over the top and middle
                      rails, each half tied at its head to the rail below, with the tail fins over
                      the rail. Snow drifts against the posts and props; a basket of fish and a
                      gutting block with a knife and a fish stand in front. Modular: the rails run
                      to 0.15 mm short of both short edges and the posts stand on a 12.7 mm
                      pitch offset by a quarter square, so racks butt end to end on the grid and
                      the post rhythm and rail line continue across the join. One piece.
  arctic_ice_shelter  Ice-Fishing Shelter (#196, 1x1): an ice base plate with cracks and snow
                      patches; a four-course snow-block windbreak arc (stepped ends, snow caps,
                      drifts on the windward side) round a fishing hole with a slush rim. A jigging
                      stick rests on a forked prop with its line down into the hole; a three-legged
                      stool and three caught fish lie on the ice. One piece (open scenery).

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.arctic_kit import SP, flat_rod, snow_cap, snow_plate
from village.desert_kit import basket, lip, lip_gap, xprism
from village.stilts import CLEAR, PIN_H, SOCKET_EXTRA, ladder, lashing, pin_r, round_pile
from village.vkit import D, U, bevel_plate, box, cyl, cyl_x, rod

G = 25.4
H = G / 2


# ================================================================== shared details
def lying_fish(x, y, z, yaw, L=6.0):
    """Fish lying on its side on a surface at z, head toward yaw (degrees), length about L: hull of
    head, belly and tail-stem ellipsoids, a flat forked tail fin and (resin) a gill line."""
    k = L / 6.0
    s = Manifold.sphere(1.0, config.seg(20))
    hz = fdm_pick(0.55, 0.6) * k
    body = Manifold.batch_hull([s.scale((1.2 * k, 0.75 * k, hz)).translate((1.6 * k, 0, 0)),
                                s.scale((1.6 * k, 0.95 * k, max(hz, 0.65 * k))),
                                s.scale((0.6 * k, 0.35 * k, max(0.35 * k, fdm_pick(0.35, 0.55)))).translate((-1.9 * k, 0, 0))])
    ft = fdm_pick(0.35, 0.55)
    tip = s.scale((0.3, 0.3, ft))
    fin = Manifold.batch_hull([tip.translate((-2.1 * k, 0, 0)), tip.translate((-3.1 * k, 0.9 * k, 0)),
                               tip.translate((-3.1 * k, -0.9 * k, 0))])
    notch = Manifold.batch_hull([tip.scale((0.5, 0.5, 4)).translate((-3.4 * k, 0, 0)),
                                 tip.scale((0.5, 0.5, 4)).translate((-2.7 * k, 0, 0))])
    fin = fin - notch if not config.FDM else fin
    fish = U([body.translate((0, 0, max(hz, 0.65 * k) - 0.2)), fin.translate((0, 0, ft - 0.1))])
    if not config.FDM:
        gill = box(0.85 * k - 0.15, 0.85 * k + 0.15, -2, 2, 0.65 * k + 0.35, 5)
        fish = fish - gill
    return fish.rotate((0, 0, yaw)).translate((x, y, z))


def _drift(x, y, z, a, b, h, yaw):
    """Elongated snow drift (flattened half-ellipsoid) lying at z, long axis at yaw degrees."""
    e = Manifold.sphere(1.0, config.seg(24)).scale((a, b, h)).rotate((0, 0, yaw)).translate((x, y, z))
    return e ^ box(x - a - b - 1, x + a + b + 1, y - a - b - 1, y + a + b + 1, z - 0.1, z + h + 1)


# ================================================================== #194 Raised Meat Cache
PX, PY = 5.5, 4.5          # post positions (+/-)
PR = 1.4                   # post radius
ZP = SP + 15.0             # post tops = cache box underside
BX, BY = 8.0, 7.0          # cache box half sizes (outer)
TW = 2.4                   # box wall
IX, IY = BX - TW, BY - TW  # inner half sizes


def _fb():
    """Cache floor thickness: holds the pin sockets and their 45-degree cone tops."""
    return fdm_pick(3.6, 4.0)


def _zt():
    return ZP + _fb() + 6.0    # wall top


def _bundle(x, y, z, a, b, c, yaw, bands):
    """Hide-wrapped bundle lying on a floor at z: ellipsoid with raised cord bindings at the given
    fractions of its length."""
    s = Manifold.sphere(1.0, config.seg(32))
    e = s.scale((a, b, c)).translate((0, 0, c * 0.75))
    bw = fdm_pick(0.9, 1.1)
    parts = [e]
    for f in bands:                                             # cord bindings, 0.45 mm proud
        u = f * a
        k = math.sqrt(max(0.0, 1 - (u / a) ** 2))
        parts.append(cyl_x(0, c * 0.75, k * min(b, c) + 0.45, u - bw / 2, u + bw / 2, config.seg(32)).scale((1, b / min(b, c), c / min(b, c)))
                     .translate((0, 0, c * 0.75 * (1 - c / min(b, c)))))
    m = U(parts) ^ box(-a - 2, a + 2, -b - 2, b + 2, 0, 2 * c + 2)
    return m.rotate((0, 0, yaw)).translate((x, y, z - 0.2))


def _cache_box(rng):
    fb = _fb()
    zt = _zt()
    zf = ZP + fb
    outer = box(-BX, BX, -BY, BY, ZP, zt)
    inner = box(-IX, IX, -IY, IY, zf, zt + 1)
    cuts = [inner]
    if not config.FDM:
        g = 0.34
        for x in np.arange(-BX + 2.6, BX - 0.5, 2.6):          # vertical plank seams, front and back
            for yf in (-BY, BY):
                cuts.append(box(x - g / 2, x + g / 2, yf - 0.3, yf + 0.3, ZP - 0.1, zt + 0.1))
        for y in np.arange(-BY + 2.6, BY - 0.5, 2.6):          # and on the ends
            for xf in (-BX, BX):
                cuts.append(box(xf - 0.3, xf + 0.3, y - g / 2, y + g / 2, ZP - 0.1, zt + 0.1))
    rs = pin_r() + CLEAR
    hs = PIN_H + SOCKET_EXTRA
    for sx in (-PX, PX):
        for sy in (-PY, PY):
            cuts.append(cyl(sx, sy, ZP - 0.5, rs, hs + 0.5, config.seg(24)))
            cuts.append(cyl(sx, sy, ZP + hs - 0.01, rs, rs, config.seg(24), r2=0.05))
    m = D(outer, cuts)
    adds = []
    cb = fdm_min(1.2, 1.2)
    for sx in (-1, 1):                                          # corner battens
        for sy in (-1, 1):
            x0, y0 = sx * BX, sy * BY
            adds.append(box(min(x0 - sx * 0.4, x0 + sx * (cb - 0.4)), max(x0 - sx * 0.4, x0 + sx * (cb - 0.4)),
                            min(y0 - sy * 0.4, y0 + sy * (cb - 0.4)), max(y0 - sy * 0.4, y0 + sy * (cb - 0.4)), ZP, zt))
    # closed plank hatch on the front: proud panel with horizontal seams, two hide hinges, a toggle latch
    hx, hz0, hz1 = 3.0, zf - 0.8, zf + 5.8
    dp = fdm_pick(0.6, 1.0)
    panel = box(-hx, hx, -BY - dp, -BY + 0.05, hz0, hz1)
    if not config.FDM:
        panel = D(panel, [box(-hx - 0.1, hx + 0.1, -BY - dp - 0.1, -BY - dp + 0.3, z - 0.17, z + 0.17)
                          for z in np.arange(hz0 + 2.2, hz1 - 0.5, 2.2)])
    adds.append(panel)
    hh = fdm_min(1.0, 1.1)
    for z in (hz0 + 1.2, hz1 - 2.2):
        adds.append(box(-hx - 1.2, -hx + 1.6, -BY - dp - 0.3, -BY + 0.05, z, z + hh))
    lr = fdm_pick(0.45, 0.55)
    zm = (hz0 + hz1) / 2
    adds.append(rod((hx - 2.2, -BY - dp - lr + 0.1, zm), (hx + 0.9, -BY - dp - lr + 0.1, zm), lr, config.seg(12)))
    adds.append(cyl(hx + 1.3, -BY - 0.6, zm - 0.6, fdm_pick(0.5, 0.6), 1.2, config.seg(12)).rotate((0, 0, 0)))
    adds.append(box(hx + 0.9, hx + 1.7, -BY - 1.0, -BY + 0.05, zm - 0.7, zm + 0.7))  # latch keeper block
    # bundles inside
    adds += [_bundle(-1.0, -2.2, zf, 3.9, 1.8, 1.6, 4.0, (-0.5, 0.0, 0.5)),
             _bundle(0.6, 1.9, zf, 4.2, 2.0, 1.8, -6.0, (-0.45, 0.1, 0.55)),
             _bundle(4.2, -2.4, zf, 1.3, 1.3, 1.3, 0.0, (0.0,))]
    # lip on the wall top for the roof
    adds.append(lip(-IX, IX, -IY, IY, zt))
    return U([m] + adds)


def _roof_top(y, zt, e, rise):
    return zt + e + rise * (1 - abs(y) / 8.6)


def _cache_roof(rng):
    zt = _zt()
    e, rise = 2.0, 4.0
    rx, ry = 9.6, 8.6
    cs = CrossSection([[(-ry, zt), (ry, zt), (ry, zt + e), (0.0, zt + e + rise), (-ry, zt + e)]])
    roof = xprism(cs, -rx, rx)
    cuts = [lip(-IX, IX, -IY, IY, zt, grow=lip_gap())]
    if not config.FDM:
        for x in np.arange(-rx + 2.4, rx - 0.5, 2.4):            # plank ends on the eave fascias
            for yf in (-ry, ry):
                cuts.append(box(x - 0.17, x + 0.17, yf - 0.3, yf + 0.3, zt - 0.1, zt + e + 0.6))
        for xf in (-rx, rx):                                     # gable-end boards
            for y in np.arange(-ry + 2.4, ry - 0.5, 2.4):
                cuts.append(box(xf - 0.3, xf + 0.3, y - 0.17, y + 0.17, zt - 0.1, zt + e + rise + 1))
    roof = D(roof, cuts)
    s = fdm_min(0.9, 1.1)
    sy = 7.2
    snow = xprism(CrossSection([[(-sy, _roof_top(sy, zt, e, rise) - 0.4), (sy, _roof_top(sy, zt, e, rise) - 0.4),
                                 (sy, _roof_top(sy, zt, e, rise) + s), (0.0, zt + e + rise + s),
                                 (-sy, _roof_top(sy, zt, e, rise) + s)]]), -8.4, 8.4)
    lumps = []
    rr = s * 0.75
    for yo in (-sy, sy):                                        # rounded snow edge along both eaves
        zr = _roof_top(sy, zt, e, rise) + s - rr
        lumps.append(rod((-8.4, yo, zr), (8.4, yo, zr), rr, config.seg(20)))
    for xo in (-8.4, 8.4):                                      # and down both verges
        lumps.append(rod((xo, -sy, _roof_top(sy, zt, e, rise) + s - rr), (xo, 0.0, zt + e + rise + s - rr), rr, config.seg(20)))
        lumps.append(rod((xo, sy, _roof_top(sy, zt, e, rise) + s - rr), (xo, 0.0, zt + e + rise + s - rr), rr, config.seg(20)))
        lumps.append(Manifold.sphere(rr, config.seg(20)).translate((xo, 0.0, zt + e + rise + s - rr)))
    beta = math.degrees(math.atan2(rise, ry))
    # ridge pole: its ends stand out of both gables under the snow
    lumps.append(rod((-rx - 0.8, 0.0, zt + e + rise - 0.6), (rx + 0.8, 0.0, zt + e + rise - 0.6), fdm_pick(0.9, 1.0), config.seg(24)))
    for x, yo, a, b in ((-5.5, -1.6, 2.4, 1.4), (-1.0, 1.8, 2.8, 1.3), (3.6, -1.2, 2.2, 1.2), (6.4, 2.2, 1.6, 1.1),
                        (-6.8, 4.2, 1.8, 1.2), (-2.6, -4.6, 2.2, 1.3), (1.8, 5.0, 2.0, 1.1), (5.6, -4.8, 1.9, 1.2)):
        zc = _roof_top(yo, zt, e, rise) + s - 0.2
        tilt = beta if yo > 0 else -beta
        lumps.append(Manifold.sphere(1.0, config.seg(32)).scale((a, b, 0.6)).rotate((tilt, 0, 0)).translate((x, yo, zc)))
    return U([roof, snow] + lumps)


def _cache_base(rng):
    keep = U([cyl(sx * PX, sy * PY, 0, PR + 2.8, 40, config.seg(32)) for sx in (-1, 1) for sy in (-1, 1)]
             + [box(-4.0, 4.0, -12.5, -3.0, 0, 40)])
    parts = [snow_plate(H, rng, keep, drifts=2, rocks=1)]
    for sx in (-1, 1):
        for sy in (-1, 1):
            x, y = sx * PX, sy * PY
            parts.append(round_pile(x, y, SP - 0.4, ZP, PR, rng, pin=True))
            parts.append(lashing(x, y, ZP - 4.0, PR * 1.02, turns=2))
            # snow drift on the windward (+Y) side of each foot
            parts.append(_drift(x, y + 0.6, SP - 0.1, 2.2, 1.6, fdm_pick(1.2, 1.3), 90.0))
            parts.append(snow_cap(x, y, SP - 0.1, PR + 1.0, PR + 1.0, 0.9))
    br = config.r_haft(0.55)
    for sx in (-1, 1):                                          # side braces (one diagonal each side)
        parts.append(rod((sx * PX, -PY, SP + 3.0), (sx * PX, PY, ZP - 3.5), br, config.seg(12)))
    parts.append(rod((-PX, PY, SP + 3.0), (PX, PY, ZP - 3.5), br, config.seg(12)))
    zc = ZP - 1.2
    parts.append(rod((-PX - 0.5, -PY, zc), (PX + 0.5, -PY, zc), 0.7, config.seg(16)))
    p1 = (0.0, -PY - 0.7 - 0.65 + 0.3, zc - 0.4)
    parts.append(ladder((0.0, -11.2, SP + 0.1), p1, 5.0, rungs=5, extend=0.8))
    parts.append(_drift(0.0, -11.4, SP - 0.1, 3.4, 1.2, 1.0, 0.0))
    parts += [_fox(-2.0, 2.4, rot=20.0), _bone(2.0, 8.2, rot=25.0)]          # detail pass
    return U(parts) ^ box(-H, H, -H, H, 0, 200)


# ------------------------------------------------------------------ detail pass (meat cache)
def _fox(x, y, rot=0.0):
    """Arctic fox crouched in the snow under the cache, nose up toward it: a low body, a raised head with a
    pointed snout and two ear points, folded legs as low lumps and a thick tail curled round its feet.
    About 7 mm long, facing rot degrees from +X; one size up in FDM."""
    sg = config.seg(18)
    body = Manifold.sphere(1.0, sg).scale((2.2, 1.15, 1.1)).translate((0, 0, SP + 0.9))
    chest = Manifold.sphere(1.0, sg).scale((1.1, 1.0, 1.2)).translate((1.7, 0, SP + 1.4))
    head = Manifold.sphere(1.0, sg).scale((0.95, 0.85, 0.8)).translate((2.6, 0, SP + 2.7))
    snout = Manifold.batch_hull([Manifold.sphere(0.5, 10).translate((3.2, 0, SP + 2.8)),
                                 Manifold.sphere(fdm_pick(0.22, 0.4), 8).translate((4.0, 0, SP + 3.1))])
    ear_r = fdm_pick(0.22, 0.4)
    ears = [Manifold.batch_hull([Manifold.sphere(0.4, 8).translate((2.4, s_ * 0.45, SP + 3.2)),
                                 Manifold.sphere(ear_r, 8).translate((2.3, s_ * 0.6, SP + 4.1))]) for s_ in (-1, 1)]
    paws = [Manifold.sphere(1.0, 10).scale((0.7, 0.45, 0.4)).translate((xx, s_ * 0.8, SP + 0.3)) for xx in (2.0, -1.4) for s_ in (-1, 1)]
    tail = []
    pts = [(-2.0, 0.0, SP + 1.0), (-2.9, 0.9, SP + 0.8), (-2.4, 2.0, SP + 0.6), (-0.8, 2.2, SP + 0.6), (0.8, 1.7, SP + 0.6)]
    rs = [0.8, 0.9, 0.85, 0.7, 0.5]
    for (a, ra), (b, rb) in zip(zip(pts[:-1], rs[:-1]), zip(pts[1:], rs[1:])):
        tail.append(Manifold.batch_hull([Manifold.sphere(ra, 12).translate(a), Manifold.sphere(rb, 12).translate(b)]))
    k = fdm_pick(1.0, 1.2)
    m = U([body, chest, head, snout] + ears + paws + tail).translate((0, 0, -SP)).scale((k, k, k)).translate((0, 0, SP - 0.15))
    return m.rotate((0, 0, rot)).translate((x, y, 0))


def _bone(x, y, rot=0.0):
    """Gnawed long bone lying in the snow: a shaft with knobbed ends."""
    r = fdm_pick(0.45, 0.6)
    parts = [rod((-1.9, 0, SP + r - 0.2), (1.9, 0, SP + r - 0.2), r, 10)]
    for xe in (-2.0, 2.0):
        for dy in (-0.45, 0.45):
            parts.append(Manifold.sphere(r + 0.2, 10).translate((xe, dy, SP + r - 0.1)))
    return U(parts).rotate((0, 0, rot)).translate((x, y, 0))


def meat_cache(seed=194):
    rng = np.random.default_rng(seed)
    base = _cache_base(rng)
    return {"base": base, "cache": _cache_box(rng), "roof": _cache_roof(rng)}


# ================================================================== #195 Fish Drying Racks
XP = (-19.05, -6.35, 6.35, 19.05)    # post x positions: 12.7 mm pitch, quarter-square offset
RR = 0.8                             # rail radius
ZR = (SP + 5.0, SP + 13.5, SP + 22.0)  # rail centre heights (low, middle, top)
XE = G - 0.15                        # rail ends


def _ft():
    return fdm_pick(0.9, 1.2)


def _split_half(xc, side, zt, zb):
    """One half of a split fish hanging on side (+1 / -1 in Y) from the rail at zt to the rail at zb
    (rail centres), touching both rails: a thin tapered slab with a raised backbone."""
    t = _ft()
    y0 = side * (RR + t / 2 - 0.2)
    s = Manifold.sphere(1.0, config.seg(16))
    L = zt - zb
    prof = ((0.0, 0.5), (0.18, 1.05), (0.5, 1.25), (0.82, 1.0), (1.0, 0.75))
    body = Manifold.batch_hull([s.scale((hw, t / 2, 0.6)).translate((xc, y0, zt - f * L)) for f, hw in prof])
    yo = y0 + side * (t / 2 - 0.05)
    spine = flat_rod((xc, yo, zt - 1.6), (xc, yo, zb + 1.4), fdm_pick(0.35, 0.55), fdm_pick(0.25, 0.4), (0, side, 0))
    return U([body, spine])


def _hung_fish(xc, zt, zb):
    t = fdm_pick(0.8, 1.1)
    s = Manifold.sphere(1.0, config.seg(12)).scale((0.4, t / 2, 0.4))
    zf = zt + RR - 0.3
    tail = Manifold.batch_hull([s.translate((xc, 0, zf)), s.translate((xc - 1.0, 0, zf + 1.4)), s.translate((xc + 1.0, 0, zf + 1.4))])
    return U([_split_half(xc, -1, zt, zb), _split_half(xc, 1, zt, zb), tail])


def _fish_xs():
    """Fish positions along the rails: three per bay at 3.0 mm pitch and one in each end bay, all at
    least 2.9 mm clear of every post, symmetric about the centre."""
    xs = [-22.9, 22.9]                                           # one in each end bay
    for a, b in zip(XP[:-1], XP[1:]):
        c = (a + b) / 2
        xs += [c - 3.0, c, c + 3.0]
    return sorted(xs)


def _rect_snow_plate(hx, hy, rng, keep, drifts=5):
    parts = [bevel_plate(-hx, hx, -hy, hy, SP, 0.6)]
    for _ in range(drifts):
        a, b, c = rng.uniform(4, 7), rng.uniform(2.0, 3.0), rng.uniform(0.8, 1.3)
        for _t in range(100):
            x = rng.uniform(-hx + 1.0 + a, hx - 1.0 - a)
            y = rng.uniform(-hy + 1.0 + b, hy - 1.0 - b)
            m = Manifold.sphere(1, config.seg(32)).scale((a, b, c)).rotate((0, 0, rng.uniform(-20, 20))).translate((x, y, SP - 0.2))
            if (m ^ keep).is_empty():
                parts.append(m)
                break
    return U(parts)


def _gut_block(x, y, rng):
    """Log-round gutting block with a knife and a fish lying on top."""
    r, h = 2.8, 3.2
    blk = cyl(x, y, SP - 0.2, r, h + 0.2, config.seg(32))
    zt = SP + h
    parts = [blk]
    if not config.FDM:
        parts = [D(blk, [cyl(x, y, zt - 0.25, r - 0.6, 0.5, config.seg(32)) - cyl(x, y, zt - 1, r - 0.95, 2, config.seg(32))])]
    bt = fdm_pick(0.7, 1.1)
    s = Manifold.sphere(1.0, config.seg(16))
    blade = Manifold.batch_hull([s.scale((0.6, 0.6, bt / 2)).translate((0.0, 0, 0)), s.scale((0.6, 0.35, bt / 2)).translate((3.2, -0.25, 0)),
                                 s.scale((0.3, 0.3, bt / 2)).translate((4.2, 0.2, 0))])
    rh = fdm_pick(0.55, 0.6)
    handle = rod((-3.0, 0, 0), (0.2, 0, 0), rh, config.seg(12))
    knife = U([blade.translate((0, 0, bt / 2 - 0.1)), handle.translate((0, 0, rh - 0.1))])
    parts.append(knife.rotate((0, 0, 35.0)).translate((x - 1.0, y - 1.2, zt)))
    parts.append(lying_fish(x + 0.4, y + 1.0, zt, -15.0, L=4.6))
    return U(parts)


def fish_racks(seed=195):
    rng = np.random.default_rng(seed)
    hx, hy = G, H
    keep = U([box(-hx, hx, -2.5, 2.5, 0, 40)] + [box(x - 2.0, x + 2.0, -hy, hy, 0, 40) for x in XP]
             + [cyl(-12.0, -7.5, 0, 3.6, 40, config.seg(24)), cyl(12.5, -7.5, 0, 4.0, 40, config.seg(24))])
    parts = [_rect_snow_plate(hx, hy, rng, keep)]
    zt = ZR[2]
    pr = 1.3
    br = config.r_haft(0.6)
    for x in XP:
        parts.append(round_pile(x, 0.0, SP - 0.4, zt - RR + 0.2, pr, rng, pin=False))
        for sy in (-1, 1):                                       # fork prongs either side of the top rail
            parts.append(rod((x, 0.0, zt - RR - 0.6), (x, sy * 1.7, zt + 2.2), fdm_pick(0.5, 0.55), config.seg(12)))
            # raking props from the ground up to the middle rail
            parts.append(rod((x, sy * 8.6, SP - 0.3), (x, sy * 0.6, ZR[1] - 1.2), br, config.seg(12)))
            parts.append(_drift(x, sy * 8.4, SP - 0.1, 1.6, 1.3, 1.0, 90.0))
        for z in ZR[:2]:
            parts.append(lashing(x, 0.0, z - 0.9, pr * 1.02, turns=2))
        parts.append(_drift(x, 0.9, SP - 0.1, 2.6, 1.8, fdm_pick(1.3, 1.4), 90.0))   # windward drift at the foot
        parts.append(snow_cap(x, 0.0, SP - 0.1, pr + 1.1, pr + 1.1, 1.0))
    for z in ZR:
        parts.append(rod((-XE, 0.0, z), (XE, 0.0, z), RR, config.seg(16)))
    for x in _fish_xs():
        parts.append(_hung_fish(x, ZR[2], ZR[1]))
        parts.append(_hung_fish(x + 0.0, ZR[1], ZR[0]))
    # basket of fish and the gutting block in front
    parts.append(basket(-12.0, -7.5, SP - 0.1, r=3.0, h=2.6, fill=False))
    parts.append(cyl(-12.0, -7.5, SP, 3.0 - fdm_pick(0.6, 1.0) + 0.05, 1.4, config.seg(32)))   # catch filling the basket
    for i, (dx, dy, yaw) in enumerate(((-0.5, -0.6, 20.0), (0.5, 0.7, 200.0))):
        parts.append(lying_fish(-12.0 + dx, -7.5 + dy, SP + 1.3 + i * 0.5, yaw, L=4.4))
    parts.append(_gut_block(12.5, -7.5, rng))
    return {"base": U(parts) ^ box(-hx, hx, -hy, hy, 0, 200)}


# ================================================================== #196 Ice-Fishing Shelter
HC = (-1.2, -4.2)          # fishing hole centre
HR = 3.0                   # hole radius
WC, WR = (0.0, -1.5), 9.8  # windbreak arc centre and radius


def _ice_plate(rng):
    plate = bevel_plate(-H, H, -H, H, SP, 0.6)
    dep = fdm_pick(1.2, 0.9)
    cuts = [cyl(HC[0], HC[1], SP - dep, HR, dep + 1, config.seg(48))]
    if not config.FDM:
        cr = 0.25
        for x0, y0, a0 in ((-9.0, -9.0, 20.0), (5.0, -10.5, 120.0), (-10.5, 2.0, -40.0), (8.5, -4.0, 200.0)):
            p = np.array([x0, y0])
            a = a0
            for _ in range(3):
                a += rng.uniform(-35, 35)
                q = p + rng.uniform(2.0, 3.5) * np.array([math.cos(math.radians(a)), math.sin(math.radians(a))])
                if max(abs(q)) > H - 1.2 or np.hypot(q[0] - HC[0], q[1] - HC[1]) < HR + 1.5:
                    break
                cuts.append(rod((p[0], p[1], SP), (q[0], q[1], SP), cr, config.seg(8)))
                cuts.append(Manifold.sphere(cr, config.seg(8)).translate((q[0], q[1], SP)))
                p = q
    return D(plate, cuts)


def _hole_rim(rng):
    """Slush rim and chopped ice chunks round the fishing hole."""
    rw = fdm_pick(0.7, 1.0)
    ring = cyl(HC[0], HC[1], SP - 0.2, HR + rw, 0.2 + fdm_pick(0.5, 0.7), config.seg(48)) - cyl(HC[0], HC[1], SP - 2, HR, 4, config.seg(48))
    parts = [ring]
    for k in range(9):
        a = 2 * math.pi * (k + rng.uniform(-0.25, 0.25)) / 9
        if abs(math.degrees(a) - 45) < 25:
            continue                                            # leave the line side clear
        rr = HR + rw + rng.uniform(0.4, 0.9)
        sz = rng.uniform(0.7, 1.1)
        ch = box(-sz, sz, -sz * 0.8, sz * 0.8, 0, sz * 1.1).rotate((0, 0, float(rng.uniform(0, 90)))).rotate((float(rng.uniform(-12, 12)), 0, 0))
        parts.append(ch.translate((HC[0] + rr * math.cos(a), HC[1] + rr * math.sin(a), SP - 0.3)))
    return U(parts)


def _windbreak():
    cx, cy = WC
    parts = []
    bl, bt, bh = 4.2, TW, 2.2
    pitch = 4.0 / WR
    for k in range(4):
        z0 = SP - 0.2 + k * 2.0
        a0, a1 = 15.0 + 9.0 * k, 165.0 - 9.0 * k
        n = int((math.radians(a1 - a0)) / pitch)
        off = 0.5 * (k % 2)
        for j in range(n + 1):
            a = math.radians(a0) + pitch * (j + off)
            if math.degrees(a) > a1 + 0.1:
                continue
            x, y = cx + WR * math.cos(a), cy + WR * math.sin(a)
            b = box(-bl / 2, bl / 2, -bt / 2, bt / 2, z0, z0 + bh).rotate((0, 0, math.degrees(a) + 90)).translate((x, y, 0))
            parts.append(b)
            if k == 3 or math.degrees(a) < a0 + 6 or math.degrees(a) > a1 - 6:
                parts.append(_drift(x, y, z0 + bh - 0.1, 1.9, 1.0, fdm_pick(0.5, 0.6), math.degrees(a) + 90))
    # windward drifts banked against the outside of the arc
    for ad, a_, h in ((52.0, 3.8, 1.8), (90.0, 4.6, 2.4), (126.0, 3.8, 2.0)):
        a = math.radians(ad)
        x, y = cx + (WR + 1.2) * math.cos(a), cy + (WR + 1.2) * math.sin(a)
        parts.append(_drift(x, y, SP - 0.1, a_, 2.2, h, ad + 90.0))
    return U(parts)


def _stool(x, y):
    zt = SP + 5.0
    st = fdm_pick(0.9, 1.1)
    seat = cyl(x, y, zt - st, 2.4, st, config.seg(32))
    cone = cyl(x, y, zt - st - 1.4, 1.0, 1.41, config.seg(32), r2=2.4)        # 45-degree underside
    lr = config.r_haft(0.45)
    legs = []
    for k in range(3):
        a = math.radians(90 + 120 * k)
        legs.append(rod((x + 0.6 * math.cos(a), y + 0.6 * math.sin(a), zt - st - 1.2),
                        (x + 2.1 * math.cos(a), y + 2.1 * math.sin(a), SP - 0.2), lr, config.seg(12)))
    return U([seat, cone] + legs)


def _jig_rig():
    """Jigging stick resting on a forked prop, line down into the hole."""
    butt = np.array([3.2, -0.6, SP + 0.45])
    tip = np.array([HC[0] + 0.3, HC[1] + 0.3, SP + 6.6])
    sr = config.r_haft(0.5)
    parts = [rod(butt, tip, sr, config.seg(12))]
    pp = butt + (tip - butt) * 0.55
    prop_r = config.r_haft(0.5)
    parts.append(rod((pp[0], pp[1], SP - 0.2), (pp[0], pp[1], pp[2] - 0.6), prop_r, config.seg(12)))
    for s in (-1, 1):
        parts.append(rod((pp[0], pp[1], pp[2] - 0.8), (pp[0] + s * 0.9, pp[1] + s * 0.9, pp[2] + 0.9), fdm_pick(0.4, 0.5), config.seg(10)))
    lr = fdm_pick(0.35, 0.5)
    dep = fdm_pick(1.2, 0.9)
    parts.append(rod((tip[0], tip[1], tip[2]), (tip[0], tip[1], SP - dep - 0.05), lr, config.seg(10)))
    parts.append(Manifold.sphere(fdm_pick(0.55, 0.65), config.seg(12)).translate((tip[0], tip[1], tip[2])))
    return U(parts)


def ice_shelter(seed=196):
    rng = np.random.default_rng(seed)
    parts = [_ice_plate(rng), _hole_rim(rng), _windbreak(), _stool(4.4, 2.0), _jig_rig()]
    # snow patches on the ice, out of the shelter's lee
    for x, y, a, b, yaw in ((-9.5, -9.5, 2.6, 1.5, 30.0), (9.2, -10.2, 2.2, 1.3, -20.0), (-10.4, -2.5, 1.6, 1.2, 80.0)):
        parts.append(_drift(x, y, SP - 0.1, a, b, fdm_pick(0.7, 1.1), yaw))
    for x, y, yaw, L in ((-6.0, -0.4, 35.0, 5.6), (-4.8, 2.3, -150.0, 5.0), (-6.6, -3.4, 95.0, 4.6)):
        parts.append(lying_fish(x, y, SP - 0.05, yaw, L))
    return {"base": U(parts) ^ box(-H, H, -H, H, 0, 200)}


ARCTIC_STORES = {
    "arctic_meat_cache": ("Raised Meat Cache", (1, 1), meat_cache),
    "arctic_fish_racks": ("Fish Drying Racks", (2, 1), fish_racks),
    "arctic_ice_shelter": ("Ice-Fishing Shelter", (1, 1), ice_shelter),
}

meat_cache.open_view = (("roof",),)


# /// mesh_viewer
# {"path": "dnd-minis/src/village/arctic_stores.py",
#  "items": [
#   {"id": "village:arctic_fish_racks", "name": "Fish Drying Racks", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/arctic_fish_racks.jpg", "function": "fish_racks",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_ice_shelter", "name": "Ice-Fishing Shelter", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/arctic_ice_shelter.jpg", "function": "ice_shelter",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_meat_cache", "name": "Raised Meat Cache", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/arctic_meat_cache.jpg", "function": "meat_cache",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}}
#  ]}
# ///

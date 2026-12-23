"""Forest Treetop Village (#314): Lantern Market Platform (#329, `forest_lantern_market`, 3x2).

A wide market deck raised on five living-wood posts. Base: moss plate, five barked posts with buttress
roots and locating pins on their tops, a rope ladder from the plate to a cross bar lashed between the two
front posts, and under-deck clutter (two plank-grooved crates, a tied sack, a coil of rope, toadstools and
three field stones). Deck: separate print, plank deck with a living-wood branch rail on the back and both
sides (posts with gnarled knots, a gap left at each side connector), two connector pin pairs per
side edge (sockets for the Sky Bridge, each ringed by a raised leaf-ring marker), and three stalls along
the back. Every stall has a plank-grooved counter, four corner poles with locating pins, a front cross
bar hung with two lanterns, and goods: fruit and vegetables in crates with gourds and a hanging bunch of
herbs (left), five revolved jars and a handled jug (centre), rolled cloth bolts, a folded cloth pile and a
pelt draped over the counter front (right). Two crooked lantern poles at the front corners carry hanging
lanterns on curved arms and a sagging string of five small lanterns between them. Awnings: three separate
prints, one per stall, each a gable prism with 45-degree slopes, four pin sockets in its flat underside to
seat on the stall poles, four staggered rows of overlapping leaf shingles on each slope and a lashed
ridge pole.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import D, U, bevel_plate, box, cyl, cyl_x, prism, rod
from village.forest_moonwell import _leaf, _rock
from village.forest_small import _bark_trunk, _chain, _roots, toadstool
from village.stilts import PIN_H, SOCKET_EXTRA, _pin, ladder, lashing, pin_r
from village.swamp_walks import _coil, _deck, _rope

PH = 2.0                 # moss plate height (top surface)
HX, HY = 37.3, 24.6      # deck half-sizes
Z_D = 24.0               # deck underside
POSTS = [(-31.0, -18.0), (31.0, -18.0), (-31.0, 18.0), (31.0, 18.0), (0.0, 18.0)]
PIN_OFF = 6.0
CONNECTORS = [((-HX + 3.3, 0.0), 180.0), ((HX - 3.3, 0.0), 0.0)]
STALLS = (("awning_l", -24.0), ("awning_c", 0.0), ("awning_r", 24.0))
Y_C0, Y_C1 = 9.7, 16.0   # counter front (spec 10.0, widened 0.3 so the front poles bite into it) and back
H_C = 9.0                # counter height above the deck
H_POLE = 24.0
FX, FY = 3 * 25.4 / 2 - 0.05, 2 * 25.4 / 2 - 0.05


# ------------------------------------------------------------------ helpers
def _keep(x, y, r, keep_out, hx, hy):
    return all(math.hypot(x - a, y - b) > c + r for a, b, c in keep_out) and abs(x) < hx - r - 0.8 and abs(y) < hy - r - 0.8


def _plate(hx, hy, rng, keep_out):
    """Moss plate with a 45-degree top bevel, moss tufts and (resin) fallen leaves, clear of keep_out
    discs [(x, y, r)] (copy of forest_moonwell._moss_plate with separate half-widths)."""
    plate = bevel_plate(-hx, hx, -hy, hy, PH, 0.6)
    tufts, leaves = [], []
    for _ in range(900):
        x, y = rng.uniform(-hx, hx), rng.uniform(-hy, hy)
        r = float(rng.uniform(1.0, 2.2))
        if _keep(x, y, r, keep_out, hx, hy):
            tufts.append(Manifold.sphere(r, config.seg(16)).scale((1.0, 1.0, 0.45)).translate((x, y, PH - 0.1)))
        if len(tufts) >= 50:
            break
    if not config.FDM:
        for _ in range(900):
            x, y = rng.uniform(-hx, hx), rng.uniform(-hy, hy)
            if _keep(x, y, 1.8, keep_out, hx, hy):
                a = float(rng.uniform(0, 180))
                leaves.append(Manifold.sphere(1.0, config.seg(16)).scale((1.7, 0.85, 0.35)).rotate((0, 0, a))
                              .translate((x, y, PH - 0.05)))
            if len(leaves) >= 30:
                break
    return U([plate] + tufts + leaves)


def _lantern(x, y, lz, r=1.0, h=3.6, cord=2.0):
    """Hanging lantern from the hanging point lz (code block of forest_small.ranger_lookout): cord, body
    cylinder, top cone and a bottom cone narrowing downwards."""
    return U([rod((x, y, lz), (x, y, lz - cord), config.r_haft(0.4)),
              cyl(x, y, lz - cord - h, r, h, config.seg(16)),
              cyl(x, y, lz - cord - 0.1, r, 0.9, config.seg(16), r2=0.45),
              cyl(x, y, lz - cord - h - 0.6, 0.45, 0.65, config.seg(16), r2=r)])


def _sockets_down(pts, z):
    """Pin sockets cut up into a flat underside at z: radius pin_r() + 0.15, depth PIN_H + SOCKET_EXTRA,
    45-degree conical top."""
    rs = pin_r() + 0.15
    hs = PIN_H + SOCKET_EXTRA
    out = []
    for x, y in pts:
        out.append(cyl(x, y, z - 0.5, rs, hs + 0.5, config.seg(24)))
        out.append(cyl(x, y, z + hs - 0.01, rs, rs, config.seg(24), r2=0.05))
    return out


def _crate_block(x, y, z, yaw):
    """Plank crate 6 x 6 x 5 with horizontal plank grooves 0.3 mm deep."""
    core = box(-3, 3, -3, 3, 0, 5)
    g = []
    for k in range(1, 4):
        zz = 5.0 * k / 4
        g += [box(-4, 4, -3.2, -2.75, zz - 0.15, zz + 0.15), box(-4, 4, 2.75, 3.2, zz - 0.15, zz + 0.15),
              box(-3.2, -2.75, -4, 4, zz - 0.15, zz + 0.15), box(2.75, 3.2, -4, 4, zz - 0.15, zz + 0.15)]
    return D(core, g).rotate((0, 0, yaw)).translate((x, y, z))


def _sack(x, y, z):
    body = Manifold.sphere(1.0, config.seg(24)).scale((2.0, 1.5, 1.25)).translate((x, y, z + 1.0))
    neck = cyl(x, y, z + 1.9, config.r_haft(0.7), 1.2, config.seg(16))
    knot = Manifold.sphere(0.95, config.seg(16)).translate((x, y, z + 3.2))
    return U([body, neck, knot])


# ------------------------------------------------------------------ base
def _base(rng):
    def r_post(z):
        return 3.2 + 1.6 * math.exp(-(z - PH) / 3.0)

    parts = []
    for (x, y) in POSTS:
        parts.append(_bark_trunk(x, y, PH - 0.3, Z_D, r_post, rng, n_ridge=7))
        away = math.degrees(math.atan2(y, x))
        parts.append(_roots(x, y, 3.6, [away + d for d in (-60.0, -20.0, 20.0, 60.0)], rng, z_top=5.0, reach=4.0))
        parts.append(_pin(x, y, Z_D))
    # cross bar between the two front posts, lashed at both, with the rope ladder hung from it
    zbar = Z_D - 2.5
    yb = POSTS[0][1]
    parts.append(rod((POSTS[0][0], yb, zbar), (POSTS[1][0], yb, zbar), 0.95, config.seg(20)))
    for px in (POSTS[0][0], POSTS[1][0]):
        parts.append(lashing(px, yb, zbar - 1.0, 3.25, turns=2))
    parts.append(ladder((22.0, -24.0, PH - 0.2), (22.0, yb, zbar), 6.0, rungs=8, extend=0.0))
    # under-deck dressing, everything below Z_D - 2
    parts += [_crate_block(-14.0, -5.0, PH - 0.2, 10.0), _crate_block(-6.5, -4.0, PH - 0.2, -8.0),
              _sack(8.0, -6.0, PH - 0.2), _coil(14.5, -9.0, PH - 0.2, 3.0)]
    parts += [toadstool(-23.0, -9.0, PH - 0.2, 2.4, 1.5), toadstool(-21.6, -10.6, PH - 0.2, 1.6, 1.1),
              toadstool(18.0, 5.0, PH - 0.2, 2.2, 1.4), toadstool(-12.0, 8.0, PH - 0.2, 3.0, 1.8),
              toadstool(11.5, 10.5, PH - 0.2, 1.8, 1.2)]
    parts += [_rock(-20.0, 5.0, PH - 0.3, 2.8, 2.2, 2.6, rng, yaw=20.0), _rock(4.0, 4.5, PH - 0.3, 2.4, 2.0, 2.2, rng, yaw=-35.0),
              _rock(25.0, -3.0, PH - 0.3, 2.6, 2.1, 2.4, rng, yaw=70.0)]
    keep_out = [(x, y, 9.0) for x, y in POSTS] + [(22.0, -21.0, 5.0), (-14.0, -5.0, 5.0), (-6.5, -4.0, 5.0),
                                                   (8.0, -6.0, 3.5), (14.5, -9.0, 4.0), (-23.0, -9.0, 2.5),
                                                   (-21.6, -10.6, 2.0), (18.0, 5.0, 2.5), (-12.0, 8.0, 2.8),
                                                   (11.5, 10.5, 2.2), (-20.0, 5.0, 3.6), (4.0, 4.5, 3.2),
                                                   (25.0, -3.0, 3.4)]
    plate = _plate(38.0, 25.2, rng, keep_out)
    return U([plate] + parts) ^ box(-FX, FX, -FY, FY, -1, 300)


# ------------------------------------------------------------------ deck pieces
def _rail(pts, zt, zr):
    """Living-wood branch rail through posts every ~12 mm along the plan polyline pts: posts (rod r 1.0,
    8 mm, knot sphere on top) joined by a rail rod at zr."""
    cp = 1.0
    rr = config.r_haft(0.8)
    posts = []
    for a, b in zip(pts[:-1], pts[1:]):
        a, b = np.asarray(a, float), np.asarray(b, float)
        n = max(1, int(math.ceil(np.linalg.norm(b - a) / 12.0)))
        posts += [a + (b - a) * k / n for k in range(n)]
    posts.append(np.asarray(pts[-1], float))
    out = []
    for p in posts:
        out.append(cyl(p[0], p[1], zt - 0.3, cp, 8.3, config.seg(20)))
        out.append(Manifold.sphere(1.35, config.seg(16)).scale((1.0, 1.0, 0.85)).translate((p[0], p[1], zt + 8.0)))
        out.append(Manifold.sphere(0.8, config.seg(12)).translate((p[0] + 0.55, p[1] - 0.3, zt + 8.6)))   # gnarl
    for a, b in zip(posts[:-1], posts[1:]):
        out.append(rod((a[0], a[1], zr), (b[0], b[1], zr), rr, config.seg(16)))
    return U(out)


def _ring_marker(cx, zt):
    """Raised oval leaf-ring marker round a connector pin pair: outer 7 x 17, inner 5.4 x 15.4 (FDM: 1.0 mm
    band), 0.4 mm proud of the deck top; kept back from the plank ends."""
    w = fdm_pick(0.8, 1.0)
    h = 0.5
    sg = config.seg(48)
    outer = cyl(0, 0, 0, 1.0, h, sg).scale((3.5, 8.5, 1.0))
    inner = cyl(0, 0, -1, 1.0, h + 2, sg).scale((3.5 - w, 8.5 - w, 1.0))
    ring = (outer - inner).translate((cx, 0, zt - 0.1))
    return ring ^ box(-HX + 0.7, HX - 0.7, -30, 30, zt - 1, zt + 2)


def _gourd(x, y, z, rng):
    body = Manifold.sphere(1.0, config.seg(20)).scale((1.5, 1.5, 2.2)).translate((x, y, z + 2.0))
    stalk = _chain([(x, y, z + 3.8), (x + 0.3, y, z + 4.8), (x + 0.8, y, z + 5.4)], config.r_haft(0.45), config.seg(12))
    return U([body, stalk])


def _fruit_crate(x, y, z, rng):
    """Open shallow crate 7 x 4 x 2 (wall 0.8 resin / 1.1 FDM) heaped with 8-10 spheres."""
    wl = fdm_pick(0.8, 1.1)
    shell = box(x - 3.5, x + 3.5, y - 2, y + 2, z, z + 2.0) - box(x - 3.5 + wl, x + 3.5 - wl, y - 2 + wl, y + 2 - wl, z + wl, z + 3)
    fruit = []
    lo, hi = fdm_pick(0.9, 1.1), fdm_pick(1.3, 1.4)
    for xi in (-2.25, -0.75, 0.75, 2.25):
        for yi in (-0.8, 0.8):
            r = float(rng.uniform(lo, hi))
            fruit.append(Manifold.sphere(r, config.seg(16)).translate((x + xi, y + yi, z + wl + r - 0.2)))
    for xi in (-0.8, 0.9):
        r = float(rng.uniform(lo, hi))
        fruit.append(Manifold.sphere(r, config.seg(16)).translate((x + xi, y + 0.0, z + wl + r + 0.8)))
    return U([shell] + fruit)


def _jar(x, y, z, R, h, handle=False):
    """Revolved jar or jug (solid): base, belly, shoulder, neck and a rim whose underside flares at 45 degrees."""
    rn = 0.5 * R
    rrim = rn + 0.45
    prof = [(0.0, -0.3), (0.75 * R, -0.3), (0.75 * R, 0.0), (R, 0.38 * h), (0.8 * R, 0.62 * h), (rn, 0.8 * h),
            (rn, h - 0.7), (rrim, h - 0.25), (rrim, h), (0.0, h)]
    jar = Manifold.revolve(CrossSection([prof]), config.seg(32)).translate((x, y, z))
    parts = [jar]
    if handle:
        pts = [(0.4 * R, 0.78 * h), (1.0 * R, 0.76 * h), (1.1 * R, 0.55 * h), (0.85 * R, 0.4 * h), (0.7 * R, 0.4 * h)]
        parts.append(_chain([(x + a, y, z + b) for a, b in pts], config.r_haft(0.45), config.seg(12)))
    return U(parts)


def _herbs(x, y, z):
    """Bunch of herbs hung from the bar at z: three rods fanning down 5 mm with leaf spheres."""
    out = []
    for dx, dy in ((-1.5, 0.5), (0.0, -0.4), (1.5, 0.4)):
        end = (x + dx, y + dy, z - 5.0)
        out.append(rod((x, y, z - 0.2), end, config.r_haft(0.45), config.seg(12)))
        out.append(Manifold.sphere(0.95, config.seg(16)).scale((1.0, 1.0, 0.8)).translate(end))
    return U(out)


def _stall(cx, which, zt, rng):
    """Counter, four poles, goods, front bar with lanterns for one stall."""
    ZC = zt + H_C
    cut = []
    for k in range(7):
        gx = cx - 7.8 + 2.6 * k
        cut.append(box(gx - 0.175, gx + 0.175, Y_C0 - 1, Y_C0 + 0.3, zt + 0.5, ZC - 0.5))
    parts = [D(box(cx - 9.5, cx + 9.5, Y_C0, Y_C1, zt - 0.1, ZC), cut)]
    pr = fdm_pick(1.0, 1.1)
    for sx in (-9.0, 9.0):
        for py in (9.0, 21.0):
            parts.append(cyl(cx + sx, py, zt - 0.1, pr, H_POLE + 0.1, config.seg(24)))
            parts.append(_pin(cx + sx, py, zt + H_POLE))
    zb = zt + 21.0
    parts.append(rod((cx - 9.0, 9.0, zb), (cx + 9.0, 9.0, zb), config.r_haft(0.7), config.seg(16)))
    for lx in (-4.5, 4.5):
        parts.append(_lantern(cx + lx, 9.0, zb))
    g0 = ZC - 0.2
    if which == "awning_l":
        parts.append(_fruit_crate(cx - 5.5, 13.8, g0, rng))
        parts.append(_fruit_crate(cx + 2.0, 13.8, g0, rng))
        for gx, gy in ((7.7, 11.3), (7.7, 13.9), (5.9, 12.6)):
            parts.append(_gourd(cx + gx, gy, g0, rng))
        parts.append(_herbs(cx, 9.0, zb))
    elif which == "awning_c":
        for jx, jy, R, h, hd in ((-7.2, 12.2, 1.6, 4.8, False), (-3.9, 14.2, 1.5, 5.4, False), (-0.2, 12.2, 2.0, 6.0, False),
                                 (3.6, 14.4, 1.5, 4.2, False), (6.8, 12.4, 1.8, 5.2, True)):
            parts.append(_jar(cx + jx, jy, g0, R, h, hd))
    else:
        rb = 1.6
        for yy, zz in ((11.4, g0 + rb), (14.3, g0 + rb), (12.85, g0 + rb + 2.51)):
            parts.append(cyl_x(yy, zz, rb, cx - 7.6, cx - 0.6, config.seg(24)))
        for k, (w, d, yaw) in enumerate(((6.0, 4.0, 0.0), (5.2, 3.2, 8.0), (4.0, 2.2, -6.0))):
            parts.append(box(-w / 2, w / 2, -d / 2, d / 2, 0, 0.9).rotate((0, 0, yaw)).translate((cx + 3.0, 13.8, g0 + 0.7 * k)))
        # pelt: thin plate draped over the counter front, bent by two prisms at the edge
        t = fdm_pick(1.0, 1.2)
        yf = 9.9 - t
        c = 0.7
        z0 = ZC - 0.2
        top = [(12.0, z0), (12.0, z0 + t), (yf + c, z0 + t), (yf, z0 + t - c), (yf, z0)]
        drape = [(yf, ZC - 4.8), (9.7, ZC - 5.6), (9.9, ZC - 5.6), (9.9, z0 + 0.3), (yf, z0 + 0.3)]
        parts += [prism(top, cx + 0.5, cx + 5.5), prism(drape, cx + 0.5, cx + 5.5)]
    return U(parts)


def _deck_piece(rng):
    deck, zt = _deck([(-HX, HX, -HY, HY, "x", {"x0", "x1", "y0", "y1"})], rng, z=Z_D, sockets=list(POSTS))
    # connector sockets cut down from the deck top, flat bottoms
    rs = pin_r() + 0.15
    hs = PIN_H + SOCKET_EXTRA
    cons = []
    for (cx, cy), _ang in CONNECTORS:
        for s in (-PIN_OFF, PIN_OFF):
            cons.append(cyl(cx, cy + s, zt - hs, rs, hs + 1.0, config.seg(24)))
    deck = D(deck, cons)
    rings = [_ring_marker(cx, zt) for (cx, _), _ in CONNECTORS]
    # living-wood rim on the back and both sides; 16 mm gap at each connector, 10 mm short of the front
    xe, ye = HX - 1.5, HY - 1.5
    zr = zt + 7.5
    rim = [_rail([(-xe, ye), (xe, ye)], zt, zr)]
    for s in (-1, 1):
        rim.append(_rail([(s * xe, ye), (s * xe, 9.0)], zt, zr))
        rim.append(_rail([(s * xe, -9.0), (s * xe, -HY + 10.0)], zt, zr))
    stalls = [_stall(cx, which, zt, rng) for which, cx in STALLS]
    # lantern poles at the front corners: crooked chains with a curved arm and a hanging lantern
    top_pts, lant = [], []
    for s in (-1, 1):
        x0, y0 = s * 33.5, -20.5
        pts = [(x0, y0, zt - 0.1), (x0 + 0.5 * s, y0, zt + 10.0), (x0 - 0.5 * s, y0 + 0.3, zt + 20.0), (x0 + 0.1 * s, y0, zt + 30.0)]
        top = pts[-1]
        top_pts.append(top)
        lant.append(_chain(pts, [1.2, 1.1, 1.0, config.r_haft(0.9)], config.seg(20)))
        tip = (top[0] - 2.2 * s, top[1] + 4.6, zt + 30.0)
        lant.append(_chain([top, (top[0] - 0.8 * s, top[1] + 2.2, zt + 31.2), tip], [0.9, 0.8, config.r_haft(0.6)], config.seg(16)))
        lant.append(_lantern(tip[0], tip[1], tip[2]))
    # string of five small lanterns between the two pole tops
    a, b = top_pts[0], top_pts[1]
    lant.append(_rope(a, b, 3.0, config.r_haft(0.5)))
    for k in range(1, 6):
        t = k / 6.0
        px = a[0] + (b[0] - a[0]) * t
        pz = a[2] + (b[2] - a[2]) * t - 3.0 * 4 * t * (1 - t)
        lant.append(_lantern(px, a[1], pz + 0.25, r=0.9, h=2.6, cord=2.5))
    return U([deck] + rings + rim + stalls + lant) ^ box(-FX, FX, -FY, FY, -1, 300), zt


# ------------------------------------------------------------------ awnings
def _awning(cx, z0, rng):
    """Gable prism over one stall: base y 7.5-22.5, apex y 15 at z0 + 7.5 (45-degree slopes), length
    cx +/- 11, flat bottom at z0 with four pin sockets, leaf shingles and a lashed ridge pole."""
    fas = fdm_pick(0.0, 1.1)       # FDM: 1.1 mm vertical eave face so the 45-degree eave edge is not a knife edge
    pr = [(7.5, z0), (22.5, z0), (15.0, z0 + 7.5 + fas)] if fas == 0.0 else \
        [(7.5, z0), (22.5, z0), (22.5, z0 + fas), (15.0, z0 + 7.5 + fas), (7.5, z0 + fas)]
    body = prism(pr, cx - 11.0, cx + 11.0)
    poles = [(cx + sx, py) for sx in (-9.0, 9.0) for py in (9.0, 21.0)]
    rs = pin_r() + 0.15
    boss = []
    for px, py in poles:       # pads that carry the sockets above the low eave of the slope
        boss.append(cyl(px, py, z0, rs + 1.0, 3.9, config.seg(24)))
    ridge = [rod((cx - 11.0, 15.0, z0 + 7.5 + fas), (cx + 11.0, 15.0, z0 + 7.5 + fas), 1.0, config.seg(20))]
    bh = fdm_min(0.8, 1.1)
    for dx in (-7.0, 0.0, 7.0):
        ridge.append(cyl_x(15.0, z0 + 7.5 + fas, 1.45, cx + dx - bh / 2, cx + dx + bh / 2, config.seg(24)))
    leaves = []
    s_roots = [3.2 + 2.4 * r for r in range(4)]
    n45 = math.sqrt(0.5)
    for side in (-1, 1):                   # -1 = front slope, +1 = back slope
        for r, s in enumerate(s_roots):
            x = cx - 11.0 + 1.8 + (1.25 if r % 2 else 0.0)
            while x < cx + 11.0 - 1.8:
                if all(math.hypot(x - px, (7.5 + s * n45 if side < 0 else 22.5 - s * n45) - py) > 3.0 for px, py in poles):
                    size = float(rng.uniform(2.6, 3.2))
                    yy = 7.5 + s * n45 if side < 0 else 22.5 - s * n45
                    zz = z0 + fas + s * n45
                    nrm = np.array([0.0, -side * n45, n45])
                    p = np.array([x, yy, zz]) - 0.35 * nrm
                    yaw = -90.0 if side < 0 else 90.0
                    leaves.append(_leaf(p, yaw, -45.0 if r < 2 else -45.0 + 8.0, size))
                x += 2.5
    shingles = U(leaves)
    aw = U([body] + boss + ridge + [shingles])
    aw = D(aw, _sockets_down(poles, z0))
    return aw ^ box(-FX, FX, -FY, FY, -1, 300)


# ------------------------------------------------------------------ Lantern Market Platform (#329)
def forest_lantern_market(seed=329):
    """Lantern Market Platform (3x2). Pieces: base, deck, awning_l, awning_c, awning_r."""
    rng = np.random.default_rng(seed)
    base = _base(rng)
    deck, zt = _deck_piece(rng)
    out = {"base": base, "deck": deck}
    for which, cx in STALLS:
        out[which] = _awning(cx, zt + H_POLE, rng)
    return out


forest_lantern_market.open_view = (("awning_l", "awning_c", "awning_r"), ("awning_l", "awning_c", "awning_r", "deck"))

FOREST_MARKET = {
    "forest_lantern_market": ("Lantern Market Platform", (3, 2), forest_lantern_market),
}

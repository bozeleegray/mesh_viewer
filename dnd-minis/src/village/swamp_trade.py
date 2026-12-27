"""Swamp Stilt Village (#293): Swamp Trading Post (#304, `swamp_trading_post`, 3x2).

A wattle trading hut on twelve braced log piles. The plank platform (separate print, seated on the pile-top
pins) carries the hut at the back and an open trading deck at the front: a wide serving hatch in the hut's
front wall has a sloped counter laden with goods (jars, sacks, a fish basket, a bale of pelts and a pair of
scales) under a reed shutter propped open at 45 degrees, and a sign post at the deck corner hangs a carved
sign over the water. Inside: shelves of jars along the back wall, crates and sacks. The reed-thatch roof
lifts off. On the right a floating log jetty is the boat landing, with a mooring post, a moored punt and a
ladder up to the deck. Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import G, T, D, U, box, cyl, cyl_x, cyl_y, gable_roof, on_face, prism, rod
from village.vkit_fit import make_room
from village.stilts import cross_brace, footing, handrail, ladder, lashing, plank_platform, round_pile
from village.swamp import (WATER, _jar, _ridge_bands, _sack, _wattle_house, lily_pad, punt, reeds,
                           water_plate)
from village.swamp_walks import _basket, _coil


def crate(x, y, z, sx, sy, h):
    """Plank crate standing at z: a box with corner battens and (resin) a plank seam round the sides."""
    b = fdm_min(0.6, 1.0)
    body = box(x - sx / 2, x + sx / 2, y - sy / 2, y + sy / 2, z, z + h)
    bat = [box(x + cx * sx / 2 - b, x + cx * sx / 2 + b, y + cy * sy / 2 - b, y + cy * sy / 2 + b, z, z + h)
           for cx in (-1, 1) for cy in (-1, 1)]
    bat.append(box(x - sx / 2 - 0.3, x + sx / 2 + 0.3, y - sy / 2 - 0.3, y + sy / 2 + 0.3, z + h - 0.9, z + h))
    out = U([body] + bat)
    if not config.FDM:
        zs = z + h * 0.45
        out = D(out, [box(x - sx, x + sx, y - sy, y + sy, zs - 0.17, zs + 0.17) -
                      box(x - sx / 2 + 0.3, x + sx / 2 - 0.3, y - sy / 2 + 0.3, y + sy / 2 - 0.3, z, z + h)])
    return out


def pelts(x, y, z, n, rng):
    """Bale of n folded hides stacked at z, each a rounded slab offset a little from the one below, tied
    with a cord band."""
    parts = []
    zz = z
    for k in range(n):
        dx, dy = rng.uniform(-0.4, 0.4, 2)
        parts.append(Manifold.sphere(1.0, config.seg(24)).scale((3.0, 2.2, 0.8)).translate((x + dx, y + dy, zz + 0.6))
                     ^ box(x - 5, x + 5, y - 5, y + 5, zz, zz + 1.4))
        zz += 1.1
    parts.append(box(x - 0.45, x + 0.45, y - 2.5, y + 2.5, z, zz + 0.3) ^
                 Manifold.sphere(1.0, config.seg(24)).scale((3.4, 2.6, zz - z + 1.0)).translate((x, y, z + 0.2)))
    return U(parts)


def scales(x, y, z):
    """Pair of trading scales on the counter: post, beam and two hanging pans."""
    pr = config.r_haft(0.45)
    h = 5.2
    parts = [cyl(x, y, z - 0.1, 1.2, 0.7, config.seg(20)), cyl(x, y, z, pr, h, config.seg(12)),
             rod((x - 2.6, y, z + h - 0.3), (x + 2.6, y, z + h - 0.3), pr)]
    for s in (-1, 1):
        px = x + s * 2.6
        parts.append(rod((px, y, z + h - 0.3), (px, y, z + 1.6), config.r_haft(0.35)))
        parts.append(cyl(px, y, z + 0.9, 1.25, fdm_min(0.7, 1.0), config.seg(20), r2=1.45))
    return U(parts)


def hanging_sign(x0, x1, y, z_bot, z_top):
    """Plank sign board in the XZ plane at y with a raised border and, on both faces, a carved coin and fish."""
    th = fdm_pick(1.2, 1.4)
    board = box(x0, x1, y - th / 2, y + th / 2, z_bot, z_top)
    pr = fdm_min(0.4, 0.6)
    xm, zm = (x0 + x1) / 2, (z_bot + z_top) / 2
    adds = []
    for s in (-1, 1):
        yf = y + s * th / 2
        y0, y1 = sorted((yf - s * 0.1, yf + s * pr))
        rw = fdm_pick(0.8, 1.2)
        rim = box(x0, x1, y0, y1, z_bot, z_top) - box(x0 + rw, x1 - rw, y0 - 1, y1 + 1, z_bot + rw, z_top - rw)
        coin = cyl_y(xm - 1.9, zm, 1.3, y0, y1, config.seg(24))
        fish = Manifold.batch_hull([box(xm + 0.6, xm + 0.61, y0, y1, zm - 0.3, zm + 0.3),
                                    box(xm + 1.8, xm + 2.6, y0, y1, zm - 0.9, zm + 0.9)])
        tail = Manifold.batch_hull([box(xm + 2.5, xm + 2.6, y0, y1, zm - 0.3, zm + 0.3),
                                    box(xm + 3.4, xm + 3.6, y0, y1, zm - 1.0, zm + 1.0)])
        adds += [rim, coin, fish, tail]
    if not config.FDM:  # plank seam across the board (on both faces, inside the border)
        adds = [D(U(adds), [box(x0 - 1, x1 + 1, y - 3, y + 3, zm + 2.0 - 0.17, zm + 2.0 + 0.17)])]
    return U([board] + adds)


@make_room(("post", "roof"), ("base", "post"))
def trading_post(seed=304):
    """Swamp Trading Post (3x2). Pieces: base, post, roof."""
    rng = np.random.default_rng(seed)
    pw, pd, pcx, pcy = 52.0, 40.0, -10.0, 2.0        # platform: x -36 .. 16, y -18 .. 22
    z_p = 10.0
    pr = 2.0
    xs_p = (-32.0, -18.0, -2.0, 12.0)
    ys_p = (-14.0, 2.0, 18.0)
    pile_xy = [(x, y) for y in ys_p for x in xs_p]
    joists = tuple(y - pcy for y in ys_p)
    w, d, hcx, hcy = 40.0, 20.0, -12.0, 12.0          # hut walls: x -32 .. 8, y 2 .. 22
    hw = 38.0

    # ---- base: water, piles, braces, floating jetty, mooring post, punt, ladder
    plate = water_plate(3, 2, rng, piles=[(x, y, pr) for x, y in pile_xy], bank=(31.0, 19.5, 6.5, 4.5))
    piles = [round_pile(x, y, 0.6, z_p, pr, rng) for x, y in pile_xy]
    feet = [footing(x, y, WATER, pr, rng) for x, y in pile_xy]
    braces = []
    for y in (ys_p[0], ys_p[-1]):
        for xa, xb in zip(xs_p[:-1], xs_p[1:]):
            braces.append(cross_brace((xa, y), (xb, y), 4.6, z_p - 2.0, pr))
    for x in (xs_p[0], xs_p[-1]):
        for ya, yb in zip(ys_p[:-1], ys_p[1:]):
            braces.append(cross_brace((x, ya), (x, yb), 4.6, z_p - 2.0, pr, lash=False))
    # jetty: four logs floating half-sunk, lashed to three cross poles
    lr = 1.3
    zl = WATER + 0.3                     # log axis
    jx = (19.6, 22.2, 24.8, 27.4)
    jy0, jy1 = -21.5, 13.5
    jetty = [cyl_y(x, zl, lr, jy0 + rng.uniform(-0.6, 0.6), jy1 + rng.uniform(-0.6, 0.6), config.seg(20)) for x in jx]
    cr = 0.9
    zc = zl + lr + cr - 0.4
    for y in (-19.0, -3.0, 11.0):
        jetty.append(cyl_x(y, zc, cr, jx[0] - 1.6, jx[-1] + 1.6, config.seg(16)))
        for x in jx:
            jetty.append(cyl_y(x, zl, lr + 0.4, y - 0.6, y + 0.6, config.seg(20)))   # lashing bands
    z_j = zl + lr                        # walking surface (log tops)
    mx, my = 29.6, -16.0
    moor = U([cyl(mx, my, WATER - 0.5, 1.1, 10.5, config.seg(20), r2=0.95), lashing(mx, my, WATER + 7.0, 0.95)])
    boat = punt(32.6, -4.0, WATER - 0.9, L=18.0, W=6.4, rot=90.0)
    rope = rod((mx, my, WATER + 7.4), (32.6, -12.6, WATER + 2.4), config.r_haft(0.4))
    lad = ladder((19.8, -8.0, z_j - 0.6), (17.2, -8.0, z_p + 4.6), 5.0, rungs=4)
    jprops = [crate(23.5, 6.5, z_j - 0.3, 4.6, 4.6, 4.2), _sack(20.6, 9.5, z_j - 0.3, 1.7, rng),
              _jar(26.2, 9.8, z_j - 0.3, 1.4, 3.8), _coil(23.0, -16.5, z_j - 0.2, 2.6)]
    deco = [reeds(31.0, 19.0, 8, rng, z=WATER + 1.4, spread=2.0), reeds(36.0, 12.0, 5, rng, spread=1.0, h=(6.0, 9.0)),
            reeds(-36.0, -21.0, 5, rng, spread=1.0, h=(6.0, 9.0)), reeds(-24.0, 22.5, 4, rng, spread=1.0, h=(6.0, 9.0)),
            lily_pad(-28.0, -22.0, 2.0, rng), lily_pad(-6.0, -22.0, 2.2, rng), lily_pad(8.0, -21.5, 1.8, rng),
            lily_pad(34.5, -20.0, 1.8, rng), lily_pad(-10.0, 9.0, 2.4, rng)]
    hx_, hy_ = 1.5 * G - 0.05, G - 0.05
    base = U([plate] + piles + feet + braces + jetty + [moor, boat, rope, lad] + jprops + deco) ^ \
        box(-hx_, hx_, -hy_, hy_, -1, 120)

    # ---- post: platform, hut with serving hatch and counter, deck props, rails, sign post
    plat, z_top = plank_platform(pw, pd, z_p, rng, joist_ys=joists, sockets=pile_xy, cx=pcx, cy=pcy)
    hu, hwid, hz0, hz1 = -8.0, 18.0, 9.0, 22.0        # serving hatch (hut-local u)
    walls = _wattle_house(w, d, hw, rng, (12.0, 14.0, 31.0),
                          [("left", 0.0, 15.0, 7.0, 8.0), ("right", 0.0, 15.0, 7.0, 8.0), ("back", -10.0, 15.0, 8.0, 8.0)])
    walls = D(walls, [on_face(box(hu - hwid / 2, hu + hwid / 2, -3, T + 3, hz0, hz1), "front", w, d)])
    zc_top = hz0 + 0.8                                # counter top (hut-local)
    ct = []
    # outside counter: plank top over a sloped front (underside steeper than 45 degrees)
    ct.append(prism([(0.4, 3.2), (-5.4, 9.0), (-5.4, zc_top), (0.4, zc_top)], hu - hwid / 2 - 1.5, hu + hwid / 2 + 1.5))
    ct.append(prism([(-6.0, zc_top - 0.01), (T + 0.2, zc_top - 0.01), (T + 0.2, zc_top + 0.9), (-6.0, zc_top + 0.9)],
                    hu - hwid / 2 - 2.0, hu + hwid / 2 + 2.0))
    # inside shelf under the hatch
    ct.append(prism([(T - 0.2, 5.4), (T + 3.4, 9.2), (T + 3.4, zc_top + 0.9), (T - 0.2, zc_top + 0.9)], hu - hwid / 2, hu + hwid / 2))
    # jambs and a lintel log round the hatch
    for s in (-1, 1):
        ct.append(cyl(hu + s * (hwid / 2 + 1.0), -0.5, zc_top, 1.1, hz1 - zc_top + 1.5, config.seg(20)))
    ct.append(cyl_x(-0.6, hz1 + 1.1, 1.2, hu - hwid / 2 - 2.5, hu + hwid / 2 + 2.5, config.seg(20)))
    # reed shutter hinged at the lintel, propped open at 45 degrees on two poles
    st = fdm_pick(1.2, 1.4)
    k = st / math.sqrt(2)
    a0, b0 = -0.9, hz1 + 2.2
    a1, b1 = a0 - 7.0, b0 + 7.0
    shut = prism([(a0, b0), (a1, b1), (a1 - k, b1 - k), (a0 - k, b0 - k)], hu - hwid / 2 - 0.5, hu + hwid / 2 + 0.5)
    if not config.FDM:  # reed bundles: grooves across the outer face
        shut = D(shut, [prism([(a0 + 1, b0 + 1), (a1 + 1, b1 + 1), (a1 - 0.3, b1 - 0.3), (a0 - 0.3, b0 - 0.3)],
                              u - 0.17, u + 0.17) for u in np.arange(hu - hwid / 2 + 1.5, hu + hwid / 2, 1.8)])
    ct.append(shut)
    for s in (-1, 1):
        u = hu + s * (hwid / 2 - 1.5)
        ct.append(rod((u, -5.0, zc_top + 0.8), (u, a1 + 1.6, b1 - 2.4), config.r_haft(0.55)))
    hut = U([walls, on_face(U(ct), "front", w, d)])
    # goods on the counter (hut-local: counter runs u -19 .. 3, outer half y -6 .. 0)
    zg = zc_top + 0.9
    yc = -d / 2 - 2.6
    goods = [_jar(hu - 7.5, yc, zg - 0.1, 1.3, 3.6), _jar(hu - 5.0, yc + 0.6, zg - 0.1, 1.1, 3.0),
             _sack(hu - 1.8, yc, zg - 0.1, 1.5, rng), pelts(hu + 2.6, yc + 0.4, zg - 0.1, 3, rng),
             scales(hu + 7.4, yc, zg - 0.1),
             _basket(hu - 7.0, -d / 2 + 3.6, zg - 0.1, 1.6, 2.0, 2.4, fish=3, rng=rng)]
    # interior: two shelves of jars on the back wall, crates and sacks
    ix, iy = w / 2 - T, d / 2 - T
    inner = []
    for zs in (13.0, 21.0):
        inner.append(prism([(iy + 0.2, zs - 3.6), (iy - 3.2, zs), (iy - 3.2, zs + 1.0), (iy + 0.2, zs + 1.0)], -16.0, 2.0))
        for kx, x in enumerate(np.arange(-14.5, 1.5, 3.4)):
            r_ = 1.1 if kx % 2 else 1.3
            inner.append(_jar(x, iy - 1.6, zs + 0.9, r_, 2.6 + 0.4 * (kx % 3)))
    inner += [crate(ix - 3.0, iy - 3.0, -0.1, 5.0, 5.0, 5.0), crate(ix - 3.4, iy - 3.2, 4.8, 4.0, 4.0, 3.6),
              crate(ix - 3.0, iy - 8.6, -0.1, 4.6, 4.6, 4.4),
              _sack(-ix + 2.4, iy - 2.4, -0.1, 1.9, rng), _sack(-ix + 2.4, iy - 6.4, -0.1, 1.8, rng),
              _sack(-ix + 2.3, iy - 4.4, 3.5, 1.6, rng)]
    # FDM: seat the hut 0.15 mm into the deck; the bottom wattle rods otherwise touch the deck top along lines,
    # which leaves non-manifold edges in the mesh (#508)
    hut = U([hut] + goods + inner).translate((hcx, hcy, z_top - fdm_pick(0.0, 0.15)))
    # front deck: crates and a barrel-jar by the door, rails at the sides (FDM: the third crate sits 0.4 mm back,
    # as its 1.0 mm battens would touch the rail post at (-22, -17.1))
    deck_props = [crate(-30.5, -12.0, z_top - 0.1, 5.0, 5.0, 4.6), crate(-30.0, -12.4, z_top + 4.4, 4.0, 4.0, 3.6),
                  crate(-24.6, fdm_pick(-13.4, -13.0), z_top - 0.1, 4.6, 4.0, 4.0), _sack(-31.0, -5.8, z_top - 0.1, 2.0, rng),
                  _jar(9.6, -2.6, z_top - 0.1, 1.9, 5.0), _coil(4.8, -1.4, z_top - 0.1, 2.6)]
    xl, xr, yf = pcx - pw / 2 + 0.9, pcx + pw / 2 - 0.9, pcy - pd / 2 + 0.9
    rails = [handrail([(xl, hcy - d / 2 + 0.5), (xl, yf), (-22.0, yf)], z_top, h=8.0),
             handrail([(xr, -11.0), (xr, yf), (7.0, yf)], z_top, h=8.0),
             handrail([(xr, hcy - d / 2 + 0.5), (xr, -5.0)], z_top, h=8.0)]
    # sign post at the front-right corner with an arm over the jetty and a hanging sign
    sx, sy = xr - 0.4, yf + 2.6
    ztp = z_top + 30.0
    sp = U([cyl(sx, sy, z_top - 0.2, 1.3, 30.5, config.seg(20), r2=1.1),
            rod((sx, sy, ztp - 1.0), (25.0, sy, ztp - 1.0), config.r_haft(0.8)),
            rod((sx, sy, ztp - 8.0), (sx + 5.4, sy, ztp - 1.0), config.r_haft(0.6)),
            Manifold.sphere(1.4, config.seg(20)).translate((sx, sy, ztp)),
            cyl(sx, sy, z_top - 0.1, 2.2, 1.2, config.seg(20), r2=1.4)])
    chains = [rod((x, sy, ztp - 1.0), (x, sy, ztp - 5.6), config.r_haft(0.35)) for x in (18.0, 23.0)]
    sign = hanging_sign(16.6, 24.4, sy, ztp - 12.6, ztp - 5.2)
    post = U([plat, hut, sp, sign] + chains + rails + deck_props)

    # ---- roof
    rng_r = np.random.default_rng(seed + 1)
    roof, info = gable_roof(w, d, hw, rng_r, pitch=50, kind="thatch", gable="plank", oe=3.0, og=2.2)
    roof = U([roof, _ridge_bands(info["ridge_top"], (-17.0, -8.5, 0.0, 8.5, 17.0))]).translate((hcx, hcy, z_top))
    return {"base": base, "post": post, "roof": roof}


trading_post.open_view = (("roof",),)

TRADE = {
    "swamp_trading_post": ("Swamp Trading Post", (3, 2), trading_post),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/swamp_trade.py",
#  "items": [
#   {"id": "village:swamp_trading_post", "name": "Swamp Trading Post", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/swamp_trading_post.jpg", "function": "trading_post",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}}
#  ]}
# ///

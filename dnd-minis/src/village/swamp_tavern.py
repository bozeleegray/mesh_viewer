"""Swamp Stilt Village (#293): Leaning Tavern (#311). The builder returns {piece_name: Manifold} in assembled
position and is registered in buildings.BUILDINGS.

The lean follows the Crooked Witch's Hut (swamp_witch.py): the wattle walls are sheared about the hut floor
(here towards the back-left), their top is cut to a plane tilted along the lean plus a little more slump,
and the roof is built straight and tilted as one rigid piece onto that plane, so its locating lip stays
parallel to the leaning walls. The roof is patched: plank and hide patches lie on the thatch.
Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.vkit import G, T, D, U, _slope_xf, box, cyl, cyl_x, cyl_y, gable_roof, rod
from village.vkit_fit import make_room
from village.stilts import cross_brace, footing, handrail, ladder, lashing, plank_platform, round_pile
from village.swamp import WATER, _jar, _ridge_bands, _sack, _wattle_house, lily_pad, reeds, water_plate
from village.swamp_dock import dock_punt
from village.swamp_trade import hanging_sign
from village.swamp_water import _barrel, _bottle, _cabinet, _crate, _shelf_load, _table

LEAN_X, LEAN_Y = -0.06, 0.03        # shear per mm of height: walls drift -X (left) and +Y (back)
SLUMP = -2.5                        # extra roll of the roof towards -X, degrees


def _shear(m):
    """Shear about z = 0: (x, y, z) -> (x + LEAN_X z, y + LEAN_Y z, z)."""
    return m.transform(np.array([[1.0, 0.0, LEAN_X, 0.0], [0.0, 1.0, LEAN_Y, 0.0], [0.0, 0.0, 1.0, 0.0]]))


def _seat(m, hw):
    """Place m, built with its seat plane at z = 0 about the origin, onto the sheared wall top of height
    hw: local Z along the lean direction (LEAN_X, LEAN_Y, 1) with SLUMP degrees more roll about Y, moved
    to the sheared wall-top centre (as swamp_witch._seat)."""
    phi = math.atan(LEAN_X) + math.radians(SLUMP)
    psi = math.asin(-LEAN_Y / math.sqrt(1 + LEAN_X ** 2 + LEAN_Y ** 2))
    ry = np.array([[math.cos(phi), 0, math.sin(phi)], [0, 1, 0], [-math.sin(phi), 0, math.cos(phi)]])
    rx = np.array([[1, 0, 0], [0, math.cos(psi), -math.sin(psi)], [0, math.sin(psi), math.cos(psi)]])
    o = np.array([[LEAN_X * hw], [LEAN_Y * hw], [hw]])
    return m.transform(np.hstack([ry @ rx, o]))


# ------------------------------------------------------------------ props
def _lantern(x, y, z_top, drop=1.6):
    """Hanging lantern under z_top: a cord, a hook ring, a conical cap, a glass body with four bars,
    and a base disc with a finial. About 8 mm tall below the cord."""
    sg = config.seg(20)
    zr = z_top - drop
    parts = [rod((x, y, z_top + 0.3), (x, y, zr), config.r_haft(0.4)),
             Manifold.sphere(fdm_pick(0.6, 0.7), config.seg(16)).translate((x, y, zr))]
    zc = zr - 1.7
    parts.append(cyl(x, y, zc, 1.8, 1.6, sg, r2=0.5))                       # cap
    zb = zc - 3.2
    parts.append(cyl(x, y, zb, 1.25, 3.25, sg))                             # glass
    br = config.r_haft(0.4)
    for a in (() if config.FDM else (45.0, 135.0, 225.0, 315.0)):   # FDM: no bars (0.5 mm proud ribs sample thin)
        c, s_ = math.cos(math.radians(a)), math.sin(math.radians(a))
        parts.append(cyl(x + 1.2 * c, y + 1.2 * s_, zb, br, 3.25, config.seg(12)))
    parts.append(cyl(x, y, zb - 0.75, 1.7, 0.8, sg, r2=1.6))                # base
    parts.append(cyl(x, y, zb - 1.6, 0.4, 0.9, config.seg(12), r2=1.2))     # finial (cone, 45 degrees up)
    return U(parts)


def _lantern_post(x, y, z0, h, arm, rng):
    """Post standing on z0, h tall, with an arm of length `arm` (signed, along X) at its top carrying a
    hanging lantern, a knee brace under the arm and a lashing at the joint."""
    pr = config.r_haft(0.95)
    parts = [cyl(x, y, z0 - 0.1, pr, h + 0.8, config.seg(16), r2=pr * 0.9)]
    xa = x + arm
    parts.append(rod((x - 0.6 * np.sign(arm), y, z0 + h - 0.6), (xa, y, z0 + h), config.r_haft(0.7)))
    parts.append(rod((x, y, z0 + h - 5.5), (x + arm * 0.5, y, z0 + h - 0.4), config.r_haft(0.6)))
    parts.append(lashing(x, y, z0 + h - 1.6, pr, turns=1))
    parts.append(_lantern(xa - 0.8 * np.sign(arm), y, z0 + h - 0.3))
    return U(parts)


def _mug(x, y, z):
    """Tankard standing on z: a body and (resin) a handle."""
    r = fdm_pick(0.8, 0.9)
    parts = [cyl(x, y, z - 0.05, r, 1.9, config.seg(16))]
    if not config.FDM:
        parts.append(box(x + r - 0.2, x + r + 0.7, y - 0.3, y + 0.3, z + 0.3, z + 1.6)
                     - box(x + r - 0.2, x + r + 0.2, y - 1, y + 1, z + 0.75, z + 1.15))
    return U(parts)


def _stool(x, y, z, r=1.5, h=4.4):
    """Log-round stool standing on z."""
    return cyl(x, y, z - 0.1, r * 0.9, h + 0.1, config.seg(20), r2=r)


def _bar(x0, x1, y0, y1, z, h, rng):
    """Bar counter standing on z: a plank-fronted block along Y with an overhanging top board."""
    t = fdm_pick(0.9, 1.2)
    body = box(x0, x1, y0, y1, z - 0.1, z + h - t)
    if not config.FDM:  # vertical plank seams on the customer (-X) face
        body = D(body, [box(x0 - 1, x0 + 0.3, y - 0.17, y + 0.17, z + 0.4, z + h - t - 0.4)
                        for y in np.arange(y0 + 2.4, y1 - 1.0, 2.4)])
    top = box(x0 - 0.8, x1 + 0.3, y0 - 0.8, y1, z + h - t, z + h)
    foot = box(x0 - 0.5, x0 + 0.4, y0 - 0.5, y1, z - 0.1, z + 0.9)          # kick rail
    return U([body, top, foot])


# ------------------------------------------------------------------ roof patches
def _slope_frame(w, d, hw, pitch, oe, s):
    """(O, X, Dir, N) slope frame of gable_roof's slope on side s (-1 front, +1 back)."""
    P = math.radians(pitch)
    tp = math.tan(P)
    tv = T / math.cos(P)
    Ye = d / 2 + oe
    O = np.array([0, s * Ye, hw + (d / 2 - Ye) * tp + tv])
    Dir = np.array([0, -s * math.cos(P), math.sin(P)])
    N = np.array([0, s * math.sin(P), math.cos(P)])
    return O, np.cross(Dir, N), Dir, N


def _plank_patch(frame, a0, la, e0, le, n=3):
    """Plank patch on a thatch slope: n boards running up the slope (a), from a0 for la mm, across e0 ..
    e0 + le, lying 0.9 mm proud of the thatch-row tips with board seams and nail heads (resin)."""
    b0, b1 = 0.6, 1.45 + fdm_pick(0.9, 1.1)
    p = box(a0, a0 + la, b0, b1, e0, e0 + le)
    cuts = []
    bw = le / n
    for k in range(1, n):
        cuts.append(box(a0 - 1, a0 + la + 1, b1 - 0.3, b1 + 1, e0 + k * bw - 0.17, e0 + k * bw + 0.17))
    p = D(p, cuts)
    adds = []
    if not config.FDM:
        for k in range(n):
            for aa in (a0 + 0.9, a0 + la - 0.9):
                adds.append(Manifold.sphere(0.35, 10).translate((aa, b1, e0 + (k + 0.5) * bw)))
    O, X, Dir, N = frame
    return _slope_xf(U([p] + adds), O, X, Dir, N)


def _hide_patch(frame, a, e, ra, re):
    """Oval hide patch lashed over a hole in the thatch, with (resin) stitch knots round its edge."""
    th = fdm_pick(0.9, 1.2)
    b0 = 0.9
    oval = cyl_y(0, 0, 1.0, b0, b0 + 0.6 + th, config.seg(32)).scale((ra, 1.0, re)).translate((a, 0, e))
    parts = [oval]
    if not config.FDM:
        for k in range(10):
            t = 2 * math.pi * k / 10
            parts.append(Manifold.sphere(0.4, 10).translate((a + (ra - 0.4) * math.cos(t), b0 + 0.6 + th, e + (re - 0.4) * math.sin(t))))
    O, X, Dir, N = frame
    return _slope_xf(U(parts), O, X, Dir, N)


# ------------------------------------------------------------------ Leaning Tavern (#311)
def _woodpile(x0, x1, y0, z, rows=3, r=0.95):
    """Firewood stacked against a wall: rows of split logs lying along X on z, each row set back a
    little, with log ends showing (staggered lengths)."""
    parts = []
    for row in range(rows):
        for k in range(3 - (row > 1)):
            yy = y0 + r * (1 + 2 * k) + 0.25 * row
            zz = z + r + row * (2 * r - 0.25)
            parts.append(cyl_x(yy, zz, r, x0 + 0.3 * ((row + k) % 2), x1 - 0.3 * ((row + k + 1) % 2), config.seg(10)))
    return U(parts)


def _fish(c, s=1.0):
    """A fish hanging nose-down from c: a body, a forked tail fin and a cord."""
    c = np.asarray(c, float)
    body = Manifold.sphere(1.0, config.seg(16)).scale((fdm_pick(0.45, 0.6) * s, 0.8 * s, 1.9 * s)).translate(tuple(c + (0, 0, -2.3 * s)))
    tail = [rod(tuple(c + (0, 0, -0.5 * s)), tuple(c + (0, sd * 0.7 * s, 0.3 * s)), fdm_pick(0.25, 0.4) * s) for sd in (-1, 1)]
    return U([body] + tail)


def _crab_pot(x, y, z, r=2.2, h=2.6):
    """A wicker crab pot standing on z: a round cage of hoops and staves under a domed top with a funnel mouth."""
    hr = fdm_pick(0.3, 0.6)
    parts = [cyl(x, y, z, r, 0.6, config.seg(32))]
    for zz in (0.9, 1.9):
        parts.append(cyl(x, y, z + zz, r, 0.5, config.seg(32)) - cyl(x, y, z + zz - 1, r - 2 * hr, 3, config.seg(32)))
    for a in np.linspace(0, 2 * math.pi, 9)[:-1]:
        parts.append(rod((x + (r - hr) * math.cos(a), y + (r - hr) * math.sin(a), z), (x + (r - hr) * math.cos(a), y + (r - hr) * math.sin(a), z + h), hr))
    parts.append(Manifold.sphere(1.0, config.seg(32)).scale((r, r, 1.1)).translate((x, y, z + h)) - cyl(x, y, z + h - 2, r * 2, 2, config.seg(8)))
    parts.append(cyl(x, y, z + h + 0.6, 0.8, 0.8, config.seg(16)))  # funnel mouth collar
    return U(parts)


def _frog(x, y, z, rot=0.0):
    """A frog squatting on z, facing -Y (rotated rot degrees): a squat body, a broad head with bulging eyes
    and folded hind legs."""
    p = [Manifold.sphere(1.0, config.seg(16)).scale((1.1, 1.3, 0.7)).translate((0, 0.2, 0.7)),
         Manifold.sphere(1.0, config.seg(16)).scale((0.9, 0.7, 0.55)).translate((0, -0.9, 0.95))]
    for sx in (-1, 1):
        p.append(Manifold.sphere(fdm_pick(0.32, 0.45), config.seg(12)).translate((sx * 0.5, -1.1, 1.45)))        # eyes
        p.append(Manifold.sphere(1.0, config.seg(12)).scale((0.45, 0.9, 0.4)).translate((sx * 1.0, 0.6, 0.4)))  # hind legs
    return U(p).rotate((0, 0, rot)).translate((x, y, z))


@make_room(("base", "tavern"), ("tavern", "roof"))
def swamp_tavern(seed=311):
    """Leaning Tavern (3x2): a ramshackle wattle tavern on twelve braced log piles, its walls leaning over
    towards the back-left and its patched reed-thatch roof slumped further to the left. The plank
    platform (separate print) carries the tavern and a front veranda: two lantern posts with hanging
    lanterns, a signpost with a hanging tavern sign, a barrel table with tankards and stools, a crate, a
    barrel, sacks and side handrails. Inside: a plank bar counter along the right end with tankards and
    bottles on it, two barrels and a shelf cabinet of bottles and jars behind it, three tables with
    tankards and log stools, and a beam under the eaves (leaning with the walls) hung with two lanterns
    over the tables. The roof lifts off; plank and hide patches lie on both slopes. A pole ladder
    climbs from the water and a punt is moored at the front. Detail pass: firewood stacked under the
    right front window, a string of drying fish from the left lantern post, two wicker crab pots in the
    water by the punt and a frog on a lily pad. Pieces: base, tavern, roof."""
    rng = np.random.default_rng(seed)
    pw, pd, pcy = 70.0, 45.0, 0.5
    z_p = 13.0
    pr = 2.1
    xs_p = (-29.5, -9.8, 9.8, 29.5)
    ys_p = (-17.5, 1.0, 18.0)
    pile_xy = [(x, y) for y in ys_p for x in xs_p]
    joists = tuple(y - pcy for y in ys_p)
    w, d, hw = 54.0, 26.0, 40.0
    hcx, hcy = -3.0, 7.0                    # tavern x -30 .. 24 and y -6 .. 20 at the floor (roof inside the footprint)

    # ---- base
    plate = water_plate(3, 2, rng, piles=[(x, y, pr) for x, y in pile_xy], bank=(30.0, 19.5, 8.0, 5.5))
    piles = [round_pile(x, y, 0.6, z_p, pr, rng) for x, y in pile_xy]
    feet = [footing(x, y, WATER, pr, rng) for x, y in pile_xy]
    braces = []
    for y in (ys_p[0], ys_p[-1]):
        for xa, xb in zip(xs_p[:-1], xs_p[1:]):
            braces.append(cross_brace((xa, y), (xb, y), 5.0, z_p - 3.5, pr))
    for x in (xs_p[0], xs_p[-1]):
        for ya, yb in zip(ys_p[:-1], ys_p[1:]):
            braces.append(cross_brace((x, ya), (x, yb), 5.0, z_p - 3.5, pr, lash=False))
    y_front = pcy - pd / 2
    lad_x = -20.0
    lad = ladder((lad_x, y_front - 3.0, WATER - 0.5), (lad_x, y_front - 1.5, z_p + 4.6), 7.0, rungs=5)
    boat = dock_punt(0.5, -22.4, WATER - 0.9, L=16.0, W=6.2, rot=2.0)
    deco = [reeds(31.0, 18.0, 8, rng, z=WATER + 1.5, spread=1.8), reeds(-33.0, -19.0, 6, rng, spread=1.4, h=(6.0, 9.0)),
            reeds(-33.0, 12.0, 5, rng, spread=1.4, h=(6.0, 9.0)), reeds(15.0, 22.0, 5, rng, spread=1.3, h=(6.0, 9.0)),
            lily_pad(-30.0, -23.0, 1.8, rng), lily_pad(19.0, -23.0, 2.0, rng), lily_pad(-16.0, 10.0, 2.4, rng),
            lily_pad(20.0, 9.0, 2.0, rng), lily_pad(-8.0, 22.5, 1.8, rng)]
    hx_, hy_ = 1.5 * G - 0.05, G - 0.05
    deco += [_crab_pot(13.5, -22.6, WATER - 0.4), _crab_pot(-11.5, -22.6, WATER - 0.6, r=1.9, h=2.3),
             _frog(19.0, -23.0, WATER + 0.25, rot=-30.0)]   # detail pass: crab pots by the punt, a frog on a lily pad
    base = U([plate] + piles + feet + braces + [lad, boat] + deco) ^ box(-hx_, hx_, -hy_, hy_, -1, 120)

    # ---- tavern walls (hut-local frame: floor at z = 0, centred on the tavern)
    plat, z_top = plank_platform(pw, pd, z_p, rng, joist_ys=joists, sockets=pile_xy, cx=0.0, cy=pcy)
    door = (-8.0, 14.0, 31.0)
    windows = [("front", 13.0, 15.0, 8.0, 8.0), ("front", -21.0, 15.0, 7.0, 7.0),
               ("back", -12.0, 16.0, 8.0, 7.0), ("back", 10.0, 17.0, 7.0, 7.0),
               ("left", 0.0, 15.0, 7.0, 8.0), ("right", 3.0, 21.0, 7.0, 6.0)]
    walls = _wattle_house(w, d, hw + 5.0, rng, door, windows, tex_top=hw - 4.0, mat=False)
    ix, iy = w / 2 - T, d / 2 - T
    zb = hw - 6.5                           # eaves beam with two lanterns, leaning with the walls
    eaves = [walls, cyl_x(0.5, zb, config.r_haft(0.8), -w / 2 + 1.0, w / 2 - 1.0, config.seg(16))]
    for x in (-15.0, 0.5):
        eaves.append(_lantern(x, 0.5, zb - 0.6, drop=3.0))
    leaning = _shear(U(eaves)) ^ _seat(box(-100, 100, -100, 100, -100, 0), hw)

    # bar along the right end, stores behind it
    inner = []
    bx0, bx1 = 12.5, 15.0
    inner.append(_bar(bx0, bx1, -iy + 7.0, iy - 0.2, 0.0, 10.5, rng))
    inner += [_mug(bx0 + 0.3, y, 10.5) for y in (-1.5, 2.5, 7.0)]
    inner += [_bottle(bx0 + 1.4, 0.4, 10.4, r=0.85, h=2.8), _bottle(bx0 + 1.3, 4.8, 10.4, r=0.8, h=2.6)]
    inner += [_barrel(ix - 3.6, -iy + 3.6, -0.1, 2.6, 6.0), _barrel(ix - 3.4, -iy + 9.4, -0.1, 2.4, 5.6)]
    cx0, cx1 = bx1 + 1.0, ix - 0.8
    inner.append(_cabinet(cx0, cx1, iy - 3.0, iy - 0.3, -0.1, 17.0, (6.0, 11.5)))
    for zs in (0.0, 5.9, 11.4):
        inner.append(_shelf_load(np.arange(cx0 + 1.8, cx1 - 0.8, 2.5), iy - 1.7, zs, rng))
    # tables with tankards and stools
    tables = [(-17.0, -3.0, 7.5, 6.5), (-17.5, 6.5, 7.5, 6.5), (1.0, 5.0, 8.0, 6.5)]
    for k, (tx, ty, tw, td) in enumerate(tables):
        inner.append(_table(tx - tw / 2, tx + tw / 2, ty - td / 2, ty + td / 2, -0.1, 7.0))
        inner += [_mug(tx - 1.6, ty - 0.8, 6.9), _mug(tx + 1.8, ty + 1.0, 6.9)]
        if k == 2:
            inner.append(_jar(tx - 0.2, ty + 1.6, 6.85, 1.1, 2.6))
        for sx, sy in ((-1, 0), (1, 0)):
            inner.append(_stool(tx + sx * (tw / 2 + 2.2), ty + sy, 0.0))
    inner.append(_sack(-ix + 2.6, iy - 2.6, -0.1, 1.9, rng))
    tavern = U([leaning] + inner).translate((hcx, hcy, z_top))

    # ---- veranda (absolute coordinates; deck at z_top)
    zt = z_top - 0.1
    yv = y_front + 0.9
    xr = pw / 2 - 0.9
    ver = [handrail([(xr, hcy - d / 2 + 0.5), (xr, yv), (24.0, yv)], z_top, h=8.0),
           handrail([(-xr, hcy - d / 2 + 0.5), (-xr, yv), (lad_x - 5.0, yv)], z_top, h=8.0)]
    ver.append(_lantern_post(-31.5, -17.5, zt, 24.0, 6.0, rng))
    ver.append(_lantern_post(31.5, -17.5, zt, 24.0, -6.0, rng))
    # signpost by the door with the tavern sign hanging from its arm
    spx, spy = 4.5, -18.0
    ver.append(cyl(spx, spy, zt, config.r_haft(1.0), 27.0, config.seg(16), r2=config.r_haft(0.9)))
    ver.append(rod((spx - 0.6, spy, zt + 26.0), (spx + 13.5, spy, zt + 26.4), config.r_haft(0.75)))
    ver.append(rod((spx, spy, zt + 20.0), (spx + 5.5, spy, zt + 26.0), config.r_haft(0.6)))
    ver.append(lashing(spx, spy, zt + 24.6, config.r_haft(1.0), turns=1))
    sx0, sx1 = spx + 3.0, spx + 12.0
    ver.append(hanging_sign(sx0, sx1, spy, zt + 16.0, zt + 22.5))
    for x in (sx0 + 1.0, sx1 - 1.0):
        ver.append(rod((x, spy, zt + 26.6), (x, spy, zt + 22.0), config.r_haft(0.4)))
    # barrel table with tankards, stools, stores
    btx, bty = -24.0, -13.0
    ver.append(_barrel(btx, bty, zt, 2.8, 7.0))
    ver += [_mug(btx - 0.9, bty - 0.6, zt + 7.0), _mug(btx + 1.1, bty + 0.7, zt + 7.0)]
    ver += [_stool(btx - 5.0, bty + 0.5, zt + 0.1), _stool(btx + 4.8, bty - 1.0, zt + 0.1)]
    ver += [_crate(27.5, -8.0, zt, 5.0, rot=10.0), _barrel(21.0, -8.0, zt, 2.4, 5.8), _sack(-31.0, -7.5, zt, 1.9, rng)]
    # detail pass: firewood stacked under the right front window, a string of drying fish hung from
    # the left lantern post's arm
    fyw = hcy - d / 2 - 0.2                 # outside face of the front wall at the floor
    ver.append(_woodpile(12.0, 18.0, fyw - 6.0, zt, rows=3))
    for k, xx in enumerate((-29.0, -27.6, -26.2)):
        ver.append(rod((xx, -17.5, zt + 23.8), (xx, -17.5, zt + 20.6 - 0.4 * k), config.r_haft(0.3)))  # cords
        ver.append(_fish((xx, -17.5, zt + 20.6 - 0.4 * k), s=0.9))
    tavern = U([plat, tavern] + ver)

    # ---- roof: patched gable thatch, tilted rigidly onto the slumped wall top
    rng_r = np.random.default_rng(seed + 1)
    pitch, oe = 50.0, 3.4
    roof, info = gable_roof(w, d, hw, rng_r, pitch=pitch, kind="thatch", gable="plank", oe=oe, og=2.6)
    r_top = info["ridge_top"]
    fr, bk = _slope_frame(w, d, hw, pitch, oe, -1), _slope_frame(w, d, hw, pitch, oe, 1)
    patches = [_plank_patch(fr, 3.0, 8.5, -18.0, 7.5), _plank_patch(fr, 9.0, 7.0, 10.0, 6.0, n=2),
               _hide_patch(fr, 6.5, -3.0, 3.6, 2.8),
               _plank_patch(bk, 4.0, 9.0, -6.0, 8.0), _hide_patch(bk, 11.0, 15.0, 3.0, 2.6)]
    roof = U([roof, _ridge_bands(r_top, (-20.0, -8.0, 6.0, 18.0))] + patches)
    roof = _seat(roof.translate((0, 0, -hw)), hw).translate((hcx, hcy, z_top))
    return {"base": base, "tavern": tavern, "roof": roof}


swamp_tavern.open_view = (("roof",),)
swamp_tavern.open_el = 70.0


SWAMP_TAVERN = {
    "swamp_tavern": ("Leaning Tavern", (3, 2), swamp_tavern),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/swamp_tavern.py",
#  "items": [
#   {"id": "village:swamp_tavern", "name": "Leaning Tavern", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/swamp_tavern.jpg", "function": "swamp_tavern",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}}
#  ]}
# ///

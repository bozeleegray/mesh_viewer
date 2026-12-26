"""Swamp Stilt Village (#293): Swamp Herbalist (#306), Floating Raft House (#307) and Sunken
Shrine (#308). Builders return {piece_name: Manifold} in assembled position and are registered in
buildings.BUILDINGS. Shared water base, reeds, wattle walls and interior props come from swamp.py;
piles, platforms, ladders and handrails from the #140 stilt kit (stilts.py).
Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import G, T, D, U, box, cyl, cyl_x, cyl_y, gable_roof, rod
from village.vkit_fit import make_room
from village.stilts import cross_brace, footing, handrail, ladder, lashing, plank_platform, round_pile
from village.swamp import (WATER, _hearth, _jar, _reed_mat, _ridge_bands, _sack, _wattle_house, lily_pad,
                           punt, reeds, water_plate)
from village.swamp_walks import _basket, _coil, _rope


# ------------------------------------------------------------------ small props
def _bottle(x, y, z, r=1.0, h=3.0):
    """Corked glass bottle standing at z: round body, shoulder, neck and a cork."""
    rn = fdm_pick(0.45, 0.55)
    body = cyl(x, y, z, r, h * 0.62, config.seg(20))
    shoulder = cyl(x, y, z + h * 0.62 - 0.01, r, h * 0.18, config.seg(20), r2=rn)
    neck = cyl(x, y, z + h * 0.78, rn, h * 0.22, config.seg(16))
    cork = cyl(x, y, z + h - 0.05, rn + 0.1, 0.6, config.seg(16))
    return U([body, shoulder, neck, cork])


def _herb_bundle(x, y, z_top, L, rng):
    """Bundle of herbs hung head-down to dry: a cord, a tied band and a flaring bunch of stems with
    leafy sprigs at the bottom (resin), hanging from height z_top."""
    cord = rod((x, y, z_top + 0.3), (x, y, z_top - 1.2), config.r_haft(0.35))
    band = cyl(x, y, z_top - 2.0, fdm_pick(0.8, 0.9), 0.9, config.seg(16))
    zb = z_top - 1.4 - L
    bunch = cyl(x, y, zb, 1.6, L - 0.4, config.seg(20), r2=0.6)
    if config.FDM:  # fuller, and drawn in at the bottom, so that its rim is not a sharp edge
        bunch = cyl(x, y, zb, 1.3, 0.6, config.seg(20), r2=1.8) + cyl(x, y, zb + 0.6, 1.8, L - 1.0, config.seg(20), r2=0.7)
    parts = [cord, band, bunch]
    if not config.FDM:
        for a in rng.uniform(0, 2 * math.pi, 5):
            parts.append(Manifold.sphere(0.7, 12).scale((1.0, 1.0, 1.4))
                         .translate((x + 1.3 * math.cos(a), y + 1.3 * math.sin(a), zb + rng.uniform(0.3, 1.4))))
    return U(parts)


def _mushroom_string(x, y, z_top, n=3, gap=2.3):
    """String of dried mushroom caps threaded on a cord hanging from z_top."""
    L = 1.0 + n * gap
    parts = [rod((x, y, z_top + 0.3), (x, y, z_top - L), config.r_haft(0.4))]
    for k in range(n):
        zc = z_top - 1.4 - k * gap
        cap = Manifold.sphere(1.0, config.seg(20)).scale((1.25, 1.25, 0.8)).translate((x, y, zc))
        parts.append(cap)
    return U(parts)


def _toadstool(x, y, z, h, r):
    """Toadstool growing at z: a stem and a domed cap (flat underside 45-degree flared)."""
    rs = fdm_pick(max(0.45, r * 0.35), max(0.6, r * 0.35))
    stem = cyl(x, y, z - 0.4, rs, h + 0.4, config.seg(16))
    gill = cyl(x, y, z + h - r * 0.5, rs, r * 0.5, config.seg(24), r2=r)
    cap = Manifold.sphere(1.0, config.seg(24)).scale((r, r, r * 0.65)).translate((x, y, z + h)) ^ \
        box(x - 2 * r, x + 2 * r, y - 2 * r, y + 2 * r, z + h - 0.01, z + h + 2 * r)
    return U([stem, gill, cap])


def _cabinet(x0, x1, y0, y1, z, h, shelves, back="y1"):
    """Open shelf cabinet standing at z: back panel (on side `back`), two sides and shelf boards
    at the given heights above z. Shelves are carried on the back panel and both sides."""
    t = fdm_pick(0.8, 1.1)
    parts = [box(x0, x0 + t, y0, y1, z, z + h), box(x1 - t, x1, y0, y1, z, z + h)]
    if back == "y1":
        parts.append(box(x0, x1, y1 - t, y1, z, z + h))
    else:
        parts.append(box(x0, x1, y0, y0 + t, z, z + h))
    for s in shelves:
        parts.append(box(x0, x1, y0, y1, z + s - t, z + s))
    parts.append(box(x0 - 0.3, x1 + 0.3, y0 - 0.3, y1 + 0.3, z + h, z + h + t))  # top board
    return U(parts)


def _shelf_load(xs, y, z, rng):
    """Alternating bottles and small jars along a shelf at height z, centred on y."""
    out = []
    for k, x in enumerate(xs):
        if k % 3 == 1:
            out.append(_jar(x, y, z - 0.1, 1.15, 2.8))
        else:
            out.append(_bottle(x, y, z - 0.1, r=float(rng.uniform(0.8, 1.0)), h=float(rng.uniform(2.6, 3.4))))
    return U(out)


def _mortar(x, y, z):
    """Stone mortar with a pestle leaning in it."""
    wt = fdm_pick(0.7, 1.0)
    m = cyl(x, y, z, 1.4, 1.8, config.seg(24), r2=1.7) - cyl(x, y, z + 0.7, 1.7 - wt, 2, config.seg(24))
    p = rod((x - 0.3, y, z + 0.9), (x + 1.4, y + 0.4, z + 3.6), config.r_haft(0.45))
    return U([m, p])


def _table(x0, x1, y0, y1, z, h):
    """Plank worktable standing at z with four square legs."""
    t = 1.0
    lg = fdm_pick(1.2, 1.4)
    top = box(x0, x1, y0, y1, z + h - t, z + h)
    if not config.FDM:
        top = D(top, [box(xx - 0.15, xx + 0.15, y0 - 1, y1 + 1, z + h - 0.25, z + h + 1)
                      for xx in np.arange(x0 + 1.8, x1 - 0.6, 1.8)])
    legs = [box(xx, xx + lg, yy, yy + lg, z, z + h - t + 0.01)
            for xx in (x0 + 0.4, x1 - 0.4 - lg) for yy in (y0 + 0.4, y1 - 0.4 - lg)]
    return U([top] + legs)


def _crate(x, y, z, s, rot=0.0):
    """Plank crate of side s standing at z: a box with board seams and corner battens."""
    c = box(-s / 2, s / 2, -s / 2, s / 2, 0, s * 0.85)
    if not config.FDM:
        cuts = [box(-s, s, -s, s, zz - 0.15, zz + 0.15) - box(-s / 2 + 0.3, s / 2 - 0.3, -s / 2 + 0.3, s / 2 - 0.3, -1, s * 2)
                for zz in np.arange(s * 0.85 / 3, s * 0.85 - 0.3, s * 0.85 / 3)]
        c = D(c, cuts)
    bat = [box(sx * s / 2 - 0.6, sx * s / 2 + 0.6, sy * s / 2 - 0.6, sy * s / 2 + 0.6, 0, s * 0.85)
           for sx in (-1, 1) for sy in (-1, 1)]
    return U([c] + bat).rotate((0, 0, rot)).translate((x, y, z))


def _barrel(x, y, z, r, h):
    """Small barrel standing at z: bulging staves with two hoops."""
    body = U([cyl(x, y, z, r * 0.88, h / 2, config.seg(28), r2=r), cyl(x, y, z + h / 2, r, h / 2, config.seg(28), r2=r * 0.88)])
    hoops = [cyl(x, y, z + hh - 0.45, r * 0.95 + 0.3, 0.9, config.seg(28)) for hh in (h * 0.2, h * 0.8)]
    lid = cyl(x, y, z + h - 0.3, r * 0.8, 0.5, config.seg(28))
    return U([body, lid] + hoops)


# ------------------------------------------------------------------ Swamp Herbalist (#306)
@make_room(("base", "hut"))
def swamp_apothecary(seed=306):
    """Swamp Herbalist (2x2): a wattle hut on six braced log piles in a water base. The plank
    platform (separate print) carries the hut and an open front porch with a pole drying rack hung
    with herb bundles and strings of dried mushrooms, a shelf cabinet of corked bottles and jars
    against the front wall, a large jar and a basket by the door and a side handrail. Inside: a
    hearth with a cauldron, a worktable with a mortar and pestle and bottles, a shelf cabinet of
    bottles and jars along the back wall, a pole of drying herbs across the room and a sleeping
    mat. The reed-thatch roof lifts off. A pole ladder climbs from the water; a punt is moored at
    the front; toadstools grow on the mud bank in the back corner. Pieces: base, hut, roof."""
    rng = np.random.default_rng(seed)
    pw, pd, pcy = 40.0, 36.0, 2.0
    z_p = 14.0
    pr = 2.0
    pile_xy = [(x, y) for y in (-13.0, 17.0) for x in (-16.0, 0.0, 16.0)]
    joists = (-15.0, 0.0, 15.0)
    w, d, hcy = 28.0, 22.0, 8.0            # hut walls y -3 .. 19; porch y -16 .. -3
    hw = 40.0

    # ---- base
    plate = water_plate(2, 2, rng, piles=[(x, y, pr) for x, y in pile_xy], bank=(17.0, 19.0, 10.0, 7.0))
    piles = [round_pile(x, y, 0.6, z_p, pr, rng) for x, y in pile_xy]
    feet = [footing(x, y, WATER, pr, rng) for x, y in pile_xy]
    braces = []
    for y in (-13.0, 17.0):
        braces.append(cross_brace((-16.0, y), (0.0, y), 5.0, z_p - 3.5, pr))
        braces.append(cross_brace((0.0, y), (16.0, y), 5.0, z_p - 3.5, pr))
    for x in (-16.0, 16.0):
        braces.append(cross_brace((x, -13.0), (x, 17.0), 5.0, z_p - 3.5, pr, lash=False))
    y_front = pcy - pd / 2
    lad_x = -10.0
    lad = ladder((lad_x, y_front - 5.5, WATER - 0.5), (lad_x, y_front - 1.5, z_p + 4.6), 7.0, rungs=5)
    boat = punt(10.0, -21.0, WATER - 0.9, rot=3.0)
    zb = WATER + 2.0                       # mud bank top (approx.)
    shrooms = [_toadstool(14.5, 19.5, zb, 2.6, 1.6), _toadstool(17.0, 21.0, zb - 0.2, 1.8, 1.1),
               _toadstool(20.5, 18.0, zb - 0.3, 2.2, 1.3), _toadstool(12.5, 21.5, zb - 0.6, 1.5, 0.9)]
    deco = [reeds(21.5, 15.0, 7, rng, z=WATER + 1.2, spread=1.5), reeds(8.0, 21.0, 5, rng, z=WATER + 0.5, spread=1.5, h=(6.0, 9.0)),
            reeds(-21.0, -19.0, 7, rng, spread=1.5, h=(6.0, 9.0)), reeds(-21.0, 5.0, 5, rng, spread=1.5, h=(6.0, 9.0)),
            lily_pad(-16.0, -21.5, 2.2, rng), lily_pad(-6.5, 8.0, 2.4, rng), lily_pad(-8.0, 21.5, 2.0, rng),
            lily_pad(4.0, -21.0, 1.8, rng)]
    hx_, hy_ = G - 0.05, G - 0.05
    base = U([plate] + piles + feet + braces + [lad, boat] + shrooms + deco) ^ box(-hx_, hx_, -hy_, hy_, -1, 100)

    # ---- hut on the platform
    plat, z_top = plank_platform(pw, pd, z_p, rng, joist_ys=joists, sockets=pile_xy, cx=0.0, cy=pcy)
    door = (-7.0, 13.0, 31.0)
    windows = [("right", 0.0, 15.0, 8.0, 8.0), ("left", -2.0, 15.0, 8.0, 8.0), ("back", 6.0, 16.0, 8.0, 7.0)]
    walls = _wattle_house(w, d, hw, rng, door, windows)
    ix, iy = w / 2 - T, d / 2 - T
    inner = [_hearth(-4.0, 1.0, 3.2, 9, pot=True)]
    # back-wall cabinet of bottles and jars (clear of the back window at x 2 .. 10)
    cx0, cx1 = -ix + 0.3, 0.5
    inner.append(_cabinet(cx0, cx1, iy - 3.4, iy - 0.05, -0.1, 19.0, (6.5, 12.5)))
    for zs in (0.0, 6.4, 12.4):
        inner.append(_shelf_load(np.arange(cx0 + 2.0, cx1 - 1.2, 2.6), iy - 1.8, zs, rng))
    # worktable on the right with mortar, pestle and bottles
    tx0, tx1, ty0, ty1 = ix - 6.5, ix - 0.3, -iy + 1.0, -iy + 10.0
    inner.append(_table(tx0, tx1, ty0, ty1, -0.1, 9.0))
    inner += [_mortar(tx0 + 2.2, ty0 + 2.6, 8.9), _bottle(tx1 - 1.6, ty0 + 2.0, 8.9), _bottle(tx1 - 1.8, ty0 + 5.0, 8.9, r=0.8, h=2.6),
              _jar(tx0 + 2.0, ty1 - 2.0, 8.8, 1.2, 2.8)]
    # sleeping mat along the left wall (in front of the cabinet), pillow
    inner.append(_reed_mat(-ix + 0.2, -ix + 6.0, -iy + 0.4, -iy + 7.0 + 2.0))
    inner.append(Manifold.sphere(1.0, config.seg(24)).scale((2.2, 1.6, 1.0)).translate((-ix + 3.1, -iy + 7.4, 0.9)))
    # pole of drying herbs across the room under the eaves
    zp = hw - 6.5
    inner.append(cyl_x(4.0, zp, config.r_haft(0.6), -w / 2 + 1.0, w / 2 - 1.0, config.seg(16)))
    for k, x in enumerate(np.arange(-ix + 2.0, ix - 1.5, 3.0)):
        inner.append(_herb_bundle(x, 4.0, zp, 4.5, rng) if k % 2 == 0 else _mushroom_string(x, 4.0, zp, n=2))
    hut = U([walls] + inner).translate((0, hcy, z_top))

    # ---- porch dressing (absolute coordinates; deck at z_top)
    yw = hcy - d / 2                       # front wall outer face (y = -3)
    porch = []
    # drying rack: two posts and a cross pole, hung with herb bundles and mushroom strings
    ry = -12.5
    rx0, rx1 = 1.5, 17.0
    rh = 22.0
    pr_ = config.r_haft(0.8)
    for x in (rx0, rx1):
        porch.append(cyl(x, ry, z_top - 0.3, pr_, rh + 1.5, config.seg(16)))
        porch.append(lashing(x, ry, z_top + rh - 1.2, pr_, turns=1))
    porch.append(cyl_x(ry, z_top + rh, config.r_haft(0.65), rx0 - 1.5, rx1 + 1.5, config.seg(16)))
    for k, x in enumerate(np.arange(rx0 + 2.2, rx1 - 1.0, 2.2)):
        if k % 2 == 0:
            porch.append(_herb_bundle(x, ry, z_top + rh, float(rng.uniform(4.5, 6.0)), rng))
        else:
            porch.append(_mushroom_string(x, ry, z_top + rh, n=3))
    # shelf cabinet of bottles and jars against the front wall, right of the door
    sx0, sx1 = 2.6, 11.2
    porch.append(_cabinet(sx0, sx1, yw - 3.6, yw - 0.05, z_top - 0.1, 15.0, (5.5,), back="y1"))
    porch.append(_shelf_load(np.arange(sx0 + 1.6, sx1 - 0.8, 2.5), yw - 1.9, z_top + 0.7, rng))
    porch.append(_shelf_load(np.arange(sx0 + 1.6, sx1 - 0.8, 2.5), yw - 1.9, z_top + 5.4, rng))
    # by the door: a big jar and a basket of mushrooms
    porch.append(_jar(-16.5, yw - 3.0, z_top - 0.1, 2.0, 5.0))
    bk = _basket(-16.0, -12.0, z_top - 0.1, 2.0, 2.6, 3.4)
    caps = [Manifold.sphere(1.0, config.seg(16)).scale((1.0, 1.0, 0.65)).translate((-16.0 + dx, -12.0 + dy, z_top + 1.4))
            for dx, dy in ((-0.8, -0.5), (0.8, 0.2), (0.0, 0.9))]
    porch += [bk] + caps
    # side handrail on the right
    porch.append(handrail([(pw / 2 - 0.9, yw - 0.5), (pw / 2 - 0.9, y_front + 0.9)], z_top, h=8.0))
    hut = U([plat, hut] + porch)

    # ---- roof
    rng_r = np.random.default_rng(seed + 1)
    roof, info = gable_roof(w, d, hw, rng_r, pitch=52, kind="thatch", gable="plank", oe=3.4, og=2.4)
    roof = U([roof, _ridge_bands(info["ridge_top"], (-11.0, -4.0, 4.0, 11.0))]).translate((0, hcy, z_top))
    return {"base": base, "hut": hut, "roof": roof}


swamp_apothecary.open_view = (("roof",),)
swamp_apothecary.open_el = 70.0


# ------------------------------------------------------------------ Floating Raft House (#307)
def _raft_log(x0, x1, y, z, r, rng):
    """Raft log along X from x0 to x1, axis at height z, with sawn ends and (resin) ring cracks."""
    log = cyl_x(y, z, r, x0, x1, config.seg(24))
    if config.FDM:
        return log
    cuts = []
    for _ in range(2):
        xc = rng.uniform(x0 + 3, x1 - 3)
        cuts.append(cyl_x(y, z, r + 1, xc - 0.17, xc + 0.17, config.seg(24)) - cyl_x(y, z, r - 0.3, xc - 1, xc + 1, config.seg(24)))
    return D(log, cuts)


@make_room(("base", "roof"))
def raft_house(seed=307):
    """Floating Raft House (2x2): a wattle cabin on a raft of nine lashed logs floating in a water
    base. Two cross logs bind the raft at the bow and stern with rope lashings; a split-plank deck
    covers the middle. At the stern a steering oar rests in a forked crutch post, its blade in the
    water; a punting pole lies along the deck on two pegs. A mooring stake stands in the water with
    a rope to the bow. The open front deck holds a sand-box cook fire with a pot, a barrel, a crate
    and a rope coil. The cabin has a doorway with a rolled reed mat, barred windows and, inside, a
    small hearth, a sleeping mat, a jar and a sack. The reed-thatch roof lifts off. Pieces: base
    (water plate, raft and cabin in one print), roof."""
    rng = np.random.default_rng(seed)
    hx_, hy_ = G - 0.05, G - 0.05
    plate = water_plate(2, 2, rng)
    # ---- raft: nine logs along X
    rcx = 2.5                               # raft centre x
    rL = 38.0
    lr = 2.1
    zl = WATER + 0.6                        # log axis height
    log_top = zl + lr
    ys = [(-4 + k) * (2 * lr - 0.15) for k in range(9)]
    logs = []
    for y in ys:
        e0, e1 = rng.uniform(-1.2, 1.2, 2)
        logs.append(_raft_log(rcx - rL / 2 + e0, rcx + rL / 2 + e1, y, zl, lr * rng.uniform(0.93, 1.03), rng))
    y_lo, y_hi = ys[0] - lr, ys[-1] + lr
    # cross logs at bow (+X) and stern (-X), lashed to each log
    cr = 1.5
    zc = log_top + cr - 0.6
    xs_c = (rcx - rL / 2 + 2.6, rcx + rL / 2 - 2.6)
    cross = []
    for xc in xs_c:
        cross.append(cyl_y(xc, zc, cr, y_lo + 0.6, y_hi - 0.6, config.seg(20)))
        for y in ys[::2]:
            cross.append(cyl_y(xc, zc, cr + 0.45, y - 0.45, y + 0.45, config.seg(20)))
    # split-plank deck between the cross logs
    dx0, dx1 = xs_c[0] + cr + 0.4, xs_c[1] - cr - 0.4
    dy0, dy1 = y_lo + 1.2, y_hi - 1.2
    z_d = log_top + 0.7                     # deck top
    deck = box(dx0, dx1, dy0, dy1, log_top - 1.6, z_d)
    if not config.FDM:
        deck = D(deck, [box(dx0 - 1, dx1 + 1, y - 0.17, y + 0.17, z_d - 0.3, z_d + 1) for y in np.arange(dy0 + 2.8, dy1 - 0.5, 2.8)] +
                 [box(x - 0.17, x + 0.17, y0, y0 + 2.8 - 0.34, z_d - 0.3, z_d + 1)
                  for k, y0 in enumerate(np.arange(dy0 + 0.17, dy1 - 0.5, 2.8)) for x in (rng.uniform(dx0 + 6, dx1 - 6),)])

    # ---- cabin
    w, d = 22.0, 18.0
    ccx, ccy = rcx + 6.0, 6.0               # cabin centre: x -2.5 .. 19.5, y -3 .. 15
    hw = 37.0
    door = (-3.0, 12.0, 30.0)
    windows = [("left", 0.0, 14.0, 7.0, 7.0), ("right", 0.0, 14.0, 7.0, 7.0), ("back", 4.0, 14.0, 7.0, 7.0)]
    walls = _wattle_house(w, d, hw, rng, door, windows)
    ix, iy = w / 2 - T, d / 2 - T
    inner = [_hearth(ix - 4.0, iy - 4.0, 2.8, 8, pot=True),
             _reed_mat(-ix + 0.2, -ix + 6.0, -iy + 4.0, iy - 0.2),
             Manifold.sphere(1.0, config.seg(24)).scale((2.2, 1.6, 1.0)).translate((-ix + 3.1, iy - 2.2, 0.9)),
             _jar(ix - 2.0, -iy + 2.2, -0.1, 1.6, 4.5), _sack(ix - 5.6, -iy + 2.4, -0.1, 1.7, rng)]
    cabin = U([walls] + inner).translate((ccx, ccy, z_d))

    # ---- stern: steering oar in a forked crutch post, blade in the water
    xs_, ys_ = xs_c[0], 0.0
    B = np.array([xs_, ys_, zc + 8.5])      # oar rests here
    C = np.array([-23.0, -1.8, WATER + 0.8])  # blade tip
    H = B + (B - C) * 0.55                  # handle end
    orr = config.r_haft(0.6)
    oar = [rod(C, H, orr), Manifold.sphere(orr * 1.3, config.seg(16)).translate(tuple(H))]
    u = (B - C) / np.linalg.norm(B - C)
    el = math.degrees(math.asin(u[2]))
    yaw = math.degrees(math.atan2(u[1], u[0]))
    bt = fdm_pick(0.8, 1.2)
    blade = box(0.0, 7.0, -bt / 2, bt / 2, -1.7, 1.7).rotate((0, -el, yaw)).translate(tuple(C))
    oar.append(blade)
    post_r = config.r_haft(0.9)
    oar.append(cyl(xs_, ys_, zc, post_r, B[2] - orr - zc + 0.3, config.seg(20)))
    for s in (-1, 1):
        oar.append(cyl(xs_, ys_ + s * (orr + 0.55), B[2] - orr - 0.4, fdm_pick(0.5, 0.55), orr * 2 + 1.6, config.seg(12)))
    oar.append(lashing(xs_, ys_, zc + 2.5, post_r, turns=2))
    # punting pole lying along the deck on two pegs (south edge)
    py = dy0 + 1.6
    pz = z_d + 0.8
    pole = [rod((dx0 + 0.5, py, pz), (dx1 - 0.5, py + 0.4, pz), config.r_haft(0.6))]
    for x in (dx0 + 4.0, dx1 - 6.0):
        pole.append(box(x - 0.6, x + 0.6, py - 1.6, py - 0.4, z_d - 0.1, z_d + 2.0))
    # mooring stake in the water, rope to the bow cross log
    st = (22.5, -21.5)
    stake = [cyl(st[0], st[1], 0.6, 1.0, 17.0, config.seg(20), r2=0.85),
             lashing(st[0], st[1], 9.5, 1.0, turns=1),
             _rope((st[0], st[1], 10.2), (xs_c[1], y_lo + 2.0, zc + cr * 0.6), 1.2, config.r_haft(0.4))]
    # ---- front deck dressing
    fire_x, fire_y = 12.0, -11.5
    sand = box(fire_x - 3.8, fire_x + 3.8, fire_y - 3.8, fire_y + 3.8, z_d - 0.1, z_d + 1.4) - \
        box(fire_x - 3.0, fire_x + 3.0, fire_y - 3.0, fire_y + 3.0, z_d + 0.8, z_d + 3)
    fire = [sand, _hearth(fire_x, fire_y, 2.6, 7, pot=True).translate((0, 0, z_d + 0.8))]
    props = [_barrel(-6.0, -13.5, z_d - 0.1, 2.3, 5.6), _crate(-0.5, -14.0, z_d - 0.1, 4.6, rot=12.0),
             _coil(4.5, -8.5, z_d, 3.2, turns=3)] + fire

    deco = [reeds(-22.0, 21.0, 7, rng, spread=1.5, h=(6.0, 10.0)), reeds(22.5, 21.5, 6, rng, spread=1.2, h=(6.0, 9.0)),
            reeds(-22.0, -21.0, 5, rng, spread=1.2, h=(5.0, 8.0)),
            lily_pad(-20.5, 11.0, 2.0, rng), lily_pad(-20.0, -12.0, 1.8, rng), lily_pad(14.0, -22.0, 1.8, rng)]
    # wake ripples hugging the raft sides
    rh = fdm_min(0.25, 0.45)
    rw = fdm_min(0.7, 1.1)
    wake = []
    for y, s in ((y_lo - 1.8, -1), (y_hi + 1.8, 1)):
        wake.append(Manifold.cylinder(30.0, rw / 2, rw / 2, 12).rotate((0, 90, 0)).scale((1, 1, rh / (rw / 2)))
                    .translate((rcx - 15.0, y, WATER - 0.05)))
    base = U([plate] + logs + cross + [deck, cabin] + oar + pole + stake + props + deco + wake) ^ \
        box(-hx_, hx_, -hy_, hy_, -1, 100)

    rng_r = np.random.default_rng(seed + 1)
    roof, info = gable_roof(w, d, hw, rng_r, pitch=50, kind="thatch", gable="plank", oe=3.0, og=2.2)
    roof = U([roof, _ridge_bands(info["ridge_top"], (-8.0, -3.0, 3.0, 8.0))]).translate((ccx, ccy, z_d))
    return {"base": base, "roof": roof}


raft_house.open_view = (("roof",),)
raft_house.open_el = 70.0


# ------------------------------------------------------------------ Sunken Shrine (#308)
def _vine(cx, cy, z0, z1, r, rng, turns=1.2, leaves=6):
    """Vine spiralling up a pillar of radius r from z0 to z1 (pillar-local axis at cx, cy), with
    disc leaves half set into the stone."""
    rv = config.r_haft(0.45)
    a0 = rng.uniform(0, 2 * math.pi)
    n = max(6, int(turns * 12))
    pts = []
    for k in range(n + 1):
        t = k / n
        a = a0 + t * turns * 2 * math.pi
        pts.append((cx + (r + 0.1) * math.cos(a), cy + (r + 0.1) * math.sin(a), z0 + t * (z1 - z0)))
    parts = [rod(p, q, rv, config.seg(12)) for p, q in zip(pts[:-1], pts[1:])]
    parts += [Manifold.sphere(rv, config.seg(12)).translate(p) for p in pts[1:-1]]
    lt = fdm_pick(0.7, 1.1)
    for k in rng.choice(np.arange(1, n), size=min(leaves, n - 1), replace=False):
        px, py, pz = pts[int(k)]
        a = math.atan2(py - cy, px - cx)
        leaf = Manifold.cylinder(lt, 1.0, 1.0, config.seg(16)).scale((1.5, 1.0, 1.0)).translate((0, 0, -lt / 2)) \
            .rotate((float(rng.uniform(-40, 40)), 80.0, 0)).rotate((0, 0, math.degrees(a))) \
            .translate((px + 0.6 * math.cos(a), py + 0.6 * math.sin(a), pz))
        parts.append(leaf)
    return U(parts)


def _moss(x, y, z, r, rng, n=6):
    """Moss cushion: a cluster of flattened lumps around (x, y) at height z."""
    parts = []
    for _ in range(n):
        a = rng.uniform(0, 2 * math.pi)
        dd = rng.uniform(0, r * 0.7)
        rr = rng.uniform(0.6, 1.0) * r * 0.55 + 0.5
        parts.append(Manifold.sphere(1.0, config.seg(16)).scale((rr, rr, rr * 0.5))
                     .translate((x + dd * math.cos(a), y + dd * math.sin(a), z)))
    return U(parts)


def _pillar(r, h, rng, broken=False, capital=True):
    """Stone pillar standing at z = 0 on a square plinth: drums with joint grooves and chips
    (resin); a square capital, or a jagged broken top."""
    s = config.seg(32)
    plinth = box(-r - 1.0, r + 1.0, -r - 1.0, r + 1.0, -2.0, 1.4)
    shaft = cyl(0, 0, 1.3, r, h - 1.3, s, r2=r * 0.92)
    parts = [plinth, shaft]
    cuts = []
    if not config.FDM:
        for z in np.arange(4.5, h - 2.0, 4.6):
            cuts.append(cyl(0, 0, z, r + 1, 0.35, s) - cyl(0, 0, z - 1, r - 0.3, 3, s))
        for _ in range(3):
            a = rng.uniform(0, 360)
            z = rng.uniform(3, h - 3)
            cuts.append(Manifold.sphere(0.9, 12).translate((r + 0.35, 0, z)).rotate((0, 0, float(a))))
    if broken:
        a = float(rng.uniform(0, 360))
        cuts.append(box(-10, 10, -10, 10, 0, 10).rotate((float(rng.uniform(20, 32)), 0, 0)).rotate((0, 0, a)).translate((0, 0, h - 1.6)))
        for _ in range(2):
            b = rng.uniform(0, 2 * math.pi)
            cuts.append(Manifold.sphere(1.1, 12).translate((r * 0.6 * math.cos(b), r * 0.6 * math.sin(b), h - 2.2)))
    elif capital:
        parts.append(cyl(0, 0, h - 0.01, r * 0.92, 1.0, s, r2=r + 0.9))
        parts.append(box(-r - 1.3, r + 1.3, -r - 1.3, r + 1.3, h + 0.99, h + 2.6))
    return D(U(parts), cuts)


def _idol(rng):
    """Original idol, standing at z = 0 on its pedestal: a squat seated figure with a broad hooded
    head, three round eyes, a wide grooved mouth, a crest of five stubby horns, arms folded round a
    bowl in its lap and crossed legs. Returns (idol, top_z)."""
    s = config.seg(32)
    ped = box(-3.6, 3.6, -3.6, 3.6, -2.0, 2.4) - box(-4, 4, -4, -3.3, 0.9, 1.25) if not config.FDM else box(-3.6, 3.6, -3.6, 3.6, -2.0, 2.4)
    ped = U([ped, box(-4.2, 4.2, -4.2, 4.2, 2.3, 3.2)])
    z0 = 3.1
    body = Manifold.sphere(1.0, s).scale((3.0, 2.5, 3.6)).translate((0, 0.3, z0 + 3.2)) ^ box(-5, 5, -5, 5, z0, z0 + 10)
    legs = [Manifold.sphere(1.0, s).scale((2.4, 1.5, 1.2)).rotate((0, 0, sg * 20.0)).translate((sg * 1.5, -1.6, z0 + 1.1))
            for sg in (-1, 1)]
    head = Manifold.sphere(1.0, s).scale((2.6, 2.3, 2.3)).translate((0, -0.4, z0 + 8.2))
    hood = (Manifold.sphere(1.0, s).scale((3.1, 2.7, 2.7)).translate((0, 0.4, z0 + 8.4)) -
            Manifold.sphere(1.0, s).scale((2.7, 2.6, 2.4)).translate((0, -1.0, z0 + 8.1))) ^ box(-5, 5, -1.2, 5, z0 + 5.5, z0 + 12)
    eyes = [Manifold.sphere(0.62, config.seg(16)).translate((ex, -2.45, ez)) for ex, ez in ((-1.1, z0 + 8.5), (1.1, z0 + 8.5), (0.0, z0 + 9.6))]
    mouth = box(-1.3, 1.3, -4, -1.6, z0 + 7.0, z0 + 7.4)
    horns = []
    for k in range(5):
        a = math.radians(-60 + 30 * k)
        bx, bz = 2.2 * math.sin(a), z0 + 8.4 + 2.0 * math.cos(a)
        horns.append(cyl(0, 0, 0, 0.75, 2.0, config.seg(16), r2=fdm_pick(0.35, 0.5))
                     .rotate((0, math.degrees(a) * 0.8, 0)).translate((bx, 0.6, bz)))
    ar = fdm_pick(0.75, 0.8)
    arms = []
    for sg in (-1, 1):
        sh = (sg * 2.5, -0.4, z0 + 5.8)
        el = (sg * 2.7, -1.6, z0 + 3.6)
        hd = (sg * 1.0, -2.5, z0 + 3.4)
        arms += [rod(sh, el, ar), rod(el, hd, ar), Manifold.sphere(ar, config.seg(16)).translate(el)]
    bw = fdm_pick(0.7, 1.0)
    bowl = cyl(0, -2.6, z0 + 2.9, 1.2, 1.2, s, r2=1.7) - cyl(0, -2.6, z0 + 3.5, 1.7 - bw, 2, s)
    idol = D(U([ped, body, head, hood, bowl] + legs + eyes + horns + arms), [mouth])
    return idol, z0 + 12.0


def sunken_shrine(seed=308):
    """Sunken Shrine (2x2, one print): a ruined two-tier stone shrine platform tipped into the
    swamp, its front-left corner under the water. On the upper tier, a gateway of two tall pillars
    carries a cracked lintel; four more pillars stand round it, three broken off at jagged tops and
    each leaning its own way. An original idol sits on a pedestal in the middle: a squat hooded
    figure with three eyes and a crest of horns, holding a bowl in its lap. Vines spiral up the
    pillars and hang from the lintel; moss cushions the tops, steps and the idol. A fallen pillar
    lies in two drums half-sunk in the water, stepping stones lead in from the front-right corner,
    and reeds and lily pads grow round the ruin. Piece: base."""
    rng = np.random.default_rng(seed)
    hx_, hy_ = G - 0.05, G - 0.05
    plate = water_plate(2, 2, rng)

    # ---- shrine in its own frame (centre at the origin, platform top at z = 7)
    s = 36.0
    lower = box(-s / 2, s / 2, -s / 2, s / 2, -9.0, 4.5)
    upper = box(-14.0, 14.0, -14.0, 14.0, 4.4, 7.0)
    steps = [box(-6.0, 6.0, -s / 2 - 2.2 + k * 1.1, -s / 2 + 0.1, -9.0, 4.5 - (2 - k) * 1.5) for k in range(2)]
    steps.append(box(-6.0, 6.0, -14.0 - 2.0, -13.9, 4.4, 5.75))
    plat = U([lower, upper] + steps)
    cuts = []
    if not config.FDM:  # flagstone joints on both tiers, and chipped edges
        for z_top, half in ((7.0, 14.0), (4.5, s / 2)):
            for v in np.arange(-half + 4.7, half - 1.0, 4.7):
                cuts.append(box(v - 0.18, v + 0.18, -half - 1, half + 1, z_top - 0.3, z_top + 1))
                cuts.append(box(-half - 1, half + 1, v - 0.18, v + 0.18, z_top - 0.3, z_top + 1))
        for _ in range(7):
            a = rng.uniform(0, 2 * math.pi)
            cuts.append(Manifold.sphere(1.3, 12).translate((s / 2 * math.cos(a) * 1.0, s / 2 * math.sin(a) * 1.0, 4.4))
                        ^ box(-s / 2 - 2, s / 2 + 2, -s / 2 - 2, s / 2 + 2, -20, 20))
    plat = D(plat, cuts)
    shrine = [plat]
    zt = 7.0
    # gateway: two tall pillars and a lintel, leaning together
    gate = [_pillar(2.0, 24.0, rng).translate((-7.5, 0, 0)), _pillar(2.0, 24.0, rng).translate((7.5, 0, 0))]
    lint = box(-11.5, 11.5, -2.4, 2.4, 26.5, 29.5)
    if not config.FDM:
        lint = D(lint, [box(1.0, 1.4, -3, 3, 26.0, 30.0).rotate((0, 12.0, 0)),
                        box(-11.6, -9.6, -3, 3, 29.0, 30)])   # crack and a broken corner
    gate.append(lint)
    gate.append(_vine(-7.5, 0, 2.0, 22.0, 2.0, rng, turns=1.4))
    gate.append(_vine(7.5, 0, 2.0, 16.0, 2.0, rng, turns=1.0, leaves=4))
    rv = config.r_haft(0.45)
    for x, L in ((-3.0, 6.0), (0.5, 9.0), (3.5, 4.5)):   # vines hanging from the lintel
        gate.append(rod((x, -2.2, 27.0), (x + 0.6, -2.4, 27.0 - L), rv))
        gate.append(Manifold.cylinder(fdm_pick(0.7, 1.1), 1.0, 1.0, config.seg(16)).scale((1.4, 1.0, 1.0))
                    .rotate((90, 0, 0)).translate((x + 0.6, -2.4, 27.0 - L + 0.8)))
    gate.append(_moss(-4.0, 0.0, 29.5, 2.6, rng))
    gate.append(_moss(9.0, 0.5, 29.5, 2.0, rng, n=4))
    shrine.append(U(gate).rotate((0, -5.0, 0)).translate((0, 8.5, zt)))
    # four outer pillars: one whole, three broken, each with its own lean
    outer = [(-10.5, -9.0, 15.0, True, (7.0, -9.0)), (10.5, -9.5, 11.0, True, (-8.0, 5.0)),
             (-10.5, 2.5, 19.0, False, (4.0, 10.0)), (10.5, 1.5, 8.5, True, (-10.0, -4.0))]
    for x, y, h, broken, (tx, ty) in outer:
        p = [_pillar(1.8, h, rng, broken=broken)]
        p.append(_vine(0, 0, 2.0, h - 2.5, 1.8, rng, turns=0.9, leaves=4))
        p.append(_moss(0.4, 0.2, h - (1.6 if broken else -2.6), 1.8, rng, n=4))
        shrine.append(U(p).rotate((tx, ty, 0)).translate((x, y, zt)))
    # idol on its pedestal, mossy shoulders
    idol, _ = _idol(rng)
    shrine.append(idol.rotate((0, 0, 4.0)).translate((0, -3.0, zt)))
    shrine.append(_moss(-2.6, -2.6, zt + 8.6, 1.2, rng, n=3))
    # moss on the steps and tier edges
    for mx, my, mz in ((-3.0, -15.0, 5.7), (12.0, -16.5, 4.5), (-16.0, 10.0, 4.5), (13.0, 13.0, 7.0), (-12.5, -12.5, 7.0)):
        shrine.append(_moss(mx, my, mz, 2.2, rng, n=5))
    # tip the whole ruin: front (-Y) and left (-X) sink
    ruin = U(shrine).rotate((8.0, -6.0, 0)).translate((0.5, 1.5, -0.6))

    # ---- in the water: fallen pillar drums, stepping stones, reeds, lily pads
    fallen = [cyl_x(-19.5, WATER + 0.3, 2.0, -21.0, -14.0, config.seg(32)),
              cyl_x(0, 0, 2.0, 0, 6.0, config.seg(32)).rotate((0, 0, 32.0)).translate((-13.0, -22.0, WATER + 0.1)),
              _moss(-17.5, -19.5, WATER + 2.0, 1.6, rng, n=4)]
    stones = []
    for k, (sx, sy, sr) in enumerate(((21.0, -21.5, 2.4), (17.5, -17.0, 2.1), (20.5, -13.0, 2.2))):
        stones.append(Manifold.sphere(1.0, config.seg(24)).scale((sr, sr * 0.85, 1.6)).rotate((0, 0, float(rng.uniform(0, 180))))
                      .translate((sx, sy, WATER + 0.2)))
    deco = [reeds(-21.5, 20.5, 8, rng, spread=1.5, h=(7.0, 11.0)), reeds(22.0, 20.0, 6, rng, spread=1.3, h=(6.0, 9.0)),
            reeds(-22.0, 1.0, 5, rng, spread=1.2, h=(5.0, 8.0)),
            lily_pad(-6.0, -22.0, 2.2, rng), lily_pad(8.0, -21.5, 1.8, rng), lily_pad(22.0, 4.0, 1.6, rng),
            lily_pad(-21.0, 12.5, 2.0, rng)]
    base = U([plate, ruin] + fallen + stones + deco) ^ box(-hx_, hx_, -hy_, hy_, 0.0, 120)
    return {"base": base}


SWAMP_WATER = {
    "swamp_apothecary": ("Swamp Herbalist", (2, 2), swamp_apothecary),
    "swamp_raft_house": ("Floating Raft House", (2, 2), raft_house),
    "swamp_sunken_shrine": ("Sunken Shrine", (2, 2), sunken_shrine),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/swamp_water.py",
#  "items": [
#   {"id": "village:swamp_apothecary", "name": "Swamp Herbalist", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/swamp_apothecary.jpg", "function": "swamp_apothecary",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}},
#   {"id": "village:swamp_raft_house", "name": "Floating Raft House", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/swamp_raft_house.jpg", "function": "raft_house",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}},
#   {"id": "village:swamp_sunken_shrine", "name": "Sunken Shrine", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/swamp_sunken_shrine.jpg", "function": "sunken_shrine",
#    "tags": {
#     "environment": ["swamp", "temple"],
#     "set": ["swamp"]}}
#  ]}
# ///

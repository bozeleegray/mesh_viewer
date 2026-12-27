"""Swamp Stilt Village (#293): Eel and Frog Pens (#310), Ferry Landing (#312) and Bog-Iron Forge
(#313). Builders return {piece_name: Manifold} in assembled position and are registered in
buildings.BUILDINGS. Water base, reeds, wattle walls, hearth and props come from swamp.py; piles,
platform, ladder and handrail from the #140 stilt kit (stilts.py); woven round walls from
swamp_tree.py; nets, traps, rope and baskets from swamp_walks.py; foot bellows from mtn_smelter.py.
Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.buildings import anvil
from village.mtn_smelter import foot_bellows
from village.vkit import G, T, D, U, box, cyl, cyl_x, cyl_y, gable_roof, rod
from village.vkit_fit import make_room
from village.stilts import cross_brace, footing, handrail, ladder, lashing, plank_platform, round_pile
from village.swamp import (WATER, _jar, _ridge_bands, _ridge_vent, _sack, _wattle_house, lily_pad, punt, reeds,
                           water_plate)
from village.swamp_tree import round_wattle
from village.swamp_walks import _basket, _coil, _net, _rope, _trap
from village.swamp_water import _barrel, _crate


# ------------------------------------------------------------------ shared props
def _round_pen(x, y, R, z0, z1, n_stakes):
    """Round woven-reed pen standing in the water at (x, y), outer radius R, from z0 (buried in the
    plate) to z1: a 1.0 mm core wall behind the round_wattle weave (stakes and withies), a bound
    withy rim on top and four taller corner poles."""
    core = cyl(0, 0, z0, R - 0.5, z1 - z0, config.seg(128)) - cyl(0, 0, z0 - 1, R - 1.5, z1 - z0 + 2, config.seg(128))
    weave = round_wattle(R, z0, z1, n_stakes)
    rh = fdm_min(0.9, 1.1)
    rim = cyl(0, 0, z1 - 0.1, R + 0.55, rh, config.seg(128)) - cyl(0, 0, z1 - 1, R - 1.9, rh + 2, config.seg(128))
    pr = config.r_haft(0.85)
    poles = [cyl((R + 0.3) * math.cos(a), (R + 0.3) * math.sin(a), z0, pr, z1 - z0 + 3.0, config.seg(16))
             for a in np.radians((45.0, 135.0, 225.0, 315.0))]
    return U([core, weave, rim] + poles).translate((x, y, 0))


def _net_disc(x, y, z, R):
    """Flat net lid of radius R lying at height z: a cord disc with square meshes and a rope hem."""
    t = fdm_min(0.8, 1.1)
    cord = fdm_pick(0.7, 1.1)
    hole = fdm_pick(1.3, 1.6)
    p = cord + hole
    disc = cyl(0, 0, 0, R, t, config.seg(64))
    holes = [box(a, a + hole, b, b + hole, -1, t + 1)
             for a in np.arange(-R, R, p) for b in np.arange(-R, R, p)
             if math.hypot(a + hole / 2, b + hole / 2) < R - cord - hole * 0.75]
    hem = cyl(0, 0, 0, R + 0.4, t + 0.3, config.seg(64)) - cyl(0, 0, -1, R - cord, t + 2, config.seg(64))
    return U([D(disc, holes), hem]).translate((x, y, z))


def _frog(x, y, z, rot=0.0, s=1.0):
    """Squatting frog sitting at height z, facing rot degrees from -Y: a sloping body, a broad head
    with two bulging eyes, folded hind legs and short front legs. About 4.5 s mm long; FDM builds
    are 25% larger so the eyes stay at the 1 mm minimum."""
    sg = config.seg(24)
    body = Manifold.sphere(1.0, sg).scale((1.45, 1.75, 0.95)).rotate((-14.0, 0, 0)).translate((0, 0.35, 1.0))
    head = Manifold.sphere(1.0, sg).scale((1.25, 1.05, 0.75)).translate((0, -1.35, 1.45))
    er = 0.5
    eyes = [Manifold.sphere(er, config.seg(16)).translate((sx * 0.7, -1.55, 2.05)) for sx in (-1, 1)]
    legs = [Manifold.sphere(1.0, config.seg(16)).scale((0.65, 1.35, 0.55)).translate((sx * 1.35, 0.75, 0.55))
            for sx in (-1, 1)]
    feet = [Manifold.sphere(1.0, config.seg(16)).scale((0.55, 0.9, 0.35)).translate((sx * 1.55, -0.45, 0.3))
            for sx in (-1, 1)]
    arms = [rod((sx * 0.75, -1.2, 1.0), (sx * 1.05, -1.75, 0.3), 0.42, config.seg(12)) for sx in (-1, 1)]
    f = U([body, head] + eyes + legs + feet + arms) ^ box(-4, 4, -4, 4, 0.0, 5)
    s *= fdm_pick(1.0, 1.25)
    return f.scale((s, s, s)).rotate((0, 0, rot)).translate((x, y, z))


def _swim_eel(x, y, heading, L=9.0, phase=0.0, rise=0.0):
    """Eel swimming at the water surface, half submerged: a tapering S-curved body heading along
    `heading` degrees from (x, y) (the head end). rise > 0 lifts the head that far out of the water."""
    r = fdm_pick(0.6, 0.6)
    n = 8
    c, s_ = math.cos(math.radians(heading)), math.sin(math.radians(heading))
    pts = []
    for k in range(n + 1):
        t = k / n
        a = -t * L                                    # back along the body from the head
        b = 1.1 * math.sin(phase + t * 2.2 * math.pi)  # sideways wave
        z = WATER + 0.1 + rise * max(0.0, 1.0 - t * 3.0)
        pts.append((x + a * c - b * s_, y + a * s_ + b * c, z))
    r_min = fdm_pick(0.4, 0.55)
    segs = [rod(p, q, max(r_min, r * (1.0 - 0.45 * k / n)), config.seg(12)) for k, (p, q) in enumerate(zip(pts[:-1], pts[1:]))]
    joints = [Manifold.sphere(max(r_min, r * (1.0 - 0.45 * k / n)), config.seg(12)).translate(p) for k, p in enumerate(pts[1:-1], 1)]
    head = Manifold.sphere(1.0, config.seg(16)).scale((1.0, 0.8, 0.7)).rotate((0, 0, heading)).translate(pts[0])
    return U(segs + joints + [head])


def _feed_sack(x, y, z, r):
    """Sack of feed on the deck at z: a squat rounded body with a tied, knobbed neck (no flat rims,
    so it stays solid at the FDM minimum)."""
    body = Manifold.sphere(1.0, config.seg(24)).scale((r, r * 0.85, r * 1.1)).translate((x, y, z + r * 0.9))
    body = body ^ box(x - 3 * r, x + 3 * r, y - 3 * r, y + 3 * r, z, z + 3 * r)
    neck = cyl(x, y, z + r * 1.7, 0.9, r * 0.6, config.seg(16))
    knob = Manifold.sphere(1.1, config.seg(16)).scale((1.0, 1.0, 0.8)).translate((x, y, z + r * 2.3 + 0.4))
    return U([body, neck, knob])


def _bucket(x, y, z, r=1.9, h=3.2):
    """Stave bucket standing at z: tapered open tub with two hoops and a rope bail handle."""
    wt = fdm_pick(0.7, 1.4)
    tub = cyl(x, y, z, r * 0.85, h, config.seg(28), r2=r) - cyl(x, y, z + 0.8, r * 0.85 - wt, h, config.seg(28), r2=r - wt)
    bh = fdm_min(0.6, 1.1)
    hoops = [cyl(x, y, z + hh, r * (0.85 + 0.15 * hh / h) + 0.25, bh, config.seg(28)) -
             cyl(x, y, z + hh - 1, r * 0.85 - wt + 0.1, bh + 2, config.seg(28)) for hh in (0.5, h - bh - 0.4)]
    bail = _rope((x - r - 0.1, y, z + h - 0.4), (x + r + 0.1, y, z + h - 0.4), -2.2, fdm_pick(0.45, 0.6), step=1.0)
    return U([tub, bail] + hoops)


# ------------------------------------------------------------------ Eel and Frog Pens (#310)
def swamp_pens(seed=310):
    """Eel and Frog Pens (2x2): two round woven-reed pens standing in a water base, an eel pen with
    four eels swimming at the surface (one rearing its head) and a frog pen under a flat net lid
    weighted with stones, with frogs on lily pads inside and on its rim; a wicker eel trap lies half
    sunk between them. A feeding platform on four braced log piles (separate print) carries a drying
    rack with a hanging net, a scoop net, sacks of feed, a bucket and baskets of bait fish, a jar and
    a side handrail; a pole ladder climbs from the water. A mud bank with reeds fills the back-right
    corner. Pieces: base, platform."""
    rng = np.random.default_rng(seed)
    pw, pd, pcx, pcy = 20.0, 17.0, -12.0, 14.0
    z_p = 9.0
    pr = 1.7
    xs_p, ys_p = (-19.0, -5.0), (8.0, 20.0)
    pile_xy = [(x, y) for y in ys_p for x in xs_p]
    y_front = pcy - pd / 2

    # ---- base: water, piles, pens, eels, frogs, trap, ladder, bank
    plate = water_plate(2, 2, rng, piles=[(x, y, pr) for x, y in pile_xy], bank=(18.0, 18.5, 7.0, 6.0))
    piles = [round_pile(x, y, 0.6, z_p, pr, rng) for x, y in pile_xy]
    feet = [footing(x, y, WATER, pr, rng) for x, y in pile_xy]
    braces = [cross_brace((xs_p[0], ys_p[1]), (xs_p[1], ys_p[1]), 4.4, z_p - 3.0, pr),
              cross_brace((xs_p[0], ys_p[0]), (xs_p[0], ys_p[1]), 4.4, z_p - 3.0, pr, lash=False)]
    lad = ladder((-16.5, y_front - 4.5, WATER - 0.5), (-16.5, y_front - 1.3, z_p + 4.6), 6.0, rungs=4)
    z0, z1 = WATER - 0.3, WATER + 6.0
    eel_c, eel_R = (-9.5, -11.0), 9.0
    frog_c, frog_R = (12.0, -10.5), 7.5
    pens = [_round_pen(*eel_c, eel_R, z0, z1, 28), _round_pen(*frog_c, frog_R, z0, z1, 24)]
    rim_top = z1 - 0.1 + fdm_min(0.9, 1.1)
    eels = [_swim_eel(eel_c[0] - 4.0, eel_c[1] + 3.5, 10.0, L=8.5, phase=0.3),
            _swim_eel(eel_c[0] + 4.5, eel_c[1] - 1.0, 120.0, L=9.0, phase=1.7, rise=2.2),
            _swim_eel(eel_c[0] + 0.5, eel_c[1] - 5.0, 195.0, L=7.5, phase=3.1),
            _swim_eel(eel_c[0] - 4.5, eel_c[1] - 2.0, 280.0, L=6.5, phase=4.4)]
    pads = [lily_pad(frog_c[0] - 2.5, frog_c[1] + 1.5, 2.2, rng), lily_pad(frog_c[0] + 2.8, frog_c[1] - 1.5, 2.0, rng)]
    zpad = WATER + fdm_min(0.6, 1.1)
    frogs = [_frog(frog_c[0] - 2.5, frog_c[1] + 1.4, zpad - 0.05, rot=-20.0),
             _frog(frog_c[0] + 2.8, frog_c[1] - 1.5, zpad - 0.05, rot=150.0, s=0.9),
             _frog(frog_c[0] + 0.8, frog_c[1] + 4.2, WATER - 0.4, rot=60.0, s=0.85)]   # swimming, half sunk
    lid_z = rim_top - 0.05
    lid = _net_disc(frog_c[0], frog_c[1], lid_z, frog_R - 0.2)
    lid_t = fdm_min(0.8, 1.1) + 0.3
    stones = [Manifold.sphere(1.0, config.seg(20)).scale((1.5, 1.1, 0.9)).rotate((0, 0, a))
              .translate((frog_c[0] + (frog_R - 1.2) * math.cos(math.radians(a)),
                          frog_c[1] + (frog_R - 1.2) * math.sin(math.radians(a)), lid_z + lid_t))
              for a in (30.0, 150.0, 270.0)]
    rim_frog = _frog(frog_c[0] - frog_R + 0.4, frog_c[1] - 3.0, rim_top - 0.05, rot=-75.0, s=0.9)
    trap = _trap(2.0, 1.5, WATER, 9.0, 2.3, 1.0, heading=-35.0)
    stake = cyl(1.0, 4.2, 0.6, config.r_haft(0.8), 9.0, config.seg(16))
    deco = [reeds(19.5, 19.5, 8, rng, z=WATER + 1.5, spread=1.8), reeds(22.0, 3.0, 5, rng, spread=1.4, h=(6.0, 9.0)),
            reeds(-22.5, -22.0, 5, rng, spread=1.3, h=(6.0, 9.0)), reeds(2.5, -22.5, 4, rng, spread=1.2, h=(5.0, 8.0)),
            lily_pad(21.0, -21.5, 2.0, rng), lily_pad(4.5, 11.0, 2.2, rng), lily_pad(-23.0, 2.0, 1.8, rng),
            lily_pad(9.0, 22.0, 1.8, rng)]
    hx = G - 0.05
    base = U([plate] + piles + feet + braces + [lad] + pens + eels + pads + frogs + [lid] + stones + [rim_frog, trap, stake]
             + deco) ^ box(-hx, hx, -hx, hx, 0, 100)

    # ---- feeding platform
    plat, z_top = plank_platform(pw, pd, z_p, rng, joist_ys=tuple(y - pcy for y in ys_p), sockets=pile_xy, cx=pcx, cy=pcy)
    zt = z_top - 0.1
    # drying rack along the back edge with a net hanging from its pole
    rx0, rx1, ry = -20.5, -10.0, pcy + pd / 2 - 1.2
    prr = config.r_haft(0.8)
    rack = [cyl(x, ry, zt, prr, 15.0, config.seg(16)) for x in (rx0, rx1)]
    rack += [lashing(x, ry, zt + 13.4, prr, turns=1) for x in (rx0, rx1)]
    rack.append(rod((rx0 - 0.8, ry, zt + 14.2), (rx1 + 0.8, ry, zt + 14.2), fdm_pick(0.7, 0.8), config.seg(16)))
    net = _net(rx0 + 1.2, rx1 - 1.2, ry, zt, zt + 13.8)
    floats = [Manifold.sphere(0.9, config.seg(16)).scale((1, 1, 0.8)).translate((x, ry, zt + 12.8))
              for x in np.arange(rx0 + 2.6, rx1 - 1.5, 2.4)]
    # scoop net lying on the deck: handle, hoop and a net disc inside the hoop
    hr = fdm_min(0.8, 1.1)
    hoop_c = (-8.5, 15.5)
    hoop = cyl(hoop_c[0], hoop_c[1], zt, 2.9, hr, config.seg(40)) - cyl(hoop_c[0], hoop_c[1], zt - 1, 2.9 - fdm_pick(0.8, 1.1), hr + 2, config.seg(40))
    scoop = [hoop, _net_disc(hoop_c[0], hoop_c[1], zt, 2.3),
             rod((hoop_c[0] - 2.6, hoop_c[1] - 0.6, zt + 0.65), (-19.0, 12.0, zt + 0.65), fdm_pick(0.55, 0.65), config.seg(12))]
    props = [_bucket(-4.5, 8.0, zt), _jar(-4.3, 12.0, zt, 1.4, 3.8), _coil(-14.0, 18.2, zt, 2.8)]
    if config.FDM:   # FDM: plain sacks in place of the kit sacks and baskets (their necks and rims sample under 1 mm)
        props += [_feed_sack(-4.6, 19.5, zt, 2.0), _feed_sack(-7.4, 20.0, zt, 1.7), _feed_sack(-18.0, 8.0, zt, 1.9)]
    else:
        props += [_sack(-4.6, 19.5, zt, 2.0, rng), _sack(-7.4, 20.0, zt, 1.7, rng), _basket(-8.5, 8.5, zt, 2.0, 2.6, 3.2, fish=3, rng=rng),
                  _basket(-18.0, 8.0, zt, 1.8, 2.3, 3.0, fish=2, rng=rng)]
    rail = handrail([(pcx - pw / 2 + 0.8, y_front + 4.5), (pcx - pw / 2 + 0.8, pcy + pd / 2 - 3.0)], z_top, h=8.0)
    platform = U([plat, rail, net] + rack + floats + scoop + props)
    return {"base": base, "platform": platform}


swamp_pens.open_view = (("platform",),)
swamp_pens.open_el = 70.0


# ------------------------------------------------------------------ Ferry Landing (#312)
def _capstan(x, y, z, h=8.5, r=2.2):
    """Rope winch post (capstan) standing on a deck at z: a collar, a vertical drum wound with three
    turns of rope, a head pierced by two crossing capstan bars, and a pawl post with its pawl
    resting on the collar. Returns (capstan, z of the top rope turn)."""
    sg = config.seg(40)
    rr = config.r_haft(0.5)
    parts = [cyl(x, y, z - 0.5, r + 1.0, 1.7, sg, r2=r + 0.6), cyl(x, y, z, r, h, sg)]
    zw = []
    for k in range(3):
        zc = z + 3.2 + k * (2 * rr + 0.1)
        zw.append(zc)
        parts.append(cyl(x, y, zc - rr, r + 2 * rr - 0.1, 2 * rr, sg) - cyl(x, y, zc - rr - 1, r - 0.2, 2 * rr + 2, sg))
    zh = z + h
    parts.append(cyl(x, y, zh - 0.1, r, 0.8, sg, r2=r + 0.7))      # 45-degree flare under the head
    parts.append(cyl(x, y, zh + 0.7, r + 0.7, 2.2, sg))
    br = config.r_haft(0.6)
    bl = 5.5
    for a in (20.0, 110.0):
        c, s_ = math.cos(math.radians(a)), math.sin(math.radians(a))
        parts.append(rod((x - bl * c, y - bl * s_, zh + 1.8), (x + bl * c, y + bl * s_, zh + 1.8), br, config.seg(16)))
    parts.append(Manifold.sphere(1.0, config.seg(16)).scale((1.0, 1.0, 0.5)).translate((x, y, zh + 2.9)))
    # pawl post and pawl
    px, py = x - r - 3.0, y - 1.0
    parts.append(cyl(px, py, z - 0.1, config.r_haft(0.8), 3.6, config.seg(16)))
    parts.append(rod((px, py, z + 2.6), (x - r * 0.75, y - 0.4, z + 1.4), config.r_haft(0.5), config.seg(12)))
    return U(parts), zw[-1]


def _crib(x0, x1, y0, y1, z0, z1, rng):
    """Log crib pier: a solid core with horizontal log courses on its front, back and right faces,
    courses alternating between logs along X (front and back) and logs along Y (right end), the
    log ends running past the corners."""
    r = 1.3
    pitch = 2.5
    core = box(x0 + 0.6, x1 - 0.6, y0 + 0.6, y1 - 0.6, z0, z1)
    logs = []
    for k, zc in enumerate(np.arange(z0 + r, z1 + 0.5, pitch)):
        if k % 2 == 0:
            for yy in (y0 + r * 0.7, y1 - r * 0.7):
                logs.append(cyl_x(yy, zc, r, x0 - 1.0, x1 + 1.4, config.seg(20)))
        else:
            logs.append(cyl_y(x1 - r * 0.7, zc, r, y0 - 1.4, y1 + 1.4, config.seg(20)))
    return U([core] + logs) ^ box(x0 - 2, x1 + 2, y0 - 2, y1 + 2, z0, z1)


def _bell_post(x, y, z, h, rng):
    """Post with an arm from which a small bell hangs (to call the ferry), with a pull cord."""
    pr = config.r_haft(0.9)
    parts = [cyl(x, y, z - 0.1, pr, h + 0.1, config.seg(16))]
    ax = x + 4.5
    parts.append(rod((x - 0.6, y, z + h - 0.8), (ax + 0.6, y, z + h - 0.8), config.r_haft(0.6), config.seg(12)))
    parts.append(rod((x, y, z + h - 4.0), (x + 2.6, y, z + h - 0.9), fdm_pick(0.5, 0.65), config.seg(16)))
    zb = z + h - 4.4
    parts.append(rod((ax, y, z + h - 0.8), (ax, y, zb + 2.4), config.r_haft(0.4), config.seg(12)))
    bell = cyl(ax, y, zb, 1.5, 2.2, config.seg(24), r2=0.9)
    if not config.FDM:   # FDM: a solid bell (the hollow rim samples thin)
        bell = bell - cyl(ax, y, zb - 0.5, 0.9, 2.0, config.seg(24), r2=0.5)
    parts.append(bell)
    parts.append(Manifold.sphere(0.6, config.seg(12)).translate((ax, y, zb + 2.4)))
    parts.append(rod((ax, y, zb + 1.8), (ax, y, zb - 2.4), config.r_haft(0.4), config.seg(12)))  # pull cord
    parts.append(Manifold.sphere(fdm_pick(0.6, 0.75), config.seg(12)).translate((ax, y, zb - 2.4)))
    return U(parts)


def _turtle(x, y, z, rot=0.0):
    """Basking turtle: a domed shell with scute grooves (resin), a rim, a head on a short neck, four
    flipper legs and a tail stub. About 4.5 mm long, facing rot degrees from -Y."""
    sg = config.seg(24)
    shell = Manifold.sphere(1.0, sg).scale((1.6, 2.0, 1.1)).translate((0, 0, 0.5)) ^ box(-3, 3, -3, 3, 0.5, 3)
    rim = Manifold.sphere(1.0, sg).scale((1.75, 2.15, fdm_pick(0.45, 0.8))).translate((0, 0, 0.55))
    if not config.FDM:
        shell = D(shell, [box(-0.12, 0.12, -3, 3, 1.25, 3)] + [box(-3, 3, yy - 0.12, yy + 0.12, 1.25, 3) for yy in (-0.8, 0.8)])
    head = Manifold.sphere(1.0, 16).scale((0.55, 0.75, 0.5)).translate((0, -2.65, 0.7))
    neck = rod((0, -1.6, 0.6), (0, -2.4, 0.7), fdm_pick(0.4, 0.55), 12)
    legs = [Manifold.sphere(1.0, 12).scale((0.75, fdm_pick(0.45, 0.6), fdm_pick(0.3, 0.55))).rotate((0, 0, sy * sx * 30)).translate((sx * 1.7, sy * 1.2, 0.35))
            for sx in (-1, 1) for sy in (-1, 1)]
    tail = rod((0, 1.9, 0.5), (0, 2.6, 0.3), fdm_pick(0.3, 0.5), 8)
    t = U([shell, rim, head, neck, tail] + legs) ^ box(-4, 4, -4, 4, 0.0, 5)
    k = fdm_pick(1.0, 1.35)
    return t.scale((k, k, k)).rotate((0, 0, rot)).translate((x, y, z))


def _stage_bench(x0, x1, y, z):
    """Waiting bench on the landing stage: a plank seat on two log stumps."""
    parts = [box(x0, x1, y - 1.1, y + 1.1, z + 3.0, z + 3.0 + fdm_pick(1.0, 1.4))]
    for x in (x0 + 1.8, x1 - 1.8):
        parts.append(cyl(x, y, z - 0.1, 1.0, 3.2, config.seg(16)))
    return U(parts)


def swamp_ferry(seed=312):
    """Ferry Landing (2x1): a landing stage of planks on a log crib pier, built out from a mud bank
    at the west end of a water base, and a flat ferry raft (separate print) floating beside it. A
    rope winch post (capstan with a three-turn drum, crossing bars and a pawl) on the stage hauls a
    rope that runs east over the water to a tall post at the far end; the raft's two guide posts end
    in open forks that ride the rope, so the raft lifts straight off. The stage also has a bell post,
    mooring bollards at its front corners, a barrel and a crate. The raft is five half-sunk logs under
    a plank deck, with a side rail, a punting pole, a rope coil and a small crate. Pieces: base, raft."""
    rng = np.random.default_rng(seed)
    hx, hy = G - 0.05, G / 2 - 0.05
    sx0, sx1, sy = -G, -7.0, 9.0                 # stage crib x and half-depth
    z_p = 5.0
    rope_y = 6.2
    x_far = 23.3
    # ---- base
    plate = water_plate(2, 1, rng, bank=(-19.0, 0.0, 8.0, 11.0))
    crib = _crib(sx0, sx1, -sy, sy, 0.6, z_p, rng)
    stage, z_deck = plank_platform(sx1 - sx0 + 0.6, 2 * sy + 0.8, z_p, rng, joist_ys=(), cx=(sx0 + sx1 + 0.6) / 2, cy=0.0)
    cap_x, cap_y = -13.5, rope_y - 2.2 - config.r_haft(0.5)
    cap, z_rope = _capstan(cap_x, cap_y, z_deck - 0.1)
    bollards = []
    for yy in (-sy + 1.4, sy - 1.4):
        bollards.append(cyl(sx1 - 1.6, yy, z_deck - 0.1, 1.2, 3.6, config.seg(20)))
        bollards.append(cyl(sx1 - 1.6, yy, z_deck + 3.4, 1.2, 0.6, config.seg(20), r2=1.6))
        bollards.append(cyl(sx1 - 1.6, yy, z_deck + 3.9, 1.6, 0.8, config.seg(20)))
    bell = _bell_post(-23.5, -7.6, z_deck, 15.0, rng)
    stage_props = [_barrel(-22.0, 5.5, z_deck - 0.1, 2.0, 4.4), _crate(-18.5, 7.2, z_deck - 0.1, 3.4, rot=12.0)]
    # far post and the rope
    far = [round_pile(x_far, rope_y, 0.6, z_rope + 3.0, 1.7, rng, pin=False), footing(x_far, rope_y, WATER, 1.7, rng),
           lashing(x_far, rope_y, z_rope - 1.0, 1.7, turns=2),
           cyl(x_far, rope_y, z_rope + 2.9, 1.7, 0.8, config.seg(24), r2=0.9)]
    stay = rod((x_far - 1.0, rope_y - 0.5, z_rope - 2.0), (x_far - 0.5, -hy + 3.0, 0.6), config.r_haft(0.6), config.seg(12))
    sag = 0.9
    rope_a, rope_b = (cap_x, rope_y, z_rope), (x_far, rope_y, z_rope)
    rope = _rope(rope_a, rope_b, sag, config.r_haft(0.5))
    deco = [reeds(21.5, -9.0, 6, rng, spread=1.4, h=(6.0, 9.0)), reeds(-6.8, 10.9, 4, rng, spread=1.0, h=(5.0, 8.0)),
            lily_pad(22.0, 0.5, 1.6, rng), lily_pad(-6.8, -10.8, 1.5, rng)]
    # raft area: a flat pad of slack water level with the ripple tops, so the raft sits flat
    zw = WATER + fdm_min(0.25, 0.45)
    rx0, rx1, ry = -4.0, 19.0, 9.0
    # detail pass: a waiting bench and a rope coil on the stage, a frog on the far post and one on a lily
    # pad, a turtle basking on a half-sunk log in the open water
    zlp = WATER + fdm_min(0.6, 1.1) - 0.05
    extras = [_stage_bench(-20.0, -13.0, -6.6, z_deck), _coil(-10.6, -3.4, z_deck - 0.1, 2.8),
              _frog(x_far, rope_y, z_rope + 3.65, rot=-60.0, s=fdm_pick(0.8, 1.0)), _frog(22.0, 0.5, zlp, rot=200.0, s=fdm_pick(0.75, 1.0)),
              cyl_y(21.6, WATER - 0.2, 1.3, -7.6, -0.8, config.seg(20)),             # half-sunk log
              _turtle(21.6, -4.4, WATER + 0.85, rot=170.0)]
    if config.FDM:        # resin only: the frogs and the turtle sampled thin in FDM and pushed it over 1%
        extras = extras[:2] + [extras[4]]
    base = U([plate, crib, stage, cap, bell, stay, rope] + bollards + stage_props + far + deco + extras)
    base = U([base, box(rx0 - 0.8, rx1 + 0.8, -ry - 0.8, ry + 0.8, WATER - 0.1, zw)])
    base = base ^ box(-hx, hx, -hy, hy, -1, 100)

    # ---- raft: five logs cut flat at the water line, plank deck, guide forks, rail and props
    lr = 1.8
    logs = []
    for k, yy in enumerate(np.linspace(-ry + lr, ry - lr, 5)):
        lg = cyl_x(yy, zw + 0.9, lr, rx0 + rng.uniform(0.0, 0.8), rx1 - rng.uniform(0.0, 0.8), config.seg(24))
        if not config.FDM:
            xc = rng.uniform(rx0 + 4, rx1 - 4)
            lg = D(lg, [cyl_x(yy, zw + 0.9, lr + 1, xc - 0.17, xc + 0.17, config.seg(24)) -
                        cyl_x(yy, zw + 0.9, lr - 0.3, xc - 1, xc + 1, config.seg(24))])
        logs.append(lg)
    raft = U(logs) ^ box(rx0 - 1, rx1 + 1, -ry - 1, ry + 1, zw, 50)
    zd0, zd1 = zw + 2.2, zw + 3.4
    deck = box(rx0 + 1.2, rx1 - 1.2, -ry + 0.3, ry - 0.3, zd0, zd1)
    if not config.FDM:
        deck = D(deck, [box(x - 0.17, x + 0.17, -ry, ry, zd1 - 0.3, zd1 + 1) for x in np.arange(rx0 + 4.0, rx1 - 1.5, 2.8)])
    binders = [cyl_y(x, zd1 + 0.2, 0.9, -ry, ry, config.seg(16)) for x in (rx0 + 2.2, rx1 - 2.2)]
    parts = [raft, deck] + binders
    # guide forks under the rope: post, a cross block and two prongs with 0.4 mm clearance round the rope
    rrope = config.r_haft(0.5)
    pr_ = config.r_haft(0.55)
    for gx in (rx0 + 3.6, rx1 - 3.6):
        t = (gx - rope_a[0]) / (rope_b[0] - rope_a[0])
        zr = z_rope - sag * 4 * t * (1 - t)
        zb = zr - rrope - 0.6                  # notch bottom (top of the cross block)
        off = rrope + 0.4 + pr_
        parts.append(cyl(gx, rope_y, zd1 - 0.1, config.r_haft(0.9), zb - 1.0 - zd1 + 0.2, config.seg(16)))
        parts.append(box(gx - 0.8, gx + 0.8, rope_y - off - pr_, rope_y + off + pr_, zb - 1.3, zb))
        for s in (-1, 1):
            parts.append(cyl(gx, rope_y + s * off, zb - 0.1, pr_, zr + 1.6 - zb, config.seg(12)))
        parts.append(lashing(gx, rope_y, zd1 + 1.0, config.r_haft(0.9), turns=1))
    parts.append(handrail([(rx0 + 1.4, -ry + 1.0), (rx1 - 1.4, -ry + 1.0)], zd1, h=6.0, spacing=8.0, mid=False))
    parts.append(rod((rx0 + 2.0, -1.5, zd1 + 0.5), (rx1 - 1.0, -3.0, zd1 + 0.5), config.r_haft(0.55), config.seg(12)))
    parts.append(_coil(rx1 - 4.2, 2.8, zd1 - 0.1, 2.8))
    parts.append(_crate(rx0 + 4.0, 2.4, zd1 - 0.1, 3.0, rot=-8.0))
    raft = U(parts)
    return {"base": base, "raft": raft}


# ------------------------------------------------------------------ Bog-Iron Forge (#313)
def _clay_furnace(x, y, z, rng, h=17.0, r0=5.2, r1=3.6):
    """Clay bloomery furnace standing at z: a tapering shaft open at the top, built in coils
    (resin: shallow coil grooves), a tapping arch at the foot facing -X with a slag puddle and
    lumps in front, and a clay tuyere pipe entering low on the -Y side. Returns (furnace, tuyere
    mouth point)."""
    sg = config.seg(48)
    wt = fdm_pick(1.6, 1.8)
    shaft = cyl(x, y, z - 0.2, r0, h + 0.2, sg, r2=r1)
    bore = cyl(x, y, z + 0.8, r0 - wt - 0.4, h, sg, r2=r1 - wt)
    cuts = [bore]
    if not config.FDM:
        for zc in np.arange(z + 2.0, z + h - 1.0, 2.2):
            rc = r0 + (r1 - r0) * (zc - z) / h
            cuts.append(cyl(x, y, zc - 0.17, rc + 1.0, 0.34, sg) - cyl(x, y, zc - 1, rc - 0.25, 3, sg))
    aw, ah = 3.6, 3.4
    cuts.append(box(x - r0 - 2, x - 1.0, y - aw / 2, y + aw / 2, z + 0.6, z + ah))
    cuts.append(cyl_x(y, z + ah, aw / 2, x - r0 - 2, x - 1.0, config.seg(24)))
    rim = cyl(x, y, z + h - 0.6, r1 + 0.5, 0.9, sg) - cyl(x, y, z + h - 1, r1 - wt + 0.1, 3, sg)
    lip = [rod((x - r0 - 0.4, y + s * (aw / 2 + 0.5), z), (x - r0 - 0.1, y + s * (aw / 2 + 0.5), z + ah + 0.6),
               0.8, config.seg(12)) for s in (-1, 1)]
    slag = [Manifold.sphere(1.0, config.seg(24)).scale((3.4, 2.6, 0.7)).translate((x - r0 - 2.2, y, z))]
    for _ in range(4):
        slag.append(Manifold.sphere(rng.uniform(0.6, 0.9), config.seg(12))
                    .translate((x - r0 - 2.0 + rng.uniform(-2.0, 2.0), y + rng.uniform(-2.0, 2.0), z + 0.4)))
    tz = z + 1.6
    tu = (x, y - r0 - 1.2, tz)
    tuyere = [rod(tu, (x, y - r0 + 1.6, tz + 0.6), 1.1, config.seg(16)),
              cyl_y(x, tz, 1.5, y - r0 - 0.6, y - r0 + 0.6, config.seg(20))]
    f = D(U([shaft, rim] + lip + tuyere), cuts)
    f = D(f, [rod((tu[0], tu[1] - 1.0, tz), (x, y - r0 + 1.0, tz + 0.5), 0.55, config.seg(12))])
    return U([f] + slag), tu


def _ore_pile(x, y, z, rx, ry, h, rng, n=16):
    """Heap of raked bog-ore nodules: a low mound clipped at z, studded with rounded lumps."""
    mound = Manifold.sphere(1.0, config.seg(40)).scale((rx, ry, h)).translate((x, y, z - 0.2))
    mound = mound ^ box(x - rx - 1, x + rx + 1, y - ry - 1, y + ry + 1, z - 0.3, z + h + 1)
    lumps = []
    for _ in range(n):
        a = rng.uniform(0, 2 * math.pi)
        f = math.sqrt(rng.uniform(0.0, 0.85))
        px, py = x + rx * f * math.cos(a), y + ry * f * math.sin(a)
        pz = z - 0.2 + h * math.sqrt(max(0.0, 1 - f * f)) - 0.3
        rr = rng.uniform(0.7, 1.2)
        lumps.append(Manifold.sphere(1.0, config.seg(16)).scale((rr * 1.2, rr, rr * 0.85))
                     .rotate((0, 0, float(rng.uniform(0, 180)))).translate((px, py, pz)))
    return U([mound] + lumps)


def _shovel(foot, top, w=2.6, L=3.2):
    """Shovel driven into a heap: blade (a thick plate) at `foot`, handle to `top` with a T grip."""
    foot, top = np.asarray(foot, float), np.asarray(top, float)
    ax = (top - foot) / np.linalg.norm(top - foot)
    t = fdm_min(0.7, 1.1)
    blade = box(-w / 2, w / 2, -t / 2, t / 2, -L, 0.4)
    side = np.cross(ax, [0.0, 0.0, 1.0])
    side = side / (np.linalg.norm(side) or 1.0)
    fwd = np.cross(ax, side)
    blade = blade.transform(np.hstack([np.column_stack([side, fwd, ax]), foot.reshape(3, 1)]))
    parts = [blade, rod(foot, top, config.r_haft(0.55), config.seg(12))]
    parts.append(rod(top - side * 1.3, top + side * 1.3, config.r_haft(0.5), config.seg(12)))
    return U(parts)


def _quench_tub(x, y, z, r=2.8, h=3.6):
    """Low stave quench tub standing at z, filled with water to 0.7 mm below the rim, with two hoops
    and a pair of tongs leaning on its rim."""
    wt = fdm_pick(0.9, 1.2)
    tub = cyl(x, y, z, r * 0.9, h, config.seg(32), r2=r) - cyl(x, y, z + h - 0.7, r - wt, 2, config.seg(32))
    bh = fdm_min(0.6, 1.1)
    hoops = [cyl(x, y, z + hh, r * (0.9 + 0.1 * (hh + bh) / h) + 0.25, bh, config.seg(32)) -
             cyl(x, y, z + hh - 1, r * 0.9 - 0.5, bh + 2, config.seg(32)) for hh in (0.5, h - bh - 0.5)]
    tr = config.r_haft(0.45)
    tongs = [rod((x + r - 0.6, y + s * 0.5, z + h - 0.9), (x + r + 2.6, y + s * 0.9, z - 0.1 + tr), tr, config.seg(12))
             for s in (-1, 1)]
    return U([tub] + hoops + tongs)


def _stump_anvil(x, y, z, rot=0.0, s=1.3):
    """Anvil (buildings.anvil, scaled s) on a log stump with a sawn top and a binding hoop."""
    hs = 4.5
    stump = cyl(0, 0, -0.1, 2.9, hs + 0.1, config.seg(32), r2=2.6)
    hoop = cyl(0, 0, hs - 1.6, 2.95, fdm_min(0.8, 1.1), config.seg(32))
    a = anvil(0, 0, 0).scale((s, s, s)).translate((-1.0, 0, hs - 0.05))
    return U([stump, hoop, a]).rotate((0, 0, rot)).translate((x, y, z))


def _smith_hearth(x0, x1, y0, y1, h, rng):
    """Raised clay smithing hearth on the floor (z = 0): a block with a rounded fire bowl in its
    top holding glowing coals, a stone kerb on its front edge and a clay hood-back rising behind
    the bowl to the wall."""
    blk = box(x0, x1, y0, y1, -0.1, h)
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2 - 0.5
    bowl = Manifold.sphere(1.0, config.seg(32)).scale((2.6, 2.0, 1.6)).translate((cx, cy, h))
    blk = D(blk, [bowl])
    coals = [Manifold.sphere(rng.uniform(0.6, 0.8), config.seg(12))
             .translate((cx + rng.uniform(-1.4, 1.4), cy + rng.uniform(-0.9, 0.9), h - 0.9)) for _ in range(7)]
    kerb = [Manifold.sphere(1.0, config.seg(16)).scale((1.2, 0.9, 0.8)).translate((xx, y0 + 0.4, h))
            for xx in np.arange(x0 + 1.2, x1 - 0.8, 2.2)]
    back = box(x0 + 1.0, x1 - 1.0, y1 - 1.6, y1, h - 0.1, h + 6.0)
    cuts = []
    if not config.FDM:
        cuts = [box(x0 - 1, x1 + 1, y0 - 1, y0 + 0.3, zc - 0.17, zc + 0.17) for zc in (1.6, 3.4)]
    return U([D(blk, cuts), back] + coals + kerb)


def _tool_board(x, y0, y1, z, rng):
    """Tool board on the inner face of the right wall (x = wall face): a plank with pegs from which
    hang a hammer, a pair of tongs and a fuller."""
    t = 0.9
    board = box(x - t, x, y0, y1, z - 2.5, z + 0.6)
    parts = [board]
    pr = config.r_haft(0.45)
    for k, yy in enumerate(np.linspace(y0 + 1.5, y1 - 1.5, 3)):
        parts.append(rod((x - t + 0.1, yy, z - 0.4), (x - t - 1.4, yy, z - 0.1), pr, config.seg(12)))
        if k == 0:     # hammer: handle down, head at the bottom
            parts.append(rod((x - t - 1.0, yy, z - 0.4), (x - t - 1.0, yy, z - 6.5), pr, config.seg(12)))
            parts.append(box(x - t - 1.7, x - t - 0.3, yy - 1.3, yy + 1.3, z - 7.6, z - 6.2))
        elif k == 1:   # tongs: two long jaws
            for s in (-1, 1):
                parts.append(rod((x - t - 1.0, yy, z - 0.4), (x - t - 1.0, yy + s * 0.9, z - 8.0), pr, config.seg(12)))
        else:          # fuller
            parts.append(rod((x - t - 1.0, yy, z - 0.4), (x - t - 1.0, yy, z - 5.0), pr, config.seg(12)))
            parts.append(cyl(x - t - 1.0, yy, z - 7.0, 0.9, 2.0, config.seg(16)))
    return U(parts)


@make_room(("base", "roof"))
def swamp_bog_forge(seed=313):
    """Bog-Iron Forge (2x2): a smithy on a raised mud island that fills the back of a water base.
    A wattle smithy with a wide 30 mm doorway holds a raised clay smithing hearth with glowing coals,
    worked by a foot bellows, an anvil on a hooped log stump, a quench tub with tongs, a tool board of
    hammer, tongs and fuller, a basket of charcoal and a stack of blooms and bars. In the yard a clay
    bloomery furnace (open shaft, tapping arch with a slag puddle) is blown through a clay tuyere by a
    second foot bellows; a heap of raked bog ore with a shovel in it, a basket of ore and a woodpile
    stand on the bank; a punt loaded with ore and a rake is drawn up in the water at the front. The
    reed-thatch roof lifts off and carries a ridge smoke vent over the hearth. Pieces: base, roof."""
    rng = np.random.default_rng(seed)
    hx = G - 0.05
    zg = WATER + 1.8                         # ground level of the island
    y_edge = -12.5                           # front edge of the island top

    # ---- base: water and island
    plate = water_plate(2, 2, rng)
    island = Manifold.batch_hull([box(-G - 1, G + 1, y_edge - 3.0, G + 1, WATER - 0.4, WATER - 0.39),
                                  box(-G - 1, G + 1, y_edge, G + 1, zg - 0.01, zg)])
    lumps = [Manifold.sphere(1.0, config.seg(24)).scale((rng.uniform(2.2, 3.4), rng.uniform(1.6, 2.2), 1.0))
             .translate((xx + rng.uniform(-1.0, 1.0), y_edge - 1.2 + rng.uniform(-0.4, 0.4), zg - 0.7))
             for xx in np.arange(-22.0, 23.0, 5.0)]
    ground = U([island] + lumps) ^ box(-G, G, -G, G, 0.5, zg + 0.3)
    if not config.FDM:
        pocks = [Manifold.sphere(0.6, 12).scale((1.4, 1, 0.6)).rotate((0, 0, float(rng.uniform(0, 180))))
                 .translate((rng.uniform(-6.0, 9.0), rng.uniform(-11.0, -4.0), zg + 0.05)) for _ in range(10)]
        ground = D(ground, pocks)

    # ---- smithy (hut-local: floor at z = 0 on the ground)
    w, d, hw = 28.0, 22.0, 34.0
    hcx, hcy = -9.5, 8.0                     # hut x -23.5 .. 4.5, y -3 .. 19
    door = (0.0, 16.0, 30.0)
    windows = [("left", 0.0, 14.0, 7.0, 7.0), ("back", 6.0, 15.0, 8.0, 7.0)]
    walls = _wattle_house(w, d, hw, rng, door, windows, mat=False)
    ix, iy = w / 2 - T, d / 2 - T
    inner = [_smith_hearth(-ix + 0.2, -3.5, 1.5, iy + 0.1, 6.0, rng)]
    bel = foot_bellows(0.0, 10.0, 0.0, -0.1, rng).rotate((0, 0, 180)).translate((9.2, 5.0, 0))
    inner.append(bel)
    inner.append(_stump_anvil(2.5, -3.0, -0.1, rot=-10.0))
    inner.append(_quench_tub(-8.5, -5.5, -0.1))
    inner.append(_tool_board(ix + 0.05, -6.0, 1.0, 13.0, rng))
    coal = _basket(-1.8, -6.5, -0.1, 2.0, 2.6, 3.2)
    coal = U([coal] + [Manifold.sphere(rng.uniform(0.55, 0.75), config.seg(12))
                       .translate((-1.8 + rng.uniform(-1.2, 1.2), -6.5 + rng.uniform(-1.2, 1.2), 2.7 + rng.uniform(0.0, 0.4)))
                       for _ in range(6)])
    inner.append(coal)
    blooms = [Manifold.sphere(1.0, config.seg(20)).scale((1.8, 1.5, 1.1)).translate((8.5 + dx, -7.0 + dy, 0.8))
              for dx, dy in ((0.0, 0.0), (2.4, 1.6))]
    bars = [box(5.5, 11.0, -1.0 + k * 1.4, k * 1.4, -0.1, 0.9) for k in range(3)]
    bars.append(box(6.0, 10.5, -0.6, 2.4, 0.85, 1.85))
    inner += blooms + bars
    smithy = U([walls] + inner).translate((hcx, hcy, zg))

    # ---- yard
    fx, fy = 15.5, 12.0
    furnace, tu = _clay_furnace(fx, fy, zg, rng)
    yb = foot_bellows(0.0, 9.0, 0.0, zg - 0.1, rng).rotate((0, 0, 90))
    yb = yb.translate((fx, tu[1] - 11.4 + 1.4, 0))   # nozzle tip 1.4 mm inside the tuyere mouth
    ore = _ore_pile(6.0, -8.0, zg, 4.6, 3.6, 2.8, rng)
    shovel = _shovel((7.6, -7.4, zg + 1.6), (10.5, -5.2, zg + 11.0))
    obasket = _basket(11.5, -10.0, zg - 0.1, 2.0, 2.5, 3.0)
    obasket = U([obasket] + [Manifold.sphere(rng.uniform(0.6, 0.8), config.seg(12))
                             .translate((11.5 + rng.uniform(-1.0, 1.0), -10.0 + rng.uniform(-1.0, 1.0), zg + 2.5 + rng.uniform(0, 0.5)))
                             for _ in range(5)])
    wood = []
    for yy in (-6.6, -4.6, -2.6):
        wood.append(cyl_x(yy, zg + 1.0, 1.1, 19.5, 24.5, config.seg(16)))
    for yy in (-5.6, -3.6):
        wood.append(cyl_x(yy, zg + 2.7, 1.1, 19.8, 24.2, config.seg(16)))
    barrel = _barrel(21.5, 21.5, zg - 0.1, 2.4, 5.0)
    yard = [furnace, yb, ore, shovel, obasket, barrel] + wood
    # ---- water at the front: punt with ore and a rake (resin only, as in #299: its raked ends
    # sample thin at the FDM wall), reeds and lily pads
    boat = []
    if not config.FDM:
        px, py, pzb = -9.0, -19.5, WATER - 0.9
        boat.append(punt(px, py, pzb, L=18.0, W=7.0, rot=0.0))
        boat += [Manifold.sphere(rng.uniform(0.7, 1.0), config.seg(12)).translate((px + rng.uniform(-4.5, 4.5), py + rng.uniform(-1.6, 1.6),
                 pzb + 1.6 + rng.uniform(0.0, 0.4))) for _ in range(9)]
        boat.append(rod((px - 7.0, py + 2.2, pzb + 2.9), (px + 9.0, py + 1.0, pzb + 2.9), config.r_haft(0.5), config.seg(12)))
        boat.append(box(px + 8.6, px + 9.4, py - 0.6, py + 2.6, pzb + 2.5, pzb + 3.3))
    deco = [reeds(-22.5, -22.0, 6, rng, spread=1.5, h=(6.0, 9.0)), reeds(20.0, -21.0, 7, rng, spread=1.6),
            reeds(5.5, -22.5, 4, rng, spread=1.2, h=(5.0, 8.0)), reeds(-23.0, -13.5, 3, rng, spread=1.0, h=(5.0, 7.0)),
            lily_pad(12.0, -20.0, 2.0, rng), lily_pad(1.0, -17.0, 1.8, rng), lily_pad(-22.0, -17.5, 1.6, rng)]
    base = U([plate, ground, smithy] + yard + boat + deco) ^ box(-hx, hx, -hx, hx, -1, 100)

    # ---- roof: reed thatch with a plank smoke vent over the hearth
    rng_r = np.random.default_rng(seed + 1)
    roof, info = gable_roof(w, d, hw, rng_r, pitch=50, kind="thatch", gable="plank", oe=2.6, og=1.8)
    vx = -7.5
    cut, cap = _ridge_vent(6.0, info["ridge_top"], pitch=50.0)
    roof = U([D(roof, [cut.translate((vx, 0, 0))]), cap.translate((vx, 0, 0)),
              _ridge_bands(info["ridge_top"], (-12.5, -2.0, 4.0, 10.0))]).translate((hcx, hcy, zg))
    return {"base": base, "roof": roof}


swamp_bog_forge.open_view = (("roof",),)
swamp_bog_forge.open_el = 70.0


SWAMP_WORKS = {
    "swamp_pens": ("Eel and Frog Pens", (2, 2), swamp_pens),
    "swamp_ferry": ("Ferry Landing", (2, 1), swamp_ferry),
    "swamp_bog_forge": ("Bog-Iron Forge", (2, 2), swamp_bog_forge),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/swamp_works.py",
#  "items": [
#   {"id": "village:swamp_bog_forge", "name": "Bog-Iron Forge", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/swamp_bog_forge.jpg", "function": "swamp_bog_forge",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}},
#   {"id": "village:swamp_ferry", "name": "Ferry Landing", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/swamp_ferry.jpg", "function": "swamp_ferry",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}},
#   {"id": "village:swamp_pens", "name": "Eel and Frog Pens", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/swamp_pens.jpg", "function": "swamp_pens",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}}
#  ]}
# ///

"""Coastal Fishing Village (#251): Sea Shrine (#267), Stilt House (#268) and Harbor Warehouse (#269).
Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Water base from swamp.py; piles, footings, braces, ladder, platform and handrail from stilts.py; the
rowing boat from coast_yard.py; rubble walls, shingle plate, lobster pots and the glass float from
coast_kit.py; crates, barrels, sacks and ropes from the swamp and market modules; wall shells, lips and
gable roofs from vkit.py. Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.coast_kit import SH, glass_float, lobster_pot, pot_stack, rubble_walls, shingle_plate, wall_net
from village.coast_market import _crate_open, _sack
from village.coast_yard import rowing_boat
from village.stilts import cross_brace, footing, handrail, ladder, plank_platform, round_pile
from village.swamp import WATER, water_plate
from village.swamp_dock import _mooring_post
from village.swamp_walks import _coil, _rope
from village.swamp_water import _barrel, _crate, _table
from village.vkit import (FLOOR, G, T, D, U, box, cyl, cyl_x, cyl_y, floor_flags, floorboards, gable_roof, lip_frame,
                          on_face, opening_cut, opening_dress, rod, walls)
from village.vkit_fit import make_room


def _hull(*parts):
    return Manifold.batch_hull(list(parts))


def _sphere(seg=16):
    return Manifold.sphere(1.0, config.seg(seg))


# ------------------------------------------------------------------ shells and offerings
def _scallop(x, y, z, a=0.0, r=1.9):
    """Scallop shell lying flat on a surface at z, hinge toward -Y before the yaw a: a low fan with
    radial ribs (resin) and two small ears at the hinge."""
    h = fdm_pick(0.7, 1.0)
    fan = cyl(0, 0, 0, r, h, config.seg(32), r2=r * 0.75) ^ box(-r, r, -0.4, r, -1, 2)
    fan = _hull(fan, box(-0.5, 0.5, -0.9, -0.4, 0, h * 0.8))
    parts = [fan, box(-1.1, 1.1, -1.0, -0.3, 0, h * 0.7)]
    if not config.FDM:
        ribs = [box(-0.12, 0.12, 0.2, r + 0.2, h - 0.25, h + 1).rotate((0, 0, ang)) for ang in range(-60, 61, 20)]
        parts[0] = D(fan, ribs)
    return U(parts).rotate((0, 0, a)).translate((x, y, z - 0.05))


def _whelk(x, y, z, a=0.0, L=3.4):
    """Whelk shell lying on its side at z, spire toward +X before the yaw a: a swollen body whorl
    tapering to a stepped spire."""
    s = _sphere()
    r = L * 0.32
    body = s.scale((r * 1.2, r, r * 0.9)).translate((0, 0, r * 0.85))
    spire = [s.scale((r * k, r * k, r * k * 0.9)).translate((L * 0.18 + (1 - k) * L * 0.6, 0, r * 0.85)) for k in (0.75, 0.5)]
    tip = cyl(0, 0, 0, fdm_pick(0.55, 0.65), L * 0.35, config.seg(12), r2=fdm_pick(0.3, 0.5)).rotate((0, 90, 0)) \
        .translate((L * 0.45, 0, r * 0.85))
    return U([body, tip] + spire).rotate((0, 0, a)).translate((x, y, z - 0.1))


def _candle(x, y, z, h=3.0):
    """Votive candle on a drip of wax, with a flame bead."""
    r = fdm_pick(0.7, 0.8)
    return U([cyl(x, y, z - 0.1, r + 0.5, 0.5, config.seg(16), r2=r), cyl(x, y, z, r, h, config.seg(16)),
              _sphere(12).scale((0.45 * fdm_pick(1, 1.2), 0.45 * fdm_pick(1, 1.2), 0.8)).translate((x, y, z + h + 0.55))])


def _bowl(x, y, z, r=1.8, fill=None):
    """Small offering bowl at z; fill: 'coins' (a heap of discs) or 'fish' (a small fish across it)."""
    wt = fdm_pick(0.6, 1.4)
    b = cyl(x, y, z - 0.05, r * 0.6, 1.4, config.seg(24), r2=r)
    if not config.FDM:          # FDM: a solid bowl, its contents heaped on top
        b = b - cyl(x, y, z + 0.6, r * 0.6 - 0.2, 2, config.seg(24), r2=r - wt)
    parts = [b]
    if fill == "coins":
        parts.append(_sphere(16).scale((r - wt, r - wt, 0.7)).translate((x, y, z + 0.9)))
        for k in range(3):
            ang = 2 * math.pi * k / 3
            parts.append(cyl(x + 0.6 * math.cos(ang), y + 0.6 * math.sin(ang), z + 1.2 + 0.25 * k, 0.75, 0.4, config.seg(16)))
    elif fill == "fish":
        s = _sphere()
        parts.append(_hull(s.scale((1.6, 0.7, 0.7)).translate((x, y, z + 1.4)), s.scale((0.3, 0.3, 0.3)).translate((x + 2.2, y, z + 1.4))))
        parts.append(_hull(s.scale((0.3, 0.3, 0.3)).translate((x + 2.2, y, z + 1.4)),
                           s.scale((0.3, fdm_pick(0.3, 0.5), 0.6)).translate((x + 3.0, y, z + 1.9)),
                           s.scale((0.3, fdm_pick(0.3, 0.5), 0.6)).translate((x + 3.0, y, z + 0.9))))
    return U(parts)


# ------------------------------------------------------------------ Sea Shrine (#267)
SS_RZ = 10.0        # top of the rock outcrop


def _boulder(rng, x0, x1, y0, y1, z0, z1, n=7):
    """Rough rock: convex hull of n jittered flattened spheres inside the given box."""
    s = _sphere(16)
    pts = []
    for _ in range(n):
        rx, ry = rng.uniform(2.0, 4.0), rng.uniform(2.0, 4.0)
        rz = rng.uniform(1.6, 3.0)
        cx, cy = rng.uniform(x0 + rx, max(x0 + rx, x1 - rx)), rng.uniform(y0 + ry, max(y0 + ry, y1 - ry))
        cz = rng.uniform(z0 + rz, max(z0 + rz, z1 - rz))
        pts.append(s.scale((rx, ry, rz)).translate((cx, cy, cz)))
    return Manifold.batch_hull(pts)


def _sea_figure():
    """Original statue of a sea figure, standing at z = 0 on its plinth (top at 5 mm), facing -Y: a
    hooded, robed woman whose robe hem breaks into three wave crests and whose fish tail coils from
    behind the robe round the plinth top to a forked fluke at her feet. She holds a scallop-shell bowl
    at her breast in both hands; a fan crest of five fin rays rises behind her hood. Returns
    (statue, top_z)."""
    s = _sphere(32)
    pl = box(-4.4, 4.4, -4.4, 4.4, 0.0, 4.2)
    pl = U([pl, box(-4.9, 4.9, -4.9, 4.9, 4.0, 5.0), box(-4.9, 4.9, -4.9, 4.9, 0.0, 1.0)])
    if not config.FDM:      # carved wave band on the plinth front
        pl = D(pl, [cyl_y(u, 1.9, 1.0, -6, -4.1, config.seg(16)) for u in (-2.6, 0.0, 2.6)])
    z0 = 5.0
    hem = cyl(0, 0.3, z0 - 0.1, 1.0, 0.1, config.seg(40)).scale((3.0, 2.4, 1.0))
    waist = cyl(0, 0.3, z0 + 8.0, 1.0, 0.1, config.seg(40)).scale((1.9, 1.5, 1.0))
    shoulders = cyl(0, 0.3, z0 + 13.0, 1.0, 0.1, config.seg(40)).scale((2.4, 1.6, 1.0))
    robe = U([_hull(hem, waist), _hull(waist, shoulders)])
    crests = []
    for k, ang in enumerate((-50, 0, 50)):                 # wave crests breaking at the hem
        a = math.radians(ang - 90)
        cx, cy = 2.9 * math.cos(a), 0.3 + 2.3 * math.sin(a)
        crests.append(_hull(s.scale((1.3, 1.0, 1.2)).translate((cx, cy, z0 + 1.0)),
                            s.scale((0.8, 0.7, 0.7)).translate((cx * 1.15, cy * 1.15 - 0.2, z0 + 2.6))))
    # fish tail: from behind the robe round the plinth top to a forked fluke at the front right
    tail = []
    pts = [(0.0, 2.2, z0 + 3.0, 1.9), (2.4, 2.6, z0 + 1.4, 1.6), (3.6, 1.0, z0 + 0.8, 1.3),
           (3.7, -1.4, z0 + 0.7, 1.05), (2.9, -3.0, z0 + 0.6, fdm_pick(0.85, 0.95))]
    for (xa, ya, za, ra), (xb, yb, zb, rb) in zip(pts[:-1], pts[1:]):
        tail.append(_hull(s.scale((ra, ra, ra * 0.7)).translate((xa, ya, za)), s.scale((rb, rb, rb * 0.7)).translate((xb, yb, zb))))
    tf = fdm_pick(0.7, 1.0)
    xe, ye, ze = pts[-1][:3]
    for sx in (-1, 1):
        tail.append(_hull(s.scale((0.6, 0.6, tf / 2)).translate((xe, ye, ze)),
                          s.scale((0.9, 0.5, tf / 2)).translate((xe - 1.4 + sx * 1.6, ye - 1.6 - sx * 0.4, ze + 0.2))))
    head = s.scale((1.8, 1.8, 2.0)).translate((0, 0.0, z0 + 15.4))
    neck = cyl(0, 0.2, z0 + 12.6, 1.0, 1.5, config.seg(24))
    hood = (s.scale((2.3, 2.2, 2.4)).translate((0, 0.5, z0 + 15.6)) - s.scale((2.0, 2.2, 2.1)).translate((0, -0.9, z0 + 15.3))) \
        ^ box(-4, 4, -1.1, 4, z0 + 12.4, z0 + 19)
    face = box(-1.0, 1.0, -2.5, -1.6, z0 + 15.1, z0 + 15.5) if not config.FDM else None   # brow line
    fins = []
    for k in range(5):                                     # fan crest of fin rays behind the hood
        ang = math.radians(-56 + 28 * k)
        a = (0.0, 1.6, z0 + 16.0)
        b = (3.6 * math.sin(ang), 2.2, z0 + 16.0 + 3.8 * math.cos(ang))
        fins.append(rod(a, b, fdm_pick(0.55, 0.6), config.seg(12)))
    web = _hull(*[_sphere(12).scale((0.4, fdm_pick(0.35, 0.5), 0.4)).translate(p) for p in
                  [(0.0, 1.9, z0 + 16.0)] + [(2.8 * math.sin(math.radians(-56 + 28 * k)), 2.1,
                                               z0 + 16.0 + 3.0 * math.cos(math.radians(-56 + 28 * k))) for k in range(5)]])
    ar = fdm_pick(0.75, 0.85)
    arms = []
    for sx in (-1, 1):
        sh, el, hd = (sx * 2.3, 0.3, z0 + 12.4), (sx * 2.7, -0.9, z0 + 9.4), (sx * 0.9, -2.0, z0 + 10.6)
        arms += [rod(sh, el, ar, config.seg(16)), rod(el, hd, ar, config.seg(16)), Manifold.sphere(ar, config.seg(16)).translate(el)]
    bw = fdm_pick(0.6, 0.9)
    bowl = (s.scale((2.0, 1.6, 1.3)).translate((0, -2.4, z0 + 11.4)) - s.scale((2.0 - bw, 1.6 - bw, 1.3)).translate((0, -2.4, z0 + 11.9))) \
        ^ box(-3, 3, -5, 0, z0 + 10.0, z0 + 11.6)
    if not config.FDM:
        bowl = D(bowl, [box(-0.1, 0.1, -5, -2.2, z0 + 10.0, z0 + 11.0).rotate((0, 0, ang)).translate((0, -2.4, 0))
                        for ang in (-50, -25, 0, 25, 50)])
    parts = [pl, robe, head, neck, hood, bowl, web] + crests + tail + fins + arms
    statue = U(parts)
    if face is not None:
        statue = statue - face
    return statue, z0 + 20.0


@make_room(("shrine", "roof"))
def coast_sea_shrine(seed=267):
    """Sea Shrine, 2x2. A rock outcrop rises from the sea with waves breaking against its foot; rock-cut
    steps climb from the water on the west side. On the flat top stands a small whitewashed rubble
    shrine with an arched doorway facing the sea, and in front of it, on a carved plinth, the statue of
    a sea figure (original design: a hooded robed woman with a fish tail, holding a shell bowl).
    Votive offerings lie round the plinth foot and on the altar inside: candles, bowls of coins and
    fish, scallop and whelk shells and a glass float. Pieces: shrine (rock, shrine walls, statue) and
    a removable 45-degree stone-slab gable roof."""
    rng = np.random.default_rng(seed)
    hx, hy = G - 0.2, G - 0.2
    RZ = SS_RZ
    plate = water_plate(2, 2, rng)
    # outcrop: a sloping skirt under a flat top, with boulders round the edges
    core = _hull(box(-21.0, 21.0, -7.0, 23.5, 0.0, RZ), box(-24.6, 24.6, -12.0, 24.8, 0.0, 2.0))
    w, d, hw = 22.0, 16.0, 26.0
    scx, scy = 2.0, 13.5
    sx_, sy_ = (-5.0, 0.0)                                # statue position
    keep = U([box(scx - w / 2 - 1.5, scx + w / 2 + 1.5, scy - d / 2 - 2.5, scy + d / 2 + 1.5, RZ - 1, 60),
              box(sx_ - 7.0, sx_ + 7.0, sy_ - 7.5, sy_ + 6.0, RZ - 1, 60),
              box(-25, -13.0, -25, 6.0, RZ - 1, 60)])
    rocks = []
    spots = [(-13.5, -6.0, -15.0, -7.0, 0.5, 7.0), (8.0, 24.6, -18.0, -6.0, 0.5, 9.0),
             (-4.0, 9.0, -15.0, -6.0, 0.5, 6.5), (16.0, 24.8, -8.0, 8.0, 0.5, 15.0),
             (17.0, 24.8, 8.0, 24.8, 0.5, 17.0), (-24.8, -15.0, 10.0, 24.8, 0.5, 14.0),
             (-16.0, -6.0, 19.5, 24.8, 0.5, 13.0), (12.5, 18.5, -3.0, 6.0, 6.0, 12.5)]
    for k, (x0, x1, y0, y1, z0, z1) in enumerate(spots):
        b = _boulder(rng, x0, x1, y0, y1, z0, z1)
        if z1 > RZ:
            b = b - keep
        rocks.append(b)
    rock = U([core] + rocks) ^ box(-hx, hx, -hy, hy, 0.0, 40.0)
    if not config.FDM:       # fissures across the rock top
        fis = []
        for (xa, ya, xb, yb) in ((-18.0, 6.0, -11.0, 9.5), (6.5, -6.5, 14.0, 1.0), (-19.0, 20.0, -13.0, 15.0)):
            L = math.hypot(xb - xa, yb - ya)
            fis.append(box(0, L, -0.2, 0.2, RZ - 0.4, RZ + 1).rotate((0, 0, math.degrees(math.atan2(yb - ya, xb - xa))))
                       .translate((xa, ya, 0)))
        rock = D(rock, fis)
    # rock-cut steps up the west side from the water to the top
    rock = D(rock, [box(-26.0, -14.0, -26.0, -6.0, 8.0, 40.0), box(-26.0, -14.0, -26.0, -11.0, 5.8, 40.0),
                    box(-26.0, -14.0, -26.0, -16.0, 3.6, 40.0)])
    steps = U([box(-23.0, -14.0, -21.0, -6.0, 0.0, 3.6), box(-23.0, -14.0, -16.0, -6.0, 0.0, 5.8),
               box(-23.0, -14.0, -11.0, -6.0, 0.0, 8.0)])
    if not config.FDM:
        steps = D(steps, [box(-23.5, -13.5, y - 0.15, y + 0.15, z - 0.3, z + 1) for y, z in ((-16.0, 3.6), (-11.0, 5.8), (-6.0, 8.0))])
    # waves: crests rolling in from the front and foam where they break on the rock
    s = _sphere(16)
    waves = []
    for (x0, x1, y, hgt) in ((-20.0, 18.0, -22.5, 1.1), (-10.0, 6.0, -18.8, 0.9), (10.0, 22.0, -21.0, 1.0)):
        waves.append(_hull(s.scale((1.6, 1.6, hgt)).translate((x0, y, WATER - 0.2)), s.scale((1.6, 1.6, hgt)).translate((x1, y, WATER - 0.2)),
                           s.scale((1.0, 0.8, hgt * 0.9)).translate(((x0 + x1) / 2, y - 1.0, WATER + hgt * 0.6))))
    for (x, y) in ((-5.0, -15.6), (2.0, -16.2), (9.0, -18.8), (14.0, -19.2), (20.0, -18.6), (-12.0, -13.8), (23.0, -9.5)):
        for _ in range(3):
            r = rng.uniform(0.9, 1.5)
            waves.append(s.scale((r, r, r * 0.8)).translate((x + rng.uniform(-1.5, 1.5), y + rng.uniform(-1.0, 1.0), WATER + 0.2)))
    waves = U(waves) ^ box(-hx + 0.8, hx - 0.8, -hy + 0.8, hy - 0.8, 0, 20)
    # the shrine: whitewashed rubble walls, arched doorway to the sea, altar with offerings
    faces = {"front": [{"kind": "arch_door", "u": 0.0, "z0": FLOOR, "w": 12.0, "h": 23.0}],
             "right": [{"kind": "round", "u": 0.0, "z0": 13.0, "w": 5.0, "h": 5.0}],
             "left": [{"kind": "round", "u": 0.0, "z0": 13.0, "w": 5.0, "h": 5.0}]}
    shrine = rubble_walls(w, d, hw, faces, rng) - floor_flags(w, d, FLOOR, rng)
    ix, iy = w / 2 - T, d / 2 - T
    F = FLOOR
    altar = [box(-6.0, 6.0, iy - 4.5, iy + 0.1, F - 0.1, F + 7.0), box(-6.8, 6.8, iy - 5.2, iy + 0.1, F + 7.0, F + 8.0)]
    za = F + 8.0
    altar += [_candle(-5.4, iy - 3.8, za, 3.2), _candle(5.4, iy - 3.8, za, 2.6), _candle(-4.4, iy - 1.6, za, 2.2),
              _bowl(-1.8, iy - 2.4, za, 1.8, "coins"), _bowl(2.4, iy - 2.6, za, 1.8, "fish"),
              _scallop(4.6, iy - 1.0, za, 15.0, 1.5)]
    # carved wave relief on the back wall above the altar
    relief = []
    for k, u in enumerate((-4.0, 0.0, 4.0)):
        ring = cyl_y(u, F + 15.0, 2.0, iy - fdm_pick(0.6, 1.1), iy + 0.1, config.seg(32)) - cyl_y(u, F + 15.0, 2.0 - fdm_pick(0.8, 1.4), iy - 1, iy + 1, config.seg(32))
        relief.append(ring ^ box(u - 2.1, u + 2.1, iy - 1, iy + 1, F + 15.0, F + 18))
    shrine = U([shrine] + altar + relief).translate((scx, scy, RZ))
    statue, _ = _sea_figure()
    statue = statue.translate((sx_, sy_, RZ - 0.1))
    # offerings round the plinth foot and by the steps
    off = [_candle(sx_ - 6.0, sy_ - 3.4, RZ, 2.6), _candle(sx_ - 6.6, sy_ + 0.8, RZ, 1.8), _candle(sx_ + 6.0, sy_ - 3.6, RZ, 3.0),
           _bowl(sx_ + 6.4, sy_ + 0.6, RZ, 1.7, "coins"), _bowl(sx_ + 1.4, sy_ - 5.6, RZ, 1.5, "fish"),
           _scallop(sx_ - 3.2, sy_ - 5.6, RZ, -20.0), _scallop(sx_ + 5.6, sy_ - 5.4, RZ, 25.0, 1.6),
           _whelk(sx_ + 6.6, sy_ + 3.6, RZ, 30.0), _whelk(sx_ - 7.0, sy_ + 3.8, RZ, 160.0, 3.0),
           glass_float(sx_ + 10.5, sy_ - 3.0, RZ - 0.1, 1.5) if not config.FDM else _whelk(sx_ + 10.5, sy_ - 3.0, RZ, 70.0),
           _scallop(-18.0, -13.4, 5.8, 40.0, 1.5), _whelk(-20.0, -18.6, 3.6, -30.0, 2.8)]
    base = U([plate, rock, steps, waves, shrine, statue] + off)
    roof, _ = gable_roof(w, d, hw, np.random.default_rng(seed + 1), pitch=45, kind="slate", gable="stone")
    return {"shrine": base, "roof": roof.translate((scx, scy, RZ))}


coast_sea_shrine.open_view = (("roof",),)
coast_sea_shrine.open_el = 60.0


# ------------------------------------------------------------------ Stilt House (#268)
def coast_stilt_house(seed=268):
    """Stilt House, 2x2. A clapboard fisher's house on a plank platform carried by six log piles
    standing in the harbor water. The platform runs out in front of the house as a veranda with a pole
    handrail; a ladder drops from the veranda's west end to the water, where a rowing boat lies moored
    to the ladder foot. On the veranda: lobster pots, a rope coil and a barrel; a net with cork floats
    hangs on the house front. Inside: a bed, a table with a stool, a sea chest and a stove. Pieces:
    base (water, piles, braces, ladder, boat), house (platform, veranda and walls; it seats on
    locating pins on the pile tops) and a removable 45-degree tarred-shingle gable roof."""
    rng = np.random.default_rng(seed)
    pw, pd, pcy = 44.0, 42.0, 1.5
    z_p = 18.0
    pr = 2.0
    pile_xy = [(x, y) for y in (-16.0, 19.0) for x in (-18.0, 0.0, 18.0)]
    joists = (-17.5, 0.0, 17.5)
    w, d, hw = 34.0, 22.0, 36.0
    hcy = pcy + pd / 2 - d / 2 - 1.0
    y_front = pcy - pd / 2
    # ---- base
    plate = water_plate(2, 2, rng, piles=[(x, y, pr) for x, y in pile_xy])
    piles = [round_pile(x, y, 0.6, z_p, pr, rng) for x, y in pile_xy]
    feet = [footing(x, y, WATER, pr, rng, kind="stone") for x, y in pile_xy]
    braces = []
    for y in (-16.0, 19.0):
        braces.append(cross_brace((-18.0, y), (0.0, y), 5.0, 14.0, pr))
        braces.append(cross_brace((0.0, y), (18.0, y), 5.0, 14.0, pr))
    for x in (-18.0, 18.0):
        braces.append(cross_brace((x, -16.0), (x, 19.0), 5.0, 14.0, pr, lash=False))
    lad_x = -13.0
    plat_top = z_p + fdm_pick(2.4, 2.8) + 1.8
    lad = ladder((lad_x, y_front - 3.6, WATER - 0.5), (lad_x, y_front - 1.4, plat_top - 0.2), 6.5, rungs=7)
    boat = rowing_boat(16.0, 6.4, 3.4).translate((2.0, -21.8, WATER - 0.9))
    rope = _rope((lad_x + 3.25, -22.6, WATER + 4.0), (-5.4, -21.8, WATER - 0.9 + 3.4 + 0.1), 0.6, config.r_haft(0.45))
    hx_, hy_ = G - 0.05, G - 0.05
    base = U([plate, lad, boat, rope] + piles + feet + braces) ^ box(-hx_, hx_, -hy_, hy_, -1, 100)
    # ---- house: platform with veranda, clapboard walls, interior
    plat, z_top = plank_platform(pw, pd, z_p, rng, joist_ys=joists, sockets=pile_xy, cx=0.0, cy=pcy)
    faces = {"front": [{"kind": "door", "u": -7.0, "z0": FLOOR, "w": 12.0, "h": 30.0},
                       {"kind": "window", "u": 9.0, "z0": 15.0, "w": 8.0, "h": 9.0}],
             "right": [{"kind": "window", "u": 0.0, "z0": 15.0, "w": 7.0, "h": 8.0}],
             "back": [{"kind": "window", "u": -6.0, "z0": 15.0, "w": 8.0, "h": 8.0, "shutters": False}],
             "left": [{"kind": "window", "u": 0.0, "z0": 15.0, "w": 6.0, "h": 8.0, "shutters": False}]}
    body = walls(w, d, hw, faces, "plank", rng) - floorboards(w, d, FLOOR)
    body = body + on_face(wall_net(1.0, 14.5, 4.0, 13.0, rng), "front", w, d)
    ix, iy = w / 2 - T, d / 2 - T
    F = FLOOR
    inner = []
    bx = ix - 10.0                                                        # bed in the north-east corner
    inner.append(box(bx, ix, iy - 15.0, iy, F - 0.1, F + 4.0))
    inner.append(box(ix - 1.4, ix, iy - 15.0, iy, F - 0.1, F + 8.0))
    inner.append(_hull(box(bx + 0.4, ix - 1.8, iy - 14.6, iy - 0.4, F + 3.9, F + 4.9), box(bx + 0.8, ix - 2.2, iy - 14.2, iy - 0.8, F + 5.3, F + 5.4)))
    inner.append(_table(-ix + 1.0, -ix + 10.0, iy - 7.0, iy - 0.6, F - 0.05, 8.0))
    inner.append(cyl(-ix + 5.5, iy - 10.0, F - 0.1, 1.6, 5.0, config.seg(24)))           # stool
    inner += [_bowl(-ix + 4.0, iy - 3.5, F + 7.95, 1.4, "fish")]
    cx0 = -2.0                                                                         # sea chest
    inner.append(box(cx0, cx0 + 7.0, iy - 4.6, iy - 0.2, F - 0.1, F + 3.6))
    inner.append(cyl_x(iy - 2.4, F + 3.6, 2.2, cx0, cx0 + 7.0, config.seg(24)) ^ box(cx0, cx0 + 7.0, iy - 4.6, iy - 0.2, F + 3.5, F + 7))
    sx0, sy0 = ix - 4.5, -iy + 4.5                                                    # iron stove with a flue
    inner.append(box(sx0 - 3.0, sx0 + 3.0, sy0 - 3.0, sy0 + 3.0, F - 0.1, F + 6.0))
    inner.append(box(sx0 - 3.4, sx0 + 3.4, sy0 - 3.4, sy0 + 3.4, F + 6.0, F + 7.0))
    inner.append(cyl(sx0 + 1.0, sy0 + 1.0, F + 6.9, 1.1, hw - F - 7.0 - 1.0, config.seg(20)))
    inner.append(_barrel(-ix + 3.0, -iy + 3.0, F - 0.05, 2.2, 4.8))
    house = U([body] + inner).translate((0, hcy, z_top))
    # veranda gear and rail
    yv = y_front + 0.9
    rail = handrail([(-w / 2 + 0.5, hcy - d / 2 - 0.5), (-pw / 2 + 1.0, hcy - d / 2 - 0.5), (-pw / 2 + 1.0, yv), (lad_x - 4.5, yv)], z_top, h=8.0)
    rail2 = handrail([(lad_x + 4.5, yv), (pw / 2 - 1.0, yv), (pw / 2 - 1.0, hcy - d / 2 - 0.5), (w / 2 - 0.5, hcy - d / 2 - 0.5)], z_top, h=8.0)
    gear = [pot_stack(12.0, -12.0, yaw=90.0, z=z_top), _coil(-2.0, -15.5, z_top - 0.1, 2.8, turns=3),
            _barrel(-17.5, -6.0, z_top - 0.05, 2.4, 5.2), lobster_pot(7.0, 5.0, 4.6).rotate((0, 0, 15)).translate((-15.0, -12.5, z_top - 0.1))]
    house = U([plat, house, rail, rail2] + gear)
    roof, _ = gable_roof(w, d, hw, np.random.default_rng(seed + 1), pitch=45, kind="shingle", gable="plank")
    roof = roof.translate((0, hcy, z_top))
    return {"base": base, "house": house, "roof": roof}


coast_stilt_house.open_view = (("roof",),)
coast_stilt_house.open_el = 65.0


# ------------------------------------------------------------------ Harbor Warehouse (#269)
WH_W, WH_D = 58.0, 40.0     # local frame: X along the building (gable ends at +-X), loading face at -X
WH_CX = 3.0                 # local X of the building centre (room for the hoist beam in front)
WH_H1, WH_H2 = 36.0, 32.0   # ground and upper storey wall heights


def _sack_stack(x, y, z, rng, n=3, a=0.0):
    """Sacks lying in a heap: n on the ground, one across them on top."""
    parts = [_sack(-0.0, (k - (n - 1) / 2) * 3.5, 0.0, rng.uniform(-8, 8)) for k in range(n)]
    parts.append(_sack(0.4, 0.0, 2.4, 90.0 + rng.uniform(-10, 10)))
    return U(parts).rotate((0, 0, a)).translate((x, y, z))


def _crate_stack(x, y, z, rng, a=0.0):
    """Two plank crates side by side and a third on top."""
    parts = [_crate(-3.0, 0.0, 0.0, 5.6, rot=rng.uniform(-4, 4)), _crate(3.0, 0.3, 0.0, 5.6, rot=rng.uniform(-4, 4)),
             _crate(0.2, 0.0, 5.6 * 0.85 - 0.05, 5.0, rot=rng.uniform(-8, 8))]
    return U(parts).rotate((0, 0, a)).translate((x, y, z))


def _hoist(xg, zb):
    """Hoist beam out of the loading gable at local x = xg (wall face), top at zb: a squared beam
    with a cheek brace, a block on a strop at its end and the fall rope down to a hook with a
    sling of two sacks. Local frame (gable face at -X)."""
    bh = fdm_pick(2.2, 2.6)
    beam = box(xg - 9.0, xg + 4.0, -bh / 2, bh / 2, zb - bh, zb)
    brace = rod((xg - 0.2, 0.0, zb - 9.0), (xg - 5.5, 0.0, zb - bh + 0.2), fdm_pick(0.8, 0.9), config.seg(12))
    xs = xg - 7.5
    strop = box(xs - 0.7, xs + 0.7, -0.8, 0.8, zb - bh - 1.6, zb - bh + 0.1)
    block = cyl_y(xs, zb - bh - 2.9, 1.5, -0.8, 0.8, config.seg(24))
    rr = config.r_haft(0.45)
    fall = rod((xs - 1.0, 0.0, zb - bh - 2.9), (xs - 1.0, 0.0, zb - bh - 10.5), rr, config.seg(12))
    hook = cyl(xs - 1.0, 0.0, zb - bh - 12.0, 0.45, 1.7, config.seg(12), r2=fdm_pick(0.9, 1.0))
    haul = rod((xs + 1.0, 0.0, zb - bh - 2.9), (xg - 0.3, 0.0, zb - bh - 6.0), rr, config.seg(12))   # hauling part into the loft door
    return U([beam, brace, strop, block, fall, hook, haul])


def coast_warehouse(seed=269):
    """Harbor Warehouse, 2x3. A tall warehouse with its loading gable facing the quay (front): a
    whitewashed rubble ground storey with wide double loading doors, a tarred clapboard upper storey
    with its own loading doors stacked above, and a third loading door in the gable under a hoist beam
    with a block and tackle. Crates and sacks stand on the shingle in front of the doors and fill both
    floors inside. Pieces: ground storey, removable upper storey (seats on a locating lip) and a
    removable 45-degree slate gable roof carrying the hoist."""
    rng = np.random.default_rng(seed)
    w, d = WH_W, WH_D
    h1, h2 = WH_H1, WH_H2
    F = FLOOR
    ix, iy = w / 2 - T, d / 2 - T
    # ---- ground storey (local frame, centred on x = 0 here, shifted by WH_CX below)
    faces1 = {"left": [{"kind": "door", "u": 0.0, "z0": F, "w": 16.0, "h": 30.0, "leaf": "both"}],
              "front": [{"kind": "window", "u": -12.0, "z0": 16.0, "w": 7.0, "h": 8.0, "shutters": False},
                        {"kind": "window", "u": 14.0, "z0": 16.0, "w": 7.0, "h": 8.0, "shutters": False}],
              "back": [{"kind": "door", "u": 12.0, "z0": F, "w": 11.0, "h": 30.0},
                       {"kind": "window", "u": -14.0, "z0": 16.0, "w": 7.0, "h": 8.0, "shutters": False}],
              "right": [{"kind": "window", "u": 0.0, "z0": 16.0, "w": 7.0, "h": 8.0, "shutters": False}]}
    ground = rubble_walls(w, d, h1, faces1, rng) - floor_flags(w, d, F, rng)
    inner = [_crate_stack(ix - 6.0, -iy + 5.0, F - 0.05, rng), _crate_stack(ix - 6.0, iy - 5.0, F - 0.05, rng, a=180.0),
             _sack_stack(ix - 17.0, iy - 4.0, F, rng, a=90.0), _sack_stack(2.0, -iy + 4.5, F, rng, n=2, a=90.0),
             _barrel(-ix + 15.0, iy - 3.2, F - 0.05, 2.4, 5.4), _barrel(-ix + 20.5, iy - 3.2, F - 0.05, 2.4, 5.4),
             _crate(6.0, 4.0, F - 0.05, 6.0, rot=12.0)]
    # a ladder to the upper floor along the back wall (it stops under the upper storey's floor)
    lad = ladder((-ix + 30.0, iy - 3.0, F), (-ix + 30.0, iy - 2.2, h1 - 4.0), 5.0, rungs=8, extend=0.0)
    ground = U([ground] + inner + [lad]).translate((WH_CX, 0, 0))
    # ---- upper storey
    faces2 = {"left": [{"kind": "door", "u": 0.0, "z0": F, "w": 11.0, "h": 24.0, "leaf": "both"}],
              "front": [{"kind": "window", "u": -14.0, "z0": 12.0, "w": 7.0, "h": 9.0},
                        {"kind": "window", "u": 12.0, "z0": 12.0, "w": 7.0, "h": 9.0}],
              "back": [{"kind": "window", "u": -12.0, "z0": 12.0, "w": 7.0, "h": 9.0},
                       {"kind": "window", "u": 14.0, "z0": 12.0, "w": 7.0, "h": 9.0}],
              "right": [{"kind": "window", "u": 0.0, "z0": 12.0, "w": 7.0, "h": 9.0}]}
    upper = walls(w, d, h2, faces2, "plank", rng) - floorboards(w, d, F)
    # trap hatch over the ground-floor ladder
    hx0 = -ix + 30.0
    hatch = box(hx0 - 4.0, hx0 + 4.0, iy - 6.0, iy + 0.1, -1, F + 1)
    upper = upper - hatch
    up = [upper, lip_frame(w, d, 0.0, 3.0) - hatch,
          _crate_stack(ix - 6.0, -iy + 5.0, F - 0.05, rng, a=0.0), _sack_stack(ix - 6.0, iy - 6.0, F, rng, a=0.0),
          _sack_stack(-4.0, -iy + 4.5, F, rng, n=2, a=90.0), _crate(8.0, 5.0, F - 0.05, 5.6, rot=-8.0),
          _barrel(-ix + 6.0, iy - 3.2, F - 0.05, 2.3, 5.0)]
    upper = U(up).translate((WH_CX, 0, h1))
    # ---- roof with the gable loading door and the hoist
    HT = h1 + h2
    gdoor = {"kind": "door", "u": 0.0, "z0": HT + 2.0, "w": 9.0, "h": 11.0}
    roof, info = gable_roof(w, d, HT, np.random.default_rng(seed + 1), pitch=45, kind="slate", gable="plank")
    # loft loading door in the -X gable, cut and dressed after the gable's plank grooves
    place = lambda m: m.rotate((0, 0, -90)).translate((-w / 2, 0, 0))
    roof = U([roof - place(opening_cut(gdoor)), place(opening_dress(gdoor, "plank"))])
    hoist = _hoist(-w / 2, HT + 16.5)
    roof = U([roof, hoist]).translate((WH_CX, 0, 0))
    # ---- into the world frame: the loading gable (local -X) faces the front (-Y)
    rot = lambda m: m.rotate((0, 0, 90))
    ground, upper, roof = rot(ground), rot(upper), rot(roof)
    hx, hy = G - 0.2, 1.5 * G - 0.2
    yf = -w / 2 + WH_CX                                   # world y of the loading face
    yard = [_crate_stack(-14.0, yf - 6.0, SH - 0.05, rng, a=8.0), _sack_stack(14.0, yf - 6.0, SH, rng, a=-6.0),
            _crate(2.0, yf - 7.6, SH - 0.05, 5.4, rot=20.0), _coil(17.0, yf - 9.0, SH - 0.1, 2.4, turns=2),
            _barrel(-20.5, yf + 4.0 - 0.0 - 9.0, SH - 0.05, 2.2, 4.8)]
    keep = U([box(-d / 2 - 2.5, d / 2 + 2.5, yf - 1.5, yf + w + 1.0, -1, 80), box(-21.0, -7.0, yf - 10.5, yf, -1, 80),
              box(7.0, 21.0, yf - 10.5, yf, -1, 80), box(-2.0, 6.0, yf - 11.5, yf - 3.5, -1, 80),
              box(14.0, 20.0, yf - 12.0, yf - 6.0, -1, 80), box(-23.5, -17.5, yf - 8.5, yf - 2.0, -1, 80),
              box(-10.0, 10.0, yf - 4.0, yf, -1, 80)])
    plate = shingle_plate(hx, hy, rng, keep, n=36)
    ground = U([plate, ground] + yard)
    return {"ground": ground, "upper": upper, "roof": roof}


coast_warehouse.open_view = (("roof", "upper"), ("roof",))
coast_warehouse.open_el = 65.0


COAST_SHORE = {
    "coast_sea_shrine": ("Sea Shrine", (2, 2), coast_sea_shrine),
    "coast_stilt_house": ("Stilt House", (2, 2), coast_stilt_house),
    "coast_warehouse": ("Harbor Warehouse", (2, 3), coast_warehouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/coast_shore.py",
#  "items": [
#   {"id": "village:coast_sea_shrine", "name": "Sea Shrine", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/coast_sea_shrine.jpg", "function": "coast_sea_shrine",
#    "tags": {
#     "environment": ["coast", "temple"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_stilt_house", "name": "Stilt House", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/coast_stilt_house.jpg", "function": "coast_stilt_house",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_warehouse", "name": "Harbor Warehouse", "kind": "building", "grid_w": 2, "grid_h": 3, "preview": "dnd-minis/previews/village/coast_warehouse.jpg", "function": "coast_warehouse",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}}
#  ]}
# ///

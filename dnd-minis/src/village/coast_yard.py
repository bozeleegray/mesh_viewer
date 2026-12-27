"""Coastal Fishing Village (#251): Wooden Dock (#257), Boathouse (#258) and Shipwright's Slipway (#259).
Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Water base from swamp.py; pile, footing, brace, ladder and pin parts from stilts.py; the plank deck,
rope and coil from swamp_walks.py; lobster pots and log pile from coast_kit.py; the quay deck height
from coast_harbor.py, so the dock deck is level with the Stone Quay. Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.coast_harbor import QZ, glass_float
from village.coast_kit import lobster_pot, log_pile, pot_stack
from village.stilts import cross_brace, footing, ladder, lashing, round_pile, square_stilt
from village.swamp import WATER, water_plate
from village.swamp_dock import _mooring_post
from village.swamp_walks import EDGE, PLANK, _coil, _deck, _net, _rope, deck_h
from village.swamp_water import _barrel, _crate
from village.vkit import G, T, D, U, box, cyl, cyl_x, cyl_y, gable_roof, prism, rod, walls

AXZ = np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float)     # prism (x, z) profile extruded along Y


def _hull(*parts):
    return Manifold.batch_hull(list(parts))


def _pebbles(x0, x1, y0, y1, z, rng, keep, n):
    """n flattened rounded pebbles strewn over x0..x1, y0..y1 on a surface at z, none touching keep."""
    s = Manifold.sphere(1.0, config.seg(16))
    out, placed = [], 0
    for _ in range(n * 8):
        if placed >= n:
            break
        r = rng.uniform(0.9, 1.7) * fdm_pick(1.0, 1.2)
        x, y = rng.uniform(x0 + r + 0.6, x1 - r - 0.6), rng.uniform(y0 + r + 0.6, y1 - r - 0.6)
        p = s.scale((r, r * rng.uniform(0.6, 0.95), fdm_pick(0.55, 0.75))).rotate((0, 0, rng.uniform(0, 180)))
        p = p.translate((x, y, z - 0.15))
        if keep is None or (p ^ keep).is_empty():
            out.append(p)
            placed += 1
    return U(out) if out else None


# ------------------------------------------------------------------ rowing boat
def rowing_boat(L=20.0, W=8.0, h=4.0, oars=True):
    """Clinker-style rowing boat at the origin, bow toward +X, keel bottom at z = 0: a flat-floored
    hull with a raked transom and a fine bow, wall fdm 1.3 / 1.6 mm, two thwarts, a stern seat and
    (oars=True) a pair of oars lying on the thwarts. Solid hull, open on top."""
    wt = fdm_pick(1.3, 1.6)

    def hull(dx, dy, dz, top):
        hw_ = lambda v: max(v - dy, 0.05)
        return _hull(box(-L / 2 + dx, -L / 2 + dx + 0.01, -hw_(W * 0.34), hw_(W * 0.34), 1.0 + dz, top),
                     box(-L * 0.2, L * 0.12, -hw_(W / 2), hw_(W / 2), h - 0.01, top),
                     box(-L * 0.32 + dx, L * 0.2 - dx, -hw_(W * 0.24), hw_(W * 0.24), dz, dz + 0.01),
                     box(L / 2 - 0.01 - 2.5 * dx, L / 2 - 2.5 * dx, -max(0.35 - dy, 0.01), max(0.35 - dy, 0.01), 1.6 + dz, top))

    outer = hull(0, 0, 0, h)
    boat = outer - hull(wt, wt, wt, h + 3)
    parts = [boat]
    th = fdm_min(0.9, 1.1)
    for xt in (-L * 0.12, L * 0.1):                                                         # thwarts
        parts.append(box(xt - 1.1, xt + 1.1, -W / 2, W / 2, h - 1.0 - th, h - 1.0) ^ outer)
    parts.append(box(-L / 2 + 0.5, -L / 2 + 3.2, -W / 2, W / 2, h - 1.0 - th, h - 1.0) ^ outer)  # stern seat
    # strakes: shallow lands along the outside of the hull (resin only)
    if not config.FDM:
        for zl in (h * 0.38, h * 0.68):
            parts.append((hull(-0.25, -0.25, -0.25, h) - hull(0, 0, 0, h + 3)) ^ box(-L, L, -W, W, zl, zl + 0.6))
    if oars:
        r = config.r_haft(0.5)
        zo = h - 1.0 + r - 0.25
        ors = []
        for sy in (-1, 1):
            a, b = (-L * 0.36, sy * 0.9, zo), (L * 0.18, sy * 1.4, zo)
            ors.append(rod(a, b, r, config.seg(12)))
            tb = fdm_min(0.7, 1.0)
            ors.append(box(-L * 0.36 - 0.6, -L * 0.36 + 4.0, sy * 0.9 - 0.8, sy * 0.9 + 0.8, zo - tb / 2, zo + tb / 2))
        parts.append(U(ors) ^ outer)
    return U(parts)


# ------------------------------------------------------------------ Wooden Dock (#257)
DHW = 8.5                       # half-width of the dock walkway
DPR = 1.6                       # dock pile radius
DPILES = [(x, y) for y in (-6.0, 6.0) for x in (-6.5, 6.5)]


def _dock_zp():
    """Pile-top height: the deck top lands at the Stone Quay deck height QZ."""
    return QZ - deck_h()


def _dock_base(rng, posts=(), extra=()):
    """One-square water base for a dock module: plate, four log piles to the deck underside with
    locating pins and stone footings, X braces along both pile rows, and mooring posts at `posts`."""
    zp = _dock_zp()
    plate = water_plate(1, 1, rng, piles=[(x, y, DPR) for x, y in DPILES] + [(x, y, 1.5) for x, y in posts])
    piles = [round_pile(x, y, 0.6, zp, DPR, rng) for x, y in DPILES]
    feet = [footing(x, y, WATER, DPR, rng, kind="stone") for x, y in DPILES]
    br = [cross_brace((-6.5, y), (6.5, y), 3.8, zp - fdm_pick(1.4, 1.7), DPR) for y in (-6.0, 6.0)]
    mp = [_mooring_post(x, y, QZ + 5.5, rng) for x, y in posts]
    h = G / 2 - 0.05
    return U([plate] + piles + feet + br + mp + list(extra)) ^ box(-h, h, -h, h, -1, 100)


def _dock_ladder(x, rng):
    """Pole ladder up the front (-Y) edge of the deck from the water, tied back to the pile at x."""
    zp = _dock_zp()
    lad = ladder((x, -DHW - 2.4, WATER - 0.3), (x, -DHW - 0.95, QZ), 5.0, rungs=5)
    rr = config.r_haft(0.5)
    ties = [rod((x + s * 2.5, -DHW - 1.2, zp - 2.0), (x, -6.0, zp - 2.0), rr, config.seg(12)) for s in (-1, 1)]
    return U([lad] + ties)


def coast_dock(seed=257):
    """Modular pile dock, 3x1 in three one-square modules, each a base print (water plate, four log
    piles with locating pins, stone footings, X braces, mooring posts) and a removable plank deck
    seated on the pins: a straight (exits west and east), a T junction (exits west, east and north)
    and a corner (exits west and south). The deck top stands at the Stone Quay deck height, so the
    modules join the quay as well as each other. The straight has a pole ladder down to the water;
    coiled rope, crates, a barrel and a lobster pot stand on the decks. Pieces: straight,
    straight_deck, t_junction, t_deck, corner, corner_deck."""
    rng = np.random.default_rng(seed)
    hw = DHW
    zp = _dock_zp()
    out = {}
    # ---- straight (x = -G)
    r1 = np.random.default_rng(seed + 1)
    base = _dock_base(r1, posts=[(6.0, -11.0)], extra=[_dock_ladder(-6.5, r1)])
    deck, top = _deck([(-EDGE, EDGE, -hw, hw, "x", {"x0", "x1", "y0", "y1"})], r1, z=zp, sockets=DPILES)
    zd = top - 0.1
    deck = U([deck, _coil(-4.5, 3.6, zd, 3.0, turns=3), _crate(4.5, 3.4, zd + 0.05, 5.0, rot=6.0),
              _crate(4.7, 3.3, zd + 5.0 * 0.85 - 0.05, 3.8, rot=-12.0), _crate(-0.6, -4.6, zd + 0.05, 4.2, rot=-4.0)])
    out["straight"] = base.translate((-G, 0, 0))
    out["straight_deck"] = deck.translate((-G, 0, 0))
    # ---- T junction (x = 0): exits west, east and north
    r2 = np.random.default_rng(seed + 2)
    base = _dock_base(r2, posts=[(-5.0, -11.0)])
    rects = [(-EDGE, -hw, -hw, hw, "x", {"x0", "y0", "y1"}),
             (-hw, hw, -hw, hw, "x", {"y0"}),
             (hw, EDGE, -hw, hw, "x", {"x1", "y0", "y1"}),
             (-hw, hw, hw, EDGE, "y", {"x0", "x1", "y1"})]
    deck, top = _deck(rects, r2, z=zp, sockets=DPILES)
    zd = top - 0.1
    # FDM: a crate in place of the lobster pot, whose hoops and eyes sample thin at the 1.0 mm minimum
    pot = (_crate(-3.0, -4.6, zd + 0.05, 5.0, rot=8.0) if config.FDM
           else lobster_pot(8.0, 5.6, 5.0).rotate((0, 0, 8.0)).translate((-3.0, -4.6, zd)))
    deck = U([deck, _barrel(5.0, -4.6, zd + 0.05, 2.2, 4.6), pot, _coil(4.2, 4.4, zd, 2.4, turns=2)])
    out["t_junction"] = base
    out["t_deck"] = deck
    # ---- corner (x = +G): exits west and south
    r3 = np.random.default_rng(seed + 3)
    base = _dock_base(r3, posts=[(11.0, 4.0), (4.0, 11.0)])
    rects = [(-hw, hw, -hw, hw, "x", {"x1", "y1"}),
             (-EDGE, -hw, -hw, hw, "x", {"x0", "y0", "y1"}),
             (-hw, hw, -EDGE, -hw, "y", {"x0", "x1", "y0"})]
    deck, top = _deck(rects, r3, z=zp, sockets=DPILES)
    zd = top - 0.1
    deck = U([deck, _coil(-3.8, 4.0, zd, 3.2, turns=3), _crate(4.2, 4.2, zd + 0.05, 5.0, rot=-8.0),
              _crate(4.2, -3.2, zd + 0.05, 4.0, rot=14.0)])
    out["corner"] = base.translate((G, 0, 0))
    out["corner_deck"] = deck.translate((G, 0, 0))
    return out


# ------------------------------------------------------------------ Boathouse (#258)
BH_WZ = 7.0         # top of the interior walkways and of the shingle bank behind


def _oar_on_wall(xw, sx, y0, y1, z):
    """Oar hung level on two pegs against the inner face of a side wall at x = xw (sx = +1 when the
    room lies at +X of the face): a loom from y0 to y1 with the blade at y1, the blade lying flat on
    the wall."""
    r = config.r_haft(0.5)
    xc = xw + sx * (r - 0.05)
    tb = fdm_min(0.7, 1.0)
    loom = rod((xc, y0, z), (xc, y1 - 4.5 * np.sign(y1 - y0), z), r, config.seg(12))
    yb = y1 - 5.0 * np.sign(y1 - y0)
    xa, xb = sorted((xw - sx * 0.1, xw + sx * tb))
    blade = box(xa, xb, min(yb, y1), max(yb, y1), z - 1.1, z + 1.1)
    grip = rod((xc, y0, z), (xc, y0 - 1.4 * np.sign(y1 - y0), z), r * 0.9 + 0.1, config.seg(12))
    pegs = []
    for yp in (y0 + 0.3 * (y1 - y0), y0 + 0.7 * (y1 - y0)):
        xa_, xb_ = sorted((xw - sx * 0.2, xw + sx * (2 * r + 0.6)))
        pegs.append(cyl_x(yp, z - r - fdm_pick(0.45, 0.55) + 0.1, fdm_pick(0.45, 0.55), xa_, xb_, config.seg(12)))
    return U([loom, blade, grip] + pegs)


def _lifebuoy(xw, sx, y, z, r=3.0):
    """Cork lifebuoy ring hung flat on a wall at x = xw, with four rope bands."""
    rw = fdm_pick(1.1, 1.3)
    xa, xb = sorted((xw - sx * 0.1, xw + sx * 1.6))
    ring = cyl_x(y, z, r, xa, xb, config.seg(40)) - cyl_x(y, z, r - rw, xa - 1, xb + 1, config.seg(40))
    bands = []
    xa2, xb2 = sorted((xw - sx * 0.1, xw + sx * 2.0))
    for a in (45, 135, 225, 315):
        c = (y + (r - rw / 2) * math.cos(math.radians(a)), z + (r - rw / 2) * math.sin(math.radians(a)))
        bands.append(box(xa2, xb2, c[0] - 0.6, c[0] + 0.6, c[1] - 0.6, c[1] + 0.6))
    peg = cyl_x(y, z + r - rw / 2, 0.6, xa2, xb2 + sx * 0.6, config.seg(12))
    return U([ring, peg] + bands)


def coast_boathouse(seed=258):
    """Boathouse over the water, 3x2. A clapboard boathouse on a rubble-stone plinth stands on the
    harbor water with a shingle bank behind it. The water runs into the house through a wide
    opening in the front wall whose two plank doors stand open flat against the wall; a rowing boat
    with its oars lies in the water slot between two plank walkways on low piles, with a back
    walkway across the end. On the walls: two pairs of oars and a boat hook on pegs, a coiled rope,
    a lifebuoy and a hung net with cork floats; tie beams carry a block and tackle over the slot.
    Lobster pots, a barrel and a crate stand on the walkways. A back door opens onto the shingle
    bank. Pieces: boathouse and a removable 45-degree tarred-shingle gable roof."""
    rng = np.random.default_rng(seed)
    hx, hy = 1.5 * G - 0.2, G - 0.2
    w, d, hw = 68.0, 34.0, 42.0
    by = -1.0
    WZ = BH_WZ
    SW = 10.0                                     # half-width of the water slot
    ix, iy = w / 2 - T, d / 2 - T
    plate = water_plate(3, 2, rng, piles=[(sx * 28.0, -21.5, 1.5) for sx in (-1, 1)])
    # shingle bank behind the house, its front a 45-degree beach slope into the water
    yb = by + d / 2 - 4.0
    bank = _hull(box(-hx, hx, yb, hy, 0.0, WZ), box(-hx, hx, yb - (WZ - WATER), hy, 0.0, WATER))
    faces = {"front": [{"kind": "door", "u": 0.0, "z0": WATER - 0.6, "w": 2 * SW, "h": 30.0, "leaf": "both"}],
             "back": [{"kind": "door", "u": -18.0, "z0": WZ, "w": 10.0, "h": 31.0},
                      {"kind": "window", "u": 12.0, "z0": WZ + 14.0, "w": 6.0, "h": 8.0, "shutters": False}],
             "left": [{"kind": "window", "u": 2.0, "z0": WZ + 14.0, "w": 7.0, "h": 9.0}],
             "right": [{"kind": "window", "u": 2.0, "z0": WZ + 14.0, "w": 7.0, "h": 9.0}]}
    body = walls(w, d, hw, faces, "plank", rng, plinth=WZ + 1.0)
    # walkways: west, east and back, plank-topped, on round piles at the slot edge
    walk = [box(-ix - 0.1, -SW, -iy - 0.1, iy + 0.1, 0.0, WZ), box(SW, ix + 0.1, -iy - 0.1, iy + 0.1, 0.0, WZ),
            box(-ix, ix, iy - 8.0, iy + 0.1, 0.0, WZ)]
    seams = [box(x - 0.17, x + 0.17, -iy - 1, iy - 8.0 + 0.2, WZ - 0.3, WZ + 1)
             for x in list(np.arange(-ix + PLANK, -SW - 0.5, PLANK)) + list(np.arange(SW + PLANK, ix - 0.5, PLANK))]
    seams += [box(-ix - 1, ix + 1, y - 0.17, y + 0.17, WZ - 0.3, WZ + 1) for y in np.arange(iy - 8.0 + PLANK, iy - 0.5, PLANK)]
    seams += [box(-SW + 0.2, SW - 0.2, iy - 8.0 - 0.17, iy - 8.0 + 0.17, WZ - 0.3, WZ + 1)]
    walk = D(U(walk), seams)
    piles = []
    for sx in (-1, 1):
        for y in np.arange(-iy + 3.0, iy - 8.5, 6.5):
            piles.append(cyl(sx * (SW + 0.3), y, 0.6, 1.2, WZ + 0.2 - 0.6, config.seg(20)))
    for x in (-SW + 4.0, 0.0, SW - 4.0):
        piles.append(cyl(x, iy - 8.0 - 0.3, 0.6, 1.2, WZ + 0.2 - 0.6, config.seg(20)))
    # kerb timbers along the slot edges
    kh = fdm_min(1.0, 1.1)
    kw = fdm_pick(0.8, 1.4)
    kerb = [box(-SW - kw, -SW, -iy, iy - 8.0, WZ - 0.05, WZ + kh), box(SW, SW + kw, -iy, iy - 8.0, WZ - 0.05, WZ + kh)]
    kerb.append(box(-SW, SW, iy - 8.0, iy - 8.0 + kw, WZ - 0.05, WZ + kh))
    # gear on the walls
    gear = []
    xw = -w / 2 + T
    gear.append(_oar_on_wall(xw, 1, -iy + 2.0, 6.0, WZ + 16.0))
    gear.append(_oar_on_wall(xw, 1, -iy + 3.0, 7.0, WZ + 20.5))
    bh_r = config.r_haft(0.5)                                                            # boat hook
    gear.append(rod((xw + bh_r - 0.05, -iy + 1.5, WZ + 25.0), (xw + bh_r - 0.05, 9.0, WZ + 25.0), bh_r, config.seg(12)))
    gear.append(rod((xw + bh_r - 0.05, 9.0, WZ + 25.0), (xw + bh_r - 0.05, 10.6, WZ + 26.6), bh_r, config.seg(12)))
    gear.append(rod((xw + bh_r - 0.05, 9.0, WZ + 25.0), (xw + bh_r - 0.05, 10.4, WZ + 23.8), bh_r, config.seg(12)))
    for yp in (-iy + 5.0, 5.0):
        gear.append(cyl_x(yp, WZ + 25.0 - bh_r - 0.5, 0.55, xw - 0.2, xw + 2 * bh_r + 0.5, config.seg(12)))
    gear.append(_coil(0, 0, 0, 3.2, turns=3).rotate((0, 90, 0)).translate((xw - 0.1, 11.0, WZ + 15.0)))
    gear.append(cyl_x(11.0, WZ + 15.0 + 2.2, 0.6, xw - 0.2, xw + 3.4, config.seg(12)))     # coil peg
    xe = w / 2 - T
    gear.append(_lifebuoy(xe, -1, 8.0, WZ + 19.0))
    tn = fdm_min(0.8, 1.1)
    net = _net(-iy + 1.5, 2.0, 0.0, WZ + 6.0, WZ + 24.0).rotate((0, 0, 90)).translate((xe - tn / 2 - 0.05, 0, 0))
    gear.append(net)
    gear.append(cyl_y(xe - tn - 0.5, WZ + 24.3, fdm_pick(0.6, 0.7), -iy + 0.6, 2.9, config.seg(12)))  # head rope
    s = Manifold.sphere(1.0, config.seg(16))
    for yf in np.arange(-iy + 3.0, 1.5, 3.4):                                            # cork floats
        gear.append(s.scale((fdm_pick(0.9, 1.0), 1.1, 0.8)).translate((xe - tn - 0.9, yf, WZ + 23.3)))
    for yp in (-iy + 1.0, 2.5):
        gear.append(cyl_x(yp, WZ + 25.0, 0.6, xe - tn - 2.0, xe + 0.2, config.seg(12)))
    # tie beams across the house with a block and tackle over the slot
    tbh = fdm_pick(1.8, 2.0)
    zt = hw - 7.0
    for yt in (-6.0, 6.0):
        gear.append(box(-w / 2 + 0.5, w / 2 - 0.5, yt - tbh / 2, yt + tbh / 2, zt, zt + tbh))
    gear.append(box(-1.0, 1.0, -6.7, -5.3, zt - 1.4, zt + 0.1))                              # strop
    gear.append(cyl_y(0.0, zt - 2.6, 1.4, -6.7, -5.3, config.seg(24)))                       # block
    gear.append(rod((0.9, -6.0, zt - 2.6), (0.9, -6.0, WZ + 12.0), config.r_haft(0.45), config.seg(12)))
    gear.append(cyl(0.9, -6.0, WZ + 10.0, 0.4, 2.1, config.seg(12), r2=fdm_pick(0.9, 1.0)))     # hook
    gear.append(rod((-0.9, -6.0, zt - 2.6), (-SW - 3.0, -6.0, WZ + 0.5), config.r_haft(0.45), config.seg(12)))
    gear.append(cyl(-SW - 3.0, -6.0, WZ - 0.1, 1.0, 1.4, config.seg(16)))                    # cleat post
    # on the walkways: lobster pots, a barrel, a crate and a rope coil
    floor = [pot_stack(21.0, -9.5, yaw=0.0, z=WZ), _barrel(-24.0, -10.0, WZ - 0.05, 2.6, 5.4),
             _barrel(-24.5, -4.2, WZ - 0.05, 2.2, 4.6), _crate(24.0, 10.0, WZ - 0.05, 5.0, rot=10.0),
             _coil(-14.0, 11.5, WZ - 0.1, 3.0, turns=3)]
    # the rowing boat in the slot, bow to the doors
    boat = rowing_boat(19.0, 8.0, 4.0).rotate((0, 0, -90)).translate((0.0, -5.0, WATER - 0.9))
    house = U([body, walk, boat] + piles + kerb + gear + floor).translate((0, by, 0))
    # outside: mooring posts in front, stepping stones and a float on the bank
    posts = [_mooring_post(sx * 28.0, -21.5, WZ + 6.0, rng) for sx in (-1, 1)]
    stones = [s.scale((2.4, 1.8, 0.6)).rotate((0, 0, a)).translate((x, y, WZ - 0.2))
              for x, y, a in ((17.5, 19.0, 10), (19.0, 23.0, -15))]
    flt = glass_float(-26.0, 21.0, WZ)
    yard = [_coil(30.0, 21.0, WZ - 0.1, 2.8, turns=2), flt]
    keep = U([box(-w / 2 - 1, w / 2 + 1, by - d / 2 - 1, by + d / 2 + 0.5, -1, 80)] + stones + [y for y in yard if y is not None])
    peb = _pebbles(-hx, hx, by + d / 2 + 0.5, hy, WZ, rng, keep, 45)
    base = U([plate, bank, house, peb] + posts + stones + yard)
    roof, _ = gable_roof(w, d, hw, np.random.default_rng(seed + 1), pitch=45, kind="shingle", gable="plank")
    return {"boathouse": base, "roof": roof.translate((0, by, 0))}


coast_boathouse.open_view = (("roof",),)
coast_boathouse.open_el = 70.0


# ------------------------------------------------------------------ Shipwright's Slipway (#259)
SW_GZ = 5.0         # yard ground height
SW_XB = 30.0        # east edge of the yard top; a beach slope runs down into the water beyond it
SL_Y0, SL_Y1 = -13.0, 9.0
SL_YC = (SL_Y0 + SL_Y1) / 2


def _frame_pts(x, zk, xm=5.0, hl=22.0):
    """Points (y offset, z) of half a hull frame at station x, from the keel to the sheer."""
    f = (x - xm) / hl
    B = 9.0 * math.sqrt(max(0.15, 1.0 - f * f))
    H = 13.0 + 2.5 * f * f
    pts = []
    for k in range(7):
        a = k / 6 * math.pi / 2
        pts.append((B * math.sin(a), zk + 2.0 + H * (1 - math.cos(a))))
    pts.append((B * 0.96, zk + 2.0 + H + 2.4))
    return pts


def _hull_frame(rng, zk):
    """The hull on the slip: keel, raked sternpost, curved stem, ten frames, two ribbands a side and
    the garboard and next strakes planked."""
    GZ = SW_GZ
    yc = SL_YC
    kx0, kx1 = -14.0, 24.0
    parts = [box(kx0, kx1, yc - 0.9, yc + 0.9, zk, zk + 2.4)]                              # keel
    rs = config.r_haft(0.9)
    parts.append(rod((kx0 + 0.6, yc, zk + 0.5), (kx0 - 2.6, yc, zk + 19.0), rs, config.seg(16)))  # sternpost
    stem = []
    for k in range(7):
        t = k / 6 * math.pi / 2
        stem.append((kx1 - 0.6 + 6.5 * math.sin(t), yc, zk + 1.2 + 19.0 * (1 - math.cos(t))))
    for a, b in zip(stem[:-1], stem[1:]):
        parts.append(rod(a, b, rs, config.seg(16)))
        parts.append(Manifold.sphere(rs, config.seg(16)).translate(b))
    rr = fdm_pick(0.6, 0.7)
    stations = list(np.arange(-11.0, 22.5, 3.6))
    frames = []
    for x in stations:
        pts = _frame_pts(x, zk)
        side = []
        for sy in (-1, 1):
            P = [(x, yc + sy * yy, zz) for yy, zz in pts]
            side.append(P)
            for a, b in zip(P[:-1], P[1:]):
                parts.append(rod(a, b, rr, config.seg(12)))
            for p in P[1:-1]:
                parts.append(Manifold.sphere(rr, config.seg(12)).translate(p))
        frames.append(side)
    # ribbands: battens along each side through the frames
    rb = config.r_haft(0.55)
    for si in (0, 1):
        for k in (4, 6):
            pts = [f[si][k] for f in frames]
            for a, b in zip(pts[:-1], pts[1:]):
                parts.append(rod(a, b, rb, config.seg(12)))
            a0 = pts[0]
            parts.append(rod(a0, (a0[0] - 2.5, a0[1], a0[2]), rb, config.seg(12)))
    # planking: garboard and next strake both sides, a third strake on the near (south) side aft
    pr = fdm_pick(0.45, 0.6)
    sp = Manifold.sphere(pr, config.seg(10))
    for si in (0, 1):
        for k in range(3 if si == 0 else 2):
            n = len(frames) if k < 2 else 6
            for i in range(n - 1):
                q = [frames[i][si][k], frames[i][si][k + 1], frames[i + 1][si][k], frames[i + 1][si][k + 1]]
                parts.append(_hull(*[sp.translate(p) for p in q]))
    # shores: props from the yard to the frames
    rsh = config.r_haft(0.6)
    for x, sy, fy in ((-7.4, -1, -18.0), (3.4, -1, -18.0), (14.2, -1, -18.0), (-3.8, 1, 11.0), (10.6, 1, 11.0)):
        i = int(np.argmin([abs(s - x) for s in stations]))
        p = frames[i][0 if sy < 0 else 1][4]
        foot = (p[0], fy, GZ - 0.2)
        parts.append(rod(foot, p, rsh, config.seg(12)))
        parts.append(box(p[0] - 1.4, p[0] + 1.4, fy - 1.4, fy + 1.4, GZ - 0.1, GZ + 0.7))
    # keel blocks: two crossed timbers and a wedge under the keel at each station
    for x in (-12.0, -5.0, 2.0, 9.0, 16.0, 22.0):
        z0 = GZ + 1.9
        parts.append(box(x - 1.5, x + 1.5, yc - 6.6, yc + 6.6, z0, z0 + 1.6))
        parts.append(box(x - 3.0, x + 3.0, yc - 1.4, yc + 1.4, z0 + 1.5, zk + 0.05))
    return U(parts)


def _scaffold(rng):
    """Scaffold along the north side of the hull: two rows of squared posts, a plank stage on
    ledgers, a guard rail, diagonal braces and a ladder up the west end."""
    GZ = SW_GZ
    zs = GZ + 13.0
    s = fdm_pick(1.6, 1.8)
    xs = (-12.0, 2.0, 16.0)
    parts = []
    for y in (13.0, 20.0):
        for x in xs:
            parts.append(square_stilt(x, y, GZ - 0.2, GZ + 23.0, s, rng, pin=False))
        parts.append(box(-13.5, 17.5, y - 0.9, y + 0.9, zs - 1.6, zs))                    # ledger
    stage = box(-13.5, 17.5, 12.0, 21.0, zs - 0.05, zs + 1.2)
    seams = [box(-14, 18, y - 0.17, y + 0.17, zs + 0.9, zs + 2) for y in np.arange(12.0 + 2.2, 21.0 - 0.5, 2.2)]
    seams += [box(x - 0.17, x + 0.17, y0, y1, zs + 0.9, zs + 2) for x, y0, y1 in ((-4.0, 12.0, 16.4), (9.5, 16.4, 21.0))]
    parts.append(D(stage, seams))
    rr = config.r_haft(0.55)
    for z in (zs + 5.0, GZ + 22.5):                                                        # guard rails
        parts.append(rod((-12.0, 20.0 + s / 2 + rr - 0.1, z), (16.0, 20.0 + s / 2 + rr - 0.1, z), rr, config.seg(12)))
    for xa, xb in ((-12.0, 2.0), (2.0, 16.0)):                                             # braces
        parts.append(rod((xa, 20.0 + s / 2 + rr - 0.1, GZ + 1.0), (xb, 20.0 + s / 2 + rr - 0.1, zs - 2.0), rr, config.seg(12)))
    parts.append(ladder((-18.5, 16.5, GZ - 0.2), (-13.8, 16.5, zs + 1.2), 4.4, rungs=5))
    return U(parts)


def _steam_shed(rng):
    """Lean-to shed in the north-west corner: plank back wall, two front posts and a 45-degree
    shingled lean-to roof over a long steam box on trestles, fed by a pipe from a boiler on a
    stone firebox whose chimney rises through the roof."""
    GZ = SW_GZ
    x0, x1 = -50.0, -26.5
    parts = []
    back = box(x0 + 0.5, x1 - 0.5, 23.0, 24.8, GZ - 0.1, GZ + 30.0)
    grooves = [box(x - 0.17, x + 0.17, 22.7, 23.3, GZ, GZ + 30.1) for x in np.arange(x0 + 2.8, x1 - 1.0, 2.6)]
    parts.append(D(back, grooves))
    zf = GZ + 16.4
    yf = 10.5
    tv = 1.8 / math.cos(math.radians(45))
    run = 24.8 - yf
    roof = prism([(yf, zf), (24.8, zf + run), (24.8, zf + run + tv), (yf, zf + tv)], x0, x1)
    grooves = []
    d = np.array([1.0, 1.0]) / math.sqrt(2)
    n = np.array([-1.0, 1.0]) / math.sqrt(2)
    e0 = np.array([yf, zf + tv])
    for s_ in np.arange(2.0, run * math.sqrt(2) - 1.5, 2.4):
        P = e0 + s_ * d
        q = [P - 0.17 * d - 0.3 * n, P + 0.17 * d - 0.3 * n, P + 0.17 * d + n, P - 0.17 * d + n]
        grooves.append(prism([tuple(v) for v in q], x0 - 1, x1 + 1))
    parts.append(D(roof, grooves))
    ps = fdm_pick(1.6, 1.8)
    for x in (x0 + 1.5, x1 - 1.5):
        parts.append(square_stilt(x, 12.0, GZ - 0.2, zf + 1.5 + 0.6, ps, rng, pin=False))
    # firebox (stone), boiler and chimney
    fb = box(-49.0, -43.5, 14.5, 21.5, GZ - 0.1, GZ + 6.0)
    mouth = U([box(-47.4, -45.1, 14.0, 17.5, GZ - 0.2, GZ + 2.6), cyl_y(-46.25, GZ + 2.6, 1.15, 14.0, 17.5, config.seg(24))])
    joints = [box(-49.5, -43.0, 14.2, 22.0, z - 0.17, z + 0.17) - box(-48.7, -43.8, 14.8, 21.2, 0, 20) for z in (GZ + 2.0, GZ + 4.0)]
    parts.append(D(fb, [mouth] + joints))
    for k in range(4):
        parts.append(Manifold.sphere(1.0, config.seg(12)).scale((0.9, 0.7, 0.5))
                     .translate((-46.25 + rng.uniform(-0.7, 0.7), 16.8 + rng.uniform(-0.5, 0.8), GZ + 0.2)))
    parts.append(cyl(-46.25, 18.0, GZ + 5.9, 2.8, 6.2, config.seg(32)))                    # boiler
    parts.append(Manifold.sphere(2.8, config.seg(32)).scale((1, 1, 0.45)).translate((-46.25, 18.0, GZ + 12.0)))
    for z in (GZ + 7.6, GZ + 10.4):
        parts.append(cyl(-46.25, 18.0, z, 3.15, fdm_min(0.8, 1.0), config.seg(32)))
    zc_top = zf + (18.0 - yf) + tv + 4.0
    parts.append(cyl(-46.25, 18.0, GZ + 12.5, 1.1, zc_top - GZ - 12.5, config.seg(20)))       # chimney
    parts.append(cyl(-46.25, 18.0, zc_top - 0.1, 1.8, 1.2, config.seg(20)))
    # steam box on two trestles, with a door at the east end and a pipe from the boiler
    sb = box(-41.5, -29.0, 14.5, 19.5, GZ + 6.5, GZ + 11.0)
    sg = [box(-42, -28.5, 14.2, 14.8, z - 0.17, z + 0.17) for z in (GZ + 8.0, GZ + 9.5)]
    parts.append(D(sb, sg))
    for x in (-40.0, -33.0):
        parts.append(box(x - 0.5, x + 0.5, 14.3, 19.7, GZ + 6.4, GZ + 11.2))              # iron bands
    door = box(-29.1, -28.0, 14.9, 19.1, GZ + 6.9, GZ + 10.6)
    hinges = [box(-28.3, -27.7, 14.7, 19.3, z, z + fdm_min(0.7, 1.0)) for z in (GZ + 7.4, GZ + 9.6)]
    parts += [door] + hinges
    rp = config.r_haft(0.6)
    parts.append(rod((-44.0, 18.0, GZ + 10.4), (-41.4, 17.0, GZ + 9.0), rp, config.seg(12)))
    rl = config.r_haft(0.7)
    for x in (-39.0, -31.5):
        parts.append(rod((x, 13.6, GZ - 0.2), (x, 15.6, GZ + 6.6), rl, config.seg(12)))
        parts.append(rod((x, 20.4, GZ - 0.2), (x, 18.4, GZ + 6.6), rl, config.seg(12)))
        parts.append(rod((x, 14.4, GZ + 3.0), (x, 19.6, GZ + 3.0), rl, config.seg(12)))
    return U(parts)


def _plank_stack(x0, x1, y0, y1, z, layers):
    """Sawn planks stacked to season: bearers on the ground, then layers of planks along X spaced
    by stickers across them."""
    pw = 1.6
    gap = fdm_pick(0.5, 0.8)
    n = int((y1 - y0 + gap) // (pw + gap))
    xs = (x0 + 1.5, (x0 + x1) / 2, x1 - 1.5)
    parts = [box(x - 0.7, x + 0.7, y0 - 0.3, y1 + 0.3, z - 0.1, z + 1.2) for x in xs]
    zz = z + 1.2
    for k in range(layers):
        for i in range(n):
            ya = y0 + i * (pw + gap)
            parts.append(box(x0 + (0.4 if (i + k) % 2 else 0.0), x1 - (0.0 if (i + k) % 2 else 0.6), ya, ya + pw, zz - 0.05, zz + 1.0))
        zz += 1.0
        if k < layers - 1:
            parts += [box(x - 0.5, x + 0.5, y0 - 0.2, y1 + 0.2, zz - 0.05, zz + 0.8) for x in xs]
            zz += 0.8
    return U(parts)


def _sawhorse(x, y, z, rng):
    """Saw horse with a log across it and a frame saw resting in the cut."""
    rl = config.r_haft(0.6)
    parts = [box(x - 4.0, x + 4.0, y - 0.7, y + 0.7, z + 5.0, z + 6.2)]
    for sx in (-1, 1):
        for sy in (-1, 1):
            parts.append(rod((x + sx * 3.0, y + sy * 2.2, z - 0.1), (x + sx * 2.6, y, z + 5.2), rl, config.seg(12)))
    log = cyl_y(x + 1.0, z + 6.2 + 1.5 - 0.15, 1.5, y - 7.0, y + 5.0, config.seg(24))
    cut = box(x + 0.5, x + 1.5, y - 4.0 - 0.17, y - 4.0 + 0.17, z + 7.2, z + 10)
    parts.append(D(log, [cut]))
    return U(parts)


def coast_shipwright(seed=259):
    """Shipwright's slipway, 4x2. A timber slipway on a gravel yard runs east into the harbor: a
    level bed of sleepers and two ways, then an inclined ramp whose foot lies under the water at the
    slip end. On the slip a hull is in frame on keel blocks: keel, raked sternpost, curved stem, ten
    frames tied by ribbands, the lower strakes planked, and shores propping it from the yard. A
    scaffold with a plank stage and ladder stands along its north side. In the north-west corner a
    lean-to steam box shed (firebox, boiler, chimney, steam box on trestles); in the south-west a
    stack of seasoning planks, a log pile and a saw horse with a log. A rowing boat is moored in the
    water off the yard. One piece (solid scenery): slipway."""
    rng = np.random.default_rng(seed)
    GZ, XB = SW_GZ, SW_XB
    hx, hy = 2 * G - 0.2, G - 0.2
    plate = water_plate(4, 2, rng, piles=[(33.0, -21.0, 1.5)])
    yard = _hull(box(-hx, XB, -hy, hy, 0.0, GZ), box(-hx, XB + 5.0, -hy, hy, 0.0, WATER - 0.4))
    # slip: level bed of sleepers from x = -24 to the yard edge, then the ramp into the water
    ztop = GZ + 1.2
    bed = box(-24.0, XB, SL_Y0, SL_Y1, GZ - 0.1, ztop)
    sleepers = [box(x - 0.17, x + 0.17, SL_Y0 - 1, SL_Y1 + 1, ztop - 0.3, ztop + 1) for x in np.arange(-21.0, XB - 0.5, 3.2)]
    bed = D(bed, sleepers)
    ramp = prism([(XB - 0.5, 0.0), (hx, 0.0), (hx, 1.4), (XB - 0.5, ztop)], SL_Y0, SL_Y1, A=AXZ)
    ways = []
    for yw in (SL_YC - 5.5, SL_YC + 5.5):
        ways.append(box(-24.0, XB, yw - 1.0, yw + 1.0, ztop - 0.1, ztop + 0.8))
        ways.append(prism([(XB - 0.5, ztop - 0.1), (hx, 1.3), (hx, 2.1), (XB - 0.5, ztop + 0.8)], yw - 1.0, yw + 1.0, A=AXZ))
    zk = GZ + 5.0                 # keel underside: on the keel blocks that bridge the two ways
    hull = _hull_frame(rng, zk)
    scaffold = _scaffold(rng)
    shed = _steam_shed(rng)
    stack = _plank_stack(-48.0, -31.0, -23.5, -16.0, GZ, 4)
    logs = log_pile(-48.0, -37.0, -12.5, -5.5, GZ, 3, rng)
    horse = _sawhorse(-31.0, -8.0, GZ, rng)
    # moored rowing boat off the yard, roped to a post at the foot of the beach
    boat = rowing_boat(14.0, 6.0, 3.4).translate((43.0, -19.5, WATER - 0.8))
    post = _mooring_post(33.0, -21.0, GZ + 5.0, rng)
    rope = _rope((33.0, -19.9, GZ + 3.0), (36.6, -19.5, WATER - 0.8 + 3.4 + 0.1), 0.8, config.r_haft(0.45))
    keep = U([box(-25.0, XB + 6, SL_Y0 - 1, SL_Y1 + 1, -1, 80), box(-21.0, 19.5, 10.5, 22.5, -1, 80),
              box(-50.6, -25.5, 4.0, 25.2, -1, 80), box(-49.0, -29.5, -24.5, -3.5, -1, 80),
              box(-36.0, -25.5, -16.0, -1.0, -1, 80)] + [box(x - 2, x + 2, fy - 2, fy + 2, -1, 80)
                                                        for x, fy in ((-7.4, -18.0), (3.4, -18.0), (14.2, -18.0))])
    peb = _pebbles(-hx, XB - 0.5, -hy, hy, GZ, rng, keep, 70)
    slip = U([plate, yard, bed, ramp, hull, scaffold, shed, stack, logs, horse, boat, post, rope, peb] + ways)
    return {"slipway": slip}


COAST_YARD = {
    "coast_dock": ("Wooden Dock", (3, 1), coast_dock),
    "coast_boathouse": ("Boathouse", (3, 2), coast_boathouse),
    "coast_shipwright": ("Shipwright's Slipway", (4, 2), coast_shipwright),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/coast_yard.py",
#  "items": [
#   {"id": "village:coast_boathouse", "name": "Boathouse", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/coast_boathouse.jpg", "function": "coast_boathouse",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_dock", "name": "Wooden Dock", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/coast_dock.jpg", "function": "coast_dock",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_shipwright", "name": "Shipwright's Slipway", "kind": "building", "grid_w": 4, "grid_h": 2, "preview": "dnd-minis/previews/village/coast_shipwright.jpg", "function": "coast_shipwright",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}}
#  ]}
# ///

"""Coastal Fishing Village (#251): Fisherman's Cottage (#252), Net Loft (#253) and Smokehouse (#261).
Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Base plate, rubble walls, nets, floats, lobster pots, log pile and hung fish come from coast_kit.py;
wall shells, openings and gable roofs from vkit.py; the louvred cowl from brewhouse.py.
Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.coast_kit import (SH, chopping_block, glass_float, hanging_fish, log_pile, pot_stack, rubble_walls,
                               shingle_plate, wall_net)
from village.swamp_walks import _coil, _net
from village.vkit import (FLOOR, G, T, D, U, box, cyl, cyl_x, cyl_y, floorboards, gable_roof, on_face,
                          prism, rod, walls)


def _hull(*parts):
    return Manifold.batch_hull(list(parts))


# ------------------------------------------------------------------ Fisherman's Cottage (#252)
def coast_cottage(seed=252):
    """Fisherman's cottage, 2x2. Low whitewashed rubble-stone walls with a stone-dressed door and two
    small windows, set back on a shingle plot. A net with cork floats hangs on pegs on the east gable
    wall; three lobster pots, a rope coil and a glass float lie by the door. Inside: flagged floor, a
    hearth with a pot hanger on the west wall, a table with a bench and a box bed. Two pieces: cottage
    and a removable 45-degree slate gable roof with a stone chimney stack."""
    rng = np.random.default_rng(seed)
    w, d, hw = 40.0, 28.0, 37.0
    dy = 8.0                                    # body set back so the plot lies in front of it
    faces = {"front": [{"kind": "door", "u": 6.0, "z0": FLOOR, "w": 11.0, "h": 31.0},
                       {"kind": "window", "u": -10.0, "z0": 15.0, "w": 7.0, "h": 9.0, "shutters": False}],
             "back": [{"kind": "window", "u": 4.0, "z0": 15.0, "w": 7.0, "h": 9.0, "shutters": False}]}
    body = rubble_walls(w, d, hw, faces, rng)
    # net on the east end wall (face "right": u = +local runs toward +Y)
    net = on_face(wall_net(-10.0, 9.0, 10.0, 26.0, rng), "right", w, d)
    body = U([body, net]).translate((0, dy, 0))

    ix, iy = w / 2 - T, d / 2 - T
    F = FLOOR
    inside = []
    # hearth on the west wall: raised stone hearth, back, hood and a pot on a crane
    hx0 = -ix
    inside.append(box(hx0, hx0 + 4.0, -5.0, 5.0, F - 0.1, F + 1.6))                        # hearth stone
    inside.append(box(hx0, hx0 + 2.0, -5.0, 5.0, F - 0.1, F + 14.0))                       # fire back
    inside.append(_hull(box(hx0, hx0 + 4.5, -5.5, 5.5, F + 14.0, F + 15.0),
                        box(hx0, hx0 + 0.1, -3.0, 3.0, F + 19.0, F + 19.1)))               # hood
    inside.append(cyl(hx0 + 3.0, 0.0, F + 1.5, 1.5, 1.8, config.seg(24)))                   # pot
    inside.append(rod((hx0 + 0.5, -1.0, F + 12.5), (hx0 + 3.0, 0.0, F + 3.3), config.r_haft(0.45), config.seg(12)))
    if not config.FDM:
        for k in range(3):                                                                # logs on the fire
            inside.append(rod((hx0 + 2.2, -2.5 + k * 1.2, F + 1.9), (hx0 + 3.6, -2.0 + k * 1.2, F + 2.1), 0.5, config.seg(10)))
    # table and bench
    tt = fdm_min(1.2, 1.4)
    inside.append(box(-6.0, 6.0, -1.0, 6.0, F + 8.5 - tt, F + 8.5))
    for x in (-5.4, 4.2):
        for y in (-0.4, 4.2):
            inside.append(box(x, x + 1.2, y, y + 1.2, F - 0.1, F + 8.5 - tt + 0.05))
    inside.append(box(-5.5, 5.5, -4.6, -2.6, F + 4.8, F + 4.8 + tt))
    for x in (-5.0, 3.8):
        inside.append(box(x, x + 1.2, -4.4, -2.8, F - 0.1, F + 4.9))
    # box bed in the north-east corner, with a blanket
    inside.append(box(ix - 9.0, ix, iy - 16.0, iy, F - 0.1, F + 5.0))
    inside.append(box(ix - 9.0, ix, iy - 16.0, iy - 15.0, F - 0.1, F + 9.0))               # foot board
    inside.append(_hull(box(ix - 8.6, ix - 0.4, iy - 14.6, iy - 4.5, F + 4.9, F + 5.9),
                        box(ix - 8.2, ix - 0.8, iy - 14.2, iy - 5.0, F + 6.3, F + 6.4)))   # blanket
    inside.append(_hull(box(ix - 7.5, ix - 1.5, iy - 3.8, iy - 0.6, F + 4.9, F + 5.5),
                        box(ix - 7.0, ix - 2.0, iy - 3.3, iy - 1.1, F + 6.8, F + 6.9)))    # bolster
    inside = U(inside).translate((0, dy, 0))

    # floor joints (flagstones)
    flags = []
    for y in np.arange(-iy + 4.5, iy - 1.0, 4.5):
        flags.append(box(-ix, ix, y - 0.17, y + 0.17, F - 0.3, F + 0.1))
    for k, y in enumerate(np.arange(-iy, iy, 4.5)):
        for x in np.arange(-ix + 3.0 + (k % 2) * 2.5, ix - 1.0, 5.5):
            flags.append(box(x - 0.17, x + 0.17, y, y + 4.5, F - 0.3, F + 0.1))
    flags = U(flags).translate((0, dy, 0))

    # plot: shingle with a flagged path to the door, pots, rope and float
    door_x = 6.0
    path = U([box(door_x - 5.0, door_x + 5.0, -24.4 + 0.8, -d / 2 + dy + 0.2, 0, SH + 0.35)])
    pots = pot_stack(-6.0, -17.0, yaw=8.0, rng=rng)
    coil = _coil(17.5, -18.0, SH - 0.1, 3.4, turns=3)
    flt = glass_float(14.0, -12.0, SH)
    keep = U([box(-w / 2 - 1, w / 2 + 1, -d / 2 + dy - 1, 30, -1, 50), path, pots, coil, flt,
              box(-12.5, 1.0, -23.0, -11.0, -1, 50)])
    plate = shingle_plate(24.4, 24.4, rng, keep)
    path_joints = [box(door_x - 5.2, door_x + 5.2, y - 0.17, y + 0.17, SH - 0.2, SH + 1) for y in np.arange(-21.0, -6.0, 3.6)] + \
                  [box(door_x - 0.17, door_x + 0.17, -24, -6, SH - 0.2, SH + 1)]
    path = D(path, path_joints)
    cottage = D(U([plate, path, body, inside, pots, coil, flt]), [flags])
    roof, _ = gable_roof(w, d, hw, np.random.default_rng(seed + 1), pitch=45, kind="slate", gable="stone",
                         chimney=(-w / 2 + T + 6.0, 0.0, 6.0))
    return {"cottage": cottage, "roof": roof.translate((0, dy, 0))}


coast_cottage.open_view = (("roof",),)
coast_cottage.open_el = 75.0


# ------------------------------------------------------------------ Net Loft (#253)
def coast_net_loft(seed=253):
    """Net loft, 2x1. A tall, narrow tarred clapboard store on a shingle plot with its gable end to the
    west. In the west end wall: a ground-floor doorway and, above it, a loft hatch with both doors
    open and a bracketed hoist arm with pulley block, rope and hook over it. Inside, nets hang from
    two cross poles below the roof; the open floor is reachable once the roof is lifted. In the yard: a
    net drying between two posts, a tar barrel and a heap of net. Two pieces: loft and a removable
    50-degree tarred-shingle gable roof."""
    rng = np.random.default_rng(seed)
    w, d, hw = 24.0, 19.0, 48.0
    cx = 11.2
    faces = {"left": [{"kind": "door", "u": 0.0, "z0": FLOOR, "w": 10.0, "h": 31.0},
                      {"kind": "door", "u": 0.0, "z0": 37.0, "w": 7.0, "h": 8.0, "leaf": "both"}],
             "right": [{"kind": "window", "u": 0.0, "z0": 30.0, "w": 5.0, "h": 7.0, "shutters": False}],
             "front": [{"kind": "window", "u": 3.0, "z0": 16.0, "w": 5.0, "h": 7.0, "shutters": True}]}
    body = walls(w, d, hw, faces, "plank", rng) - floorboards(w, d, FLOOR, pitch=2.8)
    ix, iy = w / 2 - T, d / 2 - T
    parts = [body]
    # nets hung from two cross poles under the wall top
    rp = fdm_pick(0.8, 0.9)
    for xp in (-4.0, 4.5):
        parts.append(cyl_y(xp, 42.0, rp, -iy - 0.6, iy + 0.6, config.seg(16)))
        net = _net(-iy + 0.4, iy - 0.4, 0.0, 22.0, 42.0).rotate((0, 0, 90)).translate((xp + 1.2, 0, 0))
        parts.append(net)
        parts.append(cyl_y(xp + 1.2, 41.8, rp, -iy - 0.6, iy + 0.6, config.seg(16)))
    # a coil of rope and two barrels on the floor
    parts.append(_coil(5.0, -3.0, FLOOR - 0.1, 3.2))
    parts.append(cyl(-5.0, 3.5, FLOOR - 0.1, 2.6, 7.0, config.seg(32)))
    # hoist arm over the loft hatch on the west end wall: bracket with a 45-degree underside
    xw = -w / 2
    ta = fdm_min(1.6, 1.8)
    arm = prism([(xw + 0.5, 39.5), (xw + 0.5, hw - 0.2), (xw - 8.0, hw - 0.2), (xw - 8.0, hw - 2.0),
                 (xw - 0.5 - 0.0, 39.5 + 0.0)], -ta / 2, ta / 2, A=np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float))
    arm = arm ^ _hull(box(xw - 8.0, xw + 0.5, -ta / 2, ta / 2, hw - 2.0, hw - 0.2),
                      box(xw + 0.4, xw + 0.5, -ta / 2, ta / 2, hw - 2.0 - 8.5, hw - 0.2))
    block = cyl_y(xw - 6.8, hw - 3.4, 1.4, -1.0, 1.0, config.seg(24)) + box(xw - 7.5, xw - 6.1, -0.7, 0.7, hw - 3.4, hw - 1.9)
    rope = rod((xw - 5.4, 0.0, hw - 3.4), (xw - 5.4, 0.0, hw - 9.0), config.r_haft(0.45), config.seg(12))
    hook = cyl(xw - 5.4, 0.0, hw - 10.6, 0.35, 1.8, config.seg(12), r2=fdm_pick(0.9, 1.0))
    parts += [arm, block, rope, hook]
    loft = U(parts).translate((cx, 0, 0))
    # yard to the west: drying net between two posts, tar barrel and a heap of net
    yard = []
    rpo = fdm_pick(0.9, 1.0)
    for xpst in (-22.5, -6.5):
        yard.append(cyl(xpst, 7.5, SH - 0.2, rpo, 22.0, config.seg(16)))
    yard.append(cyl_x(7.5, 21.0, config.r_haft(0.5), -22.5, -6.5, config.seg(12)))
    yard.append(_net(-21.5, -7.5, 7.5, 9.0, 21.0))
    yard.append(cyl(-9.5, -7.5, SH - 0.1, 2.8, 7.4, config.seg(32)))                  # tar barrel
    for zh in (SH + 1.0, SH + 6.0):
        yard.append(cyl(-9.5, -7.5, zh, 3.05, fdm_min(0.8, 1.0), config.seg(32)))
    heap = []
    for _ in range(6):
        heap.append(Manifold.sphere(1.0, config.seg(16)).scale((rng.uniform(2.0, 3.0), rng.uniform(1.6, 2.4), rng.uniform(1.0, 1.6)))
                    .translate((-17.5 + rng.uniform(-2.5, 2.5), -6.0 + rng.uniform(-1.5, 1.5), SH)))
    heap = U(heap) ^ box(-24, -10, -12, 0, SH - 0.2, 20)
    if not config.FDM:
        heap = D(heap, [box(-25, -9, y - 0.15, y + 0.15, SH + 0.8, 20) for y in np.arange(-10.0, -1.0, 1.4)])
    yard.append(heap)
    yard.append(glass_float(-14.0, -1.0, SH))
    yard = U(yard)
    keep = U([box(cx - w / 2 - 1, cx + w / 2 + 1, -20, 20, -1, 80), yard.hull()])
    plate = shingle_plate(1.0 * G - 0.2, 0.5 * G - 0.2, rng, keep, n=40)
    roof, _ = gable_roof(w, d, hw, np.random.default_rng(seed + 1), pitch=50, kind="shingle", gable="plank",
                         oe=2.0, og=1.6)
    # mirrored in X so the hoist gable faces east, toward the 3/4 preview camera
    return {"loft": U([plate, loft, yard]).mirror((1, 0, 0)), "roof": roof.translate((cx, 0, 0)).mirror((1, 0, 0))}


coast_net_loft.open_view = (("roof",),)
coast_net_loft.open_el = 75.0


# ------------------------------------------------------------------ Smokehouse (#261)
def coast_smokehouse(seed=261):
    """Fish smokehouse, 2x1. Whitewashed rubble walls with a door and no windows. Inside: a smoulder
    trench of oak chips on the floor and two tiers of tenter rods across the room, each hung with split
    fish. Outside on the west end: a stacked log pile and a chopping block with an axe. Two pieces:
    smokehouse and a removable 45-degree slate gable roof with two louvred smoke vents on the ridge."""
    rng = np.random.default_rng(seed)
    w, d, hw = 34.0, 20.0, 36.0
    cx = 6.0
    faces = {"front": [{"kind": "door", "u": -9.0, "z0": FLOOR, "w": 11.0, "h": 31.0}],
             "back": [{"kind": "window", "u": 8.0, "z0": 26.0, "w": 5.0, "h": 4.0, "shutters": False}]}
    body = rubble_walls(w, d, hw, faces, rng)
    ix, iy = w / 2 - T, d / 2 - T
    F = FLOOR
    parts = [body]
    # smoulder trench: low stone kerb filled with chips and glowing lumps
    parts.append(box(-2.0, 13.0, -2.6, 2.6, F - 0.1, F + 1.6) - box(-1.0, 12.0, -1.6, 1.6, F + 0.8, F + 3))
    for k in range(10 if not config.FDM else 6):
        parts.append(Manifold.sphere(1.0, config.seg(12)).scale((rng.uniform(0.8, 1.2), 0.8, 0.5))
                     .translate((rng.uniform(-0.2, 11.2), rng.uniform(-0.6, 0.6), F + 0.9)))
    # tenter rods across the room (along Y) at two heights, each hung with split fish
    rr = fdm_pick(0.7, 0.8)
    for zr in (30.0, 21.0):
        for xr in (-4.0, 3.0, 10.0, 15.5):
            parts.append(cyl_y(xr, zr, rr, -iy - 0.6, iy + 0.6, config.seg(16)))
            for yf in np.arange(-iy + 1.6, iy - 1.0, 2.6):
                parts.append(hanging_fish(xr, yf, zr + rr * 0.3, L=5.4))
    house = U(parts).translate((cx, 0, 0))
    # log pile against the west end and a chopping block
    pile = log_pile(-23.5, -12.2, -9.0, 7.0, SH, 5, rng)
    block = chopping_block(-19.0, -9.8, SH, rng)
    yard = U([pile, block])
    keep = U([box(cx - w / 2 - 1, cx + w / 2 + 1, -20, 20, -1, 80), box(-24.5, -11.5, -12.5, 8.0, -1, 50)])
    plate = shingle_plate(1.0 * G - 0.2, 0.5 * G - 0.2, rng, keep, n=30)
    roof, info = gable_roof(w, d, hw, np.random.default_rng(seed + 1), pitch=45, kind="slate", gable="stone",
                            oe=2.4, og=2.0)
    r_top = info["ridge_top"]
    vents = [_ridge_louvre(xv, r_top) for xv in (-8.0, 8.0)]
    roof = U([roof] + vents)
    return {"smokehouse": U([plate, house, yard]), "roof": roof.translate((cx, 0, 0))}


def _ridge_louvre(xv, r_top, L=8.0):
    """Louvred smoke vent astride the ridge at x = xv: a solid core whose long sides carry four
    louvre slats each (45-degree undersides and tops, so the notches between them print without
    support) under a small gabled cap with 45-degree soffits."""
    cy, sp = 2.6, 1.7
    z0, zt = r_top - 1.2, r_top + 5.6
    parts = [box(xv - L / 2, xv + L / 2, -cy, cy, r_top - 4.0, zt)]
    A = np.array([[0, 0, 1], [1, 0, 0], [0, 1, 0]], float)      # (y, z, x) -> (x, y, z)
    for sy in (-1, 1):
        for k in range(4):
            zb = z0 + k * sp
            poly = [(cy - 0.1, zb), (cy + 1.1, zb + 1.2), (cy + 1.1, zb + 1.6), (cy - 0.1, zb + 2.8)]
            if sy < 0:
                poly = [(-y, z) for y, z in reversed(poly)]
            parts.append(prism(poly, xv - L / 2, xv + L / 2, A=A))
    cap = [(-4.4, zt), (-cy, zt - 1.8), (cy, zt - 1.8), (4.4, zt), (4.4, zt + 1.0), (0.0, zt + 3.6), (-4.4, zt + 1.0)]
    parts.append(prism(cap, xv - L / 2 - 0.8, xv + L / 2 + 0.8, A=A))
    return U(parts)


coast_smokehouse.open_view = (("roof",),)
coast_smokehouse.open_el = 75.0


COASTAL = {"coast_cottage": ("Fisherman's Cottage", (2, 2), coast_cottage),
           "coast_net_loft": ("Net Loft", (2, 1), coast_net_loft),
           "coast_smokehouse": ("Smokehouse", (2, 1), coast_smokehouse)}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/coastal.py",
#  "items": [
#   {"id": "village:coast_cottage", "name": "Fisherman's Cottage", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/coast_cottage.jpg", "function": "coast_cottage",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_net_loft", "name": "Net Loft", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/coast_net_loft.jpg", "function": "coast_net_loft",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_smokehouse", "name": "Smokehouse", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/coast_smokehouse.jpg", "function": "coast_smokehouse",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}}
#  ]}
# ///

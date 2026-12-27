"""Rustic Town building set (#146). Builders return {piece_name: Manifold} in assembled position,
like the #76 buildings in buildings.py, and are registered in its BUILDINGS table."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import (CLEAR, FLOOR, G, T, D, U, _grow, _planks, box, cyl, cyl_y, bevel_plate, cyl_x, door_leaf, face_len, floor_flags,
                          floorboards, gable_roof, lip_frame, on_face, opening_cut, opening_dress, rod, shell, stone_texture, walls)
from village.vkit_fit import make_room


def _door(u, w, h=31.0, leaf=None):
    return {"kind": "door", "u": u, "z0": FLOOR, "w": w, "h": h, "leaf": leaf}


def _win(u, z0=14.0, w=8.0, h=10.0, shutters=True):
    return {"kind": "window", "u": u, "z0": z0, "w": w, "h": h, "shutters": shutters}


# ------------------------------------------------------------------ farmhouse (#147)
def _stack(xw, hw, top, rng):
    """Stone chimney stack against the end wall whose outer face is at x = xw (stack on the -X side).
    A wide firebox base, a sloped shoulder, then a narrower flue rising past the ridge. Below the
    wall top the stack is keyed 0.3 mm into the wall; above it the stack stands CLEAR off the roof's
    gable so the roof lifts straight off."""
    xo = xw - 6.0                   # outer face of the firebox
    xo2 = xo + 0.5                  # outer face of the flue
    yb, ys = 7.0, 4.5               # half-widths: firebox, flue
    z_sh0, z_sh1 = 22.0, 28.0       # shoulder
    base = box(xo, xw + 0.3, -yb, yb, 0, z_sh0)
    shoulder = Manifold.batch_hull([box(xo, xw + 0.3, -yb, yb, z_sh0 - 0.01, z_sh0),
                                    box(xo2, xw + 0.3, -ys, ys, z_sh1, z_sh1 + 0.01)])
    flue_lo = box(xo2, xw + 0.3, -ys, ys, z_sh1, hw)
    flue_hi = box(xo2, xw - CLEAR, -ys, ys, hw - 0.01, top)
    tex = []
    kw = dict(quoins=False, proud=(0.2, 0.45))
    # firebox faces: outer (-X), front (-Y), back (+Y)
    tex.append(stone_texture(2 * yb, 0, z_sh0, rng, **kw).rotate((0, 0, -90)).translate((xo, 0, 0)))
    tex.append(stone_texture(xw - xo, 0, z_sh0, rng, **kw).translate(((xo + xw) / 2, -yb, 0)))
    tex.append(stone_texture(xw - xo, 0, z_sh0, rng, **kw).rotate((0, 0, 180)).translate(((xo + xw) / 2, yb, 0)))
    # flue faces
    tex.append(stone_texture(2 * ys, z_sh1, top, rng, **kw).rotate((0, 0, -90)).translate((xo2, 0, 0)))
    for zz0, zz1, xi in ((z_sh1, hw, xw), (hw, top, xw - CLEAR)):
        tex.append(stone_texture(xi - xo2, zz0, zz1, rng, **kw).translate(((xo2 + xi) / 2, -ys, 0)))
        tex.append(stone_texture(xi - xo2, zz0, zz1, rng, **kw).rotate((0, 0, 180)).translate(((xo2 + xi) / 2, ys, 0)))
    # keep the flue texture off the roof's gable
    tex = U(tex) - box(xw - CLEAR, xw + 5, -20, 20, hw, top + 5)
    # weathering course on the shoulder and a drip course under the cap
    drip = box(xo2 - 0.6, xw - CLEAR, -ys - 0.6, ys + 0.6, top - 3.0, top - 2.0)
    cap = box(xo2 - 0.8, xw - CLEAR, -ys - 0.8, ys + 0.8, top, top + 1.4)
    cx = (xo2 + xw - CLEAR) / 2
    flue = box(cx - 1.4, cx + 1.4, -ys + 1.4, ys - 1.4, top - 6, top + 2)
    pots = []
    for y in (-2.0, 2.0):  # two chimney pots on the cap
        pr = 1.35
        pot = cyl(cx, y, top + 1.4, pr, 2.8, config.seg(32), r2=pr - 0.25) + cyl(cx, y, top + 3.6, pr + 0.1, 0.6, config.seg(32))
        if not config.FDM:
            pot = pot - cyl(cx, y, top + 2.2, 0.6, 3, 16)
        pots.append(pot)
    return D(U([base, shoulder, flue_lo, flue_hi, tex, drip, cap] + pots), [flue])


def _split_door(x1, w, h):
    """Stable (split) door: lower and upper leaves, both swung open flat against the wall, hinged at x1
    (face-local), with a 2 mm gap between them so the split reads clearly."""
    zm = FLOOR + h * 0.48
    lower = door_leaf(x1 - w, x1, FLOOR, zm)
    upper = door_leaf(x1 - w, x1, zm + 2.0, FLOOR + h)
    # the lower leaf's top rail: a flat ledge (the "half-door shelf") a little proud of the planks
    ledge = box(x1 - w, x1, config.fdm_pick(-1.8, -2.1), 0.05, zm - fdm_min(0.9, 1.2), zm)
    hinges = [box(x1 - 4.0, x1 + 1.6, -1.4, 0.05, z, z + fdm_min(0.8, 1.1))
              for z in (FLOOR + 3.0, zm - 3.0, zm + 4.8, FLOOR + h - 4.0)]
    return U([lower, upper, ledge] + hinges)


def farmhouse(seed=147):
    """Longhouse: the family end (half-timber, stone chimney stack, split front door) and the byre
    (clapboard, wide double cart door in the end wall, manure-door slot) under one thatched roof."""
    rng = np.random.default_rng(seed)
    w, d = 3 * G - 14.0, 2 * G - 8.0      # 62.2 x 42.8: room for the chimney stack inside the footprint
    wh = 34.0                              # house end; the byre takes the rest
    wb = w - wh
    xh, xb = -w / 2 + wh / 2, w / 2 - wb / 2
    xj = -w / 2 + wh                       # house / byre junction (outer faces of the two end walls)
    hw = 36.0
    plinth = 6.0

    # house end: split door at the front, windows at the back and in the end wall beside the stack
    dw = 13.0
    du = wh / 2 - 2.3 - dw / 2             # door against the right-hand corner post; leaves swing left
    house_faces = {"front": [_door(du, dw)], "back": [_win(-6.0), _win(9.0, w=7.0)],
                   "left": [_win(13.5, w=7.0)]}
    house = walls(wh, d, hw, house_faces, "timber", rng, plinth=plinth)
    house = house - floor_flags(wh, d, FLOOR, rng, size=5.0)
    house = house + on_face(_split_door(du - dw / 2 - 1.9, dw, 31.0), "front", wh, d)
    house = house.translate((xh, 0, 0))

    # byre end: cart door in the gable end wall, manure slot and a vent at the front, vent at the back
    byre_faces = {"right": [_door(0.0, 18.0, leaf="both")],
                  "front": [_win(6.0, z0=20.0, w=6.0, h=7.0)],
                  "back": [_win(0.0, z0=20.0, w=6.0, h=7.0, shutters=False)]}
    byre = walls(wb, d, hw, byre_faces, "plank", rng, plinth=plinth)
    byre = byre - floor_flags(wb, d, FLOOR, rng, size=3.4)  # small cobbles
    # manure door: a low slot at floor level with its plank flap propped open above it
    mu, mw, mh = -6.0, 7.0, 5.0
    slot = box(mu - mw / 2, mu + mw / 2, -3, T + 3, FLOOR + 0.4, FLOOR + 0.4 + mh)
    flap = _planks(mu - mw / 2 - 0.5, mu + mw / 2 + 0.5, FLOOR + mh + 1.6, FLOOR + 2 * mh + 2.4,
                   fdm_pick(-1.0, -1.3), 0.05, pitch=fdm_pick(1.8, 2.6))
    frame = D(box(mu - mw / 2 - 1.4, mu + mw / 2 + 1.4, -0.7, 0.3, FLOOR - 0.2, FLOOR + mh + 1.6),
              [box(mu - mw / 2, mu + mw / 2, -1, 1, FLOOR + 0.4, FLOOR + 0.4 + mh)])
    byre = D(byre, [on_face(slot, "front", wb, d)]) + on_face(U([flap, frame]), "front", wb, d)
    # manger trough along the back wall and a gutter channel down the middle of the floor
    tw = fdm_min(0.9, 1.2)
    yt1 = d / 2 - T
    trough = D(box(-wb / 2 + T, wb / 2 - T, yt1 - 6.0, yt1, FLOOR, FLOOR + 7.0),
               [box(-wb / 2 + T + tw, wb / 2 - T - tw, yt1 - 6.0 + tw, yt1 - tw, FLOOR + 2.5, FLOOR + 8.0)])
    legs = [box(x - 0.8, x + 0.8, yt1 - 6.0, yt1 - 4.4, FLOOR, FLOOR + 2.5) for x in (-wb / 2 + T + 0.8, wb / 2 - T - 0.8)]
    gutter = box(-wb / 2 + T, wb / 2 - T, -1.2, 1.2, FLOOR - 0.8, FLOOR + 0.5)
    byre = D(byre + U([trough] + legs), [gutter]).translate((xb, 0, 0))

    body = U([house, byre])
    # cross-passage doorway through the double partition wall; the partition stops 4 mm below the
    # wall top so the roof's locating lip clears it
    body = D(body, [box(xj - T - 1, xj + T + 1, -12.0, 1.0, FLOOR, FLOOR + 30.0),
                    box(xj - T, xj + T, -d / 2 + T, d / 2 - T, hw - 4.0, hw + 1)])
    lintel = box(xj - T, xj + T, -12.8, 1.8, FLOOR + 30.0, FLOOR + 31.6) - box(xj - T - 1, xj + T + 1, -12.0, 1.0, 0, FLOOR + 30.0)
    body = body + lintel

    # chimney stack on the house end wall, with an open hearth breaking through the wall into it
    _, info = gable_roof(w, d, hw, rng, pitch=50, kind="thatch", gable="plank")
    top = info["ridge_top"] + 5.0
    body = body + _stack(-w / 2, hw, top, rng)
    xi = -w / 2 + T
    body = D(body, [box(-w / 2 - 3.5, xi + 0.1, -4.0, 4.0, FLOOR, FLOOR + 9.0)])
    mantel = box(xi - 0.1, xi + 1.0, -5.6, 5.6, FLOOR + 9.0, FLOOR + 10.8)
    hearth = box(xi, xi + 5.0, -6.0, 6.0, FLOOR - 0.2, FLOOR + 0.6)
    pot = cyl(-w / 2 - 1.2, 0, FLOOR, 1.8, 2.6, config.seg(32), r2=2.1) - cyl(-w / 2 - 1.2, 0, FLOOR + 1.0, fdm_pick(1.5, 1.0), 3, config.seg(32))
    body = U([body, mantel, hearth, pot])

    # thatched roof over both ends, notched round the chimney stack
    rng_r = np.random.default_rng(seed + 1)
    roof, _ = gable_roof(w, d, hw, rng_r, pitch=50, kind="thatch", gable="plank")
    roof = roof - box(-w / 2 - 20, -w / 2, -4.5 - CLEAR - 0.8, 4.5 + CLEAR + 0.8, 0, 300)
    return {"walls": body, "roof": roof}


# ------------------------------------------------------------------ timber barn (#148)
def _batten_texture(L, z0, z1, cuts, rng):
    """Board-and-batten cladding: vertical battens proud of the boards, corner boards and a drip
    board over the stone plinth. Battens stop short of the openings' frames."""
    bw = fdm_min(1.0, 1.2)
    parts = []
    x = -L / 2 + 2.6 + rng.uniform(0, 0.6)
    while x < L / 2 - 2.6:
        parts.append(box(x - bw / 2, x + bw / 2, -0.55, 0.3, z0 + 1.4, z1))
        x += rng.uniform(3.3, 3.7)
    parts += [box(-L / 2 - 0.6, -L / 2 + 2.0, -0.8, 0.3, z0, z1), box(L / 2 - 2.0, L / 2 + 0.6, -0.8, 0.3, z0, z1)]
    drip = box(-L / 2 - 0.6, L / 2 + 0.6, -0.9, 0.3, z0, z0 + 1.4)
    out = D(U(parts), _grow(cuts, 1.6))
    return U([out, D(drip, cuts)])


def _bb_walls(w, d, hw, faces, rng, plinth):
    """Wall shell like vkit.walls(), clad in board-and-batten over a stone plinth."""
    s = shell(w, d, hw)
    cuts, adds = [], []
    for i, face in enumerate(("front", "right", "back", "left")):
        ops = faces.get(face, [])
        L = face_len(face, w, d)
        lc = [opening_cut(o) for o in ops]
        tex = [stone_texture(L, 0, plinth, rng, parity=i % 2, quoins=False, proud=(0.3, 0.6)),
               _batten_texture(L, plinth, hw, lc, rng)]
        adds.append(on_face(D(U(tex), lc), face, w, d))
        adds += [on_face(opening_dress(o, "plank"), face, w, d) for o in ops]
        cuts += [on_face(c, face, w, d) for c in lc]
    return U([D(s, cuts)] + adds)


def _cart_doors(u, w, h):
    """Double cart doors in face-local coords: the left leaf swung open flat against the wall, the
    right leaf shut in the opening (set 0.6 mm back from the face) with ledges and a diagonal brace."""
    lw = w / 2
    x1 = u - w / 2 - 1.9
    open_leaf = door_leaf(x1 - lw, x1, FLOOR, FLOOR + h)
    xa, xb = u + 0.3, u + w / 2 + 0.05           # shut leaf, hung on the right-hand jamb
    shut = _planks(xa, xb, FLOOR, FLOOR + h, 0.6, T, pitch=fdm_pick(2.6, 2.8))
    yb = fdm_pick(0.0, -0.3)
    ledges = [box(xa, xb, yb, 0.7, z, z + 1.6) for z in (FLOOR + 3.0, FLOOR + h - 4.6)]
    za, zb = FLOOR + 4.6, FLOOR + h - 4.6
    L = math.hypot(xb - xa - 1.0, zb - za)
    ang = math.degrees(math.atan2(zb - za, xb - xa - 1.0))
    brace = box(0, L, yb, 0.7, -0.8, 0.8).rotate((0, -ang, 0)).translate((xa + 0.5, 0, za)) ^ box(xa, xb, -2, 2, za, zb)
    hinges = [box(xb - 6.0, xb + 1.6, yb - 0.4, 0.7, z + 0.3, z + 1.3) for z in (FLOOR + 3.0, FLOOR + h - 4.6)]
    handle = cyl_y(xa + 1.6, FLOOR + h / 2, 0.8, yb - 0.6, 0.7, 16)
    return U([open_leaf, shut, brace, handle] + ledges + hinges)


def _corbel_x(x0, x1, y_wall, s, z_top, depth=1.8):
    """45-degree ledge along X on the inner face of a wall at y = y_wall; s = +1 if the room is at +Y."""
    a = box(x0, x1, min(y_wall, y_wall - s * 0.1), max(y_wall, y_wall - s * 0.1), z_top - depth, z_top)
    b = box(x0, x1, min(y_wall, y_wall + s * depth), max(y_wall, y_wall + s * depth), z_top - 0.01, z_top)
    return Manifold.batch_hull([a, b])


def _hay_bale(x, y, z, lx, ly, lz, rng, along_x=True):
    """Rectangular hay bale with two twine bands and straw grooves along its length."""
    b = box(x - lx / 2, x + lx / 2, y - ly / 2, y + ly / 2, z, z + lz)
    g = fdm_pick(0.3, 0.5)
    cuts = []
    if along_x:
        for f in (-0.25, 0.25):
            xc = x + f * lx
            cuts.append(D(box(xc - 0.35, xc + 0.35, y - ly, y + ly, z + 0.8, z + lz + 1),
                          [box(xc - 1, xc + 1, y - ly / 2 + 0.3, y + ly / 2 - 0.3, z - 1, z + lz - 0.3)]))
        if not config.FDM:
            for zz in np.arange(z + 1.0, z + lz - 0.6, 1.3):
                cuts.append(box(x - lx / 2 - 1, x + lx / 2 + 1, y - ly / 2 - 1, y - ly / 2 + g, zz, zz + 0.3))
                cuts.append(box(x - lx / 2 - 1, x + lx / 2 + 1, y + ly / 2 - g, y + ly / 2 + 1, zz, zz + 0.3))
    else:
        for f in (-0.25, 0.25):
            yc = y + f * ly
            cuts.append(D(box(x - lx, x + lx, yc - 0.35, yc + 0.35, z + 0.8, z + lz + 1),
                          [box(x - lx / 2 + 0.3, x + lx / 2 - 0.3, yc - 1, yc + 1, z - 1, z + lz - 0.3)]))
        if not config.FDM:
            for zz in np.arange(z + 1.0, z + lz - 0.6, 1.3):
                cuts.append(box(x - lx / 2 - 1, x - lx / 2 + g, y - ly / 2 - 1, y + ly / 2 + 1, zz, zz + 0.3))
                cuts.append(box(x + lx / 2 - g, x + lx / 2 + 1, y - ly / 2 - 1, y + ly / 2 + 1, zz, zz + 0.3))
    return D(b, cuts)


def _hoist(xw, zb):
    """Hoist beam out of the gable face at x = xw (gable on the -X end), knee brace, pulley block,
    rope and hook. Returned in assembled position, joined to the roof's gable."""
    bh = 1.4
    beam = box(xw - 6.2, xw + T - 0.2, -bh, bh, zb - bh, zb + bh)
    knee = Manifold.batch_hull([box(xw - 0.01, xw + 0.2, -1.0, 1.0, zb - bh - 4.0, zb - bh + 0.01),
                                box(xw - 3.2, xw + 0.2, -1.0, 1.0, zb - bh - 0.01, zb - bh + 0.01)])
    xp = xw - 4.8
    strap = box(xp - 0.6, xp + 0.6, -1.0, 1.0, zb - 3.2, zb - bh + 0.1)
    zc = zb - 5.0
    cw = fdm_min(0.6, 1.0)
    cheeks = [box(xp - 1.5, xp + 1.5, s * 0.7 - (cw if s < 0 else 0), s * 0.7 + (cw if s > 0 else 0), zc - 1.6, zb - 3.0)
              for s in (-1, 1)]
    sheave = cyl_y(xp, zc, 1.9, -0.75, 0.75, config.seg(32)) - D(cyl_y(xp, zc, 2.2, -0.2, 0.2, config.seg(32)),
                                                               [cyl_y(xp, zc, 1.55, -1, 1, config.seg(32))])
    axle = cyl_y(xp, zc, 0.55, -0.7 - cw - 0.3, 0.7 + cw + 0.3, 16)
    rr = config.r_haft(0.45)
    x_r = xp + 1.7                  # the fall hangs on the wall side of the sheave, inside the footprint
    z_h = zb - 13.0
    rope = rod((x_r, 0, zc), (x_r, 0, z_h + 0.5), rr)
    hook = D(cyl_y(x_r - 1.0, z_h, 1.6, -0.5, 0.5, config.seg(32)), [cyl_y(x_r - 1.0, z_h, 0.8, -1, 1, 16),
                                                                    box(x_r - 3.0, x_r - 1.0, -1, 1, z_h, z_h + 2)])
    return U([beam, knee, strap, sheave, axle, rope, hook] + cheeks)


def _cupola(x, r_top, rng):
    """Louvred ventilator on the ridge with a small 50-degree pyramid roof."""
    s = 4.5
    z0 = r_top - 3.0
    zt = r_top + 7.0
    body = box(x - s, x + s, -s, s, z0, zt)
    louv = []
    for zz in np.arange(r_top + 1.8, zt - 1.0, 1.5):
        louv += [box(x - s + 1.4, x + s - 1.4, -s - 1, -s + 0.4, zz, zz + 0.5),
                 box(x - s + 1.4, x + s - 1.4, s - 0.4, s + 1, zz, zz + 0.5),
                 box(x - s - 1, x - s + 0.4, -s + 1.4, s - 1.4, zz, zz + 0.5),
                 box(x + s - 0.4, x + s + 1, -s + 1.4, s - 1.4, zz, zz + 0.5)]
    body = D(body, louv)
    eave = s + 1.2
    pyr = Manifold.batch_hull([box(x - eave, x + eave, -eave, eave, zt, zt + 0.9),
                               box(x - 0.3, x + 0.3, -0.3, 0.3, zt + 0.9 + eave * 1.19, zt + 1.0 + eave * 1.19)])
    finial = cyl(x, 0, zt + eave * 1.19, 0.6, 4.0, 16) + Manifold.sphere(1.0, 16).translate((x, 0, zt + eave * 1.19 + 4.0))
    return U([body, pyr, finial])


@make_room(("loft", "walls"))
def barn(seed=148):
    """Large plank barn: board-and-batten walls on a stone plinth, double cart doors in the long front
    wall (one leaf open), a hayloft over the east half reached by a ladder, a hayloft door in the east
    gable end with a hoist beam and pulley above it, and a steep shingled roof with a ridge cupola.
    Three pieces: walls, loft floor (drops onto corbels and the summer beam) and roof."""
    rng = np.random.default_rng(seed)
    w, d = 3 * G - 14.0, 3 * G - 22.0     # 62.2 x 54.2; the hoist end leaves room for the hoist beam
    hw = 54.0
    plinth = 7.0
    LZ = 38.0                             # loft floor top
    lt = 2.4                              # loft slab
    xl = -4.0                             # +X face of the summer beam under the loft's open edge

    cart_u, cart_w, cart_h = 10.0, 22.0, 32.0
    faces = {"front": [{"kind": "door", "u": cart_u, "z0": FLOOR, "w": cart_w, "h": cart_h, "leaf": None},
                       _win(-24.0, z0=16.0, w=6.0, h=8.0, shutters=False)],
             "back": [_door(14.0, 12.0, leaf="right"), _win(-12.0, z0=16.0, w=6.0, h=8.0, shutters=False)],
             "right": [_win(-11.0, z0=15.0, w=7.0, h=9.0), _win(11.0, z0=15.0, w=7.0, h=9.0),
                       {"kind": "round", "u": 0.0, "z0": 42.0, "w": 7.0, "h": 7.0}],
             "left": [{"kind": "door", "u": 0.0, "z0": LZ + 0.5, "w": 12.0, "h": 13.0, "leaf": "both"},
                      _win(-14.0, z0=15.0, w=6.0, h=8.0, shutters=False)]}
    body = _bb_walls(w, d, hw, faces, rng, plinth)
    body = body - floorboards(w, d, FLOOR, pitch=3.2)
    body = body + on_face(_cart_doors(cart_u, cart_w, cart_h), "front", w, d)

    # loft supports: corbels on the three walls round the loft, a summer beam on two posts with knee braces
    zu = LZ - lt
    xi = -w / 2 + T
    yi = d / 2 - T
    sup = [_corbel_x(xi - 0.1, xl, -yi, 1, zu), _corbel_x(xi - 0.1, xl, yi, -1, zu),
           Manifold.batch_hull([box(xi - 0.1, xi, -yi, yi, zu - 1.8, zu), box(xi, xi + 1.8, -yi, yi, zu - 0.01, zu)])]
    beam = box(xl - 3.0, xl, -yi - 0.1, yi + 0.1, zu - 2.6, zu)
    lip = box(xl - 1.2, xl, -yi - 0.1, yi + 0.1, zu - 0.01, LZ - 1.0)   # toe board: stops the loft sliding off its supports
    posts, knees = [], []
    for y in (-12.0, 12.0):
        posts.append(box(xl - 2.6, xl - 0.4, y - 1.1, y + 1.1, FLOOR - 0.3, zu - 2.5))
        for s in (-1, 1):
            knees.append(Manifold.batch_hull([box(xl - 2.4, xl - 0.6, y - 0.01, y + 0.01, zu - 9.0, zu - 2.5),
                                              box(xl - 2.4, xl - 0.6, min(y, y + s * 6.5), max(y, y + s * 6.5),
                                                  zu - 2.61, zu - 2.5)]))
    # ladder from the threshing floor up to the loft edge
    lad = []
    ya, yb_ = -4.0, 4.0
    xb0, xt0 = xl + 9.0, xl + 0.2
    rr = config.r_haft(0.6)
    for y in (ya, yb_):
        lad.append(rod((xb0, y, FLOOR - 0.2), (xt0, y, LZ + 1.5), rr))
    for k in range(1, 12):
        f = k / 12.0
        zz = FLOOR + f * (LZ + 1.5 - FLOOR)
        if zz > zu - 2.8 and zz < LZ:
            continue
        xx = xb0 + f * (xt0 - xb0)
        lad.append(rod((xx, ya, zz), (xx, yb_, zz), config.r_haft(0.45)))
    # two stall partitions and a manger against the back wall at the far end from the loft
    pt = fdm_min(1.0, 1.2)
    stalls = []
    for x in (13.0, 23.0):
        stalls.append(_planks(-6.0, 0.0, FLOOR, FLOOR + 15.0, 0, pt, pitch=2.6).rotate((0, 0, 90))
                      .translate((x + pt / 2, yi - 0.1 + 0.0, 0)) ^ box(x - 1, x + 1, yi - 15.0, yi + 0.1, 0, 30))
        stalls.append(box(x - 0.8, x + 0.8, yi - 15.5, yi - 14.0, FLOOR - 0.3, FLOOR + 17.0))
    tw = fdm_min(0.9, 1.2)
    manger = D(box(9.0, w / 2 - T + 0.1, yi - 5.0, yi + 0.1, FLOOR + 6.0, FLOOR + 11.0),
               [box(9.0 + tw, w / 2 - T - tw, yi - 5.0 + tw, yi - tw, FLOOR + 7.5, FLOOR + 12.0)])
    mslope = Manifold.batch_hull([box(9.0, w / 2 - T + 0.1, yi - 0.1, yi + 0.1, FLOOR + 1.0, FLOOR + 6.0),
                                  box(9.0, w / 2 - T + 0.1, yi - 5.0, yi + 0.1, FLOOR + 5.99, FLOOR + 6.0)])
    walls_piece = U([body, beam, lip, manger, mslope] + sup + posts + knees + lad + stalls)

    # loft floor piece: planks, a stack of bales and a loose hay heap by the hayloft door
    lx0, lx1 = xi + CLEAR, xl - 1.2 - CLEAR
    ly = yi - CLEAR
    loft = box(lx0, lx1, -ly, ly, zu, LZ)
    loft = D(loft, [box(lx0 - 1, lx1 + 1, y - 0.17, y + 0.17, LZ - 0.3, LZ + 1) for y in np.arange(-ly + 3.0, ly - 1.5, 3.0)])
    rng_h = np.random.default_rng(seed + 7)
    bales = []
    bl, bwid, bh = 8.0, 4.4, 3.6
    for x, y, z in ((-21.0, 16.0, 0), (-21.0, 20.5, 0), (-12.5, 20.5, 0), (-12.5, 16.0, 0),
                    (-21.0, 18.25, 1), (-12.5, 18.25, 1), (-16.75, 18.25, 2)):
        bales.append(_hay_bale(x, y, LZ - 0.2 + z * (bh - 0.3), bl, bwid, bh, rng_h))
    for x, y in ((-22.0, -17.0), (-22.0, -21.5)):
        bales.append(_hay_bale(x, y, LZ - 0.2, bwid, bl, bh, rng_h, along_x=False))
    heap = Manifold.sphere(1.0, config.seg(48)).scale((5.5, 7.5, 3.2)).translate((-21.0, -3.0, LZ - 0.6))
    heap = heap ^ box(-40, 40, -40, 40, LZ - 0.2, 60)
    lumps = []  # lumpy surface: small flattened tufts on the heap (no thin slits)
    for k in range(14):
        a = rng_h.uniform(0, 2 * math.pi)
        r = rng_h.uniform(0.1, 0.75)
        cx, cy = -21.0 + 5.5 * r * math.cos(a), -3.0 + 7.5 * r * math.sin(a)
        cz = LZ - 0.6 + 3.2 * math.sqrt(max(0.0, 1 - r * r)) - 0.6
        lumps.append(Manifold.sphere(1.0, config.seg(24)).scale((rng_h.uniform(1.4, 2.2), rng_h.uniform(1.4, 2.2), 1.0))
                     .translate((cx, cy, cz)))
    heap = U([heap] + lumps) ^ box(-40, 40, -40, 40, LZ - 0.2, 60)
    loft = U([loft, heap] + bales)

    # roof: steep shingles, plank gables, ridge cupola, hoist beam out of the hayloft gable over the hayloft door
    rng_r = np.random.default_rng(seed + 1)
    roof, info = gable_roof(w, d, hw, rng_r, pitch=50, kind="shingle", gable="plank")
    roof = U([roof, _hoist(-w / 2, hw + 13.0), _cupola(6.0, info["ridge_top"], rng_r)])
    # modelled with the hayloft at -X, then mirrored so the hayloft gable faces east (+X), the end the
    # four-view sheet shows; Manifold.mirror keeps the winding consistent
    pieces = {"walls": walls_piece, "loft": loft, "roof": roof}
    return {k: m.mirror((1, 0, 0)) for k, m in pieces.items()}


# ------------------------------------------------------------------ watermill (#150)
def _sack(x, y, z, r=2.4, h=6.0, lying=False, ang=0.0):
    """Grain sack: upright (a squat bag with a tied neck and tuft) or lying on its side along X,
    rotated by ang degrees about Z."""
    seg = config.seg(32)
    if lying:
        body = Manifold.sphere(1.0, seg).scale((h * 0.5, r, r * 0.78)).translate((0, 0, r * 0.62))
        neck = cyl_x(0, r * 0.62, r * 0.42, h * 0.42, h * 0.62, seg)
        tuft = Manifold.sphere(1.0, 16).scale((0.6, r * 0.5, r * 0.5)).translate((h * 0.64, 0, r * 0.62))
        m = U([body, neck, tuft]) ^ box(-h, h, -2 * r, 2 * r, 0.0, 3 * r)
    else:
        body = Manifold.sphere(1.0, seg).scale((r, r * 0.85, h * 0.46)).translate((0, 0, h * 0.40))
        neck = cyl(0, 0, h * 0.78, r * 0.42, h * 0.16, seg, r2=r * 0.36)
        tuft = Manifold.sphere(1.0, 16).scale((r * 0.5, r * 0.45, 0.7)).translate((0, 0, h * 0.95))
        m = U([body, neck, tuft]) ^ box(-2 * r, 2 * r, -2 * r, 2 * r, 0.0, 2 * h)
    return m.rotate((0, 0, ang)).translate((x, y, z))


def _dressed_stone(x, y, z, r, h, rng, band=False):
    """Millstone with its grinding face up: eight harps, each a leading furrow tangent to a small
    circle round the eye plus two shorter furrows parallel to it, and the eye through the middle."""
    seg = config.seg(64)
    disc = cyl(x, y, z, r, h, seg)
    gw, gd, sp = fdm_pick(0.5, 1.0), fdm_pick(0.45, 0.6), fdm_pick(1.4, 2.4)
    cuts = []
    for k in range(8):
        a = 360.0 * k / 8
        for j, x0 in enumerate((r * 0.22, r * 0.5, r * 0.72)):
            off = r * 0.2 + j * sp
            if config.FDM and j:  # FDM: leading furrows only, so no thin wedges where harps converge
                continue
            g = box(x0, r + 1.0, off - gw / 2, off + gw / 2, z + h - gd, z + h + 1)
            cuts.append(g.rotate((0, 0, a)).translate((x, y, 0)))
    # the eye goes right through; the runner stone stands on blocks, so a 0.6 mm eye floor is a membrane
    # over air (#507, #511)
    cuts.append(cyl(x, y, z - 1.0, r * 0.2, h + 1.6, config.seg(32)))
    st = D(disc, cuts)
    if band and not config.FDM:  # iron hoop round the runner stone (too shallow to print on FDM)
        st = st + (cyl(x, y, z + h * 0.35, r + 0.35, h * 0.3, seg) - cyl(x, y, z, r - 0.5, h + 1, seg))
    return st


def _water_wheel(x0, x1, za, R, pin):
    """Undershot wheel in the YZ plane, axle along X at (y = 0, z = za): two rims, sixteen radial
    floats between them, eight spokes on each side, an iron-banded hub and the axle pin whose ends
    (pin = (xa, xb)) drop into the bearing notches."""
    rt, rw = fdm_pick(1.2, 1.5), 1.7
    seg = config.seg(96)
    rims = [cyl_x(0, za, R, xa, xa + rt, seg) - cyl_x(0, za, R - rw, xa - 1, xa + rt + 1, seg) for xa in (x0, x1 - rt)]
    ft = fdm_min(1.0, 1.2)
    floats = [box(x0, x1, -ft / 2, ft / 2, R - 5.0, R + 0.8).rotate((360.0 * k / 16 + 5.6, 0, 0)).translate((0, 0, za))
              for k in range(16)]
    spokes = []
    for xa in (x0, x1 - rt):
        for k in range(8):
            spokes.append(box(xa, xa + rt, -0.75, 0.75, 2.4, R - rw + 0.3).rotate((22.5 * k, 0, 0)).translate((0, 0, za)))
    hub = cyl_x(0, za, 3.0, x0 - 0.4, x1 + 0.4, config.seg(48))
    bands = [] if config.FDM else [cyl_x(0, za, 3.35, xb, xb + 0.8, config.seg(48)) for xb in (x0 + 1.4, x1 - 2.2)]
    axle = cyl_x(0, za, 1.3, pin[0], pin[1], config.seg(32))
    return U(rims + floats + spokes + [hub, axle] + bands)


def _notched_block(x0, x1, y0, y1, z0, z1, za, rn):
    """Bearing block with an open-topped U notch for an axle along X at height za."""
    return D(box(x0, x1, y0, y1, z0, z1), [cyl_x(0, za, rn, x0 - 1, x1 + 1, config.seg(32)),
                                           box(x0 - 1, x1 + 1, -rn, rn, za, z1 + 1)])


def _pit_wheel(xc, za, R, x_wall):
    """Pit wheel inside the mill on the wheel shaft: rim, crossed arms, hub and face cogs on its -X
    face, the shaft running out to the inner face of the wall at x_wall."""
    seg = config.seg(64)
    th = 1.6
    rim = cyl_x(0, za, R, xc - th / 2, xc + th / 2, seg) - cyl_x(0, za, R - 1.5, xc - 2, xc + 2, seg)
    arms = [box(xc - 0.7, xc + 0.7, -R + 0.8, R - 0.8, -0.8, 0.8).rotate((a, 0, 0)).translate((0, 0, za)) for a in (0, 90)]
    hub = cyl_x(0, za, 2.2, xc - 1.2, xc + 1.2, config.seg(32))
    cog = fdm_min(1.0, 1.2)
    cogs = [box(xc - th / 2 - 1.2, xc - th / 2 + 0.1, -cog / 2, cog / 2, R - 1.4, R - 1.4 + cog)
            .rotate((360.0 * k / 20, 0, 0)).translate((0, 0, za)) for k in range(20)]
    shaft = cyl_x(0, za, 1.6, xc, x_wall + 0.3, config.seg(16))
    return U([rim, hub, shaft] + arms + cogs)


def _lantern(x, y, z0, r):
    """Wallower as a lantern pinion: two discs joined by ten round staves."""
    seg = config.seg(48)
    st = fdm_min(0.6, 1.0)
    discs = [cyl(x, y, z0, r, 1.0, seg), cyl(x, y, z0 + 4.0, r, 1.0, seg)]
    staves = [cyl(x + (r - 0.8) * math.cos(a), y + (r - 0.8) * math.sin(a), z0 + 0.5, st, 4.0, 12)
              for a in np.linspace(0, 2 * math.pi, 10, endpoint=False)]
    return U(discs + staves)


def _ladder(p0, p1, y0, y1, n=10, skip=None):
    rr = config.r_haft(0.6)
    parts = [rod((p0[0], y, p0[1]), (p1[0], y, p1[1]), rr) for y in (y0, y1)]
    for k in range(1, n):
        f = k / n
        xx, zz = p0[0] + f * (p1[0] - p0[0]), p0[1] + f * (p1[1] - p0[1])
        parts.append(rod((xx, y0, zz), (xx, y1, zz), config.r_haft(0.45)))
    return U(parts)


def _hopper_frame(x, y, z0, rng):
    """Stone tun (stave casing round the working pair), horse frame on its lid, grain hopper and a
    feed shoe, plus the meal spout running down to a sack. z0 = floor top."""
    seg = config.seg(64)
    rt, ht = 7.0, 4.6
    tun = cyl(x, y, z0, rt, ht, seg)
    stv = [box(rt - 0.35, rt + 1, -0.17, 0.17, z0 + 0.4, z0 + ht - 0.4).rotate((0, 0, a)).translate((x, y, 0))
           for a in np.arange(0, 360, 360 / 28)] if not config.FDM else []
    hp, hh = fdm_pick(0.3, 0.5), fdm_pick(0.7, 1.1)
    hoops = [cyl(x, y, zz, rt + hp, hh, seg) for zz in (z0 + 0.9, z0 + ht - 0.9 - hh)]
    lid = cyl(x, y, z0 + ht, rt - 0.6, 0.6, seg)
    zt = z0 + ht + 0.6
    legs = [rod((x + sx * 4.2, y + sy * 4.2, zt - 0.1), (x + sx * 3.2, y + sy * 3.2, zt + 5.0), config.r_haft(0.55))
            for sx in (-1, 1) for sy in (-1, 1)]
    zh = zt + 5.0
    hop = Manifold.batch_hull([box(x - 1.4, x + 1.4, y - 1.4, y + 1.4, zh - 0.5, zh - 0.49),
                               box(x - 4.8, x + 4.8, y - 4.8, y + 4.8, zh + 4.6, zh + 4.61)])
    wt = fdm_min(0.8, 1.2)
    hop_in = Manifold.batch_hull([box(x - 1.4 + wt, x + 1.4 - wt, y - 1.4 + wt, y + 1.4 - wt, zh + 0.4, zh + 0.41),
                                  box(x - 4.8 + wt, x + 4.8 - wt, y - 4.8 + wt, y + 4.8 - wt, zh + 4.7, zh + 4.71)])
    grain = Manifold.sphere(1.0, config.seg(32)).scale((3.6, 3.6, 1.6)).translate((x, y, zh + 3.4)) ^ box(
        x - 5, x + 5, y - 5, y + 5, zh, zh + 4.2)
    hopper = U([D(hop, [hop_in]), grain])
    shoe = rod((x, y, zh - 0.3), (x, y, zt), 1.0)
    # meal spout from the side of the tun down to a sack on the floor
    spout = rod((x + 1.0, y - rt + 0.3, z0 + 1.6), (x + 2.2, y - rt - 2.6, z0 + 3.6), fdm_min(0.8, 1.0))
    sack = _sack(x + 2.2, y - rt - 3.4, z0, r=2.2, h=5.2)
    return U([D(tun, stv), lid, shoe, hopper, spout, sack] + hoops + legs)


@make_room(("wheel", "walls"))
def watermill(seed=150):
    """Two-storey watermill beside its millrace. Fieldstone ground floor (the gear floor: the wheel
    shaft comes through the wall to a cogged pit wheel driving a lantern wallower on the upright
    shaft; ladder up to a trap; sacks), a half-timber upper floor (the stone floor: one pair of stones
    working under a tun with hopper and horse, a second pair opened up for dressing with the runner
    lying face up beside its bedstone; loading door with a sack hoist above it under the west gable)
    and a steep shingle roof. On the east side a plank millrace trough with a sluice gate carries the
    undershot wheel, a separate print whose axle drops into notched bearing blocks.
    Four pieces: walls, upper, roof, wheel."""
    rng = np.random.default_rng(seed)
    w, d = 54.0, 44.0
    xc = -4.2                              # building x: -31.2 .. 22.8; the race takes 24 .. 37.4
    xe = xc + w / 2                        # east wall outer face
    hg, hu = 36.0, 24.0                    # ground storey; upper storey
    za = 20.0                              # wheel shaft height
    clr = fdm_pick(0.3, 0.4)

    # ---- ground floor (local coords: building centred on x = 0)
    gf = {"front": [{"kind": "door", "u": -8.0, "z0": FLOOR, "w": 14.0, "h": 31.0, "leaf": "right"},
                    _win(17.0, z0=15.0, w=7.0, h=9.0)],
          "back": [_win(-10.0, z0=15.0, w=7.0, h=9.0), _win(12.0, z0=15.0, w=7.0, h=9.0)],
          "left": [_win(8.0, z0=14.0, w=7.0, h=9.0)]}
    g = walls(w, d, hg, gf, "stone", rng)
    g = g - floor_flags(w, d, FLOOR, rng, size=5.5)
    xi = w / 2 - T                          # inner face of the east wall (local)
    x_tun = 13.5
    gear = [_pit_wheel(19.6, za, 8.5, xi), _lantern(x_tun, 0, 26.0, 4.5),
            cyl(x_tun, 0, FLOOR - 0.2, 1.4, hg - 0.2 - FLOOR + 0.2, 8)]
    # plummer block carrying the shaft just inside the wall
    gear.append(box(xi - 3.0, xi + 0.1, -2.2, 2.2, FLOOR - 0.2, za - 1.5))
    lad = _ladder((-10.5, FLOOR - 0.2), (-17.5, hg - 0.4), 10.5, 15.5, n=11)
    sacks = [_sack(-1.0 + 4.6 * k, 17.0, FLOOR - 0.2, r=2.2, h=5.4) for k in range(3)] + \
            [_sack(2.0, 12.5, FLOOR - 0.2, lying=True, ang=15)]
    g = U([g, lad] + gear + sacks).translate((xc, 0, 0))

    # ---- millrace trough, bearings and sluice gate (world coords)
    yb = 25.0
    trough = [box(xe - 0.4, 37.0, -yb, yb, 0, 1.2),                       # floor, keyed into the wall
              box(24.0, 25.4, -yb, yb, 0, 6.0), box(35.6, 37.0, -yb, yb, 0, 6.0)]
    tcuts = []
    for zz in (2.0, 4.0):                                                # plank seams on the outer faces
        tcuts += [box(36.75, 38, -yb - 1, yb + 1, zz - 0.17, zz + 0.17), box(23.6, 24.25, -yb - 1, yb + 1, zz - 0.17, zz + 0.17)]
    stakes = [box(37.0 - 0.1, 37.7, y - 0.8, y + 0.8, 0, 6.6) for y in (-21.0, -11.0, 11.0, 21.0)]
    ties = [box(24.0, 37.0, y - 0.8, y + 0.8, 6.0 - 0.01, 7.2) for y in (-23.6,)]
    water = box(25.4, 35.6, -yb, 20.6, 1.19, 1.8)
    ripples = [box(25.9, 35.1, y - 0.3, y + 0.3, 1.7, 2.05) for y in np.arange(-23.0, -6.5, 2.7)] + \
              [box(25.9, 35.1, y - 0.3, y + 0.3, 1.7, 2.05) for y in np.arange(7.0, 19.5, 2.9)]
    pond = box(25.4, 35.6, 23.4, yb, 1.19, 4.2)                          # head water behind the gate
    rn = 1.3 + clr
    brg_in = _notched_block(xe - 0.4, 24.6, -2.6, 2.6, za - 4.0, za + 2.2, za, rn)
    brg_in_k = Manifold.batch_hull([box(xe - 0.4, xe, -2.2, 2.2, za - 7.0, za - 4.0),
                                    box(xe - 0.4, 24.6, -2.2, 2.2, za - 4.01, za - 4.0)])
    brg_out = _notched_block(35.6, 37.4, -2.6, 2.6, 1.0, za + 2.2, za, rn)
    gate = [box(24.0, 25.4, 20.6, 23.4, 0, 15.0), box(35.6, 37.0, 20.6, 23.4, 0, 15.0),
            box(24.0, 37.0, 20.6, 23.4, 15.0, 16.6),
            _planks(25.4, 35.6, 4.0, 10.5, 21.4, 22.6, vertical=False, pitch=2.1),
            cyl(30.5, 22.0, 10.4, fdm_min(0.6, 1.0), 9.2, 12),
            box(28.0, 33.0, 21.4, 22.6, 19.0, 20.0)]                       # rack rod and its handle
    race = D(U(trough + stakes + ties + gate + [water, pond, brg_in, brg_in_k, brg_out] + ripples), tcuts)
    walls_piece = U([g, race])

    # ---- upper floor (stone floor), drops onto the ground floor on a locating lip
    uf = {"front": [_win(-14.0, w=7.0, h=9.0, z0=9.0), _win(5.0, w=7.0, h=9.0, z0=9.0)],
          "back": [_win(-6.0, w=7.0, h=9.0, z0=9.0), _win(14.0, w=7.0, h=9.0, z0=9.0)],
          "left": [{"kind": "door", "u": 0.0, "z0": FLOOR, "w": 10.0, "h": 17.0, "leaf": "both"}],
          "right": [_win(0.0, z0=10.0, w=6.0, h=7.0)]}
    rng_u = np.random.default_rng(seed + 3)
    up = walls(w, d, hu, uf, "timber", rng_u)
    up = up - floorboards(w, d, FLOOR, pitch=3.0)
    hx0, hx1, hy0, hy1 = -22.5, -15.0, 9.5, 17.0                          # trap over the ladder
    up = up - box(hx0, hx1, hy0, hy1, -1, FLOOR + 1)
    trap = D(box(hx0, hx1, 1.0, 8.0, FLOOR - 0.1, FLOOR + 0.8),
          [box(hx0 - 1, hx1 + 1, y - 0.17, y + 0.17, FLOOR + 0.5, FLOOR + 1) for y in (3.3, 5.7)])
    ring = cyl(hx1 - 1.6, 4.5, FLOOR + 0.7, 0.9, 0.5, 16) - cyl(hx1 - 1.6, 4.5, FLOOR, fdm_pick(0.45, 0.3), 3, 12)
    z0 = FLOOR - 0.2
    rng_s = np.random.default_rng(seed + 5)
    stones = [_hopper_frame(x_tun, 0.0, z0, rng_s),
              _dressed_stone(-12.0, -8.0, z0, 6.5, 2.6, rng_s),
              _dressed_stone(1.5, -9.5, z0 + 1.2, 6.0, 2.4, rng_s, band=True)]
    blocks = [box(1.5 + s * 3.5 - 1.0, 1.5 + s * 3.5 + 1.0, -14.0, -5.0, z0, z0 + 1.3) for s in (-1, 1)]
    tools = [rod((-5.0, -2.0, z0 + 0.5), (-1.0, 1.5, z0 + 0.5), config.r_haft(0.5)),       # mill bill on the floor
             box(-5.8, -4.2, -2.8, -1.2, z0, z0 + 1.4)]
    usacks = [_sack(-2.0 + 4.6 * k, 16.0, z0, r=2.2, h=5.4) for k in range(3)] + [_sack(-8.0, 3.0, z0, lying=True, ang=-30)]
    up = U([up, trap, ring] + stones + blocks + tools + usacks).translate((xc, 0, hg))
    up = up + lip_frame(w, d, hg + 0.2, 3.2).translate((xc, 0, 0))

    # ---- roof with the sack hoist under the west gable, over the loading door
    rng_r = np.random.default_rng(seed + 1)
    hw = hg + hu
    roof, _ = gable_roof(w, d, hw, rng_r, pitch=50, kind="shingle", gable="plank")
    zb = hw + 13.0
    hoist = _hoist(-w / 2, zb)
    x_r = -w / 2 - 4.8 + 1.7
    hs = _sack(0, 0, 0, r=2.0, h=5.6).translate((x_r - 1.0, 0, zb - 13.0 - 1.4 - 5.6))
    roof = U([roof, hoist, hs]).translate((xc, 0, 0))

    wheel = _water_wheel(26.2, 34.8, za, 16.8, (23.0, 37.2))
    return {"walls": walls_piece, "upper": up, "roof": roof, "wheel": wheel}


watermill.open_view = (("roof",), ("roof", "upper"))
# ------------------------------------------------------------------ granary (#149)
def _staddle(x, y, z0, rng):
    """Mushroom staddle stone: a tapered stone post with a round cap. The cap's underside flares at
    45 degrees (it prints without supports) and its rim overhangs the post so rats cannot climb past."""
    hp = 7.4 + rng.uniform(-0.2, 0.2)
    post = cyl(x, y, z0 - 0.2, 2.7, hp + 0.3, config.seg(20), r2=1.8)
    flare = cyl(x, y, z0 + hp - 0.1, 1.8, 2.5, config.seg(40), r2=4.3)
    cap = cyl(x, y, z0 + hp + 2.4, 4.3, 1.4, config.seg(40))
    dome = cyl(x, y, z0 + hp + 3.8, 4.3, 0.5, config.seg(40), r2=3.8)
    # chisel marks: shallow flats round the post
    marks = [box(-0.3, 0.3, -3, 3, 0.6, hp - 0.6).translate((2.35, 0, 0)).rotate((0, 0, a)).translate((x, y, z0))
             for a in rng.uniform(0, 360, 3)] if not config.FDM else []
    return D(U([post, flare, cap, dome]), marks), z0 + hp + 4.3


def _grain_sack(x, y, z, rng, lean=0.0):
    """Tied grain sack: a squat body, a gathered neck with a cord and a tuft above it."""
    sx, sy, sz = rng.uniform(2.6, 3.0), rng.uniform(2.2, 2.5), rng.uniform(3.4, 3.8)
    body = Manifold.sphere(1.0, config.seg(32)).scale((sx, sy, sz)).translate((0, 0, sz - 0.6))
    body = body ^ box(-10, 10, -10, 10, 0, 20)
    zt = 2 * sz - 1.2
    neck = cyl(0, 0, zt - 0.5, 1.5, 1.6, config.seg(24), r2=1.0)
    cord = cyl(0, 0, zt + 0.7, 1.25, fdm_min(0.6, 1.0), config.seg(24))
    tuft = cyl(0, 0, zt + 1.0, 1.0, 1.0, config.seg(24), r2=1.5)
    return U([body, neck, cord, tuft]).rotate((lean, 0, rng.uniform(0, 360))).translate((x, y, z - 0.25))


def granary(seed=149):
    """Small clapboard grain store raised on four mushroom staddle stones on a packed-earth pad.
    Two oak bearers rest on the stone caps and carry the floor. A ladder climbs to the single door
    in the front wall (leaf swung open). Inside: a planked grain bin heaped with grain and a row of
    tied sacks. Small vents under the eaves. Two pieces: the body (pad, staddles, granary) and the
    removable 50-degree shingle roof, which carries a ridge finial at each end."""
    rng = np.random.default_rng(seed)
    w, d = 38.0, 31.0
    yc = 3.5                                  # body pushed back so the ladder fits in front of it
    hw = 35.0
    pad_h = 1.6
    P = 24.0                                  # earth pad half-size
    # packed-earth pad: bevelled plate with pebbles and a worn path to the ladder foot
    pad = bevel_plate(-P, P, -P, P, pad_h)
    peb = []
    for _ in range(26):
        px, py = rng.uniform(-P + 2.5, P - 2.5), rng.uniform(-P + 2.5, P - 2.5)
        r = rng.uniform(0.7, 1.3)
        peb.append(Manifold.sphere(1.0, config.seg(16)).scale((r * rng.uniform(1.0, 1.6), r, r * 0.55))
                   .rotate((0, 0, rng.uniform(0, 180))).translate((px, py, pad_h - 0.15)))
    path = []  # shallow ruts of a worn path (resin only: too fine for FDM)
    if not config.FDM:
        for x in (-11.0, -5.0):
            path.append(box(x - 0.4, x + 0.4, -P + 1.0, yc - d / 2, pad_h - 0.3, pad_h + 1))
    pad = D(U([pad] + peb), path)

    # staddle stones and the two bearers on their caps
    sx, sy = w / 2 - 4.5, d / 2 - 3.5
    stones, z_cap = [], 0.0
    for x in (-sx, sx):
        for y in (-sy, sy):
            st, z_cap = _staddle(x, y + yc, pad_h, rng)
            stones.append(st)
    bh = 2.6
    zf = z_cap + bh                           # underside of the granary floor slab
    bearers = []
    for y in (-sy, sy):
        b = box(-w / 2 - 1.6, w / 2 + 1.6, y + yc - 1.7, y + yc + 1.7, z_cap - 0.1, zf + 0.1)
        if not config.FDM:  # adze marks along the bearer faces
            b = D(b, [box(x, x + 0.4, y + yc - 2.5, y + yc + 2.5, z_cap + 0.8, zf - 0.8)
                      for x in np.arange(-w / 2, w / 2, 4.3)])
        bearers.append(b)
    # joist ends showing under the floor between the bearers, front and back
    joists = [box(x - 1.0, x + 1.0, -d / 2 + yc - 0.5, d / 2 + yc + 0.5, zf - 1.8, zf + 0.1)
              for x in (-w / 4, 0.0, w / 4)]

    # granary body: clapboard walls, door on the front, eave vents on every face
    du, dw = -8.0, 13.0
    vent = lambda u: {"kind": "window", "u": u, "z0": 26.0, "w": 6.0, "h": 4.5, "shutters": False}
    faces = {"front": [_door(du, dw, h=30.0, leaf="right"), vent(11.0)],
             "back": [vent(-9.0), vent(9.0)], "left": [vent(0.0)], "right": [vent(0.0)]}
    body = walls(w, d, hw, faces, "plank", rng)
    body = body - floorboards(w, d, FLOOR, pitch=3.0)
    # grain bin in the back-left corner: plank partitions and a heap of grain
    xi, yi = -w / 2 + T, d / 2 - T
    bx, by = -3.0, d / 2 - T - 12.0          # bin's open corner
    pt = fdm_min(1.0, 1.2)
    hb = 11.0
    bin_ = [_planks(xi - 0.1, bx, FLOOR - 0.1, FLOOR + hb, -pt / 2, pt / 2, vertical=False, pitch=2.6)
            .translate((0, by, 0)),
            _planks(by, yi + 0.1, FLOOR - 0.1, FLOOR + hb, -pt / 2, pt / 2, vertical=False, pitch=2.6)
            .rotate((0, 0, 90)).translate((bx, 0, 0)),
            box(bx - 1.0, bx + 1.0, by - 1.0, by + 1.0, FLOOR - 0.1, FLOOR + hb + 1.5)]   # corner post
    heap_c = ((xi + bx) / 2, (by + yi) / 2)
    heap = Manifold.sphere(1.0, config.seg(48)).scale(((bx - xi) / 2 + 0.4, (yi - by) / 2 + 0.4, hb - 1.5)) \
        .translate((heap_c[0], heap_c[1], FLOOR + 2.0))
    heap = heap ^ box(xi - 0.05, bx - 0.05, by + 0.05, yi + 0.05, FLOOR - 0.1, FLOOR + 30)
    if not config.FDM:  # grain texture: tiny dimples on the heap
        dims = []
        for _ in range(40):
            a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 0.8)
            ex, ey = (bx - xi) / 2 * r * math.cos(a), (yi - by) / 2 * r * math.sin(a)
            ez = FLOOR + 2.0 + (hb - 1.5) * math.sqrt(max(0.0, 1 - r * r))
            dims.append(Manifold.sphere(0.35, 12).translate((heap_c[0] + ex, heap_c[1] + ey, ez)))
        heap = D(heap, dims)
    # a scoop stuck in the heap
    scoop = rod((heap_c[0] + 2.0, heap_c[1] - 2.0, FLOOR + hb - 2.0), (heap_c[0] + 5.5, heap_c[1] - 5.5, FLOOR + hb + 4.0),
                config.r_haft(0.55))
    # sacks along the right wall and one by the door
    rng_s = np.random.default_rng(seed + 3)
    sacks = [_grain_sack(x, y, FLOOR, rng_s) for x, y in ((w / 2 - T - 3.4, 8.0), (w / 2 - T - 3.4, 2.4),
                                                           (w / 2 - T - 3.4, -3.2), (w / 2 - T - 8.8, 5.0))]
    sacks.append(_grain_sack(w / 2 - T - 3.6, 5.2, FLOOR + 6.2, rng_s, lean=8.0))
    body = U([body, heap, scoop] + bin_ + sacks).translate((0, yc, zf))

    # ladder from the pad up to the door threshold
    y_wall = yc - d / 2
    z_top = zf + FLOOR - 0.4
    yb0 = y_wall - 8.5
    rr = config.r_haft(0.65)
    lad = []
    for x in (du - 4.5, du + 4.5):
        lad.append(rod((x, yb0, pad_h - 0.3), (x, y_wall + 0.6, z_top), rr))
    nr = 5
    for k in range(1, nr + 1):
        f = k / (nr + 1)
        lad.append(rod((du - 4.5, yb0 + f * (y_wall - yb0), pad_h + f * (z_top - pad_h)),
                       (du + 4.5, yb0 + f * (y_wall - yb0), pad_h + f * (z_top - pad_h)), config.r_haft(0.5)))
    # a sickle hung on a peg beside the door
    hx, hz = du - dw / 2 - 5.0, zf + 22.0
    peg = cyl_y(hx, hz, 0.6, y_wall - 2.2, y_wall + 0.3, 16)
    blade = D(cyl_y(hx + 2.4, hz - 3.0, 3.0, y_wall - 1.5, y_wall - 0.5, config.seg(40)),
              [cyl_y(hx + 3.2, hz - 3.6, 2.4, y_wall - 2, y_wall, config.seg(40)), box(hx - 1, hx + 6, y_wall - 2, y_wall, hz - 7, hz - 3.0)])
    handle = box(hx - 0.7, hx + 0.7, y_wall - 1.6, y_wall - 0.2, hz - 7.5, hz - 0.5)
    sickle = U([peg, blade, handle])

    walls_piece = U([pad, body, sickle] + stones + bearers + joists + lad)

    # roof: shingles, plank gables, a carved finial at each gable apex
    rng_r = np.random.default_rng(seed + 1)
    roof, info = gable_roof(w, d, hw, rng_r, pitch=50, kind="shingle", gable="plank")
    fin = []
    for s in (-1, 1):
        x = s * (w / 2 + 0.4)
        z = info["ridge_top"] - 0.5
        fin.append(cyl(x, 0, z, 0.9, 4.0, 16) + Manifold.sphere(1.3, 16).translate((x, 0, z + 4.4)))
    roof = U([roof] + fin).translate((0, yc, zf))
    return {"walls": walls_piece, "roof": roof}


# ------------------------------------------------------------------ windmill (#151)
WM_R0, WM_K = 18.5, 0.07          # tower outer radius at z = 0 and its taper (mm per mm of height)
WM_SPLIT, WM_TOP = 38.0, 64.0     # ground floor / millstone floor split, stone top
WM_CURB = 1.6                     # timber curb ring on the stone top; the cap turns on it


def _wm_r(z):
    return WM_R0 - WM_K * z


def _frustum(z0, z1, dr=0.0, seg=None):
    return cyl(0, 0, z0, _wm_r(z0) + dr, z1 - z0, seg or config.seg(128), r2=_wm_r(z1) + dr)


def _wm_place(m, az, z):
    """Face-local geometry (y = 0 on the tower's outer surface at height z, -y outwards) onto the
    tower at azimuth az (0 = front / -Y, 90 = east / +X)."""
    return m.translate((0, -_wm_r(z), 0)).rotate((0, 0, az))


def _wm_skin(m, z0, z1, proud):
    """Clip face-local dressing (placed) to a skin from the wall's inner half out to `proud` beyond
    the outer surface, so flat dressing follows the curved wall."""
    return m ^ (_frustum(z0, z1, proud) - _frustum(z0 - 1, z1 + 1, -T + 0.6))


def _round_stones(z0, z1, rng, clear):
    """Coursed fieldstone on the tapered tower: each course is a ring with a vertical face standing
    0.4-0.65 mm (FDM 0.8-1.1 mm) proud at its top (a little more at its foot, where the tower is wider),
    split by staggered vertical joints. `clear` lists (azimuth, zc, half-width, z_lo, z_hi) areas kept
    free for an opening's dressing; a course that overlaps one is cut away over its whole height
    there, so no sliver of a course is left above or below the dressing."""
    g = fdm_pick(0.35, 0.6)
    pr = fdm_pick((0.4, 0.65), (0.3, 0.5))
    sl = fdm_pick((5.0, 8.0), (9.0, 13.0))     # stone lengths (FDM: longer stones, fewer joints)
    rings, z = [], z0
    while z < z1 - 0.8:
        ch = min(rng.uniform(3.6, 4.4), z1 - z)
        if z1 - z - ch < 2.4:
            ch = z1 - z
        za, zb = z + g / 2, z + ch - g / 2
        # vertical outer face (a tapered face would leave a knife edge at the course's foot)
        ring = cyl(0, 0, za, _wm_r(zb) + rng.uniform(*pr), zb - za, config.seg(128)) - _frustum(za - 1, zb + 1, -1.0)
        r = _wm_r(z)
        slits, a = [], rng.uniform(0, 360)
        a_end = a + 360 - math.degrees(sl[0] / r)   # the last stone of the course is a full stone too
        while a < a_end:
            slits.append(box(-g / 2, g / 2, -r - 3, -r + 1.3, z - 1, z + ch + 1).rotate((0, 0, a)))
            a += math.degrees(rng.uniform(*sl) / r)
        cuts = []
        for az, zc, hw, lo, hi in clear:   # a radial wedge, so no shell of a stone is left at its sides
            if lo < zb and hi > za:
                f = 40.0 / _wm_r(zc)
                cuts.append(Manifold.batch_hull([box(-0.05, 0.05, -0.1, 0.1, za - 1, zb + 1),
                                                 box(-hw * f, hw * f, -40.0, -39.9, za - 1, zb + 1)]).rotate((0, 0, az)))
        # the joints cut right through each course, so every stone is its own body: drop the
        # slivers left where a course meets an opening's clearance
        stones = D(ring, slits + cuts).decompose()
        rings += [s for s in stones if s.volume() > 2.5 * (zb - za)]
        z += ch
    return U(rings)


def _wm_opening(az, zc, w, h, arch=False):
    """Through-cut for an opening on the tower (world), centred on height zc."""
    top = zc + h / 2 - (w / 2 if arch else 0)
    c = box(-w / 2, w / 2, -6, T + 6, zc - h / 2, top)
    if arch:
        c = c + cyl_y(0, top, w / 2, -6, T + 6)
    return _wm_place(c, az, zc)


def _wm_window(az, z0, w, h, rng):
    """Small window: cut, plus a stone sill, lintel and jamb blocks and a single bar, in world."""
    zc = z0 + h / 2
    cut = _wm_opening(az, zc, w, h)
    mf = max(1.0, config.min_feature())
    dress = [box(-w / 2 - 1.4, w / 2 + 1.4, -1.0, 3.0, z0 - 1.4, z0),          # sill
             box(-w / 2 - 2.0, w / 2 + 2.0, -0.8, 3.0, z0 + h, z0 + h + 2.4)]  # lintel
    for s in (-1, 1):
        for k, zz in enumerate(np.arange(z0, z0 + h - 0.1, 3.0)):
            wide = 2.0 if k % 2 == 0 else 1.3
            xa, xb = sorted((s * w / 2, s * (w / 2 + wide)))
            dress.append(box(xa, xb, -0.7, 3.0, zz + 0.2, min(zz + 2.8, z0 + h)))
    dress = _wm_skin(_wm_place(U(dress), az, zc), z0 - 2, z0 + h + 3, 1.0)
    bar = _wm_place(box(-mf / 2, mf / 2, -3, T + 3, z0 - 0.5, z0 + h + 0.5), az, zc) ^ cut
    return cut, U([dress, bar]), (az, zc, w / 2 + 2.4, z0 - 1.6, z0 + h + 2.6)


def _wm_sack(x, y, z, rng, lying=False, ang=0.0):
    """Grain sack: a squat rounded body with a tied neck (standing) or a fat roll (lying)."""
    if lying:
        body = Manifold.sphere(1.0, config.seg(32)).scale((3.6, 2.3, 1.9)).translate((0, 0, 1.6))
        body = body ^ box(-9, 9, -9, 9, 0, 9)
        tie = cyl_x(0, 1.6, 1.0, 3.2, 4.6, 16)
        m = U([body, tie])
    else:
        body = Manifold.sphere(1.0, config.seg(32)).scale((2.5, 2.2, 3.1)).translate((0, 0, 2.6))
        body = body ^ box(-9, 9, -9, 9, 0, 9)
        neck = cyl(0, 0, 4.8, 1.0, 1.8, 16) + cyl(0, 0, 6.4, 1.35, 0.6, 16)
        m = U([body, neck])
    return m.rotate((0, 0, ang)).translate((x, y, z))


def _wm_door_leaf(y_h, z0, w, h):
    """Arch-topped plank door swung 90 degrees into the tower against the left jamb (world).
    Planks show on its +X face; two ledges and a ring handle."""
    th = fdm_pick(1.2, 1.4)
    x1 = -w / 2 + th
    top = z0 + h - w / 2 - 0.3
    shape = box(-w / 2, x1, y_h, y_h + w - 0.3, z0, top) + cyl_x(y_h + (w - 0.3) / 2, top, (w - 0.3) / 2, -w / 2, x1)
    grooves = [box(x1 - 0.3, x1 + 0.1, y - 0.17, y + 0.17, z0 - 1, z0 + h + 1) for y in np.arange(y_h + 2.6, y_h + w - 1, 2.6)]
    leaf = D(shape, grooves)
    lt = fdm_min(1.1, 1.2)
    ledges = [box(x1 - 0.1, x1 + fdm_pick(0.7, 1.0), y_h + 0.4, y_h + w - 0.8, zz, zz + lt) for zz in (z0 + 4.0, z0 + 20.0)]
    ring = cyl_x(y_h + w - 2.4, z0 + h * 0.45, 0.8, x1, x1 + 1.4, 16)
    return U([leaf, ring] + ledges)


def _wm_tower_lower(rng):
    """Ground (meal) floor of the tower: walls, door, east window, flagstone floor, ladder, sacks."""
    zt = WM_SPLIT
    s = _frustum(0, zt) - _frustum(FLOOR, zt + 1, -T)
    # battered footing: a wider stone course with a 45-degree weathering top
    foot = Manifold.batch_hull([cyl(0, 0, 0, WM_R0 + 1.2, 2.0, config.seg(128)),
                                cyl(0, 0, 2.0, _wm_r(3.2) + 0.01, 1.2, config.seg(128))])
    fg = fdm_pick(0.17, 0.3)
    foot = D(foot, [box(-fg, fg, -WM_R0 - 3, -WM_R0 + 2, -1, 2.0).rotate((0, 0, a)) for a in np.arange(5, 365, 360 / 26)])
    # door: arched, 13 x 31 mm, with a stone surround and a step
    dw, dh = 13.0, 31.0
    zc = FLOOR + dh / 2
    door_cut = _wm_opening(0, zc, dw, dh, arch=True)
    at = FLOOR + dh - dw / 2
    dress = []
    for sd in (-1, 1):
        for k, zz in enumerate(np.arange(FLOOR, at, 3.4)):
            wide = 2.6 if k % 2 == 0 else 1.6
            xa, xb = sorted((sd * dw / 2, sd * (dw / 2 + wide)))
            dress.append(box(xa, xb, -0.8, 3.0, zz + 0.2, min(zz + 3.2, at)))
    # voussoirs: a ring of wedge stones round the arch, with a proud keystone
    vr = D(cyl_y(0, at, dw / 2 + 2.6, -0.8, 3.0), [cyl_y(0, at, dw / 2, -2, 4), box(-20, 20, -2, 4, at - 20, at)])
    vj = [box(-0.17, 0.17, -2, 4, 0, dw).rotate((0, a, 0)).translate((0, 0, at)) for a in np.arange(-67.5, 70, 22.5)]
    dress.append(D(vr, vj))
    dress.append(box(-1.3, 1.3, -1.3, 3.0, at + dw / 2 - 0.4, at + dw / 2 + 3.0))
    dress = _wm_skin(_wm_place(U(dress), 0, zc), 0, zt, 1.4)
    door_clear = (0, zc, dw / 2 + 3.0, 0, at + dw / 2 + 3.2)
    step = box(-dw / 2 - 1.0, dw / 2 + 1.0, -_wm_r(0) - 3.2, -_wm_r(0) + 1.0, 0, FLOOR - 0.2)
    # east window
    w_cut, w_dress, w_clear = _wm_window(90, 19.0, 5.0, 8.0, rng)
    stones = _round_stones(3.2, zt, rng, [door_clear, w_clear])
    body = D(U([s, foot, stones]), [door_cut, w_cut])
    body = U([body, dress, w_dress, step])
    # flagstone floor, clipped to the room
    ri = _wm_r(FLOOR) - T
    flags = floor_flags(2 * ri + 2 * T, 2 * ri + 2 * T, FLOOR, rng, size=4.6) ^ cyl(0, 0, -1, ri - 0.05, 5, config.seg(96))
    body = body - flags
    # door leaf swung in against the left jamb
    xh = -dw / 2
    y_h = -math.sqrt(max(0.0, (_wm_r(zc) - T) ** 2 - xh * xh)) - 0.3
    body = body + _wm_door_leaf(y_h, FLOOR, dw, dh)
    # ladder leaning on the back wall up to the trap in the millstone floor
    rr = config.r_haft(0.6)
    lad = []
    for x in (-2.6, 2.6):
        y_top = math.sqrt((_wm_r(zt - 1) - T) ** 2 - x * x) - 0.2
        lad.append(rod((x, 8.4, FLOOR - 0.2), (x, y_top, zt - 1.0), rr))
    for zz in np.arange(FLOOR + 3.5, zt - 2.0, 3.6):
        f = (zz - FLOOR) / (zt - 1.0 - FLOOR)
        yy = 8.4 + f * (math.sqrt((_wm_r(zt - 1) - T) ** 2 - 6.8) - 0.2 - 8.4)
        lad.append(rod((-2.6, yy, zz), (2.6, yy, zz), config.r_haft(0.45)))
    # sacks along the west wall and a plank meal bin on the east side
    rng_s = np.random.default_rng(1510)
    sacks = [_wm_sack(-10.0, 3.0, FLOOR - 0.2, rng_s, ang=20), _wm_sack(-9.0, 8.0, FLOOR - 0.2, rng_s, ang=-15),
             _wm_sack(-7.5, -5.0, FLOOR - 0.2, rng_s, lying=True, ang=70)]
    bt = fdm_min(1.0, 1.2)
    bin_ = D(box(6.0, 12.0, -1.0, 6.0, FLOOR - 0.2, FLOOR + 8.0), [box(6.0 + bt, 12.0 - bt, -1.0 + bt, 6.0 - bt, FLOOR + 1.5, FLOOR + 9)])
    bin_ = D(bin_, [box(5.0, 13.0, -1.3, -0.7, z - 0.17, z + 0.17) for z in (FLOOR + 2.6, FLOOR + 5.2)])
    meal = box(6.0 + bt - 0.05, 12.0 - bt + 0.05, -1.0 + bt - 0.05, 6.0 - bt + 0.05, FLOOR + 1.4, FLOOR + 5.5)
    return U([body, bin_, meal] + lad + sacks)


def _wm_tower_upper(rng):
    """Millstone floor: tower walls from the split to the stone top, the floor slab with a locating
    lip (gapped over the ladder), a trap with its hatch thrown open, the back window, the timber
    curb the cap turns on, and the stones (staved tun, horse and hopper) with two sacks."""
    z0, zt = WM_SPLIT, WM_TOP
    zf = z0 + FLOOR
    s = _frustum(z0, zt) - _frustum(zf, zt + 1, -T)
    # locating lip under the slab: drops inside the ground floor's wall top; gap over the ladder
    ri0 = _wm_r(z0) - T - CLEAR
    lip = cyl(0, 0, z0 - 3.0, ri0, 3.01, config.seg(96)) - cyl(0, 0, z0 - 4, ri0 - 1.6, 5, config.seg(96))
    lip = lip - Manifold.batch_hull([box(-0.1, 0.1, 0, 0.1, z0 - 5, z0 + 1),
                                     box(-ri0 * 0.7, ri0 * 0.7, ri0 * 1.5, ri0 * 1.5 + 0.1, z0 - 5, z0 + 1)])
    # trap over the ladder with its hatch standing open
    trap = box(-3.6, 3.6, 6.8, 12.2, z0 - 1, zf + 1)
    ht = fdm_pick(1.4, 1.6)
    hatch = _planks(-3.4, 3.4, zf, zf + 5.2, 0, ht, pitch=fdm_pick(2.2, 2.6)).translate((0, 6.8 - ht, 0))
    # back window and stonework
    w_cut, w_dress, w_clear = _wm_window(180, 47.0, 5.0, 8.0, rng)
    stones = _round_stones(z0, zt, rng, [w_clear])
    body = D(U([s, stones, lip]), [w_cut, trap])
    body = U([body, w_dress, hatch])
    # floorboards
    ri = _wm_r(zf) - T
    fb = U([box(-ri, ri, y - 0.15, y + 0.15, zf - 0.3, zf + 0.1) for y in np.arange(-ri + 2.8, ri, 2.8)])
    body = body - ((fb ^ cyl(0, 0, zf - 1, ri - 0.05, 2, config.seg(96))) - box(-5.0, 5.0, 5.4, 14.0, zf - 2, zf + 2))
    # curb: a timber ring on the stone top, scarf joints every 45 degrees
    rt = _wm_r(zt)
    curb = cyl(0, 0, zt, rt + 0.8, WM_CURB, config.seg(128)) - cyl(0, 0, zt - 1, rt - T, WM_CURB + 2, config.seg(128))
    curb = D(curb, [box(-0.17, 0.17, -rt - 2, -rt + 1.0, zt + 0.4, zt + WM_CURB + 1).rotate((0, 0, a)) for a in np.arange(22.5, 380, 45)])
    # the stones: staved tun (casing) round the runner, a horse and hopper over it, a meal spout
    cx, cy = -2.0, -3.5
    tr, tz = 6.4, 4.2
    tun = cyl(cx, cy, zf - 0.1, tr, tz + 0.1, config.seg(64))
    if config.FDM:   # FDM: two proud hoops instead of stave grooves
        tun = U([tun] + [cyl(cx, cy, zz, tr + 0.6, 1.1, config.seg(64)) for zz in (zf + 0.6, zf + tz - 1.7)])
    else:
        tun = D(tun, [box(-0.17, 0.17, -tr - 1, -tr + 0.3, zf + 0.6, zf + tz + 1).rotate((0, 0, a)).translate((cx, cy, 0))
                      for a in np.arange(0, 360, 15.0)])
    lid = cyl(cx, cy, zf + tz, tr - 0.6, 0.6, config.seg(64))
    eye = cyl(cx, cy, zf + tz + 0.6, 1.4, 0.4, 24)
    hz0, hz1 = zf + tz + 3.6, zf + tz + 8.0
    hb, htp = 1.8, 5.2
    hw_ = fdm_pick(1.3, 1.7)
    # hopper filled with grain: solid, with the grain heaped a little below the rim
    hop = (Manifold.batch_hull([box(cx - hb, cx + hb, cy - hb, cy + hb, hz0, hz0 + 0.01), box(cx - htp, cx + htp, cy - htp, cy + htp, hz1 - 1.5, hz1 - 1.49)])
           + box(cx - htp, cx + htp, cy - htp, cy + htp, hz1 - 1.5, hz1))   # vertical rim board round the top
    hop = hop - box(cx - htp + hw_, cx + htp - hw_, cy - htp + hw_, cy + htp - hw_, hz1 - 0.8, hz1 + 1)
    grain = Manifold.sphere(1.0, config.seg(32)).scale((htp - hw_, htp - hw_, 1.2)).translate((cx, cy, hz1 - 0.8)) \
        ^ box(cx - htp + hw_, cx + htp - hw_, cy - htp + hw_, cy + htp - hw_, hz1 - 0.9, hz1 + 2)
    shoe = box(cx - 0.9, cx + 0.9, cy - 0.9, cy + 0.9, zf + tz + 0.5, hz0 + 0.2)
    legs = [rod((cx + sx * 4.2, cy + sy * 4.2, zf + tz + 0.4), (cx + sx * 3.6, cy + sy * 3.6, hz0 + 2.0), config.r_haft(0.5))
            for sx in (-1, 1) for sy in (-1, 1)]
    spout = rod((cx + tr - 0.6, cy, zf + 2.4), (cx + tr + 3.0, cy, zf + 0.8), config.r_haft(0.8))
    rng_s = np.random.default_rng(1511)
    sacks = [_wm_sack(7.5, -4.0, zf - 0.2, rng_s, ang=10), _wm_sack(8.0, 1.5, zf - 0.2, rng_s, lying=True, ang=95)]
    return U([body, curb, tun, lid, eye, hop, grain, shoe, spout] + legs + sacks)


def _wm_cap(rng):
    """Boat-shaped cap (world): battened boards, a planked front breast with the windshaft's poll end
    and the hub peg, a finial, a plug ring that drops into the curb so the cap turns, and a
    fantail on its stage at the back."""
    zb = WM_TOP + WM_CURB
    ax, ay, az = 15.2, 18.0, 10.0
    yf = -12.5
    ell = Manifold.sphere(1.0, config.seg(96)).scale((ax, ay, az))
    body = ell ^ box(-30, 30, yf, 30, 0, 30)
    # half-round battens over the board joints, running front to back along the curve
    rb = fdm_pick(0.55, 0.65)
    bat = []
    for a in np.radians(np.arange(-72, 73, 12.0)):
        k = 1.0 / math.sqrt((math.sin(a) / ax) ** 2 + (math.cos(a) / az) ** 2)
        pts = []
        for y in np.linspace(yf + 0.4, ay - 2.0, 14):
            rho = k * math.sqrt(max(0.0, 1 - (y / ay) ** 2))
            pts.append((rho * math.sin(a), y, rho * math.cos(a)))
        balls = [Manifold.sphere(rb, 12).translate(q) for q in pts]
        bat += [Manifold.batch_hull([balls[i], balls[i + 1]]) for i in range(len(balls) - 1)]
    body = U([body, U(bat) ^ box(-30, 30, yf, 30, 0.8, 30)])
    # front breast: vertical planks and a weather beam
    body = D(body, [box(x - 0.17, x + 0.17, yf - 1, yf + 0.3, 2.4, 20) for x in np.arange(-12, 12.5, 2.4)])
    wb = box(-20, 20, yf - 0.7, yf + 0.5, 0, 2.2) ^ Manifold.sphere(1.0, config.seg(96)).scale((ax + 0.7, ay + 0.7, az + 0.7))
    skirt = (Manifold.sphere(1.0, config.seg(96)).scale((ax + 0.6, ay + 0.6, az)) ^ box(-30, 30, yf, 30, 0, 1.6)) - box(-30, 30, -30, 30, 1.6, 2)
    zh = 4.5
    poll = cyl_y(0, zh, 3.0, yf - 5.0, yf + 0.2, config.seg(48))
    bands = [cyl_y(0, zh, 3.3, y0, y0 + fdm_min(0.8, 1.1), config.seg(48)) for y0 in (yf - 1.6, yf - 4.6)]
    rp = fdm_pick(1.5, 1.8)
    peg = cyl_y(0, zh, rp, yf - 9.2, yf - 4.9, config.seg(32))
    finial = cyl(0, 2.0, az - 0.6, 0.8, 2.2, 16) + Manifold.sphere(1.3, 24).translate((0, 2.0, az + 2.0))
    # plug: a ring that drops into the curb (the cap turns in it)
    rp_o = _wm_r(WM_TOP) - T - CLEAR
    plug = cyl(0, 0, -3.0, rp_o, 3.01, config.seg(96)) - cyl(0, 0, -4, rp_o - 1.6, 5, config.seg(96))
    # fantail: two sheers run back from under the cap to a stage with posts, an axle and six blades
    yfan, zfan = 20.0, 12.0
    pw = fdm_min(1.0, 1.2)
    stage = []
    for s in (-1, 1):
        xa, xb = sorted((s * 2.2, s * 3.4))
        stage.append(box(xa, xb, 6.0, yfan + 0.6, 0, 1.6))
        stage.append(box(xa, xb, yfan - 0.6, yfan + 0.6, 0, zfan + 1.2))
        stage.append(rod(((xa + xb) / 2, yfan - 0.5, zfan - 1.0), ((xa + xb) / 2, 12.0, 6.6), config.r_haft(0.55)))
    axle = cyl_x(yfan, zfan, 0.8, -3.0, 3.0, 16)
    hubf = cyl_x(yfan, zfan, 1.6, -1.5, 1.5, 24)
    bt = fdm_pick(0.8, 1.1)
    blades = [box(-1.3, 1.3, -bt / 2, bt / 2, 1.2, 5.0).rotate((0, 0, 30)).rotate((k * 60.0, 0, 0)).translate((0, yfan, zfan))
              for k in range(6)]
    cap = U([body, wb, skirt, poll, peg, finial, plug, axle, hubf] + bands + stage + blades)
    return cap.translate((0, 0, zb)), zb + zh, yf - 4.9, rp


def _wm_sails(zc, y_hub, rp):
    """Four lattice (common) sails in the X pose on a hub that slides onto the cap's peg. Each sail:
    a whip, a leading board, sail bars and two hemlocks, with the sailcloth furled along the whip."""
    y0, y1 = y_hub - 4.3, y_hub - 0.3          # hub front / back faces
    hub = cyl_y(0, 0, 4.5, y0, y1, config.seg(48))
    boss = cyl_y(0, 0, 2.8, y0 - 0.9, y0 + 0.1, config.seg(32))
    bw = fdm_pick(0.8, 1.0)
    ya, yb = y0 + 0.4, y0 + 1.6                # lattice depth
    sails = []
    for k in range(4):
        bx = lambda u0, u1, v0, v1, d0, d1: box(u0, u1, d0, d1, v0, v1)   # (u, v, depth) -> (x, z, y)
        parts = [bx(2.0, 29.0, -0.9, 0.9, y0 - 0.2, y0 + 1.8),                 # whip
                 bx(8.0, 28.0, -2.2, -0.8, ya, ya + fdm_min(0.9, 1.1))]        # leading board
        for u in np.arange(8.4, 28.2, 2.45):
            parts.append(bx(u - bw / 2, u + bw / 2, -0.9, 6.0, ya, yb))       # sail bars
        for v0 in (2.8, 5.2):
            parts.append(bx(8.0, 28.4, v0, v0 + fdm_pick(0.8, 1.0), ya, yb))   # hemlocks
        parts.append(bx(28.4 - fdm_pick(0.9, 1.3), 28.4, -2.2, 6.0, ya, yb))      # tip bar
        roll = rod((9.0, y0 - 0.2, -1.6), (26.5, y0 - 0.2, -1.6), 0.85, 16)
        tw = fdm_pick(0.35, 0.55)
        ties = [cyl_x(y0 - 0.2, -1.6, 1.1, u - tw, u + tw, 16) for u in (12.0, 18.5, 25.0)]
        sail = U(parts + [roll] + ties)
        # local frame: u along +X, v along +Z; swing it to 45 + 90k degrees about the windshaft (Y)
        sails.append(sail.rotate((0, -(45.0 + 90.0 * k), 0)))
    out = U([hub, boss] + sails)
    out = out - cyl_y(0, 0, rp + fdm_pick(0.3, 0.4), y0, y1 + 2, config.seg(32))   # blind: the boss caps the peg
    return out.translate((0, 0, zc))


def _wm_sack_hoist(th=0.0, zb=59.0):
    """Detail pass: a sack hoist on the side of the millstone floor: a timber beam run out through the
    wall under a little hood, a pulley block at its end, and a rope with a full sack hauled up under it
    (kept above the upper piece's base, so nothing hangs past it)."""
    c, s_ = math.cos(th), math.sin(th)
    o = np.array([c, s_, 0.0])
    t = np.array([-s_, c, 0.0])
    r = _wm_r(zb)
    b0 = o * (r - 1.5) + np.array([0, 0, zb])
    b1 = o * (r + 5.0) + np.array([0, 0, zb])
    bw = fdm_pick(1.1, 1.3)
    beam = box(-bw, bw, -bw, bw, 0, float(np.linalg.norm(b1 - b0))).rotate((0, 90, math.degrees(th))).translate(tuple(b0))
    hood = Manifold.batch_hull([box(-2.2, 2.2, -0.6, 0.6, 0, 0.8).rotate((0, 0, math.degrees(th) + 90)).translate(tuple(o * (r - 1.2) + np.array([0, 0, zb + 2.2]))),
                                box(-2.4, 2.4, -0.6, 0.6, 0, 0.8).rotate((0, 0, math.degrees(th) + 90)).translate(tuple(o * (r + 2.6) + np.array([0, 0, zb + bw - 0.2])))])
    pc = o * (r + 4.0) + np.array([0, 0, zb - bw - 0.9])
    pul = cyl(0, 0, -0.5, 1.0, 1.0, config.seg(20)).rotate((90, 0, math.degrees(th) + 90)).translate(tuple(pc))   # pulley sheave
    strap = rod(tuple(pc + np.array([0, 0, 0.9])), tuple(pc + np.array([0, 0, bw + 0.9])), fdm_pick(0.35, 0.5))
    rope_bot = pc + np.array([0, 0, -6.5])
    rope = rod(tuple(pc + t * 0.9), tuple(rope_bot + t * 0.9), fdm_pick(0.3, 0.5))  # off the sheave's rim
    sack = Manifold.sphere(1.0, config.seg(24)).scale((1.8, 1.6, 2.4)).translate(tuple(rope_bot + t * 0.9 + np.array([0, 0, -1.8])))
    neck = cyl(*(rope_bot + t * 0.9)[:2], rope_bot[2] - 0.6, 0.7, 1.0, config.seg(16))
    return U([beam, hood, pul, strap, rope, sack, neck])


def _wm_date_stone(z=FLOOR + 31.0 + 4.2):
    """Detail pass: a carved date stone set in the wall over the door: a proud panel with a raised border."""
    r = _wm_r(z)
    panel = box(-3.6, 3.6, -r - 0.9, -r + 1.5, z, z + 3.0)
    border = D(box(-3.6, 3.6, -r - 1.25, -r - 0.8, z, z + 3.0), [box(-3.0, 3.0, -r - 2, -r, z + 0.55, z + 2.45)])
    return U([panel, border])


@make_room(("tower", "upper"))
def windmill(seed=151):
    """Tower windmill: a tapered fieldstone tower in two pieces (ground floor with the door, and the
    millstone floor that lifts off it), a boat-shaped cap that turns on the curb with a fantail at
    its back, and four lattice sails on a hub that slides onto the cap's peg. Detail pass: a sack hoist
    (beam under a hood, pulley block, rope and a hauled sack) on the east side of the millstone floor,
    and a carved date stone over the door (resin only)."""
    rng = np.random.default_rng(seed)
    lower = _wm_tower_lower(rng)
    if not config.FDM:  # FDM keeps the tower as it was: the date stone's sampled area tips its thin fraction over 1%
        lower = lower + _wm_date_stone()
    upper = _wm_tower_upper(np.random.default_rng(seed + 1)) + _wm_sack_hoist()
    cap, zc, y_hub, rp = _wm_cap(np.random.default_rng(seed + 2))
    sails = _wm_sails(zc, y_hub, rp)
    return {"tower": lower, "upper": upper, "cap": cap, "sails": sails}


RUSTIC = {
    "rustic_farmhouse": ("Farmhouse", (3, 2), farmhouse),
    "rustic_barn": ("Timber Barn", (3, 3), barn),
    "rustic_watermill": ("Watermill", (3, 2), watermill),
    "rustic_granary": ("Granary", (2, 2), granary),
    "rustic_windmill": ("Windmill", (2, 2), windmill),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/rustic.py",
#  "items": [
#   {"id": "village:rustic_barn", "name": "Timber Barn", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/rustic_barn.jpg", "function": "barn",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:rustic_farmhouse", "name": "Farmhouse", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_farmhouse.jpg", "function": "farmhouse",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:rustic_granary", "name": "Granary", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_granary.jpg", "function": "granary",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:rustic_watermill", "name": "Watermill", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_watermill.jpg", "function": "watermill",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:rustic_windmill", "name": "Windmill", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_windmill.jpg", "function": "windmill",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///

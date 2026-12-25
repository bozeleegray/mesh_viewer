"""Rustic Town Stable (#156, `rustic_stable`, 3x2).

A clapboard stable block on a fieldstone plinth, standing on a packed-earth yard pad. Three
stalls open off the long front wall, each through a split (stable) door: the lower leaves are shut
with a half-door shelf on top; the left stall's upper leaf is shut too, while the middle and right
stalls' upper leaves are swung open square to the wall. Above the middle door a hayloft door stands
open with hay heaped on its sill and wisps hanging over it. In the yard: a hitching rail on the east
end with a tie ring, and a plank water trough with a bucket by the front corner. Inside: plank stall
partitions with posts, a hay rack and manger in each stall, cobbled floor with straw bedding, and
corbels that carry the hayloft. Three pieces: walls, hayloft floor (bales and a hay heap) and a
removable 50-degree thatched roof.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import (CLEAR, FLOOR, G, T, D, U, _planks, bevel_plate, box, cyl, cyl_x, cyl_y, door_leaf, floor_flags,
                          gable_roof, on_face, rod, walls)
from village.rustic import _hay_bale


def _lump(x, y, z, sx, sy, sz, seg=24):
    return Manifold.sphere(1.0, config.seg(seg)).scale((sx, sy, sz)).translate((x, y, z))


def _split_door_shut(u, w, h, upper_open=None):
    """Split stable door in face-local coords (outer face y = 0, wall inner face y = T).
    The lower leaf is shut in the opening, set 0.6 mm back, with a half-door shelf along its top.
    upper_open: None (upper leaf shut too), 'left' or 'right' (upper leaf swung out square to the
    wall, hinged on that jamb)."""
    x0, x1 = u - w / 2, u + w / 2
    zm = FLOOR + h * 0.5
    sp = fdm_pick(2.4, 2.8)
    lower = _planks(x0 - 0.05, x1 + 0.05, FLOOR - 0.05, zm, 0.6, T, pitch=sp)
    shelf = box(x0 - 0.05, x1 + 0.05, -1.4, T, zm - fdm_min(1.0, 1.2), zm)
    yb = fdm_pick(0.1, -0.2)
    ledges = [box(x0 + 0.4, x1 - 0.4, yb, 0.7, z, z + fdm_min(1.0, 1.1)) for z in (FLOOR + 2.5, zm - 3.4)]
    bolt = box(x1 - 3.2, x1 - 0.4, yb - 0.4, 0.7, FLOOR + 7.5, FLOOR + 8.5) + cyl_y(x1 - 2.4, FLOOR + 8.0, 0.7, yb - 1.0, 0.7, 16)
    parts = [lower, shelf, bolt] + ledges
    zu0, zu1 = zm + 0.5, FLOOR + h
    if upper_open is None:
        parts.append(_planks(x0 - 0.05, x1 + 0.05, zu0, zu1, 0.6, T, pitch=sp))
        parts += [box(x0 + 0.4, x1 - 0.4, yb, 0.7, z, z + fdm_min(1.0, 1.1)) for z in (zu0 + 2.0, zu1 - 3.0)]
        parts.append(cyl_y(u, zu0 + (zu1 - zu0) * 0.5, 0.8, yb - 0.8, 0.7, 16))     # knob
    else:
        # door_leaf lies along +X from the hinge; rotate so it stands out from the wall (-Y)
        leaf = door_leaf(0.0, w, zu0, zu1)
        if upper_open == "left":
            leaf = leaf.rotate((0, 0, -90)).translate((x0 + 0.85, 0.0, 0))
        else:
            leaf = leaf.mirror((1, 0, 0)).rotate((0, 0, 90)).translate((x1 - 0.85, 0.0, 0))
        parts.append(leaf)
    return U(parts)


def _horseshoe(x, z, y_face):
    """Horseshoe nailed above a door, open end up (for luck). Plate on the face at y = y_face (outer)."""
    t = fdm_min(0.7, 1.0)
    ro, ri = 2.2, fdm_pick(1.3, 1.1)
    shoe = D(cyl_y(x, z, ro, y_face - t, y_face + 0.2, config.seg(32)),
             [cyl_y(x, z, ri, y_face - 2, y_face + 1, config.seg(32)), box(x - 1.0, x + 1.0, y_face - 2, y_face + 1, z, z + 3)])
    heels = [box(xx - 0.6, xx + 0.6, y_face - t, y_face + 0.2, z, z + 1.4) for xx in (x - ro + 0.45, x + ro - 0.45)]
    return U([shoe] + heels)


# ------------------------------------------------------------------ detail pass
def _yard_bale(x0, x1, y0, y1, z0, z1):
    """Rectangular hay bale with two twine bands and (resin) straw-end grooves."""
    b = box(x0, x1, y0, y1, z0, z1)
    if not config.FDM:
        b = D(b, [box(x0 - 0.1, x0 + 0.25, y, y + 0.3, z0 + 0.4, z1 - 0.4) for y in np.arange(y0 + 0.6, y1 - 0.6, 0.9)] +
              [box(x1 - 0.25, x1 + 0.1, y, y + 0.3, z0 + 0.4, z1 - 0.4) for y in np.arange(y0 + 0.6, y1 - 0.6, 0.9)])
    L = x1 - x0
    bands = [box(x0 + f * L - 0.35, x0 + f * L + 0.35, y0 - 0.25, y1 + 0.25, z0 + 0.05, z1 + 0.25) for f in (0.3, 0.7)]
    return U([b] + bands)


def _wheelbarrow(x, y, z0, rng):
    """Wooden wheelbarrow facing +X: a splayed tray heaped with straw, a front wheel on an axle between the
    handle shafts, two legs and the handles running back."""
    w = fdm_pick(0.8, 1.1)
    zt = z0 + 3.2
    tray = Manifold.batch_hull([box(x - 3.0, x + 2.2, y - 1.8, y + 1.8, zt, zt + 0.01),
                                box(x - 3.6, x + 3.4, y - 2.6, y + 2.6, zt + 2.6, zt + 2.61)])
    inner = Manifold.batch_hull([box(x - 3.0 + w, x + 2.2 - w, y - 1.8 + w, y + 1.8 - w, zt + w, zt + w + 0.01),
                                 box(x - 3.6 + w, x + 3.4 - w, y - 2.6 + w, y + 2.6 - w, zt + 2.7, zt + 2.71)])
    parts = [tray - inner]
    for _ in range(8):
        parts.append(Manifold.sphere(1.0, 12).scale((rng.uniform(1.0, 1.6), rng.uniform(0.8, 1.2), 0.7))
                     .translate((x + rng.uniform(-2.4, 2.0), y + rng.uniform(-1.4, 1.4), zt + 2.3)))
    rh = config.r_haft(0.5)
    for sy in (-1, 1):
        parts.append(rod((x + 4.6, y + sy * 0.9, z0 + 1.8), (x - 7.0, y + sy * 1.9, zt + 1.4), rh, 10))      # shafts/handles
        parts.append(rod((x - 2.6, y + sy * 1.6, zt + 0.2), (x - 2.9, y + sy * 1.8, z0 - 0.2), rh, 10))     # legs
    R = 1.9
    wt = fdm_pick(0.8, 1.1)
    wheel = cyl_y(x + 4.6, z0 + R - 0.15, R, y - wt / 2, y + wt / 2, config.seg(32))
    parts += [wheel, cyl_y(x + 4.6, z0 + R - 0.15, config.r_haft(0.45), y - 1.0, y + 1.0, 12)]
    return U(parts)


def _pitchfork(x, y_wall, z0):
    """Pitchfork leaning on the front wall, tines up: haft from the yard to the wall, a cross piece and
    three tines."""
    rh = config.r_haft(0.45)
    top = (x - 0.8, y_wall - 0.9, z0 + 20.0)
    parts = [rod((x, y_wall - 3.4, z0 - 0.2), top, rh, 10)]
    parts.append(rod((top[0] - 1.1, top[1], top[2]), (top[0] + 1.1, top[1], top[2]), rh, 10))
    for dx in (-1.0, 0.0, 1.0):
        parts.append(rod((top[0] + dx, top[1], top[2]), (top[0] + dx * 1.1, top[1] + 0.3, top[2] + 4.0), config.r_haft(0.4), 8))
    return U(parts)


def _rail_blanket(xr, y0, y1, zr, rr):
    """Horse blanket folded over the hitching rail, hanging down both sides."""
    t = fdm_pick(0.8, 1.1)
    parts = []
    for s_ in (-1, 1):
        parts.append(Manifold.batch_hull([box(xr + s_ * (rr + t / 2) - t / 2, xr + s_ * (rr + t / 2) + t / 2, y0, y1, zr, zr + 0.01),
                                          box(xr + s_ * (rr + 0.9) - t / 2, xr + s_ * (rr + 0.9) + t / 2, y0 + 0.3, y1 - 0.3, zr - 5.2, zr - 5.19)]))
    parts.append(cyl_y(xr, zr, rr + t, y0, y1, 24) ^ box(xr - 5, xr + 5, y0 - 1, y1 + 1, zr, zr + 5))
    return U(parts)


def stable(seed=156):
    rng = np.random.default_rng(seed)
    w, d = 3 * G - 14.0, 2 * G - 16.8     # 62.2 x 34.0 stable block
    xc, yc = -3.5, 4.0                    # pushed west and back: yard for the trough and hitching rail
    hw = 49.0
    plinth = 6.0
    LZ, lt = 36.0, 2.4                    # hayloft floor top and slab thickness (body coords)
    pad_h = 1.6
    zb = pad_h - 0.2                      # body sits 0.2 mm into the pad
    PX, PY = 3 * G / 2 - 0.9, 2 * G / 2 - 0.8

    # ---------------------------------------------------------------- yard pad
    pad = bevel_plate(-PX, PX, -PY, PY, pad_h)
    peb = []
    for _ in range(40):
        px, py = rng.uniform(-PX + 2.5, PX - 2.5), rng.uniform(-PY + 2.5, PY - 2.5)
        if abs(px - xc) < w / 2 + 1 and abs(py - yc) < d / 2 + 1:
            continue
        r = rng.uniform(0.7, 1.3)
        peb.append(Manifold.sphere(1.0, config.seg(16)).scale((r * rng.uniform(1.0, 1.6), r, r * 0.55))
                   .rotate((0, 0, rng.uniform(0, 180))).translate((px, py, pad_h - 0.15)))
    marks = []
    if not config.FDM:  # hoof prints in the mud in front of the stalls
        for k in range(7):
            hx, hy = rng.uniform(-26, 16), rng.uniform(-PY + 3.0, -14.5)
            a = rng.uniform(0, 360)
            hoof = D(cyl(0, 0, pad_h - 0.3, 1.3, 1.0, 24), [cyl(0, 0, pad_h - 0.5, 0.6, 2, 16),
                                                           box(-0.3, 0.3, 0, 2, pad_h - 1, pad_h + 1)])
            marks.append(hoof.rotate((0, 0, a)).translate((hx, hy, 0)))
    pad = D(U([pad] + peb), marks)

    # ---------------------------------------------------------------- stable block (body coords)
    sw_ = (w - 2 * T) / 3                 # stall width
    us = [-sw_, 0.0, sw_]                 # stall door centres (front face: u = x)
    dw, dh = 10.0, 31.0
    door = lambda u: {"kind": "door", "u": u, "z0": FLOOR, "w": dw, "h": dh, "leaf": None}
    loft_door = {"kind": "door", "u": 0.0, "z0": LZ + 0.5, "w": 11.0, "h": 9.0, "leaf": "both"}
    vent = lambda u: {"kind": "window", "u": u, "z0": 17.0, "w": 6.0, "h": 6.0, "shutters": False}
    faces = {"front": [door(u) for u in us] + [loft_door],
             "back": [vent(u) for u in us],
             "left": [{"kind": "window", "u": 0.0, "z0": 15.0, "w": 7.0, "h": 8.0}],
             "right": [{"kind": "window", "u": 0.0, "z0": 15.0, "w": 7.0, "h": 8.0}]}
    body = walls(w, d, hw, faces, "plank", rng, plinth=plinth)
    body = body - floor_flags(w, d, FLOOR, rng, size=3.4)                 # cobbled stall floors
    # split doors: left shut, middle and right with the upper leaf swung open
    doors = [_split_door_shut(us[0], dw, dh, None), _split_door_shut(us[1], dw, dh, "left"),
             _split_door_shut(us[2], dw, dh, "right")]
    body = body + on_face(U(doors), "front", w, d)
    # lucky horseshoes over the outer stall doors
    body = body + on_face(U([_horseshoe(us[0], FLOOR + dh + 5.0, 0.0), _horseshoe(us[2], FLOOR + dh + 5.0, 0.0)]),
                          "front", w, d)

    # hay heaped on the hayloft door sill, with wisps hanging over the edge
    zs = LZ + 0.5
    hay = _lump(0.0, T * 0.45, zs - 0.6, 5.3, 2.8, 3.0, 40) ^ box(-5.45, 5.45, -2.6, T - 0.05, zs - 0.05, zs + 6)
    rng_h = np.random.default_rng(seed + 5)
    tufts = []
    for _ in range(9):   # lumpy top: small flattened tufts, a few pushed out over the sill
        tx, ty = rng_h.uniform(-4.2, 4.2), rng_h.uniform(-1.6, 1.4)
        tz = zs + 2.0 * math.sqrt(max(0.0, 1 - (tx / 5.3) ** 2)) - 0.4
        tufts.append(_lump(tx, ty, tz, rng_h.uniform(1.0, 1.6), rng_h.uniform(0.9, 1.3), 0.8, 20))
    wisps = []           # short straws drooping over the sill edge
    for x in np.linspace(-4.4, 4.4, 9):
        dx = rng_h.uniform(-0.8, 0.8)
        wisps.append(rod((x, 0.2, zs + 0.3), (x + dx, -1.4 - rng_h.uniform(0, 0.4), zs - rng_h.uniform(1.0, 1.9)),
                         config.r_haft(0.45)))
    body = body + on_face(U([hay] + tufts + wisps) ^ box(-6, 6, -4, T - 0.05, zs - 6, zs + 6), "front", w, d)

    # interior: stall partitions with front posts, a hay rack and manger per stall, straw bedding
    xi, yi = w / 2 - T, d / 2 - T
    pt = fdm_min(1.0, 1.5)
    hp = 16.0
    inner = []
    for xp in (-(sw_ / 2), sw_ / 2):
        part = _planks(-yi - 0.1, yi + 0.1, FLOOR - 0.1, FLOOR + hp, -pt / 2, pt / 2, vertical=False, pitch=2.6)
        inner.append(part.rotate((0, 0, 90)).translate((xp, 0, 0)))
        inner.append(box(xp - 1.1, xp + 1.1, -yi + 6.0, -yi + 8.2, FLOOR - 0.1, FLOOR + hp + 3.0))   # front post
        inner.append(box(xp - 0.9, xp + 0.9, -yi - 0.1, yi + 0.1, FLOOR + hp - 0.1, FLOOR + hp + 1.0))  # top rail
    tw = fdm_min(0.9, 1.2)
    rng_s = np.random.default_rng(seed + 9)
    for u in us:
        x0, x1 = u - sw_ / 2 + pt / 2 + 1.2, u + sw_ / 2 - pt / 2 - 1.2
        # manger: open box with a 45-degree underside against the back wall
        manger = D(box(x0, x1, yi - 4.5, yi + 0.1, FLOOR + 7.0, FLOOR + 11.0),
                   [box(x0 + tw, x1 - tw, yi - 4.5 + tw, yi - tw, FLOOR + 8.4, FLOOR + 12.0)])
        mslope = Manifold.batch_hull([box(x0, x1, yi - 0.1, yi + 0.1, FLOOR + 2.5, FLOOR + 7.0),
                                      box(x0, x1, yi - 4.5, yi + 0.1, FLOOR + 6.99, FLOOR + 7.0)])
        feed = _lump((x0 + x1) / 2, yi - 2.3, FLOOR + 10.2, (x1 - x0) / 2 - tw - 0.3, 1.5, 1.4) ^ \
            box(x0 + tw - 0.05, x1 - tw + 0.05, yi - 4.5 + tw - 0.05, yi - tw + 0.05, FLOOR + 8.3, FLOOR + 13)
        # hay rack above the manger: slanted bars from a top rail down to the wall
        rack = [box(x0, x1, yi - 4.0, yi + 0.1, FLOOR + 20.5, FLOOR + 21.7)]
        for xb in np.linspace(x0 + 1.2, x1 - 1.2, 5):
            rack.append(rod((xb, yi - 3.4, FLOOR + 21.0), (xb, yi - 0.2, FLOOR + 13.5), config.r_haft(0.5)))
        rack.append(Manifold.batch_hull([box(x0, x1, yi - 0.1, yi + 0.1, FLOOR + 16.5, FLOOR + 20.6),
                                         box(x0, x1, yi - 4.0, yi + 0.1, FLOOR + 20.5, FLOOR + 20.6)]) ^
                    box(x0, x0 + 1.0, -50, 50, 0, 80))
        rack.append(Manifold.batch_hull([box(x0, x1, yi - 0.1, yi + 0.1, FLOOR + 16.5, FLOOR + 20.6),
                                         box(x0, x1, yi - 4.0, yi + 0.1, FLOOR + 20.5, FLOOR + 20.6)]) ^
                    box(x1 - 1.0, x1, -50, 50, 0, 80))
        hay_r = _lump((x0 + x1) / 2, yi - 1.0, FLOOR + 20.0, (x1 - x0) / 2 - 1.4, 1.4, 2.6) ^ \
            box(x0, x1, yi - 2.6, yi + 0.05, FLOOR + 15.0, FLOOR + 22.4)
        # straw bedding: flattened tufts on the cobbles
        straw = []
        for _ in range(6):
            sx, sy = rng_s.uniform(x0 + 2.0, x1 - 2.0), rng_s.uniform(-yi + 9.5, yi - 6.5)
            straw.append(_lump(sx, sy, FLOOR - 0.2, rng_s.uniform(2.0, 3.2), rng_s.uniform(1.6, 2.6), 0.9)
                         .rotate((0, 0, 0)))
        inner += [manger, mslope, feed, hay_r] + rack + straw
    # a saddle on the left partition's top rail, a bridle on a peg
    xs_ = -sw_ / 2
    zr = FLOOR + hp + 1.0                 # top of the rail
    seat = _lump(xs_, -2.0, zr - 0.6, 2.8, 4.2, 1.8, 32) ^ box(xs_ - 4, xs_ + 4, -8, 4, zr - 0.1, 40)
    flaps = [box(min(xs_ + s * 0.85, xs_ + s * 2.0), max(xs_ + s * 0.85, xs_ + s * 2.0), -4.6, 0.6, zr - 5.5, zr + 0.2)
             for s in (-1, 1)]
    stirrups = [rod((xs_ + s * 1.6, -2.0, zr - 5.4), (xs_ + s * 1.6, -2.0, zr - 8.0), config.r_haft(0.45)) +
                box(xs_ + s * 1.6 - 0.5, xs_ + s * 1.6 + 0.5, -3.2, -0.8, zr - 8.9, zr - 7.9) for s in (-1, 1)]
    saddle = U([seat] + flaps + stirrups)
    inner.append(saddle)

    # loft supports: 45-degree corbels round all four walls
    zu = LZ - lt
    nose = fdm_pick(0.8, 1.2)              # blunt vertical nose: no knife edge along the corbel tip
    cd = 1.8
    def corbel(x0, x1, y0, y1, zc, nx, ny):
        """45-degree corbel under a ledge spanning [x0,x1]x[y0,y1]; (nx, ny) points into the room."""
        lo = box(x0, x1, y0, y1, zc - cd - nose, zc - nose)
        if nx:
            xa = x1 if nx < 0 else x0
            ledge = box(min(xa, xa + nx * cd), max(xa, xa + nx * cd), y0, y1, zc - nose, zc)
            tip = box(min(xa, xa + nx * cd), max(xa, xa + nx * cd), y0, y1, zc - nose - 0.01, zc - nose)
        else:
            ya = y1 if ny < 0 else y0
            ledge = box(x0, x1, min(ya, ya + ny * cd), max(ya, ya + ny * cd), zc - nose, zc)
            tip = box(x0, x1, min(ya, ya + ny * cd), max(ya, ya + ny * cd), zc - nose - 0.01, zc - nose)
        return U([Manifold.batch_hull([lo, tip]), ledge])
    sup = [corbel(-xi, xi, -yi - 0.1, -yi, zu, 0, 1), corbel(-xi, xi, yi, yi + 0.1, zu, 0, -1),
           corbel(-xi - 0.1, -xi, -yi, yi, zu, 1, 0), corbel(xi, xi + 0.1, -yi, yi, zu, -1, 0)]
    body = U([body] + inner + sup).translate((xc, yc, zb))

    # ---------------------------------------------------------------- yard: hitching rail and trough
    xr = 33.6
    yard = []
    rr = 1.0
    for y in (-8.0, 16.0):
        yard.append(box(xr - rr, xr + rr, y - rr, y + rr, pad_h - 0.3, pad_h + 15.0))
        yard.append(box(xr - rr - 0.3, xr + rr + 0.3, y - rr - 0.3, y + rr + 0.3, pad_h + 15.0, pad_h + 15.8))
    rail_z = pad_h + 13.4
    yard.append(cyl_y(xr, rail_z, 1.0, -8.0 - rr, 16.0 + rr, config.seg(24)))
    # tie ring hanging from the rail
    ring = D(cyl_x(4.0, rail_z - 2.1, 1.6, xr - 0.45, xr + 0.45, config.seg(32)),
             [cyl_x(4.0, rail_z - 2.1, fdm_pick(0.95, 0.7), xr - 1, xr + 1, config.seg(32))])
    yard.append(ring)
    # trough: plank-sided box on two cross-feet, filled with water to just below the rim
    tx0, tx1, ty0, ty1 = 23.6, 36.0, -PY + 2.2, -PY + 8.2
    th = 6.5
    tz = pad_h + 1.2
    tw2 = fdm_min(1.0, 1.2)
    trough = D(box(tx0, tx1, ty0, ty1, tz, tz + th), [box(tx0 + tw2, tx1 - tw2, ty0 + tw2, ty1 - tw2, tz + th - 1.0, tz + th + 1)])
    trough = D(trough, [box(tx0 - 1, tx1 + 1, y - 0.15, y + 0.15, z - 0.15, z + 0.15) for y in (ty0, ty1)
                        for z in (tz + th / 3, tz + 2 * th / 3)] if not config.FDM else [])
    feet = [box(x - 0.9, x + 0.9, ty0 - 0.8, ty1 + 0.8, pad_h - 0.3, tz + 0.1) for x in (tx0 + 2.0, tx1 - 2.0)]
    bands = [box(x - 0.5, x + 0.5, ty0 - 0.3, ty1 + 0.3, tz, tz + th + 0.1) for x in (tx0 + 2.0, tx1 - 2.0)]
    yard += [trough] + feet + bands
    # wooden bucket beside the trough
    bx, by = 31.0, -PY + 11.6
    bucket = cyl(bx, by, pad_h - 0.2, 1.9, 4.2, config.seg(32), r2=2.3)
    bucket = D(bucket, [cyl(bx, by, pad_h + 1.2, 2.3 - fdm_min(0.6, 1.0) - 0.15, 6, config.seg(32))])
    hoops = [cyl(bx, by, pad_h + z, 2.0 + 0.1 * z + 0.15, 0.6, config.seg(32)) -
             cyl(bx, by, pad_h + z - 1, 1.7, 3, config.seg(32)) for z in (0.6, 2.8)]
    water = cyl(bx, by, pad_h + 1.0, 2.0, 2.3, config.seg(32))
    yard += [bucket, water] + hoops
    # detail pass: hay bales and a wheelbarrow of straw at the west end of the yard, a pitchfork leaning
    # between the first two stall doors, a horse blanket over the hitching rail
    r2 = np.random.default_rng(seed + 7)
    yf = yc - d / 2                                  # outer face of the front wall
    yard += [_yard_bale(-36.0, -29.6, -23.6, -19.8, pad_h - 0.2, pad_h + 3.2), _yard_bale(-36.0, -29.6, -19.9, -16.1, pad_h - 0.2, pad_h + 3.2),
             _yard_bale(-35.4, -30.2, -22.0, -17.6, pad_h + 3.15, pad_h + 6.4),
             _wheelbarrow(-19.0, -20.0, pad_h, r2), _pitchfork(-13.0, yf, pad_h), _rail_blanket(xr, 8.0, 13.5, rail_z, 1.0)]

    walls_piece = U([pad, body] + yard)

    # ---------------------------------------------------------------- hayloft floor piece
    ix, iy = xi - CLEAR, yi - CLEAR
    loft = box(-ix, ix, -iy, iy, zu, LZ)
    loft = D(loft, [box(x - 0.17, x + 0.17, -iy - 1, iy + 1, LZ - 0.3, LZ + 1) for x in np.arange(-ix + 3.0, ix - 1.5, 3.0)])
    rng_l = np.random.default_rng(seed + 7)
    bales = []
    bl, bwid, bh = 8.0, 4.4, 3.6
    for x, y, z in ((-17.0, 9.5, 0), (-17.0, 5.0, 0), (-8.5, 9.5, 0), (-17.0, 7.25, 1), (-8.5, 7.25, 1)):
        bales.append(_hay_bale(x, y, LZ - 0.2 + z * (bh - 0.3), bl, bwid, bh, rng_l))
    for x, y in ((18.0, 7.0), (13.2, 7.0)):
        bales.append(_hay_bale(x, y, LZ - 0.2, bwid, bl, bh, rng_l, along_x=False))
    heap = _lump(0.0, -iy + 6.0, LZ - 0.6, 7.5, 5.5, 3.8, 48) ^ box(-ix, ix, -iy + 0.2, iy, LZ - 0.2, 60)
    lumps = []
    for _ in range(14):
        a, r = rng_l.uniform(0, 2 * math.pi), rng_l.uniform(0.1, 0.75)
        cx, cy = 7.5 * r * math.cos(a), -iy + 6.0 + 5.5 * r * math.sin(a)
        cz = LZ - 0.6 + 3.8 * math.sqrt(max(0.0, 1 - r * r)) - 0.6
        lumps.append(_lump(cx, cy, cz, rng_l.uniform(1.4, 2.2), rng_l.uniform(1.4, 2.2), 1.0))
    heap = U([heap] + lumps) ^ box(-ix, ix, -iy + 0.2, iy, LZ - 0.2, 60)
    loft = U([loft, heap] + bales).translate((xc, yc, zb))

    # ---------------------------------------------------------------- roof
    rng_r = np.random.default_rng(seed + 1)
    roof, info = gable_roof(w, d, hw, rng_r, pitch=50, kind="thatch", gable="plank")
    roof = roof.translate((xc, yc, zb))
    return {"walls": walls_piece, "loft": loft, "roof": roof}


STABLE = {"rustic_stable": ("Stable", (3, 2), stable)}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/stable.py",
#  "items": [
#   {"id": "village:rustic_stable", "name": "Stable", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_stable.jpg", "function": "stable",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///

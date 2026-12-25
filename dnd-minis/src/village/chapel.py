"""Rustic Town Wayside Chapel (#157, `rustic_chapel`, 2x3).

A small half-timber chapel on a fieldstone plinth, set at the back of a packed-earth churchyard
pad, with its gable end to the path. A covered lychgate stands at the path entrance, flanked by a
low fieldstone churchyard wall, and a flagstone path runs from the gate to a stone step at the
door. The door is a pointed (Gothic) arch with a timber frame; its two plank leaves are swung back
flat against the wall, each cut to its half of the arch. A lancet window with a mullion lights
each side wall. Two headstones stand in the yard.

Inside: flagstone floor, four rows of pews either side of a centre aisle (each pew a seat on a
45-degree wedge off a full-height back board, so it prints without supports), a raised chancel
step, an altar with a frontal cloth and two candlesticks, and a lectern with a 45-degree desk.

Two pieces: `walls` (pad, chapel, lychgate, wall, path, headstones) and a removable 50-degree
wooden-shingle `roof` with a plank gable, a round window in the front gable, a bellcote with a
bell on the front end of the ridge and a cross finial on the back end.
"""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import (FLOOR, G, T, D, U, _slope_xf, bevel_plate, box, cyl, cyl_x, cyl_y, floor_flags,
                          gable_roof, on_face, pointed_shape, prism, rod, roof_rows, stone_texture, walls)


def _pointed_leaf(u, z0, w, h, side, gap=1.8):
    """One leaf of a pointed double door, swung 180 degrees open flat against the outer wall face
    (face-local, wall at y = 0). It is the mirror image of its half of the arch about the jamb."""
    y0 = fdm_pick(-1.0, -1.3)
    half = pointed_shape(u, z0, w, h, y0, 0.05) ^ (box(u - w, u, -5, 5, 0, 200) if side < 0 else box(u, u + w, -5, 5, 0, 200))
    xj = u + side * w / 2                  # hinge jamb
    leaf = half.translate((-xj, 0, 0)).mirror((1, 0, 0)).translate((xj + side * gap, 0, 0))
    x0, x1 = sorted((xj + side * gap, xj + side * (gap + w / 2)))
    sp = fdm_pick(2.3, 2.6)
    grooves = [box(x - 0.17, x + 0.17, y0 - 0.1, y0 + 0.3, z0 - 1, z0 + h + 1) for x in np.arange(x0 + sp, x1 - 0.5, sp)]
    leaf = D(leaf, grooves)
    sh = fdm_min(0.9, 1.1)
    straps = [box(x0 + 0.3, x1 - 0.3, y0 - 0.3, -0.6, z, z + sh) for z in (z0 + 4.0, z0 + h * 0.55)]
    ring = cyl_y(x1 - 1.4 if side < 0 else x0 + 1.4, z0 + h * 0.42, 0.7, y0 - 0.6, y0 + 0.1, 16)
    return U([leaf, ring] + straps)


def _pew(x0, x1, y_back, z_floor):
    """Pew facing +Y: a back board from the floor up, with the seat on a 45-degree wedge so the
    whole thing prints without supports, and shaped end boards."""
    bt = fdm_min(0.9, 1.2)
    seat_z, back_top, sd = z_floor + 5.0, z_floor + 9.5, 3.2
    back = box(x0, x1, y_back, y_back + bt, z_floor - 0.1, back_top)
    seat = box(x0, x1, y_back + bt - 0.05, y_back + bt + sd, seat_z - 0.8, seat_z)
    wedge = prism([(y_back + bt - 0.05, seat_z - 0.8 - sd), (y_back + bt - 0.05, seat_z - 0.8),
                   (y_back + bt + sd, seat_z - 0.8)], x0, x1)
    ends = []
    for xe in (x0, x1 - bt):
        e = box(xe, xe + bt, y_back - 0.2, y_back + bt + sd, z_floor - 0.1, seat_z + 0.6)
        e = e + box(xe, xe + bt, y_back - 0.2, y_back + bt + 0.6, seat_z, back_top + 0.6)
        ends.append(e)
    return U([back, seat, wedge] + ends)


def _headstone(x, y, z, w=5.0, h=7.0, t=1.6, rot=0.0):
    t = fdm_min(t, 1.6)
    slab = box(-w / 2, w / 2, -t / 2, t / 2, z - 0.4, z + h - w / 2) + cyl_y(0, z + h - w / 2, w / 2, -t / 2, t / 2, config.seg(40))
    if not config.FDM:  # a little incised cross on the face
        slab = D(slab, [box(-0.2, 0.2, -t / 2 - 0.1, -t / 2 + 0.3, z + h - 4.6, z + h - 1.2),
                        box(-1.0, 1.0, -t / 2 - 0.1, -t / 2 + 0.3, z + h - 2.6, z + h - 2.2)])
    foot = box(-w / 2 - 0.5, w / 2 + 0.5, -t / 2 - 0.6, t / 2 + 0.6, z - 0.3, z + 0.7)
    return U([slab, foot]).rotate((0, 0, rot)).translate((x, y, 0))


def _gable_cap(xh, y0, y1, zc, th=2.2):
    """Little gable roof, ridge along Y, eaves at x = +-xh, underside at 45 degrees from the eave
    up to the apex (prints without supports), top surface parallel."""
    poly = [(-xh, zc), (0, zc + xh), (xh, zc), (xh, zc + th), (0, zc + xh + th), (-xh, zc + th)]
    return prism(poly, y0, y1).rotate((0, 0, 90))  # profile drawn in (y, z) -> rotate so it lies in (x, z)


def _bellcote(yb, r_top, tp):
    """Bellcote straddling the front end of the ridge: a base block shaped to the roof slopes and
    sunk into the slab, two posts, a yoke with the bell, and a little shingled gable cap."""
    bh = 4.8                                             # base half-width (across the ridge)
    zb = r_top + 2.4                                     # top of the base, clear of the ridge roll
    prof = [(-bh, r_top - bh * tp - 0.9), (0, r_top - 0.9), (bh, r_top - bh * tp - 0.9), (bh, zb), (-bh, zb)]
    base = prism(prof, yb - 3.0, yb + 3.0).rotate((0, 0, 90))
    base = base + box(-bh - 0.4, bh + 0.4, yb - 3.4, yb + 3.4, zb - 0.9, zb)       # plinth drip course
    xp, pw = 3.7, 1.0                                    # post centre and half-width
    zc = zb + 11.0                                       # post tops / eave line of the cap
    posts = [box(s * xp - pw, s * xp + pw, yb - 1.2, yb + 1.2, zb - 0.1, zc + 1.6) for s in (-1, 1)]
    yoke = box(-xp, xp, yb - 0.8, yb + 0.8, zc - 1.3, zc + 0.2)
    cap = _gable_cap(xp + pw + 0.8, yb - 2.4, yb + 2.4, zc)
    finial = Manifold.sphere(0.9, config.seg(16)).translate((0, yb, zc + xp + pw + 0.8 + 2.2 + 0.4))
    bell_prof = [(0, 0), (2.15, 0), (2.0, 0.5), (1.45, 1.4), (1.25, 3.2), (0.85, 3.8), (0, 3.9)]
    zbell = zc - 1.3 - 1.1 - 3.9
    bell = Manifold.revolve(CrossSection([bell_prof]), config.seg(48)).translate((0, yb, zbell))
    lip = cyl(0, yb, zbell, 2.3, 0.5, config.seg(48))
    hanger = cyl(0, yb, zbell + 3.6, config.r_haft(0.55), 1.6, 16)
    return U([base, yoke, cap, finial, bell, lip, hanger] + posts)


def _cross_finial(yc, r_top):
    a = fdm_min(1.2, 1.3)
    post = box(-a / 2, a / 2, yc - a / 2, yc + a / 2, r_top - 1.5, r_top + 9.0)
    bar = box(-2.6, 2.6, yc - a / 2, yc + a / 2, r_top + 5.6, r_top + 5.6 + a)
    foot = box(-1.6, 1.6, yc - 1.6, yc + 1.6, r_top - 1.0, r_top + 2.6)
    return U([post, bar, foot])


def _lychgate(yg, xg, zp, pad_h, rng):
    """Covered gate over the path: four posts, side tie beams with a coffin-rest bench each side,
    plates across the passage, and a 45-degree shingled gable roof with its ridge across the path."""
    hd = 6.4                     # half-depth of the roof (along the path) at the eaves
    xr = xg + 3.6                # roof half-length (across the path)
    pw = 1.2
    yp = 3.6                     # posts at yg +- yp
    parts = []
    for sx in (-1, 1):
        for sy in (-1, 1):
            x, y = sx * xg, yg + sy * yp
            parts.append(box(x - pw, x + pw, y - pw, y + pw, pad_h - 0.3, zp + hd - yp + 0.5))
            parts.append(box(x - pw - 0.5, x + pw + 0.5, y - pw - 0.5, y + pw + 0.5, pad_h - 0.3, pad_h + 1.6))  # pad stone
        x = sx * xg
        # side tie beam and knee braces (45 degrees) under it
        parts.append(box(x - pw + 0.2, x + pw - 0.2, yg - yp, yg + yp, zp - 2.2, zp))
        for sy in (-1, 1):
            y = yg + sy * yp
            parts.append(rod((x, y - sy * pw * 0.5, zp - 5.2), (x, y - sy * 4.0, zp - 1.6), config.r_haft(0.55)))
        # coffin-rest bench between the posts on the inside face (solid, so no overhang)
        xb0, xb1 = sorted((x - sx * pw, x - sx * (pw + 3.0)))
        parts.append(box(xb0, xb1, yg - yp, yg + yp, pad_h - 0.3, pad_h + 6.4))
        parts.append(box(xb0 - 0.4 * (sx > 0), xb1 + 0.4 * (sx < 0), yg - yp, yg + yp, pad_h + 6.4, pad_h + 7.2))
    # plates across the passage, on the post heads
    for sy in (-1, 1):
        y = yg + sy * yp
        parts.append(box(-xg - pw, xg + pw, y - pw, y + pw, zp, zp + hd - yp + 0.4))
    # roof slab: 45-degree underside from each eave to the apex
    tv = T * math.sqrt(2)
    sf = fdm_pick(0.9, 1.4)      # blunt eave: a short horizontal soffit instead of a knife edge
    poly = [(yg - hd, zp + sf), (yg - hd + sf, zp + sf), (yg, zp + hd), (yg + hd - sf, zp + sf), (yg + hd, zp + sf),
            (yg + hd, zp + tv), (yg, zp + hd + tv), (yg - hd, zp + tv)]
    slab = prism(poly, -xr, xr)
    parts.append(slab)
    P = math.radians(45)
    sl = hd / math.cos(P)
    for s in (-1, 1):
        Dir = np.array([0, -s * math.cos(P), math.sin(P)])
        N = np.array([0, s * math.sin(P), math.cos(P)])
        X = np.cross(Dir, N)
        O = np.array([0, yg + s * hd, zp + tv])
        rows = roof_rows(2 * xr, sl, "shingle", rng)
        half = box(-500, 500, yg, 500, -500, 500) if s > 0 else box(-500, 500, -500, yg, -500, 500)
        parts.append(_slope_xf(rows, O, X, Dir, N) ^ box(-xr, xr, yg - hd + 0.7, yg + hd - 0.7, zp - 3, zp + hd + tv + 3) ^ half)  # rows stop short of the eave: no feather edge
    parts.append(cyl_x(yg, zp + hd + tv - 0.2, 1.6, -xr - 0.4, xr + 0.4, config.seg(32)))
    # closed gable truss over each side tie beam: a plank infill triangle up into the roof slab,
    # with a proud king post
    for sx in (-1, 1):
        xo = sx * xg
        tri = prism([(yg - yp - pw, zp - 0.1), (yg + yp + pw, zp - 0.1), (yg + yp + pw, zp + hd - yp - pw + 0.4),
                     (yg, zp + hd + 0.4), (yg - yp - pw, zp + hd - yp - pw + 0.4)], xo - 0.6, xo + 0.6)
        tri = D(tri, [box(xo - 1, xo + 1, y - 0.17, y + 0.17, zp + 0.4, zp + hd + 1) for y in (yg - 2.4, yg + 2.4)]
                if not config.FDM else [])
        king = box(xo - 0.6 - 0.5 * (sx < 0), xo + 0.6 + 0.5 * (sx > 0), yg - 0.8, yg + 0.8, zp - 0.1, zp + hd)
        parts += [tri, king]
    return U(parts)


def _churchyard_wall(x0, x1, yc, h, pad_h, rng):
    t = T
    wall = box(x0, x1, yc - t / 2, yc + t / 2, pad_h - 0.3, pad_h + h)
    ce = fdm_pick(0.6, 1.1)
    cap = Manifold.batch_hull([box(x0, x1, yc - t / 2 - 0.4, yc + t / 2 + 0.4, pad_h + h, pad_h + h + ce),
                               box(x0, x1, yc - 0.3, yc + 0.3, pad_h + h + ce + 1.0, pad_h + h + ce + 1.01)])
    L = x1 - x0
    tex = []
    for s in (-1, 1):   # stone courses on both faces
        st = stone_texture(L, pad_h, pad_h + h, rng, quoins=False, proud=(0.15, 0.4), length=(2.6, 4.6),
                           course=(2.2, 2.8))
        if s < 0:
            tex.append(st.translate(((x0 + x1) / 2, yc - t / 2, 0)))
        else:
            tex.append(st.rotate((0, 0, 180)).translate(((x0 + x1) / 2, yc + t / 2, 0)))
    return U([wall, cap] + tex)


# ------------------------------------------------------------------ detail pass
def _stone_cross(x, y, z):
    """Churchyard cross: a plain stone cross with chamfered arms on a two-step base."""
    parts = [box(x - 2.6, x + 2.6, y - 2.6, y + 2.6, z - 0.3, z + 1.2),
             box(x - 1.8, x + 1.8, y - 1.8, y + 1.8, z + 1.1, z + 2.4),
             box(x - 0.8, x + 0.8, y - 0.8, y + 0.8, z + 2.3, z + 13.0),
             box(x - 3.0, x + 3.0, y - 0.8, y + 0.8, z + 9.0, z + 10.6)]
    return U(parts)


def _grave(x, y, z, rot=0.0):
    """Kerbed grave: a low stone kerb round a mounded plot, a small cross-headed marker at its head."""
    L, W = 9.0, 4.4
    kw = fdm_min(0.8, 1.1)
    kerb = box(-W / 2, W / 2, -L / 2, L / 2, z - 0.3, z + 1.1) - box(-W / 2 + kw, W / 2 - kw, -L / 2 + kw, L / 2 - kw, z, z + 2)
    mound = Manifold.sphere(1.0, config.seg(24)).scale((W / 2 - kw + 0.05, L / 2 - kw + 0.05, 1.2)).translate((0, 0, z)) ^ \
        box(-W / 2 + kw - 0.05, W / 2 - kw + 0.05, -L / 2 + kw - 0.05, L / 2 - kw + 0.05, z - 0.3, z + 2)
    mk = [box(-0.6, 0.6, L / 2 - 1.2, L / 2, z - 0.3, z + 5.0), box(-1.8, 1.8, L / 2 - 1.2, L / 2, z + 3.2, z + 4.3)]
    return U([kerb, mound] + mk).rotate((0, 0, rot)).translate((x, y, 0))


def _yew(x, y, z, rng):
    """Clipped yew bush: a squat trunk under a dome of clustered foliage lumps."""
    parts = [cyl(x, y, z - 0.3, 1.2, 3.0, config.seg(16), r2=0.9)]
    for _ in range(14):
        a = rng.uniform(0, 2 * math.pi)
        r = rng.uniform(0.0, 2.6)
        zz = z + 3.5 + rng.uniform(0.0, 3.5) * (1 - r / 3.4)
        q = rng.uniform(1.3, 1.9)
        parts.append(Manifold.sphere(q, config.seg(16)).translate((x + r * math.cos(a), y + r * math.sin(a), zz)))
    return U(parts)


def _wall_bench(x, y0, y1, z):
    """Plank bench against an outer wall: a seat on three plank legs."""
    parts = [box(x - 1.6, x + 1.6, y0, y1, z + 3.6, z + 4.6)]
    for y in (y0 + 0.4, (y0 + y1) / 2, y1 - 1.2):
        parts.append(box(x - 1.4, x + 1.4, y, y + 0.8, z - 0.3, z + 3.7))
    return U(parts)


def _rain_barrel(x, y, z):
    """Hooped rain barrel at a back corner, with water standing in it."""
    w = fdm_min(0.7, 1.1)
    b = cyl(x, y, z - 0.3, 2.1, 5.4, config.seg(32), r2=2.3) - cyl(x, y, z + 1.0, 2.3 - w, 6, config.seg(32))
    hoops = [cyl(x, y, z + hz, 2.25 + hz * 0.035, fdm_min(0.4, 0.7), config.seg(32)) - cyl(x, y, z, 2.3 - w, 8, config.seg(32))
             for hz in (0.9, 4.0)]
    water = cyl(x, y, z + 1.0, 2.3 - w + 0.05, 3.4, config.seg(32))
    return U([b, water] + hoops)


def chapel(seed=157):
    rng = np.random.default_rng(seed)
    PX, PY = 2 * G / 2 - 0.8, 3 * G / 2 - 0.8     # pad half sizes (24.6 x 37.3)
    pad_h = 1.6
    zb = pad_h - 0.2
    w, d = 34.0, 50.0                              # chapel body (x across, y along the nave)
    yc = PY - d / 2 - 3.3                          # pushed to the back: churchyard and gate in front
    hw = 38.0
    plinth = 6.0

    # ---------------------------------------------------------------- pad, path, wall, gate
    pad = bevel_plate(-PX, PX, -PY, PY, pad_h)
    peb = []
    for _ in range(36):
        px, py = rng.uniform(-PX + 2.0, PX - 2.0), rng.uniform(-PY + 2.0, PY - 2.0)
        if abs(px) < w / 2 + 1.5 and py > yc - d / 2 - 1.5:
            continue
        if abs(px) < 5.5:                          # keep the path clear
            continue
        r = rng.uniform(0.6, 1.1)
        peb.append(Manifold.sphere(1.0, config.seg(16)).scale((r * rng.uniform(1.0, 1.5), r, r * 0.55))
                   .rotate((0, 0, rng.uniform(0, 180))).translate((px, py, pad_h - 0.15)))
    yfront = yc - d / 2
    flags = []
    y = -PY + 0.6
    while y < yfront - 2.6:                        # irregular flagstone path, two flags per course
        ln = rng.uniform(3.0, 4.2)
        y1 = min(y + ln, yfront - 2.6)
        xm = rng.uniform(-1.2, 1.2)
        for xa, xb in ((-4.6, xm - 0.2), (xm + 0.2, 4.6)):
            flags.append(box(xa, xb, y + 0.2, y1 - 0.2, pad_h - 0.2, pad_h + 0.35 + rng.uniform(0, 0.15)))
        y = y1
    step = box(-8.5, 8.5, yfront - 2.8, yfront + 0.2, pad_h - 0.2, zb + 1.3)
    step = D(step, [box(x - 0.2, x + 0.2, yfront - 3, yfront + 1, zb + 0.9, zb + 2) for x in (-3.0, 3.0)] if not config.FDM else [])

    yg, xg, zp = -PY + 7.2, 10.2, pad_h + 31.0     # lychgate: centre line, post line, plate height
    gate = _lychgate(yg, xg, zp, pad_h, rng)
    yw = yg - 3.6
    cwall = U([_churchyard_wall(xg + 1.0, PX - 0.2, yw, 6.0, pad_h, rng),
               _churchyard_wall(-PX + 0.2, -xg - 1.0, yw, 6.0, pad_h, rng)])
    stones = [_headstone(-17.5, yfront - 6.5, pad_h, rot=8.0), _headstone(18.0, yfront - 4.5, pad_h, w=4.4, h=6.2, rot=-6.0)]
    # detail pass: a churchyard cross, a kerbed grave, a clipped yew, more headstones along the right side,
    # a bench against the left wall and a rain barrel at the back corner
    xs = w / 2 + 3.6                                 # centre of the strip beside the nave
    stones += [_stone_cross(-10.5, yfront - 4.0, pad_h), _grave(12.0, yfront - 9.0, pad_h, rot=4.0),
               _yew(20.0, yg + 2.4, pad_h, np.random.default_rng(seed + 9)),
               _headstone(xs, yc - 12.0, pad_h, w=4.0, h=5.6, rot=84.0), _headstone(xs + 0.2, yc - 1.0, pad_h, w=4.6, h=6.6, rot=95.0),
               _headstone(xs - 0.2, yc + 10.0, pad_h, w=3.8, h=5.0, rot=80.0),
               _wall_bench(-(w / 2 + 1.5), yc - 14.0, yc - 4.0, pad_h), _rain_barrel(-xs, yc + d / 2 - 3.0, pad_h)]

    # ---------------------------------------------------------------- chapel body (body coords)
    dw, dh = 14.0, 33.0                            # the frame's apex stays under the wall-top beam
    faces = {"front": [{"kind": "pointed_door", "u": 0.0, "z0": FLOOR, "w": dw, "h": dh}],
             "left": [{"kind": "pointed", "u": 0.0, "z0": 15.0, "w": 5.6, "h": 17.0}],
             "right": [{"kind": "pointed", "u": 0.0, "z0": 15.0, "w": 5.6, "h": 17.0}]}
    body = walls(w, d, hw, faces, "timber", rng, plinth=plinth)
    body = body - floor_flags(w, d, FLOOR, rng, size=4.2)
    leaves = U([_pointed_leaf(0.0, FLOOR, dw, dh, s) for s in (-1, 1)])
    body = body + on_face(leaves, "front", w, d)

    xi, yi = w / 2 - T, d / 2 - T
    inner = []
    # chancel step across the back of the nave
    ych = yi - 10.0
    inner.append(box(-xi - 0.1, xi + 0.1, ych, yi + 0.1, FLOOR - 0.1, FLOOR + 1.2))
    zc = FLOOR + 1.2
    # altar with a frontal cloth, two candlesticks
    alt = box(-6.0, 6.0, yi - 5.0, yi + 0.1, zc - 0.1, zc + 7.5)
    top = Manifold.batch_hull([box(-6.0, 6.0, yi - 5.0, yi + 0.1, zc + 7.49, zc + 7.5),
                               box(-6.6, 6.6, yi - 5.6, yi + 0.1, zc + 8.6 - fdm_pick(0.5, 1.1), zc + 8.6)])
    cloth = box(-4.0, 4.0, yi - 5.5, yi - 4.95, zc + 2.5, zc + 7.6)
    cloth = cloth + prism([(yi - 5.6, zc + 7.6), (yi - 5.6, zc + 8.15), (yi - 5.0, zc + 8.15)], -4.0, 4.0)
    inner += [alt, top, cloth]
    for x in (-4.2, 4.2):
        inner.append(cyl(x, yi - 2.4, zc + 8.5, 1.0, 0.6, config.seg(24)))
        inner.append(cyl(x, yi - 2.4, zc + 9.0, config.r_haft(0.4), 2.2, 16))
        inner.append(cyl(x, yi - 2.4, zc + 11.1, fdm_min(0.5, 0.6), 1.8, 16))   # candle
    # lectern on the chancel step: post, foot, 45-degree desk
    lx, ly = -9.5, ych + 2.8
    inner.append(box(lx - 1.6, lx + 1.6, ly - 1.6, ly + 1.6, zc - 0.1, zc + 0.8))
    inner.append(box(lx - 0.6, lx + 0.6, ly - 0.6, ly + 0.6, zc + 0.7, zc + 11.0))
    dt = fdm_pick(1.4, 2.0)
    nd = dt / math.sqrt(2)       # desk ends square to the 45-degree slope: no acute edges
    desk = prism([(ly - 2.6, zc + 13.6), (ly + 2.0, zc + 9.0), (ly + 2.0 + nd, zc + 9.0 + nd), (ly - 2.6 + nd, zc + 13.6 + nd)], lx - 2.2, lx + 2.2)
    under = prism([(ly - 0.6, zc + 10.0), (ly + 0.6, zc + 10.0), (ly + 0.6, zc + 11.6), (ly - 0.6, zc + 13.0)], lx - 0.6, lx + 0.6)
    lip = box(lx - 2.2, lx + 2.2, ly + 1.4, ly + 2.4, zc + 9.0, zc + 11.2)
    inner += [desk, under, lip]
    # pews: four rows each side of the aisle, facing the altar (+Y)
    for yb in (-yi + 7.0, -yi + 13.0, -yi + 19.0, -yi + 25.0):
        for s in (-1, 1):
            xa, xb = sorted((s * 2.8, s * (xi + 0.1)))     # pew ends butt into the side wall
            inner.append(_pew(xa, xb, yb, FLOOR))
    body = U([body] + inner).translate((0, yc, zb))

    walls_piece = U([pad, body, gate, cwall, step] + peb + flags + stones)

    # ---------------------------------------------------------------- roof
    rng_r = np.random.default_rng(seed + 1)
    rw = {"kind": "round", "u": 0.0, "z0": hw + 4.0, "w": 7.5, "h": 7.5}
    roof, info = gable_roof(d, w, hw, rng_r, pitch=50, kind="shingle", gable="plank", gable_ops=[rw])
    roof = roof.rotate((0, 0, 90))
    r_top = info["ridge_top"]
    tp = math.tan(math.radians(50))
    roof = roof + _bellcote(-d / 2 + 3.6, r_top, tp) + _cross_finial(d / 2 - 1.2, r_top)
    roof = roof.translate((0, yc, zb))
    return {"walls": walls_piece, "roof": roof}


CHAPEL = {"rustic_chapel": ("Wayside Chapel", (2, 3), chapel)}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/chapel.py",
#  "items": [
#   {"id": "village:rustic_chapel", "name": "Wayside Chapel", "kind": "building", "grid_w": 2, "grid_h": 3, "preview": "dnd-minis/previews/village/rustic_chapel.jpg", "function": "chapel",
#    "tags": {
#     "environment": ["temple", "urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
